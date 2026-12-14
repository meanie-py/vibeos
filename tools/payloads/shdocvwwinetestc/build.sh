#!/usr/bin/env bash
# tools/payloads/shdocvwwinetestc/build.sh — the C half of shdocvw's before/after (lane iedlls).
# Usage: tools/payloads/shdocvwwinetestc/build.sh <arm64|amd64|i386>
#
# Builds shdocvw_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/shdocvw`), which
# payload.yaml ships AS system32\shdocvw.dll: for this boot the C is the only shdocvw. A renamed copy
# would reach only the test exe's own imports, and shdocvw is also reached through COM activation
# of its registered InprocServer32 classes (and shdocvw loads ieframe by name), all of which
# would still bind the shipping Rust. urlmonwinetestc's shape.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja shdocvw_c) >&2 \
  || { echo "[shdocvwwinetestc] ninja shdocvw_c failed; fix: ./vibeos-cli build --arch $A --winetests \"ieframe shdocvw\"" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/shdocvw/shdocvw_c.dll" "$HERE/shdocvw_c-$A.dll"
