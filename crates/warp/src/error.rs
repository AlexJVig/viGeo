//! The warp crate's error type.

use std::fmt;

/// Why a raster could not be warped. `E` is the source's own error type.
#[derive(Debug)]
pub enum Error<E> {
    /// The source failed to read.
    Source(E),
    /// The source is not a palette raster, so there is nothing to expand.
    NotPalette(String),
    /// The source is not red, green and blue, so alpha cannot be added.
    NotColor(String),
    /// The source has no geotransform, so its pixels have no positions.
    NoGeoreferencing,
    /// The source's geotransform cannot be inverted.
    NotInvertible,
    /// The buffer does not match the window it is meant to hold.
    BufferSize { expected: u64, found: usize },
}

impl<E: fmt::Display> fmt::Display for Error<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Source(e) => write!(f, "{e}"),
            Error::NotPalette(what) => write!(f, "not a palette raster: {what}"),
            Error::NotColor(what) => write!(f, "not a color raster: {what}"),
            Error::NoGeoreferencing => write!(f, "the source raster has no georeferencing"),
            Error::NotInvertible => {
                write!(f, "the source raster's geotransform cannot be inverted")
            }
            Error::BufferSize { expected, found } => write!(
                f,
                "the buffer holds {found} bytes, but the window needs {expected}"
            ),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for Error<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Source(e) => Some(e),
            _ => None,
        }
    }
}
