#!/usr/bin/env bash
# Puts a set of tile files into a release, one file at a time.
#
# Each chart job of the cycle's workflow kept its tiles as an artifact,
# tiles-<chart>, which holds <chart>.pmtiles and <chart>.json. Each region
# job kept its overview as an artifact, region-<region>, which holds
# <region>-overview.pmtiles and <region>.json. All of them together can be
# more than the 14 GB of disk that a runner is sure to have. So this does not
# take them all at once. For each chart of out/current/editions.json, in the
# order of that file, it
#
# 1. downloads the chart's artifact and moves its two files into
#    out/current/tiles/,
# 2. holds them against the FAA's answer, with
#    scripts/cycle-manifest.sh --chart,
# 3. uploads the tile file to the release, and deletes it. The entry stays.
#
# Then it does the same for each region of editions.json: it takes the
# region's artifact into out/current/regions/, holds the two files against
# editions.json with scripts/cycle-manifest.sh --region, uploads the overview
# file and deletes it.
#
# When every file is in, scripts/cycle-manifest.sh --entries checks that
# every chart and every region has its entry and writes manifest.json and
# notes.md, and manifest.json is uploaded last.
#
# The release must exist already, as a draft. This makes no release, and
# does not publish or delete one: the workflow does that. A step that fails
# stops this, and nothing after it runs. The files that were uploaded are
# then in the draft, and the workflow removes it.
#
# Usage: GITHUB_RUN_ID=<run> scripts/cycle-publish.sh <tag>
#        GITHUB_RUN_ID is the run whose chart and region jobs kept the
#        files. A step of a workflow has it already.
# Needs: bash, gh (with GH_TOKEN, or logged in), jq, find, sort, and what
#        scripts/cycle-manifest.sh needs.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"
tiles="${root}/out/current/tiles"
regions_dir="${root}/out/current/regions"
taken="${root}/out/current/taken"

if [[ $# -ne 1 || -z "$1" ]]; then
  echo "usage: scripts/cycle-publish.sh <tag>" >&2
  exit 2
fi
tag="$1"
if [[ -z "${GITHUB_RUN_ID:-}" ]]; then
  echo "error: GITHUB_RUN_ID is not set: it names the run whose chart and region jobs kept the files" >&2
  exit 2
fi
if [[ ! -f "${editions}" ]]; then
  echo "error: ${editions} is missing: run scripts/cycle-look.sh" >&2
  exit 1
fi
if ! jq --exit-status 'has("regions")' "${editions}" >/dev/null; then
  echo "error: ${editions} has no regions: run scripts/cycle-look.sh again" >&2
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
regions=()
while IFS= read -r name; do
  regions+=("${name}")
done < <(jq --raw-output '.regions[].name' "${editions}")

# Takes the artifact $1 of the run into the folder $2. It must hold the
# files $3 and $4, and nothing else.
take() {
  local artifact="$1" into="$2" tile_file="$3" entry_file="$4"
  local from found wanted
  # A fresh folder for each artifact, so that only its files are in it.
  rm -rf "${taken}"
  mkdir "${taken}"
  if ! gh run download "${GITHUB_RUN_ID}" --name "${artifact}" --dir "${taken}"; then
    echo "error: the artifact ${artifact} could not be taken from run ${GITHUB_RUN_ID}" >&2
    exit 1
  fi

  # gh puts the files of one named artifact straight into the folder. If
  # they sit in a folder named after the artifact, they are taken from there.
  # Either way the artifact holds those two files, and nothing else.
  from="${taken}"
  if [[ -d "${taken}/${artifact}" ]]; then
    from="${taken}/${artifact}"
  fi
  found="$(cd "${taken}" && find . -mindepth 1 | LC_ALL=C sort)"
  if [[ "${from}" == "${taken}" ]]; then
    wanted="$(printf './%s\n' "${tile_file}" "${entry_file}" | LC_ALL=C sort)"
  else
    wanted="$(printf './%s\n' "${artifact}" "${artifact}/${tile_file}" "${artifact}/${entry_file}" | LC_ALL=C sort)"
  fi
  if [[ "${found}" != "${wanted}" ]]; then
    echo "error: the artifact ${artifact} does not hold ${tile_file} and ${entry_file} and nothing else. It holds:" >&2
    echo "${found}" | sed 's/^/  /' >&2
    exit 1
  fi
  mv "${from}/${tile_file}" "${from}/${entry_file}" "${into}/"
  rm -rf "${taken}"
}

cd "${root}"
mkdir -p "${tiles}"
for name in "${names[@]}"; do
  take "tiles-${name}" "${tiles}" "${name}.pmtiles" "${name}.json"

  "${root}/scripts/cycle-manifest.sh" --chart "${name}"
  bytes="$(wc -c <"${tiles}/${name}.pmtiles" | tr -d ' ')"
  gh release upload "${tag}" "${tiles}/${name}.pmtiles"
  rm -f "${tiles}/${name}.pmtiles"
  echo "${name}: ${bytes} bytes are in the release ${tag}"
done

# A set with no region has no loop here: bash 3.2 does not take an empty
# array in "for".
if [[ ${#regions[@]} -gt 0 ]]; then
  mkdir -p "${regions_dir}"
  for name in "${regions[@]}"; do
    take "region-${name}" "${regions_dir}" "${name}-overview.pmtiles" "${name}.json"

    "${root}/scripts/cycle-manifest.sh" --region "${name}"
    bytes="$(wc -c <"${regions_dir}/${name}-overview.pmtiles" | tr -d ' ')"
    gh release upload "${tag}" "${regions_dir}/${name}-overview.pmtiles"
    rm -f "${regions_dir}/${name}-overview.pmtiles"
    echo "region ${name}: the overview's ${bytes} bytes are in the release ${tag}"
  done
fi

"${root}/scripts/cycle-manifest.sh" --entries
gh release upload "${tag}" "${tiles}/manifest.json"
echo "manifest.json is in the release ${tag}"
