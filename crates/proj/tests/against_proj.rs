//! The projections against PROJ 9.8.1's own results.
//!
//! The files under `reference/` hold grids of positions with PROJ's forward
//! result for each, and PROJ's inverse of that result. `scripts/proj-reference.sh`
//! makes them. The projection parameters below must stay the same as the
//! definitions in that script.

use vigeo_core::{Crs, Ellipsoid, GeographicCrs, Projection, ProjectionParameters};
use vigeo_proj::{Error, LambertConformalConic, WebMercator, projection_for};

/// Forward results must be within this distance of PROJ's: one micrometre.
///
/// A chart pixel is 42.3 m, so this is far below anything the tiler can
/// show. The largest difference seen when the tolerance was set was
/// 3.8e-9 m, which is about what the reference files' nine decimals can
/// resolve.
const TOLERANCE_M: f64 = 1e-6;

/// Inverse results must be within this angle of PROJ's. On the ground,
/// 1e-11 degrees is about one micrometre.
///
/// The largest difference seen when the tolerance was set was 3.6e-14
/// degrees, with thirteen decimals in the reference files.
const TOLERANCE_DEG: f64 = 1e-11;

const GRS80: Ellipsoid = Ellipsoid {
    semi_major: 6378137.0,
    inv_flattening: 298.257222101,
};

struct Outcome {
    positions: usize,
    refused: usize,
}

/// The difference between two longitudes, taking the short way round.
fn longitude_difference(a: f64, b: f64) -> f64 {
    ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs()
}

fn compare(name: &str, reference: &str, projection: &dyn Projection) -> Outcome {
    let mut outcome = Outcome {
        positions: 0,
        refused: 0,
    };
    let (mut worst_forward, mut worst_inverse) = (0.0f64, 0.0f64);
    for line in reference.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(fields.len(), 6, "{name}: {line}");
        let number = |i: usize| fields[i].parse::<f64>().unwrap();
        let (longitude, latitude) = (number(0), number(1));
        outcome.positions += 1;

        let mut point = [[longitude, latitude]];
        projection.forward(&mut point);
        if fields[2] == "*" {
            assert!(
                point[0][0].is_nan() && point[0][1].is_nan(),
                "{name}: PROJ refuses {longitude} {latitude}, but this gave {:?}",
                point[0]
            );
            outcome.refused += 1;
            continue;
        }
        let (x, y) = (number(2), number(3));
        let forward = (point[0][0] - x).hypot(point[0][1] - y);
        assert!(
            forward <= TOLERANCE_M,
            "{name}: forward of {longitude} {latitude} is {:?}, PROJ says {x} {y}",
            point[0]
        );
        worst_forward = worst_forward.max(forward);

        // The inverse of PROJ's own result, against PROJ's inverse of it.
        let (proj_longitude, proj_latitude) = (number(4), number(5));
        let mut back = [[x, y]];
        projection.inverse(&mut back);
        let latitude_off = (back[0][1] - proj_latitude).abs();
        // At a pole every longitude is the same place.
        let longitude_off = if proj_latitude.abs() > 89.999999 {
            0.0
        } else {
            longitude_difference(back[0][0], proj_longitude)
        };
        let inverse = latitude_off.max(longitude_off);
        assert!(
            inverse <= TOLERANCE_DEG,
            "{name}: inverse of {x} {y} is {:?}, PROJ says {proj_longitude} {proj_latitude}",
            back[0]
        );
        worst_inverse = worst_inverse.max(inverse);
    }
    println!(
        "{name}: {} positions, {} refused; forward within {worst_forward:.3e} m, inverse within {worst_inverse:.3e} degrees",
        outcome.positions, outcome.refused
    );
    outcome
}

fn lcc(
    ellipsoid: Ellipsoid,
    parallels: (f64, f64),
    origin: (f64, f64),
    false_origin: (f64, f64),
) -> LambertConformalConic {
    LambertConformalConic::new(
        ellipsoid,
        parallels.0,
        parallels.1,
        origin.0,
        origin.1,
        false_origin.0,
        false_origin.1,
    )
    .unwrap()
}

/// The Washington sectional's coordinate system, as the GeoTIFF reader
/// reports it.
fn washington_crs() -> Crs {
    Crs {
        name: Some("Lambert Conformal Conic".to_string()),
        geographic: GeographicCrs {
            name: Some("NAD83".to_string()),
            epsg: Some(4269),
            ellipsoid: Ellipsoid {
                semi_major: 6378137.0,
                inv_flattening: 298.2572221010042,
            },
        },
        projection: Some(ProjectionParameters::LambertConformalConic2SP {
            standard_parallel_1: 38.66666666666666,
            standard_parallel_2: 33.33333333333334,
            latitude_of_origin: 38.16666666666666,
            central_meridian: -75.5,
            false_easting: 0.0,
            false_northing: 0.0,
        }),
    }
}

#[test]
fn lambert_on_the_washington_chart() {
    let projection = projection_for(&washington_crs()).unwrap();
    let outcome = compare(
        "lcc-washington",
        include_str!("reference/lcc-washington.txt"),
        projection.as_ref(),
    );
    // 39 longitudes by 33 latitudes, the near pole, the far pole and 91 north.
    assert_eq!((outcome.positions, outcome.refused), (39 * 33 + 3, 2));
}

#[test]
fn lambert_on_snyders_example() {
    let clarke_1866 = Ellipsoid {
        semi_major: 6378206.4,
        inv_flattening: 294.978698214,
    };
    let projection = lcc(clarke_1866, (33.0, 45.0), (23.0, -96.0), (0.0, 0.0));
    let outcome = compare(
        "lcc-snyder",
        include_str!("reference/lcc-snyder.txt"),
        &projection,
    );
    assert_eq!((outcome.positions, outcome.refused), (13 * 13, 0));

    // The book's own numbers for 35 N 75 W, which it gives to 0.1 m:
    // Snyder, "Map Projections: A Working Manual" (1987), page 296.
    let mut point = [[-75.0, 35.0]];
    projection.forward(&mut point);
    assert!((point[0][0] - 1_894_410.9).abs() < 0.05, "{:?}", point[0]);
    assert!((point[0][1] - 1_564_649.5).abs() < 0.05, "{:?}", point[0]);
}

#[test]
fn lambert_at_high_latitude_across_the_date_line() {
    let projection = lcc(
        GRS80,
        (55.0, 65.0),
        (50.0, -154.0),
        (400_000.0, 1_000_000.0),
    );
    let outcome = compare(
        "lcc-high-latitude",
        include_str!("reference/lcc-high-latitude.txt"),
        &projection,
    );
    assert_eq!((outcome.positions, outcome.refused), (23 * 12 + 2, 0));
}

#[test]
fn lambert_on_a_sphere() {
    let sphere = Ellipsoid {
        semi_major: 6371000.0,
        inv_flattening: 0.0,
    };
    let projection = lcc(sphere, (30.0, 60.0), (45.0, 10.0), (0.0, 0.0));
    let outcome = compare(
        "lcc-sphere",
        include_str!("reference/lcc-sphere.txt"),
        &projection,
    );
    assert_eq!((outcome.positions, outcome.refused), (13 * 10, 0));
}

#[test]
fn lambert_with_one_standard_parallel() {
    let projection = lcc(GRS80, (40.0, 40.0), (40.0, -100.0), (0.0, 0.0));
    let outcome = compare(
        "lcc-tangent",
        include_str!("reference/lcc-tangent.txt"),
        &projection,
    );
    assert_eq!((outcome.positions, outcome.refused), (11 * 11, 0));
}

#[test]
fn lambert_in_the_southern_hemisphere() {
    let projection = lcc(GRS80, (-30.0, -60.0), (-45.0, 20.0), (0.0, 0.0));
    let outcome = compare(
        "lcc-south",
        include_str!("reference/lcc-south.txt"),
        &projection,
    );
    // 13 longitudes by 11 latitudes, the near pole and the far pole.
    assert_eq!((outcome.positions, outcome.refused), (13 * 11 + 2, 1));
}

#[test]
fn web_mercator() {
    let outcome = compare(
        "webmerc",
        include_str!("reference/webmerc.txt"),
        &WebMercator::new(),
    );
    // 25 longitudes by 35 latitudes and six extra positions, one of them
    // refused: 91 north.
    assert_eq!((outcome.positions, outcome.refused), (25 * 35 + 6, 1));
}

#[test]
fn a_bad_position_does_not_spoil_its_neighbors() {
    let projection = projection_for(&washington_crs()).unwrap();
    let mut points = [[-77.0, 38.9], [-77.0, 95.0], [-75.5, 38.16666666666666]];
    projection.forward(&mut points);
    assert!(points[0][0].is_finite() && points[0][1].is_finite());
    assert!(points[1][0].is_nan() && points[1][1].is_nan());
    // The origin of the projection.
    assert!(
        points[2][0].abs() < 1e-6 && points[2][1].abs() < 1e-6,
        "{:?}",
        points[2]
    );

    let mut back = [[0.0, 0.0], [f64::NAN, 0.0]];
    projection.inverse(&mut back);
    assert!((back[0][0] + 75.5).abs() < 1e-12 && (back[0][1] - 38.16666666666666).abs() < 1e-12);
    assert!(back[1][0].is_nan() && back[1][1].is_nan());
}

#[test]
fn impossible_parameters_are_refused() {
    let refused = |result: Result<LambertConformalConic, Error>| {
        assert!(matches!(result, Err(Error::InvalidParameters(_))));
    };
    // Parallels at opposite latitudes make a cylinder, not a cone.
    refused(LambertConformalConic::new(
        GRS80, 30.0, -30.0, 0.0, 0.0, 0.0, 0.0,
    ));
    // A standard parallel at a pole.
    refused(LambertConformalConic::new(
        GRS80, 90.0, 60.0, 0.0, 0.0, 0.0, 0.0,
    ));
    refused(LambertConformalConic::new(
        GRS80, 60.0, -90.0, 0.0, 0.0, 0.0, 0.0,
    ));
    // Not an ellipsoid.
    let flat = Ellipsoid {
        semi_major: 0.0,
        inv_flattening: 298.0,
    };
    refused(LambertConformalConic::new(
        flat, 33.0, 45.0, 23.0, -96.0, 0.0, 0.0,
    ));
}
