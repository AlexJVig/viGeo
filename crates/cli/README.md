# vigeo

The command line program of [viGeo](https://github.com/AlexJVig/viGeo), a set of small Rust crates for turning
rasters into map tiles, ported in part from GDAL and PROJ.

So far it has two commands:

```sh
vigeo info <file>
vigeo tile <file> <output>
```

`info` prints a GeoTIFF's size, projection parameters, origin, pixel size,
corner coordinates and color table, in the layout of GDAL's `gdalinfo`.

`tile` cuts a GeoTIFF into PNG map tiles on the web map grid: the zoom that
keeps its full detail, and every zoom below it, each averaged from the one
above, down to the zoom at which the whole raster fits in one tile. An
output whose name ends in `.pmtiles` becomes one PMTiles file. Any other
output is a folder, filled as `<output>/<zoom>/<column>/<row>.png`.

While a PMTiles file is being written, its tiles wait in a scratch file
beside it, `<output>.scratch`, which grows as large as the output and is
removed at the end.

**The output is not certified for navigation.**

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`. Some files are ported from other projects and start with
the original copyright notice. `THIRD-PARTY-NOTICES.md` lists those projects
with their license texts.
