#!/usr/bin/env bash
# tools/payloads/msxml3winetestc/build.sh — the C half of msxml3's before/after.
# Usage: tools/payloads/msxml3winetestc/build.sh <arm64|amd64|i386>
#
# msxml3 is a COM server: msxml3_winetest.exe names no msxml3 at all (rename_module_refs
# finds nothing), it reaches the DLL only through CoCreateInstance, which loads whatever
# InprocServer32 names. So the list first registers the C copy (`regsvr32.exe /s
# msxmlc.dll`, run from bin like every list entry), which repoints msxml3's CLSIDs at it.
# The suite also creates v2.6/v4.0/v6.0 classes, which msxml2/msxml4/msxml6 own and serve by
# FORWARDING DllGetClassObject to msxml3 by name. Without copies of those three that forward
# to msxmlc (msxmlb/msxmld/msxmlf, registered too), half of each suite ran the shipping
# Rust: the "C" saxreader run faulted at the Rust's own EIP under page heap.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/msxml3/msxml3_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja msxml3_winetest msxml3_c regsvr32 msxml2 msxml4 msxml6) >&2 \
  || { echo "[msxml3winetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests msxml3" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[msxml3winetestc] $EXE still missing after ninja" >&2; exit 1; }
# The lists first: the payload compiler wants every staged binary newer than the
# rest of this directory, and the lists live here (crypt32winetestc borrows another dir's).
(cd "$ROOT" && python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites msxml3 \
  --register msxmlc,msxmlb,msxmld,msxmlf --out-dir "$HERE")
cp "$ROOT/build-$A/dll/win32/msxml3/msxml3_c.dll" "$HERE/msxml3_c-$A.dll"
cp "$ROOT/build-$A/base/system/regsvr32/regsvr32.exe" "$HERE/regsvr32-$A.exe"
cp "$EXE" "$HERE/msxml3_winetest_c-$A.exe"
for pair in msxml2:msxmlb msxml4:msxmld msxml6:msxmlf; do
  python3 "$ROOT/tools/payloads/rename_module_refs.py" "$ROOT/build-$A/dll/win32/${pair%%:*}/${pair%%:*}.dll" \
    "$HERE/${pair##*:}-$A.dll" msxml3 msxmlc
done
