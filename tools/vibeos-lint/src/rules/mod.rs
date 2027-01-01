//! Register each plugin here; plugins have no subprocess or filesystem scan.
use crate::Rule;
pub mod const_narrowing_cast;
pub mod minmax_narrowing;
pub mod double_fetch;
pub mod dowhile_continue;
pub mod entry_point_cc;
pub mod rpc_own_blocks;
pub mod uncalled_ctor_hook;
pub mod mingw_c_vtable;
pub mod dead_seh_handlers;
pub mod guid_alias_vs_c;
pub mod hresult_multi_eval;
pub mod loop_invariant_cond;
pub mod guid_values;
pub mod container_ptr_read;
pub mod fnptr_abi_transmute;
pub mod hkey_zero_extend;
pub mod hresult_literals;
pub mod info_class_literals;
pub mod init_then_move;
pub mod let_shadow;
pub mod sizeof_pointer;
pub mod extern_copy;
pub mod list_walk_from_head;
pub mod unlocked_static_list;
pub mod misaligned_cast;
pub mod read_after_clear;
pub mod shadowed_c_define;
pub mod move_vs_nonoverlapping;
pub mod copy_helper_nonoverlapping;
pub mod checked_copy_in_try;
pub mod own_eh_personality;
pub mod assert_negated_vs_c;
pub mod sizeof_vs_c;
pub mod compare_const_vs_c;
pub mod devobj_as_extension;
pub mod shared_system_time;
pub mod variadic_array_arg;

pub mod assert_to_ub;
pub mod bindgen_padding_index;
pub mod bare_pushf;
pub mod empty_export;
pub mod empty_lock_primitive;
pub mod prcb_unpinned;
pub mod stubbed_condition;
pub mod guard_compares_own_error;
pub mod bitwise_not_bool;
mod bitwise_not_truth;
pub mod com_vtbl_c_abi;
pub mod flag_word_raw_hex;
pub mod abandoned_translation;
pub mod bugcheck_codes;
pub mod byte_step_one;
pub mod wow64_handle_zext;
pub mod unsigned_vs_zero;
pub mod variant_outptr;
pub mod byteptr_stride;
pub mod marker_width;
pub mod procaddr_cconv;
pub mod loop_const_exit;
pub mod swprintf_iso_import;
pub mod inert_crate_allow;
pub mod kernel_feature_mode;
pub mod swallowing_debug_macro;
pub mod export_name_prefix;
pub mod string_length;
pub mod missing_c_twin;
pub mod foreign_enum;
pub mod unsafe_surface;
pub mod or_pattern_bitor;
pub mod silent_unimplemented;
pub mod unchecked_const_assert;
pub mod calloc_elem_type;
pub mod cdecl_alias;
pub mod containing_record_null;
pub mod dangling_transmute;
pub mod fourcc_literals;
pub mod gmem_flags;
pub mod match_arm_break;
pub mod containing_record_value;
pub mod list_walk_offset;
pub mod list_walk_freed_step;
pub mod cmp_polarity_vs_c;
pub mod condition_sense_vs_c;
pub mod narrow_vs_wide_literal;
pub mod noop_goto;
pub mod opaque_ptr_arith;
pub mod ptr_highword_mask;
pub mod queued_lock_plain_acquire;
pub mod null_out_param;
pub mod shallow_sid_array_copy;
pub mod cpp_vtbl_ahead_of_com;
pub mod cpp_unchecked_downcast;
pub mod island_abi_normalized;
pub mod variant_scalar_as_ptr;
pub mod raw_bitfield;
pub mod raw_uart_writes;
pub mod typed_byte_copy;
pub mod local_overlength;
pub mod wide_byte_copy;

pub mod call_arg_swap;
pub mod comment_swallowed_code;
pub mod guard_drop_late;
pub mod rpc_unguarded_lock;
pub mod wide_enum;
pub mod extern_arity;
pub mod formatless_printf;
pub mod ptr_typedef_cast_read;
pub mod sse_helpers;

pub mod constant_placement;
pub mod dropped_null_guard;
pub mod ptr_byte_diff;
pub mod raising_probes;

pub mod store_on_failure;

pub mod arg_side_effects;
pub mod assert_polarity;
pub mod case_bitor_pattern;
pub mod octal_literals;
pub mod raw_user_access;
pub mod safe_probe_deref;

pub mod doc_sections;
pub mod orphan_modules;
pub mod pack_drift;
pub mod typedef_align;
pub mod smp_blocks;
pub mod comment_named_literals;
pub mod const_vs_clang;
pub mod struct_vs_clang;

pub mod bool_width;
pub mod bugcheck_stubs;
pub mod cc_mismatch;
pub mod dropped_asserts;
pub mod dropped_prints;
pub mod dropped_probes;
pub mod dropped_seh_pairs;
pub mod extern_static_width;
pub mod generator_inputs;
pub mod crt_time_width;
pub mod nt_version_sync;
pub mod cpp_secondary_base_cast;
pub mod wide_to_narrow_cast;
pub mod unterminated_c_literal;
pub mod strcmp_polarity_vs_c;
pub mod struct_step_vs_c;
pub mod import_cc;
pub mod inline_flag_literals;
pub mod macro_fn_shadow;
pub mod nightly_surface;
pub mod build_event_on_custom_target;
pub mod cargo_rule_toolchain_dep;
pub mod rawdylib_linkname;
pub mod res_id_vs_c;
pub mod ptr_long_narrowed;
pub mod deref_out_address;
pub mod res_named_types;
pub mod type_alias_contradictions;
pub mod varargs_spec_arity;
pub mod wide_literals;
pub mod winerror_consts;

pub mod com_double_release;
pub mod duplicate_symbols;
pub mod export_shadows;
pub mod extern_decl_drift;
pub mod irql_balance;
pub mod token_entries;
pub mod ob_refcount;
pub mod unaligned_wide;
pub mod proc_esrch;
pub mod unpruned_walk;
pub mod varargs_shim_parity;

pub mod const_contradictions;
pub mod const_vs_island;
pub mod const_vs_own_island;
pub mod cache_key_env;
pub mod const_within_crate;

pub mod call_literal_vs_c;
pub mod asm_memory_order;
pub mod cfg_vs_c;
mod cfg_vs_c_lost;
pub mod rc_language;
pub mod dead_gate_vs_c;
pub mod undeclared_cfg;
pub mod duplicate_conditions;
pub mod place_over_nullable;
pub mod copy_arg_order;
pub mod mask_drift;
pub mod override_self_dispatch;
pub mod ptr_typedef_indirection;
pub mod version_vs_c;

pub mod invented_constants;
pub mod magic_offsets;
pub mod shell32_tail_inventory;
pub mod silent_failures;
pub mod strip_msvc_cmake;
pub mod verify_c_signatures;
pub mod verify_conv_macros;
pub mod verify_signatures;
pub mod verify_translation_literals;

pub mod verify_constants;
pub mod verify_constants_enums;
pub mod verify_constants_shared;

pub mod cohab_census;
pub mod lint_kernel;
pub mod null_offset_to_offset_of;
pub mod scan_boot_media_drift;
pub mod scan_inf_reg_names;
pub mod scan_inf_unbuilt_dlls;
pub mod verify_ffi;
pub mod verify_lost_exports;

pub mod assign_literal_vs_c;
pub mod atl_slot_cast;
pub mod case_vs_c;
pub mod cell_body_before_imports;
pub mod cell_spec_enforced;
pub mod clib_recipes_fresh;
pub mod cmake_linked_modules;
pub mod engine_replay_targets;
pub mod external_tools;
pub mod fnclass_cc;
pub mod gen_ctype_tables;
pub mod generated_manifests_fresh;
pub mod guid_libs_fresh;
pub mod hidden_translation_module;
pub mod interlocked_plain_store;
pub mod lint_rules_accounted;
pub mod list_walk_cursor_after_loop;
pub mod marshalgen_audit;
pub mod mask_vs_c;
pub mod retired_c_edit;
pub mod rust_notices;
pub mod scan_cmake_linked_rust;
pub mod smoke_markers_pinned;
pub mod table_len_vs_c;
pub mod unlocked_list_pop;
pub mod vendor_patch_fresh;
pub mod vendored_registry;
pub mod verify_match_consts;
pub mod verify_svc_numbering;
pub mod verify_tables;
pub mod verify_ucrtbase_cohab;
pub mod wall_clock_test_asserts;
pub mod winetest_pairs_fresh;
pub mod wow64_thunk_coverage;
pub mod wow64_wide_out;

/// Every source rule, in the order `check` runs and reports them. This list IS check's
/// stage order for both doors (Python's `lints.source_lint_specs` reads it through
/// `--list-rules`). The comments are the design history each check was wired with, moved
/// here from that former Python table: put a new rule where it belongs and say why.
/// The rules whose findings come from the store where a file hasn't changed (`file_local`).
pub fn one_file_rules() -> Vec<&'static str> {
    let one_file = |r: &Box<dyn Rule>| r.one_rust_file() || r.local_rust().is_some();
    let rules = registry().into_iter().filter(one_file);
    rules.map(|r| r.name()).collect()
}

pub fn registry() -> Vec<Box<dyn Rule>> {
    vec![
        // Two very different reasons shellcheck might not run, which the single
        // ["MISSING"] sentinel used to conflate — and they deserve OPPOSITE
        // verdicts: "no shell sources to lint" is genuinely nothing to do, while
        // "shellcheck is not installed" is COVERAGE SILENTLY LOST and must be
        // loud (see _lint_stage). Keep them distinct so the honest failure can't
        // be mistaken for the benign one.
        Box::new(external_tools::Shellcheck),
        Box::new(external_tools::PythonSyntax),
        // ruff here as well as in check-tooling, so a lint error in OUR python is caught
        // by the check every lane runs before a merge request rather than at the
        // integrator's gate. The same roots check-tooling uses (tools/vibeos-test's
        // tooling_checks.json); ruff is in the venv beside this interpreter. Baseline EMPTY
        // = strict: check-tooling keeps master clean.
        Box::new(external_tools::Ruff),
        // Wall-clock UPPER bounds in our Rust tests must go through tools/test-budget, which
        // re-measures the host before failing: two fixed-deadline tests failed under load
        // in one night (2026-12-05) on batches that never touched them. Baseline EMPTY.
        Box::new(wall_clock_test_asserts::WallClockTestAsserts),
        // verify_ffi is a strict SUPERSET of verify_abi: its ABI-mismatch check
        // (extern "C" vs "system" on i386) is byte-for-byte the same, plus it adds
        // param-count, macro-as-extern, and flex-array-UB checks (verified 2026-07-05:
        // verify_abi's 62 findings ⊆ verify_ffi's 135, zero coverage gap). The
        // redundant verify_abi lint run was folded out here (T1) + its baseline
        // dropped. verify_abi.py STAYS — abi_map.py imports its parse_spec /
        // parse_bindgen_conventions, so it's a library, not just a lint.
        Box::new(verify_ffi::VerifyFfi),
        // verify_constants reads stdout only: it now scans the whole rust workspace
        // (driver crates included), so its volatile catalog/file-count summary goes to
        // stderr to keep the baseline stable — only `MISMATCH:` finding lines on stdout.
        Box::new(verify_constants::VerifyConstants),
        // Enum-member drift — the AdjustUnwait class: a mistranslated C enum value
        // silently deforms dispatch/scheduling and compiles clean on every arch (19
        // such drifts found in the 2026-07-04 dispatcher audit; none were gated).
        // `--enums` is FP-prone on generic names, which is exactly what the baseline
        // mechanism is for (same pattern as verify_signatures): current accepted
        // findings live in the baseline, the gate is NEW-only.
        Box::new(verify_constants_enums::VerifyConstantsEnums),
        Box::new(lint_kernel::LintKernel),
        // Stable-toolchain RATCHET: no `#![feature(...)]` in the workspace, no
        // RUSTC_BOOTSTRAP or `-Z build-std` in the build graph, and no `-sse` target feature
        // (rustc 1.100 refuses it on the builtin i686 triple).
        // Baseline is EMPTY, so any finding is NEW and fails. Exists because the lane
        // drove this to zero and a concurrent lane re-introduced it the same day.
        Box::new(nightly_surface::NightlySurface),
        Box::new(build_event_on_custom_target::BuildEventOnCustomTarget),
        // A cargo/rustc rule in CMake lists rust-toolchain.toml, or its library outlives a
        // compiler change (1.92 archives in 1.100 trees, 2026-12-27). Baseline EMPTY.
        Box::new(cargo_rule_toolchain_dep::CargoRuleToolchainDep),
        // Cargo-drive ratchet: a fully-Rust module is linked by a cargo cell, not by cmake
        // around a placeholder stub. A newly flipped module, or a refused one the generator has
        // learned to handle, is a NEW finding until `cargo_cell_gen.py --convert` moves it.
        // Reads build-amd64/build.ninja, so it is a deferred check.
        Box::new(scan_cmake_linked_rust::ScanCmakeLinkedRust),
        // Cargo-drive: reactos-link/clibs/<arch>/*.recipe are DERIVED from cmake's compile
        // commands, and nothing re-derived them when a CMake flag moved (pseh went -isystem ->
        // -I on 2026-11-06 and ~380 recipes drifted unseen: a drifted recipe only breaks a
        // cmake-off build). Each stdout line is a recipe that differs, is missing, or that no
        // cell reads; the fix is `tools/codegen cargo-cell --clib-recipes`. Reads the configured
        // build-<arch> compile databases, so it is a deferred check. Baseline is EMPTY.
        Box::new(clib_recipes_fresh::ClibRecipesFresh),
        // The committed cell and boot-media manifests are derived from build-<arch>, and a local
        // build never reads them, so a conversion committed without them gates green (the CRT
        // five went to the integrator that way). Deferred: reads build-<arch>. Baseline EMPTY.
        Box::new(generated_manifests_fresh::GeneratedManifestsFresh),
        Box::new(winetest_pairs_fresh::WinetestPairsFresh),
        Box::new(rust_notices::RustNotices),
        Box::new(retired_c_edit::RetiredCEdit),
        // The GUID data crates are generated from the C `<lib>_c` reference archives
        // (`tools/codegen guid-lib`); hand-kept tables had drifted three ways. A finding is a
        // crate whose defs.rs is not what build-<arch> generates, or a missing archive (cannot
        // judge). Fix: `tools/codegen guid-lib --all --write`. Deferred: reads build-<arch>.
        // Baseline EMPTY.
        Box::new(guid_libs_fresh::GuidLibsFresh),
        // Cargo supremacy: each PE module cmake still links. The baseline is the remainder, so
        // a NEW line is a module added outside a cargo cell; new ports aim for cargo from the
        // start (`tools/codegen cargo-cell --convert <target>`). Deferred: reads build-<arch>.
        Box::new(cmake_linked_modules::CmakeLinkedModules),
        // A cargo cell whose module has a non-empty .spec links through it (`.spec2def`), so
        // an export the body lost fails at link (win32u's flip dropped all 681 syscall stubs,
        // 2026-12-12). A cell without one is a finding unless EXEMPT names how its exports
        // are checked. Baseline EMPTY.
        Box::new(cell_spec_enforced::CellSpecEnforced),
        // A cargo cell's body links ahead of every import library, or an import thunk wins
        // a name the body defines (windowscodecs' DllGetClassObject, 2026-12-05). Cells
        // generated before the generator fix keep the old order until regenerated.
        Box::new(cell_body_before_imports::CellBodyBeforeImports),
        Box::new(engine_replay_targets::EngineReplayTargets),
        // A Rust table with a literal length that is not its C twin's `[MACRO]` size (button.rs's
        // 12-entry tables for MAX_BTN_TYPE = 16 panic-aborted a split button, 2026-12-12).
        // Baseline EMPTY.
        Box::new(table_len_vs_c::TableLenVsC),
        // atl_rust's CAtlList::GetNext returns the element's SLOT; casting it instead of
        // dereferencing compiles for a list of pointers and reads list-node memory as the object
        // (mmc_new, 2026-10-17). Baseline is EMPTY.
        Box::new(atl_slot_cast::AtlSlotCast),
        // A commented-out `mod X;` whose X.rs exists: a translation hidden from the build so a
        // smoke goes green on the C. Baseline is EMPTY; a deliberate one carries a nolint reason.
        Box::new(hidden_translation_module::HiddenTranslationModule),
        // The smoke verdict's milestones and boot marker, pinned so a lowered marker cannot
        // turn a regression green as a routine Rust edit. Baseline is EMPTY.
        Box::new(smoke_markers_pinned::SmokeMarkersPinned),
        // MSVC is not a supported toolchain (roadmap section 11): every CMake `if()` that tests
        // for it was resolved by tools/strip_msvc_cmake.py on 2026-10-03. Baseline is EMPTY, so
        // an upstream merge that brings a new one fails here with the command that resolves it.
        Box::new(strip_msvc_cmake::StripMsvcCmake),
        // shell32's zero-C++ lane has an exhaustive live-CMake ledger. A newly added
        // source, a claimed removal that remains compiled, or an expected source that
        // silently fell out of CMake is a hard mismatch rather than baseline debt.
        Box::new(shell32_tail_inventory::Shell32TailInventory),
        // C↔Rust differential oracles in tools/ (offsets are a compile-time gate, not
        // here). tables + match_consts are clean today (empty baseline = strict);
        // signatures carries known dual-cfg-shim FPs, so the baseline gates NEW only.
        Box::new(verify_tables::VerifyTables),
        Box::new(verify_match_consts::VerifyMatchConsts),
        Box::new(verify_signatures::VerifySignatures),
        // Calling-convention alias table: every macro in the SDK headers that resolves to a
        // convention (WSAAPI -> FAR PASCAL -> WINAPI -> __stdcall) must be known to
        // rustconv's abi_enforce. It reads RAW C, so an UNKNOWN alias does not fail — it
        // silently derives **cdecl**, which on i386 is a stack imbalance on every call the OS
        // makes through the fn pointer, and it compiles/links/boots. 53 aliases today; the
        // tool knew 9 until ws2_32 forced the issue (it would have mis-derived all 187
        // exports). Baseline EMPTY = strict: a header that grows a new alias fails here.
        Box::new(verify_conv_macros::VerifyConvMacros),
        // ucrtbase.dll is vendored Microsoft UCRT plus OUR msvcrt_shared, so the Rust archive it
        // links must cover msvcrt_shared's surface and nothing else. The failure this catches has
        // no diagnostic of its own: ucrtbase.spec and msvcrt's cohab archive collide on 891 names
        // of which only 35 are msvcrt_shared's, and the module links with
        // --allow-multiple-definition, so linking the wrong archive silently replaces 856 genuine
        // UCRT bodies with msvcrt-contract ones and still builds, boots and looks fine. Baseline
        // EMPTY = strict.
        Box::new(verify_ucrtbase_cohab::VerifyUcrtbaseCohab),
        // vendor.yaml — which C is NOT ours to translate. Every progress number in this project
        // is a fraction whose denominator is "C that is ours", and before the registry that set
        // was prose in rust-port-status.md, a one-tree manifest under external/, and a hardcoded
        // tuple in verify_conv_macros — three lists, three contents. This checks the registry
        // against the tree: registered paths exist, every version PROBE still resolves (a probe
        // is stored instead of a copied version so it cannot rot silently), the VENDORED stamps
        // are fresh, and — the ratchet — no unregistered directory has appeared inside a vendor
        // container. That last one is why this is a gate and not a doc: a library dropped into
        // dll/3rdparty/ otherwise joins the translation denominator with nobody noticing.
        Box::new(vendored_registry::VendoredRegistry),
        // Each vendor.yaml `patch:` must still reverse-apply to its tree (native Rust rule,
        // tools/vibeos-lint/src/rules/vendor_patch_fresh.rs): an edit inside a patched region
        // that never regenerated the patch (freetype afmodule.c via f10c6e53844).
        Box::new(vendor_patch_fresh::VendorPatchFresh),
        // A locally defined Interlocked* / IoSetCancelRoutine whose body is a plain store (native
        // Rust rule, tools/vibeos-lint/src/rules/interlocked_plain_store.rs): iomgr's
        // IoSetCancelRoutine, afd's double completion, BUGCHECK 0x44 under cancelstorm.
        Box::new(interlocked_plain_store::InterlockedPlainStore),
        // A LIST_ENTRY inserted under a spin lock and popped without it (native Rust rule,
        // tools/vibeos-lint/src/rules/unlocked_list_pop.rs): usbport's FlushMapTransfers
        // popped MapTransferList under only a DISPATCH raise, a -smp 2 double map and UAF.
        Box::new(unlocked_list_pop::UnlockedListPop),
        // msvcrt's two 257-entry ctype tables are GENERATED from dll/win32/msvcrt/ctype.c, not
        // copied — 514 numbers with no compiler check is the one shape where a single wrong
        // entry misclassifies exactly one character and nothing anywhere says so. This is the
        // drift half: if ctype.c or the msvcrt-sys island moves, the committed Rust block is
        // stale and that is a NEW finding here. The stronger half — every value proven equal to
        // the bytes in ctype.c.obj's `.data` — needs an i386 build, so it runs whenever this
        // worktree has one and announces on stderr when it cannot. Baseline EMPTY = strict.
        // Every whole-file msvcrt translation, string literals compared with its C as a
        // MULTISET. The only oracle that sees a literal which is real, correctly spelled and in
        // the WRONG SLOT -- `undname.c`'s `case 'C': "pascal"` shipped as `"__stdcall"`, a
        // genuine member of that same switch, and `time.c`'s `L"HH':'mm':'ss"` shipped with the
        // quotes transposed. Neither fails to compile, fails a sealed-constant check, or fails a
        // boot. Baselined because a few differences are representation, not content (asm text
        // spelled `global_asm!`, a `static char[64]` built rather than written): those are
        // recorded and visible, and anything NEW is a finding.
        Box::new(verify_translation_literals::VerifyTranslationLiterals),
        Box::new(gen_ctype_tables::GenCtypeTables),
        // A WoW64 syscall table entry left `None` with no Wow64ManualDispatch case fails every
        // 32-bit caller at runtime, and nothing before a guest's call notices. Ratcheted.
        Box::new(wow64_thunk_coverage::Wow64ThunkCoverage),
        Box::new(wow64_wide_out::Wow64WideOut),
        // A cohab flip that DROPS a function removes the DLL's export silently: rustc is happy
        // (nothing calls it), the link is happy (a .spec export with no impl is not an error —
        // the DLL just ships a smaller export table), and the boot is happy unless the boot path
        // happens to call that exact API. ws2_32 lost `bind`, `connect`, `sendto`, `WSAConnect`,
        // `WSAJoinLeaf` and `WSASendTo` this way — tree-sitter cannot parse `IN CONST struct
        // sockaddr *`, so the scanner never put them in the plan and the crate compiled clean on
        // all three arches. A socket client cannot bind or connect. Baseline EMPTY = strict.
        Box::new(verify_lost_exports::VerifyLostExports),
        // Each translated fn's signature vs the C prototype it came from. The model reaches for
        // the POINTER flavour of a scalar with real regularity (INT -> LPINT, SIZE_T -> PSIZE_T,
        // HANDLE -> LPHANDLE, DWORD -> DWORD_PTR). Nothing else can see it: rustc never sees the
        // C prototype, verify_ffi only checks conventions, and on 64-bit the wrong typedef is the
        // same WIDTH — so it links, runs, and returns the right answer, then breaks on i386.
        Box::new(verify_c_signatures::VerifyCSignatures),
        // Inlined flag/constant-literal lint (AST/tree-sitter). verify_constants only
        // checks named `const` defs; this catches bare `0x2 /* TOP_LEVEL */` literals.
        // Carries residual FP classes (mask unions, informational args) → baseline gates NEW.
        Box::new(inline_flag_literals::InlineFlagLiterals),
        // Silent-failure shapes (AST/tree-sitter): bare `loop {}` spins, unwrap/
        // expect in no-std kernel code, swallowed Err arms. The arm64 explorer
        // regression hid for weeks behind exactly this (win32k's bare-loop panic
        // handler = silent spin), and the POWNED paint-mask panic WAS an unwrap.
        // Stock is large (~2.1K, mostly unwraps) → baseline gates NEW only; the
        // baseline doubles as the fix-campaign work queue.
        // A forward declaration whose PARAMETER COUNT differs from the definition it links to.
        // The 2026-07-17 clashing_extern triage sorted ~1458 findings and called this bucket "the
        // highest-value needles" — every other bucket is a spelling or width difference that some
        // ABI makes harmless, but a different arg count is the caller and callee disagreeing about
        // the shape of the call. It found classpnp's ScsiGetNextSenseDescriptorByType, whose 4th
        // parameter was `found: *mut u8` while callers pass `typeList.len() as ULONG` there — a
        // write to address 0x2, gated off only by IsDescriptorSenseDataFormat(). Baseline holds 6
        // verified-benign entries (address-only forward decls + the SSDT's uniform 6-arg shape).
        Box::new(extern_arity::ExternArity),
        // Translated .rs that no `mod` chain reaches. cargo never opens such a file, so
        // `cargo check` is green whatever is in it and every source gate here skips it —
        // while grep still finds it, so the next reader takes a dead copy for the truth
        // (classpnp's class_gap3.rs was "fixed" that way while the link kept failing).
        // Parking a translation is legitimate; an UNDECLARED park is not, so the gate is
        // satisfied by an `//! ORPHAN-BY-DESIGN: <reason>` banner in the file itself.
        // Baseline EMPTY = strict: all 12 of today's orphans carry one.
        Box::new(orphan_modules::OrphanModules),
        // A cohab flip is held in place by a single `#` in a CMake source list
        // (`#${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c`). Drop it and the dead C goes live
        // alongside its Rust twin — a partial flip, which is what froze the guest on
        // 2026-09-19 with SMOKE GREEN ON ALL THREE ARCHES (the hang is after `shell ready`,
        // so no boot test can see it). The upstream sync makes that reachable by accident:
        // upstream has touched 400 CMake files, 197 of ours carry a comment-out, and the
        // 80-file intersection can be disturbed by a CLEAN auto-merge with no conflict
        // marker to review. This is a DIFFER, not a classifier — the pattern deliberately
        // also matches prose mentioning a filename, because stable prose is stable in the
        // snapshot while a false negative costs a frozen guest. Snapshot lives in
        // tools/cohab-census.txt; re-run `--write` in the SAME commit as a deliberate flip.
        // Baseline EMPTY = strict.
        Box::new(cohab_census::CohabCensus),
        // Cohab stubs that bugcheck on entry AND are declared by a Rust module — i.e.
        // unimplemented and reachable, so they crash whenever their path first runs. The
        // intersection is computable from the tree, and paying a build+boot per entry to
        // rediscover it is waste: fastfat cost three such cycles in one night. The
        // MACRO_AS_EXTERN subclass is strictly a translation defect — an `extern fn` naming
        // a `#define` can never resolve. Stock (18) is the work queue; baseline gates NEW.
        Box::new(bugcheck_stubs::BugcheckStubs),
        Box::new(silent_failures::SilentFailures),
        // Hand-written numeric struct offsets (the MMPFN pfn_offsets shift + the
        // KTHREAD.Teb 0x1e8 class, both real kernel bugs 2026-07-05). verify_offsets
        // proves bindgen DECLS match C; this catches USAGE-site numerology — byte
        // arithmetic into structs that should be core::mem::offset_of!(bindgen, f).
        // Stock (~47) is the conversion work queue; baseline gates NEW only.
        Box::new(magic_offsets::MagicOffsets),
        // Numeric bugcheck stop codes (§9.113). The LLM invented the number for 59 of
        // ~75 translated `KeBugCheck(SYMBOL)` calls — plausible, internally consistent,
        // and naming the wrong subsystem (INVALID_AFFINITY_SET -> an IRP bugcheck,
        // IRQL_GT_ZERO_AT_SYSTEM_SERVICE -> MEMORY_MANAGEMENT). Nothing else can see it:
        // rustc accepts any ULONG and the code is only read once the kernel is dying.
        // Fix = ntkrnl_sys::bugcodes::NAME (tools/gen_bugcodes.py). Baseline is EMPTY.
        // Field-manual section numbering. The `### 9.NNN` counter is RETIRED (2026-07-25):
        // every lane appended at the tail, so (a) every merge conflicted on a purely
        // positional collision, and (b) same-day lanes picked the same number independently
        // — five collisions in one week, plus five pairs that merged CLEANLY and left a
        // number meaning two different bugs (9.27/9.36/9.41/9.43/9.44), which nothing else
        // can detect. Entries now live in the topical section their symptom belongs to and
        // are titled by the symptom; surviving `§9.N` tokens are frozen inline tags so old
        // cross-references still grep. The lint fails on a NEWLY MINTED number (field manual
        // only — other docs may number their sections) and on any duplicate (any doc).
        // Baseline is EMPTY: the 5 historical dupes were merged away in the refresh.
        Box::new(doc_sections::DocSections),
        // Registry hives the livecd stages into system32\config but the arm64 ramdisk does
        // not. The two media are assembled by unrelated machinery (add_cd_file vs a hand-
        // written mkramdisk.sh), so they drift, and the drift is SILENT BY CONSTRUCTION: a
        // hive that fails to open is not an error, it is fabricated — CmpLinkHiveToMaster
        // conjures an empty volatile one whose root takes CmpHiveRootSecurityDescriptor().
        // arm64 booted with an empty SAM for months and read as *more* correct than x86,
        // because the fabricated descriptor is exactly what the CmSecurity kmtest expects,
        // which sent the investigation at the wrong arch. Static, free, and it names the
        // missing hive. Baseline EMPTY.
        Box::new(scan_boot_media_drift::ScanBootMediaDrift),
        // A bare store to the PL011 data register (Arm64UartKernelBase). The FIFO holds
        // 16-32 bytes and drains at 115200 baud, so a CPU writing faster than that loses
        // every byte after the FIFO fills - and QEMU's model drains instantly, so it only
        // shows on hardware. On a physical Pi 4 it cut each Phase-1 trace to its first
        // `[` and made a hang look like it stopped earlier than it did. 87 private copies
        // in six crates when found. Baseline is EMPTY.
        Box::new(raw_uart_writes::RawUartWrites),
        Box::new(bugcheck_codes::BugcheckCodes),
        // Sibling of the above, same root cause, different lowering (§9.120). C's
        // PAGED_CODE/ASSERT/NT_ASSERT are DIAGNOSTICS — KdPrint+RtlAssert under DBG,
        // ((void)0) in retail — and never __assume(0). Translating one to
        // core::hint::unreachable_unchecked() makes it UB, licensing LLVM to delete
        // the guarding check and poison what follows: strictly worse than the C in
        // every build config, since retail C does nothing at all. Found live in
        // cdrom (PAGED_CODE) and fastfat (NT_ASSERT on an allocation result), plus a
        // third that had escalated to a BUGCHECK with an invented code in classpnp.
        // Had already recurred once (see the fatinit.rs __int2c comment), which is
        // why a gate and not another one-off fix. Baseline is EMPTY.
        Box::new(assert_to_ub::AssertToUb),
        // C's `!x` is LOGICAL not; Rust's `!x` on an integer is BITWISE. So a translated
        // `!(flags & FLAG)` becomes `!(flags & FLAG) != 0`, which is true for every value a
        // flag test can produce — a CONSTANT condition that types fine, compiles clean and
        // trips no rustc lint. Eight sites on 2026-07-26, and only three were assertions:
        // the rest were live branches, including classpnp's ADJUST_FUA_FLAG collapsing to
        // its first term (forcing FUA onto devices that had reported it unsupported) and an
        // always-true arm that disabled win32k's CJK line-break rule. Nothing but reading
        // the C finds these, which is exactly why it is a gate. Baseline is EMPTY. The same without
        // a comparison, `(!flag) as BOOL`, in ten places (2026-12-31): bitwise_not_truth.
        Box::new(bitwise_not_bool::BitwiseNotBool),
        // A c2rust COM vtable (`I..Vtbl` with a `*mut I..` slot) left `extern "C"`: compiles
        // on every arch, corrupts the stack on i386 only. c2rust drops __stdcall; urlmon's
        // IMarshalVtbl had nine such slots (2026-12-06). Islands are scan_island_abi_normalized's.
        Box::new(com_vtbl_c_abi::ComVtblCAbi),
        // A C++ qualified base call (`ToolBase::OnEndDraw(b)`, non-virtual) translated as the
        // base's VIRTUAL dispatcher from inside the override itself: infinite recursion. 36 sites
        // shipped in cicero/mspaint/msutb/msctfime (2026-10-16), every mspaint stroke among them,
        // and smoke reached none. Baseline is EMPTY.
        Box::new(override_self_dispatch::OverrideSelfDispatch),
        // A predefined registry key cast through usize/u32 to HKEY: 0x0000000080000002 on 64-bit,
        // where winreg.h's `(LONG)` sign-extends it to 0xFFFFFFFF80000002. advapi32 masks, so
        // calls work, but it never compares equal to a HKEY C code made. 118 sites across the
        // tree when the rule landed (2026-10-17), all rewritten. A vibeos-lint rule. Baseline is EMPTY.
        Box::new(hkey_zero_extend::HkeyZeroExtend),
        // An array FIELD passed by value to a C variadic (`note("%s", (*ip).name)`): C decays
        // it to a pointer, Rust passes the array, and only i386 copies the bytes onto the stack,
        // so `%s` reads the string's first four bytes as a pointer. The i386 DHCP client died on
        // 0x7374656e ("nets") every boot; msgina's "logged on as DOMAIN\\User" line had the same
        // shape (2026-10-04). Fields are resolved through each variable's declared type, because
        // the same field name is an array in one struct and a pointer in the next. Baseline is EMPTY.
        Box::new(variadic_array_arg::VariadicArrayArg),
        // Four bug CLASSES that rustconv difftest-contract found in shipping Rust on
        // 2026-09-26, each now a $0 check over every translated body. None was visible to
        // smoke; all compile, link and boot. The two C-oracle scanners pair a Rust function
        // with its C twin by NAME (tools/c_twin.py, index cached in tools/.cache/).
        //   ptr_byte_diff: C's `p - q` on typed pointers counts ELEMENTS; the translation
        //     subtracted addresses (version.dll, kernel32 vdm/move, shell32 wildcard_to_file).
        //   misaligned_cast: a `[u8; N]` cast to *mut u32 and dereferenced (cryptlib sha1 +18).
        //   dropped_null_guard: the C null-tests an out-param, the Rust stores through it
        //     unconditionally (rtl compress, ole32, mlang, msvcrt, fastfat).
        //   store_on_failure: the C writes an out-param only after its last failure return,
        //     the Rust writes it and then returns a status that can fail (rtl compress).
        //   bool_width (older, wired 2026-09-26): a u8/BOOLEAN return where the other side
        //     reads a BOOL — 56 definitions across userenv, win32k, shell32, winsrv, ks, msvcrt.
        //   cfg_vs_c: a per-arch `#[cfg]` whose arch set the C twin's `#if`s never draw — e.g.
        //     `_WIN64` translated as `target_arch = "x86_64"` (user32 GetClassLongA/W on arm64).
        //     And the other way (cfg_vs_c_lost.rs): a branch of the C that the Rust dropped
        //     (setup installed the single-processor kernel on amd64).
        //   constant_placement: the C's constants all present but in each other's places
        //     (`a = 10; b = 20;` -> `a = 20; b = 10;`), which the fact seal's SET check passes.
        // All were driven to zero before wiring; baselines are EMPTY.
        Box::new(ptr_byte_diff::PtrByteDiff),
        Box::new(misaligned_cast::MisalignedCast),
        Box::new(dropped_null_guard::DroppedNullGuard),
        Box::new(store_on_failure::StoreOnFailure),
        Box::new(bool_width::BoolWidth),
        Box::new(cfg_vs_c::CfgVsC),
        // The other way round: a CONFIG_SMP block of the C that no Rust twin has. Two in ke/dpc.c were
        // never translated, and timer DPCs for another CPU ran on this one (February to December 2026).
        Box::new(smp_blocks::SmpBlocks),
        // `cli`, `mov cr3`, `dsb` and the like with options(nomem): the compiler may then move loads and
        // stores across them.
        Box::new(asm_memory_order::AsmMemoryOrder),
        // A translation under a language the build never defines, so its texts are not in the image.
        Box::new(rc_language::RcLanguage),
        Box::new(undeclared_cfg::UndeclaredCfg),
        Box::new(duplicate_conditions::DuplicateConditions),
        Box::new(place_over_nullable::PlaceOverNullable),
        Box::new(copy_arg_order::CopyArgOrder),
        Box::new(version_vs_c::VersionVsC),
        Box::new(fnclass_cc::FnclassCc),
        Box::new(null_offset_to_offset_of::NullOffsetToOffsetOf),
        Box::new(constant_placement::ConstantPlacement),
        // One constant name, two values, both ours (§9.113b). The ORACLE-FREE half of
        // the invented-constant hunt: verify_constants needs the right C header in its
        // catalog, and the 18 findings of 2026-07-24 hid precisely because theirs
        // weren't in it. This needs no header — if our own tree spells one name two
        // ways in one arch bucket, one of them is wrong regardless of what C says.
        // (It found UNICODE_STRING_MAX_BYTES wrong in two BOUNDS CHECKS, one of them
        // RPC input validation.) Stock is large and mixed with legitimately
        // driver-local scales → baseline gates NEW only, and doubles as the
        // hoist-to-one-definition work queue.
        Box::new(const_contradictions::ConstContradictions),
        // Same scanner, other oracle: a hand copy whose value matches NO bindgen island's value
        // for that name. A lone invented copy is invisible above (it has nothing of ours to
        // disagree with); fsrtl's swapped GenericEqual/GreaterThan was exactly that, and hung
        // every file open on a FAT volume. Stock is mixed (freeldr's ARC status codes share
        // errno NAMES) → baseline gates NEW only, and is the triage queue.
        Box::new(const_vs_island::ConstVsIsland),
        // Same scanner, the crate's OWN island: a hand constant there shadows the island's glob
        // import with no warning, and the any-island oracle above accepts a value copied from
        // another crate. atapi's MAX_SLOTS came from usbxhci (16 for 32) and pciidex's reset loops
        // from legide (1000x). One right answer per crate, so the baseline only shrinks.
        Box::new(const_vs_own_island::ConstVsOwnIsland),
        // Same scanner, narrowest scope: one NAME with two VALUES inside ONE crate. One copy is
        // wrong by construction. userenv's IDS_PROFILEPATH (0 vs 1) sat in the cross-crate
        // baseline above while it stopped GUI setup on every install, so this half is gated
        // against a short reviewed baseline of per-file meanings only.
        Box::new(const_within_crate::ConstWithinCrate),
        // A compile-time read of host-jobs' per-request marker would enter sccache's key and
        // turn every cached compile into a miss (native Rust rule, rules/cache_key_env.rs).
        Box::new(cache_key_env::CacheKeyEnv),
        // The ORACLE-BEARING half, and the half the above is blind to by construction:
        // a constant with exactly ONE definition in the tree cannot contradict itself,
        // so a lone wrong value is invisible there forever. This one needs no inference
        // because the translator labelled the population itself -- "// placeholder",
        // "// guessed value", "// assumed" -- and then resolves each name against a
        // NARROWLY scoped oracle (the C module the crate translates, plus the SDK
        // headers), because a repo-wide catalog collides on short names and its
        // findings are overwhelmingly false (§9.113b). fastfat's
        // IRP_CONTEXT_FLAG_DISABLE_DIRTY was one of these, at 0x100 against
        // fatstruc.h's 0x01, and it cost a BUGCHECK 0x50 on arm64 through an infinite
        // recursion whose guard could never fire. MISMATCH is a defect; UNRESOLVED is
        // a review queue, so the baseline gates NEW only.
        Box::new(invented_constants::InventedConstants),
        // Its unlabelled sibling: a BARE `0x8003xxxxu32 as HRESULT` has no name to
        // resolve, so only the C function it translates can say it is wrong -- the
        // literal must be a value that function returns. ole32's storage32.rs carried
        // seven that were not (STG_E_TOOMANYOPENFILES for STG_E_READFAULT and
        // STG_E_WRITEFAULT, STG_E_INVALIDHANDLE for STG_E_INVALIDNAME, ...).
        Box::new(hresult_literals::HresultLiterals),
        // A C do-while's `continue` evaluates the condition; the translated `loop { ..;
        // if !(cond) { break; } }` jumps over it. Four shipped (an endless setup dialog
        // loop, a win32k use-after-free re-peek, a temp-name spin, a scrollbar that kept
        // tracking). The shape also fits a faithful `for (;;)`, so the baseline holds the
        // sites read against their C and found OK; a NEW one means: go read the C.
        // `(base as *mut PBYTE).offset(n)` steps in POINTER units: the C's `(PBYTE)base + n`
        // turned into 8n on 64-bit. oleaut32's RecordCopy read every field past offset 0
        // from the wrong address; win32k's 16bpp transparent blit wrote 8x past its target.
        Box::new(byteptr_stride::ByteptrStride),
        Box::new(marker_width::MarkerWidth),
        Box::new(procaddr_cconv::ProcAddrCconv),
        // A constant-true `if 0 == 0 { break; }` with statements after it: they are dead and
        // rustc is silent. scrrun's delete_folder stopped at its first directory entry and
        // DeleteFolder failed on every non-empty folder.
        Box::new(loop_const_exit::LoopConstExit),
        // An extern `swprintf(buf, count, fmt, ...)` without `#[link_name = "_snwprintf"]`:
        // the DLL's `swprintf` is the legacy (buf, fmt, ...), so the count becomes the format
        // pointer. fusion's GetCachePath faulted reading 0x104.
        Box::new(swprintf_iso_import::SwprintfIsoImport),
        // A win32k/user32 flag word (ulDirty_, DCXFlags, state, style, ...) masked with a raw
        // hex literal: a recalled number, invisible to verify_constants. DC_vPrepareDCsForBlit
        // tested DIRTY_TEXT as 0x8 (DIRTY_BACKGROUND) and SetPixel painted black.
        Box::new(flag_word_raw_hex::FlagWordRawHex),
        // A translation the model abandoned partway, recognised by its own narration ("I give
        // up", "Let me just use the anchor's code"): kernel32's NLS_EnumCalendarInfo shipped
        // that way with an exitless loop, and every EnumCalendarInfo call hung.
        Box::new(abandoned_translation::AbandonedTranslation),
        // HEAP_ZERO_MEMORY handed to GlobalAlloc: not a GMEM_ flag, so GlobalAlloc refuses it
        // outright. oleaut32's create_stream did this and no picture ever loaded from a file.
        Box::new(gmem_flags::GmemFlags),
        // A C assignment translated as a nested `let _x`: the underscore hides the unused
        // binding and the outer variable keeps its old value. freeldr reported 0 BIOS disks.
        Box::new(let_shadow::LetShadow),
        // `size_of_val(&p)` on a raw pointer measures the pointer, not the C's `sizeof(*p)`:
        // wow64's AFD select marshaller under-allocated by half and overran the 64-bit heap.
        Box::new(sizeof_pointer::SizeofPointer),
        // A C `extern` variable re-defined as a private static in a second module: wow64's
        // BTCpuSetContext copy stayed None and every i386 guest died after its loader.
        Box::new(extern_copy::ExternCopy),
        // A C bitfield reached by bit index (`_bitfield_1.set(0, 1, v)`) instead of bindgen's named
        // accessor: atapi passed a page code as the width (a panic), the ARM3 session code swapped
        // Initialized and DeletePending at all four sites.
        Box::new(raw_bitfield::RawBitfield),
        // A const named after a winerror.h code whose value is another code's. oleaut32's
        // TYPE_E_CANTLOADLIBRARY held TYPE_E_AMBIGUOUSNAME's value; nothing else judges a
        // const whose comment does not admit a guess.
        Box::new(winerror_consts::WinerrorConsts),
        // C `case A|B:` is one label, the bitwise OR; the same text in a Rust arm is an
        // or-pattern matching EITHER. comctl32's TREEVIEW_SelectItem shipped it.
        Box::new(case_bitor_pattern::CaseBitorPattern),
        // A wine/list.h walk lowered to start AT the head it stops at runs zero times: rpcss's
        // running-object table never found a registered object (2026-10-11).
        Box::new(list_walk_from_head::ListWalkFromHead),
        // Its sibling: a wine/list.h LIST_FOR_EACH_ENTRY lowered to a raw-entry walk leaves the
        // cursor at the LAST element, not the head, when nothing broke, so a following
        // list_add_before inserts out of order (rtl-threadpool's timer re-arm, 2026-10-17).
        Box::new(list_walk_cursor_after_loop::ListWalkCursorAfterLoop),
        Box::new(dowhile_continue::DowhileContinue),
        // The type-level sibling of the above, and the reason it exists is that a width
        // disagreement does not merely compare wrong, it CORRUPTS MEMORY. fastfat's VBO
        // (task #46) was `ULONG32` in the generated islands, `LARGE_INTEGER` in dirsup.rs
        // and `u64` in dirctrl.rs, so FatLocateDirent stored 8 bytes through an out-param
        // three callers backed with a `u32` stack local — 4 bytes of the caller's frame,
        // on every file open, on the arch that boots FAT. Nothing else was positioned to
        // see it: every single-arch build is green because each file is internally
        // consistent, and verify_c_signatures compared `PVBO` against `*mut VBO` and found
        // the NAMES agreeing. Only a whole-tree read catches it. Resolves aliases to a
        // width and reports only two KNOWN widths in one arch bucket; unresolvable RHS and
        // `#[cfg]`-gated pairs are skipped rather than guessed at (§9.113b's lesson).
        // The oracle-FREE sibling of scan_inline_flag_literals: rustconv keeps the
        // original C as trailing comments, so `X &= ~NAME` in the C with no live
        // `!NAME` is a mask this file said it would apply and then didn't. Needs no
        // header and no C build — a `verify_constants` catalog miss cannot hide a
        // finding, which is how the 18 of 2026-07-24 hid. It found E21 unprompted
        // (NtOpenKey masked 0x0100 where the C masks KEY_WOW64_RES = 0x0300 → every
        // KEY_WOW64_32KEY open in the OS returned ACCESS_DENIED), i386
        // KeFlushCurrentTb having lost its whole CR4.PGE branch, and then four wrong
        // HIVE_* bits in config-rust where CmUnloadKey set 0x40 while CmpParseKey
        // tested 0x4 — a guard against touching an unloading hive that could not fire.
        // Baseline holds the DROPPED/OPENCODED residue (a dropped mask is often a
        // deliberate reimplementation); MISMATCH is currently ZERO tree-wide and a new
        // one is a value bug by construction. `--self-test` proves it still detects
        // all four historical bugs — run it if you touch the patterns.
        Box::new(mask_drift::MaskDrift),
        // Same oracle, opposite question: not "did the Rust contradict its C" but
        // "did it stay silent where its C spoke". Upstream prints on nearly every
        // kernel failure path and ~90% of those were dropped in translation, so a
        // failure reports NOTHING on serial — `CmpLinkKeyToHive` losing all three of
        // its DPRINT1s cost the \\REGISTRY casing hunt two build+boot cycles. Only
        // the macros upstream ACTUALLY emits on a default build count (DPRINT1,
        // DbgPrint*, wine ERR/FIXME); DPRINT/TRACE/WARN are excluded on purpose. The
        // baseline holds the backlog and is burned down subsystem by subsystem; a NEW
        // row means a translation landed a failure path the OS cannot report. NOOP is
        // the sharp one — a debug macro lowered to an out-of-line empty `fn`, which
        // AGENTS.md forbids outright because it is also an ABI-mismatch uncloaker.
        Box::new(dropped_prints::DroppedPrints),
        // The same oracle as scan_dropped_prints, opposite stakes: not "did it stay silent
        // where its C spoke" but "did it dereference a user pointer where its C validated
        // one". A dropped print costs a debugging cycle; a dropped probe is a security bug,
        // and under DUMMY_PSEH there is no SEH to contain it. NtSetValueKey (#79) shipped a
        // bare `Status = STATUS_SUCCESS;` where ProbeForRead belongs and copied straight off
        // the caller's raw pointer -- so a Data pointing into KERNEL SPACE was copied into a
        // registry value the same unprivileged caller reads back with NtQueryValueKey.
        // Nothing else is positioned to see it: the raw-pointer deref is ordinary correct
        // code in any other context, and only the commented-out C saying "I probed this
        // first" makes it a bug, so rustc, the build and the boot are all silent. Every
        // remaining row is an Nt* syscall entry point. ALL is the high-confidence kind;
        // PARTIAL is advisory (the C often probes a struct field-by-field where the Rust
        // probes the buffer once). A false positive is settled by FOLLOWING THE POINTER to
        // the caller -- a callee whose buffer was already captured into pool is genuinely
        // safe -- and then suppressed with that reason via `nolint: dropped-probe`.
        Box::new(dropped_probes::DroppedProbes),
        // The COHAB-FLIP half of the dropped-handler class, which scan_dropped_probes above
        // structurally cannot see. That one reads the commented-out C rustconv leaves inline in
        // the same .rs, so it needs both sides in one file. A cohab flip puts them in two: the
        // .c stays on disk, gets commented out of the CMake source list, and a separate .rs
        // takes over under #[no_mangle]. lpc-rust was the proof -- zero inline C, zero _SEH2
        // text, and six files in which every ProbeForRead/Write had lost its _SEH2_EXCEPT, so
        // any unprivileged process passing a bad pointer to NtReplyPort/NtRequestPort/
        // NtSecureConnectPort/NtAcceptConnectPort bugchecked the kernel.
        //
        // Gated at ZERO rather than against a baseline, because the class was driven to zero
        // when it was found; a baseline here would be a place for the next one to hide. The
        // lower-confidence pairs (basename-only, or C still compiled) are printed to stderr and
        // deliberately NOT gated -- basename matching pairs fastfat/create.c with
        // lpc-rust/create.rs, and a human has to read those.
        // A local or parameter the C declares as a pointer TYPEDEF (`PFILEPATHS_W x`) that the
        // Rust declares one level deeper (`x: *mut PFILEPATHS_W`), then reads `(*(*x)).Field` --
        // the struct's first field taken as its address. usetup shipped five (every keypress
        // and copy-progress message read garbage); rustconv's purchase audit now rejects the
        // shape in a new body, and this holds the bodies already in the tree to the same check.
        // Gated at ZERO: the sweep that introduced it found two (pcix, ramdisk), both fixed.
        Box::new(ptr_typedef_indirection::PtrTypedefIndirection),
        Box::new(dropped_seh_pairs::DroppedSehPairs),
        // The KEPT-probe half: the probe is still there, but it is the RAISING one. The C
        // catches it in a _SEH2_EXCEPT; with DUMMY_PSEH nothing does, so one bad pointer
        // from user mode is BUGCHECK 0x1E. About 160 such calls (ProbeForRead/Write and the
        // typed probe.h helpers) were converted to ntkrnl_sys::probe's Result probes on
        // 2026-10-04. Gated at ZERO for the same reason as the pairs scanner above.
        Box::new(raising_probes::RaisingProbes),
        // The access AFTER the probe: an Nt* syscall that loads or stores through its
        // caller's pointer with a plain deref or copy. The probe proves where the buffer
        // is, never that it stays mapped, and without SEH a fault there is a bugcheck any
        // process can trigger. Gated against a BASELINE, not zero: the scanner cannot tell
        // a kernel-mode-only branch from a user one, and the inherited rows are owed work
        // (vibeos-roadmap "Kernel user-pointer probes"). A NEW row fails.
        Box::new(raw_user_access::RawUserAccess),
        // The SAME user address read twice (a TOCTOU double-fetch): one snapshot validates
        // a size and a second, re-read snapshot sizes the copy, so on SMP a thread on
        // another CPU changes the value in between. Gated against a BASELINE of reviewed
        // two-stage reads (header then body) and one owed low-severity case; a NEW row —
        // a fresh same-source pair reachable on one control-flow path — fails.
        Box::new(double_fetch::DoubleFetch),
        // A user pointer validated by a NON-raising range probe (SafeProbeForRead /
        // SafeProbeForWrite, or a crate's Ks* mirror) and then dereferenced RAW. The probe
        // proves the range, never that the page stays mapped, so under DUMMY_PSEH a raw
        // touch after it is an any-process BUGCHECK 0x1E where the C's _SEH2_TRY returned a
        // status (NtUserScrollDC / NtUserSetSysColors / NtGdiGetDIBits were this). The class
        // was driven to zero, so this gates at ZERO (empty baseline): a baseline would be a
        // place for the next one to hide.
        Box::new(safe_probe_deref::SafeProbeDeref),
        // The same NOOP shape scan_dropped_prints finds, but keyed on a property of the CRATE
        // ("you already define this as a macro_rules!") instead of a hardcoded print list — so it
        // covers the names that emit nothing and were therefore outside every scanner here.
        // UNREFERENCED_PARAMETER was one: shell32-rust had the correct #[macro_export] macro in
        // win32.rs and two modules carried an empty `fn` shadow anyway, because both are declared
        // BEFORE win32 in lib.rs and macro_rules! textual scoping only runs forward. The baseline
        // is EMPTY (driven to zero 2026-10-09, tools/fn_call_to_macro.py), so this gates at zero.
        Box::new(macro_fn_shadow::MacroFnShadow),
        Box::new(type_alias_contradictions::TypeAliasContradictions),
        // msvcrt's printf `...` entry points are the one part of the family that cannot be
        // Rust (stable has no va_start), so they are a hand transcription of wcs.c's shells
        // in their own TU — their own TU because left in wcs.c clang keeps inlining wcs.c's
        // C engine into them and the flip is silently undone. Nothing can grade them by
        // execution: msvcrt's printf plumbing is only coherent where a va_list IS a pointer,
        // which no SysV host is (see the scanner's header). So the transcription is checked
        // at the source, and every tolerated rewrite is proven from wcs.c's own forwarders.
        // Baseline is EMPTY and must stay so — a finding here is a live printf bug.
        Box::new(varargs_shim_parity::VarargsShimParity),
        // Hand-encoded UTF-16 string literals decoded against their `// L"..."` intent
        // comment. The SERVICES_KEY class (2026-07-10): `static X: [u16; 33]` sized by
        // hand, one element short, silently dropped the last character -> services-rust
        // opened `...\Service` and every registration failed ERROR_FILE_NOT_FOUND. rustc
        // cannot see it (the array is well-formed at any length) and the comment above it
        // says the RIGHT string, so review slides off. Baseline is EMPTY — the one real
        // survivor (hal kdpci KEY_NAME, truncated AND dead) is deleted; this keeps it at 0.
        Box::new(wide_literals::WideLiterals),
        // Dangling pointers to transmute temporaries: `let p = transmute::<[u8;N],
        // [u16;M]>(x).as_ptr()` (or the same as a struct field) — a rustconv artifact
        // where C's stack-backed WCHAR[] became a storageless temporary, so the stored
        // pointer dangles the instant the statement ends. Confirmed real 2026-07-12
        // (disk-rust symbolic-link printf fmt; lsasrv RTL_QUERY_REGISTRY_TABLE Name).
        // Baseline is EMPTY — the class is fully fixed; this gate keeps it at zero.
        Box::new(dangling_transmute::DanglingTransmute),
        // Pointer arithmetic on a struct field bindgen typed as an OPAQUE 1-byte stub
        // steps one byte per element whatever the code casts to afterwards. consrv's
        // handle table overlapped its entries this way and crashed csrss on the first
        // console close (BUGCHECK 0xF4). Baseline EMPTY.
        Box::new(opaque_ptr_arith::OpaquePtrArith),
        // A Rust-ABI fn transmuted into a C callback slot (`transmute(f as *const ())`)
        // erases the ABI rustc would otherwise check. It works by accident on
        // amd64/arm64 and breaks on i386: consrv's GuiVtbl (22 of 25 slots) killed
        // csrss with BUGCHECK 0xF4 on the first i386 GUI console. Baseline EMPTY.
        Box::new(fnptr_abi_transmute::FnptrAbiTransmute),
        // A bare cdecl i386 symbol ALIASED (`.set _X, _X@N`) onto a stdcall body: links,
        // then every cdecl call pops the arguments twice. fastfat's DriverEntry drifted
        // ESP by 8 and returned into its caller's stack (BUGCHECK 0x1E) the first time a
        // FAT volume loaded it on i386. Only @0 is sound. Baseline EMPTY.
        Box::new(cdecl_alias::CdeclAlias),
        // A C byte count (RtlCopyMemory) kept as the ELEMENT count of a u16-typed
        // core::ptr::copy moves twice the bytes. fastfat's FatQueryDirectory copied
        // every long name at double length and faulted on arm64 once winsxs names
        // were long enough (BUGCHECK 0x50 at smss); mountmgr and the registry value
        // cache had the same shape. Baseline EMPTY.
        Box::new(wide_byte_copy::WideByteCopy),
        // Its general form: the byte count kept as the element count of a copy typed as a
        // STRUCT, often through `as *const _`. partmgr's IOCTL_DISK_GET_DRIVE_LAYOUT_EX copied
        // size * 192 bytes into the caller's buffer; diskpart's first query bugchecked 0x19
        // (found by the modrun payload). Baseline EMPTY.
        Box::new(typed_byte_copy::TypedByteCopy),
        // A C `goto` translated as `'x: { break 'x; }` -- a block that jumps to its own end, so
        // control falls into the code the C skipped. setuplib's ParseArcName did it for
        // `ramdisk(0)` and no ramdisk ARC path resolved (found by the modrun payload). Baseline:
        // the 23 sites found 2026-10-07, each a vestige or a live bug still to be read.
        Box::new(noop_goto::NoopGoto),
        // A `#[no_mangle]` printf whose parameters end at the format: it cannot read its
        // arguments, so it prints the format verbatim or nothing. freeldr's RtlStringCbPrintfW
        // registered every bootcd driver as "%S\\%S" and panicked the setup loader; classpnp's
        // pair left DEVICEMAP's key path empty. Baseline: none.
        Box::new(formatless_printf::FormatlessPrintf),
        // `(p as *mut u8).add(1)` for the C's `(PUCHAR)(p + 1)`: one byte instead of one
        // struct. usetup's cabinet reader read its folder table from inside the header (the
        // install smoke's first file copy faulted), and setuplib/recyclebin had it too.
        // Baseline: the four sites where `p` really is a byte pointer, each read against its C.
        Box::new(byte_step_one::ByteStepOne),
        // A guest handle widened by zero-extension in a WoW64 thunk: HWND_MESSAGE (-3) became
        // 0xFFFFFFFD and every 32-bit message-only window, so every 32-bit COM apartment, failed
        // (NtUserCreateWindowEx, appstorm32 on amd64). Gated at zero.
        Box::new(wow64_handle_zext::Wow64HandleZext),
        // `x < 0 as DWORD`: C's FAILED() on an HRESULT kept in a DWORD, translated without the
        // signed cast, so the test is constant and the failure path never runs. shlwapi's
        // UrlGetPartA shipped it (82 Wine url-suite failures the C does not have); rustc's
        // unused_comparisons misses it because the cast hides the literal. Gated at zero.
        Box::new(unsigned_vs_zero::UnsignedVsZero),
        // `V_DISPATCH!(v) as *mut *mut c_void` for the C's `(void**)&V_DISPATCH(v)`: the VARIANT
        // accessor's VALUE passed as an out-pointer. oleacc's Client_EnumVARIANT_Next corrupted
        // the heap that way (the callee stored its interface through garbage). Gated at zero.
        // A crate root's `#[allow(non_snake_case, ..)]` written OUTER binds to the next `extern
        // crate`/`use` and allows nothing (version-rust: 248 warnings). Gated at zero.
        Box::new(inert_crate_allow::InertCrateAllow),
        // `feature = "kernel"` in an rtl crate is the export surface, which ntdll also links, so a
        // `not(kernel)` user-mode path never shipped (rtl-sync's SRW wait). Kernel mode is `ntoskrnl`.
        Box::new(kernel_feature_mode::KernelFeatureMode),
        // An off debug macro written `($($t:tt)*) => {{}}` compiles none of its arguments, so they
        // rot (65 stale calls behind one shared TRACE). Off forms forward to DBG_TYPECHECK.
        Box::new(swallowing_debug_macro::SwallowingDebugMacro),
        // debug.h's UNIMPLEMENTED PRINTS under DBG=1 (and serialui's returns). 308 scaffolded
        // preludes made it expand to nothing, and nine sites were `unimplemented!()`, which
        // PANICS (usbaudio's unknown-descriptor path, three Cc entry points). Baseline: owed.
        Box::new(silent_unimplemented::SilentUnimplemented),
        // A Rust enum read from memory Rust does not control (an extern fn's parameter, an
        // import's result, a #[repr(C)] field, a transmute): an unlisted value is UB and
        // rustc deletes the default arm. kernel32 FindClose lost ERROR_INVALID_HANDLE
        // that way (2026-12-13). Baseline-ratcheted.
        Box::new(foreign_enum::ForeignEnum),
        // `#[export_name = "\u{1}..."]` compiles at O0 and is dropped from O1 up: framedyn's
        // seven i386 stdcall exports vanished (2026-12-13). Definitions only; link_name
        // imports are fine. Gated at zero.
        Box::new(export_name_prefix::ExportNamePrefix),
        // A hand-written UNICODE_STRING length that disagrees with its constant string names a
        // different object, silently: sixteen were wrong (2026-12-23). Gated at zero.
        Box::new(string_length::StringLength),
        // Per-crate unsafe fns + outermost unsafe blocks outside unsafe fns may only go
        // down (counts in tools/lint-baseline/unsafe_surface_counts.txt). The metric is
        // neutral to an unsafe_op_in_unsafe_fn rollout.
        Box::new(unsafe_surface::UnsafeSurface),
        // A flipped TU whose C twin is nowhere to be read: the ~42 rules that compare with the
        // C would pass with nothing to check once flipped C is deleted.
        Box::new(missing_c_twin::MissingCTwin),
        // An inline `const { assert!(..) }` (or an associated `const X: () = assert!`) is
        // evaluated only by codegen, so `cargo check` passed guards that failed at the cell
        // link (win32macros' format guard, batch 363) or never fired at all in a generic fn
        // (atl_rust's class_info_ptr, which missed CWndClassInfo's ANSI/UNICODE drift).
        // `const _: () = assert!(..);` items are checked. Baseline: owed.
        Box::new(unchecked_const_assert::UncheckedConstAssert),
        Box::new(variant_outptr::VariantOutptr),
        // `(*(x as *mut PFOO).read()).F` for the C's `((PFOO)x)->F`: the cast form of
        // scan_ptr_typedef_indirection. usetup's unattended language lookup used L"0000" as a
        // pointer and the bootcd's smss.exe died (0x71). Gated at zero.
        Box::new(ptr_typedef_cast_read::PtrTypedefCastRead),
        // A bare integer where a FILE_INFORMATION_CLASS belongs. Mm extended files with class 2
        // (FileFullDirectoryInformation) instead of FileEndOfFileInformation (20), so setup's
        // cabinet extraction lost 964 files; apphelp passed 0. Gated at zero.
        Box::new(info_class_literals::InfoClassLiterals),
        // A Rust `const` re-declaring a C `#define` with a different value (native Rust rule,
        // tools/vibeos-lint/src/rules/shadowed_c_define.rs). balmgr's THREAD_BOOST_PRIORITY was an
        // invented 23 for the C's 15 and boosted starved threads into the realtime range. The
        // baseline is the triage queue; new findings fail.
        Box::new(shadowed_c_define::ShadowedCDefine),
        // A C RtlMoveMemory/memmove translated as copy_nonoverlapping (native Rust rule,
        // tools/vibeos-lint/src/rules/move_vs_nonoverlapping.rs): memcpy on overlapping ranges.
        // classpnp's ClassReadDriveCapacity shifted READ_CAPACITY_DATA inside its own _EX this way.
        // The baseline is the triage queue (disjoint copies); new findings fail.
        Box::new(move_vs_nonoverlapping::MoveVsNonoverlapping),
        // A local RtlCopyMemory/CopyMemory helper built on copy_nonoverlapping (native Rust rule,
        // tools/vibeos-lint/src/rules/copy_helper_nonoverlapping.rs): C callers alias buffers that
        // memcpy survives, and the Rust UB check panics. win32k's identity-XFORM point copy BSODed
        // amd64 from user mode this way. Baseline empty; any new helper of this shape fails.
        Box::new(copy_helper_nonoverlapping::CopyHelperNonoverlapping),
        // Every string in an RPC reply has a block of its own (native Rust rule,
        // tools/vibeos-lint/src/rules/rpc_own_blocks.rs). Baseline empty.
        Box::new(rpc_own_blocks::RpcOwnBlocks),
        // A std copy that checks its pointers inside a try_except body (native Rust rule,
        // tools/vibeos-lint/src/rules/checked_copy_in_try.rs): copies from caller memory must
        // fault inside the handler. Baseline empty.
        Box::new(checked_copy_in_try::CheckedCopyInTry),
        // A crate defining its own rust_eh_personality (native Rust rule,
        // tools/vibeos-lint/src/rules/own_eh_personality.rs): the exception dispatcher uses its
        // return value, and 691 empty copies returned garbage. Baseline empty.
        Box::new(own_eh_personality::OwnEhPersonality),
        // A translated ASSERT whose condition is the NEGATION of its C twin's (native Rust rule,
        // tools/vibeos-lint/src/rules/assert_negated_vs_c.rs). fastfat's FatCommonRead wrapped the
        // C's VerifyThread assert in `!( )`, so it fired on every legitimate I/O failure once armed.
        Box::new(assert_negated_vs_c::AssertNegatedVsC),
        // A size_of::<X>() where the same-module C twin sizes a different type (native Rust rule,
        // tools/vibeos-lint/src/rules/sizeof_vs_c.rs). crypt32's CRYPT_CopyChainToElement sized the
        // embedded CERT_CHAIN_CONTEXT for a CertificateChain: a heap overrun.
        Box::new(sizeof_vs_c::SizeofVsC),
        // A GUID name its C twin's TU #defines to ANOTHER GUID via an included header (native Rust
        // rule, tools/vibeos-lint/src/rules/guid_alias_vs_c.rs). msxml3's main.c includes msxml2.h,
        // whose `#define CLSID_DOMDocument CLSID_DOMDocument2` the port ignored.
        Box::new(guid_alias_vs_c::GuidAliasVsC),
        // HRESULT_FROM_WIN32 must evaluate its argument once (native Rust rule,
        // tools/vibeos-lint/src/rules/hresult_multi_eval.rs): a call through the constant-context
        // __HRESULT_FROM_WIN32 macro, or a per-crate Rust lowering that repeats its argument.
        Box::new(hresult_multi_eval::HresultMultiEval),
        // An enum with a negative value and one above INT_MAX, which clang makes 64 bits wide
        // (native Rust rule, tools/vibeos-lint/src/rules/wide_enum.rs): wingdi.h's grew
        // DISPLAYCONFIG_PATH_INFO to 88 bytes, and user32 refused its own adapter ids.
        Box::new(wide_enum::WideEnum),
        // A `while` comparison over locals the body never changes (native Rust rule,
        // tools/vibeos-lint/src/rules/loop_invariant_cond.rs): strmbase's
        // enum_media_types_Next lost C's `++i` and hung the quartz winetests.
        Box::new(loop_invariant_cond::LoopInvariantCond),
        // A ==/!= against a different named constant than the C twin's (native Rust rule,
        // tools/vibeos-lint/src/rules/compare_const_vs_c.rs): crypt32's CertAddStoreToCollection
        // compared the store type with E_INVALIDARG for StoreTypeCollection.
        Box::new(compare_const_vs_c::CompareConstVsC),
        // A bare number assigned or compared where the C twin names a constant of another value
        // (native Rust rule, tools/vibeos-lint/src/rules/assign_literal_vs_c.rs): PspExitThread
        // sent LPC type 4 for LPC_CLIENT_DIED, 6, and csrss kept every ended thread.
        Box::new(assign_literal_vs_c::AssignLiteralVsC),
        // A bare mask that is none of the bits the C twin uses on that field (native Rust rule,
        // tools/vibeos-lint/src/rules/mask_vs_c.rs): PspDeleteProcess tested CreateReported for
        // HasAddressSpace, FsRtlCheckOplock IRP_NOCACHE for IRP_PAGING_IO.
        Box::new(mask_vs_c::MaskVsC),
        // A C `case` the Rust's numeric match arms left out (native Rust rule,
        // tools/vibeos-lint/src/rules/case_vs_c.rs): ConsoleControlDispatcher took 6, shutdown, for
        // the last close.
        Box::new(case_vs_c::CaseVsC),
        // A DEVICE_OBJECT pointer cast to a device-extension type for the C's ->DeviceExtension
        // (native Rust rule, tools/vibeos-lint/src/rules/devobj_as_extension.rs): six classpnp sites
        // wrote the release-queue spinlock into the device object. Gated at zero.
        Box::new(devobj_as_extension::DevobjAsExtension),
        // A `// [guard-drop] <C release>` marker followed by more work before the guard's scope ends
        // (native Rust rule, tools/vibeos-lint/src/rules/guard_drop_late.rs): rmap.rs freed pool
        // under the PFN lock the C had released, an i386 SPECIALPOOL=* 0x0F. Gated at zero.
        Box::new(guard_drop_late::GuardDropLate),
        // A lock an RPC server takes with no termination handler to release it (native Rust rule,
        // tools/vibeos-lint/src/rules/rpc_unguarded_lock.rs): rpcrt4 swallows the fault and drops
        // the frame, so services and samsrv kept their database locks and every later caller hung.
        Box::new(rpc_unguarded_lock::RpcUnguardedLock),
        // KeQuerySystemTime expanded as a typed u64 read of KUSER_SHARED_DATA.SystemTime (+0x14,
        // 4-aligned), or through an invented zeroed `SharedSystemTime` global (native Rust rule,
        // tools/vibeos-lint/src/rules/shared_system_time.rs). Armed usb/ksecdd bugchecked on it.
        Box::new(shared_system_time::SharedSystemTime),
        // A `static mut` LIST_ENTRY / SINGLE_LIST_ENTRY head mutated with no lock in the function
        // or in any in-crate caller (native Rust rule, tools/vibeos-lint/src/rules/
        // unlocked_static_list.rs): pnpmgr's unlocked PnP event queue, the arm64 SMP 0x19.
        Box::new(unlocked_static_list::UnlockedStaticList),
        // An INF RegisterDlls entry naming a DLL some arch's install media does not carry (native
        // Rust rule, tools/vibeos-lint/src/rules/scan_inf_unbuilt_dlls.rs). Setup's LoadLibrary then
        // puts up a modal box and an unattended install hangs: syssetup.inf's uiautomationcore.dll
        // after the 2026-10 upstream merge hung every install-smoke on the Finishing page.
        Box::new(scan_inf_unbuilt_dlls::ScanInfUnbuiltDlls),
        // A registry key with a non-ASCII name in an INF: mkhive and the kernel sort it differently.
        Box::new(scan_inf_reg_names::ScanInfRegNames),
        // A named constant cast to a type too narrow for it: rustc's overflow lint covers
        // literals only. disk.sys set SRB_CLASS_FLAGS_PERSISTANT `as USHORT` (= 0), classpnp freed
        // an SRB inside the device extension, 0xC2 on the first flush. Gated at zero.
        Box::new(const_narrowing_cast::ConstNarrowingCast),
        // A statement a bulk edit folded into a trailing comment: `{ // DPRINT removed return X; }`.
        // cmlib's HvLoadHive lost six of them and fell through on a file that was not a hive.
        // Gated at zero.
        Box::new(comment_swallowed_code::CommentSwallowedCode),
        // A call passing a different local than its own C at the same call (k-th call of a callee,
        // same arity). userenv's InitializeProfiles loaded the profiles path into the buffer it
        // then expanded an empty string over: GUI setup stopped at "InitializeProfiles() failed".
        // Baseline: reviewed look-alikes (renamed buffers, an inlined Status, a deliberate WDF fix).
        Box::new(call_arg_swap::CallArgSwap),
        // A narrow b"..." passed where the file's own C passes L"...". kernel32's FindFirstFileExW
        // compared its UTF-16 pattern with b"*.*", never shortened it, and "*.*" stopped matching
        // "." and "..": FindFirstFileW failed on every empty directory. Gated at zero.
        Box::new(narrow_vs_wide_literal::NarrowVsWideLiteral),
        // A re-ported mm.h section-segment-entry helper (`IS_DIRTY_SSE` & co.) evaluated against
        // the macro on sample entries. ntkrnl-sys's IS_DIRTY_SSE tested a share-count bit, so
        // MiShutdownSystem looped forever and the install never rebooted. Gated at zero.
        Box::new(sse_helpers::SseHelpers),
        // A location read right after InterlockedExchange*(P, 0) cleared it, instead of the
        // returned old value. i386/amd64 MmDeleteVirtualMapping lost every PTE dirty bit that way:
        // mapped-file writes never reached the disk. Gated at zero.
        Box::new(read_after_clear::ReadAfterClear),
        // A kernel object initialized through MaybeUninit::as_mut_ptr() and then moved out with
        // assume_init(): its self-pointing list heads still name the old slot. IoShutdownSystem's
        // event did it (0x109 at the end of every install). Gated at zero.
        Box::new(init_then_move::InitThenMove),
        // CONTAINING_RECORD with the field passed as a null pointer: offset 0, right only for a
        // first field. po's volume flush took the LAST field that way (0x1E at setup's reboot).
        // Gated at zero.
        Box::new(containing_record_null::ContainingRecordNull),
        // A call passing a number where the C kept in the same file passes a named constant.
        // CmLoadKey passed check flag 1 for CM_CHECK_REGISTRY_PURGE_VOLATILES (2): every NtLoadKey
        // of a hive file failed REGISTRY_CORRUPT. Its first sweep also found win32k's GDI reuse
        // counter, cdrom's media-change IOCTL, desk/netapi32/userenv arguments. Baseline: the
        // pool-tag pairs (allocated and freed with the same tag) and the UNRESOLVED names.
        Box::new(call_literal_vs_c::CallLiteralVsC),
        // A binding generator whose flags come from a C file that is gone: three could not run
        // when a header change needed them (2026-12-25).
        Box::new(generator_inputs::GeneratorInputs),
        // A struct the C declares under pshpack that its Rust port lays out unpacked. diskpart read
        // the MBR magic from past the sector (no disk looked partitioned); setuplib's boot sectors
        // shifted every BPB field. Baseline: freeldr's PNP_DOCK_INFO and ACPI_BIOS_DATA, whose
        // field offsets are identical either way (only trailing padding differs).
        Box::new(pack_drift::PackDrift),
        // A typedef the C aligns (`typedef __ALIGNED(16) struct _FOO`) whose Rust type has no such
        // `repr(align)`: bindgen drops it. EX_PUSH_LOCK_WAIT_BLOCK, and the 32-bit hang of its
        // user-mode sibling (2026-12-25).
        Box::new(typedef_align::TypedefAlign),
        // A hand-written prelude `const` (outside the port's generated blocks) whose value is not
        // what the module's own C compiles to, asked of clang under the TU's real compile command
        // on every built arch, modulo the declared width. The facts seal and `port macros` only
        // see names the crate can NOT resolve, and scan_const_vs_island only sees the bindgen
        // island (no `_HRESULT_TYPEDEF_(...)` macros), so the winhttp/uxtheme/winmm ports'
        // transcribed S_OK/E_*/FOURCC_*/MEVT_* had no anchor (2026-12-05) -- the class of the 61
        // invented stop codes and msvcrt's permuted `_tzset`. Pointer/struct/GUID values clang
        // cannot make integers of are LISTED (`const-vs-clang unevaluable:`), never failed.
        // Deferred: reads build-<arch>/compile_commands.json (amd64 required).
        Box::new(const_vs_clang::ConstVsClang),
        // A hand-written `#[repr(C)]` struct/union whose size or field offsets differ from the
        // same-named C record in the module's own TUs: clang's sizeof/offsetof through the
        // const_vs_clang probe, against rustc's own size_of/offset_of! in a mirrored scratch
        // crate (stable; private types included). scan_pack_drift only sees a LOST pack and
        // hand-written structs are not island-checked, so upstream-sync checked oleaut32's 16
        // SLTG structs by hand (2026-12-06). No C record / generic / bit-field / anonymous
        // member: LISTED (`struct-vs-clang unevaluable:` / `no-c-match:`), never failed. A type
        // it should compare and could not (either side does not compile) IS a finding, and a
        // build.ninja older than its CMake inputs is an error.
        // Deferred: reads build-<arch>/compile_commands.json and runs cargo check per arch.
        Box::new(struct_vs_clang::StructVsClang),
        // An integer literal labelled with a constant's name (`= 0x4D014; // IOCTL_SCSI_EXECUTE_IN`,
        // `0 /* SRB_SIMPLE_TAG_REQUEST */`) whose value is not that name's value in the module's
        // own C, probed like scan_const_vs_clang. The model RECALLS famous values and the comment
        // then certifies the wrong number: cdrom-rust's autorun sent IOCTL_SCSI_EXECUTE_IN as
        // 0x4D014 (0x1B0011), usbhub3 had WdfExecutionLevelPassive = 1 (2) (2026-12-08). No seal
        // sees it: the name is in a comment. Names the C does not declare are only counted.
        // Deferred: reads build-<arch>/compile_commands.json (amd64 required).
        Box::new(comment_named_literals::CommentNamedLiterals),
        // A UTF-16 literal spelled as a byte string (`b"L\0i\0b\0..."`) and cast to a wide
        // pointer has alignment 1; any link change can move it to an odd address, which
        // ProbeForRead(.., sizeof(WCHAR)) rejects. ws2_32's L"LibraryPath" did exactly that
        // when msvcrtex became Rust and bugchecked i386 (0x1E). Baseline EMPTY: use
        // win32macros_rust::wide_bytes!.
        Box::new(unaligned_wide::UnalignedWide),
        // The WoW64 win32k thunk table must be indexed by the GUEST's (i386) syscall
        // numbers, not the host's. w32ksvc32.h gates NtUserSetWindowLongPtr on
        // `#ifdef _WIN64`, so parsing it as flat text on a 64-bit host shifts every
        // service number after it by one — 195 syscalls silently misrouted onto their
        // neighbours (no fault: the signatures are plausible, the calls just do the
        // wrong thing). x86 Doom's ShowWindow became ShowScrollBar. Field manual
        // §9.71. This compares the generated table against the REAL i386 stubs
        // disassembled out of the built user32/gdi32 — hard fail on any divergence.
        Box::new(verify_svc_numbering::VerifySvcNumbering),
        // The WoW64 flat-thunk blind spot. wow64gen types its thunks from the
        // .spec, which says only "this arg is a pointer" — never what it points AT.
        // When the real prototype takes a pointer to a payload whose 32- and 64-bit
        // layouts differ, the generated FLAT thunk hands 64-bit win32k the guest's
        // 32-bit struct and the kernel reads it with 64-bit eyes. Because such a
        // call is never flagged NEEDS_MANUAL, `marshalgen report` cannot see it —
        // so the class was found three times the expensive way instead, each as a
        // live BUGCHECK 0x1E from a garbage UNICODE_STRING.Buffer (E6 GetAtomName /
        // GetClassName, E8 UnregisterClass, E9 FindWindowEx), plus E7's HWND-array
        // heap overrun. `marshalgen audit` cross-checks every LIVE flat thunk in
        // the generated table against its real header prototype using clang's own
        // 32/64 record layouts, so a new one is caught at build time instead of by
        // the next applet to call it. Baseline gates NEW.
        //
        // The table is derived from CHECKED-IN sources (.spec + sysfuncs.h + the
        // manual lists), NOT from build-*/...gen.c, so this baseline is portable
        // across worktrees; the built artifact is cross-checked and a divergence
        // HARD FAILS as "stale build dir". That is not defensive coding: reading the
        // artifact directly made a stale build re-report 33 already-FIXED syscalls,
        // and another lane re-blessed them into the baseline as accepted debt
        // (field manual §9.115a). A lint whose output gets committed must be a pure
        // function of committed state.
        Box::new(marshalgen_audit::MarshalgenAudit),
        // Same-crate extern-decl vs #[no_mangle]-def calling-convention drift: UB
        // that LLVM resolves by silently DELETING the calling branch on i386 (no
        // ud2, no link error — the desktop-icons U32AccelCacheLock bug, field
        // manual §9.30). Stock (~330, mostly driver crates) is the burn-down
        // queue; baseline gates NEW only.
        Box::new(cc_mismatch::CcMismatch),
        // A Windows-called entry point (DllMain, the COM server exports, CPlApplet, DriverEntry)
        // defined with a convention other than WINAPI. Neither cc scanner sees it: nothing in the
        // crate declares DllMain, and nothing imports it by a decorated name. On i386 an
        // `extern "C"` DllMain defines `_DllMain` while the CRT calls `_DllMain@12`, so the link
        // silently binds crt-startup's default and the module's own DllMain never runs
        // (wshtcpip shipped that way; sendmail/mydocs came back from translation with it).
        // Baseline is EMPTY.
        // A Rust rule (tools/vibeos-lint/src/rules/entry_point_cc.rs).
        Box::new(entry_point_cc::EntryPointCc),
        // A cpp_app constructor hook (`__psp_init`, a storing `__init_vtables`) that no constructor
        // of its class calls: a hand-banked constructor that bypassed the generated prologue.
        // acppage's banked CLayerUIPropPage constructor predated `__psp_init`, so m_psp stayed
        // zeroed and AddPages added no page while returning S_OK; only modrun saw it.
        // Baseline is EMPTY. A Rust rule (tools/vibeos-lint/src/rules/uncalled_ctor_hook.rs).
        Box::new(uncalled_ctor_hook::UncalledCtorHook),
        // A payload probe calling `x->lpVtbl->M` on an interface mingw declares with
        // DECLARE_INTERFACE_, whose C vtable lacks IUnknown's slots: the call lands three slots
        // early. ntobjshex's probe called QueryInterface for GetIconLocation and the fault was
        // filed against the extension. Baseline is EMPTY. A Rust rule
        // (tools/vibeos-lint/src/rules/mingw_c_vtable.rs).
        Box::new(mingw_c_vtable::MingwCVtable),
        // A Rust function whose C twin catches with __except while the Rust catches nothing: the
        // DUMMY_PSEH-era port kept the try body and dropped the handler. PsSuspendThread's dropped
        // catch let a 128th SuspendThread bugcheck the kernel. The baseline IS the SEH quest's
        // inventory (docs/engineering/dummy-pseh-verdict.md); burn it down, never grow it.
        // A Rust rule (tools/vibeos-lint/src/rules/dead_seh_handlers.rs).
        Box::new(dead_seh_handlers::DeadSehHandlers),
        // A /proc/<pid> read guarded by `except FileNotFoundError` alone: a process reaped
        // between open() and read() raises ProcessLookupError (ESRCH) and crashes the "it is
        // gone" path. Hand-patched four times in one night before it became a rule. Baseline
        // is EMPTY. A Rust rule (tools/vibeos-lint/src/rules/proc_esrch.rs).
        Box::new(proc_esrch::ProcEsrch),
        // A Rust GUID literal the SDK's DEFINE_GUID gives a different value. stobject's model
        // wrote CGID_ShellServiceObject from memory, one digit off, and the tray never started.
        // A Rust rule (tools/vibeos-lint/src/rules/guid_values.rs).
        Box::new(guid_values::GuidValues),
        // `ptr::read` of an element an atl_rust container still owns: fontext's font cache was
        // freed under its readers. A Rust rule (tools/vibeos-lint/src/rules/container_ptr_read.rs).
        Box::new(container_ptr_read::ContainerPtrRead),
        // A min/max operand cast narrower than its declared type BEFORE the compare. CcZeroData
        // cut a LONGLONG length to ULONG, so a 4 GiB range was a 0-byte chunk and the loop spun
        // forever. A Rust rule (tools/vibeos-lint/src/rules/minmax_narrowing.rs).
        Box::new(minmax_narrowing::MinmaxNarrowing),
        // The address of ONE local of type T passed with a length of size_of::<T>() + ...: a C
        // struct-with-trailing-buffer translated as two locals, so the callee's tail writes hit
        // whatever the compiler put next. kernel32's GetFileInformationByHandle wrote the FAT
        // volume label over its caller's file handle (7-Zip, libarchive). Baseline is EMPTY.
        // A Rust rule (tools/vibeos-lint/src/rules/local_overlength.rs).
        Box::new(local_overlength::LocalOverlength),
        // The OTHER half of that pair: a cross-MODULE extern declaration, checked against the
        // .spec of the DLL that exports it. `cargo check` never links, so nothing in `check`,
        // `check-tooling` or `difftest` can see a wrong-ABI import — it survives to the PE link,
        // which is the merge-queue gate. Wave 18c bounced that way (errno.rs declared kernel32's
        // WINAPI SetErrorMode `extern "C"`, so the linker wanted `_SetErrorMode` and the import
        // lib had `_SetErrorMode@4`), and the tree carries three older instances that were papered
        // over with hand-written stdcall trampolines instead. Baseline holds 4 generated-island
        // findings where the C HEADER and the .spec genuinely disagree upstream.
        // A raw-dylib link name that resolves to a file that is not there. rustc appends
        // `.dll` to the name UNCONDITIONALLY — it does not look for an existing extension —
        // so `name = "ntoskrnl"` names `ntoskrnl.dll`, and ks/pcix/ramdisk shipped that import
        // descriptor for months while freeldr logged `PeLdrLoadImage(...ntoskrnl.dll) failed`
        // into a debug channel that was itself silent. The reason this is a LINT and not a
        // lesson is that the obvious fix is also wrong and also shipped: bare
        // `name = "ntoskrnl.exe"` yields `ntoskrnl.exe.dll`, and nothing catches it — raw-dylib
        // invents the descriptor, so there is no unresolved symbol and the link succeeds. It
        // took llvm-readobj on the rebuilt binary to see it. Correct is the name WITH its real
        // extension plus modifiers = "+verbatim". Note the scanner does NOT simply demand
        // +verbatim everywhere: bare `ntdll` -> `ntdll.dll` is correct, and flagging it would
        // teach the next agent to write `ntdll.dll.dll`. Baseline is EMPTY and should stay that way.
        Box::new(rawdylib_linkname::RawdylibLinkname),
        Box::new(import_cc::ImportCc),
        // A translated ASSERT whose guard IS the asserted condition: it fires on every
        // legitimate path and never on the one it guards. pcix's PciBuildHackTable printed
        // `ASSERT FAILED: !NT_SUCCESS(Status)` on every boot. Baseline is EMPTY.
        Box::new(assert_polarity::AssertPolarity),
        // A C octal literal that became a Rust DECIMAL one. `0444` is octal 292 in C and four
        // hundred and forty-four in Rust, which has no C-style octal at all — so the mistake
        // compiles, links, produces a plausible value, and no rustc lint has an opinion about
        // it. msvcrt shipped `st_mode` 0o776 instead of 0o666 through six `_fstat*` exports on
        // all three arches until a difftest row diverged on it. That is the point of scanning
        // for it: msvcrt/cnt/rtl are the only translated modules with a differential harness,
        // the other ~40 crates have no oracle at all, and every C source we translate is full
        // of octal mode bits. Baseline is EMPTY and should stay that way.
        // A FOURCC the model folded to an integer itself, keeping `// MAKEFOURCC('I','M','C','1')`
        // beside a number that is not those four characters. evr's MFIsFormatYUV had three of
        // nine wrong; rustc saw two only because they collided with right ones (unreachable
        // arms). Held to its own comment, so no C is needed. Baseline is EMPTY.
        Box::new(fourcc_literals::FourccLiterals),
        // A C switch's `case X: ...; break;` inside a loop, translated to a match arm whose
        // trailing `break;` now leaves the LOOP: mf's session_check_topology leaked a node
        // reference per SetTopology, welcome's TranslateEscapes stopped at the first `\x`.
        // The baseline is 19 triaged deliberate exits (goto-to-exit in the C, hand-written Rust).
        Box::new(match_arm_break::MatchArmBreak),
        Box::new(containing_record_value::ContainingRecordValue),
        Box::new(list_walk_offset::ListWalkOffset),
        // A LIST_FOR_EACH_ENTRY_SAFE lowered with the plain walk's `cur = (*cur).next` AFTER
        // the body freed the node: cabinet's free_folder spun every FCIFlushCabinet forever in
        // heap bookkeeping (advpack's `files` winetest, Rust and C advpack alike). Baseline EMPTY.
        Box::new(list_walk_freed_step::ListWalkFreedStep),
        // `strcmp(a, b) != 0` for the C's `!strcmp(a, b)`, or `!strcmp(..)` kept verbatim (a
        // BITWISE not in Rust): advpack's file_in_list extracted the files NOT asked for, and the
        // first scan found the shape in 12 functions across 9 modules. Baseline EMPTY.
        Box::new(cmp_polarity_vs_c::CmpPolarityVsC),
        // `if !rects.is_null() || count == 0` for the C's `if (!rects || count == 0)`: a condition
        // with another truth table than its C twin's. The first scan found it in 12 functions of
        // 10 modules (2026-12-31).
        Box::new(condition_sense_vs_c::ConditionSenseVsC),
        // `(blob as *const UCHAR).add(1)` for the C's `(const UCHAR *)(blob + 1)`: one byte
        // instead of one struct. bcrypt's import_rsa_key read the exponent and modulus from
        // inside the key-blob header, and every RSA private import failed (39 winetests).
        Box::new(struct_step_vs_c::StructStepVsC),
        // `calloc(n, size_of::<OLECHAR>()) as *mut BSTR` for the C's `calloc(n, sizeof(*strs))`:
        // the element's element. wscript's Host_Echo overran its array on every multi-argument
        // Echo, dropped the second argument and crashed the host (modrun's cscript suite).
        // Baseline is EMPTY.
        Box::new(calloc_elem_type::CallocElemType),
        // A variadic extern whose fixed arity is not its .spec export's. The C's count-form
        // `swprintf(buf, n, fmt, ...)` is a <stdio.h> inline over _vsnwprintf; bound to msvcrt's
        // legacy `swprintf(ptr wstr)` export, `n` became the format pointer (cscript crashed on
        // every script error; msiexec, ole32 and the recycle bin had it too). Baseline is EMPTY.
        Box::new(varargs_spec_arity::VarargsSpecArity),
        Box::new(octal_literals::OctalLiterals),
        // `ptr & 0xFFFF0000 == 0` as "the pointer is at most 0xFFFF" tests bits 16-31 only on
        // 64-bit. RtlpCheckIntegerAtom did that, so a pool-captured atom name at ...0000_xxxx
        // became integer atom xxxx for every name in the boot, window properties collided, and
        // arm64 applets died with no window. Baseline is EMPTY.
        Box::new(ptr_highword_mask::PtrHighwordMask),
        // A plain spinlock call (SpinLockGuard, KeAcquireSpinLock...) on a lock the kernel takes
        // as an in-stack QUEUED lock (KTHREAD.ApcQueueLock, KPROCESS.ProcessLock). Harmless on
        // one CPU; on several the plain release zeroes a queued waiter's tail and its release
        // spins forever. iomgr's stranded-completion check wedged the -smp 4 Chrome payload 3/3.
        // Rust-only (tools/vibeos-lint); baseline is EMPTY.
        Box::new(queued_lock_plain_acquire::QueuedLockPlainAcquire),
        // A null pointer local, never given a value, dereferenced: the C's stack struct whose
        // address a call fills (NtFilterToken's HandleInfo: every restricted token had access 0).
        // Rust-only (tools/vibeos-lint); baseline is EMPTY.
        Box::new(null_out_param::NullOutParam),
        // A byte copy of a SID_AND_ATTRIBUTES array: the Sid pointers still point at the source
        // (SepPerformTokenFiltering's restricting SIDs, freed by NtFilterToken: BUGCHECK 0x19).
        // Rust-only (tools/vibeos-lint); baseline is EMPTY.
        Box::new(shallow_sid_array_copy::ShallowSidArrayCopy),
        // A cppapp class whose Rust-side `__vtbl` sits at offset 0 ahead of a COM base's vptr:
        // `CComPtr<X>` AddRefs/Releases through offset 0 (shlwapi's CMemPropertyBag: `__drop` on
        // every fresh bag). Rust-only (tools/vibeos-lint); baseline is EMPTY.
        Box::new(cpp_vtbl_ahead_of_com::CppVtblAheadOfCom),
        // `p as *mut X` where cppapp renders `X__dynamic_cast`: the C++ dynamic_cast's null for
        // another type dropped (devmgr disabled a selected CLASS row as a device).
        // Rust-only (tools/vibeos-lint); baseline is EMPTY.
        Box::new(cpp_unchecked_downcast::CppUncheckedDowncast),
        // A committed bindgen island with a callback slot normalize_island_abi.py would still
        // rewrite: mshta/msconfig/label/acgenral/more/ping shipped 13,790 of them though the
        // generator runs the step. This proves it ran. Baseline is EMPTY.
        Box::new(island_abi_normalized::IslandAbiNormalized),
        // `V_UI4!(..) as *const c_void`: a scalar VARIANT accessor's VALUE handed over where the C
        // passed its address (shlwapi's CRegPropertyBag::Write, every DWORD write E_FAIL).
        // Rust-only (tools/vibeos-lint); baseline is EMPTY.
        Box::new(variant_scalar_as_ptr::VariantScalarAsPtr),
        // A `++`/`--` inside a CALL ARGUMENT whose effect a later operand of the same expression
        // observes. Rust has no `++`, so the translation must split it, and where the second
        // statement lands is the whole meaning — msvcrt's demangler hoisted one out of an `if`
        // condition and every function signature then parsed its return type from the
        // calling-convention letter. Both forms advance the cursor exactly once, so no value-based
        // check can see it; a differential row found it after it had shipped and booted.
        // Baseline holds the 5 known sites (2 in msvcrt's undname.c, both since verified; 3 in the
        // un-flipped sdk/lib/crt copy of the same file); a NEW one is the thing to look at.
        Box::new(arg_side_effects::ArgSideEffects),
        // A committed resource object whose TYPE is a string spelling an RT_* name: llvm-rc's
        // reading of a keyword it lacks (MESSAGETABLE). The cargo-linked kernel and ntdll ship
        // such blobs, generated out of band, and a stale one hid every message table in the OS
        // (FormatMessage failed, notepad's error box read "5") behind green gates. Baseline EMPTY.
        Box::new(res_named_types::ResNamedTypes),
        // A flipped crate's MAKEINTRESOURCE(ID*) naming an id its C module's .c/.cpp no longer
        // name: upstream moved the resource (msgina/syssetup banners went to rosbrand.dll) and
        // the Rust's LoadImage quietly returns NULL -- the logon dialog lost its banner with every
        // gate green. Baseline EMPTY.
        Box::new(res_id_vs_c::ResIdVsC),
        // `SetWindowLongPtr(h, DWLP_USER, ((p as isize) as i32) as LPARAM)`: the C's (LONG_PTR)p
        // read as LONG. Exact on i386, a truncated pointer on amd64/arm64 -- seven desk property
        // pages stored their state that way. Baseline EMPTY.
        Box::new(ptr_long_narrowed::PtrLongNarrowed),
        // rshell's ResizeBorderDW: `(*p.GetAddressOf()) as *mut *mut _`, null as an out-pointer.
        Box::new(deref_out_address::DerefOutAddress),
        // An index into a bindgen `__bindgen_padding_N` array to reach a member bindgen could
        // not name. Its element type is the generator's choice: a regeneration turned
        // THRDESKHEAD's [u64; 3] into [u8; 24], user32's `head.__bindgen_padding_0[2]` became one
        // byte of the handle, and every posted message went undispatched. Baseline EMPTY.
        Box::new(bindgen_padding_index::BindgenPaddingIndex),
        // A translated condition replaced by a bare bool literal, the real test parked in a
        // comment (`if /* TODO: X not in bindgen */ false {`). mm/rmap.rs's MmGetSegmentRmap lost
        // the C's MM_SEGMENT_INDELETE check that way: page-out could revive a segment mid-free.
        Box::new(stubbed_condition::StubbedCondition),
        // A per-CPU pointer fetched where the thread can still migrate, so the field access lands on
        // the CPU it left. KeIsExecutingDpc bugchecked 0x5 that way, and iomgr's private copy of the
        // accessor charged another process's I/O counters.
        Box::new(prcb_unpinned::PrcbUnpinned),
        // A bare `pushf` in asm!, 16-bit on i386: two bytes pushed, four popped. pinned_prcb() shipped
        // it and every i386 boot died at kernel handoff; amd64 assembles the same text correctly.
        Box::new(bare_pushf::BarePushf),
        // A kernel lock primitive with an empty body. hal pcibus.rs shadowed
        // KeAcquireSpinLockAtDpcLevel with one, so halmp never took HalpPCIConfigLock. Baseline EMPTY.
        Box::new(empty_lock_primitive::EmptyLockPrimitive),
        // An exported function translated to `{}` with no reason given. MmFreeDriverInitialization and
        // EngCreateWnd shipped that way; `EMPTY-BY-DESIGN: <reason>` accepts a deliberate one.
        Box::new(empty_export::EmptyExport),
        // `if (!len) return E_X;` translated as `if len == E_X as u32 { return E_X; }`, so the empty
        // case is never rejected. Five shipped (d3dx9, combase, jscript, netcfgx, setupapi).
        // Baseline EMPTY.
        Box::new(guard_compares_own_error::GuardComparesOwnError),
        // A Rust `extern static` read wider than the C that defines it through __asm__("NAME").
        // fastfat read the shim's 4-byte MAX_LFN_CHARACTERS as usize; on arm64 the high half was
        // the next datum, every rename buffer pointer went non-canonical, and every rename
        // bugchecked 0x23 while amd64 read a zero and passed. Baseline EMPTY.
        Box::new(extern_static_width::ExternStaticWidth),
        // A declaration of msvcrt's per-arch time family (`time` is _time32 on win32, _time64 on
        // win64) that pins one width, or a `time_t`/`_finddata_t` alias picked for one arch.
        // finger/syssetup/winmine/services read EDX garbage from `time() -> i64` on i386, and
        // msvcrt's own `_findfirst` wrote 32-bit-time find data on amd64/arm64. Baseline EMPTY.
        Box::new(crt_time_width::CrtTimeWidth),
        // The reported Windows version in its two unlinked homes: the kernel's (ex-rust init.rs,
        // GetVersionEx) and version.cmake's (kernel32.dll's FILEVERSION, which Chrome reads). At
        // 42.x vs 10.0.22631 Chrome judged the OS unsupported and hung in crashpad. Baseline EMPTY.
        Box::new(nt_version_sync::NtVersionSync),
        // `PSUBDEVICE(this)` in a multi-interface C++ class is the ISubdevice SUBOBJECT; cppapp
        // workers wrote the primary interface's field for all 26 such casts in portcls, so ac97's
        // topology never registered (amd64) and InstallSubdevice returned to 0 (i386, 0x1E).
        // Baseline EMPTY.
        Box::new(cpp_secondary_base_cast::CppSecondaryBaseCast),
        Box::new(wide_to_narrow_cast::WideToNarrowCast),
        Box::new(unterminated_c_literal::UnterminatedCLiteral),
        Box::new(strcmp_polarity_vs_c::StrcmpPolarityVsC),
        // Two definitions of one exported symbol, live on the same arch in the same
        // binary. Every PE links with --allow-multiple-definition (load-bearing: each
        // Rust staticlib graph carries its own panic runtime), so a duplicate resolves
        // by archive order, silently. Models each binary's crate closure, Cargo
        // features and per-arch cfg, and sees global_asm! labels — the i386 prefetch
        // stub that crashed kmtest (88b04bf7f86) was a Rust fn beside its own crate's
        // asm label. Baseline is EMPTY = a hard 0-gate. See the tool docstring.
        Box::new(duplicate_symbols::DuplicateSymbols),
        // A kernel-mode driver defining a name ntoskrnl/HAL exports (or the internal name an
        // export forwards to) runs its own copy instead of the kernel's. classpnp's no-op
        // RtlInterlocked*EntrySList stubs dropped every transfer packet this way for four
        // months. The baseline is the reviewed set (header inlines, real algorithms); a NEW
        // definition fails. See the tool docstring.
        Box::new(export_shadows::ExportShadows),
        // Leaked IRQL raise / spinlock acquire on an early-exit path — an early
        // `return`/`?` between a `KeRaiseIrql`/`KeAcquireSpinLock` and its matching
        // lower/release. We translate C's manual balance verbatim, so a goto-cleanup
        // mistranslated as a bare return silently leaks the raise (found the usbport
        // empty-list spinlock leak, upstream ReactOS bug — 2026-07-06). A leaked
        // raise strands soft-IRQL high → the next acquire raises DOWN → preemption
        // mid-critical-section → corruption (field manual §9.24). Tree is CLEAN
        // today, so the baseline is empty = a hard 0-gate; any new leak blocks.
        Box::new(irql_balance::IrqlBalance),
        Box::new(token_entries::TokenEntries),
        // Ob-refcount balance — same held-set engine, next lifecycle class: an
        // early return between ObReferenceObject* and ObDereferenceObject. A ref
        // leak never crashes a boot (slow pool exhaustion), so no gate boot can
        // catch it — only this. The 2026-07-07 sweep found 3 UPSTREAM leaks (2
        // fixed: cmapi deleted-KCB KeyBody, dbgk last-thread; sysldr's is dead
        // code) and 0 Rust-translation leaks; baseline holds the verified
        // branch-merge FP residue (field manual §9.28).
        Box::new(ob_refcount::ObRefcount),
        // COM double-release: a C++ `CComPtr` local lowered to a raw pointer plus a
        // `CppComPtrGuard` whose explicit `Release()` calls were ALSO kept. The guard
        // IS the destructor, so the second release frees a live object and the guard
        // then calls through a dangling vtable. CDefView's FillList shipped this on
        // three exit paths: arm64 died at once, while amd64 and i386 ran the same code
        // and passed the 91-test conformance sweep three times running. A defect two of
        // three arches certify as green needs a scanner, not a reviewer. The 2026-09-19
        // sweep found 3 in CDefView (fixed) and 15 in the still-orphan utils.rs (fixed
        // before the utils flip could ship them); baseline is empty.
        Box::new(com_double_release::ComDoubleRelease),
        // An `extern` DECL that contradicts the `#[no_mangle]` DEF of the same symbol.
        // rustc checks a call against the decl and never against the def — they meet
        // only in the linker, which compares nothing but the name — so this class is
        // invisible to every compiler in the pipeline, and to verify_signatures /
        // verify_c_signatures too (both need a C prototype, which a fully-translated
        // module no longer has). It found fastfat's FatGetNextMcbEntry storing 8 bytes
        // through a 4-byte out-param and freeldr's TuiDisplayMenu being called with 11
        // arguments for 10 parameters.
        // A Rust-source walk written as `rglob("*.rs")` + a `"/target/" in path` filter.
        // `rglob` finishes descending into sdk/lib/rust/target BEFORE the filter sees a
        // path, so once `source-early` moved the audited scanners alongside the builds,
        // cargo deleting a directory mid-walk killed the scanner with a traceback — and
        // the gate reported it as `lint:source-early: NEW lint findings (exit 1)` with no
        // findings in the artifact, sending a lane after a source defect that did not
        // exist. The six EARLY_SOURCE_CHECKS scanners are migrated to
        // tools/rust_sources.py walk_files() (prune during descent + onerror); baseline
        // holds the 65 latent sites so the class cannot grow while they burn down. This
        // one is DEFERRED on purpose: a guard against build-concurrency races has no
        // business racing the builds.
        Box::new(unpruned_walk::UnprunedWalk),
        Box::new(extern_decl_drift::ExternDeclDrift),
        // A C ASSERT that VANISHED when its FORCEINLINE was hand-translated. Not
        // covered by scan_assert_to_ub (that catches an assert LOWERED to
        // unreachable_unchecked, i.e. present and wrong) and NOT clonable from
        // scan_dropped_prints, whose oracle is rustconv's trailing C comments —
        // the bridge modules that carried this bug are hand-written and carry none,
        // so a same-file diff reports clean on the exact function that cost the boot.
        // The oracle is cross-file: the C FORCEINLINE paired by name against its Rust
        // twin. It found MI_MAKE_HARDWARE_PTE_USER shipping 0 of the C's 4 asserts,
        // which on arm64 turns a no-access protection mask into Valid=1 on a
        // descriptor the MMU rejects (task #39).
        Box::new(dropped_asserts::DroppedAsserts),
        // `#[cfg(any())]` with no reason, or on a match arm whose case the C compiles. mstask's
        // DllMain never ran its DLL_PROCESS_ATTACH: the gate was left over from the Wine-only
        // case above it. Gated at zero.
        Box::new(dead_gate_vs_c::DeadGateVsC),
        // Every rule above (and this one) needs a scanner control or an UNCOVERED reason in
        // tools/test_scanner_controls.py; check says so before the gate does.
        Box::new(lint_rules_accounted::LintRulesAccounted),
        // NOTE: scan_bind_all_matches (bind-all match-arm detector) is intentionally
        // NOT wired here yet. It runs `cargo check` in a SEPARATE cold target dir
        // (to avoid force-warn polluting the shared cache), which cold-triggers
        // reactos-link's build.rs — and that build.rs hard-panics when it can't find
        // a matching compile_commands.json (`no compile_commands.json entry for
        // …/bitmap.c in target blrtl`). So a whole-workspace scan from a fresh dir
        // fails to compile before it can report findings. It works standalone with a
        // WARM target dir (`SCAN_BINDALL_TARGET_DIR=sdk/lib/rust/target`) or when
        // scoped to non-boot crates (`-p usbhub-rust …`). OWED (task #5): make the
        // scanner robust — either reuse the warm dir by default (accepting a
        // cargo-cache invalidation) or teach reactos-link's build.rs to degrade to a
        // no-op under a check-only scan — then wire it here as a strict 0-baseline.
        // The bind-all *fixes* themselves are already in the tree and compile-verified.
    ]
}
