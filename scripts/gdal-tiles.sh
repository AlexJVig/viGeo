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
# - a palette expanded to full color with transparency, and a chart that is
#   in full color already given transparency,
# - the zooms given here, in 256-pixel tiles,
# - each zoom below the highest made from the zoom above it by averaging,
# - blank tiles not written,
# - cropped to a boundary, if one is given: a pixel of the highest zoom is
#   kept when its center lies inside every polygon of the boundary,
# - several charts merged with nothing mixed: each is reprojected and cropped
#   by itself, and where they overlap a chart named later lies over one
#   named earlier.
#
# "gdal raster tile" always interpolates positions within an eighth of a
# pixel and takes no coordinate operation, so the work is done in steps.
# "gdal raster reproject" first makes one raster that lies exactly on the
# highest zoom's pixel grid, over whole tiles. GDAL's warper then crops that
# raster on the same grid. With several charts, "gdal raster mosaic" lays
# their rasters over one another, on that grid still. "gdal raster tile"
# then only cuts the raster, and builds the lower zooms from those tiles.
#
# The boundary is one or more polygons on the web map (EPSG:3857) in
# well-known text, as "vigeo info" prints them for a chart it knows. A "+"
# starts another chart, with its own boundary after it.
#
# Usage: scripts/gdal-tiles.sh <chart.tif> <lowest zoom> <highest zoom> <folder> [<polygon>...]
#            [+ <chart.tif> [<polygon>...]]...
# Needs: bash and a running Docker. The folder must be new or empty.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

usage() {
  echo "usage: scripts/gdal-tiles.sh <chart.tif> <lowest zoom> <highest zoom> <folder> [<polygon>...]" >&2
  echo "           [+ <chart.tif> [<polygon>...]]..." >&2
  exit 2
}
if [[ $# -lt 4 || ! -f "$1" || ! "$2" =~ ^[0-9]+$ || ! "$3" =~ ^[0-9]+$ || "$2" -gt "$3" ]]; then
  usage
fi

min_zoom="$2"
zoom="$3"
folder="$4"
# The charts, and each one's boundary: its polygons, one to a line.
charts=("$1")
boundaries=("")
shift 4
while [[ $# -gt 0 ]]; do
  if [[ "$1" == "+" ]]; then
    if [[ $# -lt 2 || ! -f "$2" ]]; then
      usage
    fi
    charts+=("$2")
    boundaries+=("")
    shift 2
  else
    boundaries[${#boundaries[@]} - 1]+="$1"$'\n'
    shift
  fi
done

# An old run's tiles must not be mixed with this run's.
if [[ -d "${folder}" && -n "$(ls -A "${folder}")" ]]; then
  echo "error: the folder ${folder} is not empty: choose a new one or remove it first" >&2
  exit 1
fi
mkdir -p "${folder}"
out="$(cd "${folder}" && pwd)"

# Each chart's folder is the container's /data1, /data2 and so on.
given=()
for index in "${!charts[@]}"; do
  number=$((index + 1))
  dir="$(cd "$(dirname "${charts[index]}")" && pwd)"
  given+=(
    --volume "${dir}:/data${number}:ro"
    --env "CHART_${number}=/data${number}/$(basename "${charts[index]}")"
    --env "BOUNDARY_${number}=${boundaries[index]}"
  )
done

# The tiles belong to whoever runs this, not to the container's root.
docker run --rm -i --network none --user "$(id -u):$(id -g)" \
  --env CHARTS="${#charts[@]}" --env ZOOM="${zoom}" --env MIN_ZOOM="${min_zoom}" \
  "${given[@]}" \
  --volume "${root}/scripts:/scripts:ro" \
  --volume "${out}:/out" \
  "${image}" sh -s <<'INSIDE'
set -eu
. /scripts/gdal-no-shift.sh

# Steps 1 and 2 are done for each chart by itself.
boxes=""
references=""
number=1
while [ "${number}" -le "${CHARTS}" ]; do
  eval "CHART=\"\${CHART_${number}}\""
  eval "BOUNDARY=\"\${BOUNDARY_${number}}\""
  reference="/tmp/reference-${number}.tif"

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

  # Step 1: one exact reprojection, to full color with transparency. A palette
  # is expanded first. A chart in full color gets its transparency from the
  # reprojection itself.
  if gdalinfo "${CHART}" | grep -q "ColorInterp=Palette"; then
    gdal raster pipeline \
      read "${CHART}" ! \
      color-map --add-alpha ! \
      reproject --dst-crs EPSG:3857 --resampling nearest --error-threshold 0 \
        --transform-option "COORDINATE_OPERATION=${operation}" \
        --bbox "${box% *}" --size "${box#* }" ! \
      write "${reference}" --co COMPRESS=LZW --co TILED=YES >&2
  else
    gdal raster pipeline \
      read "${CHART}" ! \
      reproject --dst-crs EPSG:3857 --resampling nearest --error-threshold 0 \
        --add-alpha \
        --transform-option "COORDINATE_OPERATION=${operation}" \
        --bbox "${box% *}" --size "${box#* }" ! \
      write "${reference}" --co COMPRESS=LZW --co TILED=YES >&2
  fi

  # Step 2, with a boundary: crop to each of its polygons in turn, on the very
  # same pixel grid. The warper keeps a pixel when its center lies inside the
  # cutline. The newer "gdal raster clip" is not used: it keeps every pixel
  # the cutline touches. The warper would add a corner to the cutline at every
  # pixel along its sides, for projections that bend them. Here the cutline is
  # on the raster's own projection, so its sides are used as they are.
  printf '%s\n' "${BOUNDARY}" | while IFS= read -r polygon; do
    if [ -n "${polygon}" ]; then
      gdalwarp -q -r near -et 0 --config GDALWARP_DENSIFY_CUTLINE NO \
        -cutline "${polygon}" -cutline_srs EPSG:3857 \
        -te $(echo "${box% *}" | tr ',' ' ') -ts $(echo "${box#* }" | tr ',' ' ') \
        -co COMPRESS=LZW -co TILED=YES "${reference}" /tmp/cropped.tif >&2
      mv /tmp/cropped.tif "${reference}"
      echo "GDAL's raster is cropped to a polygon of the boundary" >&2
    fi
  done

  boxes="${boxes} ${box% *}"
  references="${references} ${reference}"
  number=$((number + 1))
done

# Step 3, with several charts: one raster of them all, over the box around
# their boxes and on the same grid. A chart named later lies over one named
# earlier, and shows the earlier one where it is transparent itself. Nothing
# is resampled or mixed.
if [ "${CHARTS}" -eq 1 ]; then
  mv /tmp/reference-1.tif /tmp/reference.tif
else
  merged="$(printf '%s\n' ${boxes} | awk -F, -v zoom="${ZOOM}" '
    NR == 1 { minx = $1; miny = $2; maxx = $3; maxy = $4 }
    { if ($1 < minx) minx = $1; if ($2 < miny) miny = $2
      if ($3 > maxx) maxx = $3; if ($4 > maxy) maxy = $4 }
    END {
      half = 6378137 * atan2(0, -1)
      pixel = 2 * half / 2 ^ zoom / 256
      printf "%.17g,%.17g,%.17g,%.17g %.17g,%.17g\n", minx, miny, maxx, maxy, pixel, pixel
    }')"
  gdal raster mosaic -q --bbox "${merged% *}" --resolution "${merged#* }" \
    --co COMPRESS=LZW --co TILED=YES ${references} /tmp/reference.tif >&2
  rm ${references}
  echo "GDAL's rasters are merged: $(gdalinfo /tmp/reference.tif | sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1,\2/p') pixels at zoom ${ZOOM}" >&2
fi

# Step 4: cut it into tiles, and average them down to the lowest zoom.
gdal raster tile /tmp/reference.tif /out --resampling nearest \
  --overview-resampling average \
  --min-zoom "${MIN_ZOOM}" --max-zoom "${ZOOM}" --tile-size 256 \
  --skip-blank --webviewer none >&2

echo "$(find /out -name '*.png' | wc -l) tiles"
INSIDE
