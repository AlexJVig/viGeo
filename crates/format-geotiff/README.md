# vigeo-format-geotiff

A small GeoTIFF reader in pure Rust with windowed reads. Part of [viGeo](https://github.com/AlexJVig/viGeo).

It reads classic TIFF. A pixel is an 8-bit palette index, or red, green and
blue of 8 bits each, in strips or in tiles, with no compression or LZW and no
predictor. Or a pixel is one 32-bit float, in tiles with LZW and the
floating-point predictor. The georeferencing is a pixel scale and a tiepoint,
or a transformation matrix, which may turn the raster, with GeoTIFF keys. The
coordinate system is Lambert Conformal Conic with two standard parallels, or
longitude and latitude with no projection. Only the file's first image is
read. Anything else, such as BigTIFF, another compression or another
projection, is refused with a message that says what was found.

A window is read strip by strip, or tile by tile, into a buffer you own, so
a whole image is never held in memory.

The length of a row and the size of a tile come from the file's header, and
so does the number of values of each tag. The reader has only the file's word
for them. A read holds a row or a tile against the stored data first. Where
the data cannot fill it, the read gives `Error::Malformed`, and takes no
memory for the row or the tile. The memory for decoded LZW data is taken as
the data fills it, and an open reads of each tag only the values that it
uses.

That is the reader since version 0.1.2. Version 0.1.0 does none of it:
there, such a read can panic, or take as much memory as the header names.
Version 0.1.1 has the first part only. For LZW data that could fill a tile
and decodes to less, it still takes the tile's whole size, and at open it
reads every value that a tag names.

USGS 3DEP elevation files of 1 arc-second use the 32-bit float form. Each
sample comes back with every bit kept, and `no_data_value()` gives the file's
"no data" value.
[`docs/elevation.md`](https://github.com/AlexJVig/viGeo/blob/main/docs/elevation.md)
says how to read such a file and what was checked.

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
