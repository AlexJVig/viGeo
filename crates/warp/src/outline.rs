//! The box a raster covers in another projection.

use vigeo_core::{Bounds, GeoTransform, Projection};

/// The number of steps along each side of the raster. GDAL takes the same
/// number when it works out a warp's extent.
const STEPS: u32 = 20;

/// The bounding box, in a target projection, of a raster's outline.
///
/// The sides of a raster are straight in its own projection and curved in
/// another, so each side is followed in 20 steps, not only from corner to
/// corner. Returns `None` when no point of the outline can be projected.
pub fn outline_bounds(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
) -> Option<Bounds> {
    let (width, height) = (f64::from(size.0), f64::from(size.1));
    let mut points = Vec::with_capacity(4 * (STEPS as usize + 1));
    for step in 0..=STEPS {
        let along = f64::from(step) / f64::from(STEPS);
        for (pixel, line) in [
            (along * width, 0.0),
            (along * width, height),
            (0.0, along * height),
            (width, along * height),
        ] {
            let (x, y) = geo_transform.apply(pixel, line);
            points.push([x, y]);
        }
    }
    source_projection.inverse(&mut points);
    target_projection.forward(&mut points);

    let mut bounds: Option<Bounds> = None;
    for [x, y] in points {
        if !(x.is_finite() && y.is_finite()) {
            continue;
        }
        bounds = Some(match bounds {
            None => Bounds::new(x, y, x, y),
            Some(b) => Bounds::new(
                b.min_x.min(x),
                b.min_y.min(y),
                b.max_x.max(x),
                b.max_y.max(y),
            ),
        });
    }
    bounds
}
