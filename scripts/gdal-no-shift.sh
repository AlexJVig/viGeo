# Read inside GDAL's container by gdal-positions.sh and gdal-tiles.sh. It is
# not run on its own.
#
# no_shift_operation <chart.tif> prints the one coordinate operation GDAL is
# given for a chart: undo the chart's projection on the chart's own
# ellipsoid, take the longitude and latitude as they are, and apply Web
# Mercator. That is what viGeo does.
#
# Left to itself GDAL picks among several operations. For NAD83 it shifts
# positions by up to about 0.6 m where it has a state's datum grid, and the
# pinned image has the one for Delaware and Maryland. Naming the operation
# keeps the reference free of whichever grid files an image carries.
#
# The ellipsoid is named by its axes and not as a datum, because PROJ takes
# a datum's name inside an operation as a request for a conversion through
# geocentric coordinates, which moves positions by a tenth of a millimetre.

no_shift_operation() {
  # The projection and its parameters, without any word about the datum.
  projection="$(gdalsrsinfo -o proj4 "$1" | tr ' ' '\n' | grep -E '^\+' |
    grep -vE '^\+(datum|ellps|towgs84|nadgrids|no_defs|type|a|b|rf|f)(=|$)' |
    tr '\n' ' ')"
  # The ellipsoid as GDAL reports it for the chart.
  ellipsoid="$(gdalsrsinfo -o wkt1 --single-line "$1" |
    sed -n 's/.*SPHEROID\["[^"]*",\([0-9.]*\),\([0-9.]*\).*/+a=\1 +rf=\2/p')"
  case "${projection}" in
    "+proj="*) ;;
    *)
      echo "error: GDAL gave no projection for $1" >&2
      return 1
      ;;
  esac
  if [ -z "${ellipsoid}" ]; then
    echo "error: GDAL gave no ellipsoid for $1" >&2
    return 1
  fi
  echo "+proj=pipeline +step +inv ${projection}${ellipsoid} +step +proj=webmerc +lat_0=0 +lon_0=0 +x_0=0 +y_0=0 +ellps=WGS84"
}
