#!/usr/bin/env bash
# Makes GDAL's reference tiles for a chart, to compare with viGeo's.
#
# GDAL runs from its pinned container image, so nothing is installed on this
# machine. It is set up to do what viGeo does, so that the two tile sets can
# be compared pixel by pixel:
#
# - nearest neighbor resampling,
# - every pixel projected, with no interpolation of positions,
# - the one no-shift operation that scripts/gdal-no-shift.sh describes,
# - the palette expanded to full color with transparency,
# - the zooms given here, in 256-pixel tiles,
# - each zoom below the highest made from the zoom above it by averaging,
# - blank tiles not written.
#
# "gdal raster tile" always interpolates positions within an eighth of a
# pixel and takes no coordinate operation, so the work is done in two steps.
# "gdal raster reproject" first makes one raster that lies exactly on the
# highest zoom's pixel grid, over whole tiles. "gdal raster tile" then only
# cuts it, and builds the lower zooms from those tiles.
#
# Usage: scripts/gdal-tiles.sh <chart.tif> <lowest zoom> <highest zoom> <folder>
# Needs: bash and a running Docker. The folder must be new or empty.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -ne 4 || ! -f "$1" || ! "$2" =~ ^[0-9]+$ || ! "$3" =~ ^[0-9]+$ || "$2" -gt "$3" ]]; then
  echo "usage: scripts/gdal-tiles.sh <chart.tif> <lowest zoom> <highest zoom> <folder>" >&2
  exit 2
fi

dir="$(cd "$(dirname "$1")" && pwd)"
file="$(basename "$1")"
min_zoom="$2"
zoom="$3"

# An old run's tiles must not be mixed with this run's.
if [[ -d "$4" && -n "$(ls -A "$4")" ]]; then
  echo "error: the folder $4 is not empty: choose a new one or remove it first" >&2
  exit 1
fi
mkdir -p "$4"
out="$(cd "$4" && pwd)"

# The tiles belong to whoever runs this, not to the container's root.
docker run --rm -i --network none --user "$(id -u):$(id -g)" \
  --env CHART="/data/${file}" --env ZOOM="${zoom}" --env MIN_ZOOM="${min_zoom}" \
  --volume "${dir}:/data:ro" \
  --volume "${root}/scripts:/scripts:ro" \
  --volume "${out}:/out" \
  "${image}" sh -s <<'INSIDE'
set -eu
. /scripts/gdal-no-shift.sh

operation="$(no_shift_operation "${CHART}")"
size="$(gdalinfo "${CHART}" | sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1 \2/p')"
width="${size% *}"
height="${size#* }"

# The whole tiles that hold the chart. GDAL takes every pixel corner of the
# chart's outline to the web map grid, and the box around them is widened to
# tile lines. The answer is the box, then its size in pixels.
box="$(awk -v w="${width}" -v h="${height}" 'BEGIN {
    for (i = 0; i <= w; i++) { print i, 0; print i, h }
    for (j = 0; j <= h; j++) { print 0, j; print w, j }
  }' |
  gdaltransform -output_xy -t_srs EPSG:3857 -ct "${operation}" "${CHART}" |
  awk -v zoom="${ZOOM}" '
    NR == 1 { minx = maxx = $1; miny = maxy = $2 }
    { if ($1 < minx) minx = $1; if ($1 > maxx) maxx = $1
      if ($2 < miny) miny = $2; if ($2 > maxy) maxy = $2 }
    END {
      # Half the equator, as GDAL has it: 6378137 times pi.
      half = 6378137 * atan2(0, -1)
      tile = 2 * half / 2 ^ zoom
      x0 = int((minx + half) / tile); x1 = int((maxx + half) / tile)
      y0 = int((half - maxy) / tile); y1 = int((half - miny) / tile)
      printf "%.17g,%.17g,%.17g,%.17g %d,%d\n",
        x0 * tile - half, half - (y1 + 1) * tile, (x1 + 1) * tile - half, half - y0 * tile,
        (x1 - x0 + 1) * 256, (y1 - y0 + 1) * 256
    }')"
if [ -z "${box}" ]; then
  echo "error: GDAL could not place the chart's outline on the web map grid" >&2
  exit 1
fi
echo "GDAL's raster on the grid: ${box#* } pixels at zoom ${ZOOM}" >&2

# Step 1: the palette to full color, then one exact reprojection.
gdal raster pipeline \
  read "${CHART}" ! \
  color-map --add-alpha ! \
  reproject --dst-crs EPSG:3857 --resampling nearest --error-threshold 0 \
    --transform-option "COORDINATE_OPERATION=${operation}" \
    --bbox "${box% *}" --size "${box#* }" ! \
  write /tmp/reference.tif --co COMPRESS=LZW --co TILED=YES >&2

# Step 2: cut it into tiles, and average them down to the lowest zoom.
gdal raster tile /tmp/reference.tif /out --resampling nearest \
  --overview-resampling average \
  --min-zoom "${MIN_ZOOM}" --max-zoom "${ZOOM}" --tile-size 256 \
  --skip-blank --webviewer none >&2

echo "$(find /out -name '*.png' | wc -l) tiles"
INSIDE
