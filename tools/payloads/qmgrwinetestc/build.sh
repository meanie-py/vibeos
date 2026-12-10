#!/usr/bin/env bash
# tools/payloads/qmgrwinetestc/build.sh — the C half of qmgr's before/after.
# Usage: tools/payloads/qmgrwinetestc/build.sh <arm64|amd64|i386>
#
# Builds qmgr_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/qmgr`), which
# payload.yaml ships AS system32\qmgr.dll: for this boot the C is the only qmgr. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja qmgr_c) >&2 \
  || { echo "[qmgrwinetestc] ninja qmgr_c failed; fix: ./vibeos-cli build --arch $A --winetests qmgr" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/qmgr/qmgr_c.dll" "$HERE/qmgr_c-$A.dll"
