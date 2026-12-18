//! The projections give the same bits on every platform.
//!
//! The test works out a fixed grid of positions with the projections, in
//! both directions. It boils the bits of every result down to one number
//! and holds that number against one written in this file. A platform whose
//! math gave another last digit anywhere would give another number.
//!
//! Equal tiles do not prove equal positions. A pixel takes the chart pixel
//! in which its center falls. So a difference in the last bits of a position
//! shows only where a center lies almost on the line between two chart
//! pixels, and that is rare. A platform can give other bits and still make
//! the same tiles, for a whole edition of a chart. This test sees the bits
//! themselves.
//!
//! There are three numbers, one for each way:
//!
//! 1. From the web map to the chart, as the tiler does it for each pixel.
//! 2. From the chart to the web map.
//! 3. Web Mercator alone.
//!
//! The numbers were made on a Mac with Apple silicon on 2026-12-18. Every
//! platform must give the same ones.
//!
//! The test needs no chart and no other file. It starts no thread. It uses
//! only the crate's public interface, so it runs wherever the tests run,
//! WebAssembly included.

use vigeo_core::{Ellipsoid, Projection};
use vigeo_proj::{LambertConformalConic, WebMercator};

/// Part 1: web map to chart. Replace only when every platform gives the new
/// one.
const FROM_THE_WEB_MAP: u64 = 0xd504_c266_2355_9ef7;

/// Part 2: chart to web map.
const TO_THE_WEB_MAP: u64 = 0xf34f_4e25_5a0e_6052;

/// Part 3: Web Mercator alone, forward and inverse.
const WEB_MERCATOR_ALONE: u64 = 0x8e76_8d99_1a92_bfc7;

/// A not-a-number goes into the checksum as this one word, whatever its own
/// bits. The sign and the payload of a not-a-number differ between
/// processors, and WebAssembly does not fix them at all.
const NAN_WORD: u64 = 0x7ff8_0000_0000_0000;

/// One zoom-12 pixel of the web map, in metres: the circumference of the
/// equator over 2^20 (256 pixels times 2^12 tiles).
const ZOOM_12_PIXEL: f64 = 40075016.68557849 / 1048576.0;

/// How many cones `cones()` gives.
const CONES: usize = 6 + 2 + 48 + 20;

/// The edge of the web map, in metres.
const WEB_MAP_EDGE: f64 = 20037508.342789244;

/// FNV-1a, 64 bits, over the bits of the coordinates.
struct Checksum {
    hash: u64,
    /// How many positions went in.
    positions: usize,
    /// How many of them have a coordinate that is not-a-number.
    refused: usize,
}

impl Checksum {
    fn new() -> Self {
        Checksum {
            hash: 0xcbf2_9ce4_8422_2325,
            positions: 0,
            refused: 0,
        }
    }

    fn byte(&mut self, byte: u8) {
        self.hash ^= u64::from(byte);
        self.hash = self.hash.wrapping_mul(0x0000_0100_0000_01b3);
    }

    /// The eight bytes of the bits, least significant first.
    fn coordinate(&mut self, value: f64) {
        let bits = if value.is_nan() {
            NAN_WORD
        } else {
            value.to_bits()
        };
        for byte in bits.to_le_bytes() {
            self.byte(byte);
        }
    }

    fn position(&mut self, point: [f64; 2]) {
        self.coordinate(point[0]);
        self.coordinate(point[1]);
        self.positions += 1;
        if point[0].is_nan() || point[1].is_nan() {
            self.refused += 1;
        }
    }

    fn positions(&mut self, points: &[[f64; 2]]) {
        for point in points {
            self.position(*point);
        }
    }
}

/// The same bits, where a not-a-number equals any other not-a-number.
fn same_bits(a: [f64; 2], b: [f64; 2]) -> bool {
    a.into_iter()
        .zip(b)
        .all(|(p, q)| (p.is_nan() && q.is_nan()) || p.to_bits() == q.to_bits())
}

/// Fails with the part, the number found and the number expected.
fn hold(part: &str, found: u64, expected: u64) {
    assert!(
        found == expected,
        "Part {part}: the number found is {found:#018x}, and the number expected is \
         {expected:#018x}. This means that the math of this platform, or this change, gives \
         other bits than the Mac's. Replace the number in this test only when every platform \
         gives the new one."
    );
}

const GRS80: Ellipsoid = Ellipsoid {
    semi_major: 6378137.0,
    inv_flattening: 298.257222101,
};

/// A cone, and where it lies.
struct Cone {
    name: String,
    projection: LambertConformalConic,
    /// The central meridian and the latitude of origin, in degrees.
    center: [f64; 2],
    /// The false easting and the false northing, in metres.
    false_origin: [f64; 2],
}

fn cone(
    name: &str,
    ellipsoid: Ellipsoid,
    parallels: (f64, f64),
    origin: (f64, f64),
    false_origin: (f64, f64),
) -> Cone {
    let projection = LambertConformalConic::new(
        ellipsoid,
        parallels.0,
        parallels.1,
        origin.0,
        origin.1,
        false_origin.0,
        false_origin.1,
    )
    .unwrap();
    Cone {
        name: name.to_string(),
        projection,
        center: [origin.1, origin.0],
        false_origin: [false_origin.0, false_origin.1],
    }
}

/// The six cones of `against_proj.rs`, two spheres, 48 sweep cones on GRS80
/// and 20 wide cones, half of them on GRS80 and half on a sphere. That is
/// `CONES` in all.
///
/// The parameters of the sweep and of the wide cones are plain arithmetic on
/// the loop counter, so that they are the same bits everywhere.
fn cones() -> Vec<Cone> {
    let mut cones = vec![
        // The Washington sectional, with the ellipsoid numbers as the
        // GeoTIFF reader reports them.
        cone(
            "washington",
            Ellipsoid {
                semi_major: 6378137.0,
                inv_flattening: 298.2572221010042,
            },
            (38.66666666666666, 33.33333333333334),
            (38.16666666666666, -75.5),
            (0.0, 0.0),
        ),
        // Snyder's example, on Clarke 1866.
        cone(
            "snyder",
            Ellipsoid {
                semi_major: 6378206.4,
                inv_flattening: 294.978698214,
            },
            (33.0, 45.0),
            (23.0, -96.0),
            (0.0, 0.0),
        ),
        cone(
            "high latitude",
            GRS80,
            (55.0, 65.0),
            (50.0, -154.0),
            (400_000.0, 1_000_000.0),
        ),
        cone(
            "sphere",
            Ellipsoid {
                semi_major: 6371000.0,
                inv_flattening: 0.0,
            },
            (30.0, 60.0),
            (45.0, 10.0),
            (0.0, 0.0),
        ),
        cone("tangent", GRS80, (40.0, 40.0), (40.0, -100.0), (0.0, 0.0)),
        cone("south", GRS80, (-30.0, -60.0), (-45.0, 20.0), (0.0, 0.0)),
        // Two more spheres: one that cuts the sphere, in the south, and one
        // that touches it, in the north, with a false origin.
        cone(
            "sphere south",
            Ellipsoid {
                semi_major: 6378137.0,
                inv_flattening: 0.0,
            },
            (-37.5, -42.83),
            (-40.0, 145.0),
            (100_000.0, 200_000.0),
        ),
        cone(
            "sphere tangent",
            Ellipsoid {
                semi_major: 6370997.0,
                inv_flattening: 0.0,
            },
            (50.0, 50.0),
            (50.0, -100.0),
            (0.0, 0.0),
        ),
    ];

    for i in 0..48u32 {
        let k = f64::from(i);
        let first = 8.0 + 1.25 * k;
        // FAA sectionals have their parallels about this far apart.
        let second = first + 5.33;
        let origin = first + 2.5;
        let meridian = -170.0 + 7.0 * k;
        // The odd ones lie in the southern hemisphere.
        let sign = if i % 2 == 1 { -1.0 } else { 1.0 };
        let false_origin = if i % 3 == 0 {
            (250_000.0 + 1_000.0 * k, -1_000_000.0 + 5_000.0 * k)
        } else {
            (0.0, 0.0)
        };
        cones.push(cone(
            &format!("sweep {i}"),
            GRS80,
            (sign * first, sign * second),
            (sign * origin, meridian),
            false_origin,
        ));
    }

    // Wide cones, with the parallels about 18 to 45 degrees apart, where
    // the sweep's are 5.33 apart. A cone calls `log` only when it is set up.
    // On the Mac, the standard library's `ln` gives the same bits as ours at
    // every one of those calls for the cones above. For 8 of these it does
    // not: 4 on GRS80 and 4 on a sphere. So a change that writes `.ln()` in
    // the set-up shows in the numbers. Even ones are on GRS80 and odd ones
    // are on a sphere. They lie in the northern and in the southern
    // hemisphere by turns, two at a time.
    for i in 0..20u32 {
        let k = f64::from(i);
        let first = 5.0 + k;
        let gap = 18.0 + 1.4 * k;
        let second = first + gap;
        let origin = first + 0.5 * gap;
        let meridian = -175.0 + 17.5 * k;
        let sign = if (i / 2) % 2 == 1 { -1.0 } else { 1.0 };
        let ellipsoid = if i % 2 == 0 {
            GRS80
        } else {
            Ellipsoid {
                semi_major: 6371000.0,
                inv_flattening: 0.0,
            }
        };
        cones.push(cone(
            &format!("wide {i}"),
            ellipsoid,
            (sign * first, sign * second),
            (sign * origin, meridian),
            (0.0, 0.0),
        ));
    }
    cones
}

/// Web Mercator positions laid out as a tile is: row after row, each row
/// with one y. The corner of the block is `near`, moved down to a multiple
/// of the step. The columns go east and the rows go south from there. The
/// positions lie at the centers of the squares.
fn web_map_block(near: [f64; 2], side: u32, step: f64) -> Vec<[f64; 2]> {
    let x0 = (near[0] / step).floor() * step;
    let y0 = (near[1] / step).floor() * step;
    let mut points = Vec::new();
    for row in 0..side {
        let y = y0 - (f64::from(row) + 0.5) * step;
        for column in 0..side {
            points.push([x0 + (f64::from(column) + 0.5) * step, y]);
        }
    }
    points
}

/// Projected positions in rows, `side` by `side`, `step` apart, with the
/// first at `start`.
fn chart_block(start: [f64; 2], side: u32, step: f64) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    for row in 0..side {
        let y = start[1] + f64::from(row) * step;
        for column in 0..side {
            points.push([start[0] + f64::from(column) * step, y]);
        }
    }
    points
}

/// Works the positions out with two projections one after the other, over
/// the whole slice and then one at a time. Fails if the bits differ. Returns
/// the results of the whole slice.
fn through(
    name: &str,
    points: &[[f64; 2]],
    first: &dyn Fn(&mut [[f64; 2]]),
    second: &dyn Fn(&mut [[f64; 2]]),
) -> Vec<[f64; 2]> {
    let mut whole = points.to_vec();
    first(&mut whole);
    second(&mut whole);
    for (start, result) in points.iter().zip(&whole) {
        let mut one = [*start];
        first(&mut one);
        second(&mut one);
        assert!(
            same_bits(one[0], *result),
            "{name}: the position {start:?} gives {:?} on its own, and {result:?} in a slice",
            one[0]
        );
    }
    whole
}

#[test]
fn from_the_web_map_to_the_chart() {
    let web = WebMercator::new();
    let mut checksum = Checksum::new();
    let mut cone_count = 0;
    for cone in cones() {
        cone_count += 1;
        let mut near = [cone.center];
        web.forward(&mut near);
        let blocks = [
            // A tile of zoom 12, one pixel at a time.
            web_map_block(near[0], 48, ZOOM_12_PIXEL),
            web_map_block(near[0], 32, 20_000.0),
        ];
        for block in blocks {
            let results = through(
                &cone.name,
                &block,
                &|points| web.inverse(points),
                &|points| cone.projection.forward(points),
            );
            checksum.positions(&results);
        }
    }
    // Each cone has 48 by 48 and 32 by 32 positions.
    assert_eq!(cone_count, CONES);
    assert_eq!(checksum.positions, CONES * (48 * 48 + 32 * 32));
    println!(
        "part 1: {} positions, {} refused, number {:#018x}",
        checksum.positions, checksum.refused, checksum.hash
    );
    hold("1", checksum.hash, FROM_THE_WEB_MAP);
}

#[test]
fn from_the_chart_to_the_web_map() {
    let web = WebMercator::new();
    let mut checksum = Checksum::new();
    for (index, cone) in cones().into_iter().enumerate() {
        let k = u32::try_from(index).unwrap();
        // A few hundred kilometres east and south of the false origin, a
        // little more or less for each cone.
        let start = [
            cone.false_origin[0] + 150_000.0 + 40_000.0 * f64::from(k % 7),
            cone.false_origin[1] - 100_000.0 - 50_000.0 * f64::from(k % 5),
        ];
        // The false origin in the middle: 16 steps to its west and south.
        let middle = [
            cone.false_origin[0] - 16.0 * 25_000.0,
            cone.false_origin[1] - 16.0 * 25_000.0,
        ];
        let blocks = [
            chart_block(start, 48, 42.33),
            chart_block(middle, 32, 25_000.0),
        ];
        for block in blocks {
            let results = through(
                &cone.name,
                &block,
                &|points| cone.projection.inverse(points),
                &|points| web.forward(points),
            );
            checksum.positions(&results);
        }
    }
    assert_eq!(checksum.positions, CONES * (48 * 48 + 32 * 32));
    println!(
        "part 2: {} positions, {} refused, number {:#018x}",
        checksum.positions, checksum.refused, checksum.hash
    );
    hold("2", checksum.hash, TO_THE_WEB_MAP);
}

#[test]
fn web_mercator_alone() {
    let web = WebMercator::new();
    let mut checksum = Checksum::new();

    // Forward: longitudes from -180 to 180 and latitudes from -89.5 to 89.5,
    // then the poles, the edge of the web map on both sides, and 91 north.
    let longitudes: Vec<f64> = (0..=48u32).map(|i| -180.0 + 7.5 * f64::from(i)).collect();
    let mut latitudes: Vec<f64> = (0..=1790u32).map(|j| -89.5 + 0.1 * f64::from(j)).collect();
    latitudes.extend([-90.0, 90.0, -85.0511287798066, 85.0511287798066, 91.0]);
    let mut points = Vec::new();
    for latitude in &latitudes {
        for longitude in &longitudes {
            points.push([*longitude, *latitude]);
        }
    }
    let mut forward = points.clone();
    web.forward(&mut forward);
    for (start, result) in points.iter().zip(&forward) {
        // 91 degrees is refused. Nothing else is.
        let refused = result[0].is_nan() && result[1].is_nan();
        assert_eq!(refused, start[1] == 91.0, "{start:?} gave {result:?}");
        assert!(refused || (result[0].is_finite() && result[1].is_finite()));
    }
    checksum.positions(&forward);

    // Inverse: x and y over the web map's edge, and a little past it. Each
    // row has one y.
    let spread =
        |i: u32, count: u32| WEB_MAP_EDGE * (-1.05 + 2.1 * f64::from(i) / f64::from(count));
    let mut points = Vec::new();
    for j in 0..=400u32 {
        let y = spread(j, 400);
        for i in 0..=64u32 {
            points.push([spread(i, 64), y]);
        }
    }
    let mut inverse = points.clone();
    web.inverse(&mut inverse);
    // One at a time, as a check on the rows.
    for (start, result) in points.iter().zip(&inverse) {
        let mut one = [*start];
        web.inverse(&mut one);
        assert!(
            same_bits(one[0], *result),
            "the position {start:?} gives {:?} on its own, and {result:?} in a slice",
            one[0]
        );
        assert!(result[0].is_finite() && result[1].is_finite());
    }
    checksum.positions(&inverse);

    assert_eq!(checksum.positions, 49 * 1796 + 65 * 401);
    // 91 north is refused for each of the 49 longitudes.
    assert_eq!(checksum.refused, 49);
    println!(
        "part 3: {} positions, {} refused, number {:#018x}",
        checksum.positions, checksum.refused, checksum.hash
    );
    hold("3", checksum.hash, WEB_MERCATOR_ALONE);
}
