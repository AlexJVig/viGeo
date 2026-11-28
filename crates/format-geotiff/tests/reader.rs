//! The reader against small TIFF files built in memory.

mod common;

use std::io::Cursor;

use common::{Stray, TestTiff};
use vigeo_core::{ColorInterp, DataType, ProjectionParameters, RasterSource, Window};
use vigeo_format_geotiff::{Error, GeoTiffReader};

fn open(tiff: &TestTiff) -> GeoTiffReader<Cursor<Vec<u8>>> {
    GeoTiffReader::new(Cursor::new(tiff.build())).unwrap()
}

fn open_error(tiff: &TestTiff) -> Error {
    match GeoTiffReader::new(Cursor::new(tiff.build())) {
        Ok(_) => panic!("the file opened, but an error was expected"),
        Err(e) => e,
    }
}

fn read<R: RasterSource>(source: &mut R, window: Window) -> Result<Vec<u8>, R::Error> {
    let mut buf = vec![0xee; window.pixel_count() as usize];
    source.read_window(window, &mut buf)?;
    Ok(buf)
}

/// The window cut out of a full image by plain indexing.
fn cut(tiff: &TestTiff, w: Window) -> Vec<u8> {
    let mut out = Vec::new();
    for y in w.y_off..w.y_off + w.y_size {
        let start = (y * tiff.width + w.x_off) as usize;
        out.extend_from_slice(&tiff.pixels[start..start + w.x_size as usize]);
    }
    out
}

#[test]
fn reads_the_whole_image_in_every_layout() {
    for lzw in [false, true] {
        for big_endian in [false, true] {
            for rows_per_strip in [1, 3, 7, 40, 1000] {
                let mut tiff = TestTiff::new(53, 40);
                tiff.lzw = lzw;
                tiff.big_endian = big_endian;
                tiff.rows_per_strip = rows_per_strip;
                let mut reader = open(&tiff);
                assert_eq!(reader.size(), (53, 40));
                assert_eq!(reader.band_count(), 1);
                assert_eq!(reader.data_type(), DataType::Byte);
                assert_eq!(reader.color_interp(), ColorInterp::PaletteIndex);
                assert_eq!(reader.block_size(), (53, rows_per_strip.min(40)));
                let all = read(&mut reader, Window::new(0, 0, 53, 40)).unwrap();
                assert!(
                    all == tiff.pixels,
                    "lzw {lzw}, big endian {big_endian}, {rows_per_strip} rows per strip"
                );
            }
        }
    }
}

#[test]
fn windows_match_the_image() {
    let windows = [
        Window::new(0, 0, 1, 1),
        Window::new(52, 39, 1, 1),
        Window::new(10, 5, 20, 9),
        Window::new(0, 6, 53, 1),
        Window::new(7, 0, 3, 40),
        Window::new(20, 13, 33, 27),
        Window::new(0, 20, 53, 20),
    ];
    for lzw in [false, true] {
        for rows_per_strip in [1, 3, 7, 40] {
            let mut tiff = TestTiff::new(53, 40);
            tiff.lzw = lzw;
            tiff.rows_per_strip = rows_per_strip;
            let mut reader = open(&tiff);
            for window in windows {
                let got = read(&mut reader, window).unwrap();
                assert!(
                    got == cut(&tiff, window),
                    "lzw {lzw}, {rows_per_strip} rows per strip, {window:?}"
                );
            }
        }
    }
}

#[test]
fn stray_data_after_the_rows_is_ignored() {
    for stray in [Stray::ExtraBytes, Stray::Garbage] {
        for rows_per_strip in [1, 4] {
            let mut tiff = TestTiff::new(200, 12);
            tiff.rows_per_strip = rows_per_strip;
            tiff.stray = stray;
            let mut reader = open(&tiff);
            let all = read(&mut reader, Window::new(0, 0, 200, 12)).unwrap();
            assert!(all == tiff.pixels, "{rows_per_strip} rows per strip");
        }
    }
}

#[test]
fn a_strip_that_ends_early_is_an_error() {
    let mut tiff = TestTiff::new(200, 12);
    tiff.stray = Stray::Truncated;
    let mut reader = open(&tiff);
    let error = read(&mut reader, Window::new(0, 0, 200, 12)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");

    // The same for a file without compression.
    let mut plain = TestTiff::new(200, 12);
    plain.lzw = false;
    plain.rows_per_strip = 4;
    plain.stray = Stray::Truncated;
    let mut reader = open(&plain);
    let error = read(&mut reader, Window::new(0, 0, 200, 12)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
}

#[test]
fn files_outside_the_supported_set_are_refused() {
    let unsupported = |tiff: &TestTiff, word: &str| {
        let error = open_error(tiff);
        assert!(matches!(error, Error::Unsupported(_)), "{error}");
        assert!(error.to_string().contains(word), "{error}");
    };

    let mut jpeg = TestTiff::new(8, 8);
    jpeg.short_tags.push((259, 7));
    unsupported(&jpeg, "compression 7");

    let mut rgb = TestTiff::new(8, 8);
    rgb.short_tags.push((262, 2));
    unsupported(&rgb, "photometric interpretation 2");

    let mut sixteen = TestTiff::new(8, 8);
    sixteen.short_tags.push((258, 16));
    unsupported(&sixteen, "16 bits per sample");

    let mut tiled = TestTiff::new(8, 8);
    tiled.short_tags.push((322, 256));
    unsupported(&tiled, "tiled");

    let mut predictor = TestTiff::new(8, 8);
    predictor.short_tags.push((317, 2));
    unsupported(&predictor, "predictor 2");

    // BigTIFF: the header's magic number is 43.
    let mut bytes = TestTiff::new(8, 8).build();
    bytes[2] = 43;
    let error = GeoTiffReader::new(Cursor::new(bytes)).err().unwrap();
    assert!(matches!(error, Error::Unsupported(_)), "{error}");

    let error = GeoTiffReader::new(Cursor::new(b"not a tiff at all".to_vec()))
        .err()
        .unwrap();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
}

#[test]
fn bad_requests_are_refused() {
    let tiff = TestTiff::new(53, 40);
    let mut reader = open(&tiff);
    for window in [
        Window::new(50, 0, 4, 1),
        Window::new(0, 39, 1, 2),
        Window::new(u32::MAX, 0, 2, 1),
    ] {
        let error = read(&mut reader, window).unwrap_err();
        assert!(matches!(error, Error::InvalidRequest(_)), "{error}");
    }
    let mut too_small = [0u8; 5];
    let error = reader
        .read_window(Window::new(0, 0, 3, 2), &mut too_small)
        .unwrap_err();
    assert!(matches!(error, Error::InvalidRequest(_)), "{error}");
    // An empty window is fine and touches nothing.
    reader
        .read_window(Window::new(5, 5, 0, 0), &mut [])
        .unwrap();
}

#[test]
fn the_color_table_is_scaled_as_gdal_does() {
    let reader = open(&TestTiff::new(8, 8));
    let table = reader.color_table().unwrap();
    assert_eq!(table.entries.len(), 256);
    assert_eq!(table.entries[0], [0, 255, 0, 255]);
    assert_eq!(table.entries[200], [200, 55, 100, 255]);
    assert_eq!(table.entries[255], [255, 0, 127, 255]);
}

#[test]
fn a_file_without_geo_tags_has_no_georeferencing() {
    let reader = open(&TestTiff::new(8, 8));
    assert!(reader.geo_transform().is_none());
    assert!(reader.crs().is_none());
}

#[test]
fn the_washington_tags_give_the_washington_georeferencing() {
    let mut tiff = TestTiff::new(8, 8);
    tiff.georeferenced = true;
    let reader = open(&tiff);

    let gt = reader.geo_transform().unwrap();
    assert_eq!(gt.xorig, -379219.09883205785);
    assert_eq!(gt.xscale, 42.33192632402879);
    assert_eq!(gt.xrot, 0.0);
    assert_eq!(gt.yorig, 234667.26204626347);
    assert_eq!(gt.yrot, 0.0);
    assert_eq!(gt.yscale, -42.3307733461536);

    let crs = reader.crs().unwrap();
    assert_eq!(crs.name.as_deref(), Some("Lambert Conformal Conic"));
    assert_eq!(crs.geographic.name.as_deref(), Some("NAD83"));
    assert_eq!(crs.geographic.epsg, Some(4269));
    assert_eq!(crs.geographic.ellipsoid.semi_major, 6378137.0);
    // The key says 298.2572221010002. GDAL computes the value back from the
    // axes and reports 298.257222101004, to 15 digits.
    assert_eq!(
        format!("{:.12}", crs.geographic.ellipsoid.inv_flattening),
        "298.257222101004"
    );
    assert_eq!(
        crs.projection,
        ProjectionParameters::LambertConformalConic2SP {
            standard_parallel_1: 38.66666666666666,
            standard_parallel_2: 33.33333333333334,
            latitude_of_origin: 38.16666666666666,
            central_meridian: -75.5,
            false_easting: 0.0,
            false_northing: 0.0,
        }
    );
}

#[test]
fn pixel_is_point_moves_the_origin_half_a_pixel() {
    let mut tiff = TestTiff::new(8, 8);
    tiff.georeferenced = true;
    tiff.geo_key_overrides.push((1025, 2));
    let gt = open(&tiff).geo_transform().unwrap();
    assert_eq!(gt.xorig, -379219.09883205785 - 42.33192632402879 / 2.0);
    assert_eq!(gt.yorig, 234667.26204626347 + 42.3307733461536 / 2.0);
}

#[test]
fn a_lambert_file_without_both_parallels_is_refused() {
    // 3078 and 3079 are the two standard parallels.
    for missing in [3078, 3079] {
        let mut tiff = TestTiff::new(8, 8);
        tiff.georeferenced = true;
        tiff.geo_keys_removed.push(missing);
        let error = open_error(&tiff);
        assert!(matches!(error, Error::Malformed(_)), "{error}");
        assert!(error.to_string().contains("does not give both"), "{error}");
    }
    // Leaving out a key that has a harmless default changes nothing: the
    // false easting, 3086 in this file, counts as zero.
    let mut tiff = TestTiff::new(8, 8);
    tiff.georeferenced = true;
    tiff.geo_keys_removed.push(3086);
    assert!(open(&tiff).crs().is_some());
}

#[test]
fn georeferencing_outside_the_supported_set_is_refused() {
    // (key, value, a word the message must contain)
    let cases = [
        (1024, 2, "projected"),
        (3072, 26918, "26918"),
        (3075, 1, "Lambert"),
        (3076, 9002, "metres"),
        (2054, 9101, "degrees"),
    ];
    for (key, value, word) in cases {
        let mut tiff = TestTiff::new(8, 8);
        tiff.georeferenced = true;
        tiff.geo_key_overrides.push((key, value));
        let error = open_error(&tiff);
        assert!(matches!(error, Error::Unsupported(_)), "{error}");
        assert!(error.to_string().contains(word), "{error}");
    }
}
