//! Writes tiles into a PMTiles file.
//!
//! PMTiles is one file that holds a whole set of map tiles, laid out so that
//! a viewer can fetch single tiles from it with byte range requests. This
//! crate writes version 3 of the format. There is no reader here.
//!
//! - [`PmTilesWriter`] takes tiles in tile ID order and streams them to the
//!   file. It is also a [`vigeo_core::TileSink`].
//! - [`Description`] is what the file says about itself: the kind of tiles,
//!   the box they cover and the metadata.
//!
//! The layout is written from the PMTiles version 3 specification: the
//! header, the directories with their variable-width numbers, and the
//! metadata. Directories and metadata are gzip streams, framed here as
//! RFC 1952 describes. Only the deflate compression comes from outside,
//! from the `miniz_oxide` crate.
//!
//! The same tiles always give the same bytes.

mod directory;
mod error;
mod gzip;
mod header;
mod writer;

pub use error::Error;
pub use writer::{Description, PmTilesWriter, TileType};
