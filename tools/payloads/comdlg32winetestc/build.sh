#!/usr/bin/env bash
# tools/payloads/comdlg32winetestc/build.sh — the C half of comdlg32's before/after.
# Usage: tools/payloads/comdlg32winetestc/build.sh <arm64|amd64|i386>
#
# Builds comdlg32_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/comdlg32`)
# and a copy of comdlg32_winetest.exe whose "comdlg32.dll" strings (the import and any
# GetModuleHandle/LoadLibrary lookups) read "comdlg3c.dll", the same length. Renaming is the
# only way in: comdlg32 is a KnownDLL (boot/bootdata/hivesys.inf), so a comdlg32.dll beside
# the exe is ignored. DLLs the suite loads that import comdlg32 themselves still
# bind the Rust one; the exe's own calls reach the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/comdlg32/comdlg32_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja comdlg32_winetest comdlg32_c) >&2 \
  || { echo "[comdlg32winetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests comdlg32" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[comdlg32winetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/comdlg32/comdlg32_c.dll" "$HERE/comdlg32_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/comdlg32_winetest_c-$A.exe" comdlg32 comdlg3c
