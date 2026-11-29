#!/usr/bin/env bash
# tools/payloads/msxml3winetestc/build.sh — the C half of msxml3's before/after.
# Usage: tools/payloads/msxml3winetestc/build.sh <arm64|amd64|i386>
#
# msxml3 is a COM server, so renaming the exe's references (crypt32winetestc's
# same-length trick: msxml3 -> msxmlc) is not enough: Wine's suite mostly reaches it
# through CoCreateInstance, which loads whatever InprocServer32 names. So the list's
# first line registers the C copy (`regsvr32.exe /s msxmlc.dll`, run from bin like every
# list entry), which repoints the CLSIDs at it for the rest of the boot.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/msxml3/msxml3_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja msxml3_winetest msxml3_c regsvr32) >&2 \
  || { echo "[msxml3winetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests msxml3" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[msxml3winetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/msxml3/msxml3_c.dll" "$HERE/msxml3_c-$A.dll"
cp "$ROOT/build-$A/base/system/regsvr32/regsvr32.exe" "$HERE/regsvr32-$A.exe"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/msxml3_winetest_c-$A.exe" msxml3 msxmlc

cd "$ROOT"
python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites msxml3 --register msxmlc --out-dir "$HERE"
