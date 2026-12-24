# Neighboring charts

`vigeo tile` takes several charts and makes one set of tiles of them:

```sh
vigeo tile "Washington SEC.tif" "New York SEC.tif" out/both.pmtiles
```

![The Washington and New York sectionals in one set of tiles](neighbors/washington-and-new-york.png)

The Washington and New York sectionals as the merged tiles show them, at
zoom 5. The hole in the ocean is where the Washington sheet has its inset
map of Norfolk.

## The rule

1. Each chart is reprojected and cropped by itself, exactly as when it is
   tiled alone.
2. At full detail every pixel comes from one chart. Where two charts both
   have a pixel, the chart named later wins. Nothing is mixed.
3. Where the upper chart has no pixel, because the place is outside its
   boundary or in one of its cut-outs, the lower chart shows.
4. The lower zooms are averaged from the merged top zoom, as for one chart.
5. Charts of different scales have their full detail at different zooms.
   They are merged only up to the lowest of those zooms, which `--max-zoom`
   must give: see "Charts of different scales" below.

GDAL merges rasters the same way. `gdal raster mosaic`, `gdalbuildvrt` and
`gdalwarp` were tried on two small rasters: in all three the raster named
later lies on top, and the one under it shows where the upper one is
transparent.

`lay_over_rgba8` in the `warp` crate lays one raster over another. The
program calls it for each tile that more than one chart reaches.

## Where the two sectionals meet

The New York sectional's body ends at two printed border lines, on 40°N and
on 77°W. The Washington sectional has no border on its north side. It runs
on to the edge of its sheet, which lies between 40.20°N and 40.28°N. So the
two overlap in a strip 25 to 30 km high, from 77°W to the east edge of the
Washington sheet. At full detail they have 15.5 million pixels in common.

The two sheets are not the same picture there. Each is drawn by itself, and
its names, numbers and symbols are set where they fit on that sheet. In 58
percent of the pixels they share, the two charts show something else. So it
matters which one is on top.

![The seam near Harrisburg with New York on top](neighbors/harrisburg-new-york-on-top.png)

**New York on top**, which is how the two are merged in the comparison. The
picture is at zoom 10, around Harrisburg. The seam follows New York's two
border lines: 77°W runs down the picture a third of the way in from the
left, and 40°N runs across it near the bottom. The black corner at the top
left is empty: it is north of the Washington sheet and west of New York's
border.

![The seam near Harrisburg with Washington on top](neighbors/harrisburg-washington-on-top.png)

**Washington on top**, the other way. The same place, made from the two
charts' own tiles. The seam now follows the north edge of the Washington
sheet, which crosses the picture near the top, through Harrisburg.

New York is on top because its seam lies on two round lines that the chart
prints as its border. The edge of the Washington sheet is where the paper
ends, and it cuts through whatever lies there.

Either way, the seam shows in three things:

- A name or a number that lies across the seam is cut, or stands twice,
  once from each chart. "NAVY DEPOT" does, on the 77°W line of the first
  picture.
- New York's border line stays in the tiles, with its tick marks and its
  degree labels. The inner half of the line is inside the chart's boundary.
- A line that crosses the seam would have a step in it wherever the two
  sheets draw the same ground a little apart. None stood out in the seam
  tiles that were looked at, and it is not measured: see the end of this
  page.

## Memory

A thread holds the part of a chart that a block of tiles needs. For a
sectional that is about 2.5 MB, and the most a thread may hold is 4 MB. With
two sectionals under one block it would be 5 MB. So the charts that reach a
block share the 4 MB: where two sectionals overlap, each is held a quarter
of the block at a time. A chart that does not reach a block holds nothing
while that block is made.

Without this the two sectionals held 259 MB on 16 threads, over the budget
of 256 MB. With it they held 204 to 217 MB, and 110 MB on 8 threads. One
chart tiled alone comes out as before, to the byte. Those numbers are of
M11, with tiles of 256 pixels. With tiles of 512 pixels, which M15 made the
default, the comparison's run of the two sectionals held 198.6 MB at most, on
8 threads, and three other runs held 200.5 to 206.2 MB.

## Compared with GDAL

```sh
scripts/fetch-sample.sh washington new-york
scripts/compare.sh washington+new-york
```

GDAL's side is made as for one chart, chart by chart:
[comparison.md](comparison.md) has the setup. Each chart is reprojected to
the pixel grid of the full-detail zoom, which is zoom 11 with tiles of 512
pixels, and cropped to its own boundary. `gdal raster mosaic` then lays the
two rasters over one another on that same grid, with New York named last.
The merged raster is 33,280 by 33,792 pixels. `gdal raster tile` cuts it.

viGeo also tiles each chart by itself in this run, for the first check
below.

| Check | Result |
|---|---|
| Structure | the same 3,907 tiles on both sides, over zooms 5 to 11 |
| Pixels at full detail | 0 of 749,469,696 differ from GDAL's |
| Pixels below full detail | 0.6 % differ, by at most 2 of 255, from zoom 9 down, where the thresholds are 2 to 6 |
| Averaging | GDAL's lower zooms are viGeo's average of GDAL's zoom above, but for means ending in one half |
| Merging | 0 of 749,469,696 pixels are anything but New York's own tile laid over Washington's own |
| Merging, the other way | laid over the other way, 8,976,581 pixels would differ, so the order is checked too |
| Seam tiles | 34 tiles of zoom 11 show both charts, and none differs from GDAL's |
| No gap | of 19,639,101 pixels in a box along the seam, none is empty |
| No gap, checked | in a box beyond both charts, all 2,202,994 pixels are empty |
| Snapshot | every tile's bytes, and the file's |
| Tile sizes | each of the 3,907 tiles of 512 pixels is the four tiles of 256 pixels one zoom finer, laid two by two. The 256 set has 14,950 tiles: 14,947 of them lie in the 3,907, and the 3 at its lowest zoom lie in none and are left out |
| Memory | 198.6 MB on 8 threads, of a budget of 256 MB |

The thresholds are the ones set for one chart. The checks of a chart's
positions and of its boundary are passed over for the merged tiles: each
chart has them in a run of its own. The New York sectional is the sixth
chart of the sample set for that: [sample-set.md](sample-set.md).

The box along the seam lies across the line on 40°N, from Washington's west
border to near its east edge. The box beyond both charts lies north of the
Washington sheet and west of New York's border.

## Numbers

The two sectionals give 3,907 tiles over zooms 5 to 11, 2,859 of them at
zoom 11, in a file of 388 MB (388,322,583 bytes). Tiled alone they give 1,827
and 2,230. On a Mac with eight cores that other work kept busy, the merged
run took 24.6 to 29.7 seconds in three runs, and 42.7 seconds in the
comparison's own run.

Before M15, with tiles of 256 pixels, the two gave 14,950 tiles over zooms 5
to 12, 11,043 of them at zoom 12, in a file of 622 MB. Tiled alone they gave
6,866 and 8,531.

## Charts of different scales

The Washington sectional has its full detail at zoom 11, and the
Baltimore-Washington terminal area chart at zoom 12. They are merged like
this, with the terminal area chart named second, so that it lies on top:

```sh
vigeo tile "Washington SEC.tif" "Baltimore-Washington TAC.tif" out/both.pmtiles --max-zoom 11
```

The rule:

1. Each chart is reprojected and cropped at its own zoom, as it would be
   alone.
2. The charts are joined at the finest of their zooms, zoom 12 here. Each
   pixel of a coarser chart is repeated to bring it there, 2 by 2 for each
   zoom in between. Repeating mixes nothing.
3. There the charts are laid over one another in the order they are named,
   and the zooms below are averaged from that.
4. No tile of repeated pixels is written. `--max-zoom` must be given, no higher
   than the lowest of the charts' own zooms, or the run is refused with a
   message that says what to give.

So the merged file of these two has zooms 5 to 11, and at zoom 11 each pixel
is the mean of four pixels of zoom 12: the terminal area chart's where it
reaches, and the sectional's repeated elsewhere.

The comparison with GDAL covers this pair as
`washington+baltimore-washington-tac`. GDAL reprojects and crops the
sectional at zoom 11 and repeats its pixels on the grid of zoom 12, then lays
the two rasters over one another and cuts tiles down from zoom 12.
[comparison.md](comparison.md) has the setup, the checks and the numbers.

## Not covered yet

- More than two charts. The program takes any number, and two have been
  checked.
- The order. It is the order the charts are named in. Choosing it by rule
  belongs with the chart cycle (M12).
- Charts two zooms apart, and an IFR enroute chart in a pair of two
  scales, compared with GDAL. Only the pair above is compared, and its zooms
  are one apart.
- How far apart the two sheets draw the same ground. Lines that cross the
  seam look continuous within a few pixels at full detail. Four ways of
  measuring it were tried and none gave a clear number, because the sheets
  differ in so many pixels.
- A name that is cut at the seam is not completed from the other chart.
- A chart that crosses the 180° meridian, merged with another chart. A
  chart that crosses is covered since 2026-12-16 for a chart by itself:
  [comparison.md](comparison.md) tells how. It is not merged. `vigeo tile`
  refuses to merge it with another chart, and says so.
