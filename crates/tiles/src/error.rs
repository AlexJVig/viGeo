//! The tile crate's error type.

use std::fmt;

/// Why a tile value could not be made.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The zoom is beyond the grid's deepest level.
    InvalidZoom(u8),
    /// The column or row does not exist at that zoom.
    InvalidTile { z: u8, x: u32, y: u32 },
    /// The number is not the ID of a tile on this grid.
    InvalidId(u64),
    /// The tile size is zero.
    InvalidTileSize(u32),
    /// The pixel size is not a positive number.
    InvalidPixelSize(f64),
    /// No zoom on the grid is as fine as the pixel size asks for.
    TooFine(f64),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidZoom(z) => write!(f, "zoom {z} is beyond the grid's deepest level"),
            Error::InvalidTile { z, x, y } => {
                write!(f, "there is no tile at column {x}, row {y} of zoom {z}")
            }
            Error::InvalidId(id) => write!(f, "{id} is not the ID of a tile on this grid"),
            Error::InvalidTileSize(size) => write!(f, "a tile cannot be {size} pixels wide"),
            Error::InvalidPixelSize(size) => write!(f, "a pixel cannot be {size} metres wide"),
            Error::TooFine(size) => write!(
                f,
                "no zoom on the grid has pixels as small as {size} metres"
            ),
        }
    }
}

impl std::error::Error for Error {}
