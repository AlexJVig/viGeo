//! The floating-point predictor, TIFF's predictor 3, undone.
//!
//! Written from Adobe Photoshop TIFF Technical Note 3, "Floating Point
//! Predictor". The predictor works on one row of a tile at a time, over the
//! tile's whole width. A writer takes each 32-bit float of the row apart into
//! its four bytes and puts them in four runs: every sample's most significant
//! byte first, and every sample's least significant byte last, whatever the
//! file's byte order is. Then it replaces each byte but the first by its
//! difference from the byte before it. The note also covers several samples a
//! pixel and samples of 16 and 24 bits, which are not read.

/// Decodes one row of a tile. `row` is the row as it was decompressed, four
/// bytes a sample, and is used up. `out` receives the samples from column
/// `first` on, four bytes each, in the machine's byte order.
pub(crate) fn decode_row(row: &mut [u8], first: usize, out: &mut [u8]) {
    // The differences are added up again, byte by byte.
    let mut sum = 0u8;
    for byte in row.iter_mut() {
        sum = sum.wrapping_add(*byte);
        *byte = sum;
    }
    // Each sample's four bytes are put together again. The sample is never
    // made into a float on the way, so every bit of it is kept.
    let width = row.len() / 4;
    for (x, sample) in (first..).zip(out.as_chunks_mut::<4>().0) {
        let bytes = [
            row[x],
            row[width + x],
            row[2 * width + x],
            row[3 * width + x],
        ];
        *sample = u32::from_be_bytes(bytes).to_ne_bytes();
    }
}

#[cfg(test)]
mod tests {
    use super::decode_row;

    #[test]
    fn a_row_worked_out_by_hand() {
        // 1.0 is 3F 80 00 00 and -2.5 is C0 20 00 00. In four runs that is
        // 3F C0, 80 20, 00 00, 00 00, and each byte but the first is then
        // the difference from the one before it.
        let mut row = [0x3F, 0x81, 0xC0, 0xA0, 0xE0, 0x00, 0x00, 0x00];
        let mut out = [0u8; 8];
        decode_row(&mut row, 0, &mut out);
        let both = [1.0f32.to_ne_bytes(), (-2.5f32).to_ne_bytes()];
        assert_eq!(out, both.as_flattened());

        // The second sample alone.
        let mut row = [0x3F, 0x81, 0xC0, 0xA0, 0xE0, 0x00, 0x00, 0x00];
        let mut out = [0u8; 4];
        decode_row(&mut row, 1, &mut out);
        assert_eq!(out, (-2.5f32).to_ne_bytes());
    }
}
