//! Raster types and the raster source interface.

use crate::{Crs, GeoTransform};

/// A rectangle of pixels inside a raster.
///
/// The fields are GDAL's `nXOff`, `nYOff`, `nXSize` and `nYSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub x_off: u32,
    pub y_off: u32,
    pub x_size: u32,
    pub y_size: u32,
}

impl Window {
    pub fn new(x_off: u32, y_off: u32, x_size: u32, y_size: u32) -> Self {
        Window {
            x_off,
            y_off,
            x_size,
            y_size,
        }
    }

    /// The number of pixels in the window.
    pub fn pixel_count(&self) -> u64 {
        u64::from(self.x_size) * u64::from(self.y_size)
    }
}

/// The type of one sample. The names follow GDAL's `GDALDataType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataType {
    /// GDAL's `GDT_Byte`: 8 bits, unsigned.
    Byte,
    /// GDAL's `GDT_Float32`: 32 bits, IEEE floating point.
    Float32,
}

impl DataType {
    /// The size of one sample in bytes.
    pub fn size_bytes(self) -> usize {
        match self {
            DataType::Byte => 1,
            DataType::Float32 => 4,
        }
    }

    /// GDAL's name for the type, as `gdalinfo` prints it.
    pub fn gdal_name(self) -> &'static str {
        match self {
            DataType::Byte => "Byte",
            DataType::Float32 => "Float32",
        }
    }
}

/// What a band's values mean. The names follow GDAL's `GDALColorInterp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorInterp {
    /// GDAL's `GCI_PaletteIndex`: each value is an index into a color table.
    PaletteIndex,
    /// GDAL's `GCI_RedBand`: the red band of a color image. A source with
    /// four bands whose first is red holds red, green, blue and alpha.
    Red,
    /// GDAL's `GCI_GrayIndex`: a band of one value that is not a palette
    /// index, such as a height.
    Gray,
}

impl ColorInterp {
    /// GDAL's name for the interpretation, as `gdalinfo` prints it.
    pub fn gdal_name(self) -> &'static str {
        match self {
            ColorInterp::PaletteIndex => "Palette",
            ColorInterp::Red => "Red",
            ColorInterp::Gray => "Gray",
        }
    }
}

/// A color table: one RGBA entry per palette index, 8 bits per channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorTable {
    pub entries: Vec<[u8; 4]>,
}

/// Something pixels can be read from, one window at a time.
///
/// Algorithms take this interface, never a concrete format. A source never
/// needs the whole raster in memory: `read_window` fills a buffer the caller
/// owns, so memory use follows the window.
pub trait RasterSource {
    type Error: std::error::Error;

    /// Width and height in pixels.
    fn size(&self) -> (u32, u32);

    /// The number of bands.
    fn band_count(&self) -> u32;

    /// The type of every sample.
    fn data_type(&self) -> DataType;

    /// What the first band's values mean.
    fn color_interp(&self) -> ColorInterp;

    /// The color table, if the values are palette indexes.
    fn color_table(&self) -> Option<&ColorTable>;

    /// The transform from pixel positions to georeferenced positions.
    fn geo_transform(&self) -> Option<GeoTransform>;

    /// The coordinate reference system of the georeferenced positions.
    fn crs(&self) -> Option<&Crs>;

    /// GDAL's `GetNoDataValue`: the value that marks a sample as holding no
    /// data, if the source names one. The samples are never changed.
    fn no_data_value(&self) -> Option<f64> {
        None
    }

    /// Reads a window of pixels into `buf`.
    ///
    /// `buf` receives the window row by row, with the bands of a pixel next
    /// to each other and each sample in the machine's byte order. Its length
    /// must be `x_size * y_size * band_count * data_type.size_bytes()`.
    fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Self::Error>;
}
