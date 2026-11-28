//! `vigeo info` against GDAL's report on the real Washington sectional.
//!
//! `reference/washington-ed99.gdalinfo.txt` is what GDAL 3.13.3 prints for
//! edition 99 of the chart. `scripts/gdal-info.sh` makes it. The chart is not
//! in the repo, so these tests only run on request:
//!
//!     scripts/fetch-sample.sh
//!     cargo test --release -- --include-ignored

use std::path::PathBuf;
use std::process::Command;

const GDAL_REPORT: &str = include_str!("reference/washington-ed99.gdalinfo.txt");

/// The chart in `testdata/`. The GDAL report belongs to edition 99, so any
/// other edition is refused.
fn chart() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/Washington");
    let chart = dir.join("Washington SEC.tif");
    assert!(
        chart.exists(),
        "the Washington chart is not in testdata/: run scripts/fetch-sample.sh"
    );
    let edition = std::fs::read_to_string(dir.join("edition.json")).unwrap_or_default();
    assert!(
        edition.contains("\"editionNumber\":99,"),
        "testdata/ holds another edition than 99, which the GDAL report belongs to: {edition}"
    );
    chart
}

fn vigeo_info() -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_vigeo"))
        .arg("info")
        .arg(chart())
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
        let find = |report: &'static str| {
            report
                .lines()
                .find(|line| line.starts_with(corner))
                .unwrap()
        };
        let ours_line = ours.lines().find(|line| line.starts_with(corner)).unwrap();
        // GDAL adds longitude and latitude after the projected position.
        // viGeo does not yet: that needs the inverse projection.
        let gdal_line = find(GDAL_REPORT);
        let projected = &gdal_line[..=gdal_line.find(')').unwrap()];
        assert_eq!(ours_line, projected);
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
