//! The full-detail zoom of the real Washington sectional.
//!
//! The chart is not in the repo, so this test only runs on request:
//!
//!     scripts/fetch-sample.sh
//!     cargo test --release -- --include-ignored

use std::path::PathBuf;

use vigeo_core::{GeoTransform, RasterSource};
use vigeo_format_geotiff::GeoTiffReader;
use vigeo_proj::{WebMercator, projection_for};
use vigeo_tiles::{TileGrid, finest_pixel_size, full_detail_zoom};

#[test]
#[ignore = "needs the Washington chart: run scripts/fetch-sample.sh"]
fn a_sectional_reaches_full_detail_at_zoom_11_in_the_default_tiles() {
    let chart = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/Washington/Washington SEC.tif");
    assert!(
        chart.exists(),
        "the Washington chart is not in testdata/: run scripts/fetch-sample.sh"
    );
    let reader = GeoTiffReader::open(chart).unwrap();
    let size = reader.size();
    let gt = reader.geo_transform().unwrap();
    let chart_projection = projection_for(reader.crs().unwrap()).unwrap();
    let web_mercator = WebMercator::new();

    let finest = finest_pixel_size(size, &gt, chart_projection.as_ref(), &web_mercator).unwrap();

    // The size of the single pixel at a place, for the printed summary.
    let at = |pixel: f64, line: f64| {
        let (x, y) = gt.apply(pixel, line);
        let here = GeoTransform {
            xorig: x,
            yorig: y,
            ..gt
        };
        finest_pixel_size((1, 1), &here, chart_projection.as_ref(), &web_mercator).unwrap()
    };
    let (w, h) = (f64::from(size.0 - 1), f64::from(size.1 - 1));
    println!(
        "Washington pixel size on the web map grid: finest {finest:.3} m; top left {:.3}, top right {:.3}, center {:.3}, bottom left {:.3}, bottom right {:.3}",
        at(0.0, 0.0),
        at(w, 0.0),
        at(w / 2.0, h / 2.0),
        at(0.0, h),
        at(w, h)
    );

    // The chart's own pixels are 42.3 m. Web Mercator stretches them by
    // about 1.23 at the chart's south edge and 1.31 at its north edge.
    assert!((50.0..56.0).contains(&finest), "{finest}");
    assert_eq!(full_detail_zoom(&TileGrid::default(), finest), Ok(11));
    assert_eq!(
        full_detail_zoom(&TileGrid::new(512).unwrap(), finest),
        Ok(11)
    );
    // Tiles of 256 pixels reach it one zoom later.
    assert_eq!(
        full_detail_zoom(&TileGrid::new(256).unwrap(), finest),
        Ok(12)
    );
}
