# The sample set

viGeo is checked on seven FAA charts. Five were picked for extremes, the
sixth because it is the Washington chart's neighbor, and the seventh
because it is the one chart that crosses the 180° meridian. All seven are
tiled, cropped and compared with GDAL on every change.

| Chart | Picked for | File |
|---|---|---|
| Washington sectional | the owner knows it by sight | `Washington SEC.tif` |
| Point Barrow sectional | the farthest north, 67° to 72°N | `Point Barrow SEC.tif` |
| Hawaiian Islands sectional | the farthest south, and a sheet that lies turned | `Hawaiian Islands SEC.tif` |
| Baltimore-Washington terminal area chart | twice the scale, 1:250,000 | `Baltimore-Washington TAC.tif` |
| IFR enroute low chart L-34 | another kind of file | `ENR_L34.tif` |
| New York sectional | Washington's neighbor to the north | `New York SEC.tif` |
| Western Aleutian Islands East sectional | the one chart across the 180° meridian | `Western Aleutian Islands East SEC.tif` |

All are of the edition dated 10/29/2026. `scripts/fetch-sample.sh` fetches
them from the FAA, each pinned by its checksum. The FAA's zip for each is
also kept, unaltered, as a
[release file](https://github.com/AlexJVig/viGeo/releases) on this repo,
and the script falls back to that copy. The seventh's, 14,748,699 bytes,
is the release file `sample-chart-western-aleutian-islands-99`, since
2026-12-18. Its zip holds a second chart, the West half of the sheet, which
is unpacked beside East and is not in the sample set.

## Results

`scripts/compare.sh <chart>` runs every check of
[comparison.md](comparison.md) for one chart. These are the results, each
chart cropped to its body:

| | Washington | Point Barrow | Hawaiian Islands | Terminal area | IFR low L-34 | New York | Western Aleutian Islands East |
|---|---|---|---|---|---|---|---|
| Full-detail zoom | 11 | 10 | 11 | 12 | 11 | 11 | 11 |
| Zooms | 5 to 11 | 4 to 10 | 5 to 11 | 7 to 12 | 5 to 11 | 5 to 11 | 5 to 11 |
| Tiles | 1,827 | 2,499 | 789 | 1,042 | 1,265 | 2,230 | 1,591 |
| PMTiles file | 149 MB | 200 MB | 35 MB | 89 MB | 37 MB | 248 MB | 27 MB |
| Farthest position from GDAL's, in chart pixels | 2.6e-10 | 1.7e-10 | 1.5e-10 | 3.1e-10 | 1.4e-10 | 2.5e-10 | 1.7e-10 |
| Pixels at full detail | 345,243,648 | 482,344,960 | 144,703,488 | 198,443,008 | 235,405,312 | 429,391,872 | 304,087,040 |
| of which differ from GDAL's | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Pixels below that differ | 0.5 % | 1.1 % | 0.5 % | 1.2 % | 0.9 % | 0.8 % | 0.2 % |
| by at most | 2 | 3 | 2 | 2 | 2 | 2 | 2 |
| Chart pixels outside the boundary | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Memory on 8 threads | 185.5 MB | 170.5 MB | 180.3 MB | 168.9 MB | 195.4 MB | 181.3 MB | 169.2 MB |

The tiles are those of M15's form: 512 pixels, and each tile the smallest PNG
that keeps every pixel. The positions do not depend on the tile size, and the
row of positions gives the values of M15's runs on the Mac. Both sides hold the
same tiles for every chart. The thresholds are the ones set for the Washington
chart, unchanged, with "the highest zoom" read as the zoom of full detail. The
largest difference below full detail, 3 of 255, is at Point Barrow's zoom 5,
five zooms below its top one, where the threshold is 5. The memory is from one
run of each. It moves by about 10 MB from run to run, with the order in which
the threads finish: the Washington sectional held 179.3 to 190.7 MB in the runs
made while M15 was built.

The pixels at full detail are counted in whole tiles, so a tile of 512
pixels counts in full where a quarter of it is empty. That is why the counts
are larger than before M15, when the Washington sectional had 330,235,904
pixels at zoom 12, in tiles of 256. The chart's pixels are the same.

## The charts

![The Point Barrow sectional, cropped](sample-set/point-barrow.png)

**Point Barrow** is built like Washington: a west border line on 157°W, a
south one on 68°N, and no border on the north and east, where it runs to the
edge of the sheet. East of 141°W, the border with Canada, it is printed in
gray with limited information, and that part is kept. Like Washington it has
a strip of blank paper along the north and east edges, which is cut away. On
the web map it is stretched tall, because a web map stretches everything
this far north.

![The Hawaiian Islands sectional, cropped](sample-set/hawaiian-islands.png)

**The Hawaiian sheet lies turned by 34° in the file.** The body is the
tinted rectangle, with a legend at each end and notes along one side. No
side of it follows a line of longitude or latitude.

![The Baltimore-Washington terminal area chart, cropped](sample-set/baltimore-washington-tac.png)

**The terminal area chart has a black frame** on all four sides, which is a
rectangle on the sheet. The body runs down the middle of the frame's line.
The chart is at twice the scale of a sectional, so its full detail is one
zoom further in.

![The IFR enroute low chart L-34, cropped](sample-set/enr-l34.png)

**The IFR chart lies turned in its file.** The sheet is a long strip from
Virginia to New England, and the file's rows run along it, to the
north-east, about 50° off east. Its body has a black frame, with strips of
scale bars above and below it. At the north-east end the frame steps in
around an inset of the Boston area, which has a frame of its own and is
left out. The chart is mostly white paper, so its tiles are small: 1,265 of
them take about as much room as the Hawaiian chart's 789.

![The New York sectional, cropped](sample-set/new-york.png)

**New York is Washington's neighbor to the north**, and is built like it,
with a legend down the west side and tables along the bottom. Its west
border line is on 77°W and its south one on 40°N. On the north and east it
runs to the edge of the sheet. The file's last column is blank paper, one
pixel wide, and is cut away. The sheet has no inset. It is in the sample
set so that two charts that meet can be merged:
[neighbors.md](neighbors.md) has that.

![The Western Aleutian Islands East sectional, cropped](sample-set/western-aleutian-islands-east.png)

**The Western Aleutian Islands East sectional lies across the 180°
meridian.** The sheet's zip file holds two charts, West and East, and East
is the one that runs from 178°E, through the meridian, to 172°21'W. The
picture shows it in one piece, with the tiles east of the meridian placed
after those west of it. Its west border line is on 178°E and its south one
on 51°N. On the north it ends at a black frame line, which is no parallel,
and on the east it runs to the edge of the sheet. The sheet has no inset.
On the web map the meridian is the map's edge, so the tiles lie at both
edges: at zoom 5 the chart is two tiles, one in the first column and one in
the last, and the file's header gives the box -180 to 180. It is in the
sample set because it is the only chart that crosses, so that CI runs it.
It showed two things about GDAL, which [comparison.md](comparison.md) tells:
`gdal raster tile` writes no tile of a raster that lies past the east edge
and says nothing, and `gdalwarp -cutline` keeps the wrong pixels where a
hole in the boundary reaches past an outer ring that ends at the edge. Its
West chart, which overlaps it, is not in the sample set.

[cropping.md](cropping.md) says how each boundary is written down.

## What the new charts exposed

1. **A row of tiles was missing at 72°N.** viGeo found the box a chart
   covers on the web map from twenty points along each side. That far north
   a side bows out between the points, far enough to reach another row of
   tiles, and five tiles along the top edge were left out, which GDAL had.
   The outline is now followed pixel corner by pixel corner. For the
   Washington chart this moved the bounds in the file's header by a hair
   and changed no tile.
2. **A long side of a cut-out bent into the chart.** A cut-out's sides are
   straight on the web map. Point Barrow's cut-out for the blank paper had
   its outer side, beyond the sheet, in one piece of 640 km, and at 72°N
   that side sagged far into the chart on the web map. The cut-out then left
   the blank paper in and cut a slice of chart out. Every long side is now
   in pieces.
3. **The comparison with GDAL did not notice that**, and could not: GDAL
   was handed the same wrong polygon and cropped to it just as viGeo did.
   The check that caught it is the one with places measured on the sheet:
   a point on the blank paper was still in the tiles.
4. **A body that is a shape on the sheet.** Three of the four new bodies do
   not end along lines of longitude and latitude. `charts.txt` has a new
   kind of line for them, `body`, which gives the body as a polygon.
5. **Positions hold everywhere tried.** viGeo's positions agree with GDAL's
   within a billionth of a chart pixel at 72°N, at 18°N, south of the
   equator, in east longitudes, and on a file that lies turned.
6. **Another kind of file.** The IFR chart is stored in another way than
   the four VFR charts, and the reader could not read it. "The IFR chart"
   below says what it took.
7. **A turned chart in full color went over the memory budget.** A block's
   part of the chart is read once and held in memory. For a sectional that
   is a little over 2 MB. For the IFR chart it was about 19 MB: a block
   that is square on the web map is a turned square in the file, the box
   around it is nearly twice as large, and a pixel takes three bytes, not
   one. Its pixels are smaller on the ground as well. On 8 threads viGeo
   held 327 MB. A block's part is now held a group of tiles at a time when
   it is large, and the same run holds 92 MB. The four VFR charts come out
   as before, to the byte.

## The inset charts

The Hawaiian zip holds three more charts as files of their own, and the
terminal area zip a flyway chart. They are not tiled or compared. Two of
them are checked for their positions only: the Samoan Islands inset, the
one file south of the equator, and the Mariana Islands inset, the one in
east longitudes. viGeo is within 7.2e-10 and 6.7e-11 of a chart pixel of
GDAL on them.

## The IFR chart

L-34 is the IFR low chart that shows Washington. It is another kind of file
than the four above. The reader had to learn the first three of these:

| | The four VFR charts | The IFR chart |
|---|---|---|
| Stored in | strips of one row | tiles of 400 by 400 pixels |
| Colors | a palette of 256, one byte a pixel | full color, three bytes a pixel |
| Position given by | a pixel size and one tied point | a matrix, which also turns the chart |
| Resolution | 300 pixels to the inch | 400 |
| Projection centered | near the chart's middle | on 95°W, the middle of the country |

The matrix turns the chart by 62° against its projection. That is more than
the 50° on the ground, because north in a projection centered on 95°W is
13° off true north where this chart lies. L-33, which shows New York and
New England, has the same projection, named `US_IFR` in both files, and is
turned by 25° against it.

A file in full color has no palette to expand, so the pipeline's second
step falls away for it: its three colors get a fourth value that says a
pixel is chart. GDAL's side is made the same way, with `--add-alpha` on the
reprojection.

`vigeo info` prints a turned chart's position as GDAL does, in two rows of
three numbers, and one line for each color. The lines it shares with GDAL's
report are the same for this chart, as for the other four.

## Not covered yet

- Two charts merged when one of them crosses the 180° meridian. `vigeo
  tile` refuses it, and says so.
- How a map viewer shows a tile file whose box is -180 to 180, as East's
  is.
