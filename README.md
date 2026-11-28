# viGeo

viGeo turns FAA raster aeronautical charts (GeoTIFF) into web map tiles packed
in a PMTiles file. It is written in Rust and ported in part from GDAL and
PROJ, starting with only the functions the tiler needs.

**The output is not certified for navigation.**

## Status

Early work. The workspace is a scaffold: the crates are empty and the `vigeo`
program does nothing yet. [docs/BRIEF.md](docs/BRIEF.md) lists the milestones,
and [CHANGELOG.md](CHANGELOG.md) records each one as it is finished.

## Layout

One Cargo workspace. Each folder under `crates/` holds a package named
`vigeo-<folder>`.

| Folder | Job |
|---|---|
| `core` | shared types and interfaces only |
| `format-geotiff` | reads charts |
| `proj` | projection math |
| `warp` | reprojection and resampling |
| `tiles` | tile grid and zoom levels |
| `format-pmtiles` | writes the tile file |
| `faa-charts` | chart list, crop boundaries, FAA quirks |
| `cli` | the tiler program, `vigeo` |

[docs/crates.md](docs/crates.md) evaluates the outside crates considered for
TIFF reading, PMTiles writing and projection.

## Building

You need [rustup](https://rustup.rs). The Rust version is pinned in
`rust-toolchain.toml`, and rustup installs it on first use.

```sh
cargo build --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

CI runs the last three on every push to `main` and on every pull request.

## Sample chart

```sh
scripts/fetch-sample.sh
```

This downloads the current edition of the Washington sectional from the FAA
(about 56 MB) and unpacks it into `testdata/Washington`. It needs bash, curl
and unzip, and no account or key. Git ignores `testdata/`: chart files are
never committed.

## License

MIT, see [LICENSE](LICENSE).

Files ported from another project start with that project's original
copyright and permission notice.
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) lists those projects with
their full license texts. Nothing has been ported yet.
