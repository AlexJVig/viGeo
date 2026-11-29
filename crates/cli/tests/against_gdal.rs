//! viGeo against GDAL, on the real Washington sectional.
//!
//! Three comparisons with GDAL 3.13.3 and one with viGeo's own earlier
//! output. `docs/comparison.md` says how both sides are set up and where
//! the thresholds come from.
//!
//! 1. Position. A grid of positions on the web map grid must land on the
//!    same place in the chart as GDAL puts them, to a small fraction of a
//!    pixel. GDAL's answers are in `reference/washington-ed99.positions.txt`,
//!    made by `scripts/gdal-positions.sh`.
//! 2. Structure. viGeo's PMTiles file and GDAL's folder must hold the same
//!    set of tiles.
//! 3. Pixels. Each tile's decoded pixels must be the same as GDAL's.
//! 4. Snapshot. Each tile's bytes, and the PMTiles file as a whole, must be
//!    the ones in `reference/washington-ed99.tiles.txt`, so that any change
//!    in viGeo's output is noticed.
//!
//! viGeo's tiles are read out of the PMTiles file that `vigeo tile` writes,
//! through the `pmtiles` crate, which shares no code with viGeo's writer.
//!
//! The comparisons are themselves checked: with viGeo's side moved by one
//! pixel, the position and the pixel comparison must both fail.
//!
//! The chart and the tiles are not in the repo, so these tests only run on
//! request. This makes both tile sets and then runs them:
//!
//!     scripts/compare.sh
//!
//! After a change in viGeo's output that is meant, the snapshot is remade
//! with:
//!
//!     VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use pmtiles::PmTilesReader;
use vigeo_core::{GeoTransform, RasterSource};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_warp::{Target, source_positions};

use common::{chart, repo};

/// The farthest viGeo's position for a point may lie from GDAL's, in chart
/// pixels: a millionth of a pixel, which is 0.04 mm on the ground. The first
/// run measured 2.6e-10.
const POSITION_TOLERANCE: f64 = 1e-6;

/// The number of tile pixels that may differ from GDAL's, over all tiles.
/// The first run measured none in 418,840,576.
const MAX_DIFFERENT_PIXELS: u64 = 0;

/// Whether a count of differing pixels is within the threshold. It says "at
/// most", so that it stays right if the threshold is ever raised above zero.
#[allow(clippy::absurd_extreme_comparisons)]
fn within_threshold(different: u64) -> bool {
    different <= MAX_DIFFERENT_PIXELS
}

/// The width and height of a tile, in pixels.
const TILE: usize = 256;

const GDAL_POSITIONS: &str = include_str!("reference/washington-ed99.positions.txt");

const SNAPSHOT: &str = "tests/reference/washington-ed99.tiles.txt";

// Position

/// GDAL's reference: the grid as a target window whose pixel centers are
/// the grid's positions, and the chart pixel and line GDAL gives for each.
fn gdal_positions() -> (Target, Vec<[f64; 2]>) {
    let grid: Vec<f64> = GDAL_POSITIONS
        .lines()
        .find_map(|line| line.strip_prefix("# grid "))
        .expect("the reference file has no grid line")
        .split(' ')
        .map(|number| number.parse().unwrap())
        .collect();
    let [x, y, step, columns, rows] = grid[..] else {
        panic!("the grid line does not have five numbers");
    };
    let target = Target {
        geo_transform: GeoTransform {
            xorig: x - step / 2.0,
            xscale: step,
            xrot: 0.0,
            yorig: y + step / 2.0,
            yrot: 0.0,
            yscale: -step,
        },
        width: columns as u32,
        height: rows as u32,
    };

    let mut answers = Vec::new();
    for (index, line) in GDAL_POSITIONS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .enumerate()
    {
        let numbers: Vec<f64> = line.split(' ').map(|n| n.parse().unwrap()).collect();
        let [at_x, at_y, pixel, line] = numbers[..] else {
            panic!("a position line does not have four numbers");
        };
        // The file's own positions must be the grid's, in the grid's order.
        let column = (index % target.width as usize) as f64;
        let row = (index / target.width as usize) as f64;
        assert_eq!((at_x, at_y), (x + column * step, y - row * step));
        answers.push([pixel, line]);
    }
    assert_eq!(answers.len(), (target.width * target.height) as usize);
    (target, answers)
}

/// The largest and the smallest distance, in chart pixels, between viGeo's
/// positions and GDAL's, and the map position where the largest one is.
fn position_distances(geo_transform: &GeoTransform) -> (f64, f64, (f64, f64)) {
    let reader = GeoTiffReader::open(chart()).unwrap();
    let chart_projection = projection_for(reader.crs().unwrap()).unwrap();
    let (target, gdal) = gdal_positions();
    let ours = source_positions(
        geo_transform,
        chart_projection.as_ref(),
        &WebMercator::new(),
        &target,
    )
    .unwrap();

    let (mut largest, mut smallest, mut at) = (0.0f64, f64::INFINITY, 0);
    for (index, (ours, gdal)) in ours.iter().zip(&gdal).enumerate() {
        let distance = (ours[0] - gdal[0]).hypot(ours[1] - gdal[1]);
        assert!(distance.is_finite(), "position {index} is not a number");
        if distance > largest {
            (largest, at) = (distance, index);
        }
        smallest = smallest.min(distance);
    }
    let column = (at % target.width as usize) as f64;
    let row = (at / target.width as usize) as f64;
    let place = target.geo_transform.apply(column + 0.5, row + 0.5);
    (largest, smallest, place)
}

fn chart_geo_transform() -> GeoTransform {
    GeoTiffReader::open(chart())
        .unwrap()
        .geo_transform()
        .unwrap()
}

#[test]
#[ignore = "needs the Washington chart: run scripts/compare.sh"]
fn positions_agree_with_gdal() {
    let (largest, _, place) = position_distances(&chart_geo_transform());
    println!(
        "positions: the farthest from GDAL's is {largest:.3e} of a chart pixel, at {} {}",
        place.0, place.1
    );
    assert!(
        largest <= POSITION_TOLERANCE,
        "{largest} of a pixel at {place:?}"
    );
}

#[test]
#[ignore = "needs the Washington chart: run scripts/compare.sh"]
fn a_one_pixel_offset_in_position_fails() {
    // The chart laid one pixel too far east.
    let geo_transform = chart_geo_transform();
    let moved = GeoTransform {
        xorig: geo_transform.xorig + geo_transform.xscale,
        ..geo_transform
    };
    let (_, smallest, _) = position_distances(&moved);
    println!("positions, one pixel off: the nearest to GDAL's is {smallest:.6} of a chart pixel");
    assert!(smallest > POSITION_TOLERANCE, "{smallest}");
}

// Tiles

/// A tile's zoom, column and row.
type Address = (u8, u32, u32);

/// GDAL's tiles, a folder.
fn gdal_folder() -> PathBuf {
    let folder = repo().join("out/compare/gdal");
    assert!(
        folder.is_dir(),
        "{} is missing: run scripts/compare.sh",
        folder.display()
    );
    folder
}

/// viGeo's tiles, one PMTiles file.
fn vigeo_path() -> PathBuf {
    let path = repo().join("out/compare/vigeo.pmtiles");
    assert!(
        path.is_file(),
        "{} is missing: run scripts/compare.sh",
        path.display()
    );
    path
}

/// viGeo's PMTiles file as the independent reader sees it.
struct VigeoFile {
    /// Every tile in the file.
    tiles: BTreeSet<Address>,
    /// The lowest and the highest zoom, from the file's header.
    zooms: (u8, u8),
    /// One tile's bytes.
    read: Box<dyn Fn(Address) -> Vec<u8>>,
}

/// The tile that holds a longitude and latitude, by the web map grid's usual
/// formulas.
fn tile_at(longitude: f64, latitude: f64, z: u8) -> (u32, u32) {
    let side = f64::from(1u32 << z);
    let latitude = latitude.to_radians();
    let x = (longitude + 180.0) / 360.0 * side;
    let y =
        (1.0 - (latitude.tan() + 1.0 / latitude.cos()).ln() / std::f64::consts::PI) / 2.0 * side;
    (
        x.floor().clamp(0.0, side - 1.0) as u32,
        y.floor().clamp(0.0, side - 1.0) as u32,
    )
}

fn vigeo_file() -> VigeoFile {
    let path = vigeo_path();
    let reader = PmTilesReader::new_with_path(&path).unwrap();
    let header = reader.get_header();
    assert_eq!(header.tile_type, pmtiles::TileType::Png);
    assert_eq!(header.tile_compression, pmtiles::Compression::None);
    let zooms = (header.min_zoom, header.max_zoom);
    let (west, north) = (header.min_longitude, header.max_latitude);
    let (east, south) = (header.max_longitude, header.min_latitude);

    // The reader cannot list a file's tiles. So every address inside the
    // bounds the file gives for itself is asked for, and one tile beyond
    // them on every side.
    let mut tiles = BTreeSet::new();
    for z in zooms.0..=zooms.1 {
        let last = (1u32 << z) - 1;
        let (x0, y0) = tile_at(west, north, z);
        let (x1, y1) = tile_at(east, south, z);
        for x in x0.saturating_sub(1)..=(x1 + 1).min(last) {
            for y in y0.saturating_sub(1)..=(y1 + 1).min(last) {
                let address = pmtiles::TileCoord::new(z, x, y).unwrap();
                if reader.get_tile(address).unwrap().is_some() {
                    tiles.insert((z, x, y));
                }
            }
        }
    }
    // The file's own count of its tiles, at byte 72 of its header, shows
    // that none lies outside the area that was searched.
    let mut start = [0u8; 80];
    fs::File::open(&path)
        .unwrap()
        .read_exact(&mut start)
        .unwrap();
    let counted = u64::from_le_bytes(start[72..80].try_into().unwrap());
    assert_eq!(
        tiles.len() as u64,
        counted,
        "the file counts {counted} tiles, and {} were found inside its bounds",
        tiles.len()
    );

    VigeoFile {
        tiles,
        zooms,
        read: Box::new(move |(z, x, y)| {
            let address = pmtiles::TileCoord::new(z, x, y).unwrap();
            let tile = reader.get_tile(address).unwrap();
            tile.expect("a tile that was found before").to_vec()
        }),
    }
}

/// Every tile in a folder laid out as `zoom/column/row.png`. Anything else
/// in the folder is refused, so that a stray file cannot hide.
fn tiles_in(folder: &Path) -> BTreeMap<Address, PathBuf> {
    fn entries(folder: &Path) -> Vec<(String, PathBuf)> {
        fs::read_dir(folder)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name().into_string().unwrap(), entry.path())
            })
            .collect()
    }
    fn number<T: std::str::FromStr>(name: &str, path: &Path) -> T {
        name.parse()
            .unwrap_or_else(|_| panic!("{} is not part of a tile set", path.display()))
    }

    let mut tiles = BTreeMap::new();
    for (zoom, zoom_folder) in entries(folder) {
        let z: u8 = number(&zoom, &zoom_folder);
        for (column, column_folder) in entries(&zoom_folder) {
            let x: u32 = number(&column, &column_folder);
            for (row, file) in entries(&column_folder) {
                let y: u32 = number(row.strip_suffix(".png").unwrap_or(""), &file);
                tiles.insert((z, x, y), file);
            }
        }
    }
    tiles
}

/// A tile's pixels as red, green, blue and alpha. GDAL leaves the alpha out
/// of a tile that the chart fills.
fn decode(file: &[u8], what: &str) -> Vec<u8> {
    let decoder = png::Decoder::new(std::io::Cursor::new(file));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "{what}");
    assert_eq!(
        (info.width as usize, info.height as usize),
        (TILE, TILE),
        "{what}"
    );
    match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[red, green, blue]| [red, green, blue, 255])
            .collect(),
        other => panic!("{what} is {other:?}, not full color"),
    }
}

/// Two pixels are the same when both are transparent or all four values
/// agree.
fn same(a: &[u8], b: &[u8]) -> bool {
    (a[3] == 0 && b[3] == 0) || a == b
}

#[derive(Clone, Copy, Default)]
struct Count {
    compared: u64,
    different: u64,
}

impl Count {
    fn add(&mut self, a: &[u8], b: &[u8]) {
        self.compared += 1;
        self.different += u64::from(!same(a, b));
    }

    fn share(&self) -> f64 {
        100.0 * self.different as f64 / self.compared as f64
    }
}

/// viGeo's tiles against GDAL's.
struct Comparison {
    /// The lowest and the highest zoom on each side.
    vigeo_zooms: (u8, u8),
    gdal_zooms: (u8, u8),
    only_vigeo: Vec<Address>,
    only_gdal: Vec<Address>,
    /// The tiles both have, and their pixels as they are.
    shared: usize,
    as_they_are: Count,
    /// Of the differing pixels, those where one side has chart and the
    /// other has none.
    chart_on_one_side: u64,
    /// The tiles with differing pixels, and how many each has.
    tiles_that_differ: Vec<(Address, u64)>,
    /// The same pixels with viGeo's tiles moved one pixel east, and one
    /// pixel south.
    moved_east: Count,
    moved_south: Count,
}

/// Made once, for all the tests that need it: it reads every tile of both
/// sets.
static COMPARISON: LazyLock<Comparison> = LazyLock::new(|| {
    let vigeo = vigeo_file();
    let gdal = tiles_in(&gdal_folder());
    let gdal_zoom = |pick: fn(u8, u8) -> u8| gdal.keys().map(|tile| tile.0).reduce(pick).unwrap();
    let mut comparison = Comparison {
        vigeo_zooms: vigeo.zooms,
        gdal_zooms: (gdal_zoom(u8::min), gdal_zoom(u8::max)),
        only_vigeo: vigeo
            .tiles
            .iter()
            .filter(|tile| !gdal.contains_key(tile))
            .copied()
            .collect(),
        only_gdal: gdal
            .keys()
            .filter(|tile| !vigeo.tiles.contains(tile))
            .copied()
            .collect(),
        shared: 0,
        as_they_are: Count::default(),
        chart_on_one_side: 0,
        tiles_that_differ: Vec::new(),
        moved_east: Count::default(),
        moved_south: Count::default(),
    };

    for &tile in &vigeo.tiles {
        let Some(theirs_file) = gdal.get(&tile) else {
            continue;
        };
        comparison.shared += 1;
        let ours = decode(&(vigeo.read)(tile), &format!("viGeo's {}", name(tile)));
        let theirs = decode(
            &fs::read(theirs_file).unwrap(),
            &theirs_file.display().to_string(),
        );
        let pixel = |pixels: &[u8], x: usize, y: usize| {
            let at = (y * TILE + x) * 4;
            [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
        };
        let before = comparison.as_they_are.different;
        for y in 0..TILE {
            for x in 0..TILE {
                let theirs_here = pixel(&theirs, x, y);
                let ours_here = pixel(&ours, x, y);
                comparison.as_they_are.add(&ours_here, &theirs_here);
                if !same(&ours_here, &theirs_here) && (ours_here[3] == 0 || theirs_here[3] == 0) {
                    comparison.chart_on_one_side += 1;
                }
                // Moved east, a pixel shows what was one place to its west.
                if x > 0 {
                    comparison
                        .moved_east
                        .add(&pixel(&ours, x - 1, y), &theirs_here);
                }
                if y > 0 {
                    comparison
                        .moved_south
                        .add(&pixel(&ours, x, y - 1), &theirs_here);
                }
            }
        }
        let different = comparison.as_they_are.different - before;
        if different > 0 {
            comparison.tiles_that_differ.push((tile, different));
        }
    }
    comparison
});

fn name((z, x, y): Address) -> String {
    format!("{z}/{x}/{y}")
}

fn names(tiles: &[Address]) -> String {
    let shown: Vec<String> = tiles.iter().take(8).map(|&tile| name(tile)).collect();
    format!("{} ({})", tiles.len(), shown.join(", "))
}

#[test]
#[ignore = "needs both tile sets: run scripts/compare.sh"]
fn the_same_tiles_as_gdal() {
    let comparison = &*COMPARISON;
    println!(
        "structure: {} tiles on both sides, zoom {} to {}",
        comparison.shared, comparison.vigeo_zooms.0, comparison.vigeo_zooms.1
    );
    assert!(comparison.shared > 0, "there are no tiles to compare");
    assert_eq!(comparison.vigeo_zooms, comparison.gdal_zooms);
    assert!(
        comparison.only_vigeo.is_empty() && comparison.only_gdal.is_empty(),
        "only viGeo has {}, only GDAL has {}",
        names(&comparison.only_vigeo),
        names(&comparison.only_gdal)
    );
}

#[test]
#[ignore = "needs both tile sets: run scripts/compare.sh"]
fn the_same_pixels_as_gdal() {
    let comparison = &*COMPARISON;
    let count = comparison.as_they_are;
    println!(
        "pixels: {} of {} differ from GDAL's, in {} tiles; {} of them have chart on one side only",
        count.different,
        count.compared,
        comparison.tiles_that_differ.len(),
        comparison.chart_on_one_side
    );
    let mut worst = comparison.tiles_that_differ.clone();
    worst.sort_by_key(|&(_, different)| std::cmp::Reverse(different));
    for (tile, different) in worst.iter().take(8) {
        println!("  {}: {different}", name(*tile));
    }
    assert!(count.compared > 0, "there are no pixels to compare");
    assert!(
        within_threshold(count.different),
        "{} pixels differ, and {MAX_DIFFERENT_PIXELS} may",
        count.different
    );
}

#[test]
#[ignore = "needs both tile sets: run scripts/compare.sh"]
fn a_one_pixel_offset_in_the_tiles_fails() {
    let comparison = &*COMPARISON;
    for (direction, count) in [
        ("east", comparison.moved_east),
        ("south", comparison.moved_south),
    ] {
        println!(
            "pixels, one pixel {direction}: {} of {} differ from GDAL's, {:.1} percent",
            count.different,
            count.compared,
            count.share()
        );
        assert!(
            !within_threshold(count.different),
            "moved one pixel {direction}, the comparison still passes"
        );
    }
}

// Snapshot

/// FNV-1a, 64 bits: enough to notice a changed file. `hash` is the sum so
/// far, so that a large file can be taken piece by piece.
fn checksum_more(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

const CHECKSUM_START: u64 = 0xcbf2_9ce4_8422_2325;

fn checksum(bytes: &[u8]) -> u64 {
    checksum_more(CHECKSUM_START, bytes)
}

/// The length and the checksum of a whole file, read a piece at a time.
fn file_checksum(path: &Path) -> (u64, u64) {
    let mut file = fs::File::open(path).unwrap();
    let mut piece = vec![0u8; 1 << 20];
    let (mut length, mut hash) = (0u64, CHECKSUM_START);
    loop {
        let read = file.read(&mut piece).unwrap();
        if read == 0 {
            return (length, hash);
        }
        length += read as u64;
        hash = checksum_more(hash, &piece[..read]);
    }
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_same_tiles_as_the_snapshot() {
    let vigeo = vigeo_file();
    let mut now: BTreeMap<String, String> = vigeo
        .tiles
        .iter()
        .map(|&tile| {
            let sum = checksum(&(vigeo.read)(tile));
            (name(tile), format!("{sum:016x}"))
        })
        .collect();
    let tiles = now.len();
    let (length, sum) = file_checksum(&vigeo_path());
    now.insert("file".to_string(), format!("{length} {sum:016x}"));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT);

    if std::env::var_os("VIGEO_REMAKE_SNAPSHOT").is_some() {
        let mut text = String::from(
            "# viGeo's tiles for the Washington sectional, edition 99, as \"vigeo tile\"\n\
             # writes them with its defaults. One line per tile: zoom/column/row, then a\n\
             # checksum of the tile's PNG bytes (FNV-1a, 64 bits). The last line is for\n\
             # the PMTiles file as a whole: its length in bytes, then its checksum.\n\
             # Remade with: VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh\n",
        );
        for (tile, sum) in &now {
            writeln!(text, "{tile} {sum}").unwrap();
        }
        fs::write(&path, text).unwrap();
        println!("snapshot: remade with {tiles} tiles and the file");
        return;
    }

    let saved = fs::read_to_string(&path).unwrap();
    let saved: BTreeMap<String, String> = saved
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (tile, sum) = line.split_once(' ').unwrap();
            (tile.to_string(), sum.to_string())
        })
        .collect();

    let list = |tiles: Vec<&String>| {
        let shown: Vec<&str> = tiles.iter().take(8).map(|tile| tile.as_str()).collect();
        format!("{} ({})", tiles.len(), shown.join(", "))
    };
    let added: Vec<&String> = now.keys().filter(|t| !saved.contains_key(*t)).collect();
    let gone: Vec<&String> = saved.keys().filter(|t| !now.contains_key(*t)).collect();
    let changed: Vec<&String> = now
        .iter()
        .filter(|(tile, sum)| saved.get(*tile).is_some_and(|saved| saved != *sum))
        .map(|(tile, _)| tile)
        .collect();
    println!("snapshot: {tiles} tiles and the file of {length} bytes");
    assert!(
        added.is_empty() && gone.is_empty() && changed.is_empty(),
        "against the snapshot: new {}, gone {}, changed {}",
        list(added),
        list(gone),
        list(changed)
    );
}
