# vigeo-format-pmtiles

A small PMTiles writer in pure Rust. Part of [viGeo](https://github.com/AlexJVig/viGeo).

[PMTiles](https://github.com/protomaps/PMTiles) is one file that holds a
whole set of map tiles, laid out so that a viewer can fetch single tiles
from it with byte range requests. This crate writes version 3 of the format.
There is no reader.

- Tiles are added in tile ID order and go straight to the output. Only a
  small record of each tile is kept in memory.
- The directory is split into leaf directories when it outgrows the root.
- The same tiles always give the same bytes.
- The writer is also a `TileSink`, the output interface of `vigeo-core`.

The layout is written from the PMTiles specification, and the gzip framing
of the directories and metadata from RFC 1952. One outside dependency:
`miniz_oxide`, for the deflate compression. Tile IDs come from `vigeo-tiles`.

```rust
use vigeo_core::Bounds;
use vigeo_format_pmtiles::{Description, PmTilesWriter, TileType};
use vigeo_tiles::TileCoord;

let description = Description {
    tile_type: TileType::Png,
    // West, south, east and north, in degrees. A box with its west greater
    // than its east crosses the 180 degree meridian.
    bounds: Bounds::new(-79.9, 35.5, -71.7, 40.3),
    metadata: vec![("name".to_string(), "My tiles".to_string())],
};
let file = std::io::BufWriter::new(std::fs::File::create("tiles.pmtiles")?);
let mut writer = PmTilesWriter::new(file, description)?;
writer.add_tile(TileCoord::new(0, 0, 0)?, &png_bytes)?;
writer.finish()?;
```

Tiles are stored as they are given and marked as not compressed any further,
which is right for PNG, JPEG, WebP and AVIF tiles. Identical tiles are each
stored in full.

A box that crosses the 180° meridian has its west greater than its east, as
GeoJSON writes it (RFC 7946, section 5.2). The header has room for a box in
order only, so for such a box it gets the whole width, from -180 to 180,
and the longitude in the middle of the box that crosses as its center. A
box in order is written as before.

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`.
