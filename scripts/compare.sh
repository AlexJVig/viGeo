#!/usr/bin/env bash
# Compares viGeo with GDAL on a chart of the sample set.
#
# The chart is named as scripts/fetch-sample.sh names it: washington,
# point-barrow, hawaiian-islands, baltimore-washington-tac, enr-l34 or
# new-york. Without a name it is the Washington sectional.
#
# It has viGeo write its PMTiles file and GDAL cut its reference tiles into
# the git-ignored out/compare/<chart>/, then runs the comparison tests: position,
# structure, pixels, the crop boundary, the snapshot, the memory ceiling,
# and the one-pixel offsets that must fail.
# docs/comparison.md says how both sides are set up. CI runs this same
# script.
#
# washington+new-york is two charts merged into one set of tiles, with the
# New York sectional on top. Both sides merge them, and viGeo also tiles
# each chart by itself, for the checks of the merging.
#
# Usage: scripts/compare.sh [<chart>]
# Needs: bash, cargo, a running Docker, and the chart from
#        scripts/fetch-sample.sh.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
name="${1:-washington}"
# The file of one chart, within testdata/.
file_of() {
  case "$1" in
    washington) echo "Washington/Washington SEC.tif" ;;
    point-barrow) echo "Point_Barrow/Point Barrow SEC.tif" ;;
    hawaiian-islands) echo "Hawaiian_Islands/Hawaiian Islands SEC.tif" ;;
    baltimore-washington-tac) echo "Baltimore-Washington_TAC/Baltimore-Washington TAC.tif" ;;
    enr-l34) echo "ENR_L34/ENR_L34.tif" ;;
    new-york) echo "New_York/New York SEC.tif" ;;
    *) return 1 ;;
  esac
}
# The charts to tile into one set of tiles: one, or the two of a merged
# sample, of which the second lies on top.
case "${name}" in
  washington+new-york) parts=(washington new-york) ;;
  *) parts=("${name}") ;;
esac
charts=()
for part in "${parts[@]}"; do
  if ! file="$(file_of "${part}")"; then
    echo "usage: scripts/compare.sh [<chart>]" >&2
    echo "  washington, point-barrow, hawaiian-islands, baltimore-washington-tac, enr-l34," >&2
    echo "  new-york, or washington+new-york for the two merged" >&2
    exit 2
  fi
  if [[ ! -f "${root}/testdata/${file}" ]]; then
    echo "error: the chart is not in testdata/: run scripts/fetch-sample.sh ${part}" >&2
    exit 1
  fi
  charts+=("${root}/testdata/${file}")
done
out="${root}/out/compare/${name}"

cd "${root}"
cargo build --release --locked -p vigeo

# Both tile sets are made fresh every time.
rm -rf "${out}/vigeo.pmtiles" "${out}/vigeo.txt" "${out}/vigeo" "${out}/gdal"
for part in "${parts[@]}"; do
  rm -f "${out}/vigeo-${part}.pmtiles"
done
mkdir -p "${out}"

# viGeo writes one PMTiles file. Its last line of output names the zooms it
# chose, and GDAL is given the same ones. It works with 16 threads here,
# whatever the machine has: that is the most it takes by itself, and where
# it holds the most memory. The file is the same bytes with any number.
summary="$(target/release/vigeo tile "${charts[@]}" "${out}/vigeo.pmtiles" --threads 16)"
echo "${summary}"
# The line is kept for the memory ceiling test, which reads from it how much
# memory this run held at most.
printf '%s\n' "${summary}" > "${out}/vigeo.txt"
zooms="$(printf '%s\n' "${summary}" | sed -n 's/^zooms \([0-9]*\) to \([0-9]*\),.*/\1 \2/p')"
if [[ -z "${zooms}" ]]; then
  echo "error: vigeo did not say which zooms it chose" >&2
  exit 1
fi

# Merged charts are also tiled each by itself: the merged tiles must be
# those tiles laid over one another.
if [[ ${#parts[@]} -gt 1 ]]; then
  for index in "${!parts[@]}"; do
    target/release/vigeo tile "${charts[index]}" "${out}/vigeo-${parts[index]}.pmtiles"
  done
fi

# viGeo crops a chart it knows to its boundary, and reports that boundary as
# polygons on the web map: a pixel is kept when its center is inside every
# one of them. GDAL crops its raster to the same polygons. It is given the
# first chart and that chart's boundary, and after a "+" each further chart
# and its boundary.
given=()
for index in "${!charts[@]}"; do
  boundary=()
  while IFS= read -r polygon; do
    boundary+=("${polygon}")
  done < <(target/release/vigeo info "${charts[index]}" | sed -n 's/^    \(POLYGON .*\)$/\1/p')
  if [[ ${#boundary[@]} -eq 0 ]]; then
    echo "error: vigeo did not report a crop boundary for the chart ${parts[index]}" >&2
    exit 1
  fi
  if [[ ${index} -gt 0 ]]; then
    given+=("+" "${charts[index]}")
  fi
  given+=("${boundary[@]}")
done
scripts/gdal-tiles.sh "${charts[0]}" "${zooms% *}" "${zooms#* }" "${out}/gdal" "${given[@]}"

VIGEO_SAMPLE="${name}" cargo test --release --locked -p vigeo --test against_gdal -- --include-ignored --nocapture
