//! viGeo against GDAL, on a real chart of the sample set.
//!
//! The chart is the one `VIGEO_SAMPLE` names, or the Washington sectional.
//! `scripts/compare.sh <chart>` sets it. A few checks belong to the
//! Washington sectional alone and are passed over for another chart: the
//! pictures of its zoom levels and of its corner.
//!
//! `VIGEO_SAMPLE` may also name charts that are merged into one set of
//! tiles, as `washington+new-york`, or `washington+baltimore-washington-tac`
//! for two charts of different scales. The comparisons with GDAL's tiles are
//! then made on the merged tiles, against GDAL's own merging of the same
//! charts, and so are the snapshot, the memory check and the check of the
//! two tile sizes. The checks of one chart's positions and boundary are
//! passed over, because each chart has them in a run of its own, and the
//! checks of the merging take their place. They are in item 10 of this
//! list.
//!
//! `VIGEO_EDITION` names another edition of the chart than the one the
//! saved references belong to: a folder in `testdata/`, such as `current`
//! for the edition the FAA serves now. `scripts/compare.sh` has GDAL make
//! its side fresh for it, the reference positions too. Every comparison
//! with GDAL is made, and the boundary, the sheet and the memory are
//! checked. The snapshot and the pictures are passed over: they are viGeo's
//! earlier output for the pinned edition. The check of the two tile sizes is
//! passed over too: `scripts/compare.sh` makes the 256 set for the pinned
//! edition only. `scripts/cycle-chart.sh` runs it so.
//!
//! `VIGEO_FAIL_ON_PURPOSE` holds viGeo's tiles against GDAL's one pixel too
//! far east, so that the pixel comparison fails. It is there to show that
//! a failed comparison blocks publishing.
//!
//! Four comparisons with GDAL 3.13.3, one with the chart's crop boundary,
//! one of the chart's file with the file that boundary was measured on, two
//! with viGeo's own earlier output, one check of its memory, and one of its
//! two tile sizes against each other. `docs/comparison.md` says how both
//! sides are set up and where the thresholds come from.
//!
//! 1. Position. A grid of positions on the web map grid must land on the
//!    same place in the chart as GDAL puts them, to a small fraction of a
//!    pixel. GDAL's answers are in `reference/washington-ed99.positions.txt`,
//!    made by `scripts/gdal-positions.sh`.
//! 2. Structure. viGeo's PMTiles file and GDAL's folder must hold the same
//!    set of tiles, at every zoom. For a chart that crosses the 180 degree
//!    meridian the file's header must also give the whole width of the map
//!    and a center that lies on the chart's sheet.
//! 3. Pixels. At the highest zoom each tile's decoded pixels must be the
//!    same as GDAL's, but for a few ties. A tie is a pixel whose center
//!    falls on the line between two chart pixels, within the position
//!    tolerance, where viGeo shows one of them and GDAL the other. The
//!    test proves each tie from the chart's own pixels. One chart may have
//!    a few, merged charts none. The pixels averaged from a tie are passed
//!    over at the lower zooms. At each lower zoom a value may lie above
//!    GDAL's by one for every zoom below the highest, and nothing else may
//!    differ. For merged charts of different scales the file's highest
//!    zoom is itself averaged, from the zoom where the charts are joined,
//!    which the file does not have. It is held as any highest zoom is: no
//!    pixel may differ. Item 10 holds GDAL's tiles of the joined zoom.
//! 4. Averaging. GDAL's tiles of each lower zoom must be what viGeo's
//!    averaging makes of GDAL's own tiles of the zoom above, but for means
//!    that end in exactly one half, which GDAL sometimes takes down. For
//!    charts of different scales GDAL's tiles of the zoom where they are
//!    joined are kept apart, in `gdal-above/`, and are read with the rest.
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
//!    frame on one side, the chart right beside them on the other. They
//!    are in `reference/places.txt`, for every chart. A chart that crosses
//!    the 180 degree meridian has its boundary placed past the east edge of
//!    the grid, and its tiles east of the meridian moved along by one width
//!    of the grid. Whether a chart crosses is read from its `sheet` line.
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
//! 10. Merging, for merged charts only. The merged map is worked out from
//!     each chart's own tiles, the later chart's laid over the earlier
//!     one's, at the zoom where the charts are joined. A chart whose own
//!     full detail is at a lower zoom has each of its pixels repeated to
//!     bring it there. At the highest zoom the merged file has, its tiles
//!     must be that map, halved down with viGeo's averaging once for each
//!     zoom in between. For charts of different scales GDAL's tiles of the
//!     joined zoom must be that map too, pixel for pixel. The tiles that show
//!     both charts are counted, and none of them may differ from GDAL's. And
//!     along the line where the charts meet, no pixel may be empty.
//!
//! 11. Tile sizes. The program makes tiles of 512 pixels by default, and
//!     tiles of 256 pixels on request. Every tile of the default set must be
//!     the four tiles of the 256 set at the zoom one finer laid two by two,
//!     where a tile that is not there is a tile with nothing in it. A tile
//!     is in the default set exactly when one of its four is in the other.
//!     The lowest zoom of the 256 set is part of no tile of the default
//!     set, and is left out and counted. GDAL is not part of this check.
//!
//! The comparisons are themselves checked: with viGeo's side moved by one
//! pixel, the position comparison must fail, and the pixel comparison must
//! fail at every zoom. No pixel is a tie then: ties are looked for in the
//! tiles as they are. With the boundary moved by one pixel, the boundary
//! comparison must fail. With the file one pixel larger, or moved by one
//! pixel, the sheet check must fail. With the charts laid over one another
//! the other way, the merging comparison must fail. With the joined map held
//! one pixel east, the comparison of GDAL's joined zoom must fail. With the
//! 256 set held one tile too far east, the check of the tile sizes must fail.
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
#[path = "common/regroup.rs"]
mod regrouping;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use pmtiles::PmTilesReader;
use vigeo_core::{ColorInterp, GeoTransform, Projection, RasterSource, Window};
use vigeo_faa_charts::{Boundary, Sheet};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::{TileCoord, TileGrid};
use vigeo_warp::{
    ExpandPalette, Opaque, Target, average_half_rgba8, lay_over_rgba8, source_positions,
};

use common::{Sample, compare_folder, other_edition, repo, sample, sample_chart, sample_named};
use regrouping::{Regrouping, regroup};

/// The farthest viGeo's position for a point may lie from GDAL's, in chart
/// pixels: a millionth of a pixel, which is 0.04 mm on the ground. The first
/// run measured 2.6e-10.
const POSITION_TOLERANCE: f64 = 1e-6;

/// The number of tile pixels that may differ from GDAL's at the highest
/// zoom, the one cut from the chart, not counting the ties that
/// [`MAX_TIED_PIXELS`] allows. The first run measured none in 418,840,576.
const MAX_DIFFERENT_PIXELS: u64 = 0;

/// The number of differing pixels at the highest zoom that may be ties. A
/// tie is a pixel that the test proves to be a choice between two chart
/// pixels that no position can settle: its center falls on the line between
/// them, or at the corner of four, within [`POSITION_TOLERANCE`], and the
/// colors that viGeo and GDAL show are both among the chart pixels at that
/// line. The two programs' positions agree to a millionth of a pixel and not
/// beyond it, and nearest neighbor must pick one side of the line, so they
/// can pick different sides. Charts that are merged have no ties. The number
/// is not the owner's: it was chosen when the rule was built. The first run
/// measured 1 on the Kansas City sectional and none on 29 other charts.
const MAX_TIED_PIXELS: u64 = 8;

/// The most differing pixels of the highest zoom that are kept to be looked
/// at for ties. If more differ, the check fails anyway: either more than
/// [`MAX_TIED_PIXELS`] of the kept ones are ties, or more than
/// [`MAX_DIFFERENT_PIXELS`] of the pixels are no ties.
const DIFFERING_KEPT: usize = 64;
const _: () = assert!(DIFFERING_KEPT as u64 >= MAX_DIFFERENT_PIXELS + MAX_TIED_PIXELS);

/// How far one of a pixel's values may lie above GDAL's at a lower zoom, for
/// each zoom below the highest: 1 at the first, 2 at the second, and so on.
/// GDAL takes some means that end in exactly one half down where viGeo takes
/// them up, and a zoom made from tiles that differ by so much can differ by
/// one more. Nothing else may differ: no value may be lower than GDAL's, and
/// no alpha value may differ at all. The first run measured 1 at the first
/// zoom below the highest and 2 at each zoom below that.
const MAX_VALUE_DIFFERENCE_PER_ZOOM: u8 = 1;

/// Whether a count of differing pixels is within the threshold. It says "at
/// most", so that it stays right if the threshold is ever raised above zero.
#[allow(clippy::absurd_extreme_comparisons)]
fn within_threshold(different: u64) -> bool {
    different <= MAX_DIFFERENT_PIXELS
}

/// The width and height of a tile, in pixels: the tiles that `vigeo tile`
/// writes without being asked for another size.
const TILE: usize = 512;

/// The tile size that `scripts/compare.sh` also asks the program for, so that
/// the check of the two tile sizes has a second set. A tile of `TILE` pixels
/// is four of these.
const SMALL_TILE: usize = 256;
const _: () = assert!(TILE == 2 * SMALL_TILE);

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
    /// The box and the center the header gives, in degrees: west, south,
    /// east and north, then the center's longitude and latitude.
    bounds: [f64; 4],
    center: [f64; 2],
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
        bounds: [west, south, east, north],
        center: [header.center_longitude, header.center_latitude],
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
/// of a tile that the chart fills. A tile of viGeo's may also have a palette,
/// with or without a transparency chunk.
fn decode(file: &[u8], what: &str) -> Vec<u8> {
    decode_sized(file, what, TILE)
}

/// The same for a tile of any one size, a square of `size` pixels.
fn decode_sized(file: &[u8], what: &str, size: usize) -> Vec<u8> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
    // A palette comes back as the colors it stands for, with the alpha of
    // its transparency chunk where it has one.
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    assert_eq!(reader.info().bit_depth, png::BitDepth::Eight, "{what}");
    let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "{what}");
    assert_eq!(
        (info.width as usize, info.height as usize),
        (size, size),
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
        other => panic!("{what} is {other:?}, not a palette or full color"),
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
    /// At the highest zoom: how many of the differing pixels are ties. They
    /// are counted in `different` as well.
    tied: u64,
    /// At a lower zoom: how many pixels were not compared, because they are
    /// averaged from a tie.
    passed_over: u64,
}

impl ZoomCount {
    /// Counts a pixel, and says whether it differs.
    fn add(&mut self, ours: &[u8; 4], theirs: &[u8; 4]) -> bool {
        self.compared += 1;
        if same(ours, theirs) {
            return false;
        }
        self.different += 1;
        self.chart_on_one_side += u64::from(ours[3] == 0 || theirs[3] == 0);
        for (band, (ours, theirs)) in ours.iter().zip(theirs).enumerate() {
            self.largest = self.largest.max(ours.abs_diff(*theirs));
            self.higher += u64::from(ours > theirs);
            self.lower += u64::from(ours < theirs);
            self.alpha += u64::from(band == 3 && ours != theirs);
        }
        true
    }

    fn share(&self) -> f64 {
        100.0 * self.different as f64 / self.compared as f64
    }

    /// Whether this zoom is within the thresholds, and if not, why not.
    /// `top` is the highest zoom that the file has.
    fn verdict(&self, z: u8, top: u8) -> Result<(), String> {
        if self.compared == 0 {
            return Err("there are no pixels to compare".to_string());
        }
        if z == top {
            let no_ties = self.different.saturating_sub(self.tied);
            if !within_threshold(no_ties) {
                return Err(format!(
                    "{no_ties} pixels differ and are no ties, and {MAX_DIFFERENT_PIXELS} may"
                ));
            }
            if self.tied > MAX_TIED_PIXELS {
                return Err(format!(
                    "{} pixels differ and are ties, and {MAX_TIED_PIXELS} may",
                    self.tied
                ));
            }
            return Ok(());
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

// Ties

/// A differing pixel of the highest zoom: where it is in its tile, and what
/// both sides show there.
#[derive(Clone, Copy, Debug)]
struct Differing {
    tile: Address,
    column: usize,
    row: usize,
    ours: [u8; 4],
    theirs: [u8; 4],
}

/// What makes a differing pixel a tie.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Between {
    /// The chart pixels, as column and row in the chart, that viGeo's color
    /// and GDAL's color are those of.
    ours_from: (u32, u32),
    theirs_from: (u32, u32),
    /// How far the pixel's center lies from the line between the chart
    /// pixels, in chart pixels. At a corner, the larger of the two
    /// distances.
    from_the_line: f64,
    /// Whether the center is near a line along the columns and along the
    /// rows both, so that four chart pixels meet.
    at_a_corner: bool,
}

/// A differing pixel that is a tie, with where its center falls in the chart.
#[derive(Clone, Copy, Debug)]
struct Tie {
    pixel: Differing,
    /// The center's column and row in the chart, in chart pixels.
    position: [f64; 2],
    between: Between,
}

/// Whether a differing pixel of the highest zoom is a tie, and between which
/// chart pixels.
///
/// It is a tie when all of this holds:
///
/// - Both sides have chart there: both alpha values are 255.
/// - The pixel's center, at `position` in the chart, which is `width` by
///   `height` pixels, lies within [`POSITION_TOLERANCE`] of a line between
///   two chart pixels along the columns, along the rows, or both.
/// - Both colors are those of chart pixels that meet at that line: the two
///   on its sides, or the four around a corner. Along a direction in which
///   the center is near no line, only the chart pixel that holds it counts.
///   A chart pixel outside the chart does not count, so a line at the
///   chart's edge is no tie.
///
/// `chart_pixel` gives the full color of the chart pixel at a column and a
/// row. A position that is not a number is no tie, and neither is a pixel
/// that does not differ.
fn tie_between(
    position: [f64; 2],
    (width, height): (u32, u32),
    ours: &[u8; 4],
    theirs: &[u8; 4],
    mut chart_pixel: impl FnMut(u32, u32) -> [u8; 4],
) -> Option<Between> {
    if ours[3] != 255 || theirs[3] != 255 || ours[..3] == theirs[..3] {
        return None;
    }
    if !position.iter().all(|value| value.is_finite()) {
        return None;
    }
    // Along each direction: how far the center is from a line, and which
    // chart pixels it can be taken for.
    let mut distances = [0.0f64; 2];
    let mut near = [false; 2];
    let mut candidates: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    for (direction, size) in [width, height].into_iter().enumerate() {
        let at = position[direction];
        let line = at.round();
        distances[direction] = (at - line).abs();
        near[direction] = distances[direction] <= POSITION_TOLERANCE;
        let indexes = if near[direction] {
            // The line is the left or upper side of the pixel with the
            // number of the line.
            [(line as i64).saturating_sub(1), line as i64]
        } else {
            [at.floor() as i64; 2]
        };
        for index in indexes {
            let inside = (0..i64::from(size)).contains(&index);
            if inside && !candidates[direction].contains(&(index as u32)) {
                candidates[direction].push(index as u32);
            }
        }
    }
    if !near.contains(&true) {
        return None;
    }

    let (mut ours_from, mut theirs_from) = (None, None);
    for &row in &candidates[1] {
        for &column in &candidates[0] {
            let color = chart_pixel(column, row);
            // A tile pixel with alpha 255 comes from a chart pixel of alpha
            // 255, whatever the other values say.
            if color[3] != 255 {
                continue;
            }
            if ours_from.is_none() && color[..3] == ours[..3] {
                ours_from = Some((column, row));
            }
            if theirs_from.is_none() && color[..3] == theirs[..3] {
                theirs_from = Some((column, row));
            }
        }
    }
    let from_the_line = (0..2)
        .filter(|&direction| near[direction])
        .map(|direction| distances[direction])
        .fold(0.0, f64::max);
    Some(Between {
        ours_from: ours_from?,
        theirs_from: theirs_from?,
        from_the_line,
        at_a_corner: near == [true, true],
    })
}

/// The pixel grid of one tile as a target window, the same as `target_of`
/// in `crates/cli/src/block.rs` makes it for the program's own warp, so
/// that the positions come out to the last digit.
fn tile_target(grid: &TileGrid, (z, x, y): Address) -> Target {
    let bounds = grid.tile_bounds(TileCoord::new(z, x, y).unwrap());
    let resolution = grid.resolution(z).unwrap();
    Target {
        geo_transform: GeoTransform {
            xorig: bounds.min_x,
            xscale: resolution,
            xrot: 0.0,
            yorig: bounds.max_y,
            yrot: 0.0,
            yscale: -resolution,
        },
        width: grid.tile_size(),
        height: grid.tile_size(),
    }
}

/// The full color of one chart pixel, read as the program reads it: one
/// pixel's window of a source that is a palette expanded or red, green and
/// blue with an alpha.
fn color_at<S: RasterSource>(source: &mut S, column: u32, row: u32) -> [u8; 4] {
    let mut color = [0u8; 4];
    source
        .read_window(Window::new(column, row, 1, 1), &mut color)
        .unwrap_or_else(|why| panic!("chart pixel ({column}, {row}) cannot be read: {why}"));
    color
}

/// Which of the differing pixels are ties, judged on the sample chart. The
/// chart is read through the wrappers that the program puts around it, a
/// pixel at a time.
fn ties_among(differing: &[Differing]) -> Vec<Tie> {
    let reader = GeoTiffReader::open(sample_chart()).unwrap();
    let size = reader.size();
    let geo_transform = reader.geo_transform().unwrap();
    let projection = projection_for(reader.crs().unwrap()).unwrap();
    if reader.color_interp() == ColorInterp::PaletteIndex {
        let mut source = ExpandPalette::new(reader).unwrap();
        ties_in(
            differing,
            size,
            &geo_transform,
            projection.as_ref(),
            |x, y| color_at(&mut source, x, y),
        )
    } else {
        let mut source = Opaque::new(reader).unwrap();
        ties_in(
            differing,
            size,
            &geo_transform,
            projection.as_ref(),
            |x, y| color_at(&mut source, x, y),
        )
    }
}

/// The ties among differing pixels of a chart of `size` pixels, whose pixels
/// `chart_pixel` gives. Each center is placed by viGeo's own position math:
/// the code that the warp runs.
fn ties_in(
    differing: &[Differing],
    size: (u32, u32),
    geo_transform: &GeoTransform,
    projection: &dyn Projection,
    mut chart_pixel: impl FnMut(u32, u32) -> [u8; 4],
) -> Vec<Tie> {
    let grid = TileGrid::new(TILE as u32).unwrap();
    let web_mercator = WebMercator::new();
    // The positions of one tile's pixels. The differing pixels come in the
    // order of their tiles.
    let mut tile: Option<(Address, Vec<[f64; 2]>)> = None;
    let mut ties = Vec::new();
    for pixel in differing {
        if tile.as_ref().is_none_or(|(held, _)| *held != pixel.tile) {
            let positions = source_positions(
                geo_transform,
                projection,
                &web_mercator,
                &tile_target(&grid, pixel.tile),
            )
            .unwrap();
            tile = Some((pixel.tile, positions));
        }
        let position = tile.as_ref().unwrap().1[pixel.row * TILE + pixel.column];
        if let Some(between) =
            tie_between(position, size, &pixel.ours, &pixel.theirs, &mut chart_pixel)
        {
            ties.push(Tie {
                pixel: *pixel,
                position,
                between,
            });
        }
    }
    ties
}

/// A tie as one line of the report.
fn tie_line(tie: &Tie) -> String {
    let Tie {
        pixel,
        position,
        between,
    } = tie;
    let color = |[red, green, blue, _]: [u8; 4]| format!("{red},{green},{blue}");
    format!(
        "tie: {} column {} row {}: viGeo {} from chart pixel ({}, {}), GDAL {} from ({}, {}); \
         the center falls at column {:.15} row {:.15} of the chart, {:.1e} of a chart pixel \
         from the {} between them",
        name(pixel.tile),
        pixel.column,
        pixel.row,
        color(pixel.ours),
        between.ours_from.0,
        between.ours_from.1,
        color(pixel.theirs),
        between.theirs_from.0,
        between.theirs_from.1,
        position[0],
        position[1],
        between.from_the_line,
        if between.at_a_corner {
            "corner"
        } else {
            "line"
        },
    )
}

/// Where a pixel of one zoom is averaged into, `zooms_down` zooms lower: the
/// tile that holds that pixel, and its column and row in the tile. A pixel
/// at column X and row Y of a zoom's grid is made from four at the zoom
/// above it, so a pixel of the highest zoom lies in the one at X >> k and
/// Y >> k of the zoom k below.
fn averaged_into(
    (z, x, y): Address,
    (column, row): (usize, usize),
    zooms_down: u8,
) -> (Address, (usize, usize)) {
    let tile = TILE as u64;
    let at_x = (u64::from(x) * tile + column as u64) >> zooms_down;
    let at_y = (u64::from(y) * tile + row as u64) >> zooms_down;
    (
        (z - zooms_down, (at_x / tile) as u32, (at_y / tile) as u32),
        ((at_x % tile) as usize, (at_y % tile) as usize),
    )
}

/// The pixels of the lower zooms that are not compared, tile by tile, as
/// column and row in the tile.
type PassedOver = BTreeMap<Address, Vec<(usize, usize)>>;

/// The pixel at each zoom down to `lowest` that is averaged from each tie.
fn passed_over_for(ties: &[Tie], lowest: u8) -> PassedOver {
    let mut passed_over = PassedOver::new();
    for tie in ties {
        let (tile, place) = (tie.pixel.tile, (tie.pixel.column, tie.pixel.row));
        for zooms_down in 1..=tile.0.saturating_sub(lowest) {
            let (tile, place) = averaged_into(tile, place, zooms_down);
            let places = passed_over.entry(tile).or_default();
            if !places.contains(&place) {
                places.push(place);
            }
        }
    }
    passed_over
}

/// These need no chart and no tiles, and run with the plain tests. They use
/// the numbers of the Kansas City sectional's one tie.
mod tie_rule {
    use super::*;

    /// The chart is 16,601 by 12,345 pixels.
    const SIZE: (u32, u32) = (16601, 12345);
    /// The center of tile 11/513/776's pixel at column 99, row 48.
    const CENTER: [f64; 2] = [16474.634489068296, 884.9999999998709];
    const OURS: [u8; 4] = [184, 152, 152, 255];
    const THEIRS: [u8; 4] = [168, 136, 136, 255];

    /// A chart whose pixels at the line between rows 884 and 885, in
    /// column 16474, have the two colors, and the rest have colors of their
    /// own that match neither. Panics for a pixel outside the chart, which
    /// the rule must never ask for.
    fn chart(column: u32, row: u32) -> [u8; 4] {
        assert!(
            column < SIZE.0 && row < SIZE.1,
            "chart pixel ({column}, {row}) is outside the chart"
        );
        match (column, row) {
            (16474, 884) => OURS,
            (16474, 885) => THEIRS,
            _ => [(column % 100) as u8, (row % 100) as u8, 7, 255],
        }
    }

    #[test]
    fn a_center_on_a_line_between_two_chart_pixels_is_a_tie() {
        let between = tie_between(CENTER, SIZE, &OURS, &THEIRS, chart).unwrap();
        assert_eq!(between.ours_from, (16474, 884));
        assert_eq!(between.theirs_from, (16474, 885));
        assert!(!between.at_a_corner);
        // 885 less the row: 1.29e-10 of a chart pixel.
        assert!((between.from_the_line - 1.29148e-10).abs() < 1e-12);
        // The same with the colors the other way round.
        let between = tie_between(CENTER, SIZE, &THEIRS, &OURS, chart).unwrap();
        assert_eq!(between.ours_from, (16474, 885));
        assert_eq!(between.theirs_from, (16474, 884));
    }

    #[test]
    fn a_center_a_little_less_than_the_tolerance_from_the_line_is_a_tie() {
        let at = [CENTER[0], 885.0 - 0.9 * POSITION_TOLERANCE];
        assert!(tie_between(at, SIZE, &OURS, &THEIRS, chart).is_some());
        let at = [CENTER[0], 885.0 + 0.9 * POSITION_TOLERANCE];
        assert!(tie_between(at, SIZE, &OURS, &THEIRS, chart).is_some());
    }

    #[test]
    fn a_center_two_millionths_from_the_line_is_no_tie() {
        let at = [CENTER[0], 885.0 - 2e-6];
        assert_eq!(tie_between(at, SIZE, &OURS, &THEIRS, chart), None);
        let at = [CENTER[0], 885.0 + 2e-6];
        assert_eq!(tie_between(at, SIZE, &OURS, &THEIRS, chart), None);
    }

    #[test]
    fn a_center_in_the_middle_of_a_chart_pixel_is_no_tie() {
        // The pixels beside it have the colors, and still it is no tie.
        let at = [16474.5, 884.5];
        assert_eq!(tie_between(at, SIZE, &OURS, &THEIRS, chart), None);
    }

    #[test]
    fn gdals_color_that_is_not_at_the_line_is_no_tie() {
        let theirs = [1, 2, 3, 255];
        assert_eq!(tie_between(CENTER, SIZE, &OURS, &theirs, chart), None);
    }

    #[test]
    fn vigeos_color_that_is_not_at_the_line_is_no_tie() {
        let ours = [1, 2, 3, 255];
        assert_eq!(tie_between(CENTER, SIZE, &ours, &THEIRS, chart), None);
    }

    #[test]
    fn a_color_that_is_beside_the_line_and_not_at_it_is_no_tie() {
        // A color of the next chart pixel along the row. The center is not
        // near a line in that direction, so that pixel does not count.
        let theirs = chart(16475, 885);
        assert_eq!(tie_between(CENTER, SIZE, &OURS, &theirs, chart), None);
    }

    #[test]
    fn a_pixel_with_no_chart_on_one_side_is_no_tie() {
        let clear = |[red, green, blue, _]: [u8; 4]| [red, green, blue, 0];
        assert_eq!(
            tie_between(CENTER, SIZE, &clear(OURS), &THEIRS, chart),
            None
        );
        assert_eq!(
            tie_between(CENTER, SIZE, &OURS, &clear(THEIRS), chart),
            None
        );
    }

    #[test]
    fn a_chart_pixel_that_is_not_opaque_does_not_count() {
        let clear = |column, row| {
            let [red, green, blue, alpha] = chart(column, row);
            [
                red,
                green,
                blue,
                if (column, row) == (16474, 885) {
                    0
                } else {
                    alpha
                },
            ]
        };
        assert_eq!(tie_between(CENTER, SIZE, &OURS, &THEIRS, clear), None);
    }

    #[test]
    fn a_line_at_the_edge_of_the_chart_is_no_tie() {
        // Each of the four edges, with the chart pixel inside it. The chart
        // pixel across the line is outside the chart, and the rule must not
        // ask for it: `chart` panics if it does. The color that is not the
        // inside pixel's is what the outside pixel would show.
        let edges = [
            ([1e-10, 200.4], (0, 200)),
            ([SIZE.0 as f64 - 1e-10, 200.4], (SIZE.0 - 1, 200)),
            ([100.4, 1e-10], (100, 0)),
            ([100.4, SIZE.1 as f64 + 1e-10], (100, SIZE.1 - 1)),
        ];
        let outside = [51, 61, 7, 255];
        for (at, (column, row)) in edges {
            let inside = chart(column, row);
            assert_eq!(tie_between(at, SIZE, &inside, &outside, chart), None);
            assert_eq!(tie_between(at, SIZE, &outside, &inside, chart), None);
        }
    }

    #[test]
    fn a_line_between_two_columns_works_the_same_as_one_between_rows() {
        let at = [500.0 + 5e-10, 300.4];
        let (west, east) = (chart(499, 300), chart(500, 300));
        let mut reads = 0;
        let read = |column, row| {
            reads += 1;
            chart(column, row)
        };
        let between = tie_between(at, SIZE, &west, &east, read).unwrap();
        assert_eq!(between.ours_from, (499, 300));
        assert_eq!(between.theirs_from, (500, 300));
        assert!(!between.at_a_corner);
        assert!((between.from_the_line - 5e-10).abs() < 1e-12);
        // Only the two pixels at the line were looked at.
        assert_eq!(reads, 2);
        // A pixel of the next row is not at the line.
        let below = chart(500, 301);
        assert_eq!(tie_between(at, SIZE, &west, &below, chart), None);
    }

    #[test]
    fn a_center_near_a_corner_has_four_chart_pixels_to_choose_from() {
        let at = [500.0 - 3e-10, 300.0 + 4e-10];
        let four = [(499, 299), (500, 299), (499, 300), (500, 300)].map(|(c, r)| chart(c, r));
        for (ours, theirs) in [(0, 3), (3, 0), (1, 2), (2, 1), (0, 1), (2, 3)] {
            let mut reads = 0;
            let read = |column, row| {
                reads += 1;
                chart(column, row)
            };
            let between = tie_between(at, SIZE, &four[ours], &four[theirs], read).unwrap();
            let place = |index: usize| [(499, 299), (500, 299), (499, 300), (500, 300)][index];
            assert_eq!(between.ours_from, place(ours));
            assert_eq!(between.theirs_from, place(theirs));
            assert!(between.at_a_corner);
            // The larger of the two distances.
            assert!((between.from_the_line - 4e-10).abs() < 1e-12);
            assert_eq!(reads, 4);
        }
        // Not a pixel next to the four.
        let beside = chart(501, 300);
        assert_eq!(tie_between(at, SIZE, &four[0], &beside, chart), None);
        assert_eq!(tie_between(at, SIZE, &beside, &four[0], chart), None);
    }

    #[test]
    fn a_position_that_is_not_a_number_is_no_tie() {
        for at in [
            [f64::NAN, CENTER[1]],
            [CENTER[0], f64::NAN],
            [f64::INFINITY, CENTER[1]],
            [CENTER[0], f64::NEG_INFINITY],
            [f64::NAN, f64::NAN],
        ] {
            assert_eq!(tie_between(at, SIZE, &OURS, &THEIRS, chart), None);
        }
    }

    #[test]
    fn a_pixel_that_does_not_differ_is_no_tie() {
        assert_eq!(tie_between(CENTER, SIZE, &OURS, &OURS, chart), None);
    }

    #[test]
    fn a_position_far_outside_the_chart_is_no_tie() {
        for at in [[-1e300, 5.0], [5.0, 1e300], [-0.5, 20.0], [20.0, -3.0]] {
            assert_eq!(tie_between(at, SIZE, &OURS, &THEIRS, chart), None);
        }
    }

    fn count(different: u64, tied: u64) -> ZoomCount {
        ZoomCount {
            compared: 339_738_624,
            different,
            tied,
            ..ZoomCount::default()
        }
    }

    #[test]
    fn the_highest_zoom_may_have_one_difference_that_is_a_tie() {
        assert_eq!(count(1, 1).verdict(11, 11), Ok(()));
        assert_eq!(count(0, 0).verdict(11, 11), Ok(()));
        assert_eq!(
            count(MAX_TIED_PIXELS, MAX_TIED_PIXELS).verdict(11, 11),
            Ok(())
        );
    }

    #[test]
    fn the_highest_zoom_may_not_have_a_difference_that_is_no_tie() {
        let why = count(2, 1).verdict(11, 11).unwrap_err();
        assert_eq!(why, "1 pixels differ and are no ties, and 0 may");
        let why = count(1, 0).verdict(11, 11).unwrap_err();
        assert_eq!(why, "1 pixels differ and are no ties, and 0 may");
    }

    #[test]
    fn the_highest_zoom_may_not_have_more_ties_than_the_most() {
        let why = count(9, 9).verdict(11, 11).unwrap_err();
        assert_eq!(why, "9 pixels differ and are ties, and 8 may");
    }

    #[test]
    fn the_passed_over_pixels_change_nothing_at_a_lower_zoom() {
        let zoom = ZoomCount {
            compared: 87_097_343,
            passed_over: 1,
            ..ZoomCount::default()
        };
        assert_eq!(zoom.verdict(10, 11), Ok(()));
        // And the thresholds there are what they were.
        let zoom = ZoomCount {
            different: 1,
            largest: 2,
            higher: 1,
            ..zoom
        };
        assert!(zoom.verdict(10, 11).is_err());
        assert_eq!(zoom.verdict(9, 11), Ok(()));
    }

    #[test]
    fn the_pixel_a_tie_is_averaged_into_is_found_at_each_zoom() {
        // Column 99 and row 48 of tile 11/513/776 is column 262,755 and
        // row 397,360 of zoom 11's grid.
        let from = ((11, 513, 776), (99, 48));
        assert_eq!(
            averaged_into(from.0, from.1, 1),
            ((10, 256, 388), (305, 24))
        );
        assert_eq!(averaged_into(from.0, from.1, 6), ((5, 8, 12), (9, 64)));
        // Two tiles side by side go into one tile a zoom down, a half each:
        // the right one into its right half.
        assert_eq!(
            averaged_into((11, 1027, 0), (511, 511), 1),
            ((10, 513, 0), (511, 255))
        );
        assert_eq!(
            averaged_into((11, 1027, 1), (0, 0), 1),
            ((10, 513, 0), (256, 256))
        );
    }

    fn tie_at(column: usize, row: usize) -> Tie {
        Tie {
            pixel: Differing {
                tile: (11, 513, 776),
                column,
                row,
                ours: OURS,
                theirs: THEIRS,
            },
            position: CENTER,
            between: tie_between(CENTER, SIZE, &OURS, &THEIRS, chart).unwrap(),
        }
    }

    #[test]
    fn a_tie_is_passed_over_at_every_lower_zoom_once() {
        let passed_over = passed_over_for(&[tie_at(99, 48)], 5);
        assert_eq!(passed_over.len(), 6);
        assert_eq!(passed_over[&(10, 256, 388)], vec![(305, 24)]);
        assert_eq!(passed_over[&(5, 8, 12)], vec![(9, 64)]);
        assert!(passed_over.keys().all(|tile| (5..=10).contains(&tile.0)));
        // A pixel beside it goes into the same pixel one zoom down, which
        // is passed over once.
        let passed_over = passed_over_for(&[tie_at(99, 48), tie_at(98, 48)], 5);
        assert_eq!(passed_over[&(10, 256, 388)], vec![(305, 24)]);
        // A chart whose lowest zoom is higher has fewer.
        assert_eq!(passed_over_for(&[tie_at(99, 48)], 9).len(), 2);
        assert!(passed_over_for(&[], 5).is_empty());
    }

    #[test]
    fn a_tie_is_told_in_one_line() {
        assert_eq!(
            tie_line(&tie_at(99, 48)),
            "tie: 11/513/776 column 99 row 48: viGeo 184,152,152 from chart pixel \
             (16474, 884), GDAL 168,136,136 from (16474, 885); the center falls at column \
             16474.634489068295807 row 884.999999999870852 of the chart, 1.3e-10 of a chart \
             pixel from the line between them"
        );
    }
}

// Comparing the tiles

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
    /// The differing pixels of the highest zoom, the first
    /// [`DIFFERING_KEPT`] of them, as the tiles are.
    differing: Vec<Differing>,
    /// Those of them that are ties. Merged charts have none.
    ties: Vec<Tie>,
}

impl Comparison {
    /// Compares the tiles in `tiles` that both sides have, and adds them to
    /// the counts. The pixels in `passed_over` are not compared.
    fn compare(
        &mut self,
        vigeo: &VigeoFile,
        gdal: &BTreeMap<Address, PathBuf>,
        tiles: &[Address],
        passed_over: &PassedOver,
    ) {
        let top = self.vigeo_zooms.1;
        for &tile in tiles {
            let Some(theirs_file) = gdal.get(&tile) else {
                continue;
            };
            self.shared += 1;
            let ours = decode(&(vigeo.read)(tile), &format!("viGeo's {}", name(tile)));
            let theirs = decode(
                &fs::read(theirs_file).unwrap(),
                &theirs_file.display().to_string(),
            );
            let pixel = |pixels: &[u8], x: usize, y: usize| {
                let at = (y * TILE + x) * 4;
                [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
            };
            let skipped: &[(usize, usize)] = passed_over.get(&tile).map_or(&[], Vec::as_slice);
            let as_they_are = self.as_they_are.entry(tile.0).or_default();
            let moved_east = self.moved_east.entry(tile.0).or_default();
            let moved_south = self.moved_south.entry(tile.0).or_default();
            as_they_are.tiles += 1;
            let before = as_they_are.different;
            for y in 0..TILE {
                for x in 0..TILE {
                    let (ours_here, theirs_here) = (pixel(&ours, x, y), pixel(&theirs, x, y));
                    if !skipped.is_empty() && skipped.contains(&(x, y)) {
                        as_they_are.passed_over += 1;
                    } else if as_they_are.add(&ours_here, &theirs_here)
                        && tile.0 == top
                        && self.differing.len() < DIFFERING_KEPT
                    {
                        self.differing.push(Differing {
                            tile,
                            column: x,
                            row: y,
                            ours: ours_here,
                            theirs: theirs_here,
                        });
                    }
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
                self.tiles_that_differ.push((tile, different));
            }
        }
    }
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
        differing: Vec::new(),
        ties: Vec::new(),
    };

    // The highest zoom comes first, because its ties decide which pixels of
    // the lower zooms are passed over.
    let top = vigeo.zooms.1;
    let (highest, lower): (Vec<Address>, Vec<Address>) =
        vigeo.tiles.iter().partition(|tile| tile.0 == top);
    comparison.compare(&vigeo, &gdal, &highest, &PassedOver::new());
    // The chart is opened only when something differs. Merged charts have
    // no ties: the rule is made for one chart, and merged charts are held to
    // the threshold with no allowance.
    if !comparison.differing.is_empty() && sample().parts.is_empty() {
        comparison.ties = ties_among(&comparison.differing);
        if let Some(count) = comparison.as_they_are.get_mut(&top) {
            count.tied = comparison.ties.len() as u64;
        }
    }
    let passed_over = passed_over_for(&comparison.ties, vigeo.zooms.0);
    comparison.compare(&vigeo, &gdal, &lower, &passed_over);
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

/// Whether the sample chart lies across the 180 degree meridian, by its
/// `sheet` line in the chart list. Merged charts do not: the tiler refuses to
/// merge a chart that crosses.
fn sample_crosses_the_meridian() -> bool {
    if !sample().parts.is_empty() {
        return false;
    }
    let name = Path::new(sample().file).file_stem().unwrap();
    vigeo_faa_charts::chart_named(name.to_str().unwrap())
        .and_then(|chart| chart.sheet)
        .is_some_and(|sheet| crosses_the_meridian(&sheet))
}

#[test]
#[ignore = "needs viGeo's tiles: run scripts/compare.sh"]
fn the_header_of_a_chart_across_the_meridian_has_the_whole_width_and_its_middle() {
    if !sample_crosses_the_meridian() {
        println!("bounds: passed over, the chart does not cross the 180 degree meridian");
        return;
    }
    let vigeo = vigeo_file();
    let [west, south, east, north] = vigeo.bounds;
    println!(
        "bounds: the header gives {west} to {east} east and {south} to {north} north, \
         with its center at {} east and {} north",
        vigeo.center[0], vigeo.center[1]
    );
    // The header has room for a box in order only, so a box that crosses the
    // meridian gets the whole width of the map.
    assert_eq!((west, east), (-180.0, 180.0));
    // The center is the middle of the chart that is covered, which lies on the
    // sheet: between the sheet's most western and most eastern longitude,
    // with the longitudes east of the meridian taken as more than 180.
    let name = Path::new(sample().file).file_stem().unwrap();
    let chart = vigeo_faa_charts::chart_named(name.to_str().unwrap()).unwrap();
    let sheet = chart.sheet.unwrap();
    let across = |longitude: f64| {
        if longitude < 0.0 {
            longitude + 360.0
        } else {
            longitude
        }
    };
    let longitudes = sheet.corners.map(|corner| across(corner[0]));
    let latitudes = sheet.corners.map(|corner| corner[1]);
    let range = |values: [f64; 4]| {
        (
            values.into_iter().fold(f64::INFINITY, f64::min),
            values.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let (first, last) = range(longitudes);
    let centered = across(vigeo.center[0]);
    assert!(
        (first..=last).contains(&centered),
        "the center, {centered} east, is not on the sheet, from {first} to {last} east"
    );
    let (south_most, north_most) = range(latitudes);
    assert!(
        (south_most..=north_most).contains(&vigeo.center[1]),
        "the center, {} north, is not on the sheet, from {south_most} to {north_most} north",
        vigeo.center[1]
    );
    assert!(south < north);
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
    // The first line is read by scripts/cycle-chart.sh, from "pixels: " to
    // its end, for the manifest. Add to its end only.
    println!(
        "pixels: {} of {} differ from GDAL's{in_tiles}; {} of them have chart on one side only, \
         and {} at the highest zoom are ties between two chart pixels",
        all(|zoom| zoom.different),
        all(|zoom| zoom.compared),
        all(|zoom| zoom.chart_on_one_side),
        all(|zoom| zoom.tied)
    );
    if let Some(joined) = joined_above(top) {
        println!(
            "  the charts are joined at zoom {joined}, which the file does not have: zoom {top} \
             is averaged from it, and is held as the highest zoom all the same"
        );
    }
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
        // The ties are found in the tiles as they are, never in the moved ones.
        for tie in &comparison.ties {
            println!("  {}", tie_line(tie));
        }
        if !comparison.ties.is_empty() {
            let passed_over: u64 = counts.values().map(|zoom| zoom.passed_over).sum();
            println!(
                "  passed over at the lower zooms: {passed_over} pixels that are averaged from a tie"
            );
        }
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
    let mut gdal = tiles_in(&gdal_folder());
    // For charts of different scales GDAL also made the zoom they are joined
    // at, above the highest one viGeo writes. So its average of that zoom is
    // held against viGeo's as well.
    if let Some(above) = gdal_above() {
        gdal.extend(tiles_in(&above));
    }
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
/// is read and remade. `highest` is the highest zoom of the file.
fn snapshot_heading(sample: &Sample, highest: u8) -> String {
    let parts: Vec<&Sample> = sample.parts.iter().map(|part| sample_named(part)).collect();
    // Merged charts of two editions have each its own in the heading.
    let two_editions = parts.windows(2).any(|two| two[0].edition != two[1].edition);
    let whose = if two_editions {
        let each: Vec<String> = parts
            .iter()
            .map(|part| format!("{} of edition {}", part.name, part.edition))
            .collect();
        format!(
            "# viGeo's tiles for the sample {}:\n\
             # {},\n\
             # merged, as \"vigeo tile\" writes them with --max-zoom {highest}. One line per\n\
             # tile: zoom/column/row, then a checksum of the tile's PNG bytes (FNV-1a,\n\
             # 64 bits). The last line is for the PMTiles file as a whole: its length in\n\
             # bytes, then its checksum.\n",
            sample.name,
            each.join(" and ")
        )
    } else {
        format!(
            "# viGeo's tiles for the sample {}, edition {}, as \"vigeo tile\"\n\
             # writes them with its defaults. One line per tile: zoom/column/row, then a\n\
             # checksum of the tile's PNG bytes (FNV-1a, 64 bits). The last line is for\n\
             # the PMTiles file as a whole: its length in bytes, then its checksum.\n",
            sample.name, sample.edition
        )
    };
    format!(
        "{whose}# Remade with: VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh {}\n",
        sample.name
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
        let mut text = snapshot_heading(sample(), vigeo.zooms.1);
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

/// Whether a chart's sheet lies across the 180 degree meridian: the
/// longitudes of its corners lie more than 180 degrees apart, as 177 east and
/// 172 west do. The chart list gives such a chart's longitudes as they are on
/// the sheet, those east of the meridian negative, and a sheet is far
/// narrower than half the world, so only a sheet with corners on both sides
/// of the meridian has that. How the sheet lies in its file does not matter:
/// an IFR chart may lie turned so far that its upper left corner is east of
/// its upper right one. This is read from the `sheet` line alone, apart from
/// the code that tiles.
fn crosses_the_meridian(sheet: &Sheet) -> bool {
    let longitudes = sheet.corners.map(|corner| corner[0]);
    let west = longitudes.iter().copied().fold(f64::INFINITY, f64::min);
    let east = longitudes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    east - west > 180.0
}

/// The sample chart's crop boundary on a zoom's grid of pixels. It is
/// placed there by this file's own formulas, apart from the code that
/// crops.
///
/// A chart that crosses the 180 degree meridian has its boundary placed past
/// the grid's east edge: a longitude west of 0 is taken as more than 180, so
/// the boundary is one piece. The tiles east of the meridian, at the small
/// columns of the grid, are then moved by one width of the grid: see
/// [`PixelBoundary::along`].
#[derive(Clone)]
struct PixelBoundary {
    /// The limits. A side without one lies at the edge of the grid, which for
    /// a chart that crosses the meridian is a second width of the grid away.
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
    /// The width of the grid in pixels, and whether the chart crosses the
    /// 180 degree meridian.
    world: f64,
    across: bool,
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
        let across = chart.sheet.as_ref().is_some_and(crosses_the_meridian);
        PixelBoundary::of(&chart.boundary, across, z)
    }

    /// A boundary on the grid of one zoom. `across` says that the chart it
    /// belongs to crosses the 180 degree meridian.
    fn of(boundary: &Boundary, across: bool, z: u8) -> PixelBoundary {
        let side = f64::from(1u32 << z) * TILE as f64;
        // On the grid of a chart across the meridian, east of it comes after
        // the grid's east edge.
        let place = |longitude: f64| {
            if across && longitude < 0.0 {
                longitude + 360.0
            } else {
                longitude
            }
        };
        let on_the_grid = |corners: &Vec<[f64; 2]>| -> Vec<[f64; 2]> {
            corners
                .iter()
                .map(|[longitude, latitude]| pixel_position(place(*longitude), *latitude, z))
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
                .map_or(0.0, |west| pixel_position(place(west), 0.0, z)[0]),
            south: boundary
                .south
                .map_or(side, |south| pixel_position(0.0, south, z)[1]),
            east: boundary
                .east
                .map_or(if across { 2.0 * side } else { side }, |east| {
                    pixel_position(place(east), 0.0, z)[0]
                }),
            north: boundary
                .north
                .map_or(0.0, |north| pixel_position(0.0, north, z)[1]),
            cutouts: boundary.cutouts.iter().map(on_the_grid).collect(),
            world: side,
            across,
        }
    }

    /// Where a position on the tiles' own grid lies on the boundary's. A
    /// chart across the 180 degree meridian has its tiles east of the
    /// meridian at the grid's small columns, and its boundary past the
    /// grid's east edge, so those are moved by one width of the grid. Every
    /// other position stays where it is.
    fn along(&self, x: f64) -> f64 {
        if self.across && x < self.world / 2.0 {
            x + self.world
        } else {
            x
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
            self.along(f64::from(column) * TILE as f64),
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
            let x = listed.along(column as f64 * TILE as f64 + (index % TILE) as f64 + 0.5);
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

/// The places measured on the charts' sheets. The file itself says how it
/// is written.
const PLACES: &str = include_str!("reference/places.txt");

/// A place on a sheet: what it is, its longitude and its latitude.
type Place = (&'static str, f64, f64);

/// The places measured on one chart's sheet, by the chart's name in the
/// chart list: those that are not part of the chart's body, and those that
/// are and lie close to its boundary. Both are empty for a chart the file
/// does not have.
fn places_of(chart: &str) -> (Vec<Place>, Vec<Place>) {
    let (mut gone, mut kept) = (Vec::new(), Vec::new());
    let mut ours = false;
    for line in PLACES.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.splitn(2, ' ');
        let word = words.next().unwrap();
        let rest = words.next().unwrap_or("").trim();
        if word == "chart" {
            ours = rest == chart;
            continue;
        }
        // A longitude, a latitude, and then what the place is.
        let mut parts = rest.splitn(3, ' ');
        let mut number = || -> f64 {
            parts
                .next()
                .and_then(|part| part.parse().ok())
                .unwrap_or_else(|| panic!("places.txt: no position in {line:?}"))
        };
        let (longitude, latitude) = (number(), number());
        let what = parts.next().map_or("", str::trim);
        assert!(
            !what.is_empty(),
            "places.txt: {line:?} does not say what it is"
        );
        let list = match word {
            "gone" => &mut gone,
            "kept" => &mut kept,
            _ => panic!("places.txt: {line:?} starts with no word of the file's"),
        };
        if ours {
            list.push((what, longitude, latitude));
        }
    }
    (gone, kept)
}

/// The names of the charts that have places in the file.
fn charts_with_places() -> Vec<&'static str> {
    PLACES
        .lines()
        .filter_map(|line| line.trim().strip_prefix("chart "))
        .map(str::trim)
        .collect()
}

/// The places measured on the sample chart's sheet.
fn places() -> (Vec<Place>, Vec<Place>) {
    let name = Path::new(sample().file).file_stem().unwrap();
    places_of(name.to_str().unwrap())
}

/// This one needs no chart and no tiles, and runs with the plain tests.
#[test]
fn every_chart_of_the_cycle_has_places_measured_on_its_sheet() {
    let listed = vigeo_faa_charts::charts();
    for chart in listed.iter().filter(|chart| chart.served.is_some()) {
        let (gone, kept) = places_of(&chart.name);
        assert!(
            !gone.is_empty() && !kept.is_empty(),
            "{} has {} places that must be gone and {} that must be kept in reference/places.txt",
            chart.name,
            gone.len(),
            kept.len()
        );
        for (what, longitude, latitude) in gone.iter().chain(&kept) {
            assert!(
                (-180.0..=180.0).contains(longitude) && (-90.0..=90.0).contains(latitude),
                "{}: {what} is at no longitude and latitude",
                chart.name
            );
        }
    }
    let with_places = charts_with_places();
    for name in &with_places {
        assert!(
            listed.iter().any(|chart| chart.name == *name),
            "reference/places.txt has places for {name}, which is no chart of the list"
        );
        assert_eq!(
            with_places.iter().filter(|other| other == &name).count(),
            1,
            "reference/places.txt has {name} twice"
        );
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
    for (what, longitude, latitude) in &not_chart {
        assert!(
            !shows_chart(*longitude, *latitude),
            "{what} is in the tiles"
        );
    }
    for (what, longitude, latitude) in &chart {
        assert!(shows_chart(*longitude, *latitude), "{what} is cut away");
    }
    println!(
        "boundary: {} places off the chart's body are gone, and {} beside them are there",
        not_chart.len(),
        chart.len()
    );
}

/// These need no chart and no tiles, and run with the plain tests: the
/// boundary of a chart across the 180 degree meridian, placed on the grid by
/// this file's own formulas.
mod across_the_meridian {
    use super::*;

    /// The Western Aleutian Islands sectional's east sheet, the one chart of
    /// the list that crosses the meridian.
    const EAST: &str = "Western Aleutian Islands East SEC";

    /// The zoom the tests place the boundary on: full detail for a sectional.
    const Z: u8 = 11;

    fn sheet(corners: [[f64; 2]; 4]) -> Sheet {
        Sheet {
            width: 16000,
            height: 6000,
            corners,
        }
    }

    #[test]
    fn a_sheet_with_corners_on_both_sides_of_the_meridian_crosses() {
        // From 177 east across the meridian to 172 west.
        let across = sheet([[177.2, 53.2], [-172.3, 53.2], [-172.6, 50.8], [177.4, 50.8]]);
        assert!(crosses_the_meridian(&across));
        // The same sheet, lying in its file with north to the right.
        let across = sheet([[177.4, 50.8], [177.2, 53.2], [-172.3, 53.2], [-172.6, 50.8]]);
        assert!(crosses_the_meridian(&across));
        // A sheet that ends on the meridian itself, and one that starts there.
        let ends = sheet([[170.0, 53.2], [179.9, 53.2], [179.9, 50.8], [170.0, 50.8]]);
        let starts = sheet([
            [-179.9, 53.2],
            [-170.0, 53.2],
            [-170.0, 50.8],
            [-179.9, 50.8],
        ]);
        assert!(!crosses_the_meridian(&ends));
        assert!(!crosses_the_meridian(&starts));
        // The Washington sectional's sheet, and a sheet that lies turned.
        let washington = sheet([[-79.9, 40.2], [-71.6, 40.2], [-71.9, 35.5], [-79.7, 35.5]]);
        let turned = sheet([
            [-155.0, 22.0],
            [-154.0, 23.0],
            [-155.0, 24.0],
            [-156.0, 23.0],
        ]);
        assert!(!crosses_the_meridian(&washington));
        assert!(!crosses_the_meridian(&turned));
        // The sheet of the IFR chart L-2, which lies turned by 80 degrees:
        // both of its left corners are east of its right corners.
        let turned = sheet([
            [-123.752973, 36.213497],
            [-125.180980, 43.504634],
            [-121.531715, 43.870718],
            [-120.460906, 36.544261],
        ]);
        assert!(!crosses_the_meridian(&turned));
    }

    #[test]
    fn only_the_east_sheet_of_the_chart_list_crosses_the_meridian() {
        let mut crossing = Vec::new();
        let mut with_sheets = 0;
        for chart in vigeo_faa_charts::charts() {
            if let Some(sheet) = &chart.sheet {
                with_sheets += 1;
                if crosses_the_meridian(sheet) {
                    crossing.push(chart.name);
                }
            }
        }
        assert!(with_sheets >= 56, "{with_sheets} charts have sheets");
        assert_eq!(crossing, [EAST]);
    }

    #[test]
    fn a_chart_across_the_meridian_has_its_boundary_past_the_grids_east_edge() {
        let chart = vigeo_faa_charts::chart_named(EAST).unwrap();
        assert!(crosses_the_meridian(&chart.sheet.unwrap()));
        let side = f64::from(1u32 << Z) * TILE as f64;
        let boundary = PixelBoundary::of(&chart.boundary, true, Z);
        // The west limit, 178 east, lies on the grid; the side with no east
        // limit runs to the edge of the grid taken twice.
        assert_eq!(boundary.west, pixel_position(178.0, 0.0, Z)[0]);
        assert!(boundary.west < side);
        assert_eq!(boundary.east, 2.0 * side);
        assert_eq!(boundary.south, pixel_position(0.0, 51.0, Z)[1]);
        // The cut-out's corners east of the meridian are past the edge, and
        // the cut-out is one piece: its corners go from near 178 east to less
        // than 10 degrees east of 180, with no jump back across the grid.
        let corners = &boundary.cutouts[0];
        let (first, last) = corners
            .iter()
            .fold((f64::INFINITY, 0.0f64), |(first, last), c| {
                (first.min(c[0]), last.max(c[0]))
            });
        assert!(first > pixel_position(177.0, 0.0, Z)[0]);
        assert!(last > side && last < pixel_position(190.0, 0.0, Z)[0]);
        assert!(
            corners.iter().any(|corner| corner[0] > side),
            "no corner of the cut-out is east of the meridian"
        );
        // The tiles east of the meridian are at the grid's small columns, and
        // are moved by one width of the grid. The others stay.
        assert_eq!(boundary.along(10.0), side + 10.0);
        assert_eq!(boundary.along(side / 2.0 - 1.0), side / 2.0 - 1.0 + side);
        assert_eq!(boundary.along(side / 2.0), side / 2.0);
        assert_eq!(boundary.along(side - 5.0), side - 5.0);
    }

    #[test]
    fn a_chart_that_does_not_cross_has_its_boundary_where_it_was() {
        // Every chart of the list, not placed as one that crosses, has each
        // limit and each corner where the grid's own formula puts it, a side
        // with no east limit at the grid's east edge, and a tile where it is.
        let side = f64::from(1u32 << Z) * TILE as f64;
        for chart in vigeo_faa_charts::charts() {
            let boundary = PixelBoundary::of(&chart.boundary, false, Z);
            let name = &chart.name;
            assert_eq!(boundary.along(10.0), 10.0, "{name}");
            assert_eq!(boundary.along(side - 10.0), side - 10.0, "{name}");
            let limits = &chart.boundary;
            assert_eq!(
                boundary.west,
                limits
                    .west
                    .map_or(0.0, |west| pixel_position(west, 0.0, Z)[0]),
                "{name}"
            );
            assert_eq!(
                boundary.east,
                limits
                    .east
                    .map_or(side, |east| pixel_position(east, 0.0, Z)[0]),
                "{name}"
            );
            assert_eq!(boundary.cutouts.len(), limits.cutouts.len(), "{name}");
            for (placed, corners) in boundary.cutouts.iter().zip(&limits.cutouts) {
                for (corner, [longitude, latitude]) in placed.iter().zip(corners) {
                    assert_eq!(*corner, pixel_position(*longitude, *latitude, Z), "{name}");
                }
            }
        }
    }

    /// The places measured on a chart's sheet, held against its boundary as
    /// this file places it, with `across` saying whether the chart crosses
    /// the meridian: each that must be gone lies outside, and each that must
    /// be there lies inside. A place has its true longitude, and a pixel of
    /// the tiles east of the meridian is moved along. The places that are not
    /// where the boundary says, each with what it is.
    fn places_off_the_boundary(name: &str, across: bool) -> Vec<String> {
        let chart = vigeo_faa_charts::chart_named(name).unwrap();
        let boundary = PixelBoundary::of(&chart.boundary, across, Z);
        let (gone, kept) = places_of(name);
        assert!(!gone.is_empty() && !kept.is_empty());
        let holds = |longitude: f64, latitude: f64| {
            let [x, y] = pixel_position(longitude, latitude, Z);
            boundary.holds(boundary.along(x), y)
        };
        let mut off = Vec::new();
        for (what, longitude, latitude) in gone {
            if holds(longitude, latitude) {
                off.push(format!("{what} is inside"));
            }
        }
        for (what, longitude, latitude) in kept {
            if !holds(longitude, latitude) {
                off.push(format!("{what} is outside"));
            }
        }
        off
    }

    #[test]
    fn the_places_of_the_east_sheet_lie_where_its_boundary_says() {
        let chart = vigeo_faa_charts::chart_named(EAST).unwrap();
        assert!(crosses_the_meridian(&chart.sheet.unwrap()));
        assert_eq!(places_off_the_boundary(EAST, true), Vec::<String>::new());
        // The check can fail: with the boundary placed as for a chart that
        // does not cross, places east of the meridian are not where it says.
        assert!(!places_off_the_boundary(EAST, false).is_empty());
    }

    /// A file of tiles made in the test: one tile of each color at zoom 3,
    /// whose map is 8 tiles wide.
    fn file_with(tiles: &[(Address, [u8; 4])]) -> VigeoFile {
        let colors: BTreeMap<Address, [u8; 4]> = tiles.iter().copied().collect();
        VigeoFile {
            tiles: colors.keys().copied().collect(),
            zooms: (3, 3),
            bounds: [-180.0, 0.0, 180.0, 1.0],
            center: [0.0, 0.0],
            read: Box::new(move |address| {
                let color = colors[&address];
                let pixels: Vec<u8> = (0..TILE * TILE).flat_map(|_| color).collect();
                vigeo_format_png::encode_rgba8(TILE as u32, TILE as u32, &pixels).unwrap()
            }),
        }
    }

    /// A picture, read back from its PNG bytes.
    struct Picture {
        width: usize,
        height: usize,
        pixels: Vec<u8>,
    }

    impl Picture {
        fn of(png: &[u8]) -> Picture {
            let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
            // A palette comes back as the colors it stands for, with the
            // alpha of its transparency chunk where it has one.
            decoder.set_transformations(png::Transformations::EXPAND);
            let mut reader = decoder.read_info().unwrap();
            let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut pixels).unwrap();
            pixels.truncate(info.buffer_size());
            let pixels = match info.color_type {
                png::ColorType::Rgba => pixels,
                png::ColorType::Rgb => pixels
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|&[red, green, blue]| [red, green, blue, 255])
                    .collect(),
                other => panic!("a picture is {other:?}, not a palette or full color"),
            };
            Picture {
                width: info.width as usize,
                height: info.height as usize,
                pixels,
            }
        }

        /// The pixel at a column and a row.
        fn at(&self, column: usize, row: usize) -> [u8; 4] {
            let at = (row * self.width + column) * 4;
            [
                self.pixels[at],
                self.pixels[at + 1],
                self.pixels[at + 2],
                self.pixels[at + 3],
            ]
        }
    }

    #[test]
    fn a_picture_of_a_chart_across_the_meridian_is_in_one_piece() {
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        // Two tiles of zoom 3 on one row: the last column, west of the
        // meridian, and the first, east of it.
        let file = file_with(&[((3, 7, 2), red), ((3, 0, 2), blue)]);
        let picture = Picture::of(&picture_of_the_whole(&file, 3, true));
        // Two tiles wide and one high, with 8 pixels of nothing all round.
        assert_eq!((picture.width, picture.height), (2 * TILE + 16, TILE + 16));
        assert_eq!(picture.at(8, 8), red);
        assert_eq!(picture.at(8 + TILE - 1, 8 + TILE - 1), red);
        assert_eq!(picture.at(8 + TILE, 8), blue);
        assert_eq!(picture.at(8 + 2 * TILE - 1, 8 + TILE - 1), blue);
        assert_eq!(picture.at(0, 0)[3], 0);
        // Taken as the map's own grid, the same tiles lie the whole width of
        // the map apart, as they do for a chart that does not cross.
        let picture = Picture::of(&picture_of_the_whole(&file, 3, false));
        assert_eq!(picture.width, 8 * TILE + 16);
        assert_eq!(picture.at(8, 8), blue);
        assert_eq!(picture.at(8 + 7 * TILE, 8), red);
        // Tiles that all lie west of the meridian are shown in the order of
        // the map, whether or not the chart is taken as one that crosses.
        let file = file_with(&[((3, 5, 2), red), ((3, 6, 2), blue)]);
        for across in [false, true] {
            let picture = Picture::of(&picture_of_the_whole(&file, 3, across));
            assert_eq!(picture.width, 2 * TILE + 16);
            assert_eq!(picture.at(8, 8), red);
            assert_eq!(picture.at(8 + TILE, 8), blue);
        }
    }

    #[test]
    fn the_columns_of_a_chart_across_the_meridian_come_one_after_the_other() {
        // At zoom 3: columns 4 to 7 are west of the meridian, 0 to 3 east.
        assert_eq!(
            [6, 7, 0, 1].map(|column| column_along(column, 3, true)),
            [6, 7, 8, 9]
        );
        assert_eq!(
            [6, 7, 0, 1].map(|column| column_along(column, 3, false)),
            [6, 7, 0, 1]
        );
        // The first zoom has one column on each side of the meridian.
        assert_eq!(column_along(0, 1, true), 2);
        assert_eq!(column_along(1, 1, true), 1);
    }

    #[test]
    fn the_places_of_the_west_sheet_lie_where_its_boundary_says() {
        let name = "Western Aleutian Islands West SEC";
        let chart = vigeo_faa_charts::chart_named(name).unwrap();
        assert!(!crosses_the_meridian(&chart.sheet.unwrap()));
        assert_eq!(places_off_the_boundary(name, false), Vec::<String>::new());
    }
}

// Memory

/// The most memory the tiler may hold while it tiles a sectional, by its
/// own count, in megabytes. The owner set it on 2026-12-01, after the first
/// parallel runs measured 198 MB on 16 threads and 105 MB on 8, with tiles
/// of 256 pixels.
const MEMORY_BUDGET_MB: f64 = 256.0;

/// The most threads the tiler takes by itself at the default tile size. The
/// comparison's run is made with this many, which is where it holds the most
/// memory within the budget.
const MOST_THREADS: u32 = 8;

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
    // A tile's pixels alone are a megabyte.
    assert!(held > 1.0, "{summary}");
    assert!(
        held <= MEMORY_BUDGET_MB,
        "the tiler held {held} MB, over its budget of {MEMORY_BUDGET_MB} MB"
    );
}

// Pictures

/// Where the pictures of the zoom levels are centered: Washington National
/// Airport, by its longitude and latitude.
const PICTURE_CENTER: (f64, f64) = (-77.037721, 38.851440);

/// The width and height of a picture, in pixels. It does not follow the tile
/// size, so that the pictures keep their pixels.
const PICTURE: usize = 512;

/// A rectangle of the map at one zoom, cut out of viGeo's tiles as they
/// are: red, green, blue and alpha. `left` and `top` are its corner on the
/// zoom's grid of pixels. Where the file has no tile, it is transparent.
fn pixels_at(vigeo: &VigeoFile, z: u8, corner: (usize, usize), size: (usize, usize)) -> Vec<u8> {
    pixels_at_across(vigeo, z, corner, size, false)
}

/// Where a tile column lies on the grid of a chart that crosses the 180
/// degree meridian when that grid is taken twice side by side: the columns
/// east of the meridian, the small ones, come after the last column of the
/// map. Any other chart's columns stay where they are.
fn column_along(column: u32, z: u8, across: bool) -> u32 {
    if across && column < (1u32 << z) / 2 {
        column + (1u32 << z)
    } else {
        column
    }
}

/// The same for a rectangle on that grid taken twice, when `across` is set:
/// a column beyond the map's last one is the column that many places along
/// from the first.
fn pixels_at_across(
    vigeo: &VigeoFile,
    z: u8,
    (left, top): (usize, usize),
    (width, height): (usize, usize),
    across: bool,
) -> Vec<u8> {
    let mut tiles: BTreeMap<(u32, u32), Option<Vec<u8>>> = BTreeMap::new();
    let mut pixels = vec![0u8; width * height * 4];
    for line in 0..height {
        for pixel in 0..width {
            let (at_x, at_y) = (left + pixel, top + line);
            let tile = ((at_x / TILE) as u32, (at_y / TILE) as u32);
            let decoded = tiles.entry(tile).or_insert_with(|| {
                let column = if across { tile.0 % (1u32 << z) } else { tile.0 };
                let address = (z, column, tile.1);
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

/// The whole chart at one zoom as the tiles show it: the pixels of the tiles
/// that hold chart, with the corner they start at on the zoom's grid.
struct Whole {
    corner: (usize, usize),
    size: (usize, usize),
    block: Vec<u8>,
    /// The first and the last column and row of pixels that show chart, in
    /// the block.
    first: (usize, usize),
    last: (usize, usize),
}

impl Whole {
    /// How many blocks of `side` pixels, laid on the zoom's grid, the chart
    /// reaches into, along the columns and along the rows.
    fn blocks_of(&self, side: usize) -> (usize, usize) {
        let span = |first: usize, last: usize, corner: usize| {
            (corner + last) / side - (corner + first) / side + 1
        };
        (
            span(self.first.0, self.last.0, self.corner.0),
            span(self.first.1, self.last.1, self.corner.1),
        )
    }
}

/// The whole chart at one zoom as the tiles show it. A chart that crosses the
/// 180 degree meridian, with `across` set, is shown in one piece: the tiles
/// east of the meridian come after the west ones.
fn whole_chart(vigeo: &VigeoFile, z: u8, across: bool) -> Whole {
    let at_zoom: Vec<&Address> = vigeo.tiles.iter().filter(|tile| tile.0 == z).collect();
    let columns = at_zoom
        .iter()
        .map(|tile| column_along(tile.1, z, across) as usize);
    let rows = at_zoom.iter().map(|tile| tile.2 as usize);
    let corner = (
        columns.clone().min().unwrap() * TILE,
        rows.clone().min().unwrap() * TILE,
    );
    let size = (
        (columns.max().unwrap() + 1) * TILE - corner.0,
        (rows.max().unwrap() + 1) * TILE - corner.1,
    );
    let block = pixels_at_across(vigeo, z, corner, size, across);

    // The box around the pixels that show chart.
    let shown = |pixel: usize, line: usize| block[(line * size.0 + pixel) * 4 + 3] != 0;
    let lines: Vec<usize> = (0..size.1)
        .filter(|line| (0..size.0).any(|pixel| shown(pixel, *line)))
        .collect();
    let pixels: Vec<usize> = (0..size.0)
        .filter(|pixel| (0..size.1).any(|line| shown(*pixel, line)))
        .collect();
    Whole {
        corner,
        size,
        block,
        first: (pixels[0], lines[0]),
        last: (pixels[pixels.len() - 1], lines[lines.len() - 1]),
    }
}

/// The whole chart at one zoom as the tiles show it, with a few pixels of
/// nothing around it, written as one PNG file.
fn picture_of_the_whole(vigeo: &VigeoFile, z: u8, across: bool) -> Vec<u8> {
    const AROUND: usize = 8;
    let Whole {
        size,
        block,
        first,
        last,
        ..
    } = whole_chart(vigeo, z, across);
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
    if !sample().parts.is_empty() && sample().name != PICTURED_PAIR {
        println!("pictures: none is kept of the whole of these merged tiles");
        return;
    }
    let vigeo = vigeo_file();
    let (lowest, top) = vigeo.zooms;
    // The whole chart at the highest of the two lowest zooms at which it
    // lies in no more than four blocks of 256 pixels across and three
    // down, so that the picture stays small. That is how far out the
    // pictures were taken when a tile was 256 pixels wide, and the blocks
    // keep them there. For the Washington sectional, one corner at full
    // detail as well.
    const BLOCK: usize = 256;
    let across = sample_crosses_the_meridian();
    let fits = |z: u8| {
        let (along, down) = whole_chart(&vigeo, z, across).blocks_of(BLOCK);
        along <= 4 && down <= 3
    };
    let z = (lowest..=(lowest + 1).min(top))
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
        &picture_of_the_whole(&vigeo, z, across),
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

// The two tile sizes

/// viGeo's tiles of 256 pixels, one PMTiles file: the same chart or charts
/// as the default tiles, which `scripts/compare.sh` makes beside them.
fn small_path() -> PathBuf {
    let path = compare_folder().join("vigeo-256.pmtiles");
    assert!(
        path.is_file(),
        "{} is missing: run scripts/compare.sh",
        path.display()
    );
    path
}

/// The default tiles held against the tiles of 256 pixels, as they are and
/// with the smaller ones one tile too far east.
struct TileSizes {
    /// The lowest and the highest zoom of each set.
    zooms: (u8, u8),
    small_zooms: (u8, u8),
    as_they_are: Regrouping,
    too_far_east: Regrouping,
}

static TILE_SIZES: LazyLock<TileSizes> = LazyLock::new(|| {
    let large = vigeo_file();
    let small = pmtiles_file(&small_path());
    let held = |east: u32| {
        regroup(
            &large.tiles,
            &small.tiles,
            TILE,
            east,
            |tile| decode(&(large.read)(tile), &format!("viGeo's {}", name(tile))),
            |tile| {
                let what = format!("viGeo's {} of {SMALL_TILE} pixels", name(tile));
                decode_sized(&(small.read)(tile), &what, SMALL_TILE)
            },
        )
    };
    TileSizes {
        zooms: large.zooms,
        small_zooms: small.zooms,
        as_they_are: held(0),
        too_far_east: held(1),
    }
});

#[test]
#[ignore = "needs both sets of viGeo's tiles: run scripts/compare.sh"]
fn the_tiles_of_256_pixels_are_the_default_tiles_regrouped() {
    if !pinned_edition("tile sizes") {
        return;
    }
    let sizes = &*TILE_SIZES;
    let found = &sizes.as_they_are;
    println!(
        "tile sizes: {} tiles of {TILE} pixels are each the four of {SMALL_TILE} pixels one zoom \
         finer, laid two by two, from {} tiles of {SMALL_TILE}, {} of them with a tile of the four \
         missing; {} tiles at zoom {} of the {SMALL_TILE} set have no larger tile and are left out",
        found.tiles,
        found.small_tiles,
        found.partly_empty,
        found.left_out.len(),
        sizes.small_zooms.0
    );
    assert!(found.tiles > 0, "there are no tiles to compare");
    // The smaller set has the zooms of the default set and one finer. Its
    // lowest zoom is the one that is left out.
    assert_eq!(sizes.small_zooms, (sizes.zooms.0, sizes.zooms.1 + 1));
    assert!(
        !found.left_out.is_empty()
            && found
                .left_out
                .iter()
                .all(|tile| tile.0 == sizes.small_zooms.0),
        "{}",
        names(&found.left_out)
    );
    assert!(
        found.only_large.is_empty() && found.only_small.is_empty(),
        "only the tiles of {TILE} pixels have {}, only the tiles of {SMALL_TILE} pixels say {}",
        names(&found.only_large),
        names(&found.only_small)
    );
    assert_eq!(
        found.different,
        0,
        "{} of {} pixels differ, in {}",
        found.different,
        found.pixels,
        names(&found.tiles_that_differ)
    );
}

#[test]
#[ignore = "needs both sets of viGeo's tiles: run scripts/compare.sh"]
fn the_tiles_of_256_pixels_one_tile_too_far_east_are_noticed() {
    if !pinned_edition("tile sizes, one tile off") {
        return;
    }
    let moved = &TILE_SIZES.too_far_east;
    println!(
        "tile sizes, one tile too far east: {} of {} pixels differ, in {} tiles, and {} tiles are \
         in one set only",
        moved.different,
        moved.pixels,
        moved.tiles_that_differ.len(),
        moved.only_large.len() + moved.only_small.len()
    );
    assert!(
        !moved.holds(),
        "the check of the tile sizes passes with the tiles of {SMALL_TILE} pixels one tile too far east"
    );
}

// Merged charts

/// The merged charts whose tiles are shown in pictures: the whole of them,
/// and their seam.
const PICTURED_PAIR: &str = "washington+new-york";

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

/// Where one of the merged charts tiled by itself is: the file
/// `scripts/compare.sh` leaves beside the merged one.
fn own_path(chart: &Sample) -> PathBuf {
    let path = compare_folder().join(format!("vigeo-{}.pmtiles", chart.name));
    assert!(
        path.is_file(),
        "{} is missing: run scripts/compare.sh {}",
        path.display(),
        sample().name
    );
    path
}

/// One of the merged charts tiled by itself. The chart must be of the edition
/// the snapshot belongs to.
fn own_file(chart: &Sample) -> VigeoFile {
    common::file_of(chart, chart.file);
    pmtiles_file(&own_path(chart))
}

/// The highest zoom of one of the merged charts tiled by itself, which is its
/// own full detail, from its file's header.
fn own_zoom(chart: &Sample) -> u8 {
    PmTilesReader::new_with_path(own_path(chart))
        .unwrap()
        .get_header()
        .max_zoom
}

/// The zoom at which merged charts of different scales are joined, when it
/// is above `written`, the highest zoom of the merged file: the finest of the
/// charts' own highest zooms, read from their own files. `None` for one chart
/// and for charts of one scale.
fn joined_above(written: u8) -> Option<u8> {
    let parts = sample().parts.iter();
    let joined = parts.map(|part| own_zoom(sample_named(part))).max()?;
    (joined > written).then_some(joined)
}

/// GDAL's tiles above the highest zoom that viGeo writes, which
/// `scripts/compare.sh` keeps apart for merged charts whose full detail is at
/// different zooms. `None` for any other sample.
fn gdal_above() -> Option<PathBuf> {
    let zooms: BTreeSet<u8> = sample()
        .parts
        .iter()
        .map(|part| own_zoom(sample_named(part)))
        .collect();
    if zooms.len() < 2 {
        return None;
    }
    let folder = compare_folder().join("gdal-above");
    assert!(
        folder.is_dir(),
        "{} is missing: run scripts/compare.sh {}",
        folder.display(),
        sample().name
    );
    Some(folder)
}

/// A chart's pixels in one tile of the joined zoom, from its own tiles: its
/// own tile at that place, or, for a chart whose full detail is at a lower
/// zoom, the part of its own tile that lies there with each pixel repeated. A
/// tile that the file does not have is empty. The repeating is this test's
/// own, by plain indexing, apart from the program's.
fn at_the_joined_zoom(file: &VigeoFile, (z, x, y): Address, whose: &str) -> Vec<u8> {
    let inward = z - file.zooms.1;
    let own = (file.zooms.1, x >> inward, y >> inward);
    if !file.tiles.contains(&own) {
        return vec![0u8; TILE * TILE * 4];
    }
    let pixels = decode(&(file.read)(own), &format!("{whose} {}", name(own)));
    if inward == 0 {
        return pixels;
    }
    // Where this tile's first pixel lies in its own tile taken 2^inward times
    // as wide.
    let side = 1u32 << inward;
    let (left, top) = ((x % side) as usize * TILE, (y % side) as usize * TILE);
    let mut repeated = vec![0u8; TILE * TILE * 4];
    for row in 0..TILE {
        for column in 0..TILE {
            let from = (((top + row) >> inward) * TILE + ((left + column) >> inward)) * 4;
            let to = (row * TILE + column) * 4;
            repeated[to..to + 4].copy_from_slice(&pixels[from..from + 4]);
        }
    }
    repeated
}

/// Halves a square of `side` pixels `zooms` times with viGeo's averaging, as
/// the tiler makes each zoom from the one above.
fn halved(mut pixels: Vec<u8>, mut side: usize, zooms: u8) -> Vec<u8> {
    for _ in 0..zooms {
        side /= 2;
        let mut half = vec![0u8; side * side * 4];
        average_half_rgba8(&pixels, side, side, &mut half);
        pixels = half;
    }
    pixels
}

/// Whether any pixel has chart.
fn has_chart(pixels: &[u8]) -> bool {
    pixels.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 0)
}

/// The merged tiles of the highest zoom that the file has, against the charts'
/// own tiles joined at the finest of their zooms and halved down.
struct Merging {
    /// The highest zoom of the merged file, and the zoom at which the charts
    /// are joined. They are one for charts of one scale.
    written: u8,
    joined: u8,
    /// The tiles of the highest zoom in the merged file.
    tiles: usize,
    /// The tiles only the merged file has, and those only the charts' own
    /// tiles give.
    only_merged: Vec<Address>,
    only_own: Vec<Address>,
    pixels: u64,
    /// The pixels that are not what the charts' own tiles give, with the
    /// chart named later laid over the other one.
    different: u64,
    /// The same with the charts laid over one another the other way.
    different_the_other_way: u64,
    /// The pixels of the joined zoom that both charts have, and those of
    /// them in which the two charts show something else.
    in_both: u64,
    in_both_and_unlike: u64,
    /// The tiles of the joined zoom that show both charts.
    seam: Vec<Address>,
    /// GDAL's tiles of the joined zoom against the charts joined there, when
    /// the joined zoom is above the file's highest.
    gdal: Option<GdalJoined>,
}

/// GDAL's tiles of the joined zoom against the charts' own tiles joined there.
#[derive(Default)]
struct GdalJoined {
    /// The tiles that both have.
    shared: usize,
    /// The tiles only the joined map has, and those only GDAL has.
    only_joined: Vec<Address>,
    only_gdal: Vec<Address>,
    pixels: u64,
    different: u64,
    tiles_that_differ: Vec<Address>,
    /// The same with the joined map held one pixel east.
    pixels_moved: u64,
    different_moved: u64,
}

impl GdalJoined {
    /// Holds one tile of the joined map against GDAL's, pixel by pixel.
    fn compare(&mut self, tile: Address, ours: &[u8], theirs: &[u8]) {
        let mut different = 0;
        for (column, (at, theirs)) in (0..TILE)
            .cycle()
            .zip(theirs.as_chunks::<4>().0.iter().enumerate())
        {
            self.pixels += 1;
            different += u64::from(!same(&ours[at * 4..][..4], theirs));
            // Moved east, a pixel shows what was one place to its west.
            if column > 0 {
                self.pixels_moved += 1;
                self.different_moved += u64::from(!same(&ours[(at - 1) * 4..][..4], theirs));
            }
        }
        self.different += different;
        if different > 0 {
            self.tiles_that_differ.push(tile);
        }
    }
}

static MERGING: LazyLock<Merging> = LazyLock::new(|| {
    let [lower, upper] = merged_charts("merging").expect("the sample is merged charts");
    let merged = vigeo_file();
    let written = merged.zooms.1;
    let (lower, upper) = (own_file(lower), own_file(upper));
    // viGeo writes up to the lowest of the charts' own zooms, and joins them
    // at the finest. For charts of one scale the two are the same.
    assert_eq!(lower.zooms.1.min(upper.zooms.1), written);
    let joined = lower.zooms.1.max(upper.zooms.1);
    // How many zooms the joined zoom is above the file's highest, and how many
    // of its tiles lie across one tile of the file's.
    let up = joined - written;
    let across = 1u32 << up;

    // The tiles of the file's highest zoom that the charts' own tiles reach.
    let reached: BTreeSet<Address> = [&lower, &upper]
        .into_iter()
        .flat_map(|file| {
            let own = file.zooms.1;
            let tiles = file.tiles.iter().filter(move |tile| tile.0 == own);
            tiles.map(move |&(z, x, y)| (written, x >> (z - written), y >> (z - written)))
        })
        .collect();
    let in_merged: BTreeSet<Address> = merged
        .tiles
        .iter()
        .filter(|tile| tile.0 == written)
        .copied()
        .collect();
    let gdal_tiles: Option<BTreeMap<Address, PathBuf>> = gdal_above().map(|folder| {
        let tiles = tiles_in(&folder).into_iter();
        tiles.filter(|(tile, _)| tile.0 == joined).collect()
    });

    let mut count = Merging {
        written,
        joined,
        tiles: in_merged.len(),
        only_merged: Vec::new(),
        only_own: Vec::new(),
        pixels: 0,
        different: 0,
        different_the_other_way: 0,
        in_both: 0,
        in_both_and_unlike: 0,
        seam: Vec::new(),
        gdal: gdal_tiles.as_ref().map(|_| GdalJoined::default()),
    };
    // The tiles of the file's highest zoom that the charts give something for,
    // and the tiles of the joined zoom that do.
    let mut expected_tiles = BTreeSet::new();
    let mut joined_tiles = BTreeSet::new();
    let side = TILE << up;
    for &tile in reached.union(&in_merged) {
        let ours = match merged.tiles.contains(&tile) {
            true => decode(&(merged.read)(tile), &format!("the merged {}", name(tile))),
            false => vec![0u8; TILE * TILE * 4],
        };
        // The joined map under this tile, laid over as merged, and the other
        // way.
        let mut right = vec![0u8; side * side * 4];
        let mut wrong = vec![0u8; side * side * 4];
        for (along, down) in
            (0..across).flat_map(|down| (0..across).map(move |along| (along, down)))
        {
            let child = (joined, tile.1 * across + along, tile.2 * across + down);
            let below = at_the_joined_zoom(&lower, child, "the lower chart's");
            let above = at_the_joined_zoom(&upper, child, "the upper chart's");
            let mut here = vec![0u8; TILE * TILE * 4];
            let mut the_other_way = vec![0u8; TILE * TILE * 4];
            let (mut from_above, mut from_below) = (false, false);
            let charts = below
                .as_chunks::<4>()
                .0
                .iter()
                .zip(above.as_chunks::<4>().0);
            for (index, (below, above)) in charts.enumerate() {
                // A pixel of the upper chart where it has one, and the lower
                // chart's otherwise. The other way, the lower chart's first.
                let at = index * 4..index * 4 + 4;
                here[at.clone()].copy_from_slice(if above[3] != 0 { above } else { below });
                the_other_way[at].copy_from_slice(if below[3] != 0 { below } else { above });
                count.in_both += u64::from(above[3] != 0 && below[3] != 0);
                count.in_both_and_unlike +=
                    u64::from(above[3] != 0 && below[3] != 0 && above != below);
                from_above |= above[3] != 0;
                from_below |= above[3] == 0 && below[3] != 0;
            }
            if from_above && from_below {
                count.seam.push(child);
            }
            let shows = has_chart(&here);
            if shows {
                joined_tiles.insert(child);
            }
            // GDAL's tile of the joined zoom against the joined map there.
            if let (Some(gdal_tiles), Some(gdal)) = (&gdal_tiles, &mut count.gdal) {
                let theirs = gdal_tiles
                    .get(&child)
                    .map(|file| decode(&fs::read(file).unwrap(), &file.display().to_string()));
                if shows || theirs.is_some() {
                    let theirs = theirs.unwrap_or_else(|| vec![0u8; TILE * TILE * 4]);
                    gdal.compare(child, &here, &theirs);
                }
            }
            let (left, top) = (along as usize * TILE, down as usize * TILE);
            for row in 0..TILE {
                let to = ((top + row) * side + left) * 4;
                right[to..to + TILE * 4].copy_from_slice(&here[row * TILE * 4..][..TILE * 4]);
                wrong[to..to + TILE * 4]
                    .copy_from_slice(&the_other_way[row * TILE * 4..][..TILE * 4]);
            }
        }

        let right = halved(right, side, up);
        let wrong = halved(wrong, side, up);
        let pixels = ours.as_chunks::<4>().0.iter();
        let both = right
            .as_chunks::<4>()
            .0
            .iter()
            .zip(wrong.as_chunks::<4>().0);
        for (ours, (right, wrong)) in pixels.zip(both) {
            count.pixels += 1;
            count.different += u64::from(ours != right);
            count.different_the_other_way += u64::from(ours != wrong);
        }
        if has_chart(&right) {
            expected_tiles.insert(tile);
        }
    }
    count.only_merged = in_merged.difference(&expected_tiles).copied().collect();
    count.only_own = expected_tiles.difference(&in_merged).copied().collect();
    if let (Some(gdal_tiles), Some(gdal)) = (&gdal_tiles, &mut count.gdal) {
        let theirs: BTreeSet<Address> = gdal_tiles.keys().copied().collect();
        gdal.shared = joined_tiles.intersection(&theirs).count();
        gdal.only_joined = joined_tiles.difference(&theirs).copied().collect();
        gdal.only_gdal = theirs.difference(&joined_tiles).copied().collect();
    }
    count
});

#[test]
#[ignore = "needs the merged tiles: run scripts/compare.sh washington+new-york or washington+baltimore-washington-tac"]
fn merged_tiles_are_each_charts_own_tiles_laid_over_one_another() {
    if merged_charts("merging").is_none() {
        return;
    }
    let merging = &*MERGING;
    if merging.joined == merging.written {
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
    } else {
        println!(
            "merging: {} tiles at zoom {}, the highest the file has, and {} of {} pixels are not \
             the charts' own tiles joined at zoom {} and halved down",
            merging.tiles, merging.written, merging.different, merging.pixels, merging.joined
        );
        println!(
            "merging: at zoom {} both charts have {} of the pixels, and show something else in {} \
             of them; laid over the other way, {} pixels of zoom {} would differ",
            merging.joined,
            merging.in_both,
            merging.in_both_and_unlike,
            merging.different_the_other_way,
            merging.written
        );
    }
    assert!(merging.tiles > 0, "there are no merged tiles");
    assert!(
        merging.only_merged.is_empty() && merging.only_own.is_empty(),
        "only the merged file has {}, only the charts' own tiles give {}",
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

/// GDAL's tiles of the joined zoom for the sample, or `None` with a line that
/// says why there are none to hold against the joined map.
fn gdal_joined(check: &str) -> Option<&'static GdalJoined> {
    merged_charts(check)?;
    let gdal = MERGING.gdal.as_ref();
    if gdal.is_none() {
        println!(
            "{check}: passed over, the charts have their full detail at one zoom, and the \
             comparison of the tiles covers it"
        );
    }
    gdal
}

#[test]
#[ignore = "needs both merged tile sets: run scripts/compare.sh washington+baltimore-washington-tac"]
fn gdals_tiles_of_the_joined_zoom_are_the_charts_own_tiles_joined() {
    let Some(gdal) = gdal_joined("joined zoom") else {
        return;
    };
    println!(
        "joined zoom: {} tiles of zoom {} on both sides, and {} of {} pixels of GDAL's differ from \
         the charts' own tiles joined there",
        gdal.shared, MERGING.joined, gdal.different, gdal.pixels
    );
    assert!(gdal.shared > 0, "there are no tiles to compare");
    assert!(
        gdal.only_joined.is_empty() && gdal.only_gdal.is_empty(),
        "only the joined map has {}, only GDAL has {}",
        names(&gdal.only_joined),
        names(&gdal.only_gdal)
    );
    assert_eq!(
        gdal.different,
        0,
        "GDAL's tiles of the joined zoom differ: {}",
        names(&gdal.tiles_that_differ)
    );
}

#[test]
#[ignore = "needs both merged tile sets: run scripts/compare.sh washington+baltimore-washington-tac"]
fn a_joined_map_one_pixel_east_is_noticed() {
    let Some(gdal) = gdal_joined("joined zoom, one pixel east") else {
        return;
    };
    println!(
        "joined zoom, one pixel east: {} of {} pixels differ from GDAL's",
        gdal.different_moved, gdal.pixels_moved
    );
    assert!(
        gdal.different_moved > 0,
        "the comparison of the joined zoom passes with the joined map one pixel east"
    );
}

#[test]
#[ignore = "needs both merged tile sets: run scripts/compare.sh washington+new-york or washington+baltimore-washington-tac"]
fn the_tiles_along_the_seam_are_gdals() {
    if merged_charts("seam").is_none() {
        return;
    }
    let merging = &*MERGING;
    let seam: BTreeSet<Address> = merging.seam.iter().copied().collect();
    // The tiles of the joined zoom that differ from GDAL's. Where the file
    // has them, the comparison of the tiles found them. Where it has not,
    // GDAL's tiles were held against the joined map.
    let (differ, where_joined): (Vec<Address>, String) = match &merging.gdal {
        None => {
            let comparison = &*COMPARISON;
            let differ = comparison
                .tiles_that_differ
                .iter()
                .map(|(tile, _)| *tile)
                .chain(comparison.only_vigeo.iter().copied())
                .filter(|tile| seam.contains(tile))
                .collect();
            (differ, "the highest zoom".to_string())
        }
        Some(gdal) => {
            let differ = gdal
                .tiles_that_differ
                .iter()
                .copied()
                .filter(|tile| seam.contains(tile))
                .collect();
            let joined = merging.joined;
            (
                differ,
                format!("zoom {joined}, where the charts are joined,"),
            )
        }
    };
    println!(
        "seam: {} tiles of {where_joined} show both charts, and {} of them differ from GDAL's",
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
/// For the two sectionals: the Washington chart ends on the north at the edge
/// of its sheet, a little above 40.2 N, and New York's south border line is on
/// 40 N and its west one on 77 W. The first box lies across the line on 40 N,
/// from Washington's west border to near its east edge. The second lies north
/// of Washington's sheet and west of New York's border.
///
/// For the Washington sectional with the terminal area chart on top: the
/// terminal area chart's body is its black frame, about 38.18 to 39.80 N and
/// 78.34 to 75.76 W, well inside the Washington chart's body and far from its
/// Norfolk inset. The first box holds the whole frame, with the sectional
/// around it, and so lies across every side of the seam. The second lies west
/// of the Washington chart's west border, on 79 W, and so west of both charts.
fn seam_boxes() -> ([f64; 4], [f64; 4]) {
    match sample().name {
        "washington+new-york" => (
            [-78.99, 39.90, -71.90, 40.15],
            [-78.99, 40.30, -77.01, 40.40],
        ),
        "washington+baltimore-washington-tac" => (
            [-78.50, 38.10, -75.60, 39.90],
            [-79.30, 38.50, -79.05, 39.50],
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
#[ignore = "needs the merged tiles: run scripts/compare.sh washington+new-york or washington+baltimore-washington-tac"]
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
    if sample().name != PICTURED_PAIR {
        println!("pictures: the seam is pictured for {PICTURED_PAIR} only");
        return;
    }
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
