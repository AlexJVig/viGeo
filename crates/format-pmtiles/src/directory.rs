//! Directories: the lists that say where each tile's bytes are.
//!
//! Written from the PMTiles version 3 specification, chapter 4 and its
//! appendix A.1.

use crate::gzip::gzip;

/// The most bytes the root directory may have once compressed: the first
/// 16,384 bytes of the file, less the 127 bytes of the header.
pub(crate) const ROOT_LIMIT: usize = 16_384 - 127;

/// The number of tiles in a leaf directory on the first try.
const LEAF_SIZE: usize = 4096;

/// One line of a directory.
///
/// With a run length above zero it says where a tile is in the tile data.
/// With a run length of zero it says where a leaf directory is in the leaf
/// directories, and `tile_id` is the leaf's first tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub tile_id: u64,
    pub offset: u64,
    pub length: u32,
    pub run_length: u32,
}

/// A number in the variable-width form that the directories use: seven bits
/// to a byte, lowest first, with the top bit set on every byte but the last.
pub(crate) fn write_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let low = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// One directory, not yet compressed: the number of entries, then all the
/// tile IDs, all the run lengths, all the lengths and all the offsets.
pub(crate) fn encode(entries: &[Entry]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + entries.len() * 6);
    write_varint(&mut out, entries.len() as u64);

    // Each ID is written as its distance from the one before.
    let mut last_id = 0;
    for entry in entries {
        write_varint(&mut out, entry.tile_id - last_id);
        last_id = entry.tile_id;
    }
    for entry in entries {
        write_varint(&mut out, u64::from(entry.run_length));
    }
    for entry in entries {
        write_varint(&mut out, u64::from(entry.length));
    }
    // An offset that follows straight on from the entry before is written
    // as zero. Any other is written as itself plus one.
    let mut next = None;
    for entry in entries {
        if next == Some(entry.offset) {
            write_varint(&mut out, 0);
        } else {
            write_varint(&mut out, entry.offset + 1);
        }
        next = Some(entry.offset + u64::from(entry.length));
    }
    out
}

/// The compressed directories of a file.
pub(crate) struct Directories {
    /// The root directory. It fits in [`ROOT_LIMIT`].
    pub root: Vec<u8>,
    /// The leaf directories, one after another. Empty when the root holds
    /// every tile itself.
    pub leaves: Vec<u8>,
}

/// Builds the directories for the tile entries of a file, which are in tile
/// ID order.
///
/// When all entries fit in the root, there are no leaves. Otherwise the
/// entries are cut into leaves of equal size and the root lists the leaves.
/// If that root is still too large the leaves are made a fifth longer, as
/// often as it takes. One leaf for everything always fits.
pub(crate) fn build(entries: &[Entry]) -> Directories {
    let root = gzip(&encode(entries));
    if root.len() <= ROOT_LIMIT {
        return Directories {
            root,
            leaves: Vec::new(),
        };
    }

    let mut leaf_size = LEAF_SIZE;
    loop {
        let mut leaves = Vec::new();
        let mut root_entries = Vec::new();
        for chunk in entries.chunks(leaf_size) {
            let leaf = gzip(&encode(chunk));
            root_entries.push(Entry {
                tile_id: chunk[0].tile_id,
                offset: leaves.len() as u64,
                length: leaf.len() as u32,
                run_length: 0,
            });
            leaves.extend_from_slice(&leaf);
        }
        let root = gzip(&encode(&root_entries));
        if root.len() <= ROOT_LIMIT {
            return Directories { root, leaves };
        }
        leaf_size += leaf_size / 5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        write_varint(&mut out, value);
        out
    }

    #[test]
    fn numbers_take_seven_bits_to_a_byte() {
        assert_eq!(varint(0), [0x00]);
        assert_eq!(varint(1), [0x01]);
        assert_eq!(varint(127), [0x7f]);
        assert_eq!(varint(128), [0x80, 0x01]);
        assert_eq!(varint(300), [0xac, 0x02]);
        assert_eq!(varint(16_384), [0x80, 0x80, 0x01]);
        assert_eq!(
            varint(u64::MAX),
            [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01]
        );
    }

    #[test]
    fn a_directory_is_encoded_as_the_specification_says() {
        // Worked by hand from the specification. The second tile follows
        // straight on from the first and the third does not.
        let entries = [
            Entry {
                tile_id: 5,
                offset: 0,
                length: 42,
                run_length: 1,
            },
            Entry {
                tile_id: 6,
                offset: 42,
                length: 10,
                run_length: 1,
            },
            Entry {
                tile_id: 42,
                offset: 100,
                length: 300,
                run_length: 2,
            },
        ];
        assert_eq!(
            encode(&entries),
            [
                3, // three entries
                5, 1, 36, // the IDs, each as the distance from the last
                1, 1, 2, // the run lengths
                42, 10, 0xac, 0x02, // the lengths
                1, 0, 101, // the offsets
            ]
        );
    }

    #[test]
    fn a_few_tiles_need_no_leaves() {
        let entries: Vec<Entry> = (0..100)
            .map(|n| Entry {
                tile_id: n,
                offset: n * 1000,
                length: 1000,
                run_length: 1,
            })
            .collect();
        let directories = build(&entries);
        assert!(directories.leaves.is_empty());
        assert!(directories.root.len() <= ROOT_LIMIT);
    }

    #[test]
    fn many_tiles_go_into_leaves_and_the_root_still_fits() {
        // Lengths that do not compress, so the directory stays large.
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut offset = 0;
        let entries: Vec<Entry> = (0..200_000)
            .map(|n| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let length = 1 + (state % 60_000) as u32;
                let entry = Entry {
                    tile_id: n,
                    offset,
                    length,
                    run_length: 1,
                };
                offset += u64::from(length);
                entry
            })
            .collect();
        assert!(gzip(&encode(&entries)).len() > ROOT_LIMIT);
        let directories = build(&entries);
        assert!(!directories.leaves.is_empty());
        assert!(directories.root.len() <= ROOT_LIMIT);
    }
}
