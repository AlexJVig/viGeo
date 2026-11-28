//! A small PNG writer.
//!
//! It writes one kind of PNG: 8 bits per channel, red, green, blue and
//! alpha. That is what a map tile with transparency needs. There is no
//! reader here.
//!
//! The file layout is written from the PNG specification: a signature, a
//! header chunk, the pixel data as one zlib stream, and an end chunk, each
//! chunk with a CRC-32 check. Only the zlib compression comes from outside,
//! from the `miniz_oxide` crate.
//!
//! The same pixels always give the same bytes.

use std::fmt;

/// How hard zlib works. Zero stores and ten tries hardest. Six is the usual
/// balance of size against time.
const COMPRESSION_LEVEL: u8 = 6;

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Bytes per pixel: red, green, blue, alpha.
const BPP: usize = 4;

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
/// red, green, blue, alpha. Alpha is not premultiplied.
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

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    // Bit depth 8, color type 6 (RGB with alpha), then the only compression
    // method, the only filter method, and no interlacing.
    header.extend_from_slice(&[8, 6, 0, 0, 0]);

    let data = miniz_oxide::deflate::compress_to_vec_zlib(
        &filter_rows(width as usize * BPP, pixels),
        COMPRESSION_LEVEL,
    );

    let mut file = Vec::with_capacity(SIGNATURE.len() + header.len() + data.len() + 3 * 12);
    file.extend_from_slice(&SIGNATURE);
    write_chunk(&mut file, b"IHDR", &header);
    write_chunk(&mut file, b"IDAT", &data);
    write_chunk(&mut file, b"IEND", &[]);
    Ok(file)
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

/// Prepares the rows for compression.
///
/// PNG lets each row be stored as differences from its neighbors, in one of
/// five ways, so that the compressor sees long runs of small numbers. Each
/// row here gets the way that leaves the smallest sum of absolute values,
/// the rule the PNG specification suggests. A tie goes to the earlier way.
fn filter_rows(stride: usize, pixels: &[u8]) -> Vec<u8> {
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
                let left = if i >= BPP { row[i - BPP] } else { 0 };
                let up = above[i];
                let up_left = if i >= BPP { above[i - BPP] } else { 0 };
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

    #[test]
    fn the_file_has_the_png_layout() {
        let file = encode_rgba8(3, 2, &[7; 24]).unwrap();
        assert_eq!(&file[..8], &SIGNATURE);
        // The header chunk: 13 bytes of data.
        assert_eq!(&file[8..16], &[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        assert_eq!(&file[16..24], &[0, 0, 0, 3, 0, 0, 0, 2]);
        assert_eq!(&file[24..29], &[8, 6, 0, 0, 0]);
        // The end chunk: no data, and its fixed CRC.
        assert_eq!(
            &file[file.len() - 12..],
            &[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82]
        );
    }
}
