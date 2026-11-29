//! Tile addresses.

use crate::Error;

/// The deepest zoom level of the grid. GDAL's definition of the web map grid
/// stops at the same level.
pub const MAX_ZOOM: u8 = 30;

/// The address of one tile: zoom, column and row.
///
/// Zoom 0 is one tile for the whole world, and each level doubles the number
/// of columns and rows. Columns count from the west. Rows count from the
/// north, the "XYZ" convention that web maps and PMTiles use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileCoord {
    z: u8,
    x: u32,
    y: u32,
}

impl TileCoord {
    /// An address is valid when the zoom exists and the column and row lie
    /// inside that zoom's grid.
    pub fn new(z: u8, x: u32, y: u32) -> Result<Self, Error> {
        if z > MAX_ZOOM {
            return Err(Error::InvalidZoom(z));
        }
        let side = 1u32 << z;
        if x >= side || y >= side {
            return Err(Error::InvalidTile { z, x, y });
        }
        Ok(TileCoord { z, x, y })
    }

    /// The zoom level.
    pub fn z(&self) -> u8 {
        self.z
    }

    /// The column, counted from the west.
    pub fn x(&self) -> u32 {
        self.x
    }

    /// The row, counted from the north.
    pub fn y(&self) -> u32 {
        self.y
    }

    /// The tile one zoom out that covers this one. The tile of zoom 0 has
    /// none.
    pub fn parent(&self) -> Option<TileCoord> {
        let z = self.z.checked_sub(1)?;
        Some(TileCoord {
            z,
            x: self.x / 2,
            y: self.y / 2,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_inside_the_grid_are_valid() {
        assert!(TileCoord::new(0, 0, 0).is_ok());
        assert!(TileCoord::new(1, 1, 1).is_ok());
        assert!(TileCoord::new(12, 4095, 4095).is_ok());
        let deepest = (1u32 << MAX_ZOOM) - 1;
        let tile = TileCoord::new(MAX_ZOOM, deepest, deepest).unwrap();
        assert_eq!(
            (tile.z(), tile.x(), tile.y()),
            (30, 1_073_741_823, 1_073_741_823)
        );
    }

    #[test]
    fn addresses_outside_the_grid_are_refused() {
        assert_eq!(
            TileCoord::new(0, 1, 0),
            Err(Error::InvalidTile { z: 0, x: 1, y: 0 })
        );
        assert_eq!(
            TileCoord::new(0, 0, 1),
            Err(Error::InvalidTile { z: 0, x: 0, y: 1 })
        );
        assert!(TileCoord::new(12, 4096, 0).is_err());
        assert!(TileCoord::new(12, 0, 4096).is_err());
        assert!(TileCoord::new(5, u32::MAX, 0).is_err());
        assert_eq!(TileCoord::new(31, 0, 0), Err(Error::InvalidZoom(31)));
        assert_eq!(TileCoord::new(255, 0, 0), Err(Error::InvalidZoom(255)));
    }

    #[test]
    fn a_tile_has_one_parent_and_the_world_tile_has_none() {
        let tile = |z, x, y| TileCoord::new(z, x, y).unwrap();
        assert_eq!(tile(0, 0, 0).parent(), None);
        // The four tiles of a block share their parent.
        for (x, y) in [(1170, 1546), (1171, 1546), (1170, 1547), (1171, 1547)] {
            assert_eq!(tile(12, x, y).parent(), Some(tile(11, 585, 773)));
        }
        assert_eq!(tile(12, 1172, 1546).parent(), Some(tile(11, 586, 773)));
        assert_eq!(tile(1, 1, 0).parent(), Some(tile(0, 0, 0)));
    }
}
