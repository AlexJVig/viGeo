//! The GeoTIFF reader: validation at open, and windowed reads.
//!
//! Three kinds of file are read. Two are those that FAA charts come in: a
//! palette image stored in strips, as the VFR charts are, and a full-color
//! image stored in tiles, as the IFR enroute charts are. Strips and tiles,
//! one 8-bit sample a pixel and three, go together in any way. The third is
//! the kind that USGS 3DEP elevation files come in: one 32-bit float a pixel,
//! stored in tiles with LZW and the floating-point predictor, and no other
//! way.
//!
//! Only the file's first image is read. An overview behind it is never looked
//! at.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use vigeo_core::{ColorInterp, ColorTable, Crs, DataType, GeoTransform, RasterSource, Window};
use weezl::{BitOrder, LzwStatus, decode::Decoder as LzwDecoder};

use crate::Error;
use crate::color::color_table_from_color_map;
use crate::geokeys::{self, GeoKeys};
use crate::geotransform::{geo_transform, geo_transform_from_matrix};
use crate::predictor;
use crate::srs::crs_from_geokeys;
use crate::tiff::Tiff;

// Tags, with the TIFF 6.0 and GeoTIFF names.
const NEW_SUBFILE_TYPE: u16 = 254;
const IMAGE_WIDTH: u16 = 256;
const IMAGE_LENGTH: u16 = 257;
const BITS_PER_SAMPLE: u16 = 258;
const COMPRESSION: u16 = 259;
const PHOTOMETRIC_INTERPRETATION: u16 = 262;
const FILL_ORDER: u16 = 266;
const STRIP_OFFSETS: u16 = 273;
const SAMPLES_PER_PIXEL: u16 = 277;
const ROWS_PER_STRIP: u16 = 278;
const STRIP_BYTE_COUNTS: u16 = 279;
const PLANAR_CONFIGURATION: u16 = 284;
const PREDICTOR: u16 = 317;
const COLOR_MAP: u16 = 320;
const TILE_WIDTH: u16 = 322;
const TILE_LENGTH: u16 = 323;
const TILE_OFFSETS: u16 = 324;
const TILE_BYTE_COUNTS: u16 = 325;
const EXTRA_SAMPLES: u16 = 338;
const SAMPLE_FORMAT: u16 = 339;
const MODEL_PIXEL_SCALE: u16 = 33550;
const MODEL_TIEPOINT: u16 = 33922;
const MODEL_TRANSFORMATION: u16 = 34264;
/// GDAL's own tag: the "no data" value, as text.
const GDAL_NODATA: u16 = 42113;

const PHOTOMETRIC_MINISBLACK: u32 = 1;
const PHOTOMETRIC_RGB: u32 = 2;
const PHOTOMETRIC_PALETTE: u32 = 3;
const SAMPLE_FORMAT_UINT: u32 = 1;
const SAMPLE_FORMAT_IEEE_FP: u32 = 3;
const PREDICTOR_NONE: u32 = 1;
const PREDICTOR_FLOATING_POINT: u32 = 3;
const RASTER_PIXEL_IS_POINT: u16 = 2;

/// The most BitsPerSample values that are read. No pixel that is read has more
/// than three samples, BitsPerSample has one value for each sample, and no more
/// of them are read.
const MOST_SAMPLES: u32 = 3;

/// A color map's values: a red, a green and a blue one for each of the 256
/// palette indices.
const COLOR_MAP_VALUES: u32 = 3 * 256;

/// The most bytes of GDAL_NODATA text that are read as a number. The shortest
/// plain decimal text that gives a 64-bit float back has 327 characters at
/// most.
const NO_DATA_MOST: u32 = 1024;

/// The most characters of a GDAL_NODATA text that an error quotes.
const NO_DATA_QUOTED: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compression {
    None,
    Lzw,
}

/// How the image's pixels are laid out in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    /// Bands of rows, each the image's whole width.
    Strips { rows: u32 },
    /// Tiles of one size, row by row. The tiles at the right and at the
    /// bottom are stored whole, even where they hang over the image's edge.
    Tiles { width: u32, height: u32 },
}

/// A GeoTIFF file, open for windowed reads.
pub struct GeoTiffReader<R> {
    reader: R,
    width: u32,
    height: u32,
    /// The samples of a pixel: 1 for a palette image or a float image, 3 for
    /// red, green and blue.
    samples: u32,
    /// Byte, or Float32 for a float image.
    data_type: DataType,
    layout: Layout,
    compression: Compression,
    /// Where each strip or tile lies in the file, and how many bytes it has.
    offsets: Vec<u32>,
    byte_counts: Vec<u32>,
    /// The color table of a palette image.
    color_table: Option<ColorTable>,
    geo_transform: Option<GeoTransform>,
    crs: Option<Crs>,
    /// The value of the GDAL_NODATA tag.
    no_data: Option<f64>,
    lzw: LzwDecoder,
    /// One compressed strip or tile.
    compressed: Vec<u8>,
    /// One decoded row of a strip, or one decoded tile.
    decoded: Vec<u8>,
}

/// The length that a work buffer starts with when the length that it must
/// reach is larger. A megabyte holds a tile of 512 by 512 floats.
const FIRST_FILL: usize = 1 << 20;

/// Why a block of LZW data could not be decoded to its full length.
enum LzwFailure {
    /// The data ended first.
    Short,
    /// The data is not LZW.
    Bad(String),
    /// The system did not give the memory for the decoded data.
    NoMemory,
}

/// Decodes LZW data until the first `len` bytes of `out` are full, and moves
/// `input` past what was used. Data beyond that is left alone: some files, FAA
/// charts among them, carry stray data after the last row.
///
/// `len` comes from the header, and the data may fall far short of it. So
/// `out` grows only as the data fills it: it starts with `FIRST_FILL` bytes at
/// most, then doubles, and never goes past `len`. A buffer that is long enough
/// is used as it is.
fn lzw_fill(
    lzw: &mut LzwDecoder,
    input: &mut &[u8],
    out: &mut Vec<u8>,
    len: usize,
) -> Result<(), LzwFailure> {
    let mut filled = 0;
    while filled < len {
        if filled == out.len() {
            let longer = len.min(FIRST_FILL.max(out.len().saturating_mul(2)));
            out.try_reserve_exact(longer - out.len())
                .map_err(|_| LzwFailure::NoMemory)?;
            out.resize(longer, 0);
        }
        let end = len.min(out.len());
        let step = lzw.decode_bytes(input, &mut out[filled..end]);
        *input = &input[step.consumed_in..];
        filled += step.consumed_out;
        if filled == len {
            break;
        }
        let stalled = step.consumed_in == 0 && step.consumed_out == 0;
        // A step that filled the buffer goes on in a longer one, unless it
        // came to the end of the data or to data that is bad.
        match step.status {
            Ok(LzwStatus::Ok) if !stalled => {}
            Ok(_) => return Err(LzwFailure::Short),
            Err(e) => return Err(LzwFailure::Bad(e.to_string())),
        }
    }
    Ok(())
}

/// The most bytes that `stored` bytes of LZW data can decode to. A code takes
/// 9 bits or more. It stands for 3,839 bytes at most: the table has 4,096
/// places, the first 258 are taken, and each place after them holds a string
/// that is at most one byte longer than the longest before it.
///
/// The sizes of a tile and of a row come from the header, and the reader has
/// only the file's word for them. It holds each against this number before it
/// takes memory for it. No data can decode to more, so nothing that could be
/// read is refused.
fn lzw_most(stored: u32) -> u64 {
    u64::from(stored) * 8 / 9 * 3839
}

/// The error for memory that cannot be had.
fn no_memory<E>(_: E) -> Error {
    Error::Io(std::io::ErrorKind::OutOfMemory.into())
}

/// Makes a work buffer `len` bytes long. Memory that the system does not give
/// is an error here, where `Vec::resize` would end the program.
fn set_len(buf: &mut Vec<u8>, len: u64) -> Result<(), Error> {
    let len = usize::try_from(len).map_err(no_memory)?;
    buf.try_reserve(len.saturating_sub(buf.len()))
        .map_err(no_memory)?;
    buf.resize(len, 0);
    Ok(())
}

/// Refuses every float image but the one kind that is read: one 32-bit float a
/// pixel. The layout, the compression and the predictor are looked at by the
/// caller.
fn check_float_pixels(
    bits: &[u32],
    sample_format: u32,
    samples: u32,
    photometric: u32,
) -> Result<(), Error> {
    let unsupported = |what: String| Err(Error::Unsupported(what));
    if sample_format != SAMPLE_FORMAT_IEEE_FP {
        return unsupported(format!(
            "32-bit samples are read only as floats (sample format 3), \
             and this file has sample format {sample_format}"
        ));
    }
    if samples != 1 {
        return unsupported(format!(
            "float images are read only with one sample per pixel, \
             and this file has {samples} samples per pixel"
        ));
    }
    if bits.is_empty() || bits.iter().any(|bits| *bits != 32) {
        return unsupported(format!(
            "float samples are read only with 32 bits, and this file has {} bits per sample",
            bits.first().copied().unwrap_or(0)
        ));
    }
    if photometric != PHOTOMETRIC_MINISBLACK {
        return unsupported(format!(
            "float images are read only with photometric interpretation 1, \
             and this file has photometric interpretation {photometric}"
        ));
    }
    Ok(())
}

/// The value of the GDAL_NODATA tag, or `None` when the file names none. The
/// tag is text, and text that is no number is refused. So is a tag that is
/// longer than any number, before its text is looked at.
fn no_data_value<R: Read + Seek>(tiff: &mut Tiff<R>) -> Result<Option<f64>, Error> {
    let Some(bytes) = tiff.ascii(GDAL_NODATA, NO_DATA_MOST)? else {
        return Ok(None);
    };
    if let Some(count) = tiff
        .count(GDAL_NODATA)
        .filter(|count| *count > NO_DATA_MOST)
    {
        return Err(Error::Malformed(format!(
            "the GDAL_NODATA tag holds {count} bytes, and a number has {NO_DATA_MOST} at most"
        )));
    }
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_matches(|c: char| c == '\0' || c.is_whitespace());
    if text.is_empty() {
        return Ok(None);
    }
    text.parse().map(Some).map_err(|_| {
        // A long text is quoted in part, so that the message stays short.
        let mut characters = text.chars();
        let start: String = characters.by_ref().take(NO_DATA_QUOTED).collect();
        let quoted = match characters.count() {
            0 => format!("{start:?}"),
            1 => format!("{start:?} and 1 more character"),
            more => format!("{start:?} and {more} more characters"),
        };
        Error::Malformed(format!(
            "the GDAL_NODATA tag holds {quoted}, which is not a number"
        ))
    })
}

impl GeoTiffReader<File> {
    /// Opens a GeoTIFF file on disk.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, Error> {
        Self::new(File::open(path).map_err(Error::Io)?)
    }
}

impl<R: Read + Seek> GeoTiffReader<R> {
    /// Opens a GeoTIFF from anything that can be read and searched.
    ///
    /// Only the header, the tags and the strip tables are read here. Their
    /// size depends on the number of strips, not on the number of pixels.
    pub fn new(reader: R) -> Result<Self, Error> {
        let mut tiff = Tiff::open(reader)?;

        let width = tiff.required(IMAGE_WIDTH, "ImageWidth")?;
        let height = tiff.required(IMAGE_LENGTH, "ImageLength")?;
        if width == 0 || height == 0 {
            return Err(Error::Malformed("the image has no pixels".to_string()));
        }
        // Only the first image is read, so it must not be a reduced copy of
        // another one.
        if tiff.first(NEW_SUBFILE_TYPE, 0)? & 1 != 0 {
            return Err(Error::Unsupported(
                "the first image is a reduced copy of another image (NewSubfileType bit 0), \
                 and only a full image is read"
                    .to_string(),
            ));
        }

        // Pixels: one palette index, or red, green and blue, a byte each, or
        // one 32-bit float.
        let bits = tiff
            .unsigned(BITS_PER_SAMPLE, MOST_SAMPLES)?
            .unwrap_or_else(|| vec![1]);
        let samples = tiff.first(SAMPLES_PER_PIXEL, 1)?;
        let photometric = tiff.required(PHOTOMETRIC_INTERPRETATION, "PhotometricInterpretation")?;
        let sample_format = tiff.first(SAMPLE_FORMAT, 1)?;
        let float = sample_format == SAMPLE_FORMAT_IEEE_FP || bits.contains(&32);
        if float {
            check_float_pixels(&bits, sample_format, samples, photometric)?;
        } else {
            let known = matches!(
                (samples, photometric),
                (1, PHOTOMETRIC_PALETTE) | (3, PHOTOMETRIC_RGB)
            );
            if !known || bits.is_empty() || bits.iter().any(|bits| *bits != 8) {
                return Err(Error::Unsupported(format!(
                    "only 8-bit palette images, 8-bit red, green and blue images and 32-bit \
                     float images are read; \
                     this one has {} bits per sample, {samples} samples per pixel and photometric \
                     interpretation {photometric}",
                    bits.first().copied().unwrap_or(0)
                )));
            }
            if samples > 1 {
                let planar = tiff.first(PLANAR_CONFIGURATION, 1)?;
                if planar != 1 {
                    return Err(Error::Unsupported(format!(
                        "planar configuration {planar} is not read, only samples side by side"
                    )));
                }
                if tiff.has(EXTRA_SAMPLES) {
                    return Err(Error::Unsupported(
                        "extra samples beside red, green and blue are not read".to_string(),
                    ));
                }
            }
            if sample_format != SAMPLE_FORMAT_UINT {
                return Err(Error::Unsupported(format!(
                    "sample format {sample_format} is not read, only unsigned integers \
                     and 32-bit floats"
                )));
            }
        }
        let fill_order = tiff.first(FILL_ORDER, 1)?;
        if fill_order != 1 {
            return Err(Error::Unsupported(format!(
                "fill order {fill_order} is not read"
            )));
        }
        let compression = match tiff.first(COMPRESSION, 1)? {
            other if float && other != 5 => {
                return Err(Error::Unsupported(format!(
                    "float samples are read only with LZW compression (5), \
                     and this file has compression {other}"
                )));
            }
            1 => Compression::None,
            5 => Compression::Lzw,
            other => {
                return Err(Error::Unsupported(format!(
                    "compression {other} is not read, only none (1) and LZW (5)"
                )));
            }
        };
        let predictor = tiff.first(PREDICTOR, 1)?;
        if float {
            if predictor != PREDICTOR_FLOATING_POINT {
                return Err(Error::Unsupported(format!(
                    "float samples are read only with the floating-point predictor (3), \
                     and this file has predictor {predictor}"
                )));
            }
        } else if predictor == PREDICTOR_FLOATING_POINT {
            return Err(Error::Unsupported(format!(
                "predictor 3 is read only with 32-bit float samples, and this file has \
                 {} bits per sample of sample format {sample_format}",
                bits[0]
            )));
        } else if predictor != PREDICTOR_NONE {
            return Err(Error::Unsupported(format!(
                "predictor {predictor} is not read"
            )));
        }

        // Tiles, or strips. A missing RowsPerStrip means one strip for the
        // whole image.
        let tiled = tiff.has(TILE_WIDTH) || tiff.has(TILE_OFFSETS);
        if float && !tiled {
            return Err(Error::Unsupported(
                "float samples are read only in tiles, and this file is in strips".to_string(),
            ));
        }
        let (layout, blocks, what, offsets_tag, counts_tag) = if tiled {
            let tile_width = tiff.required(TILE_WIDTH, "TileWidth")?;
            let tile_height = tiff.required(TILE_LENGTH, "TileLength")?;
            if tile_width == 0 || tile_height == 0 {
                return Err(Error::Malformed("the tiles have no pixels".to_string()));
            }
            let layout = Layout::Tiles {
                width: tile_width,
                height: tile_height,
            };
            let blocks =
                u64::from(width.div_ceil(tile_width)) * u64::from(height.div_ceil(tile_height));
            (layout, blocks, "tile", TILE_OFFSETS, TILE_BYTE_COUNTS)
        } else {
            let rows = tiff.first(ROWS_PER_STRIP, u32::MAX)?;
            if rows == 0 {
                return Err(Error::Malformed("RowsPerStrip is zero".to_string()));
            }
            let rows = rows.min(height);
            let layout = Layout::Strips { rows };
            let blocks = u64::from(height.div_ceil(rows));
            (layout, blocks, "strip", STRIP_OFFSETS, STRIP_BYTE_COUNTS)
        };
        let (offsets_name, counts_name) = if tiled {
            ("TileOffsets", "TileByteCounts")
        } else {
            ("StripOffsets", "StripByteCounts")
        };
        // A table of another length than the image needs is refused, and then
        // none of its values are read: both numbers are the file's word.
        let listed = |tag| tiff.count(tag).map_or(0, u64::from);
        let (offsets_listed, counts_listed) = (listed(offsets_tag), listed(counts_tag));
        let fits = offsets_listed == blocks && counts_listed == blocks;
        let most = if fits {
            u32::try_from(blocks).unwrap_or(0)
        } else {
            0
        };
        let offsets = tiff
            .unsigned(offsets_tag, most)?
            .ok_or_else(|| Error::Malformed(format!("the {offsets_name} tag is missing")))?;
        let byte_counts = tiff
            .unsigned(counts_tag, most)?
            .ok_or_else(|| Error::Malformed(format!("the {counts_name} tag is missing")))?;
        if !fits {
            return Err(Error::Malformed(format!(
                "the image needs {blocks} {what}s, but the file lists {offsets_listed} offsets \
                 and {counts_listed} byte counts"
            )));
        }

        // The color table of a palette image.
        let color_table = if photometric == PHOTOMETRIC_PALETTE {
            let color_map = tiff
                .shorts(COLOR_MAP, COLOR_MAP_VALUES)?
                .ok_or_else(|| Error::Malformed("the ColorMap tag is missing".to_string()))?;
            let count = tiff.count(COLOR_MAP).unwrap_or(0);
            if count != COLOR_MAP_VALUES {
                return Err(Error::Malformed(format!(
                    "the ColorMap tag has {count} values, but 768 are expected"
                )));
            }
            Some(color_table_from_color_map(
                &color_map[..256],
                &color_map[256..512],
                &color_map[512..],
            ))
        } else {
            None
        };

        // Georeferencing.
        let keys = GeoKeys::read(&mut tiff)?;
        let pixel_is_point = keys.as_ref().and_then(|k| k.short(geokeys::GT_RASTER_TYPE))
            == Some(RASTER_PIXEL_IS_POINT);
        // The first three values of the pixel scale and the first six of the
        // tiepoints are all that are used. A matrix is used only when it has
        // sixteen values, and a seventeenth tells that it has more.
        let pixel_scale = tiff.doubles(MODEL_PIXEL_SCALE, 3)?;
        let tiepoints = tiff.doubles(MODEL_TIEPOINT, 6)?;
        let matrix = tiff.doubles(MODEL_TRANSFORMATION, 17)?;
        let geo_transform =
            geo_transform(pixel_scale.as_deref(), tiepoints.as_deref(), pixel_is_point)
                .or_else(|| geo_transform_from_matrix(matrix.as_deref(), pixel_is_point));
        let crs = match &keys {
            Some(keys) => Some(crs_from_geokeys(keys)?),
            None => None,
        };
        let no_data = no_data_value(&mut tiff)?;

        // Every strip or tile must lie inside the file.
        let (reader, file_len) = tiff.into_parts();
        for (block, (&offset, &count)) in offsets.iter().zip(&byte_counts).enumerate() {
            if u64::from(offset) + u64::from(count) > file_len {
                return Err(Error::Malformed(format!(
                    "{what} {block} lies outside the file"
                )));
            }
        }

        Ok(GeoTiffReader {
            reader,
            width,
            height,
            samples,
            data_type: if float {
                DataType::Float32
            } else {
                DataType::Byte
            },
            layout,
            compression,
            offsets,
            byte_counts,
            color_table,
            geo_transform,
            crs,
            no_data,
            lzw: LzwDecoder::with_tiff_size_switch(BitOrder::Msb, 8),
            compressed: Vec::new(),
            decoded: Vec::new(),
        })
    }

    /// The natural block of the file: the image width by the rows per
    /// strip, or a tile's width and height. This is what `gdalinfo` prints
    /// as `Block=`.
    pub fn block_size(&self) -> (u32, u32) {
        match self.layout {
            Layout::Strips { rows } => (self.width, rows),
            Layout::Tiles { width, height } => (width, height),
        }
    }

    /// The bytes of one pixel, in the file and in the caller's buffer.
    fn pixel_bytes(&self) -> usize {
        self.samples as usize * self.data_type.size_bytes()
    }

    /// Reads the wanted rows of one uncompressed strip straight from the
    /// file, each row's wanted columns only.
    fn read_plain_strip(
        &mut self,
        strip: usize,
        strip_rows: u32,
        rows: std::ops::Range<u32>,
        window: Window,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        let samples = u64::from(self.samples);
        let row_bytes = u64::from(self.width) * samples;
        let first_row = strip as u32 * strip_rows;
        let rows_in_strip = strip_rows.min(self.height - first_row);
        // With the largest width and height there are, a strip's rows have
        // more bytes than a u64 holds, and so more than any strip has.
        let needed = u64::from(rows_in_strip).checked_mul(row_bytes);
        if needed.is_none_or(|needed| u64::from(self.byte_counts[strip]) < needed) {
            return Err(Error::Malformed(format!(
                "strip {strip} is shorter than its rows"
            )));
        }
        let wanted = window.x_size as usize * self.samples as usize;
        for row in rows {
            let position = u64::from(self.offsets[strip])
                + u64::from(row - first_row) * row_bytes
                + u64::from(window.x_off) * samples;
            let start = (row - window.y_off) as usize * wanted;
            self.reader.seek(SeekFrom::Start(position))?;
            self.reader.read_exact(&mut buf[start..start + wanted])?;
        }
        Ok(())
    }

    /// Decodes one LZW strip row by row, keeping the wanted columns of the
    /// wanted rows.
    ///
    /// Each row is decoded to exactly the image's width and no further.
    /// Some files, FAA charts among them, carry stray data after the last row, and
    /// stopping there is what makes them readable. libtiff does the same.
    fn read_lzw_strip(
        &mut self,
        strip: usize,
        strip_rows: u32,
        rows: std::ops::Range<u32>,
        window: Window,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        let samples = self.samples as usize;
        let first_row = strip as u32 * strip_rows;
        let stored = self.byte_counts[strip];
        // A row is as long as the header says that the image is wide. A
        // strip whose data cannot fill one row is refused before memory is
        // taken for the row. The row's buffer then grows only as the data
        // fills it.
        let row_bytes = u64::from(self.width) * u64::from(self.samples);
        if row_bytes > lzw_most(stored) {
            return Err(Error::Malformed(format!(
                "strip {strip} ends before row {first_row} is complete"
            )));
        }
        let row_len = usize::try_from(row_bytes).map_err(no_memory)?;
        set_len(&mut self.compressed, u64::from(stored))?;
        self.reader
            .seek(SeekFrom::Start(u64::from(self.offsets[strip])))?;
        self.reader.read_exact(&mut self.compressed)?;
        self.lzw.reset();

        let first = window.x_off as usize * samples;
        let wanted = window.x_size as usize * samples;
        let mut input = &self.compressed[..];
        // Rows before the wanted ones still have to be decoded, because an
        // LZW stream can only be read from its start.
        for row in first_row..rows.end {
            match lzw_fill(&mut self.lzw, &mut input, &mut self.decoded, row_len) {
                Ok(()) => {}
                Err(LzwFailure::Short) => {
                    return Err(Error::Malformed(format!(
                        "strip {strip} ends before row {row} is complete"
                    )));
                }
                Err(LzwFailure::Bad(why)) => {
                    return Err(Error::Malformed(format!(
                        "strip {strip} has bad LZW data in row {row}: {why}"
                    )));
                }
                Err(LzwFailure::NoMemory) => return Err(no_memory(())),
            }
            if row >= rows.start {
                let start = (row - window.y_off) as usize * wanted;
                buf[start..start + wanted].copy_from_slice(&self.decoded[first..first + wanted]);
            }
        }
        Ok(())
    }

    /// Reads one tile whole, and copies the part of it that the window
    /// wants. A tile cannot be read in part when it is compressed, and
    /// tiles are small.
    ///
    /// A tile's size comes from the header, and can be any two numbers. A
    /// tile whose data cannot fill that size is refused before memory is
    /// taken for it. LZW data may also fall short of a size that it could
    /// have filled, so an LZW tile's buffer grows only as the data fills it.
    fn read_tile(
        &mut self,
        tile: usize,
        (tile_width, tile_height): (u32, u32),
        window: Window,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        let pixel = self.pixel_bytes();
        let stored = self.byte_counts[tile];
        // The width times the height fits in a u64 whatever the two are.
        // With the bytes of a pixel it may not, and then it is more than any
        // tile's data can fill.
        let tile_bytes = (u64::from(tile_width) * u64::from(tile_height)).checked_mul(pixel as u64);
        let most = match self.compression {
            Compression::None => u64::from(stored),
            Compression::Lzw => lzw_most(stored),
        };
        let Some(tile_bytes) = tile_bytes.filter(|bytes| *bytes <= most) else {
            return Err(Error::Malformed(match self.compression {
                Compression::None => format!("tile {tile} is shorter than its pixels"),
                Compression::Lzw => format!("tile {tile} ends before it is complete"),
            }));
        };
        let tile_len = usize::try_from(tile_bytes).map_err(no_memory)?;
        // An uncompressed tile's buffer is made at once: its stored bytes can
        // fill it, as was just seen. An LZW tile's buffer grows as it is
        // decoded.
        if self.compression == Compression::None {
            set_len(&mut self.decoded, tile_bytes)?;
        }
        self.reader
            .seek(SeekFrom::Start(u64::from(self.offsets[tile])))?;
        match self.compression {
            Compression::None => self.reader.read_exact(&mut self.decoded)?,
            Compression::Lzw => {
                set_len(&mut self.compressed, u64::from(stored))?;
                self.reader.read_exact(&mut self.compressed)?;
                self.lzw.reset();
                let mut input = &self.compressed[..];
                match lzw_fill(&mut self.lzw, &mut input, &mut self.decoded, tile_len) {
                    Ok(()) => {}
                    Err(LzwFailure::Short) => {
                        return Err(Error::Malformed(format!(
                            "tile {tile} ends before it is complete"
                        )));
                    }
                    Err(LzwFailure::Bad(why)) => {
                        return Err(Error::Malformed(format!(
                            "tile {tile} has bad LZW data: {why}"
                        )));
                    }
                    Err(LzwFailure::NoMemory) => return Err(no_memory(())),
                }
            }
        }

        // The tile's place in the image, and the part of it in the window.
        // A tile at the right or at the bottom may end past the last column
        // or row that a u32 can count, and the window ends before that.
        let across = self.width.div_ceil(tile_width) as usize;
        let tile_x = (tile % across) as u32 * tile_width;
        let tile_y = (tile / across) as u32 * tile_height;
        let x0 = window.x_off.max(tile_x);
        let x1 = (window.x_off + window.x_size).min(tile_x.saturating_add(tile_width));
        let y0 = window.y_off.max(tile_y);
        let y1 = (window.y_off + window.y_size).min(tile_y.saturating_add(tile_height));
        let wanted = (x1 - x0) as usize * pixel;
        let row_bytes = tile_width as usize * pixel;
        let skipped = (x0 - tile_x) as usize;
        for row in y0..y1 {
            let from = (row - tile_y) as usize * row_bytes;
            let to = ((row - window.y_off) as usize * window.x_size as usize
                + (x0 - window.x_off) as usize)
                * pixel;
            let out = &mut buf[to..to + wanted];
            if self.data_type == DataType::Float32 {
                // Float samples are read with the floating-point predictor
                // only. It works on each row of the tile by itself, over the
                // tile's whole width.
                predictor::decode_row(&mut self.decoded[from..from + row_bytes], skipped, out);
            } else {
                out.copy_from_slice(&self.decoded[from + skipped * pixel..][..wanted]);
            }
        }
        Ok(())
    }
}

impl<R: Read + Seek> RasterSource for GeoTiffReader<R> {
    type Error = Error;

    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn band_count(&self) -> u32 {
        self.samples
    }

    fn data_type(&self) -> DataType {
        self.data_type
    }

    fn color_interp(&self) -> ColorInterp {
        if self.data_type == DataType::Float32 {
            ColorInterp::Gray
        } else if self.color_table.is_some() {
            ColorInterp::PaletteIndex
        } else {
            ColorInterp::Red
        }
    }

    fn color_table(&self) -> Option<&ColorTable> {
        self.color_table.as_ref()
    }

    fn geo_transform(&self) -> Option<GeoTransform> {
        self.geo_transform
    }

    fn crs(&self) -> Option<&Crs> {
        self.crs.as_ref()
    }

    fn no_data_value(&self) -> Option<f64> {
        self.no_data
    }

    fn read_window(&mut self, window: Window, buf: &mut [u8]) -> Result<(), Error> {
        let x_end = u64::from(window.x_off) + u64::from(window.x_size);
        let y_end = u64::from(window.y_off) + u64::from(window.y_size);
        if x_end > u64::from(self.width) || y_end > u64::from(self.height) {
            return Err(Error::InvalidRequest(format!(
                "the window reaches to ({x_end}, {y_end}), but the image is {} by {}",
                self.width, self.height
            )));
        }
        let needed = window
            .pixel_count()
            .saturating_mul(self.pixel_bytes() as u64);
        if buf.len() as u64 != needed {
            return Err(Error::InvalidRequest(format!(
                "the buffer holds {} bytes, but the window needs {needed}",
                buf.len()
            )));
        }
        if window.x_size == 0 || window.y_size == 0 {
            return Ok(());
        }

        let (x_end, y_end) = (x_end as u32, y_end as u32);
        match self.layout {
            Layout::Strips { rows: strip_rows } => {
                let first_strip = window.y_off / strip_rows;
                let last_strip = (y_end - 1) / strip_rows;
                for strip in first_strip..=last_strip {
                    let strip_start = strip * strip_rows;
                    let strip_end = strip_start.saturating_add(strip_rows);
                    let rows = window.y_off.max(strip_start)..y_end.min(strip_end);
                    let strip = strip as usize;
                    match self.compression {
                        Compression::None => {
                            self.read_plain_strip(strip, strip_rows, rows, window, buf)?;
                        }
                        Compression::Lzw => {
                            self.read_lzw_strip(strip, strip_rows, rows, window, buf)?;
                        }
                    }
                }
            }
            Layout::Tiles { width, height } => {
                let across = self.width.div_ceil(width);
                for row in window.y_off / height..=(y_end - 1) / height {
                    for column in window.x_off / width..=(x_end - 1) / width {
                        let tile = row as usize * across as usize + column as usize;
                        self.read_tile(tile, (width, height), window, buf)?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_that_cannot_be_had_is_an_error() {
        let mut buf = vec![1, 2, 3];
        set_len(&mut buf, 5).unwrap();
        assert_eq!(buf, [1, 2, 3, 0, 0]);
        set_len(&mut buf, 2).unwrap();
        assert_eq!(buf, [1, 2]);

        // More bytes than any system has. The buffer is left as it was.
        let error = set_len(&mut buf, u64::MAX).unwrap_err();
        let Error::Io(error) = error else {
            panic!("{error}");
        };
        assert_eq!(error.kind(), std::io::ErrorKind::OutOfMemory);
        assert_eq!(buf, [1, 2]);
    }

    #[test]
    fn lzw_data_decodes_to_3839_bytes_a_code_at_most() {
        // No whole code, one code, and the most that a tile can store.
        assert_eq!(lzw_most(0), 0);
        assert_eq!(lzw_most(1), 0);
        assert_eq!(lzw_most(2), 3839);
        assert_eq!(lzw_most(9), 8 * 3839);
        assert_eq!(lzw_most(u32::MAX), 3_817_748_706 * 3839);
    }

    /// `bytes` as the LZW data of a TIFF.
    fn packed(bytes: &[u8]) -> Vec<u8> {
        weezl::encode::Encoder::with_tiff_size_switch(BitOrder::Msb, 8)
            .encode(bytes)
            .unwrap()
    }

    /// Fills `out` up to `len` from LZW data, and names what went wrong.
    fn fill(data: &[u8], out: &mut Vec<u8>, len: usize) -> Result<(), String> {
        let mut lzw = LzwDecoder::with_tiff_size_switch(BitOrder::Msb, 8);
        lzw_fill(&mut lzw, &mut &data[..], out, len).map_err(|failure| match failure {
            LzwFailure::Short => "short".to_string(),
            LzwFailure::Bad(why) => format!("bad: {why}"),
            LzwFailure::NoMemory => "no memory".to_string(),
        })
    }

    #[test]
    fn a_work_buffer_starts_small_and_doubles_as_the_data_fills_it() {
        // A length to reach that is no multiple of the first one.
        let len = 5 * FIRST_FILL + 3;
        // The bytes that the data gives, and the buffer's length after them.
        for (given, length) in [
            (0, FIRST_FILL),
            (FIRST_FILL - 1, FIRST_FILL),
            (FIRST_FILL + 1, 2 * FIRST_FILL),
            (2 * FIRST_FILL + 1, 4 * FIRST_FILL),
            (4 * FIRST_FILL + 1, len),
        ] {
            let mut out = Vec::new();
            let short = Err("short".to_string());
            assert_eq!(fill(&packed(&vec![7; given]), &mut out, len), short);
            assert_eq!(out.len(), length, "{given} bytes given");
        }
        // Data that does fill the length, below and above the first one.
        for len in [1, 1000, FIRST_FILL - 1, FIRST_FILL, FIRST_FILL + 1, len] {
            let bytes = vec![7; len];
            let mut out = Vec::new();
            fill(&packed(&bytes), &mut out, len).unwrap();
            assert!(out == bytes, "{len}");
        }
    }

    #[test]
    fn a_work_buffer_that_is_long_enough_is_used_as_it_is() {
        let bytes: Vec<u8> = (0..1000u32).map(|i| (i % 7) as u8).collect();
        let mut out = vec![0xAA; 1500];
        let at = out.as_ptr();
        // The data gives more than is asked for, and the rest is left alone.
        fill(&packed(&bytes), &mut out, 600).unwrap();
        assert_eq!((out.as_ptr(), out.len()), (at, 1500));
        assert_eq!(out[..600], bytes[..600]);
        assert!(out[600..].iter().all(|byte| *byte == 0xAA));
    }

    #[test]
    fn a_buffer_that_grows_gets_what_a_long_one_gets() {
        // A run of one value, whose codes stand for longer and longer
        // strings, and then noise of three values.
        let mut state = 1u32;
        let mut bytes = vec![7u8; 1500];
        bytes.extend((0..1500).map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as u8 % 3
        }));
        let whole = packed(&bytes);
        // Data that ends early, and data that goes bad near its end.
        let cut = whole[..whole.len() / 2].to_vec();
        let mut bad = whole[..whole.len() - 3].to_vec();
        bad.extend_from_slice(&[0xff; 4]);
        let more = bytes.len() + 500;

        for (data, len, outcome) in [
            (&whole, bytes.len(), ""),
            (&whole, 2000, ""),
            (&whole, more, "short"),
            (&cut, bytes.len(), "short"),
            (&bad, more, "bad: "),
        ] {
            let mut long = vec![0; len];
            let expected = fill(data, &mut long, len);
            match &expected {
                Ok(()) => assert!(outcome.is_empty() && long == bytes[..len]),
                Err(why) => assert!(!outcome.is_empty() && why.starts_with(outcome), "{why}"),
            }
            // A buffer of `split` bytes is made longer when it is full. So
            // each `split` cuts the decoding at another place, most of them
            // inside the string of one code.
            for split in 1..len {
                let mut out = vec![0; split];
                assert_eq!(fill(data, &mut out, len), expected, "{split}");
                assert!(expected.is_err() || out == long, "{split}");
            }
        }
    }
}
