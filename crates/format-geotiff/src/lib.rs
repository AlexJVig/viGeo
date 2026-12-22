//! Reads rasters from GeoTIFF files. Implements the raster source.
//!
//! The reader handles what FAA charts need. It reads classic TIFF, stored in
//! strips or in tiles, with no compression or LZW and no predictor. A pixel
//! is one 8-bit palette index, or three 8-bit samples side by side: red,
//! green and blue. The georeferencing is a pixel scale and a tiepoint, or a
//! transformation matrix, which may turn the raster, with GeoTIFF keys. The
//! one projection it knows is Lambert Conformal Conic with two standard
//! parallels. Anything else is refused with a message that says what was
//! found: BigTIFF, a bit depth other than 8, samples in separate planes,
//! extra samples such as alpha, another compression, a predictor, and
//! another projection.
//!
//! Reads are windowed. A whole image is never held in memory: reading a
//! window needs the caller's buffer, one compressed strip or tile, and one
//! decoded row or tile.

mod color;
mod error;
mod geokeys;
mod geotransform;
mod reader;
mod srs;
mod tiff;

pub use error::Error;
pub use reader::GeoTiffReader;
