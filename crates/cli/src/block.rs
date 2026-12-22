//! One block of tiles, made by one thread.
//!
//! The top zoom is cut in blocks: the tiles that lie under one tile a few
//! zooms out, as many as fit in 2048 pixels a side and at most 8 by 8. A
//! block is a job of its own. Its part of the raster is read once and held,
//! its tiles are warped and cropped from that, and the zooms below are
//! averaged from them, down to the block's own tile. What comes back is the
//! block's tiles as PNG files, and the pixels of its own tile for the zooms
//! further down.
//!
//! A block may be made from several rasters. Each is warped and cropped by
//! itself, and where they overlap a later one is laid over an earlier one,
//! pixel by pixel, before anything is averaged.
//!
//! In PMTiles ID order the tiles of a block follow one another, and the
//! blocks do too. So a list of tiles in that order falls into blocks by
//! cutting it wherever the block changes.

use std::convert::Infallible;
use std::error::Error;

use vigeo_core::{Bounds, ColorInterp, GeoTransform, Projection, RasterSource, TileSink, Window};
use vigeo_tiles::{TileCoord, TileGrid};
use vigeo_warp::{
    ExpandPalette, Held, Opaque, Region, Target, clear_outside, lay_over_rgba8, source_window,
    warp_near,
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

/// A block: its own tile, and its tiles of the top zoom in ID order.
#[derive(Debug, PartialEq)]
pub struct Block {
    pub tile: TileCoord,
    pub top: Vec<TileCoord>,
}

/// A block as it comes back from its thread.
pub struct Made {
    /// The block's own tile.
    pub block: TileCoord,
    /// The block's tiles of every zoom, encoded, in the order they were
    /// made: a tile after the four above it.
    pub tiles: Vec<(TileCoord, Vec<u8>)>,
    /// The pixels of the block's own tile, or `None` when the block has
    /// nothing in it.
    pub lowest: Option<Vec<u8>>,
    /// The tiles of any zoom that came out blank and were not made.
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

/// One raster of a worker: a source of its own and the source's projection.
struct Raster<S: RasterSource> {
    source: FullColor<S>,
    projection: Box<dyn Projection>,
}

/// What a worker is told about each of its rasters: what its tiles are
/// cropped to, if anything, and the box on the grid that holds all there is
/// of it, so that it is not asked for tiles it does not reach.
pub struct Layer {
    pub region: Option<Region>,
    pub bounds: Bounds,
}

/// What one thread needs to make blocks: its own sources, one for each
/// raster, and a tile's worth of pixels. Where rasters overlap, a later one
/// lies over an earlier one.
pub struct Worker<S: RasterSource> {
    rasters: Vec<Raster<S>>,
    pixels: Vec<u8>,
    /// A tile of one more raster, on its way onto `pixels`.
    over: Vec<u8>,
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

impl<S> Worker<S>
where
    S: RasterSource,
    S::Error: 'static,
{
    /// Each source is a palette raster or one of red, green and blue, and
    /// comes with the projection its positions are in. Where they overlap,
    /// a later one lies over an earlier one.
    pub fn new(sources: Vec<(S, Box<dyn Projection>)>) -> Result<Self, Box<dyn Error>> {
        let mut rasters = Vec::with_capacity(sources.len());
        for (source, projection) in sources {
            let held = Held::new(source);
            let source = if held.color_interp() == ColorInterp::PaletteIndex {
                FullColor::Palette(Box::new(ExpandPalette::new(held)?))
            } else {
                FullColor::Colors(Opaque::new(held)?)
            };
            rasters.push(Raster { source, projection });
        }
        Ok(Worker {
            rasters,
            pixels: Vec::new(),
            over: Vec::new(),
        })
    }

    /// Makes one block: every tile of it that has something in it.
    ///
    /// `target_projection` is the grid's. `layers` has one entry for each
    /// of the worker's rasters, in their order.
    pub fn make(
        &mut self,
        block: &Block,
        grid: &TileGrid,
        target_projection: &dyn Projection,
        layers: &[Layer],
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

        // A raster's part under the tiles is read once and held, and the
        // tiles are cut from it. Without it each tile reads its own part,
        // which gives the same pixels more slowly. The tiles are taken a
        // group at a time: the whole block if its part of the raster is not
        // too much to hold, or else the tiles under one tile a zoom or two
        // further in. Each raster has its own groups, and the rasters that
        // reach the block share what may be held.
        let block_bounds = grid.tile_bounds(block.tile);
        let reaching = layers
            .iter()
            .filter(|layer| overlap(layer.bounds, block_bounds))
            .count();
        let share = HELD_AT_MOST / reaching.max(1) as u64;
        let mut group_zooms = Vec::with_capacity(self.rasters.len());
        for (raster, layer) in self.rasters.iter_mut().zip(layers) {
            let projection = raster.projection.as_ref();
            let held = raster.source.held();
            let mut group_zoom = block.tile.z();
            if !overlap(layer.bounds, block_bounds) {
                // A raster that does not reach the block holds nothing
                // while the block is made.
                held.release();
                group_zooms.push(group_zoom);
                continue;
            }
            let bytes_per_pixel =
                u64::from(held.band_count()) * held.data_type().size_bytes() as u64;
            while group_zoom < first.z() {
                let group = block
                    .top
                    .chunk_by(|a, b| ancestor(*a, group_zoom) == ancestor(*b, group_zoom))
                    .next()
                    .unwrap_or(&block.top);
                let bytes = needed(held, projection, target_projection, grid, group)?
                    .map_or(0, |window| window.pixel_count())
                    * bytes_per_pixel;
                if bytes <= share {
                    break;
                }
                group_zoom += 1;
            }
            group_zooms.push(group_zoom);
        }

        let tile_bytes = tile_size as usize * tile_size as usize * BPP;
        self.pixels.resize(tile_bytes, 0);
        if self.rasters.len() > 1 {
            self.over.resize(tile_bytes, 0);
        }
        let mut pyramid = Pyramid::for_block(Kept::default(), tile_size, block.tile.z());
        let mut empty = 0u64;
        let mut held_for = vec![None; self.rasters.len()];
        for &tile in &block.top {
            let bounds = grid.tile_bounds(tile);
            let target = target_of(grid, tile.z(), (bounds.min_x, bounds.max_y), (1, 1))?;
            // The tile is filled raster by raster. The first one that has
            // something for it goes straight into the tile's pixels, and
            // every later one is laid over them.
            let mut blank = true;
            for (index, raster) in self.rasters.iter_mut().enumerate() {
                let layer = &layers[index];
                if !overlap(layer.bounds, bounds) {
                    continue;
                }
                let projection = raster.projection.as_ref();
                // The first tile of a group: its group's part is read and
                // held.
                let group = ancestor(tile, group_zooms[index]);
                if held_for[index] != Some(group) {
                    let tiles: Vec<TileCoord> = block
                        .top
                        .iter()
                        .copied()
                        .filter(|tile| ancestor(*tile, group_zooms[index]) == group)
                        .collect();
                    let held = raster.source.held();
                    match needed(held, projection, target_projection, grid, &tiles)? {
                        Some(window) => held.hold(window).map_err(|e| e.to_string())?,
                        None => held.release(),
                    }
                    held_for[index] = Some(group);
                }
                let pixels = if blank {
                    &mut self.pixels
                } else {
                    &mut self.over
                };
                let filled = match &mut raster.source {
                    FullColor::Palette(source) => warp_near(
                        source.as_mut(),
                        projection,
                        target_projection,
                        &target,
                        pixels,
                    ),
                    FullColor::Colors(source) => {
                        warp_near(source, projection, target_projection, &target, pixels)
                    }
                }
                .map_err(|e| e.to_string())?;
                if filled == 0 {
                    continue;
                }
                // A tile can lose all of its chart to the crop.
                if let Some(region) = &layer.region
                    && (clear_outside(region, &target, BPP, pixels) == 0
                        || pixels
                            .as_chunks::<BPP>()
                            .0
                            .iter()
                            .all(|pixel| pixel[3] == 0))
                {
                    continue;
                }
                if blank {
                    blank = false;
                } else {
                    lay_over_rgba8(&self.over, &mut self.pixels);
                }
            }
            if blank {
                empty += 1;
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
    use vigeo_tiles::{TileCoord, tile_from_id, tile_id};

    use super::{Block, ancestor, block_zooms, blocks};

    fn tile(z: u8, x: u32, y: u32) -> TileCoord {
        TileCoord::new(z, x, y).unwrap()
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
}
