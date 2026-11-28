// Ported from GDAL 3.13.3, file alg/gdaltransformer.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  Mapinfo Image Warper
//  * Purpose:  Implementation of one or more GDALTrasformerFunc types, including
//  *           the GenImgProj (general image reprojector) transformer.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 2002, i3 - information integration and imaging
//  *                          Fort Collin, CO
//  * Copyright (c) 2008-2013, Even Rouault <even dot rouault at spatialys.com>
//  * Copyright (c) 2021, CLS
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! The affine transform between pixel positions and georeferenced positions.
//!
//! `invert` is ported from GDAL's `GDALInvGeoTransform`.

/// An affine geotransform, with GDAL's coefficients and GDAL's names.
///
/// In GDAL's six-number array the order is `xorig`, `xscale`, `xrot`,
/// `yorig`, `yrot`, `yscale`. Position (0, 0) is the outer corner of the
/// top-left pixel, and (0.5, 0.5) is that pixel's center.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoTransform {
    pub xorig: f64,
    pub xscale: f64,
    pub xrot: f64,
    pub yorig: f64,
    pub yrot: f64,
    pub yscale: f64,
}

impl GeoTransform {
    /// The georeferenced position of a pixel and line position.
    pub fn apply(&self, pixel: f64, line: f64) -> (f64, f64) {
        (
            self.xorig + pixel * self.xscale + line * self.xrot,
            self.yorig + pixel * self.yrot + line * self.yscale,
        )
    }

    /// The transform the other way, from georeferenced positions to pixel
    /// and line positions. `None` when the transform cannot be inverted.
    pub fn invert(&self) -> Option<GeoTransform> {
        // Special case - no rotation - to avoid computing the determinant
        // and potential precision issues.
        if self.xrot == 0.0 && self.yrot == 0.0 && self.xscale != 0.0 && self.yscale != 0.0 {
            return Some(GeoTransform {
                xorig: -self.xorig / self.xscale,
                xscale: 1.0 / self.xscale,
                xrot: 0.0,
                yorig: -self.yorig / self.yscale,
                yrot: 0.0,
                yscale: 1.0 / self.yscale,
            });
        }

        // Assume a third row that is [1 0 0], and compute the determinant.
        let det = self.xscale * self.yscale - self.xrot * self.yrot;
        let magnitude = self
            .xscale
            .abs()
            .max(self.xrot.abs())
            .max(self.yrot.abs().max(self.yscale.abs()));
        // Written so that a determinant that is not a number also fails.
        if det.abs().partial_cmp(&(1e-10 * magnitude * magnitude))
            != Some(std::cmp::Ordering::Greater)
        {
            return None;
        }
        let inv_det = 1.0 / det;

        // Compute the adjoint, and divide by the determinant.
        Some(GeoTransform {
            xscale: self.yscale * inv_det,
            yrot: -self.yrot * inv_det,
            xrot: -self.xrot * inv_det,
            yscale: self.xscale * inv_det,
            xorig: (self.xrot * self.yorig - self.xorig * self.yscale) * inv_det,
            yorig: (-self.xscale * self.yorig + self.xorig * self.yrot) * inv_det,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::GeoTransform;

    #[test]
    fn apply_follows_gdal_order() {
        let gt = GeoTransform {
            xorig: 100.0,
            xscale: 2.0,
            xrot: 0.5,
            yorig: 500.0,
            yrot: 0.25,
            yscale: -3.0,
        };
        assert_eq!(gt.apply(0.0, 0.0), (100.0, 500.0));
        assert_eq!(gt.apply(10.0, 0.0), (120.0, 502.5));
        assert_eq!(gt.apply(0.0, 10.0), (105.0, 470.0));
        assert_eq!(gt.apply(10.0, 10.0), (125.0, 472.5));
    }

    #[test]
    fn invert_undoes_apply() {
        let north_up = GeoTransform {
            xorig: -379219.0,
            xscale: 42.5,
            xrot: 0.0,
            yorig: 234667.0,
            yrot: 0.0,
            yscale: -42.25,
        };
        let back = north_up.invert().unwrap();
        assert_eq!((back.xrot, back.yrot), (0.0, 0.0));
        let (x, y) = north_up.apply(8000.0, 6000.0);
        let (pixel, line) = back.apply(x, y);
        assert!((pixel - 8000.0).abs() < 1e-9 && (line - 6000.0).abs() < 1e-9);

        let rotated = GeoTransform {
            xorig: 100.0,
            xscale: 2.0,
            xrot: 0.5,
            yorig: 500.0,
            yrot: 0.25,
            yscale: -3.0,
        };
        let back = rotated.invert().unwrap();
        let (x, y) = rotated.apply(17.0, 29.0);
        let (pixel, line) = back.apply(x, y);
        assert!((pixel - 17.0).abs() < 1e-12 && (line - 29.0).abs() < 1e-12);
    }

    #[test]
    fn a_flat_transform_has_no_inverse() {
        let flat = GeoTransform {
            xorig: 0.0,
            xscale: 2.0,
            xrot: 4.0,
            yorig: 0.0,
            yrot: 1.0,
            yscale: 2.0,
        };
        assert!(flat.invert().is_none());
        let zero = GeoTransform {
            xscale: 0.0,
            xrot: 0.0,
            yrot: 0.0,
            yscale: 0.0,
            ..flat
        };
        assert!(zero.invert().is_none());
    }
}
