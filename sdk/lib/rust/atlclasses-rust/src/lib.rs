//! ATL's smart pointers, containers and `CStringW`, shared by every translated C++ module.
//!
//! # Why this crate exists
//!
//! shell32 grew the first copy of this surface (`shell32-rust/src/atl.rs`), measured against
//! its own call sites. The C++ apps cluster (mspaint, rapps, charmap_new, fltmc, msconfig_new,
//! cleanmgr, mmc_new, ...) uses the same ATL types, and a per-module copy of `CStringW` is the
//! drift `win32macros-rust` was written to end: N copies, each its own chance to get one wrong.
//! The bodies here are shell32's, with their provenance notes kept; shell32 still carries its
//! own copy and moving it onto this crate is owed.
//!
//! # The type basis is core primitives, deliberately
//!
//! A shared crate cannot depend on any consumer's bindgen island, and must not: `HWND`,
//! `HKEY`, `POSITION` and `HINSTANCE` are NOMINAL pointer types there (`*mut HKEY__`), one per
//! island, and `SIZE_T`/`LONG_PTR` are `c_ulong` on i386 but `c_ulonglong` on 64-bit, never
//! `usize`. So everything here is spelled in types identical in every island: `u16` for
//! `WCHAR`, `i32` for `INT`/`BOOL`, `u32` for `UINT`, raw pointers to those, and `c_void` for
//! handles this crate only ever passes back to its OWN imports. A consumer's `WCHAR` *is*
//! `u16` (a transparent alias), so `CStringW::as_ptr()` feeds an island `LPCWSTR` unchanged.
//!
//! `POSITION` is the one island name this crate DEFINES rather than borrows: a C++ crate's
//! prelude re-exports `atl_rust::POSITION`, which shadows the island's glob, so a `CAtlList`
//! position has one type. `CRegKey` (`HKEY`) is still island-bound and not here: it arrives as
//! an instantiate-in-place macro when a module first needs it.
//!
//! # Resource strings
//!
//! ATL loads `CString` resources from `_AtlBaseModule`'s resource instance: the image ATL is
//! linked into (`&__ImageBase`), the EXE or the DLL. [`resource_instance`] answers the same:
//! whatever a consumer set with [`set_resource_instance`], else [`module_instance`].

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case, non_camel_case_types, clippy::missing_safety_doc)]

#[cfg(feature = "bstr")]
pub mod bstr;
pub mod com;
#[cfg(feature = "com")]
pub mod connpt;
#[cfg(feature = "dll")]
pub mod dll;
#[cfg(feature = "variant")]
pub mod variant;
#[cfg(feature = "variant")]
pub use variant::CComVariant;
pub mod exe;
pub mod registrar;
pub mod shellutils;
pub mod stl;
pub mod win;

use core::ffi::{c_char, c_void};
use core::marker::PhantomData;
use core::sync::atomic::{AtomicPtr, Ordering};

pub type WCHAR = u16;
pub type BOOL = i32;
pub type INT = i32;
pub type UINT = u32;
pub type LPCSTR = *const i8;
pub type LPCWSTR = *const u16;
type HLOCAL = *mut c_void;
type SIZE_T = usize;

/// winnls.h `CP_THREAD_ACP`.
const CP_THREAD_ACP: u32 = 3;

extern "system" {
    fn GetEnvironmentVariableW(lpName: LPCWSTR, lpBuffer: *mut WCHAR, nSize: u32) -> u32;
    fn LocalAlloc(uFlags: u32, uBytes: SIZE_T) -> HLOCAL;
    fn LocalReAlloc(hMem: HLOCAL, uBytes: SIZE_T, uFlags: u32) -> HLOCAL;
    fn LocalFree(hMem: HLOCAL) -> HLOCAL;
    fn MultiByteToWideChar(
        CodePage: u32,
        dwFlags: u32,
        lpMultiByteStr: LPCSTR,
        cbMultiByte: INT,
        lpWideCharStr: *mut WCHAR,
        cchWideChar: INT,
    ) -> INT;
    fn LoadStringW(
        hInstance: *mut c_void,
        uID: UINT,
        lpBuffer: *mut WCHAR,
        cchBufferMax: INT,
    ) -> INT;
    fn WideCharToMultiByte(
        CodePage: u32,
        dwFlags: u32,
        lpWideCharStr: *const WCHAR,
        cchWideChar: INT,
        lpMultiByteStr: *mut u8,
        cbMultiByte: INT,
        lpDefaultChar: *const u8,
        lpUsedDefaultChar: *mut BOOL,
    ) -> INT;
}

// ole32's COM task allocator, only for a module that enables the `com` feature: imported
// unconditionally it made fltmc (no COM at all) an undefined-symbol link on amd64/arm64.
#[cfg(feature = "com")]
extern "system" {
    fn CoTaskMemAlloc(cb: SIZE_T) -> *mut c_void;
    fn CoTaskMemRealloc(pv: *mut c_void, cb: SIZE_T) -> *mut c_void;
    fn CoTaskMemFree(pv: *mut c_void);
}

extern "C" {
    /// wchar.h: under `__cplusplus` (every TU this crate serves) `swprintf` is the
    /// NON-CONFORMING two-fixed-argument form, with no `count`. The C99 spelling would shift
    /// every variadic argument by one slot.
    #[doc(hidden)]
    pub fn swprintf(buffer: *mut WCHAR, format: *const WCHAR, ...) -> INT;
}

static RESOURCE_INSTANCE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

/// `_AtlBaseModule.SetResourceInstance` — a DLL consumer passes its own `hInstance` (from
/// `DllMain`), so `CStringW::LoadStringW` reads the DLL's string table, not the host EXE's.
pub fn set_resource_instance(h: *mut c_void) {
    RESOURCE_INSTANCE.store(h, Ordering::Relaxed);
}

extern "C" {
    /// The linker's symbol for the image that contains it -- the module's own, EXE or DLL.
    static __ImageBase: u8;
}

/// `_AtlBaseModule.GetModuleInstance()`: CAtlBaseModule's constructor sets
/// `m_hInst = reinterpret_cast<HINSTANCE>(&__ImageBase)`, the image this code is linked into.
pub fn module_instance() -> *mut c_void {
    core::ptr::addr_of!(__ImageBase) as *mut c_void
}

/// ATL's `_AtlBaseModule` global, for the C++ spelling `_AtlBaseModule.GetResourceInstance()`.
/// The handles are generic over the pointee, so each call site gets the island's own
/// `HINSTANCE` (`*mut HINSTANCE__`) without a cast.
pub struct CAtlBaseModule;

#[allow(non_upper_case_globals)]
pub static _AtlBaseModule: CAtlBaseModule = CAtlBaseModule;

impl CAtlBaseModule {
    pub fn GetModuleInstance<T>(&self) -> *mut T {
        module_instance().cast()
    }
    pub fn GetResourceInstance<T>(&self) -> *mut T {
        resource_instance().cast()
    }
}

/// `_AtlBaseModule.GetResourceInstance()`: the instance set above, else this image.
pub fn resource_instance() -> *mut c_void {
    let h = RESOURCE_INSTANCE.load(Ordering::Relaxed);
    if h.is_null() {
        // CAtlBaseModule's `m_hInstResource = &__ImageBase`: the image this code is linked
        // into. `GetModuleHandleW(NULL)` was the same for an EXE but the HOST process for a
        // DLL, whose CString::LoadString would then read Explorer's string table.
        module_instance()
    } else {
        h
    }
}

/// `IUnknown::Release` through the vtable. Every COM interface begins with a vtable pointer
/// whose slot 2 is `Release`, so this is ABI-sound for any interface pointer and is exactly
/// ATL's `CComPtrBase::Release`. It is NOT sound for a non-COM pointee.
unsafe fn com_release(p: *mut c_void) {
    type Release = unsafe extern "system" fn(*mut c_void) -> u32;
    let vtbl = *(p as *const *const Release);
    (*vtbl.add(2))(p);
}

/// `CStringT::Format(pszFormat, ...)` for any arity: `atl_format!(s, fmt, a, b, ..)`.
///
/// Each argument is evaluated exactly ONCE, into a local, before the sizing call
/// (`_scwprintf`) and the printing call (`swprintf`) both read it. The shell32 copy used
/// fixed-arity `FormatStr2`/`FormatStr4` methods instead of a macro for exactly that reason,
/// and they are kept; this is the same guarantee for an arity they do not cover. Under
/// `__cplusplus` `swprintf` takes no count, so the buffer is sized first.
#[macro_export]
macro_rules! atl_format {
    ($s:expr, $fmt:expr $(, $a:expr)* $(,)?) => {
        $crate::atl_format!(@bind $s, $fmt, [],
            [__a0 __a1 __a2 __a3 __a4 __a5 __a6 __a7 __a8 __a9 __a10 __a11 __a12 __a13 __a14
             __a15] $(, $a)*)
    };
    // Every value is bound as a `match` SCRUTINEE, never a `let`: a temporary in a scrutinee
    // lives until the end of the match, a temporary in a `let` initializer dies at its `;`.
    // `atl_format!(s, CStringW::from_resource(IDS_X).GetString(), ..)` (mspaint's SetFileInfo)
    // read a freed buffer through `let __fmt = ..` and set an empty window title.
    (@bind $s:expr, $fmt:expr, [$($done:ident)*], [$n:ident $($names:ident)*], $a:expr
        $(, $rest:expr)*) => {
        match $crate::VaPromote::va_promote($a) {
            $n => $crate::atl_format!(@bind $s, $fmt, [$($done)* $n], [$($names)*] $(, $rest)*),
        }
    };
    (@bind $s:expr, $fmt:expr, [$($done:ident)*], [$($names:ident)*]) => {
        match $fmt {
            __fmt => {
                let __fmt: *const u16 = __fmt;
                let __s: &mut $crate::CStringW = &mut $s;
                let __need = $crate::_scwprintf(__fmt $(, $done)*);
                let __buf = __s.format_begin_pub(__need);
                if !__buf.is_null() {
                    $crate::swprintf(__buf, __fmt $(, $done)*);
                    __s.ReleaseBuffer();
                }
            }
        }
    };
}

/// C's default argument promotions for a `...` argument: float becomes double, and the
/// integer types narrower than `int` become `int`. `atl_format!` hands its arguments to a C
/// variadic, where an `f32` does not compile (mspaint's `newWidth / g_xDpi`) and a narrow
/// integer would be read back as an `int` the callee never got.
pub trait VaPromote {
    type Out;
    fn va_promote(self) -> Self::Out;
}
macro_rules! va_promote_as {
    ($($t:ty => $o:ty),* $(,)?) => {$(
        impl VaPromote for $t {
            type Out = $o;
            #[inline(always)]
            fn va_promote(self) -> $o { self as $o }
        }
    )*};
}
va_promote_as!(
    f32 => f64, f64 => f64, i8 => i32, u8 => i32, i16 => i32, u16 => i32, i32 => i32,
    u32 => u32, i64 => i64, u64 => u64, isize => isize, usize => usize,
);
impl<T> VaPromote for *const T {
    type Out = *const T;
    #[inline(always)]
    fn va_promote(self) -> *const T {
        self
    }
}
impl<T> VaPromote for *mut T {
    type Out = *mut T;
    #[inline(always)]
    fn va_promote(self) -> *mut T {
        self
    }
}

/// `CStringT::Format(UINT nFormatID, ...)` -- cstringt.h: the format is a string-table entry
/// (`strSize.Format(IDS_FILESIZE, g_fileSize)`), loaded from the module's resources and then
/// formatted as `atl_format!` does. ATL's ATLENSURE throws when the load fails; this formats
/// the empty string instead, so the result is empty rather than an exception nobody catches.
#[macro_export]
macro_rules! atl_format_id {
    ($s:expr, $id:expr $(, $a:expr)* $(,)?) => {{
        let mut __f = $crate::CStringW::new();
        __f.LoadStringW(($id) as u32);
        $crate::atl_format!($s, __f.GetString() $(, $a)*);
    }};
}

// -------------------------------------------------------------------------------------------
// Everything below is shell32-rust/src/atl.rs, with the island imports replaced by the
// primitive basis above.
// -------------------------------------------------------------------------------------------

/// `LMEM_FIXED` — LocalAlloc returns a pointer, not a movable handle. winbase.h.
const LMEM_FIXED: u32 = 0x0000;
/// `LMEM_MOVEABLE` — required by LocalReAlloc to grow a block in place. winbase.h.
const LMEM_MOVEABLE: u32 = 0x0002;

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn realloc(p: *mut c_void, size: usize) -> *mut c_void;
    fn free(p: *mut c_void);
}

// -------------------------------------------------------------------------------------------
// Allocator policies
// -------------------------------------------------------------------------------------------

/// ATL's allocator policy: the third parameter of `CHeapPtr` and friends.
///
/// ATL spells these as static members, so they take no `self` and the policy type is never
/// instantiated. Kept that way here — the policy is a marker, and `CHeapPtr` holds it in a
/// `PhantomData` so the wrapper stays pointer-sized (see invariant 2 above).
pub trait CAllocator {
    /// Byte count, not element count — the element arithmetic lives in `CHeapPtr::Allocate`.
    unsafe fn Allocate(nBytes: usize) -> *mut c_void;
    unsafe fn Reallocate(p: *mut c_void, nBytes: usize) -> *mut c_void;
    unsafe fn Free(p: *mut c_void);
}

/// `CCRTAllocator` — malloc/realloc/free. ATL's default for `CHeapPtr`.
pub struct CCRTAllocator;

impl CAllocator for CCRTAllocator {
    unsafe fn Allocate(nBytes: usize) -> *mut c_void {
        malloc(nBytes)
    }
    unsafe fn Reallocate(p: *mut c_void, nBytes: usize) -> *mut c_void {
        realloc(p, nBytes)
    }
    unsafe fn Free(p: *mut c_void) {
        free(p)
    }
}

/// `CLocalAllocator` — LocalAlloc/LocalReAlloc/LocalFree.
///
/// shell32 uses this where the buffer is handed to (or received from) a Win32 API that
/// documents LocalFree as its release call — `FormatMessage`, `CommandLineToArgvW`.
pub struct CLocalAllocator;

impl CAllocator for CLocalAllocator {
    unsafe fn Allocate(nBytes: usize) -> *mut c_void {
        LocalAlloc(LMEM_FIXED, nBytes as SIZE_T) as *mut c_void
    }
    unsafe fn Reallocate(p: *mut c_void, nBytes: usize) -> *mut c_void {
        // LocalReAlloc refuses a null block; ATL's policy allocates instead.
        if p.is_null() {
            return Self::Allocate(nBytes);
        }
        LocalReAlloc(p as HLOCAL, nBytes as SIZE_T, LMEM_MOVEABLE) as *mut c_void
    }
    unsafe fn Free(p: *mut c_void) {
        LocalFree(p as HLOCAL);
    }
}

/// `CComAllocator` — CoTaskMemAlloc/Realloc/Free, the COM task allocator (feature `com`).
///
/// This is the one that matters most here: shell32's PIDLs are `SHAlloc`ed, and `SHAlloc` IS
/// the COM task allocator, so `CComHeapPtr<ITEMIDLIST>` frees a PIDL correctly.
#[cfg(feature = "com")]
pub struct CComAllocator;

#[cfg(feature = "com")]
impl CAllocator for CComAllocator {
    unsafe fn Allocate(nBytes: usize) -> *mut c_void {
        CoTaskMemAlloc(nBytes as SIZE_T)
    }
    unsafe fn Reallocate(p: *mut c_void, nBytes: usize) -> *mut c_void {
        CoTaskMemRealloc(p, nBytes as SIZE_T)
    }
    unsafe fn Free(p: *mut c_void) {
        CoTaskMemFree(p)
    }
}

// -------------------------------------------------------------------------------------------
// CHeapPtr / CComHeapPtr
// -------------------------------------------------------------------------------------------

/// `CHeapPtr<T, Allocator>` — an owning pointer to a heap block, freed by the policy.
///
/// Measured surface: `new()`, `Allocate(n)`, `Attach(p)`, `Detach()`, `Free()`, and the
/// `&ptr as *mut _ as *mut *mut T` address-of idiom (invariant 2).
#[repr(transparent)]
pub struct CHeapPtr<T, A: CAllocator = CCRTAllocator> {
    pub m_pData: *mut T,
    _alloc: PhantomData<A>,
}

/// `CComHeapPtr<T>` — `CHeapPtr` on the COM task allocator. In ATL this is a derived class;
/// an alias is the faithful spelling in Rust because it adds no members of its own.
#[cfg(feature = "com")]
pub type CComHeapPtr<T> = CHeapPtr<T, CComAllocator>;

impl<T, A: CAllocator> CHeapPtr<T, A> {
    /// The default constructor: an empty pointer. ATL's one-argument `CHeapPtr(T*)` attaches
    /// instead — that is `from_raw`, because Rust has no overloading.
    pub const fn new() -> Self {
        Self {
            m_pData: core::ptr::null_mut(),
            _alloc: PhantomData,
        }
    }

    /// ATL's `CHeapPtr(T* pData)` — takes ownership of an already-allocated block.
    pub const fn from_raw(p: *mut T) -> Self {
        Self {
            m_pData: p,
            _alloc: PhantomData,
        }
    }

    /// ATL's `Allocate(nElements = 1)`: allocates `nElements * sizeof(T)` bytes.
    ///
    /// Returns `BOOL`, as ATL does, and NOT `bool`. That is deliberate: a call site written
    /// `if !p.Allocate(n)` is a translation artifact rather than a faithful rendering of the
    /// C++, and returning `BOOL` makes it a loud type error instead of silently flipping the
    /// bits of a success code.
    ///
    /// Like ATL, this leaks any block already held — the C++ only calls it on a fresh pointer.
    pub unsafe fn Allocate(&mut self, nElements: usize) -> BOOL {
        let bytes = nElements.wrapping_mul(core::mem::size_of::<T>());
        self.m_pData = A::Allocate(bytes) as *mut T;
        (!self.m_pData.is_null()) as BOOL
    }

    /// ATL's `Reallocate(nElements)`. Preserves the old block if the allocator moves it.
    pub unsafe fn Reallocate(&mut self, nElements: usize) -> BOOL {
        let bytes = nElements.wrapping_mul(core::mem::size_of::<T>());
        let p = A::Reallocate(self.m_pData as *mut c_void, bytes) as *mut T;
        if p.is_null() {
            return 0;
        }
        self.m_pData = p;
        1
    }

    /// ATL's `ReallocateBytes(nBytes)` (atlalloc.h): `Reallocate` by a byte count, for a
    /// buffer whose size is not a whole number of `T` (mspaint's point list sizes in bytes).
    pub unsafe fn ReallocateBytes(&mut self, nBytes: usize) -> BOOL {
        let p = A::Reallocate(self.m_pData as *mut c_void, nBytes) as *mut T;
        if p.is_null() {
            return 0;
        }
        self.m_pData = p;
        1
    }

    /// ATL's `Attach(T*)`: free whatever is held, then take ownership of `p`.
    pub unsafe fn Attach(&mut self, p: *mut T) {
        if !self.m_pData.is_null() {
            A::Free(self.m_pData as *mut c_void);
        }
        self.m_pData = p;
    }

    /// ATL's `Detach()`: give up ownership without freeing, and return the raw pointer.
    pub fn Detach(&mut self) -> *mut T {
        let p = self.m_pData;
        self.m_pData = core::ptr::null_mut();
        p
    }

    /// ATL's `Free()`: release the block and become empty. Safe to call more than once.
    pub unsafe fn Free(&mut self) {
        if !self.m_pData.is_null() {
            A::Free(self.m_pData as *mut c_void);
            self.m_pData = core::ptr::null_mut();
        }
    }

    pub fn is_null(&self) -> bool {
        self.m_pData.is_null()
    }

    /// The raw pointer, without giving up ownership — ATL's `operator T*`.
    pub fn as_ptr(&self) -> *mut T {
        self.m_pData
    }

    /// `CHeapPtrBase::operator&()` — `T**` for an out-parameter. Same debug-only ATL assert as
    /// `CComPtr::GetAddressOf`, and the same reason it is not a panic here.
    pub fn put(&mut self) -> *mut *mut T {
        core::ptr::addr_of_mut!(self.m_pData)
    }

    /// The translation emits all three spellings of ATL's two accessors; these are `as_ptr`
    /// and `put` under the names `CComPtr` uses, so a call site reads the same either way.
    pub fn Get(&self) -> *mut T {
        self.m_pData
    }
    pub fn GetAddressOf(&mut self) -> *mut *mut T {
        core::ptr::addr_of_mut!(self.m_pData)
    }
}

/// `operator T*()` as the translator spells it for a `CHeapPtr<WCHAR>`: by the typedef the
/// C++ converts to.
impl<A: CAllocator> CHeapPtr<u16, A> {
    pub fn op_to_LPWSTR(&self) -> *mut u16 {
        self.m_pData
    }
    pub fn op_to_LPCWSTR(&self) -> *const u16 {
        self.m_pData
    }
}

impl<T, A: CAllocator> core::ops::Deref for CHeapPtr<T, A> {
    type Target = *mut T;
    fn deref(&self) -> &*mut T {
        &self.m_pData
    }
}

impl<T, A: CAllocator> Default for CHeapPtr<T, A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, A: CAllocator> Drop for CHeapPtr<T, A> {
    fn drop(&mut self) {
        if !self.m_pData.is_null() {
            unsafe { A::Free(self.m_pData as *mut c_void) };
            self.m_pData = core::ptr::null_mut();
        }
    }
}

// -------------------------------------------------------------------------------------------
// CComPtr
// -------------------------------------------------------------------------------------------

/// `CComPtr<T>` — an owning COM interface pointer; `Release`d on drop.
///
/// `T` must be a COM interface (first member a vtable pointer whose slot 2 is `Release`); see
/// the module header for why that makes the `IUnknown` cast sound.
///
/// The field is named `p` because ATL names it `p` and the translated code reads it directly.
#[repr(transparent)]
pub struct CComPtr<T> {
    pub p: *mut T,
}

impl<T> CComPtr<T> {
    /// ATL's default constructor — a null interface pointer.
    pub const fn new() -> Self {
        Self {
            p: core::ptr::null_mut(),
        }
    }

    /// Spelled `null()` at some call sites; same thing, kept so both idioms compile.
    pub const fn null() -> Self {
        Self::new()
    }

    /// Takes ownership of an interface pointer that the caller already holds a reference to.
    /// This does NOT AddRef, matching ATL's `Attach`.
    pub const fn from_raw(p: *mut T) -> Self {
        Self { p }
    }

    /// ATL's `CComPtr(T* lp)` constructor: hold `p` WITH a reference of its own (AddRef).
    /// zipfldr's `DoDeleteItems(CComPtr<IDataObject>(pdtobj))` went through `from_raw`, and
    /// the temporary's Release then dropped a reference the callback never owned.
    pub unsafe fn from_addref(p: *mut T) -> Self {
        if !p.is_null() {
            com::com_add_ref(p as *mut c_void);
        }
        Self { p }
    }

    /// ATL's `Attach(T*)`: release the current interface, then adopt `p` without AddRef'ing.
    pub unsafe fn Attach(&mut self, p: *mut T) {
        if !self.p.is_null() {
            com_release(self.p as *mut c_void);
        }
        self.p = p;
    }

    /// ATL's `operator=(T*)`: AddRef the new pointer, release the old, hold the new.
    pub unsafe fn assign(&mut self, p: *mut T) {
        if !p.is_null() {
            com::com_add_ref(p as *mut c_void);
        }
        let old = core::mem::replace(&mut self.p, p);
        if !old.is_null() {
            com_release(old as *mut c_void);
        }
    }

    /// ATL's `Detach()`: surrender the reference to the caller without releasing it.
    pub fn Detach(&mut self) -> *mut T {
        let p = self.p;
        self.p = core::ptr::null_mut();
        p
    }

    /// ATL's `Release()`: drop the reference and become null. Safe to call more than once.
    pub unsafe fn Release(&mut self) {
        if !self.p.is_null() {
            com_release(self.p as *mut c_void);
            self.p = core::ptr::null_mut();
        }
    }

    pub fn is_null(&self) -> bool {
        self.p.is_null()
    }

    /// The raw interface pointer, ownership retained — ATL's `operator T*`.
    pub fn as_ptr(&self) -> *mut T {
        self.p
    }

    /// ATL's `operator T*` under its explicit name; the translation emits both spellings.
    pub fn Get(&self) -> *mut T {
        self.p
    }

    /// ATL's `operator&()` — `T**` for an out-parameter. ATL asserts the pointer is empty
    /// first (writing through it would leak the old reference); the assert is a debug-only
    /// check in C++ and is not reproduced as a panic in a shipping DLL.
    pub fn GetAddressOf(&mut self) -> *mut *mut T {
        core::ptr::addr_of_mut!(self.p)
    }

    /// `GetAddressOf` under the spelling the translation also emits, for the same reason
    /// `Get` sits beside `as_ptr` above: one ATL operator, two renderings.
    pub fn as_mut_ptr(&mut self) -> *mut *mut T {
        self.GetAddressOf()
    }
}

/// ATL's `operator->`. This yields the INTERFACE, not a method: the crate uses the C `lpVtbl`
/// shape, so a call still goes through the vtable — `((*(*p).lpVtbl).Method)(p, ..)`. A
/// translated `p.Method(..)` is therefore a call-site defect to rewrite, not a missing impl,
/// and giving `CComPtr` a `Deref` here is what makes that distinction a compile error rather
/// than a silent resolution to something else.
impl<T> core::ops::Deref for CComPtr<T> {
    type Target = *mut T;
    fn deref(&self) -> &*mut T {
        &self.p
    }
}

impl<T> Default for CComPtr<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for CComPtr<T> {
    fn drop(&mut self) {
        if !self.p.is_null() {
            unsafe {
                com_release(self.p as *mut c_void);
            }
            self.p = core::ptr::null_mut();
        }
    }
}

// -------------------------------------------------------------------------------------------
// CSimpleArray
// -------------------------------------------------------------------------------------------

/// `CSimpleArray<T>` — ATL's growable array.
///
/// Measured surface: `new()`, `Add(t)`, `GetSize()`, `GetData()`. The crate is `no_std` with
/// no `alloc`, so the storage comes from the CRT allocator, which is also what ATL uses.
///
/// This is NOT zeroable-and-then-used: unlike the pointer types it is only ever built by
/// `new()`. It still holds a raw pointer rather than a `Vec` so that a stray
/// `core::mem::zeroed()` would be merely empty rather than UB.
pub struct CSimpleArray<T> {
    m_aT: *mut T,
    m_nSize: i32,
    m_nAllocSize: i32,
}

impl<T> CSimpleArray<T> {
    pub const fn new() -> Self {
        Self {
            m_aT: core::ptr::null_mut(),
            m_nSize: 0,
            m_nAllocSize: 0,
        }
    }

    /// ATL's `Add`: append, growing geometrically. Returns FALSE if the allocation failed —
    /// ATL's contract, and the call sites check it.
    pub fn Add(&mut self, t: T) -> BOOL {
        // SAFETY: m_aT is this array's CRT block of m_nAllocSize elements, the first m_nSize
        // initialized (the fields are private and change only here and in RemoveAt/RemoveAll).
        unsafe {
            if self.m_nSize == self.m_nAllocSize {
                // ATL grows by max(alloc/2, 1); the first growth lands on 1.
                let grow = if self.m_nAllocSize / 2 > 1 {
                    self.m_nAllocSize / 2
                } else {
                    1
                };
                let n = self.m_nAllocSize + grow;
                let bytes = (n as usize).wrapping_mul(core::mem::size_of::<T>());
                let p = CCRTAllocator::Reallocate(self.m_aT as *mut c_void, bytes) as *mut T;
                if p.is_null() {
                    return 0;
                }
                self.m_aT = p;
                self.m_nAllocSize = n;
            }
            core::ptr::write(self.m_aT.add(self.m_nSize as usize), t);
        }
        self.m_nSize += 1;
        1
    }

    /// ATL's `RemoveAt`: drop the element, then shift the tail down. The `drop_in_place`
    /// matters for an owning element (`CSimpleMap<CStringW, CStringW>`); ATL runs the
    /// destructor here too, and `copy` alone would leak the removed value's buffer.
    pub fn RemoveAt(&mut self, nIndex: i32) -> BOOL {
        if nIndex < 0 || nIndex >= self.m_nSize {
            return 0;
        }
        // SAFETY: nIndex < m_nSize, so the element and the tail behind it are initialized;
        // the size drops by one once the hole is closed.
        unsafe {
            core::ptr::drop_in_place(self.m_aT.add(nIndex as usize));
            let remaining = (self.m_nSize - nIndex - 1) as usize;
            if remaining > 0 {
                core::ptr::copy(
                    self.m_aT.add(nIndex as usize + 1),
                    self.m_aT.add(nIndex as usize),
                    remaining,
                );
            }
        }
        self.m_nSize -= 1;
        1
    }

    /// The initialized elements.
    fn as_slice(&self) -> &[T] {
        if self.m_aT.is_null() {
            return &[];
        }
        // SAFETY: the first m_nSize elements of m_aT are initialized (see `Add`).
        unsafe { core::slice::from_raw_parts(self.m_aT, self.m_nSize as usize) }
    }

    fn as_mut_slice(&mut self) -> &mut [T] {
        if self.m_aT.is_null() {
            return &mut [];
        }
        // SAFETY: as `as_slice`; `&mut self` makes the borrow exclusive.
        unsafe { core::slice::from_raw_parts_mut(self.m_aT, self.m_nSize as usize) }
    }

    pub fn GetSize(&self) -> i32 {
        self.m_nSize
    }

    pub fn GetData(&self) -> *mut T {
        self.m_aT
    }

    pub fn RemoveAll(&mut self) {
        unsafe {
            for i in 0..self.m_nSize {
                core::ptr::drop_in_place(self.m_aT.add(i as usize));
            }
            if !self.m_aT.is_null() {
                CCRTAllocator::Free(self.m_aT as *mut c_void);
            }
        }
        self.m_aT = core::ptr::null_mut();
        self.m_nSize = 0;
        self.m_nAllocSize = 0;
    }
}

impl<T: Clone> Clone for CSimpleArray<T> {
    /// `operator=(const CSimpleArray&)` / the copy constructor (atlsimpcoll.h): a new array of
    /// copies. Assigning the clone drops the old contents first, as the C++'s RemoveAll does.
    fn clone(&self) -> Self {
        let mut out = CSimpleArray::new();
        for t in self.as_slice() {
            out.Add(t.clone());
        }
        out
    }
}

impl<T> core::ops::Index<usize> for CSimpleArray<T> {
    type Output = T;
    /// `T& operator[](int nIndex)` (atlsimpcoll.h). The C++ is unchecked behind an
    /// `ATLASSERT(0 <= nIndex && nIndex < m_nCount)`; out of range here is a panic, not a read
    /// past the block.
    fn index(&self, i: usize) -> &T {
        &self.as_slice()[i]
    }
}

impl<T> core::ops::IndexMut<usize> for CSimpleArray<T> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.as_mut_slice()[i]
    }
}

impl<T: PartialEq> CSimpleArray<T> {
    /// `Find(const T& t)` — atlsimpcoll.h: the index of the first equal element, or -1.
    pub fn Find(&self, t: &T) -> i32 {
        self.FindWith(t, |a, b| a == b)
    }
}

impl<T> CSimpleArray<T> {
    /// `Find` with the array's `TEqual` spelled out, for an element type with no Rust
    /// `PartialEq`: the island's `GUID` (shellbars' `CSimpleArray<GUID>`, whose
    /// CSimpleArrayEqualHelper is GUID's `operator==`, i.e. IsEqualGUID).
    pub fn FindWith(&self, t: &T, equal: impl Fn(&T, &T) -> bool) -> i32 {
        self.as_slice().iter().position(|e| equal(e, t)).map_or(-1, |i| i as i32)
    }
}

impl<T> Default for CSimpleArray<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for CSimpleArray<T> {
    fn drop(&mut self) {
        self.RemoveAll();
    }
}

/// ATL's `operator[]`, as a POINTER rather than a reference.
///
/// The C++ call sites take the element's ADDRESS (`ReleaseStgMedium(&m_Storage[n])`), so a
/// raw pointer is what the translation actually wants; `&arr[n]` becomes `arr.GetAt(n)` and
/// `arr[n]` becomes `(*arr.GetAt(n))`. Out of range returns null — ATL asserts, which is a
/// no-op in a release build, and a null deref faults at the site instead of silently
/// reading whatever follows the allocation.
impl<T> CSimpleArray<T> {
    pub fn GetAt(&self, nIndex: i32) -> *mut T {
        if nIndex < 0 || nIndex >= self.m_nSize {
            return core::ptr::null_mut();
        }
        // In bounds (checked above); derived from m_aT so the caller may write through it.
        self.m_aT.wrapping_add(nIndex as usize)
    }
}

// -------------------------------------------------------------------------------------------
// CAtlArray
// -------------------------------------------------------------------------------------------

/// `CAtlArray<E>` — atlcoll.h's growable array, indexed by `size_t`.
///
/// Measured surface (fontext): `new()`, `Add(e)` (returns the new index), `GetCount()`,
/// `GetAt(i)` for `arr[i]` / `&arr[i]` (a pointer, as `CSimpleArray::GetAt`), `GetData()`,
/// `RemoveAll()`. Storage is the CRT allocator, as ATL's `malloc`. ATL throws
/// `E_OUTOFMEMORY` from `Add`; this `no_std` crate has no unwinding, so a failed `Add`
/// drops the element and returns `usize::MAX`, which no index can be.
///
/// **Exceeds the C:** ReactOS's `GrowAllocatedData` computes a geometric size and then
/// allocates only `nNewSize`, so every `Add` reallocates and copies the whole array; this
/// grows by half, which is what the dead `allocSize` meant.
pub struct CAtlArray<T> {
    m_pData: *mut T,
    m_Size: usize,
    m_AllocatedSize: usize,
}

impl<T> CAtlArray<T> {
    pub const fn new() -> Self {
        Self { m_pData: core::ptr::null_mut(), m_Size: 0, m_AllocatedSize: 0 }
    }

    pub fn Add(&mut self, element: T) -> usize {
        // SAFETY: m_pData is this array's CRT block of m_AllocatedSize elements, the first
        // m_Size initialized (private fields, changed only by Add/SetCount/RemoveAll).
        unsafe {
            if self.m_Size >= self.m_AllocatedSize {
                let n = (self.m_AllocatedSize + self.m_AllocatedSize / 2).max(self.m_Size + 1);
                let bytes = n.wrapping_mul(core::mem::size_of::<T>());
                let p = CCRTAllocator::Reallocate(self.m_pData as *mut c_void, bytes) as *mut T;
                if p.is_null() {
                    drop(element);
                    return usize::MAX;
                }
                self.m_pData = p;
                self.m_AllocatedSize = n;
            }
            core::ptr::write(self.m_pData.add(self.m_Size), element);
        }
        self.m_Size += 1;
        self.m_Size - 1
    }

    pub fn GetCount(&self) -> usize {
        self.m_Size
    }

    /// `SetCount(nNewSize)`: grow (new elements value-initialized -- ATL's placement `new E`
    /// leaves a POD indeterminate; zipfldr reads every byte only after unzip fills it) or
    /// shrink (the removed elements destroyed). FALSE when the allocation fails.
    pub fn SetCount(&mut self, nNewSize: usize) -> bool
    where
        T: Default,
    {
        // SAFETY: as `Add`: the first m_Size of m_AllocatedSize elements are initialized.
        unsafe {
            if nNewSize < self.m_Size {
                for i in nNewSize..self.m_Size {
                    core::ptr::drop_in_place(self.m_pData.add(i));
                }
                self.m_Size = nNewSize;
                return true;
            }
            if nNewSize > self.m_AllocatedSize {
                let bytes = nNewSize.wrapping_mul(core::mem::size_of::<T>());
                let p = CCRTAllocator::Reallocate(self.m_pData as *mut c_void, bytes) as *mut T;
                if p.is_null() {
                    return false;
                }
                self.m_pData = p;
                self.m_AllocatedSize = nNewSize;
            }
            for i in self.m_Size..nNewSize {
                core::ptr::write(self.m_pData.add(i), T::default());
            }
        }
        self.m_Size = nNewSize;
        true
    }

    pub fn IsEmpty(&self) -> bool {
        self.m_Size == 0
    }

    /// `operator[]` as a pointer; null out of range (ATL asserts, a no-op in release).
    pub fn GetAt(&self, iElement: usize) -> *mut T {
        if iElement >= self.m_Size {
            return core::ptr::null_mut();
        }
        // In bounds (checked above); derived from m_pData so the caller may write through it.
        self.m_pData.wrapping_add(iElement)
    }

    pub fn GetData(&self) -> *mut T {
        self.m_pData
    }

    pub fn RemoveAll(&mut self) {
        unsafe {
            for i in 0..self.m_Size {
                core::ptr::drop_in_place(self.m_pData.add(i));
            }
            if !self.m_pData.is_null() {
                CCRTAllocator::Free(self.m_pData as *mut c_void);
            }
        }
        self.m_pData = core::ptr::null_mut();
        self.m_Size = 0;
        self.m_AllocatedSize = 0;
    }
}

impl<T> Drop for CAtlArray<T> {
    fn drop(&mut self) {
        self.RemoveAll();
    }
}

// -------------------------------------------------------------------------------------------
// CSimpleMap
// -------------------------------------------------------------------------------------------

/// `CSimpleMap<K, V>` — ATL's association list (`atlsimpcoll.h`), a LINEAR array of pairs.
///
/// Not a hash map: `FindKey` scans, so every lookup is O(n) and insertion order is preserved.
/// Callers that sort through it (CDefView's `SelectionMoveCompareFunc` runs one `Lookup` per
/// comparison) inherit that cost, which is ATL's behaviour and not something to "fix" here.
///
/// Measured surface: `new()`, `Add(k, v)`, `Lookup(k)`, `FindKey(k)`, `GetSize()`.
///
/// `Lookup` returns `V::default()` for an absent key — ATL returns a value-initialized
/// `TVal()`, which for the integer instantiations the tree uses is 0. That is
/// indistinguishable from a stored zero BY DESIGN in ATL; check `FindKey` first when the
/// difference matters.
pub struct CSimpleMap<K, V, E = CSimpleMapEqualHelper> {
    m_Pairs: CSimpleArray<CSimpleMapPair<K, V>>,
    _equal: core::marker::PhantomData<E>,
}

/// ATL's `TEqual` parameter (atlsimpcoll.h): how `FindKey` compares keys. The default,
/// `CSimpleMapEqualHelper`, is `operator==`. A module passes its own when equality is not
/// identity: shlwapi's `CPropMapEqual` makes property-bag names case-insensitive, so with
/// `==` a `Read("Mode")` after `Write("mode")` would miss. Only `IsEqualKey` is here because
/// only `FindKey` is ported; `FindVal`'s `IsEqualValue` is added when a module calls it.
pub trait CSimpleMapEqual<K> {
    fn IsEqualKey(k1: &K, k2: &K) -> bool;
}

/// `CSimpleMapEqualHelper<TKey, TVal>`: `k1 == k2`.
pub struct CSimpleMapEqualHelper;

impl<K: PartialEq> CSimpleMapEqual<K> for CSimpleMapEqualHelper {
    fn IsEqualKey(k1: &K, k2: &K) -> bool {
        k1 == k2
    }
}

/// One key/value cell. ATL keeps these in a `CSimpleArray<Pair>`; so do we, so that growth,
/// allocator, and failure behaviour are the array's and stay in one place.
pub struct CSimpleMapPair<K, V> {
    pub key: K,
    pub val: V,
}

impl<K, V, E> CSimpleMap<K, V, E> {
    pub const fn new() -> Self {
        Self {
            m_Pairs: CSimpleArray::new(),
            _equal: core::marker::PhantomData,
        }
    }

    /// `&GetValueAt(index)`: the stored value in place, or null when out of range. ATL's
    /// `GetValueAt` returns a reference, and a caller that hands it to `VariantCopy` must not
    /// go through a by-value copy first (that copy can fail and would be lost).
    pub fn GetValuePtrAt(&self, index: i32) -> *mut V {
        let pair = self.m_Pairs.GetAt(index);
        if pair.is_null() {
            return core::ptr::null_mut();
        }
        // The field's address inside the element, keeping the array block's provenance.
        pair.wrapping_byte_add(core::mem::offset_of!(CSimpleMapPair<K, V>, val)).cast()
    }

    pub fn GetSize(&self) -> i32 {
        self.m_Pairs.GetSize()
    }

    /// ATL's `Add`: append. Returns FALSE when the array's allocation failed.
    pub fn Add(&mut self, key: K, val: V) -> BOOL {
        self.m_Pairs.Add(CSimpleMapPair { key, val })
    }

    pub fn RemoveAll(&mut self) {
        self.m_Pairs.RemoveAll();
    }
}

impl<K, V, E: CSimpleMapEqual<K>> CSimpleMap<K, V, E> {
    /// Index of the first pair with this key, or -1, compared by `E::IsEqualKey(stored, key)`
    /// in ATL's argument order.
    pub fn FindKey(&self, key: &K) -> i32 {
        let pairs = self.m_Pairs.as_slice();
        pairs.iter().position(|pair| E::IsEqualKey(&pair.key, key)).map_or(-1, |i| i as i32)
    }

    /// Pointer to the stored value for this key, or null when absent. This is the form that
    /// keeps the "missing" case distinguishable; `Lookup` is the ATL-faithful one.
    pub fn FindValue(&self, key: &K) -> *mut V {
        self.GetValuePtrAt(self.FindKey(key))
    }

    /// The stored value for this key, in place.
    fn value_mut(&mut self, key: &K) -> Option<&mut V> {
        let index = usize::try_from(self.FindKey(key)).ok()?;
        Some(&mut self.m_Pairs.as_mut_slice()[index].val)
    }
}

impl<K, V: Copy + Default, E: CSimpleMapEqual<K>> CSimpleMap<K, V, E> {
    /// ATL's `Lookup`: the stored value, or a value-initialized one when the key is absent.
    pub fn Lookup(&self, key: K) -> V {
        self.GetValueAt(self.FindKey(&key))
    }

    /// ATL's `SetAt`: overwrite in place when present, append otherwise.
    pub fn SetAt(&mut self, key: K, val: V) -> BOOL {
        self.SetAtOwned(key, val)
    }
}

/// The OWNING-value half of CSimpleMap. `Lookup`/`SetAt` above require `V: Copy`, which the
/// integer instantiations satisfy; `CSimpleMap<CStringW, CStringW>` (filetypes.cpp's verb →
/// command-line map) does not, because CStringW owns a buffer and has a Drop. Splitting the
/// impl rather than relaxing the original keeps the copy path allocation-free.
impl<K, V: Clone + Default, E: CSimpleMapEqual<K>> CSimpleMap<K, V, E> {
    /// `SetAt` for an owning value: overwrite in place when present, append otherwise. The
    /// overwrite DROPS the old value, which is what `operator=` does in ATL.
    pub fn SetAtOwned(&mut self, key: K, val: V) -> BOOL {
        match self.value_mut(&key) {
            Some(existing) => {
                *existing = val;
                1
            }
            None => self.Add(key, val),
        }
    }

    /// `GetValueAt(index)` — ATL returns a value-initialized V when out of range.
    pub fn GetValueAt(&self, index: i32) -> V {
        let pair = usize::try_from(index).ok().and_then(|i| self.m_Pairs.as_slice().get(i));
        pair.map_or_else(V::default, |p| p.val.clone())
    }
}

impl<K: Clone + Default, V, E: CSimpleMapEqual<K>> CSimpleMap<K, V, E> {
    /// `GetKeyAt(index)` — ATL returns a value-initialized K when out of range.
    pub fn GetKeyAt(&self, index: i32) -> K {
        let pair = usize::try_from(index).ok().and_then(|i| self.m_Pairs.as_slice().get(i));
        pair.map_or_else(K::default, |p| p.key.clone())
    }

    /// `Remove(key)` — ATL removes the first pair with this key, returning FALSE when absent.
    pub fn Remove(&mut self, key: &K) -> BOOL {
        let index = self.FindKey(key);
        if index < 0 {
            return 0;
        }
        self.m_Pairs.RemoveAt(index)
    }
}

impl<K, V, E> Default for CSimpleMap<K, V, E> {
    fn default() -> Self {
        Self::new()
    }
}

// -------------------------------------------------------------------------------------------

// -------------------------------------------------------------------------------------------

/// Length of a NUL-terminated wide string, in characters. `wcslen` without the CRT import.
pub unsafe fn wide_len(p: *const WCHAR) -> usize {
    if p.is_null() {
        return 0;
    }
    let mut n = 0usize;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}

/// atlcoll.h `typedef __POSITION* POSITION`: a list node's address, null past the end. Defined
/// HERE, not taken from a consumer's island (where it is a nominal `*mut __POSITION`); the
/// scaffold re-exports this one from each C++ crate's prelude, shadowing the island's glob, so
/// `let pos: POSITION = list.GetHeadPosition()` names one type everywhere.
pub type POSITION = *mut c_void;

// -------------------------------------------------------------------------------------------
// CAtlList
// -------------------------------------------------------------------------------------------

/// `CAtlList<T>` — ATL's doubly-linked list (atlcoll.h).
///
/// Measured surface, from every `CAtlList` call site in `dll/win32/shell32/`:
/// `GetHeadPosition` / `GetNext` (7 each), `IsEmpty` (5), `RemoveAll` (2), `GetAt` (2),
/// `FindIndex` (2), `AddTail` (2), `AddHead` (1). ATL's own class is far larger; the rest
/// is deliberately absent so an unported call site is a compile error rather than a guess.
///
/// A `POSITION` is a node address, exactly as in ATL, and is null past the end of the list —
/// which is what makes the C++ `while (it != NULL)` loop shape translate literally.
///
/// **Element destructors run.** `RemoveAll` drops each element in place, so a `T` holding a
/// `CComPtr` or a `CStringW` releases correctly. This is the whole reason a container field
/// keeps its type in the Rust owner rather than being flattened to a pointer.
///
/// **OOM returns a null POSITION instead of throwing.** ATL raises `CAtlException` here;
/// this crate is `no_std` with no unwinding, and the shell32 call sites discard the returned
/// POSITION anyway, so there is nothing to propagate to. The difference is real and worth
/// stating: under genuine allocation failure the entry is dropped rather than the operation
/// being abandoned. Check the return where that matters.
#[repr(C)]
struct CAtlListNode<T> {
    next: *mut CAtlListNode<T>,
    prev: *mut CAtlListNode<T>,
    element: T,
}

pub struct CAtlList<T> {
    head: *mut CAtlListNode<T>,
    tail: *mut CAtlListNode<T>,
    count: usize,
}

impl<T> CAtlList<T> {
    pub const fn new() -> Self {
        Self {
            head: core::ptr::null_mut(),
            tail: core::ptr::null_mut(),
            count: 0,
        }
    }

    unsafe fn alloc_node(element: T) -> *mut CAtlListNode<T> {
        let node = CCRTAllocator::Allocate(core::mem::size_of::<CAtlListNode<T>>())
            as *mut CAtlListNode<T>;
        if node.is_null() {
            return node;
        }
        core::ptr::write(
            node,
            CAtlListNode {
                next: core::ptr::null_mut(),
                prev: core::ptr::null_mut(),
                element,
            },
        );
        node
    }

    pub unsafe fn AddHead(&mut self, element: T) -> POSITION {
        let node = Self::alloc_node(element);
        if node.is_null() {
            return core::ptr::null_mut();
        }
        (*node).next = self.head;
        if self.head.is_null() {
            self.tail = node;
        } else {
            (*self.head).prev = node;
        }
        self.head = node;
        self.count += 1;
        node.cast()
    }

    pub unsafe fn AddTail(&mut self, element: T) -> POSITION {
        let node = Self::alloc_node(element);
        if node.is_null() {
            return core::ptr::null_mut();
        }
        (*node).prev = self.tail;
        if self.tail.is_null() {
            self.head = node;
        } else {
            (*self.tail).next = node;
        }
        self.tail = node;
        self.count += 1;
        node.cast()
    }

    pub fn IsEmpty(&self) -> bool {
        self.head.is_null()
    }

    pub fn GetCount(&self) -> usize {
        self.count
    }

    /// `InsertBefore(pos, e)` — atlcoll.h: a null `pos` is `AddHead`. The count is kept
    /// here; ReactOS's CreateNode does the same.
    pub unsafe fn InsertBefore(&mut self, pos: POSITION, element: T) -> POSITION {
        if pos.is_null() {
            return self.AddHead(element);
        }
        let old = pos as *mut CAtlListNode<T>;
        let node = Self::alloc_node(element);
        if node.is_null() {
            return core::ptr::null_mut();
        }
        (*node).prev = (*old).prev;
        (*node).next = old;
        if (*old).prev.is_null() {
            self.head = node;
        } else {
            (*(*old).prev).next = node;
        }
        (*old).prev = node;
        self.count += 1;
        node.cast()
    }

    /// `InsertAfter(pos, e)` — a null `pos` is `AddTail`.
    pub unsafe fn InsertAfter(&mut self, pos: POSITION, element: T) -> POSITION {
        if pos.is_null() {
            return self.AddTail(element);
        }
        let old = pos as *mut CAtlListNode<T>;
        let node = Self::alloc_node(element);
        if node.is_null() {
            return core::ptr::null_mut();
        }
        (*node).prev = old;
        (*node).next = (*old).next;
        if (*old).next.is_null() {
            self.tail = node;
        } else {
            (*(*old).next).prev = node;
        }
        (*old).next = node;
        self.count += 1;
        node.cast()
    }

    pub fn GetHeadPosition(&self) -> POSITION {
        self.head.cast()
    }

    /// ATL's `GetNext(POSITION&)`: returns the element AT the position, then advances the
    /// position to the following node. The order matters — a translation that advances
    /// first would skip the head and read one past the tail.
    pub unsafe fn GetNext(&self, pos: &mut POSITION) -> *mut T {
        let node = (*pos) as *mut CAtlListNode<T>;
        if node.is_null() {
            return core::ptr::null_mut();
        }
        *pos = (*node).next.cast();
        core::ptr::addr_of_mut!((*node).element)
    }

    /// `SwapElements(pos1, pos2)`: exchange the two NODES' places in the list. Each position
    /// keeps naming its element, now at the other's place. ReactOS's atlcoll.h relinks
    /// prev/next pairwise, which is right for a node and its successor only by accident and
    /// links a node to itself when `pos2` immediately precedes `pos1`; adjacency is handled
    /// here in both orders.
    pub unsafe fn SwapElements(&mut self, pos1: POSITION, pos2: POSITION) {
        let (mut a, mut b) = (pos1 as *mut CAtlListNode<T>, pos2 as *mut CAtlListNode<T>);
        if a == b || a.is_null() || b.is_null() {
            return;
        }
        if (*b).next == a {
            core::mem::swap(&mut a, &mut b);
        }
        let (ap, an, bp, bn) = ((*a).prev, (*a).next, (*b).prev, (*b).next);
        if an == b {
            // ap <-> a <-> b <-> bn  becomes  ap <-> b <-> a <-> bn
            (*b).prev = ap;
            (*b).next = a;
            (*a).prev = b;
            (*a).next = bn;
            self.relink(ap, b, true);
            self.relink(bn, a, false);
        } else {
            (*a).prev = bp;
            (*a).next = bn;
            (*b).prev = ap;
            (*b).next = an;
            self.relink(ap, b, true);
            self.relink(an, b, false);
            self.relink(bp, a, true);
            self.relink(bn, a, false);
        }
    }

    /// `RemoveHead()` — atlcoll.h: unlink the head and return its element BY VALUE; the node
    /// is freed, the element is not destroyed (it is the caller's now). ATL asserts on an
    /// empty list; this returns None. This is how an element leaves a list without a copy:
    /// `core::ptr::read` of a `GetNext` pointer leaves the list owning it too, and the list's
    /// drop then frees what the reader still holds (fontext's font cache, freed and then
    /// freed again).
    pub unsafe fn RemoveHead(&mut self) -> Option<T> {
        let node = self.head;
        if node.is_null() {
            return None;
        }
        self.head = (*node).next;
        if self.head.is_null() {
            self.tail = core::ptr::null_mut();
        } else {
            (*self.head).prev = core::ptr::null_mut();
        }
        let element = core::ptr::read(core::ptr::addr_of!((*node).element));
        CCRTAllocator::Free(node as *mut c_void);
        self.count -= 1;
        Some(element)
    }

    /// `RemoveTail()` — atlcoll.h: `RemoveHead`'s mirror, from the other end (devmgr's
    /// `CDeviceView::EmptyLists` drains its node lists this way). None on an empty list.
    pub unsafe fn RemoveTail(&mut self) -> Option<T> {
        let node = self.tail;
        if node.is_null() {
            return None;
        }
        self.tail = (*node).prev;
        if self.tail.is_null() {
            self.head = core::ptr::null_mut();
        } else {
            (*self.tail).next = core::ptr::null_mut();
        }
        let element = core::ptr::read(core::ptr::addr_of!((*node).element));
        CCRTAllocator::Free(node as *mut c_void);
        self.count -= 1;
        Some(element)
    }

    /// `RemoveAt(POSITION pos)` — atlcoll.h: unlink that node, destroy its element, free it.
    pub unsafe fn RemoveAt(&mut self, pos: POSITION) {
        let node = pos as *mut CAtlListNode<T>;
        if node.is_null() {
            return;
        }
        let (prev, next) = ((*node).prev, (*node).next);
        if prev.is_null() {
            self.head = next;
        } else {
            (*prev).next = next;
        }
        if next.is_null() {
            self.tail = prev;
        } else {
            (*next).prev = prev;
        }
        core::ptr::drop_in_place(core::ptr::addr_of_mut!((*node).element));
        CCRTAllocator::Free(node as *mut c_void);
        self.count -= 1;
    }

    /// Point `neighbor` (the node before `node` when `before`, else after) at `node`, or the
    /// list's head/tail when there is no neighbor.
    unsafe fn relink(
        &mut self,
        neighbor: *mut CAtlListNode<T>,
        node: *mut CAtlListNode<T>,
        before: bool,
    ) {
        match (neighbor.is_null(), before) {
            (true, true) => self.head = node,
            (true, false) => self.tail = node,
            (false, true) => (*neighbor).next = node,
            (false, false) => (*neighbor).prev = node,
        }
    }

    pub unsafe fn GetAt(&self, pos: POSITION) -> *mut T {
        let node = pos as *mut CAtlListNode<T>;
        if node.is_null() {
            return core::ptr::null_mut();
        }
        core::ptr::addr_of_mut!((*node).element)
    }

    /// `Find(const E& element, POSITION posStartAfter = NULL)` — atlcoll.h, for the callers
    /// that test the returned `POSITION` for truth (`if (!list.Find(key))`). One that keeps
    /// the position (rapps' `CMainWindow::ItemCheckStateChanged`) uses `FindPos`.
    pub fn Find(&self, element: &T) -> bool
    where
        T: PartialEq,
    {
        !self.FindPos(element).is_null()
    }

    /// `Find(element)` returning the node's `POSITION`, null when no element compares equal.
    /// mmc_new's `UnregisterView` keeps it and hands it to `RemoveAt`.
    pub fn FindPos(&self, element: &T) -> POSITION
    where
        T: PartialEq,
    {
        self.nodes().find(|&(_, e)| e == element).map_or(core::ptr::null_mut(), |(n, _)| n.cast())
    }

    /// The nodes head to tail, each with its element.
    fn nodes(&self) -> impl Iterator<Item = (*mut CAtlListNode<T>, &T)> + '_ {
        let mut node = self.head;
        core::iter::from_fn(move || {
            if node.is_null() {
                return None;
            }
            let cur = node;
            // SAFETY: every node reachable from `head` is a live node of this list (the links
            // are private), and `&self` keeps the list from changing while the element is lent.
            let (next, element) = unsafe { ((*cur).next, &(*cur).element) };
            node = next;
            Some((cur, element))
        })
    }

    /// `Find(element, posStartAfter)`: the search starts after `posStartAfter` (null: from
    /// the head).
    pub unsafe fn FindPosAfter(&self, element: &T, posStartAfter: POSITION) -> POSITION
    where
        T: PartialEq,
    {
        let mut node = if posStartAfter.is_null() {
            self.head
        } else {
            (*(posStartAfter as *mut CAtlListNode<T>)).next
        };
        while !node.is_null() {
            if (*node).element == *element {
                return node as POSITION;
            }
            node = (*node).next;
        }
        core::ptr::null_mut()
    }

    /// Null when the index is out of range, matching the `POSITION` the C++ then tests.
    pub fn FindIndex(&self, iElement: i32) -> POSITION {
        let Ok(i) = usize::try_from(iElement) else {
            return core::ptr::null_mut();
        };
        self.nodes().nth(i).map_or(core::ptr::null_mut(), |(n, _)| n.cast())
    }

    pub fn RemoveAll(&mut self) {
        let mut node = self.head;
        while !node.is_null() {
            // SAFETY: a live node of this list; it is unlinked for good below.
            unsafe {
                let next = (*node).next;
                core::ptr::drop_in_place(core::ptr::addr_of_mut!((*node).element));
                CCRTAllocator::Free(node as *mut c_void);
                node = next;
            }
        }
        self.head = core::ptr::null_mut();
        self.tail = core::ptr::null_mut();
        self.count = 0;
    }
}

impl<T> Default for CAtlList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for CAtlList<T> {
    fn drop(&mut self) {
        self.RemoveAll()
    }
}

// -------------------------------------------------------------------------------------------
// Helpers shared with the string type (next wave)
// -------------------------------------------------------------------------------------------

// -------------------------------------------------------------------------------------------
// CStringW — `CStringT<WCHAR, StrTraitATL<WCHAR, ChTraitsCRT<WCHAR>>>` (atlstr.h:130)
// -------------------------------------------------------------------------------------------
//
// SCOPE, and why this is not ATL's string. Every `CStringW` in the translated shell32 TUs is a
// FUNCTION LOCAL of a `static` C++ function — `shlfileop.cpp`'s `try_find_new_name` returns one
// by value, and `shlexec.cpp`'s `PathProcessCommandW` builds one — so no instance ever crosses
// back into C++, and nothing depends on ATL's layout: no `CStringData` header, no refcount, no
// shared-empty-string singleton, no `IAtlStringMgr`. Reproducing those would be work with no
// observable effect. What IS observable is the operation semantics, and those are ported one at
// a time from `sdk/lib/atl/cstringt.h` with the line noted.
//
// Storage is `CLocalAllocator` (LocalAlloc/LocalReAlloc/LocalFree) rather than the CRT malloc
// ATL's `CWin32Heap` uses, because this crate is `#![no_std]` with no allocator and LocalAlloc
// is already the module's own allocation policy for owned buffers.
//
// LAYOUT IS ATL'S: the object is ONE pointer, `m_pszData`, to the characters, and the lengths
// live in a `CStringData` header in front of them (atlsimpstr.h). A C++ class embedding a
// CString (browseui's AC_THREAD, shellfind's _SearchData, rapps' DownloadInfo) is laid out
// with that one word; a three-word string here moved every later member.
//
// INVARIANT: `m_pszData` is either null (empty) or a NUL-terminated buffer of
// `nAllocLength + 1` WCHARs holding `nDataLength` characters, behind its CStringData. `GetString`/`as_ptr` never returns null — ATL's
// `PCXSTR` conversion yields `L""` for an empty string, and call sites pass it straight to
// `PathFileExistsW`/`StringCchCopyW`, which would fault on null.
#[repr(C)]
pub struct CStringW {
    m_pszData: *mut WCHAR,
}

/// cstringt.h `DefaultTrimChars()`: `{ ' ', '\t', '\r', '\n', 0 }`. ATL tests membership with
/// `FindChar` (`wcschr`), which also finds the terminator, so a NUL inside the length trims.
fn is_trim_char(c: WCHAR) -> bool {
    matches!(c, 0x20 | 0x09 | 0x0D | 0x0A | 0)
}

/// `wcsspn` (`including`) / `wcscspn`: the length of the leading run of `p` whose characters
/// are (or are not) in `set`. StringSpanIncluding / StringSpanExcluding in cstringt.h.
unsafe fn wide_span(p: *const WCHAR, set: *const WCHAR, including: bool) -> i32 {
    let mut n = 0;
    loop {
        let c = *p.add(n);
        if c == 0 {
            return n as i32;
        }
        let mut s = set;
        let mut found = false;
        while *s != 0 {
            if *s == c {
                found = true;
                break;
            }
            s = s.add(1);
        }
        if found != including {
            return n as i32;
        }
        n += 1;
    }
}

/// atlsimpstr.h's `CStringData`, the header ATL keeps in front of a string's characters.
/// This port has no string manager and no sharing (every copy is deep), so `pStringMgr` is
/// null and `nRefs` stays 1; the fields are ATL's so the block reads as ATL's would.
#[repr(C)]
struct CStringData {
    pStringMgr: *mut c_void,
    /// Characters the buffer holds, the terminator NOT included (ATL's meaning).
    nAllocLength: i32,
    nDataLength: i32,
    nRefs: i32,
}

/// The header in front of `data` (a CString's `m_pszData`); null for the empty string. Only
/// address arithmetic: reading through the result is the caller's business.
#[inline]
fn string_data<T>(data: *mut T) -> *mut CStringData {
    if data.is_null() {
        core::ptr::null_mut()
    } else {
        (data as *mut CStringData).wrapping_sub(1)
    }
}

/// Grow `*data` to hold `need` characters, terminator included, keeping its contents and
/// header (null `*data`: a fresh block whose length is 0). False when the allocator fails,
/// with `*data` untouched.
unsafe fn string_reserve<T>(data: &mut *mut T, need: i32) -> bool {
    let old = string_data(*data);
    let bytes = core::mem::size_of::<CStringData>() + need as usize * core::mem::size_of::<T>();
    let p = <CLocalAllocator as CAllocator>::Reallocate(old as *mut c_void, bytes)
        as *mut CStringData;
    if p.is_null() {
        return false;
    }
    if old.is_null() {
        p.write(CStringData {
            pStringMgr: core::ptr::null_mut(),
            nAllocLength: 0,
            nDataLength: 0,
            nRefs: 1,
        });
    }
    (*p).nAllocLength = need - 1;
    *data = p.add(1) as *mut T;
    true
}

/// Release a string's block (header and characters); null is the empty string.
unsafe fn string_free<T>(data: *mut T) {
    let h = string_data(data);
    if !h.is_null() {
        <CLocalAllocator as CAllocator>::Free(h as *mut c_void);
    }
}

/// The storage both CString flavours share, and every safe operation on it: the header's
/// lengths, the allocation as a slice, growth, and whole-slice copies in and out. The unsafe
/// reads are here once; the ATL methods are written over these.
///
/// # Safety
/// `data()` returns the string's own `m_pszData` and `data_mut()` the place holding it, and
/// that pointer keeps the INVARIANT above: null, or a `string_reserve` block whose header has
/// `0 <= nDataLength <= nAllocLength`, whose `nAllocLength + 1` elements are all initialized
/// (`reserve` zeroes what the allocator hands back), and with a NUL at `nDataLength`. Only
/// `CStringW` and `CStringA` implement it, and nothing outside this file sees their pointer.
unsafe trait StringStorage {
    type Ch: Copy + Default + PartialEq;
    fn data(&self) -> *mut Self::Ch;
    fn data_mut(&mut self) -> &mut *mut Self::Ch;

    /// The `CStringData` in front of the characters; None for the empty string.
    #[inline]
    fn header(&self) -> Option<&CStringData> {
        // SAFETY: a non-null m_pszData has its header right in front (the trait contract).
        unsafe { string_data(self.data()).as_ref() }
    }
    #[inline]
    fn header_mut(&mut self) -> Option<&mut CStringData> {
        // SAFETY: as `header`; `&mut self` makes the access exclusive.
        unsafe { string_data(self.data()).as_mut() }
    }
    /// `GetLength()`'s storage.
    #[inline]
    fn data_len(&self) -> i32 {
        self.header().map_or(0, |h| h.nDataLength)
    }
    /// The capacity, terminator included; 0 with no buffer.
    #[inline]
    fn alloc_len(&self) -> i32 {
        self.header().map_or(0, |h| h.nAllocLength + 1)
    }
    /// The length's setter: a no-op with no buffer, whose length is 0 by definition.
    #[inline]
    fn set_data_len(&mut self, n: i32) {
        if let Some(h) = self.header_mut() {
            h.nDataLength = n;
        }
    }
    /// The whole allocation, the terminator's slot included; empty with no buffer.
    #[inline]
    fn alloc_slice(&self) -> &[Self::Ch] {
        let (p, n) = (self.data(), self.alloc_len() as usize);
        if p.is_null() {
            return &[];
        }
        // SAFETY: `n` initialized elements behind a non-null m_pszData (the trait contract).
        unsafe { core::slice::from_raw_parts(p, n) }
    }
    #[inline]
    fn alloc_slice_mut(&mut self) -> &mut [Self::Ch] {
        let (p, n) = (self.data(), self.alloc_len() as usize);
        if p.is_null() {
            return &mut [];
        }
        // SAFETY: as `alloc_slice`; `&mut self` makes the borrow exclusive.
        unsafe { core::slice::from_raw_parts_mut(p, n) }
    }
    /// The characters, the terminator excluded.
    #[inline]
    fn chars(&self) -> &[Self::Ch] {
        &self.alloc_slice()[..self.data_len() as usize]
    }
    /// Room for `n` characters plus the terminator; false when the allocator fails, with the
    /// buffer untouched. Never shrinks: `GetBuffer` hands out a raw pointer that must stay
    /// valid. A failed grow used to be seen only as "still null", so a string that already
    /// had a smaller buffer was written past its end.
    fn reserve(&mut self, n: i32) -> bool {
        let have = self.alloc_len();
        if n < have {
            return true;
        }
        let data = self.data_mut();
        // SAFETY: `*data` is this string's m_pszData (the trait contract). LocalAlloc hands
        // back indeterminate memory: the new elements are zeroed, which keeps the whole block
        // initialized and terminates a fresh string.
        unsafe {
            if !string_reserve(data, n + 1) {
                return false;
            }
            core::ptr::write_bytes((*data).add(have as usize), 0, (n + 1 - have) as usize);
        }
        true
    }
    /// ATL's `SetLength` as `ReleaseBufferSetLength` uses it: held to what the buffer holds,
    /// then terminated there. A no-op with no buffer.
    fn set_len(&mut self, n: i32) {
        let cap = self.alloc_len();
        if cap == 0 {
            return;
        }
        let n = n.clamp(0, cap - 1);
        self.set_data_len(n);
        self.alloc_slice_mut()[n as usize] = Self::Ch::default();
    }
    /// `ReleaseBuffer()`'s "measure to the NUL", within the allocation (a buffer written full,
    /// terminator slot included, is cut at its last element instead of read past).
    fn set_len_measured(&mut self) {
        let b = self.alloc_slice();
        let n = b.iter().position(|&c| c == Self::Ch::default()).unwrap_or(b.len().saturating_sub(1));
        self.set_len(n as i32);
    }
    /// `SetString` from a slice: exactly these characters, terminated.
    fn assign(&mut self, src: &[Self::Ch]) {
        if src.is_empty() {
            self.set_len(0);
            return;
        }
        if !self.reserve(src.len() as i32) {
            return;
        }
        let b = self.alloc_slice_mut();
        b[..src.len()].copy_from_slice(src);
        b[src.len()] = Self::Ch::default();
        self.set_data_len(src.len() as i32);
    }
    /// `Append` from a slice: these characters onto the end (NULs included), terminated.
    fn append(&mut self, src: &[Self::Ch]) {
        if src.is_empty() {
            return;
        }
        let len = self.data_len() as usize;
        let new_len = len + src.len();
        if !self.reserve(new_len as i32) {
            return;
        }
        let b = self.alloc_slice_mut();
        b[len..new_len].copy_from_slice(src);
        b[new_len] = Self::Ch::default();
        self.set_data_len(new_len as i32);
    }
}

// SAFETY: `m_pszData` is private to this file and changes only through `StringStorage` and
// the unsafe methods below that keep its invariant.
unsafe impl StringStorage for CStringW {
    type Ch = WCHAR;
    fn data(&self) -> *mut WCHAR {
        self.m_pszData
    }
    fn data_mut(&mut self) -> &mut *mut WCHAR {
        &mut self.m_pszData
    }
}

// SAFETY: as CStringW's.
unsafe impl StringStorage for CStringA {
    type Ch = u8;
    fn data(&self) -> *mut u8 {
        self.m_pszData
    }
    fn data_mut(&mut self) -> &mut *mut u8 {
        &mut self.m_pszData
    }
}

// ATL's CStringT is its one `m_pszData` pointer, on every target.
const _: () = assert!(core::mem::size_of::<CStringW>() == core::mem::size_of::<*mut u8>());
const _: () = assert!(core::mem::size_of::<CStringA>() == core::mem::size_of::<*mut u8>());

/// The `L""` every empty `CStringW` hands out, so `as_ptr()` is never null.
static EMPTY_WSTR: [WCHAR; 1] = [0];

impl CStringW {
    /// `CStringT()` — the default constructor.
    pub const fn new() -> Self {
        Self {
            m_pszData: core::ptr::null_mut(),
        }
    }

    /// `CStringT(PCXSTR pszSrc)` — cstringt.h:463. A null source yields the empty string,
    /// matching ATL's `StringLength(NULL) == 0`.
    ///
    /// THE INTRESOURCE BRANCH IS NOT OPTIONAL. cstringt.h:470 opens with
    /// `if (IS_INTRESOURCE(pszSrc)) LoadString(LOWORD(pszSrc));`, so this constructor is
    /// ALSO how ATL loads a string resource — `CStringW str(MAKEINTRESOURCEW(IDS_X))` is
    /// idiomatic and filetypes.cpp alone does it a dozen times. Without the branch that
    /// argument is a small integer dereferenced as a pointer: not a compile error, and not a
    /// clean crash either, since a low address may well be mapped.
    pub unsafe fn from_ptr(pszSrc: *const WCHAR) -> Self {
        let mut s = Self::new();
        // cstringt.h's LoadFromPtr_: NULL is the empty string, never LoadString(0).
        if pszSrc.is_null() {
            return s;
        }
        // IS_INTRESOURCE(p): the whole pointer fits in its low word.
        if (pszSrc as usize) >> 16 == 0 {
            s.LoadStringW((pszSrc as usize & 0xFFFF) as UINT);
        } else {
            s.SetString(pszSrc, wide_len(pszSrc) as i32);
        }
        s
    }

    /// `CStringW(PCXSTR pch, int nLength)` — cstringt.h: exactly `nLength` characters, NULs
    /// included (no resource-id branch: that is only the one-argument constructor's).
    pub unsafe fn from_ptr_len(pszSrc: *const WCHAR, nLength: i32) -> Self {
        let mut s = Self::new();
        s.SetString(pszSrc, nLength);
        s
    }

    /// `operator PCXSTR()` / `GetString()` — cstringt.h. NEVER null; see the invariant above.
    pub fn as_ptr(&self) -> *const WCHAR {
        if self.m_pszData.is_null() {
            EMPTY_WSTR.as_ptr()
        } else {
            self.m_pszData
        }
    }

    /// `GetString()` under ATL's own name, for call sites translated from `.GetString()`.
    pub fn GetString(&self) -> *const WCHAR {
        self.as_ptr()
    }

    /// `GetLength()` — in CHARACTERS, not bytes.
    pub fn GetLength(&self) -> i32 {
        self.data_len()
    }

    /// `IsEmpty()`.
    pub fn IsEmpty(&self) -> bool {
        self.data_len() == 0
    }

    /// `Compare(psz)` — `StringTraits::StringCompare(GetString(), psz)`, `wcscmp` for the W
    /// traits; the sign convention of the C call.
    pub unsafe fn Compare(&self, psz: *const WCHAR) -> INT {
        wcscmp(self.as_ptr(), psz)
    }

    /// `CompareNoCase(psz)` — cstringt.h:743, `StringTraits::CompareNoCase(GetString(), psz)`,
    /// which for the W traits is `_wcsicmp`. Returns the sign convention of the C call, so
    /// translated `== 0` tests keep meaning "equal" rather than "not equal".
    pub unsafe fn CompareNoCase(&self, psz: *const WCHAR) -> INT {
        _wcsicmp(self.as_ptr(), psz)
    }

    /// `SetString(PCXSTR pszSrc, int nLength)` — cstringt.h. Copies `nLength` characters and
    /// terminates; the source need not be NUL-terminated at that point (`shlexec` calls this
    /// with a length measured to an embedded quote).
    pub unsafe fn SetString(&mut self, pszSrc: *const WCHAR, nLength: i32) {
        if pszSrc.is_null() || nLength <= 0 {
            self.set_len(0);
            return;
        }
        if !self.reserve(nLength) {
            return;
        }
        core::ptr::copy_nonoverlapping(pszSrc, self.m_pszData, nLength as usize);
        *self.m_pszData.add(nLength as usize) = 0;
        self.set_data_len(nLength);
    }

    /// `CStringT(const char *pszSrc)` — cstringt.h's CONVERTING constructor, the one behind
    /// `CStringW strPathW(pszPath)` where pszPath is an LPCSTR.
    ///
    /// This is a real code-page conversion, not a cast. The page is `_AtlGetConversionACP()`
    /// (cstringt.h:14), which is CP_THREAD_ACP unless `_CONVERSION_DONT_USE_THREAD_LOCALE` is
    /// defined — and nothing in this build defines it. Using CP_ACP instead would agree with
    /// CP_THREAD_ACP on ASCII and silently produce different characters for everything else,
    /// which is the kind of difference that shows up as a corrupted path much later.
    ///
    /// ATL sizes with `MultiByteToWideChar(acp, 0, src, -1, NULL, 0) - 1` (the `-1` drops the
    /// terminator from the COUNT, which SetString then re-adds), so the same shape is kept.
    pub unsafe fn from_ansi(pszSrc: LPCSTR) -> Self {
        Self::from_ansi_cp(pszSrc, CP_THREAD_ACP)
    }

    /// atlconv.h `CA2WEX<N>(psz, nCodePage)`: the same conversion in a named code page.
    pub unsafe fn from_ansi_cp(pszSrc: LPCSTR, cp: u32) -> Self {
        let mut s = Self::new();
        if pszSrc.is_null() {
            return s;
        }
        // LoadFromPtr_ checks IS_INTRESOURCE for the YCHAR constructor too: stobject's
        // `CString strOpen((LPCSTR)IDS_PWR_PROPERTIES)` is a resource load, and converting
        // the ID as text read address 0x60 the moment the power icon was right-clicked.
        if (pszSrc as usize) >> 16 == 0 {
            s.LoadStringW((pszSrc as usize & 0xFFFF) as UINT);
            return s;
        }
        let n = MultiByteToWideChar(cp, 0, pszSrc, -1, core::ptr::null_mut(), 0) - 1;
        if n <= 0 {
            return s;
        }
        if !s.reserve(n) {
            return s;
        }
        MultiByteToWideChar(cp, 0, pszSrc, -1, s.m_pszData, n + 1);
        *s.m_pszData.add(n as usize) = 0;
        s.set_data_len(n);
        s
    }

    /// `Empty()` — atlsimpstr.h:253.
    ///
    /// ATL takes one of two branches: SetLength(0) when the buffer is LOCKED, or release the
    /// CStringData and attach the manager's nil string. This port has no refcount, no lock and
    /// no string manager, and its `Reserve` never shrinks by design (GetBuffer hands out a raw
    /// pointer that must stay valid) -- so the locked branch is the one consistent with the
    /// model here: length to zero, terminator written, allocation kept.
    pub fn Empty(&mut self) {
        self.set_len(0);
    }

    /// `GetBuffer(int nMinBufferLength)` — cstringt.h. Returns a writable buffer of at least
    /// that many characters. Must be paired with `ReleaseBuffer`.
    pub fn GetBuffer(&mut self, nMinBufferLength: i32) -> *mut WCHAR {
        self.reserve(nMinBufferLength);
        self.m_pszData
    }

    /// `ReleaseBuffer(int nNewLength = -1)` — cstringt.h. -1 means "measure to the NUL",
    /// which is what every shell32 call site relies on after writing through `GetBuffer`.
    pub fn ReleaseBuffer(&mut self) {
        self.set_len_measured();
    }

    /// `ReleaseBufferSetLength(int nNewLength)` — atlsimpstr.h; also `ReleaseBuffer(n)` with
    /// an explicit length (CWindow::GetWindowText). The length is the caller's, not measured.
    /// Also ATL's `ReleaseBuffer(int nNewLength)`, which Rust cannot overload onto
    /// `ReleaseBuffer()`: a NEGATIVE length means "measure to the NUL" (atlsimpstr.h), as
    /// ATL's ReleaseBuffer does before calling this. acppage's `ReleaseBuffer(Length)` gets
    /// LB_ERR (-1) for no selection; taken as given, it wrote the NUL one element before the
    /// buffer.
    pub fn ReleaseBufferSetLength(&mut self, nNewLength: i32) {
        if nNewLength < 0 {
            return self.ReleaseBuffer();
        }
        // ATL's SetLength throws past the allocation (AtlThrow); nothing here unwinds, and
        // the caller's length is usually a registry size that outran the buffer (fontext's
        // ERROR_MORE_DATA loop), so it is held to what the buffer holds, never a NUL past it.
        self.set_len(nNewLength);
    }

    /// `Left(int nCount)` — cstringt.h:776. ATL clamps: negative yields empty, over-long
    /// yields the whole string.
    pub fn Left(&self, nCount: i32) -> Self {
        let n = nCount.clamp(0, self.data_len()) as usize;
        let mut s = Self::new();
        s.assign(&self.chars()[..n]);
        s
    }

    /// `Right(nCount)` -- the last `nCount` characters (clamped as `Left` clamps).
    pub fn Right(&self, nCount: i32) -> Self {
        let n = nCount.clamp(0, self.data_len()) as usize;
        let c = self.chars();
        let mut s = Self::new();
        s.assign(&c[c.len() - n..]);
        s
    }

    /// `Mid(int iFirst)` — cstringt.h: from `iFirst` to the end (`Mid(iFirst, GetLength() -
    /// iFirst)`). ATL clamps a negative `iFirst` to 0.
    pub fn Mid(&self, iFirst: i32) -> Self {
        self.Mid__1(iFirst, self.data_len() - iFirst)
    }

    /// `Mid(int iFirst, int nCount)` — cstringt.h. ATL clamps: a negative `iFirst` or `nCount`
    /// is 0, `iFirst` past the end is the end, and the count stops at the end of the string.
    pub fn Mid__1(&self, iFirst: i32, nCount: i32) -> Self {
        let first = iFirst.clamp(0, self.data_len()) as usize;
        let count = nCount.clamp(0, self.data_len() - first as i32) as usize;
        let mut s = Self::new();
        s.assign(&self.chars()[first..first + count]);
        s
    }

    /// `Tokenize(pszTokens, iStart)` — cstringt.h:947, line for line: skip leading token
    /// characters, return the run up to the next one, and leave `iStart` one past it; -1 and
    /// an empty string once the input is exhausted.
    pub unsafe fn Tokenize(&self, pszTokens: *const WCHAR, iStart: &mut i32) -> Self {
        if *iStart < 0 {
            return Self::new(); // ATL throws E_INVALIDARG; no unwinding here
        }
        if pszTokens.is_null() || *pszTokens == 0 {
            if *iStart < self.data_len() {
                return self.Mid(*iStart);
            }
            *iStart = -1;
            return Self::new();
        }
        if *iStart < self.data_len() {
            let rest = self.as_ptr().add(*iStart as usize);
            let iRangeOffset = wide_span(rest, pszTokens, true);
            if iRangeOffset + *iStart < self.data_len() {
                let iNewStart = *iStart + iRangeOffset;
                let nCount = wide_span(self.as_ptr().add(iNewStart as usize), pszTokens, false);
                *iStart = iNewStart + nCount + 1;
                return self.Mid__1(iNewStart, nCount);
            }
        }
        *iStart = -1;
        Self::new()
    }

    /// `Trim()` — cstringt.h: `TrimRight().TrimLeft()` of `DefaultTrimChars()`, in place,
    /// returning the string itself as ATL's `CStringT&` does.
    pub fn Trim(&mut self) -> &mut Self {
        self.TrimRight().TrimLeft()
    }

    /// `TrimLeft()` — cstringt.h:1001 over `DefaultTrimChars()` (` \t\r\n`).
    pub fn TrimLeft(&mut self) -> &mut Self {
        let nLength = self.chars().len();
        let nCount = self.chars().iter().take_while(|&&c| is_trim_char(c)).count();
        if nCount > 0 {
            self.alloc_slice_mut().copy_within(nCount..nLength, 0);
        }
        self.ReleaseBufferSetLength((nLength - nCount) as i32);
        self
    }

    /// `TrimRight()` — cstringt.h:1032 over `DefaultTrimChars()`.
    pub fn TrimRight(&mut self) -> &mut Self {
        let trail = self.chars().iter().rev().take_while(|&&c| is_trim_char(c)).count();
        self.ReleaseBufferSetLength(self.data_len() - trail as i32);
        self
    }

    /// `ReverseFind(XCHAR ch)` — cstringt.h: the index of the LAST `ch`, or -1.
    pub fn ReverseFind(&self, ch: WCHAR) -> i32 {
        self.chars().iter().rposition(|&c| c == ch).map_or(-1, |i| i as i32)
    }

    /// `operator+=(XCHAR ch)` — cstringt.h. Appends the character **even when it is NUL**,
    /// growing the length by one; `shlexec`'s `PathProcessCommandW` relies on exactly that
    /// (its C++ carries a "Remove excessive '\0'" comment at the matching ReleaseBuffer).
    pub fn AppendChar(&mut self, ch: WCHAR) {
        self.append(&[ch]);
    }

    /// `operator[](int iChar)` — cstringt.h. ATL indexes the buffer directly and asserts
    /// `iChar <= GetLength()`; `PathProcessCommandW` reads at an index that can sit past the
    /// current length but inside a `GetBuffer(MAX_PATH)` allocation, so read the allocation
    /// and yield NUL beyond it rather than running off the end.
    pub fn GetAt(&self, iChar: i32) -> WCHAR {
        usize::try_from(iChar).ok().and_then(|i| self.alloc_slice().get(i)).copied().unwrap_or(0)
    }

    /// `operator+=(PCXSTR)` — cstringt.h. Appending to self is not a case the call sites
    /// produce, and the realloc would invalidate `pszSrc`, so it is not supported.
    pub unsafe fn Append(&mut self, pszSrc: *const WCHAR) {
        let add = wide_len(pszSrc);
        if add == 0 {
            return;
        }
        self.append(core::slice::from_raw_parts(pszSrc, add));
    }

    /// `CStringT::LoadString(UINT nID)` — cstringt.h. Loads from **shell32's own** resources,
    /// not the process image: `GetModuleHandleW(NULL)` would read explorer's string table.
    /// ATL returns FALSE and leaves the string untouched when the ID is absent.
    pub fn LoadStringW(&mut self, nID: UINT) -> BOOL {
        let mut stack: [WCHAR; 512] = [0; 512];
        // SAFETY: the module's own instance and a stack buffer of the size passed.
        let n = unsafe {
            LoadStringW(resource_instance(), nID, stack.as_mut_ptr(), stack.len() as INT)
        };
        if n <= 0 {
            return 0;
        }
        self.assign(&stack[..n as usize]);
        1
    }

    /// `LoadString(HINSTANCE hInstance, UINT nID)` -- from another module's string table
    /// (zipfldr loads shell32's IDS_CREATEFOLDER_DENIED, 128).
    pub unsafe fn LoadStringFrom(&mut self, hInstance: *mut c_void, nID: UINT) -> BOOL {
        let mut stack: [WCHAR; 512] = [0; 512];
        let n = LoadStringW(hInstance as _, nID, stack.as_mut_ptr(), stack.len() as INT);
        if n <= 0 {
            return 0;
        }
        self.assign(&stack[..n as usize]);
        1
    }

    /// `CStringT(UINT nID)`-shaped helper for the `Format(UINT nFormatID, ...)` overload,
    /// which loads the format string from resources before formatting.
    pub fn from_resource(nID: UINT) -> Self {
        let mut s = Self::new();
        s.LoadStringW(nID);
        s
    }

    /// Front half of every `Format`: take the width `_scwprintf` computed and hand back a
    /// buffer sized to hold exactly that plus the terminator, or null if there is nothing to
    /// print. ATL grows dynamically, so a fixed cap would silently truncate.
    ///
    /// Split in two around the caller's `swprintf` rather than taking a closure: a closure
    /// body is its own body, so whether it inherits an `unsafe fn`'s implicit unsafe block is
    /// a rule not worth depending on. The pair also keeps the sizing call and the printing
    /// call reading the SAME already-evaluated locals, which is the point of these being
    /// concrete arities instead of one variadic `macro_rules!` — a macro would re-expand each
    /// argument expression at both sites and evaluate the caller's side effects twice.
    #[doc(hidden)]
    pub fn format_begin_pub(&mut self, need: INT) -> *mut WCHAR {
        self.format_begin(need)
    }

    fn format_begin(&mut self, need: INT) -> *mut WCHAR {
        if need < 0 {
            self.Empty();
            return core::ptr::null_mut();
        }
        self.GetBuffer(need)
    }

    /// `Replace(XCHAR chOld, XCHAR chNew)` -- cstringt.h:925, line for line. FindChar is
    /// `wcschr`: it stops at the terminator, so a `|` -> NUL pass (mspaint's file filter
    /// strings) works left to right and the length stays nLength, embedded NULs included.
    ///
    /// FindChar checks for `chOld` before it checks for the end, so a NUL `chOld` replaces the
    /// first NUL and keeps going; ATL's then runs past the buffer, this stops at the
    /// terminator's slot, which ReleaseBufferSetLength(nLength) re-terminates either way.
    pub fn Replace(&mut self, chOld: WCHAR, chNew: WCHAR) -> i32 {
        let nLength = self.data_len();
        // An empty buffer is L"" (nothing to find); else the terminator's slot is the last.
        let b = self.alloc_slice_mut();
        let mut nCount = 0;
        for c in b.iter_mut().take(nLength as usize + 1) {
            if *c == chOld {
                *c = chNew;
                nCount += 1;
            } else if *c == 0 {
                break;
            }
        }
        if nCount > 0 {
            self.ReleaseBufferSetLength(nLength);
        }
        nCount
    }

    /// `FormatV(PCXSTR pszFormat, va_list args)` -- cstringt.h:846: the length from
    /// `_vscwprintf`, then `_vswprintf` into `GetBuffer(nLength)`, then
    /// `ReleaseBufferSetLength(nLength)`. `args` is the caller's `va_list` VALUE (a single
    /// pointer on all three Windows targets), as C passes it.
    pub unsafe fn FormatV(&mut self, pszFormat: *const WCHAR, args: *mut c_void) {
        let n_length = _vscwprintf(pszFormat, args);
        if !self.reserve(n_length) {
            return;
        }
        _vswprintf(self.m_pszData, pszFormat, args);
        // ReleaseBufferSetLength(nLength): the length is the count, not a re-measure.
        self.set_len(n_length);
    }

    /// `Format(PCXSTR pszFormat, <one %s>)`.
    pub unsafe fn FormatStr(&mut self, pszFormat: *const WCHAR, a: *const WCHAR) {
        let need = _scwprintf(pszFormat, a);
        let buf = self.format_begin(need);
        if buf.is_null() {
            return;
        }
        swprintf(buf, pszFormat, a);
        self.ReleaseBuffer();
    }

    /// `Format(PCXSTR pszFormat, <two %s>)`.
    pub unsafe fn FormatStr2(&mut self, pszFormat: *const WCHAR, a: *const WCHAR, b: *const WCHAR) {
        let need = _scwprintf(pszFormat, a, b);
        let buf = self.format_begin(need);
        if buf.is_null() {
            return;
        }
        swprintf(buf, pszFormat, a, b);
        self.ReleaseBuffer();
    }

    /// `Format(UINT nFormatID, <one %s>)` — the resource-ID overload, which loads the format
    /// string from shell32's string table first. A missing ID formats an empty pattern, which
    /// is what ATL does too (`Format` on an empty string yields an empty string).
    pub unsafe fn FormatResStr(&mut self, nFormatID: UINT, a: *const WCHAR) {
        let f = Self::from_resource(nFormatID);
        self.FormatStr(f.as_ptr(), a);
    }

    /// `Format(UINT nFormatID, <two %s>)`.
    pub unsafe fn FormatResStr2(&mut self, nFormatID: UINT, a: *const WCHAR, b: *const WCHAR) {
        let f = Self::from_resource(nFormatID);
        self.FormatStr2(f.as_ptr(), a, b);
    }

    /// `Format(PCXSTR pszFormat, <four %s>)`.
    pub unsafe fn FormatStr4(
        &mut self,
        pszFormat: *const WCHAR,
        a: *const WCHAR,
        b: *const WCHAR,
        c: *const WCHAR,
        d: *const WCHAR,
    ) {
        let need = _scwprintf(pszFormat, a, b, c, d);
        let buf = self.format_begin(need);
        if buf.is_null() {
            return;
        }
        swprintf(buf, pszFormat, a, b, c, d);
        self.ReleaseBuffer();
    }

    /// `Format(UINT nFormatID, <four %s>)` — IDS_NEWEXT_ALREADY_ASSOC names its two
    /// substitutions twice each, which is why a four-argument overload is needed at all.
    pub unsafe fn FormatResStr4(
        &mut self,
        nFormatID: UINT,
        a: *const WCHAR,
        b: *const WCHAR,
        c: *const WCHAR,
        d: *const WCHAR,
    ) {
        let f = Self::from_resource(nFormatID);
        self.FormatStr4(f.as_ptr(), a, b, c, d);
    }

    /// `Format(UINT nFormatID, <three %s>)`.
    pub unsafe fn FormatResStr3(
        &mut self,
        nFormatID: UINT,
        a: *const WCHAR,
        b: *const WCHAR,
        c: *const WCHAR,
    ) {
        let f = Self::from_resource(nFormatID);
        let need = _scwprintf(f.as_ptr(), a, b, c);
        let buf = self.format_begin(need);
        if buf.is_null() {
            return;
        }
        swprintf(buf, f.as_ptr(), a, b, c);
        self.ReleaseBuffer();
    }

    /// `Format(PCXSTR pszFormat, <one %d>)`.
    pub unsafe fn FormatInt(&mut self, pszFormat: *const WCHAR, a: INT) {
        let need = _scwprintf(pszFormat, a);
        let buf = self.format_begin(need);
        if buf.is_null() {
            return;
        }
        swprintf(buf, pszFormat, a);
        self.ReleaseBuffer();
    }
}

extern "C" {
    /// msvcrt `@ varargs _scwprintf(wstr)` — the character count a `swprintf` of the same
    /// arguments would produce, excluding the terminator. Negative on a bad format.
    #[doc(hidden)]
    pub fn _scwprintf(format: *const WCHAR, ...) -> INT;
    /// msvcrt `_vscwprintf(format, va_list)` / `_vswprintf(dest, format, va_list)`: ATL's
    /// wide StringTraits::FormatV pair.
    fn _vscwprintf(format: *const WCHAR, args: *mut c_void) -> INT;
    fn _vswprintf(dest: *mut WCHAR, format: *const WCHAR, args: *mut c_void) -> INT;
    /// msvcrt — case-insensitive wide compare, what ATL's W string traits use for
    /// `CompareNoCase`.
    fn _wcsicmp(left: *const WCHAR, right: *const WCHAR) -> INT;
    fn wcscmp(left: *const WCHAR, right: *const WCHAR) -> INT;
    /// msvcrt -- ChTraitsCRT<wchar_t>::StringLowercase/StringUppercase, what ATL's
    /// MakeLower/MakeUpper call: towlower/towupper over all of Unicode, not just ASCII.
    fn _wcslwr(s: *mut WCHAR) -> *mut WCHAR;
    fn _wcsupr(s: *mut WCHAR) -> *mut WCHAR;
}

impl PartialEq for CStringW {
    /// ATL compares CString by VALUE (`operator==` → `Compare() == 0`), not by buffer
    /// identity — which is what makes it usable as a CSimpleMap key.
    /// `wcscmp`: up to the first NUL, an embedded one included.
    fn eq(&self, other: &Self) -> bool {
        let upto_nul = |s: &[WCHAR]| -> usize { s.iter().position(|&c| c == 0).unwrap_or(s.len()) };
        let (a, b) = (self.chars(), other.chars());
        a[..upto_nul(a)] == b[..upto_nul(b)]
    }
}

impl CStringW {
    /// `MakeLower()` — cstringt.h, in place, returning the string.
    pub unsafe fn MakeLower(&mut self) {
        // zipfldr's NextUnique folds entry names with it to merge `Ä/` and `ä/`: an ASCII-only
        // fold kept them apart.
        let buf = self.GetBuffer(-1);
        if !buf.is_null() {
            _wcslwr(buf);
        }
        self.ReleaseBuffer();
    }

    /// `Find(XCHAR ch, int nStart = 0)` — cstringt.h. Index of the first occurrence at or
    /// after `nStart`, or -1. Rust has no default arguments, so every caller spells the
    /// start; ATL returns -1 rather than clamping when `nStart` is past the end.
    pub fn Find(&self, ch: WCHAR, nStart: i32) -> i32 {
        if nStart < 0 || nStart > self.GetLength() {
            return -1;
        }
        // The C scans to the first NUL (an embedded one stops it, and a NUL `ch` never hits).
        self.chars()[nStart as usize..]
            .iter()
            .take_while(|&&c| c != 0)
            .position(|&c| c == ch)
            .map_or(-1, |i| nStart + i as i32)
    }

    /// `FindOneOf(PCXSTR pszCharSet)` — cstringt.h (`wcspbrk`): the index of the first
    /// character that is in the set, or -1.
    pub unsafe fn FindOneOf(&self, pszCharSet: *const WCHAR) -> i32 {
        let p = self.as_ptr();
        let mut i = 0usize;
        while *p.add(i) != 0 {
            let mut q = pszCharSet;
            while *q != 0 {
                if *q == *p.add(i) {
                    return i as i32;
                }
                q = q.add(1);
            }
            i += 1;
        }
        -1
    }

    /// `Replace(PCXSTR pszOld, PCXSTR pszNew)` — cstringt.h:886: every non-overlapping
    /// occurrence, left to right, replaced text never rescanned; the count. (Rust has no
    /// overloads: [`CStringW::Replace`] is the one-character form.) An EMPTY `pszOld`
    /// returns 0 as MS ATL does; ReactOS's loop finds `L""` at the same place forever.
    pub unsafe fn ReplaceStr(&mut self, pszOld: *const WCHAR, pszNew: *const WCHAR) -> i32 {
        let nOld = wide_len(pszOld);
        if nOld == 0 || self.data_len() == 0 {
            return 0;
        }
        let nNew = wide_len(pszNew);
        let src = self.as_ptr();
        let n = self.data_len() as usize;
        let hit = |i: usize| (0..nOld).all(|k| *src.add(i + k) == *pszOld.add(k));
        let mut out = CStringW::new();
        let (mut i, mut start, mut count) = (0usize, 0usize, 0);
        while i + nOld <= n {
            if hit(i) {
                out.append(core::slice::from_raw_parts(src.add(start), i - start));
                // A NULL pszNew is ATL's "replace with empty" (wide_len gives 0); and
                // from_raw_parts(NULL, 0) is UB, so append only a real replacement.
                if nNew > 0 {
                    out.append(core::slice::from_raw_parts(pszNew, nNew));
                }
                i += nOld;
                start = i;
                count += 1;
            } else {
                i += 1;
            }
        }
        if count == 0 {
            return 0;
        }
        out.append(core::slice::from_raw_parts(src.add(start), n - start));
        *self = out;
        count
    }

    /// `GetEnvironmentVariable(PCXSTR pszVar)` — cstringt.h:658: the variable's value, TRUE;
    /// unset (or empty), the string emptied and FALSE.
    pub unsafe fn GetEnvironmentVariable(&mut self, pszVar: *const WCHAR) -> BOOL {
        let nLength = GetEnvironmentVariableW(pszVar, core::ptr::null_mut(), 0) as i32;
        if nLength > 0 {
            let pszBuffer = self.GetBuffer(nLength);
            GetEnvironmentVariableW(pszVar, pszBuffer, nLength as u32);
            self.ReleaseBuffer();
            return 1;
        }
        self.Empty();
        0
    }

    /// `CSimpleStringT::CopyChars(pchDest, nDestLen, pchSrc, nChars)` — atlsimpstr.h. ReactOS
    /// copies `nChars` and ignores `nDestLen`; MS ATL's is `memcpy_s`, which refuses an
    /// oversized copy and zeroes the destination. This takes the bounded form: a copy that
    /// would overrun leaves `pchDest` an empty string instead of writing past it.
    pub unsafe fn CopyChars(pchDest: *mut WCHAR, nDestLen: usize, pchSrc: *const WCHAR, nChars: i32) {
        if nChars <= 0 {
            return;
        }
        if nChars as usize > nDestLen {
            if nDestLen > 0 {
                *pchDest = 0;
            }
            return;
        }
        core::ptr::copy_nonoverlapping(pchSrc, pchDest, nChars as usize);
    }
}

impl core::ops::AddAssign<*mut WCHAR> for CStringW {
    /// The same `operator+=`, for the `LPWSTR` returns the C++ passes to it unchanged.
    fn add_assign(&mut self, rhs: *mut WCHAR) {
        unsafe { self.Append(rhs) }
    }
}

impl core::ops::AddAssign<WCHAR> for CStringW {
    /// `CSimpleStringT::operator+=(XCHAR)` — atlsimpstr.h, i.e. `AppendChar`
    /// (mydocs: `strSrcList += L'|'`).
    fn add_assign(&mut self, ch: WCHAR) {
        self.AppendChar(ch)
    }
}

impl core::ops::AddAssign<*const WCHAR> for CStringW {
    /// `CStringT::operator+=(PCXSTR)` — cstringt.h, i.e. `Append`.
    fn add_assign(&mut self, rhs: *const WCHAR) {
        unsafe { self.Append(rhs) }
    }
}

impl CStringW {
    /// `MakeUpper()` — msvcrt `_wcsupr`, as `MakeLower`.
    pub unsafe fn MakeUpper(&mut self) {
        let buf = self.GetBuffer(-1);
        if !buf.is_null() {
            _wcsupr(buf);
        }
        self.ReleaseBuffer();
    }

    /// `Find(PCXSTR pszSub, int iStart)` — cstringt.h (`wcsstr`): the index of the first
    /// occurrence at or after `iStart`, or -1. An empty `pszSub` matches at `iStart`.
    pub unsafe fn FindStr(&self, pszSub: *const WCHAR, iStart: i32) -> i32 {
        if pszSub.is_null() || iStart < 0 || iStart > self.GetLength() {
            return -1;
        }
        let n = wide_len(pszSub);
        let len = self.GetLength() as usize;
        let p = self.as_ptr();
        let mut i = iStart as usize;
        while i + n <= len {
            if (0..n).all(|k| *p.add(i + k) == *pszSub.add(k)) {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    /// `AllocSysString()` — a BSTR copy (oleaut32 `SysAllocStringLen`). Inline, so a module
    /// that never calls it never imports oleaut32 through this crate.
    #[inline]
    pub unsafe fn AllocSysString(&self) -> *mut WCHAR {
        extern "system" {
            fn SysAllocStringLen(str_in: *const WCHAR, ui: u32) -> *mut WCHAR;
        }
        SysAllocStringLen(self.as_ptr(), self.GetLength() as u32)
    }

    /// `FormatMessage(UINT nFormatID, ...)` with one insert (`%1`), cstringt.h: the resource
    /// string, then kernel32 `FormatMessageW(FORMAT_MESSAGE_FROM_STRING |
    /// FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_ARGUMENT_ARRAY)`.
    #[inline]
    pub unsafe fn FormatMessage(&mut self, nFormatID: UINT, arg1: *const WCHAR) {
        extern "system" {
            fn FormatMessageW(
                dwFlags: u32,
                lpSource: *const c_void,
                dwMessageId: u32,
                dwLanguageId: u32,
                lpBuffer: *mut WCHAR,
                nSize: u32,
                Arguments: *mut c_void,
            ) -> u32;
        }
        let mut fmt = CStringW::new();
        fmt.LoadStringW(nFormatID);
        self.FormatMessageStr(fmt.as_ptr(), arg1);
    }

    /// `FormatMessage(PCXSTR pszFormat, ...)` with one insert. `pszFormat` may be this string's
    /// own buffer (zipfldr's `strText.FormatMessage(strText.GetString(), path)`): FormatMessageW
    /// writes a fresh LocalAlloc'd buffer, so the source is read in full before any store here.
    #[inline]
    pub unsafe fn FormatMessageStr(&mut self, pszFormat: *const WCHAR, arg1: *const WCHAR) {
        extern "system" {
            fn FormatMessageW(
                dwFlags: u32,
                lpSource: *const c_void,
                dwMessageId: u32,
                dwLanguageId: u32,
                lpBuffer: *mut WCHAR,
                nSize: u32,
                Arguments: *mut c_void,
            ) -> u32;
        }
        let mut args: [usize; 1] = [arg1 as usize];
        let mut out: *mut WCHAR = core::ptr::null_mut();
        // FROM_STRING | ALLOCATE_BUFFER | ARGUMENT_ARRAY
        let n = FormatMessageW(
            0x400 | 0x100 | 0x2000,
            pszFormat as *const c_void,
            0,
            0,
            core::ptr::addr_of_mut!(out) as *mut WCHAR,
            0,
            args.as_mut_ptr() as *mut c_void,
        );
        if n == 0 || out.is_null() {
            self.Empty();
            return;
        }
        self.SetString(out, n as i32);
        LocalFree(out as HLOCAL);
    }
}

impl core::ops::Add<*const WCHAR> for CStringW {
    type Output = CStringW;
    /// `operator+(const CStringT&, PCXSTR)`.
    fn add(mut self, rhs: *const WCHAR) -> CStringW {
        unsafe { self.Append(rhs) };
        self
    }
}

impl Default for CStringW {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for CStringW {
    fn clone(&self) -> Self {
        let mut s = Self::new();
        s.assign(self.chars());
        s
    }
}

/// `CStringA` (`CStringT<char, ..>`), as far as modules use it: built from a WIDE string
/// (cstringt.h's ChTraitsCRT<char>::ConvertToBaseType: WideCharToMultiByte with
/// `_AtlGetConversionACP()`, CP_THREAD_ACP) and read back as an `LPCSTR`.
#[repr(C)]
pub struct CStringA {
    m_pszData: *mut u8,
}

impl CStringA {
    pub fn new() -> Self {
        CStringA {
            m_pszData: core::ptr::null_mut(),
        }
    }

    /// `CStringA(LPCSTR)`. NULL is the empty string, as in ATL. The C++ builds this
    /// temporary implicitly wherever a `char*` meets a `const CStringA&` parameter; without
    /// it rapps' FDI callbacks cast the `char*` itself to `*const CStringA` and read the
    /// buffer pointer out of the path text (arm64: a fault at address "X:\\Profi").
    pub unsafe fn from_ptr(pszSrc: *const c_char) -> Self {
        let mut s = Self::new();
        // LoadFromPtr_: a resource ID is a string-table load, never text to read. Loaded
        // wide and converted as `from_wide` converts, the thread code page.
        if !pszSrc.is_null() && (pszSrc as usize) >> 16 == 0 {
            let mut w = CStringW::new();
            w.LoadStringW((pszSrc as usize & 0xFFFF) as UINT);
            return Self::from_wide(w.GetString());
        }
        if !pszSrc.is_null() {
            let mut n = 0usize;
            while *pszSrc.add(n) != 0 {
                n += 1;
            }
            s.SetString(pszSrc, n as i32);
        }
        s
    }

    /// `CStringA(LPCWSTR)`. NULL is the empty string, as in ATL.
    pub unsafe fn from_wide(pszSrc: *const WCHAR) -> Self {
        Self::from_wide_cp(pszSrc, CP_THREAD_ACP)
    }

    /// atlconv.h `CW2AEX<N>(psz, nCodePage)`: the same conversion in a named code page
    /// (zipfldr converts entry names with CP_UTF8 or the archive's own page).
    pub unsafe fn from_wide_cp(pszSrc: *const WCHAR, cp: u32) -> Self {
        let mut s = Self::new();
        if pszSrc.is_null() {
            return s;
        }
        // GetBaseTypeLength(LPCWSTR): the converted length, terminator excluded.
        let n = WideCharToMultiByte(
            cp,
            0,
            pszSrc,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) - 1;
        if n < 0 {
            return s;
        }
        if !s.reserve(n) {
            return s;
        }
        let p = s.m_pszData;
        WideCharToMultiByte(
            cp,
            0,
            pszSrc,
            wide_len(pszSrc) as INT + 1,
            p,
            n + 1,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        *p.add(n as usize) = 0;
        s.set_data_len(n);
        s
    }

    /// `SetString(PCXSTR, int nLength)`: copy `nLength` chars and terminate.
    pub unsafe fn SetString(&mut self, pszSrc: *const c_char, nLength: i32) {
        if pszSrc.is_null() || nLength <= 0 {
            self.set_len(0);
            return;
        }
        if !self.reserve(nLength) {
            return;
        }
        core::ptr::copy_nonoverlapping(pszSrc as *const u8, self.m_pszData, nLength as usize);
        *self.m_pszData.add(nLength as usize) = 0;
        self.set_data_len(nLength);
    }

    /// `Append(PCXSTR)` / `operator+=` — atlsimpstr.h. Appending to self is not supported
    /// (the realloc would invalidate `pszSrc`), as for CStringW.
    pub unsafe fn Append(&mut self, pszSrc: *const c_char) {
        if pszSrc.is_null() {
            return;
        }
        let mut add = 0usize;
        while *pszSrc.add(add) != 0 {
            add += 1;
        }
        self.append(core::slice::from_raw_parts(pszSrc as *const u8, add));
    }

    /// `GetBuffer(int nMinBufferLength)` — atlsimpstr.h: writable, at least that many chars.
    pub fn GetBuffer(&mut self, nMinBufferLength: i32) -> *mut c_char {
        self.reserve(nMinBufferLength.max(self.data_len()));
        self.m_pszData as *mut c_char
    }

    /// `ReleaseBuffer(int nNewLength = -1)`: measured to the NUL.
    pub fn ReleaseBuffer(&mut self) {
        self.set_len_measured();
    }

    /// `ReleaseBufferSetLength(int nNewLength)`: the caller's length, terminated there.
    /// Also ATL's `ReleaseBuffer(int nNewLength)`, which Rust cannot overload onto
    /// `ReleaseBuffer()`: a NEGATIVE length means "measure to the NUL" (atlsimpstr.h), as
    /// ATL's ReleaseBuffer does before calling this. acppage's `ReleaseBuffer(Length)` gets
    /// LB_ERR (-1) for no selection; taken as given, it wrote the NUL one element before the
    /// buffer.
    pub fn ReleaseBufferSetLength(&mut self, nNewLength: i32) {
        if nNewLength < 0 {
            return self.ReleaseBuffer();
        }
        // ATL's SetLength throws past the allocation (AtlThrow); nothing here unwinds, and
        // the caller's length is usually a registry size that outran the buffer (fontext's
        // ERROR_MORE_DATA loop), so it is held to what the buffer holds, never a NUL past it.
        self.set_len(nNewLength);
    }

    /// `GetAllocLength()` — atlsimpstr.h: the characters the buffer can hold, NOT counting
    /// the terminator (ATL's `nAllocLength`).
    pub fn GetAllocLength(&self) -> i32 {
        (self.alloc_len() - 1).max(0)
    }

    /// `GetAt(int iChar)` — atlsimpstr.h; ATL asserts `iChar` is in range.
    pub fn GetAt(&self, iChar: i32) -> c_char {
        usize::try_from(iChar).ok().and_then(|i| self.chars().get(i)).map_or(0, |&c| c as c_char)
    }

    /// `Mid(int iFirst)` — cstringt.h, clamped as CStringW's.
    pub fn Mid(&self, iFirst: i32) -> Self {
        let first = iFirst.clamp(0, self.data_len()) as usize;
        let mut s = Self::new();
        s.assign(&self.chars()[first..]);
        s
    }

    /// `Replace(XCHAR chOld, XCHAR chNew)` — cstringt.h:925: every `chOld` up to the first
    /// NUL (FindChar is `strchr`), the count replaced.
    pub fn Replace(&mut self, chOld: c_char, chNew: c_char) -> i32 {
        let mut nCount = 0;
        let len = self.data_len() as usize;
        for c in self.alloc_slice_mut()[..len].iter_mut().take_while(|c| **c != 0) {
            if *c as c_char == chOld {
                *c = chNew as u8;
                nCount += 1;
            }
        }
        // A NUL `chOld`: ATL's strchr finds the terminator, overwrites it and then searches
        // past the end of the buffer. Not reproduced -- the string is left terminated.
        nCount
    }

    /// `(LPCSTR)str` -- never NULL, like `CStringW::GetString`.
    pub fn GetString(&self) -> *const u8 {
        if self.m_pszData.is_null() {
            b"\0".as_ptr()
        } else {
            self.m_pszData
        }
    }

    pub fn GetLength(&self) -> i32 {
        self.data_len()
    }
}

impl CStringA {
    /// `CStringA(const char* psz, int nLength)`.
    pub unsafe fn from_ptr_len(pszSrc: *const c_char, nLength: i32) -> Self {
        let mut s = Self::new();
        s.SetString(pszSrc, nLength);
        s
    }

    pub fn IsEmpty(&self) -> bool {
        self.data_len() == 0
    }
}

impl core::ops::Add<CStringA> for CStringA {
    type Output = CStringA;
    /// `operator+(const CStringT&, const CStringT&)`.
    fn add(mut self, rhs: CStringA) -> CStringA {
        // Append stops at rhs's first NUL, as the C++'s strlen-measured append does.
        let r = rhs.chars();
        self.append(&r[..r.iter().position(|&c| c == 0).unwrap_or(r.len())]);
        self
    }
}

impl Clone for CStringA {
    fn clone(&self) -> Self {
        let mut s = Self::new();
        s.assign(self.chars());
        s
    }
}

impl PartialEq for CStringA {
    /// `operator==` — a byte compare (cstringt.h's StringCompare is `strcmp`).
    fn eq(&self, other: &Self) -> bool {
        self.chars() == other.chars()
    }
}

/// atlconv.h `CA2WEX<N>(psz, nCodePage)`, as the string it converts to (`N` sizes ATL's
/// stack buffer only; the result here is always heap-backed and never truncated).
pub unsafe fn CA2WEX<const N: u32>(psz: LPCSTR, nCodePage: u32) -> CStringW {
    CStringW::from_ansi_cp(psz, nCodePage)
}

/// atlconv.h `CW2AEX<N>(psz, nCodePage)`.
pub unsafe fn CW2AEX<const N: u32>(psz: *const WCHAR, nCodePage: u32) -> CStringA {
    CStringA::from_wide_cp(psz, nCodePage)
}

impl Default for CStringA {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CStringA {
    fn drop(&mut self) {
        unsafe {
            string_free(self.m_pszData);
        }
    }
}

/// `CPath` (atlpath.h's `CPathT<CStringW>`, also spelled `CPathW`), as far as modules use it.
/// Each method is atlpath.h's body: shlwapi's `Path*W` on a `MAX_PATH` buffer of `m_strPath`.
#[cfg(feature = "path")]
#[derive(Clone)]
pub struct CPath {
    pub m_strPath: CStringW,
}

#[cfg(feature = "path")]
const MAX_PATH: i32 = 260;

#[cfg(feature = "path")]
extern "system" {
    fn PathCompactPathExW(
        pszOut: *mut WCHAR,
        pszSrc: *const WCHAR,
        cchMax: UINT,
        dwFlags: u32,
    ) -> BOOL;
    fn PathAppendW(pszPath: *mut WCHAR, pszMore: *const WCHAR) -> BOOL;
    fn PathCanonicalizeW(pszDst: *mut WCHAR, pszSrc: *const WCHAR) -> BOOL;
    fn PathFindFileNameW(pszPath: *const WCHAR) -> *const WCHAR;
    fn PathFindExtensionW(pszPath: *const WCHAR) -> *const WCHAR;
    fn PathAddBackslashW(pszPath: *mut WCHAR) -> *mut WCHAR;
    fn PathAddExtensionW(pszPath: *mut WCHAR, pszExt: *const WCHAR) -> BOOL;
    fn PathRemoveFileSpecW(pszPath: *mut WCHAR) -> BOOL;
    fn PathFileExistsW(pszPath: *const WCHAR) -> BOOL;
}

#[cfg(feature = "path")]
impl CPath {
    /// `CPathT()`: an empty path.
    pub fn new() -> Self {
        CPath {
            m_strPath: CStringW::new(),
        }
    }

    /// `CPathT(PCXSTR pszPath)`.
    pub unsafe fn from_ptr(pszPath: *const WCHAR) -> Self {
        CPath {
            m_strPath: CStringW::from_ptr(pszPath),
        }
    }

    /// `CPathT(const StringType&)` through `PCXSTR`: a copy of the string up to its first NUL
    /// (a CString's pointer is never a resource ID, so `from_ptr`'s other branch cannot apply).
    pub fn from_cstring(s: &CStringW) -> Self {
        let c = s.chars();
        let mut m_strPath = CStringW::new();
        m_strPath.assign(&c[..c.iter().position(|&ch| ch == 0).unwrap_or(c.len())]);
        CPath { m_strPath }
    }

    /// `AddBackslash()`.
    pub unsafe fn AddBackslash(&mut self) {
        let str = self.m_strPath.GetBuffer(MAX_PATH);
        PathAddBackslashW(str);
        self.m_strPath.ReleaseBuffer();
    }

    /// `AddExtension(pszExtension)`.
    pub unsafe fn AddExtension(&mut self, pszExtension: *const WCHAR) -> BOOL {
        let str = self.m_strPath.GetBuffer(MAX_PATH);
        let result = PathAddExtensionW(str, pszExtension);
        self.m_strPath.ReleaseBuffer();
        result
    }

    /// `Append(pszMore)`: shlwapi joins with exactly one backslash.
    pub unsafe fn Append(&mut self, pszMore: *const WCHAR) -> BOOL {
        let str = self.m_strPath.GetBuffer(MAX_PATH);
        let result = PathAppendW(str, pszMore);
        self.m_strPath.ReleaseBuffer();
        result
    }

    /// `Canonicalize()`: through a temporary, as PathCanonicalize may not run in place.
    pub unsafe fn Canonicalize(&mut self) {
        let mut strTemp = CStringW::new();
        let str = strTemp.GetBuffer(MAX_PATH);
        PathCanonicalizeW(str, self.m_strPath.GetString());
        strTemp.ReleaseBuffer();
        self.m_strPath = strTemp;
    }

    /// `FileExists()`.
    pub unsafe fn FileExists(&self) -> BOOL {
        PathFileExistsW(self.m_strPath.GetString())
    }

    /// `FindExtension()`: the extension's index, -1 for none.
    pub unsafe fn FindExtension(&self) -> INT {
        let str = self.m_strPath.GetString();
        let extension = PathFindExtensionW(str);
        if *extension == 0 {
            return -1;
        }
        extension.offset_from(str) as INT
    }

    /// `FindFileName()`: the file name's index, -1 for none.
    pub unsafe fn FindFileName(&self) -> INT {
        let str = self.m_strPath.GetString();
        let filename = PathFindFileNameW(str);
        if *filename == 0 {
            return -1;
        }
        filename.offset_from(str) as INT
    }

    /// `RemoveFileSpec()`.
    pub unsafe fn RemoveFileSpec(&mut self) -> BOOL {
        let str = self.m_strPath.GetBuffer(MAX_PATH);
        let result = PathRemoveFileSpecW(str);
        self.m_strPath.ReleaseBuffer();
        result
    }

    /// atlpath.h:180 `CompactPathEx(UINT nMaxChars, DWORD dwFlags = 0)`, line for line.
    pub unsafe fn CompactPathEx(&mut self, nMaxChars: UINT, dwFlags: u32) -> BOOL {
        let mut strTemp = CStringW::new();
        let str = strTemp.GetBuffer(nMaxChars as i32);
        let result = PathCompactPathExW(str, self.m_strPath.GetString(), nMaxChars, dwFlags);
        strTemp.ReleaseBuffer();
        self.m_strPath = strTemp;
        result
    }

    /// `operator PCXSTR()`.
    pub fn GetString(&self) -> *const WCHAR {
        self.m_strPath.GetString()
    }

    /// `operator const StringType&()`.
    pub fn as_cstring(&self) -> &CStringW {
        &self.m_strPath
    }
}

#[cfg(feature = "path")]
impl Default for CPath {
    fn default() -> Self {
        Self::new()
    }
}

/// `operator+=(PCXSTR pszMore)`: `Append`, not string concatenation.
#[cfg(feature = "path")]
impl core::ops::AddAssign<*const WCHAR> for CPath {
    fn add_assign(&mut self, pszMore: *const WCHAR) {
        unsafe {
            self.Append(pszMore);
        }
    }
}

#[cfg(feature = "path")]
impl core::ops::AddAssign<*mut WCHAR> for CPath {
    fn add_assign(&mut self, pszMore: *mut WCHAR) {
        *self += pszMore as *const WCHAR;
    }
}

#[cfg(feature = "path")]
impl core::ops::AddAssign<&CStringW> for CPath {
    fn add_assign(&mut self, more: &CStringW) {
        *self += more.GetString();
    }
}

impl Drop for CStringW {
    fn drop(&mut self) {
        unsafe {
            string_free(self.m_pszData);
        }
    }
}

#[cfg(test)]
mod collection_tests {
    use super::*;

    #[test]
    fn simple_map_finds_keys_through_its_tequal() {
        // shlwapi's CPropMapEqual: property names compare case-insensitively.
        struct NoCase;
        impl CSimpleMapEqual<u8> for NoCase {
            fn IsEqualKey(k1: &u8, k2: &u8) -> bool {
                k1.eq_ignore_ascii_case(k2)
            }
        }
        unsafe {
            let mut m: CSimpleMap<u8, i32, NoCase> = CSimpleMap::new();
            assert_eq!(m.SetAt(b'm', 1), 1);
            assert_eq!(m.SetAt(b'M', 2), 1);
            assert_eq!(m.GetSize(), 1, "SetAt overwrote the case-insensitive match");
            assert_eq!(m.Lookup(b'm'), 2);
            assert_eq!(*m.GetValuePtrAt(0), 2);
            assert!(m.GetValuePtrAt(1).is_null());

            let mut d: CSimpleMap<u8, i32> = CSimpleMap::new();
            d.SetAt(b'm', 1);
            d.SetAt(b'M', 2);
            assert_eq!(d.GetSize(), 2, "the default TEqual is operator==");
        }
    }

    #[test]
    fn simple_array_find_is_the_first_equal_index() {
        let mut a: CSimpleArray<u32> = CSimpleArray::new();
        a.Add(7);
        a.Add(9);
        a.Add(7);
        assert_eq!(a.Find(&7), 0);
        assert_eq!(a.Find(&9), 1);
        assert_eq!(a.Find(&3), -1);
    }

    #[test]
    fn simple_array_clone_is_a_deep_copy() {
        let mut a: CSimpleArray<u32> = CSimpleArray::new();
        a.Add(1);
        a.Add(2);
        let mut b = a.clone();
        b[0] = 5;
        assert_eq!((a[0], a.GetSize(), b[0], b[1], b.GetSize()), (1, 2, 5, 2, 2));
    }

    #[test]
    fn simple_array_index_reads_and_writes_in_place() {
        let mut a: CSimpleArray<u32> = CSimpleArray::new();
        a.Add(7);
        a.Add(9);
        assert_eq!(a[1], 9);
        a[0] = 4;
        assert_eq!(a.Find(&4), 0);
    }

    #[test]
    fn atl_list_remove_at_relinks_head_middle_and_tail() {
        let mut l: CAtlList<u32> = CAtlList::new();
        unsafe {
            let p1 = l.AddTail(1);
            let p2 = l.AddTail(2);
            let p3 = l.AddTail(3);
            l.RemoveAt(p2);
            let mut pos = l.GetHeadPosition();
            assert_eq!(*l.GetNext(&mut pos), 1);
            assert_eq!(*l.GetNext(&mut pos), 3);
            assert!(pos.is_null());
            l.RemoveAt(p1);
            l.RemoveAt(p3);
            assert!(l.IsEmpty());
            assert_eq!(l.GetCount(), 0);
        }
    }

    #[test]
    fn atl_list_remove_tail_drains_from_the_back_and_relinks() {
        let mut l: CAtlList<u32> = CAtlList::new();
        unsafe {
            let _ = l.AddTail(1);
            let _ = l.AddTail(2);
            let _ = l.AddTail(3);
            assert_eq!(l.RemoveTail(), Some(3));
            let _ = l.AddTail(4); // the new tail links after 2, not the freed 3
            let mut pos = l.GetHeadPosition();
            assert_eq!(*l.GetNext(&mut pos), 1);
            assert_eq!(*l.GetNext(&mut pos), 2);
            assert_eq!(*l.GetNext(&mut pos), 4);
            assert!(pos.is_null());
            assert_eq!(l.RemoveTail(), Some(4));
            assert_eq!(l.RemoveTail(), Some(2));
            assert_eq!(l.RemoveTail(), Some(1));
            assert_eq!(l.RemoveTail(), None);
            assert!(l.IsEmpty() && l.GetHeadPosition().is_null());
            let _ = l.AddTail(9); // head was reset too
            assert_eq!(l.RemoveHead(), Some(9));
        }
    }

    #[test]
    fn atl_list_find_pos_is_the_node_and_resumes_after_one() {
        let mut l: CAtlList<u32> = CAtlList::new();
        unsafe {
            let p1 = l.AddTail(5);
            let _ = l.AddTail(6);
            let p3 = l.AddTail(5);
            assert_eq!(l.FindPos(&5), p1);
            assert_eq!(l.FindPosAfter(&5, p1), p3);
            assert!(l.FindPosAfter(&5, p3).is_null());
            assert!(l.Find(&6) && !l.Find(&7));
            l.RemoveAll();
        }
    }
}

#[cfg(test)]
mod cstring_tests {
    //! CStringW/CStringA on the host: kernel32's LocalAlloc family (CLocalAllocator) and
    //! GetEnvironmentVariableW, shimmed over libc for the test binary only.
    use super::*;

    #[no_mangle]
    static __ImageBase: u8 = 0;
    static LAST_LOAD: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    #[no_mangle]
    extern "system" fn LoadStringW(_h: *mut c_void, id: u32, _buf: *mut WCHAR, _n: INT) -> INT {
        // No string table on the host; the ID asked for is recorded.
        LAST_LOAD.store(id, core::sync::atomic::Ordering::SeqCst);
        0
    }
    #[no_mangle]
    extern "system" fn MultiByteToWideChar(
        _cp: u32, _f: u32, _s: LPCSTR, _n: INT, _out: *mut WCHAR, _cch: INT,
    ) -> INT {
        0
    }
    #[no_mangle]
    extern "system" fn WideCharToMultiByte(
        _cp: u32, _f: u32, _w: *const WCHAR, _n: INT, _out: *mut u8, _cb: INT, _d: *const u8,
        _u: *mut BOOL,
    ) -> INT {
        0
    }

    #[test]
    fn catlarray_adds_by_index_and_insert_before_links_both_ways() {
        unsafe {
            let mut a: CAtlArray<u32> = CAtlArray::new();
            for i in 0..10 {
                assert_eq!(a.Add(i * 3), i as usize);
            }
            assert_eq!((a.GetCount(), *a.GetAt(9), a.GetAt(10).is_null()), (10, 27, true));
            let mut l: CAtlList<u32> = CAtlList::new();
            let b = l.AddTail(2);
            l.InsertBefore(b, 1);
            l.InsertBefore(core::ptr::null_mut(), 0);
            l.InsertAfter(b, 3);
            let mut pos = l.GetHeadPosition();
            let mut seen = [0u32; 4];
            for slot in seen.iter_mut() {
                *slot = *l.GetNext(&mut pos);
            }
            assert_eq!((seen, l.GetCount(), pos.is_null()), ([0, 1, 2, 3], 4, true));
            assert_eq!((l.RemoveHead(), l.GetCount()), (Some(0), 3));
            while l.RemoveHead().is_some() {}
            assert!(l.IsEmpty() && l.RemoveHead().is_none());
        }
    }

    #[test]
    fn a_narrow_strret_is_cstr_after_the_pointer_aligned_union() {
        unsafe {
            let mut sr = [0u8; 8 + 260];
            assert_eq!(crate::SHSetStrRet!(sr.as_mut_ptr(), b"hi\0".as_ptr()), 0);
            let at = core::mem::size_of::<usize>();
            assert_eq!((sr[0], &sr[at..at + 3]), (2, &b"hi\0"[..]));
        }
    }

    #[test]
    fn a_resource_id_pointer_loads_and_null_is_empty() {
        use core::sync::atomic::Ordering::SeqCst;
        unsafe {
            LAST_LOAD.store(0, SeqCst);
            let s = CStringW::from_ansi(0x60 as LPCSTR);
            assert_eq!((s.GetLength(), LAST_LOAD.load(SeqCst)), (0, 0x60));
            let a = CStringA::from_ptr(0x61 as *const c_char);
            assert_eq!(LAST_LOAD.load(SeqCst), 0x61);
            drop(a);
            LAST_LOAD.store(7, SeqCst);
            assert_eq!(CStringW::from_ptr(core::ptr::null()).GetLength(), 0);
            assert_eq!(LAST_LOAD.load(SeqCst), 7, "NULL is empty, not LoadString(0)");
        }
    }
    #[no_mangle]
    extern "system" fn LocalAlloc(_f: u32, n: usize) -> HLOCAL {
        unsafe { malloc(n) as HLOCAL }
    }
    #[no_mangle]
    extern "system" fn LocalReAlloc(p: HLOCAL, n: usize, _f: u32) -> HLOCAL {
        unsafe { realloc(p as *mut c_void, n) as HLOCAL }
    }
    #[no_mangle]
    extern "system" fn LocalFree(p: HLOCAL) -> HLOCAL {
        unsafe { free(p as *mut c_void) };
        core::ptr::null_mut()
    }
    #[no_mangle]
    extern "system" fn GetEnvironmentVariableW(name: LPCWSTR, buf: *mut WCHAR, size: u32) -> u32 {
        // One variable, SystemDrive=C:, with Win32's sizing contract: too small -> the
        // size needed INCLUDING the NUL; else the length copied, excluding it.
        let want: Vec<u16> = "SystemDrive\0".encode_utf16().collect();
        unsafe {
            if core::slice::from_raw_parts(name, want.len()) != want.as_slice() {
                return 0;
            }
            let v: Vec<u16> = "C:\0".encode_utf16().collect();
            if (size as usize) < v.len() {
                return v.len() as u32;
            }
            core::ptr::copy_nonoverlapping(v.as_ptr(), buf, v.len());
            (v.len() - 1) as u32
        }
    }

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    fn text(s: &CStringW) -> String {
        String::from_utf16(s.chars()).unwrap()
    }

    #[test]
    fn a_cstring_is_one_pointer_with_atls_header_in_front() {
        // AC_THREAD/_SearchData embed CStrings by value: ATL's object is m_pszData alone.
        assert_eq!(core::mem::size_of::<CStringW>(), core::mem::size_of::<usize>());
        assert_eq!(core::mem::size_of::<CStringA>(), core::mem::size_of::<usize>());
        unsafe {
            let mut s = CStringW::new();
            assert!(s.m_pszData.is_null() && s.GetLength() == 0 && *s.as_ptr() == 0);
            // Growing through several reallocations keeps the text and the header's counts.
            for i in 0..100u16 {
                s.AppendChar(b'a' as u16 + i % 26);
            }
            let h = string_data(s.m_pszData);
            assert_eq!(((*h).nDataLength, (*h).nRefs), (100, 1));
            assert!((*h).nAllocLength >= 100);
            assert_eq!(*s.as_ptr().add(100), 0);
            assert_eq!(&text(&s)[..3], "abc");
            let c = s.clone();
            assert_eq!(text(&c), text(&s));
            s.Empty();
            assert_eq!((s.GetLength(), c.GetLength()), (0, 100));
            let mut a = CStringA::from_ptr(b"hello\0".as_ptr() as *const c_char);
            assert_eq!(a.GetLength(), 5);
            a.Append(b" world\0".as_ptr() as *const c_char);
            assert_eq!((*string_data(a.m_pszData)).nDataLength, 11);
        }
    }

    #[test]
    fn release_buffer_set_length_negative_measures() {
        unsafe {
            let mut s = CStringW::new();
            let b = s.GetBuffer(4);
            for (i, c) in [b'a', b'b', 0].iter().enumerate() {
                *b.add(i) = *c as u16;
            }
            s.ReleaseBufferSetLength(-1); // ATL's ReleaseBuffer(-1): measured, not -1
            assert_eq!(s.GetLength(), 2);
        }
    }

    #[test]
    fn replace_str_counts_and_never_rescans_its_own_output() {
        unsafe {
            let mut s = CStringW::from_ptr(w("Downloading %ls...").as_ptr());
            assert_eq!(s.ReplaceStr(w("%ls").as_ptr(), w("").as_ptr()), 1);
            assert_eq!(text(&s), "Downloading ...");
            let mut s = CStringW::from_ptr(w("aaaa").as_ptr());
            assert_eq!(s.ReplaceStr(w("aa").as_ptr(), w("aaa").as_ptr()), 2);
            assert_eq!(text(&s), "aaaaaa");
            assert_eq!(s.ReplaceStr(w("x").as_ptr(), w("y").as_ptr()), 0);
            // ReactOS loops forever here; MS ATL (and this) answer 0.
            assert_eq!(s.ReplaceStr(w("").as_ptr(), w("y").as_ptr()), 0);
            assert_eq!(text(&s), "aaaaaa");
            // A NULL replacement is ATL's "replace with empty", never from_raw_parts(NULL, 0).
            let mut s = CStringW::from_ptr(w("a-b-c").as_ptr());
            assert_eq!(s.ReplaceStr(w("-").as_ptr(), core::ptr::null()), 2);
            assert_eq!(text(&s), "abc");
        }
    }

    #[test]
    fn find_one_of_is_wcspbrk() {
        unsafe {
            let s = CStringW::from_ptr(w("vcredist*x64").as_ptr());
            assert_eq!(s.FindOneOf(w("*<=>:/\\?").as_ptr()), 8);
            assert_eq!(s.FindOneOf(w("#").as_ptr()), -1);
            assert_eq!(CStringW::new().FindOneOf(w("a").as_ptr()), -1);
        }
    }

    #[test]
    fn copy_chars_never_writes_past_the_destination() {
        unsafe {
            let src = w("C:\\RAPPS");
            let mut dst = [0x7777u16; 4];
            CStringW::CopyChars(dst.as_mut_ptr(), dst.len(), src.as_ptr(), src.len() as i32);
            assert_eq!(dst, [0, 0x7777, 0x7777, 0x7777]); // refused: emptied, not overrun
            let mut big = [0u16; 16];
            CStringW::CopyChars(big.as_mut_ptr(), big.len(), src.as_ptr(), src.len() as i32);
            assert_eq!(&big[..src.len()], src.as_slice());
        }
    }

    #[test]
    fn get_environment_variable_sets_or_empties() {
        unsafe {
            let mut s = CStringW::from_ptr(w("old").as_ptr());
            assert_eq!(s.GetEnvironmentVariable(w("SystemDrive").as_ptr()), 1);
            assert_eq!(text(&s), "C:");
            assert_eq!(s.GetEnvironmentVariable(w("Nope").as_ptr()), 0);
            assert_eq!(s.GetLength(), 0);
        }
    }

    #[test]
    fn cstringa_append() {
        unsafe {
            let mut a = CStringA::from_ptr(b"\\\0".as_ptr() as *const c_char);
            a.Append(b"cab.cab\0".as_ptr() as *const c_char);
            a.Append(core::ptr::null());
            assert_eq!(core::slice::from_raw_parts(a.GetString(), a.GetLength() as usize), b"\\cab.cab");
        }
    }
}

#[cfg(test)]
mod zipfldr_surface_tests {
    use super::*;

    // Host stand-ins for msvcrt's towupper/towlower-based case mapping (BMP, 1:1 only).
    unsafe fn map_case(s: *mut WCHAR, upper: bool) -> *mut WCHAR {
        let mut i = 0usize;
        while *s.add(i) != 0 {
            if let Some(c) = char::from_u32(*s.add(i) as u32) {
                let m: Vec<char> =
                    if upper { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
                if let [one] = m[..] {
                    if (one as u32) <= 0xFFFF {
                        *s.add(i) = one as u32 as WCHAR;
                    }
                }
            }
            i += 1;
        }
        s
    }
    #[no_mangle]
    unsafe extern "C" fn _wcsupr(s: *mut WCHAR) -> *mut WCHAR {
        map_case(s, true)
    }
    #[no_mangle]
    unsafe extern "C" fn _wcslwr(s: *mut WCHAR) -> *mut WCHAR {
        map_case(s, false)
    }

    #[test]
    fn make_upper_lower_fold_beyond_ascii() {
        unsafe {
            let text = |s: &CStringW| {
                String::from_utf16(core::slice::from_raw_parts(s.GetString(), s.GetLength() as usize))
                    .unwrap()
            };
            let mut s = CStringW::from_ptr(w("Äb/ä").as_ptr());
            s.MakeLower();
            assert_eq!(text(&s), "äb/ä");
            s.MakeUpper();
            assert_eq!(text(&s), "ÄB/Ä");
        }
    }

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(core::iter::once(0)).collect()
    }

    #[test]
    fn findstr_makeupper_add_and_setcount() {
        unsafe {
            let hay = w("foo/BAR/baz");
            let mut s = CStringW::from_ptr(hay.as_ptr());
            assert_eq!(s.FindStr(w("BAR").as_ptr(), 0), 4);
            assert_eq!(s.FindStr(w("BAR").as_ptr(), 5), -1);
            assert_eq!(s.FindStr(w("").as_ptr(), 3), 3);
            s.MakeUpper();
            assert_eq!(s.FindStr(w("BAZ").as_ptr(), 0), 8);
            let t = s.clone() + w("!").as_ptr();
            assert_eq!(t.GetLength(), 12);
            let mut a: CAtlArray<u8> = CAtlArray::new();
            assert!(a.SetCount(5));
            assert_eq!(a.GetCount(), 5);
            assert_eq!(*a.GetAt(4), 0);
            assert!(a.SetCount(2));
            assert_eq!(a.GetCount(), 2);
            let x = CStringA::from_ptr_len(b"abcdef\0".as_ptr() as *const c_char, 3);
            assert!(x == x.clone() && !x.IsEmpty() && x.GetLength() == 3);
            assert!(CStringA::new().IsEmpty());
            // `CStringW(pch, nLength)`: exactly nLength characters, a NUL inside included
            // (ACLCustomMRU passes QueryStringValue's count, terminator and all).
            let src = w("abc\0de");
            let y = CStringW::from_ptr_len(src.as_ptr(), 4);
            assert_eq!(y.GetLength(), 4);
            assert_eq!(*y.as_ptr().add(2), b'c' as u16);
        }
    }
}
