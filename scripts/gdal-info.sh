#!/usr/bin/env bash
# Prints GDAL's report on a chart, for comparing with "vigeo info".
#
# GDAL runs from its official container image, so nothing is installed on
# this machine. The image's version is pinned: it is the GDAL version that
# viGeo is compared with and ported from.
#
# Usage: scripts/gdal-info.sh <chart.tif>
# Needs: bash and a running Docker.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"

if [[ $# -ne 1 || ! -f "$1" ]]; then
  echo "usage: scripts/gdal-info.sh <chart.tif>" >&2
  exit 2
fi

dir="$(cd "$(dirname "$1")" && pwd)"
file="$(basename "$1")"

# WKT1 lists the projection parameters under the names viGeo uses.
docker run --rm --network none --volume "${dir}:/data:ro" "${image}" \
  gdalinfo -wkt_format WKT1 "/data/${file}"
