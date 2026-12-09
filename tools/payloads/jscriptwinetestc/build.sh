#!/usr/bin/env bash
# tools/payloads/jscriptwinetestc/build.sh — the C half of jscript's before/after.
# Usage: tools/payloads/jscriptwinetestc/build.sh <arm64|amd64|i386>
#
# Builds jscript_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/jscript`), which
# payload.yaml ships AS system32\jscript.dll: for this boot the C is the only jscript. That is
# winmmwinetestc's shape, not the same-length rename winhttpwinetestc uses, because a
# renamed copy reaches only the test exe's OWN imports: jscript is also loaded through
# other paths (KnownDlls for urlmon/wininet, every importer in the process, and COM
# activation from the registered InprocServer32 for urlmon's and jscript's classes),
# and all of those would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja jscript_c) >&2 \
  || { echo "[jscriptwinetestc] ninja jscript_c failed; fix: ./vibeos-cli build --arch $A --winetests jscript" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/jscript/jscript_c.dll" "$HERE/jscript_c-$A.dll"
