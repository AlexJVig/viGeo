# Changelog

Each finished milestone from docs/BRIEF.md gets an entry here. Nothing has
been released yet.

## Unreleased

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
