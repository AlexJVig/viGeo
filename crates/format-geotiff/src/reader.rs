//! The GeoTIFF reader: validation at open, and windowed strip reads.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use vigeo_core::{ColorInterp, ColorTable, Crs, DataType, GeoTransform, RasterSource, Window};
use weezl::{BitOrder, LzwStatus, decode::Decoder as LzwDecoder};

use crate::Error;
use crate::color::color_table_from_color_map;
use crate::geokeys::{self, GeoKeys};
use crate::geotransform::geo_transform;
use crate::srs::crs_from_geokeys;
use crate::tiff::Tiff;

// Tags, with the TIFF 6.0 and GeoTIFF names.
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
const PREDICTOR: u16 = 317;
const COLOR_MAP: u16 = 320;
const TILE_WIDTH: u16 = 322;
const TILE_OFFSETS: u16 = 324;
const SAMPLE_FORMAT: u16 = 339;
const MODEL_PIXEL_SCALE: u16 = 33550;
const MODEL_TIEPOINT: u16 = 33922;
const MODEL_TRANSFORMATION: u16 = 34264;

const PHOTOMETRIC_PALETTE: u32 = 3;
const RASTER_PIXEL_IS_POINT: u16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compression {
    None,
    Lzw,
}

/// A GeoTIFF file, open for windowed reads.
pub struct GeoTiffReader<R> {
    reader: R,
    width: u32,
    height: u32,
    rows_per_strip: u32,
    compression: Compression,
    strip_offsets: Vec<u32>,
    strip_byte_counts: Vec<u32>,
    color_table: ColorTable,
    geo_transform: Option<GeoTransform>,
    crs: Option<Crs>,
    lzw: LzwDecoder,
    /// One compressed strip.
    compressed: Vec<u8>,
    /// One decoded row.
    row: Vec<u8>,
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

        if tiff.has(TILE_WIDTH) || tiff.has(TILE_OFFSETS) {
            return Err(Error::Unsupported(
                "tiled TIFF files are not read, only strips".to_string(),
            ));
        }

        let width = tiff.required(IMAGE_WIDTH, "ImageWidth")?;
        let height = tiff.required(IMAGE_LENGTH, "ImageLength")?;
        if width == 0 || height == 0 {
            return Err(Error::Malformed("the image has no pixels".to_string()));
        }

        let bits = tiff.first(BITS_PER_SAMPLE, 1)?;
        let samples = tiff.first(SAMPLES_PER_PIXEL, 1)?;
        let photometric = tiff.required(PHOTOMETRIC_INTERPRETATION, "PhotometricInterpretation")?;
        if bits != 8 || samples != 1 || photometric != PHOTOMETRIC_PALETTE {
            return Err(Error::Unsupported(format!(
                "only 8-bit palette images are read; this one has {bits} bits per sample, \
                 {samples} samples per pixel and photometric interpretation {photometric}"
            )));
        }
        let sample_format = tiff.first(SAMPLE_FORMAT, 1)?;
        if sample_format != 1 {
            return Err(Error::Unsupported(format!(
                "sample format {sample_format} is not read, only unsigned integers"
            )));
        }
        let fill_order = tiff.first(FILL_ORDER, 1)?;
        if fill_order != 1 {
            return Err(Error::Unsupported(format!(
                "fill order {fill_order} is not read"
            )));
        }
        let compression = match tiff.first(COMPRESSION, 1)? {
            1 => Compression::None,
            5 => Compression::Lzw,
            other => {
                return Err(Error::Unsupported(format!(
                    "compression {other} is not read, only none (1) and LZW (5)"
                )));
            }
        };
        let predictor = tiff.first(PREDICTOR, 1)?;
        if predictor != 1 {
            return Err(Error::Unsupported(format!(
                "predictor {predictor} is not read"
            )));
        }

        // Strips. A missing RowsPerStrip means one strip for the whole image.
        let rows_per_strip = tiff.first(ROWS_PER_STRIP, u32::MAX)?;
        if rows_per_strip == 0 {
            return Err(Error::Malformed("RowsPerStrip is zero".to_string()));
        }
        let rows_per_strip = rows_per_strip.min(height);
        let strip_offsets = tiff
            .unsigned(STRIP_OFFSETS)?
            .ok_or_else(|| Error::Malformed("the StripOffsets tag is missing".to_string()))?;
        let strip_byte_counts = tiff
            .unsigned(STRIP_BYTE_COUNTS)?
            .ok_or_else(|| Error::Malformed("the StripByteCounts tag is missing".to_string()))?;
        let strip_count = height.div_ceil(rows_per_strip) as usize;
        if strip_offsets.len() != strip_count || strip_byte_counts.len() != strip_count {
            return Err(Error::Malformed(format!(
                "the image needs {strip_count} strips, but the file lists {} offsets and {} byte counts",
                strip_offsets.len(),
                strip_byte_counts.len()
            )));
        }

        // The color table.
        let color_map = tiff
            .shorts(COLOR_MAP)?
            .ok_or_else(|| Error::Malformed("the ColorMap tag is missing".to_string()))?;
        if color_map.len() != 3 * 256 {
            return Err(Error::Malformed(format!(
                "the ColorMap tag has {} values, but 768 are expected",
                color_map.len()
            )));
        }
        let color_table =
            color_table_from_color_map(&color_map[..256], &color_map[256..512], &color_map[512..]);

        // Georeferencing.
        let keys = GeoKeys::read(&mut tiff)?;
        let pixel_is_point = keys.as_ref().and_then(|k| k.short(geokeys::GT_RASTER_TYPE))
            == Some(RASTER_PIXEL_IS_POINT);
        let pixel_scale = tiff.doubles(MODEL_PIXEL_SCALE)?;
        let tiepoints = tiff.doubles(MODEL_TIEPOINT)?;
        let geo_transform =
            geo_transform(pixel_scale.as_deref(), tiepoints.as_deref(), pixel_is_point);
        if geo_transform.is_none() && tiff.has(MODEL_TRANSFORMATION) {
            return Err(Error::Unsupported(
                "georeferencing by a ModelTransformation matrix is not read".to_string(),
            ));
        }
        let crs = match &keys {
            Some(keys) => Some(crs_from_geokeys(keys)?),
            None => None,
        };

        // Every strip must lie inside the file.
        let (reader, file_len) = tiff.into_parts();
        for (strip, (&offset, &count)) in strip_offsets.iter().zip(&strip_byte_counts).enumerate() {
            if u64::from(offset) + u64::from(count) > file_len {
                return Err(Error::Malformed(format!(
                    "strip {strip} lies outside the file"
                )));
            }
        }

        Ok(GeoTiffReader {
            reader,
            width,
            height,
            rows_per_strip,
            compression,
            strip_offsets,
            strip_byte_counts,
            color_table,
            geo_transform,
            crs,
            lzw: LzwDecoder::with_tiff_size_switch(BitOrder::Msb, 8),
            compressed: Vec::new(),
            row: Vec::new(),
        })
    }

    /// The natural block of the file: the image width by the rows per strip.
    /// This is what `gdalinfo` prints as `Block=`.
    pub fn block_size(&self) -> (u32, u32) {
        (self.width, self.rows_per_strip)
    }

    /// Reads the wanted rows of one uncompressed strip straight from the
    /// file, each row's wanted columns only.
    fn read_plain_strip(
        &mut self,
        strip: usize,
        rows: std::ops::Range<u32>,
        window: Window,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        let width = u64::from(self.width);
        let first_row = strip as u32 * self.rows_per_strip;
        let rows_in_strip = self.rows_per_strip.min(self.height - first_row);
        if u64::from(self.strip_byte_counts[strip]) < u64::from(rows_in_strip) * width {
            return Err(Error::Malformed(format!(
                "strip {strip} is shorter than its rows"
            )));
        }
        let x_size = window.x_size as usize;
        for row in rows {
            let position = u64::from(self.strip_offsets[strip])
                + u64::from(row - first_row) * width
                + u64::from(window.x_off);
            let start = (row - window.y_off) as usize * x_size;
            self.reader.seek(SeekFrom::Start(position))?;
            self.reader.read_exact(&mut buf[start..start + x_size])?;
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
        rows: std::ops::Range<u32>,
        window: Window,
        buf: &mut [u8],
    ) -> Result<(), Error> {
        let first_row = strip as u32 * self.rows_per_strip;
        self.compressed
            .resize(self.strip_byte_counts[strip] as usize, 0);
        self.reader
            .seek(SeekFrom::Start(u64::from(self.strip_offsets[strip])))?;
        self.reader.read_exact(&mut self.compressed)?;
        self.row.resize(self.width as usize, 0);
        self.lzw.reset();

        let x_off = window.x_off as usize;
        let x_size = window.x_size as usize;
        let mut input = &self.compressed[..];
        // Rows before the wanted ones still have to be decoded, because an
        // LZW stream can only be read from its start.
        for row in first_row..rows.end {
            let mut filled = 0;
            while filled < self.row.len() {
                let step = self.lzw.decode_bytes(input, &mut self.row[filled..]);
                input = &input[step.consumed_in..];
                filled += step.consumed_out;
                if filled == self.row.len() {
                    break;
                }
                let stalled = step.consumed_in == 0 && step.consumed_out == 0;
                match step.status {
                    Ok(LzwStatus::Ok) if !stalled => {}
                    Ok(_) => {
                        return Err(Error::Malformed(format!(
                            "strip {strip} ends before row {row} is complete"
                        )));
                    }
                    Err(e) => {
                        return Err(Error::Malformed(format!(
                            "strip {strip} has bad LZW data in row {row}: {e}"
                        )));
                    }
                }
            }
            if row >= rows.start {
                let start = (row - window.y_off) as usize * x_size;
                buf[start..start + x_size].copy_from_slice(&self.row[x_off..x_off + x_size]);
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
        1
    }

    fn data_type(&self) -> DataType {
        DataType::Byte
    }

    fn color_interp(&self) -> ColorInterp {
        ColorInterp::PaletteIndex
    }

    fn color_table(&self) -> Option<&ColorTable> {
        Some(&self.color_table)
    }

    fn geo_transform(&self) -> Option<GeoTransform> {
        self.geo_transform
    }

    fn crs(&self) -> Option<&Crs> {
        self.crs.as_ref()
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
        if buf.len() as u64 != window.pixel_count() {
            return Err(Error::InvalidRequest(format!(
                "the buffer holds {} bytes, but the window needs {}",
                buf.len(),
                window.pixel_count()
            )));
        }
        if window.x_size == 0 || window.y_size == 0 {
            return Ok(());
        }

        let y_end = y_end as u32;
        let first_strip = window.y_off / self.rows_per_strip;
        let last_strip = (y_end - 1) / self.rows_per_strip;
        for strip in first_strip..=last_strip {
            let strip_start = strip * self.rows_per_strip;
            let strip_end = strip_start.saturating_add(self.rows_per_strip);
            let rows = window.y_off.max(strip_start)..y_end.min(strip_end);
            match self.compression {
                Compression::None => self.read_plain_strip(strip as usize, rows, window, buf)?,
                Compression::Lzw => self.read_lzw_strip(strip as usize, rows, window, buf)?,
            }
        }
        Ok(())
    }
}
