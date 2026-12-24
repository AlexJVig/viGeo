//! A part of a source, read once and held in memory.
//!
//! Cutting many small windows out of one neighborhood reads the same pixels
//! again and again. With a format that has to decode a whole row to get at
//! part of it, most of the time goes there. [`Held`] reads a larger window
//! once and serves the small ones from memory, and [`source_window`] says
//! which part of a source a target window needs.

use vigeo_core::{
    ColorInterp, ColorTable, Crs, DataType, GeoTransform, Projection, RasterSource, Window,
};

use crate::{Target, source_positions};

/// A source that can keep one window of itself in memory.
///
/// A read that lies inside the held window is served from memory. Any other
/// read goes to the source, as if nothing were held. So holding changes how
/// fast a read is, and never what it returns.
pub struct Held<S> {
    source: S,
    /// What is held: the window and its pixels.
    held: Option<(Window, Vec<u8>)>,
}

impl<S: RasterSource> Held<S> {
    /// Wraps a source. Nothing is held yet.
    pub fn new(source: S) -> Self {
        Held { source, held: None }
    }

    /// Reads a window and holds it, in place of what was held before. The
    /// memory this takes is the window's pixels.
    pub fn hold(&mut self, window: Window) -> Result<(), S::Error> {
        // What was held goes first, so that two windows are never in memory
        // at once. Its buffer is not used again: it would stay as large as
        // the largest window so far.
        self.held = None;
        let mut pixels = vec![0; window.pixel_count() as usize * self.bytes_per_pixel()];
        self.source.read_window(window, &mut pixels)?;
        self.held = Some((window, pixels));
        Ok(())
    }

    /// Lets go of what is held.
    pub fn release(&mut self) {
        self.held = None;
    }

    /// Gives back the wrapped source.
    pub fn into_inner(self) -> S {
        self.source
    }

    fn bytes_per_pixel(&self) -> usize {
        self.source.band_count() as usize * self.source.data_type().size_bytes()
    }
}

impl<S: RasterSource> RasterSource for Held<S> {
    type Error = S::Error;

    fn size(&self) -> (u32, u32) {
        self.source.size()
    }

    fn band_count(&self) -> u32 {
        self.source.band_count()
    }

    fn data_type(&self) -> DataType {
        self.source.data_type()
    }

    fn color_interp(&self) -> ColorInterp {
        self.source.color_interp()
    }

    fn color_table(&self) -> Option<&ColorTable> {
        self.source.color_table()
    }

    fn geo_transform(&self) -> Option<GeoTransform> {
        self.source.geo_transform()
    }

    fn crs(&self) -> Option<&Crs> {
        self.source.crs()
    }

    fn no_data_value(&self) -> Option<f64> {
        self.source.no_data_value()
    }

    fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Self::Error> {
        let bytes_per_pixel = self.bytes_per_pixel();
        let row = window.x_size as usize * bytes_per_pixel;
        let inside = self.held.as_ref().filter(|(held, _)| {
            buf.len() == row * window.y_size as usize
                && window.x_off >= held.x_off
                && window.y_off >= held.y_off
                && u64::from(window.x_off) + u64::from(window.x_size)
                    <= u64::from(held.x_off) + u64::from(held.x_size)
                && u64::from(window.y_off) + u64::from(window.y_size)
                    <= u64::from(held.y_off) + u64::from(held.y_size)
        });
        let Some((held, pixels)) = inside else {
            return self.source.read_window(window, buf);
        };
        if row == 0 {
            return Ok(());
        }
        let held_row = held.x_size as usize * bytes_per_pixel;
        let first = (window.x_off - held.x_off) as usize * bytes_per_pixel;
        for (line, out) in buf.chunks_exact_mut(row).enumerate() {
            let from = ((window.y_off - held.y_off) as usize + line) * held_row + first;
            out.copy_from_slice(&pixels[from..from + row]);
        }
        Ok(())
    }
}

/// The part of a source that a target window needs: the box around where
/// the window's pixels fall in the source, with one pixel more on every
/// side, cut down to the source.
///
/// Only the outermost pixels of the target window are looked up. The rest
/// of the window falls between them in the source, as long as the two
/// projections do not fold the window over. `None` when a position cannot
/// be projected, when the window needs nothing of the source, or when the
/// source's geotransform cannot be inverted.
pub fn source_window(
    source_size: (u32, u32),
    source_geo_transform: &GeoTransform,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
    target: &Target,
) -> Option<Window> {
    if target.width == 0 || target.height == 0 {
        return None;
    }
    // The window's first and last row, and its first and last column.
    let strip = |pixel: u32, line: u32, width: u32, height: u32| {
        let (xorig, yorig) = target
            .geo_transform
            .apply(f64::from(pixel), f64::from(line));
        Target {
            geo_transform: GeoTransform {
                xorig,
                yorig,
                ..target.geo_transform
            },
            width,
            height,
        }
    };
    let strips = [
        strip(0, 0, target.width, 1),
        strip(0, target.height - 1, target.width, 1),
        strip(0, 0, 1, target.height),
        strip(target.width - 1, 0, 1, target.height),
    ];
    let mut least = [f64::INFINITY; 2];
    let mut most = [f64::NEG_INFINITY; 2];
    for strip in &strips {
        let positions = source_positions(
            source_geo_transform,
            source_projection,
            target_projection,
            strip,
        )?;
        for position in positions {
            for axis in 0..2 {
                if !position[axis].is_finite() {
                    return None;
                }
                least[axis] = least[axis].min(position[axis]);
                most[axis] = most[axis].max(position[axis]);
            }
        }
    }
    let sizes = [f64::from(source_size.0), f64::from(source_size.1)];
    let mut first = [0u32; 2];
    let mut count = [0u32; 2];
    for axis in 0..2 {
        let from = (least[axis] - 1.0).floor().max(0.0);
        let to = (most[axis] + 1.0).ceil().min(sizes[axis]);
        if from >= to {
            return None;
        }
        first[axis] = from as u32;
        count[axis] = (to - from) as u32;
    }
    Some(Window::new(first[0], first[1], count[0], count[1]))
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use vigeo_core::{
        ColorInterp, ColorTable, Crs, DataType, GeoTransform, Projection, RasterSource, Window,
    };

    use super::{Held, source_window};
    use crate::Target;

    /// A raster of two bytes a pixel, which counts how often it is read.
    struct Counted {
        width: u32,
        height: u32,
        reads: u32,
    }

    impl Counted {
        /// A pixel's two bytes: its column, and its line.
        fn pixel(pixel: u32, line: u32) -> [u8; 2] {
            [pixel as u8, line as u8]
        }
    }

    impl RasterSource for Counted {
        type Error = Infallible;

        fn size(&self) -> (u32, u32) {
            (self.width, self.height)
        }
        fn band_count(&self) -> u32 {
            2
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
            None
        }
        fn crs(&self) -> Option<&Crs> {
            None
        }
        fn no_data_value(&self) -> Option<f64> {
            Some(-999999.0)
        }
        fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Infallible> {
            self.reads += 1;
            let mut out = buf.as_chunks_mut::<2>().0.iter_mut();
            for line in window.y_off..window.y_off + window.y_size {
                for pixel in window.x_off..window.x_off + window.x_size {
                    *out.next().unwrap() = Counted::pixel(pixel, line);
                }
            }
            Ok(())
        }
    }

    fn read(source: &mut Held<Counted>, window: Window) -> Vec<u8> {
        let mut pixels = vec![0xEE; window.pixel_count() as usize * 2];
        source.read_window(window, &mut pixels).unwrap();
        pixels
    }

    /// What a window of the raster holds.
    fn expected(window: Window) -> Vec<u8> {
        let mut pixels = Vec::new();
        for line in window.y_off..window.y_off + window.y_size {
            for pixel in window.x_off..window.x_off + window.x_size {
                pixels.extend_from_slice(&Counted::pixel(pixel, line));
            }
        }
        pixels
    }

    fn raster() -> Held<Counted> {
        Held::new(Counted {
            width: 40,
            height: 30,
            reads: 0,
        })
    }

    #[test]
    fn the_sources_no_data_value_is_passed_on() {
        assert_eq!(raster().no_data_value(), Some(-999999.0));
    }

    #[test]
    fn reads_inside_the_held_window_come_from_memory() {
        let mut source = raster();
        source.hold(Window::new(10, 5, 20, 15)).unwrap();
        assert_eq!(source.source.reads, 1);
        for window in [
            Window::new(10, 5, 20, 15),
            Window::new(12, 7, 3, 4),
            Window::new(29, 19, 1, 1),
            Window::new(10, 19, 20, 1),
            Window::new(15, 5, 1, 15),
        ] {
            assert_eq!(read(&mut source, window), expected(window), "{window:?}");
        }
        // Not one of them went to the raster.
        assert_eq!(source.source.reads, 1);
    }

    #[test]
    fn reads_that_reach_outside_go_to_the_source_and_are_the_same() {
        let mut source = raster();
        source.hold(Window::new(10, 5, 20, 15)).unwrap();
        let outside = [
            Window::new(9, 5, 2, 2),
            Window::new(29, 5, 2, 2),
            Window::new(10, 4, 2, 2),
            Window::new(10, 19, 2, 2),
            Window::new(0, 0, 40, 30),
            Window::new(35, 25, 5, 5),
        ];
        for (index, window) in outside.into_iter().enumerate() {
            assert_eq!(read(&mut source, window), expected(window), "{window:?}");
            assert_eq!(source.source.reads, 2 + index as u32);
        }
    }

    #[test]
    fn nothing_is_held_at_first_or_after_letting_go() {
        let mut source = raster();
        let window = Window::new(12, 7, 3, 4);
        assert_eq!(read(&mut source, window), expected(window));
        assert_eq!(source.source.reads, 1);
        source.hold(Window::new(10, 5, 20, 15)).unwrap();
        source.release();
        assert_eq!(read(&mut source, window), expected(window));
        assert_eq!(source.source.reads, 3);
    }

    #[test]
    fn a_new_window_takes_the_place_of_the_old_one() {
        let mut source = raster();
        source.hold(Window::new(0, 0, 10, 10)).unwrap();
        source.hold(Window::new(20, 10, 10, 10)).unwrap();
        assert_eq!(source.source.reads, 2);
        let new = Window::new(22, 12, 4, 4);
        assert_eq!(read(&mut source, new), expected(new));
        assert_eq!(source.source.reads, 2);
        let old = Window::new(2, 2, 4, 4);
        assert_eq!(read(&mut source, old), expected(old));
        assert_eq!(source.source.reads, 3);
    }

    #[test]
    fn a_small_window_after_a_large_one_does_not_keep_its_room() {
        let mut source = raster();
        let large = Window::new(0, 0, 40, 30);
        source.hold(large).unwrap();
        assert_eq!(read(&mut source, large), expected(large));
        let small = Window::new(20, 10, 3, 2);
        source.hold(small).unwrap();
        assert_eq!(read(&mut source, small), expected(small));
        // Each came from memory, after one read of the raster.
        assert_eq!(source.source.reads, 2);
        // What is held now takes far less room than the large window did.
        let large_bytes = large.pixel_count() as usize * 2;
        let room = source.held.as_ref().unwrap().1.capacity();
        assert!(room < large_bytes / 10, "{room} bytes of room");
    }

    #[test]
    fn an_empty_read_inside_the_held_window_reads_nothing() {
        let mut source = raster();
        source.hold(Window::new(10, 5, 20, 15)).unwrap();
        assert_eq!(
            read(&mut source, Window::new(12, 7, 0, 4)),
            Vec::<u8>::new()
        );
        assert_eq!(source.source.reads, 1);
    }

    /// A projection that leaves positions as they are.
    struct Same;

    impl Projection for Same {
        fn forward(&self, _points: &mut [[f64; 2]]) {}
        fn inverse(&self, _points: &mut [[f64; 2]]) {}
    }

    /// A projection that cannot place anything west of zero.
    struct EastOnly;

    impl Projection for EastOnly {
        fn forward(&self, points: &mut [[f64; 2]]) {
            for point in points {
                if point[0] < 0.0 {
                    *point = [f64::NAN; 2];
                }
            }
        }
        fn inverse(&self, _points: &mut [[f64; 2]]) {}
    }

    fn north_up(xorig: f64, yorig: f64, size: f64) -> GeoTransform {
        GeoTransform {
            xorig,
            xscale: size,
            xrot: 0.0,
            yorig,
            yrot: 0.0,
            yscale: -size,
        }
    }

    /// The part of a 100 by 80 raster of 10-unit pixels, with its corner at
    /// (0, 800), that a target window needs.
    fn needed(target: &Target, projection: &dyn Projection) -> Option<Window> {
        source_window(
            (100, 80),
            &north_up(0.0, 800.0, 10.0),
            projection,
            &Same,
            target,
        )
    }

    #[test]
    fn a_target_window_needs_the_pixels_under_it_and_one_more_around() {
        // Four pixels of 5 units by three, from (200, 600): their centers
        // lie over source pixels 20 and 21, on lines 20 and 21.
        let target = Target {
            geo_transform: north_up(200.0, 600.0, 5.0),
            width: 4,
            height: 3,
        };
        assert_eq!(needed(&target, &Same), Some(Window::new(19, 19, 4, 4)));
    }

    #[test]
    fn what_is_needed_stops_at_the_edge_of_the_source() {
        // A window that hangs over the raster's north-west corner.
        let target = Target {
            geo_transform: north_up(-100.0, 900.0, 10.0),
            width: 15,
            height: 15,
        };
        assert_eq!(needed(&target, &Same), Some(Window::new(0, 0, 6, 6)));
        // One that holds the whole raster needs all of it.
        let target = Target {
            geo_transform: north_up(-500.0, 1500.0, 100.0),
            width: 20,
            height: 20,
        };
        assert_eq!(needed(&target, &Same), Some(Window::new(0, 0, 100, 80)));
    }

    #[test]
    fn a_window_off_the_source_needs_nothing() {
        let target = Target {
            geo_transform: north_up(5000.0, 600.0, 5.0),
            width: 4,
            height: 3,
        };
        assert_eq!(needed(&target, &Same), None);
        let empty = Target {
            geo_transform: north_up(200.0, 600.0, 5.0),
            width: 0,
            height: 3,
        };
        assert_eq!(needed(&empty, &Same), None);
    }

    #[test]
    fn a_window_that_cannot_be_placed_gives_no_answer() {
        let target = Target {
            geo_transform: north_up(-20.0, 600.0, 10.0),
            width: 6,
            height: 3,
        };
        assert_eq!(needed(&target, &EastOnly), None);
        assert!(needed(&target, &Same).is_some());
    }
}
