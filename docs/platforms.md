# Other platforms

Milestone M13 is about the machines that viGeo runs on besides a Mac or a
Linux PC: a web browser, a 64-bit Raspberry Pi, Android and iOS. This page
says which targets there are, how each is built, what was compared with the
desktop, how long the program took and how much memory it used, and what is
not checked yet.

**Where it stands on 2026-12-18.** The code is in nine commits, `1d48393` to
`a143e69`. Three commits of docs follow them, `148fd21` to `3739015`. The
owner said "Yes, push" on 2026-12-18, and all twelve went to `main`. CI run
50408602332, on commit `3739015`, passed all 13 jobs. "On GitHub" below has
what each showed. M13's "done when" in the brief is: "all targets build in
CI. Outputs match on one chart." It is met. Washington, tiled in Node from the
browser's build and tiled on GitHub's Arm machine, passes the snapshot test,
and the file from Node has the desktop's SHA-256. M13 is finished, with one
part of the plan still open: time and memory on a real phone and on a real
Raspberry Pi.

**The result.** On every platform that ran the program, it wrote the same
bytes as the desktop's for every chart that was tried. That is 56 charts on
the Mac and on Linux on Arm in a container, two charts as wasm on the Mac, in
Bun and in browsers, and, on GitHub, Washington on Linux on Arm and as wasm in
Node. On GitHub's x86-64 machine the eight comparisons with GDAL passed with
M13's code. A browser page that runs the program was driven in the Claude
app's browser pane and in Safari in Xcode's iOS simulator. The Android and
iOS builds link in CI, and nothing ran there. No phone and no Raspberry Pi
was timed.

**Since M15 (2026-12-22).** M15 made tiles of 512 pixels the default and changed
how a tile's PNG is written. The program now writes other bytes than it did in
M13, with the same pixels. This page is the record of M13, made with M13's
program: tiles of 256 pixels, each a full-color PNG with alpha, and zoom 12 as a
sectional's highest zoom. So the sizes, tile counts, zooms, times and memory
below are those of the earlier form, and they were not made again, except where
a sentence says so: the table of the two PMTiles files, under the second heading
"The files", gives the files that the program writes since M15. CI runs on
M15's form since it came into `main`: there the browser's build, in Node, and
the Arm machine give the new form's bytes for Washington, by the snapshot's
test. Their times and memory in the new form were not read. "Not checked yet"
lists that.

## The targets

| Platform | Job in `ci.yml` | Machine | Rust target | Linked with | What runs | What is compared |
|---|---|---|---|---|---|---|
| Raspberry Pi | `pi` | GitHub's Arm Linux machine, `ubuntu-24.04-arm` | the machine's own: `aarch64-unknown-linux-gnu` | the machine's own linker | all tests, then `vigeo tile` on Washington | Washington against the snapshot |
| Browser | `browser` | `ubuntu-latest` | `wasm32-wasip1` | Rust's own linker, nothing more | the tests of `vigeo-proj`, then `vigeo tile` on Washington, both in Node with our host | the grid of bits of the tests; Washington against the snapshot |
| Library crates in other wasm programs | `browser`, the same job | `ubuntu-latest` | `wasm32-unknown-unknown` | not linked: the eight library crates only | nothing | nothing |
| Android | `android` | `ubuntu-latest` | `aarch64-linux-android` | the Android NDK's clang, for API level 21 | nothing | nothing |
| iOS | `ios` | `macos-latest` | `aarch64-apple-ios` | Xcode's iOS SDK | nothing | nothing |

The `check` job, which is older than M13, runs all the tests on
`ubuntu-latest`, an x86-64 Linux machine. Since M13 that includes the test
of the bits (below). So x86-64 is covered by that job, and the test passed
there in run 50408602332: x86-64 gives the same three numbers.

- **The images that ran** in run 50408602332, from the logs. `ubuntu-latest`
  was the image `ubuntu-26.04`, version 20261214.36.1, on x86-64.
  `ubuntu-24.04-arm` was an image of version 20261213.212.1. `macos-latest`
  was the image `macos-26-arm64`, version 20261207.0551.1. The plan had read
  Ubuntu 24.04 for `ubuntu-latest`, with Node 22.23.5. That did not apply:
  `browser` and `android` ran on Ubuntu 26.04, and the Node on it was
  v24.24.0.
- **"Raspberry Pi" means a 64-bit Raspberry Pi OS.** The plan lists the Pi 3,
  4 and 5, the 400 and 500, and the Zero 2 W as the models that take such a
  system, and the Pi 1, the Pi 2, the Zero and the Zero W as the ones that
  do not. That is the plan's list. No Pi was tried.
- **GitHub's Arm machine is not a Pi.** It has the same kind of processor
  and system, so the same program runs on both. GitHub's documentation said
  when the plan was written on 2026-12-16 that it has 4 cores, 16 GB of
  memory and 14 GB of disk. The program took 4 threads there, and its default
  is one thread for each core. The memory and the disk were not checked on
  the machine. Its time and its memory are its own, and they stand in for a
  Pi's.
- **Android and iOS build the whole program**, not only the crates. That
  also proves that it links, and in run 50408602332 both jobs built and
  linked it. Nothing runs there, and nobody would run the program on iOS: an
  app would use the crates, and M13 has no app.
- **The API level of the Android build is 21.** That is Claude's choice, not
  the owner's. Rust's page for the target names no lowest level.
- **The library crates for `wasm32-unknown-unknown`** are built so that
  others can use them in wasm programs of their own. That target has no
  files and no clock, which the program needs, so the program is not built
  for it.

## The same bytes on every platform

### What was wrong

The projections in `crates/proj` called twelve math functions of Rust's
standard library: `sin`, `cos`, `tan`, `atan`, `atan2`, `asinh`, `atanh`,
`sinh`, `exp`, the natural logarithm, `powf` and `hypot`. The standard
library takes those from each system's own math library, and Rust does not
promise the same last digits on every system.
[comparison.md](comparison.md) quotes what Rust's documentation says.

This was measured on 2026-12-16 and 2026-12-17, while the plan was made. A
program that is not in the repo worked out viGeo's positions on copies of
the code at commit `69f435b`, built for macOS and for Linux on Arm (Rust's
target `aarch64-unknown-linux-musl`, run in GDAL's container). With the
standard library's functions:

- On the Washington sheet, of 17,981,600 sampled positions, 3,042,324
  (16.919 percent) had other bits on Linux than on the Mac. The largest
  difference was 1.346e-10 of a chart pixel, in the row. In the column it was
  7.3e-12.
- On the Kansas City sheet, 3,038,815 of 17,981,600 (16.900 percent) had
  other bits, and the largest difference was 1.021e-10.
- For all 54 charts then in the set, every position of every top-zoom tile
  that the sheet's outline reaches was worked out: 26.8 billion positions in
  408,972 tiles. In all 408,972 tiles, at least one position had other bits
  on Linux than on the Mac.

The earlier measurement in [comparison.md](comparison.md) found 6.9e-11 as the
largest difference, from 1,452 and 1,728 positions. The wider one is the
larger.

A pixel takes the chart pixel in which its center falls. So other last bits
change a pixel only where a center lies almost on the line between two chart
pixels. Of the 48.2 billion column and row values of the 54 charts, 10 lie
within 1e-10 of a chart pixel from the value where the chart pixel changes.
The closest, on the Cincinnati sheet, is 5.46e-12 of a chart pixel from it.
In those 54 charts no tile differed between the Mac and Linux: all 54 tile
files, built for Linux on Arm, had the published bytes. That held for this
edition of each chart. It was not a property of the program. The plan also
expected that each new platform would bring a math library of its own.

### What M13 did

The owner accepted two changes together on 2026-12-17.

1. **Math functions of its own.** `crates/proj/src/math/` holds the parts of
   the `libm` crate, version 0.2.16, that those twelve functions need:
   twenty files copied from the crate, a `mod.rs` and a file of tests. The
   crate is plain Rust, from the Rust project, under the MIT license. Each
   file starts with the origin header and the notice of the file it comes
   from. Where a file has none of its own, it carries the crate's MIT license
   text. `THIRD-PARTY-NOTICES.md` lists them with their license texts.
   viGeo has no new dependency, in the program or in the tests.
2. **A latitude's math once for a row of pixels.** A tile's positions come
   row by row, and every pixel of a row has the same latitude. The forward
   step of the Lambert Conformal Conic projection works out the cone's radius
   from the latitude alone, and the inverse step of Web Mercator works out
   the latitude from `y` alone. Each now keeps the last value it worked out,
   with the bits of the number it came from. A point with the same bits takes
   that value. Any other point works its own out and keeps it. A point that
   is refused keeps nothing. Each call of `forward` or `inverse` starts with
   nothing kept. This is no approximation. It is the same function of the same
   number, called once for a row where it was called for each pixel, so every
   position keeps its bits.

Two smaller facts go with these.

- **`hypot` in `crates/tiles`.** `finest_pixel_size` in `zoom.rs` called
  `hypot` to choose the zoom. It is a square root now, of the sum of two
  squares. The steps are a few metres, far from overflow, and the square
  root is exact everywhere.
- **`sqrt` and `abs` stay the standard library's.** Both are exact
  everywhere.

What the copy leaves out, and what it changes:

- Tables are read with bounds checks, where the crate has `unsafe` code.
- The statements that only raise floating-point flags are left out.
- The part for angles of 2^20 times pi/2 radians (about 1.6 million) and more
  is left out. `sin`, `cos` and `tan` give not-a-number there, and a test
  says so. The projections refuse a latitude beyond 90 degrees and a
  longitude beyond 10 radians before they call any of these functions.

**Why a copy and not the crate.** The owner first accepted the crate as a
dependency. He then found it big for what viGeo needs: 146 files and 19,676
lines, for twelve functions. On 2026-12-17 he said "Yes, use the copy". There
is a second reason. A later version of the crate may give other last digits:
the plan notes that its version 0.2.12 changed the method of one function,
`cbrt`, which viGeo does not call. The lock file holds viGeo to one version,
but not someone who builds on `vigeo-proj`. A copy cannot change.

**Why both changes.** M9 left the projection math alone, because a shortcut
would have cost the pixel-for-pixel match with GDAL. The second change is not
a shortcut: it moves no bit. It pays for the first. The crate's functions
alone took more time, as the table in "What it cost in time" shows.

### The test of the bits

`crates/proj/tests/same_bits.rs` works out fixed grids of positions with the
projections and holds the bits of every result against a number written in
the test. Equal tiles cannot show that the positions are equal: a position's
last bits change a pixel only where its center lies almost on a line between
two chart pixels.

There are three parts, and each has one number.

| Part | Positions | Number |
|---|---|---|
| 1. From the web map to the chart, as the tiler does it for each pixel | 252,928 | `0xd504_c266_2355_9ef7` |
| 2. From the chart to the web map | 252,928 | `0xf34f_4e25_5a0e_6052` |
| 3. Web Mercator alone, forward and inverse | 114,069, of which 49 are refused | `0x8e76_8d99_1a92_bfc7` |

- **The cones.** Parts 1 and 2 use 76 Lambert Conformal Conic cones: the six
  of the tests against PROJ, two more spheres, 48 with their parallels as far
  apart as a sectional's (5.33 degrees), and 20 with wide parallels, 18 to
  about 45 degrees apart. For each cone there is a block of 48 by 48
  positions and one of 32 by 32.
- **The number.** It is FNV-1a over the bits of the coordinates, 64 bits. A
  not-a-number goes in as one fixed word, because its sign and payload differ
  between processors, and WebAssembly does not fix them at all.
- **Rows.** In parts 1 and 2 every position is also worked out alone, and in
  part 3 every position of the inverse step is. The test requires the same
  bits as for the whole slice. That checks the row cache.
- **No chart, no thread.** The test needs no chart and no other file. It
  starts no thread and uses only the crate's public interface, so it runs
  wherever the tests run, wasm included.
- **The numbers were made on a Mac with Apple silicon on 2026-12-18.** Every
  platform must give the same ones.

The 20 wide cones have a reason. The first form of the test did not notice
the logarithm when it was taken from the standard library again. A cone calls
`log` when it is set up, and not for each position, and on the Mac the
standard library's `ln` gave the copy's bits for every cone of the first 56.
So the 20 wide cones were added. With them, 8 of the 20 give other bits on
the Mac when `ln` is the standard library's.

### What was checked

| What | Where | Result |
|---|---|---|
| The copy against the crate: 15 functions, the twelve and the three that they call | The Mac, in a scratch crate outside the repo that used the crate's source | At least 20 million inputs for each function, 0 results with other bits |
| The positions of every top-zoom tile of the 54 charts of the planning measurement, worked out with the repo's copy, against the checksums saved from the crate | The Mac, with a scratch program | 54 of 54 charts the same |
| The 56 charts of the published set (release `charts-2026-10-29-5`), tiled again with the new code and held against the published files by SHA-256 | The Mac | 56 of 56 the same, in 623 s for the whole set |
| The same | Linux on Arm, `aarch64-unknown-linux-musl`, in GDAL's container, no network | 56 of 56 the same, in 1,315 s |
| `same_bits.rs`, three numbers | The Mac, a debug build and a release build | The numbers in the table above |
| `same_bits.rs` | Linux on Arm, musl, in the container | The same three numbers |
| `same_bits.rs` | `wasm32-wasip1`, run by Bun 1.4.4 with our host as cargo's runner | The same three numbers |
| `same_bits.rs` | x86-64 Linux, the `check` job on GitHub (run 50408602332) | The three tests pass: the same three numbers |
| `same_bits.rs`, with the 22 unit tests and the 9 tests against PROJ | Linux on Arm with glibc, the `pi` job on GitHub. The Mac's check in the container was musl | All pass |
| `same_bits.rs`, with the 22 unit tests and the 9 tests against PROJ | `wasm32-wasip1`, run by Node v24.24.0 with `run.mjs` as cargo's runner, the `browser` job on GitHub | All pass |
| Washington, tiled with the program's own settings, against the snapshot | Linux on Arm with glibc, the `pi` job on GitHub | The snapshot test passes |
| Washington, tiled in wasm, against the snapshot | Node v24.24.0, the `browser` job on GitHub | The snapshot test passes. The file's SHA-256 is the desktop's |

- **The copy is in the repo as a table.** The repo has no `libm` dependency,
  not even in tests. `crates/proj/src/math/tests.rs` keeps a small table of
  inputs and results for each of the 15 functions, made by calling the
  crate. The copy was never used to make a row.
- **The test can fail.** Each of the twelve functions was taken from the
  standard library again, one at a time, in scratch, on the Mac. Each time
  at least one of the three numbers changed. This was not tried on Linux.
- **The row cache moves no bit.** The test with the 20 wide cones gives the
  same numbers with the cache and without it, and all 56 files keep their
  bytes.
- **The tests of `crates/proj` in wasm.** Under Bun on the Mac, with our host,
  22 unit tests, the 9 tests against PROJ and the 3 of `same_bits.rs` pass.
  Under Node v24.24.0 on GitHub, in the `browser` job, the same 22, 9 and 3
  pass.
- **The positions in CI.** The comparison's `positions` lines are the same on
  GitHub's x86-64 machine as on the Mac, for seven charts, digit for digit.
  The reference positions in CI are the repo's saved files, the same on both.
  [comparison.md](comparison.md) has the lines.

### What it cost in time

**With the crate, in a scratch copy.** While planning, on 2026-12-16 and
2026-12-17, a scratch copy of the code used the `libm` crate itself in place
of the standard library's functions, and then the same with each latitude
worked out once for a row. On one thread of the Mac, the smallest of three
runs each, with other work on the machine:

| | A position | Washington, processor time | Washington, clock |
|---|---|---|---|
| The standard library's functions | 48.8 ns | 49.69 s | 55.44 s |
| The crate's functions | 100.8 ns | 70.40 s | 78.13 s |
| The crate's functions, each latitude once | 9.5 ns | 37.38 s | 40.12 s |

The position times are of the projection step alone, over 19,660,800
positions. These numbers are of the scratch copy, which is not in the repo.
In that copy the crate's functions alone gave the same tile bytes for all 54
charts. They made the position step slower, as the table shows, and that is
why the second change is made together with the first.

**With the repo's copy.** The Washington sectional on the Mac with 8 cores,
`vigeo tile`, with the program as it was before M13's first commit
("before") and at the end of step 1 of M13 ("after"): the copy, the test,
the row cache and the square root in `crates/tiles`. Three runs each, on
2026-12-18, with browsers open on the machine, with `/usr/bin/time -l`.
Smallest of three:

| | One thread, clock | One thread, processor time (user) | 8 threads, clock |
|---|---|---|---|
| Before | 59.7 s | 53.1 s | 12.3 s |
| After | 36.0 s | 35.3 s | 7.2 s |

[speed.md](speed.md) has all the runs. The output is the same file both
ways: 243,696,947 bytes, SHA-256
`ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`, which is
M13's file, with tiles of 256 pixels. The peak
resident memory was the same within the noise, about 27 to 35 MB on one thread
and 127 to 135 MB on 8.

## The browser

### Which way

A browser has no files for a wasm program, no scratch file, no clock and no
way to print. The program needs all four. The plan weighed two ways, and the
owner accepted the first on 2026-12-17.

| | A. The program as it is | B. A library and a browser crate |
|---|---|---|
| Rust target | `wasm32-wasip1`, whose standard library asks its host for files and a clock | `wasm32-unknown-unknown`, whose standard library has neither |
| Rust code to change | none | the tiler taken apart into a library that is given readers and writers, and a new crate |
| JavaScript | our own small host, for 18 calls | our own glue, or the `wasm-bindgen` crate |
| What is compared | the same program as on the desktop | a second front end |

Way A was taken. Its weak side, by the plan, is that Rust describes the
target as one kept "for historical compatibility", and its interface gets no
new work. Way B has one advantage that matters later, because an app on a
phone needs the same library. It is proposed for the milestone in which an
app needs it.

### How it is built

```sh
rustup target add wasm32-wasip1
scripts/browser.sh
```

The script builds the program with
`cargo build --release --locked -p vigeo --target wasm32-wasip1` and copies it
to `browser/vigeo.wasm`. Git ignores that file. It is 949,506 bytes. The
program builds for this target with no change to its Rust code.

(Dated note, 2026-12-21: the size above is of the build of 2026-12-18. The
build of 2026-12-21, after the changes of M14, is 953,471 bytes. The import
sections of the two files, read for this note, name the same 18 functions.
The new build was run under Bun with the terminal area chart and gave the
desktop's SHA-256.)

With arguments, the script runs the program in Node:
`scripts/browser.sh tile testdata/<chart>.tif out/<name>.pmtiles`. That needs
Node. The Mac has no Node, so that form was not run there: Bun 1.4.4 ran
`browser/run.mjs` in Node's place. On GitHub the `browser` job runs
`node browser/run.mjs` itself and not this form of the script, so the form
was not run there either. Node v24.24.0 ran `run.mjs` on GitHub. An older
Node was not tried. The plan had read that the Ubuntu 24.04 image has Node
22.23.5 and the comments in the code said "Node 22 or later", but the
image that ran was Ubuntu 26.04, with Node v24.24.0. The comments now say
that Node 24 ran it and that an older Node was not tried.

### The files

- **`browser/host.js`** is the host, plain JavaScript with no library. A wasm
  program cannot open a file, read the clock or print by itself. It asks its
  host, through the calls of WASI preview 1. The program asks for 18:
  `args_sizes_get`, `args_get`, `environ_sizes_get`, `environ_get`,
  `clock_time_get`, `fd_close`, `fd_fdstat_get`, `fd_prestat_get`,
  `fd_prestat_dir_name`, `fd_read`, `fd_readdir`, `fd_seek`, `fd_write`,
  `path_create_directory`, `path_filestat_get`, `path_open`,
  `path_unlink_file` and `proc_exit`. Rust's test programs ask for three
  more, `random_get`, `fd_filestat_get` and `sched_yield`, and the host has
  them so that cargo's tests can run under it. A program that asks for any
  other call is refused before it starts, with the call's name.
  - The host gives the program one folder, `/`, and no folders below it. It
    hands each path to the place's own code, which has three calls, `stat`,
    `open` and `unlink`. A path with a `..` part is refused.
  - No file is held in memory. The bytes go between the program's memory and
    the open file a piece at a time.
  - The clock calls give nanoseconds. Id 0 is the clock of the day, from
    `Date.now()`, and id 1 is the timer, from `performance.now()`. The
    program gets no environment variables.
  - A trap, which is how a Rust panic ends, is told as a line, and the exit
    code is then 134.
- **`browser/worker.js`** runs the program for the page, in a module worker.
  The page sends `{ chart, name, options }`. The worker runs
  `vigeo tile /<name> /output.pmtiles <options>`, and sends back each line
  the program prints as it comes, and at the end `{ code, size, sha256,
  seconds, memory }`.
  - The chart is the file that the user picked, read with `FileReaderSync`.
    The program reads it in tens of thousands of pieces of a few kilobytes,
    and each call of `FileReaderSync` costs far more than the copy. So a read
    that the last fetch does not hold fetches the next 1 MB, and the reads
    after it come from that. One such window is held for each open chart
    file, and no more. The terminal area chart took 34.1 s with the window
    and 40.9 s without it, in the app's browser pane under equal load, with
    the same bytes.
  - The output and the scratch file are in the page's private storage (the
    origin private file system), under the fixed names `output.pmtiles` and
    `output.pmtiles.scratch`. The program's calls are not asynchronous, and
    the handle that reads and writes at an offset comes from an asynchronous
    call. So both handles are opened before the program starts, and the
    program is shown a file only when it makes one.
  - The worker works out the output's SHA-256 itself, from pieces of 1 MB that
    it reads from the stored file, because the browser's own
    `crypto.subtle.digest` takes a whole file in memory and an output may be
    244 MB.
  - When the run ends, the scratch file is removed. An output of a failed run
    is removed too. The output of a good run stays, for the page to save. A
    chart must keep its real file name, because the program finds a chart's
    boundary by it. One worker makes one run.
- **`browser/run.mjs`** gives the same host real files in Node, for CI. The
  program sees the folder that Node runs in as its root and names its files by
  paths from there. A run there checks our host and not Node's own WASI, which
  Node calls experimental. When its first argument ends in `.wasm`, that file
  is the program. That is the shape that cargo wants of a runner for tests.
- **`browser/index.html`** is the page. It is bare: no library and no other
  server. It tells in plain words when the browser cannot run it: no https and
  no localhost, no private storage, or a worker that cannot read and write
  that storage directly. It shows how much storage the browser offers. You pick
  a `.tif` or `.tiff` file, and the page starts a new worker for it and shows
  the program's lines as they come. At the end it shows the size, the SHA-256,
  the time, and the size the program's memory grew to. It offers a link to save
  the PMTiles file, which the browser reads from storage when it saves, so the
  page does not read it, and a button that removes the file. A file that an
  earlier visit left is offered again. If a scratch file is still there, the
  earlier run did not end, and the tile file is not whole, so both are removed.
  The page gives the program no option. It has no map: `viewer/` shows maps.
  It says that the tiles are not for navigation. (Dated note, 2026-12-21: the
  page now also has a paragraph with a link to the sample chart's zip file,
  edition 99, and one to `../notices/`, which `scripts/page.sh` puts in the
  public site's folder, beside `browser/`.)
- **`browser/package.json`** is one line, `{ "private": true, "type":
  "module" }`, so that Node loads the `.js` files as modules.
- **`scripts/browser.sh`** builds the wasm file, as above.

### Trying the page

```sh
scripts/browser.sh
python3 -m http.server 8741 --bind 127.0.0.1 --directory browser
```

Then open <http://localhost:8741/>. The page must be on https or on
localhost, because the browser keeps the tile file in storage that only such
a page may use.

This command was tried on 2026-12-18. With `curl -I`, `index.html`,
`worker.js`, `host.js` and `vigeo.wasm` each answer with 200. The page was
then opened from that server in the app's browser pane, at the address
above. It found nothing missing. A small file that is not a chart went
through the worker, the host and the program, and the program gave its own
message, "malformed TIFF: this is not a TIFF file". No chart was tiled from
that server. The runs in the tables below were served by a scratch server,
from the same files. No other web server was tried.

### The limits

- **One thread.** `--threads` above 1 is refused in wasm, before any file is
  made. The program prints one line, "vigeo: the program runs on one thread
  in WebAssembly, so --threads cannot be above 1", and ends with status 2, as
  it does for other bad arguments. With no `--threads`, and with `--threads
  1`, it works as before. (Run under Bun on 2026-12-21. The `browser` job of
  CI runs the same command in Node, and fails unless the program refuses.)
  Before that the program started a thread and stopped at a panic, "failed to
  spawn thread", and the scratch file stayed. The page gives no option, and
  threads in the browser are not part of M13.
- **No folder of tiles.** The host answers `fd_readdir` and
  `path_create_directory` with "not supported". An output with a name that
  does not end in `.pmtiles` fails, and the program reports os error 58. In
  Node, with `run.mjs`, the folder for the file must exist first.
- **Storage.** A sectional needs about 490 MB of the page's private storage
  while the program runs and 244 MB after. These are worked out from the sizes
  of the tile file and its scratch file. They were not measured. The browser
  pane of the Claude app offered the page about 3,141 MB. Those sizes are of
  M13's file. By the same arithmetic M15's Washington file, 148,954,035 bytes,
  needs about 300 MB while the program runs and 149 MB after. That was not
  measured either.
- **Which browsers have the private storage.** Safari since version 15.2,
  also on iOS, Chrome since 102 and Firefox since 111. This was read from MDN
  and caniuse on 2026-12-16. It was not tried on old versions. The page checks
  what it needs and does not go by the version.
- **Only two charts were tiled in wasm.** The Baltimore-Washington terminal
  area chart and the Washington sectional.

## What was compared, the times and the memory

### The files

Both files are made on the Mac by the normal program, with no options. The
table gives them as the program writes them since M15, with tiles of 512
pixels.

| Chart | Bytes | SHA-256 |
|---|---|---|
| Baltimore-Washington terminal area chart | 89,158,053 | `31e9af824023811e43571a8c276167717917387b46ea31f4ec1bfb8bf14f8e9a` |
| Washington sectional | 148,954,035 | `9bb644fe9a448f29ea00f76603fa91bc26bd4f554c64c68127ae9df03c10662a` |

The runs of M13 below were made with M13's files. The terminal area chart's
was 146,537,309 bytes, SHA-256
`0ef2a70ab960a34b4ccbf91dd3410b7f83d9e1a1e5730aade0b2126e889c9473`, and the
Washington sectional's was 243,696,947 bytes, SHA-256
`ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`. Where
this page says "the desktop's SHA-256" or "the same bytes as the desktop's
file" for those runs, it means those two.

With the `--description` and `--attribution` of the published set, the
terminal area chart in wasm gave the published file's SHA-256 as well:
`43d059634e9f0d36965e2af73e8d7e1c295c3d91734e3bd49e2ee9565d521127`, 146,537,581
bytes. That is the published file of the sets made before M15.

### The program in wasm

Each result below is the same bytes as the desktop's file: the same size and
the same SHA-256. All but the last row were made on the same Mac, on
2026-12-18. The last row was made on GitHub, in run 50408602332 of the same
day.

| Where | Chart | Time | wasm memory |
|---|---|---|---|
| Bun 1.4.4, `run.mjs` | terminal area chart | 29.8 s | not recorded; the program's own count was 16.9 MB at most |
| Bun 1.4.4, `run.mjs` | Washington | 53.6 s | not recorded; the program's own count was 19.5 MB at most |
| The Claude app's browser pane (Chromium), the page `index.html` | terminal area chart | 32.8 s | 18.7 MB (18,743,296 bytes); the program's own count was 16.9 MB |
| Chrome 159 | Washington | 59.5 s | 21,692,416 bytes (21.7 MB) |
| Safari 27.3 | Washington | 53.0 s | 21,692,416 bytes |
| Firefox 140 | Washington | 69.6 s | 21,692,416 bytes |
| Safari in Xcode's simulator (iPhone 18 Pro, iOS 27.3), from the Mac's localhost | terminal area chart | 45.7 s | 18,743,296 bytes |
| The same simulator | Washington | 54.9 s | 21,692,416 bytes |
| The same simulator, a real pick of the file through the page's own Files picker | terminal area chart | 32.4 s | 18.7 MB; the program's own count was 16.9 MB at most |
| Node v24.24.0 on GitHub's x86-64 machine (`browser` job), `run.mjs` | Washington | 103.0 s | not recorded; the program's own count was 19.5 MB at most |

- **The time** is the program's own. **The wasm memory** is the size that
  the program's memory grew to. The program's own count is the peak that its
  counting allocator reports.
- **The rows for Chrome, Safari, Firefox and the first two simulator rows**
  were made one at a time, with a scratch page that fetches the chart from
  the local server and starts the same `worker.js` by itself. The page is not
  in the repo. It did not use the file picker. An earlier round with several
  of them running at once gave 59.3 s (Chrome), 55.7 s (Safari) and 110.4 s
  (Firefox), with the same bytes.
- **The simulator runs on the Mac's processor.** Its times are not a phone's.
  The last row was made while the eight comparisons ran on the Mac, so its
  time is not clean.
- **The memory of the browser's own process was not measured.**
- **On the desktop**, the same Mac takes 36.0 s for Washington on one thread
  (the table above).
- **The GitHub row is another machine.** Its 103.0 s on one thread is not set
  against the Mac's times, and no native program was timed on one thread on
  that machine, so it says nothing of what wasm costs there. The program's
  own count, 19.5 MB, is the same as in Bun on the Mac.

**The page itself.** `index.html` was driven in the app's browser pane. A
run of the terminal area chart was made there, with the file handed to the
page's own input by a script, because the pane's upload tool takes 10 MB at
most. A real pick of a small file that is not a chart showed the program's own
error message. The pane also showed the save link's name, address and size
(the link was not clicked, so nothing was downloaded), the Remove button, the
offer of a file that an earlier visit left, the removal of what a broken-off
run left, and the messages where the page cannot work.

In Safari in the simulator, the page loaded and offered the file that an earlier
run had left, and its Remove button emptied the storage. A real pick of the
terminal area chart then ran: the chart was put into the simulator's "On My
iPhone" folder and picked through the Files picker. It gave 146,537,309 bytes
(M13's file) with the desktop's SHA-256, in 32.4 s. The page said "The program's
memory grew to 18.7 MB", and the Remove button emptied the storage again.

The file picker was used in the app's browser pane, with a small file, and in
the simulator's Safari, with the terminal area chart. It was not used in
Chrome, Safari or Firefox on the Mac, where the scratch page started the same
worker.

### The CI jobs, tried on the Mac

M13 added four jobs to `.github/workflows/ci.yml`: `browser`, `pi`, `android`
and `ios`. Before they ran on GitHub, their commands were tried on the Mac, on
2026-12-18. "On GitHub", after this part, tells what they gave there. On the
Mac:

- **The library crates for `wasm32-unknown-unknown`**, the build command of
  the `browser` job: tried, and the eight crates build.
- **The `pi` job's commands, natively on the Mac.** Washington on 8 threads
  took 7.3 s and held 104.8 MB at most by the program's count, and its bytes
  are the snapshot's.
- **The `browser` job's commands, with Bun in Node's place.** Washington
  took 53.6 s, and the file is the desktop's bytes (the table above).
- **The snapshot test**, `the_same_tiles_as_the_snapshot`. It passes on
  Washington's file. It fails, as it must, on that file with one bit changed,
  and it names the tile 11/575/778 and the file. It fails on tiles of 512
  pixels too, which was not the default then: 5,039 tiles are gone and 1,828
  are changed.

### On GitHub

The twelve commits `1d48393` to `3739015` were pushed to `main` on
2026-12-18, when the owner said "Yes, push". CI run 50408602332 ran on commit
`3739015`, from 23:14:44 to 23:24:28 UTC. All 13 jobs passed: `check`, the
eight `compare` jobs, `browser`, `pi`, `android` and `ios`. What follows is
read from the run's logs. The run was made with M13's program, with tiles of
256 pixels, and its lines are quoted as they were.

- **`check`**, 1 min 14 s, on x86-64 Linux, toolchain
  `1.100.1-x86_64-unknown-linux-gnu`. `cargo fmt`, clippy and all the tests
  pass. The three tests of `same_bits.rs` pass there, so x86-64 gives the same
  three numbers as the Mac, Linux on Arm and wasm.
- **`pi`**, 1 min 19 s. `rustup` is on the image, and it installed
  `1.100.1-aarch64-unknown-linux-gnu`. So this is Linux on Arm with glibc,
  where the Mac's check in a container was musl. `cargo test --workspace
  --locked` passes. That includes the 22, 9 and 3 tests of `vigeo-proj`: its
  unit tests, its tests against PROJ and `same_bits.rs`. Washington, tiled
  with the program's own settings, printed "6866 written, 253 empty and
  skipped, 243.7 MB, 12.2 s on 4 threads, 56.9 MB of memory at most". The
  snapshot test `the_same_tiles_as_the_snapshot` passes: 1 passed, 51
  filtered out.
- **`browser`**, 2 min 21 s. Node is v24.24.0. The library crates build for
  `wasm32-unknown-unknown`, and the program builds for `wasm32-wasip1`.
  `cargo test --locked -p vigeo-proj --target wasm32-wasip1`, with
  `browser/run.mjs` as the runner in Node, passes the 22 unit tests, the 9
  tests against PROJ and the 3 of `same_bits.rs`. Washington, tiled in Node
  with our host, printed "6866 written, 253 empty and skipped, 243.7 MB,
  103.0 s on 1 thread, 19.5 MB of memory at most". The file's `sha256sum` is
  `ff2cbfe2822bd4937c916e4fc75d08516c14281bca9a3ad2352bb6d55e142a9a`, the
  desktop's. The snapshot test passes on that file. The chart came from the
  cache that the `compare` job for Washington keeps (a cache hit).
- **`android`**, 25 s. The build and the link pass. `file` says: "ELF 64-bit
  LSB pie executable, ARM aarch64, version 1 (SYSV), dynamically linked,
  interpreter /system/bin/linker64, for Android 21, built by NDK r27d
  (13750724), not stripped". Nothing ran.
- **`ios`**, 32 s. The build and the link pass. `file` says: "Mach-O 64-bit
  executable arm64". Nothing ran.
- **The positions.** In this run the `positions` line of each of seven
  charts equals, digit for digit, the Mac's line of the same day with the same
  code. [comparison.md](comparison.md) has the lines, and what it means for
  the line that was not accounted for.
- **CI's time.** The run took 9 min 44 s, with 13 jobs. The run before,
  50347643023 on `ff7be02`, had nine jobs and took 8 min 29 s. In both the
  longest job is the comparison of the merged pair: 9 min 35 s now and 8 min
  22 s before. Each of the four new jobs ended before it. The four together
  took 4 min 37 s of machine time.
- **The Arm machine stood in for a Pi.** Washington took 12.2 s on 4 threads
  there and the program held 56.9 MB at most, by its own count. These are the
  numbers of GitHub's Arm machine, and it is not a Pi.

### The checks of every milestone

On the Mac, on 2026-12-18, on the code of the nine commits:

- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets
  --locked -- -D warnings` are clean.
- `cargo test --workspace --locked`: 277 tests pass and none fails. 29 more
  are ignored by default, because they need the real charts.
- The eight comparisons with GDAL that CI runs, `scripts/compare.sh` for the
  seven charts of the sample set and for the merged pair: all eight pass,
  with 52 tests each. [comparison.md](comparison.md) has what they compare.

On GitHub, run 50408602332 ran the same: `check` (formatting, clippy and all
the tests) and the eight comparisons passed, as the part "On GitHub" above
tells.

### Devices

The owner named an iPhone 13 Pro Max and the simulators of Xcode 27.3 on
2026-12-17. He named no Raspberry Pi and no Android phone. So:

- **The simulator**: above. It shows that the page works on iOS. It does not
  show how long a phone takes.
- **The iPhone 13 Pro Max** was not timed. An iPhone needs the page on https,
  and a public page needs the owner's go. The owner did not answer the
  question about a public page on https. It is open: it is proposed for M14,
  and it is not decided. (Dated note, 2026-12-21: the owner accepted the plan
  of M14, which puts the tiling page on the repo's GitHub Pages, for this
  timing. That page is not public yet: the commits are not on `main`, GitHub
  Pages is not turned on, and the workflow that deploys it has not run. Each
  of those steps still needs his go. No phone has been timed.)
- **The Raspberry Pi** was not timed. GitHub's Arm machine stood in for it,
  and gave these numbers for Washington on 4 threads: 12.2 s and 56.9 MB at
  most, by the program's own count, with tiles of 256 pixels, before M15.
  That machine is not a Pi, and the numbers are its own. They were not made
  again with M15's form.
- **Android and iOS** are built and linked in CI and not run.

## Seen on the way

- `vigeo charts` and `vigeo info` print the same in wasm as on the desktop.
- A missing chart and an output that exists already give the program's own
  messages in wasm. The error number is 44 where the desktop's is 2.
- In the simulator's Safari the page's storage line said 1,074 MB used while
  the page's storage was empty, and 1,611 MB after one more run whose file was
  removed. The number is the browser's own estimate,
  `navigator.storage.estimate()`, which did not follow the removals during the
  session. In the app's browser pane the line went back to 0 MB after a
  removal. Whether an iPhone does the same is not checked.

## Not checked yet

- **M15's form on these platforms: the times and the memory.** M15's program
  writes tiles of 512 pixels and other PNG bytes. CI runs on it since M15
  came into `main`, and there Washington, tiled on GitHub's Arm machine and
  in wasm under Node, gives the new snapshot's bytes, which are the file in
  that table. The times and the memory of this page were not made again, on
  GitHub's machines or in a browser. One run was made, on
  the Mac on 2026-12-22: the program built for `wasm32-wasip1`, run by Bun
  with `browser/run.mjs`, tiled Washington into the same file as the native
  program, 148,954,035 bytes with the SHA-256 of that table. It took 34.6 s
  on its one thread and held 40.7 MB by its own count, where the native
  program holds 40.6 MB on one thread. No browser ran the new form.
- **An older Node.** Only Node v24.24.0 ran `browser/run.mjs`, on GitHub.
  The plan had read that the image would have Node 22.23.5, and the code said
  "Node 22 or later". The image was Ubuntu 26.04 and not 24.04, so Node 22 was
  never tried. The comments now say what is known. The Mac has no Node, and
  Bun 1.4.4 ran the file there.
- **The Android program and the iOS program, run.** Both build and link in CI.
  Nothing ran: there is no device or emulator in the job, and the program is
  not an app.
- **The form of `scripts/browser.sh` with arguments.** The Mac has no Node,
  and the `browser` job runs `node browser/run.mjs` itself.
- **The Arm machine's memory and disk.** The program took 4 threads there.
  The 16 GB of memory and the 14 GB of disk are GitHub's documentation, and
  were not checked on the machine.
- **More than Washington on the Arm machine and in Node on GitHub.** Only
  that chart was tiled there. The 56 charts of the published set were tiled
  again on the Mac and on Linux on Arm in a container (musl). On GitHub the
  `compare` jobs tiled the seven charts of the sample set and the merged pair
  on x86-64. No run of the cycle has made a manifest since M13.
- **A phone, a real Raspberry Pi and an Android phone.** None was timed.
  GitHub's Arm machine gave a time and a memory, and it is not a Pi.
- **Whether an iPhone's Safari gives a page about 490 MB of private storage
  and lets it run for minutes.** That is M13's figure for a sectional. With
  M15's file it is about 300 MB, worked out and not measured. If it does not,
  the terminal area chart is the one to try there: 33 MB in, and 147 MB out
  with M13's file (89 MB with M15's).
- **The storage line on an iPhone.** See "Seen on the way".
- **The old versions of the browsers** that the private storage needs.
- **More than two charts in wasm.** Only the terminal area chart and the
  Washington sectional were tiled there.
- **Where the browser's own process holds its memory.** Only the program's
  memory was recorded.
- **The speed of the row cache on Linux.** The plan measured the crate's
  functions alone there: the position step was 1.4 times slower on Linux
  with them (97.5 ns against 68.5 ns, smallest of three), against 2.2 times on
  the Mac (109.6 ns against 50.9 ns, smallest of five). The row cache was
  timed on the Mac only. The Arm machine's 12.2 s for Washington is one
  number, and there is no run from before the row cache on Linux to hold it
  against.

## Not in this milestone

- An app for iOS or Android.
- Bindings for Swift, Kotlin or JavaScript.
- A library call that tiles a chart.
- Threads in the browser.
- 32-bit systems and Windows.
- The tile size and the tile format. (M15 took them up.)
