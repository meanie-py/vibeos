use crate::dxgi::device::dxgi_device_init;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut dxgi_main: dxgi_main = dxgi_main {
    d3d10core: ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__,
    device_layers: ::core::ptr::null::<dxgi_device_layer>() as *mut dxgi_device_layer,
    layer_count: 0,
};

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dxgi_main {
    pub d3d10core: HMODULE,
    pub device_layers: *mut dxgi_device_layer,
    pub layer_count: UINT,
}

// DXGI_INIT_GUID: empty object-like define (GUID-definition switch), no Rust item emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(dxgi): debug-channel definition macro, handled by the crate's DPRINT/ERR/WARN macros.

unsafe extern "C" fn dxgi_main_cleanup() {
    free(dxgi_main.device_layers as *mut core::ffi::c_void);
    FreeLibrary(dxgi_main.d3d10core);
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(inst: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(inst as HMODULE);
        }
        DLL_PROCESS_DETACH => {
            if reserved.is_null() {
                dxgi_main_cleanup();
            }
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CreateDXGIFactory2(flags: UINT, iid: REFIID, factory: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("flags %#x, iid %s, factory %p.\n", flags, debugstr_guid(iid), factory);

    if flags != 0 {
        FIXME!("Ignoring flags %#x.\n", flags);
    }

    return dxgi_factory_create(iid, factory, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn CreateDXGIFactory1(iid: REFIID, factory: *mut *mut core::ffi::c_void) -> HRESULT {
    WINE_TRACE!("iid %s, factory %p.\n", debugstr_guid(iid as *const _GUID), factory);
    return dxgi_factory_create(iid, factory, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn CreateDXGIFactory(
    iid: *const IID,
    factory: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("iid %s, factory %p.\n", debugstr_guid(iid as *const _GUID), factory);
    return dxgi_factory_create(iid, factory, (FALSE) as BOOL);
}

unsafe extern "C" fn get_layer(
    mut id: dxgi_device_layer_id,
    mut layer: *mut dxgi_device_layer,
) -> BOOL {
    let mut i: UINT = 0;

    wined3d_mutex_lock();

    i = 0 as UINT;
    while i < dxgi_main.layer_count {
        if (*dxgi_main.device_layers.offset(i as isize)).id as ::core::ffi::c_uint
            == id as ::core::ffi::c_uint
        {
            *layer = *dxgi_main.device_layers.offset(i as isize);
            wined3d_mutex_unlock();
            return TRUE as BOOL;
        }
        i = i.wrapping_add(1);
    }

    wined3d_mutex_unlock();
    return FALSE as BOOL;
}

unsafe extern "C" fn register_d3d10core_layers(d3d10core: HMODULE) -> HRESULT {
    wined3d_mutex_lock();

    if dxgi_main.d3d10core.is_null() {
        let mut hr: HRESULT;
        // WINAPI in the C: `extern "system"`.
        let mut d3d11core_register_layers: unsafe extern "system" fn() -> HRESULT;
        let mut mod_0: HMODULE = core::ptr::null_mut();
        let mut ret: BOOL;

        ret = GetModuleHandleExA(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS as DWORD,
            d3d10core as LPCSTR,
            core::ptr::addr_of_mut!(mod_0),
        );
        if ret == 0 {
            wined3d_mutex_unlock();
            return E_FAIL;
        }

        d3d11core_register_layers = core::mem::transmute::<
            *mut core::ffi::c_void,
            unsafe extern "system" fn() -> HRESULT,
        >(core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(
            GetProcAddress(mod_0 as HINSTANCE, b"D3D11CoreRegisterLayers\0".as_ptr() as LPCSTR),
        ));
        hr = d3d11core_register_layers();
        if hr < 0 {
            ERR!("Failed to register d3d11 layers, returning %#lx.\n", hr);
            FreeLibrary(mod_0);
            wined3d_mutex_unlock();
            return hr;
        }

        dxgi_main.d3d10core = mod_0;
    }

    wined3d_mutex_unlock();

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DXGID3D10CreateDevice(
    d3d10core: HMODULE,
    factory: *mut IDXGIFactory,
    adapter: *mut IDXGIAdapter,
    flags: UINT,
    feature_levels: *const D3D_FEATURE_LEVEL,
    level_count: UINT,
    device: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut get_size_args: layer_get_size_args = layer_get_size_args {
        unknown0: 0,
        unknown1: 0,
        unknown2: core::ptr::null_mut(),
        unknown3: core::ptr::null_mut(),
        adapter: core::ptr::null_mut(),
        interface_major: 0,
        interface_minor: 0,
        version_build: 0,
        version_revision: 0,
    };
    let mut d3d10_layer: dxgi_device_layer = dxgi_device_layer {
        id: 0 as dxgi_device_layer_id,
        init: None,
        get_size: None,
        create: None,
    };
    let mut dxgi_device: *mut dxgi_device = core::ptr::null_mut();
    let mut device_size: UINT;
    let mut count: DWORD;
    let mut hr: HRESULT;

    if flags & !(D3D11_CREATE_DEVICE_VIDEO_SUPPORT as UINT) != 0 {
        FIXME!(b"Ignoring flags %#x.\n\0".as_ptr() as PCHAR, flags);
    }

    if TRACE_ON!(__wine_dbch_dxgi) != 0 {
        dump_feature_levels(feature_levels, level_count);
    }

    hr = register_d3d10core_layers(d3d10core);
    if hr < 0 {
        ERR!(
            b"Failed to register d3d10core layers, returning %#lx.\n\0".as_ptr() as PCHAR,
            hr,
        );
        return hr;
    }

    if get_layer(DXGI_DEVICE_LAYER_D3D10_DEVICE, &mut d3d10_layer) == 0 {
        ERR!(b"Failed to get D3D10 device layer.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    count = 0;
    hr = d3d10_layer.init.unwrap_unchecked()(
        d3d10_layer.id,
        &mut count,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        WARN!(b"Failed to initialize D3D10 device layer.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    get_size_args.unknown0 = 0;
    get_size_args.unknown1 = 0;
    get_size_args.unknown2 = core::ptr::null_mut();
    get_size_args.unknown3 = core::ptr::null_mut();
    get_size_args.adapter = adapter;
    get_size_args.interface_major = 10;
    get_size_args.interface_minor = 1;
    get_size_args.version_build = 4;
    get_size_args.version_revision = 6000;

    device_size = d3d10_layer.get_size.unwrap_unchecked()(
        d3d10_layer.id,
        &mut get_size_args,
        0,
    );
    device_size = device_size.wrapping_add(core::mem::size_of::<dxgi_device>() as UINT);

    dxgi_device = calloc(1, device_size as usize)
        as *mut dxgi_device;
    if dxgi_device.is_null() {
        ERR!(b"Failed to allocate device memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    hr = dxgi_device_init(
        dxgi_device,
        &mut d3d10_layer,
        factory,
        adapter,
        flags,
        feature_levels,
        level_count,
    );
    if hr < 0 {
        WARN!(b"Failed to initialize device, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(dxgi_device as *mut core::ffi::c_void);
        *device = core::ptr::null_mut();
        return hr;
    }

    *device = core::ptr::addr_of_mut!((*dxgi_device).IWineDXGIDevice_iface) as *mut core::ffi::c_void;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DXGID3D10RegisterLayers(layers: *const dxgi_device_layer, layer_count: UINT) -> HRESULT {
    let mut i: UINT;
    let mut new_layers: *mut dxgi_device_layer;

    wined3d_mutex_lock();

    new_layers = realloc(
        dxgi_main.device_layers as *mut core::ffi::c_void,
        (dxgi_main.layer_count.wrapping_add(layer_count) as usize)
            .wrapping_mul(core::mem::size_of::<dxgi_device_layer>()),
    ) as *mut dxgi_device_layer;

    if new_layers.is_null() {
        wined3d_mutex_unlock();
        ERR!("Failed to allocate layer memory\n");
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < layer_count {
        let layer: *const dxgi_device_layer = layers.offset(i as isize);

        *new_layers.offset(dxgi_main.layer_count.wrapping_add(i) as isize) = *layer;
        i = i.wrapping_add(1);
    }

    dxgi_main.device_layers = new_layers;
    dxgi_main.layer_count = dxgi_main.layer_count.wrapping_add(layer_count);

    wined3d_mutex_unlock();

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DXGIGetDebugInterface1(
    flags: UINT,
    iid: REFIID,
    debug: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("flags %#x, iid %s, debug %p.\n", flags, debugstr_guid(iid), debug);
    WARN!("Returning DXGI_ERROR_SDK_COMPONENT_MISSING.\n");
    DXGI_ERROR_SDK_COMPONENT_MISSING
}
