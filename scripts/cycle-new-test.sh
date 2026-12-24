#!/usr/bin/env bash
# Tries scripts/cycle-new.sh on made-up answers and manifests. It asks
# nobody: not the FAA, and not GitHub.
#
# The script under test is copied into a temporary folder, because it looks
# for out/current/editions.json beside its own place. So the repo's out/
# folder is not read and not written. Each check prints "ok:" or "FAILED:",
# and the status is 0 only if every check passed.
#
# Usage: scripts/cycle-new-test.sh [<script>]
#        <script> is tried in place of scripts/cycle-new.sh.
# Needs: bash and jq.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ $# -gt 1 ]]; then
  echo "usage: scripts/cycle-new-test.sh [<script>]" >&2
  exit 2
fi

tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT
mkdir -p "${tmp}/scripts" "${tmp}/out/current"
cp "${1:-${root}/scripts/cycle-new.sh}" "${tmp}/scripts/cycle-new.sh"
editions="${tmp}/out/current/editions.json"
manifest="${tmp}/manifest.json"

passed=0
failed=0

ok() {
  echo "ok: $1"
  passed=$((passed + 1))
}

fail() {
  echo "FAILED: $1"
  failed=$((failed + 1))
}

# The text of editions.json or of a manifest. Each argument is a chart, as
# "<name> <edition number> <edition date>".
charts() {
  printf '%s\n' "$@" | jq --raw-input --slurp '
    { charts: [ split("\n")[] | select(. != "") | split(" ")
                | { name: .[0], editionNumber: (.[1] | tonumber),
                    editionDate: .[2] } ] }'
}

# Adds a region to the text on its standard input: region <form> <name>
# <top zoom of the overview> <chart>... The form is "lookup" for
# editions.json, which has the zoom as overviewMaxZoom, or "manifest", which
# has it as overview.maxZoom.
region() {
  local form="$1" name="$2" zoom="$3"
  shift 3
  jq --arg form "${form}" --arg name "${name}" --argjson zoom "${zoom}" '
    .regions += [ { name: $name, charts: $ARGS.positional }
                  + (if $form == "lookup" then { overviewMaxZoom: $zoom }
                     else { overview: { maxZoom: $zoom } } end) ]' --args "$@"
}

# check <what> <status> <standard output> <text in the errors> [<argument>...]
#
# Runs the copy with the arguments. With status 0 there must be no errors
# at all, and the last line is checked once more, as the workflow takes it
# for the job's output.
check() {
  local what="$1" status="$2" expected="$3" error="$4"
  local code=0 got errors last quiet=yes
  shift 4
  bash "${tmp}/scripts/cycle-new.sh" "$@" >"${tmp}/got" 2>"${tmp}/errors" || code=$?
  got="$(cat "${tmp}/got")"
  errors="$(cat "${tmp}/errors")"
  if [[ "${status}" -eq 0 && -n "${errors}" ]]; then
    quiet=no
  fi
  if [[ "${code}" -eq "${status}" && "${got}" == "${expected}" && "${errors}" == *"${error}"*
        && "${quiet}" == yes ]]; then
    ok "${what}"
  else
    fail "${what}"
    echo "  expected status ${status}, errors that hold \"${error}\", and this output:"
    printf '%s\n' "${expected}" | sed 's/^/    /'
    echo "  came status ${code}, this output:"
    printf '%s\n' "${got}" | sed 's/^/    /'
    echo "  and these errors:"
    printf '%s\n' "${errors}" | sed 's/^/    /'
  fi
  if [[ "${status}" -eq 0 ]]; then
    last="$(tail -n 1 "${tmp}/got")"
    if [[ "${last}" == "new=true" || "${last}" == "new=false" ]]; then
      ok "${what}: the last line is a new= line"
    else
      fail "${what}: expected new=true or new=false as the last line, came \"${last}\""
    fi
  fi
}

# The set published last, in the cases below unless they say otherwise.
washington="washington 99 10/29/2026"
new_york="new-york 99 10/29/2026"
tac="baltimore-washington-tac 6 10/29/2026"
enroute="enr-l34 6 10/29/2026"
charts "${washington}" "${new_york}" "${tac}" "${enroute}" >"${manifest}"

between="the FAA's lookup is between two editions: nothing is new until its dates change"

charts "${washington}" "${new_york}" "${tac}" "${enroute}" >"${editions}"
check "no manifest: every chart is new" 0 \
  "washington: edition 99 of 10/29/2026 is not published
new-york: edition 99 of 10/29/2026 is not published
baltimore-washington-tac: edition 6 of 10/29/2026 is not published
enr-l34: edition 6 of 10/29/2026 is not published
new=true" ""

check "the manifest equals the lookup: nothing is new" 0 "new=false" "" "${manifest}"

charts "washington 100 12/24/2026" "${new_york}" "${tac}" "${enroute}" >"${editions}"
check "one chart has a new date and number" 0 \
  "washington: edition 100 of 12/24/2026 is not published
new=true" "" "${manifest}"

charts "washington 100 10/29/2026" "new-york 100 10/29/2026" "${tac}" "${enroute}" >"${editions}"
check "2026-12-24: two charts have a new number and the old date" 0 \
  "washington: the FAA gives edition 100 with the date of the published edition 99, 10/29/2026
new-york: the FAA gives edition 100 with the date of the published edition 99, 10/29/2026
${between}
new=false" "" "${manifest}"

charts "washington 100 10/29/2026" "new-york 100 12/24/2026" "${tac}" "${enroute}" >"${editions}"
check "one chart is between two editions and another has a new date" 0 \
  "new-york: edition 100 of 12/24/2026 is not published
washington: the FAA gives edition 100 with the date of the published edition 99, 10/29/2026
${between}
new=false" "" "${manifest}"

charts "${washington}" "${new_york}" "${tac}" >"${tmp}/without-enroute.json"
charts "${washington}" "${new_york}" "${tac}" "${enroute}" >"${editions}"
check "a chart is not in the manifest" 0 \
  "enr-l34: edition 6 of 10/29/2026 is not published
new=true" "" "${tmp}/without-enroute.json"

charts "washington 100 10/29/2026" "${new_york}" "${tac}" "${enroute}" >"${tmp}/higher.json"
check "a number went down with the same date" 0 \
  "washington: edition 99 of 10/29/2026 is not published
new=true" "" "${tmp}/higher.json"

# The regions. A region is new when the manifest does not have it with the
# same charts in the same order and the same top zoom of its overview.
lower="region lower-48: its 2 charts in this order, with an overview up to zoom 7, are not published"

charts "${washington}" "${new_york}" "${tac}" "${enroute}" \
  | region lookup lower-48 7 washington new-york >"${editions}"
check "a region is not in the manifest" 0 \
  "${lower}
new=true" "" "${manifest}"

charts "${washington}" "${new_york}" "${tac}" "${enroute}" \
  | region manifest lower-48 7 washington new-york >"${tmp}/with-region.json"
check "a region is in the manifest: nothing is new" 0 "new=false" "" "${tmp}/with-region.json"

charts "${washington}" "${new_york}" "${tac}" "${enroute}" \
  | region manifest lower-48 7 new-york washington >"${tmp}/other-order.json"
check "a region has its charts in another order" 0 \
  "${lower}
new=true" "" "${tmp}/other-order.json"

charts "${washington}" "${new_york}" "${tac}" "${enroute}" \
  | region manifest lower-48 8 washington new-york >"${tmp}/other-zoom.json"
check "a region has another top zoom of its overview" 0 \
  "${lower}
new=true" "" "${tmp}/other-zoom.json"

charts "washington 100 10/29/2026" "${new_york}" "${tac}" "${enroute}" \
  | region lookup lower-48 7 washington new-york >"${editions}"
check "a region is not in the manifest and a chart is between two editions" 0 \
  "${lower}
washington: the FAA gives edition 100 with the date of the published edition 99, 10/29/2026
${between}
new=false" "" "${manifest}"

# Two regions, as the chart list has them: the second is the one of the IFR
# enroute low charts. Its charts are enr-l33 and enr-l34 here.
enroute_33="enr-l33 6 10/29/2026"
two=("${washington}" "${new_york}" "${tac}" "${enroute_33}" "${enroute}")
low="region lower-48-enroute-low: its 2 charts in this order, with an overview up to zoom 7, are not published"

# two_regions <form>: both regions, added to the text on standard input.
two_regions() {
  region "$1" lower-48 7 washington new-york \
    | region "$1" lower-48-enroute-low 7 enr-l33 enr-l34
}

charts "${two[@]}" | two_regions lookup >"${editions}"
charts "${two[@]}" \
  | region manifest lower-48 7 washington new-york >"${tmp}/one-of-two.json"
check "of two regions, one is published and one is not" 0 \
  "${low}
new=true" "" "${tmp}/one-of-two.json"

# The manifest has its regions in another order than the lookup. That makes
# no difference.
charts "${two[@]}" \
  | region manifest lower-48-enroute-low 7 enr-l33 enr-l34 \
  | region manifest lower-48 7 washington new-york >"${tmp}/both.json"
check "of two regions, both are published: nothing is new" 0 "new=false" "" "${tmp}/both.json"

charts "${washington}" "${new_york}" "${tac}" "${enroute_33}" "enr-l34 7 10/29/2026" \
  | two_regions lookup >"${editions}"
check "a region is new and one of its charts is between two editions" 0 \
  "${low}
enr-l34: the FAA gives edition 7 with the date of the published edition 6, 10/29/2026
${between}
new=false" "" "${tmp}/one-of-two.json"

echo "this is not JSON" >"${tmp}/broken.json"
check "a manifest that is not JSON" 1 "" "is not a manifest" "${tmp}/broken.json"

check "two arguments" 2 "" "usage:" "${manifest}" "${manifest}"

rm "${editions}"
check "no editions.json" 1 "" "is missing" "${manifest}"

echo "${passed} checks passed, ${failed} failed"
if [[ "${failed}" -ne 0 ]]; then
  exit 1
fi
