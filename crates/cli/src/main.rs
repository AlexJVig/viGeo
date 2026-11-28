//! The viGeo tiler program.
//!
//! Two commands so far: `info` reports on a GeoTIFF, and `tile` cuts it into
//! map tiles at its full-detail zoom.

mod corner;
mod info;
mod tile;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: vigeo info <file>
       vigeo tile <file> <folder> [--tile-size <pixels>]

Commands:
  info <file>            Print a GeoTIFF's size, georeferencing and color table
  tile <file> <folder>   Cut a GeoTIFF into PNG map tiles at its full-detail
                         zoom, as <folder>/<zoom>/<column>/<row>.png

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
        ["tile", file, folder] => (
            *file,
            tile::run(Path::new(file), &PathBuf::from(folder), 256),
        ),
        ["tile", file, folder, "--tile-size", size] => match size.parse::<u32>() {
            Ok(size) => (
                *file,
                tile::run(Path::new(file), &PathBuf::from(folder), size),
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
