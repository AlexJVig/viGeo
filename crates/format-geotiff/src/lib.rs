//! Reads rasters from GeoTIFF files. Implements the raster source.
//!
//! The reader handles what FAA charts and USGS 3DEP elevation files need. It
//! reads classic TIFF. A pixel is one 8-bit palette index, or three 8-bit
//! samples side by side: red, green and blue. These are stored in strips or
//! in tiles, with no compression or LZW and no predictor. Or a pixel is one
//! 32-bit float, stored in tiles with LZW and the floating-point predictor,
//! and given bit for bit. The georeferencing is a pixel scale and a tiepoint,
//! or a transformation matrix, which may turn the raster, with GeoTIFF keys.
//! The coordinate system is Lambert Conformal Conic with two standard
//! parallels, or longitude and latitude with no projection. A "no data" value
//! (tag 42113) is given to the caller, and no sample is changed because of it.
//! Only the file's first image is read, so an overview is never read.
//! Anything else is refused with a message that says what was found: BigTIFF,
//! another bit depth or sample format, samples in separate planes, extra
//! samples such as alpha, another compression, another predictor, another
//! projection, and a first image that is a reduced copy of another one.
//!
//! Reads are windowed. A whole image is never held in memory: reading a
//! window needs the caller's buffer, one compressed strip or tile, and one
//! decoded row or tile.
//!
//! The length of a row and the size of a tile come from the file's header,
//! and the reader has only the file's word for them. A read holds them
//! against the strip's or the tile's stored data first. Where the data cannot
//! fill them, the read gives [`Error::Malformed`], and takes no memory for
//! the row or the tile. LZW data that could fill them may still decode to
//! less. So the memory for decoded LZW data is taken as the data fills it: a
//! megabyte at most at first, and then twice as much each time that the data
//! goes on, up to the length of the row or the size of the tile.
//!
//! The number of values of a tag is the file's word too. An open reads of
//! each tag only the values that it uses, however many the tag names. A
//! "no data" text of more than 1,024 bytes is refused.

mod color;
mod error;
mod geokeys;
mod geotransform;
mod predictor;
mod reader;
mod srs;
mod tiff;

pub use error::Error;
pub use reader::GeoTiffReader;
