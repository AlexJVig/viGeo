//! The tiles of one tile size against the tiles of half that size.
//!
//! The program can be asked for tiles of 256 pixels, and writes tiles of
//! 512 by default. The two sets are meant to hold the same pixels, grouped
//! otherwise: a tile of 512 pixels at zoom z, column x and row y is the four
//! tiles of 256 pixels at zoom z + 1, columns 2x and 2x + 1, rows 2y and
//! 2y + 1, laid two by two. This is the check of that. A tile that is not in
//! a set is a tile with nothing in it. The set of the smaller tiles has one
//! zoom more at the fine end, and its lowest zoom has no larger tile to be
//! part of, so those tiles are left out and counted.
//!
//! Two test files use it, one on a chart made in the test and one on the
//! sample charts, so it has no tile reader of its own: it is given the
//! tiles' pixels as red, green, blue and alpha.

#![allow(dead_code)]

use std::collections::BTreeSet;

/// A tile's zoom, column and row.
pub type Address = (u8, u32, u32);

/// The four smaller tiles of a larger one, as how many tiles east and south
/// of the first they lie.
const QUARTERS: [(u32, u32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

/// What the check found.
#[derive(Debug, Default)]
pub struct Regrouping {
    /// The tiles of the larger size that were looked at: those the set has,
    /// and those that the smaller tiles say it should have.
    pub tiles: usize,
    /// How many of the smaller tiles went into them.
    pub small_tiles: usize,
    /// The larger tiles with at least one of their four smaller tiles
    /// missing, which counted as empty.
    pub partly_empty: usize,
    /// The smaller tiles of the lowest zoom or below it, which are no part
    /// of a larger tile.
    pub left_out: Vec<Address>,
    /// Larger tiles of which no smaller tile exists, and the larger tiles
    /// that the smaller ones say should exist and do not.
    pub only_large: Vec<Address>,
    pub only_small: Vec<Address>,
    /// The pixels compared, and the ones that differ in any of their four
    /// values. The tiles with such pixels are listed.
    pub pixels: u64,
    pub different: u64,
    pub tiles_that_differ: Vec<Address>,
}

impl Regrouping {
    /// Whether the two sets are one the other regrouped.
    pub fn holds(&self) -> bool {
        self.only_large.is_empty() && self.only_small.is_empty() && self.different == 0
    }
}

/// Holds the larger tiles, `size` pixels wide, against the smaller ones.
/// `large` and `small` are the addresses that each set has, and the two
/// readers give a tile's pixels, `size` or half of `size` wide.
///
/// With `east` above 0 the smaller set is held that many tiles too far east,
/// which it must not pass.
pub fn regroup(
    large: &BTreeSet<Address>,
    small: &BTreeSet<Address>,
    size: usize,
    east: u32,
    read_large: impl Fn(Address) -> Vec<u8>,
    read_small: impl Fn(Address) -> Vec<u8>,
) -> Regrouping {
    let half = size / 2;
    let mut found = Regrouping::default();
    let Some(lowest) = large.iter().map(|tile| tile.0).min() else {
        return found;
    };

    // The smaller tile that lies at a place once the smaller set is moved,
    // as the address it has in the set.
    let small_at = |z: u8, column: u32, row: u32| -> Option<Address> {
        let own = (z, column.checked_sub(east)?, row);
        small.contains(&own).then_some(own)
    };

    // Every larger tile that is there, or that a smaller tile is part of.
    let mut addresses = large.clone();
    for &(z, column, row) in small {
        if z <= lowest {
            found.left_out.push((z, column, row));
        } else {
            addresses.insert((z - 1, (column + east) / 2, row / 2));
        }
    }

    let empty = vec![0u8; size * size * 4];
    let empty_half = vec![0u8; half * half * 4];
    for &(z, x, y) in &addresses {
        found.tiles += 1;
        let slots = QUARTERS.map(|(dx, dy)| small_at(z + 1, 2 * x + dx, 2 * y + dy));
        let present = slots.iter().flatten().count();
        found.small_tiles += present;
        found.partly_empty += usize::from(present > 0 && present < 4);
        match (large.contains(&(z, x, y)), present > 0) {
            (true, false) => found.only_large.push((z, x, y)),
            (false, true) => found.only_small.push((z, x, y)),
            _ => {}
        }

        let pixels = if large.contains(&(z, x, y)) {
            read_large((z, x, y))
        } else {
            empty.clone()
        };
        let mut different_here = 0u64;
        for ((dx, dy), slot) in QUARTERS.into_iter().zip(slots) {
            let quarter = match slot {
                Some(own) => read_small(own),
                None => empty_half.clone(),
            };
            let (dx, dy) = (dx as usize, dy as usize);
            for row in 0..half {
                let from = ((dy * half + row) * size + dx * half) * 4;
                let ours = &pixels[from..from + half * 4];
                let theirs = &quarter[row * half * 4..][..half * 4];
                if ours != theirs {
                    different_here += ours
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(theirs.as_chunks::<4>().0)
                        .filter(|(ours, theirs)| ours != theirs)
                        .count() as u64;
                }
            }
        }
        found.pixels += (size * size) as u64;
        found.different += different_here;
        if different_here > 0 {
            found.tiles_that_differ.push((z, x, y));
        }
    }
    found
}
