#!/usr/bin/env bash
# Tests what scripts/cycle-look.sh makes of the lookup service's answers.
#
# It asks nobody. The answers are written out below, in the forms the
# FAA's service gave on 2026-12-23, and scripts/cycle-look.sh --entry turns
# two of them into an entry, or refuses them: the answer for the edition in
# effect, and the answer for the next edition. Some answers are changed by
# hand, to hold forms that the script must refuse. At the end,
# scripts/cycle-look.sh --regions turns lines as "vigeo regions" prints them,
# and the charts' entries, into the regions list, or refuses them.
#
# Usage: scripts/cycle-look-test.sh
# Needs: bash and jq.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
look="${root}/scripts/cycle-look.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT
failed=0

# What the one line on the error stream says when there is no entry.
in_effect="the answer for the edition in effect gives no edition and address"
no_date="the answer for the next edition gives no date"
not_after="is not after the date of the edition in effect"

# The arguments after <name> <file> <zip> <kind> are <status> <answer>, of
# the edition in effect, and <next status> <next answer>.

# gives <what> <expected entry> <name> <file> <zip> <kind> <status> <answer>
#       <next status> <next answer>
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

# refuses <what> <text that the reason must hold> <name> <file> <zip> <kind>
#         <status> <answer> <next status> <next answer>
# No entry is made, and one line on the error stream says why.
refuses() {
  local what="$1" reason="$2" got
  shift 2
  if got="$("${look}" --entry "$@" 2>"${tmp}/stderr")" || [[ -n "${got}" ]]; then
    echo "FAILED: ${what}: an entry was made: ${got}"
    failed=1
  elif [[ "$(wc -l <"${tmp}/stderr" | tr -d ' ')" != 1 ]] ||
    ! grep --quiet --fixed-strings -- "${reason}" "${tmp}/stderr"; then
    echo "FAILED: ${what}: no entry, but the error stream was:"
    cat "${tmp}/stderr"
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

# A sectional's two answers, each with an address.
cat >"${tmp}/sec.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"CURRENT","format":"ZIP","editionDate":"10/29/2026","editionNumber":99,"product":{"productName":"SECTIONAL","chartName":"Sectional.zip","url":"https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Washington.zip"}}]}
EOF
cat >"${tmp}/sec-next.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"NEXT","format":"ZIP","editionDate":"12/24/2026","editionNumber":100,"product":{"productName":"SECTIONAL","chartName":"Sectional.zip","url":"https://aeronav.faa.gov/visual/12-24-2026/sectional-files/Washington.zip"}}]}
EOF
gives "a sectional gets an entry, with its kind and both dates" \
  '{"name":"washington","file":"Washington SEC.tif","zip":"Washington","kind":"sectional","editionNumber":99,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Washington.zip"}' \
  washington 'Washington SEC.tif' Washington sectional 200 "${tmp}/sec.json" 200 "${tmp}/sec-next.json"
silent "and nothing is said about it"

# An answer with an address, as for twenty of the thirty terminal area zip
# files, and the one for the next edition.
cat >"${tmp}/with.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Boston_TAC.zip"}}]}
EOF
cat >"${tmp}/with-next.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/12-24-2026/tac-files/Boston_TAC.zip"}}]}
EOF
gives "a terminal area chart with an address keeps the service's address" \
  '{"name":"boston-tac","file":"Boston TAC.tif","zip":"Boston_TAC","kind":"terminal-area","editionNumber":6,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Boston_TAC.zip"}' \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/with-next.json"
silent "and nothing is said about it"

# The zip file's name may differ in the case of its letters.
cat >"${tmp}/case.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Baltimore-Washington","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/BALTIMORE-WASHINGTON_TAC.zip"}}]}
EOF
cat >"${tmp}/case-next.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Baltimore-Washington","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/12-24-2026/tac-files/BALTIMORE-WASHINGTON_TAC.zip"}}]}
EOF
gives "the zip file is found whatever the case of its letters" \
  '{"name":"baltimore-washington-tac","file":"Baltimore-Washington TAC.tif","zip":"Baltimore-Washington_TAC","kind":"terminal-area","editionNumber":6,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/BALTIMORE-WASHINGTON_TAC.zip"}' \
  baltimore-washington-tac 'Baltimore-Washington TAC.tif' Baltimore-Washington_TAC \
  terminal-area 200 "${tmp}/case.json" 200 "${tmp}/case-next.json"

# The next edition may have no address, and the status 404. Its date is
# still taken.
cat >"${tmp}/next-404.json" <<'EOF'
{"status":{"code":404,"message":"Requested edition has not been released for download or could not be found on the FAA aeronav web site."},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":""}}]}
EOF
gives "the next edition's date is taken from a 404 answer without an address" \
  '{"name":"boston-tac","file":"Boston TAC.tif","zip":"Boston_TAC","kind":"terminal-area","editionNumber":6,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Boston_TAC.zip"}' \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 404 "${tmp}/next-404.json"
silent "and nothing is said about it"
gives "also for a sectional, as for every kind" \
  '{"name":"washington","file":"Washington SEC.tif","zip":"Washington","kind":"sectional","editionNumber":99,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Washington.zip"}' \
  washington 'Washington SEC.tif' Washington sectional 200 "${tmp}/sec.json" 404 "${tmp}/next-404.json"

# An answer without an address, as for the other ten: status 404, the
# edition's number and date, and an empty address. The next edition is
# answered the same way.
cat >"${tmp}/without.json" <<'EOF'
{"status":{"code":404,"message":"Requested edition has not been released for download or could not be found on the FAA aeronav web site."},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":""}}]}
EOF
cat >"${tmp}/without-next.json" <<'EOF'
{"status":{"code":404,"message":"Requested edition has not been released for download or could not be found on the FAA aeronav web site."},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":""}}]}
EOF
gives "a terminal area chart without an address gets a built one, and both dates" \
  '{"name":"dallas-ft-worth-tac","file":"Dallas-Ft Worth TAC.tif","zip":"Dallas-Ft_Worth_TAC","kind":"terminal-area","editionNumber":6,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Dallas-Ft_Worth_TAC.zip"}' \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  terminal-area 404 "${tmp}/without.json" 404 "${tmp}/without-next.json"
says "and a line names the chart and the built address" \
  "note: the FAA's lookup service gave no address of Dallas-Ft_Worth_TAC.zip for dallas-ft-worth-tac. Built: https://aeronav.faa.gov/visual/10-29-2026/tac-files/Dallas-Ft_Worth_TAC.zip"

refuses "no address is built for a sectional" "${in_effect}" \
  dallas-ft-worth 'Dallas-Ft Worth SEC.tif' Dallas-Ft_Worth \
  sectional 404 "${tmp}/without.json" 404 "${tmp}/without-next.json"
refuses "nor for a sectional whose answer came with the status 200" "${in_effect}" \
  dallas-ft-worth 'Dallas-Ft Worth SEC.tif' Dallas-Ft_Worth \
  sectional 200 "${tmp}/without.json" 404 "${tmp}/without-next.json"
refuses "an answer with another status gives no entry" "${in_effect}" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  terminal-area 500 "${tmp}/without.json" 404 "${tmp}/without-next.json"

# Without the edition's date there is nothing to build an address from.
cat >"${tmp}/undated.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"","editionNumber":6,"product":{"productName":"TAC","url":""}}]}
EOF
refuses "no address is built without the edition's date" "${in_effect}" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  terminal-area 404 "${tmp}/undated.json" 404 "${tmp}/without-next.json"

cat >"${tmp}/unnumbered.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","product":{"productName":"TAC","url":""}}]}
EOF
refuses "nor without the edition's number" "${in_effect}" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  terminal-area 404 "${tmp}/unnumbered.json" 404 "${tmp}/without-next.json"

# An address on another server is not taken, and none is built in its place.
cat >"${tmp}/elsewhere.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://example.com/visual/10-29-2026/tac-files/Boston_TAC.zip"}}]}
EOF
refuses "an address on another server is not taken" "${in_effect}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/elsewhere.json" 200 "${tmp}/with-next.json"

# An address of another zip file is not the chart's, and none is built.
refuses "another zip file's address is not the chart's" "${in_effect}" \
  atlanta-tac 'Atlanta TAC.tif' Atlanta_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/with-next.json"

# An answer for several editions is not one to build an address from.
cat >"${tmp}/two.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Dallas-Ft Worth","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":""}},{"geoname":"Dallas-Ft Worth","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":""}}]}
EOF
refuses "no address is built from an answer with two editions" "${in_effect}" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  terminal-area 404 "${tmp}/two.json" 404 "${tmp}/without-next.json"

# The answers for the enroute charts list every chart, and one is picked. In
# the list for the next edition the other chart's date is changed, so that a
# wrong pick shows.
cat >"${tmp}/many.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"ENROUTE","url":"https://aeronav.faa.gov/enroute/10-29-2026/enr_l33.zip"}},{"geoname":"US","editionName":"CURRENT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"ENROUTE","url":"https://aeronav.faa.gov/enroute/10-29-2026/enr_l34.zip"}}]}
EOF
cat >"${tmp}/many-next.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"NEXT","format":"TIFF","editionDate":"11/26/2026","editionNumber":7,"product":{"url":"https://aeronav.faa.gov/enroute/11-26-2026/enr_l33.zip"}},{"geoname":"US","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"url":"https://aeronav.faa.gov/enroute/12-24-2026/enr_l34.zip"}}]}
EOF
gives "one chart is picked from the answers that list several" \
  '{"name":"enr-l34","file":"ENR_L34.tif","zip":"enr_l34","kind":"enroute-low","editionNumber":6,"editionDate":"10/29/2026","effectiveDate":"2026-10-29","expiryDate":"2026-12-24","url":"https://aeronav.faa.gov/enroute/10-29-2026/enr_l34.zip"}' \
  enr-l34 ENR_L34.tif enr_l34 enroute-low 200 "${tmp}/many.json" 200 "${tmp}/many-next.json"

echo 'not JSON at all' >"${tmp}/broken.json"
refuses "an answer that is not JSON gives no entry" "${in_effect}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/broken.json" 200 "${tmp}/with-next.json"

# The dates are compared as dates. Here the next one, 02/18/2027, comes
# after 12/24/2026, though not as month/day/year text.
cat >"${tmp}/december.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"CURRENT","format":"ZIP","editionDate":"12/24/2026","editionNumber":100,"product":{"productName":"SECTIONAL","chartName":"Sectional.zip","url":"https://aeronav.faa.gov/visual/12-24-2026/sectional-files/Washington.zip"}}]}
EOF
cat >"${tmp}/february.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"US","editionName":"NEXT","format":"ZIP","editionDate":"02/18/2027","editionNumber":101,"product":{"productName":"SECTIONAL","chartName":"Sectional.zip","url":"https://aeronav.faa.gov/visual/02-18-2027/sectional-files/Washington.zip"}}]}
EOF
gives "a date in the next year is after one in this year" \
  '{"name":"washington","file":"Washington SEC.tif","zip":"Washington","kind":"sectional","editionNumber":100,"editionDate":"12/24/2026","effectiveDate":"2026-12-24","expiryDate":"2027-02-18","url":"https://aeronav.faa.gov/visual/12-24-2026/sectional-files/Washington.zip"}' \
  washington 'Washington SEC.tif' Washington sectional 200 "${tmp}/december.json" 200 "${tmp}/february.json"

# A next edition without a date fails the chart.
cat >"${tmp}/next-undated.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"","editionNumber":7,"product":{"productName":"TAC","url":""}}]}
EOF
refuses "a next answer without a date gives no entry" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 404 "${tmp}/next-undated.json"
refuses "and only that is said for a chart whose address was built" "${no_date}" \
  dallas-ft-worth-tac 'Dallas-Ft Worth TAC.tif' Dallas-Ft_Worth_TAC \
  terminal-area 404 "${tmp}/without.json" 404 "${tmp}/next-undated.json"

cat >"${tmp}/next-unnumbered.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/12-24-2026/tac-files/Boston_TAC.zip"}}]}
EOF
refuses "nor does one without the edition's number" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/next-unnumbered.json"

cat >"${tmp}/next-misdated.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"2026-12-24","editionNumber":7,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/12-24-2026/tac-files/Boston_TAC.zip"}}]}
EOF
refuses "nor one whose date is not month/day/year" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/next-misdated.json"

# The next date must be later than the date of the edition in effect.
cat >"${tmp}/next-same.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"10/29/2026","editionNumber":6,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/10-29-2026/tac-files/Boston_TAC.zip"}}]}
EOF
refuses "a next date that is the same gives no entry" "${not_after}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/next-same.json"

cat >"${tmp}/next-earlier.json" <<'EOF'
{"status":{"code":200,"message":"OK"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"09/03/2026","editionNumber":5,"product":{"productName":"TAC","url":"https://aeronav.faa.gov/visual/09-03-2026/tac-files/Boston_TAC.zip"}}]}
EOF
refuses "nor does an earlier one" "${not_after}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/next-earlier.json"

refuses "a next answer with another status gives no entry" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 500 "${tmp}/with-next.json"
refuses "a next answer that is not JSON gives no entry" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/broken.json"
: >"${tmp}/empty.json"
refuses "nor does an empty one" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 200 "${tmp}/empty.json"

cat >"${tmp}/next-two.json" <<'EOF'
{"status":{"code":404,"message":"Not found"},"edition":[{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"12/24/2026","editionNumber":7,"product":{"productName":"TAC","url":""}},{"geoname":"Boston","editionName":"NEXT","format":"TIFF","editionDate":"02/18/2027","editionNumber":8,"product":{"productName":"TAC","url":""}}]}
EOF
refuses "a next answer with two editions and no address gives no entry" "${no_date}" \
  boston-tac 'Boston TAC.tif' Boston_TAC terminal-area 200 "${tmp}/with.json" 404 "${tmp}/next-two.json"

refuses "a next answer with another zip file's address only gives no entry" "${no_date}" \
  washington 'Washington SEC.tif' Washington sectional 200 "${tmp}/sec.json" 200 "${tmp}/with-next.json"

refuses "a kind that is not known gives no entry" "a kind that is not known" \
  boston-tac 'Boston TAC.tif' Boston_TAC helicopter 200 "${tmp}/with.json" 200 "${tmp}/with-next.json"

# The regions list. Its two files are lines as "vigeo regions" prints them,
# and the charts' entries, one on a line. Only an entry's name matters here.
cat >"${tmp}/entries.json" <<'EOF'
{"name":"washington","kind":"sectional"}
{"name":"new-york","kind":"sectional"}
{"name":"miami","kind":"sectional"}
{"name":"halifax","kind":"sectional"}
EOF

# lists <what> <expected list> <regions file>
lists() {
  local what="$1" expected="$2" got
  if ! got="$("${look}" --regions "$3" "${tmp}/entries.json" 2>"${tmp}/stderr")"; then
    echo "FAILED: ${what}: no list"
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

# refuses_list <what> <text that the reason must hold> <regions file>
# No list is printed, and one line on the error stream says why.
refuses_list() {
  local what="$1" reason="$2" got
  if got="$("${look}" --regions "$3" "${tmp}/entries.json" 2>"${tmp}/stderr")" || [[ -n "${got}" ]]; then
    echo "FAILED: ${what}: a list was made: ${got}"
    failed=1
  elif [[ "$(wc -l <"${tmp}/stderr" | tr -d ' ')" != 1 ]] ||
    ! grep --quiet --fixed-strings -- "${reason}" "${tmp}/stderr"; then
    echo "FAILED: ${what}: no list, but the error stream was:"
    cat "${tmp}/stderr"
    failed=1
  else
    echo "ok: ${what}"
  fi
}

# The charts keep the region's order, which is not the order of the entries.
printf 'south\t7\tmiami washington new-york\nnorth\t6\thalifax new-york\n' >"${tmp}/regions.txt"
lists "each region gets its name, its overview's top zoom and its charts in their order" \
  '[{"name":"south","overviewMaxZoom":7,"charts":["miami","washington","new-york"]},{"name":"north","overviewMaxZoom":6,"charts":["halifax","new-york"]}]' \
  "${tmp}/regions.txt"
silent "and nothing is said about it"

: >"${tmp}/no-regions.txt"
lists "no region at all gives an empty list" '[]' "${tmp}/no-regions.txt"
printf '\n' >"${tmp}/no-regions-line.txt"
lists "as does the one empty line that no region leaves" '[]' "${tmp}/no-regions-line.txt"

printf 'south\t7\tmiami atlanta\n' >"${tmp}/regions-missing.txt"
refuses_list "a region with a chart that has no entry gives no list" \
  "the region south names a chart that has no entry: atlanta" "${tmp}/regions-missing.txt"
printf 'north\t7\thalifax\nsouth\t7\tmiami atlanta\n' >"${tmp}/regions-second.txt"
refuses_list "also when another region is in order" \
  "the region south names a chart that has no entry: atlanta" "${tmp}/regions-second.txt"

printf 'south\t7\n' >"${tmp}/regions-short.txt"
refuses_list "a line without charts is refused" "is not a name, a zoom and charts" "${tmp}/regions-short.txt"
printf 'south\tseven\tmiami\n' >"${tmp}/regions-zoom.txt"
refuses_list "a zoom that is no number is refused" "is not a name, a zoom and charts" "${tmp}/regions-zoom.txt"

if [[ "${failed}" -ne 0 ]]; then
  echo "scripts/cycle-look-test.sh: FAILED" >&2
  exit 1
fi
echo "scripts/cycle-look-test.sh: every check passed"
