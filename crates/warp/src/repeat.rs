//! A raster enlarged by repeating its pixels.
//!
//! The web map's zooms nest: a tile of one zoom covers two by two tiles of
//! the next, and each of its pixels covers two by two of theirs. So a tile
//! can be brought to a zoom further in with no resampling: each of its pixels
//! is repeated. Rasters whose full detail is at different zooms are merged
//! this way. Halving the enlarged pixels with
//! [`average_half_rgba8`](crate::average_half_rgba8) gives the pixels back,
//! as long as see-through pixels have no color.

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// Writes the part of a tile that lies under one of the tiles `zooms` zooms
/// further in, with each of its pixels repeated, 2 by 2 for each zoom.
///
/// `source` is the tile and `target` the tile further in, both `side` by
/// `side` pixels of 8-bit red, green, blue and alpha. `column` and `row` say
/// which of the tiles under `source` the target is, counted from the
/// north-west one, from 0 to 2^`zooms` - 1. The pixel (i, j) of the target is
/// the pixel ((`column` * `side` + i) / 2^`zooms`, (`row` * `side` + j) /
/// 2^`zooms`) of the source, rounded down. That holds for any `side`, also
/// one that 2^`zooms` does not divide.
///
/// Says how many pixels of the target have an alpha that is not zero.
///
/// # Panics
///
/// If the buffers do not hold `side` by `side` pixels, if `zooms` is above
/// 30, or if `column` or `row` is not one of a tile under the source.
pub fn repeat_rgba8(
    source: &[u8],
    side: usize,
    zooms: u8,
    (column, row): (u32, u32),
    target: &mut [u8],
) -> u64 {
    assert_eq!(
        source.len(),
        side * side * BPP,
        "the source buffer does not hold {side} by {side} pixels"
    );
    assert_eq!(
        target.len(),
        side * side * BPP,
        "the target buffer does not hold {side} by {side} pixels"
    );
    assert!(
        zooms <= 30 && column >> zooms == 0 && row >> zooms == 0,
        "there is no tile {column},{row} {zooms} zooms under a tile"
    );
    if target.is_empty() {
        return 0;
    }

    // In 64 bits, because a tile far under the source can be far from its
    // north-west corner.
    let from = |tile: u32, pixel: usize| {
        ((u64::from(tile) * side as u64 + pixel as u64) >> zooms) as usize
    };
    let mut shown = 0;
    for (line, out_row) in target.chunks_exact_mut(side * BPP).enumerate() {
        let in_row = &source[from(row, line) * side * BPP..][..side * BPP];
        let in_row = in_row.as_chunks::<BPP>().0;
        for (pixel, out) in out_row.as_chunks_mut::<BPP>().0.iter_mut().enumerate() {
            *out = in_row[from(column, pixel)];
            if out[3] != 0 {
                shown += 1;
            }
        }
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::repeat_rgba8;
    use crate::average_half_rgba8;

    /// A tile whose pixel at (x, y) has colors of its own.
    fn tile(side: usize) -> Vec<u8> {
        (0..side * side)
            .flat_map(|at| {
                let (x, y) = (at % side, at / side);
                [x as u8 + 1, y as u8 + 1, (7 * x + y) as u8, 255]
            })
            .collect()
    }

    /// The pixel at (x, y) of a tile.
    fn pixel(tile: &[u8], side: usize, x: usize, y: usize) -> [u8; 4] {
        tile[(y * side + x) * 4..][..4].try_into().unwrap()
    }

    /// The part of `source` under the tile at `place`, `zooms` further in.
    fn part(source: &[u8], side: usize, zooms: u8, place: (u32, u32)) -> (Vec<u8>, u64) {
        let mut target = vec![99u8; side * side * 4];
        let shown = repeat_rgba8(source, side, zooms, place, &mut target);
        (target, shown)
    }

    #[test]
    fn each_pixel_is_repeated_two_by_two_and_four_by_four() {
        // A tile of 4 by 4 pixels. One zoom in, a tile under it shows two by
        // two of its pixels, each twice as wide and high.
        let source = tile(4);
        for (column, row) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (target, shown) = part(&source, 4, 1, (column, row));
            assert_eq!(shown, 16);
            for y in 0..4 {
                for x in 0..4 {
                    let from = (2 * column as usize + x / 2, 2 * row as usize + y / 2);
                    assert_eq!(
                        pixel(&target, 4, x, y),
                        pixel(&source, 4, from.0, from.1),
                        "tile {column},{row} pixel {x},{y}"
                    );
                }
            }
        }
        // Two zooms in, a tile under it is one of its pixels, 4 by 4.
        for row in 0..4 {
            for column in 0..4 {
                let (target, _) = part(&source, 4, 2, (column, row));
                let expected = pixel(&source, 4, column as usize, row as usize);
                assert_eq!(target, expected.repeat(16), "{column},{row}");
            }
        }
    }

    #[test]
    fn no_zoom_in_is_the_tile_itself() {
        let source = tile(3);
        assert_eq!(part(&source, 3, 0, (0, 0)), (source.clone(), 9));
    }

    #[test]
    fn a_tile_that_the_repeating_does_not_divide_is_repeated_all_the_same() {
        // 3 pixels a side, one zoom in: the second tile starts in the middle
        // of the source's pixel 1. The source's pixels along an axis, as the
        // two tiles see them: 0 0 1 and 1 2 2.
        let source = tile(3);
        let along = [[0, 0, 1], [1, 2, 2]];
        for (column, row) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (target, _) = part(&source, 3, 1, (column, row));
            for y in 0..3 {
                for x in 0..3 {
                    let from = (along[column as usize][x], along[row as usize][y]);
                    assert_eq!(
                        pixel(&target, 3, x, y),
                        pixel(&source, 3, from.0, from.1),
                        "tile {column},{row} pixel {x},{y}"
                    );
                }
            }
        }
        // Two zooms in, a tile under it is 3 of the 12 pixels along an axis.
        let along = [[0, 0, 0], [0, 1, 1], [1, 1, 2], [2, 2, 2]];
        for (column, row) in [(0, 0), (1, 2), (3, 3), (2, 0)] {
            let (target, _) = part(&source, 3, 2, (column, row));
            for y in 0..3 {
                for x in 0..3 {
                    let from = (along[column as usize][x], along[row as usize][y]);
                    assert_eq!(
                        pixel(&target, 3, x, y),
                        pixel(&source, 3, from.0, from.1),
                        "tile {column},{row} pixel {x},{y}"
                    );
                }
            }
        }
    }

    #[test]
    fn halving_the_tiles_of_one_zoom_in_gives_the_tile_back() {
        // With see-through pixels, which have no color, among the others. The
        // pixels along the middle lines are see-through, and some alphas are
        // partial.
        for side in [2usize, 3, 4, 5, 8] {
            let mut source = tile(side);
            for (at, pixel) in source.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                if at % 3 == 1 {
                    *pixel = [0, 0, 0, 0];
                } else if at % 3 == 2 {
                    pixel[3] = 130;
                }
            }
            // The four tiles under the source, side by side and one above
            // the other, as a zoom is made from the one further in.
            let mut mosaic = vec![0u8; 4 * side * side * 4];
            for (column, row) in [(0u32, 0u32), (1, 0), (0, 1), (1, 1)] {
                let (under, _) = part(&source, side, 1, (column, row));
                for y in 0..side {
                    let to = ((row as usize * side + y) * 2 * side + column as usize * side) * 4;
                    mosaic[to..to + side * 4]
                        .copy_from_slice(&under[y * side * 4..(y + 1) * side * 4]);
                }
            }
            let mut halved = vec![0u8; side * side * 4];
            average_half_rgba8(&mosaic, side, side, &mut halved);
            assert_eq!(halved, source, "side {side}");
        }
    }

    #[test]
    fn what_is_shown_is_counted() {
        // A tile whose north-west pixel is the only one there.
        let mut source = vec![0u8; 4 * 4 * 4];
        source[..4].copy_from_slice(&[9, 8, 7, 1]);
        assert_eq!(part(&source, 4, 1, (0, 0)).1, 4);
        assert_eq!(part(&source, 4, 1, (1, 0)).1, 0);
        assert_eq!(part(&source, 4, 1, (0, 1)).1, 0);
        assert_eq!(part(&source, 4, 2, (0, 0)).1, 16);
        assert_eq!(part(&source, 4, 2, (1, 0)).1, 0);
    }

    #[test]
    fn a_tile_of_nothing_is_fine() {
        assert_eq!(repeat_rgba8(&[], 0, 3, (7, 0), &mut []), 0);
    }

    #[test]
    #[should_panic(expected = "the source buffer")]
    fn a_source_of_another_size_is_refused() {
        repeat_rgba8(&[0; 12], 2, 1, (0, 0), &mut [0; 16]);
    }

    #[test]
    #[should_panic(expected = "the target buffer")]
    fn a_target_of_another_size_is_refused() {
        repeat_rgba8(&[0; 16], 2, 1, (0, 0), &mut [0; 12]);
    }

    #[test]
    #[should_panic(expected = "there is no tile")]
    fn a_tile_that_is_not_under_the_source_is_refused() {
        repeat_rgba8(&[0; 16], 2, 1, (2, 0), &mut [0; 16]);
    }
}
