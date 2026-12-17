use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct asyncdataloader {
    pub ID3DX11DataLoader_iface: ID3DX11DataLoader,
    pub u: asyncdataloader_u,
    pub data: *mut core::ffi::c_void,
    pub size: SIZE_T,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union asyncdataloader_u {
    pub file: asyncdataloader_u_file,
    pub resource: asyncdataloader_u_resource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct asyncdataloader_u_file {
    pub path: *mut WCHAR,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct asyncdataloader_u_resource {
    pub module: HMODULE,
    pub rsrc: HRSRC,
}

pub type Pasyncdataloader = *mut asyncdataloader;

unsafe extern "C" fn impl_from_ID3DX11DataLoader(iface: *mut ID3DX11DataLoader) -> *mut asyncdataloader {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(asyncdataloader, ID3DX11DataLoader_iface),
    ) as *mut asyncdataloader;
}
unsafe extern "system" fn memorydataloader_Load(iface: *mut ID3DX11DataLoader) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    S_OK
}

unsafe extern "system" fn memorydataloader_Decompress(
    iface: *mut ID3DX11DataLoader,
    data: *mut *mut core::ffi::c_void,
    size: *mut SIZE_T,
) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);

    *data = (*loader).data;
    *size = (*loader).size;

    S_OK
}

unsafe extern "system" fn memorydataloader_Destroy(iface: *mut ID3DX11DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);

    free(loader as *mut core::ffi::c_void);
    S_OK
}
unsafe extern "system" fn filedataloader_Load(iface: *mut ID3DX11DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);
    let mut size: DWORD;
    let mut read_len: DWORD = 0;
    let mut file: HANDLE;
    let mut data: *mut core::ffi::c_void;
    let mut ret: BOOL;

    /* Always buffer file contents, even if Load() was already called. */
    file = CreateFileW(
        (*loader).u.file.path,
        GENERIC_READ,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        return D3D11_ERROR_FILE_NOT_FOUND;
    }

    size = GetFileSize(file, core::ptr::null_mut());
    data = malloc(size as usize);
    if data.is_null() {
        CloseHandle(file);
        return E_OUTOFMEMORY;
    }

    ret = ReadFile(
        file,
        data,
        size,
        &mut read_len,
        core::ptr::null_mut(),
    );
    CloseHandle(file);
    if ret == 0 {
        ERR!("Failed to read file contents.\n");
        free(data);
        return E_FAIL;
    }

    free((*loader).data);
    (*loader).data = data;
    (*loader).size = size as SIZE_T;

    return S_OK;
}

unsafe extern "system" fn filedataloader_Decompress(iface: *mut ID3DX11DataLoader, data: *mut *mut core::ffi::c_void, size: *mut SIZE_T) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);

    if (*loader).data.is_null() {
        return E_FAIL;
    }

    *data = (*loader).data;
    *size = (*loader).size;

    return S_OK;
}

unsafe extern "system" fn filedataloader_Destroy(iface: *mut ID3DX11DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);

    WINE_TRACE!("iface %p.\n", iface);

    free((*loader).u.file.path as *mut ::core::ffi::c_void);
    free((*loader).data);
    free(loader as *mut ::core::ffi::c_void);

    return S_OK;
}

unsafe extern "system" fn resourcedataloader_Load(iface: *mut ID3DX11DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);
    let mut hglobal: HGLOBAL;

    if !(*loader).data.is_null() {
        return S_OK;
    }

    hglobal = LoadResource((*loader).u.resource.module, (*loader).u.resource.rsrc);
    if hglobal.is_null() {
        ERR!("Failed to load resource.\n");
        return E_FAIL;
    }

    (*loader).data = LockResource(hglobal);
    (*loader).size = SizeofResource((*loader).u.resource.module, (*loader).u.resource.rsrc) as SIZE_T;

    return S_OK;
}
unsafe extern "system" fn resourcedataloader_Decompress(iface: *mut ID3DX11DataLoader, data: *mut *mut core::ffi::c_void, size: *mut SIZE_T) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);

    if (*loader).data.is_null() {
        return E_FAIL;
    }

    *data = (*loader).data;
    *size = (*loader).size;

    return S_OK;
}

unsafe extern "system" fn resourcedataloader_Destroy(iface: *mut ID3DX11DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX11DataLoader(iface);

    free(loader as *mut core::ffi::c_void);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CompileFromMemory(
    data: *const i8,
    data_size: SIZE_T,
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    entry_point: *const i8,
    target: *const i8,
    sflags: UINT,
    eflags: UINT,
    pump: *mut ID3DX11ThreadPump,
    shader: *mut *mut ID3D10Blob,
    error_messages: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    if !pump.is_null() {
        FIXME!("Unimplemented ID3DX11ThreadPump handling.\n");
    }

    return D3DCompile(
        (data).cast(),
        data_size,
        filename,
        defines,
        include,
        entry_point,
        target,
        sflags,
        eflags,
        shader,
        error_messages,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CompileFromFileA(
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    entry_point: *const i8,
    target: *const i8,
    sflags: UINT,
    eflags: UINT,
    pump: *mut ID3DX11ThreadPump,
    shader: *mut *mut ID3D10Blob,
    error_messages: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut filename_w: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    MultiByteToWideChar(CP_ACP, 0, filename, -(1 as i32), filename_w.as_mut_ptr(), ARRAY_SIZE!(&filename_w) as i32);

    return D3DX11CompileFromFileW(filename_w.as_mut_ptr(), defines, include, entry_point, target,
            sflags, eflags, pump, shader, error_messages, hresult);
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CompileFromFileW(
    filename: *const WCHAR,
    defines: *const D3D10_SHADER_MACRO,
    mut include: *mut ID3D10Include,
    entry_point: *const i8,
    target: *const i8,
    sflags: UINT,
    eflags: UINT,
    pump: *mut ID3DX11ThreadPump,
    shader: *mut *mut ID3D10Blob,
    error_messages: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut hr: HRESULT;

    if !pump.is_null() {
        FIXME!("Unimplemented ID3DX11ThreadPump handling.\n");
    }

    if include.is_null() {
        include = D3D_COMPILE_STANDARD_FILE_INCLUDE as *mut ID3D10Include;
    }

    hr = D3DCompileFromFile(
        filename,
        defines,
        include,
        entry_point,
        target,
        sflags,
        eflags,
        shader,
        error_messages,
    );
    if !hresult.is_null() {
        *hresult = hr;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateAsyncMemoryLoader(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    loader: *mut *mut ID3DX11DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader = core::ptr::null_mut();

    if data.is_null() || loader.is_null() {
        return E_FAIL;
    }

    object = calloc((1 as size_t) as _, (core::mem::size_of::<asyncdataloader>() as size_t) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX11DataLoader_iface.lpVtbl = &raw const memorydataloadervtbl;
    (*object).data = data as *mut core::ffi::c_void;
    (*object).size = data_size;

    *loader = &raw mut (*object).ID3DX11DataLoader_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateAsyncFileLoaderA(
    filename: *const i8,
    loader: *mut *mut ID3DX11DataLoader,
) -> HRESULT {
    let mut filename_w: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut len: i32;

    if filename.is_null() || loader.is_null() {
        return E_FAIL;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        filename as LPCSTR,
        -(1 as i32),
        core::ptr::null_mut(),
        0,
    );
    filename_w = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    MultiByteToWideChar(
        CP_ACP,
        0,
        filename as LPCSTR,
        -(1 as i32),
        filename_w as LPWSTR,
        len,
    );

    hr = D3DX11CreateAsyncFileLoaderW(filename_w, loader);

    free(filename_w as *mut core::ffi::c_void);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateAsyncFileLoaderW(
    filename: *const WCHAR,
    loader: *mut *mut ID3DX11DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader;

    if filename.is_null() || loader.is_null() {
        return E_FAIL;
    }

    object = calloc(1, (core::mem::size_of::<asyncdataloader>()) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX11DataLoader_iface.lpVtbl = &raw const filedataloadervtbl;
    (*object).u.file.path = malloc(
        ((lstrlenW(filename) + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if (*object).u.file.path.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    lstrcpyW((*object).u.file.path as LPWSTR, filename as LPCWSTR);
    (*object).data = core::ptr::null_mut();
    (*object).size = 0;

    *loader = &raw mut (*object).ID3DX11DataLoader_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateAsyncResourceLoaderA(
    module: HMODULE,
    resource: *const i8,
    loader: *mut *mut ID3DX11DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader = core::ptr::null_mut();
    let mut rsrc: HRSRC;

    if loader.is_null() {
        return E_FAIL;
    }

    object = calloc(1, (core::mem::size_of::<asyncdataloader>()) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    rsrc = FindResourceA(module, resource as LPCSTR, RT_RCDATA as LPCSTR);
    if rsrc.is_null() {
        WARN!("Failed to find resource.\n");
        free(object as *mut core::ffi::c_void);
        return D3DX11_ERR_INVALID_DATA;
    }

    (*object).ID3DX11DataLoader_iface.lpVtbl = &raw const resourcedataloadervtbl;
    (*object).u.resource.module = module;
    (*object).u.resource.rsrc = rsrc;
    (*object).data = core::ptr::null_mut();
    (*object).size = 0;

    *loader = &raw mut (*object).ID3DX11DataLoader_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateAsyncResourceLoaderW(
    module: HMODULE,
    resource: *const WCHAR,
    loader: *mut *mut ID3DX11DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader;
    let mut rsrc: HRSRC;

    if loader.is_null() {
        return E_FAIL;
    }

    object = calloc(1, (core::mem::size_of::<asyncdataloader>()) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    rsrc = FindResourceW(module, resource as LPCWSTR, RT_RCDATA as LPCWSTR);
    if rsrc.is_null() {
        WARN!("Failed to find resource.\n");
        free(object as *mut core::ffi::c_void);
        return D3DX11_ERR_INVALID_DATA;
    }

    (*object).ID3DX11DataLoader_iface.lpVtbl = &raw const resourcedataloadervtbl;
    (*object).u.resource.module = module;
    (*object).u.resource.rsrc = rsrc;
    (*object).data = core::ptr::null_mut();
    (*object).size = 0;

    *loader = &raw mut (*object).ID3DX11DataLoader_iface;

    return S_OK;
}

// COM vtable tables — generated from async.c by vtbl_gen.py
/// async.c:79 `static const ID3DX11DataLoaderVtbl memorydataloadervtbl`  (slot order: rust:types_amd64.rs)
pub static memorydataloadervtbl: ID3DX11DataLoaderVtbl = ID3DX11DataLoaderVtbl {
    Load: Some(memorydataloader_Load),
    Decompress: Some(memorydataloader_Decompress),
    Destroy: Some(memorydataloader_Destroy),
};

/// async.c:154 `static const ID3DX11DataLoaderVtbl filedataloadervtbl`  (slot order: rust:types_amd64.rs)
pub static filedataloadervtbl: ID3DX11DataLoaderVtbl = ID3DX11DataLoaderVtbl {
    Load: Some(filedataloader_Load),
    Decompress: Some(filedataloader_Decompress),
    Destroy: Some(filedataloader_Destroy),
};

/// async.c:210 `static const ID3DX11DataLoaderVtbl resourcedataloadervtbl`  (slot order: rust:types_amd64.rs)
pub static resourcedataloadervtbl: ID3DX11DataLoaderVtbl = ID3DX11DataLoaderVtbl {
    Load: Some(resourcedataloader_Load),
    Decompress: Some(resourcedataloader_Decompress),
    Destroy: Some(resourcedataloader_Destroy),
};
