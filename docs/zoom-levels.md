# The zoom levels

`vigeo tile` writes a chart's full-detail zoom and every zoom below it, down
to the zoom at which the whole chart fits in one tile. For a sectional with
512-pixel tiles, the default, that is zoom 11 down to zoom 5. With 256-pixel
tiles it is zoom 12 down to zoom 5. The pixels are the same: a tile of 512
pixels at zoom 11 is the four tiles of 256 pixels at zoom 12, laid two by two.
Each lower zoom is made from the one above by averaging blocks of two by two
pixels.

With `--max-zoom` the program writes the zooms up to that one only. It still
makes the zooms above it, because each zoom is averaged from the one above,
so the tiles that it writes are the same bytes. That is how the overview of
a region is made ([regions.md](regions.md)).

The three pictures below are cut out of the tiles themselves, around
Washington National Airport on the Washington sectional, edition 99. Each is
512 pixels square, so each shows twice as much ground across as the one
before. A test requires them to be what the tiles show now
(`docs/comparison.md`, check 6).

**The output is not certified for navigation.**

## Zoom 11, full detail

Cut from the chart with nearest neighbor.

![The chart at zoom 11](zoom-levels/washington-zoom-11.png)

## Zoom 10, one level out

![The chart at zoom 10](zoom-levels/washington-zoom-10.png)

## Zoom 9, two levels out

Airport names, frequencies and the notes in the airspace boxes can still be
read.

![The chart at zoom 9](zoom-levels/washington-zoom-9.png)

## Why averaging

GDAL made the lower zooms of a block of this chart in four methods: average,
bilinear, cubic and lanczos. All four were readable two levels out. Average
was chosen because it gave the smallest tiles, wrote no stray tiles beyond
the chart, and is the one viGeo can check against GDAL value by value.
Lanczos was slightly crisper, with tiles about a quarter larger.

## What the lower zooms cost

Averaged tiles hold many more colors than the chart's own palette. A tile of
more than 256 colors is written in full color, and compresses worse than a
tile with a palette. Of the Washington sectional's 1,827 tiles, 493 are in full
color and 1,334 have a palette. For the sectional, cropped to its main body,
with tiles of 512 pixels:

| Zoom | Tiles | Size |
|---|---|---|
| 11 | 1,317 | 53.1 MB |
| 10 | 356 | 61.5 MB |
| 9 | 102 | 24.4 MB |
| 8 | 32 | 7.0 MB |
| 7 | 12 | 2.0 MB |
| 6 | 6 | 0.6 MB |
| 5 | 2 | 0.2 MB |

The lower zooms together are about 96 MB, nearly twice zoom 11. That is
64 percent of the bytes of the tiles.

Before M15, with tiles of 256 pixels, each one a full-color PNG with alpha,
zoom 12 was 5,039 tiles and 120.8 MB, and the lower zooms together were about
123 MB, as much again as the top zoom. This page left the question of a
smaller tile format for a later milestone, and M15 took it up. Each tile is
now the smallest PNG that keeps every pixel, and the top zoom went from
120.8 MB to 53.1 MB. [The README](../README.md#how-big-the-tile-file-is) has
the sizes before and after, for more charts.
