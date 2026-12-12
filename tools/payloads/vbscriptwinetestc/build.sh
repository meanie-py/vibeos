#!/usr/bin/env bash
# tools/payloads/vbscriptwinetestc/build.sh — the C half of vbscript's before/after.
# Usage: tools/payloads/vbscriptwinetestc/build.sh <arm64|amd64|i386>
#
# Builds vbscript_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/vbscript`), which
# payload.yaml ships AS system32\vbscript.dll: for this boot the C is the only vbscript. That is
# winmmwinetestc's shape, not the same-length rename winhttpwinetestc uses, because a
# renamed copy reaches only the test exe's OWN imports: vbscript is also loaded through
# other paths (KnownDlls for urlmon/wininet, every importer in the process, and COM
# activation from the registered InprocServer32 for urlmon's and vbscript's classes),
# and all of those would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja vbscript_c) >&2 \
  || { echo "[vbscriptwinetestc] ninja vbscript_c failed; fix: ./vibeos-cli build --arch $A --winetests vbscript" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/vbscript/vbscript_c.dll" "$HERE/vbscript_c-$A.dll"
