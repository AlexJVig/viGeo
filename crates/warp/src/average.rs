// Ported from GDAL 3.13.3, file gcore/overview.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GDAL Core
//  * Purpose:  Helper code to implement overview support in different drivers.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 2000, Frank Warmerdam
//  * Copyright (c) 2007-2010, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//
// Ported from GDAL 3.13.3, file gcore/rasterio.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GDAL Core
//  * Purpose:  Contains default implementation of GDALRasterBand::IRasterIO()
//  *           and supporting functions of broader utility.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 1998, Frank Warmerdam
//  * Copyright (c) 2007-2014, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! Halving a raster by averaging, GDAL's `average`.
//!
//! Each target pixel is the mean of a block of two by two source pixels.
//! The rules are the ones GDAL applies when it reads a raster with an alpha
//! band at half size, band by band:
//!
//! - From `GDALRasterBand::RasterIOResampled` in `rasterio.cpp`: the alpha
//!   band is the mask of the color bands, and has no mask of its own.
//! - From `GDALResampleChunk_AverageOrRMS_T` in `overview.cpp`: a color is
//!   the mean of the block's pixels whose alpha is not zero, each counting
//!   the same whatever its alpha, and zero when there is none. The alpha is
//!   the mean of all four. A mean ending in one half goes up.
//!
//! GDAL works the color mean of a partly transparent chunk in floating
//! point, with weights that are a hair off one. There a mean that ends in
//! exactly one half can come out one lower than here. This code uses whole
//! numbers throughout.

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// Halves a raster of 8-bit red, green, blue and alpha pixels with GDAL's
/// `average`.
///
/// `target` gets `width` by `height` pixels. `source` holds twice as many
/// each way, row by row from the top, four bytes to a pixel.
///
/// # Panics
///
/// If either buffer does not have that size.
pub fn average_half_rgba8(source: &[u8], width: usize, height: usize, target: &mut [u8]) {
    assert_eq!(
        target.len(),
        width * height * BPP,
        "the target buffer does not hold {width} by {height} pixels"
    );
    assert_eq!(
        source.len(),
        4 * width * height * BPP,
        "the source buffer does not hold twice {width} by {height} pixels"
    );
    if target.is_empty() {
        return;
    }

    let source_row = 2 * width * BPP;
    for (line, out_row) in target.chunks_exact_mut(width * BPP).enumerate() {
        let upper = &source[2 * line * source_row..][..source_row];
        let lower = &source[(2 * line + 1) * source_row..][..source_row];
        for (pixel, out) in out_row.as_chunks_mut::<BPP>().0.iter_mut().enumerate() {
            let at = 2 * pixel * BPP;
            let block = [
                &upper[at..at + BPP],
                &upper[at + BPP..at + 2 * BPP],
                &lower[at..at + BPP],
                &lower[at + BPP..at + 2 * BPP],
            ];

            let mut colors = [0u32; 3];
            let mut counted = 0u32;
            let mut alpha = 0u32;
            for source_pixel in block {
                alpha += u32::from(source_pixel[3]);
                if source_pixel[3] != 0 {
                    counted += 1;
                    for (sum, value) in colors.iter_mut().zip(source_pixel) {
                        *sum += u32::from(*value);
                    }
                }
            }
            for (value, sum) in out.iter_mut().zip(colors) {
                // The mean, with one half going up. Zero when no pixel counts.
                *value = match counted {
                    0 => 0,
                    _ => ((sum + counted / 2) / counted) as u8,
                };
            }
            out[3] = ((alpha + 2) / 4) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One target pixel from four source pixels, given left to right and
    /// top to bottom.
    fn one(block: [[u8; 4]; 4]) -> [u8; 4] {
        let source: Vec<u8> = block.concat();
        let mut target = [0u8; 4];
        average_half_rgba8(&source, 1, 1, &mut target);
        target
    }

    #[test]
    fn opaque_pixels_give_the_plain_mean() {
        // Four pixels of the Washington sectional, and GDAL's answer for
        // them.
        assert_eq!(
            one([
                [216, 216, 200, 255],
                [216, 232, 200, 255],
                [216, 216, 200, 255],
                [200, 216, 200, 255],
            ]),
            [212, 220, 200, 255]
        );
    }

    #[test]
    fn a_mean_ending_in_one_half_goes_up() {
        // Red is 530 / 4 = 132.5, green 176.25, blue 178.75.
        assert_eq!(
            one([
                [232, 232, 216, 255],
                [232, 232, 200, 255],
                [42, 120, 147, 255],
                [24, 121, 152, 255],
            ]),
            [133, 176, 179, 255]
        );
        // And with two pixels: 3 / 2 = 1.5.
        assert_eq!(
            one([[1, 0, 9, 255], [2, 0, 10, 255], [0; 4], [0; 4]]),
            [2, 0, 10, 128]
        );
    }

    #[test]
    fn transparent_pixels_do_not_darken_the_color() {
        // The chart's edge as GDAL averaged it: two pixels of chart, two of
        // nothing. The color stays, and the alpha is halved.
        assert_eq!(
            one([[0; 4], [0; 4], [80, 83, 80, 255], [80, 83, 80, 255]]),
            [80, 83, 80, 128]
        );
        // A transparent pixel's own color is ignored too.
        assert_eq!(
            one([
                [9, 9, 9, 0],
                [200, 100, 50, 255],
                [9, 9, 9, 0],
                [9, 9, 9, 0]
            ]),
            [200, 100, 50, 64]
        );
        // Three of four: 255 * 3 / 4 = 191.25.
        assert_eq!(
            one([
                [10, 20, 30, 255],
                [10, 20, 31, 255],
                [10, 21, 32, 255],
                [0; 4]
            ]),
            [10, 20, 31, 191]
        );
    }

    #[test]
    fn nothing_gives_nothing() {
        assert_eq!(one([[0; 4]; 4]), [0; 4]);
        assert_eq!(one([[7, 7, 7, 0]; 4]), [0; 4]);
    }

    #[test]
    fn a_partly_transparent_pixel_counts_in_full() {
        // The color of a pixel with alpha 1 weighs as much as an opaque one.
        assert_eq!(
            one([[100, 100, 100, 1], [200, 200, 200, 255], [0; 4], [0; 4]]),
            [150, 150, 150, 64]
        );
        // An alpha that rounds to zero leaves the color in place, as GDAL's
        // separate bands do.
        assert_eq!(
            one([[100, 110, 120, 1], [0; 4], [0; 4], [0; 4]]),
            [100, 110, 120, 0]
        );
    }

    #[test]
    fn every_block_goes_to_its_own_pixel() {
        // Four by two source pixels, each block one flat color.
        let color = |value: u8| [value, value, value, 255];
        let mut source = Vec::new();
        for _ in 0..2 {
            for value in [10u8, 10, 20, 20] {
                source.extend_from_slice(&color(value));
            }
        }
        let mut target = [0u8; 8];
        average_half_rgba8(&source, 2, 1, &mut target);
        assert_eq!(target, [10, 10, 10, 255, 20, 20, 20, 255]);

        // Two by four: the blocks lie one above the other.
        let mut source = Vec::new();
        for value in [30u8, 30, 40, 40] {
            source.extend_from_slice(&color(value));
            source.extend_from_slice(&color(value));
        }
        let mut target = [0u8; 8];
        average_half_rgba8(&source, 1, 2, &mut target);
        assert_eq!(target, [30, 30, 30, 255, 40, 40, 40, 255]);
    }

    #[test]
    fn an_empty_raster_is_fine() {
        average_half_rgba8(&[], 0, 0, &mut []);
        average_half_rgba8(&[], 0, 3, &mut []);
    }

    #[test]
    #[should_panic(expected = "the source buffer")]
    fn a_wrong_source_size_is_refused() {
        average_half_rgba8(&[0u8; 12], 1, 1, &mut [0u8; 4]);
    }
}
