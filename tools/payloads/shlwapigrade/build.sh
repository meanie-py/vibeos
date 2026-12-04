#!/usr/bin/env bash
# tools/payloads/shlwapigrade/build.sh — one suite list for Wine's shlwapi suite plus
# shlwapi_apitest. Usage: tools/payloads/shlwapigrade/build.sh <arm64|amd64|i386>
#
# The payload compiler runs payloads before the main ninja pass, so this builds both exes
# first. The Wine half is shlwapiwinetest's generator (it reads subtests out of the exe);
# the apitest half is the apitest generator restricted to shlwapi_apitest.exe.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
B="$ROOT/build-$A"
(cd "$B" && bash ../tools/canon-run.sh ninja shlwapi_winetest shlwapi_apitest) >&2 \
  || { echo "[shlwapigrade] ninja failed; fix: ./vibeos-cli build --arch $A --apitests --winetests shlwapi" >&2; exit 1; }
for e in winetests/shlwapi/shlwapi_winetest.exe apitests/shlwapi/shlwapi_apitest.exe; do
  [ -f "$B/modules/rostests/$e" ] || { echo "[shlwapigrade] $e still missing after ninja" >&2; exit 1; }
done
T="$(mktemp -d "$HERE/.gen-XXXXXX")"
trap 'rm -rf "$T"' EXIT
cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites shlwapi --register '' --out-dir "$T"
"$ROOT/tools/codegen" apitest-suites --arch "$A" --build-dir "$B" \
  --only shlwapi_apitest.exe --ignore-quarantine --out-dir "$T"
cat "$T/winetest-suites-$A.txt" "$T/apitest-suites-$A.txt" > "$HERE/grade-suites-$A.txt"
cat "$T/winetest-skip-$A.txt" "$T/apitest-skip-$A.txt" > "$HERE/grade-skip-$A.txt"
