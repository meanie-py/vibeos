use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct asyncdataloader {
    pub ID3DX10DataLoader_iface: ID3DX10DataLoader,
    pub u: asyncdataloader_u,
    pub data: *mut core::ffi::c_void,
    pub size: DWORD,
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

pub static memorydataloadervtbl: ID3DX10DataLoaderVtbl = ID3DX10DataLoaderVtbl {
    Load: Some(memorydataloader_Load),
    Decompress: Some(memorydataloader_Decompress),
    Destroy: Some(memorydataloader_Destroy),
};

pub static filedataloadervtbl: ID3DX10DataLoaderVtbl = ID3DX10DataLoaderVtbl {
    Load: Some(filedataloader_Load),
    Decompress: Some(filedataloader_Decompress),
    Destroy: Some(filedataloader_Destroy),
};

pub static resourcedataloadervtbl: ID3DX10DataLoaderVtbl = ID3DX10DataLoaderVtbl {
    Load: Some(resourcedataloader_Load),
    Decompress: Some(resourcedataloader_Decompress),
    Destroy: Some(resourcedataloader_Destroy),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct texture_info_processor {
    pub ID3DX10DataProcessor_iface: ID3DX10DataProcessor,
    pub info: *mut D3DX10_IMAGE_INFO,
}

pub static mut texture_info_processor_vtbl: ID3DX10DataProcessorVtbl = ID3DX10DataProcessorVtbl {
    Process: Some(texture_info_processor_Process),
    CreateDeviceObject: Some(texture_info_processor_CreateDeviceObject),
    Destroy: Some(texture_info_processor_Destroy),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct texture_processor {
    pub ID3DX10DataProcessor_iface: ID3DX10DataProcessor,
    pub device: *mut ID3D10Device,
    pub load_info: D3DX10_IMAGE_LOAD_INFO,
    pub resource_data: *mut D3D10_SUBRESOURCE_DATA,
}

pub static mut texture_processor_vtbl: ID3DX10DataProcessorVtbl = ID3DX10DataProcessorVtbl {
    Process: Some(texture_processor_Process),
    CreateDeviceObject: Some(texture_processor_CreateDeviceObject),
    Destroy: Some(texture_processor_Destroy),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_item {
    pub entry: list,
    pub loader: *mut ID3DX10DataLoader,
    pub processor: *mut ID3DX10DataProcessor,
    pub result: *mut HRESULT,
    pub object: *mut *mut core::ffi::c_void,
}

pub const THREAD_PUMP_EXITING: u32 = u32::MAX;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct thread_pump {
    pub ID3DX10ThreadPump_iface: ID3DX10ThreadPump,
    pub refcount: LONG,
    pub processing_count: LONG,
    pub io_lock: SRWLOCK,
    pub io_cv: CONDITION_VARIABLE,
    pub io_count: u32,
    pub io_queue: list,
    pub proc_lock: SRWLOCK,
    pub proc_cv: CONDITION_VARIABLE,
    pub proc_count: u32,
    pub proc_queue: list,
    pub device_lock: SRWLOCK,
    pub device_count: u32,
    pub device_queue: list,
    pub thread_count: u32,
    pub threads: [HANDLE; 1],
}

pub static thread_pump_vtbl: ID3DX10ThreadPumpVtbl = ID3DX10ThreadPumpVtbl {
    QueryInterface: Some(thread_pump_QueryInterface),
    AddRef: Some(thread_pump_AddRef),
    Release: Some(thread_pump_Release),
    AddWorkItem: Some(thread_pump_AddWorkItem),
    GetWorkItemCount: Some(thread_pump_GetWorkItemCount),
    WaitForAllItems: Some(thread_pump_WaitForAllItems),
    ProcessDeviceWorkItems: Some(thread_pump_ProcessDeviceWorkItems),
    PurgeAllItems: Some(thread_pump_PurgeAllItems),
    GetQueueStatus: Some(thread_pump_GetQueueStatus),
};
unsafe extern "C" fn impl_from_ID3DX10DataLoader(iface: *mut ID3DX10DataLoader) -> *mut asyncdataloader {
    return CONTAINING_RECORD!(iface, asyncdataloader, ID3DX10DataLoader_iface);
}
unsafe extern "system" fn memorydataloader_Load(iface: *mut ID3DX10DataLoader) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    S_OK
}

unsafe extern "system" fn memorydataloader_Decompress(
    iface: *mut ID3DX10DataLoader,
    data: *mut *mut core::ffi::c_void,
    size: *mut SIZE_T,
) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    *data = (*loader).data;
    *size = (*loader).size as SIZE_T;

    return S_OK;
}

unsafe extern "system" fn memorydataloader_Destroy(iface: *mut ID3DX10DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    free(loader as *mut core::ffi::c_void);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn load_file(path: *const WCHAR, data: *mut *mut ::core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut read_len: DWORD = 0;
    let mut file: HANDLE = core::ptr::null_mut();
    let mut ret: BOOL = 0;

    file = CreateFileW(path as LPCWSTR, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE,
            core::ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if file == INVALID_HANDLE_VALUE {
        return D3D10_ERROR_FILE_NOT_FOUND;
    }

    *size = GetFileSize(file, core::ptr::null_mut());
    *data = malloc(*size as usize);
    if (*data).is_null() {
        CloseHandle(file);
        return E_OUTOFMEMORY;
    }

    ret = ReadFile(file, *data, *size, &mut read_len, core::ptr::null_mut());
    CloseHandle(file);
    if ret == 0 || read_len != *size {
        WARN!("Failed to read file contents.\n");
        free(*data);
        return E_FAIL;
    }
    S_OK
}
unsafe extern "system" fn filedataloader_Load(iface: *mut ID3DX10DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    /* Always buffer file contents, even if Load() was already called. */
    hr = load_file((*loader).u.file.path, &mut data, &mut size);
    if hr < 0 {
        return hr;
    }

    free((*loader).data);
    (*loader).data = data;
    (*loader).size = size;

    return S_OK;
}

unsafe extern "system" fn filedataloader_Decompress(
    iface: *mut ID3DX10DataLoader,
    data: *mut *mut core::ffi::c_void,
    size: *mut SIZE_T,
) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    if (*loader).data.is_null() {
        return E_FAIL;
    }

    *data = (*loader).data;
    *size = (*loader).size as SIZE_T;

    return S_OK;
}
unsafe extern "system" fn filedataloader_Destroy(iface: *mut ID3DX10DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    free((*loader).u.file.path as *mut ::core::ffi::c_void);
    free((*loader).data);
    free(loader as *mut ::core::ffi::c_void);

    S_OK
}

unsafe extern "C" fn load_resource_initA(
    module: HMODULE,
    resource: *const i8,
    rsrc: *mut HRSRC,
) -> HRESULT {
    *rsrc = FindResourceA(module, resource as LPCSTR, RT_RCDATA as LPCSTR);
    if (*rsrc).is_null() {
        *rsrc = FindResourceA(module, resource as LPCSTR, RT_BITMAP as LPCSTR);
    }
    if (*rsrc).is_null() {
        WARN!("Failed to find resource.\n");
        return D3DX10_ERR_INVALID_DATA as HRESULT;
    }
    return S_OK as HRESULT;
}

unsafe extern "C" fn load_resource_initW(
    module: HMODULE,
    resource: *const WCHAR,
    rsrc: *mut HRSRC,
) -> HRESULT {
    *rsrc = FindResourceW(module, resource as LPCWSTR, RT_RCDATA as LPCWSTR);
    if (*rsrc).is_null() {
        *rsrc = FindResourceW(module, resource as LPCWSTR, RT_BITMAP as LPCWSTR);
    }
    if (*rsrc).is_null() {
        WARN!("Failed to find resource.\n");
        return D3DX10_ERR_INVALID_DATA;
    }
    return S_OK;
}

unsafe extern "C" fn load_resource(module: HMODULE, rsrc: HRSRC, data: *mut *mut core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut hglobal: HGLOBAL;
    *size = SizeofResource(module, rsrc);
    if *size == 0 {
        return D3DX10_ERR_INVALID_DATA;
    }
    hglobal = LoadResource(module, rsrc);
    if hglobal.is_null() {
        return D3DX10_ERR_INVALID_DATA;
    }
    *data = LockResource(hglobal);
    if (*data).is_null() {
        return D3DX10_ERR_INVALID_DATA;
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn load_resourceA(module: HMODULE, resource: *const ::core::ffi::c_char, data: *mut *mut ::core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut rsrc: HRSRC = core::mem::zeroed();

    hr = load_resource_initA(module, resource, &mut rsrc);
    if (hr < 0) {
        return hr;
    }
    return load_resource(module, rsrc, data, size);
}
#[no_mangle]
pub unsafe extern "C" fn load_resourceW(module: HMODULE, resource: *const WCHAR, data: *mut *mut ::core::ffi::c_void, size: *mut DWORD) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut rsrc: HRSRC = core::ptr::null_mut();
    hr = load_resource_initW(module, resource, core::ptr::addr_of_mut!(rsrc));
    if hr < 0 {
        return hr;
    }
    return load_resource(module, rsrc, data, size);
}
unsafe extern "system" fn resourcedataloader_Load(iface: *mut ID3DX10DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    if !(*loader).data.is_null() {
        return S_OK;
    }

    return load_resource((*loader).u.resource.module, (*loader).u.resource.rsrc,
            &raw mut (*loader).data, &raw mut (*loader).size);
}

unsafe extern "system" fn resourcedataloader_Decompress(iface: *mut ID3DX10DataLoader, data: *mut *mut core::ffi::c_void, size: *mut SIZE_T) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    if (*loader).data.is_null() {
        return E_FAIL;
    }

    *data = (*loader).data;
    *size = (*loader).size as SIZE_T;

    return S_OK;
}

unsafe extern "system" fn resourcedataloader_Destroy(iface: *mut ID3DX10DataLoader) -> HRESULT {
    let loader: *mut asyncdataloader = impl_from_ID3DX10DataLoader(iface);

    free(loader as *mut core::ffi::c_void);

    S_OK
}
unsafe extern "C" fn impl_from_ID3DX10DataProcessor(iface: *mut ID3DX10DataProcessor) -> *mut texture_info_processor {
    return CONTAINING_RECORD!(iface, texture_info_processor, ID3DX10DataProcessor_iface);
}

unsafe extern "system" fn texture_info_processor_Process(
    iface: *mut ID3DX10DataProcessor,
    data: *mut core::ffi::c_void,
    size: SIZE_T,
) -> HRESULT {
    let processor: *mut texture_info_processor = impl_from_ID3DX10DataProcessor(iface);

    return get_image_info(data, size, (*processor).info);
}
unsafe extern "system" fn texture_info_processor_CreateDeviceObject(
    iface: *mut ID3DX10DataProcessor,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("iface %p, object %p.\n", iface, object);
    S_OK
}
unsafe extern "system" fn texture_info_processor_Destroy(iface: *mut ID3DX10DataProcessor) -> HRESULT {
    let processor: *mut texture_info_processor = impl_from_ID3DX10DataProcessor(iface);

    free(processor as *mut core::ffi::c_void);
    return S_OK;
}

unsafe extern "C" fn texture_processor_from_ID3DX10DataProcessor(
    iface: *mut ID3DX10DataProcessor,
) -> *mut texture_processor {
    return CONTAINING_RECORD!(iface, texture_processor, ID3DX10DataProcessor_iface);
}

unsafe extern "system" fn texture_processor_Process(iface: *mut ID3DX10DataProcessor, data: *mut core::ffi::c_void, size: SIZE_T) -> HRESULT {
    let processor: *mut texture_processor = texture_processor_from_ID3DX10DataProcessor(iface);

    if !(*processor).resource_data.is_null() {
        WARN!("Called multiple times.\n");
        free((*processor).resource_data as *mut core::ffi::c_void);
        (*processor).resource_data = core::ptr::null_mut();
    }
    return load_texture_data(data, size, core::ptr::addr_of_mut!((*processor).load_info), core::ptr::addr_of_mut!((*processor).resource_data));
}
unsafe extern "system" fn texture_processor_CreateDeviceObject(
    iface: *mut ID3DX10DataProcessor,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let processor: *mut texture_processor = texture_processor_from_ID3DX10DataProcessor(iface);

    if (*processor).resource_data.is_null() {
        return E_FAIL;
    }

    return create_d3d_texture(
        (*processor).device,
        core::ptr::addr_of_mut!((*processor).load_info),
        (*processor).resource_data,
        object as *mut *mut ID3D10Resource,
    );
}

unsafe extern "system" fn texture_processor_Destroy(iface: *mut ID3DX10DataProcessor) -> HRESULT {
    let processor: *mut texture_processor = texture_processor_from_ID3DX10DataProcessor(iface);

    ID3D10Device_Release((*processor).device);
    free((*processor).resource_data as *mut core::ffi::c_void);
    free(processor as *mut core::ffi::c_void);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CompileFromMemory(
    data: *const i8,
    data_size: SIZE_T,
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    entry_point: *const i8,
    target: *const i8,
    sflags: UINT,
    eflags: UINT,
    pump: *mut ID3DX10ThreadPump,
    shader: *mut *mut ID3D10Blob,
    error_messages: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    if !pump.is_null() {
        FIXME!("Unimplemented ID3DX10ThreadPump handling.\n");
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
pub unsafe extern "system" fn D3DX10CreateEffectPoolFromFileA(
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const i8,
    hlslflags: UINT,
    fxflags: UINT,
    device: *mut ID3D10Device,
    pump: *mut ID3DX10ThreadPump,
    effectpool: *mut *mut ID3D10EffectPool,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("filename %s, defines %p, include %p, profile %s, hlslflags %#x, fxflags %#x, device %p, pump %p, effectpool %p, errors %p, hresult %p, stub!\n", debugstr_a(filename), defines, include, debugstr_a(profile), hlslflags, fxflags, device, pump, effectpool, errors, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectPoolFromFileW(
    filename: *const WCHAR,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const i8,
    hlslflags: UINT,
    fxflags: UINT,
    device: *mut ID3D10Device,
    pump: *mut ID3DX10ThreadPump,
    effectpool: *mut *mut ID3D10EffectPool,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("filename %s, defines %p, include %p, profile %s, hlslflags %#x, fxflags %#x, device %p, pump %p, effectpool %p, errors %p, hresult %p, stub!\n", debugstr_w(filename), defines, include, debugstr_a(profile), hlslflags, fxflags, device, pump, effectpool, errors, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncMemoryLoader(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    loader: *mut *mut ID3DX10DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader = core::ptr::null_mut();

    if data.is_null() || loader.is_null() {
        return E_FAIL;
    }

    object = calloc((1 as SIZE_T) as u32, (core::mem::size_of::<asyncdataloader>() as SIZE_T) as u32) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10DataLoader_iface.lpVtbl = &raw const memorydataloadervtbl as *const ID3DX10DataLoaderVtbl;
    (*object).data = data as *mut core::ffi::c_void;
    (*object).size = data_size as DWORD;

    *loader = &raw mut (*object).ID3DX10DataLoader_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncFileLoaderA(
    filename: *const core::ffi::c_char,
    loader: *mut *mut ID3DX10DataLoader,
) -> HRESULT {
    let mut filename_w: *mut WCHAR;
    let mut hr: HRESULT;
    let mut len: core::ffi::c_int;

    if filename.is_null() || loader.is_null() {
        return E_FAIL;
    }

    len = MultiByteToWideChar(CP_ACP, 0, filename as LPCSTR, -1, core::ptr::null_mut(), 0);
    filename_w = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    MultiByteToWideChar(CP_ACP, 0, filename as LPCSTR, -1, filename_w, len);

    hr = D3DX10CreateAsyncFileLoaderW(filename_w, loader);

    free(filename_w as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncFileLoaderW(
    filename: *const WCHAR,
    loader: *mut *mut ID3DX10DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader;

    if filename.is_null() || loader.is_null() {
        return E_FAIL;
    }

    object = calloc(1, (core::mem::size_of::<asyncdataloader>()) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10DataLoader_iface.lpVtbl = &raw const filedataloadervtbl as *const ID3DX10DataLoaderVtbl;
    (*object).u.file.path = malloc(
        ((lstrlenW(filename as LPCWSTR) + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if (*object).u.file.path.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    lstrcpyW((*object).u.file.path as LPWSTR, filename as LPCWSTR);
    (*object).data = core::ptr::null_mut();
    (*object).size = 0;

    *loader = &raw mut (*object).ID3DX10DataLoader_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncResourceLoaderA(
    module: HMODULE,
    resource: *const i8,
    loader: *mut *mut ID3DX10DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader;
    let mut rsrc: HRSRC = core::mem::zeroed();
    let mut hr: HRESULT;

    if loader.is_null() {
        return E_FAIL;
    }

    object = calloc(1, (core::mem::size_of::<asyncdataloader>()) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = load_resource_initA(module, resource, &mut rsrc);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    (*object).ID3DX10DataLoader_iface.lpVtbl = &resourcedataloadervtbl as *const _;
    (*object).u.resource.module = module;
    (*object).u.resource.rsrc = rsrc;
    (*object).data = core::ptr::null_mut();
    (*object).size = 0;

    *loader = &mut (*object).ID3DX10DataLoader_iface as *mut _;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncResourceLoaderW(
    module: HMODULE,
    resource: *const WCHAR,
    loader: *mut *mut ID3DX10DataLoader,
) -> HRESULT {
    let mut object: *mut asyncdataloader;
    let mut rsrc: HRSRC = core::mem::zeroed();
    let mut hr: HRESULT;

    if loader.is_null() {
        return E_FAIL;
    }

    object = calloc(1, (core::mem::size_of::<asyncdataloader>()) as _) as *mut asyncdataloader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = load_resource_initW(module, resource, &mut rsrc);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    (*object).ID3DX10DataLoader_iface.lpVtbl = &raw const resourcedataloadervtbl as *const ID3DX10DataLoaderVtbl;
    (*object).u.resource.module = module;
    (*object).u.resource.rsrc = rsrc;
    (*object).data = core::ptr::null_mut();
    (*object).size = 0;

    *loader = &raw mut (*object).ID3DX10DataLoader_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncTextureInfoProcessor(
    info: *mut D3DX10_IMAGE_INFO,
    processor: *mut *mut ID3DX10DataProcessor,
) -> HRESULT {
    let mut object: *mut texture_info_processor = core::ptr::null_mut::<texture_info_processor>();

    if processor.is_null() {
        return E_INVALIDARG;
    }

    object = malloc(core::mem::size_of::<texture_info_processor>() as size_t)
        as *mut texture_info_processor;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10DataProcessor_iface.lpVtbl = &raw mut texture_info_processor_vtbl;
    (*object).info = info;

    *processor = &raw mut (*object).ID3DX10DataProcessor_iface;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateAsyncTextureProcessor(
    device: *mut ID3D10Device,
    load_info: *mut D3DX10_IMAGE_LOAD_INFO,
    processor: *mut *mut ID3DX10DataProcessor,
) -> HRESULT {
    let mut object: *mut texture_processor;

    if device.is_null() || processor.is_null() {
        return E_INVALIDARG;
    }

    object = calloc(1, (core::mem::size_of::<texture_processor>()) as _) as *mut texture_processor;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10DataProcessor_iface.lpVtbl = core::ptr::addr_of!(texture_processor_vtbl);
    (*object).device = device;
    ID3D10Device_AddRef(device);
    init_load_info(load_info, core::ptr::addr_of_mut!((*object).load_info));

    *processor = core::ptr::addr_of_mut!((*object).ID3DX10DataProcessor_iface);
    return S_OK;
}

unsafe extern "C" fn work_item_free(work_item: *mut work_item, cancel: BOOL) {
    ID3DX10DataLoader_Destroy((*work_item).loader);
    ID3DX10DataProcessor_Destroy((*work_item).processor);
    if cancel != 0 && !(*work_item).result.is_null() {
        *(*work_item).result = S_FALSE;
    }
    free(work_item as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn impl_from_ID3DX10ThreadPump(iface: *mut ID3DX10ThreadPump) -> *mut thread_pump {
    CONTAINING_RECORD!(iface, thread_pump, ID3DX10ThreadPump_iface)
}

unsafe extern "system" fn thread_pump_QueryInterface(iface: *mut ID3DX10ThreadPump, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DX10ThreadPump))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID3DX10ThreadPump_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn thread_pump_AddRef(iface: *mut ID3DX10ThreadPump) -> ULONG {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*thread_pump).refcount as *mut LONG) as ULONG;

    return refcount;
}
unsafe extern "system" fn thread_pump_Release(iface: *mut ID3DX10ThreadPump) -> ULONG {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*thread_pump).refcount as *mut ::core::ffi::c_long) as ULONG;
    let mut item: *mut work_item = ::core::ptr::null_mut::<work_item>();
    let mut next: *mut work_item = ::core::ptr::null_mut::<work_item>();
    let mut list: list = list {
        next: ::core::ptr::null_mut::<list>(),
        prev: ::core::ptr::null_mut::<list>(),
    };
    let mut i: ::core::ffi::c_uint = 0;

    if refcount == 0 {
        AcquireSRWLockExclusive(&raw mut (*thread_pump).io_lock);
        (*thread_pump).io_count = THREAD_PUMP_EXITING;
        ReleaseSRWLockExclusive(&raw mut (*thread_pump).io_lock);
        WakeAllConditionVariable(&raw mut (*thread_pump).io_cv);

        AcquireSRWLockExclusive(&raw mut (*thread_pump).proc_lock);
        (*thread_pump).proc_count = THREAD_PUMP_EXITING;
        ReleaseSRWLockExclusive(&raw mut (*thread_pump).proc_lock);
        WakeAllConditionVariable(&raw mut (*thread_pump).proc_cv);

        AcquireSRWLockExclusive(&raw mut (*thread_pump).device_lock);
        (*thread_pump).device_count = THREAD_PUMP_EXITING;
        ReleaseSRWLockExclusive(&raw mut (*thread_pump).device_lock);

        i = 0 as ::core::ffi::c_uint;
        while i < (*thread_pump).thread_count {
            if (*(&raw mut (*thread_pump).threads as *mut HANDLE).offset(i as isize)).is_null() {
                i = i.wrapping_add(1);
                continue;
            }
            WaitForSingleObject(
                *(&raw mut (*thread_pump).threads as *mut HANDLE).offset(i as isize),
                INFINITE as u32,
            );
            CloseHandle(*(&raw mut (*thread_pump).threads as *mut HANDLE).offset(i as isize));
            i = i.wrapping_add(1);
        }

        list_init(&raw mut list);
        list_move_tail(&raw mut list, &raw mut (*thread_pump).io_queue);
        list_move_tail(&raw mut list, &raw mut (*thread_pump).proc_queue);
        list_move_tail(&raw mut list, &raw mut (*thread_pump).device_queue);
        item = (list.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(work_item, entry) as ::core::ffi::c_ulonglong as isize),
        ) as *mut work_item;
        next = ((*item).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(work_item, entry) as ::core::ffi::c_ulonglong as isize),
        ) as *mut work_item;
        while &raw mut (*item).entry != &raw mut list {
            list_remove(&raw mut (*item).entry);
            work_item_free(item, TRUE as BOOL);
            item = next;
            next = ((*item).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(work_item, entry) as ::core::ffi::c_ulonglong as isize),
            ) as *mut work_item;
        }

        free(thread_pump as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn thread_pump_AddWorkItem(
    iface: *mut ID3DX10ThreadPump,
    loader: *mut ID3DX10DataLoader,
    processor: *mut ID3DX10DataProcessor,
    result: *mut HRESULT,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let mut work_item: *mut work_item;

    work_item = malloc(core::mem::size_of::<work_item>()) as *mut work_item;
    if work_item.is_null() {
        return E_OUTOFMEMORY;
    }

    (*work_item).loader = loader;
    (*work_item).processor = processor;
    (*work_item).result = result;
    (*work_item).object = object;

    if !object.is_null() {
        *object = core::ptr::null_mut();
    }

    InterlockedIncrement(core::ptr::addr_of_mut!((*thread_pump).processing_count));
    AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));
    (*thread_pump).io_count = (*thread_pump).io_count.wrapping_add(1);
    list_add_tail(
        core::ptr::addr_of_mut!((*thread_pump).io_queue),
        core::ptr::addr_of_mut!((*work_item).entry),
    );
    ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));
    WakeConditionVariable(core::ptr::addr_of_mut!((*thread_pump).io_cv));
    return S_OK;
}
unsafe extern "system" fn thread_pump_GetWorkItemCount(iface: *mut ID3DX10ThreadPump) -> UINT {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let mut ret: UINT;

    AcquireSRWLockExclusive(&raw mut (*thread_pump).device_lock);
    ret = ((*thread_pump).processing_count as UINT).wrapping_add((*thread_pump).device_count);
    ReleaseSRWLockExclusive(&raw mut (*thread_pump).device_lock);
    return ret;
}
unsafe extern "system" fn thread_pump_WaitForAllItems(iface: *mut ID3DX10ThreadPump) -> HRESULT {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let mut hr: HRESULT;
    let mut v: LONG;

    loop {
        hr = ID3DX10ThreadPump_ProcessDeviceWorkItems(iface, UINT_MAX);
        if hr < 0 {
            return hr;
        }

        AcquireSRWLockExclusive(&raw mut (*thread_pump).device_lock);
        if (*thread_pump).device_count != 0 {
            ReleaseSRWLockExclusive(&raw mut (*thread_pump).device_lock);
            continue;
        }
        v = (*thread_pump).processing_count;
        ReleaseSRWLockExclusive(&raw mut (*thread_pump).device_lock);
        if v == 0 {
            break;
        }

        RtlWaitOnAddress(
            &raw mut (*thread_pump).processing_count as *const core::ffi::c_void,
            &raw mut v as *const core::ffi::c_void,
            core::mem::size_of::<LONG>() as SIZE_T,
            core::ptr::null(),
        );
    }

    S_OK
}
unsafe extern "system" fn thread_pump_ProcessDeviceWorkItems(
    iface: *mut ID3DX10ThreadPump,
    count: UINT,
) -> HRESULT {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let mut work_item: *mut work_item;
    let mut hr: HRESULT;
    let mut i: UINT;

    i = 0;
    while i < count {
        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
        if (*thread_pump).device_count == 0 {
            ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
            break;
        }

        (*thread_pump).device_count = (*thread_pump).device_count.wrapping_sub(1);
        work_item = (list_head(core::ptr::addr_of_mut!((*thread_pump).device_queue))
            as *mut u8)
            .sub(core::mem::offset_of!(work_item, entry)) as *mut work_item;
        list_remove(core::ptr::addr_of_mut!((*work_item).entry));
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));

        hr = ID3DX10DataProcessor_CreateDeviceObject((*work_item).processor, (*work_item).object);
        if !(*work_item).result.is_null() {
            *(*work_item).result = hr;
        }
        work_item_free(work_item, (FALSE) as BOOL);
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn purge_list(list: *mut list, count: *mut LONG) {
    let mut work_item: *mut work_item;
    while list_empty(list) == 0 {
        work_item = (list_head(list) as *mut u8)
            .offset(-(core::mem::offset_of!(work_item, entry) as isize))
            as *mut work_item;
        list_remove(core::ptr::addr_of_mut!((*work_item).entry));
        work_item_free(work_item, (TRUE) as BOOL);

        if !count.is_null() && InterlockedDecrement(count) == 0 {
            RtlWakeAddressAll(count as *const core::ffi::c_void);
        }
    }
}
unsafe extern "system" fn thread_pump_PurgeAllItems(iface: *mut ID3DX10ThreadPump) -> HRESULT {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);
    let mut v: LONG;

    loop {
        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));
        purge_list(core::ptr::addr_of_mut!((*thread_pump).io_queue), core::ptr::addr_of_mut!((*thread_pump).processing_count));
        (*thread_pump).io_count = 0;
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));

        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));
        purge_list(core::ptr::addr_of_mut!((*thread_pump).proc_queue), core::ptr::addr_of_mut!((*thread_pump).processing_count));
        (*thread_pump).proc_count = 0;
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));

        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
        purge_list(core::ptr::addr_of_mut!((*thread_pump).device_queue), core::ptr::null_mut());
        (*thread_pump).device_count = 0;
        v = (*thread_pump).processing_count;
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
        if v == 0 {
            break;
        }

        RtlWaitOnAddress((core::ptr::addr_of_mut!((*thread_pump).processing_count)).cast_const().cast(), core::ptr::addr_of_mut!(v) as *const core::ffi::c_void, (core::mem::size_of::<LONG>()) as SIZE_T, core::ptr::null());
    }

    S_OK
}

unsafe extern "system" fn thread_pump_GetQueueStatus(
    iface: *mut ID3DX10ThreadPump,
    io_queue: *mut UINT,
    process_queue: *mut UINT,
    device_queue: *mut UINT,
) -> HRESULT {
    let thread_pump: *mut thread_pump = impl_from_ID3DX10ThreadPump(iface);

    *io_queue = (*thread_pump).io_count;
    *process_queue = (*thread_pump).proc_count;
    *device_queue = (*thread_pump).device_count;
    return S_OK;
}

unsafe extern "system" fn io_thread(arg: *mut core::ffi::c_void) -> DWORD {
    let thread_pump: *mut thread_pump = arg as *mut thread_pump;
    let mut work_item: *mut work_item;
    let mut hr: HRESULT;

    loop {
        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));

        while (*thread_pump).io_count == 0 {
            SleepConditionVariableSRW(
                core::ptr::addr_of_mut!((*thread_pump).io_cv),
                core::ptr::addr_of_mut!((*thread_pump).io_lock),
                INFINITE,
                0,
            );
        }

        if (*thread_pump).io_count == THREAD_PUMP_EXITING {
            ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));
            return 0;
        }

        (*thread_pump).io_count = (*thread_pump).io_count.wrapping_sub(1);
        work_item = (list_head(core::ptr::addr_of_mut!((*thread_pump).io_queue)) as *mut u8)
            .offset(-(core::mem::offset_of!(work_item, entry) as isize))
            as *mut work_item;
        list_remove(core::ptr::addr_of_mut!((*work_item).entry));
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).io_lock));

        hr = ID3DX10DataLoader_Load((*work_item).loader);
        if hr < 0 {
            if !(*work_item).result.is_null() {
                *(*work_item).result = hr;
            }
            work_item_free(work_item, (FALSE) as BOOL);
            if InterlockedDecrement(core::ptr::addr_of_mut!((*thread_pump).processing_count)) == 0 {
                RtlWakeAddressAll(
                    core::ptr::addr_of!((*thread_pump).processing_count) as *const core::ffi::c_void,
                );
            }
            continue;
        }

        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));
        if (*thread_pump).proc_count == THREAD_PUMP_EXITING {
            ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));
            work_item_free(work_item, (TRUE) as BOOL);
            return 0;
        }

        list_add_tail(
            core::ptr::addr_of_mut!((*thread_pump).proc_queue),
            core::ptr::addr_of_mut!((*work_item).entry),
        );
        (*thread_pump).proc_count = (*thread_pump).proc_count.wrapping_add(1);
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));
        WakeConditionVariable(core::ptr::addr_of_mut!((*thread_pump).proc_cv));
    }
    #[allow(unreachable_code)]
    0
}

unsafe extern "system" fn proc_thread(arg: *mut core::ffi::c_void) -> DWORD {
    let thread_pump: *mut thread_pump = arg as *mut thread_pump;
    let mut work_item: *mut work_item;
    let mut size: SIZE_T = core::mem::zeroed();
    let mut data: *mut core::ffi::c_void = core::mem::zeroed();
    let mut hr: HRESULT;

    loop {
        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));

        while (*thread_pump).proc_count == 0 {
            SleepConditionVariableSRW(
                core::ptr::addr_of_mut!((*thread_pump).proc_cv),
                core::ptr::addr_of_mut!((*thread_pump).proc_lock),
                INFINITE,
                0,
            );
        }

        if (*thread_pump).proc_count == THREAD_PUMP_EXITING {
            ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));
            return 0;
        }

        (*thread_pump).proc_count = (*thread_pump).proc_count.wrapping_sub(1);
        work_item = (list_head(core::ptr::addr_of_mut!((*thread_pump).proc_queue))
            as *mut u8)
            .sub(core::mem::offset_of!(work_item, entry)) as *mut work_item;
        list_remove(core::ptr::addr_of_mut!((*work_item).entry));
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).proc_lock));

        hr = ID3DX10DataLoader_Decompress((*work_item).loader, &mut data, &mut size);
        if hr < 0 {
            if !(*work_item).result.is_null() {
                *(*work_item).result = hr;
            }
            work_item_free(work_item, (FALSE) as BOOL);
            if InterlockedDecrement(core::ptr::addr_of_mut!((*thread_pump).processing_count) as *mut _) == 0 {
                RtlWakeAddressAll(core::ptr::addr_of_mut!((*thread_pump).processing_count) as *const _);
            }
            continue;
        }

        if (*thread_pump).device_count == THREAD_PUMP_EXITING {
            work_item_free(work_item, (TRUE) as BOOL);
            return 0;
        }

        hr = ID3DX10DataProcessor_Process((*work_item).processor, data, size);
        if hr < 0 {
            if !(*work_item).result.is_null() {
                *(*work_item).result = hr;
            }
            work_item_free(work_item, (FALSE) as BOOL);
            if InterlockedDecrement(core::ptr::addr_of_mut!((*thread_pump).processing_count) as *mut _) == 0 {
                RtlWakeAddressAll(core::ptr::addr_of_mut!((*thread_pump).processing_count) as *const _);
            }
            continue;
        }

        AcquireSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
        if (*thread_pump).device_count == THREAD_PUMP_EXITING {
            ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
            work_item_free(work_item, (TRUE) as BOOL);
            return 0;
        }

        list_add_tail(
            core::ptr::addr_of_mut!((*thread_pump).device_queue),
            core::ptr::addr_of_mut!((*work_item).entry),
        );
        (*thread_pump).device_count = (*thread_pump).device_count.wrapping_add(1);
        InterlockedDecrement(core::ptr::addr_of_mut!((*thread_pump).processing_count) as *mut _);
        RtlWakeAddressAll(core::ptr::addr_of_mut!((*thread_pump).processing_count) as *const _);
        ReleaseSRWLockExclusive(core::ptr::addr_of_mut!((*thread_pump).device_lock));
    }
    #[allow(unreachable_code)]
    0
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateThreadPump(
    mut io_threads: UINT,
    mut proc_threads: UINT,
    mut pump: *mut *mut ID3DX10ThreadPump,
) -> HRESULT {
    let mut object: *mut thread_pump = core::ptr::null_mut();
    let mut i: u32;

    if io_threads >= 1024 || proc_threads >= 1024 {
        return E_FAIL;
    }

    if io_threads == 0 {
        io_threads = 1;
    }
    if proc_threads == 0 {
        let mut info: SYSTEM_INFO = core::mem::zeroed();
        GetSystemInfo(&mut info);
        proc_threads = info.dwNumberOfProcessors;
    }

    object = calloc(
        1,
        (FIELD_OFFSET!(thread_pump, threads[(io_threads + proc_threads) as usize])) as u32,
    ) as *mut thread_pump;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DX10ThreadPump_iface.lpVtbl = &thread_pump_vtbl as *const _;
    (*object).refcount = 1;
    InitializeSRWLock(core::ptr::addr_of_mut!((*object).io_lock));
    InitializeConditionVariable(core::ptr::addr_of_mut!((*object).io_cv));
    list_init(core::ptr::addr_of_mut!((*object).io_queue));
    InitializeSRWLock(core::ptr::addr_of_mut!((*object).proc_lock));
    InitializeConditionVariable(core::ptr::addr_of_mut!((*object).proc_cv));
    list_init(core::ptr::addr_of_mut!((*object).proc_queue));
    InitializeSRWLock(core::ptr::addr_of_mut!((*object).device_lock));
    list_init(core::ptr::addr_of_mut!((*object).device_queue));
    (*object).thread_count = io_threads + proc_threads;

    i = 0;
    while i < (*object).thread_count {
        // `threads` is the C's flexible `HANDLE threads[1]`, allocated for thread_count by the
        // FIELD_OFFSET above: index it through the pointer, as thread_pump_Release does, or
        // every thread past the first panics the bounds check.
        *(&raw mut (*object).threads as *mut HANDLE).add(i as usize) = CreateThread(
            core::ptr::null_mut(),
            0,
            if i < io_threads { Some(io_thread) } else { Some(proc_thread) },
            object as *mut _,
            0,
            core::ptr::null_mut(),
        );
        if (*(&raw mut (*object).threads as *mut HANDLE).add(i as usize)).is_null() {
            ID3DX10ThreadPump_Release(core::ptr::addr_of_mut!((*object).ID3DX10ThreadPump_iface));
            return E_FAIL;
        }
        i += 1;
    }

    *pump = core::ptr::addr_of_mut!((*object).ID3DX10ThreadPump_iface);
    S_OK
}
