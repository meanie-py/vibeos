#!/usr/bin/env bash
# tools/payloads/mapi32winetestc/build.sh — the C half of mapi32's before/after.
# Usage: tools/payloads/mapi32winetestc/build.sh <arm64|amd64|i386>
#
# Builds mapi32_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/mapi32`), which
# payload.yaml ships AS system32\mapi32.dll: for this boot the C is the only mapi32. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja mapi32_c) >&2 \
  || { echo "[mapi32winetestc] ninja mapi32_c failed; fix: ./vibeos-cli build --arch $A --winetests mapi32" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/mapi32/mapi32_c.dll" "$HERE/mapi32_c-$A.dll"
