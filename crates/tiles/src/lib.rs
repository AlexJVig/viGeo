//! Tile grid and zoom levels.
//!
//! The grid is the standard web map grid: Web Mercator, cut into square
//! tiles that halve in size with each zoom level. A tile's address is its
//! zoom, column and row, with rows counted from the top.
//!
//! - [`TileCoord`] is a tile's address.
//! - [`TileGrid`] does the grid's arithmetic: pixel sizes, a tile's bounds,
//!   the tile at a position, and the block of tiles that covers a box.
//! - [`full_detail_zoom`] and [`finest_pixel_size`] find the zoom that
//!   matches a raster's own pixels, and [`fitting_zoom`] the zoom where a
//!   set of zoom levels can stop.
//! - [`tile_id`] and [`tile_from_id`] convert between an address and a
//!   PMTiles tile ID.

mod coord;
mod error;
mod grid;
mod tile_id;
mod zoom;

pub use coord::{MAX_ZOOM, TileCoord};
pub use error::Error;
pub use grid::{TileGrid, TileRange};
pub use tile_id::{tile_from_id, tile_id};
pub use zoom::{finest_pixel_size, fitting_zoom, full_detail_zoom};
