# vigeo-format-png

A small PNG writer in pure Rust. Part of [viGeo](https://github.com/AlexJVig/viGeo).

It takes an image of 8 bits per channel with red, green, blue and alpha, and
writes a PNG that decodes to exactly those pixels. An image of 256 colors or
fewer gets a palette, which suits a map tile of flat colors. Any other image
is written in full color, with alpha only if some pixel is not opaque. There
is no reader. The same pixels always give the same bytes.

The file layout, the CRC-32, the palette and the row filters are written from
the PNG specification. One dependency: `miniz_oxide`, for the zlib
compression.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pixels = vec![255u8; 256 * 256 * 4];
    let file = vigeo_format_png::encode_rgba8(256, 256, &pixels)?;
    std::fs::write("tile.png", file)?;
    Ok(())
}
```

The `vigeo` program uses it to encode its tiles.

## Status

The interfaces may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
