#!/usr/bin/env bash
# tools/payloads/windowscodecswinetestc/build.sh — the C half of windowscodecs's before/after.
# Usage: tools/payloads/windowscodecswinetestc/build.sh <arm64|amd64|i386>
#
# windowscodecs is a COM server: most of Wine's suite reaches it through
# CoCreateInstance(CLSID_WICImagingFactory, ..), which loads whatever InprocServer32 names, so
# a renamed exe alone would grade the shipping Rust against itself. As msxml3winetestc does,
# the list first registers the C copy (`regsvr32.exe /s windowscodecc.dll`, run from bin like
# every list entry), repointing windowscodecs's CLSIDs at it. The exe's own direct imports
# (WICConvertBitmapSource, ..) are renamed to the same name, same length.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/windowscodecs/windowscodecs_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja windowscodecs_winetest windowscodecs_c regsvr32) >&2 \
  || { echo "[windowscodecswinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests windowscodecs" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[windowscodecswinetestc] $EXE still missing after ninja" >&2; exit 1; }
# The lists first: the payload compiler wants every staged binary newer than the rest of
# this directory, and the lists live here.
(cd "$ROOT" && python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites windowscodecs \
  --register windowscodecc --out-dir "$HERE")
cp "$ROOT/build-$A/dll/win32/windowscodecs/windowscodecs_c.dll" "$HERE/windowscodecs_c-$A.dll"
cp "$ROOT/build-$A/base/system/regsvr32/regsvr32.exe" "$HERE/regsvr32-$A.exe"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/windowscodecs_winetest_c-$A.exe" \
  windowscodecs windowscodecc
