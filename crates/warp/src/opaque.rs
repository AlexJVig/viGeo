//! Full color with alpha, from a source that has red, green and blue only.

use vigeo_core::{ColorInterp, ColorTable, Crs, DataType, GeoTransform, RasterSource, Window};

use crate::Error;

/// A source of red, green and blue, shown as red, green, blue and alpha,
/// with every pixel opaque.
///
/// The rest of the way to a tile works on four values a pixel, where alpha
/// says which pixels the raster reaches. A raster without alpha is opaque
/// wherever it has pixels.
pub struct Opaque<S> {
    source: S,
}

impl<S: RasterSource> Opaque<S> {
    pub fn new(source: S) -> Result<Self, Error<S::Error>> {
        if source.band_count() != 3
            || source.data_type() != DataType::Byte
            || source.color_interp() != ColorInterp::Red
        {
            return Err(Error::NotColor(
                "the source must have three bands of 8 bits: red, green and blue".to_string(),
            ));
        }
        Ok(Opaque { source })
    }

    /// Gives back the wrapped source.
    pub fn into_inner(self) -> S {
        self.source
    }

    /// The wrapped source, to change its settings in place.
    pub fn source_mut(&mut self) -> &mut S {
        &mut self.source
    }
}

impl<S: RasterSource> RasterSource for Opaque<S>
where
    S::Error: 'static,
{
    type Error = Error<S::Error>;

    fn size(&self) -> (u32, u32) {
        self.source.size()
    }

    fn band_count(&self) -> u32 {
        4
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
        self.source.geo_transform()
    }

    fn crs(&self) -> Option<&Crs> {
        self.source.crs()
    }

    fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Self::Error> {
        let pixels = window.pixel_count();
        if buf.len() as u64 != pixels * 4 {
            return Err(Error::BufferSize {
                expected: pixels * 4,
                found: buf.len(),
            });
        }
        // The window's three values a pixel, before the alpha is added. They
        // are not kept for the next read: a buffer that is used again stays
        // as large as the largest window so far.
        let mut colors = vec![0; pixels as usize * 3];
        self.source
            .read_window(window, &mut colors)
            .map_err(Error::Source)?;
        let colors = colors.as_chunks::<3>().0;
        for (out, [red, green, blue]) in buf.as_chunks_mut::<4>().0.iter_mut().zip(colors) {
            *out = [*red, *green, *blue, 255];
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use vigeo_core::{ColorInterp, ColorTable, Crs, DataType, GeoTransform, RasterSource, Window};

    use super::Opaque;
    use crate::Error;

    /// A raster whose pixel at (x, y) has the bands x, y, x + y, and so on.
    struct Bands(u32);

    impl RasterSource for Bands {
        type Error = Infallible;

        fn size(&self) -> (u32, u32) {
            (20, 10)
        }
        fn band_count(&self) -> u32 {
            self.0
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
        fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Infallible> {
            let mut out = buf.iter_mut();
            for y in window.y_off..window.y_off + window.y_size {
                for x in window.x_off..window.x_off + window.x_size {
                    for band in 0..self.0 {
                        *out.next().unwrap() = [x, y, x + y, 99][band as usize] as u8;
                    }
                }
            }
            Ok(())
        }
    }

    #[test]
    fn every_pixel_gets_its_three_colors_and_full_alpha() {
        let mut source = Opaque::new(Bands(3)).unwrap();
        assert_eq!(source.band_count(), 4);
        assert_eq!(source.size(), (20, 10));
        let mut pixels = vec![0u8; 3 * 2 * 4];
        source
            .read_window(Window::new(5, 7, 3, 2), &mut pixels)
            .unwrap();
        assert_eq!(
            pixels,
            [
                5, 7, 12, 255, 6, 7, 13, 255, 7, 7, 14, 255, //
                5, 8, 13, 255, 6, 8, 14, 255, 7, 8, 15, 255,
            ]
        );
    }

    /// What a window of the three colors reads as, with the alpha.
    fn expected(window: Window) -> Vec<u8> {
        let mut pixels = Vec::new();
        for y in window.y_off..window.y_off + window.y_size {
            for x in window.x_off..window.x_off + window.x_size {
                pixels.extend_from_slice(&[x as u8, y as u8, (x + y) as u8, 255]);
            }
        }
        pixels
    }

    #[test]
    fn a_window_reads_right_after_a_larger_one_and_after_a_smaller_one() {
        let mut source = Opaque::new(Bands(3)).unwrap();
        let large = Window::new(0, 0, 20, 10);
        let small = Window::new(7, 3, 2, 2);
        for window in [large, small, large] {
            let mut pixels = vec![0u8; window.pixel_count() as usize * 4];
            source.read_window(window, &mut pixels).unwrap();
            assert_eq!(pixels, expected(window), "{window:?}");
        }
    }

    #[test]
    fn a_source_that_is_not_three_colors_is_refused() {
        assert!(matches!(Opaque::new(Bands(1)), Err(Error::NotColor(_))));
        assert!(matches!(Opaque::new(Bands(4)), Err(Error::NotColor(_))));
    }

    #[test]
    fn a_buffer_of_the_wrong_size_is_refused() {
        let mut source = Opaque::new(Bands(3)).unwrap();
        let result = source.read_window(Window::new(0, 0, 2, 2), &mut [0u8; 12]);
        assert!(matches!(
            result,
            Err(Error::BufferSize {
                expected: 16,
                found: 12
            })
        ));
    }
}
