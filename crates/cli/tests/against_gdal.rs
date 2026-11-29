//! viGeo against GDAL, on the real Washington sectional.
//!
//! Four comparisons with GDAL 3.13.3 and two with viGeo's own earlier
//! output. `docs/comparison.md` says how both sides are set up and where
//! the thresholds come from.
//!
//! 1. Position. A grid of positions on the web map grid must land on the
//!    same place in the chart as GDAL puts them, to a small fraction of a
//!    pixel. GDAL's answers are in `reference/washington-ed99.positions.txt`,
//!    made by `scripts/gdal-positions.sh`.
//! 2. Structure. viGeo's PMTiles file and GDAL's folder must hold the same
//!    set of tiles, at every zoom.
//! 3. Pixels. At the highest zoom each tile's decoded pixels must be the
//!    same as GDAL's. At each lower zoom a value may lie above GDAL's by one
//!    for every zoom below the highest, and nothing else may differ.
//! 4. Averaging. GDAL's tiles of each lower zoom must be what viGeo's
//!    averaging makes of GDAL's own tiles of the zoom above, but for means
//!    that end in exactly one half, which GDAL sometimes takes down.
//! 5. Snapshot. Each tile's bytes, and the PMTiles file as a whole, must be
//!    the ones in `reference/washington-ed99.tiles.txt`, so that any change
//!    in viGeo's output is noticed.
//! 6. Pictures. The pictures of three zooms in `docs/zoom-levels/` must be
//!    what the tiles show now.
//!
//! viGeo's tiles are read out of the PMTiles file that `vigeo tile` writes,
//! through the `pmtiles` crate, which shares no code with viGeo's writer.
//!
//! The comparisons are themselves checked: with viGeo's side moved by one
//! pixel, the position comparison must fail, and the pixel comparison must
//! fail at every zoom.
//!
//! The chart and the tiles are not in the repo, so these tests only run on
//! request. This makes both tile sets and then runs them:
//!
//!     scripts/compare.sh
//!
//! After a change in viGeo's output that is meant, the snapshot and the
//! pictures are remade with:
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
use vigeo_warp::{Target, average_half_rgba8, source_positions};

use common::{chart, repo};

/// The farthest viGeo's position for a point may lie from GDAL's, in chart
/// pixels: a millionth of a pixel, which is 0.04 mm on the ground. The first
/// run measured 2.6e-10.
const POSITION_TOLERANCE: f64 = 1e-6;

/// The number of tile pixels that may differ from GDAL's at the highest
/// zoom, the one cut from the chart. The first run measured none in
/// 418,840,576.
const MAX_DIFFERENT_PIXELS: u64 = 0;

/// How far one of a pixel's values may lie above GDAL's at a lower zoom, for
/// each zoom below the highest: 1 at the first, 2 at the second, and so on.
/// GDAL takes some means that end in exactly one half down where viGeo takes
/// them up, and a zoom made from tiles that differ by so much can differ by
/// one more. Nothing else may differ: no value may be lower than GDAL's, and
/// no alpha value may differ at all. The first run measured 1 at zoom 11 and
/// 2 at each zoom from 10 down to 5.
const MAX_VALUE_DIFFERENCE_PER_ZOOM: u8 = 1;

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

/// One zoom's pixels against GDAL's.
#[derive(Clone, Copy, Default)]
struct ZoomCount {
    tiles: u64,
    compared: u64,
    different: u64,
    /// Of the differing pixels, those where one side has chart and the
    /// other has none.
    chart_on_one_side: u64,
    /// The largest difference in any one of a pixel's four values.
    largest: u8,
    /// Of the differing pixels' values: how many are higher in viGeo's
    /// tile, how many lower, and how many of either are alpha values.
    higher: u64,
    lower: u64,
    alpha: u64,
}

impl ZoomCount {
    fn add(&mut self, ours: &[u8; 4], theirs: &[u8; 4]) {
        self.compared += 1;
        if same(ours, theirs) {
            return;
        }
        self.different += 1;
        self.chart_on_one_side += u64::from(ours[3] == 0 || theirs[3] == 0);
        for (band, (ours, theirs)) in ours.iter().zip(theirs).enumerate() {
            self.largest = self.largest.max(ours.abs_diff(*theirs));
            self.higher += u64::from(ours > theirs);
            self.lower += u64::from(ours < theirs);
            self.alpha += u64::from(band == 3 && ours != theirs);
        }
    }

    fn share(&self) -> f64 {
        100.0 * self.different as f64 / self.compared as f64
    }

    /// Whether this zoom is within the thresholds, and if not, why not.
    /// `top` is the highest zoom, the one with full detail.
    fn verdict(&self, z: u8, top: u8) -> Result<(), String> {
        if self.compared == 0 {
            return Err("there are no pixels to compare".to_string());
        }
        if z == top {
            return match within_threshold(self.different) {
                true => Ok(()),
                false => Err(format!(
                    "{} pixels differ, and {MAX_DIFFERENT_PIXELS} may",
                    self.different
                )),
            };
        }
        let allowed = (top - z).saturating_mul(MAX_VALUE_DIFFERENCE_PER_ZOOM);
        if self.chart_on_one_side > 0 {
            return Err(format!(
                "{} pixels have chart on one side only",
                self.chart_on_one_side
            ));
        }
        if self.alpha > 0 {
            return Err(format!("{} alpha values differ", self.alpha));
        }
        if self.lower > 0 {
            return Err(format!("{} values are lower than GDAL's", self.lower));
        }
        if self.largest > allowed {
            return Err(format!(
                "a value differs by {}, and {allowed} is allowed",
                self.largest
            ));
        }
        Ok(())
    }
}

/// viGeo's tiles against GDAL's.
struct Comparison {
    /// The lowest and the highest zoom on each side.
    vigeo_zooms: (u8, u8),
    gdal_zooms: (u8, u8),
    only_vigeo: Vec<Address>,
    only_gdal: Vec<Address>,
    /// The tiles both have, and their pixels as they are, zoom by zoom.
    shared: usize,
    as_they_are: BTreeMap<u8, ZoomCount>,
    /// The tiles with differing pixels, and how many each has.
    tiles_that_differ: Vec<(Address, u64)>,
    /// The same pixels with viGeo's tiles moved one pixel east, and one
    /// pixel south.
    moved_east: BTreeMap<u8, ZoomCount>,
    moved_south: BTreeMap<u8, ZoomCount>,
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
        as_they_are: BTreeMap::new(),
        tiles_that_differ: Vec::new(),
        moved_east: BTreeMap::new(),
        moved_south: BTreeMap::new(),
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
        let as_they_are = comparison.as_they_are.entry(tile.0).or_default();
        let moved_east = comparison.moved_east.entry(tile.0).or_default();
        let moved_south = comparison.moved_south.entry(tile.0).or_default();
        as_they_are.tiles += 1;
        let before = as_they_are.different;
        for y in 0..TILE {
            for x in 0..TILE {
                let theirs_here = pixel(&theirs, x, y);
                as_they_are.add(&pixel(&ours, x, y), &theirs_here);
                // Moved east, a pixel shows what was one place to its west.
                if x > 0 {
                    moved_east.add(&pixel(&ours, x - 1, y), &theirs_here);
                }
                if y > 0 {
                    moved_south.add(&pixel(&ours, x, y - 1), &theirs_here);
                }
            }
        }
        let different = as_they_are.different - before;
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
    let top = comparison.vigeo_zooms.1;
    let all =
        |pick: fn(&ZoomCount) -> u64| -> u64 { comparison.as_they_are.values().map(pick).sum() };
    println!(
        "pixels: {} of {} differ from GDAL's, in {} tiles; {} of them have chart on one side only",
        all(|zoom| zoom.different),
        all(|zoom| zoom.compared),
        comparison.tiles_that_differ.len(),
        all(|zoom| zoom.chart_on_one_side)
    );
    for (z, zoom) in comparison.as_they_are.iter().rev() {
        println!(
            "  zoom {z}: {} tiles, {} of {} pixels differ, {:.4} percent, by at most {}; \
             values higher than GDAL's {}, lower {}, alpha values {}",
            zoom.tiles,
            zoom.different,
            zoom.compared,
            zoom.share(),
            zoom.largest,
            zoom.higher,
            zoom.lower,
            zoom.alpha
        );
    }
    let mut worst = comparison.tiles_that_differ.clone();
    worst.sort_by_key(|&(_, different)| std::cmp::Reverse(different));
    for (tile, different) in worst.iter().take(8) {
        println!("  {}: {different}", name(*tile));
    }
    assert!(comparison.as_they_are.contains_key(&top));
    for (z, zoom) in &comparison.as_they_are {
        if let Err(why) = zoom.verdict(*z, top) {
            panic!("zoom {z}: {why}");
        }
    }
}

#[test]
#[ignore = "needs both tile sets: run scripts/compare.sh"]
fn a_one_pixel_offset_in_the_tiles_fails() {
    let comparison = &*COMPARISON;
    let top = comparison.vigeo_zooms.1;
    for (direction, moved) in [
        ("east", &comparison.moved_east),
        ("south", &comparison.moved_south),
    ] {
        assert_eq!(moved.len(), comparison.as_they_are.len());
        // Every zoom must fail on its own, by its own thresholds.
        for (z, zoom) in moved.iter().rev() {
            println!(
                "pixels, one pixel {direction}, zoom {z}: {} of {} differ from GDAL's, {:.1} percent",
                zoom.different,
                zoom.compared,
                zoom.share()
            );
            assert!(
                zoom.verdict(*z, top).is_err(),
                "moved one pixel {direction}, zoom {z} still passes"
            );
        }
    }
}

// The lower zooms

/// GDAL's tiles of one lower zoom against viGeo's averaging of GDAL's own
/// tiles of the zoom above.
#[derive(Clone, Copy, Default)]
struct AverageCount {
    tiles: u64,
    /// Color values whose exact mean ends in one half, in tiles that GDAL
    /// averages in floating point: those with transparent pixels in or
    /// beside them.
    halves: u64,
    /// Of those, the ones GDAL has one lower than viGeo's averaging.
    halves_lower: u64,
    /// Every other difference. None is expected.
    other: u64,
}

/// Four tiles of the zoom above laid two by two, as red, green, blue and
/// alpha. A tile GDAL did not write is transparent.
fn gdal_mosaic(gdal: &BTreeMap<Address, PathBuf>, (z, x, y): Address) -> Vec<u8> {
    let mut mosaic = vec![0u8; 4 * TILE * TILE * 4];
    for (slot, child) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        let Some(file) = gdal.get(&(z + 1, 2 * x + child.0, 2 * y + child.1)) else {
            continue;
        };
        let pixels = decode(&fs::read(file).unwrap(), &file.display().to_string());
        let (column, line) = (slot % 2, slot / 2);
        for row in 0..TILE {
            let to = ((line * TILE + row) * 2 * TILE + column * TILE) * 4;
            mosaic[to..to + TILE * 4].copy_from_slice(&pixels[row * TILE * 4..][..TILE * 4]);
        }
    }
    mosaic
}

#[test]
#[ignore = "needs GDAL's tiles: run scripts/compare.sh"]
fn gdals_lower_zooms_are_vigeos_average_of_the_zoom_above() {
    let gdal = tiles_in(&gdal_folder());
    let top = gdal.keys().map(|tile| tile.0).max().unwrap();
    let mut by_zoom: BTreeMap<u8, AverageCount> = BTreeMap::new();

    // Every tile that has a tile above it in GDAL's set, whether or not
    // GDAL wrote it.
    let parents: BTreeSet<Address> = gdal
        .keys()
        .filter(|tile| tile.0 > 0)
        .map(|&(z, x, y)| (z - 1, x / 2, y / 2))
        .collect();
    let lowest = gdal.keys().map(|tile| tile.0).min().unwrap();
    let mut ours = vec![0u8; TILE * TILE * 4];
    for &tile in parents.iter().filter(|tile| tile.0 >= lowest) {
        let mosaic = gdal_mosaic(&gdal, tile);
        average_half_rgba8(&mosaic, TILE, TILE, &mut ours);
        let blank = ours.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0);
        // The same tiles are written: all but the ones with nothing in them.
        assert_eq!(
            gdal.contains_key(&tile),
            !blank,
            "{}: GDAL and viGeo's averaging disagree on whether it is blank",
            name(tile)
        );
        let Some(file) = gdal.get(&tile) else {
            continue;
        };
        let theirs = decode(&fs::read(file).unwrap(), &file.display().to_string());
        let count = by_zoom.entry(tile.0).or_default();
        count.tiles += 1;

        for line in 0..TILE {
            for pixel in 0..TILE {
                let at = (line * TILE + pixel) * 4;
                let (ours, theirs) = (&ours[at..at + 4], &theirs[at..at + 4]);
                // The four pixels this one is the mean of.
                let block = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                    let from = ((2 * line + dy) * 2 * TILE + 2 * pixel + dx) * 4;
                    &mosaic[from..from + 4]
                });
                let counted = block.iter().filter(|source| source[3] != 0).count() as u32;
                for band in 0..4 {
                    let sum: u32 = block
                        .iter()
                        .filter(|source| source[3] != 0)
                        .map(|source| u32::from(source[band]))
                        .sum();
                    let half = band < 3 && counted > 0 && 2 * (sum % counted) == counted;
                    if ours[band] == theirs[band] {
                        continue;
                    }
                    if half && theirs[band] + 1 == ours[band] {
                        count.halves_lower += 1;
                    } else {
                        count.other += 1;
                    }
                }
            }
        }
        // How many such halves this tile has, if GDAL can have taken any
        // of them down. A tile it averages in whole numbers never does.
        count.halves += halves_in(&mosaic);
    }

    for (z, count) in by_zoom.iter().rev() {
        println!(
            "averaging, zoom {z} from GDAL's zoom {}: {} tiles; of {} means ending in one half, \
             GDAL has {} one lower; other differences {}",
            z + 1,
            count.tiles,
            count.halves,
            count.halves_lower,
            count.other
        );
        assert_eq!(count.other, 0, "zoom {z}");
    }
    assert_eq!(
        by_zoom.keys().copied().collect::<Vec<u8>>(),
        (lowest..top).collect::<Vec<u8>>()
    );
}

/// The number of color values in a tile whose exact mean ends in one half,
/// counted only when the tile's four tiles above hold a transparent pixel.
fn halves_in(mosaic: &[u8]) -> u64 {
    if mosaic
        .as_chunks::<4>()
        .0
        .iter()
        .all(|pixel| pixel[3] == 255)
    {
        return 0;
    }
    let mut halves = 0;
    for line in 0..TILE {
        for pixel in 0..TILE {
            let block = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                let from = ((2 * line + dy) * 2 * TILE + 2 * pixel + dx) * 4;
                &mosaic[from..from + 4]
            });
            let counted = block.iter().filter(|source| source[3] != 0).count() as u32;
            for band in 0..3 {
                let sum: u32 = block
                    .iter()
                    .filter(|source| source[3] != 0)
                    .map(|source| u32::from(source[band]))
                    .sum();
                halves += u64::from(counted > 0 && 2 * (sum % counted) == counted);
            }
        }
    }
    halves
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

// Pictures

/// Where the pictures of the zoom levels are centered: Washington National
/// Airport, by its longitude and latitude.
const PICTURE_CENTER: (f64, f64) = (-77.037721, 38.851440);

/// The width and height of a picture, in pixels: two tiles.
const PICTURE: usize = 2 * TILE;

/// A square of the map at one zoom, cut out of viGeo's tiles as they are
/// and written as one PNG file.
fn picture(vigeo: &VigeoFile, z: u8) -> Vec<u8> {
    // The center's place on the zoom's grid of pixels, by the web map
    // grid's usual formulas.
    let side = f64::from(1u32 << z) * TILE as f64;
    let latitude = PICTURE_CENTER.1.to_radians();
    let x = (PICTURE_CENTER.0 + 180.0) / 360.0 * side;
    let y =
        (1.0 - (latitude.tan() + 1.0 / latitude.cos()).ln() / std::f64::consts::PI) / 2.0 * side;
    let (left, top) = (
        x.round() as usize - PICTURE / 2,
        y.round() as usize - PICTURE / 2,
    );

    let mut tiles: BTreeMap<(u32, u32), Vec<u8>> = BTreeMap::new();
    let mut pixels = vec![0u8; PICTURE * PICTURE * 4];
    for line in 0..PICTURE {
        for pixel in 0..PICTURE {
            let (at_x, at_y) = (left + pixel, top + line);
            let tile = ((at_x / TILE) as u32, (at_y / TILE) as u32);
            let decoded = tiles.entry(tile).or_insert_with(|| {
                let address = (z, tile.0, tile.1);
                assert!(vigeo.tiles.contains(&address), "{}", name(address));
                decode(
                    &(vigeo.read)(address),
                    &format!("viGeo's {}", name(address)),
                )
            });
            let from = ((at_y % TILE) * TILE + at_x % TILE) * 4;
            let to = (line * PICTURE + pixel) * 4;
            pixels[to..to + 4].copy_from_slice(&decoded[from..from + 4]);
        }
    }
    vigeo_format_png::encode_rgba8(PICTURE as u32, PICTURE as u32, &pixels).unwrap()
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_pictures_of_the_zoom_levels_show_the_tiles() {
    let vigeo = vigeo_file();
    let top = vigeo.zooms.1;
    let remake = std::env::var_os("VIGEO_REMAKE_SNAPSHOT").is_some();
    // Full detail, and one and two levels out.
    for z in [top, top - 1, top - 2] {
        let path = repo().join(format!("docs/zoom-levels/washington-zoom-{z}.png"));
        let now = picture(&vigeo, z);
        if remake {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &now).unwrap();
            println!("pictures: remade {} of {} bytes", path.display(), now.len());
            continue;
        }
        let saved = fs::read(&path).unwrap_or_else(|_| panic!("{} is missing", path.display()));
        println!("pictures: zoom {z}, {} bytes", now.len());
        assert!(
            saved == now,
            "{} no longer shows the tiles: remake the snapshot",
            path.display()
        );
    }
}
