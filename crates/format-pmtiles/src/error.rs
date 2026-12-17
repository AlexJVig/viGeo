//! The PMTiles writer's error type.

use std::fmt;

/// Why a PMTiles file could not be written.
#[derive(Debug)]
pub enum Error {
    /// The output could not be written or moved in.
    Io(std::io::Error),
    /// There is no such tile on the grid.
    InvalidTile(vigeo_tiles::Error),
    /// The tile's ID is not above the ID of the tile before it. Tiles must
    /// come in tile ID order, each one once.
    OutOfOrder { z: u8, x: u32, y: u32 },
    /// The tile has no bytes. PMTiles cannot store an empty tile.
    EmptyTile { z: u8, x: u32, y: u32 },
    /// The tile has more bytes than a PMTiles directory can record.
    TileTooLarge { z: u8, x: u32, y: u32 },
    /// No tile was added. A PMTiles file needs at least one.
    NoTiles,
    /// The bounds are not longitudes and latitudes, or the south is north of
    /// the north.
    InvalidBounds,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "the PMTiles file could not be written: {e}"),
            Error::InvalidTile(e) => write!(f, "{e}"),
            Error::OutOfOrder { z, x, y } => {
                write!(f, "tile {z}/{x}/{y} came out of tile ID order, or twice")
            }
            Error::EmptyTile { z, x, y } => write!(f, "tile {z}/{x}/{y} has no bytes"),
            Error::TileTooLarge { z, x, y } => {
                write!(f, "tile {z}/{x}/{y} is too large for a PMTiles file")
            }
            Error::NoTiles => write!(f, "a PMTiles file needs at least one tile"),
            Error::InvalidBounds => write!(
                f,
                "the bounds are not longitudes and latitudes, or the south is north of the north"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            Error::InvalidTile(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
