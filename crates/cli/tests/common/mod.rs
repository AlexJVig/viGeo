//! Test support: finds the sample chart for the tests that need the real
//! file.

use std::path::PathBuf;

/// The top folder of the repo.
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The chart in `testdata/`. The saved GDAL reports and the snapshot belong
/// to edition 99, so any other edition is refused.
pub fn chart() -> PathBuf {
    let dir = repo().join("testdata/Washington");
    let chart = dir.join("Washington SEC.tif");
    assert!(
        chart.exists(),
        "the Washington chart is not in testdata/: run scripts/fetch-sample.sh"
    );
    let edition = std::fs::read_to_string(dir.join("edition.json")).unwrap_or_default();
    assert!(
        edition.contains("\"editionNumber\":99,"),
        "testdata/ holds another edition than 99, which the saved references belong to: {edition}"
    );
    chart
}
