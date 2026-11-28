# Changelog

Each finished milestone from docs/BRIEF.md gets an entry here. Nothing has
been released yet.

## Unreleased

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

Not yet checked

- CI on GitHub. The workflow has only been run as local commands, because the
  repo has no remote yet.
