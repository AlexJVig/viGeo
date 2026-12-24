//! `vigeo info` against GDAL's report on the real Washington sectional, and
//! on a small elevation file made here.
//!
//! `reference/washington-ed99.gdalinfo.txt` is what GDAL 3.13.3 prints for
//! edition 99 of the chart. `scripts/gdal-info.sh` makes it. The chart is not
//! in the repo, so the tests that need it only run on request:
//!
//!     scripts/fetch-sample.sh
//!     cargo test --release -- --include-ignored

mod common;
#[path = "../../format-geotiff/tests/common/mod.rs"]
mod tiff;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::chart;
use tiff::TestTiff;

const GDAL_REPORT: &str = include_str!("reference/washington-ed99.gdalinfo.txt");

fn vigeo_info() -> String {
    vigeo_info_of(&chart())
}

fn vigeo_info_of(file: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_vigeo"))
        .arg("info")
        .arg(file)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The text between two markers, on the first line that has the first one.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text
        .find(start)
        .unwrap_or_else(|| panic!("{start:?} not found"))
        + start.len();
    let length = text[from..]
        .find(end)
        .unwrap_or_else(|| panic!("{end:?} not found"));
    &text[from..from + length]
}

/// Lines that both reports print in the same layout: the size, the origin,
/// the pixel size, the band line and the whole color table.
fn shared_lines(report: &str) -> Vec<&str> {
    let is_color_entry = |line: &str| {
        line.split_once(": ").is_some_and(|(index, colors)| {
            index.trim().parse::<u8>().is_ok() && colors.split(',').count() == 4
        })
    };
    report
        .lines()
        .filter(|line| {
            line.starts_with("Size is ")
                || line.starts_with("Origin = ")
                || line.starts_with("Pixel Size = ")
                || line.starts_with("Band 1 ")
                || line.starts_with("  Color Table ")
                || is_color_entry(line)
        })
        .collect()
}

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn size_origin_pixel_size_band_and_color_table_match_gdal() {
    let ours = vigeo_info();
    let gdal = shared_lines(GDAL_REPORT);
    // Four single lines, the color table's heading and its 256 entries.
    assert_eq!(gdal.len(), 4 + 1 + 256);
    assert_eq!(shared_lines(&ours), gdal);
}

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn corner_coordinates_match_gdal() {
    let ours = vigeo_info();
    for corner in [
        "Upper Left",
        "Lower Left",
        "Upper Right",
        "Lower Right",
        "Center",
    ] {
        // The whole line: the projected position, then the longitude and
        // latitude that the inverse projection gives.
        let line = |report: &str| {
            report
                .lines()
                .find(|line| line.starts_with(corner))
                .unwrap()
                .to_string()
        };
        assert_eq!(line(&ours), line(GDAL_REPORT));
    }
}

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn projection_parameters_match_gdal() {
    let ours = vigeo_info();

    // The method, by GDAL's name.
    assert_eq!(
        between(&ours, "  Projection: ", "\n"),
        between(GDAL_REPORT, "PROJECTION[\"", "\"]")
    );

    // The parameters: the same names, in the same order, with the same digits.
    let gdal: Vec<(&str, &str)> = GDAL_REPORT
        .lines()
        .filter_map(|line| line.trim().strip_prefix("PARAMETER[\""))
        .map(|rest| {
            let (name, value) = rest.split_once("\",").unwrap();
            (name, value.trim_end_matches(',').trim_end_matches(']'))
        })
        .collect();
    let ours_parameters: Vec<(&str, &str)> = ours
        .lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter_map(|line| line.split_once(" = "))
        .collect();
    assert_eq!(gdal.len(), 6);
    assert_eq!(ours_parameters, gdal);

    // The ellipsoid: SPHEROID["GRS 1980",<semi-major>,<inverse flattening>,
    let spheroid = between(GDAL_REPORT, "SPHEROID[\"", "\n");
    let mut values = spheroid.split(',').skip(1);
    let expected = format!(
        "semi-major axis {}, inverse flattening {}",
        values.next().unwrap(),
        values.next().unwrap()
    );
    assert_eq!(between(&ours, "  Ellipsoid: ", "\n"), expected);

    // The names and the geographic system's code.
    assert_eq!(
        between(&ours, "  Name: ", "\n"),
        between(GDAL_REPORT, "PROJCS[\"", "\"")
    );
    let geographic = between(&ours, "  Geographic system: ", "\n");
    let (name, code) = geographic.split_once(" (EPSG:").unwrap();
    assert_eq!(name, between(GDAL_REPORT, "GEOGCS[\"", "\""));
    let code = code.trim_end_matches(')');
    assert!(GDAL_REPORT.contains(&format!("        AUTHORITY[\"EPSG\",\"{code}\"]],")));
}

/// The whole report on the small elevation file, without its "no data" line.
/// GDAL 3.13.3 gives the same numbers for that file, in the same lines from
/// "Origin" on.
const ELEVATION_REPORT: &str = "\
Size is 20, 12
Coordinate System is:
  Geographic system: NAD83 (EPSG:4269)
  Ellipsoid: semi-major axis 6378137, inverse flattening 298.257222101004
Origin = (-78.001666666382903,40.001666666984015)
Pixel Size = (0.000277777777787,-0.000277777777787)
Corner Coordinates:
Upper Left  ( -78.0016667,  40.0016667) ( 78d 0' 6.00\"W, 40d 0' 6.00\"N)
Lower Left  ( -78.0016667,  39.9983333) ( 78d 0' 6.00\"W, 39d59'54.00\"N)
Upper Right ( -77.9961111,  40.0016667) ( 77d59'46.00\"W, 40d 0' 6.00\"N)
Lower Right ( -77.9961111,  39.9983333) ( 77d59'46.00\"W, 39d59'54.00\"N)
Center      ( -77.9988889,  40.0000000) ( 77d59'56.00\"W, 40d 0' 0.00\"N)
Band 1 Block=16x16 Type=Float32, ColorInterp=Gray
";

#[test]
fn an_elevation_file_is_reported_with_its_degrees_and_its_no_data_value() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("info");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("heights.tif");
    // A band of floats in tiles, in a geographic system.
    let mut tiff = TestTiff::float(20, 12, (16, 16));
    tiff.geographic = true;
    tiff.no_data = Some(b"-999999\0".to_vec());
    fs::write(&file, tiff.build()).unwrap();
    assert_eq!(
        vigeo_info_of(&file),
        format!("{ELEVATION_REPORT}  NoData Value=-999999\n")
    );

    // A file that names no such value has no line for one.
    tiff.no_data = None;
    fs::write(&file, tiff.build()).unwrap();
    assert_eq!(vigeo_info_of(&file), ELEVATION_REPORT);
}
