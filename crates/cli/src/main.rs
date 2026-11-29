//! The viGeo tiler program.
//!
//! Two commands so far: `info` reports on a GeoTIFF, and `tile` cuts it into
//! map tiles, from its full-detail zoom down to the zoom where it fits in
//! one tile, as one PMTiles file or as a folder.

mod corner;
mod crop;
mod folder;
mod info;
mod pyramid;
mod spool;
mod tile;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: vigeo info <file>
       vigeo tile <file> <output> [--tile-size <pixels>]

Commands:
  info <file>            Print a GeoTIFF's size, georeferencing and color table,
                         and the crop boundary of a chart that is known
  tile <file> <output>   Cut a GeoTIFF into PNG map tiles: its full-detail
                         zoom, and every zoom below it down to the one where
                         it fits in one tile. An FAA chart that is known by
                         its file's name is cropped to its main body, without
                         legend, margins and insets. An output whose name
                         ends in .pmtiles becomes one PMTiles file. Any other
                         output is a folder, filled as
                         <output>/<zoom>/<column>/<row>.png

Options for tile:
  --tile-size <pixels>   The width and height of a tile. The default is 256
";

fn main() -> ExitCode {
    let args: Vec<String> = match std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect()
    {
        Ok(args) => args,
        Err(_) => return usage_error(),
    };
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let (subject, result) = match args.as_slice() {
        ["info", file] => (*file, info::run(Path::new(file))),
        ["tile", file, output] => (
            *file,
            tile::run(Path::new(file), &PathBuf::from(output), 256),
        ),
        ["tile", file, output, "--tile-size", size] => match size.parse::<u32>() {
            Ok(size) => (
                *file,
                tile::run(Path::new(file), &PathBuf::from(output), size),
            ),
            Err(_) => return usage_error(),
        },
        ["help" | "--help" | "-h"] => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => return usage_error(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vigeo: {subject}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn usage_error() -> ExitCode {
    eprint!("{USAGE}");
    ExitCode::from(2)
}
