//! The sheet of a chart's file, held against the sheet its boundary was
//! measured on.
//!
//! A chart's boundary is measured on one edition's file and used for the
//! later ones. `vigeo-faa-charts` keeps, for each chart, the file's size and
//! where its four corners lie. This module measures a file the same way, and
//! words the notice for a file that does not match. The notice goes to the
//! error stream. The chart is cropped and tiled all the same.

use vigeo_core::{GeoTransform, Projection};
use vigeo_faa_charts::Sheet;

/// A file's size and where its four corners lie, as a `sheet` line of
/// `charts.txt` has them: the upper left, the upper right, the lower right
/// and the lower left, each as the outer corner of its pixel.
pub fn measure(
    size: (u32, u32),
    geo_transform: &GeoTransform,
    projection: &dyn Projection,
) -> Sheet {
    let (width, height) = size;
    let (w, h) = (f64::from(width), f64::from(height));
    let mut corners = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(|[pixel, line]| {
        let (x, y) = geo_transform.apply(pixel, line);
        [x, y]
    });
    projection.inverse(&mut corners);
    Sheet {
        width,
        height,
        corners,
    }
}

/// What to tell about `file`, a file of the chart `chart`, when its `found`
/// sheet is not the one the chart's boundary was `measured` on. `None` when
/// it is the same sheet.
pub fn notice(file: &str, chart: &str, measured: &Sheet, found: &Sheet) -> Option<String> {
    if measured.same_as(found) {
        return None;
    }
    let mut differs = Vec::new();
    if (found.width, found.height) != (measured.width, measured.height) {
        differs.push(format!(
            "it is {} by {} pixels, and that sheet was {} by {}",
            found.width, found.height, measured.width, measured.height
        ));
    }
    let farthest = measured.farthest_corner(found);
    if !farthest.is_finite() {
        differs.push("a corner of it cannot be placed".to_string());
    } else if farthest > Sheet::TOLERANCE {
        differs.push(format!(
            "its farthest corner lies {farthest:.6} of a degree from where it lay on that sheet"
        ));
    }
    Some(format!(
        "{file} is not the sheet that the boundary of the chart {chart} was measured on: {}. \
         The crop may be wrong for this edition",
        differs.join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use vigeo_core::{GeoTransform, Projection};
    use vigeo_faa_charts::Sheet;

    use super::{measure, notice};

    fn measured() -> Sheet {
        Sheet {
            width: 9000,
            height: 6000,
            corners: [[-80.0, 40.0], [-70.0, 40.0], [-70.0, 35.0], [-80.0, 35.0]],
        }
    }

    #[test]
    fn the_same_sheet_is_not_noticed() {
        let measured = measured();
        assert_eq!(notice("a.tif", "A SEC", &measured, &measured.clone()), None);
        // A corner that lies within the tolerance is the same place.
        let mut found = measured.clone();
        found.corners[2][0] += Sheet::TOLERANCE / 2.0;
        found.corners[3][1] -= Sheet::TOLERANCE / 2.0;
        assert_eq!(notice("a.tif", "A SEC", &measured, &found), None);
    }

    #[test]
    fn a_file_of_another_size_is_noticed_with_both_sizes() {
        let measured = measured();
        let mut found = measured.clone();
        found.width += 1;
        assert_eq!(
            notice("charts/A SEC.tif", "A SEC", &measured, &found).unwrap(),
            "charts/A SEC.tif is not the sheet that the boundary of the chart A SEC was \
             measured on: it is 9001 by 6000 pixels, and that sheet was 9000 by 6000. \
             The crop may be wrong for this edition"
        );
        found.width = measured.width;
        found.height -= 20;
        let said = notice("a.tif", "A SEC", &measured, &found).unwrap();
        assert!(
            said.contains("it is 9000 by 5980 pixels, and that sheet was 9000 by 6000."),
            "{said}"
        );
    }

    #[test]
    fn a_file_in_another_place_is_noticed_with_how_far_the_farthest_corner_lies() {
        let measured = measured();
        let mut found = measured.clone();
        found.corners[1][0] += 0.0003;
        found.corners[3][1] -= 0.000125;
        assert_eq!(
            notice("a.tif", "A SEC", &measured, &found).unwrap(),
            "a.tif is not the sheet that the boundary of the chart A SEC was \
             measured on: its farthest corner lies 0.000300 of a degree from where it \
             lay on that sheet. The crop may be wrong for this edition"
        );
        // Just past the tolerance counts.
        found = measured.clone();
        found.corners[0][1] += Sheet::TOLERANCE * 1.5;
        assert!(notice("a.tif", "A SEC", &measured, &found).is_some());
    }

    #[test]
    fn a_file_of_another_size_and_place_is_noticed_for_both() {
        let measured = measured();
        let mut found = measured.clone();
        found.height += 4;
        found.corners[2][1] -= 0.01;
        let said = notice("a.tif", "A SEC", &measured, &found).unwrap();
        assert!(
            said.contains(
                "it is 9000 by 6004 pixels, and that sheet was 9000 by 6000; \
                 its farthest corner lies 0.010000 of a degree"
            ),
            "{said}"
        );
        // A corner that has no place is said so, and not as "inf".
        found = measured.clone();
        found.corners[1] = [f64::NAN, f64::NAN];
        let said = notice("a.tif", "A SEC", &measured, &found).unwrap();
        assert!(
            said.contains(": a corner of it cannot be placed."),
            "{said}"
        );
    }

    /// A projection that leaves positions as they are, so that the corners
    /// can be told from the transform alone.
    struct Plain;

    impl Projection for Plain {
        fn forward(&self, _points: &mut [[f64; 2]]) {}
        fn inverse(&self, _points: &mut [[f64; 2]]) {}
    }

    #[test]
    fn the_corners_are_those_of_the_files_outer_pixels() {
        let geo_transform = GeoTransform {
            xorig: -80.0,
            xscale: 0.5,
            xrot: 0.0,
            yorig: 40.0,
            yrot: 0.0,
            yscale: -0.25,
        };
        let sheet = measure((20, 20), &geo_transform, &Plain);
        assert_eq!((sheet.width, sheet.height), (20, 20));
        assert_eq!(
            sheet.corners,
            [[-80.0, 40.0], [-70.0, 40.0], [-70.0, 35.0], [-80.0, 35.0]]
        );
    }
}
