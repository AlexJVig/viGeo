// Ported from GDAL 3.13.3, file frmts/gtiff/libgeotiff/geo_normalize.c.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  libgeotiff
//  * Purpose:  Code to normalize PCS and other composite codes in a GeoTIFF file.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 1999, Frank Warmerdam
//  * Copyright (c) 2018, Even Rouault <even.rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  *****************************************************************************/
//
// Ported from GDAL 3.13.3, file frmts/gtiff/gt_wkt_srs.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  GeoTIFF Driver
//  * Purpose:  Implements translation between GeoTIFF normalized projection
//  *           definitions and OpenGIS WKT SRS format.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 1999, Frank Warmerdam
//  * Copyright (c) 2008-2014, Even Rouault <even dot rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//
// Ported from GDAL 3.13.3, file ogr/ogrspatialreference.cpp.
// The original copyright and permission notice follows, as required.
// /******************************************************************************
//  *
//  * Project:  OpenGIS Simple Features Reference Implementation
//  * Purpose:  The OGRSpatialReference class.
//  * Author:   Frank Warmerdam, warmerdam@pobox.com
//  *
//  ******************************************************************************
//  * Copyright (c) 1999,  Les Technologies SoftMap Inc.
//  * Copyright (c) 2008-2018, Even Rouault <even.rouault at spatialys.com>
//  *
//  * SPDX-License-Identifier: MIT
//  ****************************************************************************/
//! The coordinate reference system of a GeoTIFF, from its keys.
//!
//! Three pieces are ported. The way the Lambert parameters are fetched from
//! the keys, with their fall-backs, and the way the ellipsoid's axes are
//! taken from the keys, come from `GTIFFetchProjParms` and `GTIFGetDefn` in
//! libgeotiff's `geo_normalize.c`, as bundled with GDAL. The way they are
//! handed on as a Lambert Conformal Conic system on an ellipsoid comes from
//! `GTIFGetOGISDefnAsOSR` in GDAL's `gt_wkt_srs.cpp`. The inverse flattening
//! comes from `OSRCalcInvFlattening` in GDAL's `ogrspatialreference.cpp`.
//!
//! Only what has been needed so far is handled: a user-defined projected
//! system, Lambert Conformal Conic with two standard parallels, or a
//! geographic system with no projection; degrees and metres; a geographic
//! system named by code; and an ellipsoid given by its own keys. GDAL looks
//! everything else up in the EPSG database, which this reader does not have.
//! Those cases are refused with a clear message instead of being guessed.

use vigeo_core::{Crs, Ellipsoid, GeographicCrs, ProjectionParameters};

use crate::Error;
use crate::geokeys::{self as key, GeoKeys};

// Values from libgeotiff's geovalues.h and its code lists.
const MODEL_TYPE_PROJECTED: u16 = 1;
const MODEL_TYPE_GEOGRAPHIC: u16 = 2;
const KV_USER_DEFINED: u16 = 32767;
const CT_LAMBERT_CONF_CONIC_2SP: u16 = 8;
const LINEAR_METER: u16 = 9001;
const ANGULAR_DEGREE: u16 = 9102;

// GDAL's SRS_WGS84_SEMIMAJOR and SRS_WGS84_INVFLATTENING.
const SRS_WGS84_SEMIMAJOR: f64 = 6378137.0;
const SRS_WGS84_INVFLATTENING: f64 = 298.257223563;

pub(crate) fn crs_from_geokeys(keys: &GeoKeys) -> Result<Crs, Error> {
    let model = keys.short(key::GT_MODEL_TYPE);
    if model == Some(MODEL_TYPE_GEOGRAPHIC) {
        return geographic_system(keys);
    }
    if model != Some(MODEL_TYPE_PROJECTED) {
        return Err(unsupported(format!(
            "only projected and geographic rasters are read, and GTModelTypeGeoKey is {}",
            show(model)
        )));
    }
    let pcs = keys.short(key::PROJECTED_CS_TYPE);
    if pcs.is_some_and(|code| code != KV_USER_DEFINED) {
        return Err(unsupported(format!(
            "the file names its projected system by code {}, and looking codes up is not implemented",
            show(pcs)
        )));
    }
    let method = keys.short(key::PROJ_COORD_TRANS);
    if method != Some(CT_LAMBERT_CONF_CONIC_2SP) {
        return Err(unsupported(format!(
            "only Lambert Conformal Conic with two standard parallels is read, and ProjCoordTransGeoKey is {}",
            show(method)
        )));
    }
    let linear = keys.short(key::PROJ_LINEAR_UNITS);
    if linear.is_some_and(|unit| unit != LINEAR_METER) {
        return Err(unsupported(format!(
            "only metres are read, and ProjLinearUnitsGeoKey is {}",
            show(linear)
        )));
    }
    degrees_only(keys)?;

    // GTIFFetchProjParms: the false easting and northing, if available.
    let false_easting = keys
        .double(key::PROJ_FALSE_EASTING)
        .or_else(|| keys.double(key::PROJ_CENTER_EASTING))
        .or_else(|| keys.double(key::PROJ_FALSE_ORIGIN_EASTING))
        .unwrap_or(0.0);
    let false_northing = keys
        .double(key::PROJ_FALSE_NORTHING)
        .or_else(|| keys.double(key::PROJ_CENTER_NORTHING))
        .or_else(|| keys.double(key::PROJ_FALSE_ORIGIN_NORTHING))
        .unwrap_or(0.0);

    // GTIFFetchProjParms, case CT_LambertConfConic_2SP. The original counts
    // a missing first parallel as zero. For a missing second parallel it
    // zeroes the first one, where the neighboring cases zero the second: a
    // slip that has been in libgeotiff since 1999, and that leaves both at
    // zero. Neither result is a projection the file's author meant, so a
    // file without both parallels is refused here instead.
    let (Some(std_parallel_1), Some(std_parallel_2)) = (
        keys.double(key::PROJ_STD_PARALLEL_1),
        keys.double(key::PROJ_STD_PARALLEL_2),
    ) else {
        return Err(Error::Malformed(
            "the file says Lambert Conformal Conic with two standard parallels, but does not give both"
                .to_string(),
        ));
    };
    let nat_origin_long = keys
        .double(key::PROJ_NAT_ORIGIN_LONG)
        .or_else(|| keys.double(key::PROJ_FALSE_ORIGIN_LONG))
        .or_else(|| keys.double(key::PROJ_CENTER_LONG))
        .unwrap_or(0.0);
    let nat_origin_lat = keys
        .double(key::PROJ_NAT_ORIGIN_LAT)
        .or_else(|| keys.double(key::PROJ_FALSE_ORIGIN_LAT))
        .or_else(|| keys.double(key::PROJ_CENTER_LAT))
        .unwrap_or(0.0);

    // GTIFGetOGISDefnAsOSR: SetLCC(std parallel 1, std parallel 2, center
    // latitude, center longitude, false easting, false northing).
    let projection = ProjectionParameters::LambertConformalConic2SP {
        standard_parallel_1: std_parallel_1,
        standard_parallel_2: std_parallel_2,
        latitude_of_origin: nat_origin_lat,
        central_meridian: nat_origin_long,
        false_easting,
        false_northing,
    };

    Ok(Crs {
        name: keys.ascii(key::GT_CITATION),
        geographic: geographic_crs(keys)?,
        projection: Some(projection),
    })
}

/// A system of longitude and latitude, with no projection.
fn geographic_system(keys: &GeoKeys) -> Result<Crs, Error> {
    // A file that says this and describes a projection as well contradicts
    // itself, and neither reading of it is guessed at.
    if keys.short(key::PROJECTED_CS_TYPE).is_some() || keys.short(key::PROJ_COORD_TRANS).is_some() {
        return Err(unsupported(
            "GTModelTypeGeoKey says the raster is not projected, \
             but the file has keys of a projected system"
                .to_string(),
        ));
    }
    degrees_only(keys)?;
    Ok(Crs {
        name: keys.ascii(key::GT_CITATION),
        geographic: geographic_crs(keys)?,
        projection: None,
    })
}

/// Refuses every angular unit but degrees. Without the key the unit is
/// degrees.
fn degrees_only(keys: &GeoKeys) -> Result<(), Error> {
    let angular = keys.short(key::GEOG_ANGULAR_UNITS);
    if angular.is_some_and(|unit| unit != ANGULAR_DEGREE) {
        return Err(unsupported(format!(
            "only degrees are read, and GeogAngularUnitsGeoKey is {}",
            show(angular)
        )));
    }
    Ok(())
}

/// The geographic system, named by code, with the ellipsoid from its own
/// keys. A projected system and a geographic one take it the same way.
fn geographic_crs(keys: &GeoKeys) -> Result<GeographicCrs, Error> {
    // GTIFGetOGISDefnAsOSR takes this path when the geographic system is
    // named by code and has no ellipsoid name of its own in the keys.
    let Some(geographic_code) = keys
        .short(key::GEOGRAPHIC_TYPE)
        .filter(|code| *code != KV_USER_DEFINED)
    else {
        return Err(unsupported(
            "the file does not name its geographic system by code, and that case is not read"
                .to_string(),
        ));
    };

    // GTIFGetDefn: the semi-major axis and inverse flattening keys override
    // the ellipsoid that the code stands for, and the semi-minor axis is
    // worked out from them. Without the keys GDAL asks the EPSG database.
    let (Some(semi_major), Some(inv_flattening_key)) = (
        keys.double(key::GEOG_SEMI_MAJOR_AXIS),
        keys.double(key::GEOG_INV_FLATTENING),
    ) else {
        return Err(unsupported(
            "the file does not give its ellipsoid's size and flattening, and looking an ellipsoid up by code is not implemented"
                .to_string(),
        ));
    };
    let semi_minor = if inv_flattening_key != 0.0 {
        semi_major * (1.0 - 1.0 / inv_flattening_key)
    } else {
        semi_major
    };

    // GTIFGetOGISDefnAsOSR: the inverse flattening is then computed back
    // from the two axes. It can differ from the key's value in the last
    // digits, and this is the value GDAL reports and uses.
    let mut inv_flattening = 0.0;
    if semi_minor / semi_major != 1.0 {
        inv_flattening = osr_calc_inv_flattening(semi_major, semi_minor)?;
        // Take the official inverse flattening definition in the WGS84 case.
        if (semi_major - SRS_WGS84_SEMIMAJOR).abs() < 1e-10
            && (inv_flattening - SRS_WGS84_INVFLATTENING).abs() < 1e-10
        {
            inv_flattening = SRS_WGS84_INVFLATTENING;
        }
    }

    Ok(GeographicCrs {
        name: keys.ascii(key::GEOG_CITATION),
        epsg: Some(u32::from(geographic_code)),
        ellipsoid: Ellipsoid {
            semi_major,
            inv_flattening,
        },
    })
}

/// GDAL's `OSRCalcInvFlattening`. Where GDAL reports wrong input values and
/// carries on with zero, this returns an error.
fn osr_calc_inv_flattening(semi_major: f64, semi_minor: f64) -> Result<f64, Error> {
    if (semi_major - semi_minor).abs() < 1e-1 {
        return Ok(0.0);
    }
    if semi_major <= 0.0 || semi_minor <= 0.0 || semi_minor > semi_major {
        return Err(Error::Malformed(format!(
            "the ellipsoid's axes, {semi_major} and {semi_minor}, are not possible"
        )));
    }
    Ok(semi_major / (semi_major - semi_minor))
}

fn unsupported(what: String) -> Error {
    Error::Unsupported(what)
}

fn show(value: Option<u16>) -> String {
    match value {
        Some(v) => v.to_string(),
        None => "missing".to_string(),
    }
}
