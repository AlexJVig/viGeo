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
sheets, the second of nine and the third of ten. The first group is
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
  strip of blank paper, 6 to 22 pixels wide. Along the north the tint
  stops up to 14 pixels short of the first row west of 64°42'W. In places
  there the chart's shading is printed to the first row, and the cut steps
  out to the edge. East of 64°42'W the north side is printed to the first
  row. One cut-out of 383 corners.
- **Montreal sectional.** Limits on 77°W and 44°N. Most of the sheet is
  Canada, in gray. The tint stops well short of the edge along the whole
  of both sides: by 31 to 63 pixels on the north and by 33 to 49 on the
  east. Rivers and other lines of the chart, and the ticks at the sheet's
  edge, are printed across that blank paper without the tint, and go with
  it. In four places a band lies over the tint's edge. The cut runs straight
  across them, as told for the third group below. They are on columns 11760
  to 11809 and 13980 to 14035 of the file, on the north, and on rows 10433
  to 10502 and 10873 to 10939, on the east. A cut that followed the tint
  would step out around them by 11, 12, 9 and 13 pixels. One cut-out of 316
  corners.
- **Lake Huron sectional.** Limits on 85°W and 44°N. Most of the sheet is
  Canada, in gray. Blank paper runs along the whole of both sides: up to
  32 pixels deep on the north, and up to 28 on the east, where it grows
  toward the south. In one place a band lies over the tint's edge, on
  columns 13818 to 13876 of the file, on the north. The cut runs straight
  across it, as told for the third group below. A cut that followed the tint
  would step out around it by 11 pixels. One cut-out of 308 corners.
- **Green Bay sectional.** Limits on 93°W and 44°N. Canada is in gray and
  is kept. Along the north the blank paper is ragged and up to 31 pixels
  deep, between 91°30'W and 85°03'W. On the east one row in ten ends in
  white, nine pixels at most, between 46°40'N and 45°07'N. One cut-out of
  199 corners.
- **Chicago sectional.** Limits on 93°W and 40°N. A black frame line runs
  along the top, two pixels wide, on rows 837 and 838 of the file. Above
  it the sheet has tables of frequencies, notes and scale bars. The
  baseline of one scale bar lies 30 rows higher and is nearly as long.
  The scripts took it for the frame line at first, and the pictures
  showed that. Along the east runs a strip of blank paper on most rows,
  4 to 9 pixels wide on most of them and 16 at most. One cut-out of 233
  corners takes away both.
- **St. Louis sectional.** Limits on 91°W and 36°N. The chart is printed
  to the first row but for 64 columns, which are left as they are. Along
  the east runs a strip of four pixels, from top to bottom, and one white
  box behind a label reaches 30 pixels in. One cut-out of 53 corners.
- **Memphis sectional.** Limits on 95°W and 32°N. The chart is printed to
  the last column but for 39 rows, which are left as they are. Along the
  north the blank paper is ragged, on nearly the whole side: a few pixels
  deep in the west and up to 52 in the east. One cut-out of 118 corners.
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
darker land with an outline. They stay as measured. The other 18 are a band,
a hatch, a line or a symbol over the tint's edge, and are cut straight:
three on Kansas City, seven on Wichita, four on Dallas-Ft Worth and four on
Houston. They are 40 to 195 lines wide. Against the straight line the cut
had stepped out by up to 42 pixels. Wichita's are the deepest: on columns
9235 to 9314 the cut had stepped out by 42 pixels, to where the blank paper
is 14 pixels deep, against 56 on both sides. Houston's first stretch,
columns 4069 to 4118, was set by hand, since the rule alone gave ends that
differ by 18 pixels. On Twin Cities the same search found one more, 428
columns wide, next to the white band, where the chart's own ground lies
nearer the edge. It stays as measured. Billings has none. 16 more stretches
on the four sheets, with steps of 5 to 9 pixels, were looked at in the same
way, and are left as measured.

With no stretch named by hand, the first two groups' fourteen entries come
out the same with both additions, with no character changed. The fourteen
sheets were looked through in the same way. The search found 12 stretches, on
five charts: Halifax 1, Montreal 7, Lake Huron 2, Chicago 1 and Memphis 1.
Five are the chart's own ground reaching out, one is lines of the chart that
run up past the edge, and one is a mix. Four on Montreal and one on Lake
Huron are of the band kind: the cut stepped out around a band over the tint's
edge, by 9 to 13 pixels against a straight cut across the place. The owner
accepted the two boundaries so. On 2026-12-04 he said to cut these five
straight too. That changed the two boundaries: Montreal's cut-out has 316
corners now, where it had 334, and Lake Huron's has 308, where it had 314.
The places for the boundary check did not change.

The ten charts:

- **Omaha sectional.** Limits on 101°W and 40°N. On the north the tint stops
  short of the edge by 1 to 7 pixels on most columns and by 12 at most, and
  on about one column in seven it is printed to the first row. On the east
  it is printed to the last column on about nine rows in ten. The other rows
  end in white pixels, 1 to 4 of them on most. A white box behind a label,
  near 44°21'N, reaches 38 pixels in over 25 rows, and the cut steps in
  around it. One cut-out of 218 corners.
- **Kansas City sectional.** Limits on 97°W and 36°N. The tint stops short
  of the edge on nearly the whole of both sides. On the north it does so by
  7 to 9 pixels at the west end and by more toward the east, 36 to 38 at the
  east end, but for three short places where it comes within 6 pixels of the
  edge. On the east it does so by 3 to 5 pixels at the north end, and by 16
  to 20 from about the middle of the side to the south end. Bands and lines
  of the chart run on across the blank paper and go with it. Three stretches
  are cut straight: two on the north, 31 to 36 pixels deep, and one on the
  east, 13 to 14 pixels deep. One cut-out of 249 corners.
- **Wichita sectional.** Limits on 104°W and 36°N. On the north the tint
  stops short along the whole side: by 26 to 28 pixels at the west end, by
  60 to 62 near the middle and by 58 to 60 at the east end. On the east it
  stops short by 38 to 40 pixels at the north end, by less and less down to
  38°40'N, by 0 to 3 from there to 37°29'N, by 3 to 33 from there to
  36°21'N, and by 0 to 2 from there to the south end. Bands and lines of the
  chart run on across the blank paper and go with it. Seven stretches are
  cut straight: six on the north, 38 to 59 pixels deep, and one on the east,
  11 pixels deep. One cut-out of 244 corners.
- **Dallas-Ft Worth sectional.** Limits on 102°W and 32°N. On the north the
  tint stops short by 7 pixels at most, and on about one column in two it is
  printed to the first row. On the east it stops short by 21 to 34 pixels
  along the whole side. The last 14 columns of the file are white. On about
  three rows in five a strip of very pale gray, 5 to 20 pixels wide and with
  faint shapes in it, lies between that white and the tint. It goes with the
  blank paper. Four stretches are cut straight, all on the east, 24 to 33
  pixels deep. One cut-out of 225 corners.
- **Houston sectional.** Limits on 97°W and 28°N. On the north the tint
  stops short by 19 to 23 pixels on most of the side. At two places, 228 and
  98 columns wide, it comes within 2 pixels of the edge. On the east it
  comes within 2 pixels of the edge on most rows down to 29°11'N. Below that
  it stops short by 3 pixels at first, by more and more to 19, and by 15 to
  19 on most of the rest. Four stretches are cut straight: three on the
  north, 20 to 21 pixels deep, and one on the east, 18 pixels deep. One
  cut-out of 198 corners.
- **San Antonio sectional.** Limits on 103°W and 28°N. On the north the tint
  stops short by 2 to 3 pixels at the west end, by 0 to 1 for 339 columns
  after that, then by 4 to 5 and by 6 to 7 toward the east. Near 98°12'W a
  white box reaches 57 pixels in, and the cut steps in around it. On the
  east the tint stops short along the whole side: by 41 to 43 pixels at the
  north end, by 57 to 59 between 28°41'N and 28°22'N, and by 32 to 35 at the
  south end. From 28°27'N south it ends at a black line with ticks, which
  slants a little against the file's columns. The cut-out runs along that
  line, three pixels inside the tint's edge. One cut-out of 152 corners.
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
  east it does so by 0 to 2 pixels along the whole side. One cut-out of 125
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
  across the blank paper go with it. Two cut-outs: 171 corners on the north
  and east, and 76 south of the frame line.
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
sheets have 151 of them, 75 that must be gone and 76 that must be there, in
`crates/cli/tests/reference/places.txt`. On Twin Cities and Billings the
places by the south lie on the two sides of the frame line: one just south
of it, which must be gone, and one just north of it, which must be there.
Cutting the 18 stretches straight changed none of the places.

The sides along a cut stray from a line that is straight on the sheet by
less than 0.09 of a pixel. [chart-cycle.md](chart-cycle.md) has what the
comparison with GDAL gave for the ten.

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
