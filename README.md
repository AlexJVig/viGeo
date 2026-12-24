# viGeo

viGeo is a command-line program that turns the FAA's aeronautical charts into
map tiles. The FAA publishes a chart as a GeoTIFF file: a large image that also
says where on Earth each pixel lies. viGeo takes the chart's main body (the
printed map, without the legend, tables and margins), redraws it on the grid
that most web maps use (Web Mercator), and cuts it into PNG tiles from full
detail down to the zoom at which the whole chart fits in one tile. A zoom is a
level of detail: the higher the number, the finer the tiles. The tiles go into
one [PMTiles](https://docs.protomaps.com/pmtiles/) file, which a web map reads a
few bytes at a time. It works on sectionals (the FAA's visual flight charts,
each of a region), terminal area charts (the same, at twice the scale, around a
large airport) and IFR enroute charts.

viGeo is written in Rust. viGeo and the crates it uses have no C code. It uses
every core of a machine, up to 8 with its default tiles of 512 pixels and up to
16 with smaller tiles. It is ported in part from GDAL and PROJ, the
open-source libraries that much map software uses to read geographic files and
to convert positions between projections. The program uses three crates from
outside: `weezl` decodes LZW, and `miniz_oxide`, which depends on `adler2`,
compresses PNG tile data and PMTiles directories and metadata. The rest is our
own code, split into small crates that each do one job and can be used on their
own.

**The output is not certified for navigation.**

## Install

To try viGeo with nothing installed, use the tiling page at
<https://alexjvig.github.io/viGeo/browser/>. It runs the program in your
browser, on one thread, so it is slow: [Platforms](#platforms) gives its times.

To install the program, you need Rust 1.100 or newer, and a linker.

**Rust.** Install rustup from <https://rustup.rs> and open a new shell. rustup's
standard installation is enough: it installs Rust together with cargo, the tool
that builds and installs Rust programs. `rustc --version` shows your version,
for example `rustc 1.100.1 (20ddd0171 2026-11-25)`. A fresh rustup installation
is new enough. If your Rust is older, update it:

```sh
rustup update stable
```

That works only for a Rust that rustup installed. A Rust from your system's
package manager is updated by that manager, or replaced by rustup's.

**A linker.** Rust needs a linker, and a C compiler brings one.
[Rust's book](https://doc.rust-lang.org/book/ch01-01-installation.html) says to
install a C compiler if you get linker errors: on macOS run
`xcode-select --install`, and on Ubuntu install the `build-essential` package.
viGeo and the crates it uses have no C code. The C compiler is wanted for its
linker only. This was not tried on a machine without a C compiler.

Then install viGeo:

<!-- readme-block:install -->
```sh
cargo install vigeo --locked
```
<!-- /readme-block:install -->

`--locked` makes cargo build with the versions of the three outside crates
that viGeo was tested with. Cargo builds the program from source on your
machine and puts it in `~/.cargo/bin`, which rustup puts on your path. On a Mac
with eight cores the build took about half a minute, with the crates already on
the disk. Other machines were not timed. The install ended well if cargo's last
line begins with ``Installed package `vigeo v0.1.0`` and ends with
``(executable `vigeo`)``.

Check the install with `vigeo --version`. It prints `vigeo 0.1.0`. If the shell
does not find `vigeo`, open a new shell, or add `~/.cargo/bin` to your path. If
cargo says that a package needs a newer Rust, run `rustup update stable` and
install again.

viGeo was tried on macOS on Arm, on Linux on x86-64 and on Linux on Arm. It was
not tried on macOS on Intel. On Windows it was built and installed once, and no
chart was tiled there. [Platforms](#platforms) has the rest.

## Tile a chart

This fetches the FAA's own zip file of the Washington sectional, edition 99
(kept unaltered as a release file of this repo), unpacks it and tiles it. Run it
in a new folder. It needs `curl` and `unzip`, and about 270 MB of disk: the zip,
the chart in it and the tile file are 58.2 MB, 60.0 MB and 148.9 MB. (`curl -fLO`
follows GitHub's redirect, fails on an HTTP error and keeps the file's name.)

<!-- readme-block:tile -->
```sh
curl -fLO https://github.com/AlexJVig/viGeo/releases/download/sample-chart-washington-99/Washington.zip
unzip Washington.zip -d Washington
vigeo tile "Washington/Washington SEC.tif" washington.pmtiles
```
<!-- /readme-block:tile -->

If `washington.pmtiles` exists already, the program stops and names the file.
Delete the file, or choose another name:

```
vigeo: Washington/Washington SEC.tif: the file washington.pmtiles exists: choose a new name or remove it first
```

The program prints `cropped to the boundary of the chart Washington SEC`, a
line with the chart file's size, a line for each zoom from the highest down, and
last a line like this one, as a Mac with eight cores printed it:

```
zooms 5 to 11, 512-pixel tiles: 1827 written, 59 empty and skipped, 148.9 MB, 7.8 s on 8 threads, 190.7 MB of memory at most
```

On your machine the zooms (5 to 11), the tile counts (1827 written, 59 empty
and skipped) and the size (148.9 MB) are the same. The seconds, the threads and
the memory depend on the machine. The program works on one thread for each core,
up to 8 with tiles of 512 pixels. That line is the fastest of three runs. With
one thread the fastest of three took 32.6 seconds and held 40.6 MB. Other work
kept the Mac busy during all six.
[Speed and memory](#speed-and-memory) has the memory, and times for other work.

Until December 2026 the tiles were 256 pixels square, and every tile was
written in full color with alpha. This README calls that the earlier form.
In the present form `washington.pmtiles` has 148,954,035 bytes, and the
SHA-256 below. The same bytes were made on the Mac, on GitHub's machines with
Linux on x86-64, Linux on Arm and macOS on Arm, and by the browser's build in
Node. They are expected on every system ([Platforms](#platforms)):

<!-- readme-block:sha256 -->
```
9bb644fe9a448f29ea00f76603fa91bc26bd4f554c64c68127ae9df03c10662a  washington.pmtiles
```
<!-- /readme-block:sha256 -->

Print yours with `sha256sum washington.pmtiles` on Linux, and with
`shasum -a 256 washington.pmtiles` on macOS. If it differs, check the zip
first. It has 58,204,602 bytes, and GitHub lists this SHA-256 for it:
`ce01f9348363e33976dbf63f00524ee3d0211a5db54c10ee61ab2ff3bb395b53`. If your zip
differs, fetch it again. If your zip is right and the tile file still differs,
that is a fault in viGeo or in your build: please report it at
<https://github.com/AlexJVig/viGeo/issues>.

### How big the tile file is

The tiles are 512 pixels square by default, and each tile is written as the
smallest PNG that keeps every pixel. That made the files smaller, and it did
not change one pixel. Sizes in MB are millions of bytes, and in GB billions.

| | Earlier | Now |
|---|---|---|
| The Washington sectional's PMTiles file | 243.7 MB (243,696,947 bytes) | 148.9 MB (148,954,035 bytes) |
| The seven sample charts, their tiles | 1,269.5 MB | 784.2 MB |
| The 56 charts of the cycle, their tiles | 15.38 GB | 9.51 GB |

The last two rows count the PNG bytes of the tiles. They leave out the
directories and the metadata of the PMTiles files, which are small. The seven
charts and the 56 were tiled on the Mac, with the earlier program and with the
program now. The sets on the releases page were made in the earlier form, and
hold files of that form. A set in the new form is still to be made: it is
expected to total about 9.5 GB, and its largest file, Great Falls, to have about
331 MB where the earlier form's largest has 506 MB.

**What made the difference** is the way a tile is written, not the tile size. A
tile of 256 colors or fewer is written with a palette, at 8 bits a pixel, with
no filter. Any other tile is written in full color, without the alpha when every
pixel is opaque, and the program tries two ways of compressing it, with a filter
and with none, and keeps the smaller. In the earlier form every tile was written
in full color with alpha. The tile size alone moves the size by 0.2 percent: the
seven charts' tiles, written the earlier way, are 1,269.5 MB in tiles of 256
pixels and 1,271.8 MB in tiles of 512.

**No pixel changed.** The 56 charts were tiled with both programs and held
against each other, tile by tile and pixel by pixel: 109,703 tiles of 512
pixels, 28,757,983,232 pixels, and none differs. The tiles of 512 pixels are
also the tiles of 256 pixels regrouped: a tile of 512 at one zoom is the four
tiles of 256 at the next zoom, laid two by two
([docs/comparison.md](docs/comparison.md), check 11). Zoom 11 of a
512-pixel set shows what zoom 12 of a 256-pixel set showed, so a sectional's
highest zoom is now 11. [docs/zoom-levels.md](docs/zoom-levels.md) has the size
of each zoom.

### Another chart

The sample is one fixed edition, dated 10/29/2026. The FAA reissues every chart
every 56 days, so for a chart in effect, go to the FAA. Its page for VFR charts
is <https://www.faa.gov/air_traffic/flight_info/aeronav/digital_products/vfr/>,
and each zip file there holds the chart as a `.tif` file. The FAA's lookup
service, which needs no credentials, gives the address of the zip file of the
edition in effect. `vigeo charts` lists the charts that viGeo knows, one to a
line, with tabs between six parts: a short name, the chart file's name, the zip
file's name, the address that asks the lookup service for the edition in effect,
the kind of chart (`sectional`, `terminal-area` or `enroute-low`) and the
address that asks for the next edition. This is the line for Washington, with
the tabs shown as spaces:

```
washington  Washington SEC.tif  Washington  https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=current&format=tiff  sectional  https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=next&format=tiff
```

Send a request to the first of the two addresses, with the header
`Accept: application/json`:

```sh
curl -s -H 'Accept: application/json' 'https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=current&format=tiff'
```

The answer, trimmed, for the edition in effect when this was written:

```
{"status":{"code":200,"message":"OK"},"edition":[{ ... "editionDate":"10/29/2026","editionNumber":99,"product":{ ... "url":"https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Washington.zip"}}]}
```

`product.url` is the address of the zip file. Fetch it with `curl -fLO`, unpack
it, and tile the `.tif` file as above. A newer edition has another number, date
and address. If the answer lists more than one zip file (an IFR enroute chart's
does: it lists the whole series), take the entry whose `product.url` ends in the
zip file's name, the third part of the line, and `.zip`
([docs/chart-cycle.md](docs/chart-cycle.md) has more on the service).

### More on the command

`vigeo --help` prints the whole command, with what each part does:

```
vigeo tile <file>... <output> [--tile-size <pixels>] [--threads <number>]
           [--description <text>] [--attribution <text>]
           [--max-zoom <zoom>]
```

- **Keep the FAA's file name.** viGeo finds a chart's crop boundary by the
  file's name without its ending. So `Washington SEC.tif` is the chart
  `Washington SEC`. Capital and small letters from A to Z count as the same. A
  chart file with a name that viGeo does not know is tiled whole, legend and
  margins included, and the program says so: "no boundary is known for a file
  named ...: the whole raster is tiled". Only a chart's main body is
  georeferenced, so the tiles then show the legend and the margins at
  positions where they do not belong.
- **A new edition may have a new sheet.** The sheet is the whole chart file as
  the FAA issues it: its size in pixels and the places of its four corners. The
  boundaries were measured on one edition's sheet of each chart. If your file
  has another size, or a corner more than 0.00001 degrees from where it was,
  the program prints a notice and crops all the same. It reads like this (the
  numbers are from a test with the wrong file):

  ```
  <file> is not the sheet that the boundary of the chart <chart> was measured on: it is 17885 by 12377 pixels, and that sheet was 16708 by 12341; its farthest corner lies 3.991966 of a degree from where it lay on that sheet. The crop may be wrong for this edition
  ```

  If you see it, look at the edges of the tiles. A legend or margin that shows,
  or chart that is cut away, means that the crop is wrong. Please report it,
  with the chart's name and edition, at
  <https://github.com/AlexJVig/viGeo/issues>
  ([docs/comparison.md](docs/comparison.md), check 8).
- **`vigeo info <file>`** prints a GeoTIFF's size, georeferencing, and color
  table or "no data" value, and for a chart that viGeo knows, its crop
  boundary.
- **Elevation files** (USGS 3DEP, 1 arc-second) are read by the reader crate,
  `vigeo-format-geotiff`, and are not tiled
  ([docs/elevation.md](docs/elevation.md)).
- **`--threads <number>`** sets the number of threads. The file has the same
  bytes whatever the number. By itself the program takes one thread for each
  core, but no more than 16 with tiles of 256 pixels, 8 with 512, and half as
  many for each doubling after that. A thread holds about 11 MB with tiles of
  256 pixels and about 21 MB with 512. A number above that can take the program
  over its memory budget ([Speed and memory](#speed-and-memory)).
- **`--tile-size <pixels>`** sets the tile size. The tiles are 512 by 512 pixels
  unless you ask for another size, and only 512 is compared with GDAL. Tiles of
  256 pixels are the same pixels regrouped, and a test holds them to that.
- **A folder of PNG files** comes out when the output's name does not end in
  `.pmtiles`: `<output>/<zoom>/<column>/<row>.png`. The folder must be new or
  empty. A `.pmtiles` file that exists is not overwritten.
- **Several charts** are merged into one set of tiles when you name them
  all: `vigeo tile <chart> <chart> both.pmtiles`. Each chart is reprojected and
  cropped by itself. Where two overlap, each pixel comes from the chart named
  later, and nothing is mixed. A chart that crosses the 180° meridian is not
  merged ([docs/neighbors.md](docs/neighbors.md)).
- **Charts of different scales**, such as a sectional and a terminal area
  chart, have their full detail at different zooms. They are merged only up to
  the lowest of those zooms, which `--max-zoom` must give. They are joined at
  the highest of the zooms, where each pixel of a chart of coarser scale counts
  as 2 by 2 pixels, or 4 by 4, and the zooms are averaged from that. No tile of
  repeated pixels is written. Without `--max-zoom`, or with a higher one, the
  run is refused.
- **`--description <text>` and `--attribution <text>`** put texts into a
  PMTiles file's metadata. Without them the file holds the chart's name only.
- **`--max-zoom <zoom>`** sets the highest zoom that is written. The zooms
  above it are made all the same, because each zoom is averaged from the one
  above it, but their tiles are not written. The tiles that are written are the
  same bytes as without the option. The zoom must be one of the run's: at least
  its lowest zoom, and at most its full-detail zoom, or the lowest full-detail
  zoom of charts of different scales. The chart cycle makes a region's
  overview file with it ([docs/regions.md](docs/regions.md)).

## Look at the tiles

**What you should see.** The chart of the area around Washington, D.C., from
79°W to about 71.7°W and from 36°N to about 40.3°N. Washington National Airport
is at 38.85°N, 77.04°W. The file has the zooms 5 to 11. Outside the chart's body
the tiles are transparent, and a tile with nothing in it is not written. The
program has no command that reads a PMTiles file's header. The last line of
`vigeo tile` names the zooms, and `vigeo info <chart file>` prints where the
chart's file lies and its crop limits. Other charts have other zooms: 7 to 12
for the terminal area chart, and 4 to 10 for the Point Barrow sectional
([docs/sample-set.md](docs/sample-set.md)). With `--tile-size 256` each highest
zoom is one more.

**The public page** at <https://alexjvig.github.io/viGeo/> shows the Washington
sectional of edition 99 twice, side by side: viGeo's tile file on the left, and
GDAL's reference tiles on the right. It shows this repo's own copy of that chart
and cannot open your file. It shows what a right result looks like. It loads its
two map libraries from unpkg, so your browser contacts unpkg too. The tiling
page at <https://alexjvig.github.io/viGeo/browser/> runs the program in your
browser. You pick a chart file, and it makes the PMTiles file in your browser's
storage for the page, from which you can save it. The chart is read a piece at a
time and is not sent anywhere. The tiling page loads no library.

**Your own file in the PMTiles project's viewer:** drop it on
<https://pmtiles.io>. An earlier tile file of the Washington sectional showed
there when it was dropped on a page with no map position in its address. With a
map position left in the address, the page came up empty at first
([CHANGELOG.md](CHANGELOG.md), M6). This was not tried again with the file of
this release.

**Your own file in the viewer of this repo.** `viewer/index.html` shows a PMTiles
file or a folder of tiles from your own disk. It needs a web server that answers
byte range requests, because a PMTiles file is read a few bytes at a time, and
an internet connection, because it loads two map libraries from unpkg. In the
folder where you made `washington.pmtiles`:

```sh
git clone https://github.com/AlexJVig/viGeo
cd viGeo
mkdir out
cp ../washington.pmtiles out/
ruby -run -e httpd . -p 8000
```

Then open <http://localhost:8000/viewer/?pmtiles=../out/washington.pmtiles>.
Press Ctrl-C in the shell to stop the server. The viewer opens at Washington
National Airport and draws airport markers and lines of latitude and longitude
for the sample chart: for another chart, move the map. The comment at the top of
`viewer/index.html` lists its other settings.

Ruby's server is the one that was tried: it answers a request for a part of a
file with status 206, as the viewer needs. Python's `http.server` sends the whole
file with status 200, so it cannot be used. macOS has Ruby (2.6.10 on the Mac it
was tried on), and a Linux machine may not. Ruby 3.0 and newer leave out the
`webrick` server that this command uses: `gem install webrick` should add it
(not tried).

## Use the tiles in a map of your own

[`site/index.html`](site/index.html) is a whole working example: a page with
MapLibre GL JS and pmtiles.js that reads viGeo's file. A few facts that it
relies on:

- The host must answer byte range requests with status 206. A server that does
  not gives the whole file for each request, and `site/index.html` stops with an
  error.
- The tiles are PNG files of 512 by 512 pixels, on the web map grid, unless you
  made them with `--tile-size`. A PMTiles file does not say how large its tiles
  are, so tell the map library. MapLibre GL JS assumes 512 for a raster source
  that does not state its tile size, which is right for the default. It draws
  tiles of 256 pixels at double size, because it takes each for 512: for those,
  state `tileSize: 256`. `site/index.html` and `viewer/index.html` state 512.
- A folder output has the layout `<zoom>/<column>/<row>.png`, with rows counted
  from the north. Most map libraries call that layout XYZ, and `{z}/{x}/{y}.png`
  is its address pattern. A folder has no header: give the library the lowest
  and highest zoom yourself.
- Positions are on WGS 84. The FAA's charts are on NAD83, and viGeo takes
  NAD83 and WGS 84 as the same position, with no datum shift. GDAL as shipped
  shifts positions by up to 0.9 m where it has a datum grid for a state
  ([docs/comparison.md](docs/comparison.md), "GDAL as shipped").

## The FAA's charts

The FAA's charting FAQ, as the Internet Archive has it from 12/31/2025, said
that its digital products are in the public domain, that no release or credit
is needed to use them, and that tailored versions are to keep all notations and
symbology of the originals. The page is no longer on the FAA's site.

A chart file shows the whole printed sheet. viGeo crops a chart that it knows to
its main body, so the tiles leave out the legend, the tables and the notes and
scales in the margins, any inset map, and the parts of labels that hang over
the border line. Inside the boundary nothing is drawn over and nothing is left
out. At full detail each tile pixel has the color of one chart pixel (nearest
neighbor resampling), and each lower zoom is the average of the zoom above it.
[docs/cropping.md](docs/cropping.md) has pictures and says how each boundary is
measured. The full sheet is the FAA's zip file, and the address of the chart's
zip file is in each tile file of the chart cycle and in the manifest. A tile
file that you make yourself says nothing of this unless you give
`--description` and `--attribution`.

## Ready-made tiles

A GitHub workflow of this repo, the chart cycle, makes tiles of every FAA chart
that viGeo has a boundary for, and publishes them. This version of viGeo has a
boundary for 125 charts: `vigeo charts` lists them. The workflow asks the FAA
for each chart's edition in effect, tiles the chart, compares the tiles with
GDAL's, and publishes a set only if every chart passes.

A set is one release of this repo with a tag that starts with `charts-` and
holds the date of the edition, such as `charts-2026-10-29`. A number after the
date, as in `charts-2026-10-29-5`, is a later set of the same cycle, made again
because a chart was added or viGeo changed. Take the newest: the latest date,
and for one date the highest number. The release holds one PMTiles file for each
chart, up to 506 MB each, and a `manifest.json` that gives each file's size and
SHA-256, the FAA file it was made from and the result of its comparison. The
sets made so far are in the earlier form, with tiles of 256 pixels. A set
in the new form will have tiles of 512 pixels, and smaller files: see
[How big the tile file is](#how-big-the-tile-file-is). Find the sets on the
[releases page](https://github.com/AlexJVig/viGeo/releases).
These releases are tile sets, not releases of the program.

A set made by this version of viGeo also holds one more file for each region.
A region is a set of charts that are shown as one map, and there are two:
`lower-48`, the 37 sectionals of the lower 48 states, and
`lower-48-enroute-low`, the 37 IFR enroute low charts of the same states. A
region's file, `lower-48-overview.pmtiles` or
`lower-48-enroute-low-overview.pmtiles`, holds its 37 charts merged, at the
zooms 2 to 7 only, for the view of the whole country. From zoom 8 up a reader
draws the charts' own files over one another, in the order that the manifest's
`regions` list gives. [docs/regions.md](docs/regions.md) says how to put the
parts together, what the line between two charts looks like, and where the low
charts leave thin gaps between their sheets.

Each tile file says in its metadata which chart and edition it is, that it is
not for navigation, what of the sheet is left out, and where the FAA's full
sheet is. The files are for download and for apps. GitHub's file server answers
requests for a part of a file, but it sends no `Access-Control-Allow-Origin`
header, which a web page on another site needs before it may read from a server.
So a web page cannot read a release file in place: download the file and host it
yourself, on a server that answers byte range requests
([docs/release.md](docs/release.md) says what was measured).
[docs/chart-cycle.md](docs/chart-cycle.md) has the whole of the cycle.

## Compared with GDAL

Every change to viGeo is checked against GDAL on the seven charts of the sample
set, and on two pairs of them merged: the Washington and New York sectionals,
and the Washington sectional with the Baltimore-Washington terminal area chart,
which is of another scale. That makes nine comparisons. The ninth is new, and
has run on a Mac only.
Both programs cut tiles from the same chart file, and the checks compare the
positions, the set of tiles and every pixel. viGeo's tiles are read back out of
the PMTiles file by an independent reader, the `pmtiles` crate. These are the
results, with each chart cropped to its body and the tiles of 512 pixels: both
sides hold the same tiles for every chart. The farthest position from GDAL's is
3.1e-10 of a chart pixel, and no pixel at full detail differs. Below full detail
0.2 to 1.2 percent of the pixels differ, by at most 3 of 255.
[docs/sample-set.md](docs/sample-set.md) has the numbers for each chart. The two
sectionals merged are compared with GDAL's own merging of them: the same 3,907
tiles, and not one of 749,469,696 pixels at full detail differs
([docs/neighbors.md](docs/neighbors.md)).

**The thresholds.** Positions must agree with GDAL's within a millionth of a
chart pixel. At full detail no pixel may differ, but for a proved tie: a pixel
whose center lies within a millionth of a chart pixel of the line between two
chart pixels, where both programs give the color of one of the two. At most 8
pixels of a chart may be ties. Below full detail, a value may lie above GDAL's by at
most one for each zoom below the highest, never below it, and no alpha value may
differ. [docs/comparison.md](docs/comparison.md) has the setup and the reasons.

**What "GDAL" means here.** It is GDAL 3.13.3 with PROJ 9.8.1, from the
container image `ghcr.io/osgeo/gdal:alpine-small-3.13.3`, set to do what viGeo
does: exact positions, nearest neighbor resampling at full detail and averaging
below it, no datum shift, the same crop and the same tile size. It is not GDAL
with its default settings, which accept an error of up to an eighth of a pixel
in positions. With GDAL's own positions and datum handling and nearest neighbor
resampling, 0.38 percent of the pixels of the uncropped Washington sectional at
full detail (zoom 12 then, with tiles of 256 pixels) differed from viGeo's
([docs/comparison.md](docs/comparison.md), "How GDAL is set up").

To run the comparison yourself, clone the repo with
`git clone https://github.com/AlexJVig/viGeo`, and in the clone run
`scripts/fetch-sample.sh washington` and `scripts/compare.sh washington`. That
needs cargo, Docker, curl and unzip. Docker fetches GDAL's image at the first
run. On a Mac with eight cores that other work kept busy, the scripts took 3 min
16 s for Washington, and 1 min 26 s to 4 min 5 s for each of the seven charts.

## Speed and memory

The memory budget is 256 MB for a sectional, by the program's own count, on any
machine. The program counts every request it makes for memory, and its last
line gives the most it held. A thread holds about 11 MB with tiles of 256 pixels
and about 21 MB with tiles of 512. So by itself the program takes at most 16
threads with tiles of 256 pixels, and 8 with 512, the default: half as many for
each doubling of the tile size. Over the seven sample charts, on 8 threads, the
most held was 168.9 to 195.4 MB, and 198.6 MB for the two sectionals merged. A
test requires each comparison run to stay under the budget. The 37 sectionals
of the lower 48 states, merged, held 222.1 MB
([docs/regions.md](docs/regions.md)).

The budget is promised for tiles of 256 and of 512 pixels only. With `--threads`
above what the program takes by itself it does not hold: the Washington
sectional held 335.4 MB on 16 threads with tiles of 512. Larger tiles hold more:
315.9 MB with tiles of 1,024 pixels on 4 threads, and 702.6 MB with tiles of
2,048 on 2 threads (453.2 MB on 1). With one thread and tiles of 512 it held
40.6 MB.

`scripts/benchmark.sh` times viGeo against GDAL on the Washington sectional,
with both inside GDAL's container so that they share the machine. GDAL cuts
the same tiles as viGeo: 512 pixels, at the same zooms. For the whole sheet,
cut into a folder of tiles, on a Mac with eight cores:

| | All cores | One thread | Memory, all cores | Memory, one thread |
|---|---|---|---|---|
| viGeo | 8.5 s | 32.5 s | 176 MB | 39 MB |
| GDAL 3.13.3 | 15.5 s | 39.9 s | 188 MB | 519 MB |

These times are not those of "Tile a chart": there the cropped chart goes into
one PMTiles file on the Mac itself, and here the whole sheet goes into a folder
of tiles inside GDAL's container.

Each number is the fastest of five runs of 2026-12-22, on a Mac that other work
kept busy (load average 4.7 at the start): take them as rough. With all cores
viGeo's five runs took 8.5 to 12.5 s and GDAL's 15.5 to 16.7 s. With one thread
they took 32.5 to 35.1 s and 39.9 to 42.9 s. The runs of the two do not overlap,
so viGeo was faster in each. Both wrote the same 2,235 tiles. With one thread
viGeo holds far less memory. With all cores the two are close, because viGeo
holds about 21 MB for each thread. GDAL interpolates most positions, and viGeo
projects every one. [docs/speed.md](docs/speed.md) has the whole table, the runs
behind each line, and where the time goes.

## Platforms

Apart from the Mac's, the times, the memory and the counts of charts in the
rows below are from the earlier form, with tiles of 256 pixels. CI runs on the
present form on every change since it came into `main`, and passes.

| System | What was tried | Result |
|---|---|---|
| macOS on Arm, a Mac | All tests. The nine comparisons with GDAL. All 56 charts of the cycle's set, tiled again | In the earlier form, the same bytes as the published files, 56 of 56. Now, the same pixels as the earlier form, 56 of 56 |
| Linux on x86-64, GitHub's `ubuntu-latest` | All tests and the comparisons with GDAL, on every change: eight in the earlier form, nine now | They passed in the earlier form, and they pass in the present form |
| Linux on Arm, GitHub's `ubuntu-24.04-arm` | All tests, and Washington tiled and held against the snapshot, on every change. Also 56 charts tiled in a container, with musl | They passed in the earlier form. Then Washington took 12.2 s on 4 threads and held 56.9 MB. 56 of 56 the same bytes. In the present form the tests pass, and Washington has the snapshot's bytes |
| A web browser: the program built for `wasm32-wasip1`, run by a bare page | Washington in Chrome 159, Safari 27.3 and Firefox 140 on a Mac. Washington in Node 24.24.0 on GitHub | In the earlier form, the same SHA-256 as the desktop. One thread: 53.0 to 69.6 s in the browsers, 103.0 s in Node. In the present form Bun ran it on the Mac, and Node runs it on GitHub on every change: the same SHA-256 as the desktop. No browser ran the present form |
| Fresh machines of GitHub's, with Linux on x86-64, Linux on Arm and macOS on Arm | The commands of this README, once, on 2026-12-24, with the program installed from a commit of the repo and built with Rust 1.101.0 | The SHA-256 of the example above, on all three |
| Android and iOS | The program is built and linked in CI | Nothing runs there |

Not tried:

- A chart on Windows. The program was built and installed once on GitHub's
  Windows machine, on 2026-12-24, and printed its version. The `unzip` line of
  the example failed in that machine's shell, so no chart was tiled there.
- macOS on Intel.
- A real Raspberry Pi. GitHub's Arm Linux machine stands in for a 64-bit one.
- A phone. No phone was timed. The page ran in Safari in Xcode's iOS simulator.
- 32-bit systems.
- A Node older than 24.24.0.
- Threads in the browser.

The library crates also build for `wasm32-unknown-unknown`, and nothing runs
there. [docs/platforms.md](docs/platforms.md) has what was built, what was
compared, the times and what is not checked yet.

## The crates

One Cargo workspace, with a folder under `crates/` for each package. The
program is `vigeo`. The other eight are libraries, for those who build on them.
Each can be used on its own, and nothing is promised yet about the stability of
their interfaces.

| Package on crates.io | Folder | Job |
|---|---|---|
| [`vigeo`](https://crates.io/crates/vigeo) | [`crates/cli`](crates/cli) | the tiler program |
| [`vigeo-core`](https://crates.io/crates/vigeo-core) | [`crates/core`](crates/core) | shared types and interfaces |
| [`vigeo-format-geotiff`](https://crates.io/crates/vigeo-format-geotiff) | [`crates/format-geotiff`](crates/format-geotiff) | a small GeoTIFF reader with windowed reads |
| [`vigeo-proj`](https://crates.io/crates/vigeo-proj) | [`crates/proj`](crates/proj) | projection math |
| [`vigeo-warp`](https://crates.io/crates/vigeo-warp) | [`crates/warp`](crates/warp) | reprojection and resampling |
| [`vigeo-tiles`](https://crates.io/crates/vigeo-tiles) | [`crates/tiles`](crates/tiles) | tile grid and zoom levels |
| [`vigeo-format-pmtiles`](https://crates.io/crates/vigeo-format-pmtiles) | [`crates/format-pmtiles`](crates/format-pmtiles) | writes tiles into a PMTiles file |
| [`vigeo-format-png`](https://crates.io/crates/vigeo-format-png) | [`crates/format-png`](crates/format-png) | a small PNG writer |
| [`vigeo-faa-charts`](https://crates.io/crates/vigeo-faa-charts) | [`crates/faa-charts`](crates/faa-charts) | FAA chart list, crop boundaries and chart quirks |

What is specific to the FAA's charts lives in `vigeo-faa-charts`.
[docs/crates.md](docs/crates.md) says which outside crates were looked at for
TIFF reading, PMTiles writing and projection, and what was decided for each.

## License and notices

viGeo is under the MIT license: see [LICENSE](LICENSE).
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) has two parts:

- **Code that was ported.** GDAL, libgeotiff (which GDAL bundles), PROJ and, for
  the math functions of the `vigeo-proj` crate, the `libm` crate. Each has its
  full license text.
- **What a built program holds besides.** The three outside crates in the
  program (`weezl`, `miniz_oxide` and `adler2`) and Rust's standard library,
  and in the program for the browser parts of wasi-libc, which is C code from
  outside the viGeo crates. The license texts that go with them are there.

A program built for another system holds other code of that system's. The
notices do not cover it.

## More

- [CHANGELOG.md](CHANGELOG.md) has an entry for each finished milestone.
- [docs/BRIEF.md](docs/BRIEF.md) has the goal, the scope, the requirements and
  the milestones.
- The other pages in [docs](docs): [sample-set.md](docs/sample-set.md),
  [comparison.md](docs/comparison.md), [cropping.md](docs/cropping.md),
  [neighbors.md](docs/neighbors.md), [regions.md](docs/regions.md),
  [zoom-levels.md](docs/zoom-levels.md), [speed.md](docs/speed.md),
  [platforms.md](docs/platforms.md), [chart-cycle.md](docs/chart-cycle.md),
  [crates.md](docs/crates.md), [elevation.md](docs/elevation.md) and
  [release.md](docs/release.md).

To work on viGeo, clone the repo. It has a `rust-toolchain.toml` that names Rust
1.100.1: if rustup does not install it by itself, run `rustup toolchain install`
in the clone. Then:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Some tests need the real sample charts, which are not in the repo.
`scripts/fetch-sample.sh` fetches them into `testdata/`, which git ignores, and
`cargo test --release --workspace -- --include-ignored` then runs them, after
`scripts/compare.sh` has left the tiles they read.
