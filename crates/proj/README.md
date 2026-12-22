# vigeo-proj

Map projection math in pure Rust. Part of [viGeo](https://github.com/AlexJVig/viGeo).

Two projections, forward and inverse: Lambert Conformal Conic with two
standard parallels, on an ellipsoid or a sphere, and Web Mercator as
EPSG:3857 defines it. Both are ported from PROJ 9.8.1 and tested against
PROJ's own results, within a micrometre on 3014 positions.

There is no datum handling. No dependency besides `vigeo-core`. The math
functions are the crate's own code, copied from the `libm` crate (0.2.16), so
the results are the same bits on every platform that was tried: macOS, Linux
on x86-64 and on Arm, and wasm.

## How it fits

Both projections implement the `Projection` interface of `vigeo-core`.
`projection_for` builds the one that a `Crs` of `vigeo-core` describes, such
as the one `vigeo-format-geotiff` reads from a chart. `vigeo-warp` uses the
projections to reproject rasters.

## Status

The interfaces may change before version 1.0.

## License

MIT. See [`LICENSE`](https://github.com/AlexJVig/viGeo/blob/main/LICENSE).
Some files are ported from other projects and start with the original
copyright notice.
[`THIRD-PARTY-NOTICES.md`](https://github.com/AlexJVig/viGeo/blob/main/THIRD-PARTY-NOTICES.md)
lists those projects with their license texts.
