#!/usr/bin/env bash
# tools/payloads/winhttpwinetestc/build.sh — the C half of winhttp's before/after.
# Usage: tools/payloads/winhttpwinetestc/build.sh <arm64|amd64|i386>
#
# Builds winhttp_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/winhttp`)
# and a copy of winhttp_winetest.exe whose "winhttp" references (the import, any
# LoadLibrary/GetModuleHandle strings) read "winhttc", the same length. winhttp is not a KnownDLL, but a same-named copy beside the exe would also capture
# every OTHER importer in the process (jsproxy, wininet's callers); the rename sends only the
# exe's own calls to the C.
# --keep-bare: the suite has a subtest named "winhttp", which the bare-name rule renamed in the
# exe's test table, so `winhttp_winetest.exe winhttp` answered "test 'winhttp' does not exist"
# and the C half of that subtest never ran. Every module reference in the suite's source is
# "winhttp.dll" (import, GetModuleHandleA), which --keep-bare still renames.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
EXE="$ROOT/build-$A/modules/rostests/winetests/winhttp/winhttp_winetest.exe"
# Both are built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja winhttp_winetest winhttp_c) >&2 \
  || { echo "[winhttpwinetestc] ninja failed; fix: ./vibeos-cli build --arch $A --winetests winhttp" >&2; exit 1; }
[ -f "$EXE" ] || { echo "[winhttpwinetestc] $EXE still missing after ninja" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/winhttp/winhttp_c.dll" "$HERE/winhttp_c-$A.dll"
python3 "$ROOT/tools/payloads/rename_module_refs.py" "$EXE" "$HERE/winhttp_winetest_c-$A.exe" winhttp winhttc --keep-bare
