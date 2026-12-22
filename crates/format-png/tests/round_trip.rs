//! What this crate writes, read back by an independent PNG decoder.
//!
//! The `png` crate is used here only, as a check. It is not a dependency of
//! the library.

use vigeo_format_png::encode_rgba8;

/// What the decoder found in the file, and the pixels it gave back.
struct Decoded {
    width: u32,
    height: u32,
    /// The color type and bit depth of the file itself.
    color_type: png::ColorType,
    bit_depth: png::BitDepth,
    /// Red, green, blue and alpha, however the file stores them.
    pixels: Vec<u8>,
}

fn decode(file: &[u8]) -> Decoded {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
    // A palette comes back as the colors it stands for, with the alpha of
    // the transparency chunk where there is one.
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let (color_type, bit_depth) = {
        let info = reader.info();
        (info.color_type, info.bit_depth)
    };
    let mut buffer = vec![0u8; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut buffer).unwrap();
    // The data must end where the file says, and the end chunk must follow.
    reader.finish().unwrap();
    buffer.truncate(frame.buffer_size());
    let pixels = match frame.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[red, green, blue]| [red, green, blue, 255])
            .collect(),
        other => panic!("the decoder gave {other:?}"),
    };
    Decoded {
        width: frame.width,
        height: frame.height,
        color_type,
        bit_depth,
        pixels,
    }
}

/// Their encoder's size for the same pixels, for comparison.
fn their_size(width: u32, height: u32, pixels: &[u8]) -> usize {
    let mut file = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut file, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(pixels).unwrap();
    }
    file.len()
}

fn noise(count: usize, mut state: u64) -> Vec<u8> {
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect()
}

/// Flat areas with sharp edges and a transparent corner, like a chart tile.
fn chart_like(width: u32, height: u32) -> Vec<u8> {
    let colors = [
        [255, 255, 255, 255],
        [216, 232, 246, 255],
        [120, 60, 150, 255],
        [0, 0, 0, 255],
    ];
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if x + y < width / 3 {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let pick = ((x / 9) + (y / 5) * 3 + (x * y / 97)) % 4;
                pixels.extend_from_slice(&colors[pick as usize]);
            }
        }
    }
    pixels
}

/// Opaque pixels that go through `count` different colors, in turn, so that
/// every one of them is in the image.
fn opaque_colors(width: u32, height: u32, count: usize) -> Vec<u8> {
    (0..width as usize * height as usize)
        .flat_map(|i| {
            let color = i % count;
            [color as u8, (color >> 8) as u8, 9, 255]
        })
        .collect()
}

/// Pixels that go through a few colors, some of them clear and some of them
/// half clear, with the opaque ones in between.
fn some_clear_colors(width: u32, height: u32) -> Vec<u8> {
    let colors = [
        [10, 20, 30, 255],
        [0, 0, 0, 0],
        [200, 100, 50, 128],
        [10, 20, 30, 0],
        [60, 70, 80, 255],
        [200, 100, 50, 1],
        [200, 100, 50, 254],
    ];
    (0..width as usize * height as usize)
        .flat_map(|i| colors[(i / 3 + i / 17) % colors.len()])
        .collect()
}

/// The same pixels as `noise`, with every alpha made opaque.
fn opaque_noise(count: usize, state: u64) -> Vec<u8> {
    let mut pixels = noise(count * 4, state);
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel[3] = 255;
    }
    pixels
}

#[test]
fn images_come_back_unchanged() {
    use png::ColorType::{Indexed, Rgb, Rgba};
    let cases: Vec<(&str, u32, u32, Vec<u8>, png::ColorType)> = vec![
        ("one pixel", 1, 1, vec![1, 2, 3, 4], Indexed),
        ("one opaque pixel", 1, 1, vec![1, 2, 3, 255], Indexed),
        ("one color", 40, 30, [7, 8, 9, 255].repeat(40 * 30), Indexed),
        ("two colors", 40, 30, opaque_colors(40, 30, 2), Indexed),
        ("256 colors", 16, 16, opaque_colors(16, 16, 256), Indexed),
        ("257 colors", 17, 16, opaque_colors(17, 16, 257), Rgb),
        (
            "clear and half clear",
            50,
            20,
            some_clear_colors(50, 20),
            Indexed,
        ),
        ("full color, opaque", 64, 48, opaque_noise(64 * 48, 3), Rgb),
        ("full color with alpha", 64, 48, noise(64 * 48 * 4, 4), Rgba),
        ("wide", 301, 3, opaque_colors(301, 3, 300), Rgb),
        ("tall", 3, 301, opaque_colors(3, 301, 299), Rgb),
        ("wide palette", 37, 5, some_clear_colors(37, 5), Indexed),
        ("one row", 7, 1, noise(28, 1), Indexed),
        ("one column", 1, 9, noise(36, 2), Indexed),
        (
            "flat",
            256,
            256,
            [200, 100, 50, 255].repeat(256 * 256),
            Indexed,
        ),
        ("transparent", 256, 256, vec![0; 256 * 256 * 4], Indexed),
        ("chart-like", 256, 256, chart_like(256, 256), Indexed),
        (
            "gradient",
            100,
            30,
            (0..100 * 30 * 4).map(|i| (i / 7) as u8).collect(),
            Rgba,
        ),
    ];
    for (name, width, height, pixels, color_type) in cases {
        let file = encode_rgba8(width, height, &pixels).unwrap();
        let back = decode(&file);
        assert_eq!((back.width, back.height), (width, height), "{name}");
        assert_eq!(back.color_type, color_type, "{name}: the kind of file");
        assert_eq!(back.bit_depth, png::BitDepth::Eight, "{name}");
        assert!(back.pixels == pixels, "{name}: the pixels changed");
        println!(
            "{name}: {} bytes of pixels, ours {} bytes, the png crate's {} bytes",
            pixels.len(),
            file.len(),
            their_size(width, height, &pixels)
        );
    }
}

#[test]
fn a_palette_with_clear_colors_has_the_right_alphas() {
    // The decoder reads the transparency chunk by the palette's order, so
    // every alpha of the pixels, 0 and 1 and 128 and 254 and 255 among them,
    // must have come back to its own pixel.
    let pixels = some_clear_colors(50, 20);
    let file = encode_rgba8(50, 20, &pixels).unwrap();
    let back = decode(&file);
    assert_eq!(back.color_type, png::ColorType::Indexed);
    for (given, found) in pixels
        .as_chunks::<4>()
        .0
        .iter()
        .zip(back.pixels.as_chunks::<4>().0)
    {
        assert_eq!(given, found);
    }
}

#[test]
fn the_same_pixels_give_the_same_bytes() {
    // A palette, full color and full color with alpha.
    for pixels in [
        chart_like(256, 256),
        opaque_noise(256 * 256, 5),
        noise(256 * 256 * 4, 6),
    ] {
        let first = encode_rgba8(256, 256, &pixels).unwrap();
        let second = encode_rgba8(256, 256, &pixels).unwrap();
        assert!(first == second);
    }
}
