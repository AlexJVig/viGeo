//! The `info` command: a chart's size, georeferencing and color table.
//!
//! The lines that `gdalinfo` also prints (size, origin, pixel size, corner
//! coordinates, band, "no data" value and color table) use `gdalinfo`'s
//! exact layout, so the two reports can be compared line by line. The
//! coordinate system is listed as plain parameters with GDAL's names, not as
//! WKT.
//!
//! Each corner is given in the chart's projected coordinates and, through
//! the inverse projection, as longitude and latitude on the chart's own
//! geographic system. In a file with a geographic system, such as an
//! elevation file, the two are the same numbers.
//!
//! For a chart that `vigeo-faa-charts` knows by its file's name, the report
//! ends with the chart's crop boundary: its limits and cut-outs as they are
//! listed, and the whole boundary as polygons on the web map, which is what
//! `vigeo tile` crops to. For a chart that crosses the 180 degree meridian
//! the polygons run past the web map's east edge, as they do for `vigeo
//! tile`.

use std::error::Error;
use std::io::{self, BufWriter, Read, Seek, Write};
use std::path::Path;

use vigeo_core::RasterSource;
use vigeo_faa_charts::Chart;
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_proj::projection_for;
use vigeo_tiles::TileGrid;

use crate::corner::corner_line;
use crate::crop::{region_on_the_web_map, well_known_texts};
use crate::tile::{name_of, outline_on_the_web_map};

pub fn run(path: &Path) -> Result<(), Box<dyn Error>> {
    let reader = GeoTiffReader::open(path)?;
    let chart = match vigeo_faa_charts::chart_named(&name_of(path)) {
        Some(chart) => {
            let grid = TileGrid::default();
            // The boundary is placed as `vigeo tile` places it. For a raster
            // that crosses the 180 degree meridian that depends on where the
            // raster lies.
            let projection = reader.crs().and_then(|crs| projection_for(crs).ok());
            let around = match (reader.geo_transform(), projection) {
                (Some(geo_transform), Some(projection)) => outline_on_the_web_map(
                    reader.size(),
                    &geo_transform,
                    projection.as_ref(),
                    &grid,
                )
                .and_then(|(_, around)| around),
                _ => None,
            };
            let region = region_on_the_web_map(&chart.boundary, &grid, around)?;
            Some((chart, well_known_texts(&region, &grid)?))
        }
        None => None,
    };
    let mut out = BufWriter::new(io::stdout().lock());
    write_info(&mut out, &reader)?;
    if let Some((chart, polygons)) = &chart {
        write_boundary(&mut out, chart, polygons)?;
    }
    out.flush()?;
    Ok(())
}

/// The chart's crop boundary: as it is listed, in degrees, and as the
/// polygons on the web map that `vigeo tile` crops to.
fn write_boundary<W: Write>(out: &mut W, chart: &Chart, polygons: &[String]) -> io::Result<()> {
    let boundary = &chart.boundary;
    writeln!(out, "Crop boundary of the chart {}:", chart.name)?;
    let limits = [
        ("West", boundary.west),
        ("South", boundary.south),
        ("East", boundary.east),
        ("North", boundary.north),
    ];
    for (side, limit) in limits {
        if let Some(limit) = limit {
            writeln!(out, "  {side} limit: {limit}")?;
        }
    }
    let listed = |corners: &Vec<[f64; 2]>| {
        let corners: Vec<String> = corners
            .iter()
            .map(|[longitude, latitude]| format!("{longitude} {latitude}"))
            .collect();
        corners.join(", ")
    };
    if let Some(body) = &boundary.body {
        writeln!(out, "  Body: {}", listed(body))?;
    }
    for cutout in &boundary.cutouts {
        writeln!(out, "  Cut-out: {}", listed(cutout))?;
    }
    writeln!(
        out,
        "  On the web map, a pixel is kept when its center is inside every one of:"
    )?;
    for polygon in polygons {
        writeln!(out, "    {polygon}")?;
    }
    Ok(())
}

fn write_info<W: Write, R: Read + Seek>(out: &mut W, reader: &GeoTiffReader<R>) -> io::Result<()> {
    let (width, height) = reader.size();
    writeln!(out, "Size is {width}, {height}")?;

    if let Some(crs) = reader.crs() {
        writeln!(out, "Coordinate System is:")?;
        if let Some(name) = &crs.name {
            writeln!(out, "  Name: {name}")?;
        }
        if let Some(projection) = &crs.projection {
            writeln!(out, "  Projection: {}", projection.gdal_name())?;
            for (name, value) in projection.parameters() {
                writeln!(out, "    {name} = {}", g15(value))?;
            }
        }
        let geographic = &crs.geographic;
        match (&geographic.name, geographic.epsg) {
            (Some(name), Some(code)) => writeln!(out, "  Geographic system: {name} (EPSG:{code})")?,
            (Some(name), None) => writeln!(out, "  Geographic system: {name}")?,
            (None, Some(code)) => writeln!(out, "  Geographic system: EPSG:{code}")?,
            (None, None) => {}
        }
        writeln!(
            out,
            "  Ellipsoid: semi-major axis {}, inverse flattening {}",
            g15(geographic.ellipsoid.semi_major),
            g15(geographic.ellipsoid.inv_flattening)
        )?;
    }

    if let Some(gt) = reader.geo_transform() {
        if gt.xrot == 0.0 && gt.yrot == 0.0 {
            writeln!(out, "Origin = ({:.15},{:.15})", gt.xorig, gt.yorig)?;
            writeln!(out, "Pixel Size = ({:.15},{:.15})", gt.xscale, gt.yscale)?;
        } else {
            // A raster that lies turned has no pixel size along the axes,
            // and gdalinfo prints its six numbers as they are.
            writeln!(out, "GeoTransform =")?;
            let [x, y] = [
                [gt.xorig, gt.xscale, gt.xrot],
                [gt.yorig, gt.yrot, gt.yscale],
            ]
            .map(|row| row.map(|value| significant(value, 16)).join(", "));
            writeln!(out, "  {x}")?;
            writeln!(out, "  {y}")?;
        }
        writeln!(out, "Corner Coordinates:")?;
        let (w, h) = (f64::from(width), f64::from(height));
        let corners = [
            ("Upper Left", 0.0, 0.0),
            ("Lower Left", 0.0, h),
            ("Upper Right", w, 0.0),
            ("Lower Right", w, h),
            ("Center", w / 2.0, h / 2.0),
        ];
        // Without math for the chart's projection, the corners are listed
        // without longitude and latitude, as gdalinfo does in that case.
        let projection = reader.crs().and_then(|crs| projection_for(crs).ok());
        // In a geographic system a position is a longitude and latitude as
        // it is.
        let geographic = reader.crs().is_some_and(|crs| crs.projection.is_none());
        for (name, pixel, line) in corners {
            let (x, y) = gt.apply(pixel, line);
            let long_lat = if geographic {
                Some([x, y])
            } else {
                projection.as_ref().map(|projection| {
                    let mut point = [[x, y]];
                    projection.inverse(&mut point);
                    point[0]
                })
            };
            writeln!(out, "{}", corner_line(name, x, y, long_lat))?;
        }
    }

    let (block_x, block_y) = reader.block_size();
    // One band of palette indexes, or red, green and blue in that order.
    let bands: &[&str] = if reader.band_count() == 1 {
        &[reader.color_interp().gdal_name()]
    } else {
        &["Red", "Green", "Blue", "Alpha"]
    };
    for (band, name) in (1..=reader.band_count()).zip(bands) {
        writeln!(
            out,
            "Band {band} Block={block_x}x{block_y} Type={}, ColorInterp={name}",
            reader.data_type().gdal_name()
        )?;
        if let Some(value) = reader.no_data_value() {
            writeln!(out, "  NoData Value={}", no_data_text(value))?;
        }
    }
    if let Some(table) = reader.color_table() {
        writeln!(
            out,
            "  Color Table (RGB with {} entries)",
            table.entries.len()
        )?;
        for (index, [red, green, blue, alpha]) in table.entries.iter().enumerate() {
            writeln!(out, "  {index:3}: {red},{green},{blue},{alpha}")?;
        }
    }
    Ok(())
}

/// A "no data" value as `gdalinfo` writes it for a Float32 band: the value
/// as a float holds it, written as C's `%.8g` writes it.
fn no_data_text(value: f64) -> String {
    let value = f64::from(value as f32);
    if value.is_nan() {
        return "nan".to_string();
    }
    let text = significant(value, 8);
    // With an exponent, C drops the trailing zeros, and writes the exponent
    // with a sign and at least two digits.
    let Some((digits, exponent)) = text.split_once('e') else {
        return text;
    };
    let digits = digits.trim_end_matches('0').trim_end_matches('.');
    let (sign, exponent) = match exponent.strip_prefix('-') {
        Some(exponent) => ('-', exponent),
        None => ('+', exponent),
    };
    format!("{digits}e{sign}{exponent:0>2}")
}

/// Formats a number with 15 significant digits and no trailing zeros, like
/// C's `%.15g`. That is how GDAL writes projection parameters.
fn g15(value: f64) -> String {
    significant(value, 15)
}

/// Formats a number with so many significant digits and no trailing zeros,
/// like C's `%.15g` or `%.16g`.
fn significant(value: f64, digits: i32) -> String {
    if value == 0.0 || !value.is_finite() {
        return format!("{value}");
    }
    let exponent = value.abs().log10().floor() as i32;
    if !(-5..digits).contains(&exponent) {
        return format!("{value:.*e}", (digits - 1) as usize);
    }
    let decimals = (digits - 1 - exponent).max(0) as usize;
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use vigeo_faa_charts::{Boundary, Chart};

    use super::{g15, no_data_text, write_boundary};

    #[test]
    fn the_boundary_is_listed_and_then_given_as_a_polygon() {
        let chart = Chart {
            name: "Somewhere SEC".to_string(),
            served: None,
            sheet: None,
            boundary: Boundary {
                west: Some(-79.0),
                north: Some(40.5),
                cutouts: vec![vec![[-73.5, 37.0], [-72.0, 37.25], [-72.0, 36.0]]],
                ..Boundary::default()
            },
        };
        // The polygons are printed as they are given.
        let polygons = [
            "POLYGON ((1 2, 3 2, 3 4, 1 2))",
            "POLYGON ((5 6, 7 6, 7 8, 5 6))",
        ]
        .map(String::from);
        let mut out = Vec::new();
        write_boundary(&mut out, &chart, &polygons).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "Crop boundary of the chart Somewhere SEC:\n  \
             West limit: -79\n  \
             North limit: 40.5\n  \
             Cut-out: -73.5 37, -72 37.25, -72 36\n  \
             On the web map, a pixel is kept when its center is inside every one of:\n    \
             POLYGON ((1 2, 3 2, 3 4, 1 2))\n    \
             POLYGON ((5 6, 7 6, 7 8, 5 6))\n"
        );
    }

    #[test]
    fn a_no_data_value_is_written_as_gdalinfo_writes_it() {
        // What GDAL 3.13.3 prints for a Float32 band with each value.
        for (value, written) in [
            (-999999.0, "-999999"),
            (-9999.5, "-9999.5"),
            (0.0, "0"),
            (-0.0, "-0"),
            (0.1, "0.1"),
            (1.0 / 3.0, "0.33333334"),
            (16777217.0, "16777216"),
            (123456789.0, "1.2345679e+08"),
            (1e20, "1e+20"),
            (1e-7, "1e-07"),
            (-3.4028234663852886e38, "-3.4028235e+38"),
            (1e39, "inf"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
            (f64::NAN, "nan"),
        ] {
            assert_eq!(no_data_text(value), written, "{value}");
        }
    }

    #[test]
    fn g15_matches_c_formatting() {
        assert_eq!(g15(38.66666666666666), "38.6666666666667");
        assert_eq!(g15(33.33333333333334), "33.3333333333333");
        assert_eq!(g15(-75.5), "-75.5");
        assert_eq!(g15(0.0), "0");
        assert_eq!(g15(6378137.0), "6378137");
        assert_eq!(g15(298.2572221010002), "298.257222101");
        assert_eq!(g15(0.0174532925199433), "0.0174532925199433");
    }
}
