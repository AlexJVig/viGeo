//! The `tile` command: a GeoTIFF cut into PNG map tiles.
//!
//! The tiles are on the web map grid. The top zoom is the one that keeps
//! the raster's full detail: the palette is expanded to full color, and the
//! raster is reprojected into each tile. Every zoom below it is made from
//! the zoom above by averaging, down to the zoom at which the whole raster
//! fits in one tile. Tiles that the raster does not reach are not written.
//!
//! A chart that `vigeo-faa-charts` knows by its file's name is cropped to
//! its main body: a pixel of the top zoom is kept when its center lies
//! inside the chart's boundary, and is transparent otherwise. Any other
//! raster is tiled whole.
//!
//! The tiles go to a tile sink: one PMTiles file when the output's name
//! ends in `.pmtiles`, and otherwise a folder of `zoom/column/row.png`
//! files. The top zoom is cut in PMTiles tile ID order, which lets the
//! lower zooms be built along the way. A PMTiles file wants all its tiles
//! in that order, low zooms first, so on their way to it the tiles wait in
//! a scratch file beside it.
//!
//! The work is shared out in blocks of 8 by 8 tiles of the top zoom. Each
//! thread makes whole blocks, down to the block's own tile three zooms out,
//! and the blocks are taken in ID order by one thread, which writes them
//! and makes the last few zooms. So the output is the same bytes whatever
//! the number of threads.

use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Instant;

use vigeo_core::{Bounds, Projection, RasterSource, TileSink};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_format_pmtiles::{Description, PmTilesWriter, TileType};
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::{
    TileCoord, TileGrid, finest_pixel_size, fitting_zoom, full_detail_zoom, tile_id,
};
use vigeo_warp::{Region, outline_bounds};

use crate::block::{BLOCK_ZOOMS, Worker, blocks};
use crate::crop::{region_on_the_web_map, within_limits};
use crate::folder::TileFolder;
use crate::memory;
use crate::ordered::in_order;
use crate::pyramid::{Counts, Pyramid};
use crate::spool::Spool;

/// The most threads the program takes by itself. Each thread holds about
/// 12 MB, and with this many a sectional stays under the memory budget of
/// 256 MB on any machine. More are taken only when they are asked for.
pub const MOST_THREADS: usize = 16;

/// `threads` is the number of threads to work with, or `None` for one for
/// every core the system gives this program, up to [`MOST_THREADS`].
pub fn run(
    file: &Path,
    output: &Path,
    tile_size: u32,
    threads: Option<usize>,
) -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    let as_pmtiles = output
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pmtiles"));

    // The output is looked at first, before any work is done.
    let folder = if as_pmtiles {
        if output.exists() {
            return Err(format!(
                "the file {} exists: choose a new name or remove it first",
                output.display()
            )
            .into());
        }
        None
    } else {
        Some(TileFolder::create(output)?)
    };

    let reader = GeoTiffReader::open(file)?;
    let size = reader.size();
    let geo_transform = reader
        .geo_transform()
        .ok_or("the file has no georeferencing")?;
    let crs = reader.crs().ok_or("the file has no coordinate system")?;
    let source_projection = projection_for(crs)?;
    let web_mercator = WebMercator::new();

    let grid = TileGrid::new(tile_size)?;
    let pixel_size = finest_pixel_size(
        size,
        &geo_transform,
        source_projection.as_ref(),
        &web_mercator,
    )
    .ok_or("the raster's pixels cannot be measured on the web map grid")?;
    let zoom = full_detail_zoom(&grid, pixel_size)?;
    let outline = outline_bounds(
        size,
        &geo_transform,
        source_projection.as_ref(),
        &web_mercator,
    )
    .ok_or("the raster's outline cannot be placed on the web map grid")?;

    // A chart that is known by its file's name is cropped to its boundary.
    let name = name_of(file);
    let region = match vigeo_faa_charts::chart_named(&name) {
        Some(chart) => {
            eprintln!("cropped to the boundary of the chart {}", chart.name);
            Some(region_on_the_web_map(&chart.boundary, &grid)?)
        }
        None => {
            eprintln!("no boundary is known for a file named {name}: the whole raster is tiled");
            None
        }
    };
    let bounds = match &region {
        Some(region) => within_limits(outline, region)
            .ok_or("the chart's boundary leaves nothing of the raster")?,
        None => outline,
    };
    let range = grid
        .tile_range(bounds, zoom)?
        .ok_or("the raster lies outside the web map grid")?;
    let mut tiles: Vec<TileCoord> = range.tiles().collect();
    tiles.sort_by_key(|tile| tile_id(*tile));
    let min_zoom = fitting_zoom(&grid, bounds, zoom)?;

    // One thread for every core the system gives this program, unless a
    // number was asked for.
    let threads = threads
        .unwrap_or_else(|| {
            thread::available_parallelism()
                .map_or(1, usize::from)
                .min(MOST_THREADS)
        })
        .max(1);
    eprintln!(
        "{} by {} pixels of {:.1} m on the grid: zoom {zoom}, {} tiles of {tile_size} pixels to try, then the zooms down to {min_zoom}, on {threads} {}",
        size.0,
        size.1,
        pixel_size,
        tiles.len(),
        if threads == 1 { "thread" } else { "threads" }
    );

    // Every thread reads the file through a reader of its own.
    drop(reader);
    let open = || {
        let reader = GeoTiffReader::open(file).map_err(|e| e.to_string())?;
        let crs = reader.crs().ok_or("the file has no coordinate system")?;
        let projection = projection_for(crs).map_err(|e| e.to_string())?;
        Worker::new(reader, projection).map_err(|e| e.to_string())
    };
    let (counts, empty) = match folder {
        Some(folder) => cut(
            &open,
            &grid,
            &tiles,
            region.as_ref(),
            min_zoom,
            threads,
            folder,
        )?,
        None => {
            // The box the tiles cover, as longitudes and latitudes.
            let mut corners = [[bounds.min_x, bounds.min_y], [bounds.max_x, bounds.max_y]];
            web_mercator.inverse(&mut corners);
            let description = Description {
                tile_type: TileType::Png,
                bounds: Bounds::new(corners[0][0], corners[0][1], corners[1][0], corners[1][1]),
                metadata: vec![("name".to_string(), name)],
            };
            let scratch = scratch_beside(output);
            let result = File::create_new(output)
                .map_err(|e| -> Box<dyn Error> { e.into() })
                .and_then(|created| {
                    let writer = PmTilesWriter::new(BufWriter::new(created), description)?;
                    let sink = Spool::create(&scratch, writer)
                        .map_err(|e| format!("the scratch file {}: {e}", scratch.display()))?;
                    cut(
                        &open,
                        &grid,
                        &tiles,
                        region.as_ref(),
                        min_zoom,
                        threads,
                        sink,
                    )
                });
            if result.is_err() {
                // A file without its header is of no use to anyone. It was
                // made by this run, so it is this run's to remove.
                match fs::remove_file(output) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => {
                        eprintln!("vigeo: {} could not be removed: {e}", output.display());
                    }
                    _ => {}
                }
            }
            result?
        }
    };

    for (z, (tiles, bytes)) in counts.zooms.iter().rev() {
        eprintln!("zoom {z}: {tiles} tiles, {:.1} MB", *bytes as f64 / 1e6);
    }
    println!(
        "zooms {min_zoom} to {zoom}, {tile_size}-pixel tiles: {} written, {} empty and skipped, {:.1} MB, {:.1} s on {threads} {}, {:.1} MB of memory at most",
        counts.written(),
        empty + counts.empty,
        counts.bytes() as f64 / 1e6,
        started.elapsed().as_secs_f64(),
        if threads == 1 { "thread" } else { "threads" },
        memory::peak() as f64 / 1e6
    );
    Ok(())
}

/// The scratch file for a PMTiles file: beside it, with one more ending.
fn scratch_beside(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_os_string();
    name.push(".scratch");
    PathBuf::from(name)
}

/// The raster's name: its file name without the ending. The metadata gets
/// it, and a chart's boundary is looked up by it.
pub fn name_of(file: &Path) -> String {
    file.file_stem()
        .unwrap_or(file.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Makes the tiles in blocks, on `threads` threads, and writes them.
///
/// Each thread makes whole blocks with a worker of its own from `open`. The
/// blocks come back in ID order: their tiles are written as they are, and
/// the pixels of each block's own tile go into a pyramid that makes the
/// zooms below the blocks. Also says how many tiles came out blank above
/// that pyramid.
fn cut<S, K>(
    open: &(impl Fn() -> Result<Worker<S>, String> + Sync),
    grid: &TileGrid,
    tiles: &[TileCoord],
    region: Option<&Region>,
    min_zoom: u8,
    threads: usize,
    sink: K,
) -> Result<(Counts, u64), Box<dyn Error>>
where
    S: RasterSource,
    S::Error: 'static,
    K: TileSink,
    K::Error: 'static,
{
    let web_mercator = WebMercator::new();
    let mut pyramid = Pyramid::new(sink, grid.tile_size(), min_zoom);
    let mut empty = 0u64;
    if let Some(top) = tiles.first().map(|tile| tile.z()) {
        // A block's own tile is a few zooms out, and never below the lowest
        // zoom there is to make.
        let block_zoom = top.saturating_sub(BLOCK_ZOOMS).max(min_zoom).min(top);
        let blocks = blocks(tiles, block_zoom);
        in_order(
            &blocks,
            threads,
            open,
            |worker, block| {
                worker
                    .make(block, grid, &web_mercator, region)
                    .map_err(|e| e.to_string())
            },
            |made| {
                for (tile, png) in &made.tiles {
                    pyramid.write(*tile, png)?;
                }
                empty += made.empty;
                match &made.lowest {
                    Some(pixels) => pyramid.add_written(made.block, pixels),
                    None => Ok(()),
                }
            },
        )?;
    }
    Ok((pyramid.finish()?, empty))
}
