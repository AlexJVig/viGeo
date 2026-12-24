# Comparing viGeo with GDAL

viGeo's tiles are checked against GDAL's on every change. This page says how
both sides are set up, what the runs showed, and where the thresholds come
from. The checks are in `crates/cli/tests/against_gdal.rs`. The check of the
reader on USGS elevation files, which are not tiled, is in
[elevation.md](elevation.md).

The comparison covers the seven charts of the sample set, each cropped to
its main body: every zoom from the chart's full detail down, nearest
neighbor resampling at full detail and averaging below it, and PNG tiles
packed into one PMTiles file. This page describes it on the Washington
sectional, edition 99, whose full detail is zoom 11 with tiles of 512
pixels, and whose lowest zoom is 5. [sample-set.md](sample-set.md) has the
results for the other six. Two pairs of charts are also compared merged into
one set of tiles, one of them a pair of two scales:
[neighbors.md](neighbors.md) has both.

## Running it

```sh
scripts/fetch-sample.sh washington
scripts/compare.sh washington
```

`compare.sh` builds viGeo, has it write
`out/compare/washington/vigeo.pmtiles`, has GDAL make its reference tiles in
`out/compare/washington/gdal`, and runs the checks. With another chart's
name it does the same for that chart: `point-barrow`, `hawaiian-islands`,
`baltimore-washington-tac`, `enr-l34`, `new-york` or
`western-aleutian-islands-east`. With `washington+new-york` it merges those
two. With `washington+baltimore-washington-tac` it merges the Washington
sectional with the Baltimore-Washington terminal area chart on top, two
charts of different scales. It needs cargo and a running Docker. In M15 it
took 1 min 26 s to 4 min 5 s for each of the seven charts, and 9 min 21 s
for the two sectionals merged, on a Mac with eight cores that other work
kept busy. The pair of two scales took 4 min 33 s to 5 min 48 s in three
runs on 2026-12-24, on the same Mac, busy again. The two Western Aleutian
Islands charts took 4 to 6 minutes on 2026-12-16, with tiles of 256 pixels,
and no cause was looked for: see "A chart that crosses the 180° meridian".
viGeo works on 8 threads in it, whatever the machine has: check 9 says why.
It also makes viGeo's tiles of 256 pixels for check 11. CI runs the same
script in a "GDAL comparison" job for each chart, and one for each of the
two pairs.

GDAL is version 3.13.3 with PROJ 9.8.1, from the container image
`ghcr.io/osgeo/gdal:alpine-small-3.13.3`. On 2026-11-28 that tag's digest
was `sha256:58e21a794e3e49c2882a078cf39625aa8d1f86188e0273f74156e9f3f3cd0253`.

### Another edition

The saved reference positions, the snapshots and the pictures belong to the
pinned edition of each chart. Another edition of a chart is compared
without them:

```sh
VIGEO_EDITION=edition-98 scripts/compare.sh washington
```

This takes the chart from `testdata/edition-98/washington/` and writes into
`out/edition-98/washington/`. GDAL's reference positions are made fresh by
`scripts/gdal-positions.sh`, as GDAL's tiles always are. The snapshot, the
pictures and the positions of the inset charts are passed over. Every other
check runs as it is, with the same thresholds. One of them, the sheet check,
is there for this: it says whether the other edition's file is the size and
in the place of the file the boundary was measured on. If the chart's folder
holds
an `edition.json` with a `description` or an `attribution`, viGeo's file
gets those texts in its metadata. Merged charts are not compared this way.
The chart cycle compares each chart's edition in effect like this:
[chart-cycle.md](chart-cycle.md).

A chart outside the sample set is compared this way only, since it has no
saved references. It may be any chart that `vigeo charts` lists, by its
name there, with its file in `testdata/<edition>/<name>/`. The grid of its
reference positions gets a step worked out from the chart's width on the
web map: the one that gives forty columns or a few less, in whole multiples
of 5,000 meters.

With `VIGEO_FAIL_ON_PURPOSE=1` the pixel check holds viGeo's tiles one
pixel east of where they are, and so it fails. The chart cycle uses that to
show that a failed comparison blocks publishing.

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
| Tile size | 256 pixels | the size viGeo chose, 512 pixels by default |
| Crop | none | the chart's boundary, a pixel kept when its center is inside |
| Several charts | | each reprojected and cropped by itself, then laid over one another with `gdal raster mosaic` |
| Charts of different scales | | the coarser one's cropped raster brought to the finer grid, each pixel repeated, before the merging |

Six of these need a word. [neighbors.md](neighbors.md) has the one about
several charts.

**Positions.** `gdal raster tile` always interpolates positions within an
eighth of a pixel. The number is fixed in its code, and the command has no
option for it. viGeo projects every pixel. With nearest neighbor a position
that is off by a fraction of a pixel can pick the neighboring chart pixel,
so the two cannot be compared pixel by pixel that way. The reference is
therefore made in steps. `gdal raster reproject` with an error threshold
of 0 makes one raster that lies exactly on the pixel grid of the full-detail
zoom, over whole tiles. That raster is cropped, as described below. `gdal
raster tile` then only cuts it. `compare.sh` gives it the tile size that
viGeo printed in its last line. For the Washington chart the raster is
24,576 by 17,920 pixels at zoom 11: 48 by 35 tiles of 512 pixels.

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
also expands the palette before it reprojects. A chart that is in full
color already, as the IFR chart is, has no palette, and gets its
transparency in the reprojection, with `--add-alpha` there. viGeo likewise
gives its three colors a fourth value that says a pixel is chart.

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

**The crop.** viGeo crops a chart it knows to the chart's main body:
[cropping.md](cropping.md) says how. `vigeo info` prints the boundary as
polygons on the web map: the box of its limits, and for each cut-out the
whole web map with that cut-out as a hole. `compare.sh` hands them to GDAL,
which crops its full-detail raster to one after another before cutting tiles.
Both sides keep a pixel when its center lies inside every polygon. One
polygon with all the holes would not do: GDAL refuses a cutline whose hole
reaches outside it, and one of the Washington chart's cut-outs reaches past
its south limit.

GDAL has two commands for this, and they keep different pixels. They were
tried on a small raster with a polygon that has a hole. `gdalwarp -cutline`
kept exactly the pixels whose centers are inside. `gdal raster clip
--geometry` kept every pixel the polygon touches, 853 against 807: it sets
the warper's `CUTLINE_ALL_TOUCHED` option in its code, and has no way to
turn it off. The reference uses `gdalwarp`, on the raster's own pixel grid,
so that no pixel moves.

The warper adds a corner to a cutline at every pixel along its sides, for
projections that bend them. This cutline is on the raster's own projection,
where its sides are straight, so that is turned off
(`GDALWARP_DENSIFY_CUTLINE=NO`). Left on, it made millions of corners out
of the sides that run to the edge of the web map, and the crop ran for more
than three minutes before it was stopped. Turned off, a crop takes
seconds.

**Charts of different scales.** The Washington sectional's full detail is at
zoom 11, and the Baltimore-Washington terminal area chart's at zoom 12.
viGeo joins the two at zoom 12, with each pixel of the sectional repeated 2
by 2, and GDAL is made to do the same. It makes the sectional's raster at
zoom 11 and crops it there, as for the chart by itself. Then `gdal raster
reproject --resampling nearest --error-threshold 0` takes that raster to the
same box at twice the width and height. An experiment on 2026-12-24, with
GDAL's build for Arm, showed that this repeats pixels exactly: of
1,761,607,680 pixels of the Washington raster brought to zoom 12 none
differs from the pixel it lies in. With bilinear resampling in its place, as
a control, 411,473,964 differ. Four times as fine, for charts two zooms
apart, was tried on a window of 4,096 by 4,096 pixels, and none of
268,435,456 differs. `gdal raster mosaic` then lays the two rasters over one
another on the grid of zoom 12, and `gdal raster tile` cuts them and
averages from there down. viGeo writes no tile of zoom 12, so `compare.sh`
moves GDAL's tiles of that zoom to `gdal-above/`, beside `gdal/`.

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
the full-detail zoom, which was zoom 12 then, in M5, and those of the lower
zooms in M7. The crop in M8 left them as they are, and so did M15, which read
"the highest zoom" as zoom 11 for a sectional. The numbers below are for the
cropped chart, with tiles of 512 pixels.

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

- Measured: the same 1,827 tiles over zooms 5 to 11. From zoom 11 down they
  number 1,317, 356, 102, 32, 12, 6 and 2. GDAL's raster covers 1,680 tiles
  at zoom 11, and both sides write the same 1,317 of them: the rest are
  blank, most of them outside the boundary. Neither has a blank tile below
  zoom 11.
- Threshold: no tile on one side only.

A chart that crosses the 180° meridian has its tiles at both edges of the
web map, and GDAL's two parts of it are tiled one after the other. "A chart
that crosses the 180° meridian" below tells how.

### 3. Pixels

Every tile is decoded on both sides and compared pixel by pixel. Two pixels
are the same when both are transparent, or when red, green, blue and alpha
all agree.

**Zoom 11, the highest.**

- Measured: 0 of 345,243,648 pixels differ. The pixels are counted in whole
  tiles, so a tile of 512 pixels counts in full where a quarter of it is
  empty: with tiles of 256 pixels it was 0 of 330,235,904, for the same
  pixels of the chart. Before the crop (M8, tiles of 256) it was 0 of
  418,840,576.
- Threshold: none may differ, except for ties, which are told below.

With nearest neighbor a tolerance on color would mean nothing: a pixel is
either the same chart pixel or another one. So the threshold is a count.

The brief expected the outermost ring of pixels at the chart's edge to need
leaving out. It does not, with nearest neighbor: viGeo's rule for the edge is
ported from GDAL's warp kernel, and the two agree there too. They also agree
on every pixel along the crop boundary and around its cut-out.

**Ties.** On 2026-12-04 the owner decided that a differing pixel at full detail,
which was zoom 12 then, passes if the test proves that it is a tie. A tie is a
pixel whose center falls on the line between two chart pixels. Nearest neighbor
has to take one of the two there, and the two programs took different ones. The
test calls a differing pixel a tie when all of this holds:

- Both sides have chart there: both alpha values are 255.
- By viGeo's own position math, the pixel's center lies within the position
  tolerance of a line between two chart pixels. That is a millionth of a
  chart pixel, along the rows, along the columns, or both.
- viGeo's color and GDAL's color are both found among the chart pixels that
  meet at that line: the two beside it, or the four around a corner. In a
  direction where the center is near no line, only the chart pixel that
  holds it counts. A chart pixel outside the chart does not count, so a
  line at the chart's edge gives no tie. The test reads these chart pixels
  from the chart file, a few at a time, the way the program reads it: a
  palette is expanded to full color, and full color gets its alpha.

At most 8 pixels of a chart may be ties. The number 8 is not the owner's. It was
chosen when the rule was built. The first run measured 1 on the Kansas City
sectional and none on 29 other charts. Every other pixel is held to the
threshold as before: none may differ. A merged set has no such allowance, and
nothing in it is a tie. Ties are looked for in viGeo's tiles as they are, and
not in the tiles moved by one pixel, which must still fail (see "The checks,
checked"). The test keeps the first 64 differing pixels of the highest zoom to
look at. If more differ, the check fails anyway. The rule has its own tests,
which need no chart and run with the plain `cargo test`.

At the lower zooms, the pixel that is averaged from a tie is passed over.
It is not compared, and the test counts it. For a tie at column X and row Y
of the highest zoom's pixel grid, that is the pixel at column X >> k and row
Y >> k of the grid of the zoom k below, one pixel at each lower zoom. Every
other pixel keeps the thresholds of the lower zooms. The pixel has to be
passed over, because a difference in a tie reaches it: it is made from the
tie and three pixels that agree, so it differs by a quarter as much, and a
tie that differs by 16 gives 4 at the zoom below the highest, where 1 is
allowed.

The first line of the pixel check's output ends with the number of ties,
also when there are none:

    pixels: A of B differ from GDAL's, in T tiles; K of them have chart on one side only, and N at the highest zoom are ties between two chart pixels

The chart cycle puts that line into the manifest as it stands. After the
lines for the zooms, one line for each tie gives its tile and pixel, both
colors and the chart pixel each comes from, where the center falls in the
chart, and how far it is from the line. One more line says how many pixels
were passed over at the lower zooms.

**The Kansas City sectional.** Edition 99 of the Kansas City sectional has
one tie, found on 2026-12-04, with tiles of 256 pixels. Before the rule, 1
pixel of 339,738,624 at zoom 12 differed, and zoom 11 differed by 4 where 1
is allowed, so the check failed. With the rule, the check printed this and
passed:

    tie: 12/1026/1552 column 99 row 48: viGeo 184,152,152 from chart pixel (16474, 884), GDAL 168,136,136 from (16474, 885); the center falls at column 16474.634489068295807 row 884.999999999870852 of the chart, 1.3e-10 of a chart pixel from the line between them
    passed over at the lower zooms: 7 pixels that are averaged from a tie

That is the line as it was printed then. In tiles of 512 pixels the same
pixel is in tile 11/513/776, at the same column and row (worked out from the
tile numbers, and not run again on Kansas City).

The pixels are two mauve tints, 16 apart in each value. The position check
allows a millionth of a chart pixel, and on this chart the two programs
agree within 2.8e-10. The center lies closer than that to the line, so the
position check cannot say which side GDAL takes.

Why the two programs take different sides was looked into, with the code
and with arithmetic of 70 digits done apart from both programs. GDAL was
not run on this one pixel.

- The rule that picks the chart pixel under a position is ported from
  GDAL's warp kernel (`GWKCheckAndComputeSrcOffsets`, `source_index` in the
  warp crate). It adds 1e-10 to the position before it drops the fraction,
  so a position less than 1e-10 below a line counts as on the line and
  takes the pixel after it. So the row that decides here is 885 - 1e-10.
- viGeo reads the projection's parameters from the chart file, as doubles.
  With those doubles the exact row is 884.9999999998828, which is 1.7e-11
  under 885 - 1e-10. viGeo's own row, 884.9999999998709, is 1.2e-11 lower
  again, which is the rounding of its doubles. Both give row 884, which is
  what viGeo shows.
- GDAL's reference is made with the parameters to 15 figures
  (`scripts/gdal-no-shift.sh` takes them from `gdalsrsinfo -o proj4`). They
  are the values that GDAL reads from the file, rounded. With them the
  exact row is 884.999999999998, which is 9.8e-11 over 885 - 1e-10. That
  gives row 885, which is what GDAL shows.

So each program takes the pixel that its own parameters give. The two sets
of parameters differ beyond the 15th figure, and that moves this center by
about 1.2e-10 of a chart pixel, across the row that decides. Not looked
at: the arithmetic inside GDAL, and whether GDAL's reference can be given
the parameters to all their digits.

**The lower zooms.**

| Zoom | Tiles | Pixels that differ | Share | Largest difference |
|---|---|---|---|---|
| 10 | 356 | 151,321 of 93,323,264 | 0.16 % | 1 |
| 9 | 102 | 226,608 of 26,738,688 | 0.85 % | 2 |
| 8 | 32 | 110,736 of 8,388,608 | 1.32 % | 2 |
| 7 | 12 | 85,907 of 3,145,728 | 2.73 % | 2 |
| 6 | 6 | 41,603 of 1,572,864 | 2.65 % | 2 |
| 5 | 2 | 24,214 of 524,288 | 4.62 % | 2 |

- Measured: 640,389 pixels differ, in 129 of the 1,827 tiles. That is 0.48
  percent of the lower zooms' pixels and 0.13 percent of all pixels. Every
  differing value is higher in viGeo's tile, by 1 or 2 of 255. No alpha
  value differs, and no pixel has chart on one side only.
- These counts are from a Mac, with GDAL's Arm build. Before M15, with tiles
  of 256 pixels, CI's Linux machine gave 869,916 pixels against the Mac's
  869,918, in the same number of tiles. CI runs on M15's form since it came
  into `main`, and passes. Its count there was not read for this page.
  viGeo's tiles are the same on both machines, and GDAL's are not. They are
  not the same in its two builds: the one for Arm, which the Mac runs, and
  the one for x86-64, which CI's Linux machine runs. The two take different
  halves down, below the highest zoom. "GDAL's two builds, and viGeo on two
  platforms" below tells how this was looked into.
- What is known of the count: it is of means that end in exactly one half,
  which GDAL takes down in some places and viGeo always takes up. Check 4
  shows that nothing else differs: its column of other differences is 0 at
  every zoom. How many of those means GDAL takes down differs between its
  builds and, as these numbers show, with the tile size: 869,918 pixels
  differed with tiles of 256 pixels and 640,389 do with 512. The 256 form also
  had one zoom more below full detail. No cause was looked for.
- Thresholds: a value may lie above GDAL's by at most one for each zoom
  below the highest, so by 1 at zoom 10, 2 at zoom 9, and so on, down to 6
  at zoom 5. No value may lie below GDAL's. No alpha value may differ. The
  pixels that are averaged from a tie are not compared (see "Ties" above).

The differences are the means ending in one half that GDAL takes down. They
appear only in tiles that GDAL averages in floating point, which are the
ones with transparent pixels in or beside them: the chart's edge, the crop
boundary and the cut-out. The share grows towards the low zooms because
more of each zoom's tiles touch an edge, until at zoom 5 the whole chart is
in two such tiles. The crop gave the chart longer edges, so slightly more
pixels differ than before it, although there are fewer tiles.

The threshold grows by one per zoom because the differences can add up. A
tile made from tiles that are up to 1 higher has a mean up to 1 higher, and
GDAL can then take that mean down as well. The largest difference seen is 1
at zoom 10 and 2 at every zoom from 9 to 5.

**Charts of different scales.** For `washington+baltimore-washington-tac`
the charts are joined at zoom 12, and viGeo writes no tile of it. So the
file's highest zoom, 11, is itself averaged, once, from zoom 12. It is held
as any highest zoom is all the same: no pixel may differ, and a value of a
lower zoom may lie above GDAL's by one for each zoom below 11. That can be
asked of this pair because the terminal area chart lies well inside the
sectional. At zoom 11 a mean ends in one half only where the terminal area
chart's pixels are: everywhere else the four pixels of zoom 12 are one pixel
of the sectional, repeated. No tile there has a transparent pixel in it or
beside it, so GDAL averages those tiles in whole numbers and takes each half
up, as viGeo does. A pair whose finer chart reaches the edge of the map
would need the rule counted from the zoom where the charts are joined.
Check 10 holds GDAL's tiles of zoom 12 against the charts' own tiles, pixel
for pixel.

- Measured: 638,521 of 478,937,088 pixels differ, in 129 tiles, and no pixel
  has chart on one side only. At zoom 11 none of 345,243,648 differs. At
  zoom 10, 151,321 differ, by at most 1, and from zoom 9 down the largest
  difference is 2.

### 4. Averaging

This check leaves viGeo's own tiles out. It takes GDAL's tiles of each
zoom, averages them with viGeo's code, and compares the result with GDAL's
tiles of the zoom below. So both sides start from the same pixels, and what
is left is the difference between the two ways of averaging.

| Zoom | From GDAL's zoom | Means ending in one half | GDAL has one lower | Other differences |
|---|---|---|---|---|
| 10 | 11 | 1,496,953 | 194,481 | 0 |
| 9 | 10 | 973,161 | 250,431 | 0 |
| 8 | 9 | 540,901 | 72,262 | 0 |
| 7 | 8 | 303,689 | 72,290 | 0 |
| 6 | 7 | 146,985 | 27,869 | 0 |
| 5 | 6 | 41,073 | 19,175 | 0 |

The third column counts the color values whose exact mean ends in one half,
in the tiles whose four tiles above hold a transparent pixel.

- Measured: every value of every tile is the same, except means ending in
  one half that GDAL has one lower. Both also agree, tile by tile, on which
  tiles come out blank.
- Threshold: no other difference, at any zoom.

For charts of different scales GDAL's tiles of the joined zoom, in
`gdal-above/`, are read with the others. So for the pair of two scales GDAL's
zoom 11 is also held against viGeo's averaging of GDAL's zoom 12: all 1,317
tiles are the same. No mean there that ends in one half lies in a tile with a
transparent pixel above it, so GDAL takes all of them up, as viGeo does.

### 5. Snapshot

`crates/cli/tests/reference/washington-ed99.tiles.txt` has one line per tile
with a checksum of the tile's PNG bytes, and one line for the PMTiles file
as a whole. Any change in viGeo's output fails this check, whether or not
GDAL would still agree. The history in this section is of M5 to M8, when
every tile had 256 pixels. The zoom 12 lines were made on a Mac in M5, and
CI's Linux machine writes the same bytes. They did not change when the tiles
moved from a folder into the PMTiles file in M6, nor when the lower zooms
were added in M7: every zoom 12 tile was byte for byte what it had been.
In M10 the line for the file as a whole changed and no tile's line did: the
bounds in the file's header moved by a hair when the chart's outline came
to be followed more closely.
The crop in M8 changed the snapshot, as it was meant to. Of zoom 12's 6,391
tiles, 1,352 are gone and 277 changed, which are the ones the boundary
crosses. The other 4,762 are byte for byte what they were. After a change
that is meant, the file is remade with:

```sh
VIGEO_REMAKE_SNAPSHOT=1 scripts/compare.sh
```

M15 changed the snapshots of all eight sets, as it was meant to: the tiles
are 512 pixels and the PNG writer changed, so every tile's bytes are other
bytes. No pixel changed. Before the snapshots were made again, the new tiles
were held against the old ones by their pixels, for the 56 charts of the
cycle: 28,757,983,232 pixels in 109,703 tiles, and none differs. The
Washington snapshot is now 1,827 tiles and a file of 148,954,035 bytes.

The pair of two scales has a snapshot of its own,
`washington-ed99-and-baltimore-washington-tac-ed6.tiles.txt`, of 1,827 tiles
and a file of 172,143,549 bytes. Its heading names the edition of each chart.

### 6. Pictures

`docs/zoom-levels/` holds three pictures cut out of viGeo's tiles around
Washington National Airport, at zooms 11, 10 and 9. `docs/cropping/` holds
two of the cropped chart: the whole of it at zoom 6, and its south-west
corner at zoom 11. The check requires them to be what the tiles show now,
so they cannot go stale. The same command remakes them.

### 7. Boundary

The comparison with GDAL shows that viGeo crops to the polygon as GDAL
does. This check shows that the polygon is where it should be, without
GDAL.

First, every pixel of the highest zoom that shows chart must have its center
inside the chart's boundary. The test places the boundary on the pixel grid with
its own formulas, apart from the code that crops.

- Measured: 0 of 319,712,439 chart pixels lie outside.
- Threshold: none may.

Second, places measured on the sheet itself must be gone or still there.
They were measured in chart pixels on edition 99 and converted with the
chart's own georeferencing, so they do not depend on the listed boundary.
Every chart's places are in one file,
`crates/cli/tests/reference/places.txt`, and a chart of the cycle that has
none there fails the plain tests. The Washington sectional's are these.

- Gone, 17 places: a point in the legend, one in the tables below the
  chart, one in the margin three chart pixels outside each border line,
  four on the blank paper along the east and north edges, the middle of the
  Norfolk inset, and eight points on the black line of its frame, four on
  the sides and four at the corners.
- Still there, 11 places: a point three chart pixels inside each border
  line, three in the ocean ten pixels or more inside the line where the
  blank paper is cut away, one in the chart's top row just west of the
  blank paper, a point in the ocean just outside each side of the inset's
  frame, and Washington National Airport.

For a chart that crosses the 180° meridian the test places the boundary
past the grid's east edge, and moves the tile pixels east of the meridian
along with it. "A chart that crosses the 180° meridian" below has the
detail.

The lower zooms are not held against the boundary by their pixel centers. A
pixel there is the mean of the highest zoom's pixels under it, and where it
straddles the boundary it shows the ones that were kept. The comparison
with GDAL covers them.

### 8. Sheet

A boundary is measured on one edition of a chart and used for the later
ones. Every other check gives viGeo and GDAL the same boundary. So if the
FAA laid a sheet out anew, both sides would cut in the old place, agree,
and pass. This check holds the chart's file against the file its boundary
was measured on. The chart list describes that file in a `sheet` line: its
width and height in pixels, and the longitude and latitude of its four
corners.

- Measured: 16708 by 12341 pixels, as listed, and no corner farther than
  4.5e-7 of a degree from its listed place. That much comes from the list
  giving its numbers to a millionth of a degree.
- Threshold: the same size, and every corner within 0.00001 degrees of its
  listed place, in longitude and in latitude. That is about a meter, a
  fortieth of a sectional's pixel.

For the pinned edition this holds the list against the file it was made
from. The check is there for another edition. Edition 98 of the Washington
sectional passes it with the same numbers as edition 99.

The check was also tried on a file that is laid out otherwise: the New
York sectional's file, standing in for the Washington sectional. It fails,
and names both files' size and corners.

A chart with no `sheet` line fails too, and the failure gives the line for
its file. That is how a new chart gets its line.

Since 2026-12-21 `vigeo tile` holds the file it is given against its `sheet`
line too (`crates/cli/src/sheet.rs`). It measures the file as this test does,
with the same tolerance, 0.00001 degrees. If the size differs or a corner lies
farther away, it prints one line on the error stream, "`<file>` is not the
sheet that the boundary of the chart `<chart>` was measured on: `<what
differs>`. The crop may be wrong for this edition", and tiles all the same,
with status 0. A file with a name that the program does not know, and a chart
with no `sheet` line, get no notice. The notice stops nothing. This check is
still what keeps a set from being published. None of the 66 chart files on the
Mac gave the notice when the program was changed, and edition 98 of the
Washington sectional gives none, as it passes this check.

What it cannot see is anything that is drawn differently on a sheet of the
same size and in the same place, such as an inset that has moved.

### 9. Memory

viGeo must stay under its memory budget while it tiles the chart: 256 MB,
by its own count. [speed.md](speed.md) says where the number comes from and
how the program counts.

The run that makes the comparison's file is the one that is held to it.
`compare.sh` gives it 8 threads on every machine. That is the most the
program takes by itself with tiles of 512 pixels, and each thread holds
memory of its own, so it is where the program holds the most within its
budget. On 16 threads, asked for with `--threads 16`, it held 335.4 MB with
tiles of 512 pixels, so the run is not made there. The file is the same
bytes with any number of threads, so nothing else in the comparison changes
with it.

- Measured: 185.5 MB held at most, on 8 threads. The pair of two scales held
  176.0 to 182.2 MB in three runs.
- Threshold: 256 MB, and the run must have been made on 8 threads.

### 10. Merging

For two charts merged into one set of tiles, checks 2 to 5 and 9 are made
on the merged tiles, against GDAL's own merging of the same charts. Checks
1, 7 and 8 belong to one chart and are passed over, because each chart has
them in a run of its own. The checks of the merging take their place.

`compare.sh` also tiles each chart by itself. From those files the test works
out the merged map at the joined zoom, the finest of the two charts' highest
zooms: each chart's tiles there, the later chart's laid over the earlier
one's. A chart whose own full detail is at a lower zoom has each pixel of its
tiles repeated to bring it there. The test does that with its own code, apart
from the program's. Then:

- The merged file's tiles of its highest zoom must be that map, halved down
  with viGeo's averaging once for each zoom in between, and the same tiles
  must be there. With the charts laid over one another the other way, pixels
  must differ.
- For charts of different scales, GDAL's tiles of the joined zoom, in
  `gdal-above/`, must be that map too: the same tiles and no different pixel.
- The tiles of the joined zoom that show both charts are counted, and none of
  them may differ from GDAL's.
- No pixel may be empty in a box that lies across the seam, and every pixel
  must be empty in a box beyond both charts.

For the two sectionals the joined zoom is the file's highest zoom, so the
first check holds it tile for tile. [neighbors.md](neighbors.md) has their
results.

Measured for the pair of two scales, joined at zoom 12, with the terminal
area chart on top:

- The 1,317 tiles of zoom 11 are the charts' own tiles joined and halved
  down: none of 345,243,648 pixels differs.
- Both charts have 180,299,750 pixels of zoom 12, and show something else in
  133,165,528 of them. Laid over the other way, 34,653,562 pixels of zoom 11
  would differ.
- GDAL has the same 5,039 tiles of zoom 12, and none of 1,320,943,616 pixels
  differs.
- 108 tiles of zoom 12 show both charts, and none differs from GDAL's.
- None of 56,991,909 pixels in the box along the seam is empty, and all
  2,728,544 pixels in the box beyond both charts are.

### 11. Tile sizes

The program makes tiles of 512 pixels by default, and tiles of 256 pixels on
request with `--tile-size 256`. GDAL is compared at the default size only.
This check keeps the other size honest, without GDAL. `compare.sh` also
makes viGeo's set of 256-pixel tiles, for the pinned edition. Every tile of
the default set must be the four tiles of the 256 set at the zoom one finer,
laid two by two, where a tile that is not there is a tile with nothing in
it. A tile is in the default set exactly when one of its four is in the
other. The lowest zoom of the 256 set is part of no tile of the default set,
and it is left out and counted. The check is passed over for another
edition, as the snapshot is.

- Measured, on the Washington sectional: 1,827 tiles of 512 pixels are each
  the four of 256 pixels, from 6,864 tiles of 256. 218 of them have a tile of
  the four missing. The 2 tiles at zoom 5 of the 256 set have no larger
  tile, and are left out.
- Threshold: no pixel differs, and no tile is in one set only.

For the two merged sectionals it is 3,907 tiles of 512 pixels, from 14,947
tiles of 256, with 3 left out. For the pair of two scales it is 1,827 tiles of
512 pixels, from 6,864 tiles of 256, with 2 left out. Its 256 set is written
with `--max-zoom 12`, one zoom finer than the default set, since its tiles
have the pixels of the default tiles one zoom finer.

### The checks, checked

A comparison that cannot fail proves nothing. So every run also repeats
four of the checks with one side moved by one pixel, and requires them to
fail. It repeats the check of the tile sizes with the 256 set moved one tile
east, and requires that to fail. A run for merged charts repeats the merging
check with the charts laid over one another the other way, and requires that
to fail. A run for charts of different scales also holds the merged map of
the joined zoom one pixel east against GDAL's tiles, and requires that to
fail.

- Position, with the chart laid one pixel too far east: every position is
  1.0 pixel from GDAL's, a million times the threshold.
- Pixels, with viGeo's tiles moved one pixel east or south: every zoom must
  fail by its own thresholds, and does. At zoom 11, 19.9 percent of the
  pixels differ moved east and 19.7 percent moved south. At the lower zooms
  between 11 and 35 percent differ. No pixel of the moved tiles is a tie:
  ties are looked for in the tiles as they are.
- Boundary, with the boundary moved by one pixel of the highest zoom: the
  west limit moved east leaves 15,672 chart pixels outside, the south limit
  moved north 20,749, and the cut-outs moved west 19,535.
- Sheet, with the file one pixel wider, one pixel higher, or moved by one
  of its own pixels aside or down: each must fail, and does. Moved aside,
  a corner lies 5.0e-4 of a degree off, fifty times the threshold. Moved
  down, 3.8e-4.
- Tile sizes, with the 256 set held one tile too far east: 245,319,978 of
  488,374,272 pixels differ, in 1,834 tiles, and 92 tiles are in one set
  only.
- The joined zoom of the pair of two scales, with the merged map one pixel
  east: 146,467,499 of 1,318,363,648 pixels differ from GDAL's.

Once, by hand, on 2026-12-24, GDAL's side of that pair was also made the
wrong way, with the sectional reprojected straight onto the grid of zoom 12
in place of being repeated. Three checks failed. At zoom 11, 45,776,445 of
345,243,648 pixels differed, by up to 255. Of zoom 12's 1,320,943,616 pixels,
94,308,661 differed from the merged map. And all 108 tiles along the seam
differed.

## A chart that crosses the 180° meridian

One chart of the list crosses the 180° meridian: the East chart of the
Western Aleutian Islands sectional, which lies from 178°E to 172°21'W.
[cropping.md](cropping.md) tells how its boundary is measured. On the web
map the meridian is the map's edge, so the chart's outline has points at
both edges: of its 45,800 outline points, 30,689 lie east of the west edge,
up to 851.5 km from it, and 15,111 lie west of the east edge, up to
316.2 km from it. viGeo and the scripts that make GDAL's side had to learn
what that means. Every other chart gets the same commands and numbers as
before. The last part of this section tells how that was shown.

**The box.** The box of the outline is taken by one rule, in viGeo and in
`scripts/gdal-tiles.sh` and `scripts/gdal-positions.sh`. The plain box is
taken first. If it is wider than half the web map, every x west of 0 is
moved east by the width of the web map, and the box is taken again. The
narrower of the two is kept. East's plain box is nearly as wide as the web
map. The moved box runs from 19,721,272 to 20,889,053 m, which is 1,167,781
m wide, and so it runs past the web map's east edge, at 20,037,508 m. At
zoom 11, with tiles of 512 pixels, it covers 61 tile columns, 17 before the
edge and 44 after it, and 24 tile rows. At zoom 12, with tiles of 256
pixels, it was 121 columns, 33 before the edge and 88 after it, and 48
rows. A box that ends at the edge, on a tile line, does not cross.

**One reprojection.** GDAL reprojects the box in one piece, with
`gdal raster reproject`, as for any chart. It takes a box that runs past
the east edge without a message. For East the raster is 31,232 by 12,288
pixels, which is 61 by 24 tiles of 512 (it was 30,976 by 12,288, 121 by 48
tiles of 256, before M15). One reprojection over the box gives the
same pixels as two, one on each side of the edge. This was tried on a strip
of two tile columns on each side of the edge, at three places along the
chart, and on the whole chart, 380 million pixels: 0 pixels differ.

**The crop.** The polygons are the ones `vigeo info` prints. For a chart
that crosses the meridian it places the boundary as `vigeo tile` does:
each longitude of the chart list on the copy of the web map that lies
nearest the middle of the chart's box, with the web map taken twice side by
side, from -20,037,508 to 60,112,525 m. A cut-out is that double map with
the cut-out as a hole, and a side with no east limit runs to the double
map's edge. The outer ring has to be so wide. Where it ends at the first
edge and a hole reaches past it, `gdalwarp -cutline` keeps the inside of
the hole on the part past the edge, and nothing else, and says nothing.
Tried on a raster of 1,024 by 512 pixels with one hole across the edge, the
half past the edge kept 138,062 pixels, those inside the hole, where it
should have kept the other 124,082. That is what an even-odd fill of the
two rings gives, but it was not looked up in GDAL's code. With the ring
from -20,037,508 to 60,112,525 m both halves are the same pixels as when
each part is cropped on its own. The polygon of the limits is a plain one,
and crops the same pixels either way.

**The cut at the edge.** `gdal raster tile` loses all of a raster that
lies past the east edge, and says nothing. Given East's reprojected raster
whole, before any crop, it wrote the 1,946 tiles of the part west of the
edge, and none of the 5,314 tiles of the part east of it (with tiles of 256
pixels). So the cropped raster is cut at the edge with `gdal_translate
-srcwin`, into two parts of 8,704 and 22,528 pixels (8,448 and 22,528 with
tiles of 256). The east part is given its true place, one width
of the web map to the west, with `-a_ullr`, and the two parts are tiled
one after the other into the same folder, with the same options as for any
chart. That is right because the meridian is a tile edge at every zoom from
1 up, so no tile of any zoom holds both parts, and each lower zoom is made
from tiles of one part. At zoom 5 the chart is two tiles, 5/31/10 and
5/0/10, and viGeo's file has the same two. `gdal raster tile` does not refuse a folder
that has tiles in it. It keeps those that are there when the new tiles have
other names, and it writes over one of the same name without a word. So the
script checks that no tile is in both parts. After the first part it lists
every tile with its checksum, and after the second it lists them again. The
first part's tiles must all be west of the meridian, in the large columns
of their zoom, and be as they were. Every new tile must be east of it, in
the small columns. If not, the script stops with an error. For East it
found 347 tiles west of the meridian and 1,244 east of it, and viGeo writes
the same 1,591. With tiles of 256 pixels it was 1,295, 4,830 and 6,125.

**Positions.** The grid of reference positions is taken by the same box
rule, so for East it runs past the east edge: 697 positions, 41 columns by
17 rows, 30 km apart. GDAL takes a position past the edge back to the chart
as it takes one on the map. `gdaltransform -i` gives the same chart pixel
for an x and for the same x moved by a whole width of the web map, either
way, within 1.7e-10 of a pixel. viGeo is asked at the same x. The farthest
it lies from GDAL's is 1.664e-10 of a chart pixel, at 20,820,000 m, which
is 782 km past the edge.

**The header.** The header of a PMTiles file has room for a box that is in
order only. viGeo's writer takes bounds with the west greater than the east
as a box that crosses the meridian, as GeoJSON writes it (RFC 7946,
section 5.2). The header then gets the whole width, -180 to 180, with the
box's latitudes, and its center is the middle of the box that is covered.
The check for such a chart asks that the header gives -180 and 180, and
that the center lies between the sheet's most western and most eastern
corner, with the longitudes east of the meridian taken as more than 180,
and between its most southern and most northern corner. East's header gives
-180 to 180 east and 51 to 53.28732 north, with its center at 177.175221
west and 52.14366 north. How a map viewer shows a box of -180 to 180 was
not tried. The test reads the header's box to find the file's tiles, as
told under "How viGeo's side is read". With -180 to 180 it asks for every
column of the rows between the box's latitudes, and the number of tiles it
finds must still equal the file's own count.

**The boundary check.** Whether a chart crosses is read from its `sheet`
line in the chart list, apart from the code that tiles: the longitudes of
its corners lie more than 180 degrees apart, as 177°E and 172°W do. A sheet
is far narrower than half the world, so only a sheet with corners on both
sides of the meridian has that, however it lies in its file. (Until the IFR
low charts came, the rule was that the west corners lie east of the east
corners. The sheet of L-2 lies turned by 80 degrees, with both left corners
east of its right corners, and was taken for a chart that crosses.) For
such a chart check 7 places the boundary on the grid by its
own formulas as before, with a longitude west of 0 taken as more than 180,
so that the boundary is in one piece, and with a side that has no east
limit at twice the grid's width. A tile pixel east of the meridian, in the
small columns of the grid, is moved along by one width of the grid before
it is held against the boundary. A place has its true longitude, and is
moved the same way. The picture of the whole chart that check 6 makes shows
such a chart in one piece, with the tiles east of the meridian after those
west of it. Tests that need no chart hold that East is the only chart of
the list that crosses, that its boundary lies past the grid's east edge,
that the pictures and the columns come in the order told, and that the
places of both sheets lie where their boundaries say. They also hold that
East's places do not lie there when the boundary is placed as for a chart
that does not cross.

**The two charts' results.** Both charts were compared on 2026-12-16, with
tiles of 256 pixels, before M15, on the files of edition 99, as a chart
outside the sample set is: with
`VIGEO_EDITION=current scripts/compare.sh` and the chart's short name, from
`testdata/current/`. Each run passed 50 tests, with the thresholds as they
are. The test program was run again on the same tiles later that day, with
two more tests, and passed 52 for each chart, with the same numbers. The
snapshot and the pictures were passed over, as they are for any
chart that has no saved reference, and so were the merging checks. The
bounds check was passed over for West, which does not cross. East then
joined the sample set: see "East as a sample" below.

| | West | East |
|---|---|---|
| Positions, the farthest from GDAL's | 1.684e-10 of a chart pixel | 1.664e-10 |
| Tiles, on both sides, zooms 5 to 12 | 5,978 | 6,125 |
| Pixels at zoom 12 that differ | 0 of 290,324,480 | 0 of 297,140,224 |
| Pixels in all that differ, and by how much at most | 252,729 of 391,774,208, in 288 tiles, by 3 | 187,263 of 401,408,000, in 270 tiles, by 2 |
| Pixels on one side only, and ties | 0 and 0 | 0 and 0 |
| Chart pixels outside the boundary | 0 of 278,315,862 | 0 of 286,207,787 |
| Places | 6 gone, 5 there | 6 gone, 5 there |
| Sheet: the farthest corner from where it was measured | 4.4e-7 of a degree | 4.7e-7 |
| viGeo's time to tile, on 16 threads | 37.5 s | 40.2 s |
| viGeo's memory, at most | 119.5 MB | 135.8 MB |
| The whole run of `compare.sh` | 4 min 20 s | 5 min 28 s |

The checks that must fail do. With viGeo's tiles one pixel east, 3.3
percent of the pixels at zoom 12 differ from GDAL's on West and 3.5 on
East. One pixel south it is 3.2 and 3.5. With the boundary moved by one
pixel, 26,368 chart pixels lie outside on West when the south limit is
moved, and 757 when the cut-outs are. On East 10,066 lie outside for the
west limit, 27,393 for the south limit and 531 for the cut-outs. The check
of the sheet fails on a file one pixel wider, one pixel higher, or moved
one pixel aside or down.

The averaging check, number 4, finds no difference but the means that end
in exactly one half, as for every chart. The whole runs took longer than
the one to two and a half minutes given under "Running it". No cause was
looked for.

**East as a sample.** The owner decided with the plan, on 2026-12-16, that
East joins the sample set. It is the only chart that crosses the meridian,
so CI is to run it. It has what the other samples have: GDAL's report, the
reference positions and a snapshot, in
`crates/cli/tests/reference/western-aleutian-islands-east-ed99.*`, a
picture in `docs/sample-set/western-aleutian-islands-east.png`, and a job
of its own in `.github/workflows/ci.yml`. West is not in the sample set and
is compared as before. `scripts/fetch-sample.sh` fetches the FAA's zip file
for it, which is the one download of this work: 14,748,699 bytes, with the
SHA-256 `85a1e27dda4982aac37d5072c180f5503252616058854069f0d962d5b87c85b1`,
the same as was recorded on 2026-12-02. The unpacked files are those in
`testdata/current/`, byte for byte. A copy of the zip file is kept on
GitHub, unaltered, as the release file
`sample-chart-western-aleutian-islands-99`, uploaded with the owner's go
on 2026-12-18.

`scripts/gdal-positions.sh` has East in its list of charts now, and gives the
saved reference positions byte for byte: 697 positions, 41 columns by 17 rows,
30 km apart. `scripts/compare.sh western-aleutian-islands-east`, with the pinned
edition and the saved references, passed every check, 52 tests, in 4 minutes 2
seconds, with tiles of 256 pixels. At zoom 12 0 of 297,140,224 pixels differ,
and the farthest position is 1.664e-10 of a chart pixel. viGeo held 134.7 MB on
16 threads, and its tiles were the snapshot: 6,125 tiles and a file of
42,492,916 bytes. The picture of the whole tiles is 183,846 bytes. The other six
samples and the pair, washington+new-york, were run again with the same code and
passed 52 tests each, and their snapshots are as they were. On GitHub the job
for East passed on 2026-12-18, in CI run 50220074884, with the numbers that
"GDAL's two builds, and viGeo on two platforms" gives. Since M15 East has 1,591
tiles and a file of 26,776,832 bytes, and passes 54 tests:
[sample-set.md](sample-set.md) has the numbers.

**Every other chart gets the same.** This was shown for the scripts and for
the checks. The box step of `gdal-tiles.sh` and the grid step of
`gdal-positions.sh`, as they were before and as they are, were run on the same
outline points, made once by `gdaltransform` in the pinned container, for nine
charts: the Washington, Point Barrow, Hawaiian Islands, New York, Dutch
Harbor, Cold Bay and Western Aleutian Islands West sectionals, the
Baltimore-Washington terminal area chart, and L-34. The boxes at zooms 5, 12
and 13 and the grids of positions are the same, character for character.
East's are not, as they should not be: its box at zoom 12 was the width of the
web map, 1,048,576 by 12,288 pixels, and was 30,976 by 12,288 after that
change, with tiles of 256 pixels. With tiles of 512 it is 31,232 by 12,288 at
zoom 11. The Washington sectional and L-34 were also compared as a whole, once
with the scripts and the test file as they were, 43 tests, and once with the
new ones, 50 tests. Every line that the two runs print is the same, but for
the names of the new tests and the times. The other six samples and the pair
were run again too, with the new scripts and East in the list, and pass with
their snapshots unchanged. For viGeo's side, the same bytes were shown for all
54 charts that were in the cycle: [chart-cycle.md](chart-cycle.md) tells it.

## GDAL's two builds, and viGeo on two platforms

This part was measured in M12 and M13, with tiles of 256 pixels and zoom 12
as the highest zoom, and it was not made again for M15. CI runs on M15's
form, tiles of 512 pixels and the new PNG writer, since it came into `main`,
and passes. Its numbers there were not read for this part, so no number of
GitHub's below applies to M15's form.

**Why.** In the manifest of the cycle's third set, the comparison's
`pixels` and `positions` lines on GitHub differ from the Mac's for 39 of
the 41 charts, though viGeo's tile files are the same bytes on both. For
the Washington sample the `pixels` line was known to differ: check 3 gives
869,918 differing pixels on the Mac and 869,916 on CI's Linux machine, and
the M7 entry of the changelog found GDAL's lower zooms not the same on the
two machines. New on 2026-12-05 was that it shows for 39 of the 41 charts,
and that the `positions` line differs too. It was looked into on the Mac
the same day, with two charts. The numbers of GitHub's run are in
[chart-cycle.md](chart-cycle.md), under "On GitHub".

**The setup.** GDAL's pinned image holds a build for Arm (linux/arm64) and
a build for x86-64 (linux/amd64), and Docker takes the one for the
machine. On the Mac, which is Apple silicon, the tag runs the Arm build
(`uname -m` says aarch64). GitHub's machines are x86-64 Linux: the log of
CI names the toolchain 1.100.1-x86_64-unknown-linux-gnu. For the check the
x86-64 build was pulled on the Mac by its digest,
`sha256:dab1ba40a7e1bae196db8ce29263f53478f24068eb07e6bb8ac3b2b8000dd9d0`,
a download of 40 MB, with the owner's go of 2026-12-05. Run with
`--platform linux/amd64` it says x86_64, GDAL 3.13.3 and PROJ 9.8.1. Docker
Desktop emulates it on the Mac. The tag was not moved: it still names the
Arm build on the Mac, and the scripts run as before.

No file of the repo was changed for the check. `scripts/compare.sh` ran as
it is. A stand-in named `docker`, first in the PATH for the x86-64 runs
only, put the x86-64 build in place of the tag in each `docker run`, and
refused any other image. Its log shows that every `docker run` of those
runs used the digest with `--platform linux/amd64`. Each run had its own
folder through `VIGEO_EDITION` (clones of the chart files, no download), so
the Mac's set and its other outputs were not touched. Two charts were run,
of the edition in effect: the Baltimore-Washington terminal area chart
(edition 6) and the Washington sectional (edition 99, the same bytes as the
pinned sample chart).

**The four runs.** Each chart was run with each build. All four runs
passed, 43 tests each.

| Chart | GDAL's build | `pixels`: differ from GDAL's | `positions`: the farthest from GDAL's |
|---|---|---|---|
| Baltimore-Washington terminal area chart | Arm | 684,492 of 254,672,896, in 211 tiles | 3.080e-10 of a chart pixel, at -8520000 4664000 |
| Baltimore-Washington terminal area chart | x86-64 | 685,687 of 254,672,896, in 211 tiles | 2.836e-10, at -8488000 4792000 |
| Washington | Arm | 869,918 of 449,970,176, in 292 tiles | 2.601e-10, at -8180000 4320000 |
| Washington | x86-64 | 869,916 of 449,970,176, in 292 tiles | 2.473e-10, at -8040000 4320000 |

- The two Arm rows are the Mac's lines in its manifest, digit for digit.
- The terminal area chart with the x86-64 build: both lines are GitHub's,
  digit for digit.
- Washington with the x86-64 build: the `pixels` line is GitHub's. The
  `positions` line is not: GitHub has 2.074e-10 at -8640000 4260000.
- For each chart, viGeo's tile file is the same bytes in both runs, and the
  same as in the Mac's set.
- The rest of each `pixels` line is the same in all four: 0 pixels with
  chart on one side only, and 0 ties.

**GDAL's tiles, the two builds.** The tiles of GDAL's Arm build were held
against those of its x86-64 build, for both charts.

| | Baltimore-Washington terminal area chart | Washington |
|---|---|---|
| Tiles on each side, same names | 3,886 | 6,866 |
| Tile files that differ | 66 | 56 |
| Pixels that differ | 2,881 | 293 |
| At the highest zoom | 0 | 0 |
| Largest difference in a color value | 1 | 1 |
| Alpha differs | never | never |

Tile files that differ, by zoom. Terminal area chart: zoom 7: 2, 8: 3, 9: 6,
10: 8, 11: 17, 12: 30, 13 (highest): 0. Washington: zoom 5: 1, 6: 2, 7: 4,
8: 9, 9: 10, 10: 10, 11: 20, 12 (highest): 0. Pixels that differ, by zoom.
Terminal area chart: 7: 13, 8: 35, 9: 114, 10: 252, 11: 800, 12: 1,667.
Washington: 5: 36, 6: 12, 7: 7, 8: 21, 9: 54, 10: 38, 11: 125.

Where they differ. The rule is the one that "The lower zooms" under "How
GDAL is set up" gives for GDAL's `average`: a color is the mean of the
pixels above that are not transparent. A pixel is first-hand here when its
four pixels at the zoom above are the same in both builds.

- 1,873 of the 2,881 pixels are first-hand (terminal area chart), and 228
  of the 293 (Washington). The others, 1,008 and 65, have a pixel above
  that differs between the builds already.
- For every first-hand pixel, every color value that differs has an exact
  mean that ends in one half: 2,002 of 2,002 values (terminal area chart)
  and 245 of 245 (Washington). One build has the value above the half and
  the other the value below it.
- Which build has the higher value is not fixed. Terminal area chart: the
  Arm build in 1,290 values, the x86-64 build in 712. Washington: 116 and
  129. Both directions are found within one tile, in 26 of the 45 tiles
  (terminal area chart) and 19 of the 38 (Washington) that hold first-hand
  pixels.
- Each build's own lower zooms follow the rule from its own zoom above, except
  for means ending in one half that the build has one lower. For the Arm build
  on Washington the counts are those that the table of check 4 had before M15
  (zoom 11: 835,252 such means, 400,115 one lower). The x86-64 build has 400,142
  one lower at zoom 11.

**GDAL's reference positions.** The file of reference positions
(`positions.txt`, made by `scripts/gdal-positions.sh` with `gdaltransform`)
gives each chart pixel and line with 15 significant digits. For a value
above 10,000 one step of the last digit is 1e-10 of a chart pixel. The
files of the two builds differ in 1,275 of 1,452 lines (terminal area
chart) and 1,084 of 1,728 (Washington), in the last digits. The largest
difference is 4.0e-11 of a chart pixel (terminal area chart) and 1.0e-10
(Washington). The positions on the web map, the first two columns, are the
same. Each build repeats itself: made a second time, each of the four files
is the same bytes. The Arm build's two files are also the same bytes as
those made on 2026-12-02.

**viGeo's own position math, macOS and Linux.** A program that is not in
the repo did what the position test does, with the test's own lines copied,
and printed viGeo's chart pixel and line for every position with all their
bits. It was built for macOS and for Linux (Rust's target
aarch64-unknown-linux-musl, run in GDAL's Arm container): the same
processor, another system. Built for macOS it gives the four `positions`
lines of the table above.

- On Linux viGeo's positions have other bits at 220 of 1,452 positions
  (terminal area chart) and at 288 of 1,728 (Washington). The largest
  difference is 6.9e-11 of a chart pixel, in the line (the row). In the
  pixel (the column) it is 2.7e-12 (terminal area chart) and 4.5e-12
  (Washington).
- That moves a `positions` line. Against the Arm build's file, the terminal
  area chart gives 3.080e-10 at -8520000 4664000 on macOS and 3.065e-10 at
  -8608000 4600000 on Linux. The other three lines are the same on both.
- On macOS, a build without optimization (debug) against the release build:
  for Washington 48 of 1,728 positions have other bits (largest 3.5e-11 of
  a chart pixel), for the terminal area chart none. The four lines are the
  same.
- viGeo's projection code (`crates/proj`) calls the standard library's
  `powf`, `tan`, `sin`, `cos`, `ln`, `sinh`, `exp`, `atan`, `atan2`,
  `hypot` and `sqrt`. Rust's documentation (std 1.100.1) has a note on
  `sin` and on `powf` that says: "The precision of this function is
  non-deterministic". It says that the precision varies by platform and by
  Rust version. For `sqrt` it says that the result is the exact one,
  rounded, as IEEE 754 specifies. Which function gives the other bits was
  not looked at.

**Since 2026-12-18 (M13).** The measurement above is small, and the largest
difference it found is not the largest there is. On 2026-12-16 and
2026-12-17 a program that is not in the repo, built for macOS and for Linux
in the same way, worked out 17,981,600 sampled positions of the Washington
sheet and as many of the Kansas City sheet, with the standard library's
functions that the code used then. On Washington 3,042,324 positions (16.919
percent) had other bits on Linux than on macOS, and the largest difference
was 1.346e-10 of a chart pixel, in the row. On Kansas City 3,038,815
(16.900 percent) had other bits, and the largest difference was 1.021e-10.
For all 54 charts then in the set, every position of every top-zoom tile
that the sheet's outline reaches was worked out, 26.8 billion in all, and
in all 408,972 tiles at least one position had other bits. So 6.9e-11 is
not the largest difference seen.

Since M13 `crates/proj` has its own versions of those functions, all but
`sqrt`, which stays the standard library's and is exact everywhere. They are
copied from the `libm` crate, version 0.2.16. A test, `same_bits.rs`, holds
the bits of a fixed grid of positions, and it gives the same three numbers
on macOS, on Linux on Arm (musl, in GDAL's container) and in wasm. With the
crate itself in a scratch copy, 0 of 17,981,600 sampled positions differed
between macOS and Linux on each of the two sheets, and 0 of the 408,972
tiles. Which of the standard library's functions gave other bits on Linux
than on macOS was still not looked at. On the Mac, each of the twelve was
taken from the standard library again, one at a time, and each time at least
one of the test's three numbers changed. So each of the Mac's twelve gives
other bits than the copy somewhere in the test's grid. On x86-64 Linux the
test ran on GitHub, in the `check` job of CI run 50408602332 of 2026-12-18,
on commit `3739015`, and its three tests pass: the same three numbers. On
Linux on Arm with glibc it passed in the `pi` job of that run, and in wasm
under Node v24.24.0 in the `browser` job. The `positions` lines of the table
above were made with the standard library's functions. Made again
on the Mac on 2026-12-18 with the new math, against GDAL's Arm build, the
terminal area chart's line is 3.065e-10 at -8608000 4600000, which was
Linux's line, and Washington's is 2.601e-10 at -8180000 4320000, as it was.
[platforms.md](platforms.md) tells the rest.

**viGeo's tiles, macOS and Linux.** `vigeo tile`, built for macOS and for
Linux (the same Arm target, in GDAL's Arm container), wrote three charts
into folders: the terminal area chart (3,886 tiles), Washington (6,866) and
Kansas City (7,019). Every tile file is the same bytes on both. Kansas City
has the one tie (check 3, "Ties"): at tile 12/1026/1552, column 99, row 48,
viGeo's row lies 2.9e-11 under the value that decides which chart pixel is
taken (885 - 1e-10 against viGeo's 884.9999999998709). Both builds have
184,152,152 there.

GitHub (x86-64 Linux) and the Mac wrote the same bytes for all forty-one
charts of the third set, and since then for all fifty-four of the fourth
and all fifty-six of the fifth. With Linux on Arm that makes three
platforms, and no tile differs between them for the charts tried. It is
not a proof for every chart. viGeo's positions are not the same bits on
every platform, so a pixel whose center lies closer to the line between two
chart pixels than the platforms differ could come out with the other chart
pixel. None was found.

Since 2026-12-18 (M13) this holds for more charts, and the cause is gone on
the platforms tried. The 56 charts of the published set, tiled again with
M13's code, are the same bytes as the published files, on the Mac (56 of 56)
and on Linux on Arm (56 of 56, Rust's target aarch64-unknown-linux-musl, in
GDAL's container). And viGeo's positions are the same bits on macOS, on Linux
on Arm and in wasm, as far as the test's grid shows. A pixel can no longer
take another chart pixel on these platforms because of other last bits. The
test also passes on GitHub's x86-64 machine (run 50408602332), and the eight
comparisons passed there with M13's code, each holding viGeo's tiles against
its snapshot. The 56 charts of the published set were not tiled again on
GitHub: no run of the cycle has made a manifest since M13.

**The two Western Aleutian Islands charts, on GitHub.** The Mac compared
both with the Arm build only, on 2026-12-16. On GitHub the comparison uses
GDAL's x86-64 build, so they are now compared with that build too: in CI
run 50220074884 of 2026-12-18, where East's job was the first run of East
on GitHub, and in the cycle's run 50276909534 of the same day, which
compared both. In CI East's positions were within 1.655e-10 of a chart
pixel, 0 chart pixels lay outside the boundary, the header gave -180 to 180
with its center at 177.175221 west, and the program held 134.9 MB. In the
cycle's run the numbers on GitHub and on the Mac are these. The
`positions` line is the farthest distance from GDAL's, in chart pixels. The
`pixels` line is the count of pixels below full detail that differ from
GDAL's.

| | West, GitHub | West, Mac | East, GitHub | East, Mac |
|---|---|---|---|---|
| `positions` | 1.684e-10 | 1.684e-10 | 1.655e-10 | 1.664e-10 |
| `pixels` | 252,726 | 252,729 | 187,247 | 187,263 |
| Pixels at zoom 12 that differ | 0 | 0 | 0 | 0 |

The `structure` and `boundary` lines are the same on both machines for both
charts. The memory on GitHub was 120.5 MB (West) and 133.7 MB (East). It is
the same kind of difference as for the other charts. The tile files are the
same bytes on both machines.

**What this shows.**

- The `pixels` line goes with GDAL's build, not with the machine: the
  x86-64 build, run on the Mac, gives GitHub's count for both charts, and
  the Arm build gives the Mac's. The two builds differ only at the lower
  zooms, by 1, and every first-hand difference is a mean ending in one half
  that one build takes up and the other down.
- The `positions` line depends on two things: the last digits of GDAL's
  reference, which differ between its builds, and the last bits of viGeo's
  own positions, which differ between platforms. Each is of the order of
  1e-10 of a chart pixel or less. The threshold is a millionth of a chart
  pixel, ten thousand times that.
- The thresholds do not depend on any of it. Every run passed.

Since 2026-12-18 (M13) the second of the two things is gone between macOS,
Linux on Arm and wasm: viGeo's own positions are the same bits there. The
first, the digits of GDAL's reference, stays.

**The `positions` lines in CI, before and after M13.** In CI the reference
positions are the repo's saved files, the same bytes on GitHub and on the
Mac. So a `positions` line can differ between the two only if viGeo's own
positions do. In run 50347643023, on commit `ff7be02`, which is the code from
before M13, Washington's line on GitHub was 2.201e-10 at -8640000 4320000.
On the Mac, with the same saved file, it was 2.601e-10 at -8180000 4320000.
So before M13 viGeo's own positions had other bits on x86-64 Linux than on
the Mac. East's line in CI was 1.655e-10 in run 50220074884, also before M13.
In run 50408602332, on commit `3739015`, the `positions` line of each of
seven charts equals, digit for digit, the Mac's line of 2026-12-18 with the
same code:

| Chart | The farthest from GDAL's, in chart pixels, in CI and on the Mac |
|---|---|
| Washington | 2.601e-10, at -8180000 4320000 |
| Point Barrow | 1.699e-10, at -16200000 10320000 |
| Hawaiian Islands | 1.514e-10, at -17425000 2250000 |
| Baltimore-Washington terminal area chart | 3.065e-10, at -8608000 4600000 |
| L-34 | 1.389e-10, at -8075000 4600000 |
| New York | 2.535e-10, at -8575000 4975000 |
| Western Aleutian Islands East | 1.664e-10, at 20820000 6660000 |

So since M13, against the saved reference files, the line is the same on
GitHub's x86-64 machine and on the Mac. In that run the `pixels` lines for
Washington (869,916 of 449,970,176, in 292 tiles) and for the terminal area
chart (685,687 of 254,672,896, in 211 tiles) are the counts that this page
already gives for GDAL's x86-64 build.

**Not accounted for.** Washington's `positions` line on GitHub is 2.074e-10
at -8640000 4260000. None of the four combinations tried on the Mac gives
it: GDAL's two builds, each with viGeo's positions made on macOS and on
Linux for Arm. All four give 1.746e-10 at that position, and 2.473e-10 at
-8040000 4320000. At both positions viGeo's bits are the same on macOS and
Linux, and GDAL's two builds print the same text. GitHub's farthest is
2.074e-10. So GitHub has more than the Mac at the first position, and no
more than 2.074e-10 at the second, where the Mac has 2.473e-10. On GitHub
at least one of the two sides has another value at these positions. GDAL's
x86-64 build, run on a real x86-64 processor, could print another last
digit than it does emulated. Or viGeo's positions could have other bits on
x86-64 Linux. The two were not told apart. That needs a run on GitHub's own
machines.

Since 2026-12-18 (M13) the test of the bits, `same_bits.rs`, has run in the
`check` job, on GitHub's x86-64 machine, in run 50408602332, and it passes.
It says nothing about GDAL's digits. What is known now, and no more:

- The line above, 2.074e-10 at -8640000 4260000, is a line of the cycle's
  manifest, of the third set on 2026-12-05. In the cycle GDAL's reference is
  made fresh, by GDAL's x86-64 build on GitHub. CI's `compare` job holds
  viGeo against the repo's saved reference file instead. So the cycle's line
  and the CI lines above were made against two different reference files, and
  they differ: CI's line for Washington before M13 was 2.201e-10 at -8640000
  4320000.
- The second possibility is shown for CI. Before M13, with one saved
  reference file for both machines, Washington's line was not the same on
  GitHub and on the Mac, so viGeo's positions had other bits on x86-64 Linux
  than on the Mac. Since M13 the lines are the same, for seven charts.
- The first possibility is not ruled out: that GDAL's x86-64 build, run on a
  real x86-64 processor, prints other last digits than it does emulated.
  No run of the cycle has made a manifest since M13, so the cycle's line for
  Washington has not been made again with the new math. Whether the old
  2.074e-10 came from viGeo's old bits alone, from GDAL's digits, or from
  both, is not known.

Not looked at:

- A real x86-64 machine. The x86-64 build ran emulated on the Mac. (Since
  2026-12-18, M13: viGeo's own code ran on GitHub's x86-64 machine, which
  answers the second of the two possibilities for CI. GDAL's reference digits
  from a real x86-64 processor were not compared with the emulated ones.)
- Which emulation Docker used.
- Other charts than the two (for GDAL's builds) and the three (for viGeo's
  tiles on Linux).
- Whether the pixels that are not first-hand are means ending in one half
  themselves.
- What in GDAL makes its two builds take different halves down.
- Which of the standard library's functions gives viGeo's other bits, and
  why the bits change with the optimization.
- viGeo built for x86-64 Linux on the Mac: Rust's target for it is not
  installed, and nothing was downloaded for it.

Since 2026-12-18 (M13) the projections do not call the standard library's
functions any more, but for `sqrt`. Which of them gave the other bits
between the two systems, and why the bits changed with the optimization, was
not looked at. With the copy, a debug build and a release build give the same
three numbers in the test of the bits, on the Mac.

## GDAL as shipped

This was measured once, on 2026-11-28, with tiles of 256 pixels, and is not
part of the checks. It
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
- GDAL's lower zooms are not the same in its two builds, the one for Arm
  and the one for x86-64: the halves they take down differ a little. The
  difference goes with the build and not with the machine it runs on:
  GDAL's x86-64 build, run on the Mac, gives CI's count of pixels that
  differ. The thresholds do not depend on it. "GDAL's two builds, and
  viGeo on two platforms" has the detail.
- GDAL's reference positions differ between its two builds in their last
  digits. The largest difference seen is 1.0e-10 of a chart pixel. See
  "GDAL's two builds, and viGeo on two platforms".
- viGeo's own positions do not have the same bits on macOS and on Linux.
  The largest difference seen is 6.9e-11 of a chart pixel. The tiles are
  the same bytes on both for the three charts tried. See "GDAL's two
  builds, and viGeo on two platforms". (Since 2026-12-18, M13: a wider
  measurement found 1.346e-10 as the largest difference, and since M13
  viGeo's positions are the same bits on macOS, on Linux on Arm and in wasm.
  The tiles of all 56 charts of the published set are the same bytes on the
  Mac and on Linux on Arm. On GitHub's x86-64 machine the test of the bits
  passes, and the `positions` lines of seven charts are the Mac's. See
  [platforms.md](platforms.md).)
- With bilinear, cubic or lanczos for the lower zooms, GDAL writes extra,
  nearly empty tiles one tile beyond the data: 600 tiles against 566 in a
  trial block. With `average` it does not.
- GDAL's two ways of cropping to a polygon keep different pixels. The
  warper's cutline keeps those whose centers are inside, and the newer
  `gdal raster clip` keeps all that the polygon touches. "The crop" above
  has the detail.
- `gdal raster tile` writes no tile at all of a raster that lies past the
  web map's east edge: it exits with 0 and says nothing. Given the whole
  raster of a chart that crosses the 180° meridian, it wrote the 1,946
  tiles of the part west of the edge and none of the 5,314 east of it, with
  tiles of 256 pixels.
- `gdalwarp -cutline` keeps the wrong pixels, with no message, where a hole
  reaches past an outer ring that ends at the web map's east edge: past the
  edge it keeps the inside of the hole and nothing else. An outer ring that
  reaches to three times the edge gives the right pixels. "A chart that
  crosses the 180° meridian" above has the detail.

## Not compared yet

- Other resampling methods, at full detail or below it.
- The pair of two scales with GDAL's build for x86-64, which CI runs. It was
  compared on the Mac only, with the build for Arm.
- A pair of charts whose highest zooms are two or more apart, and a pair with
  an IFR enroute chart. Only the pair above, one zoom apart, is compared.
- Other tile sizes against GDAL. Only 512 pixels is compared with GDAL. The
  set of 256 pixels is held against the set of 512 (check 11), and sizes
  above 512 are not compared at all. The memory budget is promised for 256
  and 512 only.
- Whether the snapshot is the same on every platform (M13). On 2026-12-05
  `vigeo tile`, built for Linux on Arm, wrote the same tiles as the Mac for
  three charts, the Washington sectional among them. M13 compared more on
  2026-12-18, and [platforms.md](platforms.md) has it. The 56 charts of the
  published set, tiled again, are the same bytes as the published files on
  the Mac and on Linux on Arm. The Washington sectional made in wasm, by Bun
  1.4.4, in Chrome 159, Safari 27.3 and Firefox 140 and in Safari in Xcode's
  iOS simulator, has the same SHA-256 as the file that the Mac made, which
  the snapshot test passes. viGeo's positions are the same bits on the Mac,
  on Linux on Arm and in wasm. On GitHub, in CI run 50408602332 of
  2026-12-18, the snapshot test passed on the file that the `pi` job made on
  Linux on Arm with glibc, and on the file that the `browser` job made in
  wasm under Node v24.24.0, both for Washington. The test of the bits passed
  on GitHub's x86-64 machine too. Not compared yet: the snapshot test on
  those two platforms for any other chart than Washington, and the 56 charts
  of the published set tiled again on GitHub's machines. No run of the cycle
  has made a manifest since M13.
- Washington's `positions` line in the cycle's manifest on GitHub, 2.074e-10
  at -8640000 4260000, which is not fully accounted for. Before M13 viGeo's
  own positions had other bits on x86-64 Linux than on the Mac, which CI's
  lines showed, and since M13 CI's lines are the Mac's. Not known: whether
  GDAL's x86-64 build on a real x86-64 processor prints other last digits
  than it does emulated, and what the cycle's own line is with the new
  math. See "GDAL's two builds, and viGeo on two platforms".
