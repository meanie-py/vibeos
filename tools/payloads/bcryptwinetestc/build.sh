#!/usr/bin/env bash
# tools/payloads/bcryptwinetestc/build.sh — the C half of bcrypt's before/after.
# Usage: tools/payloads/bcryptwinetestc/build.sh <arm64|amd64|i386>
#
# Builds bcrypt_c.dll (the pre-flip C, `python -m rustconv.c_oracle dll/win32/bcrypt`), which
# payload.yaml ships AS system32\bcrypt.dll: for this boot the C is the only bcrypt. That is
# winmmwinetestc's shape, not a same-length rename, because a renamed copy reaches only the
# test exe's OWN imports, and every other importer in the process (and every LoadLibrary by
# name) would still bind the shipping Rust.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
A="${1:?usage: build.sh <arch>}"
# Built here: the payload compiler runs before the main ninja pass.
(cd "$ROOT/build-$A" && bash ../tools/canon-run.sh ninja bcrypt_c) >&2 \
  || { echo "[bcryptwinetestc] ninja bcrypt_c failed; fix: ./vibeos-cli build --arch $A --winetests bcrypt" >&2; exit 1; }
cp "$ROOT/build-$A/dll/win32/bcrypt/bcrypt_c.dll" "$HERE/bcrypt_c-$A.dll"
