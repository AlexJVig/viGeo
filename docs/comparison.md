# Comparing viGeo with GDAL

viGeo's tiles are checked against GDAL's on every change. This page says how
both sides are set up, what the first runs showed, and where the thresholds
come from. The checks are in `crates/cli/tests/against_gdal.rs`.

So far the comparison covers one chart (the Washington sectional, edition
99), one zoom (12, the chart's full detail), nearest neighbor resampling,
and PNG tiles packed into one PMTiles file.

## Running it

```sh
scripts/fetch-sample.sh
scripts/compare.sh
```

`compare.sh` builds viGeo, has it write `out/compare/vigeo.pmtiles`, has
GDAL make its reference tiles in `out/compare/gdal`, and runs the checks. It
needs cargo and a running Docker, and takes about two minutes. CI runs the
same script in its "GDAL comparison" job.

GDAL is version 3.13.3 with PROJ 9.8.1, from the container image
`ghcr.io/osgeo/gdal:alpine-small-3.13.3`. On 2026-11-28 that tag's digest
was `sha256:58e21a794e3e49c2882a078cf39625aa8d1f86188e0273f74156e9f3f3cd0253`.

## How GDAL is set up

GDAL is set up to do what viGeo does, so that a difference means a real
disagreement and not a difference in settings. `scripts/gdal-tiles.sh` does
this.

| Setting | GDAL left to itself | In the reference |
|---|---|---|
| Resampling | cubic | nearest neighbor |
| Positions | some projected, the rest interpolated within 0.125 pixel | every pixel projected |
| Datum | several operations, with a shift where it has a grid | one operation, no shift |
| Palette | kept, with no transparency | expanded to full color with alpha |
| Zoom | the one nearest to the chart's pixel size, and those above | the one viGeo chose, given explicitly |
| Blank tiles | written | not written (`--skip-blank`) |
| Tile size | 256 pixels | 256 pixels |

Three of these need a word.

**Positions.** `gdal raster tile` always interpolates positions within an
eighth of a pixel. The number is fixed in its code, and the command has no
option for it. viGeo projects every pixel. With nearest neighbor a position
that is off by a fraction of a pixel can pick the neighboring chart pixel,
so the two cannot be compared pixel by pixel that way. The reference is
therefore made in two steps. `gdal raster reproject` with an error threshold
of 0 makes one raster that lies exactly on zoom 12's pixel grid, over whole
tiles. `gdal raster tile` then only cuts it. For the Washington chart that
raster is 24,320 by 17,920 pixels: 95 by 70 tiles.

**Datum.** The chart is on NAD83 and the web map grid is on WGS 84. viGeo
takes the two as the same position. GDAL picks among several operations, and
which ones it has depends on the grid files installed with it. The pinned
image has the grid for Delaware and Maryland, and with it GDAL moves
positions inside the rectangle that grid covers. The reference names one
operation instead: undo the chart's projection on the chart's own ellipsoid,
keep the longitude and latitude, apply Web Mercator. `scripts/gdal-no-shift.sh`
builds it from the chart. The comparison then does not depend on which grid
files an image carries.

**Blank tiles and the palette.** GDAL can only leave out a blank tile when
its tiles have transparency, and it adds none for a palette chart. So the
palette is expanded first, with `gdal raster color-map --add-alpha`. viGeo
also expands the palette before it reprojects.

## How viGeo's side is read

viGeo's tiles are read out of the PMTiles file that `vigeo tile` writes, so
the comparison covers the file and not only the tiles that went into it. The
reading is done by the `pmtiles` crate, which shares no code with viGeo's
writer. It is a dependency of the tests only.

That reader cannot list a file's tiles without bringing in more packages.
So the test asks it for every address inside the bounds the file gives for
itself, and one tile beyond them on every side, and then requires the number
it found to equal the file's own count of its tiles. A tile somewhere else
would make the two numbers differ.

## The checks and their thresholds

The thresholds were set after the first real runs, on 2026-11-28.

### 1. Position

A grid of 1,728 positions on the web map grid, 20 km apart, covers the
chart. GDAL takes each back to the chart with `gdaltransform`, and its
answers are saved in `crates/cli/tests/reference/washington-ed99.positions.txt`
(`scripts/gdal-positions.sh` makes the file). viGeo's answers come from
`source_positions` in the warp crate, the same code that the warp runs.

- Measured: the farthest viGeo is from GDAL is 2.6e-10 of a chart pixel.
- Threshold: a millionth of a chart pixel, which is 0.04 mm on the ground.

### 2. Structure

Both sides must hold the same set of tiles, over the same zooms.

- Measured: the same 6,391 tiles at zoom 12. Both leave out the same 259
  blank ones.
- Threshold: no tile on one side only.

### 3. Pixels

Every tile is decoded on both sides and compared pixel by pixel. Two pixels
are the same when both are transparent, or when red, green, blue and alpha
all agree.

- Measured: 0 of 418,840,576 pixels differ.
- Threshold: none may differ.

With nearest neighbor a tolerance on color would mean nothing: a pixel is
either the same chart pixel or another one. So the threshold is a count.

The brief expected the outermost ring of pixels at the chart's edge to need
leaving out. It does not, with nearest neighbor: viGeo's rule for the edge is
ported from GDAL's warp kernel, and the two agree there too.

### 4. Snapshot

`crates/cli/tests/reference/washington-ed99.tiles.txt` has one line per tile
with a checksum of the tile's PNG bytes, and one line for the PMTiles file
as a whole. Any change in viGeo's output fails this check, whether or not
GDAL would still agree. The lines were made on a Mac, and CI's Linux machine
writes the same bytes, tile by tile and for the file as a whole. The
per-tile lines did not change when the tiles
moved from a folder into the PMTiles file in M6: every tile in the file is
byte for byte the tile the folder had. After a change that is
meant, the file is remade with:

```sh
VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh
```

### The checks, checked

A comparison that cannot fail proves nothing. So every run also repeats two
of the checks with viGeo's side moved by one pixel, and requires them to
fail.

- Position, with the chart laid one pixel too far east: every position is
  1.0 pixel from GDAL's, a million times the threshold.
- Pixels, with viGeo's tiles moved one pixel east: 18.4 percent differ. One
  pixel south: 18.5 percent.

## GDAL as shipped

This was measured once, on 2026-11-28, and is not part of the checks. It
shows how far viGeo is from GDAL when GDAL keeps its own positions and
datum handling.

- Positions. Of the 1,728 positions, 350 move by more than a millionth of a
  pixel. All of them lie between 79.41 W and 75.10 W and between 38.00 N and
  39.82 N, the rectangle that the Delaware and Maryland grid covers. The
  largest move is 0.021 of a chart pixel, or 0.88 m, near 75.28 W 38.00 N.
  Everywhere else the two agree within 1.4e-10 of a pixel.
- Tiles, with the palette expanded, nearest neighbor, zoom 12 and no blank
  tiles, cut by `gdal raster tile` straight from the chart. The set of tiles
  is the same. 1,600,924 of 418,840,576 pixels differ, which is 0.38
  percent, in 5,475 of the 6,391 tiles. 478 of them are at the chart's edge,
  where one side has chart and the other has none.

## Found on the way

- Inside a PROJ operation, naming a datum (`+datum=NAD83`) is taken as a
  request to convert through geocentric coordinates. That moves positions by
  a tenth of a millimetre. Naming the ellipsoid by its axes does not.
- The options that GDAL's own warning suggests (`ALLOW_BALLPARK=NO`,
  `ONLY_BEST=YES`) pick GDAL's best operation. Neither gives "no shift".
- GDAL as shipped moves positions by up to 0.88 m on this chart. The M2
  entry in the changelog said about 0.6 m.

## Not compared yet

- Other zooms and other resampling methods (M7). A color tolerance and the
  edge ring may be needed then.
- The other sample charts (M10).
- Whether the snapshot is the same on every platform (M13). It is on the
  two tried so far.
