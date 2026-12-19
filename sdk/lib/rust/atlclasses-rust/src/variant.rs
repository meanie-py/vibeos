//! ATL's `CComVariant` (sdk/lib/atl/atlcomcli.h): an owned `VARIANT`, freed with `VariantClear`.
//!
//! Feature `variant`: oleaut32's Variant* calls, which a module without VARIANTs never imports.
//! Ported members are the ones a module names (shlwapi's propbag.cpp: the default constructor,
//! `Copy`, the copy constructor, the destructor) plus `Clear` and `ChangeType`. The typed
//! constructors (`CComVariant(LPCOLESTR)`, `(int, VARENUM)` and the rest) are added when a
//! module calls one, not guessed at.
//!
//! The crate has no dependencies, so the VARIANT is laid out here rather than imported:
//! `vt` + three reserved WORDs, then a union whose widest member is BRECORD (two pointers) and
//! whose alignment is 8 (LONGLONG, DOUBLE). That is 16 bytes on i386 and 24 on 64-bit, the
//! same as oaidl.h's tagVARIANT; the asserts below pin both. Callers hand `as_ptr()` (or a
//! `*const CComVariant` cast) to an island `*const VARIANT` unchanged, which is what ATL's
//! `class CComVariant : public tagVARIANT` permits in C++.

use core::ffi::c_void;

type HRESULT = i32;

extern "system" {
    fn VariantInit(pvarg: *mut c_void);
    fn VariantClear(pvarg: *mut c_void) -> HRESULT;
    fn VariantCopy(dest: *mut c_void, src: *const c_void) -> HRESULT;
    fn VariantChangeType(dest: *mut c_void, src: *const c_void, flags: u16, vt: u16) -> HRESULT;
    fn SysAllocString(psz: *const u16) -> *mut u16;
}

/// `VT_BSTR`.
const VT_BSTR: u16 = 8;

/// `VT_EMPTY`.
const VT_EMPTY: u16 = 0;

#[repr(C, align(8))]
pub struct CComVariant {
    pub vt: u16,
    pub wReserved1: u16,
    pub wReserved2: u16,
    pub wReserved3: u16,
    /// The tagVARIANT union, opaque here: read it through the island's VARIANT accessors.
    pub data: [*mut c_void; 2],
}

const _: () = assert!(core::mem::size_of::<CComVariant>() == 8 + 2 * core::mem::size_of::<usize>());
const _: () = assert!(core::mem::align_of::<CComVariant>() == 8);

impl CComVariant {
    /// `CComVariant()`: `VariantInit(this)`, i.e. VT_EMPTY.
    pub fn new() -> Self {
        let mut v = CComVariant {
            vt: VT_EMPTY,
            wReserved1: 0,
            wReserved2: 0,
            wReserved3: 0,
            data: [core::ptr::null_mut(); 2],
        };
        unsafe { VariantInit(v.as_mut_ptr()) };
        v
    }

    /// `CComVariant(LPCOLESTR lpStr)` (atlcomcli.h): VT_BSTR holding `SysAllocString(lpStr)`.
    /// ReactOS's ATL sets no VT_ERROR on an allocation failure, so neither does this: the
    /// variant is then a VT_BSTR with a null BSTR, which oleaut32 reads as the empty string.
    /// shellfind's `CComVariant searchBar(wszGuid)` (CFindFolder.cpp).
    pub unsafe fn from_olestr(lpStr: *const u16) -> Self {
        let mut v = Self::new();
        v.vt = VT_BSTR;
        v.data[0] = SysAllocString(lpStr) as *mut c_void;
        v
    }

    pub fn as_ptr(&self) -> *const c_void {
        self as *const Self as *const c_void
    }

    pub fn as_mut_ptr(&mut self) -> *mut c_void {
        self as *mut Self as *mut c_void
    }

    /// `HRESULT Clear()`: `VariantClear(this)`.
    pub unsafe fn Clear(&mut self) -> HRESULT {
        VariantClear(self.as_mut_ptr())
    }

    /// `HRESULT Copy(const VARIANT* src)`: `VariantCopy(this, src)`, which clears `this` first.
    /// Generic over the source pointer so an island `*mut VARIANT` passes without a cast.
    pub unsafe fn Copy<T>(&mut self, src: *const T) -> HRESULT {
        VariantCopy(self.as_mut_ptr(), src as *const c_void)
    }

    /// `HRESULT ChangeType(VARTYPE newType, LPVARIANT src = NULL)`: converts `src`, or `this`
    /// when `src` is null, into `this`.
    pub unsafe fn ChangeType<T>(&mut self, newType: u16, src: *const T) -> HRESULT {
        let lp_src = if src.is_null() { self.as_ptr() } else { src as *const c_void };
        VariantChangeType(self.as_mut_ptr(), lp_src, 0, newType)
    }
}

impl Default for CComVariant {
    fn default() -> Self {
        Self::new()
    }
}

/// The copy constructor: `V_VT(this) = VT_EMPTY; Copy(&other);`. As in ATL, a failed
/// `VariantCopy` leaves the copy VT_EMPTY; ATL has no way to report it from a constructor
/// either. A caller that must see the failure uses `new()` + `Copy` instead.
impl Clone for CComVariant {
    fn clone(&self) -> Self {
        let mut v = CComVariant {
            vt: VT_EMPTY,
            wReserved1: 0,
            wReserved2: 0,
            wReserved3: 0,
            data: [core::ptr::null_mut(); 2],
        };
        unsafe { v.Copy(self.as_ptr()) };
        v
    }
}

impl Drop for CComVariant {
    fn drop(&mut self) {
        unsafe { self.Clear() };
    }
}
