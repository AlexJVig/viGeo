//! What this crate writes, read back by an independent PNG decoder.
//!
//! The `png` crate is used here only, as a check. It is not a dependency of
//! the library.

use vigeo_format_png::encode_rgba8;

fn decode(file: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(file));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    pixels.truncate(info.buffer_size());
    (info.width, info.height, pixels)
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

#[test]
fn images_come_back_unchanged() {
    let cases: Vec<(&str, u32, u32, Vec<u8>)> = vec![
        ("one pixel", 1, 1, vec![1, 2, 3, 4]),
        ("one row", 7, 1, noise(28, 1)),
        ("one column", 1, 9, noise(36, 2)),
        ("noise", 64, 48, noise(64 * 48 * 4, 3)),
        ("flat", 256, 256, [200, 100, 50, 255].repeat(256 * 256)),
        ("transparent", 256, 256, vec![0; 256 * 256 * 4]),
        ("chart-like", 256, 256, chart_like(256, 256)),
        (
            "gradient",
            100,
            30,
            (0..100 * 30 * 4).map(|i| (i / 7) as u8).collect(),
        ),
    ];
    for (name, width, height, pixels) in cases {
        let file = encode_rgba8(width, height, &pixels).unwrap();
        let (w, h, back) = decode(&file);
        assert_eq!((w, h), (width, height), "{name}");
        assert!(back == pixels, "{name}: the pixels changed");
        println!(
            "{name}: {} bytes of pixels, ours {} bytes, the png crate's {} bytes",
            pixels.len(),
            file.len(),
            their_size(width, height, &pixels)
        );
    }
}

#[test]
fn the_same_pixels_give_the_same_bytes() {
    let pixels = chart_like(256, 256);
    let first = encode_rgba8(256, 256, &pixels).unwrap();
    let second = encode_rgba8(256, 256, &pixels).unwrap();
    assert!(first == second);
}
