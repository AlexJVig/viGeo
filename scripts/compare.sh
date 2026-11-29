#!/usr/bin/env bash
# Compares viGeo with GDAL on the Washington sectional.
#
# It has viGeo write its PMTiles file and GDAL cut its reference tiles into
# the git-ignored out/compare/, then runs the comparison tests: position,
# structure, pixels, the snapshot, and the one-pixel offsets that must fail.
# docs/comparison.md says how both sides are set up. CI runs this same
# script.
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
rm -rf "${out}/vigeo.pmtiles" "${out}/vigeo" "${out}/gdal"
mkdir -p "${out}"

# viGeo writes one PMTiles file. Its last line of output names the zoom it
# chose, and GDAL is given that zoom.
summary="$(target/release/vigeo tile "${chart}" "${out}/vigeo.pmtiles")"
echo "${summary}"
zoom="$(printf '%s\n' "${summary}" | sed -n 's/^zoom \([0-9]*\),.*/\1/p')"
if [[ -z "${zoom}" ]]; then
  echo "error: vigeo did not say which zoom it chose" >&2
  exit 1
fi
scripts/gdal-tiles.sh "${chart}" "${zoom}" "${out}/gdal"

cargo test --release --locked -p vigeo --test against_gdal -- --include-ignored --nocapture
