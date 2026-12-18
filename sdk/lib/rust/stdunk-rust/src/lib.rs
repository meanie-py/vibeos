//! stdunk — Rust translation of sdk/lib/drivers/sound/stdunk/cunknown.cpp, hand-ported.
//!
//! ReactOS's kernel-mode COM helper: the `CUnknown` base class (stdunk.h) that C++ audio
//! miniports derive from, plus the pool `operator new`/`delete` overloads they allocate with.
//! Its consumers are compiled C++, so this crate is an ABI, not an API. It defines exactly the
//! symbols clang's cunknown.cpp.obj defined, with the same calling conventions, object layout
//! and vtable. Derived classes' constructors call ours and point their vtables at our methods:
//! - `CUnknown::CUnknown(IUnknown*)` C1/C2 and `~CUnknown` D1/D2/D0: thiscall on i386.
//! - `NonDelegatingQueryInterface/AddRef/Release`: STDMETHODIMP, so `__stdcall` (`@N` on i386).
//! - `_ZTV8CUnknown`: offset-to-top, null RTTI (built -fno-rtti), then the five virtual slots.
//! - `operator new(size_t, POOL_TYPE[, ULONG])`, `operator delete(void*[, UINT_PTR])`: cdecl.
//!   size_t mangles `j` on i386 and `y` on 64-bit.
//! - `__cxa_pure_virtual`.
//!
//! Layout (stdunk.h): `{ vptr; LONG m_ref_count; PUNKNOWN m_outer_unknown; }`, i.e. offsets
//! 0/4/8 on i386 and 0/8/16 on 64-bit.
#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]

use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicI32, Ordering};

type NTSTATUS = i32;
type POOL_TYPE = i32; // enum _POOL_TYPE
const STATUS_SUCCESS: NTSTATUS = 0;
const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000Du32 as i32;
/// `'wNcP'`: operator new's default pool tag.
const KCOM_DEFAULT_TAG: u32 = u32::from_be_bytes(*b"wNcP");

extern "system" {
    fn ExAllocatePoolWithTag(pool_type: POOL_TYPE, size: usize, tag: u32) -> *mut c_void;
    fn ExFreePool(p: *mut c_void);
    fn RtlAssert(failed: *mut c_void, file: *mut c_void, line: u32, message: *mut c_char);
}
extern "C" {
    // libcntpr's, as the C's RtlZeroMemory compiled to (AGENTS.md: never written in Rust).
    fn memset(dst: *mut c_void, c: i32, n: usize) -> *mut c_void;
}

/// IUnknown's vtable head, all a CUnknown ever calls on another object (AddRef).
#[repr(C)]
struct IUnknownVtbl {
    QueryInterface: unsafe extern "system" fn(*mut IUnknown, *const c_void, *mut *mut c_void) -> NTSTATUS,
    AddRef: unsafe extern "system" fn(*mut IUnknown) -> u32,
    Release: unsafe extern "system" fn(*mut IUnknown) -> u32,
}
#[repr(C)]
pub struct IUnknown {
    lpVtbl: *const IUnknownVtbl,
}

/// `class CUnknown : public INonDelegatingUnknown` (sdk/include/ddk/stdunk.h).
#[repr(C)]
pub struct CUnknown {
    vptr: *const unsafe extern "system" fn(),
    m_ref_count: i32,
    m_outer_unknown: *mut IUnknown,
}

/// Itanium vtable for CUnknown. The address point (what `vptr` holds) is `query_interface`.
#[repr(C)]
pub struct CUnknownVtable {
    offset_to_top: isize,
    rtti: *const c_void,
    query_interface: unsafe extern "system" fn(*mut CUnknown, *const c_void, *mut *mut c_void) -> NTSTATUS,
    add_ref: unsafe extern "system" fn(*mut CUnknown) -> u32,
    release: unsafe extern "system" fn(*mut CUnknown) -> u32,
    complete_dtor: unsafe extern "C" fn(),
    deleting_dtor: unsafe extern "C" fn(),
}
unsafe impl Sync for CUnknownVtable {}

#[no_mangle]
pub static _ZTV8CUnknown: CUnknownVtable = CUnknownVtable {
    offset_to_top: 0,
    rtti: core::ptr::null(),
    query_interface: _ZN8CUnknown27NonDelegatingQueryInterfaceERK5_GUIDPPv,
    add_ref: _ZN8CUnknown19NonDelegatingAddRefEv,
    release: _ZN8CUnknown20NonDelegatingReleaseEv,
    // Stored type-erased: their real ABI is thiscall on i386, and only C++ calls them.
    complete_dtor: unsafe { core::mem::transmute(_ZN8CUnknownD2Ev as *const ()) },
    deleting_dtor: unsafe { core::mem::transmute(_ZN8CUnknownD0Ev as *const ()) },
};

// ---- operator new / delete -------------------------------------------------------------------

/// `KCOM_New`: a zeroed pool allocation, or null.
#[inline(always)]
unsafe fn kcom_new(size: usize, pool_type: POOL_TYPE, tag: u32) -> *mut c_void {
    let result = ExAllocatePoolWithTag(pool_type, size, tag);
    if !result.is_null() {
        memset(result, 0, size);
    }
    result
}

/// `operator new(size_t, POOL_TYPE)`.
#[cfg_attr(target_pointer_width = "32", export_name = "_Znwj10_POOL_TYPE")]
#[cfg_attr(target_pointer_width = "64", export_name = "_Znwy10_POOL_TYPE")]
pub unsafe extern "C" fn operator_new_pool(size: usize, pool_type: POOL_TYPE) -> *mut c_void {
    kcom_new(size, pool_type, KCOM_DEFAULT_TAG)
}

/// `operator new(size_t, POOL_TYPE, ULONG tag)`.
#[cfg_attr(target_pointer_width = "32", export_name = "_Znwj10_POOL_TYPEm")]
#[cfg_attr(target_pointer_width = "64", export_name = "_Znwy10_POOL_TYPEm")]
pub unsafe extern "C" fn operator_new_pool_tag(size: usize, pool_type: POOL_TYPE, tag: u32) -> *mut c_void {
    kcom_new(size, pool_type, tag)
}

/// `operator delete(void*)`.
#[no_mangle]
pub unsafe extern "C" fn _ZdlPv(ptr: *mut c_void) {
    ExFreePool(ptr);
}

/// `operator delete(void*, UINT_PTR)` (the sized delete).
#[cfg_attr(target_pointer_width = "32", export_name = "_ZdlPvj")]
#[cfg_attr(target_pointer_width = "64", export_name = "_ZdlPvy")]
pub unsafe extern "C" fn operator_delete_sized(ptr: *mut c_void, _size: usize) {
    ExFreePool(ptr);
}

// ---- constructor / destructors: thiscall on i386 -------------------------------------------------

macro_rules! cunknown_special_members {
    ($abi:literal) => {
        /// `CUnknown::CUnknown(PUNKNOWN outer_unknown)` (complete-object C1).
        #[no_mangle]
        pub unsafe extern $abi fn _ZN8CUnknownC1EP8IUnknown(this: *mut CUnknown, outer_unknown: *mut IUnknown) {
            construct(this, outer_unknown)
        }
        /// The base-object constructor C2: identical, CUnknown has no virtual bases.
        #[no_mangle]
        pub unsafe extern $abi fn _ZN8CUnknownC2EP8IUnknown(this: *mut CUnknown, outer_unknown: *mut IUnknown) {
            construct(this, outer_unknown)
        }
        /// `CUnknown::~CUnknown()` complete-object D1: empty.
        #[no_mangle]
        pub unsafe extern $abi fn _ZN8CUnknownD1Ev(_this: *mut CUnknown) {}
        /// The base-object destructor D2: empty.
        #[no_mangle]
        pub unsafe extern $abi fn _ZN8CUnknownD2Ev(_this: *mut CUnknown) {}
        /// The deleting destructor D0: `~CUnknown()` (empty), then `operator delete(this)`.
        #[no_mangle]
        pub unsafe extern $abi fn _ZN8CUnknownD0Ev(this: *mut CUnknown) {
            ExFreePool(this as *mut c_void);
        }
    };
}
#[cfg(target_arch = "x86")]
cunknown_special_members!("thiscall");
#[cfg(not(target_arch = "x86"))]
cunknown_special_members!("C");

#[inline(always)]
unsafe fn construct(this: *mut CUnknown, outer_unknown: *mut IUnknown) {
    (*this).vptr = core::ptr::addr_of!(_ZTV8CUnknown.query_interface) as *const _;
    (*this).m_ref_count = 0;
    // `dynamic_cast<PNONDELEGATINGUNKNOWN>(this)` is an upcast to the primary base: the same
    // address.
    (*this).m_outer_unknown = if !outer_unknown.is_null() { outer_unknown } else { this as *mut IUnknown };
}

// ---- INonDelegatingUnknown (STDMETHODIMP: __stdcall) ---------------------------------------------

#[inline(always)]
unsafe fn ref_count<'a>(this: *mut CUnknown) -> &'a AtomicI32 {
    AtomicI32::from_ptr(core::ptr::addr_of_mut!((*this).m_ref_count))
}

#[no_mangle]
pub unsafe extern "system" fn _ZN8CUnknown19NonDelegatingAddRefEv(this: *mut CUnknown) -> u32 {
    ref_count(this).fetch_add(1, Ordering::SeqCst);
    // The C returns a second read of the count, not InterlockedIncrement's result.
    ref_count(this).load(Ordering::Relaxed) as u32
}

#[no_mangle]
pub unsafe extern "system" fn _ZN8CUnknown20NonDelegatingReleaseEv(this: *mut CUnknown) -> u32 {
    if ref_count(this).fetch_sub(1, Ordering::SeqCst) - 1 == 0 {
        // Resurrect to 1 so a Release from the destructor cannot re-enter, then `delete this`:
        // the VIRTUAL deleting destructor, so a derived class's own runs.
        ref_count(this).fetch_add(1, Ordering::Relaxed);
        let vtbl = (*this).vptr as *const CUnknownVtableSlots;
        call_deleting_dtor((*vtbl).deleting_dtor, this);
        return 0;
    }
    ref_count(this).load(Ordering::Relaxed) as u32
}

/// The vtable from its address point, as a derived object's `vptr` sees it.
#[repr(C)]
struct CUnknownVtableSlots {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: *const c_void,
    complete_dtor: *const c_void,
    deleting_dtor: *const c_void,
}

#[cfg(target_arch = "x86")]
#[inline(always)]
unsafe fn call_deleting_dtor(f: *const c_void, this: *mut CUnknown) {
    let f: unsafe extern "thiscall" fn(*mut CUnknown) = core::mem::transmute(f);
    f(this)
}
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
unsafe fn call_deleting_dtor(f: *const c_void, this: *mut CUnknown) {
    let f: unsafe extern "C" fn(*mut CUnknown) = core::mem::transmute(f);
    f(this)
}

/// `NonDelegatingQueryInterface(REFIID iid, PVOID* ppVoid)`. The C's interface match is under
/// `#if 0` (its "FIXME"). What compiles AddRefs and returns whatever the CALLER left in
/// `*ppVoid`, and fails only when that is null. Kept as is: every miniport overrides this
/// method (DECLARE_STD_UNKNOWN), and a derived class's override is what callers reach. It is
/// odd, but not demonstrably wrong for any caller in the tree.
#[no_mangle]
pub unsafe extern "system" fn _ZN8CUnknown27NonDelegatingQueryInterfaceERK5_GUIDPPv(
    _this: *mut CUnknown,
    _iid: *const c_void,
    ppVoid: *mut *mut c_void,
) -> NTSTATUS {
    let p = *ppVoid as *mut IUnknown;
    if !p.is_null() {
        ((*(*p).lpVtbl).AddRef)(p);
        return STATUS_SUCCESS;
    }
    STATUS_INVALID_PARAMETER
}

/// The C++ runtime's pure-virtual trap: `ASSERT(FALSE)`.
#[no_mangle]
pub unsafe extern "C" fn __cxa_pure_virtual() {
    RtlAssert(
        b"FALSE\0".as_ptr() as *mut c_void,
        concat!(file!(), "\0").as_ptr() as *mut c_void,
        line!(),
        core::ptr::null_mut(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_stdunk_h() {
        let w = core::mem::size_of::<usize>();
        assert_eq!(core::mem::offset_of!(CUnknown, m_ref_count), w);
        assert_eq!(core::mem::offset_of!(CUnknown, m_outer_unknown), 2 * w);
        assert_eq!(core::mem::offset_of!(CUnknownVtable, query_interface), 2 * w);
        assert_eq!(core::mem::offset_of!(CUnknownVtable, deleting_dtor), 6 * w);
        assert_eq!(KCOM_DEFAULT_TAG, 0x774e_6350);
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
