//! Reprojection and resampling.
//!
//! - [`warp_near`] fills a window of a target grid from a source raster in
//!   another projection, with nearest neighbor resampling.
//! - [`source_positions`] is that warp's position step on its own: where the
//!   center of each target pixel falls in the source.
//! - [`ExpandPalette`] turns a palette source into a full color source. Use
//!   it before any resampling that mixes pixels, because palette indexes
//!   cannot be averaged.
//! - [`outline_bounds`] finds the box a raster covers in another projection.
//!
//! Everything here works on any raster source and any pair of projections.
//! The two projections are taken to be on the same datum.

mod error;
mod expand;
mod near;
mod outline;

pub use error::Error;
pub use expand::ExpandPalette;
pub use near::{Target, source_positions, warp_near};
pub use outline::outline_bounds;
