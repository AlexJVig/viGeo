// Ported from GDAL 3.13.3, file gcore/tilematrixset.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GDAL
//  * Purpose:  Class to handle TileMatrixSet
//  * Author:   Even Rouault, <even dot rouault at spatialys.com>
//  *
//  ******************************************************************************
//  * Copyright (c) 2020, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//
// Ported from GDAL 3.13.3, file apps/gdalalg_raster_tile.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GDAL
//  * Purpose:  gdal "raster tile" subcommand
//  * Author:   Even Rouault <even dot rouault at spatialys.com>
//  *
//  ******************************************************************************
//  * Copyright (c) 2025, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! The arithmetic of the web map tile grid.
//!
//! The grid's constants are ported from GDAL's definition of the
//! `GoogleMapsCompatible` tile matrix set (`tilematrixset.cpp`). The tile
//! bounds and the tile range of a box are ported from `gdal raster tile`
//! (`gdalalg_raster_tile.cpp`), the range from its `GetTileIndices`. Using
//! GDAL's own rules means this tiler and GDAL choose the same tiles for the
//! same box.

use vigeo_core::Bounds;

use crate::{Error, MAX_ZOOM, TileCoord};

/// Half the length of the equator on the Web Mercator sphere, in metres. The
/// grid runs from minus this to plus this in both directions.
const HALF_CIRCUMFERENCE: f64 = 6378137.0 * std::f64::consts::PI;

/// The tile size of GDAL's `GoogleMapsCompatible` tile matrix set, which
/// defines the zoom numbers: the ground a tile covers at a zoom, and the size
/// of a pixel when a tile has this many pixels a side. A grid of another
/// tile size keeps the ground of a tile, so its pixels are as many times
/// smaller as its tiles are larger.
const NATIVE_TILE_SIZE: f64 = 256.0;

/// The web map grid with a chosen tile size in pixels.
///
/// The tile size changes how many pixels a tile holds, not the ground it
/// covers. A tile at a given zoom covers the same square whatever its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileGrid {
    tile_size: u32,
}

impl TileGrid {
    /// The tile size of a grid that is made with [`TileGrid::default`]: 512
    /// pixels, which is what MapLibre takes a raster source's tiles to be
    /// unless it is told another size.
    pub const DEFAULT_TILE_SIZE: u32 = 512;

    pub fn new(tile_size: u32) -> Result<Self, Error> {
        if tile_size == 0 {
            return Err(Error::InvalidTileSize(tile_size));
        }
        Ok(TileGrid { tile_size })
    }

    /// The width and height of a tile, in pixels.
    pub fn tile_size(&self) -> u32 {
        self.tile_size
    }

    /// The size of one pixel at a zoom, in Web Mercator metres.
    pub fn resolution(&self, z: u8) -> Result<f64, Error> {
        if z > MAX_ZOOM {
            return Err(Error::InvalidZoom(z));
        }
        let native = 2.0 * HALF_CIRCUMFERENCE / NATIVE_TILE_SIZE / f64::from(1u32 << z);
        Ok(native * (NATIVE_TILE_SIZE / f64::from(self.tile_size)))
    }

    /// The side of one tile at a zoom, in Web Mercator metres.
    fn tile_span(&self, z: u8) -> Result<f64, Error> {
        Ok(self.resolution(z)? * f64::from(self.tile_size))
    }

    /// The square a tile covers, in Web Mercator metres.
    pub fn tile_bounds(&self, tile: TileCoord) -> Bounds {
        let span = self
            .tile_span(tile.z())
            .expect("a tile address always has a valid zoom");
        let min_x = -HALF_CIRCUMFERENCE + f64::from(tile.x()) * span;
        let max_y = HALF_CIRCUMFERENCE - f64::from(tile.y()) * span;
        Bounds {
            min_x,
            min_y: max_y - span,
            max_x: min_x + span,
            max_y,
        }
    }

    /// The tile that holds a Web Mercator position at a zoom, or `None` for
    /// a position outside the grid.
    ///
    /// A position on the line between two tiles belongs to the tile east or
    /// south of the line.
    pub fn tile_at(&self, x: f64, y: f64, z: u8) -> Result<Option<TileCoord>, Error> {
        let span = self.tile_span(z)?;
        let side = f64::from(1u32 << z);
        let column = ((x + HALF_CIRCUMFERENCE) / span).floor();
        let row = ((HALF_CIRCUMFERENCE - y) / span).floor();
        let inside = |index: f64| (0.0..side).contains(&index);
        if !inside(column) || !inside(row) {
            return Ok(None);
        }
        Ok(Some(TileCoord::new(z, column as u32, row as u32)?))
    }

    /// The block of tiles that covers a box at a zoom, by GDAL's rule, or
    /// `None` when the box lies outside the grid.
    ///
    /// GDAL nudges every edge of the box east or south by a thousandth of a
    /// tile before it rounds down. Two things follow:
    ///
    /// - A box that reaches less than a thousandth of a tile into a tile on
    ///   its west or north side does not get that tile.
    /// - A box whose east or south edge ends on a tile line, or less than a
    ///   thousandth of a tile before it, also gets the tile beyond the line.
    pub fn tile_range(&self, bounds: Bounds, z: u8) -> Result<Option<TileRange>, Error> {
        let span = self.tile_span(z)?;
        let side = f64::from(1u32 << z);
        const EPSILON: f64 = 1e-3;
        let index = |position: f64| (position + EPSILON).floor().clamp(0.0, side - 1.0) as u32;

        let min_tile_x = (bounds.min_x + HALF_CIRCUMFERENCE) / span;
        let min_tile_y = (HALF_CIRCUMFERENCE - bounds.max_y) / span;
        let max_tile_x = (bounds.max_x + HALF_CIRCUMFERENCE) / span;
        let max_tile_y = (HALF_CIRCUMFERENCE - bounds.min_y) / span;

        let intersects =
            min_tile_x <= side && max_tile_x >= 0.0 && min_tile_y <= side && max_tile_y >= 0.0;
        if !intersects {
            return Ok(None);
        }
        Ok(Some(TileRange {
            z,
            x_min: index(min_tile_x),
            y_min: index(min_tile_y),
            x_max: index(max_tile_x),
            y_max: index(max_tile_y),
        }))
    }
}

impl Default for TileGrid {
    fn default() -> Self {
        TileGrid {
            tile_size: Self::DEFAULT_TILE_SIZE,
        }
    }
}

/// A block of tiles at one zoom. All four limits are part of the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileRange {
    pub z: u8,
    pub x_min: u32,
    pub y_min: u32,
    pub x_max: u32,
    pub y_max: u32,
}

impl TileRange {
    /// The number of tiles in the block.
    pub fn count(&self) -> u64 {
        u64::from(self.x_max - self.x_min + 1) * u64::from(self.y_max - self.y_min + 1)
    }

    /// Whether a tile is in the block.
    pub fn contains(&self, tile: TileCoord) -> bool {
        tile.z() == self.z
            && (self.x_min..=self.x_max).contains(&tile.x())
            && (self.y_min..=self.y_max).contains(&tile.y())
    }

    /// Every tile in the block, row by row from the north-west corner.
    pub fn tiles(&self) -> impl Iterator<Item = TileCoord> + '_ {
        (self.y_min..=self.y_max).flat_map(move |y| {
            (self.x_min..=self.x_max).map(move |x| {
                TileCoord::new(self.z, x, y).expect("a tile range only holds valid tiles")
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f64 = 20037508.342789244;

    fn tile(z: u8, x: u32, y: u32) -> TileCoord {
        TileCoord::new(z, x, y).unwrap()
    }

    /// A box given in tile units at a zoom: columns from the west, rows from
    /// the north.
    fn tile_units(z: u8, west: f64, north: f64, east: f64, south: f64) -> Bounds {
        let span = 2.0 * H / f64::from(1u32 << z);
        Bounds::new(
            -H + west * span,
            H - south * span,
            -H + east * span,
            H - north * span,
        )
    }

    fn range(
        z: u8,
        x: std::ops::RangeInclusive<u32>,
        y: std::ops::RangeInclusive<u32>,
    ) -> Option<TileRange> {
        Some(TileRange {
            z,
            x_min: *x.start(),
            y_min: *y.start(),
            x_max: *x.end(),
            y_max: *y.end(),
        })
    }

    #[test]
    fn the_grid_has_the_standard_constants() {
        assert_eq!(HALF_CIRCUMFERENCE, H);
        // The standard matrix has tiles of 256 pixels.
        let grid = TileGrid::new(256).unwrap();
        assert_eq!(grid.tile_size(), 256);
        assert_eq!(grid.resolution(0).unwrap(), 156543.03392804097);
        assert_eq!(grid.resolution(1).unwrap(), 156543.03392804097 / 2.0);
        assert!((grid.resolution(12).unwrap() - 38.21851414258813).abs() < 1e-12);
        assert_eq!(grid.resolution(31), Err(Error::InvalidZoom(31)));
        assert_eq!(TileGrid::new(0), Err(Error::InvalidTileSize(0)));
    }

    #[test]
    fn the_default_grid_has_tiles_of_512_pixels() {
        let grid = TileGrid::default();
        assert_eq!(TileGrid::DEFAULT_TILE_SIZE, 512);
        assert_eq!(grid.tile_size(), 512);
        assert_eq!(grid, TileGrid::new(512).unwrap());
        // Tiles twice as wide have pixels half the size, at every zoom: the
        // world is one tile at zoom 0, with 512 pixels where there were 256.
        assert_eq!(grid.resolution(0).unwrap(), 156543.03392804097 / 2.0);
        assert_eq!(grid.resolution(1).unwrap(), 156543.03392804097 / 4.0);
        assert!((grid.resolution(11).unwrap() - 38.21851414258813).abs() < 1e-12);
    }

    #[test]
    fn a_larger_tile_has_smaller_pixels_but_covers_the_same_ground() {
        let small = TileGrid::new(256).unwrap();
        let large = TileGrid::new(512).unwrap();
        assert_eq!(large.resolution(11).unwrap(), small.resolution(12).unwrap());
        for t in [tile(0, 0, 0), tile(5, 17, 9), tile(12, 1171, 1566)] {
            assert_eq!(large.tile_bounds(t), small.tile_bounds(t));
        }
    }

    #[test]
    fn tile_bounds_are_the_known_squares() {
        let grid = TileGrid::default();
        assert_eq!(grid.tile_bounds(tile(0, 0, 0)), Bounds::new(-H, -H, H, H));
        // Zoom 1: four quarters of the world. Row 0 is the northern half.
        assert_eq!(
            grid.tile_bounds(tile(1, 0, 0)),
            Bounds::new(-H, 0.0, 0.0, H)
        );
        assert_eq!(grid.tile_bounds(tile(1, 1, 0)), Bounds::new(0.0, 0.0, H, H));
        assert_eq!(
            grid.tile_bounds(tile(1, 0, 1)),
            Bounds::new(-H, -H, 0.0, 0.0)
        );
        assert_eq!(
            grid.tile_bounds(tile(1, 1, 1)),
            Bounds::new(0.0, -H, H, 0.0)
        );
        // The last tile of a deep zoom ends at the grid's corner.
        let last = grid.tile_bounds(tile(20, (1 << 20) - 1, (1 << 20) - 1));
        assert!((last.max_x - H).abs() < 1e-6 && (last.min_y + H).abs() < 1e-6);
    }

    #[test]
    fn known_places_fall_in_their_known_tiles() {
        let grid = TileGrid::new(256).unwrap();
        // Washington DC, 77.0369 W 38.9072 N. PROJ puts it at this Web
        // Mercator position (crates/proj/tests/reference/webmerc.txt).
        let (x, y) = (-8575708.480292337, 4708387.472702678);
        assert_eq!(grid.tile_at(x, y, 0).unwrap(), Some(tile(0, 0, 0)));
        assert_eq!(grid.tile_at(x, y, 1).unwrap(), Some(tile(1, 0, 0)));
        assert_eq!(grid.tile_at(x, y, 11).unwrap(), Some(tile(11, 585, 783)));
        assert_eq!(grid.tile_at(x, y, 12).unwrap(), Some(tile(12, 1171, 1566)));
        // The same tiles whatever the tile size.
        let large = TileGrid::new(512).unwrap();
        assert_eq!(large.tile_at(x, y, 11).unwrap(), Some(tile(11, 585, 783)));
    }

    #[test]
    fn positions_on_lines_and_outside_the_grid() {
        let grid = TileGrid::default();
        // The middle of the world is on two lines: it belongs east and south.
        assert_eq!(grid.tile_at(0.0, 0.0, 1).unwrap(), Some(tile(1, 1, 1)));
        // The north-west corner belongs to the first tile.
        assert_eq!(grid.tile_at(-H, H, 5).unwrap(), Some(tile(5, 0, 0)));
        // One metre inside the south-east corner is the last tile.
        assert_eq!(
            grid.tile_at(H - 1.0, -H + 1.0, 3).unwrap(),
            Some(tile(3, 7, 7))
        );
        // The east and south edges themselves, and beyond, are outside.
        assert_eq!(grid.tile_at(H, 0.0, 3).unwrap(), None);
        assert_eq!(grid.tile_at(0.0, -H, 3).unwrap(), None);
        assert_eq!(grid.tile_at(-H - 1.0, 0.0, 3).unwrap(), None);
        assert_eq!(grid.tile_at(0.0, H + 1.0, 3).unwrap(), None);
        assert_eq!(grid.tile_at(f64::NAN, 0.0, 3).unwrap(), None);
        assert_eq!(grid.tile_at(0.0, 0.0, 31), Err(Error::InvalidZoom(31)));
    }

    #[test]
    fn a_box_gets_the_tiles_it_covers() {
        let grid = TileGrid::new(256).unwrap();
        // Inside one tile.
        assert_eq!(
            grid.tile_range(tile_units(3, 2.3, 5.1, 2.7, 5.9), 3)
                .unwrap(),
            range(3, 2..=2, 5..=5)
        );
        // Across several tiles.
        assert_eq!(
            grid.tile_range(tile_units(3, 1.5, 0.9, 4.2, 3.01), 3)
                .unwrap(),
            range(3, 1..=4, 0..=3)
        );
        // At zoom 0 there is only one tile.
        assert_eq!(
            grid.tile_range(tile_units(3, 1.5, 0.9, 4.2, 3.01), 0)
                .unwrap(),
            range(0, 0..=0, 0..=0)
        );
        // The same box three zooms deeper covers eight times the columns.
        assert_eq!(
            grid.tile_range(tile_units(3, 2.3, 5.1, 2.7, 5.9), 6)
                .unwrap(),
            range(6, 18..=21, 40..=47)
        );
        // The tile size does not change which tiles a box covers.
        let large = TileGrid::new(512).unwrap();
        assert_eq!(
            large
                .tile_range(tile_units(3, 1.5, 0.9, 4.2, 3.01), 3)
                .unwrap(),
            range(3, 1..=4, 0..=3)
        );
    }

    #[test]
    fn box_edges_near_tile_lines_follow_gdals_rule() {
        let grid = TileGrid::default();
        let columns = |west: f64, east: f64| {
            let r = grid
                .tile_range(tile_units(3, west, 4.5, east, 4.6), 3)
                .unwrap()
                .unwrap();
            (r.x_min, r.x_max)
        };
        let rows = |north: f64, south: f64| {
            let r = grid
                .tile_range(tile_units(3, 4.5, north, 4.6, south), 3)
                .unwrap()
                .unwrap();
            (r.y_min, r.y_max)
        };
        // A box that is exactly tile 2 also gets tile 3: its far edge is on
        // the line.
        assert_eq!(columns(2.0, 3.0), (2, 3));
        assert_eq!(rows(2.0, 3.0), (2, 3));
        // The far edge just before the line, within a thousandth of a tile.
        assert_eq!(columns(2.2, 2.9995), (2, 3));
        assert_eq!(rows(2.2, 2.9995), (2, 3));
        // The far edge further before the line stays in tile 2.
        assert_eq!(columns(2.2, 2.998), (2, 2));
        assert_eq!(rows(2.2, 2.998), (2, 2));
        // The near edge within a thousandth of a tile before the line does
        // not get the tile it barely touches.
        assert_eq!(columns(1.9995, 2.5), (2, 2));
        assert_eq!(rows(1.9995, 2.5), (2, 2));
        // The near edge further before the line does.
        assert_eq!(columns(1.998, 2.5), (1, 2));
        assert_eq!(rows(1.998, 2.5), (1, 2));
    }

    #[test]
    fn boxes_at_and_beyond_the_edge_of_the_world() {
        let grid = TileGrid::default();
        // The whole world.
        assert_eq!(
            grid.tile_range(Bounds::new(-H, -H, H, H), 3).unwrap(),
            range(3, 0..=7, 0..=7)
        );
        // Larger than the world: cut back to it.
        assert_eq!(
            grid.tile_range(Bounds::new(-3.0 * H, -3.0 * H, 3.0 * H, 3.0 * H), 3)
                .unwrap(),
            range(3, 0..=7, 0..=7)
        );
        // Partly off the west and north sides.
        assert_eq!(
            grid.tile_range(tile_units(3, -1.5, -2.0, 0.5, 1.5), 3)
                .unwrap(),
            range(3, 0..=0, 0..=1)
        );
        // Entirely off one side: nothing.
        assert_eq!(
            grid.tile_range(tile_units(3, -3.0, 1.0, -1.0, 2.0), 3)
                .unwrap(),
            None
        );
        assert_eq!(
            grid.tile_range(tile_units(3, 9.0, 1.0, 10.0, 2.0), 3)
                .unwrap(),
            None
        );
        assert_eq!(
            grid.tile_range(tile_units(3, 1.0, -3.0, 2.0, -1.0), 3)
                .unwrap(),
            None
        );
        assert_eq!(
            grid.tile_range(tile_units(3, 1.0, 9.0, 2.0, 10.0), 3)
                .unwrap(),
            None
        );
        // Touching the east edge from outside counts as touching, by GDAL's
        // rule, and gives the last column.
        assert_eq!(
            grid.tile_range(tile_units(3, 8.0, 1.2, 9.0, 1.8), 3)
                .unwrap(),
            range(3, 7..=7, 1..=1)
        );
        // Not a number: nothing.
        assert_eq!(
            grid.tile_range(Bounds::new(f64::NAN, 0.0, 1.0, 1.0), 3)
                .unwrap(),
            None
        );
        assert_eq!(
            grid.tile_range(Bounds::new(-H, -H, H, H), 31),
            Err(Error::InvalidZoom(31))
        );
    }

    #[test]
    fn a_range_lists_and_counts_its_tiles() {
        let r = TileRange {
            z: 4,
            x_min: 3,
            y_min: 7,
            x_max: 5,
            y_max: 8,
        };
        assert_eq!(r.count(), 6);
        let tiles: Vec<TileCoord> = r.tiles().collect();
        assert_eq!(
            tiles,
            vec![
                tile(4, 3, 7),
                tile(4, 4, 7),
                tile(4, 5, 7),
                tile(4, 3, 8),
                tile(4, 4, 8),
                tile(4, 5, 8)
            ]
        );
        assert!(r.contains(tile(4, 5, 8)));
        assert!(!r.contains(tile(4, 6, 8)));
        assert!(!r.contains(tile(4, 3, 6)));
        assert!(!r.contains(tile(5, 3, 7)));
        // The deepest zoom's whole grid does not overflow the count.
        let whole = TileRange {
            z: 30,
            x_min: 0,
            y_min: 0,
            x_max: (1 << 30) - 1,
            y_max: (1 << 30) - 1,
        };
        assert_eq!(whole.count(), 1 << 60);
    }
}
