#!/usr/bin/env bash
# Asks the FAA which edition of each chart is in effect.
#
# The charts are the ones "vigeo charts" lists: every chart viGeo has a crop
# boundary for. The FAA's lookup service is asked for each one's edition in
# effect, and the answers are written as one JSON file,
# out/current/editions.json:
#
#   cycle    the date of the newest edition among them, as year-month-day
#   charts   for each chart its name, the chart file, the zip file's name,
#            the edition's number and date, and the zip file's address
#
# The lookup service needs no credentials. It does not know which charts
# exist: for a sectional it gives an address for any name at all. So an
# address counts only once scripts/cycle-chart.sh has fetched the chart from
# it. Only addresses on the FAA's own chart server are taken.
#
# Usage: scripts/cycle-look.sh
# Needs: bash, cargo, curl and jq.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${root}/out/current"

cd "${root}"
cargo build --release --locked -p vigeo
list="$(target/release/vigeo charts)"
if [[ -z "${list}" ]]; then
  echo "error: vigeo lists no charts" >&2
  exit 1
fi

mkdir -p "${out}"
answer="$(mktemp "${out}/.answer.XXXXXX")"
entries="$(mktemp "${out}/.entries.XXXXXX")"
trap 'rm -f "${answer}" "${entries}"' EXIT

while IFS=$'\t' read -r name file zip address; do
  if ! curl --fail --silent --show-error --max-time 60 --retry 3 \
    --proto '=https' --header 'Accept: application/json' \
    --output "${answer}" "${address}"; then
    echo "error: the FAA's lookup service did not answer for ${name}: ${address}" >&2
    exit 1
  fi
  # The answer may list several zip files. The chart's is the one with its
  # name, whatever the case of the letters.
  if ! jq --exit-status --compact-output \
    --arg name "${name}" --arg file "${file}" --arg zip "${zip}" '
      [ .edition[]?
        | select((.product.url // "") | ascii_downcase
                 | endswith("/" + ($zip | ascii_downcase) + ".zip")) ][0]
      | select(. != null)
      | select((.editionNumber | type) == "number")
      | select((.editionDate // "") | test("^[0-9]{2}/[0-9]{2}/[0-9]{4}$"))
      | select(.product.url | startswith("https://aeronav.faa.gov/"))
      | { name: $name, file: $file, zip: $zip,
          editionNumber: .editionNumber, editionDate: .editionDate,
          url: .product.url }
    ' "${answer}" >>"${entries}"; then
    echo "error: the FAA's lookup service gave no edition and address of ${zip}.zip for ${name}:" >&2
    cat "${answer}" >&2
    echo >&2
    exit 1
  fi
done <<<"${list}"

# The cycle is the newest edition's date. A date comes as month/day/year.
jq --slurp '{
    cycle: (map(.editionDate | (.[6:10] + "-" + .[0:2] + "-" + .[3:5])) | max),
    charts: .
  }' "${entries}" >"${out}/editions.json"

jq --raw-output '
    "cycle \(.cycle), \(.charts | length) charts",
    (.charts[] | "  \(.name): edition \(.editionNumber) of \(.editionDate)")
  ' "${out}/editions.json"
