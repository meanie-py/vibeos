#!/usr/bin/env bash
# tools/payloads/itsswinetestc/build.sh — the C half of itss's before/after.
# Usage: tools/payloads/itsswinetestc/build.sh <arm64|amd64|i386>
#
# itss is a COM server: itss_winetest.exe imports no itss at all, it reaches the DLL only
# through CoGetClassObject (CLSID_ITSProtocol, CLSID_MkProtocol), which loads whatever
# InprocServer32 names. So the list first registers the C copy (`regsvr32.exe /s itsc.dll`,
# run from bin like every list entry), which repoints itss's CLSIDs at it -- the msxml3winetestc
# pattern. itsc.dll is the pre-flip C (`python -m rustconv.c_oracle dll/win32/itss`), its
# DllRegisterServer writing its own path. Nothing else forwards to itss, so nothing else needs
# a copy.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/itss/itss_winetest.exe"
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja itss_winetest itss_c regsvr32) >&2 \
  || { echo "[itsswinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests itss" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[itsswinetestc] $EXE still missing after ninja" >&2; exit 1; }
# The lists first: the payload compiler wants every staged binary newer than the
# rest of this directory, and the lists live here.
(cd "$ROOT" && python3 tools/payloads/olewinetest/gen_suites.py --arch "$A" --suites itss \
  --register itsc --out-dir "$HERE")
cp "$ROOT/build-$A/dll/win32/itss/itss_c.dll" "$HERE/itss_c-$A.dll"
cp "$ROOT/build-$A/base/system/regsvr32/regsvr32.exe" "$HERE/regsvr32-$A.exe"
cp "$EXE" "$HERE/itss_winetest_c-$A.exe"
