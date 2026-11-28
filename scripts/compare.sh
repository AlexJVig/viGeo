#!/usr/bin/env bash
# Compares viGeo with GDAL on the Washington sectional.
#
# It cuts viGeo's tiles and GDAL's reference tiles into the git-ignored
# out/compare/, then runs the comparison tests: position, structure, pixels,
# the snapshot, and the one-pixel offsets that must fail. docs/comparison.md
# says how both sides are set up. CI runs this same script.
#
# Usage: scripts/compare.sh
# Needs: bash, cargo, a running Docker, and the chart from
#        scripts/fetch-sample.sh.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
chart="${root}/testdata/Washington/Washington SEC.tif"
out="${root}/out/compare"

if [[ ! -f "${chart}" ]]; then
  echo "error: the Washington chart is not in testdata/: run scripts/fetch-sample.sh" >&2
  exit 1
fi

cd "${root}"
cargo build --release --locked -p vigeo

# Both tile sets are made fresh every time.
rm -rf "${out}/vigeo" "${out}/gdal"
mkdir -p "${out}"

target/release/vigeo tile "${chart}" "${out}/vigeo"

# GDAL is given the zoom that viGeo chose.
zoom="$(ls "${out}/vigeo")"
scripts/gdal-tiles.sh "${chart}" "${zoom}" "${out}/gdal"

cargo test --release --locked -p vigeo --test against_gdal -- --include-ignored --nocapture
