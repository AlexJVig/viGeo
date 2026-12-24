#!/usr/bin/env bash
# Compares viGeo with GDAL on a chart.
#
# The chart is one of the sample set, named as scripts/fetch-sample.sh
# names it: washington, point-barrow, hawaiian-islands,
# baltimore-washington-tac, enr-l34, new-york or western-aleutian-islands-east,
# the one chart that crosses the 180 degree meridian. Without a name it is
# the Washington sectional.
#
# It has viGeo write its PMTiles file and GDAL cut its reference tiles into
# the git-ignored out/compare/<chart>/, then runs the comparison tests: position,
# structure, pixels, the crop boundary, the snapshot, the memory ceiling,
# the two tile sizes, and the one-pixel offsets that must fail.
# docs/comparison.md says how both sides are set up. CI runs this same
# script.
#
# washington+new-york is two charts merged into one set of tiles, with the
# New York sectional on top. Both sides merge them, and viGeo also tiles
# each chart by itself, for the checks of the merging.
# washington+baltimore-washington-tac is the same for two charts of different
# scales, with the terminal area chart on top: the sectional's full detail is
# at zoom 11 and the other's at zoom 12. They are joined at zoom 12, and
# viGeo writes up to the lower of the two, with --max-zoom. GDAL's tiles of
# zoom 12 are kept beside the others, in gdal-above/, for the checks of the
# merging.
#
# VIGEO_EDITION names another edition of a chart than the pinned one: a
# folder in testdata/ with a folder for each chart, by its name here. The
# chart may then be any chart that "vigeo charts" lists, by its name there:
# the sample set's charts have saved references, and the others have none.
# scripts/cycle-chart.sh fills testdata/current/ with the edition the FAA
# serves now, and runs this script so. GDAL then makes the reference
# positions fresh as well, and both sides go to out/<that folder>/<chart>/.
# The snapshot, the pictures and the check of the two tile sizes belong to
# the pinned edition and are passed over. A description and an attribution
# in the chart's edition.json go into viGeo's file.
#
# Usage: scripts/compare.sh [<chart>]
# Needs: bash, cargo, a running Docker, and the chart from
#        scripts/fetch-sample.sh. With VIGEO_EDITION, jq as well.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
name="${1:-washington}"
edition="${VIGEO_EDITION:-}"
# The file of one chart of the sample set, within testdata/.
file_of() {
  case "$1" in
    washington) echo "Washington/Washington SEC.tif" ;;
    point-barrow) echo "Point_Barrow/Point Barrow SEC.tif" ;;
    hawaiian-islands) echo "Hawaiian_Islands/Hawaiian Islands SEC.tif" ;;
    baltimore-washington-tac) echo "Baltimore-Washington_TAC/Baltimore-Washington TAC.tif" ;;
    enr-l34) echo "ENR_L34/ENR_L34.tif" ;;
    new-york) echo "New_York/New York SEC.tif" ;;
    western-aleutian-islands-east) echo "Western_Aleutian_Islands/Western Aleutian Islands East SEC.tif" ;;
    *) return 1 ;;
  esac
}
# The charts to tile into one set of tiles: one, or the two of a merged
# sample, of which the second lies on top.
case "${name}" in
  washington+new-york) parts=(washington new-york) ;;
  washington+baltimore-washington-tac) parts=(washington baltimore-washington-tac) ;;
  *) parts=("${name}") ;;
esac
cd "${root}"
cargo build --release --locked -p vigeo

charts=()
for part in "${parts[@]}"; do
  if [[ -n "${edition}" ]]; then
    # Another edition: the chart's file is the one the chart list names.
    file="$(target/release/vigeo charts | awk -F '\t' -v name="${part}" '$1 == name { print $2 }')"
    if [[ -z "${file}" ]]; then
      echo "error: ${part} is not a chart that vigeo lists. Its charts are:" >&2
      target/release/vigeo charts | awk -F '\t' '{ print "  " $1 }' >&2
      exit 2
    fi
    chart="${root}/testdata/${edition}/${part}/${file}"
    fetch="scripts/cycle-chart.sh ${part}"
  else
    if ! file="$(file_of "${part}")"; then
      echo "usage: scripts/compare.sh [<chart>]" >&2
      echo "  washington, point-barrow, hawaiian-islands, baltimore-washington-tac, enr-l34," >&2
      echo "  new-york, western-aleutian-islands-east, or washington+new-york or" >&2
      echo "  washington+baltimore-washington-tac for two charts merged" >&2
      echo "  With VIGEO_EDITION, any chart that \"vigeo charts\" lists." >&2
      exit 2
    fi
    chart="${root}/testdata/${file}"
    fetch="scripts/fetch-sample.sh ${part}"
  fi
  if [[ ! -f "${chart}" ]]; then
    echo "error: the chart is not in testdata/: run ${fetch}" >&2
    exit 1
  fi
  charts+=("${chart}")
done
if [[ -n "${edition}" && ${#parts[@]} -gt 1 ]]; then
  echo "error: merged charts are compared for the pinned edition only" >&2
  exit 2
fi
out="${root}/out/${edition:-compare}/${name}"

# Both tile sets are made fresh every time.
rm -rf "${out}/vigeo.pmtiles" "${out}/vigeo-256.pmtiles" "${out}/vigeo.txt" "${out}/vigeo" \
  "${out}/gdal" "${out}/gdal-above" "${out}/positions.txt"
for part in "${parts[@]}"; do
  rm -f "${out}/vigeo-${part}.pmtiles"
done
mkdir -p "${out}"

# The highest zoom in viGeo's last line of output, or nothing.
highest_zoom() {
  printf '%s\n' "$1" | sed -n 's/^zooms [0-9]* to \([0-9]*\),.*/\1/p'
}

# Merged charts are first tiled each by itself: the merged tiles must be
# those tiles laid over one another. The last line of each run names the
# chart's own full-detail zoom.
part_zooms=()
if [[ ${#parts[@]} -gt 1 ]]; then
  for index in "${!parts[@]}"; do
    own="$(target/release/vigeo tile "${charts[index]}" "${out}/vigeo-${parts[index]}.pmtiles")"
    echo "${own}"
    own_zoom="$(highest_zoom "${own}")"
    if [[ -z "${own_zoom}" ]]; then
      echo "error: vigeo did not say which zooms it chose for ${parts[index]}" >&2
      exit 1
    fi
    part_zooms+=("${own_zoom}")
  done
fi

# Charts whose full detail is at different zooms are of different scales.
# They are joined at the highest of those zooms, and viGeo writes no higher
# than the lowest: it refuses the run without --max-zoom. Tiles of 256 pixels
# have the pixels of the default tiles one zoom finer. For charts of one
# zoom, and for one chart, these two lists stay empty.
lowest_own=""
highest_own=""
for zoom in ${part_zooms[@]+"${part_zooms[@]}"}; do
  if [[ -z "${lowest_own}" || "${zoom}" -lt "${lowest_own}" ]]; then
    lowest_own="${zoom}"
  fi
  if [[ -z "${highest_own}" || "${zoom}" -gt "${highest_own}" ]]; then
    highest_own="${zoom}"
  fi
done
merged_zoom=()
small_zoom=()
if [[ "${lowest_own}" != "${highest_own}" ]]; then
  merged_zoom=(--max-zoom "${lowest_own}")
  small_zoom=(--max-zoom "$((lowest_own + 1))")
fi

# viGeo writes one PMTiles file. Its last line of output names the zooms it
# chose, and GDAL is given the same ones. It works with 8 threads here,
# whatever the machine has: that is the most it takes by itself with tiles of
# 512 pixels, and where it holds the most memory within its budget. The file
# is the same bytes with any number.
# Another edition's file says what it is, if its stamp has the words.
about=()
stamp="$(dirname "${charts[0]}")/edition.json"
if [[ -n "${edition}" && -f "${stamp}" ]]; then
  for key in description attribution; do
    text="$(jq -r --arg key "${key}" '.[$key] // empty' "${stamp}")"
    if [[ -n "${text}" ]]; then
      about+=("--${key}" "${text}")
    fi
  done
fi
summary="$(target/release/vigeo tile "${charts[@]}" "${out}/vigeo.pmtiles" --threads 8 \
  ${merged_zoom[@]+"${merged_zoom[@]}"} ${about[@]+"${about[@]}"})"
echo "${summary}"
# The line is kept for the memory ceiling test, which reads from it how much
# memory this run held at most.
printf '%s\n' "${summary}" > "${out}/vigeo.txt"
zooms="$(printf '%s\n' "${summary}" | sed -n 's/^zooms \([0-9]*\) to \([0-9]*\),.*/\1 \2/p')"
if [[ -z "${zooms}" ]]; then
  echo "error: vigeo did not say which zooms it chose" >&2
  exit 1
fi
# The same line names the tile size, which GDAL is given as well: a zoom
# means something only together with a tile size.
tile_size="$(printf '%s\n' "${summary}" | sed -n 's/^zooms [0-9]* to [0-9]*, \([0-9]*\)-pixel tiles:.*/\1/p')"
if [[ -z "${tile_size}" ]]; then
  echo "error: vigeo did not say which tile size it chose" >&2
  exit 1
fi

# The same chart or charts again in tiles of 256 pixels, which the program
# still makes on request. GDAL is not given them: the test holds this set
# against the one above, each tile of which must be four of these laid two
# by two. They belong to the pinned edition, as the snapshot does.
if [[ -z "${edition}" ]]; then
  echo "256-pixel tiles, for the check of the two tile sizes:"
  target/release/vigeo tile "${charts[@]}" "${out}/vigeo-256.pmtiles" --tile-size 256 \
    ${small_zoom[@]+"${small_zoom[@]}"}
fi

# viGeo crops a chart it knows to its boundary, and reports that boundary as
# polygons on the web map: a pixel is kept when its center is inside every
# one of them. GDAL crops its raster to the same polygons. It is given the
# first chart and that chart's boundary, and after a "+" each further chart
# and its boundary. A chart whose own zoom is lower than the highest one is
# made at its own zoom, and GDAL is told it with "zoom=".
gdal_zoom="${zooms#* }"
if [[ -n "${highest_own}" && "${highest_own}" -gt "${gdal_zoom}" ]]; then
  gdal_zoom="${highest_own}"
fi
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
  if [[ ${#parts[@]} -gt 1 && "${part_zooms[index]}" -lt "${gdal_zoom}" ]]; then
    given+=("zoom=${part_zooms[index]}")
  fi
  given+=("${boundary[@]}")
done
scripts/gdal-tiles.sh "${charts[0]}" "${zooms% *}" "${gdal_zoom}" "${tile_size}" "${out}/gdal" "${given[@]}"

# GDAL's tiles of the zooms above the highest one that viGeo writes go to a
# folder of their own, so that gdal/ holds the zooms viGeo wrote and no
# others.
for ((zoom = ${zooms#* } + 1; zoom <= gdal_zoom; zoom++)); do
  mkdir -p "${out}/gdal-above"
  mv "${out}/gdal/${zoom}" "${out}/gdal-above/${zoom}"
done

# Another edition has no saved reference positions, so GDAL makes them now.
if [[ -n "${edition}" ]]; then
  scripts/gdal-positions.sh "${name}"
fi

VIGEO_SAMPLE="${name}" cargo test --release --locked -p vigeo --test against_gdal -- --include-ignored --nocapture
