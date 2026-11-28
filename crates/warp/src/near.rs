// Ported from GDAL 3.13.3, file alg/gdalwarpkernel.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  High Performance Image Reprojector
//  * Purpose:  Implementation of the GDALWarpKernel class.  Implements the actual
//  *           image warping for a "chunk" of input and output imagery already
//  *           loaded into memory.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 2003, Frank Warmerdam <warmerdam@pobox.com>
//  * Copyright (c) 2008-2013, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! Nearest neighbor warping, GDAL's `near`.
//!
//! Two things are ported from GDAL's warp kernel. A target pixel is sampled
//! at its center, half a pixel in from its corner. And the source pixel for
//! a position is chosen by the rule in `GWKCheckAndComputeSrcOffsets`,
//! including its small allowance at the far edges.
//!
//! GDAL does not project every pixel: by default it projects some and
//! interpolates between them, within an eighth of a pixel. This warp projects
//! every pixel exactly.

use vigeo_core::{GeoTransform, Projection, RasterSource, Window};

use crate::Error;

/// A window of a target grid: where it lies and how many pixels it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// From the window's pixel and line positions to positions in the
    /// target projection.
    pub geo_transform: GeoTransform,
    pub width: u32,
    pub height: u32,
}

/// GDAL's rule for the source pixel that holds a position along one axis,
/// or `None` when the position is outside the raster.
fn source_index(position: f64, size: u32) -> Option<u32> {
    // Written so that a position that is not a number counts as outside.
    if position.is_nan() || position < 0.0 {
        return None;
    }
    if position + 1e-10 > f64::from(size) {
        return None;
    }
    let index = (position + 1.0e-10) as u32;
    Some(if index == size { size - 1 } else { index })
}

/// Where the center of each pixel of a target window falls in a source
/// raster, as a pixel and line position, row by row.
///
/// This is the position step of [`warp_near`], on its own, so that it can
/// be compared with another program's positions. Every pixel is projected.
/// A position that cannot be projected comes back as not-a-number. Returns
/// `None` when the source's geotransform cannot be inverted.
pub fn source_positions(
    source_geo_transform: &GeoTransform,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
    target: &Target,
) -> Option<Vec<[f64; 2]>> {
    let to_pixel = source_geo_transform.invert()?;
    let mut positions = Vec::with_capacity(target.width as usize * target.height as usize);
    for line in 0..target.height {
        for pixel in 0..target.width {
            let (x, y) = target
                .geo_transform
                .apply(f64::from(pixel) + 0.5, f64::from(line) + 0.5);
            positions.push([x, y]);
        }
    }
    target_projection.inverse(&mut positions);
    source_projection.forward(&mut positions);
    for position in &mut positions {
        let (pixel, line) = to_pixel.apply(position[0], position[1]);
        *position = [pixel, line];
    }
    Some(positions)
}

/// Fills a target window from a source raster, taking for each target pixel
/// the source pixel that its center falls in.
///
/// `out` receives the window row by row, in the source's band count and
/// data type. Target pixels that fall outside the source are set to zero,
/// which for a color source with alpha is transparent. The return value is
/// the number of target pixels that got a source pixel.
///
/// The part of the source the window needs is read in one piece, so memory
/// follows the size of the target window and of that part. Warp a large
/// area as several windows.
pub fn warp_near<S: RasterSource>(
    source: &mut S,
    source_projection: &dyn Projection,
    target_projection: &dyn Projection,
    target: &Target,
    out: &mut [u8],
) -> Result<u64, Error<S::Error>> {
    let (source_width, source_height) = source.size();
    let bytes_per_pixel = source.band_count() as usize * source.data_type().size_bytes();
    let expected = u64::from(target.width) * u64::from(target.height) * bytes_per_pixel as u64;
    if out.len() as u64 != expected {
        return Err(Error::BufferSize {
            expected,
            found: out.len(),
        });
    }
    let geo_transform = source.geo_transform().ok_or(Error::NoGeoreferencing)?;
    // Where the center of each target pixel falls in the source.
    let positions = source_positions(&geo_transform, source_projection, target_projection, target)
        .ok_or(Error::NotInvertible)?;
    out.fill(0);
    if expected == 0 {
        return Ok(0);
    }

    let pick = |position: &[f64; 2]| {
        Some((
            source_index(position[0], source_width)?,
            source_index(position[1], source_height)?,
        ))
    };

    // The part of the source that the window needs.
    let mut needed: Option<(u32, u32, u32, u32)> = None;
    for (x, y) in positions.iter().filter_map(pick) {
        needed = Some(match needed {
            None => (x, y, x, y),
            Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
        });
    }
    let Some((x0, y0, x1, y1)) = needed else {
        return Ok(0);
    };
    let window = Window::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1);
    let mut part = vec![0u8; window.pixel_count() as usize * bytes_per_pixel];
    source
        .read_window(window, &mut part)
        .map_err(Error::Source)?;

    let mut filled = 0u64;
    for (position, target_pixel) in positions.iter().zip(out.chunks_exact_mut(bytes_per_pixel)) {
        if let Some((x, y)) = pick(position) {
            let at =
                ((y - y0) as usize * window.x_size as usize + (x - x0) as usize) * bytes_per_pixel;
            target_pixel.copy_from_slice(&part[at..at + bytes_per_pixel]);
            filled += 1;
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::source_index;

    #[test]
    fn positions_map_to_pixels_by_gdals_rule() {
        assert_eq!(source_index(0.0, 10), Some(0));
        assert_eq!(source_index(0.999, 10), Some(0));
        assert_eq!(source_index(1.0, 10), Some(1));
        assert_eq!(source_index(9.5, 10), Some(9));
        // A hair below a pixel line counts as on it.
        assert_eq!(source_index(3.0 - 1e-11, 10), Some(3));
        // The far edge itself still belongs to the last pixel.
        assert_eq!(source_index(10.0 - 1e-10, 10), Some(9));
        // Past either edge is outside.
        assert_eq!(source_index(10.0, 10), None);
        assert_eq!(source_index(10.5, 10), None);
        assert_eq!(source_index(-1e-9, 10), None);
        assert_eq!(source_index(-3.0, 10), None);
        assert_eq!(source_index(f64::NAN, 10), None);
        assert_eq!(source_index(f64::INFINITY, 10), None);
    }
}
