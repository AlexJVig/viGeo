#!/usr/bin/env bash
# Builds the program for the browser, and with arguments, runs it in Node.
#
# The program is built for Rust's target wasm32-wasip1: the same program as
# on the desktop, as one wasm file. The file is copied to browser/vigeo.wasm,
# where the browser's worker and browser/run.mjs look for it. Git does not
# keep that file.
#
# With arguments, the program is run through browser/run.mjs. The program
# sees the folder that this script is run from as its root, and names its
# files by paths from there.
#
# Usage: scripts/browser.sh
#        scripts/browser.sh tile testdata/<chart>.tif out/<name>.pmtiles
# Needs: bash, cargo with Rust's target wasm32-wasip1
#        (rustup target add wasm32-wasip1), and with arguments, Node. Node 24
#        ran it on GitHub. An older Node was not tried.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
here="$(pwd)"

cd "${root}"
cargo build --release --locked -p vigeo --target wasm32-wasip1 >&2
cp "target/wasm32-wasip1/release/vigeo.wasm" browser/vigeo.wasm

if [[ $# -gt 0 ]]; then
  cd "${here}"
  exec node "${root}/browser/run.mjs" "$@"
fi
