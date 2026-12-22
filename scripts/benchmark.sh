#!/usr/bin/env bash
# Times viGeo against GDAL on the Washington sectional, on one machine.
#
# Both programs run inside GDAL's pinned container image, so they share the
# machine, its cores and its files. For that, viGeo is first built for
# Linux: it is pure Rust, and Rust's own linker links it, so no C toolchain
# is needed. The chart is copied into the container's own file system and
# the tiles are written there, so that the folder shared with this machine
# is not part of what is timed. viGeo is then also timed as built for this
# machine, outside the container.
#
# What is timed, each with all threads and with one:
#
# - The whole sheet. viGeo tiles a copy of the chart under a name it does
#   not know, so it does not crop it. GDAL runs one "gdal raster pipeline"
#   that expands the palette and tiles, with the zooms viGeo chose, nearest
#   neighbor, "average" for the lower zooms, and blank tiles left out. GDAL
#   writes a folder of tiles. viGeo is timed writing a folder too, and
#   writing one PMTiles file.
# - The cropped chart, which only viGeo makes.
#
# The two do not do quite the same work. GDAL projects some positions and
# fills in the rest, within an eighth of a pixel. viGeo projects every one.
#
# Every run is made several times, three unless a number is given, and the
# fastest is kept: other programs on the machine can only slow a run down.
# The memory is the most the system saw the process hold in that run.
#
# What is printed, and where. The standard output holds the table and
# nothing else, so it can be pasted as it is. The error stream holds cargo's
# messages and one more line for every single run, so that the spread of the
# runs can be seen. A line of a run starts with "# " and has these fields,
# split by " | ": the program, the work, the threads, the number of the run,
# its time, the system's memory (in the container only), viGeo's own count
# (where the program gives one), the clock time with its zone, and the load.
# The container's clock is UTC. Its load is the one of the kernel under the
# container, which on a Mac is Docker's virtual machine. On this machine the
# load is the one that "uptime" gives. Each line of the table has the
# numbers of the fastest of its runs. To keep both:
#   scripts/benchmark.sh 5 > table.md 2> runs.txt; grep '^# ' runs.txt
#
# Usage: scripts/benchmark.sh [<runs>]
# Needs: bash, cargo with Rust's Linux target for this machine's processor
#        (rustup target add aarch64-unknown-linux-musl, or x86_64-...), a
#        running Docker, and the chart from scripts/fetch-sample.sh.

set -euo pipefail

image="ghcr.io/osgeo/gdal:alpine-small-3.13.3"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
chart="${root}/testdata/Washington/Washington SEC.tif"
runs="${1:-3}"

if [[ ! "${runs}" =~ ^[1-9][0-9]*$ ]]; then
  echo "usage: scripts/benchmark.sh [<runs>]" >&2
  exit 2
fi
if [[ ! -f "${chart}" ]]; then
  echo "error: the Washington chart is not in testdata/: run scripts/fetch-sample.sh" >&2
  exit 1
fi

case "$(uname -m)" in
  arm64 | aarch64) target="aarch64-unknown-linux-musl" ;;
  x86_64) target="x86_64-unknown-linux-musl" ;;
  *)
    echo "error: no Linux target is known for a $(uname -m) processor" >&2
    exit 1
    ;;
esac

cd "${root}"
cargo build --release --locked -p vigeo >&2
# The linker's name is asked for through cargo's variable for this target.
linker="CARGO_TARGET_$(echo "${target}" | tr 'a-z-' 'A-Z_')_LINKER"
env "${linker}=rust-lld" cargo build --release --locked -p vigeo --target "${target}" >&2

echo "| Program | Work | Threads | Time | Memory, by the system | Memory, by viGeo's count |"
echo "|---|---|---|---|---|---|"

# Inside the container. Each line of the table is one "run" call: a label,
# the threads, and the command.
docker run --rm -i --network none \
  --env RUNS="${runs}" \
  --volume "$(dirname "${chart}"):/data:ro" \
  --volume "${root}/target/${target}/release:/vigeo:ro" \
  "${image}" sh -s <<'INSIDE'
set -eu
cp "/data/Washington SEC.tif" "/tmp/Washington SEC.tif"
cp "/data/Washington SEC.tif" /tmp/whole.tif
cores="$(nproc)"

# Runs a command RUNS times and prints the fastest run as a line of the
# table: its seconds, the most memory the system saw, and viGeo's own count
# if the command printed one. Every run also gets a line on the error
# stream, which starts with "# ".
run() {
  program="$1"; work="$2"; threads="$3"; shift 3
  best=""; memory=""; counted=""
  for n in $(seq "${RUNS}"); do
    rm -rf /tmp/out /tmp/out.pmtiles
    /usr/bin/time -f '%e %M' -o /tmp/time.txt "$@" > /tmp/stdout.txt 2> /tmp/stderr.txt ||
      { cat /tmp/stderr.txt >&2; exit 1; }
    read -r seconds kilobytes < /tmp/time.txt
    own="$(sed -n 's/.*, \([0-9.]*\) MB of memory at most$/\1 MB/p' /tmp/stdout.txt)"
    echo "# ${program} | ${work} | ${threads} | run ${n} | ${seconds} s | ${kilobytes} kB | ${own} | at $(date '+%H:%M:%S %Z'), load $(cut -d' ' -f1-3 /proc/loadavg)" >&2
    if [ -z "${best}" ] || awk -v a="${seconds}" -v b="${best}" 'BEGIN { exit !(a < b) }'; then
      best="${seconds}"
      memory="$(awk -v k="${kilobytes}" 'BEGIN { printf "%.0f MB", k / 1000 }')"
      counted="${own}"
    fi
  done
  echo "| ${program} | ${work} | ${threads} | ${best} s | ${memory} | ${counted} |"
}

# The zooms viGeo chooses, for GDAL to be given the same ones.
zooms="$(/vigeo/vigeo tile /tmp/whole.tif /tmp/zooms.pmtiles 2> /dev/null |
  sed -n 's/^zooms \([0-9]*\) to \([0-9]*\),.*/\1 \2/p')"
rm -f /tmp/zooms.pmtiles
if [ -z "${zooms}" ]; then
  echo "error: vigeo did not say which zooms it chose" >&2
  exit 1
fi

# GDAL's command, as a small script that "time" can start. Its one argument
# is the number of threads.
cat > /tmp/gdal-tiles.sh <<EOF
#!/bin/sh
exec gdal raster pipeline read /tmp/whole.tif ! color-map --add-alpha ! \
  tile --min-zoom ${zooms% *} --max-zoom ${zooms#* } --resampling nearest \
  --overview-resampling average --skip-blank --webviewer none \
  --num-threads "\$1" /tmp/out
EOF
chmod +x /tmp/gdal-tiles.sh

inside="in the container"
run "viGeo, ${inside}" "whole sheet, one PMTiles file" "${cores}" /vigeo/vigeo tile /tmp/whole.tif /tmp/out.pmtiles
run "viGeo, ${inside}" "whole sheet, one PMTiles file" 1 /vigeo/vigeo tile /tmp/whole.tif /tmp/out.pmtiles --threads 1
run "viGeo, ${inside}" "whole sheet, a folder of tiles" "${cores}" /vigeo/vigeo tile /tmp/whole.tif /tmp/out
run "viGeo, ${inside}" "whole sheet, a folder of tiles" 1 /vigeo/vigeo tile /tmp/whole.tif /tmp/out --threads 1
run "GDAL, ${inside}" "whole sheet, a folder of tiles" "${cores}" /tmp/gdal-tiles.sh ALL_CPUS
run "GDAL, ${inside}" "whole sheet, a folder of tiles" 1 /tmp/gdal-tiles.sh 1
run "viGeo, ${inside}" "cropped chart, one PMTiles file" "${cores}" /vigeo/vigeo tile "/tmp/Washington SEC.tif" /tmp/out.pmtiles
run "viGeo, ${inside}" "cropped chart, one PMTiles file" 1 /vigeo/vigeo tile "/tmp/Washington SEC.tif" /tmp/out.pmtiles --threads 1
INSIDE

# On this machine itself. The time and the memory are the program's own
# figures here, since the system's tools for them differ between systems.
scratch="$(mktemp -d "${root}/out/benchmark.XXXXXX")"
trap 'rm -rf "${scratch}"' EXIT
cp "${chart}" "${scratch}/whole.tif"
cp "${chart}" "${scratch}/Washington SEC.tif"
native() {
  work="$1"; file="$2"; shift 2
  best=""; counted=""; threads=""
  for n in $(seq "${runs}"); do
    rm -f "${scratch}/out.pmtiles"
    summary="$(target/release/vigeo tile "${scratch}/${file}" "${scratch}/out.pmtiles" "$@" 2> /dev/null)"
    seconds="$(printf '%s\n' "${summary}" | sed -n 's/.*, \([0-9.]*\) s on \([0-9]*\) thread.*/\1/p')"
    used="$(printf '%s\n' "${summary}" | sed -n 's/.*, \([0-9.]*\) s on \([0-9]*\) thread.*/\2/p')"
    own="$(printf '%s\n' "${summary}" | sed -n 's/.*, \([0-9.]*\) MB of memory at most$/\1 MB/p')"
    echo "# viGeo, on this machine | ${work} | ${used} | run ${n} | ${seconds} s | | ${own} | at $(date '+%H:%M:%S %Z'), load $(uptime | sed 's/.*load average[s]*: //')" >&2
    if [[ -z "${best}" ]] || awk -v a="${seconds}" -v b="${best}" 'BEGIN { exit !(a < b) }'; then
      best="${seconds}"
      threads="${used}"
      counted="${own}"
    fi
  done
  echo "| viGeo, on this machine | ${work} | ${threads} | ${best} s | | ${counted} |"
}
native "whole sheet, one PMTiles file" whole.tif
native "whole sheet, one PMTiles file" whole.tif --threads 1
native "cropped chart, one PMTiles file" "Washington SEC.tif"
native "cropped chart, one PMTiles file" "Washington SEC.tif" --threads 1
