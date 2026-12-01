// Ported from GDAL 3.13.3, file frmts/gtiff/gtiffdataset_read.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GeoTIFF Driver
//  * Purpose:  Read/get operations on GTiffDataset
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 1998, 2002, Frank Warmerdam <warmerdam@pobox.com>
//  * Copyright (c) 2007-2015, Even Rouault <even dot rouault at spatialys dot com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! The geotransform of a GeoTIFF, from its pixel scale and tiepoint tags, or
//! from its transformation matrix.
//!
//! Ported from the part of `GTiffDataset::LoadGeoreferencingAndPamIfNeeded` that fills
//! the dataset's geotransform. The pixel scale with one tiepoint is handled,
//! and the transformation matrix, which is how a raster that lies turned
//! says where it is. GDAL's configuration options are not carried over: this
//! follows what GDAL does when none of them is set.

use vigeo_core::GeoTransform;

/// Builds the geotransform as GDAL does.
///
/// `pixel_scale` is the ModelPixelScale tag, `tiepoints` is the ModelTiepoint
/// tag, and `pixel_is_point` says whether GTRasterTypeGeoKey is
/// RasterPixelIsPoint.
pub(crate) fn geo_transform(
    pixel_scale: Option<&[f64]>,
    tiepoints: Option<&[f64]>,
    pixel_is_point: bool,
) -> Option<GeoTransform> {
    let scale = pixel_scale?;
    if scale.len() < 2 || scale[0] == 0.0 || scale[1] == 0.0 {
        return None;
    }
    let xscale = scale[0];
    // A negative ScaleY is unusual. GDAL warns and treats the file as
    // north-up, which means it keeps the negative value as the y scale.
    let yscale = if scale[1] < 0.0 { scale[1] } else { -scale[1] };
    let (xrot, yrot) = (0.0, 0.0);

    let tiepoints = tiepoints?;
    if tiepoints.len() < 6 {
        return None;
    }
    let mut xorig = tiepoints[3] - tiepoints[0] * xscale;
    let mut yorig = tiepoints[4] - tiepoints[1] * yscale;

    if pixel_is_point {
        xorig -= xscale * 0.5 + xrot * 0.5;
        yorig -= yrot * 0.5 + yscale * 0.5;
    }

    Some(GeoTransform {
        xorig,
        xscale,
        xrot,
        yorig,
        yrot,
        yscale,
    })
}

/// Builds the geotransform from the ModelTransformation tag, as GDAL does
/// when the file has no pixel scale.
///
/// `matrix` is the tag's sixteen values, a four by four matrix row by row.
/// Its first two rows take a pixel and a line to x and y.
pub(crate) fn geo_transform_from_matrix(
    matrix: Option<&[f64]>,
    pixel_is_point: bool,
) -> Option<GeoTransform> {
    let matrix = matrix?;
    if matrix.len() != 16 {
        return None;
    }
    let (xscale, xrot, mut xorig) = (matrix[0], matrix[1], matrix[3]);
    let (yrot, yscale, mut yorig) = (matrix[4], matrix[5], matrix[7]);
    if pixel_is_point {
        xorig -= xscale * 0.5 + xrot * 0.5;
        yorig -= yrot * 0.5 + yscale * 0.5;
    }
    Some(GeoTransform {
        xorig,
        xscale,
        xrot,
        yorig,
        yrot,
        yscale,
    })
}

#[cfg(test)]
mod tests {
    use super::geo_transform;

    #[test]
    fn scale_and_tiepoint_pixel_is_area() {
        let gt = geo_transform(
            Some(&[10.0, 20.0, 0.0]),
            Some(&[0.0, 0.0, 0.0, 1000.0, 5000.0, 0.0]),
            false,
        )
        .unwrap();
        assert_eq!((gt.xorig, gt.xscale, gt.xrot), (1000.0, 10.0, 0.0));
        assert_eq!((gt.yorig, gt.yrot, gt.yscale), (5000.0, 0.0, -20.0));
    }

    #[test]
    fn tiepoint_away_from_the_corner() {
        // The tiepoint ties pixel (2, 3) to (1000, 5000).
        let gt = geo_transform(
            Some(&[10.0, 20.0, 0.0]),
            Some(&[2.0, 3.0, 0.0, 1000.0, 5000.0, 0.0]),
            false,
        )
        .unwrap();
        assert_eq!((gt.xorig, gt.yorig), (980.0, 5060.0));
        assert_eq!(gt.apply(2.0, 3.0), (1000.0, 5000.0));
    }

    #[test]
    fn pixel_is_point_shifts_by_half_a_pixel() {
        let gt = geo_transform(
            Some(&[10.0, 20.0, 0.0]),
            Some(&[0.0, 0.0, 0.0, 1000.0, 5000.0, 0.0]),
            true,
        )
        .unwrap();
        assert_eq!((gt.xorig, gt.yorig), (995.0, 5010.0));
    }

    #[test]
    fn missing_or_zero_values_give_no_transform() {
        let tie = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0];
        assert!(geo_transform(None, Some(&tie), false).is_none());
        assert!(geo_transform(Some(&[10.0, 0.0, 0.0]), Some(&tie), false).is_none());
        assert!(geo_transform(Some(&[10.0, 20.0, 0.0]), None, false).is_none());
        assert!(geo_transform(Some(&[10.0, 20.0, 0.0]), Some(&tie[..3]), false).is_none());
    }

    #[test]
    fn a_matrix_gives_a_turned_geotransform() {
        // The first two rows of the IFR enroute chart L-34's matrix.
        let mut matrix = [0.0; 16];
        matrix[..4].copy_from_slice(&[15.1604821, 28.6478785, 0.0, 1392651.9]);
        matrix[4..8].copy_from_slice(&[28.6466823, -15.1541038, 0.0, 55682.6882]);
        matrix[10] = 1.0;
        matrix[15] = 1.0;
        let gt = super::geo_transform_from_matrix(Some(&matrix), false).unwrap();
        assert_eq!(
            (gt.xorig, gt.xscale, gt.xrot),
            (1392651.9, 15.1604821, 28.6478785)
        );
        assert_eq!(
            (gt.yorig, gt.yrot, gt.yscale),
            (55682.6882, 28.6466823, -15.1541038)
        );
        // A pixel that is a point is moved by half a pixel, as with a
        // tiepoint.
        let point = super::geo_transform_from_matrix(Some(&matrix), true).unwrap();
        assert_eq!(point.xorig, 1392651.9 - (15.1604821 + 28.6478785) / 2.0);
        assert_eq!(point.yorig, 55682.6882 - (28.6466823 - 15.1541038) / 2.0);
        // Anything but sixteen values is no matrix.
        assert!(super::geo_transform_from_matrix(Some(&matrix[..12]), false).is_none());
        assert!(super::geo_transform_from_matrix(None, false).is_none());
    }
}
