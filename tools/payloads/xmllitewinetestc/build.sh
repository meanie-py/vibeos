#!/usr/bin/env bash
# tools/payloads/xmllitewinetestc/build.sh — the C half of xmllite's before/after.
# Usage: tools/payloads/xmllitewinetestc/build.sh <arm64|amd64|i386>
#
# Builds xmllite_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/xmllite`)
# and a copy of xmllite_winetest.exe whose "xmllite.dll" strings (the import and any
# GetModuleHandle/LoadLibrary lookups) read "xmllitc.dll", the same length, so the C oracle
# loads beside the shipping xmllite.dll instead of being mistaken for it. The exe's own
# calls reach the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/xmllite/xmllite_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja xmllite_winetest xmllite_c) >&2 \
  || { echo "[xmllitewinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests xmllite" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[xmllitewinetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/xmllite/xmllite_c.dll" "$HERE/xmllite_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/xmllite_winetest_c-$A.exe" xmllite xmllitc
