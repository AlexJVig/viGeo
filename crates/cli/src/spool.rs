//! Tiles in any order, handed on in PMTiles ID order.
//!
//! A PMTiles file holds its low zooms first, and the zoom levels are built
//! from the top zoom down, so the tiles are made in the wrong order for it.
//! This sink keeps each tile in a scratch file as it comes, with a small
//! record of where. At the end it reads the tiles back in ID order and
//! hands them to the sink it wraps.
//!
//! The scratch file grows as large as the output, and is removed at the
//! end, also when the run fails.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use vigeo_core::TileSink;
use vigeo_tiles::{TileCoord, tile_id};

/// Why a tile could not be kept or handed on.
#[derive(Debug)]
pub enum SpoolError<E> {
    /// The scratch file failed.
    Io(io::Error),
    /// The address is not a tile.
    Tile(vigeo_tiles::Error),
    /// The sink behind the scratch file failed.
    Sink(E),
}

impl<E: fmt::Display> fmt::Display for SpoolError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpoolError::Io(e) => write!(f, "the scratch file: {e}"),
            SpoolError::Tile(e) => write!(f, "{e}"),
            SpoolError::Sink(e) => write!(f, "{e}"),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for SpoolError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SpoolError::Io(e) => Some(e),
            SpoolError::Tile(e) => Some(e),
            SpoolError::Sink(e) => Some(e),
        }
    }
}

impl<E> From<io::Error> for SpoolError<E> {
    fn from(e: io::Error) -> Self {
        SpoolError::Io(e)
    }
}

/// Where one tile lies in the scratch file.
struct Kept {
    id: u64,
    tile: TileCoord,
    offset: u64,
    length: usize,
}

pub struct Spool<K> {
    /// The sink the tiles go to in the end. Empty once they have gone.
    inner: Option<K>,
    path: PathBuf,
    /// Empty once the scratch file is closed.
    file: Option<BufWriter<File>>,
    kept: Vec<Kept>,
    length: u64,
}

impl<K: TileSink> Spool<K> {
    /// Starts a scratch file at `path`, which must not exist: a file left
    /// there by something else is not this run's to overwrite.
    pub fn create(path: &Path, inner: K) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        Ok(Spool {
            inner: Some(inner),
            path: path.to_path_buf(),
            file: Some(BufWriter::new(file)),
            kept: Vec::new(),
            length: 0,
        })
    }
}

impl<K> TileSink for Spool<K>
where
    K: TileSink,
    K::Error: 'static,
{
    type Error = SpoolError<K::Error>;

    fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> Result<(), Self::Error> {
        let tile = TileCoord::new(z, x, y).map_err(SpoolError::Tile)?;
        let file = self.file.as_mut().expect("the scratch file is open");
        file.write_all(data)?;
        self.kept.push(Kept {
            id: tile_id(tile),
            tile,
            offset: self.length,
            length: data.len(),
        });
        self.length += data.len() as u64;
        Ok(())
    }

    fn finish(mut self) -> Result<(), Self::Error> {
        let mut inner = self.inner.take().expect("the tiles have not gone yet");
        let file = self.file.as_mut().expect("the scratch file is open");
        file.flush()?;
        let file = file.get_mut();

        self.kept.sort_by_key(|kept| kept.id);
        let mut data = Vec::new();
        for kept in &self.kept {
            data.resize(kept.length, 0);
            file.seek(SeekFrom::Start(kept.offset))?;
            file.read_exact(&mut data)?;
            inner
                .put_tile(kept.tile.z(), kept.tile.x(), kept.tile.y(), &data)
                .map_err(SpoolError::Sink)?;
        }
        inner.finish().map_err(SpoolError::Sink)
    }
}

impl<K> Drop for Spool<K> {
    /// The scratch file goes whichever way the run ends. It is closed
    /// first, because some systems do not remove an open file.
    fn drop(&mut self) {
        self.file = None;
        if let Err(e) = fs::remove_file(&self.path) {
            eprintln!(
                "vigeo: the scratch file {} could not be removed: {e}",
                self.path.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    type Address = (u8, u32, u32);

    /// The tiles a sink was given, in the order they came.
    type Given = Vec<(Address, Vec<u8>)>;

    /// A sink that keeps what it is given, and can be told to fail.
    #[derive(Clone, Default)]
    struct Recorder {
        tiles: Rc<RefCell<Given>>,
        finished: Rc<RefCell<bool>>,
        fail: bool,
    }

    impl TileSink for Recorder {
        type Error = io::Error;

        fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> io::Result<()> {
            if self.fail {
                return Err(io::Error::other("the sink is full"));
            }
            self.tiles.borrow_mut().push(((z, x, y), data.to_vec()));
            Ok(())
        }

        fn finish(self) -> io::Result<()> {
            *self.finished.borrow_mut() = true;
            Ok(())
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("vigeo-spool-test-{}-{name}", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn tiles_given_in_any_order_leave_in_id_order() {
        let path = scratch("order");
        let recorder = Recorder::default();
        let mut spool = Spool::create(&path, recorder.clone()).unwrap();
        // The order a pyramid makes them in: children, then their parent.
        // The IDs at zoom 1 are 1, 2, 3, 4 for these four, and 0 at zoom 0.
        let made: [(Address, &[u8]); 5] = [
            ((1, 0, 0), b"north-west"),
            ((1, 0, 1), b"south-west, a longer tile"),
            ((1, 1, 1), b""),
            ((1, 1, 0), b"ne"),
            ((0, 0, 0), b"the world"),
        ];
        for ((z, x, y), data) in made {
            spool.put_tile(z, x, y, data).unwrap();
        }
        assert!(path.is_file());
        assert!(recorder.tiles.borrow().is_empty(), "nothing leaves early");
        spool.finish().unwrap();

        let expected: Given = [4, 0, 1, 2, 3]
            .iter()
            .map(|&index: &usize| (made[index].0, made[index].1.to_vec()))
            .collect();
        assert_eq!(*recorder.tiles.borrow(), expected);
        assert!(*recorder.finished.borrow());
        assert!(!path.exists(), "the scratch file is removed");
    }

    #[test]
    fn the_scratch_file_goes_when_the_run_fails() {
        let path = scratch("failure");
        let recorder = Recorder {
            fail: true,
            ..Recorder::default()
        };
        let mut spool = Spool::create(&path, recorder.clone()).unwrap();
        spool.put_tile(3, 1, 2, b"tile").unwrap();
        assert!(matches!(spool.finish(), Err(SpoolError::Sink(_))));
        assert!(!*recorder.finished.borrow());
        assert!(!path.exists());

        // And when it is dropped without being finished.
        let path = scratch("dropped");
        let mut spool = Spool::create(&path, Recorder::default()).unwrap();
        spool.put_tile(3, 1, 2, b"tile").unwrap();
        drop(spool);
        assert!(!path.exists());
    }

    #[test]
    fn a_file_that_is_already_there_is_not_taken() {
        let path = scratch("taken");
        fs::write(&path, b"someone else's").unwrap();
        assert!(Spool::create(&path, Recorder::default()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"someone else's");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn an_address_that_is_no_tile_is_refused() {
        let path = scratch("address");
        let mut spool = Spool::create(&path, Recorder::default()).unwrap();
        assert!(matches!(
            spool.put_tile(1, 2, 0, b"tile"),
            Err(SpoolError::Tile(_))
        ));
    }
}
