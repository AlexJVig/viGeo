# The sample set

viGeo is checked on five FAA charts, picked for extremes. Four of them are
tiled and compared with GDAL on every change. The fifth, an IFR enroute
chart, is fetched and surveyed, and viGeo cannot read it yet.

| Chart | Picked for | File |
|---|---|---|
| Washington sectional | the owner knows it by sight | `Washington SEC.tif` |
| Point Barrow sectional | the farthest north, 67° to 72°N | `Point Barrow SEC.tif` |
| Hawaiian Islands sectional | the farthest south, and a sheet that lies turned | `Hawaiian Islands SEC.tif` |
| Baltimore-Washington terminal area chart | twice the scale, 1:250,000 | `Baltimore-Washington TAC.tif` |
| IFR enroute low chart L-34 | another kind of file | `ENR_L34.tif` |

All are of the edition dated 10/29/2026. `scripts/fetch-sample.sh` fetches
them from the FAA, each pinned by its checksum.

## Results

`scripts/compare.sh <chart>` runs every check of
[comparison.md](comparison.md) for one chart. These are the results for the
four charts that are tiled, each cropped to its body:

| | Washington | Point Barrow | Hawaiian Islands | Terminal area |
|---|---|---|---|---|
| Full-detail zoom | 12 | 11 | 12 | 13 |
| Zooms | 5 to 12 | 4 to 11 | 5 to 12 | 7 to 13 |
| Tiles | 6,866 | 9,650 | 2,863 | 3,886 |
| PMTiles file | 244 MB | 326 MB | 59 MB | 147 MB |
| Farthest position from GDAL's, in chart pixels | 2.6e-10 | 1.9e-10 | 1.5e-10 | 3.1e-10 |
| Pixels at full detail | 330,235,904 | 468,647,936 | 135,921,664 | 186,384,384 |
| of which differ from GDAL's | 0 | 0 | 0 | 0 |
| Pixels below that differ | 0.7 % | 0.8 % | 0.5 % | 1.0 % |
| by at most | 2 | 3 | 2 | 2 |
| Chart pixels outside the boundary | 0 | 0 | 0 | 0 |
| Memory on 16 threads | 195 MB | 173 MB | 169 MB | 158 MB |

Both sides hold the same tiles for every chart. The thresholds are the ones
set for the Washington chart, unchanged. The largest difference below full
detail, 3 of 255, is at Point Barrow's zoom 6, five zooms below its top one,
where the threshold is 5.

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

[cropping.md](cropping.md) says how each boundary is written down.

## What the new charts exposed

1. **A row of tiles was missing at 72°N.** viGeo found the box a chart
   covers on the web map from twenty points along each side. That far north
   a side bows out between the points, far enough to reach another row of
   tiles, and five tiles along the top edge were left out, which GDAL had. The outline is now
   followed pixel corner by pixel corner. For the Washington chart this
   moved the bounds in the file's header by a hair and changed no tile.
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
4. **A body that is a shape on the sheet.** Two of the three bodies do not
   end along lines of longitude and latitude. `charts.txt` has a new kind of
   line for them, `body`, which gives the body as a polygon.
5. **Positions hold everywhere tried.** viGeo's positions agree with GDAL's
   within a billionth of a chart pixel at 72°N, at 18°N, south of the
   equator and in east longitudes.

## The inset charts

The Hawaiian zip holds three more charts as files of their own, and the
terminal area zip a flyway chart. They are not tiled or compared. Two of
them are checked for their positions only: the Samoan Islands inset, the
one file south of the equator, and the Mariana Islands inset, the one in
east longitudes. viGeo is within 7.2e-10 and 6.7e-11 of a chart pixel of GDAL on
them.

## The IFR chart

L-34 is the IFR low chart that shows Washington. It is another kind of file
than the four above:

- It is stored in tiles of 400 pixels, not in rows.
- It is in full color, not a palette.
- It lies turned by 62° against north, and says so with a tag the reader
  does not know. All IFR low charts share one national projection, which is
  why a chart on the east coast is turned.

`vigeo info` refuses it with a message that names the first of these. It is
the second block of this milestone.

## Not covered yet

- The IFR chart.
- A chart that crosses the 180° meridian. One Alaska sectional does.
- Copies of the four new FAA files on GitHub. The FAA stops serving this
  edition about 02/18/2027.
