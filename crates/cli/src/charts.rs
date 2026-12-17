//! The `charts` command: the charts the program knows, for scripts.
//!
//! One line for each chart that the list says the FAA serves, with tabs
//! between its four parts:
//!
//! 1. a short name for the chart, fit for a file name,
//! 2. the chart file's name inside its zip file,
//! 3. the zip file's name, without the ending,
//! 4. the address that asks the FAA's lookup service for the edition in
//!    effect.
//!
//! The program asks the FAA nothing itself. `scripts/cycle-look.sh` reads
//! these lines and does.

use std::error::Error;

use vigeo_faa_charts::Chart;

pub fn run() -> Result<(), Box<dyn Error>> {
    for chart in vigeo_faa_charts::charts() {
        if let Some(line) = line(&chart) {
            println!("{line}");
        }
    }
    Ok(())
}

/// A chart's line, or `None` for a chart that is not said to be served.
fn line(chart: &Chart) -> Option<String> {
    let served = chart.served.as_ref()?;
    Some(format!(
        "{}\t{}.tif\t{}\t{}",
        served.short_name(),
        chart.name,
        served.zip,
        served.lookup_address()
    ))
}

#[cfg(test)]
mod tests {
    use vigeo_faa_charts::{Boundary, Chart, Served};

    use super::line;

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
            line(&chart).unwrap(),
            "some-where-tac\tSome Where TAC.tif\tSome-Where_TAC\t\
             https://external-api.faa.gov/apra/vfr/tac/chart?geoname=Some-Where&edition=current&format=tiff"
        );
        chart.served = None;
        assert_eq!(line(&chart), None);
    }
}
