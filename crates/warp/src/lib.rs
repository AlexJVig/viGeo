//! Reprojection and resampling.
//!
//! - [`warp_near`] fills a window of a target grid from a source raster in
//!   another projection, with nearest neighbor resampling.
//! - [`source_positions`] is that warp's position step on its own: where the
//!   center of each target pixel falls in the source.
//! - [`ExpandPalette`] turns a palette source into a full color source. Use
//!   it before any resampling that mixes pixels, because palette indexes
//!   cannot be averaged.
//! - [`Opaque`] gives a source of red, green and blue an alpha, so that it
//!   goes the same way as an expanded palette.
//! - [`outline_bounds`] finds the box a raster covers in another projection.
//!   [`outline_bounds_wrapping`] does the same for a projection whose x
//!   repeats, as the web map's does: a raster that crosses the line where x
//!   starts over gets a box that runs on past it.
//! - [`average_half_rgba8`] halves a raster by averaging, for the zoom levels
//!   below full detail.
//! - [`repeat_rgba8`] writes a tile a zoom or more further in by repeating
//!   each pixel of a tile, which is how a raster with coarser pixels is merged
//!   with finer ones.
//! - [`clear_outside`] clears the pixels of a target window that lie outside
//!   a [`Region`], which is how a raster is cropped to a boundary.
//! - [`lay_over_rgba8`] lays one raster over another, which is how rasters
//!   that overlap are merged.
//! - [`Held`] keeps one window of a source in memory, so that many small
//!   windows can be cut from it with one read, and [`source_window`] says
//!   which part of a source a target window needs.
//!
//! Everything here works on any raster source and any pair of projections.
//! The two projections are taken to be on the same datum.

mod average;
mod error;
mod expand;
mod held;
mod near;
mod opaque;
mod outline;
mod over;
mod region;
mod repeat;

pub use average::average_half_rgba8;
pub use error::Error;
pub use expand::ExpandPalette;
pub use held::{Held, source_window};
pub use near::{Target, source_positions, warp_near};
pub use opaque::Opaque;
pub use outline::{outline_bounds, outline_bounds_wrapping};
pub use over::lay_over_rgba8;
pub use region::{Region, clear_outside};
pub use repeat::repeat_rgba8;
