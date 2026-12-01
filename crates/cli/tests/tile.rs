//! `vigeo tile` on small charts made here, with one thread and with many.
//!
//! The charts carry the Washington sectional's georeferencing and a pattern
//! for pixels. Their corner is the sheet's north-west corner, which lies in
//! column 1138 of the tiles of zoom 12. A block of tiles ends after column
//! 1143, so a chart that is seven tiles wide falls into two blocks, and the
//! threads have something to share out. The tests need no file from
//! outside the repo.

#[path = "../../format-geotiff/tests/common/mod.rs"]
mod tiff;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tiff::TestTiff;

/// A folder of this test's own, empty, under cargo's folder for test files.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("tile")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Writes a chart of the given size, with LZW rows as the FAA's have them.
fn chart(folder: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let mut tiff = TestTiff::new(width, height);
    tiff.georeferenced = true;
    let path = folder.join(name);
    fs::write(&path, tiff.build()).unwrap();
    path
}

fn vigeo(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vigeo"))
        .args(arguments)
        .output()
        .unwrap()
}

/// Tiles a chart and returns the summary line.
fn tile(chart: &Path, output: &Path, options: &[&str]) -> String {
    let mut arguments = vec!["tile", chart.to_str().unwrap(), output.to_str().unwrap()];
    arguments.extend_from_slice(options);
    let run = vigeo(&arguments);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap().trim().to_string()
}

/// The number that stands before a word in the summary line.
fn number_before(summary: &str, word: &str) -> f64 {
    let before = summary
        .split(word)
        .next()
        .filter(|before| before.len() < summary.len())
        .unwrap_or_else(|| panic!("no {word:?} in {summary:?}"));
    before
        .split_whitespace()
        .last()
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| panic!("no number before {word:?} in {summary:?}"))
}

/// Every file under a folder, by its path within the folder.
fn files_in(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(folder: &Path, root: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, root, files);
            } else {
                let within = path.strip_prefix(root).unwrap().to_path_buf();
                files.insert(within, fs::read(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(folder, folder, &mut files);
    files
}

#[test]
fn the_file_is_the_same_bytes_whatever_the_number_of_threads() {
    let folder = folder("threads");
    let chart = chart(&folder, "little.tif", 1150, 380);

    let one = folder.join("one.pmtiles");
    let summary = tile(&chart, &one, &["--threads", "1"]);
    assert!(summary.contains(" on 1 thread,"), "{summary}");
    let written = number_before(&summary, " written");
    assert!(written > 20.0, "{summary}");
    let expected = fs::read(&one).unwrap();

    let three = folder.join("three.pmtiles");
    let summary = tile(&chart, &three, &["--threads", "3"]);
    assert!(summary.contains(" on 3 threads,"), "{summary}");
    assert_eq!(number_before(&summary, " written"), written);
    assert!(fs::read(&three).unwrap() == expected, "three threads");

    // The summary also says how much memory was held at most. A tile's
    // pixels alone are a quarter of a megabyte, and a small chart stays far
    // below a hundred.
    let held = number_before(&summary, " MB of memory at most");
    assert!(held > 0.25 && held < 100.0, "{summary}");

    // With no number given, the program takes one thread for every core.
    let all = folder.join("all.pmtiles");
    let summary = tile(&chart, &all, &[]);
    assert!(summary.contains(" thread"), "{summary}");
    assert!(fs::read(&all).unwrap() == expected, "every core");

    // No scratch file is left beside any of them.
    let left: Vec<PathBuf> = files_in(&folder)
        .into_keys()
        .filter(|file| file.extension().is_some_and(|ending| ending == "scratch"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_folder_of_tiles_is_the_same_whatever_the_number_of_threads() {
    let folder = folder("folder");
    let chart = chart(&folder, "little.tif", 1150, 380);
    let one = folder.join("one");
    let four = folder.join("four");
    let first = tile(&chart, &one, &["--threads", "1"]);
    let second = tile(&chart, &four, &["--threads", "4"]);
    let expected = files_in(&one);
    assert_eq!(expected.len() as f64, number_before(&first, " written"));
    assert_eq!(number_before(&second, " written"), expected.len() as f64);
    assert!(files_in(&four) == expected);

    // The tiles of the top zoom lie in two blocks: on both sides of the
    // line between columns 1143 and 1144.
    let columns: Vec<u32> = expected
        .keys()
        .filter(|file| file.starts_with("12"))
        .map(|file| {
            let column = file.components().nth(1).unwrap().as_os_str();
            column.to_str().unwrap().parse().unwrap()
        })
        .collect();
    assert!(columns.iter().any(|column| *column <= 1143), "{columns:?}");
    assert!(columns.iter().any(|column| *column >= 1144), "{columns:?}");
}

#[test]
fn a_cropped_chart_is_the_same_whatever_the_number_of_threads() {
    let folder = folder("cropped");
    // A file with a known chart's name is cropped to that chart's boundary.
    // This one reaches from the sheet's north-west corner across the 79 W
    // limit, so most of it is cut away.
    let chart = chart(&folder, "Washington SEC.tif", 2700, 300);
    let whole = self::chart(&folder, "little.tif", 2700, 300);

    let one = folder.join("one.pmtiles");
    let six = folder.join("six.pmtiles");
    let cropped = tile(&chart, &one, &["--threads", "1"]);
    tile(&chart, &six, &["--threads", "6"]);
    assert!(fs::read(&six).unwrap() == fs::read(&one).unwrap());

    // The same pixels under another name are tiled whole, into more tiles.
    let uncropped = tile(&whole, &folder.join("whole.pmtiles"), &["--threads", "6"]);
    let (kept, all) = (
        number_before(&cropped, " written"),
        number_before(&uncropped, " written"),
    );
    assert!(kept > 0.0 && kept < all / 2.0, "{kept} of {all}");
}

#[test]
fn a_full_color_chart_in_tiles_that_lies_turned_is_tiled() {
    let folder = folder("turned");
    // A chart as the FAA's IFR enroute charts are: red, green and blue in
    // tiles, placed by a matrix that turns it by 45 degrees. Its corner is
    // the Washington sheet's corner, and a pixel is 42 m.
    let mut tiff = TestTiff::tiled_color(700, 300, (128, 128));
    tiff.georeferenced = true;
    let mut matrix = [0.0; 16];
    matrix[..4].copy_from_slice(&[30.0, 30.0, 0.0, -379219.09883205785]);
    matrix[4..8].copy_from_slice(&[30.0, -30.0, 0.0, 234667.26204626347]);
    matrix[10] = 1.0;
    matrix[15] = 1.0;
    tiff.matrix = Some(matrix);
    let chart = folder.join("turned.tif");
    fs::write(&chart, tiff.build()).unwrap();

    let one = folder.join("one");
    let three = folder.join("three");
    let summary = tile(&chart, &one, &["--threads", "1"]);
    tile(&chart, &three, &["--threads", "3"]);
    let tiles = files_in(&one);
    assert_eq!(tiles.len() as f64, number_before(&summary, " written"));
    assert!(tiles.len() > 10, "{summary}");
    assert!(files_in(&three) == tiles);

    // Turned, the chart reaches north of its corner: a north-up chart of
    // this size, from the same corner, has no tile that far up.
    let rows = |tiles: &BTreeMap<PathBuf, Vec<u8>>| -> Vec<u32> {
        tiles
            .keys()
            .filter(|file| file.starts_with("12"))
            .map(|file| {
                let row = file.file_stem().unwrap();
                row.to_str().unwrap().parse().unwrap()
            })
            .collect()
    };
    let north_up = self::chart(&folder, "little.tif", 700, 300);
    tile(&north_up, &folder.join("north-up"), &["--threads", "3"]);
    let turned_top = *rows(&tiles).iter().min().unwrap();
    let north_up_top = *rows(&files_in(&folder.join("north-up")))
        .iter()
        .min()
        .unwrap();
    assert!(turned_top < north_up_top, "{turned_top} {north_up_top}");
}

#[test]
fn a_number_of_threads_that_is_none_is_refused() {
    let folder = folder("refused");
    let chart = chart(&folder, "little.tif", 300, 300);
    for threads in ["0", "-1", "two", ""] {
        let output = folder.join("out.pmtiles");
        let run = vigeo(&[
            "tile",
            chart.to_str().unwrap(),
            output.to_str().unwrap(),
            "--threads",
            threads,
        ]);
        assert_eq!(run.status.code(), Some(2), "{threads:?}");
        assert!(String::from_utf8_lossy(&run.stderr).contains("Usage:"));
        assert!(!output.exists());
    }
}
