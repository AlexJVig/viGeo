# vigeo

The command line program of [viGeo](https://github.com/AlexJVig/viGeo), a set of small Rust crates for turning
rasters into map tiles, ported in part from GDAL and PROJ.

So far it has three commands:

```sh
vigeo info <file>
vigeo tile <file>... <output> [--tile-size <pixels>] [--threads <number>]
                              [--description <text>] [--attribution <text>]
vigeo charts
```

`info` prints a GeoTIFF's size, projection parameters, origin, pixel size,
corner coordinates and color table or colors, in the layout of GDAL's
`gdalinfo`. For
an FAA chart that `vigeo-faa-charts` knows, it also prints the chart's crop
boundary.

`tile` cuts a GeoTIFF into PNG map tiles on the web map grid: the zoom that
keeps its full detail, and every zoom below it, each averaged from the one
above, down to the zoom at which the whole raster fits in one tile. An
output whose name ends in `.pmtiles` becomes one PMTiles file. Any other
output is a folder, filled as `<output>/<zoom>/<column>/<row>.png`.

An FAA chart that `vigeo-faa-charts` knows by its file's name, such as
`Washington SEC.tif`, is cropped to its main body: the legend, the margins
and any inset map are left out, and the tiles are transparent there. Any
other file is tiled whole.

Several files of one scale are merged into one set of tiles. Each is
reprojected and cropped by itself. Where they overlap, a pixel comes from
one of them, with nothing mixed: the file named later lies over the one
named earlier. Files whose full detail is at different zooms are refused.

A PMTiles file's metadata holds the name of the chart, or the names of
several with commas between them. `--description` and `--attribution` add
a text each, under those two keys, which map viewers show. A folder of
tiles has no metadata, so the two are refused for one.

While a PMTiles file is being written, its tiles wait in a scratch file
beside it, `<output>.scratch`, which grows as large as the output and is
removed at the end.

`tile` works with one thread for every core, and no more than 16 unless
`--threads` asks for more. Each thread holds about 12 MB, and the six
charts of the sample set stay under 256 MB, as do two sectionals merged. The output is the same bytes whatever the number of
threads. The last line it prints says how long it took and how much memory
it held at most, by its own count.

`charts` lists the FAA charts that `vigeo-faa-charts` knows where to fetch,
one to a line, with tabs between four parts: a short name, the chart file's
name, the name of the FAA's zip file without its ending, and the address at
which the FAA's lookup service gives the chart's edition in effect. The
scripts of viGeo's chart cycle read it.

**The output is not certified for navigation.**

## Status

Early work. This is version 0.0.x, and the interfaces will change.

## License

MIT. See `LICENSE`. Some files are ported from other projects and start with
the original copyright notice. `THIRD-PARTY-NOTICES.md` lists those projects
with their license texts.
