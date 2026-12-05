#!/usr/bin/env bash
# tools/payloads/gdipluswinetestc/build.sh — the C half of gdiplus's before/after.
# Usage: tools/payloads/gdipluswinetestc/build.sh <arm64|amd64|i386>
#
# Builds gdiplus_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/gdiplus`)
# and a copy of gdiplus_winetest.exe whose "gdiplus" references (the import, any
# LoadLibrary/GetModuleHandle strings) read "gdipluc", the same length. gdiplus is not a
# KnownDLL, but a same-named copy beside the exe would also capture every OTHER importer in
# the process; the rename sends only the exe's own calls to the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/gdiplus/gdiplus_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja gdiplus_winetest gdiplus_c) >&2 \
  || { echo "[gdipluswinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests gdiplus" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[gdipluswinetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/gdiplus/gdiplus_c.dll" "$HERE/gdiplus_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/gdiplus_winetest_c-$A.exe" gdiplus gdipluc
