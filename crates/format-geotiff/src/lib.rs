//! Reads charts from GeoTIFF files. Implements the raster source.
//!
//! The reader handles what FAA charts have been seen to use: classic TIFF,
//! strips, no compression or LZW, 8-bit palette pixels, and georeferencing by
//! pixel scale, tiepoint and GeoTIFF keys. Anything else is refused with a
//! message that says what was found.
//!
//! Reads are windowed. A whole chart is never held in memory: reading a
//! window needs the caller's buffer, one row of pixels and one compressed
//! strip.

mod color;
mod error;
mod geokeys;
mod geotransform;
mod reader;
mod srs;
mod tiff;

pub use error::Error;
pub use reader::GeoTiffReader;
