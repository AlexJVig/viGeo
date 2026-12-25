//! The GeoTIFF key directory.
//!
//! Written from the GeoTIFF specification. Keys live in three TIFF tags: a
//! directory of SHORT values, an array of DOUBLE values and one ASCII string.

use std::io::{Read, Seek};

use crate::Error;
use crate::tiff::Tiff;

const GEO_KEY_DIRECTORY: u16 = 34735;
const GEO_DOUBLE_PARAMS: u16 = 34736;
const GEO_ASCII_PARAMS: u16 = 34737;

// Key identifiers, with the specification's names.
pub(crate) const GT_MODEL_TYPE: u16 = 1024;
pub(crate) const GT_RASTER_TYPE: u16 = 1025;
pub(crate) const GT_CITATION: u16 = 1026;
pub(crate) const GEOGRAPHIC_TYPE: u16 = 2048;
pub(crate) const GEOG_CITATION: u16 = 2049;
pub(crate) const GEOG_ANGULAR_UNITS: u16 = 2054;
pub(crate) const GEOG_SEMI_MAJOR_AXIS: u16 = 2057;
pub(crate) const GEOG_INV_FLATTENING: u16 = 2059;
pub(crate) const PROJECTED_CS_TYPE: u16 = 3072;
pub(crate) const PROJ_COORD_TRANS: u16 = 3075;
pub(crate) const PROJ_LINEAR_UNITS: u16 = 3076;
pub(crate) const PROJ_STD_PARALLEL_1: u16 = 3078;
pub(crate) const PROJ_STD_PARALLEL_2: u16 = 3079;
pub(crate) const PROJ_NAT_ORIGIN_LONG: u16 = 3080;
pub(crate) const PROJ_NAT_ORIGIN_LAT: u16 = 3081;
pub(crate) const PROJ_FALSE_EASTING: u16 = 3082;
pub(crate) const PROJ_FALSE_NORTHING: u16 = 3083;
pub(crate) const PROJ_FALSE_ORIGIN_LONG: u16 = 3084;
pub(crate) const PROJ_FALSE_ORIGIN_LAT: u16 = 3085;
pub(crate) const PROJ_FALSE_ORIGIN_EASTING: u16 = 3086;
pub(crate) const PROJ_FALSE_ORIGIN_NORTHING: u16 = 3087;
pub(crate) const PROJ_CENTER_LONG: u16 = 3088;
pub(crate) const PROJ_CENTER_LAT: u16 = 3089;
pub(crate) const PROJ_CENTER_EASTING: u16 = 3090;
pub(crate) const PROJ_CENTER_NORTHING: u16 = 3091;

struct Key {
    id: u16,
    /// 0 when `value` is the key's value, otherwise the tag that holds it.
    location: u16,
    count: u16,
    value: u16,
}

/// The keys of one image.
pub(crate) struct GeoKeys {
    keys: Vec<Key>,
    doubles: Vec<f64>,
    ascii: Vec<u8>,
}

impl GeoKeys {
    /// Reads the key directory, or returns `None` when the image has none.
    ///
    /// Of each of the three tags it reads as far as the keys reach, whatever
    /// count the tag's entry names.
    pub(crate) fn read<R: Read + Seek>(tiff: &mut Tiff<R>) -> Result<Option<Self>, Error> {
        // The header is four values, and the last of them counts the keys.
        let Some(header) = tiff.shorts(GEO_KEY_DIRECTORY, 4)? else {
            return Ok(None);
        };
        if header.len() < 4 {
            return Err(Error::Malformed(
                "the GeoTIFF key directory has no header".to_string(),
            ));
        }
        if header[0] != 1 {
            return Err(Error::Unsupported(format!(
                "GeoTIFF key directory version {} is not read",
                header[0]
            )));
        }
        let count = usize::from(header[3]);
        let directory = tiff
            .shorts(GEO_KEY_DIRECTORY, 4 + 4 * u32::from(header[3]))?
            .unwrap_or_default();
        if directory.len() < 4 + count * 4 {
            return Err(Error::Malformed(
                "the GeoTIFF key directory is shorter than its key count".to_string(),
            ));
        }
        let keys: Vec<Key> = directory[4..4 + count * 4]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|k| Key {
                id: k[0],
                location: k[1],
                count: k[2],
                value: k[3],
            })
            .collect();
        // As far as `double` and `ascii` below look, at the most.
        let doubles = keys
            .iter()
            .filter(|k| k.location == GEO_DOUBLE_PARAMS && k.count != 0)
            .map(|k| u32::from(k.value) + 1)
            .max()
            .unwrap_or(0);
        let ascii = keys
            .iter()
            .filter(|k| k.location == GEO_ASCII_PARAMS)
            .map(|k| u32::from(k.value) + u32::from(k.count))
            .max()
            .unwrap_or(0);
        Ok(Some(GeoKeys {
            keys,
            doubles: tiff
                .doubles(GEO_DOUBLE_PARAMS, doubles)?
                .unwrap_or_default(),
            ascii: tiff.ascii(GEO_ASCII_PARAMS, ascii)?.unwrap_or_default(),
        }))
    }

    fn key(&self, id: u16) -> Option<&Key> {
        self.keys.iter().find(|k| k.id == id)
    }

    /// A key stored as a SHORT inside the directory.
    pub(crate) fn short(&self, id: u16) -> Option<u16> {
        let key = self.key(id)?;
        (key.location == 0).then_some(key.value)
    }

    /// A key stored in the DOUBLE array.
    pub(crate) fn double(&self, id: u16) -> Option<f64> {
        let key = self.key(id)?;
        if key.location != GEO_DOUBLE_PARAMS || key.count == 0 {
            return None;
        }
        self.doubles.get(usize::from(key.value)).copied()
    }

    /// A key stored in the ASCII string, without its closing `|`.
    pub(crate) fn ascii(&self, id: u16) -> Option<String> {
        let key = self.key(id)?;
        if key.location != GEO_ASCII_PARAMS {
            return None;
        }
        let start = usize::from(key.value);
        let text = self.ascii.get(start..start + usize::from(key.count))?;
        let text = text.strip_suffix(b"|").unwrap_or(text);
        Some(String::from_utf8_lossy(text).into_owned())
    }
}
