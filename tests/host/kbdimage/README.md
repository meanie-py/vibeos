# kbdimage differential harness

The genuine kbdlayout.c loader (upstream 539b424a612; the C tree was retired in 8d3c33ee41e, so
`run.sh` takes it from git at that pinned revision) against the shipping
`sdk/lib/rust/win32k-rust/src/kbdimage.rs`, which is compiled **unmodified** via `#[path]`. Both
run in one process on real keyboard layout DLLs:

```sh
bash tests/host/kbdimage/run.sh 64 build-amd64/dll/keyboard/kbd*.dll   # also arm64 layouts
bash tests/host/kbdimage/run.sh 32 build-i386/dll/keyboard/kbd*.dll    # i686 host
bash tests/host/kbdimage/run.sh 64 my-mutant.rs build-amd64/dll/keyboard/kbdus.dll
```

Exit status 0 means every comparison agreed. For each DLL:

1. **KbdBuildImage**, on the file and on `MUTANTS` header/body bit-flip mutants: null-ness,
   cbImage, KBDIMAGE_INFO, image bytes. An arm64 file on an x86_64 host is rejected by both
   (machine type), which is graded too.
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

The `win32k_sys` shim is generated from the shipping island (`mkshim.py`, `shim-items.txt`):
the kbd and PE items are copied verbatim, with transitive dependencies, and only the LLP64 base
widths are restated, because Linux's `c_ulong` is 64-bit. `ntk.rs` stands in for pool (libc).
The C side gets `host_kbd.h` (PE structs with size asserts) and this tree's `ndk/kbd.h`.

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

## Findings

- `kbdal.dll` is rejected by both, on every arch. It is upstream's data, not the loader:
  kbdal.c puts `WCH_DEAD` in the AltGr column and has no dead-key table (`pDeadKey` NULL).
  Tracked in the roadmap's bug registry.

Owed: make this a `*-difftest` workspace crate so `./vibeos-cli difftest` runs it. That needs
shim sub-crates, because kbdimage.rs's `use win32k_sys::...` resolves only against an extern
crate, and an i686 target declaration for the 32-bit half.
