#!/usr/bin/env bash
# tools/payloads/dbghelpwinetestc/build.sh — the C half of dbghelp's before/after.
# Usage: tools/payloads/dbghelpwinetestc/build.sh <arm64|amd64|i386>
#
# Builds dbghelp_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/dbghelp`)
# and a copy of dbghelp_winetest.exe whose "dbghelp" references (the import, any
# LoadLibrary/GetModuleHandle strings) read "dbghelc", the same length. dbghelp is not a
# KnownDLL, but a same-named copy beside the exe would also capture every OTHER importer in
# the process; the rename sends only the exe's own calls to the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/dbghelp/dbghelp_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja dbghelp_winetest dbghelp_c) >&2 \
  || { echo "[dbghelpwinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests dbghelp" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[dbghelpwinetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/dbghelp/dbghelp_c.dll" "$HERE/dbghelp_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/dbghelp_winetest_c-$A.exe" dbghelp dbghelc
