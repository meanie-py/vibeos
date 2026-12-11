#!/usr/bin/env bash
# tools/payloads/wbemdispwinetestc/build.sh — the C half of wbemdisp's before/after.
# Usage: tools/payloads/wbemdispwinetestc/build.sh <arm64|amd64|i386>
#
# Builds wbemdisp_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/wbemdisp`), which
# payload.yaml ships AS system32\wbemdisp.dll: for this boot the C is the only wbemdisp. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja wbemdisp_c) >&2 \
  || { echo "[wbemdispwinetestc] ninja wbemdisp_c failed; fix: ./vibeos-cli build --arch $A --winetests wbemdisp" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/wbemdisp/wbemdisp_c.dll" "$HERE/wbemdisp_c-$A.dll"
