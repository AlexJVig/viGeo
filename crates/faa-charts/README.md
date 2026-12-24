# vigeo-faa-charts

What [viGeo](https://github.com/AlexJVig/viGeo) knows about FAA raster
charts: their crop boundaries, where the FAA serves them, and what file each
boundary was measured on.

An FAA chart file shows more than the chart: a legend, tables and notes
around it, and sometimes an inset map printed over it. A boundary says which
part of the file is the chart's main body.

- `charts.txt` lists the charts, one entry per chart, and explains its own
  format. It is built into the crate.
- `chart_named` finds a chart by the name of its file, without the ending.
- `charts` gives the whole list, and `parse` reads the same format from any
  text.
- `regions` gives the regions, and `parse_with_regions` reads the charts and
  the regions of any text.

A region is a set of charts that are shown as one map. Its entry in
`charts.txt` gives its name, the order in which its charts lie over one
another, the first one at the bottom, and the top zoom of its overview file,
which holds the charts merged at the low zooms. `Region::short_names` gives
the charts' short names in that order. There are two regions: `lower-48`,
the 37 sectionals of the lower 48 states, and `lower-48-enroute-low`, the 37
IFR enroute low charts of those states. The crate only holds these words. It
merges nothing.

A boundary is the area between up to four limits, each a longitude or a
latitude, inside a body if it names one, less any number of cut-outs. A
body and a cut-out are polygons of longitudes and latitudes. The crate only
holds these numbers. Applying them to a raster is
the job of `vigeo-warp` and the `vigeo` program.

A chart's `served` line says where the FAA serves it: which question to its
lookup service names the chart, and what the zip file it comes in is
called. A third word, `Served::short`, gives the chart a short name of its
own, for a zip file that holds more than one chart. `Served::lookup_address`
gives the address that answers with the edition in effect, and
`Served::short_name` a name for the chart made of the third word, or else of
the zip file's. No two charts may have the same short name.
`Served::next_lookup_address` gives the address that answers with the edition
after the one in effect. `Served::kind` says what kind of chart it is, from the
folder at the start of the first word: a sectional, a terminal area chart or an
IFR enroute low chart. The crate only holds these words too. It fetches
nothing.

A chart's `sheet` line says what file its boundary was measured on: the
file's width and height in pixels, and the longitude and latitude of its
four corners. A boundary is used for later editions of the chart as well,
and holds only while the FAA lays the sheet out the same. `Sheet::same_as`
says whether another file has the same size and lies in the same place, to
about a meter. A file that does not is a sign that the sheet was laid out
anew, and that the boundary is to be looked at again. A file that does may
still have an inset in another place. The crate does not read a file: the
caller gives it the file's size and corners.

This version lists one hundred and twenty-five charts: fifty-four sectional
charts, thirty-four terminal area charts, and thirty-seven IFR enroute low
charts, which are L-1 to L-36 with L-6 as two charts, North and South, in one
zip file. The Western Aleutian Islands sectional is two charts, West and East,
in one zip file, and East lies across the 180° meridian: the list gives its
longitudes as they are on the sheet, those east of the meridian as west
longitudes.

A boundary leaves out the legend, the margins and the insets of a sheet.
viGeo's output is not certified for navigation.

No dependencies.

## Status

The interfaces may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
