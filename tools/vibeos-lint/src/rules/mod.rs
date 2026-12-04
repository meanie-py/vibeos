//! Register each plugin here; plugins have no subprocess or filesystem scan.
use crate::Rule;
pub mod const_narrowing_cast;
pub mod minmax_narrowing;
pub mod double_fetch;
pub mod dowhile_continue;
pub mod entry_point_cc;
pub mod uncalled_ctor_hook;
pub mod mingw_c_vtable;
pub mod dead_seh_handlers;
pub mod guid_alias_vs_c;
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
pub mod assert_negated_vs_c;
pub mod sizeof_vs_c;
pub mod compare_const_vs_c;
pub mod devobj_as_extension;
pub mod shared_system_time;
pub mod variadic_array_arg;

pub mod assert_to_ub;
pub mod bindgen_padding_index;
pub mod bitwise_not_bool;
pub mod flag_word_raw_hex;
pub mod abandoned_translation;
pub mod bugcheck_codes;
pub mod byte_step_one;
pub mod unsigned_vs_zero;
pub mod variant_outptr;
pub mod byteptr_stride;
pub mod inert_crate_allow;
pub mod kernel_feature_mode;
pub mod swallowing_debug_macro;
pub mod calloc_elem_type;
pub mod cdecl_alias;
pub mod containing_record_null;
pub mod dangling_transmute;
pub mod fourcc_literals;
pub mod gmem_flags;
pub mod match_arm_break;
pub mod narrow_vs_wide_literal;
pub mod noop_goto;
pub mod opaque_ptr_arith;
pub mod ptr_highword_mask;
pub mod queued_lock_plain_acquire;
pub mod null_out_param;
pub mod shallow_sid_array_copy;
pub mod cpp_vtbl_ahead_of_com;
pub mod cpp_unchecked_downcast;
pub mod variant_scalar_as_ptr;
pub mod raw_bitfield;
pub mod raw_uart_writes;
pub mod typed_byte_copy;
pub mod local_overlength;
pub mod wide_byte_copy;

pub mod call_arg_swap;
pub mod comment_swallowed_code;
pub mod guard_drop_late;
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

pub mod bool_width;
pub mod bugcheck_stubs;
pub mod cc_mismatch;
pub mod dropped_asserts;
pub mod dropped_prints;
pub mod dropped_probes;
pub mod dropped_seh_pairs;
pub mod extern_static_width;
pub mod import_cc;
pub mod inline_flag_literals;
pub mod macro_fn_shadow;
pub mod nightly_surface;
pub mod rawdylib_linkname;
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
pub mod ob_refcount;
pub mod unaligned_wide;
pub mod proc_esrch;
pub mod unpruned_walk;
pub mod varargs_shim_parity;

pub mod const_contradictions;
pub mod const_vs_island;
pub mod const_vs_own_island;
pub mod const_within_crate;

pub mod call_literal_vs_c;
pub mod cfg_vs_c;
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
pub mod scan_inf_unbuilt_dlls;
pub mod verify_ffi;
pub mod verify_lost_exports;

pub mod atl_slot_cast;
pub mod clib_recipes_fresh;
pub mod generated_manifests_fresh;
pub mod cmake_linked_modules;
pub mod external_tools;
pub mod fnclass_cc;
pub mod gen_ctype_tables;
pub mod list_walk_cursor_after_loop;
pub mod marshalgen_audit;
pub mod scan_cmake_linked_rust;
pub mod vendor_patch_fresh;
pub mod interlocked_plain_store;
pub mod vendored_registry;
pub mod verify_match_consts;
pub mod verify_svc_numbering;
pub mod verify_tables;
pub mod verify_ucrtbase_cohab;

pub fn registry() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(scan_cmake_linked_rust::ScanCmakeLinkedRust),
        Box::new(clib_recipes_fresh::ClibRecipesFresh),
        Box::new(generated_manifests_fresh::GeneratedManifestsFresh),
        Box::new(cmake_linked_modules::CmakeLinkedModules),
        Box::new(verify_ucrtbase_cohab::VerifyUcrtbaseCohab),
        Box::new(marshalgen_audit::MarshalgenAudit),
        Box::new(atl_slot_cast::AtlSlotCast),
        Box::new(fnclass_cc::FnclassCc),
        Box::new(list_walk_cursor_after_loop::ListWalkCursorAfterLoop),
        Box::new(gen_ctype_tables::GenCtypeTables),
        Box::new(verify_svc_numbering::VerifySvcNumbering),
        Box::new(vendored_registry::VendoredRegistry),
        Box::new(vendor_patch_fresh::VendorPatchFresh),
        Box::new(interlocked_plain_store::InterlockedPlainStore),
        Box::new(external_tools::Shellcheck),
        Box::new(external_tools::Ruff),
        Box::new(external_tools::PythonSyntax),
        Box::new(verify_tables::VerifyTables),
        Box::new(verify_match_consts::VerifyMatchConsts),
        Box::new(lint_kernel::LintKernel),
        Box::new(cohab_census::CohabCensus),
        Box::new(scan_boot_media_drift::ScanBootMediaDrift),
        Box::new(scan_inf_unbuilt_dlls::ScanInfUnbuiltDlls),
        Box::new(null_offset_to_offset_of::NullOffsetToOffsetOf),
        Box::new(verify_ffi::VerifyFfi),
        Box::new(verify_lost_exports::VerifyLostExports),
        Box::new(verify_constants::VerifyConstants),
        Box::new(verify_constants_enums::VerifyConstantsEnums),
        Box::new(magic_offsets::MagicOffsets),
        Box::new(silent_failures::SilentFailures),
        Box::new(strip_msvc_cmake::StripMsvcCmake),
        Box::new(shell32_tail_inventory::Shell32TailInventory),
        Box::new(invented_constants::InventedConstants),
        Box::new(verify_c_signatures::VerifyCSignatures),
        Box::new(verify_signatures::VerifySignatures),
        Box::new(verify_conv_macros::VerifyConvMacros),
        Box::new(verify_translation_literals::VerifyTranslationLiterals),
        Box::new(cfg_vs_c::CfgVsC),
        Box::new(call_literal_vs_c::CallLiteralVsC),
        Box::new(override_self_dispatch::OverrideSelfDispatch),
        Box::new(mask_drift::MaskDrift),
        Box::new(ptr_typedef_indirection::PtrTypedefIndirection),
        Box::new(version_vs_c::VersionVsC),
        Box::new(const_contradictions::ConstContradictions),
        Box::new(const_vs_island::ConstVsIsland),
        Box::new(const_vs_own_island::ConstVsOwnIsland),
        Box::new(const_within_crate::ConstWithinCrate),
        Box::new(irql_balance::IrqlBalance),
        Box::new(ob_refcount::ObRefcount),
        Box::new(com_double_release::ComDoubleRelease),
        Box::new(unpruned_walk::UnprunedWalk),
        Box::new(proc_esrch::ProcEsrch),
        Box::new(extern_decl_drift::ExternDeclDrift),
        Box::new(duplicate_symbols::DuplicateSymbols),
        Box::new(export_shadows::ExportShadows),
        Box::new(unaligned_wide::UnalignedWide),
        Box::new(varargs_shim_parity::VarargsShimParity),
        Box::new(winerror_consts::WinerrorConsts),
        Box::new(wide_literals::WideLiterals),
        Box::new(bool_width::BoolWidth),
        Box::new(type_alias_contradictions::TypeAliasContradictions),
        Box::new(inline_flag_literals::InlineFlagLiterals),
        Box::new(res_named_types::ResNamedTypes),
        Box::new(dropped_prints::DroppedPrints),
        Box::new(dropped_probes::DroppedProbes),
        Box::new(dropped_seh_pairs::DroppedSehPairs),
        Box::new(dropped_asserts::DroppedAsserts),
        Box::new(nightly_surface::NightlySurface),
        Box::new(bugcheck_stubs::BugcheckStubs),
        Box::new(macro_fn_shadow::MacroFnShadow),
        Box::new(varargs_spec_arity::VarargsSpecArity),
        Box::new(import_cc::ImportCc),
        Box::new(cc_mismatch::CcMismatch),
        Box::new(extern_static_width::ExternStaticWidth),
        Box::new(rawdylib_linkname::RawdylibLinkname),
        Box::new(orphan_modules::OrphanModules),
        Box::new(pack_drift::PackDrift),
        Box::new(doc_sections::DocSections),
        Box::new(octal_literals::OctalLiterals),
        Box::new(case_bitor_pattern::CaseBitorPattern),
        Box::new(arg_side_effects::ArgSideEffects),
        Box::new(assert_polarity::AssertPolarity),
        Box::new(raw_user_access::RawUserAccess),
        Box::new(safe_probe_deref::SafeProbeDeref),
        Box::new(shadowed_c_define::ShadowedCDefine),
        Box::new(move_vs_nonoverlapping::MoveVsNonoverlapping),
        Box::new(copy_helper_nonoverlapping::CopyHelperNonoverlapping),
        Box::new(assert_negated_vs_c::AssertNegatedVsC),
        Box::new(sizeof_vs_c::SizeofVsC),
        Box::new(guid_alias_vs_c::GuidAliasVsC),
        Box::new(compare_const_vs_c::CompareConstVsC),
        Box::new(devobj_as_extension::DevobjAsExtension),
        Box::new(shared_system_time::SharedSystemTime),
        Box::new(store_on_failure::StoreOnFailure),
        Box::new(dropped_null_guard::DroppedNullGuard),
        Box::new(ptr_byte_diff::PtrByteDiff),
        Box::new(constant_placement::ConstantPlacement),
        Box::new(raising_probes::RaisingProbes),
        Box::new(comment_swallowed_code::CommentSwallowedCode),
        Box::new(guard_drop_late::GuardDropLate),
        Box::new(formatless_printf::FormatlessPrintf),
        Box::new(ptr_typedef_cast_read::PtrTypedefCastRead),
        Box::new(call_arg_swap::CallArgSwap),
        Box::new(sse_helpers::SseHelpers),
        Box::new(extern_arity::ExternArity),
        Box::new(byte_step_one::ByteStepOne),
        Box::new(unsigned_vs_zero::UnsignedVsZero),
        Box::new(variant_outptr::VariantOutptr),
        Box::new(wide_byte_copy::WideByteCopy),
        Box::new(typed_byte_copy::TypedByteCopy),
        Box::new(local_overlength::LocalOverlength),
        Box::new(calloc_elem_type::CallocElemType),
        Box::new(containing_record_null::ContainingRecordNull),
        Box::new(dangling_transmute::DanglingTransmute),
        Box::new(bitwise_not_bool::BitwiseNotBool),
        Box::new(flag_word_raw_hex::FlagWordRawHex),
        Box::new(abandoned_translation::AbandonedTranslation),
        Box::new(hkey_zero_extend::HkeyZeroExtend),
        Box::new(opaque_ptr_arith::OpaquePtrArith),
        Box::new(bugcheck_codes::BugcheckCodes),
        Box::new(raw_bitfield::RawBitfield),
        Box::new(gmem_flags::GmemFlags),
        Box::new(byteptr_stride::ByteptrStride),
        Box::new(inert_crate_allow::InertCrateAllow),
        Box::new(kernel_feature_mode::KernelFeatureMode),
        Box::new(swallowing_debug_macro::SwallowingDebugMacro),
        Box::new(noop_goto::NoopGoto),
        Box::new(cdecl_alias::CdeclAlias),
        Box::new(narrow_vs_wide_literal::NarrowVsWideLiteral),
        Box::new(ptr_highword_mask::PtrHighwordMask),
        Box::new(queued_lock_plain_acquire::QueuedLockPlainAcquire),
        Box::new(null_out_param::NullOutParam),
        Box::new(shallow_sid_array_copy::ShallowSidArrayCopy),
        Box::new(cpp_vtbl_ahead_of_com::CppVtblAheadOfCom),
        Box::new(cpp_unchecked_downcast::CppUncheckedDowncast),
        Box::new(variant_scalar_as_ptr::VariantScalarAsPtr),
        Box::new(bindgen_padding_index::BindgenPaddingIndex),
        Box::new(raw_uart_writes::RawUartWrites),
        Box::new(fourcc_literals::FourccLiterals),
        Box::new(match_arm_break::MatchArmBreak),
        Box::new(assert_to_ub::AssertToUb),
        Box::new(list_walk_from_head::ListWalkFromHead),
        Box::new(unlocked_static_list::UnlockedStaticList),
        Box::new(dowhile_continue::DowhileContinue),
        Box::new(variadic_array_arg::VariadicArrayArg),
        Box::new(let_shadow::LetShadow),
        Box::new(sizeof_pointer::SizeofPointer),
        Box::new(extern_copy::ExternCopy),
        Box::new(double_fetch::DoubleFetch),
        Box::new(hresult_literals::HresultLiterals),
        Box::new(init_then_move::InitThenMove),
        Box::new(read_after_clear::ReadAfterClear),
        Box::new(const_narrowing_cast::ConstNarrowingCast),
        Box::new(minmax_narrowing::MinmaxNarrowing),
        Box::new(info_class_literals::InfoClassLiterals),
        Box::new(misaligned_cast::MisalignedCast),
        Box::new(fnptr_abi_transmute::FnptrAbiTransmute),
        Box::new(entry_point_cc::EntryPointCc),
        Box::new(uncalled_ctor_hook::UncalledCtorHook),
        Box::new(mingw_c_vtable::MingwCVtable),
        Box::new(dead_seh_handlers::DeadSehHandlers),
        Box::new(guid_values::GuidValues),
        Box::new(container_ptr_read::ContainerPtrRead),
    ]
}
