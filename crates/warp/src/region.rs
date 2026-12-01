//! Keeping only the part of a target window that lies inside a region.
//!
//! A pixel belongs to a region when its center does. That is the rule of
//! GDAL's warper for its cutline, as long as GDAL is not told to take every
//! pixel the cutline touches. The code here is our own.

use vigeo_core::Bounds;

use crate::Target;

/// An area in a target grid's projection: what lies within a box and, if
/// one is given, within a body, less any number of holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// The box. Give a side as an infinity to leave it open.
    pub limits: Bounds,
    /// A polygon that the region lies within, given like a hole, or `None`
    /// when the box alone says how far the region reaches.
    pub body: Option<Vec<[f64; 2]>>,
    /// Areas that are not part of the region. Each is a polygon, given by
    /// its corners in order. The last corner joins the first, and the sides
    /// between corners are straight. A hole may reach past the box.
    pub holes: Vec<Vec<[f64; 2]>>,
}

impl Region {
    /// Whether a position lies in the region.
    ///
    /// A position exactly on the box's west or south side is inside, and
    /// one exactly on its east or north side is outside. Two boxes that
    /// share a side then share no position.
    pub fn contains(&self, x: f64, y: f64) -> bool {
        let limits = &self.limits;
        x >= limits.min_x
            && x < limits.max_x
            && y >= limits.min_y
            && y < limits.max_y
            && self.body.as_ref().is_none_or(|body| in_polygon(body, x, y))
            && !self.holes.iter().any(|hole| in_polygon(hole, x, y))
    }
}

/// Whether a position lies inside a polygon: a line from it toward greater
/// x crosses the polygon's sides an odd number of times.
fn in_polygon(corners: &[[f64; 2]], x: f64, y: f64) -> bool {
    let Some(&last) = corners.last() else {
        return false;
    };
    let mut inside = false;
    let mut from = last;
    for &to in corners {
        // A side counts when its ends lie on different sides of the line.
        if (from[1] > y) != (to[1] > y) {
            let crossing = from[0] + (y - from[1]) * (to[0] - from[0]) / (to[1] - from[1]);
            if x < crossing {
                inside = !inside;
            }
        }
        from = to;
    }
    inside
}

/// The box around a set of positions.
fn box_around(positions: &[[f64; 2]]) -> Bounds {
    let mut bounds = Bounds::new(
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for [x, y] in positions {
        bounds.min_x = bounds.min_x.min(*x);
        bounds.min_y = bounds.min_y.min(*y);
        bounds.max_x = bounds.max_x.max(*x);
        bounds.max_y = bounds.max_y.max(*y);
    }
    bounds
}

/// How a box lies against a polygon.
#[derive(Debug, PartialEq)]
enum Lies {
    /// All of the box is inside the polygon.
    Inside,
    /// All of the box is outside the polygon.
    Outside,
    /// A side of the polygon may pass through the box.
    Across,
}

/// Where a box lies against a polygon.
///
/// The test for a side passing through the box is a quick one. It can say
/// `Across` for a side that only comes near, and never misses one that
/// does pass through.
fn box_against(polygon: &[[f64; 2]], bounds: &Bounds) -> Lies {
    let Some(&last) = polygon.last() else {
        return Lies::Outside;
    };
    let corners = [
        [bounds.min_x, bounds.min_y],
        [bounds.max_x, bounds.min_y],
        [bounds.min_x, bounds.max_y],
        [bounds.max_x, bounds.max_y],
    ];
    let mut from = last;
    for &to in polygon {
        // A side cannot pass through when the box around it misses the
        // box, or when the box's corners all lie to one hand of its line.
        let apart = from[0].max(to[0]) < bounds.min_x
            || from[0].min(to[0]) > bounds.max_x
            || from[1].max(to[1]) < bounds.min_y
            || from[1].min(to[1]) > bounds.max_y;
        if !apart {
            let hand = |[x, y]: [f64; 2]| {
                (to[0] - from[0]) * (y - from[1]) - (to[1] - from[1]) * (x - from[0])
            };
            let to_the_left = corners.iter().all(|corner| hand(*corner) > 0.0);
            let to_the_right = corners.iter().all(|corner| hand(*corner) < 0.0);
            if !(to_the_left || to_the_right) {
                return Lies::Across;
            }
        }
        from = to;
    }
    // No side passes through, so the box is all in or all out: its middle
    // tells which.
    let middle = [
        (bounds.min_x + bounds.max_x) / 2.0,
        (bounds.min_y + bounds.max_y) / 2.0,
    ];
    if in_polygon(polygon, middle[0], middle[1]) {
        Lies::Inside
    } else {
        Lies::Outside
    }
}

/// Sets to zero every pixel of a target window whose center lies outside a
/// region, and returns the number of pixels whose center lies inside.
///
/// `pixels` holds the window row by row, with `bytes_per_pixel` bytes for
/// each pixel. For color with alpha, zero is transparent.
///
/// # Panics
///
/// When `pixels` is not the size of the window.
pub fn clear_outside(
    region: &Region,
    target: &Target,
    bytes_per_pixel: usize,
    pixels: &mut [u8],
) -> u64 {
    let (width, height) = (target.width as usize, target.height as usize);
    assert_eq!(
        pixels.len(),
        width * height * bytes_per_pixel,
        "the buffer is not the size of the window"
    );
    let count = width as u64 * height as u64;
    if count == 0 || bytes_per_pixel == 0 {
        return count;
    }

    // Most windows lie well inside the region or well outside it, and the
    // box around the window tells. Only a window that a limit or a hole's
    // side passes through is looked at pixel by pixel.
    let (w, h) = (f64::from(target.width), f64::from(target.height));
    let window = box_around(
        &[(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)].map(|(pixel, line)| {
            let (x, y) = target.geo_transform.apply(pixel, line);
            [x, y]
        }),
    );
    let limits = &region.limits;
    let within_limits = window.min_x >= limits.min_x
        && window.max_x <= limits.max_x
        && window.min_y >= limits.min_y
        && window.max_y <= limits.max_y;
    // Centers lie half a pixel inside the window, so none is on a limit.
    let beyond_limits = window.max_x <= limits.min_x
        || window.min_x >= limits.max_x
        || window.max_y <= limits.min_y
        || window.min_y >= limits.max_y;
    // The holes with a side that may pass through the window.
    let mut across: Vec<&[[f64; 2]]> = Vec::new();
    let mut in_a_hole = false;
    for hole in &region.holes {
        match box_against(hole, &window) {
            Lies::Inside => in_a_hole = true,
            Lies::Outside => {}
            Lies::Across => across.push(hole),
        }
    }
    // The body, if a side of it may pass through the window.
    let (outside_the_body, body) = match &region.body {
        None => (false, None),
        Some(body) => match box_against(body, &window) {
            Lies::Inside => (false, None),
            Lies::Outside => (true, None),
            Lies::Across => (false, Some(body.as_slice())),
        },
    };
    if beyond_limits || in_a_hole || outside_the_body {
        pixels.fill(0);
        return 0;
    }
    if within_limits && across.is_empty() && body.is_none() {
        return count;
    }

    let mut inside = 0u64;
    for (line, row) in pixels.chunks_exact_mut(width * bytes_per_pixel).enumerate() {
        for (pixel, values) in row.chunks_exact_mut(bytes_per_pixel).enumerate() {
            let (x, y) = target
                .geo_transform
                .apply(pixel as f64 + 0.5, line as f64 + 0.5);
            let kept = (within_limits
                || (x >= limits.min_x
                    && x < limits.max_x
                    && y >= limits.min_y
                    && y < limits.max_y))
                && body.is_none_or(|body| in_polygon(body, x, y))
                && !across.iter().any(|hole| in_polygon(hole, x, y));
            if kept {
                inside += 1;
            } else {
                values.fill(0);
            }
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use vigeo_core::{Bounds, GeoTransform};

    use super::{Lies, Region, box_against, clear_outside, in_polygon};
    use crate::Target;

    /// A window of `width` by `height` pixels of 10 units, with its top
    /// left corner at (1000, 2300).
    fn window(width: u32, height: u32) -> Target {
        Target {
            geo_transform: GeoTransform {
                xorig: 1000.0,
                xscale: 10.0,
                xrot: 0.0,
                yorig: 2300.0,
                yrot: 0.0,
                yscale: -10.0,
            },
            width,
            height,
        }
    }

    fn everywhere() -> Bounds {
        Bounds::new(
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        )
    }

    /// Which pixels of a window stay, as rows of `#` and `.`.
    fn kept(region: &Region, target: &Target) -> Vec<String> {
        let mut pixels = vec![7u8; target.width as usize * target.height as usize];
        let inside = clear_outside(region, target, 1, &mut pixels);
        assert_eq!(
            inside,
            pixels.iter().filter(|value| **value == 7).count() as u64
        );
        pixels
            .chunks_exact(target.width as usize)
            .map(|row| {
                row.iter()
                    .map(|value| if *value == 7 { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_pixel_stays_when_its_center_is_inside_the_limits() {
        // Centers are at 1005, 1015, ... and 2295, 2285, ...
        let region = Region {
            body: None,
            limits: Bounds::new(1014.0, 2266.0, 1036.0, 2294.0),
            holes: vec![],
        };
        assert_eq!(
            kept(&region, &window(5, 4)),
            [".....", ".###.", ".###.", "....."]
        );
    }

    #[test]
    fn an_open_side_cuts_nothing() {
        let mut limits = everywhere();
        limits.min_x = 1020.0;
        limits.min_y = 2280.0;
        let region = Region {
            body: None,
            limits,
            holes: vec![],
        };
        assert_eq!(kept(&region, &window(4, 3)), ["..##", "..##", "...."]);
        let all = Region {
            body: None,
            limits: everywhere(),
            holes: vec![],
        };
        assert_eq!(kept(&all, &window(4, 3)), ["####", "####", "####"]);
    }

    #[test]
    fn a_center_on_a_side_belongs_to_the_box_to_its_east_or_north() {
        // The limits run through the centers at 1015 and 1035, and through
        // those at 2285 and 2265.
        let region = Region {
            body: None,
            limits: Bounds::new(1015.0, 2265.0, 1035.0, 2285.0),
            holes: vec![],
        };
        assert_eq!(
            kept(&region, &window(5, 5)),
            [".....", ".....", ".##..", ".##..", "....."]
        );
        // The box to the east takes the centers that this one leaves.
        let east = Region {
            body: None,
            limits: Bounds::new(1035.0, 2265.0, 1055.0, 2285.0),
            holes: vec![],
        };
        assert_eq!(
            kept(&east, &window(5, 5)),
            [".....", ".....", "...##", "...##", "....."]
        );
    }

    #[test]
    fn a_hole_is_left_out() {
        let region = Region {
            body: None,
            limits: everywhere(),
            holes: vec![vec![
                [1012.0, 2288.0],
                [1038.0, 2288.0],
                [1038.0, 2262.0],
                [1012.0, 2262.0],
            ]],
        };
        assert_eq!(
            kept(&region, &window(5, 5)),
            ["#####", "#...#", "#...#", "#...#", "#####"]
        );
    }

    #[test]
    fn a_hole_with_slanted_sides_follows_the_centers() {
        // A triangle with its point at the top.
        let region = Region {
            body: None,
            limits: everywhere(),
            holes: vec![vec![[1030.0, 2299.0], [1059.0, 2251.0], [1001.0, 2251.0]]],
        };
        assert_eq!(
            kept(&region, &window(6, 5)),
            ["######", "##..##", "##..##", "#....#", "......"]
        );
        // The same corners in the other order give the same hole.
        let turned = Region {
            body: None,
            limits: everywhere(),
            holes: vec![vec![[1001.0, 2251.0], [1059.0, 2251.0], [1030.0, 2299.0]]],
        };
        assert_eq!(kept(&turned, &window(6, 5)), kept(&region, &window(6, 5)));
    }

    #[test]
    fn a_window_outside_the_limits_is_cleared_whole() {
        let region = Region {
            body: None,
            limits: Bounds::new(5000.0, 5000.0, 6000.0, 6000.0),
            holes: vec![],
        };
        assert_eq!(kept(&region, &window(3, 2)), ["...", "..."]);
    }

    #[test]
    fn every_byte_of_a_pixel_outside_is_cleared() {
        let mut limits = everywhere();
        limits.min_x = 1010.0;
        let region = Region {
            body: None,
            limits,
            holes: vec![],
        };
        let mut pixels = vec![9u8; 2 * 4];
        assert_eq!(clear_outside(&region, &window(2, 1), 4, &mut pixels), 1);
        assert_eq!(pixels, [0, 0, 0, 0, 9, 9, 9, 9]);
    }

    #[test]
    fn a_window_with_no_pixels_has_nothing_to_clear() {
        let region = Region {
            body: None,
            limits: everywhere(),
            holes: vec![],
        };
        assert_eq!(clear_outside(&region, &window(0, 3), 4, &mut []), 0);
    }

    #[test]
    #[should_panic(expected = "the buffer is not the size of the window")]
    fn a_buffer_of_the_wrong_size_is_refused() {
        let region = Region {
            body: None,
            limits: everywhere(),
            holes: vec![],
        };
        clear_outside(&region, &window(2, 2), 4, &mut [0u8; 15]);
    }

    #[test]
    fn a_box_is_inside_outside_or_across_a_polygon() {
        // An L: a square of 100 with its upper right quarter taken out.
        let polygon = [
            [0.0, 0.0],
            [100.0, 0.0],
            [100.0, 50.0],
            [50.0, 50.0],
            [50.0, 100.0],
            [0.0, 100.0],
        ];
        let lies = |min_x, min_y, max_x, max_y| {
            box_against(&polygon, &Bounds::new(min_x, min_y, max_x, max_y))
        };
        assert_eq!(lies(10.0, 10.0, 40.0, 40.0), Lies::Inside);
        assert_eq!(lies(60.0, 10.0, 90.0, 40.0), Lies::Inside);
        assert_eq!(lies(120.0, 10.0, 150.0, 40.0), Lies::Outside);
        // In the quarter that was taken out: inside the box around the
        // polygon, and outside the polygon.
        assert_eq!(lies(60.0, 60.0, 90.0, 90.0), Lies::Outside);
        assert_eq!(lies(40.0, 40.0, 60.0, 60.0), Lies::Across);
        assert_eq!(lies(-10.0, 20.0, 10.0, 30.0), Lies::Across);
        // A box that holds the whole polygon has its sides passing through.
        assert_eq!(lies(-10.0, -10.0, 110.0, 110.0), Lies::Across);
        assert_eq!(
            box_against(&[], &Bounds::new(0.0, 0.0, 1.0, 1.0)),
            Lies::Outside
        );
    }

    #[test]
    fn the_quick_test_gives_what_each_pixel_on_its_own_would() {
        // A hole with a dent in it and a slanted side, and limits that cut
        // through some windows. Windows of several sizes are laid all over
        // it, and each must come out as its pixels' centers say.
        let region = Region {
            body: None,
            limits: Bounds::new(1012.0, 2037.0, 1391.0, 2288.0),
            holes: vec![
                vec![
                    [1100.0, 2100.0],
                    [1230.0, 2090.0],
                    [1225.0, 2160.0],
                    [1170.0, 2150.0],
                    [1180.0, 2215.0],
                    [1095.0, 2222.0],
                ],
                vec![[1300.0, 2250.0], [1380.0, 2262.0], [1340.0, 2190.0]],
            ],
        };
        let mut windows = 0;
        let mut untouched = 0;
        let mut cleared = 0;
        for size in [1u32, 2, 3, 5, 8] {
            for column in 0..(40 / size) {
                for line in 0..(30 / size) {
                    let mut target = window(size, size);
                    target.geo_transform.xorig += f64::from(column * size) * 10.0;
                    target.geo_transform.yorig -= f64::from(line * size) * 10.0;
                    let expected: Vec<u8> = (0..size * size)
                        .map(|index| {
                            let (x, y) = target.geo_transform.apply(
                                f64::from(index % size) + 0.5,
                                f64::from(index / size) + 0.5,
                            );
                            if region.contains(x, y) { 7 } else { 0 }
                        })
                        .collect();
                    let mut pixels = vec![7u8; (size * size) as usize];
                    let inside = clear_outside(&region, &target, 1, &mut pixels);
                    assert_eq!(pixels, expected, "{size} {column} {line}");
                    assert_eq!(inside, expected.iter().filter(|v| **v == 7).count() as u64);
                    windows += 1;
                    untouched += u32::from(expected.iter().all(|v| *v == 7));
                    cleared += u32::from(expected.iter().all(|v| *v == 0));
                }
            }
        }
        // The windows are of all three kinds.
        assert!(untouched > 100 && cleared > 100 && windows - untouched - cleared > 100);
    }

    #[test]
    fn a_body_keeps_only_what_is_inside_it() {
        // A slanted four-sided body, with a hole in it and a limit across it.
        let region = Region {
            limits: Bounds::new(f64::NEG_INFINITY, 2040.0, f64::INFINITY, f64::INFINITY),
            body: Some(vec![
                [1030.0, 2290.0],
                [1390.0, 2240.0],
                [1360.0, 2020.0],
                [1010.0, 2080.0],
            ]),
            holes: vec![vec![[1200.0, 2200.0], [1260.0, 2200.0], [1230.0, 2140.0]]],
        };
        // Windows of several sizes all over it come out as their pixels'
        // centers say, whether they are checked whole or pixel by pixel.
        let (mut windows, mut untouched, mut cleared) = (0, 0, 0);
        for size in [1u32, 2, 4, 7] {
            for column in 0..(40 / size) {
                for line in 0..(30 / size) {
                    let mut target = window(size, size);
                    target.geo_transform.xorig += f64::from(column * size) * 10.0;
                    target.geo_transform.yorig -= f64::from(line * size) * 10.0;
                    let expected: Vec<u8> = (0..size * size)
                        .map(|index| {
                            let (x, y) = target.geo_transform.apply(
                                f64::from(index % size) + 0.5,
                                f64::from(index / size) + 0.5,
                            );
                            if region.contains(x, y) { 7 } else { 0 }
                        })
                        .collect();
                    let mut pixels = vec![7u8; (size * size) as usize];
                    clear_outside(&region, &target, 1, &mut pixels);
                    assert_eq!(pixels, expected, "{size} {column} {line}");
                    windows += 1;
                    untouched += u32::from(expected.iter().all(|v| *v == 7));
                    cleared += u32::from(expected.iter().all(|v| *v == 0));
                }
            }
        }
        // The windows are of all three kinds.
        assert!(
            untouched > 30 && cleared > 30 && windows - untouched - cleared > 30,
            "{untouched} {cleared} {windows}"
        );
        // A corner of the box around the body is outside the body.
        assert!(!region.contains(1015.0, 2285.0));
        assert!(region.contains(1100.0, 2200.0));
        // Inside the body, and below the limit or in the hole.
        assert!(!region.contains(1200.0, 2030.0));
        assert!(!region.contains(1230.0, 2180.0));
    }

    #[test]
    fn a_window_inside_a_hole_is_cleared_whole() {
        let region = Region {
            body: None,
            limits: everywhere(),
            holes: vec![vec![
                [900.0, 2400.0],
                [1500.0, 2400.0],
                [1500.0, 1900.0],
                [900.0, 1900.0],
            ]],
        };
        assert_eq!(kept(&region, &window(3, 2)), ["...", "..."]);
    }

    #[test]
    fn a_polygon_without_corners_holds_nothing() {
        assert!(!in_polygon(&[], 1.0, 1.0));
        assert!(!in_polygon(&[[0.0, 0.0], [2.0, 2.0]], 1.0, 1.0));
    }
}
