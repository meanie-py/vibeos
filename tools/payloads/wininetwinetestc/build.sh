#!/usr/bin/env bash
# tools/payloads/wininetwinetestc/build.sh — the C half of wininet's before/after.
# Usage: tools/payloads/wininetwinetestc/build.sh <arm64|amd64|i386>
#
# Builds wininet_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/wininet`), which
# payload.yaml ships AS system32\wininet.dll: for this boot the C is the only wininet. That is
# winmmwinetestc's shape, not the same-length rename winhttpwinetestc uses, because a
# renamed copy reaches only the test exe's OWN imports: wininet is also loaded through
# other paths (KnownDlls for urlmon/wininet, every importer in the process, and COM
# activation from the registered InprocServer32 for urlmon's and jscript's classes),
# and all of those would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja wininet_c) >&2 \
  || { echo "[wininetwinetestc] ninja wininet_c failed; fix: ./vibeos-cli build --arch $A --winetests wininet" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/wininet/wininet_c.dll" "$HERE/wininet_c-$A.dll"
