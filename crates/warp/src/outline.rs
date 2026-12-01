//! The box a raster covers in another projection.

use vigeo_core::{Bounds, GeoTransform, Projection};

/// The fewest steps a side is followed in, however few pixels it has. GDAL
/// takes this number when it works out a warp's extent.
const FEWEST_STEPS: u32 = 20;

/// The bounding box, in a target projection, of a raster's outline.
///
/// The sides of a raster are straight in its own projection and curved in
/// another. So each side is followed in steps of a pixel at most, and in 20
/// steps at least, not only from one end to the other. A box from a few
/// points along a long side can miss where the side bows out, and with it a
/// row of tiles that the raster still reaches: that happened with twenty
/// steps a side on a chart at 72 degrees north. Returns `None` when no point
/// of the outline can be projected.
pub fn outline_bounds(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
) -> Option<Bounds> {
    let (width, height) = (f64::from(size.0), f64::from(size.1));
    let across = size.0.max(FEWEST_STEPS);
    let down = size.1.max(FEWEST_STEPS);
    let mut points = Vec::with_capacity(2 * (across as usize + down as usize) + 4);
    for step in 0..=across {
        let pixel = f64::from(step) / f64::from(across) * width;
        for line in [0.0, height] {
            let (x, y) = geo_transform.apply(pixel, line);
            points.push([x, y]);
        }
    }
    for step in 0..=down {
        let line = f64::from(step) / f64::from(down) * height;
        for pixel in [0.0, width] {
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
