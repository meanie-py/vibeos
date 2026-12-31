use crate::prelude::*;
use core::ffi::c_void;
use core::sync::atomic::{AtomicPtr, Ordering};

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static Wow64pPsi64: AtomicPtr<SERVERINFO> = AtomicPtr::new(::core::ptr::null_mut());

static Wow64pGuestPfnA: AtomicPtr<ULONG> = AtomicPtr::new(::core::ptr::null_mut());

static Wow64pGuestPfnW: AtomicPtr<ULONG> = AtomicPtr::new(::core::ptr::null_mut());

const _: () = assert!(core::mem::size_of::<PFNCLIENT>() % core::mem::size_of::<ULONG_PTR>() == 0);

pub const N_PFNCLIENT: usize = core::mem::size_of::<PFNCLIENT>() / core::mem::size_of::<ULONG_PTR>();
#[no_mangle]
pub extern "C" fn Wow64pPfnMapSetPsi(Psi64: ULONGLONG) {
    Wow64pPsi64.store(Psi64 as usize as *mut SERVERINFO, Ordering::Release);
}
#[no_mangle]
pub extern "C" fn Wow64pPfnMapSetGuest(PfnA32: ULONG, PfnW32: ULONG) {
    Wow64pGuestPfnA.store(PfnA32 as usize as *mut ULONG, Ordering::Release);
    Wow64pGuestPfnW.store(PfnW32 as usize as *mut ULONG, Ordering::Release);
}
#[no_mangle]
pub unsafe extern "C" fn Wow64pMapClientProc(mut Proc64: ULONGLONG) -> ULONG {
    let mut A: *const ULONG_PTR = ::core::ptr::null::<ULONG_PTR>();
    let mut W: *const ULONG_PTR = ::core::ptr::null::<ULONG_PTR>();
    let mut i: SIZE_T = 0;
    let Psi64 = Wow64pPsi64.load(Ordering::Acquire);
    let GuestPfnA = Wow64pGuestPfnA.load(Ordering::Acquire);
    let GuestPfnW = Wow64pGuestPfnW.load(Ordering::Acquire);
    if Proc64 == 0
        || Proc64 <= (0xFFFFFFFF) as ULONGLONG
        || Psi64.is_null()
        || GuestPfnA.is_null()
        || GuestPfnW.is_null()
    {
        return Proc64 as ULONG;
    }
    A = &raw const (*Psi64).apfnClientA as *const ULONG_PTR;
    W = &raw const (*Psi64).apfnClientW as *const ULONG_PTR;
    i = (0) as SIZE_T;
    while (i as usize) < (N_PFNCLIENT as usize) {
        if *W.offset(i as isize) == Proc64 {
            return *GuestPfnW.offset(i as isize);
        }
        if *A.offset(i as isize) == Proc64 {
            return *GuestPfnA.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return Proc64 as ULONG;
}
#[no_mangle]
pub unsafe extern "C" fn Wow64pUnmapClientProc(mut Proc32: ULONG) -> ULONGLONG {
    let mut A: *const ULONG_PTR = ::core::ptr::null::<ULONG_PTR>();
    let mut W: *const ULONG_PTR = ::core::ptr::null::<ULONG_PTR>();
    let mut i: SIZE_T = 0;
    let Psi64 = Wow64pPsi64.load(Ordering::Acquire);
    let GuestPfnA = Wow64pGuestPfnA.load(Ordering::Acquire);
    let GuestPfnW = Wow64pGuestPfnW.load(Ordering::Acquire);
    if Proc32 == 0
        || Psi64.is_null()
        || GuestPfnA.is_null()
        || GuestPfnW.is_null()
    {
        return Proc32 as ULONGLONG;
    }
    A = &raw const (*Psi64).apfnClientA as *const ULONG_PTR;
    W = &raw const (*Psi64).apfnClientW as *const ULONG_PTR;
    i = 0 as SIZE_T;
    while (i as usize) < N_PFNCLIENT {
        if *GuestPfnW.offset(i as isize) == Proc32 {
            return *W.offset(i as isize) as ULONGLONG;
        }
        if *GuestPfnA.offset(i as isize) == Proc32 {
            return *A.offset(i as isize) as ULONGLONG;
        }
        i = i.wrapping_add(1);
    }
    return Proc32 as ULONGLONG;
}
