use crate::itss::chm_lib::chm_close;
use crate::itss::chm_lib::chm_dup;
use crate::itss::chm_lib::chm_enumerate_dir;
use crate::itss::chm_lib::chm_openW;
use crate::itss::chm_lib::chm_resolve_object;
use crate::itss::chm_lib::chm_retrieve_object;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_BCE941D196C2: [u16; 2] = [0x002Fu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS  (preprocessor-only flag, no Rust declaration)
// WINE_DEFAULT_DEBUG_CHANNEL(itss);  (debug channel registration, no Rust declaration)

#[repr(C)]
pub struct _ITSS_IStorageImpl {
    pub IStorage_iface: IStorage,
    pub ref_: LONG,
    pub chmfile: *mut chmFile,
    pub dir: [WCHAR; 1],
}
pub type ITSS_IStorageImpl = _ITSS_IStorageImpl;

#[repr(C)]
pub struct enum_info {
    pub next: *mut enum_info,
    pub prev: *mut enum_info,
    pub ui: chmUnitInfo,
}

#[repr(C)]
pub struct _IEnumSTATSTG_Impl {
    pub IEnumSTATSTG_iface: IEnumSTATSTG,
    pub ref_: LONG,
    pub first: *mut enum_info,
    pub last: *mut enum_info,
    pub current: *mut enum_info,
}
pub type IEnumSTATSTG_Impl = _IEnumSTATSTG_Impl;

#[repr(C)]
pub struct _IStream_Impl {
    pub IStream_iface: IStream,
    pub ref_: LONG,
    pub stg: *mut ITSS_IStorageImpl,
    pub addr: ULONGLONG,
    pub ui: chmUnitInfo,
}
pub type IStream_Impl = _IStream_Impl;

// static HRESULT ITSS_create_chm_storage(...);  (forward prototype, no declaration emitted)
// static IStream_Impl* ITSS_create_stream(...); (forward prototype, no declaration emitted)
// static const IEnumSTATSTGVtbl IEnumSTATSTG_vtbl = {...};  (COM vtable, generated separately)
// static const IStorageVtbl ITSS_IStorageImpl_Vtbl = {...};  (COM vtable, generated separately)
// static const IStreamVtbl ITSS_IStream_vtbl = {...};        (COM vtable, generated separately)

unsafe extern "C" fn impl_from_IStorage(iface: *mut IStorage) -> *mut ITSS_IStorageImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ITSS_IStorageImpl, IStorage_iface)) as *mut ITSS_IStorageImpl;
}

unsafe extern "C" fn impl_from_IEnumSTATSTG(mut iface: *mut IEnumSTATSTG) -> *mut IEnumSTATSTG_Impl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IEnumSTATSTG_Impl, IEnumSTATSTG_iface))
        as *mut IEnumSTATSTG_Impl;
}

unsafe extern "C" fn impl_from_IStream(iface: *mut IStream) -> *mut IStream_Impl {
    return CONTAINING_RECORD!(iface, IStream_Impl, IStream_iface);
}
unsafe extern "system" fn ITSS_IEnumSTATSTG_QueryInterface(
    iface: *mut IEnumSTATSTG,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IEnumSTATSTG_Impl = impl_from_IEnumSTATSTG(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumSTATSTG))
    {
        IEnumSTATSTG_AddRef(iface);
        *ppvObject = core::ptr::addr_of_mut!((*This).IEnumSTATSTG_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "(%p)->(%s,%p),not found\n",
        This,
        debugstr_guid(riid),
        ppvObject
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn ITSS_IEnumSTATSTG_AddRef(iface: *mut IEnumSTATSTG) -> ULONG {
    let mut This: *mut IEnumSTATSTG_Impl = impl_from_IEnumSTATSTG(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ITSS_IEnumSTATSTG_Release(iface: *mut IEnumSTATSTG) -> ULONG {
    let mut This: *mut IEnumSTATSTG_Impl = impl_from_IEnumSTATSTG(iface);

    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;

    if ref_0 == 0 as ULONG {
        while !(*This).first.is_null() {
            let mut t: *mut enum_info = (*(*This).first).next;
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                (*This).first as PVOID,
            );
            (*This).first = t;
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            This as PVOID,
        );
        ITSS_UnlockModule();
    }

    return ref_0;
}

unsafe extern "system" fn ITSS_IEnumSTATSTG_Next(
    iface: *mut IEnumSTATSTG,
    celt: ULONG,
    rgelt: *mut STATSTG,
    pceltFetched: *mut ULONG,
) -> HRESULT {
    let mut This: *mut IEnumSTATSTG_Impl = impl_from_IEnumSTATSTG(iface);
    let mut len: DWORD = 0;
    let mut n: DWORD = 0;
    let mut cur: *mut enum_info = core::ptr::null_mut::<enum_info>();
    WINE_TRACE!("%p %lu %p %p\n", This, celt, rgelt, pceltFetched);

    cur = (*This).current;
    n = 0;
    while n < celt && !cur.is_null() {
        let mut str: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        memset(
            rgelt as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<STATSTG>() as size_t,
        );

        /* copy the name */
        str = core::ptr::addr_of_mut!((*cur).ui.path) as *mut WCHAR;
        if *str as core::ffi::c_int == '/' as i32 {
            str = str.offset(1);
        }
        len = (lstrlenW(str as LPCWSTR) + 1 as core::ffi::c_int)
            as DWORD;
        (*rgelt).pwcsName = CoTaskMemAlloc(
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPOLESTR;
        lstrcpyW((*rgelt).pwcsName as LPWSTR, str as LPCWSTR);

        /* determine the type */
        if *(*rgelt)
            .pwcsName
            .offset(len.wrapping_sub(2) as isize)
            as core::ffi::c_int
            == '/' as i32
        {
            *(*rgelt)
                .pwcsName
                .offset(len.wrapping_sub(2) as isize) =
                0 as OLECHAR;
            (*rgelt).type_ = STGTY_STORAGE as DWORD;
        } else {
            (*rgelt).type_ = STGTY_STREAM as DWORD;
        }

        /* copy the size */
        (*rgelt).cbSize.QuadPart = (*cur).ui.length as ULONGLONG;

        /* advance to the next item if it exists */
        n = n.wrapping_add(1);
        cur = (*cur).next;
    }

    (*This).current = cur;
    *pceltFetched = n as ULONG;

    if n < celt {
        return S_FALSE;
    }

    return S_OK;
}
unsafe extern "system" fn ITSS_IEnumSTATSTG_Skip(
        iface: *mut IEnumSTATSTG,
        celt: ULONG) -> HRESULT {
    let mut This: *mut IEnumSTATSTG_Impl = impl_from_IEnumSTATSTG(iface);
    let mut n: DWORD;
    let mut cur: *mut enum_info;

    cur = (*This).current;
    n = 0;
    while n < celt && !cur.is_null() {
        n = n.wrapping_add(1);
        cur = (*cur).next;
    }
    (*This).current = cur;

    if n < celt {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn ITSS_IEnumSTATSTG_Reset(iface: *mut IEnumSTATSTG) -> HRESULT {
    let mut This: *mut IEnumSTATSTG_Impl = impl_from_IEnumSTATSTG(iface);

    (*This).current = (*This).first;

    return S_OK;
}
unsafe extern "system" fn ITSS_IEnumSTATSTG_Clone(
    iface: *mut IEnumSTATSTG,
    ppenum: *mut *mut IEnumSTATSTG,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn ITSS_create_enum() -> *mut IEnumSTATSTG_Impl {
    let mut stgenum: *mut IEnumSTATSTG_Impl = core::ptr::null_mut::<IEnumSTATSTG_Impl>();
    stgenum = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<IEnumSTATSTG_Impl>() as SIZE_T,
    ) as *mut IEnumSTATSTG_Impl;
    (*stgenum).IEnumSTATSTG_iface.lpVtbl = core::ptr::addr_of!(IEnumSTATSTG_vtbl);
    (*stgenum).ref_ = 1 as LONG;
    (*stgenum).first = core::ptr::null_mut::<enum_info>();
    (*stgenum).last = core::ptr::null_mut::<enum_info>();
    (*stgenum).current = core::ptr::null_mut::<enum_info>();

    ITSS_LockModule();

    return stgenum;
}
unsafe extern "system" fn ITSS_IStorageImpl_QueryInterface(
    iface: *mut IStorage,
    riid: *const IID,
    ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut ITSS_IStorageImpl = impl_from_IStorage(iface);

    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IStorage)
    {
        IStorage_AddRef(iface);
        *ppvObject = &raw mut (*This).IStorage_iface as *mut ::core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "(%p)->(%s,%p),not found\n",
        This,
        debugstr_guid(riid),
        ppvObject
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn ITSS_IStorageImpl_AddRef(iface: *mut IStorage) -> ULONG {
    let mut This: *mut ITSS_IStorageImpl = impl_from_IStorage(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ITSS_IStorageImpl_Release(mut iface: *mut IStorage) -> ULONG {
    let mut This: *mut ITSS_IStorageImpl = impl_from_IStorage(iface);

    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        chm_close((*This).chmfile);
        HeapFree(GetProcessHeap(), 0, This as PVOID);
        ITSS_UnlockModule();
    }

    return ref_0;
}
unsafe extern "system" fn ITSS_IStorageImpl_CreateStream(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
    grfMode: DWORD,
    reserved1: DWORD,
    reserved2: DWORD,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "system" fn ITSS_IStorageImpl_OpenStream(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
    reserved1: *mut core::ffi::c_void,
    grfMode: DWORD,
    reserved2: DWORD,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    let mut This: *mut ITSS_IStorageImpl = impl_from_IStorage(iface);
    let mut stm: *mut IStream_Impl = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut ui: chmUnitInfo = core::mem::zeroed();
    let mut r: core::ffi::c_int = 0;
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();

    len = (lstrlenW(core::ptr::addr_of_mut!((*This).dir) as *mut WCHAR as LPCWSTR)
        + lstrlenW(pwcsName as LPCWSTR)
        + 1) as DWORD;
    path = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    lstrcpyW(
        path as LPWSTR,
        core::ptr::addr_of_mut!((*This).dir) as *mut WCHAR as LPCWSTR,
    );

    if *pwcsName.offset(0 as isize) as core::ffi::c_int == '/' as i32
        || *pwcsName.offset(0 as isize) as core::ffi::c_int == '\\' as i32
    {
        p = path.offset(
            (lstrlenW(path as LPCWSTR) - 1 as core::ffi::c_int)
                as isize,
        );
        while path <= p && *p as core::ffi::c_int == '/' as i32 {
            let fresh = p;
            p = p.offset(-1);
            *fresh = 0 as WCHAR;
        }
    }
    lstrcatW(path as LPWSTR, pwcsName as LPCWSTR);

    p = path;
    while *p != 0 {
        if *p as core::ffi::c_int == '\\' as i32 {
            *p = '/' as i32 as WCHAR;
        }
        p = p.offset(1);
    }
    p = p.offset(-1);
    if *p as core::ffi::c_int == '/' as i32 {
        *p = 0 as WCHAR;
    }

    r = chm_resolve_object((*This).chmfile, path, core::ptr::addr_of_mut!(ui));
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        path as PVOID,
    );

    if r != CHM_RESOLVE_SUCCESS as core::ffi::c_int {
        WARN!("Could not resolve object\n");
        return STG_E_FILENOTFOUND;
    }

    stm = ITSS_create_stream(This, core::ptr::addr_of_mut!(ui));
    if stm.is_null() {
        return E_FAIL;
    }

    *ppstm = core::ptr::addr_of_mut!((*stm).IStream_iface);

    return S_OK;
}
unsafe extern "system" fn ITSS_IStorageImpl_CreateStorage(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
    grfMode: DWORD,
    dwStgFmt: DWORD,
    reserved2: DWORD,
    ppstg: *mut *mut IStorage,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "system" fn ITSS_IStorageImpl_OpenStorage(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
    pstgPriority: *mut IStorage,
    grfMode: DWORD,
    snbExclude: SNB,
    reserved: DWORD,
    ppstg: *mut *mut IStorage,
) -> HRESULT {
    let mut This: *mut ITSS_IStorageImpl = impl_from_IStorage(iface);
    let mut chmfile: *mut chmFile = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    WINE_TRACE!("%p %s %p %lu %p %lu %p\n", This, debugstr_w(pwcsName as *const WCHAR), pstgPriority, grfMode, snbExclude, reserved, ppstg);

    chmfile = chm_dup((*This).chmfile);
    if chmfile.is_null() {
        return E_FAIL;
    }

    len = (lstrlenW(core::ptr::addr_of_mut!((*This).dir) as *mut WCHAR as LPCWSTR)
        + lstrlenW(pwcsName as LPCWSTR)
        + 2) as DWORD;
    path = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    lstrcpyW(
        path as LPWSTR,
        core::ptr::addr_of_mut!((*This).dir) as *mut WCHAR as LPCWSTR,
    );

    if *pwcsName.offset(0 as isize) as ::core::ffi::c_int == '/' as i32
        || *pwcsName.offset(0 as isize) as ::core::ffi::c_int == '\\' as i32
    {
        p = path.offset(
            (lstrlenW(path as LPCWSTR) - 1) as isize,
        ) as *mut WCHAR;
        while path <= p && *p as ::core::ffi::c_int == '/' as i32 {
            let fresh15 = p;
            p = p.offset(-1);
            *fresh15 = 0 as WCHAR;
        }
    }
    lstrcatW(path as LPWSTR, pwcsName as LPCWSTR);

    p = path;
    while *p != 0 {
        if *p as ::core::ffi::c_int == '\\' as i32 {
            *p = '/' as i32 as WCHAR;
        }
        p = p.offset(1);
    }

    /* add a terminating slash if one does not already exist */
    if *p.offset(-(1 as isize)) as ::core::ffi::c_int != '/' as i32 {
        let fresh16 = p;
        p = p.offset(1);
        *fresh16 = '/' as i32 as WCHAR;
        *p = 0 as WCHAR;
    }

    WINE_TRACE!("Resolving %s\n", debugstr_w(path));

    return ITSS_create_chm_storage(chmfile, path, ppstg);
}
unsafe extern "system" fn ITSS_IStorageImpl_CopyTo(
    iface: *mut IStorage,
    ciidExclude: DWORD,
    rgiidExclude: *const IID,
    snbExclude: SNB,
    pstgDest: *mut IStorage,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_MoveElementTo(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
    pstgDest: *mut IStorage,
    pwcsNewName: LPCOLESTR,
    grfFlags: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_Commit(
    iface: *mut IStorage,
    grfCommitFlags: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_Revert(iface: *mut IStorage) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn ITSS_chm_enumerator(
    h: *mut chmFile,
    ui: *mut chmUnitInfo,
    context: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut info: *mut enum_info;
    let stgenum: *mut IEnumSTATSTG_Impl = context as *mut IEnumSTATSTG_Impl;

    info = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        ::core::mem::size_of::<enum_info>() as SIZE_T,
    ) as *mut enum_info;
    (*info).ui = *ui;

    (*info).next = ::core::ptr::null_mut::<enum_info>();
    (*info).prev = (*stgenum).last;
    if !(*stgenum).last.is_null() {
        (*(*stgenum).last).next = info;
    } else {
        (*stgenum).first = info;
    }
    (*stgenum).last = info;

    return CHM_ENUMERATOR_CONTINUE as ::core::ffi::c_int;
}
unsafe extern "system" fn ITSS_IStorageImpl_EnumElements(
    iface: *mut IStorage,
    reserved1: DWORD,
    reserved2: *mut core::ffi::c_void,
    reserved3: DWORD,
    ppenum: *mut *mut IEnumSTATSTG,
) -> HRESULT {
    let This: *mut ITSS_IStorageImpl = impl_from_IStorage(iface);
    let mut stgenum: *mut IEnumSTATSTG_Impl = core::ptr::null_mut();

    TRACE!("%p %ld %p %ld %p\n", This, reserved1, reserved2, reserved3, ppenum);

    stgenum = ITSS_create_enum();
    if stgenum.is_null() {
        return E_FAIL;
    }

    chm_enumerate_dir(
        (*This).chmfile,
        core::ptr::addr_of_mut!((*This).dir) as *mut WCHAR,
        (CHM_ENUMERATE_ALL as i32),
        Some(
            ITSS_chm_enumerator
                as unsafe extern "C" fn(
                    *mut chmFile,
                    *mut chmUnitInfo,
                    *mut core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
        stgenum as *mut core::ffi::c_void,
    );

    (*stgenum).current = (*stgenum).first;

    *ppenum = core::ptr::addr_of_mut!((*stgenum).IEnumSTATSTG_iface);

    return S_OK;
}
unsafe extern "system" fn ITSS_IStorageImpl_DestroyElement(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_RenameElement(
    iface: *mut IStorage,
    pwcsOldName: LPCOLESTR,
    pwcsNewName: LPCOLESTR,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_SetElementTimes(
    iface: *mut IStorage,
    pwcsName: LPCOLESTR,
    pctime: *const FILETIME,
    patime: *const FILETIME,
    pmtime: *const FILETIME,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_SetClass(
    iface: *mut IStorage,
    clsid: REFCLSID,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_SetStateBits(
    iface: *mut IStorage,
    grfStateBits: DWORD,
    grfMask: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStorageImpl_Stat(
    iface: *mut IStorage,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn ITSS_create_chm_storage(
    chmfile: *mut chmFile,
    dir: *const WCHAR,
    ppstgOpen: *mut *mut IStorage,
) -> HRESULT {
    let mut stg: *mut ITSS_IStorageImpl = core::ptr::null_mut();

    stg = HeapAlloc(
        GetProcessHeap(),
        (0) as DWORD,
        (core::mem::offset_of!(ITSS_IStorageImpl, dir)
            + ((lstrlenW(dir as LPCWSTR) + ((1) as usize) as i32)
                * (core::mem::size_of::<WCHAR>()) as i32) as usize) as SIZE_T,
    ) as *mut ITSS_IStorageImpl;
    (*stg).IStorage_iface.lpVtbl = core::ptr::addr_of!(ITSS_IStorageImpl_Vtbl);
    (*stg).ref_ = (1) as LONG;
    (*stg).chmfile = chmfile;
    lstrcpyW(core::ptr::addr_of_mut!((*stg).dir) as LPWSTR, dir as LPCWSTR);

    *ppstgOpen = core::ptr::addr_of_mut!((*stg).IStorage_iface);

    ITSS_LockModule();
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ITSS_StgOpenStorage(
    pwcsName: *const WCHAR,
    pstgPriority: *mut IStorage,
    grfMode: DWORD,
    snbExclude: SNB,
    reserved: DWORD,
    ppstgOpen: *mut *mut IStorage,
) -> HRESULT {
    let mut chmfile: *mut chmFile = core::ptr::null_mut();

    chmfile = chm_openW(pwcsName);
    if chmfile.is_null() {
        return E_FAIL;
    }

    return ITSS_create_chm_storage(chmfile, RUSTCONV_WSTR_BCE941D196C2.as_ptr(), ppstgOpen);
}

unsafe extern "system" fn ITSS_IStream_QueryInterface(
    iface: *mut IStream,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IStream_Impl = impl_from_IStream(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISequentialStream))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IStream))
    {
        IStream_AddRef(iface);
        *ppvObject = core::ptr::addr_of_mut!((*This).IStream_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "(%p)->(%s,%p),not found\n",
        This,
        debugstr_guid(riid),
        ppvObject
    );
    return E_NOINTERFACE;
}

unsafe extern "system" fn ITSS_IStream_AddRef(iface: *mut IStream) -> ULONG {
    let mut This: *mut IStream_Impl = impl_from_IStream(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ITSS_IStream_Release(iface: *mut IStream) -> ULONG {
    let mut This: *mut IStream_Impl = impl_from_IStream(iface);

    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        IStorage_Release(core::ptr::addr_of_mut!((*(*This).stg).IStorage_iface));
        HeapFree(GetProcessHeap(), 0, This as PVOID);
        ITSS_UnlockModule();
    }

    return ref_0;
}

unsafe extern "system" fn ITSS_IStream_Read(
    iface: *mut IStream,
    pv: *mut core::ffi::c_void,
    cb: ULONG,
    pcbRead: *mut ULONG,
) -> HRESULT {
    let This: *mut IStream_Impl = impl_from_IStream(iface);
    let mut count: ULONG;

    count = chm_retrieve_object(
        (*(*This).stg).chmfile,
        core::ptr::addr_of_mut!((*This).ui),
        pv as *mut u8,
        (*This).addr as u64,
        cb as i64,
    ) as ULONG;
    (*This).addr = (*This).addr.wrapping_add(count as u64);
    if !pcbRead.is_null() {
        *pcbRead = count;
    }

    return if count != 0 { S_OK } else { S_FALSE };
}
unsafe extern "system" fn ITSS_IStream_Write(
    iface: *mut IStream,
    pv: *const core::ffi::c_void,
    cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStream_Seek(
    iface: *mut IStream,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut This: *mut IStream_Impl = impl_from_IStream(iface);
    let mut newpos: LONGLONG = 0;

    if (*__wine_dbch___default).flags as i32
        & (1i32 << __WINE_DBCL_TRACE as i32)
        != 0
    {
        TRACE!(
            "%p %s %lu %p\n",
            This,
            wine_dbgstr_longlong(dlibMove.QuadPart as ULONGLONG),
            dwOrigin,
            plibNewPosition
        );
    }

    newpos = (*This).addr as LONGLONG;
    match dwOrigin {
        STREAM_SEEK_CUR => {
            newpos = (*This).addr.wrapping_add(dlibMove.QuadPart as ULONGLONG) as LONGLONG;
        }
        STREAM_SEEK_SET => {
            newpos = dlibMove.QuadPart;
        }
        STREAM_SEEK_END => {
            newpos = (*This)
                .ui
                .length
                .wrapping_add(dlibMove.QuadPart as LONGUINT64) as LONGLONG;
        }
        _ => {}
    }

    if newpos < 0 || newpos as LONGUINT64 > (*This).ui.length {
        return STG_E_INVALIDPOINTER;
    }

    (*This).addr = newpos as ULONGLONG;
    if !plibNewPosition.is_null() {
        (*plibNewPosition).QuadPart = (*This).addr;
    }

    return S_OK;
}
unsafe extern "system" fn ITSS_IStream_SetSize(
    iface: *mut IStream,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStream_CopyTo(
    iface: *mut IStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStream_Commit(
    iface: *mut IStream,
    grfCommitFlags: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStream_Revert(iface: *mut IStream) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStream_LockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}
unsafe extern "system" fn ITSS_IStream_UnlockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "system" fn ITSS_IStream_Stat(
    iface: *mut IStream,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    let mut This: *mut IStream_Impl = impl_from_IStream(iface);

    memset(
        pstatstg as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<STATSTG>(),
    );
    if (grfStatFlag & (STATFLAG_NONAME as DWORD)) == 0
    {
    }
    (*pstatstg).type_ = STGTY_STREAM as DWORD;
    (*pstatstg).cbSize.QuadPart = (*This).ui.length as ULONGLONG;
    (*pstatstg).grfMode = STGM_READ as DWORD;
    (*pstatstg).clsid = CLSID_ITStorage;

    return S_OK;
}
unsafe extern "system" fn ITSS_IStream_Clone(
    iface: *mut IStream,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    // FIXME("\n");
    E_NOTIMPL
}

unsafe extern "C" fn ITSS_create_stream(
    stg: *mut ITSS_IStorageImpl,
    ui: *mut chmUnitInfo,
) -> *mut IStream_Impl {
    let mut stm: *mut IStream_Impl = core::ptr::null_mut::<IStream_Impl>();
    stm = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<IStream_Impl>() as SIZE_T,
    ) as *mut IStream_Impl;
    (*stm).IStream_iface.lpVtbl = &raw const ITSS_IStream_vtbl;
    (*stm).ref_ = 1 as LONG;
    (*stm).addr = 0 as ULONGLONG;
    (*stm).ui = *ui;
    (*stm).stg = stg;
    IStorage_AddRef(core::ptr::addr_of_mut!((*stg).IStorage_iface));

    ITSS_LockModule();

    WINE_TRACE!(" -> %p\n", stm);

    return stm;
}

// COM vtable tables — generated from storage.c by vtbl_gen.py
/// storage.c:243 `static const IEnumSTATSTGVtbl IEnumSTATSTG_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static IEnumSTATSTG_vtbl: IEnumSTATSTGVtbl = IEnumSTATSTGVtbl {
    QueryInterface: Some(ITSS_IEnumSTATSTG_QueryInterface),
    AddRef: Some(ITSS_IEnumSTATSTG_AddRef),
    Release: Some(ITSS_IEnumSTATSTG_Release),
    Next: Some(ITSS_IEnumSTATSTG_Next),
    Skip: Some(ITSS_IEnumSTATSTG_Skip),
    Reset: Some(ITSS_IEnumSTATSTG_Reset),
    Clone: Some(ITSS_IEnumSTATSTG_Clone),
};

/// storage.c:591 `static const IStorageVtbl ITSS_IStorageImpl_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ITSS_IStorageImpl_Vtbl: IStorageVtbl = IStorageVtbl {
    QueryInterface: Some(ITSS_IStorageImpl_QueryInterface),
    AddRef: Some(ITSS_IStorageImpl_AddRef),
    Release: Some(ITSS_IStorageImpl_Release),
    CreateStream: Some(ITSS_IStorageImpl_CreateStream),
    OpenStream: Some(ITSS_IStorageImpl_OpenStream),
    CreateStorage: Some(ITSS_IStorageImpl_CreateStorage),
    OpenStorage: Some(ITSS_IStorageImpl_OpenStorage),
    CopyTo: Some(ITSS_IStorageImpl_CopyTo),
    MoveElementTo: Some(ITSS_IStorageImpl_MoveElementTo),
    Commit: Some(ITSS_IStorageImpl_Commit),
    Revert: Some(ITSS_IStorageImpl_Revert),
    EnumElements: Some(ITSS_IStorageImpl_EnumElements),
    DestroyElement: Some(ITSS_IStorageImpl_DestroyElement),
    RenameElement: Some(ITSS_IStorageImpl_RenameElement),
    SetElementTimes: Some(ITSS_IStorageImpl_SetElementTimes),
    SetClass: Some(ITSS_IStorageImpl_SetClass),
    SetStateBits: Some(ITSS_IStorageImpl_SetStateBits),
    Stat: Some(ITSS_IStorageImpl_Stat),
};

/// storage.c:848 `static const IStreamVtbl ITSS_IStream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ITSS_IStream_vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(ITSS_IStream_QueryInterface),
    AddRef: Some(ITSS_IStream_AddRef),
    Release: Some(ITSS_IStream_Release),
    Read: Some(ITSS_IStream_Read),
    Write: Some(ITSS_IStream_Write),
    Seek: Some(ITSS_IStream_Seek),
    SetSize: Some(ITSS_IStream_SetSize),
    CopyTo: Some(ITSS_IStream_CopyTo),
    Commit: Some(ITSS_IStream_Commit),
    Revert: Some(ITSS_IStream_Revert),
    LockRegion: Some(ITSS_IStream_LockRegion),
    UnlockRegion: Some(ITSS_IStream_UnlockRegion),
    Stat: Some(ITSS_IStream_Stat),
    Clone: Some(ITSS_IStream_Clone),
};
