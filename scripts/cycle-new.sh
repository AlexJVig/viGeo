#!/usr/bin/env bash
# Says whether there is something to publish: an edition in effect that is
# not published yet, or a region that is not.
#
# out/current/editions.json, which scripts/cycle-look.sh writes, is held
# against the manifest of the set that was published last. The last line
# printed is "new=true" if some chart is not in that manifest in the edition
# now in effect, or if a region is not in it with the same charts in the same
# order and the same top zoom of its overview. It is "new=false" if every
# chart and every region is. The charts and regions that are new are named
# before it. Without a manifest, every one is new. A manifest without
# regions has none.
#
# Usage: scripts/cycle-new.sh [<manifest.json>]
# Needs: bash and jq.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
editions="${root}/out/current/editions.json"

if [[ $# -gt 1 ]]; then
  echo "usage: scripts/cycle-new.sh [<manifest.json>]" >&2
  exit 2
fi
if [[ ! -f "${editions}" ]]; then
  echo "error: ${editions} is missing: run scripts/cycle-look.sh" >&2
  exit 1
fi

published='{"charts":[],"regions":[]}'
if [[ $# -eq 1 ]]; then
  if ! published="$(jq --compact-output '{
      charts: [.charts[] | {name, editionNumber, editionDate}],
      regions: [.regions[]? | {name, charts, overviewMaxZoom: .overview.maxZoom}]
    }' "$1")"; then
    echo "error: $1 is not a manifest" >&2
    exit 1
  fi
fi

new="$(jq --raw-output --argjson published "${published}" '
    (.charts[]
     | {name, editionNumber, editionDate} as $now
     | select($published.charts | index($now) | not)
     | "\(.name): edition \(.editionNumber) of \(.editionDate) is not published"),
    (.regions[]?
     | {name, charts, overviewMaxZoom} as $now
     | select($published.regions | index($now) | not)
     | "region \(.name): its \(.charts | length) charts in this order, with an overview up to zoom \(.overviewMaxZoom), are not published")
  ' "${editions}")"
if [[ -n "${new}" ]]; then
  printf '%s\n' "${new}"
  echo "new=true"
else
  echo "new=false"
fi
