#!/usr/bin/env bash
# tools/payloads/shlwapigradec/build.sh — the C half of shlwapigrade.
# Usage: tools/payloads/shlwapigradec/build.sh <arm64|amd64|i386>
# Same shape as shlwapiwinetestc/build.sh: shlwapi_c.dll plus renamed copies of both exes.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
B="$ROOT/build-$A"
(cd "$B" && bash ../tools/canon-run.sh ninja shlwapi_winetest shlwapi_apitest shlwapi_c) >&2 \
  || { echo "[shlwapigradec] ninja failed; fix: ./vibeos-cli build --arch $A --apitests --winetests shlwapi" >&2; exit 1; }
cp "$B/dll/win32/shlwapi/shlwapi_c.dll" "$HERE/shlwapi_c-$A.dll"
for t in winetests/shlwapi/shlwapi_winetest apitests/shlwapi/shlwapi_apitest; do
  python3 "$ROOT/tools/payloads/rename_module_refs.py" "$B/modules/rostests/$t.exe" \
    "$HERE/$(basename "$t")_c-$A.exe" shlwapi shlwapc
done
