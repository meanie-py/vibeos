// COPYRIGHT:       See COPYING in the top level directory
// PROJECT:         ReactOS NT User-Mode DLL
// FILE:            lib/ntdll/rtl/libsup.c
// PURPOSE:         RTL Support Routines
// PROGRAMMERS:     Alex Ionescu (alex@relsoft.net)
//                  Gunnar Dalsnes
//
// Translated to Rust from dll/ntdll/rtl/libsupp.c

//! ldr/ — main ntdll.dll loader translations.
//! Mirrors the C layout `dll/ntdll/ldr/`. Lands in ntdll.dll proper.
//! (Distinct from `nt_0600::ldr`, the ntdll_vista companion loader glue.)

pub mod ldrpe;
pub mod ldrutils;
pub mod verifier;
pub mod ldrinit;
pub mod ldrapi;
mod resources;
pub mod tlsdyn;

/// FORCEINLINE in rtlfuncs.h, so no export to import.
#[inline(always)]
unsafe fn RtlGetProcessHeap() -> ntdll_sys::nt::PVOID {
    (*ntdll_sys::nt::NtCurrentPeb()).ProcessHeap
}

/// Own one direct entry into the process loader critical section.
///
/// # Safety
/// The section must be initialized and this thread allowed to block.
/// Skip entry only during serialized loader initialization. Keep SEH
/// handlers inside the guard and never manually release its recursion level.
#[inline]
#[must_use]
pub(crate) unsafe fn enter_loader_section(initializing: bool) -> Option<impl Drop> {
    use ntdll_sys::nt::{RtlEnterCriticalSection, RtlLeaveCriticalSection};

    // rtl-sync returns success on every normal return, including recursion.
    // Neither call needs an exclusive Rust reference to the shared lock.
    resources::LoaderLock::enter_section(
        initializing,
        core::ptr::addr_of_mut!(ldrinit::LdrpLoaderLock),
        |section| {
            RtlEnterCriticalSection(section);
        },
        |section| {
            RtlLeaveCriticalSection(section);
        },
    )
}
