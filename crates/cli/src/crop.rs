//! A chart's crop boundary, placed on the web map.
//!
//! A boundary is given as longitudes and latitudes. On the web map, lines
//! of longitude and latitude are straight and run along the grid, so the
//! boundary's limits become a box there. A cut-out's corners are placed
//! one by one, and its sides run straight between them on the web map.
//!
//! A cut-out may reach past the limits, as one for blank paper along a
//! sheet's edge does. The region does not mind: a position is inside when
//! it is within the limits, within the body if the boundary has one, and in
//! no cut-out. A body is placed like a cut-out, corner by corner.

use vigeo_core::{Bounds, Projection};
use vigeo_faa_charts::Boundary;
use vigeo_proj::WebMercator;
use vigeo_tiles::{TileCoord, TileGrid};
use vigeo_warp::Region;

/// The region of the web map that a boundary keeps. A side with no limit
/// runs to the edge of the web map.
pub fn region_on_the_web_map(boundary: &Boundary, grid: &TileGrid) -> Result<Region, String> {
    let web_mercator = WebMercator::new();
    let place = |longitude: f64, latitude: f64| {
        let mut point = [[longitude, latitude]];
        web_mercator.forward(&mut point);
        point[0]
    };
    let world = grid.tile_bounds(TileCoord::new(0, 0, 0).map_err(|e| e.to_string())?);
    let limits = Bounds::new(
        boundary
            .west
            .map_or(world.min_x, |west| place(west, 0.0)[0]),
        boundary
            .south
            .map_or(world.min_y, |south| place(0.0, south)[1]),
        boundary
            .east
            .map_or(world.max_x, |east| place(east, 0.0)[0]),
        boundary
            .north
            .map_or(world.max_y, |north| place(0.0, north)[1]),
    );
    let holes: Vec<Vec<[f64; 2]>> = boundary
        .cutouts
        .iter()
        .map(|corners| {
            let mut corners = corners.clone();
            web_mercator.forward(&mut corners);
            corners
        })
        .collect();

    let body = boundary.body.as_ref().map(|corners| {
        let mut corners = corners.clone();
        web_mercator.forward(&mut corners);
        corners
    });
    let numbers = [limits.min_x, limits.min_y, limits.max_x, limits.max_y]
        .into_iter()
        .chain(holes.iter().chain(&body).flatten().flatten().copied());
    if !numbers.into_iter().all(f64::is_finite) {
        return Err("the chart's boundary cannot be placed on the web map".to_string());
    }
    let on_the_map = |corner: &[f64; 2]| {
        corner[0] > world.min_x
            && corner[0] < world.max_x
            && corner[1] > world.min_y
            && corner[1] < world.max_y
    };
    if !holes.iter().chain(&body).flatten().all(on_the_map) {
        return Err(
            "a cut-out or the body of the chart's boundary reaches off the web map".to_string(),
        );
    }
    Ok(Region {
        limits,
        body,
        holes,
    })
}

/// The part of a box that lies within a region's limits and, if the region
/// has a body, within the box around the body. `None` when there is none.
pub fn within_limits(bounds: Bounds, region: &Region) -> Option<Bounds> {
    let limits = &region.limits;
    let mut part = Bounds::new(
        bounds.min_x.max(limits.min_x),
        bounds.min_y.max(limits.min_y),
        bounds.max_x.min(limits.max_x),
        bounds.max_y.min(limits.max_y),
    );
    if let Some(body) = &region.body {
        let least = |axis: usize| body.iter().map(|c| c[axis]).fold(f64::INFINITY, f64::min);
        let most = |axis: usize| {
            body.iter()
                .map(|c| c[axis])
                .fold(f64::NEG_INFINITY, f64::max)
        };
        part = Bounds::new(
            part.min_x.max(least(0)),
            part.min_y.max(least(1)),
            part.max_x.min(most(0)),
            part.max_y.min(most(1)),
        );
    }
    (part.min_x < part.max_x && part.min_y < part.max_y).then_some(part)
}

/// A region as polygons in well-known text. A position is in the region
/// when it is inside every one of them: the first is the box of the limits,
/// the next is the body if there is one, and each of the others is the
/// whole web map with one hole in it.
///
/// One polygon with every hole in it would say the same only while each
/// hole lies inside the box, and a program that is handed a polygon may
/// refuse one whose hole does not.
///
/// The numbers are written so that they read back as the very same values.
pub fn well_known_texts(region: &Region, grid: &TileGrid) -> Result<Vec<String>, String> {
    let ring = |corners: &[[f64; 2]]| {
        let mut text = String::from("(");
        // A ring ends where it began.
        for [x, y] in corners.iter().chain(corners.first()) {
            if text.len() > 1 {
                text.push_str(", ");
            }
            text.push_str(&format!("{x} {y}"));
        }
        text.push(')');
        text
    };
    let corners_of = |bounds: &Bounds| {
        [
            [bounds.min_x, bounds.min_y],
            [bounds.max_x, bounds.min_y],
            [bounds.max_x, bounds.max_y],
            [bounds.min_x, bounds.max_y],
        ]
    };
    let world = grid.tile_bounds(TileCoord::new(0, 0, 0).map_err(|e| e.to_string())?);
    let mut polygons = vec![format!("POLYGON ({})", ring(&corners_of(&region.limits)))];
    if let Some(body) = &region.body {
        polygons.push(format!("POLYGON ({})", ring(body)));
    }
    for hole in &region.holes {
        polygons.push(format!(
            "POLYGON ({}, {})",
            ring(&corners_of(&world)),
            ring(hole)
        ));
    }
    Ok(polygons)
}

#[cfg(test)]
mod tests {
    use vigeo_core::Bounds;
    use vigeo_faa_charts::Boundary;
    use vigeo_tiles::TileGrid;
    use vigeo_warp::Region;

    use super::{region_on_the_web_map, well_known_texts, within_limits};

    /// Half the equator on the web map, as GDAL has it.
    const EDGE: f64 = 20037508.342789244;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn limits_and_corners_land_where_proj_puts_them() {
        // PROJ 9.8.1's "proj +proj=webmerc +ellps=WGS84" gives, for the
        // Washington sectional's limits and the first corner of its
        // cut-out:
        //   -79 36            -8794239.772668611 4300621.372044271
        //   -73.0573 37.7786  -8132701.434731425 4548196.457844792
        let boundary = Boundary {
            west: Some(-79.0),
            south: Some(36.0),
            cutouts: vec![vec![[-73.0573, 37.7786], [-72.0, 37.7], [-72.5, 37.0]]],
            ..Boundary::default()
        };
        let region = region_on_the_web_map(&boundary, &TileGrid::default()).unwrap();
        assert!(close(region.limits.min_x, -8794239.772668611));
        assert!(close(region.limits.min_y, 4300621.372044271));
        assert!(close(region.holes[0][0][0], -8132701.434731425));
        assert!(close(region.holes[0][0][1], 4548196.457844792));
        assert_eq!(region.holes[0].len(), 3);
        // The sides without a limit run to the edge of the web map.
        assert_eq!(region.limits.max_x, EDGE);
        assert_eq!(region.limits.max_y, EDGE);
    }

    #[test]
    fn no_limits_keep_the_whole_web_map() {
        let region = region_on_the_web_map(&Boundary::default(), &TileGrid::default()).unwrap();
        assert_eq!(region.limits, Bounds::new(-EDGE, -EDGE, EDGE, EDGE));
        assert!(region.holes.is_empty());
    }

    #[test]
    fn a_limit_that_is_no_latitude_cannot_be_placed() {
        let boundary = Boundary {
            north: Some(95.0),
            ..Boundary::default()
        };
        assert!(region_on_the_web_map(&boundary, &TileGrid::default()).is_err());
    }

    #[test]
    fn a_box_is_cut_down_to_the_limits() {
        let region = Region {
            body: None,
            limits: Bounds::new(10.0, 20.0, EDGE, EDGE),
            holes: vec![],
        };
        assert_eq!(
            within_limits(Bounds::new(0.0, 0.0, 100.0, 50.0), &region),
            Some(Bounds::new(10.0, 20.0, 100.0, 50.0))
        );
        assert_eq!(
            within_limits(Bounds::new(30.0, 30.0, 40.0, 40.0), &region),
            Some(Bounds::new(30.0, 30.0, 40.0, 40.0))
        );
        // A box that only reaches the limit has nothing inside it.
        assert_eq!(
            within_limits(Bounds::new(0.0, 0.0, 10.0, 50.0), &region),
            None
        );
        assert_eq!(
            within_limits(Bounds::new(0.0, 0.0, 5.0, 5.0), &region),
            None
        );
    }

    #[test]
    fn the_texts_are_the_box_and_then_the_web_map_less_each_hole() {
        let region = Region {
            body: None,
            limits: Bounds::new(-1.5, 2.0, 30.0, 40.25),
            holes: vec![
                vec![[1.0, 3.0], [2.0, 3.0], [2.0, 4.0]],
                // This one reaches past the box, which is why each hole
                // gets a polygon of its own.
                vec![[5.0, 6.0], [70.0, 6.5], [70.0, 8.0], [5.0, 8.0]],
            ],
        };
        let world = format!("({0} {0}, {1} {0}, {1} {1}, {0} {1}, {0} {0})", -EDGE, EDGE);
        assert_eq!(
            well_known_texts(&region, &TileGrid::default()).unwrap(),
            [
                "POLYGON ((-1.5 2, 30 2, 30 40.25, -1.5 40.25, -1.5 2))".to_string(),
                format!("POLYGON ({world}, (1 3, 2 3, 2 4, 1 3))"),
                format!("POLYGON ({world}, (5 6, 70 6.5, 70 8, 5 8, 5 6))"),
            ]
        );
    }

    #[test]
    fn a_body_is_placed_and_written_as_a_polygon_of_its_own() {
        let boundary = Boundary {
            south: Some(36.0),
            body: Some(vec![[-79.0, 36.0], [-73.0573, 37.7786], [-76.0, 39.0]]),
            cutouts: vec![vec![[-77.0, 37.0], [-76.0, 37.0], [-76.5, 37.5]]],
            ..Boundary::default()
        };
        let grid = TileGrid::default();
        let region = region_on_the_web_map(&boundary, &grid).unwrap();
        let body = region.body.as_ref().unwrap();
        assert!(close(body[0][0], -8794239.772668611));
        assert!(close(body[0][1], 4300621.372044271));
        assert!(close(body[1][0], -8132701.434731425));
        assert!(close(body[1][1], 4548196.457844792));

        // The limits' box, the body, and then the web map less the hole.
        let texts = well_known_texts(&region, &grid).unwrap();
        assert_eq!(texts.len(), 3);
        assert!(
            texts[1].starts_with("POLYGON ((-8794239.77"),
            "{}",
            texts[1]
        );
        assert_eq!(texts[1].matches(',').count(), 3);
        assert!(
            texts[2].starts_with("POLYGON ((-20037508.34"),
            "{}",
            texts[2]
        );

        // A box is cut down to the box around the body as well.
        let whole = Bounds::new(-EDGE, -EDGE, EDGE, EDGE);
        let part = within_limits(whole, &region).unwrap();
        assert!(close(part.min_x, -8794239.772668611));
        assert!(close(part.max_x, -8132701.434731425));
        assert!(close(part.min_y, 4300621.372044271));
        assert!(part.max_y < 4800000.0 && part.max_y > 4700000.0);
    }

    #[test]
    fn a_cut_out_off_the_web_map_is_refused() {
        // 89 degrees north is beyond the web map, which ends near 85.
        let boundary = Boundary {
            cutouts: vec![vec![[-73.0, 89.0], [-72.0, 80.0], [-74.0, 80.0]]],
            ..Boundary::default()
        };
        assert!(region_on_the_web_map(&boundary, &TileGrid::default()).is_err());
    }

    #[test]
    fn the_numbers_of_the_text_read_back_as_they_were() {
        let x = -8794239.772668611_f64;
        let region = Region {
            body: None,
            limits: Bounds::new(x, 0.1 + 0.2, EDGE, EDGE),
            holes: vec![],
        };
        let texts = well_known_texts(&region, &TileGrid::default()).unwrap();
        let text = &texts[0];
        let first = text
            .trim_start_matches("POLYGON ((")
            .split([' ', ','])
            .next()
            .unwrap();
        assert_eq!(first.parse::<f64>().unwrap(), x);
        assert!(text.contains(&format!("{}", 0.1_f64 + 0.2)));
    }
}
