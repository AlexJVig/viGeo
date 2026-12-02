#!/usr/bin/env bash
# Checks that a set of tile files is complete, and writes its manifest.
#
# out/current/tiles/ holds what scripts/cycle-chart.sh left for each chart
# that passed its comparison: <chart>.pmtiles, and <chart>.json with the
# chart's entry. The set is complete when
#
# - every chart of out/current/editions.json is there, in the edition and
#   from the address named there,
# - every tile file has the length and the SHA-256 its entry gives,
# - and no tile file is there that belongs to no chart.
#
# Anything less fails, and nothing is written. A chart whose comparison
# failed left no files, so one failed comparison fails the whole set.
#
# For a complete set this writes out/current/tiles/manifest.json: the cycle,
# a notice, the commit of viGeo that made the tiles, and the charts' entries
# in the order of their names. It also writes out/current/notes.md, the
# words that go with the set where it is published.
#
# Usage: scripts/cycle-manifest.sh
# Needs: bash, git, jq, and sha256sum or shasum.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"
tiles="${root}/out/current/tiles"
manifest="${tiles}/manifest.json"
notes="${root}/out/current/notes.md"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

if [[ ! -f "${editions}" ]]; then
  echo "error: ${editions} is missing: run scripts/cycle-look.sh" >&2
  exit 1
fi
rm -f "${manifest}" "${notes}"

# Every chart, held against its entry and its tile file.
missing=0
while IFS=$'\t' read -r name number date url; do
  entry="${tiles}/${name}.json"
  file="${tiles}/${name}.pmtiles"
  if [[ ! -f "${entry}" || ! -f "${file}" ]]; then
    echo "error: ${name} has no tiles: its comparison failed or did not run" >&2
    missing=1
    continue
  fi
  if ! jq --exit-status --argjson number "${number}" --arg date "${date}" --arg url "${url}" \
    --arg file "${name}.pmtiles" '
      .editionNumber == $number and .editionDate == $date and .source.url == $url
      and .tiles.file == $file and .comparison.passed == true
    ' "${entry}" >/dev/null; then
    echo "error: the tiles of ${name} are not of edition ${number} (${date}) from ${url}" >&2
    missing=1
    continue
  fi
  bytes="$(wc -c <"${file}" | tr -d ' ')"
  if [[ "$(jq --raw-output '.tiles.bytes' "${entry}")" != "${bytes}" ||
    "$(jq --raw-output '.tiles.sha256' "${entry}")" != "$(sha256 "${file}")" ]]; then
    echo "error: ${name}.pmtiles is not the file its entry describes" >&2
    missing=1
  fi
done < <(jq --raw-output '.charts[] | [.name, .editionNumber, .editionDate, .url] | @tsv' "${editions}")

# And nothing that belongs to no chart.
for file in "${tiles}"/*.pmtiles; do
  [[ -e "${file}" ]] || continue
  name="$(basename "${file}" .pmtiles)"
  if ! jq --exit-status --arg name "${name}" 'any(.charts[]; .name == $name)' "${editions}" >/dev/null; then
    echo "error: ${name}.pmtiles belongs to no chart of out/current/editions.json" >&2
    missing=1
  fi
done
if [[ ${missing} -ne 0 ]]; then
  echo "error: the set is not complete, and no manifest is written" >&2
  exit 1
fi

# The commit the tiles were made from, marked if the files were changed.
commit="$(git -C "${root}" describe --always --dirty --abbrev=40 --exclude '*')"
entries=()
while IFS= read -r name; do
  entries+=("${tiles}/${name}.json")
done < <(jq --raw-output '.charts | map(.name) | sort | .[]' "${editions}")

jq --slurp --arg cycle "$(jq --raw-output '.cycle' "${editions}")" --arg commit "${commit}" '{
    cycle: $cycle,
    notice: "Not for navigation. These tiles are made from the FAA'"'"'s raster charts by viGeo, whose output is not certified for navigation. Each chart is cropped to its main body, and what is left out is named with it. The FAA'"'"'s full sheet is at each chart'"'"'s source address.",
    vigeo: { repository: "https://github.com/AlexJVig/viGeo", commit: $commit },
    charts: .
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
  "",
  "Each file is one PMTiles file of PNG tiles of \(.charts[0].tiles.tileSize) pixels, on the web map grid. `manifest.json` lists every file with its length, its SHA-256, the box it covers and the FAA file it was made from.",
  "",
  "Before this was published, every chart was tiled by \(.charts[0].comparison.with) as well, and viGeo'"'"'s tiles were compared with those: positions, the set of tiles, and every pixel. A chart that fails keeps the whole set from being published. The manifest has each chart'"'"'s result.",
  "",
  "Made by viGeo at commit `\(.vigeo.commit)`. The FAA has said that its digital products are in the public domain."
' "${manifest}" >"${notes}"

echo "The set of cycle $(jq --raw-output '.cycle' "${manifest}") is complete: $(jq --raw-output '.charts | length' "${manifest}") charts."
echo "  ${manifest}"
echo "  ${notes}"
