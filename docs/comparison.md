# Comparing viGeo with GDAL

viGeo's tiles are checked against GDAL's on every change. This page says how
both sides are set up, what the first runs showed, and where the thresholds
come from. The checks are in `crates/cli/tests/against_gdal.rs`.

So far the comparison covers one chart (the Washington sectional, edition
99), its zooms from 12 (the chart's full detail) down to 5, nearest neighbor
resampling at zoom 12 and averaging below it, and PNG tiles packed into one
PMTiles file.

## Running it

```sh
scripts/fetch-sample.sh
scripts/compare.sh
```

`compare.sh` builds viGeo, has it write `out/compare/vigeo.pmtiles`, has
GDAL make its reference tiles in `out/compare/gdal`, and runs the checks. It
needs cargo and a running Docker, and takes about two and a half minutes on
a recent Mac. CI runs the same script in its "GDAL comparison" job.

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
| Zooms | the one nearest to the chart's pixel size, and no lower ones | the ones viGeo chose, given explicitly |
| Lower zooms | each from the tiles of the zoom above, with the highest zoom's method | each from the tiles of the zoom above, with `average` |
| Blank tiles | written | not written (`--skip-blank`) |
| Tile size | 256 pixels | 256 pixels |

Four of these need a word.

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

**The lower zooms.** `gdal raster tile` makes each lower zoom from the tiles
it has just written for the zoom above, not from the chart. viGeo does the
same. With `average`, GDAL reads the four tiles band by band. The alpha band
is the mask of the three color bands: a color is the mean of the pixels that
are not transparent, and the alpha is the mean of all four, so the chart's
edge becomes partly transparent without getting darker. viGeo's averaging is
ported from that code.

GDAL has two ways of working a color mean, and which one a tile gets depends
on its transparency. Where the four tiles above, and one more row and column
of pixels beyond them, are all opaque, it adds whole numbers and a mean
ending in one half goes up. Everywhere else it works in floating point, with
weights that come out a hair above or below one. There a mean that ends in
exactly one half goes up or down with the weights' rounding errors, and
about four in ten go down. viGeo works in whole numbers everywhere, and such
a mean always goes up. Check 4 below pins this down.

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

The thresholds were set after the first real runs, on 2026-11-28: those of
zoom 12 in M5, and those of the lower zooms in M7.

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

- Measured: the same 8,626 tiles over zooms 5 to 12. From zoom 12 down they
  number 6,391, 1,641, 431, 111, 32, 12, 6 and 2. Both leave out the same
  259 blank tiles at zoom 12, and neither has a blank one below.
- Threshold: no tile on one side only.

### 3. Pixels

Every tile is decoded on both sides and compared pixel by pixel. Two pixels
are the same when both are transparent, or when red, green, blue and alpha
all agree.

**Zoom 12, the highest.**

- Measured: 0 of 418,840,576 pixels differ.
- Threshold: none may differ.

With nearest neighbor a tolerance on color would mean nothing: a pixel is
either the same chart pixel or another one. So the threshold is a count.

The brief expected the outermost ring of pixels at the chart's edge to need
leaving out. It does not, with nearest neighbor: viGeo's rule for the edge is
ported from GDAL's warp kernel, and the two agree there too.

**The lower zooms.**

| Zoom | Tiles | Pixels that differ | Share | Largest difference |
|---|---|---|---|---|
| 11 | 1,641 | 245,020 of 107,544,576 | 0.23 % | 1 |
| 10 | 431 | 171,989 of 28,246,016 | 0.61 % | 2 |
| 9 | 111 | 221,058 of 7,274,496 | 3.0 % | 2 |
| 8 | 32 | 129,891 of 2,097,152 | 6.2 % | 2 |
| 7 | 12 | 55,541 of 786,432 | 7.1 % | 2 |
| 6 | 6 | 25,759 of 393,216 | 6.6 % | 2 |
| 5 | 2 | 10,192 of 131,072 | 7.8 % | 2 |

- Measured: 859,450 pixels differ, in 260 of the 2,235 tiles. That is 0.6
  percent of the lower zooms' pixels and 0.15 percent of all pixels. Every
  differing value is higher in viGeo's tile, by 1 or 2 of 255. No alpha
  value differs, and no pixel has chart on one side only.
- These counts are from a Mac. On CI's Linux machine 859,537 pixels differ,
  in the same 260 tiles. viGeo's tiles are the same on both machines, and
  GDAL's are not: its floating-point rounding takes slightly different
  halves down on another processor.
- Thresholds: a value may lie above GDAL's by at most one for each zoom
  below the highest, so by 1 at zoom 11, 2 at zoom 10, and so on. No value
  may lie below GDAL's. No alpha value may differ.

The differences are the means ending in one half that GDAL takes down. They
appear only in tiles that GDAL averages in floating point, which are the
ones with transparent pixels in or beside them: the chart's edge. The share
grows towards the low zooms because more of each zoom's tiles touch the
edge, until at zoom 5 the whole chart is in two such tiles.

The threshold grows by one per zoom because the differences can add up. A
tile made from tiles that are up to 1 higher has a mean up to 1 higher, and
GDAL can then take that mean down as well. The largest difference seen is 2,
at every zoom from 10 to 5.

### 4. Averaging

This check leaves viGeo's own tiles out. It takes GDAL's tiles of each
zoom, averages them with viGeo's code, and compares the result with GDAL's
tiles of the zoom below. So both sides start from the same pixels, and what
is left is the difference between the two ways of averaging.

| Zoom | From GDAL's zoom | Means ending in one half | GDAL has one lower | Other differences |
|---|---|---|---|---|
| 11 | 12 | 718,564 | 340,986 | 0 |
| 10 | 11 | 485,041 | 159,370 | 0 |
| 9 | 10 | 492,922 | 249,371 | 0 |
| 8 | 9 | 260,063 | 95,427 | 0 |
| 7 | 8 | 118,020 | 27,375 | 0 |
| 6 | 7 | 51,698 | 16,154 | 0 |
| 5 | 6 | 14,829 | 6,090 | 0 |

The third column counts the color values whose exact mean ends in one half,
in the tiles whose four tiles above hold a transparent pixel.

- Measured: every value of every tile is the same, except means ending in
  one half that GDAL has one lower. Both also agree, tile by tile, on which
  tiles come out blank.
- Threshold: no other difference, at any zoom.

### 5. Snapshot

`crates/cli/tests/reference/washington-ed99.tiles.txt` has one line per tile
with a checksum of the tile's PNG bytes, and one line for the PMTiles file
as a whole. Any change in viGeo's output fails this check, whether or not
GDAL would still agree. The zoom 12 lines were made on a Mac in M5, and CI's
Linux machine writes the same bytes. They did not change when the tiles
moved from a folder into the PMTiles file in M6, nor when the lower zooms
were added in M7: every zoom 12 tile is byte for byte what it was. After a
change that is meant, the file is remade with:

```sh
VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh
```

### 6. Pictures

`docs/zoom-levels/` holds three pictures cut out of viGeo's tiles around
Washington National Airport, at zooms 12, 11 and 10. The check requires them
to be what the tiles show now, so they cannot go stale. The same command
remakes them.

### The checks, checked

A comparison that cannot fail proves nothing. So every run also repeats two
of the checks with viGeo's side moved by one pixel, and requires them to
fail.

- Position, with the chart laid one pixel too far east: every position is
  1.0 pixel from GDAL's, a million times the threshold.
- Pixels, with viGeo's tiles moved one pixel east or south: every zoom must
  fail by its own thresholds, and does. At zoom 12, 18.4 percent of the
  pixels differ moved east and 18.5 percent moved south. At the lower zooms
  between 16 and 44 percent differ.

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
- GDAL's `average` rounds a mean that ends in exactly one half in two ways,
  depending on whether a tile's surroundings hold a transparent pixel. "The
  lower zooms" above has the detail.
- GDAL's lower zooms are not the same on every processor: the halves it
  takes down differ a little between a Mac and CI's Linux machine. The
  thresholds do not depend on it.
- With bilinear, cubic or lanczos for the lower zooms, GDAL writes extra,
  nearly empty tiles one tile beyond the data: 600 tiles against 566 in a
  trial block. With `average` it does not.

## Not compared yet

- Other resampling methods, at zoom 12 or below it.
- The other sample charts (M10).
- Whether the snapshot is the same on every platform (M13). It is on the
  two tried so far.
