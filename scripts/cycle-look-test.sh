#!/usr/bin/env bash
# Tests what scripts/cycle-look.sh makes of the lookup service's answers.
#
# It asks nobody. The answers are written out below, in the forms the
# FAA's service gave on 2026-12-23, and scripts/cycle-look.sh --entry turns
# each into an entry, or refuses it.
#
# Usage: scripts/cycle-look-test.sh
# Needs: bash and jq.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
look="${root}/scripts/cycle-look.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT

tac='https://external-api.faa.gov/apra/vfr/tac/chart?geoname='
sectional='https://external-api.faa.gov/apra/vfr/sectional/chart?geoname='
enroute='https://external-api.faa.gov/apra/enroute/chart?geoname=US&seriesType=low&edition=current&format=tiff'
failed=0

# gives <what> <expected entry> <name> <file> <zip> <address> <status> <answer>
gives() {
  local what="$1" expected="$2" got
  shift 2
  if ! got="$("${look}" --entry "$@" 2>"${tmp}/stderr")"; then
    echo "FAILED: ${what}: no entry"
    cat "${tmp}/stderr"
    failed=1
  elif [[ "${got}" != "${expected}" ]]; then
    echo "FAILED: ${what}"
    echo "  expected: ${expected}"
    echo "  got:      ${got}"
    failed=1
  else
    echo "ok: ${what}"
  fi
}

# refuses <what> <name> <file> <zip> <address> <status> <answer>
refuses() {
  local what="$1" got
  shift
  if got="$("${look}" --entry "$@" 2>/dev/null)" || [[ -n "${got}" ]]; then
    echo "FAILED: ${what}: an entry was made: ${got}"
    failed=1
  else
    echo "ok: ${what}"
  fi
}

# says <what> <text that the error stream must hold>, after a "gives".
says() {
  if grep --quiet --fixed-strings -- "$2" "${tmp}/stderr"; then
    echo "ok: $1"
  else
    echo "FAILED: $1: the error stream was:"
    cat "${tmp}/stderr"
    failed=1
  fi
}

silent() {
  if [[ -s "${tmp}/stderr" ]]; then
    echo "FAILED: $1: the error stream was:"
    cat "${tmp}/stderr"
    failed=1
  else
    echo "ok: $1"
  fi
}

# An answer with an address, as for twenty of the thirty terminal area zip
# files.
cat >"${tmp}/with.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Boston_TAC.zip"}}]}
EOF
gives "a terminal area chart with an address keeps the service's address" \
  '{"name":"boston-tac","file":"Boston TAC.tif","zip":"Boston_TAC","editionNumber":6,"editionDate":"10/29/2026","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Boston_TAC.zip"}' \
  boston-tac 'Boston TAC.tif' Boston_TAC "${tac}Boston&edition=current&format=tiff" 200 "${tmp}/with.json"
silent "and nothing is said about it"

# The zip file's name may differ in the case of its letters.
cat >"${tmp}/case.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Baltimore-Washington","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/BALTIMORE-WASHINGTON_TAC.zip"}}]}
EOF
gives "the zip file is found whatever the case of its letters" \
  '{"name":"baltimore-washington-tac","file":"Baltimore-Washington TAC.tif","zip":"Baltimore-Washington_TAC","editionNumber":6,"editionDate":"10/29/2026","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/BALTIMORE-WASHINGTON_TAC.zip"}' \
  baltimore-washington-tac 'Baltimore-Washington TAC.tif' Baltimore-Washington_TAC \
  "${tac}Baltimore-Washington&edition=current&format=tiff" 200 "${tmp}/case.json"

# An answer without an address, as for the other ten: status 404, the
# edition's number and date, and an empty address.
cat >"${tmp}/without.json" <<'EOF'
{"status":{"code":404,"message":"Requested edition has not been released for download or could not be found on the FAA aeronav web site."},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":""}}]}
EOF
gives "a terminal area chart without an address gets a built one" \
  '{"name":"dallas-ft-worth-tac","file":"Dallas-Ft Worth TAC.tif","zip":"Dallas-Ft_Worth_TAC","editionNumber":6,"editionDate":"10/29/2026","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Dallas-Ft_Worth_TAC.zip"}' \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  "${tac}Dallas-Ft_Worth&edition=current&format=tiff" 404 "${tmp}/without.json"
says "and a line names the chart and the built address" \
  "note: the FAA's lookup service gave no address of Dallas-Ft_Worth_TAC.zip for dallas-ft-worth-tac. Built: https://aeronav.faa.gov/visual/10-29-2026/tac-files/Dallas-Ft_Worth_TAC.zip"

refuses "no address is built for a sectional" \
  dallas-ft-worth 'Dallas-Ft Worth SEC.tif' Dallas-Ft_Worth \
  "${sectional}Dallas-Ft_Worth&edition=current&format=tiff" 404 "${tmp}/without.json"
refuses "nor for a sectional whose answer came with the status 200" \
  dallas-ft-worth 'Dallas-Ft Worth SEC.tif' Dallas-Ft_Worth \
  "${sectional}Dallas-Ft_Worth&edition=current&format=tiff" 200 "${tmp}/without.json"
refuses "an answer with another status gives no entry" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  "${tac}Dallas-Ft_Worth&edition=current&format=tiff" 500 "${tmp}/without.json"

# Without the edition's date there is nothing to build an address from.
cat >"${tmp}/undated.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"","editionNumber":6,"product":{"productName":"TAC","url":""}}]}
EOF
refuses "no address is built without the edition's date" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  "${tac}Dallas-Ft_Worth&edition=current&format=tiff" 404 "${tmp}/undated.json"

cat >"${tmp}/unnumbered.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","product":{"productName":"TAC","url":""}}]}
EOF
refuses "nor without the edition's number" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  "${tac}Dallas-Ft_Worth&edition=current&format=tiff" 404 "${tmp}/unnumbered.json"

# An address on another server is not taken, and none is built in its place.
cat >"${tmp}/elsewhere.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://example.com/visual/10-29-2026/tac-files/Boston_TAC.zip"}}]}
EOF
refuses "an address on another server is not taken" \
  boston-tac 'Boston TAC.tif' Boston_TAC "${tac}Boston&edition=current&format=tiff" 200 "${tmp}/elsewhere.json"

# An address of another zip file is not the chart's, and none is built.
refuses "another zip file's address is not the chart's" \
  atlanta-tac 'Atlanta TAC.tif' Atlanta_TAC "${tac}Atlanta&edition=current&format=tiff" 200 "${tmp}/with.json"

# An answer for several editions is not one to build an address from.
cat >"${tmp}/two.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":""}},{"geoname":"Dallas-Ft Worth","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":""}}]}
EOF
refuses "no address is built from an answer with two editions" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  "${tac}Dallas-Ft_Worth&edition=current&format=tiff" 404 "${tmp}/two.json"

# The answer for the enroute charts lists every chart, and one is picked.
cat >"${tmp}/many.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"ENROUTE","url":"https://aeronav.faa.gov/enroute/10-29-2026/enr_l33.zip"}},{"geoname":"US","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"ENROUTE","url":"https://aeronav.faa.gov/enroute/10-29-2026/enr_l34.zip"}}]}
EOF
gives "one chart is picked from an answer that lists several" \
  '{"name":"enr-l34","file":"ENR_L34.tif","zip":"enr_l34","editionNumber":6,"editionDate":"10/29/2026","url":"https://aeronav.faa.gov/enroute/10-29-2026/enr_l34.zip"}' \
  enr-l34 ENR_L34.tif enr_l34 "${enroute}" 200 "${tmp}/many.json"

echo 'not JSON at all' >"${tmp}/broken.json"
refuses "an answer that is not JSON gives no entry" \
  boston-tac 'Boston TAC.tif' Boston_TAC "${tac}Boston&edition=current&format=tiff" 200 "${tmp}/broken.json"

if [[ "${failed}" -ne 0 ]]; then
  echo "scripts/cycle-look-test.sh: FAILED" >&2
  exit 1
fi
echo "scripts/cycle-look-test.sh: every check passed"
