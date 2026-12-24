#!/usr/bin/env bash
# Asks the FAA which edition of each chart is in effect, and when the next
# one takes over.
#
# The charts are the ones "vigeo charts" lists: every chart viGeo has a crop
# boundary for. The FAA's lookup service is asked twice for each one, for its
# edition in effect and for the next edition, and the answers are written as
# one JSON file, out/current/editions.json:
#
#   cycle    the date of the newest edition in effect among them, as
#            year-month-day
#   charts   for each chart:
#              name, file, zip     its name, the chart file and the zip
#                                  file's name
#              kind                sectional, terminal-area or enroute-low
#              editionNumber       the number of the edition in effect
#              editionDate         its date, as the FAA gives it,
#                                  month/day/year
#              effectiveDate       the same date, as year-month-day
#              expiryDate          the date of the next edition, as
#                                  year-month-day
#              url                 the zip file's address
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
# Of the next edition only the date is used. It is the day on which the
# edition in effect expires. An answer for it has the status 200 or 404, for
# every kind of chart, because an edition that is not out yet may have no
# address. The date is that of the entry with an address of the chart's zip
# file. If there is none, and the answer is for one edition only and has no
# address, it is that one's. It must be later than the date of the edition in
# effect.
#
# A chart with no edition in effect, no address or no such date has no
# entry. The script then fails, and writes no editions.json.
#
# The regions are the ones "vigeo regions" lists: sets of charts that are
# shown as one map. They go into the same file, after charts:
#
#   regions  for each region:
#              name                its name
#              overviewMaxZoom     the top zoom of its overview file
#              charts              its charts' names, the bottom one first
#
# Every chart of a region must have an entry. If one has not, the script
# fails, and writes no editions.json.
#
# Usage: scripts/cycle-look.sh
#        scripts/cycle-look.sh --entry <name> <file> <zip> <kind> \
#                              <status> <answer file> \
#                              <next status> <next answer file>
#        scripts/cycle-look.sh --regions <regions file> <entries file>
# The second and third forms ask nobody, and are there for
# scripts/cycle-look-test.sh. The second prints the entry that two saved
# answers give, the one for the edition in effect and the one for the next
# edition. The third prints the regions list of editions.json. Its first
# file holds lines as "vigeo regions" prints them, and its second the charts'
# entries, one JSON object on a line.
# Needs: bash, cargo, curl and jq. The second and third forms need bash and
#        jq only.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${root}/out/current"

# What both answers are read with, in jq. of_zip is the first entry of an
# answer with an address of the chart's zip file, whatever the case of the
# letters. unaddressed is the entry of an answer for one edition that has no
# address. dated passes an entry that has an edition number and a date. iso
# turns that date, month/day/year, into year-month-day.
reading='
  def of_zip:
    [ .edition[]?
      | select((.product.url // "") | ascii_downcase
               | endswith("/" + ($zip | ascii_downcase) + ".zip")) ][0]
    | select(. != null);
  def unaddressed:
    select((.edition | type) == "array" and (.edition | length) == 1)
    | .edition[0]
    | select((.product.url // "") == "");
  def dated:
    select((.editionNumber | type) == "number")
    | select((.editionDate // "") | test("^[0-9]{2}/[0-9]{2}/[0-9]{4}$"));
  def iso: .[6:10] + "-" + .[0:2] + "-" + .[3:5];
'

# Prints a chart's entry from the lookup service's two answers, as one line
# of JSON. The arguments are the chart's short name, its file, its zip
# file's name and its kind, then the HTTP status and the file of the answer
# for the edition in effect, and the same two of the answer for the next
# edition.
#
# If there is no entry, it prints nothing on standard output, says why in one
# line on the error stream, and returns 1 if the reason is in the first
# answer, 3 if it is in the second, 4 if the two dates do not fit each other,
# and 5 if the kind is not known.
entry() {
  local name="$1" file="$2" zip="$3" kind="$4"
  local status="$5" answer="$6" next_status="$7" next_answer="$8"
  # The folder of the chart's kind on the FAA's chart server, for a kind
  # whose address may be built.
  local folder=""
  case "${kind}" in
    terminal-area) folder="tac-files" ;;
    sectional | enroute-low) ;;
    *)
      echo "error: ${name} has a kind that is not known: '${kind}'" >&2
      return 5
      ;;
  esac

  # The edition in effect. An answer without an address comes with the
  # status 404. The answer may list several zip files, and the chart's is
  # the one with its name. If no entry has an address at all and the answer
  # is for one edition, the address is built.
  local line=""
  if [[ "${status}" == "200" ]] || [[ "${status}" == "404" && -n "${folder}" ]]; then
    line="$(jq --exit-status --compact-output \
      --arg name "${name}" --arg file "${file}" --arg zip "${zip}" \
      --arg kind "${kind}" --arg folder "${folder}" "${reading}"'
        ( ( of_zip
            | dated
            | select(.product.url | startswith("https://aeronav.faa.gov/"))
            | { number: .editionNumber, date: .editionDate, url: .product.url } )
          // ( select($folder != "")
               | unaddressed
               | dated
               | { number: .editionNumber, date: .editionDate,
                   url: ("https://aeronav.faa.gov/visual/"
                         + (.editionDate | gsub("/"; "-"))
                         + "/" + $folder + "/" + $zip + ".zip") } ) )
        | { name: $name, file: $file, zip: $zip, kind: $kind,
            editionNumber: .number, editionDate: .date,
            effectiveDate: (.date | iso), expiryDate: null, url: .url }
      ' "${answer}" 2>/dev/null)" || line=""
  fi
  if [[ -z "${line}" ]]; then
    echo "error: ${name}: the answer for the edition in effect gives no edition and address of ${zip}.zip (status ${status})" >&2
    return 1
  fi

  # The next edition, of which only the date is used.
  local next=""
  if [[ "${next_status}" == "200" || "${next_status}" == "404" ]]; then
    next="$(jq --exit-status --raw-output --arg zip "${zip}" "${reading}"'
        ( (of_zip | dated) // (unaddressed | dated) ) | .editionDate | iso
      ' "${next_answer}" 2>/dev/null)" || next=""
  fi
  if [[ -z "${next}" ]]; then
    echo "error: ${name}: the answer for the next edition gives no date of it (status ${next_status})" >&2
    return 3
  fi
  if ! jq --exit-status --arg next "${next}" '$next > .effectiveDate' <<<"${line}" >/dev/null; then
    echo "error: ${name}: the next edition's date ${next} is not after the date of the edition in effect $(jq --raw-output '.effectiveDate' <<<"${line}")" >&2
    return 4
  fi
  line="$(jq --compact-output --arg next "${next}" '.expiryDate = $next' <<<"${line}")" || return 1

  if ! jq --exit-status --argjson entry "${line}" \
    'any(.edition[]?.product.url; . == $entry.url)' "${answer}" >/dev/null; then
    echo "note: the FAA's lookup service gave no address of ${zip}.zip for ${name}. Built: $(jq --raw-output '.url' <<<"${line}")" >&2
  fi
  printf '%s\n' "${line}"
}

# Prints the regions list of editions.json, as one line of JSON. The first
# argument is a file with the lines "vigeo regions" prints: a region's name,
# the top zoom of its overview and its charts' names, with tabs between the
# three and spaces between the names. The second is a file with the charts'
# entries, as entry prints them.
#
# If a line is not of that form, or a region names a chart that has no entry,
# it prints nothing on standard output, says why in one line on the error
# stream, and returns 1.
region_list() {
  local lines="$1" entries="$2" result why
  result="$(jq --compact-output --null-input --raw-input --slurpfile entries "${entries}" '
    ($entries | map(.name)) as $names
    | [ inputs | select(. != "") ] as $lines
    | ([ $lines[]
         | select(split("\t")
                  | (length == 3 and (.[1] | test("^[0-9]+$")) and .[2] != "")
                  | not) ][0]) as $bad
    | if $bad != null then
        { why: "a line of the regions is not a name, a zoom and charts: \($bad | @json)" }
      else
        [ $lines[]
          | split("\t")
          | { name: .[0], overviewMaxZoom: (.[1] | tonumber), charts: (.[2] | split(" ")) } ] as $regions
        | ([ $regions[]
             | .name as $region
             | .charts[]
             | . as $chart
             | select($names | index($chart) | not)
             | "the region \($region) names a chart that has no entry: \($chart)" ][0]) as $missing
        | if $missing != null then { why: $missing } else { regions: $regions } end
      end
  ' "${lines}")" || return 1
  why="$(jq --raw-output '.why // empty' <<<"${result}")"
  if [[ -n "${why}" ]]; then
    echo "error: ${why}" >&2
    return 1
  fi
  jq --compact-output '.regions' <<<"${result}"
}

# Asks the lookup service one question. The answer goes into the file, and
# the HTTP status is printed.
ask() {
  curl --silent --show-error --max-time 60 --retry 3 \
    --proto '=https' --header 'Accept: application/json' \
    --output "$2" --write-out '%{http_code}' "$1"
}

if [[ "${1:-}" == "--entry" ]]; then
  if [[ $# -ne 9 ]]; then
    echo "usage: scripts/cycle-look.sh --entry <name> <file> <zip> <kind> <status> <answer file> <next status> <next answer file>" >&2
    exit 2
  fi
  shift
  entry "$@"
  exit
fi
if [[ "${1:-}" == "--regions" ]]; then
  if [[ $# -ne 3 ]]; then
    echo "usage: scripts/cycle-look.sh --regions <regions file> <entries file>" >&2
    exit 2
  fi
  region_list "$2" "$3"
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
region_lines="$(target/release/vigeo regions)"

mkdir -p "${out}"
answer="$(mktemp "${out}/.answer.XXXXXX")"
next_answer="$(mktemp "${out}/.answer.XXXXXX")"
entries="$(mktemp "${out}/.entries.XXXXXX")"
region_file="$(mktemp "${out}/.regions.XXXXXX")"
trap 'rm -f "${answer}" "${next_answer}" "${entries}" "${region_file}"' EXIT

while IFS=$'\t' read -r name file zip address kind next_address; do
  # So that no answer is left over from the chart before.
  : >"${answer}"
  : >"${next_answer}"
  if ! status="$(ask "${address}" "${answer}")"; then
    echo "error: the FAA's lookup service did not answer for ${name}: ${address}" >&2
    exit 1
  fi
  if ! next_status="$(ask "${next_address}" "${next_answer}")"; then
    echo "error: the FAA's lookup service did not answer for ${name}: ${next_address}" >&2
    exit 1
  fi
  why=0
  entry "${name}" "${file}" "${zip}" "${kind}" "${status}" "${answer}" \
    "${next_status}" "${next_answer}" >>"${entries}" || why=$?
  if [[ ${why} -ne 0 ]]; then
    # entry has said why. Here are the answers that it is about.
    echo "error: there is no entry for ${name}, so out/current/editions.json is not written" >&2
    if [[ ${why} -eq 1 || ${why} -eq 4 ]]; then
      echo "The answer for the edition in effect (status ${status}):" >&2
      cat "${answer}" >&2
      echo >&2
    fi
    if [[ ${why} -eq 3 || ${why} -eq 4 ]]; then
      echo "The answer for the next edition (status ${next_status}):" >&2
      cat "${next_answer}" >&2
      echo >&2
    fi
    exit 1
  fi
done <<<"${list}"

# The regions, of which every chart must have an entry.
printf '%s\n' "${region_lines}" >"${region_file}"
if ! regions="$(region_list "${region_file}" "${entries}")"; then
  echo "error: there is no regions list, so out/current/editions.json is not written" >&2
  exit 1
fi

# The cycle is the date of the newest edition in effect.
jq --slurp --argjson regions "${regions}" '{
    cycle: (map(.effectiveDate) | max),
    charts: .,
    regions: $regions
  }' "${entries}" >"${out}/editions.json"

jq --raw-output '
    "cycle \(.cycle), \(.charts | length) charts",
    (.charts[] | "  \(.name): \(.kind), edition \(.editionNumber) of \(.editionDate), expires \(.expiryDate)"),
    (.regions[] | "  region \(.name): \(.charts | length) charts, overview up to zoom \(.overviewMaxZoom)")
  ' "${out}/editions.json"
