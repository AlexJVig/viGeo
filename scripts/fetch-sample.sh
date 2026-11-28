#!/usr/bin/env bash
# Fetches the sample sectional into testdata/, which git ignores.
#
# The sample is edition 99 of the Washington sectional, dated 10/29/2026.
# The saved GDAL reports, the reference positions and the snapshot belong to
# that edition, so this fetches exactly that one and checks the chart file
# against its SHA-256.
#
# The FAA serves each edition at an address with the edition's date in it,
# and needs no credentials. On 2026-11-28 it still served the edition before
# the current one, but not the one before that. If that holds, the FAA stops
# serving edition 99 when edition 101 comes out, about 02/18/2027. So the
# FAA's file is also kept, unaltered, as a release file on viGeo's GitHub
# repo, and that copy is tried second. The FAA has said that its digital
# products are in the public domain.
#
# Usage: scripts/fetch-sample.sh
# Needs: bash, curl, unzip, and sha256sum or shasum.

set -euo pipefail

chart="Washington"
edition_number=99
edition_date="10/29/2026"
# Tried in this order: the FAA, then our copy of the FAA's file.
urls=(
  "https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Washington.zip"
  "https://github.com/AlexJVig/viGeo/releases/download/sample-chart-washington-99/Washington.zip"
)
# Of the chart file itself, "Washington SEC.tif".
chart_sha256="e2723abd05f5dbfe961ce57fde2a7f205111dddf31b5e7a3185b873cdf531412"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest="${root}/testdata/${chart}"
label="${chart} edition ${edition_number} (${edition_date})"
# The tests read the edition from this file, kept beside the chart.
stamp="{\"chart\":\"${chart}\",\"editionNumber\":${edition_number},\"editionDate\":\"${edition_date}\",\"sha256\":\"${chart_sha256}\"}"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

if [[ -f "${dest}/${chart} SEC.tif" && "$(sha256 "${dest}/${chart} SEC.tif")" == "${chart_sha256}" ]]; then
  printf '%s\n' "${stamp}" >"${dest}/edition.json"
  echo "${label} is already in ${dest}"
  exit 0
fi

mkdir -p "${root}/testdata"
tmp="$(mktemp -d "${root}/testdata/.fetch.XXXXXX")"
trap 'rm -rf "${tmp}"' EXIT

# An address counts only if it gives a zip that holds the right chart file.
fetched=""
for url in "${urls[@]}"; do
  echo "Downloading ${url}"
  rm -rf "${tmp}/chart.zip" "${tmp}/files"
  if ! curl --fail --location --show-error --progress-bar --max-time 1800 \
    --proto '=https' --proto-redir '=https' \
    --output "${tmp}/chart.zip" "${url}"; then
    echo "that address did not give the file." >&2
    continue
  fi
  if ! unzip -q "${tmp}/chart.zip" -d "${tmp}/files" ||
    [[ ! -f "${tmp}/files/${chart} SEC.tif" ]]; then
    echo "that address gave something other than the chart's zip." >&2
    continue
  fi
  found="$(sha256 "${tmp}/files/${chart} SEC.tif")"
  if [[ "${found}" != "${chart_sha256}" ]]; then
    echo "that address gave another chart file: its SHA-256 is ${found}." >&2
    continue
  fi
  fetched="${url}"
  break
done

if [[ -z "${fetched}" ]]; then
  echo "error: no address gave ${label}, whose SHA-256 is ${chart_sha256}." >&2
  exit 1
fi

rm -rf "${dest}"
mv "${tmp}/files" "${dest}"
printf '%s\n' "${stamp}" >"${dest}/edition.json"

echo "${label} is in ${dest}:"
ls -lh "${dest}"
