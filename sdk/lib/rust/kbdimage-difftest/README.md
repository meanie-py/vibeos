# kbdimage-difftest

The genuine kbdlayout.c layout loader (upstream 539b424a612; its C tree was retired in
8d3c33ee41e, so `build.rs` takes it from git at that pinned revision) against the shipping
`sdk/lib/rust/win32k-rust/src/kbdimage.rs`, compiled **unmodified** via `#[path]`. Both run in one
process on real keyboard layout DLLs:

```sh
./vibeos-cli difftest --only kbdimage-difftest,kbdimage32-difftest
```

`build.rs` links the inputs from `dll/keyboard/<layout>/<layout>.c` with the pinned llvm-mingw
clang and lld-link: kbdus, kbdfr, kbdgr, kbdal and kbdjpn, as amd64 and arm64 images for the
64-bit crate and as i386 images for `kbdimage32-difftest` (the same `build.rs` and
`tests/diff.rs`, built for `i686-unknown-linux-gnu`). Sections are merged into one `.data`, as
in the shipped DLLs. So no `build-<arch>` is involved. To grade other files, pass them:
`cargo test -p kbdimage-difftest --test diff -- path/to/kbdxx.dll`. A run in which neither side
accepts any image fails, because the sweep and retarget stages need an accepted root.

For each DLL:

1. **KbdBuildImage**, on the file and on `MUTANTS` (default 300) header/body bit-flip mutants:
   null-ness, cbImage, KBDIMAGE_INFO, image bytes. An arm64 file on an x86_64 host is rejected
   by both (machine type), which is graded too.
2. **KbdRebaseTables** at *every* pointer-aligned candidate root in `.data`, each on a fresh copy.
   Most are rejected, at every check in turn. Compared: verdict and the resulting buffer, with
   in-buffer pointers normalised to offsets (each side's buffer has its own address).
3. For each accepted root (a real layout has exactly one):
   - a **byte sweep**: every `.data` byte set to each of 12 boundary values;
   - a **pointer retarget**: every in-data pointer slot aimed at every pointer-aligned offset,
     which gives overlapping tables, names into non-string data, and tables inside each other;
   - `MUTANTS` random 1-4-bit-flip copies.
4. **KbdIsRangeInData**, scalar, around the file's own `.data` bounds.

`DIAG=1` prints the C format string of each Rust `ERR`; `ROOT=<hex>` rebases one root.

The `win32k_sys` stand-in (`shim-w32k`) is generated from the shipping island by its
`build.rs`: the items in `shim-items.txt` are copied verbatim, with transitive dependencies, and
only the LLP64 base widths are restated, because Linux's `c_ulong` is 64-bit. `shim-ntk` stands
in for pool (libc). The C side gets `csrc/host_kbd.h` (PE structs with size asserts) and this
tree's `ndk/kbd.h`.

## Sensitivity (2026-12-04)

Mutants of kbdimage.rs, run on kbdal, kbdus, kbdjpn and kbdfr:

| Mutant | Result |
|---|---|
| ModNumber `>= 10` -> `> 10` | caught (sweep) |
| WCH_DEAD-without-pDeadKey check dropped | caught (kbdal; the sweep on the others) |
| VK_TO_WCHARS stride `* sizeof(WCHAR)` dropped | caught |
| KbdCheckWideString cap 128 -> 129 | caught (retarget) |
| KbdIsRangeInData `cb <= cbData` -> `<= cbData + 1` | caught (candidate overflow panic) |
| slot-overlap guard never fires | **not observable**: see below |

A twice-rebased slot holds a buffer address, which lies outside
`[ImageBase + offData, + cbData)`. So without the guard, the next check rejects with the same
verdict and the same bytes. The guard matters only when the file's ImageBase is aimed at the
live buffer, which a host run cannot arrange identically for both sides.

Re-measured as a crate (2026-12-04): the `>= 10` mutant fails `vibeos-cli difftest` with
DIFFTEST_DIVERGENCE.

## Findings

- `kbdal.dll` was rejected by both, on every arch: upstream's kbdal.c put `WCH_DEAD` in the
  AltGr column with no dead-key table. kbdal.c now has one (roadmap, FIXED 2026-12-04), and the
  fixtures include kbdal so the accepted path is graded.
