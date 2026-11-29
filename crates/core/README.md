# vigeo-core

Shared types and interfaces for [viGeo](https://github.com/AlexJVig/viGeo), a set of small Rust crates for
turning rasters into map tiles, ported in part from GDAL and PROJ.

This crate has no dependencies. It holds the three interfaces the other
crates meet at, a raster source, a projection and a tile sink, and the small
types they exchange:
pixel windows, bounding boxes, geotransforms with GDAL's conventions and
names, color tables and coordinate system descriptions.

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`. Some files are ported from other projects and start with
the original copyright notice. `THIRD-PARTY-NOTICES.md` lists those projects
with their license texts.
