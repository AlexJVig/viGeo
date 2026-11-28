//! The reader's error type.

use std::fmt;

/// Why a file could not be opened or read.
#[derive(Debug)]
pub enum Error {
    /// The file could not be read from disk.
    Io(std::io::Error),
    /// The file breaks the TIFF or GeoTIFF rules.
    Malformed(String),
    /// The file is valid, but uses something this reader does not handle.
    Unsupported(String),
    /// The caller asked for something that cannot be done, such as a window
    /// outside the image.
    InvalidRequest(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "cannot read the file: {e}"),
            Error::Malformed(what) => write!(f, "malformed TIFF: {what}"),
            Error::Unsupported(what) => write!(f, "unsupported: {what}"),
            Error::InvalidRequest(what) => write!(f, "invalid request: {what}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            Error::Malformed("the file ends before the data it points to".to_string())
        } else {
            Error::Io(e)
        }
    }
}
