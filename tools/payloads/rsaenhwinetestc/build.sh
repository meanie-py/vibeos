#!/usr/bin/env bash
# tools/payloads/rsaenhwinetestc/build.sh — the C half of rsaenh's before/after.
# Usage: tools/payloads/rsaenhwinetestc/build.sh <arm64|amd64|i386>
#
# Builds rsaenh_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/rsaenh`), which
# payload.yaml ships AS system32\rsaenh.dll: for this boot the C is the only rsaenh. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja rsaenh_c) >&2 \
  || { echo "[rsaenhwinetestc] ninja rsaenh_c failed; fix: ./vibeos-cli build --arch $A --winetests rsaenh" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/rsaenh/rsaenh_c.dll" "$HERE/rsaenh_c-$A.dll"
