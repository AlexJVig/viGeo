# vigeo-core

Shared types and interfaces for [viGeo](https://github.com/AlexJVig/viGeo), a set of small Rust crates for
turning rasters into map tiles, ported in part from GDAL and PROJ.

This crate has no dependencies. It holds the three interfaces the other
crates meet at, a raster source (`RasterSource`), a projection (`Projection`)
and a tile sink (`TileSink`), and the small types they exchange:
pixel windows, bounding boxes, geotransforms with GDAL's conventions and
names, color tables and coordinate system descriptions.

## How it fits

`vigeo-format-geotiff` implements `RasterSource`, `vigeo-proj` implements
`Projection`, and the writer of `vigeo-format-pmtiles` implements `TileSink`.
`vigeo-warp` works through `RasterSource` and `Projection`, and the `vigeo`
program through all three, so another format or projection can take the place
of one of these crates.

## Status

The interfaces may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
Some files are ported from other projects and start with the original
copyright notice.
[`THIRD-PARTY-NOTICES.md`](https://github.com/AlexJVig/viGeo/blob/main/THIRD-PARTY-NOTICES.md)
lists those projects with their license texts.
