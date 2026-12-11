#!/usr/bin/env bash
# tools/payloads/hnetcfgwinetestc/build.sh — the C half of hnetcfg's before/after.
# Usage: tools/payloads/hnetcfgwinetestc/build.sh <arm64|amd64|i386>
#
# Builds hnetcfg_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/hnetcfg`), which
# payload.yaml ships AS system32\hnetcfg.dll: for this boot the C is the only hnetcfg. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja hnetcfg_c) >&2 \
  || { echo "[hnetcfgwinetestc] ninja hnetcfg_c failed; fix: ./vibeos-cli build --arch $A --winetests hnetcfg" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/hnetcfg/hnetcfg_c.dll" "$HERE/hnetcfg_c-$A.dll"
