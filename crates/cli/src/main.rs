//! The viGeo tiler program.
//!
//! Two commands so far: `info` reports on a GeoTIFF, and `tile` cuts it into
//! map tiles, from its full-detail zoom down to the zoom where it fits in
//! one tile, as one PMTiles file or as a folder. `tile` also merges several
//! GeoTIFFs into one set of tiles.

mod block;
mod corner;
mod crop;
mod folder;
mod info;
mod memory;
mod ordered;
mod pyramid;
mod spool;
mod tile;

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
Usage: vigeo info <file>
       vigeo tile <file>... <output> [--tile-size <pixels>] [--threads <number>]

Commands:
  info <file>            Print a GeoTIFF's size, georeferencing and color table,
                         and the crop boundary of a chart that is known
  tile <file>... <output>
                         Cut a GeoTIFF into PNG map tiles: its full-detail
                         zoom, and every zoom below it down to the one where
                         it fits in one tile. An FAA chart that is known by
                         its file's name is cropped to its main body, without
                         legend, margins and insets. Several files of one
                         scale are merged into one set of tiles: where they
                         overlap, a file named later lies over one named
                         earlier. An output whose name ends in .pmtiles
                         becomes one PMTiles file. Any other output is a
                         folder, filled as <output>/<zoom>/<column>/<row>.png

Options for tile:
  --tile-size <pixels>   The width and height of a tile. The default is 256
  --threads <number>     The number of threads to work with. The default is
                         one for every core, and no more than 16. Each
                         thread holds about 12 MB. The output is the same
                         bytes whatever the number
";

/// The program counts the memory it asks for, to report the most it held.
#[global_allocator]
static MEMORY: memory::Counting = memory::Counting;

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

    // What goes wrong is told with the file's name. With several files,
    // `tile` names the one it is about by itself.
    let (subject, result) = match args.as_slice() {
        ["info", file] => (Some(*file), info::run(Path::new(file))),
        ["tile", arguments @ ..] => {
            let Some((files, output, tile_size, threads)) = tile_arguments(arguments) else {
                return usage_error();
            };
            let paths: Vec<&Path> = files.iter().map(Path::new).collect();
            (
                (files.len() == 1).then(|| files[0]),
                tile::run(&paths, Path::new(output), tile_size, threads),
            )
        }
        ["help" | "--help" | "-h"] => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => return usage_error(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            match subject {
                Some(subject) => eprintln!("vigeo: {subject}: {e}"),
                None => eprintln!("vigeo: {e}"),
            }
            ExitCode::FAILURE
        }
    }
}

/// What `tile` is given: the files, the output, the tile size, and the
/// number of threads if one was given. The names come first, and the last of
/// them is the output. The options follow, from the first argument that
/// starts with two dashes. `None` when that cannot be read.
type TileArguments<'a> = (&'a [&'a str], &'a str, u32, Option<usize>);

fn tile_arguments<'a>(arguments: &'a [&'a str]) -> Option<TileArguments<'a>> {
    let names = arguments
        .iter()
        .take_while(|argument| !argument.starts_with("--"))
        .count();
    let (names, options) = arguments.split_at(names);
    let (output, files) = names.split_last()?;
    if files.is_empty() {
        return None;
    }
    let (tile_size, threads) = tile_options(options)?;
    Some((files, output, tile_size, threads))
}

/// The options of `tile`, each a name and a value: the tile size, and the
/// number of threads if one was given. `None` when they cannot be read.
fn tile_options(options: &[&str]) -> Option<(u32, Option<usize>)> {
    let mut tile_size = None;
    let mut threads = None;
    for option in options.chunks(2) {
        match option {
            ["--tile-size", size] if tile_size.is_none() => tile_size = Some(size.parse().ok()?),
            ["--threads", number] if threads.is_none() => {
                threads = Some(number.parse().ok().filter(|number| *number > 0)?);
            }
            _ => return None,
        }
    }
    Some((tile_size.unwrap_or(256), threads))
}

fn usage_error() -> ExitCode {
    eprint!("{USAGE}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::{tile_arguments, tile_options};

    #[test]
    fn the_last_name_given_to_tile_is_the_output() {
        assert_eq!(
            tile_arguments(&["a.tif", "out"]),
            Some((&["a.tif"][..], "out", 256, None))
        );
        assert_eq!(
            tile_arguments(&["a.tif", "b.tif", "c.tif", "out.pmtiles", "--threads", "2"]),
            Some((
                &["a.tif", "b.tif", "c.tif"][..],
                "out.pmtiles",
                256,
                Some(2)
            ))
        );
        // A file and no output, nothing at all, and a name after the options.
        assert_eq!(tile_arguments(&["a.tif"]), None);
        assert_eq!(tile_arguments(&[]), None);
        assert_eq!(tile_arguments(&["a.tif", "--threads", "2"]), None);
        assert_eq!(
            tile_arguments(&["a.tif", "out", "--threads", "2", "b.tif"]),
            None
        );
    }

    #[test]
    fn the_options_of_tile_are_read_in_any_order() {
        assert_eq!(tile_options(&[]), Some((256, None)));
        assert_eq!(tile_options(&["--tile-size", "512"]), Some((512, None)));
        assert_eq!(tile_options(&["--threads", "3"]), Some((256, Some(3))));
        assert_eq!(
            tile_options(&["--threads", "1", "--tile-size", "64"]),
            Some((64, Some(1)))
        );
        assert_eq!(
            tile_options(&["--tile-size", "64", "--threads", "12"]),
            Some((64, Some(12)))
        );
    }

    #[test]
    fn options_that_cannot_be_read_are_refused() {
        for options in [
            &["--threads"][..],
            &["--threads", "0"],
            &["--threads", "many"],
            &["--threads", "-2"],
            &["--tile-size", "big"],
            &["--tile-size", "256", "--tile-size", "512"],
            &["--threads", "2", "--threads", "2"],
            &["--speed", "9"],
            &["512"],
            &["--tile-size", "256", "extra"],
        ] {
            assert_eq!(tile_options(options), None, "{options:?}");
        }
    }
}
