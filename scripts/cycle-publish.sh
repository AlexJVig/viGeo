#!/usr/bin/env bash
# Puts a set of tile files into a release, one chart at a time.
#
# Each chart job of the cycle's workflow kept its tiles as an artifact,
# tiles-<chart>, which holds <chart>.pmtiles and <chart>.json. All of them
# together are more than the 14 GB of disk that a runner is sure to have. So
# this does not take them all at once. For each chart of
# out/current/editions.json, in the order of that file, it
#
# 1. downloads the chart's artifact and moves its two files into
#    out/current/tiles/,
# 2. holds them against the FAA's answer, with
#    scripts/cycle-manifest.sh --chart,
# 3. uploads the tile file to the release, and deletes it. The entry stays.
#
# When every chart is in, scripts/cycle-manifest.sh --entries checks that
# every chart has its entry and writes manifest.json and notes.md, and
# manifest.json is uploaded last.
#
# The release must exist already, as a draft. This makes no release, and
# does not publish or delete one: the workflow does that. A step that fails
# stops this, and nothing after it runs. The files that were uploaded are
# then in the draft, and the workflow removes it.
#
# Usage: GITHUB_RUN_ID=<run> scripts/cycle-publish.sh <tag>
#        GITHUB_RUN_ID is the run whose chart jobs kept the tiles. A step of
#        a workflow has it already.
# Needs: bash, gh (with GH_TOKEN, or logged in), jq, find, sort, and what
#        scripts/cycle-manifest.sh needs.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"
tiles="${root}/out/current/tiles"
taken="${root}/out/current/taken"

if [[ $# -ne 1 || -z "$1" ]]; then
  echo "usage: scripts/cycle-publish.sh <tag>" >&2
  exit 2
fi
tag="$1"
if [[ -z "${GITHUB_RUN_ID:-}" ]]; then
  echo "error: GITHUB_RUN_ID is not set: it names the run whose chart jobs kept the tiles" >&2
  exit 2
fi
if [[ ! -f "${editions}" ]]; then
  echo "error: ${editions} is missing: run scripts/cycle-look.sh" >&2
  exit 1
fi

# The names are read first, so that no gh call runs inside the loop that
# reads them.
names=()
while IFS= read -r name; do
  names+=("${name}")
done < <(jq --raw-output '.charts[].name' "${editions}")
if [[ ${#names[@]} -eq 0 ]]; then
  echo "error: ${editions} names no chart" >&2
  exit 1
fi

cd "${root}"
mkdir -p "${tiles}"
for name in "${names[@]}"; do
  # A fresh folder for each artifact, so that only its files are in it.
  rm -rf "${taken}"
  mkdir "${taken}"
  if ! gh run download "${GITHUB_RUN_ID}" --name "tiles-${name}" --dir "${taken}"; then
    echo "error: the artifact tiles-${name} could not be taken from run ${GITHUB_RUN_ID}" >&2
    exit 1
  fi

  # gh puts the files of one named artifact straight into the folder. If
  # they sit in a folder named after the artifact, they are taken from there.
  # Either way the artifact holds those two files, and nothing else.
  from="${taken}"
  if [[ -d "${taken}/tiles-${name}" ]]; then
    from="${taken}/tiles-${name}"
  fi
  found="$(cd "${taken}" && find . -mindepth 1 | LC_ALL=C sort)"
  if [[ "${from}" == "${taken}" ]]; then
    wanted="$(printf './%s\n./%s' "${name}.json" "${name}.pmtiles")"
  else
    wanted="$(printf './tiles-%s\n./tiles-%s/%s\n./tiles-%s/%s' "${name}" "${name}" "${name}.json" "${name}" "${name}.pmtiles")"
  fi
  if [[ "${found}" != "${wanted}" ]]; then
    echo "error: the artifact tiles-${name} does not hold ${name}.pmtiles and ${name}.json and nothing else. It holds:" >&2
    echo "${found}" | sed 's/^/  /' >&2
    exit 1
  fi
  mv "${from}/${name}.pmtiles" "${from}/${name}.json" "${tiles}/"
  rm -rf "${taken}"

  "${root}/scripts/cycle-manifest.sh" --chart "${name}"
  bytes="$(wc -c <"${tiles}/${name}.pmtiles" | tr -d ' ')"
  gh release upload "${tag}" "${tiles}/${name}.pmtiles"
  rm -f "${tiles}/${name}.pmtiles"
  echo "${name}: ${bytes} bytes are in the release ${tag}"
done

"${root}/scripts/cycle-manifest.sh" --entries
gh release upload "${tag}" "${tiles}/manifest.json"
echo "manifest.json is in the release ${tag}"
