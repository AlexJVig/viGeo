//! The zoom level that matches a raster's own pixels.
//!
//! "Full detail" is the first zoom whose pixels are at least as small as the
//! raster's smallest pixels, measured on the tile grid. Nothing the raster
//! shows is lost at that zoom, at the price of enlarging the raster a little.
//!
//! This is not GDAL's default. `gdal raster tile` picks the zoom whose pixel
//! size is nearest to the raster's, which can be the coarser neighbor. When
//! comparing with GDAL, give it the zoom range explicitly.

use vigeo_core::{Bounds, GeoTransform, Projection};

use crate::{Error, MAX_ZOOM, TileGrid};

/// How close two pixel sizes must be to count as equal. `gdal raster tile`
/// uses the same margin when it compares resolutions.
const EPSILON: f64 = 1e-8;

/// The first zoom whose pixels are no larger than `pixel_size`, in Web
/// Mercator metres.
///
/// A pixel size coarser than zoom 0 gives zoom 0.
pub fn full_detail_zoom(grid: &TileGrid, pixel_size: f64) -> Result<u8, Error> {
    if !(pixel_size.is_finite() && pixel_size > 0.0) {
        return Err(Error::InvalidPixelSize(pixel_size));
    }
    for z in 0..=MAX_ZOOM {
        let resolution = grid.resolution(z)?;
        if resolution <= pixel_size || (resolution - pixel_size) / pixel_size <= EPSILON {
            return Ok(z);
        }
    }
    Err(Error::TooFine(pixel_size))
}

/// The deepest zoom, no deeper than `deepest`, at which a box is no wider
/// and no taller than one tile.
///
/// Further out the box only gets smaller than a tile, so this is where a
/// set of zoom levels can stop. `bounds` is in Web Mercator metres. A box
/// larger than the whole grid gives zoom 0.
pub fn fitting_zoom(grid: &TileGrid, bounds: Bounds, deepest: u8) -> Result<u8, Error> {
    let longest = (bounds.max_x - bounds.min_x).max(bounds.max_y - bounds.min_y);
    for z in (0..=deepest).rev() {
        let span = grid.resolution(z)? * f64::from(grid.tile_size());
        if longest <= span * (1.0 + EPSILON) {
            return Ok(z);
        }
    }
    Ok(0)
}

/// The number of sample points along each side of the raster.
const SAMPLES: u32 = 9;

/// The smallest size of the raster's pixels once they are on the tile grid.
///
/// A raster's pixels do not keep one size when it is reprojected: on Web
/// Mercator a raster's pixels grow towards the pole. This measures one pixel
/// step across and one down at a 9 by 9 lattice of points over the raster,
/// corners and edges included, and returns the smallest, in the target
/// projection's metres. It returns `None` when no sample can be projected.
///
/// `source` is the raster's own projection and `target` is the tile grid's.
/// Both are taken to be on the same datum.
pub fn finest_pixel_size(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    source: &dyn Projection,
    target: &dyn Projection,
) -> Option<f64> {
    let (width, height) = size;
    if width == 0 || height == 0 {
        return None;
    }
    let lattice =
        |i: u32, extent: u32| f64::from(i) * f64::from(extent - 1) / f64::from(SAMPLES - 1);

    let mut finest: Option<f64> = None;
    for row in 0..SAMPLES {
        for column in 0..SAMPLES {
            let pixel = lattice(column, width);
            let line = lattice(row, height);
            // This corner of the pixel, the next one across and the next
            // one down.
            let mut points =
                [(pixel, line), (pixel + 1.0, line), (pixel, line + 1.0)].map(|(p, l)| {
                    let (x, y) = geo_transform.apply(p, l);
                    [x, y]
                });
            source.inverse(&mut points);
            target.forward(&mut points);
            let [here, across, down] = points;
            for step in [across, down] {
                // Not `hypot`, which gives other last digits on other systems.
                // These are pixel sizes in metres, far from overflow, and the
                // square root is exact everywhere.
                let (dx, dy) = (step[0] - here[0], step[1] - here[1]);
                let length = (dx * dx + dy * dy).sqrt();
                if length.is_finite() && length > 0.0 {
                    finest = Some(finest.map_or(length, |best| best.min(length)));
                }
            }
        }
    }
    finest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_detail_is_the_first_zoom_at_least_as_fine() {
        let grid = TileGrid::default();
        // Tiles of 512 pixels: zoom 10 has 76.4 m pixels and zoom 11 has
        // 38.2 m pixels.
        assert_eq!(full_detail_zoom(&grid, 53.7), Ok(11));
        assert_eq!(full_detail_zoom(&grid, 76.0), Ok(11));
        assert_eq!(full_detail_zoom(&grid, 38.3), Ok(11));
        assert_eq!(full_detail_zoom(&grid, 38.2), Ok(12));
        assert_eq!(full_detail_zoom(&grid, 77.0), Ok(10));
        // A pixel size that is exactly a zoom's own gets that zoom, also
        // when it is off by rounding.
        let zoom_11 = grid.resolution(11).unwrap();
        assert_eq!(full_detail_zoom(&grid, zoom_11), Ok(11));
        assert_eq!(full_detail_zoom(&grid, zoom_11 * (1.0 - 1e-12)), Ok(11));
        assert_eq!(full_detail_zoom(&grid, zoom_11 * (1.0 - 1e-6)), Ok(12));
    }

    #[test]
    fn full_detail_at_the_ends_of_the_grid() {
        let grid = TileGrid::default();
        // Coarser than the whole world in one tile.
        assert_eq!(full_detail_zoom(&grid, 1.0e9), Ok(0));
        assert_eq!(full_detail_zoom(&grid, grid.resolution(0).unwrap()), Ok(0));
        // The deepest zoom, and finer than the grid goes.
        assert_eq!(
            full_detail_zoom(&grid, grid.resolution(30).unwrap()),
            Ok(30)
        );
        assert_eq!(full_detail_zoom(&grid, 1.0e-5), Err(Error::TooFine(1.0e-5)));
        // Not a pixel size.
        assert_eq!(
            full_detail_zoom(&grid, 0.0),
            Err(Error::InvalidPixelSize(0.0))
        );
        assert_eq!(
            full_detail_zoom(&grid, -5.0),
            Err(Error::InvalidPixelSize(-5.0))
        );
        assert!(full_detail_zoom(&grid, f64::NAN).is_err());
        assert!(full_detail_zoom(&grid, f64::INFINITY).is_err());
    }

    #[test]
    fn larger_tiles_reach_full_detail_one_zoom_earlier() {
        // Tiles of 256 pixels: zoom 11 has 76.4 m pixels and zoom 12 has
        // 38.2 m pixels.
        let small = TileGrid::new(256).unwrap();
        assert_eq!(full_detail_zoom(&small, 53.7), Ok(12));
        assert_eq!(full_detail_zoom(&small, 76.0), Ok(12));
        assert_eq!(full_detail_zoom(&small, 38.3), Ok(12));
        assert_eq!(full_detail_zoom(&small, 38.2), Ok(13));
        assert_eq!(full_detail_zoom(&small, 77.0), Ok(11));
        let large = TileGrid::new(512).unwrap();
        assert_eq!(full_detail_zoom(&large, 53.7), Ok(11));
        assert_eq!(full_detail_zoom(&large, 77.0), Ok(10));
        // The default is the larger one.
        assert_eq!(full_detail_zoom(&TileGrid::default(), 53.7), Ok(11));
        assert_eq!(full_detail_zoom(&TileGrid::default(), 77.0), Ok(10));
    }

    #[test]
    fn the_zoom_levels_stop_where_the_box_fits_in_one_tile() {
        let grid = TileGrid::default();
        // The Washington sectional: 924 km wide and 675 km tall. A tile is
        // 1252 km wide at zoom 5 and 626 km at zoom 6.
        let chart = Bounds::new(-8_899_900.0, 4_231_300.0, -7_976_300.0, 4_906_000.0);
        assert_eq!(fitting_zoom(&grid, chart, 11), Ok(5));
        // The tile size does not change the ground a tile covers: the same
        // chart on tiles of 256 pixels, with their deeper top zoom.
        assert_eq!(fitting_zoom(&TileGrid::new(256).unwrap(), chart, 12), Ok(5));
        // The taller side counts as much as the wider one.
        let tall = Bounds::new(0.0, 0.0, 10.0, 924_000.0);
        assert_eq!(fitting_zoom(&grid, tall, 11), Ok(5));
        // Never deeper than asked, however small the box.
        let small = Bounds::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(fitting_zoom(&grid, small, 11), Ok(11));
        assert_eq!(fitting_zoom(&grid, small, 0), Ok(0));
        // A box exactly one tile wide fits that tile's zoom. A tile is 512
        // pixels wide here.
        let span = grid.resolution(7).unwrap() * 512.0;
        assert_eq!(
            fitting_zoom(&grid, Bounds::new(0.0, 0.0, span, 1.0), 11),
            Ok(7)
        );
        assert_eq!(
            fitting_zoom(&grid, Bounds::new(0.0, 0.0, span * 1.001, 1.0), 11),
            Ok(6)
        );
        // Larger than the world, and a zoom the grid does not have.
        let huge = Bounds::new(-1.0e9, -1.0e9, 1.0e9, 1.0e9);
        assert_eq!(fitting_zoom(&grid, huge, 11), Ok(0));
        assert_eq!(fitting_zoom(&grid, small, 31), Err(Error::InvalidZoom(31)));
    }

    /// A stand-in projection: "geographic" and "projected" positions differ
    /// by a factor in each direction.
    struct Scale(f64, f64);

    impl Projection for Scale {
        fn forward(&self, points: &mut [[f64; 2]]) {
            for p in points {
                *p = [p[0] * self.0, p[1] * self.1];
            }
        }

        fn inverse(&self, points: &mut [[f64; 2]]) {
            for p in points {
                *p = [p[0] / self.0, p[1] / self.1];
            }
        }
    }

    /// A stand-in whose pixels grow towards the east: x becomes x squared.
    struct Growing;

    impl Projection for Growing {
        fn forward(&self, points: &mut [[f64; 2]]) {
            for p in points {
                *p = [p[0] * p[0], p[1] * 1000.0];
            }
        }

        fn inverse(&self, _points: &mut [[f64; 2]]) {
            unreachable!("the target projection is only used forward");
        }
    }

    /// A stand-in that cannot project anything.
    struct Nowhere;

    impl Projection for Nowhere {
        fn forward(&self, points: &mut [[f64; 2]]) {
            points.fill([f64::NAN; 2]);
        }

        fn inverse(&self, points: &mut [[f64; 2]]) {
            points.fill([f64::NAN; 2]);
        }
    }

    const TEN_METRE_PIXELS: GeoTransform = GeoTransform {
        xorig: 100.0,
        xscale: 10.0,
        xrot: 0.0,
        yorig: 500.0,
        yrot: 0.0,
        yscale: -10.0,
    };

    #[test]
    fn the_finest_pixel_is_the_smaller_of_the_two_directions() {
        // Ten-metre pixels become 20 m across and 30 m down.
        let finest = finest_pixel_size(
            (50, 40),
            &TEN_METRE_PIXELS,
            &Scale(1.0, 1.0),
            &Scale(2.0, 3.0),
        );
        assert!((finest.unwrap() - 20.0).abs() < 1e-9);
        let finest = finest_pixel_size(
            (50, 40),
            &TEN_METRE_PIXELS,
            &Scale(1.0, 1.0),
            &Scale(3.0, 2.0),
        );
        assert!((finest.unwrap() - 20.0).abs() < 1e-9);
        // The source projection is undone first.
        let finest = finest_pixel_size(
            (50, 40),
            &TEN_METRE_PIXELS,
            &Scale(5.0, 5.0),
            &Scale(2.0, 3.0),
        );
        assert!((finest.unwrap() - 4.0).abs() < 1e-9);
    }

    #[test]
    fn the_finest_pixel_is_found_at_the_edge_where_it_is() {
        // x runs from 100 to 600. Squared, the first pixel step is
        // 110 * 110 - 100 * 100 = 2100, and every later one is longer.
        let finest = finest_pixel_size((50, 40), &TEN_METRE_PIXELS, &Scale(1.0, 1.0), &Growing);
        assert!((finest.unwrap() - 2100.0).abs() < 1e-6);
    }

    #[test]
    fn nothing_to_measure_gives_nothing() {
        let any = Scale(1.0, 1.0);
        assert_eq!(
            finest_pixel_size((50, 40), &TEN_METRE_PIXELS, &any, &Nowhere),
            None
        );
        assert_eq!(
            finest_pixel_size((50, 40), &TEN_METRE_PIXELS, &Nowhere, &any),
            None
        );
        assert_eq!(
            finest_pixel_size((0, 40), &TEN_METRE_PIXELS, &any, &any),
            None
        );
        // A raster of a single pixel can still be measured.
        let one = finest_pixel_size((1, 1), &TEN_METRE_PIXELS, &any, &Scale(2.0, 3.0));
        assert!((one.unwrap() - 20.0).abs() < 1e-9);
    }
}
