# vigeo-format-geotiff

A small GeoTIFF reader in pure Rust with windowed reads. Part of [viGeo](https://github.com/AlexJVig/viGeo).

It reads classic TIFF in strips or in tiles, with no compression or LZW, and
8-bit pixels: a palette, or red, green and blue. The georeferencing is a
pixel scale and a tiepoint, or a transformation matrix, which may turn the
raster, with GeoTIFF keys. The only projection it knows so far is Lambert
Conformal Conic. Anything else is refused with a message that says what was
found.

A window is read strip by strip, or tile by tile, into a buffer you own, so
a whole image is never held in memory.

The georeferencing and the color table are read the way GDAL 3.13.3 reads
them, in code ported from GDAL.

One dependency besides `vigeo-core`: `weezl`, for LZW.

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`. Some files are ported from other projects and start with
the original copyright notice. `THIRD-PARTY-NOTICES.md` lists those projects
with their license texts.
