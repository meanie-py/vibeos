#!/usr/bin/env bash
# tools/payloads/usp10winetestc/build.sh — the C half of usp10's before/after.
# Usage: tools/payloads/usp10winetestc/build.sh <arm64|amd64|i386>
#
# Builds usp10_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/usp10`)
# and a copy of usp10_winetest.exe whose "usp10.dll" strings (the import and any
# GetModuleHandle/LoadLibrary lookups) read "usp1c.dll", the same length. Renaming is the
# only way in: usp10 is a KnownDLL (boot/bootdata/hivesys.inf), so a usp10.dll beside
# the exe is ignored. DLLs the suite loads that import usp10 themselves (lpk, riched20) still
# bind the Rust one; the exe's own calls reach the C.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/usp10/usp10_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja usp10_winetest usp10_c) >&2 \
  || { echo "[usp10winetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests usp10" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[usp10winetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/usp10/usp10_c.dll" "$HERE/usp10_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/usp10_winetest_c-$A.exe" usp10 usp1c
