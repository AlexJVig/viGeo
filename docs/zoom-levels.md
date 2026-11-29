# The zoom levels

`vigeo tile` writes a chart's full-detail zoom and every zoom below it, down
to the zoom at which the whole chart fits in one tile. For a sectional with
256-pixel tiles that is zoom 12 down to zoom 5. Each lower zoom is made from
the one above by averaging blocks of two by two pixels.

The three pictures below are cut out of the tiles themselves, around
Washington National Airport on the Washington sectional, edition 99. Each is
512 pixels square, so each shows twice as much ground across as the one
before. A test requires them to be what the tiles show now
(`docs/comparison.md`, check 6).

**The output is not certified for navigation.**

## Zoom 12, full detail

Cut from the chart with nearest neighbor.

![The chart at zoom 12](zoom-levels/washington-zoom-12.png)

## Zoom 11, one level out

![The chart at zoom 11](zoom-levels/washington-zoom-11.png)

## Zoom 10, two levels out

Airport names, frequencies and the notes in the airspace boxes can still be
read.

![The chart at zoom 10](zoom-levels/washington-zoom-10.png)

## Why averaging

GDAL made the lower zooms of a block of this chart in four methods: average,
bilinear, cubic and lanczos. All four were readable two levels out. Average
was chosen because it gave the smallest tiles, wrote no stray tiles beyond
the chart, and is the one viGeo can check against GDAL value by value.
Lanczos was slightly crisper, with tiles about a quarter larger.

## What the lower zooms cost

Averaged tiles hold many more colors than the chart's own palette, and
compress poorly as PNG. For the Washington sectional, cropped to its main
body:

| Zoom | Tiles | Size |
|---|---|---|
| 12 | 5,039 | 120.8 MB |
| 11 | 1,317 | 83.6 MB |
| 10 | 356 | 28.2 MB |
| 9 | 102 | 8.1 MB |
| 8 | 32 | 2.2 MB |
| 7 | 12 | 0.6 MB |
| 6 | 6 | 0.2 MB |
| 5 | 2 | 0.0 MB |

The lower zooms together are about 123 MB, as much again as zoom 12. A
smaller tile format is a question for a later milestone.
