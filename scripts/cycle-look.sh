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
# For some terminal area charts the service gives the edition's number and
# date and no address, with the status 404, though the chart is on the FAA's
# chart server. It did so for ten of the thirty on 2026-12-23, and the cause
# is not known. The address is then built here, from the edition's date and
# the zip file's name, as the service itself gives it for the other
# terminal area charts:
#
#   https://aeronav.faa.gov/visual/<month>-<day>-<year>/tac-files/<zip>.zip
#
# A built address is like any other: it counts only once the chart has been
# fetched from it. A line on the error stream names each chart that got one.
# No address is built for any other kind of chart.
#
# Usage: scripts/cycle-look.sh
#        scripts/cycle-look.sh --entry <name> <file> <zip> <lookup address> \
#                              <status> <answer file>
# The second form asks nobody. It prints the entry that one saved answer
# gives, and is there for scripts/cycle-look-test.sh.
# Needs: bash, cargo, curl and jq. The second form needs bash and jq only.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${root}/out/current"

# Prints a chart's entry from one answer of the lookup service, as one line
# of JSON, or fails and prints nothing. The arguments are the chart's short
# name, its file, its zip file's name, the address that was asked, the
# answer's HTTP status and the file that holds the answer.
entry() {
  local name="$1" file="$2" zip="$3" address="$4" status="$5" answer="$6"
  # The folder of the chart's kind on the FAA's chart server, for a kind
  # whose address may be built.
  local folder=""
  case "${address}" in
    'https://external-api.faa.gov/apra/vfr/tac/chart?'*) folder="tac-files" ;;
  esac
  # An answer without an address comes with the status 404.
  if [[ "${status}" != "200" ]] && [[ "${status}" != "404" || -z "${folder}" ]]; then
    return 1
  fi
  # The answer may list several zip files. The chart's is the one with its
  # name, whatever the case of the letters. If no entry has an address at
  # all and the answer is for one edition, the address is built.
  local line
  line="$(jq --exit-status --compact-output \
    --arg name "${name}" --arg file "${file}" --arg zip "${zip}" \
    --arg folder "${folder}" '
      def dated:
        select((.editionNumber | type) == "number")
        | select((.editionDate // "") | test("^[0-9]{2}/[0-9]{2}/[0-9]{4}$"));
      ( ( [ .edition[]?
            | select((.product.url // "") | ascii_downcase
                     | endswith("/" + ($zip | ascii_downcase) + ".zip")) ][0]
          | select(. != null)
          | dated
          | select(.product.url | startswith("https://aeronav.faa.gov/"))
          | { number: .editionNumber, date: .editionDate, url: .product.url } )
        // ( select($folder != "")
             | select((.edition | type) == "array" and (.edition | length) == 1)
             | .edition[0]
             | select((.product.url // "") == "")
             | dated
             | { number: .editionNumber, date: .editionDate,
                 url: ("https://aeronav.faa.gov/visual/"
                       + (.editionDate | gsub("/"; "-"))
                       + "/" + $folder + "/" + $zip + ".zip") } ) )
      | { name: $name, file: $file, zip: $zip,
          editionNumber: .number, editionDate: .date, url: .url }
    ' "${answer}")" || return 1
  if ! jq --exit-status --argjson entry "${line}" \
    'any(.edition[]?.product.url; . == $entry.url)' "${answer}" >/dev/null; then
    echo "note: the FAA's lookup service gave no address of ${zip}.zip for ${name}. Built: $(jq --raw-output '.url' <<<"${line}")" >&2
  fi
  printf '%s\n' "${line}"
}

if [[ "${1:-}" == "--entry" ]]; then
  if [[ $# -ne 7 ]]; then
    echo "usage: scripts/cycle-look.sh --entry <name> <file> <zip> <lookup address> <status> <answer file>" >&2
    exit 2
  fi
  shift
  entry "$@"
  exit
fi
if [[ $# -ne 0 ]]; then
  echo "usage: scripts/cycle-look.sh" >&2
  exit 2
fi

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
  if ! status="$(curl --silent --show-error --max-time 60 --retry 3 \
    --proto '=https' --header 'Accept: application/json' \
    --output "${answer}" --write-out '%{http_code}' "${address}")"; then
    echo "error: the FAA's lookup service did not answer for ${name}: ${address}" >&2
    exit 1
  fi
  if ! entry "${name}" "${file}" "${zip}" "${address}" "${status}" "${answer}" >>"${entries}"; then
    echo "error: the FAA's lookup service gave no edition and address of ${zip}.zip for ${name} (status ${status}):" >&2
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
