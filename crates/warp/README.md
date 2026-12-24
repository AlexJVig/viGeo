# vigeo-warp

Raster reprojection and resampling in pure Rust. Part of [viGeo](https://github.com/AlexJVig/viGeo).

- `warp_near` fills a window of a target grid from a source raster in another
  projection, with nearest neighbor resampling. It reads only the part of the
  source that the window needs, so memory follows the window.
- `source_positions` is that warp's position step on its own: where the
  center of each target pixel falls in the source, for comparing with another
  program's positions.
- `ExpandPalette` presents a palette raster as red, green, blue and alpha, so
  that colors are expanded before any resampling.
- `Opaque` presents a raster of red, green and blue the same way, with
  every pixel opaque, so that a raster in full color goes through the same
  steps as an expanded palette.
- `outline_bounds` finds the box a raster covers in another projection.
  `outline_bounds_wrapping` finds it for a target whose x starts over after
  a period, as the web map's does at the 180° meridian. A raster that
  crosses the line gets a box that runs on past the edge, in place of one
  as wide as the whole map, and every other raster gets the plain box.
- `average_half_rgba8` halves a raster of red, green, blue and alpha pixels
  by averaging, for zoom levels below full detail. Transparent pixels do
  not darken their neighbors, and the arithmetic is in whole numbers.
- `repeat_rgba8` writes a tile a zoom or more further in from a tile, with
  each pixel repeated, so nothing is resampled. This is how a raster whose
  full detail is at a lower zoom is merged with one at a higher zoom.
- `clear_outside` clears the pixels of a target window whose centers lie
  outside a `Region`, which is a box, cut to a body polygon if it has one,
  less any number of polygon holes. This is how a raster is cropped to a
  boundary. GDAL's warper keeps the same
  pixels for a cutline.
- `lay_over_rgba8` lays one raster of red, green, blue and alpha pixels over
  another: a pixel of the upper one where it has one, and the lower one's
  otherwise, with nothing mixed. This is how rasters that overlap are
  merged. GDAL's `gdal raster mosaic` gives the same pixels.
- `Held` keeps one window of a source in memory, so that many small windows
  can be cut from one neighborhood with a single read. `source_window` says
  which part of a source a target window needs. Reads outside the held
  window go to the source as before, so holding never changes a pixel.

The warp works on any raster source and any pair of projections, through
the interfaces in `vigeo-core`. In viGeo they are `vigeo-format-geotiff` and
`vigeo-proj`. The two projections are taken to be on the same datum. The
sampling rules are ported from GDAL 3.13.3's warp kernel, and the averaging
rules from its overview code.

No dependency besides `vigeo-core`.

## Status

The interfaces may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
Some files are ported from other projects and start with the original
copyright notice.
[`THIRD-PARTY-NOTICES.md`](https://github.com/AlexJVig/viGeo/blob/main/THIRD-PARTY-NOTICES.md)
lists those projects with their license texts.
