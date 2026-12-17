#!/usr/bin/env bash
# Fetches the sample charts into testdata/, which git ignores.
#
# The sample set is seven FAA charts, all of the edition dated 10/29/2026:
#
#   washington                 the Washington sectional
#   point-barrow               the Point Barrow sectional, in Alaska
#   hawaiian-islands           the Hawaiian Islands sectional
#   baltimore-washington-tac   the Baltimore-Washington terminal area chart
#   enr-l34                    the IFR enroute low altitude chart L-34
#   new-york                   the New York sectional, Washington's neighbor
#   western-aleutian-islands-east
#                              the east half of the Western Aleutian Islands
#                              sectional, the one chart that crosses 180 degrees
#
# The saved GDAL reports, the reference positions and the snapshots belong
# to that edition, so this fetches exactly that one and checks each chart
# file against its SHA-256. A chart's zip may hold more than the chart: the
# Hawaiian one has three inset charts, the terminal area one a flyway chart,
# and the Western Aleutian Islands one a second sectional, its west half,
# which is not in the sample set. They are unpacked beside it.
#
# The FAA serves each edition at an address with the edition's date in it,
# and needs no credentials. On 2026-11-28 it still served the edition before
# the current one, but not the one before that. If that holds, the FAA stops
# serving this edition about 02/18/2027. So the FAA's file is also kept,
# unaltered, as a release file on viGeo's GitHub repo, and that copy is
# tried second. Every chart of the sample set but the Western Aleutian
# Islands one has such a copy. The FAA has said that its digital products are
# in the public domain.
#
# Usage: scripts/fetch-sample.sh [<chart>...]
#        With no name, all seven are fetched.
# Needs: bash, curl, unzip, and sha256sum or shasum.

set -euo pipefail

edition_date="10/29/2026"
faa="https://aeronav.faa.gov"
ours="https://github.com/AlexJVig/viGeo/releases/download"

# One line for each chart: its name here, its folder in testdata/, the chart
# file, its edition number by the FAA's edition service, the file's SHA-256,
# and the addresses to try, in order, with spaces between them.
charts="
washington|Washington|Washington SEC.tif|99|e2723abd05f5dbfe961ce57fde2a7f205111dddf31b5e7a3185b873cdf531412|${faa}/visual/10-29-2026/sectional-files/Washington.zip ${ours}/sample-chart-washington-99/Washington.zip
point-barrow|Point_Barrow|Point Barrow SEC.tif|99|87cc7b08c70ace8c8615bcf8640a964983b9eb0866cb503fa95de344ed6cfac3|${faa}/visual/10-29-2026/sectional-files/Point_Barrow.zip ${ours}/sample-chart-point-barrow-99/Point_Barrow.zip
hawaiian-islands|Hawaiian_Islands|Hawaiian Islands SEC.tif|99|480a89eaecff8caa287380734f54f5b064bc7aef3cbcbc2d87f668354cbb9849|${faa}/visual/10-29-2026/sectional-files/Hawaiian_Islands.zip ${ours}/sample-chart-hawaiian-islands-99/Hawaiian_Islands.zip
baltimore-washington-tac|Baltimore-Washington_TAC|Baltimore-Washington TAC.tif|6|e813c66730f77681c6182b2b90275287ac9201588ef85dc7cd58e7e9a5c81865|${faa}/visual/10-29-2026/tac-files/Baltimore-Washington_TAC.zip ${ours}/sample-chart-baltimore-washington-tac-6/Baltimore-Washington_TAC.zip
enr-l34|ENR_L34|ENR_L34.tif|6|3591fdbcf7f8ad8981841910bc6c2405debc81d50be4c97bd842bff7c54ddc20|${faa}/enroute/10-29-2026/enr_l34.zip ${ours}/sample-chart-enr-l34-6/enr_l34.zip
new-york|New_York|New York SEC.tif|99|2eb7e2b7e1eaf0d8da3bdeba62c70f1bd7781956a87f6e6d7e99411e41ea4f24|${faa}/visual/10-29-2026/sectional-files/New_York.zip ${ours}/sample-chart-new-york-99/New_York.zip
western-aleutian-islands-east|Western_Aleutian_Islands|Western Aleutian Islands East SEC.tif|99|9c2f2352dff938934813bdf35350b01681d38699373db69664a74394018fd59d|${faa}/visual/10-29-2026/sectional-files/Western_Aleutian_Islands.zip ${ours}/sample-chart-western-aleutian-islands-99/Western_Aleutian_Islands.zip
"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# The folder a download is unpacked in, removed again whatever happens.
tmp=""
trap '[[ -z "${tmp}" ]] || rm -rf "${tmp}"' EXIT

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# Fetches one chart, given its line of the list.
fetch() {
  local name folder file edition_number chart_sha256 urls
  IFS='|' read -r name folder file edition_number chart_sha256 urls <<<"$1"
  local dest="${root}/testdata/${folder}"
  local label="${file} of edition ${edition_number} (${edition_date})"
  # The tests read the edition from this file, kept beside the chart.
  local stamp="{\"chart\":\"${folder}\",\"editionNumber\":${edition_number},\"editionDate\":\"${edition_date}\",\"sha256\":\"${chart_sha256}\"}"

  if [[ -f "${dest}/${file}" && "$(sha256 "${dest}/${file}")" == "${chart_sha256}" ]]; then
    printf '%s\n' "${stamp}" >"${dest}/edition.json"
    echo "${label} is already in ${dest}"
    return 0
  fi

  mkdir -p "${root}/testdata"
  tmp="$(mktemp -d "${root}/testdata/.fetch.XXXXXX")"
  # An address counts only if it gives a zip that holds the right chart file.
  local fetched="" url found
  for url in ${urls}; do
    echo "Downloading ${url}"
    rm -rf "${tmp}/chart.zip" "${tmp}/files"
    if ! curl --fail --location --show-error --progress-bar --max-time 1800 \
      --proto '=https' --proto-redir '=https' \
      --output "${tmp}/chart.zip" "${url}"; then
      echo "that address did not give the file." >&2
      continue
    fi
    if ! unzip -q "${tmp}/chart.zip" -d "${tmp}/files" ||
      [[ ! -f "${tmp}/files/${file}" ]]; then
      echo "that address gave something other than the chart's zip." >&2
      continue
    fi
    found="$(sha256 "${tmp}/files/${file}")"
    if [[ "${found}" != "${chart_sha256}" ]]; then
      echo "that address gave another chart file: its SHA-256 is ${found}." >&2
      continue
    fi
    fetched="${url}"
    break
  done

  if [[ -z "${fetched}" ]]; then
    echo "error: no address gave ${label}, whose SHA-256 is ${chart_sha256}." >&2
    return 1
  fi

  rm -rf "${dest}"
  mv "${tmp}/files" "${dest}"
  rm -rf "${tmp}"
  tmp=""
  printf '%s\n' "${stamp}" >"${dest}/edition.json"

  echo "${label} is in ${dest}:"
  ls -lh "${dest}"
}

# The charts that were asked for, or all of them.
wanted=("$@")
if [[ ${#wanted[@]} -eq 0 ]]; then
  while IFS='|' read -r name _; do
    [[ -n "${name}" ]] && wanted+=("${name}")
  done <<<"${charts}"
fi

for name in "${wanted[@]}"; do
  line=""
  while IFS= read -r candidate; do
    [[ "${candidate%%|*}" == "${name}" && -n "${name}" ]] && line="${candidate}"
  done <<<"${charts}"
  if [[ -z "${line}" ]]; then
    echo "error: ${name} is not a sample chart. The sample charts are:" >&2
    printf '%s\n' "${charts}" | cut -d '|' -f 1 | sed '/^$/d; s/^/  /' >&2
    exit 2
  fi
  fetch "${line}"
done
