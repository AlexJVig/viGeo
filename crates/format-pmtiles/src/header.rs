//! The header: the first 127 bytes of a PMTiles file.
//!
//! Written from the PMTiles version 3 specification, chapter 3.

/// The header's length in bytes.
pub(crate) const HEADER_LENGTH: usize = 127;

/// The specification's number for "not compressed".
pub(crate) const COMPRESSION_NONE: u8 = 1;

/// The specification's number for gzip.
pub(crate) const COMPRESSION_GZIP: u8 = 2;

/// Everything the header records. Offsets count from the start of the file.
pub(crate) struct Header {
    pub root_offset: u64,
    pub root_length: u64,
    pub metadata_offset: u64,
    pub metadata_length: u64,
    pub leaves_offset: u64,
    pub leaves_length: u64,
    pub tile_data_offset: u64,
    pub tile_data_length: u64,
    /// The number of tiles that can be asked for.
    pub addressed_tiles: u64,
    /// The number of directory entries that are tiles.
    pub tile_entries: u64,
    /// The number of separate pieces in the tile data.
    pub tile_contents: u64,
    /// Whether the tile data is in tile ID order.
    pub clustered: bool,
    pub internal_compression: u8,
    pub tile_compression: u8,
    pub tile_type: u8,
    pub min_zoom: u8,
    pub max_zoom: u8,
    /// Longitude and latitude, in degrees times ten million.
    pub min_position: (i32, i32),
    pub max_position: (i32, i32),
    pub center_zoom: u8,
    pub center_position: (i32, i32),
}

impl Header {
    /// The header as it is stored. Every number is little-endian.
    pub(crate) fn to_bytes(&self) -> [u8; HEADER_LENGTH] {
        let mut bytes = Vec::with_capacity(HEADER_LENGTH);
        bytes.extend_from_slice(b"PMTiles");
        bytes.push(3);
        for number in [
            self.root_offset,
            self.root_length,
            self.metadata_offset,
            self.metadata_length,
            self.leaves_offset,
            self.leaves_length,
            self.tile_data_offset,
            self.tile_data_length,
            self.addressed_tiles,
            self.tile_entries,
            self.tile_contents,
        ] {
            bytes.extend_from_slice(&number.to_le_bytes());
        }
        bytes.extend_from_slice(&[
            u8::from(self.clustered),
            self.internal_compression,
            self.tile_compression,
            self.tile_type,
            self.min_zoom,
            self.max_zoom,
        ]);
        for (longitude, latitude) in [self.min_position, self.max_position] {
            bytes.extend_from_slice(&longitude.to_le_bytes());
            bytes.extend_from_slice(&latitude.to_le_bytes());
        }
        bytes.push(self.center_zoom);
        bytes.extend_from_slice(&self.center_position.0.to_le_bytes());
        bytes.extend_from_slice(&self.center_position.1.to_le_bytes());
        bytes
            .try_into()
            .expect("the header's fields add up to 127 bytes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_is_at_the_place_the_specification_gives() {
        let header = Header {
            root_offset: 127,
            root_length: 0x0102,
            metadata_offset: 0x0304,
            metadata_length: 0x0506,
            leaves_offset: 0x0708,
            leaves_length: 0x090a,
            tile_data_offset: 16_384,
            tile_data_length: 0x0b0c_0d0e_0f10,
            addressed_tiles: 11,
            tile_entries: 12,
            tile_contents: 13,
            clustered: true,
            internal_compression: COMPRESSION_GZIP,
            tile_compression: COMPRESSION_NONE,
            tile_type: 2,
            min_zoom: 4,
            max_zoom: 12,
            min_position: (-795_000_000, 360_000_000),
            max_position: (-720_000_000, 402_500_000),
            center_zoom: 4,
            center_position: (-757_500_000, 381_250_000),
        };
        let bytes = header.to_bytes();
        let number = |at: usize| u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
        let degrees = |at: usize| i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());

        assert_eq!(&bytes[0x00..0x07], b"PMTiles");
        assert_eq!(bytes[0x07], 3);
        assert_eq!(number(0x08), 127);
        assert_eq!(number(0x10), 0x0102);
        assert_eq!(number(0x18), 0x0304);
        assert_eq!(number(0x20), 0x0506);
        assert_eq!(number(0x28), 0x0708);
        assert_eq!(number(0x30), 0x090a);
        assert_eq!(number(0x38), 16_384);
        assert_eq!(number(0x40), 0x0b0c_0d0e_0f10);
        assert_eq!(number(0x48), 11);
        assert_eq!(number(0x50), 12);
        assert_eq!(number(0x58), 13);
        assert_eq!(bytes[0x60..0x66], [1, 2, 1, 2, 4, 12]);
        assert_eq!(degrees(0x66), -795_000_000);
        assert_eq!(degrees(0x6a), 360_000_000);
        assert_eq!(degrees(0x6e), -720_000_000);
        assert_eq!(degrees(0x72), 402_500_000);
        assert_eq!(bytes[0x76], 4);
        assert_eq!(degrees(0x77), -757_500_000);
        assert_eq!(degrees(0x7b), 381_250_000);
        assert_eq!(bytes.len(), 0x7f);
    }
}
