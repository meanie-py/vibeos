//! helpers.rs — the npfs.h FORCEINLINE helpers (VCB lock wrappers + NpCompleteDeferredIrps)
//! and the CONTAINING_RECORD machinery the modules need. The VCB lock helpers operate on the
//! global NpVcb (globals.rs). NpBugCheck is a macro per source file (it folds in the file ID +
//! __LINE__) — modules emit it inline via KeBugCheckEx; not provided here.
#![allow(non_snake_case, dead_code)]

use core::ptr::addr_of_mut;

use ntkrnl_sys::ddk::{
    ExAcquireResourceExclusiveLite, ExAcquireResourceSharedLite, ExReleaseResourceLite,
    LIST_ENTRY, PIRP, _IRP,
};

use crate::glue::{IO_NAMED_PIPE_INCREMENT, TRUE};
use crate::globals::NpVcb;

/// CONTAINING_RECORD(addr, Type, field): recover the containing struct base from a pointer to
/// one of its fields. Self-consistent via core::mem::offset_of (single-ident field).
#[macro_export]
macro_rules! CONTAINING_RECORD {
    ($addr:expr, $T:ty, $field:ident) => {
        (($addr as *const u8).sub(core::mem::offset_of!($T, $field)) as *mut $T)
    };
}

/// &Irp->Tail.Overlay.ListEntry (bindgen anon-union path).
#[inline(always)]
pub unsafe fn irp_list_entry(Irp: PIRP) -> *mut LIST_ENTRY {
    addr_of_mut!((*Irp).Tail.Overlay.__bindgen_anon_2.ListEntry)
}

/// Inverse: CONTAINING_RECORD(entry, IRP, Tail.Overlay.ListEntry) via the dotted offset_of.
#[inline(always)]
pub unsafe fn irp_from_list_entry(entry: *mut LIST_ENTRY) -> PIRP {
    (entry as *const u8)
        .sub(core::mem::offset_of!(_IRP, Tail.Overlay.__bindgen_anon_2.ListEntry)) as PIRP
}

/// Own the private deferred list until the resource is released and the
/// IRPs are drained, keeping normal APCs disabled through both phases.
///
/// # Safety
/// NPFS dispatch at or below APC_LEVEL with the initialized global VCB.
/// The body may link IRPs for deferred completion, but must not retain the
/// stack head or use the IRPs after the drain. No exceptions across the scope.
#[inline]
pub(crate) unsafe fn with_deferred_vcb<R>(
    token: &mut ntkrnl_sys::token::RunToken<'_, ntkrnl_sys::token::BelowDispatch>,
    mode: ntkrnl_sys::locks::Mode,
    body: impl FnOnce(*mut LIST_ENTRY) -> R,
) -> Option<R> {
    let mut deferred: LIST_ENTRY = core::mem::zeroed();
    let head = addr_of_mut!(deferred);
    ntkrnl_sys::base::InitializeListHead(head);
    token.with_resource_then(
        addr_of_mut!((*NpVcb).Lock),
        mode,
        true,
        || body(head),
        |result| {
            NpCompleteDeferredIrps(head);
            result
        },
    )
}
#[inline(always)]
pub unsafe fn NpAcquireSharedVcb() {
    ExAcquireResourceSharedLite(addr_of_mut!((*NpVcb).Lock), TRUE);
}

#[inline(always)]
pub unsafe fn NpAcquireExclusiveVcb() {
    ExAcquireResourceExclusiveLite(addr_of_mut!((*NpVcb).Lock), TRUE);
}

#[inline(always)]
pub unsafe fn NpReleaseVcb() {
    ExReleaseResourceLite(addr_of_mut!((*NpVcb).Lock));
}

/// Process deferred IRPs outside the VCB lock but still within the critical region.
#[inline(always)]
pub unsafe fn NpCompleteDeferredIrps(DeferredList: *mut LIST_ENTRY) {
    // The caller keeps a private stack head through this drain. Unlink
    // each IRP before completion can free or repurpose its list entry.
    ntkrnl_sys::irp::complete_deferred(DeferredList, IO_NAMED_PIPE_INCREMENT);
}
