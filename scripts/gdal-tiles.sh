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
# - the zooms given here, in tiles of the size given here: a zoom number
#   means something only together with a tile size, and a tile of 512 pixels
#   at zoom z has the pixels of a tile of 256 pixels at zoom z + 1,
# - each zoom below the highest made from the zoom above it by averaging,
# - blank tiles not written,
# - cropped to a boundary, if one is given: a pixel of the highest zoom is
#   kept when its center lies inside every polygon of the boundary,
# - several charts merged with nothing mixed: each is reprojected and cropped
#   by itself, and where they overlap a chart named later lies over one
#   named earlier,
# - a chart whose own full detail is at a lower zoom than the highest, as
#   "zoom=<number>" says, made at that zoom and then brought to the highest
#   zoom's grid by repeating each of its pixels, before the merging,
# - a chart that crosses the 180 degree meridian, with its box taken past the
#   web map's east edge and its tiles made in two parts: see below.
#
# "gdal raster tile" always interpolates positions within an eighth of a
# pixel and takes no coordinate operation, so the work is done in steps.
# "gdal raster reproject" first makes one raster that lies exactly on the
# highest zoom's pixel grid, over whole tiles. GDAL's warper then crops that
# raster on the same grid. With several charts, "gdal raster mosaic" lays
# their rasters over one another, on that grid still. "gdal raster tile"
# then only cuts the raster, and builds the lower zooms from those tiles.
#
# A chart that crosses the 180 degree meridian has points at both edges of
# the web map. Its box is then taken again with every x west of 0 moved up
# by the web map's width, as viGeo does, and kept if it is the narrower: it
# runs on past the east edge. GDAL reprojects and crops that box in one
# piece, the boundary given with the web map taken twice as wide. But
# "gdal raster tile" loses without a word all of a raster that lies past the
# east edge. So the cropped raster is cut at the edge, the part east of it
# is given its true place, and the two parts are tiled one after the other
# into the same folder. No tile is written by both, as the edge is a tile
# line at every zoom. A chart that crosses is not merged with others.
#
# A chart of another scale may have its own full detail at a lower zoom than
# the highest zoom. "zoom=<number>", among that chart's arguments, names it.
# The chart's box, its exact reprojection and its crop are then made at that
# zoom, as they would be for the chart by itself. After the crop its raster is
# brought to the highest zoom's pixel grid with nearest neighbor, which
# repeats each pixel 2 by 2 for each zoom in between, and mixes nothing. The
# crop comes first, so that it keeps pixels by their centers at the chart's
# own zoom, as viGeo does. A zoom above the highest one is refused, and so is
# a zoom for a chart that crosses the 180 degree meridian.
#
# The boundary is one or more polygons on the web map (EPSG:3857) in
# well-known text, as "vigeo info" prints them for a chart it knows. A "+"
# starts another chart, with its own zoom, if it needs one, and its own
# boundary after it.
#
# Usage: scripts/gdal-tiles.sh <chart.tif> <lowest zoom> <highest zoom> <tile size> <folder>
#            [zoom=<number>] [<polygon>...] [+ <chart.tif> [zoom=<number>] [<polygon>...]]...
# The zooms and the tile size are the ones "vigeo tile" prints in its last
# line. The tile size is in pixels, and has no default.
# Needs: bash and a running Docker. The folder must be new or empty.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

usage() {
  echo "usage: scripts/gdal-tiles.sh <chart.tif> <lowest zoom> <highest zoom> <tile size> <folder>" >&2
  echo "           [zoom=<number>] [<polygon>...] [+ <chart.tif> [zoom=<number>] [<polygon>...]]..." >&2
  exit 2
}
if [[ $# -lt 5 || ! -f "$1" || ! "$2" =~ ^[0-9]+$ || ! "$3" =~ ^[0-9]+$ || "$2" -gt "$3" ||
  ! "$4" =~ ^[1-9][0-9]*$ ]]; then
  usage
fi

min_zoom="$2"
zoom="$3"
tile_size="$4"
folder="$5"
# The charts, each one's boundary: its polygons, one to a line, and each
# one's own zoom, empty for a chart that is made at the highest zoom.
charts=("$1")
boundaries=("")
own_zooms=("")
shift 5
while [[ $# -gt 0 ]]; do
  if [[ "$1" == "+" ]]; then
    if [[ $# -lt 2 || ! -f "$2" ]]; then
      usage
    fi
    charts+=("$2")
    boundaries+=("")
    own_zooms+=("")
    shift 2
  elif [[ "$1" == zoom=* ]]; then
    value="${1#zoom=}"
    if [[ ! "${value}" =~ ^(0|[1-9][0-9]*)$ ]]; then
      usage
    fi
    if [[ -n "${own_zooms[${#own_zooms[@]} - 1]}" ]]; then
      echo "error: a chart is given a zoom of its own twice" >&2
      exit 2
    fi
    if [[ "${value}" -gt "${zoom}" ]]; then
      echo "error: zoom=${value} is above the highest zoom, ${zoom}" >&2
      exit 2
    fi
    own_zooms[${#own_zooms[@]} - 1]="${value}"
    shift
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
  if [[ -n "${own_zooms[index]}" ]]; then
    given+=(--env "ZOOM_${number}=${own_zooms[index]}")
  fi
done

# The tiles belong to whoever runs this, not to the container's root.
docker run --rm -i --network none --user "$(id -u):$(id -g)" \
  --env CHARTS="${#charts[@]}" --env ZOOM="${zoom}" --env MIN_ZOOM="${min_zoom}" \
  --env TILE_SIZE="${tile_size}" \
  "${given[@]}" \
  --volume "${root}/scripts:/scripts:ro" \
  --volume "${out}:/out" \
  "${image}" sh -s <<'INSIDE'
set -eu
. /scripts/gdal-no-shift.sh

# Steps 1 and 2 are done for each chart by itself.
boxes=""
references=""
# The box of a chart that runs past the web map's east edge, and its size.
crossing=""
number=1
while [ "${number}" -le "${CHARTS}" ]; do
  eval "CHART=\"\${CHART_${number}}\""
  eval "BOUNDARY=\"\${BOUNDARY_${number}}\""
  eval "OWN_ZOOM=\"\${ZOOM_${number}:-}\""
  # The zoom that this chart's raster is made at: its own, if it has one.
  chart_zoom="${OWN_ZOOM:-${ZOOM}}"
  reference="/tmp/reference-${number}.tif"

  operation="$(no_shift_operation "${CHART}")"
  size="$(gdalinfo "${CHART}" | sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1 \2/p')"
  width="${size% *}"
  height="${size#* }"

  # The whole tiles that hold the chart. GDAL takes every pixel corner of the
  # chart's outline to the web map grid, and the box around them is widened to
  # tile lines. A tile covers the same ground at a zoom whatever its size in
  # pixels, so only the box's size in pixels depends on the tile size. The
  # answer is the box, then its size in pixels.
  box="$(awk -v w="${width}" -v h="${height}" 'BEGIN {
      for (i = 0; i <= w; i++) { print i, 0; print i, h }
      for (j = 0; j <= h; j++) { print 0, j; print w, j }
    }' |
    gdaltransform -output_xy -t_srs EPSG:3857 -ct "${operation}" "${CHART}" |
    awk -v zoom="${chart_zoom}" -v tile_size="${TILE_SIZE}" '
      # Half the equator, as GDAL has it: 6378137 times pi.
      BEGIN { half = 6378137 * atan2(0, -1) }
      NR == 1 { minx = maxx = $1; miny = maxy = $2
                movedx = $1 < 0 ? $1 + 2 * half : $1; movedmin = movedmax = movedx }
      { if ($1 < minx) minx = $1; if ($1 > maxx) maxx = $1
        if ($2 < miny) miny = $2; if ($2 > maxy) maxy = $2
        movedx = $1 < 0 ? $1 + 2 * half : $1
        if (movedx < movedmin) movedmin = movedx; if (movedx > movedmax) movedmax = movedx }
      END {
        # A box wider than half the web map is taken again with every x west
        # of 0 moved up by one width of the web map, and kept if it is
        # narrower. So a chart that crosses the 180 degree meridian gets a box
        # that runs past the east edge, and any other chart the box it always
        # had.
        if (maxx - minx > half && movedmax - movedmin < maxx - minx) {
          minx = movedmin; maxx = movedmax
        }
        tile = 2 * half / 2 ^ zoom
        x0 = int((minx + half) / tile); x1 = int((maxx + half) / tile)
        y0 = int((half - maxy) / tile); y1 = int((half - miny) / tile)
        printf "%.17g,%.17g,%.17g,%.17g %d,%d\n",
          x0 * tile - half, half - (y1 + 1) * tile, (x1 + 1) * tile - half, half - y0 * tile,
          (x1 - x0 + 1) * tile_size, (y1 - y0 + 1) * tile_size
      }')"
  if [ -z "${box}" ]; then
    echo "error: GDAL could not place the chart's outline on the web map grid" >&2
    exit 1
  fi
  echo "GDAL's raster on the grid: ${box#* } pixels at zoom ${chart_zoom}" >&2
  # A box that runs past the web map's east edge: its east side lies beyond
  # half the equator. A box that ends at the edge, on a tile line, does not.
  if echo "${box% *}" | awk -F, 'BEGIN { half = 6378137 * atan2(0, -1) } { exit !($3 > half) }'; then
    if [ "${CHARTS}" -ne 1 ]; then
      echo "error: a chart that crosses the 180 degree meridian is not merged with others" >&2
      exit 1
    fi
    if [ -n "${OWN_ZOOM}" ]; then
      echo "error: a chart that crosses the 180 degree meridian takes no zoom of its own" >&2
      exit 1
    fi
    crossing="${box}"
    echo "The chart crosses the 180 degree meridian: its raster is cut there and tiled in two parts" >&2
  fi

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

  # A chart made at a lower zoom is brought to the highest zoom's grid, over
  # the same box, with nearest neighbor: each of its pixels is repeated.
  factor=$((1 << (ZOOM - chart_zoom)))
  if [ "${factor}" -gt 1 ]; then
    grid="${box#* }"
    gdal raster reproject "${reference}" /tmp/finer.tif --resampling nearest --error-threshold 0 \
      --bbox "${box% *}" --size "$((${grid%,*} * factor)),$((${grid#*,} * factor))" \
      --co COMPRESS=LZW --co TILED=YES >&2
    mv /tmp/finer.tif "${reference}"
    echo "GDAL's raster was made at zoom ${chart_zoom}, and each pixel is repeated ${factor} by ${factor} to reach zoom ${ZOOM}" >&2
  fi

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
  merged="$(printf '%s\n' ${boxes} | awk -F, -v zoom="${ZOOM}" -v tile_size="${TILE_SIZE}" '
    NR == 1 { minx = $1; miny = $2; maxx = $3; maxy = $4 }
    { if ($1 < minx) minx = $1; if ($2 < miny) miny = $2
      if ($3 > maxx) maxx = $3; if ($4 > maxy) maxy = $4 }
    END {
      half = 6378137 * atan2(0, -1)
      pixel = 2 * half / 2 ^ zoom / tile_size
      printf "%.17g,%.17g,%.17g,%.17g %.17g,%.17g\n", minx, miny, maxx, maxy, pixel, pixel
    }')"
  gdal raster mosaic -q --bbox "${merged% *}" --resolution "${merged#* }" \
    --co COMPRESS=LZW --co TILED=YES ${references} /tmp/reference.tif >&2
  rm ${references}
  echo "GDAL's rasters are merged: $(gdalinfo /tmp/reference.tif | sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1,\2/p') pixels at zoom ${ZOOM}" >&2
fi

# Step 4: cut it into tiles, and average them down to the lowest zoom.
if [ -z "${crossing}" ]; then
  gdal raster tile /tmp/reference.tif /out --resampling nearest \
    --overview-resampling average \
    --min-zoom "${MIN_ZOOM}" --max-zoom "${ZOOM}" --tile-size "${TILE_SIZE}" \
    --skip-blank --webviewer none >&2
else
  # The raster is cut at the web map's east edge, which is a tile line at
  # every zoom. The part west of it keeps its place. The part east of it is
  # given its true place, one web map's width to the west. The numbers: the
  # columns of each part, then the east part's upper left and lower right.
  cut="$(awk -v box="${crossing% *}" -v size="${crossing#* }" -v zoom="${ZOOM}" \
    -v tile_size="${TILE_SIZE}" 'BEGIN {
      split(box, b, ","); split(size, n, ",")
      half = 6378137 * atan2(0, -1)
      tile = 2 * half / 2 ^ zoom
      west = (2 ^ zoom - int((b[1] + half) / tile + 0.5)) * tile_size
      printf "%d %d %d %.17g %.17g %.17g %.17g\n", west, n[1] - west, n[2],
        -half, b[4], b[3] - 2 * half, b[2]
    }')"
  set -- ${cut}
  gdal_translate -q -srcwin 0 0 "$1" "$3" \
    -co COMPRESS=LZW -co TILED=YES /tmp/reference.tif /tmp/west.tif >&2
  gdal_translate -q -srcwin "$1" 0 "$2" "$3" -a_ullr "$4" "$5" "$6" "$7" \
    -co COMPRESS=LZW -co TILED=YES /tmp/reference.tif /tmp/east.tif >&2
  echo "GDAL's raster is cut at the 180 degree meridian: $1 and $2 pixels wide" >&2
  rm /tmp/reference.tif

  tile_part() {
    gdal raster tile "$1" /out --resampling nearest \
      --overview-resampling average \
      --min-zoom "${MIN_ZOOM}" --max-zoom "${ZOOM}" --tile-size "${TILE_SIZE}" \
      --skip-blank --webviewer none >&2
  }
  # Every tile in the folder, one to a line: its checksum and its name, in
  # the order of the names.
  tiles_made() {
    find /out -type f -name '*.png' -exec md5sum {} + | sort -k 2
  }
  # Whether every tile on the list that is read lies on one side of the 180
  # degree meridian: "east" of it, in the small columns of its zoom, or
  # "west" of it, in the large ones.
  on_the_side() {
    awk -v side="$1" '{
        n = split($2, p, "/"); zoom = p[n - 2]; column = p[n - 1]
        if (side == "east" ? column >= 2 ^ (zoom - 1) : column < 2 ^ (zoom - 1)) wrong++
      }
      END { exit wrong > 0 }'
  }
  tile_part /tmp/west.tif
  tiles_made > /tmp/west.md5
  tile_part /tmp/east.tif
  tiles_made > /tmp/both.md5
  # The part west of the edge wrote only tiles at the large columns, and the
  # part east of it only tiles at the small ones. The first part's tiles are
  # as they were after the second: so no tile was written by both.
  if ! on_the_side west < /tmp/west.md5 ||
    ! grep -vxFf /tmp/west.md5 /tmp/both.md5 | on_the_side east ||
    [ -n "$(grep -vxFf /tmp/both.md5 /tmp/west.md5)" ]; then
    echo "error: a tile was written by both parts of the raster" >&2
    exit 1
  fi
  echo "No tile is written by both parts: $(wc -l < /tmp/west.md5) tiles west of the meridian, $(($(wc -l < /tmp/both.md5) - $(wc -l < /tmp/west.md5))) east of it" >&2
fi

echo "$(find /out -name '*.png' | wc -l) tiles"
INSIDE
