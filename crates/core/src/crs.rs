//! The description of a raster's coordinate reference system.
//!
//! This is only the description. The math lives in the projection crate.

/// A coordinate reference system, as far as it is needed: a projected system,
/// or a geographic one.
///
/// Angles are in degrees and lengths are in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Crs {
    /// The name the source gives the whole system, if any.
    pub name: Option<String>,
    /// The geographic system: the one under the projection, or the whole
    /// system where there is no projection.
    pub geographic: GeographicCrs,
    /// The projection. `None` means that the positions are longitude and
    /// latitude in degrees.
    pub projection: Option<ProjectionParameters>,
}

/// A geographic system, under a projection or by itself.
#[derive(Clone, Debug, PartialEq)]
pub struct GeographicCrs {
    /// The name the source gives it, if any. For example "NAD83".
    pub name: Option<String>,
    /// Its EPSG code, if the source gives one. For example 4269.
    pub epsg: Option<u32>,
    pub ellipsoid: Ellipsoid,
}

/// An ellipsoid of revolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ellipsoid {
    /// Semi-major axis in metres.
    pub semi_major: f64,
    /// Inverse flattening. Zero means a sphere.
    pub inv_flattening: f64,
}

/// A map projection's method and parameters, with GDAL's names.
///
/// This only describes the projection. The [`Projection`](crate::Projection)
/// interface does the math.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum ProjectionParameters {
    /// GDAL's `SRS_PT_LAMBERT_CONFORMAL_CONIC_2SP`.
    LambertConformalConic2SP {
        standard_parallel_1: f64,
        standard_parallel_2: f64,
        latitude_of_origin: f64,
        central_meridian: f64,
        false_easting: f64,
        false_northing: f64,
    },
}

impl ProjectionParameters {
    /// GDAL's name for the projection method.
    pub fn gdal_name(&self) -> &'static str {
        match self {
            ProjectionParameters::LambertConformalConic2SP { .. } => "Lambert_Conformal_Conic_2SP",
        }
    }

    /// The parameters with GDAL's names, in the order GDAL lists them.
    pub fn parameters(&self) -> Vec<(&'static str, f64)> {
        match *self {
            ProjectionParameters::LambertConformalConic2SP {
                standard_parallel_1,
                standard_parallel_2,
                latitude_of_origin,
                central_meridian,
                false_easting,
                false_northing,
            } => vec![
                ("latitude_of_origin", latitude_of_origin),
                ("central_meridian", central_meridian),
                ("standard_parallel_1", standard_parallel_1),
                ("standard_parallel_2", standard_parallel_2),
                ("false_easting", false_easting),
                ("false_northing", false_northing),
            ],
        }
    }
}
