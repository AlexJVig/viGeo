# vigeo-faa-charts

What [viGeo](https://github.com/AlexJVig/viGeo) knows about FAA raster
charts. So far that is their crop boundaries, where the FAA serves them,
and what file each boundary was measured on.

An FAA chart file shows more than the chart: a legend, tables and notes
around it, and sometimes an inset map printed over it. A boundary says which
part of the file is the chart's main body.

- `charts.txt` lists the charts, one entry per chart, and explains its own
  format. It is built into the crate.
- `chart_named` finds a chart by the name of its file, without the ending.
- `charts` gives the whole list, and `parse` reads the same format from any
  text.

A boundary is the area between up to four limits, each a longitude or a
latitude, inside a body if it names one, less any number of cut-outs. A
body and a cut-out are polygons of longitudes and latitudes. The crate only
holds these numbers. Applying them to a raster is
the job of `vigeo-warp` and the program.

A chart's `served` line says where the FAA serves it: which question to its
lookup service names the chart, and what the zip file it comes in is
called. `Served::lookup_address` gives the address that answers with the
edition in effect, and `Served::short_name` a name for the chart made of
the zip file's. The crate only holds these words too. It fetches nothing.

A chart's `sheet` line says what file its boundary was measured on: the
file's width and height in pixels, and the longitude and latitude of its
four corners. A boundary is used for later editions of the chart as well,
and holds only while the FAA lays the sheet out the same. `Sheet::same_as`
says whether another file has the same size and lies in the same place, to
about a meter. A file that does not is a sign that the sheet was laid out
anew, and that the boundary is to be looked at again. A file that does may
still have an inset in another place. The crate does not read a file: the
caller gives it the file's size and corners.

Fifty-four charts are listed so far: fifty-two sectionals, the
Baltimore-Washington terminal area chart, and the IFR enroute low chart
L-34. The sectionals are Washington, New York, Charlotte, Cincinnati,
Detroit, Atlanta, Jacksonville, Halifax, Montreal, Lake Huron, Green Bay,
Chicago, St. Louis, Memphis, New Orleans, Miami, Omaha, Kansas City,
Wichita, Dallas-Ft Worth, Houston, San Antonio, Brownsville, Cheyenne, Twin
Cities, Billings, Great Falls, Seattle, Klamath Falls, San Francisco, Los
Angeles, Las Vegas, Salt Lake City, Denver, Albuquerque, Phoenix, El Paso,
Cape Lisburne, Nome, Fairbanks, Dawson, Bethel, McGrath, Anchorage, Seward,
Juneau, Ketchikan, Kodiak, Cold Bay, Dutch Harbor, Point Barrow and Hawaiian
Islands.

No dependencies.

## Status

Early work. This is version 0.0.x, and the interfaces will change. The crate
is not on crates.io yet.

## License

MIT. See `LICENSE`.
