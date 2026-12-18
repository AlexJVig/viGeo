// Ported from PROJ 9.8.1, file src/projections/merc.cpp.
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

//! Web Mercator, the projection of web map tiles (EPSG:3857).
//!
//! Ported from PROJ's `webmerc` projection, which is its spherical Mercator
//! with the scale factor fixed at one. The formulas are for a sphere, but
//! they are fed latitudes measured on the WGS 84 ellipsoid and scaled by its
//! semi-major axis. That is what makes it "pseudo" Mercator.

use vigeo_core::Projection;

use crate::math;
use crate::pj::{Shape, fwd_finalize, fwd_prepare, inv_finalize, inv_prepare};

/// The semi-major axis of WGS 84, in metres.
const WGS84_SEMI_MAJOR: f64 = 6378137.0;

/// Web Mercator on the WGS 84 semi-major axis.
#[derive(Clone, Debug)]
pub struct WebMercator {
    shape: Shape,
    /// Scale factor. PROJ fixes it at one for this projection.
    k0: f64,
}

impl WebMercator {
    pub fn new() -> Self {
        WebMercator {
            // The projection only uses the semi-major axis.
            shape: Shape {
                a: WGS84_SEMI_MAJOR,
                ra: 1.0 / WGS84_SEMI_MAJOR,
                es: 0.0,
                e: 0.0,
            },
            k0: 1.0,
        }
    }

    /// PROJ's `merc_s_forward`, between PROJ's forward steps.
    fn forward_point(&self, longitude: f64, latitude: f64) -> Option<[f64; 2]> {
        let (lam, phi) = fwd_prepare(longitude, latitude, 0.0)?;
        let x = self.k0 * lam;
        let y = self.k0 * math::asinh(math::tan(phi));
        Some(fwd_finalize(x, y, &self.shape, 0.0, 0.0))
    }

    /// PROJ's `merc_s_inverse`, between PROJ's inverse steps.
    fn inverse_point(&self, x: f64, y: f64) -> [f64; 2] {
        let (x, y) = inv_prepare(x, y, &self.shape, 0.0, 0.0);
        let phi = math::atan(math::sinh(y / self.k0));
        let lam = x / self.k0;
        inv_finalize(lam, phi, 0.0)
    }
}

impl Default for WebMercator {
    fn default() -> Self {
        Self::new()
    }
}

impl Projection for WebMercator {
    fn forward(&self, points: &mut [[f64; 2]]) {
        for point in points {
            *point = self
                .forward_point(point[0], point[1])
                .unwrap_or([f64::NAN; 2]);
        }
    }

    fn inverse(&self, points: &mut [[f64; 2]]) {
        for point in points {
            *point = self.inverse_point(point[0], point[1]);
        }
    }
}
