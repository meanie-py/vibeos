#!/usr/bin/env bash
# tools/payloads/riched20winetestc/build.sh — the C half of riched20's before/after.
# Usage: tools/payloads/riched20winetestc/build.sh <arm64|amd64|i386>
#
# Builds riched20_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/riched20`)
# and a copy of riched20_winetest.exe whose "riched20" references (the import, any
# LoadLibrary/GetModuleHandle strings) read "riched2c", the same length. riched20 is not a
# KnownDLL, but a same-named copy beside the exe would also capture every OTHER importer in
# the process; the rename sends only the exe's own calls to the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/riched20/riched20_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja riched20_winetest riched20_c) >&2 \
  || { echo "[riched20winetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests riched20" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[riched20winetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/riched20/riched20_c.dll" "$HERE/riched20_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/riched20_winetest_c-$A.exe" riched20 riched2c
