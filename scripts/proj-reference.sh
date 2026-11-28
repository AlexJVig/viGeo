#!/usr/bin/env bash
# Makes the reference files that the projection tests compare with.
#
# For each projection it pushes a grid of positions through PROJ, forward and
# then back, and saves PROJ's answers under crates/proj/tests/reference.
# PROJ runs from the same pinned container image as GDAL, which carries
# PROJ 9.8.1. Nothing is installed on this machine.
#
# The projection definitions here and the parameters in
# crates/proj/tests/against_proj.rs must stay the same.
#
# Usage: scripts/proj-reference.sh
# Needs: bash and a running Docker.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${root}/crates/proj/tests/reference"
mkdir -p "${out}"

docker run --rm -i --network none --volume "${out}:/out" "${image}" sh -s <<'INSIDE'
set -eu

# one <name> <definition> <lon from> <lon to> <lon step> <lat from> <lat to> <lat step> [extra "lon lat" ...]
one() {
  name="$1"
  def="$2"
  shift 2
  awk -v a="$1" -v b="$2" -v s="$3" -v c="$4" -v d="$5" -v t="$6" 'BEGIN {
    for (lon = a; lon <= b + 1e-9; lon += s)
      for (lat = c; lat <= d + 1e-9; lat += t)
        printf "%.4f %.4f\n", lon, lat
  }' > /tmp/in.txt
  shift 6
  for extra in "$@"; do echo "${extra}" >> /tmp/in.txt; done
  # ${def} is split into words on purpose.
  proj -f '%.9f' ${def} < /tmp/in.txt | tr '\t' ' ' > /tmp/fwd.txt
  proj -I -f '%.13f' ${def} < /tmp/fwd.txt | tr '\t' ' ' > /tmp/inv.txt
  version="$(proj 2>&1 | head -1)"
  {
    echo "# Made by scripts/proj-reference.sh with PROJ ${version}"
    echo "# ${def}"
    echo "# Columns: longitude latitude, PROJ's x y, PROJ's inverse of that x y."
    echo "# A star means PROJ refused the position."
    # A refused position has nothing to invert: its row gets four stars.
    paste -d ' ' /tmp/in.txt /tmp/fwd.txt /tmp/inv.txt |
      awk '{ if ($3 == "*") print $1, $2, "* * * *"; else print }'
  } > "/out/${name}.txt"
  count="$(wc -l < /tmp/in.txt)"
  echo "${name}: ${count} positions"
}

# The Washington sectional. The inverse flattening is the value GDAL derives
# from the chart's keys.
one lcc-washington \
  "+proj=lcc +lat_1=38.66666666666666 +lat_2=33.33333333333334 +lat_0=38.16666666666666 +lon_0=-75.5 +x_0=0 +y_0=0 +a=6378137 +rf=298.2572221010042" \
  -85 -66 0.5 30 46 0.5 "-75.5 90" "-75.5 -90" "-75.5 91"

# Snyder's worked example, on the Clarke 1866 ellipsoid.
one lcc-snyder \
  "+proj=lcc +lat_1=33 +lat_2=45 +lat_0=23 +lon_0=-96 +x_0=0 +y_0=0 +a=6378206.4 +rf=294.978698214" \
  -125 -65 5 20 50 2.5

# A high-latitude cone with a false origin, across the date line.
one lcc-high-latitude \
  "+proj=lcc +lat_1=55 +lat_2=65 +lat_0=50 +lon_0=-154 +x_0=400000 +y_0=1000000 +a=6378137 +rf=298.257222101" \
  -180 -125 2.5 50 72 2 "175 60" "-185 60"

# A sphere.
one lcc-sphere \
  "+proj=lcc +lat_1=30 +lat_2=60 +lat_0=45 +lon_0=10 +x_0=0 +y_0=0 +R=6371000" \
  -20 40 5 25 70 5

# One standard parallel: the cone touches the ellipsoid.
one lcc-tangent \
  "+proj=lcc +lat_1=40 +lat_2=40 +lat_0=40 +lon_0=-100 +x_0=0 +y_0=0 +a=6378137 +rf=298.257222101" \
  -120 -80 4 25 55 3

# The southern hemisphere, where the cone constant is negative.
one lcc-south \
  "+proj=lcc +lat_1=-30 +lat_2=-60 +lat_0=-45 +lon_0=20 +x_0=0 +y_0=0 +a=6378137 +rf=298.257222101" \
  -10 50 5 -70 -20 5 "20 -90" "20 90"

# Web Mercator, as EPSG:3857 defines it.
one webmerc \
  "+proj=webmerc +lat_0=0 +lon_0=0 +x_0=0 +y_0=0 +ellps=WGS84" \
  -180 180 15 -85 85 5 "0 85.0511287798066" "0 -85.0511287798066" "-77.0369 38.9072" "0 90" "0 -90" "0 91"
INSIDE
