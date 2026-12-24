# viGeo

A Rust tiler that turns FAA raster aeronautical charts (GeoTIFF) into PMTiles
map tiles. MIT-licensed, ported in part from GDAL and PROJ, and structured so
other GDAL functions can be added later as separate crates.

`docs/BRIEF.md` is the source of truth: goal, scope, requirements, pipeline,
crate layout, test strategy and the milestones M0 to M15 and M20. Read it
before any work. This file holds the working rules and a short form of the
brief's conventions. Where the two differ, the brief wins. CHANGELOG.md gets
an entry for each finished milestone, so it shows which one is current.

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
  it, and that ordering lives in the program.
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
  message.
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
    later push to the branch, a run of the cycle by hand from the branch that
    does not publish, M15 on `main`, the run of the cycle that publishes,
    the change to 0.2.0 with `cargo publish`, the tag and the page.
    Claude's advice, not yet his decision: M15 stays off `main` until the
    first cycle run that sees edition 100 has been read, and until the run
    that does not publish has passed.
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

## Commands

    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    scripts/fetch-sample.sh    # the sample charts into testdata/
    scripts/compare.sh         # both tile sets, then the GDAL comparison
    scripts/compare.sh <chart> # the same for another chart of the sample set
    scripts/compare.sh washington+new-york    # two charts merged
    scripts/benchmark.sh [<runs>]    # viGeo against GDAL, time and memory
    scripts/cycle-look.sh      # the editions the FAA has in effect
    scripts/cycle-chart.sh <chart>    # fetch one, tile it, compare it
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
   than one reaches is theirs laid over one another.)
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
