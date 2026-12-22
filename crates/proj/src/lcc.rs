// Ported from PROJ 9.8.1, file src/projections/lcc.cpp.
// That file carries no copyright or permission notice of its own. PROJ's
// COPYING file covers it. It follows word for word, as required.
// All source, data files and other contents of the PROJ package are
// available under the following terms.  Note that the PROJ 4.3 and earlier
// was "public domain" as is common with US government work, but apparently
// this is not a well defined legal term in many countries. Frank Warmerdam placed
// everything under the following MIT style license because he believed it is
// effectively the same as public domain, allowing anyone to use the code as
// they wish, including making proprietary derivatives.
//
// Initial PROJ 4.3 public domain code was put as Frank Warmerdam as copyright
// holder, but he didn't mean to imply he did the work. Essentially all work was
// done by Gerald Evenden.
//
// Copyright information can be found in source files.
//
//  --------------
//
//  Permission is hereby granted, free of charge, to any person obtaining a
//  copy of this software and associated documentation files (the "Software"),
//  to deal in the Software without restriction, including without limitation
//  the rights to use, copy, modify, merge, publish, distribute, sublicense,
//  and/or sell copies of the Software, and to permit persons to whom the
//  Software is furnished to do so, subject to the following conditions:
//
//  The above copyright notice and this permission notice shall be included
//  in all copies or substantial portions of the Software.
//
//  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//  OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//  FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
//  THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//  FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//  DEALINGS IN THE SOFTWARE.

//! Lambert Conformal Conic.
//!
//! Ported from PROJ's `lcc` projection: its set-up, its forward function and
//! its inverse function, for the ellipsoid and for the sphere. The variable
//! names are PROJ's: `n`, `rho0` and `c` are the cone constant, the radius at
//! the latitude of origin and the scale constant.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use vigeo_core::{Ellipsoid, Projection};

use crate::Error;
use crate::math;
use crate::pj::{
    Shape, fwd_finalize, fwd_prepare, inv_finalize, inv_prepare, pj_msfn, pj_phi2, pj_tsfn,
};

const EPS10: f64 = 1.0e-10;

/// Lambert Conformal Conic with two standard parallels.
///
/// When both parallels are the same latitude, the cone touches the ellipsoid
/// there instead of cutting it.
#[derive(Clone, Debug)]
pub struct LambertConformalConic {
    shape: Shape,
    /// Central meridian, in radians.
    lam0: f64,
    /// False easting and northing, in metres.
    x0: f64,
    y0: f64,
    /// Scale factor. Always one for this form of the projection.
    k0: f64,
    n: f64,
    rho0: f64,
    c: f64,
}

impl LambertConformalConic {
    /// The parameters carry GDAL's names. Angles are in degrees and lengths
    /// in metres.
    pub fn new(
        ellipsoid: Ellipsoid,
        standard_parallel_1: f64,
        standard_parallel_2: f64,
        latitude_of_origin: f64,
        central_meridian: f64,
        false_easting: f64,
        false_northing: f64,
    ) -> Result<Self, Error> {
        let shape = Shape::new(ellipsoid.semi_major, ellipsoid.inv_flattening)?;
        let phi1 = standard_parallel_1.to_radians();
        let phi2 = standard_parallel_2.to_radians();
        let phi0 = latitude_of_origin.to_radians();
        let invalid = |what: &str| Err(Error::InvalidParameters(what.to_string()));

        // PROJ refuses this in its set-up that all projections share, with
        // "|lat_0| should be <= 90°". A not-a-number is refused too.
        if phi0.is_nan() || phi0.abs() > FRAC_PI_2 {
            return invalid("the latitude of origin must be between -90 and 90 degrees");
        }
        if (phi1 + phi2).abs() < EPS10 {
            return invalid("the two standard parallels must not be opposite latitudes");
        }
        let mut sinphi = math::sin(phi1);
        let mut n = sinphi;
        let cosphi = math::cos(phi1);
        if cosphi.abs() < EPS10 || phi1.abs() >= FRAC_PI_2 {
            return invalid("the first standard parallel must be between -90 and 90 degrees");
        }
        if math::cos(phi2).abs() < EPS10 || phi2.abs() >= FRAC_PI_2 {
            return invalid("the second standard parallel must be between -90 and 90 degrees");
        }

        let secant = (phi1 - phi2).abs() >= EPS10;
        let (rho0, c) = if shape.es != 0.0 {
            let m1 = pj_msfn(sinphi, cosphi, shape.es);
            let ml1 = pj_tsfn(phi1, sinphi, shape.e);
            if secant {
                // Secant cone.
                sinphi = math::sin(phi2);
                n = math::log(m1 / pj_msfn(sinphi, math::cos(phi2), shape.es));
                if n == 0.0 {
                    return invalid("the eccentricity is too close to one");
                }
                let ml2 = pj_tsfn(phi2, sinphi, shape.e);
                let denom = math::log(ml1 / ml2);
                if denom == 0.0 {
                    return invalid("the eccentricity is too close to one");
                }
                n /= denom;
            }
            let c = m1 * math::pow(ml1, -n) / n;
            let rho0 = c * if (phi0.abs() - FRAC_PI_2).abs() < EPS10 {
                0.0
            } else {
                math::pow(pj_tsfn(phi0, math::sin(phi0), shape.e), n)
            };
            (rho0, c)
        } else {
            if secant {
                n = math::log(cosphi / math::cos(phi2))
                    / math::log(
                        math::tan(FRAC_PI_4 + 0.5 * phi2) / math::tan(FRAC_PI_4 + 0.5 * phi1),
                    );
            }
            if n == 0.0 {
                // The likely reason is that the parallels are too close to
                // the equator.
                return invalid("the two standard parallels must not be opposite latitudes");
            }
            let c = cosphi * math::pow(math::tan(FRAC_PI_4 + 0.5 * phi1), n) / n;
            let rho0 = if (phi0.abs() - FRAC_PI_2).abs() < EPS10 {
                0.0
            } else {
                c * math::pow(math::tan(FRAC_PI_4 + 0.5 * phi0), -n)
            };
            (rho0, c)
        };

        Ok(LambertConformalConic {
            shape,
            lam0: central_meridian.to_radians(),
            x0: false_easting,
            y0: false_northing,
            k0: 1.0,
            n,
            rho0,
            c,
        })
    }

    /// PROJ's `lcc_e_forward`, between PROJ's forward steps.
    ///
    /// The radius `rho` follows from the latitude alone, and it is the long
    /// part of the math. `last` holds the bits of the last latitude that was
    /// worked out, with its `rho`. A point with the same latitude takes that
    /// `rho`. The first point with another latitude works its own out and
    /// keeps it. This is no approximation: it is the same function of the
    /// same number, called once where it was called for each point. A point
    /// that is refused keeps nothing.
    fn forward_point(
        &self,
        longitude: f64,
        latitude: f64,
        last: &mut Option<(u64, f64)>,
    ) -> Option<[f64; 2]> {
        let (lam, phi) = fwd_prepare(longitude, latitude, self.lam0)?;

        let rho = match *last {
            Some((bits, rho)) if bits == phi.to_bits() => rho,
            _ => {
                let rho = if (phi.abs() - FRAC_PI_2).abs() < EPS10 {
                    if phi * self.n <= 0.0 {
                        // The pole on the far side of the cone is at infinity.
                        return None;
                    }
                    0.0
                } else {
                    self.c
                        * if self.shape.es != 0.0 {
                            math::pow(pj_tsfn(phi, math::sin(phi), self.shape.e), self.n)
                        } else {
                            math::pow(math::tan(FRAC_PI_4 + 0.5 * phi), -self.n)
                        }
                };
                *last = Some((phi.to_bits(), rho));
                rho
            }
        };
        let lam = lam * self.n;
        let x = self.k0 * (rho * math::sin(lam));
        let y = self.k0 * (self.rho0 - rho * math::cos(lam));

        Some(fwd_finalize(x, y, &self.shape, self.x0, self.y0))
    }

    /// PROJ's `lcc_e_inverse`, between PROJ's inverse steps.
    fn inverse_point(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        let (mut x, mut y) = inv_prepare(x, y, &self.shape, self.x0, self.y0);

        x /= self.k0;
        y /= self.k0;
        y = self.rho0 - y;
        let mut rho = math::hypot(x, y);
        let (lam, phi) = if rho != 0.0 {
            if self.n < 0.0 {
                rho = -rho;
                x = -x;
                y = -y;
            }
            let phi = if self.shape.es != 0.0 {
                pj_phi2(math::pow(rho / self.c, 1.0 / self.n), self.shape.e)?
            } else {
                2.0 * math::atan(math::pow(self.c / rho, 1.0 / self.n)) - FRAC_PI_2
            };
            (math::atan2(x, y) / self.n, phi)
        } else {
            (0.0, if self.n > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 })
        };

        Some(inv_finalize(lam, phi, self.lam0))
    }
}

impl Projection for LambertConformalConic {
    fn forward(&self, points: &mut [[f64; 2]]) {
        // The points of a tile come row by row, and a row has one latitude.
        // See `forward_point`.
        let mut last: Option<(u64, f64)> = None;
        for point in points {
            *point = self
                .forward_point(point[0], point[1], &mut last)
                .unwrap_or([f64::NAN; 2]);
        }
    }

    fn inverse(&self, points: &mut [[f64; 2]]) {
        for point in points {
            *point = self
                .inverse_point(point[0], point[1])
                .unwrap_or([f64::NAN; 2]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same bits, where a not-a-number equals any other not-a-number.
    fn same_bits(a: [f64; 2], b: [f64; 2]) -> bool {
        a.into_iter()
            .zip(b)
            .all(|(p, q)| (p.is_nan() && q.is_nan()) || p.to_bits() == q.to_bits())
    }

    /// Latitudes in runs, in a bad order for a cache that is not careful: a
    /// latitude that comes back after another, both poles, a latitude that
    /// is refused, and a not-a-number. Each one has three longitudes, and a
    /// not-a-number longitude comes in the middle of a run.
    fn points() -> Vec<[f64; 2]> {
        let latitudes = [
            38.9,
            38.9,
            39.1,
            38.9,
            90.0,
            90.0,
            38.9,
            -90.0,
            -90.0,
            38.9,
            95.0,
            95.0,
            38.9,
            f64::NAN,
            f64::NAN,
            38.9,
            39.1,
            -38.9,
            -38.9,
            -39.1,
            -38.9,
        ];
        let mut points = Vec::new();
        for latitude in latitudes {
            for longitude in [-77.0, -76.0, -75.0] {
                points.push([longitude, latitude]);
            }
        }
        points.extend([[-77.0, 38.9], [f64::NAN, 38.9], [-76.0, 38.9]]);
        points
    }

    fn cones() -> Vec<LambertConformalConic> {
        let grs80 = Ellipsoid {
            semi_major: 6378137.0,
            inv_flattening: 298.257222101,
        };
        let sphere = Ellipsoid {
            semi_major: 6371000.0,
            inv_flattening: 0.0,
        };
        let new = |ellipsoid, p1, p2, phi0, lam0| {
            LambertConformalConic::new(ellipsoid, p1, p2, phi0, lam0, 0.0, 0.0).unwrap()
        };
        vec![
            // North, on the ellipsoid and on the sphere, and south.
            new(grs80, 38.66, 33.33, 38.16, -75.5),
            new(sphere, 38.66, 33.33, 38.16, -75.5),
            new(grs80, -38.66, -33.33, -38.16, -75.5),
            new(grs80, 40.0, 40.0, 40.0, -100.0),
        ]
    }

    #[test]
    fn a_slice_gives_what_each_point_gives_alone() {
        let points = points();
        for projection in cones() {
            let mut whole = points.clone();
            projection.forward(&mut whole);
            let mut refused = 0;
            for (start, result) in points.iter().zip(&whole) {
                let mut one = [*start];
                projection.forward(&mut one);
                assert!(
                    same_bits(one[0], *result),
                    "{start:?} gives {:?} alone, and {result:?} in a slice",
                    one[0]
                );
                if result[0].is_nan() {
                    refused += 1;
                }
            }
            // The test must reach both sides: points that are refused and
            // points that are not.
            assert!(refused > 10 && refused < points.len() - 10, "{refused}");
        }
    }

    #[test]
    fn a_latitude_of_origin_past_the_poles_is_refused() {
        let grs80 = Ellipsoid {
            semi_major: 6378137.0,
            inv_flattening: 298.257222101,
        };
        let sphere = Ellipsoid {
            semi_major: 6371000.0,
            inv_flattening: 0.0,
        };
        let with = |ellipsoid, phi0| {
            LambertConformalConic::new(ellipsoid, 38.66, 33.33, phi0, -75.5, 0.0, 0.0)
        };
        for ellipsoid in [grs80, sphere] {
            // The poles themselves, and a latitude like the chart's, are fine.
            for phi0 in [90.0, -90.0, 0.0, 38.16] {
                assert!(with(ellipsoid, phi0).is_ok(), "{phi0}");
            }
            // PROJ refuses these with "|lat_0| should be <= 90°". A latitude of
            // 360 would give a wrong position, and the others not-a-number.
            for phi0 in [
                90.000001,
                -90.000001,
                95.0,
                -95.0,
                200.0,
                360.0,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ] {
                match with(ellipsoid, phi0) {
                    Err(Error::InvalidParameters(why)) => assert_eq!(
                        why, "the latitude of origin must be between -90 and 90 degrees",
                        "{phi0}"
                    ),
                    other => panic!("{phi0} gave {other:?}"),
                }
            }
        }
    }

    #[test]
    fn a_refused_point_keeps_nothing() {
        // The far pole of the northern cone is refused. The same latitude,
        // twice, gives the same answer, and the points around it are not
        // spoiled.
        let projection = &cones()[0];
        let mut points = [
            [-77.0, 38.9],
            [-77.0, -90.0],
            [-77.0, -90.0],
            [-77.0, 38.9],
            [-77.0, 95.0],
            [-77.0, 95.0],
            [-77.0, 38.9],
        ];
        let mut alone = [[-77.0, 38.9]];
        projection.forward(&mut alone);
        projection.forward(&mut points);
        for index in [0, 3, 6] {
            assert!(same_bits(points[index], alone[0]), "{index}");
        }
        for index in [1, 2, 4, 5] {
            assert!(points[index][0].is_nan() && points[index][1].is_nan());
        }
    }
}
