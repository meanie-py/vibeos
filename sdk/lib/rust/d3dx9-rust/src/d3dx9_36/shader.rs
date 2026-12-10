// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::core::D3DXCreateBuffer;
use crate::d3dx9_36::math::D3DXMatrixTranspose;
use crate::d3dx9_36::preshader::d3dx_create_param_eval;
use crate::d3dx9_36::preshader::d3dx_evaluate_parameter;
use crate::d3dx9_36::preshader::d3dx_free_param_eval;
use crate::d3dx9_36::effect::d3dx_init_parameters_store;
use crate::d3dx9_36::effect::d3dx_parameters_store_cleanup;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_7FCCEE675A95: [u16; 15] = [
    0x0064u16, 0x0033, 0x0064, 0x0063, 0x006F, 0x006D, 0x0070, 0x0069, 0x006C, 0x0065,
    0x0072, 0x005F, 0x0034, 0x0032, 0x0000,
];
pub static RUSTCONV_WSTR_ECA4A02FEFE9: [u16; 15] = [
    0x0064u16, 0x0033, 0x0064, 0x0063, 0x006F, 0x006D, 0x0070, 0x0069, 0x006C, 0x0065,
    0x0072, 0x005F, 0x0034, 0x0033, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

pub const D3DCOMPILER_DLL_W: [::core::ffi::c_ushort; 19] = unsafe {
    ::core::mem::transmute::<[u8; 38], [::core::ffi::c_ushort; 19]>(
        *b"d\x003\0d\0c\0o\0m\0p\0i\0l\0e\0r\0_\x004\x007\0.\0d\0l\0l\0\0\0",
    )
};

static mut main_file_data: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();

static mut from_file_mutex_debug: CRITICAL_SECTION_DEBUG = _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut from_file_mutex,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut from_file_mutex_debug.ProcessLocksList,
            Blink: &raw mut from_file_mutex_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        c2rust_unnamed: C2RustUnnamed_3 {
            WineDebugString: b"dll/directx/wine/d3dx9_36/shader.c: from_file_mutex\0"
                as *const u8 as *const ::core::ffi::c_char as DWORD_PTR,
        },
    };

#[no_mangle]
pub static mut from_file_mutex: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const from_file_mutex_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

#[repr(C)]
pub struct ID3DXConstantTableImpl {
    pub ID3DXConstantTable_iface: ID3DXConstantTable,
    pub ref_: LONG,
    pub ctab: *mut core::ffi::c_char,
    pub size: DWORD,
    pub flags: DWORD,
    pub desc: D3DXCONSTANTTABLE_DESC,
    pub constants: *mut ctab_constant,
}

#[repr(C)]
pub struct d3dx9_fragment_linker {
    pub ID3DXFragmentLinker_iface: ID3DXFragmentLinker,
    pub ref_: LONG,
    pub device: *mut IDirect3DDevice9,
    pub flags: DWORD,
}

#[repr(C)]
pub struct d3dx9_texture_shader {
    pub ID3DXTextureShader_iface: ID3DXTextureShader,
    pub ref_: LONG,
    pub byte_code: *mut ID3DXBuffer,
    pub version_counter: ULONG64,
    pub parameters: d3dx_parameters_store,
    pub eval: *mut d3dx_param_eval,
}
unsafe extern "C" fn is_valid_bytecode(token: DWORD) -> BOOL {
    ((token & 0xfffe0000) == 0xfffe0000) as BOOL
}
#[no_mangle]
pub unsafe extern "system" fn D3DXGetPixelShaderProfile(device: *mut IDirect3DDevice9) -> *const core::ffi::c_char {
    let mut caps: D3DCAPS9 = core::mem::zeroed();

    if device.is_null() {
        return core::ptr::null();
    }

    IDirect3DDevice9_GetDeviceCaps(device, core::ptr::addr_of_mut!(caps));

    if caps.PixelShaderVersion == D3DPS_VERSION(1, 1) {
        return b"ps_1_1\0".as_ptr() as *const core::ffi::c_char;
    }

    if caps.PixelShaderVersion == D3DPS_VERSION(1, 2) {
        return b"ps_1_2\0".as_ptr() as *const core::ffi::c_char;
    }

    if caps.PixelShaderVersion == D3DPS_VERSION(1, 3) {
        return b"ps_1_3\0".as_ptr() as *const core::ffi::c_char;
    }

    if caps.PixelShaderVersion == D3DPS_VERSION(1, 4) {
        return b"ps_1_4\0".as_ptr() as *const core::ffi::c_char;
    }

    if caps.PixelShaderVersion == D3DPS_VERSION(2, 0) {
        if (caps.PS20Caps.NumTemps >= 22)
            && (caps.PS20Caps.Caps & (D3DPS20CAPS_ARBITRARYSWIZZLE as DWORD) != 0)
            && (caps.PS20Caps.Caps & (D3DPS20CAPS_GRADIENTINSTRUCTIONS as DWORD) != 0)
            && (caps.PS20Caps.Caps & (D3DPS20CAPS_PREDICATION as DWORD) != 0)
            && (caps.PS20Caps.Caps & (D3DPS20CAPS_NODEPENDENTREADLIMIT as DWORD) != 0)
            && (caps.PS20Caps.Caps & (D3DPS20CAPS_NOTEXINSTRUCTIONLIMIT as DWORD) != 0)
        {
            return b"ps_2_a\0".as_ptr() as *const core::ffi::c_char;
        }
        if (caps.PS20Caps.NumTemps >= 32)
            && (caps.PS20Caps.Caps & (D3DPS20CAPS_NOTEXINSTRUCTIONLIMIT as DWORD) != 0)
        {
            return b"ps_2_b\0".as_ptr() as *const core::ffi::c_char;
        }
        return b"ps_2_0\0".as_ptr() as *const core::ffi::c_char;
    }

    if caps.PixelShaderVersion == D3DPS_VERSION(3, 0) {
        return b"ps_3_0\0".as_ptr() as *const core::ffi::c_char;
    }

    core::ptr::null()
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderSize(byte_code: *const DWORD) -> UINT {
    let mut ptr: *const DWORD = byte_code;
    if ptr.is_null() {
        return (0) as UINT;
    }
    loop {
        ptr = ptr.offset(1);
        if *ptr == (D3DSIO_END) as DWORD {
            break;
        }
        if (*ptr & (D3DSI_OPCODE_MASK) as DWORD) == (D3DSIO_COMMENT) as DWORD {
            ptr = ptr.offset(
                ((*ptr & (D3DSI_COMMENTSIZE_MASK) as DWORD) >> (D3DSI_COMMENTSIZE_SHIFT)) as isize,
            );
        }
    }
    ptr = ptr.offset(1);
    (ptr.offset_from(byte_code) as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as UINT
}
#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderVersion(byte_code: *const DWORD) -> DWORD {
    if !byte_code.is_null() { *byte_code } else { 0 }
}
#[no_mangle]
pub unsafe extern "system" fn D3DXGetVertexShaderProfile(device: *mut IDirect3DDevice9) -> *const core::ffi::c_char {
    let mut caps: D3DCAPS9 = core::mem::zeroed();

    if device.is_null() {
        return core::ptr::null();
    }

    IDirect3DDevice9_GetDeviceCaps(device, &mut caps);

    let v = caps.VertexShaderVersion;
    if v == D3DVS_VERSION(1, 1) {
        return b"vs_1_1\0".as_ptr() as *const core::ffi::c_char;
    }
    if v == D3DVS_VERSION(2, 0) {
        if (caps.VS20Caps.NumTemps >= 13)
            && (caps.VS20Caps.DynamicFlowControlDepth == 24)
            && ((caps.VS20Caps.Caps & D3DPS20CAPS_PREDICATION) != 0)
        {
            return b"vs_2_a\0".as_ptr() as *const core::ffi::c_char;
        }
        return b"vs_2_0\0".as_ptr() as *const core::ffi::c_char;
    }
    if v == D3DVS_VERSION(3, 0) {
        return b"vs_3_0\0".as_ptr() as *const core::ffi::c_char;
    }

    core::ptr::null()
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFindShaderComment(
    byte_code: *const DWORD,
    fourcc: DWORD,
    data: *mut *const core::ffi::c_void,
    size: *mut UINT,
) -> HRESULT {
    let mut ptr: *const DWORD = byte_code;
    let mut version: DWORD;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/shader.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"D3DXFindShaderComment\0" as *const u8 as *const core::ffi::c_char,
            146 as core::ffi::c_int,
            b"byte_code %p, fourcc %#lx, data %p, size %p.\n\0" as *const u8
                as *const core::ffi::c_char,
            byte_code,
            fourcc,
            data,
            size,
        );
    }
    if !data.is_null() {
        *data = core::ptr::null::<core::ffi::c_void>();
    }
    if !size.is_null() {
        *size = 0 as UINT;
    }
    if byte_code.is_null() {
        return D3DERR_INVALIDCALL;
    }
    version = *ptr >> 16;
    if version != 0x4658 as DWORD
        && version != 0x5458 as DWORD
        && version != 0x7ffe as DWORD
        && version != 0x7fff as DWORD
        && version != 0xfffe as DWORD
        && version != 0xffff as DWORD
    {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_WARN as core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/shader.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"D3DXFindShaderComment\0" as *const u8 as *const core::ffi::c_char,
                161 as core::ffi::c_int,
                b"Invalid data supplied\n\0" as *const u8 as *const core::ffi::c_char,
            );
        }
        return D3DXERR_INVALIDDATA;
    }
    loop {
        ptr = ptr.offset(1);
        if *ptr == D3DSIO_END as DWORD {
            break;
        }
        if (*ptr & D3DSI_OPCODE_MASK as DWORD) == D3DSIO_COMMENT as DWORD {
            let comment_size: DWORD =
                (*ptr & D3DSI_COMMENTSIZE_MASK as DWORD) >> D3DSI_COMMENTSIZE_SHIFT;
            if *ptr.offset(1 as isize) == fourcc {
                let ctab_size: UINT = (comment_size.wrapping_sub(1 as DWORD) as usize)
                    .wrapping_mul(core::mem::size_of::<DWORD>())
                    as UINT;
                let ctab_data: *const core::ffi::c_void =
                    ptr.offset(2 as isize) as *const core::ffi::c_void;
                if !size.is_null() {
                    *size = ctab_size;
                }
                if !data.is_null() {
                    *data = ctab_data;
                }
                if (*__wine_dbch___default).flags as core::ffi::c_int
                    & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
                    != 0
                {
                    let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                    ros_dbg_log(
                        __dbcl_1,
                        __dbch_1,
                        b"dll/directx/wine/d3dx9_36/shader.c\0"
                            as *const u8 as *const core::ffi::c_char,
                        b"D3DXFindShaderComment\0" as *const u8
                            as *const core::ffi::c_char,
                        181 as core::ffi::c_int,
                        b"Returning comment data at %p with size %d\n\0" as *const u8
                            as *const core::ffi::c_char,
                        ctab_data,
                        ctab_size,
                    );
                }
                return D3D_OK;
            }
            ptr = ptr.offset(comment_size as isize);
        }
    }
    return S_FALSE;
}

unsafe extern "system" fn load_d3dassemble_once(
    once: *mut INIT_ONCE,
    param: *mut core::ffi::c_void,
    context: *mut *mut core::ffi::c_void,
) -> BOOL {
    let mod_0: HMODULE = if false {
        GetModuleHandleW(RUSTCONV_WSTR_7FCCEE675A95.as_ptr())
    } else if false {
        GetModuleHandleW(RUSTCONV_WSTR_ECA4A02FEFE9.as_ptr())
    } else {
        GetModuleHandleW(D3DCOMPILER_DLL_W)
    };
    let assemble: *mut *mut core::ffi::c_void = param as *mut *mut core::ffi::c_void;

    if mod_0.is_null() {
        ERR!(
            b"%s not found - which d3dcompiler are we linked against?\n\0".as_ptr() as PCHAR,
            D3DCOMPILER_DLL_A,
        );
    }

    *assemble = core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(
        GetProcAddress(mod_0 as HINSTANCE, b"D3DAssemble\0".as_ptr() as LPCSTR),
    );
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXAssembleShader(data: *const core::ffi::c_char, data_len: UINT, defines: *const D3DXMACRO, include: *mut ID3DXInclude, flags: DWORD, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    static mut pD3DAssemble: Option<unsafe extern "system" fn(*const core::ffi::c_void, SIZE_T, *const core::ffi::c_char, *const D3D_SHADER_MACRO, *mut ID3DInclude, UINT, *mut *mut ID3DBlob, *mut *mut ID3DBlob) -> HRESULT> = None;
    static mut init_once: INIT_ONCE = INIT_ONCE_STATIC_INIT;
    let mut hr: HRESULT;

    InitOnceExecuteOnce(&raw mut init_once, Some(load_d3dassemble_once as unsafe extern "system" fn(*mut INIT_ONCE, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> BOOL), &raw mut pD3DAssemble as PVOID, core::ptr::null_mut());

    /* Forward to d3dcompiler: the parameter types aren't really different,
       the actual data types are equivalent */
    hr = (pD3DAssemble.unwrap_unchecked())(data as *const core::ffi::c_void, data_len as SIZE_T, core::ptr::null(), defines as *const D3D_SHADER_MACRO, include as *mut ID3DInclude, flags as UINT, shader as *mut *mut ID3DBlob, error_messages as *mut *mut ID3DBlob);

    if hr == E_FAIL {
        hr = D3DXERR_INVALIDDATA;
    }
    return hr;
}

unsafe extern "system" fn d3dx_include_from_file_open(
    iface: *mut ID3DXInclude,
    include_type: D3DXINCLUDE_TYPE,
    filename: *const core::ffi::c_char,
    parent_data: *const core::ffi::c_void,
    data: *mut *const core::ffi::c_void,
    bytes: *mut UINT,
) -> HRESULT {
    let mut p: *const core::ffi::c_char = core::ptr::null();
    let mut parent_name: *const core::ffi::c_char = b"\0".as_ptr() as *const core::ffi::c_char;
    let mut pathname: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ptr: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut buffer: *mut *mut core::ffi::c_char = core::ptr::null_mut();
    let mut file: HANDLE = core::ptr::null_mut();
    let mut size: UINT = 0;

    if !parent_data.is_null() {
        parent_name = *(parent_data as *const *const core::ffi::c_char)
            .offset(-(1 as isize));
    } else {
        if !main_file_data.is_null() {
            parent_name = *(main_file_data as *const *const core::ffi::c_char)
                .offset(-(1 as isize));
        }
    }

    p = strrchr(parent_name, '\\' as core::ffi::c_int) as *const core::ffi::c_char;
    if !p.is_null() {
        p = p.offset(1);
    } else {
        p = parent_name;
    }

    pathname = malloc(
        (p.offset_from(parent_name) as usize)
            + (strlen(filename) as usize)
            + (1 as usize),
    ) as *mut core::ffi::c_char;
    if pathname.is_null() {
        return HRESULT_FROM_WIN32!(GetLastError() as DWORD);
    }

    memcpy(
        pathname as *mut core::ffi::c_void,
        parent_name as *const core::ffi::c_void,
        p.offset_from(parent_name) as usize,
    );
    strcpy(
        pathname.offset(p.offset_from(parent_name)),
        filename,
    );
    ptr = pathname.offset(p.offset_from(parent_name));
    while *ptr != 0 {
        if *ptr == b'/' as core::ffi::c_char {
            *ptr = b'\\' as core::ffi::c_char;
        }
        ptr = ptr.offset(1);
    }

    'body: {
        file = CreateFileA(
            pathname as LPCSTR,
            GENERIC_READ as DWORD,
            FILE_SHARE_READ as DWORD,
            0 as *mut _SECURITY_ATTRIBUTES,
            OPEN_EXISTING as DWORD,
            0 as DWORD,
            0 as HANDLE,
        );
        if file == INVALID_HANDLE_VALUE as HANDLE {
            break 'body;
        }

        size = GetFileSize(file, core::ptr::null_mut()) as UINT;
        if size == INVALID_FILE_SIZE as UINT {
            break 'body;
        }

        buffer = malloc(
            (size as usize).wrapping_add(core::mem::size_of::<*mut core::ffi::c_char>()),
        ) as *mut *mut core::ffi::c_char;
        if buffer.is_null() {
            break 'body;
        }
        *buffer = pathname;
        if ReadFile(
            file,
            buffer.offset(1 as isize) as PVOID,
            size as DWORD,
            bytes as *mut DWORD,
            core::ptr::null_mut(),
        ) == 0
        {
            break 'body;
        }

        *data = buffer.offset(1 as isize) as *const core::ffi::c_void;
        if main_file_data.is_null() {
            main_file_data = *data;
        }

        CloseHandle(file);
        return S_OK as HRESULT;
    }

    CloseHandle(file);
    free(pathname as *mut core::ffi::c_void);
    free(buffer as *mut core::ffi::c_void);
    return HRESULT_FROM_WIN32!(GetLastError() as DWORD);
}

unsafe extern "system" fn d3dx_include_from_file_close(iface: *mut ID3DXInclude, data: *const core::ffi::c_void) -> HRESULT {
    free(*(data as *mut *mut core::ffi::c_char).offset(-(1 as isize)) as *mut core::ffi::c_void);
    free((data as *mut *mut core::ffi::c_char).offset(-(1 as isize)) as *mut core::ffi::c_void);
    if main_file_data == data {
        main_file_data = core::ptr::null();
    }
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXAssembleShaderFromFileA(filename: *const ::core::ffi::c_char, defines: *const D3DXMACRO, include: *mut ID3DXInclude, flags: DWORD, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut filename_w: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut ret: HRESULT = 0;

    if filename.is_null() {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    len = MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, filename as LPCSTR, -(1 as ::core::ffi::c_int), core::ptr::null_mut::<WCHAR>(), 0 as ::core::ffi::c_int) as DWORD;
    filename_w = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
    if filename_w.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, filename as LPCSTR, -(1 as ::core::ffi::c_int), filename_w as LPWSTR, len as ::core::ffi::c_int);

    ret = D3DXAssembleShaderFromFileW(filename_w, defines, include, flags, shader, error_messages);

    free(filename_w as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXAssembleShaderFromFileW(filename: *const WCHAR, defines: *const D3DXMACRO, include: *mut ID3DXInclude, flags: DWORD, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut include_from_file: d3dx_include_from_file = core::mem::zeroed();
    let mut buffer: *const core::ffi::c_void = core::ptr::null();
    let mut len: core::ffi::c_uint = 0;
    let mut filename_a: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut include = include;

    if include.is_null() {
        include_from_file.ID3DXInclude_iface.lpVtbl = &raw const d3dx_include_from_file_vtbl as *const ID3DXIncludeVtbl;
        include = &raw mut include_from_file.ID3DXInclude_iface;
    }

    len = WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, filename as LPCWSTR, -(1 as core::ffi::c_int), core::ptr::null_mut::<CHAR>(), 0 as core::ffi::c_int, core::ptr::null::<CHAR>(), core::ptr::null_mut::<BOOL>()) as core::ffi::c_uint;
    filename_a = malloc((len as size_t).wrapping_mul(core::mem::size_of::<core::ffi::c_char>() as size_t)) as *mut core::ffi::c_char;
    if filename_a.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    WideCharToMultiByte(CP_ACP as UINT, 0 as DWORD, filename as LPCWSTR, -(1 as core::ffi::c_int), filename_a as LPSTR, len as core::ffi::c_int, core::ptr::null::<CHAR>(), core::ptr::null_mut::<BOOL>());

    EnterCriticalSection(&raw mut from_file_mutex);
    hr = ID3DXInclude_Open(include, D3DXINC_LOCAL as D3DXINCLUDE_TYPE, filename_a, core::ptr::null::<core::ffi::c_void>(), &raw mut buffer, &raw mut len);
    if hr < 0 as HRESULT {
        LeaveCriticalSection(&raw mut from_file_mutex);
        free(filename_a as *mut core::ffi::c_void);
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    hr = D3DXAssembleShader(buffer as *const core::ffi::c_char, len as UINT, defines, include, flags, shader, error_messages);

    ID3DXInclude_Close(include, buffer);
    LeaveCriticalSection(&raw mut from_file_mutex);
    free(filename_a as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXAssembleShaderFromResourceA(module: HMODULE, resource: *const core::ffi::c_char, defines: *const D3DXMACRO, include: *mut ID3DXInclude, flags: DWORD, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let res: HRSRC = FindResourceA(module, resource, RT_RCDATA as usize as LPCSTR);
    if res.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    if load_resource_into_memory(module, res, &mut buffer, &mut len) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    D3DXAssembleShader(buffer as *const core::ffi::c_char, len as UINT, defines, include, flags, shader, error_messages)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXAssembleShaderFromResourceW(module: HMODULE, resource: *const WCHAR, defines: *const D3DXMACRO, include: *mut ID3DXInclude, flags: DWORD, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let res: HRSRC = FindResourceW(module, resource, RT_RCDATA as LPCWSTR);
    if res.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    if load_resource_into_memory(module, res, &mut buffer, &mut len) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    return D3DXAssembleShader(buffer as *const core::ffi::c_char, len as UINT, defines, include, flags, shader, error_messages);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCompileShader(
    data: *const core::ffi::c_char,
    length: UINT,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    function: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    mut flags: DWORD,
    shader: *mut *mut ID3DXBuffer,
    error_msgs: *mut *mut ID3DXBuffer,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    let mut hr: HRESULT = 0;

    if D3DX_SDK_VERSION <= 36 {
        flags |= D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY as DWORD;
    }

    if D3DX_SDK_VERSION < 42 {
        if !shader.is_null() {
            *shader = core::ptr::null_mut::<ID3DXBuffer>();
        }

        hr = vkd3d_D3DCompile2VKD3D(
            data as *const core::ffi::c_void,
            length as SIZE_T,
            core::ptr::null::<core::ffi::c_char>(),
            defines as *mut D3D_SHADER_MACRO,
            include as *mut ID3DInclude,
            function,
            profile,
            flags as UINT,
            0 as UINT,
            0 as UINT,
            core::ptr::null::<core::ffi::c_void>(),
            0 as SIZE_T,
            shader as *mut *mut ID3DBlob,
            error_msgs as *mut *mut ID3DBlob,
            D3DX_SDK_VERSION as core::ffi::c_uint,
        );
    } else {
        hr = D3DCompile(
            data as *const core::ffi::c_void,
            length as SIZE_T,
            core::ptr::null::<core::ffi::c_void>(),
            defines as *mut D3D_SHADER_MACRO,
            include as *mut ID3DInclude,
            function,
            profile,
            flags as UINT,
            0 as UINT,
            shader as *mut *mut ID3DBlob,
            error_msgs as *mut *mut ID3DBlob,
        );
    }

    if hr >= 0 && !constant_table.is_null() {
        hr = D3DXGetShaderConstantTable(
            ID3DXBuffer_GetBufferPointer(*shader) as *const DWORD,
            constant_table,
        );
        if hr < 0 {
            ID3DXBuffer_Release(*shader);
            *shader = core::ptr::null_mut::<ID3DXBuffer>();
        }
    }

    hr
}
#[no_mangle]
pub unsafe extern "system" fn D3DXCompileShaderFromFileA(
    filename: *const core::ffi::c_char,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    entrypoint: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    flags: DWORD,
    shader: *mut *mut ID3DXBuffer,
    error_messages: *mut *mut ID3DXBuffer,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    let mut filename_w: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut ret: HRESULT = 0;

    if filename.is_null() {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    ) as DWORD;
    filename_w = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filename_w.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as core::ffi::c_int),
        filename_w as LPWSTR,
        len as core::ffi::c_int,
    );

    ret = D3DXCompileShaderFromFileW(
        filename_w,
        defines,
        include,
        entrypoint,
        profile,
        flags,
        shader,
        error_messages,
        constant_table,
    );

    free(filename_w as *mut core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXCompileShaderFromFileW(
    filename: *const WCHAR,
    defines: *const D3DXMACRO,
    mut include: *mut ID3DXInclude,
    entrypoint: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    flags: DWORD,
    shader: *mut *mut ID3DXBuffer,
    error_messages: *mut *mut ID3DXBuffer,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    let mut include_from_file: d3dx_include_from_file = core::mem::zeroed();
    let mut filename_len: UINT;
    let mut buffer: *const core::ffi::c_void = core::ptr::null();
    let mut filename_a: *mut core::ffi::c_char;
    let mut hr: HRESULT;
    let mut len: UINT = 0;

    if include.is_null() {
        include_from_file.ID3DXInclude_iface.lpVtbl =
            &raw const d3dx_include_from_file_vtbl as *const ID3DXIncludeVtbl;
        include = &raw mut include_from_file.ID3DXInclude_iface;
    }

    filename_len = WideCharToMultiByte(
        CP_ACP,
        0,
        filename,
        -1,
        core::ptr::null_mut(),
        0,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) as UINT;
    filename_a = malloc(
        (filename_len as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_char>()),
    ) as *mut core::ffi::c_char;
    if filename_a.is_null() {
        return E_OUTOFMEMORY;
    }
    WideCharToMultiByte(
        CP_ACP,
        0,
        filename,
        -1,
        filename_a as LPSTR,
        filename_len as core::ffi::c_int,
        core::ptr::null(),
        core::ptr::null_mut(),
    );

    EnterCriticalSection(core::ptr::addr_of_mut!(from_file_mutex));
    hr = ID3DXInclude_Open(
        include,
        D3DXINC_LOCAL,
        filename_a,
        core::ptr::null(),
        &raw mut buffer,
        &raw mut len,
    );
    if hr < 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!(from_file_mutex));
        free(filename_a as *mut core::ffi::c_void);
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCompileShader(
        buffer as *const core::ffi::c_char,
        len,
        defines,
        include,
        entrypoint,
        profile,
        flags,
        shader,
        error_messages,
        constant_table,
    );

    ID3DXInclude_Close(include, buffer);
    LeaveCriticalSection(core::ptr::addr_of_mut!(from_file_mutex));
    free(filename_a as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCompileShaderFromResourceA(
    module: HMODULE,
    resource: *const core::ffi::c_char,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    entrypoint: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    flags: DWORD,
    shader: *mut *mut ID3DXBuffer,
    error_messages: *mut *mut ID3DXBuffer,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut res: HRSRC;
    let mut len: DWORD = 0;

    res = FindResourceA(module, resource, RT_RCDATA as LPCSTR);
    if res.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    if load_resource_into_memory(module, res, &raw mut buffer, &raw mut len) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    return D3DXCompileShader(
        buffer as *const core::ffi::c_char,
        len as UINT,
        defines,
        include,
        entrypoint,
        profile,
        flags,
        shader,
        error_messages,
        constant_table,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCompileShaderFromResourceW(
    module: HMODULE,
    resource: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    entrypoint: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    flags: DWORD,
    shader: *mut *mut ID3DXBuffer,
    error_messages: *mut *mut ID3DXBuffer,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut len: DWORD = 0;

    let res: HRSRC = FindResourceW(module, resource, RT_RCDATA as *const WCHAR);
    if res.is_null() {
        return D3DXERR_INVALIDDATA as HRESULT;
    }
    if load_resource_into_memory(module, res, &mut buffer, &mut len) < 0 {
        return D3DXERR_INVALIDDATA as HRESULT;
    }
    return D3DXCompileShader(
        buffer as *const core::ffi::c_char,
        len as UINT,
        defines,
        include,
        entrypoint,
        profile,
        flags,
        shader,
        error_messages,
        constant_table,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXPreprocessShader(data: *const core::ffi::c_char, data_len: UINT, defines: *const D3DXMACRO, include: *mut ID3DXInclude, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    return D3DPreprocess(data as *const core::ffi::c_void, data_len as SIZE_T, core::ptr::null(), defines as *const D3D_SHADER_MACRO, include as *mut ID3DInclude, shader as *mut *mut ID3DBlob, error_messages as *mut *mut ID3DBlob);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXPreprocessShaderFromFileA(
    mut filename: *const ::core::ffi::c_char,
    mut defines: *const D3DXMACRO,
    mut include: *mut ID3DXInclude,
    mut shader: *mut *mut ID3DXBuffer,
    mut error_messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut filename_w: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut ret: HRESULT = 0;
    if filename.is_null() {
        return D3DXERR_INVALIDDATA as HRESULT;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    filename_w = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filename_w.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as ::core::ffi::c_int),
        filename_w as LPWSTR,
        len as ::core::ffi::c_int,
    );
    ret = D3DXPreprocessShaderFromFileW(filename_w, defines, include, shader, error_messages);
    free(filename_w as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXPreprocessShaderFromFileW(
    mut filename: *const WCHAR,
    mut defines: *const D3DXMACRO,
    mut include: *mut ID3DXInclude,
    mut shader: *mut *mut ID3DXBuffer,
    mut error_messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut include_from_file: d3dx_include_from_file = d3dx_include_from_file {
        ID3DXInclude_iface: ID3DXInclude {
            lpVtbl: ::core::ptr::null::<ID3DXIncludeVtbl>(),
        },
    };
    let mut buffer: *const ::core::ffi::c_void = ::core::ptr::null::<::core::ffi::c_void>();
    let mut filename_a: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hr: HRESULT = 0;
    let mut len: UINT = 0;
    if include.is_null() {
        include_from_file.ID3DXInclude_iface.lpVtbl =
            &raw const d3dx_include_from_file_vtbl as *const ID3DXIncludeVtbl;
        include = &raw mut include_from_file.ID3DXInclude_iface;
    }
    len = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as UINT;
    filename_a = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    ) as *mut ::core::ffi::c_char;
    if filename_a.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        filename_a as LPSTR,
        len as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    EnterCriticalSection(&raw mut from_file_mutex);
    hr = ID3DXInclude_Open(
        include,
        D3DXINC_LOCAL,
        filename_a,
        ::core::ptr::null::<::core::ffi::c_void>(),
        &raw mut buffer,
        &raw mut len,
    );
    if hr < 0 as HRESULT {
        LeaveCriticalSection(&raw mut from_file_mutex);
        free(filename_a as *mut ::core::ffi::c_void);
        return D3DXERR_INVALIDDATA as HRESULT;
    }
    hr = D3DPreprocess(
        buffer,
        len as SIZE_T,
        ::core::ptr::null::<::core::ffi::c_char>(),
        defines as *const D3D_SHADER_MACRO,
        include as *mut ID3DInclude,
        shader as *mut *mut ID3DBlob,
        error_messages as *mut *mut ID3DBlob,
    );
    ID3DXInclude_Close(include, buffer);
    LeaveCriticalSection(&raw mut from_file_mutex);
    free(filename_a as *mut ::core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXPreprocessShaderFromResourceA(module: HMODULE, resource: *const core::ffi::c_char, defines: *const D3DXMACRO, include: *mut ID3DXInclude, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut res: HRSRC = core::ptr::null_mut();
    let mut len: DWORD = 0;

    res = FindResourceA(module, resource, RT_RCDATA as LPCSTR);
    if res.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    if load_resource_into_memory(module, res, &mut buffer, &mut len) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    return D3DXPreprocessShader(buffer as *const core::ffi::c_char, len as UINT, defines, include, shader, error_messages);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXPreprocessShaderFromResourceW(module: HMODULE, resource: *const WCHAR, defines: *const D3DXMACRO, include: *mut ID3DXInclude, shader: *mut *mut ID3DXBuffer, error_messages: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let res: HRSRC = FindResourceW(module, resource, RT_RCDATA as usize as LPCWSTR);
    if res.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    if load_resource_into_memory(module, res, &raw mut buffer, &raw mut len) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    return D3DXPreprocessShader(buffer as *const core::ffi::c_char, len as UINT, defines, include, shader, error_messages);
}
unsafe extern "C" fn free_constant(constant: *mut ctab_constant) {
    if !(*constant).constants.is_null() {
        let mut i: UINT = 0;
        let count: UINT = if (*constant).desc.Elements > 1 {
            (*constant).desc.Elements
        } else {
            (*constant).desc.StructMembers
        };
        i = 0;
        while i < count {
            free_constant((*constant).constants.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*constant).constants as *mut core::ffi::c_void);
    }
}
unsafe extern "C" fn free_constant_table(table: *mut ID3DXConstantTableImpl) {
    if !(*table).constants.is_null() {
        let mut i: UINT = 0;
        while i < (*table).desc.Constants {
            free_constant((*table).constants.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*table).constants as *mut core::ffi::c_void);
    }
    free((*table).ctab as *mut core::ffi::c_void);
}
unsafe extern "C" fn impl_from_ID3DXConstantTable(iface: *mut ID3DXConstantTable) -> *mut ID3DXConstantTableImpl {
    (iface as ULONG_PTR).wrapping_sub(
        core::ptr::addr_of_mut!((*core::ptr::null_mut::<ID3DXConstantTableImpl>()).ID3DXConstantTable_iface)
            as ULONG_PTR,
    ) as *mut ID3DXConstantTableImpl
}
unsafe extern "C" fn is_vertex_shader(version: DWORD) -> BOOL {
    ((version & 0xffff0000) == 0xfffe0000) as BOOL
}
unsafe extern "C" fn handle_from_constant(constant: *mut ctab_constant) -> D3DXHANDLE {
    constant as D3DXHANDLE
}
unsafe extern "C" fn get_constant_element_by_name(
    constant: *mut ctab_constant,
    name: *const core::ffi::c_char,
) -> *mut ctab_constant {
    let mut part: *const core::ffi::c_char;
    let mut element: UINT;

    if name.is_null() || *name == 0 {
        return core::ptr::null_mut();
    }

    element = atoi(name) as UINT;
    part = strchr(name, ']' as core::ffi::c_int)
        .offset(1 as isize);

    if (*constant).desc.Elements > element {
        let c: *mut ctab_constant = if !(*constant).constants.is_null() {
            (*constant).constants.offset(element as isize)
        } else {
            constant
        };

        let ch = *part;
        part = part.offset(1);
        match ch as core::ffi::c_int {
            46 => {
                return get_constant_by_name(
                    core::ptr::null_mut::<ID3DXConstantTableImpl>(),
                    c,
                    part,
                );
            }
            91 => {
                return get_constant_element_by_name(c, part);
            }
            0 => {
                return c;
            }
            _ => {}
        }
    }

    core::ptr::null_mut()
}
unsafe extern "C" fn get_constant_by_name(
    table: *mut ID3DXConstantTableImpl,
    constant: *mut ctab_constant,
    name: *const core::ffi::c_char,
) -> *mut ctab_constant {
    let mut i: UINT = 0;
    let mut count: UINT;
    let mut length: UINT;
    let mut handles: *mut ctab_constant;
    let mut part: *const core::ffi::c_char;

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/shader.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"get_constant_by_name\0" as *const u8 as *const core::ffi::c_char,
            818 as core::ffi::c_int,
            b"table %p, constant %p, name %s\n\0" as *const u8 as *const core::ffi::c_char,
            table,
            constant,
            debugstr_a(name),
        );
    }

    if name.is_null() || *name == 0 {
        return core::ptr::null_mut();
    }

    if constant.is_null() {
        count = (*table).desc.Constants;
        handles = (*table).constants;
    } else {
        count = (*constant).desc.StructMembers;
        handles = (*constant).constants;
    }

    length = strcspn(name, b"[.\0".as_ptr() as *const core::ffi::c_char) as UINT;
    part = name.add(length as usize);

    while i < count {
        if strlen((*handles.add(i as usize)).desc.Name) == length as usize
            && strncmp(
                (*handles.add(i as usize)).desc.Name,
                name,
                length as usize,
            ) == 0
        {
            let c = *part as u8;
            part = part.add(1);
            match c {
                b'.' => {
                    return get_constant_by_name(
                        core::ptr::null_mut(),
                        handles.add(i as usize),
                        part,
                    );
                }
                b'[' => {
                    return get_constant_element_by_name(handles.add(i as usize), part);
                }
                _ => {
                    if (*__wine_dbch___default).flags as core::ffi::c_int
                        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
                        != 0
                    {
                        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                        let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                        ros_dbg_log(
                            __dbcl_0,
                            __dbch_0,
                            b"dll/directx/wine/d3dx9_36/shader.c\0"
                                as *const u8 as *const core::ffi::c_char,
                            b"get_constant_by_name\0" as *const u8 as *const core::ffi::c_char,
                            849 as core::ffi::c_int,
                            b"Returning parameter %p\n\0" as *const u8 as *const core::ffi::c_char,
                            handles.add(i as usize),
                        );
                    }
                    return handles.add(i as usize);
                }
            }
        }
        i = i.wrapping_add(1);
    }

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_1,
            __dbch_1,
            b"dll/directx/wine/d3dx9_36/shader.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"get_constant_by_name\0" as *const u8 as *const core::ffi::c_char,
            855 as core::ffi::c_int,
            b"Constant not found\n\0" as *const u8 as *const core::ffi::c_char,
        );
    }

    core::ptr::null_mut()
}
unsafe extern "C" fn is_valid_sub_constant(parent: *mut ctab_constant, handle: D3DXHANDLE) -> *mut ctab_constant {
    let mut c: *mut ctab_constant = core::ptr::null_mut();
    let mut i: UINT;
    let count: UINT;

    if (*parent).constants.is_null() {
        return core::ptr::null_mut();
    }

    count = if (*parent).desc.Elements > 1 {
        (*parent).desc.Elements
    } else {
        (*parent).desc.StructMembers
    };

    i = 0;
    while i < count {
        if handle_from_constant((*parent).constants.add(i as usize)) == handle {
            return (*parent).constants.add(i as usize);
        }

        c = is_valid_sub_constant((*parent).constants.add(i as usize), handle);
        if !c.is_null() {
            return c;
        }

        i = i.wrapping_add(1);
    }

    core::ptr::null_mut()
}
unsafe extern "C" fn get_valid_constant(table: *mut ID3DXConstantTableImpl, handle: D3DXHANDLE) -> *mut ctab_constant {
    let mut c: *mut ctab_constant;
    let mut i: UINT = 0 as UINT;

    if handle.is_null() {
        return core::ptr::null_mut();
    }

    while i < (*table).desc.Constants {
        if handle_from_constant((*table).constants.add(i as usize)) == handle {
            return (*table).constants.add(i as usize);
        }

        c = is_valid_sub_constant((*table).constants.add(i as usize), handle);
        if !c.is_null() {
            return c;
        }
        i = i.wrapping_add(1);
    }

    if ((*table).flags & D3DXCONSTTABLE_LARGEADDRESSAWARE as DWORD) != 0 {
        return core::ptr::null_mut();
    }

    get_constant_by_name(table, core::ptr::null_mut(), handle as *const core::ffi::c_char)
}

unsafe extern "system" fn ID3DXConstantTableImpl_QueryInterface(iface: *mut ID3DXConstantTable, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
        || IsEqualGUID!(riid, &raw const IID_ID3DXBuffer) != false
        || IsEqualGUID!(riid, &raw const IID_ID3DXConstantTable) != false
    {
        ID3DXConstantTable_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"Interface %s not found.\n\0".as_ptr() as *const core::ffi::c_char,
        debugstr_guid(riid),
    );

    E_NOINTERFACE
}

unsafe extern "system" fn ID3DXConstantTableImpl_AddRef(iface: *mut ID3DXConstantTable) -> ULONG {
    let table: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*table).ref_) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn ID3DXConstantTableImpl_Release(iface: *mut ID3DXConstantTable) -> ULONG {
    let table: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*table).ref_) as *mut LONG) as ULONG;

    if refcount == 0 {
        free_constant_table(table);
        free(table as *mut core::ffi::c_void);
    }

    refcount
}
unsafe extern "system" fn ID3DXConstantTableImpl_GetBufferPointer(iface: *mut ID3DXConstantTable) -> *mut core::ffi::c_void {
    let table: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return (*table).ctab as *mut core::ffi::c_void;
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetBufferSize(iface: *mut ID3DXConstantTable) -> DWORD {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    return (*This).size;
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetDesc(iface: *mut ID3DXConstantTable, desc: *mut D3DXCONSTANTTABLE_DESC) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    if desc.is_null() {
        return D3DERR_INVALIDCALL;
    }

    *desc = (*This).desc;

    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_shader_get_ctab_constant(iface: *mut ID3DXConstantTable, constant: D3DXHANDLE) -> *const ctab_constant {
    let ctab: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return get_valid_constant(ctab, constant);
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetConstantDesc(iface: *mut ID3DXConstantTable, constant: D3DXHANDLE, desc: *mut D3DXCONSTANT_DESC, count: *mut UINT) -> HRESULT {
    let ctab: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let c: *mut ctab_constant = get_valid_constant(ctab, constant);

    if c.is_null() {
        WARN!("Invalid argument specified\n");
        return D3DERR_INVALIDCALL;
    }

    if !desc.is_null() {
        *desc = (*c).desc;
    }
    if !count.is_null() {
        *count = 1;
    }

    return D3D_OK;
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetSamplerIndex(iface: *mut ID3DXConstantTable, constant: D3DXHANDLE) -> UINT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let c: *mut ctab_constant = get_valid_constant(This, constant);
    if c.is_null() || (*c).desc.RegisterSet != D3DXRS_SAMPLER {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return (-(1 as i32)) as UINT;
    }
    return (*c).desc.RegisterIndex;
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetConstant(iface: *mut ID3DXConstantTable, constant: D3DXHANDLE, index: UINT) -> D3DXHANDLE {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let mut c: *mut ctab_constant;

    if !constant.is_null() {
        c = get_valid_constant(This, constant);
        if !c.is_null() && index < (*c).desc.StructMembers {
            c = (*c).constants.offset(index as isize);
            return handle_from_constant(c);
        }
    } else {
        if index < (*This).desc.Constants {
            c = (*This).constants.offset(index as isize);
            return handle_from_constant(c);
        }
    }

    WARN!(b"Index out of range\n\0".as_ptr() as PCHAR);
    return core::ptr::null_mut();
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetConstantByName(
    iface: *mut ID3DXConstantTable,
    constant: D3DXHANDLE,
    name: *const core::ffi::c_char,
) -> D3DXHANDLE {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let mut c: *mut ctab_constant = get_valid_constant(This, constant);

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/shader.c\0"
                .as_ptr() as *const core::ffi::c_char,
            b"ID3DXConstantTableImpl_GetConstantByName\0".as_ptr() as *const core::ffi::c_char,
            1062 as core::ffi::c_int,
            b"iface %p, constant %p, name %s.\n\0".as_ptr() as *const core::ffi::c_char,
            iface,
            constant,
            debugstr_a(name),
        );
    }

    c = get_constant_by_name(This, c, name);

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/directx/wine/d3dx9_36/shader.c\0"
                .as_ptr() as *const core::ffi::c_char,
            b"ID3DXConstantTableImpl_GetConstantByName\0".as_ptr() as *const core::ffi::c_char,
            1065 as core::ffi::c_int,
            b"Returning constant %p\n\0".as_ptr() as *const core::ffi::c_char,
            c,
        );
    }

    return handle_from_constant(c);
}

unsafe extern "system" fn ID3DXConstantTableImpl_GetConstantElement(iface: *mut ID3DXConstantTable, constant: D3DXHANDLE, index: UINT) -> D3DXHANDLE {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let mut c: *mut ctab_constant = get_valid_constant(This, constant);

    if !c.is_null() && index < (*c).desc.Elements {
        if (*c).desc.Elements > 1 {
            c = (*c).constants.add(index as usize);
        }
        return handle_from_constant(c);
    }

    WARN!("Invalid argument specified\n");
    core::ptr::null_mut()
}
unsafe extern "C" fn get_index(indata: *const *const core::ffi::c_void, index: UINT, is_pointer: BOOL) -> DWORD {
    if indata.is_null() {
        return 0;
    }

    if is_pointer != 0 {
        return *(*(indata as *const *const DWORD).add((index / 16) as usize))
            .add((index % 16) as usize);
    }

    return *(*(indata as *const *const DWORD)).add(index as usize);
}
unsafe extern "C" fn set(
    table: *mut ID3DXConstantTableImpl,
    device: *mut IDirect3DDevice9,
    constant: *mut ctab_constant,
    indata: *mut *const ::core::ffi::c_void,
    intype: D3DXPARAMETER_TYPE,
    size: *mut UINT,
    incol: UINT,
    inclass: D3DXPARAMETER_CLASS,
    index: UINT,
    is_pointer: BOOL,
) -> UINT {
    let desc: *mut D3DXCONSTANT_DESC = core::ptr::addr_of_mut!((*constant).desc);
    let mut l: UINT = 0;
    let mut i: UINT = 0;
    let mut regcount: UINT = 1;
    let mut regsize: UINT = 1;
    let mut cin: UINT = 1;
    let mut rin: UINT = 1;
    let mut ret: UINT = 0;
    let mut last: UINT = 0;
    let mut tmp: DWORD = 0;

    let cls: ::core::ffi::c_uint = (*desc).Class as ::core::ffi::c_uint;
    let inc: ::core::ffi::c_uint = inclass as ::core::ffi::c_uint;
    let rs: ::core::ffi::c_uint = (*desc).RegisterSet as ::core::ffi::c_uint;

    /* size too small to set anything */
    if *size < (*desc).Rows.wrapping_mul((*desc).Columns) {
        *size = 0;
        return 0;
    }

    /* D3DXPC_STRUCT is somewhat special */
    if cls == D3DXPC_STRUCT {
        /*
         * Struct array sets the last complete input to the first struct element, all other
         * elements are not set.
         * E.g.: struct {int i;} s1[2];
         *       SetValue(device, "s1", [1, 2], 8) => s1 = {2, x};
         *
         *       struct {int i; int n} s2[2];
         *       SetValue(device, "s2", [1, 2, 3, 4, 5], 20) => s1 = {{3, 4}, {x, x}};
         */
        if (*desc).Elements > 1 {
            let mut offset: UINT = (*size)
                .wrapping_div((*desc).Rows.wrapping_mul((*desc).Columns))
                .wrapping_sub(1);

            offset = min((*desc).Elements.wrapping_sub(1), offset);
            last = offset.wrapping_mul((*desc).Rows).wrapping_mul((*desc).Columns);

            if (is_pointer != 0 || inc == D3DXPC_MATRIX_ROWS) && rs != D3DXRS_BOOL {
                set(
                    table,
                    device,
                    (*constant).constants.offset(0 as isize) as *mut ctab_constant,
                    core::ptr::null_mut(),
                    intype,
                    size,
                    incol,
                    inclass,
                    0,
                    is_pointer,
                );
            } else {
                last = last.wrapping_add(set(
                    table,
                    device,
                    (*constant).constants.offset(0 as isize) as *mut ctab_constant,
                    indata,
                    intype,
                    size,
                    incol,
                    inclass,
                    index.wrapping_add(last),
                    is_pointer,
                ));
            }
        } else {
            /*
             * D3DXRS_BOOL is always set. As there are only 16 bools and there are
             * exactly 16 input values, use matrix transpose.
             */
            if inc == D3DXPC_MATRIX_ROWS && rs == D3DXRS_BOOL {
                let mut mat: D3DXMATRIX = core::mem::zeroed();
                let mut m: *mut D3DXMATRIX = core::ptr::null_mut();
                let mut min: D3DXMATRIX = core::mem::zeroed();

                if is_pointer != 0 {
                    min = *(*indata.offset(index.wrapping_div(16) as isize) as *mut D3DXMATRIX);
                } else {
                    min = **(indata as *mut *mut D3DXMATRIX);
                }

                D3DXMatrixTranspose(&raw mut mat, &raw mut min);
                m = &raw mut mat;
                i = 0;
                while i < (*desc).StructMembers {
                    last = last.wrapping_add(set(
                        table,
                        device,
                        (*constant).constants.offset(i as isize) as *mut ctab_constant,
                        &raw mut m as *mut *const ::core::ffi::c_void,
                        intype,
                        size,
                        incol,
                        D3DXPC_SCALAR,
                        index.wrapping_add(last),
                        is_pointer,
                    ));
                    i = i.wrapping_add(1);
                }
            }
            /*
             * For pointers or for matrix rows, only the first member is set.
             * All other members are set to 0. This is not true for D3DXRS_BOOL.
             * E.g.: struct {int i; int n} s;
             *       SetValue(device, "s", [1, 2], 8) => s = {1, 0};
             */
            else if (is_pointer != 0 || inc == D3DXPC_MATRIX_ROWS) && rs != D3DXRS_BOOL {
                last = set(
                    table,
                    device,
                    (*constant).constants.offset(0 as isize) as *mut ctab_constant,
                    indata,
                    intype,
                    size,
                    incol,
                    inclass,
                    index.wrapping_add(last),
                    is_pointer,
                );

                i = 1;
                while i < (*desc).StructMembers {
                    set(
                        table,
                        device,
                        (*constant).constants.offset(i as isize) as *mut ctab_constant,
                        core::ptr::null_mut(),
                        intype,
                        size,
                        incol,
                        inclass,
                        0,
                        is_pointer,
                    );
                    i = i.wrapping_add(1);
                }
            } else {
                i = 0;
                while i < (*desc).StructMembers {
                    last = last.wrapping_add(set(
                        table,
                        device,
                        (*constant).constants.offset(i as isize) as *mut ctab_constant,
                        indata,
                        intype,
                        size,
                        incol,
                        D3DXPC_SCALAR,
                        index.wrapping_add(last),
                        is_pointer,
                    ));
                    i = i.wrapping_add(1);
                }
            }
        }

        return last;
    }

    /* elements */
    if (*desc).Elements > 1 {
        i = 0;
        while i < (*desc).Elements && *size > 0 {
            last = last.wrapping_add(set(
                table,
                device,
                (*constant).constants.offset(i as isize) as *mut ctab_constant,
                indata,
                intype,
                size,
                incol,
                inclass,
                index.wrapping_add(last),
                is_pointer,
            ));

            /* adjust the vector size for matrix rows */
            if inc == D3DXPC_MATRIX_ROWS
                && cls == D3DXPC_VECTOR
                && i.wrapping_rem(4) == 3
            {
                last = last.wrapping_add(12);
                *size = if *size < 12 {
                    0
                } else {
                    (*size).wrapping_sub(12)
                };
            }
            i = i.wrapping_add(1);
        }

        return last;
    }

    if cls == D3DXPC_SCALAR || cls == D3DXPC_VECTOR || cls == D3DXPC_MATRIX_ROWS {
        regcount = min((*desc).RegisterCount, (*desc).Rows);
        if inc == D3DXPC_MATRIX_ROWS {
            cin = incol;
        } else {
            rin = incol;
        }
        regsize = (*desc).Columns;
    } else if cls == D3DXPC_MATRIX_COLUMNS {
        regcount = min((*desc).RegisterCount, (*desc).Columns);
        if inc == D3DXPC_MATRIX_ROWS {
            rin = incol;
        } else {
            cin = incol;
        }
        regsize = (*desc).Rows;
    } else {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            ros_dbg_log(
                __WINE_DBCL_FIXME,
                __wine_dbch___default,
                b"dll/directx/wine/d3dx9_36/shader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"set\0" as *const u8 as *const ::core::ffi::c_char,
                1233 as ::core::ffi::c_int,
                b"Unhandled variable class %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debug_d3dxparameter_class((*desc).Class),
            );
        }
        return 0;
    }

    /* specific stuff for different in types */
    if inc == D3DXPC_SCALAR {
        ret = (*desc).Columns.wrapping_mul((*desc).Rows);
        *size = (*size).wrapping_sub((*desc).Columns.wrapping_mul((*desc).Rows));
    } else if inc == D3DXPC_VECTOR {
        if cls == D3DXPC_MATRIX_ROWS {
            if *size < regcount.wrapping_mul(4) {
                *size = 0;
                return 0;
            }
            ret = 4 * regcount;
            *size = (*size).wrapping_sub(4 * regcount);
        } else if cls == D3DXPC_MATRIX_COLUMNS {
            ret = 4 * regsize;
            *size = (*size).wrapping_sub(4 * regcount);
        } else if cls == D3DXPC_SCALAR {
            ret = 1;
            *size = (*size).wrapping_sub(ret);
        } else if cls == D3DXPC_VECTOR {
            ret = 4;
            *size = (*size).wrapping_sub(ret);
        } else {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                ros_dbg_log(
                    __WINE_DBCL_FIXME,
                    __wine_dbch___default,
                    b"dll/directx/wine/d3dx9_36/shader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"set\0" as *const u8 as *const ::core::ffi::c_char,
                    1274 as ::core::ffi::c_int,
                    b"Unhandled variable class %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    debug_d3dxparameter_class((*desc).Class),
                );
            }
            return 0;
        }
    } else if inc == D3DXPC_MATRIX_ROWS {
        if cls == D3DXPC_MATRIX_ROWS || cls == D3DXPC_MATRIX_COLUMNS {
            if *size < 16 {
                *size = 0;
                return 0;
            }
            ret = 16;
        } else if cls == D3DXPC_SCALAR {
            ret = 4;
        } else if cls == D3DXPC_VECTOR {
            ret = 1;
        } else {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                ros_dbg_log(
                    __WINE_DBCL_FIXME,
                    __wine_dbch___default,
                    b"dll/directx/wine/d3dx9_36/shader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"set\0" as *const u8 as *const ::core::ffi::c_char,
                    1301 as ::core::ffi::c_int,
                    b"Unhandled variable class %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    debug_d3dxparameter_class((*desc).Class),
                );
            }
            return 0;
        }
        *size = (*size).wrapping_sub(ret);
    } else if inc == D3DXPC_MATRIX_COLUMNS {
        if cls == D3DXPC_MATRIX_ROWS || cls == D3DXPC_MATRIX_COLUMNS {
            if *size < 16 {
                *size = 0;
                return 0;
            }
            ret = 16;
        } else if cls == D3DXPC_SCALAR {
            ret = 1;
        } else if cls == D3DXPC_VECTOR {
            ret = 4;
        } else {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                ros_dbg_log(
                    __WINE_DBCL_FIXME,
                    __wine_dbch___default,
                    b"dll/directx/wine/d3dx9_36/shader.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"set\0" as *const u8 as *const ::core::ffi::c_char,
                    1329 as ::core::ffi::c_int,
                    b"Unhandled variable class %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    debug_d3dxparameter_class((*desc).Class),
                );
            }
            return 0;
        }
        *size = (*size).wrapping_sub(ret);
    } else {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            ros_dbg_log(
                __WINE_DBCL_FIXME,
                __wine_dbch___default,
                b"dll/directx/wine/d3dx9_36/shader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"set\0" as *const u8 as *const ::core::ffi::c_char,
                1336 as ::core::ffi::c_int,
                b"Unhandled variable class %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debug_d3dxparameter_class(inclass),
            );
        }
        return 0;
    }

    /* set the registers */
    if rs == D3DXRS_BOOL {
        regcount = min((*desc).RegisterCount, (*desc).Columns.wrapping_mul((*desc).Rows));
        l = 0;
        i = 0;
        while i < regcount {
            let mut out: BOOL = 0;
            let t: DWORD = get_index(
                indata,
                index
                    .wrapping_add(i.wrapping_div(regsize).wrapping_mul(rin))
                    .wrapping_add(l.wrapping_mul(cin)),
                is_pointer,
            );

            set_number(
                &raw mut tmp as *mut ::core::ffi::c_void,
                (*desc).Type,
                &raw mut t as *const ::core::ffi::c_void,
                intype,
            );
            set_number(
                &raw mut out as *mut ::core::ffi::c_void,
                D3DXPT_BOOL,
                &raw mut tmp as *const ::core::ffi::c_void,
                (*desc).Type,
            );
            if is_vertex_shader((*table).desc.Version) != 0 {
                IDirect3DDevice9_SetVertexShaderConstantB(
                    device,
                    (*desc).RegisterIndex.wrapping_add(i),
                    &raw mut out,
                    1,
                );
            } else {
                IDirect3DDevice9_SetPixelShaderConstantB(
                    device,
                    (*desc).RegisterIndex.wrapping_add(i),
                    &raw mut out,
                    1,
                );
            }

            l = l.wrapping_add(1);
            if l >= regsize {
                l = 0;
            }
            i = i.wrapping_add(1);
        }
        return ret;
    } else if rs == D3DXRS_INT4 {
        i = 0;
        while i < regcount {
            let mut vec: [INT; 4] = [
                0,
                0,
                1,
                0,
            ];

            l = 0;
            while l < regsize {
                let t: DWORD = get_index(
                    indata,
                    index
                        .wrapping_add(i.wrapping_mul(rin))
                        .wrapping_add(l.wrapping_mul(cin)),
                    is_pointer,
                );

                set_number(
                    &raw mut tmp as *mut ::core::ffi::c_void,
                    (*desc).Type,
                    &raw mut t as *const ::core::ffi::c_void,
                    intype,
                );
                set_number(
                    (&raw mut vec as *mut INT).offset(l as isize) as *mut INT as *mut ::core::ffi::c_void,
                    D3DXPT_INT,
                    &raw mut tmp as *const ::core::ffi::c_void,
                    (*desc).Type,
                );
                l = l.wrapping_add(1);
            }

            if is_vertex_shader((*table).desc.Version) != 0 {
                IDirect3DDevice9_SetVertexShaderConstantI(
                    device,
                    (*desc).RegisterIndex.wrapping_add(i),
                    &raw mut vec as *mut INT,
                    1,
                );
            } else {
                IDirect3DDevice9_SetPixelShaderConstantI(
                    device,
                    (*desc).RegisterIndex.wrapping_add(i),
                    &raw mut vec as *mut INT,
                    1,
                );
            }
            i = i.wrapping_add(1);
        }
        return ret;
    } else if rs == D3DXRS_FLOAT4 {
        i = 0;
        while i < regcount {
            let mut vec: [FLOAT; 4] = [0 as FLOAT; 4];

            l = 0;
            while l < regsize {
                let t: DWORD = get_index(
                    indata,
                    index
                        .wrapping_add(i.wrapping_mul(rin))
                        .wrapping_add(l.wrapping_mul(cin)),
                    is_pointer,
                );

                set_number(
                    &raw mut tmp as *mut ::core::ffi::c_void,
                    (*desc).Type,
                    &raw mut t as *const ::core::ffi::c_void,
                    intype,
                );
                set_number(
                    (&raw mut vec as *mut FLOAT).offset(l as isize) as *mut FLOAT as *mut ::core::ffi::c_void,
                    D3DXPT_FLOAT,
                    &raw mut tmp as *const ::core::ffi::c_void,
                    (*desc).Type,
                );
                l = l.wrapping_add(1);
            }

            if is_vertex_shader((*table).desc.Version) != 0 {
                IDirect3DDevice9_SetVertexShaderConstantF(
                    device,
                    (*desc).RegisterIndex.wrapping_add(i),
                    &raw mut vec as *mut FLOAT,
                    1,
                );
            } else {
                IDirect3DDevice9_SetPixelShaderConstantF(
                    device,
                    (*desc).RegisterIndex.wrapping_add(i),
                    &raw mut vec as *mut FLOAT,
                    1,
                );
            }
            i = i.wrapping_add(1);
        }
        return ret;
    } else {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            ros_dbg_log(
                __WINE_DBCL_FIXME,
                __wine_dbch___default,
                b"dll/directx/wine/d3dx9_36/shader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"set\0" as *const u8 as *const ::core::ffi::c_char,
                1401 as ::core::ffi::c_int,
                b"Unhandled register set %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                debug_d3dxparameter_registerset((*desc).RegisterSet),
            );
        }
        return 0;
    }
}
unsafe extern "C" fn set_scalar(table: *mut ID3DXConstantTableImpl, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, mut indata: *const ::core::ffi::c_void, intype: D3DXPARAMETER_TYPE) -> HRESULT {
    let c: *mut ctab_constant = get_valid_constant(table, constant);
    let mut count: UINT = 1;

    if c.is_null() {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    match (*c).desc.Class {
        D3DXPC_SCALAR => {
            set(table, device, c, core::ptr::addr_of_mut!(indata), intype, core::ptr::addr_of_mut!(count), (*c).desc.Columns, D3DXPC_SCALAR, 0, (FALSE) as BOOL);
            return D3D_OK;
        }

        D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
            return D3D_OK;
        }

        _ => {
            FIXME!(b"Unhandled parameter class %s\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*c).desc.Class));
            return D3DERR_INVALIDCALL;
        }
    }
}
unsafe extern "C" fn set_scalar_array(table: *mut ID3DXConstantTableImpl, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, indata: *const ::core::ffi::c_void, count: UINT, intype: D3DXPARAMETER_TYPE) -> HRESULT {
    let mut indata = indata;
    let mut count = count;
    let c: *mut ctab_constant = get_valid_constant(table, constant);

    if c.is_null() {
        WARN!("Invalid argument specified\n");
        return D3DERR_INVALIDCALL;
    }

    match (*c).desc.Class {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
            set(table, device, c, core::ptr::addr_of_mut!(indata), intype, core::ptr::addr_of_mut!(count), (*c).desc.Columns, D3DXPC_SCALAR, 0, (FALSE) as BOOL);
            return D3D_OK;
        }
        _ => {
            FIXME!("Unhandled parameter class %s\n", debug_d3dxparameter_class((*c).desc.Class));
            return D3DERR_INVALIDCALL;
        }
    }
}
unsafe extern "C" fn set_vector(
    table: *mut ID3DXConstantTableImpl,
    device: *mut IDirect3DDevice9,
    constant: D3DXHANDLE,
    mut indata: *const ::core::ffi::c_void,
    intype: D3DXPARAMETER_TYPE,
) -> HRESULT {
    let c: *mut ctab_constant = get_valid_constant(table, constant);
    let mut count: UINT = 4;

    if c.is_null() {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    match (*c).desc.Class {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_STRUCT => {
            set(
                table,
                device,
                c,
                &raw mut indata,
                intype,
                &raw mut count,
                4,
                D3DXPC_VECTOR,
                0,
                (FALSE) as BOOL,
            );
            return D3D_OK;
        }
        D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS => {
            return D3D_OK;
        }
        _ => {
            FIXME!(
                b"Unhandled parameter class %s\n\0".as_ptr() as PCHAR,
                debug_d3dxparameter_class((*c).desc.Class),
            );
            return D3DERR_INVALIDCALL;
        }
    }
}
unsafe extern "C" fn set_vector_array(table: *mut ID3DXConstantTableImpl, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, mut indata: *const ::core::ffi::c_void, mut count: UINT, intype: D3DXPARAMETER_TYPE) -> HRESULT {
    let c: *mut ctab_constant = get_valid_constant(table, constant);

    if c.is_null() {
        WARN!("Invalid argument specified\n");
        return D3DERR_INVALIDCALL;
    }

    match (*c).desc.Class {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
            count = count.wrapping_mul(4);
            set(table, device, c, &raw mut indata, intype, &raw mut count, 4, D3DXPC_VECTOR, 0, (FALSE) as BOOL);
            return D3D_OK;
        }
        _ => {
            FIXME!("Unhandled parameter class %s\n", debug_d3dxparameter_class((*c).desc.Class));
            return D3DERR_INVALIDCALL;
        }
    }
}
unsafe extern "C" fn set_matrix_array(table: *mut ID3DXConstantTableImpl, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, indata: *const ::core::ffi::c_void, mut count: UINT, transpose: BOOL) -> HRESULT {
    let mut indata = indata;
    let c: *mut ctab_constant = get_valid_constant(table, constant);

    if c.is_null() {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    match (*c).desc.Class {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
            count = count.wrapping_mul(16);
            set(
                table,
                device,
                c,
                &raw mut indata,
                D3DXPT_FLOAT,
                &raw mut count,
                4,
                if transpose != 0 { D3DXPC_MATRIX_ROWS } else { D3DXPC_MATRIX_COLUMNS },
                0,
                (FALSE) as BOOL,
            );
            return D3D_OK;
        }

        _ => {
            FIXME!(b"Unhandled parameter class %s\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*c).desc.Class));
            return D3DERR_INVALIDCALL;
        }
    }
}
unsafe extern "C" fn set_matrix_pointer_array(table: *mut ID3DXConstantTableImpl, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, indata: *mut *const core::ffi::c_void, mut count: UINT, transpose: BOOL) -> HRESULT {
    let c: *mut ctab_constant = get_valid_constant(table, constant);

    if c.is_null() {
        WARN!("Invalid argument specified\n");
        return D3DERR_INVALIDCALL;
    }

    match (*c).desc.Class {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
            count *= 16;
            set(
                table,
                device,
                c,
                indata,
                D3DXPT_FLOAT,
                core::ptr::addr_of_mut!(count),
                4,
                if transpose != 0 { D3DXPC_MATRIX_ROWS } else { D3DXPC_MATRIX_COLUMNS },
                0,
                (TRUE) as BOOL,
            );
            return D3D_OK;
        }

        _ => {
            FIXME!("Unhandled parameter class %s\n", debug_d3dxparameter_class((*c).desc.Class));
            return D3DERR_INVALIDCALL;
        }
    }
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetDefaults(
    iface: *mut ID3DXConstantTable,
    device: *mut IDirect3DDevice9,
) -> HRESULT {
    let This = impl_from_ID3DXConstantTable(iface);
    let mut i: UINT;

    if device.is_null() {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    i = 0;
    while i < (*This).desc.Constants {
        let desc: *mut D3DXCONSTANT_DESC = &raw mut (*(*This).constants.add(i as usize)).desc;
        let mut hr: HRESULT = 0;

        if !(*desc).DefaultValue.is_null() {
            match (*desc).RegisterSet as UINT {
                D3DXRS_BOOL => {
                    if is_vertex_shader((*This).desc.Version) != 0 {
                        hr = IDirect3DDevice9_SetVertexShaderConstantB(
                            device,
                            (*desc).RegisterIndex,
                            (*desc).DefaultValue as *const BOOL,
                            (*desc).RegisterCount,
                        );
                    } else {
                        hr = IDirect3DDevice9_SetPixelShaderConstantB(
                            device,
                            (*desc).RegisterIndex,
                            (*desc).DefaultValue as *const BOOL,
                            (*desc).RegisterCount,
                        );
                    }
                }
                D3DXRS_INT4 => {
                    if is_vertex_shader((*This).desc.Version) != 0 {
                        hr = IDirect3DDevice9_SetVertexShaderConstantI(
                            device,
                            (*desc).RegisterIndex,
                            (*desc).DefaultValue as *const ::core::ffi::c_int,
                            (*desc).RegisterCount,
                        );
                    } else {
                        hr = IDirect3DDevice9_SetPixelShaderConstantI(
                            device,
                            (*desc).RegisterIndex,
                            (*desc).DefaultValue as *const ::core::ffi::c_int,
                            (*desc).RegisterCount,
                        );
                    }
                }
                D3DXRS_FLOAT4 => {
                    if is_vertex_shader((*This).desc.Version) != 0 {
                        hr = IDirect3DDevice9_SetVertexShaderConstantF(
                            device,
                            (*desc).RegisterIndex,
                            (*desc).DefaultValue as *const ::core::ffi::c_float,
                            (*desc).RegisterCount,
                        );
                    } else {
                        hr = IDirect3DDevice9_SetPixelShaderConstantF(
                            device,
                            (*desc).RegisterIndex,
                            (*desc).DefaultValue as *const ::core::ffi::c_float,
                            (*desc).RegisterCount,
                        );
                    }
                }
                _ => {
                    FIXME!(
                        b"Unhandled register set %s\n\0".as_ptr() as PCHAR,
                        debug_d3dxparameter_registerset((*desc).RegisterSet),
                    );
                    hr = E_NOTIMPL;
                }
            }

            if hr != D3D_OK {
                return hr;
            }
        }

        i = i.wrapping_add(1);
    }

    D3D_OK
}
unsafe extern "system" fn ID3DXConstantTableImpl_SetValue(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, mut data: *const ::core::ffi::c_void, mut bytes: UINT) -> HRESULT {
    let table: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    let c: *mut ctab_constant = get_valid_constant(table, constant);
    let mut desc: *mut D3DXCONSTANT_DESC;

    if device.is_null() || c.is_null() || data.is_null() {
        WARN!("Invalid argument specified\n");
        return D3DERR_INVALIDCALL;
    }

    desc = &raw mut (*c).desc;

    match (*desc).Class {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
            bytes = bytes / 4;
            set(table, device, c, &raw mut data, (*desc).Type, &raw mut bytes, (*desc).Columns, D3DXPC_SCALAR, 0, (FALSE) as BOOL);
            return D3D_OK;
        }
        _ => {
            FIXME!("Unhandled parameter class %s\n", debug_d3dxparameter_class((*desc).Class));
            return D3DERR_INVALIDCALL;
        }
    }
}
unsafe extern "system" fn ID3DXConstantTableImpl_SetBool(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, b: BOOL) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return set_scalar(This, device, constant, core::ptr::addr_of!(b) as *const ::core::ffi::c_void, D3DXPT_BOOL);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetBoolArray(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, b: *const BOOL, count: UINT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return set_scalar_array(This, device, constant, b as *const ::core::ffi::c_void, count, D3DXPT_BOOL);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetInt(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, n: INT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return set_scalar(This, device, constant, core::ptr::addr_of!(n) as *const ::core::ffi::c_void, D3DXPT_INT);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetIntArray(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, n: *const INT, count: UINT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    return set_scalar_array(This, device, constant, n as *const ::core::ffi::c_void, count, D3DXPT_INT);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetFloat(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, f: f32) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return set_scalar(This, device, constant, core::ptr::addr_of_mut!(f) as *const ::core::ffi::c_void, D3DXPT_FLOAT);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetFloatArray(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, f: *const f32, count: UINT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    return set_scalar_array(This, device, constant, f as *const ::core::ffi::c_void, count, D3DXPT_FLOAT);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetVector(
    iface: *mut ID3DXConstantTable,
    device: *mut IDirect3DDevice9,
    constant: D3DXHANDLE,
    vector: *const D3DXVECTOR4,
) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    return set_vector(This, device, constant, vector as *const ::core::ffi::c_void, D3DXPT_FLOAT);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetVectorArray(
    iface: *mut ID3DXConstantTable,
    device: *mut IDirect3DDevice9,
    constant: D3DXHANDLE,
    vector: *const D3DXVECTOR4,
    count: UINT,
) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    set_vector_array(
        This,
        device,
        constant,
        vector as *const ::core::ffi::c_void,
        count,
        D3DXPT_FLOAT,
    )
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetMatrix(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, matrix: *const D3DXMATRIX) -> HRESULT {
    let mut This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    return set_matrix_array(This, device, constant, matrix as *const ::core::ffi::c_void, 1, (FALSE) as BOOL);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetMatrixArray(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, matrix: *const D3DXMATRIX, count: UINT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/shader.c\0".as_ptr() as *const ::core::ffi::c_char,
            b"ID3DXConstantTableImpl_SetMatrixArray\0".as_ptr() as *const ::core::ffi::c_char,
            1772 as ::core::ffi::c_int,
            b"iface %p, device %p, constant %p, matrix %p, count %u\n\0".as_ptr() as *const ::core::ffi::c_char,
            iface,
            device,
            constant,
            matrix,
            count,
        );
    }
    return set_matrix_array(This, device, constant, matrix as *const ::core::ffi::c_void, count, (FALSE) as BOOL);
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetMatrixPointerArray(
    iface: *mut ID3DXConstantTable,
    device: *mut IDirect3DDevice9,
    constant: D3DXHANDLE,
    matrix: *mut *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return set_matrix_pointer_array(
        This,
        device,
        constant,
        matrix as *mut *const core::ffi::c_void,
        count,
        (FALSE) as BOOL,
    );
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetMatrixTranspose(
    iface: *mut ID3DXConstantTable,
    device: *mut IDirect3DDevice9,
    constant: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    set_matrix_array(This, device, constant, matrix as *const ::core::ffi::c_void, 1, (TRUE) as BOOL)
}

unsafe extern "system" fn ID3DXConstantTableImpl_SetMatrixTransposeArray(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, matrix: *const D3DXMATRIX, count: UINT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);
    return set_matrix_array(This, device, constant, matrix as *const ::core::ffi::c_void, count, (TRUE) as BOOL);
}
unsafe extern "system" fn ID3DXConstantTableImpl_SetMatrixTransposePointerArray(iface: *mut ID3DXConstantTable, device: *mut IDirect3DDevice9, constant: D3DXHANDLE, matrix: *mut *const D3DXMATRIX, count: UINT) -> HRESULT {
    let This: *mut ID3DXConstantTableImpl = impl_from_ID3DXConstantTable(iface);

    return set_matrix_pointer_array(This, device, constant, matrix as *mut *const core::ffi::c_void, count, (TRUE) as BOOL);
}
unsafe extern "C" fn parse_ctab_constant_type(
    ctab: *const ::core::ffi::c_char,
    typeoffset: DWORD,
    constant: *mut ctab_constant,
    is_element: BOOL,
    index: WORD,
    max_index: WORD,
    offset: *mut DWORD,
    nameoffset: DWORD,
    regset: UINT,
) -> HRESULT {
    let type_ = ctab.offset(typeoffset as isize) as *const D3DXSHADER_TYPEINFO;
    let mut memberinfo: *const D3DXSHADER_STRUCTMEMBERINFO = core::ptr::null();
    let mut hr: HRESULT = D3D_OK;
    let mut i: UINT = 0;
    let mut count: UINT = 0;
    let mut size: WORD = 0;

    (*constant).desc.DefaultValue = (if !offset.is_null() {
        ctab.offset(*offset as isize)
    } else {
        core::ptr::null::<::core::ffi::c_char>()
    }) as *const ::core::ffi::c_void;
    (*constant).desc.Class = (*type_).Class as D3DXPARAMETER_CLASS;
    (*constant).desc.Type = (*type_).Type as D3DXPARAMETER_TYPE;
    (*constant).desc.Rows = (*type_).Rows as UINT;
    (*constant).desc.Columns = (*type_).Columns as UINT;
    (*constant).desc.Elements = (if is_element != 0 {
        1 as ::core::ffi::c_int
    } else {
        (*type_).Elements as ::core::ffi::c_int
    }) as UINT;
    (*constant).desc.StructMembers = (*type_).StructMembers as UINT;
    (*constant).desc.Name = ctab.offset(nameoffset as isize);
    (*constant).desc.RegisterSet = regset as D3DXREGISTER_SET;
    (*constant).desc.RegisterIndex = index as UINT;

    if (*type_).Elements as ::core::ffi::c_int > 1 as ::core::ffi::c_int
        && is_element == 0
    {
        count = (*type_).Elements as UINT;
    } else if ((*type_).Class as ::core::ffi::c_int == D3DXPC_STRUCT as ::core::ffi::c_int)
        && (*type_).StructMembers != 0
    {
        memberinfo =
            ctab.offset((*type_).StructMemberInfo as isize) as *const D3DXSHADER_STRUCTMEMBERINFO;
        count = (*type_).StructMembers as UINT;
    }

    if count != 0 {
        let ok: bool = 'run: {
            (*constant).constants = calloc(
                count as size_t,
                core::mem::size_of::<ctab_constant>() as size_t,
            ) as *mut ctab_constant;
            if (*constant).constants.is_null() {
                ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
                hr = E_OUTOFMEMORY;
                break 'run false;
            }

            i = 0;
            while i < count {
                hr = parse_ctab_constant_type(
                    ctab,
                    if !memberinfo.is_null() {
                        (*memberinfo.offset(i as isize)).TypeInfo
                    } else {
                        typeoffset
                    },
                    (*constant).constants.offset(i as isize),
                    memberinfo.is_null() as BOOL,
                    (index as ::core::ffi::c_int + size as ::core::ffi::c_int) as WORD,
                    max_index,
                    offset,
                    if !memberinfo.is_null() {
                        (*memberinfo.offset(i as isize)).Name
                    } else {
                        nameoffset
                    },
                    regset,
                );
                if hr != D3D_OK {
                    break 'run false;
                }
                size = (size as UINT)
                    .wrapping_add((*(*constant).constants.offset(i as isize)).desc.RegisterCount)
                    as WORD;
                i = i.wrapping_add(1);
            }
            true
        };

        if !ok {
            // error:
            if !(*constant).constants.is_null() {
                i = 0;
                while i < count {
                    free_constant((*constant).constants.offset(i as isize));
                    i = i.wrapping_add(1);
                }
                free((*constant).constants as *mut ::core::ffi::c_void);
                (*constant).constants = core::ptr::null_mut();
            }
            return hr;
        }
    } else {
        let cls = (*type_).Class as ::core::ffi::c_int;
        let mut offsetdiff: WORD =
            ((*type_).Columns as ::core::ffi::c_int * (*type_).Rows as ::core::ffi::c_int) as WORD;
        let mut fail: BOOL = (FALSE) as BOOL;

        size = ((*type_).Columns as ::core::ffi::c_int * (*type_).Rows as ::core::ffi::c_int)
            as WORD;

        if regset == D3DXRS_BOOL as UINT {
            fail = (cls != D3DXPC_SCALAR as ::core::ffi::c_int
                && cls != D3DXPC_VECTOR as ::core::ffi::c_int
                && cls != D3DXPC_MATRIX_ROWS as ::core::ffi::c_int
                && cls != D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_int) as ::core::ffi::c_int
                as BOOL;
        } else if regset == D3DXRS_FLOAT4 as UINT
            || regset == D3DXRS_INT4 as UINT
        {
            if cls == D3DXPC_VECTOR as ::core::ffi::c_int {
                size = 1 as WORD;
                offsetdiff = ((*type_).Rows as ::core::ffi::c_int
                    * 4 as ::core::ffi::c_int) as WORD;
            } else if cls == D3DXPC_SCALAR as ::core::ffi::c_int {
                offsetdiff = ((*type_).Rows as ::core::ffi::c_int
                    * 4 as ::core::ffi::c_int) as WORD;
            } else if cls == D3DXPC_MATRIX_ROWS as ::core::ffi::c_int {
                offsetdiff = ((*type_).Rows as ::core::ffi::c_int
                    * 4 as ::core::ffi::c_int) as WORD;
                size = (*type_).Rows as WORD;
            } else if cls == D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_int {
                offsetdiff = ((*type_).Columns as ::core::ffi::c_int
                    * 4 as ::core::ffi::c_int) as WORD;
                size = (*type_).Columns as WORD;
            } else {
                fail = TRUE as BOOL;
            }
        } else if regset == D3DXRS_SAMPLER as UINT {
            size = 1 as WORD;
            fail = (cls != D3DXPC_OBJECT as ::core::ffi::c_int) as ::core::ffi::c_int
                as BOOL;
        } else {
            fail = TRUE as BOOL;
        }

        if fail != 0 {
            ERR!(b"Unhandled register set\n\0".as_ptr() as PCHAR);
        }

        /* offset in bytes => offsetdiff * sizeof(DWORD) */
        if !offset.is_null() {
            *offset = (*offset).wrapping_add(
                (offsetdiff as DWORD).wrapping_mul(4 as DWORD),
            );
        }
    }

    let diff: ::core::ffi::c_int = max_index as ::core::ffi::c_int - index as ::core::ffi::c_int;
    (*constant).desc.RegisterCount = max(
        0 as ::core::ffi::c_int,
        min(diff, size as ::core::ffi::c_int),
    ) as UINT;
    (*constant).desc.Bytes = (4 as UINT)
        .wrapping_mul((*constant).desc.Elements)
        .wrapping_mul((*type_).Rows as UINT)
        .wrapping_mul((*type_).Columns as UINT);

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderConstantTableEx(
    byte_code: *const DWORD,
    flags: DWORD,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    let mut object: *mut ID3DXConstantTableImpl = core::ptr::null_mut();
    let mut data: *const core::ffi::c_void = core::ptr::null();
    let mut hr: HRESULT = 0;
    let mut size: UINT = 0;
    let mut ctab_header: *const D3DXSHADER_CONSTANTTABLE = core::ptr::null();
    let mut constant_info: *const D3DXSHADER_CONSTANTINFO = core::ptr::null();
    let mut i: DWORD = 0;

    if !constant_table.is_null() {
        *constant_table = core::ptr::null_mut();
    }

    if byte_code.is_null() || constant_table.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    if is_valid_bytecode(*byte_code) == 0 {
        WARN!(b"Invalid byte_code specified.\n\0".as_ptr() as PCHAR);
        return D3D_OK;
    }

    if (flags & !D3DXCONSTTABLE_LARGEADDRESSAWARE) != 0 {
        FIXME!(b"Flags %#lx not handled.\n\0".as_ptr() as PCHAR, flags);
    }

    hr = D3DXFindShaderComment(
        byte_code,
        MAKEFOURCC(b'C', b'T', b'A', b'B'),
        &raw mut data,
        &raw mut size,
    );
    if hr != D3D_OK {
        WARN!(b"CTAB not found.\n\0".as_ptr() as PCHAR);
        return D3DXERR_INVALIDDATA;
    }

    if (size as usize) < core::mem::size_of::<D3DXSHADER_CONSTANTTABLE>() {
        WARN!(b"Invalid CTAB size.\n\0".as_ptr() as PCHAR);
        return D3DXERR_INVALIDDATA;
    }

    ctab_header = data as *const D3DXSHADER_CONSTANTTABLE;
    if (*ctab_header).Size as usize != core::mem::size_of::<D3DXSHADER_CONSTANTTABLE>() {
        WARN!(b"Invalid D3DXSHADER_CONSTANTTABLE size.\n\0".as_ptr() as PCHAR);
        return D3DXERR_INVALIDDATA;
    }

    object = calloc(
        1,
        core::mem::size_of::<ID3DXConstantTableImpl>(),
    ) as *mut ID3DXConstantTableImpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXConstantTable_iface.lpVtbl = &raw const ID3DXConstantTable_Vtbl;
    (*object).ref_ = 1;

    (*object).ctab = malloc(size as usize) as *mut core::ffi::c_char;
    if (*object).ctab.is_null() {
        ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    (*object).size = size;
    memcpy(
        (*object).ctab as *mut core::ffi::c_void,
        data,
        (*object).size as usize,
    );

    (*object).flags = flags;
    (*object).desc.Creator = if (*ctab_header).Creator != 0 {
        (*object).ctab.offset((*ctab_header).Creator as isize)
    } else {
        core::ptr::null_mut()
    };
    (*object).desc.Version = (*ctab_header).Version;
    (*object).desc.Constants = (*ctab_header).Constants;

    (*object).constants = calloc(
        (*object).desc.Constants as usize,
        core::mem::size_of::<ctab_constant>(),
    ) as *mut ctab_constant;
    if (*object).constants.is_null() {
        ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
        hr = E_OUTOFMEMORY;
        // goto error
        free_constant_table(object);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    constant_info = (*object).ctab.offset((*ctab_header).ConstantInfo as isize)
        as *const D3DXSHADER_CONSTANTINFO;
    i = 0;
    while i < (*ctab_header).Constants {
        let ci = *constant_info.offset(i as isize);
        let mut offset: DWORD = ci.DefaultValue;

        hr = parse_ctab_constant_type(
            (*object).ctab,
            ci.TypeInfo,
            (*object).constants.offset(i as isize),
            (FALSE) as BOOL,
            ci.RegisterIndex,
            (ci.RegisterIndex as core::ffi::c_int + ci.RegisterCount as core::ffi::c_int) as WORD,
            if offset != 0 {
                &raw mut offset
            } else {
                core::ptr::null_mut()
            },
            ci.Name,
            ci.RegisterSet as UINT,
        );
        if hr != D3D_OK {
            // goto error
            free_constant_table(object);
            free(object as *mut core::ffi::c_void);
            return hr;
        }

        /*
         * Set the register count, it may differ for D3DXRS_INT4, because somehow
         * it makes the assumption that the register size is 1 instead of 4, so the
         * count is 4 times bigger. This holds true only for toplevel shader
         * constants. The count of elements and members is always based on a
         * register size of 4.
         */
        if (*(*object).constants.offset(i as isize)).desc.RegisterSet == D3DXRS_INT4 {
            (*(*object).constants.offset(i as isize)).desc.RegisterCount = ci.RegisterCount as UINT;
        }
        (*(*object).constants.offset(i as isize)).constantinfo_reserved = ci.Reserved;
        i = i.wrapping_add(1);
    }

    *constant_table = &raw mut (*object).ID3DXConstantTable_iface;

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderConstantTable(
    byte_code: *const DWORD,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    D3DXGetShaderConstantTableEx(byte_code, 0 as DWORD, constant_table)
}
unsafe extern "C" fn impl_from_ID3DXFragmentLinker(iface: *mut ID3DXFragmentLinker) -> *mut d3dx9_fragment_linker {
    (iface as usize).wrapping_sub(core::ptr::addr_of_mut!((*core::ptr::null_mut::<d3dx9_fragment_linker>()).ID3DXFragmentLinker_iface) as usize) as *mut d3dx9_fragment_linker
}

unsafe extern "system" fn d3dx9_fragment_linker_QueryInterface(iface: *mut ID3DXFragmentLinker, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
        || IsEqualGUID!(riid, &raw const IID_ID3DXFragmentLinker) != false
    {
        ((*(*iface).lpVtbl).AddRef).unwrap_unchecked()(iface);
        *out = iface as *mut core::ffi::c_void;
        return D3D_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_fragment_linker_AddRef(iface: *mut ID3DXFragmentLinker) -> ULONG {
    let linker: *mut d3dx9_fragment_linker = impl_from_ID3DXFragmentLinker(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*linker).ref_) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3dx9_fragment_linker_Release(iface: *mut ID3DXFragmentLinker) -> ULONG {
    let linker: *mut d3dx9_fragment_linker = impl_from_ID3DXFragmentLinker(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*linker).ref_)) as ULONG;

    if refcount == 0 {
        IDirect3DDevice9_Release((*linker).device);
        free(linker as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_fragment_linker_GetDevice(iface: *mut ID3DXFragmentLinker, device: *mut *mut IDirect3DDevice9) -> HRESULT {
    let linker: *mut d3dx9_fragment_linker = impl_from_ID3DXFragmentLinker(iface);

    if device.is_null() {
        WARN!(b"Invalid argument supplied.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    IDirect3DDevice9_AddRef((*linker).device);
    *device = (*linker).device;

    return S_OK;
}
unsafe extern "system" fn d3dx9_fragment_linker_GetNumberOfFragments(
    iface: *mut ID3DXFragmentLinker,
) -> UINT {
    FIXME!("iface %p: stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_GetFragmentHandleByIndex(
    iface: *mut ID3DXFragmentLinker,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, index %u: stub.\n", iface, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn d3dx9_fragment_linker_GetFragmentHandleByName(
    iface: *mut ID3DXFragmentLinker,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, name %s: stub.\n", iface, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn d3dx9_fragment_linker_GetFragmentDesc(
    iface: *mut ID3DXFragmentLinker,
    name: D3DXHANDLE,
    desc: *mut D3DXFRAGMENT_DESC,
) -> HRESULT {
    FIXME!("iface %p, name %p, desc %p: stub.\n", iface, name, desc);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_AddFragments(
    iface: *mut ID3DXFragmentLinker,
    fragments: *const DWORD,
) -> HRESULT {
    FIXME!("iface %p, fragments %p: stub.\n", iface, fragments);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_GetAllFragments(
    iface: *mut ID3DXFragmentLinker,
    buffer: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, buffer %p: stub.\n", iface, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_GetFragment(
    iface: *mut ID3DXFragmentLinker,
    name: D3DXHANDLE,
    buffer: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, name %p, buffer %p: stub.\n", iface, name, buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_LinkShader(
    iface: *mut ID3DXFragmentLinker,
    profile: *const i8,
    flags: DWORD,
    handles: *const D3DXHANDLE,
    fragment_count: UINT,
    buffer: *mut *mut ID3DXBuffer,
    errors: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, profile %s, flags %#lx, handles %p, fragment_count %u, buffer %p, errors %p: stub.\n", iface, debugstr_a(profile), flags, handles, fragment_count, buffer, errors);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_LinkVertexShader(
    iface: *mut ID3DXFragmentLinker,
    profile: *const i8,
    flags: DWORD,
    handles: *const D3DXHANDLE,
    fragment_count: UINT,
    shader: *mut *mut IDirect3DVertexShader9,
    errors: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, profile %s, flags %#lx, handles %p, fragment_count %u, shader %p, errors %p: stub.\n", iface, debugstr_a(profile), flags, handles, fragment_count, shader, errors);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_LinkPixelShader(
    iface: *mut ID3DXFragmentLinker,
    profile: *const i8,
    flags: DWORD,
    handles: *const D3DXHANDLE,
    fragment_count: UINT,
    shader: *mut *mut IDirect3DPixelShader9,
    errors: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, profile %s, flags %#lx, handles %p, fragment_count %u, shader %p, errors %p: stub.\n", iface, debugstr_a(profile), flags, handles, fragment_count, shader, errors);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_fragment_linker_ClearCache(
    iface: *mut ID3DXFragmentLinker,
) -> HRESULT {
    FIXME!("iface %p: stub.\n", iface);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateFragmentLinkerEx(
    device: *mut IDirect3DDevice9,
    size: UINT,
    flags: DWORD,
    linker: *mut *mut ID3DXFragmentLinker,
) -> HRESULT {
    let mut object: *mut d3dx9_fragment_linker = core::ptr::null_mut();

    object = calloc(1 as usize, core::mem::size_of::<d3dx9_fragment_linker>()) as *mut d3dx9_fragment_linker;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXFragmentLinker_iface.lpVtbl = &raw const d3dx9_fragment_linker_vtbl as *const ID3DXFragmentLinkerVtbl;
    (*object).ref_ = 1 as LONG;

    IDirect3DDevice9_AddRef(device);
    (*object).device = device;
    (*object).flags = flags;

    *linker = core::ptr::addr_of_mut!((*object).ID3DXFragmentLinker_iface) as *mut ID3DXFragmentLinker;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateFragmentLinker(
    device: *mut IDirect3DDevice9,
    size: UINT,
    linker: *mut *mut ID3DXFragmentLinker,
) -> HRESULT {
    return D3DXCreateFragmentLinkerEx(device, size, 0, linker);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderSamplers(
    byte_code: *const DWORD,
    samplers: *mut *const core::ffi::c_char,
    count: *mut UINT,
) -> HRESULT {
    let mut i: UINT = 0;
    let mut sampler_count: UINT = 0;
    let mut size: UINT;
    let mut data: *const core::ffi::c_char;
    let mut ctab_header: *const D3DXSHADER_CONSTANTTABLE;
    let mut constant_info: *const D3DXSHADER_CONSTANTINFO;

    if !count.is_null() {
        *count = 0;
    }

    size = 0;
    data = core::ptr::null();
    if D3DXFindShaderComment(
        byte_code,
        MAKEFOURCC(b'C', b'T', b'A', b'B'),
        &raw mut data as *mut *const core::ffi::c_void,
        &raw mut size,
    ) != D3D_OK
    {
        return D3D_OK;
    }

    if (size as usize) < core::mem::size_of::<D3DXSHADER_CONSTANTTABLE>() {
        return D3D_OK;
    }

    ctab_header = data as *const D3DXSHADER_CONSTANTTABLE;
    if (*ctab_header).Size as usize != core::mem::size_of::<D3DXSHADER_CONSTANTTABLE>() {
        return D3D_OK;
    }

    constant_info = data.add((*ctab_header).ConstantInfo as usize) as *const D3DXSHADER_CONSTANTINFO;
    i = 0;
    while i < (*ctab_header).Constants {
        let mut type_: *const D3DXSHADER_TYPEINFO;

        type_ = data.add((*constant_info.add(i as usize)).TypeInfo as usize) as *const D3DXSHADER_TYPEINFO;

        if (*type_).Type == D3DXPT_SAMPLER
            || (*type_).Type == D3DXPT_SAMPLER1D
            || (*type_).Type == D3DXPT_SAMPLER2D
            || (*type_).Type == D3DXPT_SAMPLER3D
            || (*type_).Type == D3DXPT_SAMPLERCUBE
        {
            if !samplers.is_null() {
                *samplers.add(sampler_count as usize) =
                    data.add((*constant_info.add(i as usize)).Name as usize);
            }

            sampler_count = sampler_count.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if !count.is_null() {
        *count = sampler_count;
    }

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXDisassembleShader(shader: *const DWORD, colorcode: BOOL, comments: *const core::ffi::c_char, buffer: *mut *mut ID3DXBuffer) -> HRESULT {
    D3DDisassemble(shader as *const core::ffi::c_void, D3DXGetShaderSize(shader) as SIZE_T, (if colorcode != 0 { D3D_DISASM_ENABLE_COLOR_CODE } else { 0 }) as UINT, comments, buffer as *mut *mut ID3DBlob)
}
unsafe extern "C" fn impl_from_ID3DXTextureShader(iface: *mut ID3DXTextureShader) -> *mut d3dx9_texture_shader {
    CONTAINING_RECORD!(iface, d3dx9_texture_shader, ID3DXTextureShader_iface)
}

unsafe extern "system" fn d3dx9_texture_shader_QueryInterface(iface: *mut ID3DXTextureShader, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) != false ||
        IsEqualGUID!(riid, &IID_ID3DXTextureShader) != false
    {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *out = iface as *mut core::ffi::c_void;
        return D3D_OK;
    }

    WARN!(b"Interface %s not found.\n\0".as_ptr() as *const core::ffi::c_char, debugstr_guid(riid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_texture_shader_AddRef(iface: *mut ID3DXTextureShader) -> ULONG {
    let texture_shader: *mut d3dx9_texture_shader = impl_from_ID3DXTextureShader(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*texture_shader).ref_) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn d3dx9_texture_shader_Release(iface: *mut ID3DXTextureShader) -> ULONG {
    let texture_shader: *mut d3dx9_texture_shader = impl_from_ID3DXTextureShader(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*texture_shader).ref_)) as ULONG;

    if refcount == 0 {
        if !(*texture_shader).byte_code.is_null() {
            ID3DXBuffer_Release((*texture_shader).byte_code);
        }
        d3dx_free_param_eval((*texture_shader).eval);
        d3dx_parameters_store_cleanup(core::ptr::addr_of_mut!((*texture_shader).parameters));
        free(texture_shader as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_texture_shader_GetFunction(iface: *mut ID3DXTextureShader, function: *mut *mut ID3DXBuffer) -> HRESULT {
    let texture_shader: *mut d3dx9_texture_shader = impl_from_ID3DXTextureShader(iface);
    *function = (*texture_shader).byte_code as *mut ID3DXBuffer;
    ID3DXBuffer_AddRef(*function);
    return S_OK;
}
unsafe extern "system" fn d3dx9_texture_shader_GetConstantBuffer(
    iface: *mut ID3DXTextureShader,
    constant_buffer: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, constant_buffer %p stub.\n", iface, constant_buffer);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_GetDesc(
    iface: *mut ID3DXTextureShader,
    desc: *mut D3DXCONSTANTTABLE_DESC,
) -> HRESULT {
    FIXME!("iface %p, desc %p stub.\n", iface, desc);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_GetConstantDesc(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    constant_desc: *mut D3DXCONSTANT_DESC,
    count: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, constant_desc %p, count %p stub.\n", iface, constant, constant_desc, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_GetConstant(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, constant %p, index %u stub.\n", iface, constant, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn d3dx9_texture_shader_GetConstantByName(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, constant %p, name %s stub.\n", iface, constant, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn d3dx9_texture_shader_GetConstantElement(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, constant %p, index %u stub.\n", iface, constant, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn d3dx9_texture_shader_SetDefaults(
    iface: *mut ID3DXTextureShader,
) -> HRESULT {
    FIXME!("iface %p stub.\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetValue(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    data: *const core::ffi::c_void,
    bytes: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, data %p, bytes %u stub.\n", iface, constant, data, bytes);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetBool(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    b: BOOL,
) -> HRESULT {
    FIXME!("iface %p, constant %p, b %u stub.\n", iface, constant, b);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetBoolArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    b: *const BOOL,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, b %p, count %u stub.\n", iface, constant, b, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetInt(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    n: INT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, n %d stub.\n", iface, constant, n);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetIntArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    n: *const INT,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, n %p, count %u stub.\n", iface, constant, n, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetFloat(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    f: FLOAT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, f %f stub.\n", iface, constant, f);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetFloatArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    f: *const FLOAT,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, f %p, count %u stub.\n", iface, constant, f, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetVector(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    vector: *const D3DXVECTOR4,
) -> HRESULT {
    FIXME!("iface %p, constant %p, vector %p stub.\n", iface, constant, vector);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetVectorArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    vector: *const D3DXVECTOR4,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, vector %p, count %u stub.\n", iface, constant, vector, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetMatrix(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, constant %p, matrix %p stub.\n", iface, constant, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetMatrixArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetMatrixPointerArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    matrix: *mut *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetMatrixTranspose(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, constant %p, matrix %p stub.\n", iface, constant, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetMatrixTransposeArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_texture_shader_SetMatrixTransposePointerArray(
    iface: *mut ID3DXTextureShader,
    constant: D3DXHANDLE,
    matrix: *mut *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
    E_NOTIMPL
}
unsafe extern "C" fn unsafe_impl_from_ID3DXTextureShader(iface: *mut ID3DXTextureShader) -> *mut d3dx9_texture_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }

    assert!((*iface).lpVtbl == &raw const d3dx9_texture_shader_vtbl);
    return impl_from_ID3DXTextureShader(iface);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureShader(function: *const DWORD, texture_shader: *mut *mut ID3DXTextureShader) -> HRESULT {
    let mut object: *mut d3dx9_texture_shader = core::ptr::null_mut();
    let mut size: UINT;
    let mut hr: HRESULT;

    if function.is_null() || texture_shader.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if *function != FOURCC_TX_1 {
        return D3DXERR_INVALIDDATA;
    }

    size = D3DXGetShaderSize(function);
    if size == 0 {
        return D3DXERR_INVALIDDATA;
    }

    object = calloc(1, core::mem::size_of::<d3dx9_texture_shader>()) as *mut d3dx9_texture_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXTextureShader_iface.lpVtbl = core::ptr::addr_of!(d3dx9_texture_shader_vtbl) as *const _;
    (*object).ref_ = 1;

    hr = D3DXCreateBuffer(size, core::ptr::addr_of_mut!((*object).byte_code));
    if hr < 0 {
        IUnknown_Release(core::ptr::addr_of_mut!((*object).ID3DXTextureShader_iface) as *mut _);
        return hr;
    }
    memcpy(
        ID3DXBuffer_GetBufferPointer((*object).byte_code) as *mut core::ffi::c_void,
        function as *const core::ffi::c_void,
        size as usize,
    );

    hr = d3dx_init_parameters_store(core::ptr::addr_of_mut!((*object).parameters), 0);
    if hr < 0 {
        IUnknown_Release(core::ptr::addr_of_mut!((*object).ID3DXTextureShader_iface) as *mut _);
        return hr;
    }

    hr = d3dx_create_param_eval(
        core::ptr::addr_of_mut!((*object).parameters),
        ID3DXBuffer_GetBufferPointer((*object).byte_code),
        size,
        D3DXPT_FLOAT,
        core::ptr::addr_of_mut!((*object).eval),
        core::ptr::addr_of_mut!((*object).version_counter),
        core::ptr::null_mut(),
        0,
    );
    if hr < 0 {
        IUnknown_Release(core::ptr::addr_of_mut!((*object).ID3DXTextureShader_iface) as *mut _);
        return hr;
    }

    *texture_shader = core::ptr::addr_of_mut!((*object).ID3DXTextureShader_iface) as *mut ID3DXTextureShader;

    D3D_OK
}
#[no_mangle]
pub unsafe extern "system" fn texture_shader_fill_2d(
    out: *mut D3DXVECTOR4,
    texcoord: *const D3DXVECTOR2,
    texelsize: *const D3DXVECTOR2,
    data: *mut core::ffi::c_void,
) {
    let shader: *mut d3dx9_texture_shader = data as *mut d3dx9_texture_shader;
    let mut param: d3dx_parameter = core::mem::zeroed();
    let mut inputs: *mut f32;

    inputs = (*(*shader).eval).pres.regs.tables[PRES_REGTAB_INPUT as usize] as *mut f32;

    *inputs = (*texcoord).x;
    inputs = inputs.add(1);
    *inputs = (*texcoord).y;
    inputs = inputs.add(1);
    *inputs = 0.0f32;
    inputs = inputs.add(1);
    *inputs = 0.0f32;
    inputs = inputs.add(1);

    *inputs = (*texelsize).x;
    inputs = inputs.add(1);
    *inputs = (*texelsize).y;
    inputs = inputs.add(1);
    *inputs = 0.0f32;
    inputs = inputs.add(1);
    *inputs = 0.0f32;
    inputs = inputs.add(1);

    param.type_ = D3DXPT_FLOAT;
    param.bytes = (4 as u32) * (core::mem::size_of::<f32>() as u32);
    d3dx_evaluate_parameter(
        (*shader).eval,
        core::ptr::addr_of_mut!(param),
        out as *mut core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "system" fn texture_shader_fill_3d(
    out: *mut D3DXVECTOR4,
    texcoord: *const D3DXVECTOR3,
    texelsize: *const D3DXVECTOR3,
    data: *mut core::ffi::c_void,
) {
    let shader: *mut d3dx9_texture_shader = data as *mut d3dx9_texture_shader;
    let mut param: d3dx_parameter = core::mem::zeroed();
    let mut inputs: *mut f32;

    inputs = (*(*shader).eval).pres.regs.tables[PRES_REGTAB_INPUT as usize] as *mut f32;

    *inputs = (*texcoord).x;
    inputs = inputs.add(1);
    *inputs = (*texcoord).y;
    inputs = inputs.add(1);
    *inputs = (*texcoord).z;
    inputs = inputs.add(1);
    *inputs = 0.0f32;
    inputs = inputs.add(1);

    *inputs = (*texelsize).x;
    inputs = inputs.add(1);
    *inputs = (*texelsize).y;
    inputs = inputs.add(1);
    *inputs = (*texelsize).z;
    inputs = inputs.add(1);
    *inputs = 0.0f32;
    inputs = inputs.add(1);

    param.type_ = D3DXPT_FLOAT as _;
    param.bytes = ((4 as usize).wrapping_mul(core::mem::size_of::<f32>())) as _;
    d3dx_evaluate_parameter(
        (*shader).eval,
        &raw mut param,
        out as *mut core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFillTextureTX(texture: *mut IDirect3DTexture9, texture_shader: *mut ID3DXTextureShader) -> HRESULT {
    let shader: *mut d3dx9_texture_shader = unsafe_impl_from_ID3DXTextureShader(texture_shader);

    return D3DXFillTexture(
        texture,
        Some(texture_shader_fill_2d),
        shader as *mut ::core::ffi::c_void,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFillCubeTextureTX(cube: *mut IDirect3DCubeTexture9, texture_shader: *mut ID3DXTextureShader) -> HRESULT {
    let shader: *mut d3dx9_texture_shader = unsafe_impl_from_ID3DXTextureShader(texture_shader);
    D3DXFillCubeTexture(
        cube,
        Some(texture_shader_fill_3d),
        shader as *mut core::ffi::c_void,
    )
}
unsafe extern "C" fn get_instr_length(mut byte_code: *const DWORD, major: ::core::ffi::c_uint, minor: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let opcode: DWORD = *byte_code & 0xffff as DWORD;
    let mut len: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if opcode == D3DSIO_COMMENT as DWORD {
        return ((*byte_code & D3DSI_COMMENTSIZE_MASK as DWORD) >> D3DSI_COMMENTSIZE_SHIFT as DWORD) as ::core::ffi::c_uint;
    }
    if major > 1 as ::core::ffi::c_uint {
        return ((*byte_code & D3DSI_INSTLENGTH_MASK as DWORD) >> D3DSI_INSTLENGTH_SHIFT as DWORD) as ::core::ffi::c_uint;
    }
    if opcode == D3DSIO_END as DWORD {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_ERR as ::core::ffi::c_int)
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_ERR;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/shader.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"get_instr_length\0" as *const u8 as *const ::core::ffi::c_char,
                2784 as ::core::ffi::c_int,
                b"Unexpected END token.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return 0 as ::core::ffi::c_uint;
    } else if opcode == D3DSIO_DEF as DWORD || opcode == D3DSIO_DEFI as DWORD {
        return 5 as ::core::ffi::c_uint;
    } else if opcode == D3DSIO_DEFB as DWORD {
        return 2 as ::core::ffi::c_uint;
    } else {
        byte_code = byte_code.offset(1);
        while *byte_code & 0x80000000 as DWORD != 0 {
            byte_code = byte_code.offset(1);
            len = len.wrapping_add(1);
        }
    }
    return len;
}
unsafe extern "C" fn get_shader_semantics(mut byte_code: *const DWORD, mut semantics: *mut D3DXSEMANTIC, mut count: *mut UINT, mut output: BOOL) -> HRESULT {
    static regtype_usage: [D3DDECLUSAGE; 10] = [
        D3DDECLUSAGE_COLOR,
        D3DDECLUSAGE_COLOR,
        0,
        D3DDECLUSAGE_TEXCOORD,
        0,
        D3DDECLUSAGE_COLOR,
        D3DDECLUSAGE_TEXCOORD,
        0,
        0,
        D3DDECLUSAGE_DEPTH,
    ];
    static rast_usage: [D3DDECLUSAGE; 3] = [
        D3DDECLUSAGE_POSITION,
        D3DDECLUSAGE_FOG,
        D3DDECLUSAGE_PSIZE,
    ];
    let mut reg_type: uint32_t = 0;
    let mut usage: uint32_t = 0;
    let mut index: uint32_t = 0;
    let mut version_token: uint32_t = 0;
    let mut major: ::core::ffi::c_uint = 0;
    let mut minor: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint = 0;
    let mut is_ps: BOOL = 0;
    let mut has_dcl: BOOL = 0;
    let mut depth: BOOL = 0 as BOOL;
    let mut colors: BYTE = 0 as BYTE;
    let mut rastout: BYTE = 0 as BYTE;
    let mut texcoords: WORD = 0 as WORD;

    if byte_code.is_null() {
        return D3DERR_INVALIDCALL;
    }

    version_token = *byte_code as uint32_t;
    if (version_token & 0xffff0000) != 0xfffe0000
        && (version_token & 0xffff0000) != 0xffff0000
    {
        return D3DXERR_INVALIDDATA;
    }

    major = ((version_token >> 8) & 0xff) as ::core::ffi::c_uint;
    minor = (version_token & 0xff) as ::core::ffi::c_uint;
    is_ps = ((version_token >> 16) == 0xffff) as ::core::ffi::c_int as BOOL;

    byte_code = byte_code.offset(1);

    has_dcl = ((is_ps == 0 && (output == 0 || major == 3))
        || (is_ps != 0 && output == 0 && major >= 2)) as ::core::ffi::c_int as BOOL;

    while *byte_code != D3DSIO_END {
        if has_dcl != 0 && (*byte_code & 0xffff) == D3DSIO_DCL {
            let usage_token: uint32_t = *byte_code.offset(1 as isize) as uint32_t;
            let reg: uint32_t = *byte_code.offset(2 as isize) as uint32_t;

            reg_type = ((reg & D3DSP_REGTYPE_MASK) >> D3DSP_REGTYPE_SHIFT)
                | ((reg & D3DSP_REGTYPE_MASK2) >> D3DSP_REGTYPE_SHIFT2);

            if is_ps != 0 && output == 0 && major == 2 {
                reg_type = ((reg & D3DSP_REGTYPE_MASK) >> D3DSP_REGTYPE_SHIFT)
                    | ((reg & D3DSP_REGTYPE_MASK2) >> D3DSP_REGTYPE_SHIFT2);
                index = reg & D3DSP_REGNUM_MASK;
                if (reg_type as usize) >= ARRAY_SIZE!(regtype_usage) as usize {
                    WARN!(b"Invalid register type %u.\n\0".as_ptr() as PCHAR, reg_type);
                    reg_type = 0;
                }
                usage = regtype_usage[reg_type as usize] as uint32_t;
                if !semantics.is_null() {
                    (*semantics.offset(i as isize)).Usage = usage as UINT;
                    (*semantics.offset(i as isize)).UsageIndex = index as UINT;
                }
                i = i.wrapping_add(1);
            } else if (output == 0 && reg_type == D3DSPR_INPUT)
                || (output != 0 && reg_type == D3DSPR_OUTPUT)
            {
                if !semantics.is_null() {
                    (*semantics.offset(i as isize)).Usage =
                        ((usage_token & D3DSP_DCL_USAGE_MASK) >> D3DSP_DCL_USAGE_SHIFT) as UINT;
                    (*semantics.offset(i as isize)).UsageIndex =
                        ((usage_token & D3DSP_DCL_USAGEINDEX_MASK) >> D3DSP_DCL_USAGEINDEX_SHIFT) as UINT;
                }
                i = i.wrapping_add(1);
            }
            byte_code = byte_code.offset(3 as isize);
        } else if has_dcl == 0 {
            let len: ::core::ffi::c_uint =
                get_instr_length(byte_code, major, minor).wrapping_add(1 as ::core::ffi::c_uint);

            match *byte_code & 0xffff {
                D3DSIO_COMMENT | D3DSIO_DEF | D3DSIO_DEFB | D3DSIO_DEFI => {
                    byte_code = byte_code.offset(len as isize);
                }
                _ => {
                    byte_code = byte_code.offset(1);
                    while (*byte_code & 0x80000000) != 0 {
                        reg_type = (((*byte_code & D3DSP_REGTYPE_MASK) >> D3DSP_REGTYPE_SHIFT)
                            | ((*byte_code & D3DSP_REGTYPE_MASK2) >> D3DSP_REGTYPE_SHIFT2))
                            as uint32_t;
                        index = (*byte_code & D3DSP_REGNUM_MASK) as uint32_t;

                        if (reg_type == D3DSPR_TEMP && is_ps != 0 && major == 1)
                            || (reg_type == D3DSPR_INPUT && is_ps != 0)
                            || (reg_type == D3DSPR_TEXTURE && is_ps != 0 && output == 0)
                            || reg_type == D3DSPR_RASTOUT
                            || reg_type == D3DSPR_ATTROUT
                            || reg_type == D3DSPR_OUTPUT
                            || reg_type == D3DSPR_DEPTHOUT
                        {
                            if reg_type == D3DSPR_RASTOUT {
                                rastout = ((rastout as ::core::ffi::c_uint)
                                    | ((1 as ::core::ffi::c_uint) << index)) as BYTE;
                            } else if reg_type == D3DSPR_DEPTHOUT {
                                depth = TRUE as BOOL;
                            } else if reg_type == D3DSPR_TEXTURE || reg_type == D3DSPR_OUTPUT {
                                texcoords = ((texcoords as ::core::ffi::c_uint)
                                    | ((1 as ::core::ffi::c_uint) << index)) as WORD;
                            } else {
                                colors = ((colors as ::core::ffi::c_uint)
                                    | ((1 as ::core::ffi::c_uint) << index)) as BYTE;
                            }
                        }
                        byte_code = byte_code.offset(1);
                    }
                }
            }
        } else {
            byte_code = byte_code.offset(
                (get_instr_length(byte_code, major, minor)
                    .wrapping_add(1 as ::core::ffi::c_uint)) as isize,
            );
        }
    }

    if has_dcl == 0 {
        i = 0 as ::core::ffi::c_uint;
        j = i;
        while texcoords != 0 {
            if (texcoords as ::core::ffi::c_uint & 1 as ::core::ffi::c_uint) != 0 {
                if !semantics.is_null() {
                    (*semantics.offset(i as isize)).Usage = D3DDECLUSAGE_TEXCOORD as UINT;
                    (*semantics.offset(i as isize)).UsageIndex = j as UINT;
                }
                i = i.wrapping_add(1);
            }
            texcoords = ((texcoords as ::core::ffi::c_uint) >> 1) as WORD;
            j = j.wrapping_add(1);
        }
        j = 0 as ::core::ffi::c_uint;
        while colors != 0 {
            if (colors as ::core::ffi::c_uint & 1 as ::core::ffi::c_uint) != 0 {
                if !semantics.is_null() {
                    (*semantics.offset(i as isize)).Usage = D3DDECLUSAGE_COLOR as UINT;
                    (*semantics.offset(i as isize)).UsageIndex = j as UINT;
                }
                i = i.wrapping_add(1);
            }
            colors = ((colors as ::core::ffi::c_uint) >> 1) as BYTE;
            j = j.wrapping_add(1);
        }
        j = 0 as ::core::ffi::c_uint;
        while rastout != 0 {
            if (rastout as ::core::ffi::c_uint & 1 as ::core::ffi::c_uint) != 0 {
                if (j as usize) >= ARRAY_SIZE!(rast_usage) as usize {
                    WARN!(b"Invalid RASTOUT register index.\n\0".as_ptr() as PCHAR);
                    usage = 0 as uint32_t;
                } else {
                    usage = rast_usage[j as usize] as uint32_t;
                }
                if !semantics.is_null() {
                    (*semantics.offset(i as isize)).Usage = usage as UINT;
                    (*semantics.offset(i as isize)).UsageIndex = 0 as UINT;
                }
                i = i.wrapping_add(1);
            }
            rastout = ((rastout as ::core::ffi::c_uint) >> 1) as BYTE;
            j = j.wrapping_add(1);
        }
        if depth != 0 {
            if !semantics.is_null() {
                (*semantics.offset(i as isize)).Usage = D3DDECLUSAGE_DEPTH as UINT;
                (*semantics.offset(i as isize)).UsageIndex = 0 as UINT;
            }
            i = i.wrapping_add(1);
        }
    }

    if !count.is_null() {
        *count = i as UINT;
    }

    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderInputSemantics(byte_code: *const DWORD, semantics: *mut D3DXSEMANTIC, count: *mut UINT) -> HRESULT {
    return get_shader_semantics(byte_code, semantics, count, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetShaderOutputSemantics(byte_code: *const DWORD, semantics: *mut D3DXSEMANTIC, count: *mut UINT) -> HRESULT {
    get_shader_semantics(byte_code, semantics, count, (TRUE) as BOOL)
}

// COM vtable tables — generated from shader.c by vtbl_gen.py
/// shader.c:334 `static const ID3DXIncludeVtbl d3dx_include_from_file_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx_include_from_file_vtbl: ID3DXIncludeVtbl = ID3DXIncludeVtbl {
    Open: Some(d3dx_include_from_file_open),
    Close: Some(d3dx_include_from_file_close),
};

/// shader.c:1817 `static const ID3DXConstantTableVtbl ID3DXConstantTable_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ID3DXConstantTable_Vtbl: ID3DXConstantTableVtbl = ID3DXConstantTableVtbl {
    QueryInterface: Some(ID3DXConstantTableImpl_QueryInterface),
    AddRef: Some(ID3DXConstantTableImpl_AddRef),
    Release: Some(ID3DXConstantTableImpl_Release),
    GetBufferPointer: Some(ID3DXConstantTableImpl_GetBufferPointer),
    GetBufferSize: Some(ID3DXConstantTableImpl_GetBufferSize),
    GetDesc: Some(ID3DXConstantTableImpl_GetDesc),
    GetConstantDesc: Some(ID3DXConstantTableImpl_GetConstantDesc),
    GetSamplerIndex: Some(ID3DXConstantTableImpl_GetSamplerIndex),
    GetConstant: Some(ID3DXConstantTableImpl_GetConstant),
    GetConstantByName: Some(ID3DXConstantTableImpl_GetConstantByName),
    GetConstantElement: Some(ID3DXConstantTableImpl_GetConstantElement),
    SetDefaults: Some(ID3DXConstantTableImpl_SetDefaults),
    SetValue: Some(ID3DXConstantTableImpl_SetValue),
    SetBool: Some(ID3DXConstantTableImpl_SetBool),
    SetBoolArray: Some(ID3DXConstantTableImpl_SetBoolArray),
    SetInt: Some(ID3DXConstantTableImpl_SetInt),
    SetIntArray: Some(ID3DXConstantTableImpl_SetIntArray),
    SetFloat: Some(ID3DXConstantTableImpl_SetFloat),
    SetFloatArray: Some(ID3DXConstantTableImpl_SetFloatArray),
    SetVector: Some(ID3DXConstantTableImpl_SetVector),
    SetVectorArray: Some(ID3DXConstantTableImpl_SetVectorArray),
    SetMatrix: Some(ID3DXConstantTableImpl_SetMatrix),
    SetMatrixArray: Some(ID3DXConstantTableImpl_SetMatrixArray),
    SetMatrixPointerArray: Some(ID3DXConstantTableImpl_SetMatrixPointerArray),
    SetMatrixTranspose: Some(ID3DXConstantTableImpl_SetMatrixTranspose),
    SetMatrixTransposeArray: Some(ID3DXConstantTableImpl_SetMatrixTransposeArray),
    SetMatrixTransposePointerArray: Some(ID3DXConstantTableImpl_SetMatrixTransposePointerArray),
};

/// shader.c:2281 `static const ID3DXFragmentLinkerVtbl d3dx9_fragment_linker_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_fragment_linker_vtbl: ID3DXFragmentLinkerVtbl = ID3DXFragmentLinkerVtbl {
    QueryInterface: Some(d3dx9_fragment_linker_QueryInterface),
    AddRef: Some(d3dx9_fragment_linker_AddRef),
    Release: Some(d3dx9_fragment_linker_Release),
    GetDevice: Some(d3dx9_fragment_linker_GetDevice),
    GetNumberOfFragments: Some(d3dx9_fragment_linker_GetNumberOfFragments),
    GetFragmentHandleByIndex: Some(d3dx9_fragment_linker_GetFragmentHandleByIndex),
    GetFragmentHandleByName: Some(d3dx9_fragment_linker_GetFragmentHandleByName),
    GetFragmentDesc: Some(d3dx9_fragment_linker_GetFragmentDesc),
    AddFragments: Some(d3dx9_fragment_linker_AddFragments),
    GetAllFragments: Some(d3dx9_fragment_linker_GetAllFragments),
    GetFragment: Some(d3dx9_fragment_linker_GetFragment),
    LinkShader: Some(d3dx9_fragment_linker_LinkShader),
    LinkVertexShader: Some(d3dx9_fragment_linker_LinkVertexShader),
    LinkPixelShader: Some(d3dx9_fragment_linker_LinkPixelShader),
    ClearCache: Some(d3dx9_fragment_linker_ClearCache),
};

/// shader.c:2615 `static const ID3DXTextureShaderVtbl d3dx9_texture_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_texture_shader_vtbl: ID3DXTextureShaderVtbl = ID3DXTextureShaderVtbl {
    QueryInterface: Some(d3dx9_texture_shader_QueryInterface),
    AddRef: Some(d3dx9_texture_shader_AddRef),
    Release: Some(d3dx9_texture_shader_Release),
    GetFunction: Some(d3dx9_texture_shader_GetFunction),
    GetConstantBuffer: Some(d3dx9_texture_shader_GetConstantBuffer),
    GetDesc: Some(d3dx9_texture_shader_GetDesc),
    GetConstantDesc: Some(d3dx9_texture_shader_GetConstantDesc),
    GetConstant: Some(d3dx9_texture_shader_GetConstant),
    GetConstantByName: Some(d3dx9_texture_shader_GetConstantByName),
    GetConstantElement: Some(d3dx9_texture_shader_GetConstantElement),
    SetDefaults: Some(d3dx9_texture_shader_SetDefaults),
    SetValue: Some(d3dx9_texture_shader_SetValue),
    SetBool: Some(d3dx9_texture_shader_SetBool),
    SetBoolArray: Some(d3dx9_texture_shader_SetBoolArray),
    SetInt: Some(d3dx9_texture_shader_SetInt),
    SetIntArray: Some(d3dx9_texture_shader_SetIntArray),
    SetFloat: Some(d3dx9_texture_shader_SetFloat),
    SetFloatArray: Some(d3dx9_texture_shader_SetFloatArray),
    SetVector: Some(d3dx9_texture_shader_SetVector),
    SetVectorArray: Some(d3dx9_texture_shader_SetVectorArray),
    SetMatrix: Some(d3dx9_texture_shader_SetMatrix),
    SetMatrixArray: Some(d3dx9_texture_shader_SetMatrixArray),
    SetMatrixPointerArray: Some(d3dx9_texture_shader_SetMatrixPointerArray),
    SetMatrixTranspose: Some(d3dx9_texture_shader_SetMatrixTranspose),
    SetMatrixTransposeArray: Some(d3dx9_texture_shader_SetMatrixTransposeArray),
    SetMatrixTransposePointerArray: Some(d3dx9_texture_shader_SetMatrixTransposePointerArray),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Luis Busquets
//  * Copyright 2009 Matteo Bruni
//  * Copyright 2011 Travis Athougies
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include <assert.h>
//
// #include "d3dx9_private.h"
// #include "d3dcommon.h"
// #include "d3dcompiler.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// static inline BOOL is_valid_bytecode(DWORD token)
// {
//     return (token & 0xfffe0000) == 0xfffe0000;
// }
//
// const char *  D3DXGetPixelShaderProfile(struct IDirect3DDevice9 *device)
// {
//     D3DCAPS9 caps;
//
//     TRACE("device %p\n", device);
//
//     if (!device) return NULL;
//
//     IDirect3DDevice9_GetDeviceCaps(device,&caps);
//
//     switch (caps.PixelShaderVersion)
//     {
//     case D3DPS_VERSION(1, 1):
//         return "ps_1_1";
//
//     case D3DPS_VERSION(1, 2):
//         return "ps_1_2";
//
//     case D3DPS_VERSION(1, 3):
//         return "ps_1_3";
//
//     case D3DPS_VERSION(1, 4):
//         return "ps_1_4";
//
//     case D3DPS_VERSION(2, 0):
//         if ((caps.PS20Caps.NumTemps>=22)                          &&
//             (caps.PS20Caps.Caps&D3DPS20CAPS_ARBITRARYSWIZZLE)     &&
//             (caps.PS20Caps.Caps&D3DPS20CAPS_GRADIENTINSTRUCTIONS) &&
//             (caps.PS20Caps.Caps&D3DPS20CAPS_PREDICATION)          &&
//             (caps.PS20Caps.Caps&D3DPS20CAPS_NODEPENDENTREADLIMIT) &&
//             (caps.PS20Caps.Caps&D3DPS20CAPS_NOTEXINSTRUCTIONLIMIT))
//         {
//             return "ps_2_a";
//         }
//         if ((caps.PS20Caps.NumTemps>=32)                          &&
//             (caps.PS20Caps.Caps&D3DPS20CAPS_NOTEXINSTRUCTIONLIMIT))
//         {
//             return "ps_2_b";
//         }
//         return "ps_2_0";
//
//     case D3DPS_VERSION(3, 0):
//         return "ps_3_0";
//     }
//
//     return NULL;
// }
//
// UINT WINAPI D3DXGetShaderSize(const DWORD *byte_code)
// {
//     const DWORD *ptr = byte_code;
//
//     TRACE("byte_code %p\n", byte_code);
//
//     if (!ptr) return 0;
//
//     /* Look for the END token, skipping the VERSION token */
//     while (*++ptr != D3DSIO_END)
//     {
//         /* Skip comments */
//         if ((*ptr & D3DSI_OPCODE_MASK) == D3DSIO_COMMENT)
//         {
//             ptr += ((*ptr & D3DSI_COMMENTSIZE_MASK) >> D3DSI_COMMENTSIZE_SHIFT);
//         }
//     }
//     ++ptr;
//
//     /* Return the shader size in bytes */
//     return (ptr - byte_code) * sizeof(*ptr);
// }
//
// DWORD WINAPI D3DXGetShaderVersion(const DWORD *byte_code)
// {
//     TRACE("byte_code %p\n", byte_code);
//
//     return byte_code ? *byte_code : 0;
// }
//
// const char *  D3DXGetVertexShaderProfile(struct IDirect3DDevice9 *device)
// {
//     D3DCAPS9 caps;
//
//     TRACE("device %p\n", device);
//
//     if (!device) return NULL;
//
//     IDirect3DDevice9_GetDeviceCaps(device,&caps);
//
//     switch (caps.VertexShaderVersion)
//     {
//     case D3DVS_VERSION(1, 1):
//         return "vs_1_1";
//     case D3DVS_VERSION(2, 0):
//         if ((caps.VS20Caps.NumTemps>=13) &&
//             (caps.VS20Caps.DynamicFlowControlDepth==24) &&
//             (caps.VS20Caps.Caps&D3DPS20CAPS_PREDICATION))
//         {
//             return "vs_2_a";
//         }
//         return "vs_2_0";
//     case D3DVS_VERSION(3, 0):
//         return "vs_3_0";
//     }
//
//     return NULL;
// }
//
// HRESULT WINAPI D3DXFindShaderComment(const DWORD *byte_code, DWORD fourcc, const void **data, UINT *size)
// {
//     const DWORD *ptr = byte_code;
//     DWORD version;
//
//     TRACE("byte_code %p, fourcc %#lx, data %p, size %p.\n", byte_code, fourcc, data, size);
//
//     if (data) *data = NULL;
//     if (size) *size = 0;
//
//     if (!byte_code) return D3DERR_INVALIDCALL;
//
//     version = *ptr >> 16;
//     if (version != 0x4658         /* FX */
//             && version != 0x5458  /* TX */
//             && version != 0x7ffe
//             && version != 0x7fff
//             && version != 0xfffe  /* VS */
//             && version != 0xffff) /* PS */
//     {
//         WARN("Invalid data supplied\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     while (*++ptr != D3DSIO_END)
//     {
//         /* Check if it is a comment */
//         if ((*ptr & D3DSI_OPCODE_MASK) == D3DSIO_COMMENT)
//         {
//             DWORD comment_size = (*ptr & D3DSI_COMMENTSIZE_MASK) >> D3DSI_COMMENTSIZE_SHIFT;
//
//             /* Check if this is the comment we are looking for */
//             if (*(ptr + 1) == fourcc)
//             {
//                 UINT ctab_size = (comment_size - 1) * sizeof(DWORD);
//                 const void *ctab_data = ptr + 2;
//                 if (size)
//                     *size = ctab_size;
//                 if (data)
//                     *data = ctab_data;
//                 TRACE("Returning comment data at %p with size %d\n", ctab_data, ctab_size);
//                 return D3D_OK;
//             }
//             ptr += comment_size;
//         }
//     }
//
//     return S_FALSE;
// }
//
// static BOOL WINAPI load_d3dassemble_once(INIT_ONCE *once, void *param, void **context)
// {
//     /* FIXME: This assumes that d3dcompiler.h and dlls/d3dcompiler_XX/Makefile.in stay
//      * in sync regarding which library creates the unnumbered d3dcompiler.lib implib.
//      * GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, D3DCompile) would
//      * be nice, but "D3DCompile" will point to the IAT stub, not d3dcompiler_xy.dll */
// #if D3DX_SDK_VERSION == 42
//     HMODULE mod = GetModuleHandleW(L"d3dcompiler_42");
// #elif D3DX_SDK_VERSION == 43
//     HMODULE mod = GetModuleHandleW(L"d3dcompiler_43");
// #else
//     HMODULE mod = GetModuleHandleW(D3DCOMPILER_DLL_W);
// #endif
//     void **assemble = param;
//
//     if (!mod)
//         ERR("%s not found - which d3dcompiler are we linked against?\n", D3DCOMPILER_DLL_A);
//
//     *assemble = (void *)GetProcAddress(mod, "D3DAssemble");
//     return TRUE;
// }
//
// HRESULT WINAPI D3DXAssembleShader(const char *data, UINT data_len, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     static HRESULT (WINAPI *pD3DAssemble)(const void *data, SIZE_T datasize, const char *filename,
//             const D3D_SHADER_MACRO * defines, ID3DInclude * include, UINT flags,
//             ID3DBlob * *shader, ID3DBlob * *error_messages);
//     static INIT_ONCE init_once = INIT_ONCE_STATIC_INIT;
//     HRESULT hr;
//
//     TRACE("data %p, data_len %u, defines %p, include %p, flags %#lx, shader %p, error_messages %p.\n",
//           data, data_len, defines, include, flags, shader, error_messages);
//
//     InitOnceExecuteOnce(&init_once, load_d3dassemble_once, &pD3DAssemble, NULL);
//
//     /* Forward to d3dcompiler: the parameter types aren't really different,
//        the actual data types are equivalent */
//     hr = pD3DAssemble(data, data_len, NULL, (D3D_SHADER_MACRO *)defines,
//             (ID3DInclude *)include, flags, (ID3DBlob **)shader,
//             (ID3DBlob **)error_messages);
//
//     if(hr == E_FAIL) hr = D3DXERR_INVALIDDATA;
//     return hr;
// }
//
// static const void *main_file_data;
//
// static CRITICAL_SECTION_DEBUG from_file_mutex_debug =
// {
//     0, 0, &from_file_mutex,
//     {
//         &from_file_mutex_debug.ProcessLocksList,
//         &from_file_mutex_debug.ProcessLocksList
//     },
//     0, 0, {(DWORD_PTR)(__FILE__ ": from_file_mutex")}
// };
// CRITICAL_SECTION from_file_mutex = {&from_file_mutex_debug, -1, 0, 0, 0, 0};
//
// /* D3DXInclude private implementation, used to implement
//  * D3DXAssembleShaderFromFile() from D3DXAssembleShader(). */
// /* To be able to correctly resolve include search paths we have to store the
//  * pathname of each include file. We store the pathname pointer right before
//  * the file data. */
// static HRESULT WINAPI d3dx_include_from_file_open(ID3DXInclude *iface, D3DXINCLUDE_TYPE include_type,
//         const char *filename, const void *parent_data, const void **data, UINT *bytes)
// {
//     const char *p, *parent_name = "";
//     char *pathname = NULL, *ptr;
//     char **buffer = NULL;
//     HANDLE file;
//     UINT size;
//
//     if (parent_data)
//     {
//         parent_name = *((const char **)parent_data - 1);
//     }
//     else
//     {
//         if (main_file_data)
//             parent_name = *((const char **)main_file_data - 1);
//     }
//
//     TRACE("Looking up include file %s, parent %s.\n", debugstr_a(filename), debugstr_a(parent_name));
//
//     if ((p = strrchr(parent_name, '\\')))
//         ++p;
//     else
//         p = parent_name;
//     pathname = malloc((p - parent_name) + strlen(filename) + 1);
//     if(!pathname)
//         return HRESULT_FROM_WIN32(GetLastError());
//
//     memcpy(pathname, parent_name, p - parent_name);
//     strcpy(pathname + (p - parent_name), filename);
//     ptr = pathname + (p - parent_name);
//     while (*ptr)
//     {
//         if (*ptr == '/')
//             *ptr = '\\';
//         ++ptr;
//     }
//
//     file = CreateFileA(pathname, GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, 0, 0);
//     if(file == INVALID_HANDLE_VALUE)
//         goto error;
//
//     TRACE("Include file found at pathname = %s\n", debugstr_a(pathname));
//
//     size = GetFileSize(file, NULL);
//     if(size == INVALID_FILE_SIZE)
//         goto error;
//
//     buffer = malloc(size + sizeof(char *));
//     if(!buffer)
//         goto error;
//     *buffer = pathname;
//     if (!ReadFile(file, buffer + 1, size, (DWORD *)bytes, NULL))
//         goto error;
//
//     *data = buffer + 1;
//     if (!main_file_data)
//         main_file_data = *data;
//
//     CloseHandle(file);
//     return S_OK;
//
// error:
//     CloseHandle(file);
//     free(pathname);
//     free(buffer);
//     return HRESULT_FROM_WIN32(GetLastError());
// }
//
// static HRESULT WINAPI d3dx_include_from_file_close(ID3DXInclude *iface, const void *data)
// {
//     free(*((char **)data - 1));
//     free((char **)data - 1);
//     if (main_file_data == data)
//         main_file_data = NULL;
//     return S_OK;
// }
//
// const struct ID3DXIncludeVtbl d3dx_include_from_file_vtbl =
// {
//     d3dx_include_from_file_open,
//     d3dx_include_from_file_close
// };
//
// HRESULT WINAPI D3DXAssembleShaderFromFileA(const char *filename, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     WCHAR *filename_w;
//     DWORD len;
//     HRESULT ret;
//
//     TRACE("filename %s, defines %p, include %p, flags %#lx, shader %p, error_messages %p.\n",
//             debugstr_a(filename), defines, include, flags, shader, error_messages);
//
//     if (!filename) return D3DXERR_INVALIDDATA;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filename_w = malloc(len * sizeof(WCHAR));
//     if (!filename_w) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filename_w, len);
//
//     ret = D3DXAssembleShaderFromFileW(filename_w, defines, include, flags, shader, error_messages);
//
//     free(filename_w);
//     return ret;
// }
//
// HRESULT WINAPI D3DXAssembleShaderFromFileW(const WCHAR *filename, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     struct d3dx_include_from_file include_from_file;
//     const void *buffer;
//     unsigned int len;
//     char *filename_a;
//     HRESULT hr;
//
//     TRACE("filename %s, defines %p, include %p, flags %#lx, shader %p, error_messages %p.\n",
//             debugstr_w(filename), defines, include, flags, shader, error_messages);
//
//     if(!include)
//     {
//         include_from_file.ID3DXInclude_iface.lpVtbl = &d3dx_include_from_file_vtbl;
//         include = &include_from_file.ID3DXInclude_iface;
//     }
//
//     len = WideCharToMultiByte(CP_ACP, 0, filename, -1, NULL, 0, NULL, NULL);
//     filename_a = malloc(len * sizeof(char));
//     if (!filename_a)
//         return E_OUTOFMEMORY;
//     WideCharToMultiByte(CP_ACP, 0, filename, -1, filename_a, len, NULL, NULL);
//
//     EnterCriticalSection(&from_file_mutex);
//     hr = ID3DXInclude_Open(include, D3DXINC_LOCAL, filename_a, NULL, &buffer, &len);
//     if (FAILED(hr))
//     {
//         LeaveCriticalSection(&from_file_mutex);
//         free(filename_a);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     hr = D3DXAssembleShader(buffer, len, defines, include, flags, shader, error_messages);
//
//     ID3DXInclude_Close(include, buffer);
//     LeaveCriticalSection(&from_file_mutex);
//     free(filename_a);
//     return hr;
// }
//
// HRESULT WINAPI D3DXAssembleShaderFromResourceA(HMODULE module, const char *resource, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     void *buffer;
//     HRSRC res;
//     DWORD len;
//
//     TRACE("module %p, resource %s, defines %p, include %p, flags %#lx, shader %p, error_messages %p.\n",
//             module, debugstr_a(resource), defines, include, flags, shader, error_messages);
//
//     if (!(res = FindResourceA(module, resource, (const char *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//     if (FAILED(load_resource_into_memory(module, res, &buffer, &len)))
//         return D3DXERR_INVALIDDATA;
//     return D3DXAssembleShader(buffer, len, defines, include, flags,
//                               shader, error_messages);
// }
//
// HRESULT WINAPI D3DXAssembleShaderFromResourceW(HMODULE module, const WCHAR *resource, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     void *buffer;
//     HRSRC res;
//     DWORD len;
//
//     TRACE("module %p, resource %s, defines %p, include %p, flags %#lx, shader %p, error_messages %p.\n",
//             module, debugstr_w(resource), defines, include, flags, shader, error_messages);
//
//     if (!(res = FindResourceW(module, resource, (const WCHAR *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//     if (FAILED(load_resource_into_memory(module, res, &buffer, &len)))
//         return D3DXERR_INVALIDDATA;
//     return D3DXAssembleShader(buffer, len, defines, include, flags,
//                               shader, error_messages);
// }
//
// HRESULT WINAPI vkd3d_D3DCompile2VKD3D(const void *data, SIZE_T data_size, const char *filename,
//         const D3D_SHADER_MACRO *defines, ID3DInclude *include, const char *entrypoint,
//         const char *target, UINT flags, UINT effect_flags, UINT secondary_flags,
//         const void *secondary_data, SIZE_T secondary_data_size, ID3DBlob **shader,
//         ID3DBlob **error_messages, unsigned int compiler_version);
//
// HRESULT WINAPI D3DXCompileShader(const char *data, UINT length, const D3DXMACRO *defines,
//         ID3DXInclude *include, const char *function, const char *profile, DWORD flags,
//         ID3DXBuffer **shader, ID3DXBuffer **error_msgs, ID3DXConstantTable **constant_table)
// {
//     HRESULT hr;
//
//     TRACE("data %s, length %u, defines %p, include %p, function %s, profile %s, "
//             "flags %#lx, shader %p, error_msgs %p, constant_table %p.\n",
//             debugstr_a(data), length, defines, include, debugstr_a(function), debugstr_a(profile),
//             flags, shader, error_msgs, constant_table);
//
//     if (D3DX_SDK_VERSION <= 36)
//         flags |= D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY;
//
// #if D3DX_SDK_VERSION < 42
//     if (shader)
//         *shader = NULL;
//
//     hr = vkd3d_D3DCompile2VKD3D(data, length, NULL, (D3D_SHADER_MACRO *)defines, (ID3DInclude *)include,
//             function, profile, flags, 0, 0, NULL, 0, (ID3DBlob **)shader, (ID3DBlob **)error_msgs, D3DX_SDK_VERSION);
// #else
//     hr = D3DCompile(data, length, NULL, (D3D_SHADER_MACRO *)defines, (ID3DInclude *)include,
//                     function, profile, flags, 0, (ID3DBlob **)shader, (ID3DBlob **)error_msgs);
// #endif
//
//     if (SUCCEEDED(hr) && constant_table)
//     {
//         hr = D3DXGetShaderConstantTable(ID3DXBuffer_GetBufferPointer(*shader), constant_table);
//         if (FAILED(hr))
//         {
//             ID3DXBuffer_Release(*shader);
//             *shader = NULL;
//         }
//     }
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXCompileShaderFromFileA(const char *filename, const D3DXMACRO *defines,
//         ID3DXInclude *include, const char *entrypoint, const char *profile, DWORD flags,
//         ID3DXBuffer **shader, ID3DXBuffer **error_messages, ID3DXConstantTable **constant_table)
// {
//     WCHAR *filename_w;
//     DWORD len;
//     HRESULT ret;
//
//     TRACE("filename %s, defines %p, include %p, entrypoint %s, profile %s, "
//             "flags %#lx, shader %p, error_messages %p, constant_table %p.\n",
//             debugstr_a(filename), defines, include, debugstr_a(entrypoint),
//             debugstr_a(profile), flags, shader, error_messages, constant_table);
//
//     if (!filename) return D3DXERR_INVALIDDATA;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filename_w = malloc(len * sizeof(WCHAR));
//     if (!filename_w) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filename_w, len);
//
//     ret = D3DXCompileShaderFromFileW(filename_w, defines, include,
//                                      entrypoint, profile, flags,
//                                      shader, error_messages, constant_table);
//
//     free(filename_w);
//     return ret;
// }
//
// HRESULT WINAPI D3DXCompileShaderFromFileW(const WCHAR *filename, const D3DXMACRO *defines,
//         ID3DXInclude *include, const char *entrypoint, const char *profile, DWORD flags,
//         ID3DXBuffer **shader, ID3DXBuffer **error_messages, ID3DXConstantTable **constant_table)
// {
//     struct d3dx_include_from_file include_from_file;
//     unsigned int filename_len;
//     const void *buffer;
//     char *filename_a;
//     HRESULT hr;
//     UINT len;
//
//     TRACE("filename %s, defines %p, include %p, entrypoint %s, profile %s, "
//             "flags %#lx, shader %p, error_messages %p, constant_table %p.\n",
//             debugstr_w(filename), defines, include, debugstr_a(entrypoint), debugstr_a(profile),
//             flags, shader, error_messages, constant_table);
//
//     if (!include)
//     {
//         include_from_file.ID3DXInclude_iface.lpVtbl = &d3dx_include_from_file_vtbl;
//         include = &include_from_file.ID3DXInclude_iface;
//     }
//
//     filename_len = WideCharToMultiByte(CP_ACP, 0, filename, -1, NULL, 0, NULL, NULL);
//     filename_a = malloc(filename_len * sizeof(char));
//     if (!filename_a)
//         return E_OUTOFMEMORY;
//     WideCharToMultiByte(CP_ACP, 0, filename, -1, filename_a, filename_len, NULL, NULL);
//
//     EnterCriticalSection(&from_file_mutex);
//     hr = ID3DXInclude_Open(include, D3DXINC_LOCAL, filename_a, NULL, &buffer, &len);
//     if (FAILED(hr))
//     {
//         LeaveCriticalSection(&from_file_mutex);
//         free(filename_a);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     hr = D3DXCompileShader(buffer, len, defines, include, entrypoint,
//             profile, flags, shader, error_messages, constant_table);
//
//     ID3DXInclude_Close(include, buffer);
//     LeaveCriticalSection(&from_file_mutex);
//     free(filename_a);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCompileShaderFromResourceA(HMODULE module, const char *resource, const D3DXMACRO *defines,
//         ID3DXInclude *include, const char *entrypoint, const char *profile, DWORD flags,
//         ID3DXBuffer **shader, ID3DXBuffer **error_messages, ID3DXConstantTable **constant_table)
// {
//     void *buffer;
//     HRSRC res;
//     DWORD len;
//
//     TRACE("module %p, resource %s, defines %p, include %p, entrypoint %s, profile %s, "
//             "flags %#lx, shader %p, error_messages %p, constant_table %p.\n",
//             module, debugstr_a(resource), defines, include, debugstr_a(entrypoint), debugstr_a(profile),
//             flags, shader, error_messages, constant_table);
//
//     if (!(res = FindResourceA(module, resource, (const char *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//     if (FAILED(load_resource_into_memory(module, res, &buffer, &len)))
//         return D3DXERR_INVALIDDATA;
//     return D3DXCompileShader(buffer, len, defines, include, entrypoint, profile,
//                              flags, shader, error_messages, constant_table);
// }
//
// HRESULT WINAPI D3DXCompileShaderFromResourceW(HMODULE module, const WCHAR *resource, const D3DXMACRO *defines,
//         ID3DXInclude *include, const char *entrypoint, const char *profile, DWORD flags,
//         ID3DXBuffer **shader, ID3DXBuffer **error_messages, ID3DXConstantTable **constant_table)
// {
//     void *buffer;
//     HRSRC res;
//     DWORD len;
//
//     TRACE("module %p, resource %s, defines %p, include %p, entrypoint %s, profile %s, "
//             "flags %#lx, shader %p, error_messages %p, constant_table %p.\n",
//             module, debugstr_w(resource), defines, include, debugstr_a(entrypoint), debugstr_a(profile),
//             flags, shader, error_messages, constant_table);
//
//     if (!(res = FindResourceW(module, resource, (const WCHAR *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//     if (FAILED(load_resource_into_memory(module, res, &buffer, &len)))
//         return D3DXERR_INVALIDDATA;
//     return D3DXCompileShader(buffer, len, defines, include, entrypoint, profile,
//                              flags, shader, error_messages, constant_table);
// }
//
// HRESULT WINAPI D3DXPreprocessShader(const char *data, UINT data_len, const D3DXMACRO *defines,
//         ID3DXInclude *include, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     TRACE("data %s, data_len %u, defines %p, include %p, shader %p, error_messages %p.\n",
//             debugstr_a(data), data_len, defines, include, shader, error_messages);
//
//     return D3DPreprocess(data, data_len, NULL,
//                          (const D3D_SHADER_MACRO *)defines, (ID3DInclude *)include,
//                          (ID3DBlob **)shader, (ID3DBlob **)error_messages);
// }
//
// HRESULT WINAPI D3DXPreprocessShaderFromFileA(const char *filename, const D3DXMACRO *defines,
//         ID3DXInclude *include, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     WCHAR *filename_w = NULL;
//     DWORD len;
//     HRESULT ret;
//
//     TRACE("filename %s, defines %p, include %p, shader %p, error_messages %p.\n",
//             debugstr_a(filename), defines, include, shader, error_messages);
//
//     if (!filename) return D3DXERR_INVALIDDATA;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filename_w = malloc(len * sizeof(WCHAR));
//     if (!filename_w) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filename_w, len);
//
//     ret = D3DXPreprocessShaderFromFileW(filename_w, defines, include, shader, error_messages);
//
//     free(filename_w);
//     return ret;
// }
//
// HRESULT WINAPI D3DXPreprocessShaderFromFileW(const WCHAR *filename, const D3DXMACRO *defines,
//         ID3DXInclude *include, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     struct d3dx_include_from_file include_from_file;
//     const void *buffer;
//     char *filename_a;
//     HRESULT hr;
//     UINT len;
//
//     TRACE("filename %s, defines %p, include %p, shader %p, error_messages %p.\n",
//             debugstr_w(filename), defines, include, shader, error_messages);
//
//     if (!include)
//     {
//         include_from_file.ID3DXInclude_iface.lpVtbl = &d3dx_include_from_file_vtbl;
//         include = &include_from_file.ID3DXInclude_iface;
//     }
//
//     len = WideCharToMultiByte(CP_ACP, 0, filename, -1, NULL, 0, NULL, NULL);
//     filename_a = malloc(len * sizeof(char));
//     if (!filename_a)
//         return E_OUTOFMEMORY;
//     WideCharToMultiByte(CP_ACP, 0, filename, -1, filename_a, len, NULL, NULL);
//
//     EnterCriticalSection(&from_file_mutex);
//     hr = ID3DXInclude_Open(include, D3DXINC_LOCAL, filename_a, NULL, &buffer, &len);
//     if (FAILED(hr))
//     {
//         LeaveCriticalSection(&from_file_mutex);
//         free(filename_a);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     hr = D3DPreprocess(buffer, len, NULL,
//                        (const D3D_SHADER_MACRO *)defines,
//                        (ID3DInclude *) include,
//                        (ID3DBlob **)shader, (ID3DBlob **)error_messages);
//
//     ID3DXInclude_Close(include, buffer);
//     LeaveCriticalSection(&from_file_mutex);
//     free(filename_a);
//     return hr;
// }
//
// HRESULT WINAPI D3DXPreprocessShaderFromResourceA(HMODULE module, const char *resource, const D3DXMACRO *defines,
//         ID3DXInclude *include, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     void *buffer;
//     HRSRC res;
//     DWORD len;
//
//     TRACE("module %p, resource %s, defines %p, include %p, shader %p, error_messages %p.\n",
//             module, debugstr_a(resource), defines, include, shader, error_messages);
//
//     if (!(res = FindResourceA(module, resource, (const char *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//     if (FAILED(load_resource_into_memory(module, res, &buffer, &len)))
//         return D3DXERR_INVALIDDATA;
//     return D3DXPreprocessShader(buffer, len, defines, include,
//                                 shader, error_messages);
// }
//
// HRESULT WINAPI D3DXPreprocessShaderFromResourceW(HMODULE module, const WCHAR *resource, const D3DXMACRO *defines,
//         ID3DXInclude *include, ID3DXBuffer **shader, ID3DXBuffer **error_messages)
// {
//     void *buffer;
//     HRSRC res;
//     DWORD len;
//
//     TRACE("module %p, resource %s, defines %p, include %p, shader %p, error_messages %p.\n",
//             module, debugstr_w(resource), defines, include, shader, error_messages);
//
//     if (!(res = FindResourceW(module, resource, (const WCHAR *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//     if (FAILED(load_resource_into_memory(module, res, &buffer, &len)))
//         return D3DXERR_INVALIDDATA;
//     return D3DXPreprocessShader(buffer, len, defines, include,
//                                 shader, error_messages);
//
// }
//
// struct ID3DXConstantTableImpl
// {
//     ID3DXConstantTable ID3DXConstantTable_iface;
//     LONG ref;
//     char *ctab;
//     DWORD size;
//     DWORD flags;
//     D3DXCONSTANTTABLE_DESC desc;
//     struct ctab_constant *constants;
// };
//
// static void free_constant(struct ctab_constant *constant)
// {
//     if (constant->constants)
//     {
//         UINT i, count = constant->desc.Elements > 1 ? constant->desc.Elements : constant->desc.StructMembers;
//
//         for (i = 0; i < count; ++i)
//         {
//             free_constant(&constant->constants[i]);
//         }
//         free(constant->constants);
//     }
// }
//
// static void free_constant_table(struct ID3DXConstantTableImpl *table)
// {
//     if (table->constants)
//     {
//         UINT i;
//
//         for (i = 0; i < table->desc.Constants; ++i)
//         {
//             free_constant(&table->constants[i]);
//         }
//         free(table->constants);
//     }
//     free(table->ctab);
// }
//
// static inline struct ID3DXConstantTableImpl *impl_from_ID3DXConstantTable(ID3DXConstantTable *iface)
// {
//     return CONTAINING_RECORD(iface, struct ID3DXConstantTableImpl, ID3DXConstantTable_iface);
// }
//
// static inline BOOL is_vertex_shader(DWORD version)
// {
//     return (version & 0xffff0000) == 0xfffe0000;
// }
//
// static inline D3DXHANDLE handle_from_constant(struct ctab_constant *constant)
// {
//     return (D3DXHANDLE)constant;
// }
//
// static struct ctab_constant *get_constant_by_name(struct ID3DXConstantTableImpl *table,
//         struct ctab_constant *constant, const char *name);
//
// static struct ctab_constant *get_constant_element_by_name(struct ctab_constant *constant, const char *name)
// {
//     const char *part;
//     UINT element;
//
//     TRACE("constant %p, name %s\n", constant, debugstr_a(name));
//
//     if (!name || !*name) return NULL;
//
//     element = atoi(name);
//     part = strchr(name, ']') + 1;
//
//     if (constant->desc.Elements > element)
//     {
//         struct ctab_constant *c = constant->constants ? &constant->constants[element] : constant;
//
//         switch (*part++)
//         {
//             case '.':
//                 return get_constant_by_name(NULL, c, part);
//
//             case '[':
//                 return get_constant_element_by_name(c, part);
//
//             case '\0':
//                 TRACE("Returning parameter %p\n", c);
//                 return c;
//
//             default:
//                 FIXME("Unhandled case \"%c\"\n", *--part);
//                 break;
//         }
//     }
//
//     TRACE("Constant not found\n");
//     return NULL;
// }
//
// static struct ctab_constant *get_constant_by_name(struct ID3DXConstantTableImpl *table,
//         struct ctab_constant *constant, const char *name)
// {
//     UINT i, count, length;
//     struct ctab_constant *handles;
//     const char *part;
//
//     TRACE("table %p, constant %p, name %s\n", table, constant, debugstr_a(name));
//
//     if (!name || !*name) return NULL;
//
//     if (!constant)
//     {
//         count = table->desc.Constants;
//         handles = table->constants;
//     }
//     else
//     {
//         count = constant->desc.StructMembers;
//         handles = constant->constants;
//     }
//
//     length = strcspn(name, "[.");
//     part = name + length;
//
//     for (i = 0; i < count; i++)
//     {
//         if (strlen(handles[i].desc.Name) == length && !strncmp(handles[i].desc.Name, name, length))
//         {
//             switch (*part++)
//             {
//                 case '.':
//                     return get_constant_by_name(NULL, &handles[i], part);
//
//                 case '[':
//                     return get_constant_element_by_name(&handles[i], part);
//
//                 default:
//                     TRACE("Returning parameter %p\n", &handles[i]);
//                     return &handles[i];
//             }
//         }
//     }
//
//     TRACE("Constant not found\n");
//     return NULL;
// }
//
// static struct ctab_constant *is_valid_sub_constant(struct ctab_constant *parent, D3DXHANDLE handle)
// {
//     struct ctab_constant *c;
//     UINT i, count;
//
//     /* all variable have at least elements = 1, but not always elements */
//     if (!parent->constants) return NULL;
//
//     count = parent->desc.Elements > 1 ? parent->desc.Elements : parent->desc.StructMembers;
//     for (i = 0; i < count; ++i)
//     {
//         if (handle_from_constant(&parent->constants[i]) == handle)
//             return &parent->constants[i];
//
//         c = is_valid_sub_constant(&parent->constants[i], handle);
//         if (c) return c;
//     }
//
//     return NULL;
// }
//
// static inline struct ctab_constant *get_valid_constant(struct ID3DXConstantTableImpl *table, D3DXHANDLE handle)
// {
//     struct ctab_constant *c;
//     UINT i;
//
//     if (!handle) return NULL;
//
//     for (i = 0; i < table->desc.Constants; ++i)
//     {
//         if (handle_from_constant(&table->constants[i]) == handle)
//             return &table->constants[i];
//
//         c = is_valid_sub_constant(&table->constants[i], handle);
//         if (c) return c;
//     }
//
//     if (table->flags & D3DXCONSTTABLE_LARGEADDRESSAWARE)
//         return NULL;
//
//     return get_constant_by_name(table, NULL, handle);
// }
//
// /*** IUnknown methods ***/
// static HRESULT WINAPI ID3DXConstantTableImpl_QueryInterface(ID3DXConstantTable *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) ||
//         IsEqualGUID(riid, &IID_ID3DXBuffer) ||
//         IsEqualGUID(riid, &IID_ID3DXConstantTable))
//     {
//         ID3DXConstantTable_AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("Interface %s not found.\n", debugstr_guid(riid));
//
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI ID3DXConstantTableImpl_AddRef(ID3DXConstantTable *iface)
// {
//     struct ID3DXConstantTableImpl *table = impl_from_ID3DXConstantTable(iface);
//     ULONG refcount = InterlockedIncrement(&table->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", table, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI ID3DXConstantTableImpl_Release(ID3DXConstantTable *iface)
// {
//     struct ID3DXConstantTableImpl *table = impl_from_ID3DXConstantTable(iface);
//     ULONG refcount = InterlockedDecrement(&table->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", table, refcount);
//
//     if (!refcount)
//     {
//         free_constant_table(table);
//         free(table);
//     }
//
//     return refcount;
// }
//
// /*** ID3DXBuffer methods ***/
// static void *  ID3DXConstantTableImpl_GetBufferPointer(ID3DXConstantTable *iface)
// {
//     struct ID3DXConstantTableImpl *table = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return table->ctab;
// }
//
// static DWORD WINAPI ID3DXConstantTableImpl_GetBufferSize(ID3DXConstantTable *iface)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("(%p)->()\n", This);
//
//     return This->size;
// }
//
// /*** ID3DXConstantTable methods ***/
// static HRESULT WINAPI ID3DXConstantTableImpl_GetDesc(ID3DXConstantTable *iface, D3DXCONSTANTTABLE_DESC *desc)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("(%p)->(%p)\n", This, desc);
//
//     if (!desc)
//         return D3DERR_INVALIDCALL;
//
//     *desc = This->desc;
//
//     return D3D_OK;
// }
//
// const struct ctab_constant *d3dx_shader_get_ctab_constant(ID3DXConstantTable *iface, D3DXHANDLE constant)
// {
//     struct ID3DXConstantTableImpl *ctab = impl_from_ID3DXConstantTable(iface);
//
//     return get_valid_constant(ctab, constant);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_GetConstantDesc(ID3DXConstantTable *iface, D3DXHANDLE constant,
//                                                              D3DXCONSTANT_DESC *desc, UINT *count)
// {
//     struct ID3DXConstantTableImpl *ctab = impl_from_ID3DXConstantTable(iface);
//     struct ctab_constant *c = get_valid_constant(ctab, constant);
//
//     TRACE("(%p)->(%p, %p, %p)\n", ctab, constant, desc, count);
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (desc) *desc = c->desc;
//     if (count) *count = 1;
//
//     return D3D_OK;
// }
//
// static UINT WINAPI ID3DXConstantTableImpl_GetSamplerIndex(ID3DXConstantTable *iface, D3DXHANDLE constant)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//     struct ctab_constant *c = get_valid_constant(This, constant);
//
//     TRACE("(%p)->(%p)\n", This, constant);
//
//     if (!c || c->desc.RegisterSet != D3DXRS_SAMPLER)
//     {
//         WARN("Invalid argument specified\n");
//         return (UINT)-1;
//     }
//
//     TRACE("Returning RegisterIndex %u\n", c->desc.RegisterIndex);
//     return c->desc.RegisterIndex;
// }
//
// static D3DXHANDLE WINAPI ID3DXConstantTableImpl_GetConstant(ID3DXConstantTable *iface, D3DXHANDLE constant, UINT index)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//     struct ctab_constant *c;
//
//     TRACE("(%p)->(%p, %d)\n", This, constant, index);
//
//     if (constant)
//     {
//         c = get_valid_constant(This, constant);
//         if (c && index < c->desc.StructMembers)
//         {
//             c = &c->constants[index];
//             TRACE("Returning constant %p\n", c);
//             return handle_from_constant(c);
//         }
//     }
//     else
//     {
//         if (index < This->desc.Constants)
//         {
//             c = &This->constants[index];
//             TRACE("Returning constant %p\n", c);
//             return handle_from_constant(c);
//         }
//     }
//
//     WARN("Index out of range\n");
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXConstantTableImpl_GetConstantByName(ID3DXConstantTable *iface,
//         D3DXHANDLE constant, const char *name)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//     struct ctab_constant *c = get_valid_constant(This, constant);
//
//     TRACE("iface %p, constant %p, name %s.\n", iface, constant, debugstr_a(name));
//
//     c = get_constant_by_name(This, c, name);
//     TRACE("Returning constant %p\n", c);
//
//     return handle_from_constant(c);
// }
//
// static D3DXHANDLE WINAPI ID3DXConstantTableImpl_GetConstantElement(ID3DXConstantTable *iface, D3DXHANDLE constant, UINT index)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//     struct ctab_constant *c = get_valid_constant(This, constant);
//
//     TRACE("(%p)->(%p, %d)\n", This, constant, index);
//
//     if (c && index < c->desc.Elements)
//     {
//         if (c->desc.Elements > 1) c = &c->constants[index];
//         TRACE("Returning constant %p\n", c);
//         return handle_from_constant(c);
//     }
//
//     WARN("Invalid argument specified\n");
//     return NULL;
// }
//
// static inline DWORD get_index(const void **indata, UINT index, BOOL is_pointer)
// {
//     if (!indata)
//         return 0;
//
//     if (is_pointer)
//         return ((DWORD **)indata)[index / 16][index % 16];
//
//     return (*((DWORD **)indata))[index];
// }
//
// static UINT set(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device, struct ctab_constant *constant,
//         const void **indata, D3DXPARAMETER_TYPE intype, UINT *size, UINT incol, D3DXPARAMETER_CLASS inclass, UINT index,
//         BOOL is_pointer)
// {
//     D3DXCONSTANT_DESC *desc = &constant->desc;
//     UINT l, i, regcount = 1, regsize = 1, cin = 1, rin = 1, ret, last = 0;
//     DWORD tmp;
//
//     /* size too small to set anything */
//     if (*size < desc->Rows * desc->Columns)
//     {
//         *size = 0;
//         return 0;
//     }
//
//     /* D3DXPC_STRUCT is somewhat special */
//     if (desc->Class == D3DXPC_STRUCT)
//     {
//         /*
//          * Struct array sets the last complete input to the first struct element, all other
//          * elements are not set.
//          * E.g.: struct {int i;} s1[2];
//          *       SetValue(device, "s1", [1, 2], 8) => s1 = {2, x};
//          *
//          *       struct {int i; int n} s2[2];
//          *       SetValue(device, "s2", [1, 2, 3, 4, 5], 20) => s1 = {{3, 4}, {x, x}};
//          */
//         if (desc->Elements > 1)
//         {
//             UINT offset = *size / (desc->Rows * desc->Columns) - 1;
//
//             offset = min(desc->Elements - 1, offset);
//             last = offset * desc->Rows * desc->Columns;
//
//             if ((is_pointer || inclass == D3DXPC_MATRIX_ROWS) && desc->RegisterSet != D3DXRS_BOOL)
//             {
//                 set(table, device, &constant->constants[0], NULL, intype, size, incol, inclass, 0, is_pointer);
//             }
//             else
//             {
//                 last += set(table, device, &constant->constants[0], indata, intype, size, incol, inclass,
//                         index + last, is_pointer);
//             }
//         }
//         else
//         {
//             /*
//              * D3DXRS_BOOL is always set. As there are only 16 bools and there are
//              * exactly 16 input values, use matrix transpose.
//              */
//             if (inclass == D3DXPC_MATRIX_ROWS && desc->RegisterSet == D3DXRS_BOOL)
//             {
//                 D3DXMATRIX mat, *m, min;
//
//                 if (is_pointer)
//                     min = *(D3DXMATRIX *)(indata[index / 16]);
//                 else
//                     min = **(D3DXMATRIX **)indata;
//
//                 D3DXMatrixTranspose(&mat, &min);
//                 m = &mat;
//                 for (i = 0; i < desc->StructMembers; ++i)
//                 {
//                     last += set(table, device, &constant->constants[i], (const void **)&m, intype, size, incol,
//                             D3DXPC_SCALAR, index + last, is_pointer);
//                 }
//             }
//             /*
//              * For pointers or for matrix rows, only the first member is set.
//              * All other members are set to 0. This is not true for D3DXRS_BOOL.
//              * E.g.: struct {int i; int n} s;
//              *       SetValue(device, "s", [1, 2], 8) => s = {1, 0};
//              */
//             else if ((is_pointer || inclass == D3DXPC_MATRIX_ROWS) && desc->RegisterSet != D3DXRS_BOOL)
//             {
//                 last = set(table, device, &constant->constants[0], indata, intype, size, incol, inclass,
//                         index + last, is_pointer);
//
//                 for (i = 1; i < desc->StructMembers; ++i)
//                 {
//                     set(table, device, &constant->constants[i], NULL, intype, size, incol, inclass, 0, is_pointer);
//                 }
//             }
//             else
//             {
//                 for (i = 0; i < desc->StructMembers; ++i)
//                 {
//                     last += set(table, device, &constant->constants[i], indata, intype, size, incol, D3DXPC_SCALAR,
//                             index + last, is_pointer);
//                 }
//             }
//         }
//
//         return last;
//     }
//
//     /* elements */
//     if (desc->Elements > 1)
//     {
//         for (i = 0; i < desc->Elements && *size > 0; ++i)
//         {
//             last += set(table, device, &constant->constants[i], indata, intype, size, incol, inclass,
//                     index + last, is_pointer);
//
//             /* adjust the vector size for matrix rows */
//             if (inclass == D3DXPC_MATRIX_ROWS && desc->Class == D3DXPC_VECTOR && (i % 4) == 3)
//             {
//                 last += 12;
//                 *size = *size < 12 ? 0 : *size - 12;
//             }
//         }
//
//         return last;
//     }
//
//     switch (desc->Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//             regcount = min(desc->RegisterCount, desc->Rows);
//             if (inclass == D3DXPC_MATRIX_ROWS) cin = incol;
//             else rin = incol;
//             regsize = desc->Columns;
//             break;
//
//         case D3DXPC_MATRIX_COLUMNS:
//             regcount = min(desc->RegisterCount, desc->Columns);
//             if (inclass == D3DXPC_MATRIX_ROWS) rin = incol;
//             else cin = incol;
//             regsize = desc->Rows;
//             break;
//
//         default:
//             FIXME("Unhandled variable class %s\n", debug_d3dxparameter_class(desc->Class));
//             return 0;
//     }
//
//     /* specific stuff for different in types */
//     switch (inclass)
//     {
//         case D3DXPC_SCALAR:
//             ret = desc->Columns * desc->Rows;
//             *size -= desc->Columns * desc->Rows;
//             break;
//
//         case D3DXPC_VECTOR:
//             switch (desc->Class)
//             {
//                 case D3DXPC_MATRIX_ROWS:
//                     if (*size < regcount * 4)
//                     {
//                         *size = 0;
//                         return 0;
//                     }
//                     ret = 4 * regcount;
//                     *size -= 4 * regcount;
//                     break;
//
//                 case D3DXPC_MATRIX_COLUMNS:
//                     ret = 4 * regsize;
//                     *size -= 4 * regcount;
//                     break;
//
//                 case D3DXPC_SCALAR:
//                     ret = 1;
//                     *size -= ret;
//                     break;
//
//                 case D3DXPC_VECTOR:
//                     ret = 4;
//                     *size -= ret;
//                     break;
//
//                 default:
//                     FIXME("Unhandled variable class %s\n", debug_d3dxparameter_class(desc->Class));
//                     return 0;
//             }
//             break;
//
//         case D3DXPC_MATRIX_ROWS:
//             switch (desc->Class)
//             {
//                 case D3DXPC_MATRIX_ROWS:
//                 case D3DXPC_MATRIX_COLUMNS:
//                     if (*size < 16)
//                     {
//                         *size = 0;
//                         return 0;
//                     }
//                     ret = 16;
//                     break;
//
//                 case D3DXPC_SCALAR:
//                     ret = 4;
//                     break;
//
//                 case D3DXPC_VECTOR:
//                     ret = 1;
//                     break;
//
//                 default:
//                     FIXME("Unhandled variable class %s\n", debug_d3dxparameter_class(desc->Class));
//                     return 0;
//             }
//             *size -= ret;
//             break;
//
//         case D3DXPC_MATRIX_COLUMNS:
//             switch (desc->Class)
//             {
//                 case D3DXPC_MATRIX_ROWS:
//                 case D3DXPC_MATRIX_COLUMNS:
//                     if (*size < 16)
//                     {
//                         *size = 0;
//                         return 0;
//                     }
//                     ret = 16;
//                     break;
//
//                 case D3DXPC_SCALAR:
//                     ret = 1;
//                     break;
//
//                 case D3DXPC_VECTOR:
//                     ret = 4;
//                     break;
//
//                 default:
//                     FIXME("Unhandled variable class %s\n", debug_d3dxparameter_class(desc->Class));
//                     return 0;
//             }
//             *size -= ret;
//             break;
//
//         default:
//             FIXME("Unhandled variable class %s\n", debug_d3dxparameter_class(inclass));
//             return 0;
//     }
//
//     /* set the registers */
//     switch (desc->RegisterSet)
//     {
//         case D3DXRS_BOOL:
//             regcount = min(desc->RegisterCount, desc->Columns * desc->Rows);
//             l = 0;
//             for (i = 0; i < regcount; ++i)
//             {
//                 BOOL out;
//                 DWORD t = get_index(indata, index + i / regsize * rin + l * cin, is_pointer);
//
//                 set_number(&tmp, desc->Type, &t, intype);
//                 set_number(&out, D3DXPT_BOOL, &tmp, desc->Type);
//                 if (is_vertex_shader(table->desc.Version))
//                     IDirect3DDevice9_SetVertexShaderConstantB(device, desc->RegisterIndex + i, &out, 1);
//                 else
//                     IDirect3DDevice9_SetPixelShaderConstantB(device, desc->RegisterIndex + i, &out, 1);
//
//                 if (++l >= regsize) l = 0;
//             }
//             return ret;
//
//         case D3DXRS_INT4:
//             for (i = 0; i < regcount; ++i)
//             {
//                 INT vec[4] = {0, 0, 1, 0};
//
//                 for (l = 0; l < regsize; ++l)
//                 {
//                     DWORD t = get_index(indata, index + i * rin + l * cin, is_pointer);
//
//                     set_number(&tmp, desc->Type, &t, intype);
//                     set_number(&vec[l], D3DXPT_INT, &tmp, desc->Type);
//                 }
//                 if (is_vertex_shader(table->desc.Version))
//                     IDirect3DDevice9_SetVertexShaderConstantI(device, desc->RegisterIndex + i, vec, 1);
//                 else
//                     IDirect3DDevice9_SetPixelShaderConstantI(device, desc->RegisterIndex + i, vec, 1);
//             }
//             return ret;
//
//         case D3DXRS_FLOAT4:
//             for (i = 0; i < regcount; ++i)
//             {
//                 FLOAT vec[4] = {0};
//
//                 for (l = 0; l < regsize; ++l)
//                 {
//                     DWORD t = get_index(indata, index + i * rin + l * cin, is_pointer);
//
//                     set_number(&tmp, desc->Type, &t, intype);
//                     set_number(&vec[l], D3DXPT_FLOAT, &tmp, desc->Type);
//                 }
//                 if (is_vertex_shader(table->desc.Version))
//                     IDirect3DDevice9_SetVertexShaderConstantF(device, desc->RegisterIndex + i, vec, 1);
//                 else
//                     IDirect3DDevice9_SetPixelShaderConstantF(device, desc->RegisterIndex + i, vec, 1);
//             }
//             return ret;
//
//         default:
//             FIXME("Unhandled register set %s\n", debug_d3dxparameter_registerset(desc->RegisterSet));
//             return 0;
//     }
// }
//
// static HRESULT set_scalar(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device, D3DXHANDLE constant,
//         const void *indata, D3DXPARAMETER_TYPE intype)
// {
//     struct ctab_constant *c = get_valid_constant(table, constant);
//     UINT count = 1;
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (c->desc.Class)
//     {
//         case D3DXPC_SCALAR:
//             set(table, device, c, &indata, intype, &count, c->desc.Columns, D3DXPC_SCALAR, 0, FALSE);
//             return D3D_OK;
//
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//         case D3DXPC_STRUCT:
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(c->desc.Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT set_scalar_array(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device, D3DXHANDLE constant,
//         const void *indata, UINT count, D3DXPARAMETER_TYPE intype)
// {
//     struct ctab_constant *c = get_valid_constant(table, constant);
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (c->desc.Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//         case D3DXPC_STRUCT:
//             set(table, device, c, &indata, intype, &count, c->desc.Columns, D3DXPC_SCALAR, 0, FALSE);
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(c->desc.Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT set_vector(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device, D3DXHANDLE constant,
//         const void *indata, D3DXPARAMETER_TYPE intype)
// {
//     struct ctab_constant *c = get_valid_constant(table, constant);
//     UINT count = 4;
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (c->desc.Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_STRUCT:
//             set(table, device, c, &indata, intype, &count, 4, D3DXPC_VECTOR, 0, FALSE);
//             return D3D_OK;
//
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(c->desc.Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT set_vector_array(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device, D3DXHANDLE constant,
//         const void *indata, UINT count, D3DXPARAMETER_TYPE intype)
// {
//     struct ctab_constant *c = get_valid_constant(table, constant);
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (c->desc.Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//         case D3DXPC_STRUCT:
//             count *= 4;
//             set(table, device, c, &indata, intype, &count, 4, D3DXPC_VECTOR, 0, FALSE);
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(c->desc.Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT set_matrix_array(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device, D3DXHANDLE constant,
//         const void *indata, UINT count, BOOL transpose)
// {
//     struct ctab_constant *c = get_valid_constant(table, constant);
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (c->desc.Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//         case D3DXPC_STRUCT:
//             count *= 16;
//             set(table, device, c, &indata, D3DXPT_FLOAT, &count, 4,
//                     transpose ? D3DXPC_MATRIX_ROWS : D3DXPC_MATRIX_COLUMNS, 0, FALSE);
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(c->desc.Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT set_matrix_pointer_array(struct ID3DXConstantTableImpl *table, IDirect3DDevice9 *device,
//         D3DXHANDLE constant, const void **indata, UINT count, BOOL transpose)
// {
//     struct ctab_constant *c = get_valid_constant(table, constant);
//
//     if (!c)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (c->desc.Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//         case D3DXPC_STRUCT:
//             count *= 16;
//             set(table, device, c, indata, D3DXPT_FLOAT, &count, 4,
//                     transpose ? D3DXPC_MATRIX_ROWS : D3DXPC_MATRIX_COLUMNS, 0, TRUE);
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(c->desc.Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetDefaults(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//     UINT i;
//
//     TRACE("iface %p, device %p\n", iface, device);
//
//     if (!device)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     for (i = 0; i < This->desc.Constants; i++)
//     {
//         D3DXCONSTANT_DESC *desc = &This->constants[i].desc;
//         HRESULT hr;
//
//         if (!desc->DefaultValue)
//             continue;
//
//         switch (desc->RegisterSet)
//         {
//             case D3DXRS_BOOL:
//                 if (is_vertex_shader(This->desc.Version))
//                     hr = IDirect3DDevice9_SetVertexShaderConstantB(device, desc->RegisterIndex, desc->DefaultValue,
//                             desc->RegisterCount);
//                 else
//                     hr = IDirect3DDevice9_SetPixelShaderConstantB(device, desc->RegisterIndex, desc->DefaultValue,
//                             desc->RegisterCount);
//                 break;
//
//             case D3DXRS_INT4:
//                 if (is_vertex_shader(This->desc.Version))
//                     hr = IDirect3DDevice9_SetVertexShaderConstantI(device, desc->RegisterIndex, desc->DefaultValue,
//                             desc->RegisterCount);
//                 else
//                     hr = IDirect3DDevice9_SetPixelShaderConstantI(device, desc->RegisterIndex, desc->DefaultValue,
//                         desc->RegisterCount);
//                 break;
//
//             case D3DXRS_FLOAT4:
//                 if (is_vertex_shader(This->desc.Version))
//                     hr = IDirect3DDevice9_SetVertexShaderConstantF(device, desc->RegisterIndex, desc->DefaultValue,
//                             desc->RegisterCount);
//                 else
//                     hr = IDirect3DDevice9_SetPixelShaderConstantF(device, desc->RegisterIndex, desc->DefaultValue,
//                         desc->RegisterCount);
//                 break;
//
//             default:
//                 FIXME("Unhandled register set %s\n", debug_d3dxparameter_registerset(desc->RegisterSet));
//                 hr = E_NOTIMPL;
//                 break;
//         }
//
//         if (hr != D3D_OK)
//             return hr;
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetValue(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const void *data, unsigned int bytes)
// {
//     struct ID3DXConstantTableImpl *table = impl_from_ID3DXConstantTable(iface);
//     struct ctab_constant *c = get_valid_constant(table, constant);
//     D3DXCONSTANT_DESC *desc;
//
//     TRACE("iface %p, device %p, constant %p, data %p, bytes %u\n", iface, device, constant, data, bytes);
//
//     if (!device || !c || !data)
//     {
//         WARN("Invalid argument specified\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     desc = &c->desc;
//
//     switch (desc->Class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//         case D3DXPC_STRUCT:
//             bytes /= 4;
//             set(table, device, c, &data, desc->Type, &bytes, desc->Columns, D3DXPC_SCALAR, 0, FALSE);
//             return D3D_OK;
//
//         default:
//             FIXME("Unhandled parameter class %s\n", debug_d3dxparameter_class(desc->Class));
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetBool(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, BOOL b)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, b %d\n", iface, device, constant, b);
//
//     return set_scalar(This, device, constant, &b, D3DXPT_BOOL);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetBoolArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const BOOL *b, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, b %p, count %d\n", iface, device, constant, b, count);
//
//     return set_scalar_array(This, device, constant, b, count, D3DXPT_BOOL);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetInt(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, INT n)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, n %d\n", iface, device, constant, n);
//
//     return set_scalar(This, device, constant, &n, D3DXPT_INT);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetIntArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const INT *n, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, n %p, count %d\n", iface, device, constant, n, count);
//
//     return set_scalar_array(This, device, constant, n, count, D3DXPT_INT);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetFloat(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, float f)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, f %f\n", iface, device, constant, f);
//
//     return set_scalar(This, device, constant, &f, D3DXPT_FLOAT);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetFloatArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const float *f, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, f %p, count %d\n", iface, device, constant, f, count);
//
//     return set_scalar_array(This, device, constant, f, count, D3DXPT_FLOAT);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetVector(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXVECTOR4 *vector)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, vector %p\n", iface, device, constant, vector);
//
//     return set_vector(This, device, constant, vector, D3DXPT_FLOAT);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetVectorArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXVECTOR4 *vector, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, vector %p, count %u\n", iface, device, constant, vector, count);
//
//     return set_vector_array(This, device, constant, vector, count, D3DXPT_FLOAT);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetMatrix(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXMATRIX *matrix)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, matrix %p\n", iface, device, constant, matrix);
//
//     return set_matrix_array(This, device, constant, matrix, 1, FALSE);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetMatrixArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXMATRIX *matrix, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, matrix %p, count %u\n", iface, device, constant, matrix, count);
//
//     return set_matrix_array(This, device, constant, matrix, count, FALSE);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetMatrixPointerArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXMATRIX **matrix, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, matrix %p, count %u)\n", iface, device, constant, matrix, count);
//
//     return set_matrix_pointer_array(This, device, constant, (const void **)matrix, count, FALSE);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetMatrixTranspose(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXMATRIX *matrix)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, matrix %p\n", iface, device, constant, matrix);
//
//     return set_matrix_array(This, device, constant, matrix, 1, TRUE);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetMatrixTransposeArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXMATRIX *matrix, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, matrix %p, count %u\n", iface, device, constant, matrix, count);
//
//     return set_matrix_array(This, device, constant, matrix, count, TRUE);
// }
//
// static HRESULT WINAPI ID3DXConstantTableImpl_SetMatrixTransposePointerArray(struct ID3DXConstantTable *iface,
//         struct IDirect3DDevice9 *device, D3DXHANDLE constant, const D3DXMATRIX **matrix, UINT count)
// {
//     struct ID3DXConstantTableImpl *This = impl_from_ID3DXConstantTable(iface);
//
//     TRACE("iface %p, device %p, constant %p, matrix %p, count %u)\n", iface, device, constant, matrix, count);
//
//     return set_matrix_pointer_array(This, device, constant, (const void **)matrix, count, TRUE);
// }
//
// static const struct ID3DXConstantTableVtbl ID3DXConstantTable_Vtbl =
// {
//     /*** IUnknown methods ***/
//     ID3DXConstantTableImpl_QueryInterface,
//     ID3DXConstantTableImpl_AddRef,
//     ID3DXConstantTableImpl_Release,
//     /*** ID3DXBuffer methods ***/
//     ID3DXConstantTableImpl_GetBufferPointer,
//     ID3DXConstantTableImpl_GetBufferSize,
//     /*** ID3DXConstantTable methods ***/
//     ID3DXConstantTableImpl_GetDesc,
//     ID3DXConstantTableImpl_GetConstantDesc,
//     ID3DXConstantTableImpl_GetSamplerIndex,
//     ID3DXConstantTableImpl_GetConstant,
//     ID3DXConstantTableImpl_GetConstantByName,
//     ID3DXConstantTableImpl_GetConstantElement,
//     ID3DXConstantTableImpl_SetDefaults,
//     ID3DXConstantTableImpl_SetValue,
//     ID3DXConstantTableImpl_SetBool,
//     ID3DXConstantTableImpl_SetBoolArray,
//     ID3DXConstantTableImpl_SetInt,
//     ID3DXConstantTableImpl_SetIntArray,
//     ID3DXConstantTableImpl_SetFloat,
//     ID3DXConstantTableImpl_SetFloatArray,
//     ID3DXConstantTableImpl_SetVector,
//     ID3DXConstantTableImpl_SetVectorArray,
//     ID3DXConstantTableImpl_SetMatrix,
//     ID3DXConstantTableImpl_SetMatrixArray,
//     ID3DXConstantTableImpl_SetMatrixPointerArray,
//     ID3DXConstantTableImpl_SetMatrixTranspose,
//     ID3DXConstantTableImpl_SetMatrixTransposeArray,
//     ID3DXConstantTableImpl_SetMatrixTransposePointerArray
// };
//
// static HRESULT parse_ctab_constant_type(const char *ctab, DWORD typeoffset, struct ctab_constant *constant,
//         BOOL is_element, WORD index, WORD max_index, DWORD *offset, DWORD nameoffset, UINT regset)
// {
//     const D3DXSHADER_TYPEINFO *type = (LPD3DXSHADER_TYPEINFO)(ctab + typeoffset);
//     const D3DXSHADER_STRUCTMEMBERINFO *memberinfo = NULL;
//     HRESULT hr = D3D_OK;
//     UINT i, count = 0;
//     WORD size = 0;
//
//     constant->desc.DefaultValue = offset ? ctab + *offset : NULL;
//     constant->desc.Class = type->Class;
//     constant->desc.Type = type->Type;
//     constant->desc.Rows = type->Rows;
//     constant->desc.Columns = type->Columns;
//     constant->desc.Elements = is_element ? 1 : type->Elements;
//     constant->desc.StructMembers = type->StructMembers;
//     constant->desc.Name = ctab + nameoffset;
//     constant->desc.RegisterSet = regset;
//     constant->desc.RegisterIndex = index;
//
//     TRACE("name %s, elements %u, index %u, defaultvalue %p, regset %s\n", constant->desc.Name,
//             constant->desc.Elements, index, constant->desc.DefaultValue,
//             debug_d3dxparameter_registerset(regset));
//     TRACE("class %s, type %s, rows %d, columns %d, elements %d, struct_members %d\n",
//             debug_d3dxparameter_class(type->Class), debug_d3dxparameter_type(type->Type),
//             type->Rows, type->Columns, type->Elements, type->StructMembers);
//
//     if (type->Elements > 1 && !is_element)
//     {
//         count = type->Elements;
//     }
//     else if ((type->Class == D3DXPC_STRUCT) && type->StructMembers)
//     {
//         memberinfo = (D3DXSHADER_STRUCTMEMBERINFO*)(ctab + type->StructMemberInfo);
//         count = type->StructMembers;
//     }
//
//     if (count)
//     {
//         constant->constants = calloc(count, sizeof(*constant->constants));
//         if (!constant->constants)
//         {
//              ERR("Out of memory\n");
//              hr = E_OUTOFMEMORY;
//              goto error;
//         }
//
//         for (i = 0; i < count; ++i)
//         {
//             hr = parse_ctab_constant_type(ctab, memberinfo ? memberinfo[i].TypeInfo : typeoffset,
//                     &constant->constants[i], memberinfo == NULL, index + size, max_index, offset,
//                     memberinfo ? memberinfo[i].Name : nameoffset, regset);
//             if (hr != D3D_OK)
//                 goto error;
//
//             size += constant->constants[i].desc.RegisterCount;
//         }
//     }
//     else
//     {
//         WORD offsetdiff = type->Columns * type->Rows;
//         BOOL fail = FALSE;
//
//         size = type->Columns * type->Rows;
//
//         switch (regset)
//         {
//             case D3DXRS_BOOL:
//                 fail = type->Class != D3DXPC_SCALAR && type->Class != D3DXPC_VECTOR
//                         && type->Class != D3DXPC_MATRIX_ROWS && type->Class != D3DXPC_MATRIX_COLUMNS;
//                 break;
//
//             case D3DXRS_FLOAT4:
//             case D3DXRS_INT4:
//                 switch (type->Class)
//                 {
//                     case D3DXPC_VECTOR:
//                         size = 1;
//                         /* fall through */
//                     case D3DXPC_SCALAR:
//                         offsetdiff = type->Rows * 4;
//                         break;
//
//                     case D3DXPC_MATRIX_ROWS:
//                         offsetdiff = type->Rows * 4;
//                         size = type->Rows;
//                         break;
//
//                     case D3DXPC_MATRIX_COLUMNS:
//                         offsetdiff = type->Columns * 4;
//                         size = type->Columns;
//                         break;
//
//                     default:
//                         fail = TRUE;
//                         break;
//                 }
//                 break;
//
//             case D3DXRS_SAMPLER:
//                 size = 1;
//                 fail = type->Class != D3DXPC_OBJECT;
//                 break;
//
//             default:
//                 fail = TRUE;
//                 break;
//         }
//
//         if (fail)
//         {
//             FIXME("Unhandled register set %s, type class %s\n", debug_d3dxparameter_registerset(regset),
//                     debug_d3dxparameter_class(type->Class));
//         }
//
//         /* offset in bytes => offsetdiff * sizeof(DWORD) */
//         if (offset) *offset += offsetdiff * 4;
//     }
//
//     constant->desc.RegisterCount = max(0, min(max_index - index, size));
//     constant->desc.Bytes = 4 * constant->desc.Elements * type->Rows * type->Columns;
//
//     return D3D_OK;
//
// error:
//     if (constant->constants)
//     {
//         for (i = 0; i < count; ++i)
//         {
//             free_constant(&constant->constants[i]);
//         }
//         free(constant->constants);
//         constant->constants = NULL;
//     }
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXGetShaderConstantTableEx(const DWORD *byte_code, DWORD flags, ID3DXConstantTable **constant_table)
// {
//     struct ID3DXConstantTableImpl *object = NULL;
//     const void *data;
//     HRESULT hr;
//     UINT size;
//     const D3DXSHADER_CONSTANTTABLE *ctab_header;
//     const D3DXSHADER_CONSTANTINFO *constant_info;
//     DWORD i;
//
//     TRACE("byte_code %p, flags %#lx, constant_table %p.\n", byte_code, flags, constant_table);
//
//     if (constant_table)
//         *constant_table = NULL;
//
//     if (!byte_code || !constant_table)
//     {
//         WARN("Invalid argument specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (!is_valid_bytecode(*byte_code))
//     {
//         WARN("Invalid byte_code specified.\n");
//         return D3D_OK;
//     }
//
//     if (flags & ~D3DXCONSTTABLE_LARGEADDRESSAWARE)
//         FIXME("Flags %#lx not handled.\n", flags);
//
//     hr = D3DXFindShaderComment(byte_code, MAKEFOURCC('C','T','A','B'), &data, &size);
//     if (hr != D3D_OK)
//     {
//         WARN("CTAB not found.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     if (size < sizeof(*ctab_header))
//     {
//         WARN("Invalid CTAB size.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     ctab_header = (const D3DXSHADER_CONSTANTTABLE *)data;
//     if (ctab_header->Size != sizeof(*ctab_header))
//     {
//         WARN("Invalid D3DXSHADER_CONSTANTTABLE size.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     object->ID3DXConstantTable_iface.lpVtbl = &ID3DXConstantTable_Vtbl;
//     object->ref = 1;
//
//     object->ctab = malloc(size);
//     if (!object->ctab)
//     {
//         ERR("Out of memory\n");
//         free(object);
//         return E_OUTOFMEMORY;
//     }
//     object->size = size;
//     memcpy(object->ctab, data, object->size);
//
//     object->flags = flags;
//     object->desc.Creator = ctab_header->Creator ? object->ctab + ctab_header->Creator : NULL;
//     object->desc.Version = ctab_header->Version;
//     object->desc.Constants = ctab_header->Constants;
//     TRACE("Creator %s, Version %#lx, Constants %u, Target %s.\n",
//             debugstr_a(object->desc.Creator), object->desc.Version, object->desc.Constants,
//             debugstr_a(ctab_header->Target ? object->ctab + ctab_header->Target : NULL));
//
//     object->constants = calloc(object->desc.Constants, sizeof(*object->constants));
//     if (!object->constants)
//     {
//          ERR("Out of memory\n");
//          hr = E_OUTOFMEMORY;
//          goto error;
//     }
//
//     constant_info = (const D3DXSHADER_CONSTANTINFO *)(object->ctab + ctab_header->ConstantInfo);
//     for (i = 0; i < ctab_header->Constants; i++)
//     {
//         DWORD offset = constant_info[i].DefaultValue;
//
//         hr = parse_ctab_constant_type(object->ctab, constant_info[i].TypeInfo,
//                 &object->constants[i], FALSE, constant_info[i].RegisterIndex,
//                 constant_info[i].RegisterIndex + constant_info[i].RegisterCount,
//                 offset ? &offset : NULL, constant_info[i].Name, constant_info[i].RegisterSet);
//         if (hr != D3D_OK)
//             goto error;
//
//         /*
//          * Set the register count, it may differ for D3DXRS_INT4, because somehow
//          * it makes the assumption that the register size is 1 instead of 4, so the
//          * count is 4 times bigger. This holds true only for toplevel shader
//          * constants. The count of elements and members is always based on a
//          * register size of 4.
//          */
//         if (object->constants[i].desc.RegisterSet == D3DXRS_INT4)
//         {
//             object->constants[i].desc.RegisterCount = constant_info[i].RegisterCount;
//         }
//         object->constants[i].constantinfo_reserved = constant_info[i].Reserved;
//     }
//
//     *constant_table = &object->ID3DXConstantTable_iface;
//
//     return D3D_OK;
//
// error:
//     free_constant_table(object);
//     free(object);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXGetShaderConstantTable(const DWORD *byte_code, ID3DXConstantTable **constant_table)
// {
//     TRACE("(%p, %p): Forwarded to D3DXGetShaderConstantTableEx\n", byte_code, constant_table);
//
//     return D3DXGetShaderConstantTableEx(byte_code, 0, constant_table);
// }
//
// struct d3dx9_fragment_linker
// {
//     ID3DXFragmentLinker ID3DXFragmentLinker_iface;
//     LONG ref;
//
//     struct IDirect3DDevice9 *device;
//     DWORD flags;
// };
//
// static inline struct d3dx9_fragment_linker *impl_from_ID3DXFragmentLinker(ID3DXFragmentLinker *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_fragment_linker, ID3DXFragmentLinker_iface);
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_QueryInterface(ID3DXFragmentLinker *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_IUnknown)
//             || IsEqualGUID(riid, &IID_ID3DXFragmentLinker))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *out = iface;
//         return D3D_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_fragment_linker_AddRef(ID3DXFragmentLinker *iface)
// {
//     struct d3dx9_fragment_linker *linker = impl_from_ID3DXFragmentLinker(iface);
//     ULONG refcount = InterlockedIncrement(&linker->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", linker, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_fragment_linker_Release(ID3DXFragmentLinker *iface)
// {
//     struct d3dx9_fragment_linker *linker = impl_from_ID3DXFragmentLinker(iface);
//     ULONG refcount = InterlockedDecrement(&linker->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", linker, refcount);
//
//     if (!refcount)
//     {
//         IDirect3DDevice9_Release(linker->device);
//         free(linker);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_GetDevice(ID3DXFragmentLinker *iface, struct IDirect3DDevice9 **device)
// {
//     struct d3dx9_fragment_linker *linker = impl_from_ID3DXFragmentLinker(iface);
//
//     TRACE("iface %p, device %p.\n", linker, device);
//
//     if (!device)
//     {
//         WARN("Invalid argument supplied.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     IDirect3DDevice9_AddRef(linker->device);
//     *device = linker->device;
//     TRACE("Returning device %p.\n", *device);
//
//     return S_OK;
// }
//
// static UINT WINAPI d3dx9_fragment_linker_GetNumberOfFragments(ID3DXFragmentLinker *iface)
// {
//     FIXME("iface %p: stub.\n", iface);
//
//     return E_NOTIMPL;
// }
//
// static D3DXHANDLE WINAPI d3dx9_fragment_linker_GetFragmentHandleByIndex(ID3DXFragmentLinker *iface, UINT index)
// {
//     FIXME("iface %p, index %u: stub.\n", iface, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx9_fragment_linker_GetFragmentHandleByName(ID3DXFragmentLinker *iface,
//         const char *name)
// {
//     FIXME("iface %p, name %s: stub.\n", iface, debugstr_a(name));
//
//     return NULL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_GetFragmentDesc(ID3DXFragmentLinker *iface, D3DXHANDLE name,
//         D3DXFRAGMENT_DESC *desc)
// {
//     FIXME("iface %p, name %p, desc %p: stub.\n", iface, name, desc);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_AddFragments(ID3DXFragmentLinker *iface, const DWORD *fragments)
// {
//     FIXME("iface %p, fragments %p: stub.\n", iface, fragments);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_GetAllFragments(ID3DXFragmentLinker *iface, ID3DXBuffer **buffer)
// {
//     FIXME("iface %p, buffer %p: stub.\n", iface, buffer);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_GetFragment(ID3DXFragmentLinker *iface, D3DXHANDLE name,
//         ID3DXBuffer **buffer)
// {
//     FIXME("iface %p, name %p, buffer %p: stub.\n", iface, name, buffer);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_LinkShader(ID3DXFragmentLinker *iface, const char *profile,
//         DWORD flags, const D3DXHANDLE *handles, UINT fragment_count, ID3DXBuffer **buffer,
//         ID3DXBuffer **errors)
// {
//     FIXME("iface %p, profile %s, flags %#lx, handles %p, fragment_count %u, buffer %p, errors %p: stub.\n",
//             iface, debugstr_a(profile), flags, handles, fragment_count, buffer, errors);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_LinkVertexShader(ID3DXFragmentLinker *iface, const char *profile,
//         DWORD flags, const D3DXHANDLE *handles, UINT fragment_count, IDirect3DVertexShader9 **shader,
//         ID3DXBuffer **errors)
// {
//     FIXME("iface %p, profile %s, flags %#lx, handles %p, fragment_count %u, shader %p, errors %p: stub.\n",
//             iface, debugstr_a(profile), flags, handles, fragment_count, shader, errors);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_LinkPixelShader(ID3DXFragmentLinker *iface, const char *profile,
//         DWORD flags, const D3DXHANDLE *handles, UINT fragment_count, IDirect3DPixelShader9 **shader,
//         ID3DXBuffer **errors)
// {
//     FIXME("iface %p, profile %s, flags %#lx, handles %p, fragment_count %u, shader %p, errors %p: stub.\n",
//         iface, debugstr_a(profile), flags, handles, fragment_count, shader, errors);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_fragment_linker_ClearCache(ID3DXFragmentLinker *iface)
// {
//     FIXME("iface %p: stub.\n", iface);
//
//     return E_NOTIMPL;
// }
//
// static const struct ID3DXFragmentLinkerVtbl d3dx9_fragment_linker_vtbl =
// {
//     d3dx9_fragment_linker_QueryInterface,
//     d3dx9_fragment_linker_AddRef,
//     d3dx9_fragment_linker_Release,
//     d3dx9_fragment_linker_GetDevice,
//     d3dx9_fragment_linker_GetNumberOfFragments,
//     d3dx9_fragment_linker_GetFragmentHandleByIndex,
//     d3dx9_fragment_linker_GetFragmentHandleByName,
//     d3dx9_fragment_linker_GetFragmentDesc,
//     d3dx9_fragment_linker_AddFragments,
//     d3dx9_fragment_linker_GetAllFragments,
//     d3dx9_fragment_linker_GetFragment,
//     d3dx9_fragment_linker_LinkShader,
//     d3dx9_fragment_linker_LinkVertexShader,
//     d3dx9_fragment_linker_LinkPixelShader,
//     d3dx9_fragment_linker_ClearCache
// };
//
// HRESULT WINAPI D3DXCreateFragmentLinkerEx(IDirect3DDevice9 *device, UINT size, DWORD flags,
//         ID3DXFragmentLinker **linker)
// {
//     struct d3dx9_fragment_linker *object;
//
//     TRACE("device %p, size %u, flags %#lx, linker %p.\n", device, size, flags, linker);
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     object->ID3DXFragmentLinker_iface.lpVtbl = &d3dx9_fragment_linker_vtbl;
//     object->ref = 1;
//
//     IDirect3DDevice9_AddRef(device);
//     object->device = device;
//     object->flags = flags;
//
//     *linker = &object->ID3DXFragmentLinker_iface;
//
//     return S_OK;
// }
//
// HRESULT WINAPI D3DXCreateFragmentLinker(IDirect3DDevice9 *device, UINT size, ID3DXFragmentLinker **linker)
// {
//     TRACE("device %p, size %u, linker %p.\n", device, size, linker);
//
//     return D3DXCreateFragmentLinkerEx(device, size, 0, linker);
// }
//
// HRESULT WINAPI D3DXGetShaderSamplers(const DWORD *byte_code, const char **samplers, UINT *count)
// {
//     UINT i, sampler_count = 0;
//     UINT size;
//     const char *data;
//     const D3DXSHADER_CONSTANTTABLE *ctab_header;
//     const D3DXSHADER_CONSTANTINFO *constant_info;
//
//     TRACE("byte_code %p, samplers %p, count %p\n", byte_code, samplers, count);
//
//     if (count) *count = 0;
//
//     if (D3DXFindShaderComment(byte_code, MAKEFOURCC('C','T','A','B'), (const void **)&data, &size) != D3D_OK)
//         return D3D_OK;
//
//     if (size < sizeof(*ctab_header)) return D3D_OK;
//
//     ctab_header = (const D3DXSHADER_CONSTANTTABLE *)data;
//     if (ctab_header->Size != sizeof(*ctab_header)) return D3D_OK;
//
//     constant_info = (const D3DXSHADER_CONSTANTINFO *)(data + ctab_header->ConstantInfo);
//     for (i = 0; i < ctab_header->Constants; i++)
//     {
//         const D3DXSHADER_TYPEINFO *type;
//
//         TRACE("name = %s\n", data + constant_info[i].Name);
//
//         type = (const D3DXSHADER_TYPEINFO *)(data + constant_info[i].TypeInfo);
//
//         if (type->Type == D3DXPT_SAMPLER
//                 || type->Type == D3DXPT_SAMPLER1D
//                 || type->Type == D3DXPT_SAMPLER2D
//                 || type->Type == D3DXPT_SAMPLER3D
//                 || type->Type == D3DXPT_SAMPLERCUBE)
//         {
//             if (samplers) samplers[sampler_count] = data + constant_info[i].Name;
//
//             ++sampler_count;
//         }
//     }
//
//     TRACE("Found %u samplers\n", sampler_count);
//
//     if (count) *count = sampler_count;
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXDisassembleShader(const DWORD *shader, BOOL colorcode, const char *comments,
//         ID3DXBuffer **buffer)
// {
//     TRACE("shader %p, colorcode %d, comments %s, buffer %p.\n", shader, colorcode, debugstr_a(comments), buffer);
//
//     return D3DDisassemble(shader, D3DXGetShaderSize(shader), colorcode ? D3D_DISASM_ENABLE_COLOR_CODE : 0,
//             comments, (ID3DBlob **)buffer);
// }
//
// struct d3dx9_texture_shader
// {
//     ID3DXTextureShader ID3DXTextureShader_iface;
//     LONG ref;
//
//     ID3DXBuffer *byte_code;
//     ULONG64 version_counter;
//     struct d3dx_parameters_store parameters;
//     struct d3dx_param_eval *eval;
// };
//
// static inline struct d3dx9_texture_shader *impl_from_ID3DXTextureShader(ID3DXTextureShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_texture_shader, ID3DXTextureShader_iface);
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_QueryInterface(ID3DXTextureShader *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) ||
//         IsEqualGUID(riid, &IID_ID3DXTextureShader))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *out = iface;
//         return D3D_OK;
//     }
//
//     WARN("Interface %s not found.\n", debugstr_guid(riid));
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_texture_shader_AddRef(ID3DXTextureShader *iface)
// {
//     struct d3dx9_texture_shader *texture_shader = impl_from_ID3DXTextureShader(iface);
//     ULONG refcount = InterlockedIncrement(&texture_shader->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", texture_shader, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_texture_shader_Release(ID3DXTextureShader *iface)
// {
//     struct d3dx9_texture_shader *texture_shader = impl_from_ID3DXTextureShader(iface);
//     ULONG refcount = InterlockedDecrement(&texture_shader->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", texture_shader, refcount);
//
//     if (!refcount)
//     {
//         if (texture_shader->byte_code)
//             ID3DXBuffer_Release(texture_shader->byte_code);
//         d3dx_free_param_eval(texture_shader->eval);
//         d3dx_parameters_store_cleanup(&texture_shader->parameters);
//         free(texture_shader);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_GetFunction(ID3DXTextureShader *iface, struct ID3DXBuffer **function)
// {
//     struct d3dx9_texture_shader *texture_shader = impl_from_ID3DXTextureShader(iface);
//
//     TRACE("iface %p, function %p.\n", iface, function);
//
//     *function = texture_shader->byte_code;
//     ID3DXBuffer_AddRef(*function);
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_GetConstantBuffer(ID3DXTextureShader *iface, struct ID3DXBuffer **constant_buffer)
// {
//     FIXME("iface %p, constant_buffer %p stub.\n", iface, constant_buffer);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_GetDesc(ID3DXTextureShader *iface, D3DXCONSTANTTABLE_DESC *desc)
// {
//     FIXME("iface %p, desc %p stub.\n", iface, desc);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_GetConstantDesc(ID3DXTextureShader *iface, D3DXHANDLE constant, D3DXCONSTANT_DESC *constant_desc, UINT *count)
// {
//     FIXME("iface %p, constant %p, constant_desc %p, count %p stub.\n", iface, constant, constant_desc, count);
//
//     return E_NOTIMPL;
// }
//
// static D3DXHANDLE WINAPI d3dx9_texture_shader_GetConstant(ID3DXTextureShader *iface, D3DXHANDLE constant, UINT index)
// {
//     FIXME("iface %p, constant %p, index %u stub.\n", iface, constant, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx9_texture_shader_GetConstantByName(ID3DXTextureShader *iface, D3DXHANDLE constant, const char *name)
// {
//     FIXME("iface %p, constant %p, name %s stub.\n", iface, constant, debugstr_a(name));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx9_texture_shader_GetConstantElement(ID3DXTextureShader *iface, D3DXHANDLE constant, UINT index)
// {
//     FIXME("iface %p, constant %p, index %u stub.\n", iface, constant, index);
//
//     return NULL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetDefaults(ID3DXTextureShader *iface)
// {
//     FIXME("iface %p stub.\n", iface);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetValue(ID3DXTextureShader *iface, D3DXHANDLE constant, const void *data, UINT bytes)
// {
//     FIXME("iface %p, constant %p, data %p, bytes %u stub.\n", iface, constant, data, bytes);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetBool(ID3DXTextureShader *iface, D3DXHANDLE constant, BOOL b)
// {
//     FIXME("iface %p, constant %p, b %u stub.\n", iface, constant, b);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetBoolArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const BOOL *b, UINT count)
// {
//     FIXME("iface %p, constant %p, b %p, count %u stub.\n", iface, constant, b, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetInt(ID3DXTextureShader *iface, D3DXHANDLE constant, INT n)
// {
//     FIXME("iface %p, constant %p, n %d stub.\n", iface, constant, n);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetIntArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const INT *n, UINT count)
// {
//     FIXME("iface %p, constant %p, n %p, count %u stub.\n", iface, constant, n, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetFloat(ID3DXTextureShader *iface, D3DXHANDLE constant, FLOAT f)
// {
//     FIXME("iface %p, constant %p, f %f stub.\n", iface, constant, f);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetFloatArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const FLOAT *f, UINT count)
// {
//     FIXME("iface %p, constant %p, f %p, count %u stub.\n", iface, constant, f, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetVector(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXVECTOR4 *vector)
// {
//     FIXME("iface %p, constant %p, vector %p stub.\n", iface, constant, vector);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetVectorArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXVECTOR4 *vector, UINT count)
// {
//     FIXME("iface %p, constant %p, vector %p, count %u stub.\n", iface, constant, vector, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetMatrix(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXMATRIX *matrix)
// {
//     FIXME("iface %p, constant %p, matrix %p stub.\n", iface, constant, matrix);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetMatrixArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXMATRIX *matrix, UINT count)
// {
//     FIXME("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetMatrixPointerArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXMATRIX **matrix, UINT count)
// {
//     FIXME("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetMatrixTranspose(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXMATRIX *matrix)
// {
//     FIXME("iface %p, constant %p, matrix %p stub.\n", iface, constant, matrix);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetMatrixTransposeArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXMATRIX *matrix, UINT count)
// {
//     FIXME("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_texture_shader_SetMatrixTransposePointerArray(ID3DXTextureShader *iface, D3DXHANDLE constant, const D3DXMATRIX **matrix, UINT count)
// {
//     FIXME("iface %p, constant %p, matrix %p, count %u stub.\n", iface, constant, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static const struct ID3DXTextureShaderVtbl d3dx9_texture_shader_vtbl =
// {
//     /*** IUnknown methods ***/
//     d3dx9_texture_shader_QueryInterface,
//     d3dx9_texture_shader_AddRef,
//     d3dx9_texture_shader_Release,
//     /*** ID3DXTextureShader methods ***/
//     d3dx9_texture_shader_GetFunction,
//     d3dx9_texture_shader_GetConstantBuffer,
//     d3dx9_texture_shader_GetDesc,
//     d3dx9_texture_shader_GetConstantDesc,
//     d3dx9_texture_shader_GetConstant,
//     d3dx9_texture_shader_GetConstantByName,
//     d3dx9_texture_shader_GetConstantElement,
//     d3dx9_texture_shader_SetDefaults,
//     d3dx9_texture_shader_SetValue,
//     d3dx9_texture_shader_SetBool,
//     d3dx9_texture_shader_SetBoolArray,
//     d3dx9_texture_shader_SetInt,
//     d3dx9_texture_shader_SetIntArray,
//     d3dx9_texture_shader_SetFloat,
//     d3dx9_texture_shader_SetFloatArray,
//     d3dx9_texture_shader_SetVector,
//     d3dx9_texture_shader_SetVectorArray,
//     d3dx9_texture_shader_SetMatrix,
//     d3dx9_texture_shader_SetMatrixArray,
//     d3dx9_texture_shader_SetMatrixPointerArray,
//     d3dx9_texture_shader_SetMatrixTranspose,
//     d3dx9_texture_shader_SetMatrixTransposeArray,
//     d3dx9_texture_shader_SetMatrixTransposePointerArray
// };
//
// static inline struct d3dx9_texture_shader *unsafe_impl_from_ID3DXTextureShader(ID3DXTextureShader *iface)
// {
//     if (!iface)
//         return NULL;
//
//     assert(iface->lpVtbl == &d3dx9_texture_shader_vtbl);
//     return impl_from_ID3DXTextureShader(iface);
// }
//
// HRESULT WINAPI D3DXCreateTextureShader(const DWORD *function, ID3DXTextureShader **texture_shader)
// {
//     struct d3dx9_texture_shader *object;
//     unsigned int size;
//     HRESULT hr;
//
//     TRACE("function %p, texture_shader %p.\n", function, texture_shader);
//
//     if (!function || !texture_shader)
//         return D3DERR_INVALIDCALL;
//
//     if (*function != FOURCC_TX_1)
//         return D3DXERR_INVALIDDATA;
//
//     if (!(size = D3DXGetShaderSize(function)))
//         return D3DXERR_INVALIDDATA;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     object->ID3DXTextureShader_iface.lpVtbl = &d3dx9_texture_shader_vtbl;
//     object->ref = 1;
//
//     if (FAILED(hr = D3DXCreateBuffer(size, &object->byte_code)))
//     {
//         IUnknown_Release(&object->ID3DXTextureShader_iface);
//         return hr;
//     }
//     memcpy(ID3DXBuffer_GetBufferPointer(object->byte_code), function, size);
//
//     if (FAILED(hr = d3dx_init_parameters_store(&object->parameters, 0)))
//     {
//         IUnknown_Release(&object->ID3DXTextureShader_iface);
//         return hr;
//     }
//
//     if (FAILED(hr = d3dx_create_param_eval(&object->parameters, ID3DXBuffer_GetBufferPointer(object->byte_code),
//             size, D3DXPT_FLOAT, &object->eval, &object->version_counter, NULL, 0)))
//     {
//         IUnknown_Release(&object->ID3DXTextureShader_iface);
//         return hr;
//     }
//
//     *texture_shader = &object->ID3DXTextureShader_iface;
//
//     return D3D_OK;
// }
//
// void WINAPI texture_shader_fill_2d(D3DXVECTOR4 *out, const D3DXVECTOR2 *texcoord,
//         const D3DXVECTOR2 *texelsize, void *data)
// {
//     struct d3dx9_texture_shader *shader = data;
//     struct d3dx_parameter param = { 0 };
//     float *inputs;
//
//     inputs = (float *)shader->eval->pres.regs.tables[PRES_REGTAB_INPUT];
//
//     *(inputs++) = texcoord->x;
//     *(inputs++) = texcoord->y;
//     *(inputs++) = 0.0f;
//     *(inputs++) = 0.0f;
//
//     *(inputs++) = texelsize->x;
//     *(inputs++) = texelsize->y;
//     *(inputs++) = 0.0f;
//     *(inputs++) = 0.0f;
//
//     param.type = D3DXPT_FLOAT;
//     param.bytes = 4 * sizeof(float);
//     d3dx_evaluate_parameter(shader->eval, &param, out);
// }
//
// void WINAPI texture_shader_fill_3d(D3DXVECTOR4 *out, const D3DXVECTOR3 *texcoord,
//         const D3DXVECTOR3 *texelsize, void *data)
// {
//     struct d3dx9_texture_shader *shader = data;
//     struct d3dx_parameter param = { 0 };
//     float *inputs;
//
//     inputs = (float *)shader->eval->pres.regs.tables[PRES_REGTAB_INPUT];
//
//     *(inputs++) = texcoord->x;
//     *(inputs++) = texcoord->y;
//     *(inputs++) = texcoord->z;
//     *(inputs++) = 0.0f;
//
//     *(inputs++) = texelsize->x;
//     *(inputs++) = texelsize->y;
//     *(inputs++) = texelsize->z;
//     *(inputs++) = 0.0f;
//
//     param.type = D3DXPT_FLOAT;
//     param.bytes = 4 * sizeof(float);
//     d3dx_evaluate_parameter(shader->eval, &param, out);
// }
//
// HRESULT WINAPI D3DXFillTextureTX(struct IDirect3DTexture9 *texture, ID3DXTextureShader *texture_shader)
// {
//     struct d3dx9_texture_shader *shader = unsafe_impl_from_ID3DXTextureShader(texture_shader);
//
//     TRACE("texture %p, texture_shader %p.\n", texture, texture_shader);
//
//     return D3DXFillTexture(texture, texture_shader_fill_2d, shader);
// }
//
// HRESULT WINAPI D3DXFillCubeTextureTX(struct IDirect3DCubeTexture9 *cube, ID3DXTextureShader *texture_shader)
// {
//     struct d3dx9_texture_shader *shader = unsafe_impl_from_ID3DXTextureShader(texture_shader);
//
//     TRACE("cube %p, texture_shader %p.\n", cube, texture_shader);
//
//     return D3DXFillCubeTexture(cube, texture_shader_fill_3d, shader);
// }
//
// static unsigned int get_instr_length(const DWORD *byte_code, unsigned int major, unsigned int minor)
// {
//     DWORD opcode = *byte_code & 0xffff;
//     unsigned int len = 0;
//
//     if (opcode == D3DSIO_COMMENT)
//         return (*byte_code & D3DSI_COMMENTSIZE_MASK) >> D3DSI_COMMENTSIZE_SHIFT;
//
//     if (major > 1)
//         return (*byte_code & D3DSI_INSTLENGTH_MASK) >> D3DSI_INSTLENGTH_SHIFT;
//
//     switch (opcode)
//     {
//         case D3DSIO_END:
//             ERR("Unexpected END token.\n");
//             return 0;
//         case D3DSIO_DEF:
//         case D3DSIO_DEFI:
//             return 5;
//         case D3DSIO_DEFB:
//             return 2;
//         default:
//             ++byte_code;
//             while (*byte_code & 0x80000000)
//             {
//                 ++byte_code;
//                 ++len;
//             }
//     }
//
//     return len;
// }
//
// static HRESULT get_shader_semantics(const DWORD *byte_code, D3DXSEMANTIC *semantics, UINT *count, BOOL output)
// {
//     static const D3DDECLUSAGE regtype_usage[] =
//     {
//         D3DDECLUSAGE_COLOR,
//         D3DDECLUSAGE_COLOR,
//         0,
//         D3DDECLUSAGE_TEXCOORD,
//         0,
//         D3DDECLUSAGE_COLOR,
//         D3DDECLUSAGE_TEXCOORD,
//         0,
//         0,
//         D3DDECLUSAGE_DEPTH
//     };
//     static const D3DDECLUSAGE rast_usage[] =
//     {
//         D3DDECLUSAGE_POSITION,
//         D3DDECLUSAGE_FOG,
//         D3DDECLUSAGE_PSIZE
//     };
//     uint32_t reg_type, usage, index, version_token;
//     unsigned int major, minor, i = 0, j;
//     BOOL is_ps, has_dcl, depth = 0;
//     BYTE colors = 0, rastout = 0;
//     WORD texcoords = 0;
//
//     if (!byte_code)
//         return D3DERR_INVALIDCALL;
//
//     version_token = *byte_code;
//     if ((version_token & 0xffff0000) != 0xfffe0000 && (version_token & 0xffff0000) != 0xffff0000)
//         return D3DXERR_INVALIDDATA;
//
//     major = version_token >> 8 & 0xff;
//     minor = version_token & 0xff;
//     is_ps = version_token >> 16 == 0xffff;
//
//     TRACE("%s shader, version %u.%u.\n", is_ps ? "Pixel" : "Vertex", major, minor);
//     ++byte_code;
//
//     has_dcl = (!is_ps && (!output || major == 3)) || (is_ps && !output && major >= 2);
//
//     while (*byte_code != D3DSIO_END)
//     {
//         if (has_dcl && (*byte_code & 0xffff) == D3DSIO_DCL)
//         {
//             uint32_t usage_token = byte_code[1];
//             uint32_t reg = byte_code[2];
//
//             reg_type = ((reg & D3DSP_REGTYPE_MASK) >> D3DSP_REGTYPE_SHIFT)
//                     | ((reg & D3DSP_REGTYPE_MASK2) >> D3DSP_REGTYPE_SHIFT2);
//
//             if (is_ps && !output && major == 2)
//             {
//                 /* dcl with no explicit usage, look at the register. */
//                 reg_type = ((reg & D3DSP_REGTYPE_MASK) >> D3DSP_REGTYPE_SHIFT)
//                         | ((reg & D3DSP_REGTYPE_MASK2) >> D3DSP_REGTYPE_SHIFT2);
//                 index = reg & D3DSP_REGNUM_MASK;
//                 if (reg_type >= ARRAY_SIZE(regtype_usage))
//                 {
//                     WARN("Invalid register type %u.\n", reg_type);
//                     reg_type = 0;
//                 }
//                 usage = regtype_usage[reg_type];
//                 if (semantics)
//                 {
//                     semantics[i].Usage = usage;
//                     semantics[i].UsageIndex = index;
//                 }
//                 ++i;
//             }
//             else if ((!output && reg_type == D3DSPR_INPUT) || (output && reg_type == D3DSPR_OUTPUT))
//             {
//                 if (semantics)
//                 {
//                     semantics[i].Usage =
//                             (usage_token & D3DSP_DCL_USAGE_MASK) >> D3DSP_DCL_USAGE_SHIFT;
//                     semantics[i].UsageIndex =
//                             (usage_token & D3DSP_DCL_USAGEINDEX_MASK) >> D3DSP_DCL_USAGEINDEX_SHIFT;
//                 }
//                 ++i;
//             }
//             byte_code += 3;
//         }
//         else if (!has_dcl)
//         {
//             unsigned int len = get_instr_length(byte_code, major, minor) + 1;
//
//             switch (*byte_code & 0xffff)
//             {
//                 case D3DSIO_COMMENT:
//                 case D3DSIO_DEF:
//                 case D3DSIO_DEFB:
//                 case D3DSIO_DEFI:
//                     byte_code += len;
//                     break;
//                 default:
//                     ++byte_code;
//                     while (*byte_code & 0x80000000)
//                     {
//                         reg_type = ((*byte_code & D3DSP_REGTYPE_MASK) >> D3DSP_REGTYPE_SHIFT)
//                                 | ((*byte_code & D3DSP_REGTYPE_MASK2) >> D3DSP_REGTYPE_SHIFT2);
//                         index = *byte_code & D3DSP_REGNUM_MASK;
//
//                         if ((reg_type == D3DSPR_TEMP && is_ps && major == 1)
//                                 || (reg_type == D3DSPR_INPUT && is_ps)
//                                 || (reg_type == D3DSPR_TEXTURE && is_ps && !output)
//                                 || reg_type == D3DSPR_RASTOUT
//                                 || reg_type == D3DSPR_ATTROUT
//                                 || reg_type == D3DSPR_OUTPUT
//                                 || reg_type == D3DSPR_DEPTHOUT)
//                         {
//                             if (reg_type == D3DSPR_RASTOUT)
//                                 rastout |= 1u << index;
//                             else if (reg_type == D3DSPR_DEPTHOUT)
//                                 depth = TRUE;
//                             else if (reg_type == D3DSPR_TEXTURE || reg_type == D3DSPR_OUTPUT)
//                                 texcoords |= 1u << index;
//                             else
//                                 colors |= 1u << index;
//                         }
//                         ++byte_code;
//                     }
//             }
//         }
//         else
//         {
//             byte_code += get_instr_length(byte_code, major, minor) + 1;
//         }
//     }
//
//     if (!has_dcl)
//     {
//         i = j = 0;
//         while (texcoords)
//         {
//             if (texcoords & 1)
//             {
//                 if (semantics)
//                 {
//                     semantics[i].Usage = D3DDECLUSAGE_TEXCOORD;
//                     semantics[i].UsageIndex = j;
//                 }
//                 ++i;
//             }
//             texcoords >>= 1;
//             ++j;
//         }
//         j = 0;
//         while (colors)
//         {
//             if (colors & 1)
//             {
//                 if (semantics)
//                 {
//                     semantics[i].Usage = D3DDECLUSAGE_COLOR;
//                     semantics[i].UsageIndex = j;
//                 }
//                 ++i;
//             }
//             colors >>= 1;
//             ++j;
//         }
//         j = 0;
//         while (rastout)
//         {
//             if (rastout & 1)
//             {
//                 if (j >= ARRAY_SIZE(rast_usage))
//                 {
//                     WARN("Invalid RASTOUT register index.\n");
//                     usage = 0;
//                 }
//                 else
//                 {
//                     usage = rast_usage[j];
//                 }
//                 if (semantics)
//                 {
//                     semantics[i].Usage = usage;
//                     semantics[i].UsageIndex = 0;
//                 }
//                 ++i;
//             }
//             rastout >>= 1;
//             ++j;
//         }
//         if (depth)
//         {
//             if (semantics)
//             {
//                 semantics[i].Usage = D3DDECLUSAGE_DEPTH;
//                 semantics[i].UsageIndex = 0;
//             }
//             ++i;
//         }
//     }
//
//     if (count)
//         *count = i;
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXGetShaderInputSemantics(const DWORD *byte_code, D3DXSEMANTIC *semantics, UINT *count)
// {
//     TRACE("byte_code %p, semantics %p, count %p.\n", byte_code, semantics, count);
//
//     return get_shader_semantics(byte_code, semantics, count, FALSE);
// }
//
// HRESULT WINAPI D3DXGetShaderOutputSemantics(const DWORD *byte_code, D3DXSEMANTIC *semantics, UINT *count)
// {
//     TRACE("byte_code %p, semantics %p, count %p.\n", byte_code, semantics, count);
//
//     return get_shader_semantics(byte_code, semantics, count, TRUE);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
