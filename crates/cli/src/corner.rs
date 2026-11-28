// Ported from GDAL 3.13.3, file apps/gdalinfo_lib.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GDAL Utilities
//  * Purpose:  Command line application to list info about a file.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  * ****************************************************************************
//  * Copyright (c) 1998, Frank Warmerdam
//  * Copyright (c) 2007-2015, Even Rouault <even.rouault at spatialys.com>
//  * Copyright (c) 2015, Faza Mahamood
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//
// Ported from GDAL 3.13.3, file port/cpl_conv.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  CPL - Common Portability Library
//  * Purpose:  Convenience functions.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 1998, Frank Warmerdam
//  * Copyright (c) 2007-2014, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! One line of the "Corner Coordinates" list, laid out as `gdalinfo` does.
//!
//! `corner_line` is ported from the text output of `GDALInfoReportCorner`
//! in GDAL's `gdalinfo_lib.cpp`. `dec_to_dms` is ported from `CPLDecToDMS` in
//! GDAL's `cpl_conv.cpp`.

/// Which way an angle runs, for its hemisphere letter.
#[derive(Clone, Copy)]
enum Axis {
    Long,
    Lat,
}

/// The line for one corner: its name, its georeferenced position, and its
/// longitude and latitude when they are known.
pub fn corner_line(name: &str, geo_x: f64, geo_y: f64, long_lat: Option<[f64; 2]>) -> String {
    let mut line = format!("{name:<11} ");

    // Report the georeferenced coordinates.
    if geo_x.abs() < 181.0 && geo_y.abs() < 91.0 {
        line.push_str(&format!("({geo_x:12.7},{geo_y:12.7}) "));
    } else {
        line.push_str(&format!("({geo_x:12.3},{geo_y:12.3}) "));
    }

    // Transform to latlong and report.
    if let Some([longitude, latitude]) = long_lat {
        line.push_str(&format!(
            "({},{})",
            dec_to_dms(longitude, Axis::Long, 2),
            dec_to_dms(latitude, Axis::Lat, 2)
        ));
    }
    line
}

/// An angle in degrees as degrees, minutes and seconds with a hemisphere
/// letter, the way GDAL writes it.
fn dec_to_dms(angle: f64, axis: Axis, precision: usize) -> String {
    if angle.is_nan() {
        return "Invalid angle".to_string();
    }

    let epsilon = (0.5 / 3600.0) * 0.1f64.powi(precision as i32);
    let abs_angle = angle.abs() + epsilon;
    if abs_angle > 361.0 {
        return "Invalid angle".to_string();
    }

    let degrees = abs_angle as i32;
    let minutes = ((abs_angle - f64::from(degrees)) * 60.0) as i32;
    let mut seconds = abs_angle * 3600.0 - f64::from(degrees * 3600) - f64::from(minutes * 60);

    if seconds > epsilon * 3600.0 {
        seconds -= epsilon * 3600.0;
    }

    let hemisphere = match (axis, angle < 0.0) {
        (Axis::Long, true) => "W",
        (Axis::Long, false) => "E",
        (Axis::Lat, true) => "S",
        (Axis::Lat, false) => "N",
    };

    let width = precision + 3;
    format!("{degrees:3}d{minutes:2}'{seconds:width$.precision$}\"{hemisphere}")
}

#[cfg(test)]
mod tests {
    use super::{Axis, corner_line, dec_to_dms};

    #[test]
    fn dms_is_written_as_gdal_writes_it() {
        assert_eq!(dec_to_dms(-79.948223407, Axis::Long, 2), " 79d56'53.60\"W");
        assert_eq!(dec_to_dms(40.201384183, Axis::Lat, 2), " 40d12' 4.98\"N");
        assert_eq!(dec_to_dms(151.5, Axis::Long, 2), "151d30' 0.00\"E");
        assert_eq!(dec_to_dms(-0.25, Axis::Lat, 2), "  0d15' 0.00\"S");
        // Seconds that would round up to 60 carry into the minutes.
        assert_eq!(dec_to_dms(10.999999999, Axis::Lat, 2), " 11d 0' 0.00\"N");
        assert_eq!(dec_to_dms(f64::NAN, Axis::Lat, 2), "Invalid angle");
        assert_eq!(dec_to_dms(400.0, Axis::Long, 2), "Invalid angle");
    }

    #[test]
    fn corner_lines_follow_gdalinfo() {
        assert_eq!(
            corner_line(
                "Upper Left",
                -379219.09883205785,
                234667.26204626347,
                Some([-79.948223407, 40.201384183])
            ),
            "Upper Left  ( -379219.099,  234667.262) ( 79d56'53.60\"W, 40d12' 4.98\"N)"
        );
        // Small values are taken for degrees and get seven decimals.
        assert_eq!(
            corner_line("Center", -75.5, 38.25, None),
            "Center      ( -75.5000000,  38.2500000) "
        );
    }
}
