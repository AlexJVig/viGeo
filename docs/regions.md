# Regions: several charts as one map

A region is a set of charts that are shown as one map. The chart list has
two regions:

- `lower-48`: the 37 sectionals of the lower 48 states.
- `lower-48-enroute-low`: the 37 IFR enroute low altitude charts of the lower
  48 states, L-1 to L-36, with L-6 as its two charts, North and South.

Both cover the same ground, and they are two maps: a reader shows one or the
other. This document tells of the sectionals first. What is different for
the low charts is in [The IFR enroute low charts](#the-ifr-enroute-low-charts).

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

`vigeo regions` prints each region as the chart list has it, one line with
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
source's say which zooms the file has. Past a source's `maxzoom` the map
library draws the file's last zoom enlarged, which is what a region needs
whose charts do not end at one zoom. Written this way, the map library
reads the start of each of the 37 files when its source is added, and a
file's tiles only when the view reaches them. A reader that wants to touch
fewer files can add a chart's source when the view first reaches the chart:
`tiles.bounds` in the manifest says where each chart lies.

A page built this way was looked at on the Mac, in the app's browser pane,
with MapLibre GL JS 5.24.1 and pmtiles 4.5.0: the overview below zoom 8, the
37 files from zoom 8 up, and no gap at the step. No other map library and no
phone was tried.

## The order

For the sectionals, one rule gives the order: **the chart whose own ground
it is lies on top.** A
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

## The IFR enroute low charts

The region `lower-48-enroute-low` is in parts as the sectionals are:

- **The overview**, `lower-48-enroute-low-overview.pmtiles`: the 37 charts
  merged, at zooms 2 to 7. From the charts of edition 7 it is 317 tiles and
  41 MB.
- **Each chart's own tile file**, as it was before: `enr-l01.pmtiles` to
  `enr-l36.pmtiles`, with `enr-l06n.pmtiles` and `enr-l06s.pmtiles` for the
  two charts of L-6. From edition 7 they are 815 MB together.

A reader puts them together in the same way: the overview up to zoom 7, and
from zoom 8 up the charts' own files, drawn over one another in the order of
the manifest's `regions[].charts`. Three things are different from the
sectionals: the charts do not end at one zoom, another rule gives the order,
and the sheets leave thin gaps between them.

### Three zooms of full detail

The low charts are printed at seven scales, and a chart's own file ends at
its full detail:

| Nautical miles to the inch | Charts | Full detail |
|---|---|---|
| 23 | L-21 | zoom 10 |
| 16 | L-13 | zoom 10 |
| 14 | L-9, L-11, L-12, L-14, L-32 | zoom 10 |
| 12 | L-10, L-31 | zoom 11 |
| 10 | L-5, L-6 North, L-6 South, L-8, L-15 to L-20, L-22, L-23, L-24, L-27, L-28 | zoom 11 |
| 8 | L-1, L-2, L-3 | zoom 11 |
| 7 | L-4, L-7, L-25, L-26, L-29, L-30, L-33 to L-36 | zoom 11, and zoom 12 for L-4 |

The scale is worked out from each file's pixel size: the pixel's width in
meters, times 400 pixels to the inch, in nautical miles. L-4 is printed at
the scale of L-7, and lies farther south. On the web map its pixels come
out a little finer than a pixel of zoom 11, 38.2 m against 38.22 m, and
those of the other charts of its scale a little coarser. So its full detail
is one zoom up. By arithmetic, its tiles of zoom 12 hold little that tiles
of zoom 11 would not.

Above a chart's last zoom a reader draws the chart's last tiles enlarged. In
the code above that is the source's `maxzoom`, taken from the chart's
`tiles.maxZoom` in the manifest. So at zoom 11 the seven charts of zoom 10
are drawn enlarged beside the real tiles of the others, and at zoom 12 every
chart but L-4 is.

For the overview the program does the same before it averages: it joins the
charts at zoom 12, with each pixel of a coarser chart repeated, 2 by 2 or 4
by 4 ([neighbors.md](neighbors.md)).

### The order of the low charts

**The chart printed at the larger scale lies on top.** Among charts of one
scale, the chart with the higher number lies on top. In the table above, a
chart lies over every chart of a row above its own, and in its row over the
charts with lower numbers. So L-7 lies over L-4, though L-4 has the higher
zoom. The owner accepted this rule with the plan of M19.

81 pairs of the 37 charts overlap. In 45 of them the two charts differ in
scale, and the larger scale shows. In 36 the scale is the same, and the
number decides. 20 of the 81 overlap by less than 100 km²: those are
neighbors whose frames all but meet. 82.2 % of the region's ground is under
one chart, 17.0 % under two, 0.85 % under three, and 1,230 km² near 34.7°N
79.9°W under four: L-24, L-25, L-35 and L-36.

No chart is hidden whole. Two show less than half of themselves: L-21, the
chart of the Gulf at the smallest scale, shows 45.0 %, and L-33 shows 40.4
%, because L-34 lies over it.

The order is in the chart list, in the entry `region lower-48-enroute-low`
of `crates/faa-charts/charts.txt`, and a test holds it to the rule. The
numbers of this section are from a measurement of the charts' boundaries of
edition 7, made for the milestone's plan.

### The seams of the low charts

A low chart is cut down the middle of its black frame line
([cropping.md](cropping.md)). Where two charts overlap, the seam is the
upper chart's half of that line, with the lower chart's print going on
under it, as with the sectionals. Where the two charts differ in scale, the
print is larger on one side of the line.

What is new is the seam with no overlap. The frames of many neighbors meet
edge to edge. At a zoom below full detail one line of pixels along such a
meeting is half one chart and half the other. Each chart's own tile has
that pixel half see-through. Drawn over one another, two such pixels are a
quarter see-through, and what lies behind the map shows through them by a
quarter. In a merged map the pixel is opaque. So at zooms 8 to 10 the parts
have a faint broken line, one pixel wide, inside the black of the frame
line, where the overview and a merged map have none.

The check counts them: of 15.5 billion pixels at zooms 8 to 11 where the
merged map is opaque, 79,577 are see-through in the parts, and 75,331 of
those by more than 5 %: 21,502 at zoom 8, 29,323 at zoom 9 and 24,506 at
zoom 10. The most is 27.1 %, at a place where three charts meet in one
pixel of zoom 8: L-17, L-18 and L-22, near 32.0°N 92.5°W. Zoom 11 has none
above 5 %. That is why this region is held to 30 %, where the sectionals
are held to 5 %. The owner accepted the line, and the 30 %, with the plan.

At full detail the parts are the merged map: at zoom 11, with the seven
coarser charts enlarged, and at zoom 12.

Pictures were made of thirteen places on seams, the parts beside one merged
map, at zoom 9, at zoom 10 and, for twelve of them, at full detail: frames
that meet edge to edge, a larger scale over a smaller one, a corner of
three charts, the place that four charts cover, L-4 against its neighbors,
L-6 North against L-6 South, and the two charts that show less than half of
themselves. In a picture of 147,456 pixels, 0 to 343 pixels differ at zoom
9 and 0 to 265 at zoom 10, by at most 56 of 255 in a color, and none
differs at full detail. Every pair of charts of one scale that overlaps by
100 km² or more, 22 of them, was drawn both ways, as the order has it and
turned. The owner reviews the seams on those pictures and on a map page,
which are not in the repo.

### The gaps between the low charts

A low chart is cropped to its frame, and the frames of neighbors do not
always meet. Where they do not, no chart draws the ground, and the map shows
what lies behind it: in the overview, in the parts and in a merged map
alike. The owner decided with the plan of M19 that the accepted boundaries
stay, and that the map has the gaps that the sheets leave.

The gaps were found twice, in two ways. For the plan they were worked out
from the charts' boundaries: 33 closed holes of 448.4 km² together, and two
slits that are open at one end, of 62.3 km². For the review they were found
again from the tile files, as a reader draws them at zoom 12: 510.4 km² in
all, in 16 gaps, when pieces that lie close together count as one. That is
0.005 % of the region's 10.2 million km². Of the plan's 33 holes, 31 show
on the tiles. The other two are less than a meter wide. Of the two slits,
the one in Texas is closed at both ends on the tiles, and is gap 2.

| Gap | Between | Length | Widest | Area |
|---|---|---|---|---|
| 1 | L-29 and L-30 | 557 km | 608 m | 328.7 km² |
| 2 | L-6 North, L-6 South, L-17 and L-19 | 1,256 km | 127 m | 54.2 km² |
| 3 | L-10, L-16 and L-27 | 996 km | 90 m | 53.3 km² |
| 4 | L-18, L-22 and L-24 | 1,198 km | 67 m | 25.3 km² |
| 5 | L-15 and L-16 | 271 km | 62 m | 12.0 km² |
| 6 | L-27 and L-29 | 209 km | 73 m | 8.39 km² |
| 7 | L-23 and L-24, a slit | 113 km | 85 m | 7.73 km² |
| 8 | L-8 and L-15 | 270 km | 62 m | 7.57 km² |
| 9 | L-17 and L-18 | 347 km | 32 m | 5.97 km² |
| 10 | L-7, L-8 and L-9, a corner | 9.8 km | 784 m | 4.03 km² |
| 11 | L-8, L-9 and L-10, a corner | 7.0 km | 604 m | 2.27 km² |
| 12 | L-27 and L-28 | 357 km | 29 m | 0.62 km² |
| 13 | L-5, L-7 and L-8, a corner | 2.5 km | 205 m | 0.29 km² |
| 14 | L-7 and L-9 | 109 km | 31 m | 0.061 km² |
| 15 | L-3, L-9 and L-11, a corner | 588 m | 104 m | 0.042 km² |
| 16 | L-5, L-6 North and L-8, a corner | 351 m | 95 m | 0.020 km² |

- **Gap 1 is the one that shows.** It is a strip about 600 m wide, for 557
  km, between L-29 and L-30, and it holds 64 % of the gaps' area. About
  half of it is white paper on both sheets: about 300 m of that ground is
  inside neither frame. At zoom 10 it is a band ten pixels wide. Routes and
  airways that cross it break there. At the fix HUDON, near 40.56°N
  78.03°W, it runs beside the fix's symbol.
- **Ten are thin lines**, 29 to 127 m wide at their widest and up to 1,256
  km long. A pixel of zoom 12 is about 15 m on the ground at 38°N, and one
  of zoom 10 about 60 m. So at full detail such a gap is a line a few
  pixels wide between the two halves of the frames' black lines, and at the
  lower zooms it is a broken line or nothing.
- **Five are small holes at corners** where three charts meet, up to 784 m
  wide and at most 9.8 km long.

Every chart that borders a gap meets it with its black frame line. On the
ground of the gaps the sheets print the frame lines, white paper, and, on
gap 1 only, parts of nine names of points that are printed just outside a
frame. Each of those points is drawn and named inside the other chart's
frame, by a look at both sheets. Nothing in color is printed there.

A cut at the outer edge of each frame's line, in place of its middle, would
close twelve of the sixteen. Three would stay open in part, with 170.7 km²
left: gap 1, about 328 m wide, and the corners 10 and 11. For gap 14 it is
not known. That is the plan's figure, from the boundaries. Such a cut was
not made: it would
change the 37 accepted boundaries, and each chart would then show the whole
width of its frame line at its edge.

Two places of the United States at the Canadian border are in no low chart
of the lower 48: a strip south of 49°N between L-1 and L-13, and the
Northwest Angle. They are not gaps between charts, and are not counted
above.

The check of a region passes with the gaps: the overview has them as the
charts' own tiles have them, and the rule for the seams looks only where
the merged map is opaque.

The widths of the thin gaps are those on the tiles, where a pixel belongs
to a chart when its center lies inside the chart's boundary at the chart's
own zoom. They are up to 35 m more than the widths that the plan worked
out from the boundaries. Gap 14 is not in the plan's list: it is 260 pixels
of zoom 12, in 48 specks, where the two boundaries overlap and neither
chart takes the pixel at its own zoom. The owner sees each gap in pictures,
on a page that is not in the repo.

### What a reader must do for the low charts

A map page that reads the parts was built on the Mac, with MapLibre GL JS
5.24.1 and pmtiles 4.5.0, and looked at in the app's browser pane. No other
map library, no other browser and no phone was tried. What it showed:

- **Charts are drawn enlarged past their last zoom, in the right place.**
  The page's picture was read back and held against the tiles laid over one
  another by a program, pixel for pixel, at eight views. At the four views
  with an enlarged chart, at zooms 11, 12 and 13, no pixel differs. At the
  four views of zooms 9 and 10, 35 to 445 pixels of a view differ, by 1 of
  255.
- **Draw the charts with exact pixels.** A raster layer's
  `raster-resampling` is `linear` unless the reader sets it. With `linear`,
  above a chart's full detail, the map library smooths each chart's edge
  towards nothing, and where two frames meet edge to edge a see-through
  line appears: 1,692 pixels of one view at zoom 12 and 3,316 at zoom 13,
  where L-27 meets L-28, with an alpha down to 192, and down to 112 where
  an enlarged chart meets a neighbor. With `'raster-resampling': 'nearest'`
  in the layer's `paint`, those views have no see-through pixel where there
  is chart. From zoom 8 to full detail both settings gave the same counts
  at the seven zooms that were tried: the faint line of the section above
  at zooms 8 to 10.5, and nothing at zoom 11. Where charts overlap, neither
  setting showed a see-through pixel. These counts are from a few places,
  not from every seam.
- **Answer a missing tile with an empty one.** A chart's file has no tile
  where the chart has nothing, also inside the box that its header gives.
  For such a tile pmtiles 4.5.0 answers with no data, and MapLibre GL JS
  5.24.1 then counts the tile as still loading for good: the map is drawn,
  but `map.loaded()` stays false and the `idle` event does not come. A
  protocol that answers such a tile with an empty `Uint8Array` puts that
  right:

  ```js
  const protocol = new pmtiles.Protocol();
  maplibregl.addProtocol('pmtiles', async (request, abort) => {
    const answer = await protocol.tile(request, abort);
    return request.type !== 'json' && answer.data === null
      ? { data: new Uint8Array() }
      : answer;
  });
  ```

  A sectional's file lacks tiles inside its box in the same way, so the
  same is to be expected there. It was not tried on the sectionals' files.
- **38 sources on one map are no trouble at this size.** The first view
  made 49 requests, 45 of them to tile files, for 1.7 MB. A later view made
  7 to 18 requests, to 1 to 5 files. Below zoom 8 no chart's file is asked
  for a tile. The map library keeps old tiles for each source, so a reader
  that moves far should set a limit, or add a chart's source when the view
  reaches the chart. Speed and the memory of the graphics card were not
  measured.

## The check that a set must pass

`crates/cli/tests/region.rs` holds a region's overview file against its
charts' own tile files. It reads them through the `pmtiles` crate, which
shares no code with viGeo's writer, and its averaging, its laying over and
its repeating of pixels are its own. The chart cycle runs it for every
region of every set, and a set that fails is not published
([chart-cycle.md](chart-cycle.md)).

The charts of a region need not have their full detail at one zoom. The
finest of their highest zooms is the joined zoom: 11 for the sectionals, and
12 for the low charts. A chart whose full detail is coarser counts above its
last zoom with each pixel of its last tiles repeated, 2 by 2 for each zoom
in between.

1. **The overview is the charts' own tiles.** At the joined zoom the charts
   are laid over one another in the region's order. That is averaged down,
   zoom by zoom. Every pixel of the overview must be that, all four values,
   and the overview must have those tiles and no other.
2. **No gap along a seam.** At the zooms between the overview's top zoom and
   the joined zoom, the charts' own tiles of each zoom are drawn over one
   another as a map library draws them. A chart that has no tile of a zoom,
   because the zoom is above its last, is drawn from its last tile enlarged.
   Where the merged map is opaque, the result may be no more than 5 %
   see-through, and for the region `lower-48-enroute-low` no more than 30 %.
   Colors are not held at these zooms: the one line of pixels along a seam
   is accepted. The 5 % and the 30 % are Claude's choice. The owner accepted
   the 30 % with the plan of M19: see
   [The seams of the low charts](#the-seams-of-the-low-charts).
3. **The files are what a reader expects.** PNG tiles of one size, the
   overview from its lowest zoom to the region's overview zoom, every
   chart's last zoom above that, and every pixel of a chart opaque or
   see-through at the chart's own full detail.

The share for a region stands in the test, in a small table by the region's
name. A region that the table does not name is held to 5 %.

To run it:

```sh
VIGEO_REGION=lower-48 \
VIGEO_REGION_OVERVIEW=<the overview file> \
VIGEO_REGION_CHARTS=<a folder with each chart's <short name>.pmtiles> \
cargo test --release -p vigeo --test region -- --ignored --nocapture
```

For the sectionals of edition 99, on the Mac, it printed:

```
structure: the overview has zooms 2 to 7 and 326 tiles, the charts' own tiles make 326; 37 chart files have zooms 5 to 11, with full detail at zoom 11; all tiles are 512 pixels wide
charts: 53739 tiles at zoom 11, every pixel opaque or see-through
overview: 85458944 pixels of 326 tiles at zooms 2 to 7, all as the charts' own tiles laid over one another and averaged
seams: zooms 8 to 10, 2 of 3984482346 pixels where the merged map is opaque are see-through in the charts' own tiles, the most by 1.6 %, none by more than 5 %
```

It took 13 to 43 seconds on 8 threads. It fails, and says where, on an
overview that was made in another order (227,278 pixels differ), on an
overview with one tile too few, with one tile too many, or with one pixel
changed by one, on a folder with one chart's file missing, on a chart with a
tile missing at zoom 9, and on a chart with one pixel that is half
see-through at full detail. Those trials were made before the check took
charts of different zooms. The numbers above are the same before and after
that change, but for the words "with full detail at zoom 11", which are new.

For the low charts of edition 7, with `VIGEO_REGION=lower-48-enroute-low`,
it printed:

```
structure: the overview has zooms 2 to 7 and 317 tiles, the charts' own tiles make 317; 37 chart files have zooms 4 to 12, with full detail at zoom 10 for 7 charts, zoom 11 for 29 charts and zoom 12 for 1 chart; all tiles are 512 pixels wide
charts: 39018 tiles at each chart's full detail, zooms 10 to 12, every pixel opaque or see-through
overview: 83099648 pixels of 317 tiles at zooms 2 to 7, all as the charts' own tiles laid over one another and averaged
seams: zooms 8 to 11, 79577 of 15468866752 pixels where the merged map is opaque are see-through in the charts' own tiles, the most by 27.1 %, none by more than 30 %
```

It took 53 to 99 seconds on 8 threads, on a busy Mac. For this region it
fails, and says where, in each of these trials:

- an overview that was made with L-21 on top, where it belongs at the bottom
  (1,568,572 pixels of 34 tiles differ),
- a folder in which L-12's file stands under L-9's name (2,134,498 pixels
  differ, and one tile of the overview is not made by the charts),
- a folder with one chart's file missing,
- the region held to 5 %: 75,331 pixels fail, 21,502 at zoom 8, 29,323 at
  zoom 9 and 24,506 at zoom 10, with a least alpha of 186, which is 27.1 %
  see-through. Zoom 11 has none.
- the check's own repeating made wrong, so that it takes another part of the
  coarser tile (15,866,704 pixels of all 317 tiles differ),
- and the check made not to draw a chart past its last zoom: 4,839,507,592
  pixels of zoom 11 are then see-through where the merged map is opaque.

Not tried for this region: a pixel of a coarser chart that is half
see-through at its full detail, and a tile missing from a chart's file.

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

The overview of the low charts is made in the same way, with the 37 low
charts in their region's order and the name
`lower-48-enroute-low-overview.pmtiles`. The program joins the charts at
zoom 12, the finest of their zooms, with the pixels of the coarser charts
repeated, and writes zooms 2 to 7: 317 tiles, 41.0 MB. Three runs on the
Mac, from the charts of edition 7:

| Threads | Time | Memory at most | Load average at the start |
|---|---|---|---|
| 8 | 119.1 s | 212.7 MB | 20 |
| 8, in the cycle's script | 348.6 s | 220.4 MB | 36 |
| 1 | 1,133.7 s | 57.8 MB | 100 |

The runs on 8 threads and on 1 thread wrote the same file, byte for byte.
The cycle's script gives the file a description, and its 317 tiles are the
same bytes. They are also the tiles of a merged map that a scratch program
made another way for the milestone's plan. The times are rough, because the
Mac was busy.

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
  program merges such charts up to the lowest of those zooms
  ([neighbors.md](neighbors.md)), as it does for the low charts, so an
  overview of them can be made. No such region is in the chart list.
- The terminal area charts as a part of the sectionals' map.
- A merged file with every zoom, for either region.
- The IFR enroute high charts, the area charts, and the low charts of Alaska
  and the Pacific.
- Any host for the files, and any app. A set is a GitHub release
  ([chart-cycle.md](chart-cycle.md)).
