# vigeo

`vigeo` turns FAA aeronautical charts, which are GeoTIFF files, into map tiles in one PMTiles file.
It is the program of [viGeo](https://github.com/AlexJVig/viGeo), a set of small Rust crates, ported in part from GDAL and PROJ.
The output is not certified for navigation.

## Install

You need Rust 1.100 or newer, and a linker, which a C compiler brings. The
[README of the viGeo repo](https://github.com/AlexJVig/viGeo/blob/main/README.md)
says how to get both. Then run:

```sh
cargo install vigeo --locked
```

Cargo builds the program from source. `--locked` builds it with the versions
of its dependencies that viGeo was tested with. `vigeo --version` checks the
install.

## Example

This fetches the FAA's zip file of the Washington sectional, edition 99, which
the viGeo repo keeps unaltered as a release file. It unpacks the zip and tiles
the chart. It needs `curl` and `unzip`, and about 270 MB of disk.

```sh
curl -fLO https://github.com/AlexJVig/viGeo/releases/download/sample-chart-washington-99/Washington.zip
unzip Washington.zip -d Washington
vigeo tile "Washington/Washington SEC.tif" washington.pmtiles
```

`washington.pmtiles` has 148,954,035 bytes. Its SHA-256 is
`9bb644fe9a448f29ea00f76603fa91bc26bd4f554c64c68127ae9df03c10662a` on every
system that was tried.

The [README of the viGeo repo](https://github.com/AlexJVig/viGeo/blob/main/README.md)
has the rest: the systems that were tried, speed and memory, and how the tiles
are checked against GDAL.

## Commands

```sh
vigeo info <file>
vigeo tile <file>... <output> [--tile-size <pixels>] [--threads <number>]
                              [--description <text>] [--attribution <text>]
vigeo charts
vigeo --help
vigeo --version
```

`info` prints a GeoTIFF's size, projection parameters, origin, pixel size,
corner coordinates and color table or colors, in the layout of GDAL's
`gdalinfo`. For an FAA chart that `vigeo-faa-charts` knows, it also prints the
chart's crop boundary.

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
`--threads` asks for more. Each thread holds about 12 MB. The seven charts of
viGeo's test set stay under 256 MB, as do two sectionals merged, by the
program's own count. The output is the same bytes whatever the number of
threads. The last line `tile` prints says how long it took and how much
memory it held at most.

`charts` lists the FAA charts that `vigeo-faa-charts` knows where to fetch,
one to a line, with tabs between four parts: a short name, the chart file's
name, the name of the FAA's zip file without its ending, and the address at
which the FAA's lookup service gives the chart's edition in effect.

## Status

The commands and their options may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
Some files are ported from other projects and start with the original
copyright notice.
[`THIRD-PARTY-NOTICES.md`](https://github.com/AlexJVig/viGeo/blob/main/THIRD-PARTY-NOTICES.md)
lists those projects with their license texts.
