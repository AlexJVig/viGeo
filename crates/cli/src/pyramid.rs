//! The zoom levels below full detail.
//!
//! A tile of a lower zoom is made from the four tiles under it at the zoom
//! above, laid two by two and halved with GDAL's `average`. So every zoom
//! is made from the one above it, down to the lowest.
//!
//! Tiles of the top zoom are taken in PMTiles ID order. In that order a
//! zoom's tiles finish one parent before they start the next, and the
//! parents come in ID order themselves. A parent is therefore made as soon
//! as a tile of another parent arrives, and at most one unfinished parent
//! is held per zoom: four tiles of pixels a level, whatever the size of the
//! chart.
//!
//! The tiles leave in the order they are made, a parent after its children.
//! That is not ID order.
//!
//! A pyramid can be told the highest zoom that it writes. A tile above that
//! zoom is not encoded and does not reach the sink, but its pixels go into
//! the averaging like any other's.
//!
//! A pyramid can also be built in two storeys. One pyramid is made for each
//! block of tiles, down to the block's own tile, and the pixels of that
//! tile are kept. A pyramid below takes the blocks' tiles as they are,
//! already written, and carries on from them. That is how the blocks can
//! be made on several cores at once.

use std::collections::BTreeMap;
use std::error::Error;

use vigeo_core::TileSink;
use vigeo_format_png::encode_rgba8;
use vigeo_tiles::{TileCoord, tile_id};
use vigeo_warp::average_half_rgba8;

/// Red, green, blue and alpha, one byte each.
const BPP: usize = 4;

/// What a pyramid wrote.
#[derive(Debug, Default)]
pub struct Counts {
    /// The tiles of each zoom that is written, and their bytes.
    pub zooms: BTreeMap<u8, (u64, u64)>,
    /// The tiles of the lower zooms that came out with nothing in them, of
    /// the zooms that are written.
    pub empty: u64,
}

impl Counts {
    pub fn written(&self) -> u64 {
        self.zooms.values().map(|(tiles, _)| tiles).sum()
    }

    pub fn bytes(&self) -> u64 {
        self.zooms.values().map(|(_, bytes)| bytes).sum()
    }
}

/// A block's pyramid when it is finished.
pub struct Finished<K> {
    /// The sink, as it is. It is not closed.
    pub sink: K,
    pub counts: Counts,
    /// The pixels of the block's own tile, or `None` when the block has
    /// nothing in it.
    pub lowest: Option<Vec<u8>>,
}

/// A tile that waits for the rest of its children.
struct Pending {
    parent: TileCoord,
    /// The children's pixels: the west and the east one of the north row,
    /// then of the south row.
    children: [Option<Vec<u8>>; 4],
}

/// Encodes tiles, hands them to a sink, and builds the zooms below them.
pub struct Pyramid<K> {
    sink: K,
    tile_size: usize,
    min_zoom: u8,
    /// The highest zoom that is written.
    max_zoom: u8,
    /// The unfinished tile of each zoom, by zoom.
    pending: Vec<Option<Pending>>,
    /// The ID of the last tile taken at each zoom, by zoom.
    last: Vec<Option<u64>>,
    /// Pixel buffers that are free to be used again.
    spare: Vec<Vec<u8>>,
    /// Four tiles side by side.
    mosaic: Vec<u8>,
    /// The pixels of the last tile of the lowest zoom, when they are to be
    /// kept for a pyramid below.
    lowest: Option<Vec<u8>>,
    keep_lowest: bool,
    counts: Counts,
}

impl<K> Pyramid<K>
where
    K: TileSink,
    K::Error: 'static,
{
    /// `min_zoom` is the lowest zoom to build. Tiles at or below it are
    /// written and go no further.
    pub fn new(sink: K, tile_size: u32, min_zoom: u8) -> Self {
        let tile_size = tile_size as usize;
        let zooms = usize::from(vigeo_tiles::MAX_ZOOM) + 1;
        Pyramid {
            sink,
            tile_size,
            min_zoom,
            max_zoom: vigeo_tiles::MAX_ZOOM,
            pending: (0..zooms).map(|_| None).collect(),
            last: vec![None; zooms],
            spare: Vec::new(),
            mosaic: vec![0; 4 * tile_size * tile_size * BPP],
            lowest: None,
            keep_lowest: false,
            counts: Counts::default(),
        }
    }

    /// A pyramid for one block of tiles, whose lowest tile is the block's
    /// own. That tile's pixels are kept, for [`Pyramid::finish_block`] to
    /// hand on.
    pub fn for_block(sink: K, tile_size: u32, block_zoom: u8) -> Self {
        Pyramid {
            keep_lowest: true,
            ..Pyramid::new(sink, tile_size, block_zoom)
        }
    }

    /// The same pyramid, writing no tile above `max_zoom`. Such a tile is not
    /// encoded and does not reach the sink. Its pixels still go into the
    /// zooms below it, so the tiles that are written are the same.
    pub fn writing_up_to(self, max_zoom: u8) -> Self {
        Pyramid { max_zoom, ..self }
    }

    /// Takes one tile's pixels: red, green, blue and alpha, row by row.
    ///
    /// The tiles of one zoom must come in PMTiles ID order, and a tile with
    /// nothing in it is not given at all.
    pub fn add(&mut self, tile: TileCoord, pixels: &[u8]) -> Result<(), Box<dyn Error>> {
        self.in_order(tile)?;
        if tile.z() <= self.max_zoom {
            let size = self.tile_size as u32;
            let png = encode_rgba8(size, size, pixels)?;
            self.write(tile, &png)?;
        }
        self.keep(tile, pixels)
    }

    /// Takes the pixels of a tile that is written already, to build the
    /// zooms below it. The same order holds as for [`Pyramid::add`].
    pub fn add_written(&mut self, tile: TileCoord, pixels: &[u8]) -> Result<(), Box<dyn Error>> {
        self.in_order(tile)?;
        self.keep(tile, pixels)
    }

    /// Writes one tile that is encoded already, and builds nothing from it.
    pub fn write(&mut self, tile: TileCoord, png: &[u8]) -> Result<(), Box<dyn Error>> {
        self.sink.put_tile(tile.z(), tile.x(), tile.y(), png)?;
        let (tiles, bytes) = self.counts.zooms.entry(tile.z()).or_default();
        *tiles += 1;
        *bytes += png.len() as u64;
        Ok(())
    }

    /// Checks that a tile comes after the last one of its zoom.
    fn in_order(&mut self, tile: TileCoord) -> Result<(), Box<dyn Error>> {
        let id = tile_id(tile);
        let last = &mut self.last[usize::from(tile.z())];
        if last.is_some_and(|last| last >= id) {
            return Err(format!(
                "tile {}/{}/{} came out of order",
                tile.z(),
                tile.x(),
                tile.y()
            )
            .into());
        }
        *last = Some(id);
        Ok(())
    }

    /// Keeps a tile's pixels for the tile under it, which is made once all
    /// its children are in.
    fn keep(&mut self, tile: TileCoord, pixels: &[u8]) -> Result<(), Box<dyn Error>> {
        if tile.z() <= self.min_zoom {
            if self.keep_lowest {
                let mut kept = self.lowest.take().unwrap_or_default();
                kept.clear();
                kept.extend_from_slice(pixels);
                self.lowest = Some(kept);
            }
            return Ok(());
        }
        let Some(parent) = tile.parent() else {
            return Ok(());
        };
        let level = usize::from(parent.z());
        // A tile of another parent: the one in hand has all it will get.
        if self.pending[level]
            .as_ref()
            .is_some_and(|pending| pending.parent != parent)
        {
            self.finish_parent(level)?;
        }

        let mut kept = self.spare.pop().unwrap_or_default();
        kept.clear();
        kept.extend_from_slice(pixels);
        let pending = self.pending[level].get_or_insert(Pending {
            parent,
            children: [None, None, None, None],
        });
        let slot = (tile.y() % 2 * 2 + tile.x() % 2) as usize;
        pending.children[slot] = Some(kept);
        Ok(())
    }

    /// Makes the unfinished tile of a zoom from the children it has, and
    /// takes it like any other tile.
    fn finish_parent(&mut self, level: usize) -> Result<(), Box<dyn Error>> {
        let Some(pending) = self.pending[level].take() else {
            return Ok(());
        };
        let size = self.tile_size;
        let row = size * BPP;

        // A child that is missing leaves its quarter transparent.
        self.mosaic.fill(0);
        for (slot, child) in pending.children.into_iter().enumerate() {
            let Some(child) = child else {
                continue;
            };
            let (column, line) = (slot % 2, slot / 2);
            for y in 0..size {
                let to = ((line * size + y) * 2 * size + column * size) * BPP;
                self.mosaic[to..to + row].copy_from_slice(&child[y * row..(y + 1) * row]);
            }
            self.spare.push(child);
        }

        let mut pixels = self.spare.pop().unwrap_or_default();
        pixels.clear();
        pixels.resize(size * size * BPP, 0);
        average_half_rgba8(&self.mosaic, size, size, &mut pixels);

        // A tile with nothing in it is not written, here as at the top
        // zoom. GDAL calls a tile blank by the same test.
        let blank = pixels
            .as_chunks::<BPP>()
            .0
            .iter()
            .all(|pixel| pixel[3] == 0);
        let result = if blank {
            if pending.parent.z() <= self.max_zoom {
                self.counts.empty += 1;
            }
            Ok(())
        } else {
            self.add(pending.parent, &pixels)
        };
        self.spare.push(pixels);
        result
    }

    /// Makes the tiles that are still unfinished, from the top zoom down,
    /// and closes the sink.
    pub fn finish(mut self) -> Result<Counts, Box<dyn Error>> {
        for level in (0..self.pending.len()).rev() {
            self.finish_parent(level)?;
        }
        self.sink.finish()?;
        Ok(self.counts)
    }

    /// Makes a block's unfinished tiles, and hands back the sink, what was
    /// counted, and the pixels of the block's own tile.
    pub fn finish_block(mut self) -> Result<Finished<K>, Box<dyn Error>> {
        for level in (0..self.pending.len()).rev() {
            self.finish_parent(level)?;
        }
        Ok(Finished {
            sink: self.sink,
            counts: self.counts,
            lowest: self.lowest,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::rc::Rc;

    use vigeo_tiles::tile_from_id;

    use super::*;

    type Address = (u8, u32, u32);

    /// The tiles a sink was given, in the order they came.
    type Given = Vec<(Address, Vec<u8>)>;

    /// A sink that keeps what it is given.
    #[derive(Clone, Default)]
    struct Recorder {
        tiles: Rc<RefCell<Given>>,
        finished: Rc<RefCell<bool>>,
    }

    impl TileSink for Recorder {
        type Error = std::io::Error;

        fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> std::io::Result<()> {
            self.tiles.borrow_mut().push(((z, x, y), data.to_vec()));
            Ok(())
        }

        fn finish(self) -> std::io::Result<()> {
            *self.finished.borrow_mut() = true;
            Ok(())
        }
    }

    impl Recorder {
        fn addresses(&self) -> Vec<Address> {
            self.tiles.borrow().iter().map(|(tile, _)| *tile).collect()
        }

        fn pixels(&self, tile: Address) -> Vec<u8> {
            let tiles = self.tiles.borrow();
            let (_, file) = tiles.iter().find(|(at, _)| *at == tile).unwrap();
            let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
            // A palette comes back as the colors it stands for, with the
            // alpha of its transparency chunk where it has one.
            decoder.set_transformations(png::Transformations::EXPAND);
            let mut reader = decoder.read_info().unwrap();
            let mut pixels = vec![0u8; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut pixels).unwrap();
            pixels.truncate(info.buffer_size());
            match info.color_type {
                png::ColorType::Rgba => pixels,
                png::ColorType::Rgb => pixels
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|&[red, green, blue]| [red, green, blue, 255])
                    .collect(),
                other => panic!("a tile is {other:?}, not a palette or full color"),
            }
        }
    }

    fn tile(z: u8, x: u32, y: u32) -> TileCoord {
        TileCoord::new(z, x, y).unwrap()
    }

    /// A tile of one color.
    fn flat(size: usize, color: [u8; 4]) -> Vec<u8> {
        color.repeat(size * size)
    }

    /// The tiles of a zoom in ID order, for the addresses a test picks.
    fn in_id_order(z: u8, keep: impl Fn(u32, u32) -> bool) -> Vec<TileCoord> {
        let first = tile_id(tile(z, 0, 0));
        (0..1u64 << (2 * u32::from(z)))
            .map(|position| tile_from_id(first + position).unwrap())
            .filter(|tile| keep(tile.x(), tile.y()))
            .collect()
    }

    #[test]
    fn every_tile_gets_its_ancestors_each_after_its_children() {
        let recorder = Recorder::default();
        let mut pyramid = Pyramid::new(recorder.clone(), 2, 0);
        // Zoom 3 with gaps: a hole, and a whole quarter of the map missing.
        let top = in_id_order(3, |x, y| !(x >= 4 && y >= 4) && (x, y) != (1, 2));
        for &tile in &top {
            pyramid.add(tile, &flat(2, [9, 9, 9, 255])).unwrap();
        }
        let counts = pyramid.finish().unwrap();
        assert!(*recorder.finished.borrow());

        let mut expected = BTreeSet::new();
        for &tile in &top {
            let mut at = Some(tile);
            while let Some(tile) = at {
                expected.insert((tile.z(), tile.x(), tile.y()));
                at = tile.parent();
            }
        }
        let written = recorder.addresses();
        assert_eq!(written.iter().copied().collect::<BTreeSet<_>>(), expected);
        assert_eq!(written.len(), expected.len(), "a tile was written twice");
        assert_eq!(counts.written(), expected.len() as u64);
        assert_eq!(counts.zooms[&3].0, top.len() as u64);
        assert_eq!(counts.zooms[&0].0, 1);
        assert_eq!(counts.empty, 0);

        // A parent comes after each of its children, and each zoom's tiles
        // come in ID order.
        let place = |address: Address| written.iter().position(|at| *at == address).unwrap();
        for &(z, x, y) in &written {
            if let Some(parent) = tile(z, x, y).parent() {
                assert!(place((z, x, y)) < place((parent.z(), parent.x(), parent.y())));
            }
        }
        for z in 0..=3u8 {
            let ids: Vec<u64> = written
                .iter()
                .filter(|address| address.0 == z)
                .map(|&(z, x, y)| tile_id(tile(z, x, y)))
                .collect();
            assert!(ids.is_sorted(), "zoom {z}");
        }
    }

    #[test]
    fn tiles_above_the_highest_zoom_written_are_left_out_and_the_rest_are_the_same() {
        const SIZE: usize = 4;
        // A ragged patch of zoom 4, each tile with colors of its own.
        let top = in_id_order(4, |x, y| (3..11).contains(&x) && y < 9 && (x, y) != (6, 2));
        let pixels_of = |tile: TileCoord| -> Vec<u8> {
            (0..SIZE * SIZE)
                .flat_map(|index| {
                    let seed = tile.x() * 31 + tile.y() * 17 + index as u32 * 7;
                    [(seed % 251) as u8, (seed % 239) as u8, 7, 255]
                })
                .collect()
        };
        let run = |max_zoom: Option<u8>| {
            let recorder = Recorder::default();
            let mut pyramid = Pyramid::new(recorder.clone(), SIZE as u32, 1);
            if let Some(max_zoom) = max_zoom {
                pyramid = pyramid.writing_up_to(max_zoom);
            }
            for &tile in &top {
                pyramid.add(tile, &pixels_of(tile)).unwrap();
            }
            let counts = pyramid.finish().unwrap();
            assert!(*recorder.finished.borrow());
            (recorder, counts)
        };
        let (all, all_counts) = run(None);

        for max_zoom in 1..=4u8 {
            let (some, counts) = run(Some(max_zoom));
            // The same tiles, of the same bytes, in the same order, without
            // those above the highest zoom written.
            let expected: Given = all
                .tiles
                .borrow()
                .iter()
                .filter(|((z, _, _), _)| *z <= max_zoom)
                .cloned()
                .collect();
            assert_eq!(*some.tiles.borrow(), expected, "up to zoom {max_zoom}");
            // What is counted is what is written.
            let mut zooms = all_counts.zooms.clone();
            zooms.retain(|z, _| *z <= max_zoom);
            assert_eq!(counts.zooms, zooms, "up to zoom {max_zoom}");
            assert_eq!(counts.written(), expected.len() as u64);
        }
    }

    #[test]
    fn a_blank_parent_above_the_highest_zoom_written_is_not_counted() {
        let empty_tiles = |max_zoom: u8| {
            let recorder = Recorder::default();
            let mut pyramid = Pyramid::new(recorder.clone(), 2, 0).writing_up_to(max_zoom);
            // One pixel that is all but transparent: its parent, at zoom 1,
            // comes out blank, as above.
            let mut faint = flat(2, [0, 0, 0, 0]);
            faint[..4].copy_from_slice(&[200, 200, 200, 1]);
            pyramid.add(tile(2, 1, 1), &faint).unwrap();
            (recorder.addresses(), pyramid.finish().unwrap().empty)
        };
        assert_eq!(empty_tiles(2), (vec![(2, 1, 1)], 1));
        assert_eq!(empty_tiles(1), (vec![], 1));
        assert_eq!(empty_tiles(0), (vec![], 0));
    }

    #[test]
    fn two_storeys_that_write_up_to_a_zoom_make_the_same_tiles_as_one() {
        const SIZE: usize = 4;
        let tiles = in_id_order(4, |x, y| x >= 3 && y >= 2 && x + y < 22 && (x, y) != (9, 9));
        let pixels_of = |tile: TileCoord| -> Vec<u8> {
            flat(SIZE, [tile.x() as u8 * 16, tile.y() as u8 * 16, 90, 255])
        };
        let whole = Recorder::default();
        let mut pyramid = Pyramid::new(whole.clone(), SIZE as u32, 0);
        for &tile in &tiles {
            pyramid.add(tile, &pixels_of(tile)).unwrap();
        }
        let whole_counts = pyramid.finish().unwrap();

        // The blocks' own tiles are at zoom 2. The highest zoom written lies
        // above them, at them, and below them.
        for max_zoom in 0..=4u8 {
            let below = Recorder::default();
            let mut lower = Pyramid::new(below.clone(), SIZE as u32, 0).writing_up_to(max_zoom);
            let block_of = |tile: &TileCoord| (tile.x() >> 2, tile.y() >> 2);
            for block in tiles.chunk_by(|a, b| block_of(a) == block_of(b)) {
                let made = Recorder::default();
                let mut upper =
                    Pyramid::for_block(made.clone(), SIZE as u32, 2).writing_up_to(max_zoom);
                for &tile in block {
                    upper.add(tile, &pixels_of(tile)).unwrap();
                }
                let finished = upper.finish_block().unwrap();
                for ((z, x, y), png) in made.tiles.borrow().iter() {
                    assert!(*z <= max_zoom, "up to zoom {max_zoom}: zoom {z}");
                    lower.write(tile(*z, *x, *y), png).unwrap();
                }
                // The block's own tile is kept, written or not.
                let (x, y) = block_of(&block[0]);
                let pixels = finished.lowest.expect("the block has something in it");
                lower.add_written(tile(2, x, y), &pixels).unwrap();
            }
            let counts = lower.finish().unwrap();

            let sorted = |tiles: &Given| {
                let mut tiles = tiles.clone();
                tiles.sort();
                tiles
            };
            let mut expected = sorted(&whole.tiles.borrow());
            expected.retain(|((z, _, _), _)| *z <= max_zoom);
            assert_eq!(
                sorted(&below.tiles.borrow()),
                expected,
                "up to zoom {max_zoom}"
            );
            let mut zooms = whole_counts.zooms.clone();
            zooms.retain(|z, _| *z <= max_zoom);
            assert_eq!(counts.zooms, zooms, "up to zoom {max_zoom}");
        }
    }

    #[test]
    fn a_parent_is_its_children_side_by_side_and_halved() {
        let recorder = Recorder::default();
        let mut pyramid = Pyramid::new(recorder.clone(), 4, 0);
        // Three of the four tiles of zoom 1, each its own gray. The one in
        // the south-east is missing.
        let gray = |tile: TileCoord| 10 + 10 * (tile.y() * 2 + tile.x()) as u8;
        for tile in in_id_order(1, |x, y| (x, y) != (1, 1)) {
            let value = gray(tile);
            pyramid
                .add(tile, &flat(4, [value, value, value, 255]))
                .unwrap();
        }
        pyramid.finish().unwrap();

        let world = recorder.pixels((0, 0, 0));
        let pixel = |x: usize, y: usize| &world[(y * 4 + x) * 4..][..4];
        for y in 0..4 {
            for x in 0..4 {
                let expected = match (x / 2, y / 2) {
                    (0, 0) => [10, 10, 10, 255],
                    (1, 0) => [20, 20, 20, 255],
                    (0, 1) => [30, 30, 30, 255],
                    _ => [0, 0, 0, 0],
                };
                assert_eq!(pixel(x, y), expected, "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn nothing_is_built_below_the_lowest_zoom() {
        let recorder = Recorder::default();
        let mut pyramid = Pyramid::new(recorder.clone(), 2, 2);
        for tile in in_id_order(4, |x, y| x < 4 && y < 4) {
            pyramid.add(tile, &flat(2, [1, 2, 3, 255])).unwrap();
        }
        let counts = pyramid.finish().unwrap();
        let zooms: BTreeSet<u8> = recorder.addresses().iter().map(|tile| tile.0).collect();
        assert_eq!(zooms, BTreeSet::from([2, 3, 4]));
        assert_eq!(
            (counts.zooms[&4].0, counts.zooms[&3].0, counts.zooms[&2].0),
            (16, 4, 1)
        );

        // With the lowest zoom at the top one, there is only the top.
        let recorder = Recorder::default();
        let mut pyramid = Pyramid::new(recorder.clone(), 2, 4);
        pyramid
            .add(tile(4, 3, 3), &flat(2, [1, 2, 3, 255]))
            .unwrap();
        pyramid.finish().unwrap();
        assert_eq!(recorder.addresses(), [(4, 3, 3)]);
    }

    #[test]
    fn a_parent_with_nothing_in_it_is_not_written() {
        let recorder = Recorder::default();
        let mut pyramid = Pyramid::new(recorder.clone(), 2, 0);
        // One pixel that is all but transparent. Averaged with three empty
        // ones its alpha rounds to nothing.
        let mut faint = flat(2, [0, 0, 0, 0]);
        faint[..4].copy_from_slice(&[200, 200, 200, 1]);
        pyramid.add(tile(2, 1, 1), &faint).unwrap();
        let counts = pyramid.finish().unwrap();
        assert_eq!(recorder.addresses(), [(2, 1, 1)]);
        assert_eq!(counts.empty, 1);
    }

    #[test]
    fn tiles_out_of_order_are_refused() {
        let mut pyramid = Pyramid::new(Recorder::default(), 2, 0);
        let tiles = in_id_order(2, |_, _| true);
        pyramid.add(tiles[5], &flat(2, [1, 1, 1, 255])).unwrap();
        assert!(pyramid.add(tiles[4], &flat(2, [1, 1, 1, 255])).is_err());
        assert!(pyramid.add(tiles[5], &flat(2, [1, 1, 1, 255])).is_err());
        assert!(pyramid.add(tiles[6], &flat(2, [1, 1, 1, 255])).is_ok());
    }

    #[test]
    fn two_storeys_make_the_same_tiles_as_one() {
        const SIZE: usize = 4;
        // A ragged patch of zoom 4, each tile with colors of its own and a
        // few transparent pixels, and two tiles of solid color.
        let tiles = in_id_order(4, |x, y| x >= 3 && y >= 2 && x + y < 22 && (x, y) != (9, 9));
        let pixels_of = |tile: TileCoord| -> Vec<u8> {
            if tile.x() == 4 {
                return flat(SIZE, [200, 100, 50, 255]);
            }
            (0..SIZE * SIZE)
                .flat_map(|index| {
                    let seed = tile.x() * 31 + tile.y() * 17 + index as u32 * 7;
                    let alpha = if seed.is_multiple_of(5) { 0 } else { 255 };
                    [
                        (seed % 251) as u8,
                        (seed % 239) as u8,
                        (seed % 233) as u8,
                        alpha,
                    ]
                })
                .collect()
        };
        let ancestor = |tile: TileCoord, zoom: u8| {
            let out = tile.z() - zoom;
            TileCoord::new(zoom, tile.x() >> out, tile.y() >> out).unwrap()
        };

        // One storey: every tile goes into one pyramid.
        let whole = Recorder::default();
        let mut pyramid = Pyramid::new(whole.clone(), SIZE as u32, 0);
        for tile in &tiles {
            pyramid.add(*tile, &pixels_of(*tile)).unwrap();
        }
        let whole_counts = pyramid.finish().unwrap();

        // Two storeys: a pyramid for the tiles under each tile of zoom 2,
        // and one below that takes what those made.
        let below = Recorder::default();
        let mut lower = Pyramid::new(below.clone(), SIZE as u32, 0);
        let mut empty = 0;
        let mut start = 0;
        let mut blocks = 0;
        while start < tiles.len() {
            let block = ancestor(tiles[start], 2);
            let length = tiles[start..]
                .iter()
                .take_while(|tile| ancestor(**tile, 2) == block)
                .count();
            let made = Recorder::default();
            let mut upper = Pyramid::for_block(made.clone(), SIZE as u32, 2);
            for tile in &tiles[start..start + length] {
                upper.add(*tile, &pixels_of(*tile)).unwrap();
            }
            let finished = upper.finish_block().unwrap();
            // A block's pyramid leaves its sink open.
            assert!(!*made.finished.borrow());
            for ((z, x, y), png) in made.tiles.borrow().iter() {
                lower.write(tile(*z, *x, *y), png).unwrap();
            }
            empty += finished.counts.empty;
            let lowest = finished
                .lowest
                .expect("every block here has something in it");
            assert_eq!(lowest, made.pixels((2, block.x(), block.y())));
            lower.add_written(block, &lowest).unwrap();
            start += length;
            blocks += 1;
        }
        let lower_counts = lower.finish().unwrap();
        assert!(blocks > 4);

        let sorted = |recorder: &Recorder| {
            let mut tiles = recorder.tiles.borrow().clone();
            tiles.sort();
            tiles
        };
        assert_eq!(sorted(&below), sorted(&whole));
        assert_eq!(lower_counts.zooms, whole_counts.zooms);
        assert_eq!(lower_counts.empty + empty, whole_counts.empty);
        assert!(*below.finished.borrow());
    }

    #[test]
    fn a_block_with_nothing_in_it_has_no_tile_of_its_own() {
        let made = Recorder::default();
        let mut upper = Pyramid::for_block(made.clone(), 2, 3);
        // Four tiles that are all transparent average to nothing.
        for at in in_id_order(4, |x, y| x < 2 && y < 2) {
            upper.add(at, &flat(2, [9, 9, 9, 0])).unwrap();
        }
        let finished = upper.finish_block().unwrap();
        assert!(finished.lowest.is_none());
        assert_eq!(finished.counts.empty, 1);
        assert_eq!(made.addresses().len(), 4);
    }

    #[test]
    fn a_tile_that_is_written_already_must_come_in_order_too() {
        let mut pyramid = Pyramid::new(Recorder::default(), 2, 0);
        let tiles = in_id_order(2, |_, _| true);
        pyramid
            .add_written(tiles[5], &flat(2, [1, 2, 3, 255]))
            .unwrap();
        assert!(
            pyramid
                .add_written(tiles[5], &flat(2, [1, 2, 3, 255]))
                .is_err()
        );
        assert!(
            pyramid
                .add_written(tiles[2], &flat(2, [1, 2, 3, 255]))
                .is_err()
        );
        pyramid
            .add_written(tiles[6], &flat(2, [1, 2, 3, 255]))
            .unwrap();
    }
}
