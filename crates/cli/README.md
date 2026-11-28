# vigeo

The command line program of [viGeo](https://github.com/AlexJVig/viGeo), a set of small Rust crates for turning
rasters into map tiles, ported in part from GDAL and PROJ.

So far it has one command:

```sh
vigeo info <file>
```

It prints a GeoTIFF's size, projection parameters, origin, pixel size, corner
coordinates and color table, in the layout of GDAL's `gdalinfo`. Tiling is
being built.

**The output is not certified for navigation.**

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`. Some files are ported from other projects and start with
the original copyright notice. `THIRD-PARTY-NOTICES.md` lists those projects
with their license texts.
