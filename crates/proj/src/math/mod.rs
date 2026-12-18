// Ported from libm 0.2.16, file src/math/mod.rs.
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

//! The math functions that the projections call, as code of this crate.
//!
//! Rust's standard library takes `sin`, `pow` and the like from each
//! system's own math library, and those give other last digits from one
//! system to the next. These are the same code everywhere, so a position
//! comes out as the same bits on every platform.
//!
//! The functions are copied from the `libm` crate, version 0.2.16: the
//! twelve that the projections call, and what those call. Each file starts
//! with the notice of the file it comes from. What is changed:
//!
//! - Tables are read with bounds checks, where the crate has `unsafe` code.
//! - The statements that only raise floating-point flags are left out.
//! - `sqrt` and `abs` are the standard library's. Both are exact everywhere.
//! - The part for angles of 2^20 * pi/2 radians (about 1.6 million) and
//!   more is left out. `sin`, `cos` and `tan` give not-a-number there. No
//!   projection here passes such an angle for a position: a latitude beyond
//!   90 degrees and a longitude beyond 10 radians are refused first.

// The copied code is kept as it is, digit for digit and in the same order, so
// that every result has the same bits as the crate's. These lints fire on it.
// The crate allows each of them too.
#![allow(
    clippy::approx_constant,
    clippy::assign_op_pattern,
    clippy::eq_op,
    clippy::excessive_precision,
    clippy::int_plus_one,
    clippy::needless_late_init
)]

// Private modules, and the twelve functions that the projections call.
mod asinh;
mod atan;
mod atan2;
mod atanh;
mod cos;
mod exp;
mod expm1;
mod expo2;
mod hypot;
mod k_cos;
mod k_sin;
mod k_tan;
mod log;
mod log1p;
mod pow;
mod rem_pio2;
mod scalbn;
mod sin;
mod sinh;
mod tan;
#[cfg(test)]
mod tests;

pub(crate) use self::asinh::asinh;
pub(crate) use self::atan::atan;
pub(crate) use self::atan2::atan2;
pub(crate) use self::atanh::atanh;
pub(crate) use self::cos::cos;
pub(crate) use self::exp::exp;
pub(crate) use self::hypot::hypot;
pub(crate) use self::log::log;
pub(crate) use self::pow::pow;
pub(crate) use self::sin::sin;
pub(crate) use self::sinh::sinh;
pub(crate) use self::tan::tan;

// Private re-imports, for the files of this module.
use self::expm1::expm1;
use self::expo2::expo2;
use self::k_cos::k_cos;
use self::k_sin::k_sin;
use self::k_tan::k_tan;
use self::log1p::log1p;
use self::rem_pio2::rem_pio2;
use self::scalbn::scalbn;

// The word helpers, as in `src/math/mod.rs` of the crate. `get_low_word` is
// not copied: nothing here calls it.

#[inline]
fn get_high_word(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32
}

#[inline]
fn with_set_high_word(f: f64, hi: u32) -> f64 {
    let mut tmp = f.to_bits();
    tmp &= 0x00000000_ffffffff;
    tmp |= (hi as u64) << 32;
    f64::from_bits(tmp)
}

#[inline]
fn with_set_low_word(f: f64, lo: u32) -> f64 {
    let mut tmp = f.to_bits();
    tmp &= 0xffffffff_00000000;
    tmp |= lo as u64;
    f64::from_bits(tmp)
}

#[inline]
fn combine_words(hi: u32, lo: u32) -> f64 {
    f64::from_bits(((hi as u64) << 32) | lo as u64)
}
