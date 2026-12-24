#!/usr/bin/env bash
# Checks that a set of tile files is complete, and writes its manifest.
#
# out/current/tiles/ holds what scripts/cycle-chart.sh left for each chart
# that passed its comparison: <chart>.pmtiles, and <chart>.json with the
# chart's entry. out/current/regions/ holds what scripts/cycle-region.sh left
# for each region that passed its check: <region>-overview.pmtiles, and
# <region>.json with the region's entry. The set is complete when
#
# - every chart of out/current/editions.json is there, in the edition and
#   from the address named there, with the kind, the date the edition takes
#   effect and the date it expires named there,
# - every tile file has the length and the SHA-256 its entry gives,
# - no tile file is there that belongs to no chart,
# - every region of editions.json has its entry and its overview file, with
#   the charts and the top zoom named there, and with the length and the
#   SHA-256 the entry gives,
# - every chart of a region is a chart of the set, and no overview file has
#   the name of a chart's tile file,
# - and no .pmtiles file in out/current/regions/ is there that is no
#   region's overview.
#
# Anything less fails, and nothing is written. A chart whose comparison
# failed left no files, so one failed comparison fails the whole set. So does
# a region whose check failed.
#
# Each chart of editions.json must have a kind, an effectiveDate and an
# expiryDate, and the file must have a list of regions, as
# scripts/cycle-look.sh writes them. If not, this stops before it holds any
# entry against it. --chart does not need the list of regions.
#
# For a complete set this writes out/current/tiles/manifest.json: the cycle,
# a notice, the commit of viGeo that made the tiles, the charts' entries in
# the order of their names, and the regions' entries in the order of theirs.
# It also writes out/current/notes.md, the words that go with the set where
# it is published.
#
# It can be called in four ways.
#
# - With no argument it does all of the above, for a set whose tile files
#   are all in out/current/tiles/ and out/current/regions/ at once.
# - With --chart <chart> it holds that one chart's entry and tile file
#   against out/current/editions.json, as above, and does no more. It writes
#   nothing and removes nothing.
# - With --region <region> it does the same for one region's entry and
#   overview file.
# - With --entries it does what the first way does, but does not look at the
#   tile files: only at the entries. It is for a set whose tile files were
#   taken one at a time, because the whole set is more than a runner's disk
#   holds (see scripts/cycle-publish.sh). Each file was held with --chart or
#   --region when it was there, and was deleted after it had been published.
#   An entry holds its file's length and SHA-256, so the manifest still says
#   what each file was. A tile file that belongs to no chart or region still
#   fails.
#
# Usage: scripts/cycle-manifest.sh [--chart <chart> | --region <region> | --entries]
# Needs: bash, git, jq, and sha256sum or shasum.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"
tiles="${root}/out/current/tiles"
regions_dir="${root}/out/current/regions"
manifest="${tiles}/manifest.json"
notes="${root}/out/current/notes.md"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

usage() {
  echo "usage: scripts/cycle-manifest.sh [--chart <chart> | --region <region> | --entries]" >&2
  exit 2
}

# One chart's entry, held against what the FAA's answer says of the chart.
# The arguments are the chart's name, edition number, edition date, address,
# kind, effective date and expiry date, and 1 if the tile file is to be held
# against the entry as well, or 0 if only the entry is. Says what is wrong
# and returns 1 if something is.
check_chart() {
  local name="$1" number="$2" date="$3" url="$4"
  local kind="$5" effective="$6" expiry="$7" with_file="$8"
  local entry="${tiles}/${name}.json"
  local file="${tiles}/${name}.pmtiles"
  local bytes
  if [[ ! -f "${entry}" ]] || [[ "${with_file}" -eq 1 && ! -f "${file}" ]]; then
    echo "error: ${name} has no tiles: its comparison failed or did not run" >&2
    return 1
  fi
  if ! jq --exit-status --argjson number "${number}" --arg date "${date}" --arg url "${url}" \
    --arg file "${name}.pmtiles" '
      .editionNumber == $number and .editionDate == $date and .source.url == $url
      and .tiles.file == $file and .comparison.passed == true
    ' "${entry}" >/dev/null; then
    echo "error: the tiles of ${name} are not of edition ${number} (${date}) from ${url}" >&2
    return 1
  fi
  if ! jq --exit-status --arg kind "${kind}" --arg effective "${effective}" --arg expiry "${expiry}" '
      .kind == $kind and .effectiveDate == $effective and .expiryDate == $expiry
    ' "${entry}" >/dev/null; then
    echo "error: the entry of ${name} does not have the kind and dates of out/current/editions.json: kind ${kind}, effectiveDate ${effective}, expiryDate ${expiry}" >&2
    return 1
  fi
  if [[ "${with_file}" -eq 1 ]]; then
    bytes="$(wc -c <"${file}" | tr -d ' ')"
    if [[ "$(jq --raw-output '.tiles.bytes' "${entry}")" != "${bytes}" ||
      "$(jq --raw-output '.tiles.sha256' "${entry}")" != "$(sha256 "${file}")" ]]; then
      echo "error: ${name}.pmtiles is not the file its entry describes" >&2
      return 1
    fi
  fi
}

# One region's entry, held against what editions.json says of the region.
# The arguments are the region's name, and 1 if the overview file is to be
# held against the entry as well, or 0 if only the entry is. Says what is
# wrong and returns 1 if something is.
check_region() {
  local name="$1" with_file="$2"
  local entry="${regions_dir}/${name}.json"
  local file="${regions_dir}/${name}-overview.pmtiles"
  local region bytes
  region="$(jq --compact-output --arg name "${name}" '.regions[] | select(.name == $name)' "${editions}")"
  if [[ ! -f "${entry}" ]] || [[ "${with_file}" -eq 1 && ! -f "${file}" ]]; then
    echo "error: the region ${name} has no overview: its check failed or did not run" >&2
    return 1
  fi
  if ! jq --exit-status --argjson region "${region}" --arg file "${name}-overview.pmtiles" '
      .name == $region.name and .charts == $region.charts
      and .overview.maxZoom == $region.overviewMaxZoom and .overview.file == $file
    ' "${entry}" >/dev/null; then
    echo "error: the entry of the region ${name} does not have what out/current/editions.json says of it: the charts $(jq --raw-output '.charts | join(" ")' <<<"${region}"), in that order, and an overview up to zoom $(jq --raw-output '.overviewMaxZoom' <<<"${region}") in ${name}-overview.pmtiles" >&2
    return 1
  fi
  if [[ "${with_file}" -eq 1 ]]; then
    bytes="$(wc -c <"${file}" | tr -d ' ')"
    if [[ "$(jq --raw-output '.overview.bytes' "${entry}")" != "${bytes}" ||
      "$(jq --raw-output '.overview.sha256' "${entry}")" != "$(sha256 "${file}")" ]]; then
      echo "error: ${name}-overview.pmtiles is not the file its entry describes" >&2
      return 1
    fi
  fi
}

# What check_chart is given for each chart of editions.json, in jq. The
# fields are read back as lines with tabs, so none of them may be empty:
# check_fields sees to that for the last three.
charts_of='.charts[] | [.name, .editionNumber, .editionDate, .url, .kind, .effectiveDate, .expiryDate]'

# Stops if editions.json has no list of regions.
check_regions() {
  if ! jq --exit-status 'has("regions")' "${editions}" >/dev/null; then
    echo "error: out/current/editions.json has no regions: run scripts/cycle-look.sh again" >&2
    exit 1
  fi
}

# Stops if a chart of editions.json has no kind or no dates.
check_fields() {
  local name
  name="$(jq --raw-output '
      [ .charts[]
        | select((.kind // "") == "" or (.effectiveDate // "") == ""
                 or (.expiryDate // "") == "")
        | .name ][0] // empty
    ' "${editions}")"
  if [[ -n "${name}" ]]; then
    echo "error: out/current/editions.json has no kind or no dates for ${name}: run scripts/cycle-look.sh again" >&2
    exit 1
  fi
}

# The first way and --entries: every chart and region of editions.json, held
# against its entry (and its tile file, if the argument is 1), and no tile
# file that belongs to no chart or region. If the set is not complete, this
# fails.
check_set() {
  local with_file="$1" missing=0
  local name number date url kind effective expiry file line
  while IFS=$'\t' read -r name number date url kind effective expiry; do
    check_chart "${name}" "${number}" "${date}" "${url}" \
      "${kind}" "${effective}" "${expiry}" "${with_file}" || missing=1
  done < <(jq --raw-output "${charts_of} | @tsv" "${editions}")

  # And nothing that belongs to no chart.
  for file in "${tiles}"/*.pmtiles; do
    [[ -e "${file}" ]] || continue
    name="$(basename "${file}" .pmtiles)"
    if ! jq --exit-status --arg name "${name}" 'any(.charts[]; .name == $name)' "${editions}" >/dev/null; then
      echo "error: ${name}.pmtiles belongs to no chart of out/current/editions.json" >&2
      missing=1
    fi
  done

  # The regions, each with its overview.
  while IFS= read -r name; do
    check_region "${name}" "${with_file}" || missing=1
  done < <(jq --raw-output '.regions[].name' "${editions}")
  while IFS= read -r line; do
    echo "error: ${line}" >&2
    missing=1
  done < <(jq --raw-output '
      [.charts[].name] as $charts
      | .regions[]
      | .name as $region
      | (.charts[]
         | . as $chart
         | select($charts | index($chart) | not)
         | "the region \($region) names \($chart), which is no chart of out/current/editions.json"),
        ("\($region)-overview" as $overview
         | select($charts | index($overview))
         | "the overview of the region \($region) has the name of the tile file of the chart \($overview)")
    ' "${editions}")

  # And nothing that is no region's overview.
  for file in "${regions_dir}"/*.pmtiles; do
    [[ -e "${file}" ]] || continue
    name="$(basename "${file}")"
    if ! jq --exit-status --arg name "${name}" \
      'any(.regions[]; "\(.name)-overview.pmtiles" == $name)' "${editions}" >/dev/null; then
      echo "error: ${name} in out/current/regions/ is no region's overview of out/current/editions.json" >&2
      missing=1
    fi
  done
  if [[ ${missing} -ne 0 ]]; then
    echo "error: the set is not complete, and no manifest is written" >&2
    exit 1
  fi
}

# --chart: one chart of editions.json, held against its entry and its file.
check_one() {
  local name="$1" line number date url kind effective expiry
  line="$(jq --raw-output --arg name "${name}" \
    "${charts_of} | select(.[0] == \$name) | @tsv" "${editions}")"
  if [[ -z "${line}" ]]; then
    echo "error: ${name} is not a chart of out/current/editions.json" >&2
    exit 1
  fi
  IFS=$'\t' read -r name number date url kind effective expiry <<<"${line}"
  check_chart "${name}" "${number}" "${date}" "${url}" \
    "${kind}" "${effective}" "${expiry}" 1 || exit 1
  echo "${name}: the tiles are of edition ${number} (${date}), and are the file their entry describes"
}

# --region: one region of editions.json, held against its entry and its file.
check_one_region() {
  local name="$1"
  if ! jq --exit-status --arg name "${name}" 'any(.regions[]; .name == $name)' "${editions}" >/dev/null; then
    echo "error: ${name} is not a region of out/current/editions.json" >&2
    exit 1
  fi
  check_region "${name}" 1 || exit 1
  echo "${name}: the overview is the file its entry describes"
}

# The manifest and the notes, from the entries of a complete set.
write_manifest() {
  # The commit the tiles were made from, marked if the files were changed.
  local commit name
  local entries=()
  commit="$(git -C "${root}" describe --always --dirty --abbrev=40 --exclude '*')"
  while IFS= read -r name; do
    entries+=("${tiles}/${name}.json")
  done < <(jq --raw-output '.charts | map(.name) | sort | .[]' "${editions}")
  local regions='[]'
  local region_entries=()
  while IFS= read -r name; do
    region_entries+=("${regions_dir}/${name}.json")
  done < <(jq --raw-output '.regions | map(.name) | sort | .[]' "${editions}")
  if [[ ${#region_entries[@]} -gt 0 ]]; then
    regions="$(jq --slurp --compact-output '.' "${region_entries[@]}")"
  fi

  jq --slurp --arg cycle "$(jq --raw-output '.cycle' "${editions}")" --arg commit "${commit}" \
    --argjson regions "${regions}" '{
      cycle: $cycle,
      notice: "Not for navigation. These tiles are made from the FAA'"'"'s raster charts by viGeo, whose output is not certified for navigation. Each chart is cropped to its main body, and what is left out is named with it. The FAA'"'"'s full sheet is at each chart'"'"'s source address.",
      vigeo: { repository: "https://github.com/AlexJVig/viGeo", commit: $commit },
      charts: .,
      regions: $regions
    }' "${entries[@]}" >"${manifest}"

  jq --raw-output '
    def mb: (. / 1000000 | round | tostring) + " MB";
    "This is not a release of viGeo. It holds FAA charts as map tiles, made by viGeo'"'"'s chart cycle from the editions the FAA had in effect.",
    "",
    "**Not for navigation.** viGeo'"'"'s output is not certified for navigation. Each chart is cropped to its main body: the legend, the notes and scales in the margins, and any inset maps are left out. `manifest.json` gives the address of the FAA'"'"'s full sheet for each chart.",
    "",
    "| Chart | Edition | Dated | File | Size | Zooms | Tiles |",
    "|---|---|---|---|---|---|---|",
    (.charts[] | "| \(.chart) | \(.editionNumber) | \(.editionDate) | `\(.tiles.file)` | \(.tiles.bytes | mb) | \(.tiles.minZoom) to \(.tiles.maxZoom) | \(.tiles.count) |"),
    (.regions[] | "", "`\(.overview.file)` (\(.overview.bytes | mb)) holds the \(.charts | length) charts of the region \(.name), merged, at zooms \(.overview.minZoom) to \(.overview.maxZoom). The zooms above are in the charts'"'"' own files, drawn in the order that `manifest.json` gives. It was held against those files before this was published."),
    "",
    "Each file is one PMTiles file of PNG tiles of \(.charts[0].tiles.tileSize) pixels, on the web map grid. `manifest.json` lists every file with its length, its SHA-256 and the box it covers, and each chart'"'"'s file with the FAA file it was made from.",
    "",
    "Before this was published, every chart was tiled by \(.charts[0].comparison.with) as well, and viGeo'"'"'s tiles were compared with those: positions, the set of tiles, and every pixel. A chart that fails keeps the whole set from being published. The manifest has each chart'"'"'s result.",
    "",
    "Made by viGeo at commit `\(.vigeo.commit)`. The FAA has said that its digital products are in the public domain."
  ' "${manifest}" >"${notes}"

  echo "The set of cycle $(jq --raw-output '.cycle' "${manifest}") is complete: $(jq --raw-output '.charts | length' "${manifest}") charts."
  echo "  ${manifest}"
  echo "  ${notes}"
}

if [[ $# -eq 0 ]]; then
  mode=all
elif [[ $# -eq 1 && "$1" == "--entries" ]]; then
  mode=entries
elif [[ $# -eq 2 && "$1" == "--chart" ]]; then
  mode=chart
  chart="$2"
elif [[ $# -eq 2 && "$1" == "--region" ]]; then
  mode=region
  region="$2"
else
  usage
fi

if [[ ! -f "${editions}" ]]; then
  echo "error: ${editions} is missing: run scripts/cycle-look.sh" >&2
  exit 1
fi

# An earlier run's manifest and notes must not be taken for this run's.
# --chart and --region write and remove nothing.
if [[ "${mode}" != chart && "${mode}" != region ]]; then
  rm -f "${manifest}" "${notes}"
fi
check_fields

if [[ "${mode}" == chart ]]; then
  check_one "${chart}"
  exit 0
fi
check_regions
if [[ "${mode}" == region ]]; then
  check_one_region "${region}"
  exit 0
fi

if [[ "${mode}" == all ]]; then
  check_set 1
else
  check_set 0
fi
write_manifest
