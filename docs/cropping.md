# Cropping a chart to its body

An FAA chart file shows the whole printed sheet. Around the chart there is a
legend, and there are tables and notes. Only the chart's main body is
georeferenced: on a map, everything else lands on places it does not show.
viGeo crops a chart it knows to its body. This page says how.

![The cropped Washington sectional](cropping/washington-cropped.png)

The Washington sectional as viGeo's tiles show it, at zoom 6. The legend on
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

The corner where the two limits meet, at zoom 11. One pixel's width of each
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

This table is of M8, with tiles of 256 pixels. Since M15 the cropped chart has
1,827 tiles over zooms 5 to 11, 1,317 of them at zoom 11, in a file of
148,954,035 bytes. The whole sheet was not tiled again.

## Other charts

The other six charts of the sample set have a boundary as well.
[sample-set.md](sample-set.md) has a picture of each. The last, the Western
Aleutian Islands East sectional, is told with its West chart in "The
Western Aleutian Islands" further down.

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
  three places on each side. The other terminal area charts are under "The
  terminal area charts" further down.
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

The other sectionals get their boundaries in groups, the first of five
sheets, the second of nine, the third of ten, the fourth of eleven and the
fifth of thirteen. The last is the Western Aleutian Islands sectional,
which is two charts, and one of them, East, is in the sample set as well.
The first group is Charlotte, Cincinnati, Detroit,
Atlanta and Jacksonville, each measured on its file of edition 99. All five
are built like Washington: a west and a south limit on the border lines, and
cut-outs for what else the sheet has on the other two sides. They were
measured by scripts that read every pixel along a side. The scripts are not
in the repo.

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

The cut runs three pixels inside the tint's edge, as on Washington. It is a
line of corners that stays within a pixel and a half of that. How that was
checked is told under "The cut-outs and the measured cut" below. Where the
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
  of that there is none. One cut-out of 150 corners takes it away. The east
  side is printed to the last column but for 122 rows, and is left as it is.
- **Cincinnati sectional.** Limits on 85°W and 36°N. The north side is
  printed to the first row on four columns in five. The rest has one to
  six rows of white, and one white box 37 pixels high. Along the east runs
  a strip of 8 to 10 pixels. One cut-out of 248 corners takes both away.
- **Detroit sectional.** Limits on 85°W and 40°N. Canada is printed in gray
  and is kept, as Point Barrow's gray part is. The blank paper is one to
  four pixels along most of the north side, 8 at most, and one or two along
  the east. One cut-out of 187 corners.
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

### The second group

The second group is Halifax, Montreal, Lake Huron, Green Bay, Chicago,
St. Louis, Memphis, New Orleans and Miami, each measured on its file of
edition 99 with the same scripts. Eight are built like the first group.
Miami's body is not a rectangle.

On the eighteen west and south border lines of these charts 52 to 67 of
the 80 points count. The line's middle lies within 0.55 of a pixel of the
value at the median on seventeen of them. On Halifax's south line it lies
0.82 of a pixel off, which is more than the three quarters that held for
the first group. At single points it lies up to 2.33 pixels off.

The group had cases the first one did not, and the rules grew by this
much:

- **Print that stands in the blank paper.** A line, a band or a symbol of
  the chart may cross the blank paper well short of the tint. Such a run
  of print is passed over when it begins more than 12 pixels short of the
  blank paper's depth on the lines around, and 8 pixels of paper in a row
  follow it before that depth. This holds for where the tint begins, and
  for the place taken instead when that is not believed, which is now the
  line's first print of any color. Without it Memphis kept a notch of
  blank paper where a band crosses it, and Montreal kept a column of it
  under a symbol at the sheet's edge. The first group's five entries come
  out the same with it, corner for corner.
- **An inset's black line** may be two to eight pixels thick. New
  Orleans's is five or six.
- **A panel that lies turned.** Where a panel's sides do not run along the
  file's rows and columns, each side is a straight line fitted to where
  the black line's outer edge is found on 41 lines of pixels. A point more
  than a pixel and a half off the line is dropped, and the line is fitted
  again. The corners are where the four lines meet, and the cut-out runs
  six pixels outside them.
- **A frame line that slants** is a straight line fitted in the same way
  to the line's middle in every column, and the body runs down that.
- **A border line along a part of the body** is looked for at 40 points
  along that part.

The nine charts:

- **Halifax sectional.** Limits on 69°W and 44°N. Most of the sheet is
  Canada, printed in gray, and is kept. Along the whole east side runs a
  strip of blank paper, 6 to 22 pixels wide. Along the north the tint stops
  up to 14 pixels short of the first row west of 64°42'W. In places there
  the chart's shading is printed to the first row, and the cut steps out to
  the edge. On columns 2617 to 2711 the shading fades out over white past
  the edge of the flat gray tint, and the cut runs straight across at depth
  11, as told for the fourth group below. East of 64°42'W the north side is
  printed to the first row. One cut-out of 375 corners.
- **Montreal sectional.** Limits on 77°W and 44°N. Most of the sheet is
  Canada, in gray. The tint stops well short of the edge along the whole of
  both sides: by 31 to 63 pixels on the north and by 33 to 49 on the east.
  Rivers and other lines of the chart, and the ticks at the sheet's edge,
  are printed across that blank paper without the tint, and go with it. In
  four places a band lies over the tint's edge. The cut runs straight across
  them, as told for the third group below. They are on columns 11760 to
  11809 and 13980 to 14035 of the file, on the north, and on rows 10433 to
  10502 and 10873 to 10939, on the east. A cut that followed the tint would
  step out around them by 11, 12, 9 and 13 pixels. One cut-out of 319
  corners.
- **Lake Huron sectional.** Limits on 85°W and 44°N. Most of the sheet is
  Canada, in gray. Blank paper runs along the whole of both sides: up to 32
  pixels deep on the north, and up to 28 on the east, where it grows toward
  the south. In two places a band lies over the tint's edge, on columns
  13818 to 13876 and on columns 14333 to 14457 of the file, on the north.
  The cut runs straight across both, the first as told for the third group
  below and the second, a gray band that slants, as told for the fourth
  group. A cut that followed the tint would step out around the first by 11
  pixels and around the second by 21. One cut-out of 303 corners.
- **Green Bay sectional.** Limits on 93°W and 44°N. Canada is in gray and
  is kept. Along the north the blank paper is ragged and up to 31 pixels
  deep, between 91°30'W and 85°03'W. On the east one row in ten ends in
  white, nine pixels at most, between 46°40'N and 45°07'N. One cut-out of
  199 corners.
- **Chicago sectional.** Limits on 93°W and 40°N. A black frame line runs
  along the top, two pixels wide, on rows 837 and 838 of the file. Above it
  the sheet has tables of frequencies, notes and scale bars. The baseline of
  one scale bar lies 30 rows higher and is nearly as long. The scripts took
  it for the frame line at first, and the pictures showed that. Along the
  east runs a strip of blank paper on most rows, 4 to 9 pixels wide on most
  of them and 16 at most. On rows 11659 to 11714 of the east side a mauve
  band runs on over the blank paper to the sheet's edge, and the cut runs
  straight across it, from depth 10 to 8, as told for the fourth group
  below. One cut-out of 231 corners takes away both.
- **St. Louis sectional.** Limits on 91°W and 36°N. The chart is printed
  to the first row but for 64 columns, which are left as they are. Along
  the east runs a strip of four pixels, from top to bottom, and one white
  box behind a label reaches 30 pixels in. One cut-out of 53 corners.
- **Memphis sectional.** Limits on 95°W and 32°N. The chart is printed to
  the last column but for 39 rows, which are left as they are. Along the
  north the blank paper is ragged, on nearly the whole side: a few pixels
  deep in the west and up to 52 in the east. On columns 17511 to 17568 a
  river is printed past the land's edge to the first row, and the cut runs
  straight across it, at depth 51, as told for the fourth group below. One
  cut-out of 114 corners.
- **New Orleans sectional.** Limits on 91°W and 28°N. The chart is printed
  to the first row and to the last column, but for 35 columns and 82 rows,
  which are left as they are. A diagram of the Eglin and Valparaiso
  terminal area is printed over the Gulf, south of the place itself: a
  white panel with a black line around it, which lies turned a little. It
  shows the area's airspace and is not at its place on the chart, so it is
  cut out as an inset. Its four sides fit straight lines on 31 to 39 of
  the 41 lines, within 0.7 of a pixel. One cut-out of 40 corners.
- **Miami sectional.** Limits on 83°W and 24°N, and a north limit on
  28°30'N. Between 83°W and 82°W the chart reaches up to a border line on
  28°30'N, and that part ends in the east at a border line on 82°W. The
  two lines count at 38 and 32 of their 40 points, with the middle 0.55
  and 0.29 of a pixel from the value at the median. East of 82°W the body
  ends lower, at a black frame line with notes and small diagrams above
  it. That line slants: it falls from row 1040 of the file at 82°W to row
  1050 at the east edge. Of its 13,084 columns, 12,517 have the line's
  middle within three quarters of a pixel of the fitted line. On the east
  the tint ends along a slanted straight line, 141 pixels from the edge
  under the frame line and at the edge from 25°57'N on. One cut-out of 89
  corners takes away what lies east of 82°W and north of the frame line,
  and the blank paper on the east. Its side on 82°W is in one piece: a
  meridian is straight on the web map.

The places for the boundary check are taken by the same scripts. The nine
sheets have 145 of them, 76 that must be gone and 69 that must be there,
in `crates/cli/tests/reference/places.txt`. On the first run of the check,
one of them failed on Montreal and on Lake Huron: the chart "inside the
east edge". The script had taken the east edge's two places, one gone and
one there, on row 15 of the sheet, in its north-east corner. The blank
paper along the north edge lies there too, 32 pixels deep on Montreal and
27 on Lake Huron. So the place that was to be chart was blank paper, and
the cut-out takes it away, as it should. The places were wrong and the
boundaries were right. The script now takes no place in the corner where
the north and the east strip meet. Before it writes the places it tests
each one against the cut-outs: a place that must be there may lie in no
cut-out, and a place on blank paper must lie in one. The two places of
each chart are now on row 86 (Montreal) and row 75 (Lake Huron). Measuring
the fourteen sheets of both groups again gave the same limits and
cut-outs, with no character changed, and the same places but for those
four lines.

The sides along a cut stray from a line that is straight on the sheet by
less than 0.09 of a pixel. [chart-cycle.md](chart-cycle.md) has what the
comparison with GDAL gave for the nine.

### The third group

The third group is Omaha, Kansas City, Wichita, Dallas-Ft Worth, Houston,
San Antonio, Brownsville, Cheyenne, Twin Cities and Billings, each measured
on its file of edition 99 with the same scripts. Eight are built like the
first group: a west and a south limit on the border lines, and cut-outs for
the blank paper on the other two sides. Twin Cities and Billings have no
south border line. Their bodies end at a frame line.

Eight sheets have a west and a south border line and two have a west one
only, which makes eighteen lines. On them 50 to 72 of the 80 points count.
The line's middle lies within 0.57 of a pixel of the value at the median on
all eighteen. At single points it lies up to 2.94 pixels off, on Kansas
City's west line, and the rule looks no farther than three.

The group had cases the first two did not, and the rules grew by this much:

- **A frame line along the south.** Twin Cities and Billings are printed
  past their last ticked parallel, on 44°30'N, down to a straight black
  line, which is the top line of the sheet's three scale bars. A parallel
  curves on the sheet and this line does not, so the strip of chart between
  them is 34 or 35 pixels high in the middle of the sheet and 212 to 244 at
  its ends. The body runs down the line's middle, as at a frame line along
  the north, and the chart has a west limit and no south one: a limit on
  44°30'N would cut that strip away. The west border line meets the frame
  line on 44°25'N and is measured from there up. This frame line has its
  paper under it, where a frame line along the north has it above. So in
  each column, in a window of rows named by hand, the first run of dark
  pixels, one to four thick, with paper under it, is taken for the line.
  Twin Cities' line lies on rows 12132 and 12133 of the file and does not
  slant. Billings's slants: fitted as a straight line it rises from row
  12117 at its west end to row 12109 at its east end, and of its 15,703
  columns, 14,161 have the line's middle within three quarters of a pixel
  of the fitted line. The cut follows the fitted line there, as on Miami. A
  second cut-out takes away all that lies south of the line, of 76 corners
  on each sheet.
- **A band over the tint's edge.** A band, a hatch or a line of the chart
  may lie over the tint's edge and run on across the blank paper beyond it,
  with no paper between it and the tint. The rule for bands learns a band's
  color on lines where paper lies between the band and the tint. The rule
  for print in the blank paper wants 8 pixels of paper in a row after the
  print. Neither finds such a band, so it was not passed over, and the cut
  stepped out around it toward the sheet's edge. A stretch like that is
  named by hand, by its first and last column or row, and the cut runs
  straight across it, from the depth of the blank paper at the line before
  the stretch to the depth at the line after it, rounded to a whole pixel.
  Before that the first and last line are moved outward, each to the first
  line whose depth lies within 2 pixels of the depth 40 lines farther out,
  and then by 3 lines more.

Every stretch where the cut lies 10 pixels or more nearer the sheet's edge
than on the lines 40 to each side, up to 400 lines wide, was looked at in a
picture of the stretch, enlarged. On the eight sheets from Omaha to Cheyenne
there are 26: Kansas City 8, Wichita 7, Dallas-Ft Worth 4 and Houston 7.
Omaha, San Antonio, Brownsville and Cheyenne have none. Eight of the 26 are
the chart's own ground reaching out, such as the top of a lake or a patch of
darker land with an outline. They stayed as measured then. A third search,
told for the fourth group below, found that three of them are lakes, one on
Kansas City and two on Houston, and they are cut straight now. The other 18
are a band, a hatch, a line or a symbol over the tint's edge, and are cut
straight: three on Kansas City, seven on Wichita, four on Dallas-Ft Worth
and four on Houston. They are 40 to 195 lines wide. Against the straight
line the cut had stepped out by up to 42 pixels. Wichita's are the deepest:
on columns 9235 to 9314 the cut had stepped out by 42 pixels, to where the
blank paper is 14 pixels deep, against 56 on both sides. Houston's first
stretch, columns 4069 to 4118, was set by hand, since the rule alone gave
ends that differ by 18 pixels. On Twin Cities the same search found one
more, 428 columns wide, next to the white band, where the chart's own ground
lies nearer the edge. It stays as measured. Billings has none. 16 more
stretches on the four sheets, with steps of 5 to 9 pixels, were looked at in
the same way, and are left as measured.

With no stretch named by hand, the first two groups' fourteen entries come
out the same with both additions, with no character changed. The fourteen
sheets were looked through in the same way. The search found 12 stretches,
on five charts: Halifax 1, Montreal 7, Lake Huron 2, Chicago 1 and Memphis
1. Five are the chart's own ground reaching out, one is lines of the chart
that run up past the edge, and one is a mix. Four on Montreal and one on
Lake Huron are of the band kind: the cut stepped out around a band over the
tint's edge, by 9 to 13 pixels against a straight cut across the place. The
owner accepted the two boundaries so. On 2026-12-04 he said to cut these
five straight too. That changed the two boundaries: Montreal's cut-out got
316 corners, where it had 334, and Lake Huron's 308, where it had 314. The
places for the boundary check did not change. A third search, told for the
fourth group below, looked at the seven that stayed again. Four of them, on
Halifax, Lake Huron, Chicago and Memphis, are not the land's tint, and are
cut straight now. That changed their cut-outs. The corners changed once more
with the check told under "The cut-outs and the measured cut" below, and the
items give them as they are.

The ten charts:

- **Omaha sectional.** Limits on 101°W and 40°N. On the north the tint stops
  short of the edge by 1 to 7 pixels on most columns and by 12 at most, and
  on about one column in seven it is printed to the first row. On the east
  it is printed to the last column on about nine rows in ten. The other rows
  end in white pixels, 1 to 4 of them on most. A white box behind a label,
  near 44°21'N, reaches 38 pixels in over 25 rows, and the cut steps in
  around it. One cut-out of 219 corners.
- **Kansas City sectional.** Limits on 97°W and 36°N. The tint stops short
  of the edge on nearly the whole of both sides. On the north it does so by
  7 to 9 pixels at the west end and by more toward the east, 36 to 38 at the
  east end, but for three short places where it comes within 6 pixels of the
  edge. On the east it does so by 3 to 5 pixels at the north end, and by 16
  to 20 from about the middle of the side to the south end. Bands and lines
  of the chart run on across the blank paper and go with it. Four stretches
  are cut straight: three on the north, 30 to 36 pixels deep, and one on the
  east, 13 to 14 pixels deep. One of them, on columns 12981 to 13036 of the
  north side, is told for the fourth group. One cut-out of 244 corners.
- **Wichita sectional.** Limits on 104°W and 36°N. On the north the tint
  stops short along the whole side: by 26 to 28 pixels at the west end, by
  60 to 62 near the middle and by 58 to 60 at the east end. On the east it
  stops short by 38 to 40 pixels at the north end, by less and less down to
  38°40'N, by 0 to 3 from there to 37°29'N, by 3 to 33 from there to
  36°21'N, and by 0 to 2 from there to the south end. Bands and lines of the
  chart run on across the blank paper and go with it. Seven stretches are
  cut straight: six on the north, 38 to 59 pixels deep, and one on the east,
  11 pixels deep. One cut-out of 245 corners.
- **Dallas-Ft Worth sectional.** Limits on 102°W and 32°N. On the north the
  tint stops short by 7 pixels at most, and on about one column in two it is
  printed to the first row. On the east it stops short by 21 to 34 pixels
  along the whole side. The last 14 columns of the file are white. On about
  three rows in five a strip of very pale gray, 5 to 20 pixels wide and with
  faint shapes in it, lies between that white and the tint. It goes with the
  blank paper. Four stretches are cut straight, all on the east, 24 to 33
  pixels deep. One cut-out of 227 corners.
- **Houston sectional.** Limits on 97°W and 28°N. On the north the tint
  stops short by 19 to 23 pixels on most of the side. At two places, 228 and
  98 columns wide, it comes within 2 pixels of the edge. The second is a
  lake, and the cut runs straight across it. On the east it comes within 2
  pixels of the edge on most rows down to 29°11'N. Below that it stops short
  by 3 pixels at first, by more and more to 19, and by 15 to 19 on most of
  the rest. Six stretches are cut straight: five on the north, 20 to 21
  pixels deep, and one on the east, 18 pixels deep. Two of the five, on
  columns 7327 to 7424 and 11979 to 12016, are told for the fourth group.
  One cut-out of 187 corners.
- **San Antonio sectional.** Limits on 103°W and 28°N. On the north the tint
  stops short by 2 to 3 pixels at the west end, by 0 to 1 for 339 columns
  after that, then by 4 to 5 and by 6 to 7 toward the east. Near 98°12'W a
  white box reaches 57 pixels in, and the cut steps in around it. On the
  east the tint stops short along the whole side: by 41 to 43 pixels at the
  north end, by 57 to 59 between 28°41'N and 28°22'N, and by 32 to 35 at the
  south end. From 28°27'N south it ends at a black line with ticks, which
  slants a little against the file's columns. The cut-out runs along that
  line, three pixels inside the tint's edge. One cut-out of 153 corners.
- **Brownsville sectional.** Limits on 103°W and 24°N. Mexico, in the west
  and south, is printed in gray and is kept. On the north the tint stops
  short by 3 to 4 pixels on most columns and by 10 at most, and on about one
  column in nineteen it is printed to the first row. The east is printed to
  the last column but for 48 rows, which end in up to 22 white pixels and
  are left as they are. One cut-out of 111 corners, on the north side only.
- **Cheyenne sectional.** Limits on 109°W and 40°N. The tint stops short of
  the edge by a few pixels only. On the north it does so by 1 to 3 pixels
  along most of the side and by 7 to 9 for about 60 columns near 108°16'W,
  and from 100°57'W to the east end it is printed to the first row. On the
  east it does so by 0 to 2 pixels along the whole side. One cut-out of 126
  corners.
- **Twin Cities sectional.** A west limit on 101°W, and no south limit: the
  body ends at a frame line, as told above. The part outside U.S. airspace,
  in the north-east, is printed in gray with limited information, as a note
  on the chart says, and is kept. On the north the tint stops short along
  the whole side, by 6 to 27 pixels. Near 95°33'W a white band about 38
  pixels wide comes down from the edge and on through the chart. The cut-out
  goes in 48 to 50 pixels along it, and the rest of the band stays. On the
  east the tint stops short by 1 pixel on most rows, by 6 or fewer on 19
  rows in 20, and by 27 at most. Bands and lines of the chart that run on
  across the blank paper go with it. One stretch is cut straight, on the
  east, 1 pixel deep, as told for the fourth group, and one place that must
  be there lies in it. Two cut-outs: 165 corners on the north and east, and
  76 south of the frame line.
- **Billings sectional.** A west limit on 109°W, and no south limit: the
  body ends at a frame line, as told above. A strip along the north side,
  north of the boundary line printed on 49°N, is Canada, so labeled on the
  chart. It is printed in gray with limited information, as a note on the
  chart says, and is kept. On the north the tint stops short by 5 to 7
  pixels along nearly the whole side, but for 113 columns near the
  north-east corner, from 100°22'W to 100°18'W, where it comes within 2. On
  the east it stops short by 1 to 8 pixels, and on about one row in ten it
  is printed to the last column. Bands and lines of the chart that run on
  across the blank paper go with it. Two cut-outs: 186 corners on the north
  and east, and 76 south of the frame line.

The places for the boundary check are taken by the same scripts. The ten
sheets have 152 of them, 75 that must be gone and 77 that must be there, in
`crates/cli/tests/reference/places.txt`. On Twin Cities and Billings the
places by the south lie on the two sides of the frame line: one just south
of it, which must be gone, and one just north of it, which must be there.
Cutting the 18 stretches straight changed none of the places. The stretch of
Twin Cities that is cut straight, told for the fourth group, added one place
that must be there.

The sides along a cut stray from a line that is straight on the sheet by
less than 0.09 of a pixel. [chart-cycle.md](chart-cycle.md) has what the
comparison with GDAL gave for the ten.

### The fourth group

The fourth group is Great Falls, Seattle, Klamath Falls, San Francisco, Los
Angeles, Las Vegas, Salt Lake City, Denver, Albuquerque, Phoenix and El
Paso, each measured on its file of edition 99 with the same scripts and the
additions told below. Klamath Falls, Salt Lake City, Albuquerque and El Paso
are built like the first group: a west and a south limit on the border
lines, and cut-outs for the blank paper on the other two sides. Salt Lake
City is printed to the first row and to the last column, and has no cut-out.
Great Falls, Seattle, Las Vegas and Denver end at a frame line along the
south, as Twin Cities and Billings do. San Francisco, Los Angeles and
Phoenix have cases that the first three groups did not have.

Eleven sheets have a west border line and six have a south one, which makes
seventeen lines. Sixteen are looked for at 80 points, and on them 48 to 73
points count. The seventeenth, on Los Angeles, is told below. The line's
middle lies within 0.72 of a pixel of the value at the median on all
seventeen. At single points it lies up to 2.75 pixels off, on Great Falls's
west line, and the rule looks no farther than three.

The group had cases the first three did not, and the rules grew by this
much:

- **A south side without a border line.** Until now the sides measured by
  the rules above were the north and the east. Phoenix has no border line
  and no frame line along the south. The chart is printed to a nearly
  straight edge, 47 to 52 pixels above the sheet's bottom edge, with blank
  paper under it. The south side is measured by the same four rules, read
  from the bottom edge upward, and the cut runs three pixels inside the
  tint's edge. The chart has a west limit and no south limit. One cut-out of
  82 corners takes away the blank paper on the south.

- **A frame line along the north that slants.** Miami's frame line slants,
  and the body runs down the fitted line there. The frame line along the
  north slants on San Francisco, Los Angeles and Phoenix too. In each
  column, in a window of rows named by hand, the line's middle is found, a
  straight line is fitted to them, and the cut runs down the fitted line.
  San Francisco's lies on row 983 at its west end and on row 999 at its east
  end, a slant of 15.64 pixels, and of its 14,788 columns, 13,931 have the
  line's middle within three quarters of a pixel of the fitted line. Los
  Angeles's lies on row 1368 at its west end and on row 1372 at its east
  end, a slant of 4.42 pixels, and of its 15,852 columns, 14,403 do.
  Phoenix's slants by 0.13 of a pixel, and of its 15,500 columns, 13,989 do.
  The frame lines of Atlanta and Chicago slant by 0.05 and 0.04 of a pixel.
  Fitted, they lie within 0.07 of a pixel of the row that their cut follows,
  and they stay as they are.

- **A border line on a part of a side.** On Los Angeles the Legend and the
  Basin cover the west edge of the sheet but for the part between them. The
  west border line, on 122°W, shows there only. It is looked for at 40
  points, as a border line along a part of the body is, on rows 6300 to 8030
  of the file. All 40 count. The line's middle lies 0.40 of a pixel from the
  value, and the farthest point 0.98. The limit is the round value.

- **A panel in a corner of the sheet.** Los Angeles has two panels with a
  black line round them, each in a corner: the Legend in the north-west
  corner, and the Los Angeles Basin, an inset, in the south-west corner. Two
  sides of each panel lie on the sheet's edge. Those are not fitted, and the
  cut-out runs past the edge there. The other two sides are fitted as on a
  panel that lies turned: a straight line to where the black line's outer
  edge is found on 41 lines of pixels, in a part of the sheet named by hand.
  The Legend's right side lies on column 1586 (30 of the 41 lines within
  0.59 of a pixel) and its bottom on row 6254 (24 lines within 0.00). The
  Basin's top lies on row 8085 (25 lines within 0.39) and its right side on
  column 4688 (38 lines within 0.86). The cut-outs run six pixels outside
  the fitted lines. They have 56 and 62 corners.

- **A frame line along the south, on four more sheets.** Great Falls,
  Seattle, Las Vegas and Denver end at a frame line along the south, as Twin
  Cities and Billings do. They are measured as told for the third group: a
  west limit and no south limit, the body runs down the line's middle, and a
  second cut-out takes away all that lies south of the line. None of the
  four lines slants by more than 0.24 of a pixel. On each sheet the chart is
  printed past its last ticked parallel, down to the line. A parallel curves
  on the sheet and the line does not, so the strip of chart between them is
  higher at its ends than in the middle. On Great Falls and Seattle the
  parallel is on 44°30'N, as on Twin Cities and Billings, and the strip is
  37.4 to 48.2 pixels high in the middle of the sheet and 214.2 to 252.6 at
  its ends. On Denver and Las Vegas the parallel is on 36°N and the line
  lies on 35°35'N, about 25 minutes of latitude below it. The strip there is
  958.5 to 962.7 pixels high in the middle and 1087.0 to 1096.8 at the ends,
  and the chart is printed over all of it. A south limit on 36°N would cut
  that strip away, so the strip stays, as on Twin Cities and Billings.

Three kinds of stretch are named by hand, each by its first and last column
or row, where rules 2 to 4 above gave a wrong cut. The rest of the side is
measured as before.

- **The cut runs straight across.** This is the stretch of the third group's
  item on a band over the tint's edge: a band, a hatch, a line, a symbol,
  water or shading lies over or past the tint's edge, and the cut stepped
  out around it, toward the sheet's edge. The cut now runs from the depth at
  the line before the stretch to the depth at the line after it. Six
  stretches are new on this group's sheets: three on the east side of Los
  Angeles, one on the south side of Phoenix and two on the north side of
  Great Falls. Seven are new on six sheets of the earlier groups: Halifax,
  Lake Huron, Chicago, Memphis, Kansas City and Houston. The two on Great
  Falls and the seven on the earlier sheets were found by a third search,
  and are told below, after it. The four on Los Angeles and Phoenix are told
  here. On Los Angeles, rows 3756 to 3845 hold a blue band that slants, with
  a black line across it. Rows 5004 to 5082 hold a dashed line, a blue band
  and a comb hatch. Rows 8910 to 9033 hold a blue band with a stepped
  outline and dots. The cut had stepped out by up to 18, 27 and 21 pixels.
  It now runs from depth 36 to 37, from depth 49 to 45 and at depth 25. On
  Phoenix, columns 11656 to 11934 of the south side have a pale gray fringe
  on the blank paper under the chart's edge, which the rules took for tint.
  The cut had stepped out by up to 18 pixels, to depth 29. It now runs at
  depth 47.

- **No learned color is believed.** Rule 2 learns from the sheet the colors
  of bands and lines over blank paper, and rule 3 counts no pixel of such a
  color as tint. Great Falls prints a strip along the north in gray, and the
  chart's own flat gray ground, in the color of a learned band, reaches the
  first row in places. There the cut had stepped in and taken the ground
  away. Four stretches of the north side are named by hand: columns 3859 to
  3898, 6248 to 6378, 7795 to 7951 and 17745 to 17884. On them no learned
  color is believed: paper is paper, a dark pixel is a line, and every other
  pixel is the chart's ground. The other rules then run as always. The
  measuring had found blank paper 11 to 12, 4 to 11, 10 to 14 and 0 to 12
  pixels deep on the four, where the gray ground lies, and finds 0, 0 to 4,
  5 and 0 to 4 now. The north side changed on 464 columns, and the east side
  on none.

- **The depths stay as rule 3 gave them.** Rule 4 fills a dip up to 30 lines
  wide. A narrow bulge of the chart's own ground that reaches out toward the
  sheet's edge is such a dip: the fill steps the cut in and takes the ground
  away. On two stretches of Los Angeles's east side, rows 3999 to 4021 and
  rows 7345 to 7395, the depths of rule 3 are put back after rule 4. The
  first holds the end of a yellow city area with a black outline. The cut
  lay at depth 15 on all 23 rows. It now follows the area, at depth 4 to 14.
  The second holds a bulge of light-green ground, on rows 7352 to 7381. The
  cut lay at depth 41 there. It now lies at depth 32 to 40.

Three more searches were made over every measured side of all 35 sheets of
the four groups. Each stretch that they list was looked at in a picture,
enlarged. The first lists a stretch of 10 lines or more in which every line
has 8 pixels or more of print or ground between the sheet's edge and the
cut, that is, what the cut takes away with the blank paper. The second lists
a stretch of up to 400 lines where the cut lies 10 pixels or more farther
from the sheet's edge than on the lines 40 to each side. The third lists a
stretch of up to 400 lines where the cut lies 10 pixels or more nearer the
sheet's edge than on the lines 40 to each side, as the third group's search
does. On the 24 sheets of the first three groups they list 352 stretches, 16
and 16. On the 11 sheets of this group, with the stretches named above, they
list 88, 8 and 7.

Most of the stretches that the first two searches list stay as measured.
Seven were places where the cut took away ground that belongs to the chart:
four on the north side of Great Falls, two on the east side of Los Angeles
and one on the east side of Twin Cities. The first six are set right as told
above. The last is on rows 8689 to 8717, where the chart's own pale-green
ground and the end of a lake reach the edge. Two white lines, one pixel
wide, run down through them. They are paper by the rules, and they break the
run of six pixels that rule 3 looks for. So the cut stepped in past them, to
depth 11 on rows 8689 to 8712 and to depth 7 on rows 8713 to 8717. On the
rows beside, the blank paper is 1 pixel deep, and the stretch is now cut
straight at that depth. That changed the cut-out of Twin Cities on the north
and east from 171 corners to 165, and added one place that must be there, in
the ground that was cut away.

The third search lists 23 stretches: 16 on the 24 sheets of the first three
groups and 7 on the 11 sheets of this group. Nine of them are not the land's
tint, and are cut straight now, as a band over the tint's edge is: the cut
had stepped out around each of them, toward the sheet's edge. Each is told
here with its sheet, its side and its lines, what lies there, how far the
cut had stepped out, and the depth, or the two depths, between which the cut
runs now:

- Halifax, north side, columns 2617 to 2711: gray relief shading that fades
  out over white, past the edge of the flat gray tint. The cut had stepped
  out by up to 11 pixels. It now runs at depth 11.
- Lake Huron, north side, columns 14333 to 14457: a gray band that slants.
  The cut had stepped out by up to 21 pixels. It now runs from depth 20 to
  22.
- Chicago, east side, rows 11659 to 11714: a mauve band that runs on over
  the blank paper to the sheet's edge. The cut had stepped out by up to 10
  pixels. It now runs from depth 10 to 8.
- Memphis, north side, columns 17511 to 17568: a river that is printed past
  the land's edge to the first row. The cut had stepped out by up to 51
  pixels. It now runs at depth 51.
- Kansas City, north side, columns 12981 to 13036: the top of a lake. The
  cut had stepped out by up to 15 pixels. It now runs at depth 30.
- Houston, north side, columns 7327 to 7424: a lake. The cut had stepped out
  by up to 21 pixels. It now runs at depth 21.
- Houston, north side, columns 11979 to 12016: the top of another lake. The
  cut had stepped out by up to 10 pixels. It now runs at depth 21.
- Great Falls, north side, columns 3587 to 3640: the gray band of an airway,
  labeled V 112, with the top of a river. The cut had stepped out by up to
  13 pixels. It now runs from depth 13 to 15.
- Great Falls, north side, columns 5786 to 5897: a lake. The cut had stepped
  out by up to 12 pixels. It now runs from depth 12 to 11.

The other 14 stay as measured. Thirteen are the land's own tint in another
of the land's colors, and the cut follows its edge: on the north side of
Montreal, columns 12358 to 12393, 12515 to 12636 and 12683 to 12716, blocks
of gray ground; on the north side of Kansas City, columns 7749 to 7779, 7919
to 7998, 8079 to 8188 and 9335 to 9418, darker green ground; on the north
side of Houston, columns 3808 to 4035, a yellow city area with a bay inside
it; on the north side of Twin Cities, columns 11788 to 12215, gray ground;
on the east side of Los Angeles, rows 2433 to 2506, cream ground; rows 3878
to 4021, a yellow city area that holds one of the named stretches; rows 6421
to 6802, ground; and on the east side of Phoenix, rows 1046 to 1085, a
yellow city area, which lies between the two stretches of that side that
were measured again on 2026-12-15, as told for the fifth group. The
fourteenth, on the east side of Los Angeles, rows 7352 to 7353, lies inside
the stretch on rows 7345 to 7395, told above.

Naming a stretch changes the cut-out beyond it. The cut-out is drawn again
from the measurement, and its corners are set anew along the whole side, so
the cut moves by a pixel in places along the side, beside the stretch and
far from it. The cut-outs of the seven sheets, before and after the nine
stretches, were laid on the sheet's pixels, in the 120 rows next to the
north edge and the 120 columns next to the east edge, outside the lines of
the nine stretches. A pixel counts when its center lies inside one cut-out
and not inside the other. They differ in 5,736 pixels, on 5,678 lines: in
one pixel on 5,623 lines, in two on 54 and in five on one line, the first
after Chicago's stretch, where the earlier cut-out stepped. Of those pixels,
2,878 are cut away now and were kept, and 2,858 are kept now and were cut
away. By sheet: Memphis 628, Lake Huron 20, Chicago 134, Kansas City 3,311,
Houston 1,553 and Great Falls 90. Halifax has none. Those numbers were
counted on the cut-outs as they stood after the nine stretches were named,
before the corners at the ends of sides were set right, as told under "The
cut-outs and the measured cut" below.

What stays as measured follows one rule. The land's tint is the edge, in
whatever color the land is printed: green, tan, gray or the yellow of a
city. What lies beyond it goes with the paper: a band, a hatch, a line, a
symbol, water that is printed past the land's edge, a small tab of ground or
water that rule 4 drops, up to 20 lines wide (those found are 14 to 17 lines
wide), and a pale fringe. The cut runs straight at the tint's edge there.
Where the cut had stepped out around such a thing by 10 pixels or more, over
up to 400 lines, it is cut straight, as told above. The cases that stay are
on sheets of the earlier groups: a lake on the east side of Wichita, rows
8929 to 8946; a river on the north side of Memphis, columns 14105 to 14136
and 14147 to 14196; the top of a lake on the north side of Houston, columns
14885 to 14900; tabs on Lake Huron and Charlotte; and a pale fringe on the
north side of Charlotte, columns 2233 to 2376, and along the whole east side
of Dallas-Ft Worth, in 39 stretches. The entries of those sheets do not
change at these places.

With no stretch named by hand, the entries of the 24 sheets of the first
three groups come out the same with these additions, with no character
changed. That was the test of the additions. Since then a stretch has been
named on seven of the 24 sheets, and their entries are not the same: Twin
Cities, and the six where the third search found a stretch that is cut
straight: Halifax, Lake Huron, Chicago, Memphis, Kansas City and Houston.

Five of the sheets have a gray part: a strip along the north of Great Falls
and of Seattle, and Mexico on Los Angeles, Phoenix and El Paso. A gray part
is kept.

The eleven charts:

- **Great Falls sectional.** A west limit on 117°W, and no south limit: the
  body ends at a frame line, as told above. The line lies on rows 12096 and
  12097 of the file and does not slant, and the cut runs along its middle,
  row 12097.0. The line lies on 44°25'N at its west end and on 44°24'N at
  its east end. The last ticked parallel above it is on 44°30'N, and the
  chart is printed between them, 214.2 pixels high at the west end, 37.4 to
  44.4 in the middle and 249.2 at the east end. A strip along the north side
  is printed in gray and is kept. On the north the tint stops short of the
  edge on 12,361 of 15,124 columns, up to 15 pixels deep. On the east it
  does so on 11,160 of 12,095 rows, up to 13 pixels deep. Six stretches of
  the north side are named by hand: four where no learned color is believed,
  and two that are cut straight, on columns 3587 to 3640 and 5786 to 5897,
  as told above. On columns 17767 to 17799, in the north-east corner, three
  tick lines printed to the sheet's edge stand within 33 columns. The
  measuring takes them together for chart, and the cut runs a pixel outside
  the sheet there, 8 pixels nearer the sheet's edge than on the columns
  beside them, which is under the 10 at which a place is cut straight. Of
  the 132 pixels in rows 0 to 3 of those columns, 81 are blank paper. Two
  cut-outs: 365 corners on the north and east, and 76 south of the frame
  line.
- **Seattle sectional.** A west limit on 125°W, and no south limit: the body
  ends at a frame line, as told above. The line lies on rows 12104 to 12106
  of the file and slants by 0.08 of a pixel from end to end, and the cut
  runs along its middle, row 12105.5. The line lies on 44°25'N at its west
  end and on 44°24'N at its east end. The last ticked parallel above it is
  on 44°30'N, and the chart is printed between them, 218.1 pixels high at
  the west end, 41.3 to 48.2 in the middle and 252.6 at the east end. A
  strip along the north side, above a black boundary line with ticks, is
  printed in gray and is kept, as Billings's strip is. On the north the tint
  stops short of the edge on 6,274 of 15,123 columns, up to 11 pixels deep.
  On the east it does so on 11,273 of 12,103 rows, up to 14 pixels deep. Two
  cut-outs: 340 corners on the north and east, and 74 south of the frame
  line.
- **Klamath Falls sectional.** Limits on 125°W and 40°N. On the north the
  tint stops short of the edge on 927 of 15,700 columns, up to 7 pixels
  deep. On the east it does so on all 11,887 rows, 3 to 4 pixels deep. One
  cut-out of 127 corners.
- **San Francisco sectional.** Limits on 125°W and 36°N. A black frame line
  runs along the north and slants, as told above. Above it lies a strip of
  tables and notes. The east side has blank paper on 24 of 11,022 rows, 4
  pixels at most, and is left as it is. One cut-out of 64 corners takes away
  what lies north of the frame line.
- **Los Angeles sectional.** Limits on 122°W and 32°N. The west border line
  shows on a part of the side only, a black frame line runs along the north
  and slants, and the Legend and the Basin are cut out as panels, as told
  above. Above the frame line lies a strip of tables and notes. Mexico, in
  the south-east, is printed in gray and is kept. On the east the tint stops
  short of the edge on 10,431 of 10,702 rows, by up to 63 pixels. Five
  stretches of the east side are named by hand: three are cut straight, and
  in two the depths are put back, as told above. Three cut-outs: 249 corners
  on the north of the frame line and the east, 56 round the Legend and 62
  round the Basin.
- **Las Vegas sectional.** A west limit on 118°W, and no south limit: the
  body ends at a frame line, as told above. The line lies on rows 11757 and
  11758 of the file and slants by 0.24 of a pixel from end to end, and the
  cut runs along its middle, row 11758.0. The line lies on 35°35'N at both
  ends. The last ticked parallel above it is on 36°N, and the chart is
  printed between them, 1089.9 pixels high at the west end, 961.3 to 962.7
  in the middle and 1096.8 at the east end. On columns 14760 to 16439 a
  strip of white ground lies between the tint and the line, with contour
  lines, a stream and the hatch of an airspace in it. It is 12.5 to 15.0
  pixels high at the median and 37 at most, and the cut keeps it. The north
  side has blank paper on 243 of 14,727 columns, 4 pixels at most, and is
  left as it is. The east side is printed to the last column. One cut-out of
  74 corners, south of the frame line.
- **Salt Lake City sectional.** Limits on 117°W and 40°N. The chart is
  printed to the first row and to the last column, with no blank paper along
  either side. No cut-out.
- **Denver sectional.** A west limit on 111°W, and no south limit: the body
  ends at a frame line, as told above. The line lies on rows 11767 and 11768
  of the file and slants by 0.01 of a pixel from end to end, and the cut
  runs along its middle, row 11768.0. The line lies on 35°35'N at both ends.
  The last ticked parallel above it is on 36°N, and the chart is printed
  between them, 1087.0 pixels high at the west end, 958.5 to 959.4 in the
  middle and 1091.5 at the east end. On the north the tint stops short of
  the edge on 11,547 of 14,705 columns, up to 16 pixels deep. On the east it
  does so on all 11,766 rows, 11 to 33 pixels deep. A white band of the
  chart, labeled TAC, reaches the east edge, and a mauve band and a blue
  band run on over the blank paper at its end. The blank paper is 13 pixels
  deep on the rows before it, 31 to 33 on rows 2112 to 2134 and 20 on rows
  2135 to 2178, and it falls to 14 by row 2195. The cut steps in around the
  band's end, as around any white box that reaches the blank paper. Two
  cut-outs: 211 corners on the north and east, and 70 south of the frame
  line.
- **Albuquerque sectional.** Limits on 109°W and 32°N. Blank paper lies
  along the whole of both sides: on the north on all 15,344 columns, 18 to
  32 pixels deep, and on the east on all 11,079 rows, 30 to 44 pixels deep.
  One cut-out of 166 corners.
- **Phoenix sectional.** A west limit on 116°W, and no south limit, as told
  above. A black frame line runs along the north, on rows 659 and 660 of the
  file, and the cut follows the fitted line. Above it lies a strip of tables
  and notes. Mexico, in the south-west, is printed in gray and is kept. The
  east side has blank paper on all 11,636 rows, 7 to 23 pixels deep, and the
  south side on all 15,917 columns, 47 to 52 pixels deep. One stretch of the
  south side is cut straight, as told above. On rows 1046 to 1085 of the
  east side a yellow city area with a black outline reaches out, and the cut
  follows it, 15 and 16 pixels nearer the edge than on the rows beside it.
  The rest of the east side was measured again on 2026-12-15, as told for
  the fifth group, and the owner accepted it that day. Two cut-outs: 127
  corners on the north of the frame line and the east, where there had been
  272, and 82 on the south.
- **El Paso sectional.** Limits on 109°W and 28°N. Mexico, in the south and
  west, is printed in gray and is kept. On the north the tint stops short of
  the edge on 858 of 14,620 columns, up to 10 pixels deep. On the east it
  does so on 10,870 of 11,068 rows, up to 21 pixels deep. The east side was
  measured again on 2026-12-15, as told for the fifth group, and the owner
  accepted it that day. Before it the tint stopped short on 10,811 rows. One
  cut-out of 201 corners, where there had been 211.

The places for the boundary check are taken by the same scripts. The eleven
sheets have 170 of them, 85 that must be gone and 85 that must be there, in
`crates/cli/tests/reference/places.txt`. On the four sheets with a frame
line along the south, the places by the south lie on the two sides of the
line: one just south of it, which must be gone, and one just north of it,
which must be there. On Los Angeles each panel has four places that must be
gone, its middle, two of its frame's sides and the corner between them, and
two that must be there, on the chart just outside it. On Phoenix the south
edge has two places that must be gone, on the blank paper, and two that must
be there, inside the edge, as the east edge has. Six of the places that must
be there lie in the six stretches where the cut had gone into the chart's
ground, four on Great Falls and two on Los Angeles, one in each. Each lies
between the cut and where the cut would have run if the stretch had not been
named, at least three chart pixels from each. Measured on the sheet, from
the pixel's center to the nearest side of a ring, the distances are 3.5 to
8.01 pixels. Twin Cities, of the third group, has one such place, in its
stretch, with distances of 4.5 and 5.5 pixels.

The sides along a cut stray from a line that is straight on the sheet by
less than 0.09 of a pixel.

### The fifth group

The fifth group is the thirteen Alaska sectionals: Cape Lisburne, Nome,
Fairbanks, Dawson, Bethel, McGrath, Anchorage, Seward, Juneau, Ketchikan,
Kodiak, Cold Bay and Dutch Harbor, each measured on its file of edition 99
with the same scripts and the additions told below. The owner accepted the
group on 2026-12-15. Ten are built like the first group: a west and a south
limit on the border lines, and cut-outs for the blank paper on the other two
sides and for what else the sheet has. Bethel, Seward and Cold Bay end at a
frame line along the south, as Twin Cities, Billings, Great Falls, Seattle,
Las Vegas and Denver do. Seward and Cold Bay are printed on sheets about
half as high as the rest.

Thirteen sheets have a west border line and ten have a south one, which
makes 23 lines. All are looked for at 80 points, and on them 43 to 76 points
count. On Bethel, Seward and Cold Bay the west line is measured from where
the frame line meets it, up, as on Twin Cities and Billings. The line's
middle lies within 0.80 of a pixel of the value at the median on all 23. The
farthest is Bethel's west line, where the fourth group's farthest was 0.72.
At single points it lies up to 2.95 pixels off, on Nome's south line, and
the rule looks no farther than three.

Four west limits lie on a half degree and not on a round value: Cape
Lisburne's and Nome's on 171°30'W, Anchorage's on 151°30'W and Seward's on
152°30'W. The middles of the four lines lie 0.16, 0.03, 0.29 and 0.19 of a
pixel from the limit at the median. No west or south limit of the first four
groups lies on a half degree.

The group had cases the first four did not, and the rules grew by this much:

- **White ground, and print past the land's tint.** On eight sheets shading
  is printed on past the land's tint along parts of the north or the east
  side, and on six of them, Anchorage, Seward, Juneau, Ketchikan, Kodiak and
  Cold Bay, ground is printed in white, with shading and contour lines on
  it. Rules 1 to 4 take that white ground for blank paper, and cut into the
  chart, and they take the shading and the lines for chart, and keep them.
  The rule that holds is the one accepted for the fourth group: the land's
  tint is the edge, in whatever color the land is printed, and what lies
  past it goes with the paper. What is new is how the tint's own edge is
  found where rules 1 to 4 miss it. On each line of pixels, read inward from
  the sheet's edge, a sharp edge is a light pixel, with all three values 228
  or more, that has eight pixels of the land's tint right inside it. Tint
  here is a pixel that is not light, not dark and not water, which is a
  pixel whose blue is 18 or more above its red. Where gray shading is dark
  right up to the land, a sharp edge is a gray pixel instead, one whose
  largest value is at most 8 above its smallest, with eight pixels of
  colored land right inside it. Only edges within a band of depths named by
  hand count. A stretch of 125 lines or more is named by hand, by its first
  and last column or row and by that band, and is cut into windows of about
  250 lines. In each window the depth at which most lines have a sharp edge
  within a pixel is found, and when 15 lines or more have, the window gives
  a point, the mean line and the mean depth of those edges. A window without
  such a pile is bridged. The edge is the straight line from point to point.
  Before the first point and after the last it runs on from the two nearest
  points when their slope is at most 0.006 of a pixel to a line, and level
  when it is more. The cut runs three pixels inside the edge, with the depth
  rounded to a whole pixel.

- **How many, and how deep.** 18 stretches on 8 of the 13 sheets are
  measured so: three each on Fairbanks and Nome, four on Seward, two each on
  Anchorage, Ketchikan and Kodiak, and one each on Juneau and Cold Bay. They
  are 125 to 7,331 lines long, and their lines lie 1 to 86 pixels from the
  file's edge. Three more are on the east sides of Phoenix, two, and El
  Paso, one, told below. Against rules 1 to 4 alone, the 18 stretches keep
  113,890 non-paper pixels that those rules cut away, and cut away 208,429
  that they kept.

- **White ground that reaches the sheet's edge.** Where white ground with
  print on it lies at the sheet's edge and no line of the tint runs through
  it, there is no line to follow, and the cut takes nothing away. Four
  places are named by hand so. On the north side of Seward, columns 2414 to
  3040, print lies within 2 pixels of the edge on 142 of 627 columns. On the
  north side of Juneau, columns 1948 to 5133, it does so on 1,950 of 3,186.
  On the north side of Ketchikan, columns 15651 to 16015, it does so on 187
  of 365. On the east side of Anchorage, rows 7001 to 7045, print on white
  ground reaches the last column on every row, and the cut would have gone
  in by 26 to 27 pixels. Together the four keep 51,524 non-paper pixels that
  rules 1 to 4 cut away.

- **A line carried on from the lines beside it.** In two places a band lies
  at the land's edge, and the tint's sharp edge is not found there. On the
  east side of Nome, rows 822 to 1021, a blue band lies over the land. The
  line is fitted straight on the depths that rules 1 to 4 gave for the 302
  rows before it, rows 520 to 821, and carried on over the 200 rows, from
  depth 22.6 to 24.1. On the north side of Anchorage, columns 12020 to
  12041, a gray band lies over blank paper at the edge, with paper above and
  below it, and rules 1 to 4 take it for tint. The line is fitted on the 120
  columns before it, columns 11900 to 12019, and carried on over the 22
  columns, at depth 32.3 to 32.6. Both places are named by hand, by their
  first and last line and by the lines the fit is made on.

- **A patch of land printed farther out than its neighbors.** A patch of the
  chart's own ground may reach out to the sheet's edge, or nearly, where the
  land beside it does not. It is chart, no stretch is named across it, and
  the cut follows it as measured, with a step at each side. Four places are
  left so. On the north side of Fairbanks, columns 4418 to 4473, a patch of
  green ground is printed to the first row, 17 pixels farther out than the
  land beside it, and the cut steps from depth 17 to 0 and back. On the
  north side of Anchorage, columns 12042 to 12116, a patch of cream ground
  lies 20 to 21 pixels from the edge, against 32 on its west side. On the
  east side of Nome, rows 1023 to 1054, green ground reaches to 2 pixels
  from the file's edge, and on rows 1334 to 1425 to the edge itself. The
  rule is the fourth group's, which keeps the land's tint in whatever color
  the land is printed.

- **Three frame lines along the south, one with a step.** Bethel, Seward and
  Cold Bay are measured as told for the third group: a west limit and no
  south limit, the body runs down the line's middle, and a second cut-out
  takes away all that lies south of the line. Bethel's line lies on rows
  12074 and 12075, with its middle on row 12075.0 and no slant, and of its
  15,581 columns 15,522 have the line's middle within three quarters of a
  pixel of the fitted line. Cold Bay's runs from row 6096.7 at column 1634
  to row 6089.2 at column 16566, a slant of 7.44 pixels, and of its 14,936
  columns 14,517 are within three quarters of a pixel of the fit. Seward's
  has a step in it. West of the step the lower part lies on rows 6193 and
  6194, with its middle on row 6194.0, from the west border line to column
  3111, and 1,531 of its 1,535 columns are within three quarters of a pixel
  of the fit. The step is a black line on columns 3153 and 3154, from row
  6111 to row 6187. East of the step the upper part runs from row 6105.6 at
  column 3198 to row 6090.7 at column 17869, a slant of 14.95 pixels, and of
  its 14,688 columns 14,341 are within three quarters of a pixel of the fit.
  The cut runs east along the lower part's middle, up the middle of the
  step's line, column 3154.0, to the upper part at row 6105.7, and on east
  along the upper part's fit. On each of the three the chart is printed past
  its last ticked parallel, down to the line, and all of it is kept, with
  the tint key, the caution boxes, the tables of frequencies and the notes
  that are printed on the strips. Bethel's line lies 1,087 pixels below the
  parallel on 60°N near its west end, 794 to 810 at the middle and 1,169
  near its east end. Cold Bay's lies 373 below the parallel on 54°N near its
  west end, 160 to 171 at the middle and 430 near its east end. Seward's
  lower part lies 1,015 below the one on 59°30'N at its west end and 895 at
  the step, and its upper part 801 at the step, 584 to 619 at the middle and
  974 near its east end. The west border line meets the frame line on
  59°35'N on Bethel, on 59°07'N on Seward and on 53°51'N on Cold Bay.

- **Panels found by their frame.** Four panels are found by their frame:
  Lavrentiya/Providenyia on Nome, Seward Glacier Area and Juneau High
  Density Traffic Area on Juneau, and the panel in the south-east corner of
  Kodiak. The black line is read as any dark run of 2 to 20 pixels, with
  nothing asked of what lies beside it. On each side the outermost straight
  line, with a slant of up to one pixel in a hundred, that has such a run on
  21 or more of the 41 lines of pixels is taken, and fitted again to the
  runs nearest to it. A side on the sheet's edge is not looked for. The
  cut-out runs six pixels outside the line. The line is 12 pixels thick on
  Nome's panel, 4 to 6 on Seward Glacier Area, 4 to 5 on the Traffic Area
  and 3 to 4 on Kodiak's, and 27 to 41 of the 41 lines have a run on each
  side. Three sides of Nome's panel slant by 1.1 to 1.5 pixels, the left
  side of the Traffic Area by 4.5 pixels over 4,292 rows, and the east side
  of Kodiak's panel by 17.8 pixels over 2,378 rows. Kodiak's panel runs to
  the sheet's bottom edge, and its cut-out runs 66 pixels past it.

- **Places cut straight, as in the third and fourth groups.** 27 places on 9
  sheets are named by hand where a band, a hatch, a line, a symbol or
  shading lies over the tint's edge and the cut would step out around it by
  10 to 42 pixels. The cut runs straight across, from the depth before the
  place to the depth after it. Each is told with its chart below.

The numbers in these rules, such as the 228, the 250 lines and the 125
lines, are of the same kind of choice as those above. The owner did not
choose them.

The thirteen charts:

- **Cape Lisburne sectional.** Limits on 171°30'W and 68°N. A strip along
  the north, in the east, is printed in gray and is kept. The tint stops
  short of the edge along the whole of both sides, up to 9 pixels deep on
  the north and 21 on the east. Three places on the east are cut straight,
  on rows 2167 to 2205, 7206 to 7258 and 9007 to 9066: maroon dots and a
  bar, and two blue bands. The cut had stepped out by 11 to 14 pixels. On
  rows 9450 to 9505 a blue band with a black ruler line lies over the edge,
  and the edge lies at depth 11 to 16 against 17 on both sides. That step of
  6 pixels is under the 10 at which a place is cut straight, and it stays.
  One cut-out of 178 corners.
- **Nome sectional.** Limits on 171°30'W and 64°N. The north side is printed
  to the first row but for 19 of its 14,540 columns, and is left as it is.
  On the east the tint stops short of the edge up to 24 pixels deep. Three
  stretches are measured by the tint's own edge, on rows 0 to 430, 1428 to
  2320 and 10300 to 10600, with the line at depth 23 to 24, 21 to 22 and 17.
  Rows 822 to 1021 have a carried line, and rows 1023 to 1054 and 1334 to
  1425 have patches of ground. Three places are cut straight, on rows 456 to
  486, 1095 to 1139 and 2859 to 2949, where the cut had stepped out by 10 to
  22 pixels. The panel in the north-west is found by its frame. Two
  cut-outs: 139 corners on the east, and 36 round the panel.
- **Fairbanks sectional.** Limits on 158°W and 64°N. On the north the tint
  stops short of the edge up to 30 pixels deep, and on about one column in
  fifty it is printed to the first row. On the east it stops short up to 34
  pixels deep. Three stretches are measured by the tint's own edge: on the
  north columns 16190 to 16450, with the line at depth 15, and on the east
  rows 533 to 657 and 725 to 864, at 31 and 23. Four places are cut
  straight, on the north on columns 4197 to 4265 and 8927 to 8996, and on
  the east on rows 1252 to 1323 and 1376 to 1463, where the cut had stepped
  out by 16 to 24 pixels. A patch of green ground on columns 4418 to 4473 of
  the north is kept. One cut-out of 547 corners, the most of any chart.
- **Dawson sectional.** Limits on 145°W and 64°N. The north side has blank
  paper before the tint on 103 of its 13,976 columns only, and is left as it
  is. On the east the tint stops short of the edge up to 26 pixels deep, but
  by 39 to 41 on rows 30 to 74. No place is named by hand. One cut-out of
  194 corners, on the east side only.
- **Bethel sectional.** A west limit on 173°W, and no south limit: the body
  ends at a frame line, as told above. On the north the tint stops short of
  the edge up to 47 pixels deep. On the east the chart is printed to the
  last column on about five rows in eight, and on the others the tint stops
  short by 13 pixels at most. Two places on the north are cut straight, on
  columns 4314 to 4417 and 9862 to 9929, where a slanting band lies over the
  edge, a blue one with a black line across it and a mauve one with a dark
  maroon line along it. The cut had stepped out by 10 to 25 pixels. Two
  cut-outs: 206 corners on the north and east, and 70 south of the frame
  line.
- **McGrath sectional.** Limits on 162°W and 60°N. The chart is printed to
  the first row on about six columns in seven and to the last column on
  about nine rows in ten. On the others the tint stops short of the edge by
  1 to 4 pixels on the north and 1 to 3 on the east. No place is named by
  hand. One cut-out of 168 corners.
- **Anchorage sectional.** Limits on 151°30'W and 60°N. On the north the
  tint stops short of the edge up to 78 pixels deep. On the east it does so
  up to 51 pixels deep, and on about one row in twenty it is printed to the
  last column. Two stretches are measured by the tint's own edge, on columns
  8672 to 9800 of the north and rows 7677 to 10907 of the east, with the
  line at depth 23 to 28 on both. The carried line on columns 12020 to
  12041, the patch of cream ground on columns 12042 to 12116 and the white
  ground on rows 7001 to 7045 of the east are told above. Three places on
  the north are cut straight, on columns 3373 to 3447, 7373 to 7419 and
  11382 to 11425, where the cut had stepped out by 11 to 14 pixels. One
  cut-out of 463 corners.
- **Seward sectional.** A west limit on 152°30'W, and no south limit: the
  body ends at a frame line that has a step in it, as told above. On the
  north the chart is printed to the first row on about one column in ten,
  and on the others the tint stops short of the edge up to 17 pixels deep.
  On the east it stops short by 16 to 27 on most rows. Four stretches are
  measured by the tint's own edge: on the north columns 7610 to 9952 and
  16885 to 17140, with the line at depth 5 to 9 and 11, and on the east rows
  0 to 4600 and 4601 to 5500, at 25 to 27 and 17 to 20. On columns 2414 to
  3040 of the north, white ground lies at the first row, and nothing is cut.
  Two cut-outs: 252 corners on the north and east, and 77 south of the frame
  line.
- **Juneau sectional.** Limits on 141°W and 56°N. On the north the chart is
  printed to the first row on about one column in four, and on the others
  the tint stops short of the edge up to 54 pixels deep. On the east it
  stops short up to 86 pixels deep, and the depth grows from north to south.
  One stretch, rows 8300 to 10981 of the east, is measured by the tint's own
  edge, with the line at depth 62 to 86. Relief shading lies above it, and
  the stretch cuts away 65,572 non-paper pixels that rules 1 to 4 kept. On
  columns 1948 to 5133 of the north, white ground lies at the first row, and
  nothing is cut. Nine places are cut straight: eight on the north, 40 to 83
  columns wide and between columns 10243 and 16239, and one on the east, on
  rows 6642 to 6885. The cut had stepped out by 19 to 42 pixels around gray
  bands, a black line, relief shading that fades out over white, and, on the
  east, shading and the top of a lake. The Juneau inset and two panels,
  Seward Glacier Area and Juneau High Density Traffic Area, are cut out.
  Four cut-outs: 248 corners on the north and east, 32 round the Juneau
  inset, 30 round Seward Glacier Area and 64 round the Traffic Area.
- **Ketchikan sectional.** Limits on 139°W and 52°N. On the north the chart
  is printed to the first row on about four columns in five, and on the
  others the tint stops short of the edge up to 20 pixels deep. On the east
  it stops short up to 28 pixels deep. Two stretches are measured by the
  tint's own edge: on the north columns 13365 to 15635, with the line at
  depth 10 to 20, and on the east rows 250 to 7580, at 14 to 28, the longest
  of the 18. On columns 15636 to 15650 of the north the edge of the gray
  ground slants down to the file's edge, and the cut runs straight across,
  from depth 10 to 0. On columns 15651 to 16015, white ground lies at the
  first row, and nothing is cut. Two cut-outs: 202 corners on the north and
  east, and 42 round the Ketchikan inset.
- **Kodiak sectional.** Limits on 162°W and 56°N. On the north the tint
  stops short of the edge up to 7 pixels deep, and on about one column in a
  hundred it is printed to the first row. On the east it stops short up to
  24 pixels deep. Two stretches are measured by the tint's own edge: on the
  north columns 12805 to 13641, with the line at depth 4 to 5, and on the
  east rows 1000 to 1840, at 15 to 16. On rows 9020 to 9098 of the east a
  blue band with a dark blue line along its east side lies over the edge,
  and the cut, which had stepped out by 11 pixels at most, runs straight
  across. The panel in the south-east corner is found by its frame. Two
  cut-outs: 159 corners on the north and east, and 45 round the panel.
- **Cold Bay sectional.** A west limit on 164°W, and no south limit: the
  body ends at a frame line that slants, as told above. On the north the
  chart is printed to the first row on about one column in five, and on the
  others the tint stops short of the edge up to 5 pixels deep. On the east
  it is printed to the last column on about one row in eighty, and on the
  others the tint stops short up to 10 pixels deep. One stretch, columns
  8650 to 9035 of the north, is measured by the tint's own edge, with the
  line at depth 1 to 2. Two cut-outs: 159 corners on the north and east, and
  70 south of the frame line.
- **Dutch Harbor sectional.** Limits on 173°W and 52°N. On the north the
  tint stops short of the edge up to 10 pixels deep, and on about one column
  in two hundred it is printed to the first row. On the east it stops short
  up to 28 pixels deep. On rows 9155 to 9240 of the east a slanting blue
  band with a dark blue line along its east side lies over the edge, and the
  cut, which had stepped out by 20 pixels at most, runs straight across.
  Three cut-outs: 165 corners on the north and east, 42 round the Pribilof
  Islands inset and 46 round the Dutch Harbor inset.

**Phoenix and El Paso, measured again.** The boundaries of Phoenix and El
Paso were accepted on 2026-12-05, with the fourth group. On 2026-12-15 their
east sides were measured again, with the tint's own edge, in two stretches
on Phoenix and one on El Paso, as told above. The owner accepted the new
entries that day, with the group. Their other sides did not change. On both
east sides pale gray shading is printed on past the land's tint, and rules 1
to 4 took it for chart.

On Phoenix the two stretches are rows 661 to 1045 and 1086 to 12042 of the
east side, 385 and 10,957 rows, with tan and yellow land under the shading.
There the blank paper was 7 to 23 pixels deep, 12 at the median. The lines
are made from 2 and 44 points, whose depths lie between 15.9 and 23.1, and
run from depth 20.1 at row 661 to 22.7 at row 1045 and from 22.0 at row 1086
to 21.9 at row 12042. The blank paper is now 16 to 23 pixels deep, 20 at the
median. Of the 11,342 rows, 10,428 lie deeper than before, by 1 to 13 pixels
and 8 at the median, 835 are as they were and 79 lie one pixel less deep. So
78,690 non-paper pixels are cut away that the boundary accepted before kept,
and 79 are kept that it cut away. On rows 1046 to 1085, between the
stretches, a yellow city area with a black outline reaches out to depth 7.
Rules 1 to 4 hold there, as the fourth group had it, and the cut follows the
area, with steps of 16 pixels at row 1046 and 15 at row 1086. After row
12042 a gray ground begins, with its own edge at depth 11 to 12, and rules 1
to 4 hold there, with a step of 9.9 pixels at row 12042. The cut-out on the
north of the frame line and the east has 127 corners, where it had 272, and
the one on the south, 82, is as it was.

On El Paso the stretch is rows 5600 to 6600 of the east side, 1,001 rows,
where pale cream and yellow land lies under a pale gray strip. The blank
paper was 0 to 12 pixels deep there, 4 at the median. The line, made from 4
points, runs from depth 13.9 at row 5600 to 12.1 at row 6600, and the blank
paper is now 12 to 15 pixels deep, 14 at the median. 973 of the 1,001 rows
lie deeper than before, by 1 to 13 pixels and 9 at the median. So 8,971
non-paper pixels of the file are cut away that rules 1 to 4 kept, and none
are kept that they cut away. The cut-out on the north and east has 201
corners, where it had 211.

The fourth group's section is changed where it said otherwise of the two
east sides. Jacksonville, of the first group, was measured again in the same
run, and its entry is the same. Of the 41 entries that were in the list
before this group, only those of Phoenix and El Paso changed.

**What is left as measured.** Twelve ends of stretches have a step of 3 to
22 pixels between the line and the edge that rules 1 to 4 give beside it,
and the cut steps there: five on Fairbanks, two on Anchorage, three on
Ketchikan, one on Seward, at 4600, and one on Nome, at 1428. On the east
side of Ketchikan, in five runs of 20 to 53 rows, the nearest sharp edge
lies 3 pixels or more less deep than the line. It is the edge of a lighter
gray shading, up to 14 pixels above the line, and the line stays on the
darker gray tint's edge. On the east side of Nome, rows 1184 to 1308, yellow
patches of land reach out, and the edge follows them at depth 6 to 10,
against 15 to 22 beside them. On the north side of Anchorage, columns 8898
to 9270, white ground with marsh signs and a red hatch that reaches the
file's edge lie in the stretch, and the line runs across them. On Seward's
north side, left of column 2414, the edge from rules 1 to 4 stands at depth
15 to 16, and the cut steps by 16 pixels at column 2414, where a tan patch
reaches the sheet's edge. On the north side of Dawson, columns 16507 to
16550 have 7 to 9 pixels of blank paper. The side has it on 103 of its
13,976 columns, fewer than one in fifty, and is left as it is. On the north
side of Seward, columns 2780 to 3040 of the white ground told above have a
strip of white paper above the cream land on 164 of 261 columns, mostly 4 to
6 pixels deep and up to 11, which the cut leaves.

A search over the thirteen sheets lists 46 runs of 24 lines or more where
the first eight pixels in a row of colored land lie 5 pixels or more deeper
than the edge. The 24 of them with 60 lines or more, or 10 pixels or more,
were looked at in pictures, enlarged. Five lie inside a stretch or a carried
line, and the line runs across them: three on Anchorage, one on Seward and
one on Nome. The other 41 stay as measured.

The places for the boundary check are taken by the same scripts. The
thirteen sheets have 302 of them, 171 that must be gone and 131 that must be
there, in `crates/cli/tests/reference/places.txt`. Each inset and each panel
has nine places that must be gone, its middle, its frame's four sides and
the four corners between them, and four that must be there, on the chart
just outside each side. Kodiak's panel runs to the sheet's bottom edge, so
it has six and three. On the three sheets with a frame line along the south,
the places by the south lie on the two sides of the line: one just south of
it, which must be gone, and one just north of it, which must be there.
Seward has places at the step too: two that must be gone, south of the lower
part and east of the step's vertical line, and three that must be there,
north of the lower part, just west of the step's vertical line and in the
patch between the lower line and the upper line's extension. Of the places
of the earlier sheets, only Phoenix's four on the east edge lie elsewhere
than before, two that must be gone and two that must be there: the pair at
35.675°N is now at 35.592°N, and the pair at 33.018°N at 31.283°N.

The sides along a cut stray from a line that is straight on the sheet by
0.021 to 0.228 of a pixel on the 24 cut-outs of the thirteen sheets:
Dawson's and Nome's east cut-outs by 0.021 and 0.024, Cape Lisburne's by
0.228, and the other 21 by 0.099 to 0.157. The first four groups gave less
than 0.09. The cut-outs of Phoenix stray by 0.064 and 0.060, and El Paso's
by 0.050.

### The Western Aleutian Islands

The Western Aleutian Islands sectional is the last sectional. Its zip file
holds two charts, West and East, each a sheet of its own. They are two
charts of the list, each with its own boundary and its own file of tiles,
as the owner decided on 2026-12-16. Each was measured on its file of
edition 99 with the same scripts and the additions told below. West's file
is 16,544 by 6,225 pixels, on a Lambert Conformal Conic projection
centered on 173°30'E. East's is 16,541 by 6,357 pixels, centered on
177°30'W, and lies across the 180° meridian. The owner accepted the
two boundaries on 2026-12-16, and they were pushed on 2026-12-18. East is
also the seventh chart of the sample set, as the owner decided with the
plan: [sample-set.md](sample-set.md).

Both sheets have a south limit on 51°N, on their border line, and end at a
black frame line along the north, which is taken as on Atlanta and the
other sheets with one: the body runs down the line's middle, and a cut-out
takes away all that lies north of it. East has a west limit on 178°E, on
its border line. West has no west limit: its west side is a frame line
too, which is new. Neither sheet has an inset or a map panel inside its
body. Boxes of text that are printed in the sea stay, as on the earlier
sheets. No stretch is named by hand on either sheet.

Three border lines were looked for at 80 points: West's south line and
East's south and west lines. On them 61, 62 and 65 points count, and the
line's middle lies 0.21, 0.23 and 0.56 of a pixel from the value at the
median. At single points it lies up to 2.70, 0.94 and 1.67 pixels off, and
the rule looks no farther than three. The limits are the round values 51°N
and 178°E.

The sheets had two cases that the earlier groups did not have. The owner
decided how each is taken on 2026-12-16:

- **A frame line on a west side.** The rule for a frame line is worded
  for any side, but the scripts looked for one along the north or the
  south only. West's west side is a black line on columns 1555 and 1556 of
  the file. It is dark on both
  columns on all 5,594 rows from row 143 to row 5736, and it does not
  slant: the fit is column 1556.00 at row 200 and at row 5699, and of the
  5,500 rows between, 5,427 have the line's middle within three quarters
  of a pixel of it. It is no meridian. It lies on 169°09'E at its north
  end and on 169°21'E at its south end. At the top it joins the north
  frame line, and at the bottom it ends at row 5736, where the border line
  on 51°N begins. West of it lies the legend column, columns 0 to 1554,
  with the legend, the FAA's seal, a small index map in a black box, a
  navy panel and the codes. The body runs down the line's middle, as it
  does along the north: column 1556.0. A cut-out takes away all that lies
  west of it, and there is no west limit. The scripts got an option for
  such a line, which looks for it in columns 1540 to 1569 and in rows 200
  to 5699. The cut-out has 31 corners, 23 of them along the cut.
- **A chart across the 180° meridian.** East's body runs from 178°E,
  through the meridian, to 172°21'W. Its north frame line crosses the
  meridian whole, at column 4478 of the file, with no break. The chart
  list gives East's longitudes as they are on the sheet, those east of the
  meridian as west longitudes, negative. The sheet's corners are written
  so, and the north cut-out has two corners side by side, at 179.97181°E
  and at 179.84020°W, one on each side of the meridian. The program places
  each longitude of a boundary on the chart's side of the meridian: on the
  copy of the web map that lies nearest the middle of the chart's box,
  with the web map taken twice side by side. The west limit is 178, an
  east longitude. The scripts keep such a sheet's longitudes as more than
  180 while they work, and write the true ones. The places are true
  longitudes too. [comparison.md](comparison.md) tells how the comparison
  with GDAL takes such a chart.

Three more things fell under rules that were already accepted:

- **Frame lines that stop short of the edge.** West's north frame line
  ends on column 16529, 13 columns before the file's last column. East's
  ends on column 16519, 21 columns before the last. Beyond the end of the
  line there is chart to the edge, and no line. On West the tint there
  begins on row 143, a row above the line's middle, and on columns 16541
  and 16542 a stripe of tint-colored pixels two pixels wide reaches up
  from row 133. What the stripe is was not made out. On East the line's
  three rows, 207 to 209, are paper there, and the tint begins on row 210.
  The cut follows the fitted line on past its last point, as on Miami, so
  it runs level at the line's middle to the edge: on row 144.0 on West and
  on row 208.5 on East. On West that takes away 32 tint pixels, the one
  row above row 144 and the stripe, and keeps no paper. On East it takes
  away 1 pixel that is not paper and keeps 40 pixels of paper.
- **West's east side, measured.** The chart is printed to the last
  column, with no line. Blank paper 1 or 2 pixels deep lies before the
  tint on 124 of 5,508 lines, which is 2.25 percent. One line in fifty is
  110 lines. So the side is measured by rules 1 to 4. The depth is 1 on
  rows 3069 to 3091, 3247 to 3251 and 3276 to 3277, and 2 on rows 3092 to
  3161 and 3252 to 3275. The cut runs three pixels inside the tint's edge,
  which is 4 or 5 pixels from the file's edge on those lines, and takes
  away 306 tint pixels: the green land of an island that is printed to the
  edge between rows 3063 and 3277. A count of the lines that begin with
  paper at the edge, before rule 4 smooths the depths, gives 160 lines,
  which is 2.90 percent, and is over the limit too. East's east side has
  blank paper on 27 of 5,519 lines, which is 0.49 percent, up to 9 pixels
  deep. Rule 4 leaves no depth on it, and it is left as it is.
- **The two sheets overlap.** East's border line on 178°E lies inside
  West's file, which reaches 178°39'E on the north frame line and
  178°25'E on 51°N. So the two charts show the same ground over a strip
  that is 1,020 pixels wide on West's file at the north and 680 at 51°N,
  and 1,021 and 680 on East's. Neither has a line there: West is cut by the
  file's edge and East by its border line. The two north frame lines do not
  lie on the same latitude in the strip, and at its north-east end East's
  lies about 3 minutes of latitude farther north, which is about 130
  pixels. Each chart keeps all it has, and nothing is cut from either for
  the other. They are two files of tiles, and a map decides which lies on
  top. `vigeo tile` refuses to merge East, which crosses the meridian,
  with another chart.

The numbers in these rules that are new, such as the columns and rows in
which the west frame line is looked for, are of the same kind of choice as
those above. The owner did not choose them.

The two charts:

- **Western Aleutian Islands West sectional.** A south limit on 51°N and
  no west limit. Two cut-outs: one of 86 corners, 71 of them along the
  cut, takes away what lies north of the frame line and the blank paper
  on the east side, and one of 31 corners takes away the legend column.
- **Western Aleutian Islands East sectional.** Limits on 178°E and 51°N.
  One cut-out of 65 corners, 53 of them along the cut, takes away what
  lies north of the frame line. Its corners east of the meridian are
  written with west longitudes.

The three searches that the fourth group's section tells, for stretches
where the cut takes away print or ground, or steps out or in by 10 pixels
or more, list nothing on either sheet. Along the north frame lines the
depth is 0, and on West's east side it is 1 or 2, so no line has 8 pixels
that are not paper cut away.

The places for the boundary check are taken by the same scripts. The two
sheets have 22 of them, 12 that must be gone and 10 that must be there, in
`crates/cli/tests/reference/places.txt`. Each sheet has six that must be
gone. West's are the legend, the legend column west of its west frame line,
the tables below the chart and above it, and the margins south of the
border line and north of the frame line. East has no legend: the legend is
on the West sheet. East's are the column of notes west of its border line,
the tables below the chart and above it, and the margins west of the
border line, south of it and north of the frame line. The places next to a
line are three chart pixels from it. Each sheet has five that must be
there: the chart just inside each line, the chart's third column from the
east edge, and the middle of the body.

The sides along a cut stray from a straight line on the sheet by 0.103 and
0.011 of a pixel on West's two cut-outs and by 0.106 on East's. The first
four groups gave less than 0.09, and the fifth 0.021 to 0.228.

### The terminal area charts

The FAA's 30 terminal area zip files hold 34 terminal area charts: four of
the zip files hold two each. The Baltimore-Washington chart is one of the
34, and has had its boundary since the sample set. The other 33 are measured
on edition 7, dated 12/24/2026, in five groups. The owner accepted the five
groups on 2026-12-23, with what they added to how a sheet is measured. The
flyway charts that come in the same zip files are not tiled.

**The body is the black frame.** A first look at all 34 sheets found a black
frame on all four sides of every one. The body runs down the middle of the
frame's line, as on the Baltimore-Washington chart. Each side is a straight
line on the sheet, but for Seattle's south side, which is a curve. A side
may slant in the file: Philadelphia's south side slants by 9.09 pixels from
end to end, Anchorage's east side by 19.28, Cincinnati's north side by
31.21, and the east and west sides of Colorado Springs by 85.65 and 85.33.
Three sides follow a line of longitude or latitude, and no other does: see
"The fourth group".

**How a frame is measured.** The sheet is read across each side at a
station every 25 pixels, from 40 pixels inside one corner to 40 pixels
inside the other.

- A pixel belongs to the line when its red, green and blue are all 110 or
  less. A station counts when it shows one run of such pixels, at most 4
  pixels wide, and its place is the run's middle. A station with no run,
  with more than one, or with a wider run is passed over: print crosses the
  line there, or stands on it.
- The look starts near the middle of a side, within 12 pixels of a rough
  place for it, and goes both ways, each time within 8 pixels of where the
  line was last found. A straight line is fitted to what was found, and
  every station is then read again within 8 pixels of that line.
- The fit is by least squares. A station more than a pixel from the line is
  dropped and the fit is made again, until none is dropped.
- The corners are where the lines of neighboring sides meet.
- A side is taken when at least half of its stations are used, each fifth
  of its length has stations, the stations of no fifth lie more than half a
  pixel from the line at the mean, and the root mean square of all
  distances is half a pixel or less.
- The body is the four corners, with each side in equal pieces of 500
  pixels at most: see "Long sides in pieces".

The look is no wider than 12 and 8 pixels for a reason. Under each frame
the scale bars hang in boxes, and the boxes' lines lie 30 and 60 pixels
below the frame's south side. With a look 30 pixels wide the measuring took
such a line for the frame on the Baltimore-Washington sheet.

The numbers in these rules are Claude's choice.

**Held against the accepted chart.** The Baltimore-Washington chart was
measured in this way too, on its file of edition 7. Its `sheet` line came
out as the chart list has it, to the last digit. The 76 corners of its
accepted body lie at most 0.392 of a pixel from the measured lines, and
0.100 at the mean.

**A second check.** Another program, written apart from the measuring,
reads every column of the north and south sides and every row of the east
and west sides, but for 40 pixels at each corner. At each it takes the run
of dark pixels nearest the measured line, within 10 pixels, and counts the
places where that run is at most 6 pixels wide and its middle lies within
three quarters of a pixel of the measured line. It does that twice, with a
pixel counted as dark at 110 or less and at 90 or less. It also turns the
body's corners, the sheet's corners and the places into longitudes and
latitudes with its own call of GDAL, and holds them against the measured
lines. And it holds the body as the program applies it, with sides that are
straight on the web map, against the lines measured on the sheet.

**Two readings of a line.** Along one edge of the black of a frame's line
there may be a row of pixels that are dark at 110 or less and not at 90 or
less. At the outer edge they are gray, most of them (104, 104, 104). At
the inner edge they are a dark shade of the chart's ground, such as
(88, 104, 88). The measuring counts a pixel as dark at 110 or less, so it
takes the row as part of the line, and the body runs down the middle of
the black and the row together. A reading at 90 or less leaves the row
out, and puts the line's middle half a pixel away where the row is. The
boundary uses the reading at 110, the one that the accepted
Baltimore-Washington boundary was held against.

The table has every side on which the median of the second check's
distances moves by a quarter of a pixel or more from one reading to the
other, or the share within three quarters of a pixel falls by 0.05 or
more: 17 of the 136 sides. The row is at the outer edge on ten of them. It
is at the inner edge on seven: Detroit's north side, Kansas City's east
side, the north and west sides of Dallas-Ft Worth, Houston's north side,
Orlando's west side and Las Vegas's west side. Four of the ten have such
pixels at the inner edge as well, at a part of their places: Detroit's
south side at 3,709 of 7,152, San Francisco's west side at 1,547 of 6,076,
its north side at 1,334 of 7,195, and Memphis's south side at 904 of 7,229.
On six sides the share falls below 0.83 at 90. On the other eleven it is
0.925 or more: half a pixel is within three quarters. The quarter and the
0.05 are Claude's choice.

| Side | Columns or rows | The median moves by | Within three quarters, at 110 | At 90 |
|---|---|---|---|---|
| Detroit, north | 7,265 | 0.36 | 6,807 (0.937) | 5,630 (0.775) |
| Detroit, south | 7,267 | 0.18 | 7,004 (0.964) | 6,017 (0.828) |
| Kansas City, north | 7,322 | 0.50 | 7,276 (0.994) | 7,138 (0.975) |
| Kansas City, east | 6,497 | 0.50 | 6,388 (0.983) | 6,402 (0.985) |
| Minneapolis-St Paul, west | 5,304 | 0.50 | 5,062 (0.954) | 5,152 (0.971) |
| Memphis, north | 7,364 | 0.49 | 7,272 (0.988) | 5,733 (0.779) |
| Memphis, south | 7,365 | 0.47 | 7,203 (0.978) | 5,920 (0.804) |
| Dallas-Ft Worth, north | 10,200 | 0.40 | 10,014 (0.982) | 9,666 (0.948) |
| Dallas-Ft Worth, west | 8,391 | 0.47 | 8,325 (0.992) | 8,328 (0.992) |
| Houston, north | 7,364 | 0.50 | 7,312 (0.993) | 7,320 (0.994) |
| Orlando, west | 7,091 | 0.49 | 6,859 (0.967) | 6,868 (0.969) |
| Salt Lake City, east | 6,676 | 0.45 | 6,344 (0.950) | 5,165 (0.774) |
| Las Vegas, west | 5,309 | 0.50 | 5,274 (0.993) | 5,284 (0.995) |
| San Diego, south | 7,338 | 0.48 | 6,918 (0.943) | 6,965 (0.949) |
| San Francisco, north | 7,299 | 0.45 | 7,148 (0.979) | 6,751 (0.925) |
| San Francisco, west | 6,080 | 0.37 | 6,070 (0.998) | 6,074 (0.999) |
| Portland, west | 4,210 | 0.49 | 4,158 (0.988) | 3,444 (0.818) |

**Stretches off the middle.** A frame's line is not everywhere as straight
as the line fitted to it. In places it steps by a pixel more than its slant
asks for, and the fitted line does not follow such a step. A third look
takes each side in stretches of 250 columns or rows and notes, for each,
the median distance of the line's middle from the fitted line. Where that
is six tenths of a pixel or more, the stretch is in the table below, with
the number of its places at which the cut is inside the line's black, and
at which it is within three quarters of a pixel of the line's middle.
Stretches next to each other that lie to the same side are one. The table
has all five groups. Seattle's south side is not in this look: it is a
curve, and the second check holds it against its own pieces. The six
tenths and the 250 are Claude's choice.

| Chart and side | Stretch | From the line's middle, at the median | Places that show the line | With the cut inside the line's black | Within three quarters of a pixel of the middle |
|---|---|---|---|---|---|
| Boston, south | columns 9652 to 10401 | 0.75 | 743 of 750 | 741 | 422 |
| Charlotte, west | rows 5307 to 5806 | 0.77 | 495 of 500 | 495 | 221 |
| Philadelphia, south | columns 4020 to 4269 | 0.62 | 250 of 250 | 250 | 209 |
| Philadelphia, west | rows 2177 to 2426 | 0.68 | 248 of 250 | 228 | 244 |
| Philadelphia, west | rows 2427 to 2676 | 0.64 | 248 of 250 | 55 | 234 |
| Cincinnati, west | rows 355 to 604 | 0.64 | 249 of 250 | 249 | 248 |
| Cincinnati, west | rows 2855 to 3354 | 0.73 | 439 of 500 | 439 | 244 |
| Detroit, north | columns 4619 to 4868 | 0.61 | 250 of 250 | 250 | 243 |
| Detroit, west | rows 1367 to 1866 | 0.81 | 477 of 500 | 477 | 93 |
| Dallas-Ft Worth, north | columns 1645 to 2394 | 0.71 | 748 of 750 | 748 | 745 |
| Dallas-Ft Worth, east | rows 7914 to 8556 | 0.74 | 637 of 643 | 636 | 501 |
| Colorado Springs, north | columns 3227 to 3476 | 1.00 | 238 of 250 | 51 | 34 |
| Colorado Springs, east | rows 2346 to 2595 | 0.66 | 250 of 250 | 250 | 144 |
| Anchorage, east | rows 5385 to 5867 | 0.81 | 483 of 483 | 368 | 194 |

On two more stretches print lies against the line, and the look reads
the two as one: a dark band of the chart under the line on Pittsburgh's
north side, from column 7158 to column 7407, and the dark blue banner of
the margin on Tampa's west side, from row 3272 to row 3521. A picture of
each shows the print. On Philadelphia's west side, from row 2427 to row
2676, the line is one pixel wide at 180 rows, in column 1731, and the cut
runs beside its black there, on the chart's side, 0.10 to 0.22 of a pixel
from it. On Colorado Springs's north side, from column 10727 to column
11226, the line itself is three to five pixels wide, where it is one or
two along the rest, and the cut is inside its black at all 489 columns
that show it.

The look reads a pixel as dark at 110 or less, as the measuring does. Read
at 90 or less, four of the fourteen stretches lie less than six tenths off
at the median: Cincinnati's west side from row 2855 (0.28), Detroit's
north side (0.12), the north side of Dallas-Ft Worth (0.21) and Colorado
Springs's east side (0.43). There the row at the line's edge, of "Two
readings of a line", makes a part of the stretch. The other ten are the
same at both readings, within 0.08 of a pixel. A look at 90 over every
side was not made.

The frames are left as the fitted lines. A side is one straight line, and
the measuring lets a station lie up to a pixel from it: no stretch of the
table lies farther off than that at the median. The one that lies a whole
pixel off is on Colorado Springs's north side. That is Claude's choice.

**A wrong line.** The first rough look took a line of the scale bars for
the south side of two frames, Miami's and Anchorage's, which the measuring
then found. Three tests guard against that, for every chart and side. The
place three and a half pixels inside a side must be on chart, and the one
outside on paper. The lines of two sides must meet at a corner, and what
lies beyond the corner is looked at. And every other long dark line within
60 pixels of a side is looked at. On the charts of the first two groups the
only such lines are those of the scale bars, 30 and 60 pixels outside the
south side, and, on Philadelphia and Pittsburgh, the inner line of the row
of minute marks that is printed along the north side, 14 to 17 pixels
inside the frame's line. That row is chart, and stays. On five charts the
frame's west line goes on below the south-west corner, down to the first
line of the scale bars: Baltimore-Washington, Boston, Detroit, Cincinnati
and Kansas City. It is the west edge of the first box of the scale bars
there. A picture of each of the five corners shows the chart ending at
the measured south side, with that box under it. On Anchorage and
Fairbanks the west line goes on in the same way, over all 60 pixels that
the test looks at. The third group has two more lines within 60 pixels of
a side, and both are chart. On Houston a black line with ticks runs 50
pixels inside the north side, along 0.31 of its length. On Miami the south
line of the Florida Keys inset runs 54 pixels inside the south side, along
0.46 of its length.
Miami's south line also goes on west of the south-west corner: a picture
shows the top line of the first box of the scale bars there, which begins
west of the frame. In the fourth group the west line goes on below the
south-west corner on Denver, Los Angeles and Portland, over 30 or 31
pixels, as the edge of the scale bars' first box. Below the south-east
corner of Las Vegas a letter of the sheet's title stands in the east
line's column, and a picture shows the corner as a clean one. The lines
of the chart that run near a side of Denver's frame are under "The fourth
group".

**The places.** Each chart has five places that must be gone and five or
six that must be there. Gone: three and a half pixels outside the middle of
the frame's line at the middle of each side, and a place halfway between
the sheet's west edge and the frame, named for what is printed there. Kept:
three and a half pixels inside the line at the middle of each side, the
middle of the body, and, on a chart that has the box, a place on the white
of the box with the key of ground tints.

**The key of ground tints.** 23 of the 34 charts print a white box with the
key of ground tints inside the frame. The other 11 have it in the margin.
The accepted Baltimore-Washington boundary keeps its box, and the owner
decided on 2026-12-22 that the boxes are kept on every terminal area chart.
So no chart has a cut-out for its box. When he decided, the survey said
that no box has a black line round it. That is not so for Charlotte's: it
has a thin black line along its north, east and south sides, and stands
against the frame on the west. The other four boxes of the first group and
Baltimore-Washington's have none. On 2026-12-23 he accepted the groups with
Charlotte's box kept.

#### The first group

Boston, New York, Philadelphia, Pittsburgh, Charlotte and Atlanta. Each
body is its frame and nothing else: no cut-out, no limit. New York has its
key of ground tints in the margin. The other five have the box inside the
frame, against the west side.

| Chart | Sheet, pixels | Corners of the body | Stations, used of all | Largest slant of a side | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|
| Boston | 12,478 by 8,969 | 70 | 1,258 of 1,376 | 0.40, south | 0.935, south |
| New York | 12,027 by 6,222 | 58 | 1,012 of 1,136 | 0.09, west | 0.957, north |
| Philadelphia | 10,203 by 8,515 | 48 | 773 of 930 | 9.09, south | 0.890, north |
| Pittsburgh | 9,554 by 6,136 | 46 | 720 of 888 | 0.27, north | 0.910, north |
| Charlotte | 9,019 by 7,544 | 58 | 1,025 of 1,130 | 4.16, west | 0.934, west |
| Atlanta | 9,035 by 7,641 | 58 | 1,024 of 1,136 | 0.20, east | 0.962, south |

The shares are those of the second check with a pixel dark at 110 or less.
With 90 the lowest of the group is 0.902, also for Philadelphia's north
side. No station that was used lies a pixel or more from its line. As the
program applies them, the six bodies and Baltimore-Washington's lie at most
0.108 of a pixel from the lines measured on the sheet. The second check's
own conversion gave the body's corners within 0.000005 of a degree of the
listed ones, which are rounded to five decimals, the sheet's corners within
0.0000005 and the places within 0.00000001.

Two stretches lie off the line's middle and on its black:

- **Boston, the south side, from column 9600 to the south-east corner.**
  The frame's line steps up by one pixel there, and the fitted line does
  not follow the step. Of the 883 columns, 876 show the line. The cut runs
  three quarters of a pixel below the line's middle at the median, inside
  the line's black at 874 of the 876, and within three quarters of a pixel
  of the middle at 503.
- **Philadelphia, the north side.** The line bends by up to 0.54 of a
  pixel to each side of a straight line along its length. From column 7240
  to 7600 the line is rows 630 and 631, with a dark row of chart under it
  at 77 columns, and the cut runs between row 630.34 and row 630.77. Of the
  361 columns, 325 show the line: the cut is inside the black at 288 of
  them, and within three quarters of a pixel of the middle at 204.

A later look over every side found more such stretches on this group's
charts. "Stretches off the middle", above, has Boston's, and four more: on
Charlotte's west side, on Philadelphia's south side and, twice, on
Philadelphia's west side. Philadelphia's north side is not in that table:
no stretch of 250 columns of it lies six tenths of a pixel off at the
median.

Each of the six was tiled from its file of edition 7 and compared with
GDAL: no pixel differs at zoom 12, none is a tie, the lower zooms are
within the thresholds, every place that must be gone is empty and every
place that must be there shows chart, and a boundary moved by one pixel is
noticed.

| Chart | Zooms | Tiles | Tile file | Memory at most | Positions, farthest from GDAL's, in chart pixels |
|---|---|---|---|---|---|
| Boston | 7 to 12 | 941 | 59,927,418 bytes | 162.5 MB | 1.136e-10 |
| New York | 7 to 12 | 647 | 52,541,161 bytes | 169.4 MB | 3.691e-10 |
| Philadelphia | 7 to 12 | 446 | 45,321,466 bytes | 175.9 MB | 3.494e-10 |
| Pittsburgh | 7 to 12 | 427 | 45,245,451 bytes | 166.4 MB | 2.347e-10 |
| Charlotte | 7 to 12 | 582 | 47,896,152 bytes | 163.3 MB | 1.634e-10 |
| Atlanta | 7 to 12 | 583 | 64,228,720 bytes | 171.9 MB | 1.515e-10 |

The tiles are 512 pixels, and the runs were made on 8 threads, on the Mac,
on 2026-12-22. A terminal area chart is at 1:250,000, twice a sectional's
scale, so its full detail is one zoom higher: 12 here. Charlotte's run left
out 15 tiles that came out empty.

Not checked: these six on GitHub's machines, and any edition but the
seventh. The lookup for them was run on saved answers only.

#### The second group

Cleveland, Detroit, Cincinnati, Chicago, St Louis, Kansas City,
Minneapolis-St Paul, Memphis and New Orleans. Each body is its frame and
nothing else: no cut-out, no limit. Detroit, Chicago and Minneapolis-St
Paul have their key of ground tints in the margin. The other six have the
box inside the frame: against the west side on Cincinnati, St Louis and
Memphis, against the east side on New Orleans, and free in the chart on
Cleveland and Kansas City. None of the six has a black line round it.

| Chart | Sheet, pixels | Corners of the body | Stations, used of all | Largest slant of a side | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|
| Cleveland | 9,605 by 6,234 | 46 | 781 of 890 | 1.37, east | 0.939, west |
| Detroit | 10,503 by 7,502 | 56 | 993 of 1,088 | 3.80, south | 0.925, west |
| Cincinnati | 9,019 by 8,784 | 64 | 1,154 of 1,248 | 31.21, north | 0.949, west |
| Chicago | 9,015 by 6,068 | 46 | 816 of 888 | 1.12, west | 0.939, west |
| St Louis | 9,141 by 6,329 | 46 | 827 of 892 | 7.60, south | 0.943, west |
| Kansas City | 11,054 by 7,662 | 58 | 1,022 of 1,104 | 0.02, south | 0.968, south |
| Minneapolis-St Paul | 10,696 by 6,151 | 46 | 828 of 890 | 1.53, south | 0.954, west |
| Memphis | 11,132 by 7,597 | 58 | 1,049 of 1,126 | 1.46, south | 0.951, west |
| New Orleans | 10,513 by 6,098 | 52 | 917 of 1,011 | 1.15, north | 0.935, west |

The shares are those of the second check with a pixel dark at 110 or less.
No station that was used lies a pixel or more from its line. As the program
applies them, the nine bodies lie at most 0.112 of a pixel from the lines
measured on the sheet. The second check's own conversion gave the body's
corners at most 0.0000050 of a degree from the listed ones, which are
rounded to five decimals, the sheet's corners at most 0.00000050 and the
places at most 0.00000001.

What the group's sheets showed:

- **A frame need not be a rectangle in the file.** Cincinnati's north side
  slants by 31.21 pixels from end to end and its south side by 3.03, the
  other way, so the frame is 34.24 pixels taller at its east end than at
  its west end. Each side is a straight line all the same: no station that
  was used lies more than 0.903 of a pixel from its line. The rough place
  of the north side was given by hand, row 300. The first rough place,
  row 313, lies 13.5 pixels from the line at the side's middle, which is
  more than the 12 pixels of the first look. The west side lies up to 0.63
  of a pixel from its fitted line at the mean of a tenth of its length,
  and the fitted line is on the line's black at 0.998 of the rows.
- **Two readings of a line.** On the north and south sides of Detroit and
  of Memphis the frame's line has a row of gray pixels at one edge of its
  black, most of them (104, 104, 104). The measuring counts a pixel as dark
  at 110 or less, so it takes the gray row as part of the line. A reading
  at 90 or less leaves the row out, and puts the line's middle half a pixel
  away where the row is. The boundary uses the reading at 110, the one that
  the accepted Baltimore-Washington boundary was held against. The table
  gives the columns whose line has its middle within three quarters of a
  pixel of the measured line, at both readings, and the share of columns at
  which the measured line is on the black as read at 90. At the rest it
  lies within half a pixel of that black, but for 1 column of Detroit's
  north side, 49 of its south side, most of them under the name Bono (see
  below), and 2 of Memphis's south side.

  | Side | Columns | Within three quarters, at 110 | At 90 | On the black, at 90 |
  |---|---|---|---|---|
  | Detroit, north | 7,265 | 6,807 (0.937) | 5,630 (0.775) | 0.870 |
  | Detroit, south | 7,267 | 7,004 (0.964) | 6,017 (0.828) | 0.960 |
  | Memphis, north | 7,364 | 7,272 (0.988) | 5,733 (0.779) | 1.000 |
  | Memphis, south | 7,365 | 7,203 (0.978) | 5,920 (0.804) | 0.987 |

  Kansas City's north and east sides and the west side of Minneapolis-St
  Paul have such a row too, and the share stays at 0.97 or more there:
  see "Two readings of a line", above.

- **Print over the line.** In places print lies over the frame's line, or
  its pale surround covers the line: a place name, a symbol, a boxed
  note, the banner of the west margin. The line cannot be read there. Of
  the 228,587 columns and rows that the second check read on the nine
  charts, 2,969 show print wider than a line, and at 438 more the nearest
  line lies more than half a pixel from the measured one. The measuring
  passes such a place over, and the cut runs straight through it, along
  the line fitted to the rest of the side. Where the print reaches past
  the frame, its part outside is left out, as with a label that hangs
  over a sectional's border line. Four such places, each looked at on a
  picture:
  - Detroit, the south side, columns 6942 to 7001: the name Bono is
    printed just above the line, and its pale surround covers the line.
  - Detroit, the south side, columns 8708 to 8739: a symbol printed in
    magenta lies across the line and reaches into the margin below it.
  - Memphis, the west side, rows 5105 to 5158: a symbol printed in magenta
    lies across the line and reaches into the margin west of it.
  - New Orleans, the west side, rows 591 to 680: a boxed note printed in
    magenta stands against the line from inside, and its pale surround
    covers the line.
- **Stretches off the middle.** The group has four, on Cincinnati's west
  side, twice, and on Detroit's north and west sides: see "Stretches off
  the middle", above.

Each of the nine was tiled from its file of edition 7 and compared with
GDAL: no pixel differs at zoom 12, none is a tie, the lower zooms are
within the thresholds, every place that must be gone is empty and every
place that must be there shows chart, and a boundary moved by one pixel is
noticed.

| Chart | Zooms | Tiles | Tile file | Memory at most | Positions, farthest from GDAL's, in chart pixels |
|---|---|---|---|---|---|
| Cleveland | 7 to 12 | 425 | 28,055,250 bytes | 153.9 MB | 3.033e-10 |
| Detroit | 7 to 12 | 622 | 40,562,859 bytes | 157.7 MB | 1.705e-10 |
| Cincinnati | 7 to 12 | 757 | 59,112,870 bytes | 170.6 MB | 1.025e-10 |
| Chicago | 7 to 12 | 442 | 26,663,792 bytes | 161.8 MB | 1.050e-10 |
| St Louis | 7 to 12 | 415 | 35,250,912 bytes | 167.1 MB | 1.481e-10 |
| Kansas City | 7 to 12 | 615 | 41,220,063 bytes | 168.1 MB | 3.029e-10 |
| Minneapolis-St Paul | 7 to 12 | 460 | 34,193,117 bytes | 154.2 MB | 2.214e-10 |
| Memphis | 7 to 12 | 536 | 31,851,752 bytes | 153.9 MB | 3.232e-10 |
| New Orleans | 7 to 12 | 366 | 31,921,453 bytes | 164.8 MB | 2.319e-10 |

The tiles are 512 pixels, and the runs were made on 8 threads, on the Mac,
on 2026-12-22. Three runs left out tiles that came out empty: Cleveland's
3, Chicago's 7 and Memphis's 14.

Not checked: these nine on GitHub's machines, and any edition but the
seventh. The lookup for them was run on saved answers only.

#### The third group

Dallas-Ft Worth, Houston, Tampa, Orlando and Miami. Each body is its
frame. Miami has a cut-out besides, for its Florida Keys inset. Houston has
its key of ground tints in the margin. The other four have the box inside
the frame: against the west side on Miami, and free in the chart on
Dallas-Ft Worth, Tampa and Orlando. None of the four has a black line round
it.

| Chart | Sheet, pixels | Corners of the body | Stations, used of all | Largest slant of a side | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|
| Dallas-Ft Worth | 12,011 by 8,738 | 76 | 1,354 of 1,486 | 1.35, south | 0.964, east |
| Houston | 9,067 by 8,140 | 60 | 1,108 of 1,180 | 0.03, west | 0.986, west |
| Tampa | 8,995 by 7,747 | 52 | 929 of 1,012 | 0.02, north | 0.966, west |
| Orlando | 11,839 by 7,806 | 66 | 1,177 of 1,258 | 0.89, south | 0.967, west |
| Miami | 10,552 by 8,984 | 72 | 1,362 of 1,402 | 1.51, east | 0.989, north |

The shares are those of the second check with a pixel dark at 110 or less.
With 90 the lowest of the group is 0.948, for Dallas-Ft Worth's north side.
No station that was used lies a pixel or more from its line: the most is
0.996, on Miami. As the program applies them, the five bodies lie at most
0.096 of a pixel from the lines measured on the sheet. The second check's
own conversion gave the body's corners at most 0.0000050 of a degree from
the listed ones, which are rounded to five decimals, the sheet's corners at
most 0.00000047 and the places at most 0.00000001.

What the group's sheets showed:

- **Miami's inset.** The Florida Keys inset is a map at another scale,
  printed inside the frame in its south-east part, with a black line round
  it. The line has six corners, since the inset's lower-left part is less
  tall than the rest. The cut-out runs six pixels outside the line, as
  round a sectional's inset. On four of the six sides the line's outer
  edge is in one column or row along the whole side. On the north and
  south sides it steps by one pixel, at column 8395 and at column 9082. So
  a straight line was fitted to the outer edge on each of those two sides,
  as for a panel that lies turned, at every column that shows the line
  with no print on it: 2,886 columns of the north side and 3,659 of the
  south side, after 28 and 3 that lay more than a pixel and a half off
  were dropped. The fitted lines slant by 1.37 and 1.31 pixels over the
  side. A first measuring had run the cut-out level on those two sides,
  five pixels outside the line along 1,099 columns of the north side and
  1,316 of the south side. A check of every pixel of the cut-out's sides
  found that, and the two sides were measured again. As it is now, that
  check finds the line 5.5 to 7 pixels inside the cut-out at 0.983 of the
  north side's places and 0.990 of the south side's, and at 0.984 or more
  on the east and west sides and the west side of the upper part. Along
  the north side of the lower-left part the line is black for 62 columns
  at the west end and printed in blue for the rest, and the cut runs
  straight on at the row of the black stretch. The inset's line lies 59
  columns inside the frame's east line and 54 rows inside its south line.
  The strips of chart between them are outside the cut-out, and are kept.
- **Print over the line.** Of the 158,584 columns and rows that the second
  check read on the five charts, 964 show print wider than a line, and at
  236 more the nearest line lies more than half a pixel from the measured
  one. The cut runs straight through, as on the second group's charts.
  Four such places, each looked at on a picture:
  - Dallas-Ft Worth, the south side, columns 11214 to 11251: a ring with
    the letter R, printed in magenta, stands on the line from inside, and
    its pale surround covers the line.
  - Houston, the west side, rows 3305 to 3325: the pale surround of a
    symbol printed in blue lies over the line, and the line's black has a
    gap there.
  - Orlando, the west side, rows 900 to 949: a ring with the letter R,
    printed in magenta, lies across the line, most of it in the margin.
  - Orlando, the west side, rows 6739 to 6794: a large symbol printed in
    blue lies across the line and reaches into the margin.
  On Tampa's west side the dark blue banner of the margin lies against
  the line from outside. It is dark at 110 or less, so the checks read it
  with the line there.
- **Two readings of a line.** The north and west sides of Dallas-Ft
  Worth, Houston's north side and Orlando's west side have a row at the
  inner edge of the line that is dark at 110 or less and not at 90 or
  less: see "Two readings of a line", above.
- **Ground printed white.** On Orlando the ground round Disney World is
  printed white, inside a blue ring. It has the chart's roads, lakes and
  obstructions on it. It is chart, not a panel, and it is kept.

Each of the five was tiled from its file of edition 7 and compared with
GDAL: no pixel differs at zoom 12, none is a tie, the lower zooms are
within the thresholds, every place that must be gone is empty and every
place that must be there shows chart, and a boundary moved by one pixel is
noticed. For Miami that holds for the inset's cut-out too: the comparison
has 15 places in the inset that must be gone, and 6 round it that must be
there.

| Chart | Zooms | Tiles | Tile file | Memory at most | Positions, farthest from GDAL's, in chart pixels |
|---|---|---|---|---|---|
| Dallas-Ft Worth | 7 to 12 | 867 | 58,917,430 bytes | 167.6 MB | 3.051e-10 |
| Houston | 7 to 12 | 514 | 37,909,556 bytes | 165.1 MB | 2.901e-10 |
| Tampa | 7 to 12 | 371 | 24,786,980 bytes | 152.4 MB | 2.597e-10 |
| Orlando | 7 to 12 | 612 | 44,440,430 bytes | 171.2 MB | 2.560e-10 |
| Miami | 7 to 12 | 648 | 37,284,832 bytes | 165.5 MB | 2.615e-10 |

The tiles are 512 pixels, and the runs were made on 8 threads, on the Mac,
on 2026-12-22. Three runs left out tiles that came out empty: Dallas-Ft
Worth's 10, Tampa's 10 and Miami's 27.

Not checked: these five on GitHub's machines, and any edition but the
seventh. The lookup for them was run on saved answers only.

#### The fourth group

Denver, Colorado Springs, Salt Lake City, Las Vegas, Phoenix, Los Angeles,
San Diego, San Francisco, Seattle and Portland. Denver and Colorado Springs
come in one zip file, and so do Seattle and Portland. Each body is its
frame and nothing else: no cut-out, no limit. Six have their key of ground
tints inside the frame: against the west side on Denver, Colorado Springs,
Las Vegas, Phoenix and Portland, and free in the chart on Los Angeles.
None of the six has a black line round it. Salt Lake City, San Diego, San
Francisco and Seattle have the key in the margin.

| Chart | Sheet, pixels | Corners of the body | Stations, used of all | Largest slant of a side | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|
| Denver | 9,027 by 8,704 | 58 | 957 of 1,131 | 3.24, east | 0.971, west |
| Colorado Springs | 11,710 by 8,603 | 66 | 1,106 of 1,261 | 85.65, east | 0.904, north |
| Salt Lake City | 10,489 by 7,619 | 58 | 1,039 of 1,120 | 1.32, east | 0.950, east |
| Las Vegas | 10,565 by 6,251 | 52 | 955 of 1,008 | 0.30, east | 0.982, south |
| Phoenix | 10,518 by 7,548 | 58 | 1,055 of 1,124 | 0.10, west | 0.982, south |
| Los Angeles | 16,501 by 6,040 | 66 | 1,207 of 1,266 | 0.55, west | 0.982, north |
| San Diego | 12,103 by 6,175 | 54 | 963 of 1,045 | 4.59, north | 0.943, south |
| San Francisco | 10,493 by 7,265 | 56 | 982 of 1,069 | 1.12, east | 0.966, east |
| Seattle | 9,306 by 7,708 | 52 | 955 of 1,012 | 0.02, north | 0.941, south |
| Portland | 6,056 by 7,626 | 36 | 619 of 659 | 1.55, west | 0.983, south |

The shares are those of the second check with a pixel dark at 110 or less.
Seattle's slant is that of its three straight sides: the straight line
between the ends of its south side, which is a curve, slants by 6.52
pixels. No station that was used lies a pixel or more from its line: the
most is 0.998, on Colorado Springs. As the program applies them, the ten
bodies lie at most 0.117 of a pixel from the lines measured on the sheet,
and Seattle's south side at most 0.023 from its curve. The second check's
own conversion gave the body's corners at most 0.0000050 of a degree from
the listed ones, which are rounded to five decimals, the sheet's corners
at most 0.00000049 and the places at most 0.00000001.

What the group's sheets showed:

- **Seattle's south side is a curve.** The frame's south line follows the
  parallel of 46°45'N, about one pixel north of it: at the 13 corners of
  the body along it, the latitude is 46.75020 to 46.75023. On the sheet
  that is a curve. At its middle it lies 13.17 pixels below the straight
  line between its ends. The other three sides are straight. The body
  follows the line, as the rule has it, and this is new in how a sheet is
  measured:
  - The south side is read at a station every 25 pixels, as every side is.
    Each station is looked for within 8 pixels of where a line through the
    last stations found puts it, and then again within 8 pixels of the
    fitted curve.
  - The curve is a parabola, fitted by least squares: a row for each
    column, with a term for the column and one for its square. A station
    more than a pixel from the curve is dropped and the fit is made again,
    until none is dropped. Of the 233 stations, 210 are used. None lies
    more than 0.560 of a pixel from the curve, and the root mean square is
    0.258. A curve with one term more lies at most 0.024 of a pixel from
    the parabola between the corners, so the parabola is enough.
  - The south corners are where the east and west sides' lines cross the
    curve.
  - The body's south side is in 12 pieces of 500 pixels at most, with
    their corners on the curve. A piece is straight on the sheet, and
    lies at most 0.092 of a pixel from the curve.
  - The second check holds every column of the side against those pieces:
    the line's middle is within three quarters of a pixel at 5,492 of the
    5,838 columns.
  - The line is broken at 20 columns, in two places: five columns between
    column 2905 and column 2926, and 15 from column 3526 to column 3540.
    Print of the chart with a white edge round it lies over the line
    there, as two pictures show, and the curve runs across.
- **Colorado Springs's frame runs along two meridians.** Its east and west
  sides slant by 85.65 and 85.33 pixels in the file, away from each other:
  the frame is 8,242.87 pixels wide along its north side and 8,413.86
  along its south side. The west side lies on the meridian of 105°31'W:
  at each of the body's 17 corners along it, its fitted line is within
  0.14 of a pixel of the meridian. The east side runs along a meridian
  too, 1.34 to 1.41 pixels west of 103°29'W at each of its 17 corners.
  The north and south sides are straight on the sheet, and their ends are
  within a pixel of the parallels of 39°16'N and 37°48'N. Those parallels
  bow south between the ends, by 23 pixels at the middle. So the body is
  the frame's four measured lines, as for every other chart, and not four
  limits at whole minutes: limits would cut about 22 pixels of chart away
  at the middle of the north side, and keep about as much margin below
  the middle of the south side.
- **Which sides follow a line of the graticule.** Three, on all 34
  charts: the east and west sides of Colorado Springs, along which the
  longitude changes by 0.00002 and 0.00006 of a degree, and Seattle's
  south side, along which the latitude changes by 0.00003. Along every
  other side the latitude, or for an east or west side the longitude,
  changes by 0.0014 of a degree or more.
- **Two readings of the line.** Six sides of the group are in the table
  under "Two readings of a line", above: Salt Lake City's east side, Las
  Vegas's west side, San Diego's south side, the north and west sides of
  San Francisco, and Portland's west side. On two of them the share
  within three quarters of a pixel falls far at 90: on Salt Lake City's
  east side, where the row is (101, 101, 88) on most rows, and on
  Portland's west side, where it is (104, 104, 104).
- **Lines of the chart near a side.** On Denver two lines of the printed
  graticule run near the frame, each a thin black line with tick marks.
  The parallel of 39°15'N runs inside the south side along its whole
  length: worked out from the body's corners, it lies about 8 pixels from
  the frame's line near column 4500, 19 at the west corner and 36 at the
  east corner, where its label is printed. The meridian of 103°45'W runs
  inside the east side, about 20 pixels from the frame's line at the
  south-east corner and 106 at the north-east corner. Pictures at three
  places of the south side and one of the east side show each line where
  that arithmetic puts it. The frame is the outer line on both sides:
  chart is printed between the two lines, and paper lies outside.
- **A strip and a band without tint.** On Las Vegas the chart's tints are
  missing along two lines inside the body: the ground there is white, and so
  is a lake that the strip crosses, with the chart's contour lines, symbols
  and print running across. A strip runs down the sheet from row 1037 to row
  5977, nine rows from the frame's south side. Its west end is at column
  9347 at the top and at column 9457 at the bottom, and it is 36 or 37
  columns wide at 1,148 of the 1,749 rows on which a count finds a white run
  of 30 to 45 columns. A band runs east from the strip's top end to column
  10470, ten columns from the frame's east side. It lies above the strip's
  first row: its top is at row 1003 in the west and at row 976 in the east,
  and a count finds a white run of 30 to 45 rows at 201 of its 1,088
  columns: lines and print break the white on the others. The two are the
  west and north edges of a block of about 1,130 columns by 4,980 rows, the
  south-east part of the body. Pictures at four places of the strip and two
  of the band show them. What they come from is not known. They are chart,
  and they are kept.
- **Print over the line.** Of the 267,728 columns and rows that the second
  check read on the ten charts, 2,674 show print wider than a line, and at
  247 more the nearest line lies more than half a pixel from the measured
  one. The cut runs straight through, as on the other groups' charts.
- **Stretches off the middle.** The group has two, both on Colorado
  Springs: see "Stretches off the middle", above. At the west end of its
  north side, from column 3227 to column 3476, the line is one row higher
  than along the rest, and the cut runs beside its black, on the chart's
  side, at 187 of the 238 columns that show the line.

Each of the ten was tiled from its file of edition 7 and compared with
GDAL: no pixel differs at zoom 12, none is a tie, the lower zooms are
within the thresholds, every place that must be gone is empty and every
place that must be there shows chart, and a boundary moved by one pixel is
noticed.

| Chart | Zooms | Tiles | Tile file | Memory at most | Positions, farthest from GDAL's, in chart pixels |
|---|---|---|---|---|---|
| Denver | 7 to 12 | 610 | 53,424,077 bytes | 168.4 MB | 3.042e-10 |
| Colorado Springs | 7 to 12 | 748 | 61,910,067 bytes | 171.6 MB | 1.737e-10 |
| Salt Lake City | 7 to 12 | 636 | 61,119,496 bytes | 166.6 MB | 1.235e-9 |
| Las Vegas | 7 to 12 | 455 | 49,696,456 bytes | 169.7 MB | 1.226e-9 |
| Phoenix | 7 to 12 | 539 | 44,100,901 bytes | 167.3 MB | 2.420e-10 |
| Los Angeles | 7 to 12 | 626 | 56,686,012 bytes | 160.7 MB | 3.047e-10 |
| San Diego | 7 to 12 | 463 | 42,990,846 bytes | 168.1 MB | 1.405e-9 |
| San Francisco | 7 to 12 | 543 | 51,733,557 bytes | 156.5 MB | 1.033e-10 |
| Seattle | 7 to 12 | 646 | 61,208,541 bytes | 171.0 MB | 1.156e-9 |
| Portland | 8 to 12 | 290 | 21,172,105 bytes | 150.1 MB | 1.147e-9 |

The tiles are 512 pixels, and the runs were made on 8 threads, on the Mac,
on 2026-12-22. Two runs left out tiles that came out empty: Los Angeles's
3 and San Francisco's 10. Portland's zooms end at 8, where the other
nine's end at 7.

Not checked: these ten on GitHub's machines, and any edition but the
seventh. The lookup for them was run on saved answers only.

#### The fifth group

Anchorage and Fairbanks, which come in one zip file, and Puerto Rico-VI.
Puerto Rico-VI has four cut-outs, and its part is at the end of this one.
The bodies of Anchorage and Fairbanks are each its frame and nothing
else: no cut-out, no limit. Both have their key of ground tints in the
margin.

| Chart | Sheet, pixels | Corners of the body | Stations, used of all | Largest slant of a side | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|
| Anchorage | 13,546 by 6,067 | 60 | 1,074 of 1,163 | 19.28, east | 0.939, east |
| Fairbanks | 11,259 by 6,092 | 58 | 1,000 of 1,090 | 3.07, north | 0.978, west |

The shares are those of the second check with a pixel dark at 110 or less.
With 90 the lowest of the two is 0.951, also for Anchorage's east side. No
station that was used lies a pixel or more from its line: the most is
0.983, on Fairbanks. As the program applies them, the two bodies lie at
most 0.219 of a pixel from the lines measured on the sheet, on Fairbanks's
north side. That is twice what the charts farther south have, and what it
comes from was not looked into. The second check's own conversion gave the
body's corners at most 0.0000050 of a degree from the listed ones, the
sheet's corners at most 0.00000048 and the places at most 0.00000002.

What the two sheets showed:

- **Full detail is zoom 11**, not 12 as for the other terminal area
  charts. So far north a pixel of the web map covers less ground, and
  zoom 11 is as fine as the chart everywhere on both sheets.
- **Anchorage's frame is not a rectangle in the file.** Its east side
  slants by 19.28 pixels from end to end and its west side by 4.69, the
  same way. So the frame is 8,888.23 pixels wide along its north side and
  8,902.81 along its south side. Each side is a straight line all the
  same. Fairbanks's north side slants by 3.07 pixels, its east side by
  1.75 and its west side by 2.22.
- **A step in Anchorage's east line.** The line's middle is at column
  12057.0 from row 5059 to row 5270, and at column 12059.0 from row 5339
  to row 5612: two pixels on, where the side's slant asks for one. From
  row 5385 to the south-east corner the fitted line runs 0.81 of a pixel
  from the line's middle at the median, on the chart's side: see
  "Stretches off the middle". At 115 of those 483 rows the cut lies
  beside the line's black, at most 0.29 of a pixel from it.
- **The west line goes on below the south-west corner** on both sheets,
  as the west edge of the boxes of the scale bars: over all 60 pixels that
  the test looks at. A picture of each corner shows the chart ending at
  the measured south side, with the boxes under it.
- **Print over the line.** Of the 56,340 columns and rows that the second
  check read on the two charts, 350 show print wider than a line, and at
  70 more the nearest line lies more than half a pixel from the measured
  one. Two such places, each looked at on a picture: on Anchorage's north
  side, columns 9794 to 9844, and on Fairbanks's north side, columns 4262
  to 4312, a ring with the letter R, printed in magenta, lies across the
  line, half of it in the margin.

Each of the two was tiled from its file of edition 7 and compared with
GDAL: no pixel differs at zoom 11, none is a tie, the lower zooms are
within the thresholds, every place that must be gone is empty and every
place that must be there shows chart, and a boundary moved by one pixel is
noticed.

| Chart | Zooms | Tiles | Tile file | Memory at most | Positions, farthest from GDAL's, in chart pixels |
|---|---|---|---|---|---|
| Anchorage | 6 to 11 | 423 | 51,198,985 bytes | 193.7 MB | 2.301e-10 |
| Fairbanks | 6 to 11 | 459 | 43,533,658 bytes | 164.3 MB | 1.834e-10 |

The tiles are 512 pixels, and the runs were made on 8 threads, on the Mac,
on 2026-12-22. Both runs left out tiles that came out empty: Anchorage's 2
and Fairbanks's 29.

Not checked: these two on GitHub's machines, and any edition but the
seventh. The lookup for them was run on saved answers only.

**Puerto Rico-VI** is the group's third chart. Its frame is measured as
the others are, and each side is a straight line on the sheet: no side
slants by more than 0.01 of a pixel.

| Chart | Sheet, pixels | Corners of the body | Stations, used of all | Largest slant of a side | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|
| Puerto Rico-VI | 17,871 by 6,195 | 90 | 1,713 of 1,766 | 0.01, east | 0.971, west |

With 90 the lowest share is 0.973. As the program applies it, the body
lies at most 0.046 of a pixel from the lines measured on the sheet.
The key of ground tints is inside the frame, 137 pixels from the west side
and with no black line round it, and it is kept.

Four parts inside the frame are not the chart, and each is a cut-out:

- **The Isla Mona inset**, a map of the island with a black line round it,
  in the west part of the frame. The cut-out runs six pixels outside the
  line, as round a sectional's inset.
- **Three route diagrams**, in the north-east part of the frame: the sheet
  names them LOW OFFSHORE ROUTES, KEMMO ROUTE and SUNNY & ECCHO ROUTES.
  Each has a black line round it and a white text panel beside it or
  below it, and the panel has no black line. The owner decided on
  2026-12-22 that each diagram is cut out with its text panel as one
  piece, and that the strip of chart between the two goes with it.

How a piece of a diagram and its panel is measured:

- Along the diagram's black line the cut runs six pixels outside the line.
  Each side of the line is a straight line fitted to its outer edge, as
  for a panel that lies turned.
- Along the edge of the panel's white the cut runs six pixels outside the
  white. The six there is Claude's choice.
- The cut-out is two parts joined. One is the diagram with the strip: its
  side lines run on straight to the edge of the panel's white. The other
  is the panel. Where the panel's cut reaches out past the diagram's cut,
  the cut-out steps at the panel's cut, six pixels before the white.
  Where it lies inside the diagram's cut, the cut-out steps at the edge of
  the white.
- The name of a diagram is printed above it, 10 to 11 pixels outside the
  cut-out. It is on the chart's ground, and it stays.
- The boxed notes that are printed on the chart's own ground are chart,
  and stay.

| Cut-out | Corners of its line in the chart list | Area, in sheet pixels |
|---|---|---|
| The Isla Mona inset | 8 | 896,669 |
| Low Offshore Routes, with its panel below it | 18 | 2,593,217 |
| Kemmo Route, with its panel below it | 16 | 1,985,070 |
| Sunny & Eccho Routes, with its panel east of it | 25 | 3,726,208 |

Together the four are 9.45 % of the frame's area. A check of every pixel
of every side of the four cut-outs, made apart from the measuring, finds a
black line or the edge of the white 5.5 to 7 pixels inside the cut-out at
24,911 of the 25,466 places along the 25 sides that are 100 pixels long or
more, and at 0.919 or more of each of those sides. Of the other 555
places, 283 are within 7 pixels of an end of a side, where the cut-out
reaches past the line's corner. 126 are where a side of the Sunny & Eccho
piece crosses the strip of chart between the diagram and its panel, as two
pictures show. The other 146 were not each looked at. The other four
sides are steps, 2 to 5 pixels long. The comparison has 102 places for the
four cut-outs: 71 in them that must be gone, and 31 round them that must
be there.

The chart was tiled from its file of edition 7 and compared with GDAL: no
pixel differs at zoom 12, none is a tie, the lower zooms are within the
thresholds, every place that must be gone is empty and every place that
must be there shows chart, and a boundary moved by one pixel is noticed.

| Chart | Zooms | Tiles | Tile file | Memory at most | Positions, farthest from GDAL's, in chart pixels |
|---|---|---|---|---|---|
| Puerto Rico-VI | 6 to 12 | 806 | 41,224,506 bytes | 171.1 MB | 1.530e-10 |

The run was made on 8 threads, on the Mac, on 2026-12-22, with tiles of
512 pixels, and left out 25 tiles that came out empty. The FAA's lookup
service gave no address for this chart on 2026-12-23 UTC, and the cycle's
lookup builds it: see [chart-cycle.md](chart-cycle.md).

Not checked: the chart on GitHub's machines, and any edition but the
seventh. The lookup for it was run on saved answers only.

### The cut-outs and the measured cut

The rules for a side without a border line say that the cut-out is a line of
corners that stays within a pixel and a half of the cut, which runs three
pixels inside the tint's edge. That cut steps from one depth to the next and
has a corner at each step. The cut-out has fewer corners, and its pieces run
straight on the web map. The bound was checked on all 35 sheets of the four
groups, and it did not hold at the ends of sides. This part tells what the
check found and what was done to the cut-outs.

The pixel and a half, the 30 lines of rule 4 and the 50 lines told below are
the same kind of choice as the other numbers in these rules. The owner did
not choose them. The first two were chosen when the rules were built, and
the 50 when the last lines of a side were handled.

**The check.** It takes every side of a sheet that has a line along blank
paper: 52 sides, on 30 sheets. The other 5 sheets have no such side. For
each of the 11,431 corners of the measured cut it finds the distance, in two
dimensions, to the nearest piece of the cut-out that carries it. A corner
that lies in the other side's cut, where the north and east sides meet, is
left out. The distance is found twice: to the cut-out as drawn on the sheet,
with every piece straight on the sheet, and to the cut-out as it is listed,
with every piece straight on the web map, which is how the program applies
it, as told under "How it is applied" above.

**What it found.** On the sheet, 35 corners lay farther than a pixel and a
half from the cut-out, and as the program applies it 40. The 35 were on 10
sides of 10 sheets: Albuquerque, Charlotte, Chicago, Dallas-Ft Worth,
Denver, Kansas City, Lake Huron, Los Angeles, Omaha and Twin Cities. The
largest distance was 31.3 pixels, on the last line of Lake Huron's east
side. After it came 3.5 on Los Angeles, 3.3 on Twin Cities, 2.8 on Kansas
City and 2.7 on Charlotte. The measured cut was right in each case. The
fault was in how the cut-out is drawn from it, in four ways:

- **The end of a side.** After the corners were set, the last corner was
  moved out past the sheet, which turned the last piece of the cut-out. The
  corner now stays, and the outer one is added beside it. This changed 29
  sides, on 21 sheets.
- **The north-east corner.** Where the north and east sides meet, both end
  corners were replaced by one, which turned both end pieces a little. The
  corner is now where the two end pieces cross, 0.31 pixel at most from
  where it was. This changed 24 sides, on 12 sheets.
- **The piece on the web map.** A cut-out's pieces are straight on the web
  map, and such a piece bows by up to 0.06 pixel against a straight line on
  the sheet. With the ends right, 8 corners lay 1.501 to 1.552 pixels from
  the cut-out as the program applies it. The piece next to each of them got
  one more corner: 8 pieces, on 6 sheets.
- **The last lines of an east side that reaches the border.** Of the 22 east
  sides that run to the sheet's edge, two end in lines that have no cut. On
  Lake Huron the border line's own print reaches the sheet's edge on the
  side's last line, and on El Paso a piece of print runs down the edge on
  its last 21 lines. No blank paper was measured there, so the cut-out
  stepped out to the edge and cut nothing below. Along a side, rule 4 fills
  a dip of up to 30 lines, as print that runs in from the edge. At a side's
  end such a dip has one side only. So when the last line with a cut lies
  within 50 lines of the end of the measured lines, its lines without a cut
  are left out now, if there are 30 of them or fewer, and the cut runs
  straight down past the border from the last line that has a cut. Lake
  Huron and El Paso are the only two.

**After it.** Over the same 52 sides, the largest distance from a corner of
the measured cut to the cut-out is now 1.498 pixels, on the sheet and as the
program applies it, and no corner is over a pixel and a half. A second check
measures on the web map, for the 8 corners above and for the 10 largest
distances. Its numbers are the same, to four decimals. The check now tests
11,427 corners. The last lines of two sides, which have no cut, are left out
of the measured cut and are not tested: 21 lines of El Paso's east side and
the last line of Lake Huron's.

**What changed in the list.** 22 cut-out lines change, on 22 charts:
Albuquerque, Billings, Charlotte, Cheyenne, Chicago, Dallas-Ft Worth,
Denver, Detroit, El Paso, Halifax, Houston, Kansas City, Klamath Falls, Lake
Huron, Los Angeles, Montreal, Omaha, Phoenix, San Antonio, Seattle, Twin
Cities and Wichita. They have 4,703 corners where they had 4,678. Every
other cut-out is the same, byte for byte. Inside the charts' limits, 2,956
chart pixels go from kept to cut and 2,680 from cut to kept. By cause, in
the order the causes are told above, the pixels that go from kept to cut and
from cut to kept are 1,951 and 796, 107 and 254, 982 and 1,941, and 227 and
0. They are counted one cause after the other, so a pixel that moves twice
is counted twice, and they do not add up to the totals.

Fifteen of the 22 are boundaries that the owner accepted before this change,
on 2026-12-03 and 2026-12-04. The other seven belong to the fourth group.
He accepted the change on 2026-12-05, with the fourth group. The places
measured on the sheets did not change, and all 550 of them lie on their side
of the new cut-outs. [chart-cycle.md](chart-cycle.md) tells how the
comparison with GDAL went for the 22 charts.

**The fifth group.** On 2026-12-15 the same check was run on the thirteen
sheets of the fifth group and on Phoenix and El Paso, whose east sides were
measured again that day. It tests 7,813 corners, on 28 sides of 15 sheets,
24 of the sides on the thirteen. The largest distance of a corner from its
cut-out is 1.500 pixels on the sheet, rounded, on the north side of Dutch
Harbor, and 1.498 as the program applies it. No corner is over a pixel and a
half. The last 21 lines of El Paso's east side are left out, as before.

**The Western Aleutian Islands.** On 2026-12-16 the same check was run on
the two sheets. West's east side has 14 corners of the measured cut. The
largest distance of one from its cut-out is 0.999 of a pixel on the sheet,
at column 16540 and row 3092, and 0.992 as the program applies it. The
measured cut of a frame line is a straight line, which has no corners. So
it was tested at a point every 2 pixels: 7,568 points on West's north
frame line, 3,113 on its west frame line and 7,687 on East's north frame
line. The largest distance is 0.0000 on the sheet for all three, and as the
program applies the cut-outs it is 0.103, 0.011 and 0.106 of a pixel. No
distance is over a pixel and a half. East's cut-out crosses the meridian,
and the check places its 65 corners on the chart's side of it, as the
program does. 50 of them lie past the web map's east edge, the farthest
856 km past it. Without that placing the check gives 147.5 pixels for
East's north frame line.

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

### The IFR enroute low charts

The FAA's 36 zip files of IFR enroute low charts hold 37 charts. L-34 has had
its boundary since the sample set: see "Other charts". The other 36 are
measured on edition 7, dated 12/24/2026. One zip file holds two charts, L-6
North and South. L-23's zip file holds an inset file as well, which is not
tiled. The charts are printed at seven scales, from 7 to 23 nautical miles to
the inch. 17 of the 36 lie turned in their files, by 3 to 90 degrees against
their projection. The owner accepted the 36 boundaries on 2026-12-24, in four
groups, with what this section adds to how a sheet is measured.

**The body is the black frame.** By L-34's rule, the body runs down the
middle of the frame's line. All 36 frames are rectangles in the file. No
frame steps in around an inset, as L-34's does, and no inset or panel was
found inside one. The strips of scale bars above and below the frame are left
out, and so is what stands left and right of it.

**How a frame is measured.** The frame is found first: dark lines thinner
than 6 pixels are taken away, and the largest part that is left is the frame.
The body is the largest area that it encloses. Each side of that area is then
measured on the sheet.

- A pixel belongs to the line when its red, green and blue are all 110 or
  less.
- The sheet is read across the side at a station every 25 pixels, from 40
  pixels inside one corner to 40 pixels inside the other.
- A first pass takes each station that shows one run of such pixels, 5 to 15
  pixels wide, within 12 pixels of the rough side, and fits a line to them.
  Then, twice, each station is read again within 3 pixels of the line. It
  counts when it shows one run whose width is within a pixel of the side's
  median width, with its middle within 4 pixels of the line.
- The fit is by least squares. A station more than a pixel from the line is
  dropped and the fit is made again, until none is dropped.
- A side is taken when at least half of its stations are used, each fifth of
  its length has stations, the stations of no fifth lie more than half a
  pixel from the line at the mean, and the root mean square of all distances
  is half a pixel or less.
- The corners are where the lines of neighboring sides meet.
- The body is the four corners, with each side in equal pieces of 400 pixels
  at most: see "Long sides in pieces".

The numbers in these rules, and in the second check and the places below, are
Claude's choice. All 144 sides are taken by these rules, with 72,048 of their
72,896 stations used. The largest slant of a side, from end to end, is 0.72 of
a pixel, on L-2's top side. "Top", "right", "bottom" and "left" mean sides of
the file.

**Held against the accepted chart.** L-34 was measured in this way too, on
edition 6, the file on which its accepted boundary was measured. Its seven
corners came out 0.015 to 0.631 of a pixel from the accepted ones. All 157
points of the accepted body lie at most 0.558 of a pixel from the measured
lines, and 0.122 at the mean.

**A second check.** Another program, written apart from the measuring, turns
the corners of each body back into places on the sheet with projection math
of its own. That math was held against the corners that `vigeo info` prints
for each chart, within 0.0005 m, and against GDAL's `gdaltransform` at every
vertex of every body, within 0.0000053 degrees, which is the rounding of the
`body` line. The check takes the body as the program applies it, with sides
that are straight on the web map. At every pixel along each side, but for 40
pixels at each corner, it looks across the side for the run of dark pixels
nearest the body. A place counts when the middle of that run lies within
three quarters of a pixel of the body. It does that twice, with a pixel
counted as dark at 110 or less and at 90 or less.

Every one of the 1,820,731 places shows a run, and 1,799,205 of them count at
110, which is 98.8 percent. The side with the smallest share is L-9's right
side: 95.6 percent at 110 and 95.7 at 90. No side's share moves by more than
0.13 of a percentage point from one reading to the other, and no side's
median distance moves. The largest median distance of a side is 0.18 of a pixel.

The table has every chart. "Frame's line" is the width of the black line, in
pixels: one number where all four sides agree, and top, right, bottom and left
where they do not. "Turned" is how far the sheet lies turned against its
projection, either way. The last column is the smallest share of the second
check among the four sides, at 110.

| Chart | Sheet, pixels | Nautical miles to the inch | Turned, degrees | Frame's line, pixels | Corners of the body | Lowest share of a side within three quarters of a pixel |
|---|---|---|---|---|---|---|
| L-1 | 22,000 by 8,000 | 8 | 73 | 9/13/11/9 | 136 | 0.977 |
| L-2 | 22,000 by 8,000 | 8 | 80 | 11/9/9/10 | 126 | 0.990 |
| L-3 | 24,000 by 8,000 | 8 | 81 | 9 | 136 | 0.989 |
| L-4 | 24,000 by 8,000 | 7 | 21 | 9 | 126 | 0.982 |
| L-5 | 24,000 by 8,000 | 10 | 13 | 8 | 117 | 0.982 |
| L-6 North | 14,000 by 8,000 | 10 | 0 | 8 | 106 | 0.965 |
| L-6 South | 8,000 by 8,000 | 10 | 0 | 8 | 76 | 0.978 |
| L-7 | 22,000 by 8,000 | 7 | 5 | 9 | 136 | 0.976 |
| L-8 | 22,000 by 8,000 | 10 | 0 | 9 | 126 | 0.985 |
| L-9 | 24,000 by 8,000 | 14 | 5 | 9/10/9/9 | 136 | 0.956 |
| L-10 | 24,000 by 8,000 | 12 | 0 | 9 | 126 | 0.984 |
| L-11 | 24,000 by 8,000 | 14 | 10 | 8 | 137 | 0.967 |
| L-12 | 24,000 by 8,000 | 14 | 3 | 6/7/8/6 | 126 | 0.972 |
| L-13 | 24,000 by 8,000 | 16 | 10 | 8 | 136 | 0.972 |
| L-14 | 24,000 by 8,000 | 14 | 3 | 8 | 126 | 0.981 |
| L-15 | 24,000 by 8,000 | 10 | 0 | 8 | 136 | 0.983 |
| L-16 | 24,000 by 8,000 | 10 | 0 | 8 | 127 | 0.980 |
| L-17 | 24,000 by 8,000 | 10 | 0 | 9 | 126 | 0.972 |
| L-18 | 24,000 by 8,000 | 10 | 0 | 9 | 137 | 0.984 |
| L-19 | 24,000 by 8,000 | 10 | 0 | 9 | 136 | 0.990 |
| L-20 | 24,000 by 8,000 | 10 | 0 | 9 | 126 | 0.981 |
| L-21 | 24,000 by 8,000 | 23 | 0 | 9 | 116 | 0.988 |
| L-22 | 24,000 by 8,000 | 10 | 0 | 9 | 146 | 0.989 |
| L-23 | 24,000 by 8,000 | 10 | 0 | 9 | 122 | 0.967 |
| L-24 | 24,000 by 8,000 | 10 | 90 | 9 | 126 | 0.983 |
| L-25 | 22,000 by 8,000 | 7 | 0 | 9 | 126 | 0.962 |
| L-26 | 22,000 by 8,000 | 7 | 0 | 9 | 136 | 0.986 |
| L-27 | 24,000 by 8,000 | 10 | 0 | 9 | 136 | 0.976 |
| L-28 | 24,000 by 8,000 | 10 | 0 | 9 | 126 | 0.982 |
| L-29 | 24,000 by 8,000 | 7 | 0 | 9 | 136 | 0.977 |
| L-30 | 24,000 by 8,000 | 7 | 0 | 9 | 136 | 0.975 |
| L-31 | 24,000 by 8,000 | 12 | 8 | 9 | 126 | 0.986 |
| L-32 | 24,000 by 8,000 | 14 | 24 | 9 | 136 | 0.989 |
| L-33 | 24,000 by 8,000 | 7 | 25 | 9/9/13/10 | 116 | 0.966 |
| L-35 | 24,000 by 8,000 | 7 | 49 | 9/10/14/9 | 116 | 0.978 |
| L-36 | 24,000 by 8,000 | 7 | 62 | 9/10/13/9 | 146 | 0.976 |

**Wider and narrower lines.** Most frames are drawn 9 pixels wide. On eight
charts every side is 8 pixels wide, and on L-12 the sides are 6, 7, 8 and 6.
Eleven sides on six charts are wider than 9: L-1's right (13) and bottom (11),
L-2's top (11) and left (10), L-9's right (10), L-33's bottom (13) and left
(10), L-35's right (10) and bottom (14), and L-36's right (10) and bottom (13).
Every pixel of those eleven bands was read, but for 40 pixels at each end. A
band is the one black of the frame, (35, 31, 32), all along the side. The
exceptions are the places where a line of the chart is printed across it, and
L-2's top side, whose eleventh row, the innermost, is white over 7,018 of its
17,519 pixels. From outer edge to outer edge each of these six frames is as
large as a frame whose sides are all 9 pixels wide, within a quarter of a
pixel, so the extra black is on the inner side. The cut runs down the middle
of the whole black band (Claude's choice). That is up to 2.5 pixels inside the
middle that a 9-pixel line would have, about 80 m on L-35. It is on the black
either way. Whether the extra black is part of the frame, or print that stands
against it, the measuring cannot tell.

**Print against the frame.** Where black print lies against the frame's line,
the second check finds the middle of the black off the cut. On six sides it
does so over 100 pixels or more in one stretch: L-9's right side (181
pixels), L-12's top side (160), L-27's top side (153), L-20's bottom side
(125), L-25's top side (118) and L-14's left side (100). On the first four a
black line of the chart runs into the frame at a small angle, from inside
the body. On the last two the line under a frequency, which is printed beside
the frame, outside the body, lies against it. The stations there are left out
of the fit, and the cut runs straight on.

**Names outside the frame.** Names of points are printed just outside the
frame, most of them beside a place where a route meets it. The cut leaves
them out, as it leaves out the part of a label that hangs over a sectional's
border line. A count of blue print from 8 to 98 pixels outside the middle of
the frame's line, in pieces of 150 blue pixels or more, found 274 such places
on 33 of the 36 charts, and none on L-4, L-5 and L-6 South. Names that are
printed in black are not in the count. One program made the count, and no
second one made it again. L-34's sheet was not looked at for such names.

**Inside the frames.** Boxed notes and boxes of radio aids are printed inside
the frames, on the chart's ground. They stay, as chart (Claude's choice). A
search for boxes of straight black lines found 139 of them inside the 36
frames. All 139 were looked at: each is a radio aid's box, a note that sends
the reader to a terminal area chart, or a note that begins "NOTE: Limited
Chart information provided outside US airspace". The seven largest are such
notes, about 710 to 850 by 120 to 150 pixels, on L-5, L-14, L-19, L-20 (two of
them), L-21 and L-22. No box has both sides of 450 pixels or more. The long
straight lines that were found, 71 of 900 pixels or more, the longest 1,991,
are airways. The search finds a box only if its sides run along the rows and
columns of the file, or nearly, and are 120 pixels or longer.

**L-23's inset.** L-23's sheet prints the Wilmington-Bimini inset left of the
body, outside the frame, in a frame of its own. The boundary leaves it out,
with the rest of the sheet outside the frame. Between the two frames there is
no map, only notes and names of points. The inset's own file in the zip file
is not tiled, so that map is in no tiles.

**L-6.** Its zip file holds two charts, North and South. Each is a chart of the
list, with its own boundary and its own tile file, `enr-l06n` and `enr-l06s`.

**Places.** For each side there is one place that must be gone, 8 pixels
outside the middle of the line, and one that must be there, 8 pixels inside
it, at 0.37 of the way along the side. More places that must be gone lie in
the middle of the strips above and below the frame, and of the parts of the
sheet left and right of it that are 700 pixels wide or more. One more place
that must be there is at the middle of the body. So each chart has 5 places
that must be there and 6 to 8 that must be gone. A side is named by the
compass, by the way it faces on the ground.

**L-34 on edition 7.** L-34's boundary was measured on edition 6. On
2026-12-24 its file of edition 7 was held against it. The sheet is the same:
24,000 by 8,000 pixels, with the same georeferencing, number for number. The
second check was run on both files. On edition 7 the accepted body runs down
the middle of the black line as it does on edition 6. Each of its seven sides,
the three of the step around the Boston inset among them, has 97.8 % or more
of its places within three quarters of a pixel of the line's middle, where
the lowest on edition 6 is 93.0 %. No side's middle is off by more than 0.40
of a pixel at the median, and 0.48 on edition 6. The search for boxes, over
the same rectangle of both files, finds no box on either, and the same 28
long lines and wide groups, with ends that differ by 3 pixels at most. Both
sheets were looked at whole, side by side, at about an eleventh of their
size, and they show the same frame, inset and strips. So the boundary stays
as it is, and L-34 was not measured again. Tiled from the file of edition 7,
L-34 passed every check of the comparison with GDAL, with no pixel that
differs at zoom 11.

**Not checked.** An inset or a panel that the searches cannot find could be
missed: one smaller than they look for, with a thin or broken line or none, or
turned in the file, or one in a corner of the frame that shares two of its
sides. Against that, each sheet was looked at whole, at about an eleventh of
its size. Nothing of this has run on GitHub.

## Not covered yet

- A boundary given by the user.

Where two neighboring charts overlap, each is cropped to its own boundary,
and one is laid over the other: [neighbors.md](neighbors.md).
