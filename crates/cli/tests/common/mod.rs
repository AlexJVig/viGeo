//! Test support: the sample charts, for the tests that need the real files.

#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::OnceLock;

/// One chart of the sample set.
pub struct Sample {
    /// Its name in the scripts.
    pub name: &'static str,
    /// Its folder in `testdata/`.
    pub folder: &'static str,
    /// The chart file in that folder.
    pub file: &'static str,
    /// The edition the saved references belong to. Merged charts of two
    /// editions have none of their own: each part has its own.
    pub edition: u32,
    /// GDAL's reference positions, made by `scripts/gdal-positions.sh`.
    pub positions: &'static str,
    /// The snapshot of viGeo's tiles, a file in this crate.
    pub snapshot: &'static str,
    /// For charts that are merged: the names of their samples, in the order
    /// they are given to `vigeo tile`, so the last one lies on top. The
    /// folder, the file and the positions are then those samples' own.
    pub parts: &'static [&'static str],
}

/// The sample charts that are tiled and compared, and after them the
/// charts that are tiled into one set of tiles.
pub const SAMPLES: [Sample; 9] = [
    Sample {
        name: "washington",
        folder: "Washington",
        file: "Washington SEC.tif",
        edition: 99,
        positions: include_str!("../reference/washington-ed99.positions.txt"),
        snapshot: "tests/reference/washington-ed99.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "point-barrow",
        folder: "Point_Barrow",
        file: "Point Barrow SEC.tif",
        edition: 99,
        positions: include_str!("../reference/point-barrow-ed99.positions.txt"),
        snapshot: "tests/reference/point-barrow-ed99.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "hawaiian-islands",
        folder: "Hawaiian_Islands",
        file: "Hawaiian Islands SEC.tif",
        edition: 99,
        positions: include_str!("../reference/hawaiian-islands-ed99.positions.txt"),
        snapshot: "tests/reference/hawaiian-islands-ed99.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "baltimore-washington-tac",
        folder: "Baltimore-Washington_TAC",
        file: "Baltimore-Washington TAC.tif",
        edition: 6,
        positions: include_str!("../reference/baltimore-washington-tac-ed6.positions.txt"),
        snapshot: "tests/reference/baltimore-washington-tac-ed6.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "enr-l34",
        folder: "ENR_L34",
        file: "ENR_L34.tif",
        edition: 6,
        positions: include_str!("../reference/enr-l34-ed6.positions.txt"),
        snapshot: "tests/reference/enr-l34-ed6.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "new-york",
        folder: "New_York",
        file: "New York SEC.tif",
        edition: 99,
        positions: include_str!("../reference/new-york-ed99.positions.txt"),
        snapshot: "tests/reference/new-york-ed99.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "western-aleutian-islands-east",
        folder: "Western_Aleutian_Islands",
        file: "Western Aleutian Islands East SEC.tif",
        edition: 99,
        positions: include_str!("../reference/western-aleutian-islands-east-ed99.positions.txt"),
        snapshot: "tests/reference/western-aleutian-islands-east-ed99.tiles.txt",
        parts: &[],
    },
    Sample {
        name: "washington+new-york",
        folder: "",
        file: "",
        edition: 99,
        positions: "",
        snapshot: "tests/reference/washington-and-new-york-ed99.tiles.txt",
        parts: &["washington", "new-york"],
    },
    // Two charts of different scales: the terminal area chart has its full
    // detail one zoom further in than the sectional, and lies on top.
    Sample {
        name: "washington+baltimore-washington-tac",
        folder: "",
        file: "",
        edition: 0,
        positions: "",
        snapshot: "tests/reference/washington-ed99-and-baltimore-washington-tac-ed6.tiles.txt",
        parts: &["washington", "baltimore-washington-tac"],
    },
];

/// The top folder of the repo.
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The chart the tests are run for: the one that `VIGEO_SAMPLE` names, as
/// `scripts/compare.sh` sets it, or the Washington sectional. It is a chart
/// of the sample set, or, in another edition than the pinned one, any chart
/// of the chart list that the FAA serves.
pub fn sample() -> &'static Sample {
    static SAMPLE: OnceLock<&'static Sample> = OnceLock::new();
    SAMPLE.get_or_init(|| {
        let name = std::env::var("VIGEO_SAMPLE").unwrap_or_else(|_| "washington".to_string());
        match SAMPLES.iter().find(|sample| sample.name == name) {
            Some(sample) => sample,
            None => listed_chart(&name),
        }
    })
}

/// A chart of the chart list that is not in the sample set, by its short
/// name there. It has no saved references, so it is compared in another
/// edition only, where GDAL's side is made fresh and the snapshot is passed
/// over.
fn listed_chart(name: &str) -> &'static Sample {
    assert!(
        other_edition().is_some(),
        "{name} is not a sample chart. A chart outside the sample set has no saved \
         references, and is compared with VIGEO_EDITION set"
    );
    let chart = vigeo_faa_charts::charts()
        .into_iter()
        .find(|chart| {
            chart
                .served
                .as_ref()
                .is_some_and(|served| served.short_name() == name)
        })
        .unwrap_or_else(|| panic!("{name} is not a sample chart, and no chart of the list"));
    Box::leak(Box::new(Sample {
        name: name.to_string().leak(),
        folder: "",
        file: format!("{}.tif", chart.name).leak(),
        edition: 0,
        positions: "",
        snapshot: "",
        parts: &[],
    }))
}

/// A sample by its name in the scripts.
pub fn sample_named(name: &str) -> &'static Sample {
    SAMPLES
        .iter()
        .find(|sample| sample.name == name)
        .unwrap_or_else(|| panic!("{name} is not a sample chart"))
}

/// Another edition of the charts than the one the saved references belong
/// to: the name of its folder in `testdata/` and in `out/`, as
/// `VIGEO_EDITION` gives it. `scripts/compare.sh` passes it on. `None` for
/// the pinned edition.
pub fn other_edition() -> Option<String> {
    std::env::var("VIGEO_EDITION")
        .ok()
        .filter(|edition| !edition.is_empty())
}

/// A file in a sample's folder in `testdata/`. The saved references belong
/// to one edition, so any other edition of the chart is refused there.
/// Another edition has a folder of its own, with a folder for each chart
/// by its name in the scripts, and is taken as it is.
pub fn file_of(sample: &Sample, file: &str) -> PathBuf {
    if let Some(edition) = other_edition() {
        let path = repo()
            .join("testdata")
            .join(&edition)
            .join(sample.name)
            .join(file);
        assert!(
            path.exists(),
            "{file} is not in testdata/{edition}/{}",
            sample.name
        );
        return path;
    }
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

/// Where `scripts/compare.sh` leaves both tile sets of the sample: in
/// `out/compare/`, or for another edition in a folder of that edition's.
pub fn compare_folder() -> PathBuf {
    let set = other_edition().unwrap_or_else(|| "compare".to_string());
    repo().join("out").join(set).join(sample().name)
}
