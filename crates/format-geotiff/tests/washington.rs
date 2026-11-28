//! The reader against the real Washington sectional.
//!
//! The expected hashes come from libtiff: `tiffcp -c none` decoded edition 99
//! of the chart, and the hashes below are FNV-1a over libtiff's pixels. The
//! chart is not in the repo, so these tests only run on request:
//!
//!     scripts/fetch-sample.sh
//!     cargo test --release -- --include-ignored

mod common;

use common::{FNV_START, fnv1a};
use vigeo_core::{RasterSource, Window};
use vigeo_format_geotiff::GeoTiffReader;

/// Rows 6000 to 6255, columns 8000 to 8255.
const LIBTIFF_WINDOW_HASH: u64 = 0x0167_cf56_253e_c74c;
/// All 16708 x 12341 pixels, row by row.
const LIBTIFF_WHOLE_HASH: u64 = 0x3091_7b0c_3f58_9294;

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn a_window_matches_libtiff() {
    let mut reader = GeoTiffReader::open(common::washington_chart()).unwrap();
    assert_eq!(reader.size(), (16708, 12341));
    assert_eq!(reader.block_size(), (16708, 1));
    let mut buf = vec![0u8; 256 * 256];
    reader
        .read_window(Window::new(8000, 6000, 256, 256), &mut buf)
        .unwrap();
    let mut hash = FNV_START;
    fnv1a(&mut hash, &buf);
    assert_eq!(hash, LIBTIFF_WINDOW_HASH);
}

/// This reads every strip, including the ten that carry stray data after
/// their row.
#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn the_whole_chart_matches_libtiff() {
    let mut reader = GeoTiffReader::open(common::washington_chart()).unwrap();
    let (width, height) = reader.size();
    let mut buf = vec![0u8; width as usize * 256];
    let mut hash = FNV_START;
    let mut row = 0;
    while row < height {
        let rows = 256.min(height - row);
        let part = &mut buf[..width as usize * rows as usize];
        reader
            .read_window(Window::new(0, row, width, rows), part)
            .unwrap();
        fnv1a(&mut hash, part);
        row += rows;
    }
    assert_eq!(hash, LIBTIFF_WHOLE_HASH);
}
