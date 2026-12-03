# Cropping a chart to its body

An FAA chart file shows the whole printed sheet. Around the chart there is a
legend, and there are tables and notes. Only the chart's main body is
georeferenced: on a map, everything else lands on places it does not show.
viGeo crops a chart it knows to its body. This page says how.

![The cropped Washington sectional](cropping/washington-cropped.png)

The Washington sectional as viGeo's tiles show it, at zoom 7. The legend on
the west side and the tables along the bottom are gone, and so is a thin
strip of blank paper along the east edge. The hole in the ocean is where the
sheet has its inset map of Norfolk.

## What the Washington sheet holds

- A legend down the west side, a tenth of the sheet's width.
- Tables and notes along the bottom.
- The chart's body, with a printed border line on those two sides only. On
  the north and east it has no border line and runs to the edge of the
  sheet, past its round limits of 40°N and 72°W.
- A strip of blank paper where the chart's tint stops short of the file's
  edge: 17 to 38 pixels wide along the whole east side, and up to 12 pixels
  high along the north side east of 73°50'W. A few of the chart's lines run
  on across it.
- An inset map of Norfolk at 1:250,000, in a frame of its own, printed over
  the open ocean about 340 km east of Norfolk.

The FAA's metadata file gives the bounds of the whole sheet, not of the
body. So the boundary was measured on the chart itself.

## The boundary

Boundaries are kept in
[`crates/faa-charts/charts.txt`](../crates/faa-charts/charts.txt), one entry
per chart. The file explains its own format. This is the Washington
sectional's entry, with the long lines cut short:

```
chart Washington SEC
west -79
south 36
cutout -73.8257 40.2910, -73.8264 40.2617, -73.5557 40.2584, (14 more corners)
cutout -73.0573 37.7786, -72.7552 37.7734, -72.4532 37.7674, (7 more corners)
```

A boundary is the area between up to four limits, each a longitude or a
latitude, less any number of cut-outs, each a polygon. A side without a
limit is left as the file has it. A cut-out may reach past the limits and
past the sheet.

A boundary may also name the body as a polygon of its own, with a `body`
line. That is for a chart whose body does not end along lines of longitude
and latitude. "Other charts" below has two.

- **The limits.** The two border lines lie on 79°W and 36°N. Each is two
  pixels wide, and the round value runs down its middle: the pixels of the
  west line are centered on 79.0002°W and 78.9997°W, and those of the south
  line on 36.0002°N and 35.9998°N. So the limits are the round values, and
  the inner half of each line stays in the tiles.
- **The inset.** The inset's frame is a rectangle on the sheet, turned by
  a quarter of a degree against the chart's pixels. Its four corners were
  measured in chart pixels, moved six pixels outward, and converted to
  longitude and latitude with the chart's own georeferencing. Six pixels
  are 250 m on the ground. They take the frame's line with them, and they
  leave room for the next edition to sit a pixel or two differently. The
  north and south sides have three more corners each, for the reason given
  below.
- **The blank paper.** The edge of the chart's tint was traced along the
  east and north sides, row by row and column by column. It is nearly
  straight, with steps of a few pixels where the sheet seems to have been
  put together from pieces: the strip along the north side begins all at
  once, 11 pixels high, at one column. The cut-out follows the edge three
  pixels inside the tint, in thirteen pieces for the same reason, and
  reaches well past the sheet on the outside and past the south limit.
  Where the tint steps outward, up to twelve pixels of ocean go with the
  blank paper.

A chart is found by the name of its file as the FAA publishes it, here
`Washington SEC.tif`. A file with any other name is tiled whole, and
`vigeo tile` says so.

## How it is applied

At the highest zoom, a tile pixel is kept when its center lies inside the
boundary. Every other pixel is transparent. Tiles with nothing left are not
written, and the PMTiles file gives the cropped area as its bounds.

On the web map, lines of longitude and latitude are straight and run along
the pixel grid. So the two limits are exact: a column or row of pixels is
either in or out.

A cut-out's corners are placed on the web map one by one, and its sides run
straight between them there. That is not the same line as a straight one on
the sheet, because the chart's projection bends against the web map's. For
the inset's west and east sides the two lines are within 0.2 of a pixel.
For its north and south sides, each 106 km long, they are 5.4 pixels apart
in the middle, which is nearly the whole margin of six. So those two sides
are listed in four pieces each, which brings the two lines within half a
pixel.

The lower zooms are averaged from the cropped tiles, as before. A pixel
there that straddles the boundary is the mean of the part that was kept,
and is partly transparent.

![The south-west corner at full detail](cropping/washington-south-west-corner.png)

The corner where the two limits meet, at zoom 12. One pixel's width of each
border line is left.

### Where this departs from the brief

The brief's pipeline crops the chart first and reprojects it afterwards.
viGeo reprojects each tile and then clears what lies outside the boundary.
The area kept is the same. The difference is in the edge: cropped on the
chart's own pixels, the 36°N limit would be an arc with steps in it, and
GDAL could only come close to it. Cropped on the tile's pixels, it is one
row, and GDAL can be given the very same boundary.

## What is left out

The FAA has said that its digital products are in the public domain, and
that tailored versions are to keep all notations and symbology of the
originals. The cropped tiles leave out:

- the legend, the tables and the notes in the margins,
- the Norfolk inset,
- the parts of labels that hang over the border line into the margin, such
  as the box for Durham's weather station below 36°N,
- the ends of the few lines that run on across the blank paper at the east
  edge, and a strip of ocean beside it, three to twelve pixels wide.

Everything inside the boundary is unchanged. What to do about the rest, for
tiles that are published, is still to be decided (M12 in the brief).

## Compared with GDAL

GDAL's reference tiles are cropped to the same boundary. `vigeo info`
prints it as polygons on the web map: the box of the limits, and then, for
each cut-out, the whole web map with that cut-out as a hole. A pixel is kept
when its center is inside every one of them. `scripts/gdal-tiles.sh` hands
the polygons to GDAL's warper as cutlines, one after another, on the pixel
grid of the highest zoom. [comparison.md](comparison.md) has the results.

One polygon with all the cut-outs as holes would not do. GDAL refuses a
cutline whose hole reaches outside it, and the cut-out for the blank paper
reaches past the south limit.

GDAL has two rules for which pixels a polygon keeps, and they were tried on
a small raster before the reference was set up:

| GDAL command | Keeps a pixel when | Against viGeo's rule |
|---|---|---|
| `gdalwarp -cutline` | its center is inside | the same pixels |
| `gdal raster clip --geometry` | the polygon touches it | 853 pixels, against 807 |

The newer `clip` command passes the warper an option that makes it take
every pixel the polygon touches, and has no way to turn that off. That would
bring back a ring of margin pixels along the boundary. So the reference uses
the warper directly.

## Numbers, on the Washington sectional

| | Whole sheet | Cropped |
|---|---|---|
| Tiles, zooms 5 to 12 | 8,626 | 6,866 |
| Tiles at zoom 12 | 6,391 | 5,039 |
| PMTiles file | 276 MB | 244 MB |
| Time, one thread | 90 s | 70 s |

## Other charts

The other five charts of the sample set have a boundary as well.
[sample-set.md](sample-set.md) has a picture of each.

- **Point Barrow sectional.** Built like Washington: a west limit on 157°W
  and a south limit on 68°N, both measured on the border lines, and one
  cut-out for the blank paper along the north and east edges, 17 to 20
  pixels high and 10 to 23 wide. The gray part east of 141°W is kept.
- **Hawaiian Islands sectional.** The sheet lies turned by 34° in the file.
  The body is a `body` polygon: the four corners of the tinted rectangle,
  three pixels inside the tint's edge. The edge was found from where the
  tint begins and ends along 11 rows and 9 columns of the file. Each side
  fits a straight line within a pixel, and the four lines meet at right
  angles.
- **Baltimore-Washington terminal area chart.** The body is a `body`
  polygon: the four corners of its black frame, which is two pixels wide,
  with the body running down the line's middle. The frame was measured at
  three places on each side.
- **IFR enroute low chart L-34.** The sheet lies turned by 62° in the file.
  The body is a `body` polygon of seven corners: its black frame, which is
  nine pixels wide, with the body running down the line's middle. At the
  north-east end the frame steps in around the inset of the Boston area,
  which has a frame of its own, and the polygon follows the step, so the
  inset and the gap beside it are left out. The strips of scale bars above
  and below the frame are left out too. Four of the sides lie along a row
  or a column of the file, within a pixel and a half, and the three at the
  step are slanted. Each side was measured at two places or more.
- **New York sectional.** Built like Washington: a west limit on 77°W and a
  south limit on 40°N, on the border lines. Each line was found within a
  pixel of where the chart's georeferencing puts the round value, at five
  places along it. On the north and east the chart runs to the edge of the
  file. The file's last column is blank paper in every row, and one cut-out
  takes it away: its inner side runs a twentieth of a pixel inside the
  column before it, in pieces of 600 pixels. The sheet has no inset.

### The sectionals beyond the sample set

The other sectionals get their boundaries in groups. The first group is
Charlotte, Cincinnati, Detroit, Atlanta and Jacksonville, each measured on
its file of edition 99. All five are built like Washington: a west and a
south limit on the border lines, and cut-outs for what else the sheet has
on the other two sides. They were measured by scripts that read every
pixel along a side. The scripts are not in the repo.

**Paper, lines and tint.** A pixel is paper when none of its three color
values is under 247: white, and the faint fringes around print. It is dark
when none of them reaches 110, as the black lines are. Everything else is
tint, the chart's ground. The gray in which the Detroit sectional prints
Canada has the values 240, 240 and 242, and is tint.

**A border line** is looked for at 80 points along the meridian or the
parallel of a round value. A point counts when a dark line lies within
three pixels of where the chart's georeferencing puts the value, with paper
outside it and tint inside. On the ten lines of these charts 56 to 66
points count. The line's middle lies within three quarters of a pixel of
the value at the median of a line's points. At single points it lies up to
2.95 pixels off, and the rule looks no farther than three. The points that
do not count were looked at on two of the lines: they lie beyond the end
of the body, or on a tick of the border's scale, or where other print
touches the line. The limit is the round value, as on Washington.

**A side without a border line.** The chart runs to the sheet's edge
there, but its tint ends short of the edge in places, along a ragged line,
and bands and lines of the chart run on across the blank paper beyond it.
The tint's edge is found on every line of pixels read from the sheet's
edge inward:

1. Whether a stretch of the side has blank paper at all is decided from
   how many paper pixels each line starts with.
2. Which colors are bands and lines over blank paper is learned from the
   sheet. Print that lies before the place where the chart begins as solid
   print, with paper after it, counts when its color was seen so 20 times
   and makes up under a quarter of a percent of the chart inside. Charlotte
   has 22 such colors, and the other four none.
3. The tint begins at the first run of six pixels with no paper and no
   such band among them, and with three pixels of tint at least. A place
   more than 12 pixels deeper than the blank paper is on the lines around
   is not believed: a lake in the color of a band is not blank paper.
4. Peaks up to 20 lines wide are dropped and dips up to 30 lines wide are
   filled. Those are lines that run straight in from the edge, and labels
   that lie across it.

The cut runs three pixels inside the tint's edge, as on Washington. It is
a line of corners that stays within a pixel and a half of that. Where the
tint reaches the sheet's edge, the cut runs a pixel outside the sheet. A
side with blank paper on fewer than one line in fifty is left as it is.
Where a white box of the chart reaches the blank paper, the cut steps in
around the box. Atlanta's east side has one, behind a label, and
Cincinnati's north side has one.

**A frame line** along a side is taken as the terminal area chart's is:
the body runs down the line's middle.

**An inset** is a white panel with a black line around it. The line is
looked for on 41 lines of pixels across each side of the panel, and its
outer edge is taken where most of them have it, which must be half of them
at least. The cut-out's sides run six pixels outside that, as around
Washington's inset. Where the panel runs to the sheet's edge, the cut-out
runs past the edge.

- **Charlotte sectional.** Limits on 82°W and 32°N. Along the north the
  blank paper is up to 36 pixels deep and ragged, from the west border to
  77°25'W. From there to 76°39'W it is thin, five pixels at most, and east
  of that there is none. One cut-out of 149 corners takes it away. The
  east side is printed to the last column but for 122 rows, and is left as
  it is.
- **Cincinnati sectional.** Limits on 85°W and 36°N. The north side is
  printed to the first row on four columns in five. The rest has one to
  six rows of white, and one white box 37 pixels high. Along the east runs
  a strip of 8 to 10 pixels. One cut-out of 248 corners takes both away.
- **Detroit sectional.** Limits on 85°W and 40°N. Canada is printed in
  gray and is kept, as Point Barrow's gray part is. The blank paper is one
  to four pixels along most of the north side, 8 at most, and one or two
  along the east. One cut-out of 185 corners.
- **Atlanta sectional.** Limits on 88°W and 32°N. A black frame line runs
  along the top, two pixels wide, on rows 930 and 931 of the file. Above
  it the sheet has its legend, tables and notes, and three scale bars
  along the line. The body ends in the line's middle. Along the east runs
  a strip of blank paper of 26 pixels. One cut-out of 118 corners takes
  away both.
- **Jacksonville sectional.** Limits on 85°W and 28°N. The chart is
  printed to the first row. It has two insets: the Jacksonville area in
  the sheet's north-east corner, running to both edges, and the Tampa area
  in the south-west. Each has a cut-out, of 46 and 38 corners. The east
  side is printed to the last column but for 72 rows, and is left as it
  is.

The sides along a cut are in pieces of 300 pixels at most, and stray from
a line that is straight on the sheet by less than 0.08 of a pixel.
[chart-cycle.md](chart-cycle.md) has what the comparison with GDAL gave
for the five.

### Long sides in pieces

A polygon's sides are straight on the web map, and a line that is straight
on the sheet is not. The gap grows with the square of the side's length,
and it grows toward the pole. So every long side is listed in pieces: of
200 to 500 pixels where it runs east and west, and up to 1,200 where it
runs north and south.

This holds for the sides beyond the sheet as well. Point Barrow's cut-out
first had its outer side, 640 km long, in one piece. On the web map that
side sagged far into the chart, so the cut-out left the blank paper in and
cut chart away. The check with places measured on the sheet caught it.

## Not covered yet

- A boundary given by the user.

Where two neighboring charts overlap, each is cropped to its own boundary,
and one is laid over the other: [neighbors.md](neighbors.md).
