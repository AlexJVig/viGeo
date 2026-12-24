#!/usr/bin/env bash
# Compares viGeo's reader with GDAL on the elevation files.
#
# The files are those that scripts/fetch-elevation.sh fetches, by the same
# names: n40w078, n40w079, n29w090 and n36w121. For each, GDAL, run from its
# pinned container image with no network, writes two files into the
# git-ignored out/elevation/<name>/:
#
#   gdal.f32   the samples of the one band, as they are: raw 32-bit floats,
#              little-endian, row by row from the top, with no header
#   gdal.txt   GDAL's facts about the file, one "name value" a line: width,
#              height, bands, type, color, block_x, block_y, nodata, epsg,
#              semi_major, inv_flattening, and the geotransform's six numbers
#              in GDAL's order, gt0 to gt5
#
# gdal.f32 is the data file of GDAL's ENVI format, which is the raw samples,
# beside a text header that this script checks and leaves behind. No scaling,
# masking or conversion is asked for. The facts are cut from gdalinfo's
# report, except the geotransform, which is taken from a VRT: gdalinfo prints
# it with 15 significant digits, and a VRT with 17, which give back the same
# numbers. GDAL gives the inverse flattening with 15 digits, and gives
# 298.257222101004 for n29w090 too, whose own key says 298.257222101.
#
# Then the reader's test, crates/format-geotiff/tests/elevation.rs, holds each
# file against them. It takes the names from VIGEO_ELEVATION, with spaces
# between them. CI runs this same script.
#
# Usage: scripts/compare-elevation.sh [<name>...]
#        With no name, all four are compared.
# Needs: bash, cargo, a running Docker, and the files from
#        scripts/fetch-elevation.sh.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

names=("$@")
if [[ ${#names[@]} -eq 0 ]]; then
  names=(n40w078 n40w079 n29w090 n36w121)
fi
for name in "${names[@]}"; do
  case "${name}" in
    n40w078 | n40w079 | n29w090 | n36w121) ;;
    *)
      echo "usage: scripts/compare-elevation.sh [<name>...]" >&2
      echo "  n40w078, n40w079, n29w090 or n36w121" >&2
      exit 2
      ;;
  esac
done

# Every file must be there before anything is made.
for name in "${names[@]}"; do
  if [[ ! -f "${root}/testdata/elevation/${name}/USGS_1_${name}.tif" ]]; then
    echo "error: USGS_1_${name}.tif is not in testdata/elevation/: run scripts/fetch-elevation.sh ${name}" >&2
    exit 1
  fi
done

for name in "${names[@]}"; do
  out="${root}/out/elevation/${name}"
  # An old run's files must not be taken for this run's.
  rm -f "${out}/gdal.f32" "${out}/gdal.txt"
  mkdir -p "${out}"
  echo "GDAL's samples and facts of USGS_1_${name}.tif:"

  # The files belong to whoever runs this, not to the container's root.
  docker run --rm -i --network none --user "$(id -u):$(id -g)" \
    --env FILE="USGS_1_${name}.tif" \
    --volume "${root}/testdata/elevation/${name}:/data:ro" \
    --volume "${out}:/out" \
    "${image}" sh -s <<'INSIDE'
set -eu
# No side files with statistics or the like.
export GDAL_PAM_ENABLED=NO
file="/data/${FILE}"

# The samples. The ENVI format is a file of raw samples and a text header.
# The header must say that they are 32-bit floats (data type 4), little-endian
# (byte order 0), with nothing before them.
gdal_translate -q -of ENVI -b 1 "${file}" /tmp/samples.dat
for field in "data type = 4" "byte order = 0" "header offset = 0" "bands = 1"; do
  if ! grep -qx "$(echo "${field}" | sed 's/ = / *= */')" /tmp/samples.hdr; then
    echo "error: GDAL's header does not say \"${field}\"" >&2
    exit 1
  fi
done

# One fact, a "name value" line. It stops the script if GDAL did not give it.
fact() {
  if [ -z "$2" ]; then
    echo "error: GDAL did not give $1 of ${FILE}" >&2
    exit 1
  fi
  printf '%s %s\n' "$1" "$2"
}

gdalinfo "${file}" >/tmp/info.txt
gdal_translate -q -of VRT "${file}" /tmp/samples.vrt

size="$(sed -n 's/^Size is \([0-9]*\), \([0-9]*\)$/\1 \2/p' /tmp/info.txt)"
# The bands of the file itself. The samples above are those of the first.
bands="$(grep -c '^Band [0-9]* Block=' /tmp/info.txt || true)"
band='^Band 1 Block=\([0-9]*\)x\([0-9]*\) Type=\([A-Za-z0-9]*\), ColorInterp=\([A-Za-z0-9]*\)$'
band="$(sed -n "s/${band}/\1 \2 \3 \4/p" /tmp/info.txt)"
nodata="$(sed -n 's/^  NoData Value=\(.*\)$/\1/p' /tmp/info.txt)"
# The ellipsoid and the code of the whole system, whose line alone has this
# indent.
ellipsoid="$(sed -n 's/^ *ELLIPSOID\["[^"]*",\([0-9.]*\),\([0-9.]*\),$/\1 \2/p' /tmp/info.txt)"
epsg="$(sed -n 's/^    ID\["EPSG",\([0-9]*\)\]\]$/\1/p' /tmp/info.txt)"
transform="$(sed -n 's|^ *<GeoTransform>\(.*\)</GeoTransform>$|\1|p' /tmp/samples.vrt | tr -d ' ' | tr ',' ' ')"

set -- ${size}
width="${1-}"
height="${2-}"
{
  fact width "${width}"
  fact height "${height}"
  fact bands "${bands}"
  set -- ${band}
  fact type "${3-}"
  fact color "${4-}"
  fact block_x "${1-}"
  fact block_y "${2-}"
  fact nodata "${nodata}"
  fact epsg "${epsg}"
  set -- ${ellipsoid}
  fact semi_major "${1-}"
  fact inv_flattening "${2-}"
  set -- ${transform}
  if [ "$#" -ne 6 ]; then
    echo "error: GDAL did not give six numbers of the geotransform of ${FILE}" >&2
    exit 1
  fi
  number=0
  for value in "$@"; do
    fact "gt${number}" "${value}"
    number=$((number + 1))
  done
} >/tmp/gdal.txt

# Exactly one sample of four bytes for each pixel.
bytes="$(wc -c </tmp/samples.dat)"
if [ "${bytes}" -ne $((width * height * 4)) ]; then
  echo "error: GDAL wrote ${bytes} bytes for ${width} by ${height} samples" >&2
  exit 1
fi

cp /tmp/samples.dat /out/gdal.f32
cp /tmp/gdal.txt /out/gdal.txt
cat /out/gdal.txt
INSIDE
done

cd "${root}"
VIGEO_ELEVATION="${names[*]}" cargo test --release -p vigeo-format-geotiff --test elevation --locked -- --include-ignored
