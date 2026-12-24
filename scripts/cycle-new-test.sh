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

echo "this is not JSON" >"${tmp}/broken.json"
check "a manifest that is not JSON" 1 "" "is not a manifest" "${tmp}/broken.json"

check "two arguments" 2 "" "usage:" "${manifest}" "${manifest}"

rm "${editions}"
check "no editions.json" 1 "" "is missing" "${manifest}"

echo "${passed} checks passed, ${failed} failed"
if [[ "${failed}" -ne 0 ]]; then
  exit 1
fi
