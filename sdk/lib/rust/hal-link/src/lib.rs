//! Cargo-driven HAL link (amd64 + arm64), shared by both HAL cells.
//! Manifest for the shared `reactos-link` engine — all machinery lives there.
//!
//! **Two flavors, one recipe.** `hal-cargo` calls `link(Flavor::Up)` and
//! produces `hal.dll`; `halmp-cargo` calls `link(Flavor::Mp)` and produces
//! `halmp.dll`, which is the same HAL built with hal-rust's `smp` feature
//! (`HalpBuildType` drops the UNIPROCESSOR bit, `SYNCH_LEVEL` takes its MP
//! value). Everything else — per-arch entry point, image base, asm set, CRT
//! floor, spec2def, ntoskrnl import lib, resource — is identical BY
//! CONSTRUCTION, because there is only one copy of it: this function.
//!
//! Both ship on every media; freeldr picks one per boot entry via `/HAL=`
//! (`winldr.c` loads the named file and registers it in the loader block as
//! `hal.dll`, so imports resolve regardless of the on-disk name — the same
//! mechanism `[LiveCD_Aacpi]`'s `/HAL=halaacpi.dll` has always used). The
//! `halacpi.dll`/`halapic.dll`/`halaacpi.dll` names in txtsetup.sif remain
//! install-time aliases of `hal.dll`.
//!
//! amd64 is the acpi/apic-flavor: libhal_rust.a (the whole x86 HAL translation) + a
//! couple of self-hosted asm files + the in-cargo cnt-rust-lib CRT floor.
//! arm64 is pure-Rust stubs (hal-rust/src/arm64) → just libhal_rust.a, no
//! asm/resource.
//!
//! ZERO cmake `.static_libs()` .a on every arch (2026-06-20): the former leaf
//! reuses are all gone — liblibcntpr.a → cnt-rust-lib (.rust_lib) + in-cargo
//! printf shells; libpseh.a → dummy.c c_shim; libmemcmp.a → compiler-builtins-
//! mem; and libsetjmp.a / libarbiter.a / libchkstk.a DROPPED as inert vestigial
//! reuses (drop-test EMPTY — hal references no setjmp/arbiter/chkstk; clang_rt
//! covers __chkstk). The HAL now links a fully cargo-native floor.
//!
//! Per-arch differences (from each build-<arch>/build.ninja `hal.dll` line):
//!   amd64: entry `HalInitSystem` (no decoration); asm apic/apictrap.S +
//!          apic/tsccal.S; no cmake static libs; NO resource (the amd64 link
//!          line carries no .res).
//! Both: image base 0x10000, native subsystem, 0x1000 file/section align,
//! `--exclude-all-symbols` (KernelDll bakes these in); the ntoskrnl import
//! lib is self-hosted from ntoskrnl.spec; hal.spec → the .def via spec2def.
//!
//! The asm is assembled from SOURCE `.S` by the engine (HAL define set +
//! the kernel asm `-I` chain + the HAL-extra `-I` dirs below) — no offline
//! pre-expansion.
//!
//! Post-link pefixup / build-infra fix-lld-forwarding are applied by add_cargo_module
//! (KIND kerneldll) when this is driven from the main build.

use reactos_link::{AsmDefineSet, Linker, ModuleKind};
use std::env;

/// Which HAL this cell builds. The UP/MP split is expressed by WHICH CRATE you
/// build, not by an env var read inside a shared one: a `VIBEOS_SMP_HAL=1` that
/// silently turned `hal.dll` into an MP HAL was a footgun (a UP-named binary
/// with MP semantics passes every name-based check), and it forced a full HAL
/// relink + cmake reconfigure to switch flavors. Both flavors are now built
/// unconditionally and shipped side by side.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flavor {
    /// `hal.dll` — uniprocessor, pairs with `ntoskrnl.exe`.
    Up,
    /// `halmp.dll` — hal-rust `smp` feature, pairs with `ntkrnlmp.exe`.
    Mp,
}

impl Flavor {
    fn dll_name(self) -> &'static str {
        match self {
            Self::Up => "hal.dll",
            Self::Mp => "halmp.dll",
        }
    }
}

/// Drive the HAL link for `flavor`. Call from the cell's `build.rs` `main()`.
pub fn link(flavor: Flavor) {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH");

    // cnt-rust-lib `float` feature, mirroring libcntpr.cmake CNT_RUST_FEATURES:
    // used only on amd64; arm64 halstubs reference no cntpr.
    let is_x86 = arch == "x86_64";

    // Per-arch: (target json, entry, image base, asm sources, static libs).
    // The cmake hal.dll leaf chain (cntpr/setjmp/arbiter/pseh/chkstk/memcmp) is
    // now FULLY cargo-native: cnt-rust-lib via .rust_lib + dummy.c c_shim +
    // compiler-builtins-mem cover cntpr/pseh/memcmp, and setjmp/arbiter/chkstk
    // were dropped as inert (drop-test EMPTY) → `libs` is empty on every arch.
    // amd64 (halx86) still carries the self-hosted asm; arm64 (halarm64) is pure-Rust
    // stubs (just libhal_rust.a + the ntoskrnl import lib). image base: x86 0x10000; arm64
    // 0x7FFB00000000 (verbatim from build-arm64/build.ninja, == kdcom/uefildr).
    // libhal_rust.a is emitted first by the engine (rust_staticlib); the
    // ntoskrnl import lib is self-generated from ntoskrnl.spec (.import_lib
    // below), not a cmake libntoskrnl.a; clang_rt.builtins is added by the engine.
    let (target_json, entry, image_base, asm, libs): (&str, &str, u64, &[&str], Vec<&str>) =
        match arch.as_str() {
            // amd64 acpi/apic-flavor: the only non-empty component contributions
        // are apic/apictrap.S + apic/tsccal.S (generic + acpi are empty.c).
        // cntpr Rust half → cnt-rust-lib (.rust_lib); pseh → dummy.c c_shim;
        // memcmp → compiler-builtins-mem; no chkstk (amd64 takes __chkstk from
        // clang_rt.builtins).
        "x86_64" => (
            "x86_64-pc-windows-gnu",
            "HalInitSystem",
            0x0001_0000,
            &["hal/halx86/apic/apictrap.S", "hal/halx86/apic/tsccal.S"],
            // liblibcntpr.a DROPPED — cnt-rust-lib provides amd64 hal's ENTIRE
            // libcntpr surface; drop-test residue is EMPTY (no C-variadic shell
            // needed; amd64 hal calls printf only via Rust-provided entry points).
            // libsetjmp.a + libarbiter.a DROPPED (2026-06-20) — INERT: drop-test
            // (undefined across libhal_rust + asm ∩ each .a's defs) is EMPTY.
            // amd64 hal references no setjmp/longjmp (only the kernel's SEH unwind
            // path does — setjmp-rust serves that; hal's body doesn't) and no Arb*
            // arbiter API. amd64 already had no chkstk (clang_rt.builtins). → ZERO
            // cmake .static_libs() .a for amd64 hal.dll.
            vec![],
        ),
        // arm64 (hal/halarm64): pure-Rust stubs (src/arm64/halstubs.rs). The
        // build-arm64/build.ninja hal.dll link line is just libhal_rust.a +
        // libntoskrnl.a (import lib, self-hosted below) + memcmp — no asm,
        // no resource, none of the x86 CRT/setjmp/arbiter/pseh leaf libs.
        // memcmp now comes from compiler-builtins-mem (build-std), so the last
        // cmake .a (libmemcmp.a) is dropped → arm64 hal.dll is ZERO cmake .a.
        "aarch64" => (
            "aarch64-pc-windows-gnullvm",
            "HalInitSystem",
            0x7FFB_0000_0000,
            &[],
            vec![],
        ),
        other => panic!("hal-link: unsupported arch {other}"),
    };

    let mut linker = Linker::new(target_json).rust_staticlib("hal-rust");

    // `smp` comes from WHICH CELL is building (Flavor::Mp), never from an env var — see
    // the Flavor doc comment.
    if flavor == Flavor::Mp {
        linker = linker.rust_features(&["smp"]);
    }

    // amd64 only: cntpr's Rust half as a cargo-native sibling staticlib
    // (was the cmake-copied libcntpr_rust.a) + the DUMMY_PSEH _SEH2_Volatile*
    // symbols compiled in-cargo from dummy.c (was libpseh.a). Both are
    // mechanism-identical reuses turned cargo-native — exactly classpnp/ntdll.
    // arm64 halstubs reference neither cntpr nor pseh.
    if is_x86 {
        linker = linker
            .rust_lib("cnt-rust-lib", &["float"], true)
            .c_shims(&["sdk/lib/pseh/dummy.c"])
            .c_shim_flags(&["-DCRT_PRINTF_HEADERLESS"]);
    }

    // Self-hosted asm (x86 only): the engine assembles the SOURCE `.S` directly
    // via the HAL define set (AsmDefineSet::Hal) + the engine's kernel asm -I
    // chain (asm.inc + the generated build-<arch> ks*.inc + ntoskrnl/include)
    // PLUS the HAL-extra `-I` dirs below. No offline pre-expansion. Run `ninja
    // hal` in build-<arch> once first so the generated ks*.inc / sysfuncs.h
    // exist. arm64 has no HAL asm → skip (an empty .asm() has nothing to do).
    if !asm.is_empty() {
        linker = linker
            .asm(asm, AsmDefineSet::Hal)
            // HAL-extra `-I` dirs (beyond the engine's built-in asm.inc +
            // generated ks* + ntoskrnl/include + -isystem crt): the broader
            // header chain the HAL `.S` resolve against (hal/halx86's headers,
            // ddk/ndk/psdk/reactos, pseh). Mirrors the old
            // gen_preprocessed_asm_hal.py -I list.
            .asm_include_dirs(&[
                "sdk/include",
                "sdk/include/ddk",
                "sdk/include/ndk",
                "sdk/include/psdk",
                "sdk/include/reactos",
                "sdk/include/reactos/libs",
                "sdk/include/vcruntime",
                "hal/halx86/include",
                "sdk/lib/pseh/include",
            ]);
    }

    // One hal.spec serves both flavors — halmp.dll exports the identical HAL
    // surface, it is only compiled differently. `dll_name` is spec2def's `-n=`
    // (the name in the PE export directory); freeldr registers whichever file
    // it loads as `hal.dll` in the loader block, so nothing resolves against it.
    linker = linker
        .spec2def("hal/hal.spec", flavor.dll_name())
        .static_libs(&libs);

    linker = linker.import_lib("ntoskrnl/ntoskrnl.spec", "ntoskrnl.exe", "ntoskrnl");

    // cmake's kernel-mode links keep every section.
    linker.keep_all_sections().link(ModuleKind::KernelDll {
        entry: entry.into(),
        image_base,
    });
}
