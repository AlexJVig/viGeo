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
# the current one, but not the one before that. If that holds, edition 99
# can be fetched from the FAA until edition 101 comes out, about 02/18/2027.
#
# Usage: scripts/fetch-sample.sh
# Needs: bash, curl, unzip, and sha256sum or shasum.

set -euo pipefail

chart="Washington"
edition_number=99
edition_date="10/29/2026"
url="https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Washington.zip"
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

echo "Downloading ${url}"
curl --fail --location --show-error --progress-bar --max-time 1800 \
  --proto '=https' --proto-redir '=https' \
  --output "${tmp}/chart.zip" "${url}"
unzip -q "${tmp}/chart.zip" -d "${tmp}/files"

found="$(sha256 "${tmp}/files/${chart} SEC.tif")"
if [[ "${found}" != "${chart_sha256}" ]]; then
  echo "error: the downloaded chart is not ${label}." >&2
  echo "its SHA-256 is ${found}, and ${chart_sha256} was expected." >&2
  exit 1
fi

rm -rf "${dest}"
mv "${tmp}/files" "${dest}"
printf '%s\n' "${stamp}" >"${dest}/edition.json"

echo "${label} is in ${dest}:"
ls -lh "${dest}"
