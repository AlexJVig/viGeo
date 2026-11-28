#!/usr/bin/env bash
# Fetches the sample sectional into testdata/, which git ignores.
#
# The sample is the current edition of the Washington sectional. The FAA's
# chart lookup service names the edition and the download address. It needs
# no credentials.
#
# Usage: scripts/fetch-sample.sh
# Needs: bash, curl, unzip.

set -euo pipefail

chart="Washington"
lookup="https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=${chart}&edition=current&format=tiff"
# Downloads are accepted from the FAA's chart server only.
download_host="https://aeronav.faa.gov/"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest="${root}/testdata/${chart}"
stamp="${dest}/edition.json"

answer="$(curl --fail --silent --show-error --max-time 60 --proto '=https' \
  --header 'Accept: application/json' "${lookup}")"

url="$(printf '%s' "${answer}" | sed -n 's/.*"url":"\([^"]*\)".*/\1/p')"
edition_date="$(printf '%s' "${answer}" | sed -n 's/.*"editionDate":"\([^"]*\)".*/\1/p')"
edition_number="$(printf '%s' "${answer}" | sed -n 's/.*"editionNumber":\([0-9]*\).*/\1/p')"

if [[ -z "${url}" || "${url}" != "${download_host}"* ]]; then
  echo "error: the lookup service gave no usable download address." >&2
  echo "its answer was: ${answer}" >&2
  exit 1
fi

label="${chart} edition ${edition_number} (${edition_date})"

# The lookup answer is kept beside the files. If it has not changed and a
# chart is there, the current edition is already present.
if [[ -f "${stamp}" && "$(cat "${stamp}")" == "${answer}" ]] &&
  ls "${dest}"/*.tif >/dev/null 2>&1; then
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

rm -rf "${dest}"
mv "${tmp}/files" "${dest}"
printf '%s\n' "${answer}" >"${stamp}"

echo "${label} is in ${dest}:"
ls -lh "${dest}"
