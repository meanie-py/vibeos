#!/usr/bin/env bash
# tools/payloads/wintrustwinetestc/build.sh — the C half of wintrust's before/after.
# Usage: tools/payloads/wintrustwinetestc/build.sh <arm64|amd64|i386>
#
# Builds wintrust_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/wintrust`)
# and a copy of wintrust_winetest.exe whose "wintrust.dll" strings (the import and any
# GetModuleHandle/LoadLibrary lookups) read "wintrusc.dll", the same length. Renaming is the
# only way in: wintrust is a KnownDLL (boot/bootdata/hivesys.inf), so a wintrust.dll beside
# the exe is ignored. DLLs the suite loads that import wintrust themselves still bind the
# Rust one; the exe's own calls reach the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/wintrust/wintrust_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja wintrust_winetest wintrust_c) >&2 \
  || { echo "[wintrustwinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests wintrust" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[wintrustwinetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/wintrust/wintrust_c.dll" "$HERE/wintrust_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/wintrust_winetest_c-$A.exe" wintrust wintrusc
