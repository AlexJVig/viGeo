# viGeo

A Rust tiler that turns FAA raster aeronautical charts (GeoTIFF) into PMTiles
map tiles. MIT-licensed, ported in part from GDAL and PROJ, and structured so
other GDAL functions can be added later as separate crates.

`docs/BRIEF.md` is the source of truth: goal, scope, requirements, pipeline,
crate layout, test strategy and the milestones M0 to M14. Read it before any
work. This file holds the working rules and a short form of the brief's
conventions. Where the two differ, the brief wins.

This is the owner's own open-source project. Only the rules in this file and
the brief apply. Process rules from other projects on this machine do not.

## Working rules

Written by the owner. "I" is the owner, "you" is Claude.

1. docs/BRIEF.md is the source of truth. If you think something in it is
   wrong, say so and wait for my answer before departing from it.
2. One milestone at a time, in order. Stop when the milestone is done.
3. Before coding a milestone, restate its goal, list the files you expect to
   create or change, and name anything you need to verify. Wait for my OK.
4. A milestone is done when its "done when" check passes, tests pass,
   cargo fmt and cargo clippy are clean, CHANGELOG.md has an entry, and you
   have told me what to review.
5. Commit locally in small, clearly described commits. Never push. I review
   and push each milestone myself.
6. When you port code from GDAL or PROJ, put the origin header (template in
   the brief) at the top of that file and update THIRD-PARTY-NOTICES.md in the
   same commit. Check the license header of every source file you port from.
7. Items marked "verify" are unconfirmed. Check them with documentation or a
   small experiment before relying on them, and report what you found.
8. Add no feature, dependency or abstraction that the current milestone does
   not need. Propose it for a later milestone instead.
9. Chart files are large. Never commit them. Keep them in a git-ignored
   testdata folder and fetch them with a script.

## Owner decisions made outside the brief

- The project name is viGeo.
- The "one sectional I know well by sight" in the brief's sample set is the
  Washington sectional: the DC area with the BWI, IAD and DCA Class B
  airspace.

## Milestones

- M0 to M14, in the order the brief gives. CHANGELOG.md gets an entry for each
  finished milestone, so it shows which one is current.
- Thresholds and budgets are set in the milestone the brief names (comparison
  tolerances in M5, the memory budget in M9), not earlier.

## Hard requirements

1. Correct position. Output agrees with GDAL within the tolerance fixed in M5.
2. Bounded memory. Reads are windowed, and a whole chart is never held in
   memory.
3. Pure Rust by default. No C dependencies in the default build, so it
   compiles for Linux, macOS, wasm32, iOS and Android.
4. Parallel by default. It uses all cores without flags.
5. Deterministic. The same input and settings give identical bytes.

## Pipeline

1. Read the chart and its georeferencing.
2. Expand the 8-bit palette to full color before any resampling.
3. Crop the legend and margins.
4. Reproject from the chart's projection to the web map grid (Web Mercator).
5. Cut tiles at the chart's full-detail zoom level.
6. Build the zoomed-out levels by downsampling.
7. Pack everything into PMTiles.

## Crate layout (one Cargo workspace)

| Crate | Job |
|---|---|
| core | shared types and interfaces only |
| format-geotiff | reads charts; implements "raster source" |
| proj | projection math; implements "projection" |
| warp | reprojection and resampling |
| tiles | tile grid and zoom levels |
| format-pmtiles | writes the tile file; implements "raster sink" |
| faa-charts | chart list, crop boundaries, FAA quirks |
| cli | the tiler program |

## Design rules

1. Algorithms depend on interfaces, never on a concrete format.
2. Reads are windowed from day one.
3. Interfaces do not hardcode 8-bit pixels, though only 8-bit is implemented.
4. FAA-specific knowledge stays in faa-charts.
5. Where code is ported, keep GDAL's names for resampling methods and
   georeferencing conventions.
6. Seams exist for input formats, output formats, projections, resampling
   methods and pixel types. Nothing else is abstracted.

Not in scope yet: vector data, cloud storage access, a run-time format
registry, and formats other than GeoTIFF in and PMTiles out. Each gets its own
crate if a need appears.

## FAA input facts

- Each chart is one TIFF at 300 dpi in 8-bit color.
- Only the main body of the chart is accurately georeferenced. The legend and
  margins are not.
- Sectionals use the Lambert Conformal Conic projection.
- Sectionals are reissued every 56 days.

## Licensing

- The repo license is MIT.
- Every file ported from GDAL or PROJ starts with this header:

      // Ported from <project> <version>, file <path in that project>.
      // The original copyright and permission notice follows, as required.
      // <notice copied word for word from the original file>

- THIRD-PARTY-NOTICES.md lists every project that code was ported from, with
  its full license text. It changes in the same commit as the port.
- Check each source file's own header. Most of GDAL is MIT, some files are BSD
  or similar, and bundled libraries such as libtiff and libgeotiff carry their
  own terms.
- The project name must not contain "GDAL". The README says "ported in part
  from GDAL and PROJ" and states that the output is not certified for
  navigation.

## Tests

Every check compares this tiler with GDAL 3.12 or later ("gdal raster
reproject", "gdal raster tile", "gdal raster compare"). GDAL's default
reprojection accepts up to 0.125 pixel of approximation error, so exact
equality is not expected.

1. Position math. The same grid of coordinates must land on the same source
   pixel in both, to a small fraction of a pixel.
2. Pixels. The same resampling method on both sides, compared with a
   tolerance, ignoring the outermost ring of edge pixels.
3. Structure. Both outputs contain the same tiles, zoom range and bounds.
4. Snapshots. Any unexpected change from this tiler's previous output fails.

Sample charts: one in Alaska, one in Hawaii, a terminal area chart, an IFR
enroute chart, and the Washington sectional. The sample set runs on every
change, the full chart set once per chart cycle. Publishing is blocked when
the comparison fails.
