//! A folder of tile files, as a tile sink.
//!
//! Each tile becomes one file, `zoom/column/row.png`, under the folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use vigeo_core::TileSink;

pub struct TileFolder {
    folder: PathBuf,
    /// The column folder that was made last, so that it is made once.
    made: Option<PathBuf>,
}

impl TileFolder {
    /// Takes a folder that is new or empty. An old run's tiles must not be
    /// mixed with this run's.
    pub fn create(folder: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if folder.exists() && fs::read_dir(folder)?.next().is_some() {
            return Err(format!(
                "the folder {} is not empty: choose a new one or remove it first",
                folder.display()
            )
            .into());
        }
        Ok(TileFolder {
            folder: folder.to_path_buf(),
            made: None,
        })
    }
}

impl TileSink for TileFolder {
    type Error = io::Error;

    fn put_tile(&mut self, z: u8, x: u32, y: u32, data: &[u8]) -> io::Result<()> {
        let column = self.folder.join(z.to_string()).join(x.to_string());
        if self.made.as_ref() != Some(&column) {
            fs::create_dir_all(&column)?;
            self.made = Some(column.clone());
        }
        fs::write(column.join(format!("{y}.png")), data)
    }

    fn finish(self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_land_at_zoom_column_row_and_a_used_folder_is_refused() {
        let folder = std::env::temp_dir().join(format!("vigeo-folder-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);

        let mut sink = TileFolder::create(&folder).unwrap();
        sink.put_tile(12, 1171, 1566, b"one").unwrap();
        sink.put_tile(12, 1171, 1567, b"two").unwrap();
        sink.put_tile(12, 1172, 1566, b"three").unwrap();
        sink.finish().unwrap();

        assert_eq!(fs::read(folder.join("12/1171/1566.png")).unwrap(), b"one");
        assert_eq!(fs::read(folder.join("12/1171/1567.png")).unwrap(), b"two");
        assert_eq!(fs::read(folder.join("12/1172/1566.png")).unwrap(), b"three");
        assert!(TileFolder::create(&folder).is_err());

        fs::remove_dir_all(&folder).unwrap();
    }
}
