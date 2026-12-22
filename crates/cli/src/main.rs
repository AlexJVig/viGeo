//! The viGeo tiler program.
//!
//! Three commands so far: `info` reports on a GeoTIFF, and `tile` cuts it
//! into map tiles, from its full-detail zoom down to the zoom where it fits
//! in one tile, as one PMTiles file or as a folder. `tile` also merges
//! several GeoTIFFs into one set of tiles. `charts` lists the FAA charts
//! the program knows, for scripts that fetch them.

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

const USAGE: &str = "\
Usage: vigeo info <file>
       vigeo tile <file>... <output> [--tile-size <pixels>] [--threads <number>]
                  [--description <text>] [--attribution <text>]
       vigeo charts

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
  charts                 List the FAA charts the program knows, one to a
                         line, with tabs between the parts: a short name,
                         the chart file's name, its zip file's name, and the
                         address that asks the FAA for the edition in effect

Options for tile:
  --tile-size <pixels>   The width and height of a tile. The default is 256
  --threads <number>     The number of threads to work with. The default is
                         one for every core, and no more than 16. Each
                         thread holds about 12 MB. The output is the same
                         bytes whatever the number
  --description <text>   A text about the tiles, kept in a PMTiles file's
                         metadata
  --attribution <text>   Whose work the tiles show, kept in the same
                         metadata. A map viewer shows it on the map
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
                    options.tile_size.unwrap_or(256),
                    options.threads,
                    &about,
                ),
            )
        }
        ["charts"] => (None, charts::run()),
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

/// The options of `tile`, each as it was given.
#[derive(Debug, Default, PartialEq)]
struct TileOptions<'a> {
    tile_size: Option<u32>,
    threads: Option<usize>,
    description: Option<&'a str>,
    attribution: Option<&'a str>,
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
            _ => return None,
        }
    }
    Some(read)
}

fn usage_error() -> ExitCode {
    eprint!("{USAGE}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::{TileOptions, tile_arguments, tile_options};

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
        ] {
            assert_eq!(tile_options(options), None, "{options:?}");
        }
    }
}
