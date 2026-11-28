// Ported from GDAL 3.13.3, file gcore/tiff_common.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GDAL Core
//  * Purpose:  Common code shared between the GTiff and libertiff drivers
//  * Author:   Even Rouault <even dot rouault at spatialys.com>
//  *
//  ******************************************************************************
//  * Copyright (c) 2024, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! The color table of a palette TIFF.
//!
//! Ported from `TIFFColorMapTagToColorTable`, for the case where the caller
//! does not choose a multiplier and the image has no nodata value.

use vigeo_core::ColorTable;

/// GDAL's `DEFAULT_COLOR_TABLE_MULTIPLIER_257`.
const DEFAULT_COLOR_TABLE_MULTIPLIER: u16 = 257;

/// Turns the three halves of a TIFF ColorMap tag into 8-bit colors, as GDAL
/// does.
///
/// TIFF color maps hold values from 0 to 65535. GDAL divides them by 257,
/// unless every value is a multiple of 256 (then by 256), or every value is
/// below 256 (then the map was written with 8-bit values, and they are kept).
pub(crate) fn color_table_from_color_map(red: &[u16], green: &[u16], blue: &[u16]) -> ColorTable {
    let mut found_non_zero_entry = false;
    let mut all_values_multiple_of_256 = true;
    let mut all_values_multiple_of_257 = true;
    let mut max_color = 0u16;
    for ((&r, &g), &b) in red.iter().zip(green).zip(blue) {
        if r > 0 || g > 0 || b > 0 {
            found_non_zero_entry = true;
        }
        if r % 256 != 0 || g % 256 != 0 || b % 256 != 0 {
            all_values_multiple_of_256 = false;
        }
        if r % 257 != 0 || g % 257 != 0 || b % 257 != 0 {
            all_values_multiple_of_257 = false;
        }
        max_color = max_color.max(r).max(g).max(b);
    }
    // GDAL only logs a debug message when the values are multiples of
    // neither. The choice below is the same either way.
    let _ = all_values_multiple_of_257;

    let multiplier = if max_color > 0 && max_color < 256 {
        1
    } else if found_non_zero_entry && all_values_multiple_of_256 {
        256
    } else {
        DEFAULT_COLOR_TABLE_MULTIPLIER
    };

    let entries = red
        .iter()
        .zip(green)
        .zip(blue)
        .map(|((&r, &g), &b)| {
            [
                (r / multiplier) as u8,
                (g / multiplier) as u8,
                (b / multiplier) as u8,
                255,
            ]
        })
        .collect();
    ColorTable { entries }
}

#[cfg(test)]
mod tests {
    use super::color_table_from_color_map;

    #[test]
    fn multiples_of_257_are_divided_by_257() {
        let t = color_table_from_color_map(&[0, 65535, 64764], &[257, 0, 55512], &[514, 0, 0]);
        assert_eq!(t.entries[0], [0, 1, 2, 255]);
        assert_eq!(t.entries[1], [255, 0, 0, 255]);
        assert_eq!(t.entries[2], [252, 216, 0, 255]);
    }

    #[test]
    fn multiples_of_256_are_divided_by_256() {
        let t = color_table_from_color_map(&[0, 65280], &[256, 0], &[512, 0]);
        assert_eq!(t.entries[0], [0, 1, 2, 255]);
        assert_eq!(t.entries[1], [255, 0, 0, 255]);
    }

    #[test]
    fn values_below_256_are_kept() {
        let t = color_table_from_color_map(&[0, 255], &[7, 0], &[200, 0]);
        assert_eq!(t.entries[0], [0, 7, 200, 255]);
        assert_eq!(t.entries[1], [255, 0, 0, 255]);
    }

    #[test]
    fn other_values_are_divided_by_257() {
        let t = color_table_from_color_map(&[1000], &[65535], &[300]);
        assert_eq!(t.entries[0], [3, 255, 1, 255]);
    }

    #[test]
    fn an_all_zero_map_stays_black() {
        let t = color_table_from_color_map(&[0, 0], &[0, 0], &[0, 0]);
        assert_eq!(t.entries, vec![[0, 0, 0, 255]; 2]);
    }
}
