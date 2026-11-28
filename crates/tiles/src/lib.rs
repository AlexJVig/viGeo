//! Tile grid and zoom levels.
//!
//! The grid is the standard web map grid: Web Mercator, cut into square
//! tiles that halve in size with each zoom level. A tile's address is its
//! zoom, column and row, with rows counted from the top.
//!
//! - [`TileCoord`] is a tile's address.
//! - [`TileGrid`] does the grid's arithmetic: pixel sizes, a tile's bounds,
//!   the tile at a position, and the block of tiles that covers a box.

mod coord;
mod error;
mod grid;

pub use coord::{MAX_ZOOM, TileCoord};
pub use error::Error;
pub use grid::{TileGrid, TileRange};
