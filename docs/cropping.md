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

The other sectionals get their boundaries in groups, the first of five
sheets, the second of nine, the third of ten and the fourth of eleven. The
first group is Charlotte, Cincinnati, Detroit, Atlanta and Jacksonville,
each measured on its file of edition 99. All five are built like
Washington: a west and a south limit on the border lines, and cut-outs for
what else the sheet has on the other two sides. They were measured by
scripts that read every pixel along a side. The scripts are not in the
repo.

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
yellow city area. The fourteenth, on the east side of Los Angeles, rows 7352
to 7353, lies inside the stretch on rows 7345 to 7395, told above.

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
  follows it, 13 to 15 pixels nearer the edge than on the rows beside it.
  Two cut-outs: 272 corners on the north of the frame line and the east, and
  82 on the south.
- **El Paso sectional.** Limits on 109°W and 28°N. Mexico, in the south and
  west, is printed in gray and is kept. On the north the tint stops short of
  the edge on 858 of 14,620 columns, up to 10 pixels deep. On the east it
  does so on 10,811 of 11,068 rows, up to 21 pixels deep. One cut-out of 211
  corners.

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
