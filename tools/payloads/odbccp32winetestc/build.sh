#!/usr/bin/env bash
# tools/payloads/odbccp32winetestc/build.sh — the C half of odbccp32's before/after.
# Usage: tools/payloads/odbccp32winetestc/build.sh <arm64|amd64|i386>
#
# Builds odbccp32_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/odbccp32`), which
# payload.yaml ships AS system32\odbccp32.dll: for this boot the C is the only odbccp32. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja odbccp32_c) >&2 \
  || { echo "[odbccp32winetestc] ninja odbccp32_c failed; fix: ./vibeos-cli build --arch $A --winetests odbccp32" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/odbccp32/odbccp32_c.dll" "$HERE/odbccp32_c-$A.dll"
