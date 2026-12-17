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
    let points = outline_points(size, geo_transform, source_projection, target_projection);
    box_around(points.into_iter())
}

/// The same box, for a target projection whose x repeats: after one
/// `period` it is back where it began, and it runs from `-period / 2` to
/// `period / 2`. The web map is one, with a period of twice its half width.
///
/// A raster that crosses the line where x starts over has points at both
/// ends of the projection, and the plain box then runs the whole way
/// across. When the plain box is wider than half a period, this moves every
/// x below zero up by one period and takes the box again. That box is the
/// answer if it is narrower. So a raster that crosses the line gets a box
/// that runs on past `period / 2`, and any other raster gets the plain box,
/// to the last digit.
///
/// Returns `None` when no point of the outline can be projected.
pub fn outline_bounds_wrapping(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
    period: f64,
) -> Option<Bounds> {
    let points = outline_points(size, geo_transform, source_projection, target_projection);
    let plain = box_around(points.iter().copied())?;
    if plain.max_x - plain.min_x <= period / 2.0 {
        return Some(plain);
    }
    let moved = box_around(
        points
            .iter()
            .map(|&[x, y]| if x < 0.0 { [x + period, y] } else { [x, y] }),
    )?;
    if moved.max_x - moved.min_x < plain.max_x - plain.min_x {
        Some(moved)
    } else {
        Some(plain)
    }
}

/// The points of a raster's outline, in the target projection. A point that
/// cannot be projected is not a number.
fn outline_points(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
) -> Vec<[f64; 2]> {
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
    points
}

/// The box around the points that are numbers, or `None` if there are none.
fn box_around(points: impl Iterator<Item = [f64; 2]>) -> Option<Bounds> {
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
