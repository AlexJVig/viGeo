//! The projection interface.

/// The math of one map projection, in both directions.
///
/// Geographic positions are `[longitude, latitude]` in degrees. Projected
/// positions are `[x, y]` in metres. Both methods work on a whole slice of
/// points in place, because reprojecting a raster converts a great many
/// points at once.
///
/// A point that the projection cannot convert becomes `[NaN, NaN]`. The other
/// points in the slice are not affected.
pub trait Projection {
    /// Geographic to projected.
    fn forward(&self, points: &mut [[f64; 2]]);

    /// Projected to geographic.
    fn inverse(&self, points: &mut [[f64; 2]]);
}
