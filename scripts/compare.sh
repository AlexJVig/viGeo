#!/usr/bin/env bash
# Compares viGeo with GDAL on a chart of the sample set.
#
# The chart is named as scripts/fetch-sample.sh names it: washington,
# point-barrow, hawaiian-islands, baltimore-washington-tac or enr-l34.
# Without a name it is the Washington sectional.
#
# It has viGeo write its PMTiles file and GDAL cut its reference tiles into
# the git-ignored out/compare/<chart>/, then runs the comparison tests: position,
# structure, pixels, the crop boundary, the snapshot, the memory ceiling,
# and the one-pixel offsets that must fail.
# docs/comparison.md says how both sides are set up. CI runs this same
# script.
#
# Usage: scripts/compare.sh [<chart>]
# Needs: bash, cargo, a running Docker, and the chart from
#        scripts/fetch-sample.sh.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
name="${1:-washington}"
case "${name}" in
  washington) chart="Washington/Washington SEC.tif" ;;
  point-barrow) chart="Point_Barrow/Point Barrow SEC.tif" ;;
  hawaiian-islands) chart="Hawaiian_Islands/Hawaiian Islands SEC.tif" ;;
  baltimore-washington-tac) chart="Baltimore-Washington_TAC/Baltimore-Washington TAC.tif" ;;
  enr-l34) chart="ENR_L34/ENR_L34.tif" ;;
  *)
    echo "usage: scripts/compare.sh [<chart>]" >&2
    echo "  washington, point-barrow, hawaiian-islands, baltimore-washington-tac or enr-l34" >&2
    exit 2
    ;;
esac
chart="${root}/testdata/${chart}"
out="${root}/out/compare/${name}"

if [[ ! -f "${chart}" ]]; then
  echo "error: the chart is not in testdata/: run scripts/fetch-sample.sh ${name}" >&2
  exit 1
fi

cd "${root}"
cargo build --release --locked -p vigeo

# Both tile sets are made fresh every time.
rm -rf "${out}/vigeo.pmtiles" "${out}/vigeo.txt" "${out}/vigeo" "${out}/gdal"
mkdir -p "${out}"

# viGeo writes one PMTiles file. Its last line of output names the zooms it
# chose, and GDAL is given the same ones. It works with 16 threads here,
# whatever the machine has: that is the most it takes by itself, and where
# it holds the most memory. The file is the same bytes with any number.
summary="$(target/release/vigeo tile "${chart}" "${out}/vigeo.pmtiles" --threads 16)"
echo "${summary}"
# The line is kept for the memory ceiling test, which reads from it how much
# memory this run held at most.
printf '%s\n' "${summary}" > "${out}/vigeo.txt"
zooms="$(printf '%s\n' "${summary}" | sed -n 's/^zooms \([0-9]*\) to \([0-9]*\),.*/\1 \2/p')"
if [[ -z "${zooms}" ]]; then
  echo "error: vigeo did not say which zooms it chose" >&2
  exit 1
fi

# viGeo crops a chart it knows to its boundary, and reports that boundary as
# polygons on the web map: a pixel is kept when its center is inside every
# one of them. GDAL crops its raster to the same polygons.
boundary=()
while IFS= read -r polygon; do
  boundary+=("${polygon}")
done < <(target/release/vigeo info "${chart}" | sed -n 's/^    \(POLYGON .*\)$/\1/p')
if [[ ${#boundary[@]} -eq 0 ]]; then
  echo "error: vigeo did not report a crop boundary for the chart" >&2
  exit 1
fi
scripts/gdal-tiles.sh "${chart}" "${zooms% *}" "${zooms#* }" "${out}/gdal" "${boundary[@]}"

VIGEO_SAMPLE="${name}" cargo test --release --locked -p vigeo --test against_gdal -- --include-ignored --nocapture
