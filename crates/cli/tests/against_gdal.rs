//! viGeo against GDAL, on a real chart of the sample set.
//!
//! The chart is the one `VIGEO_SAMPLE` names, or the Washington sectional.
//! `scripts/compare.sh <chart>` sets it. A few checks belong to the
//! Washington sectional alone and are passed over for another chart: the
//! pictures of its zoom levels and of its corner.
//!
//! `VIGEO_SAMPLE` may also name charts that are merged into one set of
//! tiles, as `washington+new-york`. The comparisons with GDAL's tiles, the
//! snapshot and the memory check are then made on the merged tiles, against
//! GDAL's own merging of the same charts. The checks of one chart's
//! positions and boundary are passed over, because each chart has them in a
//! run of its own, and three checks of the merging take their place. They
//! are at the end of this list.
//!
//! `VIGEO_EDITION` names another edition of the chart than the one the
//! saved references belong to: a folder in `testdata/`, such as `current`
//! for the edition the FAA serves now. `scripts/compare.sh` has GDAL make
//! its side fresh for it, the reference positions too. Every comparison
//! with GDAL is made, and the boundary, the sheet and the memory are
//! checked. The snapshot and the pictures are passed over: they are viGeo's
//! earlier output for the pinned edition. `scripts/cycle-chart.sh` runs it
//! so.
//!
//! `VIGEO_FAIL_ON_PURPOSE` holds viGeo's tiles against GDAL's one pixel too
//! far east, so that the pixel comparison fails. It is there to show that
//! a failed comparison blocks publishing.
//!
//! Four comparisons with GDAL 3.13.3, one with the chart's crop boundary,
//! one of the chart's file with the file that boundary was measured on, two
//! with viGeo's own earlier output, and one check of its memory.
//! `docs/comparison.md` says how both sides are set up and where the
//! thresholds come from.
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
//! 6. Pictures. The pictures of three zooms in `docs/zoom-levels/`, and of
//!    the cropped chart in `docs/cropping/`, must be what the tiles show
//!    now.
//! 7. Boundary. At the highest zoom, no pixel that shows chart may have its
//!    center outside the chart's crop boundary. GDAL's side is cropped to
//!    the same boundary, so comparisons 2 to 4 also cover the crop. And
//!    places measured on the sheet itself must be gone or still there: the
//!    legend, the margins, the blank paper along two edges and the inset's
//!    frame on one side, the chart right beside them on the other.
//!
//! viGeo's tiles are read out of the PMTiles file that `vigeo tile` writes,
//! through the `pmtiles` crate, which shares no code with viGeo's writer.
//!
//! 8. Sheet. The chart's file must have the size of the file its boundary
//!    was measured on, and its four corners must lie in the same places, to
//!    about a meter. A boundary is measured on one edition and used for the
//!    later ones, and both sides of every other comparison are cut at the
//!    same boundary. So this is the one check that can fail when the FAA
//!    has laid a sheet out anew. It cannot see an inset that has moved
//!    within a sheet of the same size and place.
//!
//! 9. Memory. The run that made viGeo's file, on the most threads the
//!    program takes by itself, must have stayed under the memory budget.
//!
//! 10. Merging, for merged charts only. At the highest zoom the merged
//!     tiles must be each chart's own tiles, the later chart's laid over
//!     the earlier one's. The tiles that show both charts are counted, and
//!     none of them may differ from GDAL's. And along the line where the
//!     charts meet, no pixel may be empty.
//!
//! The comparisons are themselves checked: with viGeo's side moved by one
//! pixel, the position comparison must fail, and the pixel comparison must
//! fail at every zoom. With the boundary moved by one pixel, the boundary
//! comparison must fail. With the file one pixel larger, or moved by one
//! pixel, the sheet check must fail. With the charts laid over one another
//! the other way, the merging comparison must fail.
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
use vigeo_faa_charts::Sheet;
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_warp::{Target, average_half_rgba8, lay_over_rgba8, source_positions};

use common::{Sample, compare_folder, other_edition, repo, sample, sample_chart, sample_named};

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

// Position

/// GDAL's reference: the grid as a target window whose pixel centers are
/// the grid's positions, and the chart pixel and line GDAL gives for each.
fn gdal_positions(positions: &str) -> (Target, Vec<[f64; 2]>) {
    let grid: Vec<f64> = positions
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
    for (index, line) in positions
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
    position_distances_on(&sample_chart(), &reference_positions(), geo_transform)
}

/// GDAL's reference positions for the sample chart: the saved ones, or for
/// another edition the ones `scripts/compare.sh` had GDAL make from that
/// edition's file.
fn reference_positions() -> String {
    if other_edition().is_none() {
        return sample().positions.to_string();
    }
    let path = compare_folder().join("positions.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is missing: run scripts/compare.sh", path.display()))
}

/// Whether the chart is of the edition the saved references belong to. A
/// check against viGeo's own earlier output is passed over for another
/// edition, which has none.
fn pinned_edition(check: &str) -> bool {
    match other_edition() {
        None => true,
        Some(edition) => {
            println!(
                "{check}: passed over for the edition in testdata/{edition}, which has no saved reference"
            );
            false
        }
    }
}

/// The same for any chart file and its reference positions.
fn position_distances_on(
    chart: &Path,
    positions: &str,
    geo_transform: &GeoTransform,
) -> (f64, f64, (f64, f64)) {
    let reader = GeoTiffReader::open(chart).unwrap();
    let chart_projection = projection_for(reader.crs().unwrap()).unwrap();
    let (target, gdal) = gdal_positions(positions);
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

/// Whether the sample is one chart. A check that belongs to a chart by
/// itself is passed over for charts that are merged: each of them has it in
/// a run of its own.
fn one_chart(check: &str) -> bool {
    let one = sample().parts.is_empty();
    if !one {
        println!("{check}: passed over for merged charts, each has it in a run of its own");
    }
    one
}

fn chart_geo_transform() -> GeoTransform {
    GeoTiffReader::open(sample_chart())
        .unwrap()
        .geo_transform()
        .unwrap()
}

#[test]
#[ignore = "needs the Washington chart: run scripts/compare.sh"]
fn positions_agree_with_gdal() {
    if !one_chart("positions") {
        return;
    }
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
    if !one_chart("positions, one pixel off") {
        return;
    }
    // The chart laid one pixel too far along its rows: east, for a chart
    // that does not lie turned.
    let geo_transform = chart_geo_transform();
    let moved = GeoTransform {
        xorig: geo_transform.xorig + geo_transform.xscale,
        yorig: geo_transform.yorig + geo_transform.yrot,
        ..geo_transform
    };
    let (_, smallest, _) = position_distances(&moved);
    println!("positions, one pixel off: the nearest to GDAL's is {smallest:.6} of a chart pixel");
    assert!(smallest > POSITION_TOLERANCE, "{smallest}");
}

/// Two inset charts that come in the Hawaiian sectional's zip, with GDAL's
/// reference positions for each. They are checked for their positions only.
/// The Samoan one is the only chart here south of the equator, and the
/// Mariana one the only chart in east longitudes.
const INSETS: [(&str, &str); 2] = [
    (
        "Samoan Islands Inset SEC.tif",
        include_str!("reference/samoan-islands-inset-ed99.positions.txt"),
    ),
    (
        "Mariana Islands Inset SEC.tif",
        include_str!("reference/mariana-islands-inset-ed99.positions.txt"),
    ),
];

#[test]
#[ignore = "needs the Hawaiian chart: run scripts/compare.sh hawaiian-islands"]
fn positions_on_two_inset_charts_agree_with_gdal() {
    if sample().name != "hawaiian-islands" {
        println!("positions: the inset charts come with the Hawaiian sectional only");
        return;
    }
    if !pinned_edition("positions on the inset charts") {
        return;
    }
    for (file, positions) in INSETS {
        let chart = common::file_of(sample(), file);
        let geo_transform = GeoTiffReader::open(&chart)
            .unwrap()
            .geo_transform()
            .unwrap();
        let (largest, _, place) = position_distances_on(&chart, positions, &geo_transform);
        println!(
            "positions, {file}: the farthest from GDAL's is {largest:.3e} of a chart pixel, at {} {}",
            place.0, place.1
        );
        assert!(
            largest <= POSITION_TOLERANCE,
            "{file}: {largest} of a pixel at {place:?}"
        );
        // And the check can fail: with the chart one pixel off, it does.
        let moved = GeoTransform {
            xorig: geo_transform.xorig + geo_transform.xscale,
            ..geo_transform
        };
        let (_, smallest, _) = position_distances_on(&chart, positions, &moved);
        assert!(smallest > POSITION_TOLERANCE, "{file}: {smallest}");
    }
}

// Tiles

/// A tile's zoom, column and row.
type Address = (u8, u32, u32);

/// GDAL's tiles, a folder.
fn gdal_folder() -> PathBuf {
    let folder = compare_folder().join("gdal");
    assert!(
        folder.is_dir(),
        "{} is missing: run scripts/compare.sh",
        folder.display()
    );
    folder
}

/// viGeo's tiles, one PMTiles file.
fn vigeo_path() -> PathBuf {
    let path = compare_folder().join("vigeo.pmtiles");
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
    pmtiles_file(&vigeo_path())
}

/// Any PMTiles file that viGeo wrote.
fn pmtiles_file(path: &Path) -> VigeoFile {
    let reader = PmTilesReader::new_with_path(path).unwrap();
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
    fs::File::open(path)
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
    // To show that a failed comparison blocks publishing, viGeo's tiles
    // can be held one pixel too far east, as the check after this one
    // holds them. This comparison must then fail.
    let on_purpose = std::env::var("VIGEO_FAIL_ON_PURPOSE").is_ok_and(|set| !set.is_empty());
    let counts = if on_purpose {
        println!("pixels: viGeo's tiles are held one pixel east, on purpose");
        &comparison.moved_east
    } else {
        &comparison.as_they_are
    };
    let all = |pick: fn(&ZoomCount) -> u64| -> u64 { counts.values().map(pick).sum() };
    // The tiles that differ are counted for the tiles as they are only.
    let in_tiles = if on_purpose {
        String::new()
    } else {
        format!(", in {} tiles", comparison.tiles_that_differ.len())
    };
    println!(
        "pixels: {} of {} differ from GDAL's{in_tiles}; {} of them have chart on one side only",
        all(|zoom| zoom.different),
        all(|zoom| zoom.compared),
        all(|zoom| zoom.chart_on_one_side)
    );
    for (z, zoom) in counts.iter().rev() {
        println!(
            "  zoom {z}: {} tiles, {} of {} pixels differ, {:.4} percent, by at most {}; \
             values higher than GDAL's {}, lower {}, alpha values {}",
            comparison.as_they_are[z].tiles,
            zoom.different,
            zoom.compared,
            zoom.share(),
            zoom.largest,
            zoom.higher,
            zoom.lower,
            zoom.alpha
        );
    }
    if !on_purpose {
        let mut worst = comparison.tiles_that_differ.clone();
        worst.sort_by_key(|&(_, different)| std::cmp::Reverse(different));
        for (tile, different) in worst.iter().take(8) {
            println!("  {}: {different}", name(*tile));
        }
    }
    assert!(counts.contains_key(&top));
    for (z, zoom) in counts {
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

/// The lines a snapshot file starts with: whose tiles it holds, and how it
/// is read and remade.
fn snapshot_heading(sample: &Sample) -> String {
    format!(
        "# viGeo's tiles for the sample {}, edition {}, as \"vigeo tile\"\n\
         # writes them with its defaults. One line per tile: zoom/column/row, then a\n\
         # checksum of the tile's PNG bytes (FNV-1a, 64 bits). The last line is for\n\
         # the PMTiles file as a whole: its length in bytes, then its checksum.\n\
         # Remade with: VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh {}\n",
        sample.name, sample.edition, sample.name
    )
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_same_tiles_as_the_snapshot() {
    if !pinned_edition("snapshot") {
        return;
    }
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
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(sample().snapshot);

    if std::env::var_os("VIGEO_REMAKE_SNAPSHOT").is_some() {
        let mut text = snapshot_heading(sample());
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

// Boundary

/// Where a longitude and latitude lie on a zoom's grid of pixels, counted
/// from the grid's top left corner, by the web map grid's usual formulas.
fn pixel_position(longitude: f64, latitude: f64, z: u8) -> [f64; 2] {
    let side = f64::from(1u32 << z) * TILE as f64;
    let latitude = latitude.to_radians();
    [
        (longitude + 180.0) / 360.0 * side,
        (1.0 - (latitude.tan() + 1.0 / latitude.cos()).ln() / std::f64::consts::PI) / 2.0 * side,
    ]
}

/// The sample chart's crop boundary on a zoom's grid of pixels. It is
/// placed there by this file's own formulas, apart from the code that
/// crops.
#[derive(Clone)]
struct PixelBoundary {
    /// The limits. A side without one lies at the edge of the grid.
    west: f64,
    south: f64,
    east: f64,
    north: f64,
    /// Which of the limits the chart has: west, south, east, north.
    has: [bool; 4],
    /// The corners of the body, if the boundary names one, and of each
    /// cut-out. Their sides run straight between the corners.
    body: Option<Vec<[f64; 2]>>,
    cutouts: Vec<Vec<[f64; 2]>>,
}

/// Whether a position lies inside a polygon: a line from it toward greater
/// x crosses the polygon's sides an odd number of times.
fn inside(corners: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut inside = false;
    let mut from = corners[corners.len() - 1];
    for &to in corners {
        if (from[1] > y) != (to[1] > y)
            && x < from[0] + (y - from[1]) * (to[0] - from[0]) / (to[1] - from[1])
        {
            inside = !inside;
        }
        from = to;
    }
    inside
}

impl PixelBoundary {
    fn of_the_chart(z: u8) -> PixelBoundary {
        let name = Path::new(sample().file).file_stem().unwrap();
        let chart = vigeo_faa_charts::chart_named(name.to_str().unwrap())
            .expect("the sample chart has a boundary");
        let boundary = chart.boundary;
        let side = f64::from(1u32 << z) * TILE as f64;
        let on_the_grid = |corners: &Vec<[f64; 2]>| -> Vec<[f64; 2]> {
            corners
                .iter()
                .map(|[longitude, latitude]| pixel_position(*longitude, *latitude, z))
                .collect()
        };
        PixelBoundary {
            has: [
                boundary.west.is_some(),
                boundary.south.is_some(),
                boundary.east.is_some(),
                boundary.north.is_some(),
            ],
            body: boundary.body.as_ref().map(on_the_grid),
            west: boundary
                .west
                .map_or(0.0, |west| pixel_position(west, 0.0, z)[0]),
            south: boundary
                .south
                .map_or(side, |south| pixel_position(0.0, south, z)[1]),
            east: boundary
                .east
                .map_or(side, |east| pixel_position(east, 0.0, z)[0]),
            north: boundary
                .north
                .map_or(0.0, |north| pixel_position(0.0, north, z)[1]),
            cutouts: boundary.cutouts.iter().map(on_the_grid).collect(),
        }
    }

    /// Whether a position lies within the limits, within the body if there
    /// is one, and in no cut-out. Lines count downward on the grid, so
    /// north is the smaller number.
    fn holds(&self, x: f64, y: f64) -> bool {
        x >= self.west
            && x <= self.east
            && y >= self.north
            && y <= self.south
            && self.body.as_ref().is_none_or(|body| inside(body, x, y))
            && !self.cutouts.iter().any(|cutout| inside(cutout, x, y))
    }

    /// The same for a whole tile at once, when that can be told without
    /// looking at its pixels: when no limit and no side of the body or of a
    /// cut-out comes near the tile, every pixel of it gets the answer that
    /// its middle gets. `None` when a pixel-by-pixel look is needed. This
    /// only saves time, which a boundary of many corners would take a lot
    /// of.
    fn holds_tile(&self, column: u32, row: u32) -> Option<bool> {
        let (x0, y0) = (
            f64::from(column) * TILE as f64,
            f64::from(row) * TILE as f64,
        );
        let (x1, y1) = (x0 + TILE as f64, y0 + TILE as f64);
        let near = |value: f64, from: f64, to: f64| value >= from && value <= to;
        if near(self.west, x0, x1)
            || near(self.east, x0, x1)
            || near(self.north, y0, y1)
            || near(self.south, y0, y1)
        {
            return None;
        }
        // A side comes near when the box around it meets the tile.
        let comes_near = |corners: &Vec<[f64; 2]>| {
            let mut from = corners[corners.len() - 1];
            corners.iter().any(|&to| {
                let apart = from[0].max(to[0]) < x0
                    || from[0].min(to[0]) > x1
                    || from[1].max(to[1]) < y0
                    || from[1].min(to[1]) > y1;
                from = to;
                !apart
            })
        };
        if self.body.iter().chain(&self.cutouts).any(comes_near) {
            return None;
        }
        Some(self.holds((x0 + x1) / 2.0, (y0 + y1) / 2.0))
    }
}

/// viGeo's pixels at the highest zoom against the boundary.
struct BoundaryCount {
    /// The pixels that show chart.
    chart: u64,
    /// Those of them whose centers lie outside the boundary.
    outside: u64,
    /// The same against boundaries that are one pixel tighter on one side:
    /// what was moved, and the count.
    outside_moved: Vec<(&'static str, u64)>,
}

static BOUNDARY: LazyLock<BoundaryCount> = LazyLock::new(|| {
    let vigeo = vigeo_file();
    let top = vigeo.zooms.1;
    let listed = PixelBoundary::of_the_chart(top);

    // Every part the boundary has, moved by one pixel: each limit one
    // pixel farther in, and the body and the cut-outs one pixel to the
    // west, where they leave out or cover a strip of chart.
    let mut moved: Vec<(&'static str, PixelBoundary)> = Vec::new();
    type Tighten = fn(&mut PixelBoundary);
    let limits: [(&'static str, Tighten); 4] = [
        ("the west limit", |boundary| boundary.west += 1.0),
        ("the south limit", |boundary| boundary.south -= 1.0),
        ("the east limit", |boundary| boundary.east -= 1.0),
        ("the north limit", |boundary| boundary.north += 1.0),
    ];
    for (has, (what, tighten)) in listed.has.iter().zip(limits) {
        if *has {
            let mut boundary = listed.clone();
            tighten(&mut boundary);
            moved.push((what, boundary));
        }
    }
    if listed.body.is_some() {
        let mut boundary = listed.clone();
        for corner in boundary.body.iter_mut().flatten() {
            corner[0] -= 1.0;
        }
        moved.push(("the body", boundary));
    }
    if !listed.cutouts.is_empty() {
        let mut boundary = listed.clone();
        for corner in boundary.cutouts.iter_mut().flatten() {
            corner[0] -= 1.0;
        }
        moved.push(("the cut-outs", boundary));
    }
    assert!(!moved.is_empty(), "the chart's boundary has nothing in it");

    let mut count = BoundaryCount {
        chart: 0,
        outside: 0,
        outside_moved: moved.iter().map(|(what, _)| (*what, 0)).collect(),
    };
    for &address in vigeo.tiles.iter().filter(|(z, _, _)| *z == top) {
        let (_, column, row) = address;
        let tile = decode(
            &(vigeo.read)(address),
            &format!("viGeo's {}", name(address)),
        );
        // What each boundary says of the tile as a whole, where it can.
        let whole = listed.holds_tile(column, row);
        let whole_moved: Vec<Option<bool>> = moved
            .iter()
            .map(|(_, boundary)| boundary.holds_tile(column, row))
            .collect();
        for (index, pixel) in tile.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] == 0 {
                continue;
            }
            // The pixel's center on the zoom's grid.
            let x = column as f64 * TILE as f64 + (index % TILE) as f64 + 0.5;
            let y = row as f64 * TILE as f64 + (index / TILE) as f64 + 0.5;
            count.chart += 1;
            count.outside += u64::from(!whole.unwrap_or_else(|| listed.holds(x, y)));
            for (((_, boundary), (_, outside)), whole) in
                moved.iter().zip(&mut count.outside_moved).zip(&whole_moved)
            {
                *outside += u64::from(!whole.unwrap_or_else(|| boundary.holds(x, y)));
            }
        }
    }
    count
});

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn no_pixel_of_the_chart_lies_outside_its_boundary() {
    if !one_chart("boundary") {
        return;
    }
    let count = &*BOUNDARY;
    println!(
        "boundary: {} of {} chart pixels at the highest zoom lie outside it",
        count.outside, count.chart
    );
    assert!(count.chart > 0, "viGeo's tiles show no chart at all");
    assert_eq!(
        count.outside, 0,
        "pixels of the legend, the margins or the inset are in the tiles"
    );
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn a_boundary_one_pixel_tighter_is_noticed() {
    if !one_chart("boundary, one pixel tighter") {
        return;
    }
    for (what, outside) in &BOUNDARY.outside_moved {
        println!("boundary: with {what} moved by one pixel, {outside} pixels lie outside");
        assert!(
            *outside > 0,
            "the boundary comparison passes with {what} moved by one pixel"
        );
    }
}

// Sheet

/// A chart file's size and where its four corners lie, as a `sheet` line of
/// `charts.txt` has them. `aside` and `down` move the file by so many of
/// its own pixels, for the check of the check.
fn sheet_of(chart: &Path, aside: f64, down: f64) -> Sheet {
    let reader = GeoTiffReader::open(chart).unwrap();
    let (width, height) = reader.size();
    let geo_transform = reader.geo_transform().unwrap();
    let projection = projection_for(reader.crs().unwrap()).unwrap();
    let (w, h) = (f64::from(width), f64::from(height));
    let mut corners = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(|[pixel, line]| {
        let (x, y) = geo_transform.apply(pixel + aside, line + down);
        [x, y]
    });
    projection.inverse(&mut corners);
    Sheet {
        width,
        height,
        corners,
    }
}

/// The sheet the sample chart's boundary was measured on, as the chart list
/// has it. A chart without one fails, with the line for this file.
fn measured_sheet(file: &Sheet) -> Sheet {
    let name = Path::new(sample().file).file_stem().unwrap();
    let name = name.to_str().unwrap();
    let chart = vigeo_faa_charts::chart_named(name).expect("the sample chart is listed");
    chart.sheet.unwrap_or_else(|| {
        panic!("{name} has no sheet line in charts.txt. This file's is:\n{file}")
    })
}

#[test]
#[ignore = "needs the chart: run scripts/compare.sh"]
fn the_file_is_the_sheet_the_boundary_was_measured_on() {
    if !one_chart("sheet") {
        return;
    }
    let file = sheet_of(&sample_chart(), 0.0, 0.0);
    let measured = measured_sheet(&file);
    assert!(
        measured.same_as(&file),
        "sheet: the file is not the sheet the chart's boundary was measured on.\n  \
         measured: {measured}\n  \
         the file: {file}\n\
         The FAA may have laid the sheet out anew. Look at the tiles along the \
         boundary and at the insets. If the boundary holds, put the file's line \
         in crates/faa-charts/charts.txt. If it does not, measure it again."
    );
    println!(
        "sheet: {} by {} pixels, and no corner lies farther than {:.1e} of a degree from where the boundary was measured",
        file.width,
        file.height,
        measured.farthest_corner(&file)
    );
}

#[test]
#[ignore = "needs the chart: run scripts/compare.sh"]
fn a_sheet_one_pixel_larger_or_one_pixel_off_is_noticed() {
    if !one_chart("sheet, one pixel off") {
        return;
    }
    let chart = sample_chart();
    let file = sheet_of(&chart, 0.0, 0.0);
    let measured = measured_sheet(&file);
    let mut wider = file.clone();
    wider.width += 1;
    let mut higher = file.clone();
    higher.height += 1;
    let cases = [
        ("one pixel wider", wider),
        ("one pixel higher", higher),
        ("moved one pixel aside", sheet_of(&chart, 1.0, 0.0)),
        ("moved one pixel down", sheet_of(&chart, 0.0, 1.0)),
    ];
    for (what, sheet) in cases {
        if (sheet.width, sheet.height) == (measured.width, measured.height) {
            println!(
                "sheet: a file {what} has a corner {:.1e} of a degree off",
                measured.farthest_corner(&sheet)
            );
        } else {
            println!(
                "sheet: a file {what} is {} by {} pixels",
                sheet.width, sheet.height
            );
        }
        assert!(
            !measured.same_as(&sheet),
            "the sheet check passes for a file {what}"
        );
    }
}

/// Places on the sheet that are not part of the chart's body, as longitude
/// and latitude. They were measured on edition 99 in chart pixels and
/// converted with the chart's own georeferencing. The points on the inset's
/// frame are on its black line. The two margin points are three chart
/// pixels outside the body's border lines. The four on blank paper are
/// between the edge of the chart's tint and the edge of the file.
const WASHINGTON_NOT_CHART: [(&str, f64, f64); 17] = [
    ("the legend", -79.43132, 37.92975),
    ("the tables below the chart", -75.94911, 35.77736),
    ("the margin west of the border line", -79.0016, 37.6),
    ("the margin south of the border line", -76.0, 35.9988),
    (
        "the blank paper along the east edge, in the north",
        -71.71375,
        39.07912,
    ),
    (
        "the blank paper along the east edge, in the south",
        -71.82583,
        36.79157,
    ),
    ("the blank paper along the north edge", -72.99512, 40.25284),
    (
        "the blank paper along the north edge, near the corner",
        -72.00225,
        40.23054,
    ),
    ("the middle of the inset", -72.47031, 37.26796),
    ("the north side of the inset's frame", -72.45086, 37.76466),
    ("the south side of the inset's frame", -72.48923, 36.77874),
    ("the west side of the inset's frame", -73.06720, 37.28133),
    ("the east side of the inset's frame", -71.87294, 37.25164),
    (
        "the north-west corner of the inset's frame",
        -73.05430,
        37.77569,
    ),
    (
        "the north-east corner of the inset's frame",
        -71.85243,
        37.75043,
    ),
    (
        "the south-east corner of the inset's frame",
        -71.89169,
        36.76451,
    ),
    (
        "the south-west corner of the inset's frame",
        -73.07985,
        36.78988,
    ),
];

/// Places that are part of the chart's body and close to its boundary: three
/// chart pixels inside each border line, thirteen or fourteen outside each
/// side of the inset's frame, which is seven beyond the cut-out, and ten or
/// more inside the line where the blank paper is cut away.
const WASHINGTON_CHART: [(&str, f64, f64); 11] = [
    ("the chart east of the west border line", -78.9984, 37.6),
    ("the chart north of the south border line", -76.0, 36.0012),
    (
        "the ocean inside the east edge, in the north",
        -71.72743,
        39.07953,
    ),
    (
        "the ocean inside the east edge, in the south",
        -71.84243,
        36.79207,
    ),
    ("the ocean inside the north edge", -72.99539, 40.24485),
    (
        "the chart's top row west of the blank paper",
        -73.83943,
        40.26705,
    ),
    ("the ocean north of the inset", -72.45065, 37.77000),
    ("the ocean south of the inset", -72.48944, 36.77340),
    ("the ocean west of the inset", -73.07389, 37.28146),
    ("the ocean east of the inset", -71.86602, 37.25143),
    (
        "Washington National Airport",
        PICTURE_CENTER.0,
        PICTURE_CENTER.1,
    ),
];

/// The same for the Point Barrow sectional. The margin points are three
/// chart pixels outside its two border lines, and the two on blank paper
/// are between the edge of the chart's tint and the edge of the file.
const POINT_BARROW_NOT_CHART: [Place; 6] = [
    ("the legend", -157.61593, 69.86094),
    ("the tables below the chart", -149.59701, 67.82543),
    ("the margin west of the border line", -157.0033, 70.0),
    ("the margin south of the border line", -150.0, 67.9989),
    ("the blank paper along the north edge", -149.74036, 72.33842),
    ("the blank paper along the east edge", -140.19005, 69.85145),
];

/// Three chart pixels inside each border line, seventeen or more inside the
/// line where the blank paper is cut away, and a place well inside.
const POINT_BARROW_CHART: [Place; 5] = [
    ("the chart east of the west border line", -156.9967, 70.0),
    ("the chart north of the south border line", -150.0, 68.0011),
    ("the chart inside the north edge", -149.73988, 72.32630),
    ("the gray part inside the east edge", -140.22822, 69.85333),
    (
        "a place well inside the chart, by Utqiagvik",
        -156.77,
        71.29,
    ),
];

/// The same for the Hawaiian Islands sectional, whose sheet lies turned.
/// The four points on paper are five chart pixels outside the tint's edge,
/// at the middle of each side of the body.
const HAWAIIAN_ISLANDS_NOT_CHART: [Place; 6] = [
    ("the legend at the north-west end", -160.49343, 23.22779),
    ("the notes along the south-west side", -159.22264, 20.79811),
    ("the paper beyond the north-east side", -156.88548, 21.87176),
    ("the paper beyond the south-west side", -158.11643, 20.14843),
    ("the paper beyond the north-west side", -160.33937, 22.75074),
    ("the paper beyond the south-east side", -154.73875, 19.22409),
];

/// Eight chart pixels inside the tint's edge at the middle of each side,
/// which is five inside the body's own line, and a place well inside.
const HAWAIIAN_ISLANDS_CHART: [Place; 5] = [
    ("the chart inside the north-east side", -156.88849, 21.86764),
    ("the chart inside the south-west side", -158.11349, 20.15258),
    ("the chart inside the north-west side", -160.33486, 22.74803),
    ("the chart inside the south-east side", -154.74304, 19.22695),
    ("a place well inside the chart, by Honolulu", -157.92, 21.32),
];

/// The same for the Baltimore-Washington terminal area chart. The margin
/// points are three and a half chart pixels outside the middle of the
/// frame's line, at the middle of each side.
const TERMINAL_AREA_NOT_CHART: [Place; 5] = [
    ("the legend", -78.52863, 39.06217),
    ("the margin west of the frame", -78.32893, 38.98774),
    ("the margin east of the frame", -75.76880, 38.98771),
    ("the margin north of the frame", -77.05295, 39.80413),
    ("the margin south of the frame", -77.05289, 38.18894),
];

/// Three and a half chart pixels inside the middle of the frame's line on
/// each side, and Washington National Airport.
const TERMINAL_AREA_CHART: [Place; 5] = [
    (
        "the chart inside the frame's west side",
        -78.32721,
        38.98776,
    ),
    (
        "the chart inside the frame's east side",
        -75.77052,
        38.98773,
    ),
    (
        "the chart inside the frame's north side",
        -77.05295,
        39.80259,
    ),
    (
        "the chart inside the frame's south side",
        -77.05289,
        38.19048,
    ),
    ("Washington National Airport", -77.037721, 38.851440),
];

/// The same for the IFR enroute chart L-34, which lies turned in its file.
/// The margin points are eight chart pixels outside the middle of the
/// frame's line, which is nine pixels wide.
const ENROUTE_NOT_CHART: [Place; 7] = [
    ("the margin west of the frame", -77.68253, 37.69795),
    ("the margin north of the frame", -76.92954, 40.17172),
    ("the margin south of the frame", -74.75345, 38.75852),
    ("the margin east of the frame", -71.19740, 42.55770),
    ("the middle of the Boston inset", -72.58916, 43.17336),
    (
        "the gap between the frame and the inset",
        -73.03108,
        43.03135,
    ),
    (
        "the strip of scale bars above the chart",
        -75.99202,
        41.10362,
    ),
];

/// Eight chart pixels inside the middle of the frame's line on each side
/// and beside the inset, and Washington National Airport.
const ENROUTE_CHART: [Place; 6] = [
    (
        "the chart inside the frame's west side",
        -77.67883,
        37.70161,
    ),
    (
        "the chart inside the frame's north side",
        -76.92480,
        40.16875,
    ),
    (
        "the chart inside the frame's south side",
        -74.75829,
        38.76177,
    ),
    (
        "the chart inside the frame's east side",
        -71.20172,
        42.55426,
    ),
    (
        "the chart inside the frame beside the inset",
        -73.09621,
        42.97752,
    ),
    ("Washington National Airport", -77.037721, 38.851440),
];

/// The same for the New York sectional, Washington's neighbor to the north.
/// The points beside the border lines are eight chart pixels outside them,
/// and the blank column is the file's last one.
const NEW_YORK_NOT_CHART: [Place; 5] = [
    ("the legend", -77.53715, 41.91106),
    ("the margin below the chart", -73.33648, 39.83294),
    ("the blank column at the east edge", -68.78497, 42.30832),
    ("the paper west of the border line", -77.00409, 41.93186),
    ("the paper south of the border line", -73.33745, 39.99772),
];

/// Eight chart pixels inside each border line, four pixels inside the east
/// and north edges, and Harrisburg International Airport, which the
/// Washington sectional shows too.
const NEW_YORK_CHART: [Place; 5] = [
    ("the chart inside the west border line", -76.99593, 41.93216),
    (
        "the chart inside the south border line",
        -73.33748,
        40.00382,
    ),
    ("the chart at the east edge", -68.78702, 42.30840),
    ("the chart at the north edge", -73.36434, 44.29215),
    ("Harrisburg International Airport", -76.762619, 40.193192),
];

/// A place on a sheet: what it is, its longitude and its latitude.
type Place = (&'static str, f64, f64);

/// The places measured on the sample chart's sheet: those that are not part
/// of the chart's body, and those that are and lie close to its boundary.
fn places() -> (&'static [Place], &'static [Place]) {
    match sample().name {
        "washington" => (&WASHINGTON_NOT_CHART, &WASHINGTON_CHART),
        "point-barrow" => (&POINT_BARROW_NOT_CHART, &POINT_BARROW_CHART),
        "hawaiian-islands" => (&HAWAIIAN_ISLANDS_NOT_CHART, &HAWAIIAN_ISLANDS_CHART),
        "baltimore-washington-tac" => (&TERMINAL_AREA_NOT_CHART, &TERMINAL_AREA_CHART),
        "enr-l34" => (&ENROUTE_NOT_CHART, &ENROUTE_CHART),
        "new-york" => (&NEW_YORK_NOT_CHART, &NEW_YORK_CHART),
        _ => (&[], &[]),
    }
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_legend_the_margins_and_the_inset_are_gone() {
    if !one_chart("places") {
        return;
    }
    let vigeo = vigeo_file();
    let top = vigeo.zooms.1;
    // Whether the pixel that holds a place shows chart.
    let shows_chart = |longitude: f64, latitude: f64| {
        let [x, y] = pixel_position(longitude, latitude, top);
        pixels_at(&vigeo, top, (x as usize, y as usize), (1, 1))[3] != 0
    };
    let (not_chart, chart) = places();
    assert!(
        !not_chart.is_empty() && !chart.is_empty(),
        "no places are measured on this chart's sheet"
    );
    for (what, longitude, latitude) in not_chart {
        assert!(
            !shows_chart(*longitude, *latitude),
            "{what} is in the tiles"
        );
    }
    for (what, longitude, latitude) in chart {
        assert!(shows_chart(*longitude, *latitude), "{what} is cut away");
    }
    println!(
        "boundary: {} places off the chart's body are gone, and {} beside them are there",
        not_chart.len(),
        chart.len()
    );
}

// Memory

/// The most memory the tiler may hold while it tiles a sectional, by its
/// own count, in megabytes. The owner set it on 2026-12-01, after the first
/// parallel runs measured 198 MB on 16 threads and 105 MB on 8.
const MEMORY_BUDGET_MB: f64 = 256.0;

/// The most threads the tiler takes by itself. The comparison's run is made
/// with this many, which is where it holds the most memory.
const MOST_THREADS: u32 = 16;

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_tiler_stays_under_its_memory_budget() {
    // The last line the tiler printed when it made the comparison's file.
    let path = compare_folder().join("vigeo.txt");
    let summary = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is missing: run scripts/compare.sh", path.display()));
    let summary = summary.trim();
    // The number that stands before a word of the line.
    let before = |word: &str| -> f64 {
        summary
            .split(word)
            .next()
            .filter(|start| start.len() < summary.len())
            .and_then(|start| start.split_whitespace().last())
            .and_then(|number| number.parse().ok())
            .unwrap_or_else(|| panic!("no number before {word:?} in {summary:?}"))
    };
    let threads = before(" threads,");
    let held = before(" MB of memory at most");
    println!(
        "memory: {held} MB held at most on {threads} threads, of a budget of {MEMORY_BUDGET_MB} MB"
    );
    assert_eq!(
        threads,
        f64::from(MOST_THREADS),
        "the run was not made on the most threads the tiler takes by itself"
    );
    // A tile's pixels alone are a quarter of a megabyte.
    assert!(held > 0.25, "{summary}");
    assert!(
        held <= MEMORY_BUDGET_MB,
        "the tiler held {held} MB, over its budget of {MEMORY_BUDGET_MB} MB"
    );
}

// Pictures

/// Where the pictures of the zoom levels are centered: Washington National
/// Airport, by its longitude and latitude.
const PICTURE_CENTER: (f64, f64) = (-77.037721, 38.851440);

/// The width and height of a picture, in pixels: two tiles.
const PICTURE: usize = 2 * TILE;

/// A rectangle of the map at one zoom, cut out of viGeo's tiles as they
/// are: red, green, blue and alpha. `left` and `top` are its corner on the
/// zoom's grid of pixels. Where the file has no tile, it is transparent.
fn pixels_at(
    vigeo: &VigeoFile,
    z: u8,
    (left, top): (usize, usize),
    (width, height): (usize, usize),
) -> Vec<u8> {
    let mut tiles: BTreeMap<(u32, u32), Option<Vec<u8>>> = BTreeMap::new();
    let mut pixels = vec![0u8; width * height * 4];
    for line in 0..height {
        for pixel in 0..width {
            let (at_x, at_y) = (left + pixel, top + line);
            let tile = ((at_x / TILE) as u32, (at_y / TILE) as u32);
            let decoded = tiles.entry(tile).or_insert_with(|| {
                let address = (z, tile.0, tile.1);
                vigeo.tiles.contains(&address).then(|| {
                    decode(
                        &(vigeo.read)(address),
                        &format!("viGeo's {}", name(address)),
                    )
                })
            });
            if let Some(decoded) = decoded {
                let from = ((at_y % TILE) * TILE + at_x % TILE) * 4;
                let to = (line * width + pixel) * 4;
                pixels[to..to + 4].copy_from_slice(&decoded[from..from + 4]);
            }
        }
    }
    pixels
}

/// A square of the map at one zoom around the picture center, written as
/// one PNG file. The chart must fill it.
fn picture(vigeo: &VigeoFile, z: u8) -> Vec<u8> {
    let [x, y] = pixel_position(PICTURE_CENTER.0, PICTURE_CENTER.1, z);
    let corner = (
        x.round() as usize - PICTURE / 2,
        y.round() as usize - PICTURE / 2,
    );
    let pixels = pixels_at(vigeo, z, corner, (PICTURE, PICTURE));
    assert!(
        pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] != 0),
        "the chart does not fill the picture of zoom {z}"
    );
    vigeo_format_png::encode_rgba8(PICTURE as u32, PICTURE as u32, &pixels).unwrap()
}

/// The whole chart at one zoom as the tiles show it, with a few pixels of
/// nothing around it, written as one PNG file.
fn picture_of_the_whole(vigeo: &VigeoFile, z: u8) -> Vec<u8> {
    const AROUND: usize = 8;
    let at_zoom: Vec<&Address> = vigeo.tiles.iter().filter(|tile| tile.0 == z).collect();
    let columns = at_zoom.iter().map(|tile| tile.1 as usize);
    let rows = at_zoom.iter().map(|tile| tile.2 as usize);
    let corner = (
        columns.clone().min().unwrap() * TILE,
        rows.clone().min().unwrap() * TILE,
    );
    let size = (
        (columns.max().unwrap() + 1) * TILE - corner.0,
        (rows.max().unwrap() + 1) * TILE - corner.1,
    );
    let block = pixels_at(vigeo, z, corner, size);

    // The box around the pixels that show chart.
    let shown = |pixel: usize, line: usize| block[(line * size.0 + pixel) * 4 + 3] != 0;
    let lines: Vec<usize> = (0..size.1)
        .filter(|line| (0..size.0).any(|pixel| shown(pixel, *line)))
        .collect();
    let pixels: Vec<usize> = (0..size.0)
        .filter(|pixel| (0..size.1).any(|line| shown(*pixel, line)))
        .collect();
    let (first, last) = (
        (pixels[0], lines[0]),
        (pixels[pixels.len() - 1], lines[lines.len() - 1]),
    );
    let (width, height) = (
        last.0 - first.0 + 1 + 2 * AROUND,
        last.1 - first.1 + 1 + 2 * AROUND,
    );
    let mut out = vec![0u8; width * height * 4];
    for line in first.1..=last.1 {
        let from = (line * size.0 + first.0) * 4;
        let to = ((line - first.1 + AROUND) * width + AROUND) * 4;
        let length = (last.0 - first.0 + 1) * 4;
        out[to..to + length].copy_from_slice(&block[from..from + length]);
    }
    vigeo_format_png::encode_rgba8(width as u32, height as u32, &out).unwrap()
}

/// The chart's south-west corner at one zoom, where its two limits meet:
/// a square with the corner a quarter of the way in from the left and from
/// the bottom, written as one PNG file.
fn picture_of_the_corner(vigeo: &VigeoFile, z: u8) -> Vec<u8> {
    let boundary = PixelBoundary::of_the_chart(z);
    let corner = (
        boundary.west.round() as usize - PICTURE / 4,
        boundary.south.round() as usize - PICTURE * 3 / 4,
    );
    let pixels = pixels_at(vigeo, z, corner, (PICTURE, PICTURE));
    vigeo_format_png::encode_rgba8(PICTURE as u32, PICTURE as u32, &pixels).unwrap()
}

/// Holds a picture against its saved file, or saves it when the snapshot
/// is being remade.
fn check_picture(path: &Path, now: &[u8], what: &str) {
    if std::env::var_os("VIGEO_REMAKE_SNAPSHOT").is_some() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, now).unwrap();
        println!("pictures: remade {} of {} bytes", path.display(), now.len());
        return;
    }
    let saved = fs::read(path).unwrap_or_else(|_| panic!("{} is missing", path.display()));
    println!("pictures: {what}, {} bytes", now.len());
    assert!(
        saved == now,
        "{} no longer shows the tiles: remake the snapshot",
        path.display()
    );
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_pictures_of_the_zoom_levels_show_the_tiles() {
    if !pinned_edition("pictures of the zoom levels") {
        return;
    }
    if sample().name != "washington" {
        println!("pictures: the zoom levels are shown for the Washington sectional only");
        return;
    }
    let vigeo = vigeo_file();
    let top = vigeo.zooms.1;
    // Full detail, and one and two levels out.
    for z in [top, top - 1, top - 2] {
        let path = repo().join(format!("docs/zoom-levels/washington-zoom-{z}.png"));
        check_picture(&path, &picture(&vigeo, z), &format!("zoom {z}"));
    }
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_pictures_of_the_crop_show_the_tiles() {
    if !pinned_edition("pictures of the crop") {
        return;
    }
    let vigeo = vigeo_file();
    let (lowest, top) = vigeo.zooms;
    // The whole chart at the highest of the three lowest zooms at which it
    // is no more than four tiles wide and three high, so that the picture
    // stays small. For the Washington sectional, one corner at full detail
    // as well.
    let fits = |z: u8| {
        let tiles = vigeo.tiles.iter().filter(|tile| tile.0 == z);
        let (columns, rows): (BTreeSet<u32>, BTreeSet<u32>) =
            tiles.map(|tile| (tile.1, tile.2)).unzip();
        let span = |set: &BTreeSet<u32>| set.last().unwrap() - set.first().unwrap() + 1;
        span(&columns) <= 4 && span(&rows) <= 3
    };
    let z = (lowest..=(lowest + 2).min(top))
        .rev()
        .find(|z| fits(*z))
        .unwrap_or(lowest);
    let whole = match sample().name {
        "washington" => "docs/cropping/washington-cropped.png".to_string(),
        name if !sample().parts.is_empty() => {
            format!("docs/neighbors/{}.png", name.replace('+', "-and-"))
        }
        name => format!("docs/sample-set/{name}.png"),
    };
    check_picture(
        &repo().join(whole),
        &picture_of_the_whole(&vigeo, z),
        "the whole of the tiles",
    );
    if sample().name == "washington" {
        check_picture(
            &repo().join("docs/cropping/washington-south-west-corner.png"),
            &picture_of_the_corner(&vigeo, top),
            "the south-west corner",
        );
    }
}

// Merged charts

/// The two samples that are merged, the one that lies under the other
/// first, or `None` when the tests are run for one chart.
fn merged_charts(check: &str) -> Option<[&'static Sample; 2]> {
    match sample().parts {
        [] => {
            println!("{check}: passed over, the sample is one chart");
            None
        }
        [lower, upper] => Some([sample_named(lower), sample_named(upper)]),
        parts => panic!("the checks of merging are written for two charts, not {parts:?}"),
    }
}

/// One of the merged charts tiled by itself: the file `scripts/compare.sh`
/// leaves beside the merged one. The chart must be of the edition the
/// snapshot belongs to.
fn own_file(chart: &Sample) -> VigeoFile {
    common::file_of(chart, chart.file);
    let path = compare_folder().join(format!("vigeo-{}.pmtiles", chart.name));
    assert!(
        path.is_file(),
        "{} is missing: run scripts/compare.sh {}",
        path.display(),
        sample().name
    );
    pmtiles_file(&path)
}

/// The merged tiles of the highest zoom against each chart's own tiles.
struct Merging {
    /// The tiles of the highest zoom in the merged file.
    tiles: usize,
    /// The tiles only the merged file has, and those only a chart's own
    /// file has.
    only_merged: Vec<Address>,
    only_own: Vec<Address>,
    pixels: u64,
    /// The pixels that are not what the charts' own tiles give, with the
    /// chart named later laid over the other one.
    different: u64,
    /// The same with the charts laid over one another the other way.
    different_the_other_way: u64,
    /// The pixels that both charts have, and those of them in which the two
    /// charts show something else.
    in_both: u64,
    in_both_and_unlike: u64,
    /// The tiles that show both charts.
    seam: Vec<Address>,
}

static MERGING: LazyLock<Merging> = LazyLock::new(|| {
    let [lower, upper] = merged_charts("merging").expect("the sample is merged charts");
    let merged = vigeo_file();
    let top = merged.zooms.1;
    let (lower, upper) = (own_file(lower), own_file(upper));
    assert_eq!((lower.zooms.1, upper.zooms.1), (top, top));

    let at_top = |file: &VigeoFile| -> BTreeSet<Address> {
        let tiles = file.tiles.iter().filter(|tile| tile.0 == top);
        tiles.copied().collect()
    };
    let (in_merged, in_lower, in_upper) = (at_top(&merged), at_top(&lower), at_top(&upper));
    let own: BTreeSet<Address> = in_lower.union(&in_upper).copied().collect();
    // A tile that a file does not have is empty.
    let pixels_of = |file: &VigeoFile, tile: Address, whose: &str| -> Vec<u8> {
        match file.tiles.contains(&tile) {
            true => decode(&(file.read)(tile), &format!("{whose} {}", name(tile))),
            false => vec![0u8; TILE * TILE * 4],
        }
    };

    let mut count = Merging {
        tiles: in_merged.len(),
        only_merged: in_merged.difference(&own).copied().collect(),
        only_own: own.difference(&in_merged).copied().collect(),
        pixels: 0,
        different: 0,
        different_the_other_way: 0,
        in_both: 0,
        in_both_and_unlike: 0,
        seam: Vec::new(),
    };
    for &tile in in_merged.union(&own) {
        let ours = pixels_of(&merged, tile, "the merged");
        let below = pixels_of(&lower, tile, "the lower chart's");
        let above = pixels_of(&upper, tile, "the upper chart's");
        let (mut from_above, mut from_below) = (false, false);
        let pixels = ours.as_chunks::<4>().0.iter();
        let charts = below
            .as_chunks::<4>()
            .0
            .iter()
            .zip(above.as_chunks::<4>().0);
        for (ours, (below, above)) in pixels.zip(charts) {
            // A pixel of the upper chart where it has one, and the lower
            // chart's otherwise. The other way, the lower chart's first.
            let expected = if above[3] != 0 { above } else { below };
            let the_other_way = if below[3] != 0 { below } else { above };
            count.pixels += 1;
            count.different += u64::from(ours != expected);
            count.different_the_other_way += u64::from(ours != the_other_way);
            count.in_both += u64::from(above[3] != 0 && below[3] != 0);
            count.in_both_and_unlike += u64::from(above[3] != 0 && below[3] != 0 && above != below);
            from_above |= above[3] != 0;
            from_below |= above[3] == 0 && below[3] != 0;
        }
        if from_above && from_below {
            count.seam.push(tile);
        }
    }
    count
});

#[test]
#[ignore = "needs the merged tiles: run scripts/compare.sh washington+new-york"]
fn merged_tiles_are_each_charts_own_tiles_laid_over_one_another() {
    if merged_charts("merging").is_none() {
        return;
    }
    let merging = &*MERGING;
    println!(
        "merging: {} tiles at the highest zoom, and {} of {} pixels are not the later chart's \
         laid over the earlier one's",
        merging.tiles, merging.different, merging.pixels
    );
    println!(
        "merging: both charts have {} of the pixels, and show something else in {} of them; \
         laid over the other way, {} pixels would differ",
        merging.in_both, merging.in_both_and_unlike, merging.different_the_other_way
    );
    assert!(merging.tiles > 0, "there are no merged tiles");
    assert!(
        merging.only_merged.is_empty() && merging.only_own.is_empty(),
        "only the merged file has {}, only a chart's own file has {}",
        names(&merging.only_merged),
        names(&merging.only_own)
    );
    assert_eq!(
        merging.different, 0,
        "the merged tiles are not the charts' own tiles laid over one another"
    );
    // The check is itself checked: the order of the charts must matter.
    assert!(merging.in_both > 0, "the charts do not overlap");
    assert!(
        merging.different_the_other_way > 0,
        "the merging comparison passes with the charts laid over the other way"
    );
}

#[test]
#[ignore = "needs both merged tile sets: run scripts/compare.sh washington+new-york"]
fn the_tiles_along_the_seam_are_gdals() {
    if merged_charts("seam").is_none() {
        return;
    }
    let (merging, comparison) = (&*MERGING, &*COMPARISON);
    let seam: BTreeSet<Address> = merging.seam.iter().copied().collect();
    let differ: Vec<Address> = comparison
        .tiles_that_differ
        .iter()
        .map(|(tile, _)| *tile)
        .chain(comparison.only_vigeo.iter().copied())
        .filter(|tile| seam.contains(tile))
        .collect();
    println!(
        "seam: {} tiles of the highest zoom show both charts, and {} of them differ from GDAL's",
        seam.len(),
        differ.len()
    );
    assert!(!seam.is_empty(), "no tile shows both charts");
    assert!(
        differ.is_empty(),
        "tiles along the seam differ from GDAL's: {}",
        names(&differ)
    );
}

/// A box of longitudes and latitudes along the seam of two merged charts,
/// which they must fill, and one beyond both of them, which must be empty:
/// west, south, east and north of each.
///
/// The Washington chart ends on the north at the edge of its sheet, a
/// little above 40.2 N, and New York's south border line is on 40 N and its
/// west one on 77 W. The first box lies across the line on 40 N, from
/// Washington's west border to near its east edge. The second lies north of
/// Washington's sheet and west of New York's border.
fn seam_boxes() -> ([f64; 4], [f64; 4]) {
    match sample().name {
        "washington+new-york" => (
            [-78.99, 39.90, -71.90, 40.15],
            [-78.99, 40.30, -77.01, 40.40],
        ),
        name => panic!("no seam is written down for {name}"),
    }
}

/// How many pixels of a zoom have their centers in a box of longitudes and
/// latitudes, and how many of those are empty.
fn pixels_in(file: &VigeoFile, z: u8, [west, south, east, north]: [f64; 4]) -> (u64, u64) {
    let [left, top] = pixel_position(west, north, z);
    let [right, bottom] = pixel_position(east, south, z);
    // The pixels whose centers lie in the box.
    let (first, last) = (
        ((left - 0.5).ceil() as usize, (top - 0.5).ceil() as usize),
        (
            (right - 0.5).floor() as usize,
            (bottom - 0.5).floor() as usize,
        ),
    );
    let (mut pixels, mut empty) = (0u64, 0u64);
    // A row of tiles at a time, so that little is held.
    let mut line = first.1;
    while line <= last.1 {
        let lines = (TILE - line % TILE).min(last.1 - line + 1);
        let strip = pixels_at(file, z, (first.0, line), (last.0 - first.0 + 1, lines));
        for pixel in strip.as_chunks::<4>().0 {
            pixels += 1;
            empty += u64::from(pixel[3] == 0);
        }
        line += lines;
    }
    (pixels, empty)
}

#[test]
#[ignore = "needs the merged tiles: run scripts/compare.sh washington+new-york"]
fn there_is_no_gap_along_the_seam() {
    if merged_charts("seam").is_none() {
        return;
    }
    let (along, beyond) = seam_boxes();
    let merged = vigeo_file();
    let top = merged.zooms.1;
    let (pixels, empty) = pixels_in(&merged, top, along);
    println!("seam: {empty} of {pixels} pixels in the box along it are empty");
    assert!(pixels > 1_000_000, "the box along the seam is too small");
    assert_eq!(empty, 0, "there is a gap between the charts");
    // The check is itself checked, on a box that neither chart reaches.
    let (pixels, empty) = pixels_in(&merged, top, beyond);
    println!("seam: {empty} of {pixels} pixels in the box beyond both charts are empty");
    assert!(pixels > 100_000, "the box beyond the charts is too small");
    assert_eq!(empty, pixels, "something is drawn beyond both charts");
}

/// A rectangle of the highest zoom from each chart's own tiles, one laid
/// over the other, and then halved once: what the zoom below shows there.
/// `corner` and `size` are on the grid of the zoom below.
fn laid_over_and_halved(
    below: &VigeoFile,
    above: &VigeoFile,
    top: u8,
    corner: (usize, usize),
    size: (usize, usize),
) -> Vec<u8> {
    let (corner, twice) = ((corner.0 * 2, corner.1 * 2), (size.0 * 2, size.1 * 2));
    let mut pixels = pixels_at(below, top, corner, twice);
    lay_over_rgba8(&pixels_at(above, top, corner, twice), &mut pixels);
    let mut halved = vec![0u8; size.0 * size.1 * 4];
    average_half_rgba8(&pixels, size.0, size.1, &mut halved);
    halved
}

#[test]
#[ignore = "needs the merged tiles: run scripts/compare.sh washington+new-york"]
fn the_pictures_of_the_seam_show_the_tiles() {
    let Some([lower, upper]) = merged_charts("pictures") else {
        return;
    };
    // Around Harrisburg, where New York's two border lines meet inside the
    // Washington chart, one zoom below full detail.
    const CENTER: (f64, f64) = (-76.9, 40.14);
    const SIZE: (usize, usize) = (768, 640);
    let merged = vigeo_file();
    let top = merged.zooms.1;
    let (below, above) = (own_file(lower), own_file(upper));
    let [x, y] = pixel_position(CENTER.0, CENTER.1, top - 1);
    let corner = (x as usize - SIZE.0 / 2, y as usize - SIZE.1 / 2);
    let png = |pixels: &[u8]| {
        vigeo_format_png::encode_rgba8(SIZE.0 as u32, SIZE.1 as u32, pixels).unwrap()
    };

    // As the charts are merged: the tiles themselves. The charts' own
    // tiles, laid over one another and halved, must give the same picture.
    let as_merged = pixels_at(&merged, top - 1, corner, SIZE);
    assert!(
        laid_over_and_halved(&below, &above, top, corner, SIZE) == as_merged,
        "the charts' own tiles do not give the merged picture"
    );
    check_picture(
        &repo().join(format!(
            "docs/neighbors/harrisburg-{}-on-top.png",
            upper.name
        )),
        &png(&as_merged),
        &format!("the seam with {} on top", upper.name),
    );
    // The other way, made the same way from the charts' own tiles.
    check_picture(
        &repo().join(format!(
            "docs/neighbors/harrisburg-{}-on-top.png",
            lower.name
        )),
        &png(&laid_over_and_halved(&above, &below, top, corner, SIZE)),
        &format!("the seam with {} on top", lower.name),
    );
}
