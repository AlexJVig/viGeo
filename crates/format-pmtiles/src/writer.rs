//! The PMTiles writer.

use std::fmt::Write as _;
use std::io::{Seek, SeekFrom, Write};

use vigeo_core::{Bounds, TileSink};
use vigeo_tiles::{TileCoord, tile_id};

use crate::Error;
use crate::directory::{Entry, build};
use crate::gzip::gzip;
use crate::header::{COMPRESSION_GZIP, COMPRESSION_NONE, HEADER_LENGTH, Header};

/// The start of the file is kept for the header and the root directory. The
/// specification wants both inside the first 16,384 bytes. The tile data
/// begins right after.
const RESERVED: u64 = 16_384;

/// The kind of image the tiles are. The writer stores tiles as they are
/// given and marks them as not compressed any further, which is right for
/// these image formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TileType {
    Png,
    Jpeg,
    Webp,
    Avif,
}

impl TileType {
    /// The specification's number for the type.
    fn code(self) -> u8 {
        match self {
            TileType::Png => 2,
            TileType::Jpeg => 3,
            TileType::Webp => 4,
            TileType::Avif => 5,
        }
    }
}

/// What a PMTiles file says about itself, apart from its tiles.
#[derive(Clone, Debug, PartialEq)]
pub struct Description {
    pub tile_type: TileType,
    /// The box the tiles cover, in degrees: `min_x` is the western longitude
    /// and `max_x` the eastern, `min_y` the southern latitude and `max_y`
    /// the northern. A viewer opens on the middle of it.
    pub bounds: Bounds,
    /// Entries for the file's metadata, each a key and a text, written in
    /// this order. The specification names the keys `name`, `description`,
    /// `attribution`, `type` and `version`. The list may be empty.
    pub metadata: Vec<(String, String)>,
}

/// Writes one PMTiles version 3 file.
///
/// Tiles are added in tile ID order, each one once, and go straight to the
/// output. Only a small record of each tile is kept in memory, so memory
/// does not grow with the tiles' bytes. The same tiles and description
/// always give the same file.
///
/// The file is laid out so that it can be written in one pass: the header
/// and the root directory in the first 16,384 bytes, then the tile data,
/// then any leaf directories and the metadata. The header and the root are
/// filled in last, which is why the output must be able to seek. Until
/// [`finish`](PmTilesWriter::finish) has run, the file's start is empty and
/// no reader takes it for a PMTiles file.
pub struct PmTilesWriter<W: Write + Seek> {
    out: W,
    description: Description,
    entries: Vec<Entry>,
    tile_data_length: u64,
    /// The lowest and highest zoom among the tiles so far.
    zooms: Option<(u8, u8)>,
}

impl<W: Write + Seek> PmTilesWriter<W> {
    /// Starts a file at the beginning of `out`.
    pub fn new(mut out: W, description: Description) -> Result<Self, Error> {
        let b = description.bounds;
        let in_order = b.min_x <= b.max_x && b.min_y <= b.max_y;
        let on_the_globe =
            b.min_x >= -180.0 && b.max_x <= 180.0 && b.min_y >= -90.0 && b.max_y <= 90.0;
        // A bound that is not a number fails both comparisons.
        if !(in_order && on_the_globe) {
            return Err(Error::InvalidBounds);
        }
        out.seek(SeekFrom::Start(0))?;
        out.write_all(&[0u8; RESERVED as usize])?;
        Ok(PmTilesWriter {
            out,
            description,
            entries: Vec::new(),
            tile_data_length: 0,
            zooms: None,
        })
    }

    /// Adds one tile's encoded bytes.
    ///
    /// The tile's ID must be above the ID of the tile before it. See
    /// [`vigeo_tiles::tile_id`].
    pub fn add_tile(&mut self, tile: TileCoord, data: &[u8]) -> Result<(), Error> {
        let (z, x, y) = (tile.z(), tile.x(), tile.y());
        let id = tile_id(tile);
        if self.entries.last().is_some_and(|last| id <= last.tile_id) {
            return Err(Error::OutOfOrder { z, x, y });
        }
        if data.is_empty() {
            return Err(Error::EmptyTile { z, x, y });
        }
        let length = u32::try_from(data.len()).map_err(|_| Error::TileTooLarge { z, x, y })?;

        self.out.write_all(data)?;
        self.entries.push(Entry {
            tile_id: id,
            offset: self.tile_data_length,
            length,
            run_length: 1,
        });
        self.tile_data_length += u64::from(length);
        self.zooms = Some(match self.zooms {
            None => (z, z),
            Some((lowest, highest)) => (lowest.min(z), highest.max(z)),
        });
        Ok(())
    }

    /// Completes the file and gives the output back.
    pub fn finish(mut self) -> Result<W, Error> {
        let (min_zoom, max_zoom) = self.zooms.ok_or(Error::NoTiles)?;
        let directories = build(&self.entries);
        let metadata = gzip(metadata_json(&self.description.metadata).as_bytes());

        // The output stands at the end of the tile data.
        let leaves_offset = RESERVED + self.tile_data_length;
        self.out.write_all(&directories.leaves)?;
        let metadata_offset = leaves_offset + directories.leaves.len() as u64;
        self.out.write_all(&metadata)?;

        let b = self.description.bounds;
        let tiles = self.entries.len() as u64;
        let header = Header {
            root_offset: HEADER_LENGTH as u64,
            root_length: directories.root.len() as u64,
            metadata_offset,
            metadata_length: metadata.len() as u64,
            leaves_offset,
            leaves_length: directories.leaves.len() as u64,
            tile_data_offset: RESERVED,
            tile_data_length: self.tile_data_length,
            // Every tile has its own entry and its own bytes.
            addressed_tiles: tiles,
            tile_entries: tiles,
            tile_contents: tiles,
            clustered: true,
            internal_compression: COMPRESSION_GZIP,
            tile_compression: COMPRESSION_NONE,
            tile_type: self.description.tile_type.code(),
            min_zoom,
            max_zoom,
            min_position: (e7(b.min_x), e7(b.min_y)),
            max_position: (e7(b.max_x), e7(b.max_y)),
            center_zoom: min_zoom,
            center_position: (e7((b.min_x + b.max_x) / 2.0), e7((b.min_y + b.max_y) / 2.0)),
        };
        self.out.seek(SeekFrom::Start(0))?;
        self.out.write_all(&header.to_bytes())?;
        self.out.write_all(&directories.root)?;
        self.out.flush()?;
        Ok(self.out)
    }
}

impl<W: Write + Seek> TileSink for PmTilesWriter<W> {
    type Error = Error;

    fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> Result<(), Error> {
        let tile = TileCoord::new(z, x, y).map_err(Error::InvalidTile)?;
        self.add_tile(tile, data)
    }

    fn finish(self) -> Result<(), Error> {
        PmTilesWriter::finish(self).map(|_| ())
    }
}

/// Degrees as the header stores them: times ten million, as a whole number.
fn e7(degrees: f64) -> i32 {
    (degrees * 1e7).round() as i32
}

/// The metadata as a JSON object whose values are all texts.
fn metadata_json(entries: &[(String, String)]) -> String {
    let mut json = String::from("{");
    for (index, (key, text)) in entries.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json_text(&mut json, key);
        json.push(':');
        json_text(&mut json, text);
    }
    json.push('}');
    json
}

/// A text in JSON's quotes, with the characters JSON does not take as they
/// are written in its escaped forms.
fn json_text(json: &mut String, text: &str) {
    json.push('"');
    for character in text.chars() {
        match character {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            control if (control as u32) < 0x20 => {
                write!(json, "\\u{:04x}", control as u32).expect("writing to a String");
            }
            other => json.push(other),
        }
    }
    json.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_is_a_json_object_of_texts() {
        assert_eq!(metadata_json(&[]), "{}");
        let entries = [
            ("name".to_string(), "Washington SEC".to_string()),
            (
                "description".to_string(),
                "a \"chart\"\n50\\50 é".to_string(),
            ),
        ];
        assert_eq!(
            metadata_json(&entries),
            r#"{"name":"Washington SEC","description":"a \"chart\"\u000a50\\50 é"}"#
        );
    }

    #[test]
    fn degrees_are_stored_times_ten_million() {
        assert_eq!(e7(-77.0369), -770_369_000);
        assert_eq!(e7(38.9072), 389_072_000);
        assert_eq!(e7(180.0), 1_800_000_000);
        assert_eq!(e7(-0.000_000_06), -1);
    }
}
