//! The projection crate's error type.

use std::fmt;

/// Why a projection could not be built.
#[derive(Debug)]
pub enum Error {
    /// The parameters do not describe a usable projection.
    InvalidParameters(String),
    /// The projection method is known, but its math is not written yet.
    Unsupported(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidParameters(what) => write!(f, "invalid projection parameters: {what}"),
            Error::Unsupported(what) => write!(f, "unsupported: {what}"),
        }
    }
}

impl std::error::Error for Error {}
