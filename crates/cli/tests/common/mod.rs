//! Test support: the sample charts, for the tests that need the real files.

#![allow(dead_code)]

use std::path::PathBuf;

/// One chart of the sample set.
pub struct Sample {
    /// Its name in the scripts.
    pub name: &'static str,
    /// Its folder in `testdata/`.
    pub folder: &'static str,
    /// The chart file in that folder.
    pub file: &'static str,
    /// The edition the saved references belong to.
    pub edition: u32,
    /// GDAL's reference positions, made by `scripts/gdal-positions.sh`.
    pub positions: &'static str,
    /// The snapshot of viGeo's tiles, a file in this crate.
    pub snapshot: &'static str,
}

/// The sample charts that are tiled and compared.
pub const SAMPLES: [Sample; 5] = [
    Sample {
        name: "washington",
        folder: "Washington",
        file: "Washington SEC.tif",
        edition: 99,
        positions: include_str!("../reference/washington-ed99.positions.txt"),
        snapshot: "tests/reference/washington-ed99.tiles.txt",
    },
    Sample {
        name: "point-barrow",
        folder: "Point_Barrow",
        file: "Point Barrow SEC.tif",
        edition: 99,
        positions: include_str!("../reference/point-barrow-ed99.positions.txt"),
        snapshot: "tests/reference/point-barrow-ed99.tiles.txt",
    },
    Sample {
        name: "hawaiian-islands",
        folder: "Hawaiian_Islands",
        file: "Hawaiian Islands SEC.tif",
        edition: 99,
        positions: include_str!("../reference/hawaiian-islands-ed99.positions.txt"),
        snapshot: "tests/reference/hawaiian-islands-ed99.tiles.txt",
    },
    Sample {
        name: "baltimore-washington-tac",
        folder: "Baltimore-Washington_TAC",
        file: "Baltimore-Washington TAC.tif",
        edition: 6,
        positions: include_str!("../reference/baltimore-washington-tac-ed6.positions.txt"),
        snapshot: "tests/reference/baltimore-washington-tac-ed6.tiles.txt",
    },
    Sample {
        name: "enr-l34",
        folder: "ENR_L34",
        file: "ENR_L34.tif",
        edition: 6,
        positions: include_str!("../reference/enr-l34-ed6.positions.txt"),
        snapshot: "tests/reference/enr-l34-ed6.tiles.txt",
    },
];

/// The top folder of the repo.
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The sample chart the tests are run for: the one that `VIGEO_SAMPLE`
/// names, as `scripts/compare.sh` sets it, or the Washington sectional.
pub fn sample() -> &'static Sample {
    let name = std::env::var("VIGEO_SAMPLE").unwrap_or_else(|_| "washington".to_string());
    SAMPLES
        .iter()
        .find(|sample| sample.name == name)
        .unwrap_or_else(|| panic!("VIGEO_SAMPLE names {name}, which is not a sample chart"))
}

/// A file in a sample's folder in `testdata/`. The saved references belong
/// to one edition, so any other edition of the chart is refused.
pub fn file_of(sample: &Sample, file: &str) -> PathBuf {
    let dir = repo().join("testdata").join(sample.folder);
    let path = dir.join(file);
    assert!(
        path.exists(),
        "{file} is not in testdata/: run scripts/fetch-sample.sh {}",
        sample.name
    );
    let edition = std::fs::read_to_string(dir.join("edition.json")).unwrap_or_default();
    assert!(
        edition.contains(&format!("\"editionNumber\":{},", sample.edition)),
        "testdata/ holds another edition than {}, which the saved references belong to: {edition}",
        sample.edition
    );
    path
}

/// The chart of the sample the tests are run for.
pub fn sample_chart() -> PathBuf {
    let sample = sample();
    file_of(sample, sample.file)
}

/// The Washington sectional, whatever sample the tests are run for.
pub fn chart() -> PathBuf {
    file_of(&SAMPLES[0], SAMPLES[0].file)
}

/// Where `scripts/compare.sh` leaves both tile sets of the sample.
pub fn compare_folder() -> PathBuf {
    repo().join("out/compare").join(sample().name)
}
