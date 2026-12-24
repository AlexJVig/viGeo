//! The `tile` command: a GeoTIFF cut into PNG map tiles.
//!
//! The tiles are on the web map grid. The top zoom is the one that keeps
//! the raster's full detail: the palette is expanded to full color, and the
//! raster is reprojected into each tile. Every zoom below it is made from
//! the zoom above by averaging, down to the zoom at which the whole raster
//! fits in one tile. Tiles that the raster does not reach are not written.
//!
//! The highest zoom that is written can be set below the top one. The zooms
//! above it are made all the same, for the averaging, but their tiles are not
//! encoded and not written. The tiles that are written are the same bytes as
//! without it.
//!
//! A chart that `vigeo-faa-charts` knows by its file's name is cropped to
//! its main body: a pixel of the top zoom is kept when its center lies
//! inside the chart's boundary, and is transparent otherwise. If the file
//! is not the sheet that the boundary was measured on, a notice says so, and
//! the chart is cropped all the same. Any other raster of bytes is tiled
//! whole. A file of floats, such as an elevation file, is not a chart and is
//! refused.
//!
//! A raster that crosses the 180 degree meridian has a box on the web map
//! that runs past its east edge, and is made in two layers: the part west of
//! the meridian as it is, and the part east of it moved back onto the map.
//! The projection math wraps longitudes, so each part is tiled like any
//! raster. Such a raster is not merged with others.
//!
//! Several rasters are merged into one set of tiles. Each is reprojected and
//! cropped by itself. Where they overlap, a pixel of the top zoom comes from
//! one of them, the one named last that has it, and nothing is mixed. The
//! lower zooms are averaged from the merged top zoom.
//!
//! Rasters whose full detail is at different zooms are joined at the finest
//! of them. A coarser raster is reprojected and cropped at its own zoom, as
//! it would be alone, and each of its pixels is repeated, 2 by 2 for each
//! zoom between the two. Such a run writes no tile of repeated pixels:
//! `--max-zoom` must be given, no higher than the lowest of the rasters'
//! zooms. A block of tiles is made at the finest zoom of the rasters that
//! reach it.
//!
//! The tiles go to a tile sink: one PMTiles file when the output's name
//! ends in `.pmtiles`, and otherwise a folder of `zoom/column/row.png`
//! files. The top zoom is cut in PMTiles tile ID order, which lets the
//! lower zooms be built along the way. A PMTiles file wants all its tiles
//! in that order, low zooms first, so on their way to it the tiles wait in
//! a scratch file beside it.
//!
//! The work is shared out in blocks of tiles of the top zoom, as many as fit
//! in 2048 pixels a side and at most 8 by 8: 8 by 8 tiles of 256 pixels, 4
//! by 4 of 512. Each thread makes whole blocks, down to the block's own
//! tile, and the blocks are taken in ID order by one thread, which writes
//! them and makes the last few zooms. So the output is the same bytes
//! whatever the number of threads, and whatever the size of the blocks.
//!
//! A thread reads each raster through a reader of its own, and keeps only
//! the readers of the rasters that reach the block it is making. So the
//! memory that a thread holds hardly grows with the number of rasters.

use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Instant;

use vigeo_core::{Bounds, DataType, GeoTransform, Projection, RasterSource, TileSink};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_format_pmtiles::{Description, PmTilesWriter, TileType};
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::{TileCoord, TileGrid, finest_pixel_size, fitting_zoom, full_detail_zoom};
use vigeo_warp::{Region, outline_bounds_wrapping};

use crate::block::{Block, Layer, Opened, Worker, block_zooms, blocks_of_rasters};
use crate::crop::{moved, region_on_the_web_map, within_limits};
use crate::folder::TileFolder;
use crate::memory;
use crate::ordered::in_order;
use crate::pyramid::{Counts, Pyramid};
use crate::sheet;
use crate::spool::Spool;

/// The most threads the program takes by itself, for a tile size. It is 16
/// for tiles of up to 256 pixels, and half as many each time the side of a
/// tile doubles: 8 for 512, and never fewer than one. A thread holds about
/// 11 MB with tiles of 256 pixels and about 21 MB with 512. With this many a
/// sectional stays under the memory budget of 256 MB on any machine at those
/// two sizes. More are taken only when they are asked for.
pub fn most_threads(tile_size: u32) -> usize {
    (16 * 256 / (tile_size.max(1) as usize)).clamp(1, 16)
}

/// What is found out about one raster before any tile is made.
struct Found {
    /// Its file's name without the ending.
    name: String,
    size: (u32, u32),
    /// The size of its smallest pixel on the grid, in metres.
    pixel_size: f64,
    /// Its full-detail zoom.
    zoom: u8,
    /// Its tiles of that zoom.
    tiles: Vec<TileCoord>,
    /// The box that holds what is left of it. It runs past the web map's
    /// east edge for a raster that crosses the 180 degree meridian.
    bounds: Bounds,
    /// What it is cropped to, and the box on the web map that holds what is
    /// left of it: one layer, or two for a raster that crosses the 180
    /// degree meridian.
    layers: Vec<Layer>,
    /// Whether the raster crosses the 180 degree meridian.
    crosses: bool,
}

/// The web map's whole box.
fn world_of(grid: &TileGrid) -> Bounds {
    grid.tile_bounds(TileCoord::new(0, 0, 0).expect("the first tile exists"))
}

/// The box a raster covers on the web map. For a raster that crosses the 180
/// degree meridian it runs past the east edge, and the second thing given is
/// the x of its middle, to place a boundary around. `None` when the raster's
/// outline cannot be placed.
pub fn outline_on_the_web_map(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    projection: &dyn Projection,
    grid: &TileGrid,
) -> Option<(Bounds, Option<f64>)> {
    let world = world_of(grid);
    let width = world.max_x - world.min_x;
    let outline =
        outline_bounds_wrapping(size, geo_transform, projection, &WebMercator::new(), width)?;
    let past = outline.max_x > world.max_x;
    Some((outline, past.then(|| (outline.min_x + outline.max_x) / 2.0)))
}

/// The layers of a raster whose box, after the crop, is `bounds` on the web
/// map `world`. A raster that crosses the 180 degree meridian has a box that
/// runs past the map's east edge. It is cut there into the part before the
/// edge as it is, and the part after it, moved back by a width of the map.
/// A part that has nothing in it is left out.
fn layers_of(region: Option<Region>, bounds: Bounds, world: Bounds, zoom: u8) -> Vec<Layer> {
    if bounds.max_x <= world.max_x {
        return vec![Layer {
            region,
            bounds,
            zoom,
        }];
    }
    let width = world.max_x - world.min_x;
    let before = Bounds::new(bounds.min_x, bounds.min_y, world.max_x, bounds.max_y);
    let after = Bounds::new(
        (bounds.min_x - width).max(world.min_x),
        bounds.min_y,
        bounds.max_x - width,
        bounds.max_y,
    );
    let mut layers = Vec::with_capacity(2);
    if before.min_x < before.max_x {
        layers.push(Layer {
            region: region.clone(),
            bounds: before,
            zoom,
        });
    }
    if after.min_x < after.max_x {
        layers.push(Layer {
            region: region.map(|region| moved(&region, -width)),
            bounds: after,
            zoom,
        });
    }
    layers
}

/// Opens a raster and places it on the grid.
fn look_at(file: &Path, grid: &TileGrid) -> Result<Found, Box<dyn Error>> {
    let reader = GeoTiffReader::open(file)?;
    // An elevation file is read, but it is no chart.
    if reader.data_type() == DataType::Float32 {
        return Err("the file holds 32-bit float samples, and only charts are tiled".into());
    }
    let size = reader.size();
    let geo_transform = reader
        .geo_transform()
        .ok_or("the file has no georeferencing")?;
    let crs = reader.crs().ok_or("the file has no coordinate system")?;
    let source_projection = projection_for(crs)?;
    let web_mercator = WebMercator::new();

    let pixel_size = finest_pixel_size(
        size,
        &geo_transform,
        source_projection.as_ref(),
        &web_mercator,
    )
    .ok_or("the raster's pixels cannot be measured on the web map grid")?;
    let zoom = full_detail_zoom(grid, pixel_size)?;
    let (outline, around) =
        outline_on_the_web_map(size, &geo_transform, source_projection.as_ref(), grid)
            .ok_or("the raster's outline cannot be placed on the web map grid")?;

    // A chart that is known by its file's name is cropped to its boundary.
    let name = name_of(file);
    let region = match vigeo_faa_charts::chart_named(&name) {
        Some(chart) => {
            eprintln!("cropped to the boundary of the chart {}", chart.name);
            // The boundary was measured on one edition's file. A file of
            // another sheet is cropped all the same, and the notice says so.
            if let Some(measured) = &chart.sheet {
                let found = sheet::measure(size, &geo_transform, source_projection.as_ref());
                let file = file.display().to_string();
                if let Some(notice) = sheet::notice(&file, &chart.name, measured, &found) {
                    eprintln!("{notice}");
                }
            }
            Some(region_on_the_web_map(&chart.boundary, grid, around)?)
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

    let world = world_of(grid);
    let crosses = bounds.max_x > world.max_x;
    let layers = layers_of(region, bounds, world, zoom);
    let mut tiles = Vec::new();
    for layer in &layers {
        if let Some(range) = grid.tile_range(layer.bounds, zoom)? {
            tiles.extend(range.tiles());
        }
    }
    if tiles.is_empty() {
        return Err("the raster lies outside the web map grid".into());
    }
    Ok(Found {
        name,
        size,
        pixel_size,
        zoom,
        tiles,
        bounds,
        layers,
        crosses,
    })
}

/// The highest zoom to write, of a run whose zooms are `lowest` to `top`: the
/// one that was asked for, or else the top one. A zoom that is not one of the
/// run's is refused.
fn highest_written(asked: Option<u8>, lowest: u8, top: u8) -> Result<u8, String> {
    match asked {
        Some(zoom) if zoom > top => Err(format!(
            "the full detail is at zoom {top}: --max-zoom cannot be above it"
        )),
        Some(zoom) if zoom < lowest => Err(format!(
            "the lowest zoom is {lowest}: --max-zoom cannot be below it"
        )),
        Some(zoom) => Ok(zoom),
        None => Ok(top),
    }
}

/// `files` are the rasters, of which a later one lies over an earlier one.
/// `max_zoom` is the highest zoom to write, or `None` for the rasters' own
/// full-detail zoom.
/// `threads` is the number of threads to work with, or `None` for one for
/// every core the system gives this program, up to [`most_threads`].
/// `texts` are more for a PMTiles file's metadata, after the name: keys and
/// their texts, in order. A folder of tiles has no place for them.
pub fn run(
    files: &[&Path],
    output: &Path,
    tile_size: u32,
    max_zoom: Option<u8>,
    threads: Option<usize>,
    texts: &[(&str, &str)],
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
        if let Some((key, _)) = texts.first() {
            return Err(format!(
                "a folder of tiles has no metadata for the {key}: name an output that ends in .pmtiles"
            )
            .into());
        }
        Some(TileFolder::create(output)?)
    };

    // With several rasters, what goes wrong with one is told with its name.
    let several = files.len() > 1;
    let about = |file: &Path, e: Box<dyn Error>| -> Box<dyn Error> {
        if several {
            format!("{}: {e}", file.display()).into()
        } else {
            e
        }
    };
    let grid = TileGrid::new(tile_size)?;
    let web_mercator = WebMercator::new();
    let mut found = Vec::with_capacity(files.len());
    for file in files {
        found.push(look_at(file, &grid).map_err(|e| about(file, e))?);
    }
    let Some(first) = found.first() else {
        return Err("no raster was named".into());
    };

    // A raster across the 180 degree meridian has a box of its own kind.
    if several && let Some(crossing) = found.iter().find(|raster| raster.crosses) {
        return Err(format!(
            "{} crosses the 180° meridian and cannot be merged with other rasters",
            crossing.name
        )
        .into());
    }

    // The finest and the coarsest full-detail zoom of the rasters. They are
    // one zoom for rasters of one scale.
    let finest = found
        .iter()
        .map(|raster| raster.zoom)
        .fold(first.zoom, u8::max);
    let coarsest = found
        .iter()
        .map(|raster| raster.zoom)
        .fold(first.zoom, u8::min);
    // Rasters of different scales are joined at the finest zoom, where a
    // coarser one's pixels are repeated. Such a tile is never written.
    if finest > coarsest && max_zoom.is_none_or(|zoom| zoom > coarsest) {
        // The first raster of each of the two zooms, in the order given.
        let at = |zoom| found.iter().position(|raster| raster.zoom == zoom);
        let (mut one, mut other) = (at(finest), at(coarsest));
        if one > other {
            (one, other) = (other, one);
        }
        let named = |at: Option<usize>| {
            at.map(|at| (found[at].name.as_str(), found[at].zoom))
                .unwrap_or_default()
        };
        let ((one, one_zoom), (other, other_zoom)) = (named(one), named(other));
        return Err(format!(
            "{one} has its full detail at zoom {one_zoom} and {other} at zoom {other_zoom}: rasters of different scales are merged only up to zoom {coarsest}, so --max-zoom {coarsest} or lower is to be given"
        )
        .into());
    }
    // The box is the one around all.
    let bounds = found
        .iter()
        .map(|raster| raster.bounds)
        .reduce(|a, b| {
            Bounds::new(
                a.min_x.min(b.min_x),
                a.min_y.min(b.min_y),
                a.max_x.max(b.max_x),
                a.max_y.max(b.max_y),
            )
        })
        .unwrap_or(first.bounds);
    // The lowest zoom is never above a raster's own.
    let min_zoom = fitting_zoom(&grid, bounds, coarsest)?;
    let max_zoom = highest_written(max_zoom, min_zoom, coarsest)?;

    // A block's own tile is a few zooms out from the finest zoom, as many as
    // the tile size allows, and never below the lowest zoom there is to make.
    let block_zoom = finest
        .saturating_sub(block_zooms(grid.tile_size()))
        .max(min_zoom)
        .min(finest);
    let rasters: Vec<&[TileCoord]> = found.iter().map(|raster| raster.tiles.as_slice()).collect();
    let blocks = blocks_of_rasters(&rasters, block_zoom);
    drop(rasters);
    // Every tile that is to be tried, each at its block's zoom.
    let to_try: usize = blocks.iter().map(|block| block.top.len()).sum();

    // One thread for every core the system gives this program, unless a
    // number was asked for.
    let threads = threads
        .unwrap_or_else(|| {
            thread::available_parallelism()
                .map_or(1, usize::from)
                .min(most_threads(tile_size))
        })
        .max(1);
    let on_the_grid = |raster: &Found| {
        format!(
            "{} by {} pixels of {:.1} m on the grid",
            raster.size.0, raster.size.1, raster.pixel_size
        )
    };
    let top_zooms = if finest == coarsest {
        format!("zoom {finest}")
    } else {
        format!("zooms {coarsest} to {finest}")
    };
    let to_do = format!(
        "{top_zooms}, {to_try} tiles of {tile_size} pixels to try, then the zooms down to {min_zoom}, on {threads} {}",
        if threads == 1 { "thread" } else { "threads" }
    );
    if several {
        for raster in &found {
            eprintln!("{}: {}", raster.name, on_the_grid(raster));
        }
        eprintln!("{to_do}");
    } else {
        eprintln!("{}: {to_do}", on_the_grid(first));
    }
    let name = found
        .iter()
        .map(|raster| raster.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    // Each layer has a source of its own, so a file that is cut in two at
    // the 180 degree meridian is opened twice.
    let layer_files: Vec<&Path> = files
        .iter()
        .zip(&found)
        .flat_map(|(file, raster)| vec![*file; raster.layers.len()])
        .collect();
    let layers: Vec<Layer> = found.into_iter().flat_map(|raster| raster.layers).collect();

    // Every thread reads a file through a reader of its own. It opens the
    // reader when one of its blocks reaches the file's layer.
    let open = |layer: usize| {
        let file = layer_files[layer];
        let source = || {
            let reader = GeoTiffReader::open(file).map_err(|e| e.to_string())?;
            let crs = reader.crs().ok_or("the file has no coordinate system")?;
            let projection = projection_for(crs).map_err(|e| e.to_string())?;
            Ok((reader, projection))
        };
        source().map_err(|e: String| {
            if several {
                format!("{}: {e}", file.display())
            } else {
                e
            }
        })
    };
    let written = min_zoom..=max_zoom;
    let (counts, empty) = match folder {
        Some(folder) => cut(&open, &grid, &blocks, &layers, written, threads, folder)?,
        None => {
            // The box the tiles cover, as longitudes and latitudes.
            let mut corners = [[bounds.min_x, bounds.min_y], [bounds.max_x, bounds.max_y]];
            web_mercator.inverse(&mut corners);
            let description = Description {
                tile_type: TileType::Png,
                bounds: Bounds::new(corners[0][0], corners[0][1], corners[1][0], corners[1][1]),
                metadata: [("name", name.as_str())]
                    .iter()
                    .chain(texts)
                    .map(|(key, text)| (key.to_string(), text.to_string()))
                    .collect(),
            };
            let scratch = scratch_beside(output);
            let result = File::create_new(output)
                .map_err(|e| -> Box<dyn Error> { e.into() })
                .and_then(|created| {
                    let writer = PmTilesWriter::new(BufWriter::new(created), description)?;
                    let sink = Spool::create(&scratch, writer)
                        .map_err(|e| format!("the scratch file {}: {e}", scratch.display()))?;
                    cut(&open, &grid, &blocks, &layers, written, threads, sink)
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
        "zooms {min_zoom} to {max_zoom}, {tile_size}-pixel tiles: {} written, {} empty and skipped, {:.1} MB, {:.1} s on {threads} {}, {:.1} MB of memory at most",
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

/// A raster's name: its file name without the ending. The metadata gets
/// it, and a chart's boundary is looked up by it.
pub fn name_of(file: &Path) -> String {
    file.file_stem()
        .unwrap_or(file.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Makes the tiles in blocks, on `threads` threads, and writes them.
///
/// Each thread makes whole blocks with a worker of its own, which opens the
/// rasters it needs with `open`, by their places in `layers`. The blocks
/// come back in ID order: their tiles are written as they are, and the
/// pixels of each block's own tile go into a pyramid that makes the zooms
/// below the blocks. Also says how many tiles came out blank above that
/// pyramid.
///
/// `zooms` are the zooms that are written: from the lowest one there is to
/// make up to the highest one that is wanted. The zooms above them are made
/// all the same.
fn cut<S, K>(
    open: &(impl Fn(usize) -> Result<Opened<S>, String> + Sync),
    grid: &TileGrid,
    blocks: &[Block],
    layers: &[Layer],
    zooms: RangeInclusive<u8>,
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
    let (min_zoom, max_zoom) = zooms.into_inner();
    let mut pyramid = Pyramid::new(sink, grid.tile_size(), min_zoom).writing_up_to(max_zoom);
    let mut empty = 0u64;
    in_order(
        blocks,
        threads,
        || Ok(Worker::new(layers.len()).writing_up_to(max_zoom)),
        |worker, block| {
            worker
                .make(block, grid, &web_mercator, layers, open)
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
    Ok((pyramid.finish()?, empty))
}

#[cfg(test)]
mod tests {
    use vigeo_core::Bounds;
    use vigeo_faa_charts::Boundary;
    use vigeo_tiles::TileGrid;
    use vigeo_warp::Region;

    use super::{highest_written, layers_of, most_threads, world_of};
    use crate::crop::{region_on_the_web_map, within_limits};

    #[test]
    fn the_most_threads_halve_each_time_the_side_of_a_tile_doubles() {
        // Up to 256 pixels the most is 16, and it is 8 for 512.
        for tile_size in [1, 64, 128, 256] {
            assert_eq!(most_threads(tile_size), 16, "{tile_size}");
        }
        assert_eq!(most_threads(512), 8);
        assert_eq!(most_threads(1024), 4);
        assert_eq!(most_threads(2048), 2);
        assert_eq!(most_threads(4096), 1);
        // Never fewer than one, however large the tile.
        assert_eq!(most_threads(8192), 1);
        assert_eq!(most_threads(u32::MAX), 1);
        // Between two sizes of a power of two, 16 * 256 over the size, down.
        assert_eq!(most_threads(257), 15);
        assert_eq!(most_threads(300), 13);
        assert_eq!(most_threads(511), 8);
        assert_eq!(most_threads(513), 7);
        // A tile size of nothing is refused before threads are counted. It
        // is not a division by zero here all the same.
        assert_eq!(most_threads(0), 16);
    }

    #[test]
    fn the_highest_zoom_written_is_one_of_the_runs_zooms() {
        // With none asked for it is the top one.
        assert_eq!(highest_written(None, 5, 11), Ok(11));
        for zoom in [5, 8, 11] {
            assert_eq!(highest_written(Some(zoom), 5, 11), Ok(zoom));
        }
        for zoom in [12, u8::MAX] {
            assert_eq!(
                highest_written(Some(zoom), 5, 11),
                Err("the full detail is at zoom 11: --max-zoom cannot be above it".to_string())
            );
        }
        for zoom in [0, 4] {
            assert_eq!(
                highest_written(Some(zoom), 5, 11),
                Err("the lowest zoom is 5: --max-zoom cannot be below it".to_string())
            );
        }
    }

    #[test]
    fn a_raster_that_stays_on_the_web_map_is_one_layer() {
        let world = world_of(&TileGrid::default());
        let bounds = Bounds::new(-8_794_239.0, 4_300_621.0, -8_132_701.0, 4_548_196.0);
        let layers = layers_of(None, bounds, world, 11);
        assert_eq!(layers.len(), 1);
        assert_eq!((layers[0].bounds, layers[0].region.clone()), (bounds, None));
        assert_eq!(layers[0].zoom, 11);
        // Even one that reaches the east edge and no farther.
        let bounds = Bounds::new(19_000_000.0, 0.0, world.max_x, 1000.0);
        assert_eq!(layers_of(None, bounds, world, 11)[0].bounds, bounds);
    }

    #[test]
    fn a_raster_across_the_meridian_is_two_layers_each_on_the_web_map() {
        let grid = TileGrid::default();
        let world = world_of(&grid);
        let width = world.max_x - world.min_x;
        // The box of the Western Aleutian Islands' east sheet, which runs
        // past the east edge, and a boundary with a cut-out across the
        // meridian.
        let outline = Bounds::new(19_721_272.0, 6_577_991.0, 20_889_053.0, 7_036_322.0);
        let boundary = Boundary {
            west: Some(178.0),
            south: Some(51.0),
            cutouts: vec![vec![
                [179.0, 52.0],
                [-179.0, 52.0],
                [-179.0, 53.0],
                [179.0, 53.0],
            ]],
            ..Boundary::default()
        };
        let around = Some((outline.min_x + outline.max_x) / 2.0);
        let region = region_on_the_web_map(&boundary, &grid, around).unwrap();
        let bounds = within_limits(outline, &region).unwrap();
        assert_eq!(bounds.max_x, outline.max_x);
        assert!(bounds.min_x > outline.min_x);

        let layers = layers_of(Some(region.clone()), bounds, world, 11);
        assert_eq!(layers.len(), 2);
        assert!(layers.iter().all(|layer| layer.zoom == 11));
        // The part before the meridian lies as it is, up to the edge.
        assert_eq!(
            layers[0].bounds,
            Bounds::new(bounds.min_x, bounds.min_y, world.max_x, bounds.max_y)
        );
        assert_eq!(layers[0].region.as_ref(), Some(&region));
        // The part after it starts at the west edge and ends where the box
        // does, a width of the web map back. Its region went back too.
        assert_eq!(layers[1].bounds.min_x, world.min_x);
        assert_eq!(layers[1].bounds.max_x, bounds.max_x - width);
        let back: &Region = layers[1].region.as_ref().unwrap();
        assert_eq!(back.limits.max_x, region.limits.max_x - width);
        assert_eq!(back.holes[0][1][0], region.holes[0][1][0] - width);
        // The cut-out's two corners east of the meridian now lie on the web
        // map, where the chart's pixels of that side are.
        assert!(back.holes[0][1][0] < -19_000_000.0);
        assert!(back.holes[0][1][0] > world.min_x);
    }

    #[test]
    fn a_part_with_nothing_in_it_is_left_out() {
        let world = world_of(&TileGrid::default());
        let width = world.max_x - world.min_x;
        // Only just past the edge: the part before it is all there is.
        let bounds = Bounds::new(19_000_000.0, 0.0, world.max_x, 1000.0);
        assert_eq!(layers_of(None, bounds, world, 11).len(), 1);
        // Wholly past the edge, as a limit on the far side of the meridian
        // leaves it: the part after the meridian only, which starts where
        // the box does and not at the west edge.
        let bounds = Bounds::new(world.max_x + 5000.0, 0.0, world.max_x + 9000.0, 1000.0);
        let layers = layers_of(None, bounds, world, 11);
        assert_eq!(layers.len(), 1);
        assert_eq!(
            layers[0].bounds,
            Bounds::new(
                world.max_x + 5000.0 - width,
                0.0,
                world.max_x + 9000.0 - width,
                1000.0
            )
        );
    }
}
