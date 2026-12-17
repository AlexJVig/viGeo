//! The warp on small rasters held in memory, with stand-in projections.

use std::convert::Infallible;

use vigeo_core::{
    Bounds, ColorInterp, ColorTable, Crs, DataType, GeoTransform, Projection, RasterSource, Window,
};
use vigeo_warp::{
    Error, ExpandPalette, Target, outline_bounds, outline_bounds_wrapping, warp_near,
};

/// A raster in memory. It remembers which windows were read.
struct Memory {
    width: u32,
    height: u32,
    bands: u32,
    pixels: Vec<u8>,
    geo_transform: Option<GeoTransform>,
    palette: Option<ColorTable>,
    reads: Vec<Window>,
}

impl Memory {
    /// One band whose values count up from 1, row by row.
    fn counting(width: u32, height: u32) -> Self {
        Memory {
            width,
            height,
            bands: 1,
            pixels: (1..=(width * height) as u8).collect(),
            geo_transform: Some(north_up(100.0, 200.0, 10.0)),
            palette: None,
            reads: Vec::new(),
        }
    }
}

impl RasterSource for Memory {
    type Error = Infallible;

    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn band_count(&self) -> u32 {
        self.bands
    }

    fn data_type(&self) -> DataType {
        DataType::Byte
    }

    fn color_interp(&self) -> ColorInterp {
        if self.palette.is_some() {
            ColorInterp::PaletteIndex
        } else {
            ColorInterp::Red
        }
    }

    fn color_table(&self) -> Option<&ColorTable> {
        self.palette.as_ref()
    }

    fn geo_transform(&self) -> Option<GeoTransform> {
        self.geo_transform
    }

    fn crs(&self) -> Option<&Crs> {
        None
    }

    fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Infallible> {
        self.reads.push(window);
        let bands = self.bands as usize;
        let row_bytes = window.x_size as usize * bands;
        for row in 0..window.y_size as usize {
            let start = ((window.y_off as usize + row) * self.width as usize
                + window.x_off as usize)
                * bands;
            buf[row * row_bytes..(row + 1) * row_bytes]
                .copy_from_slice(&self.pixels[start..start + row_bytes]);
        }
        Ok(())
    }
}

/// A geotransform with square pixels and north at the top.
fn north_up(x: f64, y: f64, pixel: f64) -> GeoTransform {
    GeoTransform {
        xorig: x,
        xscale: pixel,
        xrot: 0.0,
        yorig: y,
        yrot: 0.0,
        yscale: -pixel,
    }
}

fn target(x: f64, y: f64, pixel: f64, width: u32, height: u32) -> Target {
    Target {
        geo_transform: north_up(x, y, pixel),
        width,
        height,
    }
}

/// A projection that changes nothing.
struct Same;

impl Projection for Same {
    fn forward(&self, _points: &mut [[f64; 2]]) {}
    fn inverse(&self, _points: &mut [[f64; 2]]) {}
}

/// A projection that multiplies both axes.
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

/// A projection that cannot place anything.
struct Nowhere;

impl Projection for Nowhere {
    fn forward(&self, points: &mut [[f64; 2]]) {
        points.fill([f64::NAN; 2]);
    }

    fn inverse(&self, points: &mut [[f64; 2]]) {
        points.fill([f64::NAN; 2]);
    }
}

fn warp(source: &mut Memory, to: &Target) -> (Vec<u8>, u64) {
    let mut out = vec![0xee; (to.width * to.height * source.bands) as usize];
    let filled = warp_near(source, &Same, &Same, to, &mut out).unwrap();
    (out, filled)
}

#[test]
fn the_same_grid_gives_the_same_pixels() {
    let mut source = Memory::counting(5, 4);
    let (out, filled) = warp(&mut source, &target(100.0, 200.0, 10.0, 5, 4));
    assert_eq!(out, source.pixels);
    assert_eq!(filled, 20);
    assert_eq!(source.reads, vec![Window::new(0, 0, 5, 4)]);
}

#[test]
fn a_shifted_window_reads_only_what_it_needs() {
    let mut source = Memory::counting(5, 4);
    // Two pixels east and one south of the source's corner.
    let (out, filled) = warp(&mut source, &target(120.0, 190.0, 10.0, 5, 4));
    #[rustfmt::skip]
    let expected = vec![
         8,  9, 10, 0, 0,
        13, 14, 15, 0, 0,
        18, 19, 20, 0, 0,
         0,  0,  0, 0, 0,
    ];
    assert_eq!(out, expected);
    assert_eq!(filled, 9);
    assert_eq!(source.reads, vec![Window::new(2, 1, 3, 3)]);
}

#[test]
fn a_window_off_the_source_is_empty_and_reads_nothing() {
    let mut source = Memory::counting(5, 4);
    let (out, filled) = warp(&mut source, &target(1000.0, 200.0, 10.0, 3, 3));
    assert_eq!(out, vec![0; 9]);
    assert_eq!(filled, 0);
    assert!(source.reads.is_empty());
}

#[test]
fn finer_target_pixels_repeat_source_pixels() {
    let mut source = Memory::counting(3, 2);
    let (out, filled) = warp(&mut source, &target(100.0, 200.0, 5.0, 6, 4));
    #[rustfmt::skip]
    let expected = vec![
        1, 1, 2, 2, 3, 3,
        1, 1, 2, 2, 3, 3,
        4, 4, 5, 5, 6, 6,
        4, 4, 5, 5, 6, 6,
    ];
    assert_eq!(out, expected);
    assert_eq!(filled, 24);
}

#[test]
fn coarser_target_pixels_take_the_pixel_under_their_center() {
    let mut source = Memory::counting(6, 4);
    // Each target pixel covers 2 by 2 source pixels. Its center is the
    // corner shared by all four, which belongs to the south-east one.
    let (out, _) = warp(&mut source, &target(100.0, 200.0, 20.0, 3, 2));
    assert_eq!(out, vec![8, 10, 12, 20, 22, 24]);
    // Three times coarser: the center is the middle of the middle pixel.
    let (out, _) = warp(&mut source, &target(100.0, 200.0, 30.0, 2, 1));
    assert_eq!(out, vec![8, 11]);
}

#[test]
fn every_band_of_a_pixel_moves_together() {
    let mut source = Memory::counting(2, 2);
    source.bands = 4;
    source.pixels = (1..=16).collect();
    let (out, filled) = warp(&mut source, &target(110.0, 200.0, 10.0, 2, 1));
    assert_eq!(out, vec![5, 6, 7, 8, 0, 0, 0, 0]);
    assert_eq!(filled, 1);
}

#[test]
fn the_two_projections_are_both_applied() {
    let mut source = Memory::counting(5, 4);
    // The source's own coordinates are 10 times "geographic", and the
    // target's are 2 times. So the target grid is the source grid scaled by
    // one fifth: its corner is at (20, 40) and its pixels are 2 wide.
    let to = target(20.0, 40.0, 2.0, 5, 4);
    let mut out = vec![0; 20];
    let filled = warp_near(
        &mut source,
        &Scale(10.0, 10.0),
        &Scale(2.0, 2.0),
        &to,
        &mut out,
    );
    assert_eq!(filled.unwrap(), 20);
    assert_eq!(out, source.pixels);
}

#[test]
fn positions_that_cannot_be_projected_stay_empty() {
    let mut source = Memory::counting(5, 4);
    let to = target(100.0, 200.0, 10.0, 5, 4);
    let mut out = vec![0xee; 20];
    assert_eq!(
        warp_near(&mut source, &Same, &Nowhere, &to, &mut out).unwrap(),
        0
    );
    assert_eq!(out, vec![0; 20]);
}

#[test]
fn what_cannot_be_warped_is_refused() {
    let to = target(100.0, 200.0, 10.0, 5, 4);

    let mut source = Memory::counting(5, 4);
    let mut short = vec![0; 19];
    let error = warp_near(&mut source, &Same, &Same, &to, &mut short).unwrap_err();
    assert!(
        matches!(
            error,
            Error::BufferSize {
                expected: 20,
                found: 19
            }
        ),
        "{error}"
    );

    let mut bare = Memory::counting(5, 4);
    bare.geo_transform = None;
    let mut out = vec![0; 20];
    let error = warp_near(&mut bare, &Same, &Same, &to, &mut out).unwrap_err();
    assert!(matches!(error, Error::NoGeoreferencing), "{error}");

    let mut flat = Memory::counting(5, 4);
    flat.geo_transform = Some(GeoTransform {
        xscale: 0.0,
        ..north_up(0.0, 0.0, 1.0)
    });
    let error = warp_near(&mut flat, &Same, &Same, &to, &mut out).unwrap_err();
    assert!(matches!(error, Error::NotInvertible), "{error}");

    // A window with no pixels is fine and does nothing.
    let none = target(100.0, 200.0, 10.0, 0, 4);
    let mut source = Memory::counting(5, 4);
    assert_eq!(
        warp_near(&mut source, &Same, &Same, &none, &mut []).unwrap(),
        0
    );
}

fn palette_source() -> Memory {
    let mut source = Memory::counting(3, 2);
    source.pixels = vec![0, 1, 2, 2, 1, 200];
    source.palette = Some(ColorTable {
        entries: vec![[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 128]],
    });
    source
}

#[test]
fn a_palette_is_expanded_to_full_color() {
    let mut expanded = ExpandPalette::new(palette_source()).unwrap();
    assert_eq!(expanded.size(), (3, 2));
    assert_eq!(expanded.band_count(), 4);
    assert_eq!(expanded.data_type(), DataType::Byte);
    assert_eq!(expanded.color_interp(), ColorInterp::Red);
    assert!(expanded.color_table().is_none());
    assert_eq!(expanded.geo_transform(), Some(north_up(100.0, 200.0, 10.0)));

    let mut buf = vec![0xee; 2 * 2 * 4];
    expanded
        .read_window(Window::new(1, 0, 2, 2), &mut buf)
        .unwrap();
    #[rustfmt::skip]
    let expected = vec![
        0, 255, 0, 255,   0, 0, 255, 128,
        0, 255, 0, 255,   0, 0, 0, 0, // index 200 is beyond the table
    ];
    assert_eq!(buf, expected);

    let error = expanded
        .read_window(Window::new(0, 0, 3, 2), &mut buf)
        .unwrap_err();
    assert!(
        matches!(
            error,
            Error::BufferSize {
                expected: 24,
                found: 16
            }
        ),
        "{error}"
    );
    assert_eq!(expanded.into_inner().reads, vec![Window::new(1, 0, 2, 2)]);
}

#[test]
fn only_a_palette_source_can_be_expanded() {
    let refused = |source: Memory| {
        assert!(matches!(
            ExpandPalette::new(source),
            Err(Error::NotPalette(_))
        ));
    };
    refused(Memory::counting(3, 2));
    let mut two_bands = palette_source();
    two_bands.bands = 2;
    refused(two_bands);
}

#[test]
fn an_expanded_palette_warps_with_transparency_outside() {
    let mut expanded = ExpandPalette::new(palette_source()).unwrap();
    // One pixel east of the source's corner, two pixels wide and one high:
    // the first target pixel is index 1, the second is index 2.
    let to = target(110.0, 200.0, 10.0, 3, 1);
    let mut out = vec![0xee; 3 * 4];
    let filled = warp_near(&mut expanded, &Same, &Same, &to, &mut out).unwrap();
    assert_eq!(filled, 2);
    assert_eq!(out, vec![0, 255, 0, 255, 0, 0, 255, 128, 0, 0, 0, 0]);
}

#[test]
fn the_outline_box_follows_both_projections() {
    let gt = north_up(100.0, 200.0, 10.0);
    // A 5 by 4 raster covers x 100 to 150 and y 160 to 200.
    assert_eq!(
        outline_bounds((5, 4), &gt, &Same, &Same),
        Some(Bounds::new(100.0, 160.0, 150.0, 200.0))
    );
    assert_eq!(
        outline_bounds((5, 4), &gt, &Scale(10.0, 10.0), &Scale(3.0, 5.0)),
        Some(Bounds::new(30.0, 80.0, 45.0, 100.0))
    );
    assert_eq!(outline_bounds((5, 4), &gt, &Same, &Nowhere), None);
}

/// A projection whose straight lines come out bent: y grows with the square
/// of the distance from x = 125.
struct Bent;

impl Projection for Bent {
    fn forward(&self, points: &mut [[f64; 2]]) {
        for p in points {
            *p = [p[0], p[1] + (p[0] - 125.0) * (p[0] - 125.0)];
        }
    }

    fn inverse(&self, _points: &mut [[f64; 2]]) {
        unreachable!("the target projection is only used forward");
    }
}

#[test]
fn the_outline_box_sees_sides_that_bend() {
    let gt = north_up(100.0, 200.0, 10.0);
    // The top side runs from x = 100 to x = 150 at y = 200. Bent, its
    // corners rise by 625 and its middle by nothing. The bottom side's
    // middle, at y = 160, stays the lowest point. Corners alone would have
    // missed that: they give 785 as the lowest y.
    let bounds = outline_bounds((5, 4), &gt, &Same, &Bent).unwrap();
    assert_eq!(bounds, Bounds::new(100.0, 160.0, 150.0, 825.0));
}

/// A projection whose x starts over every 100: it runs from -50 up to, but
/// not including, 50, as the web map's x does.
struct Wraps;

impl Projection for Wraps {
    fn forward(&self, points: &mut [[f64; 2]]) {
        for p in points {
            *p = [(p[0] + 50.0).rem_euclid(100.0) - 50.0, p[1]];
        }
    }

    fn inverse(&self, _points: &mut [[f64; 2]]) {
        unreachable!("the target projection is only used forward");
    }
}

#[test]
fn a_raster_across_the_line_where_x_starts_over_gets_a_box_past_it() {
    // It covers x 30 to 70 and y 168 to 200. After the wrap its x runs
    // from -50 to 49, which is the plain box: nearly a whole period wide.
    let gt = north_up(30.0, 200.0, 8.0);
    let plain = outline_bounds((5, 4), &gt, &Same, &Wraps).unwrap();
    assert_eq!((plain.min_x, plain.max_x), (-50.0, 48.0));

    // Moved by a period, the points below zero lie past the line, and the
    // box is the raster's own.
    let bounds = outline_bounds_wrapping((5, 4), &gt, &Same, &Wraps, 100.0).unwrap();
    assert!((bounds.min_x - 30.0).abs() < 1e-9, "{bounds:?}");
    assert!((bounds.max_x - 70.0).abs() < 1e-9, "{bounds:?}");
    assert_eq!((bounds.min_y, bounds.max_y), (plain.min_y, plain.max_y));
}

#[test]
fn a_box_that_is_not_wider_than_half_a_period_is_the_plain_box() {
    // One raster has x on both sides of zero, the other only below it. Each
    // is 40 wide, and neither is moved: the box has the very same numbers
    // as the plain one.
    for gt in [north_up(-20.0, 200.0, 8.0), north_up(-45.0, 200.0, 8.0)] {
        let plain = outline_bounds((5, 4), &gt, &Same, &Wraps).unwrap();
        let bounds = outline_bounds_wrapping((5, 4), &gt, &Same, &Wraps, 100.0).unwrap();
        assert_eq!(bounds, plain);
    }
    // With a projection that does not wrap, too.
    let gt = north_up(100.0, 200.0, 10.0);
    assert_eq!(
        outline_bounds_wrapping((5, 4), &gt, &Same, &Same, 100.0),
        outline_bounds((5, 4), &gt, &Same, &Same)
    );
}

#[test]
fn a_wide_box_is_moved_only_when_that_makes_it_narrower() {
    // This raster is wider than half a period and lies on one side of the
    // line, on both sides of zero. Moving its points below zero by a period
    // makes the box wider, so the plain box stays.
    let gt = north_up(-45.0, 200.0, 17.0);
    let plain = outline_bounds((5, 4), &gt, &Same, &Wraps).unwrap();
    assert!(plain.max_x - plain.min_x > 50.0);
    assert_eq!(
        outline_bounds_wrapping((5, 4), &gt, &Same, &Wraps, 100.0),
        Some(plain)
    );
    // No point can be projected.
    assert_eq!(
        outline_bounds_wrapping((5, 4), &gt, &Same, &Nowhere, 100.0),
        None
    );
}
