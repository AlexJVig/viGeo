//! PMTiles tile IDs.
//!
//! Written from the PMTiles version 3 specification: a tile's ID is its
//! position on a series of Hilbert curves, one per zoom, laid end to end
//! from zoom 0. So every zoom's tiles are one unbroken run of IDs, and tiles
//! with neighboring IDs are neighbors on the map.

use crate::{Error, MAX_ZOOM, TileCoord};

/// The ID of the first tile of a zoom: the number of tiles in all the zooms
/// before it, which is 1 + 4 + 16 + ... = (4^z - 1) / 3.
fn first_id(z: u8) -> u64 {
    ((1u64 << (2 * u32::from(z))) - 1) / 3
}

/// Turns a quadrant of the curve so that the curve stays connected. This is
/// the rotation step of the usual Hilbert curve conversion.
fn rotate(side: u64, x: &mut u64, y: &mut u64, rx: u64, ry: u64) {
    if ry == 0 {
        if rx == 1 {
            *x = side - 1 - *x;
            *y = side - 1 - *y;
        }
        std::mem::swap(x, y);
    }
}

/// The PMTiles ID of a tile.
pub fn tile_id(tile: TileCoord) -> u64 {
    let side = 1u64 << tile.z();
    let (mut x, mut y) = (u64::from(tile.x()), u64::from(tile.y()));
    let mut position = 0u64;
    let mut s = side / 2;
    while s > 0 {
        let rx = u64::from(x & s > 0);
        let ry = u64::from(y & s > 0);
        position += s * s * ((3 * rx) ^ ry);
        // The whole square is turned, not only the quadrant in hand.
        rotate(side, &mut x, &mut y, rx, ry);
        s /= 2;
    }
    first_id(tile.z()) + position
}

/// The tile with a PMTiles ID.
pub fn tile_from_id(id: u64) -> Result<TileCoord, Error> {
    // The zoom is the last one whose first ID is not beyond this ID.
    let Some(z) = (0..=MAX_ZOOM).rev().find(|z| first_id(*z) <= id) else {
        return Err(Error::InvalidId(id));
    };
    if id >= first_id(z + 1) {
        return Err(Error::InvalidId(id));
    }

    let side = 1u64 << z;
    let mut position = id - first_id(z);
    let (mut x, mut y) = (0u64, 0u64);
    let mut s = 1u64;
    while s < side {
        let rx = 1 & (position / 2);
        let ry = 1 & (position ^ rx);
        rotate(s, &mut x, &mut y, rx, ry);
        x += s * rx;
        y += s * ry;
        position /= 4;
        s *= 2;
    }
    TileCoord::new(z, x as u32, y as u32).map_err(|_| Error::InvalidId(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(z: u8, x: u32, y: u32) -> TileCoord {
        TileCoord::new(z, x, y).unwrap()
    }

    /// The table in the PMTiles version 3 specification, section "TileID".
    const SPECIFICATION: [(u8, u32, u32, u64); 7] = [
        (0, 0, 0, 0),
        (1, 0, 0, 1),
        (1, 0, 1, 2),
        (1, 1, 1, 3),
        (1, 1, 0, 4),
        (2, 0, 0, 5),
        (12, 3423, 1763, 19078479),
    ];

    #[test]
    fn ids_match_the_specifications_table() {
        for (z, x, y, id) in SPECIFICATION {
            assert_eq!(tile_id(tile(z, x, y)), id, "{z}/{x}/{y}");
            assert_eq!(tile_from_id(id), Ok(tile(z, x, y)), "{id}");
        }
    }

    #[test]
    fn every_tile_of_the_first_zooms_goes_there_and_back() {
        for z in 0..=6u8 {
            let side = 1u32 << z;
            let mut seen = vec![false; (side * side) as usize];
            for x in 0..side {
                for y in 0..side {
                    let id = tile_id(tile(z, x, y));
                    assert_eq!(tile_from_id(id), Ok(tile(z, x, y)));
                    // Each zoom's IDs are one unbroken run, each used once.
                    let position = (id - first_id(z)) as usize;
                    assert!(!seen[position], "{z}/{x}/{y} repeats ID {id}");
                    seen[position] = true;
                }
            }
            assert!(seen.iter().all(|used| *used));
        }
    }

    #[test]
    fn neighboring_ids_are_neighboring_tiles() {
        for z in 1..=6u8 {
            let count = 1u64 << (2 * u32::from(z));
            for position in 1..count {
                let a = tile_from_id(first_id(z) + position - 1).unwrap();
                let b = tile_from_id(first_id(z) + position).unwrap();
                let steps = a.x().abs_diff(b.x()) + a.y().abs_diff(b.y());
                assert_eq!(steps, 1, "IDs {position} and its predecessor at zoom {z}");
            }
        }
    }

    #[test]
    fn the_four_children_of_a_tile_have_four_ids_in_a_row() {
        // Position p of a zoom lies in the tile at position p / 4 of the
        // zoom before. So a zoom's tiles, taken in ID order, finish one
        // parent before they start the next, and the parents come in ID
        // order too.
        for z in 1..=7u8 {
            let count = 1u64 << (2 * u32::from(z));
            for position in 0..count {
                let child = tile_from_id(first_id(z) + position).unwrap();
                let parent = tile_from_id(first_id(z - 1) + position / 4).unwrap();
                assert_eq!(
                    child.parent(),
                    Some(parent),
                    "position {position} of zoom {z}"
                );
            }
        }
        // And at the chart's own zoom, for one tile of the Washington chart.
        let id = tile_id(tile(12, 1171, 1567));
        let position = id - first_id(12);
        assert_eq!(tile_id(tile(11, 585, 783)), first_id(11) + position / 4,);
    }

    #[test]
    fn the_corners_of_every_zoom_go_there_and_back() {
        for z in 0..=MAX_ZOOM {
            let last = (1u32 << z) - 1;
            for (x, y) in [(0, 0), (last, 0), (0, last), (last, last)] {
                let id = tile_id(tile(z, x, y));
                assert!(id >= first_id(z) && id < first_id(z + 1), "{z}/{x}/{y}");
                assert_eq!(tile_from_id(id), Ok(tile(z, x, y)));
            }
        }
    }

    #[test]
    fn zooms_follow_each_other_without_a_gap() {
        assert_eq!(first_id(0), 0);
        assert_eq!(first_id(1), 1);
        assert_eq!(first_id(2), 5);
        assert_eq!(first_id(3), 21);
        for z in 0..MAX_ZOOM {
            // The ID after a zoom's last tile is the next zoom's first tile.
            let last_of_zoom = tile_from_id(first_id(z + 1) - 1).unwrap();
            let first_of_next = tile_from_id(first_id(z + 1)).unwrap();
            assert_eq!(last_of_zoom.z(), z);
            assert_eq!(
                (first_of_next.z(), first_of_next.x(), first_of_next.y()),
                (z + 1, 0, 0)
            );
        }
    }

    #[test]
    fn ids_beyond_the_deepest_zoom_are_refused() {
        let beyond = first_id(MAX_ZOOM + 1);
        assert!(tile_from_id(beyond - 1).is_ok());
        assert_eq!(tile_from_id(beyond), Err(Error::InvalidId(beyond)));
        assert_eq!(tile_from_id(u64::MAX), Err(Error::InvalidId(u64::MAX)));
    }
}
