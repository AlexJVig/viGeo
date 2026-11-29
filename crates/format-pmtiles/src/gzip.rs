//! A gzip stream, as PMTiles wants its directories and metadata.
//!
//! The framing is written from RFC 1952: a ten-byte header, the data as a
//! deflate stream, then a CRC-32 and the length of the data. Only the
//! deflate compression comes from outside, from the `miniz_oxide` crate.

/// How hard deflate works. Zero stores and ten tries hardest. Six is the
/// usual balance of size against time.
const COMPRESSION_LEVEL: u8 = 6;

/// The header: the two magic bytes, deflate, no flags, no modification
/// time, no extra flags, and "unknown" for the system the stream was made
/// on. Nothing in it changes from run to run or from machine to machine.
const HEADER: [u8; 10] = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];

/// Compresses `data` into one gzip stream.
pub(crate) fn gzip(data: &[u8]) -> Vec<u8> {
    let deflated = miniz_oxide::deflate::compress_to_vec(data, COMPRESSION_LEVEL);
    let mut stream = Vec::with_capacity(HEADER.len() + deflated.len() + 8);
    stream.extend_from_slice(&HEADER);
    stream.extend_from_slice(&deflated);
    stream.extend_from_slice(&crc32(data).to_le_bytes());
    // The length is recorded modulo 2^32, as the format says.
    stream.extend_from_slice(&(data.len() as u32).to_le_bytes());
    stream
}

/// The CRC-32 that gzip uses, as RFC 1952 describes it.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crc_matches_the_known_check_value() {
        // The check value every description of this CRC-32 gives.
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn a_stream_has_the_header_the_data_and_the_two_checks() {
        let data: Vec<u8> = (0..5000u32).map(|n| (n % 7) as u8).collect();
        let stream = gzip(&data);
        assert_eq!(&stream[..10], &HEADER);
        let end = stream.len() - 8;
        let inflated = miniz_oxide::inflate::decompress_to_vec(&stream[10..end]).unwrap();
        assert_eq!(inflated, data);
        assert_eq!(stream[end..end + 4], crc32(&data).to_le_bytes());
        assert_eq!(stream[end + 4..], 5000u32.to_le_bytes());
        assert!(stream.len() < data.len());
    }

    #[test]
    fn empty_data_still_makes_a_stream() {
        let stream = gzip(&[]);
        let end = stream.len() - 8;
        assert!(
            miniz_oxide::inflate::decompress_to_vec(&stream[10..end])
                .unwrap()
                .is_empty()
        );
        assert_eq!(stream[end..], [0u8; 8]);
    }
}
