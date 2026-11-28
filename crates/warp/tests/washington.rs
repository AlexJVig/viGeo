//! The warp on the real Washington sectional, at twelve airports.
//!
//! For the tile pixel that holds each airport, the warp must deliver the
//! color of the source pixel that the chart's own georeferencing puts under
//! that tile pixel's center. The expected color is found here one point at
//! a time, with a second reader and the color table read directly, so that
//! the warp's windows and offsets are checked against something simpler.
//!
//! Whether an airport's symbol is drawn at that place is checked by eye in
//! the viewer. The chart is not in the repo, so this test only runs on
//! request:
//!
//!     scripts/fetch-sample.sh
//!     cargo test --release -- --include-ignored

use std::path::PathBuf;

use vigeo_core::{GeoTransform, Projection, RasterSource, Window};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::TileGrid;
use vigeo_warp::{ExpandPalette, Target, warp_near};

/// Airport reference points from the FAA's airport data pages
/// (nfdc.faa.gov), data effective 11/26/2026 to 12/24/2026: longitude, then
/// latitude. The FAA lists LNS and MDT under the New York sectional, but the
/// Washington chart shows them too, in its northern strip.
const AIRPORTS: [(&str, f64, f64); 12] = [
    ("GAI", -77.166000, 39.168333),
    ("DMW", -77.007667, 39.608278),
    ("FDK", -77.374732, 39.417021),
    ("LNS", -76.294361, 40.122361),
    ("MDT", -76.762619, 40.193192),
    ("ESN", -76.068990, 38.804160),
    ("DCA", -77.037721, 38.851440),
    ("IAD", -77.459929, 38.947456),
    ("BWI", -76.668991, 39.175728),
    ("ORF", -76.198865, 36.895631),
    ("ACY", -74.577155, 39.457576),
    ("CHO", -78.452344, 38.139643),
];

const ZOOM: u8 = 12;
const TILE: u32 = 256;

fn chart() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/Washington");
    let chart = dir.join("Washington SEC.tif");
    assert!(
        chart.exists(),
        "the Washington chart is not in testdata/: run scripts/fetch-sample.sh"
    );
    chart
}

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn airports_get_the_pixel_the_georeferencing_puts_there() {
    let mut check = GeoTiffReader::open(chart()).unwrap();
    let reader = GeoTiffReader::open(chart()).unwrap();
    let chart_projection = projection_for(reader.crs().unwrap()).unwrap();
    let to_pixel = reader.geo_transform().unwrap().invert().unwrap();
    let colors = reader.color_table().unwrap().clone();
    let web_mercator = WebMercator::new();
    let grid = TileGrid::new(TILE).unwrap();
    let resolution = grid.resolution(ZOOM).unwrap();
    let mut source = ExpandPalette::new(reader).unwrap();

    for (name, longitude, latitude) in AIRPORTS {
        // The tile, and the pixel in it, that hold the airport.
        let mut at = [[longitude, latitude]];
        web_mercator.forward(&mut at);
        let tile = grid.tile_at(at[0][0], at[0][1], ZOOM).unwrap().unwrap();
        let bounds = grid.tile_bounds(tile);
        let pixel = ((at[0][0] - bounds.min_x) / resolution).floor();
        let line = ((bounds.max_y - at[0][1]) / resolution).floor();

        let target = Target {
            geo_transform: GeoTransform {
                xorig: bounds.min_x,
                xscale: resolution,
                xrot: 0.0,
                yorig: bounds.max_y,
                yrot: 0.0,
                yscale: -resolution,
            },
            width: TILE,
            height: TILE,
        };
        let mut tile_pixels = vec![0u8; (TILE * TILE * 4) as usize];
        let filled = warp_near(
            &mut source,
            chart_projection.as_ref(),
            &web_mercator,
            &target,
            &mut tile_pixels,
        )
        .unwrap();
        assert_eq!(
            filled,
            u64::from(TILE * TILE),
            "{name}: its tile is not full"
        );
        let offset = (line as usize * TILE as usize + pixel as usize) * 4;
        let got = &tile_pixels[offset..offset + 4];

        // The same tile pixel's center, taken to the chart on its own.
        let mut center = [[
            bounds.min_x + (pixel + 0.5) * resolution,
            bounds.max_y - (line + 0.5) * resolution,
        ]];
        web_mercator.inverse(&mut center);
        chart_projection.forward(&mut center);
        let (source_pixel, source_line) = to_pixel.apply(center[0][0], center[0][1]);
        let mut index = [0u8; 1];
        check
            .read_window(
                Window::new(
                    source_pixel.floor() as u32,
                    source_line.floor() as u32,
                    1,
                    1,
                ),
                &mut index,
            )
            .unwrap();
        let expected = colors.entries[usize::from(index[0])];
        assert_eq!(got, expected, "{name}");
        assert_eq!(got[3], 255, "{name}: the airport is not on the chart");

        // The airport itself is within one source pixel of that pixel.
        let mut airport = [[longitude, latitude]];
        chart_projection.forward(&mut airport);
        let (airport_pixel, airport_line) = to_pixel.apply(airport[0][0], airport[0][1]);
        assert!(
            (airport_pixel - source_pixel).abs() < 1.0 && (airport_line - source_line).abs() < 1.0,
            "{name}: {airport_pixel} {airport_line} against {source_pixel} {source_line}"
        );
        println!(
            "{name}: tile {}/{}/{}, pixel {pixel} {line}, chart pixel {:.1} {:.1}",
            tile.z(),
            tile.x(),
            tile.y(),
            airport_pixel,
            airport_line
        );
    }
}
