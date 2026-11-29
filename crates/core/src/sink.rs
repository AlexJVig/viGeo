//! The tile sink interface.

/// Something finished tiles are written to, one at a time.
///
/// The tiler takes this interface, never a concrete output format. A tile
/// arrives already encoded, as a PNG for example, with its address on the
/// web map grid. A sink never needs all the tiles in memory.
///
/// A sink may ask for the tiles in an order, and then refuses a tile that
/// comes out of it.
pub trait TileSink {
    type Error: std::error::Error;

    /// Adds one tile.
    ///
    /// `z` is the zoom, `x` the column counted from the west and `y` the row
    /// counted from the north. `data` is the tile's encoded bytes.
    fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> Result<(), Self::Error>;

    /// Completes the output. A sink that is dropped without this may leave
    /// an output that cannot be read.
    fn finish(self) -> Result<(), Self::Error>;
}
