use crate::rpcrt4::rpc_assoc::RPCRT4_GetAssociation;
use crate::rpcrt4::rpc_assoc::RpcAssoc_GetClientConnection;
use crate::rpcrt4::rpc_assoc::RpcAssoc_Release;
use crate::rpcrt4::rpc_assoc::RpcAssoc_ReleaseIdleConnection;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_FE0495F98B30: [u16; 10] = [0x0065u16, 0x006E, 0x0064, 0x0070, 0x006F, 0x0069, 0x006E, 0x0074, 0x003D, 0x0000];

use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_strdupWtoA(src: LPCWSTR) -> LPSTR {
    let mut len: DWORD;
    let mut s: LPSTR;
    if src.is_null() {
        return core::ptr::null_mut();
    }
    len = WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, src, -(1) as c_int, core::ptr::null_mut(), 0 as c_int, core::ptr::null(), core::ptr::null_mut()) as DWORD;
    s = malloc(len as size_t) as LPSTR;
    WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, src, -(1) as c_int, s, len as c_int, core::ptr::null(), core::ptr::null_mut());
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_strdupAtoW(src: LPCSTR) -> LPWSTR {
    let mut len: DWORD;
    let mut s: LPWSTR;
    if src.is_null() {
        return core::ptr::null_mut();
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        src,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    ) as DWORD;
    s = malloc(
        len.wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD) as size_t,
    ) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        src,
        -(1 as core::ffi::c_int),
        s,
        len as core::ffi::c_int,
    );
    return s;
}

unsafe extern "C" fn RPCRT4_strndupAtoW(mut src: LPCSTR, mut slen: INT) -> LPWSTR {
    let mut len: DWORD = 0;
    let mut s: LPWSTR = core::ptr::null_mut();
    if src.is_null() {
        return core::ptr::null_mut();
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        src,
        slen as core::ffi::c_int,
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    ) as DWORD;
    s = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        src,
        slen as core::ffi::c_int,
        s,
        len as core::ffi::c_int,
    );
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_strndupW(mut src: LPCWSTR, mut slen: INT) -> LPWSTR {
    let mut len: DWORD = 0;
    let mut s: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    if src.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    if slen == -1 {
        slen = lstrlenW(src) as INT;
    }
    len = slen as DWORD;
    s = malloc(
        (len.wrapping_add(1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    memcpy(
        s as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    *s.offset(len as isize) = 0 as WCHAR;
    return s;
}

unsafe extern "C" fn RPCRT4_AllocBinding(Binding: *mut *mut RpcBinding, server: BOOL) -> RPC_STATUS {
    let mut NewBinding: *mut RpcBinding = core::ptr::null_mut();

    NewBinding = calloc(1, (core::mem::size_of::<RpcBinding>()) as _) as *mut RpcBinding;
    (*NewBinding).refs = 1;
    (*NewBinding).server = server;

    *Binding = NewBinding;

    return RPC_S_OK;
}

unsafe extern "C" fn RPCRT4_CreateBindingA(
    Binding: *mut *mut RpcBinding,
    server: BOOL,
    Protseq: LPCSTR,
) -> RPC_STATUS {
    let mut NewBinding: *mut RpcBinding = core::ptr::null_mut();

    RPCRT4_AllocBinding(core::ptr::addr_of_mut!(NewBinding), server);
    (*NewBinding).Protseq = strdup(Protseq as *const i8) as LPSTR;

    TRACE!("binding: %p\n", NewBinding);

    *Binding = NewBinding;

    return RPC_S_OK;
}

unsafe extern "C" fn RPCRT4_CreateBindingW(Binding: *mut *mut RpcBinding, server: BOOL, Protseq: LPCWSTR) -> RPC_STATUS {
    let mut NewBinding: *mut RpcBinding = core::ptr::null_mut();

    RPCRT4_AllocBinding(core::ptr::addr_of_mut!(NewBinding), server);
    (*NewBinding).Protseq = RPCRT4_strdupWtoA(Protseq);

    WINE_TRACE!("binding: %p\n", NewBinding);

    *Binding = NewBinding;

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn RPCRT4_CompleteBindingA(
    mut Binding: *mut RpcBinding,
    mut NetworkAddr: LPCSTR,
    mut Endpoint: LPCSTR,
    mut NetworkOptions: LPCSTR,
) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    TRACE!(
        "(RpcBinding == ^%p, NetworkAddr == %s, EndPoint == %s, NetworkOptions == %s)\n",
        Binding,
        debugstr_a(NetworkAddr as *const ::core::ffi::c_char),
        debugstr_a(Endpoint as *const ::core::ffi::c_char),
        debugstr_a(NetworkOptions as *const ::core::ffi::c_char),
    );
    free((*Binding).NetworkAddr as *mut ::core::ffi::c_void);
    (*Binding).NetworkAddr = strdup(NetworkAddr as *const ::core::ffi::c_char) as LPSTR;
    free((*Binding).Endpoint as *mut ::core::ffi::c_void);
    (*Binding).Endpoint = strdup(Endpoint as *const ::core::ffi::c_char) as LPSTR;
    free((*Binding).NetworkOptions as *mut ::core::ffi::c_void);
    (*Binding).NetworkOptions = RPCRT4_strdupAtoW(NetworkOptions);

    /* only attempt to get an association if the binding is complete */
    if !Endpoint.is_null()
        && *Endpoint.offset(0 as isize) as ::core::ffi::c_int != '\0' as i32
    {
        status = RPCRT4_GetAssociation(
            (*Binding).Protseq as LPCSTR,
            (*Binding).NetworkAddr as LPCSTR,
            (*Binding).Endpoint as LPCSTR,
            (*Binding).NetworkOptions as LPCWSTR,
            &raw mut (*Binding).Assoc,
        );
        if status != RPC_S_OK as RPC_STATUS {
            return status;
        }
    }

    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn RPCRT4_CompleteBindingW(mut Binding: *mut RpcBinding, mut NetworkAddr: LPCWSTR, mut Endpoint: LPCWSTR, mut NetworkOptions: LPCWSTR) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;

    TRACE!("(RpcBinding == ^%p, NetworkAddr == %s, EndPoint == %s, NetworkOptions == %s)\n", Binding, debugstr_w(NetworkAddr as *const WCHAR), debugstr_w(Endpoint as *const WCHAR), debugstr_w(NetworkOptions as *const WCHAR));

    free((*Binding).NetworkAddr as *mut core::ffi::c_void);
    (*Binding).NetworkAddr = RPCRT4_strdupWtoA(NetworkAddr);
    free((*Binding).Endpoint as *mut core::ffi::c_void);
    (*Binding).Endpoint = RPCRT4_strdupWtoA(Endpoint);
    free((*Binding).NetworkOptions as *mut core::ffi::c_void);
    (*Binding).NetworkOptions = wcsdup(NetworkOptions as *const u16) as LPWSTR;

    /* only attempt to get an association if the binding is complete */
    if !Endpoint.is_null() && *Endpoint.offset(0 as isize) as i32 != '\0' as i32 {
        status = RPCRT4_GetAssociation(
            (*Binding).Protseq as LPCSTR,
            (*Binding).NetworkAddr as LPCSTR,
            (*Binding).Endpoint as LPCSTR,
            (*Binding).NetworkOptions as LPCWSTR,
            core::ptr::addr_of_mut!((*Binding).Assoc),
        );
        if status != RPC_S_OK as RPC_STATUS {
            return status;
        }
    }

    return RPC_S_OK as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ResolveBinding(Binding: *mut RpcBinding, Endpoint: LPCSTR) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    TRACE!("(RpcBinding == ^%p, EndPoint == \"%s\"\n", Binding, Endpoint);
    free((*Binding).Endpoint as *mut core::ffi::c_void);
    (*Binding).Endpoint = strdup(Endpoint as *const core::ffi::c_char) as LPSTR;

    if !(*Binding).Assoc.is_null() {
        RpcAssoc_Release((*Binding).Assoc as *mut RpcAssoc);
    }
    (*Binding).Assoc = core::ptr::null_mut();
    status = RPCRT4_GetAssociation(
        (*Binding).Protseq as LPCSTR,
        (*Binding).NetworkAddr as LPCSTR,
        (*Binding).Endpoint as LPCSTR,
        (*Binding).NetworkOptions as LPCWSTR,
        core::ptr::addr_of_mut!((*Binding).Assoc),
    );
    if status != RPC_S_OK {
        return status;
    }

    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_SetBindingObject(Binding: *mut RpcBinding, ObjectUuid: *const UUID) -> RPC_STATUS {
    TRACE!("(*RpcBinding == ^%p, UUID == %s)\n", Binding, debugstr_guid(ObjectUuid as *const _GUID));
    if !ObjectUuid.is_null() {
        (*Binding).ObjectUuid = *ObjectUuid;
    } else {
        UuidCreateNil(core::ptr::addr_of_mut!((*Binding).ObjectUuid));
    }
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_MakeBinding(Binding: *mut *mut RpcBinding, Connection: *mut RpcConnection) -> RPC_STATUS {
    let mut NewBinding: *mut RpcBinding = core::ptr::null_mut::<RpcBinding>();
    WINE_TRACE!("(RpcBinding == ^%p, Connection == ^%p)\n", Binding, Connection);
    RPCRT4_AllocBinding(core::ptr::addr_of_mut!(NewBinding), (*Connection).server);
    (*NewBinding).Protseq =
        strdup(rpcrt4_conn_get_name(Connection)) as LPSTR;
    (*NewBinding).NetworkAddr =
        strdup((*Connection).NetworkAddr as *const core::ffi::c_char) as LPSTR;
    (*NewBinding).Endpoint =
        strdup((*Connection).Endpoint as *const core::ffi::c_char) as LPSTR;
    (*NewBinding).FromConn = Connection;
    WINE_TRACE!("binding: %p\n", NewBinding);
    *Binding = NewBinding;
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_AddRefBinding(Binding: *mut RpcBinding) {
    InterlockedIncrement(core::ptr::addr_of_mut!((*Binding).refs) as *mut core::ffi::c_long);
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_ReleaseBinding(mut Binding: *mut RpcBinding) -> RPC_STATUS {
    if InterlockedDecrement(&raw mut (*Binding).refs as *mut ::core::ffi::c_long) != 0 {
        return RPC_S_OK;
    }
    WINE_TRACE!("binding: %p\n", Binding);
    if !(*Binding).Assoc.is_null() {
        RpcAssoc_Release((*Binding).Assoc as *mut RpcAssoc);
    }
    free((*Binding).Endpoint as *mut ::core::ffi::c_void);
    free((*Binding).NetworkAddr as *mut ::core::ffi::c_void);
    free((*Binding).Protseq as *mut ::core::ffi::c_void);
    free((*Binding).NetworkOptions as *mut ::core::ffi::c_void);
    free((*Binding).CookieAuth as *mut ::core::ffi::c_void);
    if !(*Binding).AuthInfo.is_null() {
        RpcAuthInfo_Release((*Binding).AuthInfo);
    }
    if !(*Binding).QOS.is_null() {
        RpcQualityOfService_Release((*Binding).QOS);
    }
    free(Binding as *mut ::core::ffi::c_void);
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_OpenBinding(Binding: *mut RpcBinding, Connection: *mut *mut RpcConnection, TransferSyntax: *const RPC_SYNTAX_IDENTIFIER, InterfaceId: *const RPC_SYNTAX_IDENTIFIER, from_cache: *mut BOOL) -> RPC_STATUS {
    if (*Binding).server == 0 {
        return RpcAssoc_GetClientConnection(
            (*Binding).Assoc as *mut RpcAssoc,
            InterfaceId,
            TransferSyntax,
            (*Binding).AuthInfo,
            (*Binding).QOS,
            (*Binding).CookieAuth as LPCWSTR,
            Connection,
            from_cache,
        );
    } else {
        /* we already have a connection with acceptable binding, so use it */
        if !(*Binding).FromConn.is_null() {
            *Connection = (*Binding).FromConn;
            return RPC_S_OK;
        } else {
            ERR!("no connection in binding\n");
            return (RPC_S_INTERNAL_ERROR) as RPC_STATUS;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn RPCRT4_CloseBinding(mut Binding: *mut RpcBinding, mut Connection: *mut RpcConnection) -> RPC_STATUS {
    if Connection.is_null() {
        return RPC_S_OK;
    }
    if (*Binding).server != 0 {
        if (*Binding).FromConn != Connection {
            RPCRT4_ReleaseConnection(Connection);
        }
    } else {
        RpcAssoc_ReleaseIdleConnection((*Binding).Assoc as *mut RpcAssoc, Connection);
    }
    return RPC_S_OK;
}

unsafe extern "C" fn RPCRT4_strconcatA(dst: LPSTR, src: LPCSTR) -> LPSTR {
    let len: DWORD = strlen(dst as *const ::core::ffi::c_char) as DWORD;
    let slen: DWORD = strlen(src as *const ::core::ffi::c_char) as DWORD;
    let ndst: *mut ::core::ffi::c_char = realloc(
        dst as *mut ::core::ffi::c_void,
        len.wrapping_add(slen).wrapping_add(2 as DWORD) as size_t,
    ) as *mut ::core::ffi::c_char;
    if ndst.is_null() {
        free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<CHAR>();
    }
    *ndst.offset(len as isize) = b',' as ::core::ffi::c_char;
    memcpy(
        ndst.offset(len as isize)
            .offset(1 as isize) as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        slen.wrapping_add(1 as DWORD) as size_t,
    );
    return ndst as LPSTR;
}

unsafe extern "C" fn RPCRT4_strconcatW(dst: LPWSTR, src: LPCWSTR) -> LPWSTR {
    let len: DWORD = lstrlenW(dst as LPCWSTR) as DWORD;
    let slen: DWORD = lstrlenW(src) as DWORD;
    let ndst: *mut WCHAR = realloc(
        dst as *mut ::core::ffi::c_void,
        (len.wrapping_add(slen).wrapping_add(2 as DWORD) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if ndst.is_null() {
        free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    *ndst.offset(len as isize) = ',' as WCHAR;
    memcpy(
        ndst.offset(len as isize)
            .offset(1 as isize) as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        (slen.wrapping_add(1 as DWORD) as usize)
            .wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    return ndst as LPWSTR;
}

unsafe extern "C" fn escape_string_binding_component(
    mut string_binding: RPC_CSTR,
    mut component: *const core::ffi::c_uchar,
) -> RPC_CSTR {
    while *component != 0 {
        match *component as core::ffi::c_int {
            64 | 58 | 91 | 93 | 92 => {
                let fresh24 = string_binding;
                string_binding = string_binding.offset(1);
                *fresh24 = '\\' as i32 as core::ffi::c_uchar;
                let fresh25 = string_binding;
                string_binding = string_binding.offset(1);
                *fresh25 = *component;
            }
            _ => {
                let fresh26 = string_binding;
                string_binding = string_binding.offset(1);
                *fresh26 = *component;
            }
        }
        component = component.offset(1);
    }
    return string_binding;
}

unsafe extern "C" fn escape_string_binding_componentW(
    mut string_binding: RPC_WSTR,
    mut component: *const WCHAR,
) -> RPC_WSTR {
    while *component != 0 {
        match *component as i32 {
            64 | 58 | 91 | 93 | 92 => {
                *string_binding = '\\' as u16;
                string_binding = string_binding.add(1);
                *string_binding = *component;
                string_binding = string_binding.add(1);
            }
            _ => {
                *string_binding = *component;
                string_binding = string_binding.add(1);
            }
        }
        component = component.add(1);
    }
    return string_binding;
}

unsafe extern "C" fn string_binding_find_delimiter(
    mut string_binding: *const ::core::ffi::c_uchar,
    mut delim: ::core::ffi::c_uchar,
) -> *const ::core::ffi::c_uchar {
    let mut next: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    next = string_binding;
    while *next != 0 {
        if *next as ::core::ffi::c_int == '\\' as i32 {
            next = next.offset(1);
        } else if *next as ::core::ffi::c_int == delim as ::core::ffi::c_int {
            return next;
        }
        next = next.offset(1);
    }
    return ::core::ptr::null::<::core::ffi::c_uchar>();
}

unsafe extern "C" fn string_binding_find_delimiterW(
    string_binding: *const WCHAR,
    delim: WCHAR,
) -> *const WCHAR {
    let mut next: *const WCHAR;
    next = string_binding;
    while *next != 0 {
        if *next == '\\' as u16 {
            next = next.offset(1);
            continue;
        }
        if *next == delim {
            return next;
        }
        next = next.offset(1);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn unescape_string_binding_component(
    mut string_binding: *const ::core::ffi::c_uchar,
    mut len: ::core::ffi::c_int,
) -> RPC_CSTR {
    let mut component: RPC_CSTR = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut p: RPC_CSTR = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    if len == -1 {
        len = strlen(string_binding as *const ::core::ffi::c_char) as ::core::ffi::c_int;
    }
    component = malloc(
        ((len + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uchar>() as size_t),
    ) as RPC_CSTR;
    if component.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
    p = component;
    while len > 0 {
        if *string_binding as ::core::ffi::c_int == '\\' as i32 {
            string_binding = string_binding.offset(1);
            len -= 1;
            let fresh15 = p;
            p = p.offset(1);
            *fresh15 = *string_binding;
        } else {
            let fresh16 = p;
            p = p.offset(1);
            *fresh16 = *string_binding;
        }
        string_binding = string_binding.offset(1);
        len -= 1;
    }
    *p = '\0' as i32 as ::core::ffi::c_uchar;
    return component;
}

unsafe extern "C" fn unescape_string_binding_componentW(
    mut string_binding: *const WCHAR,
    mut len: ::core::ffi::c_int,
) -> RPC_WSTR {
    let mut component: RPC_WSTR = ::core::ptr::null_mut::<::core::ffi::c_ushort>();
    let mut p: RPC_WSTR = ::core::ptr::null_mut::<::core::ffi::c_ushort>();
    if len == -1 {
        len = lstrlenW(string_binding as LPCWSTR);
    }
    component = malloc(
        ((len + 1) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_ushort>()),
    ) as RPC_WSTR;
    if component.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_ushort>();
    }
    p = component;
    while len > 0 {
        if *string_binding as ::core::ffi::c_int == '\\' as u16 as ::core::ffi::c_int {
            string_binding = string_binding.offset(1);
            len -= 1;
            let fresh17 = p;
            p = p.offset(1);
            *fresh17 = *string_binding as ::core::ffi::c_ushort;
        } else {
            let fresh18 = p;
            p = p.offset(1);
            *fresh18 = *string_binding as ::core::ffi::c_ushort;
        }
        string_binding = string_binding.offset(1);
        len -= 1;
    }
    *p = '\0' as u16 as ::core::ffi::c_ushort;
    return component;
}

#[no_mangle]
pub unsafe extern "system" fn RpcStringBindingComposeA(
    ObjUuid: RPC_CSTR,
    Protseq: RPC_CSTR,
    NetworkAddr: RPC_CSTR,
    Endpoint: RPC_CSTR,
    Options: RPC_CSTR,
    StringBinding: *mut RPC_CSTR,
) -> RPC_STATUS {
    let mut len: DWORD = 1;
    let mut data: RPC_CSTR = core::ptr::null_mut();

    /* overestimate for each component for escaping of delimiters */
    if !ObjUuid.is_null() && *ObjUuid != 0 {
        len = len.wrapping_add(
            (strlen(ObjUuid as *const i8) as DWORD)
                .wrapping_mul(2)
                .wrapping_add(1),
        );
    }
    if !Protseq.is_null() && *Protseq != 0 {
        len = len.wrapping_add(
            (strlen(Protseq as *const i8) as DWORD)
                .wrapping_mul(2)
                .wrapping_add(1),
        );
    }
    if !NetworkAddr.is_null() && *NetworkAddr != 0 {
        len = len.wrapping_add(
            (strlen(NetworkAddr as *const i8) as DWORD)
                .wrapping_mul(2),
        );
    }
    if !Endpoint.is_null() && *Endpoint != 0 {
        len = len.wrapping_add(
            (strlen(Endpoint as *const i8) as DWORD)
                .wrapping_mul(2)
                .wrapping_add(2),
        );
    }
    if !Options.is_null() && *Options != 0 {
        len = len.wrapping_add(
            (strlen(Options as *const i8) as DWORD)
                .wrapping_mul(2)
                .wrapping_add(2),
        );
    }

    data = malloc(len as usize) as RPC_CSTR;
    *StringBinding = data;

    if !ObjUuid.is_null() && *ObjUuid != 0 {
        data = escape_string_binding_component(data, ObjUuid as *const u8);
        let fresh19 = data;
        data = data.offset(1);
        *fresh19 = b'@';
    }
    if !Protseq.is_null() && *Protseq != 0 {
        data = escape_string_binding_component(data, Protseq as *const u8);
        let fresh20 = data;
        data = data.offset(1);
        *fresh20 = b':';
    }
    if !NetworkAddr.is_null() && *NetworkAddr != 0 {
        data = escape_string_binding_component(data, NetworkAddr as *const u8);
    }

    if (!Endpoint.is_null() && *Endpoint != 0) || (!Options.is_null() && *Options != 0) {
        let fresh21 = data;
        data = data.offset(1);
        *fresh21 = b'[';
        if !Endpoint.is_null() && *Endpoint != 0 {
            data = escape_string_binding_component(data, Endpoint as *const u8);
            if !Options.is_null() && *Options != 0 {
                let fresh22 = data;
                data = data.offset(1);
                *fresh22 = b',';
            }
        }
        if !Options.is_null() && *Options != 0 {
            data = escape_string_binding_component(data, Options as *const u8);
        }
        let fresh23 = data;
        data = data.offset(1);
        *fresh23 = b']';
    }
    *data = 0 as u8;

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcStringBindingComposeW(
    ObjUuid: RPC_WSTR,
    Protseq: RPC_WSTR,
    NetworkAddr: RPC_WSTR,
    Endpoint: RPC_WSTR,
    Options: RPC_WSTR,
    StringBinding: *mut RPC_WSTR,
) -> RPC_STATUS {
    let mut len: DWORD = 1;
    let mut data: RPC_WSTR;

    /* overestimate for each component for escaping of delimiters */
    if !ObjUuid.is_null() && *ObjUuid != 0 {
        len = len.wrapping_add(
            (lstrlenW(ObjUuid as LPCWSTR) * 2 + 1) as DWORD,
        );
    }
    if !Protseq.is_null() && *Protseq != 0 {
        len = len.wrapping_add(
            (lstrlenW(Protseq as LPCWSTR) * 2 + 1) as DWORD,
        );
    }
    if !NetworkAddr.is_null() && *NetworkAddr != 0 {
        len = len.wrapping_add(
            (lstrlenW(NetworkAddr as LPCWSTR) * 2) as DWORD,
        );
    }
    if !Endpoint.is_null() && *Endpoint != 0 {
        len = len.wrapping_add(
            (lstrlenW(Endpoint as LPCWSTR) * 2 + 2) as DWORD,
        );
    }
    if !Options.is_null() && *Options != 0 {
        len = len.wrapping_add(
            (lstrlenW(Options as LPCWSTR) * 2 + 2) as DWORD,
        );
    }

    data = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as RPC_WSTR;
    *StringBinding = data;

    if !ObjUuid.is_null() && *ObjUuid != 0 {
        data = escape_string_binding_componentW(data, ObjUuid as *const WCHAR);
        let fresh0 = data;
        data = data.offset(1);
        *fresh0 = '@' as u16;
    }
    if !Protseq.is_null() && *Protseq != 0 {
        data = escape_string_binding_componentW(data, Protseq as *const WCHAR);
        let fresh1 = data;
        data = data.offset(1);
        *fresh1 = ':' as u16;
    }
    if !NetworkAddr.is_null() && *NetworkAddr != 0 {
        data = escape_string_binding_componentW(data, NetworkAddr as *const WCHAR);
    }
    if (!Endpoint.is_null() && *Endpoint != 0) || (!Options.is_null() && *Options != 0) {
        let fresh2 = data;
        data = data.offset(1);
        *fresh2 = '[' as u16;
        if !Endpoint.is_null() && *Endpoint != 0 {
            data = escape_string_binding_componentW(data, Endpoint as *const WCHAR);
            if !Options.is_null() && *Options != 0 {
                let fresh3 = data;
                data = data.offset(1);
                *fresh3 = ',' as u16;
            }
        }
        if !Options.is_null() && *Options != 0 {
            data = escape_string_binding_componentW(data, Options as *const WCHAR);
        }
        let fresh4 = data;
        data = data.offset(1);
        *fresh4 = ']' as u16;
    }
    *data = 0;

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcStringBindingParseA(
    StringBinding: RPC_CSTR,
    ObjUuid: *mut RPC_CSTR,
    Protseq: *mut RPC_CSTR,
    NetworkAddr: *mut RPC_CSTR,
    Endpoint: *mut RPC_CSTR,
    Options: *mut RPC_CSTR,
) -> RPC_STATUS {
    let mut data: *const u8;
    let mut next: *const u8;
    static ep_opt: [u8; 10] = *b"endpoint=\0";
    let mut endpoint_already_found: BOOL = (FALSE) as BOOL;

    if !ObjUuid.is_null() {
        *ObjUuid = core::ptr::null_mut();
    }
    if !Protseq.is_null() {
        *Protseq = core::ptr::null_mut();
    }
    if !NetworkAddr.is_null() {
        *NetworkAddr = core::ptr::null_mut();
    }
    if !Endpoint.is_null() {
        *Endpoint = core::ptr::null_mut();
    }
    if !Options.is_null() {
        *Options = core::ptr::null_mut();
    }

    data = StringBinding as *const u8;

    'fail: {
        next = string_binding_find_delimiter(data, '@' as u8);
        if !next.is_null() {
            let mut uuid: UUID = core::mem::zeroed();
            let mut status: RPC_STATUS = 0;
            let str_uuid: RPC_CSTR = unescape_string_binding_component(data, next.offset_from(data) as i32);
            status = UuidFromStringA(str_uuid, &mut uuid);
            if status != RPC_S_OK {
                free((str_uuid).cast());
                return status;
            }
            if !ObjUuid.is_null() {
                *ObjUuid = str_uuid;
            } else {
                free(str_uuid as *mut core::ffi::c_void);
            }
            data = next.offset(1 as isize);
        }

        next = string_binding_find_delimiter(data, ':' as u8);
        if !next.is_null() {
            if !Protseq.is_null() {
                *Protseq = unescape_string_binding_component(data, next.offset_from(data) as i32);
            }
            data = next.offset(1 as isize);
        } else {
            break 'fail;
        }

        next = string_binding_find_delimiter(data, '[' as u8);
        if !next.is_null() {
            let mut close: *const u8;
            let mut opt: RPC_CSTR;

            if !NetworkAddr.is_null() {
                *NetworkAddr = unescape_string_binding_component(data, next.offset_from(data) as i32);
            }
            data = next.offset(1 as isize);
            close = string_binding_find_delimiter(data, ']' as u8);
            if close.is_null() {
                break 'fail;
            }

            /* tokenize options */
            while data < close {
                next = string_binding_find_delimiter(data, ',' as u8);
                if next.is_null() || next > close {
                    next = close;
                }
                /* FIXME: this is kind of inefficient */
                opt = unescape_string_binding_component(data, next.offset_from(data) as i32);
                data = next.offset(1 as isize);

                /* parse option */
                next = string_binding_find_delimiter(opt as *const u8, '=' as u8);
                if next.is_null() {
                    /* not an option, must be an endpoint */
                    if endpoint_already_found != 0 {
                        break 'fail;
                    }
                    if !Endpoint.is_null() {
                        *Endpoint = opt;
                    } else {
                        free(opt as *mut core::ffi::c_void);
                    }
                    endpoint_already_found = (TRUE) as BOOL;
                } else {
                    if strncmp(
                        opt as *const core::ffi::c_char,
                        core::ptr::addr_of!(ep_opt) as *const core::ffi::c_char,
                        strlen(core::ptr::addr_of!(ep_opt) as *const core::ffi::c_char),
                    ) == 0
                    {
                        /* endpoint option */
                        if endpoint_already_found != 0 {
                            break 'fail;
                        }
                        if !Endpoint.is_null() {
                            *Endpoint = unescape_string_binding_component(
                                next.offset(1 as isize),
                                -(1) as i32,
                            );
                        }
                        free(opt as *mut core::ffi::c_void);
                        endpoint_already_found = (TRUE) as BOOL;
                    } else {
                        /* network option */
                        if !Options.is_null() {
                            if !(*Options).is_null() {
                                /* FIXME: this is kind of inefficient */
                                *Options = RPCRT4_strconcatA(
                                    *Options as *mut core::ffi::c_char,
                                    opt as *mut core::ffi::c_char,
                                ) as *mut u8;
                                free(opt as *mut core::ffi::c_void);
                            } else {
                                *Options = opt;
                            }
                        } else {
                            free(opt as *mut core::ffi::c_void);
                        }
                    }
                }
            }

            data = close.offset(1 as isize);
            if *data != 0 {
                break 'fail;
            }
        } else if !NetworkAddr.is_null() {
            *NetworkAddr = unescape_string_binding_component(data, -(1) as i32);
        }

        return RPC_S_OK;
    }

    /* fail: */
    if !ObjUuid.is_null() {
        RpcStringFreeA(ObjUuid);
    }
    if !Protseq.is_null() {
        RpcStringFreeA(Protseq);
    }
    if !NetworkAddr.is_null() {
        RpcStringFreeA(NetworkAddr);
    }
    if !Endpoint.is_null() {
        RpcStringFreeA(Endpoint);
    }
    if !Options.is_null() {
        RpcStringFreeA(Options);
    }
    return (RPC_S_INVALID_STRING_BINDING) as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcStringBindingParseW(
    StringBinding: RPC_WSTR,
    ObjUuid: *mut RPC_WSTR,
    Protseq: *mut RPC_WSTR,
    NetworkAddr: *mut RPC_WSTR,
    Endpoint: *mut RPC_WSTR,
    Options: *mut RPC_WSTR,
) -> RPC_STATUS {
    let mut data: *const WCHAR = core::ptr::null();
    let mut next: *const WCHAR = core::ptr::null();
    let mut endpoint_already_found: BOOL = (FALSE) as BOOL;

    if !ObjUuid.is_null() {
        *ObjUuid = core::ptr::null_mut();
    }
    if !Protseq.is_null() {
        *Protseq = core::ptr::null_mut();
    }
    if !NetworkAddr.is_null() {
        *NetworkAddr = core::ptr::null_mut();
    }
    if !Endpoint.is_null() {
        *Endpoint = core::ptr::null_mut();
    }
    if !Options.is_null() {
        *Options = core::ptr::null_mut();
    }

    data = StringBinding as *const WCHAR;

    'fail: {
        next = string_binding_find_delimiterW(data, '@' as WCHAR);
        if !next.is_null() {
            let mut uuid: UUID = core::mem::zeroed();
            let mut status: RPC_STATUS;
            let str_uuid: RPC_WSTR = unescape_string_binding_componentW(data, next.offset_from(data) as i32);
            status = UuidFromStringW(str_uuid, core::ptr::addr_of_mut!(uuid));
            if status != RPC_S_OK {
                free(str_uuid as *mut core::ffi::c_void);
                return status;
            }
            if !ObjUuid.is_null() {
                *ObjUuid = str_uuid;
            } else {
                free(str_uuid as *mut core::ffi::c_void);
            }
            data = next.offset(1 as isize);
        }

        next = string_binding_find_delimiterW(data, ':' as WCHAR);
        if !next.is_null() {
            if !Protseq.is_null() {
                *Protseq = unescape_string_binding_componentW(data, next.offset_from(data) as i32);
            }
            data = next.offset(1 as isize);
        } else {
            break 'fail;
        }

        next = string_binding_find_delimiterW(data, '[' as WCHAR);
        if !next.is_null() {
            let mut close: *const WCHAR = core::ptr::null();
            let mut opt: RPC_WSTR = core::ptr::null_mut();

            if !NetworkAddr.is_null() {
                *NetworkAddr = unescape_string_binding_componentW(data, next.offset_from(data) as i32);
            }
            data = next.offset(1 as isize);
            close = string_binding_find_delimiterW(data, ']' as WCHAR);
            if close.is_null() {
                break 'fail;
            }

            /* tokenize options */
            while data < close {
                next = string_binding_find_delimiterW(data, ',' as WCHAR);
                if next.is_null() || next > close {
                    next = close;
                }
                /* FIXME: this is kind of inefficient */
                opt = unescape_string_binding_componentW(data, next.offset_from(data) as i32);
                data = next.offset(1 as isize);

                /* parse option */
                next = string_binding_find_delimiterW(opt as *const WCHAR, '=' as WCHAR);
                if next.is_null() {
                    /* not an option, must be an endpoint */
                    if endpoint_already_found != 0 {
                        break 'fail;
                    }
                    if !Endpoint.is_null() {
                        *Endpoint = opt;
                    } else {
                        free(opt as *mut core::ffi::c_void);
                    }
                    endpoint_already_found = (TRUE) as BOOL;
                } else {
                    if wcsncmp(
                        opt as *const WCHAR,
                        RUSTCONV_WSTR_FE0495F98B30.as_ptr(),
                        lstrlenW(RUSTCONV_WSTR_FE0495F98B30.as_ptr()) as usize,
                    ) == 0
                    {
                        /* endpoint option */
                        if endpoint_already_found != 0 {
                            break 'fail;
                        }
                        if !Endpoint.is_null() {
                            *Endpoint = unescape_string_binding_componentW(
                                next.offset(1 as isize),
                                -(1 as i32),
                            );
                        }
                        free(opt as *mut core::ffi::c_void);
                        endpoint_already_found = (TRUE) as BOOL;
                    } else {
                        /* network option */
                        if !Options.is_null() {
                            if !(*Options).is_null() {
                                /* FIXME: this is kind of inefficient */
                                *Options = RPCRT4_strconcatW(*Options, opt as LPCWSTR);
                                free(opt as *mut core::ffi::c_void);
                            } else {
                                *Options = opt;
                            }
                        } else {
                            free(opt as *mut core::ffi::c_void);
                        }
                    }
                }
            }

            data = close.offset(1 as isize);
            if *data != 0 {
                break 'fail;
            }
        } else if !NetworkAddr.is_null() {
            *NetworkAddr = unescape_string_binding_componentW(data, -(1 as i32));
        }

        return RPC_S_OK;
    }

    /* fail: */
    if !ObjUuid.is_null() {
        RpcStringFreeW(ObjUuid);
    }
    if !Protseq.is_null() {
        RpcStringFreeW(Protseq);
    }
    if !NetworkAddr.is_null() {
        RpcStringFreeW(NetworkAddr);
    }
    if !Endpoint.is_null() {
        RpcStringFreeW(Endpoint);
    }
    if !Options.is_null() {
        RpcStringFreeW(Options);
    }
    return (RPC_S_INVALID_STRING_BINDING) as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingFree(Binding: *mut RPC_BINDING_HANDLE) -> RPC_STATUS {
    let mut status: RPC_STATUS = 0;
    if !(*Binding).is_null() {
        status = RPCRT4_ReleaseBinding(*Binding as *mut RpcBinding);
    } else {
        status = RPC_S_INVALID_BINDING as RPC_STATUS;
    }
    if status == RPC_S_OK as RPC_STATUS {
        *Binding = core::ptr::null_mut();
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingVectorFree(BindingVector: *mut *mut RPC_BINDING_VECTOR) -> RPC_STATUS {
    let mut c: ULONG = 0;
    TRACE!("(%p)\n", BindingVector);
    while c < (**BindingVector).Count {
        RpcBindingFree((&raw mut (**BindingVector).BindingH as *mut RPC_BINDING_HANDLE).offset(c as isize) as *mut RPC_BINDING_HANDLE);
        c = c.wrapping_add(1);
    }
    free(*BindingVector as *mut core::ffi::c_void);
    *BindingVector = core::ptr::null_mut::<RPC_BINDING_VECTOR>();
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqObject(Binding: RPC_BINDING_HANDLE, ObjectUuid: *mut UUID) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;
    TRACE!(
        "(%p,%p) = %s\n",
        Binding,
        ObjectUuid,
        debugstr_guid(core::ptr::addr_of_mut!((*bind).ObjectUuid))
    );
    *ObjectUuid = (*bind).ObjectUuid;
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingSetObject(
    mut Binding: RPC_BINDING_HANDLE,
    mut ObjectUuid: *mut UUID,
) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;
    WINE_TRACE!("(%p,%s)\n", Binding, debugstr_guid(ObjectUuid));
    if (*bind).server != 0 {
        return (RPC_S_WRONG_KIND_OF_BINDING) as RPC_STATUS;
    }
    return RPCRT4_SetBindingObject(Binding as *mut RpcBinding, ObjectUuid);
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingFromStringBindingA(
    StringBinding: RPC_CSTR,
    Binding: *mut RPC_BINDING_HANDLE,
) -> RPC_STATUS {
    let mut ret: RPC_STATUS = 0;
    let mut bind: *mut RpcBinding = core::ptr::null_mut();
    let mut ObjectUuid: RPC_CSTR = core::ptr::null_mut();
    let mut Protseq: RPC_CSTR = core::ptr::null_mut();
    let mut NetworkAddr: RPC_CSTR = core::ptr::null_mut();
    let mut Endpoint: RPC_CSTR = core::ptr::null_mut();
    let mut Options: RPC_CSTR = core::ptr::null_mut();
    let mut Uuid: UUID = core::mem::zeroed();

    TRACE!("(%s,%p)\n", debugstr_a(StringBinding as *mut i8), Binding);

    ret = RpcStringBindingParseA(
        StringBinding,
        core::ptr::addr_of_mut!(ObjectUuid),
        core::ptr::addr_of_mut!(Protseq),
        core::ptr::addr_of_mut!(NetworkAddr),
        core::ptr::addr_of_mut!(Endpoint),
        core::ptr::addr_of_mut!(Options),
    );
    if ret != RPC_S_OK {
        return ret;
    }

    ret = UuidFromStringA(ObjectUuid, core::ptr::addr_of_mut!(Uuid));

    if ret == RPC_S_OK {
        ret = RPCRT4_CreateBindingA(
            core::ptr::addr_of_mut!(bind),
            (FALSE) as BOOL,
            Protseq as *mut i8 as LPCSTR,
        );
    }
    if ret == RPC_S_OK {
        ret = RPCRT4_SetBindingObject(bind, core::ptr::addr_of_mut!(Uuid));
        if ret == RPC_S_OK {
            ret = RPCRT4_CompleteBindingA(
                bind,
                NetworkAddr as *mut i8 as LPCSTR,
                Endpoint as *mut i8 as LPCSTR,
                Options as *mut i8 as LPCSTR,
            );
        }

        if ret == RPC_S_OK {
            *Binding = bind as RPC_BINDING_HANDLE;
        } else {
            RPCRT4_ReleaseBinding(bind);
        }
    }

    RpcStringFreeA(core::ptr::addr_of_mut!(Options));
    RpcStringFreeA(core::ptr::addr_of_mut!(Endpoint));
    RpcStringFreeA(core::ptr::addr_of_mut!(NetworkAddr));
    RpcStringFreeA(core::ptr::addr_of_mut!(Protseq));
    RpcStringFreeA(core::ptr::addr_of_mut!(ObjectUuid));

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingFromStringBindingW(
    StringBinding: RPC_WSTR,
    Binding: *mut RPC_BINDING_HANDLE,
) -> RPC_STATUS {
    let mut ret: RPC_STATUS = 0;
    let mut bind: *mut RpcBinding = core::ptr::null_mut();
    let mut ObjectUuid: RPC_WSTR = core::ptr::null_mut();
    let mut Protseq: RPC_WSTR = core::ptr::null_mut();
    let mut NetworkAddr: RPC_WSTR = core::ptr::null_mut();
    let mut Endpoint: RPC_WSTR = core::ptr::null_mut();
    let mut Options: RPC_WSTR = core::ptr::null_mut();
    let mut Uuid: UUID = core::mem::zeroed();

    TRACE!("(%s,%p)\n", debugstr_w(StringBinding as *const WCHAR), Binding);

    ret = RpcStringBindingParseW(
        StringBinding,
        core::ptr::addr_of_mut!(ObjectUuid),
        core::ptr::addr_of_mut!(Protseq),
        core::ptr::addr_of_mut!(NetworkAddr),
        core::ptr::addr_of_mut!(Endpoint),
        core::ptr::addr_of_mut!(Options),
    );
    if ret != RPC_S_OK {
        return ret;
    }

    ret = UuidFromStringW(ObjectUuid, core::ptr::addr_of_mut!(Uuid));

    if ret == RPC_S_OK {
        ret = RPCRT4_CreateBindingW(
            core::ptr::addr_of_mut!(bind),
            (FALSE) as BOOL,
            Protseq,
        );
    }
    if ret == RPC_S_OK {
        ret = RPCRT4_SetBindingObject(bind, core::ptr::addr_of_mut!(Uuid));
        if ret == RPC_S_OK {
            ret = RPCRT4_CompleteBindingW(bind, NetworkAddr, Endpoint, Options);
        }

        if ret == RPC_S_OK {
            *Binding = bind as RPC_BINDING_HANDLE;
        } else {
            RPCRT4_ReleaseBinding(bind);
        }
    }

    RpcStringFreeW(core::ptr::addr_of_mut!(Options));
    RpcStringFreeW(core::ptr::addr_of_mut!(Endpoint));
    RpcStringFreeW(core::ptr::addr_of_mut!(NetworkAddr));
    RpcStringFreeW(core::ptr::addr_of_mut!(Protseq));
    RpcStringFreeW(core::ptr::addr_of_mut!(ObjectUuid));

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingToStringBindingA(
    Binding: RPC_BINDING_HANDLE,
    StringBinding: *mut RPC_CSTR,
) -> RPC_STATUS {
    let mut ret: RPC_STATUS = 0;
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;
    let mut ObjectUuid: RPC_CSTR = core::ptr::null_mut::<u8>();
    WINE_TRACE!("(%p,%p)\n", Binding, StringBinding);
    if UuidIsNil(&raw mut (*bind).ObjectUuid, &raw mut ret) != 0 {
        ObjectUuid = core::ptr::null_mut::<u8>();
    } else {
        ret = UuidToStringA(&raw mut (*bind).ObjectUuid, &raw mut ObjectUuid);
        if ret != RPC_S_OK as RPC_STATUS {
            return ret;
        }
    }
    ret = RpcStringBindingComposeA(
        ObjectUuid,
        (*bind).Protseq as RPC_CSTR,
        (*bind).NetworkAddr as RPC_CSTR,
        (*bind).Endpoint as RPC_CSTR,
        core::ptr::null_mut::<u8>(),
        StringBinding,
    );
    RpcStringFreeA(&raw mut ObjectUuid);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingToStringBindingW(Binding: RPC_BINDING_HANDLE, StringBinding: *mut RPC_WSTR) -> RPC_STATUS {
    let mut ret: RPC_STATUS = 0;
    let mut str: *mut u8 = core::ptr::null_mut();
    TRACE!("(%p,%p)\n", Binding, StringBinding);
    ret = RpcBindingToStringBindingA(Binding, core::ptr::addr_of_mut!(str));
    *StringBinding = RPCRT4_strdupAtoW(str as *const i8 as LPCSTR) as RPC_WSTR;
    RpcStringFreeA(core::ptr::addr_of_mut!(str));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcBindingInqTransportType(
    Binding: RPC_BINDING_HANDLE,
    Type: *mut ::core::ffi::c_uint,
) -> RPC_STATUS {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        FIXME!("(%p,%p): stub\n", Binding, Type);
    }
    *Type = TRANSPORT_TYPE_LPC;
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcBindingSetAsync(
    Binding: RPC_BINDING_HANDLE,
    BlockingFn: RPC_BLOCKING_FN,
) -> RPC_STATUS {
    let bind: *mut RpcBinding = Binding as *mut RpcBinding;

    (*bind).BlockingFn = BlockingFn;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingCopy(
    SourceBinding: RPC_BINDING_HANDLE,
    DestinationBinding: *mut RPC_BINDING_HANDLE,
) -> RPC_STATUS {
    let mut DestBinding: *mut RpcBinding = core::ptr::null_mut();
    let SrcBinding: *mut RpcBinding = SourceBinding as *mut RpcBinding;
    let mut status: RPC_STATUS;

    status = RPCRT4_AllocBinding(&mut DestBinding, (*SrcBinding).server);
    if status != RPC_S_OK {
        return status;
    }

    (*DestBinding).ObjectUuid = (*SrcBinding).ObjectUuid;
    (*DestBinding).BlockingFn = (*SrcBinding).BlockingFn;
    (*DestBinding).Protseq =
        strdup((*SrcBinding).Protseq as *const core::ffi::c_char) as LPSTR;
    (*DestBinding).NetworkAddr =
        strdup((*SrcBinding).NetworkAddr as *const core::ffi::c_char) as LPSTR;
    (*DestBinding).Endpoint =
        strdup((*SrcBinding).Endpoint as *const core::ffi::c_char) as LPSTR;
    (*DestBinding).NetworkOptions =
        wcsdup((*SrcBinding).NetworkOptions as *const u16) as LPWSTR;
    (*DestBinding).CookieAuth =
        wcsdup((*SrcBinding).CookieAuth as *const u16) as LPWSTR;
    if !(*SrcBinding).Assoc.is_null() {
        (*(*SrcBinding).Assoc).refs += 1;
    }
    (*DestBinding).Assoc = (*SrcBinding).Assoc;

    if !(*SrcBinding).AuthInfo.is_null() {
        RpcAuthInfo_AddRef((*SrcBinding).AuthInfo);
    }
    (*DestBinding).AuthInfo = (*SrcBinding).AuthInfo;
    if !(*SrcBinding).QOS.is_null() {
        RpcQualityOfService_AddRef((*SrcBinding).QOS);
    }
    (*DestBinding).QOS = (*SrcBinding).QOS;

    *DestinationBinding = DestBinding as RPC_BINDING_HANDLE;
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingReset(Binding: RPC_BINDING_HANDLE) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;

    free((*bind).Endpoint as *mut core::ffi::c_void);
    (*bind).Endpoint = core::ptr::null_mut();
    if !(*bind).Assoc.is_null() {
        RpcAssoc_Release((*bind).Assoc as *mut RpcAssoc);
    }
    (*bind).Assoc = core::ptr::null_mut();

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcImpersonateClient(mut BindingHandle: RPC_BINDING_HANDLE) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = core::ptr::null_mut();
    TRACE!("(%p)\n", BindingHandle);
    if BindingHandle.is_null() {
        BindingHandle = I_RpcGetCurrentCallHandle();
    }
    if BindingHandle.is_null() {
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }
    bind = BindingHandle as *mut RpcBinding;
    if !(*bind).FromConn.is_null() {
        return rpcrt4_conn_impersonate_client((*bind).FromConn);
    }
    return (RPC_S_WRONG_KIND_OF_BINDING) as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcRevertToSelfEx(mut BindingHandle: RPC_BINDING_HANDLE) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = core::ptr::null_mut::<RpcBinding>();
    TRACE!("(%p)\n", BindingHandle);
    if BindingHandle.is_null() {
        BindingHandle = I_RpcGetCurrentCallHandle();
    }
    if BindingHandle.is_null() {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }
    bind = BindingHandle as *mut RpcBinding;
    if !(*bind).FromConn.is_null() {
        return rpcrt4_conn_revert_to_self((*bind).FromConn);
    }
    return RPC_S_WRONG_KIND_OF_BINDING as RPC_STATUS;
}

unsafe extern "C" fn has_nt_auth_identity(AuthnLevel: ULONG) -> BOOL {
    match AuthnLevel {
        RPC_C_AUTHN_GSS_NEGOTIATE | RPC_C_AUTHN_WINNT | RPC_C_AUTHN_GSS_KERBEROS => {
            return (TRUE) as BOOL;
        }
        _ => {
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn RpcAuthInfo_Create(mut AuthnLevel: ULONG, mut AuthnSvc: ULONG, mut cred: CredHandle, mut exp: TimeStamp, mut cbMaxToken: ULONG, mut identity: RPC_AUTH_IDENTITY_HANDLE, mut ret: *mut *mut RpcAuthInfo) -> RPC_STATUS {
    let mut AuthInfo: *mut RpcAuthInfo =
        malloc(::core::mem::size_of::<RpcAuthInfo>() as size_t) as *mut RpcAuthInfo;
    if AuthInfo.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }
    (*AuthInfo).refs = 1;
    (*AuthInfo).AuthnLevel = AuthnLevel;
    (*AuthInfo).AuthnSvc = AuthnSvc;
    (*AuthInfo).cred = cred;
    (*AuthInfo).exp = exp;
    (*AuthInfo).cbMaxToken = cbMaxToken;
    (*AuthInfo).identity = (identity).cast();
    (*AuthInfo).server_principal_name = ::core::ptr::null_mut::<WCHAR>();

    /* duplicate the SEC_WINNT_AUTH_IDENTITY structure, if applicable, to
     * enable better matching in RpcAuthInfo_IsEqual */
    if !identity.is_null() && has_nt_auth_identity(AuthnSvc) != 0 {
        let mut nt_identity: *const SEC_WINNT_AUTH_IDENTITY_W =
            identity as *const SEC_WINNT_AUTH_IDENTITY_W;
        (*AuthInfo).nt_identity =
            malloc(::core::mem::size_of::<SEC_WINNT_AUTH_IDENTITY_W>() as size_t)
                as *mut SEC_WINNT_AUTH_IDENTITY_W;
        if (*AuthInfo).nt_identity.is_null() {
            free(AuthInfo as *mut ::core::ffi::c_void);
            return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
        }

        (*(*AuthInfo).nt_identity).Flags = SEC_WINNT_AUTH_IDENTITY_UNICODE;
        if (*nt_identity).Flags & SEC_WINNT_AUTH_IDENTITY_UNICODE != 0 {
            (*(*AuthInfo).nt_identity).User = RPCRT4_strndupW(
                (*nt_identity).User as LPCWSTR,
                (*nt_identity).UserLength as INT,
            ) as *mut ::core::ffi::c_ushort;
        } else {
            (*(*AuthInfo).nt_identity).User = RPCRT4_strndupAtoW(
                (*nt_identity).User as LPCSTR,
                (*nt_identity).UserLength as INT,
            ) as *mut ::core::ffi::c_ushort;
        }
        (*(*AuthInfo).nt_identity).UserLength = (*nt_identity).UserLength;
        if (*nt_identity).Flags & SEC_WINNT_AUTH_IDENTITY_UNICODE != 0 {
            (*(*AuthInfo).nt_identity).Domain = RPCRT4_strndupW(
                (*nt_identity).Domain as LPCWSTR,
                (*nt_identity).DomainLength as INT,
            ) as *mut ::core::ffi::c_ushort;
        } else {
            (*(*AuthInfo).nt_identity).Domain = RPCRT4_strndupAtoW(
                (*nt_identity).Domain as LPCSTR,
                (*nt_identity).DomainLength as INT,
            ) as *mut ::core::ffi::c_ushort;
        }
        (*(*AuthInfo).nt_identity).DomainLength = (*nt_identity).DomainLength;
        if (*nt_identity).Flags & SEC_WINNT_AUTH_IDENTITY_UNICODE != 0 {
            (*(*AuthInfo).nt_identity).Password = RPCRT4_strndupW(
                (*nt_identity).Password as LPCWSTR,
                (*nt_identity).PasswordLength as INT,
            ) as *mut ::core::ffi::c_ushort;
        } else {
            (*(*AuthInfo).nt_identity).Password = RPCRT4_strndupAtoW(
                (*nt_identity).Password as LPCSTR,
                (*nt_identity).PasswordLength as INT,
            ) as *mut ::core::ffi::c_ushort;
        }
        (*(*AuthInfo).nt_identity).PasswordLength = (*nt_identity).PasswordLength;

        if (!(*nt_identity).User.is_null() && (*(*AuthInfo).nt_identity).User.is_null())
            || (!(*nt_identity).Domain.is_null() && (*(*AuthInfo).nt_identity).Domain.is_null())
            || (!(*nt_identity).Password.is_null() && (*(*AuthInfo).nt_identity).Password.is_null())
        {
            free((*(*AuthInfo).nt_identity).User as *mut ::core::ffi::c_void);
            free((*(*AuthInfo).nt_identity).Domain as *mut ::core::ffi::c_void);
            free((*(*AuthInfo).nt_identity).Password as *mut ::core::ffi::c_void);
            free((*AuthInfo).nt_identity as *mut ::core::ffi::c_void);
            free(AuthInfo as *mut ::core::ffi::c_void);
            return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
        }
    } else {
        (*AuthInfo).nt_identity = ::core::ptr::null_mut::<SEC_WINNT_AUTH_IDENTITY_W>();
    }
    *ret = AuthInfo;
    return RPC_S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn RpcAuthInfo_AddRef(AuthInfo: *mut RpcAuthInfo) -> ULONG {
    return InterlockedIncrement(
        core::ptr::addr_of_mut!((*AuthInfo).refs) as *mut ::core::ffi::c_long,
    ) as ULONG;
}
#[no_mangle]
pub unsafe extern "C" fn RpcAuthInfo_Release(AuthInfo: *mut RpcAuthInfo) -> ULONG {
    let mut refs: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*AuthInfo).refs) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refs == 0 {
        FreeCredentialsHandle(core::ptr::addr_of_mut!((*AuthInfo).cred));
        if !(*AuthInfo).nt_identity.is_null() {
            free((*(*AuthInfo).nt_identity).User as *mut ::core::ffi::c_void);
            free((*(*AuthInfo).nt_identity).Domain as *mut ::core::ffi::c_void);
            free((*(*AuthInfo).nt_identity).Password as *mut ::core::ffi::c_void);
            free((*AuthInfo).nt_identity as *mut ::core::ffi::c_void);
        }
        free((*AuthInfo).server_principal_name as *mut ::core::ffi::c_void);
        free(AuthInfo as *mut ::core::ffi::c_void);
    }

    return refs;
}
#[no_mangle]
pub unsafe extern "C" fn RpcAuthInfo_IsEqual(AuthInfo1: *const RpcAuthInfo, AuthInfo2: *const RpcAuthInfo) -> BOOL {
    if AuthInfo1 == AuthInfo2 {
        return (TRUE) as BOOL;
    }
    if AuthInfo1.is_null() || AuthInfo2.is_null() {
        return (FALSE) as BOOL;
    }
    if (*AuthInfo1).AuthnLevel != (*AuthInfo2).AuthnLevel
        || (*AuthInfo1).AuthnSvc != (*AuthInfo2).AuthnSvc
    {
        return (FALSE) as BOOL;
    }
    if (*AuthInfo1).identity == (*AuthInfo2).identity {
        return (TRUE) as BOOL;
    }
    if (*AuthInfo1).identity.is_null() || (*AuthInfo2).identity.is_null() {
        return (FALSE) as BOOL;
    }
    if has_nt_auth_identity((*AuthInfo1).AuthnSvc) != 0 {
        let identity1: *const SEC_WINNT_AUTH_IDENTITY_W = (*AuthInfo1).nt_identity;
        let identity2: *const SEC_WINNT_AUTH_IDENTITY_W = (*AuthInfo2).nt_identity;
        /* compare user names */
        if (*identity1).UserLength != (*identity2).UserLength
            || memcmp(
                (*identity1).User as *const ::core::ffi::c_void,
                (*identity2).User as *const ::core::ffi::c_void,
                (*identity1).UserLength as usize,
            ) != 0
        {
            return (FALSE) as BOOL;
        }
        /* compare domain names */
        if (*identity1).DomainLength != (*identity2).DomainLength
            || memcmp(
                (*identity1).Domain as *const ::core::ffi::c_void,
                (*identity2).Domain as *const ::core::ffi::c_void,
                (*identity1).DomainLength as usize,
            ) != 0
        {
            return (FALSE) as BOOL;
        }
        /* compare passwords */
        if (*identity1).PasswordLength != (*identity2).PasswordLength
            || memcmp(
                (*identity1).Password as *const ::core::ffi::c_void,
                (*identity2).Password as *const ::core::ffi::c_void,
                (*identity1).PasswordLength as usize,
            ) != 0
        {
            return (FALSE) as BOOL;
        }
    } else {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn RpcQualityOfService_Create(qos_src: *const RPC_SECURITY_QOS, unicode: BOOL, qos_dst: *mut *mut RpcQualityOfService) -> RPC_STATUS {
    let qos: *mut RpcQualityOfService = malloc(::core::mem::size_of::<RpcQualityOfService>() as size_t) as *mut RpcQualityOfService;

    if qos.is_null() {
        return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
    }

    (*qos).refs = 1 as LONG;
    (*qos).qos = malloc(::core::mem::size_of::<RPC_SECURITY_QOS_V2_W>() as size_t) as *mut RPC_SECURITY_QOS_V2_W;

    'error: {
        if (*qos).qos.is_null() {
            break 'error;
        }
        (*(*qos).qos).Version = (*qos_src).Version;
        (*(*qos).qos).Capabilities = (*qos_src).Capabilities;
        (*(*qos).qos).IdentityTracking = (*qos_src).IdentityTracking;
        (*(*qos).qos).ImpersonationType = (*qos_src).ImpersonationType;
        (*(*qos).qos).AdditionalSecurityInfoType = 0 as ULONG;

        if (*qos_src).Version >= 2 as ULONG {
            let qos_src2: *const RPC_SECURITY_QOS_V2_W = qos_src as *const RPC_SECURITY_QOS_V2_W;
            (*(*qos).qos).AdditionalSecurityInfoType = (*qos_src2).AdditionalSecurityInfoType;
            if (*qos_src2).AdditionalSecurityInfoType == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG {
                let http_credentials_src: *const RPC_HTTP_TRANSPORT_CREDENTIALS_W = (*qos_src2).u.HttpCredentials;
                let http_credentials_dst: *mut RPC_HTTP_TRANSPORT_CREDENTIALS_W =
                    malloc(::core::mem::size_of::<RPC_HTTP_TRANSPORT_CREDENTIALS_W>() as size_t) as *mut RPC_HTTP_TRANSPORT_CREDENTIALS_W;

                (*(*qos).qos).u.HttpCredentials = http_credentials_dst;
                if http_credentials_dst.is_null() {
                    break 'error;
                }
                (*http_credentials_dst).TransportCredentials = ::core::ptr::null_mut::<SEC_WINNT_AUTH_IDENTITY_W>();
                (*http_credentials_dst).Flags = (*http_credentials_src).Flags;
                (*http_credentials_dst).AuthenticationTarget = (*http_credentials_src).AuthenticationTarget;
                (*http_credentials_dst).NumberOfAuthnSchemes = (*http_credentials_src).NumberOfAuthnSchemes;
                (*http_credentials_dst).AuthnSchemes = ::core::ptr::null_mut::<ULONG>();
                (*http_credentials_dst).ServerCertificateSubject = ::core::ptr::null_mut::<::core::ffi::c_ushort>();

                if !(*http_credentials_src).TransportCredentials.is_null() {
                    (*http_credentials_dst).TransportCredentials = calloc(
                        (1 as size_t) as _,
                        (::core::mem::size_of::<SEC_WINNT_AUTH_IDENTITY_W>() as size_t) as _,
                    ) as *mut SEC_WINNT_AUTH_IDENTITY_W;
                    let cred_dst: *mut SEC_WINNT_AUTH_IDENTITY_W = (*http_credentials_dst).TransportCredentials;
                    if cred_dst.is_null() {
                        break 'error;
                    }
                    (*cred_dst).Flags = SEC_WINNT_AUTH_IDENTITY_UNICODE as ULONG;
                    if unicode != 0 {
                        let cred_src: *const SEC_WINNT_AUTH_IDENTITY_W = (*http_credentials_src).TransportCredentials;
                        (*cred_dst).UserLength = (*cred_src).UserLength;
                        (*cred_dst).PasswordLength = (*cred_src).PasswordLength;
                        (*cred_dst).DomainLength = (*cred_src).DomainLength;
                        (*cred_dst).User = RPCRT4_strndupW(
                            (*cred_src).User as LPCWSTR,
                            (*cred_src).UserLength as INT,
                        ) as *mut ::core::ffi::c_ushort;
                        (*cred_dst).Password = RPCRT4_strndupW(
                            (*cred_src).Password as LPCWSTR,
                            (*cred_src).PasswordLength as INT,
                        ) as *mut ::core::ffi::c_ushort;
                        (*cred_dst).Domain = RPCRT4_strndupW(
                            (*cred_src).Domain as LPCWSTR,
                            (*cred_src).DomainLength as INT,
                        ) as *mut ::core::ffi::c_ushort;
                    } else {
                        let cred_src_0: *const SEC_WINNT_AUTH_IDENTITY_A =
                            (*http_credentials_src).TransportCredentials as *const SEC_WINNT_AUTH_IDENTITY_A;
                        (*cred_dst).UserLength = MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            (*cred_src_0).User as *mut ::core::ffi::c_char as LPCSTR,
                            (*cred_src_0).UserLength as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<WCHAR>(),
                            0 as ::core::ffi::c_int,
                        ) as ULONG;
                        (*cred_dst).DomainLength = MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            (*cred_src_0).Domain as *mut ::core::ffi::c_char as LPCSTR,
                            (*cred_src_0).DomainLength as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<WCHAR>(),
                            0 as ::core::ffi::c_int,
                        ) as ULONG;
                        (*cred_dst).PasswordLength = MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            (*cred_src_0).Password as *mut ::core::ffi::c_char as LPCSTR,
                            (*cred_src_0).PasswordLength as ::core::ffi::c_int,
                            ::core::ptr::null_mut::<WCHAR>(),
                            0 as ::core::ffi::c_int,
                        ) as ULONG;
                        (*cred_dst).User = malloc(
                            ((*cred_dst).UserLength as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                        ) as *mut ::core::ffi::c_ushort;
                        (*cred_dst).Password = malloc(
                            ((*cred_dst).PasswordLength as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                        ) as *mut ::core::ffi::c_ushort;
                        (*cred_dst).Domain = malloc(
                            ((*cred_dst).DomainLength as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                        ) as *mut ::core::ffi::c_ushort;
                        if (*cred_dst).Password.is_null() || (*cred_dst).Domain.is_null() {
                            break 'error;
                        }
                        MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            (*cred_src_0).User as *mut ::core::ffi::c_char as LPCSTR,
                            (*cred_src_0).UserLength as ::core::ffi::c_int,
                            (*cred_dst).User as LPWSTR,
                            (*cred_dst).UserLength as ::core::ffi::c_int,
                        );
                        MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            (*cred_src_0).Domain as *mut ::core::ffi::c_char as LPCSTR,
                            (*cred_src_0).DomainLength as ::core::ffi::c_int,
                            (*cred_dst).Domain as LPWSTR,
                            (*cred_dst).DomainLength as ::core::ffi::c_int,
                        );
                        MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            (*cred_src_0).Password as *mut ::core::ffi::c_char as LPCSTR,
                            (*cred_src_0).PasswordLength as ::core::ffi::c_int,
                            (*cred_dst).Password as LPWSTR,
                            (*cred_dst).PasswordLength as ::core::ffi::c_int,
                        );
                    }
                }

                if (*http_credentials_src).NumberOfAuthnSchemes != 0 {
                    (*http_credentials_dst).AuthnSchemes = malloc(
                        ((*http_credentials_src).NumberOfAuthnSchemes as size_t)
                            .wrapping_mul(::core::mem::size_of::<ULONG>() as size_t),
                    ) as *mut ULONG;
                    if (*http_credentials_dst).AuthnSchemes.is_null() {
                        break 'error;
                    }
                    memcpy(
                        (*http_credentials_dst).AuthnSchemes as *mut ::core::ffi::c_void,
                        (*http_credentials_src).AuthnSchemes as *const ::core::ffi::c_void,
                        ((*http_credentials_src).NumberOfAuthnSchemes as size_t)
                            .wrapping_mul(::core::mem::size_of::<ULONG>() as size_t),
                    );
                }

                if !(*http_credentials_src).ServerCertificateSubject.is_null() {
                    if unicode != 0 {
                        (*http_credentials_dst).ServerCertificateSubject = RPCRT4_strndupW(
                            (*http_credentials_src).ServerCertificateSubject as LPCWSTR,
                            lstrlenW(
                                (*http_credentials_src).ServerCertificateSubject as LPCWSTR,
                            ) as INT,
                        ) as *mut ::core::ffi::c_ushort;
                    } else {
                        (*http_credentials_dst).ServerCertificateSubject = RPCRT4_strdupAtoW(
                            (*http_credentials_src).ServerCertificateSubject as *mut ::core::ffi::c_char as LPCSTR,
                        ) as *mut ::core::ffi::c_ushort;
                    }
                    if (*http_credentials_dst).ServerCertificateSubject.is_null() {
                        break 'error;
                    }
                }
            }
        }

        *qos_dst = qos;
        return RPC_S_OK as RPC_STATUS;
    }

    // error:
    if !(*qos).qos.is_null() {
        if (*(*qos).qos).AdditionalSecurityInfoType == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG
            && !(*(*qos).qos).u.HttpCredentials.is_null()
        {
            if !(*(*(*qos).qos).u.HttpCredentials).TransportCredentials.is_null() {
                free(
                    (*(*(*(*qos).qos).u.HttpCredentials).TransportCredentials).User as *mut ::core::ffi::c_void,
                );
                free(
                    (*(*(*(*qos).qos).u.HttpCredentials).TransportCredentials).Domain as *mut ::core::ffi::c_void,
                );
                free(
                    (*(*(*(*qos).qos).u.HttpCredentials).TransportCredentials).Password as *mut ::core::ffi::c_void,
                );
                free(
                    (*(*(*qos).qos).u.HttpCredentials).TransportCredentials as *mut ::core::ffi::c_void,
                );
            }
            free(
                (*(*(*qos).qos).u.HttpCredentials).AuthnSchemes as *mut ::core::ffi::c_void,
            );
            free(
                (*(*(*qos).qos).u.HttpCredentials).ServerCertificateSubject as *mut ::core::ffi::c_void,
            );
            free((*(*qos).qos).u.HttpCredentials as *mut ::core::ffi::c_void);
        }
        free((*qos).qos as *mut ::core::ffi::c_void);
    }
    free(qos as *mut ::core::ffi::c_void);
    return RPC_S_OUT_OF_RESOURCES as RPC_STATUS;
}
#[no_mangle]
pub unsafe extern "C" fn RpcQualityOfService_AddRef(qos: *mut RpcQualityOfService) -> ULONG {
    return InterlockedIncrement(core::ptr::addr_of_mut!((*qos).refs)) as ULONG;
}
#[no_mangle]
pub unsafe extern "C" fn RpcQualityOfService_Release(qos: *mut RpcQualityOfService) -> ULONG {
    let mut refs: ULONG = InterlockedDecrement(&raw mut (*qos).refs as *mut ::core::ffi::c_long) as ULONG;

    if refs == 0 {
        if (*(*qos).qos).AdditionalSecurityInfoType == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG {
            if !(*(*(*qos).qos).u.HttpCredentials).TransportCredentials.is_null() {
                free((*(*(*(*qos).qos).u.HttpCredentials).TransportCredentials).User as *mut ::core::ffi::c_void);
                free((*(*(*(*qos).qos).u.HttpCredentials).TransportCredentials).Domain as *mut ::core::ffi::c_void);
                free((*(*(*(*qos).qos).u.HttpCredentials).TransportCredentials).Password as *mut ::core::ffi::c_void);
                free((*(*(*qos).qos).u.HttpCredentials).TransportCredentials as *mut ::core::ffi::c_void);
            }
            free((*(*(*qos).qos).u.HttpCredentials).AuthnSchemes as *mut ::core::ffi::c_void);
            free((*(*(*qos).qos).u.HttpCredentials).ServerCertificateSubject as *mut ::core::ffi::c_void);
            free((*(*qos).qos).u.HttpCredentials as *mut ::core::ffi::c_void);
        }
        free((*qos).qos as *mut ::core::ffi::c_void);
        free(qos as *mut ::core::ffi::c_void);
    }
    return refs;
}
#[no_mangle]
pub unsafe extern "C" fn RpcQualityOfService_IsEqual(
    qos1: *const RpcQualityOfService,
    qos2: *const RpcQualityOfService,
) -> BOOL {
    if qos1 == qos2 {
        return (TRUE) as BOOL;
    }
    if qos1.is_null() || qos2.is_null() {
        return (FALSE) as BOOL;
    }
    TRACE!(
        "qos1 = {{ %ld %ld %ld %ld }}, qos2 = {{ %ld %ld %ld %ld }}\n",
        (*(*qos1).qos).Capabilities,
        (*(*qos1).qos).IdentityTracking,
        (*(*qos1).qos).ImpersonationType,
        (*(*qos1).qos).AdditionalSecurityInfoType,
        (*(*qos2).qos).Capabilities,
        (*(*qos2).qos).IdentityTracking,
        (*(*qos2).qos).ImpersonationType,
        (*(*qos2).qos).AdditionalSecurityInfoType
    );
    if (*(*qos1).qos).Capabilities != (*(*qos2).qos).Capabilities
        || (*(*qos1).qos).IdentityTracking != (*(*qos2).qos).IdentityTracking
        || (*(*qos1).qos).ImpersonationType != (*(*qos2).qos).ImpersonationType
        || (*(*qos1).qos).AdditionalSecurityInfoType != (*(*qos2).qos).AdditionalSecurityInfoType
    {
        return (FALSE) as BOOL;
    }
    if (*(*qos1).qos).AdditionalSecurityInfoType == RPC_C_AUTHN_INFO_TYPE_HTTP as ULONG {
        let mut http_credentials1: *const RPC_HTTP_TRANSPORT_CREDENTIALS_W =
            (*(*qos1).qos).u.HttpCredentials;
        let mut http_credentials2: *const RPC_HTTP_TRANSPORT_CREDENTIALS_W =
            (*(*qos2).qos).u.HttpCredentials;
        if (*http_credentials1).Flags != (*http_credentials2).Flags {
            return (FALSE) as BOOL;
        }
        if (*http_credentials1).AuthenticationTarget != (*http_credentials2).AuthenticationTarget {
            return (FALSE) as BOOL;
        }
        if (*http_credentials1).NumberOfAuthnSchemes != (*http_credentials2).NumberOfAuthnSchemes {
            return (FALSE) as BOOL;
        }
        if ((*http_credentials1).AuthnSchemes.is_null()
            && !(*http_credentials2).AuthnSchemes.is_null())
            || (!(*http_credentials1).AuthnSchemes.is_null()
                && (*http_credentials2).AuthnSchemes.is_null())
        {
            return (FALSE) as BOOL;
        }
        if memcmp(
            (*http_credentials1).AuthnSchemes as *const ::core::ffi::c_void,
            (*http_credentials2).AuthnSchemes as *const ::core::ffi::c_void,
            ((*http_credentials1).NumberOfAuthnSchemes as size_t)
                .wrapping_mul({
                    let _ = 0;
                    ::core::mem::size_of::<ULONG>() as size_t
                }),
        ) != 0
        {
            return (FALSE) as BOOL;
        }
        /* server certificate subject not currently used */
        if (*http_credentials1).TransportCredentials != (*http_credentials2).TransportCredentials {
            let mut identity1: *const SEC_WINNT_AUTH_IDENTITY_W =
                (*http_credentials1).TransportCredentials;
            let mut identity2: *const SEC_WINNT_AUTH_IDENTITY_W =
                (*http_credentials2).TransportCredentials;
            if identity1.is_null() || identity2.is_null() {
                return (FALSE) as BOOL;
            }
            /* compare user names */
            if (*identity1).UserLength != (*identity2).UserLength
                || memcmp(
                    (*identity1).User as *const ::core::ffi::c_void,
                    (*identity2).User as *const ::core::ffi::c_void,
                    (*identity1).UserLength as size_t,
                ) != 0
            {
                return (FALSE) as BOOL;
            }
            /* compare domain names */
            if (*identity1).DomainLength != (*identity2).DomainLength
                || memcmp(
                    (*identity1).Domain as *const ::core::ffi::c_void,
                    (*identity2).Domain as *const ::core::ffi::c_void,
                    (*identity1).DomainLength as size_t,
                ) != 0
            {
                return (FALSE) as BOOL;
            }
            /* compare passwords */
            if (*identity1).PasswordLength != (*identity2).PasswordLength
                || memcmp(
                    (*identity1).Password as *const ::core::ffi::c_void,
                    (*identity2).Password as *const ::core::ffi::c_void,
                    (*identity1).PasswordLength as size_t,
                ) != 0
            {
                return (FALSE) as BOOL;
            }
        }
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RpcRevertToSelf() -> RPC_STATUS {
    // TRACE("\n");
    RpcRevertToSelfEx(core::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn RpcMgmtSetComTimeout(
    BindingHandle: RPC_BINDING_HANDLE,
    Timeout: u32,
) -> RPC_STATUS {
    // FIXME("(%p, %d): stub\n", BindingHandle, Timeout);
    RPC_S_OK
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthInfoExA(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: *mut RPC_CSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthIdentity: *mut RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvc: *mut ULONG,
    RpcQosVersion: ULONG,
    SecurityQOS: *mut RPC_SECURITY_QOS,
) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut principal: RPC_WSTR = core::mem::zeroed();

    status = RpcBindingInqAuthInfoExW(
        Binding,
        if !ServerPrincName.is_null() {
            core::ptr::addr_of_mut!(principal)
        } else {
            core::ptr::null_mut()
        },
        AuthnLevel,
        AuthnSvc,
        AuthIdentity,
        AuthzSvc,
        RpcQosVersion,
        SecurityQOS,
    );
    if status == RPC_S_OK && !ServerPrincName.is_null() {
        *ServerPrincName = RPCRT4_strdupWtoA(principal) as RPC_CSTR;
        RpcStringFreeW(core::ptr::addr_of_mut!(principal));
        if (*ServerPrincName).is_null() {
            return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
        }
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthInfoExW(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: *mut RPC_WSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthIdentity: *mut RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvc: *mut ULONG,
    RpcQosVersion: ULONG,
    SecurityQOS: *mut RPC_SECURITY_QOS,
) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;

    if (*bind).AuthInfo.is_null() {
        return (RPC_S_BINDING_HAS_NO_AUTH) as RPC_STATUS;
    }

    if !SecurityQOS.is_null() {
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    if !ServerPrincName.is_null() {
        if !(*(*bind).AuthInfo).server_principal_name.is_null() {
            *ServerPrincName = wcsdup((*(*bind).AuthInfo).server_principal_name as *const wchar_t) as RPC_WSTR;
            if (*ServerPrincName).is_null() {
                return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
            }
        } else {
            *ServerPrincName = ::core::ptr::null_mut::<::core::ffi::c_ushort>();
        }
    }
    if !AuthnLevel.is_null() {
        *AuthnLevel = (*(*bind).AuthInfo).AuthnLevel;
    }
    if !AuthnSvc.is_null() {
        *AuthnSvc = (*(*bind).AuthInfo).AuthnSvc;
    }
    if !AuthIdentity.is_null() {
        *AuthIdentity = (*(*bind).AuthInfo).identity as RPC_AUTH_IDENTITY_HANDLE;
    }
    if !AuthzSvc.is_null() {
        *AuthzSvc = RPC_C_AUTHZ_NONE;
    }

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthInfoA(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: *mut RPC_CSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthIdentity: *mut RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvc: *mut ULONG,
) -> RPC_STATUS {
    return RpcBindingInqAuthInfoExA(
        Binding,
        ServerPrincName,
        AuthnLevel,
        AuthnSvc,
        AuthIdentity,
        AuthzSvc,
        0 as ULONG,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthInfoW(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: *mut RPC_WSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthIdentity: *mut RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvc: *mut ULONG,
) -> RPC_STATUS {
    return RpcBindingInqAuthInfoExW(Binding, ServerPrincName, AuthnLevel, AuthnSvc, AuthIdentity,
                                    AuthzSvc, 0, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthClientA(
    ClientBinding: RPC_BINDING_HANDLE,
    Privs: *mut RPC_AUTHZ_HANDLE,
    ServerPrincName: *mut RPC_CSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthzSvc: *mut ULONG,
) -> RPC_STATUS {
    return RpcBindingInqAuthClientExA(
        ClientBinding,
        Privs,
        ServerPrincName,
        AuthnLevel,
        AuthnSvc,
        AuthzSvc,
        0,
    );
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthClientW(
    ClientBinding: RPC_BINDING_HANDLE,
    Privs: *mut RPC_AUTHZ_HANDLE,
    ServerPrincName: *mut RPC_WSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthzSvc: *mut ULONG,
) -> RPC_STATUS {
    return RpcBindingInqAuthClientExW(ClientBinding, Privs, ServerPrincName, AuthnLevel,
                                      AuthnSvc, AuthzSvc, 0);
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthClientExA(
    ClientBinding: RPC_BINDING_HANDLE,
    Privs: *mut RPC_AUTHZ_HANDLE,
    ServerPrincName: *mut RPC_CSTR,
    AuthnLevel: *mut ULONG,
    AuthnSvc: *mut ULONG,
    AuthzSvc: *mut ULONG,
    Flags: ULONG,
) -> RPC_STATUS {
    let mut status: RPC_STATUS;
    let mut principal: RPC_WSTR = core::mem::zeroed();

    TRACE!(
        "%p %p %p %p %p %p 0x%lx\n",
        ClientBinding,
        Privs,
        ServerPrincName,
        AuthnLevel,
        AuthnSvc,
        AuthzSvc,
        Flags
    );

    status = RpcBindingInqAuthClientExW(
        ClientBinding,
        Privs,
        if !ServerPrincName.is_null() {
            &raw mut principal
        } else {
            core::ptr::null_mut::<RPC_WSTR>()
        },
        AuthnLevel,
        AuthnSvc,
        AuthzSvc,
        Flags,
    );
    if status == RPC_S_OK && !ServerPrincName.is_null() {
        *ServerPrincName = RPCRT4_strdupWtoA(principal as LPCWSTR) as RPC_CSTR;
        if (*ServerPrincName).is_null() && !principal.is_null() {
            status = (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
        }
        RpcStringFreeW(&raw mut principal);
    }

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingInqAuthClientExW(
    mut ClientBinding: RPC_BINDING_HANDLE,
    mut Privs: *mut RPC_AUTHZ_HANDLE,
    mut ServerPrincName: *mut RPC_WSTR,
    mut AuthnLevel: *mut ULONG,
    mut AuthnSvc: *mut ULONG,
    mut AuthzSvc: *mut ULONG,
    mut Flags: ULONG,
) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = core::ptr::null_mut();

    if ClientBinding.is_null() {
        ClientBinding = I_RpcGetCurrentCallHandle();
    }
    if ClientBinding.is_null() {
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    bind = ClientBinding as *mut RpcBinding;
    if (*bind).FromConn.is_null() {
        return (RPC_S_INVALID_BINDING) as RPC_STATUS;
    }

    return rpcrt4_conn_inquire_auth_client(
        (*bind).FromConn,
        Privs,
        ServerPrincName,
        AuthnLevel,
        AuthnSvc,
        AuthzSvc,
        Flags,
    );
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingServerFromClient(
    ClientBinding: RPC_BINDING_HANDLE,
    ServerBinding: *mut RPC_BINDING_HANDLE,
) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = ClientBinding as *mut RpcBinding;
    let mut NewBinding: *mut RpcBinding = core::ptr::null_mut::<RpcBinding>();

    if bind.is_null() {
        bind = I_RpcGetCurrentCallHandle() as *mut RpcBinding;
    }

    if (*bind).server == 0 {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }

    RPCRT4_AllocBinding(core::ptr::addr_of_mut!(NewBinding), (TRUE) as BOOL);
    (*NewBinding).Protseq = strdup((*bind).Protseq as *const core::ffi::c_char) as LPSTR;
    (*NewBinding).NetworkAddr = strdup((*bind).NetworkAddr as *const core::ffi::c_char) as LPSTR;

    *ServerBinding = NewBinding as RPC_BINDING_HANDLE;

    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingSetAuthInfoExA(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: RPC_CSTR,
    mut AuthnLevel: ULONG,
    mut AuthnSvc: ULONG,
    AuthIdentity: RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvr: ULONG,
    SecurityQos: *mut RPC_SECURITY_QOS,
) -> RPC_STATUS {
    let bind: *mut RpcBinding = Binding as *mut RpcBinding;
    let mut r: SECURITY_STATUS = 0;
    let mut cred: CredHandle = core::mem::zeroed();
    let mut exp: TimeStamp = core::mem::zeroed();
    let mut package_count: ULONG = 0;
    let mut i: ULONG = 0;
    let mut packages: PSecPkgInfoA = core::ptr::null_mut();
    let mut cbMaxToken: ULONG = 0;

    TRACE!(
        "%p %s %lu %lu %p %lu %p\n",
        Binding,
        debugstr_a(ServerPrincName as *const core::ffi::c_char),
        AuthnLevel,
        AuthnSvc,
        AuthIdentity,
        AuthzSvr,
        SecurityQos
    );

    if !SecurityQos.is_null() {
        let mut status: RPC_STATUS = 0;

        TRACE!(
            "SecurityQos { Version=%ld, Capabilities=0x%lx, IdentityTracking=%ld, ImpersonationLevel=%ld\n",
            (*SecurityQos).Version,
            (*SecurityQos).Capabilities,
            (*SecurityQos).IdentityTracking,
            (*SecurityQos).ImpersonationType
        );

        if (*SecurityQos).Version >= 2 {
            let SecurityQos2: *const RPC_SECURITY_QOS_V2_A =
                SecurityQos as *const RPC_SECURITY_QOS_V2_A;

            TRACE!(
                ", AdditionalSecurityInfoType=%ld\n",
                (*SecurityQos2).AdditionalSecurityInfoType
            );

            if (*SecurityQos2).AdditionalSecurityInfoType == RPC_C_AUTHN_INFO_TYPE_HTTP {
                TRACE!(
                    ", { %p, 0x%lx, %ld, %ld, %p(%lu), %s }",
                    (*(*SecurityQos2).u.HttpCredentials).TransportCredentials,
                    (*(*SecurityQos2).u.HttpCredentials).Flags,
                    (*(*SecurityQos2).u.HttpCredentials).AuthenticationTarget,
                    (*(*SecurityQos2).u.HttpCredentials).NumberOfAuthnSchemes,
                    (*(*SecurityQos2).u.HttpCredentials).AuthnSchemes,
                    if !(*(*SecurityQos2).u.HttpCredentials).AuthnSchemes.is_null() {
                        *(*(*SecurityQos2).u.HttpCredentials).AuthnSchemes
                    } else {
                        0
                    },
                    (*(*SecurityQos2).u.HttpCredentials).ServerCertificateSubject
                );
            }
        }

        TRACE!("}\n");

        status = RpcQualityOfService_Create(
            SecurityQos,
            (FALSE) as BOOL,
            &raw mut (*bind).QOS,
        );
        if status != RPC_S_OK {
            return status;
        }
    } else {
        if !(*bind).QOS.is_null() {
            RpcQualityOfService_Release((*bind).QOS);
        }
        (*bind).QOS = core::ptr::null_mut();
    }

    if AuthnSvc == RPC_C_AUTHN_DEFAULT {
        AuthnSvc = RPC_C_AUTHN_WINNT;
    }

    /* FIXME: the mapping should probably be retrieved using SSPI somehow */
    if AuthnLevel == RPC_C_AUTHN_LEVEL_DEFAULT {
        AuthnLevel = RPC_C_AUTHN_LEVEL_NONE;
    }

    if (AuthnLevel == RPC_C_AUTHN_LEVEL_NONE) || (AuthnSvc == RPC_C_AUTHN_NONE) {
        if !(*bind).AuthInfo.is_null() {
            RpcAuthInfo_Release((*bind).AuthInfo);
        }
        (*bind).AuthInfo = core::ptr::null_mut();
        return RPC_S_OK;
    }

    if AuthnLevel > RPC_C_AUTHN_LEVEL_PKT_PRIVACY {
        FIXME!("unknown AuthnLevel %lu\n", AuthnLevel);
        return (RPC_S_UNKNOWN_AUTHN_LEVEL) as RPC_STATUS;
    }

    /* RPC_C_AUTHN_WINNT ignores the AuthzSvr parameter */
    if AuthzSvr != 0 && AuthnSvc != RPC_C_AUTHN_WINNT {
        FIXME!("unsupported AuthzSvr %lu\n", AuthzSvr);
        return (RPC_S_UNKNOWN_AUTHZ_SERVICE) as RPC_STATUS;
    }

    r = EnumerateSecurityPackagesA(&raw mut package_count, &raw mut packages);
    if r != SEC_E_OK {
        ERR!("EnumerateSecurityPackagesA failed with error 0x%08lx\n", r);
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }

    while i < package_count {
        if (*packages.offset(i as isize)).wRPCID as ULONG == AuthnSvc {
            break;
        }
        i = i.wrapping_add(1);
    }

    if i == package_count {
        FIXME!("unsupported AuthnSvc %lu\n", AuthnSvc);
        FreeContextBuffer(packages as PVOID);
        return (RPC_S_UNKNOWN_AUTHN_SERVICE) as RPC_STATUS;
    }

    TRACE!(
        "found package %s for service %lu\n",
        (*packages.offset(i as isize)).Name,
        AuthnSvc
    );

    r = AcquireCredentialsHandleA(
        core::ptr::null_mut(),
        (*packages.offset(i as isize)).Name,
        SECPKG_CRED_OUTBOUND,
        core::ptr::null_mut(),
        AuthIdentity as PVOID,
        None,
        core::ptr::null_mut(),
        &raw mut cred,
        &raw mut exp,
    );
    cbMaxToken = (*packages.offset(i as isize)).cbMaxToken;
    FreeContextBuffer(packages as PVOID);
    if r == (ERROR_SUCCESS as SECURITY_STATUS) {
        let mut new_auth_info: *mut RpcAuthInfo = core::ptr::null_mut();
        r = RpcAuthInfo_Create(
            AuthnLevel,
            AuthnSvc,
            cred,
            exp,
            cbMaxToken,
            AuthIdentity,
            &raw mut new_auth_info,
        ) as SECURITY_STATUS;
        if r == RPC_S_OK {
            (*new_auth_info).server_principal_name =
                RPCRT4_strdupAtoW(ServerPrincName as LPCSTR);
            if ServerPrincName.is_null() || !(*new_auth_info).server_principal_name.is_null() {
                if !(*bind).AuthInfo.is_null() {
                    RpcAuthInfo_Release((*bind).AuthInfo);
                }
                (*bind).AuthInfo = new_auth_info;
            } else {
                RpcAuthInfo_Release(new_auth_info);
                r = (RPC_S_OUT_OF_MEMORY) as SECURITY_STATUS;
            }
        } else {
            FreeCredentialsHandle(&raw mut cred);
        }
        return r as RPC_STATUS;
    } else {
        ERR!("AcquireCredentialsHandleA failed with error 0x%08lx\n", r);
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingSetAuthInfoExW(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: RPC_WSTR,
    mut AuthnLevel: ULONG,
    mut AuthnSvc: ULONG,
    AuthIdentity: RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvr: ULONG,
    SecurityQos: *mut RPC_SECURITY_QOS,
) -> RPC_STATUS {
    let mut bind: *mut RpcBinding = Binding as *mut RpcBinding;
    let mut r: SECURITY_STATUS = 0;
    let mut cred: CredHandle = core::mem::zeroed();
    let mut exp: TimeStamp = core::mem::zeroed();
    let mut package_count: ULONG = 0;
    let mut i: ULONG = 0;
    let mut packages: PSecPkgInfoW = core::ptr::null_mut();
    let mut cbMaxToken: ULONG = 0;

    TRACE!(
        "%p %s %lu %lu %p %lu %p\n",
        Binding,
        debugstr_w(ServerPrincName as *const WCHAR),
        AuthnLevel,
        AuthnSvc,
        AuthIdentity,
        AuthzSvr,
        SecurityQos
    );

    if !SecurityQos.is_null() {
        let mut status: RPC_STATUS = 0;
        TRACE!(
            "SecurityQos { Version=%ld, Capabilities=0x%lx, IdentityTracking=%ld, ImpersonationLevel=%ld\n",
            (*SecurityQos).Version,
            (*SecurityQos).Capabilities,
            (*SecurityQos).IdentityTracking,
            (*SecurityQos).ImpersonationType
        );
        if (*SecurityQos).Version >= 2 {
            let SecurityQos2: *const RPC_SECURITY_QOS_V2_W =
                SecurityQos as *const RPC_SECURITY_QOS_V2_W;
            TRACE!(
                ", AdditionalSecurityInfoType=%ld\n",
                (*SecurityQos2).AdditionalSecurityInfoType
            );
            if (*SecurityQos2).AdditionalSecurityInfoType == RPC_C_AUTHN_INFO_TYPE_HTTP {
                TRACE!(
                    ", { %p, 0x%lx, %ld, %ld, %p(%lu), %s }",
                    (*(*SecurityQos2).u.HttpCredentials).TransportCredentials,
                    (*(*SecurityQos2).u.HttpCredentials).Flags,
                    (*(*SecurityQos2).u.HttpCredentials).AuthenticationTarget,
                    (*(*SecurityQos2).u.HttpCredentials).NumberOfAuthnSchemes,
                    (*(*SecurityQos2).u.HttpCredentials).AuthnSchemes,
                    if !(*(*SecurityQos2).u.HttpCredentials).AuthnSchemes.is_null() {
                        *(*(*SecurityQos2).u.HttpCredentials).AuthnSchemes
                    } else {
                        0 as ULONG
                    },
                    debugstr_w((*(*SecurityQos2).u.HttpCredentials).ServerCertificateSubject)
                );
            }
        }
        TRACE!("}\n");
        status = RpcQualityOfService_Create(
            SecurityQos,
            (TRUE) as BOOL,
            core::ptr::addr_of_mut!((*bind).QOS),
        );
        if status != RPC_S_OK {
            return status;
        }
    } else {
        if (*bind).QOS.is_null() == false {
            RpcQualityOfService_Release((*bind).QOS);
        }
        (*bind).QOS = core::ptr::null_mut();
    }

    if AuthnSvc == RPC_C_AUTHN_DEFAULT {
        AuthnSvc = RPC_C_AUTHN_WINNT;
    }

    /* FIXME: the mapping should probably be retrieved using SSPI somehow */
    if AuthnLevel == RPC_C_AUTHN_LEVEL_DEFAULT {
        AuthnLevel = RPC_C_AUTHN_LEVEL_NONE;
    }

    if AuthnLevel == RPC_C_AUTHN_LEVEL_NONE || AuthnSvc == RPC_C_AUTHN_NONE {
        if !(*bind).AuthInfo.is_null() {
            RpcAuthInfo_Release((*bind).AuthInfo);
        }
        (*bind).AuthInfo = core::ptr::null_mut();
        return RPC_S_OK;
    }

    if AuthnLevel > RPC_C_AUTHN_LEVEL_PKT_PRIVACY {
        FIXME!("unknown AuthnLevel %lu\n", AuthnLevel);
        return (RPC_S_UNKNOWN_AUTHN_LEVEL) as RPC_STATUS;
    }

    /* RPC_C_AUTHN_WINNT ignores the AuthzSvr parameter */
    if AuthzSvr != 0 && AuthnSvc != RPC_C_AUTHN_WINNT {
        FIXME!("unsupported AuthzSvr %lu\n", AuthzSvr);
        return (RPC_S_UNKNOWN_AUTHZ_SERVICE) as RPC_STATUS;
    }

    r = EnumerateSecurityPackagesW(
        core::ptr::addr_of_mut!(package_count),
        core::ptr::addr_of_mut!(packages),
    );
    if r != SEC_E_OK {
        ERR!("EnumerateSecurityPackagesW failed with error 0x%08lx\n", r);
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }

    i = 0;
    while i < package_count {
        if (*packages.offset(i as isize)).wRPCID as ULONG == AuthnSvc {
            break;
        }
        i = i.wrapping_add(1);
    }

    if i == package_count {
        FIXME!("unsupported AuthnSvc %lu\n", AuthnSvc);
        FreeContextBuffer(packages as PVOID);
        return (RPC_S_UNKNOWN_AUTHN_SERVICE) as RPC_STATUS;
    }

    TRACE!(
        "found package %s for service %lu\n",
        debugstr_w((*packages.offset(i as isize)).Name),
        AuthnSvc
    );

    r = AcquireCredentialsHandleW(
        core::ptr::null_mut(),
        (*packages.offset(i as isize)).Name,
        SECPKG_CRED_OUTBOUND as ULONG,
        core::ptr::null_mut(),
        AuthIdentity as PVOID,
        None,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(cred),
        core::ptr::addr_of_mut!(exp),
    );
    cbMaxToken = (*packages.offset(i as isize)).cbMaxToken;
    FreeContextBuffer(packages as PVOID);
    if r == (ERROR_SUCCESS as SECURITY_STATUS) {
        let mut new_auth_info: *mut RpcAuthInfo = core::ptr::null_mut();
        r = RpcAuthInfo_Create(
            AuthnLevel,
            AuthnSvc,
            cred,
            exp,
            cbMaxToken,
            AuthIdentity,
            core::ptr::addr_of_mut!(new_auth_info),
        ) as SECURITY_STATUS;
        if r == RPC_S_OK as SECURITY_STATUS {
            (*new_auth_info).server_principal_name =
                wcsdup(ServerPrincName as *const wchar_t) as LPWSTR;
            if ServerPrincName.is_null() || !(*new_auth_info).server_principal_name.is_null() {
                if !(*bind).AuthInfo.is_null() {
                    RpcAuthInfo_Release((*bind).AuthInfo);
                }
                (*bind).AuthInfo = new_auth_info;
            } else {
                RpcAuthInfo_Release(new_auth_info);
                r = RPC_S_OUT_OF_MEMORY as SECURITY_STATUS;
            }
        } else {
            FreeCredentialsHandle(core::ptr::addr_of_mut!(cred));
        }
        return r as RPC_STATUS;
    } else {
        ERR!("AcquireCredentialsHandleW failed with error 0x%08lx\n", r);
        return (RPC_S_SEC_PKG_ERROR) as RPC_STATUS;
    }
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingSetAuthInfoA(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: RPC_CSTR,
    AuthnLevel: ULONG,
    AuthnSvc: ULONG,
    AuthIdentity: RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvr: ULONG,
) -> RPC_STATUS {
    // TRACE("%p %s %lu %lu %p %lu\n", Binding, debugstr_a((const char*)ServerPrincName), AuthnLevel, AuthnSvc, AuthIdentity, AuthzSvr);
    RpcBindingSetAuthInfoExA(Binding, ServerPrincName, AuthnLevel, AuthnSvc, AuthIdentity, AuthzSvr, core::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingSetAuthInfoW(
    Binding: RPC_BINDING_HANDLE,
    ServerPrincName: RPC_WSTR,
    AuthnLevel: ULONG,
    AuthnSvc: ULONG,
    AuthIdentity: RPC_AUTH_IDENTITY_HANDLE,
    AuthzSvr: ULONG,
) -> RPC_STATUS {
    // TRACE("%p %s %lu %lu %p %lu\n", Binding, debugstr_w(ServerPrincName), AuthnLevel, AuthnSvc, AuthIdentity, AuthzSvr);
    RpcBindingSetAuthInfoExW(Binding, ServerPrincName, AuthnLevel, AuthnSvc, AuthIdentity, AuthzSvr, core::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "system" fn RpcBindingSetOption(BindingHandle: RPC_BINDING_HANDLE, Option: ULONG, OptionValue: ULONG_PTR) -> RPC_STATUS {
    TRACE!("(%p, %ld, %Id)\n", BindingHandle, Option, OptionValue);
    match Option {
        RPC_C_OPT_COOKIE_AUTH => {
            let mut cookie: *mut RPC_C_OPT_COOKIE_AUTH_DESCRIPTOR = OptionValue as *mut RPC_C_OPT_COOKIE_AUTH_DESCRIPTOR;
            let mut binding: *mut RpcBinding = BindingHandle as *mut RpcBinding;
            let mut len: i32 = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*cookie).Buffer as LPCSTR,
                (*cookie).BufferSize as i32,
                core::ptr::null_mut::<WCHAR>(),
                0 as i32,
            );
            let mut str: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
            str = malloc(
                ((len + 1 as i32) as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;
            if str.is_null() {
                return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*cookie).Buffer as LPCSTR,
                (*cookie).BufferSize as i32,
                str as LPWSTR,
                len,
            );
            *str.offset(len as isize) = 0 as WCHAR;
            free((*binding).CookieAuth as *mut core::ffi::c_void);
            (*binding).CookieAuth = str as LPWSTR;
        }
        _ => {
            FIXME!("option %lu not supported\n", Option);
        }
    }
    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn I_RpcBindingInqLocalClientPID(ClientBinding: RPC_BINDING_HANDLE, ClientPID: *mut ULONG) -> RPC_STATUS {
    let mut connection: *mut RpcConnection = core::ptr::null_mut();
    let mut binding: *mut RpcBinding;

    TRACE!("%p %p\n", ClientBinding, ClientPID);

    binding = (if !ClientBinding.is_null() {
        ClientBinding as *mut core::ffi::c_void
    } else {
        RPCRT4_GetThreadCurrentCallHandle() as *mut core::ffi::c_void
    }) as *mut RpcBinding;
    if binding.is_null() {
        return RPC_S_NO_CALL_ACTIVE as RPC_STATUS;
    }

    connection = (*binding).FromConn;
    if (*(*connection).ops).inquire_client_pid.is_none() {
        return RPC_S_INVALID_BINDING as RPC_STATUS;
    }

    return (*(*connection).ops)
        .inquire_client_pid
        .unwrap_unchecked()(connection, ClientPID);
}
