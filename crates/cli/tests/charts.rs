//! `vigeo charts`: the list a script fetches the charts by. And `vigeo
//! regions`: the list it merges them by.

use std::process::Command;

/// What a command that lists something prints, one line by one, each in its
/// parts.
fn listed(command: &str) -> Vec<Vec<String>> {
    let run = Command::new(env!("CARGO_BIN_EXE_vigeo"))
        .arg(command)
        .output()
        .unwrap();
    assert!(run.status.success());
    assert!(run.stderr.is_empty());
    String::from_utf8(run.stdout)
        .unwrap()
        .lines()
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect()
}

#[test]
fn the_region_of_the_sectionals_is_listed_with_its_three_parts() {
    let regions = listed("regions");
    assert_eq!(regions.len(), 2);
    let [name, overview, charts] = &regions[0][..] else {
        panic!("{:?} does not have three parts", regions[0]);
    };
    assert_eq!(name, "lower-48");
    assert_eq!(overview, "7");
    let charts: Vec<&str> = charts.split(' ').collect();
    assert_eq!(charts.len(), 37);
    assert_eq!(charts[0], "brownsville");
    assert_eq!(charts[36], "halifax");
    let place = |chart| charts.iter().position(|name| *name == chart);
    assert!(place("washington").unwrap() < place("new-york").unwrap());
    // Each is the short name of a sectional that `charts` lists.
    let list = listed("charts");
    for chart in charts {
        assert!(
            list.iter()
                .any(|line| line[0] == chart && line[4] == "sectional"),
            "{chart}"
        );
    }
}

#[test]
fn the_region_of_the_enroute_low_charts_is_listed_with_its_three_parts() {
    let regions = listed("regions");
    let [name, overview, charts] = &regions[1][..] else {
        panic!("{:?} does not have three parts", regions[1]);
    };
    assert_eq!(name, "lower-48-enroute-low");
    assert_eq!(overview, "7");
    let charts: Vec<&str> = charts.split(' ').collect();
    assert_eq!(charts.len(), 37);
    // The smallest scale at the bottom, and the larger scales on top.
    assert_eq!(charts[0], "enr-l21");
    assert_eq!(charts[36], "enr-l36");
    let place = |chart| charts.iter().position(|name| *name == chart);
    assert!(place("enr-l06n").unwrap() < place("enr-l06s").unwrap());
    assert!(place("enr-l33").unwrap() < place("enr-l34").unwrap());
    // Each is the short name of an IFR enroute low chart that `charts` lists,
    // and every such chart is in the region.
    let list = listed("charts");
    for chart in &charts {
        assert!(
            list.iter()
                .any(|line| line[0] == *chart && line[4] == "enroute-low"),
            "{chart}"
        );
    }
    let low = list.iter().filter(|line| line[4] == "enroute-low").count();
    assert_eq!(low, charts.len());
}

#[test]
fn every_chart_is_listed_with_its_six_parts() {
    let run = Command::new(env!("CARGO_BIN_EXE_vigeo"))
        .arg("charts")
        .output()
        .unwrap();
    assert!(run.status.success());
    assert!(run.stderr.is_empty());
    let list = String::from_utf8(run.stdout).unwrap();
    let lines: Vec<Vec<&str>> = list
        .lines()
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(lines.len(), 125);
    assert_eq!(
        lines[0],
        [
            "washington",
            "Washington SEC.tif",
            "Washington",
            "https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=current&format=tiff",
            "sectional",
            "https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=next&format=tiff"
        ]
    );
    for line in &lines {
        let [name, file, zip, address, kind, next] = line[..] else {
            panic!("{line:?} does not have six parts");
        };
        // The short name is used as a file name and in a command line.
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{name}"
        );
        assert!(file.ends_with(".tif"), "{file}");
        assert!(!zip.is_empty());
        assert!(address.starts_with("https://external-api.faa.gov/apra/"));
        assert!(address.ends_with("&edition=current&format=tiff"));
        assert!(
            ["sectional", "terminal-area", "enroute-low"].contains(&kind),
            "{kind}"
        );
        assert!(next.starts_with("https://external-api.faa.gov/apra/"));
        assert!(next.ends_with("&edition=next&format=tiff"));
        // The same question, but for the next edition.
        assert_eq!(next, address.replace("edition=current", "edition=next"));
    }
    let count = |kind| lines.iter().filter(|line| line[4] == kind).count();
    assert_eq!(count("sectional"), 54);
    assert_eq!(count("terminal-area"), 34);
    assert_eq!(count("enroute-low"), 37);
    // No two charts share a short name.
    let mut names: Vec<&str> = lines.iter().map(|line| line[0]).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), lines.len());
}
