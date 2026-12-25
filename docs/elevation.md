# Elevation files

Milestone M20. `vigeo-format-geotiff`, viGeo's GeoTIFF reader, reads USGS
3DEP elevation files of 1 arc-second. It gives their samples as 32-bit floats
and changes no value. The tiler does not use these files. The reader was
checked against GDAL on four of them, on a Mac.

## The kind of file

The reader reads an elevation file of this kind:

- classic TIFF, little-endian or big-endian
- one band of 32-bit floats: BitsPerSample 32, SampleFormat 3 and
  PhotometricInterpretation 1
- tiles. A tile at the right or bottom edge holds only a part of the image.
- LZW compression with the floating-point predictor (predictor 3)
- a geographic system in degrees (GTModelTypeGeoKey 2), named by its EPSG
  code, with the ellipsoid's size and flattening in its own keys

Only the file's first image is read. The code for the predictor is written
from Adobe Photoshop TIFF Technical Note 3. Nothing is ported for it, and
viGeo has no new dependency.

## Reading a file

This needs the crates `vigeo-core` and `vigeo-format-geotiff`. Both are on
crates.io since 2026-12-24: `vigeo-core` at version 0.1.0, and the reader,
which is at 0.1.2 now. Version 0.1.0 of each is the first that reads these
files:

```toml
[dependencies]
vigeo-core = "0.1.0"
vigeo-format-geotiff = "0.1.2"
```

The other viGeo crates are on crates.io at 0.1.0, with the types of
`vigeo-core` 0.1.0. Their versions of 0.0.2 have the types of `vigeo-core`
0.0.2, and do not take a reader of 0.1.0 or later.

Versions 0.1.0 and 0.1.1 of the reader have faults that show only on a
damaged file, one whose header gives a size or a count that its data does
not have: see "A damaged file" below. Version 0.1.2 has the repairs. No
public item changed since 0.1.0.

Then:

```rust
use vigeo_core::{DataType, RasterSource, Window};
use vigeo_format_geotiff::GeoTiffReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut reader = GeoTiffReader::open("USGS_1_n40w078.tif")?;
    assert_eq!(reader.data_type(), DataType::Float32);

    // 100 by 100 samples at the north-west corner, 4 bytes each.
    let window = Window::new(0, 0, 100, 100);
    let mut bytes = vec![0; window.pixel_count() as usize * 4];
    reader.read_window(window, &mut bytes)?;

    // The reader replaces no "no data" sample. The caller compares.
    let no_data = reader.no_data_value().map(|value| value as f32);
    let highest = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|sample| f32::from_ne_bytes(*sample))
        .filter(|&height| Some(height) != no_data)
        .reduce(f32::max);
    println!("{highest:?}");
    Ok(())
}
```

- `read_window` fills the buffer row by row, 4 bytes a sample, in the
  machine's byte order. All 32 bits of a sample are kept, those of a NaN too.
- `band_count()` is 1, `data_type()` is `DataType::Float32` and
  `color_interp()` is `ColorInterp::Gray`.
- `no_data_value()` gives the number in tag 42113 (GDAL_NODATA) as an
  `Option<f64>`. The reader never replaces a "no data" sample.
- `crs()` gives the geographic system with `projection: None`, and
  `geo_transform()` places the samples in longitude and latitude, in degrees.
- For a read, the reader holds one compressed tile and one decoded tile,
  besides the caller's buffer. In the four files below, a decoded tile is
  512 x 512 x 4 = 1,048,576 bytes.
- The tags of those files name no unit for the heights, and the reader gives
  none.

`vigeo-core` has these additions for it: `DataType::Float32`,
`ColorInterp::Gray` and `RasterSource::no_data_value()`, which gives `None`
unless a source says otherwise. `Crs::projection` is now an
`Option<ProjectionParameters>`, where `None` means longitude and latitude in
degrees. The type of this public field changed, so code that reads or builds
it must change too. `vigeo_proj::projection_for` returns an error for a
geographic system.

## What is refused

Each refusal has a message that says what was found. It starts with
"unsupported: " or "malformed TIFF: ". The table gives what comes next, for
the cases that are nearest to an elevation file.

| The file has | The message says |
|---|---|
| float samples in strips | float samples are read only in tiles |
| float samples with another compression than LZW | float samples are read only with LZW compression (5) |
| float samples with another predictor, or none | float samples are read only with the floating-point predictor (3) |
| 16-bit or 64-bit float samples | float samples are read only with 32 bits |
| more than one float sample a pixel | float images are read only with one sample per pixel |
| float samples with another photometric interpretation than 1 | float images are read only with photometric interpretation 1 |
| 32-bit integer samples | 32-bit samples are read only as floats (sample format 3) |
| 16-bit integer samples | only 8-bit palette images, 8-bit red, green and blue images and 32-bit float images are read |
| predictor 3 on 8-bit samples | predictor 3 is read only with 32-bit float samples |
| a first image that is a reduced copy (NewSubfileType bit 0) | the first image is a reduced copy of another image |
| "no data" text that is no number | the GDAL_NODATA tag holds |
| a geographic model type and keys of a projected system | GTModelTypeGeoKey says the raster is not projected |
| angles in another unit than degrees | only degrees are read |
| a geographic system that is not named by code | the file does not name its geographic system by code |
| no size and flattening of the ellipsoid in its keys | the file does not give its ellipsoid's size and flattening |

## A damaged file

A tile's size comes from the header, and the reader has only the file's word
for it. A read holds it against the tile's stored data before it takes memory
for the tile. LZW data of a given length can decode to so many bytes and no
more: 3,839 bytes for each 9 bits. A tile whose size is beyond that gives
"malformed TIFF: tile 3 ends before it is complete", with the tile's number,
which is what a tile with too little data gave before. The same holds for the
length of a row in a file in strips. Nothing that could be read is refused:
data made by hand to expand as far as LZW allows reached 2,518 times its
length, and the limit is 3,412 times.

Stored data that could fill a tile may still decode to less. So the memory
for a decoded tile is taken as the data fills it: a megabyte at most at
first, and then twice as much each time that the data goes on, up to the
tile's size. A tile of 512 by 512 floats is a megabyte, so the four files
below take the memory that they took before. With the header of
`USGS_1_n40w078.tif` changed to tiles of 16,384 by 16,384, a gigabyte each,
and its stored data as it is, a read of one sample gives the same error and
takes 1,959,309 bytes: the first megabyte, and the tile's 910,669 stored
bytes.

Memory that the system does not give for a tile is an error too, and does
not end the program: `Error::Io`, of the kind `OutOfMemory`. On a 32-bit
system, such as wasm, a tile of 4 GiB or more by the header gives that error
at once, before any of its data is decoded: such a tile cannot be held
there. A 64-bit system decodes the data, and gives the error that the data
leads to.

The number of values of a tag is the file's word too. An open reads of each
tag only the values that it uses: three of BitsPerSample, the table of the
tiles only when it has as many entries as the image has tiles, and of the
GeoTIFF keys' tags only what the keys point to. A "no data" text has 1,024
bytes at most. A longer one is refused, with a message that gives its length:
"the GDAL_NODATA tag holds 50331656 bytes, and a number has 1024 at most". A
text that is no number is quoted up to its 32nd character. With one byte of
`USGS_1_n40w078.tif` changed, so that its "no data" tag names 50 million
bytes, an open takes 2,053 bytes and gives that message.

Version 0.1.0 does none of this. With a tile size of 2^31 by 2^31 in the
header, a read panics there. With a tile size that is large and not that
large, it takes as much memory as the header names, before it finds that the
data ends early.

Version 0.1.1 has the check against the stored data. It does not have the
buffer that grows, or the open that reads only the values that it uses:
those came with version 0.1.2. The read of the changed file with tiles
of a gigabyte took 1,074,652,557 bytes there. The open of the file with the
changed "no data" tag took 356,516,776 bytes, and its error's text was
142,332,531 bytes long.

One thing stays as it is. A file whose data does expand a few thousand times
is a valid file, and the reader takes the memory for its tile. The reader
has no upper limit of its own for a tile's size. A caller that wants one has
`block_size()`: once the file is open, and before any tile is read, it gives
the tile's width and height as the header has them. The four files below have
tiles of 512 by 512.

## The four files

Each holds one degree of latitude and longitude with a thin margin around it,
and is named after the degree's north-west corner.

| File | Bytes | Samples | "No data" samples | Lowest | Highest |
|---|---|---|---|---|---|
| `USGS_1_n40w078.tif` | 58,644,821 | 3,612 by 3,612 | none | -40.965 | 748.796 |
| `USGS_1_n40w079.tif` | 58,819,772 | 3,612 by 3,612 | none | 86.440 | 1,015.830 |
| `USGS_1_n29w090.tif` | 825,472 | 3,612 by 3,612 | 12,404,923 of 13,046,544 (95.08 %) | -0.600 | 2.484 |
| `USGS_1_n36w121.tif` | 53,786,970 | 3,604 by 3,604 | 4 | 0.000 | 1,493.921 |

"Lowest" and "Highest" are over the samples that are not "no data". Each file
has 64 tiles of 512 by 512 samples, none of them empty, the "no data" value
-999999, the system NAD83 (EPSG:4269) and three smaller copies of the image
(overviews) behind the first one. None has a NaN, an infinity or a negative
zero among its samples. A sample is 1 arc-second, so 3,600 samples are one
degree. A file of 3,612 samples a side covers one degree and 6 samples more on
each side. The file of 3,604 covers one degree and 2 samples more on each
side.

| File | SHA-256 |
|---|---|
| `USGS_1_n40w078.tif` | `1e13eed83eaa6b7dbd1642067063306f43511a3a907b0e13aeffd7b2d4d3f077` |
| `USGS_1_n40w079.tif` | `b6ccdb506e171cdfea2abec55e870a9f72a38003df655b0244396ddb70f0d7da` |
| `USGS_1_n29w090.tif` | `a40fff8c6f7949a4dbb553d49154d3c84242d9615d43d970b430346b192ecb51` |
| `USGS_1_n36w121.tif` | `224ecae26cbb0becf9466c682fd61c27ed86d2d14166ea644112b94be5a032df` |

The USGS serves each file at an address with no date in it, and can put
another file there. By the server's headers, two of the four were last
changed on 2026-10-30. So the SHA-256 pins a file. These are the files as
downloaded on 2026-12-24.

## The check

```sh
scripts/fetch-elevation.sh     # about 172 MB, into testdata/elevation/
scripts/compare-elevation.sh
```

The scripts need bash, cargo, curl, a running Docker, and `sha256sum` or
`shasum`. The fetch script asks the USGS first. A copy of each file,
unaltered, is kept as a release file on viGeo's GitHub repo, under the tag
`sample-elevation-2026-12-24`, and that copy is tried second. Each script
takes the names of the files to work on, such as `n29w090`. With no name it
takes all four.

GDAL 3.13.3, from the container image
`ghcr.io/osgeo/gdal:alpine-small-3.13.3` with no network, writes each file's
samples as raw 32-bit floats (the data file of its ENVI format) and its facts
as text. The test `crates/format-geotiff/tests/elevation.rs` then reads each
file whole, in bands of 700 rows, and in 273 windows. 73 windows are fixed
ones: across the lines where tiles meet, at the image's edges, in the last
tiles, and larger than a tile. 200 come from a generator with a fixed start,
from 1 by 1 sample to more than two tiles a side. The test compares the 32
bits of each sample. It also holds width, height, number of bands, type,
color interpretation, block size, "no data" value, EPSG code, semi-major axis,
inverse flattening (at GDAL's 15 digits) and the six numbers of the
geotransform (bit for bit, from a VRT) against GDAL.

On a Mac (Arm), on 2026-12-24, no bit differs in any of the four files:
52,128,448 samples read whole, and 1,092 windows with 188,157,956 samples. The
whole script took 55 s. The test was tried with one changed bit, and it
failed. Without the variable `VIGEO_ELEVATION` it says that no file was
compared, and passes, so `cargo test -- --include-ignored` needs no elevation
file. CI has a job that runs both scripts. It ran for the first time on
2026-12-24, on GitHub's `ubuntu-latest` machine, and passed in 53 s. No copy
of the files was in its cache then, so the script fetched the four from the
USGS there. The job's log was not read.

The same test was also built for Linux on Arm (`aarch64-unknown-linux-musl`)
and run in GDAL's container on the Mac, on GDAL's files from the run above.
No bit differs there either, and every fact agrees. The reader's own tests
pass there too.

The reader's own tests, in `crates/format-geotiff/tests/reader.rs`, read small
float files that they make, in both byte orders. One holds NaNs of several bit
patterns, both infinities, both zeros and subnormals, and every bit comes
back. `tests/memory.rs` holds that a read of floats allocates a small, fixed
amount, whatever the size of the window.

### In WebAssembly

Checked on the Mac on 2026-12-24. What ran, ran as `wasm32-wasip1` under Bun
with `browser/run.mjs`. Bun is not Node, and not a browser.

- The library crates build for `wasm32-unknown-unknown`, and the program
  builds for `wasm32-wasip1`, with the reader's new code.
- The reader's tests pass as `wasm32-wasip1`: its 11 unit tests and the 28
  tests of `tests/reader.rs`. So wasm gives the same bits for the small float
  files that the tests make.
- `vigeo info` from the browser's build gives the same bytes as on the Mac for
  `USGS_1_n29w090.tif` and `USGS_1_n36w121.tif`. `vigeo tile` refuses an
  elevation file there too, with the same line and status 1.

## In the `vigeo` program

`vigeo info <file>` prints an elevation file. For `USGS_1_n40w078.tif`:

```
Size is 3612, 3612
Coordinate System is:
  Geographic system: NAD83 (EPSG:4269)
  Ellipsoid: semi-major axis 6378137, inverse flattening 298.257222101004
Origin = (-78.001666666382903,40.001666666984015)
Pixel Size = (0.000277777777787,-0.000277777777787)
Corner Coordinates:
Upper Left  ( -78.0016667,  40.0016667) ( 78d 0' 6.00"W, 40d 0' 6.00"N)
Lower Left  ( -78.0016667,  38.9983333) ( 78d 0' 6.00"W, 38d59'54.00"N)
Upper Right ( -76.9983333,  40.0016667) ( 76d59'54.00"W, 40d 0' 6.00"N)
Lower Right ( -76.9983333,  38.9983333) ( 76d59'54.00"W, 38d59'54.00"N)
Center      ( -77.5000000,  39.5000000) ( 77d30' 0.00"W, 39d30' 0.00"N)
Band 1 Block=512x512 Type=Float32, ColorInterp=Gray
  NoData Value=-999999
```

On each of the four files, 12 of the 14 lines are those of `gdalinfo` (GDAL
3.13.3), byte for byte. The lines of the geographic system and the ellipsoid
have viGeo's own layout, with GDAL's values.

`vigeo tile` refuses an elevation file before any tile or file is made, with
status 1 and this line:

```
vigeo: <file>: the file holds 32-bit float samples, and only charts are tiled
```

The tiler makes no terrain tiles, and it does not reproject or resample
floats. The reader now also reads a palette image or a color image in a
geographic system, which it refused before. `vigeo tile` refuses such a file
with "unsupported: the coordinate system is geographic, and has no
projection".

## Not checked

- On GitHub's machines, anything but the CI job above. Linux on Arm was run
  in a container on the Mac only.
- The fetch script's second source, in a run of the script. The release
  files are there since 2026-12-24, and GitHub's own SHA-256 of each is the
  pinned one. No file was fetched back from the release.
- The phones' targets. They were not built on the Mac for this.
- In WebAssembly, the samples of the four files against GDAL, and
  `tests/memory.rs`.
- A big-endian machine.
- A file with an empty tile, one of no bytes, against GDAL. None of the four
  files has one. The reader gives an error when a read reaches such a tile.
  What GDAL gives for one was not tried.
- A "no data" value near the limits of a 32-bit float.
- Other USGS products, such as those of 1/3 arc-second and of 1 meter.
