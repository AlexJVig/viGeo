//! What this crate writes, read back by an independent PMTiles reader.
//!
//! The `pmtiles` crate is used here only, as a check. It is not a
//! dependency of the library.

use std::io::Cursor;
use std::path::PathBuf;

use pmtiles::PmTilesReader;
use vigeo_core::{Bounds, TileSink};
use vigeo_format_pmtiles::{Description, Error, PmTilesWriter, TileType};
use vigeo_tiles::{TileCoord, tile_id};

fn description() -> Description {
    Description {
        tile_type: TileType::Png,
        bounds: Bounds::new(-79.5, 36.0, -72.0, 40.25),
        metadata: vec![("name".to_string(), "A \"test\" set".to_string())],
    }
}

/// Bytes that differ from tile to tile, of a length that differs too.
fn tile_bytes(tile: TileCoord) -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15u64
        ^ (u64::from(tile.z()) << 50)
        ^ (u64::from(tile.x()) << 25)
        ^ u64::from(tile.y());
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let length = 1 + (next() % 700) as usize;
    (0..length).map(|_| next() as u8).collect()
}

/// Every tile of some zooms, in tile ID order.
fn all_tiles(zooms: std::ops::RangeInclusive<u8>) -> Vec<TileCoord> {
    let mut tiles = Vec::new();
    for z in zooms {
        for x in 0..1u32 << z {
            for y in 0..1u32 << z {
                tiles.push(TileCoord::new(z, x, y).unwrap());
            }
        }
    }
    tiles.sort_by_key(|tile| tile_id(*tile));
    tiles
}

fn write(tiles: &[TileCoord]) -> Vec<u8> {
    let mut writer = PmTilesWriter::new(Cursor::new(Vec::new()), description()).unwrap();
    for tile in tiles {
        writer.add_tile(*tile, &tile_bytes(*tile)).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// The file on disk, where the independent reader can open it.
fn saved(name: &str, file: &[u8]) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, file).unwrap();
    path
}

fn theirs(tile: TileCoord) -> pmtiles::TileCoord {
    pmtiles::TileCoord::new(tile.z(), tile.x(), tile.y()).unwrap()
}

/// A number from the header, read by hand.
fn header_number(file: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(file[at..at + 8].try_into().unwrap())
}

#[test]
fn an_independent_reader_reads_back_every_tile() {
    let tiles = all_tiles(0..=4);
    let file = write(&tiles);
    let reader = PmTilesReader::new_with_path(saved("small.pmtiles", &file)).unwrap();

    let header = reader.get_header();
    assert!(header.clustered());
    assert_eq!((header.min_zoom, header.max_zoom), (0, 4));
    assert_eq!(header.tile_type, pmtiles::TileType::Png);
    assert_eq!(header.tile_compression, pmtiles::Compression::None);
    assert_eq!(header.internal_compression(), pmtiles::Compression::Gzip);
    assert_eq!(
        reader.get_metadata().unwrap(),
        r#"{"name":"A \"test\" set"}"#
    );

    for tile in &tiles {
        let read = reader.get_tile(theirs(*tile)).unwrap();
        assert_eq!(read.as_deref(), Some(&tile_bytes(*tile)[..]), "{tile:?}");
    }
    // A tile that was never added is not there.
    let missing = pmtiles::TileCoord::new(5, 3, 3).unwrap();
    assert!(reader.get_tile(missing).unwrap().is_none());

    // 341 tiles, each with its own entry and its own bytes, and no leaves.
    assert_eq!(header_number(&file, 0x48), 341);
    assert_eq!(header_number(&file, 0x50), 341);
    assert_eq!(header_number(&file, 0x58), 341);
    assert_eq!(header_number(&file, 0x30), 0);
}

#[test]
fn a_block_of_tiles_with_gaps_around_it_reads_back() {
    // Like a chart: one zoom, a block of tiles, nothing around it.
    let mut tiles = Vec::new();
    for x in 1160..1180 {
        for y in 1555..1575 {
            tiles.push(TileCoord::new(12, x, y).unwrap());
        }
    }
    tiles.sort_by_key(|tile| tile_id(*tile));
    let file = write(&tiles);
    let reader = PmTilesReader::new_with_path(saved("block.pmtiles", &file)).unwrap();

    assert_eq!(
        (reader.get_header().min_zoom, reader.get_header().max_zoom),
        (12, 12)
    );
    for tile in &tiles {
        let read = reader.get_tile(theirs(*tile)).unwrap();
        assert_eq!(read.as_deref(), Some(&tile_bytes(*tile)[..]), "{tile:?}");
    }
    for (x, y) in [(1159, 1560), (1180, 1560), (1170, 1554), (1170, 1575)] {
        let outside = pmtiles::TileCoord::new(12, x, y).unwrap();
        assert!(reader.get_tile(outside).unwrap().is_none(), "{x} {y}");
    }
}

#[test]
fn many_tiles_go_into_leaf_directories_and_still_read_back() {
    let tiles = all_tiles(0..=7);
    let file = write(&tiles);

    // The root directory ends inside the first 16,384 bytes, there are leaf
    // directories, and the tile data begins at byte 16,384.
    assert_eq!(header_number(&file, 0x08), 127);
    assert!(127 + header_number(&file, 0x10) <= 16_384);
    assert!(header_number(&file, 0x30) > 0);
    assert_eq!(header_number(&file, 0x38), 16_384);
    assert_eq!(header_number(&file, 0x48), tiles.len() as u64);

    // The independent reader opens a leaf for every tile it is asked for,
    // which is slow, so it is asked for every thirteenth tile and the last.
    let reader = PmTilesReader::new_with_path(saved("leaves.pmtiles", &file)).unwrap();
    for tile in tiles.iter().step_by(13).chain(tiles.last()) {
        let read = reader.get_tile(theirs(*tile)).unwrap();
        assert_eq!(read.as_deref(), Some(&tile_bytes(*tile)[..]), "{tile:?}");
    }
}

#[test]
fn the_same_tiles_give_the_same_bytes() {
    let tiles = all_tiles(0..=5);
    assert_eq!(write(&tiles), write(&tiles));
}

#[test]
fn tiles_out_of_order_or_empty_are_refused() {
    let tile = |z, x, y| TileCoord::new(z, x, y).unwrap();
    let mut writer = PmTilesWriter::new(Cursor::new(Vec::new()), description()).unwrap();
    writer.add_tile(tile(1, 0, 1), b"second").unwrap();

    // ID 1 comes before ID 2, and ID 2 was just written.
    assert!(matches!(
        writer.add_tile(tile(1, 0, 0), b"first"),
        Err(Error::OutOfOrder { z: 1, x: 0, y: 0 })
    ));
    assert!(matches!(
        writer.add_tile(tile(1, 0, 1), b"again"),
        Err(Error::OutOfOrder { z: 1, x: 0, y: 1 })
    ));
    assert!(matches!(
        writer.add_tile(tile(1, 1, 1), b""),
        Err(Error::EmptyTile { z: 1, x: 1, y: 1 })
    ));
    // Through the sink interface an address that does not exist is refused.
    assert!(matches!(
        writer.put_tile(1, 2, 0, b"nowhere"),
        Err(Error::InvalidTile(_))
    ));
    // A refused tile leaves the file as it was.
    writer.add_tile(tile(1, 1, 1), b"third").unwrap();
    let file = writer.finish().unwrap().into_inner();
    assert_eq!(header_number(&file, 0x48), 2);
    assert_eq!(header_number(&file, 0x40), "secondthird".len() as u64);
}

#[test]
fn a_file_needs_a_tile_and_bounds_that_make_sense() {
    let empty = PmTilesWriter::new(Cursor::new(Vec::new()), description()).unwrap();
    assert!(matches!(empty.finish(), Err(Error::NoTiles)));

    for bounds in [
        Bounds::new(-79.5, 40.25, -72.0, 36.0),
        Bounds::new(-190.0, 36.0, -72.0, 40.25),
        Bounds::new(-79.5, 36.0, -72.0, 91.0),
        Bounds::new(f64::NAN, 36.0, -72.0, 40.25),
        // A box that crosses the 180 degree meridian must stay on the globe.
        Bounds::new(177.0, 51.0, -181.0, 54.0),
        Bounds::new(181.0, 51.0, -172.0, 54.0),
        Bounds::new(177.0, 54.0, -172.0, 51.0),
        Bounds::new(177.0, 51.0, f64::NAN, 54.0),
    ] {
        let description = Description {
            bounds,
            ..description()
        };
        assert!(matches!(
            PmTilesWriter::new(Cursor::new(Vec::new()), description),
            Err(Error::InvalidBounds)
        ));
    }
}

/// The header's longitudes and latitudes as the independent reader gives
/// them, and as stored: whole numbers of ten millionths of a degree.
fn header_box(name: &str, file: &[u8]) -> ([f64; 4], [i32; 5]) {
    let reader = PmTilesReader::new_with_path(saved(name, file)).unwrap();
    let header = reader.get_header();
    let stored = |at: usize| i32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    (
        [
            header.min_longitude,
            header.min_latitude,
            header.max_longitude,
            header.max_latitude,
        ],
        // The minimum and maximum positions and the center's longitude.
        [
            stored(0x66),
            stored(0x6a),
            stored(0x6e),
            stored(0x72),
            stored(0x77),
        ],
    )
}

#[test]
fn a_box_that_crosses_the_meridian_is_written_with_the_whole_width() {
    // The Western Aleutian Islands run from 177 east to 172 west.
    let crossing = Description {
        bounds: Bounds::new(177.5, 51.0, -172.25, 54.5),
        ..description()
    };
    let mut writer = PmTilesWriter::new(Cursor::new(Vec::new()), crossing).unwrap();
    writer
        .add_tile(TileCoord::new(0, 0, 0).unwrap(), b"only")
        .unwrap();
    let file = writer.finish().unwrap().into_inner();
    let (read, stored) = header_box("crossing.pmtiles", &file);
    assert_eq!(read, [-180.0, 51.0, 180.0, 54.5]);
    // The middle is (177.5 + (360 - 172.25)) / 2 = 182.625 east, which is
    // 177.375 west. The latitudes are as they are for any box.
    assert_eq!(
        stored[..4],
        [-1_800_000_000, 510_000_000, 1_800_000_000, 545_000_000]
    );
    assert_eq!(stored[4], -1_773_750_000);
}

#[test]
fn a_box_in_order_is_written_as_it_always_was() {
    let mut writer = PmTilesWriter::new(Cursor::new(Vec::new()), description()).unwrap();
    writer
        .add_tile(TileCoord::new(0, 0, 0).unwrap(), b"only")
        .unwrap();
    let file = writer.finish().unwrap().into_inner();
    let (read, stored) = header_box("in-order.pmtiles", &file);
    assert_eq!(read, [-79.5, 36.0, -72.0, 40.25]);
    assert_eq!(
        stored[..4],
        [-795_000_000, 360_000_000, -720_000_000, 402_500_000]
    );
    assert_eq!(stored[4], -757_500_000);
}
