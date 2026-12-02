# vigeo-faa-charts

What [viGeo](https://github.com/AlexJVig/viGeo) knows about FAA raster
charts. So far that is their crop boundaries, and where the FAA serves
them.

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

Six charts are listed so far: the Washington, New York, Point Barrow and
Hawaiian Islands sectionals, the Baltimore-Washington terminal area chart,
and the IFR enroute low chart L-34.

No dependencies.

## Status

Early work. This is version 0.0.x, and the interfaces will change. The crate
is not on crates.io yet.

## License

MIT. See `LICENSE`.
