// Ported from libm 0.2.16, file src/math/generic/scalbn.rs.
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

// Changed from the original: written for f64 only, in place of the generic
// float type, and with the three lines of `src/math/scalbn.rs` that call it
// folded in. The f16 branch and the `debug_assert!`s are left out. The
// constants are those of f64, with the names the original takes from its
// float trait.

/// The bitwidth of the significand.
const SIG_BITS: u32 = 52;

/// The saturated value of the exponent, as the infinite representation has it.
const EXP_SAT: u32 = 0x7ff;

/// The exponent bias value.
const EXP_BIAS: u32 = EXP_SAT >> 1;

/// Maximum unbiased exponent value.
const EXP_MAX: i32 = EXP_BIAS as i32;

/// Minimum *NORMAL* unbiased exponent value.
const EXP_MIN: i32 = -(EXP_MAX - 1);

/// Constructs an f64 of positive sign and null significand from an exponent.
fn from_exponent(exponent: u32) -> f64 {
    f64::from_bits(((exponent & EXP_SAT) as u64) << SIG_BITS)
}

/// Scale the exponent.
///
/// From N3220:
///
/// > The scalbn and scalbln functions compute `x * b^n`, where `b = FLT_RADIX` if the return type
/// > of the function is a standard floating type, or `b = 10` if the return type of the function
/// > is a decimal floating type. A range error occurs for some finite x, depending on n.
/// >
/// > [...]
/// >
/// > * `scalbn(±0, n)` returns `±0`.
/// > * `scalbn(x, 0)` returns `x`.
/// > * `scalbn(±∞, n)` returns `±∞`.
/// >
/// > If the calculation does not overflow or underflow, the returned value is exact and
/// > independent of the current rounding direction mode.
pub(super) fn scalbn(mut x: f64, mut n: i32) -> f64 {
    // Bits including the implicit bit
    let sig_total_bits = SIG_BITS + 1;

    // Maximum and minimum values when biased
    let exp_max = EXP_MAX;
    let exp_min = EXP_MIN;

    // 2 ^ Emax, maximum positive with null significand (0x1p1023 for f64)
    let f_exp_max = from_exponent(EXP_BIAS << 1);

    // 2 ^ Emin, minimum positive normal with null significand (0x1p-1022 for f64)
    let f_exp_min = from_exponent(1);

    // 2 ^ sig_total_bits, moltiplier to normalize subnormals (0x1p53 for f64)
    let f_pow_subnorm = from_exponent(sig_total_bits + EXP_BIAS);

    /*
     * The goal is to multiply `x` by a scale factor that applies `n`. However, there are cases
     * where `2^n` is not representable by `F` but the result should be, e.g. `x = 2^Emin` with
     * `n = -EMin + 2` (one out of range of 2^Emax). To get around this, reduce the magnitude of
     * the final scale operation by prescaling by the max/min power representable by `F`.
     */

    if n > exp_max {
        // Worse case positive `n`: `x`  is the minimum subnormal value, the result is `F::MAX`.
        // This can be reached by three scaling multiplications (two here and one final).
        x *= f_exp_max;
        n -= exp_max;
        if n > exp_max {
            x *= f_exp_max;
            n -= exp_max;
            if n > exp_max {
                n = exp_max;
            }
        }
    } else if n < exp_min {
        // When scaling toward 0, the prescaling is limited to a value that does not allow `x` to
        // go subnormal. This avoids double rounding.

        // `mul` s.t. `!(x * mul).is_subnormal() ∀ x`
        let mul = f_exp_min * f_pow_subnorm;
        let add = -exp_min - sig_total_bits as i32;

        // Worse case negative `n`: `x`  is the maximum positive value, the result is `F::MIN`.
        // This must be reachable by three scaling multiplications (two here and one final).
        x *= mul;
        n += add;

        if n < exp_min {
            x *= mul;
            n += add;

            if n < exp_min {
                n = exp_min;
            }
        }
    }

    let scale = from_exponent((EXP_BIAS as i32 + n) as u32);
    x * scale
}
