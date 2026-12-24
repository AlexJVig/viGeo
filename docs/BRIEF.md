PROJECT BRIEF

Goal and scope
- Input: FAA raster charts as GeoTIFF. Sectionals first, then terminal area
  and IFR enroute charts. (Since M20 the reader crate also reads USGS 3DEP
  elevation files, for uses outside the tiler. The tiler does not use them.)
- Output: raster tiles on the standard web map grid, packed into one PMTiles
  file per chart or region.
- Users: anyone who needs FAA charts as web map tiles, from a command line or
  a build job. Later, phones, a Raspberry Pi and the browser.
- Positioning: ported in part from GDAL and PROJ, in Rust, starting with only
  the functions the tiler needs. Other GDAL functions can be added later as
  separate crates, whether or not they relate to tiling. Verified against
  GDAL's output.

Not in scope yet
Vector data, cloud storage access, a run-time format registry, and formats
other than GeoTIFF in and PMTiles out. Each gets its own crate if a need
appears.

Hard requirements
1. Correct position. Output agrees with GDAL within the tolerance fixed in M5.
2. Bounded memory. Reads are windowed, and a whole chart is never held in
   memory. A sectional is roughly 200 megapixels (estimate, verify in M1).
3. Pure Rust by default. No C dependencies in the default build, so it
   compiles for Linux, macOS, wasm32, iOS and Android.
4. Parallel by default. It uses all cores without flags.
5. Deterministic. The same input and settings give identical bytes.

Pipeline
1. Read the chart and its georeferencing.
2. Expand the 8-bit palette to full color before any resampling.
3. Crop the legend and margins.
4. Reproject from the chart's projection to the web map grid (Web Mercator).
5. Cut tiles at the chart's full-detail zoom level.
6. Build the zoomed-out levels by downsampling.
7. Pack everything into PMTiles.

Crate layout (one Cargo workspace)
  core            shared types and interfaces only
  format-geotiff  reads charts; implements "raster source"
  proj            projection math; implements "projection"
  warp            reprojection and resampling
  tiles           tile grid and zoom levels
  format-pmtiles  writes the tile file; implements "raster sink"
  faa-charts      chart list, crop boundaries, FAA quirks
  cli             the tiler program

Design rules
1. Algorithms depend on interfaces, never on a concrete format.
2. Reads are windowed from day one.
3. Interfaces do not hardcode 8-bit pixels, though only 8-bit is implemented.
4. FAA-specific knowledge stays in faa-charts.
5. Where code is ported, keep GDAL's names for resampling methods and
   georeferencing conventions.
6. Seams exist for input formats, output formats, projections, resampling
   methods and pixel types. Nothing else is abstracted.

FAA input facts
- Each chart is one TIFF at 300 dpi in 8-bit color.
- Only the main body of the chart is accurately georeferenced. The legend and
  margins are not.
- Sectionals use the Lambert Conformal Conic projection.
- Sectionals are reissued every 56 days.

Licensing rules
- The repo license is MIT.
- Every file ported from GDAL or PROJ starts with this header:
    // Ported from <project> <version>, file <path in that project>.
    // The original copyright and permission notice follows, as required.
    // <notice copied word for word from the original file>
- THIRD-PARTY-NOTICES.md lists every project that code was ported from, with
  its full license text.
- Check each source file's own header. Most of GDAL is MIT, some files are BSD
  or similar, and bundled libraries such as libtiff and libgeotiff carry their
  own terms.
- The project name must not contain "GDAL". The README says "ported in part
  from GDAL and PROJ".
- The README states that the output is not certified for navigation.

Test strategy
1. Position math. Push a grid of coordinates through this tiler and through
   GDAL. Both must land on the same source pixel, to a small fraction of a
   pixel.
2. Pixels. Use the same resampling method on both sides and compare decoded
   pixels with a tolerance. Ignore the outermost ring of edge pixels.
3. Structure. Both outputs contain the same tiles, zoom range and bounds.
4. Snapshots. Compare against this tiler's previous output, so any unexpected
   change fails.
- Reference tooling: GDAL 3.12 or later, using "gdal raster reproject",
  "gdal raster tile" and "gdal raster compare". GDAL's default reprojection
  accepts up to 0.125 pixel of approximation error, so exact equality is not
  expected.
- Sample charts: picked for extremes. One in Alaska, one in Hawaii, a terminal
  area chart, an IFR enroute chart, and one sectional I know well by sight.
- Thresholds: set in M5, after the first real runs show what normal
  differences look like.
- Cadence: the sample set on every change, the full chart set once per chart
  cycle. Publishing is blocked when the comparison fails.

Crates to evaluate before writing code (verify)
- GeoTIFF reading: tiff, the geotiff-reader family, oxigdal-geotiff.
- PMTiles writing: pmtiles2, pmtiles.
- Projection: proj4rs.
Judge each on: pure Rust, windowed or strip reads, palette support, a license
compatible with MIT, and recent maintenance.

Other items to verify
- FAA chart download addresses and the edition lookup service, including
  whether it needs credentials (M0, M12).
- Real tile sizes and the full-detail zoom level for a sectional (M4).
- An official GDAL container image for CI (M5).
- Tiling time and peak memory on a phone and a Raspberry Pi (M9, M13).

MILESTONES

M0 Scaffold and research
  Build: Cargo workspace with the empty crates. CI for fmt, clippy and tests.
  LICENSE, README, CHANGELOG, THIRD-PARTY-NOTICES, CLAUDE.md. A script that
  fetches one sample sectional into a git-ignored folder. A written evaluation
  of the candidate crates.
  Done when: CI is green. docs/crates.md recommends a crate, or "write our
  own", for TIFF, PMTiles and projection.

M1 Read a chart
  Build: format-geotiff with header, georeferencing, palette and windowed
  pixel reads. An "info" command.
  Done when: "info" matches GDAL's report for size, projection parameters and
  corner coordinates. Reading a window uses memory in proportion to the window.

M2 Projection math
  Build: proj with Lambert Conformal Conic and Web Mercator, forward and
  inverse.
  Done when: a grid of test points agrees with PROJ to well under one chart
  pixel, with the tolerance written into the test.

M3 Tile grid
  Build: tiles with tile addressing, bounds to tile ranges, the full-detail
  zoom for a chart, and PMTiles tile IDs.
  Done when: unit tests cover known tile addresses and boundary cases.

M4 First tiles
  Build: warp reprojects one chart at full detail with the palette expanded,
  written as PNG tiles to a folder. A bare MapLibre viewer page.
  Done when: the chart displays in the right place. Five hand-picked airports
  sit on their symbols.

M5 GDAL comparison
  Build: scripts that make GDAL reference tiles and compare position, pixels
  and structure. Snapshot files. Documented thresholds. A CI job.
  Done when: the comparison passes in CI for the sample chart. A deliberate
  one-pixel offset makes it fail.

M6 PMTiles output
  Build: format-pmtiles writer. A "tile" command that produces one file.
  Done when: the file opens in the PMTiles viewer and the example page. The
  comparison passes when reading from it.

M7 Zoom levels
  Build: downsampled levels below full detail, with a resampling method chosen
  for legibility.
  Done when: every zoom level passes the comparison. Chart text is still
  readable two levels out, with screenshots saved.

M8 Cropping
  Build: faa-charts with per-chart crop boundaries in a config file. Legend
  and margins removed, transparent outside the chart.
  Done when: no legend or margin pixels appear in the output for the sample
  chart.

M9 Memory and speed
  Build: a memory ceiling test. Parallel tile rendering. A benchmark against
  GDAL with its threading on.
  Done when: peak memory stays under the budget set here for a full sectional.
  Benchmark numbers are in the README.

M10 Sample set
  Build: Alaska, Hawaii, a terminal area chart and an IFR enroute chart added,
  with fixes for what they expose.
  Done when: the whole sample set passes in CI.

M11 Neighboring charts
  Build: several charts merged into one tile set with clean seams.
  Done when: two adjacent sectionals render without gaps or overlap artifacts.
  Seam tiles pass the comparison.

M12 Chart cycle automation
  Build: lookup and download of every current chart. A scheduled GitHub Action
  that tiles, compares and publishes tiles with a manifest file.
  Done when: a scheduled run publishes a complete set. A failed comparison
  blocks publishing.

M13 Other platforms
  Build: builds for wasm32, Raspberry Pi, iOS and Android. Outputs from the
  browser and Pi builds compared with desktop.
  Done when: all targets build in CI. Outputs match on one chart.

M14 Release 0.1
  Build: README with usage, benchmarks, comparison results and notices. A
  public page showing these tiles beside GDAL's. A tagged release.
  Done when: a stranger can install it and tile a chart from the README alone.

M15 Tile size and tile format
  Build: tiles of 512 pixels by default. Each tile written as the smallest
  PNG that keeps every pixel, with a palette where the tile's colors allow
  it. The comparison, the snapshots, the scripts, the pages and the published
  set moved to that form.
  Done when: the whole sample set passes the comparison in CI in the new
  form, with the thresholds as they are. The published set is in the new
  form. The README gives the sizes before and after.

M16 Terminal area charts
  Build: a crop boundary for every terminal area chart that the FAA
  publishes, measured on its sheet and reviewed. Those charts in the chart
  cycle, each as a tile file of its own. The cycle's lookup made to work for
  the charts that the FAA's service gives no address for.
  Done when: every terminal area chart passes the comparison with GDAL. A
  run of the cycle on the schedule publishes a set that holds them all.

M17 The lower 48 states as one map, in parts
  Build: each chart's entry in the manifest gives the chart's kind, and
  the days on which its edition takes effect and expires. Then the
  sectionals of the lower 48 states as one map in parts: an overview file
  in the set, with the charts merged at the zooms up to 7, and the charts'
  own tile files for the zooms above it, laid over one another in an order
  that is written in the chart list and in the manifest. A set is the
  GitHub release, as before: viGeo uploads to no host.
  Done when: no field that the manifest had before is renamed or removed.
  The set holds the overview file, which passed its checks within the
  memory budget, and the manifest names it and the charts' order. At full
  detail the charts' own files, laid over one another in that order, are
  the merged map pixel for pixel. At the zooms between, no pixel at a seam
  is more than 5 % see-through. The owner has moved over the lower 48 on a
  map page that reads the parts.

M18 The IFR enroute low charts of the lower 48
  Build: a crop boundary for every IFR enroute low altitude chart of the
  United States, L-1 to L-36, measured on its sheet and reviewed. Those
  charts in the chart cycle, each as a tile file of its own, as L-34 is.
  Before them, the cycle's rule for a new edition repaired: a chart whose
  edition number went up while its date stayed is not new.
  Done when: every low chart passes the comparison with GDAL, within the
  memory budget. A run of the cycle on the schedule publishes a set that
  holds them all.

M19 The IFR enroute low charts as one map
  Build: the program merges charts whose full detail is at different zooms.
  They are joined at the finest zoom among them, with the pixels of a
  coarser chart repeated, laid over one another with no blending, and
  averaged down. It takes such charts when the highest zoom that is written
  is no higher than the coarsest chart's full detail. Then the 37 low
  charts of the lower 48 states as one map in parts, as the sectionals are:
  an overview file in the set, with the charts merged at the zooms up to 7,
  and the charts' own tile files for the zooms above it, in an order that
  is written in the chart list and in the manifest. The chart printed at
  the larger scale lies on top.
  Done when: a pair of sample charts of two zooms passes the comparison
  with GDAL in CI. The set holds the overview file, which passed its checks
  within the memory budget, and the manifest names it and the charts'
  order. The overview is the charts' own tile files, laid over one another
  at the finest zoom and averaged down, pixel for pixel. At the zooms
  between, no pixel at a seam is more than 30 % see-through. The accepted
  boundaries are as they were. The owner has seen the seams and the gaps
  that the sheets leave on pages, and has accepted them.

M20 Elevation files in the reader
  Build: `vigeo-format-geotiff` reads a USGS 3DEP elevation file and gives
  its samples as 32-bit floats, with no change to a value. Such a file is
  an image in tiles of 512 pixels, with edge tiles that hold only a part of
  the image. It has one band of 32-bit float samples, LZW with the
  floating-point predictor, a geographic system in degrees, and a "no data"
  value in tag 42113, which is given to the caller and never set to 0. Only
  the full-resolution image is read, never an overview. `vigeo-core` gets a
  float sample type, a band of one value, a geographic system and a "no
  data" value. Nothing else is added to the reader. The tiler does not use
  such a file: `vigeo tile` refuses it, and `vigeo info` prints it.
  Done when: every sample equals GDAL's to the bit for the four files
  USGS_1_n40w078, USGS_1_n40w079, USGS_1_n29w090 and USGS_1_n36w121, read
  whole and in windows, in CI. Every chart passes its comparison with GDAL
  as before, and no tile byte changed. Published on crates.io.
