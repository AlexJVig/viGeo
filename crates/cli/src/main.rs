//! The viGeo tiler program.
//!
//! So far it has one command, `info`. Tiling arrives with later milestones.

mod corner;
mod info;

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
Usage: vigeo info <file>

Commands:
  info <file>   Print a GeoTIFF chart's size, georeferencing and color table
";

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    let command = command.as_deref().and_then(|c| c.to_str());
    match (command, args.next(), args.next()) {
        (Some("info"), Some(path), None) => {
            let path = Path::new(&path);
            match info::run(path) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("vigeo: {}: {e}", path.display());
                    ExitCode::FAILURE
                }
            }
        }
        (Some("help" | "--help" | "-h"), None, None) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
