# vigeo-format-png

A small PNG writer in pure Rust. Part of [viGeo](https://github.com/AlexJVig/viGeo).

It writes one kind of PNG: 8 bits per channel with red, green, blue and
alpha, which is what a map tile with transparency needs. There is no reader.
The same pixels always give the same bytes.

The file layout, the CRC-32 and the row filters are written from the PNG
specification. One dependency: `miniz_oxide`, for the zlib compression.

```rust
let pixels = vec![255u8; 256 * 256 * 4];
let file = vigeo_format_png::encode_rgba8(256, 256, &pixels)?;
```

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`.
