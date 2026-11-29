//! The `tile` command: a GeoTIFF cut into PNG map tiles.
//!
//! The tiles are on the web map grid, at the zoom that keeps the raster's
//! full detail. The palette is expanded to full color before the raster is
//! reprojected. Tiles that the raster does not reach are not written.
//!
//! The tiles go to a tile sink: one PMTiles file when the output's name
//! ends in `.pmtiles`, and otherwise a folder of `zoom/column/row.png`
//! files. They are cut in PMTiles tile ID order for both.

use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::Path;
use std::time::Instant;

use vigeo_core::{Bounds, GeoTransform, Projection, RasterSource, TileSink};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_format_pmtiles::{Description, PmTilesWriter, TileType};
use vigeo_format_png::encode_rgba8;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::{TileCoord, TileGrid, finest_pixel_size, full_detail_zoom, tile_id};
use vigeo_warp::{ExpandPalette, Target, outline_bounds, warp_near};

use crate::folder::TileFolder;

/// What a run did, for the summary line.
struct Counts {
    written: u64,
    empty: u64,
    bytes: u64,
}

pub fn run(file: &Path, output: &Path, tile_size: u32) -> Result<(), Box<dyn Error>> {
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
    let bounds = outline_bounds(
        size,
        &geo_transform,
        source_projection.as_ref(),
        &web_mercator,
    )
    .ok_or("the raster's outline cannot be placed on the web map grid")?;
    let range = grid
        .tile_range(bounds, zoom)?
        .ok_or("the raster lies outside the web map grid")?;
    let mut tiles: Vec<TileCoord> = range.tiles().collect();
    tiles.sort_by_key(|tile| tile_id(*tile));

    eprintln!(
        "{} by {} pixels of {:.1} m on the grid: zoom {zoom}, {} tiles of {tile_size} pixels to try",
        size.0,
        size.1,
        pixel_size,
        tiles.len()
    );

    let mut source = ExpandPalette::new(reader)?;
    let counts = match folder {
        Some(folder) => cut(
            &mut source,
            source_projection.as_ref(),
            &grid,
            &tiles,
            folder,
        )?,
        None => {
            // The box the raster covers, as longitudes and latitudes.
            let mut corners = [[bounds.min_x, bounds.min_y], [bounds.max_x, bounds.max_y]];
            web_mercator.inverse(&mut corners);
            let description = Description {
                tile_type: TileType::Png,
                bounds: Bounds::new(corners[0][0], corners[0][1], corners[1][0], corners[1][1]),
                metadata: vec![("name".to_string(), name_of(file))],
            };
            let result = File::create_new(output)
                .map_err(|e| -> Box<dyn Error> { e.into() })
                .and_then(|created| {
                    let sink = PmTilesWriter::new(BufWriter::new(created), description)?;
                    cut(&mut source, source_projection.as_ref(), &grid, &tiles, sink)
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

    println!(
        "zoom {zoom}, {tile_size}-pixel tiles: {} written, {} empty and skipped, {:.1} MB, {:.1} s",
        counts.written,
        counts.empty,
        counts.bytes as f64 / 1e6,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The raster's name for the metadata: its file name without the ending.
fn name_of(file: &Path) -> String {
    file.file_stem()
        .unwrap_or(file.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Warps and encodes each tile in turn and hands it to the sink.
fn cut<S, K>(
    source: &mut S,
    source_projection: &dyn Projection,
    grid: &TileGrid,
    tiles: &[TileCoord],
    mut sink: K,
) -> Result<Counts, Box<dyn Error>>
where
    S: RasterSource,
    S::Error: 'static,
    K: TileSink,
    K::Error: 'static,
{
    let web_mercator = WebMercator::new();
    let tile_size = grid.tile_size();
    let mut pixels = vec![0u8; tile_size as usize * tile_size as usize * 4];
    let mut counts = Counts {
        written: 0,
        empty: 0,
        bytes: 0,
    };
    for &tile in tiles {
        let tile_bounds = grid.tile_bounds(tile);
        let resolution = grid.resolution(tile.z())?;
        let target = Target {
            geo_transform: GeoTransform {
                xorig: tile_bounds.min_x,
                xscale: resolution,
                xrot: 0.0,
                yorig: tile_bounds.max_y,
                yrot: 0.0,
                yscale: -resolution,
            },
            width: tile_size,
            height: tile_size,
        };
        let filled = warp_near(
            source,
            source_projection,
            &web_mercator,
            &target,
            &mut pixels,
        )?;
        if filled == 0 {
            counts.empty += 1;
            continue;
        }
        let png = encode_rgba8(tile_size, tile_size, &pixels)?;
        sink.put_tile(tile.z(), tile.x(), tile.y(), &png)?;
        counts.written += 1;
        counts.bytes += png.len() as u64;
    }
    sink.finish()?;
    Ok(counts)
}
