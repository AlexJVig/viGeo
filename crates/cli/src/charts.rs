//! The `charts` and `regions` commands: the charts the program knows, and
//! the regions they make up, for scripts.
//!
//! `charts` prints one line for each chart that the list says the FAA serves,
//! with tabs between its six parts:
//!
//! 1. a short name for the chart, fit for a file name,
//! 2. the chart file's name inside its zip file,
//! 3. the zip file's name, without the ending,
//! 4. the address that asks the FAA's lookup service for the edition in
//!    effect,
//! 5. the kind of chart: `sectional`, `terminal-area` or `enroute-low`,
//! 6. the address that asks the lookup service for the next edition.
//!
//! A served chart of no known kind is an error, and then nothing is printed.
//!
//! The program asks the FAA nothing itself. `scripts/cycle-look.sh` reads
//! these lines and does.
//!
//! `regions` prints one line for each region, a set of charts that are shown
//! as one map, with tabs between its three parts:
//!
//! 1. the region's name,
//! 2. the top zoom of its overview file,
//! 3. its charts' short names, the bottom one first, with a space between
//!    them.

use std::error::Error;

use vigeo_faa_charts::{Chart, Region};

pub fn run() -> Result<(), Box<dyn Error>> {
    // Every line is made before the first is printed, so that a list with an
    // error prints none.
    let lines = vigeo_faa_charts::charts()
        .iter()
        .map(line)
        .collect::<Result<Vec<_>, _>>()?;
    for line in lines.into_iter().flatten() {
        println!("{line}");
    }
    Ok(())
}

pub fn regions() -> Result<(), Box<dyn Error>> {
    // As with the charts, every line is made before the first is printed.
    let charts = vigeo_faa_charts::charts();
    let lines = vigeo_faa_charts::regions()
        .iter()
        .map(|region| region_line(region, &charts))
        .collect::<Result<Vec<_>, _>>()?;
    for line in lines {
        println!("{line}");
    }
    Ok(())
}

/// A region's line. An error for a region with a chart that `charts` lacks,
/// or does not say is served.
fn region_line(region: &Region, charts: &[Chart]) -> Result<String, String> {
    let Some(names) = region.short_names(charts) else {
        return Err(format!(
            "the region {} has a chart that is not listed as served",
            region.name
        ));
    };
    Ok(format!(
        "{}\t{}\t{}",
        region.name,
        region.overview,
        names.join(" ")
    ))
}

/// A chart's line, or `None` for a chart that is not said to be served. An
/// error for a served chart of no known kind.
fn line(chart: &Chart) -> Result<Option<String>, String> {
    let Some(served) = &chart.served else {
        return Ok(None);
    };
    let Some(kind) = served.kind() else {
        return Err(format!(
            "the chart {} is of no known kind: its lookup is \"{}\"",
            chart.name, served.lookup
        ));
    };
    Ok(Some(format!(
        "{}\t{}.tif\t{}\t{}\t{}\t{}",
        served.short_name(),
        chart.name,
        served.zip,
        served.lookup_address(),
        kind.name(),
        served.next_lookup_address()
    )))
}

#[cfg(test)]
mod tests {
    use vigeo_faa_charts::{Boundary, Chart, Region, Served};

    use super::{line, region_line};

    #[test]
    fn a_region_is_listed_with_its_charts_short_names_in_order() {
        let chart = |name: &str, zip: &str, short: Option<&str>| Chart {
            name: name.to_string(),
            served: Some(Served {
                lookup: "vfr/sectional/chart?geoname=Some".to_string(),
                zip: zip.to_string(),
                short: short.map(str::to_string),
            }),
            sheet: None,
            boundary: Boundary::default(),
        };
        let charts = [
            chart("Some SEC", "Some_Where", None),
            chart("Other SEC", "Two", Some("other-east")),
        ];
        let mut region = Region {
            name: "some-map".to_string(),
            overview: 7,
            charts: vec!["Other SEC".to_string(), "Some SEC".to_string()],
        };
        assert_eq!(
            region_line(&region, &charts).unwrap(),
            "some-map\t7\tother-east some-where"
        );
        region.charts.push("No SEC".to_string());
        assert_eq!(
            region_line(&region, &charts).unwrap_err(),
            "the region some-map has a chart that is not listed as served"
        );
    }

    #[test]
    fn a_chart_is_listed_with_what_a_script_needs_to_fetch_it() {
        let mut chart = Chart {
            name: "Some Where TAC".to_string(),
            served: Some(Served {
                lookup: "vfr/tac/chart?geoname=Some-Where".to_string(),
                zip: "Some-Where_TAC".to_string(),
                short: None,
            }),
            sheet: None,
            boundary: Boundary::default(),
        };
        assert_eq!(
            line(&chart).unwrap().unwrap(),
            "some-where-tac\tSome Where TAC.tif\tSome-Where_TAC\t\
             https://external-api.faa.gov/apra/vfr/tac/chart?geoname=Some-Where&edition=current&format=tiff\t\
             terminal-area\t\
             https://external-api.faa.gov/apra/vfr/tac/chart?geoname=Some-Where&edition=next&format=tiff"
        );
        chart.served = None;
        assert_eq!(line(&chart), Ok(None));
    }

    #[test]
    fn a_served_chart_of_no_known_kind_is_an_error_that_names_it() {
        let chart = Chart {
            name: "Some Where HEL".to_string(),
            served: Some(Served {
                lookup: "vfr/helicopter/chart?geoname=Some-Where".to_string(),
                zip: "Some-Where_HEL".to_string(),
                short: None,
            }),
            sheet: None,
            boundary: Boundary::default(),
        };
        assert_eq!(
            line(&chart).unwrap_err(),
            "the chart Some Where HEL is of no known kind: its lookup is \
             \"vfr/helicopter/chart?geoname=Some-Where\""
        );
    }
}
