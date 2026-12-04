#!/bin/bash
# kbdimage differential harness: genuine kbdlayout.c (upstream 539b424a612) vs the shipping
# sdk/lib/rust/win32k-rust/src/kbdimage.rs, on real layout DLLs. See README.md.
#   run.sh <64|32> [kbdimage.rs] <dll>...      (64: amd64/arm64 layouts, 32: i386 layouts)
# Env: MUTANTS=<n> random mutants per stage (default 300), DIAG=1 prints ERR(), ROOT=<hex> one root.
set -e
H="$(cd "$(dirname "$0")" && pwd)"; REPO="$(cd "$H/../../.." && pwd)"; M=$1; shift
if [[ "${1:-}" == *.rs ]]; then RS=$(readlink -f "$1"); shift; else RS="$REPO/sdk/lib/rust/win32k-rust/src/kbdimage.rs"; fi
T=$([ "$M" = 64 ] && echo x86_64-unknown-linux-gnu || echo i686-unknown-linux-gnu)
O="${KBDIMAGE_OUT:-${TMPDIR:-/tmp}/kbdimage-difftest-$M}"; mkdir -p "$O"
# The genuine C: kbdlayout.c's loader, lines 239-1111, without KbdLoadImage (it needs a file handle).
# The C tree was retired (8d3c33ee41e), so it comes from the upstream merge parent, pinned.
C_REV=539b424a612; C_PATH=win32ss/user/ntuser/kbdlayout.c
git -C "$REPO" show "$C_REV:$C_PATH" > "$O/kbdlayout.c"
grep -q '^KbdBuildImage($' "$O/kbdlayout.c" && grep -q '^KbdRebaseTables($' "$O/kbdlayout.c" \
  || { echo "kbdimage-difftest: $C_REV:$C_PATH no longer has the loader at the pinned lines" >&2; exit 2; }
cp "$REPO/sdk/include/ndk/kbd.h" "$H/host_kbd.h" "$O/"
python3 - "$O/kbdlayout.c" "$O/kbdref.c" <<'PY'
import sys
L = open(sys.argv[1]).read().split('\n')
def at(s):
    i = [n for n, l in enumerate(L) if l.startswith(s)]
    assert len(i) == 1, (s, i); return i[0]
a, b = at('#define KBDIMG_TAG'), at('/* Loads the image of keyboard layout file.')
c, d = at('KbdUnloadImage(') - 2, at('/* Loads keyboard layout DLL and gets address to KbdTables */')
body = L[a:b] + L[c:d]
open(sys.argv[2], 'w').write('#include "host_kbd.h"\n#ifndef NULL\n#define NULL ((void*)0)\n#endif\n' + '\n'.join(body) + r'''
/* Harness entry points (not in kbdlayout.c). */
BOOL c_range(const KBDIMAGE_INFO *info, ULONG_PTR off, SIZE_T cb) { return KbdIsRangeInData(info, off, cb); }
PVOID c_build(PVOID raw, SIZE_T cb, PULONG pcb, KBDIMAGE_INFO *info) { return KbdBuildImage(raw, cb, pcb, info); }
BOOL c_rebase(PBYTE img, const KBDIMAGE_INFO *info, ULONG offTbl, ULONG offNls)
{
    return KbdRebaseTables(img, info, (PKBDTABLES)(img + offTbl), offNls ? (PKBDNLSTABLES)(img + offNls) : NULL);
}
''')
PY
D=$([ "$M" = 64 ] && echo _M_AMD64 || echo _M_IX86)
clang -m$M -D$D -O1 -g -fno-builtin -Werror -Wall -Wno-unused-function -Wno-multichar -I"$O" -c "$O/kbdref.c" -o "$O/kbdref.o"
# win32k_sys shim: the kbd/PE items copied verbatim from the shipping island; only LLP64 base widths restated.
ISL="$REPO/sdk/lib/rust/win32k-sys/src/bindgen_$([ "$M" = 64 ] && echo amd64 || echo i386).rs"
python3 "$H/mkshim.py" "$ISL" "$M" "$(cat "$H/shim-items.txt")" > "$O/w32.rs"
sed "s#KBDIMAGE_RS#$RS#" "$H/main.rs" > "$O/main.rs"
R="rustc --edition 2021 --target $T -O"
$R --crate-type rlib --crate-name win32k_sys "$O/w32.rs" -o "$O/libwin32k_sys.rlib"
$R --crate-type rlib --crate-name ntkrnl_sys "$H/ntk.rs" -o "$O/libntkrnl_sys.rlib"
$R -g -C debug-assertions=on -C overflow-checks=on "$O/main.rs" -L "$O" \
  --extern win32k_sys="$O/libwin32k_sys.rlib" --extern ntkrnl_sys="$O/libntkrnl_sys.rlib" \
  -C link-arg="$O/kbdref.o" -o "$O/kbdharness" 2> "$O/rustc.err" || { grep -E '^error' -A8 "$O/rustc.err" | head -60; exit 2; }
exec "$O/kbdharness" "$@"
