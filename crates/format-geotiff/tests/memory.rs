//! Reading a window must use memory in proportion to the window.
//!
//! The caller owns the window's buffer. So the check is that the reader
//! itself allocates only a small, fixed amount, whatever the window's size
//! and however large the image is. A counting allocator measures it.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::File;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use common::{TestTiff, give_count, set_long, set_values};
use vigeo_core::{RasterSource, Window};
use vigeo_format_geotiff::GeoTiffReader;

struct Counting;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed straight to the system allocator. The
// counters only observe the sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            let now = CURRENT.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(now, Relaxed);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
        CURRENT.fetch_sub(layout.size(), Relaxed);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The tests in this file share the counters, so they run one at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Runs `work` and returns the most memory that was allocated on top of what
/// was already in use when it started.
fn peak_during<T>(work: impl FnOnce() -> T) -> (T, usize) {
    let before = CURRENT.load(Relaxed);
    PEAK.store(before, Relaxed);
    let result = work();
    (result, PEAK.load(Relaxed).saturating_sub(before))
}

/// Opens the file, reads square windows of growing size, and returns what
/// opening allocated and what each read allocated.
fn measure(path: &PathBuf, sizes: &[u32]) -> (usize, Vec<usize>) {
    let (mut reader, open_peak) =
        peak_during(|| GeoTiffReader::new(File::open(path).unwrap()).unwrap());
    let pixel = reader.band_count() as usize * reader.data_type().size_bytes();
    let mut read_peaks = Vec::new();
    for &size in sizes {
        // The window's buffer is the caller's, and is made before measuring.
        let mut buf = vec![0u8; (size * size) as usize * pixel];
        let ((), peak) = peak_during(|| {
            reader
                .read_window(Window::new(100, 100, size, size), &mut buf)
                .unwrap()
        });
        read_peaks.push(peak);
    }
    (open_peak, read_peaks)
}

#[test]
fn opening_takes_memory_for_the_values_that_are_used_only() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    // A tag's entry says how many values the tag has, and a damaged one can
    // name millions. Each case here gives one tag three million values that
    // lie inside the file.
    const LARGE: u32 = 3_000_000;
    let mut strips = TestTiff::new(8, 8);
    strips.rows_per_strip = 2;
    let tiles = TestTiff::tiled_color(8, 8, (4, 4));
    let mut keys = TestTiff::new(8, 8);
    keys.georeferenced = true;
    let mut floats = TestTiff::float(8, 8, (16, 16));
    floats.geographic = true;
    floats.no_data = Some(b"-999999\0".to_vec());
    let mut matrix = TestTiff::new(8, 8);
    matrix.georeferenced = true;
    matrix.matrix = Some([1.0; 16]);

    // What was measured: the case, whether the file opened, and the peak.
    let mut peaks = Vec::new();
    let mut measure_open = |what: &'static str, file: Vec<u8>| {
        let (opened, peak) = peak_during(|| GeoTiffReader::new(Cursor::new(&file[..])).is_ok());
        peaks.push((what, opened, peak));
    };

    // A "no data" text, with other bytes behind its number and with zeros.
    let mut file = floats.build();
    let mut text = b"-999999".to_vec();
    text.resize(LARGE as usize, 0x8A);
    set_values(&mut file, 42113, LARGE, &text);
    measure_open("no data, junk", file);

    for (what, tiff, tag) in [
        ("no data, zeros", &floats, 42113),
        // Tags of one value.
        ("rows per strip", &strips, 278),
        ("compression", &tiles, 259),
        ("image width", &floats, 256),
        // Bits per sample, of which three are read at most.
        ("bits per sample", &tiles, 258),
        // The tables of the strips and tiles, and the color map.
        ("tile offsets", &tiles, 324),
        ("tile byte counts", &tiles, 325),
        ("strip offsets", &strips, 273),
        ("strip byte counts", &strips, 279),
        ("color map", &strips, 320),
        // The georeferencing.
        ("key directory", &keys, 34735),
        ("key doubles", &keys, 34736),
        ("key text", &keys, 34737),
        ("elevation key directory", &floats, 34735),
        ("elevation key doubles", &floats, 34736),
        ("elevation key text", &floats, 34737),
        ("pixel scale", &keys, 33550),
        ("tiepoint", &keys, 33922),
        ("matrix", &matrix, 34264),
    ] {
        let mut file = tiff.build();
        give_count(&mut file, tag, LARGE);
        measure_open(what, file);
    }

    // Two damaged fields at once: an image that needs four million strips,
    // and a table that names three million. A table of another length than
    // the image needs is refused, and none of it is read.
    let mut file = strips.build();
    set_long(&mut file, 257, 8_000_000);
    give_count(&mut file, 273, LARGE);
    measure_open("strip offsets of a longer image", file);

    println!("(case, opened, peak): {peaks:#?}");
    for &(what, _, peak) in &peaks {
        assert!(peak < 200_000, "opening allocated {peak} bytes: {what}");
    }
    // A table of another length is refused, and a "no data" text of this
    // length. The other files open.
    let refused: Vec<&str> = peaks
        .iter()
        .filter(|(_, opened, _)| !opened)
        .map(|(what, _, _)| *what)
        .collect();
    assert_eq!(
        refused,
        [
            "no data, junk",
            "no data, zeros",
            "tile offsets",
            "tile byte counts",
            "strip offsets",
            "strip byte counts",
            "color map",
            "strip offsets of a longer image",
        ]
    );
}

#[test]
fn reading_a_window_allocates_a_small_fixed_amount() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    // A 2200 x 2200 image, 4.8 MB of pixels, LZW, one row per strip like an
    // FAA chart.
    let tiff = TestTiff::new(2200, 2200);
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("memory-test.tif");
    std::fs::write(&path, tiff.build()).unwrap();
    let image_bytes = 2200 * 2200;
    drop(tiff);

    let (open_peak, read_peaks) = measure(&path, &[16, 128, 512, 2048]);
    std::fs::remove_file(&path).unwrap();

    // Opening reads the tags and the strip tables, nothing per pixel.
    assert!(
        open_peak < 200_000,
        "opening allocated {open_peak} bytes for a {image_bytes}-byte image"
    );
    // A read needs one row, one compressed strip and nothing else, so a
    // window 16000 times larger costs the reader no more.
    for peak in &read_peaks {
        assert!(*peak < 32_000, "the reads allocated {read_peaks:?} bytes");
    }
}

#[test]
fn reading_a_window_of_floats_allocates_a_small_fixed_amount() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    // A 1200 x 1200 band of floats, 5.8 MB of samples, in tiles of 64 pixels
    // like an elevation file but smaller.
    let tiff = TestTiff::float(1200, 1200, (64, 64));
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("memory-test-float.tif");
    std::fs::write(&path, tiff.build()).unwrap();
    let image_bytes = 1200 * 1200 * 4;
    drop(tiff);

    let (open_peak, read_peaks) = measure(&path, &[16, 128, 512, 1024]);
    std::fs::remove_file(&path).unwrap();

    // Opening reads the tags and the tile tables, nothing per pixel.
    assert!(
        open_peak < 200_000,
        "opening allocated {open_peak} bytes for a {image_bytes}-byte image"
    );
    // A read needs one compressed tile and one decoded tile of 16 KB, and
    // nothing else, so a window 4000 times larger costs the reader no more.
    for peak in &read_peaks {
        assert!(*peak < 32_000, "the reads allocated {read_peaks:?} bytes");
    }
}

#[test]
fn a_size_that_the_data_cannot_fill_takes_no_memory() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    // One tile of floats, 16 by 16, whose header then claims 4,096 by 4,096:
    // 64 MB. And one strip of 8 rows, whose header then claims rows of 64 MB.
    // The reader has only the file's word for either size. It must see that
    // the data cannot fill it before it takes memory for it.
    let mut tile = TestTiff::float(8, 8, (16, 16)).build();
    set_long(&mut tile, 322, 4096);
    set_long(&mut tile, 323, 4096);
    let mut strip = TestTiff::new(8, 8);
    strip.rows_per_strip = 8;
    let mut strip = strip.build();
    set_long(&mut strip, 256, 1 << 26);

    for (file, pixel) in [(tile, 4), (strip, 1)] {
        let mut reader = GeoTiffReader::new(Cursor::new(file)).unwrap();
        let mut buf = vec![0u8; 8 * pixel];
        let (result, peak) = peak_during(|| reader.read_window(Window::new(0, 0, 8, 1), &mut buf));
        assert!(result.is_err());
        assert!(peak < 32_000, "the read allocated {peak} bytes");
    }
}

/// The value of a tag of one LONG value, in a little-endian file as
/// `TestTiff` builds it.
fn long_of(file: &[u8], tag: u16) -> u32 {
    let short = |at: usize| u16::from_le_bytes(file[at..at + 2].try_into().unwrap());
    let long = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    let directory = long(4) as usize;
    let entry = (0..usize::from(short(directory)))
        .map(|entry| directory + 2 + entry * 12)
        .find(|at| short(*at) == tag)
        .unwrap();
    long(entry + 8)
}

/// One tile of floats whose header then claims 4,096 by 4,096, and one strip
/// whose header then claims rows of 64 MB. Both have so much stored data that
/// it could decode to that size, but it decodes to far less. With each come
/// the bytes of one of its pixels and the error that a read of it gives.
fn files_whose_data_falls_short() -> [(Vec<u8>, usize, &'static str); 2] {
    // Data of 19,667 bytes or more could decode to 64 MB.
    let mut tile = TestTiff::float(160, 160, (160, 160)).build();
    assert!(long_of(&tile, 325) >= 19_700);
    set_long(&mut tile, 322, 4096);
    set_long(&mut tile, 323, 4096);
    let mut strip = TestTiff::new(256, 256);
    strip.rows_per_strip = 256;
    let mut strip = strip.build();
    assert!(long_of(&strip, 279) >= 19_700);
    set_long(&mut strip, 256, 1 << 26);
    [
        (tile, 4, "malformed TIFF: tile 0 ends before it is complete"),
        (
            strip,
            1,
            "malformed TIFF: strip 0 ends before row 0 is complete",
        ),
    ]
}

/// Reads one row of 8 pixels from a file whose data falls short of the size in
/// its header, and holds the error and what the read allocated.
fn read_takes_memory_for_what_the_data_gives((file, pixel, ends): (Vec<u8>, usize, &str)) {
    let mut reader = GeoTiffReader::new(Cursor::new(file)).unwrap();
    let mut buf = vec![0u8; 8 * pixel];
    let (result, peak) = peak_during(|| reader.read_window(Window::new(0, 0, 8, 1), &mut buf));
    assert_eq!(result.unwrap_err().to_string(), ends);
    // The work buffer's first megabyte, and the stored data.
    assert!(peak < 1_248_576, "{ends}: the read allocated {peak} bytes");
}

#[test]
fn a_tile_whose_data_falls_short_takes_memory_for_what_it_gives() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    let [tile, _] = files_whose_data_falls_short();
    read_takes_memory_for_what_the_data_gives(tile);
}

#[test]
fn a_row_whose_data_falls_short_takes_memory_for_what_it_gives() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    let [_, strip] = files_whose_data_falls_short();
    read_takes_memory_for_what_the_data_gives(strip);
}

#[test]
fn reading_data_that_falls_short_again_takes_almost_nothing() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    for (file, pixel, ends) in files_whose_data_falls_short() {
        let mut reader = GeoTiffReader::new(Cursor::new(file)).unwrap();
        let mut buf = vec![0u8; 8 * pixel];
        let window = Window::new(0, 0, 8, 1);
        let first = reader.read_window(window, &mut buf).unwrap_err();
        let (second, peak) = peak_during(|| reader.read_window(window, &mut buf));
        assert_eq!(first.to_string(), ends);
        assert_eq!(second.unwrap_err().to_string(), ends);
        assert!(peak < 32_000, "{ends}: the read allocated {peak} bytes");
    }
}

#[test]
fn a_tile_of_four_megabytes_takes_the_memory_that_its_buffer_grows_through() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();

    let tiff = TestTiff::float(1024, 1024, (1024, 1024));
    let file = tiff.build();
    let stored = long_of(&file, 325) as usize;
    let mut reader = GeoTiffReader::new(Cursor::new(file)).unwrap();
    let window = Window::new(0, 0, 1024, 1024);
    let mut buf = vec![0u8; 1024 * 1024 * 4];
    let (result, peak) = peak_during(|| reader.read_window(window, &mut buf));
    result.unwrap();
    assert!(buf == tiff.pixels);

    // The stored data, and the buffer of 4 MB. While it grows for the last
    // time, the 2 MB that it grows from are there too.
    let bound = stored + 6 * (1 << 20) + 200_000;
    assert!(peak < bound, "the read allocated {peak} bytes");

    // The buffer is kept for the next tile.
    buf.fill(0);
    let (result, peak) = peak_during(|| reader.read_window(window, &mut buf));
    result.unwrap();
    assert!(buf == tiff.pixels);
    assert!(peak < 32_000, "the second read allocated {peak} bytes");
}

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn reading_the_washington_chart_allocates_a_small_fixed_amount() {
    let _guard = ONE_AT_A_TIME.lock().unwrap();
    let path = common::washington_chart();

    let (open_peak, read_peaks) = measure(&path, &[256, 2048, 8192]);
    println!(
        "open: {open_peak} bytes; reads of 256, 2048 and 8192 pixels square: {read_peaks:?} bytes"
    );

    // 206 million pixels. The strip tables are 12341 offsets and counts.
    assert!(open_peak < 600_000, "opening allocated {open_peak} bytes");
    for peak in &read_peaks {
        assert!(*peak < 64_000, "the reads allocated {read_peaks:?} bytes");
    }
}
