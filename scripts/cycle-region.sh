#!/usr/bin/env bash
# Makes a region's overview file, and checks it against its charts' tiles.
#
# A region is a set of charts that are shown as one map: "vigeo regions"
# lists them. A published set holds one more file for each region,
# <region>-overview.pmtiles: the region's charts merged, at the zooms up to
# the overview's top zoom. The zooms above that are in each chart's own tile
# file. The region, its charts and their order, and each chart's edition and
# address come from out/current/editions.json, which scripts/cycle-look.sh
# writes.
#
# The script has two parts. With no option it does both, one after the other.
#
# --overview makes the overview.
#   1. Each chart of the region, in the region's order, must be in
#      testdata/current/<chart>/. A chart that is there already, from the
#      address in editions.json and with the SHA-256 written in its
#      edition.json, is not fetched again. Any other is fetched from the FAA
#      and unpacked, as scripts/cycle-chart.sh does it, and that takes the
#      place of its folder. The script removes no chart file otherwise.
#   2. vigeo tile merges the charts, the bottom one first, into the overview
#      file, up to the overview's top zoom, with a description and an
#      attribution in the file's metadata. The tiler must not have held more
#      than 256 MB, by its own figure.
#   3. The SHA-256 of each chart file and of the overview file are written
#      down, for --check.
#
# --check holds the overview against the charts' own tile files.
#   1. The charts' tile files are <chart>.pmtiles and <chart>.json in
#      out/current/tiles/. In a workflow, where GITHUB_RUN_ID is set, they
#      are first taken from that run's artifacts, tiles-<chart>, one at a
#      time.
#   2. Each chart's two files are held against editions.json, with
#      scripts/cycle-manifest.sh --chart. The entry must also name the very
#      chart file that the overview was made from, by its SHA-256.
#   3. The test crates/cli/tests/region.rs holds the overview against the
#      charts' tiles. It must pass, and print a line for each of its checks.
#   4. Then the region's entry for the manifest is written: the region's
#      name, its charts, and what the overview file is.
#
# A step that fails stops the script, and no entry is written.
#
# Everything it makes is in out/current/regions/. The set takes two of the
# files there, <region>-overview.pmtiles and <region>.json, the entry. The
# others are the script's own: <region>.charts.txt and
# <region>.overview-sha256.txt, which --check holds the files against,
# <region>.vigeo.txt, the tiler's last line, and <region>.check.txt, what
# the test printed.
#
# Usage: scripts/cycle-region.sh <region> [--overview | --check]
# Needs: bash, cargo, jq, od, and sha256sum or shasum. --overview needs curl
#        and unzip for a chart that is not there already. --check needs gh
#        (with GH_TOKEN, or logged in) when GITHUB_RUN_ID is set, and what
#        scripts/cycle-manifest.sh needs.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"
tiles="${root}/out/current/tiles"
regions_dir="${root}/out/current/regions"
taken="${root}/out/current/taken"

usage() {
  echo "usage: scripts/cycle-region.sh <region> [--overview | --check]" >&2
  exit 2
}

if [[ $# -lt 1 || $# -gt 2 || -z "$1" || "$1" == -* ]]; then
  usage
fi
name="$1"
part="${2:-}"
case "${part}" in
  "" | --overview | --check) ;;
  *) usage ;;
esac

overview="${regions_dir}/${name}-overview.pmtiles"
entry_file="${regions_dir}/${name}.json"
charts_file="${regions_dir}/${name}.charts.txt"
overview_sha256_file="${regions_dir}/${name}.overview-sha256.txt"
tiler_file="${regions_dir}/${name}.vigeo.txt"
check_file="${regions_dir}/${name}.check.txt"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

cd "${root}"
if [[ ! -f "${editions}" ]]; then
  echo "error: ${editions} is missing: run scripts/cycle-look.sh" >&2
  exit 1
fi
region="$(jq --compact-output --arg name "${name}" '.regions[]? | select(.name == $name)' "${editions}")"
if [[ -z "${region}" ]]; then
  echo "error: out/current/editions.json has no region ${name}: run scripts/cycle-look.sh again" >&2
  exit 1
fi
zoom="$(jq --raw-output '.overviewMaxZoom' <<<"${region}")"
charts=()
while IFS= read -r chart; do
  charts+=("${chart}")
done < <(jq --raw-output '.charts[]' <<<"${region}")
if [[ ${#charts[@]} -eq 0 ]]; then
  echo "error: the region ${name} of out/current/editions.json has no chart" >&2
  exit 1
fi

# A chart's entry in editions.json.
chart_entry() {
  local entry
  entry="$(jq --compact-output --arg name "$1" '.charts[] | select(.name == $name)' "${editions}")"
  if [[ -z "${entry}" ]]; then
    echo "error: the region ${name} names $1, which is no chart of out/current/editions.json: run scripts/cycle-look.sh again" >&2
    exit 1
  fi
  printf '%s\n' "${entry}"
}

# One chart, as step 1 of scripts/cycle-chart.sh gets it: the same checks
# before a chart that is here is used, and the same fetch. It sets
# chart_file, the chart file's path, and chart_sha256, its checksum.
tmp=""
trap '[[ -z "${tmp}" ]] || rm -rf "${tmp}"' EXIT
chart_file=""
chart_sha256=""
get_chart() {
  local chart="$1" entry file number date url dest stamp zip_sha256
  entry="$(chart_entry "${chart}")"
  file="$(jq --raw-output '.file' <<<"${entry}")"
  number="$(jq --raw-output '.editionNumber' <<<"${entry}")"
  date="$(jq --raw-output '.editionDate' <<<"${entry}")"
  url="$(jq --raw-output '.url' <<<"${entry}")"
  dest="${root}/testdata/current/${chart}"
  stamp="${dest}/edition.json"
  chart_file="${dest}/${file}"

  chart_sha256=""
  if [[ -f "${dest}/${file}" && -f "${stamp}" ]] &&
    [[ "$(jq --raw-output '.url' "${stamp}")" == "${url}" ]]; then
    chart_sha256="$(sha256 "${dest}/${file}")"
    if [[ "$(jq --raw-output '.sha256' "${stamp}")" != "${chart_sha256}" ]]; then
      chart_sha256=""
    fi
  fi
  if [[ -n "${chart_sha256}" ]]; then
    echo "${file} of edition ${number} (${date}) is already in ${dest}"
    return
  fi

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
  chart_sha256="$(sha256 "${dest}/${file}")"
  jq --null-input --compact-output \
    --arg chart "${chart}" --arg file "${file}" --argjson number "${number}" \
    --arg date "${date}" --arg url "${url}" --arg zip_sha256 "${zip_sha256}" \
    --arg sha256 "${chart_sha256}" '{
      chart: $chart, file: $file, editionNumber: $number, editionDate: $date,
      url: $url, zipSha256: $zip_sha256, sha256: $sha256
    }' >"${stamp}"
  echo "${file} of edition ${number} (${date}): SHA-256 ${chart_sha256}"
}

# Fails if the tiler held more than 256 MB, by the figure in its last line.
within_budget() {
  local mb
  mb="$(printf '%s\n' "$1" | sed -n 's/^zooms .*, \([0-9][0-9.]*\) MB of memory at most$/\1/p')"
  if [[ -z "${mb}" ]]; then
    echo "error: the tiler's line says nothing of its memory: $1" >&2
    return 1
  fi
  if ! jq --null-input --exit-status --argjson mb "${mb}" '$mb <= 256' >/dev/null; then
    echo "error: the tiler held ${mb} MB of memory, which is above the budget of 256 MB" >&2
    return 1
  fi
}

make_overview() {
  # Nothing of an earlier run may be taken for this run's. The tiler does
  # not write over a file, and it works with a scratch file beside its
  # output, which a run that was stopped would leave behind.
  rm -f "${overview}" "${overview}.scratch" "${entry_file}" "${charts_file}" \
    "${overview_sha256_file}" "${tiler_file}" "${check_file}"
  mkdir -p "${regions_dir}"

  # Every chart must be in editions.json before any is fetched.
  local chart
  for chart in "${charts[@]}"; do
    chart_entry "${chart}" >/dev/null
  done
  local files=() sums=""
  for chart in "${charts[@]}"; do
    get_chart "${chart}"
    files+=("${chart_file}")
    sums="${sums}${chart}"$'\t'"${chart_sha256}"$'\n'
  done

  cargo build --release --locked -p vigeo
  # What the tiles say about themselves, as scripts/cycle-chart.sh words it
  # for a chart.
  local left_out description attribution summary
  left_out="The legend, the notes and scales in the margins, and any inset maps are left out."
  description="The region ${name}: ${#charts[@]} FAA charts as one map, at the zooms up to ${zoom}. Each chart is cropped to its main body. ${left_out} The zooms above ${zoom} are in each chart's own tile file. The editions and the address of each of the FAA's full sheets are in the set's manifest. Not for navigation. Tiled by viGeo, https://github.com/AlexJVig/viGeo."
  attribution="FAA charts. Not for navigation."
  summary="$(target/release/vigeo tile "${files[@]}" "${overview}" --max-zoom "${zoom}" \
    --description "${description}" --attribution "${attribution}" | tail -n 1)"
  echo "${summary}"
  printf '%s\n' "${summary}" >"${tiler_file}"
  within_budget "${summary}"

  printf '%s' "${sums}" >"${charts_file}"
  sha256 "${overview}" >"${overview_sha256_file}"
  echo "${name}: the overview of ${#charts[@]} charts is ${overview}"
}

# Takes one chart's artifact, tiles-<chart>, from the run into
# out/current/tiles/, as scripts/cycle-publish.sh takes it.
take_tiles() {
  local chart="$1" from found wanted
  # A fresh folder for each artifact, so that only its files are in it.
  rm -rf "${taken}"
  mkdir "${taken}"
  if ! gh run download "${GITHUB_RUN_ID}" --name "tiles-${chart}" --dir "${taken}"; then
    echo "error: the artifact tiles-${chart} could not be taken from run ${GITHUB_RUN_ID}" >&2
    exit 1
  fi

  # gh puts the files of one named artifact straight into the folder. If
  # they sit in a folder named after the artifact, they are taken from there.
  # Either way the artifact holds those two files, and nothing else.
  from="${taken}"
  if [[ -d "${taken}/tiles-${chart}" ]]; then
    from="${taken}/tiles-${chart}"
  fi
  found="$(cd "${taken}" && find . -mindepth 1 | LC_ALL=C sort)"
  if [[ "${from}" == "${taken}" ]]; then
    wanted="$(printf './%s\n./%s' "${chart}.json" "${chart}.pmtiles")"
  else
    wanted="$(printf './tiles-%s\n./tiles-%s/%s\n./tiles-%s/%s' "${chart}" "${chart}" "${chart}.json" "${chart}" "${chart}.pmtiles")"
  fi
  if [[ "${found}" != "${wanted}" ]]; then
    echo "error: the artifact tiles-${chart} does not hold ${chart}.pmtiles and ${chart}.json and nothing else. It holds:" >&2
    echo "${found}" | sed 's/^/  /' >&2
    exit 1
  fi
  mv "${from}/${chart}.pmtiles" "${from}/${chart}.json" "${tiles}/"
  rm -rf "${taken}"
}

# A number of the tiler's last line: 1 and 2 are the zooms, 3 the tile size
# and 4 the number of tiles.
in_summary() {
  sed -n "s/^zooms \([0-9]*\) to \([0-9]*\), \([0-9]*\)-pixel tiles: \([0-9]*\) written,.*/\\$1/p" "${tiler_file}"
}

check_overview() {
  # An entry of an earlier run must not be taken for this run's.
  rm -f "${entry_file}" "${check_file}"
  local made
  for made in "${overview}" "${charts_file}" "${overview_sha256_file}" "${tiler_file}"; do
    if [[ ! -f "${made}" ]]; then
      echo "error: ${made} is missing: run scripts/cycle-region.sh ${name} --overview first" >&2
      exit 1
    fi
  done
  # The overview must be the file that was made, of the region as
  # editions.json has it now.
  if [[ "$(cut -f 1 "${charts_file}")" != "$(printf '%s\n' "${charts[@]}")" ]]; then
    echo "error: the overview of ${name} was made of other charts than the region has now, or in another order: run scripts/cycle-region.sh ${name} --overview again" >&2
    exit 1
  fi
  if [[ "$(sha256 "${overview}")" != "$(cat "${overview_sha256_file}")" ]]; then
    echo "error: ${overview} is not the file that --overview made: run scripts/cycle-region.sh ${name} --overview again" >&2
    exit 1
  fi

  local chart made_from said
  if [[ -n "${GITHUB_RUN_ID:-}" ]]; then
    mkdir -p "${tiles}"
    for chart in "${charts[@]}"; do
      take_tiles "${chart}"
    done
  fi
  for chart in "${charts[@]}"; do
    "${root}/scripts/cycle-manifest.sh" --chart "${chart}"
    made_from="$(jq --raw-input --raw-output --arg chart "${chart}" \
      'split("\t") | select(.[0] == $chart) | .[1]' "${charts_file}")"
    said="$(jq --raw-output '.source.fileSha256' "${tiles}/${chart}.json")"
    if [[ "${said}" != "${made_from}" ]]; then
      echo "error: the tiles of ${chart} were not made from the chart file that the overview was made from. Its entry gives source.fileSha256 ${said}, and the overview's chart file has ${made_from}" >&2
      exit 1
    fi
  done

  # The test takes its paths from the environment. They are absolute, since
  # cargo runs a test in the crate's folder.
  if ! VIGEO_REGION="${name}" VIGEO_REGION_OVERVIEW="${overview}" VIGEO_REGION_CHARTS="${tiles}" \
    cargo test --release --locked -p vigeo --test region -- --ignored --nocapture 2>&1 |
    tee "${check_file}"; then
    echo "error: the check of the region ${name} failed: see ${check_file}" >&2
    exit 1
  fi
  # A run in which no test ran, or the test was passed over, succeeds too.
  # So each check must have printed its line, and not as failed. The first
  # line, the structure's, need not stand at the start of its line: the test
  # harness may have written the start of one of its own in front of it.
  local line word
  for line in 'structure: ' '^charts: ' '^overview: ' '^seams: '; do
    if ! grep -q -- "${line}" "${check_file}" ||
      grep -q -- "${line}FAILED" "${check_file}"; then
      word="${line#^}"
      echo "error: the check of the region ${name} did not pass its ${word%: } check, or did not run it: see ${check_file}" >&2
      exit 1
    fi
  done

  # Every check passed. The overview's zooms, tile size and number of tiles
  # are in the tiler's line, and the box its tiles cover is in the file's
  # header, as scripts/cycle-chart.sh reads them for a chart's tile file.
  local number box
  for number in 1 2 3 4; do
    if [[ -z "$(in_summary "${number}")" ]]; then
      echo "error: the tiler's line does not say what the manifest needs: see ${tiler_file}" >&2
      exit 1
    fi
  done
  box="[$(od -An -t d4 -j 102 -N 16 "${overview}" | tr -s ' \n' ' ' | sed 's/^ //; s/ $//; s/ /,/g')]"
  jq --null-input \
    --arg name "${name}" --argjson charts "$(jq --compact-output '.charts' <<<"${region}")" \
    --arg file "${name}-overview.pmtiles" \
    --argjson bytes "$(wc -c <"${overview}" | tr -d ' ')" \
    --arg sha256 "$(sha256 "${overview}")" \
    --argjson min_zoom "$(in_summary 1)" --argjson max_zoom "$(in_summary 2)" \
    --argjson tile_size "$(in_summary 3)" --argjson count "$(in_summary 4)" \
    --argjson box "${box}" '{
      name: $name,
      charts: $charts,
      overview: {
        file: $file, bytes: $bytes, sha256: $sha256, format: "png",
        tileSize: $tile_size, minZoom: $min_zoom, maxZoom: $max_zoom, count: $count,
        bounds: ($box | map(. / 10000000))
      }
    }' >"${entry_file}"
  echo "${name}: every check passed, and the entry is ${entry_file}"
}

case "${part}" in
  --overview) make_overview ;;
  --check) check_overview ;;
  *)
    make_overview
    check_overview
    ;;
esac
