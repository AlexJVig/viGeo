// Ported from PROJ 9.8.1, files src/ell_set.cpp, src/tsfn.cpp, src/msfn.cpp,
// src/phi2.cpp and src/adjlon.cpp.
// Those files carry no copyright or permission notice of their own. PROJ's
// COPYING file covers them. It follows word for word, as required.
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
//
// Ported from PROJ 9.8.1, file src/fwd.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  * Project:  PROJ.4
//  * Purpose:  Forward operation invocation
//  * Author:   Thomas Knudsen,  thokn@sdfe.dk,  2018-01-02
//  *           Based on material from Gerald Evenden (original pj_fwd)
//  *           and Piyush Agram (original pj_fwd3d)
//  *
//  ******************************************************************************
//  * Copyright (c) 2000, Frank Warmerdam
//  * Copyright (c) 2018, Thomas Knudsen / SDFE
//  *
//  * Permission is hereby granted, free of charge, to any person obtaining a
//  * copy of this software and associated documentation files (the "Software"),
//  * to deal in the Software without restriction, including without limitation
//  * the rights to use, copy, modify, merge, publish, distribute, sublicense,
//  * and/or sell copies of the Software, and to permit persons to whom the
//  * Software is furnished to do so, subject to the following conditions:
//  *
//  * The above copyright notice and this permission notice shall be included
//  * in all copies or substantial portions of the Software.
//  *
//  * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//  * OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//  * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
//  * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//  * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//  * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//  * DEALINGS IN THE SOFTWARE.
//  *****************************************************************************/
//
// Ported from PROJ 9.8.1, file src/inv.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  * Project:  PROJ.4
//  * Purpose:  Inverse operation invocation
//  * Author:   Thomas Knudsen,  thokn@sdfe.dk,  2018-01-02
//  *           Based on material from Gerald Evenden (original pj_inv)
//  *           and Piyush Agram (original pj_inv3d)
//  *
//  ******************************************************************************
//  * Copyright (c) 2000, Frank Warmerdam
//  * Copyright (c) 2018, Thomas Knudsen / SDFE
//  *
//  * Permission is hereby granted, free of charge, to any person obtaining a
//  * copy of this software and associated documentation files (the "Software"),
//  * to deal in the Software without restriction, including without limitation
//  * the rights to use, copy, modify, merge, publish, distribute, sublicense,
//  * and/or sell copies of the Software, and to permit persons to whom the
//  * Software is furnished to do so, subject to the following conditions:
//  *
//  * The above copyright notice and this permission notice shall be included
//  * in all copies or substantial portions of the Software.
//  *
//  * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//  * OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//  * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
//  * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//  * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//  * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//  * DEALINGS IN THE SOFTWARE.
//  *****************************************************************************/
//! The pieces of PROJ that every projection here shares.
//!
//! The names are PROJ's. `Shape` holds what PROJ derives from the ellipsoid
//! (`ell_set.cpp`). `pj_tsfn`, `pj_msfn`, `pj_phi2`, `pj_sinhpsi2tanphi` and
//! `adjlon` are PROJ's functions of the same names. `fwd_prepare`,
//! `fwd_finalize`, `inv_prepare` and `inv_finalize` are the steps PROJ runs
//! around a projection's own formulas (`fwd.cpp`, `inv.cpp`), for a classic
//! projection in metres on the Greenwich meridian: no datum shift, no grids,
//! no axis swap and no unit conversion.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::Error;
use crate::math;

/// PROJ's `PJ_EPS_LAT`.
const PJ_EPS_LAT: f64 = 1e-12;

/// The ellipsoid as the projections need it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    /// Semi-major axis.
    pub(crate) a: f64,
    /// One over the semi-major axis.
    pub(crate) ra: f64,
    /// Eccentricity squared.
    pub(crate) es: f64,
    /// Eccentricity.
    pub(crate) e: f64,
}

impl Shape {
    /// From the semi-major axis and the inverse flattening, the way PROJ
    /// treats `+a=` and `+rf=`. An inverse flattening of zero is a sphere.
    pub(crate) fn new(semi_major: f64, inv_flattening: f64) -> Result<Self, Error> {
        if !(semi_major.is_finite() && semi_major > 0.0) {
            return Err(Error::InvalidParameters(format!(
                "the semi-major axis is {semi_major}"
            )));
        }
        let es = if inv_flattening == 0.0 {
            0.0
        } else {
            if !(inv_flattening.is_finite() && inv_flattening > 0.0) {
                return Err(Error::InvalidParameters(format!(
                    "the inverse flattening is {inv_flattening}"
                )));
            }
            let f = 1.0 / inv_flattening;
            2.0 * f - f * f
        };
        Ok(Shape {
            a: semi_major,
            ra: 1.0 / semi_major,
            es,
            e: es.sqrt(),
        })
    }
}

/// Reduces a longitude to the range of plus or minus pi.
pub(crate) fn adjlon(mut longitude: f64) -> f64 {
    // Let longitude slightly overshoot, to avoid spurious sign switching at
    // the date line.
    if longitude.abs() < PI + 1e-12 {
        return longitude;
    }
    // Adjust to the 0..2pi range.
    longitude += PI;
    // Remove an integral number of revolutions.
    longitude -= TAU * (longitude / TAU).floor();
    // Adjust back to the -pi..pi range.
    longitude -= PI;
    longitude
}

/// The function ts(phi) of Snyder (1987), equation 7-10: exp(-psi), where psi
/// is the isometric latitude.
pub(crate) fn pj_tsfn(phi: f64, sinphi: f64, e: f64) -> f64 {
    let cosphi = math::cos(phi);
    // exp(-asinh(tan(phi))) = 1 / (tan(phi) + sec(phi))
    //                       = cos(phi) / (1 + sin(phi)), good for phi > 0
    //                       = (1 - sin(phi)) / cos(phi), good for phi < 0
    math::exp(e * math::atanh(e * sinphi))
        * if sinphi > 0.0 {
            cosphi / (1.0 + sinphi)
        } else {
            (1.0 - sinphi) / cosphi
        }
}

/// The constant small m.
pub(crate) fn pj_msfn(sinphi: f64, cosphi: f64, es: f64) -> f64 {
    cosphi / (1.0 - es * sinphi * sinphi).sqrt()
}

/// Converts tau' = sinh(psi) = tan(chi) to tau = tan(phi), by Newton's
/// method. Returns `None` when the iteration does not settle, where PROJ
/// sets an error.
pub(crate) fn pj_sinhpsi2tanphi(taup: f64, e: f64) -> Option<f64> {
    const NUMIT: i32 = 5;
    let rooteps = f64::EPSILON.sqrt();
    // The criterion for Newton's method.
    let tol = rooteps / 10.0;
    // The threshold above which the large-argument limit is exact.
    let tmax = 2.0 / rooteps;
    let e2m = 1.0 - e * e;
    let stol = tol * taup.abs().max(1.0);
    // The initial guess. 70 corresponds to chi = 89.18 degrees.
    let mut tau = if taup.abs() > 70.0 {
        taup * math::exp(e * math::atanh(e))
    } else {
        taup / e2m
    };
    // This also handles infinities and not-a-number.
    if tau.abs().partial_cmp(&tmax) != Some(std::cmp::Ordering::Less) {
        return Some(tau);
    }
    let mut i = NUMIT;
    while i > 0 {
        let tau1 = (1.0 + tau * tau).sqrt();
        let sig = math::sinh(e * math::atanh(e * tau / tau1));
        let taupa = (1.0 + sig * sig).sqrt() * tau - sig * tau1;
        let dtau = (taup - taupa) * (1.0 + e2m * (tau * tau))
            / (e2m * tau1 * (1.0 + taupa * taupa).sqrt());
        tau += dtau;
        // The test is written backwards so that not-a-number ends the loop.
        if dtau.abs().partial_cmp(&stol) == Some(std::cmp::Ordering::Less) || dtau.is_nan() {
            break;
        }
        i -= 1;
    }
    if i == 0 {
        return None;
    }
    Some(tau)
}

/// The latitude for a given ts, the inverse of `pj_tsfn`.
pub(crate) fn pj_phi2(ts0: f64, e: f64) -> Option<f64> {
    pj_sinhpsi2tanphi((1.0 / ts0 - ts0) / 2.0, e).map(math::atan)
}

/// What PROJ does to a geographic position before a projection's forward
/// formulas. Takes degrees. Returns the longitude from the central meridian
/// and the latitude, in radians, or `None` for a position PROJ rejects.
pub(crate) fn fwd_prepare(longitude: f64, latitude: f64, lam0: f64) -> Option<(f64, f64)> {
    let mut lam = longitude.to_radians();
    let mut phi = latitude.to_radians();

    // Check for latitude or longitude over-range.
    let t = phi.abs() - FRAC_PI_2;
    if t > PJ_EPS_LAT {
        return None;
    }
    if !(-10.0..=10.0).contains(&lam) {
        return None;
    }

    // Clamp latitude to the -90..90 degree range.
    phi = phi.clamp(-FRAC_PI_2, FRAC_PI_2);

    // Ensure longitude is in the -pi:pi range.
    lam = adjlon(lam);

    // Distance from the central meridian.
    lam -= lam0;

    // Ensure longitude is in the -pi:pi range.
    lam = adjlon(lam);

    Some((lam, phi))
}

/// What PROJ does to a projection's forward result: from units of the
/// semi-major axis to metres, then the false easting and northing.
pub(crate) fn fwd_finalize(x: f64, y: f64, shape: &Shape, x0: f64, y0: f64) -> [f64; 2] {
    [x * shape.a + x0, y * shape.a + y0]
}

/// What PROJ does to a projected position before a projection's inverse
/// formulas: remove the false easting and northing, then go to units of the
/// semi-major axis.
pub(crate) fn inv_prepare(x: f64, y: f64, shape: &Shape, x0: f64, y0: f64) -> (f64, f64) {
    ((x - x0) * shape.ra, (y - y0) * shape.ra)
}

/// What PROJ does to a projection's inverse result. Takes radians, with the
/// longitude counted from the central meridian. Returns degrees.
pub(crate) fn inv_finalize(lam: f64, phi: f64, lam0: f64) -> [f64; 2] {
    // Adjust longitude to the central meridian.
    let lam = adjlon(lam + lam0);
    [lam.to_degrees(), phi.to_degrees()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjlon_wraps_into_plus_or_minus_pi() {
        assert_eq!(adjlon(1.0), 1.0);
        assert_eq!(adjlon(-3.0), -3.0);
        assert!((adjlon(4.0) - (4.0 - TAU)).abs() < 1e-15);
        assert!((adjlon(-4.0) - (TAU - 4.0)).abs() < 1e-15);
        assert!((adjlon(7.0 * PI) - PI).abs() < 1e-12 || (adjlon(7.0 * PI) + PI).abs() < 1e-12);
    }

    #[test]
    fn phi2_inverts_tsfn() {
        let e = Shape::new(6378137.0, 298.257222101).unwrap().e;
        for degrees in [-89.0f64, -45.0, -1.0, 0.0, 0.5, 38.5, 72.0, 89.9] {
            let phi = degrees.to_radians();
            let back = pj_phi2(pj_tsfn(phi, math::sin(phi), e), e).unwrap();
            assert!(
                (back - phi).abs() < 1e-14,
                "{degrees}: {back} against {phi}"
            );
        }
    }

    #[test]
    fn shape_follows_the_inverse_flattening() {
        let sphere = Shape::new(6371000.0, 0.0).unwrap();
        assert_eq!((sphere.es, sphere.e), (0.0, 0.0));
        let grs80 = Shape::new(6378137.0, 298.257222101).unwrap();
        assert!((grs80.es - 0.00669438002290).abs() < 1e-14);
        assert!(Shape::new(0.0, 298.0).is_err());
        assert!(Shape::new(6378137.0, -1.0).is_err());
    }
}
