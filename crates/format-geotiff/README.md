# vigeo-format-geotiff

A small GeoTIFF reader in pure Rust with windowed reads. Part of [viGeo](https://github.com/AlexJVig/viGeo).

It reads classic TIFF in strips or in tiles, with no compression or LZW, and
8-bit pixels: a palette, or red, green and blue. The georeferencing is a
pixel scale and a tiepoint, or a transformation matrix, which may turn the
raster, with GeoTIFF keys. The only projection it knows is Lambert Conformal
Conic with two standard parallels. Anything else, such as BigTIFF, another
compression or another projection, is refused with a message that says what
was found.

A window is read strip by strip, or tile by tile, into a buffer you own, so
a whole image is never held in memory.

The georeferencing and the color table are read the way GDAL 3.13.3 reads
them, in code ported from GDAL.

## How it fits

`GeoTiffReader` implements the `RasterSource` interface of `vigeo-core`. The
`vigeo` program reads FAA charts with it, and `vigeo-warp` reads from any
raster source. One dependency besides `vigeo-core`: `weezl`, for LZW.

## Status

The interfaces may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
Some files are ported from other projects and start with the original
copyright notice.
[`THIRD-PARTY-NOTICES.md`](https://github.com/AlexJVig/viGeo/blob/main/THIRD-PARTY-NOTICES.md)
lists those projects with their license texts.
