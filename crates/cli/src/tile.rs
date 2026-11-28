//! The `tile` command: a GeoTIFF cut into PNG map tiles.
//!
//! The tiles are on the web map grid, at the zoom that keeps the raster's
//! full detail, and go into a folder as `zoom/column/row.png`. The palette
//! is expanded to full color before the raster is reprojected. Tiles that
//! the raster does not reach are not written.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use vigeo_core::{GeoTransform, RasterSource};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_format_png::encode_rgba8;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::{TileGrid, finest_pixel_size, full_detail_zoom};
use vigeo_warp::{ExpandPalette, Target, outline_bounds, warp_near};

pub fn run(file: &Path, folder: &Path, tile_size: u32) -> Result<(), Box<dyn Error>> {
    let started = Instant::now();

    // An old run's tiles must not be mixed with this run's.
    if folder.exists() && fs::read_dir(folder)?.next().is_some() {
        return Err(format!(
            "the folder {} is not empty: choose a new one or remove it first",
            folder.display()
        )
        .into());
    }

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
    let resolution = grid.resolution(zoom)?;

    eprintln!(
        "{} by {} pixels of {:.1} m on the grid: zoom {zoom}, {} tiles of {tile_size} pixels to try",
        size.0,
        size.1,
        pixel_size,
        range.count()
    );

    let mut source = ExpandPalette::new(reader)?;
    let mut pixels = vec![0u8; tile_size as usize * tile_size as usize * 4];
    let (mut written, mut empty, mut bytes) = (0u64, 0u64, 0u64);
    let mut column_folder = None;
    for tile in range.tiles() {
        let tile_bounds = grid.tile_bounds(tile);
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
            &mut source,
            source_projection.as_ref(),
            &web_mercator,
            &target,
            &mut pixels,
        )?;
        if filled == 0 {
            empty += 1;
            continue;
        }
        let png = encode_rgba8(tile_size, tile_size, &pixels)?;
        let directory = folder.join(tile.z().to_string()).join(tile.x().to_string());
        if column_folder.as_ref() != Some(&directory) {
            fs::create_dir_all(&directory)?;
            column_folder = Some(directory.clone());
        }
        fs::write(directory.join(format!("{}.png", tile.y())), &png)?;
        written += 1;
        bytes += png.len() as u64;
    }

    println!(
        "zoom {zoom}, {tile_size}-pixel tiles: {written} written, {empty} empty and skipped, {:.1} MB, {:.1} s",
        bytes as f64 / 1e6,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
