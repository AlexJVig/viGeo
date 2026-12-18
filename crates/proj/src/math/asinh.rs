// Ported from libm 0.2.16, file src/math/asinh.rs.
// That file carries no copyright or permission notice of its own. The crate's
// LICENSE.txt covers it. Its MIT license and its copyright statements follow
// word for word, as required.
// rust-lang/libm as a whole is available for use under the MIT license:
//
// ------------------------------------------------------------------------------
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//
// This Rust library contains the following copyrights:
//
//     Copyright (c) 2018 Jorge Aparicio
//
// Portions of this software are derived from third-party works licensed under
// terms compatible with the above MIT license:
//
// * musl libc https://www.musl-libc.org/. This library contains the following
//   copyright:
//
//       Copyright © 2005-2020 Rich Felker, et al.
//
// * The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
//   routines are available under the MIT license on a per-file basis.
//
// The musl libc COPYRIGHT file also includes the following notice relevant to
// math portions of the library:
//
// ------------------------------------------------------------------------------
// Much of the math library code (src/math/* and src/complex/*) is
// Copyright © 1993,2004 Sun Microsystems or
// Copyright © 2003-2011 David Schultz or
// Copyright © 2003-2009 Steven G. Kargl or
// Copyright © 2003-2009 Bruce D. Evans or
// Copyright © 2008 Stephen L. Moshier or
// Copyright © 2017-2018 Arm Limited
// and labelled as such in comments in the individual source files. All
// have been licensed under extremely permissive terms.
// ------------------------------------------------------------------------------
//
// Copyright notices are retained in src/* files where relevant.

// Changes from the original: the last `else` branch, which only raised
// floating-point flags for |x| < 0x1p-26, is left out. `sqrt` is the standard
// library's, which is exact. The `no_panic` attribute is left out.

use super::{log, log1p};

const LN2: f64 = 0.693147180559945309417232121458176568; /* 0x3fe62e42,  0xfefa39ef*/

/* asinh(x) = sign(x)*log(|x|+sqrt(x*x+1)) ~= x - x^3/6 + o(x^5) */
/// Inverse hyperbolic sine (f64)
///
/// Calculates the inverse hyperbolic sine of `x`.
/// Is defined as `sgn(x)*log(|x|+sqrt(x*x+1))`.
pub(crate) fn asinh(mut x: f64) -> f64 {
    let mut u = x.to_bits();
    let e = ((u >> 52) as usize) & 0x7ff;
    let sign = (u >> 63) != 0;

    /* |x| */
    u &= (!0) >> 1;
    x = f64::from_bits(u);

    if e >= 0x3ff + 26 {
        /* |x| >= 0x1p26 or inf or nan */
        x = log(x) + LN2;
    } else if e >= 0x3ff + 1 {
        /* |x| >= 2 */
        x = log(2.0 * x + 1.0 / ((x * x + 1.0).sqrt() + x));
    } else if e >= 0x3ff - 26 {
        /* |x| >= 0x1p-26, up to 1.6ulp error in [0.125,0.5] */
        x = log1p(x + x * x / ((x * x + 1.0).sqrt() + 1.0));
    }

    if sign { -x } else { x }
}
