# Replacing the vendored C: crates where they fit, translation where they don't

**Status: P1 started, 2026-12-25:** zlib is zlib-rs in every module we ship (§4 item 1). The crate probe
(§8a) is done; the test of std (§8b) passes on our amd64 and arm64; the rest is scoping. The user has answered Q6 and Q7 (§10); the
other questions are open. Owner: rustconv-speedrun. **Next:** the rest of P0 in §8, then a design for the
image codecs. Roadmap Phase 1, item 2
([`../product/vibeos-roadmap.md`](../product/vibeos-roadmap.md), "Phase 1 — after the remainder").
Nothing had been built, translated or bought when §§1–5 were measured. Every number says whether it was
measured or inferred, and how.

**Summary.** `vendor.yaml` holds 38 trees with **1,548,659** lines of `.c`/`.cpp` on disk.
About **1.18M** of them are compiled into the build. The rest is FEX (built out-of-band), host
tools, test oracles and dead imports. The crate route really works for four libraries: zlib,
the three image codecs and mbedTLS (247K built lines between them, 21% of the built
total), and zlib is already proven in the tree. FreeType can go only partway. The roadmap is
wrong about libxml2/libxslt: no Rust XML stack covers what msxml3 uses, so that is a 197K-line
translation, not a crate swap. Three of the four trees the roadmap marks "translate" (ACPICA,
vkd3d, symcrypt) are `translate: keep` in the registry, each with a written reason, so the
owner has to settle that first.

Related docs, linked here rather than repeated: the relocation that put every tree under
`vendor/` ([`vendor-relocation-plan.md`](archive/vendor-relocation-plan.md)), registry semantics
(`tools/vendored.py` docstring, `Tree.translate`), the adns retirement, which is the only
tree replaced so far ([`active-lanes/dns-resolver-plan.md`](archive/dns-resolver-plan.md)),
an earlier crate survey ([`archive/translation-banking-roadmap.md`](archive/translation-banking-roadmap.md),
"Need | Crate" table), the FreeType 2.14 bump ([`archive/freetype-2.14-plan.md`](archive/freetype-2.14-plan.md)),
the guest-`std` question ([`rdp-server-design.md`](rdp-server-design.md) §rustls), one Rust graph
per binary ([`one-rust-graph-plan.md`](one-rust-graph-plan.md)) and the difftest contract
([`../../tools/rustconv/data/difftest/README.md`](../../tools/rustconv/data/difftest/README.md)).

---

## 1. How the numbers were taken

All measured at `a8c07cc12c5` (origin/master, 2026-12-12) in this worktree, using a read-only script.

- **On disk:** line count of every `.c/.cpp/.cc/.cxx` under the tree path.
- **Built:** files in `build-<arch>/compile_commands.json` (configured 2026-12-11/12), plus
  every `"vendor/…\.c"` literal in `sdk/lib/rust/*-cargo/build.rs`, plus transitive
  `#include "x.c"`. Two of these inputs matter for the totals. **The compile DB alone misses 27K
  lines**, because rdesktop (mstsc-cargo) and treelist (reactos-cargo) are compiled by cargo
  cells' own `build.rs` and never reach CMake. **FreeType is a unity build**: 11,673 lines are
  compiled directly and 142,598 with the `.c` includes. That second figure is an upper bound,
  because a module can be `#ifdef`'d off inside its unity TU.
- **Consumers:** `add_subdirectory`/`target_link_libraries` in CMake, plus the
  `engine:c:<lib>` / `import:<lib>` link tokens in cargo-cell `build.rs`.
- **ABI used:** distinct identifiers that our consumers call (C and Rust sources) **and** that
  appear in the tree's public headers. Macros count too, so this is approximate.
- **DLL export counts** came from `llvm-objdump -p` on a sibling worktree's build
  (`vibeos-unsafe/build-amd64`, `d48b3f47eea`, built 2026-12-12), because this worktree is
  configured but not built. That sibling is a different commit, so these counts are evidence for
  this doc and not a gate input (AGENTS.md, fleet isolation rule 8).

Totals, amd64: **1,177,552 built** with the include closure and **1,045,141** without it. i386
and arm64 come out 8,900 lower: libm_sse2 is amd64-only. The generated ledger in
`rust-port-status.md` reports **980,437** live vendored lines (1,002 TUs). It counts
differently (no closure, no cargo-`build.rs` C), so quote it as its own figure and don't
reconcile the two by hand.

## 2. Inventory

"Route" is this doc's proposal. "Reg." is the tree's current `translate:` verdict. Built
figures are amd64 and include the closure.

| Tree | Disk | Built | Consumers (binary) | ABI used | Reg. | Route |
|---|---:|---:|---|---:|---|---|
| wdf | 174,952 | 139,989 | wdf01000.sys (kernel; C++ 230/231 files). KMDF drivers: cdrom, usbhub3, ucx01000 + 3rd-party | DDI table | planned | translate, last |
| libxml2 | 159,763 | 159,763 | msxml3 (static), libxslt | 189 + 317 field accesses | keep | translate |
| freetype | 143,433 | 142,598 | ftfd (kernel font driver), dwrite | 59 | keep | crate (sfnt) + translate (rest) |
| mbedtls | 130,090 | 130,090 | mbedtls.dll → schannel only (see §5) | 34 of 133 exports | keep | crate: rustls |
| vkd3d | 121,765 | 121,765 | d3dwine (wined3d), d3d10/11/12, d3dcompiler | 34 | keep | defer to GPU phase |
| acpica | 89,420 | 82,596 | acpi.sys (kernel) | 186 (+45 `AcpiOs*` we implement) | keep | keep or translate (Q1) |
| symcrypt | 65,408 | 65,408 | bcrypt, ncrypt, rsaenh (static) | 124 | keep | split (Q2) |
| glu | 47,386 | 47,386 | glu32 (73/90 files C++) | — | planned | translate, low |
| libtiff | 47,848 | 38,703 | libtiff.dll → windowscodecs | 14 | keep | crate |
| mesa | 45,263 | 45,263 | opengl32 (GL 1.1 SW rasterizer, frozen) | — | planned | translate, low |
| libxslt | 34,790 | 34,790 | libxslt.dll → msxml3 only | 13 of 242 exports | keep | translate (with libxml2) |
| libjpeg | 46,059 | 33,205 | libjpeg.dll → windowscodecs, libtiff | 13 (160 exported) | keep | crate |
| libpng | 31,655 | 30,614 | libpng.dll → windowscodecs, user32 (delay-load) | 51 (256 exported) | keep | crate |
| libmpg123 | 20,083 | 18,013 | l3codeca.acm | 11 | keep | crate or translate |
| zlib | 14,622 | 14,622 | libpng, libtiff, libxml2/xslt, msxml3, rapps, zipfldr, vfdlib (rosapps) | 62 incl. minizip | keep | crate: zlib-rs (in tree) |
| rdesktop | 13,765 | 13,765 | mstsc (cargo `build.rs`) | — | planned | translate |
| treelist | 13,733 | 13,733 | reactos.exe GUI setup (cargo `build.rs`) | — | planned | translate |
| ac97 | 11,295 | 11,295 | ac97 driver (C++) | — | planned | translate |
| libm_sse2 | 10,072 | 8,900 (amd64) | **none shipped** (oracle for cnt-difftest) | — | planned | leave |
| netkvm | 7,814 | 7,814 | virtio-net miniport | — | planned | translate or `virtio-drivers` |
| cmidriver | 5,247 | 5,247 | cmipci/cmicpl/cmicontrol (C++) | — | planned | translate |
| dosfstools | 3,952 | 3,952 | vfatlib chkdsk path | — | keep | translate |
| virtio | 2,509 | 2,509 | netkvm | — | planned | with netkvm |
| libsamplerate | 2,371 | 2,371 | kmixer (kernel), wdmaud.drv, audio_test | — | planned | translate |
| libwin-iconv | 2,361 | 2,075 | libxml2, libxslt, msxml3 | — | planned | dies with libxml2 |
| dxtn | 1,086 | 1,086 | dxtn.dll (4 exports) | 4 | planned | translate |
| fex | 207,283 | 0 in CMake | `libwow64fex.dll`, `tools/fex/build-fex.sh` | — | keep | **stays** (roadmap) |
| tsclient | 44,950 | 0 | not built | — | keep | — |
| schilytools, chmc, lzx_compress | 31,076 | 0 | host tools, never ship | — | keep | — |
| ms-compiler-tests, adns, musl-math/ref | 18,608 | 0 | test oracles (adns `retired`) | — | — | — |
| unicode-ucd, edk2, libdxg, opengl-headers | 0 | 0 | data / headers only | — | keep | — |

The last three rows group ten small entries, so the table covers all 38 trees. vkd3d's 121,765
built lines split into 91,618 for vkd3d-shader and 25,833 for the D3D12 runtime (measured).

## 3. The rule that decides crate vs translate vs keep

`keep` in `vendor.yaml` almost always gives the same reason: *tracking upstream beats
owning a fork* (ACPICA, WDF, vkd3d, the codecs). That reason cuts a specific way:

- **A crate swap keeps the property.** We trade one upstream (libpng) for another (`png`), and
  bumps stay a version change. The tree goes to `translate: retired` and the C stays as a
  difftest oracle, as adns did.
- **A translation destroys it.** The result is a Rust fork that can never take an upstream
  release again. For ACPICA (the reference AML interpreter every OS vendors) and WDF (whose
  whole value is staying the same framework Windows ships), that fork *is* the cost the
  registry already argued against.

So, in priority order: (1) a mature crate exists, can be built `no_std`, and covers the surface
our consumers actually use → **swap**. (2) None exists, and the tree is effectively frozen
(Mesa 2.6, glu, ac97, dosfstools, treelist, rdesktop) → **translate**, because there is no
upstream left to lose. (3) None exists and upstream is live and valuable (ACPICA, WDF, vkd3d,
libxml2) → translate only after the owner has decided to give up upstream tracking for it
(open questions Q1, Q3, Q4).

## 4. Ranked by value / effort

Value counts three things: built lines removed, whether the code parses untrusted input (the
security weight), and whether it sits on the boot path or in the kernel. Effort is consumer
rework plus crate maturity plus `no_std` friction.

1. **zlib → zlib-rs. DONE 2026-12-25** (libz-rs-sys 0.6.10). zipfldr, rapps and both setup programs
   carry the crate in their body; libpng.dll and libtiff.dll, which are still C, link `zlib-rust`,
   the crate as a static library. libxml2 no longer builds its `.xml.gz` support, its only use
   of zlib. `zlib-difftest` grades the crate against vendor/zlib: each reads what the other wrote,
   and both answer alike on good, cut-off and damaged streams. Three things differ from the C:
   level 1 packs up to 37% larger (the fixed codes, for speed; nothing of ours asks for level 1),
   and `c-allocator` needs a global allocator although it never uses it, because the crate then
   links `alloc`; and inflate stores its own count of the whole stream in `total_out`, so a caller
   that sets it to 0 between calls reads wrong lengths. Setup's cabinet code did, and only the full
   install showed it; it now counts from `avail_in`/`avail_out`. As planned before the swap: *Effort: tiny.* Already shipping: `cabinet-rust` has used `libz-rs-sys`
   0.6.3 since 2026-06-13 (`default-features = false, features = ["export-symbols"]`,
   `sdk/lib/rust/cabinet-rust/Cargo.toml`), and it is in `tools/rust-crates.yaml` with
   `ships: true`. `export-symbols` emits the plain C names, so the remaining C consumers
   (libpng, libtiff, libxml2, minizip) link against it unchanged. It needs no global
   allocator as long as callers set `zalloc`/`zfree`, which our consumers do (inferred for the
   C ones, verified for cabinet). minizip (4,919 lines, Info-ZIP licence) stays C for now, or
   gets translated with rapps/zipfldr. A `zip` crate needs `std`.
2. **Small frozen trees, translated.** dxtn (1K), libsamplerate (2.4K, *kernel*: kmixer),
   dosfstools (4K), virtio + netkvm (10K; or the `virtio-drivers` crate, see the banking
   roadmap's table), treelist and rdesktop (27K). At the measured Haiku rate in
   `rust-port-status.md` ($0.03–0.05 per 1K plain-C lines) this is cents to low dollars.
   ac97/cmidriver are C++, which uses the C++ cluster path (zipfldr precedent), not the plain-C one.
3. **Image codecs → `png` / `zune-png`, `zune-jpeg` + `jpeg-encoder`, `tiff`.** *Effort:
   medium.* 102K built lines of untrusted-input parsers, and libpng is on user32's icon path
   (delay-import, measured). Do the swap at Wine's seam, `struct decoder_funcs` /
   `encoder_funcs` in `dll/win32/windowscodecs/wincodecs_private.h`, not at the libpng ABI.
   That retires the setjmp guards as well: they exist only because libpng/libjpeg report
   errors with `longjmp` (since 2026-12-20 they are Rust, `global_asm!` in
   `windowscodecs-rust/src/windowscodecs/setjmp_guard.rs`; `rust_setjmp_shim.c` is gone). user32's PNG-icon decode gets
   the same Rust decoder. The three DLLs are not Windows DLLs and only our code imports them, so
   they go once nothing imports them (Q6).
4. **mbedTLS → rustls, inside schannel.** *Effort: medium-high.* This removes 130K lines, the
   second-largest built tree. The surface is small: 34 functions, all of them called from one
   756-line C file, `dll/win32/schannel/schannel_mbedtls.c`. rustls's unbuffered connection
   API is a natural fit for SSPI's token-in/token-out model, and `schannel-tls-difftest`
   already drives a real TLS 1.2 handshake on the host as the oracle. The blockers are listed
   under risks (provider, legacy protocols, `no_std`).
5. **FreeType → skrifa for sfnt, plus a rasterizer, plus translation for the rest.** *Effort:
   high.* The value is also high: font parsing currently runs in kernel mode (ftfd). But
   skrifa covers TrueType/CFF/CFF2 outlines and hinting only. `ftmodule.h` also enables
   winfnt, Type 1, CID, PFR, Type 42, PCF and BDF, and win32k-rust calls
   `FT_Get_WinFNT_Header` and `FT_Get_PS_Font_Info` (measured), so `.FON` and Type 1 are live
   API. skrifa also has no rasterizer, and `FT_Outline_Get_Bitmap`/`FT_Glyph_To_Bitmap` are
   used, so a rasterizer is needed too. Then there is our own patch API,
   `FT_Bitmap_Convert_ReactOS_Hack`. Realistic shape: skrifa for sfnt, plus a small Rust
   winfnt parser, plus a `no_std` rasterizer, plus a decision on the minor formats (Q5).
6. **libmpg123 → symphonia's MP3 decoder, or translate.** 18K lines, one consumer, 11
   functions. symphonia is MPL-2.0 and `std`-based (to verify). Translation is cheap and may
   well be simpler.
7. **libxml2 + libxslt + libwin-iconv: translate.** *Effort: largest.* 197K lines. The roadmap
   says "a Rust XML stack", but msxml3 uses libxml2 as a **data model**, not as a parser:
   msxml3-rust has 317 direct field accesses on `xmlNode`/`xmlDoc` structs, and the C/Rust
   consumers call 189 libxml2 functions (DOM mutation, XPath, schemas, the HTML serializer).
   No crate offers a mutable DOM with XPath 1.0, XSD and XSLT 1.0 (quick-xml and roxmltree
   are parsers or read-only trees; there is no mature Rust XSLT). The real options are
   rustconv translation of 160K+35K lines of plain C, or rewriting msxml3's backend on a
   Rust DOM, which is a project, not a swap. Either way, collapse `libxslt.dll` into msxml3
   first: msxml3 is its only importer, and of 242 exports it calls 13.
8. **symcrypt:** see Q2. RustCrypto covers the hash/MAC/symmetric half; RSA and ECC are where
   constant-time and audit maturity matter.
9. **ACPICA, vkd3d, WDF, Mesa, glu:** last. ACPICA and WDF are kernel-side and
   upstream-valuable (§3). vkd3d's 25.8K-line D3D12 runtime cannot run today because the tree
   has no `vulkan-1.dll` (measured: none under `dll/`). Its 91.6K-line shader compiler is live
   through wined3d and d3dcompiler, so it belongs with Phase 1 item 5 (GPU). Mesa is
   deliberately frozen GL 1.1 and translating it buys only the line count.

## 5. Findings that change the roadmap's framing

- **mbedTLS has one consumer, not two.** `vendor.yaml` says "TLS/crypto for schannel and
  bcrypt", and bcrypt's CMake and cargo cell do link `libmbedtls`. But no bcrypt source
  (C or Rust) names an `mbedtls_` symbol, and the built bcrypt.dll imports nothing from
  mbedtls.dll (sibling build, measured). Dropping `import:mbedtls` from `bcrypt-cargo` is a free
  cleanup worth doing now.
- **Vendored DLLs over-export through `dllexport`.** Measured in the built binaries: libpng.dll
  exports 256 symbols where its `.spec` lists 53, libjpeg.dll 160 where the spec lists 14, and
  libxslt.dll 242. None of these DLLs exist on Windows, and our code uses 51, 13 and 13 of
  their exports. Unless third-party software loads them (Q6), the export surface is not an ABI
  obligation.
- **The roadmap's "translate" list conflicts with the registry** for ACPICA, vkd3d and
  symcrypt (all `keep`, each with a reason). WDF is the only one of the four marked `planned`.
- **FreeType is not the largest tree.** The registry reason says "~208K lines and the single
  largest vendored tree". Measured by `.c`, FEX (207K), WDF (175K) and libxml2 (160K) are all
  larger than FreeType's 143K. The 208K figure probably includes headers (inferred).

## 6. How a replacement lands

The cargo-cell machinery already gives us the seam. Nearly every vendored consumer is a cargo
cell whose `build.rs` names its C inputs as `engine:c:<lib>` tokens (zlib, libxml2, symcrypt,
freetype, acpica, vkd3d, mesa, libmpg123, libsamplerate, virtio, minizip, iconv-static). The
vendored DLLs themselves (`mbedtls-cargo`, `libpng-cargo`, `libxslt-cargo`, …) are cells that
compile the C as `*_shims` OBJECT libraries.

- **Crate swap:** add the crate as a dependency of the consumer's **body crate**, and delete the
  `engine:c:<lib>` token. Don't link it as a second staticlib: that brings back a duplicate
  Rust graph in the binary, which `one-rust-graph-plan.md` exists to remove. Where C
  consumers remain (libpng → zlib), use the crate's C-ABI export (`libz-rs-sys`
  `export-symbols`), as cabinet does. Then run `tools/codegen vendored --write-crates` and
  `--notices`.
  Read every caller for fields of the library's own structs that it *writes* or resets, not just
  the calls it makes: a C library may tolerate that where the crate does not (zlib's `total_out`,
  §4 item 1). Run the full install as well when setup uses the library.
- **Translation:** follow AGENTS.md "Translating a plain-C module" step by step, and promote
  the tree from `trees:` to `ours:` *when work starts* (the registry's own rule). It then
  enters the translation denominator honestly.
- **Retire:** set `translate: retired` with a `translate_note`, keep the C only as an oracle
  that nothing builds, and leave deletion as a separate owner decision (adns precedent).

### Exit criteria, per tree (all four are required)

1. **Contract on the host.** A `difftest-contract` or `*-difftest` harness grades the
   replacement against the genuine vendored C, with mutants. For codecs, decoded pixels must
   be bit-exact on a corpus. The exception is JPEG, where IDCT rounding legitimately differs,
   so the tolerance has to be written into the contract, not loosened afterwards. For zlib the
   check is round-trip plus cross-decode both ways. For TLS it is `schannel-tls-difftest`
   green against both backends. For fonts, glyph bitmaps are compared per size against
   FreeType.
2. **In the guest, against its own C.** A modrun suite or winetest pair through
   `python -m rustconv.c_oracle`. Suites that already exist: `zipfldr.yaml`, `dwrite.yaml`,
   `xmllite.yaml`, `crypt32.yaml`, plus the payloads `windowscodecswinetest[c]`,
   `msxml3winetest[c]`, `bcryptwinetest[c]`, `rsaenhwinetest[c]`, `fontgrade`. A
   windowscodecs modrun suite and a schannel one do not exist yet; write them **before** the
   swap, so they first pass on the C.
3. **Smoke ×3 arches** through the integrator's gate (FreeType, libpng-in-user32 and ACPICA are
   on the boot path).
4. **Registry closed out.** The tree is `retired` or in `ours:`, `vibeos-cli check` passes
   (`vendored_registry`, the crates-lockfile freshness check, notices), and the consumer's
   `engine:c:` token is gone on every arch.

## 7. Counting it

Today vendored C is excluded from every denominator (`port_audit.rs::classify` returns
`EXCLUDED` for anything `is_vendored`). Keep that, and add two things:

- **A "vendored C linked" row**, defined as built lines (this doc's method: compile DB +
  cargo `build.rs` + `.c`-include closure) still compiled into some shipped binary.
  Phase 1.2 burns that number down from ~1.18M. A crate swap lowers it **without** raising
  translation %, because nobody translated anything. Crediting a crate swap as translation
  would make the progress figure count work that was never done.
- **Promotion to `ours:` stays the only way vendored lines enter translation %.** Expect the
  core percentage to dip when libxml2 (160K) is promoted, then climb as it is translated.
  That is the honest shape of the work.
- A dashboard headline worth adding: **"C lines in shipped binaries, any provenance"**, equal to
  core live C plus vendored C linked. That is the number Phase 1.2 actually moves, and it
  stays meaningful after translation % saturates. Count crates.io code separately, from
  `tools/rust-crates.yaml` (`ships: true`), since that is now the third-party surface we ship.

## 8. Phases

- **P0, groundwork, $0.** (a) Done, §8a. A `no_std` probe: `cargo check` each candidate crate with
  `default-features = false` on all three targets (`x86_64-pc-windows-gnu`,
  `i686-pc-windows-gnu`, `aarch64-pc-windows-gnullvm`), toolchain pinned at 1.92. That
  replaces the crate claims in §4, which come from memory and were not checked for this doc.
  (b) A **user-mode `GlobalAlloc`** crate over the process heap. No guest DLL has one today:
  only `mi-rust` and `netstack-rust` (kernel) define a `#[global_allocator]`, and zlib-rs
  avoided needing one. png, zune-*, rustls and skrifa all need `alloc`. *Done 2026-12-25:*
  `process-heap-rust`, with its out-of-memory paths tested on the host. (c) The missing modrun
  suites (windowscodecs, schannel). (d) Drop bcrypt's dead mbedtls import. (e) Add the §7
  ledger row. *Exit:* a probe table committed, the allocator crate landed with a
  mutant-tested OOM path, and both suites green on the C.
- **P1, zlib + small frozen trees.** zlib-rs everywhere zlib is linked. Translate dxtn,
  libsamplerate, dosfstools, treelist, rdesktop and virtio/netkvm. *Exit:* §6 criteria per
  tree; vendored-linked down by about 55K (zlib minus minizip is 9.7K, plus 45.2K of small trees;
  measured sizes).
- **P2, image codecs.** Swap at the WIC decoder/encoder seam, then user32's icon path.
  Retire the setjmp guards (`setjmp_guard.rs`) and the three DLLs. *Exit:* §6, plus
  `windowscodecswinetest` with no new failures against the C pair. About −102K.
- **P3, TLS.** schannel on rustls behind the same 34-call seam. Keep mbedtls.dll selectable
  until the gate has been green for a week (a build flag, not a silent fallback, per
  AGENTS.md). *Exit:* §6, plus a guest HTTPS fetch (winhttp/wininet) to a TLS 1.2 and a
  TLS 1.3 server. −130K. **Open:** the crypto provider. The user chose RustCrypto (`rustls-rustcrypto`) on 2026-12-31, but only for the remote
  desktop server ([`rdp-server-design.md`](rdp-server-design.md)). For schannel it stays open until a test makes real handshakes with it.
- **P4, fonts.** Start with dwrite (user mode), then ftfd (kernel). *Exit:* §6, plus fontgrade
  before/after on all arches, plus a fuzz target (pairs with Phase 1 item 6).
- **P5, translate the XML stack** (only after Q4 is answered). Collapse libxslt into msxml3
  first. *Exit:* §6, plus `msxml3winetest` parity.
- **P6, decisions-gated:** symcrypt (Q2), ACPICA (Q1), vkd3d (with GPU, item 5), WDF (Q3),
  Mesa/glu.

## 8a. The crate probe (2026-12-25)

`cargo check` of a one-line `no_std` crate for each candidate, default features off, on
`x86_64-pc-windows-gnu`, `i686-pc-windows-gnu` and `aarch64-pc-windows-gnullvm`, with 1.92.0 and
1.100.1: the same result on all of them, except rmp3, which builds for i386 only. These targets
have std, so a crate that uses it by accident builds; the probe's sysroot therefore held only
core, alloc and compiler_builtins. "yes" means that it compiles, not that it is right or fast.

| Crate | Version | Features | Builds without std | Dependencies |
|---|---|---|---|---:|
| zlib-rs | 0.6.10 | rust-allocator | yes | 0 |
| libz-rs-sys | 0.6.10 | export-symbols | yes | 1 |
| png | 0.18.1 | — | no: needs std | 9 |
| zune-png | 0.5.4 | — | yes | 4 |
| zune-jpeg | 0.5.19 | — | yes | 1 |
| jpeg-encoder | 0.7.1 | — | yes | 0 |
| jpeg-decoder | 0.3.2 | — | no: needs std | 0 |
| tiff | 0.11.3 | deflate, fax, jpeg, lzw | no: needs std | 19 |
| tiff | 0.11.3 | — | no: needs std | 10 |
| weezl | 0.2.1 | alloc | yes | 0 |
| fax | 0.3.0 | — | no: needs std | 0 |
| rustls | 0.23.49 | tls12, custom-provider | yes | 6 |
| rustls | 0.23.49 | — | yes | 6 |
| rustls-webpki | 0.103.17 | alloc | yes | 3 |
| skrifa | 0.50.0 | libm, type1 | yes | 18 |
| skrifa | 0.50.0 | libm, type1, autohint_shaping | yes | 18 |
| zeno | 0.3.3 | libm, eval | yes | 1 |
| ab_glyph_rasterizer | 0.1.10 | libm | yes | 1 |
| symphonia-bundle-mp3 | 0.6.1 | mp3 | no: needs std | 9 |
| nanomp3 | 0.2.0 | — | yes | 1 |
| rmp3 | 0.3.1 | — | no: its build script compiles C | 4 |
| minimp3 | 0.6.1 | — | no: its build script compiles C | 16 |
| acpi | 6.1.1 | alloc, aml | no: needs nightly features | 8 |
| virtio-drivers | 0.14.0 | alloc | yes | 13 |
| sha2 | 0.11.3 | — | yes | 8 |
| aes | 0.9.4 | — | yes | 8 |
| rsa | 0.10.0 | encoding | yes | 27 |
| p256 | 0.14.0 | ecdsa, ecdh | yes | 33 |
| roxmltree | 0.21.3 | — | yes | 1 |
| quick-xml | 0.43.0 | — | no: needs std | 1 |
| xot | 0.31.2 | — | no: needs std | 40 |

Since Q7 was answered, "needs std" is a cost, not a reason to rule a crate out, in user mode. A
kernel consumer (ftfd, kmixer, acpi, netkvm) still can't use one.

## 8b. Rust's std in the guest (2026-12-25)

`tools/payloads/ruststd` is one program with a check for each part of std: threads, locks,
thread-locals, unwinding, files, processes, TCP and UDP, name lookup, time, environment,
random. Windows 11 passes all of it, built with 1.100.1 (amd64, and i386 with the target below).
**Our amd64 and arm64 pass all of it too** (2026-12-27, runs `20261227-195747-utMubq` and
`20261227-195009-Ij5gTo`). That took four fixes: unwinding on arm64 (`rtl-except`), pipes opened
without a name (npfs), `localhost` and lookups without the DNS Client service (dnsapi), and in the
test itself the 2 s to which FAT rounds a file's time. The 32-bit program hasn't run there yet.

- std 1.92 and 1.100 import about 100 functions from kernel32, ntdll, ws2_32 and bcryptprimitives.
  Our DLLs export all of them on every arch. The three wait functions come from
  `api-ms-win-core-synch-l1-2-0`, which the loader maps. `GetTempPath2W` is missing; std looks it
  up at run time and falls back to `GetTempPathW`.
- An executable with everything above is 0.8 MB. What std adds to a DLL is not measured yet.
- **i386 needs another target.** `i686-pc-windows-gnu`'s std expects GCC's unwinder. Linked with
  llvm-mingw's it runs, but every panic aborts ("failed to initiate panic, error 5").
  `i686-pc-windows-gnullvm`, the target that matches our toolchain, passes.
- 1.92's `-gnullvm` std imports `libunwind.dll` unless built with `-C target-feature=+crt-static`.

## 9. Risks

- **Allocation failure in kernel mode.** Rust `alloc` turns OOM into `handle_alloc_error`, a
  bugcheck in the kernel, where FreeType/ACPICA/WDF/libsamplerate return NULL and carry on.
  For kernel consumers, prefer crates that are zero-copy or take a caller buffer (skrifa
  mostly is), use `try_reserve`, and test the OOM path. The same goes for **panics on
  untrusted input** (fonts, images, TLS records). In a DLL these go to the panic runtime; in
  ftfd they bugcheck. Fuzz before the kernel swap, not after.
- **TLS compatibility.** rustls does not do TLS 1.0/1.1, CBC suites or static-RSA key
  exchange (from memory; verify in P0). schannel's callers can ask for them, so legacy
  servers would stop working. rustls also needs a crypto provider. `ring` and `aws-lc-rs`
  both bring in C/asm, which partly defeats the point. RustCrypto-based providers are less
  mature (the remote desktop server uses one, on the home network only; see P3). A provider built on our own bcrypt is possible, but it routes back into SymCrypt.
  rustls builds without std (§8a).
- **Crypto and FIPS.** SymCrypt is Microsoft's FIPS-validated module on Windows, but ours is
  the generic C path with its magic-value checks turned off (`vendor.yaml` review), so we
  claim no FIPS status today and should not imply one later. Translating constant-time C
  through an LLM pipeline and LLVM is exactly what the registry warns against ("the last
  thing to re-derive by translation"). The RustCrypto `rsa` crate has had a timing
  side-channel advisory (Marvin; from memory). Any swap of RSA/ECC needs a stated threat
  model.
- **Licences.** Crates change the notice set (MPL-2.0 for symphonia, for example). FreeType
  is registered as `GPL-2.0-only` (ReactOS took the GPL arm of its dual licence), so moving
  to skrifa (MIT/Apache) is licence-neutral or better. rdesktop, dosfstools and treelist are
  GPL-3.0-or-later, and translating them keeps them GPL-3.0: a translation is a derivative
  work.
- **Behaviour drift that oracles cannot see.** JPEG rounding, PNG gamma/sBIT handling, and
  hinting differences between FreeType and skrifa are all legitimate differences, not bugs.
  Contracts must name the tolerance up front ("Never weaken a smoke test" applies to
  difftests too).
- **The per-binary Rust graph.** Adding a crate as a separate staticlib, rather than as a
  dependency of the body crate, reintroduces duplicate panic runtimes (one-rust-graph-plan.md
  Tier 3).

## 10. Open questions for the owner

1. **ACPICA:** keep it vendored (the registry's verdict, and the banking roadmap's "prefer
   ACPICA for AML"), or translate it and give up upstream bumps? Or the hybrid: the `acpi`
   crate for static tables, ACPICA only for AML.
2. **symcrypt:** a RustCrypto swap for hashes/MAC/symmetric only, with RSA/ECC kept in
   SymCrypt? Or keep all of it? Is translating crypto acceptable at all?
3. **WDF:** a C++ translation means 140K lines plus a fork of a framework whose value is
   matching Windows. Is "planned" still the intent, or should it become `keep`?
4. **libxml2/libxslt:** is a 197K-line translation acceptable as "the Rust XML stack", or is the
   goal a new msxml3 backend on a Rust DOM, which is a bigger project?
5. **FreeType's minor formats:** Type 1, CID, PFR, Type 42, PCF, BDF. Keep them translated, or
   drop the ones Windows itself doesn't rasterize? `.FON` (winfnt) has to stay.
6. **The non-Windows DLLs** (libpng/libjpeg/libtiff/libxslt/mbedtls/dxtn.dll). **Answered by the
   user, 2026-12-25: yes, they may leave the image**, each once its replacement has landed and
   nothing of ours imports it.
7. **Guest `std`. Answered by the user, 2026-12-25: yes**, in user mode. The kernel stays `no_std`.
8. **Counting:** adopt the §7 rows, and in particular "C lines in shipped binaries" as a
   Phase 1 headline next to unsafe density (item 1)?
