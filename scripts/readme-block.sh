#!/usr/bin/env bash
# Prints what the README tells a stranger to type, cut out of README.md, so
# that the stranger's workflow and a local check run the very text that a
# stranger copies.
#
# README.md marks each of three places with two HTML comments, which GitHub
# does not show. They stand on lines of their own, around one fenced block:
#
#   <!-- readme-block:NAME -->
#   ```sh
#   the lines
#   ```
#   <!-- /readme-block:NAME -->
#
# NAME is one of these:
#
#   install   the line that installs the program
#   tile      the commands of the first example: fetch the sample chart,
#             unpack it and tile it
#   sha256    the line that sha256sum prints for the tile file that example
#             makes: the SHA-256, two spaces and the file's name
#
# With no name, this prints the tile block. For install and tile it prints
# the lines of the fenced block, as they stand. For sha256 it prints the
# SHA-256 alone, which is the one place that holds the value that a run is
# held against.
#
# It stops with a message and a status that is not 0 if a marker is missing
# or there is more than one of it, if a closing marker comes before its
# opening one, if anything but one fenced block lies between the markers,
# if the block is empty, or, for sha256, if the line is not a SHA-256 and a
# name. A README that was checked out with Windows line ends is read as
# well.
#
# Usage: scripts/readme-block.sh [install|tile|sha256]
# Needs: bash 3.2 or later, awk and tr.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readme="${root}/README.md"
usage="usage: scripts/readme-block.sh [install|tile|sha256]"

if [[ $# -gt 1 ]]; then
  echo "${usage}" >&2
  exit 2
fi
name="${1:-tile}"
case "${name}" in
  install | tile | sha256) ;;
  *)
    echo "error: ${name} is not a block of the README" >&2
    echo "${usage}" >&2
    exit 2
    ;;
esac

if [[ ! -f "${readme}" ]]; then
  echo "error: ${readme} is missing" >&2
  exit 1
fi

# The README without carriage returns.
text="$(tr -d '\r' <"${readme}")"
opening="<!-- readme-block:${name} -->"
closing="<!-- /readme-block:${name} -->"

# How many lines are exactly this marker.
count() {
  printf '%s\n' "${text}" | awk -v marker="$1" '$0 == marker { n++ } END { print n + 0 }'
}
for marker in "${opening}" "${closing}"; do
  found="$(count "${marker}")"
  if [[ "${found}" -ne 1 ]]; then
    echo "error: README.md has ${found} lines that are exactly \"${marker}\", and must have one" >&2
    exit 1
  fi
done

# The lines of the fenced block between the markers. The awk program stops
# with a message if anything else lies there, or if the markers are in the
# wrong order.
block="$(printf '%s\n' "${text}" | awk -v opening="${opening}" -v closing="${closing}" '
  function bad(why) {
    print "error: README.md, between " opening " and " closing ": " why > "/dev/stderr"
    failed = 1
    exit 1
  }
  # state 0: before the opening marker
  #       1: after it, before the fence
  #       2: inside the fence
  #       3: after the fence, before the closing marker
  #       4: after the closing marker
  $0 == opening { state = 1; next }
  $0 == closing {
    if (state != 3) bad("the closing marker does not follow one fenced block")
    state = 4
    next
  }
  state == 1 {
    if ($0 ~ /^[ \t]*$/) next
    if ($0 ~ /^```/) { state = 2; next }
    bad("the opening marker is not followed by a fenced block")
  }
  state == 2 {
    if ($0 ~ /^```/) { state = 3; next }
    print
    lines++
    next
  }
  state == 3 {
    if ($0 ~ /^[ \t]*$/) next
    bad("something lies between the fenced block and the closing marker")
  }
  END {
    if (failed) exit 1
    if (state != 4) bad("the markers are in the wrong order")
    if (lines == 0) bad("the fenced block is empty")
  }
')"

if [[ "${name}" != "sha256" ]]; then
  printf '%s\n' "${block}"
  exit 0
fi

# One line: 64 hexadecimal digits, two spaces and a file name.
if [[ "$(printf '%s\n' "${block}" | wc -l | tr -d ' ')" -ne 1 ]]; then
  echo "error: README.md: the sha256 block must hold one line" >&2
  exit 1
fi
checksum_line='^[0-9a-f]{64}  [^[:space:]]+$'
if [[ ! "${block}" =~ ${checksum_line} ]]; then
  echo "error: README.md: the sha256 block is not a SHA-256, two spaces and a file name: ${block}" >&2
  exit 1
fi
printf '%s\n' "${block%% *}"
