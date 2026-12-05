# Comparing viGeo with GDAL

viGeo's tiles are checked against GDAL's on every change. This page says how
both sides are set up, what the runs showed, and where the thresholds come
from. The checks are in `crates/cli/tests/against_gdal.rs`.

The comparison covers the six charts of the sample set, each cropped to its
main body: every zoom from the chart's full detail down, nearest neighbor
resampling at full detail and averaging below it, and PNG tiles packed into
one PMTiles file. This page describes it on the Washington sectional,
edition 99, whose full detail is zoom 12 and whose lowest zoom is 5.
[sample-set.md](sample-set.md) has the results for the other five. Two of
the charts are also compared merged into one set of tiles:
[neighbors.md](neighbors.md) has that.

## Running it

```sh
scripts/fetch-sample.sh washington
scripts/compare.sh washington
```

`compare.sh` builds viGeo, has it write `out/compare/washington/vigeo.pmtiles`,
has GDAL make its reference tiles in `out/compare/washington/gdal`, and runs
the checks. With another chart's name it does the same for that chart:
`point-barrow`, `hawaiian-islands`, `baltimore-washington-tac`, `enr-l34`
or `new-york`. With `washington+new-york` it merges those two. It needs
cargo and a running Docker, and takes one to two and a half minutes a chart
on a recent Mac. viGeo works on 16 threads in it, whatever the machine has: check 9
says why. CI runs the same script in a "GDAL comparison" job for each chart,
and one for the two merged.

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
| Tile size | 256 pixels | 256 pixels |
| Crop | none | the chart's boundary, a pixel kept when its center is inside |
| Several charts | | each reprojected and cropped by itself, then laid over one another with `gdal raster mosaic` |

Five of these need a word. [neighbors.md](neighbors.md) has the last one.

**Positions.** `gdal raster tile` always interpolates positions within an
eighth of a pixel. The number is fixed in its code, and the command has no
option for it. viGeo projects every pixel. With nearest neighbor a position
that is off by a fraction of a pixel can pick the neighboring chart pixel,
so the two cannot be compared pixel by pixel that way. The reference is
therefore made in steps. `gdal raster reproject` with an error threshold
of 0 makes one raster that lies exactly on zoom 12's pixel grid, over whole
tiles. That raster is cropped, as described below. `gdal raster tile` then
only cuts it. For the Washington chart the raster is 24,320 by 17,920
pixels: 95 by 70 tiles.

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
which crops its zoom 12 raster to one after another before cutting tiles.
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
zoom 12 in M5, and those of the lower zooms in M7. The crop in M8 left them
as they are. The numbers below are for the cropped chart.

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

- Measured: the same 6,866 tiles over zooms 5 to 12. From zoom 12 down they
  number 5,039, 1,317, 356, 102, 32, 12, 6 and 2. GDAL's raster covers
  6,650 tiles at zoom 12, and both sides write the same 5,039 of them: the
  rest are blank, most of them outside the boundary. Neither has a blank
  tile below zoom 12.
- Threshold: no tile on one side only.

### 3. Pixels

Every tile is decoded on both sides and compared pixel by pixel. Two pixels
are the same when both are transparent, or when red, green, blue and alpha
all agree.

**Zoom 12, the highest.**

- Measured: 0 of 330,235,904 pixels differ. Before the crop it was 0 of
  418,840,576.
- Threshold: none may differ, except for ties, which are told below.

With nearest neighbor a tolerance on color would mean nothing: a pixel is
either the same chart pixel or another one. So the threshold is a count.

The brief expected the outermost ring of pixels at the chart's edge to need
leaving out. It does not, with nearest neighbor: viGeo's rule for the edge is
ported from GDAL's warp kernel, and the two agree there too. They also agree
on every pixel along the crop boundary and around its cut-out.

**Ties.** On 2026-12-04 the owner decided that a differing pixel at zoom 12
passes if the test proves that it is a tie. A tie is a pixel whose center
falls on the line between two chart pixels. Nearest neighbor has to take
one of the two there, and the two programs took different ones. The test
calls a differing pixel a tie when all of this holds:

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

At most 8 pixels of a chart may be ties. The number 8 is not the owner's.
It was chosen when the rule was built. The first run measured 1 on the
Kansas City sectional and none on 29 other charts. Every other pixel is
held to the threshold as before: none may differ. A merged set has no such
allowance, and nothing in it is a tie. Ties are looked for in viGeo's tiles
as they are, and not in the tiles moved by one pixel, which must still fail
(see "The checks, checked"). The test keeps the first 64 differing pixels
of zoom 12 to look at. If more differ, the check fails anyway. The rule has
its own tests, which need no chart and run with the plain `cargo test`.

At the lower zooms, the pixel that is averaged from a tie is passed over.
It is not compared, and the test counts it. For a tie at column X and row Y
of zoom 12's grid, that is the pixel at column X >> k and row Y >> k of the
grid of the zoom k below, one pixel at each lower zoom. Every other pixel
keeps the thresholds of the lower zooms. The pixel has to be passed over,
because a difference in a tie reaches it: it is made from the tie and three
pixels that agree, so it differs by a quarter as much, and a tie that
differs by 16 gives 4 at zoom 11, where 1 is allowed.

The first line of the pixel check's output ends with the number of ties,
also when there are none:

    pixels: A of B differ from GDAL's, in T tiles; K of them have chart on one side only, and N at the highest zoom are ties between two chart pixels

The chart cycle puts that line into the manifest as it stands. After the
lines for the zooms, one line for each tie gives its tile and pixel, both
colors and the chart pixel each comes from, where the center falls in the
chart, and how far it is from the line. One more line says how many pixels
were passed over at the lower zooms.

**The Kansas City sectional.** Edition 99 of the Kansas City sectional has
one tie, found on 2026-12-04. Before the rule, 1 pixel of 339,738,624 at
zoom 12 differed, and zoom 11 differed by 4 where 1 is allowed, so the
check failed. With the rule, the check prints this and passes:

    tie: 12/1026/1552 column 99 row 48: viGeo 184,152,152 from chart pixel (16474, 884), GDAL 168,136,136 from (16474, 885); the center falls at column 16474.634489068295807 row 884.999999999870852 of the chart, 1.3e-10 of a chart pixel from the line between them
    passed over at the lower zooms: 7 pixels that are averaged from a tie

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
| 11 | 1,317 | 315,657 of 86,310,912 | 0.37 % | 1 |
| 10 | 356 | 210,444 of 23,330,816 | 0.90 % | 2 |
| 9 | 102 | 187,932 of 6,684,672 | 2.8 % | 2 |
| 8 | 32 | 82,253 of 2,097,152 | 3.9 % | 2 |
| 7 | 12 | 42,239 of 786,432 | 5.4 % | 2 |
| 6 | 6 | 22,482 of 393,216 | 5.7 % | 2 |
| 5 | 2 | 8,911 of 131,072 | 6.8 % | 2 |

- Measured: 869,918 pixels differ, in 292 of the 1,827 tiles. That is 0.7
  percent of the lower zooms' pixels and 0.19 percent of all pixels. Every
  differing value is higher in viGeo's tile, by 1 or 2 of 255. No alpha
  value differs, and no pixel has chart on one side only.
- These counts are from a Mac. On CI's Linux machine 869,916 pixels differ,
  in the same number of tiles. viGeo's tiles are the same on both machines,
  and GDAL's are not: its floating-point rounding takes slightly different
  halves down on another processor.
- Thresholds: a value may lie above GDAL's by at most one for each zoom
  below the highest, so by 1 at zoom 11, 2 at zoom 10, and so on. No value
  may lie below GDAL's. No alpha value may differ. The pixels that are
  averaged from a tie are not compared (see "Ties" above).

The differences are the means ending in one half that GDAL takes down. They
appear only in tiles that GDAL averages in floating point, which are the
ones with transparent pixels in or beside them: the chart's edge, the crop
boundary and the cut-out. The share grows towards the low zooms because
more of each zoom's tiles touch an edge, until at zoom 5 the whole chart is
in two such tiles. The crop gave the chart longer edges, so slightly more
pixels differ than before it, although there are fewer tiles.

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
| 11 | 12 | 835,252 | 400,115 | 0 |
| 10 | 11 | 494,372 | 167,981 | 0 |
| 9 | 10 | 360,582 | 183,338 | 0 |
| 8 | 9 | 154,934 | 47,306 | 0 |
| 7 | 8 | 84,016 | 27,375 | 0 |
| 6 | 7 | 41,027 | 16,153 | 0 |
| 5 | 6 | 11,580 | 5,347 | 0 |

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

### 6. Pictures

`docs/zoom-levels/` holds three pictures cut out of viGeo's tiles around
Washington National Airport, at zooms 12, 11 and 10. `docs/cropping/` holds
two of the cropped chart: the whole of it at zoom 7, and its south-west
corner at zoom 12. The check requires them to be what the tiles show now,
so they cannot go stale. The same command remakes them.

### 7. Boundary

The comparison with GDAL shows that viGeo crops to the polygon as GDAL
does. This check shows that the polygon is where it should be, without
GDAL.

First, every zoom 12 pixel that shows chart must have its center inside the
chart's boundary. The test places the boundary on the pixel grid with its
own formulas, apart from the code that crops.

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

The lower zooms are not held against the boundary by their pixel centers. A
pixel there is the mean of the zoom 12 pixels under it, and where it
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

What it cannot see is anything that is drawn differently on a sheet of the
same size and in the same place, such as an inset that has moved.

### 9. Memory

viGeo must stay under its memory budget while it tiles the chart: 256 MB,
by its own count. [speed.md](speed.md) says where the number comes from and
how the program counts.

The run that makes the comparison's file is the one that is held to it.
`compare.sh` gives it 16 threads on every machine. That is the most the
program takes by itself, and each thread holds memory of its own, so it is
where the program holds the most. The file is the same bytes with any
number of threads, so nothing else in the comparison changes with it.

- Measured: 195 MB held at most, on 16 threads.
- Threshold: 256 MB, and the run must have been made on 16 threads.

### 10. Merging

For two charts merged into one set of tiles, checks 2 to 5 and 9 are made
on the merged tiles, against GDAL's own merging of the same charts. Checks
1, 7 and 8 belong to one chart and are passed over, because each chart has
them in a run of its own. Three checks of the merging take their place: the
merged tiles must be each chart's own tiles laid over one another, the
tiles along the seam must be GDAL's, and no pixel along the seam may be
empty. [neighbors.md](neighbors.md) has them, with their results.

### The checks, checked

A comparison that cannot fail proves nothing. So every run also repeats
four of the checks with one side moved by one pixel, and requires them to
fail. A run for merged charts repeats the merging check with the charts
laid over one another the other way, and requires that to fail.

- Position, with the chart laid one pixel too far east: every position is
  1.0 pixel from GDAL's, a million times the threshold.
- Pixels, with viGeo's tiles moved one pixel east or south: every zoom must
  fail by its own thresholds, and does. At zoom 12, 20.8 percent of the
  pixels differ moved east and 20.6 percent moved south. At the lower zooms
  between 12 and 40 percent differ. No pixel of the moved tiles is a tie:
  ties are looked for in the tiles as they are.
- Boundary, with the boundary moved by one zoom 12 pixel: the west limit
  moved east leaves 15,672 chart pixels outside, the south limit moved
  north 20,749, and the cut-outs moved west 19,535.
- Sheet, with the file one pixel wider, one pixel higher, or moved by one
  of its own pixels aside or down: each must fail, and does. Moved aside,
  a corner lies 5.0e-4 of a degree off, fifty times the threshold. Moved
  down, 3.8e-4.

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
- GDAL's two ways of cropping to a polygon keep different pixels. The
  warper's cutline keeps those whose centers are inside, and the newer
  `gdal raster clip` keeps all that the polygon touches. "The crop" above
  has the detail.

## Not compared yet

- Other resampling methods, at zoom 12 or below it.
- Whether the snapshot is the same on every platform (M13). It is on the
  two tried so far.
