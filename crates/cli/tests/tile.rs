//! `vigeo tile` on small charts made here, with one thread and with many.
//!
//! The charts carry the Washington sectional's georeferencing and a pattern
//! for pixels. Their corner is the sheet's north-west corner, which lies in
//! column 569 of the tiles of zoom 11, which are 512 pixels wide. A block of
//! tiles ends after column 571, so a chart that is four tiles wide falls into
//! two blocks, and the threads have something to share out. The tests need no
//! file from outside the repo.
//!
//! Two of the tests merge two charts. The second chart has the same pixel
//! size and lies partly over the first.
//!
//! One chart lies across the 180 degree meridian, with the projection of the
//! Western Aleutian Islands' east sheet.
//!
//! One test tiles a chart at both tile sizes the program makes, and holds
//! the set of 256 pixels against the default one with the check that
//! `against_gdal.rs` makes on the real charts.
//!
//! The last tests give a highest zoom with `--max-zoom`, and hold what is
//! written against a run without it. Most of them use tiles of 64 pixels, for
//! which the little chart has six zooms, and its blocks' own tiles are at the
//! fourth of them from the bottom. So the highest zoom written can lie above
//! the blocks' own tiles, at them and below them.

#[path = "common/regroup.rs"]
mod regrouping;
#[path = "../../format-geotiff/tests/common/mod.rs"]
mod tiff;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tiff::{TestTiff, WASHINGTON_PIXEL_SCALE, WASHINGTON_TIEPOINT};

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

/// Writes a chart that lies north up like the others, with the same pixel
/// size, its corner some pixels east and south of theirs. Its pixels are
/// `scale` times as wide and high as theirs, and it is of one color.
fn chart_at(folder: &Path, name: &str, (east, south): (f64, f64), scale: f64) -> PathBuf {
    let mut tiff = TestTiff::new(900, 380);
    tiff.georeferenced = true;
    tiff.pixels = vec![200; 900 * 380];
    let (width, height) = (WASHINGTON_PIXEL_SCALE[0], WASHINGTON_PIXEL_SCALE[1]);
    let mut matrix = [0.0; 16];
    matrix[0] = width * scale;
    matrix[3] = WASHINGTON_TIEPOINT[3] + east * width;
    matrix[5] = -height * scale;
    matrix[7] = WASHINGTON_TIEPOINT[4] - south * height;
    matrix[10] = 1.0;
    matrix[15] = 1.0;
    tiff.matrix = Some(matrix);
    let path = folder.join(name);
    fs::write(&path, tiff.build()).unwrap();
    path
}

/// The georeferencing values of the Western Aleutian Islands' east sheet, as
/// `vigeo info` gives them: a Lambert Conformal Conic projection on 177.5
/// degrees west, in the same order as Washington's.
const ALEUTIAN_GEO_DOUBLES: [f64; 8] = [
    52.1666666666667,
    -177.5,
    54.6666666666667,
    49.3333333333333,
    0.0,
    0.0,
    298.257222101004,
    6378137.0,
];

/// Writes a chart of 900 by 380 pixels, of Washington's pixel size, that lies
/// across the 180 degree meridian near 52 degrees north. On this projection
/// the meridian lies about 170 km west of the central meridian, and the
/// chart reaches from 187 km to 149 km west of it.
fn chart_across_the_meridian(folder: &Path, name: &str) -> PathBuf {
    let mut tiff = TestTiff::new(900, 380);
    tiff.georeferenced = true;
    tiff.geo_doubles = ALEUTIAN_GEO_DOUBLES;
    let (width, height) = (WASHINGTON_PIXEL_SCALE[0], WASHINGTON_PIXEL_SCALE[1]);
    let mut matrix = [0.0; 16];
    matrix[0] = width;
    matrix[3] = -187_000.0;
    matrix[5] = -height;
    matrix[7] = 8_000.0;
    matrix[10] = 1.0;
    matrix[15] = 1.0;
    tiff.matrix = Some(matrix);
    let path = folder.join(name);
    fs::write(&path, tiff.build()).unwrap();
    path
}

/// A tile's pixels as red, green, blue and alpha. The file may have a
/// palette, or full color with or without alpha.
fn decode(file: &[u8]) -> Vec<u8> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
    // A palette comes back as the colors it stands for, with the alpha of
    // its transparency chunk where it has one.
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    assert_eq!(reader.info().bit_depth, png::BitDepth::Eight);
    let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[red, green, blue]| [red, green, blue, 255])
            .collect(),
        other => panic!("a tile is {other:?}, not a palette or full color"),
    }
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
    // The top zoom is 4 tiles wide and 2 high, and the zooms down to 9 have
    // 6 and 2 tiles more, so at most 16 are written.
    assert!(written > 10.0 && written <= 16.0, "{summary}");
    let expected = fs::read(&one).unwrap();

    let three = folder.join("three.pmtiles");
    let summary = tile(&chart, &three, &["--threads", "3"]);
    assert!(summary.contains(" on 3 threads,"), "{summary}");
    assert_eq!(number_before(&summary, " written"), written);
    assert!(fs::read(&three).unwrap() == expected, "three threads");

    // The summary also says how much memory was held at most. A tile's
    // pixels alone are a megabyte, and a small chart stays far below a
    // hundred.
    let held = number_before(&summary, " MB of memory at most");
    assert!(held > 1.0 && held < 100.0, "{summary}");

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
    // line between columns 571 and 572.
    let columns: Vec<u32> = expected
        .keys()
        .filter(|file| file.starts_with("11"))
        .map(|file| {
            let column = file.components().nth(1).unwrap().as_os_str();
            column.to_str().unwrap().parse().unwrap()
        })
        .collect();
    assert!(columns.iter().any(|column| *column <= 571), "{columns:?}");
    assert!(columns.iter().any(|column| *column >= 572), "{columns:?}");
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
fn a_known_chart_that_is_not_its_sheet_gets_a_notice_and_is_tiled_all_the_same() {
    let folder = folder("sheet-notice");
    // The name of a known chart, and a file that is not the sheet that its
    // boundary was measured on: it is much smaller.
    let known = chart(&folder, "Washington SEC.tif", 2700, 300);
    let output = folder.join("known.pmtiles");
    let run = vigeo(&["tile", known.to_str().unwrap(), output.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(0));
    assert!(output.exists());
    let said = String::from_utf8_lossy(&run.stderr);
    let notices: Vec<&str> = said
        .lines()
        .filter(|line| line.contains("is not the sheet"))
        .collect();
    assert_eq!(notices.len(), 1, "{said}");
    assert!(
        notices[0].starts_with(&format!(
            "{} is not the sheet that the boundary of the chart Washington SEC was \
             measured on: it is 2700 by 300 pixels, and that sheet was ",
            known.display()
        )),
        "{}",
        notices[0]
    );
    assert!(notices[0].ends_with(". The crop may be wrong for this edition"));
    // It comes next to the line about the boundary, after it.
    let lines: Vec<&str> = said.lines().collect();
    let boundary = lines
        .iter()
        .position(|line| line.starts_with("cropped to the boundary of the chart"))
        .unwrap();
    assert!(lines[boundary + 1].contains("is not the sheet"), "{said}");

    // A file with a name that is not known has no sheet to be held against.
    let other = chart(&folder, "little.tif", 2700, 300);
    let run = vigeo(&[
        "tile",
        other.to_str().unwrap(),
        folder.join("other.pmtiles").to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&run.stderr).contains("is not the sheet"));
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
            .filter(|file| file.starts_with("11"))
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

/// Tiles two charts into one folder and returns the summary line.
fn tile_two(first: &Path, second: &Path, output: &Path, threads: &str) -> String {
    let run = vigeo(&[
        "tile",
        first.to_str().unwrap(),
        second.to_str().unwrap(),
        output.to_str().unwrap(),
        "--threads",
        threads,
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap().trim().to_string()
}

#[test]
fn two_charts_are_merged_with_the_one_named_later_on_top() {
    let folder = folder("merged");
    // Two charts that overlap: the second one's corner lies 500 pixels east
    // and 100 pixels south of the first one's, and each is 900 wide and 380
    // high.
    let west = chart(&folder, "west.tif", 900, 380);
    let east = chart_at(&folder, "east.tif", (500.0, 100.0), 1.0);

    tile(&west, &folder.join("west"), &["--threads", "2"]);
    tile(&east, &folder.join("east"), &["--threads", "2"]);
    let summary = tile_two(&west, &east, &folder.join("east-on-top"), "1");
    tile_two(&west, &east, &folder.join("east-on-top-3"), "3");
    tile_two(&east, &west, &folder.join("west-on-top"), "3");
    let top_zoom = |name: &str| -> BTreeMap<PathBuf, Vec<u8>> {
        files_in(&folder.join(name))
            .into_iter()
            .filter(|(file, _)| file.starts_with("11"))
            .map(|(file, png)| (file, decode(&png)))
            .collect()
    };
    let (wests, easts) = (top_zoom("west"), top_zoom("east"));

    // The merged tiles are the same bytes whatever the number of threads.
    let merged = files_in(&folder.join("east-on-top"));
    assert_eq!(merged.len() as f64, number_before(&summary, " written"));
    assert!(files_in(&folder.join("east-on-top-3")) == merged);

    // At the top zoom the merged tiles are the tiles of either chart, and
    // each is the upper chart's tile laid over the lower chart's: a pixel
    // of the upper chart where it has one, and the lower chart's otherwise.
    let blank = vec![0u8; 512 * 512 * 4];
    let mut both = 0;
    for (name, upper, lower) in [
        ("east-on-top", &easts, &wests),
        ("west-on-top", &wests, &easts),
    ] {
        let merged = top_zoom(name);
        let either: Vec<&PathBuf> = {
            let mut either: Vec<&PathBuf> = upper.keys().chain(lower.keys()).collect();
            either.sort();
            either.dedup();
            either
        };
        assert_eq!(merged.keys().collect::<Vec<_>>(), either, "{name}");
        for (file, pixels) in &merged {
            let upper = upper.get(file).unwrap_or(&blank);
            let lower = lower.get(file).unwrap_or(&blank);
            let mut seen = (false, false);
            for (at, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
                let (upper, lower) = (&upper[at * 4..at * 4 + 4], &lower[at * 4..at * 4 + 4]);
                let expected = if upper[3] != 0 { upper } else { lower };
                assert_eq!(pixel, expected, "{name} {} pixel {at}", file.display());
                seen.0 |= upper[3] != 0;
                seen.1 |= upper[3] == 0 && lower[3] != 0;
            }
            both += u32::from(seen.0 && seen.1);
        }
    }
    // Some tiles hold pixels of both charts, and the order shows in them.
    assert!(both >= 4, "{both} tiles with pixels of both charts");
    assert!(top_zoom("east-on-top") != top_zoom("west-on-top"));

    // The lower zooms are made from the merged top zoom, down to one tile.
    let zooms: Vec<String> = merged
        .keys()
        .map(|file| {
            let zoom = file.components().next().unwrap().as_os_str();
            zoom.to_str().unwrap().to_string()
        })
        .collect();
    assert!(zooms.iter().any(|zoom| zoom != "11"), "{zooms:?}");
    assert!(merged.len() > wests.len().max(easts.len()));
}

#[test]
fn charts_that_cannot_be_merged_are_refused() {
    let folder = folder("not-merged");
    let west = chart(&folder, "west.tif", 900, 380);
    // A chart whose pixels are half as wide and high has its full detail one
    // zoom further in.
    let finer = chart_at(&folder, "finer.tif", (500.0, 100.0), 0.5);
    for output in ["out.pmtiles", "out"] {
        let output = folder.join(output);
        let run = vigeo(&[
            "tile",
            west.to_str().unwrap(),
            finer.to_str().unwrap(),
            output.to_str().unwrap(),
        ]);
        assert_eq!(run.status.code(), Some(1));
        let said = String::from_utf8_lossy(&run.stderr);
        assert!(
            said.contains("west has its full detail at zoom 11 and finer at zoom 12"),
            "{said}"
        );
        assert!(!output.exists());
    }

    // What goes wrong with one of several charts is told with its name.
    let output = folder.join("out.pmtiles");
    let missing = folder.join("missing.tif");
    let run = vigeo(&[
        "tile",
        west.to_str().unwrap(),
        missing.to_str().unwrap(),
        output.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(said.contains("missing.tif: "), "{said}");
    assert!(!output.exists());

    // A chart and nothing to write to is not a run.
    let run = vigeo(&["tile", west.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(2));
}

#[test]
fn tiles_of_2048_pixels_are_a_block_each_and_come_out_the_same_on_any_threads() {
    let folder = folder("large-tiles");
    // A chart a little wider than a tile of zoom 9, which is 2048 pixels
    // wide and 78 km on the web map: two tiles of the top zoom, and the one
    // tile of zoom 8 below them. At this size a block is one tile, so each
    // of the two tiles is a block of its own.
    let chart = chart(&folder, "little.tif", 1500, 200);
    let one = folder.join("one");
    let two = folder.join("two");
    let summary = tile(&chart, &one, &["--tile-size", "2048", "--threads", "1"]);
    assert!(
        summary.starts_with("zooms 8 to 9, 2048-pixel tiles: 3 written"),
        "{summary}"
    );
    tile(&chart, &two, &["--tile-size", "2048", "--threads", "2"]);
    let tiles = files_in(&one);
    assert!(files_in(&two) == tiles);
    let mut written: Vec<(u8, u32, u32)> = tiles_in(&one);
    written.sort();
    assert_eq!(written, [(8, 71, 96), (9, 142, 193), (9, 143, 193)]);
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

#[test]
fn the_texts_that_are_given_go_into_the_files_metadata() {
    let folder = folder("metadata");
    let chart = chart(&folder, "little.tif", 300, 300);
    // The metadata as a reader that shares no code with viGeo's writer
    // gives it.
    let metadata = |file: &Path| {
        pmtiles::PmTilesReader::new_with_path(file)
            .unwrap()
            .get_metadata()
            .unwrap()
    };

    let output = folder.join("out.pmtiles");
    tile(
        &chart,
        &output,
        &[
            "--attribution",
            "The FAA",
            "--description",
            "Edition 99 of \"little\".",
        ],
    );
    assert_eq!(
        metadata(&output),
        r#"{"name":"little","description":"Edition 99 of \"little\".","attribution":"The FAA"}"#
    );

    // Without them the file holds the name alone, as it always did.
    let plain = folder.join("plain.pmtiles");
    tile(&chart, &plain, &[]);
    assert_eq!(metadata(&plain), r#"{"name":"little"}"#);

    // A folder of tiles has no metadata, so a text for one is refused.
    let tiles = folder.join("tiles");
    let run = vigeo(&[
        "tile",
        chart.to_str().unwrap(),
        tiles.to_str().unwrap(),
        "--attribution",
        "The FAA",
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("no metadata for the attribution"),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(!tiles.exists());
}

/// The zoom, column and row of every tile in a folder of tiles.
fn tiles_in(folder: &Path) -> Vec<(u8, u32, u32)> {
    let number = |text: Option<&std::ffi::OsStr>| -> u32 {
        text.unwrap().to_str().unwrap().parse().unwrap()
    };
    files_in(folder)
        .into_keys()
        .map(|file| {
            let mut parts = file.components().map(|part| part.as_os_str());
            let zoom = number(parts.next()) as u8;
            let column = number(parts.next());
            let row = number(Some(file.file_stem().unwrap()));
            (zoom, column, row)
        })
        .collect()
}

#[test]
fn the_tiles_of_256_pixels_are_the_default_tiles_regrouped() {
    let folder = folder("regrouped");
    let chart = chart(&folder, "little.tif", 1150, 380);
    let (large, small) = (folder.join("large"), folder.join("small"));
    let summary = tile(&chart, &large, &["--threads", "2"]);
    assert!(summary.contains(", 512-pixel tiles:"), "{summary}");
    let summary = tile(&chart, &small, &["--tile-size", "256", "--threads", "2"]);
    assert!(summary.contains(", 256-pixel tiles:"), "{summary}");

    let addresses =
        |folder: &Path| -> BTreeSet<(u8, u32, u32)> { tiles_in(folder).into_iter().collect() };
    let (large_tiles, small_tiles) = (addresses(&large), addresses(&small));
    let (large_files, small_files) = (files_in(&large), files_in(&small));
    let pixels_of = |files: &BTreeMap<PathBuf, Vec<u8>>, (z, x, y): (u8, u32, u32), size: usize| {
        let pixels = decode(&files[&PathBuf::from(format!("{z}/{x}/{y}.png"))]);
        assert_eq!(pixels.len(), size * size * 4, "{z}/{x}/{y}");
        pixels
    };
    let held = |large_tiles: &BTreeSet<(u8, u32, u32)>,
                small_tiles: &BTreeSet<(u8, u32, u32)>,
                east: u32,
                changed: Option<(u8, u32, u32)>| {
        regrouping::regroup(
            large_tiles,
            small_tiles,
            512,
            east,
            |tile| pixels_of(&large_files, tile, 512),
            |tile| {
                let mut pixels = pixels_of(&small_files, tile, 256);
                if Some(tile) == changed {
                    pixels[0] = pixels[0].wrapping_add(1);
                }
                pixels
            },
        )
    };

    // The smaller set has one zoom more, at its fine end. Its lowest zoom is
    // the one that has no larger tile, and is left out.
    let zooms = |tiles: &BTreeSet<(u8, u32, u32)>| {
        let zoom = |pick: fn(u8, u8) -> u8| tiles.iter().map(|tile| tile.0).reduce(pick).unwrap();
        (zoom(u8::min), zoom(u8::max))
    };
    let (lowest, highest) = zooms(&large_tiles);
    assert_eq!(zooms(&small_tiles), (lowest, highest + 1));

    let found = held(&large_tiles, &small_tiles, 0, None);
    assert!(found.holds(), "{found:?}");
    assert_eq!(found.tiles, large_tiles.len());
    let at_lowest = small_tiles.iter().filter(|tile| tile.0 == lowest).count();
    assert!(at_lowest > 0);
    assert_eq!(found.left_out.len(), at_lowest);
    assert_eq!(found.small_tiles, small_tiles.len() - at_lowest);
    // Some tile at the edge of the chart has a tile of its four missing, so
    // that a tile that is not there was counted as empty.
    assert!(found.partly_empty > 0, "{found:?}");

    // The check can fail. The smaller tiles held one tile too far east, a
    // pixel changed in one of them, a smaller tile gone and a larger tile
    // gone are each noticed.
    let east = held(&large_tiles, &small_tiles, 1, None);
    assert!(!east.holds() && east.different > 0, "{east:?}");
    let top = *small_tiles
        .iter()
        .find(|tile| tile.0 == highest + 1)
        .unwrap();
    let changed = held(&large_tiles, &small_tiles, 0, Some(top));
    assert_eq!(changed.different, 1, "{changed:?}");
    assert_eq!(changed.tiles_that_differ.len(), 1);
    let mut fewer = small_tiles.clone();
    fewer.remove(&top);
    let gone = held(&large_tiles, &fewer, 0, None);
    assert!(!gone.holds() && gone.different > 0, "{gone:?}");
    let mut fewer = large_tiles.clone();
    fewer.remove(&(highest, top.1 / 2, top.2 / 2));
    let gone = held(&fewer, &small_tiles, 0, None);
    assert!(!gone.holds() && gone.different > 0, "{gone:?}");
}

#[test]
fn a_chart_across_the_180_meridian_has_tiles_on_both_edges_of_the_web_map() {
    let folder = folder("meridian");
    let chart = chart_across_the_meridian(&folder, "across.tif");

    let one = folder.join("one");
    let summary = tile(&chart, &one, &["--threads", "1"]);
    // The lowest zoom is the one at which the whole chart is about as wide
    // as a tile, and it is not the whole world, as it would be if the chart
    // were taken to run from the west edge of the web map to the east edge.
    assert!(summary.starts_with("zooms 9 to 11, "), "{summary}");
    let tiles = tiles_in(&one);
    assert_eq!(tiles.len() as f64, number_before(&summary, " written"));

    // At the top zoom the tiles are in the last columns and the first ones,
    // and there are none between them: the chart is neither wider than half
    // the world nor is it cut off at the edge.
    let top: Vec<(u32, u32)> = tiles
        .iter()
        .filter(|(zoom, _, _)| *zoom == 11)
        .map(|(_, column, row)| (*column, *row))
        .collect();
    let west: Vec<u32> = top
        .iter()
        .map(|tile| tile.0)
        .filter(|c| *c > 1024)
        .collect();
    let east: Vec<u32> = top
        .iter()
        .map(|tile| tile.0)
        .filter(|c| *c < 1024)
        .collect();
    assert!(west.iter().all(|column| *column >= 2045), "{west:?}");
    assert!(east.iter().all(|column| *column <= 2), "{east:?}");
    assert!(west.contains(&2047), "{west:?}");
    assert!(east.contains(&0), "{east:?}");
    let rows: Vec<u32> = top.iter().map(|tile| tile.1).collect();
    assert!(rows.iter().all(|row| (672..=677).contains(row)), "{rows:?}");

    // The lowest zoom has a tile on each side of the meridian, and each of
    // the zooms between them has tiles on both sides.
    for zoom in 9..=11u8 {
        let columns: Vec<u32> = tiles
            .iter()
            .filter(|(z, _, _)| *z == zoom)
            .map(|(_, column, _)| *column)
            .collect();
        assert!(
            columns.contains(&((1 << zoom) - 1)),
            "zoom {zoom}: {columns:?}"
        );
        assert!(columns.contains(&0), "zoom {zoom}: {columns:?}");
    }

    // The tiles beside the meridian are of the chart. A tile is 512 pixels
    // wide, and the chart is about one tile and a third high, so it lies in
    // two rows of tiles: in the lower row it fills most of its tile, and in
    // the upper row about half of it.
    let files = files_in(&one);
    let opaque_in = |column: u32, row: u32| {
        let png = &files[&PathBuf::from(format!("11/{column}/{row}.png"))];
        let pixels = decode(png);
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .count()
    };
    for column in [2047, 0] {
        let (upper, lower) = (opaque_in(column, 674), opaque_in(column, 675));
        assert!(upper > 512 * 512 / 4, "column {column}: {upper}");
        assert!(lower > 512 * 512 * 3 / 4, "column {column}: {lower}");
    }
}

#[test]
fn a_chart_across_the_180_meridian_is_the_same_whatever_the_number_of_threads() {
    let folder = folder("meridian-threads");
    let chart = chart_across_the_meridian(&folder, "across.tif");

    let (one, sixteen) = (folder.join("one"), folder.join("sixteen"));
    tile(&chart, &one, &["--threads", "1"]);
    tile(&chart, &sixteen, &["--threads", "16"]);
    assert!(files_in(&one) == files_in(&sixteen));

    let (one, sixteen) = (folder.join("one.pmtiles"), folder.join("sixteen.pmtiles"));
    tile(&chart, &one, &["--threads", "1"]);
    tile(&chart, &sixteen, &["--threads", "16"]);
    assert!(fs::read(&one).unwrap() == fs::read(&sixteen).unwrap());
}

#[test]
fn the_header_of_a_chart_across_the_180_meridian_has_the_whole_width_and_its_middle() {
    let folder = folder("meridian-header");
    let chart = chart_across_the_meridian(&folder, "across.tif");
    let output = folder.join("across.pmtiles");
    tile(&chart, &output, &[]);

    let reader = pmtiles::PmTilesReader::new_with_path(&output).unwrap();
    let header = reader.get_header();
    assert_eq!((header.min_zoom, header.max_zoom), (9, 11));
    // A header holds a box that is in order, so the longitudes reach all
    // the way round. The latitudes are the chart's: about 52 degrees north.
    assert_eq!(
        (header.min_longitude, header.max_longitude),
        (-180.0, 180.0)
    );
    assert!(
        header.min_latitude > 51.8 && header.max_latitude < 52.5,
        "{} to {}",
        header.min_latitude,
        header.max_latitude
    );
    // The middle is the chart's own, which lies by the meridian. Half the
    // sum of the longitudes would put it on the Greenwich meridian.
    assert!(
        header.center_longitude.abs() > 179.5,
        "{}",
        header.center_longitude
    );
    assert!(
        header.center_latitude > header.min_latitude
            && header.center_latitude < header.max_latitude
    );
    assert_eq!(header.center_zoom, 9);
}

#[test]
fn a_chart_across_the_180_meridian_is_not_merged_with_others() {
    let folder = folder("meridian-merge");
    let across = chart_across_the_meridian(&folder, "across.tif");
    let other = chart(&folder, "other.tif", 900, 380);
    for (first, second) in [(&across, &other), (&other, &across)] {
        let output = folder.join("out.pmtiles");
        let run = vigeo(&[
            "tile",
            first.to_str().unwrap(),
            second.to_str().unwrap(),
            output.to_str().unwrap(),
        ]);
        assert_eq!(run.status.code(), Some(1));
        let said = String::from_utf8_lossy(&run.stderr);
        assert!(
            said.contains(
                "across crosses the 180° meridian and cannot be merged with other rasters"
            ),
            "{said}"
        );
        assert!(!output.exists());
    }
}

/// The lowest and the highest zoom that the summary line names.
fn zooms_in(summary: &str) -> (u8, u8) {
    let rest = summary
        .strip_prefix("zooms ")
        .unwrap_or_else(|| panic!("no zooms in {summary:?}"));
    let (lowest, rest) = rest.split_once(" to ").unwrap();
    let (highest, _) = rest.split_once(',').unwrap();
    (lowest.parse().unwrap(), highest.parse().unwrap())
}

/// The files of a folder of tiles that are of the zooms up to one.
fn up_to(files: &BTreeMap<PathBuf, Vec<u8>>, max_zoom: u8) -> BTreeMap<PathBuf, Vec<u8>> {
    let zoom_of = |file: &Path| -> u8 {
        let zoom = file.components().next().unwrap().as_os_str();
        zoom.to_str().unwrap().parse().unwrap()
    };
    files
        .iter()
        .filter(|(file, _)| zoom_of(file) <= max_zoom)
        .map(|(file, png)| (file.clone(), png.clone()))
        .collect()
}

/// Runs `tile` on files, and returns the summary line and the zooms of the
/// lines "zoom N: ..." on the error stream, in the order they came.
fn tile_files(files: &[&Path], output: &Path, options: &[&str]) -> (String, Vec<u8>) {
    let mut arguments = vec!["tile"];
    arguments.extend(files.iter().map(|file| file.to_str().unwrap()));
    arguments.push(output.to_str().unwrap());
    arguments.extend_from_slice(options);
    let run = vigeo(&arguments);
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{said}");
    let zooms = said
        .lines()
        .filter_map(|line| {
            let (zoom, _) = line.strip_prefix("zoom ")?.split_once(": ")?;
            zoom.parse().ok()
        })
        .collect();
    let summary = String::from_utf8(run.stdout).unwrap().trim().to_string();
    (summary, zooms)
}

#[test]
fn up_to_a_highest_zoom_a_folder_has_the_same_tiles_and_none_above_it() {
    let folder = folder("max-zoom");
    let little = chart(&folder, "little.tif", 1150, 380);
    let across = chart_across_the_meridian(&folder, "across.tif");
    for (name, chart) in [("little", &little), ("across", &across)] {
        let output = folder.join(format!("{name}-all"));
        let summary = tile(chart, &output, &["--tile-size", "64", "--threads", "2"]);
        let (lowest, top) = zooms_in(&summary);
        assert_eq!((lowest, top), (9, 14), "{summary}");
        let every = files_in(&output);
        for max_zoom in lowest..=top {
            for threads in ["1", "3"] {
                let output = folder.join(format!("{name}-{max_zoom}-{threads}"));
                let zoom = max_zoom.to_string();
                let options = ["--tile-size", "64", "--max-zoom", &zoom, "--threads"];
                let summary = tile(chart, &output, &[&options[..], &[threads]].concat());
                assert_eq!(zooms_in(&summary), (lowest, max_zoom), "{summary}");
                let expected = up_to(&every, max_zoom);
                assert_eq!(number_before(&summary, " written"), expected.len() as f64);
                assert!(
                    files_in(&output) == expected,
                    "{name} up to zoom {max_zoom} on {threads}"
                );
            }
        }
    }

    // The same with the default tiles, on the default threads.
    let (all, some) = (folder.join("all-512"), folder.join("some-512"));
    tile(&little, &all, &[]);
    let summary = tile(&little, &some, &["--max-zoom", "10"]);
    assert_eq!(zooms_in(&summary), (9, 10), "{summary}");
    assert!(files_in(&some) == up_to(&files_in(&all), 10));
}

#[test]
fn up_to_a_highest_zoom_merged_charts_have_the_same_tiles() {
    let folder = folder("max-zoom-merged");
    let west = chart(&folder, "west.tif", 900, 380);
    let east = chart_at(&folder, "east.tif", (500.0, 100.0), 1.0);
    let files = [west.as_path(), east.as_path()];
    let output = folder.join("all");
    let (summary, _) = tile_files(&files, &output, &["--tile-size", "64"]);
    let (lowest, top) = zooms_in(&summary);
    assert!(top >= lowest + 4, "{summary}");
    let every = files_in(&output);
    for max_zoom in [lowest, top - 3, top - 1] {
        for threads in ["1", "3"] {
            let output = folder.join(format!("{max_zoom}-{threads}"));
            let zoom = max_zoom.to_string();
            let options = [
                "--tile-size",
                "64",
                "--max-zoom",
                &zoom,
                "--threads",
                threads,
            ];
            let (summary, _) = tile_files(&files, &output, &options);
            assert_eq!(zooms_in(&summary), (lowest, max_zoom), "{summary}");
            let expected = up_to(&every, max_zoom);
            assert_eq!(number_before(&summary, " written"), expected.len() as f64);
            assert!(
                files_in(&output) == expected,
                "up to zoom {max_zoom} on {threads}"
            );
        }
    }
}

#[test]
fn up_to_a_highest_zoom_a_pmtiles_file_says_so_and_holds_the_folders_tiles() {
    let folder = folder("max-zoom-pmtiles");
    let little = chart(&folder, "little.tif", 1150, 380);
    let output = folder.join("all");
    let summary = tile(&little, &output, &["--tile-size", "64"]);
    let (lowest, top) = zooms_in(&summary);
    let (every, addresses) = (files_in(&output), tiles_in(&output));
    for max_zoom in [lowest, lowest + 2, top - 1] {
        let output = folder.join(format!("{max_zoom}.pmtiles"));
        let zoom = max_zoom.to_string();
        tile(
            &little,
            &output,
            &["--tile-size", "64", "--max-zoom", &zoom],
        );

        // A reader that shares no code with viGeo's writer reads it.
        let reader = pmtiles::PmTilesReader::new_with_path(&output).unwrap();
        let header = reader.get_header();
        assert_eq!((header.min_zoom, header.max_zoom), (lowest, max_zoom));
        assert_eq!(
            header.n_addressed_tiles().map(|tiles| tiles.get()),
            Some(up_to(&every, max_zoom).len() as u64)
        );
        // Every tile of the folder up to that zoom is in it, with the same
        // bytes, and none of those above it is.
        for &(z, x, y) in &addresses {
            let address = pmtiles::TileCoord::new(z, x, y).unwrap();
            let read = reader.get_tile(address).unwrap();
            let file = &every[&PathBuf::from(format!("{z}/{x}/{y}.png"))];
            let expected = (z <= max_zoom).then_some(file.as_slice());
            assert!(read.as_deref() == expected, "{z}/{x}/{y} up to {max_zoom}");
        }
    }
    assert!(
        files_in(&folder)
            .keys()
            .all(|file| file.extension().is_none_or(|ending| ending != "scratch"))
    );
}

#[test]
fn a_highest_zoom_that_is_the_top_one_changes_nothing() {
    let folder = folder("max-zoom-top");
    let little = chart(&folder, "little.tif", 1150, 380);
    for (without, with) in [("a", "b"), ("a.pmtiles", "b.pmtiles")] {
        let (without, with) = (folder.join(without), folder.join(with));
        let first = tile(&little, &without, &["--tile-size", "64"]);
        let top = zooms_in(&first).1.to_string();
        let second = tile(&little, &with, &["--tile-size", "64", "--max-zoom", &top]);
        // The summary is the same up to the time and the memory.
        let counted = |summary: &str| summary.split(" MB, ").next().unwrap().to_string();
        assert_eq!(counted(&first), counted(&second));
        if without.is_dir() {
            assert!(files_in(&without) == files_in(&with));
        } else {
            assert!(fs::read(&without).unwrap() == fs::read(&with).unwrap());
        }
    }
}

#[test]
fn up_to_a_highest_zoom_the_lines_printed_count_what_is_written() {
    let folder = folder("max-zoom-lines");
    // With tiles of 64 pixels some tiles of the top zoom are blank.
    let little = chart(&folder, "little.tif", 1150, 380);
    let files = [little.as_path()];
    let (all, zooms) = tile_files(&files, &folder.join("all"), &["--tile-size", "64"]);
    let (lowest, top) = zooms_in(&all);
    assert_eq!(zooms, (lowest..=top).rev().collect::<Vec<u8>>());
    assert!(number_before(&all, " empty and skipped") > 0.0, "{all}");

    let zoom = (top - 1).to_string();
    let options = ["--tile-size", "64", "--max-zoom", &zoom];
    let (some, zooms) = tile_files(&files, &folder.join("some"), &options);
    assert_eq!(zooms, (lowest..top).rev().collect::<Vec<u8>>());
    // The blank tiles are all of the top zoom, which is not written here.
    assert_eq!(number_before(&some, " empty and skipped"), 0.0, "{some}");
    assert!(number_before(&some, " MB, ") < number_before(&all, " MB, "));
}

#[test]
fn a_highest_zoom_that_is_not_one_of_the_runs_is_refused() {
    let folder = folder("max-zoom-refused");
    // Zooms 9 to 11 with the default tiles.
    let little = chart(&folder, "little.tif", 1150, 380);
    let east = chart_at(&folder, "east.tif", (500.0, 100.0), 1.0);
    let little = little.to_str().unwrap();
    for (zoom, why) in [
        (
            "12",
            "the full detail is at zoom 11: --max-zoom cannot be above it",
        ),
        ("8", "the lowest zoom is 9: --max-zoom cannot be below it"),
    ] {
        for name in ["out", "out.pmtiles"] {
            let output = folder.join(name);
            let run = vigeo(&["tile", little, output.to_str().unwrap(), "--max-zoom", zoom]);
            assert_eq!(run.status.code(), Some(1), "{zoom} {name}");
            assert!(run.stdout.is_empty());
            let said = String::from_utf8_lossy(&run.stderr);
            assert!(said.contains(why), "{said}");
            // It is refused before any tile is made: no folder, no file and
            // no scratch file is left.
            assert!(!said.contains("to try"), "{said}");
            assert!(!output.exists());
            assert!(!folder.join("out.pmtiles.scratch").exists());
        }
    }

    // With several charts the message names no file.
    let output = folder.join("out.pmtiles");
    let run = vigeo(&[
        "tile",
        little,
        east.to_str().unwrap(),
        output.to_str().unwrap(),
        "--max-zoom",
        "12",
    ]);
    assert_eq!(run.status.code(), Some(1));
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(
        said.contains("\nvigeo: the full detail is at zoom 11: --max-zoom cannot be above it\n"),
        "{said}"
    );
    assert!(!output.exists());

    // A value that cannot be read, none at all and two of them are not a run.
    for options in [
        &["--max-zoom", "-1"][..],
        &["--max-zoom", "nine"],
        &["--max-zoom", ""],
        &["--max-zoom"],
        &["--max-zoom", "10", "--max-zoom", "10"],
    ] {
        let mut arguments = vec!["tile", little, output.to_str().unwrap()];
        arguments.extend_from_slice(options);
        let run = vigeo(&arguments);
        assert_eq!(run.status.code(), Some(2), "{options:?}");
        assert!(String::from_utf8_lossy(&run.stderr).starts_with("Usage:"));
        assert!(!output.exists());
    }
}
