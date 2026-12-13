#!/usr/bin/env bash
# tools/payloads/ieframewinetestc/build.sh — the C half of ieframe's before/after (lane iedlls).
# Usage: tools/payloads/ieframewinetestc/build.sh <arm64|amd64|i386>
#
# Builds ieframe_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/ieframe`), which
# payload.yaml ships AS system32\ieframe.dll: for this boot the C is the only ieframe. A renamed copy
# would reach only the test exe's own imports, and ieframe is also reached through COM activation
# of its registered InprocServer32 classes (and shdocvw loads ieframe by name), all of which
# would still bind the shipping Rust. urlmonwinetestc's shape.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja ieframe_c) >&2 \
  || { echo "[ieframewinetestc] ninja ieframe_c failed; fix: ./vibeos-cli build --arch $A --winetests \"ieframe shdocvw\"" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/ieframe/ieframe_c.dll" "$HERE/ieframe_c-$A.dll"
