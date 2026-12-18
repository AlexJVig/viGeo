# viGeo

viGeo is a set of small Rust crates for turning rasters into web map tiles.
It is ported in part from GDAL and PROJ, and it is kept thin: each crate does
one job, has as few dependencies as it can, and can be used on its own.

Its first use, and the reason it exists, is turning FAA raster aeronautical
charts (GeoTIFF) into tiles packed in a PMTiles file, for the web and for
phones. Only what that needs gets built. The crates are kept general, so
that others can take the ones they need and build further.

**The output is not certified for navigation.**

## Status

Early work. viGeo can read a chart, report on it, crop it to the chart's
main body, and cut it into PNG map tiles on all the machine's cores, from
full detail down through the zoomed-out levels, packed into one PMTiles
file. It can merge neighboring charts into one set of tiles. A chart cycle
that fetches, tiles, compares and publishes each new edition is built and
has a schedule of four runs a day on GitHub. A run of the cycle on the
schedule made a set of tiles with all fifty-six charts, on 2026-12-18: the
release
[`charts-2026-10-29-5`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-5).
[docs/BRIEF.md](docs/BRIEF.md) lists the milestones, and
[CHANGELOG.md](CHANGELOG.md) records each one as it is finished.

The last milestone finished is M13, other platforms, on 2026-12-18. It gave
three things. The math functions of the projections are now the `proj`
crate's own, so that a position is the same bits on every platform that was
tried. The program builds for a web browser and runs there, and a bare page
runs it ("In the browser" below). And CI builds the program for 64-bit Arm
Linux, for Android and for iOS, and holds Washington, tiled on Arm Linux and
in the browser's build, against the snapshot. No phone and no real Raspberry
Pi was timed. [docs/platforms.md](docs/platforms.md) says what was built,
what was compared and what is not checked yet. The next milestone is M14,
release 0.1.

What works today:

```sh
cargo run --release -p vigeo -- info "testdata/Washington/Washington SEC.tif"
cargo run --release -p vigeo -- tile "testdata/Washington/Washington SEC.tif" out/washington.pmtiles
```

`vigeo tile` cuts a chart into PNG tiles on the web map grid and packs them
into one PMTiles file. Given an output name that does not end in
`.pmtiles`, it writes a folder of `zoom/column/row.png` files instead.

The highest zoom is the one that keeps the chart's full detail. There a
palette is expanded to full color and each tile is reprojected with nearest
neighbor. Every zoom below it is made from the zoom above by averaging,
down to the zoom at which the whole chart fits in one tile. Chart text is
still readable two zooms out: [docs/zoom-levels.md](docs/zoom-levels.md)
has pictures.

An FAA chart file shows the whole printed sheet: the chart, a legend, tables
and notes around it, and sometimes an inset map printed over it. A chart
that viGeo knows by its file's name is cropped to its main body, and the
tiles are transparent everywhere else. So far it knows fifty-six charts:
fifty-four sectional charts, the Baltimore-Washington terminal area chart
and the IFR enroute low chart L-34. The sectionals are Washington, New York,
Charlotte, Cincinnati, Detroit, Atlanta, Jacksonville, Halifax, Montreal,
Lake Huron, Green Bay, Chicago, St. Louis, Memphis, New Orleans, Miami,
Omaha, Kansas City, Wichita, Dallas-Ft Worth, Houston, San Antonio,
Brownsville, Cheyenne, Twin Cities, Billings, Great Falls, Seattle, Klamath
Falls, San Francisco, Los Angeles, Las Vegas, Salt Lake City, Denver,
Albuquerque, Phoenix, El Paso, Cape Lisburne, Nome, Fairbanks, Dawson,
Bethel, McGrath, Anchorage, Seward, Juneau, Ketchikan, Kodiak, Cold Bay,
Dutch Harbor, Western Aleutian Islands, Point Barrow and Hawaiian Islands.
The Western Aleutian Islands sectional is two charts in one file from the
FAA, West and East, and East lies across the 180° meridian. The owner
accepted the two on 2026-12-16, and they have been in the chart cycle on
GitHub since 2026-12-18. Any other file is tiled whole.
[docs/cropping.md](docs/cropping.md) has pictures, and says what is left
out.

Several charts of one scale can be tiled into one set of tiles:

```sh
cargo run --release -p vigeo -- tile "testdata/Washington/Washington SEC.tif" \
    "testdata/New_York/New York SEC.tif" out/both.pmtiles
```

Each chart is reprojected and cropped by itself. Where two overlap, every
pixel comes from one of them, the one named later, and nothing is mixed.
[docs/neighbors.md](docs/neighbors.md) has pictures of the seam between the
Washington and New York sectionals.

The sample sectional gives 6866 tiles over zooms 5 to 12, 5039 of them at
zoom 12, in a file of 244 MB. On a Mac with eight cores that takes 14
seconds and about 100 MB of memory, and on one thread 53 seconds and 20 MB.
The projection math of M13 made that faster: on 2026-12-18 the smallest of
three runs took 7.2 seconds on eight cores and 36.0 seconds on one thread,
with the same memory within the noise. The file is the same bytes whatever
the number of threads. The lower zooms take half of the file, because
averaged tiles compress poorly as PNG.

Those tiles are compared with GDAL's on every change. They are read back
out of the PMTiles file by an independent reader. With GDAL set to the same
resampling, exact positions, no datum shift and the same crop boundary, the
two hold the same 6866 tiles. At zoom 12 not one of 330 million pixels
differs. Below it, 0.7 percent of the pixels differ, by at most 2 of 255:
GDAL takes some means that end in exactly one half down, and viGeo takes
them all up. [docs/comparison.md](docs/comparison.md) has the setup and the
numbers. The Washington and New York sectionals merged are compared the
same way, with GDAL's own merging of the two: both hold the same 14,950
tiles, and at zoom 12 not one of 724 million pixels differs.

`vigeo info` prints a chart's size, projection parameters, origin, pixel
size, corner coordinates and color table or colors. The lines it shares with GDAL's
`gdalinfo` use the same layout, and for the sample chart they are identical
to GDAL 3.13.3's. For a chart whose boundary it knows, it prints that too.

The `proj` crate has the two projections the tiler needs, forward and
inverse: Lambert Conformal Conic and Web Mercator. They are ported from
PROJ 9.8.1 and agree with it to a few billionths of a metre on 3014 test
positions. There is no datum handling: NAD83 and WGS 84 count as the same
position. The math functions under them, `sin`, `pow` and the rest, are the
crate's own code, copied from the `libm` crate (0.2.16). A test holds the
bits of a fixed grid of positions. It gives the same numbers on a Mac, on
Linux on Arm, in wasm and on x86-64 Linux.

The `tiles` crate has the web map grid: tile addresses, the block of tiles
that covers a box (by the same rule GDAL uses), the zoom that keeps a
chart's full detail, the zoom where a set of zoom levels can stop, and
PMTiles tile IDs. A sectional reaches full detail at zoom 12 with 256-pixel
tiles.

The reader handles what the FAA's charts have been seen to use: classic
TIFF in strips or in tiles, no compression or LZW, 8-bit palette pixels or
full color, a position given by a pixel size and a tied point or by a
matrix, which may turn the chart, and a Lambert Conformal Conic projection
given by GeoTIFF keys. It refuses anything else with a message that says
what it found. It reads windows, so a whole chart is never held in memory.

## Layout

One Cargo workspace. Each folder under `crates/` holds a package named
`vigeo-<folder>`, except `cli`, whose package is `vigeo` itself.

| Folder | Job |
|---|---|
| `core` | shared types and interfaces only |
| `format-geotiff` | reads charts |
| `proj` | projection math |
| `warp` | reprojection and resampling |
| `tiles` | tile grid and zoom levels |
| `format-pmtiles` | writes the tile file |
| `format-png` | writes PNG images |
| `faa-charts` | chart list, crop boundaries, FAA quirks |
| `cli` | the tiler program, `vigeo` |

The crates are on [crates.io](https://crates.io/crates/vigeo) under these
names, except `format-pmtiles` and `faa-charts`, which are new and not
released yet. Only `faa-charts` and the program know anything about the FAA.

[docs/crates.md](docs/crates.md) evaluates the outside crates considered for
TIFF reading, PMTiles writing and projection.

## Building

You need [rustup](https://rustup.rs). The Rust version is pinned in
`rust-toolchain.toml`, and rustup installs it on first use.

```sh
cargo build --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

CI runs the last three on every push to `main` and on every pull request.
The workflow has four more jobs, which build the program for a web browser,
for 64-bit Arm Linux, for Android and for iOS. They run on every push too.
[docs/platforms.md](docs/platforms.md) tells what each does. They passed on
GitHub on 2026-12-18, in CI run 50408602332. The jobs for the browser and for
Arm Linux also tile the Washington sectional and hold the tiles against the
snapshot. The jobs for Android and iOS build and link the program, and run
nothing.

Some tests need the real sample chart, which is not in the repo. They are
skipped by default. CI runs them in a second job, "GDAL comparison". To run
them yourself, fetch the chart and run the comparison once (both below),
and then:

```sh
cargo test --release --workspace -- --include-ignored
```

## Looking at the tiles

`viewer/index.html` is a bare page that shows a PMTiles file or a folder of
tiles. Serve the repo's top folder with a static web server and open the
page:

```sh
ruby -run -e httpd . -p 8000
```

Then go to <http://localhost:8000/viewer/?pmtiles=../out/washington.pmtiles>.
A PMTiles file is read a few bytes at a time, so the server must support
byte range requests. Ruby's does. Python's `http.server` does not, and the
page then says so. For a folder of tiles any server will do, and the address
is <http://localhost:8000/viewer/?minzoom=5>, with the folder's lowest zoom.

The page marks twelve airports at their published positions and draws lines
of latitude and longitude, so you can see whether the chart sits where it
should. It loads the MapLibre map library, and the PMTiles project's library
for reading the file, from a public CDN, so it needs internet. The comment
at the top of the page lists its settings.

The PMTiles project has a viewer of its own at <https://pmtiles.io>, which
takes a file dropped on its page. It moves to the file's area only when it
is opened fresh. If its address holds a map position from an earlier visit,
or a file is dropped on a page that already shows one, the map stays where
it was and can come up empty: its "fit to bounds" button then brings the
chart up.

## In the browser

`browser/index.html` is a bare page that runs viGeo's tiler in a web browser.
You pick a chart, the page shows the program's own lines as they come, and it
offers the PMTiles file for saving, with its size and its SHA-256. The
program is the same one as on the desktop, built for Rust's target
`wasm32-wasip1`, with a small JavaScript host in this repo for its files and
its clock. The chart is read from your computer a piece at a time and is not
sent anywhere. **The tiles are not for navigation.**

```sh
rustup target add wasm32-wasip1
scripts/browser.sh
python3 -m http.server 8741 --bind 127.0.0.1 --directory browser
```

Then open <http://localhost:8741/>. The page must be on https or on
localhost. Another web server for the folder should do as well, and only
this one was tried.

The program runs on one thread there. A sectional needs about 490 MB of the
browser's private storage for the page while it runs, and 244 MB after:
this is worked out from the file sizes and was not measured. The Washington
sectional came out with the same SHA-256 as on the desktop in Chrome 159,
Safari 27.3 and Firefox 140 on a Mac, in 53.0 to 69.6 seconds. The
Baltimore-Washington terminal area chart did the same in Safari in Xcode's
iOS simulator. On GitHub, on 2026-12-18, CI ran the Washington sectional
through the same program in Node, on one thread, in 103.0 seconds, and the
file has the same SHA-256. No phone and no Raspberry Pi was timed.
[docs/platforms.md](docs/platforms.md) has the table, the limits, and what is
not checked.

## Sample charts

```sh
scripts/fetch-sample.sh washington
```

This downloads edition 99 of the Washington sectional, dated 10/29/2026,
from the FAA (about 58 MB), checks the chart file against its SHA-256 and
unpacks it into `testdata/Washington`. It needs bash, curl and unzip, and no
account or key. Git ignores `testdata/`: chart files are never committed.

With no name the script fetches the whole sample set, 305 MB in all: the
Washington, New York, Point Barrow, Hawaiian Islands and Western Aleutian
Islands East sectionals, the Baltimore-Washington terminal area chart, and
the IFR enroute low chart L-34. The East chart is the one that crosses the
180° meridian. Its zip file holds the West chart as well, which is
unpacked beside it and is not in the sample set. All seven are tiled,
cropped and compared with GDAL on every change.
[docs/sample-set.md](docs/sample-set.md) has a picture of each chart and
the results.

The tests that use the chart, the saved GDAL reports and the snapshot all
belong to that one edition, so the script fetches exactly that one. The FAA
replaces the chart every 56 days. On 2026-11-28 it still served the edition
before the current one but not the one before that, so it may stop serving
edition 99 when edition 101 comes out, about 02/18/2027. The FAA's file for
every chart of the sample set is therefore also kept, unaltered, as a
[release file](https://github.com/AlexJVig/viGeo/releases) on this repo,
and the script falls back to that copy. The FAA has said that its digital
products are in the public domain.

## Speed and memory

`vigeo tile` works with one thread for every core, up to 16, and stays
under 256 MB of memory for a sectional. `--threads` sets another number of
threads. A test holds every change to the memory budget.

```sh
scripts/benchmark.sh
```

This times viGeo against GDAL on the sample chart, with both inside GDAL's
container so that they share the machine. For the whole sheet, cut into a
folder of tiles, on a Mac with eight cores:

| | All cores | One thread | Memory, all cores | Memory, one thread |
|---|---|---|---|---|
| viGeo | 14.3 s | 67.7 s | 99 MB | 18 MB |
| GDAL 3.13.3 | 13.9 s | 49.6 s | 151 MB | 460 MB |

Each number is the fastest of three runs, on a machine that other programs
were using, so take them as rough. They are of 2026-12-01, before the change
to the projection math in M13. GDAL interpolates most positions, and viGeo
projects every one. [docs/speed.md](docs/speed.md) has the whole table, how
the work is shared out between the threads, and where the time goes.

## The chart cycle

The FAA reissues its charts every 56 days. Five scripts and a workflow turn
the edition in effect into a set of tile files. The first four run on any
machine, and these are three of them:

```sh
scripts/cycle-look.sh             # asks the FAA which editions are in effect
scripts/cycle-chart.sh washington # fetches one chart, tiles it, compares it with GDAL
scripts/cycle-manifest.sh         # checks that the set is complete, writes its manifest
```

Every chart is compared with GDAL before anything is published, and one
chart that fails keeps the whole set back. Each tile file says in its
metadata which chart and edition it is, that it is not for navigation, what
of the sheet is left out, and where the FAA's full sheet is. The manifest
lists every file with its checksum, the FAA file it was made from and the
comparison's result.

`.github/workflows/cycle.yml` runs the same on GitHub and publishes a set as
a release. The fifth script, `scripts/cycle-publish.sh`, puts the tile files
into the release one at a time, and is for the workflow only. The workflow
covers the charts that have a crop boundary: fifty-six in the list, all of
them on GitHub. Fifty-four have been there since 2026-12-15, when the
thirteen Alaska sectionals of the fifth group came in, and the Western
Aleutian Islands West and East charts since 2026-12-18. It is set to run
four times a day, and GitHub has started one to three a day since
2026-12-06. It publishes when the FAA has a new edition in effect or a
chart is new in the list. The first set, published by hand, is the release
[`charts-2026-10-29`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29),
with the six charts there were then. The first run on the schedule that
published, on 2026-12-05, made the release
[`charts-2026-10-29-2`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-2),
with thirty charts. A second run that day made the release
[`charts-2026-10-29-3`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-3),
with the forty-one charts of that day. A run started by hand on 2026-12-15
made the release
[`charts-2026-10-29-4`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-4),
with all fifty-four charts there were then. A run on the schedule on
2026-12-18 made the release
[`charts-2026-10-29-5`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-5),
with all fifty-six.
[docs/chart-cycle.md](docs/chart-cycle.md) has the whole of it.

## Comparing with GDAL

```sh
scripts/compare.sh washington
```

This has viGeo write its PMTiles file and GDAL cut its reference tiles for
a sample chart, and compares them: positions, the set of tiles, every
pixel, the crop boundary, the size and place of the chart's file, viGeo's
own earlier output, and the memory it held. It also moves viGeo's side by
one pixel and requires the comparison to fail. CI runs it for the seven
charts of the sample set and for two of them merged, on every change, each
in a job of its own.
[docs/comparison.md](docs/comparison.md) describes the setup, the results
and the thresholds. `scripts/gdal-tiles.sh` and `scripts/gdal-positions.sh`
make GDAL's side on their own.

```sh
scripts/gdal-info.sh "testdata/Washington/Washington SEC.tif"
```

This prints GDAL's own report on a chart. GDAL runs from its official
container image, pinned to version 3.13.3, so it needs a running Docker and
installs nothing else. The saved report for the sample chart is in
`crates/cli/tests/reference/`.

```sh
scripts/proj-reference.sh
```

This remakes the files the projection tests compare with, under
`crates/proj/tests/reference/`. It runs PROJ 9.8.1 from the same image. The
files are in the repo, so the tests themselves need neither Docker nor a
chart.

## License

MIT, see [LICENSE](LICENSE).

Files ported from another project start with that project's original
copyright and permission notice.
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) lists those projects with
their full license texts. So far that is GDAL, its bundled copy of libgeotiff,
PROJ and, for the math functions of the `proj` crate, the `libm` crate.
