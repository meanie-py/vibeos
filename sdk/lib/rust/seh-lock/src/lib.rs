//! Locks that are released when the code under them faults.
//!
//! Its own crate rather than part of `ntdll_sys::seh`, because nearly every cell names
//! ntdll-sys: a change there rebuilds them all, and only the RPC servers need these.
#![no_std]

use ntdll_sys::nt::{
    RtlAcquireResourceExclusive, RtlAcquireResourceShared, RtlEnterCriticalSection,
    RtlLeaveCriticalSection, RtlReleaseResource, RTL_CRITICAL_SECTION, RTL_RESOURCE,
};
use ntdll_sys::seh::try_finally;

/// `acquire(); body(); release();`, where `release` also runs if `body` raises an exception.
///
/// Every lock a server routine takes needs this. rpcrt4 catches what the routine raises and
/// answers with a fault packet, so the process lives on, but the routine's frames are abandoned
/// without running Drop: a lock released any other way stays held and the next caller hangs.
pub unsafe fn locked<R>(acquire: impl FnOnce(), release: impl FnOnce(), body: impl FnOnce() -> R) -> R {
    let mut out = None;
    acquire();
    try_finally(&mut out, |o| *o = Some(body()), |_, _| release());
    // An exception unwinds through this frame, so getting here means the body returned.
    out.unwrap_unchecked()
}

/// `body` inside the critical section `cs`; see [`locked`].
pub unsafe fn with_critsec<R>(cs: *mut RTL_CRITICAL_SECTION, body: impl FnOnce() -> R) -> R {
    locked(|| { RtlEnterCriticalSection(cs); }, || { RtlLeaveCriticalSection(cs); }, body)
}

/// `body` with `res` held shared; see [`locked`].
pub unsafe fn with_resource_shared<R>(res: *mut RTL_RESOURCE, body: impl FnOnce() -> R) -> R {
    locked(|| { RtlAcquireResourceShared(res, 1); }, || RtlReleaseResource(res), body)
}

/// `body` with `res` held exclusive; see [`locked`].
pub unsafe fn with_resource_exclusive<R>(res: *mut RTL_RESOURCE, body: impl FnOnce() -> R) -> R {
    locked(|| { RtlAcquireResourceExclusive(res, 1); }, || RtlReleaseResource(res), body)
}
