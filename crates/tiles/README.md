# vigeo-tiles

The web map tile grid in pure Rust. Part of [viGeo](https://github.com/AlexJVig/viGeo).

- Tile addresses: zoom, column and row, with rows counted from the north,
  and a tile's parent one zoom out.
- Grid arithmetic: the pixel size at a zoom, a tile's bounds, the tile at a
  position, and the block of tiles that covers a box. The block is chosen by
  the same rule GDAL's `gdal raster tile` uses.
- The zoom that keeps a raster's full detail, and the zoom at which a box
  fits in one tile, where a set of zoom levels can stop.
- PMTiles tile IDs.

No dependency besides `vigeo-core`.

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`. Some files are ported from other projects and start with
the original copyright notice. `THIRD-PARTY-NOTICES.md` lists those projects
with their license texts.
