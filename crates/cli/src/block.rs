//! One block of tiles, made by one thread.
//!
//! The top zoom is cut in blocks: the tiles that lie under one tile a few
//! zooms out, as many as fit in 2048 pixels a side and at most 8 by 8. A
//! block is a job of its own. Its part of the raster is read once and held,
//! its tiles are warped and cropped from that, and the zooms below are
//! averaged from them, down to the block's own tile. What comes back is the
//! block's tiles as PNG files, and the pixels of its own tile for the zooms
//! further down. A tile above the highest zoom that is written is made like
//! any other, but does not come back.
//!
//! A block may be made from several rasters. Each is warped and cropped by
//! itself, and where they overlap a later one is laid over an earlier one,
//! pixel by pixel, before anything is averaged.
//!
//! The rasters' full detail may be at different zooms. A block is made at the
//! finest zoom of the rasters that reach it. A raster whose full detail is at
//! a lower zoom is warped and cropped at its own zoom, as it would be alone,
//! and each of its pixels is repeated to bring it to the block's zoom. The
//! repeating adds nothing: four equal pixels average back to the pixel, so the
//! zooms at and below the raster's own come out as if the block were made at
//! the raster's zoom. A raster keeps the last tile of its own zoom that it
//! made, because the tiles of the block that lie under it follow one another.
//!
//! A thread reads a raster through a source of its own. It opens the source
//! when a block first reaches the raster, keeps it while the blocks that
//! follow reach the raster too, and lets go of it, with all its buffers, at
//! a block that does not. So what a thread holds for its rasters goes with
//! the ones that reach its block, and hardly with how many there are.
//!
//! In PMTiles ID order the tiles of a block follow one another, and the
//! blocks do too. So a list of tiles in that order falls into blocks by
//! cutting it wherever the block changes.

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::error::Error;

use vigeo_core::{Bounds, ColorInterp, GeoTransform, Projection, RasterSource, TileSink, Window};
use vigeo_tiles::{MAX_ZOOM, TileCoord, TileGrid, tile_id};
use vigeo_warp::{
    ExpandPalette, Held, Opaque, Region, Target, clear_outside, lay_over_rgba8, repeat_rgba8,
    source_window, warp_near,
};

use crate::pyramid::Pyramid;

/// The most pixels along a side that a block spans.
const BLOCK_SIDE: u64 = 2048;

/// The most zooms a block spans below the top one.
const MOST_BLOCK_ZOOMS: u8 = 3;

/// The zooms a block spans below the top one: its own tile is this many
/// zooms out, and it is two to that power tiles wide and high. A block is
/// as many tiles as fit in 2048 pixels a side, and never more than 8 by 8.
/// So tiles of up to 256 pixels go in blocks of 8 by 8, tiles of 512 in
/// blocks of 4 by 4, and tiles of 1024 in blocks of 2 by 2. Tiles above 1024
/// are a block each.
///
/// What a thread holds has two parts. The buffers of one tile grow with the
/// square of the tile size, whatever the block is. What the block covers,
/// the raster held for it and the tiles it has made, grows with the ground
/// it spans. A block of 2048 pixels covers about the same ground at any tile
/// size from 256 to 1024, because a chart's pixels are about as large on the
/// ground whatever the tile size.
pub fn block_zooms(tile_size: u32) -> u8 {
    (0..=MOST_BLOCK_ZOOMS)
        .rev()
        .find(|zooms| u64::from(tile_size) << zooms <= BLOCK_SIDE)
        .unwrap_or(0)
}

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// The most of its rasters that a thread holds in memory at a time, in
/// bytes. A block's part of a sectional is about 2.5 MB and is held whole.
/// Where a block's part would be more, because the raster is in full color
/// or lies turned under the tiles, it is held a quarter of the block at a
/// time, or a sixteenth. Rasters that reach the same block share the amount
/// evenly, so two sectionals are each held a quarter of the block at a time
/// where they overlap.
const HELD_AT_MOST: u64 = 4_000_000;

/// A block: its own tile, and its tiles of its top zoom in ID order. The top
/// zoom is the finest zoom of the rasters that reach the block, and at least
/// the zoom of the block's own tile.
#[derive(Debug, PartialEq)]
pub struct Block {
    pub tile: TileCoord,
    pub top: Vec<TileCoord>,
}

/// A block as it comes back from its thread.
pub struct Made {
    /// The block's own tile.
    pub block: TileCoord,
    /// The block's tiles of every zoom that is written, encoded, in the order
    /// they were made: a tile after the four above it.
    pub tiles: Vec<(TileCoord, Vec<u8>)>,
    /// The pixels of the block's own tile, or `None` when the block has
    /// nothing in it.
    pub lowest: Option<Vec<u8>>,
    /// The tiles of any zoom that is written that came out blank and were not
    /// made.
    pub empty: u64,
}

/// The tile that holds a tile, at a zoom further out.
fn ancestor(tile: TileCoord, zoom: u8) -> TileCoord {
    let out = tile.z() - zoom;
    TileCoord::new(zoom, tile.x() >> out, tile.y() >> out).expect("a tile's ancestor is a tile")
}

/// Cuts a list of tiles of one zoom, in ID order, into blocks whose own
/// tiles are at `block_zoom`.
pub fn blocks(tiles: &[TileCoord], block_zoom: u8) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    for &tile in tiles {
        let own = ancestor(tile, block_zoom);
        match blocks.last_mut() {
            Some(block) if block.tile == own => block.top.push(tile),
            _ => blocks.push(Block {
                tile: own,
                top: vec![tile],
            }),
        }
    }
    blocks
}

/// The tiles of a zoom that lie under a tile, at its zoom or further in.
fn under(tile: TileCoord, zoom: u8) -> impl Iterator<Item = TileCoord> {
    let inward = zoom - tile.z();
    let side = 1u32 << inward;
    let (west, north) = (tile.x() << inward, tile.y() << inward);
    (north..north + side).flat_map(move |y| {
        (west..west + side)
            .map(move |x| TileCoord::new(zoom, x, y).expect("a tile's descendant is a tile"))
    })
}

/// The blocks of a run, whose own tiles are at `block_zoom`. `rasters` has,
/// for each raster, its tiles of its own full-detail zoom, in any order.
///
/// A block's tiles are made at the finest zoom of the rasters that have a tile
/// at the block, and never further out than the block's own tile. They are the
/// tiles of that zoom under the tiles of those rasters, in ID order. A raster
/// whose zoom is lower than the block's own tile has a tile that holds the
/// whole block. The blocks come in the ID order of their own tiles. For
/// rasters of one zoom they are the blocks of all their tiles together.
pub fn blocks_of_rasters(rasters: &[&[TileCoord]], block_zoom: u8) -> Vec<Block> {
    // Each tile of each raster with the block it lies in. A tile that holds
    // several blocks stands, in each of them, for the block itself.
    let parts: Vec<(TileCoord, TileCoord)> = rasters
        .iter()
        .flat_map(|tiles| tiles.iter())
        .flat_map(|&tile| {
            under(tile, tile.z().max(block_zoom)).map(|part| (ancestor(part, block_zoom), part))
        })
        .collect();
    let mut top_zooms = BTreeMap::new();
    for &(block, part) in &parts {
        let zoom = top_zooms.entry(block).or_insert(part.z());
        *zoom = part.z().max(*zoom);
    }
    let mut tiles: Vec<TileCoord> = parts
        .iter()
        .flat_map(|&(block, part)| under(part, top_zooms[&block]))
        .collect();
    // Block by block, and in ID order within each.
    tiles.sort_by_key(|tile| (tile_id(ancestor(*tile, block_zoom)), tile_id(*tile)));
    tiles.dedup();
    blocks(&tiles, block_zoom)
}

/// A sink that keeps the tiles it is given.
#[derive(Default)]
struct Kept(Vec<(TileCoord, Vec<u8>)>);

impl TileSink for Kept {
    type Error = Infallible;

    fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> Result<(), Infallible> {
        let tile = TileCoord::new(z, x, y).expect("a pyramid writes tiles that exist");
        self.0.push((tile, data.to_vec()));
        Ok(())
    }

    fn finish(self) -> Result<(), Infallible> {
        Ok(())
    }
}

/// A source brought to red, green, blue and alpha: a palette expanded, or
/// full color given an alpha. Either way a part of the source can be held
/// in memory underneath.
enum FullColor<S: RasterSource> {
    // In a box, because the palette's table makes it much the larger.
    Palette(Box<ExpandPalette<Held<S>>>),
    Colors(Opaque<Held<S>>),
}

impl<S: RasterSource> FullColor<S> {
    fn held(&mut self) -> &mut Held<S> {
        match self {
            FullColor::Palette(source) => source.source_mut(),
            FullColor::Colors(source) => source.source_mut(),
        }
    }
}

/// What opening a raster gives: a source of its own, and the projection that
/// the source's positions are in.
pub type Opened<S> = (S, Box<dyn Projection>);

/// One open raster of a worker: a source of its own and the source's
/// projection.
struct Raster<S: RasterSource> {
    source: FullColor<S>,
    projection: Box<dyn Projection>,
    /// The raster's tile of its own zoom that was made last, for blocks that
    /// are made further in. It goes when the raster is let go of.
    own: Option<OwnTile>,
}

/// A raster's tile of its own full-detail zoom, warped and cropped.
struct OwnTile {
    tile: TileCoord,
    pixels: Vec<u8>,
    /// Whether nothing of the raster is in it.
    blank: bool,
}

impl<S> Raster<S>
where
    S: RasterSource,
    S::Error: 'static,
{
    /// The source is a palette raster or one of red, green and blue.
    fn new((source, projection): Opened<S>) -> Result<Self, Box<dyn Error>> {
        let held = Held::new(source);
        let source = if held.color_interp() == ColorInterp::PaletteIndex {
            FullColor::Palette(Box::new(ExpandPalette::new(held)?))
        } else {
            FullColor::Colors(Opaque::new(held)?)
        };
        Ok(Raster {
            source,
            projection,
            own: None,
        })
    }
}

/// What a worker is told about each of its rasters: what its tiles are
/// cropped to, if anything, the box on the grid that holds all there is of
/// it, so that it is not asked for tiles it does not reach, and the zoom of
/// its full detail.
pub struct Layer {
    pub region: Option<Region>,
    pub bounds: Bounds,
    pub zoom: u8,
}

/// What one thread needs to make blocks: its own source for each raster that
/// reaches the block in hand, and a tile's worth of pixels. Where rasters
/// overlap, a later one lies over an earlier one.
pub struct Worker<S: RasterSource> {
    /// By the raster's place in the list, or `None` for one that is not open.
    rasters: Vec<Option<Raster<S>>>,
    pixels: Vec<u8>,
    /// A tile of one more raster, on its way onto `pixels`.
    over: Vec<u8>,
    /// The highest zoom that is written.
    max_zoom: u8,
}

/// The grid's pixels under a box of tiles of one zoom: `columns` by `rows`
/// tiles from the one whose north-west corner is at `west` and `north`.
fn target_of(
    grid: &TileGrid,
    zoom: u8,
    (west, north): (f64, f64),
    (columns, rows): (u32, u32),
) -> Result<Target, Box<dyn Error>> {
    let resolution = grid.resolution(zoom)?;
    Ok(Target {
        geo_transform: GeoTransform {
            xorig: west,
            xscale: resolution,
            xrot: 0.0,
            yorig: north,
            yrot: 0.0,
            yscale: -resolution,
        },
        width: columns * grid.tile_size(),
        height: rows * grid.tile_size(),
    })
}

/// The part of a raster under a group of tiles of one zoom, where it can be
/// told: under the box around the tiles, on the grid.
fn needed<S: RasterSource>(
    held: &Held<S>,
    projection: &dyn Projection,
    target_projection: &dyn Projection,
    grid: &TileGrid,
    tiles: &[TileCoord],
) -> Result<Option<Window>, Box<dyn Error>> {
    let Some(first) = tiles.first() else {
        return Ok(None);
    };
    let columns = tiles.iter().map(|tile| tile.x());
    let rows = tiles.iter().map(|tile| tile.y());
    let (west, east) = (columns.clone().min().unwrap(), columns.max().unwrap());
    let (north, south) = (rows.clone().min().unwrap(), rows.max().unwrap());
    let corner = grid.tile_bounds(TileCoord::new(first.z(), west, north)?);
    let whole = target_of(
        grid,
        first.z(),
        (corner.min_x, corner.max_y),
        (east - west + 1, south - north + 1),
    )?;
    Ok(held.geo_transform().and_then(|geo_transform| {
        source_window(
            held.size(),
            &geo_transform,
            projection,
            target_projection,
            &whole,
        )
    }))
}

/// Whether two boxes share any area.
fn overlap(a: Bounds, b: Bounds) -> bool {
    a.min_x < b.max_x && b.min_x < a.max_x && a.min_y < b.max_y && b.min_y < a.max_y
}

/// Whether a raster reaches a block whose tiles are of zoom `top`: whether its
/// box overlaps the block's own tile, or, for a raster whose zoom is lower
/// than that tile's, its tile that holds the block. A raster whose zoom is
/// above `top` has nothing in the block.
fn reaches(grid: &TileGrid, layer: &Layer, block: TileCoord, top: u8) -> bool {
    layer.zoom <= top
        && overlap(
            layer.bounds,
            grid.tile_bounds(ancestor(block, layer.zoom.min(block.z()))),
        )
}

/// Whether a raster has a tile of its own zoom under a block's own tile, by
/// the rule that the rasters' tiles are listed by. That rule passes over a box
/// that reaches less than a thousandth of a tile into a tile from its east or
/// south, so a box may overlap a block and have no tile in it.
fn has_a_tile_under(
    grid: &TileGrid,
    layer: &Layer,
    block: TileCoord,
) -> Result<bool, Box<dyn Error>> {
    let Some(range) = grid.tile_range(layer.bounds, layer.zoom)? else {
        return Ok(false);
    };
    let inward = layer.zoom - block.z();
    let holds = |first: u32, last: u32, at: u32| first >> inward <= at && at <= last >> inward;
    Ok(holds(range.x_min, range.x_max, block.x()) && holds(range.y_min, range.y_max, block.y()))
}

/// Fills a tile's pixels with what a raster has of it: reprojected, and cropped
/// to its boundary. Says whether anything of the raster is in the tile.
fn draw<S>(
    raster: &mut Raster<S>,
    target_projection: &dyn Projection,
    region: Option<&Region>,
    target: &Target,
    pixels: &mut [u8],
) -> Result<bool, Box<dyn Error>>
where
    S: RasterSource,
    S::Error: 'static,
{
    let projection = raster.projection.as_ref();
    let filled = match &mut raster.source {
        FullColor::Palette(source) => warp_near(
            source.as_mut(),
            projection,
            target_projection,
            target,
            pixels,
        ),
        FullColor::Colors(source) => {
            warp_near(source, projection, target_projection, target, pixels)
        }
    }
    .map_err(|e| e.to_string())?;
    if filled == 0 {
        return Ok(false);
    }
    // A tile can lose all of its chart to the crop.
    if let Some(region) = region
        && (clear_outside(region, target, BPP, pixels) == 0
            || pixels
                .as_chunks::<BPP>()
                .0
                .iter()
                .all(|pixel| pixel[3] == 0))
    {
        return Ok(false);
    }
    Ok(true)
}

impl<S> Worker<S>
where
    S: RasterSource,
    S::Error: 'static,
{
    /// A worker for that many rasters. None of them is open yet.
    pub fn new(rasters: usize) -> Self {
        Worker {
            rasters: (0..rasters).map(|_| None).collect(),
            pixels: Vec::new(),
            over: Vec::new(),
            max_zoom: MAX_ZOOM,
        }
    }

    /// The same worker, whose blocks hand back no tile above `max_zoom`. The
    /// tiles above it are made all the same, for the zooms below them.
    pub fn writing_up_to(self, max_zoom: u8) -> Self {
        Worker { max_zoom, ..self }
    }

    /// Makes one block: every tile of it that has something in it.
    ///
    /// `target_projection` is the grid's. `layers` has one entry for each
    /// of the worker's rasters, in their order. `open` opens the raster at
    /// a place in that order: a palette raster or one of red, green and
    /// blue. It is asked when a block reaches a raster that is not open.
    pub fn make(
        &mut self,
        block: &Block,
        grid: &TileGrid,
        target_projection: &dyn Projection,
        layers: &[Layer],
        open: &impl Fn(usize) -> Result<Opened<S>, String>,
    ) -> Result<Made, Box<dyn Error>> {
        let tile_size = grid.tile_size();
        let (Some(first), true) = (block.top.first(), tile_size > 0) else {
            return Ok(Made {
                block: block.tile,
                tiles: Vec::new(),
                lowest: None,
                empty: 0,
            });
        };
        if layers.len() != self.rasters.len() {
            return Err("a worker needs one layer for each of its rasters".into());
        }

        // The zoom of the block's tiles.
        let top = first.z();
        // Its tiles were listed from the rasters' own tiles, so a raster whose
        // zoom is above it has none here.
        for layer in layers {
            if layer.zoom > top && has_a_tile_under(grid, layer, block.tile)? {
                return Err(format!(
                    "a raster has its full detail at zoom {}, above zoom {top} of the tiles of the block {}/{}/{}",
                    layer.zoom,
                    block.tile.z(),
                    block.tile.x(),
                    block.tile.y()
                )
                .into());
            }
        }

        // A raster that does not reach the block holds nothing while the
        // block is made: its source is let go of. All of those go first, so
        // that no more are open at a time than reach one block.
        let mut reaching = 0;
        for (slot, layer) in self.rasters.iter_mut().zip(layers) {
            if reaches(grid, layer, block.tile, top) {
                reaching += 1;
            } else {
                *slot = None;
            }
        }

        // A raster's part under the tiles is read once and held, and the
        // tiles are cut from it. Without it each tile reads its own part,
        // which gives the same pixels more slowly. The tiles are taken a
        // group at a time: the whole block if its part of the raster is not
        // too much to hold, or else the tiles under one tile a zoom or two
        // further in. Each raster has its own groups, and the rasters that
        // reach the block share what may be held. A raster whose zoom is below
        // the block's tiles is warped at its own zoom, and its groups are of
        // its own tiles.
        let share = HELD_AT_MOST / reaching.max(1) as u64;
        let mut group_zooms = Vec::with_capacity(self.rasters.len());
        // By raster: its own tiles under the block's tiles, in ID order, for a
        // raster whose zoom is below theirs. The others are warped at the
        // block's tiles.
        let mut own_tiles: Vec<Option<Vec<TileCoord>>> = Vec::with_capacity(self.rasters.len());
        for (index, (slot, layer)) in self.rasters.iter_mut().zip(layers).enumerate() {
            let mut group_zoom = block.tile.z().min(layer.zoom);
            if !reaches(grid, layer, block.tile, top) {
                group_zooms.push(group_zoom);
                own_tiles.push(None);
                continue;
            }
            let own = (layer.zoom < top).then(|| {
                let mut own: Vec<TileCoord> = block
                    .top
                    .iter()
                    .map(|tile| ancestor(*tile, layer.zoom))
                    .collect();
                // The tiles under one tile follow one another in ID order.
                own.dedup();
                own
            });
            let tiles = own.as_deref().unwrap_or(&block.top);
            let raster = match slot {
                Some(raster) => raster,
                None => slot.insert(Raster::new(open(index)?)?),
            };
            let projection = raster.projection.as_ref();
            let held = raster.source.held();
            let bytes_per_pixel =
                u64::from(held.band_count()) * held.data_type().size_bytes() as u64;
            while group_zoom < layer.zoom {
                let group = tiles
                    .chunk_by(|a, b| ancestor(*a, group_zoom) == ancestor(*b, group_zoom))
                    .next()
                    .unwrap_or(tiles);
                let bytes = needed(held, projection, target_projection, grid, group)?
                    .map_or(0, |window| window.pixel_count())
                    * bytes_per_pixel;
                if bytes <= share {
                    break;
                }
                group_zoom += 1;
            }
            group_zooms.push(group_zoom);
            own_tiles.push(own);
        }

        let tile_bytes = tile_size as usize * tile_size as usize * BPP;
        self.pixels.resize(tile_bytes, 0);
        if self.rasters.len() > 1 {
            self.over.resize(tile_bytes, 0);
        }
        let mut pyramid = Pyramid::for_block(Kept::default(), tile_size, block.tile.z())
            .writing_up_to(self.max_zoom);
        let mut empty = 0u64;
        let mut held_for = vec![None; self.rasters.len()];
        for &tile in &block.top {
            // The tile is filled raster by raster. The first one that has
            // something for it goes straight into the tile's pixels, and
            // every later one is laid over them.
            let mut blank = true;
            for (index, slot) in self.rasters.iter_mut().enumerate() {
                // A raster that is not open does not reach the block.
                let Some(raster) = slot else {
                    continue;
                };
                let layer = &layers[index];
                // The tile that the raster is warped at: this one, or the
                // tile of its own zoom that holds it.
                let own = ancestor(tile, layer.zoom);
                let own_bounds = grid.tile_bounds(own);
                if !overlap(layer.bounds, own_bounds) {
                    continue;
                }
                // How many zooms the block's tiles are further in than the
                // raster's own. With none the raster is warped into the tile
                // itself. Otherwise its own tile is warped and kept, and this
                // tile gets its part of it.
                let inward = tile.z() - layer.zoom;
                let kept = inward > 0 && raster.own.as_ref().is_some_and(|kept| kept.tile == own);
                // The first tile of a group: its group's part is read and
                // held.
                if !kept {
                    let group = ancestor(own, group_zooms[index]);
                    if held_for[index] != Some(group) {
                        let tiles: Vec<TileCoord> = own_tiles[index]
                            .as_deref()
                            .unwrap_or(&block.top)
                            .iter()
                            .copied()
                            .filter(|tile| ancestor(*tile, group_zooms[index]) == group)
                            .collect();
                        let projection = raster.projection.as_ref();
                        let held = raster.source.held();
                        match needed(held, projection, target_projection, grid, &tiles)? {
                            Some(window) => held.hold(window).map_err(|e| e.to_string())?,
                            None => held.release(),
                        }
                        held_for[index] = Some(group);
                    }
                }
                let target =
                    target_of(grid, own.z(), (own_bounds.min_x, own_bounds.max_y), (1, 1))?;
                let region = layer.region.as_ref();
                let pixels = if blank {
                    &mut self.pixels
                } else {
                    &mut self.over
                };
                let there = if inward == 0 {
                    draw(raster, target_projection, region, &target, pixels)?
                } else {
                    if !kept {
                        // The buffer of the tile kept before is used again.
                        let mut buffer = raster.own.take().map_or_else(Vec::new, |own| own.pixels);
                        buffer.resize(tile_bytes, 0);
                        let there = draw(raster, target_projection, region, &target, &mut buffer)?;
                        raster.own = Some(OwnTile {
                            tile: own,
                            pixels: buffer,
                            blank: !there,
                        });
                    }
                    // Where the tile lies under the raster's own tile.
                    let place = (
                        tile.x() - (own.x() << inward),
                        tile.y() - (own.y() << inward),
                    );
                    raster.own.as_ref().is_some_and(|made| {
                        !made.blank
                            && repeat_rgba8(&made.pixels, tile_size as usize, inward, place, pixels)
                                > 0
                    })
                };
                if !there {
                    continue;
                }
                if blank {
                    blank = false;
                } else {
                    lay_over_rgba8(&self.over, &mut self.pixels);
                }
            }
            if blank {
                if tile.z() <= self.max_zoom {
                    empty += 1;
                }
                continue;
            }
            pyramid.add(tile, &self.pixels)?;
        }
        let finished = pyramid.finish_block()?;
        Ok(Made {
            block: block.tile,
            tiles: finished.sink.0,
            lowest: finished.lowest,
            empty: empty + finished.counts.empty,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeMap, BTreeSet};
    use std::convert::Infallible;
    use std::rc::Rc;

    use vigeo_core::{
        Bounds, ColorInterp, ColorTable, Crs, DataType, GeoTransform, Projection, RasterSource,
        Window,
    };
    use vigeo_tiles::{TileCoord, TileGrid, tile_from_id, tile_id};
    use vigeo_warp::Region;

    use super::{
        Block, Layer, Made, Opened, Worker, ancestor, block_zooms, blocks, blocks_of_rasters, under,
    };

    fn tile(z: u8, x: u32, y: u32) -> TileCoord {
        TileCoord::new(z, x, y).unwrap()
    }

    /// The width and height of the rasters made here, in pixels.
    const SIDE: u32 = 64;

    /// A raster of one color, of red, green and blue. It holds a token of its
    /// raster for as long as it lives, so the open ones can be counted.
    struct Flat {
        color: u8,
        geo_transform: GeoTransform,
        _token: Rc<()>,
    }

    impl RasterSource for Flat {
        type Error = Infallible;

        fn size(&self) -> (u32, u32) {
            (SIDE, SIDE)
        }
        fn band_count(&self) -> u32 {
            3
        }
        fn data_type(&self) -> DataType {
            DataType::Byte
        }
        fn color_interp(&self) -> ColorInterp {
            ColorInterp::Red
        }
        fn color_table(&self) -> Option<&ColorTable> {
            None
        }
        fn geo_transform(&self) -> Option<GeoTransform> {
            Some(self.geo_transform)
        }
        fn crs(&self) -> Option<&Crs> {
            None
        }
        fn read_window(&mut self, _window: Window, buf: &mut [u8]) -> Result<(), Infallible> {
            buf.fill(self.color);
            Ok(())
        }
    }

    /// A projection that leaves positions as they are, so that the rasters'
    /// positions are the grid's own.
    struct Same;

    impl Projection for Same {
        fn forward(&self, _points: &mut [[f64; 2]]) {}
        fn inverse(&self, _points: &mut [[f64; 2]]) {}
    }

    /// Two rasters that lie apart, one over the north-west tile of zoom 1 and
    /// one over the south-east tile, and what was done to open them.
    struct Apart {
        grid: TileGrid,
        /// Each raster's box.
        boxes: [Bounds; 2],
        /// One token for each raster.
        tokens: [Rc<()>; 2],
        /// The raster of each opening, and how many were open just before.
        opened: RefCell<Vec<(usize, usize)>>,
    }

    impl Apart {
        fn new() -> Self {
            let grid = TileGrid::new(8).unwrap();
            Apart {
                boxes: [
                    grid.tile_bounds(tile(1, 0, 0)),
                    grid.tile_bounds(tile(1, 1, 1)),
                ],
                grid,
                tokens: [Rc::new(()), Rc::new(())],
                opened: RefCell::new(Vec::new()),
            }
        }

        /// The two layers, of a run whose rasters all have their full detail
        /// at `zoom`: the zoom of the tiles of the blocks that are made.
        fn layers_at(&self, zoom: u8) -> [Layer; 2] {
            self.boxes.map(|bounds| Layer {
                region: None,
                bounds,
                zoom,
            })
        }

        /// Whether each raster is open: 1 or 0.
        fn open_now(&self) -> [usize; 2] {
            [0, 1].map(|index| Rc::strong_count(&self.tokens[index]) - 1)
        }

        fn open(&self, index: usize) -> Result<Opened<Flat>, String> {
            let before = self.open_now().iter().sum();
            self.opened.borrow_mut().push((index, before));
            let bounds = self.boxes[index];
            let source = Flat {
                color: 50 + 100 * index as u8,
                geo_transform: GeoTransform {
                    xorig: bounds.min_x,
                    xscale: (bounds.max_x - bounds.min_x) / f64::from(SIDE),
                    xrot: 0.0,
                    yorig: bounds.max_y,
                    yrot: 0.0,
                    yscale: -(bounds.max_y - bounds.min_y) / f64::from(SIDE),
                },
                _token: Rc::clone(&self.tokens[index]),
            };
            Ok((source, Box::new(Same)))
        }
    }

    /// The block of a tile: the four tiles under it, in ID order.
    fn block_of(own: TileCoord) -> Block {
        let mut top: Vec<TileCoord> = [(0, 0), (1, 0), (0, 1), (1, 1)]
            .iter()
            .map(|(x, y)| tile(own.z() + 1, 2 * own.x() + x, 2 * own.y() + y))
            .collect();
        top.sort_by_key(|tile| tile_id(*tile));
        Block { tile: own, top }
    }

    #[test]
    fn a_raster_is_open_only_while_blocks_reach_it() {
        let apart = Apart::new();
        let open = |index| apart.open(index);
        let mut worker: Worker<Flat> = Worker::new(2);
        let mut make = |own: TileCoord| {
            let layers = apart.layers_at(own.z() + 1);
            worker
                .make(&block_of(own), &apart.grid, &Same, &layers, &open)
                .unwrap()
        };
        assert_eq!(apart.open_now(), [0, 0]);

        // The first block that reaches a raster opens it.
        let first = make(tile(2, 0, 0));
        assert_eq!(apart.open_now(), [1, 0]);
        assert_eq!((first.tiles.len(), first.empty), (5, 0));
        // It stays open for the blocks that reach it too.
        make(tile(2, 1, 1));
        assert_eq!(apart.open_now(), [1, 0]);
        // A block that reaches the other raster only: the first one is let
        // go of before the other one is opened.
        make(tile(2, 3, 3));
        assert_eq!(apart.open_now(), [0, 1]);
        // A block that reaches neither: nothing stays open.
        let nothing = make(tile(2, 2, 0));
        assert_eq!(apart.open_now(), [0, 0]);
        assert_eq!((nothing.tiles.len(), nothing.empty), (0, 4));
        assert!(nothing.lowest.is_none());
        // Back at the first block, the raster is opened again, and the block
        // comes out as it did.
        let again = make(tile(2, 0, 0));
        assert_eq!(apart.open_now(), [1, 0]);
        assert!(again.tiles == first.tiles && again.lowest == first.lowest);
        // A block that reaches both holds both.
        let both = make(tile(0, 0, 0));
        assert_eq!(apart.open_now(), [1, 1]);
        assert_eq!((both.tiles.len(), both.empty), (3, 2));

        assert_eq!(*apart.opened.borrow(), [(0, 0), (1, 0), (0, 0), (1, 1)]);
        drop(worker);
        assert_eq!(apart.open_now(), [0, 0]);
    }

    #[test]
    fn a_block_hands_back_no_tile_above_the_highest_zoom_written() {
        let apart = Apart::new();
        let open = |index| apart.open(index);
        let make = |own: TileCoord, max_zoom: u8| {
            let layers = apart.layers_at(own.z() + 1);
            Worker::<Flat>::new(2)
                .writing_up_to(max_zoom)
                .make(&block_of(own), &apart.grid, &Same, &layers, &open)
                .unwrap()
        };
        // The block of the whole map: two tiles of zoom 1 with a raster, two
        // blank ones, and the tile of zoom 0 under them.
        let all = make(tile(0, 0, 0), 1);
        assert_eq!((all.tiles.len(), all.empty), (3, 2));
        // Up to zoom 0: the last tile only, the same as before, and the blank
        // tiles of zoom 1 are not counted.
        let lowest = make(tile(0, 0, 0), 0);
        assert_eq!((lowest.tiles.len(), lowest.empty), (1, 0));
        assert!(lowest.tiles[0] == all.tiles[2] && lowest.lowest == all.lowest);
        // A block whose own tile is above the highest zoom written hands back
        // no tile, and the pixels of its own tile all the same.
        let (all, none) = (make(tile(2, 0, 0), 3), make(tile(2, 0, 0), 1));
        assert_eq!((all.tiles.len(), none.tiles.len()), (5, 0));
        assert!(none.lowest.is_some() && none.lowest == all.lowest);
    }

    #[test]
    fn what_goes_wrong_in_opening_a_raster_ends_the_block_with_its_words() {
        let apart = Apart::new();
        let open = |_: usize| -> Result<Opened<Flat>, String> { Err("east.tif: gone".into()) };
        let mut worker: Worker<Flat> = Worker::new(2);
        let block = block_of(tile(2, 0, 0));
        let layers = apart.layers_at(3);
        let error = worker
            .make(&block, &apart.grid, &Same, &layers, &open)
            .err()
            .expect("a raster that cannot be opened");
        assert_eq!(error.to_string(), "east.tif: gone");
        // A block that reaches no raster asks for none.
        let block = block_of(tile(2, 2, 0));
        assert!(
            worker
                .make(&block, &apart.grid, &Same, &layers, &open)
                .is_ok()
        );
    }

    #[test]
    fn a_block_is_as_many_tiles_as_fit_in_2048_pixels_and_at_most_8_by_8() {
        // Up to 256 pixels, 8 by 8 tiles: 2048 pixels at 256, less below.
        for tile_size in [1, 64, 128, 200, 256] {
            assert_eq!(block_zooms(tile_size), 3, "{tile_size}");
        }
        // Then 4 by 4 up to 512, 2 by 2 up to 1024, and one tile above.
        for tile_size in [257, 300, 511, 512] {
            assert_eq!(block_zooms(tile_size), 2, "{tile_size}");
        }
        for tile_size in [513, 1000, 1024] {
            assert_eq!(block_zooms(tile_size), 1, "{tile_size}");
        }
        for tile_size in [1025, 2048, 4096, 100_000, u32::MAX] {
            assert_eq!(block_zooms(tile_size), 0, "{tile_size}");
        }
    }

    #[test]
    fn no_block_could_have_one_zoom_more_and_still_fit() {
        for tile_size in (1..=3000u32).chain([65_536, u32::MAX]) {
            let side = u64::from(tile_size) << block_zooms(tile_size);
            // Where even one tile is more than that, a block is that tile.
            assert!(side <= 2048 || block_zooms(tile_size) == 0, "{tile_size}");
            // One zoom more would be too much, or is more than 8 by 8.
            if block_zooms(tile_size) < 3 {
                assert!(side * 2 > 2048, "{tile_size}");
            }
        }
    }

    #[test]
    fn a_block_of_one_tile_is_the_tile_itself() {
        // Where a tile is larger than a block may be, the block's own tile
        // is at the top zoom, and blocks come one for each tile.
        let zooms = block_zooms(2048);
        assert_eq!(zooms, 0);
        let top = 9u8;
        let mut tiles = vec![
            tile(top, 255, 301),
            tile(top, 256, 301),
            tile(top, 256, 302),
        ];
        tiles.sort_by_key(|tile| tile_id(*tile));
        let made = blocks(&tiles, top - zooms);
        assert_eq!(made.len(), 3);
        for (block, tile) in made.iter().zip(&tiles) {
            assert_eq!((block.tile, block.top.as_slice()), (*tile, &[*tile][..]));
        }
    }

    #[test]
    fn a_tiles_ancestor_is_the_tile_that_holds_it() {
        assert_eq!(ancestor(tile(12, 1171, 1566), 9), tile(9, 146, 195));
        assert_eq!(ancestor(tile(12, 1171, 1566), 12), tile(12, 1171, 1566));
        assert_eq!(ancestor(tile(5, 31, 17), 0), tile(0, 0, 0));
    }

    #[test]
    fn tiles_in_id_order_fall_into_blocks_in_id_order() {
        // A ragged patch of zoom 6, in ID order.
        let first = tile_id(tile(6, 0, 0));
        let tiles: Vec<TileCoord> = (0..4096u64)
            .map(|position| tile_from_id(first + position).unwrap())
            .filter(|tile| {
                tile.x() >= 5 && tile.x() < 37 && tile.y() >= 11 && tile.x() + tile.y() < 70
            })
            .collect();
        let made = blocks(&tiles, 3);

        // Every tile is in one block, in the order it came, under the tile
        // that holds it.
        let again: Vec<TileCoord> = made.iter().flat_map(|block| block.top.clone()).collect();
        assert_eq!(again, tiles);
        for block in &made {
            assert_eq!(block.tile.z(), 3);
            assert!(!block.top.is_empty() && block.top.len() <= 64);
            assert!(
                block
                    .top
                    .iter()
                    .all(|tile| ancestor(*tile, 3) == block.tile)
            );
        }
        // No block comes twice, and the blocks are in ID order themselves.
        let ids: Vec<u64> = made.iter().map(|block| tile_id(block.tile)).collect();
        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(made.len() > 10);
    }

    #[test]
    fn a_block_at_the_tiles_own_zoom_is_one_tile() {
        let tiles = [tile(4, 3, 3), tile(4, 3, 4), tile(4, 4, 4)];
        let mut ordered = tiles.to_vec();
        ordered.sort_by_key(|tile| tile_id(*tile));
        let made = blocks(&ordered, 4);
        assert_eq!(made.len(), 3);
        assert!(made.iter().all(|block| block.top == [block.tile]));
        assert_eq!(blocks(&[], 4), Vec::<Block>::new());
    }

    /// A raster whose color changes with every pixel, and which counts how
    /// often it is read.
    struct Speckled {
        seed: u8,
        geo_transform: GeoTransform,
        reads: Rc<Cell<u32>>,
    }

    impl RasterSource for Speckled {
        type Error = Infallible;

        fn size(&self) -> (u32, u32) {
            (SIDE, SIDE)
        }
        fn band_count(&self) -> u32 {
            3
        }
        fn data_type(&self) -> DataType {
            DataType::Byte
        }
        fn color_interp(&self) -> ColorInterp {
            ColorInterp::Red
        }
        fn color_table(&self) -> Option<&ColorTable> {
            None
        }
        fn geo_transform(&self) -> Option<GeoTransform> {
            Some(self.geo_transform)
        }
        fn crs(&self) -> Option<&Crs> {
            None
        }
        fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Infallible> {
            self.reads.set(self.reads.get() + 1);
            let places = (window.y_off..window.y_off + window.y_size)
                .flat_map(|y| (window.x_off..window.x_off + window.x_size).map(move |x| (x, y)));
            for (pixel, (x, y)) in buf.as_chunks_mut::<3>().0.iter_mut().zip(places) {
                *pixel = [
                    self.seed.wrapping_add((x * 3) as u8),
                    (y * 4) as u8,
                    (x * 11 + y * 7) as u8,
                ];
            }
            Ok(())
        }
    }

    /// Rasters on the grid, each with a box of its own, a zoom of full detail
    /// and colors of its own.
    struct Charts {
        grid: TileGrid,
        layers: Vec<Layer>,
        /// How often each raster was read.
        reads: Vec<Rc<Cell<u32>>>,
    }

    impl Charts {
        fn new(tile_size: u32, rasters: &[(Bounds, u8)]) -> Self {
            Charts {
                grid: TileGrid::new(tile_size).unwrap(),
                layers: rasters
                    .iter()
                    .map(|&(bounds, zoom)| Layer {
                        region: None,
                        bounds,
                        zoom,
                    })
                    .collect(),
                reads: rasters.iter().map(|_| Rc::default()).collect(),
            }
        }

        fn open(&self, index: usize) -> Result<Opened<Speckled>, String> {
            let bounds = self.layers[index].bounds;
            let source = Speckled {
                seed: 100 * index as u8,
                geo_transform: GeoTransform {
                    xorig: bounds.min_x,
                    xscale: (bounds.max_x - bounds.min_x) / f64::from(SIDE),
                    xrot: 0.0,
                    yorig: bounds.max_y,
                    yrot: 0.0,
                    yscale: -(bounds.max_y - bounds.min_y) / f64::from(SIDE),
                },
                reads: Rc::clone(&self.reads[index]),
            };
            Ok((source, Box::new(Same)))
        }

        /// Makes the block of `own` whose tiles are all those of `top` under
        /// it, with a new worker, writing up to `max_zoom`.
        fn make(&self, own: TileCoord, top: u8, max_zoom: u8) -> Made {
            let open = |index| self.open(index);
            Worker::<Speckled>::new(self.layers.len())
                .writing_up_to(max_zoom)
                .make(
                    &whole_block(own, top),
                    &self.grid,
                    &Same,
                    &self.layers,
                    &open,
                )
                .unwrap()
        }
    }

    /// The block of a tile with every tile of a zoom under it.
    fn whole_block(own: TileCoord, zoom: u8) -> Block {
        let mut top: Vec<TileCoord> = under(own, zoom).collect();
        top.sort_by_key(|tile| tile_id(*tile));
        Block { tile: own, top }
    }

    /// A tile's pixels as red, green, blue and alpha.
    fn decode(file: &[u8]) -> Vec<u8> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        pixels.truncate(info.buffer_size());
        match info.color_type {
            png::ColorType::Rgba => pixels,
            png::ColorType::Rgb => pixels
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|&[red, green, blue]| [red, green, blue, 255])
                .collect(),
            other => panic!("a tile is {other:?}, not a palette or full color"),
        }
    }

    /// The pixels of each tile that came back, by address.
    fn pixels_of(made: &Made) -> BTreeMap<TileCoord, Vec<u8>> {
        made.tiles
            .iter()
            .map(|(tile, png)| (*tile, decode(png)))
            .collect()
    }

    /// A box given as fractions of a tile's, from its north-west corner.
    fn part_of(
        grid: &TileGrid,
        of: TileCoord,
        west: f64,
        north: f64,
        east: f64,
        south: f64,
    ) -> Bounds {
        let whole = grid.tile_bounds(of);
        let (width, height) = (whole.max_x - whole.min_x, whole.max_y - whole.min_y);
        Bounds::new(
            whole.min_x + west * width,
            whole.max_y - south * height,
            whole.min_x + east * width,
            whole.max_y - north * height,
        )
    }

    #[test]
    fn a_block_made_further_in_than_its_rasters_zoom_gives_the_same_tiles_from_it_down() {
        // The block of a tile of zoom 1, and a raster whose full detail is at
        // zoom 3 and which covers part of the block, with a hole in it: some
        // tiles of zoom 3 are blank and others partly see-through. Tiles of
        // 6 and 5 pixels a side are not divided by the 2 and 4 pixels of the
        // repeating.
        let own = tile(1, 1, 0);
        for tile_size in [8, 6, 5] {
            let grid = TileGrid::new(tile_size).unwrap();
            let bounds = part_of(&grid, own, 0.05, 0.30, 0.45, 0.95);
            let mut charts = Charts::new(tile_size, &[(bounds, 3)]);
            let hole = part_of(&grid, own, 0.2, 0.5, 0.3, 0.7);
            charts.layers[0].region = Some(Region {
                limits: part_of(&grid, own, 0.1, 0.35, 0.45, 0.9),
                body: None,
                holes: vec![vec![
                    [hole.min_x, hole.min_y],
                    [hole.max_x, hole.min_y],
                    [hole.max_x, hole.max_y],
                    [hole.min_x, hole.max_y],
                ]],
            });
            let sorted = |made: &Made| {
                let mut tiles = made.tiles.clone();
                tiles.sort_by_key(|(tile, _)| *tile);
                tiles
            };
            // At its own zoom, as a run of one zoom makes it.
            let alone = charts.make(own, 3, 3);
            let zooms: BTreeSet<u8> = alone.tiles.iter().map(|(tile, _)| tile.z()).collect();
            assert_eq!(zooms, BTreeSet::from([1, 2, 3]), "{tile_size}");
            let at_3 = alone.tiles.iter().filter(|(tile, _)| tile.z() == 3).count();
            assert!(at_3 > 2 && at_3 < 16, "{tile_size}: {at_3}");
            assert!(
                pixels_of(&alone).values().any(|pixels| pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[3] == 0)),
                "{tile_size}"
            );
            // Made one and two zooms further in, with the raster coarse.
            for top in [4, 5] {
                let further = charts.make(own, top, 3);
                assert!(
                    sorted(&further) == sorted(&alone),
                    "{tile_size}: zoom {top}"
                );
                assert!(further.lowest == alone.lowest, "{tile_size}: zoom {top}");
                // Written further in, its tiles of the zooms above its own are
                // there too.
                let written = charts.make(own, top, top);
                assert!(written.tiles.iter().any(|(tile, _)| tile.z() == top));
                let mut down: Vec<_> = written
                    .tiles
                    .into_iter()
                    .filter(|(tile, _)| tile.z() <= 3)
                    .collect();
                down.sort_by_key(|(tile, _)| *tile);
                assert!(down == sorted(&alone), "{tile_size}: zoom {top}");
            }
        }
    }

    #[test]
    fn a_coarser_and_a_finer_raster_are_laid_over_one_another_at_the_finer_zoom() {
        const SIZE: usize = 6;
        let own = tile(1, 0, 0);
        let grid = TileGrid::new(SIZE as u32).unwrap();
        // The first raster has its full detail at zoom 2, the second at zoom
        // 3, and they share a strip of the block.
        let coarse_box = part_of(&grid, own, 0.02, 0.02, 0.65, 0.9);
        let fine_box = part_of(&grid, own, 0.4, 0.2, 0.98, 0.7);
        let see_through = vec![0u8; SIZE * SIZE * 4];
        for coarse_first in [true, false] {
            let rasters = if coarse_first {
                [(coarse_box, 2), (fine_box, 3)]
            } else {
                [(fine_box, 3), (coarse_box, 2)]
            };
            // Each raster alone, at its own zoom, in the place it has here,
            // because a raster's colors go by its place. The other one is
            // moved to where the block is not.
            let alone = |index: usize| {
                let (bounds, zoom) = rasters[index];
                let mut charts = Charts::new(6, &[(bounds, zoom), (bounds, zoom)]);
                charts.layers[1 - index].bounds = grid.tile_bounds(tile(1, 1, 1));
                pixels_of(&charts.make(own, zoom, 9))
            };
            let (lower, upper) = (alone(0), alone(1));
            let merged = pixels_of(&Charts::new(6, &rasters).make(own, 3, 9));
            let mut seen = [false; 3];
            for at in under(own, 3) {
                let pixel_of = |index: usize, x: usize, y: usize| -> [u8; 4] {
                    let tiles = if index == 0 { &lower } else { &upper };
                    let (_, zoom) = rasters[index];
                    let (tile, x, y) = if zoom == 3 {
                        (at, x, y)
                    } else {
                        let (column, row) = (at.x() as usize % 2, at.y() as usize % 2);
                        (
                            ancestor(at, 2),
                            (column * SIZE + x) / 2,
                            (row * SIZE + y) / 2,
                        )
                    };
                    let pixels = tiles.get(&tile).unwrap_or(&see_through);
                    pixels[(y * SIZE + x) * 4..][..4].try_into().unwrap()
                };
                let pixels = merged.get(&at).unwrap_or(&see_through);
                for y in 0..SIZE {
                    for x in 0..SIZE {
                        let (below, above) = (pixel_of(0, x, y), pixel_of(1, x, y));
                        let expected = if above[3] != 0 { above } else { below };
                        assert_eq!(
                            pixels[(y * SIZE + x) * 4..][..4],
                            expected,
                            "{coarse_first}: {}/{} pixel {x},{y}",
                            at.x(),
                            at.y()
                        );
                        seen[0] |= above[3] != 0 && below[3] == 0;
                        seen[1] |= above[3] == 0 && below[3] != 0;
                        seen[2] |= above[3] != 0 && below[3] != 0;
                    }
                }
            }
            // Each shows somewhere without the other, and they share ground.
            assert_eq!(seen, [true; 3], "{coarse_first}");
        }
    }

    #[test]
    fn a_raster_whose_own_tile_is_larger_than_the_block_is_repeated_into_each_block() {
        const SIZE: usize = 4;
        // A raster of zoom 1 that fills the north-west quarter of the world,
        // and blocks of tiles of zoom 2 under it: the raster's one tile holds
        // four of them.
        let grid = TileGrid::new(SIZE as u32).unwrap();
        let bounds = part_of(&grid, tile(1, 0, 0), 0.1, 0.1, 0.9, 0.8);
        let own = pixels_of(&Charts::new(4, &[(bounds, 1)]).make(tile(1, 0, 0), 1, 9));
        let own = &own[&tile(1, 0, 0)];
        assert!(own.as_chunks::<4>().0.iter().any(|p| p[3] == 0));

        // The pixel of zoom `zoom` that lies under the raster's own.
        let expected = |at: TileCoord, x: usize, y: usize| -> [u8; 4] {
            let inward = at.z() - 1;
            let x = (at.x() as usize * SIZE + x) >> inward;
            let y = (at.y() as usize * SIZE + y) >> inward;
            own[(y * SIZE + x) * 4..][..4].try_into().unwrap()
        };
        for top in [2u8, 3, 4] {
            let charts = Charts::new(4, &[(bounds, 1)]);
            let open = |index| charts.open(index);
            let mut worker: Worker<Speckled> = Worker::new(1);
            let mut seen = BTreeSet::new();
            for block in under(tile(1, 0, 0), 2) {
                let made = worker
                    .make(
                        &whole_block(block, top),
                        &charts.grid,
                        &Same,
                        &charts.layers,
                        &open,
                    )
                    .unwrap();
                for (at, pixels) in pixels_of(&made) {
                    if at.z() == top {
                        for y in 0..SIZE {
                            for x in 0..SIZE {
                                assert_eq!(
                                    pixels[(y * SIZE + x) * 4..][..4],
                                    expected(at, x, y),
                                    "zoom {top}: {}/{} pixel {x},{y}",
                                    at.x(),
                                    at.y()
                                );
                            }
                        }
                        seen.insert(at);
                    }
                }
                // The block's own tile is the raster's tile repeated once.
                let lowest = made.lowest.expect("the block has something in it");
                for y in 0..SIZE {
                    for x in 0..SIZE {
                        assert_eq!(
                            lowest[(y * SIZE + x) * 4..][..4],
                            expected(block, x, y),
                            "zoom {top}: block {}/{} pixel {x},{y}",
                            block.x(),
                            block.y()
                        );
                    }
                }
            }
            assert!(!seen.is_empty());
            // The raster's own tile was made once, for all the blocks under it.
            assert_eq!(charts.reads[0].get(), 1, "zoom {top}");
            // A block that the raster's tile does not hold lets go of it.
            let far = worker
                .make(
                    &whole_block(tile(2, 3, 3), top),
                    &charts.grid,
                    &Same,
                    &charts.layers,
                    &open,
                )
                .unwrap();
            assert!(far.lowest.is_none() && far.tiles.is_empty());
            assert!(worker.rasters[0].is_none());
        }
    }

    #[test]
    fn a_raster_above_a_blocks_zoom_is_passed_over_only_where_it_has_no_tile() {
        // A block of zoom 1 made at zoom 2, and a second raster of zoom 3 that
        // reaches a hair into the block from the east: less than a thousandth
        // of a tile of zoom 3, so that it has no tile there.
        let own = tile(1, 0, 0);
        let grid = TileGrid::new(8).unwrap();
        let block = grid.tile_bounds(own);
        let finest = grid.tile_bounds(tile(3, 0, 0));
        let span = finest.max_x - finest.min_x;
        let hair = Bounds::new(
            block.max_x - span / 2000.0,
            block.min_y,
            block.max_x + span,
            block.max_y,
        );
        let first = part_of(&grid, own, 0.0, 0.0, 1.0, 1.0);
        let alone = Charts::new(8, &[(first, 2)]).make(own, 2, 9);
        let both = Charts::new(8, &[(first, 2), (hair, 3)]);
        let made = both.make(own, 2, 9);
        assert!(made.tiles == alone.tiles && made.lowest == alone.lowest);
        assert_eq!(both.reads[1].get(), 0);

        // One that reaches well into the block has a tile there, so the block
        // was not listed as it should have been.
        let into = Bounds::new(
            block.max_x - span / 2.0,
            block.min_y,
            block.max_x + span,
            block.max_y,
        );
        let both = Charts::new(8, &[(first, 2), (into, 3)]);
        let open = |index| both.open(index);
        let error = Worker::<Speckled>::new(2)
            .make(&whole_block(own, 2), &both.grid, &Same, &both.layers, &open)
            .err()
            .expect("a raster finer than the block's tiles");
        assert_eq!(
            error.to_string(),
            "a raster has its full detail at zoom 3, above zoom 2 of the tiles of the block 1/0/0"
        );
    }

    #[test]
    fn the_blocks_of_rasters_of_one_zoom_are_those_of_all_their_tiles() {
        // Two patches of zoom 7 that overlap and one apart, each row by row as
        // a raster's tiles are listed.
        let patch = |x: std::ops::Range<u32>, y: std::ops::Range<u32>| -> Vec<TileCoord> {
            y.flat_map(|row| x.clone().map(move |column| tile(7, column, row)))
                .collect()
        };
        let rasters = [
            patch(20..33, 40..47),
            patch(28..51, 44..52),
            patch(70..72, 3..6),
        ];
        let lists: Vec<&[TileCoord]> = rasters.iter().map(Vec::as_slice).collect();
        let mut together = rasters.concat();
        together.sort_by_key(|tile| tile_id(*tile));
        together.dedup();
        for block_zoom in 0..=7u8 {
            assert_eq!(
                blocks_of_rasters(&lists, block_zoom),
                blocks(&together, block_zoom),
                "{block_zoom}"
            );
        }
        assert_eq!(blocks_of_rasters(&[], 3), Vec::<Block>::new());
    }

    #[test]
    fn a_block_is_listed_at_the_finest_zoom_of_the_rasters_that_reach_it() {
        // A coarse raster with two tiles of zoom 3, a finer one with two tiles
        // of zoom 5 in the first of them, and one of zoom 4 in the second.
        let coarse = [tile(3, 1, 1), tile(3, 2, 1)];
        let fine = [tile(5, 5, 5), tile(5, 6, 5)];
        let middle = [tile(4, 5, 2)];
        let rasters: [&[TileCoord]; 3] = [&coarse, &fine, &middle];
        let in_order = |mut tiles: Vec<TileCoord>| {
            tiles.sort_by_key(|tile| tile_id(*tile));
            tiles
        };
        let by_block = |block_zoom: u8| -> Vec<(TileCoord, Vec<TileCoord>)> {
            let made = blocks_of_rasters(&rasters, block_zoom);
            let ids: Vec<u64> = made.iter().map(|block| tile_id(block.tile)).collect();
            assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "{block_zoom}");
            made.into_iter()
                .map(|block| (block.tile, block.top))
                .collect()
        };
        let found = |list: &[(TileCoord, Vec<TileCoord>)], at: TileCoord| {
            list.iter().find(|(tile, _)| *tile == at).unwrap().1.clone()
        };

        // The blocks' own tiles at the coarse zoom: each is a tile of it.
        let list = by_block(3);
        assert_eq!(list.len(), 2);
        // The first is made at zoom 5: all sixteen tiles of zoom 5 under the
        // coarse tile, with the finer raster's tiles among them.
        assert_eq!(
            found(&list, tile(3, 1, 1)),
            in_order(under(tile(3, 1, 1), 5).collect())
        );
        // The second at zoom 4: the four under the coarse tile.
        assert_eq!(
            found(&list, tile(3, 2, 1)),
            in_order(under(tile(3, 2, 1), 4).collect())
        );

        // The blocks further in: each of the coarse tiles holds four of them.
        let list = by_block(4);
        assert_eq!(list.len(), 8);
        // Where no finer raster is, a block is made at its own zoom, and its
        // one tile is itself.
        assert_eq!(found(&list, tile(4, 3, 3)), [tile(4, 3, 3)]);
        // The finer raster's tiles at zoom 5 are in one block: the block of
        // zoom 4 is made at zoom 5.
        assert_eq!(
            found(&list, tile(4, 2, 2)),
            in_order(under(tile(4, 2, 2), 5).collect())
        );
        assert_eq!(
            found(&list, tile(4, 3, 2)),
            in_order(under(tile(4, 3, 2), 5).collect())
        );
        assert_eq!(found(&list, tile(4, 5, 2)), [tile(4, 5, 2)]);
        // Below them all, the blocks are at the finest zoom of what reaches.
        let list = by_block(5);
        assert_eq!(list.len(), 32);
        assert!(list.iter().all(|(block, top)| top == &[*block]));
    }
}
