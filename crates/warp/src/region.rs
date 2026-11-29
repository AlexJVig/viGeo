//! Keeping only the part of a target window that lies inside a region.
//!
//! A pixel belongs to a region when its center does. That is the rule of
//! GDAL's warper for its cutline, as long as GDAL is not told to take every
//! pixel the cutline touches. The code here is our own.

use vigeo_core::Bounds;

use crate::Target;

/// An area in a target grid's projection: a box, less any number of holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// The box. Give a side as an infinity to leave it open.
    pub limits: Bounds,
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

    // Most windows lie well inside the region. The box around such a window
    // is inside the limits and meets the box around no hole.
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
    let clear_of_holes = region.holes.iter().all(|hole| {
        let hole = box_around(hole);
        window.max_x < hole.min_x
            || window.min_x > hole.max_x
            || window.max_y < hole.min_y
            || window.min_y > hole.max_y
    });
    // Centers lie half a pixel inside the window, so none is on a limit.
    if within_limits && clear_of_holes {
        return count;
    }

    let mut inside = 0u64;
    for (line, row) in pixels.chunks_exact_mut(width * bytes_per_pixel).enumerate() {
        for (pixel, values) in row.chunks_exact_mut(bytes_per_pixel).enumerate() {
            let (x, y) = target
                .geo_transform
                .apply(pixel as f64 + 0.5, line as f64 + 0.5);
            if region.contains(x, y) {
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

    use super::{Region, clear_outside, in_polygon};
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
            limits,
            holes: vec![],
        };
        assert_eq!(kept(&region, &window(4, 3)), ["..##", "..##", "...."]);
        let all = Region {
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
            limits: Bounds::new(1015.0, 2265.0, 1035.0, 2285.0),
            holes: vec![],
        };
        assert_eq!(
            kept(&region, &window(5, 5)),
            [".....", ".....", ".##..", ".##..", "....."]
        );
        // The box to the east takes the centers that this one leaves.
        let east = Region {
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
            limits: everywhere(),
            holes: vec![vec![[1030.0, 2299.0], [1059.0, 2251.0], [1001.0, 2251.0]]],
        };
        assert_eq!(
            kept(&region, &window(6, 5)),
            ["######", "##..##", "##..##", "#....#", "......"]
        );
        // The same corners in the other order give the same hole.
        let turned = Region {
            limits: everywhere(),
            holes: vec![vec![[1001.0, 2251.0], [1059.0, 2251.0], [1030.0, 2299.0]]],
        };
        assert_eq!(kept(&turned, &window(6, 5)), kept(&region, &window(6, 5)));
    }

    #[test]
    fn a_window_outside_the_limits_is_cleared_whole() {
        let region = Region {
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
            limits: everywhere(),
            holes: vec![],
        };
        assert_eq!(clear_outside(&region, &window(0, 3), 4, &mut []), 0);
    }

    #[test]
    #[should_panic(expected = "the buffer is not the size of the window")]
    fn a_buffer_of_the_wrong_size_is_refused() {
        let region = Region {
            limits: everywhere(),
            holes: vec![],
        };
        clear_outside(&region, &window(2, 2), 4, &mut [0u8; 15]);
    }

    #[test]
    fn a_polygon_without_corners_holds_nothing() {
        assert!(!in_polygon(&[], 1.0, 1.0));
        assert!(!in_polygon(&[[0.0, 0.0], [2.0, 2.0]], 1.0, 1.0));
    }
}
