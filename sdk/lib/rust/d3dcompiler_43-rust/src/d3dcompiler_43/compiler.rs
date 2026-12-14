use crate::d3dcompiler_43::blob::D3DCreateBlob;
use crate::d3dcompiler_43::bytecodewriter::SlDeleteShader;
use crate::d3dcompiler_43::bytecodewriter::shader_write_bytecode;
use crate::prelude::*;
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

static mut wpp_mutex_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut wpp_mutex,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut wpp_mutex_debug.ProcessLocksList,
            Blink: &raw mut wpp_mutex_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut wpp_mutex: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const wpp_mutex_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

pub const D3DXERR_INVALIDDATA: u32 = 0x88760b59;

pub struct d3dcompiler_include_from_file {
    pub ID3DInclude_iface: ID3DInclude,
    pub initial_filename: *const i8,
}
pub type Pd3dcompiler_include_from_file = *mut d3dcompiler_include_from_file;

pub static d3dcompiler_include_from_file_vtbl: ID3DIncludeVtbl = ID3DIncludeVtbl {
    Open: Some(d3dcompiler_include_from_file_open),
    Close: Some(d3dcompiler_include_from_file_close),
};

unsafe extern "C" fn hresult_from_vkd3d_result(vkd3d_result: i32) -> HRESULT {
    match vkd3d_result {
        VKD3D_OK => {
            return S_OK;
        }
        VKD3D_ERROR_INVALID_SHADER => {
            WARN!("Invalid shader bytecode.\n");
            // fall-through
            return E_FAIL;
        }
        VKD3D_ERROR => {
            return E_FAIL;
        }
        VKD3D_ERROR_OUT_OF_MEMORY => {
            return E_OUTOFMEMORY;
        }
        VKD3D_ERROR_INVALID_ARGUMENT => {
            return E_INVALIDARG;
        }
        VKD3D_ERROR_NOT_IMPLEMENTED => {
            return E_NOTIMPL;
        }
        _ => {
            FIXME!("Unhandled vkd3d result %d.\n", vkd3d_result);
            return E_FAIL;
        }
    }
}

unsafe extern "C" fn impl_from_ID3DInclude(iface: *mut ID3DInclude) -> *mut d3dcompiler_include_from_file {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3dcompiler_include_from_file, ID3DInclude_iface),
    ) as *mut d3dcompiler_include_from_file;
}
unsafe extern "system" fn d3dcompiler_include_from_file_open(iface: *mut ID3DInclude, include_type: D3D_INCLUDE_TYPE, filename: *const ::core::ffi::c_char, parent_data: *const ::core::ffi::c_void, data: *mut *const ::core::ffi::c_void, bytes: *mut UINT) -> HRESULT {
    let include: *mut d3dcompiler_include_from_file = impl_from_ID3DInclude(iface);
    let mut fullpath: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut current_dir: [::core::ffi::c_char; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut initial_dir: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut size: SIZE_T = 0;
    let mut file: HANDLE = ::core::ptr::null_mut();
    let mut read: ULONG = 0;
    let mut len: DWORD = 0;

    initial_dir = strrchr((*include).initial_filename, '\\' as ::core::ffi::c_int) as *const ::core::ffi::c_char;
    if !initial_dir.is_null() {
        len = (initial_dir.offset_from((*include).initial_filename) as i64 + 1 as i64) as DWORD;
        initial_dir = (*include).initial_filename;
    } else {
        len = GetCurrentDirectoryA(MAX_PATH, current_dir.as_mut_ptr() as LPSTR);
        if len == 0 || len >= MAX_PATH {
            return E_FAIL;
        }
        current_dir[len as usize] = '\\' as ::core::ffi::c_char;
        len += 1;
        initial_dir = current_dir.as_ptr();
    }
    fullpath = malloc(
        (len as size_t)
            .wrapping_add(strlen(filename))
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_char;
    if fullpath.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        fullpath as *mut ::core::ffi::c_void,
        initial_dir as *const ::core::ffi::c_void,
        len as size_t,
    );
    strcpy(fullpath.offset(len as isize), filename);

    file = CreateFileA(
        fullpath as LPCSTR,
        GENERIC_READ,
        FILE_SHARE_READ,
        0 as *mut _SECURITY_ATTRIBUTES,
        OPEN_EXISTING,
        0,
        0 as *mut ::core::ffi::c_void,
    );

    'error: {
        if file == INVALID_HANDLE_VALUE {
            break 'error;
        }

        TRACE!("Include file found at %s.\n", debugstr_a(fullpath));

        size = GetFileSize(file, ::core::ptr::null_mut()) as SIZE_T;
        if size == INVALID_FILE_SIZE as SIZE_T {
            break 'error;
        }
        buffer = malloc(size as size_t) as *mut ::core::ffi::c_char;
        if buffer.is_null() {
            break 'error;
        }
        if ReadFile(
            file,
            buffer as PVOID,
            size as DWORD,
            core::ptr::addr_of_mut!(read),
            ::core::ptr::null_mut(),
        ) == 0
            || read as SIZE_T != size
        {
            break 'error;
        }

        *bytes = size as UINT;
        *data = buffer as *const ::core::ffi::c_void;

        free(fullpath as *mut ::core::ffi::c_void);
        CloseHandle(file);
        return S_OK;
    }

    free(fullpath as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
    CloseHandle(file);
    WARN!("Returning E_FAIL.\n");
    return E_FAIL;
}

unsafe extern "system" fn d3dcompiler_include_from_file_close(iface: *mut ID3DInclude, data: *const core::ffi::c_void) -> HRESULT {
    free(data as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn get_line(ptr: *mut *const i8, end: *const i8) -> *const i8 {
    let mut p: *const i8;
    let mut q: *const i8;

    p = *ptr;
    if p >= end {
        return core::ptr::null();
    }

    q = memchr(p as *const core::ffi::c_void, '\n' as i32, end.offset_from(p) as usize) as *const i8;
    if q.is_null() {
        *ptr = end;
    } else {
        *ptr = q.offset(1 as isize);
    }

    return p;
}

unsafe extern "C" fn preprocess_shader(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D_SHADER_MACRO,
    mut include: *mut ID3DInclude,
    shader_blob: *mut *mut ID3DBlob,
    messages_blob: *mut *mut ID3DBlob,
) -> HRESULT {
    let mut include_from_file: d3dcompiler_include_from_file = d3dcompiler_include_from_file {
        ID3DInclude_iface: ID3DInclude {
            lpVtbl: core::ptr::null::<ID3DIncludeVtbl>(),
        },
        initial_filename: core::ptr::null::<core::ffi::c_char>(),
    };

    if include == D3D_COMPILE_STANDARD_FILE_INCLUDE as *mut ID3DInclude {
        include_from_file.ID3DInclude_iface.lpVtbl =
            core::ptr::addr_of!(d3dcompiler_include_from_file_vtbl) as *const ID3DIncludeVtbl;
        include_from_file.initial_filename = if !filename.is_null() {
            filename
        } else {
            b"\0".as_ptr() as *const core::ffi::c_char
        };
        include = core::ptr::addr_of_mut!(include_from_file.ID3DInclude_iface);
    }

    return vkd3d_D3DPreprocess(
        data,
        data_size,
        filename,
        defines,
        include,
        shader_blob,
        messages_blob,
    );
}

unsafe extern "C" fn assemble_shader(
    preproc_shader: *const ::core::ffi::c_char,
    shader_blob: *mut *mut ID3DBlob,
    error_messages: *mut *mut ID3DBlob,
) -> HRESULT {
    let mut shader: *mut bwriter_shader = core::ptr::null_mut();
    let mut messages: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut res: *mut uint32_t = core::ptr::null_mut();
    let mut size: uint32_t = 0;
    let mut buffer: *mut ID3DBlob = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut pos: *mut ::core::ffi::c_char = core::ptr::null_mut();

    shader = SlAssembleShader(preproc_shader, &raw mut messages);

    if !messages.is_null() {
        if !error_messages.is_null() {
            let preproc_messages: *const ::core::ffi::c_char =
                (if !(*error_messages).is_null() {
                    ID3D10Blob_GetBufferPointer(*error_messages)
                } else {
                    core::ptr::null_mut()
                }) as *const ::core::ffi::c_char;

            size = (strlen(messages) as usize)
                .wrapping_add(if !preproc_messages.is_null() {
                    strlen(preproc_messages) as usize
                } else {
                    0 as usize
                })
                .wrapping_add(1 as usize) as uint32_t;
            hr = D3DCreateBlob(size as SIZE_T, &raw mut buffer);
            if hr < 0 {
                free(messages as *mut ::core::ffi::c_void);
                if !shader.is_null() {
                    SlDeleteShader(shader);
                }
                return hr;
            }
            pos = ID3D10Blob_GetBufferPointer(buffer as *mut ID3D10Blob) as *mut ::core::ffi::c_char;
            if !preproc_messages.is_null() {
                CopyMemory!(
                    pos as *mut ::core::ffi::c_void,
                    preproc_messages as *const ::core::ffi::c_void,
                    (strlen(preproc_messages) as usize)
                        .wrapping_add(1 as usize),
                );
                pos = pos.offset(strlen(preproc_messages) as isize);
            }
            CopyMemory!(
                pos as *mut ::core::ffi::c_void,
                messages as *const ::core::ffi::c_void,
                (strlen(messages) as usize)
                    .wrapping_add(1 as usize),
            );

            if !(*error_messages).is_null() {
                ID3D10Blob_Release(*error_messages);
            }
            *error_messages = buffer;
        }
        free(messages as *mut ::core::ffi::c_void);
    }

    if shader.is_null() {
        ERR!("Asm reading failed\n");
        return (D3DXERR_INVALIDDATA) as HRESULT;
    }

    hr = shader_write_bytecode(shader, &raw mut res, &raw mut size);
    SlDeleteShader(shader);
    if hr < 0 {
        ERR!("Failed to write bytecode, hr %#lx.\n", hr);
        return (D3DXERR_INVALIDDATA) as HRESULT;
    }

    if !shader_blob.is_null() {
        hr = D3DCreateBlob(size as SIZE_T, &raw mut buffer);
        if hr < 0 {
            free(res as *mut ::core::ffi::c_void);
            return hr;
        }
        CopyMemory!(
            ID3D10Blob_GetBufferPointer(buffer as *mut ID3D10Blob),
            res as *const ::core::ffi::c_void,
            size as usize,
        );
        *shader_blob = buffer;
    }

    free(res as *mut ::core::ffi::c_void);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DAssemble(
    data: *const core::ffi::c_void,
    datasize: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D_SHADER_MACRO,
    include: *mut ID3DInclude,
    flags: UINT,
    shader: *mut *mut ID3DBlob,
    error_messages: *mut *mut ID3DBlob,
) -> HRESULT {
    let mut preproc_size: core::ffi::c_uint;
    let mut preproc_shader: *mut ID3DBlob = core::ptr::null_mut();
    let mut preproc_terminated: *mut core::ffi::c_char;
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!(wpp_mutex));

    /* TODO: flags */
    if flags != 0 {
        FIXME!("flags %x\n", flags);
    }

    if !shader.is_null() {
        *shader = core::ptr::null_mut();
    }

    hr = preprocess_shader(
        data,
        datasize,
        filename,
        defines,
        include,
        core::ptr::addr_of_mut!(preproc_shader),
        error_messages,
    );
    if hr >= 0 {
        preproc_size = ID3D10Blob_GetBufferSize(preproc_shader) as core::ffi::c_uint;
        preproc_terminated = malloc(
            (preproc_size + 1) as size_t,
        ) as *mut core::ffi::c_char;
        if !preproc_terminated.is_null() {
            memcpy(
                preproc_terminated as *mut core::ffi::c_void,
                ID3D10Blob_GetBufferPointer(preproc_shader),
                preproc_size as size_t,
            );
            ID3D10Blob_Release(preproc_shader);
            *preproc_terminated.offset(preproc_size as isize) = 0 as core::ffi::c_char;

            hr = assemble_shader(preproc_terminated, shader, error_messages);
            free(preproc_terminated as *mut core::ffi::c_void);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(wpp_mutex));
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DCompile2(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    filename: *const core::ffi::c_char,
    macros: *const D3D_SHADER_MACRO,
    mut include: *mut ID3DInclude,
    entry_point: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    flags: UINT,
    effect_flags: UINT,
    secondary_flags: UINT,
    secondary_data: *const core::ffi::c_void,
    secondary_data_size: SIZE_T,
    mut shader_blob: *mut *mut ID3DBlob,
    messages_blob: *mut *mut ID3DBlob,
) -> HRESULT {
    let mut include_from_file: d3dcompiler_include_from_file = core::mem::zeroed();
    let mut dummy_blob: *mut ID3DBlob = core::ptr::null_mut();
    let mut hr: HRESULT;

    if include == D3D_COMPILE_STANDARD_FILE_INCLUDE as *mut ID3DInclude {
        include_from_file.ID3DInclude_iface.lpVtbl = core::ptr::addr_of!(d3dcompiler_include_from_file_vtbl);
        include_from_file.initial_filename = if !filename.is_null() { filename } else { b"\0".as_ptr() as *const core::ffi::c_char };
        include = core::ptr::addr_of_mut!(include_from_file.ID3DInclude_iface);
    }

    if !shader_blob.is_null() {
        *shader_blob = core::ptr::null_mut();
    } else {
        shader_blob = core::ptr::addr_of_mut!(dummy_blob);
    }

    hr = vkd3d_D3DCompile2VKD3D(data, data_size, filename, macros, include, entry_point, profile, flags, effect_flags,
            secondary_flags, secondary_data, secondary_data_size, shader_blob, messages_blob, d3d_compiler_version());
    if hr >= 0 && shader_blob == core::ptr::addr_of_mut!(dummy_blob) {
        ID3D10Blob_Release(dummy_blob as *mut ID3D10Blob);
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DCompile(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D_SHADER_MACRO,
    include: *mut ID3DInclude,
    entrypoint: *const core::ffi::c_char,
    target: *const core::ffi::c_char,
    sflags: UINT,
    eflags: UINT,
    shader: *mut *mut ID3DBlob,
    error_messages: *mut *mut ID3DBlob,
) -> HRESULT {
    return D3DCompile2(
        data,
        data_size,
        filename,
        defines,
        include,
        entrypoint,
        target,
        sflags,
        eflags,
        0,
        core::ptr::null::<core::ffi::c_void>(),
        0,
        shader,
        error_messages,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DPreprocess(
    data: *const core::ffi::c_void,
    size: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D_SHADER_MACRO,
    include: *mut ID3DInclude,
    shader: *mut *mut ID3DBlob,
    error_messages: *mut *mut ID3DBlob,
) -> HRESULT {
    if data.is_null() || shader.is_null() {
        return E_INVALIDARG;
    }

    *shader = core::ptr::null_mut();

    return preprocess_shader(data, size, filename, defines, include, shader, error_messages);
}

#[no_mangle]
pub unsafe extern "system" fn D3DDisassemble(
    data: *const core::ffi::c_void,
    size: SIZE_T,
    flags: UINT,
    comments: *const core::ffi::c_char,
    disassembly: *mut *mut ID3DBlob,
) -> HRESULT {
    let mut compile_info: vkd3d_shader_compile_info = vkd3d_shader_compile_info {
        type_: VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        next: core::ptr::null::<core::ffi::c_void>(),
        source: vkd3d_shader_code {
            code: core::ptr::null::<core::ffi::c_void>(),
            size: 0,
        },
        source_type: VKD3D_SHADER_SOURCE_NONE,
        target_type: VKD3D_SHADER_TARGET_NONE,
        options: core::ptr::null::<vkd3d_shader_compile_option>(),
        option_count: 0,
        log_level: VKD3D_SHADER_LOG_NONE,
        source_name: core::ptr::null::<core::ffi::c_char>(),
    };
    let mut source_type: vkd3d_shader_source_type = VKD3D_SHADER_SOURCE_NONE;
    let mut asm_code: vkd3d_shader_code = vkd3d_shader_code {
        code: core::ptr::null::<core::ffi::c_void>(),
        size: 0,
    };
    let mut ptr: *const core::ffi::c_char = data as *const core::ffi::c_char;
    let mut messages: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    let mut hr: HRESULT = 0;
    let mut ret: core::ffi::c_int = 0;
    WINE_TRACE!("data %p, size %Iu, flags %#x, comments %p, disassembly %p.\n", data, size, flags, comments, disassembly);
    if flags != 0 {
        WINE_FIXME!("Ignoring flags %#x.\n", flags);
    }
    if !comments.is_null() {
        WINE_FIXME!("Ignoring comments %s.\n", debugstr_a(comments));
    }
    // C: `#if D3D_COMPILER_VERSION >= 46` -- a per-cell compile-time arm, a run-time test here.
    if d3d_compiler_version() >= 46 && size == 0 {
        return E_INVALIDARG;
    }
    if size >= 4 && read_u32(&raw mut ptr) == TAG_DXBC as uint32_t {
        source_type = VKD3D_SHADER_SOURCE_DXBC_TPF;
    } else {
        source_type = VKD3D_SHADER_SOURCE_D3D_BYTECODE;
    }
    compile_info.type_ = VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO;
    compile_info.next = core::ptr::null::<core::ffi::c_void>();
    compile_info.source.code = data;
    compile_info.source.size = size as size_t;
    compile_info.source_type = source_type;
    compile_info.target_type = VKD3D_SHADER_TARGET_D3D_ASM;
    compile_info.options = core::ptr::null::<vkd3d_shader_compile_option>();
    compile_info.option_count = 0 as core::ffi::c_uint;
    compile_info.log_level = VKD3D_SHADER_LOG_INFO;
    compile_info.source_name = core::ptr::null::<core::ffi::c_char>();
    ret = vkd3d_shader_compile(&raw mut compile_info, &raw mut asm_code, &raw mut messages);
    if ret != 0 {
        WINE_ERR!("Failed to disassemble shader, vkd3d result %d.\n", ret);
    }
    if !messages.is_null() {
        if *messages as core::ffi::c_int != 0
            && (__wine_dbch_d3dcompiler.flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_ERR as core::ffi::c_int
                != 0
                && __wine_dbg_get_channel_flags(&raw mut __wine_dbch_d3dcompiler)
                    as core::ffi::c_int
                    & (1 as core::ffi::c_int) << __WINE_DBCL_ERR as core::ffi::c_int
                    != 0)
        {
            let mut ptr_0: *const core::ffi::c_char = messages;
            let mut end: *const core::ffi::c_char = ptr_0.offset(strlen(ptr_0) as isize);
            let mut line: *const core::ffi::c_char = core::ptr::null::<core::ffi::c_char>();
            WINE_ERR!("Shader log:\n");
            loop {
                line = get_line(&raw mut ptr_0, end);
                if line.is_null() {
                    break;
                }
                WINE_ERR!("    %.*s", ptr_0.offset_from(line) as core::ffi::c_longlong as core::ffi::c_int, line);
            }
            WINE_ERR!("\n");
        }
        vkd3d_shader_free_messages(messages);
    }
    if ret != 0 {
        return hresult_from_vkd3d_result(ret);
    }
    hr = D3DCreateBlob(asm_code.size as SIZE_T, disassembly);
    if hr >= 0 {
        memcpy(
            ID3D10Blob_GetBufferPointer(*disassembly),
            asm_code.code,
            asm_code.size,
        );
    }
    vkd3d_shader_free_shader_code(&raw mut asm_code);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DCompileFromFile(filename: *const WCHAR, defines: *const D3D_SHADER_MACRO, include: *mut ID3DInclude, entrypoint: *const i8, target: *const i8, flags1: UINT, flags2: UINT, code: *mut *mut ID3DBlob, errors: *mut *mut ID3DBlob) -> HRESULT {
    let mut filename_a: [i8; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut source: *mut i8 = core::ptr::null_mut();
    let mut source_size: DWORD;
    let mut read_size: DWORD = 0;
    let mut file: HANDLE;
    let mut hr: HRESULT;

    file = CreateFileW(filename, GENERIC_READ, FILE_SHARE_READ, core::ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if file == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    source_size = GetFileSize(file, core::ptr::null_mut());
    if source_size == INVALID_FILE_SIZE {
        hr = HRESULT_FROM_WIN32!(GetLastError());
    } else {
        source = malloc(source_size as usize) as *mut i8;
        if source.is_null() {
            hr = E_OUTOFMEMORY;
        } else if ReadFile(file, source as *mut core::ffi::c_void, source_size, &mut read_size, core::ptr::null_mut()) == 0 || read_size != source_size {
            WARN!("Failed to read file contents.\n");
            hr = E_FAIL;
        } else {
            WideCharToMultiByte(CP_ACP, 0, filename, -(1), filename_a.as_mut_ptr(), core::mem::size_of::<[i8; (MAX_PATH) as _]>() as i32, core::ptr::null_mut(), core::ptr::null_mut());

            hr = D3DCompile(source as *const core::ffi::c_void, source_size as SIZE_T, filename_a.as_mut_ptr(), defines, include, entrypoint, target,
                flags1, flags2, code, errors);
        }
    }

    free(source as *mut core::ffi::c_void);
    CloseHandle(file);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DLoadModule(
    data: *const core::ffi::c_void,
    size: SIZE_T,
    module: *mut *mut ID3D11Module,
) -> HRESULT {
    FIXME!("data %p, size %Iu, module %p stub!\n", data, size, module);
    E_NOTIMPL
}
