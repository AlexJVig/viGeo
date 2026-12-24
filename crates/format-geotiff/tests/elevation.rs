//! The reader against GDAL on the USGS 3DEP elevation files.
//!
//! `scripts/fetch-elevation.sh` fetches the files into `testdata/elevation/`.
//! `scripts/compare-elevation.sh` has GDAL write each file's samples, as raw
//! 32-bit floats, and its facts into `out/elevation/<name>/`, and then runs
//! these tests with the files' names in `VIGEO_ELEVATION`, with spaces between
//! them. Neither the files nor GDAL's side is in the repo, so these tests only
//! run on request:
//!
//!     scripts/fetch-elevation.sh
//!     scripts/compare-elevation.sh
//!
//! Without the variable each test says so and passes. With it, nothing is
//! passed over: anything that is missing is a failure.
//!
//! Samples are compared as their 32 bits, never as numbers, so that a zero of
//! the other sign, or another NaN, is a difference.

use std::collections::BTreeMap;
use std::env::VarError;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::str::FromStr;

use vigeo_core::{ColorInterp, DataType, RasterSource, Window};
use vigeo_format_geotiff::GeoTiffReader;

/// The lines of `gdal.txt`, one for each fact that GDAL gave.
const FACTS: [&str; 17] = [
    "width",
    "height",
    "bands",
    "type",
    "color",
    "block_x",
    "block_y",
    "nodata",
    "epsg",
    "semi_major",
    "inv_flattening",
    "gt0",
    "gt1",
    "gt2",
    "gt3",
    "gt4",
    "gt5",
];

/// The bytes of one sample.
const SAMPLE_BYTES: usize = 4;

/// The width and height of a tile in these files.
const TILE: u32 = 512;

/// The rows that are read at once when a file is read whole. It is no multiple
/// of a tile's height, so that the bands cut through tiles.
const BAND_ROWS: u32 = 700;

/// The windows that the generator makes for each file.
const GENERATED_WINDOWS: u32 = 200;

/// How many of the differing samples a failure writes out.
const SHOWN: usize = 5;

/// The names of the files to compare. There are none when `VIGEO_ELEVATION` is
/// not set, and then a line says so.
fn files_asked_for() -> Vec<String> {
    let value = match std::env::var("VIGEO_ELEVATION") {
        Ok(value) => value,
        Err(VarError::NotPresent) => {
            // Written to the error stream itself, because the test harness
            // keeps back what `println!` writes in a test that passes.
            let _ = writeln!(
                std::io::stderr(),
                "VIGEO_ELEVATION is not set, so no elevation file was compared: \
                 run scripts/compare-elevation.sh"
            );
            return Vec::new();
        }
        Err(error) => panic!("VIGEO_ELEVATION cannot be read: {error}"),
    };
    let names: Vec<String> = value.split_whitespace().map(str::to_string).collect();
    assert!(
        !names.is_empty(),
        "VIGEO_ELEVATION is set, but names no file: run scripts/compare-elevation.sh"
    );
    names
}

/// One elevation file: the reader on it, and what GDAL gave for it.
struct Elevation {
    name: String,
    reader: GeoTiffReader<File>,
    /// The lines of `gdal.txt`.
    facts: BTreeMap<String, String>,
    /// GDAL's samples, little-endian, row by row from the top.
    gdal: File,
    width: u32,
    height: u32,
}

impl Elevation {
    fn open(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let file = format!("testdata/elevation/{name}/USGS_1_{name}.tif");
        assert!(
            root.join(&file).is_file(),
            "{name}: {file} is missing: run scripts/fetch-elevation.sh, \
             then scripts/compare-elevation.sh"
        );
        let reader = GeoTiffReader::open(root.join(&file))
            .unwrap_or_else(|error| panic!("{name}: {file}: {error}"));

        let out = format!("out/elevation/{name}");
        let text =
            std::fs::read_to_string(root.join(&out).join("gdal.txt")).unwrap_or_else(|error| {
                panic!(
                    "{name}: {out}/gdal.txt cannot be read ({error}): \
                     run scripts/compare-elevation.sh"
                )
            });
        let facts: BTreeMap<String, String> = text
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(line, value)| (line.to_string(), value.to_string()))
            .collect();
        for line in FACTS {
            assert!(
                facts.contains_key(line),
                "{name}: {out}/gdal.txt has no line \"{line}\": run scripts/compare-elevation.sh"
            );
        }

        let gdal = File::open(root.join(&out).join("gdal.f32")).unwrap_or_else(|error| {
            panic!(
                "{name}: {out}/gdal.f32 cannot be read ({error}): run scripts/compare-elevation.sh"
            )
        });
        let mut elevation = Elevation {
            name: name.to_string(),
            reader,
            facts,
            gdal,
            width: 0,
            height: 0,
        };
        elevation.width = elevation.number("width");
        elevation.height = elevation.number("height");

        let found = elevation.gdal.metadata().unwrap().len();
        let needed = u64::from(elevation.width) * u64::from(elevation.height) * SAMPLE_BYTES as u64;
        assert_eq!(
            found, needed,
            "{name}: {out}/gdal.f32 does not hold one sample for each pixel: \
             run scripts/compare-elevation.sh"
        );
        assert_eq!(
            elevation.reader.size(),
            (elevation.width, elevation.height),
            "{name}: the width and height, the reader's and GDAL's"
        );
        elevation
    }

    /// GDAL's text for one fact.
    fn fact(&self, line: &str) -> &str {
        &self.facts[line]
    }

    /// One fact that is a number.
    fn number<T: FromStr>(&self, line: &str) -> T {
        let text = self.fact(line);
        text.parse().unwrap_or_else(|_| {
            panic!(
                "{}: gdal.txt's line \"{line}\" holds {text:?}, which is no such number",
                self.name
            )
        })
    }

    /// Reads one window with the reader and the same rectangle of GDAL's
    /// samples, and counts the samples whose bits differ.
    fn compare(&mut self, window: Window, found: &mut Differences) {
        let bytes = window.pixel_count() as usize * SAMPLE_BYTES;

        // Filled with junk first, so that a sample that the reader leaves
        // unwritten does not pass.
        let mut ours = vec![0xAB; bytes];
        self.reader
            .read_window(window, &mut ours)
            .unwrap_or_else(|error| panic!("{}: reading {window:?}: {error}", self.name));

        // GDAL's samples are read a row of the window at a time, so that
        // their file is never held whole.
        let mut theirs = vec![0; bytes];
        let row_bytes = window.x_size as usize * SAMPLE_BYTES;
        for (row, out) in (window.y_off..).zip(theirs.chunks_exact_mut(row_bytes)) {
            let at = u64::from(row) * u64::from(self.width) + u64::from(window.x_off);
            self.gdal
                .seek(SeekFrom::Start(at * SAMPLE_BYTES as u64))
                .and_then(|_| self.gdal.read_exact(out))
                .unwrap_or_else(|error| panic!("{}: reading gdal.f32: {error}", self.name));
        }

        let ours = ours.as_chunks::<SAMPLE_BYTES>().0;
        let theirs = theirs.as_chunks::<SAMPLE_BYTES>().0;
        for (index, (ours, theirs)) in (0u64..).zip(ours.iter().zip(theirs)) {
            // The reader gives a sample in the machine's byte order.
            let ours = u32::from_ne_bytes(*ours);
            let theirs = u32::from_le_bytes(*theirs);
            found.compared += 1;
            if ours != theirs {
                found.count += 1;
                if found.first.len() < SHOWN {
                    let column = u64::from(window.x_off) + index % u64::from(window.x_size);
                    let row = u64::from(window.y_off) + index / u64::from(window.x_size);
                    found.first.push(format!(
                        "column {column}, row {row}: the reader gives 0x{ours:08x}, \
                         GDAL 0x{theirs:08x}"
                    ));
                }
            }
        }
    }
}

/// The samples that were compared, and those of them that differ.
#[derive(Default)]
struct Differences {
    compared: u64,
    count: u64,
    /// The first few differences, written out.
    first: Vec<String>,
}

impl Differences {
    fn must_be_none(&self, what: &str) {
        assert!(
            self.count == 0,
            "{what}: {} of {} samples differ from GDAL's, the first:\n{}",
            self.count,
            self.compared,
            self.first.join("\n")
        );
    }
}

/// Windows where a reader of tiles can go wrong: across the lines where tiles
/// meet, at the image's edges, in the last tiles, which hold a part of the
/// image only, and larger than a tile.
fn fixed_windows(width: u32, height: u32) -> Vec<Window> {
    // The first column and the first row of the last tiles.
    let last_x = (width - 1) / TILE * TILE;
    let last_y = (height - 1) / TILE * TILE;
    let w = Window::new;
    let mut windows = vec![
        // The four corners: one pixel, and a few.
        w(0, 0, 1, 1),
        w(width - 1, 0, 1, 1),
        w(0, height - 1, 1, 1),
        w(width - 1, height - 1, 1, 1),
        w(0, 0, 20, 20),
        w(width - 20, 0, 20, 20),
        w(0, height - 20, 20, 20),
        w(width - 20, height - 20, 20, 20),
        // Whole rows: the first, the last, and one on each side of the first
        // line where tiles meet. Then whole columns, the same way.
        w(0, 0, width, 1),
        w(0, height - 1, width, 1),
        w(0, TILE - 1, width, 1),
        w(0, TILE, width, 1),
        w(0, 0, 1, height),
        w(width - 1, 0, 1, height),
        w(TILE - 1, 0, 1, height),
        w(TILE, 0, 1, height),
        // One pixel inside the image.
        w(1234, 2345, 1, 1),
        // Larger than a tile, and than two tiles.
        w(100, 200, 700, 600),
        w(TILE - 1, TILE - 1, TILE + 2, TILE + 2),
        w(300, 300, 1100, 1100),
        // The last tiles: the part of the image in the last one, the same
        // with one pixel before it, and the last row and the last column of
        // tiles, from one end of the image to the other.
        w(last_x, last_y, width - last_x, height - last_y),
        w(
            last_x - 1,
            last_y - 1,
            width - last_x + 1,
            height - last_y + 1,
        ),
        w(0, last_y - 1, width, height - last_y + 1),
        w(last_x - 1, 0, width - last_x + 1, height),
    ];
    // Two pixels square on every point where four tiles meet.
    for y in (TILE..height).step_by(TILE as usize) {
        for x in (TILE..width).step_by(TILE as usize) {
            windows.push(w(x - 1, y - 1, 2, 2));
        }
    }
    windows
}

/// Windows from a small generator with a fixed start, so that every run reads
/// the same ones. A side is one pixel, or up to 64, or up to a tile, or up to
/// two tiles, or more than two tiles. Each pair of those five, for the width
/// and the height, comes up equally often.
fn generated_windows(width: u32, height: u32) -> Vec<Window> {
    const SIDES: [(u32, u32); 5] = [(1, 1), (2, 64), (65, 512), (513, 1024), (1025, 1400)];
    let mut state = 0x5851_f42d_4c95_7f2du64;
    // A number from `low` to `high`, both included (xorshift).
    let mut between = move |low: u32, high: u32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        low + (state % u64::from(high - low + 1)) as u32
    };
    (0..GENERATED_WINDOWS)
        .map(|number| {
            let (low, high) = SIDES[(number % 5) as usize];
            let x_size = between(low, high);
            let (low, high) = SIDES[(number / 5 % 5) as usize];
            let y_size = between(low, high);
            let x_off = between(0, width - x_size);
            let y_off = between(0, height - y_size);
            Window::new(x_off, y_off, x_size, y_size)
        })
        .collect()
}

#[test]
#[ignore = "needs the elevation files: run scripts/compare-elevation.sh"]
fn every_sample_of_a_file_read_whole_is_gdals_bit_for_bit() {
    for name in files_asked_for() {
        let mut file = Elevation::open(&name);
        let mut found = Differences::default();
        for top in (0..file.height).step_by(BAND_ROWS as usize) {
            let rows = BAND_ROWS.min(file.height - top);
            file.compare(Window::new(0, top, file.width, rows), &mut found);
        }
        found.must_be_none(&name);
        println!("{name}: {} samples read whole are GDAL's", found.compared);
    }
}

#[test]
#[ignore = "needs the elevation files: run scripts/compare-elevation.sh"]
fn windows_across_the_tiles_of_a_file_are_gdals_bit_for_bit() {
    for name in files_asked_for() {
        let mut file = Elevation::open(&name);
        let mut windows = fixed_windows(file.width, file.height);
        windows.extend(generated_windows(file.width, file.height));
        let mut compared = 0;
        for &window in &windows {
            let mut found = Differences::default();
            file.compare(window, &mut found);
            found.must_be_none(&format!("{name}: {window:?}"));
            compared += found.compared;
        }
        println!(
            "{name}: {} windows with {compared} samples are GDAL's",
            windows.len()
        );
    }
}

#[test]
#[ignore = "needs the elevation files: run scripts/compare-elevation.sh"]
fn a_files_size_position_no_data_value_and_system_are_gdals() {
    for name in files_asked_for() {
        // Opening holds the width and height against GDAL's.
        let file = Elevation::open(&name);
        let reader = &file.reader;

        assert_eq!(reader.data_type(), DataType::Float32, "{name}: type");
        assert_eq!(
            reader.data_type().gdal_name(),
            file.fact("type"),
            "{name}: type"
        );
        assert_eq!(reader.color_interp(), ColorInterp::Gray, "{name}: color");
        assert_eq!(
            reader.color_interp().gdal_name(),
            file.fact("color"),
            "{name}: color"
        );
        assert_eq!(reader.band_count(), file.number("bands"), "{name}: bands");
        assert_eq!(
            reader.block_size(),
            (file.number("block_x"), file.number("block_y")),
            "{name}: block"
        );
        assert_eq!(
            reader.no_data_value(),
            Some(file.number::<f64>("nodata")),
            "{name}: \"no data\" value"
        );

        let crs = reader
            .crs()
            .unwrap_or_else(|| panic!("{name}: the reader gives no system"));
        assert_eq!(crs.projection, None, "{name}: projection");
        assert_eq!(
            crs.geographic.epsg,
            Some(file.number("epsg")),
            "{name}: EPSG code"
        );
        let ellipsoid = crs.geographic.ellipsoid;
        assert_eq!(
            ellipsoid.semi_major,
            file.number::<f64>("semi_major"),
            "{name}: semi-major axis"
        );
        // GDAL prints the inverse flattening with 15 significant digits, which
        // need not give back the same f64. So the two are held against each
        // other at the digits that GDAL gives.
        let theirs = file.fact("inv_flattening");
        let decimals = theirs.split_once('.').map_or(0, |(_, after)| after.len());
        assert_eq!(
            format!("{:.decimals$}", ellipsoid.inv_flattening),
            theirs,
            "{name}: inverse flattening"
        );

        // GDAL's six numbers, gt0 to gt5, in GDAL's order.
        let transform = reader
            .geo_transform()
            .unwrap_or_else(|| panic!("{name}: the reader gives no geotransform"));
        let ours = [
            transform.xorig,
            transform.xscale,
            transform.xrot,
            transform.yorig,
            transform.yrot,
            transform.yscale,
        ];
        for (number, ours) in ours.into_iter().enumerate() {
            let line = format!("gt{number}");
            let theirs: f64 = file.number(&line);
            assert!(
                ours.to_bits() == theirs.to_bits(),
                "{name}: {line} of the geotransform: the reader gives {ours:e} (0x{:016x}), \
                 GDAL {theirs:e} (0x{:016x})",
                ours.to_bits(),
                theirs.to_bits()
            );
        }
    }
}
