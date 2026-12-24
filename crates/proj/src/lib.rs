//! Projection math. Implements the projection interface.
//!
//! Two projections, forward and inverse: Lambert Conformal Conic and Web
//! Mercator, the projection of web maps. Both are ported from
//! PROJ 9.8.1 and are tested against PROJ's own results.
//!
//! There is no datum handling here. A projection converts between a
//! geographic position and a projected position on one ellipsoid. The math
//! functions under them are this crate's own, copied from the `libm` crate, so
//! that a position is the same bits on every platform.

mod error;
mod lcc;
mod math;
mod merc;
mod pj;

use vigeo_core::{Crs, Projection, ProjectionParameters};

pub use error::Error;
pub use lcc::LambertConformalConic;
pub use merc::WebMercator;

/// Builds the projection that a coordinate system describes.
pub fn projection_for(crs: &Crs) -> Result<Box<dyn Projection>, Error> {
    let Some(parameters) = crs.projection else {
        return Err(Error::Unsupported(
            "the coordinate system is geographic, and has no projection".to_string(),
        ));
    };
    match parameters {
        ProjectionParameters::LambertConformalConic2SP {
            standard_parallel_1,
            standard_parallel_2,
            latitude_of_origin,
            central_meridian,
            false_easting,
            false_northing,
        } => Ok(Box::new(LambertConformalConic::new(
            crs.geographic.ellipsoid,
            standard_parallel_1,
            standard_parallel_2,
            latitude_of_origin,
            central_meridian,
            false_easting,
            false_northing,
        )?)),
        // The list of methods can grow in the core crate before this one
        // learns the math.
        other => Err(Error::Unsupported(format!(
            "the projection method {} has no math yet",
            other.gdal_name()
        ))),
    }
}
