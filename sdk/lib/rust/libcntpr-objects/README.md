# libcntpr-objects

libcntpr's last plain-C members as Rust, one standalone `#![no_std]` file per C file. Each is
compiled to its own object by `add_rust_object` (sdk/cmake/gcc.cmake: the spec2def stubs'
pinned per-arch `rustc --emit=obj`) and archived into libcntpr in place of the C
(sdk/lib/crt/libcntpr.cmake).

They are objects, not part of cnt-rust, because an archive pulls a member only when a link
needs one of its symbols. cnt-rust is one codegen unit, so `mbstrlen`'s `NlsLeadByteInfo`
or `vprintf`'s `vfprintf`/`_iob` would reach every link of it, the boot loaders included,
which have neither.

| Rust | Was |
|---|---|
| atol.rs | sdk/lib/crt/string/atol.c |
| exp2f.rs | sdk/lib/crt/math/exp2f.c |
| fltused.rs | sdk/lib/crt/misc/fltused.c |
| invoke_matherr.rs | sdk/lib/crt/math/_invoke_matherr.c |
| math_invalid.rs | sdk/lib/crt/math/__math_invalid.c (arm64) |
| mbstrlen.rs | sdk/lib/crt/mbstring/mbstrlen.c |
| nexttowardf.rs | sdk/lib/crt/math/nexttowardf.c (i386; cnt-rust has it on amd64/arm64) |
| sqrt_data.rs | sdk/lib/crt/math/sqrt_data.c (arm64) |
| vprintf.rs | sdk/lib/crt/printf/vprintf.c |
| winesup.rs | sdk/lib/crt/string/winesup.c (`_LIBCNT_` build) |

Each object defines and references the same symbols as the C object it replaces, on
i386, amd64 and arm64 (`llvm-nm`). winesup's `.data` has the C's layout.

Cargo cells that link `engine:c:libcntpr` (the 15 drivers) replay only cmake's C compile
lines, so their copy of libcntpr has none of these members: as for spec2def's
`_stubs.rs.obj`, an `engine:c:` replay never sees a custom-command object. Nothing those
cells or the boot loaders link references any of these symbols (all three arches link
without them, 2026-12-17), so no link changed; a future caller fails as an unresolved
symbol, except `atol`, which cnt-rust's cabi also defines.

`../libcntpr-objects-difftest` grades these objects against the C they replace on the host
(`./vibeos-cli difftest`): nexttowardf bit-exact, and crt/mem/memcmp (which lives in
`../memcmp-rust/op`, since cargo cells link it too) by result sign.
