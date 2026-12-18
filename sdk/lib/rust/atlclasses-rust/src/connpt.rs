//! ATL's connection points (atlcom.h): `CComDynamicUnkArray`, `IConnectionPointImpl<T, piid,
//! CDV>`, `IConnectionPointContainerImpl<T>` and the two `CComEnum`s they hand out
//! (`IEnumConnections`, `IEnumConnectionPoints`).
//!
//! The C++ templates are split the way `cpp_app` lays a class out. The DATA is here, `#[repr(C)]`
//! in C++'s order: an `IConnectionPointImpl` subobject is its `_ICPLocator<piid>` vptr and then
//! `m_vec`; an `IConnectionPointContainerImpl` subobject is its `IConnectionPointContainer`
//! vptr alone. The VTABLES depend on `T` (AddRef/Release are the object's, and
//! `GetConnectionPointContainer` is `T::QueryInterface`), so `cpp_app` renders one per
//! instantiation, each slot a thunk into the functions below. The `piid` template argument is
//! a value those thunks pass in.
//!
//! Divergence from ReactOS's atlcom.h, on purpose: its `EnumConnectionPoints` hands the
//! enumerator a buffer it OWNS (`AtlFlagTakeOwnership`, whose `_CopyInterface::destroy`
//! Releases every entry) but never AddRefs the entries it puts there, so destroying the
//! enumerator over-releases every connection point (and through it, the object). The buffer
//! here holds a reference per entry, as Microsoft's ATL does (it copies with AddRef).

use core::ffi::c_void;
use core::ptr::null_mut;
use core::sync::atomic::{AtomicI32, Ordering};

use crate::com::{com_add_ref, com_release, module_lock, module_unlock, HRESULT, S_OK};
use crate::com::{E_NOINTERFACE, E_OUTOFMEMORY, E_POINTER};

pub const S_FALSE: HRESULT = 1;
pub const E_FAIL: HRESULT = 0x8000_4005_u32 as i32;
pub const E_INVALIDARG: HRESULT = 0x8007_0057_u32 as i32;
/// olectl.h.
pub const CONNECT_E_NOCONNECTION: HRESULT = 0x8004_0200_u32 as i32;
pub const CONNECT_E_ADVISELIMIT: HRESULT = 0x8004_0201_u32 as i32;
pub const CONNECT_E_CANNOTCONNECT: HRESULT = 0x8004_0202_u32 as i32;

/// The IIDs as bytes (ocidl.idl): `{B196B28x-BAB4-101A-B69C-00AA00341D07}`.
const fn ocidl_iid(x: u8) -> [u8; 16] {
    [x, 0xB2, 0x96, 0xB1, 0xB4, 0xBA, 0x1A, 0x10, 0xB6, 0x9C, 0x00, 0xAA, 0x00, 0x34, 0x1D, 0x07]
}
pub static IID_ICONNECTIONPOINTCONTAINER: [u8; 16] = ocidl_iid(0x84);
pub static IID_IENUMCONNECTIONPOINTS: [u8; 16] = ocidl_iid(0x85);
pub static IID_ICONNECTIONPOINT: [u8; 16] = ocidl_iid(0x86);
pub static IID_IENUMCONNECTIONS: [u8; 16] = ocidl_iid(0x87);
const IID_IUNKNOWN: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

/// The 16 bytes of the IID at `riid` (a `REFIID`, so never null in a COM call).
unsafe fn iid_at(riid: *const c_void) -> [u8; 16] {
    core::ptr::read_unaligned(riid as *const [u8; 16])
}

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn realloc(p: *mut c_void, size: usize) -> *mut c_void;
    fn free(p: *mut c_void);
}

/// `_DEFAULT_VECTORLENGTH`.
const DEFAULT_VECTORLENGTH: i32 = 4;

/// `CComDynamicUnkArray`: the sinks of one connection point, cookie = index + 1. A removed
/// sink leaves a NULL hole that `Add` reuses, so cookies stay stable.
///
/// The fields are ATL's (protected there, private here): `m_ppUnk` is null or a CRT block of
/// `m_nSize` slots, every one initialized (null or a sink), and only these methods change it.
#[repr(C)]
pub struct CComDynamicUnkArray {
    m_nSize: i32,
    m_ppUnk: *mut *mut c_void,
}

impl Default for CComDynamicUnkArray {
    fn default() -> Self {
        Self::new()
    }
}

impl CComDynamicUnkArray {
    pub const fn new() -> Self {
        CComDynamicUnkArray { m_nSize: 0, m_ppUnk: null_mut() }
    }

    pub fn begin(&self) -> *mut *mut c_void {
        self.m_ppUnk
    }

    pub fn end(&self) -> *mut *mut c_void {
        if self.m_ppUnk.is_null() {
            return self.m_ppUnk;
        }
        self.m_ppUnk.wrapping_add(self.m_nSize as usize)
    }

    /// The slots, holes included.
    fn slots(&self) -> &[*mut c_void] {
        if self.m_ppUnk.is_null() {
            return &[];
        }
        // SAFETY: m_nSize initialized slots behind m_ppUnk (see the struct).
        unsafe { core::slice::from_raw_parts(self.m_ppUnk, self.m_nSize as usize) }
    }

    fn slots_mut(&mut self) -> &mut [*mut c_void] {
        if self.m_ppUnk.is_null() {
            return &mut [];
        }
        // SAFETY: as `slots`; `&mut self` makes the borrow exclusive.
        unsafe { core::slice::from_raw_parts_mut(self.m_ppUnk, self.m_nSize as usize) }
    }

    pub fn GetAt(&self, nIndex: i32) -> *mut c_void {
        usize::try_from(nIndex).ok().and_then(|i| self.slots().get(i).copied()).unwrap_or(null_mut())
    }

    pub fn GetUnknown(&self, dwCookie: u32) -> *mut c_void {
        if dwCookie != 0 && dwCookie <= self.m_nSize as u32 {
            self.GetAt(dwCookie as i32 - 1)
        } else {
            null_mut()
        }
    }

    /// The cookie of the slot holding `*ppFind`'s pointer (the first one), or 0.
    pub unsafe fn GetCookie(&self, ppFind: *mut *mut c_void) -> u32 {
        if ppFind.is_null() || (*ppFind).is_null() {
            return 0;
        }
        let mut cookie = 1u32;
        let mut x = self.begin();
        while x < self.end() {
            if *x == *ppFind {
                return cookie;
            }
            cookie += 1;
            x = x.add(1);
        }
        0
    }

    /// The new sink's cookie, or 0 when the array cannot grow.
    pub unsafe fn Add(&mut self, pUnk: *mut c_void) -> u32 {
        let ptr = core::mem::size_of::<*mut c_void>();
        if self.m_nSize == 0 {
            let bytes = DEFAULT_VECTORLENGTH as usize * ptr;
            let a = malloc(bytes) as *mut *mut c_void;
            if a.is_null() {
                return 0;
            }
            core::ptr::write_bytes(a as *mut u8, 0, bytes);
            self.m_ppUnk = a;
            self.m_nSize = DEFAULT_VECTORLENGTH;
        }
        let mut cookie = 1u32;
        let mut x = self.begin();
        while x < self.end() {
            if (*x).is_null() {
                *x = pUnk;
                return cookie;
            }
            cookie += 1;
            x = x.add(1);
        }
        let new_size = self.m_nSize * 2;
        let a = realloc(self.m_ppUnk as *mut c_void, new_size as usize * ptr) as *mut *mut c_void;
        if a.is_null() {
            return 0;
        }
        self.m_ppUnk = a;
        core::ptr::write_bytes(
            a.add(self.m_nSize as usize) as *mut u8,
            0,
            (new_size - self.m_nSize) as usize * ptr,
        );
        let cookie = self.m_nSize as u32 + 1;
        self.m_nSize = new_size;
        *self.m_ppUnk.add(cookie as usize - 1) = pUnk;
        cookie
    }

    /// Clears the slot (no Release: the caller owns the reference); FALSE for a bad or empty
    /// cookie.
    pub fn Remove(&mut self, dwCookie: u32) -> i32 {
        // Cookie 0 wraps to an index no array reaches.
        match self.slots_mut().get_mut(dwCookie.wrapping_sub(1) as usize) {
            Some(slot) if !slot.is_null() => {
                *slot = null_mut();
                1
            }
            _ => 0,
        }
    }
}

impl Drop for CComDynamicUnkArray {
    fn drop(&mut self) {
        unsafe { free(self.m_ppUnk as *mut c_void) }
    }
}

/// An `IConnectionPointImpl<T, piid, CComDynamicUnkArray>` subobject: the vptr cpp_app's
/// per-instantiation table fills (`_LocCPQueryInterface`, T's AddRef/Release, then
/// IConnectionPoint's five methods -- IConnectionPoint's own slot order), and the sinks.
#[repr(C)]
pub struct IConnectionPointImpl {
    pub __vtbl: *const c_void,
    pub m_vec: CComDynamicUnkArray,
}

impl Default for IConnectionPointImpl {
    fn default() -> Self {
        IConnectionPointImpl { __vtbl: core::ptr::null(), m_vec: CComDynamicUnkArray::new() }
    }
}

impl Drop for IConnectionPointImpl {
    /// `~IConnectionPointImpl`: every live sink's reference is released.
    fn drop(&mut self) {
        unsafe {
            let mut x = self.m_vec.begin();
            while x < self.m_vec.end() {
                if !(*x).is_null() {
                    com_release(*x);
                }
                x = x.add(1);
            }
        }
    }
}

/// `_LocCPQueryInterface`: the point answers IConnectionPoint and IUnknown with itself, and
/// AddRefs through its own slot 1 (the object's AddRef).
pub unsafe fn cp_loc_query_interface(
    this: *mut IConnectionPointImpl,
    riid: *const c_void,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    let iid = iid_at(riid);
    if iid == IID_ICONNECTIONPOINT || iid == IID_IUNKNOWN {
        *ppv = this as *mut c_void;
        com_add_ref(this as *mut c_void);
        S_OK
    } else {
        *ppv = null_mut();
        E_NOINTERFACE
    }
}

/// `GetConnectionInterface`: the instantiation's `*piid`.
pub unsafe fn cp_get_connection_interface(piid: *const c_void, piid2: *mut c_void) -> HRESULT {
    if piid2.is_null() {
        return E_POINTER;
    }
    core::ptr::copy_nonoverlapping(piid as *const u8, piid2 as *mut u8, 16);
    S_OK
}

/// `Advise`: the sink is QueryInterface'd for the point's interface `piid` and kept.
pub unsafe fn cp_advise(
    this: *mut IConnectionPointImpl,
    piid: *const c_void,
    pUnkSink: *mut c_void,
    pdwCookie: *mut u32,
) -> HRESULT {
    if !pdwCookie.is_null() {
        *pdwCookie = 0;
    }
    if pUnkSink.is_null() || pdwCookie.is_null() {
        return E_POINTER;
    }
    let mut target: *mut c_void = null_mut();
    let hr = crate::com::com_query_interface(pUnkSink, piid, &mut target);
    if hr >= 0 {
        *pdwCookie = (*this).m_vec.Add(target);
        if *pdwCookie != 0 {
            S_OK
        } else {
            com_release(target);
            CONNECT_E_ADVISELIMIT
        }
    } else if hr == E_NOINTERFACE {
        CONNECT_E_CANNOTCONNECT
    } else {
        hr
    }
}

/// oaidl.idl `IID_IDispatch` {00020400-0000-0000-C000-000000000046}.
pub static IID_IDISPATCH: [u8; 16] =
    [0x00, 0x04, 0x02, 0x00, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

/// browseui's `MyIConnectionPointImpl<T, piid>::Advise` (newatlinterfaces.h), the one method
/// that template overrides: the sink is QueryInterface'd for `IID_IDispatch`, NOT the point's
/// `piid` -- a dispinterface's sinks (DWebBrowserEvents2) answer only IDispatch -- and the
/// `m_vec.Add` is bracketed by `pThis->Lock()/Unlock()`. cpp_app renders it only for a root
/// whose Lock is a no-op (`CComMultiThreadModelNoCS` / `CComSingleThreadModel`), so the
/// bracket is the empty statement it compiles to there.
pub unsafe fn cp_advise_dispatch(
    this: *mut IConnectionPointImpl,
    pUnkSink: *mut c_void,
    pdwCookie: *mut u32,
) -> HRESULT {
    if !pdwCookie.is_null() {
        *pdwCookie = 0;
    }
    if pUnkSink.is_null() || pdwCookie.is_null() {
        return E_POINTER;
    }
    let mut advise_sink: *mut c_void = null_mut();
    let hr = crate::com::com_query_interface(
        pUnkSink,
        IID_IDISPATCH.as_ptr() as *const c_void,
        &mut advise_sink,
    );
    if hr < 0 {
        return if hr == E_NOINTERFACE { CONNECT_E_CANNOTCONNECT } else { hr };
    }
    let new_cookie = (*this).m_vec.Add(advise_sink);
    *pdwCookie = new_cookie;
    if new_cookie != 0 {
        S_OK
    } else {
        com_release(advise_sink);
        CONNECT_E_ADVISELIMIT
    }
}

/// `Unadvise`.
pub unsafe fn cp_unadvise(this: *mut IConnectionPointImpl, dwCookie: u32) -> HRESULT {
    let target = (*this).m_vec.GetUnknown(dwCookie);
    if (*this).m_vec.Remove(dwCookie) != 0 {
        if !target.is_null() {
            com_release(target);
        }
        S_OK
    } else {
        CONNECT_E_NOCONNECTION
    }
}

/// ocidl.h `CONNECTDATA`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CONNECTDATA {
    pub pUnk: *mut c_void,
    pub dwCookie: u32,
}

/// `EnumConnections`: a snapshot of the live sinks, each AddRef'd for the enumerator.
pub unsafe fn cp_enum_connections(
    this: *mut IConnectionPointImpl,
    ppEnum: *mut *mut c_void,
) -> HRESULT {
    if ppEnum.is_null() {
        return E_POINTER;
    }
    *ppEnum = null_mut();
    let v = &(*this).m_vec;
    let n = v.m_nSize.max(0) as usize;
    let buf = malloc(n.max(1) * core::mem::size_of::<CONNECTDATA>()) as *mut CONNECTDATA;
    if buf.is_null() {
        return E_OUTOFMEMORY;
    }
    let mut count = 0usize;
    let mut x = v.begin();
    while x < v.end() {
        if !(*x).is_null() {
            com_add_ref(*x);
            *buf.add(count) = CONNECTDATA { pUnk: *x, dwCookie: v.GetCookie(x) };
            count += 1;
        }
        x = x.add(1);
    }
    ComEnum::create(KIND_CONNECTIONS, buf as *mut u8, count, ppEnum)
}

/// atlbase.h `AtlAdvise`: the container's point for `iid`, advised with `pUnk`.
pub unsafe fn AtlAdvise<C, U, G>(pUnkCP: *mut C, pUnk: *mut U, iid: *const G, pdw: *mut u32) -> HRESULT {
    with_point(pUnkCP as *mut c_void, iid as *const c_void, |cp| {
        type Advise = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u32) -> HRESULT;
        let vtbl = *(cp as *const *const Advise);
        (*vtbl.add(5))(cp, pUnk as *mut c_void, pdw)
    })
}

/// atlbase.h `AtlUnadvise`.
pub unsafe fn AtlUnadvise<C, G>(pUnkCP: *mut C, iid: *const G, dw: u32) -> HRESULT {
    with_point(pUnkCP as *mut c_void, iid as *const c_void, |cp| {
        type Unadvise = unsafe extern "system" fn(*mut c_void, u32) -> HRESULT;
        let vtbl = *(cp as *const *const Unadvise);
        (*vtbl.add(6))(cp, dw)
    })
}

/// QueryInterface(IID_IConnectionPointContainer) + FindConnectionPoint(iid) (slot 4), `f` on
/// the point, every reference released (the two CComPtr locals).
unsafe fn with_point(
    unk: *mut c_void,
    iid: *const c_void,
    f: impl FnOnce(*mut c_void) -> HRESULT,
) -> HRESULT {
    if unk.is_null() {
        return E_INVALIDARG;
    }
    let mut container: *mut c_void = null_mut();
    let hr = crate::com::com_query_interface(
        unk,
        IID_ICONNECTIONPOINTCONTAINER.as_ptr() as *const c_void,
        &mut container,
    );
    if hr < 0 {
        return hr;
    }
    type Find = unsafe extern "system" fn(*mut c_void, *const c_void, *mut *mut c_void) -> HRESULT;
    let mut cp: *mut c_void = null_mut();
    let vtbl = *(container as *const *const Find);
    let hr = (*vtbl.add(4))(container, iid, &mut cp);
    com_release(container);
    if hr < 0 {
        return hr;
    }
    let hr = f(cp);
    com_release(cp);
    hr
}

/// One `CONNECTION_POINT_ENTRY`: the point's offset from the CONTAINER subobject
/// (`offsetofclass(_ICPLocator<&iid>, T) - offsetofclass(IConnectionPointContainerImpl<T>, T)`).
pub type ConnMapEntry = isize;

/// Address arithmetic only: the point `off` bytes from the container subobject.
fn point_at(container: *mut c_void, off: ConnMapEntry) -> *mut c_void {
    (container as *mut u8).wrapping_offset(off) as *mut c_void
}

/// `FindConnectionPoint`: the point whose `GetConnectionInterface` (slot 3) is `riid`,
/// AddRef'd.
pub unsafe fn cpc_find_connection_point(
    container: *mut c_void,
    map: &[ConnMapEntry],
    riid: *const c_void,
    ppCP: *mut *mut c_void,
) -> HRESULT {
    if ppCP.is_null() {
        return E_POINTER;
    }
    *ppCP = null_mut();
    type GetIface = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
    for &off in map {
        let cp = point_at(container, off);
        let mut iid = [0u8; 16];
        let vtbl = *(cp as *const *const GetIface);
        if (*vtbl.add(3))(cp, iid.as_mut_ptr() as *mut c_void) >= 0
            && iid_at(riid) == iid
        {
            *ppCP = cp;
            com_add_ref(cp);
            return S_OK;
        }
    }
    CONNECT_E_NOCONNECTION
}

/// `EnumConnectionPoints`: every point in map order, each holding a reference (see the
/// module note on ReactOS's over-release).
pub unsafe fn cpc_enum_connection_points(
    container: *mut c_void,
    map: &[ConnMapEntry],
    ppEnum: *mut *mut c_void,
) -> HRESULT {
    if ppEnum.is_null() {
        return E_POINTER;
    }
    *ppEnum = null_mut();
    let buf = malloc(map.len().max(1) * core::mem::size_of::<*mut c_void>()) as *mut *mut c_void;
    if buf.is_null() {
        return E_OUTOFMEMORY;
    }
    for (i, &off) in map.iter().enumerate() {
        let cp = point_at(container, off);
        com_add_ref(cp);
        *buf.add(i) = cp;
    }
    let hr = ComEnum::create(KIND_POINTS, buf as *mut u8, map.len(), ppEnum);
    hr
}

// -------------------------------------------------------------------------------------------
// CComObject<CComEnum<IEnumX, &IID_IEnumX, T, Copy>>
// -------------------------------------------------------------------------------------------

/// What a `ComEnum` enumerates: a plain integer in the `#[repr(C)]` object, as a C field
/// would be (an enum there makes any other value UB). Only these two are ever stored.
type Kind = u32;
/// IEnumConnections over CONNECTDATA, `_Copy<CONNECTDATA>` (copy AddRefs pUnk).
const KIND_CONNECTIONS: Kind = 0;
/// IEnumConnectionPoints over IConnectionPoint*, `_CopyInterface` (copy AddRefs).
const KIND_POINTS: Kind = 1;

/// The element size.
fn kind_size(kind: Kind) -> usize {
    if kind == KIND_CONNECTIONS {
        core::mem::size_of::<CONNECTDATA>()
    } else {
        core::mem::size_of::<*mut c_void>()
    }
}
/// The enumerator's own IID.
fn kind_iid(kind: Kind) -> &'static [u8; 16] {
    if kind == KIND_CONNECTIONS {
        &IID_IENUMCONNECTIONS
    } else {
        &IID_IENUMCONNECTIONPOINTS
    }
}
/// The interface pointer an element holds.
unsafe fn kind_unk(kind: Kind, p: *const u8) -> *mut c_void {
    if kind == KIND_CONNECTIONS {
        (*(p as *const CONNECTDATA)).pUnk
    } else {
        *(p as *const *mut c_void)
    }
}

/// IEnumConnections / IEnumConnectionPoints share one slot layout: IUnknown, Next, Skip,
/// Reset, Clone.
#[repr(C)]
struct EnumVtbl {
    query_interface: unsafe extern "system" fn(*mut ComEnum, *const c_void, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut ComEnum) -> u32,
    release: unsafe extern "system" fn(*mut ComEnum) -> u32,
    next: unsafe extern "system" fn(*mut ComEnum, u32, *mut u8, *mut u32) -> HRESULT,
    skip: unsafe extern "system" fn(*mut ComEnum, u32) -> HRESULT,
    reset: unsafe extern "system" fn(*mut ComEnum) -> HRESULT,
    clone: unsafe extern "system" fn(*mut ComEnum, *mut *mut c_void) -> HRESULT,
}

static ENUM_VTBL: EnumVtbl = EnumVtbl {
    query_interface: enum_query_interface,
    add_ref: enum_add_ref,
    release: enum_release,
    next: enum_next,
    skip: enum_skip,
    reset: enum_reset,
    clone: enum_clone,
};

/// `CComEnumImpl`: `m_begin..m_end` with the cursor `m_iter`. The enumerator that OWNS the
/// buffer (`AtlFlagTakeOwnership`) destroys its elements and frees it; a Clone shares the
/// buffer and keeps the owner alive through `m_spUnk`, as `Clone` passes `this`.
#[repr(C)]
struct ComEnum {
    vtbl: *const EnumVtbl,
    refs: AtomicI32,
    kind: Kind,
    owns: bool,
    sp_unk: *mut c_void,
    begin: *mut u8,
    end: *mut u8,
    iter: *mut u8,
}

impl ComEnum {
    /// A new owning enumerator over `buf[..n]`, QueryInterface'd into `*ppEnum`. On failure
    /// the buffer's elements are released and the buffer freed.
    unsafe fn create(kind: Kind, buf: *mut u8, n: usize, ppEnum: *mut *mut c_void) -> HRESULT {
        let end = buf.add(n * kind_size(kind));
        let e = malloc(core::mem::size_of::<ComEnum>()) as *mut ComEnum;
        if e.is_null() {
            let mut p = buf;
            while p < end {
                let u = kind_unk(kind, p);
                if !u.is_null() {
                    com_release(u);
                }
                p = p.add(kind_size(kind));
            }
            free(buf as *mut c_void);
            return E_OUTOFMEMORY;
        }
        e.write(ComEnum {
            vtbl: &ENUM_VTBL,
            refs: AtomicI32::new(0),
            kind,
            owns: true,
            sp_unk: null_mut(),
            begin: buf,
            end,
            iter: buf,
        });
        module_lock(); // CComObject's constructor
        enum_query_interface(e, kind_iid(kind).as_ptr() as *const c_void, ppEnum)
    }
}

unsafe extern "system" fn enum_query_interface(
    this: *mut ComEnum,
    riid: *const c_void,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    let iid = iid_at(riid);
    if iid == IID_IUNKNOWN || iid == *kind_iid((*this).kind) {
        *ppv = this as *mut c_void;
        enum_add_ref(this);
        S_OK
    } else {
        *ppv = null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn enum_add_ref(this: *mut ComEnum) -> u32 {
    ((*this).refs.fetch_add(1, Ordering::SeqCst) + 1) as u32
}

unsafe extern "system" fn enum_release(this: *mut ComEnum) -> u32 {
    let n = (*this).refs.fetch_sub(1, Ordering::SeqCst) - 1;
    if n == 0 {
        let e = &*this;
        if e.owns {
            let mut p = e.begin;
            while p < e.end {
                let u = kind_unk(e.kind, p);
                if !u.is_null() {
                    com_release(u);
                }
                p = p.add(kind_size(e.kind));
            }
            free(e.begin as *mut c_void);
        }
        if !e.sp_unk.is_null() {
            com_release(e.sp_unk);
        }
        free(this as *mut c_void);
        module_unlock();
    }
    n as u32
}

unsafe extern "system" fn enum_next(
    this: *mut ComEnum,
    celt: u32,
    rgelt: *mut u8,
    pceltFetched: *mut u32,
) -> HRESULT {
    let e = &mut *this;
    if !pceltFetched.is_null() {
        *pceltFetched = 0;
    }
    if celt == 0 {
        return E_INVALIDARG;
    }
    if rgelt.is_null() || (celt != 1 && pceltFetched.is_null()) {
        return E_POINTER;
    }
    if e.begin.is_null() || e.end.is_null() || e.iter.is_null() {
        return E_FAIL;
    }
    let sz = kind_size(e.kind);
    let available = ((e.end as usize - e.iter as usize) / sz) as u32;
    let fetch = celt.min(available);
    if !pceltFetched.is_null() {
        *pceltFetched = fetch;
    }
    for i in 0..fetch as usize {
        // Copy::copy: the element, its interface AddRef'd for the caller.
        core::ptr::copy_nonoverlapping(e.iter, rgelt.add(i * sz), sz);
        let u = kind_unk(e.kind, e.iter);
        if !u.is_null() {
            com_add_ref(u);
        }
        e.iter = e.iter.add(sz);
    }
    if available < celt {
        S_FALSE
    } else {
        S_OK
    }
}

unsafe extern "system" fn enum_skip(this: *mut ComEnum, celt: u32) -> HRESULT {
    let e = &mut *this;
    if celt == 0 {
        return E_INVALIDARG;
    }
    let sz = kind_size(e.kind);
    let available = if e.iter.is_null() { 0 } else { ((e.end as usize - e.iter as usize) / sz) as u32 };
    e.iter = e.iter.wrapping_add(celt.min(available) as usize * sz);
    if available < celt {
        S_FALSE
    } else {
        S_OK
    }
}

unsafe extern "system" fn enum_reset(this: *mut ComEnum) -> HRESULT {
    (*this).iter = (*this).begin;
    S_OK
}

unsafe extern "system" fn enum_clone(this: *mut ComEnum, ppEnum: *mut *mut c_void) -> HRESULT {
    if ppEnum.is_null() {
        return E_POINTER;
    }
    *ppEnum = null_mut();
    let e = &*this;
    let c = malloc(core::mem::size_of::<ComEnum>()) as *mut ComEnum;
    if c.is_null() {
        return E_OUTOFMEMORY;
    }
    // Init(m_begin, m_end, (m_dwFlags & BitOwn) ? this : m_spUnk): the clone shares the
    // buffer (AtlFlagNoCopy) and holds whoever keeps it alive.
    let keeper = if e.owns { this as *mut c_void } else { e.sp_unk };
    if !keeper.is_null() {
        com_add_ref(keeper);
    }
    c.write(ComEnum {
        vtbl: &ENUM_VTBL,
        refs: AtomicI32::new(0),
        kind: e.kind,
        owns: false,
        sp_unk: keeper,
        begin: e.begin,
        end: e.end,
        iter: e.iter,
    });
    module_lock();
    enum_query_interface(c, kind_iid(e.kind).as_ptr() as *const c_void, ppEnum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    /// A sink: IUnknown that answers every IID with itself and counts references.
    #[repr(C)]
    struct Sink {
        vtbl: *const SinkVtbl,
        refs: AtomicU32,
        refuse: bool,
    }
    unsafe extern "system" fn s_qi(t: *mut Sink, _r: *const c_void, p: *mut *mut c_void) -> HRESULT {
        if (*t).refuse {
            *p = null_mut();
            return E_NOINTERFACE;
        }
        *p = t as *mut c_void;
        s_add(t);
        S_OK
    }
    unsafe extern "system" fn s_add(t: *mut Sink) -> u32 {
        (*t).refs.fetch_add(1, Ordering::SeqCst) + 1
    }
    unsafe extern "system" fn s_rel(t: *mut Sink) -> u32 {
        (*t).refs.fetch_sub(1, Ordering::SeqCst) - 1
    }
    #[repr(C)]
    struct SinkVtbl {
        qi: unsafe extern "system" fn(*mut Sink, *const c_void, *mut *mut c_void) -> HRESULT,
        add: unsafe extern "system" fn(*mut Sink) -> u32,
        rel: unsafe extern "system" fn(*mut Sink) -> u32,
    }
    static SINK_VTBL: SinkVtbl = SinkVtbl { qi: s_qi, add: s_add, rel: s_rel };
    fn sink(refuse: bool) -> Box<Sink> {
        Box::new(Sink { vtbl: &SINK_VTBL, refs: AtomicU32::new(1), refuse })
    }

    /// A one-point object: the point's vtable is what cpp_app would render.
    #[repr(C)]
    struct Obj {
        cpc_vtbl: *const c_void,
        cp: IConnectionPointImpl,
        refs: AtomicU32,
    }
    static IID_SINK: [u8; 16] = [7; 16];
    fn obj_of_cp(cp: *mut c_void) -> *mut Obj {
        (cp as *mut u8).wrapping_sub(core::mem::offset_of!(Obj, cp)) as *mut Obj
    }
    unsafe extern "system" fn cp_qi(t: *mut c_void, r: *const c_void, p: *mut *mut c_void) -> HRESULT {
        cp_loc_query_interface(t as *mut IConnectionPointImpl, r, p)
    }
    unsafe extern "system" fn cp_add(t: *mut c_void) -> u32 {
        (*obj_of_cp(t)).refs.fetch_add(1, Ordering::SeqCst) + 1
    }
    unsafe extern "system" fn cp_rel(t: *mut c_void) -> u32 {
        (*obj_of_cp(t)).refs.fetch_sub(1, Ordering::SeqCst) - 1
    }
    unsafe extern "system" fn cp_iface(_t: *mut c_void, out: *mut c_void) -> HRESULT {
        cp_get_connection_interface(IID_SINK.as_ptr() as *const c_void, out)
    }
    #[repr(C)]
    struct CpVtbl {
        qi: unsafe extern "system" fn(*mut c_void, *const c_void, *mut *mut c_void) -> HRESULT,
        add: unsafe extern "system" fn(*mut c_void) -> u32,
        rel: unsafe extern "system" fn(*mut c_void) -> u32,
        iface: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
    }
    static CP_VTBL: CpVtbl = CpVtbl { qi: cp_qi, add: cp_add, rel: cp_rel, iface: cp_iface };
    fn obj() -> Box<Obj> {
        let mut o = Box::new(Obj {
            cpc_vtbl: core::ptr::null(),
            cp: IConnectionPointImpl::default(),
            refs: AtomicU32::new(1),
        });
        o.cp.__vtbl = &CP_VTBL as *const _ as *const c_void;
        o
    }

    #[test]
    fn unk_array_cookies_reuse_holes_and_grow() {
        unsafe {
            let mut a = CComDynamicUnkArray::new();
            let p = |n: usize| n as *mut c_void;
            let cookies: Vec<u32> = (1..=5).map(|n| a.Add(p(n))).collect();
            assert_eq!(cookies, vec![1, 2, 3, 4, 5]);
            assert_eq!(a.m_nSize, 8);
            assert_eq!(a.Remove(2), 1);
            assert_eq!(a.Remove(2), 0, "an empty slot is not removable twice");
            assert_eq!(a.Remove(0), 0);
            assert_eq!(a.Remove(99), 0);
            assert_eq!(a.Add(p(9)), 2, "the hole is reused");
            assert_eq!(a.GetUnknown(2), p(9));
            assert_eq!(a.GetUnknown(0), null_mut());
            let mut probe = p(4);
            assert_eq!(a.GetCookie(&mut probe), 4);
        }
    }

    #[test]
    fn advise_unadvise_and_destruction_balance_sink_references() {
        unsafe {
            let mut o = obj();
            let s = sink(false);
            let mut cookie = 0u32;
            let iid = IID_SINK.as_ptr() as *const c_void;
            let sp = &*s as *const Sink as *mut c_void;
            assert_eq!(cp_advise(&mut o.cp, iid, sp, &mut cookie), S_OK);
            assert_eq!(cookie, 1);
            assert_eq!(s.refs.load(Ordering::SeqCst), 2);
            assert_eq!(cp_unadvise(&mut o.cp, cookie), S_OK);
            assert_eq!(s.refs.load(Ordering::SeqCst), 1);
            assert_eq!(cp_unadvise(&mut o.cp, cookie), CONNECT_E_NOCONNECTION);
            let r = sink(true);
            let rp = &*r as *const Sink as *mut c_void;
            assert_eq!(cp_advise(&mut o.cp, iid, rp, &mut cookie), CONNECT_E_CANNOTCONNECT);
            assert_eq!(cookie, 0);
            assert_eq!(cp_advise(&mut o.cp, iid, null_mut(), &mut cookie), E_POINTER);
            cp_advise(&mut o.cp, iid, sp, &mut cookie);
            drop(o); // ~IConnectionPointImpl releases the live sink
            assert_eq!(s.refs.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn the_dispatch_advise_asks_the_sink_for_idispatch_not_the_points_iid() {
        unsafe {
            /// A sink that answers ONLY IDispatch, as a dispinterface sink does.
            unsafe extern "system" fn d_qi(t: *mut Sink, r: *const c_void, p: *mut *mut c_void) -> HRESULT {
                if iid_at(r) == IID_IDISPATCH {
                    *p = t as *mut c_void;
                    s_add(t);
                    S_OK
                } else {
                    *p = null_mut();
                    E_NOINTERFACE
                }
            }
            static DISP_VTBL: SinkVtbl = SinkVtbl { qi: d_qi, add: s_add, rel: s_rel };
            let s = Box::new(Sink { vtbl: &DISP_VTBL, refs: AtomicU32::new(1), refuse: false });
            let sp = &*s as *const Sink as *mut c_void;
            let mut o = obj();
            let mut cookie = 7u32;
            let iid = IID_SINK.as_ptr() as *const c_void;
            assert_eq!(cp_advise(&mut o.cp, iid, sp, &mut cookie), CONNECT_E_CANNOTCONNECT);
            assert_eq!(cookie, 0);
            assert_eq!(cp_advise_dispatch(&mut o.cp, sp, &mut cookie), S_OK);
            assert_eq!(cookie, 1);
            assert_eq!(s.refs.load(Ordering::SeqCst), 2);
            assert_eq!(cp_advise_dispatch(&mut o.cp, sp, null_mut()), E_POINTER);
            let r = sink(true);
            let rp = &*r as *const Sink as *mut c_void;
            assert_eq!(cp_advise_dispatch(&mut o.cp, rp, &mut cookie), CONNECT_E_CANNOTCONNECT);
            assert_eq!(cookie, 0, "zeroed before the refusal, as the C++ does");
            assert_eq!(cp_unadvise(&mut o.cp, 1), S_OK);
            assert_eq!(s.refs.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn container_finds_and_enumerates_points_with_balanced_references() {
        unsafe {
            let mut o = obj();
            let container = &mut *o as *mut Obj as *mut c_void; // container at offset 0
            let map = [core::mem::offset_of!(Obj, cp) as isize];
            let mut cp: *mut c_void = null_mut();
            let other = [9u8; 16];
            assert_eq!(
                cpc_find_connection_point(container, &map, other.as_ptr() as _, &mut cp),
                CONNECT_E_NOCONNECTION
            );
            assert_eq!(
                cpc_find_connection_point(container, &map, IID_SINK.as_ptr() as _, &mut cp),
                S_OK
            );
            assert_eq!(cp, &mut o.cp as *mut _ as *mut c_void);
            assert_eq!(o.refs.load(Ordering::SeqCst), 2);
            cp_rel(cp);

            let mut en: *mut c_void = null_mut();
            assert_eq!(cpc_enum_connection_points(container, &map, &mut en), S_OK);
            assert_eq!(o.refs.load(Ordering::SeqCst), 2, "the enumerator's buffer holds one");
            let v = *(en as *const *const EnumVtbl);
            let mut got: [*mut c_void; 2] = [null_mut(); 2];
            let mut n = 0u32;
            assert_eq!(((*v).next)(en as _, 2, got.as_mut_ptr() as _, &mut n), S_FALSE);
            assert_eq!(n, 1);
            assert_eq!(got[0], cp);
            assert_eq!(o.refs.load(Ordering::SeqCst), 3, "Next hands out a reference");
            cp_rel(got[0]);
            let mut clone: *mut c_void = null_mut();
            assert_eq!(((*v).clone)(en as _, &mut clone), S_OK);
            assert_eq!(((*v).release)(en as _), 1, "the clone keeps the owner alive");
            assert_eq!(o.refs.load(Ordering::SeqCst), 2);
            ((*v).reset)(clone as _);
            assert_eq!(((*v).skip)(clone as _, 1), S_OK);
            assert_eq!(((*v).skip)(clone as _, 1), S_FALSE);
            ((*v).release)(clone as _);
            assert_eq!(o.refs.load(Ordering::SeqCst), 1, "every reference came back");
        }
    }

    #[test]
    fn enum_connections_snapshots_live_sinks() {
        unsafe {
            let mut o = obj();
            let iid = IID_SINK.as_ptr() as *const c_void;
            let (a, b) = (sink(false), sink(false));
            let (mut ca, mut cb) = (0u32, 0u32);
            cp_advise(&mut o.cp, iid, &*a as *const Sink as _, &mut ca);
            cp_advise(&mut o.cp, iid, &*b as *const Sink as _, &mut cb);
            cp_unadvise(&mut o.cp, ca);
            let mut en: *mut c_void = null_mut();
            assert_eq!(cp_enum_connections(&mut o.cp, &mut en), S_OK);
            let v = *(en as *const *const EnumVtbl);
            let mut cd = [CONNECTDATA { pUnk: null_mut(), dwCookie: 0 }; 2];
            let mut n = 0u32;
            assert_eq!(((*v).next)(en as _, 2, cd.as_mut_ptr() as _, &mut n), S_FALSE);
            assert_eq!(n, 1);
            assert_eq!(cd[0].dwCookie, cb);
            assert_eq!(cd[0].pUnk, &*b as *const Sink as *mut c_void);
            com_release(cd[0].pUnk);
            ((*v).release)(en as _);
            assert_eq!(b.refs.load(Ordering::SeqCst), 2, "only the point's own reference");
            drop(o);
            assert_eq!(b.refs.load(Ordering::SeqCst), 1);
        }
    }
}
