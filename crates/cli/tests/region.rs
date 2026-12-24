//! A region's overview file against its charts' own tile files.
//!
//! A region is a set of charts shown as one map. A published set holds each
//! chart's own tile file and one overview file: the charts merged, at the low
//! zooms. A reader shows the overview up to its highest zoom, and above that
//! it draws the charts' own tiles over one another, in the region's order.
//! This is the check that every published set must pass.
//!
//! The charts of a region need not have their full detail at one zoom. The
//! finest of their highest zooms is the joined zoom. A chart whose full detail
//! is coarser counts above its highest zoom with each pixel of its tiles
//! there repeated, 2 by 2 for each zoom in between. The repeating is this
//! file's own, and shares no code with viGeo's.
//!
//! 1. Structure. Every file is a PMTiles file of PNG tiles without
//!    compression, and all tiles have one size. The overview's highest zoom
//!    is the region's overview zoom. The highest zoom of every chart's file
//!    is above it. The overview starts at the zoom at which the box around
//!    all the charts is no longer than one tile, which is where `vigeo tile`
//!    starts a merged set. Every tile of a chart's file is found in the box
//!    the file gives for itself.
//! 2. Charts. At each chart's own highest zoom, its full detail, every pixel
//!    of the chart is opaque or see-through.
//! 3. Overview. At the joined zoom the charts are laid over one another in
//!    the region's order: a pixel of a later chart that is there takes the
//!    place of the one under it. That is averaged down, zoom by zoom, by the
//!    averaging of this file, which shares no code with viGeo's. A tile that
//!    comes out with nothing in it is not in the overview, every other tile
//!    is, the overview has no other tile, and every pixel of it is the same,
//!    all four values.
//! 4. Seams. At the zooms between the overview's highest and the joined zoom,
//!    the charts' own tiles of each zoom are drawn over one another as a map
//!    library draws them, "source over" with straight alpha. A chart that has
//!    no tile of a zoom, because the zoom is above its highest, is drawn from
//!    its tile at its highest zoom, enlarged with each pixel repeated, as a
//!    reader shows a chart past its last zoom. Where the averaged merged map
//!    is opaque, the result may be no more than 5 % see-through, and for a
//!    region of [`MORE_SEE_THROUGH`] no more than the share given there.
//!    Colors are not compared at these zooms.
//!
//! The files are read through the `pmtiles` crate, which shares no code with
//! viGeo's writer. The walk goes depth first from the lowest zoom, so that a
//! zoom is never held whole. The work is shared out at the overview's highest
//! zoom: each thread makes whole tiles of that zoom, from the finer zooms
//! under them, and one thread takes them in order and makes the lower zooms.
//! A thread holds a chart's tile at its full detail, once decoded, until the
//! walk has left its place, so that it is not decoded again for each tile
//! under it.
//!
//! The test is ignored, and passed over when `VIGEO_REGION` is not set. It
//! takes its inputs from the environment:
//!
//! - `VIGEO_REGION`: the region's name in the chart list, such as `lower-48`.
//! - `VIGEO_REGION_OVERVIEW`: the overview file.
//! - `VIGEO_REGION_CHARTS`: a folder that holds `<short name>.pmtiles` for
//!   every chart of the region.
//!
//! A path that is not absolute is taken from the repository's root. It is run
//! in release, because it reads every tile of every chart:
//!
//!     VIGEO_REGION=lower-48 VIGEO_REGION_OVERVIEW=<file> VIGEO_REGION_CHARTS=<folder> \
//!         cargo test --release -p vigeo --test region -- --ignored --nocapture

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use pmtiles::{HashMapCache, PmTilesReader};

/// A tile's zoom, column and row.
type Address = (u8, u32, u32);

/// A tile's pixels: red, green, blue and alpha, row by row.
type Pixels = Vec<u8>;

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// How much of a pixel may be see-through, in percent, where the charts' own
/// tiles are drawn over one another and the merged map is opaque. This is the
/// share of every region that [`MORE_SEE_THROUGH`] does not name.
const SEE_THROUGH: u8 = 5;

/// The regions that are held to another share than [`SEE_THROUGH`], each with
/// its share in percent.
///
/// `lower-48-enroute-low`: the frames of the IFR enroute low charts meet edge
/// to edge. At a zoom below full detail, one line of pixels along such a
/// meeting is half one chart and half the other. Each chart's own tile has it
/// half see-through, and two such pixels drawn over one another are a quarter
/// see-through. Three charts that meet in one pixel give 29.6 % at worst. The
/// owner accepted 30 % for this region with the plan of M19.
const MORE_SEE_THROUGH: [(&str, u8); 1] = [("lower-48-enroute-low", 30)];

/// The most threads that make tiles.
const MOST_THREADS: usize = 8;

/// How many of each kind of fault are shown in a failure.
const SHOWN: usize = 5;

// The averaging, the repeating, the laying over and the drawing over one
// another. None of them uses viGeo's code.

/// The mean of a block of two by two pixels. A color is the mean of the
/// pixels whose alpha is not zero, each counting the same, and zero when
/// there is none. The alpha is the mean of all four. A mean that ends in one
/// half goes up.
fn mean_of_four(block: [[u8; BPP]; 4]) -> [u8; BPP] {
    let mut sum = [0u32; 3];
    let mut shown = 0u32;
    let mut alpha = 0u32;
    for [red, green, blue, opacity] in block {
        alpha += u32::from(opacity);
        if opacity != 0 {
            shown += 1;
            sum[0] += u32::from(red);
            sum[1] += u32::from(green);
            sum[2] += u32::from(blue);
        }
    }
    let half_up = |total: u32, count: u32| ((2 * total + count) / (2 * count)) as u8;
    let color = |total: u32| {
        if shown == 0 { 0 } else { half_up(total, shown) }
    };
    [
        color(sum[0]),
        color(sum[1]),
        color(sum[2]),
        half_up(alpha, 4),
    ]
}

/// Averages one of the four tiles under a tile into its quarter of that
/// tile. `quarter` counts them from the north west: 0 and 1 in the north, 2
/// and 3 in the south. Both tiles are `size` pixels wide, an even number.
fn average_into(parent: &mut [u8], child: &[u8], size: usize, quarter: usize) {
    let half = size / 2;
    let (left, top) = (quarter % 2 * half, quarter / 2 * half);
    let source = child.as_chunks::<BPP>().0;
    let target = parent.as_chunks_mut::<BPP>().0;
    for row in 0..half {
        let upper = &source[2 * row * size..][..size];
        let lower = &source[(2 * row + 1) * size..][..size];
        let out = &mut target[(top + row) * size + left..][..half];
        for ((out, up), low) in out
            .iter_mut()
            .zip(upper.as_chunks::<2>().0)
            .zip(lower.as_chunks::<2>().0)
        {
            *out = mean_of_four([up[0], up[1], low[0], low[1]]);
        }
    }
}

/// The alpha of one pixel drawn over what is there already, as a map library
/// draws it: "source over" with straight alpha. `under` and what is given
/// back run from 0, nothing, to 1, opaque.
fn source_over(over: u8, under: f64) -> f64 {
    let over = f64::from(over) / 255.0;
    over + (1.0 - over) * under
}

/// Draws a tile over what is there already, as a map library draws it.
/// `drawn` has the alpha of each pixel, from 0 to 1.
fn draw_over(drawn: &mut [f64], tile: &[u8]) {
    for (under, over) in drawn.iter_mut().zip(tile.as_chunks::<BPP>().0) {
        if over[3] != 0 {
            *under = source_over(over[3], *under);
        }
    }
}

/// Lays a tile over what is there already, with nothing mixed: a pixel of it
/// that is there takes the place of the one under it.
fn lay_over(merged: &mut [u8], tile: &[u8]) {
    let under = merged.as_chunks_mut::<BPP>().0;
    for (under, over) in under.iter_mut().zip(tile.as_chunks::<BPP>().0) {
        if over[3] != 0 {
            *under = *over;
        }
    }
}

/// An alpha from 0 to 1 as the byte nearest to it.
fn to_byte(alpha: f64) -> u8 {
    (alpha * 255.0).round() as u8
}

/// The share that a region is held to at its seams, in percent.
fn share_of(region: &str) -> u8 {
    MORE_SEE_THROUGH
        .iter()
        .find(|(name, _)| *name == region)
        .map_or(SEE_THROUGH, |&(_, share)| share)
}

/// The least alpha of a pixel that is no more than `share` percent
/// see-through: for 5 % it is 243, the first byte above 242.25, and for 30 %
/// it is 179, the first above 178.5.
fn least_alpha_for(share: u8) -> u8 {
    (255 * (100 - u32::from(share))).div_ceil(100) as u8
}

/// The address of the tile `up` zooms coarser in which a tile lies.
fn above((z, x, y): Address, up: u8) -> Address {
    (z - up, x >> up, y >> up)
}

/// What a tile shows at the place `at`, which is `up` zooms finer than the
/// tile and lies in it: that part of the tile, with each pixel repeated 2 to
/// the `up` times each way, so that it is `size` pixels wide again.
fn repeated(tile: &[u8], size: usize, (_, x, y): Address, up: u8) -> Pixels {
    // Which of the finer tiles under the coarse one this is, counted from its
    // north west.
    let column = (x % (1 << up)) as usize;
    let row = (y % (1 << up)) as usize;
    let source = tile.as_chunks::<BPP>().0;
    let mut out = Vec::with_capacity(size * size * BPP);
    for line in 0..size {
        let from = &source[((row * size + line) >> up) * size..][..size];
        for pixel in 0..size {
            out.extend_from_slice(&from[(column * size + pixel) >> up]);
        }
    }
    out
}

/// Whether a tile's pixels are all see-through.
fn is_empty(pixels: &[u8]) -> bool {
    pixels
        .as_chunks::<BPP>()
        .0
        .iter()
        .all(|pixel| pixel[3] == 0)
}

// The files

/// A PMTiles file of PNG tiles.
struct TileFile {
    path: PathBuf,
    reader: PmTilesReader<File, HashMapCache>,
    zooms: (u8, u8),
    /// West, south, east and north, in degrees.
    bounds: [f64; 4],
    /// The number of tiles that the file's header gives.
    counted: u64,
}

impl TileFile {
    /// Opens a file, and fails with a message that names it if it cannot be
    /// read, or holds anything but PNG tiles without compression.
    fn open(path: PathBuf, what: &str) -> TileFile {
        assert!(path.is_file(), "{what} {} is missing", path.display());
        let fail = |error: &dyn std::fmt::Display| -> ! {
            panic!("{what} {} cannot be read: {error}", path.display())
        };
        let file = File::open(&path).unwrap_or_else(|error| fail(&error));
        let reader = PmTilesReader::try_from_source_and_cache(file, HashMapCache::default())
            .unwrap_or_else(|error| fail(&error));
        let header = reader.get_header();
        if header.tile_type != pmtiles::TileType::Png
            || header.tile_compression != pmtiles::Compression::None
        {
            fail_structure(&format!(
                "{what} {} holds {:?} tiles with the compression {:?}, not PNG without compression",
                path.display(),
                header.tile_type,
                header.tile_compression
            ));
        }
        let zooms = (header.min_zoom, header.max_zoom);
        let bounds = [
            header.min_longitude,
            header.min_latitude,
            header.max_longitude,
            header.max_latitude,
        ];
        // The header's count of the tiles is the eight bytes from byte 72.
        let mut start = [0u8; 80];
        File::open(&path)
            .and_then(|mut file| file.read_exact(&mut start))
            .unwrap_or_else(|error| fail(&error));
        let counted = u64::from_le_bytes(start[72..80].try_into().unwrap());
        TileFile {
            path,
            reader,
            zooms,
            bounds,
            counted,
        }
    }

    /// The bytes of a tile, or `None` when the file does not have it.
    fn get(&self, (z, x, y): Address) -> Option<Vec<u8>> {
        let address = pmtiles::TileCoord::new(z, x, y).unwrap();
        let tile = self
            .reader
            .get_tile(address)
            .unwrap_or_else(|error| panic!("{}: {error}", self.path.display()));
        tile.map(|tile| tile.to_vec())
    }

    /// What a tile of this file is, for a message.
    fn tile(&self, at: Address) -> String {
        format!("{} of {}", place(at), self.path.display())
    }

    /// The columns and rows at a zoom that hold the file's box, and one more
    /// on every side: the first and the last column, the first and the last
    /// row.
    fn around(&self, z: u8) -> [u32; 4] {
        let [west, south, east, north] = self.bounds;
        let side = f64::from(1u32 << z);
        let column = |longitude: f64| (longitude + 180.0) / 360.0 * side;
        let row = |latitude: f64| (1.0 - latitude.to_radians().tan().asinh() / PI) / 2.0 * side;
        let first = |place: f64| (place.floor() - 1.0).clamp(0.0, side - 1.0) as u32;
        let last = |place: f64| (place.floor() + 1.0).clamp(0.0, side - 1.0) as u32;
        [
            first(column(west)),
            last(column(east)),
            first(row(north)),
            last(row(south)),
        ]
    }
}

/// A tile's address, for a message.
fn place((z, x, y): Address) -> String {
    format!("zoom {z} tile {x}/{y}")
}

/// Prints the structure's line for a failure, and fails.
fn fail_structure(message: &str) -> ! {
    println!("structure: FAILED, {message}");
    fail_the_test(&format!("structure: {message}"));
}

/// Fails with what was found, each line indented, so that no line of the
/// message can be taken for the line of a check.
fn fail_the_test(found: &str) -> ! {
    let lines: Vec<String> = found.lines().map(|line| format!("  {line}")).collect();
    panic!("the check failed:\n{}", lines.join("\n"));
}

/// The width and height of a tile, as its PNG file gives them, without
/// decoding it.
fn png_size(file: &[u8], what: &str) -> (u32, u32) {
    assert!(
        file.len() > 24 && file.starts_with(b"\x89PNG\r\n\x1a\n") && &file[12..16] == b"IHDR",
        "{what} is not a PNG file"
    );
    let number = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap());
    (number(16), number(20))
}

/// A tile's pixels as red, green, blue and alpha, for a tile `size` pixels
/// wide. A tile with a palette, or without alpha, comes out the same way.
fn decode(file: &[u8], size: usize, what: impl Fn() -> String) -> Pixels {
    let fail = |error: png::DecodingError| -> ! { panic!("{} cannot be read: {error}", what()) };
    let mut decoder = png::Decoder::new(Cursor::new(file));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap_or_else(|error| fail(error));
    let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader
        .next_frame(&mut pixels)
        .unwrap_or_else(|error| fail(error));
    pixels.truncate(info.buffer_size());
    if (info.width as usize, info.height as usize) != (size, size) {
        fail_structure(&format!(
            "{} is {} by {} pixels, and others are {size} by {size}",
            what(),
            info.width,
            info.height
        ));
    }
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "{}", what());
    match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[red, green, blue]| [red, green, blue, 255])
            .collect(),
        other => panic!("{} is {other:?}, not a palette or full color", what()),
    }
}

// What is found

/// The faults of one kind: how many there are, and the first few of them in
/// the order of their places.
#[derive(Debug)]
struct Faults<T> {
    count: u64,
    first: Vec<T>,
}

impl<T> Default for Faults<T> {
    fn default() -> Self {
        Faults {
            count: 0,
            first: Vec::new(),
        }
    }
}

impl<T: Ord> Faults<T> {
    fn add(&mut self, fault: T) {
        self.count += 1;
        self.keep(fault);
    }

    fn keep(&mut self, fault: T) {
        if self.first.len() < SHOWN || self.first.last().is_some_and(|last| fault < *last) {
            let at = self.first.partition_point(|kept| *kept < fault);
            self.first.insert(at, fault);
            self.first.truncate(SHOWN);
        }
    }

    fn take_in(&mut self, other: Faults<T>) {
        self.count += other.count;
        for fault in other.first {
            self.keep(fault);
        }
    }
}

/// A pixel's place: its tile, its row and its column.
type Spot = (Address, usize, usize);

/// What one thread found.
#[derive(Debug, Default)]
struct Found {
    /// The tiles that the charts' own tiles make at the overview's zooms.
    made: Vec<Address>,
    /// The overview's tiles that were held against those, and the number of
    /// them in which a pixel differs.
    compared: u64,
    differing_tiles: u64,
    /// The pixels that differ: the overview's four values, then the ones the
    /// charts' own tiles make.
    differing: Faults<(Spot, [u8; BPP], [u8; BPP])>,
    /// The charts' tiles at each chart's full detail, and their pixels that
    /// are neither opaque nor see-through, with the chart's number and the
    /// alpha.
    top_tiles: u64,
    partial: Faults<(Spot, usize, u8)>,
    /// At the zooms between the overview's highest and the joined zoom: the
    /// pixels where the merged map is opaque, those of them that are not
    /// opaque in the charts' own tiles, and the least alpha among those.
    opaque: u64,
    see_through: u64,
    least_alpha: Option<u8>,
    /// Those below the region's least alpha, with their alpha, and their
    /// number at each zoom.
    failing: Faults<(Spot, u8)>,
    failing_at: BTreeMap<u8, u64>,
}

impl Found {
    fn take_in(&mut self, other: Found) {
        self.made.extend(other.made);
        self.compared += other.compared;
        self.differing_tiles += other.differing_tiles;
        self.differing.take_in(other.differing);
        self.top_tiles += other.top_tiles;
        self.partial.take_in(other.partial);
        self.opaque += other.opaque;
        self.see_through += other.see_through;
        self.least_alpha = match (self.least_alpha, other.least_alpha) {
            (Some(one), Some(two)) => Some(one.min(two)),
            (one, two) => one.or(two),
        };
        self.failing.take_in(other.failing);
        for (zoom, count) in other.failing_at {
            *self.failing_at.entry(zoom).or_default() += count;
        }
    }
}

// The walk

/// The charts' tiles at full detail that one thread holds, one at the most
/// for each chart: the tile's address, and its pixels when the file has it.
type Held = Vec<Option<(Address, Option<Pixels>)>>;

/// What the walk works on.
struct Check {
    /// The charts' own files, the bottom one first.
    charts: Vec<TileFile>,
    /// For each chart, and each zoom up to the joined zoom, the columns and
    /// rows that hold its box.
    around: Vec<Vec<[u32; 4]>>,
    /// The tiles found in each chart's file.
    found_in: Vec<AtomicU64>,
    overview: TileFile,
    /// Every tile the overview has.
    overview_tiles: BTreeSet<Address>,
    /// The overview's highest zoom, and the joined zoom: the highest of the
    /// charts' files.
    overview_zoom: u8,
    top: u8,
    /// The width and height of every tile, in pixels.
    size: usize,
    /// The share that the region is held to at its seams, and the least alpha
    /// that passes it.
    share: u8,
    least_alpha: u8,
}

impl Check {
    /// Whether a chart's box holds a tile, or lies right beside it.
    fn holds(&self, chart: usize, (z, x, y): Address) -> bool {
        let [west, east, north, south] = self.around[chart][usize::from(z)];
        (west..=east).contains(&x) && (north..=south).contains(&y)
    }

    fn covered(&self, at: Address) -> bool {
        (0..self.charts.len()).any(|chart| self.holds(chart, at))
    }

    /// The tiles under a tile that a chart's box holds, each with its
    /// quarter.
    fn children(&self, (z, x, y): Address) -> impl Iterator<Item = (usize, Address)> {
        (0..4u32)
            .map(move |quarter| {
                let child = (z + 1, 2 * x + quarter % 2, 2 * y + quarter / 2);
                (quarter as usize, child)
            })
            .filter(|(_, child)| self.covered(*child))
    }

    /// The charts' own tiles at an address, the bottom chart's first. A chart
    /// has none above its highest zoom. Each tile is counted once, for the
    /// structure's check.
    fn own_tiles(&self, at: Address) -> Vec<(usize, Vec<u8>)> {
        let mut tiles = Vec::new();
        for (chart, file) in self.charts.iter().enumerate() {
            if at.0 > file.zooms.1 || !self.holds(chart, at) {
                continue;
            }
            if let Some(bytes) = file.get(at) {
                self.found_in[chart].fetch_add(1, Ordering::Relaxed);
                tiles.push((chart, bytes));
            }
        }
        tiles
    }

    /// A chart's tile at its full detail, or `None` when its file has none at
    /// the address. It is decoded once, and held until the walk leaves the
    /// address.
    fn at_full_detail<'a>(
        &self,
        chart: usize,
        at: Address,
        held: &'a mut Held,
    ) -> Option<&'a [u8]> {
        if held[chart].as_ref().is_none_or(|(kept, _)| *kept != at) {
            let file = &self.charts[chart];
            let pixels = file
                .get(at)
                .map(|bytes| decode(&bytes, self.size, || file.tile(at)));
            held[chart] = Some((at, pixels));
        }
        held[chart].as_ref()?.1.as_deref()
    }

    /// What a chart shows at an address: its own tile of that zoom, or, from
    /// its full detail up, what its tile at full detail shows there, with
    /// each pixel repeated. `None` when the chart has nothing there. `own` are
    /// the charts' own tiles at the address.
    fn shown<'a>(
        &self,
        chart: usize,
        at: Address,
        own: &[(usize, Vec<u8>)],
        held: &'a mut Held,
    ) -> Option<Cow<'a, [u8]>> {
        if !self.holds(chart, at) {
            return None;
        }
        let file = &self.charts[chart];
        if at.0 < file.zooms.1 {
            let (_, bytes) = own.iter().find(|(number, _)| *number == chart)?;
            return Some(Cow::Owned(decode(bytes, self.size, || file.tile(at))));
        }
        let up = at.0 - file.zooms.1;
        let tile = self.at_full_detail(chart, above(at, up), held)?;
        Some(if up == 0 {
            Cow::Borrowed(tile)
        } else {
            Cow::Owned(repeated(tile, self.size, at, up))
        })
    }

    /// Looks at a chart's tile at its full detail: every pixel of it must be
    /// opaque or see-through.
    fn look_at_full_detail(&self, chart: usize, at: Address, held: &mut Held, found: &mut Found) {
        let size = self.size;
        let pixels = self
            .at_full_detail(chart, at, held)
            .expect("a tile that was found before");
        found.top_tiles += 1;
        for (index, pixel) in pixels.as_chunks::<BPP>().0.iter().enumerate() {
            let alpha = pixel[3];
            if alpha != 0 && alpha != 255 {
                let spot = (at, index / size, index % size);
                found.partial.add((spot, chart, alpha));
            }
        }
    }

    /// The charts laid over one another at an address of the joined zoom: a
    /// pixel of a later chart that is there takes the place of the one under
    /// it. `None` when no chart has a tile there.
    fn laid_over(&self, at: Address, own: &[(usize, Vec<u8>)], held: &mut Held) -> Option<Pixels> {
        let mut merged = None;
        for chart in 0..self.charts.len() {
            if let Some(tile) = self.shown(chart, at, own, held) {
                let merged = merged.get_or_insert_with(|| vec![0u8; self.size * self.size * BPP]);
                lay_over(merged, &tile);
            }
        }
        merged
    }

    /// Holds a tile that the charts' own tiles make against the overview's
    /// tile. That a tile is missing on either side is told afterwards, from
    /// the lists.
    fn hold_against_overview(&self, at: Address, made: &[u8], found: &mut Found) {
        found.made.push(at);
        if !self.overview_tiles.contains(&at) {
            return;
        }
        let size = self.size;
        let bytes = self.overview.get(at).expect("a tile that was found before");
        let pixels = decode(&bytes, size, || self.overview.tile(at));
        found.compared += 1;
        let before = found.differing.count;
        let theirs = pixels.as_chunks::<BPP>().0;
        for (index, (theirs, ours)) in theirs.iter().zip(made.as_chunks::<BPP>().0).enumerate() {
            if theirs != ours {
                let spot = (at, index / size, index % size);
                found.differing.add((spot, *theirs, *ours));
            }
        }
        found.differing_tiles += u64::from(found.differing.count > before);
    }

    /// Draws the charts' tiles of one zoom over one another, as a reader
    /// shows them, and looks where the merged map is opaque and they are not.
    fn seams(
        &self,
        at: Address,
        merged: &[u8],
        own: &[(usize, Vec<u8>)],
        held: &mut Held,
        found: &mut Found,
    ) {
        let size = self.size;
        let mut drawn = vec![0f64; size * size];
        for chart in 0..self.charts.len() {
            if let Some(tile) = self.shown(chart, at, own, held) {
                draw_over(&mut drawn, &tile);
            }
        }
        for (index, (merged, drawn)) in merged.as_chunks::<BPP>().0.iter().zip(&drawn).enumerate() {
            if merged[3] != 255 {
                continue;
            }
            found.opaque += 1;
            let alpha = to_byte(*drawn);
            if alpha == 255 {
                continue;
            }
            found.see_through += 1;
            found.least_alpha = Some(found.least_alpha.map_or(alpha, |least| least.min(alpha)));
            if alpha < self.least_alpha {
                found.failing.add(((at, index / size, index % size), alpha));
                *found.failing_at.entry(at.0).or_default() += 1;
            }
        }
    }

    /// The tile that the charts' own tiles make at an address: at the joined
    /// zoom the charts laid over one another, and below it the four tiles
    /// under it, averaged. `None` when it has nothing in it. On the way the
    /// charts' tiles at their full detail are looked at, and the tile is held
    /// against the overview and against what the charts show at its zoom.
    ///
    /// A tile for which `ready` gives an answer was made elsewhere, and is
    /// taken from there.
    fn walk(
        &self,
        at: Address,
        ready: &mut dyn FnMut(Address) -> Option<Option<Pixels>>,
        held: &mut Held,
        found: &mut Found,
    ) -> Option<Pixels> {
        if let Some(made) = ready(at) {
            return made;
        }
        let z = at.0;
        let size = self.size;
        let below = if z < self.top {
            let mut parent: Option<Pixels> = None;
            for (quarter, child) in self.children(at) {
                if let Some(pixels) = self.walk(child, ready, held, found) {
                    let parent = parent.get_or_insert_with(|| vec![0; size * size * BPP]);
                    average_into(parent, &pixels, size, quarter);
                }
            }
            parent
        } else {
            None
        };

        let own = self.own_tiles(at);
        for (chart, bytes) in &own {
            if self.charts[*chart].zooms.1 == z {
                self.look_at_full_detail(*chart, at, held, found);
            } else {
                // A chart's tile below its full detail is only looked at for
                // its size here, and decoded by the seams' check.
                let what = self.charts[*chart].tile(at);
                if png_size(bytes, &what) != (size as u32, size as u32) {
                    fail_structure(&format!("{what} is not {size} pixels wide and high"));
                }
            }
        }
        let made = if z == self.top {
            self.laid_over(at, &own, held)
        } else {
            below
        };
        let made = made.filter(|pixels| !is_empty(pixels));

        let (lowest, highest) = self.overview.zooms;
        if let Some(pixels) = &made {
            if (lowest..=highest).contains(&z) {
                self.hold_against_overview(at, pixels, found);
            }
            if z > self.overview_zoom && z < self.top {
                self.seams(at, pixels, &own, held, found);
            }
        }

        // The walk leaves this address: what is held for it is let go.
        for entry in held.iter_mut() {
            if entry.as_ref().is_some_and(|(kept, _)| *kept == at) {
                *entry = None;
            }
        }
        made
    }

    /// The tiles at the split zoom, in the order in which the walk comes to
    /// them.
    fn jobs(&self, at: Address, split: u8, jobs: &mut Vec<Address>) {
        if at.0 == split {
            jobs.push(at);
            return;
        }
        for (_, child) in self.children(at) {
            self.jobs(child, split, jobs);
        }
    }

    /// Walks from every tile of the zoom `from`, with the tiles of the split
    /// zoom made by `threads` threads.
    fn run(&self, from: u8, threads: usize) -> Found {
        let split = self.overview_zoom.clamp(from, self.top - 1);
        let side = 1u32 << from;
        let roots: Vec<Address> = (0..side)
            .flat_map(|x| (0..side).map(move |y| (from, x, y)))
            .filter(|at| self.covered(*at))
            .collect();
        let mut jobs = Vec::new();
        for &root in &roots {
            self.jobs(root, split, &mut jobs);
        }

        let next = AtomicUsize::new(0);
        thread::scope(|scope| {
            let (send, receive) = mpsc::channel();
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    let send = send.clone();
                    let (next, jobs) = (&next, &jobs);
                    scope.spawn(move || {
                        let mut found = Found::default();
                        let mut held = vec![None; self.charts.len()];
                        while let Some(&job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let made = self.walk(job, &mut |_| None, &mut held, &mut found);
                            if send.send((job, made)).is_err() {
                                break;
                            }
                        }
                        found
                    })
                })
                .collect();
            drop(send);

            let mut found = Found::default();
            let mut waiting = HashMap::new();
            let mut ready = |at: Address| {
                if at.0 != split {
                    return None;
                }
                loop {
                    if let Some(made) = waiting.remove(&at) {
                        return Some(made);
                    }
                    let (job, made) = receive.recv().expect("a thread that makes tiles failed");
                    waiting.insert(job, made);
                }
            };
            let mut held = vec![None; self.charts.len()];
            for &root in &roots {
                self.walk(root, &mut ready, &mut held, &mut found);
            }
            for worker in workers {
                found.take_in(worker.join().expect("a thread that makes tiles failed"));
            }
            found
        })
    }
}

// The test

/// The zoom at which `vigeo tile` starts a merged set: the highest at which
/// the box around all the charts is no longer, on the web map, than one tile.
fn starting_zoom(charts: &[TileFile], top: u8) -> u8 {
    let [mut west, mut south, mut east, mut north] = charts[0].bounds;
    for chart in charts {
        west = west.min(chart.bounds[0]);
        south = south.min(chart.bounds[1]);
        east = east.max(chart.bounds[2]);
        north = north.max(chart.bounds[3]);
    }
    // Both lengths as parts of the map's width, which is also its height.
    let y = |latitude: f64| latitude.to_radians().tan().asinh() / (2.0 * PI);
    let longest = ((east - west) / 360.0).max(y(north) - y(south));
    (0..=top)
        .rev()
        .find(|z| longest <= (1.0 + 1e-9) / f64::from(1u32 << z))
        .unwrap_or(0)
}

/// Every tile of a file, found by asking for every address of the map at the
/// file's zooms. The number must be the one the file's header gives.
fn all_tiles(file: &TileFile) -> BTreeSet<Address> {
    let mut tiles = BTreeSet::new();
    for z in file.zooms.0..=file.zooms.1 {
        for x in 0..1u32 << z {
            for y in 0..1u32 << z {
                if file.get((z, x, y)).is_some() {
                    tiles.insert((z, x, y));
                }
            }
        }
    }
    if tiles.len() as u64 != file.counted {
        fail_structure(&format!(
            "{} counts {} tiles in its header, and {} are on the map at its zooms",
            file.path.display(),
            file.counted,
            tiles.len()
        ));
    }
    tiles
}

/// A variable of the environment that the test cannot do without.
fn variable(name: &str) -> String {
    let value = env::var(name).unwrap_or_default();
    assert!(!value.is_empty(), "{name} is not set");
    value
}

/// The path a variable names. One that is not absolute is taken from the
/// repository's root.
fn path_of(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(variable(name))
}

/// The word for one or for several.
fn count_of(number: u64, one: &str, several: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { several })
}

#[test]
#[ignore = "needs a region's tile files: set VIGEO_REGION, VIGEO_REGION_OVERVIEW and VIGEO_REGION_CHARTS"]
fn the_overview_is_the_charts_own_tiles() {
    let Some(name) = env::var_os("VIGEO_REGION") else {
        println!("region: passed over, VIGEO_REGION is not set");
        return;
    };
    let started = Instant::now();
    let name = name.to_string_lossy().into_owned();
    let regions = vigeo_faa_charts::regions();
    let region = regions
        .iter()
        .find(|region| region.name == name)
        .unwrap_or_else(|| {
            panic!("VIGEO_REGION is {name:?}, which names no region of the chart list")
        });
    let names = region
        .short_names(&vigeo_faa_charts::charts())
        .expect("every chart of a region is in the list and served");

    let folder = path_of("VIGEO_REGION_CHARTS");
    assert!(
        folder.is_dir(),
        "the folder {} that VIGEO_REGION_CHARTS names is missing",
        folder.display()
    );
    let overview = TileFile::open(path_of("VIGEO_REGION_OVERVIEW"), "the overview file");
    let charts: Vec<TileFile> = names
        .iter()
        .map(|short| TileFile::open(folder.join(format!("{short}.pmtiles")), "the chart file"))
        .collect();

    // Structure: what can be told before any tile is made.
    let overview_zoom = region.overview;
    if overview.zooms.1 != overview_zoom {
        fail_structure(&format!(
            "the overview's highest zoom is {}, and the region's overview zoom is {overview_zoom}",
            overview.zooms.1
        ));
    }
    for chart in &charts {
        if chart.zooms.1 <= overview_zoom {
            fail_structure(&format!(
                "{} has its highest zoom at {}, not above the overview's {overview_zoom}",
                chart.path.display(),
                chart.zooms.1
            ));
        }
    }
    // The joined zoom.
    let top = charts
        .iter()
        .map(|chart| chart.zooms.1)
        .max()
        .expect("a region has a chart");
    let start = starting_zoom(&charts, top);
    if overview.zooms.0 != start {
        fail_structure(&format!(
            "the overview starts at zoom {}, and the box around the charts fits one tile at zoom {start}",
            overview.zooms.0
        ));
    }
    let overview_tiles = all_tiles(&overview);
    let first = *overview_tiles.first().expect("the overview has a tile");
    let (size, _) = png_size(&overview.get(first).unwrap(), &overview.tile(first));
    let size = size as usize;
    if size < 2 || !size.is_multiple_of(2) {
        fail_structure(&format!(
            "the tiles are {size} pixels wide, not an even number"
        ));
    }

    let lowest_of_all = charts
        .iter()
        .map(|chart| chart.zooms.0)
        .fold(overview.zooms.0, u8::min);
    let around = charts
        .iter()
        .map(|chart| (0..=top).map(|z| chart.around(z)).collect())
        .collect();
    let check = Check {
        found_in: charts.iter().map(|_| AtomicU64::new(0)).collect(),
        charts,
        around,
        overview,
        overview_tiles,
        overview_zoom,
        top,
        size,
        share: share_of(&name),
        least_alpha: least_alpha_for(share_of(&name)),
    };
    let threads = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(MOST_THREADS);
    let found = check.run(lowest_of_all, threads);
    let failures = report(&check, &found);
    println!(
        "time: {:.1} s on {}",
        started.elapsed().as_secs_f64(),
        count_of(threads as u64, "thread", "threads")
    );
    if !failures.is_empty() {
        fail_the_test(&failures);
    }
}

/// Prints one line for each check, and gives back what failed, with the first
/// few places of it.
fn report(check: &Check, found: &Found) -> String {
    let mut failures = String::new();
    let (lowest, highest) = check.overview.zooms;
    let top = check.top;
    let size = check.size;
    let names = |at: &[Address]| {
        at.iter()
            .take(SHOWN)
            .map(|&at| place(at))
            .collect::<Vec<_>>()
            .join(", ")
    };

    // Where the charts have their full detail: the number of charts at each of
    // their highest zooms.
    let mut full: BTreeMap<u8, u64> = BTreeMap::new();
    for chart in &check.charts {
        *full.entry(chart.zooms.1).or_default() += 1;
    }
    let coarsest = *full.keys().next().expect("a region has a chart");
    let several = coarsest < top;
    let detail = if several {
        let mut parts: Vec<String> = full
            .iter()
            .map(|(zoom, &charts)| {
                format!("zoom {zoom} for {}", count_of(charts, "chart", "charts"))
            })
            .collect();
        let last = parts.pop().expect("a region has a chart");
        format!("{} and {last}", parts.join(", "))
    } else {
        format!("zoom {top}")
    };

    // Structure.
    let outside: Vec<String> = check
        .charts
        .iter()
        .zip(&check.found_in)
        .filter_map(|(chart, found)| {
            let found = found.load(Ordering::Relaxed);
            (found != chart.counted).then(|| {
                format!(
                    "{} counts {} tiles and {found} were found in its box",
                    chart.path.display(),
                    chart.counted
                )
            })
        })
        .collect();
    let made: BTreeSet<Address> = found.made.iter().copied().collect();
    let chart_zooms = check.charts.iter().map(|chart| chart.zooms.0).min();
    if outside.is_empty() {
        println!(
            "structure: the overview has zooms {lowest} to {highest} and {} tiles, the charts' own tiles make {}; {} chart files have zooms {} to {top}, with full detail at {detail}; all tiles are {size} pixels wide",
            check.overview_tiles.len(),
            made.len(),
            check.charts.len(),
            chart_zooms.unwrap_or(top),
        );
    } else {
        println!(
            "structure: FAILED, {}, and the first: {}",
            count_of(
                outside.len() as u64,
                "chart file has a tile outside its box",
                "chart files have tiles outside their boxes"
            ),
            outside[0]
        );
        writeln!(failures, "structure: {}", outside.join("\nstructure: ")).unwrap();
    }

    // The charts' tiles at full detail.
    let at_full = if several {
        format!("at each chart's full detail, zooms {coarsest} to {top}")
    } else {
        format!("at zoom {top}")
    };
    if found.partial.count == 0 {
        println!(
            "charts: {} tiles {at_full}, every pixel opaque or see-through",
            found.top_tiles
        );
    } else {
        let shown: Vec<String> = found
            .partial
            .first
            .iter()
            .map(|&((at, row, column), chart, alpha)| {
                format!(
                    "{} pixel {column},{row} of {} has alpha {alpha}",
                    place(at),
                    check.charts[chart].path.display()
                )
            })
            .collect();
        let line = format!(
            "{} neither opaque nor see-through {at_full}",
            count_of(found.partial.count, "pixel is", "pixels are")
        );
        println!("charts: FAILED, {line}; the first: {}", shown[0]);
        writeln!(failures, "charts: {line}:\n  {}", shown.join("\n  ")).unwrap();
    }

    // The overview.
    let missing: Vec<Address> = made.difference(&check.overview_tiles).copied().collect();
    let extra: Vec<Address> = check.overview_tiles.difference(&made).copied().collect();
    if missing.is_empty() && extra.is_empty() && found.differing.count == 0 {
        println!(
            "overview: {} pixels of {} tiles at zooms {lowest} to {highest}, all as the charts' own tiles laid over one another and averaged",
            found.compared * (size * size) as u64,
            found.compared
        );
    } else {
        let pixel = |&((at, row, column), theirs, ours): &(Spot, [u8; BPP], [u8; BPP])| {
            format!(
                "{} pixel {column},{row} is {theirs:?} in the overview and {ours:?} from the charts",
                place(at)
            )
        };
        let mut parts = Vec::new();
        if found.differing.count > 0 {
            parts.push(format!(
                "{} of {} {} from the charts' own tiles, first {}",
                count_of(found.differing.count, "pixel", "pixels"),
                count_of(found.differing_tiles, "tile", "tiles"),
                if found.differing.count == 1 {
                    "differs"
                } else {
                    "differ"
                },
                pixel(&found.differing.first[0])
            ));
        }
        for (tiles, what) in [
            (&missing, "missing from the overview"),
            (&extra, "in the overview and not made by the charts"),
        ] {
            if !tiles.is_empty() {
                parts.push(format!(
                    "{} {what}: {}",
                    count_of(tiles.len() as u64, "tile is", "tiles are"),
                    names(tiles)
                ));
            }
        }
        println!("overview: FAILED, {}", parts.join("; "));
        writeln!(failures, "overview: {}", parts.join("\noverview: ")).unwrap();
        for difference in &found.differing.first {
            writeln!(failures, "  {}", pixel(difference)).unwrap();
        }
    }

    // The seams.
    let (first, last) = (check.overview_zoom + 1, top - 1);
    let (share, least) = (check.share, check.least_alpha);
    if first > last {
        println!("seams: passed over, no zoom lies between the overview and full detail");
    } else {
        let most = found
            .least_alpha
            .map_or(0.0, |least| f64::from(255 - least) / 255.0 * 100.0);
        let counts = format!(
            "zooms {first} to {last}, {} of {} pixels where the merged map is opaque are see-through in the charts' own tiles, the most by {most:.1} %",
            found.see_through, found.opaque
        );
        if found.failing.count == 0 {
            println!("seams: {counts}, none by more than {share} %");
        } else {
            let shown: Vec<String> = found
                .failing
                .first
                .iter()
                .map(|&((at, row, column), alpha)| {
                    format!(
                        "{} pixel {column},{row} has alpha {alpha} in the charts' own tiles and 255 in the merged map",
                        place(at)
                    )
                })
                .collect();
            let at_zooms: Vec<String> = found
                .failing_at
                .iter()
                .map(|(zoom, count)| format!("{count} at zoom {zoom}"))
                .collect();
            let line = format!(
                "{} by more than {share} % (alpha below {least}): {}, the least alpha {}",
                count_of(
                    found.failing.count,
                    "pixel is see-through",
                    "pixels are see-through"
                ),
                at_zooms.join(", "),
                found.least_alpha.expect("a pixel failed")
            );
            println!("seams: FAILED, {line}; {counts}; first {}", shown[0]);
            writeln!(failures, "seams: {line}:\n  {}", shown.join("\n  ")).unwrap();
        }
    }
    failures
}

// The pieces of the check, on blocks and pixels worked by hand.

#[test]
fn a_block_is_averaged_as_the_program_averages_it() {
    // All opaque: the plain mean, 13, 23 and 33.
    assert_eq!(
        mean_of_four([
            [10, 20, 30, 255],
            [12, 22, 32, 255],
            [14, 24, 34, 255],
            [16, 26, 36, 255],
        ]),
        [13, 23, 33, 255]
    );
    // Two see-through: their colors do not count, and the alpha is halved,
    // 127.5 going up to 128.
    assert_eq!(
        mean_of_four([
            [80, 90, 100, 255],
            [200, 200, 200, 0],
            [80, 90, 100, 255],
            [200, 200, 200, 0],
        ]),
        [80, 90, 100, 128]
    );
    // Means that end in one half go up: 1.5, 2.5 and 9.5 from two pixels,
    // and 0.5 from four.
    assert_eq!(
        mean_of_four([[1, 2, 9, 255], [2, 3, 10, 255], [0; 4], [0; 4]]),
        [2, 3, 10, 128]
    );
    assert_eq!(
        mean_of_four([
            [0, 0, 0, 255],
            [0, 0, 0, 255],
            [1, 1, 1, 255],
            [1, 1, 1, 255]
        ]),
        [1, 1, 1, 255]
    );
    // Three of four shown, and a color that does not end in a half.
    assert_eq!(
        mean_of_four([
            [10, 20, 30, 255],
            [10, 20, 31, 255],
            [10, 21, 32, 255],
            [0; 4],
        ]),
        [10, 20, 31, 191]
    );
    // All see-through: nothing, whatever colors lie under it.
    assert_eq!(mean_of_four([[7, 8, 9, 0]; 4]), [0; 4]);
    // An alpha that rounds to nothing leaves the color in place.
    assert_eq!(
        mean_of_four([[100, 110, 120, 1], [0; 4], [0; 4], [0; 4]]),
        [100, 110, 120, 0]
    );
}

#[test]
fn a_tile_under_another_is_averaged_into_its_quarter() {
    // A tile of 4 by 4 pixels, each block of 2 by 2 its own gray.
    let gray = |value: u8| [value, value, value, 255];
    let mut child = Vec::new();
    for row in [[1, 2], [1, 2], [3, 4], [3, 4]] {
        for value in [row[0], row[0], row[1], row[1]] {
            child.extend_from_slice(&gray(value));
        }
    }
    // It goes into the south-east quarter, quarter 3, and nothing else
    // changes.
    let mut parent = vec![0u8; 4 * 4 * BPP];
    average_into(&mut parent, &child, 4, 3);
    let pixel = |x: usize, y: usize| parent[(4 * y + x) * BPP..][..BPP].to_vec();
    for y in 0..4 {
        for x in 0..4 {
            let expected = match (x, y) {
                (2, 2) => gray(1),
                (3, 2) => gray(2),
                (2, 3) => gray(3),
                (3, 3) => gray(4),
                _ => [0; 4],
            };
            assert_eq!(pixel(x, y), expected, "pixel {x},{y}");
        }
    }
}

/// The alpha of pixels drawn over one another, the first at the bottom.
fn drawn_alpha(pixels: &[u8]) -> u8 {
    to_byte(
        pixels
            .iter()
            .fold(0.0, |under, &over| source_over(over, under)),
    )
}

#[test]
fn a_pixel_drawn_over_another_has_the_alpha_of_source_over() {
    let drawn = drawn_alpha;
    // Two half see-through pixels, of alpha 127: 127 / 255 and then that much
    // of what is left, 190.75 of 255.
    assert_eq!(drawn(&[127, 127]), 191);
    // Opaque over anything, and anything over opaque.
    for other in [0, 1, 127, 243, 255] {
        assert_eq!(drawn(&[other, 255]), 255);
        assert_eq!(drawn(&[255, other]), 255);
    }
    // Nothing over a pixel leaves it, and nothing over nothing is nothing.
    assert_eq!(drawn(&[200, 0]), 200);
    assert_eq!(drawn(&[0, 0]), 0);
}

#[test]
fn a_region_is_held_to_its_share_at_the_seams() {
    assert_eq!(share_of("lower-48"), 5);
    assert_eq!(share_of("lower-48-enroute-low"), 30);
    assert_eq!(share_of("a region that the table does not name"), 5);
    // The line between what passes and what fails: 5 % see-through is an
    // alpha of 242.25, and 30 % is one of 178.5.
    for (share, alpha) in [(5, 243), (30, 179)] {
        assert_eq!(least_alpha_for(share), alpha);
        let needed = f64::from(100 - share) / 100.0 * 255.0;
        assert!(f64::from(alpha) >= needed);
        assert!(f64::from(alpha - 1) < needed);
    }
    // Two charts that meet in a pixel, half each: its alpha is 128 in each
    // chart's own tile. Drawn over one another they are a quarter
    // see-through, which fails at 5 % and passes at 30 %.
    assert_eq!(drawn_alpha(&[128, 128]), 192);
    assert!(drawn_alpha(&[128, 128]) < least_alpha_for(5));
    assert!(drawn_alpha(&[128, 128]) >= least_alpha_for(30));
    // Three charts, a third each: 29.6 % see-through, which passes at 30 %.
    assert_eq!(drawn_alpha(&[85, 85, 85]), 179);
    assert!(drawn_alpha(&[85, 85, 85]) >= least_alpha_for(30));
}

#[test]
fn a_coarser_tile_is_repeated_over_the_tiles_under_it() {
    // A tile of 4 by 4 pixels, each with a gray of its own: ten times its
    // row, and its column.
    let coarse: Vec<u8> = (0..4u8)
        .flat_map(|row| (0..4u8).map(move |column| 10 * row + column))
        .flat_map(|gray| [gray, gray, gray, 255])
        .collect();
    let grays =
        |tile: Pixels| -> Vec<u8> { tile.as_chunks::<BPP>().0.iter().map(|p| p[0]).collect() };

    // One zoom finer: each quarter of the tile, each pixel 2 by 2.
    let quarter = |column: u32, row: u32| {
        let at = (11, 602 + column, 776 + row);
        assert_eq!(above(at, 1), (10, 301, 388));
        grays(repeated(&coarse, 4, at, 1))
    };
    #[rustfmt::skip]
    let expected = [
        ((0, 0), [0, 0, 1, 1, 0, 0, 1, 1, 10, 10, 11, 11, 10, 10, 11, 11]),
        ((1, 0), [2, 2, 3, 3, 2, 2, 3, 3, 12, 12, 13, 13, 12, 12, 13, 13]),
        ((0, 1), [20, 20, 21, 21, 20, 20, 21, 21, 30, 30, 31, 31, 30, 30, 31, 31]),
        ((1, 1), [22, 22, 23, 23, 22, 22, 23, 23, 32, 32, 33, 33, 32, 32, 33, 33]),
    ];
    for ((column, row), pixels) in expected {
        assert_eq!(quarter(column, row), pixels, "quarter {column},{row}");
    }

    // Two zooms finer: each of the 16 tiles under it is one pixel of it, all
    // over.
    for row in 0..4u32 {
        for column in 0..4u32 {
            let at = (12, 1204 + column, 1552 + row);
            assert_eq!(above(at, 2), (10, 301, 388));
            let gray = (10 * row + column) as u8;
            assert_eq!(
                grays(repeated(&coarse, 4, at, 2)),
                [gray; 16],
                "tile {column},{row}"
            );
        }
    }
}

#[test]
fn a_chart_past_its_last_zoom_is_drawn_from_its_tile_enlarged() {
    // A coarse chart's tile of 4 by 4 pixels, of which the western column is
    // there. One zoom past its last, the north-west quarter is two columns of
    // chart, and the north-east quarter has none.
    let column_of = |columns: [u8; 4]| -> Vec<u8> {
        (0..4)
            .flat_map(|_| columns)
            .flat_map(|alpha| [9, 9, 9, alpha])
            .collect()
    };
    let coarse = column_of([255, 0, 0, 0]);
    // A finer chart at its own zoom: half see-through in its two middle
    // columns.
    let fine = column_of([0, 128, 128, 0]);

    for (column, alphas) in [(0, [255, 255, 128, 0]), (1, [0, 128, 128, 0])] {
        let at = (11, 602 + column, 776);
        let mut drawn = vec![0f64; 16];
        draw_over(&mut drawn, &repeated(&coarse, 4, at, 1));
        draw_over(&mut drawn, &fine);
        let bytes: Vec<u8> = drawn.into_iter().map(to_byte).collect();
        let expected: Vec<u8> = (0..4).flat_map(|_| alphas).collect();
        assert_eq!(bytes, expected, "quarter {column},0");
    }
}
