use crate::rpcrt4::cstub::NdrStubForwardingFunction;
use crate::rpcrt4::cproxy::StdProxy_AddRef;
use crate::rpcrt4::cproxy::StdProxy_Connect;
use crate::rpcrt4::cproxy::StdProxy_Disconnect;
use crate::rpcrt4::cproxy::StdProxy_QueryInterface;
use crate::rpcrt4::ndr_ole::create_proxy;
use crate::rpcrt4::ndr_ole::create_stub;
use crate::rpcrt4::cstub::fill_delegated_proxy_table;
use crate::rpcrt4::cproxy::fill_stubless_table;
use crate::rpcrt4::cstub::get_delegating_vtbl;
use crate::prelude::*;
use core::ffi::c_void;

// ndr_typelib.c, and the widl -Oicf ndr_types_p.c it reads, #define USE_STUBLESS_PROXY, which
// gives rpcproxy.h's CInterfaceProxyHeader a leading pStublessProxyInfo. No other TU does, so
// the crate's island keeps the plain layout (cpsf/cproxy/cstub step past this word BY HAND
// when TableVersion > 1) and this TU declares its variant here; the items shadow the glob.
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct CInterfaceProxyHeader {
    pub pStublessProxyInfo: *const c_void,
    pub piid: *const IID,
}
#[repr(C)]
#[derive(Debug)]
pub struct CInterfaceProxyVtbl {
    pub header: CInterfaceProxyHeader,
    pub Vtbl: __IncompleteArrayField<*mut c_void>,
}
const _: () = assert!(core::mem::size_of::<CInterfaceProxyHeader>() == 2 * core::mem::size_of::<*const c_void>());


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut MustSize: ::core::ffi::c_ushort = 0x1 as ::core::ffi::c_ushort;

static mut MustFree: ::core::ffi::c_ushort = 0x2 as ::core::ffi::c_ushort;

static mut IsIn: ::core::ffi::c_ushort = 0x8 as ::core::ffi::c_ushort;

static mut IsOut: ::core::ffi::c_ushort = 0x10 as ::core::ffi::c_ushort;

static mut IsReturn: ::core::ffi::c_ushort = 0x20 as ::core::ffi::c_ushort;

static mut IsBasetype: ::core::ffi::c_ushort = 0x40 as ::core::ffi::c_ushort;

static mut IsByValue: ::core::ffi::c_ushort = 0x80 as ::core::ffi::c_ushort;

static mut IsSimpleRef: ::core::ffi::c_ushort = 0x100 as ::core::ffi::c_ushort;

// COBJMACROS, USE_STUBLESS_PROXY: value-less defines, no constant emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(ole): debug-channel macro invocation, no declaration emitted.
// WRITE_CHAR / WRITE_SHORT / WRITE_INT / ROUND_SIZE: function-like macros, inlined by callers.
// write_type_tfs, get_array_fc, get_struct_fc, compress_params_array, fill_params_array: functions, emitted with their bodies.
// ndr_types_ProxyFileInfo: extern const defined in another translation unit; referenced by name.
// typelib_proxy_vtbl: static const IRpcProxyBufferVtbl table, skipped per COM vtable rule.

#[repr(C)]
pub struct typelib_proxy {
    pub proxy: StdProxyImpl,
    pub iid: IID,
    pub stub_desc: MIDL_STUB_DESC,
    pub proxy_info: MIDL_STUBLESS_PROXY_INFO,
    pub proxy_vtbl: *mut CInterfaceProxyVtbl,
    pub offset_table: *mut u16,
}

#[repr(C)]
pub struct typelib_stub {
    pub stub: cstdstubbuffer_delegating_t,
    pub iid: IID,
    pub stub_desc: MIDL_STUB_DESC,
    pub server_info: MIDL_SERVER_INFO,
    pub stub_vtbl: CInterfaceStubVtbl,
    pub offset_table: *mut u16,
    pub dispatch_table: *mut PRPC_STUB_FUNCTION,
}

/// ndr_typelib.c includes ndr_types.h under initguid.h, so this TU DEFINES `IID_dummy`
/// (ndr_types.idl's `interface dummy`); the widl proxy ndr_types_p.c only references it.
#[no_mangle]
pub static IID_dummy: GUID = GUID {
    Data1: 0xbfc61495,
    Data2: 0x76bb,
    Data3: 0x4855,
    Data4: [0x8c, 0x2f, 0x37, 0x64, 0xfd, 0x42, 0x52, 0x3a],
};

extern "C" {
    /// ndr_types_p.c (widl-generated proxy, stays C): `extern const ExtendedProxyFileInfo ndr_types_ProxyFileInfo;`
    static ndr_types_ProxyFileInfo: ExtendedProxyFileInfo;
}

unsafe extern "C" fn get_ndr_types_proxy_info() -> *const MIDL_STUBLESS_PROXY_INFO {
    return (*(*ndr_types_ProxyFileInfo
        .pProxyVtblList
        .add(0 as usize) as *const CInterfaceProxyVtbl))
    .header
    .pStublessProxyInfo as *const MIDL_STUBLESS_PROXY_INFO;
}

unsafe extern "C" fn get_ndr_types_params(nb_params: *mut ::core::ffi::c_uint) -> *const NDR_PARAM_OIF {
    let proxy: *const MIDL_STUBLESS_PROXY_INFO = get_ndr_types_proxy_info();
    let mut format: *const ::core::ffi::c_uchar = (*proxy).ProcFormatString.offset(
        *(*proxy).FormatStringOffset.offset(3 as isize) as ::core::ffi::c_int as isize,
    );
    let proc_: *const NDR_PROC_HEADER = format as *const NDR_PROC_HEADER;
    let mut header: *const NDR_PROC_PARTIAL_OIF_HEADER = ::core::ptr::null::<NDR_PROC_PARTIAL_OIF_HEADER>();

    if (*proc_).Oi_flags as ::core::ffi::c_int & (Oi_HAS_RPCFLAGS as i32) != 0 {
        format = format.offset(::core::mem::size_of::<NDR_PROC_HEADER_RPC>() as usize as isize);
    } else {
        format = format.offset(::core::mem::size_of::<NDR_PROC_HEADER>() as usize as isize);
    }

    header = format as *const NDR_PROC_PARTIAL_OIF_HEADER;
    format = format.offset(::core::mem::size_of::<NDR_PROC_PARTIAL_OIF_HEADER>() as usize as isize);
    if (*header).Oi2Flags.HasExtensions() != 0 {
        let ext: *const NDR_PROC_HEADER_EXTS = format as *const NDR_PROC_HEADER_EXTS;
        format = format.offset((*ext).Size as ::core::ffi::c_int as isize);
    }
    *nb_params = (*header).number_of_params as ::core::ffi::c_uint;
    return format as *const NDR_PARAM_OIF;
}

unsafe extern "C" fn get_tfs_offset(param: i32) -> u16 {
    let mut nb_params: u32 = 0;
    let params: *const NDR_PARAM_OIF = get_ndr_types_params(&mut nb_params);

    assert!(((param as u32) < nb_params));
    return (*params.offset(param as isize)).u.type_offset;
}

unsafe extern "C" fn get_type_format_string(size: *mut size_t) -> *const u8 {
    let mut nb_params: u32 = 0;
    let params: *const NDR_PARAM_OIF = get_ndr_types_params(core::ptr::addr_of_mut!(nb_params));

    *size = (*params.offset(nb_params.wrapping_sub(1) as isize))
        .u
        .type_offset as size_t;
    return (*(*get_ndr_types_proxy_info()).pStubDesc).pFormatTypes;
}

unsafe extern "C" fn write_oleaut_tfs(mut vt: VARTYPE) -> ::core::ffi::c_ushort {
    match (vt as ::core::ffi::c_int) as u32 {
        VT_BSTR => return get_tfs_offset(0 as ::core::ffi::c_int),
        VT_UNKNOWN => return get_tfs_offset(1 as ::core::ffi::c_int),
        VT_DISPATCH => return get_tfs_offset(2 as ::core::ffi::c_int),
        VT_VARIANT => return get_tfs_offset(3 as ::core::ffi::c_int),
        VT_SAFEARRAY => return get_tfs_offset(4 as ::core::ffi::c_int),
        _ => {}
    }
    return 0 as ::core::ffi::c_ushort;
}

unsafe extern "C" fn get_basetype(
    mut typeinfo: *mut ITypeInfo,
    mut desc: *mut TYPEDESC,
) -> ::core::ffi::c_uchar {
    let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut ret: ::core::ffi::c_uchar = 0;
    let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
    match ((*desc).vt as ::core::ffi::c_int) as u32 {
        VT_I1 => return FC_SMALL as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_BOOL | VT_I2 => return FC_SHORT as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_INT | VT_ERROR | VT_HRESULT | VT_I4 => return FC_LONG as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_I8 | VT_UI8 => return FC_HYPER as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_UI1 => return FC_USMALL as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_UI2 => return FC_USHORT as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_UINT | VT_UI4 => return FC_ULONG as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_R4 => return FC_FLOAT as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_DATE | VT_R8 => return FC_DOUBLE as ::core::ffi::c_int as ::core::ffi::c_uchar,
        VT_USERDEFINED => {
            ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, core::ptr::addr_of_mut!(refinfo));
            ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));
            if (*attr).typekind as ::core::ffi::c_uint
                == TKIND_ENUM as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                ret = FC_ENUM32 as ::core::ffi::c_int as ::core::ffi::c_uchar;
            } else if (*attr).typekind as ::core::ffi::c_uint
                == TKIND_ALIAS as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                ret = get_basetype(refinfo, core::ptr::addr_of_mut!((*attr).tdescAlias));
            } else {
                ret = 0 as ::core::ffi::c_uchar;
            }
            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
            return ret;
        }
        _ => return 0 as ::core::ffi::c_uchar,
    }
}

unsafe extern "C" fn type_memsize(
    mut typeinfo: *mut ITypeInfo,
    mut desc: *mut TYPEDESC,
    mut align_ret: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut size: ::core::ffi::c_uint = 0;
    let mut align: ::core::ffi::c_uint = 0;
    match ((*desc).vt as ::core::ffi::c_int) as u32 {
        VT_I1 | VT_UI1 => {
            align = 1 as ::core::ffi::c_uint;
            size = align;
        }
        VT_I2 | VT_UI2 | VT_BOOL => {
            align = 2 as ::core::ffi::c_uint;
            size = align;
        }
        VT_I4
        | VT_UI4
        | VT_R4
        | VT_INT
        | VT_UINT
        | VT_ERROR
        | VT_HRESULT => {
            align = 4 as ::core::ffi::c_uint;
            size = align;
        }
        VT_I8
        | VT_UI8
        | VT_R8
        | VT_DATE => {
            align = 8 as ::core::ffi::c_uint;
            size = align;
        }
        VT_BSTR
        | VT_SAFEARRAY
        | VT_PTR
        | VT_UNKNOWN
        | VT_DISPATCH => {
            align = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint;
            size = align;
        }
        VT_VARIANT => {
            align = 8 as ::core::ffi::c_uint;
            size = ::core::mem::size_of::<VARIANT>() as ::core::ffi::c_uint;
        }
        VT_CARRAY => {
            let mut i: ::core::ffi::c_uint = 0;
            size = type_memsize(
                typeinfo,
                &raw mut (*(*desc).__bindgen_anon_1.lpadesc).tdescElem,
                &raw mut align,
            );
            i = 0 as ::core::ffi::c_uint;
            while i < (*(*desc).__bindgen_anon_1.lpadesc).cDims as ::core::ffi::c_uint {
                size = (size as ULONG).wrapping_mul(
                    (*(&raw mut (*(*desc).__bindgen_anon_1.lpadesc).rgbounds as *mut SAFEARRAYBOUND)
                        .offset(i as isize))
                    .cElements,
                ) as ::core::ffi::c_uint;
                i = i.wrapping_add(1);
            }
        }
        VT_USERDEFINED => {
            let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
            let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
            ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, &raw mut refinfo);
            ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);
            size = (*attr).cbSizeInstance as ::core::ffi::c_uint;
            align = (*attr).cbAlignment as ::core::ffi::c_uint;
            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
        }
        _ => {
            FIXME!("unhandled type %u\n", (*desc).vt as ::core::ffi::c_uint);
            return 0 as ::core::ffi::c_uint;
        }
    }
    if !align_ret.is_null() {
        *align_ret = align;
    }
    return size;
}

unsafe extern "C" fn type_pointer_is_iface(typeinfo: *mut ITypeInfo, tdesc: *mut TYPEDESC) -> BOOL {
    let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
    if (*tdesc).vt as ::core::ffi::c_int == VT_USERDEFINED as ::core::ffi::c_int {
        ITypeInfo_GetRefTypeInfo(typeinfo, (*tdesc).__bindgen_anon_1.hreftype, &raw mut refinfo);
        ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);
        if (*attr).typekind as ::core::ffi::c_uint
            == TKIND_INTERFACE as ::core::ffi::c_uint
            || (*attr).typekind as ::core::ffi::c_uint
                == TKIND_DISPATCH as ::core::ffi::c_uint
            || (*attr).typekind as ::core::ffi::c_uint
                == TKIND_COCLASS as ::core::ffi::c_uint
        {
            ret = (TRUE) as BOOL;
        } else if (*attr).typekind as ::core::ffi::c_uint
            == TKIND_ALIAS as ::core::ffi::c_uint
        {
            ret = type_pointer_is_iface(refinfo, &raw mut (*attr).tdescAlias);
        }
        ITypeInfo_ReleaseTypeAttr(refinfo, attr);
        ITypeInfo_Release(refinfo);
    }
    return ret;
}

unsafe extern "C" fn get_struct_member_fc(
    mut typeinfo: *mut ITypeInfo,
    mut tdesc: *mut TYPEDESC,
) -> ::core::ffi::c_uchar {
    let mut fc: ::core::ffi::c_uchar = 0;
    let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
    match ((*tdesc).vt as ::core::ffi::c_int) as u32 {
        VT_BSTR | VT_SAFEARRAY => {
            return (if ::core::mem::size_of::<*mut ::core::ffi::c_void>() == 4 as usize {
                FC_PSTRUCT as ::core::ffi::c_int
            } else {
                FC_BOGUS_STRUCT as ::core::ffi::c_int
            }) as ::core::ffi::c_uchar;
        }
        VT_CY => {
            return FC_STRUCT as ::core::ffi::c_uchar;
        }
        VT_VARIANT | VT_UNKNOWN | VT_DISPATCH => {
            return FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
        }
        VT_CARRAY => {
            if get_array_fc(
                typeinfo,
                &raw mut (*(*tdesc).__bindgen_anon_1.lpadesc).tdescElem,
            ) as ::core::ffi::c_int
                == FC_BOGUS_ARRAY as ::core::ffi::c_int
            {
                return FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
            }
            return FC_STRUCT as ::core::ffi::c_uchar;
        }
        VT_PTR => {
            if type_pointer_is_iface(typeinfo, tdesc) != 0 {
                fc = FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
            } else {
                fc = (if ::core::mem::size_of::<*mut ::core::ffi::c_void>() == 4 as usize {
                    FC_PSTRUCT as ::core::ffi::c_int
                } else {
                    FC_BOGUS_STRUCT as ::core::ffi::c_int
                }) as ::core::ffi::c_uchar;
            }
        }
        VT_USERDEFINED => {
            ITypeInfo_GetRefTypeInfo(
                typeinfo,
                (*tdesc).__bindgen_anon_1.hreftype,
                &raw mut refinfo,
            );
            ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);

            match (*attr).typekind as ::core::ffi::c_uint {
                TKIND_ENUM => {
                    fc = FC_STRUCT as ::core::ffi::c_uchar;
                }
                TKIND_RECORD => {
                    fc = get_struct_fc(refinfo, attr);
                }
                TKIND_INTERFACE | TKIND_DISPATCH | TKIND_COCLASS => {
                    fc = FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
                }
                TKIND_ALIAS => {
                    fc = get_struct_member_fc(refinfo, &raw mut (*attr).tdescAlias);
                }
                _ => {
                    WINE_FIXME!("Unhandled kind %#x.\n", (*attr).typekind as ::core::ffi::c_uint);
                    fc = FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
                }
            }

            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
        }
        _ => {
            if get_basetype(typeinfo, tdesc) != 0 {
                return FC_STRUCT as ::core::ffi::c_uchar;
            } else {
                return FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
            }
        }
    }

    return fc;
}

unsafe extern "C" fn get_struct_fc(typeinfo: *mut ITypeInfo, attr: *mut TYPEATTR) -> ::core::ffi::c_uchar {
    let mut fc: ::core::ffi::c_uchar = FC_STRUCT as ::core::ffi::c_uchar;
    let mut member_fc: ::core::ffi::c_uchar;
    let mut desc: *mut VARDESC = ::core::ptr::null_mut::<VARDESC>();
    let mut i: WORD;

    i = 0 as WORD;
    while (i as ::core::ffi::c_int) < (*attr).cVars as ::core::ffi::c_int {
        ITypeInfo_GetVarDesc(typeinfo, i as UINT, core::ptr::addr_of_mut!(desc));

        member_fc = get_struct_member_fc(typeinfo, core::ptr::addr_of_mut!((*desc).elemdescVar.tdesc));
        if member_fc as ::core::ffi::c_int == FC_BOGUS_STRUCT as ::core::ffi::c_int {
            fc = FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
        } else if member_fc as ::core::ffi::c_int == FC_PSTRUCT as ::core::ffi::c_int
            && fc as ::core::ffi::c_int != FC_BOGUS_STRUCT as ::core::ffi::c_int
        {
            fc = FC_PSTRUCT as ::core::ffi::c_uchar;
        }

        ITypeInfo_ReleaseVarDesc(typeinfo, desc);
        i = i.wrapping_add(1);
    }

    return fc;
}

unsafe extern "C" fn get_array_fc(
    mut typeinfo: *mut ITypeInfo,
    mut desc: *mut TYPEDESC,
) -> ::core::ffi::c_uchar {
    match ((*desc).vt as ::core::ffi::c_int) as u32 {
        VT_CY => {
            return FC_LGFARRAY as ::core::ffi::c_int as ::core::ffi::c_uchar;
        }
        VT_CARRAY => {
            return get_array_fc(
                typeinfo,
                core::ptr::addr_of_mut!((*(*desc).__bindgen_anon_1.lpadesc).tdescElem),
            );
        }
        VT_USERDEFINED => {
            let mut refinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
            let mut attr: *mut TYPEATTR = core::ptr::null_mut::<TYPEATTR>();
            let mut fc: ::core::ffi::c_uchar = 0;
            ITypeInfo_GetRefTypeInfo(
                typeinfo,
                (*desc).__bindgen_anon_1.hreftype,
                core::ptr::addr_of_mut!(refinfo),
            );
            ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));
            if (*attr).typekind as ::core::ffi::c_uint
                == TKIND_ENUM as ::core::ffi::c_uint
            {
                fc = FC_LGFARRAY as ::core::ffi::c_int as ::core::ffi::c_uchar;
            } else if (*attr).typekind as ::core::ffi::c_uint
                == TKIND_RECORD as ::core::ffi::c_uint
                && get_struct_fc(refinfo, attr) as ::core::ffi::c_int
                    == FC_STRUCT as ::core::ffi::c_int
            {
                fc = FC_LGFARRAY as ::core::ffi::c_int as ::core::ffi::c_uchar;
            } else if (*attr).typekind as ::core::ffi::c_uint
                == TKIND_ALIAS as ::core::ffi::c_uint
            {
                fc = get_array_fc(
                    refinfo,
                    core::ptr::addr_of_mut!((*attr).tdescAlias),
                );
            } else {
                fc = FC_BOGUS_ARRAY as ::core::ffi::c_int as ::core::ffi::c_uchar;
            }
            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
            return fc;
        }
        _ => {
            return (if get_basetype(typeinfo, desc) as ::core::ffi::c_int != 0 {
                FC_LGFARRAY as ::core::ffi::c_int
            } else {
                FC_BOGUS_ARRAY as ::core::ffi::c_int
            }) as ::core::ffi::c_uchar;
        }
    }
}

unsafe extern "C" fn type_is_non_iface_pointer(typeinfo: *mut ITypeInfo, desc: *mut TYPEDESC) -> BOOL {
    if ((*desc).vt) as u32 == VT_PTR {
        return (type_pointer_is_iface(typeinfo, (*desc).__bindgen_anon_1.lptdesc as *mut TYPEDESC) == 0) as BOOL;
    } else if ((*desc).vt) as u32 == VT_USERDEFINED {
        let mut refinfo: *mut ITypeInfo = core::ptr::null_mut();
        let mut attr: *mut TYPEATTR = core::ptr::null_mut();
        let mut ret: BOOL = 0;

        ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, core::ptr::addr_of_mut!(refinfo));
        ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));

        if (*attr).typekind == TKIND_ALIAS {
            ret = type_is_non_iface_pointer(refinfo, core::ptr::addr_of_mut!((*attr).tdescAlias));
        } else {
            ret = (FALSE) as BOOL;
        }

        ITypeInfo_ReleaseTypeAttr(refinfo, attr);
        ITypeInfo_Release(refinfo);

        return ret;
    } else {
        return (FALSE) as BOOL;
    }
}

unsafe extern "C" fn write_struct_members(
    typeinfo: *mut ITypeInfo,
    str: *mut u8,
    len: *mut size_t,
    attr: *mut TYPEATTR,
) {
    let mut struct_offset: u32 = 0 as u32;
    let mut basetype: u8;
    let mut tdesc: *mut TYPEDESC;
    let mut desc: *mut VARDESC = core::ptr::null_mut();
    let mut i: WORD = 0 as WORD;

    while i < (*attr).cVars {
        ITypeInfo_GetVarDesc(typeinfo, i as UINT, core::ptr::addr_of_mut!(desc));
        tdesc = core::ptr::addr_of_mut!((*desc).elemdescVar.tdesc);

        if struct_offset as ULONG != (*desc).__bindgen_anon_1.oInst {
            if !str.is_null() {
                let v: ULONG = (FC_STRUCTPAD1 as ULONG)
                    .wrapping_add((*desc).__bindgen_anon_1.oInst)
                    .wrapping_sub(struct_offset as ULONG)
                    .wrapping_sub(1 as ULONG);
                *str.add(*len) = v as u8;
            }
            *len = (*len).wrapping_add(1);
        }
        struct_offset = (*desc).__bindgen_anon_1.oInst.wrapping_add(
            type_memsize(typeinfo, tdesc, core::ptr::null_mut()) as ULONG,
        ) as u32;

        basetype = get_basetype(typeinfo, tdesc);
        if basetype != 0 {
            if !str.is_null() {
                *str.add(*len) = basetype;
            }
            *len = (*len).wrapping_add(1);
        } else if type_is_non_iface_pointer(typeinfo, tdesc) != 0 {
            if !str.is_null() {
                *str.add(*len) = FC_POINTER as u8;
            }
            *len = (*len).wrapping_add(1);
        } else {
            if !str.is_null() {
                *str.add(*len) = FC_EMBEDDED_COMPLEX as u8;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.add(*len) = 0 as u8;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                (str.add(*len) as *mut i16).write_unaligned(0 as i16);
            }
            *len = (*len).wrapping_add(2);
        }

        ITypeInfo_ReleaseVarDesc(typeinfo, desc);
        i = i.wrapping_add(1);
    }
    if (*len & (1 as size_t)) == 0 {
        if !str.is_null() {
            *str.add(*len) = FC_PAD as u8;
        }
        *len = (*len).wrapping_add(1);
    }
    if !str.is_null() {
        *str.add(*len) = FC_END as u8;
    }
    *len = (*len).wrapping_add(1);
}

unsafe extern "C" fn write_simple_struct_tfs(
    typeinfo: *mut ITypeInfo,
    str: *mut u8,
    len: *mut size_t,
    attr: *mut TYPEATTR,
) {
    write_struct_members(typeinfo, str, len, attr);
}

unsafe extern "C" fn type_needs_pointer_deref(
    mut typeinfo: *mut ITypeInfo,
    mut desc: *mut TYPEDESC,
) -> BOOL {
    if (*desc).vt as ::core::ffi::c_int == VT_PTR as ::core::ffi::c_int
        || (*desc).vt as ::core::ffi::c_int == VT_UNKNOWN as ::core::ffi::c_int
        || (*desc).vt as ::core::ffi::c_int == VT_DISPATCH as ::core::ffi::c_int
    {
        return (TRUE) as BOOL;
    } else if (*desc).vt as ::core::ffi::c_int == VT_USERDEFINED as ::core::ffi::c_int {
        let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
        let mut ret: BOOL = (FALSE) as BOOL;
        let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
        ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, &raw mut refinfo);
        ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);
        if (*attr).typekind as ::core::ffi::c_uint
            == TKIND_ALIAS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            ret = type_needs_pointer_deref(refinfo, &raw mut (*attr).tdescAlias);
        }
        ITypeInfo_ReleaseTypeAttr(refinfo, attr);
        ITypeInfo_Release(refinfo);
        return ret;
    } else {
        return (FALSE) as BOOL;
    };
}

unsafe extern "C" fn write_complex_struct_pointer_layout(
    typeinfo: *mut ITypeInfo,
    desc: *mut TYPEDESC,
    str: *mut u8,
    len: *mut size_t,
) {
    let mut basetype: u8 = 0;
    if (*desc).vt as i32 == VT_PTR as i32
        && type_pointer_is_iface(typeinfo, (*desc).__bindgen_anon_1.lptdesc as *mut TYPEDESC) == 0
    {
        if !str.is_null() {
            *str.offset(*len as isize) = FC_UP as u8;
        }
        *len = (*len).wrapping_add(1);
        basetype = get_basetype(typeinfo, (*desc).__bindgen_anon_1.lptdesc as *mut TYPEDESC);
        if basetype != 0 {
            if !str.is_null() {
                *str.offset(*len as isize) = FC_SIMPLE_POINTER as u8;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.offset(*len as isize) = basetype;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.offset(*len as isize) = FC_PAD as u8;
            }
            *len = (*len).wrapping_add(1);
        } else {
            if type_needs_pointer_deref(typeinfo, (*desc).__bindgen_anon_1.lptdesc as *mut TYPEDESC) != 0 {
                if !str.is_null() {
                    *str.offset(*len as isize) = FC_POINTER_DEREF as u8;
                }
                *len = (*len).wrapping_add(1);
            } else {
                if !str.is_null() {
                    *str.offset(*len as isize) = 0 as u8;
                }
                *len = (*len).wrapping_add(1);
            }
            if !str.is_null() {
                *(str.offset(*len as isize) as *mut i16) = 0 as i16;
            }
            *len = (*len).wrapping_add(2);
        }
    } else if (*desc).vt as i32 == VT_USERDEFINED as i32 {
        let mut refinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
        let mut attr: *mut TYPEATTR = core::ptr::null_mut::<TYPEATTR>();

        ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, core::ptr::addr_of_mut!(refinfo));
        ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));

        if (*attr).typekind as u32 == TKIND_ALIAS as u32 {
            write_complex_struct_pointer_layout(
                refinfo,
                core::ptr::addr_of_mut!((*attr).tdescAlias),
                str,
                len,
            );
        }

        ITypeInfo_ReleaseTypeAttr(refinfo, attr);
        ITypeInfo_Release(refinfo);
    }
}

unsafe extern "C" fn write_complex_struct_pointer_ref(
    typeinfo: *mut ITypeInfo,
    desc: *mut TYPEDESC,
    str: *mut u8,
    len: *mut size_t,
) -> size_t {
    if ((*desc).vt as ::core::ffi::c_int) as u32 == VT_PTR
        && type_pointer_is_iface(typeinfo, (*desc).__bindgen_anon_1.lptdesc) == 0
        && get_basetype(typeinfo, (*desc).__bindgen_anon_1.lptdesc) == 0
    {
        return write_type_tfs(
            typeinfo,
            str,
            len,
            (*desc).__bindgen_anon_1.lptdesc,
            (FALSE) as BOOL,
            (FALSE) as BOOL,
        );
    } else if ((*desc).vt as ::core::ffi::c_int) as u32 == VT_USERDEFINED {
        let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
        let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
        let mut ret: size_t = 0;

        ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, core::ptr::addr_of_mut!(refinfo));
        ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));

        if ((*attr).typekind as ::core::ffi::c_int) as u32 == TKIND_ALIAS {
            ret = write_complex_struct_pointer_ref(
                refinfo,
                core::ptr::addr_of_mut!((*attr).tdescAlias),
                str,
                len,
            );
        }

        ITypeInfo_ReleaseTypeAttr(refinfo, attr);
        ITypeInfo_Release(refinfo);

        return ret;
    }

    return 0;
}

unsafe extern "C" fn write_complex_struct_tfs(typeinfo: *mut ITypeInfo, str: *mut u8, len: *mut size_t, attr: *mut TYPEATTR) {
    let mut pointer_layout_offset: size_t = 0;
    let mut pointer_layout: size_t = 0;
    let mut member_layout: size_t = 0;
    let mut ref_0: size_t = 0;
    let mut struct_offset: u32 = 0;
    let mut tdesc: *mut TYPEDESC = core::ptr::null_mut();
    let mut desc: *mut VARDESC = core::ptr::null_mut();
    let mut i: WORD = 0;

    WRITE_SHORT!(str, *len, 0);  /* conformant array description */
    pointer_layout_offset = *len;
    WRITE_SHORT!(str, *len, 0);  /* pointer layout; will be filled in later */
    member_layout = *len;

    /* First pass: write the struct members and pointer layout, but do not yet
     * write the offsets for embedded complexes and pointer refs. These must be
     * handled after we write the whole struct description, since it must be
     * contiguous. */

    write_struct_members(typeinfo, str, len, attr);

    pointer_layout = *len;
    if !str.is_null() {
        *(str.add(pointer_layout_offset as usize) as *mut i16) = (pointer_layout.wrapping_sub(pointer_layout_offset)) as i16;
    }

    i = 0;
    while (i as i32) < (*attr).cVars as i32 {
        ITypeInfo_GetVarDesc(typeinfo, i as UINT, core::ptr::addr_of_mut!(desc));
        write_complex_struct_pointer_layout(typeinfo, core::ptr::addr_of_mut!((*desc).elemdescVar.tdesc), str, len);
        ITypeInfo_ReleaseVarDesc(typeinfo, desc);
        i = i.wrapping_add(1);
    }

    /* Second pass: write types for embedded complexes and non-simple pointers. */

    struct_offset = 0;

    i = 0;
    while (i as i32) < (*attr).cVars as i32 {
        ITypeInfo_GetVarDesc(typeinfo, i as UINT, core::ptr::addr_of_mut!(desc));
        tdesc = core::ptr::addr_of_mut!((*desc).elemdescVar.tdesc);

        if struct_offset as ULONG != (*desc).__bindgen_anon_1.oInst {
            member_layout = member_layout.wrapping_add(1); /* alignment directive */
        }
        struct_offset = (*desc).__bindgen_anon_1.oInst.wrapping_add(
            type_memsize(typeinfo, tdesc, core::ptr::null_mut::<u32>()) as ULONG,
        ) as u32;

        if get_basetype(typeinfo, tdesc) != 0 {
            member_layout = member_layout.wrapping_add(1);
        } else if type_is_non_iface_pointer(typeinfo, tdesc) != 0 {
            member_layout = member_layout.wrapping_add(1);
            ref_0 = write_complex_struct_pointer_ref(typeinfo, tdesc, str, len);
            if ref_0 != 0 {
                if !str.is_null() {
                    *(str.add((pointer_layout + 2) as usize) as *mut i16) =
                        (ref_0.wrapping_sub(pointer_layout + 2)) as i16;
                }
            }
            pointer_layout = pointer_layout.wrapping_add(4);
        } else {
            ref_0 = write_type_tfs(typeinfo, str, len, tdesc, (FALSE) as BOOL, (FALSE) as BOOL);
            if !str.is_null() {
                *(str.add((member_layout + 2) as usize) as *mut i16) =
                    (ref_0.wrapping_sub(member_layout + 2)) as i16;
            }
            member_layout = member_layout.wrapping_add(4);
        }

        ITypeInfo_ReleaseVarDesc(typeinfo, desc);
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn write_struct_tfs(
    mut typeinfo: *mut ITypeInfo,
    mut str: *mut ::core::ffi::c_uchar,
    mut len: *mut size_t,
    mut attr: *mut TYPEATTR,
) -> size_t {
    let mut fc: ::core::ffi::c_uchar = get_struct_fc(typeinfo, attr);
    let mut off: size_t = *len;

    /* For the sake of simplicity, write pointer structs as complex structs. */
    if fc == FC_PSTRUCT as ::core::ffi::c_uchar {
        fc = FC_BOGUS_STRUCT as ::core::ffi::c_uchar;
    }

    if !str.is_null() {
        *str.offset(*len as isize) = fc;
    }
    *len = (*len).wrapping_add(1);

    if !str.is_null() {
        *str.offset(*len as isize) = ((*attr).cbAlignment as ::core::ffi::c_int
            - 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    }
    *len = (*len).wrapping_add(1);

    if !str.is_null() {
        *(str.offset(*len as isize) as *mut ::core::ffi::c_short) =
            (*attr).cbSizeInstance as ::core::ffi::c_short;
    }
    *len = (*len).wrapping_add(2 as size_t);

    if fc == FC_STRUCT as ::core::ffi::c_uchar {
        write_simple_struct_tfs(typeinfo, str, len, attr);
    } else if fc == FC_BOGUS_STRUCT as ::core::ffi::c_uchar {
        write_complex_struct_tfs(typeinfo, str, len, attr);
    }

    return off;
}

unsafe extern "C" fn write_array_tfs(typeinfo: *mut ITypeInfo, str: *mut ::core::ffi::c_uchar, len: *mut size_t, desc: *mut ARRAYDESC) -> size_t {
    let fc: ::core::ffi::c_uchar = get_array_fc(typeinfo, core::ptr::addr_of_mut!((*desc).tdescElem));
    let mut basetype: ::core::ffi::c_uchar;
    let mut ref_0: size_t = 0;
    let off: size_t;
    let mut size: ULONG = 1;
    let mut i: USHORT;

    basetype = get_basetype(typeinfo, core::ptr::addr_of_mut!((*desc).tdescElem));
    if basetype == 0 {
        ref_0 = write_type_tfs(typeinfo, str, len, core::ptr::addr_of_mut!((*desc).tdescElem), (FALSE) as BOOL, (FALSE) as BOOL);
    }

    /* In theory arrays should be nested, but there's no reason not to marshal
     * [x][y] as [x*y]. */
    i = 0;
    while (i as ::core::ffi::c_int) < (*desc).cDims as ::core::ffi::c_int {
        size = size.wrapping_mul((*core::ptr::addr_of!((*desc).rgbounds[0]).add(i as usize)).cElements);
        i += 1;
    }

    off = *len;

    WRITE_CHAR!(str, *len, fc);
    WRITE_CHAR!(str, *len, 0);
    if (fc) as u32 == FC_BOGUS_ARRAY
    {
        WRITE_SHORT!(str, *len, size);
        WRITE_INT!(str, *len, 0xffffffffu32 as i32); /* conformance */
        WRITE_SHORT!(str, *len, 0);
        WRITE_INT!(str, *len, 0xffffffffu32 as i32); /* variance */
        WRITE_SHORT!(str, *len, 0);
    }
    else
    {
        size *= type_memsize(typeinfo, core::ptr::addr_of_mut!((*desc).tdescElem), core::ptr::null_mut());
        WRITE_INT!(str, *len, size);
    }

    if basetype != 0 {
        WRITE_CHAR!(str, *len, basetype);
    }
    else
    {
        WRITE_CHAR! (str, *len, (FC_EMBEDDED_COMPLEX) as u8);
        WRITE_CHAR! (str, *len, 0);
        WRITE_SHORT!(str, *len, ref_0.wrapping_sub(*len));
        WRITE_CHAR! (str, *len, (FC_PAD) as u8);
    }
    WRITE_CHAR!(str, *len, (FC_END) as u8);

    return off;
}

unsafe extern "C" fn write_ip_tfs(
    str: *mut u8,
    len: *mut size_t,
    iid: *const GUID,
) -> size_t {
    let off: size_t = *len;

    if !str.is_null() {
        *str.offset(*len as isize) = FC_IP as u8;
        *str.offset((*len + 1) as isize) = FC_CONSTANT_IID as u8;
        memcpy(
            str.offset((*len + 2) as isize) as *mut core::ffi::c_void,
            iid as *const core::ffi::c_void,
            core::mem::size_of::<GUID>() as size_t,
        );
    }
    *len += 2 + core::mem::size_of::<GUID>() as size_t;

    return off;
}

unsafe extern "C" fn get_default_iface(mut typeinfo: *mut ITypeInfo, mut count: WORD, mut iid: *mut GUID) {
    let mut refinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut reftype: HREFTYPE = 0;
    let mut attr: *mut TYPEATTR = core::ptr::null_mut();
    let mut flags: i32 = 0;
    let mut i: i32 = 0;
    i = 0 as i32;
    while i < count as i32 {
        ITypeInfo_GetImplTypeFlags(typeinfo, i as UINT, &raw mut flags);
        if (flags & (IMPLTYPEFLAG_FDEFAULT as i32)) != 0 {
            break;
        }
        i += 1;
    }
    /* If no interface was explicitly marked default, choose the first one. */
    if i == count as i32 {
        i = 0 as i32;
    }
    ITypeInfo_GetRefTypeOfImplType(typeinfo, i as UINT, &raw mut reftype);
    ITypeInfo_GetRefTypeInfo(typeinfo, reftype, &raw mut refinfo);
    ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);
    *iid = (*attr).guid;
    ITypeInfo_ReleaseTypeAttr(refinfo, attr);
    ITypeInfo_Release(refinfo);
}

unsafe extern "C" fn write_pointer_tfs(
    typeinfo: *mut ITypeInfo,
    str: *mut ::core::ffi::c_uchar,
    len: *mut size_t,
    desc: *mut TYPEDESC,
    toplevel: BOOL,
    onstack: BOOL,
) -> size_t {
    let mut basetype: ::core::ffi::c_uchar = 0;
    let mut flags: ::core::ffi::c_uchar = 0 as ::core::ffi::c_uchar;
    let mut ref_0: size_t = 0;
    let mut off: size_t = *len;
    let mut refinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut attr: *mut TYPEATTR = core::ptr::null_mut::<TYPEATTR>();
    let mut guid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    if (*desc).vt as ::core::ffi::c_int == VT_USERDEFINED as ::core::ffi::c_int {
        ITypeInfo_GetRefTypeInfo(
            typeinfo,
            (*desc).__bindgen_anon_1.hreftype,
            core::ptr::addr_of_mut!(refinfo),
        );
        ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));

        match (*attr).typekind as ::core::ffi::c_uint {
            TKIND_ENUM => {
                assert!(toplevel == 0); /* toplevel base-type pointers should use IsSimpleRef */
                if !str.is_null() {
                    *str.offset(*len as isize) = FC_UP as ::core::ffi::c_uchar;
                }
                *len = (*len).wrapping_add(1);
                if !str.is_null() {
                    *str.offset(*len as isize) = FC_SIMPLE_POINTER as ::core::ffi::c_uchar;
                }
                *len = (*len).wrapping_add(1);
                if !str.is_null() {
                    *str.offset(*len as isize) = FC_ENUM32 as ::core::ffi::c_uchar;
                }
                *len = (*len).wrapping_add(1);
                if !str.is_null() {
                    *str.offset(*len as isize) = FC_PAD as ::core::ffi::c_uchar;
                }
                *len = (*len).wrapping_add(1);
            }
            TKIND_RECORD => {
                assert!(toplevel == 0); /* toplevel struct pointers should use IsSimpleRef */
                ref_0 = write_struct_tfs(refinfo, str, len, attr);
                off = *len;
                if !str.is_null() {
                    *str.offset(*len as isize) = FC_UP as ::core::ffi::c_uchar;
                }
                *len = (*len).wrapping_add(1);
                if !str.is_null() {
                    *str.offset(*len as isize) = 0 as ::core::ffi::c_uchar;
                }
                *len = (*len).wrapping_add(1);
                if !str.is_null() {
                    *(str.offset(*len as isize) as *mut ::core::ffi::c_short) =
                        ref_0.wrapping_sub(*len) as ::core::ffi::c_short;
                }
                *len = (*len).wrapping_add(2 as size_t);
            }
            TKIND_INTERFACE | TKIND_DISPATCH => {
                write_ip_tfs(str, len, core::ptr::addr_of_mut!((*attr).guid));
            }
            TKIND_COCLASS => {
                get_default_iface(
                    refinfo,
                    (*attr).cImplTypes,
                    core::ptr::addr_of_mut!(guid),
                );
                write_ip_tfs(str, len, core::ptr::addr_of_mut!(guid));
            }
            TKIND_ALIAS => {
                off = write_pointer_tfs(
                    refinfo,
                    str,
                    len,
                    core::ptr::addr_of_mut!((*attr).tdescAlias),
                    toplevel,
                    onstack,
                );
            }
            _ => {
                FIXME!("unhandled kind %#x\n", (*attr).typekind as ::core::ffi::c_uint);
                if !str.is_null() {
                    *(str.offset(*len as isize) as *mut ::core::ffi::c_short) =
                        0 as ::core::ffi::c_short;
                }
                *len = (*len).wrapping_add(2 as size_t);
            }
        }

        ITypeInfo_ReleaseTypeAttr(refinfo, attr);
        ITypeInfo_Release(refinfo);
    } else {
        basetype = get_basetype(typeinfo, desc);
        if basetype != 0 {
            assert!(toplevel == 0); /* toplevel base-type pointers should use IsSimpleRef */
            if !str.is_null() {
                *str.offset(*len as isize) = FC_UP as ::core::ffi::c_uchar;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.offset(*len as isize) = FC_SIMPLE_POINTER as ::core::ffi::c_uchar;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.offset(*len as isize) = basetype;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.offset(*len as isize) = FC_PAD as ::core::ffi::c_uchar;
            }
            *len = (*len).wrapping_add(1);
        } else {
            ref_0 = write_type_tfs(
                typeinfo,
                str,
                len,
                desc,
                (FALSE) as BOOL,
                (FALSE) as BOOL,
            );

            if onstack != 0 {
                flags = (flags as ::core::ffi::c_int
                    | FC_ALLOCED_ON_STACK as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            }
            if (*desc).vt as ::core::ffi::c_int == VT_PTR as ::core::ffi::c_int
                || (*desc).vt as ::core::ffi::c_int == VT_UNKNOWN as ::core::ffi::c_int
                || (*desc).vt as ::core::ffi::c_int == VT_DISPATCH as ::core::ffi::c_int
            {
                flags = (flags as ::core::ffi::c_int
                    | FC_POINTER_DEREF as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            }

            off = *len;

            if !str.is_null() {
                *str.offset(*len as isize) = (if toplevel != 0 {
                    FC_RP as ::core::ffi::c_int
                } else {
                    FC_UP as ::core::ffi::c_int
                }) as ::core::ffi::c_uchar;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *str.offset(*len as isize) = flags;
            }
            *len = (*len).wrapping_add(1);
            if !str.is_null() {
                *(str.offset(*len as isize) as *mut ::core::ffi::c_short) =
                    ref_0.wrapping_sub(*len) as ::core::ffi::c_short;
            }
            *len = (*len).wrapping_add(2 as size_t);
        }
    }

    return off;
}

unsafe extern "C" fn write_type_tfs(
    mut typeinfo: *mut ITypeInfo,
    mut str: *mut ::core::ffi::c_uchar,
    mut len: *mut size_t,
    mut desc: *mut TYPEDESC,
    mut toplevel: BOOL,
    mut onstack: BOOL,
) -> size_t {
    let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
    let mut off: size_t = 0;
    let mut guid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };

    TRACE!(
        "vt %d%s\n",
        (*desc).vt as ::core::ffi::c_int,
        if toplevel != 0 { " (toplevel)" } else { "" }
    );

    off = write_oleaut_tfs((*desc).vt) as size_t;
    if off != 0 {
        return off;
    }

    match ((*desc).vt as ::core::ffi::c_int) as u32 {
        VT_PTR => {
            return write_pointer_tfs(
                typeinfo,
                str,
                len,
                (*desc).__bindgen_anon_1.lptdesc as *mut TYPEDESC,
                toplevel,
                onstack,
            );
        }
        VT_CARRAY => {
            return write_array_tfs(
                typeinfo,
                str,
                len,
                (*desc).__bindgen_anon_1.lpadesc as *mut ARRAYDESC,
            );
        }
        VT_USERDEFINED => {
            ITypeInfo_GetRefTypeInfo(typeinfo, (*desc).__bindgen_anon_1.hreftype, &raw mut refinfo);
            ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);

            match (*attr).typekind as ::core::ffi::c_uint {
                TKIND_RECORD => {
                    off = write_struct_tfs(refinfo, str, len, attr);
                }
                TKIND_INTERFACE | TKIND_DISPATCH => {
                    /* These are treated as if they were interface pointers. */
                    off = *len;
                    write_ip_tfs(str, len, &raw mut (*attr).guid);
                }
                TKIND_COCLASS => {
                    off = *len;
                    get_default_iface(refinfo, (*attr).cImplTypes, &raw mut guid);
                    write_ip_tfs(str, len, &raw mut guid);
                }
                TKIND_ALIAS => {
                    off = write_type_tfs(
                        refinfo,
                        str,
                        len,
                        &raw mut (*attr).tdescAlias,
                        toplevel,
                        onstack,
                    );
                }
                _ => {
                    FIXME!("unhandled kind %u\n", (*attr).typekind as ::core::ffi::c_uint);
                    off = *len;
                    if !str.is_null() {
                        *(str.offset(*len as isize) as *mut ::core::ffi::c_short) =
                            0 as ::core::ffi::c_short;
                    }
                    *len = (*len).wrapping_add(2 as size_t);
                }
            }

            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
        }
        _ => {
            /* base types are always embedded directly */
            assert!((((get_basetype(typeinfo, desc) == 0) as ::core::ffi::c_int) != 0));
            off = *len;
            if !str.is_null() {
                *(str.offset(*len as isize) as *mut ::core::ffi::c_short) =
                    0 as ::core::ffi::c_short;
            }
            *len = (*len).wrapping_add(2 as size_t);
        }
    }

    return off;
}

unsafe extern "C" fn get_stack_size(typeinfo: *mut ITypeInfo, desc: *mut TYPEDESC, align: *mut ::core::ffi::c_uint, by_value: *mut ::core::ffi::c_int) -> ::core::ffi::c_uint {
    let mut size: ::core::ffi::c_uint;
    *align = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint;
    size = *align;
    let mut byval: ::core::ffi::c_int = 1 as ::core::ffi::c_int;

    match ((*desc).vt as ::core::ffi::c_int) as u32 {
        VT_R8 | VT_I8 | VT_UI8 | VT_DATE => {
            size = 8 as ::core::ffi::c_uint;
        }
        #[cfg(target_arch = "arm")]
        VT_R4 => {
            *align = 8 as ::core::ffi::c_uint;
            size = 8 as ::core::ffi::c_uint;
        }
        VT_PTR | VT_UNKNOWN | VT_DISPATCH | VT_CARRAY => {
            byval = 0 as ::core::ffi::c_int;
        }
        VT_VARIANT | VT_USERDEFINED => {
            size = type_memsize(typeinfo, desc, align);
        }
        _ => {}
    }

    if cfg!(target_arch = "x86") {
        *align = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint;
    }
    if byval != 0 {
        if cfg!(target_arch = "x86_64") {
            byval = (size == 1 as ::core::ffi::c_uint
                || size == 2 as ::core::ffi::c_uint
                || size == 4 as ::core::ffi::c_uint
                || size == 8 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        } else if cfg!(target_arch = "aarch64") {
            byval = (size <= 16 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        }
    }
    if byval == 0 {
        *align = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint;
        size = *align;
    } else if (*align as usize) < ::core::mem::size_of::<*mut ::core::ffi::c_void>() {
        *align = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint;
    }
    if !by_value.is_null() {
        *by_value = byval;
    }
    return ROUND_SIZE!(size, *align);
}

unsafe extern "C" fn get_param_pointer_info(
    mut typeinfo: *mut ITypeInfo,
    mut tdesc: *mut TYPEDESC,
    mut is_in: ::core::ffi::c_int,
    mut is_out: ::core::ffi::c_int,
    mut server_size: *mut ::core::ffi::c_ushort,
    mut flags: *mut ::core::ffi::c_ushort,
    mut basetype: *mut ::core::ffi::c_uchar,
    mut tfs_tdesc: *mut *mut TYPEDESC,
) -> HRESULT {
    let mut refinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = S_OK;
    let mut attr: *mut TYPEATTR = core::ptr::null_mut::<TYPEATTR>();
    match ((*tdesc).vt as ::core::ffi::c_int) as u32 {
        VT_UNKNOWN | VT_DISPATCH => {
            *flags = (*flags as ::core::ffi::c_int | MustFree as ::core::ffi::c_int)
                as ::core::ffi::c_ushort;
            if is_in != 0 && is_out != 0 {
                *server_size =
                    core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_ushort;
            }
        }
        VT_PTR => {
            *flags = (*flags as ::core::ffi::c_int | MustFree as ::core::ffi::c_int)
                as ::core::ffi::c_ushort;
            if type_pointer_is_iface(typeinfo, (*tdesc).__bindgen_anon_1.lptdesc as *mut TYPEDESC)
                != 0
            {
                if is_in != 0 && is_out != 0 {
                    *server_size =
                        core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_ushort;
                }
            } else {
                *server_size =
                    core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_ushort;
            }
        }
        VT_CARRAY => {
            *flags = (*flags as ::core::ffi::c_int
                | (IsSimpleRef as ::core::ffi::c_int | MustFree as ::core::ffi::c_int))
                as ::core::ffi::c_ushort;
            *server_size = type_memsize(
                typeinfo,
                tdesc,
                core::ptr::null_mut::<::core::ffi::c_uint>(),
            ) as ::core::ffi::c_ushort;
            *tfs_tdesc = tdesc;
        }
        VT_USERDEFINED => {
            ITypeInfo_GetRefTypeInfo(
                typeinfo,
                (*tdesc).__bindgen_anon_1.hreftype,
                core::ptr::addr_of_mut!(refinfo),
            );
            ITypeInfo_GetTypeAttr(refinfo, core::ptr::addr_of_mut!(attr));

            match (*attr).typekind as ::core::ffi::c_uint {
                TKIND_ENUM => {
                    *flags = (*flags as ::core::ffi::c_int
                        | (IsSimpleRef as ::core::ffi::c_int | IsBasetype as ::core::ffi::c_int))
                        as ::core::ffi::c_ushort;
                    if is_in == 0 && is_out != 0 {
                        *server_size = core::mem::size_of::<*mut ::core::ffi::c_void>()
                            as ::core::ffi::c_ushort;
                    }
                    *basetype = FC_ENUM32 as ::core::ffi::c_int as ::core::ffi::c_uchar;
                }
                TKIND_RECORD => {
                    *flags = (*flags as ::core::ffi::c_int
                        | (IsSimpleRef as ::core::ffi::c_int | MustFree as ::core::ffi::c_int))
                        as ::core::ffi::c_ushort;
                    if is_in == 0 && is_out != 0 {
                        *server_size = (*attr).cbSizeInstance as ::core::ffi::c_ushort;
                    }
                    *tfs_tdesc = tdesc;
                }
                TKIND_INTERFACE | TKIND_DISPATCH | TKIND_COCLASS => {
                    *flags = (*flags as ::core::ffi::c_int | MustFree as ::core::ffi::c_int)
                        as ::core::ffi::c_ushort;
                }
                TKIND_ALIAS => {
                    hr = get_param_pointer_info(
                        refinfo,
                        core::ptr::addr_of_mut!((*attr).tdescAlias),
                        is_in,
                        is_out,
                        server_size,
                        flags,
                        basetype,
                        tfs_tdesc,
                    );
                }
                _ => {
                    FIXME!("unhandled kind %#x\n", (*attr).typekind as ::core::ffi::c_uint);
                    hr = E_NOTIMPL;
                }
            }

            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
        }
        _ => {
            *flags = (*flags as ::core::ffi::c_int | IsSimpleRef as ::core::ffi::c_int)
                as ::core::ffi::c_ushort;
            *tfs_tdesc = tdesc;
            if is_in == 0 && is_out != 0 {
                *server_size = type_memsize(
                    typeinfo,
                    tdesc,
                    core::ptr::null_mut::<::core::ffi::c_uint>(),
                ) as ::core::ffi::c_ushort;
            }
            *basetype = get_basetype(typeinfo, tdesc);
            if *basetype != 0 {
                *flags = (*flags as ::core::ffi::c_int | IsBasetype as ::core::ffi::c_int)
                    as ::core::ffi::c_ushort;
            } else {
                *flags = (*flags as ::core::ffi::c_int | MustFree as ::core::ffi::c_int)
                    as ::core::ffi::c_ushort;
            }
        }
    }
    return hr;
}

unsafe extern "C" fn get_param_info(
    mut typeinfo: *mut ITypeInfo,
    mut tdesc: *mut TYPEDESC,
    mut is_in: ::core::ffi::c_int,
    mut is_out: ::core::ffi::c_int,
    mut by_val: ::core::ffi::c_int,
    mut server_size: *mut ::core::ffi::c_ushort,
    mut flags: *mut ::core::ffi::c_ushort,
    mut basetype: *mut ::core::ffi::c_uchar,
    mut tfs_tdesc: *mut *mut TYPEDESC,
) -> HRESULT {
    let mut refinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = S_OK;
    let mut attr: *mut TYPEATTR = ::core::ptr::null_mut::<TYPEATTR>();
    *server_size = 0 as ::core::ffi::c_ushort;
    *flags = MustSize;
    *basetype = 0 as ::core::ffi::c_uchar;
    *tfs_tdesc = tdesc;
    WINE_TRACE!("vt %u\n", (*tdesc).vt as ::core::ffi::c_int);
    match ((*tdesc).vt as ::core::ffi::c_int) as u32 {
        VT_VARIANT | VT_BSTR | VT_SAFEARRAY | VT_CY => {
            *flags = (*flags as ::core::ffi::c_int
                | ((if by_val != 0 {
                    IsByValue as ::core::ffi::c_int
                } else {
                    IsSimpleRef as ::core::ffi::c_int
                }) | MustFree as ::core::ffi::c_int)) as ::core::ffi::c_ushort;
        }
        VT_UNKNOWN | VT_DISPATCH | VT_CARRAY => {
            *flags = (*flags as ::core::ffi::c_int | MustFree as ::core::ffi::c_int)
                as ::core::ffi::c_ushort;
        }
        VT_PTR => {
            return get_param_pointer_info(
                typeinfo,
                (*tdesc).__bindgen_anon_1.lptdesc as *mut TYPEDESC,
                is_in,
                is_out,
                server_size,
                flags,
                basetype,
                tfs_tdesc,
            );
        }
        VT_USERDEFINED => {
            ITypeInfo_GetRefTypeInfo(typeinfo, (*tdesc).__bindgen_anon_1.hreftype, &raw mut refinfo);
            ITypeInfo_GetTypeAttr(refinfo, &raw mut attr);
            match (*attr).typekind as ::core::ffi::c_uint {
                TKIND_ENUM => {
                    *flags = (*flags as ::core::ffi::c_int | IsBasetype as ::core::ffi::c_int)
                        as ::core::ffi::c_ushort;
                    *basetype = FC_ENUM32 as ::core::ffi::c_uchar;
                }
                TKIND_RECORD => {
                    *flags = (*flags as ::core::ffi::c_int
                        | ((if by_val != 0 {
                            IsByValue as ::core::ffi::c_int
                        } else {
                            IsSimpleRef as ::core::ffi::c_int
                        }) | MustFree as ::core::ffi::c_int))
                        as ::core::ffi::c_ushort;
                }
                TKIND_ALIAS => {
                    hr = get_param_info(
                        refinfo,
                        &raw mut (*attr).tdescAlias,
                        is_in,
                        is_out,
                        0,
                        server_size,
                        flags,
                        basetype,
                        tfs_tdesc,
                    );
                }
                TKIND_INTERFACE | TKIND_DISPATCH | TKIND_COCLASS => {
                    *flags = (*flags as ::core::ffi::c_int | MustFree as ::core::ffi::c_int)
                        as ::core::ffi::c_ushort;
                }
                _ => {
                    WINE_FIXME!("unhandled kind %#x\n", (*attr).typekind as ::core::ffi::c_uint);
                    hr = E_NOTIMPL;
                }
            }
            ITypeInfo_ReleaseTypeAttr(refinfo, attr);
            ITypeInfo_Release(refinfo);
        }
        _ => {
            *basetype = get_basetype(typeinfo, tdesc);
            if *basetype != 0 {
                *flags = (*flags as ::core::ffi::c_int | IsBasetype as ::core::ffi::c_int)
                    as ::core::ffi::c_ushort;
            } else {
                WINE_FIXME!("unhandled type %u\n", (*tdesc).vt as ::core::ffi::c_int);
                return E_NOTIMPL;
            }
        }
    }
    return hr;
}

unsafe extern "C" fn write_param_fs(
    typeinfo: *mut ITypeInfo,
    type_0: *mut ::core::ffi::c_uchar,
    typelen: *mut size_t,
    proc_0: *mut ::core::ffi::c_uchar,
    proclen: *mut size_t,
    desc: *mut ELEMDESC,
    is_return: BOOL,
    stack_offset: *mut ::core::ffi::c_ushort,
) -> HRESULT {
    let mut param_flags: USHORT = (*desc).__bindgen_anon_1.paramdesc.wParamFlags;
    let tdesc: *mut TYPEDESC = core::ptr::addr_of_mut!((*desc).tdesc);
    let mut tfs_tdesc: *mut TYPEDESC = core::ptr::null_mut::<TYPEDESC>();
    let mut server_size: ::core::ffi::c_ushort = 0;
    let mut byval: ::core::ffi::c_int = 0;
    let mut align: ::core::ffi::c_uint = 0;
    let mut stack_size: ::core::ffi::c_uint = get_stack_size(
        typeinfo,
        tdesc,
        core::ptr::addr_of_mut!(align),
        core::ptr::addr_of_mut!(byval),
    );
    let mut basetype: ::core::ffi::c_uchar = 0;
    let mut flags: ::core::ffi::c_ushort = 0;
    let mut is_in: ::core::ffi::c_int = 0;
    let mut is_out: ::core::ffi::c_int = 0;
    let mut off: size_t = 0 as size_t;
    let mut hr: HRESULT = 0;

    is_out = param_flags as ::core::ffi::c_int & (PARAMFLAG_FOUT as i32);
    is_in = ((param_flags as ::core::ffi::c_int & (PARAMFLAG_FIN as i32)) != 0
        || (is_out == 0 && is_return == 0)) as ::core::ffi::c_int;

    hr = get_param_info(
        typeinfo,
        tdesc,
        is_in,
        is_out,
        byval,
        core::ptr::addr_of_mut!(server_size),
        core::ptr::addr_of_mut!(flags),
        core::ptr::addr_of_mut!(basetype),
        core::ptr::addr_of_mut!(tfs_tdesc),
    );

    if is_in != 0 {
        flags = (flags as ::core::ffi::c_int | IsIn as ::core::ffi::c_int) as ::core::ffi::c_ushort;
    }
    if is_out != 0 {
        flags =
            (flags as ::core::ffi::c_int | IsOut as ::core::ffi::c_int) as ::core::ffi::c_ushort;
    }
    if is_return != 0 {
        flags = (flags as ::core::ffi::c_int
            | (IsOut as ::core::ffi::c_int | IsReturn as ::core::ffi::c_int))
            as ::core::ffi::c_ushort;
    }

    server_size = ((server_size as ::core::ffi::c_int + 7)
        / 8) as ::core::ffi::c_ushort;
    if server_size as ::core::ffi::c_int >= 8 {
        server_size = 0 as ::core::ffi::c_ushort;
    }
    flags = (flags as ::core::ffi::c_int
        | (server_size as ::core::ffi::c_int) << 13)
        as ::core::ffi::c_ushort;

    if basetype == 0 {
        off = write_type_tfs(
            typeinfo,
            type_0,
            typelen,
            tfs_tdesc,
            (TRUE) as BOOL,
            (server_size as ::core::ffi::c_int != 0) as ::core::ffi::c_int,
        );
    }

    if hr >= 0 {
        *stack_offset = ROUND_SIZE!(*stack_offset as ::core::ffi::c_uint, align) as ::core::ffi::c_ushort;

        WRITE_SHORT!(proc_0, *proclen, flags);
        WRITE_SHORT!(proc_0, *proclen, *stack_offset);
        WRITE_SHORT!(
            proc_0,
            *proclen,
            (if basetype as ::core::ffi::c_int != 0 {
                basetype as size_t
            } else {
                off
            }),
        );

        *stack_offset = (*stack_offset as ::core::ffi::c_uint).wrapping_add(stack_size)
            as ::core::ffi::c_ushort;
    }

    return hr;
}

unsafe extern "C" fn compress_params_array(params: *mut u8, mut count: u32) -> u32 {
    let mut i: u32;
    let mut j: u32;
    i = 0;
    while i.wrapping_add(4) <= count {
        j = 1;
        while i.wrapping_add(j) < count {
            if *params.add(i.wrapping_add(j) as usize) != *params.add(i as usize) {
                break;
            }
            j = j.wrapping_add(1);
        }
        if !(j < 4) {
            *params.add(i as usize) = 0x9d as u8;
            *params.add(i.wrapping_add(2) as usize) =
                (j & 0xff) as u8;
            *params.add(i.wrapping_add(3) as usize) =
                (j >> 8) as u8;
            memmove(
                params.add(i.wrapping_add(4) as usize) as *mut core::ffi::c_void,
                params.add(i.wrapping_add(j) as usize) as *const core::ffi::c_void,
                count.wrapping_sub(i.wrapping_add(j)) as usize,
            );
            count = count.wrapping_sub(j.wrapping_sub(4));
            i = i.wrapping_add(3);
        }
        i = i.wrapping_add(1);
    }
    return count;
}

unsafe extern "C" fn fill_params_array(
    typeinfo: *mut ITypeInfo,
    desc: *mut FUNCDESC,
    params: *mut ::core::ffi::c_uchar,
    mut count: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let pointer_size: ::core::ffi::c_uint =
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint;
    let mut reg_count: ::core::ffi::c_uint = 0;
    let mut float_count: ::core::ffi::c_uint = 0;
    let mut double_count: ::core::ffi::c_uint = 0;
    let mut stack_pos: ::core::ffi::c_uint = 0;
    let mut offset: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut size: ::core::ffi::c_uint;
    let mut pos: ::core::ffi::c_uint;
    let mut align: ::core::ffi::c_uint = core::mem::zeroed();

    memset(
        params as *mut ::core::ffi::c_void,
        0x9f as ::core::ffi::c_int, /* padding */
        count as size_t,
    );

    /* This pointer */
    let fresh_this = reg_count;
    reg_count = reg_count.wrapping_add(1);
    *params.offset(0 as isize) =
        (0x80 as ::core::ffi::c_uint).wrapping_add(fresh_this) as ::core::ffi::c_uchar;
    offset = offset.wrapping_add(pointer_size);

    while i < (*desc).cParams as ::core::ffi::c_uint {
        'body: {
            let basetype: ::core::ffi::c_uchar = get_basetype(
                typeinfo,
                ::core::ptr::addr_of_mut!((*(*desc).lprgelemdescParam.offset(i as isize)).tdesc),
            );

            size = get_stack_size(
                typeinfo,
                ::core::ptr::addr_of_mut!((*(*desc).lprgelemdescParam.offset(i as isize)).tdesc),
                ::core::ptr::addr_of_mut!(align),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
            );
            offset = ROUND_SIZE!(offset, align);
            pos = offset / pointer_size;

            if cfg!(target_arch = "aarch64") {
                'sw: {
                    match (basetype as ::core::ffi::c_int) as u32 {
                        FC_FLOAT | FC_DOUBLE => {
                            if double_count >= 8 {
                                break 'sw;
                            }
                            let fresh_d = double_count;
                            double_count = double_count.wrapping_add(1);
                            *params.offset(pos as isize) = (0x88
                                as ::core::ffi::c_uint)
                                .wrapping_add(fresh_d)
                                as ::core::ffi::c_uchar;
                            offset = offset.wrapping_add(size);
                            break 'body;
                        }
                        _ => {
                            reg_count = ROUND_SIZE!(reg_count, align / pointer_size);
                            if reg_count
                                > (8 as ::core::ffi::c_uint)
                                    .wrapping_sub(size / pointer_size)
                            {
                                break 'sw;
                            }
                            while size != 0 {
                                let fresh_r = reg_count;
                                reg_count = reg_count.wrapping_add(1);
                                let fresh_p = pos;
                                pos = pos.wrapping_add(1);
                                *params.offset(fresh_p as isize) = (0x80
                                    as ::core::ffi::c_uint)
                                    .wrapping_add(fresh_r)
                                    as ::core::ffi::c_uchar;
                                offset = offset.wrapping_add(pointer_size);
                                size = size.wrapping_sub(pointer_size);
                            }
                            break 'body;
                        }
                    }
                }
                let _ = float_count; /* unused on arm64 */
            } else {
                'sw: {
                    match (basetype as ::core::ffi::c_int) as u32 {
                        FC_FLOAT => {
                            if float_count % 2 == 0 {
                                float_count = max!(
                                    float_count,
                                    double_count.wrapping_mul(2),
                                );
                            }
                            if float_count >= 16 {
                                stack_pos = ROUND_SIZE!(stack_pos, align);
                                *params.offset(pos as isize) = (0x100
                                    as ::core::ffi::c_uint)
                                    .wrapping_sub(offset.wrapping_sub(stack_pos) / pointer_size)
                                    as ::core::ffi::c_uchar;
                                stack_pos = stack_pos.wrapping_add(size);
                            } else {
                                let fresh_f = float_count;
                                float_count = float_count.wrapping_add(1);
                                *params.offset(pos as isize) = (0x84
                                    as ::core::ffi::c_uint)
                                    .wrapping_add(fresh_f)
                                    as ::core::ffi::c_uchar;
                            }
                            offset = offset.wrapping_add(size);
                            break 'body;
                        }

                        FC_DOUBLE => {
                            double_count = max!(
                                double_count,
                                float_count.wrapping_add(1)
                                    / 2,
                            );
                            if double_count >= 8 {
                                break 'sw;
                            }
                            *params.offset(pos as isize) = (0x84
                                + 2 * double_count)
                                as ::core::ffi::c_uchar;
                            *params.offset((pos + 1) as isize) =
                                (0x84
                                    + 2 * double_count
                                    + 1)
                                    as ::core::ffi::c_uchar;
                            double_count = double_count.wrapping_add(1);
                            offset = offset.wrapping_add(size);
                            break 'body;
                        }

                        _ => {
                            reg_count = ROUND_SIZE!(reg_count, align / pointer_size);
                            if reg_count
                                <= (4 as ::core::ffi::c_uint)
                                    .wrapping_sub(size / pointer_size)
                                || stack_pos == 0
                            {
                                while size != 0 && reg_count < 4 {
                                    let fresh_r = reg_count;
                                    reg_count = reg_count.wrapping_add(1);
                                    let fresh_p = pos;
                                    pos = pos.wrapping_add(1);
                                    *params.offset(fresh_p as isize) = (0x80
                                        as ::core::ffi::c_uint)
                                        .wrapping_add(fresh_r)
                                        as ::core::ffi::c_uchar;
                                    offset = offset.wrapping_add(pointer_size);
                                    size = size.wrapping_sub(pointer_size);
                                }
                            }
                            break 'sw;
                        }
                    }
                }
            }

            stack_pos = ROUND_SIZE!(stack_pos, align);
            memset(
                params.offset(pos as isize) as *mut ::core::ffi::c_void,
                (0x100 as ::core::ffi::c_uint)
                    .wrapping_sub(offset.wrapping_sub(stack_pos) / pointer_size)
                    as ::core::ffi::c_int,
                (size / pointer_size) as size_t,
            );
            stack_pos = stack_pos.wrapping_add(size);
            offset = offset.wrapping_add(size);
        }
        i = i.wrapping_add(1);
    }

    while count != 0
        && (*params.offset(count.wrapping_sub(1) as isize)
            as ::core::ffi::c_int)
            == 0x9f
    {
        count = count.wrapping_sub(1);
    }
    return count;
}

unsafe extern "C" fn write_proc_func_header(mut typeinfo: *mut ITypeInfo, mut desc: *mut FUNCDESC, mut proc_idx: WORD, mut proc: *mut ::core::ffi::c_uchar, mut proclen: *mut size_t) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut align: ::core::ffi::c_uint = 0;
    let mut size: ::core::ffi::c_uint = 0;
    let mut stack_size: ::core::ffi::c_uint = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint; /* This */

    i = 0 as ::core::ffi::c_uint;
    while i < (*desc).cParams as ::core::ffi::c_uint {
        size = get_stack_size(
            typeinfo,
            addr_of_mut!((*(*desc).lprgelemdescParam.offset(i as isize)).tdesc),
            addr_of_mut!(align),
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
        stack_size = ROUND_SIZE!(stack_size, align);
        stack_size += size;
        i = i.wrapping_add(1);
    }
    stack_size += ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint; /* return */

    WRITE_CHAR!(proc, *proclen, (FC_AUTO_HANDLE) as u8);
    WRITE_CHAR!(proc, *proclen, (Oi_OBJECT_PROC | Oi_OBJ_USE_V2_INTERPRETER) as u8);
    WRITE_SHORT!(proc, *proclen, proc_idx);
    WRITE_SHORT!(proc, *proclen, stack_size);

    WRITE_SHORT!(proc, *proclen, 0); /* constant_client_buffer_size */
    WRITE_SHORT!(proc, *proclen, 0); /* constant_server_buffer_size */
    WRITE_CHAR!(proc, *proclen, 0x47); /* HasExtensions | HasReturn | ClientMustSize | ServerMustSize */
    WRITE_CHAR!(proc, *proclen, ((*desc).cParams as ::core::ffi::c_uint + 1) as u8); /* incl. return value */

    if cfg!(target_arch = "x86") {
        WRITE_CHAR!(proc, *proclen, 8); /* extension size */
        WRITE_CHAR!(proc, *proclen, 1); /* HasNewCorrDesc */
        WRITE_SHORT!(proc, *proclen, 0); /* ClientCorrHint */
        WRITE_SHORT!(proc, *proclen, 0); /* ServerCorrHint */
        WRITE_SHORT!(proc, *proclen, 0); /* NotifyIndex */
    } else if cfg!(target_arch = "x86_64") {
        {
            let mut float_mask: ::core::ffi::c_ushort = 0;

            i = 0 as ::core::ffi::c_uint;
            while i < (*desc).cParams as ::core::ffi::c_uint && i < 3 {
                let basetype: ::core::ffi::c_uchar = get_basetype(
                    typeinfo,
                    addr_of_mut!((*(*desc).lprgelemdescParam.offset(i as isize)).tdesc),
                );
                if (basetype) as u32 == FC_FLOAT {
                    float_mask |= 1 << ((i + 1) * 2);
                } else if (basetype) as u32 == FC_DOUBLE {
                    float_mask |= 2 << ((i + 1) * 2);
                }
                i = i.wrapping_add(1);
            }
            WRITE_CHAR!(proc, *proclen, 10); /* extension size */
            WRITE_CHAR!(proc, *proclen, 1); /* HasNewCorrDesc */
            WRITE_SHORT!(proc, *proclen, 0); /* ClientCorrHint */
            WRITE_SHORT!(proc, *proclen, 0); /* ServerCorrHint */
            WRITE_SHORT!(proc, *proclen, 0); /* NotifyIndex */
            WRITE_SHORT!(proc, *proclen, float_mask);
        }
    } else {
        {
            let mut len: ::core::ffi::c_uint = 0;
            let mut count: ::core::ffi::c_uint = stack_size
                / (::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint);
            let params: *mut ::core::ffi::c_uchar =
                malloc(count as size_t) as *mut ::core::ffi::c_uchar;

            count = fill_params_array(typeinfo, desc, params, count);
            len = compress_params_array(params, count);
            WRITE_CHAR!(
                proc,
                *proclen,
                (8 + 3 + len
                    + (((len % 2) == 0) as ::core::ffi::c_uint)) as u8,
            ); /* extension size */
            WRITE_CHAR!(proc, *proclen, 1); /* HasNewCorrDesc */
            WRITE_SHORT!(proc, *proclen, 0); /* ClientCorrHint */
            WRITE_SHORT!(proc, *proclen, 0); /* ServerCorrHint */
            WRITE_SHORT!(proc, *proclen, 0); /* NotifyIndex */
            WRITE_SHORT!(proc, *proclen, count);
            WRITE_CHAR!(proc, *proclen, (len) as u8);
            i = 0 as ::core::ffi::c_uint;
            while i < len {
                WRITE_CHAR!(proc, *proclen, *params.offset(i as isize));
                i = i.wrapping_add(1);
            }
            if (len % 2) == 0 {
                WRITE_CHAR!(proc, *proclen, 0);
            }
            free(params as *mut ::core::ffi::c_void);
        }
    }
}

unsafe extern "C" fn write_iface_fs(typeinfo: *mut ITypeInfo, funcs: WORD, parentfuncs: WORD, r#type: *mut ::core::ffi::c_uchar, typelen: *mut size_t, proc_: *mut ::core::ffi::c_uchar, proclen: *mut size_t, offset: *mut ::core::ffi::c_ushort) -> HRESULT {
    let mut stack_offset: ::core::ffi::c_ushort = 0;
    let mut proc_idx: WORD = 0;
    let mut param_idx: WORD = 0;
    let mut desc: *mut FUNCDESC = ::core::ptr::null_mut::<FUNCDESC>();
    let mut hr: HRESULT = 0;

    proc_idx = 3 as WORD;
    while (proc_idx as ::core::ffi::c_int) < parentfuncs as ::core::ffi::c_int {
        if !offset.is_null() {
            *offset.offset((proc_idx as ::core::ffi::c_int - 3 as ::core::ffi::c_int) as isize) =
                -(1 as ::core::ffi::c_int) as ::core::ffi::c_ushort;
        }
        proc_idx = proc_idx.wrapping_add(1);
    }

    proc_idx = 0 as WORD;
    while (proc_idx as ::core::ffi::c_int) < funcs as ::core::ffi::c_int {
        WINE_TRACE!("Writing procedure %d.\n", proc_idx as ::core::ffi::c_int);

        hr = ITypeInfo_GetFuncDesc(typeinfo, proc_idx as UINT, core::ptr::addr_of_mut!(desc));
        if hr < (0 as HRESULT) {
            return hr;
        }

        if !offset.is_null() {
            *offset.offset(
                (proc_idx as ::core::ffi::c_int + parentfuncs as ::core::ffi::c_int
                    - 3 as ::core::ffi::c_int) as isize,
            ) = *proclen as ::core::ffi::c_ushort;
        }

        write_proc_func_header(
            typeinfo,
            desc,
            (proc_idx as ::core::ffi::c_int + parentfuncs as ::core::ffi::c_int) as WORD,
            proc_,
            proclen,
        );

        stack_offset = ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_ushort;
        param_idx = 0 as WORD;
        while (param_idx as ::core::ffi::c_int) < (*desc).cParams as ::core::ffi::c_int {
            WINE_TRACE!("Writing parameter %d.\n", param_idx as ::core::ffi::c_int);

            hr = write_param_fs(
                typeinfo,
                r#type,
                typelen,
                proc_,
                proclen,
                (*desc).lprgelemdescParam.offset(param_idx as isize) as *mut ELEMDESC,
                FALSE as BOOL,
                core::ptr::addr_of_mut!(stack_offset),
            );
            if hr < (0 as HRESULT) {
                ITypeInfo_ReleaseFuncDesc(typeinfo, desc);
                return hr;
            }
            param_idx = param_idx.wrapping_add(1);
        }

        hr = write_param_fs(
            typeinfo,
            r#type,
            typelen,
            proc_,
            proclen,
            core::ptr::addr_of_mut!((*desc).elemdescFunc),
            TRUE as BOOL,
            core::ptr::addr_of_mut!(stack_offset),
        );
        ITypeInfo_ReleaseFuncDesc(typeinfo, desc);
        if hr < (0 as HRESULT) {
            return hr;
        }

        proc_idx = proc_idx.wrapping_add(1);
    }

    return S_OK as HRESULT;
}

unsafe extern "C" fn build_format_strings(
    typeinfo: *mut ITypeInfo,
    funcs: WORD,
    parentfuncs: WORD,
    type_ret: *mut *const core::ffi::c_uchar,
    proc_ret: *mut *const core::ffi::c_uchar,
    offset_ret: *mut *mut core::ffi::c_ushort,
) -> HRESULT {
    let mut tfs_size: size_t = 0;
    let tfs: *const core::ffi::c_uchar = get_type_format_string(core::ptr::addr_of_mut!(tfs_size));
    let mut typelen: size_t = tfs_size;
    let mut proclen: size_t = 0;
    let mut type_0: *mut core::ffi::c_uchar;
    let mut proc_0: *mut core::ffi::c_uchar;
    let mut offset: *mut core::ffi::c_ushort;
    let mut hr: HRESULT;

    hr = write_iface_fs(
        typeinfo,
        funcs,
        parentfuncs,
        core::ptr::null_mut::<core::ffi::c_uchar>(),
        core::ptr::addr_of_mut!(typelen),
        core::ptr::null_mut::<core::ffi::c_uchar>(),
        core::ptr::addr_of_mut!(proclen),
        core::ptr::null_mut::<core::ffi::c_ushort>(),
    );
    if hr < 0 {
        return hr;
    }

    type_0 = malloc(typelen) as *mut core::ffi::c_uchar;
    proc_0 = malloc(proclen) as *mut core::ffi::c_uchar;
    offset = malloc(
        ((parentfuncs as core::ffi::c_int + funcs as core::ffi::c_int
            - 3) as size_t)
            .wrapping_mul(core::mem::size_of::<core::ffi::c_ushort>() as size_t),
    ) as *mut core::ffi::c_ushort;

    'err: {
        if type_0.is_null() || proc_0.is_null() || offset.is_null() {
            ERR!("Failed to allocate format strings.\n");
            hr = E_OUTOFMEMORY;
            break 'err;
        }

        memcpy(type_0 as *mut core::ffi::c_void, tfs as *const core::ffi::c_void, tfs_size);
        typelen = tfs_size;
        proclen = 0;

        hr = write_iface_fs(
            typeinfo,
            funcs,
            parentfuncs,
            type_0,
            core::ptr::addr_of_mut!(typelen),
            proc_0,
            core::ptr::addr_of_mut!(proclen),
            offset,
        );
        if hr >= 0 {
            *type_ret = type_0;
            *proc_ret = proc_0;
            *offset_ret = offset;
            return S_OK;
        }
    }

    free(type_0 as *mut core::ffi::c_void);
    free(proc_0 as *mut core::ffi::c_void);
    free(offset as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn get_iface_info(typeinfo: *mut ITypeInfo, funcs: *mut WORD, parentfuncs: *mut WORD, parentiid: *mut GUID, real_typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut parentinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut typeattr: *mut TYPEATTR = core::ptr::null_mut();
    let mut typelib: *mut ITypeLib = core::ptr::null_mut();
    let mut libattr: *mut TLIBATTR = core::ptr::null_mut();
    let mut typekind: TYPEKIND = 0;
    let mut reftype: HREFTYPE = 0;
    let mut syskind: SYSKIND = 0;
    let mut hr: HRESULT = 0;

    /* Dual interfaces report their size to be sizeof(core::mem::size_of::<IDispatchVtbl>()) and their
     * implemented type to be IDispatch. We need to retrieve the underlying
     * interface to get that information. */
    hr = ITypeInfo_GetTypeAttr(typeinfo, &mut typeattr);
    if hr < 0 {
        return hr;
    }
    typekind = (*typeattr).typekind;
    ITypeInfo_ReleaseTypeAttr(typeinfo, typeattr);
    if typekind == TKIND_DISPATCH {
        hr = ITypeInfo_GetRefTypeOfImplType(typeinfo, (1 as u32).wrapping_neg() as UINT, &mut reftype);
        if hr < 0 {
            return hr;
        }

        hr = ITypeInfo_GetRefTypeInfo(typeinfo, reftype, real_typeinfo);
        if hr < 0 {
            return hr;
        }
    } else {
        *real_typeinfo = typeinfo;
        ITypeInfo_AddRef(*real_typeinfo);
    }

    'err: {
        hr = ITypeInfo_GetContainingTypeLib(*real_typeinfo, &mut typelib, core::ptr::null_mut());
        if hr < 0 {
            break 'err;
        }

        hr = ITypeLib_GetLibAttr(typelib, &mut libattr);
        if hr < 0 {
            ITypeLib_Release(typelib);
            break 'err;
        }
        syskind = (*libattr).syskind;
        ITypeLib_ReleaseTLibAttr(typelib, libattr);
        ITypeLib_Release(typelib);

        hr = ITypeInfo_GetTypeAttr(*real_typeinfo, &mut typeattr);
        if hr < 0 {
            break 'err;
        }
        *funcs = (*typeattr).cFuncs;
        *parentfuncs = (((*typeattr).cbSizeVft as i32)
            / (if syskind == SYS_WIN64 { 8 } else { 4 })
            - (*funcs as i32)) as WORD;
        ITypeInfo_ReleaseTypeAttr(*real_typeinfo, typeattr);

        hr = ITypeInfo_GetRefTypeOfImplType(*real_typeinfo, 0, &mut reftype);
        if hr < 0 {
            break 'err;
        }
        hr = ITypeInfo_GetRefTypeInfo(*real_typeinfo, reftype, &mut parentinfo);
        if hr < 0 {
            break 'err;
        }

        hr = ITypeInfo_GetTypeAttr(parentinfo, &mut typeattr);
        if hr >= 0 {
            *parentiid = (*typeattr).guid;
            ITypeInfo_ReleaseTypeAttr(parentinfo, typeattr);
        }
        ITypeInfo_Release(parentinfo);
        if hr >= 0 {
            return hr;
        }
    }

    ITypeInfo_Release(*real_typeinfo);
    return hr;
}

unsafe extern "C" fn init_stub_desc(desc: *mut MIDL_STUB_DESC) {
    (*desc).pfnAllocate = Some(NdrOleAllocate);
    (*desc).pfnFree = Some(NdrOleFree);
    (*desc).Version = 0x50002 as ULONG;
    (*desc).aUserMarshalQuadruple = (*(*get_ndr_types_proxy_info()).pStubDesc).aUserMarshalQuadruple;
    /* type format string is initialized with proc format string and offset table */
}

unsafe extern "system" fn typelib_proxy_Release(iface: *mut IRpcProxyBuffer) -> ULONG {
    let proxy: *mut typelib_proxy = (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(typelib_proxy, proxy.IRpcProxyBuffer_iface) as ULONG_PTR)
        as *mut typelib_proxy;
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*proxy).proxy.RefCount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        if !(*proxy).proxy.pChannel.is_null() {
            IRpcProxyBuffer_Disconnect(core::ptr::addr_of_mut!((*proxy).proxy.IRpcProxyBuffer_iface));
        }
        if !(*proxy).proxy.base_object.is_null() {
            IUnknown_Release((*proxy).proxy.base_object);
        }
        if !(*proxy).proxy.base_proxy.is_null() {
            IRpcProxyBuffer_Release((*proxy).proxy.base_proxy);
        }
        free((*proxy).stub_desc.pFormatTypes as *mut ::core::ffi::c_void);
        free((*proxy).proxy_info.ProcFormatString as *mut ::core::ffi::c_void);
        free((*proxy).offset_table as *mut ::core::ffi::c_void);
        free((*proxy).proxy_vtbl as *mut ::core::ffi::c_void);
        free(proxy as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "C" fn typelib_proxy_init(
    mut proxy: *mut typelib_proxy,
    mut outer: *mut IUnknown,
    mut count: ULONG,
    mut parentiid: *const GUID,
    mut proxy_buffer: *mut *mut IRpcProxyBuffer,
    mut out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    if fill_stubless_table(
        &raw mut (*(*proxy).proxy_vtbl).Vtbl as *mut *mut ::core::ffi::c_void as *mut IUnknownVtbl,
        count as DWORD,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }
    if outer.is_null() {
        outer = &raw mut (*proxy).proxy as *mut IUnknown;
    }
    (*proxy).proxy.IRpcProxyBuffer_iface.lpVtbl = &raw const typelib_proxy_vtbl;
    (*proxy).proxy.PVtbl = &raw mut (*(*proxy).proxy_vtbl).Vtbl as *mut *mut ::core::ffi::c_void;
    (*proxy).proxy.RefCount = 1 as LONG;
    (*proxy).proxy.piid = (*(*proxy).proxy_vtbl).header.piid;
    (*proxy).proxy.pUnkOuter = outer;
    if !IsEqualGUID!(parentiid, &raw const IID_IUnknown) {
        let mut hr: HRESULT = create_proxy(
            parentiid as *const IID,
            ::core::ptr::null_mut::<IUnknown>(),
            &raw mut (*proxy).proxy.base_proxy,
            &raw mut (*proxy).proxy.base_object as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 as HRESULT {
            return hr;
        }
    }
    *proxy_buffer = &raw mut (*proxy).proxy.IRpcProxyBuffer_iface;
    *out = &raw mut (*proxy).proxy.PVtbl as *mut ::core::ffi::c_void;
    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn CreateProxyFromTypeInfo(
    typeinfo: *mut ITypeInfo,
    outer: *mut IUnknown,
    iid: *const GUID,
    proxy_buffer: *mut *mut IRpcProxyBuffer,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut proxy: *mut typelib_proxy = core::ptr::null_mut();
    let mut funcs: WORD = 0;
    let mut parentfuncs: WORD = 0;
    let mut i: WORD = 0;
    let mut real_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut parentiid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hr: HRESULT = 0;

    TRACE!(
        "typeinfo %p, outer %p, iid %s, proxy_buffer %p, out %p.\n",
        typeinfo,
        outer,
        debugstr_guid(iid),
        proxy_buffer,
        out
    );

    hr = get_iface_info(
        typeinfo,
        core::ptr::addr_of_mut!(funcs),
        core::ptr::addr_of_mut!(parentfuncs),
        core::ptr::addr_of_mut!(parentiid),
        core::ptr::addr_of_mut!(real_typeinfo),
    );
    if hr < 0 {
        return hr;
    }

    proxy = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<typelib_proxy>()) as _,
    ) as *mut typelib_proxy;
    if proxy.is_null() {
        ERR!("Failed to allocate proxy object.\n");
        ITypeInfo_Release(real_typeinfo);
        return E_OUTOFMEMORY;
    }

    init_stub_desc(core::ptr::addr_of_mut!((*proxy).stub_desc));
    (*proxy).proxy_info.pStubDesc = core::ptr::addr_of_mut!((*proxy).stub_desc) as PMIDL_STUB_DESC;

    (*proxy).proxy_vtbl = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<CInterfaceProxyHeader>()
            + ((funcs as usize + parentfuncs as usize)
                * core::mem::size_of::<*mut core::ffi::c_void>())) as _,
    ) as *mut CInterfaceProxyVtbl;
    if (*proxy).proxy_vtbl.is_null() {
        ERR!("Failed to allocate proxy vtbl.\n");
        free((proxy).cast());
        ITypeInfo_Release(real_typeinfo);
        return E_OUTOFMEMORY;
    }
    (*(*proxy).proxy_vtbl).header.pStublessProxyInfo =
        core::ptr::addr_of_mut!((*proxy).proxy_info) as *const core::ffi::c_void;
    (*proxy).iid = *iid;
    (*(*proxy).proxy_vtbl).header.piid = core::ptr::addr_of_mut!((*proxy).iid);
    fill_delegated_proxy_table(
        core::ptr::addr_of_mut!((*(*proxy).proxy_vtbl).Vtbl) as *mut *mut core::ffi::c_void
            as *mut IUnknownVtbl,
        parentfuncs as DWORD,
    );
    i = 0 as WORD;
    while (i as usize) < (funcs as usize) {
        let slot = (core::ptr::addr_of_mut!((*(*proxy).proxy_vtbl).Vtbl)
            as *mut *mut core::ffi::c_void)
            .offset((parentfuncs as isize) + (i as isize));
        *slot = (-(1 as isize)) as *mut core::ffi::c_void;
        i = i.wrapping_add(1);
    }

    hr = build_format_strings(
        real_typeinfo,
        funcs,
        parentfuncs,
        core::ptr::addr_of_mut!((*proxy).stub_desc.pFormatTypes),
        core::ptr::addr_of_mut!((*proxy).proxy_info.ProcFormatString),
        core::ptr::addr_of_mut!((*proxy).offset_table),
    );
    ITypeInfo_Release(real_typeinfo);
    if hr < 0 {
        free(((*proxy).proxy_vtbl).cast());
        free((proxy).cast());
        return hr;
    }
    (*proxy).proxy_info.FormatStringOffset =
        (*proxy).offset_table.offset(-(3 as isize)) as *mut core::ffi::c_ushort;

    hr = typelib_proxy_init(
        proxy,
        outer,
        (funcs as usize + parentfuncs as usize) as ULONG,
        core::ptr::addr_of_mut!(parentiid),
        proxy_buffer,
        out,
    );
    if hr < 0 {
        free((*proxy).stub_desc.pFormatTypes as *mut core::ffi::c_void);
        free((*proxy).proxy_info.ProcFormatString as *mut core::ffi::c_void);
        free((*proxy).offset_table as *mut core::ffi::c_void);
        free(((*proxy).proxy_vtbl).cast());
        free((proxy).cast());
    }

    return hr;
}

unsafe extern "system" fn typelib_stub_Release(iface: *mut IRpcStubBuffer) -> ULONG {
    let mut stub: *mut typelib_stub = (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(typelib_stub, stub.stub_buffer) as ULONG_PTR,
    ) as *mut typelib_stub;
    let mut refcount: ULONG = InterlockedDecrement(
        &raw mut (*stub).stub.stub_buffer.RefCount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("(%p) decreasing refs to %ld\n", stub, refcount);
    if refcount == 0 {
        IRpcStubBuffer_Disconnect(iface);
        if !(*stub).stub.base_stub.is_null() {
            IRpcStubBuffer_Release((*stub).stub.base_stub);
            free((*stub).dispatch_table as *mut ::core::ffi::c_void);
        }
        free((*stub).stub_desc.pFormatTypes as *mut ::core::ffi::c_void);
        free((*stub).server_info.ProcString as *mut ::core::ffi::c_void);
        free((*stub).offset_table as *mut ::core::ffi::c_void);
        free(stub as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "C" fn typelib_stub_init(
    stub: *mut typelib_stub,
    server: *mut IUnknown,
    parentiid: *const GUID,
    stub_buffer: *mut *mut IRpcStubBuffer,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface(
        server,
        (*stub).stub_vtbl.header.piid,
        &raw mut (*stub).stub.stub_buffer.pvServerObject as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!(
            "Failed to get interface %s, hr %#lx.\n",
            debugstr_guid((*stub).stub_vtbl.header.piid),
            hr
        );
        (*stub).stub.stub_buffer.pvServerObject = (server as *mut core::ffi::c_void).cast();
        IUnknown_AddRef(server);
    }

    if !IsEqualGUID!(parentiid, core::ptr::addr_of!(IID_IUnknown)) {
        (*stub).stub.base_obj.lpVtbl =
            get_delegating_vtbl((*stub).stub_vtbl.header.DispatchTableCount);
        hr = create_stub(
            parentiid,
            &raw mut (*stub).stub.base_obj,
            &raw mut (*stub).stub.base_stub,
        );
        if hr < 0 {
            IUnknown_Release((*stub).stub.stub_buffer.pvServerObject);
            return hr;
        }
    }

    (*stub).stub.stub_buffer.lpVtbl = &raw mut (*stub).stub_vtbl.Vtbl;
    (*stub).stub.stub_buffer.RefCount = 1;

    *stub_buffer = &raw mut (*stub).stub.stub_buffer as *mut IRpcStubBuffer;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CreateStubFromTypeInfo(
    typeinfo: *mut ITypeInfo,
    iid: REFIID,
    server: *mut IUnknown,
    stub_buffer: *mut *mut IRpcStubBuffer,
) -> HRESULT {
    let mut funcs: WORD = 0;
    let mut parentfuncs: WORD = 0;
    let mut i: WORD = 0;
    let mut stub: *mut typelib_stub = core::ptr::null_mut();
    let mut real_typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut parentiid: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hr: HRESULT;

    hr = get_iface_info(
        typeinfo,
        core::ptr::addr_of_mut!(funcs),
        core::ptr::addr_of_mut!(parentfuncs),
        core::ptr::addr_of_mut!(parentiid),
        core::ptr::addr_of_mut!(real_typeinfo),
    );
    if hr < 0 {
        return hr;
    }

    stub = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<typelib_stub>() as size_t) as _,
    ) as *mut typelib_stub;
    if stub.is_null() {
        ERR!("Failed to allocate stub object.\n");
        ITypeInfo_Release(real_typeinfo);
        return E_OUTOFMEMORY;
    }

    init_stub_desc(core::ptr::addr_of_mut!((*stub).stub_desc));
    (*stub).server_info.pStubDesc = core::ptr::addr_of_mut!((*stub).stub_desc) as PMIDL_STUB_DESC;

    hr = build_format_strings(
        real_typeinfo,
        funcs,
        parentfuncs,
        core::ptr::addr_of_mut!((*stub).stub_desc.pFormatTypes),
        core::ptr::addr_of_mut!((*stub).server_info.ProcString),
        core::ptr::addr_of_mut!((*stub).offset_table),
    );
    ITypeInfo_Release(real_typeinfo);
    if hr < 0 {
        free(stub as *mut core::ffi::c_void);
        return hr;
    }
    (*stub).server_info.FmtStringOffset =
        (*stub).offset_table.offset(-(3 as isize)) as *mut core::ffi::c_ushort;

    (*stub).iid = *iid;
    (*stub).stub_vtbl.header.piid = core::ptr::addr_of_mut!((*stub).iid);
    (*stub).stub_vtbl.header.pServerInfo = core::ptr::addr_of_mut!((*stub).server_info);
    (*stub).stub_vtbl.header.DispatchTableCount =
        (funcs as core::ffi::c_int + parentfuncs as core::ffi::c_int) as ULONG;

    if IsEqualGUID!(
        core::ptr::addr_of_mut!(parentiid),
        core::ptr::addr_of!(IID_IUnknown),
    ) == false
    {
        (*stub).dispatch_table = malloc(
            (funcs as size_t + parentfuncs as size_t).wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>() as size_t),
        ) as *mut PRPC_STUB_FUNCTION;
        i = 3 as WORD;
        while (i as core::ffi::c_int) < parentfuncs as core::ffi::c_int {
            *(*stub)
                .dispatch_table
                .offset(i as isize - 3 as isize) =
                Some(NdrStubForwardingFunction);
            i = i.wrapping_add(1);
        }
        while (i as core::ffi::c_int)
            < funcs as core::ffi::c_int + parentfuncs as core::ffi::c_int
        {
            *(*stub)
                .dispatch_table
                .offset(i as isize - 3 as isize) =
                ::core::mem::transmute::<
                    Option<
                        unsafe extern "system" fn(
                            *mut IRpcStubBuffer,
                            *mut IRpcChannelBuffer,
                            PRPC_MESSAGE,
                            *mut DWORD,
                        ) -> LONG,
                    >,
                    PRPC_STUB_FUNCTION,
                >(Some(
                    NdrStubCall2,
                ));
            i = i.wrapping_add(1);
        }
        (*stub).stub_vtbl.header.pDispatchTable =
            (*stub).dispatch_table.offset(-(3 as isize))
                as *mut PRPC_STUB_FUNCTION;
        (*stub).stub_vtbl.Vtbl = CStdStubBuffer_Delegating_Vtbl;
    } else {
        (*stub).stub_vtbl.Vtbl = CStdStubBuffer_Vtbl;
    }
    (*stub).stub_vtbl.Vtbl.Release =
        Some(typelib_stub_Release);

    hr = typelib_stub_init(
        stub,
        server,
        core::ptr::addr_of_mut!(parentiid),
        stub_buffer,
    );
    if hr < 0 {
        free((*stub).stub_desc.pFormatTypes as *mut core::ffi::c_void);
        free((*stub).server_info.ProcString as *mut core::ffi::c_void);
        free((*stub).offset_table as *mut core::ffi::c_void);
        free(stub as *mut core::ffi::c_void);
    }

    return hr;
}

// COM vtable tables — generated from ndr_typelib.c by vtbl_gen.py
/// ndr_typelib.c:1519 `static const IRpcProxyBufferVtbl typelib_proxy_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static typelib_proxy_vtbl: IRpcProxyBufferVtbl = IRpcProxyBufferVtbl {
    QueryInterface: Some(StdProxy_QueryInterface),
    AddRef: Some(StdProxy_AddRef),
    Release: Some(typelib_proxy_Release),
    Connect: Some(StdProxy_Connect),
    Disconnect: Some(StdProxy_Disconnect),
};
// enforce_import_abi: moved 2 import decl(s) into the extern block their
// exporting DLL's .spec requires: NdrOleAllocate->system, NdrOleFree->system.
// The CRT is cdecl, Win32 is stdcall, and the C source does not say which is which —
// a wrong guess is a silent i386 stack walk on every call. The .spec is the truth.
use crate::rpcrt4::ndr_ole::{NdrOleAllocate, NdrOleFree};
