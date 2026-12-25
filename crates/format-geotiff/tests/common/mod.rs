//! Test support: builds small TIFF files in memory, and finds the sample
//! chart for the tests that need the real file.

#![allow(dead_code)]

use std::path::PathBuf;

use weezl::{BitOrder, encode::Encoder};

/// What to put after the last row of every LZW strip.
#[derive(Clone, Copy, PartialEq)]
pub enum Stray {
    Nothing,
    /// A few extra pixels inside the LZW stream.
    ExtraBytes,
    /// Extra data whose end is cut off and replaced by garbage.
    Garbage,
    /// No stray data: instead, half of the strip's data is missing.
    Truncated,
}

/// A small TIFF, described field by field: a palette image in strips unless
/// the fields say otherwise.
pub struct TestTiff {
    pub width: u32,
    pub height: u32,
    /// The samples of a pixel: 1 for a palette image, 3 for red, green and
    /// blue. `pixels` holds that many bytes a pixel.
    pub samples: u32,
    /// The width and height of a tile, to store the image in tiles and not
    /// in strips.
    pub tile: Option<(u32, u32)>,
    /// A ModelTransformation matrix, written in place of the pixel scale
    /// and the tiepoint when the file is georeferenced.
    pub matrix: Option<[f64; 16]>,
    pub rows_per_strip: u32,
    pub lzw: bool,
    pub big_endian: bool,
    pub pixels: Vec<u8>,
    /// 768 values: all reds, then all greens, then all blues.
    pub color_map: Vec<u16>,
    /// Write the Washington sectional's georeferencing tags.
    pub georeferenced: bool,
    /// The values of the GeoDoubleParams tag, which the GeoTIFF keys of a
    /// georeferenced file point at. They are Washington's unless set: the
    /// origin's latitude and longitude, the two standard parallels, the false
    /// easting and northing, then the inverse flattening and the semi-major
    /// axis.
    pub geo_doubles: [f64; 8],
    /// Replace the value of a GeoTIFF key that is stored as a SHORT.
    pub geo_key_overrides: Vec<(u16, u16)>,
    /// Leave these GeoTIFF keys out of the directory.
    pub geo_keys_removed: Vec<u16>,
    pub stray: Stray,
    /// Add or replace one-value SHORT tags: (tag, value).
    pub short_tags: Vec<(u16, u16)>,
    /// The samples are 32-bit floats: `pixels` holds four bytes a sample, in
    /// the machine's byte order. They are written with the floating-point
    /// predictor.
    pub float: bool,
    /// The text of the GDAL_NODATA tag, byte for byte as it is written.
    pub no_data: Option<Vec<u8>>,
    /// Write the georeferencing tags of a USGS elevation file, whose keys
    /// name a geographic system.
    pub geographic: bool,
    /// The NewSubfileType tag.
    pub subfile_type: Option<u32>,
    /// A second image in the same file, behind this one.
    pub overview: Option<Box<TestTiff>>,
    /// A strip or tile that has no data: its byte count is zero.
    pub empty_block: Option<usize>,
}

/// Deterministic pixels with some repetition, so LZW has work to do.
pub fn pattern(width: u32, height: u32) -> Vec<u8> {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut pixels = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let noise = (state % 7) as u32;
            pixels.push(((x / 5 + y / 3 + noise) % 256) as u8);
        }
    }
    pixels
}

/// Heights that rise across the image, with now and then any bit pattern at
/// all, four bytes a sample in the machine's byte order.
pub fn heights(width: u32, height: u32) -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut samples = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let bits = if state.is_multiple_of(16) {
                (state >> 32) as u32
            } else {
                (100.0 + x as f32 * 0.25 + y as f32 * 0.5).to_bits()
            };
            samples.extend_from_slice(&bits.to_ne_bytes());
        }
    }
    samples
}

/// The floating-point predictor's writing side, on one row of floats in the
/// machine's byte order: the plain inverse of Adobe's TIFF Technical Note 3.
fn predict(row: &mut [u8]) {
    let samples: Vec<u32> = row
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_ne_bytes(*bytes))
        .collect();
    // Four runs: every sample's most significant byte first.
    for (x, sample) in samples.iter().enumerate() {
        for (run, byte) in sample.to_be_bytes().into_iter().enumerate() {
            row[run * samples.len() + x] = byte;
        }
    }
    // Each byte but the first becomes its difference from the one before it.
    for i in (1..row.len()).rev() {
        row[i] = row[i].wrapping_sub(row[i - 1]);
    }
}

impl TestTiff {
    /// A band of floats in tiles, as the USGS elevation files are.
    pub fn float(width: u32, height: u32, tile: (u32, u32)) -> Self {
        TestTiff {
            float: true,
            tile: Some(tile),
            pixels: heights(width, height),
            ..TestTiff::new(width, height)
        }
    }

    /// A full-color image in tiles, as the FAA's IFR enroute charts are.
    pub fn tiled_color(width: u32, height: u32, tile: (u32, u32)) -> Self {
        TestTiff {
            samples: 3,
            tile: Some(tile),
            pixels: pattern(width * 3, height),
            ..TestTiff::new(width, height)
        }
    }

    pub fn new(width: u32, height: u32) -> Self {
        // Entry i is (i, 255 - i, i / 2), stored the way TIFF wants it: times 257.
        let mut color_map = Vec::with_capacity(768);
        color_map.extend((0..256u16).map(|i| i * 257));
        color_map.extend((0..256u16).map(|i| (255 - i) * 257));
        color_map.extend((0..256u16).map(|i| (i / 2) * 257));
        TestTiff {
            width,
            height,
            samples: 1,
            tile: None,
            matrix: None,
            rows_per_strip: 1,
            lzw: true,
            big_endian: false,
            pixels: pattern(width, height),
            color_map,
            georeferenced: false,
            geo_doubles: WASHINGTON_GEO_DOUBLES,
            geo_key_overrides: Vec::new(),
            geo_keys_removed: Vec::new(),
            stray: Stray::Nothing,
            short_tags: Vec::new(),
            float: false,
            no_data: None,
            geographic: false,
            subfile_type: None,
            overview: None,
            empty_block: None,
        }
    }

    pub fn build(&self) -> Vec<u8> {
        let be = self.big_endian;
        let b16 = |v: u16| if be { v.to_be_bytes() } else { v.to_le_bytes() };
        let b32 = |v: u32| if be { v.to_be_bytes() } else { v.to_le_bytes() };

        let mut file = Vec::new();
        file.extend_from_slice(if be { b"MM" } else { b"II" });
        file.extend_from_slice(&b16(42));
        file.extend_from_slice(&[0; 4]); // the directory offset, filled in at the end

        let (directory, next) = self.append(&mut file);
        file[4..8].copy_from_slice(&b32(directory));
        if let Some(overview) = &self.overview {
            assert_eq!(overview.big_endian, be);
            let (second, _) = overview.append(&mut file);
            file[next..next + 4].copy_from_slice(&b32(second));
        }
        file
    }

    /// Appends this image's data and its directory to the file. Returns where
    /// the directory lies, and where its offset of the next one is.
    fn append(&self, file: &mut Vec<u8>) -> (u32, usize) {
        let be = self.big_endian;
        let b16 = |v: u16| if be { v.to_be_bytes() } else { v.to_le_bytes() };
        let b32 = |v: u32| if be { v.to_be_bytes() } else { v.to_le_bytes() };
        let b64 = |v: f64| if be { v.to_be_bytes() } else { v.to_le_bytes() };

        // Strips, or tiles. A tile at the right or at the bottom is stored
        // whole, filled up with a value that is not in the image.
        let samples = self.samples as usize;
        let pixel = samples * if self.float { 4 } else { 1 };
        let row_bytes = self.width as usize * pixel;
        let blocks: Vec<Vec<u8>> = match self.tile {
            None => self
                .pixels
                .chunks(row_bytes * self.rows_per_strip as usize)
                .map(<[u8]>::to_vec)
                .collect(),
            Some((tile_width, tile_height)) => {
                let mut tiles = Vec::new();
                for top in (0..self.height).step_by(tile_height as usize) {
                    for left in (0..self.width).step_by(tile_width as usize) {
                        let mut tile = vec![0xEE; (tile_width * tile_height) as usize * pixel];
                        for y in top..(top + tile_height).min(self.height) {
                            let across = (tile_width.min(self.width - left)) as usize * pixel;
                            let from = y as usize * row_bytes + left as usize * pixel;
                            let to = ((y - top) * tile_width) as usize * pixel;
                            tile[to..to + across]
                                .copy_from_slice(&self.pixels[from..from + across]);
                        }
                        tiles.push(tile);
                    }
                }
                tiles
            }
        };
        let mut offsets = Vec::new();
        let mut counts = Vec::new();
        // The predictor works on one row of a strip or a tile at a time.
        let block_row = self
            .tile
            .map_or(row_bytes, |(tile_width, _)| tile_width as usize * pixel);
        for (index, rows) in blocks.iter().enumerate() {
            if self.empty_block == Some(index) {
                offsets.push(0);
                counts.push(0);
                continue;
            }
            let mut rows = rows.clone();
            if self.float {
                rows.chunks_mut(block_row).for_each(predict);
            }
            let data = if self.lzw {
                let mut plain = rows.to_vec();
                match self.stray {
                    Stray::ExtraBytes => plain.extend_from_slice(&[1, 2, 3]),
                    Stray::Garbage => plain.extend((0..64u32).map(|i| (i * 97 + 13) as u8)),
                    Stray::Nothing | Stray::Truncated => {}
                }
                let mut packed = Encoder::with_tiff_size_switch(BitOrder::Msb, 8)
                    .encode(&plain)
                    .unwrap();
                match self.stray {
                    Stray::Garbage => {
                        packed.truncate(packed.len() - 40);
                        packed.extend_from_slice(&[0xff; 4]);
                    }
                    Stray::Truncated => packed.truncate(packed.len() / 2),
                    Stray::Nothing | Stray::ExtraBytes => {}
                }
                packed
            } else if self.stray == Stray::Truncated {
                rows[..rows.len() / 2].to_vec()
            } else {
                rows.to_vec()
            };
            offsets.push(file.len() as u32);
            counts.push(data.len() as u32);
            file.extend_from_slice(&data);
        }

        // Tags as (tag, field type, count, value bytes), in file byte order.
        const ASCII: u16 = 2;
        const SHORT: u16 = 3;
        const LONG: u16 = 4;
        const DOUBLE: u16 = 12;
        let shorts = |v: &[u16]| v.iter().flat_map(|x| b16(*x)).collect::<Vec<u8>>();
        let longs = |v: &[u32]| v.iter().flat_map(|x| b32(*x)).collect::<Vec<u8>>();
        let doubles = |v: &[f64]| v.iter().flat_map(|x| b64(*x)).collect::<Vec<u8>>();
        let mut tags: Vec<(u16, u16, u32, Vec<u8>)> = vec![
            (256, LONG, 1, longs(&[self.width])),
            (257, LONG, 1, longs(&[self.height])),
            (
                258,
                SHORT,
                self.samples,
                shorts(&vec![if self.float { 32 } else { 8 }; samples]),
            ),
            (259, SHORT, 1, shorts(&[if self.lzw { 5 } else { 1 }])),
            (277, SHORT, 1, shorts(&[self.samples as u16])),
        ];
        // A palette with its color map, red, green and blue side by side, or
        // floats with the floating-point predictor.
        if self.float {
            tags.push((262, SHORT, 1, shorts(&[1])));
            tags.push((317, SHORT, 1, shorts(&[3])));
            tags.push((339, SHORT, 1, shorts(&[3])));
        } else if self.samples == 1 {
            tags.push((262, SHORT, 1, shorts(&[3])));
            tags.push((320, SHORT, 768, shorts(&self.color_map)));
        } else {
            tags.push((262, SHORT, 1, shorts(&[2])));
            tags.push((284, SHORT, 1, shorts(&[1])));
        }
        match self.tile {
            None => {
                tags.push((273, LONG, offsets.len() as u32, longs(&offsets)));
                tags.push((278, LONG, 1, longs(&[self.rows_per_strip])));
                tags.push((279, LONG, counts.len() as u32, longs(&counts)));
            }
            Some((tile_width, tile_height)) => {
                tags.push((322, LONG, 1, longs(&[tile_width])));
                tags.push((323, LONG, 1, longs(&[tile_height])));
                tags.push((324, LONG, offsets.len() as u32, longs(&offsets)));
                tags.push((325, LONG, counts.len() as u32, longs(&counts)));
            }
        }
        if self.georeferenced || self.geographic {
            let (mut keys, key_doubles, ascii, pixel_scale, tiepoint) = if self.geographic {
                (
                    elevation_key_directory(),
                    ELEVATION_GEO_DOUBLES.to_vec(),
                    b"NAD83|\0".to_vec(),
                    ELEVATION_PIXEL_SCALE,
                    ELEVATION_TIEPOINT,
                )
            } else {
                (
                    washington_key_directory(),
                    self.geo_doubles.to_vec(),
                    b"Lambert Conformal Conic|NAD83|\0".to_vec(),
                    WASHINGTON_PIXEL_SCALE,
                    WASHINGTON_TIEPOINT,
                )
            };
            for (key, value) in &self.geo_key_overrides {
                let at = keys.chunks(4).position(|k| k[0] == *key).unwrap() * 4;
                keys[at + 3] = *value;
            }
            for key in &self.geo_keys_removed {
                let at = keys.chunks(4).position(|k| k[0] == *key).unwrap() * 4;
                keys.drain(at..at + 4);
                keys[3] -= 1;
            }
            match &self.matrix {
                Some(matrix) => tags.push((34264, DOUBLE, 16, doubles(matrix))),
                None => {
                    tags.push((33550, DOUBLE, 3, doubles(&pixel_scale)));
                    tags.push((33922, DOUBLE, 6, doubles(&tiepoint)));
                }
            }
            tags.push((34735, SHORT, keys.len() as u32, shorts(&keys)));
            tags.push((
                34736,
                DOUBLE,
                key_doubles.len() as u32,
                doubles(&key_doubles),
            ));
            tags.push((34737, ASCII, ascii.len() as u32, ascii));
        }
        if let Some(subfile_type) = self.subfile_type {
            tags.push((254, LONG, 1, longs(&[subfile_type])));
        }
        if let Some(text) = &self.no_data {
            tags.push((42113, ASCII, text.len() as u32, text.clone()));
        }
        for (tag, value) in &self.short_tags {
            tags.retain(|t| t.0 != *tag);
            tags.push((*tag, SHORT, 1, shorts(&[*value])));
        }
        tags.sort_by_key(|t| t.0);

        // Values longer than four bytes go before the directory.
        let mut entries = Vec::new();
        for (tag, field_type, count, value) in &tags {
            let mut field = [0u8; 4];
            if value.len() <= 4 {
                field[..value.len()].copy_from_slice(value);
            } else {
                if file.len() % 2 == 1 {
                    file.push(0);
                }
                field = b32(file.len() as u32);
                file.extend_from_slice(value);
            }
            entries.extend_from_slice(&b16(*tag));
            entries.extend_from_slice(&b16(*field_type));
            entries.extend_from_slice(&b32(*count));
            entries.extend_from_slice(&field);
        }
        if file.len() % 2 == 1 {
            file.push(0);
        }
        let directory = file.len() as u32;
        file.extend_from_slice(&b16(tags.len() as u16));
        file.extend_from_slice(&entries);
        let next = file.len();
        file.extend_from_slice(&b32(0));
        (directory, next)
    }
}

// The georeferencing tags of the Washington sectional, edition 99, copied
// from the file.
pub const WASHINGTON_PIXEL_SCALE: [f64; 3] = [42.33192632402879, 42.3307733461536, 0.0];
pub const WASHINGTON_TIEPOINT: [f64; 6] =
    [0.0, 0.0, 0.0, -379219.09883205785, 234667.26204626347, 0.0];
pub const WASHINGTON_GEO_DOUBLES: [f64; 8] = [
    38.16666666666666,
    -75.5,
    38.66666666666666,
    33.33333333333334,
    0.0,
    0.0,
    298.2572221010002,
    6378137.0,
];

pub fn washington_key_directory() -> Vec<u16> {
    #[rustfmt::skip]
    let keys = vec![
        1, 1, 0, 18,
        1024, 0, 1, 1,
        1025, 0, 1, 1,
        1026, 34737, 24, 0,
        2048, 0, 1, 4269,
        2049, 34737, 6, 24,
        2054, 0, 1, 9102,
        2057, 34736, 1, 7,
        2059, 34736, 1, 6,
        3072, 0, 1, 32767,
        3074, 0, 1, 32767,
        3075, 0, 1, 8,
        3076, 0, 1, 9001,
        3078, 34736, 1, 2,
        3079, 34736, 1, 3,
        3084, 34736, 1, 1,
        3085, 34736, 1, 0,
        3086, 34736, 1, 4,
        3087, 34736, 1, 5,
    ];
    keys
}

// The georeferencing tags of the USGS elevation file USGS_1_n40w078, copied
// from the file. The doubles are the inverse flattening and the semi-major
// axis.
pub const ELEVATION_PIXEL_SCALE: [f64; 3] = [0.000277777777786999, 0.0002777777777870148, 0.0];
pub const ELEVATION_TIEPOINT: [f64; 6] =
    [0.0, 0.0, 0.0, -78.0016666663829, 40.001666666984015, 0.0];
pub const ELEVATION_GEO_DOUBLES: [f64; 2] = [298.257222101004, 6378137.0];

pub fn elevation_key_directory() -> Vec<u16> {
    #[rustfmt::skip]
    let keys = vec![
        1, 1, 0, 7,
        1024, 0, 1, 2,
        1025, 0, 1, 1,
        2048, 0, 1, 4269,
        2049, 34737, 6, 0,
        2054, 0, 1, 9102,
        2057, 34736, 1, 1,
        2059, 34736, 1, 0,
    ];
    keys
}

/// Where the first image directory of a little-endian file keeps the four
/// value bytes of a tag: the value itself, or where the values lie.
fn value_field(file: &[u8], tag: u16) -> usize {
    let short = |at: usize| u16::from_le_bytes(file[at..at + 2].try_into().unwrap());
    let directory = u32::from_le_bytes(file[4..8].try_into().unwrap()) as usize;
    let entry = (0..usize::from(short(directory)))
        .map(|entry| directory + 2 + entry * 12)
        .find(|at| short(*at) == tag)
        .unwrap();
    entry + 8
}

/// Writes another number into a tag of one LONG value, in a little-endian
/// file as `TestTiff` builds it. This is how a test gives a file a size that
/// its data does not have.
pub fn set_long(file: &mut [u8], tag: u16, value: u32) {
    let at = value_field(file, tag);
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// Writes another number into the last value of a tag of several LONG
/// values, such as the place of the last tile.
pub fn set_last_long(file: &mut [u8], tag: u16, value: u32) {
    let field = value_field(file, tag);
    let long = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
    let at = long(field) + (long(field - 4) - 1) * 4;
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// Writes another count into a tag's entry and leaves the rest of the entry
/// as it is, in a little-endian file as `TestTiff` builds it.
pub fn set_count(file: &mut [u8], tag: u16, count: u32) {
    let at = value_field(file, tag) - 4;
    file[at..at + 4].copy_from_slice(&count.to_le_bytes());
}

/// Writes another field type into a tag's entry.
pub fn set_field_type(file: &mut [u8], tag: u16, field_type: u16) {
    let at = value_field(file, tag) - 6;
    file[at..at + 2].copy_from_slice(&field_type.to_le_bytes());
}

/// The bytes of one value of a tag, from the field type in its entry.
fn value_size(file: &[u8], tag: u16) -> usize {
    let at = value_field(file, tag) - 6;
    match u16::from_le_bytes(file[at..at + 2].try_into().unwrap()) {
        1 | 2 => 1,
        3 => 2,
        4 => 4,
        12 => 8,
        other => panic!("tag {tag} has field type {other}"),
    }
}

/// The values of a tag, byte for byte as the file has them.
pub fn values(file: &[u8], tag: u16) -> Vec<u8> {
    let field = value_field(file, tag);
    let long = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
    let len = long(field - 4) * value_size(file, tag);
    let at = if len <= 4 { field } else { long(field) };
    file[at..at + len].to_vec()
}

/// Gives a tag `count` values: the bytes given here first, then zeros. Values
/// of more than four bytes go to the end of the file, and the entry points
/// there, so that a count of any size lies inside the file.
pub fn set_values(file: &mut Vec<u8>, tag: u16, count: u32, first: &[u8]) {
    let len = count as usize * value_size(file, tag);
    let mut all = first.to_vec();
    all.resize(len, 0);
    set_count(file, tag, count);
    let field = value_field(file, tag);
    if len <= 4 {
        file[field..field + 4].fill(0);
        file[field..field + len].copy_from_slice(&all);
    } else {
        let end = file.len() as u32;
        file[field..field + 4].copy_from_slice(&end.to_le_bytes());
        file.extend_from_slice(&all);
    }
}

/// Gives a tag another count and keeps the values that it has at the front.
pub fn give_count(file: &mut Vec<u8>, tag: u16, count: u32) {
    let old = values(file, tag);
    set_values(file, tag, count, &old);
}

/// The Washington sectional in `testdata/`, for the tests that need the real
/// chart. Their expected values belong to edition 99, so any other edition
/// is refused.
pub fn washington_chart() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/Washington");
    let chart = dir.join("Washington SEC.tif");
    assert!(
        chart.exists(),
        "the Washington chart is not in testdata/: run scripts/fetch-sample.sh"
    );
    let edition = std::fs::read_to_string(dir.join("edition.json")).unwrap_or_default();
    assert!(
        edition.contains("\"editionNumber\":99,"),
        "testdata/ holds another edition than 99, which these expected values belong to: {edition}"
    );
    chart
}

/// FNV-1a, the hash used for the pixel reference values.
pub fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

pub const FNV_START: u64 = 0xcbf2_9ce4_8422_2325;
