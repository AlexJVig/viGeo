//! The affine transform between pixel positions and georeferenced positions.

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
}
