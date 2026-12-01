//! Palette to full color.

use vigeo_core::{ColorInterp, ColorTable, Crs, DataType, GeoTransform, RasterSource, Window};

use crate::Error;

/// A palette source seen as a full color source.
///
/// It wraps a source with one band of palette indexes and presents four
/// bands: red, green, blue and alpha. Each window is read from the wrapped
/// source as indexes and expanded on the way out, so memory still follows
/// the window. An index beyond the color table becomes transparent black.
pub struct ExpandPalette<S> {
    source: S,
    colors: [[u8; 4]; 256],
    /// The window's indexes, before they are expanded.
    indexes: Vec<u8>,
}

impl<S: RasterSource> ExpandPalette<S> {
    pub fn new(source: S) -> Result<Self, Error<S::Error>> {
        if source.band_count() != 1
            || source.data_type() != DataType::Byte
            || source.color_interp() != ColorInterp::PaletteIndex
        {
            return Err(Error::NotPalette(
                "the source must have one band of 8-bit palette indexes".to_string(),
            ));
        }
        let Some(table) = source.color_table() else {
            return Err(Error::NotPalette(
                "the source has no color table".to_string(),
            ));
        };
        let mut colors = [[0u8; 4]; 256];
        for (color, entry) in colors.iter_mut().zip(&table.entries) {
            *color = *entry;
        }
        Ok(ExpandPalette {
            source,
            colors,
            indexes: Vec::new(),
        })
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

impl<S: RasterSource> RasterSource for ExpandPalette<S>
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
        self.indexes.resize(pixels as usize, 0);
        self.source
            .read_window(window, &mut self.indexes)
            .map_err(Error::Source)?;
        for (pixel, index) in buf.as_chunks_mut::<4>().0.iter_mut().zip(&self.indexes) {
            *pixel = self.colors[usize::from(*index)];
        }
        Ok(())
    }
}
