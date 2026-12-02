//! One raster laid over another.
//!
//! Where two rasters overlap, each pixel comes from one of them, with no
//! mixing: the upper raster's where it has one, and otherwise the lower
//! raster's. GDAL merges rasters the same way. In `gdal raster mosaic`,
//! `gdalbuildvrt` and `gdalwarp` the raster named later lies on top, and
//! the one under it shows where the upper one is transparent.

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// Lays `top` over `bottom`, both of 8-bit red, green, blue and alpha
/// pixels and of one size.
///
/// A pixel of `top` whose alpha is not zero takes the place of the pixel
/// under it, alpha and all. Says how many pixels were taken from `top`.
///
/// # Panics
///
/// If the buffers differ in size, or do not hold whole pixels.
pub fn lay_over_rgba8(top: &[u8], bottom: &mut [u8]) -> u64 {
    assert_eq!(
        top.len(),
        bottom.len(),
        "the two buffers do not hold the same number of pixels"
    );
    assert!(
        top.len().is_multiple_of(BPP),
        "the buffers do not hold whole pixels"
    );
    let mut taken = 0;
    for (upper, lower) in top
        .as_chunks::<BPP>()
        .0
        .iter()
        .zip(bottom.as_chunks_mut::<BPP>().0)
    {
        if upper[3] != 0 {
            *lower = *upper;
            taken += 1;
        }
    }
    taken
}

#[cfg(test)]
mod tests {
    use super::lay_over_rgba8;

    #[test]
    fn the_upper_pixel_wins_where_it_has_one() {
        // Four pixels: upper only, both, lower only, neither.
        let top = [9, 8, 7, 255, 1, 2, 3, 255, 50, 60, 70, 0, 0, 0, 0, 0];
        let mut bottom = [0, 0, 0, 0, 4, 5, 6, 255, 40, 41, 42, 255, 0, 0, 0, 0];
        assert_eq!(lay_over_rgba8(&top, &mut bottom), 2);
        assert_eq!(
            bottom,
            [9, 8, 7, 255, 1, 2, 3, 255, 40, 41, 42, 255, 0, 0, 0, 0]
        );
    }

    #[test]
    fn a_pixel_that_is_partly_transparent_wins_whole() {
        // Nothing is mixed: the upper pixel comes through as it is.
        let top = [200, 100, 50, 1];
        let mut bottom = [10, 20, 30, 255];
        assert_eq!(lay_over_rgba8(&top, &mut bottom), 1);
        assert_eq!(bottom, [200, 100, 50, 1]);
    }

    #[test]
    fn empty_buffers_are_laid_over_each_other() {
        assert_eq!(lay_over_rgba8(&[], &mut []), 0);
    }

    #[test]
    #[should_panic(expected = "the same number of pixels")]
    fn buffers_of_two_sizes_are_refused() {
        lay_over_rgba8(&[0; 8], &mut [0; 4]);
    }
}
