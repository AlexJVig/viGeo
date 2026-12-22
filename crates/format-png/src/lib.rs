//! A small PNG writer.
//!
//! It takes an image of 8-bit red, green, blue and alpha, and writes a PNG
//! that decodes to exactly those pixels. The kind of PNG depends on how many
//! colors the image has:
//!
//! - With 256 colors or fewer, a palette. Each pixel takes one byte, however
//!   few colors there are, and the rows have no filter.
//! - With more, and every pixel opaque, full color: red, green and blue.
//! - With more, and some pixel not opaque, full color with alpha.
//!
//! A full color image is prepared twice, once with the row filters and once
//! without, and the smaller of the two files is kept. There is no reader
//! here.
//!
//! The file layout is written from the PNG specification: a signature, a
//! header chunk, a palette chunk where there is one, the pixel data as one
//! zlib stream, and an end chunk, each chunk with a CRC-32 check. Only the
//! zlib compression comes from outside, from the `miniz_oxide` crate.
//!
//! The same pixels always give the same bytes.

use std::fmt;

/// How hard zlib works. Zero stores and ten tries hardest. Six is the usual
/// balance of size against time.
const COMPRESSION_LEVEL: u8 = 6;

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Bytes per pixel of the image that is given: red, green, blue, alpha.
const BPP: usize = 4;

/// The most colors that a palette holds.
const PALETTE_MAX: usize = 256;

/// Why an image could not be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A PNG cannot have a width or height of zero.
    Empty,
    /// The pixel buffer is not width times height times four bytes long.
    BufferSize { expected: u64, found: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Empty => write!(f, "a PNG cannot have a width or height of zero"),
            Error::BufferSize { expected, found } => write!(
                f,
                "the image needs {expected} bytes of pixels, but {found} were given"
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Encodes an image as a PNG file.
///
/// `pixels` holds the image row by row from the top, four bytes per pixel:
/// red, green, blue, alpha. Alpha is not premultiplied. The file decodes to
/// exactly these pixels. Its kind depends on the colors in the image, as the
/// top of this page says.
pub fn encode_rgba8(width: u32, height: u32, pixels: &[u8]) -> Result<Vec<u8>, Error> {
    if width == 0 || height == 0 {
        return Err(Error::Empty);
    }
    let expected = u64::from(width) * u64::from(height) * BPP as u64;
    if pixels.len() as u64 != expected {
        return Err(Error::BufferSize {
            expected,
            found: pixels.len(),
        });
    }

    // The palette's chunks, if the image gets a palette. They go between the
    // header and the data.
    let mut palette_chunks = Vec::new();
    let (color_type, data) = if let Some(image) = palette_image(width as usize, pixels) {
        // Only the colors that are not opaque get an alpha, and they come
        // first, so that the list of alphas stays short.
        let mut plte = Vec::with_capacity(image.colors.len() * 3);
        for color in &image.colors {
            plte.extend_from_slice(&color[..3]);
        }
        write_chunk(&mut palette_chunks, b"PLTE", &plte);
        let alphas: Vec<u8> = image
            .colors
            .iter()
            .map(|color| color[3])
            .take_while(|alpha| *alpha != 255)
            .collect();
        if !alphas.is_empty() {
            write_chunk(&mut palette_chunks, b"tRNS", &alphas);
        }
        (3, compress(&image.rows))
    } else if pixels
        .as_chunks::<BPP>()
        .0
        .iter()
        .all(|pixel| pixel[3] == 255)
    {
        let rgb: Vec<u8> = pixels
            .as_chunks::<BPP>()
            .0
            .iter()
            .flat_map(|&[red, green, blue, _]| [red, green, blue])
            .collect();
        (
            2,
            smaller_of_filtered_and_plain(width as usize * 3, 3, &rgb),
        )
    } else {
        (
            6,
            smaller_of_filtered_and_plain(width as usize * BPP, BPP, pixels),
        )
    };

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    // The bit depth is 8 in every kind. After the color type come the only
    // compression method, the only filter method, and no interlacing.
    header.extend_from_slice(&[8, color_type, 0, 0, 0]);

    let mut file = Vec::with_capacity(
        SIGNATURE.len() + header.len() + palette_chunks.len() + data.len() + 4 * 12,
    );
    file.extend_from_slice(&SIGNATURE);
    write_chunk(&mut file, b"IHDR", &header);
    file.extend_from_slice(&palette_chunks);
    write_chunk(&mut file, b"IDAT", &data);
    write_chunk(&mut file, b"IEND", &[]);
    Ok(file)
}

fn compress(rows: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(rows, COMPRESSION_LEVEL)
}

/// Compresses a full color image twice, with the row filters and with none,
/// and returns the shorter result. A chart's flat areas often do better with
/// no filter, and the filters win where the picture has smooth changes. On a
/// tie the one with no filter is kept.
fn smaller_of_filtered_and_plain(stride: usize, bytes_per_pixel: usize, pixels: &[u8]) -> Vec<u8> {
    let filtered = compress(&filter_rows(stride, bytes_per_pixel, pixels));
    let plain = compress(&unfiltered_rows(stride, pixels));
    if filtered.len() < plain.len() {
        filtered
    } else {
        plain
    }
}

/// An image that has a palette: its colors, and its rows ready to compress.
struct PaletteImage {
    /// The colors as red, green, blue, alpha. The ones that are not opaque
    /// come first. Both groups keep the order in which the colors first
    /// appear, reading the image row by row from the top left.
    colors: Vec<[u8; 4]>,
    /// Each row is a filter byte of 0, then one palette index for each pixel.
    rows: Vec<u8>,
}

/// Finds the image's colors, and gives up as soon as it has more than the
/// palette holds.
fn palette_image(width: usize, pixels: &[u8]) -> Option<PaletteImage> {
    let mut table = ColorTable::new();
    let mut rows = Vec::with_capacity(pixels.len() / BPP + pixels.len() / (width * BPP));
    let mut previous: Option<(u32, u8)> = None;
    for row in pixels.chunks_exact(width * BPP) {
        rows.push(0);
        for pixel in row.as_chunks::<BPP>().0 {
            let color = u32::from_le_bytes(*pixel);
            // A run of one color, as in a flat area, needs no look-up.
            let index = match previous {
                Some((last, index)) if last == color => index,
                _ => table.index_of(color)?,
            };
            previous = Some((color, index));
            rows.push(index);
        }
    }

    // Move the colors that are not opaque to the front, and give the indexes
    // their new numbers.
    let mut order: Vec<u8> = (0..table.colors.len()).map(|index| index as u8).collect();
    order.sort_by_key(|index| table.colors[usize::from(*index)] >> 24 == 255);
    let mut renumber = [0u8; PALETTE_MAX];
    for (new, old) in order.iter().enumerate() {
        renumber[usize::from(*old)] = new as u8;
    }
    for row in rows.chunks_exact_mut(width + 1) {
        for index in &mut row[1..] {
            *index = renumber[usize::from(*index)];
        }
    }
    let colors = order
        .iter()
        .map(|old| table.colors[usize::from(*old)].to_le_bytes())
        .collect();
    Some(PaletteImage { colors, rows })
}

/// The size of the color table, a power of two and at least four times the
/// most colors, so that a color is found within a step or two.
const TABLE_BITS: u32 = 10;
const TABLE_SIZE: usize = 1 << TABLE_BITS;

/// The colors of an image in order of first appearance, with a small hash
/// table to find a color again.
struct ColorTable {
    colors: Vec<u32>,
    /// The color that sits in each slot, valid where `slots` is not 0.
    keys: [u32; TABLE_SIZE],
    /// The slot's color number plus one, or 0 when the slot is empty.
    slots: [u16; TABLE_SIZE],
}

impl ColorTable {
    fn new() -> ColorTable {
        ColorTable {
            colors: Vec::with_capacity(PALETTE_MAX),
            keys: [0; TABLE_SIZE],
            slots: [0; TABLE_SIZE],
        }
    }

    /// The number of a color, which is new if it has not been seen. `None`
    /// when it would be the 257th.
    fn index_of(&mut self, color: u32) -> Option<u8> {
        let mut slot = (color.wrapping_mul(0x9e37_79b1) >> (32 - TABLE_BITS)) as usize;
        loop {
            match self.slots[slot] {
                0 => {
                    if self.colors.len() == PALETTE_MAX {
                        return None;
                    }
                    self.colors.push(color);
                    self.keys[slot] = color;
                    self.slots[slot] = self.colors.len() as u16;
                    return Some((self.colors.len() - 1) as u8);
                }
                number if self.keys[slot] == color => return Some((number - 1) as u8),
                _ => slot = (slot + 1) % TABLE_SIZE,
            }
        }
    }
}

/// One chunk: the data's length, the chunk's type, the data, and a CRC-32 of
/// the type and the data.
fn write_chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    file.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = file.len();
    file.extend_from_slice(kind);
    file.extend_from_slice(data);
    let crc = crc32(&file[start..]);
    file.extend_from_slice(&crc.to_be_bytes());
}

/// The CRC-32 that PNG uses, as its specification describes it.
fn crc32(bytes: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0u32; 256];
        let mut n = 0;
        while n < 256 {
            let mut c = n as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 == 1 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
                k += 1;
            }
            table[n] = c;
            n += 1;
        }
        table
    };
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc = TABLE[((crc ^ u32::from(*byte)) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xffff_ffff
}

/// Prepares the rows for compression, each with a filter byte of 0: the
/// bytes as they are.
fn unfiltered_rows(stride: usize, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() + pixels.len() / stride);
    for row in pixels.chunks_exact(stride) {
        out.push(0);
        out.extend_from_slice(row);
    }
    out
}

/// Prepares the rows for compression, with the row filters.
///
/// PNG lets each row be stored as differences from its neighbors, in one of
/// five ways, so that the compressor sees long runs of small numbers. Each
/// row here gets the way that leaves the smallest sum of absolute values,
/// the rule the PNG specification suggests. A tie goes to the earlier way.
/// The neighbors are `bytes_per_pixel` bytes apart.
fn filter_rows(stride: usize, bytes_per_pixel: usize, pixels: &[u8]) -> Vec<u8> {
    let rows = pixels.len() / stride;
    let mut out = Vec::with_capacity(pixels.len() + rows);
    let zeros = vec![0u8; stride];
    let mut candidate = vec![0u8; stride];
    let mut best = vec![0u8; stride];

    for (index, row) in pixels.chunks_exact(stride).enumerate() {
        let above = if index == 0 {
            &zeros[..]
        } else {
            &pixels[(index - 1) * stride..index * stride]
        };
        let mut best_kind = 0u8;
        let mut best_score = u64::MAX;
        for kind in 0u8..5 {
            for i in 0..stride {
                let left = if i >= bytes_per_pixel {
                    row[i - bytes_per_pixel]
                } else {
                    0
                };
                let up = above[i];
                let up_left = if i >= bytes_per_pixel {
                    above[i - bytes_per_pixel]
                } else {
                    0
                };
                let predicted = match kind {
                    0 => 0,
                    1 => left,
                    2 => up,
                    3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                    _ => paeth(left, up, up_left),
                };
                candidate[i] = row[i].wrapping_sub(predicted);
            }
            let score: u64 = candidate
                .iter()
                .map(|byte| u64::from((*byte as i8).unsigned_abs()))
                .sum();
            if score < best_score {
                best_score = score;
                best_kind = kind;
                std::mem::swap(&mut best, &mut candidate);
            }
        }
        out.push(best_kind);
        out.extend_from_slice(&best);
    }
    out
}

/// The Paeth predictor: whichever of the three neighbors is closest to
/// left + up - up_left.
fn paeth(left: u8, up: u8, up_left: u8) -> u8 {
    let (a, b, c) = (i16::from(left), i16::from(up), i16::from(up_left));
    let p = a + b - c;
    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if pa <= pb && pa <= pc {
        left
    } else if pb <= pc {
        up
    } else {
        up_left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_known_values() {
        // The check value of this CRC, from its catalogue entry.
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
        // Every PNG ends with the same chunk, whose CRC is well known.
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
    }

    #[test]
    fn paeth_picks_the_closest_neighbor() {
        assert_eq!(paeth(10, 20, 10), 20);
        assert_eq!(paeth(20, 10, 10), 20);
        assert_eq!(paeth(10, 10, 20), 10);
        assert_eq!(paeth(0, 0, 0), 0);
        assert_eq!(paeth(255, 0, 128), 128);
    }

    #[test]
    fn bad_input_is_refused() {
        assert_eq!(encode_rgba8(0, 4, &[]), Err(Error::Empty));
        assert_eq!(encode_rgba8(4, 0, &[]), Err(Error::Empty));
        assert_eq!(
            encode_rgba8(2, 2, &[0; 15]),
            Err(Error::BufferSize {
                expected: 16,
                found: 15
            })
        );
    }

    /// A file taken apart into its chunks, each one's type and data. The
    /// length and the CRC of every chunk are checked on the way.
    fn chunks(file: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
        assert_eq!(&file[..8], &SIGNATURE);
        let mut chunks = Vec::new();
        let mut at = SIGNATURE.len();
        while at < file.len() {
            let length = u32::from_be_bytes(file[at..at + 4].try_into().unwrap()) as usize;
            let kind: [u8; 4] = file[at + 4..at + 8].try_into().unwrap();
            let data = file[at + 8..at + 8 + length].to_vec();
            let crc =
                u32::from_be_bytes(file[at + 8 + length..at + 12 + length].try_into().unwrap());
            assert_eq!(crc, crc32(&file[at + 4..at + 8 + length]));
            chunks.push((kind, data));
            at += 12 + length;
        }
        assert_eq!(at, file.len());
        chunks
    }

    fn chunk_types(file: &[u8]) -> Vec<[u8; 4]> {
        chunks(file).iter().map(|(kind, _)| *kind).collect()
    }

    fn chunk_data(file: &[u8], kind: &[u8; 4]) -> Vec<u8> {
        let all = chunks(file);
        let found: Vec<_> = all.iter().filter(|(k, _)| k == kind).collect();
        assert_eq!(
            found.len(),
            1,
            "one {} chunk",
            String::from_utf8_lossy(kind)
        );
        found[0].1.clone()
    }

    /// The bit depth and the color type, from the header chunk.
    fn depth_and_color_type(file: &[u8]) -> (u8, u8) {
        let header = chunk_data(file, b"IHDR");
        (header[8], header[9])
    }

    /// The rows as they went into the compressor: each a filter byte, then
    /// the row's bytes.
    fn rows(file: &[u8]) -> Vec<u8> {
        miniz_oxide::inflate::decompress_to_vec_zlib(&chunk_data(file, b"IDAT")).unwrap()
    }

    /// One row of `count` opaque colors that are all different.
    fn different_colors(count: usize) -> Vec<u8> {
        (0..count)
            .flat_map(|i| [i as u8, (i >> 8) as u8, 7, 255])
            .collect()
    }

    #[test]
    fn the_file_has_the_png_layout() {
        // One color with alpha 7: a palette, with a transparency chunk.
        let file = encode_rgba8(3, 2, &[7; 24]).unwrap();
        assert_eq!(&file[..8], &SIGNATURE);
        // The header chunk: 13 bytes of data.
        assert_eq!(&file[8..16], &[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        assert_eq!(&file[16..24], &[0, 0, 0, 3, 0, 0, 0, 2]);
        assert_eq!(&file[24..29], &[8, 3, 0, 0, 0]);
        // The end chunk: no data, and its fixed CRC.
        assert_eq!(
            &file[file.len() - 12..],
            &[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82]
        );
    }

    #[test]
    fn a_full_color_file_has_the_png_layout() {
        let pixels = different_colors(300);
        let file = encode_rgba8(300, 1, &pixels).unwrap();
        assert_eq!(&file[..8], &SIGNATURE);
        assert_eq!(&file[8..16], &[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        assert_eq!(&file[16..24], &[0, 0, 1, 44, 0, 0, 0, 1]);
        // Color type 2, because every pixel is opaque.
        assert_eq!(&file[24..29], &[8, 2, 0, 0, 0]);
        assert_eq!(
            &file[file.len() - 12..],
            &[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82]
        );
    }

    #[test]
    fn the_chunks_come_in_the_order_that_png_wants() {
        let end = *b"IEND";
        let data = *b"IDAT";
        let header = *b"IHDR";
        // A palette with a color that is not opaque.
        let clear = encode_rgba8(2, 1, &[1, 2, 3, 4, 1, 2, 3, 255]).unwrap();
        assert_eq!(chunk_types(&clear), [header, *b"PLTE", *b"tRNS", data, end]);
        // A palette whose colors are all opaque.
        let opaque = encode_rgba8(2, 1, &[1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
        assert_eq!(chunk_types(&opaque), [header, *b"PLTE", data, end]);
        // Full color, with and without alpha.
        let rgb = encode_rgba8(300, 1, &different_colors(300)).unwrap();
        assert_eq!(chunk_types(&rgb), [header, data, end]);
        let mut with_alpha = different_colors(300);
        with_alpha[3] = 0;
        let rgba = encode_rgba8(300, 1, &with_alpha).unwrap();
        assert_eq!(chunk_types(&rgba), [header, data, end]);
    }

    #[test]
    fn a_palette_holds_the_colors_with_the_clear_ones_first() {
        let red = [255, 0, 0, 255];
        let half_green = [0, 255, 0, 128];
        let blue = [0, 0, 255, 255];
        let clear = [9, 9, 9, 0];
        let pixels: Vec<u8> = [
            red, half_green, red, blue, //
            clear, half_green, blue, red,
        ]
        .concat();
        let file = encode_rgba8(4, 2, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 3));
        // The colors in the order they first appear are red, half green, blue
        // and clear. The two that are not opaque move to the front.
        assert_eq!(
            chunk_data(&file, b"PLTE"),
            [0, 255, 0, 9, 9, 9, 255, 0, 0, 0, 0, 255]
        );
        // Only those two have an alpha.
        assert_eq!(chunk_data(&file, b"tRNS"), [128, 0]);
        // Each row has filter 0, then the new number of each pixel's color.
        assert_eq!(rows(&file), [0, 2, 0, 2, 3, 0, 1, 0, 3, 2]);
    }

    #[test]
    fn a_palette_of_opaque_colors_has_no_transparency_chunk() {
        let pixels = [10, 20, 30, 255, 40, 50, 60, 255, 10, 20, 30, 255];
        let file = encode_rgba8(3, 1, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 3));
        assert_eq!(chunk_data(&file, b"PLTE"), [10, 20, 30, 40, 50, 60]);
        assert!(!chunk_types(&file).contains(b"tRNS"));
        assert_eq!(rows(&file), [0, 0, 1, 0]);
    }

    #[test]
    fn a_palette_always_has_8_bits_a_pixel() {
        // One color, and two colors.
        for pixels in [
            [3, 4, 5, 255].repeat(6),
            [[3, 4, 5, 255], [5, 4, 3, 255]].concat().repeat(3),
        ] {
            let file = encode_rgba8(3, 2, &pixels).unwrap();
            assert_eq!(depth_and_color_type(&file), (8, 3));
            // Each row: the filter byte and three bytes.
            assert_eq!(rows(&file).len(), 2 * (1 + 3));
        }
    }

    #[test]
    fn a_color_is_all_four_bytes() {
        let file = encode_rgba8(2, 1, &[1, 2, 3, 255, 1, 2, 3, 254]).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 3));
        // The same red, green and blue, with two alphas, are two colors, and
        // the one that is not opaque comes first.
        assert_eq!(chunk_data(&file, b"PLTE"), [1, 2, 3, 1, 2, 3]);
        assert_eq!(chunk_data(&file, b"tRNS"), [254]);
        assert_eq!(rows(&file), [0, 1, 0]);
    }

    #[test]
    fn the_palette_ends_at_256_colors() {
        let file = encode_rgba8(256, 1, &different_colors(256)).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 3));
        assert_eq!(chunk_data(&file, b"PLTE").len(), 256 * 3);
        // The next color does not fit.
        let file = encode_rgba8(257, 1, &different_colors(257)).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 2));
        // A color that was seen before does not count again, however late it
        // comes. Then the 257th different color fails the palette.
        let mut pixels = different_colors(256);
        pixels.extend_from_slice(&[0, 0, 7, 255]);
        let file = encode_rgba8(257, 1, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 3));
        pixels.extend_from_slice(&[1, 1, 1, 255]);
        let file = encode_rgba8(258, 1, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 2));
    }

    #[test]
    fn more_colors_and_all_opaque_is_color_type_2() {
        let file = encode_rgba8(300, 1, &different_colors(300)).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 2));
        // A filter byte and three bytes for each pixel.
        assert_eq!(rows(&file).len(), 1 + 300 * 3);
    }

    #[test]
    fn more_colors_and_one_not_opaque_is_color_type_6() {
        let mut pixels = different_colors(300);
        pixels[299 * 4 + 3] = 254;
        let file = encode_rgba8(300, 1, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 6));
        assert_eq!(rows(&file).len(), 1 + 300 * 4);
    }

    #[test]
    fn the_unfiltered_rows_are_the_bytes_with_a_zero_in_front() {
        assert_eq!(
            unfiltered_rows(3, &[1, 2, 3, 4, 5, 6]),
            [0, 1, 2, 3, 0, 4, 5, 6]
        );
    }

    /// Flat areas of a few colors with sharp edges, and a transparent
    /// corner, like a chart tile. The first row has 256 more colors.
    fn flat_areas(width: usize, height: usize) -> Vec<u8> {
        let colors = [
            [255, 255, 255, 255],
            [216, 232, 246, 255],
            [120, 60, 150, 255],
            [0, 0, 0, 255],
        ];
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if y == 0 {
                    pixels.extend_from_slice(&[x as u8, 1, 2, 255]);
                } else if x + y < width / 3 {
                    pixels.extend_from_slice(&[0, 0, 0, 0]);
                } else {
                    pixels.extend_from_slice(&colors[(x / 9 + (y / 5) * 3 + x * y / 97) % 4]);
                }
            }
        }
        pixels
    }

    #[test]
    fn full_color_keeps_the_filtered_rows_when_they_are_smaller() {
        // A smooth change of color, which the filters turn into small numbers.
        let (width, height) = (100, 40);
        let pixels: Vec<u8> = (0..width * height)
            .flat_map(|i| {
                let (x, y) = (i % width, i / width);
                [(x * 2 + y) as u8, (x + y * 3) as u8, (x * y / 7) as u8, 255]
            })
            .collect();
        let file = encode_rgba8(width as u32, height as u32, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 2));
        let stride = width * 3 + 1;
        assert!(rows(&file).chunks_exact(stride).any(|row| row[0] != 0));
        // And it is the shorter of the two ways.
        let rgb: Vec<u8> = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|&[red, green, blue, _]| [red, green, blue])
            .collect();
        let filtered = compress(&filter_rows(width * 3, 3, &rgb));
        let plain = compress(&unfiltered_rows(width * 3, &rgb));
        assert!(filtered.len() < plain.len());
        assert_eq!(chunk_data(&file, b"IDAT"), filtered);
    }

    #[test]
    fn full_color_keeps_the_plain_rows_when_they_are_smaller() {
        let (width, height) = (256, 256);
        let pixels = flat_areas(width, height);
        let file = encode_rgba8(width as u32, height as u32, &pixels).unwrap();
        assert_eq!(depth_and_color_type(&file), (8, 6));
        let stride = width * 4 + 1;
        assert!(rows(&file).chunks_exact(stride).all(|row| row[0] == 0));
        let filtered = compress(&filter_rows(width * 4, 4, &pixels));
        let plain = compress(&unfiltered_rows(width * 4, &pixels));
        assert!(plain.len() < filtered.len());
        assert_eq!(chunk_data(&file, b"IDAT"), plain);
    }

    #[test]
    fn full_color_keeps_the_plain_rows_on_a_tie() {
        // Found by trying: the two ways differ, and compress to the same
        // length.
        let pixels = [
            195, 76, 150, 99, 221, 216, 91, 203, 152, 113, 157, 66, 58, 132, 45, 11,
        ];
        let filtered = compress(&filter_rows(8, 4, &pixels));
        let plain = compress(&unfiltered_rows(8, &pixels));
        assert_ne!(filtered, plain);
        assert_eq!(filtered.len(), plain.len());
        assert_eq!(smaller_of_filtered_and_plain(8, 4, &pixels), plain);
    }
}
