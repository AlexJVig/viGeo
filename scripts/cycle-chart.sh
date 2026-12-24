#!/usr/bin/env bash
# Tiles one chart's edition in effect, and compares the tiles with GDAL.
#
# The chart is one of those "vigeo charts" lists, by its short name. Its
# edition and address come from out/current/editions.json, which
# scripts/cycle-look.sh writes. That file is made first if it is not there.
#
# 1. The chart's zip file is fetched from the FAA and unpacked into
#    testdata/current/<chart>/, which git ignores. No checksum is known for
#    an edition beforehand. So the SHA-256 of the zip file and of the chart
#    file are taken here and written down, in edition.json beside the chart
#    and in the manifest later.
# 2. scripts/compare.sh tiles the chart and compares the tiles with GDAL's,
#    as it does for the sample set, but with no saved references: see there.
#    viGeo's file gets a description and an attribution in its metadata,
#    which name the edition and say what is left out.
# 3. If every check passes, the tile file is left as
#    out/current/tiles/<chart>.pmtiles, with <chart>.json beside it, which
#    is the chart's entry for the manifest. If a check fails, nothing is
#    left there and the script fails.
#
# The entry holds the chart's kind, the edition's date as effectiveDate and
# the next edition's date as expiryDate, as editions.json gives them. An
# editions.json without them was written by an earlier form of
# scripts/cycle-look.sh. The script then stops before it fetches anything.
#
# Usage: scripts/cycle-chart.sh <chart>
# Needs: bash, cargo, curl, unzip, jq, od, a running Docker, and sha256sum
#        or shasum.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"
tiles="${root}/out/current/tiles"

if [[ $# -ne 1 ]]; then
  echo "usage: scripts/cycle-chart.sh <chart>" >&2
  exit 2
fi
name="$1"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

cd "${root}"
if [[ ! -f "${editions}" ]]; then
  scripts/cycle-look.sh
fi
entry="$(jq --compact-output --arg name "${name}" '.charts[] | select(.name == $name)' "${editions}")"
if [[ -z "${entry}" ]]; then
  echo "error: ${name} is not a chart of out/current/editions.json. Its charts are:" >&2
  jq --raw-output '.charts[] | "  \(.name)"' "${editions}" >&2
  exit 2
fi
file="$(jq --raw-output '.file' <<<"${entry}")"
number="$(jq --raw-output '.editionNumber' <<<"${entry}")"
date="$(jq --raw-output '.editionDate' <<<"${entry}")"
url="$(jq --raw-output '.url' <<<"${entry}")"
kind="$(jq --raw-output '.kind // empty' <<<"${entry}")"
effective="$(jq --raw-output '.effectiveDate // empty' <<<"${entry}")"
expiry="$(jq --raw-output '.expiryDate // empty' <<<"${entry}")"
if [[ -z "${kind}" || -z "${effective}" || -z "${expiry}" ]]; then
  echo "error: out/current/editions.json has no kind or no dates for ${name}: run scripts/cycle-look.sh again" >&2
  exit 1
fi

# An earlier run's tiles for this chart must not be taken for this run's.
rm -f "${tiles}/${name}.pmtiles" "${tiles}/${name}.json"

# Step 1: the chart. A chart that is here already, from this address and
# with the checksum that was written down for it, is not fetched again.
dest="${root}/testdata/current/${name}"
stamp="${dest}/edition.json"
tmp=""
trap '[[ -z "${tmp}" ]] || rm -rf "${tmp}"' EXIT
if [[ -f "${dest}/${file}" && -f "${stamp}" ]] &&
  [[ "$(jq --raw-output '.url' "${stamp}")" == "${url}" ]] &&
  [[ "$(jq --raw-output '.sha256' "${stamp}")" == "$(sha256 "${dest}/${file}")" ]]; then
  echo "${file} of edition ${number} (${date}) is already in ${dest}"
  zip_sha256="$(jq --raw-output '.zipSha256' "${stamp}")"
else
  mkdir -p "${root}/testdata/current"
  tmp="$(mktemp -d "${root}/testdata/current/.fetch.XXXXXX")"
  echo "Downloading ${url}"
  if ! curl --fail --location --silent --show-error --max-time 1800 --retry 2 \
    --proto '=https' --proto-redir '=https' \
    --output "${tmp}/chart.zip" "${url}"; then
    echo "error: the FAA did not give ${url}" >&2
    exit 1
  fi
  if ! unzip -q "${tmp}/chart.zip" -d "${tmp}/files" || [[ ! -f "${tmp}/files/${file}" ]]; then
    echo "error: ${url} is not a zip file that holds ${file}" >&2
    exit 1
  fi
  zip_sha256="$(sha256 "${tmp}/chart.zip")"
  rm -rf "${dest}"
  mv "${tmp}/files" "${dest}"
  rm -rf "${tmp}"
  tmp=""
fi
chart_sha256="$(sha256 "${dest}/${file}")"

# What the tiles say about themselves. The FAA asks that a tailored version
# of a chart keep the chart's notations, and these tiles leave out the
# legend and the margins. So they say so, and say where the full sheet is.
left_out="The legend, the notes and scales in the margins, and any inset maps are left out."
description="The FAA's chart ${file%.tif}, edition ${number}, dated ${date}, as map tiles. The chart is cropped to its main body. ${left_out} The FAA's full sheet is at ${url}. Not for navigation. Tiled by viGeo, https://github.com/AlexJVig/viGeo."
attribution="FAA chart. Not for navigation."
jq --null-input --compact-output \
  --arg chart "${name}" --arg file "${file}" --argjson number "${number}" \
  --arg date "${date}" --arg url "${url}" --arg zip_sha256 "${zip_sha256}" \
  --arg sha256 "${chart_sha256}" --arg description "${description}" \
  --arg attribution "${attribution}" '{
    chart: $chart, file: $file, editionNumber: $number, editionDate: $date,
    url: $url, zipSha256: $zip_sha256, sha256: $sha256,
    description: $description, attribution: $attribution
  }' >"${stamp}"
echo "${file} of edition ${number} (${date}): SHA-256 ${chart_sha256}"

# Step 2: tile and compare. What the checks print is kept, for the manifest.
out="${root}/out/current/${name}"
mkdir -p "${out}"
VIGEO_EDITION=current scripts/compare.sh "${name}" | tee "${out}/comparison.txt"

# Step 3: every check passed. The tile file gets its name, and its entry
# for the manifest is written. The zooms, the tile size and the number of
# tiles are in the line the tiler printed. The box the tiles cover is in
# the file's header, as four whole numbers of ten-millionths of a degree
# from byte 102 on: west, south, east, north. od reads them in the machine's
# own byte order, which is the file's on the machines this runs on.
summary="$(cat "${out}/vigeo.txt")"
in_summary() {
  printf '%s\n' "${summary}" | sed -n "s/^zooms \([0-9]*\) to \([0-9]*\), \([0-9]*\)-pixel tiles: \([0-9]*\) written,.*/\\$1/p"
}
# One of the lines the checks printed: the first that holds the word and
# what is to follow it. The checks run side by side, and the test program
# may have written the start of a line of its own, "test ... ", in front of
# a check's line. So the word need not stand at the start.
printed() {
  sed -n "/$1: $2/{s/^.*$1: //p;q;}" "${out}/comparison.txt"
}
positions="$(printed positions 'the farthest from GDAL')"
structure="$(printed structure '[0-9]* tiles on both sides')"
pixels="$(printed pixels '[0-9]* of [0-9]* differ')"
boundary="$(printed boundary '[0-9]* of [0-9]* chart pixels')"
memory="$(printed memory '[0-9.]* MB held at most')"
gdal="$(sed -n '1s/.* from \(GDAL [0-9.]*\).*/\1/p' "${out}/positions.txt")"
for part in "$(in_summary 1)" "$(in_summary 2)" "$(in_summary 3)" "$(in_summary 4)" \
  "${positions}" "${structure}" "${pixels}" "${boundary}" "${memory}" "${gdal}"; do
  if [[ -z "${part}" ]]; then
    echo "error: the tiler or a check did not print what the manifest needs: see ${out}/vigeo.txt and ${out}/comparison.txt" >&2
    exit 1
  fi
done
mkdir -p "${tiles}"
ln -f "${out}/vigeo.pmtiles" "${tiles}/${name}.pmtiles" 2>/dev/null ||
  cp "${out}/vigeo.pmtiles" "${tiles}/${name}.pmtiles"
jq --null-input \
  --arg name "${name}" --arg chart "${file%.tif}" --argjson number "${number}" \
  --arg date "${date}" --arg url "${url}" --arg zip_sha256 "${zip_sha256}" \
  --arg file "${file}" --arg chart_sha256 "${chart_sha256}" \
  --arg tiles "${name}.pmtiles" \
  --arg kind "${kind}" --arg effective "${effective}" --arg expiry "${expiry}" \
  --argjson bytes "$(wc -c <"${tiles}/${name}.pmtiles" | tr -d ' ')" \
  --arg tiles_sha256 "$(sha256 "${tiles}/${name}.pmtiles")" \
  --argjson min_zoom "$(in_summary 1)" --argjson max_zoom "$(in_summary 2)" \
  --argjson tile_size "$(in_summary 3)" --argjson count "$(in_summary 4)" \
  --argjson box "[$(od -An -t d4 -j 102 -N 16 "${tiles}/${name}.pmtiles" | tr -s ' \n' ' ' | sed 's/^ //; s/ $//; s/ /,/g')]" \
  --arg left_out "${left_out}" --arg gdal "${gdal}" \
  --arg positions "${positions}" --arg structure "${structure}" \
  --arg pixels "${pixels}" --arg boundary "${boundary}" \
  --arg memory "${memory}" '{
    name: $name, chart: $chart, kind: $kind,
    editionNumber: $number, editionDate: $date,
    effectiveDate: $effective, expiryDate: $expiry,
    source: { url: $url, sha256: $zip_sha256, file: $file, fileSha256: $chart_sha256 },
    tiles: {
      file: $tiles, bytes: $bytes, sha256: $tiles_sha256, format: "png",
      tileSize: $tile_size, minZoom: $min_zoom, maxZoom: $max_zoom, count: $count,
      bounds: ($box | map(. / 10000000))
    },
    leftOut: $left_out,
    comparison: {
      with: $gdal, passed: true, positions: $positions, structure: $structure,
      pixels: $pixels, boundary: $boundary, memory: $memory
    }
  }' >"${tiles}/${name}.json"
echo "${name}: every check passed, and the tiles are ${tiles}/${name}.pmtiles"
