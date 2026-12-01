//! One block of tiles, made by one thread.
//!
//! The top zoom is cut in blocks: the tiles that lie under one tile a few
//! zooms out. A block is a job of its own. Its part of the raster is read
//! once and held, its tiles are warped and cropped from that, and the zooms
//! below are averaged from them, down to the block's own tile. What comes
//! back is the block's tiles as PNG files, and the pixels of its own tile
//! for the zooms further down.
//!
//! In PMTiles ID order the tiles of a block follow one another, and the
//! blocks do too. So a list of tiles in that order falls into blocks by
//! cutting it wherever the block changes.

use std::convert::Infallible;
use std::error::Error;

use vigeo_core::{ColorInterp, GeoTransform, Projection, RasterSource, TileSink};
use vigeo_tiles::{TileCoord, TileGrid};
use vigeo_warp::{
    ExpandPalette, Held, Opaque, Region, Target, clear_outside, source_window, warp_near,
};

use crate::pyramid::Pyramid;

/// The zooms a block spans below the top one: its own tile is this many
/// zooms out, and it is two to that power tiles wide and high. With three,
/// a block is 8 by 8 tiles.
pub const BLOCK_ZOOMS: u8 = 3;

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// The most of a raster that a thread holds in memory at a time, in bytes.
/// A block's part of a sectional is about 2.5 MB and is held whole. Where a
/// block's part would be more, because the raster is in full color or lies
/// turned under the tiles, it is held a quarter of the block at a time, or
/// a sixteenth.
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

/// What one thread needs to make blocks: a source of its own, the source's
/// projection, and a tile's worth of pixels.
pub struct Worker<S: RasterSource> {
    source: FullColor<S>,
    projection: Box<dyn Projection>,
    pixels: Vec<u8>,
}

impl<S> Worker<S>
where
    S: RasterSource,
    S::Error: 'static,
{
    /// `source` is a palette raster or one of red, green and blue, and
    /// `projection` the projection its positions are in.
    pub fn new(source: S, projection: Box<dyn Projection>) -> Result<Self, Box<dyn Error>> {
        let held = Held::new(source);
        let source = if held.color_interp() == ColorInterp::PaletteIndex {
            FullColor::Palette(Box::new(ExpandPalette::new(held)?))
        } else {
            FullColor::Colors(Opaque::new(held)?)
        };
        Ok(Worker {
            source,
            projection,
            pixels: Vec::new(),
        })
    }

    /// Makes one block: every tile of it that has something in it.
    ///
    /// `target_projection` is the grid's. A `region`, if there is one, is
    /// what the tiles are cropped to.
    pub fn make(
        &mut self,
        block: &Block,
        grid: &TileGrid,
        target_projection: &dyn Projection,
        region: Option<&Region>,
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
        let resolution = grid.resolution(first.z())?;
        let target_of = |west: f64, north: f64, columns: u32, rows: u32| Target {
            geo_transform: GeoTransform {
                xorig: west,
                xscale: resolution,
                xrot: 0.0,
                yorig: north,
                yrot: 0.0,
                yscale: -resolution,
            },
            width: columns * tile_size,
            height: rows * tile_size,
        };

        // The part of the raster under a group of tiles, where it can be
        // told: under the box around the tiles, on the grid.
        let projection = self.projection.as_ref();
        let needed = |held: &Held<S>, tiles: &[TileCoord]| -> Result<_, Box<dyn Error>> {
            let columns = tiles.iter().map(|tile| tile.x());
            let rows = tiles.iter().map(|tile| tile.y());
            let (west, east) = (columns.clone().min().unwrap(), columns.max().unwrap());
            let (north, south) = (rows.clone().min().unwrap(), rows.max().unwrap());
            let corner = grid.tile_bounds(TileCoord::new(first.z(), west, north)?);
            let whole = target_of(
                corner.min_x,
                corner.max_y,
                east - west + 1,
                south - north + 1,
            );
            Ok(held.geo_transform().and_then(|geo_transform| {
                source_window(
                    held.size(),
                    &geo_transform,
                    projection,
                    target_projection,
                    &whole,
                )
            }))
        };

        // That part is read once and held, and the tiles are cut from it.
        // Without it each tile reads its own part, which gives the same
        // pixels more slowly. The tiles are taken a group at a time: the
        // whole block if its part of the raster is not too much to hold,
        // or else the tiles under one tile a zoom or two further in.
        let held = self.source.held();
        let bytes_per_pixel = u64::from(held.band_count()) * held.data_type().size_bytes() as u64;
        let mut group_zoom = block.tile.z();
        while group_zoom < first.z() {
            let group = block
                .top
                .chunk_by(|a, b| ancestor(*a, group_zoom) == ancestor(*b, group_zoom))
                .next()
                .unwrap_or(&block.top);
            let bytes =
                needed(held, group)?.map_or(0, |window| window.pixel_count()) * bytes_per_pixel;
            if bytes <= HELD_AT_MOST {
                break;
            }
            group_zoom += 1;
        }

        self.pixels
            .resize(tile_size as usize * tile_size as usize * BPP, 0);
        let mut pyramid = Pyramid::for_block(Kept::default(), tile_size, block.tile.z());
        let mut empty = 0u64;
        let mut held_for = None;
        for &tile in &block.top {
            // The first tile of a group: its group's part is read and held.
            let group = ancestor(tile, group_zoom);
            if held_for != Some(group) {
                let tiles: Vec<TileCoord> = block
                    .top
                    .iter()
                    .copied()
                    .filter(|tile| ancestor(*tile, group_zoom) == group)
                    .collect();
                let held = self.source.held();
                match needed(held, &tiles)? {
                    Some(window) => held.hold(window).map_err(|e| e.to_string())?,
                    None => held.release(),
                }
                held_for = Some(group);
            }
            let bounds = grid.tile_bounds(tile);
            let target = target_of(bounds.min_x, bounds.max_y, 1, 1);
            let filled = match &mut self.source {
                FullColor::Palette(source) => warp_near(
                    source.as_mut(),
                    projection,
                    target_projection,
                    &target,
                    &mut self.pixels,
                ),
                FullColor::Colors(source) => warp_near(
                    source,
                    projection,
                    target_projection,
                    &target,
                    &mut self.pixels,
                ),
            }
            .map_err(|e| e.to_string())?;
            let mut blank = filled == 0;
            if !blank && let Some(region) = region {
                // A tile can lose all of its chart to the crop.
                blank = clear_outside(region, &target, BPP, &mut self.pixels) == 0
                    || self
                        .pixels
                        .as_chunks::<BPP>()
                        .0
                        .iter()
                        .all(|pixel| pixel[3] == 0);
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

    use super::{Block, ancestor, blocks};

    fn tile(z: u8, x: u32, y: u32) -> TileCoord {
        TileCoord::new(z, x, y).unwrap()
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
