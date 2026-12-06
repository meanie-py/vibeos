#!/usr/bin/env bash
# tools/payloads/uxthemewinetestc/build.sh — the C half of uxtheme's before/after.
# Usage: tools/payloads/uxthemewinetestc/build.sh <arm64|amd64|i386>
#
# Builds uxtheme_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/uxtheme`)
# and a copy of uxtheme_winetest.exe whose "uxtheme" references (the import, any
# LoadLibrary/GetModuleHandle strings) read "uxthemc", the same length. uxtheme is a KnownDLL (boot/bootdata/hivesys.inf), so a uxtheme.dll beside
# the exe is ignored: the rename is the only way in. user32 still loads the shipping Rust
# uxtheme for its theme hooks; the exe's own calls reach the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/uxtheme/uxtheme_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja uxtheme_winetest uxtheme_c) >&2 \
  || { echo "[uxthemewinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests uxtheme" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[uxthemewinetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/uxtheme/uxtheme_c.dll" "$HERE/uxtheme_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/uxtheme_winetest_c-$A.exe" uxtheme uxthemc
