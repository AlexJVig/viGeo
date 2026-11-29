//! Shared types and interfaces only.
//!
//! Georeferencing follows GDAL's conventions and keeps GDAL's names, so that
//! values can be compared with GDAL's directly.

mod bounds;
mod crs;
mod geo_transform;
mod projection;
mod raster;
mod sink;

pub use bounds::Bounds;
pub use crs::{Crs, Ellipsoid, GeographicCrs, ProjectionParameters};
pub use geo_transform::GeoTransform;
pub use projection::Projection;
pub use raster::{ColorInterp, ColorTable, DataType, RasterSource, Window};
pub use sink::TileSink;
