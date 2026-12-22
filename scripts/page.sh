#!/usr/bin/env bash
# Puts the public page together in out/page/, which git ignores.
#
# The page shows the Washington sectional, edition 99, tiled by viGeo and by
# GDAL, in two maps side by side. This script makes the folder that a web
# server serves. It deploys nothing: .github/workflows/page.yml does that,
# by hand, after the comparison has passed.
#
# out/page/ is emptied first, and then holds, as real copies (a symbolic link
# or a hard link would not be taken by GitHub Pages):
#
#   index.html          the page, from site/index.html
#   washington.pmtiles  viGeo's tile file, from the comparison
#   gdal/               GDAL's tiles, from the comparison: <zoom>/<column>/<row>.png
#   facts.json          the size and SHA-256 of viGeo's file, the number and
#                       size of GDAL's tiles, the commit and the date. The page
#                       leaves those lines out if the file is not there.
#   browser/            the tiling page: index.html, host.js, worker.js and
#                       vigeo.wasm
#   notices/            LICENSE.txt, THIRD-PARTY-NOTICES.txt and Rust's
#                       COPYRIGHT-library.html, with a small index.html. The
#                       first two are copies of LICENSE and
#                       THIRD-PARTY-NOTICES.md under names with an extension
#                       that a web server knows as plain text: for a file
#                       with no extension, or with .md, a browser may save the
#                       file in place of showing it.
#   lib/                only with --libs
#
# The comparison's folder is out/compare/washington/, which
# scripts/compare.sh washington fills. The program for the browser is
# browser/vigeo.wasm, which scripts/browser.sh builds. The page takes its two
# map libraries from unpkg, at fixed versions, and holds each file against an
# integrity hash. To compute a hash from a file that unpkg serves:
#
#   curl -sSL https://unpkg.com/pmtiles@4.5.0/dist/pmtiles.js \
#     | openssl dgst -sha384 -binary | openssl base64 -A
#
# and write it in site/index.html as sha384-<that>.
#
# Options:
#   --compare <folder>  the comparison's folder, with vigeo.pmtiles and gdal/
#                       (default out/compare/washington)
#   --wasm <file>       another program for the browser than browser/vigeo.wasm
#   --libs <folder>     for a look where unpkg cannot be reached: copies
#                       maplibre-gl.js, maplibre-gl.css and pmtiles.js from the
#                       folder into lib/ of the site, and makes the page load
#                       them from there. Each file must still match the page's
#                       integrity attribute. A site made so is for looking at,
#                       not for publishing: the page's text still says that
#                       unpkg is where the libraries come from.
#
# Usage: scripts/page.sh [--compare <folder>] [--wasm <file>] [--libs <folder>]
# Needs: bash, git, jq, find, awk, and sha256sum or shasum. With --libs also
#        openssl. rustc, for COPYRIGHT-library.html, which comes with it.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${root}/out/page"
usage="usage: scripts/page.sh [--compare <folder>] [--wasm <file>] [--libs <folder>]"

compare="${root}/out/compare/washington"
wasm="${root}/browser/vigeo.wasm"
libs=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --compare | --wasm | --libs)
      if [[ $# -lt 2 || -z "$2" ]]; then
        echo "error: $1 needs a value" >&2
        echo "${usage}" >&2
        exit 2
      fi
      case "$1" in
        --compare) compare="$2" ;;
        --wasm) wasm="$2" ;;
        --libs) libs="$2" ;;
      esac
      shift 2
      ;;
    -h | --help)
      echo "${usage}"
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      echo "${usage}" >&2
      exit 2
      ;;
  esac
done

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# The SHA-384 of a file as the integrity attribute writes it, in base 64.
sha384_base64() {
  openssl dgst -sha384 -binary "$1" | openssl base64 -A
}

fail() {
  echo "error: $*" >&2
  exit 1
}

# Every part is looked for before anything is emptied or copied.
page="${root}/site/index.html"
[[ -f "${page}" ]] || fail "${page} is missing"

[[ -d "${compare}" ]] || fail "the comparison's folder ${compare} is missing: run scripts/compare.sh washington"
compare="$(cd "${compare}" && pwd)"
tile_file="${compare}/vigeo.pmtiles"
gdal_tiles="${compare}/gdal"
[[ -s "${tile_file}" ]] || fail "${tile_file} is missing or empty: run scripts/compare.sh washington"
[[ -d "${gdal_tiles}" ]] || fail "${gdal_tiles} is missing: run scripts/compare.sh washington"
# Only plain files and folders go into the site.
odd="$(find "${gdal_tiles}" ! -type f ! -type d | head -n 3 || true)"
[[ -z "${odd}" ]] || fail "${gdal_tiles} holds something that is no plain file or folder, for example: ${odd}"
[[ -f "${tile_file}" && ! -L "${tile_file}" ]] || fail "${tile_file} is no plain file"
gdal_count=0
gdal_bytes=0
# wc prints a total for each batch of files that find gives it, and those
# lines are left out.
read -r gdal_count gdal_bytes < <(
  find "${gdal_tiles}" -type f -name '*.png' -exec wc -c {} + \
    | awk '$2 != "total" { n++; s += $1 } END { print n + 0, s + 0 }'
)
[[ "${gdal_count}" -gt 0 ]] || fail "${gdal_tiles} holds no PNG tile"

for part in index.html host.js worker.js; do
  [[ -f "${root}/browser/${part}" ]] || fail "${root}/browser/${part} is missing"
done
[[ -f "${wasm}" ]] || fail "the program for the browser, ${wasm}, is missing: run scripts/browser.sh"
[[ ! -L "${wasm}" ]] || fail "${wasm} is a symbolic link"
if [[ "$(head -c 4 "${wasm}" | od -An -tx1 | tr -d ' \n')" != "0061736d" ]]; then
  fail "${wasm} is no wasm file"
fi

for part in LICENSE THIRD-PARTY-NOTICES.md; do
  [[ -f "${root}/${part}" ]] || fail "${root}/${part} is missing"
done
command -v rustc >/dev/null 2>&1 || fail "rustc is not found: COPYRIGHT-library.html comes from the Rust toolchain"
rust_notice="$(cd "${root}" && rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html"
[[ -f "${rust_notice}" ]] || fail "${rust_notice} is missing: the Rust toolchain should have it"

if [[ -n "${libs}" ]]; then
  [[ -d "${libs}" ]] || fail "the folder for --libs, ${libs}, is missing"
  libs="$(cd "${libs}" && pwd)"
  for part in maplibre-gl.js maplibre-gl.css pmtiles.js; do
    [[ -f "${libs}/${part}" ]] || fail "${libs}/${part} is missing"
  done
  command -v openssl >/dev/null 2>&1 || fail "openssl is needed for --libs"
fi

command -v jq >/dev/null 2>&1 || fail "jq is needed"
cd "${root}"
commit=""
dirty=false
if commit="$(git rev-parse HEAD 2>/dev/null)"; then
  if [[ -n "$(git status --porcelain 2>/dev/null)" ]]; then
    dirty=true
  fi
else
  commit=""
  echo "notice: this is no git checkout, so facts.json gets no commit" >&2
fi

# Start from nothing.
rm -rf "${out}"
mkdir -p "${out}/browser" "${out}/notices"

cp "${page}" "${out}/index.html"

# viGeo's file: its SHA-256 is taken from the original and from the copy, and
# the two must be the same. That is the one that facts.json holds.
tile_sha256="$(sha256 "${tile_file}")"
cp "${tile_file}" "${out}/washington.pmtiles"
copy_sha256="$(sha256 "${out}/washington.pmtiles")"
if [[ "${copy_sha256}" != "${tile_sha256}" ]]; then
  fail "the copy of the tile file has SHA-256 ${copy_sha256}, and the original ${tile_sha256}"
fi
tile_bytes="$(wc -c <"${out}/washington.pmtiles" | tr -d ' ')"

cp -R "${gdal_tiles}" "${out}/gdal"
read -r copied_count copied_bytes < <(
  find "${out}/gdal" -type f -name '*.png' -exec wc -c {} + \
    | awk '$2 != "total" { n++; s += $1 } END { print n + 0, s + 0 }'
)
if [[ "${copied_count}" != "${gdal_count}" || "${copied_bytes}" != "${gdal_bytes}" ]]; then
  fail "the copy of GDAL's tiles has ${copied_count} files and ${copied_bytes} bytes, and the original ${gdal_count} and ${gdal_bytes}"
fi

for part in index.html host.js worker.js; do
  cp "${root}/browser/${part}" "${out}/browser/${part}"
done
cp "${wasm}" "${out}/browser/vigeo.wasm"

cp "${root}/LICENSE" "${out}/notices/LICENSE.txt"
cp "${root}/THIRD-PARTY-NOTICES.md" "${out}/notices/THIRD-PARTY-NOTICES.txt"
cp "${rust_notice}" "${out}/notices/COPYRIGHT-library.html"
cat >"${out}/notices/index.html" <<'EOF'
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>viGeo: licenses and notices</title>
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
  :root { color-scheme: light dark; }
  body { font: 15px/1.5 system-ui, sans-serif; margin: 0; }
  main { max-width: 46em; margin: 0 auto; padding: 12px 16px 32px; }
  h1 { font-size: 22px; margin: 12px 0; }
</style>
</head>
<body>
<main>
  <h1>Licenses and notices</h1>
  <p>These are the licenses and notices of the code in viGeo and in its
  program for the browser. LICENSE is viGeo's own license, THIRD-PARTY-NOTICES
  has the notices of the code that came from other projects, and
  COPYRIGHT-library.html is Rust's own list of the licenses of its standard
  library, from the toolchain that built the program.</p>
  <ul>
    <li><a href="LICENSE.txt">LICENSE.txt</a></li>
    <li><a href="THIRD-PARTY-NOTICES.txt">THIRD-PARTY-NOTICES.txt</a></li>
    <li><a href="COPYRIGHT-library.html">COPYRIGHT-library.html</a></li>
  </ul>
  <p><a href="../">Back to the page</a></p>
</main>
</body>
</html>
EOF

# The page's three libraries, from folder given with --libs. Each file must
# be the one that the page's integrity attribute names, or the browser would
# refuse it.
if [[ -n "${libs}" ]]; then
  mkdir -p "${out}/lib"
  for part in maplibre-gl.js maplibre-gl.css pmtiles.js; do
    case "${part}" in
      maplibre-gl.js | maplibre-gl.css) address="https://unpkg.com/maplibre-gl@5.24.1/dist/${part}" ;;
      pmtiles.js) address="https://unpkg.com/pmtiles@4.5.0/dist/${part}" ;;
    esac
    wanted="$(grep -F "${address}" "${out}/index.html" | sed -n 's/.*integrity="\(sha384-[^"]*\)".*/\1/p')"
    [[ -n "${wanted}" ]] || fail "the page has no integrity attribute for ${address}"
    found="sha384-$(sha384_base64 "${libs}/${part}")"
    if [[ "${found}" != "${wanted}" ]]; then
      fail "${libs}/${part} is ${found}, and the page wants ${wanted}. The browser would refuse it."
    fi
    cp "${libs}/${part}" "${out}/lib/${part}"
    sed "s#${address}#lib/${part}#" "${out}/index.html" >"${out}/index.html.new"
    mv "${out}/index.html.new" "${out}/index.html"
  done
  if grep -q 'https://unpkg\.com/' "${out}/index.html"; then
    fail "the page still has an address on unpkg.com after the libraries were moved to lib/"
  fi
fi

jq -n \
  --arg file "washington.pmtiles" \
  --argjson bytes "${tile_bytes}" \
  --arg sha256 "${tile_sha256}" \
  --argjson tiles "${gdal_count}" \
  --argjson gdal_bytes "${gdal_bytes}" \
  --arg commit "${commit}" \
  --argjson dirty "${dirty}" \
  --arg date "$(date -u +%Y-%m-%d)" \
  '{
    vigeo: { file: $file, bytes: $bytes, sha256: $sha256 },
    gdal: { tiles: $tiles, bytes: $gdal_bytes },
    build: ({ date: $date, dirty: $dirty } + (if $commit == "" then {} else { commit: $commit } end))
  }' >"${out}/facts.json"

# GitHub Pages takes neither symbolic nor hard links, and a file that others
# cannot read would not be served.
if [[ -n "$(find "${out}" -type l)" ]]; then
  fail "there is a symbolic link in ${out}"
fi
chmod -R a+rX "${out}"

files="$(find "${out}" -type f | wc -l | tr -d ' ')"
size="$(du -sh "${out}" | cut -f 1)"
echo "The site is in ${out}: ${files} files, ${size}."
echo "viGeo's file: ${tile_bytes} bytes, SHA-256 ${tile_sha256}"
echo "GDAL's tiles: ${gdal_count} files, ${gdal_bytes} bytes"
if [[ -n "${libs}" ]]; then
  echo "This site loads its libraries from lib/. It is for a look, not for publishing."
fi
