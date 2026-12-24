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
//! A thread reads a raster through a source of its own. It opens the source
//! when a block first reaches the raster, keeps it while the blocks that
//! follow reach the raster too, and lets go of it, with all its buffers, at
//! a block that does not. So what a thread holds for its rasters goes with
//! the ones that reach its block, and hardly with how many there are.
//!
//! In PMTiles ID order the tiles of a block follow one another, and the
//! blocks do too. So a list of tiles in that order falls into blocks by
//! cutting it wherever the block changes.

use std::convert::Infallible;
use std::error::Error;

use vigeo_core::{Bounds, ColorInterp, GeoTransform, Projection, RasterSource, TileSink, Window};
use vigeo_tiles::{MAX_ZOOM, TileCoord, TileGrid};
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
        Ok(Raster { source, projection })
    }
}

/// What a worker is told about each of its rasters: what its tiles are
/// cropped to, if anything, and the box on the grid that holds all there is
/// of it, so that it is not asked for tiles it does not reach.
pub struct Layer {
    pub region: Option<Region>,
    pub bounds: Bounds,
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

        // A raster that does not reach the block holds nothing while the
        // block is made: its source is let go of. All of those go first, so
        // that no more are open at a time than reach one block.
        let block_bounds = grid.tile_bounds(block.tile);
        let mut reaching = 0;
        for (slot, layer) in self.rasters.iter_mut().zip(layers) {
            if overlap(layer.bounds, block_bounds) {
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
        // reach the block share what may be held.
        let share = HELD_AT_MOST / reaching.max(1) as u64;
        let mut group_zooms = Vec::with_capacity(self.rasters.len());
        for (index, (slot, layer)) in self.rasters.iter_mut().zip(layers).enumerate() {
            let mut group_zoom = block.tile.z();
            if !overlap(layer.bounds, block_bounds) {
                group_zooms.push(group_zoom);
                continue;
            }
            let raster = match slot {
                Some(raster) => raster,
                None => slot.insert(Raster::new(open(index)?)?),
            };
            let projection = raster.projection.as_ref();
            let held = raster.source.held();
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
        let mut pyramid = Pyramid::for_block(Kept::default(), tile_size, block.tile.z())
            .writing_up_to(self.max_zoom);
        let mut empty = 0u64;
        let mut held_for = vec![None; self.rasters.len()];
        for &tile in &block.top {
            let bounds = grid.tile_bounds(tile);
            let target = target_of(grid, tile.z(), (bounds.min_x, bounds.max_y), (1, 1))?;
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
    use std::cell::RefCell;
    use std::convert::Infallible;
    use std::rc::Rc;

    use vigeo_core::{
        ColorInterp, ColorTable, Crs, DataType, GeoTransform, Projection, RasterSource, Window,
    };
    use vigeo_tiles::{TileCoord, TileGrid, tile_from_id, tile_id};

    use super::{Block, Layer, Opened, Worker, ancestor, block_zooms, blocks};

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
        layers: [Layer; 2],
        /// One token for each raster.
        tokens: [Rc<()>; 2],
        /// The raster of each opening, and how many were open just before.
        opened: RefCell<Vec<(usize, usize)>>,
    }

    impl Apart {
        fn new() -> Self {
            let grid = TileGrid::new(8).unwrap();
            let layer = |at: TileCoord| Layer {
                region: None,
                bounds: grid.tile_bounds(at),
            };
            Apart {
                layers: [layer(tile(1, 0, 0)), layer(tile(1, 1, 1))],
                grid,
                tokens: [Rc::new(()), Rc::new(())],
                opened: RefCell::new(Vec::new()),
            }
        }

        /// Whether each raster is open: 1 or 0.
        fn open_now(&self) -> [usize; 2] {
            [0, 1].map(|index| Rc::strong_count(&self.tokens[index]) - 1)
        }

        fn open(&self, index: usize) -> Result<Opened<Flat>, String> {
            let before = self.open_now().iter().sum();
            self.opened.borrow_mut().push((index, before));
            let bounds = self.layers[index].bounds;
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
            worker
                .make(&block_of(own), &apart.grid, &Same, &apart.layers, &open)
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
            Worker::<Flat>::new(2)
                .writing_up_to(max_zoom)
                .make(&block_of(own), &apart.grid, &Same, &apart.layers, &open)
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
        let error = worker
            .make(&block, &apart.grid, &Same, &apart.layers, &open)
            .err()
            .expect("a raster that cannot be opened");
        assert_eq!(error.to_string(), "east.tif: gone");
        // A block that reaches no raster asks for none.
        let block = block_of(tile(2, 2, 0));
        assert!(
            worker
                .make(&block, &apart.grid, &Same, &apart.layers, &open)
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
}
