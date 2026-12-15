use crate::vbscript::vbscript_main::heap_pool_clear;
use crate::vbscript::vbscript_main::heap_pool_free;
use crate::vbscript::vbscript_main::heap_pool_init;
use crate::vbscript::vbscript_main::heap_pool_mark;
use crate::vbscript::regexp::regexp_destroy;
use crate::vbscript::regexp::regexp_execute;
use crate::vbscript::regexp::regexp_new;
use crate::vbscript::regexp::regexp_set_flags;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IRegExp: GUID = _GUID {
    Data1: 0x3f4daca0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IRegExp2: GUID = _GUID {
    Data1: 0x3f4dacb0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IMatch: GUID = _GUID {
    Data1: 0x3f4daca1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IMatch2: GUID = _GUID {
    Data1: 0x3f4dacb1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IMatchCollection: GUID = _GUID {
    Data1: 0x3f4daca2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IMatchCollection2: GUID = _GUID {
    Data1: 0x3f4dacb2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ISubMatches: GUID = _GUID {
    Data1: 0x3f4dacb3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x160d as ::core::ffi::c_ushort,
    Data3: 0x11d2 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut tid_ids: [*const IID; 4] =
    [
        &raw const IID_IRegExp2,
        &raw const IID_IMatch2,
        &raw const IID_IMatchCollection2,
        &raw const IID_ISubMatches,
    ];

static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut typeinfos: [*mut ITypeInfo; 4] = [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 4];

// WINE_DEFAULT_DEBUG_CHANNEL(vbscript): debug-channel macro, no Rust declaration emitted.

pub const RegExp2_tid: i32 = 0;
pub const Match2_tid: i32 = 1;
pub const MatchCollection2_tid: i32 = 2;
pub const SubMatches_tid: i32 = 3;
pub const REGEXP_LAST_tid: i32 = 4;
pub type regexp_tid_t = i32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SubMatches {
    pub ISubMatches_iface: ISubMatches,

    pub ref_: LONG,

    pub match_: *mut WCHAR,
    pub result: *mut match_state_t,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Match2 {
    pub IMatch2_iface: IMatch2,
    pub IMatch_iface: IMatch,

    pub ref_: LONG,

    pub index: DWORD,
    pub sub_matches: *mut SubMatches,
}
pub type PMatch2 = *mut Match2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MatchCollectionEnum {
    pub IEnumVARIANT_iface: IEnumVARIANT,

    pub ref_: LONG,

    pub mc: *mut IMatchCollection2,
    pub pos: LONG,
    pub count: LONG,
}
pub type PMatchCollectionEnum = *mut MatchCollectionEnum;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MatchCollection2 {
    pub IMatchCollection2_iface: IMatchCollection2,
    pub IMatchCollection_iface: IMatchCollection,

    pub ref_: LONG,

    pub matches: *mut *mut IMatch2,
    pub count: DWORD,
    pub size: DWORD,
}
pub type PMatchCollection2 = *mut MatchCollection2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct RegExp2 {
    pub IRegExp2_iface: IRegExp2,
    pub IRegExp_iface: IRegExp,

    pub ref_: LONG,

    pub pattern: *mut WCHAR,
    pub regexp: *mut regexp_t,
    pub pool: heap_pool_t,
    pub flags: WORD,
}
pub type PRegExp2 = *mut RegExp2;

#[allow(unused_variables, non_snake_case)]

unsafe extern "C" fn init_regexp_typeinfo(tid: regexp_tid_t) -> HRESULT {
    let mut hres: HRESULT;

    if typelib.is_null() {
        static mut vbscript_dll3W: [u16; 15] = [
    0x0076u16, 0x0062, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x002E, 0x0064,
    0x006C, 0x006C, 0x005C, 0x0033, 0x0000,
];
        let mut tl: *mut ITypeLib = core::ptr::null_mut::<ITypeLib>();

        hres = LoadTypeLib((&raw const vbscript_dll3W) as *const OLECHAR, &raw mut tl);
        if hres < 0 {
            ERR!("LoadRegTypeLib failed: %08x\n", hres);
            return hres;
        }

        if !InterlockedCompareExchangePointer(
            &raw mut typelib as *mut *mut core::ffi::c_void,
            tl as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeLib_Release(tl);
        }
    }

    if typeinfos[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();

        hres = ITypeLib_GetTypeInfoOfGuid(typelib, tid_ids[tid as usize], &raw mut ti);
        if hres < 0 {
            ERR!(
                "GetTypeInfoOfGuid(%s) failed: %08x\n",
                debugstr_guid(tid_ids[tid as usize]),
                hres
            );
            return hres;
        }

        if !InterlockedCompareExchangePointer(
            (&raw mut typeinfos as *mut *mut ITypeInfo).offset(tid as isize)
                as *mut *mut core::ffi::c_void,
            ti as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(ti);
        }
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_ISubMatches(iface: *mut ISubMatches) -> *mut SubMatches {
    return CONTAINING_RECORD!(iface, SubMatches, ISubMatches_iface);
}

unsafe extern "system" fn SubMatches_QueryInterface(
    iface: *mut ISubMatches,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ISubMatches_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ISubMatches_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ISubMatches)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ISubMatches_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatchEx)) != false {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn SubMatches_AddRef(iface: *mut ISubMatches) -> ULONG {
    let This: *mut SubMatches = impl_from_ISubMatches(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            (__dbch as *mut core::ffi::c_void).cast(),
            b"dll/win32/vbscript/vbregexp.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"SubMatches_AddRef\0" as *const u8 as *const core::ffi::c_char,
            173 as core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_,
        );
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn SubMatches_Release(iface: *mut ISubMatches) -> ULONG {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_0 == 0 {
        heap_free((*This).match_ as *mut core::ffi::c_void);
        heap_free((*This).result as *mut core::ffi::c_void);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn SubMatches_GetTypeInfoCount(iface: *mut ISubMatches, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn SubMatches_GetTypeInfo(iface: *mut ISubMatches, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut SubMatches = impl_from_ISubMatches(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn SubMatches_GetIDsOfNames(iface: *mut ISubMatches, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);

    return ITypeInfo_GetIDsOfNames(typeinfos[SubMatches_tid as usize], rgszNames, cNames, rgDispId);
}

unsafe extern "system" fn SubMatches_Invoke(iface: *mut ISubMatches, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);
    WINE_TRACE!("(%p)->(%d %s %d %d %p %p %p %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    return ITypeInfo_Invoke(
        typeinfos[SubMatches_tid as usize],
        iface as PVOID,
        dispIdMember as MEMBERID,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn SubMatches_get_Item(
    mut iface: *mut ISubMatches,
    mut index: LONG,
    mut pSubMatch: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);
    WINE_TRACE!("(%p)->(%d %p)\n", This, index, pSubMatch);

    if pSubMatch.is_null() {
        return E_POINTER;
    }

    if (*This).result.is_null()
        || index < 0
        || index as DWORD >= (*(*This).result).paren_count
    {
        return E_INVALIDARG;
    }

    if (*(&raw mut (*(*This).result).parens as *mut RECapture).offset(index as isize)).index
        == -(1) as ptrdiff_t
    {
        V_VT!(pSubMatch) = VT_EMPTY as VARTYPE;
    } else {
        V_VT!(pSubMatch) = VT_BSTR as VARTYPE;
        V_BSTR!(pSubMatch) = SysAllocStringLen(
            (*This).match_.offset(
                (*(&raw mut (*(*This).result).parens as *mut RECapture).offset(index as isize))
                    .index as isize,
            ),
            (*(&raw mut (*(*This).result).parens as *mut RECapture).offset(index as isize)).length
                as UINT,
        );

        if V_BSTR!(pSubMatch).is_null() {
            return E_OUTOFMEMORY;
        }
    }

    return S_OK;
}

unsafe extern "system" fn SubMatches_get_Count(iface: *mut ISubMatches, pCount: *mut LONG) -> HRESULT {
    let This: *mut SubMatches = impl_from_ISubMatches(iface);

    // TRACE("(%p)->(%p)\n", This, pCount);

    if pCount.is_null() {
        return E_POINTER;
    }

    let result_count: LONG = if (*This).result.is_null() { 0 } else { (*(*This).result).paren_count as LONG };
    unsafe { pCount.write(result_count) };
    return S_OK;
}

unsafe extern "system" fn SubMatches_get__NewEnum(iface: *mut ISubMatches, ppEnum: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut SubMatches = impl_from_ISubMatches(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, ppEnum);
    return E_NOTIMPL;
}

unsafe extern "C" fn create_sub_matches(
    mut pos: DWORD,
    mut result: *mut match_state_t,
    mut sub_matches: *mut *mut SubMatches,
) -> HRESULT {
    let mut ret: *mut SubMatches = ::core::ptr::null_mut::<SubMatches>();
    let mut i: DWORD = 0;
    let mut hres: HRESULT = 0;
    hres = init_regexp_typeinfo(SubMatches_tid);
    if hres < 0 {
        return hres;
    }
    ret = heap_alloc_zero((::core::mem::size_of::<SubMatches>() as SIZE_T) as _) as *mut SubMatches;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).ISubMatches_iface.lpVtbl = &raw const SubMatchesVtbl;
    (*ret).result = result;
    if !result.is_null() {
        (*ret).match_ = heap_alloc(
            (((*result).match_len.wrapping_add(1) as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as *mut WCHAR;
        if (*ret).match_.is_null() {
            heap_free(ret as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*ret).match_ as *mut ::core::ffi::c_void,
            (*result).cp.offset(-((*result).match_len as isize)) as *const ::core::ffi::c_void,
            ((*result).match_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        *(*ret).match_.offset((*result).match_len as isize) = 0 as WCHAR;
        (*result).cp = ::core::ptr::null::<WCHAR>();
        i = 0;
        while i < (*result).paren_count {
            if (*(&raw mut (*result).parens as *mut RECapture).offset(i as isize)).index
                != -(1) as ptrdiff_t
            {
                (*(&raw mut (*result).parens as *mut RECapture).offset(i as isize)).index -=
                    pos as ptrdiff_t;
            }
            i = i.wrapping_add(1);
        }
    } else {
        (*ret).match_ = ::core::ptr::null_mut::<WCHAR>();
    }
    (*ret).ref_ = 1 as LONG;
    *sub_matches = ret;
    return hres;
}

unsafe extern "C" fn impl_from_IMatch2(mut iface: *mut IMatch2) -> *mut Match2 {
    return (iface as *mut u8).sub(core::mem::offset_of!(Match2, IMatch2_iface)) as *mut Match2;
}

unsafe extern "system" fn Match2_QueryInterface(
    iface: *mut IMatch2,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch2(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatch2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false {
        TRACE!("(%p)->(IID_IDispatch %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatch2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMatch2)) != false {
        TRACE!("(%p)->(IID_IMatch2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatch2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IMatch)) != false {
        TRACE!("(%p)->(IID_IMatch %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatch_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatchEx)) != false {
        TRACE!("(%p)->(IID_IDispatchEx %p)\n", This, ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else {
        FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn Match2_AddRef(iface: *mut IMatch2) -> ULONG {
    let This: *mut Match2 = impl_from_IMatch2(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);

    return ref_0 as ULONG;
}

unsafe extern "system" fn Match2_Release(iface: *mut IMatch2) -> ULONG {
    let This: *mut Match2 = impl_from_IMatch2(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        ISubMatches_Release(core::ptr::addr_of_mut!((*(*This).sub_matches).ISubMatches_iface));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn Match2_GetTypeInfoCount(iface: *mut IMatch2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch2(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn Match2_GetTypeInfo(
    iface: *mut IMatch2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn Match2_GetIDsOfNames(
    iface: *mut IMatch2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch2(iface);
    WINE_TRACE!("(%p)->(%s %p %u %u %p)\n", This, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    return ITypeInfo_GetIDsOfNames(
        typeinfos[Match2_tid as usize],
        rgszNames,
        cNames,
        rgDispId as *mut MEMBERID,
    );
}

unsafe extern "system" fn Match2_Invoke(iface: *mut IMatch2, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch2(iface);
    WINE_TRACE!("(%p)->(%d %s %d %d %p %p %p %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as ::core::ffi::c_int, pDispParams, pVarResult, pExcepInfo, puArgErr);
    return ITypeInfo_Invoke(
        typeinfos[Match2_tid as usize],
        iface as PVOID,
        dispIdMember as MEMBERID,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn Match2_get_Value(iface: *mut IMatch2, pValue: *mut BSTR) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch2(iface);

    if pValue.is_null() {
        return E_POINTER;
    }
    if (*(*This).sub_matches).match_.is_null() {
        *pValue = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    *pValue = SysAllocString((*(*This).sub_matches).match_);
    return if !(*pValue).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn Match2_get_FirstIndex(iface: *mut IMatch2, pFirstIndex: *mut LONG) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch2(iface);

    if pFirstIndex.is_null() {
        return E_POINTER;
    }

    *pFirstIndex = (*This).index as LONG;
    return S_OK;
}

unsafe extern "system" fn Match2_get_Length(iface: *mut IMatch2, pLength: *mut LONG) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch2(iface);

    if pLength.is_null() {
        return E_POINTER;
    }

    let match_length: LONG = if !(*(*This).sub_matches).result.is_null() {
        (*(*(*This).sub_matches).result).match_len as LONG
    } else {
        0
    };
    unsafe { pLength.write(match_length) };
    return S_OK;
}

unsafe extern "system" fn Match2_get_SubMatches(iface: *mut IMatch2, ppSubMatches: *mut *mut IDispatch) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch2(iface);

    if ppSubMatches.is_null() {
        return E_POINTER;
    }

    *ppSubMatches = core::ptr::addr_of_mut!((*(*This).sub_matches).ISubMatches_iface) as *mut IDispatch;
    ISubMatches_AddRef(core::ptr::addr_of_mut!((*(*This).sub_matches).ISubMatches_iface));
    return S_OK;
}

unsafe extern "C" fn impl_from_IMatch(iface: *mut IMatch) -> *mut Match2 {
    return CONTAINING_RECORD!(iface, Match2, IMatch_iface);
}

unsafe extern "system" fn Match_QueryInterface(iface: *mut IMatch, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_QueryInterface(core::ptr::addr_of_mut!((*This).IMatch2_iface), riid, ppv);
}

unsafe extern "system" fn Match_AddRef(iface: *mut IMatch) -> ULONG {
    let This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_AddRef(core::ptr::addr_of_mut!((*This).IMatch2_iface));
}

unsafe extern "system" fn Match_Release(iface: *mut IMatch) -> ULONG {
    let This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_Release(core::ptr::addr_of_mut!((*This).IMatch2_iface));
}

unsafe extern "system" fn Match_GetTypeInfoCount(iface: *mut IMatch, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IMatch2_iface), pctinfo);
}

unsafe extern "system" fn Match_GetTypeInfo(iface: *mut IMatch, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_GetTypeInfo(core::ptr::addr_of_mut!((*This).IMatch2_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn Match_GetIDsOfNames(iface: *mut IMatch, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMatch2_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn Match_Invoke(
    iface: *mut IMatch,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_Invoke(
        core::ptr::addr_of_mut!((*This).IMatch2_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn Match_get_Value(mut iface: *mut IMatch, mut pValue: *mut BSTR) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_get_Value(core::ptr::addr_of_mut!((*This).IMatch2_iface), pValue);
}

unsafe extern "system" fn Match_get_FirstIndex(iface: *mut IMatch, pFirstIndex: *mut LONG) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_get_FirstIndex(core::ptr::addr_of_mut!((*This).IMatch2_iface), pFirstIndex);
}

unsafe extern "system" fn Match_get_Length(iface: *mut IMatch, pLength: *mut LONG) -> HRESULT {
    let mut This: *mut Match2 = impl_from_IMatch(iface);
    return IMatch2_get_Length(core::ptr::addr_of_mut!((*This).IMatch2_iface), pLength);
}

unsafe extern "C" fn create_match2(
    mut pos: DWORD,
    mut result: *mut *mut match_state_t,
    mut match_0: *mut *mut IMatch2,
) -> HRESULT {
    let mut ret: *mut Match2 = core::ptr::null_mut::<Match2>();
    let mut hres: HRESULT = 0;
    hres = init_regexp_typeinfo(Match2_tid);
    if hres < 0 {
        return hres;
    }
    ret = heap_alloc_zero((core::mem::size_of::<Match2>() as SIZE_T) as _) as *mut Match2;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).index = pos;
    hres = create_sub_matches(
        pos,
        if !result.is_null() {
            *result
        } else {
            core::ptr::null_mut::<match_state_t>()
        },
        core::ptr::addr_of_mut!((*ret).sub_matches),
    );
    if hres < 0 {
        heap_free(ret as *mut core::ffi::c_void);
        return hres;
    }
    if !result.is_null() {
        *result = core::ptr::null_mut::<match_state_t>();
    }
    (*ret).IMatch2_iface.lpVtbl = core::ptr::addr_of!(Match2Vtbl);
    (*ret).IMatch_iface.lpVtbl = core::ptr::addr_of!(MatchVtbl) as _;
    (*ret).ref_ = 1;
    *match_0 = core::ptr::addr_of_mut!((*ret).IMatch2_iface);
    return hres;
}

unsafe extern "C" fn impl_from_IMatchCollectionEnum(iface: *mut IEnumVARIANT) -> *mut MatchCollectionEnum {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(MatchCollectionEnum, IEnumVARIANT_iface)) as *mut MatchCollectionEnum;
}

unsafe extern "system" fn MatchCollectionEnum_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn MatchCollectionEnum_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}
unsafe extern "system" fn MatchCollectionEnum_Release(mut iface: *mut IEnumVARIANT) -> ULONG {
    let mut This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);
    let mut ref_0: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG) as LONG;
    TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        IMatchCollection2_Release((*This).mc);
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn MatchCollectionEnum_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    rgVar: *mut VARIANT,
    pCeltFetched: *mut ULONG,
) -> HRESULT {
    let This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);
    let mut i: DWORD;
    let mut hres: HRESULT = S_OK;

    if (*This).pos >= (*This).count {
        if !pCeltFetched.is_null() {
            *pCeltFetched = 0 as ULONG;
        }
        return S_FALSE;
    }

    i = 0 as DWORD;
    while i < celt && ((*This).pos as DWORD).wrapping_add(i) < (*This).count as DWORD {
        V_VT!(rgVar.offset(i as isize)) = VT_DISPATCH as VARTYPE;
        hres = IMatchCollection2_get_Item(
            (*This).mc,
            ((*This).pos as DWORD).wrapping_add(i) as LONG,
            &raw mut V_DISPATCH!(rgVar.offset(i as isize)),
        );
        if hres < 0 {
            break;
        }
        i = i.wrapping_add(1);
    }
    if hres < 0 {
        loop {
            let fresh17 = i;
            i = i.wrapping_sub(1);
            if fresh17 == 0 {
                break;
            }
            VariantClear(rgVar.offset(i as isize));
        }
        return hres;
    }

    if !pCeltFetched.is_null() {
        *pCeltFetched = i as ULONG;
    }
    (*This).pos = ((*This).pos as DWORD).wrapping_add(i) as LONG;
    return S_OK;
}

unsafe extern "system" fn MatchCollectionEnum_Skip(iface: *mut IEnumVARIANT, celt: ULONG) -> HRESULT {
    let This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);

    if ((*This).pos as ULONG).wrapping_add(celt) <= (*This).count as ULONG {
        (*This).pos = ((*This).pos as ULONG).wrapping_add(celt) as LONG;
    } else {
        (*This).pos = (*This).count;
    }
    return S_OK;
}

unsafe extern "system" fn MatchCollectionEnum_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let mut This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);

    TRACE!("(%p)\n", This);

    (*This).pos = 0;
    return S_OK;
}
unsafe extern "system" fn MatchCollectionEnum_Clone(
    iface: *mut IEnumVARIANT,
    ppEnum: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let This: *mut MatchCollectionEnum = impl_from_IMatchCollectionEnum(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn create_enum_variant_mc2(
    mut mc: *mut IMatchCollection2,
    mut pos: ULONG,
    mut enum_variant: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut ret: *mut MatchCollectionEnum = core::ptr::null_mut::<MatchCollectionEnum>();
    ret = heap_alloc_zero((core::mem::size_of::<MatchCollectionEnum>() as SIZE_T) as _)
        as *mut MatchCollectionEnum;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(MatchCollectionEnum_Vtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).pos = pos as LONG;
    IMatchCollection2_get_Count(mc, core::ptr::addr_of_mut!((*ret).count));
    (*ret).mc = mc;
    IMatchCollection2_AddRef(mc);

    *enum_variant = core::ptr::addr_of_mut!((*ret).IEnumVARIANT_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IMatchCollection2(iface: *mut IMatchCollection2) -> *mut MatchCollection2 {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(MatchCollection2, IMatchCollection2_iface))) as *mut MatchCollection2;
}
unsafe extern "system" fn MatchCollection2_QueryInterface(
    mut iface: *mut IMatchCollection2,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatchCollection2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IDispatch) != false {
        WINE_TRACE!("(%p)->(IID_IDispatch %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatchCollection2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IMatchCollection2) != false {
        WINE_TRACE!("(%p)->(IID_IMatchCollection2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatchCollection2_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IMatchCollection) != false {
        WINE_TRACE!("(%p)->(IID_IMatchCollection %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IMatchCollection_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IDispatchEx) != false {
        WINE_TRACE!("(%p)->(IID_IDispatchEx %p)\n", This, ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else {
        WINE_FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn MatchCollection2_AddRef(iface: *mut IMatchCollection2) -> ULONG {
    let This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%d\n", This, ref_0);

    return ref_0 as ULONG;
}

unsafe extern "system" fn MatchCollection2_Release(iface: *mut IMatchCollection2) -> ULONG {
    let This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_0 == 0 {
        let mut i: DWORD = 0;

        i = 0;
        while i < (*This).count {
            IMatch2_Release(*(*This).matches.offset(i as isize));
            i = i.wrapping_add(1);
        }
        heap_free((*This).matches as *mut core::ffi::c_void);

        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}
unsafe extern "system" fn MatchCollection2_GetTypeInfoCount(
    mut iface: *mut IMatchCollection2,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn MatchCollection2_GetTypeInfo(
    iface: *mut IMatchCollection2,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    WINE_FIXME!("(%p)->(%u %u %p)\n", This, iTInfo, lcid, ppTInfo);
    return E_NOTIMPL;
}

unsafe extern "system" fn MatchCollection2_GetIDsOfNames(iface: *mut IMatchCollection2, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    WINE_TRACE!("(%p)->(%s %p %u %u %p)\n", This, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    return ITypeInfo_GetIDsOfNames(typeinfos[MatchCollection2_tid as usize], rgszNames, cNames, rgDispId as *mut MEMBERID);
}

unsafe extern "system" fn MatchCollection2_Invoke(
    mut iface: *mut IMatchCollection2,
    mut dispIdMember: DISPID,
    riid: *const IID,
    mut lcid: LCID,
    mut wFlags: WORD,
    mut pDispParams: *mut DISPPARAMS,
    mut pVarResult: *mut VARIANT,
    mut pExcepInfo: *mut EXCEPINFO,
    mut puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    WINE_TRACE!("(%p)->(%d %s %d %d %p %p %p %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as ::core::ffi::c_int, pDispParams, pVarResult, pExcepInfo, puArgErr);
    return ITypeInfo_Invoke(
        typeinfos[MatchCollection2_tid as ::core::ffi::c_int as usize],
        iface as PVOID,
        dispIdMember as MEMBERID,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn MatchCollection2_get_Item(
    iface: *mut IMatchCollection2,
    index: LONG,
    ppMatch: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);

    if ppMatch.is_null() {
        return E_POINTER;
    }

    if index < 0 || index as DWORD >= (*This).count {
        return E_INVALIDARG;
    }

    *ppMatch = *(*This).matches.offset(index as isize) as *mut IDispatch;
    IMatch2_AddRef(*(*This).matches.offset(index as isize));
    return S_OK;
}

unsafe extern "system" fn MatchCollection2_get_Count(iface: *mut IMatchCollection2, pCount: *mut LONG) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);

    if pCount.is_null() {
        return E_POINTER;
    }

    *pCount = (*This).count as LONG;
    return S_OK;
}
unsafe extern "system" fn MatchCollection2_get__NewEnum(iface: *mut IMatchCollection2, ppEnum: *mut *mut IUnknown) -> HRESULT {
    let This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);

    if ppEnum.is_null() {
        return E_POINTER;
    }

    return create_enum_variant_mc2(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface), 0, ppEnum as *mut *mut IEnumVARIANT);
}

unsafe extern "C" fn impl_from_IMatchCollection(
    mut iface: *mut IMatchCollection,
) -> *mut MatchCollection2 {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(MatchCollection2, IMatchCollection_iface),
    ) as *mut MatchCollection2;
}

unsafe extern "system" fn MatchCollection_QueryInterface(iface: *mut IMatchCollection, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_QueryInterface(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface), riid, ppv);
}

unsafe extern "system" fn MatchCollection_AddRef(iface: *mut IMatchCollection) -> ULONG {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_AddRef(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface));
}

unsafe extern "system" fn MatchCollection_Release(iface: *mut IMatchCollection) -> ULONG {
    let This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_Release(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface));
}
unsafe extern "system" fn MatchCollection_GetTypeInfoCount(iface: *mut IMatchCollection, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface), pctinfo);
}
unsafe extern "system" fn MatchCollection_GetTypeInfo(
    iface: *mut IMatchCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_GetTypeInfo(&raw mut (*This).IMatchCollection2_iface, iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn MatchCollection_GetIDsOfNames(iface: *mut IMatchCollection, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn MatchCollection_Invoke(iface: *mut IMatchCollection, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_Invoke(&raw mut (*This).IMatchCollection2_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn MatchCollection_get_Item(iface: *mut IMatchCollection, index: LONG, ppMatch: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_get_Item(&raw mut (*This).IMatchCollection2_iface, index, ppMatch);
}

unsafe extern "system" fn MatchCollection_get_Count(iface: *mut IMatchCollection, pCount: *mut LONG) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_get_Count(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface), pCount);
}

unsafe extern "system" fn MatchCollection_get__NewEnum(iface: *mut IMatchCollection, ppEnum: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection(iface);
    return IMatchCollection2_get__NewEnum(core::ptr::addr_of_mut!((*This).IMatchCollection2_iface), ppEnum);
}

unsafe extern "C" fn add_match(iface: *mut IMatchCollection2, add: *mut IMatch2) -> HRESULT {
    let mut This: *mut MatchCollection2 = impl_from_IMatchCollection2(iface);
    TRACE!("(%p)->(%p)\n", This, add);
    if (*This).size == 0 {
        (*This).matches = heap_alloc(
            ((8 as SIZE_T).wrapping_mul(::core::mem::size_of::<*mut IMatch>() as SIZE_T)) as _,
        ) as *mut *mut IMatch2;
        if (*This).matches.is_null() {
            return E_OUTOFMEMORY;
        }
        (*This).size = 8 as DWORD;
    } else if (*This).size == (*This).count {
        let mut new_matches: *mut *mut IMatch2 = heap_realloc(
            (*This).matches as *mut ::core::ffi::c_void,
            (((2 as DWORD).wrapping_mul((*This).size) as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<*mut IMatch>() as SIZE_T)) as _,
        ) as *mut *mut IMatch2;
        if new_matches.is_null() {
            return E_OUTOFMEMORY;
        }

        (*This).matches = new_matches;
        (*This).size <<= 1;
    }

    let fresh15 = (*This).count;
    (*This).count = (*This).count.wrapping_add(1);
    let fresh16 = (*This).matches.offset(fresh15 as isize);
    *fresh16 = add;
    IMatch2_AddRef(add);
    return S_OK;
}

unsafe extern "C" fn create_match_collection2(match_collection: *mut *mut IMatchCollection2) -> HRESULT {
    let mut ret: *mut MatchCollection2 = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = init_regexp_typeinfo(MatchCollection2_tid);
    if hres < 0 {
        return hres;
    }

    ret = heap_alloc_zero((core::mem::size_of::<MatchCollection2>() as SIZE_T) as _) as *mut MatchCollection2;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IMatchCollection2_iface.lpVtbl = core::ptr::addr_of!(MatchCollection2Vtbl);
    (*ret).IMatchCollection_iface.lpVtbl = core::ptr::addr_of!(MatchCollectionVtbl);

    (*ret).ref_ = 1 as LONG;
    *match_collection = core::ptr::addr_of_mut!((*ret).IMatchCollection2_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_IRegExp2(iface: *mut IRegExp2) -> *mut RegExp2 {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(RegExp2, IRegExp2_iface)) as *mut RegExp2;
}

unsafe extern "system" fn RegExp2_QueryInterface(
    iface: *mut IRegExp2,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IRegExp2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false {
        TRACE!("(%p)->(IID_IDispatch %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IRegExp2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IRegExp2)) != false {
        TRACE!("(%p)->(IID_IRegExp2 %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IRegExp2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IRegExp)) != false {
        TRACE!("(%p)->(IID_IRegExp %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IRegExp_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatchEx)) != false {
        TRACE!("(%p)->(IID_IDispatchEx %p)\n", This, ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else {
        FIXME!("(%p)->(%s %p)\n", This, debugstr_guid(riid), ppv);
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn RegExp2_AddRef(iface: *mut IRegExp2) -> ULONG {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}
unsafe extern "system" fn RegExp2_Release(iface: *mut IRegExp2) -> ULONG {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    if ref_ == 0 {
        heap_free((*This).pattern as *mut core::ffi::c_void);
        if !(*This).regexp.is_null() {
            regexp_destroy((*This).regexp);
        }
        heap_pool_free(core::ptr::addr_of_mut!((*This).pool));
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn RegExp2_GetTypeInfoCount(iface: *mut IRegExp2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn RegExp2_GetTypeInfo(
    mut iface: *mut IRegExp2,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);
    WINE_FIXME!("(%p)->(%u %u %p)\n", This, iTInfo, lcid, ppTInfo);
    return E_NOTIMPL;
}

unsafe extern "system" fn RegExp2_GetIDsOfNames(iface: *mut IRegExp2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);

    return ITypeInfo_GetIDsOfNames(typeinfos[RegExp2_tid as usize], rgszNames, cNames, rgDispId);
}

unsafe extern "system" fn RegExp2_Invoke(
    iface: *mut IRegExp2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);
    WINE_TRACE!("(%p)->(%d %s %d %d %p %p %p %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as ::core::ffi::c_int, pDispParams, pVarResult, pExcepInfo, puArgErr);
    return ITypeInfo_Invoke(
        typeinfos[RegExp2_tid as ::core::ffi::c_int as usize],
        iface as PVOID,
        dispIdMember as MEMBERID,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}
unsafe extern "system" fn RegExp2_get_Pattern(iface: *mut IRegExp2, pPattern: *mut BSTR) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);
    TRACE!("(%p)->(%p)\n", This, pPattern);

    if pPattern.is_null() {
        return E_POINTER;
    }

    if (*This).pattern.is_null() {
        *pPattern = core::ptr::null_mut();
        return S_OK;
    }

    *pPattern = SysAllocString((*This).pattern);
    return if !(*pPattern).is_null() { S_OK } else { E_OUTOFMEMORY };
}
unsafe extern "system" fn RegExp2_put_Pattern(mut iface: *mut IRegExp2, mut pattern: BSTR) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);
    let mut new_pattern: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("(%p)->(%s)\n", This, wine_dbgstr_w(pattern as *const WCHAR));
    if !pattern.is_null() && *pattern as ::core::ffi::c_int != 0 {
        let mut size: SIZE_T = (SysStringLen(pattern).wrapping_add(1 as UINT) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T);
        new_pattern = heap_alloc((size) as _) as *mut WCHAR;
        if new_pattern.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            new_pattern as *mut ::core::ffi::c_void,
            pattern as *const ::core::ffi::c_void,
            size as size_t,
        );
    } else {
        new_pattern = ::core::ptr::null_mut::<WCHAR>();
    }
    heap_free((*This).pattern as *mut ::core::ffi::c_void);
    (*This).pattern = new_pattern;
    if !(*This).regexp.is_null() {
        regexp_destroy((*This).regexp);
        (*This).regexp = ::core::ptr::null_mut::<regexp_t>();
    }
    return S_OK;
}

unsafe extern "system" fn RegExp2_get_IgnoreCase(iface: *mut IRegExp2, pIgnoreCase: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);

    if pIgnoreCase.is_null() {
        return E_POINTER;
    }

    *pIgnoreCase = if (*This).flags & (REG_FOLD as WORD) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn RegExp2_put_IgnoreCase(iface: *mut IRegExp2, ignoreCase: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);

    if ignoreCase != 0 {
        (*This).flags |= REG_FOLD as WORD;
    } else {
        (*This).flags &= !(REG_FOLD as WORD);
    }
    return S_OK;
}

unsafe extern "system" fn RegExp2_get_Global(iface: *mut IRegExp2, pGlobal: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);
    TRACE!("(%p)->(%p)\n", This, pGlobal);

    if pGlobal.is_null() {
        return E_POINTER;
    }

    *pGlobal = if (*This).flags & (REG_GLOB as WORD) != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return S_OK;
}
unsafe extern "system" fn RegExp2_put_Global(iface: *mut IRegExp2, global: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);

    TRACE!(
        "(%p)->(%s)\n",
        This,
        if global != 0 {
            b"true\0".as_ptr() as *const i8
        } else {
            b"false\0".as_ptr() as *const i8
        }
    );

    if global != 0 {
        (*This).flags = (((*This).flags as i32) | (REG_GLOB as i32)) as WORD;
    } else {
        (*This).flags = (((*This).flags as i32) & (!REG_GLOB) as i32) as WORD;
    }
    return S_OK;
}

unsafe extern "system" fn RegExp2_get_Multiline(iface: *mut IRegExp2, pMultiline: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);

    if pMultiline.is_null() {
        return E_POINTER;
    }

    *pMultiline = if ((*This).flags as ::core::ffi::c_int) & (REG_MULTILINE as ::core::ffi::c_int) != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return S_OK;
}

unsafe extern "system" fn RegExp2_put_Multiline(iface: *mut IRegExp2, multiline: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);
    WINE_TRACE!("(%p)->(%s)\n", This, if multiline as i32 != 0 { b"true\0".as_ptr() as *const i8 } else { b"false\0".as_ptr() as *const i8 });
    if multiline != 0 {
        (*This).flags = ((*This).flags as i32 | (REG_MULTILINE as i32)) as WORD;
    } else {
        (*This).flags = ((*This).flags as i32 & !(REG_MULTILINE as i32)) as WORD;
    }
    return S_OK;
}

unsafe extern "system" fn RegExp2_Execute(iface: *mut IRegExp2, sourceString: BSTR, ppMatches: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);
    let mut result: *mut match_state_t = core::ptr::null_mut::<match_state_t>();
    let mut pos: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut match_collection: *mut IMatchCollection2 = core::ptr::null_mut::<IMatchCollection2>();
    let mut add: *mut IMatch2 = core::ptr::null_mut::<IMatch2>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_w(sourceString as *const WCHAR), ppMatches);

    if (*This).pattern.is_null() {
        let mut i: DWORD = 0;
        let mut len: DWORD = SysStringLen(sourceString) as DWORD;

        hres = create_match_collection2(core::ptr::addr_of_mut!(match_collection));
        if hres < 0 {
            return hres;
        }

        i = 0 as DWORD;
        while i <= len {
            hres = create_match2(i, core::ptr::null_mut::<*mut match_state_t>(), core::ptr::addr_of_mut!(add));
            if hres < 0 {
                break;
            }

            hres = add_match(match_collection, add);
            if hres < 0 {
                break;
            }
            IMatch2_Release(add);

            if ((*This).flags as ::core::ffi::c_int & (REG_GLOB as i32)) == 0 {
                break;
            }
            i = i.wrapping_add(1);
        }

        if hres < 0 {
            IMatchCollection2_Release(match_collection);
            return hres;
        }

        *ppMatches = match_collection as *mut IDispatch;
        return S_OK;
    }

    if (*This).regexp.is_null() {
        (*This).regexp = regexp_new(
            (core::ptr::null_mut::<heap_pool_t>()).cast(),
            core::ptr::addr_of_mut!((*This).pool),
            (*This).pattern,
            lstrlenW((*This).pattern as LPCWSTR) as DWORD,
            (*This).flags,
            (FALSE) as BOOL,
        );
        if (*This).regexp.is_null() {
            return E_FAIL;
        }
    } else {
        hres = regexp_set_flags(
            core::ptr::addr_of_mut!((*This).regexp),
            (core::ptr::null_mut::<heap_pool_t>()).cast(),
            core::ptr::addr_of_mut!((*This).pool),
            (*This).flags,
        );
        if hres < 0 {
            return hres;
        }
    }

    hres = create_match_collection2(core::ptr::addr_of_mut!(match_collection));
    if hres < 0 {
        return hres;
    }

    pos = sourceString as *const WCHAR;
    while 1 != 0 {
        result = alloc_match_state((*This).regexp, core::ptr::null_mut::<heap_pool_t>(), pos);
        if result.is_null() {
            hres = E_OUTOFMEMORY;
            break;
        }

        hres = regexp_execute(
            (*This).regexp,
            (core::ptr::null_mut::<heap_pool_t>()).cast(),
            core::ptr::addr_of_mut!((*This).pool),
            sourceString as *const WCHAR,
            SysStringLen(sourceString) as DWORD,
            result,
        );
        if hres != S_OK {
            heap_free(result as *mut ::core::ffi::c_void);
            break;
        }
        pos = (*result).cp;

        hres = create_match2(
            (*result)
                .cp
                .offset(-((*result).match_len as isize))
                .offset_from(sourceString as *const WCHAR) as ::core::ffi::c_longlong as DWORD,
            core::ptr::addr_of_mut!(result),
            core::ptr::addr_of_mut!(add),
        );
        heap_free(result as *mut ::core::ffi::c_void);
        if hres < 0 {
            break;
        }
        hres = add_match(match_collection, add);
        IMatch2_Release(add);
        if hres < 0 {
            break;
        }

        if ((*This).flags as ::core::ffi::c_int & (REG_GLOB as i32)) == 0 {
            break;
        }
    }

    if hres < 0 {
        IMatchCollection2_Release(match_collection);
        return hres;
    }

    *ppMatches = match_collection as *mut IDispatch;
    return S_OK;
}

unsafe extern "system" fn RegExp2_Test(iface: *mut IRegExp2, sourceString: BSTR, pMatch: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp2(iface);
    let mut result: *mut match_state_t;
    let mut mark: *mut heap_pool_t;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%s %p)\n", This, debugstr_w(sourceString as *const WCHAR), pMatch);

    if (*This).pattern.is_null() {
        *pMatch = VARIANT_TRUE;
        return S_OK;
    }

    if (*This).regexp.is_null() {
        (*This).regexp = regexp_new(
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*This).pool),
            (*This).pattern,
            lstrlenW((*This).pattern as LPCWSTR) as DWORD,
            (*This).flags,
            (FALSE) as BOOL,
        );
        if (*This).regexp.is_null() {
            return E_FAIL;
        }
    } else {
        hres = regexp_set_flags(
            core::ptr::addr_of_mut!((*This).regexp),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!((*This).pool),
            (*This).flags,
        );
        if hres < 0 {
            return hres;
        }
    }

    mark = heap_pool_mark(core::ptr::addr_of_mut!((*This).pool));
    result = alloc_match_state(
        (*This).regexp,
        core::ptr::addr_of_mut!((*This).pool),
        sourceString as *const WCHAR,
    );
    if result.is_null() {
        heap_pool_clear(mark);
        return E_OUTOFMEMORY;
    }

    hres = regexp_execute(
        (*This).regexp,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*This).pool),
        sourceString as *const WCHAR,
        SysStringLen(sourceString) as DWORD,
        result,
    );

    heap_pool_clear(mark);

    if hres == S_OK {
        *pMatch = VARIANT_TRUE;
    } else if hres == S_FALSE {
        *pMatch = VARIANT_FALSE;
        hres = S_OK;
    }
    return hres;
}

unsafe extern "system" fn RegExp2_Replace(
    iface: *mut IRegExp2,
    sourceString: BSTR,
    mut replaceVar: VARIANT,
    pDestString: *mut BSTR,
) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp2(iface);
    WINE_FIXME!("(%p)->(%s %s %p)\n", This, debugstr_w(sourceString as *const WCHAR), debugstr_variant(&raw mut replaceVar), pDestString);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IRegExp(iface: *mut IRegExp) -> *mut RegExp2 {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(RegExp2, IRegExp_iface)) as *mut RegExp2;
}

unsafe extern "system" fn RegExp_QueryInterface(iface: *mut IRegExp, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_QueryInterface(core::ptr::addr_of_mut!((*This).IRegExp2_iface), riid, ppv);
}

unsafe extern "system" fn RegExp_AddRef(iface: *mut IRegExp) -> ULONG {
    let mut This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_AddRef(core::ptr::addr_of_mut!((*This).IRegExp2_iface));
}

unsafe extern "system" fn RegExp_Release(iface: *mut IRegExp) -> ULONG {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_Release(core::ptr::addr_of_mut!((*This).IRegExp2_iface));
}
unsafe extern "system" fn RegExp_GetTypeInfoCount(iface: *mut IRegExp, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pctinfo);
}

unsafe extern "system" fn RegExp_GetTypeInfo(
    iface: *mut IRegExp,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_GetTypeInfo(core::ptr::addr_of_mut!((*This).IRegExp2_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn RegExp_GetIDsOfNames(iface: *mut IRegExp, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_GetIDsOfNames(core::ptr::addr_of_mut!((*This).IRegExp2_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn RegExp_Invoke(iface: *mut IRegExp, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_Invoke(core::ptr::addr_of_mut!((*This).IRegExp2_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn RegExp_get_Pattern(iface: *mut IRegExp, pPattern: *mut BSTR) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_get_Pattern(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pPattern);
}

unsafe extern "system" fn RegExp_put_Pattern(iface: *mut IRegExp, pPattern: BSTR) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_put_Pattern(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pPattern);
}

unsafe extern "system" fn RegExp_get_IgnoreCase(iface: *mut IRegExp, pIgnoreCase: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_get_IgnoreCase(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pIgnoreCase);
}

unsafe extern "system" fn RegExp_put_IgnoreCase(iface: *mut IRegExp, pIgnoreCase: VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_put_IgnoreCase(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pIgnoreCase);
}

unsafe extern "system" fn RegExp_get_Global(iface: *mut IRegExp, pGlobal: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_get_Global(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pGlobal);
}

unsafe extern "system" fn RegExp_put_Global(iface: *mut IRegExp, pGlobal: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_put_Global(core::ptr::addr_of_mut!((*This).IRegExp2_iface), pGlobal);
}

unsafe extern "system" fn RegExp_Execute(
    iface: *mut IRegExp,
    sourceString: BSTR,
    ppMatches: *mut *mut IDispatch,
) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_Execute(core::ptr::addr_of_mut!((*This).IRegExp2_iface), sourceString, ppMatches);
}

unsafe extern "system" fn RegExp_Test(
    iface: *mut IRegExp,
    sourceString: BSTR,
    pMatch: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    return IRegExp2_Test(core::ptr::addr_of_mut!((*This).IRegExp2_iface), sourceString, pMatch);
}
unsafe extern "system" fn RegExp_Replace(iface: *mut IRegExp, sourceString: BSTR, replaceString: BSTR, pDestString: *mut BSTR) -> HRESULT {
    let This: *mut RegExp2 = impl_from_IRegExp(iface);
    let mut replace: VARIANT = core::mem::zeroed();
    replace.n1.n2.vt = VT_BSTR as VARTYPE;
    replace.n1.n2.n3.bstrVal = replaceString;
    return IRegExp2_Replace(core::ptr::addr_of_mut!((*This).IRegExp2_iface), sourceString, replace, pDestString);
}
#[no_mangle]
pub unsafe extern "C" fn create_regexp(ret: *mut *mut IDispatch) -> HRESULT {
    let mut regexp: *mut RegExp2 = core::ptr::null_mut::<RegExp2>();
    let mut hres: HRESULT = 0;

    hres = init_regexp_typeinfo(RegExp2_tid);
    if hres < 0 {
        return hres;
    }

    regexp = heap_alloc_zero((core::mem::size_of::<RegExp2>() as SIZE_T) as _) as *mut RegExp2;
    if regexp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*regexp).IRegExp2_iface.lpVtbl = core::ptr::addr_of!(RegExp2Vtbl);
    (*regexp).IRegExp_iface.lpVtbl = core::ptr::addr_of!(RegExpVtbl) as _;
    (*regexp).ref_ = 1 as LONG;
    heap_pool_init(core::ptr::addr_of_mut!((*regexp).pool));

    *ret = core::ptr::addr_of_mut!((*regexp).IRegExp2_iface) as *mut IDispatch;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn VBScriptRegExpFactory_CreateInstance(iface: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut regexp: *mut IDispatch = core::ptr::null_mut::<IDispatch>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p %s %p)\n", pUnkOuter, debugstr_guid(riid as *const _GUID), ppv);
    hres = create_regexp(&raw mut regexp);
    if hres < 0 {
        return hres;
    }
    hres = IDispatch_QueryInterface(regexp, riid, ppv);
    IDispatch_Release(regexp);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn release_regexp_typelib() {
    let mut i: DWORD = 0;
    while i < REGEXP_LAST_tid as ::core::ffi::c_int as DWORD {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    if !typelib.is_null() {
        ITypeLib_Release(typelib);
    }
}

// COM vtable tables — generated from vbregexp.c by vtbl_gen.py
/// vbregexp.c:287 `static const ISubMatchesVtbl SubMatchesVtbl`  (slot order: rust:types_amd64.rs)
pub static SubMatchesVtbl: ISubMatchesVtbl = ISubMatchesVtbl {
    QueryInterface: Some(SubMatches_QueryInterface),
    AddRef: Some(SubMatches_AddRef),
    Release: Some(SubMatches_Release),
    GetTypeInfoCount: Some(SubMatches_GetTypeInfoCount),
    GetTypeInfo: Some(SubMatches_GetTypeInfo),
    GetIDsOfNames: Some(SubMatches_GetIDsOfNames),
    Invoke: Some(SubMatches_Invoke),
    get_Item: Some(SubMatches_get_Item),
    get_Count: Some(SubMatches_get_Count),
    get__NewEnum: Some(SubMatches_get__NewEnum),
};

/// vbregexp.c:503 `static const IMatch2Vtbl Match2Vtbl`  (slot order: rust:types_amd64.rs)
pub static Match2Vtbl: IMatch2Vtbl = IMatch2Vtbl {
    QueryInterface: Some(Match2_QueryInterface),
    AddRef: Some(Match2_AddRef),
    Release: Some(Match2_Release),
    GetTypeInfoCount: Some(Match2_GetTypeInfoCount),
    GetTypeInfo: Some(Match2_GetTypeInfo),
    GetIDsOfNames: Some(Match2_GetIDsOfNames),
    Invoke: Some(Match2_Invoke),
    get_Value: Some(Match2_get_Value),
    get_FirstIndex: Some(Match2_get_FirstIndex),
    get_Length: Some(Match2_get_Length),
    get_SubMatches: Some(Match2_get_SubMatches),
};

/// vbregexp.c:586 `static const IMatchVtbl MatchVtbl`  (slot order: rust:types_amd64.rs)
pub static MatchVtbl: IMatchVtbl = IMatchVtbl {
    QueryInterface: Some(Match_QueryInterface),
    AddRef: Some(Match_AddRef),
    Release: Some(Match_Release),
    GetTypeInfoCount: Some(Match_GetTypeInfoCount),
    GetTypeInfo: Some(Match_GetTypeInfo),
    GetIDsOfNames: Some(Match_GetIDsOfNames),
    Invoke: Some(Match_Invoke),
    get_Value: Some(Match_get_Value),
    get_FirstIndex: Some(Match_get_FirstIndex),
    get_Length: Some(Match_get_Length),
};

/// vbregexp.c:743 `static const IEnumVARIANTVtbl MatchCollectionEnum_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MatchCollectionEnum_Vtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(MatchCollectionEnum_QueryInterface),
    AddRef: Some(MatchCollectionEnum_AddRef),
    Release: Some(MatchCollectionEnum_Release),
    Next: Some(MatchCollectionEnum_Next),
    Skip: Some(MatchCollectionEnum_Skip),
    Reset: Some(MatchCollectionEnum_Reset),
    Clone: Some(MatchCollectionEnum_Clone),
};

/// vbregexp.c:923 `static const IMatchCollection2Vtbl MatchCollection2Vtbl`  (slot order: rust:types_amd64.rs)
pub static MatchCollection2Vtbl: IMatchCollection2Vtbl = IMatchCollection2Vtbl {
    QueryInterface: Some(MatchCollection2_QueryInterface),
    AddRef: Some(MatchCollection2_AddRef),
    Release: Some(MatchCollection2_Release),
    GetTypeInfoCount: Some(MatchCollection2_GetTypeInfoCount),
    GetTypeInfo: Some(MatchCollection2_GetTypeInfo),
    GetIDsOfNames: Some(MatchCollection2_GetIDsOfNames),
    Invoke: Some(MatchCollection2_Invoke),
    get_Item: Some(MatchCollection2_get_Item),
    get_Count: Some(MatchCollection2_get_Count),
    get__NewEnum: Some(MatchCollection2_get__NewEnum),
};

/// vbregexp.c:1007 `static const IMatchCollectionVtbl MatchCollectionVtbl`  (slot order: rust:types_amd64.rs)
pub static MatchCollectionVtbl: IMatchCollectionVtbl = IMatchCollectionVtbl {
    QueryInterface: Some(MatchCollection_QueryInterface),
    AddRef: Some(MatchCollection_AddRef),
    Release: Some(MatchCollection_Release),
    GetTypeInfoCount: Some(MatchCollection_GetTypeInfoCount),
    GetTypeInfo: Some(MatchCollection_GetTypeInfo),
    GetIDsOfNames: Some(MatchCollection_GetIDsOfNames),
    Invoke: Some(MatchCollection_Invoke),
    get_Item: Some(MatchCollection_get_Item),
    get_Count: Some(MatchCollection_get_Count),
    get__NewEnum: Some(MatchCollection_get__NewEnum),
};

/// vbregexp.c:1444 `static const IRegExp2Vtbl RegExp2Vtbl`  (slot order: rust:types_amd64.rs)
pub static RegExp2Vtbl: IRegExp2Vtbl = IRegExp2Vtbl {
    QueryInterface: Some(RegExp2_QueryInterface),
    AddRef: Some(RegExp2_AddRef),
    Release: Some(RegExp2_Release),
    GetTypeInfoCount: Some(RegExp2_GetTypeInfoCount),
    GetTypeInfo: Some(RegExp2_GetTypeInfo),
    GetIDsOfNames: Some(RegExp2_GetIDsOfNames),
    Invoke: Some(RegExp2_Invoke),
    get_Pattern: Some(RegExp2_get_Pattern),
    put_Pattern: Some(RegExp2_put_Pattern),
    get_IgnoreCase: Some(RegExp2_get_IgnoreCase),
    put_IgnoreCase: Some(RegExp2_put_IgnoreCase),
    get_Global: Some(RegExp2_get_Global),
    put_Global: Some(RegExp2_put_Global),
    get_Multiline: Some(RegExp2_get_Multiline),
    put_Multiline: Some(RegExp2_put_Multiline),
    Execute: Some(RegExp2_Execute),
    Test: Some(RegExp2_Test),
    Replace: Some(RegExp2_Replace),
};

/// vbregexp.c:1577 `static const IRegExpVtbl RegExpVtbl`  (slot order: rust:types_amd64.rs)
pub static RegExpVtbl: IRegExpVtbl = IRegExpVtbl {
    QueryInterface: Some(RegExp_QueryInterface),
    AddRef: Some(RegExp_AddRef),
    Release: Some(RegExp_Release),
    GetTypeInfoCount: Some(RegExp_GetTypeInfoCount),
    GetTypeInfo: Some(RegExp_GetTypeInfo),
    GetIDsOfNames: Some(RegExp_GetIDsOfNames),
    Invoke: Some(RegExp_Invoke),
    get_Pattern: Some(RegExp_get_Pattern),
    put_Pattern: Some(RegExp_put_Pattern),
    get_IgnoreCase: Some(RegExp_get_IgnoreCase),
    put_IgnoreCase: Some(RegExp_put_IgnoreCase),
    get_Global: Some(RegExp_get_Global),
    put_Global: Some(RegExp_put_Global),
    Execute: Some(RegExp_Execute),
    Test: Some(RegExp_Test),
    Replace: Some(RegExp_Replace),
};
