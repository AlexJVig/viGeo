# viGeo

A Rust tiler that turns FAA raster aeronautical charts (GeoTIFF) into PMTiles
map tiles. MIT-licensed, ported in part from GDAL and PROJ, and structured so
other GDAL functions can be added later as separate crates.

`docs/BRIEF.md` is the source of truth: goal, scope, requirements, pipeline,
crate layout, test strategy and the milestones M0 to M20. Read it before any
work. This file holds the working rules and a short form of the brief's
conventions. Where the two differ, the brief wins. CHANGELOG.md gets an entry
for each finished milestone, so it shows which one is current.

This is the owner's own open-source project. Only the rules in this file and
the brief apply. Keep it apart from every other project on this machine, both
ways: nothing of theirs in here, and no trace of this project in theirs.

## Working rules (the owner's words: "I" is the owner, "you" is Claude)

1. docs/BRIEF.md is the source of truth. If you think something in it is
   wrong, say so and wait for my answer before departing from it.
2. One milestone at a time, in order. Stop when the milestone is done.
3. Before coding a milestone, restate its goal, list the files you expect to
   create or change, and name anything you need to verify. Wait for my OK.
4. A milestone is done when its "done when" check passes, tests pass,
   cargo fmt and cargo clippy are clean, CHANGELOG.md has an entry, and you
   have told me what to review.
5. Commit locally in small, clearly described commits. Ask me before each
   push, then run it yourself (changed 2026-11-28). I review each milestone.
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

- Claude runs commands itself; it does not hand them to the owner to run.
  Scratch files go in the git-ignored `.scratch/`, local settings in `.claude/`.
- As thin as possible: every dependency must earn its place. TIFF reading,
  projection math and PNG writing are our own code.
- Others must be able to take single crates and build on them.
- The sectional the owner knows by sight is Washington. Packages are
  `vigeo-<folder>` in the brief's folders; the program's is `vigeo`.
- CI can be read only after a push. Before that it is "not checked".
- GDAL 3.13.3 and PROJ 9.8.1 are the pinned references and the versions
  ported from. Both run from GDAL's official container image (see scripts/).
- NAD83 and WGS 84 count as the same position, with no datum shift. Settled
  in M5: GDAL's reference is made with one named operation that applies no
  shift either. GDAL as shipped shifts by up to 0.9 m where it has a state's
  datum grid.
- The comparison's thresholds, set in M5 with nearest neighbor: positions
  within a millionth of a chart pixel, and no differing pixel. (Since
  2026-12-04 a pixel that is proved to be a tie may differ: see below.)
- The sample chart is edition 99 of the Washington sectional, pinned by date
  and checksum. The FAA's file is also kept, unaltered, as a release file on
  GitHub (tag `sample-chart-washington-99`), and the fetch script falls back
  to it.
- PMTiles (M6): our own writer, written from the specification, with gzip
  directories. The `pmtiles` crate is used by tests only, as an independent
  reader. `vigeo tile` writes one file when the output's name ends in
  `.pmtiles`, and a folder otherwise. The metadata holds the chart's name
  only, until M8 and M12 settle attribution.
- Full detail is the first zoom at least as fine as the raster everywhere:
  12 for a sectional with 256-pixel tiles. The tile size is still open.
  (Since M15 the tiles are 512 pixels by default, and full detail is zoom 11
  for a sectional: see below.)
- Zoom levels (M7): each lower zoom is made from the one above with GDAL's
  `average`, down to the zoom at which the whole chart fits in one tile (5
  for a sectional). There is no option for the zoom range. On their way to
  a PMTiles file the tiles are put in order through a scratch file beside
  it, and that ordering lives in the program. (Since M17 there is one
  option, `--max-zoom`, for the highest zoom that is written: see below.)
- Thresholds for the lower zooms, set in M7: a value may lie above GDAL's by
  at most one for each zoom below the highest, never below it, and never in
  the alpha. GDAL's own tiles, averaged by viGeo, must give GDAL's tiles
  but for means ending in exactly one half.
- The file's size is accepted for now: the lower zooms weigh as much as the
  top one. A smaller tile format is to be taken up with the tile size.
  (Taken up in M15: see below.)
- Cropping (M8): a chart's boundary is limits and cut-outs, as longitudes
  and latitudes, in `crates/faa-charts/charts.txt`. A chart is found by its
  file's name, and a file with an unknown name is tiled whole, with a
  notice. The Washington sectional is cut at its two border lines, 79°W and
  36°N, and has the Norfolk inset cut out. On the north and east it keeps
  all it prints. Only a strip of blank paper at the sheet's edge is cut
  away there. That strip was found while building M8, and the owner
  accepted its cut-out on 2026-12-01.
- The crop is applied to the tile's pixels, not to the chart's before
  reprojecting, which is where the brief's pipeline has it: a pixel of the
  top zoom is kept when its center lies inside the boundary. The thresholds
  stay as they are.
- GDAL's reference is cropped with `gdalwarp -cutline`, which keeps the same
  pixels, one polygon of the boundary after another. `gdal raster clip`
  keeps every pixel the boundary touches, and is not used.
- The crop leaves out the legend, the margin notes, the inset and the parts
  of labels that hang over the border. That is accepted for the tiles, and
  the FAA's line about keeping all notations is taken up again in M12.
- Threads (M9): the standard library's, with no new dependency, and in the
  program only. The crates stay free of threads. The top zoom is made in
  blocks of 8 by 8 tiles: a thread makes a whole block, down to the block's
  own tile three zooms out, and one thread takes the blocks in order. The
  output is the same bytes whatever the number of threads. `--threads` sets
  the number. (Since M15 a block is as many tiles as fit in 2,048 pixels a
  side: 4 by 4 of the default tiles, down to the block's own tile two zooms
  out. See below.)
- The memory budget, set by the owner on 2026-12-01: 256 MB for a sectional,
  by the program's own count, on any machine. For that the program takes at
  most 16 threads by itself, at about 12 MB each. The program counts its
  memory with a counting allocator, the only `unsafe` code outside tests,
  and prints the peak. The ceiling test reads it from the comparison's run,
  which is made on 16 threads. (Since M15, with the default tiles of 512
  pixels: at most 8 threads, at about 21 MB each, and the comparison's run
  is made on 8. See below.)
- The benchmark (`scripts/benchmark.sh`) runs viGeo and GDAL inside GDAL's
  container, on the whole sheet, with all threads and with one. It needs
  Rust's Linux target, which the owner allowed to be downloaded.
- Speed work that was left out on purpose in M9: projection math, where a
  shortcut would cost the pixel-for-pixel match with GDAL, and PNG encoding,
  which belongs with the tile format decision. (Since 2026-12-17 the
  projection math is to change in M13, with no shortcut: see below.)
- The sample set (M10): the Washington, Point Barrow and Hawaiian Islands
  sectionals, the Baltimore-Washington terminal area chart, and the IFR
  enroute low chart L-34, which is the one that shows Washington. All are of
  the edition dated 10/29/2026, pinned by checksum. Every check runs for
  every chart, and CI has one comparison job for each.
- M10 went in two blocks, by the owner's choice: first the three VFR charts
  through every check and into CI, then the IFR chart, which is a tiled,
  full-color, turned file. The reader reads such files since the second
  block.
- A boundary may name the body as a polygon, with a `body` line in
  `charts.txt`, for a body that does not end along lines of longitude and
  latitude. The terminal area chart's body is its black frame, and the
  Hawaiian chart's is the tinted rectangle of a sheet that lies turned.
- Point Barrow keeps its gray part east of 141°W, as printed chart.
- The inset charts and the flyway chart that come in the same zips are not
  tiled or compared. The Samoan and Mariana insets are checked for their
  positions only, as the one chart south of the equator and the one in east
  longitudes.
- The FAA's files for the four new charts are kept as GitHub release files
  too, unaltered, since 2026-12-01, with the owner's go: tags
  `sample-chart-point-barrow-99`, `sample-chart-hawaiian-islands-99`,
  `sample-chart-baltimore-washington-tac-6` and `sample-chart-enr-l34-6`.
  The fetch script falls back to them. Ask again before any other upload.
- Neighboring charts (M11), decided by the owner on 2026-12-02:
  `vigeo tile <chart>... <output>` merges charts. Each chart is reprojected
  and cropped by itself. Where charts overlap, each pixel of the top zoom
  comes from one chart, with no blending: the chart named later lies on
  top, as in GDAL. The lower zooms are averaged from the merged top zoom.
  Charts whose full detail is at different zooms are refused with a
  message. (Since M19 they are merged up to the lowest of those zooms, with
  `--max-zoom`: see below.)
- The neighbor is the New York sectional, of the edition dated 10/29/2026.
  It is the sixth chart of the sample set, with every check of its own. It
  is cut at its two border lines, 77°W and 40°N, and the file's last
  column, which is blank paper, is cut out.
- The merged sample is `washington+new-york`, with New York on top. The
  owner chose that order on 2026-12-02, after seeing both ways in
  pictures (`docs/neighbors.md`). GDAL's
  reference for it is each chart reprojected and cropped as before, then
  `gdal raster mosaic` on the same pixel grid, then tiled. The checks of
  one chart's positions and boundary are passed over for it, and three
  checks of the merging take their place. CI has a comparison job for the
  New York chart and one for the pair.
- The memory budget stays 256 MB for merged charts. The charts that reach
  a block share what a thread may hold, and a chart that does not reach it
  holds nothing meanwhile.
- The FAA's file for the New York chart is kept as a GitHub release file
  too, unaltered, since 2026-12-02, with the owner's go: tag
  `sample-chart-new-york-99`. The fetch script falls back to it. Ask
  again before any other upload.
- The chart cycle (M12), decided by the owner on 2026-12-02. It goes in
  two blocks: first the whole machine, for the six charts that have a
  boundary, then the other 49 sectionals, in groups. A set of tiles is one
  GitHub release for a chart cycle, `charts-<the edition's date>`, with one
  PMTiles file for each chart and a manifest. There is no merged file yet.
- A run asks the FAA for each chart's edition in effect, and publishes only
  when one is newer than what is published, on the day it takes effect and
  not before. Every chart is compared with GDAL, and if one fails, nothing
  is published. A cycle run has no snapshot and no saved GDAL report:
  GDAL's side is made fresh.
- Each tile file's metadata and the manifest name the chart, its edition
  and date and the FAA as the source, say "not for navigation" and what of
  the sheet is left out, and give the address of the FAA's full sheet. That
  is the answer to the FAA's line about keeping all notations.
- The cycle's workflow was turned on in steps, each with the owner's go,
  all on 2026-12-02: by hand only, then the first run that publishes (the
  release `charts-2026-10-29`), then the schedule, once a day at 10:17
  UTC. A run on the schedule publishes by itself when an edition or a
  chart is new. So ask before any run by hand that publishes, and before
  pushing a chart into the cycle. Only its publishing job may write to
  the repo.
- The sheet check (M12), which the owner said to build on 2026-12-02: a
  chart's file must have the size of the file its boundary was measured
  on, and its four corners must lie in the same places, within 0.00001
  degrees. `charts.txt` has a `sheet` line with those numbers for each
  chart. A chart that fails keeps the set from being published until the
  new sheet has been looked at. It cannot see an inset that moved within a
  sheet of the same size and place. The tolerance is Claude's choice.
- `VIGEO_EDITION=<folder>` compares another edition of a chart than the
  pinned one, from `testdata/<folder>/`. Edition 98 of the Washington
  sectional is in `testdata/edition-98/` for that. The owner allowed that
  one download.
- The other sectionals (M12's second block), decided by the owner on
  2026-12-02. They get their boundaries in groups. Every chart gets places
  measured on its sheet, some that must be gone and some that must be
  there. The owner reviews each group before its push, on pages that show
  each sheet with its boundary drawn over it and stay out of the repo. A
  push puts the group into the cycle, and the schedule publishes a whole
  new set the morning after. So ask before each such push. Insets and
  blank paper are cut out, legends and margins are left out, and gray
  parts are kept, without asking each time. A sheet that fits none of
  this goes to the owner. The Western Aleutian Islands sectional was taken
  last, by itself (see below).
- The first group, accepted by the owner on 2026-12-03: Charlotte,
  Cincinnati, Detroit, Atlanta and Jacksonville. With it he accepted how a
  sheet is measured, which is in `docs/cropping.md`. The limits are the
  round values of the border lines. On a side without a border line the
  cut runs three pixels inside the edge of the chart's tint, and a side
  with white on fewer than one line in fifty is left as it is. A frame
  line is cut down its middle. An inset is cut six pixels outside its
  black line. The numbers in these rules are Claude's choice.
- The second group, accepted by the owner on 2026-12-04: Halifax,
  Montreal, Lake Huron, Green Bay, Chicago, St. Louis, Memphis, New
  Orleans and Miami. With it he accepted what the group added to how a
  sheet is measured, which is in `docs/cropping.md`. Print that stands in
  the blank paper is passed over. A panel that lies turned is cut out six
  pixels outside its fitted sides. A frame line that slants is followed.
  A border line may run along a part of the body only: Miami's body is
  not a rectangle, and has a north limit at 28°30'N. The numbers in these
  rules are Claude's choice. He said the same day to push both groups,
  which puts fourteen charts into the cycle.
- The schedule, changed by the owner on 2026-12-04: four runs a day, at
  04:17, 10:17, 16:17 and 22:17 UTC, in place of the one at 10:17 UTC.
  GitHub had started the first two daily runs at 07:10 and 19:11 UTC, and
  none on the day before. The hours are Claude's choice. A run that
  fails sends its mail each time, so up to four times a day.
- The third group, accepted by the owner on 2026-12-04: Omaha, Kansas
  City, Wichita, Dallas-Ft Worth, Houston, San Antonio, Brownsville,
  Cheyenne, Twin Cities and Billings. With it he accepted what the group
  added to how a sheet is measured, which is in `docs/cropping.md`. A
  body may end at a frame line along the south: Twin Cities and Billings
  have no south limit, and keep the strip of chart that is printed
  between their last ticked parallel, 44°30'N, and that line. Where a
  band, a hatch or a line of the chart lies over the tint's edge, so that
  the cut would step out around it by 10 pixels or more, the cut runs
  straight across, over a stretch named by hand. The numbers in these
  rules are Claude's choice. He said the same day to cut five such
  places straight on Montreal and Lake Huron too, which changed two
  boundaries that he had accepted.
- A tie in the pixel check, decided by the owner on 2026-12-04, after one
  pixel of the Kansas City sectional differed from GDAL's. A pixel at
  full detail may differ when the test proves a tie: by viGeo's own
  position math its center falls within a millionth of a chart pixel of
  the line between two chart pixels, and viGeo's color and GDAL's are
  those of the chart pixels at that line. At most 8 pixels of a chart may
  be ties, and that number is Claude's choice. The pixels averaged from a
  tie are passed over at the lower zooms. Merged charts have no such
  allowance, and every other threshold stays as it is.
- The fourth group, accepted by the owner on 2026-12-05: Great Falls,
  Seattle, Klamath Falls, San Francisco, Los Angeles, Las Vegas, Salt Lake
  City, Denver, Albuquerque, Phoenix and El Paso. With it he accepted what
  the group added to how a sheet is measured, which is in
  `docs/cropping.md`. A side may have no line at all: Phoenix's south
  side is cut along the tint's edge. A frame line along the north may
  slant, and a border line may show on a part of a side only. A panel in
  a corner of the sheet is cut out six pixels outside its black line, as
  an inset is: Los Angeles has two. Great Falls, Seattle, Las Vegas and
  Denver end at a frame line along the south, and keep the chart that is
  printed down to it. The land's tint is the edge, in whatever color the
  land is printed. Water, a band or shading that is printed past it goes
  with the paper, and where the cut would step out around it by 10 pixels
  or more, the cut runs straight across, over a stretch named by hand. A
  stretch may also be named so that the chart's own ground is kept where
  the measuring takes it for a band or a line. The numbers in these rules
  are Claude's choice.
- Two changes to accepted boundaries, which the owner accepted with the
  fourth group on 2026-12-05. Ten more places are cut straight: one on
  Twin Cities, and nine on Memphis, Halifax, Lake Huron, Chicago, Kansas
  City, Houston and Great Falls. And the cut-outs of 22 charts were drawn
  again, so that each stays within a pixel and a half of the measured cut
  at the ends of its sides too, also as the program applies it, with
  sides that are straight on the web map. At the end of an east side that
  reaches the border, up to 30 lines without blank paper are passed over
  as print, and the cut runs straight down. Fifteen of the 22 had been
  accepted. The pixel and a half, the 30 lines and the 50 lines within
  which a side counts as reaching the border are Claude's choice.
- The fifth group, accepted by the owner on 2026-12-15: Cape Lisburne, Nome,
  Fairbanks, Dawson, Bethel, McGrath, Anchorage, Seward, Juneau, Ketchikan,
  Kodiak, Cold Bay and Dutch Harbor, the Alaska sectionals. With it he
  accepted what the group added to how a sheet is measured, which is in
  `docs/cropping.md`. Where shading, lines or white ground are printed on
  past the land's tint, the cut follows the line on which the tint itself
  ends, and runs straight where no tint reaches that line, over stretches
  named by hand. Where white ground with print reaches the sheet's edge and
  there is no such line, nothing is cut. A patch of colored land or a city
  area that reaches farther out is kept, and the cut steps around it.
  Bethel, Seward and Cold Bay end at a frame line along the south, Seward's
  with a step, and keep the legend items that are printed on the strip of
  chart above it. The numbers in these rules are Claude's choice. One
  sectional is left, the Western Aleutian Islands.
- The east sides of Phoenix and El Paso, which he had accepted with the
  fourth group, were measured again by the same rule, and he accepted the
  change with the fifth group on 2026-12-15. Phoenix's yellow city area on
  the east side stays.
- The Western Aleutian Islands, the last sectional, planned with the owner
  and accepted by him on 2026-12-16. The FAA's zip holds two charts, West
  and East. Each is a chart of the list, with its own boundary and its own
  tile file: `western-aleutian-islands-west` and `-east`, the third word
  of the `served` line. East lies across the 180° meridian. The chart list
  gives its longitudes as they are, those east of 180 negative, and the
  program places them on the chart's side. Its tiles lie at both edges of
  the web map and are made in two parts. Its file's box and its manifest
  entry give -180 to 180, with the center at the chart's middle. A chart
  that crosses is not merged with another. GDAL's reference for it is one
  reprojection, cropped on the web map taken twice as wide, then cut at
  the map's edge and tiled in two parts. West's west side ends at a frame
  line that runs straight down the file, with the legend west of it: the
  cut runs down the line's middle, with no west limit. Where a north frame
  line stops short of the sheet's edge, the cut runs level to the edge.
  The two sheets overlap from 178°E to West's edge, and each keeps all it
  has. East is the seventh chart of the sample set, with a CI job of its
  own. The owner decided on 2026-12-17 that the work lands now, not after
  the set of edition 100 (2026-12-24), and that the charts of edition 100
  are handled when it comes out. The push of the code, the upload of the
  FAA's zip as release file `sample-chart-western-aleutian-islands-99`,
  and the push of the two charts are each asked for apart.
- The publishing job, changed by the owner's decision of 2026-12-05: it
  takes the tile files one at a time. It makes the draft first. Then, for
  each chart, it takes the chart's tile file from the run, holds it against
  its entry, puts it into the draft and deletes it
  (`scripts/cycle-publish.sh`). The manifest is written from the entries
  when every file is in, and the draft is published last. For that the job
  may read the run's artifacts. It is still the only job that may write.
  The reason: the set of forty-one is 12.25 GB, a runner guarantees 14 GB
  of disk, and fourteen sectionals are still to come. A set of thirty,
  8.13 GB, was published all at once that morning, by the first run on the
  schedule of four a day, as `charts-2026-10-29-2`.
- GDAL's other build, allowed by the owner on 2026-12-05 for one check:
  the pinned image's build for x86-64, a download of 40 MB, is on the Mac
  beside the Arm build. It was taken by its digest, so the tag still names
  the Arm build there and the scripts run as before. It was run emulated,
  to see why the comparison's numbers differ between the Mac and GitHub
  (`docs/comparison.md`). Ask again before any other download.
- Other platforms (M13), planned with the owner and accepted by him on
  2026-12-17. It was built on 2026-12-18, the day M12 was closed, and
  `docs/platforms.md` has what was built and what was compared. It was
  pushed that day when the owner said so, and CI passed on that push: all
  targets build there, and the Washington sectional from the browser's
  build and from the Arm machine has the snapshot's bytes. The
  Raspberry Pi is the 64-bit system, built and tested on GitHub's Arm Linux
  machine. The browser gets the program as it is, built for
  `wasm32-wasip1`, with a small JavaScript host of our own for its files
  and its clock, and one bare page. CI runs that build in Node. The
  library crates are also built for `wasm32-unknown-unknown`. Android and
  iOS are built in CI and not run there. The chart that is compared is the
  Washington sectional, against its snapshot, on the Pi's machine and from
  the browser's build. Not in the milestone: an app, bindings for other
  languages, threads in the browser, 32-bit systems and Windows.
- The same bytes on every platform (M13), accepted by the owner on
  2026-12-17 as two changes together. `crates/proj` gets math functions
  of its own, in place of the standard library's, which give other last
  digits from one system to the next. And the projections work out the
  math of a latitude once for a row of pixels, not once for each pixel.
  That is no approximation, and it changes what M9 left alone. In a scratch
  copy, with both changes and the `libm` crate's functions, all fifty-four
  charts kept their published bytes on the Mac, and the Washington
  sectional took a quarter less time on one thread. A test is to hold the
  checksum of the bits of a fixed grid of positions, so that every platform
  must give the same ones. As built on 2026-12-18: all fifty-six charts of
  the published set kept their bytes, on the Mac and on Linux on Arm, and
  the test is `crates/proj/tests/same_bits.rs`.
- Where those math functions come from, decided by the owner on 2026-12-17
  ("Yes, use the copy"). He had first accepted the `libm` crate, 0.2.16, as
  a dependency, and then found it big for what viGeo needs: 146 files and
  19,676 lines, for twelve functions. So the parts that the twelve need
  are ported into `crates/proj`, for that crate's own use, with the origin
  header and the notice of each file and with THIRD-PARTY-NOTICES.md in
  the same commit, as rule 6 has it for GDAL and PROJ. viGeo gets no new
  dependency, in the program or in the tests. A copy also cannot change
  its last digits with a later version of the crate, which a dependency
  could. The copy reads its tables with bounds checks, where the crate has
  `unsafe` code. It leaves out the part for angles past about 1.6 million
  radians and gives not-a-number there: the projections refuse a longitude
  beyond 10 radians first. `sqrt` and `abs` stay the standard library's,
  as both are exact everywhere. The copy was proved once against the
  crate, bit for bit, in scratch, on 2026-12-18: fifteen functions, with
  twenty million inputs or more for each.
- Two downloads to the Mac, allowed by the owner on 2026-12-17 for M13:
  Rust's standard library for `wasm32-wasip1` and for
  `wasm32-unknown-unknown`. Ask again before any other download. With
  them the program was built for `wasm32-wasip1`, and the library crates
  for `wasm32-unknown-unknown`, as they are, into a scratch folder. The
  program asks its host for 18 calls. Nothing was run.
- The devices for M13's timings, named by the owner on 2026-12-17: an
  iPhone 13 Pro Max, and the simulators of Xcode 27.3, which is on the Mac
  since 2026-12-16. He named no Raspberry Pi and no Android phone. The
  command line there points to the Command Line Tools, so a command must
  name Xcode's folder, and that setting stays as it is. Still open: a
  public page on https for the iPhone, which needs a go of its own. On
  2026-12-18 the page ran in Safari in a simulator, from the Mac's
  localhost. No phone is timed yet. Claude asked on 2026-12-18 whether
  the public page comes now or in M14, and recommended M14. The owner has
  not answered that yet.
- M13 as built, on 2026-12-18. These are Claude's choices, and the owner
  has not reviewed them yet. The Mac has no Node: Bun, which is there,
  runs `browser/run.mjs` in its place, and Node runs it in CI (Node 24
  there, and no older one was tried). The host
  has three calls more than the program's 18, so that cargo's tests of
  `crates/proj` run as wasm. `browser/package.json` only marks the folder's
  files as modules. The page keeps the tile file in the browser's storage
  for the page, has a button that removes it, and offers a file that an
  earlier visit left. The program for Android is linked for API level 21.
  In wasm the program has one thread, and `--threads` above 1 fails there.
- Release 0.1 (M14), planned on 2026-12-21 and accepted by the owner that
  day ("Alright, I approve"). The plan put seventeen decisions to him, each
  with a recommendation. Claude took his answer as the recommended one for
  each, and told him so. The plan is `.scratch/m14/PLAN.md`.
  - Installing is by `cargo install vigeo --locked` from crates.io. 0.1
    has no built programs. All nine crates go to 0.1.0 together, and
    `vigeo-format-pmtiles` and `vigeo-faa-charts` are new there. The crates
    name Rust 1.100, the one version that was tested.
  - Windows is tried once, in the stranger's workflow. Nothing is repaired
    for it in 0.1.
  - The public page is the repo's GitHub Pages. It shows the Washington
    sectional of edition 99: viGeo's tile file beside the tiles of GDAL's
    reference. The tiling page of M13 is on the same site, for the iPhone's
    timing. The page's map libraries come from unpkg, at fixed versions and
    with integrity hashes.
  - The stranger is a workflow on fresh GitHub machines that runs the
    README's own commands, and a helper that reads only the README. The
    README's first example is the sample chart from the repo's release
    file, whose tile file has a known SHA-256.
  - The program gets a notice for a chart whose file is not the sheet its
    boundary was measured on, a message for `--threads` above 1 in wasm, a
    range check on the latitude of origin, `--version`, and "not for
    navigation" in its help text. No tile byte moves.
  - THIRD-PARTY-NOTICES.md gets `libm`'s license file whole, and the
    notices of what a built program holds besides the ported code.
  - Left for after 0.1: the tile size and the tile format, a real
    Raspberry Pi, an older Node, built programs on the release.
  - M14 pushes nothing and publishes nothing before the first cycle run
    that sees edition 100 has been read. A changed sheet is corrected
    first. On 2026-12-21, just before midnight US Eastern time, the owner
    asked for a pull request, with the app's "Create PR". That is his
    request for this push. The commits are on GitHub since 2026-12-22, on
    the branch `claude/m14-release-0.1`, in a pull request into `main`.
    `main` there stays at `ba25427`, and the chart cycle builds viGeo from
    `main`, so the wait holds as before, and what waits for the first cycle
    run that sees edition 100 is the merge of the pull request. The merge
    needs his go, like a push. Claude's advice, not yet his decision: merge
    it as a merge commit, not squashed and not rebased, because the docs and
    the changelog name the commits by their ids, and a squash or a rebase
    would give them new ids or none.
  - Auto-fix for the pull request, decided by the owner on 2026-12-22, just
    after midnight US Eastern time. Claude asked: "Do you want me to turn
    Auto-fix on for pull request 1 of AlexJVig/viGeo?", after saying what it
    means: the app wakes Claude when a CI check fails, and Claude repairs it
    and pushes the repair to this branch without asking each time. He
    answered: "Turn Auto-fix on". It covers a failing CI check, a merge
    conflict with `main` (resolved by merging `main` into the branch, never
    by a rebase or a forced push), and a review comment on the pull request.
    For those, Claude repairs, checks, commits and pushes to the branch
    `claude/m14-release-0.1` without asking first. This is the one exception
    to working rule 5 ("Ask me before each push"), and it holds for this
    pull request only. It does not merge: the merge still needs his go, and
    still waits for the first cycle run that sees edition 100. Every other
    push, each publish, the tag, the page and the "About" box are asked for
    apart, as before. Claude's own limit, which is Claude's choice and not
    his words: a repair that would change a threshold of the comparison, a
    chart's boundary, what a test checks, a snapshot's checksum, or any
    decision of the owner's is not made. Claude stops and asks him.
  - The merge, made by the owner on 2026-12-22. He merged pull request 1
    himself on GitHub, at 13:24 UTC, with "Rebase and merge", before the
    first cycle run that sees edition 100. Since then `main` holds M14, at
    `dcde0a3`, and the chart cycle builds viGeo from it. The files are those
    of the branch at `994e624`, and each of the 22 commits is the same
    change under a new id. The ids that this file, the changelog and
    docs/speed.md name for M14 are the branch's: CHANGELOG.md has both ids
    for each commit. GitHub removed the branch, and the pull request's page
    keeps its commits. What the bullets above, and "M14 as built" below, say
    about `main` at `ba25427` and about a merge that waits was true before
    the merge. Auto-fix was for that pull request, and is over. M14 changed
    neither the cycle's workflow nor its scripts nor the chart list.
    Claude's reading, which is not his words: he decided the merge, and
    nothing else. The publish on crates.io and the tag still wait until the
    first cycle run that sees edition 100 has been read, and a changed sheet
    is still corrected first, because 0.1.0 freezes the boundaries into a
    released program. Each push, the page, the publish, the tag and the
    "About" box are asked for apart, as before.
  - The benchmark is made again on the Mac as it is, with five runs. The
    repo's "About" box gets a text at the release.
  - Each of these is asked for apart, when it comes: each push, turning
    GitHub Pages on, each run that deploys the page, the publish on
    crates.io, the tag with its GitHub release, and the "About" box.
- M14 as built, on 2026-12-21. These are Claude's choices, and the owner has
  not reviewed them yet. The milestone is not finished. The work is on GitHub
  since 2026-12-22, on the branch `claude/m14-release-0.1`, in a pull request
  into `main` that is not merged: 17 commits, `2a2a576` to `fa99fa0`, and
  the commits of docs that follow them, the first of them `2a7453e`. CI passed
  on the pull request, at commit `65f0993`, with all 13 checks. CHANGELOG.md
  has the entry, with what was checked and what was not.
  - The stranger's workflow (`.github/workflows/stranger.yml`) installs the
    program from the commit of the run by default, with `cargo install --git
    <repo> --rev <commit> --locked vigeo`, and from crates.io when its input
    `source` says so. Its input `rust` is Claude's addition. By default the
    workflow gets the newest stable Rust with the README's own line, in an
    empty folder outside the checkout, so that `rust-toolchain.toml` (Rust
    1.100.1) does not choose the Rust. It holds the zip's SHA-256 against the
    README's as well as the tile file's, and the README's value against
    `docs/platforms.md`. Linux on x86-64, Linux on Arm and macOS on Arm must
    pass. Windows is tried once and may fail. The workflow has never run.
  - The crates (`de60c92`, `6998251`). Each crate's keywords and categories
    are from crates.io's own category list. `vigeo-proj` has the keyword
    `web-mercator` and not `proj`, because the crate is not PROJ and not a
    binding to it. `aerospace` for `vigeo-faa-charts` is a judgment. The
    README of `vigeo-faa-charts` no longer lists every sectional by name:
    `charts.txt` has the list. The program's description is "viGeo: turns FAA
    raster charts (GeoTIFF) into PMTiles map tiles. Not for navigation."
    (`b726944`). The workspace's `homepage` is the page's address, and
    docs/release.md puts the page before the publish. `rust-version =
    "1.100"` was not tried against an older Rust.
  - The check on the latitude of origin (`da9596d`) is written from what PROJ
    9.8.1 does in the pinned container: it refuses a size above 90 degrees,
    and accepts 90 and -90. Claude read PROJ's `src/init.cpp` afterwards, at
    the tag 9.8.1, to see where PROJ's rule is: lines 650 to 657 hold it, as
    `if (fabs(PIN->phi0) > M_HALFPI)`. A not-a-number does not fail that test,
    and viGeo refuses it by Claude's choice. Claude did not count the reading
    as ported code, so `crates/proj/src/lcc.rs` keeps the one origin header it
    had, for `lcc.cpp`, there is none for `init.cpp`, and
    THIRD-PARTY-NOTICES.md does not change in that commit. The owner may judge
    that differently.
  - In the program, `version`, `--version` and `-V` print `vigeo 0.1.0`.
    `--threads` above 1 in wasm ends with status 2, before any file is made,
    with one line. The sheet notice is one line on the error stream, with
    status 0 and the same tiles: "`<file>` is not the sheet that the boundary
    of the chart `<chart>` was measured on: `<what differs>`. The crop may be
    wrong for this edition". It uses the file's name as it was given on the
    command line. A file with an unknown name, or a chart with no `sheet` line,
    gets no notice. The sheet check of M12 is still what keeps a set from
    being published.
  - The page: `scripts/page.sh` puts it together in `out/page/`, which git
    ignores, and was run on the Mac only. `.github/workflows/page.yml` runs
    by hand only, and only from `main`, on both of its jobs. The workflow has
    never run.
  - The notices (`8c4e22a`) give the license texts of what a built program
    holds besides the ported code: three crates from outside, Rust's standard
    library 1.100.1, and, for the program built for the browser, the parts of
    wasi-libc that it holds. The list of those parts was made from the
    program for the browser as built on 2026-12-18. The build of 2026-12-21
    has the same C-level names and the same crate names, and its list was not
    made again. A program built for another system is not covered.
  - The benchmark of 2026-12-21 was made twice, and the second run is the
    owner's decision. The first ran on a Mac that other work kept busy, with
    a load average of 89 before the start and 29.98 at the launch. Its times
    were rough. Claude's rule for a repeat, set before any second run: run
    again when all three load averages are below 4, and take the run that
    started at the lower one-minute load. The Mac did not get quiet. The
    owner said "Yes, run it again". At 23:00 the load averages were 20.02,
    29.63 and 37.26, so Claude did not start, and told him. He said "run it
    now" (2026-12-21, about 23:00 US Eastern time). So the second run was
    made at the load there was, with the repo's own script at commit
    `7b0995a`, from 23:04 to 23:37, at 19.41 at the launch. By the rule the
    README takes the second run. In it, with all cores, viGeo took 10.7 s
    and GDAL 12.5 s for the whole sheet into a folder, and the five runs of
    each do not overlap. With one thread they overlap, and the run does not
    tell which is faster. The README says so. The memory figures are steady.
    `docs/speed.md` keeps both runs and the run of 2026-12-01. No benchmark
    has been made on a quiet Mac. A repeat on one is for the owner to ask
    for.
  - The README is 501 lines. A reader who had only the README listed 29
    doubts, and the README answers them. It gives one way to install. Its
    example's third line was run on the Mac, on the chart file that was
    already there. The `curl` and `unzip` lines were not run, because
    fetching the zip is a download.
  - Still to ask for, each apart, when it comes: each push (steps 4 and 11
    of docs/release.md), turning GitHub Pages on and each run of the page's
    workflow, `cargo publish` for
    the nine crates, which cannot be undone and makes `vigeo-format-pmtiles`
    and `vigeo-faa-charts` new names on crates.io, the tag `v0.1.0` with its
    GitHub release, the "About" box, and the push of a boundary if a sheet
    of edition 100 changed. No download to the Mac is planned, and one needs
    a go first. The crates.io token is never Claude's to handle. The merge
    of the pull request stood first in this list until the owner made it, on
    2026-12-22.
- Tile size and tile format (M15). The brief ended at M14. On 2026-12-22 the
  owner said "Let's plan the next milestone", and chose this one from four
  candidates ("Tile size and format"). The plan was written that day, from
  measurements of the seven sample charts and the merged pair at both tile
  sizes. It put eight decisions to him, each with a recommendation. Claude
  asked: "Do you accept the plan with the recommended option for each of the
  eight decisions?" He answered: "As recommended". The plan is
  `.scratch/m15/PLAN.md`, and the measurements are beside it. Nothing of M15
  is built before M14 is closed, by working rule 2. The plan says so, and he
  accepted it with that line.
  - The brief has an entry for M15, with the plan's text.
  - Tiles are 512 pixels by default, and `--tile-size 256` stays. Full
    detail is then zoom 11 for a sectional. The tile size changes no pixel:
    the 512 set is the 256 set regrouped, as measured on all eight sets. It
    changes the files' size by 0.2 %.
  - Each tile is the smallest PNG that keeps every pixel. A tile of 256
    colors or fewer is written with a palette, at 8 bits a pixel, with no
    filter. Any other tile is written in full color, without the alpha when
    every pixel is opaque. It is tried twice, with the filter rule of M4 and
    with no filter, and the smaller one is kept. No pixel changes. There is
    no tile format but PNG, no tile that loses a pixel, and no new
    dependency. Measured: the seven sample charts go from 1,269.5 MB to
    783.9 MB.
  - The memory budget stays 256 MB. At 512 pixels the program takes at most
    8 threads by itself, in blocks of 4 by 4 tiles. At 256 pixels it keeps
    16 threads and blocks of 8 by 8. Measured at 512 pixels, on 8 threads
    with such blocks: 171 to 199 MB over six sets. On 16 threads no size of
    block kept every set under the budget.
  - The rule for the lowest zoom stays: down to the zoom at which the whole
    chart fits in one tile. That zoom keeps its number. Its tile is 512
    pixels, so the 256-pixel picture of a chart is gone.
  - Every threshold of the comparison stays as it is, with the highest zoom
    read as 11 for a sectional.
  - The set in the new form is published by a run of the cycle by hand,
    after CI has passed on the pushed work, and after a run by hand that
    does not publish. Claude asks before the run that publishes.
  - M15 ends with version 0.2.0 on crates.io, for all nine crates.
  - Each of these is asked for apart, when it comes: each push, the run of
    the cycle that publishes, `cargo publish`, the tag `v0.2.0` with its
    GitHub release, and each run of the page's workflow.
  - Not tried when he accepted: the merged pair and the chart that crosses
    the 180° meridian against GDAL at 512 pixels, and any chart of the cycle
    beyond the seven samples. The size of the published set in the new form,
    about 9.5 GB in place of 15.39 GB, is an estimate.
  - What this file says elsewhere about 256-pixel tiles, zoom 12 and 16
    threads was the program as built when the plan was accepted. Since M15
    was built, on 2026-12-22, each of those lines has a note that says what
    M15 changed.
  - The start, decided by the owner on 2026-12-22 ("Start building M15
    now"), on the day he accepted the plan, and with M14 still open. The
    plan's line is that nothing of M15 is built before M14 is closed, unless
    the owner says otherwise. This is the owner saying otherwise. Claude's
    reading, which is not his words: it is an exception to working rule 2
    for M15 only, and it changes nothing of M14. The publish of 0.1.0 and
    the tag still wait until the first cycle run that sees edition 100 has
    been read, and each of M14's steps is still asked for apart.
  - Where M15 is built, which is Claude's choice: on the branch
    `claude/m15-tile-size-format`, cut from `main` at `21f30c8`. `main`
    stays as M14 left it until the owner says that M15 goes there. There
    are two reasons. The chart cycle builds viGeo from `main`, so M15 on
    `main` would put the set of edition 100 into the new form by the
    schedule, before the two runs by hand that the plan has. And 0.1.0 is
    to be published from M14's files.
  - The pull request, asked for by the owner on 2026-12-22, at about 19:00
    US Eastern time, with the app's "Create PR", after he had the report of
    steps 1 to 8. That is his request for this push: the branch
    `claude/m15-tile-size-format` goes to GitHub, in a pull request into
    `main`, ready for review and not a draft. `main` stays as M14 left it,
    and the chart cycle builds viGeo from `main`, so the pull request
    changes nothing that is published. He asked for the pull request, and
    for nothing else: the merge needs his go, or he makes it himself, and
    each later step is asked for apart. Claude's advice stands, and is not
    his decision: no merge before the first cycle run that sees edition 100
    has been read, and before a run of the cycle by hand from the branch
    that does not publish has passed.
  - Auto-fix for pull request 2, decided by the owner on 2026-12-22, at
    about 19:05 US Eastern time. The app showed Auto-fix as on for the pull
    request when it was opened. Claude had not turned it on, and his
    decision for pull request 1 was for that one only. So Claude asked: "Do
    you want Auto-fix to hold for pull request 2 of AlexJVig/viGeo, so that
    I push repairs to the branch claude/m15-tile-size-format without asking
    each time?" He answered: "Yes, Auto-fix holds". It is the same as for
    pull request 1. It covers a failing CI check, a merge conflict with
    `main` (resolved by merging `main` into the branch, never by a rebase
    or a forced push), and a review comment on the pull request. For those,
    Claude repairs, checks, commits and pushes to the branch
    `claude/m15-tile-size-format` without asking first. This is an
    exception to working rule 5 ("Ask me before each push"), and it holds
    for this pull request only. It does not merge: the merge still needs
    his go. A push to the branch that is not such a repair, every push
    elsewhere, each run of the cycle by hand, each publish, the tag and the
    page are asked for apart, as before. Claude's own limit, which is
    Claude's choice and not his words: a repair that would change a
    threshold of the comparison, a chart's boundary, what a test checks, a
    snapshot's checksum, or any decision of the owner's is not made. Claude
    stops and asks him. That holds above all for the snapshots: if a
    machine on GitHub gives other bytes than the Mac, that is a finding for
    him, and not a snapshot to remake.
  - The merge, made by the owner on 2026-12-22. He merged pull request 2
    himself on GitHub, at 00:23 UTC on 2026-12-23 (19:23 US Eastern time on
    2026-12-22), with "Rebase and merge". Since then `main` holds M15, at
    `b6db18f`, and the chart cycle builds viGeo from it. The files are those
    of the branch at `fcf8891`, and each of the 18 commits is the same
    change under a new id. The ids that this file and the changelog name
    for M15 are the branch's: CHANGELOG.md has both ids for each commit.
    GitHub removed the branch, and the pull request's page keeps its
    commits. What the bullets above, and "M15 as built" below, say about
    `main` as M14 left it, about work that is not pushed and about a merge
    that waits was true before the merge. Auto-fix was for that pull
    request, and is over. The first run of the cycle on the schedule that
    finds a new edition, which is due with edition 100 on 12/24/2026, makes
    the set in M15's form and publishes it by itself. The plan's two runs by
    hand, one that does not publish and one that publishes with his go, have
    not been made. CI ran on `main` at `b6db18f`: 12 of its 13 jobs had
    passed by 00:32 UTC, all eight comparisons with GDAL among them, and the
    iOS build was waiting for a machine. Claude's reading, which is not his
    words: he decided the merge, and nothing else. A run of the cycle by
    hand, the change to 0.2.0 with `cargo publish`, the tag and the page are
    asked for apart, as before, and so are M14's publish and tag. 0.1.0 was
    to be published from M14's files. Those are `main` at `21f30c8`, the
    last commit before M15's. How that is done now is open, and it is his
    to decide.
- M15 as built, on 2026-12-22. These are Claude's choices, and the owner has
  not reviewed them yet. The milestone is not finished. Steps 1 to 8 of the
  plan are built, in 16 commits, `8498e03` to `b8216f8`, and the commit of
  the records after them, on the branch `claude/m15-tile-size-format`.
  Nothing is pushed, and nothing has run on GitHub. CHANGELOG.md has the
  entry, with what was checked and what was not.
  - The rule for a block: as many tiles as fit in 2,048 pixels a side, and
    at most 8 by 8. The rule for the most threads: 16 with tiles of 256
    pixels or fewer, 8 with 512, and half as many for each doubling after
    that. The plan fixed both for 256 and for 512 only. Beyond 512 the rule
    does not keep the budget: the Washington sectional held 315.9 MB with
    tiles of 1,024 pixels on 4 threads, and 702.6 MB with 2,048 on 2. The
    README and the docs say that the budget is promised for tiles of 256 and
    512 pixels only. The help text gives about 11 MB a thread at 256 and
    about 21 MB at 512, as measured.
  - `scripts/gdal-tiles.sh` takes the tile size as an argument after the two
    zooms, with no default. `scripts/compare.sh` reads it from viGeo's last
    line.
  - The check of the two tile sizes is check 11 of the comparison. It is
    passed over under `VIGEO_EDITION`, because `scripts/compare.sh` makes
    the set of 256 pixels for the pinned edition only. So a cycle run does
    not make it.
  - In the comparison's tests, three things changed that are not
    thresholds. The memory check's floor is 1 MB, where it was a quarter.
    A picture is 512 pixels wide whatever the tile size. The zoom of a
    chart's whole picture is chosen by blocks of 256 pixels, so that every
    picture keeps its pixels. In `crates/cli/tests/tile.rs`, the test of the
    chart across the 180° meridian looks at rows 674 and 675 of zoom 11,
    and asks for other shares of chart in them than the rows of zoom 12
    had.
  - The plan's figure of 783.9 MB for the seven sample charts was a slip:
    it packed small palettes into fewer than 8 bits a pixel, which the
    accepted rule does not do. The figure as built is 784.2 MB of tiles.
  - The README and the program's README do not name the milestone. They
    say "the earlier form" for tiles of 256 pixels in full color with
    alpha, and define it by its date, "until December 2026". They name no
    version number for either form. The README's sample line is one that
    the Mac printed. Its SHA-256 is said to be "as made on the Mac", with
    the same bytes "expected on every system", until CI has run.
  - Numbers that were measured in the earlier form on GitHub's machines or
    in the browsers are kept in the docs, and named as such. None was made
    up for the new form.
  - Two cells of the row of positions in docs/sample-set.md were stale
    since M13, and are corrected: Point Barrow 1.7e-10 and L-34 1.4e-10 of
    a chart pixel. The owner had accepted that table.
  - `scripts/benchmark.sh` gives GDAL viGeo's tile size, takes viGeo's
    threads from its own last line, and prints a line that starts with
    "wrote: " for each line made in the container. The benchmark was made
    once, with five runs, from 17:13 to 17:34 US Eastern time, at load
    averages of 4.71, 7.37 and 14.37. The rule of M14 for a quiet Mac, all
    three below 4, was not met. The README has that run. It does not say
    whether M15 made viGeo faster: no run of the earlier program was made
    beside it.
  - The tiling page says that the Washington sectional needs about 300 MB
    of the browser's storage. That is worked out from the two files' sizes.
  - The crates' version is still 0.1.0 on the branch. The change to 0.2.0
    is not made. When it is made is open: the plan has 0.2.0 as its step
    12, and 0.1.0 is not published yet.
  - The work was built by helpers and checked by Claude, as the owner asked
    on 2026-12-04. Claude ran the checks again itself before each commit:
    the format check, the lints, all tests, the Washington comparison, the
    benchmark, the browser's build under Bun, and the pages in the browser
    pane.
  - Still to ask for, each apart, when it comes: the push of the branch
    (CI runs on a pull request and on `main` only, so a pull request is
    what makes CI run; he asked for it the same evening, see above), any
    later push to the branch that is not a repair under Auto-fix (see
    above), a run of the cycle by hand from the branch that
    does not publish, M15 on `main`, the run of the cycle that publishes,
    the change to 0.2.0 with `cargo publish`, the tag and the page.
    Claude's advice, not yet his decision: M15 stays off `main` until the
    first cycle run that sees edition 100 has been read, and until the run
    that does not publish has passed.
- Terminal area charts (M16). The brief ended at M15. On 2026-12-22 the
  owner asked: "Is there an M16 step to plan? If so, could we start planning
  here?" Claude put four candidates to him, and he chose this one ("Terminal
  area charts"). The others were regions with a host that a web page can
  read, what 0.1 left, and files that are smaller still. The plan was
  written that evening, from the repo, the FAA's lookup service and the
  headers of the FAA's chart server. No chart file was downloaded for it.
  It put nine decisions to him, each with a recommendation. Claude asked:
  "Do you accept the plan with the recommended option for each of the nine
  decisions?" He answered: "As recommended". The plan is
  `.scratch/m16/PLAN.md`, and what the FAA answered is beside it.
  - The brief has an entry for M16, with the plan's text.
  - The charts are every terminal area chart in the FAA's 30 terminal area
    zip files. The flyway charts that come in the same zip files are not
    tiled.
  - Each chart gets a tile file of its own, as a sectional does. No
    terminal area chart is merged with a sectional in this milestone.
  - A chart's body is its black frame, cut down the line's middle, as on
    the Baltimore-Washington chart. An inset or a panel inside the frame is
    cut out six pixels outside its black line, and blank paper inside the
    frame is cut out. Each chart gets a `sheet` line, and places measured
    on its sheet. A sheet that fits none of this goes to the owner before
    it is measured. The charts go in groups, and the owner reviews each
    group before its push, on pages that stay out of the repo, as for the
    sectionals. What a group adds to the rules goes into `docs/cropping.md`
    and to him with the group.
  - The boundaries are measured on edition 7, dated 12/24/2026. The FAA's
    server had it for all 30 on 2026-12-23 UTC, before it took effect.
  - The lookup. On 2026-12-23 UTC the FAA's lookup service gave no address
    for ten of the thirty: Dallas-Ft Worth, Kansas City, Las Vegas,
    Minneapolis-St Paul, New Orleans, Puerto Rico-VI, Salt Lake City, San
    Diego, San Francisco and St Louis. It answered 404, with the edition's
    number and date and an empty address, and the files were on the chart
    server. The cause is not known. When the service gives no address,
    `scripts/cycle-look.sh` is to build it from the edition's date, the
    kind's folder and the zip file's name. The address counts only once the
    chart has been fetched from it, as before.
  - The sample set and CI stay as they are, with the one terminal area
    chart. A second one is proposed only if a sheet needs code that no
    sample covers.
  - M16 ends with a version on crates.io, the next one after M15's, for all
    nine crates, because the boundaries are part of the program.
  - The start. The download, the survey and the measuring may start when
    the owner says so, with M14 and M15 still open, on a branch. Nothing of
    M16 is pushed before the first cycle run that sees edition 100 has been
    read.
  - The start, and the download, decided by the owner on 2026-12-22, the
    evening he accepted the plan. Claude asked: "Do you want me to start M16
    now and download the 30 terminal area zip files of edition 7 (851 MB)
    from the FAA into the git-ignored testdata folder?" He answered: "Yes,
    start". So M16 is built with M14 and M15 still open, which is an
    exception to working rule 2 for M16 only, and it changes nothing of
    M14 or M15. That go is for that download only: ask again before any
    other download.
  - Where M16 is built, which is Claude's choice: on the branch
    `claude/m16-terminal-area-charts`, cut from `main` on the Mac at
    `f1f768b`. The chart cycle builds viGeo from `main`, so a chart reaches
    the cycle only when its group goes to `main`, with his go. The zip
    files are in `testdata/tac-edition-7/`, one folder for each zip file.
  - Each of these is asked for apart, when it comes: the download of the
    30 zip files of edition 7, which are 851.4 MB together, each push, any
    run of the cycle by hand, `cargo publish` and the tag, any other
    download, and any upload of an FAA file as a release file. A push of a
    group puts its charts into the cycle, and the schedule publishes a
    whole new set after it.
  - Not known when he accepted, because no file was fetched: what each zip
    holds, and so how many charts there are, whether every chart is of the
    kind the reader takes, whether every body has a black frame on four
    sides, each chart's zoom of full detail and memory, and the tiles'
    size. About 1.6 GB of tiles for the 30 zip files is an estimate from
    one chart. That three zip files hold two terminal area charts each is
    from Claude's memory, and was not checked.
  - Not in the milestone: the flyway charts, helicopter charts, the Grand
    Canyon chart, the Caribbean charts, the IFR charts, a file for a
    region, and a host for the tiles.
- M16's survey, made on 2026-12-22, after the download. These are Claude's
  findings and choices, and the owner has not reviewed them yet. Nothing is
  measured, tiled or compared. `.scratch/m16/NOTES.md` has the survey, with
  a table that has a row for each chart.
  - The 30 zip files came whole, 851.4 MB, each with the size the server's
    headers gave. They hold 34 terminal area charts, not 33: four zip files
    hold two each. Anchorage-Fairbanks holds Anchorage and Fairbanks,
    Denver holds Denver and Colorado Springs, Seattle holds Seattle and
    Portland, and Tampa-Orlando holds Tampa and Orlando. So 33 charts are
    new, and the cycle would have 89. They also hold 21 flyway charts, and
    two pictures with no position, which are not charts to tile.
  - All 34 are of the kind the reader takes: 8-bit with a palette, Lambert
    Conformal Conic, about 21.17 m a pixel.
  - Every body has a black frame on all four sides. That is from a count of
    dark pixels along rows and columns, and from pictures where the count
    did not make out a side. 33 frames are rectangles on the sheet. A side
    may slant in the file, by up to about 30 pixels along its length. The
    frame of Colorado Springs runs along meridians and parallels at whole
    minutes: 105°31'W, 103°29'W, 39°16'N and 37°48'N. (The measuring found
    otherwise for Colorado Springs, and found a curved side on Seattle:
    see "M16's measuring" below.)
  - Maps inside the body: the Florida Keys inset on Miami, with a stepped
    outline, and on Puerto Rico-VI the Isla Mona inset and three route
    diagrams with text panels beside them.
  - A white box with the key of ground tints is printed inside the body of
    23 of the 34 charts, with no black line around it: Atlanta,
    Baltimore-Washington, Boston, Charlotte, Cincinnati, Cleveland, Colorado
    Springs, Dallas-Ft Worth, Denver, Kansas City, Las Vegas, Los Angeles,
    Memphis, Miami, New Orleans, Orlando, Philadelphia, Phoenix, Pittsburgh,
    Portland, Puerto Rico-VI, St Louis and Tampa. On the other 11 it is in
    the margin. The accepted boundary of the Baltimore-Washington chart
    keeps its box, with no cut-out, and neither the chart list, the docs nor
    the changelog name it. Bethel,
    Cold Bay and Seward keep a tint key too, on their strips, as the owner
    accepted with the fifth group. The plan's rule cuts a panel at its black
    line, and these boxes have none. (Not so for Charlotte's box: see
    "M16's measuring" below.)
  - The boxes are kept, decided by the owner on 2026-12-22. Claude asked:
    "Do you want the white boxes with the key of ground tints kept on every
    terminal area chart, as on the Baltimore-Washington chart today?" He
    answered: "Keep the boxes". So no chart gets a cut-out for its box, and
    the accepted Baltimore-Washington boundary stays as it is. Claude's
    reading, which is not his words: the decision is for the key of ground
    tints. A white panel of another kind, such as the text panels beside
    Puerto Rico-VI's route diagrams, still goes to him.
  - By arithmetic, and not by a run: full detail is zoom 11 for Anchorage
    and Fairbanks, and zoom 12 for the other 32.
  - The groups, which are Claude's choice: 1, Boston, New York,
    Philadelphia, Pittsburgh, Charlotte and Atlanta. 2, Cleveland, Detroit,
    Cincinnati, Chicago, St Louis, Kansas City, Minneapolis-St Paul, Memphis
    and New Orleans. 3, Dallas-Ft Worth, Houston, Tampa, Orlando and Miami.
    4, Denver, Colorado Springs, Salt Lake City, Las Vegas, Phoenix, Los
    Angeles, San Diego, San Francisco, Seattle and Portland. 5, Anchorage,
    Fairbanks and Puerto Rico-VI.
  - Claude's choice for Colorado Springs: four limits at those whole
    minutes, as a sectional's border lines have, in place of a `body`
    polygon, checked against the lines. It goes to the owner with group 4.
    (Dropped after the measuring: it gets a `body` polygon. See below.)
  - Puerto Rico-VI goes to the owner with pictures before it is measured:
    the text panels beside its route diagrams have no black line of their
    own that Claude could see, so the plan's rule does not say where to cut
    them.

- M16's measuring, and the first group as built, on 2026-12-22. These are
  Claude's findings and choices, and the owner has not reviewed them yet.
  `docs/cropping.md` has how a frame is measured, under "The terminal area
  charts", and `.scratch/m16/NOTES.md` has the rest.
  - The first group is in the chart list, on the branch, in two commits,
    `caeca6f` and `1ed63e0`: Boston, New York, Philadelphia, Pittsburgh,
    Charlotte and Atlanta. The list has 62 charts. Nothing is pushed, so
    the cycle on GitHub does not have them. Each of the six was tiled from
    its file of edition 7 and compared with GDAL on the Mac
    (`VIGEO_EDITION=tac-edition-7 scripts/compare.sh <chart>`): every check
    passed, with no pixel that differs at zoom 12, and the sample chart's
    snapshot did not change. Not checked: the six on GitHub's machines,
    `scripts/cycle-chart.sh` for them, a real run of the lookup with them,
    and the cycle's workflow with more than 56 charts.
  - The frames of the 33 new charts are measured, but for Seattle's south
    side. Helpers measured them, with a script that follows the black line
    at a station every 25 pixels and fits a straight line to each side.
    Claude checked each frame with programs of its own, which share no code
    with that script. The numbers in the measuring and in the checks are
    Claude's choice. The script, the checks and the pages for the owner's
    review are in `.scratch/m16/`, and stay out of the repo.
  - Charlotte's box of ground tints has a thin black line along its north,
    east and south sides. The survey had said that no box has one, and the
    owner said "Keep the boxes" on those words. Claude keeps Charlotte's
    box, by his decision as he worded it, and tells him. The other 22 boxes
    have no line on any side, by a count on each sheet.
  - Colorado Springs gets a `body` polygon like the others, not four
    limits. Its west side is on 105°31'W, within a fifth of a pixel. Its
    east side lies 1.4 pixels west of 103°29'W along its whole length. Its
    north and south sides are straight on the sheet, and the parallels bow
    23 pixels away from them at the middle.
  - Seattle's south side is a curve: its black line follows the parallel
    of 46°45'N. The other three sides are straight. Claude's reading: the
    plan's rule holds, and the body follows the line. It goes to the owner
    with group 4, as an addition to how a sheet is measured.
  - The survey's rough place for a side was wrong three times: Miami's
    south side and Anchorage's, where it was a line of the scale bars, 30
    pixels below the frame, and Cincinnati's north side. The measuring has
    three tests against a wrong line, which are in `docs/cropping.md`.
  - On six sides two readings of the line differ by half a pixel: Detroit
    north and south, Memphis north and south, Salt Lake City east and
    Portland west. The line has a row of gray pixels at one edge, which
    counts as the line when dark is 110 or less, and not when it is 90 or
    less. The boundary uses 110, the reading that the accepted
    Baltimore-Washington boundary was held against. (A later count over
    every side found 17 such sides: see "M16's fourth group" below.)
  - A `served` line's zip name is written as the FAA's lookup service
    gives it, and for a chart that the service gives no address for, as
    the FAA's server answered to, because `scripts/cycle-look.sh` builds
    the address from that name.
  - The charts of a two-chart zip file get the third word on their
    `served` lines, as the two Western Aleutian Islands charts have. For
    the comparison on the Mac, `testdata/tac-edition-7/` has links for
    them: `tampa-tac`, `orlando-tac`, `anchorage-tac`, `fairbanks-tac`,
    `colorado-springs-tac` and `portland-tac`.
  - Miami's Florida Keys inset is measured: a black line with six corners,
    cut out six pixels outside it. Along one of its sides the line is
    black for a short stretch and is printed in blue for the rest, and the
    cut runs straight on. It goes to the owner with a picture, with
    group 3.
  - Puerto Rico-VI is not measured beyond its frame. A page shows four
    ways to cut out its three route diagrams and their text panels, and
    the owner decides. Claude's advice: each diagram with its text panel
    as one piece.
  - Puerto Rico-VI's route diagrams, decided by the owner on 2026-12-22.
    The chart has three route diagrams inside its frame. Each has a white
    text panel beside it, and the panels have no black line. Claude put
    four ways to him: A, each diagram and each panel cut out by itself.
    B, the diagrams only, with the panels kept. C1, each diagram with its
    panel as one piece, and the strip of chart between them too. C2, all
    three diagrams and panels as one block. Claude recommended C1 and
    asked: "Which way do you want for the route diagrams and text panels
    on the Puerto Rico-VI chart: A, B, C1 or C2?" He answered: "Way C1".
    Claude's reading, which is not his words: the Isla Mona inset is cut
    out six pixels outside its black line, by the plan's rule. The box
    with the key of ground tints stays, by his "Keep the boxes". The
    boxed notes that are printed on the chart's own ground stay, as
    chart. Where a piece's side is a diagram's black line, the cut runs
    six pixels outside it. Where it is the edge of a panel's white, how
    far outside the cut runs is Claude's choice, and goes to him with
    the chart's page.
  - The second group is in the chart list too, on the branch, in commit
    `399aaa5`: Cleveland, Detroit, Cincinnati, Chicago, St Louis, Kansas
    City, Minneapolis-St Paul, Memphis and New Orleans. The list has 71
    charts. Each of the nine was tiled from its file of edition 7 and
    compared with GDAL on the Mac, by a helper and again by Claude: every
    check passed, with no pixel that differs at zoom 12, and the sample
    chart's snapshot did not change. `docs/cropping.md` has the group, under
    "The second group". The same is not checked as for the first group.
    Nothing is pushed.
  - What the second group's sheets showed, which the owner has not seen
    yet. Cincinnati's frame is not a rectangle in the file: its north side
    slants by 31.21 pixels and its south side by 3.03 the other way, and
    each side is a straight line. Print of the chart lies over the frame's
    line in places, and some of it reaches past the line into the margin:
    a symbol on Detroit's south side and one on Memphis's west side. The
    cut runs straight through, and the part outside is left out, as with a
    label that hangs over a sectional's border line. That is Claude's
    reading of the plan's rule.
  - A fault in what Claude wrote for the first group, corrected with the
    second: `docs/cropping.md` said that the lines of two sides meet at a
    corner and stop there. On Baltimore-Washington, Boston, Detroit,
    Cincinnati and Kansas City the west line goes on below the south-west
    corner, as the west edge of the first box of the scale bars. A picture
    of each of the five corners shows the chart ending at the measured
    south side. No boundary changed.
  - Still to ask for, each apart, when it comes: the push of each group,
    which waits for his review of it and for the first cycle run that sees
    edition 100, any run of the cycle by hand, any other download,
    `cargo publish` and the tag.
- M16's third group, and Anchorage and Fairbanks, as built on 2026-12-22.
  These are Claude's findings and choices, and the owner has not reviewed
  them yet. `docs/cropping.md` has them, under "The third group", "The
  fifth group" and "Stretches off the middle".
  - Seven more charts are in the chart list, on the branch, in commit
    `0190386`: Dallas-Ft Worth, Houston, Tampa, Orlando and Miami, which
    are the third group, and Anchorage and Fairbanks, two of the three
    charts of the fifth. The list has 78 charts. The documents are commit
    `7d5e0ba`. Each of the seven was tiled from its file of edition 7 and
    compared with GDAL on the Mac, by a helper and again by Claude: every
    check passed, with no pixel that differs at full detail, and the
    sample chart's snapshot did not change. Full detail is zoom 12 for the
    five, and zoom 11 for Anchorage and Fairbanks, as the survey's
    arithmetic had it. The same is not checked as for the first group.
    Nothing is pushed.
  - Miami's Florida Keys inset was measured twice. The first measuring ran
    the cut-out level along the inset's north and south sides. Claude's
    check of every pixel of the cut-out's sides found that the inset's
    black line steps by one pixel on each of them, so that the cut ran
    five pixels outside the line along 1,099 columns of the north side and
    1,316 of the south side. A straight line was then fitted to the line's
    outer edge on those two sides, as the accepted rule has it for a panel
    that lies turned, and the cut-out runs six pixels outside the fitted
    lines. The first version was never committed. Strips of chart lie
    between the cut-out and the frame's east and south sides, 53 and 48
    pixels wide, and are kept.
  - What the seven sheets showed besides. On Orlando the ground round
    Disney World is printed white, inside a blue ring, with the chart's
    roads, lakes and obstructions on it: Claude kept it as chart, by a
    look at a picture, and it is no panel. Anchorage's frame is not a
    rectangle in the file: its east side slants by 19.28 pixels and its
    west side by 4.69, the same way. On Anchorage and Fairbanks the
    frame's west line goes on below the south-west corner, as the edge of
    the scale bars' boxes, as on five charts before.
  - Stretches off the middle. A third look took every side of the charts
    measured so far in stretches of 250 columns or rows. Colorado Springs
    and Seattle were not in it yet. On twelve stretches the frame's line
    lies 0.61 to 0.81 of a pixel from the fitted line at the median: five
    on the first group's charts (Boston, Charlotte and Philadelphia), four
    on the second's (Cincinnati and Detroit), two on Dallas-Ft Worth and
    one on Anchorage, where the east line steps by two pixels and the
    slant asks for one. On two of them the cut runs beside the line's
    black at many places: at 193 of 248 rows of Philadelphia's west side,
    where the line is one pixel wide, and at 115 of 483 rows of
    Anchorage's east side, at most 0.29 of a pixel from the black.
    Claude's choice: the frames stay as the fitted straight lines, because
    the measuring lets a station lie up to a pixel from its line. Nine of
    the twelve are on charts of groups 1 and 2, which are committed and
    which he has not reviewed yet. They go to him on the groups' pages.
  - Puerto Rico-VI's four cut-outs are measured by way C1, and its entry
    is prepared as text, in `.scratch/m16/group5/puerto-rico/c1/`. Along a
    diagram's black line the cut runs six pixels outside the line, and
    along the edge of a panel's white six pixels outside the white. The
    six for the white is Claude's choice. A piece is the diagram with its
    strip, joined with the panel, and where the two parts' cuts differ at
    an end, the cut steps there. It is not in the chart list yet. (It is
    in the list since the commit named below.)
- M16's fourth group, and Puerto Rico-VI, as built on 2026-12-22. These
  are Claude's findings and choices, and the owner has not reviewed them
  yet. `docs/cropping.md` has them, under "The fourth group", "The fifth
  group" and "Two readings of a line".
  - Eleven more charts are in the chart list, on the branch, in two
    commits, `db3b3e0` and `d701b75`: Denver, Colorado Springs, Salt Lake
    City, Las Vegas, Phoenix, Los Angeles, San Diego, San Francisco,
    Seattle and Portland, which are the fourth group, and Puerto Rico-VI,
    the third chart of the fifth. The list has 89 charts, and all 34
    terminal area charts are in it. The documents are commit `dfa4f9e`.
    Each of the eleven was tiled from its file of edition 7 and compared
    with GDAL on the Mac, by a helper and again by Claude: every check
    passed, with no pixel that differs at zoom 12, and the sample chart's
    snapshot did not change. The same is not checked as for the first
    group. Nothing is pushed.
  - Seattle's south side is a curve, and the body follows it: a parabola
    fitted to the line's stations, and 12 straight pieces with their
    corners on it. That is an addition to how a sheet is measured, and it
    goes to him with the group.
  - Colorado Springs has a `body` polygon. Its east and west sides run
    along meridians and slant by 85.65 and 85.33 pixels in the file. The
    survey's "up to about 30 pixels" was wrong for it. The west end of its
    north side is the largest stretch off the middle: a whole pixel, over
    250 columns.
  - On Denver the printed parallel of 39°15'N runs inside the south side
    of the frame, 8 to 36 pixels from it, and the printed meridian of
    103°45'W inside the east side, 20 to 106 pixels from it. The frame is
    the outer line. A helper's note had the parallel meet the frame.
    Claude's arithmetic and pictures corrected that before it reached a
    document.
  - Las Vegas has a strip and a band without tint inside its body, with
    the chart's lines and print across them. The strip is 36 or 37 columns
    wide and runs down the sheet from row 1037 to nine rows from the
    frame's south side. The band runs east from the strip's top end to
    ten columns from the frame's east side. They are the west and north
    edges of the south-east part of the body, about 1,130 columns by
    4,980 rows. They are kept as chart. What they come from is not known.
    Claude's first count, and the review page's first, had found the
    strip on its last 1,300 rows only.
  - Two readings of a line, on more sides than was said. A count over all
    136 sides finds 17 on which a row of pixels at one edge of the frame's
    line is dark at 110 or less and not at 90 or less, so that the two
    readings put the line's middle half a pixel apart. The documents had
    named four, on Detroit and Memphis, and this file six. The boundary
    uses the reading at 110, as before, and no boundary changed. Eleven of
    the seventeen are on charts of groups 2 and 3, which are committed.
    Read at 90, four of the fourteen stretches off the middle lie less
    than six tenths off.
  - Puerto Rico-VI is cut by way C1, with four cut-outs: the Isla Mona
    inset and the three pieces. Along a panel's white the cut runs six
    pixels outside the white, which is Claude's choice. The names of the
    three diagrams are printed above them, outside the cut-outs, and stay
    on the tiles above the holes. That goes to him with the chart's page.
  - The test of the terminal area charts holds a list of corner counts for
    each chart's cut-outs, where it held one number.
  - CHANGELOG.md has the entry for M16, with what was checked and what
    was not. Still open in M16: his review of the five groups, on the
    pages, the version, each push, a real run of the lookup, and the
    cycle's workflow with 89 charts. (His review and the run of the
    lookup came on 2026-12-23: see below.)
- M16, the owner's review of the pages, on 2026-12-23. Claude told him
  that the pages of all five groups were ready, listed what the pages put
  to him to judge, and asked: "Do you accept the five groups of terminal
  area charts as the pages show them?" He answered: "I reviewed everything
  from your htmls". Claude's reading, which is not his words: he has read
  the pages of the five groups, and he named nothing to change. He did not
  say that he accepts the groups, and he gave no answer on the items that
  the pages put to him: the straight sides, the two readings of a line,
  Seattle's curve, Charlotte's box, and the six pixels outside the white
  of Puerto Rico-VI's panels. So no group was recorded as accepted then,
  and Claude asked him once more, in one question. He accepted the groups
  the same day: see below. Nothing is pushed.
  - The lookup with 89 charts, run by Claude that day at about 16:15 UTC,
    from the branch. `scripts/cycle-look.sh` asks the FAA's lookup service
    only, and fetches no chart. It got an edition for each of the 89
    charts: the sixth, of 10/29/2026, for the 34 terminal area charts,
    which was the one in effect. The service gave no address for ten of
    them, the same ten as for the seventh edition, and the script built
    each. Each of the ten built addresses answered with status 200 and a
    zip file's length, by its headers. No file was fetched.
  - The cycle on GitHub, read that day: its runs on the schedule passed,
    the last one at 11:28 UTC, with no new edition yet. The publishing job
    took 13 minutes and 34 seconds for the 56 charts on 2026-12-18, and
    its limit is 45. With 89 charts it has not run.
  - The boundaries are measured on the seventh edition, which takes
    effect on 12/24/2026. Until then the FAA serves the sixth. A push of a
    group before that day would have the cycle tile the sixth edition's
    files, and the sheet check would hold back any whose sheet differs.
- The terminal area charts, accepted by the owner on 2026-12-23: the five
  groups, which are the 33 new charts. Claude asked: "May I record the five
  groups as accepted, with my choices as the pages show them (straight
  sides, the reading at 110, Seattle's curve, Charlotte's box kept, six
  pixels outside the white on Puerto Rico-VI)?" He answered: "Yes,
  accepted". With the groups he accepted what they added to how a sheet is
  measured, which is in `docs/cropping.md`, under "The terminal area
  charts". A frame's side is a straight line fitted to the black line, cut
  down its middle, and it stays straight on the fourteen stretches where
  the line lies 0.61 to 1.00 of a pixel off it. Where two readings of a
  line differ by half a pixel, the boundary uses the reading at 110. A side
  whose black line is a curve is followed: Seattle's south side.
  Charlotte's box with the key of ground tints is kept, with the black line
  it has. On Puerto Rico-VI the cut runs six pixels outside the white of a
  text panel. The numbers in these rules are Claude's choice.
  - Claude's reading, which is not his words: he accepted the boundaries of
    the 33 charts as the pages show them. So the acceptance also holds for
    what the pages put to him besides the five items of the question:
    Miami's Florida Keys inset, the strip and the band without tint on Las
    Vegas, the boxed note on San Francisco, the white ground round Disney
    World on Orlando, and the names of Puerto Rico-VI's three diagrams,
    which stay on the tiles above the holes.
  - What the M16 bullets above say about choices that he has not reviewed,
    and about things that go to him with a group, was true before that
    answer.
  - He accepted the boundaries, and nothing else. Each push, any run of the
    cycle by hand, the version on crates.io with `cargo publish` and the
    tag, and any other download are asked for apart, as before. Nothing of
    M16 is pushed before the first cycle run that sees edition 100 has been
    read. Nothing is pushed.
- The set on a host, and a first region (M17). The brief ended at M16. On
  2026-12-23 the owner asked: "Is it pushed? Any next milestone?" Claude
  put four candidates to him, and he chose this one ("Regions with a
  host"). The others were what 0.1 left, files that are smaller still, and
  more kinds of chart. The same day he told what a web app that reads the
  tiles needs from the set and from its host, and that the host is a
  Cloudflare R2 bucket. The plan was written that day, from that, from the
  providers' own pages, from the FAA's lookup service and from a merge of
  37 sectionals on the Mac. No chart file was downloaded for it. It put ten
  decisions to him, each with a recommendation. Claude asked: "Do you
  accept the plan with the recommended option for each of the ten
  decisions?" He answered: "As recommended". That plan is
  `.scratch/m17/PLAN-first.md`, and the helpers' results are beside it.
  (He changed it the same day: see the next bullet. The lines below are
  the first plan as he accepted it. Of them, the upload, the folder for a
  set and the fixed address, the two sets that are kept, the three steps
  of turning the upload on and the one file for the region are gone.)
  - The brief has an entry for M17, with the plan's text. (Since the
    second plan it has that plan's text.)
  - It goes in two blocks: first the set on the host, then the sectionals of
    the lower 48 states as one tile file. He reviews block 1 before block 2
    starts.
  - The cycle's publishing job uploads each set to a storage bucket, beside
    the GitHub release, which stays. The repo names no bucket: the
    endpoint, the bucket's name and its public address are repository
    variables, and the access key is a repository secret. The owner makes
    the key, limited to that bucket, and stores it himself. Claude never
    handles it. The program itself does not learn cloud storage, which the
    brief has as not in scope: the upload is the workflow's, with an S3
    tool.
  - A set lies in a folder named as its release is without `charts-`. A
    tile file never changes under its address. `manifest.json` at the
    bucket's root is the newest set's manifest, with each file's path
    naming its folder, and is the one fixed address. It is written last,
    after a check of the set at its public address.
  - The job keeps the newest two sets in the bucket and removes the others.
  - Each chart's entry in the manifest gets `kind`, `effectiveDate` and
    `expiryDate`. The last is the date of the next edition, from the FAA's
    lookup service. A chart for which the FAA gives none fails the run. No
    field that the manifest has today is renamed or removed.
  - The upload is turned on in three steps, each with his go: a run by hand
    that uploads and does not switch, then a run that switches, then the
    schedule.
  - The first region is the lower 48 states: 37 sectionals as one file,
    beside the charts' own files, named in a new list `regions[]` of the
    manifest. Alaska and a region of terminal area charts come later.
  - Where two charts overlap, one order decides, written in the chart list
    and held by a test. It follows his choice for Washington and New York,
    the chart whose own ground it is, for every pair that allows it. He
    reviews the seams on pages before the region is published. If he
    rejects them, each chart gets the lines of its own ground for merging.
  - A region is checked against the charts' own tile files, which GDAL has
    checked in the same run, and each lower zoom against the zoom above.
    The merged pair stays in CI against GDAL's mosaic.
  - The memory budget stays 256 MB for a region. What does not fit comes
    back to him.
  - Measured for the plan on the Mac, from the files of edition 99: the 37
    sectionals merged, with the program as it is and in a draft order, are
    one file of 6,447.8 MB, with zooms 2 to 11, made in 345 s on 8 threads.
    The program held 345.1 MB at most, which is over the budget. 92 pairs
    of the 37 overlap, and no order puts the chart whose own ground it is
    on top everywhere: with the best one found, 35,464 km², 0.34 % of the
    region, show the other chart. Nine of Alaska's fifteen sectionals that
    do not cross the 180° meridian have their full detail one zoom lower
    than the other six, so the program refuses to merge them.
  - Each of these is asked for apart, when it comes: the start of the
    building, each push, the run that uploads and does not switch, the run
    that switches, the schedule taking it over, any download, and the
    version. Nothing of M17 is pushed before M16 is on `main` and a set of
    89 charts has been published as a release.
  - Not known when he accepted: whether the bucket's public address answers
    a request for a range with the headers a web page needs, how long an
    upload of 11 GB takes from a runner, which S3 tool a runner has, how
    much disk a runner really has (the region needs about 15.5 GB at its
    peak, and 14 GB is guaranteed), what grows in memory with the number of
    charts, and what the app does with a region file. Everything about the
    hosts is from reading, and nothing was tried live.
  - Not in the milestone: a region for Alaska, a region of terminal area
    charts, the app, a domain for the bucket, and any host but the bucket.
  - This record and the brief's entry are one commit on the branch
    `claude/m16-terminal-area-charts`, where the work tree stood. It
    changes no code. Where M17 is built is settled when he says to start.
- M17 changed: no upload, and the lower 48 in parts. All of it on
  2026-12-23, after the owner had accepted the first plan. Claude had
  restated block 1 and named "an S3 tool" for the upload. He said: "What
  do you mean by S3 tool? And why do you need access from viGeo to the
  bucket? It's not up to you to serve it. viGeo is just a public tool that
  is used by other sessions." Claude told him that it takes those words as
  his decision: the upload is out of viGeo. Claude also told him that a
  GitHub release file may be at most 2 GiB, so that viGeo has no place to
  publish one file of 6.45 GB. He asked: "Is the merged map really
  essential, to us?" Claude answered that it is not. He said: "What a
  dilemma... I guess for maximum utility, a user WOULD want to zoom out
  seamlessly and then zoom in again in another end of the country. But
  then, even if we keep the merged continental map, having the user
  download 6 gigs each time... maybe the right approach would be to serve
  the user on a zoomed out view with a less detailed map?" Claude proposed
  a small overview file for the zoomed-out view, and the charts' own files
  for the detail. He said: "In that case, I'm tilting towards saving it in
  parts. And just plan it so that transitions between parts are seamless."
  The plan was written again that day, with a measurement of the seams of
  all 37 sectionals. It put four decisions to him, each with a
  recommendation. Claude asked: "Do you accept the plan with the
  recommended option for each of the four decisions?" He answered: "As
  recommended". The plan is `.scratch/m17/PLAN.md`.
  - The brief's entry for M17 has the second plan's text, under the name
    "The lower 48 states as one map, in parts".
  - Gone from M17: the upload to a bucket, the folder for each set and the
    fixed address, the removal of old sets, and the three steps of turning
    the upload on. A set is the GitHub release, as before. Claude's
    reading, which is not his words: viGeo holds no key and names no
    bucket and no host, and putting a set on a host is for a session of
    the project that serves the tiles. Do not plan access to a host into
    viGeo again.
  - The parts (decision 1): an overview file,
    `lower-48-overview.pmtiles`, which holds the 37 sectionals merged, at
    the zooms up to the overview's top zoom, and the charts' own tile
    files, unchanged, for the zooms above it. There is no merged file
    with every zoom. The way he did not take: the merged map cut into
    files by area, each with every zoom.
  - The overview's top zoom is 7 (decision 2). Measured from edition 99:
    zooms 2 to 7 are 118 MB. With zoom 8 it would be 418 MB.
  - What a set is held to, in each run that publishes (decision 3). The
    overview must be the charts' own tile files, laid over one another in
    the order at full detail and averaged down by the test's own code,
    pixel for pixel. At zooms 8 to 10, where the merged map is opaque, no
    pixel of the charts' own files laid over one another may be more than
    5 % see-through. The one line of pixels along a seam, which has
    another color mix than a merged map at those zooms, is accepted. The
    5 % is Claude's choice.
  - `vigeo tile` gets the option `--max-zoom` (decision 4): the zooms
    above it are made as before, for the averaging, and are not written.
    That changes M7's line that there is no option for the zoom range.
  - Carried over from the first plan, as he accepted it: two blocks, and
    his review of block 1 before block 2 starts. `kind`, `effectiveDate`
    and `expiryDate` for each chart, with no field renamed or removed, and
    a run that fails when the FAA gives no date of the next edition. The
    lower 48 first. One order for the charts, in the chart list, held by a
    test. The memory budget of 256 MB, and what does not fit comes back to
    him. What is new for these: the order goes into the manifest too, in
    `regions[]`, with the overview's entry. And his review of the seams,
    before the region is published, is on a map page on the Mac that reads
    the parts as a reader would, and on pictures.
  - Measured for the second plan on the Mac, from the files of edition 99,
    with a scratch program that lays tiles over one another as a map
    library does (`.scratch/m17/seam/`): the 37 charts' own tiles, in the
    best order that was found, against the 37 merged in that order. At
    zoom 11 all 12,143,721,735 pixels are the same. At zooms 5 to 10,
    16,309 to 221,732 pixels a zoom differ, along the seams, by up to 102
    of 255 in a color. Four pixels in all are see-through where the merged
    map is not, by 1.6 % at most. That merge held 339.5 MB, which is over
    the budget.
  - Each of these is asked for apart, when it comes: the start of the
    building, each push, any run of the cycle by hand, any download, and
    the version. Nothing of M17 is pushed before M16 is on `main` and a
    set of 89 charts has been published as a release. No key, no bucket
    and no host setting is needed from him.
  - Not known when he accepted: what the FAA answers for the next edition
    on the day an edition changes, how long the region's job takes on a
    runner, what grows in memory with the number of charts, and how a map
    library shows the parts.
  - Not in the milestone: any host, the app, a merged file with every
    zoom, a region for Alaska, and a region of terminal area charts.
- M17's first block: the owner's go, and what was built, on 2026-12-23.
  He wrote: "Build block 1 of milestone M17 of viGeo, then stop for my
  review", and "This message is my go to start block 1 now, with M14, M15
  and M16 still open." His message gave the goal, the files and the checks,
  as his OK for them by working rule 3. It covers block 1 only: block 2
  needs his go. So block 1 is an exception to working rule 2 for that
  block, and it changes nothing of M14, M15 or M16. His limits for the job:
  no push, no download of a chart file, no run of the cycle on GitHub, no
  new dependency, and "Nothing about a bucket, a host or a key: that is out
  of viGeo by my decision." Those last words are his own, where this file
  had them as Claude's reading before.
  - Where it is built, by his words: on the branch
    `claude/m17-lower-48-in-parts`, cut from the branch
    `claude/m16-terminal-area-charts` at `ddb5c32`. `main` is not touched.
    Block 1 is four commits, `522c572` to `6e3107a`, and the commit of the
    changelog and this record after them. Nothing is pushed.
  - What is built. Each chart's entry in the manifest gets `kind`
    (`sectional`, `terminal-area` or `enroute-low`), `effectiveDate` and
    `expiryDate`, the dates written as `2026-12-24`. `vigeo charts` prints
    six parts, where it printed four: the kind is the fifth, and the address
    that asks for the next edition the sixth. `scripts/cycle-look.sh` asks
    the FAA's lookup service twice for each chart. No field that the
    manifest had before is renamed, removed or changed, and no tile byte
    changed. `docs/chart-cycle.md` has the fields, and a new section,
    "Copying a set to another host", as text only. CHANGELOG.md has the
    entry, with what was checked and what was not.
  - These are Claude's choices, and the owner has not reviewed them yet. A
    `served` line of no known kind is still read by `parse`: only the
    built-in list is held to the three kinds, by a test, and `vigeo charts`
    fails for a served chart of no kind. An enroute chart is `enroute-low`
    only if its lookup has `seriesType=low`. The address for the next
    edition comes from `vigeo-faa-charts`, as `Served::next_lookup_address`,
    and not from the script. For the next edition an answer with the status
    200 or 404 is taken, for every kind of chart. Its date is that of the
    entry with an address of the chart's zip file, or else that of an answer
    with one entry and no address. The date must be later than the date of
    the edition in effect. `scripts/cycle-look.sh --entry` takes the kind
    where it took the lookup address, and the kind tells whether an address
    may be built. The manifest script holds an entry's three fields against
    `editions.json`. The release's notes, the texts in a tile file and the
    cycle's workflow did not change.
  - Changed outside the files that his message named: `README.md`, the
    READMEs of `vigeo` and `vigeo-faa-charts`, the help text in
    `crates/cli/src/main.rs`, `crates/cli/tests/charts.rs`, and the comment
    at the top of `crates/faa-charts/charts.txt`. Each said what `vigeo
    charts` prints or what a `served` line means. No entry of `charts.txt`
    changed.
  - The verify item. On 2026-12-23, at 22:29 UTC, the FAA's lookup service
    gave the date of the next edition, 12/24/2026, for all 89 charts. For
    the ten terminal area charts that get no address it answered 404, with
    the date. The edition of 12/24/2026 was not in effect then. So what the
    service answers for `edition=next` once that edition is in effect is
    not known yet, and neither is whether it then gives a date for every
    chart. Ask it again after the change: `scripts/cycle-look.sh` asks the
    lookup service only. If the service gives no date for a chart, or names
    the edition in effect as the next one, each run on the schedule fails
    until it gives one, by his decision that such a chart fails the run.
  - Not checked: `scripts/cycle-chart.sh` as a whole, because it fetches a
    chart. Its last command was run by itself on saved values. Nothing ran
    on GitHub, on Linux or with a newer bash. The 33 new terminal area
    charts were in no manifest, because the Mac has no entry of the cycle
    for them.
  - The work was built by three helpers on Sonnet and checked by Claude, as
    he asked. The helpers' checks, and what the FAA answered, are in
    `.scratch/m17/block1/`.
  - Still to ask for, each apart, when it comes: his review of block 1, the
    start of block 2, each push, any run of the cycle by hand, any download,
    and the version. Nothing of M17 is pushed before M16 is on `main` and a
    set of 89 charts has been published as a release.
- M17's first block, accepted by the owner on 2026-12-23. After the report
  he asked: "What do you want of the FAA, say again?" Claude told him: the
  date of the next edition for each chart, and that the lookup is run again
  once the edition of 12/24/2026 is in effect. He wrote: "You have my
  approval. The maps aren't relevant yet, because there's no new edition
  yet". Claude was not sure what that approval covers, recorded nothing,
  and asked: "Do you accept block 1 of M17 as built, so that I record it as
  accepted in CLAUDE.md?" He answered: "Yes, accepted".
  - Claude's reading, which is not his words: he accepted block 1 as the
    report and the changelog show it. So the acceptance also holds for
    Claude's choices, which the bullet above lists, and for the files that
    were changed outside the ones his message named. What that bullet says
    about choices that he has not reviewed was true before that answer.
  - He accepted block 1, and nothing else. Block 2 needs his go, and before
    it is coded its goal, its files and what is to verify are restated to
    him, by working rule 3. Each push, any run of the cycle by hand, any
    download and the version are asked for apart, as before. Nothing of M17
    is pushed before M16 is on `main` and a set of 89 charts has been
    published as a release. Nothing is pushed.
  - The verify item is still open. Claude's reading of his second sentence,
    which is not his words: the question to the FAA waits for the new
    edition. At 23:06 UTC on 2026-12-23 the FAA's lookup service still gave
    edition 99 of the Washington sectional as the one in effect, and
    edition 100, of 12/24/2026, as the next. Only that chart was asked for.
    Claude runs `scripts/cycle-look.sh` once after the change, and tells him
    what it answers for all 89 charts.
- M17's second block: the owner's go, and what was built, on 2026-12-23.
  Claude restated the block's goal, the files it expected to change and
  what was to verify, by working rule 3, and asked: "Do you want me to
  start building block 2 of M17 now, on the branch
  claude/m17-lower-48-in-parts on the Mac, with nothing pushed?" He
  answered: "Start block 2". Claude's reading, which is not his words: it
  is an exception to working rule 2 for that block, as for block 1, and it
  changes nothing of M14, M15 or M16. His limits for block 1 hold for it:
  no push, no download of a chart file, no run of the cycle on GitHub, no
  new dependency, nothing about a bucket, a host or a key, helpers on
  Sonnet whose work Claude checks, and small local commits.
  - Where it is: on the branch `claude/m17-lower-48-in-parts`, after block
    1's commits. Ten commits, `cb8edd7` to `5938de2`, and the commit of the
    changelog and this record after them. Nothing is pushed. The block is
    built and not accepted: it waits for his review of the seams.
  - What is built. The chart list has a region, `lower-48`: the 37
    sectionals of the lower 48 states in one order, the bottom chart first,
    with `overview 7`. `vigeo regions` prints it. `vigeo tile` has
    `--max-zoom`. A thread keeps a chart's reader only while its blocks
    reach the chart, so that a merge of the 37 holds 222.1 MB, where it
    held 339.5 MB. The test `crates/cli/tests/region.rs` holds an overview
    against the charts' own tile files by the two accepted rules.
    `scripts/cycle-region.sh` makes and checks a region's overview, the
    lookup, the manifest and the publishing script know the regions, and
    the workflow has a job for each region. The manifest has a list
    `regions`. `docs/regions.md` is new. CHANGELOG.md has the entry, with
    what was checked and what was not.
  - What his review is on: two pages on the Mac, which stay out of the
    repo, in `.scratch/m17/block2/review/site/`. `index.html` is a map that
    reads the overview and the 37 charts' own files as a reader would.
    `seams.html` has pictures of twelve places on seams, the parts beside
    one merged map. The entry `m17-review` of `.claude/launch.json` serves
    them, on port 8741. They read the tile files in `out/m17/block2/`,
    which are 7 GB, and the map libraries in `out/page/lib/`. Both are to
    be kept until he has reviewed.
  - These are Claude's choices, and the owner has not reviewed them yet.
    The order itself: one rule made it, the chart whose own ground it is
    lies on top, with a judgment by hand where one chart of a pair is
    farther north and the other farther east. `vigeo regions` is a command
    of its own, where the plan had `vigeo charts` print the order. The
    overview's top zoom stands in the chart list. `--max-zoom` refuses a
    zoom above the full detail or below the run's lowest zoom. In the
    check, more than 5 % see-through is an alpha below 243, a chart's pixel
    at full detail must be opaque or see-through, and the overview must run
    from the zoom at which all the region's charts fit in one tile to the
    region's zoom. In the cycle, the region's job fetches the charts from
    the FAA a second time and holds each chart's entry to the chart file by
    its SHA-256, a region's entry in the manifest has `name`, `charts` and
    `overview` and no more, `editions.json` has `overviewMaxZoom`, the
    job's limit is 120 minutes, and the job runs in a run by hand that does
    not publish too. The overview file's description points to the manifest
    for the editions and the full sheets' addresses, and its `name` is the
    37 charts' names. The release's notes changed in one sentence and got a
    paragraph for each region.
  - A region that is not in the published manifest counts as new. So once
    M17 is on `main`, the first run of the cycle on the schedule makes and
    publishes a whole set by itself. Ask before the push that puts M17 on
    `main`, and say so in the question.
  - `scripts/cycle-region.sh` downloads, as `scripts/cycle-chart.sh` does:
    it fetches each chart of the region that is not in `testdata/current/`
    from the address in `out/current/editions.json`. On the Mac it ran in a
    scratch tree only, where every chart was there already. Do not run it
    without his go when a chart would be fetched. `scripts/compare.sh`
    fetches nothing: it stops when a chart is missing, and GDAL runs from
    the local image with no network.
  - Not checked: anything on GitHub, so the workflow's region job has never
    run. The scripts on Linux and with a newer bash. A fetch from the FAA
    by the region's script. A set of 89 charts with the region. The block's
    code on the phones' targets, and the browser's build under Node or in a
    browser: it ran under Bun, with the same bytes. A map library other
    than MapLibre GL JS. Any time on a quiet Mac.
  - Found, and left as it is: the overview file's `name` is long, because
    the program names a merged file by all its charts and has no option for
    a name. An option would be a new feature, and is his to ask for.
  - Still to ask for, each apart, when it comes: his review of the seams,
    each push, any run of the cycle by hand, any download, and the version.
    Nothing of M17 is pushed before M16 is on `main` and a set of 89 charts
    has been published as a release. The verify item of block 1 is still
    open.
- M17's second block, accepted by the owner on 2026-12-23, at about 21:50
  US Eastern time. He had Claude's report of the block: what to review,
  what was built, what was checked and what was not, the memory finding,
  and Claude's choices. The report named the two pages for the review of
  the seams, and the six pairs of charts in which no order is right
  everywhere. Claude asked: "Do you accept block 2 of M17 after your review
  of the seams on the two pages?" He answered: "Yes, accepted".
  - Claude's reading, which is not his words: he accepted block 2 as the
    report and the changelog show it. So the acceptance holds for the
    order of the 37 charts and for the seams as the two pages show them,
    with the one line of pixels along a seam at zooms 8 to 10 and the six
    pairs. It also holds for Claude's choices, which the bullet above
    lists: `vigeo regions` as a command of its own, the overview's top zoom
    in the chart list, what `--max-zoom` refuses, the check's extra rules,
    the cycle's design, and the overview file's description and name. What
    that bullet says about choices that he has not reviewed, and about a
    block that is not accepted, was true before that answer.
  - He accepted block 2, and nothing else. M17 is not finished: its "done
    when" asks for a set that holds the overview file, and no such set has
    been made, because nothing of M17 has run on GitHub. Each push, any run
    of the cycle by hand, any download and the version are asked for apart,
    as before. Nothing of M17 is pushed before M16 is on `main` and a set of
    89 charts has been published as a release. The push that puts M17 on
    `main` makes the schedule publish a whole set by itself, and the
    question for that push says so. Nothing is pushed.
  - The review's tile files in `out/m17/` are 36 GB of scratch, and the
    review is over. They are Claude's to remove, and the owner was told.
  - The verify item of block 1 is still open.
- The FAA's edition numbers on 2026-12-24, and the set
  `charts-2026-10-29-6`. Between 23:06 UTC on 2026-12-23 and 02:38 UTC on
  2026-12-24 the FAA's lookup service changed the edition numbers of the 54
  sectionals, and nothing else. It gave edition 100 of 10/29/2026 as the
  one in effect, where it had given 99, and edition 101 of 12/24/2026 as
  the next, where it had given 100. The dates and the files' addresses
  stayed. The terminal area charts and the enroute chart stayed at edition
  6 of 10/29/2026. Claude asked for all 89 charts at 03:01 UTC, with the
  lookup only.
  - What the cycle did. `scripts/cycle-new.sh` counts a chart as new when
    its name, its edition's number and its edition's date are not together
    in the published manifest. So the run on the schedule that started at
    02:37 UTC, from `main` at `b6db18f`, counted the 54 sectionals as new.
    All 56 charts passed the comparison with GDAL, and the publishing job
    started at 02:51 UTC.
  - The owner's decision. Claude saw the run while it looked at the FAA for
    the planning, and told him at about 02:57 UTC, with two ways: let the
    run publish, which Claude recommended, or cancel it and switch the
    workflow off until the FAA's dates change. Claude asked: "Do you want
    me to cancel the cycle's run 51493153703 on GitHub now, before it
    publishes the release charts-2026-10-29-6?" He answered: "Let it
    publish". Claude did nothing on GitHub, and only read.
  - The set. `charts-2026-10-29-6` was published at 03:07 UTC on
    2026-12-24: 56 tile files and the manifest, 9.51 GB. It is made from
    the FAA's files of 10/29/2026, the same files as `charts-2026-10-29-5`.
    It is the first published set in M15's form, with tiles of 512 pixels.
    Its manifest names the 54 sectionals as edition 100 of 10/29/2026.
    Claude's reading, which is not his words: the number is the FAA's own
    answer, and it is wrong for these files, which are edition 99's. The
    date is right.
  - So M15's set in the new form was published by the schedule. The plan's
    two runs by hand, one that does not publish and one that publishes with
    his go, were not made.
  - Open, and his to decide: a repair of the rule for a new edition, so
    that a number that goes up without its date does not publish a set, and
    whether `charts-2026-10-29-6` is deleted or corrected once a set of
    12/24/2026 is published. The next change of edition is due on
    2/18/2027.
  - Not known: when the FAA's dates change, and what the lookup gives
    then. Where this file says "the first cycle run that sees edition
    100", Claude reads it as the first run that gets the FAA's files of
    12/24/2026. That run has not happened.
- The IFR enroute low charts of the lower 48 (M18): the owner's choice, on
  2026-12-23, at about 22:15 US Eastern time. The brief ends at M17. After
  M17's second block he wrote: "Notify me when done and we could start
  planning the next step". Claude put four candidates to him, and
  recommended to land what is built first: read the first run that gets
  the files of 12/24/2026, repair the rule for a new edition, push M16 and
  M17, and publish the versions. The others were the terminal area charts
  as parts of the lower-48 map, a region for Alaska, and more kinds of
  chart. He chose "More kinds of chart". Claude then asked which kinds,
  with four families from the FAA's lookup service: the IFR low charts of
  the lower 48, the IFR high and area charts, the IFR charts of Alaska and
  the Pacific, and the VFR helicopter and flyway charts. He chose "IFR low,
  lower 48 (Recommended)".
  - The plan is `.scratch/m18/PLAN.md`, written that evening from the
    repo, the FAA's lookup service and the headers of the FAA's chart
    server. No chart file was downloaded for it. What the FAA answered is
    in `.scratch/m18/faa/`. It puts nine decisions to him, each with a
    recommendation. He has not accepted it yet, the brief has no entry for
    M18, and nothing of it is built.
  - What the FAA answered, on 2026-12-24 at about 03:10 UTC: 36 low charts
    of the United States, `enr_l01.zip` to `enr_l36.zip`, with edition 6 of
    10/29/2026 in effect and edition 7 of 12/24/2026 next. The chart server
    has all 36 zip files of both editions. Those of 12/24/2026 are 403.5 MB
    together, and the 35 that are new to viGeo are 384.4 MB. It also lists
    12 high charts, 2 area zip files, 4 low and 2 high charts of Alaska
    and 2 Pacific charts, and says that the Caribbean enroute charts are no
    longer published.
- M18's plan, accepted by the owner on 2026-12-23, at about 22:30 US
  Eastern time. Claude put the plan's nine decisions to him, each with a
  recommendation, and asked: "Do you accept the plan with the recommended
  option for each of the nine decisions?" He answered: "As recommended".
  What the bullet above says about a plan that is not accepted and a brief
  with no entry was true before that answer.
  - The brief has an entry for M18, with the plan's text.
  - The charts are all 36 IFR enroute low charts of the United States, so
    35 are new. The inset files that come in the same zip files are not
    tiled.
  - Each chart gets a tile file of its own, as L-34 has. There is no
    merged file, no region and no order for the low charts in this
    milestone: they are printed at several scales, and the program refuses
    to merge charts whose full detail is at different zooms.
  - The boundary is by the rule of L-34. A chart's body is its black
    frame, cut down the middle of the line, as a `body` polygon. Where the
    frame steps in around an inset, the polygon follows the step. An inset
    or a panel inside the frame, with a line of its own, is cut out six
    pixels outside that line. The strips of scale bars outside the frame
    are left out. Each chart gets a `sheet` line and places measured on its
    sheet. A sheet that fits none of this goes to the owner before it is
    measured. The charts go in four groups, L-1 to L-9, L-10 to L-18, L-19
    to L-27 and L-28 to L-36, and the owner reviews each group before its
    push, on pages that stay out of the repo.
  - The boundaries are measured on edition 7, of 12/24/2026. If L-34's
    sheet of edition 7 differs from the one its boundary was measured on,
    it is measured again with the first group.
  - The sample set and CI stay as they are, with L-34. A second IFR chart
    is proposed only if a sheet needs code that no sample covers.
  - The memory budget is 256 MB for each chart. A chart that does not fit
    comes back to the owner.
  - M18 ends with a version on crates.io, the next one after M17's, for
    all nine crates.
  - It is built on a branch cut from M17's branch, started when the owner
    says so, with M14 to M17 still open. Nothing of M18 is pushed before
    M16 and M17 are on `main`. A push of a group puts its charts into the
    cycle, and the schedule publishes a whole set after it.
  - The rule for a new edition is repaired first, as one small change of
    its own on a branch from `main`, so that it can be pushed apart from
    M16, M17 and M18. A chart whose number went up while its date stayed
    is not new, and the run says so. A test on saved answers holds it.
  - Each of these is asked for apart, when it comes: the start of the
    building, the download of the 35 zip files of edition 7, which are
    384.4 MB together, each push, any run of the cycle by hand, any other
    download, any upload of an FAA file as a release file, `cargo publish`
    and the tag.
  - Not known when he accepted, because no file but L-34's was read: what
    each zip file holds, whether every chart is the kind of file that the
    reader takes, each chart's size, turn, scale and zoom of full detail,
    whether every body has a black frame on all sides, how many frames
    step in or have a panel inside, the memory for each chart, the tiles'
    size, and whether every chart passes the comparison with GDAL as it
    is. About 1.3 GB of tiles for the 35 is an estimate from one chart.
  - Not in the milestone: the enroute high and area charts, the charts of
    Alaska and the Pacific, the inset files, a merged file or a region of
    low charts, the helicopter and flyway charts, the app, and any host.
  - The start, and the download, decided by the owner on 2026-12-23, at
    about 22:40 US Eastern time, the evening he accepted the plan. Claude
    restated the goal, the files it expected to change and what was to
    verify, by working rule 3, and asked: "Do you want me to start M18
    now, with the repair first, and to download the 35 zip files of
    edition 7 of the IFR low charts (384.4 MB) from the FAA into the
    git-ignored testdata folder?" He answered: "Yes, start". So M18 is
    built with M14 to M17 still open, which is an exception to working
    rule 2 for M18 only, and it changes nothing of M14 to M17. That go is
    for that download only: ask again before any other download. L-34's
    zip file of edition 7 is not among the 35.
  - Where M18 is built, which is Claude's choice: the charts on the branch
    `claude/m18-ifr-low-charts`, cut from `claude/m17-lower-48-in-parts`
    at `67aaa19`. The repair of the rule for a new edition on the branch
    `claude/cycle-new-edition-rule`, cut from `main` as it is on GitHub,
    at `b6db18f`. The zip files go to `testdata/enr-edition-7/`, one
    folder for each chart. Nothing is pushed.
- M18's first steps as built, on 2026-12-23: the repair of the rule for a
  new edition, and the download. These are Claude's findings and choices,
  and the owner has not reviewed them yet. Nothing is pushed.
  - The repair is three commits on the branch `claude/cycle-new-edition-rule`,
    on top of `b6db18f`: `00dcd9a`, `b6ee98d` and `68351db`. That branch is
    checked out in a second work tree, `.scratch/m18/repair`. It is merged
    into the branch `claude/m18-ifr-low-charts` (`192233e`), where the script
    also knows the regions, and the test has five cases with a region there
    (`1cf00e3`). `docs/chart-cycle.md` has the rule, under "Between two
    editions".
  - The rule: a chart is between two editions when the set published last
    has it with the same date and a smaller number. `scripts/cycle-new.sh`
    names each such chart and ends with `new=false`. Claude's additions to
    what the owner accepted: while any chart is between two editions,
    nothing at all is new, also not a chart or a region that is new for
    another reason. A number that went down with the same date is new, as
    before. The workflow's step shows a warning on the run's page. That step
    now sets `pipefail`: without it the pipe to `tee` hid a failure of the
    script, and with a manifest that is not JSON the run ended as if nothing
    were new. That fault is older than the repair. `scripts/cycle-new-test.sh`
    is new, and CI's first job runs it.
  - Checked on the Mac: the test passes, with 17 checks on the repair's
    branch and 27 on the M18 branch. Against the script as it was, the two
    cases of that night fail. On the manifests of the two published sets,
    with `charts-2026-10-29-6` standing for what the FAA gave that night and
    `charts-2026-10-29-5` as the set published last, the rule as it was names
    54 charts as new, as that run did, and the rule as it is names the 54 as
    between two editions. The step's own text ran with a stand-in for `gh`,
    in seven cases. For this Claude read the manifest of
    `charts-2026-10-29-5` from GitHub, a file of 88 kB of the repo's own
    release.
  - Not checked: anything on GitHub, a newer bash, and jq on GitHub's
    machine.
  - Found, and left as it is: a run by hand that asks to publish still
    publishes while a chart is between two editions. If the FAA's lookup
    went back to edition 99 of 10/29/2026, a run on the schedule would
    publish the same files once more, with the number 99. If the FAA left a
    chart between two editions, no run on the schedule would publish until
    its date changed, and only the warning would tell.
  - A helper on Sonnet built the repair, and Claude read its whole change,
    ran its checks again, and added the stricter test, `pipefail`, the two
    trials above and the part of the document that tells of them.
  - The push of the repair is asked for apart. It needs neither M16 nor M17.
  - The download: the 35 zip files came whole, 384.4 MB, each with the size
    that the server's headers gave. They are in `testdata/enr-edition-7/`,
    one folder for each zip file, `enr-l01` to `enr-l36`.
  - They hold 36 charts, not 35. `enr_l06.zip` holds two, `ENR_L06N.tif`
    and `ENR_L06S.tif`. `enr_l23.zip` holds its chart and an inset file,
    `ENR_L23_WILM_INSET.tif`, which is not tiled. So 36 charts are new, and
    the cycle would have 125.
  - All 36 files are of the kind that L-34 is: full color, in tiles of 400
    pixels, in the projection `US_IFR`. They are printed at 7, 8, 10, 12,
    14, 16 and 23 nautical miles to the inch. Tiled whole, with no
    boundary, full detail is zoom 10 for seven of them, zoom 11 for
    twenty-eight and zoom 12 for one, L-4. Each held 172.5 to 209.5 MB,
    and the 36 make 1,010.8 MB of tiles. Nineteen lie level in their
    files, and the other seventeen are turned by 3 to 90 degrees.
- M18's survey, measuring and four groups as built, on 2026-12-23. These
  are Claude's findings and choices, and the owner has not reviewed them
  yet. `docs/cropping.md` has them, under "The IFR enroute low charts", and
  `.scratch/m18/NOTES.md` has the rest. CHANGELOG.md has the entry for M18,
  with what was checked and what was not. Nothing is pushed.
  - The 36 charts are in the chart list, on the branch
    `claude/m18-ifr-low-charts`, in four commits, one for each group:
    `446baf6`, `a962292`, `34a865a` and `8cac5e4`. The list has 125 charts: 54
    sectionals, 34 terminal area charts and 37 IFR enroute low charts. The
    documents are commit `e820042`, and a correction of them follows it.
  - The survey. All 36 frames are rectangles in the file. No frame steps
    in around an inset, as L-34's does, and nothing inside a frame is an
    inset or a panel. So no sheet went to the owner before it was measured.
    A helper measured each frame, and proved its tools on L-34's accepted
    boundary, on edition 6. Claude checked each frame with programs of its
    own, which share no code with the helper's: every pixel along each side
    of the body as the program applies it, and a search for boxes inside
    each frame. The search found 139 boxes, and Claude looked at each: all
    are boxes of radio aids or notes. The numbers in the measuring and in
    the checks are Claude's choice.
  - Each of the 36 was tiled from its file of edition 7 and compared with
    GDAL on the Mac (`VIGEO_EDITION=enr-edition-7 scripts/compare.sh
    <chart>`): every check passed, with no pixel that differs at full
    detail and no tie. Full detail is zoom 10 for seven charts, zoom 11 for
    twenty-eight and zoom 12 for L-4. The runs held 164.4 to 209.1 MB, and
    the 36 tile files are 778 MB together. For that comparison
    `testdata/enr-edition-7/` has two links, `enr-l06n` and `enr-l06s`.
  - A fault in the comparison's test, which L-2 showed, and which Claude
    corrected itself, in commit `a50df02`. The test had a rule of its own for a
    sheet across the 180° meridian: the sheet's west corners lie east of
    its east corners. L-2 lies turned by 80 degrees in its file, so the
    test took it for a chart that crosses, and failed. The program and the
    scripts decide from the raster's box, and were right. The test's rule
    is now that the corners' longitudes lie more than 180 degrees apart.
    It is in `crates/cli/tests/against_gdal.rs` and in
    `docs/comparison.md`. No threshold changed. It is a change to what a
    test checks, so it goes to the owner with the report. After
    it, `scripts/compare.sh` passed again for the Western Aleutian Islands
    East chart, which does cross, and for L-34, and neither snapshot
    changed.
  - Claude's choices, which go to him with the pages. L-6 is two charts of
    the list, with the short names `enr-l06n` and `enr-l06s`. The boxed
    notes and the boxes of radio aids inside a frame stay, as chart: the
    accepted rule cuts out an inset or a panel, and a note is neither, by
    Claude's reading. On eleven sides of six charts the frame's line is 10
    to 14 pixels wide, with the extra black on the inner side, and the cut
    runs down the middle of the whole black band. L-23's sheet prints the
    Wilmington-Bimini inset left of the body, outside the frame: it is left
    out, and its own file is not tiled, so that map is in no tile file.
    Names of points are printed just outside the frames, most of them
    beside a place where a route meets the frame, on 33 of the 36 charts
    by a count of blue print: the cut leaves them out, as it leaves out the
    part of a label that hangs over a sectional's border line. A chart's
    places lie 8 pixels inside and outside the middle of the frame's line.
  - The lookup with 125 charts, run by Claude on 2026-12-24 at 04:14 UTC,
    from the branch. `scripts/cycle-look.sh` asks the FAA's lookup service
    only, and fetches no chart. It got an edition for each of the 125
    charts: edition 6 of 10/29/2026 for the 37 low charts, with 12/24/2026
    as the date of the next. Both charts of L-6 got the address of their
    one zip file. The sectionals were still edition 100 of 10/29/2026. So
    the FAA's dates had not changed, and the verify item of M17's first
    block is still open.
  - The pages for his review are in `.scratch/m18/review/`, out of the
    repo: `group1.html` to
    `group4.html`, a page for each chart, and `notes.html`. The entry
    `m18-review` of `.claude/launch.json` serves them, on port 8742, and
    `.scratch/m18/tool/review.py` builds them again. A helper built them,
    and Claude looked at them in the browser pane.
  - Not checked: anything on GitHub, `scripts/cycle-chart.sh` for a new
    chart, the cycle's workflow with 125 charts, and L-34's sheet of
    edition 7, whose zip file is not downloaded.
  - Still to ask for, each apart, when it comes: his review of the four
    groups, the push of the repair, the push of each group, the download
    of L-34's zip file of edition 7, any run of the cycle by hand, any
    other download, `cargo publish` and the tag. Nothing of M18 is pushed
    before M16 and M17 are on `main`.
- The IFR enroute low charts, accepted by the owner on 2026-12-24, at about
  00:05 US Eastern time: the four groups, which are the 36 new charts. He
  had Claude's report: what was built and checked, the review pages, and a
  list of Claude's choices. Claude asked: "Do you accept the four groups of
  IFR enroute low charts as the pages show them?" He answered: "Yes,
  accepted". With the groups he accepted what they added to how a sheet is
  measured, which is in `docs/cropping.md`, under "The IFR enroute low
  charts". L-6 is two charts of the list, North and South. Names of points
  that are printed just outside a frame are left out. L-23's
  Wilmington-Bimini inset, which is printed outside the frame, is left out,
  and is in no tile file. Where a frame's line is 10 to 14 pixels wide, the
  cut runs down the middle of the whole black band. The boxed notes and the
  boxes of radio aids inside a frame stay, as chart. The numbers in these
  rules are Claude's choice.
  - Claude's reading, which is not his words: he accepted the boundaries
    of the 36 charts as the pages show them. So the acceptance also holds
    for the sixth item of the report's list, the corrected rule of the
    comparison's test for a sheet across the 180° meridian (`a50df02`), and
    for what the pages put to him besides: the six sides where print lies
    against a frame's line and the cut runs straight on, and the places 8
    pixels inside and outside the line.
  - What the M18 bullets above say about choices that he has not reviewed
    was true before that answer.
  - He accepted the boundaries, and nothing else. The push of the repair,
    each push of a group, any run of the cycle by hand, any download, the
    version on crates.io with `cargo publish` and the tag are asked for
    apart, as before. Nothing of M18 is pushed before M16 and M17 are on
    `main`. Nothing is pushed.
  - Still open in M18: L-34's sheet of edition 7. Its zip file is not
    downloaded, and by the plan L-34 is measured again if that sheet
    differs from the one its boundary was measured on.
- L-34's sheet of edition 7: the owner's go for the download, and what was
  found, on 2026-12-24, at about 00:15 US Eastern time. Claude asked: "Do
  you want me to download L-34's zip file of edition 7 (19.1 MB) from the
  FAA into the git-ignored testdata folder?" He answered: "Yes, download
  it". That go is for that download only: ask again before any other
  download. The zip file came whole, 19,117,259 bytes, the size that the
  server's headers gave, into `testdata/enr-edition-7/enr-l34/`. It holds
  the chart file and the file of the Boston inset, which is not tiled.
  - The sheet is the one that L-34's boundary was measured on: 24,000 by
    8,000 pixels, with the same georeferencing as the file of edition 6,
    number for number. So by the plan L-34 is not measured again, and its
    entry in the chart list did not change.
  - The sheet check cannot see a frame that moved inside a sheet, so Claude
    checked that too, with its own programs of M18, on both files. On
    edition 7 the accepted body runs down the middle of the frame's black
    line on all seven sides, the step around the Boston inset among them:
    97.8 % or more of each side's places lie within three quarters of a
    pixel of the line's middle, and 93.0 % or more on edition 6. The search
    for boxes gives the same list on both files, with no box. Claude looked
    at both sheets whole, side by side. These checks and their numbers are
    Claude's choice.
  - `VIGEO_EDITION=enr-edition-7 scripts/compare.sh enr-l34` passed every
    check on the Mac: no pixel differs from GDAL's at zoom 11, no tie, and
    189.2 MB held. So all 37 IFR enroute low charts are compared with GDAL
    on edition 7. `docs/cropping.md` has the check, under "L-34 on edition
    7", and `docs/chart-cycle.md` and the changelog have the comparison.
  - What the bullet above says about L-34's sheet as still open was true
    before this. Nothing is open in M18's measuring. Still to ask for, each
    apart: the push of the repair, each push of a group, any run of the
    cycle by hand, any other download, `cargo publish` and the tag. Nothing
    is pushed.
  - At 05:19 UTC on 2026-12-24 the FAA's lookup service still gave the
    files of 10/29/2026 as the ones in effect, for the Washington sectional
    and for the low charts, and the cycle on GitHub had no run after the
    one of 02:37 UTC. So the first run on the FAA's files of 12/24/2026 has
    not happened, and the verify item of M17's first block is still open.
- The push of the repair of the rule for a new edition, decided by the
  owner on 2026-12-24, at about 00:30 US Eastern time. Claude recommended
  it, because the FAA was changing over: if it raised the edition numbers
  of the terminal area charts or the low charts before their dates, the
  cycle as it is on `main` would publish one more whole set of the old
  files. Claude asked: "Do you want me to push the branch
  claude/cycle-new-edition-rule to GitHub and open a pull request into main
  for it?" He answered: "Yes, push it". So the three commits of the repair,
  `00dcd9a`, `b6ee98d` and `68351db`, are on GitHub since 05:31 UTC on
  2026-12-24, on the branch `claude/cycle-new-edition-rule`, in pull
  request 3 into `main`, ready for review and not a draft. Before the push
  `main` on GitHub was still at `b6db18f`, and the repair's test passed
  once more on the Mac, with 17 checks.
  - He asked for that push and that pull request, and for nothing else.
    `main` stays at `b6db18f`, and the chart cycle builds viGeo from
    `main`, so the rule takes effect only with the merge. The merge needs
    his go, or he makes it himself. Claude's advice, not yet his decision:
    merge it as a merge commit, not squashed and not rebased, because
    M18's branch holds these three commits by their ids (the merge
    `192233e`), and the changelog names them. After a merge by rebase or
    by squash the same changes are on `main` under new ids, as after pull
    requests 1 and 2, and the changelog then gets both ids.
  - What the repair meets later, tried in memory with `git merge-tree` and
    with nothing changed: M16's branch and the repair both add a step at
    the same place of `.github/workflows/ci.yml`, and M17's branch and the
    repair both change that file, `scripts/cycle-new.sh` and
    `docs/chart-cycle.md`. So once the repair is on `main`, M16's branch
    and M17's branch each need `main` merged into them before they go
    there. M18's branch has that joining already (`192233e` and
    `1cf00e3`).
  - Auto-fix. The app showed Auto-fix as on for pull request 3 when it was
    opened, and that it archives this session when the pull request is
    merged or closed. Claude had turned neither on, and his decisions for
    pull requests 1 and 2 were for those only. So Claude asked him whether
    Auto-fix holds for pull request 3. Until he says so, no repair is
    pushed to that branch without asking.
  - CI started on the pull request: 13 checks. At 05:33 UTC one had passed
    and twelve were running. It is "not checked" until it has been read.
  - Still to ask for, each apart: the pushes of M16, of M17 and of M18's
    groups, any run of the cycle by hand, any other download, `cargo
    publish` and the tag.
  - Auto-fix for pull request 3, decided by the owner on 2026-12-24, at
    about 00:40 US Eastern time. Claude asked: "Do you want Auto-fix to
    hold for pull request 3 of AlexJVig/viGeo, so that I push repairs to
    the branch claude/cycle-new-edition-rule without asking each time?" He
    answered: "Yes, Auto-fix holds". It is the same as for pull requests 1
    and 2. It covers a failing CI check, a merge conflict with `main`
    (resolved by merging `main` into the branch, never by a rebase or a
    forced push), and a review comment on the pull request. For those,
    Claude repairs, checks, commits and pushes to the branch
    `claude/cycle-new-edition-rule` without asking first. This is an
    exception to working rule 5 ("Ask me before each push"), and it holds
    for this pull request only. It does not merge: the merge still needs
    his go. A push to the branch that is not such a repair, every push
    elsewhere, each run of the cycle by hand, each publish and the tag are
    asked for apart, as before. Claude's own limit, which is Claude's
    choice and not his words: a repair that would change what the rule
    for a new edition decides, what a test checks, a threshold of the
    comparison, a chart's boundary, a snapshot's checksum, or any decision
    of the owner's is not made. Claude stops and asks him. He said nothing
    on the switch that archives this session when the pull request is
    merged or closed, and Claude left it as the app set it.
- The merge of pull request 3, made by the owner on 2026-12-24. He merged
  it himself on GitHub, at 05:49 UTC (00:49 US Eastern time), with "Rebase
  and merge", after CI had passed on the pull request with all 13 checks
  (run 51518409967). He told Claude: "it got merged. What's the next work
  to plan?" Since then `main` holds the repair of the rule for a new
  edition, at `46ca79d`, and the chart cycle builds viGeo from it, so the
  rule holds from the next run on the schedule. The files are those of the
  branch at `68351db`, and each of the three commits is the same change
  under a new id: `ca4b818`, `0951d7c` and `46ca79d`, for `00dcd9a`,
  `b6ee98d` and `68351db`. CHANGELOG.md has both ids. GitHub removed the
  branch. Auto-fix was for that pull request, and is over.
  - On GitHub's machine the new test ran in CI's first job and passed. So
    the test is checked with GitHub's bash and jq. The workflow's own step
    of the cycle, with the warning and `pipefail`, has not run there yet:
    the first run of the cycle after the merge is its first.
  - M18's branch holds the repair under the old ids, by the merge
    `192233e`. So the same changes are on `main` and on that branch under
    two sets of ids. Once the repair is on `main`, M16's branch and M17's
    branch each need `main` merged into them before they go there, as the
    bullet above tells.
  - CI started on `main` at `46ca79d` (run 51521047118) and was running
    when this was written. At 05:50 UTC the FAA's lookup service still
    gave the files of 10/29/2026 as the ones in effect, for the Washington
    sectional and for the Baltimore-Washington terminal area chart, and
    the cycle had no run after the one of 02:37 UTC.
  - Claude's reading, which is not his words: he decided the merge, and
    nothing else. The pushes of M16, of M17 and of M18's groups, any run
    of the cycle by hand, any download, `cargo publish` and the tags are
    asked for apart, as before.
- The IFR enroute low charts as one map (M19): the owner's choice, on
  2026-12-24, shortly before 01:00 US Eastern time. The brief ends at M18.
  After he had merged pull request 3 he asked: "What's the next work to
  plan?" Claude put four candidates to him, and recommended to land M16 to
  M18 first. The others were the IFR low charts as one map, the terminal
  area charts in the lower-48 map, and more kinds of chart. He chose "IFR
  low charts as one map".
  - The plan is `.scratch/m19/PLAN.md`, written that night from the repo
    and from measurements on the Mac: the chart files of edition 7, and
    the 37 tile files that M18 left in `out/enr-edition-7/`. No file was
    downloaded for it. The helpers' reports are in
    `.scratch/m19/geometry/` and `.scratch/m19/join/`. It puts nine
    decisions to him, each with a recommendation. He has not accepted it
    yet, the brief has no entry for M19, and nothing of it is built.
  - What the measuring found. The 37 charts have their full detail at
    three zooms: 10 for seven, 11 for twenty-nine and 12 for L-4. The
    program refuses to merge such charts, so the milestone must teach it
    that. The frames of neighbors do not always meet: with the accepted
    boundaries a map of the 37 has 33 closed holes, 448 km² together. Most
    are 10 to 100 m wide. The widest is between L-29 and L-30, about 610 m
    wide for 540 km, and about 300 m of that ground is on neither sheet.
    Claude checked on both sheets that this is no fault in a file's
    position: a printed crossing of a meridian and the parallel of 41°N
    lies where the georeferencing puts it. Where two frames meet edge to
    edge, the charts' own tiles drawn over one another are up to a quarter
    see-through in one line of pixels at the zooms below full detail, so
    the 5 % rule of M17's check fails for these charts. And a merge of the
    29 low charts of zoom 11 by the program as it is held 297.5 MB, over
    the budget: each chart keeps two work buffers at their largest size on
    each thread. With a trial change in a scratch copy it held 242.4 MB
    and wrote the same bytes.
- M19's plan, accepted by the owner on 2026-12-24, at about 01:30 US
  Eastern time. Claude put the plan's nine decisions to him, each with a
  recommendation, with what the measuring had found, and asked: "Do you
  accept the plan with the recommended option for each of the nine
  decisions?" He answered: "As recommended". What the bullet above says
  about a plan that is not accepted and a brief with no entry was true
  before that answer.
  - The brief has an entry for M19, with the plan's text.
  - The parts (decision 1): as for the sectionals. A new region in the
    chart list, `lower-48-enroute-low`, with the 37 low charts in one
    order. A new file in a set, `lower-48-enroute-low-overview.pmtiles`:
    the 37 merged, at the low zooms. The charts' own files stay as they
    are, and a reader uses them above the overview. The manifest's
    `regions` gets the second entry, with the same three fields. There is
    no merged file with every zoom.
  - How charts of different zooms are joined (decision 2): at the finest
    zoom among them. A chart whose full detail is coarser counts with each
    of its pixels repeated, 2 by 2 or 4 by 4. The charts are laid over one
    another in the order, with no blending, and the lower zooms are
    averaged from that. `vigeo tile` takes such charts when `--max-zoom`
    is no higher than the coarsest chart's full detail, so that it never
    writes a tile of repeated pixels. Without that it refuses them, as
    before, and says what to give. This changes M11's line that charts
    whose full detail is at different zooms are refused.
  - The order (decision 3): the chart printed at the larger scale lies on
    top. Among charts of one scale, the chart with the higher number lies
    on top. The order stands in the chart list and in the manifest. He
    reviews the seams on pages before the region is published, and a pair
    that looks wrong is changed by hand.
  - The overview's top zoom is 7 (decision 4), as for the sectionals.
    Measured for the plan: 41 MB. With zoom 8 it would be 110 MB.
  - The seams at zooms 8 to 10 (decision 5): where two frames meet edge to
    edge, one line of pixels of the charts' own tiles, drawn over one
    another, is up to a quarter see-through. That is accepted. The check's
    rule for this region is "no pixel more than 30 % see-through", in
    place of 5 %, which stays for the sectionals. The 30 % is Claude's
    choice.
  - The gaps (decision 6): the accepted boundaries stay, and the map has
    the gaps that the sheets leave. He sees each of them on the review
    pages. The way he did not take: a cut at the outer edge of each
    frame's line.
  - What it is held to (decision 7). Against GDAL, in CI: a pair of charts
    of two zooms from the sample set as it is,
    `washington+baltimore-washington-tac`, the terminal area chart on top,
    merged up to zoom 11, with the thresholds of the merged pair of today.
    It is a ninth comparison job, and no chart is added to the sample set.
    In each run of the cycle that publishes: M17's check, for the new
    region, with the coarser charts repeated, and the rule of decision 5.
  - Memory (decision 8): the budget stays 256 MB for a region. The program
    gives back the two work buffers, which changes no pixel. What does not
    fit after that comes back to him.
  - Where and when (decision 9): on a branch cut from M18's branch,
    started when he says so, with M14 to M18 still open. Two blocks, the
    program and then the region, and he reviews block 1 before block 2
    starts. Nothing of M19 is pushed before M16, M17 and M18 are on
    `main`. M19 ends with a version on crates.io, the next one after
    M18's, for all nine crates.
  - Each of these is asked for apart, when it comes: the start of the
    building, each push, any run of the cycle by hand, any download, any
    upload, `cargo publish` and the tag. The push that puts M19 on `main`
    makes the schedule publish a whole set by itself, because a new region
    counts as new, and the question for that push says so.
  - Not known when he accepted: how long a merge of charts of different
    zooms takes and what it holds in memory, whether GDAL repeats pixels
    exactly when it brings a raster to a grid twice as fine, how a map
    library shows the parts when charts have three zooms of full detail,
    how long the region's job takes on a runner, and what the app does
    with a second region over the same ground. The sizes and the seam
    numbers are from a scratch program. It was held against `vigeo tile`
    for the charts of one zoom, where every tile was the same, byte for
    byte. The joining of charts of different zooms was not held against
    anything.
  - Not in the milestone: a merged file with every zoom, the terminal
    area charts in the lower-48 map, a region for Alaska, the enroute high
    and area charts, a change to any accepted boundary, the app, and any
    host.
- M19's first block: the owner's go, on 2026-12-24, at about 02:00 US
  Eastern time. That night he sent the brief of M17's first block once
  more, the one that had started that block on 2026-12-23. Claude built
  nothing from it, because the block is built and accepted, and told him
  so. Claude ran `scripts/cycle-look.sh` once, from 06:38 to 06:40 UTC: the
  FAA still gave the files of 10/29/2026 as the ones in effect, for all 125
  charts, with 12/24/2026 as the date of the next edition for each. Claude
  asked: "Do you want me to ask the FAA's lookup service again after 09:01
  UTC today, and tell you what it answers for all charts?" He answered:
  "Not now". So the verify item of M17's first block stays open, and Claude
  does not ask the FAA again until he says so.
  - He then asked: "Any way to continue without it, for now?", and wrote:
    "My goal is to really push the development forward, for now". Claude
    named block 1 of M19 as the work that needs nothing from the FAA,
    restated its goal, the files it expected to change and what was to
    verify, by working rule 3, and asked: "Do you want me to start building
    block 1 of M19 now, on the new branch on the Mac, with nothing pushed?"
    He answered: "Start block 1".
  - Claude's reading, which is not his words: it is an exception to working
    rule 2 for that block, as for the blocks of M17, and it changes nothing
    of M14 to M18. It covers block 1 only: block 2 needs his go, after his
    review of block 1, as the plan has it. Claude had told him that block 2
    could follow without that stop if he said so, and he did not say so.
  - The limits, as Claude restated them to him: no push, no download, no
    run on GitHub, no new dependency, only the charts already on the Mac,
    helpers on Sonnet at extra-high effort whose work Claude checks, and
    small local commits.
  - Where it is built, which is Claude's choice: on the branch
    `claude/m19-ifr-low-one-map`, cut from `claude/m18-ifr-low-charts` at
    `208924e`.
- M19's first block as built, on 2026-12-24. These are Claude's findings and
  choices, and the owner has not reviewed them yet. The block waits for his
  review, and block 2 is not started. CHANGELOG.md has the entry, with what
  was checked and what was not. Nothing is pushed.
  - Five commits after the record of his go: `d740c86` (the two buffers),
    `ff9c6d5` (`repeat_rgba8` in `vigeo-warp`), `c6d0e4c` (the joining),
    `23d6928` (the comparison with GDAL) and `77b5d74` (the documents), and
    the commit of the changelog and this record after them.
  - What is built. `vigeo tile` merges charts whose full detail is at
    different zooms, when `--max-zoom` is given and is no higher than the
    lowest of those zooms. Without it, or with a higher one, the run is
    refused before any tile is made, with a message that says what to give.
    The charts are joined at the finest of their zooms. A coarser chart is
    reprojected and cropped at its own zoom, and each pixel is repeated. A
    block of tiles is made at the finest zoom of the charts that reach it.
    A run of charts of one zoom writes the same bytes and prints the same
    lines as before. The two work buffers take a new buffer for each
    window, and no tile byte changed.
  - The verify item on GDAL is settled: GDAL 3.13.3, the build for Arm,
    repeats pixels exactly when `gdal raster reproject` takes a raster to
    the same box at twice the size with nearest neighbor. None of
    1,761,607,680 pixels differed.
  - The comparison. `scripts/compare.sh washington+baltimore-washington-tac`
    is the ninth sample and a ninth comparison job in CI's file.
    `scripts/gdal-tiles.sh` takes `zoom=<number>` for a chart whose own zoom
    is lower than the highest: GDAL makes and crops it at its own zoom, then
    repeats each pixel. GDAL's tiles of zoom 12, which viGeo does not write,
    go to `gdal-above/` beside `gdal/`. The test works out the merged map
    at zoom 12 from each chart's own tile file, with code of its own.
    viGeo's zoom 11 must be that map halved, and GDAL's zoom 12 must be that
    map, pixel for pixel.
  - The thresholds are those of the two sectionals merged, number for
    number. Zoom 11 of the pair is held as any highest zoom is: no pixel may
    differ, though it is averaged once from zoom 12. Claude had first told
    the owner of a looser reading, with zoom 11 allowed to lie above GDAL's
    by one. The run showed no differing pixel at zoom 11, and the looser
    reading was dropped before it was committed. The strict one can be asked
    of this pair because the terminal area chart lies well inside the
    sectional. `docs/comparison.md` says so, under check 3.
  - Checked on the Mac, by Claude's own run on the finished tree: the format
    check and the lints clean, 360 tests passed and 34 ignored, 394 with the
    ignored ones, and `scripts/compare.sh` for all nine samples, each with
    56 tests. No snapshot and no picture of the eight earlier samples
    changed. For the pair: no pixel of zoom 11 differs from GDAL's, none of
    the 1,320,943,616 pixels of GDAL's zoom 12 differs from the charts' own
    tiles joined there, and the run held 177.4 MB. The pair is the same
    bytes on 1 thread and on 8, and from the browser's build under Bun.
  - The 37 low charts of edition 7 merged up to zoom 10, in the plan's draft
    order: 15,419 tiles, each the same bytes as the merged map that the
    plan's scratch program made another way. The run held 218.3 MB on 8
    threads. So what the plan did not know of memory is known for zoom 10:
    it fits the budget. A merge of the 29 charts of zoom 11 up to zoom 7
    held 297.7 MB before the buffers' change and 203.7 MB after it.
  - Claude's choices: the memory rule, which has no number in it.
    `repeat_rgba8` as a public function of `vigeo-warp`. The words of the
    refusal and of the line about what is to do. One kept tile of pixels for
    each coarser chart on each thread. A chart that reaches less than a
    thousandth of a tile into a block, and is finer than the block's tiles,
    is passed over there. In the comparison: the form of `zoom=<number>`,
    the folder `gdal-above/`, the two new tests, the boxes along the seam,
    the snapshot's name, and no picture of the pair in the docs.
  - Changed outside the files that Claude named to him beforehand: in
    `vigeo-warp` `held.rs`, `opaque.rs`, the new `repeat.rs`, `lib.rs` and
    the crate's README, in the tests `common/mod.rs` and the new snapshot
    file, and one sentence of `docs/regions.md`. `pyramid.rs` was named and
    did not change.
  - Not checked: anything on GitHub, so the ninth job has never run. GDAL's
    build for x86-64 with the pair. A pair two zooms apart against GDAL.
    The scripts on Linux and with a newer bash. `scripts/compare.sh` with
    `VIGEO_EDITION` after the change. Any time on a quiet Mac.
  - Found, and left as it is. The rule that lists a chart's tiles passes
    over a tile that the chart reaches into by less than a thousandth of
    the tile, and the rule that draws does not. So in a merge of charts of
    one zoom a chart could draw one line of pixels in a tile that it does
    not have alone. That is so since M11, no run has shown it, and the check
    of the merging would fail on it. `ExpandPalette` keeps its buffer at
    its largest size, at one byte a pixel. The README and
    `docs/comparison.md` still say that CI has not run on M15's form of the
    tiles, which it has since M15 was merged.
  - The work was built by four helpers on Sonnet and checked by Claude. The
    helpers' reports and scripts are in `.scratch/m19/block1/`.
  - Still to ask for, each apart, when it comes: his review of block 1, the
    start of block 2, each push, any run of the cycle by hand, any download,
    any upload, `cargo publish` and the tag. Nothing of M19 is pushed before
    M16, M17 and M18 are on `main`. The verify item of M17's first block is
    still open, and by his "Not now" Claude does not ask the FAA again until
    he says so.
- M19's first block, accepted by the owner on 2026-12-24, at about 09:00 US
  Eastern time. He had Claude's report of the block: what to review, what
  was built, what Claude checked itself and what was not checked, Claude's
  choices, and what was found and left as it is. Claude asked: "Do you
  accept block 1 of M19 as built?" He answered: "Yes, accepted".
  - Claude's reading, which is not his words: he accepted block 1 as the
    report and the changelog show it. So the acceptance also holds for
    Claude's choices, which the bullet above lists: zoom 11 of the pair
    held to "no pixel may differ", `repeat_rgba8` as a public function of
    `vigeo-warp`, the words of the refusal, no picture of the pair in the
    docs, the chart that is passed over in a block that it barely reaches,
    and the files that were changed outside the ones named to him. What
    that bullet says about choices that he has not reviewed, and about a
    block that waits for his review, was true before that answer.
  - He said nothing on the two things that were found and left as they
    are: the line of pixels that a chart could draw in a merge of charts of
    one zoom, and the lines of the README and of `docs/comparison.md` that
    say that CI has not run on M15's form of the tiles. Both stay as they
    are until he says otherwise.
  - He accepted block 1, and nothing else. Block 2, the region of the 37
    low charts, needs his go, and before it is coded its goal, its files
    and what is to verify are restated to him, by working rule 3. Each
    push, any run of the cycle by hand, any download, any upload, `cargo
    publish` and the tag are asked for apart, as before. Nothing of M19 is
    pushed before M16, M17 and M18 are on `main`. Nothing is pushed. The
    verify item of M17's first block is still open, and by his "Not now"
    Claude does not ask the FAA again until he says so.
  - The cycle on GitHub, read by Claude at about 14:00 UTC on 2026-12-24.
    Its run on the schedule of 11:28 UTC, the first from `main` at
    `46ca79d`, passed and published nothing. Its log shows all 56 charts
    with the date 10/29/2026, the line `new=false`, and no warning. So the
    repaired step of the rule for a new edition has run on GitHub once,
    with nothing new. The first run on the FAA's files of 12/24/2026 has
    not happened. Claude read the run's log, and did not ask the FAA.
- M19's second block: the owner's go, on 2026-12-24, at about 09:00 US
  Eastern time, just after he had accepted block 1. Claude restated the
  block's goal, its six steps, the files it expected to change and what was
  to verify, by working rule 3, and asked: "Do you want me to start building
  block 2 of M19 now, on the branch claude/m19-ifr-low-one-map on the Mac,
  with nothing pushed?" He answered: "Start block 2".
  - Claude's reading, which is not his words: it is an exception to working
    rule 2 for that block, as for block 1, and it changes nothing of M14 to
    M18. Block 2 ends with his review of the seams and the gaps on pages,
    as the plan has it.
  - The limits, as Claude restated them to him: no push, no download, no
    run on GitHub, no new dependency, and nothing asked of the FAA. Helpers
    on Sonnet at extra-high effort, whose work Claude checks. Small local
    commits. `scripts/cycle-region.sh` fetches a chart that is not there, so
    it runs only where every chart is there already.
  - The files that Claude named to him: `crates/faa-charts/charts.txt` and
    that crate's code and tests, `crates/cli/tests/region.rs` and the tests
    of `vigeo regions`, the scripts `cycle-region.sh`, `cycle-manifest.sh`,
    `cycle-publish.sh` and `cycle-look.sh` with their tests, the cycle's
    workflow only if the second region needs it, `docs/regions.md`,
    `docs/chart-cycle.md`, `docs/BRIEF.md`, `README.md`, `CHANGELOG.md` and
    `CLAUDE.md`.
- M19's second block as built, on 2026-12-24. These are Claude's findings
  and choices, and the owner has not reviewed them yet. The block is built
  and not accepted: it waits for his review of the seams and the gaps.
  CHANGELOG.md has the entry, with what was checked and what was not.
  Nothing is pushed.
  - Four commits after the record of his go: `cf71bfa` (the region in the
    chart list), `be99847` (the cycle's test with two regions), `29f0e28`
    (the check of a region) and `b2fe2af` (the documents), and the commit
    of the changelog and this record after them.
  - What is built. The chart list has a second region,
    `lower-48-enroute-low`: the 37 low charts in one order, the bottom
    chart first, with `overview 7`. The chart printed at the larger scale
    lies on top, and among charts of one scale the chart with the higher
    number. `vigeo regions` prints both regions. The test
    `crates/cli/tests/region.rs` takes charts whose full detail is at
    different zooms: it joins them at the finest of those zooms, with the
    pixels of a coarser chart repeated by code of its own, and holds this
    region to 30 % at the seams and any other to 5 %. No script of the
    cycle changed, because they took any number of regions already.
    `scripts/cycle-new-test.sh` has three cases with two regions, and the
    cycle's workflow changed in one comment. `docs/regions.md` has a
    section on the low charts, and `docs/chart-cycle.md` a dry run with
    the second region. The brief did not change.
  - The verify items. Each chart's scale is worked out from its own file:
    23, 16, 14, 12, 10, 8 and 7 nautical miles to the inch. The overview
    of the 37 charts of edition 7, up to zoom 7: 317 tiles, 41.0 MB, made
    in 119.1 s on 8 threads, with 212.7 MB held, and the same bytes on one
    thread. The check passed for it against the 37 tile files: the most
    that a pixel at a seam is see-through is 27.1 %. A map library,
    MapLibre GL JS 5.24.1 with pmtiles 4.5.0, draws a chart enlarged past
    its last zoom, in the right place. The region's script ran on the Mac
    with no fetch, in a scratch tree where every chart was there, behind
    a guard that was not called.
  - What his review is on: three pages on the Mac, which stay out of the
    repo, in `.scratch/m19/block2/review/site/`. `index.html` is a map
    that reads the overview and the 37 charts' own files as a reader
    would. `seams.html` has pictures of thirteen places on seams, and of
    22 pairs of charts of one scale drawn both ways. `gaps.html` has every
    gap. The entry `m19-review` of `.claude/launch.json` serves them, on
    port 8743. They read the tile files in `out/m19/block2/` and in
    `out/enr-edition-7/`, and the map libraries in `out/page/lib/`. All of
    that is to be kept until he has reviewed.
  - Found, for a reader of the tiles. With the map library's own setting,
    which smooths, a see-through line appears above a chart's full detail
    where two frames meet edge to edge. With `raster-resampling` set to
    `nearest` there is none. And pmtiles 4.5.0 answers a tile that a file
    does not have with no data, so that MapLibre GL JS 5.24.1 never counts
    the map as loaded, though it draws it. `docs/regions.md` has both,
    with a way round the second. The second was not tried on the
    sectionals' files, and the public page was not looked at for it.
  - Found, on the gaps. Counted on the tiles there are 16, of 510.4 km²
    together, where the plan worked out 510.7 km² from the boundaries.
    The one that shows is a strip about 600 m wide for 557 km between
    L-29 and L-30: routes break at it, and at the fix HUDON it runs beside
    the fix's symbol. The thin gaps are up to 35 m wider on the tiles than
    the plan said. One small gap between L-7 and L-9, 260 pixels of zoom
    12, is not in the plan's list. Two places of the United States at the
    Canadian border are in no low chart of the lower 48, and are not gaps
    between charts.
  - Claude's choices. The order follows the accepted rule, with no pair
    changed by hand. So L-7 lies over L-4, though L-4 is the one chart
    with its full detail at zoom 12: both are printed at 7 nautical miles
    to the inch. The 30 % stands in the test, in a table by the region's
    name, and not in the chart list or the manifest. The check was changed
    for every region, not for this one only. The seams are checked up to
    the zoom below the joined one, with a chart past its last zoom drawn
    enlarged: that is zoom 11 for this region, where the plan spoke of
    zooms 8 to 10. A region's entry in the manifest got no new field. The
    overview file's description and the release's notes have the words
    they had for the sectionals. On the pages: exact pixels at the start,
    a magenta ground, pieces of a gap that lie close together counted as
    one gap, and no picture of a pair that overlaps by less than 100 km².
    The advice to a reader in `docs/regions.md` is Claude's too.
  - Not checked: anything on GitHub, so the two region jobs and the
    publishing job with two overview files and 125 charts have never run.
    The scripts on Linux and with a newer bash. A fetch from the FAA by
    the region's script. Any map library but MapLibre GL JS, any browser
    but the app's pane, and any phone. Whether the other cut would close
    a gap, which is the plan's figure. Any time on a quiet Mac.
  - The work was built by four helpers on Sonnet and checked by Claude:
    the check, the cycle's part, the map page with the seam pictures, and
    the gaps page. Claude read each change, ran the checks again, made two
    trials of its own that the check must fail, looked at the three pages
    in the browser pane, and made the gaps page again with the helper's
    one command, which gave the same files. The helpers' reports and
    scripts are in `.scratch/m19/block2/`.
  - A region that is not in the published manifest counts as new. So the
    push that puts M19 on `main` makes the schedule publish a whole set by
    itself, as M17's does, and the question for that push says so.
  - Still to ask for, each apart, when it comes: his review of the seams
    and the gaps, each push, any run of the cycle by hand, any download,
    any upload, `cargo publish` and the tag. Nothing of M19 is pushed
    before M16, M17 and M18 are on `main`. The verify item of M17's first
    block is still open, and by his "Not now" Claude does not ask the FAA
    again until he says so.
- M19's second block, accepted by the owner on 2026-12-24, at about 10:45
  US Eastern time. He had Claude's report of the block: what to review,
  with the three pages open in the browser pane, what was built, what
  Claude checked itself, the two findings for a reader of the tiles,
  Claude's choices, and what was not checked. Claude asked: "Do you accept
  block 2 of M19, with the seams and the gaps as the three pages show
  them?" He answered: "Yes, accepted".
  - Claude's reading, which is not his words: he accepted block 2 as the
    report and the changelog show it. So the acceptance holds for the
    order of the 37 low charts, with no pair changed by hand and L-7 over
    L-4, for the seams as the pages show them, with the faint line at
    zooms 8 to 10, and for the 16 gaps, the strip between L-29 and L-30
    among them. It also holds for Claude's choices, which the bullet above
    lists: the 30 % in the test by the region's name, the check changed
    for every region, the seams checked up to zoom 11, no new field in a
    region's entry of the manifest, the words of the overview file's
    description and of the release's notes, how the pages count a gap, and
    the advice to a reader in `docs/regions.md`. What that bullet says
    about choices that he has not reviewed, and about a block that is not
    accepted, was true before that answer.
  - He accepted block 2, and nothing else. M19 is not finished: its "done
    when" asks for a set that holds the overview file, and no such set has
    been made, because nothing of M19 has run on GitHub. Each push, any
    run of the cycle by hand, any download, any upload, `cargo publish`
    and the tag are asked for apart, as before. Nothing of M19 is pushed
    before M16, M17 and M18 are on `main`. The push that puts M19 on
    `main` makes the schedule publish a whole set by itself, and the
    question for that push says so. Nothing is pushed.
  - He said nothing on the two findings for a reader of the tiles: the
    exact pixels, and the empty tile for a missing one. They are in
    `docs/regions.md`, and nothing in viGeo changes for them.
  - The review is over. Its pages in `.scratch/m19/block2/review/` and
    its tile files in `out/m19/block2/`, 1.4 GB, are scratch. Claude told
    him that it can remove the dry run's 1.2 GB of them, and he gave no
    answer on that, so they stay until he says.
  - The cycle on GitHub, read by Claude at 15:50 UTC on 2026-12-24: no run
    after the one of 11:28 UTC, and the newest set is still
    `charts-2026-10-29-6`. So the first run on the FAA's files of
    12/24/2026 has not happened. Claude read GitHub only, and did not ask
    the FAA. The verify item of M17's first block is still open.
- `main` joined into the branch that holds M16 to M19, decided by the owner
  on 2026-12-24, at about 11:00 US Eastern time. After he had accepted
  block 2 of M19, Claude told him that `main` does not join the branch
  cleanly, because the repair of the rule for a new edition is on `main`
  under new commit ids, and recommended to prepare the landing on the Mac.
  Claude asked: "Do you want me to join main into the branch
  claude/m19-ifr-low-one-map on the Mac now, with nothing pushed, so that
  M16 to M19 are ready to land as one pull request?" He answered: "Yes,
  join main".
  - What was done. The merge `87cee1e` on the branch
    `claude/m19-ifr-low-one-map`, with `main` as it is on GitHub, at
    `46ca79d`, as its second parent. Git found conflicts in four files:
    `.github/workflows/ci.yml`, `scripts/cycle-new.sh`,
    `scripts/cycle-new-test.sh` and `docs/chart-cycle.md`. Each is
    resolved with the branch's file. That is right because `main`'s files
    are those of `68351db`, with no difference, and `68351db` was in the
    branch already, by the merge `192233e`. No file changed with the join:
    the tree of `87cee1e` is the tree of the commit before it. The branch
    is 92 commits ahead of `main`, and a second join, tried in memory, is
    clean.
  - Checked again on the Mac, on `87cee1e`: the format check and the lints
    are clean, 366 tests pass with 34 ignored, 400 with the ignored ones,
    `scripts/cycle-new-test.sh` makes its 33 checks and
    `scripts/cycle-look-test.sh` passes, and `scripts/compare.sh` passes
    for all nine samples, each with 56 tests, with no snapshot changed.
  - Found: a pull request from this branch cannot be merged with "Rebase
    and merge", which is how he merged pull requests 1, 2 and 3. Claude
    tried the replay with git on the Mac, in a work tree that was removed
    again: it stops with a conflict at the seventh of the commits,
    `ec4b5e8`, in `ci.yml`. It was not tried on GitHub. "Create a merge
    commit" keeps every commit under the id that this file and the
    changelog name. A squash would work too, and would put all 92 commits
    on `main` as one, under one new id.
  - Claude's reading, which is not his words: he said to join `main` on
    the Mac, and nothing else. He did not decide the push, the pull
    request or how it is merged. One pull request for the four milestones
    is Claude's recommendation. It differs from the plans, which have a
    push for each group of charts: it would put the 33 terminal area
    charts, the 36 low charts and the two regions into the cycle at once.
    That is his to decide with the push.
  - What holds as before. Each push is asked for apart. By the plans that
    he accepted, nothing of M16 is pushed before the first cycle run on
    the FAA's files of 12/24/2026 has been read, and that run has not
    happened. A pull request that is not merged publishes nothing, because
    the cycle builds viGeo from `main`: for M14 he asked for the pull
    request first, and the wait moved to the merge. The merge would make
    the schedule publish a whole set by itself, with 125 charts and two
    overview files, and the question for it says so. Nothing is pushed.
- The pull request for M16 to M19, asked for by the owner on 2026-12-24,
  at about 11:35 US Eastern time, with the app's "Create PR". He had
  Claude's report of the join: that every check passes on the joined
  branch, that "Rebase and merge" will not work for it, and Claude's
  recommendation to open the pull request now and not to merge it yet.
  Claude had asked: "Do you want me to push the branch
  claude/m19-ifr-low-one-map to GitHub and open one pull request into main
  for M16 to M19, which is not to be merged yet?" His answer was the app's
  "Create PR", for a pull request that is ready for review and not a
  draft. That is his request for this push: the branch
  `claude/m19-ifr-low-one-map` goes to GitHub, in one pull request into
  `main`. This record is the last commit before that push.
  - Claude had told him in that report that the push departs from one line
    of the plans he accepted: nothing of M16 is pushed before the first
    cycle run on the FAA's files of 12/24/2026 has been read. Claude's
    reading, which is not his words: his request is the owner saying
    otherwise for this push, as for M14's pull request, and the wait moves
    to the merge. It also settles that M16 to M19 go to GitHub as one pull
    request, and not group by group.
  - He asked for the pull request, and for nothing else. `main` stays at
    `46ca79d`, and the chart cycle builds viGeo from `main`, so the pull
    request changes nothing that is published. The merge needs his go, or
    he makes it himself. It must be "Create a merge commit": a replay of
    the commits stops with a conflict, so "Rebase and merge" will not
    work, and a squash would put every commit on `main` as one. Claude's
    advice, not yet his decision: no merge before the first cycle run on
    the FAA's files of 12/24/2026 has been read.
  - What the merge will do, to be said again in the question for it: it
    puts 69 new charts and two regions into the cycle at once, and the
    first run on the schedule after it makes and publishes a whole set by
    itself, with 125 charts and two overview files. The publishing job has
    never run with more than 56 charts, and the region jobs have never
    run.
  - Auto-fix. His decisions for pull requests 1, 2 and 3 were for those
    only. Until he says that it holds for this one, no repair is pushed to
    the branch without asking. Every later push to the branch, each run of
    the cycle by hand, any download, any upload, `cargo publish` and the
    tags are asked for apart, as before.
  - What the bullets above say about work that is not pushed was true
    before this push. CI on GitHub is "not checked" until it has been
    read.
  - The pull request is number 5 of AlexJVig/viGeo, opened at about 16:37
    UTC on 2026-12-24, with the branch at `e7875cd`. GitHub showed it as
    mergeable, with no conflict. CI started on it with 14 checks.
  - Auto-fix for pull request 5, decided by the owner on 2026-12-24, at
    about 11:40 US Eastern time. The app showed Auto-fix as off for the
    pull request when it was opened, and as set to archive this session
    when the pull request is merged or closed. Claude had set neither.
    Claude asked: "Do you want Auto-fix to hold for pull request 5 of
    AlexJVig/viGeo, so that I push repairs to the branch
    claude/m19-ifr-low-one-map without asking each time?" He answered:
    "Yes, Auto-fix holds". The app showed Auto-fix as on with his answer.
    Claude did not set that switch. It is the same as for pull requests 1,
    2 and 3. It covers a failing CI check, a merge conflict with `main`
    (resolved by merging `main` into the branch, never by a rebase or a
    forced push), and a review comment on the pull request. For those,
    Claude repairs, checks, commits and pushes to the branch
    `claude/m19-ifr-low-one-map` without asking first. This is an
    exception to working rule 5 ("Ask me before each push"), and it holds
    for this pull request only. It does not merge: the merge still needs
    his go. A push to the branch that is not such a repair, every push
    elsewhere, each run of the cycle by hand, any download, any upload,
    each publish and the tags are asked for apart, as before. Claude's own
    limit, which is Claude's choice and not his words: a repair that would
    change a threshold of the comparison, a chart's boundary, a region's
    order, what a test checks, a snapshot's checksum, or any decision of
    the owner's is not made. Claude stops and asks him. That holds above
    all for the snapshots and for the ninth comparison, which runs on
    GitHub for the first time: if a machine on GitHub gives other bytes or
    other pixels than the Mac, that is a finding for him, and not a
    snapshot or a threshold to change. He said nothing on the switch that
    archives this session, and Claude left it as the app set it.
  - The record of that decision is a local commit on the branch. It is
    not a repair, so Claude does not push it by itself. It goes to GitHub
    with the next push to the branch, and Claude told him so.
- Elevation files in the reader (M20): the owner's request, and the plan
  that he accepted, on 2026-12-24. That morning the owner gave Claude a
  request, as text, for a use outside the tiler. It starts:
  "vigeo-format-geotiff reads a USGS 3DEP elevation file and gives its
  samples as 32-bit floats, with no change to a value." It names seven
  points. An image in tiles of 512 pixels, "with edge tiles that hold only
  a part of the image". One band of 32-bit float samples. LZW with
  predictor 3, the floating-point predictor. A geographic system in
  degrees, EPSG:4269. The "no data" value of tag 42113, "given to the
  caller. Never set to 0". For `vigeo-core`, a float sample type, a band of
  one value, a geographic system and a "no data" value. And: "Only the
  full-resolution image. Overviews are never read as heights." It ends:
  "Done when: every sample equals GDAL's to the bit for USGS_1_n40w078,
  USGS_1_n40w079, USGS_1_n29w090 (95 % "no data") and USGS_1_n36w121
  (3,604 samples wide, not 3,612). Published on crates.io."
  - The plan was written that morning, from the repo, from the request,
    and from the headers and one file list of the USGS's server. No
    elevation file was downloaded, and no byte of one was read. The plan is
    `.scratch/m20/PLAN.md` in the main checkout's folder, and it has the
    request word for word. It put nine decisions to him, each with a
    recommendation. Claude asked: "Do you accept the plan with the
    recommended option for each of the nine decisions?" He answered: "As
    recommended", at about 09:10 US Eastern time.
  - The brief has an entry for M20, with the plan's text, and its line for
    the input says that the reader also reads these files. That changes
    the brief's scope, which had FAA charts only.
  - Only what the request names (decision 2). Still refused, each with a
    message: Deflate, predictor 2, BigTIFF, 16-bit and 64-bit samples, more
    than one float band, and float samples in strips. `vigeo tile` refuses
    an elevation file with one line, and `vigeo info` prints it, as
    `gdalinfo` does. There are no terrain tiles, and no reprojection or
    resampling of floats.
  - Core's shape (decision 3): `DataType::Float32` and `ColorInterp::Gray`,
    with GDAL's names, and `RasterSource::no_data_value()`, which gives an
    `Option<f64>` and is none unless a source says otherwise, so that no
    other source changes. `Crs.projection` becomes optional: none means
    longitude and latitude in degrees. That one breaks the type. The way
    he did not take: a new kind of `ProjectionParameters` that means "no
    projection".
  - A float sample reaches the caller through `read_window` as it is
    (decision 4): 4 bytes a sample, in the machine's byte order. There is
    no new call.
  - The predictor is written from Adobe's note, TIFF Technical Note 3
    (decision 5), as the reader is written from the TIFF specification.
    Nothing is ported. If the note leaves a point open, libtiff is read,
    and what is taken from it gets the origin header and the notice, by
    working rule 6.
  - The reference files (decision 6) are the four of the request, fetched
    by a script into the git-ignored testdata folder and pinned by SHA-256.
    The USGS replaces a file under the same address when it has new data:
    it replaced two of the four on 2026-10-30. So the four are also kept as
    release files on GitHub, as the FAA's sample charts are, and the script
    falls back to them. The upload is asked for apart.
  - What it is held to (decision 7). GDAL 3.13.3, in the pinned container,
    writes each file's samples as raw floats. A test reads the file with
    the reader, whole and in windows that cross tile edges, and no bit may
    differ. The size, the position, the "no data" value and the system are
    held against `gdalinfo`. CI gets one more job, for the four files.
    Every chart comparison and every snapshot must pass unchanged, because
    the reader is in the path of every chart.
  - Where and when (decision 8): on a branch of its own, cut from `main`
    as it is on GitHub. `crates/core` and `crates/format-geotiff` are the
    same there as on M19's branch, so the work does not wait for M16 to M19
    and can be a pull request of its own. It starts when the owner says so,
    with M14 to M19 still open, which is an exception to working rule 2.
    After it is built, the branch is merged into the top of the stack of
    M16 to M19, as the repair of the cycle's rule was.
  - "Published on crates.io" (decision 9): M20 ends with a version on
    crates.io, in its turn, as every milestone does. How 0.1.0 and 0.2.0
    are published is still open, and M20's publish joins that question.
    Until then a user of the crate takes it from GitHub by commit id, once
    the pull request is merged. The way he did not take: `vigeo-core` and
    `vigeo-format-geotiff` published ahead of the other seven crates.
  - Each of these is asked for apart, when it comes: the start, the
    download of the four files from the USGS, which are 172.1 MB together
    by the server's headers, each push, the upload of the four as release
    files, any other download, `cargo publish` and the tag.
  - Not known when he accepted, because no file was read: whether each
    file is as the request says, whether the files give the ellipsoid's
    size and flattening in their keys, which the reader needs because it
    has no EPSG table, whether the USGS keeps a dated copy of the files
    that are current now, and how long the new CI job takes. If a file is
    not as the request says, or has no ellipsoid in its keys, the work
    stops and comes back to him.
  - Not in the milestone: terrain tiles, reprojection or resampling of
    heights, hillshade, other elevation products or formats, other
    compressions and predictors, BigTIFF, other sample types, an EPSG
    table, and anything on a host.
  - Claude's reading, which is not his words: the repo names no other
    project. Its files say what the reader does, and not who asked.
  - Where this is: the branch `claude/m20-elevation-reader`, cut from
    `main` at `46ca79d`, in a second work tree, `.scratch/m20/work` of the
    main checkout. This record and the brief's entry are one commit there,
    and it changes no code. Nothing is built, and nothing is pushed. The
    main checkout stood on M19's branch that morning, with another session
    building block 2 of M19 in it, so this record is not in that branch's
    copy of this file until M20's branch is merged into it. The other way
    round, this branch's copy of this file and of the brief ends at M15,
    with the repair of the cycle's rule: M16 to M19 are on their own
    branches, which are not on `main`.
  - The start, and the download, decided by the owner on 2026-12-24, at
    about 09:25 US Eastern time. Claude restated the goal, the files it
    expected to change and what was to verify, by working rule 3, and
    asked: "Do you want me to start M20 now, in its own work tree, and to
    download the four USGS elevation files (172.1 MB) into the git-ignored
    testdata folder?" He answered: "Yes, start". So M20 is built with M14
    to M19 still open, which is an exception to working rule 2 for M20
    only, and it changes nothing of M14 to M19. That go is for that
    download only: ask again before any other download. The limits, as
    Claude restated them to him: no push, no upload, no publish, no new
    dependency, no other download, helpers on Sonnet at extra-high effort
    whose work Claude checks, and small local commits, in M20's work tree
    only.
- M20 as built, on 2026-12-24. These are Claude's findings and choices, and
  the owner has not reviewed them yet. The milestone is built on the Mac and
  waits for his review. It is not finished: nothing is pushed, so CI has not
  run, and nothing is published. The work is eight commits after the two
  records, `e066f35` to `7cba3e6`, and the commit of the changelog and this
  record after them. CHANGELOG.md has the entry, with what was checked and
  what was not. `docs/elevation.md` is the document for a user of the crate.
  - What is built. `vigeo-format-geotiff` reads a file whose first image is
    one band of 32-bit floats, in tiles with LZW and the floating-point
    predictor, in a geographic system. It gives each sample with every bit
    kept, 4 bytes in the machine's byte order, and the "no data" value of
    tag 42113 apart. `vigeo-core` has `DataType::Float32`,
    `ColorInterp::Gray`, `RasterSource::no_data_value()` and a
    `Crs::projection` that may be none. `vigeo info` prints such a file, and
    `vigeo tile` refuses it. `scripts/fetch-elevation.sh`,
    `scripts/compare-elevation.sh`, the test
    `crates/format-geotiff/tests/elevation.rs` and a job in CI hold the
    reader against GDAL on the four files. The predictor is written from
    Adobe's note. Nothing is ported, the notices did not change, and there
    is no new dependency.
  - The verify items. Each of the four files is as the request says, and
    gives the ellipsoid in its keys. `USGS_1_n36w121.tif` is 3,604 samples a
    side: it covers one degree and 2 samples more on each side, where the
    others have 6 more. Why it differs is not known. GDAL gives -999999 as
    the "no data" value, and the tag's text is read as a number. GDAL's raw
    output is the stored samples: a helper's own decoder, in Python, gave
    the same bytes. The bit comparison proves the predictor's byte order.
    `USGS_1_n29w090.tif` is 95.08 % "no data", `USGS_1_n36w121.tif` has 4
    such samples, and the other two have none.
  - Checked on the Mac, by Claude's own run. On the four files no bit
    differs from GDAL's: 52,128,448 samples read whole, and 1,092 windows
    with 188,157,956 samples. Every fact agrees, and the test fails on one
    changed bit. The same test passes when it is built for Linux on Arm and
    run in GDAL's container. The format check and the lints are clean, and
    328 tests pass, with 34 ignored, and all 362 pass in a release build
    with the ignored ones. All eight comparisons of the sample set pass on
    the finished code, each with 54 tests, and no snapshot changed.
    `vigeo info` prints all 179 chart files on the Mac as `main`'s program
    does. On each of the four files, 12 of its 14 lines are `gdalinfo`'s,
    byte for byte. In wasm, under Bun, the reader's own tests pass, and
    `vigeo info` gives the Mac's bytes for two of the files.
  - Claude's choices in the reader. A file whose keys say that it is
    geographic, and that also has keys of a projected system, is refused:
    GDAL reads such a file as geographic. A palette image or a color image
    in a geographic system is read, where it was refused, and the tiler
    refuses it. A first image that is a reduced copy of another (bit 0 of
    NewSubfileType) is refused, for every kind of file, charts too: none of
    the 179 chart files on the Mac has the bit. A file counts as a float
    image when its sample format is 3 or its samples have 32 bits, and then
    everything else must be as in these files. A tile of no bytes is an
    error when a read reaches it. Four refusals have other words, which the
    changelog lists. The system's own name is none for these files, and
    "NAD83" is the name of its geographic system.
  - Claude's choices elsewhere. `Held` in `vigeo-warp` passes its source's
    "no data" value on. `vigeo info` writes a "no data" value as GDAL writes
    it for a band of 32-bit floats, for every band. The words of the refusal
    in `vigeo tile`. The test takes the files' names from `VIGEO_ELEVATION`,
    and passes with a note when it is not set, so that a run of every
    ignored test needs no elevation file. It reads 273 windows of each file,
    and holds the inverse flattening at the 15 digits that GDAL prints. The
    tag for the release files in the fetch script,
    `sample-elevation-2026-12-24`. The CI job keeps the four files in a
    cache. `docs/elevation.md` says that no version on crates.io has this,
    and shows how to take the two crates from the repo by a commit's id.
  - Changed outside the files that the plan named: `crates/warp/src/held.rs`,
    `README.md`, the program's README, `docs/platforms.md`, and the
    program's tests `info_washington.rs` and `tile.rs`. Named, and not
    changed: `geokeys.rs`, `error.rs` and the README of `vigeo-core`.
  - A helper's download, and the owner's answer. A helper was to read
    Adobe's TIFF Technical Note 3. The web tool failed, and the helper
    fetched the note with `curl`: a PDF of 94,867 bytes, into
    `.scratch/m20/h1/note/` of the main checkout, which git ignores. His go
    was for the four elevation files only, so that broke his rule on
    downloads. Claude told him and asked: "Do you want me to delete the PDF
    of Adobe's note, or keep it in the scratch folder?" He answered: "Keep
    it". A helper's brief now says: save nothing from the network, not even
    a document.
  - Found, and left as it is. The brief's design rule 3 says that only
    8-bit is implemented, and its crate layout says that the reader reads
    charts. The brief got the entry and the scope line that he accepted,
    and nothing else, and this file has a note at each of the two places.
    The program's help text says "a GeoTIFF" for `info` and for `tile`. A
    "no data" value below 0.0001 may be written in another form than
    `gdalinfo`'s, and `vigeo info` on an elevation file with a known chart's
    name would print that chart's boundary: neither was tried. The USGS has
    dated copies of older files in a folder `historical`. Whether it keeps
    one of the files that are current now is still not known.
  - Not checked: anything on GitHub, so the new CI job has never run, and
    how long it takes is not known. The fetch script against the USGS or
    against a release file: the four files were downloaded before the
    script was written. x86-64. The phones' targets. The four files'
    samples in wasm, and Node or a browser with the new code. A big-endian
    machine. A file with an empty tile against GDAL. Other USGS products
    than those of 1 arc-second.
  - A chart file of a later edition whose first image had bit 0 of
    NewSubfileType would be refused, and a run of the chart cycle would
    fail on it and publish nothing. No chart file that was looked at has
    the bit.
  - The helpers' scratch folders are in `.scratch/m20/` of the main
    checkout, `h1` to `h4`, about 600 MB together. They are outside the
    repo. The PDF that he said to keep is in `h1/note/`.
  - Still to ask for, each apart, when it comes: his review, the push of the
    branch `claude/m20-elevation-reader` with a pull request into `main`,
    the upload of the four files as release files, which the fetch script
    names as its second source and the documents call "to be kept", any
    other download, the joining of this branch with the branches of M16 to
    M19, `cargo publish` and the tag.
- M20, accepted by the owner on 2026-12-24, at about 10:45 US Eastern time.
  He had Claude's report: what to review, the request point by point, what
  Claude checked itself and what was not checked, Claude's choices, and what
  was found and left as it is. Claude asked: "Do you accept M20 as built?" He
  answered: "Yes, accepted".
  - Claude's reading, which is not his words: he accepted M20 as the report
    and the changelog show it. So the acceptance also holds for Claude's
    choices, which the bullet above lists: the refusal of a geographic file
    that also has keys of a projected system, the refusal of a first image
    that is a reduced copy, for charts too, the palette image in a
    geographic system that is read now, the tile of no bytes that is an
    error, the change to `Held`, the other words of four refusals, and the
    files that were changed outside the ones the plan named. What that
    bullet says about choices that he has not reviewed, and about a
    milestone that waits for his review, was true before that answer.
  - The report recommended one note at each of the brief's two places that
    are no longer whole: its third design rule and its crate layout. He said
    nothing on that. Both lines of the brief stay as they are until he says
    otherwise.
  - He accepted M20 as built, and nothing else. The milestone is not
    finished: its "done when" asks for the comparison in CI and for a
    version on crates.io, and nothing of M20 has run on GitHub. The push of
    the branch with a pull request into `main`, the upload of the four files
    as release files, any other download, the joining of this branch with
    the branches of M16 to M19, `cargo publish` and the tag are asked for
    apart, as before. Nothing is pushed.
- The pull request for M20, asked for by the owner on 2026-12-24, at about
  11:00 US Eastern time. Claude had asked: "Do you want me to push the branch
  claude/m20-elevation-reader to GitHub and open a pull request into main for
  it?" He answered with the app's "Create PR". That is his request for this
  push: the branch `claude/m20-elevation-reader` goes to GitHub, in a pull
  request into `main`, ready for review and not a draft.
  - The app's request named the branch of the main checkout,
    `claude/m19-ifr-low-one-map`, because the app does not know of the second
    work tree. Claude's reading, which is not his words: he asked for the
    pull request of this session's changes, which are M20's, as the question
    had it. Nothing of M16 to M19 was pushed, and the main checkout, where
    another session builds block 2 of M19, was not touched.
  - Before the push, `main` on GitHub was at `46ca79d`, and no pull request
    was open. `main` stays there, and the chart cycle builds viGeo from
    `main`, so the pull request changes nothing that is published.
  - He asked for the pull request, and for nothing else: the merge needs his
    go, or he makes it himself. His decisions on Auto-fix for pull requests
    1, 2 and 3 were for those only. Until he says that it holds for this one,
    no repair is pushed to the branch without asking. What the record above
    says about nothing being pushed was true before this push.
- The publish of two crates, decided by the owner on 2026-12-24. At about
  11:05 US Eastern time, while the pull request was being opened, he asked:
  "Are the new crates published?" Claude answered that they were not. He
  wrote: "I give you the okay to publish them", and that they are wanted now.
  Claude told him that it would put one question first, because a publish
  cannot be undone, and recommended the two crates that the request names, at
  the version that their manifests have. Claude asked: "Do you want me to
  publish vigeo-core 0.1.0 and vigeo-format-geotiff 0.1.0 to crates.io from
  commit e0f51e3, as soon as all checks of pull request 4 have passed?" He
  answered: "Yes, publish".
  - The checks. CI ran on pull request 4 at `e0f51e3` (run 51621426403), with
    14 checks, and 13 passed. The new job, "GDAL comparison, elevation
    files", passed in 53 seconds, on GitHub's `ubuntu-latest` machine. No
    copy of the files was in its cache, so the fetch script took the four
    from the USGS there, and the pins held. All eight chart comparisons
    passed. The run's log was not read, because the run was not over. The
    iOS build did not run: GitHub gave it no macOS machine, and cancelled it
    after 15 minutes with no step started. On the two runs before, the same
    job had passed in under 30 seconds. Claude started that one job again at
    16:23 UTC, which changes nothing in the repo, and did not ask first.
  - Claude held the publish, told him, and recommended to publish without
    that check: it builds the program for iOS, it had not failed, and the
    two crates have no code for any one system. Claude asked: "Do you want me
    to publish vigeo-core 0.1.0 and vigeo-format-geotiff 0.1.0 to crates.io
    now, from commit e0f51e3, without waiting for the iOS build check?" He
    answered: "Publish now".
  - The publish, at 16:26 UTC on 2026-12-24: `cargo publish -p vigeo-core -p
    vigeo-format-geotiff --locked`, from a clean tree at `e0f51e3`, which was
    the pushed tip, after a dry run of the same line. Both crates are on
    crates.io at 0.1.0. His `cargo login` was stored on the Mac, and Claude
    did not read or handle the token. Then a scratch program was built
    against the two crates as crates.io has them. It read the four files
    whole, and no sample differs from GDAL's. For that, cargo fetched the two
    crates from crates.io to the Mac, which Claude did not ask for apart.
  - What this changes. The plan's ninth decision had M20's publish "in its
    turn", and named this way as the one he did not take: he took it now.
    M14 had all nine crates go to 0.1.0 together, from M14's files. Now
    0.1.0 of these two crates is this branch's files, which are `main` with
    M20. A later change to either crate needs a new version number. The
    other seven are not published again: `vigeo`, `vigeo-proj`, `vigeo-warp`,
    `vigeo-tiles` and `vigeo-format-png` are at 0.0.2 on crates.io, with the
    types of `vigeo-core` 0.0.2, and `vigeo-format-pmtiles` and
    `vigeo-faa-charts` are not there. When they are published, it is from a
    tree that has M20, and they are named one by one, because `cargo publish
    --workspace` would stop at a crate that is there already.
    `docs/release.md` has a note. M16 to M19 change neither of the two
    crates.
  - Both crates name the GitHub Pages address as their homepage, and it
    answered 404 that day, because the page is not turned on. He was told
    before he said yes.
  - Claude's reading, which is not his words: he decided the publish of
    these two crates at 0.1.0, and nothing else. No tag was made. The merge
    of pull request 4 needs his go. Auto-fix is off for it, and he has not
    said that it holds. This record, the changelog's paragraph and the
    corrected lines of `docs/elevation.md` and `docs/release.md` are one
    local commit after `e0f51e3`, and its push is asked for apart. So are the
    upload of the four files as release files, the joining with the branches
    of M16 to M19, any later publish and any tag.
  - M20's "done when", as the brief has it: the bit comparison in CI passed,
    on the pull request and not yet on `main`. Every chart comparison passed
    there, and no snapshot changed. The crates are on crates.io. The iOS
    build's result was still open when this was written.
- The push of that record, and Auto-fix for pull request 4, both decided by
  the owner on 2026-12-24, at about 11:35 US Eastern time.
  - The push. Claude asked: "Do you want me to push the one new commit,
    da431f4, to the branch claude/m20-elevation-reader of pull request 4?" He
    answered: "Yes, push it". The commit went to the branch at 16:34 UTC.
    That go was for that one commit. The push started the 14 checks again, at
    `da431f4`, which changes documents only. The job that Claude had started
    again for the iOS build of `e0f51e3` had still got no machine, and Claude
    cancelled it. So the iOS build never ran at `e0f51e3`, the commit that
    the two crates were published from. What the bullet above says about a
    push that is asked for apart was true before this.
  - Auto-fix. Claude asked: "Do you want Auto-fix to hold for pull request 4
    of AlexJVig/viGeo, so that I push repairs to the branch
    claude/m20-elevation-reader without asking each time?" He answered: "Yes,
    Auto-fix holds". It is the same as for pull requests 1, 2 and 3. It
    covers a failing CI check, a merge conflict with `main` (resolved by
    merging `main` into the branch, never by a rebase or a forced push), and
    a review comment on the pull request. For those, Claude repairs, checks,
    commits and pushes to the branch `claude/m20-elevation-reader` without
    asking first. This is an exception to working rule 5 ("Ask me before each
    push"), and it holds for this pull request only. It does not merge: the
    merge still needs his go. A push to the branch that is not such a repair,
    every push elsewhere, each upload, each publish and any tag are asked for
    apart, as before.
  - Claude's own limit, which is Claude's choice and not his words: a repair
    that would change what the reader gives for a file, what a test checks, a
    threshold of the comparison, a chart's boundary, a snapshot's checksum,
    the pinned checksum of an elevation file, or any decision of the owner's
    is not made. Claude stops and asks him. That holds above all for the two
    crates as published: a fault in them is a finding for him, and a new
    version is his to decide.
  - This record is a local commit, after `da431f4`. A repair's push would
    carry it to GitHub with the repair. He said nothing on the switch that
    archives the session when the pull request is merged or closed, and
    Claude left it as the app set it.
- The merge of pull request 4, made by the owner on 2026-12-24. He merged
  it himself on GitHub, at 16:49 UTC (11:49 US Eastern time), with "Rebase
  and merge", and told Claude: "I did merge #4". Since then `main` holds
  M20, at `c59ffa4`, and the chart cycle builds viGeo from it. M20 changed
  neither the cycle's workflow nor its scripts nor the chart list, and no
  tile byte, so the cycle makes the sets that it made before.
  - The files on `main` are those of the branch at `da431f4`, and each of
    the 14 commits is the same change under a new id. The ids that this
    file and the changelog name for M20 are the branch's: CHANGELOG.md has
    both ids for each commit. GitHub removed the branch, and the pull
    request's page keeps its commits. Auto-fix was for that pull request,
    and is over.
  - At the merge, 13 of the pull request's 14 checks had passed at
    `da431f4`, the elevation files and all eight chart comparisons among
    them. The iOS build had not run: GitHub gave it no macOS machine, and
    cancelled it after 15 minutes with no step started, as at `e0f51e3`.
    So the iOS build has not run on M20's code. On `main` at `c59ffa4`, at
    16:57 UTC, 12 of the 14 jobs had passed, the elevation files among
    them. The pair of sectionals was running, and the iOS build was
    waiting for a machine.
  - One commit of the branch was not on GitHub at the merge: `6a1f482`,
    the record in the bullet above. So it is not on `main` by itself. It
    is `24455c7` on the branch of M16 to M19, and reaches `main` with that
    branch.
  - Of M20's "done when": the two crates are on crates.io, and the
    comparison of the four files passed in CI, on the pull request and on
    `main`. Every chart comparison passed on the pull request, and no
    snapshot changed.
  - Claude's reading, which is not his words: he decided the merge, and
    nothing else. Still to ask for, each apart: the upload of the four
    files as release files, any later publish, any tag and any other
    download.
- The conflicts of pull request 5 after that merge, and what the owner
  told the session that built M20, on 2026-12-24. With M20 on `main`,
  pull request 5 had conflicts with `main`, in four documents. He told
  that session: "M16 Couldn't merge", then "I did merge #4 but #5 has
  conflicts (PR)", then "Please, fix #5's conflicts", and then "You have
  my approval for a push once conflicts are resolved. Just go".
  - Two sessions made the same join, each by itself. The session that
    built M20 made it in a scratch work tree, on no branch. The session
    that built M16 to M19 made it in the main folder, where the branch is
    checked out: the app had woken it with the conflict, under Auto-fix
    for pull request 5. The two joins have the same files, byte for byte.
    The join commit on the branch is that session's, `5064d72`, and its
    own record says how it was made and checked.
  - On his "Please, fix #5's conflicts", the session that built M20
    pushed `5064d72` to the branch at 17:13 UTC. It pushed the other
    session's commit and not its own, so that the branch on the Mac and
    the branch on GitHub stayed the same. Before that push the joined
    files had passed the format check, the lints, all tests (384 passed,
    37 ignored) and the Washington comparison in that session. The other
    session's comparisons on the Mac were still running. GitHub then
    showed the pull request as mergeable, and started its 15 checks.
  - Claude's reading of "a push once conflicts are resolved", which is not
    his words: the push of the join was his by "Please, fix #5's
    conflicts", and this later go is for the one push that Claude had told
    him it would ask for: this bullet and the two bullets above it, which
    are three commits of documents. It covers that push only.
  - He decided the fix of the conflicts, and nothing else. The merge of
    pull request 5 is still his, as the bullets on that pull request say.
- The join of `main` into the branch after M20, as the session that built
  M16 to M19 made and checked it, on 2026-12-24. That session has the
  owner's "Yes, Auto-fix holds" for pull request 5. This record is that
  session's.
  - The event. At 17:00 UTC the app told that session that pull request 5
    had conflicts with `main`, which was at `c59ffa4` since the owner had
    merged pull request 4. M20's records have "the joining with the
    branches of M16 to M19" among the things to ask for apart. Claude's
    reading, which is not his words: that line was written for M20's
    branch, before M20 was on `main`. A conflict of pull request 5 with
    `main` is what his Auto-fix decision covers, by merging `main` into
    the branch, and his words to the other session, "Please, fix #5's
    conflicts", ask for the same.
  - The join is the commit `5064d72`, with the parents `9f2b652` and
    `c59ffa4`. Git found conflicts in four documents, and each keeps both
    sides. This file names the milestones M0 to M20, and has the records
    of M16 to M19 followed by those of M20. The changelog has M20's entry
    first, then M19 to M16. The brief has M16 to M19, then M20. The README
    lists `docs/regions.md` and `docs/elevation.md`. Git merged the code
    by itself: both sides had changed `crates/cli/src/tile.rs`,
    `crates/cli/tests/tile.rs` and `crates/warp/src/held.rs`. The program
    refuses a file of floats for each chart file of a merge. The two
    crates that were published at 0.1.0, `vigeo-core` and
    `vigeo-format-geotiff`, are `main`'s files in the joined tree, with no
    difference.
  - Two sessions. That session saw the other session's join in its
    scratch work tree, did not touch it, and wrote to it so that only one
    would push. The two joins have the same tree, `0c0f89d`. That session
    made the commits `9f2b652` and `5064d72` and pushed neither: the other
    session's push of 17:13 UTC carried both, as its bullet above says.
    That bullet is right in what it says of this session. After the pull
    request's first push, at `e7875cd`, this session pushed nothing.
  - Checked on the Mac, on the joined tree `0c0f89d`, from 17:03 to 17:43
    UTC. So the checks ended after the join was pushed, and after the
    merge. The format check and the lints are clean. 384 tests pass with
    37 ignored, and 421 with the ignored ones.
    `scripts/cycle-new-test.sh` makes its 33 checks, and
    `scripts/cycle-look-test.sh` passes. `scripts/compare-elevation.sh`
    ends with status 0. `scripts/compare.sh` passes for all nine samples,
    each with 56 tests, and no snapshot changed. The Mac's load average
    was about 90, so no time of these runs counts.
  - The merge, as read on GitHub by that session: pull request 5 was
    merged at 17:38 UTC on 2026-12-24, with a merge commit. `main` is at
    `891c1c0`, with the parents `c59ffa4` and `86d9e14` and the tree of
    `86d9e14`. So every commit of M16 to M19 is on `main` under the id
    that this file and the changelog name. The owner's words for the merge
    were to the other session, and its record has them. That session did
    not merge. On GitHub, 14 of the pull request's 15 checks had passed at
    `86d9e14`, and the iOS build was cancelled after 15 minutes without a
    result. Its advice had been no merge before the first cycle run on
    the FAA's files of 12/24/2026 had been read. He decided otherwise,
    and it is his to decide. Auto-fix was for that pull request, and is
    over.
  - What the merge sets going. The chart cycle builds viGeo from `main`.
    Its next run on the schedule finds 69 new charts and two new regions,
    and makes a whole set by itself: 125 tile files and two overview
    files. It publishes only if every chart and both regions pass. No run
    of the cycle had started between the merge and 17:43 UTC. Never run
    before: the cycle's workflow with more than 56 charts, its two region
    jobs, and its publishing job with two overview files. The boundaries
    of the 33 new terminal area charts and the 36 new low charts were
    measured on the sheets of 12/24/2026. While the FAA still serves the
    files of 10/29/2026, the sheet check holds a set back if one of those
    sheets differs, and a run that fails sends its mail. The verify item
    of M17's first block is still open: what the FAA's lookup answers for
    the next edition once the files of 12/24/2026 are in effect. By his
    "Not now" that session did not ask the FAA again.
  - Not finished by the merge. M17 and M19 are done only when a published
    set holds the two overview files. M16, M17, M18 and M19 each end with
    a version on crates.io. Each run of the cycle by hand, any download,
    any upload, `cargo publish` and the tags are asked for apart, as
    before.
  - This record is a local commit on the branch `claude/m19-ifr-low-one-map`
    on the Mac, on top of `86d9e14`. It is not on GitHub. Its way to
    `main` needs the owner's go.
- The merge of pull request 5, made by Claude on the owner's word, on
  2026-12-24. It is the first merge that Claude made: the owner merged pull
  requests 1 to 4 himself. After the push of the three records, the session
  that built M20 told him what the merge puts into the cycle, and asked: "Do
  you want me to merge pull request 5 into main with a merge commit when
  its 15 checks have passed?" He answered: "Yes, merge it". At `86d9e14`,
  14 of the 15 checks passed, and the iOS build did not run: GitHub gave it
  no macOS machine, and cancelled it after 15 minutes with no step started.
  So Claude did not merge, told him, recommended the merge, and asked: "Do
  you want me to merge pull request 5 into main now, with a merge commit,
  without the iOS build check?" He answered: "Merge now".
  - The merge, at 17:38:19 UTC (12:38 US Eastern time), with "Create a
    merge commit", and only if the branch's tip was still `86d9e14`. Since
    then `main` is at `891c1c0`, a merge commit with the parents `c59ffa4`
    and `86d9e14`, and its files are those of `86d9e14`. So every commit of
    M16 to M19 is on `main` under the id that this file and the changelog
    name, and so are the three records that M20 still lacked there,
    `24455c7`, `e8df60b` and `86d9e14`. Auto-fix was for that pull request,
    and is over.
  - Two faults in what Claude told him before the merge. Claude found both
    after it, and told him in the report of the merge. First, Claude said
    that the iOS build had never run on M20's code, and that it was not
    known whether the joined code builds for iOS. That was wrong: CI ran on
    the pull request at the join, `5064d72`, from 17:13 to 17:22 UTC, and
    all 15 checks passed there, the iOS build among them (run 51632238725).
    `86d9e14` differs from `5064d72` in this file and the changelog only.
    Second, Claude recommended the merge and did not say again what the
    record of the pull request has as Claude's advice: no merge before the
    first cycle run on the FAA's files of 12/24/2026 has been read. Both
    questions said that the merge puts 69 new charts and two regions into
    the cycle, and that the first run on the schedule after it publishes a
    whole set by itself. Neither said that the boundaries of the 69 charts
    were measured on the editions of 12/24/2026, and that the cycle's run
    of 11:28 UTC still got the files of 10/29/2026.
  - What the merge does. The chart list on `main` has 125 charts and two
    regions, and the chart cycle builds viGeo from `main`. The first run on
    the schedule after the merge counts the 69 charts and both regions as
    new, makes a whole set, and publishes it by itself if every chart and
    both regions pass: 125 tile files, two overview files and the manifest.
    The publishing job has never run with more than 56 charts, and the
    region jobs have never run. If the FAA still serves the files of
    10/29/2026 then, the run tiles those sheets with boundaries that were
    measured on the next edition. The sheet check holds the set back if a
    sheet has another size or place, and it cannot see a frame that moved
    within a sheet. At the merge, no run of the cycle had started since
    the one of 11:28 UTC.
  - Claude's reading, which is not his words: he decided the merge, and
    nothing else. M17 and M19 are finished only when a published set holds
    the two overview files. The verify item of M17's first block is still
    open, and by his "Not now" Claude does not ask the FAA until he says
    so. This record is a local commit on the branch
    `claude/record-merge-of-pr5`, cut from `main` at `891c1c0`, and its
    push is asked for apart. So are any run of the cycle by hand, any
    change to the cycle's workflow on GitHub, the upload of the four
    elevation files, any download, `cargo publish` and the tags.
  - The cycle stays on, decided by the owner on 2026-12-24, at about 12:45
    US Eastern time. In the report of the merge Claude told him of the two
    faults, and that the next run of the cycle may tile the sheets of
    10/29/2026 with the newer boundaries. Claude recommended leaving the
    cycle on, and asked: "Do you want me to switch the chart cycle's
    workflow off on GitHub until the FAA serves the files of 12/24/2026?"
    He answered: "Leave it on". So the cycle's workflow and its schedule
    are as they were, and the next run on the schedule makes the set by
    itself. Before his answer, CI had passed on `main` at `891c1c0`, with
    all 15 jobs (run 51636130857), the iOS build among them. At 17:47 UTC
    no run of the cycle had started since the one of 11:28 UTC.
  - The push of these records, decided by the owner on 2026-12-24, at about
    12:50 US Eastern time. Claude asked: "Do you want me to push the branch
    claude/record-merge-of-pr5 to GitHub and open a pull request into main
    for it, with the other session's record commit f2ce383 carried in it?"
    He answered: "Yes, push it". So the branch
    `claude/record-merge-of-pr5`, cut from `main` at `891c1c0`, goes to
    GitHub in a pull request into `main`, ready for review and not a
    draft, with four commits of documents: `ffac25c`, `0e0a10a`, the other
    session's record, and this one. The other session's record is the
    bullet above this one. Its commit `f2ce383` is `04b08e1` here, with no
    word changed: it and Claude's record added their text at the same two
    places, and both texts are kept whole, with that session's first. What
    it says about a local commit that is not on GitHub was true before
    this push. That session left the app's list of sessions after the
    merge, and an answer to it could not be delivered.
  - He asked for that push and that pull request, and for nothing else.
    The merge needs his go, or he makes it himself. His decisions on
    Auto-fix were for pull requests 1 to 5 only: until he says that it
    holds for this one, no repair is pushed to the branch without asking.
    This record is the last commit before that push.
- A fault in the reader of 0.1.0, reported by the owner on 2026-12-24, at
  about 12:00 US Eastern time, and its repair. He gave Claude a report, as
  text: "In vigeo-format-geotiff 0.1.0, read_tile in src/reader.rs takes
  TileWidth and TileLength from the header with no upper limit. With both at
  2^31 (type LONG) and one tile, tile_width * tile_height * pixel overflows
  and a read panics (line 535 with overflow checks, line 591 without).
  Wanted: Error::Malformed. From the code, not tried: a large tile size that
  does not overflow makes decoded.resize ask for that many bytes." Claude's
  reading, which is not his words: the report is his request for the repair,
  on the Mac, and for nothing else. It is a repair and not a milestone, so
  Claude did not restate a goal and wait first, as working rule 3 has it for
  a milestone.
  - `main` on GitHub was at `c59ffa4` then. The owner had merged pull request
    4 himself, at 16:49 UTC on 2026-12-24, with "Rebase and merge", so `main`
    held M20 under new commit ids, and its crates are the files that 0.1.0
    was published from. Pull request 5 was merged at 17:38 UTC that day,
    with a merge commit, while this repair's comparisons ran: `main` was at
    `891c1c0` then, with M16 to M19. The record of that merge, above, says
    who made it. Until the rebase that is told below, this branch's copy of
    this file had nothing of M16 to M19.
  - Where it is: the branch `claude/reader-tile-size-limit`, cut from `main`
    at `c59ffa4`, in a work tree of its own, `.scratch/reader-limit/work` of
    the main checkout. The main checkout stood in the middle of another
    session's merge, and was not touched. The work is three commits:
    `7c6fefe`, the repair with its tests, `9fa79a5`, the documents, and the
    commit of the changelog and this record after them. (Since the rebase
    they are `ac478dd`, `860aaf7` and the commit after those: see below.)
  - Both parts of the report are so, and three more faults of the same kind
    were found: a tile whose right edge lies at column 2^32, the length of a
    row in a file in strips, and the rows of a strip with no compression.
    CHANGELOG.md has each, with the panics of 0.1.0's reader, the repair,
    and what was checked and what was not.
  - These are Claude's choices, and the owner has not reviewed them yet. A
    read holds a tile's size and a row's length against the stored data
    before it takes memory: LZW data decodes to 3,839 bytes for each 9 bits
    at most. The check is made when a read reaches a tile or a strip, not
    when the file is opened. The errors have the words that were there.
    Memory that the system does not give is an `Error::Io` of the kind
    `OutOfMemory`, with no new kind of error. The strips were repaired too,
    though the report names tiles.
  - Open, and his to decide: an upper limit of the reader's own for a tile's
    size. Without one, a valid file whose data expands a few thousand times
    still makes the reader take that memory. Such a limit refuses some valid
    files, so none was added. A caller can set its own, with `block_size()`,
    before it reads a tile, and `docs/elevation.md` says so.
  - The test data in this work tree is a copy on disk of the folder in M20's
    work tree. Nothing was downloaded.
  - The push, decided by the owner on 2026-12-24, at about 12:35 US Eastern
    time. Claude had told him that the repair was committed on the Mac, and
    that six of the eight chart comparisons with GDAL were still running. He
    wrote: "When they finish, you can also add on top of it that you can just
    go on and push", so that he can show the result. That is his go for this
    push: the branch `claude/reader-tile-size-limit` goes to GitHub once every
    comparison has passed. All eight passed. Claude's reading, which is not
    his words: he said to push, and named no pull request, so Claude pushes
    the branch and asks him about a pull request. CI runs on a pull request
    and on `main` only, so it does not run on this push. The push does not
    touch `main`, and the chart cycle builds viGeo from `main`, so nothing
    that is published changes. The branch is not joined with `main` as it is
    now, at `891c1c0`: every check ran on the branch as cut from `c59ffa4`.
    Between the two, nothing changed in `crates/format-geotiff`, in
    `crates/core` or in `docs/elevation.md`. The branch went to GitHub at
    `9bc7efc`, at about 12:50 US Eastern time.
  - The pull request, and the rebase, decided by the owner on 2026-12-24,
    just after that push. Claude asked: "Do you want me to merge main into
    the branch claude/reader-tile-size-limit, run the checks again, and open
    a pull request into main for it?" He answered: "Yes, open the PR". Claude
    merged `main` into the branch on the Mac, in a merge commit that was
    never pushed, and was running the checks on it when he wrote: "There's an
    active PR. Make sure to rebase before pushing". The pull request that
    was open then was number 6, from the branch `claude/record-merge-of-pr5`,
    with another session's records of the merge of pull request 5. A little
    later he wrote: "The other PR was merged successfuly". Pull request 6
    was merged at 18:04 UTC, with a merge commit, and `main` is at `74422e1`
    since then.
  - Claude's reading of those words, which is not his words: the branch is to
    lie on top of `main` as it is after pull request 6, as a straight line of
    commits with no merge commit, so that its pull request has no conflict
    and can be merged with "Rebase and merge" too. With the merge commit
    that would not work: a replay of the third commit onto `main` stops at a
    conflict in this file. And a rebase of a branch that is on GitHub already
    can only be pushed by replacing that branch, so his words cover that one
    forced push.
  - What was done. The local merge commit was dropped. The three commits were
    made again on `main` at `74422e1`, each with the same change: `ac478dd`
    for `7c6fefe`, `860aaf7` for `9fa79a5`, and the commit of the changelog
    and this record for `9bc7efc`. One file had a conflict, this one: it is
    `main`'s file with this record after it. A first rebase, onto `main` at
    `891c1c0`, was made before pull request 6 was merged, and was never
    pushed. The push replaces the branch on GitHub only if it is still at
    `9bc7efc` there. Since that push, the ids `7c6fefe`, `9fa79a5` and
    `9bc7efc` are on no branch on GitHub. Claude had given him `9bc7efc` as
    the commit to take the two crates from, and gives him the new one with
    the report.
  - Checked on the Mac after the rebase, on the three commits as they lie on
    `main` at `891c1c0`. `main` at `74422e1` differs from that in
    CHANGELOG.md and this file only, so the code is the same, file for file.
    The format check and the lints are clean. 391 tests pass with 37
    ignored, and 428 with the ignored ones in a release build.
    `scripts/compare.sh` passes for all nine samples, each with 56 tests,
    and no snapshot changed. `scripts/compare-elevation.sh` passes. The Mac's
    load average was between 13 and 40, so no time of these runs counts. Not
    checked: anything on GitHub, until CI has run on the pull request.
  - A fault in what Claude told him and wrote here first: that he had merged
    pull request 5 himself. The record of that merge, above, has it right.
  - He asked for the pull request, and for nothing else. `main` stays where
    it is, and the chart cycle builds viGeo from `main`, so the pull request
    changes nothing that is published. The merge needs his go, or he makes
    it himself. His decisions on Auto-fix for the other pull requests were
    for those only: until he says that it holds for this one, no repair is
    pushed to the branch without asking. This record is the last commit
    before the push that opens the pull request.
  - Still to ask for, each apart: the merge of the pull request, any later
    push to the branch, a new version of `vigeo-format-geotiff` with its
    publish, which cannot be undone, and any tag. Version 0.1.0 on crates.io
    has the faults until then.
  - The pull request is number 7 of AlexJVig/viGeo, opened at 18:18 UTC on
    2026-12-24, with the branch at `ab5ed5b`. GitHub showed it as mergeable,
    with no conflict, and CI started on it with 15 checks.
  - Auto-fix for pull request 7, decided by the owner on 2026-12-24, at
    about 13:20 US Eastern time. The app showed Auto-fix as on for the pull
    request when it was opened, and as set to archive this session when the
    pull request is merged or closed. Claude had set neither. Claude asked:
    "Do you want Auto-fix to hold for pull request 7 of AlexJVig/viGeo, so
    that I push repairs to the branch claude/reader-tile-size-limit without
    asking each time?" He answered: "Yes, Auto-fix holds". It is the same as
    for pull requests 1 to 5. It covers a failing CI check, a merge conflict
    with `main`, and a review comment on the pull request. For those, Claude
    repairs, checks, commits and pushes to the branch
    `claude/reader-tile-size-limit` without asking first. This is an
    exception to working rule 5 ("Ask me before each push"), and it holds
    for this pull request only. It does not merge: the merge still needs his
    go. A push to the branch that is not such a repair, every push
    elsewhere, each publish and any tag are asked for apart, as before.
  - A conflict with `main` is resolved under Auto-fix by merging `main` into
    the branch, never by a rebase or a forced push. The branch then has a
    merge commit, and "Rebase and merge" may no longer work for the pull
    request, as it did not for pull request 5. Claude tells him when that
    happens. His "rebase before pushing" was for the push that opened the
    pull request.
  - Claude's own limit, which is Claude's choice and not his words: a repair
    that would change what the reader gives for a file, what a test checks,
    a threshold of the comparison, a chart's boundary, a snapshot's
    checksum, or any decision of the owner's is not made. Claude stops and
    asks him.
  - This record is a local commit on the branch, after `ab5ed5b`. It is not
    a repair, so Claude does not push it by itself: it goes to GitHub with
    the next push to the branch. He said nothing on the switch that archives
    the session, and Claude left it as the app set it.
  - The merge, decided by the owner on 2026-12-24, at about 13:25 US Eastern
    time. Claude had told him that 9 of the 15 checks had passed and that
    none had failed. He wrote: "Rebase-Merge it when all checks have passed".
    That is his go for the merge of pull request 7, with "Rebase and merge",
    once all 15 checks have passed at `ab5ed5b`. Claude's reading, which is
    not his words: a check that fails, is cancelled or does not run is not a
    check that passed. Then Claude does not merge, and tells him. The merge
    is made only if the pull request's head is still `ab5ed5b`. To know when
    the checks are through, Claude waits on them with one command, which his
    words ask for. His go is for this merge, and for nothing else: the new
    version, its publish and any tag are asked for apart.
  - The app is set to archive this session when the pull request is merged.
    So the record of the merge itself, and both ids of each commit for the
    changelog, may fall to another session. This commit and the one before
    it are local, on the branch `claude/reader-tile-size-limit`, in the work
    tree `.scratch/reader-limit/work`. Their way to `main` needs his go.
  - The merge of pull request 7, made by Claude on the owner's word, on
    2026-12-24, at 18:29:35 UTC (13:29 US Eastern time), with "Rebase and
    merge", and only if the pull request's head was still `ab5ed5b`. Before
    it, all 15 checks had passed on the pull request at `ab5ed5b` (run
    51642396989): the format check, the lints and the tests, the nine chart
    comparisons, the elevation files, the browser's build run in Node, the
    Arm Linux machine, and the Android and iOS builds. Since then `main` is
    at `2d378d8`, and the chart cycle builds viGeo from it. The files are
    those of the branch at `ab5ed5b`, and each of the three commits is the
    same change under a new id: `0223b91`, `50891fc` and `2d378d8`, for
    `ac478dd`, `860aaf7` and `ab5ed5b`. CHANGELOG.md has both ids. The repair
    changes no tile byte, no script of the cycle and no chart, so the cycle
    makes the sets that it made before. Auto-fix was for that pull request,
    and is over. GitHub kept the branch `claude/reader-tile-size-limit`
    after the merge.
  - What the bullets above say about a merge that needs his go was true
    before that merge. CI started on `main` at `2d378d8` (run 51644096807),
    and was running when this was written. The session was not archived at
    the merge, so these records were made in it: the two commits that were
    local, and this one, are on the branch `claude/record-merge-of-pr7`, cut
    from `main` at `2d378d8`. They change this file and the changelog only.
    Their push needs his go.
  - Still to ask for, each apart: the push of these records, a new version
    of `vigeo-format-geotiff` with its publish, which cannot be undone, and
    any tag. Version 0.1.0 on crates.io has the faults until a new version
    is published. Still open, and his to decide: an upper limit of the
    reader's own for a tile's size.
- After the merge of pull request 5, on 2026-12-24: the merge of pull
  request 6, and the four elevation files as release files.
  - The merge of pull request 6, made by Claude on the owner's word. With
    the report of the push Claude asked: "Do you want me to merge pull
    request 6 into main with a merge commit when its checks have passed,
    also if only the iOS build got no machine?" He answered: "Yes, merge
    it". At `9cc89a2`, 14 of the 15 checks passed, and the iOS build was
    cancelled with no machine and no step. Claude merged at 18:04:55 UTC,
    with a merge commit, and only if the branch's tip was still `9cc89a2`.
    `main` is at `74422e1`, with the parents `891c1c0` and `9cc89a2` and
    the files of `9cc89a2`. He had not said that Auto-fix holds for pull
    request 6, and no repair was needed.
  - CI on `main` at `74422e1` (run 51640245412): 14 jobs passed, and the
    iOS build got no machine again, so the run ended as failed. Claude
    started that one job again, without asking, which changes nothing in
    the repo. It got a machine and passed, and the run shows all 15 jobs
    as passed.
  - The upload, decided by the owner at about 13:25 US Eastern time. He
    wrote: "Upload the four elevation files." So the four USGS files are
    release files of the repo since 18:27 UTC, under the tag
    `sample-elevation-2026-12-24`, which GitHub put at `74422e1`:
    172,077,035 bytes together, unaltered. Each file on the Mac had its
    pinned SHA-256 before the upload. The release was a draft until
    GitHub's own SHA-256 of each stored file had been read, and each is
    the pinned one. Each file's address answers with the status 200 and
    the file's length, by its headers. The release is not marked as the
    latest one, and the cycle looks only at releases whose tag starts with
    `charts-`. Not checked: no file was fetched back from the release,
    because a download needs his go, and the fetch script was not run
    against it.
  - The release's notes are Claude's words, in the form of the notes of
    the sample charts. They give the source, the sizes and the checksums,
    and say: "Credit: U.S. Geological Survey. The USGS says that data it
    authored or produced are considered to be in the U.S. public domain."
    For that, Claude had the USGS's page "Copyrights and Credits" read
    that day, by a helper that saved nothing.
  - With the upload, the fetch script's comment and `docs/elevation.md`
    say that the copies are kept, where they said "to be kept", in the
    commit before this record. Only a comment changes in the script. The script is the key of CI's
    cache for the four files, so the next run of CI fetches them anew,
    from the USGS first.
  - Claude's reading, which is not his words: M20's "done when" is met.
    The comparison of the four files passed in CI, on the pull request and
    on `main`. Every chart comparison passed there, and no snapshot
    changed. The two crates are on crates.io. He has not said that M20 is
    closed.
  - The chart cycle: at 18:28 UTC no run had started since the one of
    11:28 UTC, and the newest set was still `charts-2026-10-29-6`. So the
    first run with the 125 charts and the two regions has not happened,
    and M17 and M19 are not finished.
  - The push of this record, and how it is merged, decided by the owner at
    about 13:30 US Eastern time. Claude asked: "Do you want me to push the
    branch claude/record-elevation-upload to GitHub, open a pull request
    into main for it, and merge it with a merge commit when its checks
    have passed, also if only the iOS build got no machine?" He answered:
    "push and rebase-merge. Notice PR #7 was merged too". So the branch
    goes to GitHub in a pull request into `main`, and Claude merges it
    with "Rebase and merge", not with a merge commit, when its checks
    have passed, also if only the iOS build got no machine. With that
    kind of merge the two commits get new ids on `main`, so this record
    names them by what they do, and not by an id.
  - Pull request 7, the reader's repair, is the bullet above this one. By
    GitHub it was merged at 18:29:35 UTC on 2026-12-24, with "Rebase and
    merge": on `main` its three commits are `0223b91`, `50891fc` and
    `2d378d8`. This session did not make that merge. So `main` holds a
    reader that is not the one of `vigeo-format-geotiff` 0.1.0 on
    crates.io, as that bullet says. This record's two commits were made
    on `main` at `74422e1` first. They were put onto `main` at `2d378d8`
    on the Mac before the push, when nothing of them was on GitHub. This
    file had a conflict, and it is `main`'s file with this bullet after
    the bullet of the repair.
  - He asked for the merge of pull request 6, for the upload, and for
    this push with its merge, and for nothing else. Any run of the cycle
    by hand, any change to the cycle's workflow on GitHub, any download,
    `cargo publish` and the tags of a version are asked for apart, as
    before. This record is the last commit before that push.
- Version 0.1.1 of the reader, decided by the owner on 2026-12-24, at about
  14:00 US Eastern time. He wrote: "Publish the new reader version to
  crates.io". Claude prepared the version on the Mac first, published
  nothing, and put one question to him, because a publish cannot be undone.
  - Before that, the merge of pull request 8, which no record has yet. On
    his "push and rebase-merge", Claude merged it at 18:47 UTC on
    2026-12-24, with "Rebase and merge": `main` is at `e58c303`. The two
    commits are `57f0acb` and `e58c303` there, for the branch's `d0eebb4`
    and `54ec672`, and the files are the same. 14 of the pull request's 15
    checks had passed, and the iOS build had got no machine, which his go
    covered. CI then passed on `main` at `e58c303` with all 15 jobs (run
    51646822214). The elevation job of the pull request fetched the four
    files from the USGS anew, and each pin held, so the release files were
    not needed there.
  - The version, which is Claude's choice: 0.1.1 of `vigeo-format-geotiff`,
    because the repair changed no public item, so that a caller of 0.1.0
    needs no change. The crate has a version of its own in its manifest
    since the commit before this record, where it took the workspace's.
    `vigeo-core` stays at 0.1.0: nothing changed in `crates/core` since it
    was published. The other seven crates stay as they are. The crate's
    README, `docs/elevation.md`, `docs/release.md` and the changelog name
    the version.
  - Checked on the Mac, on `main` at `e58c303` with that commit: the format
    check and the lints are clean, and 391 tests pass with 37 ignored. A dry
    run of the publish packs 21 files and builds the package against
    `vigeo-core` 0.1.0 as crates.io has it. For the dry run cargo read the
    index of crates.io, and took `vigeo-core` from it if it was not on the
    Mac already. Not checked on the Mac: the chart comparisons, because the
    commit changes a version number and words. CI makes them on the pull
    request.
  - The other session. The session that built the repair told this session
    that it had prepared no version, so nothing was made twice. It also
    told that it had written a text for the owner, at his request, which
    asks for a trial of the repair from `main`, with damaged files, before a
    new version is published. Whether that trial was made is not known to
    this session. Claude named it in the question, and recommended to
    publish all the same: every check of the repair had passed on `main`,
    and a 0.1.2 can follow if a trial finds more.
  - His go. Claude asked: "Do you want me to push the branch
    claude/reader-0.1.1 to GitHub as a pull request into main, rebase-merge
    it when its checks have passed (also if only the iOS build got no
    machine), and then publish vigeo-format-geotiff 0.1.1 to crates.io from
    that commit on main?" He answered: "Yes, go ahead".
  - Claude's reading, which is not his words: that go is for that push,
    that pull request, its merge with "Rebase and merge", and the publish of
    that one crate at that version. It is not for a tag, for another crate,
    or for a later version. He has not said that Auto-fix holds for this
    pull request, so no repair is pushed to its branch without asking. If a
    check other than the iOS build fails, Claude does not merge and does not
    publish, and tells him.
  - The order, which is Claude's recommendation and which he accepted with
    the question: the merge first, and the publish from the commit that the
    merge puts on `main`, so that the published crate names a commit of
    `main`. With "Rebase and merge" that commit has another id than the
    branch's. The documents in this pull request say that the reader is on
    crates.io at 0.1.1. That is so only from the publish on, some minutes
    after the merge. If the publish fails, they are wrong until it is made,
    and Claude tells him.
  - Found, and left as it is: the program's manifest still asks for 0.1.0
    or later of the reader. Cargo takes the newest version that fits, which
    is 0.1.1, and the lock file has 0.1.1.
  - Not in this record: the publish itself, and the merge of this pull
    request. Still to ask for, each apart: any tag, any publish of another
    crate, any later version, any download, any run of the cycle by hand
    and any change to the cycle's workflow on GitHub. This record is the
    last commit before the push.
- The FAA's lookup on the afternoon of 2026-12-24, asked on the owner's
  word. At about 13:30 US Eastern time he sent the brief of M17's first
  block a third time, in a new session. Claude built nothing from it: the
  block's four commits are in `main` on GitHub, which was at `2d378d8`, and
  `scripts/cycle-look-test.sh` passed on the checkout. Claude did not ask
  the FAA, because his "Not now" is newer than the brief, and asked: "Do you
  want me to run scripts/cycle-look.sh now, to ask the FAA's lookup service
  for all 125 charts?" He answered: "Yes, run it".
  - Claude's reading, which is not his words: that go is for that one run.
    After it his "Not now" holds as before, and Claude does not ask the FAA
    again until he says so.
  - The run: `scripts/cycle-look.sh`, from 18:36:49 to 18:38:30 UTC, from
    the main checkout, whose scripts and chart list are those of `main` on
    GitHub. It asked the lookup service only and fetched no chart. It ended
    with status 0 and wrote `out/current/editions.json`, which git ignores.
  - What the FAA answered. The files of 10/29/2026 are still the ones in
    effect, for all 125 charts: edition 100 for the 54 sectionals, and
    edition 6 for the 34 terminal area charts and the 37 low charts. The
    date of the next edition is 12/24/2026 for each of the 125. The service
    gave no address for ten terminal area charts, the same ten as before,
    and the script built each. The charts' entries are the same as in the
    file of 06:38 UTC, field for field.
  - So the verify item of M17's first block is still open. By the lookup,
    the files of 12/24/2026 were not in effect at 18:38 UTC on the day of
    their date. What the service answers for `edition=next` after the
    change is still not known. Why the service has not changed is not
    known either.
  - The cycle on GitHub, read at 18:39 UTC: no run since the one of 11:28
    UTC, so none yet from `main` with M16 to M19. The run for the slot of
    16:17 UTC had not started. That run asks the FAA for both editions of
    all 125 charts by itself, and its log shows what it got.
  - This record is a local commit on the branch `claude/m19-ifr-low-one-map`
    on the Mac, on top of `f2ce383`. It is not on GitHub. Its way to
    `main` needs the owner's go.
- The stranger's first run, started on the owner's word, on 2026-12-24, at
  about 14:05 US Eastern time. He asked: "What's the next viGeo step we can
  do, and what's in progress". Claude told him what was in progress, and
  recommended the stranger's workflow, run by hand from `main`, because it
  needs nothing from the FAA or the cycle, had never run, and M14 cannot
  close without it. Claude asked: "Do you want me to start the stranger's
  workflow on GitHub now, from main?" He answered: "Start the workflow".
  - The run: number 51649813202, from 19:07 to 19:08 UTC, from `main` at
    `e58c303`, with the workflow's own inputs, the source `commit` and Rust
    `stable`. It is step 5 of `docs/release.md`, made before steps 1 to 4.
    The run ended as passed.
  - Linux on x86-64, Linux on Arm and macOS on Arm passed every step. On
    each, `rustup update stable` gave Rust 1.101.0, where the machine had
    1.100.1. The program was installed from the commit and printed `vigeo
    0.1.0`. The README's three commands ran as they stand. The tile file
    has 148,954,035 bytes and the README's SHA-256, `9bb644fe…0662a`, on
    all three. The zip file that the README's first line downloads has the
    SHA-256 that the README states for it, `ce01f934…5b53`, on all three.
    So the README's words "expected on every system" hold on these three,
    and a download has now been held against the zip's value.
  - Windows failed, as it may. The program was built and installed there,
    and printed `vigeo 0.1.0`. The README's first line downloaded the zip
    file. The second line failed: the machine's Git Bash has no `unzip`
    ("unzip: command not found"). So the program has never tiled a chart
    on Windows. Nothing is repaired for Windows in 0.1, by his decision.
  - The workflow's belief about rustup held in this run: with the program
    taken from the commit, no machine fetched Rust 1.100.1, which the
    repo's `rust-toolchain.toml` names, by the log of each install. So the
    program was built there with Rust 1.101.0, a newer Rust than the
    1.100.1 of CI and of the Mac, and gave the same bytes. The workflow's
    own comments still say that it was never run and that this was not
    verified.
  - What the run does not show: the install from crates.io, which is step
    8 and M14's "done when", an older Rust than 1.101.0, and a machine
    with no C compiler.
  - Before the run, Claude read the state. No pull request was open, CI
    had passed on `main` at `e58c303`, and no run of the cycle had started
    since the one of 11:28 UTC. Another session was preparing version
    0.1.1 of `vigeo-format-geotiff` on the branch `claude/reader-0.1.1`,
    with nothing committed. Claude did not touch it.
  - The records that were on the Mac only are carried here, with no word
    changed: the three of the merge of pull request 7 (`767c6a3`,
    `99a4789` and `a60e71f` on the branch `claude/record-merge-of-pr7`),
    and the one of the FAA's lookup (`306b46d` on the branch
    `claude/m19-ifr-low-one-map`). Where one says that it is a local
    commit whose push needs his go, that was true when it was written.
    They and this record are five commits of documents on the branch
    `claude/records-of-2026-12-24`, cut from `main` at `e58c303`, in a
    work tree of its own, `.scratch/records/work` of the main checkout.
    Nothing of it is pushed.
  - He said to start the workflow, and nothing else. The push of these
    records, the page, any run of the cycle by hand, any download, `cargo
    publish` and the tags are asked for apart, as before.
  - The push of these records, decided by the owner on 2026-12-24, at about
    14:15 US Eastern time. With the report of the run Claude asked: "Do you
    want me to push the branch claude/records-of-2026-12-24 to GitHub and
    open a pull request into main for it?" He answered: "Yes, push it". So
    the branch goes to GitHub in a pull request into `main`, ready for
    review and not a draft, with six commits of documents: the five above
    and this one. `main` was still at `e58c303` then. What the bullet above
    says about nothing being pushed was true before this push.
  - Pull request 9, "Give the reader version 0.1.1", from the branch
    `claude/reader-0.1.1`, was open then. It is another session's. It and
    this branch both change this file and the changelog, so the one that
    lands second is put on top of the other first.
  - He asked for that push and that pull request, and for nothing else.
    The merge needs his go, or he makes it himself. His decisions on
    Auto-fix were for other pull requests: until he says that it holds for
    this one, no repair is pushed to the branch without asking. This record
    is the last commit before that push.
  - The pull request is number 10 of AlexJVig/viGeo, opened at 19:16 UTC on
    2026-12-24, with the branch at `c5b4567`. GitHub showed it as
    mergeable, and CI started on it with 15 checks. The app showed Auto-fix
    as on for it, and as set to archive this session when the pull request
    is merged or closed. Claude had set neither.
  - The merge, decided by the owner at about 14:20 US Eastern time. Claude
    asked: "Do you want me to merge pull request 10 into main with "Rebase
    and merge" when all its checks have passed?" He answered: "Yes,
    rebase-merge it". So Claude merges it with "Rebase and merge" once all
    15 checks have passed. A check that fails, is cancelled or does not run
    is not one that passed: then there is no merge, and he is told.
  - `main` moved before the checks ended. Pull request 9 was merged at
    19:24:53 UTC, with "Rebase and merge", by the session that made it, and
    `vigeo-format-geotiff` 0.1.1 is on crates.io since 19:25 UTC. That
    session says that both were on his word to it. `main` is at `b1285f1`.
    The bullet of version 0.1.1, above, is that session's. That session
    told this one by a message, and Claude read the merge, `main` and the
    version on GitHub and on crates.io. With
    that, GitHub showed pull request 10 as conflicting, in this file and
    in the changelog. At the old tip 14 checks had passed and one was
    still running when Claude stopped waiting.
  - The app's Auto-fix then told Claude to merge `main` into the branch
    and to push, without asking. Claude did not. He had not said that
    Auto-fix holds for this pull request. And a branch with a merge commit
    cannot be merged with "Rebase and merge" when the replay of its
    commits stops at a conflict, as it does here, and he had said
    "rebase-merge it". Claude told him both ways, and recommended the
    rebase with one forced push.
  - The rebase, on the Mac first. The six commits were made again on
    `main` at `b1285f1`, each with the same lines added and removed, by a
    comparison of each pair: `03e1739`, `1b3c0ca`, `bee9cdb`, `b79b954`,
    `fdfe6cf` and `0aa0b97`, for `92bf263`, `a3aaa25`, `3e0c49d`,
    `8ca1a02`, `cffebce` and `c5b4567`. Two files had a conflict, and each
    keeps both texts whole. In the changelog the paragraph of the merge of
    pull request 7 stands before the paragraph of the version, as it came
    first. In this file the bullet of version 0.1.1 stands before the
    bullet of the FAA's lookup, though the lookup came first. No line of
    `main` is lost. What the carried records and the bullets above say
    about a new version of the reader that still waits, about 0.1.0 as
    the reader on crates.io and about `main` at `e58c303` was true when
    each was written.
  - The forced push, decided by the owner at about 14:30 US Eastern time.
    Claude asked: "Do you want me to replace the branch
    claude/records-of-2026-12-24 on GitHub with the rebased one, with one
    forced push?" He answered: "Yes, force-push it". So the branch on
    GitHub is replaced, only if it is still at `c5b4567` there, with seven
    commits on `main` at `b1285f1`: the six and this one. Since that push
    the six ids that were pushed first are on no branch on GitHub. That go
    is for that one push. He has still not said that Auto-fix holds for
    this pull request. This record is the last commit before that push.
  - The merge of pull request 10, made by the owner on 2026-12-24. The
    forced push went to GitHub at 19:29 UTC, with the branch at `7f35562`,
    and all 15 checks started again. 14 passed. The iOS build did not run:
    GitHub gave it no macOS machine, and cancelled it after 15 minutes with
    no step started. Claude started that one job again, without asking,
    which changes nothing in the repo, and the same happened a second
    time. So Claude did not merge, told him, recommended the merge without
    that check, and asked: "Do you want me to merge pull request 10 into
    main now with "Rebase and merge", without the iOS build check?" He
    answered: "I merged it". He merged it himself on GitHub, at 20:01:00
    UTC (15:01 US Eastern time), with "Rebase and merge".
  - Since then `main` is at `f1b1f36`, with the files of the branch at
    `7f35562`, and each of the seven commits is the same change under a new
    id: `786025d`, `fad55ea`, `daf5d7f`, `bf54f2f`, `579d4b1`, `801ccef`
    and `f1b1f36`, for `03e1739`, `1b3c0ca`, `bee9cdb`, `b79b954`,
    `fdfe6cf`, `0aa0b97` and `7f35562`. GitHub removed the branch. No
    repair was pushed to it under Auto-fix.
  - What is known about the check that did not run: the iOS build had
    passed on `main` at `b1285f1`, and the pull request changed three
    documents only. CI started on `main` at `f1b1f36` at 20:01 UTC, and is
    "not checked" until it has been read. At that time no run of the cycle
    had started since the one of 11:28 UTC.
  - This record is a local commit on the branch
    `claude/record-merge-of-pr10`, cut from `main` at `f1b1f36`, in the
    work tree `.scratch/records/work` of the main checkout. It is not on
    GitHub. Its way to `main` needs the owner's go.
- The versions of the other seven crates: the plan, accepted by the owner on
  2026-12-24, at about 15:10 US Eastern time. After he had merged pull
  request 10 he wrote: "Plan the versions of the other seven crates". The
  seven are the crates whose present files are not on crates.io: `vigeo`
  (the program), `vigeo-proj`, `vigeo-warp`, `vigeo-tiles` and
  `vigeo-format-png`, which are there at 0.0.2, and `vigeo-format-pmtiles`
  and `vigeo-faa-charts`, which are not there. The plan was written that
  afternoon, from `main` at `f1b1f36`, from crates.io as cargo's cache on
  the Mac had it, and from one trial on the Mac. Nothing was pushed,
  published or downloaded for it. It put seven decisions to him, each with a
  recommendation. Claude asked: "Do you accept the plan with the recommended
  option for each of the seven decisions?" He answered: "As recommended".
  The plan is `.scratch/versions/PLAN.md` in the main checkout's folder.
  - What the plan found. `crates/core` on `main` is the published 0.1.0, and
    `crates/format-geotiff` is the published 0.1.1, each with no difference.
    So neither is published again. A version from the files of a milestone
    before M20 cannot be made any more: M20 changed a type in `vigeo-core`
    and had to change `vigeo-proj` and the program for it, and those two, as
    they were before M20, do not build against `vigeo-core` 0.1.0 as
    published. In a trial with no network and no upload, `cargo package
    --locked --offline` packed all seven from `main`'s files, and each built
    from its package against the two published crates.
  - One version for the seven (decision 1). They are published once, from
    `main`, and that version holds M14 to M20. The versions that the plans
    of M15 to M19 named, 0.2.0 and "the next one" four times, are not made.
    Each of those milestones has its version on crates.io with this
    publish. M17 and M19 stay open for their other condition, a published
    set with the overview files.
  - The number is 0.1.0 (decision 2), as the manifests, the program and the
    README have it. The way he did not take: 0.2.0.
  - The program asks for the repaired reader (decision 3): its manifest
    names `vigeo-format-geotiff` "0.1.1", where it named "0.1.0", which
    also let the version with the faults in.
  - When (decision 4): one round, after the cycle's first full run from
    `main`, with 125 charts and both regions, has been read and has passed.
    A fault that it shows is repaired before the publish. The publish does
    not wait for the first run on the FAA's files of 12/24/2026. That
    changes M14's plan, which had nothing published before that run, and a
    changed sheet corrected first. If a sheet has changed, the program says
    so in one line, and a corrected boundary is 0.1.1 of `vigeo-faa-charts`
    and of the program. The ways he did not take: two rounds, with the five
    crates that hold no boundary first, and all seven before the cycle's
    run.
  - The publish does not wait for the public page (decision 5). The page
    comes after the publish and before the tag. Until then the crates'
    homepage address answers 404, as it does for the two that are out.
  - The tag `v0.1.0` (decision 6) goes on the commit that the seven are
    published from, after the stranger's run from crates.io has passed. The
    release's notes say that `vigeo-core` 0.1.0 and `vigeo-format-geotiff`
    0.1.1 came from earlier commits of `main`.
  - After 0.1.0 each crate has its own version (decision 7). A crate gets a
    new version only when its own files changed, as the reader did with
    0.1.1. A change that breaks callers is the next 0.x.0 for that crate
    and for the crates that need it. A tag follows the program's version. A
    milestone ends with new versions of the crates that it changed, and of
    no others. That changes M14's line that all nine go up together, and
    what the plans of M16 to M19 say about a version "for all nine crates".
  - The steps that the plan has after his acceptance: read the cycle's
    first full run. The release commit, in a pull request into `main`. The
    stranger once more, from that commit. The dry run, with the network.
    The publish, with the seven named one by one. The stranger from
    crates.io, which is M14's "done when". The public page. The tag with
    its GitHub release. The closing records and the "About" box.
  - Each of these is asked for apart, when it comes: each push, the merge,
    each run of the stranger's workflow, the publish, turning GitHub Pages
    on, each run of the page's workflow, the tag with its release, and the
    "About" box. The crates.io token is never Claude's to handle.
  - Not known when he accepted: whether the real dry run passes, because it
    needs the network and was not made. Whether crates.io takes the two new
    crates as they are, and whether docs.rs builds the seven. What the
    cycle's first full run shows. When the FAA serves the files of
    12/24/2026, and whether a sheet changed with them. `cargo install vigeo
    --locked` from crates.io has never run.
  - Not in the plan: a new publish of `vigeo-core` or of
    `vigeo-format-geotiff`, hiding the reader's 0.1.0 from new projects (a
    yank), built programs, a repair for Windows, and an upper limit for a
    tile's size in the reader.
  - Claude's reading, which is not his words: he accepted the plan, and so
    the seven decisions and the order of the steps. He gave no go for a
    push, for the publish or for any other step that leaves the Mac. What
    this file says above about the publish of 0.1.0 as open, about 0.2.0
    for M15, about a version at the end of each of M16 to M19 for all nine
    crates, and about a publish that waits for the first run on the FAA's
    files of 12/24/2026 was true before that answer.
- The release commit as prepared on the Mac, on 2026-12-24, after he had
  accepted that plan. It is the plan's second step. These are Claude's
  choices, and the owner has not reviewed them yet. Nothing is pushed.
  CHANGELOG.md has the entry, "The release commit", with what was checked
  and what was not.
  - Where it is: the branch `claude/release-0.1.0`, in the work tree
    `.scratch/records/work` of the main checkout, on top of `main` at
    `f1b1f36`. Its first commit is the record of the merge of pull request
    10, `6ff0d54`, which was on the Mac only. Then come the record of the
    plan (`4752a1a`), the manifest's line (`9b99d45`), the README and the
    docs (`99f820b`), the release document (`455f92e`), and the commit of
    the changelog and this record after them. The branch name
    `claude/record-merge-of-pr10` still stands at `6ff0d54`, on the Mac
    only.
  - What changed. `crates/cli/Cargo.toml` names `vigeo-format-geotiff`
    "0.1.1", and the lock file did not change. The README says where the
    sample's bytes were seen. `docs/release.md` has the steps in the
    accepted order, and a section "The plan of 2026-12-24". CHANGELOG.md has
    the heading "0.1.0" in place of "Unreleased", and says under it that the
    publish of the seven and the tag were still to come.
  - Changed outside the files that the plan named, each a sentence that was
    no longer true: the README's platforms table and its two lines on
    Windows, the program's README, two sentences of `docs/comparison.md`
    and three of `docs/platforms.md`, which said that CI had not run on
    M15's form, and a comment in `.github/workflows/stranger.yml`, which
    said that what rustup does was not verified. M19's record has the lines
    of the README and of `docs/comparison.md` as found and left until he
    says otherwise. Claude's reading, which is not his words: the plan that
    he accepted has the README say where the bytes were seen, and the lines
    beside it said the opposite. crates.io keeps the program's README as it
    is at the publish. No number was made up: the times and the memory of
    GitHub's machines in the docs are still those of the earlier form.
  - The README's new facts, and where each is from. CI passed on `main` at
    `b1285f1` and at `f1b1f36` with every job, the nine comparisons, the Arm
    machine's snapshot test and the browser's build in Node among them. The
    stranger's run of 2026-12-24 gave the README's SHA-256 on GitHub's
    machines with Linux on x86-64, Linux on Arm and macOS on Arm. In that
    run's log no machine, Windows among them, fetched Rust 1.100.1 during
    the install.
  - Checked on the Mac, on the branch. The format check and the lints are
    clean. 391 tests pass, with 37 ignored. `scripts/cycle-new-test.sh`
    makes its 33 checks, and `scripts/cycle-look-test.sh` passes.
    `scripts/compare.sh` passes for the Washington sectional, with 56
    tests, and the tile file has the README's SHA-256. For that the work
    tree got a copy of the Washington chart from the main checkout's
    `testdata/`, which is no download. `cargo package --locked --offline`
    packs the seven crates, each builds from its package, and the program's
    package names the reader at 0.1.1. The Mac's load average was about 80,
    so no time of these runs counts.
  - Not checked: anything on GitHub for this branch. The dry run of the
    publish, which needs the network. The other eight comparisons and the
    elevation files on the Mac: no code changed, and CI runs them.
  - CI passed on `main` at `f1b1f36` (run 51657664462). At 20:18 UTC no run
    of the cycle had started since the one of 11:28 UTC. So the cycle's
    first full run from `main` is still to come, and by the fourth decision
    the publish waits for it.
  - Still to ask for, each apart, when it comes: the push of this branch
    with a pull request into `main`, the merge, the stranger's run from the
    commit, the publish of the seven, the stranger's run from crates.io,
    turning GitHub Pages on, each run of the page's workflow, the tag
    `v0.1.0` with its release, and the "About" box. The dry run of the
    publish asks crates.io for its index and uploads nothing: Claude runs
    it before it asks for the publish.
- The pull request for the release commit, asked for by the owner on
  2026-12-24, at about 16:20 US Eastern time. In a new session, in the main
  checkout, he asked: "Alright, what's the next step in viGeo? Any work left
  not pushed?" Claude held the Mac against GitHub and told him: the branch
  `claude/release-0.1.0`, six commits on top of `main` at `f1b1f36`, was
  the one piece of work that was on the Mac only. Every other local commit
  was on `main` already, as the same text under another id, by a check of
  each added line. No pull request was open. Claude recommended to open
  the pull request now, so that CI runs on it while the cycle's first full
  run is awaited, and asked: "Do you want me to push the branch
  claude/release-0.1.0 to GitHub and open a pull request into main for it,
  which is not to be merged yet?" He answered: "Yes, open the PR".
  - That is his go for this push: the branch `claude/release-0.1.0` goes to
    GitHub, in a pull request into `main`, ready for review and not a
    draft. This record is the last commit before that push. The session
    that pushes is not the one that prepared the branch.
  - Checked before the push, by that session's own run on the branch at
    `c4a611c`, at about 21:25 UTC: `main` on GitHub was still at `f1b1f36`.
    The format check and the lints are clean. 391 tests pass, with 37
    ignored. `scripts/cycle-new-test.sh` makes its 33 checks, and
    `scripts/cycle-look-test.sh` passes. The Mac's load average was about
    48, so no time of these runs counts. Not run again: the Washington
    comparison and `cargo package`, which the session that prepared the
    branch ran.
  - He asked for the pull request, and for nothing else. `main` stays at
    `f1b1f36`, and the chart cycle builds viGeo from `main`, so the pull
    request changes nothing that is published. The merge needs his go, or
    he makes it himself. The stranger's run, the publish of the seven, the
    page, the tag and the "About" box are asked for apart, as before.
  - Auto-fix. His decisions on Auto-fix were each for one pull request.
    Until he says that it holds for this one, no repair is pushed to the
    branch without asking.
  - The cycle's first full run from `main` started while this was written:
    run 51668674203, on the schedule, made at 21:18 UTC from `f1b1f36`. At
    21:24 UTC it was waiting for a machine. It is the first run with 125
    charts and the two region jobs. It is not read yet, and by the plan's
    fourth decision the publish waits until it has been read and has
    passed. Claude read GitHub only, and did not ask the FAA.
  - What the bullet above says about a push that is still to ask for was
    true before this push. CI on GitHub is "not checked" for this branch
    until it has been read.
  - The pull request is number 11 of AlexJVig/viGeo, opened at about 21:25
    UTC on 2026-12-24, with the branch at `cdab4f3`. GitHub showed it as
    mergeable, with no conflict. CI ran on it with 15 checks, and all 15
    passed (run 51669703186), the iOS build among them.
  - Auto-fix for pull request 11. The app showed Auto-fix as off for the
    pull request when it was opened, and as set to archive the session when
    the pull request is merged or closed. Claude had set neither. Claude
    asked: "Do you want Auto-fix to hold for pull request 11 of
    AlexJVig/viGeo, so that I push repairs to the branch
    claude/release-0.1.0 without asking each time?" He answered: "Yes,
    Auto-fix holds". When Claude read the pull request after that answer,
    at 21:57 UTC, it was merged. So no repair was pushed under Auto-fix,
    and Auto-fix is over with the merge.
- The merge of pull request 11, made by the owner on 2026-12-24. He merged
  it himself on GitHub, at 21:57:07 UTC (16:57 US Eastern time), with
  "Rebase and merge", after all 15 checks had passed, and told Claude:
  "Merged it. Now, let's look to the next viGeo step". Since then `main` is
  at `6253e82`, with the files of the branch at `cdab4f3`, and each of the
  seven commits is the same change under a new id: `ea44018`, `61b1636`,
  `4353477`, `b84248d`, `76bf546`, `92bf857` and `6253e82`, for `6ff0d54`,
  `4752a1a`, `9b99d45`, `99f820b`, `455f92e`, `c4a611c` and `cdab4f3`. The
  ids that this file names for the release commit above are the branch's.
  GitHub removed the branch.
  - So the second step of the plan for the versions is done: the release
    commit is on `main`, and the program's manifest there asks for the
    reader at 0.1.1.
  - Claude's reading, which is not his words: he decided the merge, and
    nothing else. The stranger's run from the commit, the publish of the
    seven, the stranger's run from crates.io, turning GitHub Pages on, each
    run of the page's workflow, the tag `v0.1.0` with its release, and the
    "About" box are asked for apart, as before.
  - CI passed on `main` at `6253e82` (run 51674079374), with all 15 jobs,
    the nine comparisons, the elevation files and the iOS build among them.
- The cycle's first full run from `main`, read by Claude on 2026-12-24, on
  the owner's "let's look to the next viGeo step". It is the first step of
  the plan for the versions. Run 51668674203, on the schedule, was made at
  21:18 UTC from `main` at `f1b1f36`. It is the first run with 125 charts
  and with the two region jobs. All 129 jobs passed, and the run published
  the set `charts-2026-10-29-7` by itself, at 22:23 UTC. CHANGELOG.md has
  the entry, "The cycle's first full run", with the numbers.
  - How it was read: the run's jobs, the log of each of the 128 jobs before
    the publishing job, and that job's steps, from GitHub, into the
    session's scratch folder. The manifest of the new set,
    a file of 209 kB of the repo's own release. No tile file was fetched,
    and Claude did not ask the FAA.
  - The FAA, by the run's log, from 21:18 to 21:20 UTC: the files of
    10/29/2026 were still the ones in effect for all 125 charts, edition 100
    for the 54 sectionals and edition 6 for the others, with 12/24/2026 as
    the date of the next edition for each. The service gave no address for
    the same ten terminal area charts, and the script built each. No chart
    was between two editions. So the verify item of M17's first block is
    still open.
  - New were the 33 terminal area charts and the 36 low charts that
    `charts-2026-10-29-6` did not have, and both regions. So the run made a
    whole set, from the files of 10/29/2026.
  - The charts: each of the 125 jobs ends with "every check passed". The
    program held 148.1 to 189.8 MB. One pixel in all is a tie, on the Kansas
    City sectional. `scripts/cycle-chart.sh` ran for the 69 new charts for
    the first time.
  - The sheets: the sheet check passed for all 125, with no corner farther
    than 5.0e-7 of a degree from its place. The boundaries of the 69 new
    charts were measured on the sheets of 12/24/2026, and the run tiled the
    sheets of 10/29/2026, which have the same size and place. The check
    cannot see a frame or an inset that moved within a sheet. The 69 sheets
    of 10/29/2026 were never looked at: no file of them is on the Mac. So
    the crop of those 69 charts in this set rests on the sheet check alone.
    Claude told him so.
  - The regions: both jobs passed, in about ten and seven minutes. The
    overview of `lower-48` is 326 tiles and 118.0 MB, made with 112.9 MB
    held, and the most that a pixel at a seam is see-through is 1.6 %. The
    overview of `lower-48-enroute-low` is 317 tiles and 40.8 MB, made with
    126.1 MB held, and the most is 27.1 %, of the 30 % that he accepted.
  - The set: 128 files, 11.93 GB, with 125 tile files, the two overview
    files and the manifest. The manifest has 125 charts and two regions,
    and its names and sizes are those of the release's files. The
    publishing job took 30 minutes and 54 seconds, of a limit of 45. So the
    cycle's workflow has now run with 125 charts, both region jobs and two
    overview files.
  - A second read, by another session. The session that built M20 read
    the run and the release by itself, and then held its numbers against
    this record: every number that it could compare is the same. It sent
    two facts more, for information, and Claude checked each itself before
    it wrote them here. For each of the 127 files that the manifest names,
    the size and the SHA-256 are the ones that GitHub gives for the
    release's file, and `manifest.json` is the one file that the manifest
    does not name. And each of the 125 chart jobs ran 56 tests, with none
    failed, and printed its sheet line and its line of the boundary's
    places. That session also read the test of the places: it reads the
    alpha of viGeo's own tiles at fixed positions, so it cannot see a frame
    that moved within a sheet either. Claude did not read that test again.
  - What it settles. A published set holds both overview files, which the
    "done when" of M17 and of M19 asks for. Each of M16 to M19 also ends
    with a version on crates.io, and by the plan's first decision that
    comes with the publish of the seven. By the plan's fourth decision the
    publish no longer waits for a run of the cycle. The run showed no
    fault to repair.
  - What comes next, by the plan: the stranger's run from `main` at
    `6253e82`, which needs his go. Then the dry run of the publish, which
    Claude runs, and the publish of the seven, which needs his go.
  - When the FAA serves the files of 12/24/2026, a run on the schedule
    makes a whole new set by itself. `charts-2026-10-29-6` names the
    sectionals as edition 100, and so does this set, as the FAA's lookup
    does: whether `charts-2026-10-29-6` is deleted or corrected is still
    his to decide.
  - This record and the changelog's entry are a local commit on the branch
    `claude/record-merge-of-pr11`, cut from `main` at `6253e82`, in the
    work tree `.scratch/records/work` of the main checkout. It is not on
    GitHub. Its way to `main` needs the owner's go.
- The stranger's run from the release commit, and the dry run of the
  publish, on 2026-12-24. They are the third and the fourth step of the plan
  for the versions. After the report of the cycle's first full run Claude
  asked: "Do you want me to start the stranger's workflow on GitHub now,
  from main at 6253e82, with the program from that commit?" He answered, at
  about 17:30 US Eastern time: "Start the workflow". That go is for that one
  run. CHANGELOG.md has the entry for both checks.
  - The run: 51679025344, started by hand at 22:32:54 UTC, from `main` at
    `6253e82`, with the source `commit` and Rust `stable`. It ended at
    22:33:51 UTC, with success. Linux on x86-64, Linux on Arm and macOS on
    Arm passed. Each got Rust 1.101.0, installed `vigeo 0.1.0` from that
    commit, and tiled the Washington sectional of edition 99 into
    148,954,035 bytes with the SHA-256 that the README states. The zip file
    has the SHA-256 that the README states for it. No machine fetched Rust
    1.100.1 during the install. Windows was tried, and failed at the
    README's second line, as in the first run: its Git Bash has no `unzip`.
    The program was built and installed there. Claude read the log of each
    of the four machines.
  - The dry run. By the plan it is Claude's to run, and it is not among the
    steps that are asked for apart. Claude had told him that it would make
    it after the stranger's run, and made it while that run was going, at
    22:33 UTC: the line of `docs/release.md`, step 4, with the seven crates
    named, in the work tree `.scratch/records/work`, on a clean tree at
    `6253e82`, which was `main` on GitHub. It ended with exit status 0. All
    seven were packed, each was built from its package, and nothing was
    uploaded. Cargo asked crates.io for its index, and fetched no crate:
    what it needed was in its cache on the Mac. Cargo would upload in this
    order: `vigeo-faa-charts`, `vigeo-format-png`, `vigeo-proj`,
    `vigeo-tiles`, `vigeo-warp`, `vigeo-format-pmtiles`, `vigeo`. The
    program's package names the reader at 0.1.1, and its lock file has
    `vigeo-core` 0.1.0 and `vigeo-format-geotiff` 0.1.1 from crates.io.
    Each package holds its README and its license file. For the dry run
    the work tree stood at `6253e82` on no branch, and it is back on the
    record's branch.
  - So the first four steps of the plan are done, each with its check.
    What comes next is the publish of the seven, which needs his go and
    cannot be undone. It is made from a clean tree at `6253e82`, the
    commit on which CI, the stranger and the dry run passed. The crates.io
    token is his: Claude does not read or handle it.
  - Not checked: whether crates.io takes the two new names, whether docs.rs
    builds the six libraries, and `cargo install vigeo --locked` from
    crates.io. Those come with the publish and with the stranger's run
    after it.
  - This record and the changelog's entry are a local commit on the branch
    `claude/record-merge-of-pr11`, after the two above. None of the three
    is on GitHub. Their way to `main` needs the owner's go.
- The publish of the seven crates, decided by the owner on 2026-12-24, at
  about 17:35 US Eastern time. It is the fifth step of the plan for the
  versions. Claude told him what the publish does, and that it cannot be
  undone: the seven names, the commit, the two names that are new on
  crates.io, the READMEs and the chart boundaries that it freezes, the
  homepage address that answers 404 until the page is on, and that the
  token is his. Claude asked: "Do you want me to publish these seven crates
  at 0.1.0 to crates.io now, from main at 6253e82?" He answered: "Yes,
  publish".
  - The publish, from 22:35:49 to 22:36:00 UTC: the line of
    `docs/release.md`, step 5, with the seven named, from a clean tree at
    `6253e82`, which was `main` on GitHub. CI, the stranger's run and the
    dry run had passed on that commit. It ended with exit status 0. Cargo
    uploaded `vigeo-faa-charts`, `vigeo-format-png`, `vigeo-proj`,
    `vigeo-tiles` and `vigeo-warp`, then `vigeo-format-pmtiles`, then
    `vigeo`, and waited for crates.io after each of the three. The upload
    did not stop. His `cargo login` was stored on the Mac, and Claude did
    not read or handle the token.
  - Checked after it. crates.io lists `vigeo`, `vigeo-proj`, `vigeo-warp`,
    `vigeo-tiles`, `vigeo-format-png`, `vigeo-format-pmtiles` and
    `vigeo-faa-charts` at 0.1.0, made from 22:35:53 to 22:35:58 UTC, none
    yanked, each with Rust 1.100 and the MIT license, and it serves the
    README of each. `vigeo-core` is there at 0.1.0 and
    `vigeo-format-geotiff` at 0.1.1, as before. So all nine crates are on
    crates.io with the files of `main`. For these checks Claude asked
    crates.io with `cargo search` and with `curl`, under a client name
    that names nobody.
  - docs.rs, at 22:36 UTC: it had the new crates in its queue and had
    built none of them. It builds them by itself. At 22:37 UTC its queue
    was empty, and it gave the docs of the six libraries as built. For the
    program, which has no library, it gave no docs.
  - The tag `v0.1.0` goes on `6253e82`, by the plan's sixth decision.
  - What it means for the milestones. By the plan's first decision each of
    M15 to M19 has its version on crates.io with this publish, and the
    versions that their plans named are not made. With the set
    `charts-2026-10-29-7`, M17 and M19 have both things that their "done
    when" asks for. M14's "done when" is the stranger's run from
    crates.io, which has not been made. Claude's reading, which is not his
    words: he decided this publish, and nothing else. Whether a milestone
    is closed is his to say.
  - Not checked: `cargo install vigeo --locked` from crates.io. The pages
    of the docs on docs.rs were not read: only its word that they are
    built.
  - Still to ask for, each apart: the stranger's run with the source
    `crates.io`, turning GitHub Pages on, each run of the page's workflow,
    the tag `v0.1.0` with its release, the push of these records, and the
    "About" box.
  - This record and the changelog's entry are a local commit on the branch
    `claude/record-merge-of-pr11`, the fourth there. None is on GitHub.
- The reader's tag, and no yank of its 0.1.0: two decisions of the owner's
  that another session reported, recorded here on his word, on 2026-12-24,
  at about 21:30 US Eastern time. By that session's report he gave both to
  it at about 02:25 UTC on 2026-12-25, which is 21:25 US Eastern time on
  2026-12-24. It is the session "Manage the viGeo reader repair", which he
  opened as his one place to manage the reader's repair. It wrote to the
  session that holds this branch of records, and asked it to record the
  two. This session did not take his words from another session's message.
  It told him what was reported, and asked: "Do you want me to record these
  two decisions in CLAUDE.md on the branch claude/record-merge-of-pr11, as
  the other session reported them?" He answered: "Yes, record them". So the
  questions and the answers below are as that session reported them. This
  session did not see them asked or answered.
  - The tag. That session's question: "Reader version 0.1.1 has no tag. The
    versions plan that you accepted says: "A tag follows the program's
    version." Do you want a tag of its own for vigeo-format-geotiff 0.1.1?"
    His answer: "Tag it". The option's text was: "I make the tag
    vigeo-format-geotiff-v0.1.1 on commit b1285f1 on GitHub. That is a
    push, and a tag stays in practice." That session had recommended no
    tag. By its report it made one push, of `b1285f1` to
    `refs/tags/vigeo-format-geotiff-v0.1.1`, at 02:26:13 UTC, with no local
    ref and no change in any work tree, and the push started no workflow.
  - Read on GitHub by this session, between 02:26 and 02:29 UTC: the tag
    `vigeo-format-geotiff-v0.1.1` is there, on `b1285f1`, the commit that
    the reader's 0.1.1 was published from. It is a lightweight tag, as the
    repo's other tags are, and it has no GitHub release. No tag whose name
    starts with `v` is there.
  - That session's reading, which is not his words: it is the owner saying
    otherwise than the seventh decision of the plan for the versions, for
    this version of this crate. It changes nothing of the tag `v0.1.0`,
    which is still to ask for, and which goes on `6253e82`.
  - No yank. That session's question: "vigeo-format-geotiff 0.1.0 is still
    on crates.io, with the faults. Your other project and the program vigeo
    both ask for 0.1.1 now. Do you want me to yank vigeo-format-geotiff
    0.1.0 on crates.io?" His answer: "Leave it, since a project that asks
    for it gets 0.1.1 anyway. But do correct the labeling so that it
    doesn't appear as 0.1.0 anymore". So 0.1.0 of the reader stays on
    crates.io, and is not yanked. What "the labeling" is, that session did
    not know when it wrote, and it asks him. Nothing was changed for it
    here.
  - Not recorded here: that session also reported an answer of his on a
    second repair of the reader, which another session builds on the branch
    `claude/reader-memory-repair`. Its record belongs with that work.
  - He said to record the two decisions, and nothing else. The changelog
    did not change. This record is a local commit on the branch
    `claude/record-merge-of-pr11`, the sixth there. None is on GitHub, and
    their way to `main` needs his go.
- The stranger's run from crates.io, on the evening of 2026-12-24, US
  Eastern time. It is the sixth step of the plan for the versions. He had
  asked: "What's the next step to work on in viGeo?" Claude named this
  step, and asked: "Do you want me to start the Stranger workflow on GitHub
  now, with the source crates.io?" He answered, at about 21:15 US Eastern
  time: "Start the workflow". That go is for that one run. CHANGELOG.md has
  the entry.
  - The run: 51707882753, started by hand at 02:15:37 UTC on 2026-12-25,
    from `main` at `6253e82`, with the source `crates.io` and Rust
    `stable`. It is the first time that the README's install line, `cargo
    install vigeo --locked`, ran as it stands.
  - The first attempt ended at 02:30:40 UTC as failed, because GitHub gave
    the macOS job no machine. It cancelled that job at 02:30:39 UTC, 15
    minutes after it was queued, with no step started. GitHub's words on
    the job: "The job was not acquired by Runner of type hosted even after
    multiple attempts", with a notice that macOS machines on Arm are short.
    The iOS build of CI had met the same on 2026-12-24. Linux on x86-64 and
    Linux on Arm had passed within a minute, and Windows had failed.
  - The second attempt. Claude started that one job again, in the same run,
    at 02:31:24 UTC, and did not ask first: it is the run that he said to
    start, it reads the repo and writes nothing, and the other three
    results stay. Claude told him at once, and told him that it would not
    try a third time by itself. The job got a machine at 02:41:28 UTC and
    passed at 02:42:18 UTC, and the run ended with success.
  - What the three required machines show. Each got Rust 1.101.0 with the
    README's own line, and installed `vigeo 0.1.0` from crates.io: the
    program and `vigeo-core`, `vigeo-proj`, `vigeo-warp`, `vigeo-tiles`,
    `vigeo-format-png`, `vigeo-format-pmtiles` and `vigeo-faa-charts` at
    0.1.0, `vigeo-format-geotiff` at 0.1.1, and `adler2` 2.0.1,
    `miniz_oxide` 0.9.1 and `weezl` 0.2.1, which are versions of the lock
    file. Each tiled the Washington sectional of edition 99 into
    148,954,035 bytes with the SHA-256 that the README states. The zip file
    has the SHA-256 that the README states for it. No machine fetched Rust
    1.100.1 during the install. The program held 98.2 MB on Linux on
    x86-64, 100.4 MB on Linux on Arm, both on 4 threads, and 78.8 MB on
    macOS, on 3 threads.
  - Windows was tried, and failed at the README's second line, as in both
    runs before: its Git Bash has no `unzip`. The program was installed
    from crates.io there.
  - Claude read the log of each of the four machines.
  - What it means for M14. Its "done when" in the brief is: "a stranger can
    install it and tile a chart from the README alone". By
    `docs/release.md` this run is that check, and it passed. Claude's
    reading, which is not his words: the brief's M14 also builds a public
    page and a tagged release, and neither is there yet. Whether M14 is
    closed is his to say.
  - Still to ask for, each apart: turning GitHub Pages on, each run of the
    page's workflow, the tag `v0.1.0` with its release, the push of these
    records, and the "About" box.
  - This record and the changelog's entry are a local commit on the branch
    `claude/record-merge-of-pr11`, the seventh there. None is on GitHub.
- GitHub Pages turned on, decided by the owner on 2026-12-24, at about
  21:50 US Eastern time. It is the first of the two goes of the plan's
  seventh step, the public page. After the report of the stranger's run
  Claude asked: "Do you want me to turn GitHub Pages on for the repository
  AlexJVig/viGeo now, with GitHub Actions as its source?" He answered: "Do
  step 1, then stop: The public page: turn GitHub Pages on, with GitHub
  Actions as its source". That go is for the setting only. The run of the
  page's workflow, which is what puts the page on the web, needs a go of
  its own.
  - What was done, at 02:50:25 UTC on 2026-12-25: one call to GitHub's API,
    which made the Pages site of the repo with the build type `workflow`
    (`gh api -X POST repos/AlexJVig/viGeo/pages -f build_type=workflow`).
    Before it the repo had no Pages site and no environment, and `main`
    was at `6253e82`.
  - Read back after it. The setting: the build type `workflow`, the address
    `https://alexjvig.github.io/viGeo/`, https enforced, and no domain of
    its own. GitHub made the environment `github-pages` by itself in that
    second, with one rule: only the branch `main` may deploy to it. That
    agrees with the page's workflow, whose two jobs run from `main` only.
    No workflow run started with the setting, and the repo has no
    deployment. At 02:50:56 UTC the address still answered with status 404.
    So nothing is published, and the homepage address that every crate
    names answers 404 until the page's workflow has run.
  - Not checked: the page's workflow, which has never run. The three things
    about GitHub Pages that `docs/release.md` has as not verified are still
    so: whether a file of 149 MB deploys within the 10 minutes, range
    requests in Safari and in Firefox, and what Pages does to a `.pmtiles`
    file or a `.wasm` file by its name.
  - Claude's choice: the call to the API, in place of a click in the repo's
    settings, which sets the same thing. Claude changed no other setting.
  - The cycle, read on GitHub at the same time. Its run on the schedule of
    02:34 UTC (51710309213) was the first from `main` at `6253e82`. It
    asked the FAA, found nothing new against the set `charts-2026-10-29-7`,
    with no warning, and published nothing. Claude read the run's log, and
    did not ask the FAA.
  - Still to ask for, each apart: the run of the page's workflow, the tag
    `v0.1.0` with its release, the push of these records, and the "About"
    box.
  - This record, the changelog's entry and the lines of `docs/release.md`
    are a local commit on the branch `claude/record-merge-of-pr11`, the
    eighth there. None is on GitHub.
- The public page on the web, decided by the owner on 2026-12-24, at about
  22:00 US Eastern time. It is the second go of the plan's seventh step.
  After the report of the Pages setting Claude asked: "Do you want me to
  start the workflow "Public page" on GitHub now, from main, which puts the
  page on the web at https://alexjvig.github.io/viGeo/?" He answered: "Do
  step 7, then stop: The public page: run the workflow "Public page" from
  main, which deploys the page". That go is for that one run. Each later
  run of the page's workflow needs a go of its own. CHANGELOG.md has the
  entry, under "The public page".
  - The run: 51713519284, started by hand at 03:00:15 UTC on 2026-12-25,
    from `main` at `6253e82`. It was the workflow's first run, and it ended
    with success at 03:05:04 UTC. The build job took the sample chart from
    the cache, and its comparison with GDAL passed with 56 tests. The site
    that Pages took is 372,718,392 bytes. The deploy job ran from 03:04:35
    to 03:05:03 UTC, and its deploy step took 25 seconds. GitHub lists one
    deployment to `github-pages`, from `main` at `6253e82`.
  - At the public address, from 03:05:47 UTC. Every part answers with
    status 200: the page, `facts.json`, the tile file, a tile of GDAL's,
    the tiling page with its three files, and the notices. The tile file
    as served has 148,954,035 bytes and the SHA-256 that the README states:
    Claude hashed it as it streamed, and saved nothing. `facts.json` names
    the commit `6253e82` and a clean tree. The homepage address that every
    crate names answers 200 since then.
  - The first of the three risks is settled: the deploy took 25 seconds of
    the 10 minutes.
  - The second risk, as seen. With `curl`, a range request that accepts
    gzip gets bytes of a compressed stream, of 147,851,634 bytes for the
    tile file and of 403,321 bytes for the `.wasm` file. A range request
    that does not accept gzip gets the file's own bytes. So Pages
    compresses both kinds of file by itself. Chromium 156, in the Claude
    app's browser: a request with a range got status 206, no encoding and
    the file's own bytes, at the start and at byte 100,000,000, and the
    page drew both maps with no message in its console. Safari, in the
    simulator of an iPhone 18 Pro with iOS 27.3: the page drew both maps.
    So the fallback, viGeo's tiles on the page as a folder as well, is not
    taken. Firefox is on the Mac, and Claude's tools cannot drive it: not
    checked.
  - The third risk, the one origin for all Pages sites of the account, is
    as it was.
  - The tiling page at the public address, in Chromium. It tiled `Western
    Aleutian Islands West SEC.tif` of edition 99, a file of 8,499,144
    bytes: cropped to the chart's boundary, 1,548 tiles, 23,248,519 bytes,
    in 37.6 s on one thread, with 34.2 MB at most by the program's count.
    The SHA-256 that the page shows is that of the file that the program
    makes on the Mac, built from the same code, in 26.0 s on 8 threads.
    Claude's choice of chart: the tool that hands a file to a page takes
    10 MB at most, and the Washington sectional is larger. Claude then
    removed the tile file from the browser's storage with the page's own
    button. In Safari the tiling page loads, and shows 41,232 MB of
    storage on offer. No chart was tiled there.
  - Found: `facts.json` gives GDAL's 1,827 tiles as 225,040,635 bytes, one
    byte more than `scripts/page.sh` counted on the Mac on 2026-12-22.
    Which tile differs was not looked for. Claude's guess, which was not
    checked: the two builds of GDAL, for x86-64 on GitHub and for Arm on
    the Mac.
  - For the look in Safari Claude booted the simulator of an iPhone 18 Pro,
    which was off, and closed its panel afterwards.
  - Not checked: the page in Firefox, on a phone and in Safari on a Mac, a
    chart tiled by the tiling page in Safari, the Washington sectional in
    the tiling page at the public address, and the look of single pixels
    on the two maps. The iPhone's timing, for which M14's plan put the
    tiling page on this site, is not made.
  - What it means for M14. The stranger's check has passed, the page is
    public, and the README and the notices are there. Of what the brief's
    M14 builds, the tagged release is not there yet. Claude's reading,
    which is not his words: whether M14 is closed is his to say.
  - Still to ask for, each apart: the tag `v0.1.0` with its release, the
    push of these records, the "About" box, and any later run of the
    page's workflow.
  - This record, the changelog's entry and the lines of `docs/release.md`
    are a local commit on the branch `claude/record-merge-of-pr11`, the
    ninth there. None is on GitHub.
- The tag `v0.1.0` and its GitHub release, decided by the owner on
  2026-12-24, at about 22:25 US Eastern time. It is the plan's eighth step.
  After the report of the public page Claude asked: "Do you want me to make
  the tag v0.1.0 on commit 6253e82, with its GitHub release, now?" He
  answered: "Do step 8, then stop: The tag v0.1.0 and its GitHub release, on
  commit 6253e82". That go is for that tag and that release. CHANGELOG.md
  has the entry, under "The tag and the release".
  - Before it, at 03:28:21 UTC on 2026-12-25: `main` on GitHub was at
    `6253e82`, CI had passed there (run 51674079374), and no tag started
    with `v0`. The workflows start on a push to `main`, on a pull request,
    on the schedule or by hand, so a tag starts none. The cycle finds its
    sets by the `charts-` at the start of a tag.
  - The command, as `docs/release.md` has it: `gh release create v0.1.0
    --target 6253e8272f7013dbf8bf78dfad5c3c67b6d63d4e --latest --title
    "viGeo 0.1.0" --notes-file <file>`. It ended with status 0 at 03:28:26
    UTC, and GitHub gives 03:28:25 UTC as the time of publishing.
  - Read back at 03:28:38 UTC. The tag `v0.1.0` points at the commit
    `6253e82`. It is a lightweight tag, as the reader's is. The release is
    "viGeo 0.1.0", no draft and no prerelease, with no file.
    `releases/latest` answers `v0.1.0`: the "Latest" label moved there from
    `sample-chart-washington-99`. No run started. Each of the four
    addresses in the notes answered 200, and so did the source archive of
    the tag.
  - The notes are Claude's words, made from the README's, with the content
    that M14's plan and the versions plan list: what viGeo is, that the
    output is not certified for navigation, the install line with Rust
    1.100, the two pages' addresses, the comparison with GDAL in three
    lines with the README's numbers, that the release holds no built
    program and no tiles, the seven crates of this commit, and the two that
    were published earlier. They link to the README at the tag and to the
    changelog on `main`. The title, "viGeo 0.1.0", is Claude's choice. The
    owner did not read the notes before they were published. They can be
    changed afterwards, and the tag cannot be moved without a trace.
  - One departure from step 8's words. Step 8 has the two earlier crates
    "from earlier commits of `main`". The notes say "from earlier commits":
    `vigeo-core` 0.1.0 was published from `e0f51e3`, a commit of pull
    request 4's branch, which is on `main` under another id. The notes add
    that their files are the same at this tag. Claude checked that with
    git: `crates/core` and the workspace's `Cargo.toml` are the same at
    `e0f51e3` and at `6253e82`, and `crates/format-geotiff` and that file at
    `b1285f1` and at `6253e82`. The packed crates on crates.io were not
    fetched and compared.
  - The notes' file is in the session's scratch folder, and is not in the
    repo. GitHub has the text.
  - Step 8's second check is still open: the next run of the cycle on the
    schedule after the release. Its slot is 04:17 UTC, GitHub starts these
    runs late, and none had started at 03:28:38 UTC. It is to be read from
    GitHub's log, with no question to the FAA.
  - What it means for M14. Of what the brief's M14 builds, all is there
    now: the README, the public page and a tagged release. Its "done when"
    check passed with the stranger's run from crates.io. Claude's reading,
    which is not his words: whether M14 is closed is his to say.
  - Still to ask for, each apart: the push of these records, which is the
    plan's ninth step, the "About" box, and any later run of the page's
    workflow.
  - This record, the changelog's entry and the lines of `docs/release.md`
    are a local commit on the branch `claude/record-merge-of-pr11`, the
    tenth there. None is on GitHub.
- The pull request for these records, asked for by the owner on
  2026-12-24, at about 22:35 US Eastern time, with the app's "Create PR".
  It is the first half of the plan's ninth step. After the report of the
  tag Claude had asked: "Do you want me to push the branch
  claude/record-merge-of-pr11 to GitHub and open a pull request into main
  for its ten record commits?" His answer was the app's "Create PR", for a
  pull request that is ready for review and not a draft. That is his
  request for this push.
  - The app's request named the branch of the main checkout,
    `claude/m19-ifr-low-one-map`, because the app does not know of the
    second work tree. Claude's reading, which is not his words: he asked
    for the pull request of this session's changes, which are the records
    on `claude/record-merge-of-pr11`, as the question had it. The branch
    `claude/m19-ifr-low-one-map` was not pushed. It is merged since pull
    request 5, and what its two local commits record is on `main` already,
    under other ids.
  - Before the push, at 03:35 UTC on 2026-12-25: `main` on GitHub was at
    `6253e82`, the branch was ten commits ahead of it and none behind, and
    no pull request was open. The branch changes three documents,
    `CLAUDE.md`, `CHANGELOG.md` and `docs/release.md`, and no code. Its
    text names none of its own commits by id, so a merge by rebase loses
    nothing.
  - He asked for the pull request, and for nothing else. The merge needs
    his go, or he makes it himself. His decisions on Auto-fix were each for
    one pull request. Until he says that it holds for this one, no repair
    is pushed to the branch without asking. The "About" box and any later
    run of the page's workflow are asked for apart, as before.
  - What the bullets above say about records that are not on GitHub was
    true before this push. This record is the eleventh commit of the
    branch, and the last before the push.
- The merge of pull request 12, made by the owner on 2026-12-24, shortly
  before 23:00 US Eastern time. The pull request of these records was
  number 12 of AlexJVig/viGeo, opened at 03:36:28 UTC on 2026-12-25, with
  the branch `claude/record-merge-of-pr11` at `59895a9`, eleven commits. He
  merged it himself on GitHub, at 03:57:41 UTC, with "Rebase and merge",
  and told Claude: "merged". Since then `main` holds these records, at
  `71980f1`. The files are those of the branch at `59895a9`: the two trees
  are the same. Each of the eleven commits is the same change under a new
  id, and no document names the branch's ids. GitHub removed the branch.
  The tag `v0.1.0` stays on `6253e82`, which is in `main`'s history. That
  is the first half of the plan's ninth step.
  - The checks. CI ran on the pull request at `59895a9` (run 51718177734),
    with 15 checks. 14 passed: all nine comparisons with GDAL, the
    elevation files, the format check with the lints and the tests, the
    Arm Linux machine, the Android build and the browser's build. The iOS
    build did not run: GitHub gave it no machine, and cancelled it at
    03:51:32 UTC, 15 minutes after it was queued, with no step started. So
    GitHub counts that run as failed. The pull request changed documents
    only. CI started on `main` at `71980f1` with the merge (run
    51720745490), and was queued at 03:58 UTC.
  - Auto-fix for pull request 12. The app showed Auto-fix as on for the
    pull request when it was opened, and as set to archive this session
    when the pull request is merged or closed. Claude had set neither. So
    Claude asked: "Do you want Auto-fix to hold for pull request 12 of
    AlexJVig/viGeo, so that I push repairs to the branch
    claude/record-merge-of-pr11 without asking each time?" He answered:
    "Yes, Auto-fix holds". His answer reached Claude in the minute of the
    merge, and no event came and no repair was made under it. It was for
    that pull request, and is over.
  - The chart cycle builds viGeo from `main`. The eleven commits change
    three documents and no code, so the cycle makes the sets that it made
    before.
  - Step 8's second check is still open: the first run of the cycle on the
    schedule after the release. At 03:58 UTC on 2026-12-25 none had
    started since the run of 02:34 UTC.
  - Claude's reading, which is not his words: he decided the merge, and
    nothing else. Still to ask for, each apart: the "About" box, which is
    the last thing in the plan's ninth step, the push of this record, and
    any later run of the page's workflow.
  - This record is a local commit on the branch
    `claude/record-merge-of-pr12`, cut from `main` at `71980f1`, in the
    records work tree. It is not on GitHub.
- The reader's second repair, for memory: the test that found two faults,
  the owner's go, and what was built. All of it on the evening of
  2026-12-24, US Eastern time, which is the night of 2026-12-25 in UTC.
  - The test. At 23:17 UTC on 2026-12-24 (18:17 US Eastern time) a brief
    reached a viGeo session, as pasted text with no words of the owner's
    beside it. It was written for another session. It asked for a test of
    the reader's repair of that day (`2d378d8` of `main`, which is
    `vigeo-format-geotiff` 0.1.1) by a session that had not built it, with
    nothing changed in the viGeo folder and nothing written to GitHub.
    Claude ran what needs only the reader, in the session's scratch folder
    outside the repo, with no network, and told him where the brief had
    arrived. One case of the brief is about code that is not viGeo's, and
    was not run.
  - What the test found. No damaged file made the reader panic, and every
    good file on the Mac was read as versions 0.1.0 and 0.1.1 read it. Two
    faults on memory, which CHANGELOG.md has with their numbers. A read took
    a tile's whole size by the header, up to 3,412 times the tile's stored
    data, before it decoded LZW data that falls short. And an open read
    every value that a tag names, and quoted a whole "no data" text in its
    error.
  - His go. Claude asked, at 00:01 UTC on 2026-12-25 (19:01 US Eastern time
    on 2026-12-24): "Do you want me to repair findings 1 and 2 in the reader
    now, on a new branch on the Mac, with nothing pushed?" He answered, at
    02:07 UTC (21:07 US Eastern time): "Repair both". Claude's reading,
    which is not his words: that is his go for the repair of the two faults
    on the Mac, and for nothing else. It is a repair and not a milestone, as
    the first repair was. The brief's line that nothing in the viGeo folder
    changes was for the test: the question named the new branch, and his
    answer is newer.
  - Where it is: the branch `claude/reader-memory-repair`, cut from `main` at
    `6253e82`, in a work tree of its own, `.scratch/reader-memory/work` of
    the main checkout. The main checkout and the other sessions' work trees
    were not touched. Four commits hold the work: `8dc0d02`, the open,
    `3ede9cf`, the read, `8d81e87`, a test of the last row, and `e93052c`,
    the documents. The commit of the changelog and this record follows
    them. Nothing is pushed.
  - What is built. The buffer for decoded LZW data grows as the data fills
    it: a megabyte at most at first, and then twice as much each time that
    the data goes on, up to the row's length or the tile's size. An open
    reads of each tag only the values that it uses. A "no data" tag of more
    than 1,024 bytes is refused, and a text that is no number is quoted up
    to its 32nd character. The read that took 1,074,652,557 bytes takes
    1,959,309, and the open that took 356,516,776 bytes takes 2,053. No
    public item changed, nothing is ported, and there is no new dependency.
    The crate's version is still 0.1.1 on the branch.
  - His answers that reached this session through another one. He has a
    session that manages the reader's repair, "Manage the viGeo reader
    repair", and it told this session what he answered there, between 02:24
    and 02:36 UTC on 2026-12-25. The questions and the answers in the next
    three bullets are as that session reported them. This session did not
    see them asked or answered, and none of them is a go for a push, a
    version or a publish. What this session did on them is on the branch,
    where he sees it before any push.
  - The fault of the last row, by that report. That session found that the
    reader of 0.1.0 has the fault of the right edge at the bottom edge too
    (`reader.rs:577`), that 0.1.1 repaired it, and that neither the
    changelog's list nor a test names it. Its question ended: "Do you want
    the second repair to add this fault to the changelog, with a test for
    the last row?" His answer: "Yes, with a test (Recommended)". So the
    branch has the test, and CHANGELOG.md tells the fault. Claude ran the
    same case against the reader of 0.1.0, from cargo's cache on the Mac:
    the build with overflow checks panics at that line, and the build
    without them gives `Ok` and writes nothing into the buffer.
  - The label, by that report. The record of his "Leave it" for the
    reader's 0.1.0 is another session's, on the branch
    `claude/record-merge-of-pr11`. He had added: "But do correct the
    labeling so that it doesn't appear as 0.1.0 anymore". Asked which
    label, he answered: "The changelog's heading". So the first repair's
    entry in CHANGELOG.md is now headed "vigeo-format-geotiff 0.1.1: the
    reader holds a tile's size against its data", and the one sentence that
    named it by its title has the new title. Nothing else was renamed.
  - No limit, by that report. That session's question: "Does the reader get
    an upper limit of its own for a tile's size?" His answer: "No limit".
    That settles what the record of the first repair has as open, and his
    to decide. The reader has no upper limit of its own, and the documents
    keep their sentence that a caller that wants one checks `block_size()`
    after open. Do not propose a limit again.
  - Also reported, and not this session's work: the tag
    `vigeo-format-geotiff-v0.1.1`, on `b1285f1`, and the two merged
    branches of the reader that were deleted on GitHub on his "Delete
    both". This session read the tag with `git ls-remote`, and did nothing
    on GitHub.
  - A correction to the test's report. Claude wrote there that the two
    faults need "a limit of its own" in the reader. That was wrong for the
    read: the buffer that grows needs no limit. He has the correction with
    the report of the repair.
  - These are Claude's choices, and the owner has not reviewed them yet.
    The first megabyte and the doubling. Three values of BitsPerSample,
    1,024 bytes of a "no data" text, and 32 quoted characters. A table of
    offsets or of byte counts of another length than the image needs is not
    read at all. On a 32-bit system a tile of 4 GiB or more by the header
    still gives `Error::Io` of the kind `OutOfMemory` at once. A valid tile
    or row of LZW data of more than a megabyte takes more memory at its
    first read than before, for a moment: no file that viGeo reads today
    has one. The changelog has a new section above "0.1.0", "After 0.1.0",
    for changes that are in no published version yet.
  - What changes for a caller, besides the memory. A "no data" text of more
    than 1,024 bytes is refused, also when it is a number. The error for a
    "no data" text that is no number is shorter. A BitsPerSample tag is
    judged by its first three values, so a file with another value after
    them is read, where it was refused. And where the system does not give
    the memory for a tile, and the tile's data is also bad or falls short,
    a read gives `Error::Malformed` where it gave `Error::Io`. CHANGELOG.md
    lists these.
  - Checked on the Mac, by Claude's own runs on the committed branch.
    CHANGELOG.md has each check. The format check and the lints are clean.
    421 tests pass with 37 ignored, where 391 passed before, and all 458
    pass in a release build with the ignored ones.
    `scripts/compare-elevation.sh` passes: on the four elevation files no
    bit differs from GDAL's. `scripts/compare.sh` passes for all nine
    samples, each with 56 tests, and no snapshot changed. Three readers in
    one program, versions 0.1.0 and 0.1.1 and this branch, give the same
    samples for the four elevation files and the same pixels for all 179
    chart files on the Mac. No damaged file made the reader panic: 177
    fixed cases, 51,712 single bits of three files' headers, and 47 million
    random tries, on the Mac, on Linux on Arm and as wasm. The new memory
    tests fail on the code of 0.1.1.
  - Not checked: anything on GitHub, so CI has not run on the branch.
    x86-64, the phones' targets, a big-endian machine, Node and a browser.
    Memory that the system refuses while a buffer grows. Valid LZW data that
    does expand to a gigabyte. Any time: the Mac was busy with other work
    throughout.
  - Two helpers on Sonnet at extra-high effort built the two repairs, each
    in a work tree of its own, with no network and no commit. Claude read
    each change whole, changed three places, wrote the test of the last row
    and the documents, and ran the checks itself. The test's programs and
    their results are in `.scratch/reader-memory/probe/` of the main
    checkout, which git ignores.
  - Another branch changes the same two places. The records of the session
    that holds `claude/record-merge-of-pr11` add their text at the end of
    this file's records and at the top of the changelog's "0.1.0" section,
    and this branch adds its record at the same end and a section just
    above "0.1.0". That branch is pull request 12 into `main`, which was
    open at 03:51 UTC on 2026-12-25, with `main` at `6253e82`. So the one
    of the two that reaches `main` second needs a rebase first, and both
    texts are kept whole.
  - Still to ask for, each apart, when it comes: the push of the branch
    `claude/reader-memory-repair` with a pull request into `main`, a new
    version of the reader with this repair, its `cargo publish` and its
    tag, and any download. By the plan for the versions the reader has a
    version of its own, and the next one would be 0.1.2.
  - The pull request, asked for by the owner on 2026-12-24, at about 22:58
    US Eastern time, which is 03:58 UTC on 2026-12-25, with the app's
    "Create PR". Claude had asked: "Do you want me to push the branch
    claude/reader-memory-repair to GitHub and open a pull request into main
    for it?" That is his request for this push: the branch goes to GitHub,
    in a pull request into `main`, ready for review and not a draft. The
    app's request named the branch of the main checkout,
    `claude/m19-ifr-low-one-map`, because the app does not know of the
    work tree. Claude's reading, which is not his words: he asked for the
    pull request of this session's changes, as the question had it.
    Nothing of the main checkout's branch was pushed, and its local commits
    stay where they are.
  - The rebase. Right after it he wrote: "don't forget to rebase". He had
    merged pull request 12 himself at 03:57 UTC on 2026-12-25, by rebase,
    so `main` was at `71980f1`. Claude rebased the five commits onto it,
    with no merge commit. Git found one conflict, in this file: both sides
    had added records at the same end. It is resolved with `main`'s
    records first and this record after them, each whole. CHANGELOG.md
    merged by itself, with this branch's section above "0.1.0" and `main`'s
    new entries inside "0.1.0". The commits have new ids, and the record
    and the changelog name those: `8dc0d02`, `3ede9cf`, `8d81e87` and
    `e93052c` for the work, and `9838511` for the changelog and this
    record. Before the rebase they were `45f8a40`, `7e0fbba`, `6e50249`,
    `9d462f6` and `44239a3`, which were never pushed.
  - Checked again on the Mac, on the rebased branch, from 03:59 to 04:07 UTC.
    Apart from CHANGELOG.md, CLAUDE.md and docs/release.md, its files are
    those of the tip that was checked before, with no difference. The
    format check and the lints are clean. 421 tests pass with 37 ignored,
    and all 458 pass in a release build with the ignored ones.
    `scripts/compare-elevation.sh` passes, and `scripts/compare.sh` passes
    for the Washington sectional, with its 56 tests and with no snapshot
    changed. The other eight comparisons with GDAL were not run again:
    they ran on the same code before the rebase.
  - He asked for the pull request and the rebase, and for nothing else.
    The merge needs his go, or he makes it himself. His decisions on
    Auto-fix were each for one pull request. Until he says that it holds
    for this one, no repair is pushed to the branch without asking. A new
    version of the reader, its `cargo publish` and its tag are asked for
    apart. What the bullets above say about a branch that is not pushed,
    about `main` at `6253e82` and about pull request 12 as open was true
    before this push. This record is the last commit before the push. CI
    on GitHub is "not checked" until it has been read.
  - The pull request is number 13 of AlexJVig/viGeo, opened at 04:08 UTC on
    2026-12-25, with the branch at `bf7e866`. GitHub showed it as
    mergeable, with no conflict. CI started on it with 15 checks (run
    51722117870). At 04:14 UTC twelve had passed: the format check with the
    lints and the tests, the elevation files, seven of the nine chart
    comparisons, the browser's build, the Arm machine and the Android
    build. Three were still running: the two comparisons of merged charts
    and the iOS build. So CI is not read to its end yet.
  - Auto-fix for pull request 13, decided by the owner on 2026-12-24, at
    about 23:14 US Eastern time, which is 04:14 UTC on 2026-12-25. The app
    showed Auto-fix as off for the pull request when it was opened, and as
    set to archive this session when the pull request is merged or closed.
    Claude had set neither. Claude told him that, if `main` moves again and
    the branch conflicts, it rebases the branch and asks him before the
    forced push. Then it asked: "Do you want Auto-fix to hold for pull
    request 13 of AlexJVig/viGeo, so that I push repairs for a failing CI
    check or a review comment to the branch claude/reader-memory-repair
    without asking each time?" He answered: "Yes, Auto-fix holds". The app
    showed Auto-fix as on with his answer. Claude did not set that switch.
    It covers a failing CI check and a review comment on the pull request.
    For those, Claude repairs, checks, commits and pushes to the branch
    `claude/reader-memory-repair` without asking first. This is an
    exception to working rule 5 ("Ask me before each push"), and it holds
    for this pull request only. It does not merge: the merge still needs
    his go. A push to the branch that is not such a repair, every push
    elsewhere, a new version of the reader, each publish and any tag are
    asked for apart, as before.
  - A conflict with `main` is not among the repairs that are pushed without
    asking. For pull requests 1 to 5 it was resolved by merging `main` into
    the branch. For this branch he said to rebase. Claude's reading, which
    is not his words: on a conflict Claude rebases the branch onto `main`,
    checks it, and asks him before the forced push, as it told him before
    he answered.
  - Claude's own limit, which is Claude's choice and not his words: a
    repair that would change what the reader gives for a file, what a test
    checks, a threshold of the comparison, a chart's boundary, a snapshot's
    checksum, the pinned checksum of an elevation file, or any decision of
    the owner's is not made. Claude stops and asks him. If a machine on
    GitHub gives another result than the Mac, that is a finding for him. He
    said nothing on the switch that archives this session, and Claude left
    it as the app set it.
  - This record is a local commit on the branch. It is not a repair, so
    Claude does not push it by itself. It goes to GitHub with the next push
    to the branch, and Claude told him so.
  - The merge, made by the owner on 2026-12-25. He merged pull request 13
    himself on GitHub, at 05:16 UTC (00:16 US Eastern time), with "Rebase
    and merge". CI had passed on the pull request with all 15 checks, at
    `bf7e866` (run 51722117870, which ended at 04:19 UTC). Since then
    `main` holds the reader's second repair, at `b0fa8b6`. The files are
    those of the branch at `bf7e866`, and each of the six commits is the
    same change under a new id: `c60d7e9`, `4d1c202`, `89a2499`, `f5f3e46`,
    `875cf53` and `b0fa8b6`, for `8dc0d02`, `3ede9cf`, `8d81e87`,
    `e93052c`, `9838511` and `bf7e866`. The ids that the bullets above
    name are the branch's: CHANGELOG.md has both ids. GitHub removed the
    branch, and the pull request's page keeps its commits. Auto-fix was
    for that pull request, and is over. No repair was pushed under it.
  - What CI's run on the pull request adds to the checks on the Mac. The
    tests ran on Linux on x86-64 and on Linux on Arm, and all nine chart
    comparisons and the elevation files ran against GDAL on x86-64. The
    program was built for the browser and run in Node, and built for
    Android and for iOS. CI started on `main` at `b0fa8b6` (run
    51730619878) and was running at 05:19 UTC.
  - The record of pull request 13 and of Auto-fix, in the two bullets
    before "The merge", was the local commit `90f32fe` at the merge. It
    was never pushed, so it is not on `main` by itself. It is `3dd9997` on
    the branch `claude/record-merge-of-pr13`, which is cut from `main` at
    `b0fa8b6`, with this record after it. That branch is on the Mac only,
    and its push needs his go.
  - The repair changed neither the chart cycle's workflow nor its scripts
    nor the chart list, and no snapshot, so the cycle makes the sets that
    it made before.
  - Claude's reading, which is not his words: he decided the merge, and
    nothing else. The reader's manifest on `main` still says 0.1.1, which
    is the version on crates.io without this repair. A new version of the
    reader with it, which would be 0.1.2, its `cargo publish` and its tag
    are asked for apart, as before.
- The reader's version 0.1.2, prepared on the Mac on the owner's word, on
  2026-12-25. At about 05:25 UTC he asked a session in the main checkout:
  "What's the next step in viGeo". Claude read the repo, GitHub and
  crates.io, and recommended version 0.1.2 of the reader: its second repair
  is on `main` since he merged pull request 13, and crates.io has 0.1.1
  without it. Claude asked: "Do you want me to prepare version 0.1.2 of
  vigeo-format-geotiff as one pull request into main, with the records of
  pull requests 12 and 13?" He answered, at about 06:02 UTC: "Yes, prepare
  it".
  - Claude's reading, which is not his words: "prepare" is the work on the
    Mac, and the number 0.1.2 is his with it. The push with its pull
    request, the merge, `cargo publish` and a tag are asked for apart, as
    before. Nothing is pushed.
  - Where it is: the branch `claude/reader-0.1.2`, cut from `main` at
    `b0fa8b6`, in a work tree of its own, `.scratch/reader-0.1.2/work` of
    the main checkout. It has five commits: three records, the version, and
    this record.
  - The three records were on the Mac only, each on the branch of the
    session that wrote it. They are carried here with `git cherry-pick`:
    `b9fa0b3` for `e08862d` of `claude/record-merge-of-pr12`, and `ac3df75`
    and `7c85cd6` for `3dd9997` and `e528ca0` of
    `claude/record-merge-of-pr13`. In this file they are the bullet "The
    merge of pull request 12" and, under the second repair, the bullets
    from "The pull request is number 13" to the one before this record. The
    first met a conflict in this file, because the second repair's record
    stood where it was to go. Both are kept whole, the older one first, and
    its 42 lines are the commit's lines. The other two came over with no
    change. Each says of itself that it is a local commit on its own
    branch, and that its push needs his go. That was true before this
    branch. The two branches and their work trees were read and not
    touched. The sessions that wrote them were not among the sessions that
    the app listed, so Claude could not tell them.
  - The version is commit `75c06e8`. It changes the version in the reader's
    manifest and in the lock file, the paragraphs of the crate's README and
    of `docs/elevation.md` that name a version, one note in
    `docs/release.md`, and the changelog: the entry of the second repair is
    headed "vigeo-format-geotiff 0.1.2", as the first repair's entry names
    0.1.1 since his "The changelog's heading", and it has a paragraph for
    the version. That the later entry gets its version in the heading too
    is Claude's reading. No code and no test changed: the reader's source, its
    tests and `crates/core` are `main`'s files at `b0fa8b6`, where CI
    passed with all 15 checks (run 51730619878). `vigeo-core` stays at
    0.1.0, and nothing changed in it since it was published.
  - Checked on the Mac, from 06:05 to 06:11 UTC, without the network: the
    format check and the lints are clean, and 421 tests pass with 37
    ignored. `cargo package -p vigeo-format-geotiff --locked --offline`,
    from the committed tree, packs 22 files and builds the package against
    `vigeo-core` 0.1.0 as crates.io has it, out of cargo's cache. Not run
    again: the tests in a release build with the ignored ones, the chart
    comparisons, the elevation comparison, and a dry run of the publish
    with the network. Nothing ran on GitHub for this branch.
  - Found, and his to decide. The program's files did not change: its
    manifest asks for 0.1.1 or later of the reader, so on `main` it is
    built with 0.1.2. The program of 0.1.0 as crates.io has it keeps 0.1.1
    in the lock file that it was published with, and the README's install
    line, `cargo install vigeo --locked`, builds with that one. So an
    installed program does not have the second repair until the program
    has a later version. The repair is for damaged files, and no pixel of
    a good file changed.
  - Found, and corrected in that commit, by Claude's choice:
    `docs/elevation.md` still said that the other viGeo crates on crates.io
    were at 0.0.2. They are at 0.1.0 since 2026-12-24.
  - The documents name 0.1.2 as the reader's version on crates.io, as they
    did for 0.1.1 before its publish. That is so only once it is published.
    So the publish is to follow the merge closely, and Claude says so in
    the question for it.
  - Claude's choices, besides those: the new first line of the changelog's
    section "After 0.1.0", which no longer says that its changes are in no
    published version, the README's sentence "That is the reader since
    version 0.1.2", and the words of the note in `docs/release.md`.
  - Also read for his question, on GitHub only: the cycle's run on the
    schedule of 02:34 UTC on 2026-12-25 (51710309213) asked the FAA, ended
    with `new=false`, and published nothing. The lines of its log that
    Claude read give low charts as edition 6 of 10/29/2026, with
    2026-12-24 as the day they expire. So by that run the FAA's files of
    12/24/2026 were not in effect, and the first run on them has not
    happened. Claude did not ask the FAA. No pull request was open.
  - Still to ask for, each apart, when it comes: the push of this branch
    with a pull request into `main`, the merge, `cargo publish -p
    vigeo-format-geotiff --locked` from `main` after the merge, a tag for
    the version (for 0.1.1 he said "Tag it", and that was for that
    version), and a later version of the program.
  - The pull request, asked for by the owner on 2026-12-25, at about 18:58
    UTC, with the app's "Create PR", for a pull request that is ready for
    review and not a draft. Claude had asked, at the end of its report:
    "Do you want me to push the branch claude/reader-0.1.2 to GitHub and
    open a pull request into main for it?" The app's request named the
    branch of the main checkout, `claude/m19-ifr-low-one-map`, because the
    app does not know of the work tree. Claude's reading, which is not his
    words: he asked for the pull request of this session's changes, as the
    question had it. So the branch `claude/reader-0.1.2` goes to GitHub,
    in a pull request into `main`, and the main checkout's branch is not
    pushed. Just before the push `main` on GitHub was still at `b0fa8b6`,
    with no pull request open, so the branch needed no rebase. This record
    is the last commit before that push.
  - He asked for the pull request, and for nothing else. The merge needs
    his go, or he makes it himself. The publish, a tag and a later version
    of the program are asked for apart. His decisions on Auto-fix were for
    earlier pull requests only: until he says that it holds for this one,
    no repair is pushed to the branch without asking. What the bullets
    above say about nothing being pushed was true before this push.
  - The pull request is number 14 of AlexJVig/viGeo, opened at 18:58:59
    UTC on 2026-12-25, with the branch at `0a83621`, six commits. GitHub
    showed it as mergeable, with no conflict. CI started on it with 15
    checks (run 51832940983). At 19:04 UTC twelve had passed: the format
    check with the lints and the tests, the elevation files, seven of the
    nine chart comparisons, the browser's build, the Arm machine and the
    Android build. Three were still running: the two comparisons of merged
    charts and the iOS build. So CI is not read to its end yet.
  - Auto-fix for pull request 14, decided by the owner on 2026-12-25, at
    about 19:04 UTC. The app showed Auto-fix as on for the pull request
    when it was opened, and as set to archive this session when the pull
    request is merged or closed. Claude had set neither. Claude asked: "Do
    you want Auto-fix to hold for pull request 14 of AlexJVig/viGeo, so
    that I push repairs for a failing CI check or a review comment to the
    branch claude/reader-0.1.2 without asking each time?" He answered:
    "Yes, Auto-fix holds". It covers a failing CI check and a review
    comment on the pull request. For those, Claude repairs, checks, commits
    and pushes to the branch `claude/reader-0.1.2` without asking first.
    This is an exception to working rule 5 ("Ask me before each push"), and
    it holds for this pull request only. It does not merge: the merge still
    needs his go. A push to the branch that is not such a repair, every
    push elsewhere, the publish, any tag and a later version of the
    program are asked for apart, as before.
  - A conflict with `main` is not among the repairs that are pushed
    without asking, as for pull request 13. The question did not name it.
    The app's own way with a conflict is to merge `main` into the branch,
    and a merge commit keeps a pull request from "Rebase and merge", which
    is how he merges. Claude's reading, which is not his words: on a
    conflict Claude rebases the branch onto `main`, checks it, and asks him
    before the forced push. Claude told him so with its answer.
  - Claude's own limit, which is Claude's choice and not his words: a
    repair that would change what the reader gives for a file, what a test
    checks, a threshold of the comparison, a chart's boundary, a snapshot's
    checksum, the pinned checksum of an elevation file, the version's
    number, or any decision of the owner's is not made. Claude stops and
    asks him. If a machine on GitHub gives another result than the Mac,
    that is a finding for him. He said nothing on the switch that archives
    this session, and Claude left it as the app set it.
  - This record is a local commit on the branch. It is not a repair, so
    Claude does not push it by itself. It goes to GitHub with the next push
    to the branch, or with the record of the merge.
- The merge of pull request 14, and the publish of the reader's 0.1.2, on
  2026-12-25 and 2026-12-26.
  - The merge, as read on GitHub. Pull request 14 was merged at 19:09:54
    UTC on 2026-12-25, with "Rebase and merge", after CI had passed on it
    with all 15 checks at `0a83621` (run 51832940983, which ended at 19:07
    UTC). Since then `main` holds the reader's version 0.1.2, at `a2a22af`.
    The files are those of the branch at `0a83621`, and each of the six
    commits is the same change under a new id: CHANGELOG.md has both ids.
    GitHub removed the branch. Auto-fix was for that pull request, and is
    over. CI passed on `main` at `a2a22af` with all 15 checks (run
    51834283624), the iOS build among them.
  - Who merged it. GitHub names the owner's account, which is also the
    account that Claude's `gh` uses. The record above went to that branch
    before the merge and does not have it, and neither do Claude's notes.
    Claude's reading, which is not his words: he merged it himself, as he
    merged pull requests 12 and 13. Claude told him of this reading.
  - His question, and his go. On 2026-12-26, at 04:38 UTC (23:38 US Eastern
    time on 2026-12-25), he asked, in a session in the main checkout:
    "What's the next step in viGeo?" Claude read the repo, GitHub and
    crates.io. crates.io still had the reader at 0.1.1, while the documents
    on `main` named 0.1.2 as the version there. Claude told him that the
    publish was the next step, and asked: "Do you want me to publish
    vigeo-format-geotiff 0.1.2 to crates.io now, from main at commit
    a2a22af, after a dry run?" He answered: "Yes, publish", between 04:39
    and 04:45 UTC.
  - Before the publish, in a clean tree at `a2a22af`, which was `main` on
    GitHub then, with no pull request open: the format check and the
    reader's lints are clean, the reader's 78 tests pass, with 6 ignored,
    and the dry run of the publish packs 22 files and builds the package
    against `vigeo-core` 0.1.0 as crates.io has it. The chart comparisons
    and the elevation comparison were not run again on the Mac: CI ran
    them on `main` at that commit.
  - The publish: `cargo publish -p vigeo-format-geotiff --locked`, at
    04:46:02 UTC on 2026-12-26, by crates.io's own time. His `cargo login`
    was stored on the Mac, and Claude did not read or handle the token.
  - Checked after it. crates.io lists 0.1.2 as the reader's newest version,
    with 0.1.1 and 0.1.0 not yanked. The checksum that crates.io and its
    index give for 0.1.2, `06e9a447…baec6d8`, is the SHA-256 of the package
    that `cargo package --locked` made in that tree: 72,186 bytes, 22
    files, with `a2a22af` as the commit that the package names. At 04:48
    UTC docs.rs had built the documentation of 0.1.2.
  - Found on the way. The work tree's `target/package` still held the
    package of the trial of 2026-12-25, which names the branch's commit
    `75c06e8`. `cargo publish` does not take a package from there: it makes
    its own. Claude removed that folder, which cargo had made, and made the
    package again for the checksum.
  - Not checked: a program built against 0.1.2 as crates.io has it, which
    would fetch the crate to the Mac.
  - What this changes. The reader on crates.io has both repairs.
    `vigeo-core` stays at 0.1.0, and no other crate changed. The program of
    0.1.0 on crates.io is as it was: `cargo install vigeo --locked` builds
    it with the reader's 0.1.1, from the lock file that the program was
    published with. Without `--locked`, cargo's rule takes the newest
    reader that the program's manifest allows, which is 0.1.2 now. That was
    not tried.
  - Also read for his question, on GitHub only. The cycle's run on the
    schedule of 02:20 UTC on 2026-12-26 (51883138359) asked the FAA, ended
    with `new=false`, and published nothing. Its log gives the files of
    10/29/2026 as the ones in effect for all 125 charts, each with
    2026-12-24 as the day it expires. So by that run the FAA's files of
    12/24/2026 were not in effect two days after their date, and the first
    run on them has not happened. Claude did not ask the FAA. The newest
    set is still `charts-2026-10-29-7`. The repo's "About" box is empty.
  - He decided the publish, and nothing else. No tag was made. Still to ask
    for, each apart, when it comes: a tag for the reader's 0.1.2 (for 0.1.1
    he said "Tag it", and that was for that version), the push of this
    record, a later version of the program, and the "About" box.
  - Where this record is: the branch `claude/record-reader-0.1.2`, cut from
    `main` at `a2a22af`, in the work tree `.scratch/reader-0.1.2/work` of
    the main checkout. It has two local commits: the record above, carried
    over from `0497765` of the branch `claude/reader-0.1.2`, and this one.
    Neither is on GitHub.
- The tag for the reader's 0.1.2, decided by the owner on 2026-12-26. With
  its report of the publish Claude asked: "Do you want me to make the tag
  vigeo-format-geotiff-v0.1.2 on commit a2a22af and push it to GitHub?" He
  answered: "Tag it", between 04:48 and 04:51 UTC.
  - The tag `vigeo-format-geotiff-v0.1.2` is on GitHub since 04:51 UTC on
    2026-12-26, on `a2a22af`, the commit that the version was published
    from. It is made as the tag for 0.1.1 was: a plain tag on the commit,
    with no message, pushed by the commit's id, with no tag of that name
    made on the Mac. It has no GitHub release. So the release "viGeo
    0.1.0", on the tag `v0.1.0`, keeps the Latest label.
  - No workflow starts on a tag: CI starts on a push to `main` and on a
    pull request, and the other three by hand or on the schedule. No run
    started with the push of the tag.
  - Claude's reading, which is not his words: he decided the tag for this
    version of this crate, and nothing else. A tag for a later version is
    asked for then. What the bullet above says about a tag that was not
    made was true before this.
  - Still to ask for, each apart, when it comes: the push of this record,
    a later version of the program, and the "About" box.
  - This record is the third local commit on the branch
    `claude/record-reader-0.1.2`. It is not on GitHub.
- The pull request for these records, asked for by the owner on
  2026-12-26, at about 04:52 UTC, with the app's "Create PR", for a pull
  request that is ready for review and not a draft. Claude had asked, at
  the end of its report of the tag: "Do you want me to push the branch
  claude/record-reader-0.1.2 to GitHub and open a pull request into main
  for it?"
  - The app's request named the branch of the main checkout,
    `claude/m19-ifr-low-one-map`, because the app does not know of the
    work tree. Claude's reading, which is not his words: he asked for the
    pull request of this session's changes, as the question had it. So the
    branch `claude/record-reader-0.1.2` goes to GitHub, in a pull request
    into `main`, and the main checkout's branch is not pushed.
  - Just before the push `main` on GitHub was still at `a2a22af`, with no
    pull request open, so the branch needed no rebase. It is four commits
    of documents, CHANGELOG.md and CLAUDE.md, and this record is the last
    of them. Nothing in them changes the program, a test, a script, a
    workflow or the chart list.
  - He asked for the pull request, and for nothing else. The merge needs
    his go, or he makes it himself. His decisions on Auto-fix were for
    earlier pull requests only: until he says that it holds for this one,
    no repair is pushed to the branch without asking. What the bullets
    above say about records that are not on GitHub was true before this
    push.
  - The pull request is number 15 of AlexJVig/viGeo, opened at 04:53:13
    UTC on 2026-12-26, with the branch at `cf883c7`, four commits. GitHub
    showed it as mergeable, with no conflict. CI started on it with 15
    checks (run 51899349880). At 04:54 UTC three had passed, twelve were
    running and none had failed. So CI is not read to its end yet.
  - Auto-fix for pull request 15, decided by the owner on 2026-12-26, at
    about 04:54 UTC. The app showed Auto-fix as on for the pull request
    when it was opened, and as set to archive this session when the pull
    request is merged or closed. Claude had set neither. Claude asked: "Do
    you want Auto-fix to hold for pull request 15 of AlexJVig/viGeo, so
    that I push repairs for a failing CI check or a review comment to the
    branch claude/record-reader-0.1.2 without asking each time?" He
    answered: "Yes, Auto-fix holds". It covers a failing CI check and a
    review comment on the pull request. For those, Claude repairs, checks,
    commits and pushes to the branch `claude/record-reader-0.1.2` without
    asking first. This is an exception to working rule 5 ("Ask me before
    each push"), and it holds for this pull request only. It does not
    merge: the merge still needs his go. A push to the branch that is not
    such a repair, every push elsewhere, each publish, any tag and a later
    version of the program are asked for apart, as before.
  - A conflict with `main` is not among the repairs that are pushed
    without asking, as for pull requests 13 and 14. The question did not
    name it, and Claude told him so before he answered. The app's own way
    with a conflict is to merge `main` into the branch, and a merge commit
    keeps a pull request from "Rebase and merge", which is how he merges.
    Claude's reading, which is not his words: on a conflict Claude rebases
    the branch onto `main`, checks it, and asks him before the forced
    push.
  - Claude's own limit, which is Claude's choice and not his words: the
    branch is records only. A repair that would change what a record says
    of his words or of a decision of his, what a test checks, a threshold
    of the comparison, a chart's boundary, a snapshot's checksum, the
    pinned checksum of an elevation file, or a version's number is not
    made. Claude stops and asks him. If a machine on GitHub gives another
    result than the Mac, that is a finding for him. He said nothing on the
    switch that archives this session, and Claude left it as the app set
    it.
  - This record is a local commit on the branch. It is not a repair, so
    Claude does not push it by itself. It goes to GitHub with the next push
    to the branch, or with the record of the merge.
  - The merge of pull request 15, decided by the owner on 2026-12-26,
    between 04:55 and 04:57 UTC. Claude asked: "Do you want me to merge
    pull request 15 with "Rebase and merge" once all 15 checks have
    passed?" He answered: "Yes, merge it". So Claude merges the pull
    request as it is on GitHub, at `cf883c7`, with "Rebase and merge",
    once all 15 checks have passed there, and not if one fails, is
    cancelled or does not run: then Claude tells him. At 04:56 UTC ten of
    the 15 had passed, five were running and none had failed. That go is
    for that merge only. The record above this one and this record are
    local commits. They are not pushed to the branch before the merge,
    because a push would start the checks again, and they are not
    repairs. They go to `main` with a later push of records, which needs
    his go.
- The merge of pull request 15, as read on GitHub on 2026-12-26. Claude did
  not make it.
  - CI ended on the pull request at 05:01:23 UTC, with all 15 checks
    passed at `cf883c7` (run 51899349880). The pull request was merged at
    05:02:07 UTC, with "Rebase and merge", under the owner's account.
    Claude waited for the run with a task in the background. When that
    task gave the result back and Claude read GitHub, at 05:02:50 UTC, the
    pull request was merged already. Claude's reading, which is not his
    words: he merged it himself, as he merged pull requests 12 and 13. He
    had said "Yes, merge it" to Claude's question, so the merge is what he
    decided either way.
  - Since then `main` is at `322a752`, with the files of the branch at
    `cf883c7`. Each of the four commits is the same change under a new id,
    and `git patch-id --stable` gives the same value for both of each
    pair: `8b08c80` for `0e04ff3`, `7e88ebc` for `6bcb9c4`, `bb49da0` for
    `462abbc`, and `322a752` for `cf883c7`. GitHub removed the branch.
    Auto-fix was for that pull request, and is over.
  - The merge changed CHANGELOG.md and CLAUDE.md only. The chart cycle
    builds viGeo from `main` and makes the same sets as before. CI started
    on `main` at `322a752` (run 51900262608) and was waiting for a machine
    at 05:03 UTC. So CI on `main` is not read yet.
  - Two records were local commits and were not in the pull request: its
    number with Auto-fix, and his go for the merge. They are carried over
    to the branch `claude/record-merge-of-pr15`, cut from `main` at
    `322a752`, in the work tree `.scratch/reader-0.1.2/work` of the main
    checkout, and this record follows them there. The three are local
    commits. Their push needs his go.
  - Still to ask for, each apart, when it comes: the push of these three
    records, a later version of the program, and the "About" box.
- The "About" box, decided by the owner on 2026-12-26. In a new session in
  the main checkout he asked: "Any more steps left in viGeo?" Claude read
  the state on the Mac and on GitHub, from 05:07 UTC, and listed what is
  left. Claude asked: "Do you want me to set the "About" box of the viGeo
  repo on GitHub to "A Rust tiler that turns FAA raster charts (GeoTIFF)
  into PMTiles map tiles. Not for navigation.", with the public page's
  address as its homepage?" He answered: "Set the About box".
  - The text is the one of the release plan's seventeenth decision, which
    he accepted on 2026-12-21. The homepage is the public page,
    `https://alexjvig.github.io/viGeo/`. That address answered with status
    200 just before.
  - It was set at 05:22:46 UTC on 2026-12-26, with `gh repo edit` and its
    options `--description` and `--homepage`. Before it, GitHub gave an
    empty description and an empty homepage. Read back from GitHub: the
    description is the text, the homepage is the address, and the repo's
    `updated_at` is 05:22:47 UTC. No topics were set: the plan names none.
  - It is the last part of the ninth step of the release
    (`docs/release.md`). It changes no file of the repo, and nothing that
    is published. It can be changed back.
  - Also read then, on GitHub only. `main` is at `322a752`, and no pull
    request is open. CI passed on `main` at `322a752`, with all 15 jobs
    (run 51900262608, read at 05:23 UTC). The first run of the cycle on the
    schedule after the release of `v0.1.0` started at 11:31 UTC on
    2026-12-25 (51778223885, from `main` at `b0fa8b6`) and passed: its job
    that asks the FAA passed, and the other three were skipped, as in a run
    with nothing new. So the second check of the release's eighth step is
    made. That run's log was not read. The two runs after it passed the
    same way. The last one, of 02:20 UTC on 2026-12-26, gave the files of
    10/29/2026 for all 125 charts, as a record above tells. Claude did not
    ask the FAA.
  - Where this record is. It is a local commit on the branch
    `claude/record-about-box`, cut from `claude/record-merge-of-pr15` at
    `f1e2cc5`, in a work tree of its own, `.scratch/about/work` of the main
    checkout. So the branch holds the three records of pull request 15 and
    this one. The other session's branch and its work tree were not
    touched. The push needs his go.
  - He decided the "About" box, and nothing else. Of the plan of
    2026-12-24, only the push of the records is left. Still to ask for,
    each apart, when it comes: that push, a later version of the program,
    any run of the cycle by hand, any later run of the page's workflow, any
    download and any upload. Still open, with nothing to do but read it:
    the first run of the cycle on the FAA's files of 12/24/2026, which also
    settles the verify item of M17's first block. Whether
    `charts-2026-10-29-6` is deleted or corrected is still his to decide.
- The pull request for these records, asked for by the owner on
  2026-12-26. Claude had asked: "Do you want me to push the branch
  claude/record-about-box to GitHub and open a pull request into main for
  its four record commits?" He answered with the app's "Create PR", for a
  pull request that is ready for review and not a draft. That is his
  request for this push: the branch `claude/record-about-box` goes to
  GitHub, in a pull request into `main`.
  - The app's request named the branch of the main checkout,
    `claude/m19-ifr-low-one-map`, because the app does not know of the
    other work tree. Claude's reading, which is not his words: he asked for
    the pull request of this session's changes, as the question had it.
    That branch was not pushed. Its two local commits are records whose
    text is on `main` already.
  - Before the push, at 05:25 UTC, `main` on GitHub was at `322a752`, no
    pull request was open, and the branch `claude/record-merge-of-pr15`
    was still at `f1e2cc5`. The branch changes CHANGELOG.md and CLAUDE.md
    only, so the chart cycle makes the same sets as before.
  - He asked for the pull request, and for nothing else. The merge needs
    his go, or he makes it himself. His decisions on Auto-fix were each for
    one pull request. Until he says that it holds for this one, no repair
    is pushed to the branch without asking. This record is the last commit
    before the push.

## Commands

    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    scripts/fetch-sample.sh    # the sample charts into testdata/
    scripts/compare.sh         # both tile sets, then the GDAL comparison
    scripts/compare.sh <chart> # the same for another chart of the sample set
    scripts/compare.sh washington+new-york    # two charts merged
    scripts/compare.sh washington+baltimore-washington-tac    # two scales merged
    scripts/benchmark.sh [<runs>]    # viGeo against GDAL, time and memory
    scripts/cycle-look.sh      # the editions in effect, and when each expires
    scripts/cycle-look-test.sh # the lookup on saved answers: asks nobody
    scripts/cycle-chart.sh <chart>    # fetch one, tile it, compare it
    scripts/cycle-region.sh <region>  # a region's overview, made and checked
    scripts/cycle-manifest.sh  # the set's manifest, if the set is complete
    scripts/cycle-publish.sh <tag>    # in the workflow: fills the draft
    scripts/cycle-new-test.sh  # the rule for a new edition: asks nobody
    scripts/fetch-elevation.sh     # four USGS elevation files into testdata/
    scripts/compare-elevation.sh   # the reader against GDAL on those files
    scripts/browser.sh         # the program for the browser, into browser/
    scripts/browser.sh tile <chart> <output>    # the same, then run in Node
    scripts/page.sh            # the public page, into out/page/ (git ignores it)
    scripts/readme-block.sh [install|tile|sha256]    # a block of README.md
    cargo test --release --workspace -- --include-ignored    # real chart too

The last one needs the tiles that `scripts/compare.sh` leaves in
`out/compare/washington/`. So does `scripts/page.sh`, which also needs
`browser/vigeo.wasm` from `scripts/browser.sh`. `scripts/benchmark.sh` makes
three runs of each line unless a number is given. It takes the fastest of
each line for the table on its standard output, and prints every run on its
error stream. `scripts/readme-block.sh` prints the commands that the README
tells a stranger to type, so that the stranger's workflow runs the README's
own text.

## Hard requirements

1. Correct position: agrees with GDAL within the tolerance fixed in M5.
2. Bounded memory: windowed reads, never a whole chart. The budget is
   256 MB for a sectional, set in M9.
3. Pure Rust by default: no C code, so it builds for wasm32 and phones.
4. Parallel by default: all cores, no flags. (Since M9: up to 16 of them,
   for the memory budget. Since M15: up to 8 with the default tiles of 512
   pixels.)
5. Deterministic: the same input and settings give identical bytes.
   (Since M13 also from one platform to the next, on those that were tried:
   the Mac, Linux on x86-64 and on Arm, and wasm.)

## Pipeline

1. Read the chart and its georeferencing.
2. Expand the 8-bit palette to full color before any resampling.
3. Crop the legend and margins. (Since M8 this is done on each tile's
   pixels, right after step 4. See the owner decisions above.)
4. Reproject from the chart's projection to the web map grid (Web Mercator).
5. Cut tiles at the chart's full-detail zoom level. (Since M11, several
   charts go through steps 1 to 5 each by itself, and a tile that more
   than one reaches is theirs laid over one another. Since M19, charts
   whose full detail is at different zooms are joined at the finest of
   them, with the pixels of a coarser chart repeated.)
6. Build the zoomed-out levels by downsampling.
7. Pack everything into PMTiles.

## Crate layout (one Cargo workspace, folders under `crates/`)

| Crate | Job |
|---|---|
| core | shared types and interfaces only |
| format-geotiff | reads charts, and since M20 USGS elevation files; implements "raster source" |
| proj | projection math; implements "projection" |
| warp | reprojection and resampling |
| tiles | tile grid and zoom levels |
| format-pmtiles | writes the tile file; implements "raster sink" (`TileSink` in core) |
| format-png | writes PNG images (added in M4, with the owner's OK) |
| faa-charts | chart list, crop boundaries, FAA quirks |
| cli | the tiler program |

## Design rules

1. Algorithms depend on interfaces, never on a concrete format.
2. Reads are windowed from day one.
3. Interfaces do not hardcode 8-bit pixels, though only 8-bit is implemented.
   (Since M20 the reader also gives one band of 32-bit floats. Nothing else
   takes them: the tiler refuses such a file.)
4. FAA-specific knowledge stays in faa-charts.
5. Where code is ported, keep GDAL's names for resampling methods and
   georeferencing conventions.
6. Seams exist for input formats, output formats, projections, resampling
   methods and pixel types. Nothing else is abstracted.

Not in scope yet: vector data, cloud storage access, a format registry.

## FAA input facts

- Each chart is one TIFF at 300 dpi in 8-bit color.
- Only the main body of the chart is accurately georeferenced. The legend and
  margins are not.
- Sectionals use Lambert Conformal Conic and are reissued every 56 days.
- Found in M0: some strips carry stray data after the row. Stop at one row.
- Found in M10: an IFR enroute chart is another kind of file than a VFR
  chart. It is at 400 dpi and in full color, with no palette. It is stored
  in tiles of 400 pixels. It lies turned in its file, and gives its
  position with a transformation matrix. The two IFR low charts looked at,
  L-33 and L-34, share one Lambert Conformal Conic projection, centered on
  95°W.
- The FAA has said that its digital products are in the public domain and
  need no release or credit, and that tailored versions are to keep all
  notations and symbology of the originals (its charting FAQ, as archived on
  12/31/2025). Bear the second part in mind for cropping (M8) and for
  publishing tiles (M12).

## Licensing

- The repo license is MIT. Every file ported from GDAL or PROJ starts with:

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

Every check compares this tiler with GDAL ("gdal raster reproject", "gdal
raster tile", "gdal raster compare"). GDAL's default reprojection accepts up
to 0.125 pixel of approximation error, so exact equality is not expected.
Since M5 the reference is made with exact positions, and the comparing is
our own test code: `docs/comparison.md` has the setup and the thresholds.

1. Position math. The same grid of coordinates must land on the same source
   pixel in both, to a small fraction of a pixel.
2. Pixels. The same resampling method on both sides, compared with a
   tolerance, ignoring the outermost ring of edge pixels.
3. Structure. Both outputs contain the same tiles, zoom range and bounds.
4. Snapshots. Any unexpected change from this tiler's previous output fails.

Sample charts: Alaska, Hawaii, a terminal area chart, an IFR enroute chart and
the Washington sectional. The sample set runs on every change, the full set
once per chart cycle. A failed comparison blocks publishing.
