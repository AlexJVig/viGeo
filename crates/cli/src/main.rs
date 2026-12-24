//! The viGeo tiler program.
//!
//! Four commands so far: `info` reports on a GeoTIFF, and `tile` cuts it
//! into map tiles, from its full-detail zoom down to the zoom where it fits
//! in one tile, as one PMTiles file or as a folder. `tile` also merges
//! several GeoTIFFs into one set of tiles. `charts` lists the FAA charts
//! the program knows, and `regions` the sets of them that are shown as one
//! map, both for scripts. `--help` tells how to use the program, and
//! `--version` which one it is.

mod block;
mod charts;
mod corner;
mod crop;
mod folder;
mod info;
mod memory;
mod ordered;
mod pyramid;
mod sheet;
mod spool;
mod tile;

use std::path::Path;
use std::process::ExitCode;

use vigeo_tiles::TileGrid;

const USAGE: &str = "\
Usage: vigeo info <file>
       vigeo tile <file>... <output> [--tile-size <pixels>] [--threads <number>]
                  [--description <text>] [--attribution <text>]
                  [--max-zoom <zoom>]
       vigeo charts
       vigeo regions
       vigeo --help
       vigeo --version

Commands:
  info <file>            Print a GeoTIFF's size, georeferencing and color table,
                         and the crop boundary of a chart that is known
  tile <file>... <output>
                         Cut a GeoTIFF into PNG map tiles: its full-detail
                         zoom, and every zoom below it down to the one where
                         it fits in one tile. An FAA chart that is known by
                         its file's name is cropped to its main body, without
                         legend, margins and insets. Several files are merged
                         into one set of tiles: where they overlap, a file
                         named later lies over one named earlier. Files of
                         different scales need --max-zoom. An output whose
                         name ends in .pmtiles becomes one PMTiles file. Any
                         other output is a folder, filled as
                         <output>/<zoom>/<column>/<row>.png
  charts                 List the FAA charts the program knows, one to a
                         line, with tabs between the parts: a short name,
                         the chart file's name, its zip file's name, the
                         address that asks the FAA for the edition in
                         effect, the kind of chart, and the address that
                         asks for the next edition
  regions                List the regions, sets of charts that are shown as
                         one map, one to a line, with tabs between the parts:
                         the region's name, the top zoom of its overview, and
                         its charts' short names, the bottom one first
  --help                 Print this text. The words help and -h do the same
  --version              Print the program's name and version. The words
                         version and -V do the same

Options for tile:
  --tile-size <pixels>   The width and height of a tile. The default is 512
  --threads <number>     The number of threads to work with. The default is
                         one for every core, and no more than 16 with tiles
                         of 256 pixels or fewer, 8 with 512, and half as many
                         for each doubling after that. A thread holds about
                         11 MB with tiles of 256 pixels and about 21 MB with
                         512. The output is the same bytes whatever the number
  --description <text>   A text about the tiles, kept in a PMTiles file's
                         metadata
  --attribution <text>   Whose work the tiles show, kept in the same
                         metadata. A map viewer shows it on the map
  --max-zoom <zoom>      The highest zoom to write. The zooms above it are made
                         all the same, for the averaging, and are not written.
                         It is at least the lowest zoom of the run and at most
                         its full-detail zoom, which is the default. Files
                         whose full detail is at different zooms are merged
                         only with it, at most the lowest of those zooms

The output is not certified for navigation.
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
            let Some((files, output, options)) = tile_arguments(arguments) else {
                return usage_error();
            };
            // Before any output is made.
            if let Some(why) = threads_refused(options.threads, ONE_THREAD_ONLY) {
                eprintln!("vigeo: {why}");
                return ExitCode::from(2);
            }
            let paths: Vec<&Path> = files.iter().map(Path::new).collect();
            // The texts for the metadata, under the keys the PMTiles
            // specification names.
            let about: Vec<(&str, &str)> = [
                ("description", options.description),
                ("attribution", options.attribution),
            ]
            .into_iter()
            .filter_map(|(key, text)| Some((key, text?)))
            .collect();
            (
                (files.len() == 1).then(|| files[0]),
                tile::run(
                    &paths,
                    Path::new(output),
                    options.tile_size.unwrap_or(TileGrid::DEFAULT_TILE_SIZE),
                    options.max_zoom,
                    options.threads,
                    &about,
                ),
            )
        }
        ["charts"] => (None, charts::run()),
        ["regions"] => (None, charts::regions()),
        ["help" | "--help" | "-h"] => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        ["version" | "--version" | "-V"] => {
            println!("vigeo {}", env!("CARGO_PKG_VERSION"));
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

/// The options of `tile`, each as it was given.
#[derive(Debug, Default, PartialEq)]
struct TileOptions<'a> {
    tile_size: Option<u32>,
    threads: Option<usize>,
    description: Option<&'a str>,
    attribution: Option<&'a str>,
    max_zoom: Option<u8>,
}

/// What `tile` is given: the files, the output and the options. The names
/// come first, and the last of them is the output. The options follow, from
/// the first argument that starts with two dashes. `None` when that cannot
/// be read.
type TileArguments<'a> = (&'a [&'a str], &'a str, TileOptions<'a>);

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
    Some((files, output, tile_options(options)?))
}

/// The options of `tile`, each a name and a value, and each given once at
/// most. `None` when they cannot be read.
fn tile_options<'a>(options: &[&'a str]) -> Option<TileOptions<'a>> {
    let mut read = TileOptions::default();
    for option in options.chunks(2) {
        match *option {
            ["--tile-size", size] if read.tile_size.is_none() => {
                read.tile_size = Some(size.parse().ok()?);
            }
            ["--threads", number] if read.threads.is_none() => {
                read.threads = Some(number.parse().ok().filter(|number| *number > 0)?);
            }
            ["--description", text] if read.description.is_none() && !text.is_empty() => {
                read.description = Some(text);
            }
            ["--attribution", text] if read.attribution.is_none() && !text.is_empty() => {
                read.attribution = Some(text);
            }
            ["--max-zoom", zoom] if read.max_zoom.is_none() => {
                read.max_zoom = Some(zoom.parse().ok()?);
            }
            _ => return None,
        }
    }
    Some(read)
}

/// Whether this build cannot start a thread. A WebAssembly program has one
/// thread only: starting a second one stops it with a panic, in the middle
/// of the work. This holds for every `wasm` target, which the program is
/// built for as `wasm32-wasip1`.
const ONE_THREAD_ONLY: bool = cfg!(target_family = "wasm");

/// What to say when the number of threads asked for cannot be had, if that
/// is so. One thread is always there, and so is the default.
fn threads_refused(threads: Option<usize>, one_thread_only: bool) -> Option<&'static str> {
    (one_thread_only && threads.is_some_and(|number| number > 1))
        .then_some("the program runs on one thread in WebAssembly, so --threads cannot be above 1")
}

fn usage_error() -> ExitCode {
    eprint!("{USAGE}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::{TileOptions, USAGE, threads_refused, tile_arguments, tile_options};

    #[test]
    fn the_last_name_given_to_tile_is_the_output() {
        assert_eq!(
            tile_arguments(&["a.tif", "out"]),
            Some((&["a.tif"][..], "out", TileOptions::default()))
        );
        assert_eq!(
            tile_arguments(&["a.tif", "b.tif", "c.tif", "out.pmtiles", "--threads", "2"]),
            Some((
                &["a.tif", "b.tif", "c.tif"][..],
                "out.pmtiles",
                TileOptions {
                    threads: Some(2),
                    ..TileOptions::default()
                }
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
        let options = |tile_size, threads| TileOptions {
            tile_size,
            threads,
            ..TileOptions::default()
        };
        assert_eq!(tile_options(&[]), Some(options(None, None)));
        assert_eq!(
            tile_options(&["--tile-size", "512"]),
            Some(options(Some(512), None))
        );
        assert_eq!(
            tile_options(&["--threads", "3"]),
            Some(options(None, Some(3)))
        );
        assert_eq!(
            tile_options(&["--threads", "1", "--tile-size", "64"]),
            Some(options(Some(64), Some(1)))
        );
        assert_eq!(
            tile_options(&["--tile-size", "64", "--threads", "12"]),
            Some(options(Some(64), Some(12)))
        );
        assert_eq!(
            tile_options(&["--max-zoom", "7"]),
            Some(TileOptions {
                max_zoom: Some(7),
                ..TileOptions::default()
            })
        );
        assert_eq!(
            tile_options(&["--threads", "2", "--max-zoom", "0", "--tile-size", "256"]),
            Some(TileOptions {
                max_zoom: Some(0),
                ..options(Some(256), Some(2))
            })
        );
        // The two texts are taken as they are, dashes and all.
        assert_eq!(
            tile_options(&[
                "--attribution",
                "--the FAA",
                "--threads",
                "2",
                "--description",
                "A chart, edition 99."
            ]),
            Some(TileOptions {
                tile_size: None,
                threads: Some(2),
                description: Some("A chart, edition 99."),
                attribution: Some("--the FAA"),
                max_zoom: None,
            })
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
            &["--description"],
            &["--description", ""],
            &["--attribution", "one", "--attribution", "two"],
            &["--max-zoom"],
            &["--max-zoom", ""],
            &["--max-zoom", "-1"],
            &["--max-zoom", "7.5"],
            &["--max-zoom", "seven"],
            &["--max-zoom", "256"],
            &["--max-zoom", "7", "--max-zoom", "8"],
        ] {
            assert_eq!(tile_options(options), None, "{options:?}");
        }
    }

    #[test]
    fn more_than_one_thread_is_refused_where_there_is_one_only() {
        let said = "the program runs on one thread in WebAssembly, so --threads cannot be above 1";
        assert_eq!(threads_refused(Some(2), true), Some(said));
        assert_eq!(threads_refused(Some(16), true), Some(said));
        // One thread, and the default, are there.
        assert_eq!(threads_refused(Some(1), true), None);
        assert_eq!(threads_refused(None, true), None);
        // Where threads start, any number is left to the program.
        for threads in [None, Some(1), Some(2), Some(64)] {
            assert_eq!(threads_refused(threads, false), None);
        }
    }

    #[test]
    fn the_help_names_its_two_options_and_says_it_is_not_for_navigation() {
        assert!(USAGE.contains("--help"));
        assert!(USAGE.contains("--version"));
        assert!(USAGE.contains("The output is not certified for navigation.\n"));
        assert!(USAGE.starts_with("Usage:"));
    }
}
