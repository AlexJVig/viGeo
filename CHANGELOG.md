# Changelog

Each finished milestone from docs/BRIEF.md gets an entry here.

## After 0.1.0

Changes since 0.1.0. Since 0.1.0 each crate has a version of its own, so an
entry here names the crate that it changes, and the crate's version once the
change has one.

### vigeo-format-geotiff 0.1.2: memory for what a file holds, not for what its header names

This is a repair, not a milestone. On 2026-12-24 the owner had the reader of
0.1.1 tested once more, with files damaged in many ways, by a session that
had not built its repair. No file made the reader panic, and every good file
was read as before. The test found two places where the reader still took the
memory that a header names. The owner said to repair both ("Repair both").

- A read. Version 0.1.1 holds a tile's size against the tile's stored data:
  LZW data can decode to 3,412 times its length, and no more. A size within
  that was taken whole, and filled with zeros, before the data was decoded.
  So a header that names a tile of up to 3,412 times its stored data made a
  read take that much, also when the data decodes to far less. The file
  `USGS_1_n40w078.tif` was given four other fields in its header, so that
  the image is 131,072 samples a side and a tile 16,384: a gigabyte for each
  tile, with the stored data as it was. A read of one sample of the tile with
  the most stored bytes, 910,669, took 1,074,652,557 bytes, and then gave
  "tile 36 ends before it is complete". The reader kept that buffer for as
  long as it lived. The same held for the length of a row in a file in
  strips. The crate's own documentation said that such a read "takes no
  memory for the row or the tile", which was wrong for this case.
- An open. For each tag that it reads, the reader read every value of the
  tag, as many as the tag's count names, wherever they lie inside the file.
  It uses one value of most tags. And the error for a "no data" text that is
  no number quoted the whole text. With one byte of the same file changed,
  its GDAL_NODATA tag names 50,331,656 bytes in place of 8. The open took
  356,516,776 bytes, and the text of its error was 142,332,531 bytes long.
  Version 0.1.0 has the same code.

The repair is in `crates/format-geotiff/src`.

- `reader.rs`: the buffer for decoded LZW data grows as the data fills it.
  It starts with a megabyte, or with the row's length or the tile's size
  where that is less. Each time that the data reaches the buffer's end, the
  buffer gets twice as long, up to that length or size. A buffer that is long
  enough from an earlier read is used as it is. Memory that the system does
  not give while the buffer grows is an `Error::Io` of the kind
  `OutOfMemory`, as it was. The buffer of a tile with no compression is made
  at once, as before: its stored bytes are as many as its size.
- `tiff.rs`: a read of a tag's values takes the most values that it may
  read. The check that a tag's values lie inside the file is made on the
  tag's whole count, as before.
- `reader.rs` and `geokeys.rs`: what an open reads of each tag. One value of
  a tag that has one. Three of BitsPerSample. The 768 of a ColorMap, which
  must have 768, as before. Three of the pixel scale, six of the tiepoint,
  and seventeen of the matrix, which is used only when it has sixteen. The
  table of offsets and the table of byte counts only when each has as many
  entries as the image has strips or tiles: otherwise the file is refused,
  as before, and nothing of either table is read. Of the three tags of the
  GeoTIFF keys: the directory as far as its own count of keys goes, and the
  numbers and the text as far as the keys point.
- `reader.rs`: a "no data" text has 1,024 bytes at most. A longer tag is
  refused, with its length: "the GDAL_NODATA tag holds 50331656 bytes, and a
  number has 1024 at most". A text that is no number is quoted up to its 32nd
  character, with the number of characters that follow.

The same two files after the repair. The read of one sample of the tile of a
gigabyte takes 1,959,309 bytes: the first megabyte, and the tile's 910,669
stored bytes. A second read of the same tile takes 64 bytes. The open of the
file with the changed tag takes 2,053 bytes, and its error has 87 bytes.

What changes for a caller, besides the memory. No public item changed.

- A BitsPerSample tag is judged by its first three values, and a value
  after the third is not looked at. A file with a value there that is not 8
  was refused, and is read now when the image is otherwise one that is
  read. No pixel that is read has more than three samples.
- A GDAL_NODATA tag of more than 1,024 bytes is refused, also when its text
  is a number, written with that many digits or with blanks or NUL bytes
  after it, which was read before. The shortest text that gives a 64-bit
  float back has 327 characters at most.
- The error for a "no data" text that is no number is short. Its words are
  the same up to the quoted text.
- A valid tile or row of LZW data of more than a megabyte takes more memory
  than before at the reader's first read of it, for a moment: while a buffer
  grows, the shorter one is still there. For a tile of 4 MB that is 6 MB and
  the stored bytes, where it was 4 MB and the stored bytes. After that read
  the buffer is as long as it was before the change. A tile or a row of a
  megabyte or less takes what it took: every FAA chart and every USGS file
  of 1 arc-second is of that kind.
- One error is another in one rare case. Where the system does not give the
  memory for a tile, and the tile's data is also bad or falls short, the
  read gave `Error::Io`, and gives `Error::Malformed` now, because it finds
  the fault in the data first.

A fault of version 0.1.0 that the entry of 0.1.1 below does not name. Its
list of faults names a tile whose right edge lies at column 2^32. The same
holds for the bottom edge. In the reader of 0.1.0 the line is `reader.rs:577`:
`let y1 = (window.y_off + window.y_size).min(tile_y + tile_height);`. For a
tile whose bottom edge lies at row 2^32 the sum does not fit in a 32-bit
number. In a build with overflow checks the read panics there ("attempt to
add with overflow"). In a build without them the sum wraps, no row is copied,
and the read gives `Ok` with the caller's buffer not written. Version 0.1.1
repaired it with the right edge. The list did not say so, and no test read
the last row. The owner said to add it here, with a test.
The test is `a_tile_that_hangs_over_the_last_row_there_can_be_is_read`, in
`tests/reader.rs`: an image one pixel wide and 4,294,967,295 rows high, in
tiles of 1,048,576 rows, whose last tile has all its data. It was run against
the reader of 0.1.0 as crates.io has it, in a scratch program: the build with
overflow checks panics at that line, and the build without them gives `Ok`
and leaves the buffer as it was.

The tests that are new, 30 in all, are in `crates/format-geotiff`.

- `tests/open.rs`, with 15 tests, is new. It holds what an open reads of each
  tag: a tag of one value gives the same file whatever its count, the
  georeferencing is the same whatever the counts of its tags, a table of
  another length than the image needs is refused, a key that points past its
  tag gets nothing, a tag whose values lie outside the file is refused, a
  "no data" text of 1,024 bytes is read and one of 1,025 is refused, and a
  long text is quoted in part.
- `tests/memory.rs`, with five more tests. An open of a file with a damaged
  count takes less than 200,000 bytes, for each of sixteen tags. A read of a
  tile, and of a row, of 64 MB by the header whose data falls short takes
  less than 1,248,576 bytes, and a second such read less than 32,000. A read
  of a valid tile of 4 MB takes less than 6 MB, its stored bytes and 200,000
  bytes.
- `tests/reader.rs`, with seven more tests: tiles and rows of more than a
  megabyte are read right, in either byte order and one after another, data
  that ends where the buffer would grow is an error, and the test of the
  last row.
- Three unit tests of the function that fills the buffer.

Checked on the Mac, on the branch as it is committed.

- The format check and the lints are clean. 421 tests pass, with 37 ignored.
  Before the repair they were 391.
- All 458 tests pass in a release build with the ignored ones, which read
  the real Washington chart.
- The new tests against the code of 0.1.1, in a scratch copy of that code
  with the new test files. Four tests of `tests/open.rs` fail there, the four
  that hold the "no data" tag and the three values of BitsPerSample. The
  memory tests of the tile and of the row fail there with 67,132,999 and
  67,155,243 bytes taken, and the open's memory test with 42,000,423 bytes.
  The other new tests pass there, the test of the last row among them:
  version 0.1.1 has that repair.
- The first commit's tree and the second commit's tree, each by itself in a
  work tree of its own: the format check and the crate's lints are clean, and
  the crate's tests pass. The third commit adds one test function, and the
  fourth changes documents.
- `scripts/compare-elevation.sh`: on the four elevation files no bit differs
  from GDAL's, read whole and in windows, and every fact agrees.
- `scripts/compare.sh` for all nine samples of the set: each passes, with
  its 56 tests, and no snapshot changed.
- The reader's tests when they are built for `wasm32-wasip1` and run under
  Bun with the repo's host: the 16 unit tests, the 39 of `tests/reader.rs`,
  the 15 of `tests/open.rs`, and 6 of the 8 of `tests/memory.rs` that are not
  ignored. The other two write a file into a folder that the host does not
  give, and are older than this change.

Checked with scratch programs, which are not in the repo. They are the
programs of the test that found the two faults, built against this branch.
They count memory with an allocator of their own, and refuse a request above
64 MiB.

- Three readers in one program, version 0.1.0, version 0.1.1 and this
  branch, on every good file on the Mac. The four elevation files, read whole,
  in bands and in 2,000 windows each: 557,566,008 samples, and none differs.
  The 179 chart files, in bands and in 200 windows each: 27,936,581,483
  pixels, and none differs. The size, the block size, the position, the
  system and the "no data" value are the same for each file.
- A good elevation file takes the memory that it took. An open of
  `USGS_1_n40w078.tif` takes 58,119 bytes, where version 0.1.1 took 58,120.
  In the program that puts faults into the reading, a read of that file
  takes 2,774,868 bytes at most with version 0.1.1 and with this branch, the
  program's own buffer among them.
- 177 fixed cases of damaged files, in a build with overflow checks, one
  without, a debug build, and on Linux on Arm in GDAL's container: no panic,
  and the same results in each. Two results differ from version 0.1.1, both
  as told above: the "no data" tag of 65,535 bytes is refused, and a tile
  with bad data whose memory the test's allocator refused gives
  `Error::Malformed`.
- Random damage to small files: 30 million tries in builds with overflow
  checks, 10 million without, a million in a debug build, 3 million on Linux
  on Arm and 3 million as wasm. No panic. The most that one try took was
  1,051,497 bytes. With version 0.1.1 one run of 5 million took up to
  6,687,206 bytes for a file of 2,204 bytes, and in the ten runs on the Mac
  432 tries took more than 1,000 times the file's length. With this branch
  no try does.
- Every bit of the header of three elevation files, flipped one at a time:
  51,712 tries, and no panic. An open took 1,524,504 bytes at most. That was
  a changed address of the directory, so that the open read a directory of
  thousands of entries from another place of the file. For
  `USGS_1_n29w090.tif` the same program ran against version 0.1.1 too: the
  results are of the same kinds but for the "no data" tag.
- Two elevation files cut at 19,631 lengths in all, 6,000 single bits of
  the stored data of `USGS_1_n40w078.tif` flipped, and 25 faults put into
  the reading itself for each of the two files: no panic, and the same kinds
  of results as with version 0.1.1.
- The tile of a gigabyte, made of each of the four elevation files as told
  above: a read takes 1,959,309, 2,002,540 and 1,956,959 bytes for the three
  files that have data there, and 64 bytes for `USGS_1_n29w090.tif`.

Not checked.

- Anything on GitHub. When this entry was written the branch was on the Mac
  only, so CI had not run on it.
- x86-64, the phones' targets, a big-endian machine, Node and a browser.
- Memory that the system refuses while a buffer grows. The code gives
  `Error::Io` of the kind `OutOfMemory` there, and no test makes it happen.
- Valid LZW data that does expand to a gigabyte.
- More than one thread.
- Any time: the Mac's load average was between 25 and 233.

These are Claude's choices.

- The first megabyte, and the doubling. A tile or a row of a megabyte or less
  takes one buffer, as before, and that is every file that viGeo reads today.
- Three values of BitsPerSample, the 1,024 bytes of a "no data" text, and the
  32 characters of a quoted one.
- A table of offsets or of byte counts of another length than the image needs
  is not read at all. The helper's first version read as much of it as the
  image needs.
- GDAL reads a "no data" text up to its first NUL byte. The reader does not:
  it reads the tag's whole text, as before, up to 1,024 bytes.
- On a 32-bit system a tile of 4 GiB or more by the header still gives
  `Error::Io` of the kind `OutOfMemory` at once, as in version 0.1.1, where a
  64-bit system decodes the data first. As wasm, two of the fixed cases give
  that error, and the Mac gives "ends before it is complete" for them.
- This section, "After 0.1.0", is new in this file.

What stays as it is.

- The reader has no upper limit of its own for a tile's size. The owner
  decided that on 2026-12-24 ("No limit"). A file whose data does expand a few
  thousand times is a valid file, and the reader takes the memory for its
  tile. A caller that wants a limit checks `block_size()` after open.
- The tables of offsets and of byte counts take 4 bytes for each strip or
  tile, which is in proportion to the file: the tables must lie inside it.
- A directory with a damaged count of entries, or one that is read from a
  wrong place, makes an open take up to about 1.6 MB, and two damaged fields
  of the GeoTIFF keys up to about 512 kB.
- A failing memory test makes the memory tests that run after it fail too,
  because they share one lock.
- The crate's version is 0.1.1 on this branch. A new version of the reader,
  its publish and its tag are the owner's to decide.

Where it is: the branch `claude/reader-memory-repair`. It was cut from `main`
at `6253e82`, and rebased onto `main` at `71980f1` before its push, on the
owner's word. Four commits hold the work: `8dc0d02`, the open, `3ede9cf`, the
read, `8d81e87`, the test of the last row, and `e93052c`, the documents. The
commit of this entry and of the record follows them, `9838511`, and the
record of the push after it. Two helpers on Sonnet built the two repairs,
each in a work tree of its own, and Claude read each change whole, changed
three places, and ran every check above itself.

Checked again on the Mac after the rebase, from 03:59 to 04:07 UTC on
2026-12-25. The checks above ran on the commits as they were before it.
`main` at `71980f1` differs from `main` at `6253e82` in CHANGELOG.md,
CLAUDE.md and docs/release.md only, so the code is what was checked above,
file for file.

- The format check and the lints are clean. 421 tests pass, with 37 ignored,
  and all 458 pass in a release build with the ignored ones.
- `scripts/compare-elevation.sh` passes: on the four elevation files no bit
  differs from GDAL's.
- `scripts/compare.sh` passes for the Washington sectional, with its 56
  tests, and no snapshot changed. The other eight samples were not compared
  again.

The branch went to GitHub as pull request 13 into `main`, on the owner's
request of 2026-12-24. The paragraphs above were last changed just before
that push, when CI had not run on the branch.

On GitHub, CI passed on the pull request with all 15 checks, at the record
of the push, `bf7e866`. That covers some of what the list above has as not
checked: the tests ran on Linux on x86-64 and on Arm, the nine chart
comparisons and the elevation files ran against GDAL on x86-64, and the
program was built for the browser and run in Node, and built for Android
and iOS. The owner merged the pull request on 2026-12-25, with "Rebase and
merge". So `main` holds each commit under a new id: `git patch-id --stable`
gives the same value for both commits of each row.

| On the branch | On `main` | What |
|---|---|---|
| `8dc0d02` | `c60d7e9` | the open |
| `3ede9cf` | `4d1c202` | the read |
| `8d81e87` | `89a2499` | the test of the last row |
| `e93052c` | `f5f3e46` | the documents |
| `9838511` | `875cf53` | this entry and the record |
| `bf7e866` | `b0fa8b6` | the record of the push |

The reader's version on crates.io is still 0.1.1, which does not have this
repair.

Added on 2026-12-25, with the version. The owner said to prepare the reader's
new version ("Yes, prepare it"). It is 0.1.2 of `vigeo-format-geotiff`, and
this entry's heading names it, where it said "after 0.1.1". No public item
changed since 0.1.0, and the list above has what changes for a caller.
`vigeo-core` stays at 0.1.0, as nothing changed in it since it was published,
and the other crates stay as they are. The crate's README,
[docs/elevation.md](docs/elevation.md) and
[docs/release.md](docs/release.md) name the version.

- The program's files did not change. Its manifest asks for 0.1.1 or later
  of the reader, so on `main` it is built with 0.1.2. The program of 0.1.0 as
  crates.io has it keeps 0.1.1 in the lock file that it was published with,
  and the README's install line, `cargo install vigeo --locked`, builds with
  that one. So a program that is installed by that line does not have this
  repair until the program has a later version. Whether it gets one for this
  is the owner's to decide.
- One sentence of [docs/elevation.md](docs/elevation.md) was out of date
  since the seven crates were published on 2026-12-24, and is corrected. It
  said that the other viGeo crates on crates.io were still at 0.0.2.
- Checked on the Mac, on `main` at `b0fa8b6` with this change, without the
  network: the format check and the lints are clean, 421 tests pass with 37
  ignored, and `cargo package` packs 22 files and builds the package against
  `vigeo-core` 0.1.0 as crates.io has it, out of cargo's cache. The reader's
  source, its tests and `crates/core` are `main`'s files, with no difference,
  and CI passed on `main` at `b0fa8b6` with all 15 checks.
- Not run again for this on the Mac: the tests in a release build with the
  ignored ones, the chart comparisons and the elevation comparison. The
  change is a version number and words. A dry run of the publish with the
  network was not made.
- The documents name 0.1.2 as the reader's version on crates.io. That is so
  only once it is published. The publish itself is not in this entry.

Added on 2026-12-26, after the merge and the publish. The version went to
GitHub as pull request 14 into `main`, on the owner's request of 2026-12-25,
and CI passed on it with all 15 checks. The pull request was merged that day,
at 19:09 UTC, with "Rebase and merge". So `main` holds each commit under a new
id, and `a2a22af` has the files of `0a83621`:

| On the branch | On `main` | What |
|---|---|---|
| `b9fa0b3` | `947fd7e` | the record of pull request 12's merge |
| `ac3df75` | `2525380` | the record of pull request 13 |
| `7c85cd6` | `d2e8988` | the record of pull request 13's merge |
| `75c06e8` | `b131f5b` | the version |
| `ad0e513` | `6ce8ada` | the record of the version |
| `0a83621` | `a2a22af` | the record of the push |

CI passed on `main` at `a2a22af` with all 15 checks. The owner then said to
publish ("Yes, publish"). So `vigeo-format-geotiff` 0.1.2 is on crates.io
since 2026-12-26, 04:46 UTC, published from `a2a22af`, after the reader's
tests and a dry run of the publish had passed there. The checksum that
crates.io gives for it is that of the package made from that commit. The
reader on crates.io now has this repair, and what the paragraphs above say
about a version that is still 0.1.1, and about a publish that is not made,
was true before that. No tag was made. The program on crates.io did not
change: installed with `--locked`, it is still built with the reader's 0.1.1.
[CLAUDE.md](CLAUDE.md) has the record.

Added on 2026-12-26, with the tag. The owner said to tag the version ("Tag
it"). The tag `vigeo-format-geotiff-v0.1.2` is on GitHub since 04:51 UTC that
day, on `a2a22af`, the commit that the version was published from. It is a
plain tag, as the one for 0.1.1 is, and has no GitHub release.

## 0.1.0

The first release of viGeo. It holds every entry below, from M0 to M20.

- `vigeo-core` 0.1.0 and `vigeo-format-geotiff` 0.1.1 are on crates.io since
  2026-12-24, from earlier commits of `main`. The entries "M20 Elevation files
  in the reader" and "vigeo-format-geotiff 0.1.1: the reader holds a tile's
  size against its data" say which.
- The other seven crates are published at 0.1.0 in one round, from one commit
  of `main`: `vigeo` (the program), `vigeo-proj`, `vigeo-warp`, `vigeo-tiles`,
  `vigeo-format-png`, `vigeo-format-pmtiles` and `vigeo-faa-charts`. The tag
  `v0.1.0` goes on that commit. When this heading was written, on 2026-12-24,
  that publish and the tag were still to come. The publish was made later that
  day, from `6253e82` ("The publish of the seven crates" below). The tag was
  still to come then. It was made on 2026-12-25 ("The tag and the release"
  below).
- [docs/release.md](docs/release.md) has the steps of the release, in order.

### The "About" box

On 2026-12-26, at 05:22 UTC, on the owner's word ("Set the About box"), the
repo's "About" box on GitHub got its text and its homepage. It is the last
part of the ninth step of the release, and it changes no file of the repo.

- **The text** is the one of the release plan of 2026-12-21: "A Rust tiler
  that turns FAA raster charts (GeoTIFF) into PMTiles map tiles. Not for
  navigation." The homepage is the public page,
  <https://alexjvig.github.io/viGeo/>.
- **Read back** from GitHub: both are as set. Before, both were empty. No
  topics were set, because the plan names none.
- **The cycle after the release.** The first run of the chart cycle on the
  schedule after the tag started at 11:31 UTC on 2026-12-25, and passed with
  nothing new to publish. That is the second check of the eighth step, which
  "The tag and the release" below left open. Its log was not read.

### The tag and the release

On 2026-12-25, at 03:28 UTC, on the owner's word, the tag `v0.1.0` was made on
`main` at `6253e82`, the commit that the seven crates were published from,
with the GitHub release "viGeo 0.1.0". It is the eighth step of the release,
and it changes no code.

- **The command** is the one of [docs/release.md](docs/release.md):
  `gh release create v0.1.0 --target <commit> --latest`, with a title and a
  file of notes. Before it, `main` on GitHub was at `6253e82`, CI had passed
  there, and no tag started with `v0`.
- **Read back.** The tag is on `6253e82`. The release is published, is no
  draft and no prerelease, and holds no file: GitHub adds the source.
  `releases/latest` answers `v0.1.0`, so the "Latest" label moved there from
  `sample-chart-washington-99`. The tag started no workflow.
- **The notes** say what viGeo is and that its output is not certified for
  navigation. They give the install line, the two pages' addresses, the
  comparison with GDAL in three lines with the README's numbers, what the
  release holds, and the crates. They link to the README at the tag and to
  this changelog. Each link answers.
- **The two crates that were published earlier.** The notes say that
  `vigeo-core` 0.1.0 and `vigeo-format-geotiff` 0.1.1 were published earlier,
  "from earlier commits", and not "of `main`" as the release's steps word it:
  `vigeo-core` came from `e0f51e3`, a commit of a pull request's branch, which
  is on `main` under another id. The notes add that their files are the same
  at the tag. That was checked with git: `crates/core` and the workspace's
  `Cargo.toml` are the same at `e0f51e3` and at `6253e82`, and
  `crates/format-geotiff` and that file at `b1285f1` and at `6253e82`.

Not checked when this was written: the next run of the chart cycle on the
schedule after the release, which the eighth step asks for. Its slot is 04:17
UTC, and none had started at 03:28 UTC. Still to come then: the "About" box.

### The public page

On 2026-12-25, at 03:00 UTC, on the owner's word, the workflow "Public page"
ran by hand from `main` at `6253e82` (run 51713519284). It was its first run.
It ended with success at 03:05 UTC, and the page is on the web at
<https://alexjvig.github.io/viGeo/>. It is the second half of the seventh step
of the release, and it changes no code.

- **The build.** The comparison of the Washington sectional with GDAL passed
  in the build job, with 56 tests. The site that Pages took is 372,718,392
  bytes. The deploy step took 25 seconds, where Pages allows 10 minutes.
- **At the public address,** every part answers: the page, the tile file,
  GDAL's tiles, the tiling page with the program for the browser, and the
  notices. The tile file as served has 148,954,035 bytes and the SHA-256 that
  the README states. The homepage address that every crate names answers with
  status 200 since then.
- **Range requests.** Pages compresses the `.pmtiles` file and the `.wasm`
  file for a client that accepts gzip, and then answers a range request with
  bytes of the compressed stream: that was seen with `curl`. Chromium 156, in
  the Claude app's browser, asked without gzip, got the file's own bytes, and
  drew both maps with no message in its console. Safari drew both maps too,
  in the simulator of an iPhone with iOS 27.3. So viGeo's tiles are not put on
  the page as a folder as well.
- **The tiling page,** at the public address, in Chromium: it tiled the
  Western Aleutian Islands West sectional of edition 99, cropped to its
  boundary, into 23,248,519 bytes in 37.6 seconds on one thread. The program
  built from the same code on the Mac makes the same bytes. That chart was
  taken because its file is 8.5 MB, and the tool that hands a file to the page
  takes 10 MB at most. In Safari the tiling page loads, and no chart was tiled
  there.
- **Found.** GDAL's 1,827 tiles on the page are 225,040,635 bytes in all, one
  byte more than `scripts/page.sh` counted on the Mac on 2026-12-22. Which
  tile differs was not looked for. GitHub's machine runs GDAL's build for
  x86-64, and the Mac its build for Arm.

Not checked: the page in Firefox, on a phone and in Safari on a Mac, a chart
tiled by the tiling page in Safari, and the Washington sectional in the tiling
page at the public address. Still to come when this was written: the tag
`v0.1.0` and the "About" box.

### GitHub Pages turned on

On 2026-12-25, at 02:50 UTC, on the owner's word, GitHub Pages was turned on
for the repo, with GitHub Actions as its source. It is the first half of the
seventh step of the release. It changes no code, and it publishes nothing.

- The site's address is `https://alexjvig.github.io/viGeo/`, with https
  enforced and no domain of its own. GitHub made the environment
  `github-pages` with the setting, and only the branch `main` may deploy to it.
- No workflow ran with the setting, and the address still answers with status
  404. The page comes with the first run of the workflow "Public page", which
  needs the owner's go and has never run.

### The stranger's run from crates.io

On 2026-12-25, at 02:15 UTC, on the owner's word, the stranger's workflow ran
with the program from crates.io (run 51707882753, from `main` at `6253e82`).
It is the sixth step of the release, and it changes no code. It is the first
time that the README's install line, `cargo install vigeo --locked`, ran as it
stands.

- **Linux on x86-64, Linux on Arm and macOS on Arm passed.** Each got Rust
  1.101.0 with the README's own line. Each installed `vigeo 0.1.0` from
  crates.io, with `vigeo-format-geotiff` 0.1.1, the other seven crates at
  0.1.0, and the three crates from outside at the versions of the program's
  lock file. Each tiled the Washington sectional of edition 99 into
  148,954,035 bytes with the SHA-256 that the README states. The zip file has
  the SHA-256 that the README states for it. No machine fetched Rust 1.100.1
  during the install. The program held 78.8 to 100.4 MB, by its own count.
- **The macOS machine came at the second try.** In the first attempt GitHub
  gave the macOS job no machine, and cancelled it after 15 minutes with no
  step started, so that attempt ended as failed. That one job was started
  again in the same run, got a machine ten minutes later, and passed. The
  results of the other three machines are those of the first attempt.
- **Windows** was tried, and failed at the README's second line, as in both
  runs before: the machine's Git Bash has no `unzip`. The program was
  installed from crates.io there. Nothing is repaired for Windows in 0.1.

So the "done when" of M14 passed on the three systems that are required: a
stranger can install the program and tile a chart from the README alone. Still
to come when this was written: the public page, the tag `v0.1.0` and the
"About" box.

### The publish of the seven crates

On 2026-12-24, on the owner's word, the seven crates went to crates.io at
0.1.0: `vigeo` (the program), `vigeo-proj`, `vigeo-warp`, `vigeo-tiles`,
`vigeo-format-png`, `vigeo-format-pmtiles` and `vigeo-faa-charts`. It is the
fifth step of the release, and it cannot be undone. With `vigeo-core` 0.1.0 and
`vigeo-format-geotiff` 0.1.1, which were out already, all nine crates are on
crates.io with the files of `main`.

- **The commit** is `main` at `6253e82`. CI, the stranger's run and the dry
  run had passed on it. The publish was made from a clean tree at that commit,
  with the line of [docs/release.md](docs/release.md), step 5.
- **The upload** took 11 seconds, from 22:35:49 to 22:36:00 UTC, and did not
  stop. Cargo uploaded `vigeo-faa-charts`, `vigeo-format-png`, `vigeo-proj`,
  `vigeo-tiles` and `vigeo-warp`, then `vigeo-format-pmtiles`, then `vigeo`,
  and waited for crates.io after each of the three.
- **Checked after it.** crates.io lists the seven at 0.1.0, none yanked, each
  with Rust 1.100 as its lowest version and the MIT license, and it serves the
  README of each. `vigeo-faa-charts` and `vigeo-format-pmtiles` are new names
  there.
- **This 0.1.0 holds M14 to M20.** The versions that the plans of M15 to M19
  named are not made, by the plan of 2026-12-24: each of those milestones has
  its version on crates.io with this publish.

Not checked when this was written: `cargo install vigeo --locked` from
crates.io, which the stranger's run after the publish is for, and which is the
"done when" of M14. The tag `v0.1.0`, the public page and the "About" box were
still to come.

docs.rs built the docs of the six libraries by itself, within two minutes of
the publish. For the program, which has no library, it gives no docs.

### The stranger's run from the release commit, and the dry run

These are two checks, the third and the fourth step of the release, and they
change no code. Both were made on 2026-12-24, at `main` at `6253e82`, the
commit that holds the release commit.

- **The stranger.** The workflow ran by hand, on the owner's word, with the
  program from that commit (run 51679025344). Linux on x86-64, Linux on Arm and
  macOS on Arm passed. Each got Rust 1.101.0, installed `vigeo 0.1.0`, and
  tiled the Washington sectional of edition 99 into 148,954,035 bytes with the
  SHA-256 that the README states. The zip file has the SHA-256 that the README
  states for it. No machine fetched Rust 1.100.1 during the install.
- **Windows** was tried, and failed at the README's second line, as in the
  first run: the machine's Git Bash has no `unzip`. The program was built and
  installed there. Nothing is repaired for Windows in 0.1.
- **The dry run.** `cargo publish --dry-run --locked`, with the seven crates
  named, on a clean tree at that commit, on the Mac, with the network. It ended
  with exit status 0. All seven were packed, and each was built from its
  package. Nothing was uploaded. Cargo would upload them in this order:
  `vigeo-faa-charts`, `vigeo-format-png`, `vigeo-proj`, `vigeo-tiles`,
  `vigeo-warp`, `vigeo-format-pmtiles`, `vigeo`. The program's package names
  the reader at 0.1.1, and its lock file has `vigeo-core` 0.1.0 and
  `vigeo-format-geotiff` 0.1.1 from crates.io. Each package holds its README
  and its license file.

Not checked: whether crates.io takes the two new names, whether docs.rs builds
the six libraries, and `cargo install vigeo --locked` from crates.io. Those
come with the publish and the stranger's run after it.

### The cycle's first full run

This is a check, not a milestone, and it changes no code. On 2026-12-24 the
chart cycle ran for the first time from a `main` that holds M16 to M20: run
51668674203, on the schedule, made at 21:18 UTC from `main` at `f1b1f36`. It is
the first run with 125 charts and with the two region jobs, and reading it is
the first step of the plan of 2026-12-24 for the release. All 129 jobs passed,
and the run published the set `charts-2026-10-29-7` by itself, at 22:23 UTC.

- **The FAA** still gave the charts dated 10/29/2026 as the ones in effect, for
  all 125 charts, and 12/24/2026 as the date of the next edition for each. So
  the set is made from the files dated 10/29/2026. New were the 33 terminal
  area charts and the 36 low charts that no set had, and the two regions.
- **The charts.** Each of the 125 passed every check of the comparison with
  GDAL: 56 tests passed and none failed, in each job. The program held 148.1
  to 189.8 MB. One pixel in all is a tie, on the Kansas City sectional, as in
  the sets before. The longest job took 478 seconds. The 125 jobs ran from
  21:20 to 21:42 UTC.
- **The sheets.** The sheet check passed for all 125. The boundaries of the 69
  new charts were measured on the sheets dated 12/24/2026, and this run tiled
  the sheets dated 10/29/2026. Each of those has the size of the measured
  sheet, and no corner lies farther than 5.0e-7 of a degree from its place.
  The check cannot see a frame or an inset that moved within a sheet. Only
  L-34 was held against both editions, by its frame (M18): the 69 sheets
  dated 10/29/2026 were not looked at.
- **The regions.** Both passed. For `lower-48` the overview has zooms 2 to 7
  and 326 tiles, 118.0 MB, made in 298.5 s on 4 threads with 112.9 MB held.
  Each of its 85,458,944 pixels is the charts' own tiles laid over one another
  and averaged. At zooms 8 to 10 two pixels at a seam are see-through, by
  1.6 % at most. For `lower-48-enroute-low` the overview has 317 tiles, 40.8
  MB, made in 236.8 s with 126.1 MB held, and each of its 83,099,648 pixels is
  the charts' own tiles joined and averaged. At zooms 8 to 11, 79,577 pixels
  at the seams are see-through, by 27.1 % at most, where this region may have
  30 %. The two jobs took about ten and seven minutes, of a limit of 120.
- **The set.** `charts-2026-10-29-7` has 128 files, 11.93 GB: 125 tile files,
  the two overview files and the manifest. The sectionals are 9.39 GB, the
  terminal area charts 1.58 GB, the low charts 0.81 GB and the overviews 0.16
  GB. The manifest has 125 charts, each with `kind`, `effectiveDate` and
  `expiryDate`, and two regions, each with its charts in order and its
  overview. For each of the 127 files that it names, the size and the SHA-256
  are the ones that GitHub gives for the release's file. It names
  the sectionals as edition 100 of 10/29/2026, as the FAA's lookup does since
  2026-12-24. The publishing job took 30 minutes and 54 seconds, of a limit of
  45.
- **What it settles.** A published set holds both overview files, which the
  "done when" of M17 and of M19 asks for. The version on crates.io, which each
  of M16 to M19 also ends with, comes with the publish of the seven crates.
  The publish no longer waits for this run.

Not checked: the tile files of the set were not downloaded or opened, and no
map library read them. The 69 older sheets were not looked at. What the FAA's
lookup answers for the next edition after its change to 12/24/2026 is still
not known. The step that removes a draft that was not finished was skipped, as
nothing failed. When the FAA serves the files dated 12/24/2026, the cycle makes
a whole new set by itself.

### The release commit

This is the last change before the publish of the seven crates, and it is not
a milestone. On 2026-12-24 the owner asked for a plan for the versions of the
seven crates whose present files were not on crates.io, and accepted its seven
points that day ([docs/release.md](docs/release.md), "The plan of
2026-12-24"). This change is the plan's second step.

- **The program asks for the repaired reader.** `crates/cli/Cargo.toml` names
  `vigeo-format-geotiff` "0.1.1", where it named "0.1.0", which also let in
  the version that does not hold a tile's size against its data. The lock file
  had 0.1.1 already and did not change, so no tile byte changes.
- **Where the sample's bytes were seen.** The README, the program's README,
  `docs/comparison.md` and `docs/platforms.md` said that CI had not run on the
  present form of the tiles. It runs on that form since M15 came into `main`,
  and passes. The README now names the systems on which the sample's tile file
  has its SHA-256: the Mac, GitHub's machines with Linux on x86-64, Linux on
  Arm and macOS on Arm, and the browser's build in Node. It has a row for the
  stranger's run, and says what was seen on Windows. No number was made up for
  the present form: the times and the memory of GitHub's machines are still
  those of the earlier form, and are named as such.
- **The release's steps** are in the order that the owner accepted, in
  `docs/release.md`.
- **A comment in the stranger's workflow** says what the run of 2026-12-24
  showed about rustup. Nothing else in a workflow changed.

Checked on the Mac, on the branch of this change:

- The format check and the lints are clean. 391 tests pass, with 37 ignored.
- `scripts/cycle-new-test.sh` makes its 33 checks, and
  `scripts/cycle-look-test.sh` passes.
- `scripts/compare.sh` passes for the Washington sectional, with 56 tests: no
  pixel of zoom 11 differs from GDAL's, the snapshot holds, and the tile file
  has the README's SHA-256.
- `cargo package --locked --offline` packs the seven crates, and each builds
  from its package against `vigeo-core` 0.1.0 and `vigeo-format-geotiff` 0.1.1
  as crates.io has them. The program's package names the reader at 0.1.1.
- `scripts/readme-block.sh` prints the three blocks that it printed before.

Not checked: anything on GitHub for this change. The dry run of the publish,
which needs the network. The other eight comparisons and the elevation files
on the Mac: no code changed, and CI runs them. The cycle's first full run from
`main`, with 125 charts and both regions, had not started when this was
written, at 20:18 UTC on 2026-12-24. The publish waits for it.

### The stranger's first run

This is a check, not a milestone, and it changes no code. On 2026-12-24 the
workflow that plays a stranger ran for the first time, by hand, on the owner's
word, from `main` at `e58c303` (run 51649813202). It installed the program from
that commit, not from crates.io, and ran the README's own commands.

- Linux on x86-64, Linux on Arm and macOS on Arm passed. Each got Rust 1.101.0,
  installed `vigeo 0.1.0`, and tiled the Washington sectional of edition 99
  into 148,954,035 bytes with the SHA-256 that the README states. The zip file
  that the README's first line downloads has the SHA-256 that the README states
  for it.
- Windows was tried, and failed at the README's second line: the machine's Git
  Bash has no `unzip`. The program was built and installed there, and tiled
  nothing. Nothing is repaired for Windows in 0.1.
- Not checked by this run: the install from crates.io, which is the "done when"
  of M14, an older Rust than 1.101.0, and a machine with no C compiler.

### vigeo-format-geotiff 0.1.1: the reader holds a tile's size against its data

This is a repair, not a milestone. On 2026-12-24 the owner gave Claude a
report of a fault in `vigeo-format-geotiff` 0.1.0. The reader takes TileWidth
and TileLength from the header with no upper limit. With both at 2^31, in a
file of one tile, the tile's size in bytes does not fit in a number, and a
read panics. Wanted: `Error::Malformed`. The report added one thing from the
code, which was not tried: a large tile size that does fit makes the reader
ask for that many bytes.

Both are so. They were reproduced that day on the reader of 0.1.0, with files
made up in a test. That reader is `main` at `c59ffa4`: its crates are the
files of `e0f51e3`, which 0.1.0 was published from.

- A file of floats with one tile, whose header gives 2^31 by 2^31 for the
  tile. A read panics at `reader.rs:535` in a build with overflow checks
  ("attempt to multiply with overflow"), and at `reader.rs:591` in a build
  without them ("range end index 8589934592 out of range for slice of length
  0"). Those are the two lines that the report names.
- The same file with 4,096 by 4,096 in its header, which is 64 MB for a tile
  whose data gives 1,024 bytes. The read took 67,109,130 bytes, and then gave
  the error "tile 0 ends before it is complete".

Three more faults of the same kind were found in the reader. Version 0.1.0
has them too.

- A tile whose right edge lies at column 2^32. A read of it panics at
  `reader.rs:575` with overflow checks ("attempt to add with overflow"), and
  at `reader.rs:586` without them. The made-up file is an image 4,294,967,295
  pixels wide, in tiles of 1,048,576 pixels by 1, and the tile that is read
  has all its data. So this one needs no wrong size, and the file has about a
  megabyte.
- A file in strips with LZW. A row is as long as the header says that the
  image is wide. With a width of 2^26 in the header, a read took 67,108,993
  bytes before it gave the error "strip 0 ends before row 0 is complete".
- A file in strips with no compression, with the largest width, height and
  rows per strip that a header can give. The strip's rows have more bytes
  than a 64-bit number holds, and a read panics at `reader.rs:457` in a build
  with overflow checks. Without them it gives the right error, by chance.

A fourth, which this list did not name, was repaired with them: a tile whose
bottom edge lies at row 2^32. The entry "vigeo-format-geotiff 0.1.2" above
tells it, and has its test.

The repair is in `crates/format-geotiff/src/reader.rs`, in commit `ac478dd`.

- Before a read takes memory for a tile or for a row, it holds that size
  against the stored data of the tile or the strip. Data with no compression
  must be as long as the size. LZW data decodes to 3,839 bytes for each 9
  bits at most: a code takes 9 bits or more, and stands for 3,839 bytes at
  most, because the table has 4,096 places, 258 are taken from the start, and
  each later place holds a string one byte longer, at most, than the longest
  before it. That is 3,412 times the data's length.
- A size beyond that gets the error that too little data got before, in the
  same words: "tile 0 ends before it is complete", "tile 0 is shorter than
  its pixels", "strip 0 ends before row 0 is complete" or "strip 0 is shorter
  than its rows". Each is an `Error::Malformed`, and it comes when a read
  reaches the tile or the strip, not when the file is opened. No message is
  new.
- The sizes are worked out as 64-bit numbers, with a check where a 64-bit
  number does not hold them. A tile's right edge and bottom edge stop at the
  largest number that a column or a row can have.
- Memory that the system does not give for a work buffer is an error, an
  `Error::Io` of the kind `OutOfMemory`. Before, it ended the program.
- A file that could be read is read as before, and the work buffers grow as
  before.

Commit `860aaf7` says this in the crate's README and in
[docs/elevation.md](docs/elevation.md), under "A damaged file".

Checked on the Mac, on 2026-12-24, on the branch as it was cut from `main` at
`c59ffa4`:

- Seven new tests. Four are in `tests/reader.rs`: a tile size that the data
  cannot fill, for floats and for color, with LZW and without, at 2^31, at
  the largest number and at 4,096 a side. A row that its strip cannot fill.
  The tile at column 2^32, which is read. And a megabyte of one value, which
  packs smaller than any other data and is still read, in a tile and in a
  strip. One is in `tests/memory.rs`: for a tile and for a row of 64 MB in
  the header, the read takes less than 32,000 bytes. Two are unit tests of
  the two new functions. On the reader of 0.1.0 the first, the second, the
  third and the one in `tests/memory.rs` fail as told above.
- The limit for LZW refuses nothing that can be read. Data made by hand to
  expand as far as LZW allows decoded to 2,518 times its length: 155,409
  bytes gave 391,270,880. The LZW encoder made 64 MB of one value 1,335 times
  smaller. That was a scratch test, and it is not in the repo.
- The format check and the lints are clean. 335 tests pass, with 34 ignored.
- `scripts/compare-elevation.sh`: on the four elevation files no bit differs
  from GDAL's, read whole and in windows, and every fact agrees.
- `scripts/compare.sh` for all eight samples of the set: each passes, with
  its 54 tests, and no snapshot changed. The reader is in the path of every
  chart, and L-34 is the one sample that is stored in tiles.
- All 369 tests pass in a release build with the ignored ones, which read the
  real Washington chart.
- The reader's 13 unit tests and the 32 tests of `tests/reader.rs` pass when
  they are built for `wasm32-wasip1` and run under Bun with the repo's host.
  That is a 32-bit system, where a size may not fit the machine's own number.

Checked again on the Mac that day, after the rebase that is told below. These
checks ran on the three commits as they lie on `main` at `891c1c0`. `main` at
`74422e1` differs from that in CHANGELOG.md and CLAUDE.md only, so the code
that was checked is this branch's code, file for file.

- The format check and the lints are clean. 391 tests pass, with 37 ignored.
- `scripts/compare.sh` for all nine samples of the set: each passes, with its
  56 tests, and no snapshot changed. The ninth sample is the pair of two
  scales, which `main` has since M19.
- `scripts/compare-elevation.sh` passes: on the four elevation files no bit
  differs from GDAL's.
- All 428 tests pass in a release build with the ignored ones.

Not checked: anything on GitHub, when this was written. CI runs on a pull
request and on `main` only, and the pull request is opened with the push of
this entry. `tests/memory.rs` in wasm. The reader's tests in wasm after the
rebase: the crate's files are the same as before it. A system that does
refuse memory: the test gives the function a size that no system has. x86-64
and the phones' targets, on the Mac.

These are Claude's choices, and the owner has not reviewed them yet. The
check is made when a read reaches a tile or a strip, as for a tile of no
bytes, and not when the file is opened. The words of the errors are those
that were there. Memory that is not given is an `Error::Io`, and the error
type has no new kind, which would break it for those who match on it. The
strips were repaired too, though the report names tiles.

One thing stays as it is, and it is the owner's to decide. A file whose data
does expand a few thousand times is a valid file, and the reader takes the
memory for its tile: up to 3,412 times the tile's stored bytes. Only an upper
limit of the reader's own for a tile's size would stop that, and such a limit
refuses some valid files. None was added. A caller can set its own:
`block_size()` gives the tile's width and height as the header has them,
before any tile is read. [docs/elevation.md](docs/elevation.md) says so.

Version 0.1.0 on crates.io has these faults. The repair is on the branch
`claude/reader-tile-size-limit`, in three commits. The branch was cut from
`main` at `c59ffa4`. While the first comparisons ran, the owner said that
Claude can go on and push when they finish, so that he can show the result.
So the branch first went to GitHub as it was then, with the commits `7c6fefe`,
`9fa79a5` and `9bc7efc`, and with no pull request.

`main` did not stay where it was. That day pull request 5 was merged, which
put M16 to M19 on `main`, and then pull request 6, with records of that
merge: `main` is at `74422e1`. The owner said to open a pull request for the
repair, and to rebase before pushing. So the three commits were made again on
top of `74422e1`, each with the same change: `ac478dd` for `7c6fefe`,
`860aaf7` for `9fa79a5`, and the commit of this entry for `9bc7efc`. One file
needed a hand, CLAUDE.md, where `main` has new text at the place of this
repair's record: it is `main`'s file with the record after it. Between
`c59ffa4` and `74422e1` nothing changed in `crates/format-geotiff`, in
`crates/core` or in docs/elevation.md, so the reader's crate is the same
files before and after. The push replaced the branch on GitHub, so the three
ids that were pushed first are on no branch there any more.

The crates' version is still 0.1.0 on the branch: a published version cannot
be replaced, so the repair needs a new version of `vigeo-format-geotiff`.
`vigeo-core` did not change. The merge of the pull request, the version and
the publish each need the owner's go.

The merge. The owner said to merge pull request 7 with "Rebase and merge" when
all checks had passed. All 15 passed on the pull request, at `ab5ed5b` (run
51642396989): the format check, the lints and the tests, the nine chart
comparisons, the elevation files, the browser's build run in Node, the Arm
Linux machine, and the Android and iOS builds. So what was "not checked" on
GitHub above is checked there now, on x86-64 and on Arm. Claude merged it on
2026-12-24, at 18:29 UTC. Since then `main` is at `2d378d8`, with the files of
the branch, and each commit is the same change under a new id:

- `0223b91` on `main` is `ac478dd`, the repair with its tests.
- `50891fc` on `main` is `860aaf7`, the documents.
- `2d378d8` on `main` is `ab5ed5b`, this entry and the record.

The crates' version is still 0.1.0, and crates.io still has the reader with
the faults. The new version and its publish need the owner's go.

Added on 2026-12-24, with the version. The owner said to publish the reader's
new version ("Publish the new reader version to crates.io"). It is 0.1.1 of
`vigeo-format-geotiff`. The repair changes no public item, so a caller of
0.1.0 needs no change. Since this commit the crate has a version of its own
in its manifest, where it took the workspace's. `vigeo-core` stays at 0.1.0,
as nothing changed in it since it was published, and the other crates stay as
they are. The crate's README, [docs/elevation.md](docs/elevation.md) and
[docs/release.md](docs/release.md) name the version. Checked on the Mac, on
`main` at `e58c303` with this change: the format check and the lints are
clean, 391 tests pass with 37 ignored, and a dry run of the publish packs 21
files and builds the package against `vigeo-core` 0.1.0 as crates.io has it.
The chart comparisons were not run again for this on the Mac: the change is a
version number and words. The publish itself is not in this entry.

### M20 Elevation files in the reader

The milestone is built on the Mac and is not finished. Its "done when" has
three parts. Every sample equals GDAL's to the bit for the four files, read
whole and in windows, in CI: on the Mac that is so, and CI has not run,
because nothing is pushed. Every chart passes its comparison with GDAL as
before, and no tile byte changed: on the Mac that is so for the sample set.
Published on crates.io: not done, and it comes in its turn, with the versions
that are still to be published. What is built is committed and not pushed:
10 commits, `749d82b` to `7cba3e6`, all made on 2026-12-24 on the
branch `claude/m20-elevation-reader`, on top of `46ca79d`, which is `main`.
The commit that wrote this entry follows them. Nothing in this entry has run
on GitHub.

The owner asked for this on 2026-12-24, with a request of seven points and a
"done when". He accepted the plan that day ("As recommended"), with nine
decisions, each as recommended, and said "Yes, start" to the start and to the
download of the four files, with M14 to M19 still open. [CLAUDE.md](CLAUDE.md)
has the decisions and, under "M20 as built", what was built beyond them.
[docs/elevation.md](docs/elevation.md) is the document for a user of the
crate.

Added on 2026-12-24, at about 10:45 US Eastern time. The owner had the
report of what was built and checked, and accepted M20 as built ("Yes,
accepted"). The milestone is still not finished, for the reasons above: the
push, the upload of the four files and the publish each wait for his go.

Added on 2026-12-24, at about 11:00 US Eastern time. The owner asked for a
pull request, with the app's "Create PR". That is his request for this push:
the branch goes to GitHub, in a pull request into `main`. `main` stays as it
is, so nothing that is published changes. The paragraphs above are as they
were true before that: they say "not pushed", and that nothing in the entry
has run on GitHub. What CI gives on the pull request is not in this entry.

Added on 2026-12-24, at about 11:30 US Eastern time, after the publish. CI ran
on the pull request, which is pull request 4, at `e0f51e3`. Of its 14 checks,
13 passed. The new job, "GDAL comparison, elevation files", passed in 53 s on
GitHub's `ubuntu-latest` machine, with the four files fetched from the USGS
by the script, and all eight chart comparisons passed there. The iOS build
did not run: GitHub gave it no macOS machine, and cancelled it after 15
minutes with no step started. It was started again, and was still waiting
when this was written. The owner had said to publish the two crates when all
checks had passed ("Yes, publish"), and then to publish without that check
("Publish now"). So `vigeo-core` 0.1.0 and `vigeo-format-geotiff` 0.1.0 are
on crates.io since 2026-12-24, 16:26 UTC, published from `e0f51e3`. The other
seven crates were not published: five of them, the program among them, are
at 0.0.2 on crates.io, and two are not there. A scratch program, built
against the two crates as crates.io has them, read the four files whole,
and no sample differs from GDAL's. No tag was made. Still open: the merge of
the pull request, the iOS build's result, and the four files as release
files. The paragraphs above, and the lists below, are as they were true
before the push.

Added on 2026-12-24, after the merge. The owner merged pull request 4 himself
on GitHub, at 16:49 UTC, which is 11:49 US Eastern time, with "Rebase and
merge". At that time 13 of the pull request's 14 checks had passed at
`da431f4`, the elevation files and all eight chart comparisons among them.
The iOS build had not run: GitHub gave it no macOS machine, and cancelled it
after 15 minutes with no step started, as it had at `e0f51e3`. Since then
`main` holds M20, at `c59ffa4`, and the chart cycle builds viGeo from it. M20
changed neither the cycle's workflow nor its scripts nor the chart list, and
no tile byte, so the cycle makes the sets that it made before. The files on
`main` are those of the branch at `da431f4`. Each of the 14 commits is the
same change under a new id: `git patch-id --stable` gives the same value for
both commits of each pair. This entry and [CLAUDE.md](CLAUDE.md) name the
commits by the ids that they had on the branch. GitHub removed the branch,
and the pull request's page keeps those commits. The table gives each
commit's id on `main`. One commit of the branch was not on GitHub at the
merge, `6a1f482`, the record of the push of `da431f4` and of Auto-fix for the
pull request. So it is not on `main` by itself: it is `24455c7` on the branch
of M16 to M19, and reaches `main` with that branch. Auto-fix was for that
pull request, and is over. Claude's reading, which is not the owner's words:
he decided the merge, and nothing else. CI ran on `main` at `c59ffa4` when
this was written, at 16:57 UTC: 12 of its 14 jobs had passed, the elevation
files and the seven comparisons of one chart among them, the pair of
sectionals was running, and the iOS build was waiting for a machine. So of
the "done when", the two crates are on crates.io, and the comparison of the
four files passed in CI, on the pull request and on `main`. Every chart
comparison passed on the pull request. Still open: the four files as release
files, and the iOS build, which has not run on this code.

| On the branch | On `main` | The commit |
|---|---|---|
| `749d82b` | `6003dd6` | Add M20 to the brief, and record the owner's acceptance of its plan |
| `dac85ca` | `be670c5` | Record the owner's go for M20, and for the download of the four files |
| `e066f35` | `3e44080` | Read USGS 3DEP elevation files: one band of 32-bit floats |
| `080f7de` | `5c62c4e` | Print an elevation file in `vigeo info`, and refuse it in `vigeo tile` |
| `899d2e4` | `5f1081b` | Hold the reader against GDAL on four USGS elevation files |
| `b2abd15` | `84d008c` | Test a palette image in a geographic system |
| `2bb0cf3` | `b52f600` | Pass a source's "no data" value through `Held` |
| `d09f19f` | `550dd31` | Name float images in the refusal of other pixels |
| `1586bee` | `b2cd097` | Document the reading of elevation files |
| `7cba3e6` | `5e05542` | Say in docs/elevation.md that the test also ran on Linux on Arm |
| `a7af351` | `b835f48` | Add M20 to the changelog, and record M20 as built |
| `0a9ff67` | `1fd4d45` | Record the owner's acceptance of M20 as built |
| `e0f51e3` | `6982581` | Record the owner's request for M20's pull request |
| `da431f4` | `c59ffa4` | Record the publish of vigeo-core and vigeo-format-geotiff 0.1.0 |

Added on 2026-12-24, after the upload. The two things that the paragraph
above has as still open are done. The iOS build ran on this code and passed:
in CI on the pull request of M16 to M19, at `5064d72`, and on `main`, at
`891c1c0` and at `74422e1`. And the four files are release files of the repo
since 18:27 UTC, on the owner's word ("Upload the four elevation files."),
under the tag `sample-elevation-2026-12-24`, unaltered. GitHub's own SHA-256
of each stored file is the pinned one, and each file's address answers with
the file's length. No file was fetched back from the release, and the fetch
script was not run against it: it asks the USGS first. The script's comment
and [docs/elevation.md](docs/elevation.md) say "kept" where they said "to be
kept". So the three parts of the "done when" are met: the
comparison of the four files in CI, on the pull request and on `main`, every
chart comparison there, with no snapshot changed, and the two crates on
crates.io.

The table below is the one that this entry had before the merge.

| Commit | What it does |
|---|---|
| `749d82b` | Add M20 to the brief, and record the owner's acceptance of its plan |
| `dac85ca` | Record the owner's go for M20, and for the download of the four files |
| `e066f35` | Read USGS 3DEP elevation files: one band of 32-bit floats |
| `080f7de` | Print an elevation file in `vigeo info`, and refuse it in `vigeo tile` |
| `899d2e4` | Hold the reader against GDAL on four USGS elevation files |
| `b2abd15` | Test a palette image in a geographic system |
| `2bb0cf3` | Pass a source's "no data" value through `Held` |
| `d09f19f` | Name float images in the refusal of other pixels |
| `1586bee` | Document the reading of elevation files |
| `7cba3e6` | Say in docs/elevation.md that the test also ran on Linux on Arm |

Added

- One more kind of file in `crates/format-geotiff`: a classic TIFF whose
  first image is one band of 32-bit floats, stored in tiles with LZW and the
  floating-point predictor (predictor 3), in a geographic system that is
  named by its EPSG code, with the ellipsoid in its own keys, in degrees. A
  tile at the right or bottom edge holds a part of the image only.
  `read_window` gives 4 bytes a sample, row by row, in the machine's byte
  order. No sample is changed: all 32 bits are kept, those of a NaN too.
- The predictor's code, `crates/format-geotiff/src/predictor.rs`, written
  from Adobe Photoshop TIFF Technical Note 3. Nothing is ported for this
  milestone, so `THIRD-PARTY-NOTICES.md` does not change. There is no new
  dependency and no `unsafe` code.
- The "no data" value of tag 42113, as `RasterSource::no_data_value()`. The
  reader replaces no sample because of it. Text in the tag that is no number
  is refused.
- In `crates/core`: `DataType::Float32`, `ColorInterp::Gray`, and
  `RasterSource::no_data_value()`, which gives none unless a source says
  otherwise.
- `scripts/fetch-elevation.sh` and `scripts/compare-elevation.sh`, the test
  `crates/format-geotiff/tests/elevation.rs`, and a job in CI that runs both
  scripts. The four files are `USGS_1_n40w078.tif`, `USGS_1_n40w079.tif`,
  `USGS_1_n29w090.tif` and `USGS_1_n36w121.tif`, each held to its SHA-256.
  GDAL 3.13.3, from the pinned image with no network, writes each file's
  samples as raw 32-bit floats and its facts as text. The test reads each
  file whole, in bands of 700 rows, and in 273 windows, and compares each
  sample's 32 bits. It holds the size, the number of bands, the type, the
  block, the "no data" value, the EPSG code, the ellipsoid and the six
  numbers of the geotransform against GDAL's too. Without the variable
  `VIGEO_ELEVATION` the test says that no file was compared, and passes.
- In the program: `vigeo info` prints a band's "no data" value, and gives
  the corners of a file with a geographic system as longitude and latitude.
  `vigeo tile` refuses a file of 32-bit floats before any tile or file is
  made: "the file holds 32-bit float samples, and only charts are tiled".
- `docs/elevation.md`.

Changed

- `Crs::projection` in `crates/core` is an `Option<ProjectionParameters>`.
  None means longitude and latitude in degrees. The type of a public field
  changed, so code that builds or reads a `Crs` must change.
  `vigeo_proj::projection_for` gives an error for such a system.
- A first image that is a reduced copy of another (bit 0 of NewSubfileType)
  is refused, for every kind of file. Of the 179 chart files on the Mac, 134
  have no such tag, 2 have the value 0 and 43 the value 2, so none is
  refused.
- A palette image or a color image in a geographic system is read, where it
  was refused. `vigeo tile` refuses it, because it has no projection for it.
- Four refusals have other words. A model type that is neither projected nor
  geographic: "only projected and geographic rasters are read". Another
  sample format on 8-bit samples: "only unsigned integers and 32-bit
  floats". Other pixels: the message names 32-bit float images too.
  Predictor 3 on 8-bit samples: "predictor 3 is read only with 32-bit float
  samples", where it was "predictor 3 is not read".
- `Held` in `crates/warp` passes its source's "no data" value on.
  `ExpandPalette` and `Opaque` give other pixels than their source, and give
  none.
- No tile byte changed, and `vigeo info` prints every chart as before.

Found

- The four files are as the request says. Each is a classic little-endian
  TIFF with tiles of 512 by 512 samples, 64 tiles, none of them empty, and
  three overviews behind the first image. Three are 3,612 samples a side,
  and `USGS_1_n36w121.tif` is 3,604. Their keys give the ellipsoid, so no
  table of EPSG codes is needed. `USGS_1_n29w090.tif` has 12,404,923 "no
  data" samples of 13,046,544, which is 95.08 %. `USGS_1_n36w121.tif` has
  4. The other two have none. No file has a NaN, an infinity or a negative
  zero.
- On the Mac, no bit differs from GDAL's in any of the four files:
  52,128,448 samples read whole, and 1,092 windows with 188,157,956 samples.
  Every fact agrees. The whole script took 55 s. With one bit changed in
  GDAL's file, the test failed and named the sample.
- `gdalinfo` prints the geotransform with 15 significant digits, which do
  not give back the same numbers. A VRT has 17, so the script takes them
  from a VRT, and the test holds them bit for bit. GDAL prints the inverse
  flattening with 15 digits as well, and the test holds it at those digits:
  the reader has 298.2572221010042, and GDAL prints 298.257222101004.
- `vigeo info` on each of the four files: 12 of its 14 lines are
  `gdalinfo`'s, byte for byte. The other two give the coordinate system in
  viGeo's own layout, with GDAL's values.
- `vigeo info` prints the same bytes as `main`'s program for all 179 chart
  files on the Mac.
- The same test, built for Linux on Arm and run in GDAL's container on the
  Mac, passes on the four files, and so do the reader's own tests.
- GDAL's raw samples are the stored samples: a helper's decoder in Python,
  which shares no code with the reader, gave GDAL's bytes for all four
  files.
- A sample is 1 arc-second. A file of 3,612 samples a side covers one
  degree and 6 samples more on each side, and the file of 3,604 covers one
  degree and 2 more. Why that file differs is not known.
- Memory: in the test with tiles of 64 samples, a read allocates less than
  32,000 bytes, whatever the size of the window. With the tiles of the four
  files, a read holds one compressed tile and one decoded tile of
  1,048,576 bytes. That was not measured.
- All eight comparisons of the sample set with GDAL pass on the Mac, on the
  finished code, each with its 54 tests: the seven charts, and the
  Washington and New York sectionals merged. No snapshot and no picture
  changed.
- In wasm, under Bun: the library crates build for `wasm32-unknown-unknown`
  and the program for `wasm32-wasip1`. The reader's unit tests and the tests
  of `tests/reader.rs`, which read small float files of both byte orders
  with NaNs, infinities, both zeros and subnormals, pass as `wasm32-wasip1`.
  `vigeo info` from that build gives the same bytes as on the Mac for two of
  the files, and `vigeo tile` refuses an elevation file there too.
- The format check and the lints are clean. `cargo test --workspace
  --locked` has 328 tests passed and 34 ignored. With the ignored ones, in a
  release build, all 362 pass. The three tests of the elevation files say
  there that no file was compared, because that run does not set
  `VIGEO_ELEVATION`.
- A helper could not read Adobe's note through the web tool, and fetched it
  with `curl`: a PDF of 94,867 bytes, into the git-ignored scratch folder.
  That was a download without the owner's go. He was told, and said "Keep
  it".

Not checked

- Anything on GitHub. The new CI job has never run, and neither has the
  fetch script against the USGS or against a release file: the four files
  were downloaded before the script was written.
- x86-64, and the phones' targets, which were not built for this. Linux was
  run on Arm only, in a container on the Mac.
- The samples of the four files against GDAL in wasm, and Node or a browser
  with the new code.
- A big-endian machine. A big-endian file is read in a test.
- A file with an empty tile against GDAL. The reader gives an error when a
  read reaches one.
- A "no data" value near the limits of a 32-bit float, and other USGS
  products than those of 1 arc-second.
- The copies of the four files as release files of the repo. They are not
  uploaded, and the fetch script names them as its second source.

### M19 The IFR enroute low charts as one map

The milestone is not finished. It has two blocks. The first is the program:
`vigeo tile` merges charts whose full detail is at different zooms. It is
built on the Mac, and the owner accepted it on 2026-12-24: see the end of
"The first block" below. The second is the region of the 37 low charts, with
its overview file. It is built on the Mac too, on the owner's "Start block
2" of 2026-12-24, and he accepted it the same day, with the seams and the
gaps: see the end of "The second block" below. The milestone's "done when"
also asks for a set that holds the overview file, and no such set has been
made, because nothing of the milestone has run on GitHub. The owner chose
the milestone and accepted its plan on 2026-12-24, and said the same night
to build the first block ("Start block 1"), with M14 to M18 still open. It
is on the branch `claude/m19-ifr-low-one-map`, cut from
`claude/m18-ifr-low-charts` at `208924e`. Nothing is pushed, and nothing in
this entry has run on GitHub.

`main` is joined into the branch since 2026-12-24, by the merge `87cee1e`,
on the owner's word ("Yes, join main"), so that M16, M17, M18 and M19 can
land together, as one pull request. `main` on GitHub held three commits
that the branch lacked: the repair of the rule for a new edition, under the
ids that the rebase gave it, `ca4b818`, `0951d7c` and `46ca79d`. The branch
held the same three changes under their earlier ids, with the regions built
on top of them. So git found conflicts in four files, `ci.yml`,
`cycle-new.sh`, `cycle-new-test.sh` and `docs/chart-cycle.md`, and each is
resolved with the branch's file. That is right because `main`'s files are
those of `68351db`, with no difference, and `68351db` was in the branch. No
file changed with the join: its tree is the tree from before it. Every
check was run again on it, on the Mac: the format check and the lints are
clean, 366 tests pass and 400 with the ignored ones, the two tests of the
cycle's scripts pass, and `scripts/compare.sh` passes for all nine samples,
with no snapshot changed. The branch is 92 commits ahead of `main`. A
replay of those commits onto `main`, which is what "Rebase and merge" does
on GitHub, was tried on the Mac in a work tree that was removed again: it
stops with a conflict at the seventh commit. So a pull request from this
branch can be merged as a merge commit, and not by a rebase. That was
tried with git on the Mac, and not on GitHub.

The branch is on GitHub since 2026-12-24, in one pull request into `main`
for M16, M17, M18 and M19. The owner asked for it that day, with the app's
"Create PR", after the join. `main` is not changed by it, and the chart
cycle builds viGeo from `main`, so nothing that is published changes until
the pull request is merged. What the entries below say about work that is
not pushed was true before that push. They still hold for what has not run
on GitHub until CI's result on the pull request has been read.

`main` was joined into the branch a second time on 2026-12-24, by the
commit `5064d72`, after M20 had gone to `main` and GitHub showed the pull
request in conflict. Git found conflicts in four documents, and each keeps
both sides. Git merged the code by itself. Checked on the Mac on the joined
files: the format check and the lints are clean, 384 tests pass and 421
with the ignored ones, the two tests of the cycle's scripts pass,
`scripts/compare-elevation.sh` passes, and `scripts/compare.sh` passes for
all nine samples, with no snapshot changed. Those checks ended after the
merge. The pull request was merged that day at 17:38 UTC, with a merge
commit: `main` is at `891c1c0`, and every commit of M16 to M19 is there
under the id that this changelog names. On GitHub, 14 of the pull request's
15 checks had passed, and the iOS build was cancelled after 15 minutes
without a result. Since the merge
the chart cycle builds viGeo with the 125 charts and the two regions. Its
first run after the merge had not started when this was written, so the
cycle's workflow with 125 charts, its region jobs and a set with the
overview files are still not checked.

Added on 2026-12-24, after the merge. The pull request, number 5, is merged
since 17:38 UTC on 2026-12-24, as a merge commit, `891c1c0`, on the owner's
word ("Merge now"). So `main` holds M16, M17, M18 and M19, and every commit
of them is there under the id that these entries name. Before the merge,
`main` was joined into the branch once more (`5064d72`), because M20 had
gone to `main` first. That join had conflicts in four documents, and none
in code. CI passed on the pull request at `5064d72` with all 15 checks: the
nine comparisons with GDAL, the pair of two scales among them, the elevation
files, the tests, and the builds for Android, iOS, the browser and Arm
Linux. At `86d9e14`, which adds records only, 14
passed, and the iOS build did not run, for want of a macOS machine. The
chart cycle builds viGeo from `main`. Its first run on the schedule after
the merge makes a whole set of 125 charts and two overview files, and
publishes it by itself if every check passes. What that run gives is not in
this entry. M17 and M19 are finished only when a published set holds the
two overview files.

#### The first block

Three commits of the program, `d740c86`, `ff9c6d5` and `c6d0e4c`, then the
comparison with GDAL, `23d6928`, its documents, `77b5d74`, and the commit
that wrote this part.

What was built:

- **Two work buffers give their memory back.** Each chart had two buffers
  on each thread that grew to the largest window they ever held, and stayed
  so: the one that holds a window of the chart (`Held`), and the one that
  gives a full-color chart its alpha (`Opaque`). Each now takes a new buffer
  for each window, of that window's size. No tile byte changed.
- **`repeat_rgba8` in `vigeo-warp`.** It writes the part of a tile that lies
  under a tile one or more zooms further in, with each pixel repeated, 2 by
  2 for each zoom. Nothing is resampled, and it holds for any tile size.
  Halved again with `average_half_rgba8`, the result is the tile it came
  from.
- **`vigeo tile` merges charts of different zooms.** It refused them. Now
  they are joined at the finest of their zooms. A coarser chart is
  reprojected and cropped at its own zoom, as it would be alone, and each
  of its pixels is repeated. The charts are laid over one another in the
  order given, with nothing mixed, and the zooms below are averaged from
  that. No tile of repeated pixels is written: `--max-zoom` must be given,
  no higher than the lowest of the charts' zooms. Without it, or with a
  higher one, the run is refused before any tile is made, with a message
  that says what to give. This changes the decision of M11 that such charts
  are refused, as the owner accepted with the plan.
- **A block of tiles is made at the finest zoom of the charts that reach
  it.** Where only a coarser chart lies, the block is made at that chart's
  own zoom, and nothing is repeated there. Four equal pixels average back to
  the pixel, so the tiles below are the same either way. A run of charts of
  one zoom has the blocks it had, writes the same bytes and prints the same
  lines.
- **The comparison with GDAL for a pair of two zooms.**
  `scripts/compare.sh washington+baltimore-washington-tac` merges the
  Washington sectional, whose full detail is zoom 11, with the
  Baltimore-Washington terminal area chart, whose full detail is zoom 12,
  on top, up to zoom 11. `scripts/gdal-tiles.sh` takes `zoom=<number>` for
  a chart whose own zoom is lower than the highest: GDAL makes and crops
  that chart at its own zoom, repeats each pixel onto the finer grid, lays
  the charts over one another and cuts tiles down from zoom 12. GDAL's
  tiles of zoom 12 are kept beside the others, in `gdal-above/`. The pair
  is the ninth sample of the tests and a ninth comparison job in CI's file.
  No chart was added to the sample set.
- **The checks of the merging hold for charts of two zooms.** The test
  works out the merged map at zoom 12 from each chart's own tile file, with
  code of its own that repeats and lays over. viGeo's tiles of zoom 11 must
  be that map halved. GDAL's tiles of zoom 12 must be that map, pixel for
  pixel. The checks of the two sectionals merged are what they were, with
  the same numbers.
- **The documents.** [docs/neighbors.md](docs/neighbors.md) has the rule for
  charts of different scales. [docs/comparison.md](docs/comparison.md) has
  how GDAL is set up for them, the checks and the numbers. The README, the
  program's README and its help text no longer say that such charts are
  refused.

The verify item, settled before the comparison was built. GDAL 3.13.3, the
build for Arm, repeats pixels exactly when `gdal raster reproject` takes a
raster to the same box at twice the size with nearest neighbor: of
1,761,607,680 pixels of the Washington raster none differs from the pixel
it lies in. Six other ways gave the same. With bilinear resampling, as a
control, 411,473,964 differ. Four times as fine was tried on a window of
4,096 by 4,096 pixels only, and none of 268,435,456 differs.

Claude's choices, which the owner has not reviewed:

- The branch's name.
- The memory rule is "a new buffer for each window". It has no number in
  it. Three other rules were measured and held more. The buffer that
  expands a palette (`ExpandPalette`) has the same habit at one byte a
  pixel, and is left as it is.
- `repeat_rgba8` is a public function of `vigeo-warp`, beside
  `average_half_rgba8` and `lay_over_rgba8`.
- The words of the refusal: "`<chart>` has its full detail at zoom 11 and
  `<chart>` at zoom 12: rasters of different scales are merged only up to
  zoom 11, so --max-zoom 11 or lower is to be given". And the line about
  what is to do, which names the zooms for such a run: "zooms 11 to 12,
  ... tiles of 512 pixels to try".
- A thread keeps one tile of pixels for each coarser chart that it has
  open, 1 MB with tiles of 512 pixels, so that the chart's tile is made
  once for the tiles under it.
- A chart that reaches less than a thousandth of a tile into a block has
  no tile there by the rule that lists a chart's tiles. Where such a chart
  is finer than the block's tiles, it is passed over in that block. That
  agrees with the rule that a merged map is each chart's own tiles laid
  over one another.
- In the comparison: zoom 11 of the pair is held as any highest zoom is,
  so no pixel may differ, though it is averaged once from zoom 12. The
  thresholds are those of the two sectionals merged, number for number,
  and none was changed or read anew. The form of `zoom=<number>`, the
  folder `gdal-above/`, the two new tests, the boxes along the seam and
  beyond it, and the snapshot's name and heading. No picture of the pair
  is kept in the docs.
- Outside the files that were named beforehand: in `vigeo-warp` the two
  buffers (`held.rs`, `opaque.rs`), the new `repeat.rs`, `lib.rs` and the
  crate's README. In the tests `common/mod.rs` and the new snapshot file.
  And one sentence of `docs/regions.md`. `pyramid.rs` was named and did not
  change.

What was checked, on the Mac, on 2026-12-24:

- The format check, the lints and all tests, on the finished tree: 360
  passed and 34 were ignored. With the ignored ones, which need the real
  chart, 394 passed. Nineteen of the 360 are new: of the two buffers, of
  `repeat_rgba8`, of the blocks, and of merges of two and of three scales in
  each order, with tiles of 512 and of 63 pixels, held against a map that
  the test works out from each chart tiled alone. Two of the ignored ones
  are new: GDAL's tiles of the joined zoom, as they are and held one pixel
  east.
- `scripts/compare.sh` for all nine samples, one after the other: each
  passed, with 56 tests. No snapshot and no picture of the eight earlier
  samples changed. The runs held 159.1 to 196.0 MB.
- The pair, in that run. Structure: 1,827 tiles on both sides, zooms 5 to
  11. Pixels: at zoom 11 none of 345,243,648 differs from GDAL's. Below it
  638,521 differ, in 129 tiles, each higher than GDAL's by 1 at zoom 10 and
  by at most 2 from zoom 9 down, which is what the Washington sectional
  alone shows. Merging: none of the 345,243,648 pixels of zoom 11 is
  anything but the charts' own tiles joined at zoom 12 and halved, and laid
  over the other way 34,653,562 would differ. The joined zoom: GDAL has the
  same 5,039 tiles of zoom 12, and none of 1,320,943,616 pixels differs.
  Held one pixel east, 146,467,499 differ. 108 tiles of zoom 12 show both
  charts, and none differs from GDAL's. GDAL's zoom 11 is viGeo's average
  of GDAL's zoom 12 in all 1,317 tiles. Memory: 177.4 MB on 8 threads. The
  256 set regroups into the default one with no pixel different.
- A control by hand, once, by the helper: GDAL's side of the pair made the
  wrong way, with the sectional sampled straight onto the grid of zoom 12
  in place of being repeated. Three checks failed: 45,776,445 pixels of
  zoom 11 differed, 94,308,661 of zoom 12, and all 108 tiles along the
  seam.
- The two sectionals merged, after the checks of the merging were written
  anew: the same numbers as before, with 0 of 749,469,696 pixels, 8,976,581
  the other way, and 34 tiles along the seam. GDAL's tiles for it and for
  the Washington sectional are the same bytes as before the scripts changed.
- The pair from the program as built: 1,827 tiles in a file of 172,143,549
  bytes. The same bytes on 1 thread and on 8, as a folder and as a file,
  and from the program built for the browser, run under Bun. Against the
  sectional tiled alone up to zoom 11, 1,540 tiles are the same bytes and
  287 differ, and those 287 are the tiles that hold a tile of the terminal
  area chart.
- Charts of one zoom, by the program as built against a build of `208924e`:
  the Washington sectional, the terminal area chart, the two sectionals
  merged, the same with tiles of 256 pixels on 3 threads, the Western
  Aleutian Islands East chart, and the terminal area chart with
  `--max-zoom 10`. Each wrote the same bytes and printed the same lines,
  but for the seconds and the memory.
- The 37 low charts of edition 7, which have their full detail at zooms 10,
  11 and 12, merged up to zoom 10 into a folder, in the plan's draft order:
  15,419 tiles. Each is the same bytes as the tile of the merged map that
  the plan's scratch program made another way, from the charts' own tile
  files. The run held 218.3 MB at most on 8 threads, and took 236 s on a
  busy Mac.
- Memory, before and after the buffers' change, two runs each on 8 threads.
  The 29 low charts of zoom 11 merged up to zoom 7: 297.7 and 297.9 MB
  before, 203.7 and 203.9 MB after. The Washington sectional: 186.9 and
  188.3 MB before, 179.3 and 175.6 MB after. L-34: 193.8 and 198.7 MB
  before, 153.6 and 156.8 MB after. The same bytes each time.

- A helper built each part, on Sonnet, and Claude read each whole change
  and ran the checks again. Claude wrote the stricter reading of zoom 11
  into the test and the documents itself.

What was not checked:

- Anything on GitHub. The ninth comparison job has never run, and GDAL's
  build for x86-64, which CI runs, has not made the pair.
- A pair of charts two zooms apart against GDAL, a pair with an IFR chart
  against GDAL, and the pair in the other order.
- The scripts on Linux and with a newer bash.
- `scripts/compare.sh` with `VIGEO_EDITION`, after the change. It runs the
  same commands for one chart, by a reading of the script.
- The merge of the 37 charts on one thread, and any time on a quiet Mac.
- A merge of charts with a palette of different zooms, in memory: the 37
  are in full color. The pair, which has palettes, held 182.2 MB at most.
- The program for the phones' targets.

Found, and left as it is:

- The rule that lists a chart's tiles passes over a tile that the chart
  reaches into by less than a thousandth of the tile. The rule that draws
  does not. So in a merge of charts of one zoom, a chart that reaches into
  a tile by between 0.5 and 0.512 of a pixel could draw one line of pixels
  there that it does not have when tiled alone, if another chart has that
  tile. That is so since M11. No run has shown it, and the check of the
  merging would fail on it.
- The README, under "Compared with GDAL", and docs/comparison.md say that
  CI has not run on the present form of the tiles. It has, since M15 was
  merged.

The owner accepted the first block on 2026-12-24. He had the report of what
was built, what was checked and what was not, Claude's choices, and what
was found and left as it is. To "Do you accept block 1 of M19 as built?" he
answered: "Yes, accepted". By Claude's reading that holds for the choices
above too, which this part calls not reviewed. He said nothing on the two
things that were found and left as they are, and they stay so. He accepted
the block, and nothing else: the second block needs his go. This paragraph
and the record are one commit more on the branch.

#### The second block

The region of the 37 IFR enroute low charts. Four commits: the region in
the chart list, `cf71bfa`, the cycle's test with two regions, `be99847`, the
check of a region for charts of different zooms, `29f0e28`, and the
documents, `b2fe2af`. Then the commit that wrote this part.

What was built:

- **The region `lower-48-enroute-low`** in the chart list: the 37 low
  charts in one order, the bottom chart first, with `overview 7`. The chart
  printed at the larger scale lies on top, and among charts of one scale the
  chart with the higher number. Each chart's scale was worked out from its
  own file of edition 7: 23, 16, 14, 12, 10, 8 and 7 nautical miles to the
  inch. `vigeo regions` prints two regions. Tests hold the order to the
  rule, and hold that the region has every low chart and no other chart.
- **The check of a region takes charts of different zooms.**
  `crates/cli/tests/region.rs` asked that all the charts' files end at one
  zoom. It now joins the charts at the finest of their zooms, with the
  pixels of a coarser chart repeated by code of its own, lays them over one
  another and averages down, as the program does. Each chart's pixels must
  be opaque or see-through at its own full detail. At the seams a chart past
  its last zoom is drawn from its last tile enlarged, as a reader shows it,
  and the zooms run up to the one below the joined zoom: 8 to 11 for this
  region. The share that a pixel at a seam may be see-through is 30 % for
  this region, by the owner's decision 5, and 5 % for any other. For the
  region `lower-48` the check prints the numbers it printed before.
- **The cycle.** Its scripts took any number of regions already, and none
  of them changed. `scripts/cycle-new-test.sh` got three cases with two
  regions, and the workflow a comment with the second region's sizes.
- **The documents.** `docs/regions.md` has a section on the low charts: the
  three zooms of full detail, the order, the seams, the gaps, and what a
  reader must do. `docs/chart-cycle.md` has the dry run, under "A second
  region". The README names both regions. The brief did not change: its
  entry for M19 has the plan's text.

What was checked, on the Mac:

- The format check and the lints are clean. `cargo test --workspace
  --locked`: 366 passed, 34 ignored. With the ignored tests, in release
  mode: 400 passed.
- `scripts/compare.sh` for all nine samples, on the tree with every change
  of the block's code: each passed, with 56 tests, and no snapshot changed.
- **The overview by the program.** `vigeo tile` with the 37 charts of
  edition 7 in the region's order and `--max-zoom 7` wrote 317 tiles, zooms
  2 to 7, 41.0 MB, in 119.1 seconds on 8 threads, and held 212.7 MB, inside
  the budget of 256 MB. On one thread it wrote the same file, byte for byte,
  in 1,133.7 seconds, and held 57.8 MB. The 317 tiles are the same bytes as
  the merged map that a scratch program made another way for the plan.
- **The check, for both regions.** For the low charts it passed: 39,018
  tiles of the charts at their full detail, every pixel opaque or
  see-through. All 83,099,648 pixels of the overview's 317 tiles are the
  charts' own tiles laid over one another and averaged. At zooms 8 to 11,
  79,577 of 15,468,866,752 pixels are see-through where the merged map is
  opaque, the most by 27.1 %. For the sectionals it passed with the numbers
  that `docs/regions.md` had: 326 tiles, 53,739 tiles at zoom 11, and 2
  pixels at the seams, by 1.6 % at most.
- **Trials that must fail**, and do. A helper's: an overview made with L-21
  on top, a folder with one chart's file under another's name, a folder
  with a file missing, and the region held to 5 %, where 75,331 pixels
  fail. Claude's own, on the check itself: its repeating made to take the
  wrong part of a tile, and a chart past its last zoom not drawn at the
  seams.
- **The cycle's dry run**, in a scratch tree with a guard in front of
  `curl`, `wget` and `gh`, which was not called: the lookup's region list,
  `cycle-region.sh lower-48-enroute-low` in both its parts, the manifest
  of the 37 charts with the region, a manifest with both regions, and
  `cycle-new.sh` on it. The tiler held 220.4 MB there. `cycle-new-test.sh`
  makes 33 checks, where it made 27. Two broken copies of `cycle-new.sh`,
  one that reads only the first region of the lookup and one that reads
  only the first region of the manifest, pass the test as it was and fail
  it as it is. `docs/chart-cycle.md` says what was real in the dry run and
  what was made up.
- **A map page** that reads the parts as a reader would, with MapLibre GL
  JS 5.24.1 and pmtiles 4.5.0, in the app's browser pane. Charts are drawn
  enlarged past their last zoom, in the right place: at four views with an
  enlarged chart the page's picture is the tiles laid over one another by a
  program, pixel for pixel. That settles what the plan did not know of a
  map library.
- **Pictures**: thirteen places on seams, each pair of charts of one scale
  that overlaps by 100 km² or more drawn both ways, and every gap.
- A helper on Sonnet built each part: the check, the cycle's part, the map
  page with the seam pictures, and the gaps page. Claude read each whole
  change, ran the checks again, looked at the three pages in the browser
  pane, and made the gaps page again with the helper's one command.

Found:

- **A reader must draw the low charts with exact pixels.** With the map
  library's own setting, which smooths, a see-through line appears above
  full detail where two frames meet edge to edge: up to 3,316 pixels of one
  view. With `raster-resampling` set to `nearest` there is none.
  `docs/regions.md` says so.
- **A missing tile leaves the map "loading".** pmtiles 4.5.0 answers a tile
  that a file does not have with no data, and MapLibre GL JS 5.24.1 then
  never counts the map as loaded, though it draws it. A protocol that
  answers with an empty tile puts that right, and `docs/regions.md` has it.
  The same is to be expected for the sectionals' files, and was not tried
  on them. The public page of `scripts/page.sh` uses the same two versions,
  and was not looked at for it.
- **The gaps, counted on the tiles**: 16, of 510.4 km² in all, where the
  plan worked out 510.7 km² from the boundaries. The one that shows is a
  strip about 600 m wide for 557 km between L-29 and L-30. The thin gaps
  are up to 35 m wider on the tiles than the plan said. One small gap, of
  260 pixels at zoom 12 between L-7 and L-9, is not in the plan's list.
- **The seams' check covers zoom 11 for this region**, where the plan
  spoke of zooms 8 to 10. Zoom 11 has no pixel that is more than 5 %
  see-through.
- **L-7 lies over L-4**, by the number rule, and L-4 is the one chart with
  its full detail at zoom 12. Both are printed at 7 nautical miles to the
  inch. The pair is on the review page, drawn both ways.
- **Two pairs of one scale cannot be turned to any effect**: L-25 with L-35
  and L-34 with L-35. L-36 covers all of each overlap.

These are Claude's choices, and the owner has not reviewed them yet:

- The share for a region stands in the test, in a table by the region's
  name, and not in the chart list or the manifest.
- The check was changed for every region, not for this one only, and it
  walks down to the joined zoom everywhere.
- The seams are checked at every zoom between the overview's top zoom and
  the joined zoom, with a chart past its last zoom drawn enlarged.
- The description that the cycle writes into the overview file, and the
  release's notes, have the words they had for the sectionals.
- No field was added to a region's entry in the manifest. A reader finds
  each chart's last zoom in the chart's own entry.
- On the review pages: the map starts with exact pixels, a magenta ground
  shows what is see-through, pieces of a gap that lie close together count
  as one gap, and pairs that overlap by less than 100 km² have no picture.
- The advice to a reader in `docs/regions.md`: exact pixels, and an empty
  tile for a missing one.

What was not checked:

- Anything on GitHub: the two region jobs, their time and disk, the
  publishing job with two overview files and 125 charts, and the scripts on
  Linux and with a newer bash.
- `scripts/cycle-chart.sh` and the fetch of `scripts/cycle-region.sh`: they
  fetch a chart. The charts' entries of the dry run were written by the last
  step of `cycle-chart.sh`, run by itself on saved logs, and the date of the
  edition after the next was made up.
- A pixel of a coarser chart that is half see-through at its full detail,
  and a tile missing from a chart's file, as trials of the check for this
  region.
- Any map library but MapLibre GL JS, any browser but the app's pane, and
  any phone. The counts for smooth and exact pixels are from a few places.
  Speed and the graphics card's memory were not measured.
- The pictures of gaps 6, 7, 8, 9 and 12 were not looked at one by one.
  The nine names on the ground of gap 1 were read by eye. Whether the other
  cut would close a gap is the plan's figure, and was not measured again.
- Any time on a quiet Mac. Other work kept it busy, with load averages
  from 20 to 190.
- The block's code on the phones' targets and in the browser's build.

The block waits for the owner's review of the seams and the gaps, on three
pages on the Mac that stay out of the repo, in
`.scratch/m19/block2/review/site/`: `index.html`, the map, `seams.html` and
`gaps.html`. The entry `m19-review` of `.claude/launch.json` serves them,
on port 8743. They read the tile files in `out/m19/block2/` and in
`out/enr-edition-7/`, which are to be kept until he has reviewed.

The owner accepted the block on 2026-12-24, at about 10:45 US Eastern time.
He had the report of the block: the three pages, what was built, what was
checked and what was not, the two findings for a reader of the tiles, and
Claude's choices. To "Do you accept block 2 of M19, with the seams and the
gaps as the three pages show them?" he answered "Yes, accepted". So the
order of the 37 charts, the seams and the 16 gaps are accepted as the pages
show them. He accepted the block, and nothing else: each push is asked for
apart. What this part says above about choices that he has not reviewed,
and about a block that waits for his review, was true before that answer.
This paragraph and the record are one commit more on the branch.

### M18 The IFR enroute low charts of the lower 48

The milestone is built on the Mac and is not finished. Its "done when" has
two parts. Every low chart passes the comparison with GDAL, within the
memory budget: that is met on the Mac, from the files of edition 7, for the
36 new charts, and L-34 passes as a chart of the sample set. A run of the
cycle on the schedule publishes a set that holds them all: that needs a
push and a run of the cycle, and each waits for the owner's go. The owner
chose the milestone and accepted its plan on 2026-12-23, and said the same
evening to start, with M14 to M17 still open. He accepted the four groups
on 2026-12-24. What is built is committed on two branches. The charts'
branch is not pushed. The repair's branch is on GitHub since 2026-12-24,
as pull request 3, which is the first of this entry to run there.

#### The rule for a new edition

Three commits, `00dcd9a`, `b6ee98d` and `68351db`, on the branch
`claude/cycle-new-edition-rule`, cut from `main` as it is on GitHub, at
`b6db18f`, so that the repair can be pushed apart from M16, M17 and M18. It
is merged into M18's branch (`192233e`), where the rule also knows the
regions and its test has cases with one (`1cf00e3`).

Added on 2026-12-24. The owner said to push it ("Yes, push it"). The three
commits are on GitHub since 05:31 UTC that day, on the branch
`claude/cycle-new-edition-rule`, in pull request 3 into `main`. `main`
stays at `b6db18f` until the merge, which is the owner's. CI started on
the pull request, with 13 checks, and had not finished when this was
written. The rest of M18 is not pushed.

Added on 2026-12-24, later. CI passed on the pull request with all 13
checks, and the new test passed in its first job, on GitHub's machine.
The owner merged pull request 3 himself, at 05:49 UTC, with "Rebase and
merge". `main` holds the repair since then, at `46ca79d`, with the
branch's files under new ids:

| On the branch | On `main` | Commit |
|---|---|---|
| `00dcd9a` | `ca4b818` | Hold a chart whose edition number went up while its date stayed |
| `b6ee98d` | `0951d7c` | Show a lookup between two editions on the run's page, and fail with the script |
| `68351db` | `46ca79d` | Describe the rule for a chart between two editions |

M18's branch still holds the three under the branch's ids, by the merge
`192233e`. The cycle's own step with the warning has not run on GitHub
yet.

What made it needed. Between 23:06 UTC on 2026-12-23 and 02:38 UTC on
2026-12-24 the FAA's lookup service raised the edition numbers of the 54
sectionals from 99 to 100, and left their date, 10/29/2026, and their
files as they were. The cycle counted a chart as new when its name, its
edition's number and its edition's date were not together in the published
manifest. So the run on the schedule at 02:37 UTC took the 54 for new, and
published the set `charts-2026-10-29-6` from the files that
`charts-2026-10-29-5` was made from. The owner was asked whether to cancel
that run, and said "Let it publish". That set is the first in the form of
M15, with tiles of 512 pixels. Its manifest gives the 54 sectionals the
number 100, which is the FAA's own answer.

What was built:

- **A chart is between two editions** when the set published last has it
  with the same date and a smaller number. `scripts/cycle-new.sh` names
  each such chart, and ends with `new=false`. A number that went down with
  the same date is new, as before.
- **While any chart is between two editions, nothing is new**, also not a
  chart or a region that is new for another reason. That is Claude's
  addition to what the owner accepted.
- **The workflow's step shows a warning on the run's page**, and it sets
  `pipefail`. Without it the pipe to `tee` hid a failure of the script, so
  that a run with a manifest that is not JSON ended as if nothing were
  new. That fault is older than the repair.
- **`scripts/cycle-new-test.sh`** holds the rule against saved answers and
  asks nobody. CI's first job runs it.
- **[docs/chart-cycle.md](docs/chart-cycle.md)** has the rule, under
  "Between two editions".

What was checked, on the Mac: the test passes, with 17 checks on the
repair's branch and 27 on M18's. Against the script as it was, the two
cases of that night fail. On the manifests of the two published sets, with
the newer one standing for what the FAA gave that night, the rule as it
was names 54 charts as new, as that run did, and the rule as it is names
the 54 as between two editions. The step's own text ran with a stand-in
for `gh`, in seven cases.

Found, and left as it is: a run by hand that asks to publish still
publishes while a chart is between two editions. If the FAA's lookup went
back to edition 99 of 10/29/2026, a run on the schedule would publish the
same files once more. If the FAA left a chart between two editions, no run
on the schedule would publish until its date changed, and only the warning
would tell.

#### The charts

Seven commits, `a50df02` to `1368042`, on the branch
`claude/m18-ifr-low-charts`, cut from `claude/m17-lower-48-in-parts` at
`67aaa19`. The commit that wrote this entry follows them.

What was built:

- **The chart list has 125 charts, where it had 89.** The 36 new ones are
  every IFR enroute low chart of the United States but L-34, which was in
  the list. The FAA's 35 zip files for them hold 36 charts: L-6 comes as
  two, North and South, with the names `enr-l06n` and `enr-l06s`. Each
  chart has a `served` line, a `sheet` line, a `body` polygon and places
  that must be gone or must be there. None has a cut-out. They are
  measured on the files of edition 7, dated 12/24/2026.
- **A body is the chart's black frame**, cut down the middle of the line,
  by the rule of L-34. [docs/cropping.md](docs/cropping.md) has how a
  frame is measured and checked, under "The IFR enroute low charts", with
  a table of all 36.
- **The comparison's test tells a turned sheet from one across the 180°
  meridian** (`a50df02`). Its own rule was that the sheet's west corners lie
  east of its east corners. L-2 lies turned by 80 degrees in its file, so
  the test took it for a chart that crosses, and failed. The program and
  the scripts decide from the raster's box, and were right. The test's
  rule is now that the corners' longitudes lie more than 180 degrees
  apart. No threshold changed. Claude made this change itself, and told
  the owner of it with the groups.
- **The test of the chart list has a table of the low charts**: each
  one's corners, sheet size, zip file and short name.

| Group | Charts | Commit |
|---|---|---|
| 1 | L-1 to L-9, with L-6 North and South | `446baf6` |
| 2 | L-10 to L-18 | `a962292` |
| 3 | L-19 to L-27 | `34a865a` |
| 4 | L-28 to L-36, without L-34 | `8cac5e4` |

What the sheets showed. These are Claude's findings and choices. The owner
accepted the four groups with them on 2026-12-24, as told below.
[docs/cropping.md](docs/cropping.md) has each with its numbers:

- Every file is of the kind that L-34 is: full color, in tiles of 400
  pixels, in one projection. The charts are printed at seven scales, from
  7 to 23 nautical miles to the inch. Seventeen lie turned in their
  files, by 3 to 90 degrees.
- All 36 frames are rectangles in the file. No frame steps in around an
  inset, as L-34's does, and nothing inside a frame is an inset or a
  panel. So no sheet went to the owner before it was measured.
- Boxed notes and the boxes of radio aids are printed inside the frames.
  A search found 139 boxes, and each was looked at. They stay, as chart.
  That is Claude's reading of the rule, which cuts out an inset or a
  panel.
- On eleven sides of six charts the frame's line is 10 to 14 pixels wide,
  where the others are 9. The frame's outer size is that of a frame with
  lines of 9 pixels, so the extra black is on the inner side. The cut
  runs down the middle of the whole black band. That is Claude's choice.
- L-23's sheet prints the Wilmington-Bimini inset left of the body,
  outside the frame. It is left out with the rest of the sheet outside
  the frame, and its own file in the zip file is not tiled, by the plan.
  So that map is in no tile file.
- Names of points are printed just outside the frames, most of them
  beside a place where a route meets the frame: on 33 of the 36 charts,
  by a count of blue print. The cut leaves them out, as it leaves out the
  part of a label that hangs over a sectional's border line.
- On six sides black print lies against the frame's line over 100 pixels
  or more: a line of the chart that runs into the frame, or the line
  under a frequency that is printed outside it. The cut runs straight on.

What was checked, on the Mac:

- For each of the 36 charts, `VIGEO_EDITION=enr-edition-7
  scripts/compare.sh <chart>`: every check passed, and no pixel differs
  from GDAL's at full detail, which is zoom 10 for seven charts, zoom 11
  for twenty-eight and zoom 12 for L-4. No pixel is a tie. The positions
  lie within 1.5e-10 of a chart pixel of GDAL's. The most memory of a
  run was 209.1 MB, for L-3, of the budget of 256. The 36 tile files are
  778,231,973 bytes together.
- The format check and all tests on each commit, and the lints on the
  last one of charts. On that one 341 tests passed.
- `scripts/compare.sh` for two charts of the sample set, with the
  corrected test: the
  Western Aleutian Islands East chart, which does cross the meridian,
  and L-34. Both passed every check, and neither snapshot changed.
- Each frame, with a program that shares no code with the measuring:
  every pixel along each side of the body as the program applies it, at
  two readings of what is dark. On the worst side, L-9's east side, 95.6
  percent of the places lie within three quarters of a pixel of the
  line's middle. The program's own projection math was held against GDAL
  at every corner of every body.
- The measuring itself, on L-34's file of edition 6: its accepted body
  lies within 0.558 of a pixel of the measured lines.
- `scripts/cycle-look.sh` with 125 charts, on 2026-12-24 at 04:14 UTC. It
  asks the FAA's lookup service only. It got an edition for each chart,
  and the address of the one zip file for both charts of L-6.
- L-2's tile file on a map, in the viewer.
- The review pages, in the browser pane: the four group pages, the page
  of notes, and the pages of L-9, L-14, L-20 and L-25.

Added on 2026-12-24. The owner had the report of the four groups, with the
review pages and with Claude's choices: L-6 as two charts, the names of
points outside the frames left out, L-23's inset in no tile file, the cut
down the middle of the whole band on the wider lines, the boxed notes and
the boxes of radio aids kept, and the corrected rule of the comparison's
test. He was asked: "Do you accept the four groups of IFR enroute low
charts as the pages show them?" He answered: "Yes, accepted". The four
groups are accepted, with what they added to how a sheet is measured.

Added on 2026-12-24, later. L-34's sheet of edition 7, which the plan has
measured again if it differs. The owner allowed the download of its zip
file ("Yes, download it"), 19.1 MB, and it came whole, with the size that
the server's headers gave. The sheet is the one that L-34's boundary was
measured on: 24,000 by 8,000 pixels, with the same georeferencing as the
file of edition 6, number for number. The frame's black line lies where it
lay: on each of the seven sides of the accepted body, 97.8 percent or more
of the places lie within three quarters of a pixel of the line's middle on
edition 7, and 93.0 percent or more on edition 6. The search for boxes
gives the same list on both files, with no box, and the two sheets look
the same side by side. So L-34 keeps its boundary and was not measured
again. `VIGEO_EDITION=enr-edition-7 scripts/compare.sh enr-l34` passed
every check: no pixel differs from GDAL's at zoom 11, no pixel is a tie,
the positions lie within 1.4e-10 of a chart pixel of GDAL's, and the run
held 189.2 MB. With it, all 37 IFR enroute low charts are compared with
GDAL on edition 7.

What was not checked:

- Any of it on GitHub's machines. CI has not run on the branch.
- `scripts/cycle-chart.sh` for a new chart, which fetches, and the cycle's
  workflow with 125 charts.
- Any edition but the seventh, which takes effect on 12/24/2026. Of the
  low charts, only L-34's boundary was held against two editions, the
  sixth and the seventh.
- The review pages are in `.scratch/`, out of the repo.

Still to come in M18, each with the owner's go: the merge of the repair's
pull request, the push of each group, which puts its charts into the
cycle, and a version on crates.io. None of M18's charts is pushed before
M16 and M17 are on `main`.

### M17 The lower 48 states as one map, in parts

The milestone is not finished. It has two blocks, and both are built on the
Mac. The first is the kind of each chart, and the days on which its edition
takes effect and expires, in the cycle's manifest. The owner accepted it on
2026-12-23. The second is the overview file and the charts' order. The
owner accepted it the same day, after his review of the seams: see "The
second block" below. The owner said on 2026-12-23 to build each block, with
M14, M15 and M16 still open. Both are on the branch
`claude/m17-lower-48-in-parts`, cut from `claude/m16-terminal-area-charts`
at `ddb5c32`. Nothing is pushed, and nothing in this entry has run on
GitHub. No set with what M17 adds has been made or published.

#### The first block

Four commits, `522c572` to `6e3107a`, and the commit that wrote this part.

What was built:

- **Three new fields for each chart in the manifest.** `kind` is
  `sectional`, `terminal-area` or `enroute-low`. `effectiveDate` is the
  edition's date and `expiryDate` the date of the next edition, both
  written as `2026-12-24`. No field that the manifest had before is renamed,
  removed or changed.
- **The chart list knows each chart's kind.** `Served::kind` in
  `vigeo-faa-charts` reads it from the folder at the start of the chart's
  `served` line: `vfr/sectional/`, `vfr/tac/`, or `enroute/` with
  `seriesType=low`. `Served::next_lookup_address` is the address that asks
  the FAA's lookup service for the next edition. No entry of `charts.txt`
  changed.
- **`vigeo charts` prints six parts for a chart, where it printed four.**
  The kind is the fifth, and the address for the next edition the sixth.
  The first four are as they were.
- **The lookup asks the FAA twice for each chart.** The second question is
  for the next edition, of which only the date is used. An answer for it may
  have the status 200 or 404. The date is that of the entry with an address
  of the chart's zip file, or else that of an answer with one entry and no
  address. It must be later than the date of the edition in effect. A chart
  with no such date fails the run, as the owner decided.
- **`scripts/cycle-chart.sh` and `scripts/cycle-manifest.sh` carry the
  three fields.** The first copies them into the chart's entry, and stops
  before it fetches anything if `editions.json` has none. The second holds
  each entry's three fields against `editions.json`, and writes no manifest
  if an entry has others or none.
- **[docs/chart-cycle.md](docs/chart-cycle.md)** tells of the fields, and
  has a new section, "Copying a set to another host": how a reader finds the
  newest set, copies every file of it, and checks each tile file with the
  manifest's checksums. It is text only. viGeo uploads to no host, by the
  owner's decision of 2026-12-23.

Claude's choices, which the owner has not reviewed:

- A `served` line of no known kind is still read by `parse`. Only the
  built-in list is held to the three kinds, by a test, and `vigeo charts`
  fails for a served chart of no kind.
- An enroute chart counts as `enroute-low` only if its lookup has
  `seriesType=low`.
- `vigeo charts` gives the address for the next edition, so that the form
  of the FAA's addresses stays in `vigeo-faa-charts`.
- The rule for the next edition's date takes only the forms of answer that
  the FAA gave on 2026-12-23. The date must be later than the date of the
  edition in effect: an answer that names the edition in effect as the next
  one fails the run.
- `scripts/cycle-look.sh --entry` takes the chart's kind where it took the
  lookup address, and the kind tells whether an address may be built. The
  rule for the edition in effect is as it was.
- The manifest script holds the three fields against `editions.json`, so
  that no manifest is written from an entry of an earlier form.
- The release's notes, the texts in a tile file and the cycle's workflow did
  not change.
- Outside the files that were named beforehand: `README.md`, the READMEs of
  `vigeo` and `vigeo-faa-charts`, the program's help text and its test of
  `charts`, and the comment at the top of `charts.txt`. Each said what
  `vigeo charts` prints, or what a `served` line means.

What was checked, on the Mac, on 2026-12-23:

- The format check, the lints and all tests: 316 passed and 31 were ignored.
  Five of them are new, and each of the three kinds is in them.
- The Washington sectional, tiled by the program as built before the change
  and after it: the same file, with the README's SHA-256.
- `scripts/cycle-look-test.sh`, which asks nobody: 33 checks on saved
  answers, one of them an answer without a date. Broken in nine ways, one at
  a time, on a copy, the lookup failed the test each time.
- The lookup itself, at 22:38 UTC: an entry for each of the 89 charts, each
  with a kind, and with `expiryDate` `2026-12-24`. With the three fields
  taken away, its result was the one from before the change.
- A manifest made from the 56 entries that an earlier run had left on the
  Mac, each with the three fields: with the three fields taken away, its
  charts were those of the manifest of that earlier run. An entry without
  the fields, or with others, made the manifest script fail.
- The last command of `scripts/cycle-chart.sh`, which writes the entry, run
  by itself on the values of each of those 56 entries.
- A helper built each part, and Claude read each change and ran each check
  again.

What the FAA answered. On 2026-12-23, at 22:29 UTC, its lookup service gave
the date of the next edition, 12/24/2026, for all 89 charts. For ten
terminal area charts it answered with the status 404 and no address, and
with the date. The edition of 12/24/2026 was not in effect yet.

What was not checked:

- What the FAA answers for the next edition once the edition of 12/24/2026
  is in effect, and whether it then gives a date for every chart. If it
  gives none, each run on the schedule fails until it does.
- `scripts/cycle-chart.sh` as a whole: it fetches a chart, and was not run.
- Any of it on GitHub's machines, on Linux, or with a newer bash. No run of
  the cycle has made a manifest with the three fields.
- The 33 new terminal area charts in a manifest: the Mac has no entry of the
  cycle for them.

Added on 2026-12-23, after the owner had the report. He asked what is wanted
of the FAA, and was told: the date of the next edition for each chart, asked
again once the edition of 12/24/2026 is in effect. He wrote: "You have my
approval. The maps aren't relevant yet, because there's no new edition yet".
It was not clear what that approval covers, so he was asked: "Do you accept
block 1 of M17 as built, so that I record it as accepted in CLAUDE.md?" He
answered: "Yes, accepted". The first block is accepted. By Claude's reading
that holds for the choices above too, which this entry calls not reviewed.
He accepted the block, and nothing else. This paragraph and the record are
one commit more on the branch.

The first item of "What was not checked" is still open. At 23:06 UTC on
2026-12-23 the FAA's lookup service still gave edition 99 of the Washington
sectional as the one in effect, and edition 100 as the next.

#### The second block

The owner said "Start block 2" on 2026-12-23, after the block's goal, the
files it was expected to change and what was to verify had been restated to
him. It is ten commits, `cb8edd7` to `5938de2`, and the commit that wrote
this part. Nothing is pushed.

What was built:

- **A region in the chart list.** `crates/faa-charts/charts.txt` has the
  entry `region lower-48`: the 37 sectionals of the lower 48 states in one
  order, the bottom chart first, and `overview 7`, the top zoom of the
  region's overview file. `vigeo-faa-charts` reads it as a `Region`, and
  `regions()` gives the built-in ones. A test holds the order. No chart's
  entry changed.
- **`vigeo regions`**, a new command. It prints each region on a line, with
  tabs between three parts: the name, the overview's top zoom, and the
  charts' short names in their order.
- **`vigeo tile --max-zoom <zoom>`** sets the highest zoom that is written.
  The zooms above it are made as before, because each zoom is averaged from
  the one above, and their tiles are not written. A tile that is written
  has the same bytes as without the option. That changes M7's line that
  there is no option for the zoom range, as the owner accepted with the
  plan.
- **A merge of many charts within the memory budget.** The merge of the 37
  held 339.5 MB, where the budget is 256 MB. What grew was readers: every
  thread opened one for every chart and kept it for the whole run, 296 of
  them on 8 threads, about 133 MB together. A thread now opens a chart's
  reader when one of its blocks first reaches the chart, and lets go of it
  at a block that does not. The same merge holds 222.1 MB, with the same
  tiles.
- **The check of a region**, `crates/cli/tests/region.rs`: a test that takes
  the region, its overview file and the folder of its charts' tile files
  from the environment, and is passed over without them. It holds the two
  rules that the owner accepted with the plan. The overview must be the
  charts' own tiles, laid over one another in the region's order at full
  detail and averaged down by the test's own code, every pixel. And at the
  zooms between the overview and full detail, where the merged map is
  opaque, no pixel of the charts' own tiles laid over one another may be
  more than 5 % see-through. It also holds what a reader expects of the
  files. It reads them through the `pmtiles` crate, which the tests had
  already.
- **The cycle makes and checks the overview.** `scripts/cycle-look.sh`
  writes the regions into `editions.json`. `scripts/cycle-new.sh` counts a
  region that is not published as new. The new `scripts/cycle-region.sh`
  fetches the region's charts, merges them with `--max-zoom`, holds the
  tiler to 256 MB, and runs the check against the charts' tile files.
  `scripts/cycle-manifest.sh` holds each region's entry and overview file,
  and has `--region` for one. `scripts/cycle-publish.sh` puts the overview
  into the draft after the charts. The workflow has a job for each region,
  between the charts' jobs and the publishing job, and the publishing job
  needs it.
- **The manifest's list `regions`**, after `charts`: for each region its
  `name`, its `charts` in the order in which a reader draws them, and
  `overview`, with the fields of a chart's `tiles`. No field that the
  manifest had before is renamed, removed or changed.
- **[docs/regions.md](docs/regions.md)** is new: the parts, how a reader
  puts them together, the order, what a seam looks like, the check and the
  memory. [docs/chart-cycle.md](docs/chart-cycle.md) has the cycle's part.
  The README, the program's README and docs/zoom-levels.md have the option,
  the command and the region.
- **Two pages for the owner's review of the seams**, which stay out of the
  repo: a map page that reads the overview and the 37 charts' own files as
  a reader would, and a page with pictures of twelve places on seams, the
  parts beside one merged map.

What the seams are like, as measured on edition 99. At full detail the
charts' own tiles, laid over one another, are one merged map: none of
12,143,721,735 pixels differs. At zooms 8, 9 and 10, on a screen, 122,095,
194,709 and 221,751 pixels differ, by at most 84, 77 and 87 of 255, and in
each of the twelve places they are one line of pixels along the seam. Two
pixels in all are more see-through than in a merged map, by 1.6 %. Six
pairs of charts have ground of both charts in their overlap, so that no
order puts the right sheet on top everywhere there: 35,464 km², 0.34 % of
the region, show the other sheet's print of the same ground.

Claude's choices, which the owner has not reviewed:

- The order itself. One rule made it: the chart whose own ground it is lies
  on top. Where one chart of a pair is farther north and the other farther
  east, which of the two owns the overlap was judged by hand, for two pairs
  as side by side and for the others as stacked.
- `vigeo regions` is a command of its own. The plan had `vigeo charts` print
  the order. That command prints a line for each chart, which scripts read
  by its parts, and a region's order does not fit a chart's line.
- The overview's top zoom stands in the chart list, as `overview 7`, beside
  the order.
- `--max-zoom` refuses a zoom above the full detail and one below the run's
  lowest zoom, with a message, and leaves nothing behind. The last line
  names the zooms that were written, and counts as empty only tiles of
  those zooms.
- In the check: a pixel is more than 5 % see-through when its alpha is below
  243 of 255. A chart's pixel at full detail must be opaque or see-through,
  and nothing between. The overview must start at the zoom at which the box
  around all the region's charts fits in one tile, and end at the region's
  zoom. The test works on 8 threads at most.
- In the cycle. The region's job fetches the charts from the FAA a second
  time, and each chart's entry must name the very chart file that the
  overview was made from, by its SHA-256. `--check` refuses an overview that
  is not the file that `--overview` made, and a region whose charts or order
  changed since. What the script makes is in `out/current/regions/`.
  `editions.json` names the overview's top zoom `overviewMaxZoom`. A
  region's entry in the manifest has three fields, and no `source` and no
  `comparison`. The job's limit is 120 minutes. The job also runs in a run
  by hand that does not publish.
- A region that is not in the published manifest counts as new. So the
  first run of the cycle after M17 is on `main` makes and publishes a whole
  set by itself.
- The overview file's metadata. Its description does not name each chart's
  edition and the address of its full sheet, as a chart's own file does. It
  says that the manifest has them. Its `name` is the 37 charts' names with
  commas, because the program names every merged file so and has no option
  for another name.
- The release's notes get a paragraph for each region. Their sentence on
  what the manifest lists was changed: it had said that every file has an
  FAA file that it was made from.
- The copy check in docs/chart-cycle.md, "Copying a set to another host",
  now checks the overview files too.

What was checked, on the Mac, on 2026-12-23:

- The format check, the lints and all tests: 340 passed and 32 were ignored.
- The comparison with GDAL, at the last commit of code, for the Washington
  sectional and for the merged pair of Washington and New York: all 54
  tests passed for each, with no pixel that differs at zoom 11. Then every
  test with the ignored ones, on the comparison's tiles: 372 passed.
- The memory repair. The 37 merged at every zoom, into a folder, by the
  program from before the repair and from after it: the same 63,079 files,
  byte for byte. After it the merge held 222.1 MB, in each of two runs. The
  Washington sectional alone gives the file with the README's SHA-256. Each
  of the 37 charts, tiled alone by the program after the repair, has the
  tiles that the program before it made, byte for byte. Alone, a chart
  held 168.1 to 193.7 MB, and 167.5 to 196.3 MB before the repair.
- `--max-zoom`. The Washington sectional up to zoom 9 on 3 threads, and up
  to zoom 8: the tiles of those zooms are the same files as without the
  option. The 37 merged up to zoom 7: its 326 tiles are zooms 2 to 7 of the
  merge with every zoom, byte for byte. A zoom of 12 and a zoom of 4 were
  each refused for the Washington sectional, and left nothing behind. A
  helper switched the option's filters off, and eight of the new tests
  failed. Claude did not make that proof again.
- The overview. Made four times, twice into a file with a description, once
  into a file without and once into a folder, it was the same 326 tiles
  each time. The runs held 201.4 to 210.2 MB and took 209 to 335 seconds on
  8 threads, on a busy Mac.
- The region's check. On the overview and the 37 charts' own tile files it
  passes, in 13 to 29 seconds. It fails on an overview made in another
  order (227,278 pixels differ), on an overview with a tile too few, with a
  tile too many, and with one pixel changed by one, on a folder with one
  chart's file missing, on a chart with a tile missing at zoom 9, and on a
  chart with a half see-through pixel at full detail.
- The cycle's scripts, in a scratch tree, with stand-ins for `curl` and
  `gh`: docs/chart-cycle.md has it, under "A region in a set of
  thirty-seven". `scripts/cycle-look-test.sh` makes 41 checks. The Mac's own
  `out/current/` and `testdata/` had the same files after as before.
- The program for the browser. The library crates build for
  `wasm32-unknown-unknown`, and the program for `wasm32-wasip1`. Run under
  Bun, it prints the same line for `regions` as the Mac's program, gives
  the Washington sectional with the README's SHA-256, and with `--max-zoom
  8` gives the same file as the Mac's program, byte for byte.
- The two pages for the review, in the app's browser pane: the overview
  below zoom 8, the charts' own files from zoom 8 up, the outlines, the
  links to the seams, and the pictures.
- Helpers built each part. Claude read each change and ran the checks
  again, but for two proofs of the helpers'. One is named above, with
  `--max-zoom`. The other could not be made again: that the test's own
  averaging gave the 16,055 tiles of zooms 2 to 10 of the merged map, with
  no pixel that differs. Its tool was in a work folder that Claude removed.
  What stands in its place: the test passes on the overview that the
  program made, and fails on one pixel changed by one.

What was not checked:

- Anything on GitHub. The workflow's region job has never run, and nothing
  of the block ran on Linux, with a newer bash, with `gh` itself, or on a
  runner's disk. How long the region's job takes there is not known.
- `scripts/cycle-region.sh` with a chart fetched from the FAA. Its fetch ran
  against a stand-in only. `scripts/cycle-look.sh` was not run as a whole
  with the regions.
- A set of 89 charts with the region. The dry run had the 37, with entries
  made up from older ones.
- The block's code on Android and on iOS. Neither was built. The program
  for the browser ran under Bun only, not under Node and not in a browser.
- A map library other than MapLibre GL JS, and a phone.
- Times on a quiet Mac. Every time in this entry is from a busy one.
- What the FAA answers for the next edition once the edition of 12/24/2026
  is in effect: the first block's open item.

The owner accepted the second block on 2026-12-23. He had the report of
what was built, what was checked and what was not, and the two pages for
the review of the seams. To "Do you accept block 2 of M17 after your review
of the seams on the two pages?" he answered: "Yes, accepted". What this
part says above about choices that he has not reviewed, and about a review
that the block waits for, was true before that answer.

Still to come in M17: the pushes, each with his go, and a set that holds
the overview file, made by the cycle on GitHub. Nothing of M17 is pushed
before M16 is on `main` and a set of 89 charts has been published.

### M16 Terminal area charts

The milestone is built on the Mac and is not finished. Its "done when" has
two parts. Every terminal area chart passes the comparison with GDAL: that
is met on the Mac, from the files of edition 7, for the 33 new charts, and
the Baltimore-Washington chart passes as a chart of the sample set. A run of
the cycle on the schedule publishes a set that holds them all: that needs
a push and a run of the cycle, and each waits for the owner's go. He
accepted the five groups on 2026-12-23. What is built is committed and not
pushed: 19 commits, `019e0ca` to `36decd0`, made on 2026-12-22 on the branch
`claude/m16-terminal-area-charts`, on top of `f1f768b`, which is `main` on
the Mac. The commit that wrote this entry follows them, and small
corrections of the documents follow that one. Nothing in this entry has run
on GitHub.

What was built:

- **The chart list has 89 charts, where it had 56.** The 33 new ones are
  every terminal area chart of the FAA's 30 terminal area zip files but the
  Baltimore-Washington chart, which was in the list. Four zip files hold two
  charts each. Each chart has a `served` line, a `sheet` line, a `body`
  polygon and places that must be gone or must be there. Two have cut-outs:
  Miami, for its Florida Keys inset, and Puerto Rico-VI, for its Isla Mona
  inset and its three route diagrams with their text panels.
- **A body is the chart's black frame**, cut down the middle of the line.
  [docs/cropping.md](docs/cropping.md) has how a frame is measured, under
  "The terminal area charts", and a part for each group.
- **The lookup builds an address that the FAA's service does not give**
  (`ec4b5e8`). The service gave none for ten of the thirty zip files on
  2026-12-23 UTC. `scripts/cycle-look-test.sh` holds the lookup against
  saved answers, and CI runs it.

| Group | Charts | Commit |
|---|---|---|
| 1 | Boston, New York, Philadelphia, Pittsburgh, Charlotte, Atlanta | `caeca6f` |
| 2 | Cleveland, Detroit, Cincinnati, Chicago, St Louis, Kansas City, Minneapolis-St Paul, Memphis, New Orleans | `399aaa5` |
| 3, and two of 5 | Dallas-Ft Worth, Houston, Tampa, Orlando, Miami, Anchorage, Fairbanks | `0190386` |
| 4 | Denver, Colorado Springs, Salt Lake City, Las Vegas, Phoenix, Los Angeles, San Diego, San Francisco, Seattle, Portland | `db3b3e0` |
| 5, its third chart | Puerto Rico-VI | `d701b75` |

What the owner decided on the way, on 2026-12-22: the white boxes with the
key of ground tints are kept ("Keep the boxes"), and each route diagram of
Puerto Rico-VI is cut out with its text panel as one piece ("Way C1").

What the sheets showed. The owner accepted the five groups with these on
2026-12-23, as told below.
[docs/cropping.md](docs/cropping.md) has each with its numbers:

- The south side of Seattle's frame is a curve, along the parallel of
  46°45'N. The body follows it, in 12 straight pieces. That is new in how a
  sheet is measured.
- The east and west sides of Colorado Springs's frame run along meridians
  and slant by 85 pixels in the file. Cincinnati's and Anchorage's frames
  are not rectangles in the file either.
- A frame's line is not everywhere as straight as the line fitted to it. On
  fourteen stretches it lies 0.61 to 1.00 of a pixel off, and the body
  stays the fitted straight line. That is Claude's choice.
- On 17 of the 136 sides a row of pixels at one edge of the line is dark at
  one reading and not at the other, which moves the line's middle by half a
  pixel. The body uses the reading that the accepted Baltimore-Washington
  boundary was held against.
- Print of the chart lies over a frame's line in places, and some reaches
  into the margin. The cut runs straight through.
- On Las Vegas the chart's tints are missing along a strip and a band
  inside the body, which are white with the chart's print across them.
  Both are kept as chart. What they come from is not known.
- Charlotte's box of ground tints has a thin black line on three sides.
  The owner said "Keep the boxes" on Claude's words that no box has one,
  and it is kept.
- Miami's inset was measured twice: a check of every pixel of the first
  cut-out's sides found it a pixel off on two sides.
- On Puerto Rico-VI the cut runs six pixels outside the white of a text
  panel, which has no black line. The six is Claude's choice. The names of
  the three diagrams are printed outside the cut-outs, and stay.

What was checked, on the Mac:

- For each of the 33 charts, `VIGEO_EDITION=tac-edition-7
  scripts/compare.sh <chart>`: every check passed, and no pixel differs
  from GDAL's at full detail, which is zoom 12 for 31 charts and zoom 11
  for Anchorage and Fairbanks. No pixel is a tie. A helper made each run,
  and Claude made each again.
- The format check, the lints and all tests on each commit of charts. On
  the last one 311 tests passed and 31 were ignored.
- `scripts/compare.sh baltimore-washington-tac` after each group: the
  sample chart's snapshot did not change.
- Each frame, with programs that share no code with the measuring: every
  column and row of every side, the body's corners turned into longitudes
  and latitudes again, and the body as the program applies it.
- The 33 tile files are 1,487,330,871 bytes together. The most memory of a
  run was 193.7 MB, of the budget of 256.

Added on 2026-12-23. The owner read the review pages. He was asked whether
he accepts the five groups as the pages show them, and answered: "I
reviewed everything from your htmls". He named nothing to change, and did
not say that he accepts them. So he was asked once more: "May I record the
five groups as accepted, with my choices as the pages show them (straight
sides, the reading at 110, Seattle's curve, Charlotte's box kept, six
pixels outside the white on Puerto Rico-VI)?" He answered: "Yes, accepted".
The five groups are accepted, with what they added to how a sheet is
measured.

Between his two answers the lookup was run with all 89 charts, at about
16:15 UTC, from the branch: `scripts/cycle-look.sh` got an edition for each
chart, the sixth of 10/29/2026 for the 34 terminal area charts, which was
the one in effect.
The FAA's service gave no address for ten of them, the same ten as for the
seventh edition, and the script built each. Each of the ten answered with
status 200 and a zip file's length, by its headers. No file was fetched.

What was not checked:

- Any of it on GitHub's machines. CI has not run on the branch.
- `scripts/cycle-chart.sh` for a new chart, and the cycle's workflow with
  89 charts. Its publishing job took 13 minutes and 34 seconds for the 56
  charts on 2026-12-18, and its limit is 45.
- Any edition but the seventh, which takes effect on 12/24/2026.
- The review pages are in `.scratch/`, out of the repo.

Still to come in M16, each with the owner's go: the push of each group,
which puts its charts into the cycle, and a version on crates.io.

### M15 Tile size and tile format

The milestone is built on the Mac and is not finished. Its "done when" has
three parts. The README gives the sizes before and after: that part is met.
The whole sample set passes the comparison in CI in the new form, and the
published set is in the new form: those two need a push, CI, and two runs of
the chart cycle by hand, and each waits for the owner's go. What is built is
committed and not pushed: 16 commits, `8498e03` to `b8216f8`, all made on
2026-12-22 on the branch `claude/m15-tile-size-format`, on top of `21f30c8`,
which is `main`. The commit that wrote this entry follows them. `main` stays
as M14 left it, because the chart cycle builds viGeo from `main`, and 0.1.0 is
to be published from M14's files. Nothing in this entry has run on GitHub.

Added on 2026-12-22, at about 19:00 US Eastern time. The owner asked for a
pull request, with the app's "Create PR", after he had the report of steps 1
to 8. That is his request for this push: the branch goes to GitHub, in a pull
request into `main`. `main` stays as it is, so the chart cycle goes on
building viGeo from M14's files, and nothing that is published changes. The
paragraph above is as it was true before that: it says "not pushed", and that
nothing in the entry has run on GitHub. What CI gives on the pull request is
not in this entry.

Added on 2026-12-22, after the merge. The owner merged pull request 2 himself
on GitHub, at 00:23 UTC on 2026-12-23, which is 19:23 US Eastern time on
2026-12-22, with "Rebase and merge". At that time 12 of the 13 checks of the
pull request had passed, at commit `fcf8891`, the eight comparisons with GDAL
among them (seven charts and the pair), and the iOS build was waiting for a
machine. Since then `main` holds M15, at `b6db18f`, and the chart cycle builds
viGeo from it. Of the files that the cycle uses, M15 changed the program, with
its tile size and its PNG writer, and `scripts/compare.sh` and
`scripts/gdal-tiles.sh`. It changed neither the cycle's workflow nor the
cycle's own scripts nor the chart list. So the first run on the schedule that
finds a new edition makes the set in M15's form and publishes it by itself.
The plan had two runs by hand before that, one that does not publish and one
that publishes with the owner's go. Neither has been made. The files on `main`
are those of the branch at `fcf8891`. Each of the 18 commits is the same
change under a new id: `git patch-id --stable` gives the same value for both
commits of each pair. This entry and [CLAUDE.md](CLAUDE.md) name the commits
by the ids that they had on the branch. GitHub removed the branch, and the
pull request's page keeps those commits. The table gives each commit's id on
`main`. One commit of the branch was not on GitHub at the merge, `b020ddb`,
the record that Auto-fix holds for the pull request. It is on `main` as
`4e9ef1b`, on the Mac only when this was written. Auto-fix was for that pull
request, and is over. Claude's reading, which is not the owner's words: he
decided the merge, and nothing else. Every later step is asked for apart, as
before. CI ran on `main` at `b6db18f` when this was written, at 00:32 UTC: 12
of its 13 jobs had passed, the eight comparisons with GDAL among them, and the
iOS build was still waiting for a machine. So the part of the "done when"
that the whole sample set passes the comparison in CI in the new form is met.
The published set is not in the new form yet.

| On the branch | On `main` | The commit |
|---|---|---|
| `8498e03` | `2bd255f` | Record that the owner said to start building M15, and where it is built |
| `06c11aa` | `5c04200` | Let the tests' PNG readers take a palette and full color without alpha |
| `4bed7ec` | `d987eff` | Write each image as the smallest of three kinds of PNG |
| `ca20344` | `5f7509d` | Give GDAL's side the tile size that viGeo chose |
| `9289b6a` | `067e175` | Size a block and the most threads by the tile size |
| `86c9ad4` | `a8d21a0` | Make tiles of 512 pixels the default |
| `c3b2716` | `f0d9c84` | Check that tiles of 256 pixels are the default tiles regrouped |
| `93339c4` | `87e5f16` | Compare with GDAL at the default tile size, 512 pixels |
| `99402c8` | `2ac88d7` | Remake the pictures of the docs from the tiles of 512 pixels |
| `867f190` | `82092b8` | Give the sample chart's new tile file in the README |
| `bddd23c` | `a1d9196` | Give GDAL viGeo's tile size in the benchmark, and say the threads that ran |
| `824ba24` | `46ebffa` | Move the pages to tiles of 512 pixels |
| `00899a5` | `33bca24` | Give the sizes before and after in the README, and the rule for threads |
| `d222edf` | `d74d7ae` | Move the docs of the comparison and the sample set to tiles of 512 pixels |
| `30de8c2` | `9484758` | Record M15's memory and sizes, and mark what is of the earlier form |
| `b8216f8` | `d130ccd` | Make the benchmark against GDAL again, with tiles of 512 pixels |
| `b607f39` | `bfa8c95` | Write M15 into the changelog and the working rules |
| `fcf8891` | `b6db18f` | Record the pull request that the owner asked for |

The owner chose this milestone on 2026-12-22 and accepted its plan that day
("As recommended"), with eight decisions, each as recommended. The plan's
line was that nothing of it is built before M14 is closed, unless the owner
says otherwise. He said the same day "Start building M15 now", with M14 still
open. M14's own steps are as they were: its publish and its tag still wait
for the first run of the chart cycle that sees edition 100.
[CLAUDE.md](CLAUDE.md) has the decisions and, under "M15 as built", what was
built beyond them. Steps 1 to 8 of the plan are built. Every later step needs
a push, a run of the cycle or a publish.

| Commit | What it does |
|---|---|
| `8498e03` | Record that the owner said to start building M15, and where it is built |
| `06c11aa` | Let the tests' PNG readers take a palette and full color without alpha |
| `4bed7ec` | Write each image as the smallest of three kinds of PNG |
| `ca20344` | Give GDAL's side the tile size that viGeo chose |
| `9289b6a` | Size a block and the most threads by the tile size |
| `86c9ad4` | Make tiles of 512 pixels the default |
| `c3b2716` | Check that tiles of 256 pixels are the default tiles regrouped |
| `93339c4` | Compare with GDAL at the default tile size, 512 pixels |
| `99402c8` | Remake the pictures of the docs from the tiles of 512 pixels |
| `867f190` | Give the sample chart's new tile file in the README |
| `bddd23c` | Give GDAL viGeo's tile size in the benchmark, and say the threads that ran |
| `824ba24` | Move the pages to tiles of 512 pixels |
| `00899a5` | Give the sizes before and after in the README, and the rule for threads |
| `d222edf` | Move the docs of the comparison and the sample set to tiles of 512 pixels |
| `30de8c2` | Record M15's memory and sizes, and mark what is of the earlier form |
| `b8216f8` | Make the benchmark against GDAL again, with tiles of 512 pixels |

Added

- Two more kinds of PNG in `crates/format-png`, written from the PNG
  specification. `encode_rgba8` keeps its name and takes the same pixels. It
  now writes the smallest of what it can write that keeps every pixel. An
  image of 256 colors or fewer gets a palette, at 8 bits a pixel, with no
  filter: its colors in the order in which they first appear, the ones that
  are not opaque moved to the front, and a transparency chunk for those
  only. Any other image is written in full color, without the alpha when
  every pixel is opaque. It is compressed twice, with the filter rule of M4
  and with no filter, and the smaller is kept. The colors are counted with a
  small table of the crate's own. There is no new dependency, no `unsafe`
  code and no ported code, so `THIRD-PARTY-NOTICES.md` does not change.
- The rule for a block and for the most threads, in `crates/cli/src/block.rs`
  and `tile.rs`. A block is as many tiles as fit in 2,048 pixels a side, and
  at most 8 by 8: 8 by 8 tiles of 256 pixels, as before, and 4 by 4 of 512.
  By itself the program takes at most 16 threads with tiles of 256 pixels or
  fewer, 8 with 512, and half as many for each doubling after that. The plan
  fixed both numbers for 256 and for 512. The rule between and beyond them is
  Claude's.
- A check that the two tile sizes hold the same pixels:
  `crates/cli/tests/common/regroup.rs`. A tile of 512 pixels at zoom z must
  be the four tiles of 256 pixels at zoom z + 1, laid two by two, where a
  tile that is not there is a tile with nothing in it. A test that runs with
  the plain `cargo test` tiles a small chart at both sizes and holds the sets
  against each other, and shows that the check can fail in four ways. For the
  sample charts it is check 11 of the comparison: `scripts/compare.sh` also
  tiles the pinned edition with `--tile-size 256`, and two new tests hold
  that set against the default one, as it is and one tile too far east,
  which must fail. Only tiles of 512 pixels are compared with GDAL, and this
  keeps the other size honest. The check is passed over for another edition,
  as the snapshot is.
- A test that tiles of 2,048 pixels are a block each, and come out the same
  on any number of threads (`crates/cli/tests/tile.rs`).
- "How big the tile file is" in the README: the sizes in the earlier form and
  now, what made the difference, and that no pixel changed.
- "Tile size and memory" in [docs/speed.md](docs/speed.md), and the run of
  the benchmark of 2026-12-22.
- In `scripts/benchmark.sh`, a line on the error stream after each line of
  the table that is made in the container. It starts with "wrote: " and
  gives the tiles, the zooms and the tile size of the line's last run, so
  that a run shows that both programs did the same work.

Changed

- **Tiles are 512 pixels by default.** `--tile-size 256` stays. A sectional's
  full detail is zoom 11 where it was 12, and every chart's highest zoom is
  one lower. The lowest zoom keeps its rule and its number, 5 for a
  sectional. Its tile is 512 pixels now, so the picture of a whole chart in
  256 pixels is gone. No pixel changed: the tiles of 512 pixels are the
  tiles of 256 regrouped.
- **Every tile's bytes.** A tile was a full-color PNG with alpha. Now it is
  the smallest PNG that keeps every pixel (see "Added"). Of the Washington
  sectional's 1,827 tiles, 1,334 have a palette and 493 are in full color.
- **Threads and memory.** With the default tiles the program takes at most 8
  threads by itself, where it took 16, and makes the top zoom in blocks of 4
  by 4 tiles. A thread holds about 21 MB with tiles of 512 pixels and about
  11 MB with tiles of 256. The budget stays 256 MB. The help text says the
  default tile size and the rule for the threads.
- `scripts/gdal-tiles.sh` takes the tile size as an argument, after the two
  zooms, and has no default for it. `scripts/compare.sh` reads the size from
  viGeo's last line and passes it on, and runs viGeo on 8 threads where it
  named 16.
- The comparison's tests read their tiles as 512 pixels and are made on 8
  threads. The thresholds are as they were, with the highest zoom read as 11
  for a sectional. Three things in the tests are Claude's choices and not
  thresholds. The memory check's floor is 1 MB, a tile's own pixels, where
  it was a quarter. A picture stays 512 pixels wide whatever the tile size.
  The zoom of a chart's whole picture is chosen by blocks of 256 pixels, so
  that each picture stays the one it was. In `crates/cli/tests/tile.rs` the
  chart across the 180° meridian is looked at in rows 674 and 675 of zoom
  11, with other shares of chart in them than the two rows of zoom 12 had.
- The eight snapshots in `crates/cli/tests/reference/` are made again, as
  the plan had it. The 14 pictures under `docs/` hold the same pixels and
  have new bytes, because the tests write them with the same PNG writer. The
  three pictures of the zoom levels are named by the zoom they show now:
  `washington-zoom-11`, `-10` and `-9`.
- The tests' own PNG readers take a palette and full color without alpha.
- The pages. `viewer/index.html` takes tiles as 512 pixels and a folder's
  highest zoom as 11 unless it is told otherwise. `site/index.html` draws
  both sides as tiles of 512 pixels, and its text has the Washington
  comparison in the new form. The tiling page says that the Washington
  sectional needs about 300 MB of the browser's storage while the program
  runs: the tile file and its scratch file together, worked out from their
  sizes and not measured as a peak.
- `scripts/benchmark.sh` gives GDAL the tile size that viGeo chose, with the
  zooms. Without it GDAL would have cut tiles of 256 pixels at viGeo's
  zooms, a quarter of the pixels. The table's Threads column gives the
  threads that ran: viGeo's from its own last line.
- The README, the program's README and the docs are moved to the new form.
  Where a number was measured in the earlier form on a machine that is not
  here (GitHub's machines, the browsers, the published sets), it is kept and
  named as such. No number was made up for the new form.
- Two comments in `.github/workflows/page.yml` and `stranger.yml` name the
  new sizes. No workflow's steps changed.
- Not changed: the crates `core`, `warp`, `proj`, `format-geotiff`,
  `format-pmtiles` and `faa-charts`, the chart list, the cycle's workflow and
  its scripts, and the crates' version, which is still 0.1.0.

Found

- **A slip in the plan.** It gave 783.9 MB for the seven sample charts in the
  new form. That is the size with small palettes packed into 1, 2 or 4 bits
  a pixel. The rule that the owner accepted is 8 bits always, and that is
  what is built: 784.2 MB of tiles (784,165,342 bytes).
- **The budget beyond 512 pixels.** The rule for the threads keeps the
  budget for tiles of 256 and 512 pixels. With tiles of 1,024 pixels the
  Washington sectional held 315.9 MB on the 4 threads that the program takes
  by itself, and with 2,048 pixels 702.6 MB on 2 threads and 453.2 MB on
  one. With 512 pixels on 16 threads, asked for with `--threads 16`, it held
  335.4 MB. The README, the program's README and the docs say that the
  budget is promised for 256 and 512 only.
- **With the blocks of before, 512 pixels do not fit.** On 8 threads with
  blocks of 8 by 8 tiles of 512 pixels the program held 265.2 MB. The plan
  had measured the same, and the blocks of 4 by 4 are its answer.
- **Fewer pixels differ from GDAL's below full detail.** For the Washington
  sectional it was 869,918 with tiles of 256 pixels and is 640,389 with 512.
  Every one is a mean that ends in exactly one half, which GDAL takes down
  in some places and viGeo always takes up: check 4 finds no other
  difference at any zoom. How many GDAL takes down differs between its
  builds, and, as this shows, with the tile size. The earlier form also had
  one zoom more below full detail. No cause was looked for in GDAL.
- **Two stale cells.** The row of positions in
  [docs/sample-set.md](docs/sample-set.md) gave 1.9e-10 of a chart pixel for
  Point Barrow and 1.0e-10 for L-34. The runs print 1.699e-10 and 1.389e-10,
  and the cells have been stale since M13 changed the projection math. They
  are corrected. The positions do not depend on the tile size.
- **A reason that no longer holds.** `scripts/cycle-publish.sh` says in its
  comment that the tile files together are more than the 14 GB of disk that
  a runner is sure to have. In the new form the 56 files are about 9.5 GB.
  The script is right as it is, and it was not changed.
- GDAL held 519 MB on one thread and 188 MB on eight, in the benchmark. It
  was 459 MB and 147 MB with tiles of 256 pixels. No cause was looked for.

Verified, on the Mac, on 2026-12-22

- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets
  --locked -- -D warnings` are clean. `cargo test --workspace --locked`: 310
  tests pass and 31 are passed over, the ones that need the real chart.
  `cargo test --release --workspace --locked -- --include-ignored`, with the
  Washington comparison's folder in place: 341 pass, and none fails.
- **The same pixels, the sample set.** The seven sample charts and the
  merged pair were tiled at 256 and at 512 pixels with the program of `main`
  and with the new one, and every tile was decoded and compared: 72,682
  tiles, and none differs. A changed pixel and a removed tile, planted on
  purpose, were both caught.
- **The same pixels, all 56 charts.** Every chart of the published set (54
  of edition 99, the terminal area chart and L-34 of edition 6, all dated
  10/29/2026) was tiled with the program of `main` at 256 pixels and with
  the new one at 512, and the new tiles were held against the old ones,
  regrouped: 28,757,983,232 pixels in 109,703 tiles, and none differs, with
  no tile on one side only. The 142 tiles of the old lowest zooms have no
  partner and were left out. Seven faults planted on purpose were all
  caught.
- **The sizes.** The seven sample charts: 1,269,462,634 bytes of tiles
  before and 784,165,342 now, which is 61.8 percent. With the new writer at
  256 pixels they are 779,938,153, and with the old writer at 512 pixels
  1,271,766,723: the tile size moves the size by 0.2 percent. The 56 charts:
  15,384,251,341 bytes in 420,148 tiles before, and 9,510,950,203 in 109,703
  tiles now, 61.8 percent, from 57.2 percent (Anchorage) to 67.1 (Juneau)
  for one chart. The Washington sectional's file: 243,696,947 bytes before
  and 148,954,035 now.
- **The same bytes whatever the block and the threads.** The seven charts
  and the pair came out byte for byte the same with blocks of 4 by 4 as with
  blocks of 8 by 8, at 512 pixels on 8 threads and on one (15,150 tiles
  each) and at 256 pixels on 16 threads (57,532 tiles). The Washington
  sectional's file is the same on 1, 2, 8 and 16 threads, with SHA-256
  `9bb644fe9a448f29ea00f76603fa91bc26bd4f554c64c68127ae9df03c10662a`.
- **The same bytes from the browser's build.** The program built for
  `wasm32-wasip1`, run by Bun with `browser/run.mjs`, gave that same file
  for Washington, in 34.6 s on its one thread, holding 40.7 MB.
- **Memory.** On 8 threads with the default tiles: 168.9 to 198.6 MB over
  the eight comparison runs, and 159.3 to 200.7 MB over the 56 charts
  (Bethel the most). The merged pair held up to 207.9 MB in other runs. At
  256 pixels on 16 threads the eight sets held 130.0 to 190.8 MB. On one
  thread the Washington sectional holds 40.6 MB at 512 pixels and 17.4 MB
  at 256.
- **GDAL's side at 256 pixels is as it was.** With 256 as its new argument,
  `scripts/gdal-tiles.sh` gave the tiles of `main`'s script byte for byte,
  for all eight sets.
- **The eight comparisons with GDAL, at 512 pixels.** `scripts/compare.sh`
  for each of the seven charts and for the pair: 54 tests each, and all
  pass. No pixel differs at the highest zoom, and none is a tie. Below it
  the largest difference by zoom is 1, 2, 2, 2, 2, 2 (Point Barrow 1, 2, 2,
  2, 3, 2), never below GDAL's and never in the alpha. No chart pixel lies
  outside a boundary. The merged pair and the chart across the 180° meridian
  had not been compared at 512 pixels when the plan was accepted, and both
  pass. Every check that must fail does: with viGeo's side one pixel east,
  68,472,742 of 344,569,344 pixels differ at Washington's zoom 11, and with
  the 256 set one tile too far east, 245,319,978 of 488,374,272. The
  Washington comparison was run twice, by a helper and again by Claude.
- **The pictures.** Each of the 14 remade pictures was decoded and held
  against the picture it replaces: the same pixels.
- **The README's values.** Its SHA-256, the snapshot's length and the values
  in the program's README and in [docs/platforms.md](docs/platforms.md)
  agree, as the stranger's workflow holds them (checked with a scratch
  script that makes the same comparisons). The README's sample line is one
  that the Mac printed: the fastest of three runs took 7.8 s on 8 threads,
  and 32.6 s on one.
- **The pages, in the browser pane of the Claude app.** The viewer showed
  the new file at "zoom 11, full detail" with no tile size given, with the
  marker on Washington National Airport, and the 256 set at "zoom 12, full
  detail" with `size=256`. The public page, put together by
  `scripts/page.sh` with local copies of its two libraries, drew viGeo's
  and GDAL's maps side by side and said "The tile file has zooms 5 to 11".
  Its `facts.json` gives 148,954,035 bytes and the SHA-256 above. The site
  is 376,611,578 bytes.
- **The benchmark,** five runs of each line, from 17:13 to 17:34 US Eastern
  time, with the script at `824ba24`. For the whole sheet into a folder,
  both programs wrote the same 2,235 tiles of 512 pixels at zooms 5 to 11.
  viGeo took 8.46 to 12.54 s on 8 threads and GDAL 15.52 to 16.72 s. On one
  thread viGeo took 32.46 to 35.09 s and GDAL 39.87 to 42.91 s. The runs of
  the two do not overlap in either case. By the system's figure viGeo held
  176 MB on 8 threads and 39 MB on one, and GDAL 188 MB and 519 MB. The
  Mac's load averages were 4.71, 7.37 and 14.37 before the start.
  [docs/speed.md](docs/speed.md) has every run.

Not checked

- **Anything on GitHub.** CI has not run on the new form: the eight
  comparisons on Linux on x86-64, with GDAL's other build, the Arm machine,
  the browser's build under Node, and the builds for Android and iOS. That
  the new form has the same bytes on every platform is shown for the Mac
  only, natively and in wasm under Bun. The `browser` and `pi` jobs hold
  Washington against the snapshot, so the first run of CI shows it.
- **The other 49 charts against GDAL at 512 pixels.** They were held against
  the old program's pixels, and not against GDAL. A run of the chart cycle
  by hand that does not publish shows it, with the owner's go. That
  includes the Kansas City sectional's one tie.
- **The cycle in the new form.** `scripts/cycle-chart.sh`,
  `cycle-manifest.sh` and `cycle-publish.sh` were read and not run. They
  read the zooms, the tile size and the number of tiles from the program's
  last line. No set is published in the new form, so the 9.51 GB is a sum
  of tiles made on the Mac and not the size of a release.
- **The crates' version.** It is 0.1.0 on this branch. The plan ends M15
  with 0.2.0, as its step 12, and 0.1.0 is not published yet.
- **The tiling page in a browser, and an iPhone,** in the new form. Only
  Bun ran the browser's build. The 300 MB of storage is worked out.
- **The new file on pmtiles.io.** The owner drops it there.
- **Tile sizes other than 256 and 512** against GDAL, and the budget beyond
  512 pixels, which does not hold (see "Found").
- **What the two compressions of a full-color tile cost in time.** No sample
  of the program's time was taken. The benchmark does not say whether M15
  made viGeo faster or slower: no run of the earlier program was made
  beside it, and the runs of 2026-12-21 are of other tiles and of a Mac
  under more load.
- **The benchmark on a quiet Mac.** The load averages were above 4 at the
  start.
- `shellcheck` on the changed scripts. It is not on the Mac. `bash -n`
  passed, and the scripts ran.
- Edition 100, which takes effect on 12/24/2026.

Not in this milestone

- A tile format other than PNG, and a tile that loses a pixel. The plan has
  the numbers for WebP and for a palette forced onto the lower zooms.
- Palettes of fewer than 8 bits a pixel. For the seven sample charts they
  would save 0.3 MB of 784.2 MB.
- A rule for the threads that keeps the budget for tiles above 512 pixels.
- The new form on `main`, the published set in the new form, and 0.2.0:
  each is a later step of the plan, with the owner's go.

### M14 Release 0.1

The milestone is built on the Mac and is not finished. Its "done when" is not
met. What is built is committed and not pushed: 17 commits, `2a2a576` to
`fa99fa0`, all made on 2026-12-21 on top of `ba25427`, which is `origin/main`
on the Mac. Commits of docs follow them, the first of them `2a7453e`, which
wrote this entry. The entry stands here before the milestone is finished, so
that what is built, and what was checked and what was not, is on record. The
brief's "done when" is that a stranger can install viGeo and tile a chart from
the README alone. That needs the push, a run of the stranger's workflow on
the pushed commit, the public page, the publish on crates.io, a second run of
the same workflow with the README's own install line, and the tag. Nothing is
pushed before the first run of the chart cycle that sees edition 100, dated
12/24/2026, has been read. Each of these steps waits for the owner's go, one
at a time. [docs/release.md](docs/release.md) has the order and says which
steps cannot be undone. Nothing in this entry has run on GitHub or on
crates.io.

Added on 2026-12-22. Just before midnight US Eastern time on 2026-12-21 the
owner asked for a pull request, with the app's "Create PR". The commits are on
GitHub since 2026-12-22, on the branch `claude/m14-release-0.1`, in a pull
request into `main`. `main` there stays at `ba25427`, and the chart cycle
builds viGeo from `main`. So what waits for the first run of the chart cycle
that sees edition 100 is the merge of the pull request, with the owner's go.
CI passed on the pull request: see "Verified, on GitHub on 2026-12-22" below.
Just after midnight the owner turned Auto-fix on for pull request 1 ("Turn
Auto-fix on"). Claude repairs a failing CI check, a merge conflict with `main`
(by merging `main` into the branch) or a review comment, and pushes the repair
to the branch without asking each time. That holds for this pull request only,
and it does not merge. [CLAUDE.md](CLAUDE.md) has the rest. The paragraph above
is as it was true on 2026-12-21: it says "not pushed", and that nothing in the
entry has run on GitHub.

Added on 2026-12-22, after the merge. The owner merged pull request 1 himself
on GitHub, at 13:24 UTC, with "Rebase and merge". That was before the first run
of the chart cycle that sees edition 100, which
[docs/release.md](docs/release.md) has as step 1, ahead of the merge. Since
then `main` holds M14, at `dcde0a3`, and the chart cycle builds viGeo from it.
M14 changed neither the cycle's workflow nor its scripts nor the chart list.
The files on `main` are those of the branch at `994e624`. Each of the 22
commits is the same change under a new id: `git patch-id --stable` gives the
same value for both commits of each pair. This entry, [CLAUDE.md](CLAUDE.md)
and [docs/speed.md](docs/speed.md) name the commits by the ids that they had
on the branch. GitHub removed the branch, and the pull request's page keeps
those commits. The table gives each commit's id on `main`. Auto-fix was for
that pull request, and is over. Claude's reading, which is not the owner's
words: he decided the merge, and nothing else. The publish on crates.io and
the tag still wait for that run to be read, and every later step is asked for
apart, as before. CI ran on `main` at `dcde0a3` when this was written, at
13:34 UTC: 12 of its 13 jobs had passed, the eight comparisons with GDAL among
them (seven charts and the pair), and the iOS build was still waiting for a
machine.

| On the branch | On `main` | The commit |
|---|---|---|
| `2a2a576` | `5cc396f` | Record in the working rules what the owner decided for M14 |
| `8c4e22a` | `829c6d9` | Give the notices of what a built program holds besides the ported code |
| `f00750f` | `ab6ae41` | Add the public page, the script that puts it together and its workflow |
| `cf73341` | `7a4ba20` | Link the sample chart and the notices from the tiling page |
| `da9596d` | `9055fd5` | Refuse a latitude of origin beyond the poles |
| `2dfb36f` | `4e585d6` | Say when a chart's file is not the sheet its boundary was measured on |
| `ba53e9b` | `037c649` | Add --version, name it and --help in the help text, refuse threads in wasm |
| `de60c92` | `8c7d554` | Make the nine crates ready for crates.io at 0.1.0 |
| `6998251` | `70c6e3f` | Bring the crates' READMEs up to what crates.io will show for 0.1.0 |
| `008170d` | `f59ac66` | Say on vigeo-format-geotiff's front page what the reader takes since M10 |
| `b726944` | `a1f20cc` | Say in the program's description what the program does |
| `cff4d3b` | `fea9ce7` | Print every single run of the benchmark on the error stream |
| `868451a` | `ac415f1` | Make the benchmark against GDAL again, after M13, with five runs |
| `c55a06c` | `1c88a84` | Write the README again, for a stranger who wants to tile a chart |
| `0254fb2` | `f9f8864` | Add the stranger's workflow, which runs the README's own commands |
| `a55f028` | `1011b87` | Add docs/release.md: how release 0.1 is made, and what cannot be undone |
| `fa99fa0` | `a89507e` | Name the linker on the program's page for crates.io |
| `2a7453e` | `e5bdbba` | Write M14 into the changelog, the working rules and the docs |
| `7b0995a` | `ad47c13` | Record the run of the tiling page from the site's folder |
| `2d09932` | `4635178` | Make the benchmark a second time, and take its numbers for the README |
| `65f0993` | `20ce219` | Record the pull request that the owner asked for |
| `994e624` | `dcde0a3` | Record CI's result on the pull request, and that Auto-fix is on |

The owner accepted the plan on 2026-12-21 ("Alright, I approve"). The plan put
seventeen decisions to him, each with a recommendation. He gave no answer by
number. Claude took his answer as the recommended option for each, and told
him so. [CLAUDE.md](CLAUDE.md) has the decisions and, under "M14 as built",
what was built beyond them. Steps 1 to 6 of the plan are built: the program's
small changes, the notices, the crates, the benchmark, the public page, and
the README with the stranger's workflow. Every later step needs a push or a
publish.

Added

- `vigeo --version`. It prints `vigeo 0.1.0`, and `version` and `-V` do the
  same. The help text names `--help` and `--version`, and ends with "The
  output is not certified for navigation." (`crates/cli/src/main.rs` and
  `crates/cli/tests/help.rs`.)
- `crates/cli/src/sheet.rs`, a notice for a file that is not the sheet its
  chart's boundary was measured on. A boundary is measured on one edition's
  file, and `vigeo tile` found it by the file's name and never looked at the
  file. Now it measures the file the way the comparison's sheet check does.
  If the size differs, or a corner lies more than 0.00001 degrees from its
  place in the chart's `sheet` line, it prints one line on the error stream
  that says what differs, and tiles all the same, with status 0. A file with
  a name that the program does not know gets no notice.
- A refusal of `--threads` above 1 in WebAssembly, in `crates/cli/src/main.rs`.
  It is made before any file is, with one line, "vigeo: the program runs on
  one thread in WebAssembly, so --threads cannot be above 1", and status 2.
  Before it, the program failed with a panic, "failed to spawn thread" (see
  M13). A new step of the `browser` job in `.github/workflows/ci.yml` runs
  the command in Node, and fails unless the program refuses.
- The public page: `site/index.html`, `scripts/page.sh` and
  `.github/workflows/page.yml`. The page shows the Washington sectional of
  edition 99 twice, in two maps that move together: viGeo's tile file on the
  left, and GDAL's reference tiles on the right. It loads MapLibre GL JS
  5.24.1 and pmtiles.js 4.5.0 from unpkg, each with an integrity hash.
  `scripts/page.sh` puts the site together in `out/page/`, which git
  ignores: the page, viGeo's file and GDAL's tiles from `scripts/compare.sh
  washington`, the tiling page of `browser/` with a program for the browser,
  and the notices. It deploys nothing. The workflow runs by hand, and only
  from `main`. It makes the comparison first, so that a failed comparison
  deploys nothing, and then deploys to GitHub Pages. `browser/index.html` has
  a paragraph with links to the sample chart's zip file and to the notices.
- The stranger: `.github/workflows/stranger.yml` and
  `scripts/readme-block.sh`. The workflow runs by hand on fresh GitHub
  machines: Linux on x86-64, Linux on Arm and macOS on Arm, where a failure
  fails the run, and Windows once, which may fail without failing the run. On
  each it gets Rust with the README's own line, `rustup update stable`, and
  installs viGeo from the commit of the run by default, or from crates.io
  when asked (input `source`). Another input, `rust`, takes "stable" by
  default, or a version such as 1.100.1; the plan did not have it. All Rust
  commands run in an empty folder outside the checkout, so that
  `rust-toolchain.toml`, which names Rust 1.100.1, does not choose the Rust,
  as it would not for a stranger. The workflow runs the README's first
  example in an empty folder. It holds the tile file's SHA-256 and the zip
  file's SHA-256 against the README's, and the tile file's length against the
  snapshot's. It also holds the README's SHA-256 against the one that
  `docs/platforms.md` records. `scripts/readme-block.sh [install|tile|sha256]`
  cuts those blocks out of `README.md`, so the workflow runs the text that a
  stranger copies.
- `docs/release.md`, 334 lines: what 0.1 holds, why it has no built programs,
  the steps in order, what to do if the upload stops, what cannot be undone,
  GitHub's "Latest" label, the hosts that were looked at for the public page,
  and what was tried and what was not.
- A second part of `THIRD-PARTY-NOTICES.md`, "What a built program holds
  besides". The file grows from 420 to 1,559 lines. It gives the license
  texts, word for word from the files, of the three crates from outside
  (`weezl` 0.2.1, `miniz_oxide` 0.9.1 and `adler2` 2.0.1), of Rust's standard
  library 1.100.1 with its `compiler_builtins` 0.1.160, and, for the program
  built for the browser, of the parts of wasi-libc that the program holds:
  wasi-libc's own code, musl, cloudlibc and dlmalloc. The `libm` section now
  gives the crate's `LICENSE.txt` whole, 258 lines, where it gave the MIT
  part and said that the Apache text is not repeated. A program built for
  another system is not covered, and the file says so.

Changed

- `LambertConformalConic::new` (`crates/proj/src/lcc.rs`) refuses a latitude of
  origin of more than 90 degrees in size, and a not-a-number. It checked the
  two standard parallels and never this one: 95 degrees gave positions that
  were not-a-number, and 360 degrees gave finite positions that were wrong,
  with no error.
- The nine crates go from 0.0.2 to 0.1.0 together: in the workspace, and in
  the 14 lines where a crate names another. `Cargo.lock` changes in the nine
  version lines of the workspace's own packages and nowhere else. The crates
  name `rust-version = "1.100"`, the one version that was used, and the
  homepage `https://alexjvig.github.io/viGeo/`. Each has keywords and
  categories. `vigeo-faa-charts` loses `publish = false`; the program depends
  on it. The program's description says what the program does.
- The crates' READMEs. None says "0.0.x", "early work" or "not on crates.io
  yet", and every link has a full address, because crates.io keeps a README as
  it is at the publish and reads a link without one from the crate's own
  folder. The program's README has the install line and the first example. The
  examples of `vigeo-format-pmtiles` and `vigeo-format-png` are whole
  programs, built and run in scratch. `vigeo-faa-charts`'s README no longer
  lists the sectionals by name. `vigeo-format-geotiff`'s front page says what
  the reader takes since M10: tiles, full color, a transformation matrix that
  may turn the raster, and what it refuses.
- The README is written again, for a stranger. It was 395 lines, and is 501.
  It starts with what viGeo is, how to install it and one whole example, the
  Washington sectional of edition 99 from the repo's release file, with the
  tile file's length and SHA-256. Then come how to look at the tiles, how to
  use them in a map of your own, what of an FAA chart is left out, the
  ready-made tiles, the comparison with GDAL, speed and memory, the
  platforms, the crates, and the license and notices. The old headings
  "Status", "Layout", "Building", "In the browser", "Sample charts" and "The
  chart cycle" are not headings of the new README.
- The benchmark against GDAL is made again, after M13, twice on 2026-12-21,
  with five runs for each line. The README has the numbers of the second run.
  `docs/speed.md` has the table of that run, the five runs behind each line
  and the state of the Mac, and keeps the first run of the day and the table
  of 2026-12-01 as earlier runs. `scripts/benchmark.sh` now prints one line
  for each single run on the error stream, with the time, the memory, the
  clock time and the load, and the table on the standard output is as before.
- `docs/platforms.md` has the new refusal in "The limits". `docs/comparison.md`
  and `docs/chart-cycle.md` say that `vigeo tile` also holds a file against its
  sheet. `docs/platforms.md` got dated notes where a sentence of M13 is no
  longer so. `CLAUDE.md` has the two new scripts in "Commands", and "M14 as
  built".

Accepted, by the owner on 2026-12-21

- The plan, as above. In short: 0.1 is installed with `cargo install vigeo
  --locked` from crates.io, with no built programs. The public page is the
  repo's GitHub Pages, and shows the Washington sectional of edition 99 beside
  GDAL's reference tiles, with the tiling page of M13 on the same site for the
  iPhone's timing. The stranger is a workflow on fresh machines, and a helper
  that reads only the README. Windows is tried once. The tile size and the
  tile format, a real Raspberry Pi, an older Node and built programs are left
  for after 0.1. Each push, turning Pages on, each run that deploys the page,
  the publish, the tag with its GitHub release and the "About" box are asked
  for apart, when each comes.

Verified, on the Mac, on 2026-12-21. The steps of the plan ran on the working
tree before each commit. The comparison of the two wasm files and the run of
the tiling page, below, were made afterward, on the committed tree.

- The new tests of the latitude of origin, of `--version`, of the help text
  and of the notice were put into a copy of the old code. Four failed there:
  the one of the latitude ("90.000001 gave Ok"), two of `tests/help.rs`, and
  the one of the notice in `tests/tile.rs`. The third test of `tests/help.rs`
  passed there, because the behavior it holds did not change. All pass on the
  new code. The unit tests of the new module and of the thread refusal have no
  old side: the code they test is new. `--threads 2` in Bun, which stands in
  for Node here, ended with status 2 and that line, and left no file and no
  scratch file, also for a folder output. The body of the new CI step ended
  with exit 0 with `--threads 2`, and a copy of it with `--threads 1` ended
  with exit 1, because the program tiled.
- 66 chart files were tiled by the old program and by the new one: 8 files of
  the sample folders and the 58 in `testdata/current/`. All 66 pairs have the
  same SHA-256, the same exit status 0 and the same error stream, so no file
  gave the sheet notice or a refusal. Edition 98 of the Washington sectional
  gives no notice either, and the same file as the old program gives. This is
  what "No tile byte moves" rests on.
- The eight comparisons with GDAL that CI runs pass: `scripts/compare.sh` for
  the seven charts of the sample set and for the merged pair, each with 52
  tests run and 52 passed, the snapshot test among them. They ran while the
  66-file check ran on the same Mac.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets
  --locked -- -D warnings` are clean, and `cargo test --workspace --locked`
  passes: 289 tests, none failed, 29 ignored, against 277 before. Twelve are
  new: one in `lcc.rs`, two in `main.rs`, five in `sheet.rs`, three in
  `tests/help.rs` and one in `tests/tile.rs`. These are the numbers of the
  runs in steps 1 and 3 of the plan. The same three commands were run again on
  the committed tree at `fa99fa0`, the last commit, on 2026-12-21: `cargo fmt
  --all --check` exit 0, `cargo clippy --workspace --all-targets --locked --
  -D warnings` exit 0 with no warning, and `cargo test --workspace --locked`
  exit 0 with 289 passed, 0 failed, 29 ignored.
- The program for the browser, built again, is a file of 953,471 bytes, where
  it was 949,506. It asks its host for the same 18 calls, read from the file's
  import section. Its function names have the same 124 C-level names and the
  same crate names as the build of 2026-12-18. Under Bun it tiled the
  Baltimore-Washington terminal area chart into the desktop's bytes, SHA-256
  `0ef2a70ab960a34b4ccbf91dd3410b7f83d9e1a1e5730aade0b2126e889c9473`.
- Each of 13 texts in `THIRD-PARTY-NOTICES.md` was held against its source
  file with `diff`, and the diff is empty: the license files of `libm`,
  `weezl`, `miniz_oxide`, `adler2` and `compiler_builtins`, two files of
  Rust's, and six texts of wasi-libc, musl, cloudlibc and dlmalloc. The script
  that does it fails on a copy with one letter changed. The wasi-libc texts
  are from the commit that wasi-sdk 34's tag names, and Rust's own `libc.a` for
  the target holds paths of wasi-sdk 34 and of no other version.
- The nine crates: `cargo publish --workspace --dry-run --locked
  --allow-dirty`, with a made-up token, ended with exit 0, twice, in step 3.
  It packed and built nine crates and uploaded nothing. The same command
  without `--allow-dirty`, also with a made-up token, was run twice on
  committed trees: at `008170d`, and at `fa99fa0`, the last commit that
  changes a crate (what was not yet committed then was CHANGELOG.md,
  CLAUDE.md and three docs, and no package holds them). Both ended with exit
  0, packed and built nine crates and uploaded nothing. The largest package
  is the program's, 1.1 MiB compressed and 2.7 MiB unpacked, and each is
  below the limit of 10 MB that the notes of that step name. Each package holds
  `LICENSE` and `README.md`, and the six crates that have ported code also
  hold `THIRD-PARTY-NOTICES.md`. A package's `LICENSE` and
  `THIRD-PARTY-NOTICES.md` equal the root files, and its `README.md` equals
  the crate's.
  `cargo doc` with warnings denied has no warning. No README has a link
  without a full address. The program built from this tree prints
  `vigeo 0.1.0` and tiled the Washington sectional into the snapshot's bytes,
  243,696,947 bytes with SHA-256
  `ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`. So the
  version number does not reach the tiles.
- `scripts/page.sh` ran, with and without `--libs`. It made a site of 6,877
  files and 464 MB, or 6,880 files and 465 MB with `--libs`, whose tile file
  has the SHA-256 above. It refuses a missing folder, a wasm file that is not
  one, a library whose hash is not the page's, and an unknown option. Ruby's
  web server served the site on the Mac: a request for 16 bytes of the tile
  file gave 206, and a tile of GDAL's gave 200. The SHA-384 of the three
  libraries that unpkg serves equals the hashes in the page. In the Claude
  app's browser pane both maps drew, a `jumpTo` on one map moved the other to
  the same center and zoom, and at 375 by 812 pixels the maps stack. The
  workflow's text parses as YAML.
- The tiling page, in the site that `scripts/page.sh` made again after commit
  `2a7453e`, with a kept copy of the comparison's output and `--wasm
  browser/vigeo.wasm`: 6,877 files and 464 MB, the tile file with the SHA-256
  above, and `out/page/browser/vigeo.wasm` equal (`cmp`) to
  `browser/vigeo.wasm`, 953,471 bytes, the program of 0.1.0. Ruby's web server
  served the repo's root on localhost, and the Claude app's browser pane
  opened `out/page/browser/index.html`. The page said that the browser offers
  it about 2,631 MB of storage. The pane takes no upload of that size, so a
  script gave the Baltimore-Washington terminal area chart (33,445,102 bytes)
  to the page's file input, as in M13. The page ended with "Done.": 146,537,309
  bytes, SHA-256
  `0ef2a70ab960a34b4ccbf91dd3410b7f83d9e1a1e5730aade0b2126e889c9473`, which is
  the desktop's, 56.0 s on one thread, and "The program's memory grew to 18.7
  MB." The program's last line said "zooms 7 to 13, 256-pixel tiles: 3886
  written, 36 empty and skipped, 146.5 MB, 56.0 s on 1 thread, 16.9 MB of
  memory at most". A SHA-256 computed in the page from the stored file equals
  the one the page shows. The save link names the file "Baltimore-Washington
  TAC.pmtiles". The button "Remove the file from this browser" left the page's
  storage empty. The link `../notices/` and the two files there, `LICENSE.txt`
  and `THIRD-PARTY-NOTICES.txt`, answered 200 from the site's folder, and the
  site's `THIRD-PARTY-NOTICES.txt` equals the repo's `THIRD-PARTY-NOTICES.md`
  (`cmp`). The save link was not clicked, and the page was not opened in
  Safari, Firefox or Chrome itself, nor from GitHub Pages.
- The benchmark. `scripts/benchmark.sh 5` was run twice on 2026-12-21. The
  first run took 2,811 s, from 20:50 to 21:37 US Eastern time, with a copy of
  the script. The fastest of five, for the whole sheet into a folder of tiles
  with all cores: viGeo 24.1 s and 95 MB, GDAL 22.9 s and 150 MB. With one
  thread: viGeo 67.0 s and 19 MB, GDAL 66.9 s and 456 MB. The second run took
  1,938 s, from 23:04 to 23:37, with the repo's own script at commit
  `7b0995a`, and ended with exit status 0. With all cores: viGeo 10.7 s and
  99 MB, GDAL 12.5 s and 147 MB. With one thread: viGeo 47.2 s and 19 MB,
  GDAL 46.2 s and 459 MB. In it, each of the twelve table lines is the
  fastest of its five run lines, with the memory of that run. With all cores
  the five runs of viGeo, 10.66 to 11.65 s, and of GDAL, 12.46 to 15.90 s, do
  not overlap. With one thread they do: 47.16 to 66.07 s and 46.21 to
  52.84 s. In both runs each memory figure of the system is within 4 MB of
  the one of 2026-12-01. The two lines that are the same work as M13's own
  runs, the cropped chart into one PMTiles file on the Mac, are, in the
  second run, 37.0 s on one thread against 36.0 s, which is inside the spread
  of M13's three runs, and 7.0 s on 8 threads against 7.2 s, which is 0.2 s
  under their lowest, so a little outside it, each the smallest of five runs.
  In the first run they were 39.7 s and 7.5 s, both inside. A test of the new
  output of the script, with one run for each line, passed: the table has the
  same twelve lines, and each run line has the time and memory of its table
  line.
- The README. `scripts/readme-block.sh install`, `tile` and `sha256` print the
  README's three marked blocks. On scratch copies of the README, each of
  these made it stop with a message: a missing, doubled or misplaced marker,
  an empty block, and a hash that is not a SHA-256. The program was installed
  from the working tree with `cargo install --path crates/cli --locked`:
  17.48 s with the crates already on the disk, and `vigeo --version` printed
  `vigeo 0.1.0`. The example's third line, `vigeo tile "Washington/Washington
  SEC.tif" washington.pmtiles`, was run on the chart file that was already on
  the Mac, the one that `scripts/fetch-sample.sh` pins. It gave 243,696,947
  bytes with the README's SHA-256. A refusal of an existing output, the file
  name rule, the notice with another chart's file standing in for Washington's,
  and Ruby's range answers (206, where Python's `http.server` answers 200 with
  the whole file) were run to put real text into the README. All 41 relative
  links of the README name files that exist.
- The stranger's workflow parses as YAML. The eight scripts of its first
  draft passed `bash -n`, and two of its steps were run by hand with a stub
  for `cargo` and `vigeo`. The step that holds the files against the README,
  as it is in the commit, was run by hand with a stub `vigeo`, a 36-byte
  stand-in for the zip and a link to the real tile file. It passed when the
  README held the stand-in's SHA-256 and failed when it held another, on both
  `sha256sum` and `shasum -a 256`. The step that holds the README against
  what the workflow assumes was run by hand and gave exit 0. The workflow
  itself has never run.

Verified, on GitHub on 2026-12-22, on commit `65f0993`

- Pull request 1, from `claude/m14-release-0.1` into `main`, is open, not a
  draft and not merged. CI ran on it and passed, with all 13 checks. They
  ended between 05:03 and 05:12 UTC on 2026-12-22, which is 00:03 to 00:12 US
  Eastern time. The 13 are: "fmt, clippy, tests"; the eight comparisons with
  GDAL (washington, point-barrow, hawaiian-islands, baltimore-washington-tac,
  enr-l34, new-york, western-aleutian-islands-east and washington+new-york);
  "64-bit Arm Linux, as on a Raspberry Pi"; "Browser build, run in Node";
  "Android build"; and "iOS build". This is the first time that CI saw the
  commits of M14.
- In the job "Browser build, run in Node", the new step "Refuse more than one
  thread in Node" ran and ended with success, and so did "Hold the tiles
  against the snapshot". So the refusal of `--threads` above 1 is now checked
  in Node on GitHub. Before, it ran in Bun only.

Found

- A reader who had only the README, and who knows a shell and no Rust, listed
  29 doubts. Among them: Rust needs a linker, and a C compiler brings one;
  cargo comes with rustup; how to tell that the install ended well; which
  numbers of the last line must be the same on every machine; what a right
  result looks like; and how to get another chart from the FAA. The README
  answers them.
- PROJ 9.8.1, run in the pinned container, refuses a latitude of origin of
  more than 90 degrees in size with `Invalid value for lat_0: |lat_0| should
  be <= 90°`, and accepts 90 and -90. The check is in PROJ's `src/init.cpp`
  at the tag 9.8.1, lines 650 to 657: `if (fabs(PIN->phi0) > M_HALFPI)`. It was
  read afterward with `gh api`. PROJ's command line reads the texts `nan`,
  `NaN`, `inf` and `-inf` as 0 and accepts them, and refuses `1e999`, which
  is infinity. So PROJ's reply to a real not-a-number was not seen. By that
  test a not-a-number is not refused, and viGeo refuses it by its own choice.
  No chart file on the Mac has a latitude of origin that is refused.
- The benchmark's Mac was busy with other work in both runs. In the first the
  load average was 88.95 on eight cores before the start, 31.16 just before
  it and 12.55 at the end. The five runs of one line are up to 3.70 times
  apart (65.27 to 241.76 s for the whole sheet on one thread). GDAL's own two
  lines are 9.05 s and 17.32 s slower than on 2026-12-01, though GDAL did not
  change, and viGeo's two lines for a folder did not get faster where its
  lines for one PMTiles file did. So the first run does not tell which
  program is faster in time. In the second the load average was 19.41 at the
  launch and 7.60 at the end, and the five runs of one line are up to 2.26
  times apart (16.22 to 36.62 s for the whole sheet into one PMTiles file on
  8 threads). GDAL's two lines are 1.43 s and 3.35 s faster than on
  2026-12-01, and 10.48 s and 20.67 s faster than in the first run, with the
  same program. What moved them is not known. The second run shows viGeo
  faster with all cores, 10.66 s against 12.46, with no overlap of the five
  runs. The two sets of five were made one after the other, and what the Mac
  did between them is not known. With one thread the runs overlap, and the
  run does not tell which is faster. viGeo's line for one PMTiles file on 8
  threads is 1.71 s slower than in the first run, and why is not known. The
  README holds the second run, by the rule that Claude set before any second
  run: take the run that started at the lower one-minute load, which is
  19.41 against 29.98. The memory is steady.
- Ruby's web server answers a request for a part of a file with 206, and
  Python's `http.server` answers with 200 and the whole file, so the README
  names Ruby's for the viewer. GitHub's file server for release files answers a
  range request with 206 and sends no `Access-Control-Allow-Origin` header, so
  a web page cannot read a release file in place.
- The plan's research read these with `gh` on 2026-12-21, and this step did
  not read them again: GitHub's "Latest" label is on the sample release
  `sample-chart-washington-99`, GitHub Pages is off for the repo, and the
  repo's "About" box has no description, no homepage and no topics.

Not checked

- The two workflows `page.yml` and `stranger.yml`, which have never run on
  GitHub. Whether the deploy job is skipped when the build job is, is not
  known: `page.yml` has the same condition on both.
- Whether a newer stable Rust than 1.100.1 gives the same bytes. Only 1.100.1
  built viGeo, on the Mac and in CI. The lowest Rust that builds it is 1.88 by
  reading, and no older Rust was run. `rust-version = "1.100"` was not tried
  against an older Rust, and the words of Cargo's refusal were not seen.
  Whether `cargo install --git` keeps the machine's Rust, in place of the
  repo's `rust-toolchain.toml`, was not verified. The stranger's first run
  shows these.
- Anything on Windows. An install on a machine without a C compiler.
- The `curl` and `unzip` lines of the README's example on the Mac: fetching the
  zip is a download. The zip's SHA-256 in the README is GitHub's own record of
  the release file, and no download was held against it.
- The public page on the web: whether a file of 244 MB in a site of 0.47 GB
  deploys to GitHub Pages within 10 minutes; byte ranges from Pages in Safari
  and in Firefox; a drag, a wheel zoom, the + and − buttons and a touch screen
  (the pane was hidden, and animations do not run in it); the tiling page of
  the site in Safari, Firefox or Chrome itself and from GitHub Pages, and its
  save link, which was not clicked. Two links of the page were written
  from memory and not opened: pmtiles.js's license file, and the FAA's page of
  the VFR charts (a plain request to the FAA's page gave 200 later, in the
  README's check). The page's two libraries, MapLibre GL JS and pmtiles.js,
  are not in `THIRD-PARTY-NOTICES.md`: the page links to their licenses.
- The iPhone's time and memory. Whether an iPhone's Safari gives a page about
  490 MB of private storage is not known.
- The benchmark on a quiet Mac. The rule for a repeat, set before any second
  run, was that all three load averages be below 4. They never were: after the
  first run the lowest one-minute load noted was 10.98, at 21:42, and the test
  of the script's new output ran at 31 to 40. The owner said "Yes, run it
  again". At 23:00 the load averages were 20.02, 29.63 and 37.26, so the run
  was not started, and he was told. He said "run it now", so the second run
  was made at the load there was. In it the lowest one-minute load noted was
  6.45, at 23:32, and the lowest five- and fifteen-minute figures were 9.73
  and 14.22. So no benchmark has been made on a quiet Mac.
- Whether docs.rs builds the eight libraries with its newer compiler. What
  crates.io shows for a crate: its pages answer a plain `curl` with 403, and
  its rendering was read in its source.
- `scripts/page.sh` and `scripts/readme-block.sh` on Linux. Both ran on the
  Mac's Bash 3.2 and BSD `awk` only.
- In the notices: the part of `mul.rs` after its first 40 lines and of musl's
  `log10.c` after its first 40 lines were not read for further notices; the
  headers of wasi-libc's own files were not read; the lists of what the
  program holds come from function names, so a part that gave only data would
  not show; and that the wasi-libc source is exactly the commit that the tag
  names rests on the tag and on strings in the library, not on a build. The
  names were compared again for the build of 2026-12-21, and not the lists'
  texts.
- The dry run at the commit that is pushed, which may not be `fa99fa0`.
  `docs/release.md` has it again at the pushed commit, before the publish.
- Edition 100, and whether all 56 charts' sheets and boundaries hold on it.
  The sheet notice was seen only with another chart's file in place of the
  right one, and with a scratch copy whose `sheet` line had a corner changed.

### M13 Other platforms

The program builds for a web browser and runs there, and its projections now
give the same bits on every platform that was tried. It is finished, and the
milestone's "done when" is met: all targets build in CI, and the outputs
match on one chart. The code is in nine commits, `1d48393` to `a143e69`,
made on 2026-12-18, and three commits of docs follow them, `148fd21` to
`3739015`. All twelve were pushed to `main` on 2026-12-18, when the owner
said "Yes, push". CI passed on that push, with all 13 jobs, in run
50408602332 on commit `3739015`. The four new jobs, for the browser, for Arm
Linux, for Android and for iOS, ran there for the first time. Washington,
tiled in Node from the browser's build and tiled on GitHub's Arm machine,
passes the snapshot test, and the file from Node has the desktop's SHA-256.
One part of the plan is still open: time and memory on a real phone and on
a real Raspberry Pi.

The owner accepted the plan on 2026-12-17. It has two main parts.
The first is that the program gives the same bytes on every platform. The
standard library's math functions come from each system's own math library,
and they give other last digits. So `crates/proj` has math functions of its
own, copied from the `libm` crate, and its projections work out the math of a
latitude once for a row of pixels. The second is the browser: the program as
it is, built for `wasm32-wasip1`, with a small JavaScript host of our own for
its files and its clock, and one bare page.
[docs/platforms.md](docs/platforms.md) has the targets, what was compared, the
times and the memory.

Added

- `crates/proj/src/math/`: twenty files copied from the `libm` crate, version
  0.2.16, for the twelve functions that the projections call (`sin`, `cos`,
  `tan`, `atan`, `atan2`, `asinh`, `atanh`, `sinh`, `exp`, `log`, `pow` and
  `hypot`) and what those call. Each file has the origin header and the
  notice of the file it comes from, and `THIRD-PARTY-NOTICES.md` has the
  `libm` entry, in the same commit. `tests.rs` holds a table of the crate's
  own results for each of 15 functions. There is no new dependency, in the
  program or in the tests.
- `crates/proj/tests/same_bits.rs`: fixed grids of positions are worked out
  with the projections, and the bits of every result are boiled down to
  three numbers that the test holds. The grids have 76 Lambert Conformal
  Conic cones, 252,928 positions each way, and 114,069 positions for Web
  Mercator alone. The test needs no chart and starts no thread.
- `browser/host.js`, the host of the program for the wasm target. It answers
  the 18 calls that the program asks for, and three more that Rust's test
  programs ask for. No file is held in memory.
- `browser/worker.js`, which runs the program for a page, in a worker. The
  chart is the file that the user picked, read through a window of 1 MB. The
  output and the scratch file are in the page's private storage. The worker
  works out the output's SHA-256 itself.
- `browser/run.mjs`, the same host with real files in Node, which is also the
  runner that cargo uses for tests in wasm.
- `browser/index.html`, a bare page: pick a chart, see the program's own
  lines, save the PMTiles file. It shows the size, the SHA-256, the time and
  the size that the program's memory grew to. It says why when the browser
  cannot run it. It states that the tiles are not for navigation.
- `browser/package.json` and `scripts/browser.sh`, which builds
  `browser/vigeo.wasm` and, given arguments, runs it in Node. Git ignores
  that file.
- Four jobs in `.github/workflows/ci.yml`. `browser` builds the library
  crates for `wasm32-unknown-unknown` and the program for `wasm32-wasip1`,
  runs the tests of `vigeo-proj` in wasm, tiles the Washington sectional in
  Node and holds the tiles against the snapshot. `pi` runs all the tests on
  GitHub's Arm Linux machine, then tiles Washington and holds it against the
  snapshot. `android` and `ios` build and link the whole program, and run
  nothing. The Android job links with the NDK's clang for API level 21. That
  level is Claude's choice, not the owner's. Rust's page for the target names
  no lowest level.
- `docs/platforms.md`.

Changed

- The projections keep the last value that they worked out, with the bits of
  the number it came from: the Lambert Conformal Conic forward step keeps the
  cone's radius for the last latitude, and the Web Mercator inverse step
  keeps the latitude for the last `y`. A point with the same bits takes it.
  This is no approximation. M9 had left the projection math alone, because a
  shortcut would have cost the match with GDAL, and this is not one.
- `crates/tiles` measures a pixel's size with a square root. It called
  `hypot`, whose last digits differ from one system to the next.
- `sqrt` and `abs` are not changed. They stay the standard library's, and
  both are exact everywhere.
- The copy reads its tables with bounds checks, where the crate has `unsafe`
  code. It leaves out the statements that only raise floating-point flags,
  and the part for angles of about 1.6 million radians and more, where `sin`,
  `cos` and `tan` give not-a-number. The projections refuse such angles
  before they call these functions.
- `docs/comparison.md`, `docs/speed.md`, `docs/crates.md`,
  `docs/chart-cycle.md` and the README got dated notes where a sentence of an
  earlier milestone is no longer so. The README has a part on the browser.
  After CI ran on 2026-12-18, the notes and the entry that said "not checked
  until CI runs" were brought up to what CI showed.
- Three comments said "Node 22 or later": in `browser/run.mjs`,
  `scripts/browser.sh` and `.github/workflows/ci.yml`. Only Node v24.24.0 ran
  the file, on GitHub, so they now say that Node 24 ran it and that an older
  Node was not tried. Comments only: no code and no command changed.

Decided, by the owner on 2026-12-17

- The plan: "Yes, as recommended". The program as it is for the browser, with
  a host of our own, and not a library with a second front end.
- The same bytes on every platform, by the two changes together.
- Our own copy of the parts of `libm` that viGeo needs, in place of the
  crate as a dependency: "Yes, use the copy". He had first accepted the crate,
  and then found it big for twelve functions: 146 files and 19,676 lines.
- Two downloads to the Mac, from Rust's server: the standard library for
  `wasm32-wasip1` and for `wasm32-unknown-unknown`, 24.4 MB and 23.0 MB as
  Rust's server gave them on 2026-12-16.
- The devices for the timings: an iPhone 13 Pro Max and the simulators of
  Xcode 27.3. He named no Raspberry Pi and no Android phone.
- Still open, and it needs a go of its own: a public page on https for the
  iPhone. The owner did not answer that question on 2026-12-18. It is
  proposed for M14, and it is not decided.

Verified, on the Mac unless it says otherwise

- The copy gives the crate's bits, for 15 functions, on at least 20 million
  inputs each, with no result of other bits. This was done once, in a scratch
  crate outside the repo that used the crate's source. And the positions of
  every top-zoom tile of the 54 charts of the planning measurement, worked
  out with the copy, have the checksums that were saved from the crate: 54 of
  54 charts.
- The 56 charts of the published set, release `charts-2026-10-29-5`, were
  tiled again with the new code and held against the published files by
  SHA-256. 56 of 56 are the same on the Mac, in 623 s for the set, and 56 of
  56 on Linux on Arm, with Rust's target `aarch64-unknown-linux-musl` in
  GDAL's container with no network, in 1,315 s.
- `same_bits.rs` gives the same three numbers on the Mac, in a debug build and
  in a release build, on Linux on Arm, and in wasm, run by Bun 1.4.4 with the
  host as cargo's runner. In wasm the tests of `crates/proj` all pass: 22 unit
  tests, the 9 tests against PROJ and the 3 of `same_bits.rs`.
- The test can fail. Each of the twelve functions was taken from the standard
  library again, one at a time, in scratch, on the Mac, and each time at least
  one of the three numbers changed. This was not tried on Linux.
- The row-wise change moves no bit. The test gives the same numbers with it
  and without it, and all 56 files keep their bytes.
- The Washington sectional, with `vigeo tile`, 8 cores, three runs each on
  2026-12-18, with browsers open: before M13's first commit the smallest was
  59.7 s on one thread and 12.3 s on 8 threads. After step 1 of M13 it is
  36.0 s and 7.2 s. The file is the same, 243,696,947 bytes, and the memory
  the same within the noise. [docs/speed.md](docs/speed.md) has all the runs.
- The program builds for `wasm32-wasip1` with no change to its code, as a
  file of 949,506 bytes that asks its host for 18 calls. The eight library
  crates build for `wasm32-unknown-unknown`.
- The program in wasm writes the desktop's bytes, the same size and the same
  SHA-256, on the Baltimore-Washington terminal area chart and on the
  Washington sectional. For Washington: 53.6 s in Bun 1.4.4, 59.5 s in Chrome
  159, 53.0 s in Safari 27.3 and 69.6 s in Firefox 140. In Safari in Xcode's
  simulator (iPhone 18 Pro, iOS 27.3) the terminal area chart took 45.7 s and
  Washington 54.9 s. The same Mac takes 36.0 s for Washington on one thread as
  a normal program. The memory that the program grew to was 21,692,416 bytes
  for Washington and 18,743,296 for the terminal area chart. The simulator
  runs on the Mac's processor, so its times are not a phone's.
- The page itself was driven in the Claude app's browser pane: a run of the
  terminal area chart, a real pick of a small file that is not a chart, the
  save link, the Remove button, the offer of a file that an earlier visit
  left, the removal of what a broken-off run left, and the messages where the
  page cannot work. In Safari in the simulator a real pick of the terminal
  area chart through the Files picker gave the desktop's SHA-256 in 32.4 s,
  while eight comparisons ran on the Mac, and the Remove button emptied the
  storage. The file picker was not used in Chrome, Safari or Firefox on the
  Mac: a scratch page that is not in the repo started the same worker there.
- The read-ahead window of 1 MB: the terminal area chart took 34.1 s with it
  and 40.9 s without it, in the app's browser pane, with the same bytes.
- The commands of the CI jobs, tried on the Mac: the library crates' build
  for `wasm32-unknown-unknown`; the `pi` job's commands, natively, with
  Washington on 8 threads in 7.3 s and 104.8 MB at most by the program's
  count, in the snapshot's bytes; and the `browser` job's commands, with Bun
  in Node's place. The snapshot test passes on Washington's file. It fails, as
  it must, on that file with one bit changed, and it names tile 11/575/778,
  and on tiles of 512 pixels, where 5,039 tiles are gone and 1,828 changed.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets
  --locked -- -D warnings` are clean, and `cargo test --workspace --locked`
  passes: 277 tests, none failed, 29 ignored.
- The eight comparisons with GDAL that CI runs pass on the Mac, with 52 tests
  each: the seven charts of the sample set and the merged pair. With the new
  math the terminal area chart's `positions` line on the Mac is 3.065e-10 at
  -8608000 4600000, which was Linux's line before, and Washington's is as it
  was, 2.601e-10 at -8180000 4320000.
- The page was opened from the server of the README's command, in the app's
  browser pane. A file that is not a chart went through the worker, the host
  and the program there, and the program gave its own message.

Verified, on GitHub on 2026-12-18, on commit 3739015

- CI passed, with all 13 jobs: `check`, the eight `compare` jobs, `browser`,
  `pi`, `android` and `ios`. Run 50408602332 ran from 23:14:44 to 23:24:28
  UTC, and took 9 min 44 s. The run before it, 50347643023 on `ff7be02`,
  had nine jobs and took 8 min 29 s. In both the longest job is the merged
  pair's comparison, 9 min 35 s now and 8 min 22 s before. Each of the four
  new jobs ended before it, and together they took 4 min 37 s of machine
  time.
- The machines, from the logs. `ubuntu-latest` was the image `ubuntu-26.04`,
  version 20261214.36.1, on x86-64. `ubuntu-24.04-arm` was an image of
  version 20261213.212.1. `macos-latest` was `macos-26-arm64`, version
  20261207.0551.1. The plan had read Ubuntu 24.04 with Node 22.23.5 for
  `ubuntu-latest`, and that did not apply.
- `check`, 1 min 14 s, on x86-64 Linux with the toolchain
  `1.100.1-x86_64-unknown-linux-gnu`: formatting, clippy and all the tests
  pass. The three tests of `same_bits.rs` pass there, so x86-64 gives the same
  three numbers as the Mac, Linux on Arm and wasm.
- `pi`, 1 min 19 s: `rustup` is on the image, and it installed
  `1.100.1-aarch64-unknown-linux-gnu`, so this is Linux on Arm with glibc,
  where the check on the Mac in a container was musl. `cargo test --workspace
  --locked` passes, with the 22, 9 and 3 tests of `vigeo-proj`. Washington,
  tiled with the program's own settings: "6866 written, 253 empty and
  skipped, 243.7 MB, 12.2 s on 4 threads, 56.9 MB of memory at most". The
  snapshot test `the_same_tiles_as_the_snapshot` passes. This machine stood
  in for a Raspberry Pi, and it is not one.
- `browser`, 2 min 21 s, with Node v24.24.0. The library crates build for
  `wasm32-unknown-unknown`, and the program for `wasm32-wasip1`. The tests of
  `vigeo-proj` run in wasm with `browser/run.mjs` as the runner: the 22 unit
  tests, the 9 tests against PROJ and the 3 of `same_bits.rs` pass.
  Washington, tiled in Node with our host: "6866 written, 253 empty and
  skipped, 243.7 MB, 103.0 s on 1 thread, 19.5 MB of memory at most". The
  file's `sha256sum` is
  `ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`, the
  desktop's, and the snapshot test passes on it. The chart came from the cache
  that the Washington `compare` job keeps.
- `android`, 25 s: the build and the link pass. `file` says "ELF 64-bit LSB
  pie executable, ARM aarch64, version 1 (SYSV), dynamically linked,
  interpreter /system/bin/linker64, for Android 21, built by NDK r27d
  (13750724), not stripped". Nothing ran.
- `ios`, 32 s: the build and the link pass. `file` says "Mach-O 64-bit
  executable arm64". Nothing ran.
- The `positions` line of each of seven charts, in the `compare` jobs, is
  the Mac's line of 2026-12-18 with the same code, digit for digit.
  Washington: 2.601e-10 at -8180000 4320000. Point Barrow: 1.699e-10 at
  -16200000 10320000. Hawaiian Islands: 1.514e-10 at -17425000 2250000.
  Terminal area chart: 3.065e-10 at -8608000 4600000. L-34: 1.389e-10 at
  -8075000 4600000. New York: 2.535e-10 at -8575000 4975000. Western
  Aleutian Islands East: 1.664e-10 at 20820000 6660000. In CI the reference
  positions are the repo's saved files, the same on both machines. The
  `pixels` lines of Washington (869,916 of 449,970,176, in 292 tiles) and of
  the terminal area chart (685,687 of 254,672,896, in 211 tiles) are those
  that `docs/comparison.md` already has for GDAL's x86-64 build.

Found

- The `positions` lines on GitHub are the Mac's since M13. In run
  50347643023, with the code from before M13 and the same saved reference
  file, Washington's line on GitHub was 2.201e-10 at -8640000 4320000, where
  the Mac had 2.601e-10 at -8180000 4320000. So before M13 viGeo's own
  positions had other bits on x86-64 Linux than on the Mac. This answers, for
  CI, the second of the two possibilities in "Not accounted for" in
  `docs/comparison.md`. It does not rule out the first: that GDAL's x86-64
  build on a real processor prints other last digits than it does emulated.
  The line that note is about, 2.074e-10 at -8640000 4260000, is from the
  cycle's manifest, where GDAL's reference is made fresh, and no run of the
  cycle has made a manifest since M13.
- `ubuntu-latest` is Ubuntu 26.04 and not 24.04, so `browser` and `android`
  ran there, and Node there is v24.24.0. Node 22 was never tried.
- The difference between macOS and Linux in viGeo's own positions is larger
  than `docs/comparison.md` had. With the standard library's functions, of
  17,981,600 sampled positions of the Washington sheet, 3,042,324 (16.919
  percent) had other bits on Linux, and the largest difference was 1.346e-10
  of a chart pixel. For the 54 charts then in the set, in every one of 408,972
  top-zoom tiles at least one position had other bits. The earlier note had
  6.9e-11, from 1,728 positions.
- Ten of the 48.2 billion column and row values of the 54 charts lie within
  1e-10 of a chart pixel from the value where the chart pixel changes. The
  closest, on the Cincinnati sheet, is 5.46e-12. So that no tile differed
  between the platforms was luck with this edition, not a property of the
  program.
- With the `libm` crate in a scratch copy, one position of the 54 charts
  takes another chart pixel than with the standard library on the Mac:
  Bethel, tile 11/80/569, column 81, row 210, from chart line 5691 to 5692.
  Both chart pixels hold the same palette byte, so no tile changed. The
  repo's copy gives the crate's positions, so the same holds for it.
- The first form of the test of the bits did not notice the logarithm taken
  from the standard library again, because a cone calls `log` only when it is
  set up and the Mac's `ln` gave the copy's bits for every cone of the first
  56. Twenty wide cones were added, and 8 of them give other bits then.
- The program has one thread in wasm: `--threads` above 1 fails there with a
  panic, "failed to spawn thread". The host offers no folder, so an output
  that is a folder fails with os error 58.
- A missing chart gives the program's own message in wasm, with the error
  number 44 where the desktop's is 2. `vigeo charts` and `vigeo info` print
  the same in wasm as on the desktop.
- In the simulator's Safari the page's storage line said 1,074 MB used while
  the page's storage was empty, and 1,611 MB after one more run whose file was
  removed. It is the browser's own estimate, `navigator.storage.estimate()`,
  which did not follow the removals. In the app's browser pane the line went
  back to 0 MB after a removal.
- GitHub's Arm machine is not a Raspberry Pi. It has the same kind of
  processor and system, and its numbers stood in for a Pi's: Washington took
  12.2 s on 4 threads and the program held 56.9 MB at most.

Not checked

- An older Node. Only Node v24.24.0 ran `browser/run.mjs`, on GitHub. Node 22
  was never tried, and neither is the form of `scripts/browser.sh` with
  arguments: the Mac has no Node, and the `browser` job runs
  `node browser/run.mjs` itself.
- The Android program and the iOS program, run. Both build and link, and
  nothing ran.
- The Arm machine's memory and disk. The program took 4 threads there. The 16
  GB and the 14 GB are from GitHub's documentation.
- More than Washington on the Arm machine and in Node on GitHub. The 56
  charts of the published set were tiled again on the Mac and on Linux on Arm
  in a container only. No run of the cycle has made a manifest since M13, so
  the cycle's own `positions` line for Washington was not made again with the
  new math. Whether GDAL's x86-64 build on a real processor prints other last
  digits than it does emulated is not known.
- A phone, a real Raspberry Pi and an Android phone: none was timed. GitHub's
  Arm machine gave a time and a memory for Washington, and it is not a Pi. The
  iPhone 13 Pro Max needs a public page on https, which is open. Whether an
  iPhone's Safari gives a page about 490 MB of private storage, and lets it
  run for minutes, is not known. That need is worked out from the sizes of the
  tile file and its scratch file, and was not measured.
- The browser's own process: its memory was not measured. Only the memory
  that the program grew to was. Old versions of the browsers were not tried.
  Only two charts were tiled in wasm on the Mac, and Washington in Node on
  GitHub.
- The speed of the row-wise change on Linux. It was timed on the Mac only, and
  the Arm machine's 12.2 s is one number with no run from before the change.

Not in this milestone

- An app for iOS or Android, bindings for Swift, Kotlin or JavaScript, a
  library call that tiles a chart, threads in the browser, 32-bit systems,
  Windows, and the tile size and the tile format.

### M12 Chart cycle automation, second block

The second block: the other 49 sectionals, in groups. It is finished, and
with it M12, since a run of the cycle on the schedule published the complete
set of fifty-six charts on 2026-12-18. The comparison has been made ready for
them, and six groups have their boundaries. The first, of five, is Charlotte,
Cincinnati, Detroit, Atlanta and Jacksonville, and the owner accepted it on
2026-12-03. The second, of nine, is Halifax, Montreal, Lake Huron, Green Bay,
Chicago, St. Louis, Memphis, New Orleans and Miami, and the owner accepted it
on 2026-12-04. He said that day to push both groups, which put fourteen
charts into the cycle on GitHub. The third, of ten, is Omaha, Kansas City,
Wichita, Dallas-Ft Worth, Houston, San Antonio, Brownsville, Cheyenne, Twin
Cities and Billings, and the owner accepted it on 2026-12-04. He decided two
more things that day. The pixel check lets a pixel at full detail differ when
the test proves that it is a tie, as Kansas City's one pixel is. And five
places on Montreal and Lake Huron are cut straight, which changed those two
boundaries. All ten charts of the group pass every check on the Mac. The
group, the tie rule and the two boundaries were pushed on 2026-12-04, and CI
passed on that push. GitHub then had thirty charts. A run of the cycle on
the schedule tiled and compared all thirty on 2026-12-05, and published them
as the release `charts-2026-10-29-2`. The fourth, of eleven, is Great Falls,
Seattle, Klamath Falls, San Francisco, Los Angeles, Las Vegas, Salt Lake
City, Denver, Albuquerque, Phoenix and El Paso, measured on 2026-12-05. With
it come nine more places cut straight, on seven sheets of the first four
groups, and a change to the cut-outs of twenty-two charts, so that they keep
within a pixel and a half of the measured cut at the ends of their sides.
Fifteen of those twenty-two are boundaries that the owner had accepted. He
accepted the fourth group and both changes on 2026-12-05, and they were
pushed that day, at 19:32 UTC, when he said so. CI passed on that push.
GitHub then had forty-one charts. A run of the cycle on the schedule at
22:42 UTC tiled and compared all forty-one, with the publishing job that
takes one chart at a time, and published them as the release
`charts-2026-10-29-3`. The fifth, of thirteen, is Cape Lisburne, Nome,
Fairbanks, Dawson, Bethel, McGrath, Anchorage, Seward, Juneau, Ketchikan,
Kodiak, Cold Bay and Dutch Harbor, the Alaska sectionals, measured on the
files of edition 99. With it come new east sides for the Phoenix and El Paso
sectionals, which the owner accepted on 2026-12-05 with the fourth group:
they were measured again on 2026-12-15, because pale gray shading that lies
past the land's tint was kept as chart. All fifteen charts pass every check
on the Mac. The owner accepted the group and the two new east sides on
2026-12-15. They were pushed that day, at 16:45 UTC, when he said so. CI
passed on that push. GitHub then had fifty-four charts. No run on the
schedule came after the push, and the last had started at 07:40 UTC. A run
of the cycle was started by hand at 20:50 UTC, when the owner said so. It
tiled and compared all fifty-four, with the publishing job that takes one
chart at a time, and published them as the release `charts-2026-10-29-4`.
The sixth is the last sectional: the Western Aleutian Islands sectional,
which is two charts, West and East, in one zip file. East lies across the
180° meridian, and the program did not take such a chart before. Both were
measured on the files of edition 99 on 2026-12-16, and the code that lets
the program tile, compare and describe East is in six commits. Five of
them, the code and GDAL's scripts, were pushed on 2026-12-18 with the
owner's go. The owner accepted the two boundaries on 2026-12-16. East also
joined the sample set, by the owner's decision of 2026-12-16, with every
check of its own, and the scripts of the cycle ran for both charts on this
Mac, in a set of fifty-six. The rest, with the two charts, East's place in
the sample set and the docs, was pushed on 2026-12-18, at 03:49 UTC, when
he said so: eleven commits, b65ef28..dab6715. CI passed on that push, and
East's job there was the first run of East on GitHub. GitHub then had
fifty-six charts. A run of the cycle on the schedule started at 10:32 UTC
the same day. It tiled and compared all fifty-six, with the publishing job
that takes one chart at a time, and published them as the release
`charts-2026-10-29-5`. That is M12's "done when": a scheduled run
publishes a complete set. Its second part, that a failed comparison
blocks publishing, was shown in the first block, with runs made to fail on
purpose.

Added

- A boundary for each of the Charlotte, Cincinnati, Detroit, Atlanta and
  Jacksonville sectionals, measured on the files of edition 99. Each has a
  west and a south limit on its border lines, and cut-outs for what else
  its sheet has: the blank paper along the north and east edges, the
  legend, tables and scale bars above Atlanta's frame line, and
  Jacksonville's two insets.
  Each has a `served` and a `sheet` line as well.
- A boundary for each of the Halifax, Montreal, Lake Huron, Green Bay,
  Chicago, St. Louis, Memphis, New Orleans and Miami sectionals, measured
  on 2026-12-03 on the files of edition 99. Each has a west and a south
  limit on its border lines, and cut-outs for what else its sheet has:
  the blank paper along the north and east edges of Halifax, Montreal, Lake
  Huron and Green Bay, along the east edge of St. Louis and along the north
  edge of Memphis; the tables, notes and scale bars above Chicago's frame
  line, and its blank paper on the east; and the Eglin and Valparaiso
  diagram on New Orleans, which is cut out as an inset. Miami has a north
  limit on 28°30'N as well, and its body is not a rectangle: east of 82°W
  it ends at a frame line, with notes and small diagrams above it that are
  cut out, and the blank paper on the east goes too.
  Each has a `served` and a `sheet` line as well, so `vigeo charts` lists
  twenty charts now, and the cycle takes twenty.
- 83 places measured on the first five sheets, for the boundary check: 45
  that must be gone and 38 that must be there.
- 145 places measured on the nine sheets of the second group: 76 that must
  be gone and 69 that must be there.
- `docs/cropping.md` says how a sheet is measured: what counts as paper, how
  a border line is looked for, how the edge of the chart's tint is found on
  a side without one, and how an inset's frame is.
- `docs/cropping.md` says what the second group added to the measuring:
  print that stands in the blank paper, an inset's black line of two to
  eight pixels, a panel that lies turned, a frame line that slants, and a
  border line along a part of the body.
- A boundary for each of the Omaha, Kansas City, Wichita, Dallas-Ft Worth,
  Houston, San Antonio, Brownsville, Cheyenne, Twin Cities and Billings
  sectionals, measured on 2026-12-04 on the files of edition 99. Each has a
  west limit on its border line. Eight have a south limit on theirs. Twin
  Cities and Billings have none: their bodies end at a black frame line, and
  a second cut-out takes away all that lies south of it. Each has a cut-out
  for the blank paper along the north and east edges, but for Brownsville's,
  which is on the north edge only. Each has a `served` and a `sheet` line as
  well, so `vigeo charts` lists thirty charts now, and the cycle takes
  thirty.
- 151 places measured on the ten sheets of the third group: 75 that must be
  gone and 76 that must be there.
- `docs/cropping.md` says what the third group added to the measuring: a
  frame line along the south, which has its paper under it where a frame
  line along the top has it above, and a band that lies over the tint's
  edge, which is cut straight across by hand over a stretch named for it.
- A rule for ties in the pixel check, decided by the owner on 2026-12-04. A
  differing pixel at full detail passes when the test proves that it is a
  tie: its center falls within the position tolerance of the line between
  two chart pixels, and both programs' colors are those of chart pixels
  that meet at that line. At most 8 pixels of a chart may be ties, a number
  that is not the owner's. The pixels that are averaged from a tie are
  passed over at the lower zooms. A merged set has no such allowance. The
  rule has 22 tests of its own, which need no chart and run with the plain
  `cargo test`. `docs/comparison.md` tells it.
- A boundary for each of the Great Falls, Seattle, Klamath Falls, San
  Francisco, Los Angeles, Las Vegas, Salt Lake City, Denver, Albuquerque,
  Phoenix and El Paso sectionals, measured on 2026-12-05 on the files of
  edition 99. Klamath Falls, Albuquerque and El Paso have a west and a south
  limit on their border lines, and a cut-out for the blank paper along the
  north and east edges. Salt Lake City has the two limits and no cut-out: it
  is printed to the first row and the last column. Great Falls, Seattle and
  Denver have a west limit and no south limit: their bodies end at a frame
  line along the south. They have a cut-out for the blank paper along the
  north and east edges, and a second that takes away all that lies south of
  the frame line. Las Vegas has a west limit, no south limit and that second
  cut-out only. San Francisco has a west and a south limit, and a cut-out
  for what lies north of its frame line, which slants. Los Angeles has a
  frame line that slants too, a west border line that shows on a part of the
  side only, and two panels in the corners of its sheet, the Legend and the
  Los Angeles Basin, which are cut out as well. Phoenix has a west limit and
  a frame line along the north that slants, and no border line and no frame
  line along the south: the chart is printed to an edge of its own there,
  and a cut-out takes away the blank paper under it. Each has a `served` and
  a `sheet` line as well, so `vigeo charts` lists forty-one charts now, and
  the cycle takes forty-one.
- 170 places measured on the eleven sheets of the fourth group: 85 that must
  be gone and 85 that must be there. Twin Cities has one more that must be
  there, in the ground that its straight cut now keeps.
- `docs/cropping.md` says what the fourth group added to the measuring: a
  south side without a border line, a frame line along the north that
  slants, a border line along a part of a side, panels in the corners of a
  sheet, a frame line along the south on four more sheets, and three kinds
  of stretch that are named by hand. It tells the searches for steps out of
  the tint, and the check of the cut-outs against the measured cut.
- A boundary for each of the Cape Lisburne, Nome, Fairbanks, Dawson, Bethel,
  McGrath, Anchorage, Seward, Juneau, Ketchikan, Kodiak, Cold Bay and Dutch
  Harbor sectionals, measured on the files of edition 99. Cape Lisburne,
  Nome, Fairbanks, Dawson, McGrath, Anchorage, Juneau, Ketchikan, Kodiak and
  Dutch Harbor have a west and a south limit on their border lines. Bethel,
  Seward and Cold Bay have a west limit and no south limit: their bodies end
  at a frame line along the south, which has a step on Seward, and a second
  cut-out takes away all that lies south of it. Each has a cut-out for the
  blank paper along the north and east edges (Dawson's on the east only) and
  for what else its sheet has: a panel on Nome, an inset and two panels on
  Juneau, an inset on Ketchikan, a panel on Kodiak and two insets on Dutch
  Harbor. Four west limits lie on a half degree: Cape Lisburne's, Nome's,
  Anchorage's and Seward's. Each has a `served` and a `sheet` line as well,
  so `vigeo charts` lists fifty-four charts now, and the cycle takes
  fifty-four.
- 302 places measured on the thirteen sheets of the fifth group: 171 that
  must be gone and 131 that must be there.
- The east sides of the Phoenix and El Paso sectionals, measured again on
  2026-12-15 with the tint's own edge, where pale gray shading is printed on
  past the land's tint. Phoenix has two stretches, rows 661 to 1045 and 1086
  to 12042: they cut away 78,690 non-paper pixels that the boundary before
  kept, and keep 79 that it cut away. El Paso has one, rows 5600 to 6600:
  8,971 cut away and none kept. Between Phoenix's stretches, rows 1046 to
  1085, the cut still follows a yellow city area. Phoenix's cut-out for the
  north and east has 127 corners, where it had 272, and El Paso's has 201,
  where it had 211. Four of Phoenix's places, along the east edge, are
  others than before. The owner accepted both boundaries on 2026-12-05. He
  accepted the new east sides on 2026-12-15, with the fifth group.
- `docs/cropping.md` says what the fifth group added to the measuring: the
  tint's own sharp edge where shading and white ground are printed past the
  land, white ground at the sheet's edge, a line carried on from the lines
  beside it, patches of land that reach out, three frame lines along the
  south and one with a step, panels found by their frame, and the places cut
  straight. It tells what is left as measured, and the same check of the
  cut-outs against the measured cut on the thirteen sheets and on Phoenix
  and El Paso: 7,813 corners on 28 sides of 15 sheets, the largest distance
  1.500 pixels on the sheet and 1.498 as the program applies it, and no
  corner over a pixel and a half.
- `scripts/cycle-publish.sh <tag>`, which fills a draft release with a set's
  tile files, one chart at a time. For each chart of `editions.json` it
  takes the chart's artifact, `tiles-<chart>`, from the run with `gh run
  download`. The artifact must hold `<chart>.pmtiles` and `<chart>.json` and
  nothing else. It holds them against the FAA's answer with
  `scripts/cycle-manifest.sh --chart`, uploads the tile file and deletes it.
  When every chart is in, it writes the manifest with `--entries` and
  uploads it last. It needs `gh` and the artifacts of a run, so it is for
  the workflow only.
- Two new ways to call `scripts/cycle-manifest.sh`. `--chart <chart>` holds
  one chart's entry and tile file against the FAA's answer, with the same
  checks, and does no more. `--entries` does what the way with no argument
  does, but looks only at the entries, and not at the tile files, which are
  gone in a set that was taken one at a time. A tile file that belongs to no
  chart still fails. With no argument the script does what it did, and
  writes the same bytes.
- `outline_bounds_wrapping` in `vigeo-warp`: the box that a raster covers on
  a target whose x starts over after a period, as the web map's does at the
  180° meridian. A raster whose plain box is wider than half the period is
  taken again with every x below zero moved up by one period, and gets that
  box if it is the narrower. So a raster that crosses the meridian gets a
  box that runs on past the web map's east edge, and every other raster the
  plain box, to the last digit.
- The tiler takes a raster that runs past the web map's east edge. It cuts
  the raster at the edge into two layers: the part west of it as it is, and
  the part east of it moved back by one width of the web map. Each is tiled
  as before. The blocks, the lower zooms and the order of the tiles in the
  PMTiles file are as before. The lowest zoom and the file's box come from
  the box past the edge. East has tiles at zooms 12 down to 5, and two at
  zoom 5, 5/31/10 and 5/0/10. `vigeo tile` refuses to merge such a chart
  with another: "crosses the 180° meridian and cannot be merged with other
  rasters".
- The boundary of a chart across the meridian is placed on the web map taken
  twice side by side, from -20,037,508 to 60,112,525 m: each longitude on
  the copy that lies nearest the middle of the chart's box. A side with no
  east limit runs to the edge of the second copy, and a cut-out has an outer
  ring that wide. `vigeo info` prints the polygons placed so, and `vigeo
  tile` uses them the same way.
- A PMTiles box across the meridian. In `vigeo-format-pmtiles` a box with
  its west greater than its east, as GeoJSON writes it, is a box that
  crosses. The header has room for a box in order only, so it gets the
  whole width, -180 to 180, and the longitude in the middle of the box that
  crosses as its center. A box in order is written as before.
- A third word on a `served` line, the chart's short name, for a zip file
  that holds more than one chart. `Served::short_name` takes it if it is
  there, and makes the name from the zip file's as before if it is not, so
  the fifty-four names stay. `parse` refuses two charts with the same short
  name, and a short name of more than lower case letters, digits and
  dashes.
- A boundary for each of the two charts of the Western Aleutian Islands
  sectional, measured on 2026-12-16 on the files of edition 99, with a
  `served` line (the third word is `western-aleutian-islands-west` and
  `western-aleutian-islands-east`) and a `sheet` line. West has a south
  limit on 51°N and no west limit, and two cut-outs: one for the legend
  column, west of a frame line that runs straight down the file, and one for
  the north, along a frame line, and the blank paper on the east. East has
  limits on 178°E and 51°N and one cut-out for the north, along a frame
  line, whose corners east of the meridian are written with west
  longitudes. The chart list has fifty-six charts now, and these two are
  the last two. Their places, 12 gone and 10 there, are in
  `crates/cli/tests/reference/places.txt`. `docs/cropping.md` tells how the
  two sheets are measured.
- `scripts/gdal-tiles.sh` and `scripts/gdal-positions.sh` take the box by
  the same rule. For a chart that crosses the meridian GDAL's reference is
  made with one reprojection over the box past the edge, the crop on the
  doubled web map, a cut of the cropped raster at the edge, and the two
  parts tiled one after the other into the same folder. The script checks
  that no tile is written by both. A chart that crosses is refused for
  merging there too. `docs/comparison.md` tells it, with two things found:
  `gdal raster tile` writes no tile of a raster past the east edge and says
  nothing, and `gdalwarp -cutline` keeps the wrong pixels, with no message,
  where a hole reaches past an outer ring that ends at the edge.
- The comparison's checks know the meridian. Whether a chart crosses is read
  from its `sheet` line. The boundary check places its boundary past the
  grid's east edge and moves the tile pixels east of the meridian along with
  it, and the places and the picture of the whole chart go across it. A
  new check asks that the header of such a chart gives -180 to 180 and a
  center on the sheet. Seven plain tests, which need no chart, hold the
  rest. A run of `compare.sh` reports 50 tests passed where it reported 43.
  Every other chart is checked as before.
- `docs/cropping.md` says how the Western Aleutian Islands sheets are
  measured: a frame line on a west side, the 180° meridian, frame lines
  that stop short of the edge, West's east side, and the overlap of the
  two sheets. It tells the same check of the cut-outs against the
  measured cut: the largest distance is 0.999 of a pixel on the sheet and
  0.992 as the program applies it, and no corner is over a pixel and a
  half.
- The Western Aleutian Islands East sectional is the seventh chart of the
  sample set, as the owner decided with the plan on 2026-12-16. It is the
  only chart that crosses the 180° meridian, so CI is to run it.
  `scripts/fetch-sample.sh` has a line for it: the folder, the file, the
  edition, the file's SHA-256, the FAA's address and the address of a copy
  on GitHub, `sample-chart-western-aleutian-islands-99`. The zip file
  holds West as well, and the script unpacks it beside East.
  `scripts/compare.sh`, `scripts/gdal-positions.sh` and the list in
  `crates/cli/tests/common/mod.rs` have East, `.github/workflows/ci.yml`
  has a comparison job for it, and `crates/cli/tests/reference/` has its
  three files for edition 99: GDAL's report, the reference positions and the
  snapshot. `docs/sample-set/western-aleutian-islands-east.png` is its
  picture. `docs/sample-set.md`, `docs/comparison.md` and the README say
  that the sample set has seven charts. The one download of this work was
  the FAA's zip file, 14,748,699 bytes, with the SHA-256
  `85a1e27dda4982aac37d5072c180f5503252616058854069f0d962d5b87c85b1`, the
  same as was recorded on 2026-12-02. The unpacked files are those in
  `testdata/current/`, byte for byte. With the owner's go the zip file
  was uploaded, unaltered, as that copy on GitHub on 2026-12-18 at 03:48
  UTC. GitHub gives it the same SHA-256, and so does the file fetched
  back from there.

Changed

- The comparison takes any chart that `vigeo charts` lists, in another
  edition than the pinned one: `VIGEO_EDITION=current scripts/compare.sh
  <chart>`. Before, it knew the six charts of the sample set only. A chart
  outside the sample set has no saved references, so GDAL's side is made
  fresh for it, and the grid of its reference positions gets a step worked
  out from the chart's width.
- The places measured on each chart's sheet, which the boundary check
  looks up in the tiles, are in one file,
  `crates/cli/tests/reference/places.txt`. They were constants in the test
  code. They are the same 61 places.
- A plain test, which needs no chart, fails when a chart of the cycle has
  no places in that file, or when the file names a chart the list does not
  have.
- The cycle's workflow runs four times a day, at 04:17, 10:17, 16:17 and
  22:17 UTC (`17 4,10,16,22 * * *`). It ran once a day, at 10:17 UTC. The
  owner decided on 2026-12-04 on four runs each day. GitHub had started
  the first two daily runs at 07:10 and 19:11 UTC on that day, and none on
  2026-12-03, so not at the set hour. A run that finds nothing new takes
  about half a minute. The four hours lie six hours apart. The workflow
  still lets one run go at a time. `README.md`, `docs/chart-cycle.md` and
  the workflow's comments say four runs a day now.
- The boundaries of the Montreal and Lake Huron sectionals. The owner said
  on 2026-12-04 to cut five places straight, four on Montreal and one on
  Lake Huron, where a band of the chart lies over the tint's edge and the
  cut-out stepped out around it by 9 to 13 pixels. Montreal's cut-out got
  316 corners, where it had 334, and Lake Huron's got 308, where it had 314.
  The places measured on their sheets did not change. Both boundaries
  changed again on 2026-12-05, as told below. `docs/cropping.md` tells it.
- The first line of the pixel check's output ends with the number of ties
  at the highest zoom, also when there are none. The cycle puts that line
  into the manifest as it stands, so the manifest's `pixels` text ends with
  it now. After the lines for the zooms, one line for each tie and one for
  the pixels passed over at the lower zooms are printed.
- Nine places are cut straight, on seven sheets of three groups:
  Halifax, Lake Huron, Chicago and Memphis of the second group, Kansas City
  and Houston of the third, and Great Falls of the fourth. Each is a band, a
  river, a lake or shading that lies over or past the tint's edge, where the
  cut stepped out around it, by 10 pixels at the least and 51 at the most.
  Six accepted boundaries changed with them. One place on Twin Cities is cut
  straight too, where the chart's own ground reaches the edge: its cut-out
  went from 171 corners to 165. `docs/cropping.md` tells each.
- The cut-outs of twenty-two charts keep within a pixel and a half of the
  measured cut now, also at the ends of their sides. A check of all 52
  measured sides, on 30 sheets, found 35 corners of the measured cut farther
  from the cut-out than that, on 10 sides of 10 sheets, the largest 31.3
  pixels on the last line of Lake Huron's east side. The fault was in how
  the cut-out is drawn from the measurement, in four ways: the end of a side
  (29 sides on 21 sheets), the north-east corner (24 sides on 12 sheets), a
  piece that is straight on the web map (8 pieces on 6 sheets), and the last
  lines of an east side that reaches the border, on Lake Huron and El Paso.
  22 cut-out lines changed, with 4,703 corners where they had 4,678. Inside
  the charts' limits 2,956 chart pixels go from kept to cut and 2,680 from
  cut to kept. The largest distance is 1.498 pixels now, and no corner is
  over a pixel and a half. The places measured on the sheets did not change,
  and all 550 of them lie on their side of the new cut-outs.
  `docs/cropping.md` tells it. Fifteen of the twenty-two are boundaries that
  the owner had accepted. He accepted the change on 2026-12-05, with the
  fourth group.
- The publishing job takes the tile files one at a time, by the owner's
  decision of 2026-12-05. It took the tile files of every chart at once.
  The set of forty-one charts is 12.25 GB, a runner guarantees 14 GB of
  disk, and fourteen sectionals are still to come. A set of thirty, 8.13 GB,
  went through the old way on 2026-12-05. Now the job makes the draft first,
  with a note that says the set is not complete yet. Then `cycle-publish.sh`
  fills it one chart at a time, and the job puts the notes on the release
  and publishes it. So the check that the set is complete comes after the
  uploads into the draft, and not before the draft is made. A step that
  fails stops everything after it, and the job's last step removes the
  draft, as before. The job has `actions: read` beside `contents: write`, to
  take the run's artifacts. It is still the only job that may write. It was
  pushed on 2026-12-05, with the fourth group, and ran that day for forty-one
  charts, on 2026-12-15 for fifty-four and on 2026-12-18 for fifty-six: see
  "Verified".
- The chart cycle takes a chart's name from the third word of its `served`
  line if there is one. The two new charts are fetched, tiled, compared and
  published one by one, as any two charts are, and the zip file that holds
  both is fetched once for each. `docs/chart-cycle.md` says so.

Verified

- The code for a chart that crosses the 180° meridian on GitHub's CI. The
  five commits of the code and of GDAL's scripts were pushed on 2026-12-18,
  with the owner's go, and CI run 50218458042 passed all eight jobs, from
  03:36 to 03:46 UTC: fmt, clippy, the tests, and the comparisons of the
  six charts of the sample set then and of the pair, with their snapshots
  unchanged. The cycle still had fifty-four charts, and published nothing.
- CI passed on GitHub on commit dab6715, on 2026-12-18, the push that
  brought the two Western Aleutian Islands charts, East's place in the
  sample set and the docs: eleven commits, b65ef28..dab6715, pushed at
  03:49 UTC when the owner said so, just after the FAA's zip file was
  uploaded as a release file, at 03:48 UTC. All nine jobs passed, from
  03:49:44 to 03:59:51 UTC (run 50220074884): fmt, clippy and the tests,
  and the GDAL comparison of the seven charts of the sample set and of the
  pair `washington+new-york`, with their snapshots unchanged. East's job
  was the first run of East on GitHub, and it fetched the chart from the
  FAA. Positions were within 1.655e-10 of a chart pixel, 0 chart pixels
  lay outside the boundary, the header gave -180 to 180 with its center at
  177.175221 west, and the program held 134.9 MB. So GitHub got fifty-six
  charts at 03:49 UTC.
- The Washington sample passes with its places read from the file, 17 gone
  and 11 kept, and its snapshot unchanged. The Point Barrow sectional of
  the edition in effect passes through the changed scripts.
- A throwaway entry for the Albuquerque sectional, with two limits and
  nothing else, went through the comparison: positions within 1.1e-10 of a
  chart pixel on a grid of 39 columns, the same tiles and pixels as GDAL's
  within the thresholds, 194.7 MB of memory. It failed the four checks
  that ask for its `sheet` line and its places, and no other. The entry
  was taken out again.
- Each of the five new charts passes the comparison in the edition in
  effect, which is edition 99: positions within 2.7e-10 of a chart pixel,
  the same tiles as GDAL's, no differing pixel at full detail, every place
  gone or there as measured, and 167 to 207 MB of memory. The numbers for
  each are in `docs/chart-cycle.md`.
- The cuts were looked at in pictures of the sheet at full size, with the
  boundary drawn over it: the whole of Charlotte's north side, of
  Cincinnati's north and east sides, of Detroit's north side and of
  Atlanta's frame line, the corners of Atlanta's body, and the corners of
  Jacksonville's insets. Detroit's and Atlanta's east sides were looked at
  in a few places only.
- The Washington sample passes with the eleven charts in the list, and its
  snapshot is unchanged.
- The cycle's own scripts ran on the Mac for the five, and the manifest
  script found the set of eleven complete.
- Each of the nine new charts passes the comparison in the edition in
  effect, which is edition 99: positions within 2.0e-10 of a chart pixel,
  the same tiles as GDAL's, no differing pixel at full detail, every place
  gone or there as measured, and 155 to 203 MB of memory. The numbers for
  each are in `docs/chart-cycle.md`.
- Montreal and Lake Huron failed one check on their first run, the one
  that looks up the places measured on the sheet. The measuring script had
  taken the east edge's two places on row 15 of the sheet, in its
  north-east corner, where the north edge has blank paper, 32 pixels deep
  on Montreal and 27 on Lake Huron. The place that was to be chart was
  blank paper, and the cut-out takes it away. So the places were wrong and
  the boundaries were right. The script now takes no place in that corner
  and tests every place against the cut-outs before it writes them. The
  two places of each chart moved to row 86 (Montreal) and row 75 (Lake
  Huron). On their second run both charts passed all 21 checks, and their
  tile files have the same sizes as on the first run.
- The cuts of the nine were looked at in pictures of each sheet at full
  size, with the cut drawn over it, and `docs/cropping.md` names the
  mistakes that were found that way. Which windows of each edge were looked
  at was not written down. The owner's review pages show every edge whole.
- Measuring the first group's five sheets again with the changed scripts
  gives the limits, cut-outs and places that the owner accepted, with no
  character changed.
- The Washington sample passes with the twenty charts in the list, and its
  snapshot is unchanged.
- The cycle's own scripts ran on the Mac for the nine, and the manifest
  script found the set of twenty complete: 5,327,254,357 bytes of tiles.
  The largest file of the twenty is New York's, 392,952,646 bytes.
- The schedule on GitHub started two runs, on 2026-12-04, at 07:10 UTC and
  at 19:11 UTC, both on commit bd52eab. Each found the published set
  `charts-2026-10-29`, said that nothing is new, and stopped. The tiling
  jobs and the publishing job were skipped, and nothing was published.
  Neither run started at the set hour, 10:17 UTC. No run started on
  2026-12-03. `docs/chart-cycle.md` has the run numbers.
- CI passed on GitHub on commit 7f37ac2, on 2026-12-04, the push that
  brought the fourteen charts of the first two groups to GitHub: all eight
  jobs, with a comparison for each chart of the sample set and for the pair
  (run 47443003238).
- Each of nine of the ten new charts passes the comparison in the edition in
  effect, which is edition 99: positions within 7.1e-10 of a chart pixel,
  the same tiles as GDAL's, no differing pixel at full detail, every place
  gone or there as measured, and 156 to 187 MB of memory. The numbers for
  each are in `docs/chart-cycle.md`.
- On its first run Kansas City did not pass. One pixel of 339,738,624 at
  full detail differed from GDAL's, and the check allowed none. At zoom 11
  the pixel averaged from it differed by 4, where 1 is allowed. The other 20
  checks passed, the position check among them, at 2.7e-10 of a chart
  pixel. Nothing was changed for it on that run. Why the two programs take
  different chart pixels was worked out afterwards, with arithmetic of 70
  digits. GDAL's rule, ported in viGeo, adds 1e-10 to a position before it
  drops the fraction, so the row that decides is 885 - 1e-10. With the
  projection's parameters as viGeo reads them from the chart file, the
  exact row is 884.9999999998828, which is row 884, as viGeo has it. With
  the parameters to 15 figures, as GDAL's reference has them, it is
  884.999999999998, which is row 885, as GDAL has it. So each program takes
  the pixel that its own parameters give. `docs/comparison.md` has the
  whole account, and `docs/chart-cycle.md` has the facts.
- Measuring the fourteen sheets of the first two groups again with the
  changed scripts gives the limits, cut-outs and places that the owner
  accepted, with no character changed.
- The cuts of the eight sheets from Omaha to Cheyenne were looked at in
  pictures of their north and east sides, strip by strip, with the cut drawn
  over it. Each of the 26 stretches where the cut steps out by 10 pixels or
  more was looked at in a picture of its own, and so was each of the 18
  straight cuts after it was made. The south and west cuts of these sheets
  lie on border lines, and were not looked at: only the numbers say
  something about them. The cuts of Twin Cities and Billings were looked at
  in the same way on the north and east, and along the whole frame line in
  the south, strip by strip, with close-ups at five places along the line
  and at both of its ends.
- The Washington sample passes with the thirty charts in the list, and its
  snapshot is unchanged.
- On the first run of the ten, the cycle's own scripts ran on the Mac for
  them. The manifest script found the set incomplete and wrote no manifest,
  because Kansas City has no tiles: the script keeps none for a chart that
  fails. The 29 tile files that are there are 7,849,751,557 bytes together.
- After the owner's decisions the cycle's own scripts ran again on the Mac,
  on 2026-12-04, for Kansas City, Montreal and Lake Huron. Kansas City
  passes every check: 7,019 tiles, 283,870,069 bytes, the farthest
  position 2.718e-10 of a chart pixel, one pixel at full detail differs and
  it is a tie, 7 pixels are passed over at the lower zooms, one at each
  zoom, 164.8 MB of memory, 3 minutes 14 seconds. The test program reports
  43 passed: the 21 checks and the 22 tests of the tie rule. Montreal
  passes with its new boundary: 9,466 tiles, as before, 368,887,251 bytes,
  1.488e-10, no differing pixel at full detail, 171.9 MB, 4 minutes 20
  seconds. Lake Huron passes with its new boundary: 9,431 tiles, as before,
  301,977,495 bytes, 1.947e-10, no differing pixel at full detail, 156.5 MB,
  2 minutes 55 seconds.
- The manifest script then found the set complete: thirty charts,
  8,133,615,762 bytes of tiles together. The largest file is New York's,
  392,952,646 bytes. Twenty-seven of the thirty tile files are those of the
  earlier runs, made before the tie rule. Each of those had no differing
  pixel at full detail, and their lines in this manifest end without the
  count of ties. A run on GitHub makes all thirty fresh.
- The Washington sample passes with the changed check and the thirty
  charts: 43 passed, the snapshot is unchanged at 6866 tiles and
  243,696,947 bytes, memory is 192.1 MB, and it has no tie.
- The changed pixel check also ran on the tile sets that were on the disk
  from the last comparisons of the sample set's other five charts and of
  the merged pair. It passes on each, and none has a tie.
- `cargo fmt` and `cargo clippy` are clean. The tests, run with
  `cargo test --workspace --locked`, give 228 passed, 0 failed and 28
  ignored.
- While the tie rule was built, it was tried on the tiles of Kansas City's
  failed run. With GDAL's pixel changed to a color that is on neither side
  of the line, the check fails. With a second pixel of the tile changed, it
  fails with "1 pixels differ and are no ties". With the tiles moved one
  pixel, it fails as before.
- CI passed on GitHub on commit 58dc777, on 2026-12-04, the push that
  brought the third group, the tie rule and the new boundaries of Montreal
  and Lake Huron: all eight jobs, with a comparison for each chart of the
  sample set and for the pair (run 47471855503).
- Each of the twelve charts of the fourth group's first run passes the
  comparison in the edition in effect, which is edition 99: positions within
  7.3e-10 of a chart pixel, the same tiles as GDAL's, no differing pixel at
  full detail, no tie, every place gone or there as measured, and 154 to 199
  MB of memory. The twelve are the eleven charts of the group and Twin
  Cities again. That run was on commit 8d335d6. The numbers for each are in
  `docs/chart-cycle.md`.
- The Washington sample passes with the forty-one charts in the list, and
  its snapshot is unchanged: 43 passed, 6,866 tiles and 243,696,947 bytes,
  189.5 MB of memory, no tie.
- Each stretch that the three searches for steps out of the tint list was
  looked at in a picture, enlarged. `docs/cropping.md` says which are cut
  straight and which stay.
- Each of the twenty-four charts whose boundaries changed after that run
  passes the comparison again, in edition 99: positions within 7.0e-10 of a
  chart pixel, the same tiles as GDAL's, no differing pixel at full detail
  but one tie, every place gone or there as measured, and 150 to 204 MB of
  memory. The tie is Kansas City's, the same pixel as before. That run was
  on 2026-12-05, on commit 892df8b. The numbers for each are in
  `docs/chart-cycle.md`.
- The manifest script found the set of forty-one complete after that run:
  12,254,374,815 bytes of tiles. The largest file is Great Falls's,
  506,262,009 bytes.
- The Washington sample passes again on the same commit, and its snapshot is
  unchanged: 43 passed, 6,866 tiles and 243,696,947 bytes, 197.4 MB of
  memory, no tie.
- Each of the fifteen charts of the fifth group's run passes the comparison
  in the edition in effect, which is edition 99: positions within 5.1e-10 of
  a chart pixel, the same tiles as GDAL's, no differing pixel at full
  detail, no tie, every place gone or there as measured, and 127 to 216 MB
  of memory. The fifteen are the thirteen charts of the group and Phoenix
  and El Paso again, Phoenix with its east side measured as two stretches.
  That run was on 2026-12-15, on commit cc87717 with the changes of the
  group not committed. The numbers for each are in `docs/chart-cycle.md`.
- The manifest script found the set of fifty-four complete after that run:
  15,306,233,702 bytes of tiles, which is 15.31 GB, in 408,045 tiles. The
  largest file is still Great Falls's, 506,262,009 bytes. Kodiak has 15,123
  tiles, the most of any chart. Its working folder, read every second while
  it ran, held 678,216 KB at most.
- The Washington sample passes with the fifty-four charts in the list, and
  its snapshot is unchanged: 43 passed, 6,866 tiles and 243,696,947 bytes,
  193.7 MB of memory, no tie.
- The cycle ran fourteen times on the schedule on GitHub from 2026-12-06 to
  2026-12-15, all on commit cc87717, and all fourteen runs passed. They
  started at 13:29 and 22:46 UTC on 2026-12-06, 15:19 on 2026-12-07, 05:01
  and 21:56 on 2026-12-08, 06:45 on 2026-12-09, 00:54 and 19:41 on
  2026-12-10, 11:34 on 2026-12-11, 08:13 on 2026-12-12, 02:00 and 19:04 on
  2026-12-13, 09:59 on 2026-12-14 and 07:40 on 2026-12-15. The jobs of all
  fourteen were looked at on 2026-12-15, at about 21:30 UTC: the first job
  passed and ended with `new=false`, and the tiling jobs and the publishing
  job were skipped, as they are when nothing is new. So fourteen runs found
  nothing new, with the forty-one charts of the third set published, and
  none made a release. The newest release stayed `charts-2026-10-29-3`, from
  2026-12-05, until the run by hand of 2026-12-15 (below). The thirteen to
  2026-12-14 are about one and a half a day, where four are asked for.
- On the tree of commit 5174388, with the docs of the fifth group added, at
  05:57 UTC on 2026-12-15, `cargo fmt` was clean, `cargo clippy` was clean
  with `-D warnings`, and `cargo test` passed 230 tests, with 0 failed and
  28 ignored.
- On the tree of commit 892df8b, at about 09:40 UTC on 2026-12-05, `cargo
  fmt` was clean, `cargo clippy` was clean with `-D warnings`, and `cargo
  test` passed 229 tests, with 0 failed and 28 ignored. The docs have
  changed since, and no source.
- The cycle ran on the schedule on GitHub on 2026-12-05: run 47524386872,
  on commit 58dc777, started at 13:19 UTC, 11 minutes 15 seconds. All 32
  jobs passed: the first job, thirty chart jobs and the publishing job. The
  first job found twenty-four charts not published, and ended with
  `new=true`. All thirty charts passed every check, with 150.5 to 206.9 MB
  of memory by the program's own count. One has a tie, Kansas City's, the
  same pixel as on the Mac (tile 12/1026/1552, column 99, row 48), with 7
  pixels passed over at the lower zooms. The publishing job took 3 minutes
  16 seconds and published the release `charts-2026-10-29-2`: thirty tile
  files of 8,133,615,762 bytes together, which is 8.13 GB, and
  `manifest.json`, which names commit 58dc777. It is the first run on the
  schedule of four a day, the first run on any schedule that found something
  new and published, and the first second set within a cycle. It started 3
  hours 2 minutes after the 10:17 UTC hour, and no run started near 04:17
  UTC that day.
- The release was checked afterwards from the length and the SHA-256 that
  GitHub gives for each file of a release. The tile files were not fetched.
  Each has the length and the SHA-256 that the manifest gives for it, and
  the manifest gives every chart's comparison as passed. The six charts of
  the first set have the same bytes in both releases. Twenty-nine of the
  thirty tile files are the same bytes as the files made on the Mac from the
  same boundaries. The thirtieth, Twin Cities', could not be held against a
  Mac file: the Mac's record of it was made after one place of its boundary
  was cut straight (commit d596596, which was not pushed then). The first
  release, `charts-2026-10-29`, is still there.
- Publishing one chart at a time was tried on the Mac on 2026-12-05, with
  the forty-one tile files of that day and a stand-in for `gh`. The stand-in
  copies from a folder where the real one takes an artifact, copies into a
  folder where the real one uploads to a release, and writes down at each
  call how many tile files lie in the script's folder. The tests ran in
  copies of the scripts in scratch folders, with bash 3.2.
  - `cycle-manifest.sh` with no argument, old and new, on the forty-one: the
    same bytes of `manifest.json` (63,403) and `notes.md` (4,588), and the
    same messages and exit on a set with seven faults.
  - `--chart` passed for each of the forty-one. It failed on a file with one
    byte changed and the same length, a file one byte shorter, an entry with
    another edition number, an entry whose comparison did not pass, a
    missing file, and a name that is no chart of the list. It wrote and
    removed nothing.
  - `--entries`, with the forty-one entries and no tile file: the same
    bytes of manifest and notes. It failed with an entry missing, an entry
    of another edition, an entry that did not pass, and a tile file that
    belongs to no chart.
  - `cycle-publish.sh` with all forty-one made 41 takes and 42 uploads. At
    every take no tile file lay in the folder, and at every upload of a tile
    file exactly one. The most there at one time was 506,262,009 bytes,
    against 12,254,374,815 for the set. The folder that stood for the
    release held the forty-one files and the manifest, which is byte for
    byte the one that the way with no argument writes. Each tile file has
    the length and SHA-256 the manifest gives.
  - In that run each artifact was unpacked into the folder itself. With
    three small charts the other way that `gh` may unpack an artifact, a
    folder named after it, worked too. With one byte changed in the second
    chart's file, with its artifact missing, and with a third file in it,
    the script stopped there: the first chart's file was in the "release"
    and no more, no manifest was written, and the third chart was never
    taken. Without a tag, or without the run's number, it stopped before
    any call.
  - The workflow file parses as YAML. `shellcheck` and `actionlint` are not
    installed on the Mac and were not run.
- CI passed on GitHub on commit cd1d8de, on 2026-12-05, the push that
  brought the fourth group, the ten places cut straight, the corners drawn
  again and the publishing job that takes one chart at a time: eleven
  commits, 58dc777..cd1d8de, pushed at 19:32 UTC when the owner said so. All
  eight jobs passed, in 8 minutes 27 seconds (run 47560153686): fmt, clippy
  and the tests, and the GDAL comparison of the Washington, New York, Point
  Barrow and Hawaiian Islands sectionals, the terminal area chart, L-34 and
  the merged pair. So the six charts of the sample set and the merged pair
  were tiled and compared anew with the chart list of forty-one. On the Mac
  only the Washington sample had been run with it.
- The cycle ran on the schedule on GitHub on 2026-12-05 for the second time,
  and with the publishing job that takes one chart at a time: run
  47578352917, on commit cd1d8de, started at 22:42 UTC, 23 minutes 49
  seconds. All 43 jobs passed: the first job, forty-one chart jobs and the
  publishing job. The first job found eleven charts not published, and ended
  with `new=true`. All forty-one charts passed every check, with 152.1 to
  213.2 MB of memory by the program's own count. One has a tie, Kansas
  City's, the same pixel again. The publishing job took 13 minutes 47
  seconds, of which filling the draft took 13 minutes 37 seconds, about 20
  seconds a chart. It published the release `charts-2026-10-29-3`:
  forty-one tile files of 12,254,374,815 bytes together, which is 12.25 GB,
  and `manifest.json`, which names commit cd1d8de. So taking a run's own
  artifacts with `gh run download` from inside the run works, with
  `actions: read`. The step that removes a draft was skipped, as nothing
  failed, and has never run. The run started 25 minutes after the 22:17 UTC
  hour, and no run started for the 16:17 UTC hour that day.
- The release was checked afterwards from the length and the SHA-256 that
  GitHub gives for each file of a release. The tile files were not fetched.
  Each of the forty-one has the length and the SHA-256 that the manifest
  gives for it, and the manifest gives every chart's comparison as passed.
  All forty-one are the same bytes as the files made on the Mac, whose
  manifest names commit c416422, with the same chart list. Twin Cities' is
  among them. Fourteen of the second set's thirty charts have the same bytes
  in the third. The other sixteen differ, and they are the sixteen whose
  boundaries changed. The three sets of the cycle are all there.
- The comparison's own numbers in the manifest are not the same on GitHub as
  on the Mac, though viGeo's tile files are the same bytes. The `pixels`
  line, which counts the pixels below full detail that differ from GDAL's,
  differs for 39 of the 41 charts, by 2 pixels (Atlanta: 1,757,819 on
  GitHub, 1,757,821 on the Mac) to 7,006 (Seattle), out of hundreds of
  millions. Together it is 48,119,510 on GitHub and 48,123,003 on the Mac.
  The number of tiles that hold such pixels is the same on both for every
  chart. The `positions` line, the farthest distance from GDAL's, differs
  for 39 of the 41 too: the largest is 7.256e-10 of a chart pixel on GitHub
  and 7.318e-10 on the Mac, both far inside the threshold of a millionth of
  a chart pixel. The `structure` and `boundary` lines are the same for all
  forty-one. On GitHub itself the numbers repeat: the fourteen charts that
  did not change have the same `pixels` and `positions` lines in the second
  set and in the third. The tile files are the same bytes, so the
  difference lies on GDAL's side or in the comparing. It was looked into on
  the Mac the same day (see the next bullet). Every chart passes on both.
- The difference was looked into on the Mac on 2026-12-05, with two charts:
  the Baltimore-Washington terminal area chart (edition 6) and the
  Washington sectional (edition 99). GDAL's pinned image holds a build for
  Arm, which the Mac runs, and one for x86-64, which GitHub runs. The owner
  allowed the download of the x86-64 build (40 MB) that day. It was taken
  by its digest and run emulated, and the tag still names the Arm build. No
  file of the repo was changed: `scripts/compare.sh` ran as it is. All four
  runs passed, and each chart's tile file from viGeo was the same bytes in
  both of its runs.
  - Pixels that differ from GDAL's, and the farthest position, in chart
    pixels. Terminal area chart, Arm build: 684,492 of 254,672,896 in 211
    tiles, 3.080e-10. x86-64 build: 685,687 in 211 tiles, 2.836e-10.
    Washington, Arm: 869,918 of 449,970,176 in 292 tiles, 2.601e-10.
    x86-64: 869,916 in 292 tiles, 2.473e-10. The Arm runs give the Mac's
    lines in the manifest, and the x86-64 runs give GitHub's `pixels`
    lines. The `pixels` line goes with GDAL's build, not with the machine.
  - GDAL's tiles of the two builds differ in 66 tile files (terminal area
    chart, 2,881 pixels) and 56 (Washington, 293 pixels), none at the
    highest zoom, each by 1. In the pixels whose four pixels above are the
    same in both builds (1,873 and 228), every color value that differs is
    a mean ending in one half that one build takes up and the other down.
  - GDAL's reference positions differ between its builds in their last
    digits. The largest difference seen is 1.0e-10 of a chart pixel.
    viGeo's own positions differ between macOS and Linux on Arm at 220 of
    1,452 positions and 288 of 1,728. The largest seen is 6.9e-11. `vigeo
    tile` wrote the same bytes on both for three charts, Kansas City's tie
    among them.
  - Washington's `positions` line on GitHub, 2.074e-10 at -8640000
    4260000, is not accounted for.
- CI passed on GitHub on commit 6067c8a, on 2026-12-15, the push that
  brought the fifth group: six commits, cc87717..6067c8a, pushed at 16:45
  UTC when the owner said so. All eight jobs passed, from 16:45:57 to
  16:54:24 UTC (run 49593488938).
- No run on the schedule started after 07:40 UTC on 2026-12-15 until a run
  by hand at 20:50 UTC. From 16:17 UTC on 2026-12-05 to that moment, 41 runs
  were planned and 15 started. From the run of 13:19 UTC on 2026-12-05 on,
  the waits from one run to the next were 8.8 to 21.7 hours, 15.6 on
  average. The workflow was active, and GitHub's status page showed all
  systems operational at 20:38 UTC. So four planned runs a day are one or
  two in fact, and a new edition can wait about a day before a run finds it.
- The cycle ran on GitHub by hand on 2026-12-15, with publishing, when the
  owner said so: run 49644210199, on commit 6067c8a, started at 20:50 UTC,
  32 minutes 57 seconds. All 56 jobs passed: the first job, which named the
  thirteen new charts and ended with `new=true`, fifty-four chart jobs and
  the publishing job. At most twenty chart jobs ran at one moment. The
  longest were Juneau's, 576 seconds, Great Falls', 376, and Billings', 308,
  and the shortest was Seward's, 91, with 45 minutes allowed for each. All
  fifty-four charts passed every check, with 125.3 MB (Dutch Harbor) to
  218.6 MB (McGrath) of memory by the program's own count. One has a tie,
  Kansas City's, the same pixel as before. The other fifty-three have none.
- Why Juneau's job took twice as long as Kodiak's, which writes more tiles,
  is not known in full. GDAL makes one crop pass for each polygon of a
  boundary, five for Juneau and three for Kodiak, but every other part of
  Juneau's job was the longest of the fifty-four too.
- The publishing job took 18 minutes 3 seconds, and filling the draft one
  chart at a time 17 minutes 47 seconds, about 20 seconds a chart. It
  published the release `charts-2026-10-29-4`: fifty-four tile files of
  15,306,233,702 bytes together, which is 15.31 GB, in 408,045 tiles, and
  `manifest.json`, which names commit 6067c8a. GitHub took the run's 55
  artifacts, 15,306,325,580 bytes, and the job took them one at a time,
  where a runner guarantees 14 GB of disk. The step that removes a draft
  was skipped, as nothing failed, and has never run.
- The release was checked afterwards from the length and the SHA-256 that
  GitHub gives for each file of a release. The tile files were not fetched.
  Each of the fifty-four has the length and the SHA-256 that the manifest
  gives for it, and the manifest gives every chart's comparison as passed.
  All fifty-four are the same bytes as the files made on the Mac, whose
  manifest names commit cc87717 with the group's changes not committed. The
  files on the Mac's disk were hashed again for this. Thirty-nine of the
  forty-one charts of the third set have the same bytes in the fourth. The
  other two are Phoenix and El Paso, whose east sides were measured again.
- The comparison's numbers on GitHub and on the Mac, for the fifty-four,
  differ as they did for the forty-one. The count of pixels below full
  detail that differ from GDAL's differs for 52 charts, by 1 pixel (Dutch
  Harbor) to 7,006 (Seattle), and together it is 59,959,566 on GitHub and
  59,961,881 on the Mac. The number of tiles that hold such pixels is the
  same on both for every chart. The `positions` line differs for 47 charts.
  The largest is 7.256e-10 of a chart pixel on GitHub and 7.318e-10 on the
  Mac, San Francisco's, as for the forty-one. The `structure` and `boundary`
  lines are the same for all fifty-four. The 39 charts whose files did not
  change have the same `pixels`, `positions`, `structure` and `boundary`
  lines in the third set and in the fourth. Their `memory` line differs for
  all 39, by up to 17.6 MB.
- Three runs on the schedule started after the run of fifty-four charts, all
  on commit 9665c1b, and all found nothing new with the fifty-four
  published: run 49720700996 at 04:44:48 UTC on 2026-12-16, 7.4 hours after
  the set was published, run 49890352964 at 19:55:13 UTC the same day, and
  run 49959013625 at 02:24:30 UTC on 2026-12-17. In each, the first job said
  "The set published last is charts-2026-10-29-4." and ended with
  `new=false`, and the tiling jobs and the publishing job were skipped, so
  nothing was published. The newest release is still `charts-2026-10-29-4`,
  as `gh release list` showed on 2026-12-17. The waits from one run on the
  schedule to the next were 21.1, 15.2 and 6.5 hours. The last is shorter
  than any wait recorded before it, the shortest of which was 8.8 hours.
- Three more runs on the schedule started before the two charts came into a
  run, all on commit 2b1f2d5, which came before the code for them, and all
  found nothing new with the fifty-four published: run 50036768420 at
  10:57:22 UTC on 2026-12-17, run 50151374263 at 20:33:49 UTC the same day,
  and run 50201504317 at 01:29:13 UTC on 2026-12-18. In each, the first job
  said "The set published last is charts-2026-10-29-4." and ended with
  `new=false`, and the tiling jobs and the publishing job were skipped, so
  nothing was published. Each run took under a minute. The waits from one
  run on the schedule to the next were 8.5 hours (02:24 to 10:57 UTC on
  2026-12-17), 9.6 hours (10:57 to 20:33 UTC) and 4.9 hours (20:33 UTC on
  2026-12-17 to 01:29 UTC on 2026-12-18). The last is shorter than any wait
  recorded before it, the shortest of which was 6.5 hours. 2026-12-17 had
  three runs, at 02:24, 10:57 and 20:33 UTC, the first day with more than
  two.
- The cycle ran on GitHub on the schedule on 2026-12-18, and published all
  fifty-six charts: run 50276909534, on commit dab6715, started at 10:32:29
  UTC, 15 minutes after the 10:17 UTC hour, and ended at 11:01:57 UTC, 29
  minutes 28 seconds. GitHub's record does not say which hour a run belongs
  to. All 58 jobs passed: the first job, fifty-six chart jobs and the
  publishing job. The first job ran from 10:32:36 to 10:33:05 UTC, said
  "The set published last is charts-2026-10-29-4.", named West and East as
  not published ("edition 99 of 10/29/2026 is not published") and ended
  with `new=true`. The chart jobs ran from 10:33:07 to 10:48:16 UTC, at
  most twenty at one moment. The longest were Juneau's, 465 seconds,
  Kodiak's, 379, Dutch Harbor's, 364, and Great Falls', 360. The shortest
  were Hawaiian Islands', 118, West's, 121, and Seward's, 128, and East's
  was 137, with 45 minutes allowed for each. All fifty-six charts passed
  every check, with 120.5 MB (West) to 219.9 MB (McGrath) of memory by the
  program's own count, on 16 threads. One has a tie, Kansas City's, one
  pixel at the highest zoom. The other fifty-five have none.
- The publishing job of that run took 13 minutes 34 seconds, from 10:48:22
  to 11:01:56 UTC, and filling the draft one chart at a time 13 minutes 24
  seconds. It published the release `charts-2026-10-29-5` at 11:01:54 UTC:
  fifty-six tile files of 15,385,933,311 bytes together, which is 15.39 GB,
  in 420,148 tiles, and `manifest.json`, 87,694 bytes, which names commit
  dab6715. The release is not marked as the latest, as the workflow has it.
  The set is more than the 14 GB of disk that a runner guarantees, and the
  job took the tile files one at a time. The step that removes a draft was
  skipped, as nothing failed, and has never run.
- The release was checked afterwards, on the Mac, from the length and the
  SHA-256 that GitHub gives for each file of a release and from the two
  manifests. The tile files were not fetched. Each of the fifty-six has the
  length and the SHA-256 that the manifest gives for it, and the manifest
  gives every chart's comparison as passed. All fifty-six are the same
  bytes as the files that the Mac made on 2026-12-16 in its run of the
  cycle's scripts, whose manifest names commit 0c664c0 with changes not
  committed. The 54 charts of the fourth set have the same tile files in
  the fifth, byte for byte, and in their manifest entries the only line
  that differs from the fourth set's is `memory`, for all 54: the
  `positions`, `structure`, `pixels` and `boundary` lines are the same. So
  the comparison with GDAL, made with the new scripts for all 54 on GitHub,
  gave the numbers of the fourth set.
- West's and East's numbers on GitHub, in that run, against those on the
  Mac. West: positions within 1.684e-10 of a chart pixel on both; 252,726
  pixels below full detail differ on GitHub and 252,729 on the Mac; 120.5
  MB of memory on GitHub. East: positions within 1.655e-10 on GitHub and
  1.664e-10 on the Mac; 187,247 pixels below full detail differ on GitHub
  and 187,263 on the Mac; 133.7 MB of memory on GitHub. No pixel at zoom 12
  differs on either machine, for either chart, and the `structure` and
  `boundary` lines are the same on both. It is the kind of difference that
  the other charts show, which `docs/comparison.md` tells. On GitHub the
  comparison uses GDAL's x86-64 build, so the two charts are now compared
  with that build too.
- The code for the 180° meridian leaves the fifty-four charts of the cycle
  as they were, on the Mac on 2026-12-16. The tiler was built from commit
  9665c1b, which has none of it, and from commit 69f435b, which has it and
  not yet the two new charts. Each tiled all fifty-four charts, with
  `--threads 16` and the texts of each chart's `edition.json`, and the
  SHA-256 of each file was held against the one in the entry of the run of
  2026-12-15. All 54 are the same with both builds: 1,355 seconds with the
  first and 1,539 with the second. The difference in time was not looked
  into. The two builds gave the same `vigeo charts` and the same `vigeo
  info` for every chart. `docs/chart-cycle.md` tells it.
- The box step of `scripts/gdal-tiles.sh` and the grid step of
  `scripts/gdal-positions.sh`, as they were and as they are, give the same
  boxes at zooms 5, 12 and 13 and the same grids of positions, character
  for character, on the same outline points for nine charts: the
  Washington, Point Barrow, Hawaiian Islands, New York, Dutch Harbor, Cold
  Bay and Western Aleutian Islands West sectionals, the terminal area chart
  and L-34. East's differ, as they should: 30,976 by 12,288 pixels at zoom
  12 where the old rule gave 1,048,576 by 12,288. The Washington sectional
  and L-34 were compared as a whole with the scripts and the test file as
  they were, 43 tests, and with the new ones, 50. Every line that the two
  runs print is the same but for the names of the new tests and the times.
- The Western Aleutian Islands West and East charts pass every check, on the
  Mac on 2026-12-16, in edition 99, with the thresholds as they are:
  50 tests each in a run of `compare.sh`, and 52 each when the test program
  was run again on the same tiles. West: positions within 1.684e-10 of a
  chart pixel; 5,978 tiles on both sides; 252,729 of 391,774,208 pixels
  differ, all below zoom 12, by 3 at most; no pixel at zoom 12 differs;
  0 of 278,315,862 chart pixels outside the boundary; 119.5 MB of memory.
  East: positions within 1.664e-10, at 20820000 6660000, which is past the
  web map's east edge; 6,125 tiles on both sides, GDAL's made in two parts
  with no tile in both; 187,263 of 401,408,000 pixels differ, all below
  zoom 12, by 2 at most; no pixel at zoom 12 differs; 0 of 286,207,787
  chart pixels outside; 135.8 MB; the header gives -180 to 180 east, 51 to
  53.28732 north and a center at 177.175221 west. Neither has a tie, or a
  pixel with chart on one side only. The checks that must fail do, for
  each chart. `docs/comparison.md` tells it.
- East passes every check as a sample, on the Mac on 2026-12-16, with
  `scripts/compare.sh western-aleutian-islands-east`, the pinned edition and
  the saved references: 52 tests passed, in 4 minutes 2 seconds. Positions
  are within 1.664e-10 of a chart pixel; 6,125 tiles on both sides; 0 of
  297,140,224 pixels at zoom 12 differ; 187,263 of 401,408,000 in all
  differ, by 2 at most, and none has chart on one side only or is a tie; 0
  of 286,207,787 chart pixels lie outside the boundary; 134.7 MB of memory
  on 16 threads; the snapshot is 6,125 tiles and a file of 42,492,916
  bytes. The checks that must fail do. `scripts/gdal-positions.sh`, with the
  line for East that it has now, gives the saved positions file byte for
  byte. The six other samples and `washington+new-york` were run again with
  the same code, and each passed 52 tests with its snapshot unchanged.
  `docs/comparison.md` tells it.
- The two Western Aleutian Islands charts went through the scripts of the
  cycle on the Mac on 2026-12-16, in a set of fifty-six, and nothing was
  downloaded: the stamp of each chart was written from the recorded
  checksums. `cycle-look.sh` listed 56 charts, `cycle-chart.sh` passed both
  (West 37,206,435 bytes and 5,978 tiles, in 106 seconds; East 42,493,174
  bytes and 6,125 tiles, in 92 seconds, with 134.1 MB of memory), and
  `cycle-manifest.sh` said that the set of cycle 2026-10-29 is complete, 56
  charts. The 54 entries of the fourth set are the same, byte for byte.
  East's entry gives its `bounds` as -180, 51, 180 and 53.28732. East's
  file has the same directories and tiles as the one in its snapshot, and
  258 bytes more of metadata. `docs/chart-cycle.md` tells it.
- The measuring scripts that were extended for the two sheets give the same
  entries as before for three accepted sheets, San Francisco, Cold Bay and
  Dutch Harbor: 12 files, byte for byte.

Not checked

- A run on the schedule that finds a new edition. Four runs that found
  something new have happened, three on the schedule, with twenty-four,
  eleven and two new charts, and one by hand, with thirteen. So far only
  new charts have made a run publish.
- A run that publishes with one chart failing and the others passing. And
  the step that removes a draft that could not be finished, which was
  skipped in all four runs that made a set with a number after the date,
  as nothing failed, and has never run. The draft is made first now, so a
  step that fails leaves a draft with some files in it, and that step is to
  remove it.
- A failing step of the publishing job that takes one chart at a time. Only
  its good path has run on GitHub, for forty-one, fifty-four and fifty-six
  charts. The failing paths ran on the Mac, with a stand-in for `gh`. How
  much disk the runner had is not known, because no step prints it, and
  `gh`'s disk use while it unpacks an artifact was not measured. The disk
  was enough for 15.39 GB, taken one at a time.
- Ties. The rule has run on the Mac and on GitHub for fifty-six charts.
  Both found one tie, Kansas City's, the same pixel, and no other. How often
  a chart has one is not known. Not looked at: the arithmetic inside GDAL.
  Not tried: whether GDAL's reference can be given the projection's
  parameters to all their digits.
- The comparison's numbers on the two machines. Washington's `positions`
  line on GitHub is not accounted for: GDAL's x86-64 build on a real x86-64
  processor may print another last digit than it does emulated, or viGeo's
  positions may have other bits on x86-64 Linux. A run on GitHub's own
  machines would tell the two apart. Not looked at: the other 52 charts
  with GDAL's x86-64 build, and a real x86-64 machine other than GitHub's.
- The schedule of four runs a day. Twenty-three runs have started on it: two
  on 2026-12-05, thirteen from 2026-12-06 to 2026-12-14, one on 2026-12-15,
  two on 2026-12-16, three on 2026-12-17 and two on 2026-12-18. 41 were
  planned from 16:17 UTC on 2026-12-05 to 20:50 UTC on 2026-12-15, and 15
  started. The waits from one run to the next after that, with the run by
  hand left out, were 21.1, 15.2, 6.5, 8.5, 9.6, 4.9 and 9.1 hours. The 4.9
  hours, from 20:33 UTC on 2026-12-17 to 01:29 UTC on 2026-12-18, are
  shorter than any wait before it: the shortest was 6.5. 2026-12-17 had
  three runs, the first day with more than two. GitHub's record does not
  say which hour a run belongs to. Why fewer runs start than the schedule
  asks for is not known.
- How a map viewer shows a tile file whose box is -180 to 180, as East's is.
- The measuring scripts that were extended for the two Western Aleutian
  Islands sheets were held against the accepted entries for three sheets,
  not for the other 51.
- Why the second tiling of the fifty-four took 1,539 seconds and the first
  1,355.

### M12 Chart cycle automation, first block

The first of two blocks: the whole machine, for the six charts that have a
crop boundary. The milestone is not finished. Its "done when" asks for a
scheduled run that publishes a complete set. A set was published by hand
on 2026-12-02, and the workflow got its daily schedule that day. A run on
the schedule can publish at the earliest on 12/24/2026, when the next
edition takes effect.

Added

- `served` lines in `charts.txt`, which say where the FAA serves a chart:
  the question to its lookup service that names the chart, and the name of
  the zip file the chart comes in. `Served` in `vigeo-faa-charts` gives the
  lookup's address and a short name for the chart.
- `vigeo charts`, which lists the charts that have a `served` line, one to
  a line: short name, chart file, zip file, lookup address.
- `vigeo tile --description <text> --attribution <text>`, which put a text
  each into a PMTiles file's metadata. They are refused for a folder of
  tiles, which has no metadata.
- `scripts/cycle-look.sh`, which asks the FAA's lookup service for each
  chart's edition in effect and writes the answers as one file.
- `scripts/cycle-chart.sh <chart>`, which fetches a chart from the address
  the FAA named, writes down its checksums, tiles it, compares the tiles
  with GDAL's, and leaves the tile file with the chart's entry for the
  manifest only if every check passed.
- `scripts/cycle-manifest.sh`, which checks that a set is complete and
  writes `manifest.json` and the words for the release. An incomplete set
  fails and gets no manifest.
- `scripts/cycle-new.sh`, which says whether the FAA has an edition in
  effect that is not in the manifest published last.
- `.github/workflows/cycle.yml`, which runs the scripts on GitHub, one job
  for each chart, and publishes a set as a release named
  `charts-<the edition's date>`. It runs once a day, at 10:17 UTC, and by
  hand. A run on the schedule publishes when an edition or a chart is new.
  A run by hand publishes only when it is asked to. Only its publishing
  job may write to the repo.
- `VIGEO_EDITION=<folder>` for `scripts/compare.sh`, which compares another
  edition of a chart than the pinned one, from `testdata/<folder>/`. GDAL's
  reference positions are then made fresh, and the snapshot, the pictures
  and the inset charts' positions are passed over.
- `VIGEO_FAIL_ON_PURPOSE=1`, with which the pixel check holds viGeo's tiles
  one pixel east and fails, to show that a failed comparison blocks
  publishing.
- `docs/chart-cycle.md`.
- `sheet` lines in `charts.txt`, which say what file a chart's boundary was
  measured on: its width and height in pixels, and the longitude and
  latitude of its four corners. `Sheet` in `vigeo-faa-charts` holds them,
  and `Sheet::same_as` says whether another file has the same size and lies
  in the same place, to about a meter.
- The sheet check, one more check of the comparison: the chart's file must
  be the size and in the place of the file its boundary was measured on.
  It runs for every chart, in the sample set and in the chart cycle. There
  a chart that fails it keeps the set from being published. A second check
  requires it to fail for a file one pixel larger or moved by one pixel.
  The owner said to build it on 2026-12-02.

Changed

- `Chart` in `vigeo-faa-charts` has two new fields, `served` and `sheet`.
- A cycle's tile file says in its metadata which chart and edition it is,
  that it is not for navigation, what of the sheet is left out, and where
  the FAA's full sheet is. A file made by `vigeo tile` without the two new
  options is the same bytes as before.

Decided, by the owner on 2026-12-02

- Two blocks, as in M10: the whole machine for the six charts that have a
  boundary, then the other 49 sectionals, in groups. Other kinds of chart
  are for later. (This said 47 at first, which was a miscount: the FAA has
  53 sectionals, and four of them have a boundary.)
- A set goes to one GitHub release for each chart cycle. Its files are for
  download: a map page needs another host, which is M14's question.
- One file for each chart, and no merged file yet.
- A daily run asks the FAA for the editions in effect and publishes only
  when one is newer than what is published, on the day it takes effect.
- All or nothing: if one chart fails its comparison, nothing is published.
- A cycle run makes GDAL's side fresh, and has no snapshot and no saved
  GDAL report.
- The tiles and the manifest name the chart, its edition and date and the
  FAA as the source, say "not for navigation" and what is left out, and
  give the address of the FAA's full sheet. That answers the FAA's line
  about keeping all notations.
- The workflow is turned on in steps: by hand only at first, then a first
  run that publishes, then the schedule, each with the owner's go. All
  three steps were taken on 2026-12-02.
- One download: edition 98 of the Washington sectional, kept out of git.

Verified, on 2026-12-02 on a Mac

- The four scripts ran for the six charts, in the editions in effect, which
  are the sample set's: 99 of the four sectionals and 6 of the other two,
  all dated 10/29/2026. Every chart passed every check, and the set is
  complete: six files of 1.23 GB together, and a manifest.
- Each of the six files holds the sample set's tiles byte for byte, with
  the same directories. It differs from the sample set's file in its
  metadata only.
- The metadata, read back out of two of the files, has the name, the
  description and the attribution.
- With the comparison made to fail on purpose, the Hawaiian chart's step
  failed, with 11.3 percent of the pixels at full detail differing. It left
  no tile file, and the manifest script refused the set of the other five
  and wrote nothing.
- Edition 98 of the Washington sectional, tiled with the boundary measured
  on edition 99, passes every check: the same 6,866 tiles on both sides, no
  pixel differing at zoom 12, positions within 2.6e-10 of a chart pixel.
  The two editions' files have the same size and position. In pictures the
  south-west corner, two corners of the Norfolk cut-out and the north-east
  corner look as they do on edition 99.
- The fetching was tried from a zip file on the disk: a chart is unpacked
  and stamped, a second run leaves it alone, and a missing zip file, a zip
  file without the chart and an unknown chart's name each fail with a
  message. The six charts themselves were on the disk already and were not
  fetched again.
- The FAA's server has a file at each of the six addresses its lookup
  service gave, of the same length as the copy kept on this repo. Only the
  headers were asked for.
- `cycle-new.sh` says "new" with no manifest, with a manifest that has an
  older edition of one chart, and with one that lacks a chart. It says "not
  new" with a manifest of the same editions.
- The sample set still passes: all six charts and the two merged, with
  their snapshots unchanged.
- The sheet check passes for the six charts, each with no corner farther
  than 4.6e-7 of a degree from its listed place, and for edition 98 of the
  Washington sectional, whose file has the size and the place of edition
  99's. With it, all seven comparisons pass, their snapshots unchanged, and
  so do the 230 tests.
- The sheet check fails for the New York sectional's file standing in for
  the Washington sectional, and names both files' size and corners. It
  fails for each chart's own file made one pixel wider or higher, or moved
  by one pixel.

Found

- The FAA's lookup service does not know which sectionals exist. It answers
  for any name, with an address that may lead to nothing. For a terminal
  area chart an unknown name gets no answer. For the IFR enroute charts one
  question lists every zip file of a series.
- It names a terminal area chart's zip file in capital letters, and the
  FAA's server gives the file under that name too.
- The comparison cannot see a sheet whose layout the FAA has changed. Both
  sides are given the same boundary, so they would cut in the old place,
  agree, and pass. The sheet check is there for that. It notices a file of
  another size or in another place. It does not notice an inset that moved
  within a sheet of the same size and place.
- The plan said that a new edition has no measured places to check. It
  has: the places are longitudes and latitudes, and that check runs in a
  cycle too.
- GitHub's documentation says that a scheduled workflow in a public repo is
  turned off after 60 days without activity, and does not say what counts
  as activity.
- With the schedule on, a chart that is added to the cycle is published by
  the next scheduled run, as a whole new set, with nobody asked. So a
  chart is to reach the main branch only when it is meant to be published.
- The hour at which the FAA's editions take effect, said to be 09:01 UTC,
  was not found on the FAA's pages. The hour of the daily run, 10:17 UTC,
  rests on it and may have to be moved.

Verified, on GitHub on 2026-12-02, on commit a5fc909

- CI passed, with all eight jobs.
- The cycle's workflow ran by hand with publishing off, in 4 minutes 36
  seconds. Each chart's job fetched its chart from the FAA, and each chart
  file had the checksum the sample set pins. All six charts passed every
  check. The slowest job, New York's, took 3 minutes 54 seconds, and the
  most memory, Washington's, was 203 MB.
- It ran again made to fail on purpose. All six chart jobs failed at the
  pixel check, with their other 17 checks passing, and handed on no tile
  file. The publishing job did not start in either run.
- With the fix below, on commit a306405, CI passed again with all eight
  jobs, and the cycle ran by hand a third time with publishing off: all six
  chart jobs passed and handed on their tile files, in 5 minutes 3 seconds.
- On commit a306405 it ran a fourth time, asked to publish and made to fail
  on purpose at once. All six chart jobs failed at the pixel check, and the
  publishing job was skipped. The repo had the same releases and tags
  after the run as before it, and no draft of a release.
- The fifth run published, when the owner said so: the release
  `charts-2026-10-29`, with six tile files of 1.23 GB together and the
  manifest. The publishing job ran for the first time, in 28 seconds, and
  the whole run took 5 minutes 23 seconds. Every tile file in the release
  has the length and the SHA-256 its manifest gives.
- The six published files are the same bytes as the six made on the Mac.
  An Arm machine with macOS and x86-64 machines with Linux gave the same
  files.
- A sixth run, with nothing ticked, found the published set and said that
  nothing is new. It published nothing more.
- With the sheet check, on commit bd52eab, CI passed with all eight jobs,
  and a seventh run of the cycle, with nothing ticked, passed for all six
  charts with 20 checks each. The sheet check gave the same numbers on
  GitHub's machines as on the Mac.

Fixed

- In the first run on GitHub the terminal area chart's job failed after
  its checks had passed. `cycle-chart.sh` looked for the checks' lines at
  the start of a line, and the test program, whose checks run side by
  side, had written the start of a line of its own in front of one. The
  script now finds a line wherever it stands. Tried on that job's output.

Not checked

- A run on the schedule. None has happened yet.
- The sheet check on a new edition. Edition 100 is the first it will see.
- A run that is asked to publish with one chart failing and the others
  passing. The switch that makes a comparison fail does so for every
  chart.
- A second set within one cycle, and the step that removes a draft that
  could not be finished. Neither has happened.
- When the lookup service changes over to edition 100, which is dated
  12/24/2026, and whether the boundaries hold on it.

Not in this block

- The other 49 sectionals. Their files together are about 16 GB, more than
  the publishing job's disk holds at once, so it will have to take them one
  at a time.
- One merged file for a region and the rule for which chart lies on top,
  the tile format and size, a host that a web page can read from, and a
  chart that crosses the 180° meridian.

### M11 Neighboring charts

Added

- `vigeo tile <file>... <output>` takes several charts and makes one set of
  tiles of them. Each chart is reprojected and cropped by itself. Where
  charts overlap, each pixel of the top zoom comes from one chart, the one
  named later, and nothing is mixed. The lower zooms are averaged from the
  merged top zoom.
- Charts whose full detail is at different zooms are refused, with a
  message that names them and their zooms.
- `lay_over_rgba8` in `warp`, which lays one raster of red, green, blue and
  alpha pixels over another.
- The New York sectional as the sixth chart of the sample set, with a crop
  boundary in `charts.txt`, reference positions, a snapshot, measured
  places on the sheet, GDAL's report and a picture.
- `scripts/gdal-tiles.sh` takes several charts, each with its own boundary,
  and merges them with `gdal raster mosaic` before it cuts tiles.
- `scripts/compare.sh washington+new-york` compares the two sectionals
  merged, with GDAL's own merging of them. Four checks are new for merged
  charts: the merged tiles are each chart's own tiles laid over one
  another, the tiles along the seam are GDAL's, no pixel along the seam is
  empty, and two pictures of the seam show the tiles.
- CI runs the comparison for the New York chart and for the pair, each in a
  job of its own.
- `docs/neighbors.md`, with pictures of the seam both ways.
- A copy of the FAA's zip for the New York chart, unaltered, as a release
  file on the GitHub repo, under the tag `sample-chart-new-york-99`.
  `scripts/fetch-sample.sh` tries the FAA first and that copy second.

Changed

- The charts that reach a block of tiles share what a thread may hold of
  them, and a chart that does not reach a block holds nothing while it is
  made. One chart tiled alone is as before.
- What goes wrong with one of several charts is told with that chart's
  name.
- Each snapshot file's heading names its own chart. They all named the
  Washington sectional.

Decided, by the owner on 2026-12-02

- The neighbor is the New York sectional.
- The chart named later lies on top, as in GDAL.
- Charts of different full detail are refused. A terminal area chart over a
  sectional is for later.
- New York joins the sample set, with every check of its own.
- CI gets a job for New York and one for the pair.
- The memory budget stays 256 MB for a merged run.
- A copy of the FAA's New York zip on GitHub is wanted, and is to be asked
  for again before the upload. The owner allowed the upload the same day,
  after the chart had passed in CI.
- Of the two sectionals, New York lies on top. The owner chose it after
  seeing both ways in pictures, which `docs/neighbors.md` has. Its seam
  lies on New York's two border lines, 40°N and 77°W.

Verified, on edition 10/29/2026 of both charts

- New York alone passes all 14 checks: 8,531 tiles over zooms 5 to 12, 393
  MB. No pixel of 412,942,336 differs from GDAL's at zoom 12. Positions
  agree within 2.5e-10 of a chart pixel. No chart pixel lies outside the
  boundary, and each part of the boundary moved by one pixel is noticed.
  It holds 175 MB on 16 threads.
- The two merged: the same 14,950 tiles as GDAL over zooms 5 to 12, in a
  file of 622 MB. No pixel of 723,714,048 differs at zoom 12. Below it 0.5
  percent differ, by at most 3 of 255, at zoom 6, where the threshold is 6.
- Not one merged pixel of zoom 12 is anything but New York's own tile laid
  over Washington's own. Laid over the other way, 8,976,581 pixels would
  differ, and the check notices it.
- 66 tiles of zoom 12 show both charts, and none differs from GDAL's.
- Of 19,639,101 pixels in a box along the seam, none is empty. In a box
  beyond both charts, all 2,202,994 are.
- The merged run holds 204 to 217 MB on 16 threads, and takes about 25
  seconds on a Mac with eight cores.
- The other five charts' tiles and files did not change.
- GDAL's three ways of merging were tried on two small rasters:
  `gdal raster mosaic`, `gdalbuildvrt` and `gdalwarp` all put the raster
  named later on top.
- CI passed on GitHub on commit aa45316, on 2026-12-02, with a comparison
  job for each of the six charts and one for the pair. On its Linux
  machine viGeo writes the same tiles and the same file as on the Mac, for
  the New York chart and for the pair, and every check passes. The pair
  holds 207 MB on 16 threads there, and New York 175 MB. The jobs ran side
  by side. New York's took 4 minutes 23 seconds, and the slowest, the
  pair's, 9 minutes 48 seconds.
- The copy of the New York zip on GitHub is the FAA's file byte for byte.
  The fetch script falls back to it: tried with a copy of the script
  whose FAA address fails.

Found

- The two sheets are not the same picture where they overlap. They share
  15.5 million pixels of zoom 12, and show something else in 58 percent of
  them, because each sheet sets its names, numbers and symbols by itself.
  So the order of the charts shows in the tiles.
- The two sectionals merged first held 259 MB on 16 threads, over the
  budget. A thread held a block's part of both charts, and kept the part
  of a chart that later blocks did not reach.
- The New York file's last column is blank paper, one pixel wide, in every
  row.
- How far apart the two sheets draw the same ground was to be measured,
  and is not. Four ways were tried: the colors of a square around an
  airport, the yellow tint of towns, the black lines, and matching towns
  one by one. None gave a clear number, because the sheets differ in so
  many pixels. Lines that cross the seam look continuous within a few
  pixels in the seam tiles that were looked at.

Not in this milestone

- More than two charts checked, the order chosen by rule (M12), charts of
  different scales, a name cut at the seam completed from the other chart,
  and a chart that crosses the 180° meridian.

### M10 Sample set

This milestone went in two parts, by the owner's choice: the survey and the
three VFR charts first, then the IFR enroute chart.

Added

- Four charts in the sample set beside the Washington sectional: the Point
  Barrow and Hawaiian Islands sectionals, the Baltimore-Washington terminal
  area chart, and the IFR enroute low chart L-34. `scripts/fetch-sample.sh`
  takes charts by name and fetches all five without one, each pinned by
  date and checksum.
- A crop boundary for each of the four new charts, in `charts.txt`.
- A `body` line in `charts.txt`, which gives a chart's body as a polygon,
  for a body that does not end along lines of longitude and latitude.
  `Region` in `warp` has the body as an optional polygon, and `vigeo info`
  lists it and gives it to GDAL as one more polygon.
- `scripts/compare.sh <chart>` and the comparison's tests work on any of
  the five charts. Each has its own reference positions, snapshot, measured
  places on the sheet, and one picture in `docs/sample-set/`.
- A position check for two inset charts from the Hawaiian zip: the Samoan
  Islands, south of the equator, and the Mariana Islands, in east
  longitudes.
- CI runs the comparison for the five charts, each in a job of its own.
- GDAL's report on each new chart, beside the Washington one.
- `docs/sample-set.md`.
- The reader reads three more kinds of TIFF, which the IFR chart needs:
  files stored in tiles, files in full color (red, green and blue, 8 bits
  each), and files that give their position with a transformation matrix,
  which may turn the raster. The matrix is read as GDAL reads it.
- `Opaque` in `warp`, which presents a raster in full color as red, green,
  blue and alpha, so that it goes through the same steps as an expanded
  palette.
- `vigeo tile` tiles a chart in full color, and one that lies turned.
- `vigeo info` prints a turned raster's position as GDAL does, in two rows
  of three numbers, and a line for each of a full-color file's colors.
- GDAL's side of the comparison handles a chart in full color: it gets its
  transparency in the reprojection, with `--add-alpha`.
- A copy of the FAA's zip for each of the four new charts, unaltered, as a
  release file on the GitHub repo, under the tags
  `sample-chart-point-barrow-99`, `sample-chart-hawaiian-islands-99`,
  `sample-chart-baltimore-washington-tac-6` and `sample-chart-enr-l34-6`.
  `scripts/fetch-sample.sh` tries the FAA first and that copy second.

Decided

- The charts: Point Barrow for Alaska, as the farthest north. The IFR chart
  is L-34, which is the low chart that shows Washington. L-33 does not.
- Point Barrow keeps its gray part east of 141°W, the border with Canada.
- The other files in the zips, three inset charts and a flyway chart, are
  not tiled. Two insets are checked for their positions only.
- Every check runs for every chart, with the thresholds as they are.
- The IFR chart came as a second part of this milestone.
- Copies of the new FAA files on GitHub are wanted, and are to be asked for
  again before each upload. The owner gave his go on 2026-12-01.

Verified, on edition 10/29/2026 of each chart

- All 14 checks pass for each of the five charts.
- Point Barrow: 9,650 tiles over zooms 4 to 11, 326 MB. Hawaiian Islands:
  2,863 tiles over zooms 5 to 12, 59 MB. Terminal area: 3,886 tiles over
  zooms 7 to 13, 147 MB. IFR chart: 4,661 tiles over zooms 5 to 12, 59 MB.
  Washington is as before, 6,866 tiles.
- At full detail no pixel differs from GDAL's on any chart: 0 of
  468,647,936 for Point Barrow, of 135,921,664 for Hawaii, of 186,384,384
  for the terminal area chart and of 222,560,256 for the IFR chart.
- Below full detail 0.8, 0.5, 1.0 and 0.8 percent of the pixels differ, by
  at most 3 of 255, within the thresholds set for Washington.
- Positions agree with GDAL's within 7.2e-10 of a chart pixel on all five
  charts and on the two insets.
- No chart pixel lies outside its boundary on any chart, and a boundary
  moved by one pixel fails the check on each.
- Places measured on each sheet are gone or still there as they should be:
  11 on Point Barrow, 11 on Hawaii, 10 on the terminal area chart and 13 on
  the IFR chart.
- Memory on 16 threads stays between 153 and 198 MB, under the budget.
- Washington's tiles did not change. Its snapshot's line for the file as a
  whole did, because the bounds in the header moved by a hair.
- The second part changed no tile and no file of the four VFR charts.
- `vigeo info` on the IFR chart gives the same lines as GDAL's report,
  where the two share a line.
- The reader's new kinds of file are also tried on small files made by the
  tests: tiles and strips, palette and full color, windows across tile
  edges, a tile that ends early, a file that lists too few tiles, and a
  turned file tiled from end to end.
- CI passed on GitHub on commit eac97c4, on 2026-12-01, with a comparison
  job for each of the four charts. On its Linux machine viGeo writes the
  same tiles and the same file for every chart as on the Mac, and all 14
  checks pass for each. The jobs ran side by side and the slowest, Point
  Barrow's, took 4 minutes 30 seconds.
- CI passed again on commit ce85b4e, on 2026-12-01, with a comparison job
  for each of the five charts. The IFR chart's job writes the same tiles
  and the same file as on the Mac, passes all 14 checks and holds 163 MB on
  16 threads. It took 2 minutes 51 seconds, and the slowest, Point
  Barrow's, 4 minutes 37 seconds.

Found

- At 72°N five tiles along the chart's top edge were missing, which GDAL
  had. viGeo took the box a chart covers on the web map from twenty points
  along each side, and that far north a side bows out between the points.
  The outline is now followed in steps of a pixel at most.
- Point Barrow's cut-out for the blank paper first left the blank paper in
  and cut a slice of chart out. A cut-out's sides are straight on the web
  map, and its outer side, beyond the sheet, was in one piece of 640 km,
  which sags far into the chart at 72°N. Every long side is now in pieces.
- The comparison with GDAL could not notice that, because GDAL was handed
  the same wrong polygon. The check with places measured on the sheet did.
- The IFR chart is another kind of file: stored in tiles of 400 pixels, in
  full color, at 400 pixels to the inch, and turned in its file, which it
  says with a transformation matrix. The brief's line that each chart is at
  300 dpi in 8-bit color holds for the VFR charts only.
- A correction to the first part's report, which said the chart is turned
  by 62° against north because all IFR low charts share one projection. It
  is turned by 62° against its projection and by about 50° against true
  north. The projection, centered on 95°W, accounts for 13° of that, and
  the rest is the sheet's own layout: a strip from Virginia to New England.
  L-33 has the same projection and is turned by 25°. Two charts were looked
  at, not all.
- Tiling the IFR chart first held 327 MB on 8 threads, over the budget. A
  block's part of the chart is read once and held, and for a turned chart
  in full color that part was about 19 MB, against 2 MB for a sectional. A
  part of more than 4 MB is now held a quarter of the block at a time, or a
  sixteenth, and the same run holds 92 MB.
- The IFR chart's body has a black frame, nine pixels wide, which steps in
  around an inset of the Boston area at the north-east end. The boundary
  follows the frame, so the inset and the strips of scale bars are left
  out.
- Point Barrow has blank paper along its north and east edges, like
  Washington. The Hawaiian sheet lies turned by 34°. The terminal area
  chart's body is a framed rectangle on the sheet.
- The test that holds every chart pixel against the boundary took two and a
  half minutes with a boundary of 176 corners. It now looks at whole tiles
  first and takes ten seconds.
- The FAA's edition service gives 99 for the three sectionals and 6 for the
  terminal area and the IFR chart, all dated 10/29/2026.

Limits

- A chart that crosses the 180° meridian is not in the set.
- The reader's new kinds of file are tried on one FAA chart.

### M9 Memory and speed

Added

- `vigeo tile` works on all the machine's cores. The top zoom is made in
  blocks of 8 by 8 tiles. A thread makes a whole block, down to the block's
  own tile three zooms out, and one thread takes the blocks in tile order,
  writes them and makes the last zooms. The output is the same bytes
  whatever the number of threads.
- `--threads <number>` for `vigeo tile`. The default is one thread for
  every core, and no more than 16.
- One read for a block. A block's part of the chart is read once and held
  in memory, and its 64 tiles are cut from that. `warp` has `Held` for it,
  a source that keeps one window of itself in memory, and `source_window`,
  which says what part of a source a target window needs.
- `clear_outside` in `warp` looks at a whole window first. Only a window
  that a limit or a hole's side passes through is checked pixel by pixel.
- The program counts the memory it asks for, and the last line it prints
  gives the most it held, with the time and the number of threads.
- A memory ceiling test, in the comparison. The comparison's file is made
  on 16 threads, where the program holds the most, and that run must have
  stayed under the budget.
- Tests that run `vigeo tile` on small charts made in the test, with one
  thread and with several, for a PMTiles file, a folder and a cropped
  chart. They need no chart file, so they run on every `cargo test`.
- `scripts/benchmark.sh`, which times viGeo against GDAL on the sample
  chart with both inside GDAL's container, and `docs/speed.md`.

Decided

- Threads are the standard library's, with no new dependency. They live in
  the program, and the crates stay free of them.
- The memory budget is 256 MB for a sectional, by the program's own count,
  on any machine. The owner set it on 2026-12-01, from the measurements
  below. To hold on every machine, the program takes at most 16 threads by
  itself.
- The test measures memory by the program's own count, which is the same on
  every system. The benchmark also gives the system's figure.
- The benchmark compares the whole sheet on both sides, with GDAL as one
  `gdal raster tile` with its threads on, and both programs in GDAL's
  container. Rust's Linux target was downloaded for it.
- The speed work stops at the three items above. Projection math and PNG
  encoding stay as they are.

Verified, on the Washington sectional, edition 99

- The file is the same bytes as M8's with 1, 4, 8 and 16 threads. The
  snapshot did not change: 6,866 tiles and 243,696,947 bytes.
- Memory held at most, by the program's count: 20 MB on 1 thread, 32 on 2,
  54 on 4, 105 on 8 and 195 on 16. That is about 8 MB and 12 MB more for
  each thread. The system's figure is 4 to 20 MB more.
- The comparison's run, on 16 threads, held 195 MB, under the budget of
  256 MB.
- Time on this Mac, eight cores, fastest of three runs: the cropped chart
  in 14.0 seconds on all cores and 52.9 on one thread, the whole sheet in
  11.6 and 58.2. Before, the cropped chart took 70 seconds and the whole
  sheet 90, on one thread.
- Against GDAL 3.13.3, both in its container, the whole sheet into a folder
  of tiles: 14.3 seconds for viGeo and 13.9 for GDAL on all cores, 67.7 and
  49.6 on one thread. Memory by the system's figure: 99 MB for viGeo and
  151 MB for GDAL on all cores, 18 MB and 460 MB on one thread.
- The comparison with GDAL passes as before: the same 6,866 tiles, no
  differing pixel at zoom 12, and the same 869,918 below it.
- One thread's work went from 70 seconds of processor time to 53. Decoding
  the chart's rows fell from 35 percent of the time to 7. What is left is
  PNG encoding, 44 percent, and projection math, 42 percent.
- viGeo builds for Linux from this Mac with Rust's own linker and no C
  toolchain, as one program with nothing to install beside it.
- CI passed on GitHub on commit 55e10e8, on 2026-12-01. On its Linux
  machine, which has four cores, viGeo writes the same 6,866 tiles and the
  same file, byte for byte, on 16 threads. That took 38.7 seconds, against
  148 on one thread for M8, and held 193.5 MB, under the budget. Every
  check of the comparison passes, with the same 869,916 pixels differing
  from GDAL's at the lower zooms as for M8 there.
- CI's comparison job took 4 minutes 58 seconds, against 6 minutes 52
  seconds for M8. Its first job, with the new tests on small charts, took
  51 seconds, against 30.

Found

- Each row of the chart was decoded about 80 times in a run. The chart is
  stored one whole row to a strip, a compressed row has to be decoded from
  its start, and every tile read the 190 rows it needs for itself. With one
  read for a block it is about twelve times.
- The crop checked a quarter of the tiles pixel by pixel for nothing. Its
  quick test asked whether a tile lies in the box around a cut-out, and the
  box around the blank-paper cut-out covers the chart's eastern quarter.
- With all cores viGeo and GDAL take about the same time. On one thread
  GDAL is a third faster. GDAL interpolates most positions and viGeo
  projects every one, and viGeo's PNG encoder is its own.
- GDAL holds more memory on one thread than on eight: 460 MB against 151.
- The Mac was in use by other programs during every measurement, with a
  load average of 10 or more on its eight cores. The times moved by a third
  between runs of the same work. So each number is the fastest of three, and they
  are rough: the two one-thread runs of the whole sheet in the container
  came out at 68 and 88 seconds.
- The plan called the memory counter the repo's first `unsafe` code. A test
  of the reader has had the same kind of counter since M1. This one is the
  first in the program itself.
- The tests of `vigeo tile` on small charts add about ten seconds to
  `cargo test`, since they run the program as built for tests.

Limits

- On a machine with more than 16 cores the program uses 16 unless
  `--threads` asks for more, and with more it can pass the budget.
- A thread holds about 12 MB whatever the chart, so the memory follows the
  number of threads and not the size of the chart.
- The benchmark is not run in CI. Its numbers are from one Mac, in use, on
  one day.
- Timings on a phone, a Raspberry Pi and in the browser wait for M13.

### M8 Cropping

Added

- `vigeo tile` crops a chart it knows to the chart's main body. The legend,
  the margins and any inset map are left out, and the tiles are transparent
  there. Tiles with nothing left are not written, and the PMTiles file gives
  the cropped area as its bounds. A file it does not know is tiled whole,
  and the program says so.
- `faa-charts`: crop boundaries, one entry per chart, in the text file
  `charts.txt`, which is built into the crate and explains its own format.
  A boundary is up to four limits, each a longitude or a latitude, and any
  number of cut-outs, each a polygon. A chart is found by the name of its
  file. The reader is our own, and the crate has no dependencies.
- One chart is listed, the Washington sectional: a west limit at 79°W, a
  south limit at 36°N, no limit on the north and east, and two cut-outs.
  One is the Norfolk inset. The other is a strip of blank paper along the
  east edge and part of the north edge.
- `warp`: `Region`, a box less any number of polygon holes, and
  `clear_outside`, which clears the pixels of a target window whose centers
  lie outside a region.
- `vigeo info` prints a known chart's boundary: its limits and cut-outs as
  listed, and the whole of it as polygons on the web map.
- The comparison crops GDAL's side to the same polygons, and has three new
  checks: no chart pixel outside the boundary, places measured on the sheet
  that must be gone or still there, and two pictures against the tiles they
  were cut from. A boundary moved by one pixel must fail.
- `docs/cropping.md`, with pictures of the cropped chart and of its
  south-west corner.

Decided

- North and east, the Washington sectional keeps all it prints, to the
  edge of the sheet. It is not cut at its round limits of 40°N and 72°W.
- The Norfolk inset is cut out. It would show Norfolk 340 km out to sea.
- The crop is applied to each tile's pixels as the tile is reprojected, not
  to the chart's pixels before, which is where the brief's pipeline has it.
  A pixel of the highest zoom is kept when its center lies inside the
  boundary. On the web map the two limits are then exact rows and columns,
  and GDAL can be given the very same boundary.
- Boundaries live in a text file inside `faa-charts`, with a reader of our
  own. A chart is found by its file's name.
- The thresholds stay as they are.
- The crop leaves out the legend, the notes in the margins, the inset, and
  the parts of labels that hang over the border line. That is accepted for
  the tiles. The FAA's line about keeping all notations is to be taken up
  again when tiles are published, in M12.
- Two pictures are in the repo, 0.7 MB together.

Verified, on the Washington sectional, edition 99

- No legend, margin or inset pixel is in the tiles. Of 319,712,439 pixels
  that show chart at zoom 12, none has its center outside the boundary.
  Seventeen places measured on the sheet are gone: in the legend, in the
  tables, in the margin beside each border line, on the blank paper along
  the east and north edges, in the inset and on its frame. Eleven places
  right beside them are still there.
- 6,866 tiles over zooms 5 to 12, in a file of 243,696,947 bytes. Before
  the crop it was 8,626 tiles and 276,312,209 bytes. Writing it took 70
  seconds on one thread, against 90, with a peak of 14 MB of memory.
- viGeo and GDAL hold the same tiles at every zoom.
- At zoom 12, 0 of 330,235,904 pixels differ from GDAL's, the boundary and
  the cut-outs' edges included.
- At the lower zooms 869,918 of 119,734,272 pixels differ from GDAL's, 0.7
  percent, in 292 of 1,827 tiles. Every differing value is higher in
  viGeo's tile, by 1 at zoom 11 and by at most 2 below. No alpha value
  differs. The thresholds are the ones set in M7.
- Given GDAL's own tiles of the zoom above, viGeo's averaging gives GDAL's
  tile at every zoom but for means that end in exactly one half, which GDAL
  has one lower in 847,615 of 1,981,763 cases. There is no other difference.
- Of zoom 12's 6,391 tiles before the crop, 1,352 are gone and 277 changed,
  which are the ones the boundary crosses. The other 4,762 are byte for
  byte what they were.
- With the boundary moved by one pixel, the boundary check fails: 15,672
  chart pixels lie outside with the west limit moved, 20,749 with the south
  limit, and 19,535 with the cut-outs.
- The lowest zoom is still 5, and the whole chart still fits two tiles
  there.
- The border lines lie on the round values. Each is two pixels wide and
  centered on 79°W or 36°N within a third of a pixel, so the limit runs down
  its middle and about one pixel's width of line stays in the tiles.
- The example page shows the cropped chart: the legend and the tables are
  gone, the inset is a hole in the ocean, and the white band along the east
  edge is gone.
- CI passed on GitHub on commit 7da61ad, on 2026-11-30. On its Linux machine
  viGeo writes the same 6,866 tiles and the same file, byte for byte, as on
  the Mac, and every check of the comparison passes. GDAL's lower zooms
  differ a little there, as they did before: 869,916 pixels differ from
  viGeo's, against 869,918 on the Mac.

Found

- GDAL has two rules for which pixels a polygon keeps. Its warper's cutline
  keeps a pixel when its center is inside, as viGeo does. The newer
  `gdal raster clip` keeps every pixel the polygon touches, by an option set
  in its code that cannot be turned off: 853 pixels against 807 in a trial.
  The plan was to use `clip`. The reference uses `gdalwarp -cutline`
  instead, so that both sides have the rule the plan chose.
- The plan took the sheet's north and east sides to have no margin. They
  have one. The chart's tint stops short of the file's edge and leaves a
  strip of blank paper: 17 to 38 pixels wide along the whole east side, and
  up to 12 pixels high along the north side east of 73°50'W. It showed as a
  white band in the example page. A second cut-out now takes it away. It
  follows the tint's edge three pixels inside, in thirteen pieces. A few of
  the chart's lines run on across the blank paper, and their ends go with
  it. This was not in the plan. The owner accepted it on 2026-12-01, after
  the push.
- GDAL refuses a cutline whose hole reaches outside it, and the blank
  paper's cut-out reaches past the south limit. So the boundary goes to
  GDAL as several polygons, the box of the limits and then the web map less
  each cut-out, and GDAL crops to one after another. A pixel is kept when
  its center is inside all of them, which is viGeo's own rule.
- Four corners are not enough for the inset's cut-out. A cut-out's sides are
  straight on the web map, and the frame's are straight on the sheet. Over
  the frame's north and south sides, 106 km each, those two lines are 5.4
  pixels apart in the middle, nearly the whole margin of six. Each of those
  sides is now listed in four pieces, which brings the lines within half a
  pixel. The west and east sides were within 0.2 of a pixel as they were.
- The inset's frame is turned by a quarter of a degree against the chart's
  pixels.
- The inset lies 340 km east of Norfolk. The plan said 250 km.
- The FAA's metadata file gives the bounds of the whole sheet, not of the
  chart's body, so it cannot supply the boundary.
- GDAL's warper adds a corner to a cutline at every pixel along its sides.
  With sides that run to the edge of the web map that made millions of
  corners, and the crop ran for more than three minutes before it was
  stopped. On the raster's own projection the corners are not needed, and
  with them turned off GDAL's whole side takes under a minute.
- The crop gives the chart longer edges, and GDAL averages tiles beside an
  edge in floating point. So slightly more pixels differ at the lower zooms
  than before, 869,918 against 859,450, although there are fewer tiles.
- CI's comparison job took 6 minutes 52 seconds, against 3 minutes 25
  seconds for M7. GDAL crops three times there, at about 24 seconds each.
  The boundary check takes about 23 seconds and runs twice, because CI's
  last step repeats the comparison's tests. And viGeo's own tiling took 148
  seconds on that run, against 110 for M7's larger file, while on the Mac
  it got faster, 70 seconds against 90. One run cannot tell whether that
  last part is the machine.

Limits

- One chart has a boundary. The others get theirs with the sample set, in
  M10.
- Where two neighboring charts overlap is not settled. That is M11.
- There is no option to give a boundary of your own.
- A new edition of a chart may sit a pixel or two differently. The limits
  are longitudes and latitudes and do not move. The cut-out has six pixels
  of room around the inset's frame.
- `vigeo-faa-charts` is not on crates.io, and the program now needs it. The
  next release has to publish it too.

### M7 Zoom levels

Added

- `vigeo tile` writes every zoom from full detail down to the zoom at which
  the whole chart fits in one tile: zooms 12 to 5 for a sectional. Each
  lower zoom is made from the one above by averaging blocks of two by two
  pixels.
- `warp`: `average_half_rgba8`, which halves a raster as GDAL's `average`
  does. A color is the mean of the pixels that are not transparent, and the
  alpha is the mean of all four, so the chart's edge turns partly
  transparent without getting darker. Ported from GDAL's overview and
  raster I/O code, in whole numbers throughout.
- `tiles`: a tile's parent, and `fitting_zoom`, the zoom at which a box fits
  in one tile.
- The program builds the lower zooms as it cuts the top one. In PMTiles ID
  order a zoom's tiles finish one parent before they start the next, so a
  parent is made as soon as its children are done, and about four tiles of
  pixels are held per zoom.
- A PMTiles file wants its low zooms first, and they are made last. So the
  tiles wait in a scratch file beside the output, `<output>.scratch`, and
  are copied into the file in ID order at the end. The file stays clustered.
- The comparison covers every zoom, and has two new checks: GDAL's lower
  zooms against viGeo's averaging of GDAL's own tiles, and three pictures
  against the tiles they were cut from.
- The viewer page zooms out to the file's lowest zoom and says which zoom's
  tiles it is drawing.
- `docs/zoom-levels.md`, with pictures of zooms 12, 11 and 10 around
  Washington National Airport.

Decided

- The method is `average`. GDAL made a block of the chart in average,
  bilinear, cubic and lanczos, and all four were readable two levels out.
  Average gave the smallest tiles and no stray tiles, and it can be checked
  against GDAL value by value.
- The lowest zoom is the one at which the whole chart fits in one tile.
  There is no option for the zoom range.
- The ordering through a scratch file lives in the program, not in
  `format-pmtiles`.
- Thresholds for the lower zooms: a value may lie above GDAL's by at most
  one for each zoom below the highest, no value may lie below GDAL's, and
  no alpha value may differ. Zoom 12 stays at no differing pixel.
- The pictures are in the repo, 1.3 MB together.
- The file's size is accepted for now. A smaller tile format is to be taken
  up later, with the tile size.

Verified, on the Washington sectional, edition 99

- 8,626 tiles over zooms 5 to 12, in a file of 276,312,209 bytes. Writing
  it took 90 seconds on one thread, with a peak of 14 MB of memory.
- viGeo and GDAL hold the same tiles at every zoom.
- Zoom 12 is unchanged: no line of its snapshot moved, and still 0 of
  418,840,576 pixels differ from GDAL's.
- At the lower zooms 859,450 of 146,472,960 pixels differ from GDAL's, 0.6
  percent, in 260 of 2,235 tiles. Every differing value is higher in
  viGeo's tile, by 1 at zoom 11 and by at most 2 below. No alpha value
  differs.
- Given GDAL's own tiles of the zoom above, viGeo's averaging gives GDAL's
  tile at every zoom but for means that end in exactly one half, which GDAL
  has one lower in 894,773 of 2,141,137 cases. There is no other difference.
- With viGeo's tiles moved one pixel east or south, every zoom fails by its
  own thresholds.
- Chart text is readable two levels out, at zoom 10, in the pictures and in
  the example page.
- The example page shows the file at every zoom from 12 to 5, with the
  airport markers on their symbols.
- GDAL's `overview.cpp` and `rasterio.cpp` are MIT, by their own headers.
- CI passed on GitHub on commit 0ed08e9, on 2026-11-28. On its Linux machine
  viGeo writes the same 8,626 tiles and the same file, byte for byte, as on
  the Mac, and every zoom passes the comparison.
- This is the first real file with leaf directories: its root holds three
  entries, all pointing at leaves. The independent reader and the PMTiles
  project's browser library both find every tile through them, the library
  also when it reads the file as a local file, the way pmtiles.io does.
- A small file from viGeo's writer, zooms 5 to 8, shows in the PMTiles
  project's viewer at pmtiles.io as soon as it is dropped on a freshly
  opened page.
- The real file shows in that viewer too, as soon as it is dropped on a page
  with no map position in its address. The owner checked it, since the
  browser used for the other checks cannot give that page a local file of
  276 MB. With old coordinates left in the address it came up empty at
  first.

Found

- GDAL builds each lower zoom from the tiles of the zoom above, not from the
  chart. Left to itself it builds no lower zooms.
- GDAL's `average` has two ways of working a color mean. Where a tile's
  surroundings are all opaque it adds whole numbers, and a mean ending in
  one half goes up. Elsewhere it works in floating point with weights a hair
  off one, and such a mean goes up or down with the rounding errors. That is
  why the lower zooms cannot match GDAL's pixel for pixel, and why viGeo's
  value is never the lower one.
- GDAL's own lower zooms are not the same on every processor. Of zoom 11's
  means ending in one half it has 341,015 one lower on CI's Linux machine,
  and 340,986 on the Mac. So the number of pixels that differ from viGeo's
  moves with the machine GDAL runs on: 859,537 on CI and 859,450 on the Mac.
  Both are within the thresholds, which do not depend on it.
- The lower zooms weigh as much as zoom 12: 140 MB of the 276 MB. Averaged
  tiles hold many more colors and compress poorly as PNG. A zoom 11 tile is
  57 KB on average, against 21 KB at zoom 12.
- At zoom 5 the chart lies across a tile boundary, so it has two tiles
  there, not one.
- With bilinear, cubic or lanczos GDAL writes extra, nearly empty tiles one
  tile beyond the data.
- PMTiles has no field for the tile size, and a map takes a file's tiles as
  512 pixels unless told. The PMTiles project's viewer therefore draws
  these 256-pixel tiles twice as large.
- That viewer moves to a file's area only when its address holds no map
  position. Opened with an old position, or given a second file, it stays
  where it was. At a view of the whole world it then shows nothing, because
  the file's lowest zoom is 5, and "fit to bounds" brings the chart up.

Limits

- One method for the lower zooms, and no option for the zoom range.
- One thread. The scratch file needs as much disk space as the output.

### M6 PMTiles output

Added

- `format-pmtiles`: a PMTiles version 3 writer, written from the
  specification. Tiles are added in tile ID order and go straight to the
  file, so only a small record of each stays in memory. The directory is
  split into leaf directories when it outgrows the root. The same tiles give
  the same bytes. One dependency: `miniz_oxide`, for the deflate inside
  gzip.
- `core`: the tile sink interface, which the brief calls the raster sink.
  Finished tiles go in, each with its zoom, column and row.
- `vigeo tile`: an output whose name ends in `.pmtiles` becomes one PMTiles
  file. Any other output is a folder, as before. An existing file is not
  overwritten. Tiles are now cut in tile ID order for both.
- The viewer page opens a PMTiles file, with its `pmtiles` setting.
- The GDAL comparison reads viGeo's tiles out of the PMTiles file, through
  the `pmtiles` crate as an independent reader. That crate is a dependency
  of the tests only. The snapshot has one more line, for the file as a
  whole.

Decided

- Our own writer, not the `pmtiles` crate that M0 recommended.
- Directories and metadata are gzip, as other PMTiles writers make them.
- The output is chosen by its name.
- The metadata holds the chart's name only. Attribution and the "not for
  navigation" wording wait for M8 and M12.
- The example page loads the PMTiles project's browser library from a
  public CDN by default, as it does MapLibre.

Verified, on the Washington sectional, edition 99

- The file is 136,632,466 bytes and holds 6,391 tiles. Writing it took 73
  seconds on one thread, with a peak of 5.0 MB of memory.
- Every tile in the file is byte for byte the tile the folder output gave in
  M5: no line of the per-tile snapshot changed.
- The comparison passes when viGeo's tiles are read from the file: the same
  6,391 tiles as GDAL, and 0 of 418,840,576 pixels differ.
- In the writer's own tests the independent reader reads back every tile,
  also from a file with leaf directories.
- The example page shows the chart from the file, with the markers for DCA
  and ORF on their symbols. The PMTiles project's browser library, version
  4.5.0, reads the header, the metadata and the tiles.
- The file opens in the PMTiles project's own viewer at pmtiles.io. The
  owner dropped it on that page, opened at Washington National Airport at
  zoom 12, and the chart shows. The browser used for the other checks does
  not let a public site read a local address, so this one was his.
- Ruby's built-in web server serves byte ranges. Python's does not.
- The PMTiles specification is in the public domain, and no code was ported,
  so THIRD-PARTY-NOTICES does not change.
- CI passed on GitHub on commit 9e775eb, on 2026-11-28. On its Linux machine
  the comparison passes with the tiles read from the PMTiles file, and the
  file is byte for byte the one a Mac writes.

Found

- The directory for 6,391 tiles is 13,901 bytes, under the root's limit of
  16,257. So this chart needs no leaf directories yet, though the plan
  expected it to. They are built and tested with made-up tiles.
- Asked for a second byte range of a file, Ruby's server can answer "not
  modified", and the PMTiles browser library takes that as an error. The
  viewer page therefore fetches the ranges itself, without the browser's
  cache.
- The `pmtiles` crate can list a file's tiles only with nine more packages.
  The test searches the file's own bounds instead and checks the number
  found against the file's count.
- 723 of the 6,391 tiles repeat one of two contents. Storing those once
  would save 0.6 MB of 137 MB, so it is left out.
- A MapLibre map that is given only the file's address draws nothing from it
  below zoom 11.5, because the file holds zoom 12 only. The PMTiles
  project's viewer is such a map, and it moves to the file's whole area,
  about zoom 6 for this chart. So it starts out empty. Opened with a map
  position in its address it stays there, and the README gives such an
  address. M7's zoomed-out levels will end this.

Limits

- One zoom. Identical tiles are each stored in full. There is no PMTiles
  reader in the library.
- `vigeo-format-pmtiles` is not on crates.io yet.

### M5 GDAL comparison

Added

- `scripts/gdal-tiles.sh`: GDAL's reference tiles for a chart, from the
  pinned container image, set up to do what viGeo does.
- `scripts/gdal-positions.sh` and the reference file it makes: 1,728
  positions on the web map grid and the chart pixel GDAL puts at each.
- `scripts/compare.sh`: both tile sets and the comparison, in one go.
- `crates/cli/tests/against_gdal.rs`: the checks for position, structure,
  pixels and the snapshot, with the thresholds as named constants. It needs
  the `png` crate, for the tests only.
- A snapshot: a checksum for each of viGeo's 6,391 tile files.
- `warp`: `source_positions`, the warp's position step made callable on its
  own, so that the position check runs the code the warp runs.
- A second CI job, "GDAL comparison". It fetches the chart, runs the
  comparison and also runs the other real-chart tests, which CI skipped
  until now.
- `docs/comparison.md`: the setup on both sides, the first results and the
  thresholds.

Changed

- `scripts/fetch-sample.sh` fetches edition 99 of the Washington sectional
  and nothing else, and checks the chart file against its SHA-256. It used
  to fetch whichever edition was current. It asks the FAA first and then
  falls back to our own copy of the FAA's file, which is kept unaltered as
  a release file on the GitHub repo, under the tag
  `sample-chart-washington-99`.

Decided

- Datum: viGeo applies no shift between NAD83 and WGS 84. GDAL's reference
  is made with one named operation that applies none either, so the
  comparison does not depend on the grid files an image carries.
- GDAL's side: nearest neighbor, every pixel projected, zoom 12 given
  explicitly, 256-pixel tiles, blank tiles not written.
- Thresholds, set after the first run: positions within a millionth of a
  chart pixel, and no differing pixel.

Verified, on the Washington sectional, edition 99

- Position: viGeo's farthest from GDAL's is 2.6e-10 of a chart pixel.
- Structure: both write the same 6,391 tiles.
- Pixels: 0 of 418,840,576 differ. No edge ring had to be left out.
- With viGeo's side moved one pixel the checks fail: every position is 1.0
  pixel off, and 18.4 percent of the pixels differ.
- The tiles are byte for byte the ones M4 wrote.
- A fresh download from the pinned address has the pinned checksum. With
  the FAA's address replaced by one that is gone, the script fetched the
  chart from the copy on GitHub.
- CI: the "GDAL comparison" job passed on GitHub on 2026-11-28, on commit
  2a3d5fc, in under three minutes. On its Linux machine the positions agree
  within 2.2e-10 of a chart pixel, no pixel differs, and the snapshot made
  on a Mac matches byte for byte.

Found

- `gdal raster tile` always interpolates positions within 0.125 pixel and
  takes no coordinate operation. The reference is therefore made in two
  steps: `gdal raster reproject` onto the tile grid, then `gdal raster tile`.
- GDAL can leave out blank tiles only when they have transparency, and it
  adds none for a palette chart. The palette is expanded first.
- GDAL as shipped is close but not equal: 0.38 percent of the pixels differ,
  and positions move by up to 0.021 of a chart pixel, or 0.88 m, inside the
  rectangle its Delaware and Maryland grid covers (79.41 W to 75.10 W,
  38.00 N to 39.82 N). The M2 entry said about 0.6 m.
- Inside a PROJ operation, naming a datum moves positions by a tenth of a
  millimetre. Naming the ellipsoid by its axes does not.
- The FAA still serves the edition before the current one, but not the one
  before that. It may stop serving edition 99 about 02/18/2027.
- The FAA's charting FAQ said that all its digital products are in the
  public domain, that no release or credit is needed to use them, and that
  tailored versions are to keep all notations and symbology of the
  originals. The page is no longer on the FAA's site. The Internet Archive
  has it as it stood on 12/31/2025.

Limits

- One chart, one zoom, nearest neighbor, PNG files in a folder.
- The snapshot is the same on the two platforms tried, a Mac and CI's
  Linux. That it is the same on every platform is not claimed. That is M13.

### After M4

- Version 0.0.2 on crates.io, now with `vigeo-warp` and `vigeo-format-png`.
- The project's local settings and scratch files are kept inside its own
  folder, in `.claude/` and `.scratch/`, which git ignores.

### M4 First tiles

Added

- `format-png`, a ninth crate: a small PNG writer with one outside
  dependency, `miniz_oxide`, for the compression.
- `warp`: nearest neighbor reprojection of any raster source between any two
  projections, palette expansion to full color, and the box a raster covers
  in another projection.
- `core`: the geotransform's inverse, ported from GDAL.
- `vigeo tile <file> <folder>`: PNG tiles at the full-detail zoom, as
  `zoom/column/row.png`, with a `--tile-size` option.
- `viewer/index.html`, a bare MapLibre page with airport markers and
  latitude and longitude lines.
- The README says what viGeo is for: small crates that can be used one by
  one and built on, kept thin, with FAA charts as the first use.

Verified, on the Washington sectional, edition 99

- In the viewer, twelve airports sit on their symbols: GAI, DMW, FDK, LNS,
  MDT, ESN, DCA, IAD, BWI, ORF, ACY and CHO. Their positions are the FAA's,
  from its airport data pages, effective 11/26/2026.
- The latitude and longitude lines printed on the chart cross where the map
  says they should, at 39 N 77 W, 36.5 N 76 W, 38 N 79 W and 39.5 N 74.5 W.
- At each of the twelve airports the warp delivers the pixel that the
  chart's own georeferencing puts there. This is an automated test.
- What the PNG writer writes is read back unchanged by an independent
  decoder. Its files are the same size as the `png` crate's or smaller.

Measured

- 256-pixel tiles: zoom 12, 6391 tiles written and 259 empty ones skipped,
  137 MB, 75 seconds on one thread, under 6 MB of memory. A tile is 21 KB on
  average and 66 KB at most.
- 512-pixel tiles: zoom 11, 1641 tiles, the same 137 MB, 60 seconds. The
  pixels are the same. There are a quarter as many files.
- Zoom 12 keeps the chart's detail. With nearest neighbor, text looks
  slightly blocky, as expected at 1.4 times enlargement.

Found

- The FAA lists LNS and MDT under the New York sectional, but the Washington
  chart shows both in its northern strip.
- `gdal raster tile` writes empty tiles unless it is told `--skip-blank`.
  viGeo skips them. M5 has to account for that.
- MapLibre GL JS 6 no longer ships a plain script. The viewer is pinned to
  5.24.1, the newest release that does.

Limits

- Nearest neighbor only, one thread, and only the full-detail zoom.
- The legend and margins are still in the tiles. Cropping is M8.
- Nothing is compared with GDAL's tiles yet. That is M5.
- The tile size is not decided: 256 is the default.

### After M3

- The Rust pin moved from 1.98.1 to 1.100.1, the newest stable release.
- The GeoTIFF reader refuses a Lambert Conformal Conic file that lacks one of
  its two standard parallels. It used to count a missing one as zero.
  libgeotiff does something else again, through a slip that dates from 1999,
  and none of the three gives a projection the file's author meant.
- The crates that have code are prepared for crates.io: version 0.0.1, a link
  to the repo, a short README each, and the license files inside each
  package. The program's package is renamed from `vigeo-cli` to `vigeo`. The
  three crates that are still empty are marked as not for publishing.

### M3 Tile grid

Added

- `core`: a bounding box type.
- `tiles`: tile addresses (zoom 0 to 30, rows counted from the north), the
  grid's arithmetic (pixel sizes, a tile's bounds, the tile at a position,
  the block of tiles that covers a box), the full-detail zoom for a chart,
  and PMTiles tile IDs. The tile size is a parameter with 256 as the default.
- THIRD-PARTY-NOTICES lists two more GDAL files: the grid's constants and the
  tile range rule are ported from GDAL 3.13.3.
- No new dependency.

Verified

- Tile IDs match the table in the PMTiles specification, including
  12/3423/1763, which is ID 19078479.
- Washington DC falls in tiles 11/585/783 and 12/1171/1566. Those were worked
  out by hand from PROJ's Web Mercator position for it.
- `gdal raster tile` counts rows from the north, uses 256-pixel tiles, and
  defines the grid for zooms 0 to 30.
- The Washington sectional's pixels measure 52.0 m at its south edge and
  55.3 m at its north edge on the web map grid. Its full-detail zoom is 12
  with 256-pixel tiles and 11 with 512-pixel tiles.

Found

- GDAL's default deepest zoom is the one whose pixel size is nearest to the
  chart's, not "never enlarge" as the M3 plan guessed. For the Washington
  chart GDAL works with 53.69 m and would also pick zoom 12, though not by
  much: above 54.05 m it would pick zoom 11.
- GDAL nudges each edge of a box by a thousandth of a tile before it chooses
  tiles. A box that barely reaches into a tile on its west or north side does
  not get that tile, and a box that ends on a tile line also gets the tile
  beyond it. The tile range here does the same, so both choose the same
  tiles.
- When GDAL reprojects this chart it warns that it is using several datum
  operations and names the options that pin one. That is the M2 finding
  again, and those options are what M5 needs.

Limits

- A box that crosses the 180 degree meridian is not handled. That belongs
  with the Alaska chart in M10.
- A chart's exact outline on the grid is not worked out here. It depends on
  the warp (M4) and the crop (M8).

### M2 Projection math

Added

- `core`: the projection interface. It converts whole slices of points,
  forward and back. The list of a projection's parameters is renamed from
  `Projection` to `ProjectionParameters` to free the name.
- `proj`: Lambert Conformal Conic (two standard parallels, ellipsoid or
  sphere) and Web Mercator (EPSG:3857), forward and inverse, ported from
  PROJ 9.8.1. `projection_for` builds the projection a chart describes.
- `scripts/proj-reference.sh` and seven reference grids made by PROJ 9.8.1.
- `vigeo info` prints each corner's longitude and latitude, in gdalinfo's
  layout. This was left over from M1.
- THIRD-PARTY-NOTICES now lists PROJ, and two more GDAL files.
- No new dependency.

Verified

- 3014 positions on seven grids agree with PROJ 9.8.1 within 3.8e-9 m
  forward and 3.6e-14 degrees back. The tolerance written into the test is
  one micrometre forward and 1e-11 degrees back, against a chart pixel of
  42.3 m. Positions PROJ refuses come back as not-a-number.
- The five corner lines of `vigeo info` are now identical to GDAL 3.13.3's
  for the Washington sectional, longitude and latitude included.
- Web Mercator matches EPSG:3857 as PROJ and GDAL compute it: the chart's
  four corners taken to Web Mercator agree with GDAL within 1e-8 m.

Found

- PROJ's projection source files carry no copyright or permission notice of
  their own. The ported files quote PROJ's COPYING file instead.
- GDAL does not treat NAD83 and WGS 84 the same everywhere. The pinned image
  holds the datum grid for Delaware and Maryland, and inside that area GDAL
  moves positions by up to about 0.6 m, which is 0.014 of a chart pixel.
  Elsewhere on the chart it applies no shift. With other grid files
  installed, GDAL's answer would differ. viGeo applies no shift anywhere.
  How the M5 comparison should handle this is still to be decided.

Limits

- No datum shifts, and no projections other than these two.
- Identical results across platforms are not claimed yet. The math uses the
  platform's own sin, tan, log and power functions. That is M13.

### M1 Read a chart

Added

- `core`: the first shared types (pixel window, data type, color table,
  geotransform, coordinate system description) and the raster source
  interface.
- `format-geotiff`: a reader for classic TIFF in strips, with no compression
  or LZW, 8-bit palette pixels and windowed reads. The georeferencing and the
  color table are read the way GDAL 3.13.3 reads them, in code ported from
  GDAL. Anything outside that set is refused with a clear message.
- `vigeo info <file>`: size, projection parameters, origin, pixel size,
  corner coordinates and color table.
- `scripts/gdal-info.sh`, which runs GDAL 3.13.3 from its official container
  image, and GDAL's saved report on the sample chart.
- One dependency: `weezl` 0.2, for LZW.
- THIRD-PARTY-NOTICES now lists GDAL and its bundled libgeotiff.

Verified, on the Washington sectional, edition 99

- `vigeo info` prints the same text as GDAL 3.13.3 for the size, the origin,
  the pixel size, the five corners, the projection and its six parameters,
  the ellipsoid, the band line and all 256 color table entries.
- A 256 x 256 window and all 206 million pixels are identical to libtiff's.
- Opening the chart allocates 159 KB. Reading allocates 36 KB once, and no
  more for a window of 8192 x 8192 than for one of 256 x 256. The window's
  buffer is the caller's.
- The chart has 206 megapixels. The brief's estimate of 200 is confirmed for
  this one chart.

Found

- GDAL does not report the inverse flattening stored in the file
  (298.2572221010002). It computes it back from the ellipsoid's axes and gets
  298.257222101004. The reader does the same.
- GDAL divides TIFF color map values by 257, unless they are all multiples of
  256 or all below 256.

Limits

- Corners are reported in the chart's projected coordinates only. Longitude
  and latitude need the inverse projection, which is M2.
- CI has no chart file. It runs the tests on small built-in TIFFs. The six
  tests on the real chart are skipped there.

### M0 Scaffold and research

Added

- Cargo workspace with eight empty crates. Folders keep the brief's names;
  packages are named `vigeo-<folder>` and the program is `vigeo`.
- Rust toolchain pinned to 1.98.1 in `rust-toolchain.toml`.
- CI workflow that checks formatting, clippy and tests.
- LICENSE (MIT), README, THIRD-PARTY-NOTICES and CLAUDE.md.
- `scripts/fetch-sample.sh`, which fetches the current Washington sectional
  into the git-ignored `testdata/` folder.
- `docs/crates.md`, the evaluation of candidate crates. It recommends writing
  our own TIFF reader on the `weezl` LZW crate, using the `pmtiles` crate for
  output, and writing our own projection math ported from PROJ.

Verified

- The FAA chart lookup service (`external-api.faa.gov/apra`) answers without
  credentials. It gives the edition date, the edition number and the download
  address on `aeronav.faa.gov`.
- The Washington sectional is 16708 × 12341 pixels (206 megapixels), 300 dpi,
  8-bit palette, LZW, one row per strip.
- Ten of its 12341 strips carry stray data after the end of the row. A reader
  must stop decoding at the row's length, as libtiff does.
- CI passed on GitHub on 2026-11-28, on the first push of `main` (commit
  0b201be), with the pinned Rust 1.98.1.
