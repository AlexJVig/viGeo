# Crate evaluation

Milestone M0. Written on 2026-11-28 with Rust 1.98.1 on macOS (Apple silicon).

The brief asks for a recommendation, a crate or "write our own", for TIFF
reading, PMTiles writing and projection.

| Area | Recommendation |
|---|---|
| TIFF reading | Write our own small reader, with the `weezl` crate for LZW. Look at `tiff` again when its version 0.12 is released. |
| PMTiles writing | Use `pmtiles`, with only its `write` feature. Decided otherwise in M6: our own writer. |
| Projection | Write our own, ported from PROJ. `proj4rs` is good and stays as the fallback. |

These are recommendations. Each one is decided in the plan of the milestone
that needs it: M1, M6 and M2.

## How the crates were checked

- Facts (version, date, license, downloads) come from crates.io on 2026-11-28.
- Pure Rust: the crate's whole dependency tree was listed with
  `cargo metadata` and searched for packages that link a native library,
  `-sys` packages and the `cc` build helper.
- Behavior: one small throwaway program per crate, run on the real sample
  chart. These programs are not in the repo.
- Pixel reference: libtiff's `tiffcp -c none` decoded the whole chart. Each
  crate's pixels were compared with that by hash, for a 256 × 256 window
  (rows 6000 to 6255, columns 8000 to 8255) and for all 206 million pixels.

Not checked: builds for wasm32, iOS and Android; chart types other than a
sectional; agreement with PROJ and GDAL themselves, which are not installed on
this machine.

(Added on 2026-12-18, in M13. The builds for wasm32 were checked since then:
the library crates build for `wasm32-unknown-unknown`, and the program builds
for `wasm32-wasip1` and runs in a browser and in Bun on the Mac, and in Node
v24.24.0 on GitHub. The builds for iOS and Android were checked on GitHub in
CI run 50408602332 of that day, on commit `3739015`: the whole program builds
and links for `aarch64-apple-ios` (a Mach-O arm64 executable) and for
`aarch64-linux-android` (an ELF aarch64 executable, for Android 21, built
with the NDK). Nothing was run on either. [platforms.md](platforms.md) tells
it.)

## The sample chart

The Washington sectional, edition 99, dated 10/29/2026, file
`Washington SEC.tif`:

| Property | Value |
|---|---|
| Size | 16708 × 12341 pixels, 206 megapixels |
| Resolution | 300 dpi |
| Pixels | 8-bit palette, 256 colors in the ColorMap tag |
| Compression | LZW, no predictor |
| Layout | classic TIFF, little-endian, one image, 12341 strips of one row each |
| Georeferencing | ModelPixelScale (42.33 m per pixel), ModelTiepoint, GeoKeyDirectory: Lambert Conformal Conic on NAD83, a user-defined projected system |
| Written by | Adobe Photoshop 26.7 (Windows) |
| File size | 59.9 MB |

Two things follow from this.

1. One row per strip makes windowed reads natural. A reader that decodes
   single strips reads any window with memory in proportion to the window's
   rows times the chart's width.
2. The file has a quirk. Ten of the 12341 strips carry stray data after the
   end of their row: two to five extra bytes, or an invalid LZW code. libtiff
   does not notice, because it stops decoding when the row is full. A reader
   must do the same: decode one row's worth of bytes and stop.

## TIFF reading

| | `tiff` | `geotiff-reader` family | `oxigdal-geotiff` |
|---|---|---|---|
| Version and date | 0.11.3, 2026-02-10 | 0.11.1, 2026-11-11 | 0.1.7, 2026-07-20 |
| First release | 2018 | 2026-03 | 2026-02 |
| Downloads | 167.6 million | 19 thousand | 2.8 thousand |
| License | MIT | MIT OR Apache-2.0 | Apache-2.0 |
| Pure Rust | yes, 20 packages | yes, 46 packages | yes, 47 packages |
| Reads strips or windows | yes | yes | yes |
| Palette | refuses to decode palette pixels | yes, and can expand to RGB | indexes only; no public way to read the color table was found |
| Georeferencing | raw tags | transform and raw geo keys | transform and geo keys |
| Window correct | cannot decode | yes | yes |
| Whole chart correct | cannot decode | no, fails on two strips | yes |
| Whole chart time | | | 4.4 s |
| Peak memory, strip by strip | | 12.7 MB for the window | 3.9 MB |

The `geotiff-reader` family is six crates from one repository: `tiff-core`,
`tiff-reader`, `tiff-writer`, `geotiff-core`, `geotiff-reader` and
`geotiff-writer`. It was tested with only its `local` feature.

**`tiff`** (image-rs). The released version opens the chart and reads every
tag, including the color table and the georeferencing tags. Every way of
reading pixels then fails with "Photometric interpretation RGBPalette with
bits per sample [8] is unsupported". The development branch (commit 3302936,
headed "Version 0.12.0 (unreleased)" in its changelog) does decode palette
images. Built from that branch, it read the whole chart strip by strip,
identical to libtiff, in 0.60 s with 3.3 MB of peak memory, and with only its
`lzw` feature it is 11 packages. No release date for 0.12 is known.

**`geotiff-reader`**. It read the window correctly, expanded the palette, and
reported the transform and the color table. Reading the whole chart failed,
with "LZW: decoded block exceeds TIFF block budget 16708" at strip 2213 and
"LZW: invalid code in LZW stream" at strip 3134. Both are among the ten strips
with stray data: this decoder is strict where libtiff is tolerant. The project
is eight months old and has had 19 releases in that time.

**`oxigdal-geotiff`**. It read the whole chart correctly, strip by strip, but
took 4.4 s against 0.6 s for the others. Its `epsg_code()` answers 4269 for
this chart, which is the geographic system under the projection, not the
chart's own system. Its license is Apache-2.0 only: fine for a dependency, but
its code could not be copied into MIT-licensed files. A sister project from
the same organization, `oxigeo-geotiff` (0.2.4, 2026-08-18), has the same
description and was not evaluated.

**Our own reader on `weezl`**. The trial took the tags from the `tiff` crate,
read each strip's bytes directly from the file, and decoded them with `weezl`,
stopping at one row's length. The whole chart came out identical to libtiff in
0.55 s with 3.1 MB of peak memory. For comparison, libtiff's `tiffcp` took
0.57 s to decode the chart and write it out again.
`weezl` 0.2.1 (2026-05-15) is MIT OR Apache-2.0, has no dependencies, forbids
unsafe code, has 205 million downloads, and is the LZW decoder that `tiff`
itself uses.

### Recommendation: write our own, with `weezl` for LZW

1. No candidate works as released. `tiff` cannot decode the chart,
   `geotiff-reader` fails on real FAA data, and `oxigdal-geotiff` is slow,
   very new, Apache-only and reports the wrong coordinate system.
2. The part of TIFF this chart uses is small: the header, one directory,
   strips, LZW, an 8-bit palette and five GeoTIFF tags.
3. Reading the GeoTIFF keys the way GDAL does is our work whichever crate
   reads the container, because design rule 5 keeps GDAL's georeferencing
   conventions.
4. Bounded memory and the stray-data quirk are both decided inside the
   reader, so it helps to own it.

The cost: we own the container parsing, and any other compression or layout
that other chart types turn out to use. Only the Washington sectional was
inspected. The others are due in M10.

The alternative is `tiff` once 0.12 is released. It would then read the
container and the LZW data in 11 packages, with our code on top for the
GeoTIFF keys. Because readers sit behind the raster source interface, changing
to it later would touch only `format-geotiff`.

## PMTiles writing

| | `pmtiles` | `pmtiles2` |
|---|---|---|
| Version and date | 0.28.1, 2026-11-13 | 0.3.2, 2026-03-31 |
| First release | 2022-10, 47 releases | 2023-01, 14 releases |
| Downloads | 456 thousand | 28 thousand |
| License | MIT OR Apache-2.0 | MIT |
| Pure Rust | yes with only `write`: 13 packages, no async runtime | no: needs the C zstd library on every target except wasm32 |
| Writes PMTiles version 3 | yes | yes, not tried |

**`pmtiles`** (Stadia Maps). Its default features bring in the tokio runtime,
so it must be used with `default-features = false, features = ["write"]`. The
writer is synchronous and works on anything that can write and seek. In the
trial:

- It wrote 1365 tiles, and then 349,525 tiles. The header bytes, decoded by
  hand against the version 3 layout, were correct.
- Identical tiles were stored once. Leaf directories appeared in the large
  file.
- The same input written twice gave identical bytes.
- Every tile read back correctly through the crate's own synchronous reader.
- Tiles added in another order gave a different file, valid but marked as not
  clustered. For deterministic output the sink must add tiles in tile ID
  order.

Not checked: opening the file in the PMTiles viewer, which is M6's check, and
the writer's memory use. Its documentation says it keeps one hash per distinct
tile in memory.

**`pmtiles2`**. It depends on the `zstd` crate, which compiles the C zstd
library, on every target except wasm32, and this cannot be switched off. That
breaks hard requirement 3, so it was not tried further.

### Recommendation: use `pmtiles` with only its `write` feature

Writing our own would be a few hundred lines and would still need a crate for
gzip. Nothing found gives a reason to do that. The brief puts PMTiles tile IDs
in our `tiles` crate (M3). `pmtiles` has its own, which M3's tests could be
compared with.

### Decided in M6: our own writer

The owner chose our own writer, as with the TIFF reader and the PNG writer:
the project is kept thin, the format is small, and the tile IDs were already
ours. It is under 600 lines with its comments, with `miniz_oxide` for the deflate inside gzip,
which the PNG writer already used. `pmtiles` stays, as a dependency of the
tests only: its reader checks what our writer writes.

## Projection

`proj4rs` 0.3.1 (2026-11-16, first release 2023-06, 15 releases, 1.6 million
downloads, by 3liz) is MIT OR Apache-2.0 and pure Rust in 8 packages. It has
`lcc`, `merc` and `webmerc`. Its README calls the projections a transcript in
Rust of PROJ's own code.

| Trial | Result |
|---|---|
| Snyder's worked Lambert example (Clarke 1866, 35° N 75° W; the book gives x = 1,894,410.9 m, y = 1,564,649.5 m) | 1,894,410.898 and 1,564,649.479 |
| The Washington chart's projection, 1485 grid points, against a 20-line forward formula written from Snyder for this trial | largest difference 3.6 × 10⁻⁹ m |
| The same grid, forward then inverse | largest error 4.3 × 10⁻⁸ m |
| Web Mercator, 6 points, against the closed formula | largest difference 7.5 × 10⁻⁹ m |

One chart pixel is 42.3 m, so all of these are far below any tolerance the
tiler needs. The book's values and the chart's projection parameters were
entered by hand and are not yet confirmed against PROJ or GDAL. Not checked:
agreement with PROJ itself, which is M2's test.

### Recommendation: write our own, ported from PROJ

1. M2 needs exactly two projections, forward and inverse. That is a small
   amount of code, ported from PROJ with the origin header.
2. The warp loop projects a very large number of points. Our own code can work
   on whole slices of points, with no projection-string or datum handling in
   the way. This was not measured.
3. Hard requirement 5 and M13 ask for identical bytes on every platform.
   Functions such as sin, tan, ln and pow come from each platform's math
   library and may differ in the last bit. With our own code we can choose
   those functions when M13 arrives. With a dependency we cannot. This is a
   risk noted for M13, not something tested.
4. It is what the project says it is: ported in part from PROJ.

`proj4rs` is accurate and maintained. It is the fallback if M2 runs into
trouble, and it could be a second reference in tests beside PROJ. That would
be a dev-dependency, to be decided in the M2 plan.

### Decided in M13: our own math functions

Point 3 above said that the math functions were a risk for M13, and that it
was not tested. It was measured in M13, on 2026-12-16 and 2026-12-17: with
the standard library's functions, 16.9 percent of a sample of positions had
other last bits on Linux than on macOS, and the largest difference was
1.346e-10 of a chart pixel. [platforms.md](platforms.md) has the numbers.

The owner accepted on 2026-12-17 that the math functions are `crates/proj`'s
own. He first accepted the `libm` crate, version 0.2.16, as a dependency.
Then he found it big for what viGeo needs, 146 files and 19,676 lines for
twelve functions, and on the same day said "Yes, use the copy". The parts
that the twelve functions need are copied into `crates/proj/src/math/`, with
the origin header and the notice of each file, and
`THIRD-PARTY-NOTICES.md` has the `libm` entry. viGeo has no new dependency,
in the program or in the tests. The crate's results are held in a table in
the tests, and the copy was compared with the crate once, in scratch, on at
least 20 million inputs for each of 15 functions, with no result of other
bits. The copy reads its tables with bounds checks, where the crate has
`unsafe` code, and it leaves out the part for angles of about 1.6 million
radians and more.

