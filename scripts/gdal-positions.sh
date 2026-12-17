#!/usr/bin/env bash
# Makes the reference file that the position test compares with.
#
# A grid of positions on the web map grid is pushed through GDAL, back to a
# chart, and the chart pixel and line GDAL puts at each one are saved under
# crates/cli/tests/reference. GDAL runs from its pinned container image,
# with the one no-shift operation that scripts/gdal-no-shift.sh describes.
# Nothing is installed on this machine.
#
# The charts are the sample charts, by the names scripts/fetch-sample.sh
# has for them, and two inset charts from the Hawaiian zip that only their
# positions are checked for: samoan-islands-inset, south of the equator, and
# mariana-islands-inset, in east longitudes.
#
# VIGEO_EDITION names another edition of a chart than the pinned one, as
# scripts/compare.sh describes it. The positions for it are not saved in
# the repo: they go to out/<that folder>/<chart>/positions.txt, beside the
# tiles that are compared. The chart may then be any chart that "vigeo
# charts" lists. One outside the sample set gets a distance between
# positions that is worked out from its size.
#
# Usage: scripts/gdal-positions.sh <chart>
# Needs: bash, a running Docker, and the chart from scripts/fetch-sample.sh.
#        For a chart outside the sample set, cargo as well.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${root}/crates/cli/tests/reference"

# For each chart: its folder in testdata/, its file, its edition, the
# distance between positions in metres on the web map grid, and what the
# reference file calls it. The distance gives each chart a grid of some
# forty columns. "auto" is the distance that gives forty columns or a few
# less, in whole multiples of 5,000 metres.
case "${1:-}" in
  washington) set -- Washington "Washington SEC.tif" 99 20000 "the Washington sectional" "$1" ;;
  point-barrow) set -- Point_Barrow "Point Barrow SEC.tif" 99 60000 "the Point Barrow sectional" "$1" ;;
  hawaiian-islands) set -- Hawaiian_Islands "Hawaiian Islands SEC.tif" 99 25000 "the Hawaiian Islands sectional" "$1" ;;
  baltimore-washington-tac) set -- Baltimore-Washington_TAC "Baltimore-Washington TAC.tif" 6 8000 "the Baltimore-Washington terminal area chart" "$1" ;;
  samoan-islands-inset) set -- Hawaiian_Islands "Samoan Islands Inset SEC.tif" 99 10000 "the Samoan Islands inset of the Hawaiian Islands sectional" "$1" ;;
  mariana-islands-inset) set -- Hawaiian_Islands "Mariana Islands Inset SEC.tif" 99 10000 "the Mariana Islands inset of the Hawaiian Islands sectional" "$1" ;;
  enr-l34) set -- ENR_L34 "ENR_L34.tif" 6 25000 "the IFR enroute low altitude chart L-34" "$1" ;;
  new-york) set -- New_York "New York SEC.tif" 99 25000 "the New York sectional" "$1" ;;
  western-aleutian-islands-east) set -- Western_Aleutian_Islands "Western Aleutian Islands East SEC.tif" 99 30000 "the Western Aleutian Islands East sectional" "$1" ;;
  *)
    # A chart outside the sample set, in another edition: its file is the
    # one the chart list names.
    listed=""
    if [[ -n "${VIGEO_EDITION:-}" && -n "${1:-}" ]]; then
      listed="$(cd "${root}" && cargo build --release --locked -p vigeo >&2 &&
        target/release/vigeo charts | awk -F '\t' -v name="$1" '$1 == name { print $2 }')"
    fi
    if [[ -z "${listed}" ]]; then
      echo "usage: scripts/gdal-positions.sh <chart>" >&2
      echo "  washington, point-barrow, hawaiian-islands, baltimore-washington-tac," >&2
      echo "  enr-l34, new-york, western-aleutian-islands-east, samoan-islands-inset" >&2
      echo "  or mariana-islands-inset" >&2
      echo "  With VIGEO_EDITION, any chart that \"vigeo charts\" lists." >&2
      exit 2
    fi
    set -- "" "${listed}" 0 auto "the chart ${listed%.tif}" "$1"
    ;;
esac
chart_dir="${root}/testdata/$1"
file="$2"
edition="$3"
step="$4"
label="$5"
reference="$6-ed${edition}.positions.txt"

if [[ -n "${VIGEO_EDITION:-}" ]]; then
  # Another edition: its file, its own number, and a place beside its tiles.
  chart_dir="${root}/testdata/${VIGEO_EDITION}/$6"
  out="${root}/out/${VIGEO_EDITION}/$6"
  reference="positions.txt"
  edition="$(sed -n 's/.*"editionNumber":\([0-9]*\).*/\1/p' "${chart_dir}/edition.json" 2>/dev/null || true)"
  edition="${edition:-not known}"
  mkdir -p "${out}"
fi

if [[ ! -f "${chart_dir}/${file}" ]]; then
  echo "error: ${file} is not in ${chart_dir}" >&2
  exit 1
fi
if [[ -z "${VIGEO_EDITION:-}" ]] &&
  ! grep -q "\"editionNumber\":${edition}," "${chart_dir}/edition.json" 2>/dev/null; then
  echo "error: testdata/ holds another edition than ${edition}, which the reference file belongs to" >&2
  exit 1
fi

# The file belongs to whoever runs this, not to the container's root.
docker run --rm -i --network none --user "$(id -u):$(id -g)" \
  --env FILE="${file}" --env STEP="${step}" --env LABEL="${label}" \
  --env EDITION="${edition}" --env REFERENCE="${reference}" \
  --volume "${chart_dir}:/data:ro" \
  --volume "${root}/scripts:/scripts:ro" \
  --volume "${out}:/out" \
  "${image}" sh -s <<'INSIDE'
set -eu
. /scripts/gdal-no-shift.sh

chart="/data/${FILE}"
# The distance between positions, in metres on the web map grid.
step="${STEP}"
operation="$(no_shift_operation "${chart}")"
size="$(gdalinfo "${chart}" | sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1 \2/p')"
width="${size% *}"
height="${size#* }"

# The grid covers the chart's outline, which GDAL takes to the web map grid
# here, and is laid on whole multiples of the step. For a chart that crosses
# the 180 degree meridian the outline lies at both edges of the web map, and
# the box is taken as scripts/gdal-tiles.sh takes it: a box wider than half
# the web map is taken again with every x west of 0 moved up by one width of
# the web map, and kept if it is narrower. The grid then runs past the east
# edge, and GDAL takes the positions there as it takes those at the west edge.
grid="$(awk -v w="${width}" -v h="${height}" 'BEGIN {
    for (i = 0; i <= 64; i++) {
      print i * w / 64, 0; print i * w / 64, h
      print 0, i * h / 64; print w, i * h / 64
    }
  }' |
  gdaltransform -output_xy -t_srs EPSG:3857 -ct "${operation}" "${chart}" |
  awk -v s="${step}" '
    function floor(v) { return v < int(v) ? int(v) - 1 : int(v) }
    function ceil(v) { return v > int(v) ? int(v) + 1 : int(v) }
    BEGIN { half = 6378137 * atan2(0, -1) }
    NR == 1 { minx = maxx = $1; miny = maxy = $2
              movedx = $1 < 0 ? $1 + 2 * half : $1; movedmin = movedmax = movedx }
    { if ($1 < minx) minx = $1; if ($1 > maxx) maxx = $1
      if ($2 < miny) miny = $2; if ($2 > maxy) maxy = $2
      movedx = $1 < 0 ? $1 + 2 * half : $1
      if (movedx < movedmin) movedmin = movedx; if (movedx > movedmax) movedmax = movedx }
    END { if (maxx - minx > half && movedmax - movedmin < maxx - minx) {
            minx = movedmin; maxx = movedmax
          }
          if (s == "auto") { s = ceil((maxx - minx) / 40 / 5000) * 5000; if (s < 5000) s = 5000 }
          printf "%d %d %d %d %d\n", floor(minx / s) * s, ceil(maxy / s) * s, s,
            ceil(maxx / s) - floor(minx / s) + 1, ceil(maxy / s) - floor(miny / s) + 1 }')"

echo "${grid}" | awk '{
    for (row = 0; row < $5; row++)
      for (column = 0; column < $4; column++)
        printf "%d %d\n", $1 + column * $3, $2 - row * $3
  }' > /tmp/positions.txt
gdaltransform -i -output_xy -t_srs EPSG:3857 -ct "${operation}" "${chart}" \
  < /tmp/positions.txt > /tmp/answers.txt

{
  echo "# Made by scripts/gdal-positions.sh with gdaltransform from $(gdal --version | sed 's/,.*//')"
  echo "# and PROJ $(proj 2>&1 | sed -n '1s/^Rel\. \([0-9.]*\).*/\1/p')."
  echo "# Chart: ${LABEL}, edition ${EDITION}, ${width} by ${height} pixels."
  echo "# Operation: ${operation}"
  echo "# The grid line gives the first position, the step in metres, the number of"
  echo "# columns and the number of rows. Positions are on the web map grid"
  echo "# (EPSG:3857) and run from west to east, then from north to south."
  echo "# grid ${grid}"
  echo "# Columns: x y, then the chart pixel and line that GDAL puts there."
  paste -d ' ' /tmp/positions.txt /tmp/answers.txt
} > "/out/${REFERENCE}"
echo "$(wc -l < /tmp/positions.txt) positions, grid ${grid}"
INSIDE
