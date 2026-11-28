#!/usr/bin/env bash
# Makes the reference file that the position test compares with.
#
# A grid of positions on the web map grid is pushed through GDAL, back to
# the Washington chart, and the chart pixel and line GDAL puts at each one
# are saved under crates/cli/tests/reference. GDAL runs from its pinned
# container image, with the one no-shift operation that
# scripts/gdal-no-shift.sh describes. Nothing is installed on this machine.
#
# Usage: scripts/gdal-positions.sh
# Needs: bash, a running Docker, and the chart from scripts/fetch-sample.sh.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
chart_dir="${root}/testdata/Washington"
out="${root}/crates/cli/tests/reference"

if [[ ! -f "${chart_dir}/Washington SEC.tif" ]]; then
  echo "error: the Washington chart is not in testdata/: run scripts/fetch-sample.sh" >&2
  exit 1
fi
if ! grep -q '"editionNumber":99,' "${chart_dir}/edition.json" 2>/dev/null; then
  echo "error: testdata/ holds another edition than 99, which the reference file belongs to" >&2
  exit 1
fi

# The file belongs to whoever runs this, not to the container's root.
docker run --rm -i --network none --user "$(id -u):$(id -g)" \
  --volume "${chart_dir}:/data:ro" \
  --volume "${root}/scripts:/scripts:ro" \
  --volume "${out}:/out" \
  "${image}" sh -s <<'INSIDE'
set -eu
. /scripts/gdal-no-shift.sh

chart="/data/Washington SEC.tif"
# The distance between positions, in metres on the web map grid.
step=20000
operation="$(no_shift_operation "${chart}")"
size="$(gdalinfo "${chart}" | sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1 \2/p')"
width="${size% *}"
height="${size#* }"

# The grid covers the chart's outline, which GDAL takes to the web map grid
# here, and is laid on whole multiples of the step.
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
    NR == 1 { minx = maxx = $1; miny = maxy = $2 }
    { if ($1 < minx) minx = $1; if ($1 > maxx) maxx = $1
      if ($2 < miny) miny = $2; if ($2 > maxy) maxy = $2 }
    END { printf "%d %d %d %d %d\n", floor(minx / s) * s, ceil(maxy / s) * s, s,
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
  echo "# Chart: the Washington sectional, edition 99, ${width} by ${height} pixels."
  echo "# Operation: ${operation}"
  echo "# The grid line gives the first position, the step in metres, the number of"
  echo "# columns and the number of rows. Positions are on the web map grid"
  echo "# (EPSG:3857) and run from west to east, then from north to south."
  echo "# grid ${grid}"
  echo "# Columns: x y, then the chart pixel and line that GDAL puts there."
  paste -d ' ' /tmp/positions.txt /tmp/answers.txt
} > /out/washington-ed99.positions.txt
echo "$(wc -l < /tmp/positions.txt) positions, grid ${grid}"
INSIDE
