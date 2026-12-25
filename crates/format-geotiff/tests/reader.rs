//! The reader against small TIFF files built in memory.

mod common;

use std::io::Cursor;

use common::{Stray, TestTiff, set_last_long, set_long};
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

    // Red, green and blue in planes of their own, or with a fourth sample.
    let mut planes = TestTiff::tiled_color(8, 8, (4, 4));
    planes.short_tags.push((284, 2));
    unsupported(&planes, "planar configuration 2");

    let mut extra = TestTiff::tiled_color(8, 8, (4, 4));
    extra.short_tags.push((338, 1));
    unsupported(&extra, "extra samples");

    // Sixteen bits for each of three samples.
    let mut deep = TestTiff::tiled_color(8, 8, (4, 4));
    deep.short_tags.push((258, 16));
    unsupported(&deep, "16 bits per sample");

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
        Some(ProjectionParameters::LambertConformalConic2SP {
            standard_parallel_1: 38.66666666666666,
            standard_parallel_2: 33.33333333333334,
            latitude_of_origin: 38.16666666666666,
            central_meridian: -75.5,
            false_easting: 0.0,
            false_northing: 0.0,
        })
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

/// The window cut out of a full image of several samples a pixel.
fn cut_samples(tiff: &TestTiff, w: Window) -> Vec<u8> {
    let samples = tiff.samples as usize;
    let mut out = Vec::new();
    for y in w.y_off..w.y_off + w.y_size {
        let start = (y * tiff.width + w.x_off) as usize * samples;
        out.extend_from_slice(&tiff.pixels[start..start + w.x_size as usize * samples]);
    }
    out
}

/// Reads a window of an image with any number of samples a pixel.
fn read_samples(reader: &mut GeoTiffReader<Cursor<Vec<u8>>>, w: Window) -> Result<Vec<u8>, Error> {
    let mut buf = vec![0xAB; w.pixel_count() as usize * reader.band_count() as usize];
    reader.read_window(w, &mut buf)?;
    Ok(buf)
}

#[test]
fn reads_a_full_color_image_in_tiles() {
    // Tiles that divide the image, tiles that do not, one tile that is
    // larger than the image, and tiles of a single pixel's width.
    for lzw in [false, true] {
        for big_endian in [false, true] {
            for tile in [(16, 8), (7, 5), (64, 64), (1, 40), (53, 1)] {
                let mut tiff = TestTiff::tiled_color(53, 40, tile);
                tiff.lzw = lzw;
                tiff.big_endian = big_endian;
                let mut reader = open(&tiff);
                let what = format!("lzw {lzw}, big endian {big_endian}, tiles of {tile:?}");
                assert_eq!(reader.size(), (53, 40), "{what}");
                assert_eq!(reader.band_count(), 3, "{what}");
                assert_eq!(reader.color_interp(), ColorInterp::Red, "{what}");
                assert!(reader.color_table().is_none(), "{what}");
                assert_eq!(reader.block_size(), tile, "{what}");
                let all = read_samples(&mut reader, Window::new(0, 0, 53, 40)).unwrap();
                assert!(all == tiff.pixels, "{what}");
                // Windows inside one tile, across tiles, and at the edges.
                for w in [
                    Window::new(0, 0, 1, 1),
                    Window::new(52, 39, 1, 1),
                    Window::new(5, 3, 20, 11),
                    Window::new(15, 7, 2, 2),
                    Window::new(0, 20, 53, 1),
                    Window::new(30, 0, 1, 40),
                    Window::new(48, 35, 5, 5),
                ] {
                    let part = read_samples(&mut reader, w).unwrap();
                    assert!(part == cut_samples(&tiff, w), "{what}, {w:?}");
                }
            }
        }
    }
}

#[test]
fn reads_a_palette_image_in_tiles_and_a_full_color_image_in_strips() {
    for lzw in [false, true] {
        let mut palette = TestTiff::new(53, 40);
        palette.tile = Some((16, 16));
        palette.lzw = lzw;
        let mut reader = open(&palette);
        assert_eq!(reader.band_count(), 1);
        assert_eq!(reader.color_interp(), ColorInterp::PaletteIndex);
        assert_eq!(reader.block_size(), (16, 16));
        let w = Window::new(10, 9, 30, 25);
        assert!(
            read(&mut reader, w).unwrap() == cut(&palette, w),
            "lzw {lzw}"
        );

        for rows_per_strip in [1, 6, 1000] {
            let mut color = TestTiff::tiled_color(53, 40, (1, 1));
            color.tile = None;
            color.rows_per_strip = rows_per_strip;
            color.lzw = lzw;
            let mut reader = open(&color);
            assert_eq!(reader.band_count(), 3);
            assert_eq!(reader.block_size(), (53, rows_per_strip.min(40)));
            let all = read_samples(&mut reader, Window::new(0, 0, 53, 40)).unwrap();
            assert!(
                all == color.pixels,
                "lzw {lzw}, {rows_per_strip} rows per strip"
            );
            let w = Window::new(7, 11, 40, 20);
            let part = read_samples(&mut reader, w).unwrap();
            assert!(part == cut_samples(&color, w), "lzw {lzw}");
        }
    }
}

#[test]
fn a_tile_that_ends_early_is_an_error() {
    for lzw in [false, true] {
        let mut tiff = TestTiff::tiled_color(40, 30, (16, 16));
        tiff.lzw = lzw;
        tiff.stray = Stray::Truncated;
        let mut reader = open(&tiff);
        let error = read_samples(&mut reader, Window::new(0, 0, 40, 30)).unwrap_err();
        assert!(matches!(error, Error::Malformed(_)), "{error}");
        assert!(error.to_string().contains("tile 0"), "{error}");
    }
    // Stray data after a tile's pixels is passed over, as after a strip's.
    let mut stray = TestTiff::tiled_color(40, 30, (16, 16));
    stray.stray = Stray::ExtraBytes;
    let mut reader = open(&stray);
    let all = read_samples(&mut reader, Window::new(0, 0, 40, 30)).unwrap();
    assert!(all == stray.pixels);
}

#[test]
fn a_tiled_file_must_list_every_tile() {
    // A strip file that claims a tile width has no tiles to show for it.
    let mut claimed = TestTiff::new(8, 8);
    claimed.short_tags.push((322, 4));
    let error = open_error(&claimed);
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    assert!(error.to_string().contains("TileLength"), "{error}");
}

#[test]
fn a_turned_image_gets_its_place_from_the_matrix() {
    // The first two rows of the IFR enroute chart L-34's matrix.
    let mut matrix = [0.0; 16];
    matrix[..4].copy_from_slice(&[15.1604821, 28.6478785, 0.0, 1392651.9]);
    matrix[4..8].copy_from_slice(&[28.6466823, -15.1541038, 0.0, 55682.6882]);
    matrix[10] = 1.0;
    matrix[15] = 1.0;
    let mut tiff = TestTiff::tiled_color(20, 10, (8, 8));
    tiff.georeferenced = true;
    tiff.matrix = Some(matrix);
    let reader = open(&tiff);
    let gt = reader.geo_transform().unwrap();
    assert_eq!(
        (gt.xorig, gt.xscale, gt.xrot),
        (1392651.9, 15.1604821, 28.6478785)
    );
    assert_eq!(
        (gt.yorig, gt.yrot, gt.yscale),
        (55682.6882, 28.6466823, -15.1541038)
    );
    // A pixel and a line go to x and y through all six numbers.
    let (x, y) = gt.apply(100.0, 10.0);
    assert!((x - (1392651.9 + 1516.04821 + 286.478785)).abs() < 1e-6);
    assert!((y - (55682.6882 + 2864.66823 - 151.541038)).abs() < 1e-6);
}

/// Reads a window of a band of floats: four bytes a sample, in the machine's
/// byte order.
fn read_floats(reader: &mut GeoTiffReader<Cursor<Vec<u8>>>, w: Window) -> Result<Vec<u8>, Error> {
    let mut buf = vec![0xAB; w.pixel_count() as usize * 4];
    reader.read_window(w, &mut buf)?;
    Ok(buf)
}

/// The window cut out of a full image of floats.
fn cut_floats(tiff: &TestTiff, w: Window) -> Vec<u8> {
    let mut out = Vec::new();
    for y in w.y_off..w.y_off + w.y_size {
        let start = (y * tiff.width + w.x_off) as usize * 4;
        out.extend_from_slice(&tiff.pixels[start..start + w.x_size as usize * 4]);
    }
    out
}

#[test]
fn reads_a_float_image_in_tiles_with_part_tiles_at_the_edges() {
    // Tiles of 16 and 32 pixels, and of 512 as in an elevation file, none of
    // which divides the image.
    for (width, height, tile) in [
        (53, 40, (16, 16)),
        (100, 70, (32, 32)),
        (600, 530, (512, 512)),
    ] {
        let tiff = TestTiff::float(width, height, tile);
        let mut reader = open(&tiff);
        let what = format!("{width} by {height} in tiles of {tile:?}");
        assert_eq!(reader.size(), (width, height), "{what}");
        assert_eq!(reader.band_count(), 1, "{what}");
        assert_eq!(reader.data_type(), DataType::Float32, "{what}");
        assert_eq!(reader.color_interp(), ColorInterp::Gray, "{what}");
        assert!(reader.color_table().is_none(), "{what}");
        assert_eq!(reader.block_size(), tile, "{what}");
        let all = read_floats(&mut reader, Window::new(0, 0, width, height)).unwrap();
        assert!(all == tiff.pixels, "{what}");
        let (across, down) = tile;
        for w in [
            Window::new(0, 0, 1, 1),
            // Where four tiles meet, and across one edge at a time.
            Window::new(across - 1, down - 1, 2, 2),
            Window::new(across - 3, 0, 7, height),
            Window::new(0, down - 2, width, 5),
            Window::new(5, 3, width - 9, height - 7),
            // The last column, the last row and the last pixel.
            Window::new(width - 1, 0, 1, height),
            Window::new(0, height - 1, width, 1),
            Window::new(width - 1, height - 1, 1, 1),
        ] {
            let part = read_floats(&mut reader, w).unwrap();
            assert!(part == cut_floats(&tiff, w), "{what}, {w:?}");
        }

        // The buffer holds four bytes for every sample.
        let error = reader
            .read_window(Window::new(0, 0, 3, 2), &mut [0; 6])
            .unwrap_err();
        assert!(matches!(error, Error::InvalidRequest(_)), "{error}");
        assert!(error.to_string().contains("needs 24"), "{error}");
    }
}

#[test]
fn float_samples_keep_every_bit() {
    let specials: [u32; 15] = [
        0x7FC0_0000, // a quiet NaN
        0xFFC0_0001, // a quiet NaN with the sign set and a payload
        0x7F80_0001, // a signaling NaN
        0xFF80_1234, // a signaling NaN with the sign set
        0x7FFF_FFFF, // a NaN with every bit of its payload set
        0x8000_0000, // -0.0
        0x0000_0000, // 0.0
        0x7F80_0000, // infinity
        0xFF80_0000, // -infinity
        0x0000_0001, // the smallest subnormal
        0x807F_FFFF, // the largest subnormal, negative
        (-999999.0f32).to_bits(),
        f32::MAX.to_bits(),
        f32::MIN.to_bits(),
        f32::MIN_POSITIVE.to_bits(),
    ];
    let mut tiff = TestTiff::float(specials.len() as u32, 3, (16, 16));
    tiff.pixels = (0..3)
        .flat_map(|_| specials.iter().flat_map(|bits| bits.to_ne_bytes()))
        .collect();
    tiff.no_data = Some(b"-999999\0".to_vec());
    let mut reader = open(&tiff);
    let all = read_floats(&mut reader, Window::new(0, 0, tiff.width, 3)).unwrap();
    let bits: Vec<u32> = all
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_ne_bytes(*bytes))
        .collect();
    assert_eq!(bits[..specials.len()], specials);
    assert!(all == tiff.pixels);
}

#[test]
fn a_big_endian_float_file_gives_the_same_samples() {
    let mut tiff = TestTiff::float(53, 40, (16, 16));
    tiff.big_endian = true;
    let mut reader = open(&tiff);
    assert_eq!(&tiff.build()[..2], b"MM");
    let all = read_floats(&mut reader, Window::new(0, 0, 53, 40)).unwrap();
    assert!(all == tiff.pixels);
    let w = Window::new(14, 15, 20, 20);
    let part = read_floats(&mut reader, w).unwrap();
    assert!(part == cut_floats(&tiff, w));
}

#[test]
fn the_no_data_value_is_the_number_in_its_tag() {
    let read = |text: Option<&[u8]>| {
        let mut tiff = TestTiff::float(8, 8, (16, 16));
        tiff.no_data = text.map(<[u8]>::to_vec);
        open(&tiff).no_data_value()
    };
    assert_eq!(read(Some(b"-999999\0")), Some(-999999.0));
    assert_eq!(read(Some(b"  -999999 \0")), Some(-999999.0));
    assert_eq!(read(Some(b" -32768.5\n\0\0")), Some(-32768.5));
    assert!(read(Some(b"nan\0")).unwrap().is_nan());
    for text in [&b""[..], b"\0", b"   \0"] {
        assert_eq!(read(Some(text)), None, "{text:?}");
    }
    assert_eq!(read(None), None);

    // A palette chart gives the value too.
    let mut chart = TestTiff::new(8, 8);
    assert_eq!(open(&chart).no_data_value(), None);
    chart.no_data = Some(b"0\0".to_vec());
    assert_eq!(open(&chart).no_data_value(), Some(0.0));

    // Text that is no number is refused, not guessed at.
    for text in [&b"none\0"[..], b"-999999,0\0", b"1 2\0"] {
        let mut tiff = TestTiff::float(8, 8, (16, 16));
        tiff.no_data = Some(text.to_vec());
        let error = open_error(&tiff);
        assert!(matches!(error, Error::Malformed(_)), "{error}");
        let text = std::str::from_utf8(&text[..text.len() - 1]).unwrap();
        assert!(error.to_string().contains(text), "{error}");
    }
}

#[test]
fn the_keys_of_an_elevation_file_give_a_geographic_system() {
    let mut tiff = TestTiff::float(8, 8, (16, 16));
    tiff.geographic = true;
    let reader = open(&tiff);

    let crs = reader.crs().unwrap();
    assert_eq!(crs.projection, None);
    assert_eq!(crs.name, None);
    assert_eq!(crs.geographic.name.as_deref(), Some("NAD83"));
    assert_eq!(crs.geographic.epsg, Some(4269));
    assert_eq!(crs.geographic.ellipsoid.semi_major, 6378137.0);
    assert_eq!(
        format!("{:.12}", crs.geographic.ellipsoid.inv_flattening),
        "298.257222101004"
    );

    let gt = reader.geo_transform().unwrap();
    assert_eq!(gt.xorig, -78.0016666663829);
    assert_eq!(gt.xscale, 0.000277777777786999);
    assert_eq!(gt.xrot, 0.0);
    assert_eq!(gt.yorig, 40.001666666984015);
    assert_eq!(gt.yrot, 0.0);
    assert_eq!(gt.yscale, -0.0002777777777870148);

    // Without the angular unit key the unit is degrees.
    let mut tiff = TestTiff::float(8, 8, (16, 16));
    tiff.geographic = true;
    tiff.geo_keys_removed.push(2054);
    assert_eq!(open(&tiff).crs().unwrap().projection, None);
}

#[test]
fn a_palette_image_may_have_a_geographic_system_too() {
    // The kind of pixel and the kind of system go together in any way.
    let mut tiff = TestTiff::new(8, 8);
    tiff.geographic = true;
    let mut reader = open(&tiff);
    assert_eq!(reader.data_type(), DataType::Byte);
    assert_eq!(reader.color_interp(), ColorInterp::PaletteIndex);
    let crs = reader.crs().unwrap();
    assert_eq!(crs.projection, None);
    assert_eq!(crs.geographic.epsg, Some(4269));
    let all = read(&mut reader, Window::new(0, 0, 8, 8)).unwrap();
    assert_eq!(all, tiff.pixels);
}

#[test]
fn a_geographic_file_without_what_it_needs_is_refused() {
    let geographic = || {
        let mut tiff = TestTiff::float(8, 8, (16, 16));
        tiff.geographic = true;
        tiff
    };
    let unsupported = |tiff: &TestTiff, word: &str| {
        let error = open_error(tiff);
        assert!(matches!(error, Error::Unsupported(_)), "{error}");
        assert!(error.to_string().contains(word), "{error}");
    };

    // The ellipsoid's size, and its flattening.
    for missing in [2057, 2059] {
        let mut tiff = geographic();
        tiff.geo_keys_removed.push(missing);
        unsupported(&tiff, "ellipsoid");
    }
    // Another angular unit, radians.
    let mut radians = geographic();
    radians.geo_key_overrides.push((2054, 9101));
    unsupported(&radians, "GeogAngularUnitsGeoKey is 9101");
    // A geographic system of the file's own, or none at all.
    let mut own = geographic();
    own.geo_key_overrides.push((2048, 32767));
    unsupported(&own, "by code");
    let mut unnamed = geographic();
    unnamed.geo_keys_removed.push(2048);
    unsupported(&unnamed, "by code");
    // A model type that is neither projected nor geographic.
    let mut geocentric = geographic();
    geocentric.geo_key_overrides.push((1024, 3));
    unsupported(&geocentric, "GTModelTypeGeoKey is 3");
    // A file that says it is not projected, but describes a projection.
    let mut both = TestTiff::new(8, 8);
    both.georeferenced = true;
    both.geo_key_overrides.push((1024, 2));
    unsupported(&both, "keys of a projected system");
}

/// Where the first image directory says the next one lies.
fn next_directory(file: &[u8]) -> u32 {
    let long = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    let directory = long(4) as usize;
    let count = u16::from_le_bytes(file[directory..directory + 2].try_into().unwrap());
    long(directory + 2 + usize::from(count) * 12)
}

#[test]
fn an_overview_behind_the_first_image_is_never_read() {
    let mut tiff = TestTiff::float(64, 48, (16, 16));
    let mut overview = TestTiff::float(32, 24, (16, 16));
    overview.subfile_type = Some(1);
    overview.pixels = (-7.5f32).to_ne_bytes().repeat(32 * 24);
    tiff.overview = Some(Box::new(overview));
    assert_ne!(next_directory(&tiff.build()), 0);

    let mut reader = open(&tiff);
    assert_eq!(reader.size(), (64, 48));
    assert_eq!(reader.block_size(), (16, 16));
    let all = read_floats(&mut reader, Window::new(0, 0, 64, 48)).unwrap();
    assert!(all == tiff.pixels);
}

#[test]
fn a_first_image_that_is_a_reduced_copy_is_refused() {
    // Bit 0 of NewSubfileType marks a reduced copy, for every kind of file.
    for subfile_type in [1, 3] {
        for mut tiff in [TestTiff::float(8, 8, (16, 16)), TestTiff::new(8, 8)] {
            tiff.subfile_type = Some(subfile_type);
            let error = open_error(&tiff);
            assert!(matches!(error, Error::Unsupported(_)), "{error}");
            assert!(error.to_string().contains("reduced copy"), "{error}");
        }
    }
    // Other values are no reduced copy. The IFR charts say 2.
    for subfile_type in [0, 2] {
        let mut tiff = TestTiff::new(8, 8);
        tiff.subfile_type = Some(subfile_type);
        assert_eq!(open(&tiff).size(), (8, 8));
    }
}

#[test]
fn float_files_outside_the_supported_set_are_refused() {
    let float = || TestTiff::float(40, 30, (16, 16));
    let changed = |tag: u16, value: u16| {
        let mut tiff = float();
        tiff.short_tags.push((tag, value));
        tiff
    };
    let unsupported = |tiff: &TestTiff, words: &[&str]| {
        let error = open_error(tiff);
        assert!(matches!(error, Error::Unsupported(_)), "{error}");
        for word in words {
            assert!(error.to_string().contains(word), "{word}: {error}");
        }
    };

    // Strips, another predictor and another compression.
    let mut strips = float();
    strips.tile = None;
    unsupported(&strips, &["only in tiles", "in strips"]);
    unsupported(&changed(317, 1), &["(3)", "predictor 1"]);
    unsupported(&changed(317, 2), &["(3)", "predictor 2"]);
    let mut plain = float();
    plain.lzw = false;
    unsupported(&plain, &["LZW", "compression 1"]);
    unsupported(&changed(259, 8), &["LZW", "compression 8"]);

    // Other depths, more bands and the other way round for black.
    unsupported(&changed(258, 64), &["32 bits", "64 bits per sample"]);
    unsupported(&changed(258, 16), &["32 bits", "16 bits per sample"]);
    let mut two = float();
    two.samples = 2;
    two.pixels = common::heights(80, 30);
    unsupported(&two, &["one sample", "2 samples per pixel"]);
    unsupported(&changed(262, 0), &["interpretation 1", "interpretation 0"]);
    unsupported(&changed(266, 2), &["fill order 2"]);

    // Thirty-two bits that are not floats.
    for format in [1, 2] {
        let word = format!("sample format {format}");
        unsupported(&changed(339, format), &["floats", &word]);
    }

    // Eight bits with the floating-point predictor, or as floats.
    for chart in [TestTiff::new(8, 8), TestTiff::tiled_color(8, 8, (4, 4))] {
        let mut predictor = chart;
        predictor.short_tags.push((317, 3));
        unsupported(
            &predictor,
            &["32-bit float", "predictor 3", "8 bits per sample"],
        );
    }
    let mut eight = TestTiff::new(8, 8);
    eight.short_tags.push((339, 3));
    unsupported(&eight, &["32 bits", "8 bits per sample"]);
}

#[test]
fn a_float_tile_without_its_data_is_an_error() {
    // A tile whose data ends early.
    let mut short = TestTiff::float(40, 30, (16, 16));
    short.stray = Stray::Truncated;
    let error = read_floats(&mut open(&short), Window::new(0, 0, 40, 30)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    assert!(error.to_string().contains("tile 0"), "{error}");

    // A tile of no bytes is not filled with anything. The others are read.
    let mut empty = TestTiff::float(40, 30, (16, 16));
    empty.empty_block = Some(1);
    let mut reader = open(&empty);
    let w = Window::new(0, 0, 16, 30);
    assert!(read_floats(&mut reader, w).unwrap() == cut_floats(&empty, w));
    let error = read_floats(&mut reader, Window::new(15, 0, 2, 1)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    assert!(error.to_string().contains("tile 1 ends"), "{error}");
}

// Tags whose numbers the tests below change in a built file.
const IMAGE_WIDTH: u16 = 256;
const IMAGE_LENGTH: u16 = 257;
const ROWS_PER_STRIP: u16 = 278;
const TILE_WIDTH: u16 = 322;
const TILE_LENGTH: u16 = 323;
const TILE_OFFSETS: u16 = 324;
const TILE_BYTE_COUNTS: u16 = 325;

/// Opens a built file whose bytes a test has changed.
fn open_bytes(file: Vec<u8>) -> GeoTiffReader<Cursor<Vec<u8>>> {
    GeoTiffReader::new(Cursor::new(file)).unwrap()
}

#[test]
fn a_tile_size_that_the_data_cannot_fill_is_an_error() {
    // One tile of 16 by 16 pixels holds the whole image. Then the header
    // claims another tile size, which the reader has only the file's word
    // for. With 2^31 a side, a tile of floats has 2^64 bytes. With the
    // largest number a side, a tile has more than that. With 4,096 a side it
    // has up to 64 MB, where the tile's data gives a thousand bytes.
    let float = TestTiff::float(8, 8, (16, 16));
    let color = TestTiff::tiled_color(8, 8, (16, 16));
    let mut plain = TestTiff::tiled_color(8, 8, (16, 16));
    plain.lzw = false;
    for (tiff, ends) in [
        (&float, "tile 0 ends before it is complete"),
        (&color, "tile 0 ends before it is complete"),
        (&plain, "tile 0 is shorter than its pixels"),
    ] {
        for side in [1 << 31, u32::MAX, 4096] {
            let mut file = tiff.build();
            set_long(&mut file, TILE_WIDTH, side);
            set_long(&mut file, TILE_LENGTH, side);
            let mut reader = open_bytes(file);
            assert_eq!(reader.block_size(), (side, side));
            let mut buf = vec![0; 8 * 8 * if tiff.float { 4 } else { 3 }];
            let error = reader
                .read_window(Window::new(0, 0, 8, 8), &mut buf)
                .unwrap_err();
            assert!(matches!(error, Error::Malformed(_)), "{side}: {error}");
            assert!(error.to_string().contains(ends), "{side}: {error}");
        }
    }
}

#[test]
fn data_that_repeats_one_value_is_still_read() {
    // The other side of the check above: nothing that can be read is
    // refused. No data packs smaller than one value again and again, and
    // this megabyte takes about two thousand bytes as LZW.
    let mut tiff = TestTiff::new(1024, 1024);
    tiff.pixels = vec![7; 1024 * 1024];
    for tile in [Some((1024, 1024)), None] {
        tiff.tile = tile;
        tiff.rows_per_strip = 1024;
        let file = tiff.build();
        assert!(file.len() < 5_000, "{} bytes", file.len());
        let mut reader = open_bytes(file);
        let all = read(&mut reader, Window::new(0, 0, 1024, 1024)).unwrap();
        assert!(all == tiff.pixels);
    }
}

#[test]
fn a_row_that_its_strip_cannot_fill_is_an_error() {
    // The same for an image in strips, where a row's length is the image's
    // width. One strip holds the whole image.
    let mut lzw = TestTiff::new(8, 8);
    lzw.rows_per_strip = 8;
    let mut file = lzw.build();
    set_long(&mut file, IMAGE_WIDTH, 1 << 26);
    let mut reader = open_bytes(file);
    let error = read(&mut reader, Window::new(0, 0, 8, 1)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    let ends = "strip 0 ends before row 0 is complete";
    assert!(error.to_string().contains(ends), "{error}");

    // Without compression, with the largest numbers there are: the strip's
    // rows have more bytes than a u64 holds.
    let mut plain = TestTiff::tiled_color(8, 8, (16, 16));
    plain.tile = None;
    plain.lzw = false;
    plain.rows_per_strip = 8;
    let mut file = plain.build();
    set_long(&mut file, IMAGE_WIDTH, u32::MAX);
    set_long(&mut file, IMAGE_LENGTH, u32::MAX);
    set_long(&mut file, ROWS_PER_STRIP, u32::MAX);
    let mut reader = open_bytes(file);
    let error = read_samples(&mut reader, Window::new(0, 0, 8, 1)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    let short = "strip 0 is shorter than its rows";
    assert!(error.to_string().contains(short), "{error}");
}

#[test]
fn a_tile_that_hangs_over_the_last_column_there_can_be_is_read() {
    // An image as wide as the largest number, in tiles of 2^20 pixels by
    // one. The last of its 4,096 tiles starts 2^20 columns before 2^32, so
    // its right edge is one more than a u32 holds. That tile gets real data.
    // The others keep the 16 bytes that the file was built with.
    let mut tiff = TestTiff::new(4096 * 16, 1);
    tiff.tile = Some((16, 1));
    tiff.lzw = false;
    let mut file = tiff.build();
    let tile: Vec<u8> = (0..1u32 << 20).map(|x| (x % 251) as u8).collect();
    let end = file.len() as u32;
    set_last_long(&mut file, TILE_OFFSETS, end);
    set_last_long(&mut file, TILE_BYTE_COUNTS, tile.len() as u32);
    file.extend_from_slice(&tile);
    set_long(&mut file, IMAGE_WIDTH, u32::MAX);
    set_long(&mut file, TILE_WIDTH, 1 << 20);

    let mut reader = open_bytes(file);
    assert_eq!(reader.size(), (u32::MAX, 1));
    // The image's last four columns are the tile's columns before its last.
    let last = read(&mut reader, Window::new(u32::MAX - 4, 0, 4, 1)).unwrap();
    assert_eq!(last, tile[(1 << 20) - 5..(1 << 20) - 1]);
    // A tile before it still has only 16 bytes.
    let error = read(&mut reader, Window::new(0, 0, 4, 1)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    assert!(error.to_string().contains("tile 0 is shorter"), "{error}");
}

#[test]
fn a_tile_that_hangs_over_the_last_row_there_can_be_is_read() {
    // The same, turned: an image as high as the largest number, in tiles of
    // one pixel by 2^20. The bottom edge of its last tile is one more than a
    // u32 holds. Version 0.1.0 added that edge up in a u32. Built with
    // overflow checks, it ended the program here. Built without them, it
    // said that the read was good and wrote nothing into the buffer.
    let mut tiff = TestTiff::new(1, 4096 * 16);
    tiff.tile = Some((1, 16));
    tiff.lzw = false;
    let mut file = tiff.build();
    let tile: Vec<u8> = (0..1u32 << 20).map(|y| (y % 251) as u8).collect();
    let end = file.len() as u32;
    set_last_long(&mut file, TILE_OFFSETS, end);
    set_last_long(&mut file, TILE_BYTE_COUNTS, tile.len() as u32);
    file.extend_from_slice(&tile);
    set_long(&mut file, IMAGE_LENGTH, u32::MAX);
    set_long(&mut file, TILE_LENGTH, 1 << 20);

    let mut reader = open_bytes(file);
    assert_eq!(reader.size(), (1, u32::MAX));
    // The image's last four rows are the tile's rows before its last. The
    // buffer starts with a value that those rows do not have.
    let window = Window::new(0, u32::MAX - 4, 1, 4);
    let mut last = vec![0xAA; 4];
    reader.read_window(window, &mut last).unwrap();
    assert_eq!(last, tile[(1 << 20) - 5..(1 << 20) - 1]);
    assert_eq!(last, [144, 145, 146, 147]);
    // A tile before it still has only 16 bytes.
    let error = read(&mut reader, Window::new(0, 0, 1, 4)).unwrap_err();
    assert!(matches!(error, Error::Malformed(_)), "{error}");
    assert!(error.to_string().contains("tile 0 is shorter"), "{error}");
}

// A work buffer for LZW data starts at a megabyte at most, and grows as the
// data fills it. The tests below read across that length and past it.

/// Reads the windows and holds every sample against the image's, and then
/// does the same again with the same reader.
fn reads_as_the_image(tiff: &TestTiff, windows: &[Window]) {
    let pixel = tiff.samples as usize * if tiff.float { 4 } else { 1 };
    let mut reader = open(tiff);
    for time in ["first", "second"] {
        for &w in windows {
            let mut got = vec![0xAB; w.pixel_count() as usize * pixel];
            reader.read_window(w, &mut got).unwrap();
            let mut want = Vec::new();
            for y in w.y_off..w.y_off + w.y_size {
                let start = (y * tiff.width + w.x_off) as usize * pixel;
                want.extend_from_slice(&tiff.pixels[start..start + w.x_size as usize * pixel]);
            }
            assert!(
                got == want,
                "{} by {}, tiles of {:?}, {w:?}, {time} time",
                tiff.width,
                tiff.height,
                tiff.tile
            );
        }
    }
}

/// The last pixels of the image, its last pixel and the whole of it, in this
/// order: a new reader meets the far corner first.
fn far_corner_and_all(tiff: &TestTiff) -> [Window; 3] {
    let (width, height) = (tiff.width, tiff.height);
    [
        Window::new(width - 8, height - 2, 8, 2),
        Window::new(width - 1, height - 1, 1, 1),
        Window::new(0, 0, width, height),
    ]
}

#[test]
fn a_float_tile_of_four_megabytes_is_read_in_either_byte_order() {
    for big_endian in [false, true] {
        let mut tiff = TestTiff::float(1024, 1024, (1024, 1024));
        tiff.big_endian = big_endian;
        reads_as_the_image(&tiff, &far_corner_and_all(&tiff));
    }
}

#[test]
fn a_color_tile_of_three_megabytes_is_read() {
    let tiff = TestTiff::tiled_color(1024, 1024, (1024, 1024));
    reads_as_the_image(&tiff, &far_corner_and_all(&tiff));
}

#[test]
fn tiles_about_as_large_as_the_first_buffer_are_read() {
    // Floats a row below a megabyte, at it and a row above it.
    for height in [511, 512, 513] {
        let tiff = TestTiff::float(512, height, (512, height));
        reads_as_the_image(&tiff, &far_corner_and_all(&tiff));
    }
    // Bytes one below a megabyte, at it and one above it.
    for (width, height) in [(1025, 1023), (1024, 1024), (61681, 17)] {
        let mut tiff = TestTiff::new(width, height);
        tiff.tile = Some((width, height));
        reads_as_the_image(&tiff, &far_corner_and_all(&tiff));
    }
}

#[test]
fn rows_longer_than_the_first_buffer_are_read() {
    // One strip for each row, and one strip for all of them, where the data
    // of one row goes on into the next.
    for rows_per_strip in [1, 3] {
        let mut tiff = TestTiff::new(1_500_000, 3);
        tiff.rows_per_strip = rows_per_strip;
        reads_as_the_image(&tiff, &far_corner_and_all(&tiff));
    }
}

#[test]
fn large_tiles_are_read_one_after_another() {
    // Four tiles of 576 by 576 floats, each more than a megabyte. The last
    // three use the buffer that the first one made.
    let tiff = TestTiff::float(1100, 1100, (576, 576));
    let mut windows = vec![Window::new(570, 570, 12, 12)];
    windows.extend(far_corner_and_all(&tiff));
    reads_as_the_image(&tiff, &windows);
}

#[test]
fn data_that_ends_where_the_buffer_would_grow_is_an_error() {
    let ends = |file: Vec<u8>, what: &str| {
        // So much stored data could decode to the size that the header claims,
        // so the error is not from the check against that.
        assert!(file.len() > 4_000, "{} bytes", file.len());
        let mut reader = open_bytes(file);
        for _ in 0..2 {
            let error = read(&mut reader, Window::new(0, 0, 8, 1)).unwrap_err();
            assert!(matches!(error, Error::Malformed(_)), "{error}");
            assert_eq!(error.to_string(), format!("malformed TIFF: {what}"));
        }
    };
    // A tile of 1 MB, the length that a work buffer starts with, and one of
    // 2 MB, the length that it grows to first. The header then claims a tile
    // twice as high.
    for (width, height) in [(1024, 1024), (2048, 1024)] {
        let mut tiff = TestTiff::new(width, height);
        tiff.tile = Some((width, height));
        let mut file = tiff.build();
        set_long(&mut file, TILE_LENGTH, 2 * height);
        ends(file, "tile 0 ends before it is complete");
    }
    // The same for a row: one strip of 1 MB, and a header that claims rows of
    // 2 MB.
    let mut tiff = TestTiff::new(1024, 1024);
    tiff.rows_per_strip = 1024;
    let mut file = tiff.build();
    set_long(&mut file, IMAGE_WIDTH, 2 << 20);
    ends(file, "strip 0 ends before row 0 is complete");
}
