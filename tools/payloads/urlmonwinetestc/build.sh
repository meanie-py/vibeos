#!/usr/bin/env bash
# tools/payloads/urlmonwinetestc/build.sh — the C half of urlmon's before/after.
# Usage: tools/payloads/urlmonwinetestc/build.sh <arm64|amd64|i386>
#
# Builds urlmon_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/urlmon`), which
# payload.yaml ships AS system32\urlmon.dll: for this boot the C is the only urlmon. That is
# winmmwinetestc's shape, not the same-length rename winhttpwinetestc uses, because a
# renamed copy reaches only the test exe's OWN imports: urlmon is also loaded through
# other paths (KnownDlls for urlmon/wininet, every importer in the process, and COM
# activation from the registered InprocServer32 for urlmon's and jscript's classes),
# and all of those would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja urlmon_c) >&2 \
  || { echo "[urlmonwinetestc] ninja urlmon_c failed; fix: ./vibeos-cli build --arch $A --winetests urlmon" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/urlmon/urlmon_c.dll" "$HERE/urlmon_c-$A.dll"
