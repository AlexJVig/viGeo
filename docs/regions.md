# Regions: several charts as one map

A region is a set of charts that are shown as one map. The chart list has
one region, `lower-48`: the 37 sectionals of the lower 48 states.

A region is not one file. It is in parts:

- **The overview**, one file, `lower-48-overview.pmtiles`. It holds the 37
  charts merged, at the low zooms only: 2 to 7. A map of the whole country
  comes from this one file. From the charts of edition 99 it is 326 tiles and
  118 MB.
- **Each chart's own tile file**, as it was before there were regions:
  `washington.pmtiles` and the other 36, with the zooms 5 to 11. Zoom 11 is a
  sectional's full detail. These files do not change, and a reader that
  shows one chart needs nothing else.

One merged file with every zoom would be 6.45 GB. A reader that keeps its
tiles, for use without a connection, would have to take all of it for one
corner of the country, and a file of a GitHub release may be at most 2 GiB.
So the detail stays in the charts' own files, and only the zoomed-out view is
merged. The owner decided this on 2026-12-23.

`vigeo regions` prints the region as the chart list has it, one line with
tabs between three parts: the name, the overview's top zoom, and the charts'
short names in their order.

## How a reader puts the parts together

1. Up to the overview's top zoom, 7, show the overview file and nothing
   else.
2. From zoom 8 up, show the charts' own files, drawn over one another in the
   region's order: the first chart at the bottom, each later one over those
   before it.
3. Take the order from the manifest's `regions[].charts`, and the zoom from
   `regions[].overview.maxZoom`. Do not sort the charts in any other way: where
   two charts overlap, the order decides which one shows.

A tile is 512 pixels wide, so a map library that counts its zooms in tiles of
512 pixels shows the overview below map zoom 8 and the charts from map zoom 8
up. With [MapLibre GL JS](https://maplibre.org) and the
[pmtiles](https://github.com/protomaps/PMTiles) library, where `region` is
the manifest's entry and `address` gives a file's address:

```js
maplibregl.addProtocol('pmtiles', new pmtiles.Protocol().tile);
const top = region.overview.maxZoom;            // 7

map.addSource('overview', {
  type: 'raster', tileSize: 512, maxzoom: top,
  url: 'pmtiles://' + address(region.overview.file),
});
map.addLayer({ id: 'overview', type: 'raster', source: 'overview',
               maxzoom: top + 1 });

for (const name of region.charts) {             // the bottom chart first
  const chart = manifest.charts.find((chart) => chart.name === name);
  map.addSource(name, {
    type: 'raster', tileSize: 512,
    minzoom: chart.tiles.minZoom, maxzoom: chart.tiles.maxZoom,
    url: 'pmtiles://' + address(chart.tiles.file),
  });
  map.addLayer({ id: name, type: 'raster', source: name, minzoom: top + 1 });
}
```

A layer's `maxzoom` and `minzoom` say at which map zooms it is drawn, and a
source's say which zooms the file has. Written this way, the map library
reads the start of each of the 37 files when its source is added, and a
file's tiles only when the view reaches them. A reader that wants to touch
fewer files can add a chart's source when the view first reaches the chart:
`tiles.bounds` in the manifest says where each chart lies.

A page built this way was looked at on the Mac, in the app's browser pane,
with MapLibre GL JS 5.24.1 and pmtiles 4.5.0: the overview below zoom 8, the
37 files from zoom 8 up, and no gap at the step. No other map library and no
phone was tried.

## The order

One rule gives the order: **the chart whose own ground it is lies on top.** A
sectional prints a strip of its neighbor's ground past its own north and east
sides. The neighbor lies over that strip, as the owner chose for Washington
and New York ([neighbors.md](neighbors.md)).

92 pairs of the 37 charts overlap, and 9.4 % of the region's ground is under
two charts or more. For 82 of the pairs one chart is the owner of the whole
overlap, and one order puts every such owner on top. Four more pairs are
settled by a third chart that lies over both. That leaves six pairs in which
the overlap has ground of both charts, so that no order can be right
everywhere:

| Below | On top |
|---|---|
| Los Angeles | Las Vegas |
| Denver | Albuquerque |
| Klamath Falls | Seattle |
| Salt Lake City | Great Falls |
| Cheyenne | Billings |
| Omaha | Twin Cities |

In five of them the chart on top has no south limit: it is printed on past
its last ticked parallel to a frame line, and keeps that strip, which is its
southern neighbor's own ground. The sixth is the other way round. Denver has
no south limit either, and Albuquerque lies on top of it. There the strip is
north of 36°N, where Albuquerque is printed on to the edge of its tint, over
Denver's own ground. Both charts print the same ground in those strips, so
the map is right there. It shows the other sheet's print of it. That is
35,464 km², 0.34 % of the region.

The order is in the chart list, in the entry `region lower-48` of
`crates/faa-charts/charts.txt`, and a test holds it. The numbers of this
section are from a measurement made for the milestone's plan, on a grid of
0.005 degrees.

## What a seam looks like

A seam is the line where the chart on top ends and the chart below shows.
Along it runs half of the upper chart's printed border or frame line, because
a chart is cut down the middle of that line ([cropping.md](cropping.md)).
Where a chart is cut along the edge of its tint, there is no such line. That
is the same in the overview, in the parts, and in one merged map.

What the parts add is small. The charts' own tiles, laid over one another as
a map library draws them, were held against one merged map of the 37, pixel
for pixel, for edition 99. Both were laid over a gray ground, as on a screen:

| Zoom | Pixels with chart | Differ on screen | By at most | More see-through |
|---|---|---|---|---|
| 8 | 189,786,357 | 122,095 | 84 of 255 | 2, by 1.6 % at most |
| 9 | 759,048,384 | 194,709 | 77 of 255 | none |
| 10 | 3,036,012,510 | 221,751 | 87 of 255 | none |
| 11 | 12,143,721,735 | none | | none |

At full detail the parts are the merged map. At zooms 8 to 10 a few pixels
in ten thousand differ, and they lie along the seams. On a seam a merged map
has the mean of both charts' pixels of the zoom above. In the parts, the
upper chart's pixel there is the mean of its own pixels only, and partly
see-through, and the lower chart's pixel shows through it. So the line is
another mix of the two charts' colors. It is not a gap: the lower chart is
opaque under it.

A second count, made for the milestone's plan with another program, holds
the colors as the tiles store them, with no ground under them. It finds
122,085, 194,700 and 221,732 pixels at zooms 8, 9 and 10, by at most 90, 102
and 87 of 255. The 90 and the 102 are at the region's west edge, on pixels
that are mostly see-through in both, where the color hardly shows.

Twelve places on seams were looked at in pictures, among them one on each of
the six pairs above and the places of the largest differences. In each of
them the pixels that differ are one line along the seam, one pixel wide, and
up to three where a cut along the tint's edge steps. The owner reviews the
seams on those pictures and on a map page, which are not in the repo.

## The check that a set must pass

`crates/cli/tests/region.rs` holds a region's overview file against its
charts' own tile files. It reads them through the `pmtiles` crate, which
shares no code with viGeo's writer, and its averaging is its own. The chart
cycle runs it for every set, and a set that fails is not published
([chart-cycle.md](chart-cycle.md)).

1. **The overview is the charts' own tiles.** At full detail the charts'
   tiles are laid over one another in the region's order. That is averaged
   down, zoom by zoom. Every pixel of the overview must be that, all four
   values, and the overview must have those tiles and no other.
2. **No gap along a seam.** At the zooms between the overview's top zoom and
   full detail, where the merged map is opaque, the charts' own tiles drawn
   over one another may be no more than 5 % see-through. Colors are not held
   at these zooms: the one line of pixels along a seam is accepted. The 5 %
   is Claude's choice.
3. **The files are what a reader expects.** PNG tiles of one size, the
   overview from its lowest zoom to the region's overview zoom, and every
   pixel of a chart at full detail opaque or see-through.

To run it:

```sh
VIGEO_REGION=lower-48 \
VIGEO_REGION_OVERVIEW=<the overview file> \
VIGEO_REGION_CHARTS=<a folder with each chart's <short name>.pmtiles> \
cargo test --release -p vigeo --test region -- --ignored --nocapture
```

For edition 99, on the Mac, it printed:

```
structure: the overview has zooms 2 to 7 and 326 tiles, the charts' own tiles make 326; 37 chart files have zooms 5 to 11; all tiles are 512 pixels wide
charts: 53739 tiles at zoom 11, every pixel opaque or see-through
overview: 85458944 pixels of 326 tiles at zooms 2 to 7, all as the charts' own tiles laid over one another and averaged
seams: zooms 8 to 10, 2 of 3984482346 pixels where the merged map is opaque are see-through in the charts' own tiles, the most by 1.6 %, none by more than 5 %
```

It took 13 to 29 seconds on 8 threads. It fails, and says where, on an
overview that was made in another order (227,278 pixels differ), on an
overview with one tile too few, with one tile too many, or with one pixel
changed by one, on a folder with one chart's file missing, on a chart with a
tile missing at zoom 9, and on a chart with one pixel that is half
see-through at full detail.

## Making an overview

The overview is the charts merged in the region's order, written up to the
overview's top zoom:

```sh
vigeo tile <the 37 chart files, in the order of "vigeo regions"> \
    lower-48-overview.pmtiles --max-zoom 7
```

`--max-zoom` makes the zooms above 7 all the same, because each zoom is
averaged from the one above it, and does not write them. The 326 tiles that
it writes are the same bytes as zooms 2 to 7 of a merge with every zoom. In
four runs on the Mac, with other work going on, it took 209 to 335 seconds
on 8 threads and held 201.4 to 210.2 MB at most. The most a run holds is not
the same from one run to the next, because it depends on how the threads
fall together. The file is the same bytes each time.

## A merge of many charts and the memory budget

The budget is 256 MB, by the program's own count. Before this milestone a
merge of the 37 charts held 339.5 MB. Every thread opened a reader for every
chart and kept it for the whole run: 296 readers on 8 threads, at about 449
KB each, most of it a buffer of palette indexes and the tables of the file's
strips. That is about 133 MB, and it grew with the number of charts.

A thread now opens a chart's reader when one of its blocks first reaches the
chart, and lets go of it at a block that does not. At most four of the 37
charts reach one block. The same merge then held 222.1 MB, in each of two
runs on a busy Mac, with the same 63,079 tiles, byte for byte. One chart
tiled alone gives the same file as before and holds as much as before.

## Not here

- A region for Alaska, and one for the terminal area charts. Nine of Alaska's
  sectionals have their full detail one zoom lower than the others. The
  program merges charts whose full detail is at different zooms only up to
  the lowest of those zooms ([neighbors.md](neighbors.md)), and no region is
  made of such charts yet.
- A merged file with every zoom.
- Any host for the files, and any app. A set is a GitHub release
  ([chart-cycle.md](chart-cycle.md)).
