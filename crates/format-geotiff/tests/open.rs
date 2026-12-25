//! What an open gives: the facts, the pixels and the errors.
//!
//! The reader takes of each tag only the values that it uses. A damaged count
//! can name millions of them, and what a file gives must not hang on how many
//! more than the used ones a tag names.

mod common;

use std::io::Cursor;

use common::{TestTiff, give_count, set_count, set_field_type, set_long, set_values, values};
use vigeo_core::{
    ColorInterp, ColorTable, Crs, DataType, GeoTransform, ProjectionParameters, RasterSource,
    Window,
};
use vigeo_format_geotiff::{Error, GeoTiffReader};

/// A count that no tag needs. Its values still lie inside the file.
const LARGE: u32 = 3_000_000;

const IMAGE_WIDTH: u16 = 256;
const IMAGE_LENGTH: u16 = 257;
const NEW_SUBFILE_TYPE: u16 = 254;
const BITS_PER_SAMPLE: u16 = 258;
const COMPRESSION: u16 = 259;
const PHOTOMETRIC_INTERPRETATION: u16 = 262;
const FILL_ORDER: u16 = 266;
const STRIP_OFFSETS: u16 = 273;
const SAMPLES_PER_PIXEL: u16 = 277;
const ROWS_PER_STRIP: u16 = 278;
const STRIP_BYTE_COUNTS: u16 = 279;
const PLANAR_CONFIGURATION: u16 = 284;
const PREDICTOR: u16 = 317;
const COLOR_MAP: u16 = 320;
const TILE_WIDTH: u16 = 322;
const TILE_LENGTH: u16 = 323;
const TILE_OFFSETS: u16 = 324;
const TILE_BYTE_COUNTS: u16 = 325;
const SAMPLE_FORMAT: u16 = 339;
const MODEL_PIXEL_SCALE: u16 = 33550;
const MODEL_TIEPOINT: u16 = 33922;
const MODEL_TRANSFORMATION: u16 = 34264;
const GEO_KEY_DIRECTORY: u16 = 34735;
const GEO_DOUBLE_PARAMS: u16 = 34736;
const GEO_ASCII_PARAMS: u16 = 34737;
const GDAL_NODATA: u16 = 42113;

/// Everything that a file gives a caller.
#[derive(Debug, PartialEq)]
struct Given {
    size: (u32, u32),
    block: (u32, u32),
    bands: u32,
    data_type: DataType,
    color_interp: ColorInterp,
    colors: Option<ColorTable>,
    geo_transform: Option<GeoTransform>,
    crs: Option<Crs>,
    /// The bits, so that a "no data" value of NaN can be compared.
    no_data: Option<u64>,
    pixels: Vec<u8>,
}

fn given(file: Vec<u8>) -> Result<Given, Error> {
    let mut reader = GeoTiffReader::new(Cursor::new(file))?;
    let (width, height) = reader.size();
    let window = Window::new(0, 0, width, height);
    let pixel = reader.band_count() as usize * reader.data_type().size_bytes();
    let mut pixels = vec![0xAB; window.pixel_count() as usize * pixel];
    reader.read_window(window, &mut pixels)?;
    Ok(Given {
        size: (width, height),
        block: reader.block_size(),
        bands: reader.band_count(),
        data_type: reader.data_type(),
        color_interp: reader.color_interp(),
        colors: reader.color_table().cloned(),
        geo_transform: reader.geo_transform(),
        crs: reader.crs().cloned(),
        no_data: reader.no_data_value().map(f64::to_bits),
        pixels,
    })
}

fn opened(what: &str, file: Vec<u8>) -> Given {
    given(file).unwrap_or_else(|e| panic!("{what}: {e}"))
}

fn open_error(what: &str, file: Vec<u8>) -> Error {
    match GeoTiffReader::new(Cursor::new(file)) {
        Ok(_) => panic!("{what}: the file opened, but an error was expected"),
        Err(e) => e,
    }
}

fn malformed(what: &str, file: Vec<u8>, message: &str) {
    let error = open_error(what, file);
    let text = error.to_string();
    // A long text is told by its length, not printed.
    assert!(
        text.len() < 500,
        "{what}: the error has {} bytes",
        text.len()
    );
    assert!(matches!(error, Error::Malformed(_)), "{what}: {text}");
    assert_eq!(text, format!("malformed TIFF: {message}"), "{what}");
}

fn unsupported(what: &str, file: Vec<u8>, message: &str) {
    let error = open_error(what, file);
    let text = error.to_string();
    assert!(matches!(error, Error::Unsupported(_)), "{what}: {text}");
    assert_eq!(text, format!("unsupported: {message}"), "{what}");
}

/// A palette image in strips, with georeferencing, a "no data" value and
/// every tag that is read as one value.
fn palette_strips() -> TestTiff {
    let mut tiff = TestTiff::new(40, 30);
    tiff.rows_per_strip = 8;
    tiff.georeferenced = true;
    tiff.no_data = Some(b"0\0".to_vec());
    tiff.short_tags = vec![
        (FILL_ORDER, 1),
        (PLANAR_CONFIGURATION, 1),
        (PREDICTOR, 1),
        (SAMPLE_FORMAT, 1),
    ];
    tiff.subfile_type = Some(2);
    tiff
}

/// The same for a color image in tiles.
fn color_tiles() -> TestTiff {
    let mut tiff = TestTiff::tiled_color(40, 30, (16, 16));
    tiff.georeferenced = true;
    tiff.no_data = Some(b"255\0".to_vec());
    tiff.short_tags = vec![(FILL_ORDER, 1), (PREDICTOR, 1), (SAMPLE_FORMAT, 1)];
    tiff.subfile_type = Some(2);
    tiff
}

/// The same for a float image in tiles, with an elevation file's keys.
fn float_tiles() -> TestTiff {
    let mut tiff = TestTiff::float(40, 30, (16, 16));
    tiff.geographic = true;
    tiff.no_data = Some(b"-999999\0".to_vec());
    tiff.short_tags = vec![(FILL_ORDER, 1), (PLANAR_CONFIGURATION, 1)];
    tiff.subfile_type = Some(2);
    tiff
}

/// The good file of each kind, and the tags in it that are read as one value.
fn good_files() -> [(&'static str, TestTiff, Vec<u16>); 3] {
    let all = [
        NEW_SUBFILE_TYPE,
        IMAGE_WIDTH,
        IMAGE_LENGTH,
        COMPRESSION,
        PHOTOMETRIC_INTERPRETATION,
        FILL_ORDER,
        SAMPLES_PER_PIXEL,
        PLANAR_CONFIGURATION,
        PREDICTOR,
        SAMPLE_FORMAT,
    ];
    let strips = [&all[..], &[ROWS_PER_STRIP]].concat();
    let tiles = [&all[..], &[TILE_WIDTH, TILE_LENGTH]].concat();
    [
        ("palette in strips", palette_strips(), strips),
        ("color in tiles", color_tiles(), tiles.clone()),
        ("floats in tiles", float_tiles(), tiles),
    ]
}

#[test]
fn the_good_files_are_read() {
    for (what, tiff, _) in good_files() {
        let good = opened(what, tiff.build());
        assert_eq!(good.size, (40, 30), "{what}");
        assert!(good.geo_transform.is_some(), "{what}");
        assert!(good.crs.is_some(), "{what}");
        assert!(good.no_data.is_some(), "{what}");
        assert!(good.pixels == tiff.pixels, "{what}");
    }
}

#[test]
fn a_tag_of_one_value_gives_the_same_file_whatever_its_count() {
    for (kind, tiff, tags) in good_files() {
        let good = opened(kind, tiff.build());
        for tag in tags {
            let what = format!("{kind}, tag {tag} with {LARGE} values");
            let mut file = tiff.build();
            give_count(&mut file, tag, LARGE);
            assert!(opened(&what, file) == good, "{what}");
        }
    }
}

#[test]
fn a_tag_of_a_few_values_behind_an_offset_is_read_from_there() {
    let tiff = palette_strips();
    let good = opened("good", tiff.build());

    // Two LONGs and three SHORTs lie behind an offset. The entry's four bytes
    // are that offset, and not a value.
    let mut file = tiff.build();
    let width = [40u32, 999].map(u32::to_le_bytes).concat();
    set_values(&mut file, IMAGE_WIDTH, 2, &width);
    assert!(opened("two widths", file) == good);
    let mut file = tiff.build();
    let compression = [5u16, 1, 1].map(u16::to_le_bytes).concat();
    set_values(&mut file, COMPRESSION, 3, &compression);
    assert!(opened("three compressions", file) == good);

    // A tag with no value at all.
    let mut file = tiff.build();
    set_count(&mut file, COMPRESSION, 0);
    malformed("no compression", file, "tag 259 is empty");
}

#[test]
fn only_the_first_three_bits_per_sample_are_read() {
    let color = color_tiles();
    let good = opened("color", color.build());
    let mut file = color.build();
    give_count(&mut file, BITS_PER_SAMPLE, LARGE);
    assert!(opened("color", file) == good);

    // A palette image and a float image have one value. The two after it are
    // read too, and are right here.
    for (what, tiff, bits) in [
        ("palette", palette_strips(), 8u16),
        ("floats", float_tiles(), 32),
    ] {
        let good = opened(what, tiff.build());
        let mut file = tiff.build();
        let three = [bits, bits, bits].map(u16::to_le_bytes).concat();
        set_values(&mut file, BITS_PER_SAMPLE, LARGE, &three);
        assert!(opened(what, file) == good, "{what}");
    }

    // A wrong value among the first three is refused, with the same words
    // whatever the count.
    let refused = "only 8-bit palette images, 8-bit red, green and blue images and 32-bit float \
                   images are read; this one has 8 bits per sample, 3 samples per pixel and \
                   photometric interpretation 2";
    let wrong = [8u16, 8, 16].map(u16::to_le_bytes).concat();
    for count in [3, 4, LARGE] {
        let mut file = color.build();
        set_values(&mut file, BITS_PER_SAMPLE, count, &wrong);
        unsupported(&format!("color, {count} values"), file, refused);
    }
    // The same for a palette file, whose second value is read with its first.
    let mut file = palette_strips().build();
    give_count(&mut file, BITS_PER_SAMPLE, LARGE);
    unsupported(
        "palette, 8 and zeros",
        file,
        "only 8-bit palette images, 8-bit red, green and blue images and 32-bit float images \
         are read; this one has 8 bits per sample, 1 samples per pixel and photometric \
         interpretation 3",
    );

    // Values after the third are not looked at.
    let mut file = color.build();
    let four = [8u16, 8, 8, 16].map(u16::to_le_bytes).concat();
    set_values(&mut file, BITS_PER_SAMPLE, 4, &four);
    assert!(opened("a fourth value", file) == good);

    // No value at all.
    let mut file = color.build();
    set_count(&mut file, BITS_PER_SAMPLE, 0);
    let none = "only 8-bit palette images, 8-bit red, green and blue images and 32-bit float \
                images are read; this one has 0 bits per sample, 3 samples per pixel and \
                photometric interpretation 2";
    unsupported("no bits", file, none);
}

#[test]
fn a_table_of_strips_or_tiles_of_another_length_is_refused() {
    let tiles = TestTiff::tiled_color(8, 8, (4, 4));
    let mut strips = TestTiff::new(8, 8);
    strips.rows_per_strip = 2;
    for (tiff, what, offsets, counts) in [
        (&tiles, "tiles", TILE_OFFSETS, TILE_BYTE_COUNTS),
        (&strips, "strips", STRIP_OFFSETS, STRIP_BYTE_COUNTS),
    ] {
        for listed in [3, 5, LARGE] {
            for (tag, in_offsets, in_counts) in [(offsets, listed, 4), (counts, 4, listed)] {
                let mut file = tiff.build();
                give_count(&mut file, tag, listed);
                let message = format!(
                    "the image needs 4 {what}, but the file lists {in_offsets} offsets and \
                     {in_counts} byte counts"
                );
                malformed(&format!("tag {tag} with {listed} values"), file, &message);
            }
        }
        // Both at once.
        let mut file = tiff.build();
        give_count(&mut file, offsets, LARGE);
        give_count(&mut file, counts, 3);
        let message = format!(
            "the image needs 4 {what}, but the file lists {LARGE} offsets and 3 byte counts"
        );
        malformed("both tags", file, &message);
    }

    // An image that needs more strips or tiles than a count can name.
    let mut file = tiles.build();
    set_long(&mut file, IMAGE_WIDTH, u32::MAX);
    set_long(&mut file, IMAGE_LENGTH, u32::MAX);
    malformed(
        "the largest image",
        file,
        "the image needs 1152921504606846976 tiles, but the file lists 4 offsets and \
         4 byte counts",
    );
}

#[test]
fn a_color_map_of_another_length_is_refused() {
    let tiff = TestTiff::new(8, 8);
    for count in [0, 767, 769, LARGE] {
        let mut file = tiff.build();
        give_count(&mut file, COLOR_MAP, count);
        let message = format!("the ColorMap tag has {count} values, but 768 are expected");
        malformed(&format!("{count} values"), file, &message);
    }
}

#[test]
fn the_georeferencing_is_the_same_whatever_the_counts_of_its_tags() {
    for (kind, tiff) in [
        ("Washington's keys", palette_strips()),
        ("an elevation file's keys", float_tiles()),
    ] {
        let good = opened(kind, tiff.build());
        for tag in [
            GEO_KEY_DIRECTORY,
            GEO_DOUBLE_PARAMS,
            GEO_ASCII_PARAMS,
            MODEL_PIXEL_SCALE,
            MODEL_TIEPOINT,
        ] {
            for count in [values_in(&tiff, tag) + 1, LARGE] {
                let what = format!("{kind}, tag {tag} with {count} values");
                let mut file = tiff.build();
                give_count(&mut file, tag, count);
                assert!(opened(&what, file) == good, "{what}");
            }
        }
    }
}

/// How many values a tag of a built file has.
fn values_in(tiff: &TestTiff, tag: u16) -> u32 {
    let size = match tag {
        GEO_KEY_DIRECTORY => 2,
        GEO_ASCII_PARAMS => 1,
        _ => 8,
    };
    (values(&tiff.build(), tag).len() / size) as u32
}

#[test]
fn a_matrix_is_used_only_with_sixteen_values() {
    let mut matrix = [0.0; 16];
    matrix[..4].copy_from_slice(&[15.1604821, 28.6478785, 0.0, 1392651.9]);
    matrix[4..8].copy_from_slice(&[28.6466823, -15.1541038, 0.0, 55682.6882]);
    for mut tiff in [palette_strips(), float_tiles()] {
        tiff.matrix = Some(matrix);
        let good = opened("sixteen values", tiff.build());
        assert!(good.geo_transform.is_some());
        let mut file = tiff.build();
        give_count(&mut file, MODEL_TRANSFORMATION, 16);
        assert!(opened("sixteen moved values", file) == good);
        for count in [0, 6, 15, 17, 18, LARGE] {
            let what = format!("{count} values");
            let mut file = tiff.build();
            give_count(&mut file, MODEL_TRANSFORMATION, count);
            let mut without = opened(&what, file);
            assert_eq!(without.geo_transform, None, "{what}");
            // Nothing else changes.
            without.geo_transform = good.geo_transform;
            assert!(without == good, "{what}");
        }
    }
}

/// Changes a key of the key directory: its count and its value.
fn set_key(file: &mut Vec<u8>, id: u16, count: u16, value: u16) {
    let mut directory: Vec<u16> = values(file, GEO_KEY_DIRECTORY)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|bytes| u16::from_le_bytes(*bytes))
        .collect();
    let at = directory.chunks(4).position(|key| key[0] == id).unwrap() * 4;
    directory[at + 2] = count;
    directory[at + 3] = value;
    let bytes: Vec<u8> = directory.iter().flat_map(|v| v.to_le_bytes()).collect();
    set_values(file, GEO_KEY_DIRECTORY, directory.len() as u32, &bytes);
}

const GT_CITATION: u16 = 1026;
const GEOG_CITATION: u16 = 2049;
const PROJ_STD_PARALLEL_1: u16 = 3078;
const PROJ_FALSE_ORIGIN_EASTING: u16 = 3086;

#[test]
fn a_key_that_points_past_its_tag_gets_nothing() {
    let tiff = palette_strips();
    let good = opened("good", tiff.build());
    let names = |file: Vec<u8>| {
        let crs = opened("names", file).crs.unwrap();
        (crs.name, crs.geographic.name)
    };
    let name = Some("Lambert Conformal Conic".to_string());
    let nad83 = Some("NAD83".to_string());

    // The text is "Lambert Conformal Conic|NAD83|" and a zero byte: 24 bytes
    // for the system's name, six for the geographic system's.
    let text = values(&tiff.build(), GEO_ASCII_PARAMS);
    assert_eq!(text.len(), 31);
    for (count, wanted) in [
        (0, (None, None)),
        (23, (None, None)),
        (24, (name.clone(), None)),
        (29, (name.clone(), None)),
        (30, (name.clone(), nad83.clone())),
    ] {
        let mut file = tiff.build();
        set_values(&mut file, GEO_ASCII_PARAMS, count, &text);
        assert_eq!(names(file), wanted, "{count} bytes");
    }

    // A key of no bytes gets an empty name when it points inside the text or
    // at its end, however far the other keys point, and none past the end.
    for (value, wanted) in [
        (0, Some(String::new())),
        (31, Some(String::new())),
        (32, None),
        (u16::MAX, None),
    ] {
        let mut file = tiff.build();
        set_key(&mut file, GT_CITATION, 0, value);
        assert_eq!(names(file), (wanted, nad83.clone()), "at {value}");
    }
    // A key that runs past the end.
    let mut file = tiff.build();
    set_key(&mut file, GEOG_CITATION, u16::MAX, u16::MAX);
    assert_eq!(names(file), (name.clone(), None));
    // The same with a text that has more than the keys ask for.
    let mut file = tiff.build();
    give_count(&mut file, GEO_ASCII_PARAMS, LARGE);
    set_key(&mut file, GT_CITATION, 0, 1000);
    assert_eq!(names(file), (Some(String::new()), nad83.clone()));

    // The doubles: Washington's keys use the eight places from 0 to 7.
    let doubles = values(&tiff.build(), GEO_DOUBLE_PARAMS);
    assert_eq!(doubles.len(), 8 * 8);
    let ellipsoid = "the file does not give its ellipsoid's size and flattening, and looking \
                     an ellipsoid up by code is not implemented";
    let parallels = "the file says Lambert Conformal Conic with two standard parallels, but \
                     does not give both";
    for count in [0, 2, 3] {
        let mut file = tiff.build();
        set_values(&mut file, GEO_DOUBLE_PARAMS, count, &doubles);
        malformed(&format!("{count} doubles"), file, parallels);
    }
    for count in [4, 6, 7] {
        let mut file = tiff.build();
        set_values(&mut file, GEO_DOUBLE_PARAMS, count, &doubles);
        unsupported(&format!("{count} doubles"), file, ellipsoid);
    }
    // A key past the end of the doubles, and one past all of a longer tag.
    for count in [8, LARGE] {
        let mut file = tiff.build();
        give_count(&mut file, GEO_DOUBLE_PARAMS, count);
        set_key(&mut file, PROJ_FALSE_ORIGIN_EASTING, 1, u16::MAX);
        // The false easting of the file is zero, which is what a missing one
        // counts as.
        assert!(opened("a false easting far off", file) == good);
    }
    let mut file = tiff.build();
    set_key(&mut file, PROJ_STD_PARALLEL_1, 1, 8);
    malformed("a parallel past the end", file, parallels);
    // In a longer tag the same place holds a value.
    let mut file = tiff.build();
    give_count(&mut file, GEO_DOUBLE_PARAMS, 9);
    set_key(&mut file, PROJ_STD_PARALLEL_1, 1, 8);
    let crs = opened("a parallel in the padding", file).crs.unwrap();
    let Some(ProjectionParameters::LambertConformalConic2SP {
        standard_parallel_1,
        ..
    }) = crs.projection
    else {
        panic!("{crs:?}");
    };
    assert_eq!(standard_parallel_1, 0.0);
    // A key of no doubles is not looked up.
    let mut file = tiff.build();
    set_key(&mut file, PROJ_STD_PARALLEL_1, 0, 2);
    malformed("a parallel of no doubles", file, parallels);
}

#[test]
fn a_key_directory_is_checked_as_far_as_its_keys_go() {
    let tiff = palette_strips();
    let directory = values(&tiff.build(), GEO_KEY_DIRECTORY);
    let all = (directory.len() / 2) as u32;
    let header = "the GeoTIFF key directory has no header";
    let short = "the GeoTIFF key directory is shorter than its key count";
    for (count, message) in [(0, header), (3, header), (4, short), (all - 1, short)] {
        let mut file = tiff.build();
        set_values(&mut file, GEO_KEY_DIRECTORY, count, &directory);
        malformed(&format!("{count} values"), file, message);
    }

    // The version is told before the length is.
    let mut version = directory.clone();
    version[0] = 2;
    for count in [4, LARGE] {
        let mut file = tiff.build();
        set_values(&mut file, GEO_KEY_DIRECTORY, count, &version);
        unsupported(
            "version 2",
            file,
            "GeoTIFF key directory version 2 is not read",
        );
    }

    // A header that names more keys than the tag holds.
    let mut many = directory.clone();
    many[6..8].copy_from_slice(&u16::MAX.to_le_bytes());
    let mut file = tiff.build();
    set_values(&mut file, GEO_KEY_DIRECTORY, all, &many);
    malformed("65,535 keys", file, short);
}

#[test]
fn a_tag_whose_values_lie_outside_the_file_is_refused() {
    // Every value that a tag names must lie inside the file, the ones that
    // are not read too. Only the count is changed here, so the values that
    // the entry holds itself become an offset.
    let outside = |tag: u16| format!("the value of tag {tag} lies outside the file");
    let tiff = palette_strips();
    let mut file = tiff.build();
    set_count(&mut file, COMPRESSION, 1_000_000);
    malformed("compression", file, &outside(COMPRESSION));

    for tag in [
        IMAGE_WIDTH,
        BITS_PER_SAMPLE,
        STRIP_OFFSETS,
        STRIP_BYTE_COUNTS,
        COLOR_MAP,
        MODEL_PIXEL_SCALE,
        MODEL_TIEPOINT,
        GEO_KEY_DIRECTORY,
        GEO_DOUBLE_PARAMS,
        GEO_ASCII_PARAMS,
        GDAL_NODATA,
    ] {
        let mut file = tiff.build();
        set_count(&mut file, tag, u32::MAX);
        malformed(&format!("tag {tag}"), file, &outside(tag));
    }
    // The values that are read lie inside the file here, and the rest do not.
    for tag in [STRIP_OFFSETS, COLOR_MAP, GEO_DOUBLE_PARAMS] {
        let mut file = tiff.build();
        let count = file.len() as u32;
        set_count(&mut file, tag, count);
        malformed(&format!("tag {tag}"), file, &outside(tag));
    }
}

#[test]
fn a_wrong_field_type_is_told_before_the_count_is() {
    let tiff = float_tiles();
    // SHORT: the type is set first, so that the values are made for its size.
    let mut file = tiff.build();
    set_field_type(&mut file, GDAL_NODATA, 3);
    give_count(&mut file, GDAL_NODATA, LARGE);
    malformed(
        "SHORT",
        file,
        "tag 42113 has field type 3, but ASCII is expected",
    );
    // RATIONAL, which is not read at all.
    let mut file = tiff.build();
    give_count(&mut file, GDAL_NODATA, LARGE);
    set_field_type(&mut file, GDAL_NODATA, 5);
    unsupported(
        "RATIONAL",
        file,
        "tag 42113 has field type 5, which is not read",
    );
}

#[test]
fn a_no_data_tag_of_millions_of_bytes_is_refused() {
    let tiff = float_tiles();
    let message = "the GDAL_NODATA tag holds 3000000 bytes, and a number has 1024 at most";

    // Bytes of another kind after the number, as a damaged count finds them
    // in the image's data, and then zero bytes.
    let mut file = tiff.build();
    let mut text = b"-999999".to_vec();
    text.resize(LARGE as usize, 0x8A);
    set_values(&mut file, GDAL_NODATA, LARGE, &text);
    let length = open_error("junk", file.clone()).to_string().len();
    assert!(length < 200, "the error has {length} bytes");
    malformed("junk", file, message);
    let mut file = tiff.build();
    give_count(&mut file, GDAL_NODATA, LARGE);
    malformed("zeros", file, message);
}

#[test]
fn a_no_data_text_of_1024_bytes_is_read_and_one_more_is_refused() {
    let file = |length: usize| {
        let mut tiff = TestTiff::float(8, 8, (16, 16));
        let mut text = b"-999999".to_vec();
        text.resize(length, 0);
        tiff.no_data = Some(text);
        tiff.build()
    };
    assert_eq!(
        opened("1024", file(1024)).no_data,
        Some((-999999f64).to_bits())
    );
    malformed(
        "1025",
        file(1025),
        "the GDAL_NODATA tag holds 1025 bytes, and a number has 1024 at most",
    );

    // Every byte of the 1024 is looked at.
    let mut tiff = TestTiff::float(8, 8, (16, 16));
    let mut text = vec![b' '; 1024 - 7];
    text.extend_from_slice(b"-999999");
    tiff.no_data = Some(text);
    assert_eq!(
        opened("at the end", tiff.build()).no_data,
        Some((-999999f64).to_bits())
    );
}

#[test]
fn a_long_no_data_text_is_quoted_in_part() {
    let file = |text: &[u8]| {
        let mut tiff = TestTiff::float(8, 8, (16, 16));
        tiff.no_data = Some(text.to_vec());
        tiff.build()
    };
    let not_a_number =
        |text: &str| format!("the GDAL_NODATA tag holds {text}, which is not a number");

    // Up to 32 characters are quoted whole.
    malformed("short", file(b"none\0"), &not_a_number("\"none\""));
    malformed(
        "32",
        file(b"abcdefghijklmnopqrstuvwxyz012345\0"),
        &not_a_number("\"abcdefghijklmnopqrstuvwxyz012345\""),
    );
    // Of more, the first 32, and how many more there are.
    malformed(
        "40",
        file(b"abcdefghijklmnopqrstuvwxyz0123456789ABCD\0"),
        &not_a_number("\"abcdefghijklmnopqrstuvwxyz012345\" and 8 more characters"),
    );
    let quoted = format!("\"{}\" and 968 more characters", "x".repeat(32));
    malformed("1000", file(&[b'x'; 1000]), &not_a_number(&quoted));
    // Characters are counted, not bytes, and the ends are trimmed first. A
    // byte that is no UTF-8 is one character.
    let quoted = format!("\"{}\" and 1 more character", "é".repeat(32));
    let mut text = b"  ".to_vec();
    text.extend_from_slice("é".repeat(33).as_bytes());
    text.extend_from_slice(b" \n\0\0");
    malformed("accents", file(&text), &not_a_number(&quoted));
    let quoted = format!("\"{}\" and 8 more characters", "\u{fffd}".repeat(32));
    malformed("no UTF-8", file(&[0xff; 40]), &not_a_number(&quoted));
}
