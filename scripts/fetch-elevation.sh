#!/usr/bin/env bash
# Fetches the elevation files that the reader is compared on into
# testdata/elevation/, which git ignores.
#
# They are four USGS 3DEP files of 1 arc-second. Each holds one degree of
# latitude and longitude and a thin margin around it, and is named after the
# degree's north-west corner: n40w078, n40w079, n29w090 and n36w121. Each has
# one band of 32-bit floats. Together they are about 172 MB.
#
# The USGS serves each file at an address with no date in it, and can put
# another file there. By the server's headers, two of the four were last
# changed on 2026-10-30. So the SHA-256 is what pins a file, and these are the
# files as downloaded on 2026-12-24. A copy of each, unaltered, is to be kept
# as a release file on viGeo's GitHub repo, and that copy is tried second.
#
# A file that is there with the right SHA-256 is left alone. A download goes
# to a temporary folder first, and is moved in only if its SHA-256 is right.
#
# Usage: scripts/fetch-elevation.sh [<name>...]
#        With no name, all four are fetched.
# Needs: bash, curl, and sha256sum or shasum.

set -euo pipefail

usgs="https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/1/TIFF/current"
ours="https://github.com/AlexJVig/viGeo/releases/download/sample-elevation-2026-12-24"

# One line for each file: its name, its file's SHA-256, and the addresses to
# try, in order, with spaces between them.
files="
n40w078|1e13eed83eaa6b7dbd1642067063306f43511a3a907b0e13aeffd7b2d4d3f077|${usgs}/n40w078/USGS_1_n40w078.tif ${ours}/USGS_1_n40w078.tif
n40w079|b6ccdb506e171cdfea2abec55e870a9f72a38003df655b0244396ddb70f0d7da|${usgs}/n40w079/USGS_1_n40w079.tif ${ours}/USGS_1_n40w079.tif
n29w090|a40fff8c6f7949a4dbb553d49154d3c84242d9615d43d970b430346b192ecb51|${usgs}/n29w090/USGS_1_n29w090.tif ${ours}/USGS_1_n29w090.tif
n36w121|224ecae26cbb0becf9466c682fd61c27ed86d2d14166ea644112b94be5a032df|${usgs}/n36w121/USGS_1_n36w121.tif ${ours}/USGS_1_n36w121.tif
"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# The folder a download goes to first, removed again whatever happens.
tmp=""
trap '[[ -z "${tmp}" ]] || rm -rf "${tmp}"' EXIT

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# Fetches one elevation file, given its line of the list.
fetch() {
  local name file_sha256 urls
  IFS='|' read -r name file_sha256 urls <<<"$1"
  local file="USGS_1_${name}.tif"
  local dest="${root}/testdata/elevation/${name}"

  local found
  if [[ -f "${dest}/${file}" ]]; then
    found="$(sha256 "${dest}/${file}")"
    if [[ "${found}" == "${file_sha256}" ]]; then
      echo "${file} is already in ${dest}"
      return 0
    fi
    echo "${dest}/${file} has the SHA-256 ${found}, not ${file_sha256}: fetching it again." >&2
  fi

  mkdir -p "${root}/testdata"
  tmp="$(mktemp -d "${root}/testdata/.fetch.XXXXXX")"
  local fetched="" url
  for url in ${urls}; do
    echo "Downloading ${url}"
    rm -f "${tmp}/${file}"
    if ! curl --fail --location --show-error --progress-bar --max-time 1800 \
      --proto '=https' --proto-redir '=https' \
      --output "${tmp}/${file}" "${url}"; then
      echo "that address did not give the file." >&2
      continue
    fi
    found="$(sha256 "${tmp}/${file}")"
    if [[ "${found}" != "${file_sha256}" ]]; then
      echo "that address gave another ${file}: its SHA-256 is ${found}, not ${file_sha256}." >&2
      continue
    fi
    fetched="${url}"
    break
  done

  if [[ -z "${fetched}" ]]; then
    echo "error: no address gave ${file} with the SHA-256 ${file_sha256}." >&2
    return 1
  fi

  mkdir -p "${dest}"
  mv "${tmp}/${file}" "${dest}/${file}"
  rm -rf "${tmp}"
  tmp=""
  echo "${file} is in ${dest}"
}

# The files that were asked for, or all of them.
wanted=("$@")
if [[ ${#wanted[@]} -eq 0 ]]; then
  while IFS='|' read -r name _; do
    [[ -n "${name}" ]] && wanted+=("${name}")
  done <<<"${files}"
fi

for name in "${wanted[@]}"; do
  line=""
  while IFS= read -r candidate; do
    [[ "${candidate%%|*}" == "${name}" && -n "${name}" ]] && line="${candidate}"
  done <<<"${files}"
  if [[ -z "${line}" ]]; then
    echo "error: ${name} is not an elevation file of the set. They are:" >&2
    printf '%s\n' "${files}" | cut -d '|' -f 1 | sed '/^$/d; s/^/  /' >&2
    exit 2
  fi
  fetch "${line}"
done
