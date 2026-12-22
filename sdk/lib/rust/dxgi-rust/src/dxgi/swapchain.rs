use crate::dxgi::factory::unsafe_impl_from_IDXGIFactory;
use crate::dxgi::output::unsafe_impl_from_IDXGIOutput;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d3d11_swapchain_wined3d_parent_ops: wined3d_parent_ops =
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d11_swapchain_wined3d_object_released,
        ),
    };

static mut d3d11_swapchain_state_parent_ops: wined3d_swapchain_state_parent_ops =
    wined3d_swapchain_state_parent_ops {
        windowed_state_changed: Some(
            d3d11_swapchain_windowed_state_changed
                as unsafe extern "C" fn(*mut wined3d_swapchain_state_parent, BOOL) -> (),
        ),
    };

static mut d3d12_swapchain_state_parent_ops: wined3d_swapchain_state_parent_ops =
    wined3d_swapchain_state_parent_ops {
        windowed_state_changed: Some(
            d3d12_swapchain_windowed_state_changed
                as unsafe extern "C" fn(*mut wined3d_swapchain_state_parent, BOOL) -> (),
        ),
    };

pub const INVALID_VK_IMAGE_INDEX: u32 = !0u32;


#[derive(Copy, Clone)]
#[repr(C)]
pub struct dxgi_vk_funcs {
    pub p_vkAcquireNextImageKHR: PFN_vkAcquireNextImageKHR,
    pub p_vkAllocateCommandBuffers: PFN_vkAllocateCommandBuffers,
    pub p_vkAllocateMemory: PFN_vkAllocateMemory,
    pub p_vkBeginCommandBuffer: PFN_vkBeginCommandBuffer,
    pub p_vkBindImageMemory: PFN_vkBindImageMemory,
    pub p_vkCmdBlitImage: PFN_vkCmdBlitImage,
    pub p_vkCmdPipelineBarrier: PFN_vkCmdPipelineBarrier,
    pub p_vkCreateCommandPool: PFN_vkCreateCommandPool,
    pub p_vkCreateFence: PFN_vkCreateFence,
    pub p_vkCreateImage: PFN_vkCreateImage,
    pub p_vkCreateSemaphore: PFN_vkCreateSemaphore,
    pub p_vkCreateSwapchainKHR: PFN_vkCreateSwapchainKHR,
    pub p_vkCreateWin32SurfaceKHR: PFN_vkCreateWin32SurfaceKHR,
    pub p_vkDestroyCommandPool: PFN_vkDestroyCommandPool,
    pub p_vkDestroyFence: PFN_vkDestroyFence,
    pub p_vkDestroyImage: PFN_vkDestroyImage,
    pub p_vkDestroySemaphore: PFN_vkDestroySemaphore,
    pub p_vkDestroySurfaceKHR: PFN_vkDestroySurfaceKHR,
    pub p_vkResetCommandBuffer: PFN_vkResetCommandBuffer,
    pub p_vkDestroySwapchainKHR: PFN_vkDestroySwapchainKHR,
    pub p_vkEndCommandBuffer: PFN_vkEndCommandBuffer,
    pub p_vkFreeMemory: PFN_vkFreeMemory,
    pub p_vkGetImageMemoryRequirements: PFN_vkGetImageMemoryRequirements,
    pub p_vkGetInstanceProcAddr: PFN_vkGetInstanceProcAddr,
    pub p_vkGetPhysicalDeviceMemoryProperties: PFN_vkGetPhysicalDeviceMemoryProperties,
    pub p_vkGetPhysicalDeviceSurfaceCapabilitiesKHR: PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR,
    pub p_vkGetPhysicalDeviceSurfaceFormatsKHR: PFN_vkGetPhysicalDeviceSurfaceFormatsKHR,
    pub p_vkGetPhysicalDeviceSurfacePresentModesKHR: PFN_vkGetPhysicalDeviceSurfacePresentModesKHR,
    pub p_vkGetPhysicalDeviceSurfaceSupportKHR: PFN_vkGetPhysicalDeviceSurfaceSupportKHR,
    pub p_vkGetPhysicalDeviceWin32PresentationSupportKHR: PFN_vkGetPhysicalDeviceWin32PresentationSupportKHR,
    pub p_vkGetSwapchainImagesKHR: PFN_vkGetSwapchainImagesKHR,
    pub p_vkQueuePresentKHR: PFN_vkQueuePresentKHR,
    pub p_vkQueueSubmit: PFN_vkQueueSubmit,
    pub p_vkQueueWaitIdle: PFN_vkQueueWaitIdle,
    pub p_vkResetFences: PFN_vkResetFences,
    pub p_vkWaitForFences: PFN_vkWaitForFences,

    pub vulkan_module: *mut core::ffi::c_void,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3d12_swapchain {
    pub IDXGISwapChain4_iface: IDXGISwapChain4,
    pub refcount: LONG,
    pub private_store: wined3d_private_store,
    pub state: *mut wined3d_swapchain_state,
    pub state_parent: wined3d_swapchain_state_parent,
    pub vk_surface: VkSurfaceKHR,
    pub vk_fence: VkFence,
    pub vk_instance: VkInstance,
    pub vk_device: VkDevice,
    pub vk_physical_device: VkPhysicalDevice,
    pub worker_thread: HANDLE,
    pub worker_cs: CRITICAL_SECTION,
    pub worker_cv: CONDITION_VARIABLE,
    pub worker_running: bool,
    pub worker_ops: list,
    pub buffer_count: ::core::ffi::c_uint,
    pub vk_memory: VkDeviceMemory,
    pub vk_images: [VkImage; 16],
    pub buffers: [*mut ID3D12Resource; 16],
    pub current_buffer_index: ::core::ffi::c_uint,
    pub vk_format: VkFormat,
    pub vk_swapchain: VkSwapchainKHR,
    pub vk_cmd_pool: VkCommandPool,
    pub vk_swapchain_images: [VkImage; 16],
    pub vk_cmd_buffers: [VkCommandBuffer; 16],
    pub vk_semaphores: [VkSemaphore; 16],
    pub vk_swapchain_width: ::core::ffi::c_uint,
    pub vk_swapchain_height: ::core::ffi::c_uint,
    pub present_mode: VkPresentModeKHR,
    pub backend_desc: DXGI_SWAP_CHAIN_DESC1,
    pub present_fence: *mut ID3D12Fence,
    pub vk_image_index: uint32_t,
    pub vk_funcs: dxgi_vk_funcs,
    pub command_queue: *mut ID3D12CommandQueue,
    pub device: *mut ID3D12Device,
    pub factory: *mut IWineDXGIFactory,
    pub window: HWND,
    pub target: *mut IDXGIOutput,
    pub desc: DXGI_SWAP_CHAIN_DESC1,
    pub fullscreen_desc: DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
    pub in_set_fullscreen_state: LONG,
    pub frame_latency_semaphore: HANDLE,
    pub frame_number: uint64_t,
    pub frame_latency: uint32_t,
}

pub const D3D12_SWAPCHAIN_OP_PRESENT: i32 = 0;
pub const D3D12_SWAPCHAIN_OP_RESIZE_BUFFERS: i32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d12_swapchain_op_present {
    pub sync_interval: core::ffi::c_uint,
    pub vk_image: VkImage,
    pub frame_number: core::ffi::c_uint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d12_swapchain_op_resize_buffers {
    /* The resize buffers op takes ownership of the memory and
     * images used to back the previous ID3D12Resource
     * objects, so that they're only released once the worker
     * thread is done with them. */
    pub vk_memory: VkDeviceMemory,
    pub vk_images: [VkImage; (DXGI_MAX_SWAP_CHAIN_BUFFERS as _)],
    pub desc: DXGI_SWAP_CHAIN_DESC1,
}

/* Anonymous union member of struct d3d12_swapchain_op. */
#[repr(C)]
#[derive(Copy, Clone)]
pub union d3d12_swapchain_op_body {
    pub present: d3d12_swapchain_op_present,
    pub resize_buffers: d3d12_swapchain_op_resize_buffers,}

#[repr(C)]
pub struct d3d12_swapchain_op {
    pub entry: list,
    pub type_: i32,
    pub __bindgen_anon_1: d3d12_swapchain_op_body,
}
unsafe extern "C" fn dxgi_swap_effect_from_wined3d(mut swap_effect: wined3d_swap_effect) -> DXGI_SWAP_EFFECT {
    match swap_effect {
        WINED3D_SWAP_EFFECT_DISCARD => {
            return DXGI_SWAP_EFFECT_DISCARD;
        }
        WINED3D_SWAP_EFFECT_SEQUENTIAL => {
            return DXGI_SWAP_EFFECT_SEQUENTIAL;
        }
        WINED3D_SWAP_EFFECT_FLIP_DISCARD => {
            return DXGI_SWAP_EFFECT_FLIP_DISCARD;
        }
        WINED3D_SWAP_EFFECT_FLIP_SEQUENTIAL => {
            return DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
        }
        _ => {
            FIXME!("Invalid swap effect %#x.\n", swap_effect as ::core::ffi::c_uint);
            return DXGI_SWAP_EFFECT_DISCARD;
        }
    }
}

unsafe extern "C" fn dxgi_validate_flip_swap_effect_format(mut format: DXGI_FORMAT) -> BOOL {
    match format {
        DXGI_FORMAT_R16G16B16A16_FLOAT |
        DXGI_FORMAT_R10G10B10A2_UNORM |
        DXGI_FORMAT_R8G8B8A8_UNORM |
        DXGI_FORMAT_B8G8R8A8_UNORM => {
            return (TRUE) as BOOL;
        }
        _ => {
            WARN!("Invalid swapchain format %#x for flip presentation model.\n", format);
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_validate_swapchain_desc(desc: *const DXGI_SWAP_CHAIN_DESC1) -> BOOL {
    let mut min_buffer_count: ::core::ffi::c_uint = 0;

    match (*desc).SwapEffect {
        DXGI_SWAP_EFFECT_DISCARD | DXGI_SWAP_EFFECT_SEQUENTIAL => {
            min_buffer_count = 1;
        }
        DXGI_SWAP_EFFECT_FLIP_DISCARD | DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL => {
            min_buffer_count = 2;

            if (*desc).Format as ::core::ffi::c_uint != 0
                && dxgi_validate_flip_swap_effect_format((*desc).Format) == 0
            {
                return (FALSE) as BOOL;
            }

            if (*desc).SampleDesc.Count != 1 || (*desc).SampleDesc.Quality != 0 {
                WARN!(
                    "Invalid sample desc %u, %u for swap effect %#x.\n",
                    (*desc).SampleDesc.Count,
                    (*desc).SampleDesc.Quality,
                    (*desc).SwapEffect as ::core::ffi::c_uint
                );
                return (FALSE) as BOOL;
            }
        }
        _ => {
            WARN!(
                "Invalid swap effect %u used.\n",
                (*desc).SwapEffect as ::core::ffi::c_uint
            );
            return (FALSE) as BOOL;
        }
    }

    if (*desc).BufferCount < min_buffer_count || (*desc).BufferCount > DXGI_MAX_SWAP_CHAIN_BUFFERS {
        WARN!("BufferCount is %u.\n", (*desc).BufferCount);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_get_output_from_window(factory: *mut IWineDXGIFactory, window: HWND, dxgi_output: *mut *mut IDXGIOutput) -> HRESULT {
    let mut adapter_idx: u32 = 0;
    let mut output_idx: u32 = 0;
    let mut desc: DXGI_OUTPUT_DESC = core::mem::zeroed();
    let mut adapter: *mut IDXGIAdapter = core::ptr::null_mut();
    let mut output: *mut IDXGIOutput = core::ptr::null_mut();
    let mut monitor: HMONITOR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST as DWORD);
    if monitor.is_null() {
        WARN!("Failed to get monitor from window.\n");
        return DXGI_ERROR_INVALID_CALL;
    }

    adapter_idx = 0 as u32;
    loop {
        hr = IWineDXGIFactory_EnumAdapters(factory, adapter_idx as UINT, &mut adapter);
        if !(hr >= 0) {
            break;
        }
        output_idx = 0 as u32;
        loop {
            hr = IDXGIAdapter_EnumOutputs(adapter, output_idx as UINT, &mut output);
            if !(hr >= 0) {
                break;
            }
            hr = IDXGIOutput_GetDesc(output, &mut desc);
            if hr < 0 {
                WARN!("Adapter %u output %u: Failed to get output desc, hr %#lx.\n", adapter_idx, output_idx, hr);
                IDXGIOutput_Release(output);
            } else {
                if desc.Monitor == monitor {
                    *dxgi_output = output;
                    IDXGIAdapter_Release(adapter);
                    return S_OK;
                }
                IDXGIOutput_Release(output);
            }
            output_idx = output_idx.wrapping_add(1);
        }
        IDXGIAdapter_Release(adapter);
        adapter_idx = adapter_idx.wrapping_add(1);
    }

    if hr != DXGI_ERROR_NOT_FOUND {
        WARN!("Failed to enumerate outputs, hr %#lx.\n", hr);
    }

    WARN!("Output could not be found.\n");
    return DXGI_ERROR_NOT_FOUND;
}

unsafe extern "C" fn dxgi_swapchain_resize_target(
    state: *mut wined3d_swapchain_state,
    target_mode_desc: *const DXGI_MODE_DESC,
) -> HRESULT {
    let mut mode: wined3d_display_mode = core::mem::zeroed();

    if target_mode_desc.is_null() {
        WARN!("Invalid pointer.\n");
        return DXGI_ERROR_INVALID_CALL;
    }

    if (*target_mode_desc).Scaling as u64 != 0 {
        FIXME!("Ignoring scaling %#x.\n", (*target_mode_desc).Scaling as u32);
    }

    wined3d_display_mode_from_dxgi(core::ptr::addr_of_mut!(mode), target_mode_desc);

    return wined3d_swapchain_state_resize_target(state, core::ptr::addr_of_mut!(mode));
}

unsafe extern "C" fn d3d11_swapchain_get_hwnd(swapchain: *mut d3d11_swapchain) -> HWND {
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();
    wined3d_mutex_lock();
    wined3d_swapchain_get_desc((*swapchain).wined3d_swapchain, core::ptr::addr_of_mut!(wined3d_desc));
    wined3d_mutex_unlock();

    return wined3d_desc.device_window;
}

unsafe extern "C" fn d3d11_swapchain_from_IDXGISwapChain4(iface: *mut IDXGISwapChain4) -> *mut d3d11_swapchain {
    return ((iface as ULONG_PTR).wrapping_sub(core::mem::offset_of!(d3d11_swapchain, IDXGISwapChain4_iface) as ULONG_PTR)) as *mut d3d11_swapchain;
}
unsafe extern "system" fn d3d11_swapchain_QueryInterface(iface: *mut IDXGISwapChain4, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGIObject) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGIDeviceSubObject) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGISwapChain) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGISwapChain1) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGISwapChain2) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGISwapChain3) != false
        || IsEqualGUID!(riid, &raw const IID_IDXGISwapChain4) != false
    {
        IUnknown_AddRef((iface).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE\n\0".as_ptr() as *const i8,
        debugstr_guid(riid)
    );

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_swapchain_AddRef(iface: *mut IDXGISwapChain4) -> ULONG {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*swapchain).refcount)) as ULONG;

    if refcount == 1 {
        wined3d_swapchain_incref((*swapchain).wined3d_swapchain);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_swapchain_Release(iface: *mut IDXGISwapChain4) -> ULONG {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*swapchain).refcount)) as ULONG;

    if refcount == 0 {
        let device: *mut IWineDXGIDevice = (*swapchain).device;
        if !(*swapchain).target.is_null() {
            WARN!("Releasing fullscreen swapchain.\n");
            IDXGIOutput_Release((*swapchain).target);
        }
        IWineDXGIFactory_Release((*swapchain).factory);
        wined3d_swapchain_decref((*swapchain).wined3d_swapchain);
        IWineDXGIDevice_Release(device);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_swapchain_SetPrivateData(
    iface: *mut IDXGISwapChain4,
    guid: *const GUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    TRACE!(
        "iface %p, guid %s, data_size %u, data %p.\n",
        iface,
        debugstr_guid(guid),
        data_size,
        data
    );
    return dxgi_set_private_data(core::ptr::addr_of_mut!((*swapchain).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_swapchain_SetPrivateDataInterface(iface: *mut IDXGISwapChain4, guid: REFGUID, object: *const IUnknown) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);

    return dxgi_set_private_data_interface(core::ptr::addr_of_mut!((*swapchain).private_store), guid, object);
}

unsafe extern "system" fn d3d11_swapchain_GetPrivateData(
    mut iface: *mut IDXGISwapChain4,
    guid: *const GUID,
    mut data_size: *mut UINT,
    mut data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_get_private_data(&raw mut (*swapchain).private_store, guid, data_size, data);
}

unsafe extern "system" fn d3d11_swapchain_GetParent(iface: *mut IDXGISwapChain4, riid: REFIID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);

    return IWineDXGIFactory_QueryInterface((*swapchain).factory, riid, parent);
}

unsafe extern "system" fn d3d11_swapchain_GetDevice(
    iface: *mut IDXGISwapChain4,
    riid: *const IID,
    device: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, riid %s, device %p.\n", iface, debugstr_guid(riid as *const _GUID), device);
    return IWineDXGIDevice_QueryInterface((*swapchain).device, riid, device);
}

unsafe extern "C" fn d3d11_swapchain_present(swapchain: *mut d3d11_swapchain, sync_interval: core::ffi::c_uint, flags: core::ffi::c_uint) -> HRESULT {
    let mut hr: HRESULT;

    if sync_interval > 4 {
        WARN!(b"Invalid sync interval %u.\n\0".as_ptr() as PCHAR, sync_interval);
        return DXGI_ERROR_INVALID_CALL;
    }

    if flags & !(DXGI_PRESENT_TEST | DXGI_PRESENT_ALLOW_TEARING) != 0 {
        FIXME!(b"Unimplemented flags %#x.\n\0".as_ptr() as PCHAR, flags);
    }
    if flags & DXGI_PRESENT_TEST != 0 {
        if IsIconic(d3d11_swapchain_get_hwnd(swapchain)) != 0 {
            return DXGI_STATUS_OCCLUDED;
        }
        WARN!(b"Returning S_OK for DXGI_PRESENT_TEST.\n\0".as_ptr() as PCHAR);
        return S_OK;
    }

    hr = wined3d_swapchain_present(
        (*swapchain).wined3d_swapchain,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::null_mut(),
        sync_interval,
        0,
    );
    if hr == WINED3DOK_PRESENT_OCCLUDED {
        return DXGI_STATUS_OCCLUDED;
    }
    if hr >= 0 {
        InterlockedIncrement(core::ptr::addr_of_mut!((*swapchain).present_count) as *mut core::ffi::c_long);
    }
    hr
}
#[no_mangle]
pub unsafe extern "system" fn d3d11_swapchain_Present(iface: *mut IDXGISwapChain4, sync_interval: UINT, flags: UINT) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, sync_interval %u, flags %#x.\n", iface, sync_interval, flags);
    return d3d11_swapchain_present(
        swapchain,
        sync_interval as core::ffi::c_uint,
        flags as core::ffi::c_uint,
    );
}
unsafe extern "system" fn d3d11_swapchain_GetBuffer(
    mut iface: *mut IDXGISwapChain4,
    mut buffer_idx: UINT,
    riid: *const IID,
    mut surface: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut texture: *mut wined3d_texture = ::core::ptr::null_mut::<wined3d_texture>();
    let mut parent: *mut IUnknown = ::core::ptr::null_mut::<IUnknown>();
    let mut hr: HRESULT = 0;

    wined3d_mutex_lock();

    // Windows gives a D3D10/11 program only buffer 0 of a discard-model swap chain. Wine's C
    // hands out the others too, and its own test skips that check on Wine (dxgi.c
    // test_swapchain_parameters).
    if buffer_idx != 0 {
        let mut desc: wined3d_swapchain_desc = core::mem::zeroed();
        wined3d_swapchain_get_desc((*swapchain).wined3d_swapchain, &raw mut desc);
        if matches!(desc.swap_effect, WINED3D_SWAP_EFFECT_DISCARD | WINED3D_SWAP_EFFECT_FLIP_DISCARD) {
            wined3d_mutex_unlock();
            WARN!("Buffer %u of a discard swap chain is not accessible.\n", buffer_idx);
            return DXGI_ERROR_INVALID_CALL;
        }
    }

    texture = wined3d_swapchain_get_back_buffer((*swapchain).wined3d_swapchain, buffer_idx);
    if texture.is_null() {
        wined3d_mutex_unlock();
        return DXGI_ERROR_INVALID_CALL;
    }

    parent = wined3d_texture_get_parent(texture) as *mut IUnknown;
    hr = IUnknown_QueryInterface(parent, riid, surface);
    wined3d_mutex_unlock();

    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn d3d11_swapchain_SetFullscreenState(
    iface: *mut IDXGISwapChain4,
    fullscreen: BOOL,
    mut target: *mut IDXGIOutput,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut swapchain_desc: wined3d_swapchain_desc = core::mem::zeroed();
    let mut state: *mut wined3d_swapchain_state = core::ptr::null_mut();
    let mut dxgi_output: *mut dxgi_output = core::ptr::null_mut();
    let mut in_set_fullscreen_state: LONG = 0;
    let mut old_fs: BOOL = 0;
    let mut hr: HRESULT = 0;

    if fullscreen == 0 && !target.is_null() {
        WARN!(b"Invalid call.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return DXGI_ERROR_INVALID_CALL;
    }

    if fullscreen != 0 {
        let mut test_fullscreen_desc: DXGI_SWAP_CHAIN_FULLSCREEN_DESC = (*swapchain).fullscreen_desc;
        test_fullscreen_desc.Windowed = (FALSE as i32);
        if dxgi_validate_swapchain_fullscreen_desc(&raw mut test_fullscreen_desc) == 0 {
            return DXGI_ERROR_INVALID_CALL;
        }
    }

    if !target.is_null() {
        IDXGIOutput_AddRef(target);
    } else {
        hr = IDXGISwapChain4_GetContainingOutput(iface, &raw mut target);
        if hr < 0 {
            WARN!(b"Failed to get target output for swapchain, hr %#lx.\n\0".as_ptr() as *const ::core::ffi::c_char, hr);
            return hr;
        }
    }
    dxgi_output = unsafe_impl_from_IDXGIOutput(target);

    in_set_fullscreen_state = InterlockedExchange(
        &raw mut (*swapchain).in_set_fullscreen_state as *mut ::core::ffi::c_long,
        1 as ::core::ffi::c_long,
    ) as LONG;
    if in_set_fullscreen_state != 0 {
        WARN!(b"Nested invocation of SetFullscreenState.\n\0".as_ptr() as *const ::core::ffi::c_char);
        IDXGIOutput_Release(target);
        IDXGISwapChain4_GetFullscreenState(iface, &raw mut old_fs, core::ptr::null_mut());
        return if old_fs == fullscreen {
            S_OK
        } else {
            DXGI_STATUS_MODE_CHANGE_IN_PROGRESS
        };
    }

    'done: {
        wined3d_mutex_lock();
        state = wined3d_swapchain_get_state((*swapchain).wined3d_swapchain);
        wined3d_swapchain_get_desc((*swapchain).wined3d_swapchain, &raw mut swapchain_desc);
        swapchain_desc.output = (*dxgi_output).wined3d_output as *mut wined3d_output;
        swapchain_desc.windowed = (fullscreen == 0) as ::core::ffi::c_int as BOOL;
        hr = wined3d_swapchain_state_set_fullscreen(state, &raw mut swapchain_desc, core::ptr::null());
        if hr < 0 {
            IDXGIOutput_Release(target);
            hr = DXGI_ERROR_NOT_CURRENTLY_AVAILABLE;
            break 'done;
        }

        if fullscreen == 0 {
            IDXGIOutput_Release(target);
            target = core::ptr::null_mut();
        }

        if !(*swapchain).target.is_null() {
            IDXGIOutput_Release((*swapchain).target);
        }
        (*swapchain).target = target;
    }
    wined3d_mutex_unlock();
    InterlockedExchange(
        &raw mut (*swapchain).in_set_fullscreen_state as *mut ::core::ffi::c_long,
        0 as ::core::ffi::c_long,
    );
    return hr;
}

pub unsafe extern "system" fn d3d11_swapchain_GetFullscreenState(
    iface: *mut IDXGISwapChain4,
    fullscreen: *mut BOOL,
    target: *mut *mut IDXGIOutput,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut state: *mut wined3d_swapchain_state = core::ptr::null_mut();
    let mut windowed: BOOL = core::mem::zeroed();
    let mut hr: HRESULT;

    if !fullscreen.is_null() || !target.is_null() {
        wined3d_mutex_lock();
        state = wined3d_swapchain_get_state((*swapchain).wined3d_swapchain);
        windowed = wined3d_swapchain_state_is_windowed(state);
        wined3d_mutex_unlock();
    }

    if !fullscreen.is_null() {
        *fullscreen = (windowed == 0) as BOOL;
    }

    if !target.is_null() {
        if windowed == 0 {
            if (*swapchain).target.is_null()
                && {
                    hr = IDXGISwapChain4_GetContainingOutput(iface, core::ptr::addr_of_mut!((*swapchain).target));
                    hr < 0
                }
            {
                return hr;
            }

            *target = (*swapchain).target;
            IDXGIOutput_AddRef(*target);
        } else {
            *target = core::ptr::null_mut();
        }
    }

    S_OK
}

unsafe extern "system" fn d3d11_swapchain_GetDesc(
    iface: *mut IDXGISwapChain4,
    desc: *mut DXGI_SWAP_CHAIN_DESC,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();

    if desc.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    wined3d_swapchain_get_desc((*swapchain).wined3d_swapchain, &mut wined3d_desc);
    wined3d_mutex_unlock();

    (*desc).BufferDesc.Width = wined3d_desc.backbuffer_width as UINT;
    (*desc).BufferDesc.Height = wined3d_desc.backbuffer_height as UINT;
    (*desc).BufferDesc.RefreshRate.Numerator = wined3d_desc.refresh_rate as UINT;
    (*desc).BufferDesc.RefreshRate.Denominator = 1;
    (*desc).BufferDesc.Format = dxgi_format_from_wined3dformat(wined3d_desc.backbuffer_format);
    (*desc).BufferDesc.ScanlineOrdering = DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED;
    (*desc).BufferDesc.Scaling = DXGI_MODE_SCALING_UNSPECIFIED;
    dxgi_sample_desc_from_wined3d(
        &mut (*desc).SampleDesc,
        wined3d_desc.multisample_type,
        wined3d_desc.multisample_quality,
    );
    (*desc).BufferUsage = dxgi_usage_from_wined3d_bind_flags(wined3d_desc.backbuffer_bind_flags);
    (*desc).BufferCount = wined3d_desc.backbuffer_count as UINT;
    (*desc).OutputWindow = wined3d_desc.device_window;
    (*desc).Windowed = wined3d_desc.windowed;
    (*desc).SwapEffect = dxgi_swap_effect_from_wined3d(wined3d_desc.swap_effect);
    (*desc).Flags =
        dxgi_swapchain_flags_from_wined3d(wined3d_desc.flags as ::core::ffi::c_uint) as UINT;

    return S_OK;
}

pub unsafe extern "system" fn d3d11_swapchain_ResizeBuffers(
    iface: *mut IDXGISwapChain4,
    buffer_count: UINT,
    width: UINT,
    height: UINT,
    format: DXGI_FORMAT,
    flags: UINT,
) -> HRESULT {
    static supported_flags: UINT = DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH
            | DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE
            | DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();
    let mut texture: *mut wined3d_texture;
    let mut parent: *mut IUnknown;
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;

    if flags & !supported_flags != 0 {
        FIXME!(b"Ignoring flags %#x.\n\0".as_ptr() as PCHAR, flags & !supported_flags);
    }

    wined3d_mutex_lock();
    wined3d_swapchain_get_desc((*swapchain).wined3d_swapchain, &mut wined3d_desc);
    if ((wined3d_desc.flags & WINED3D_SWAPCHAIN_FRAME_LATENCY_WAITABLE_OBJECT) == 0)
        != ((flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT) == 0)
    {
        wined3d_mutex_unlock();
        return E_INVALIDARG;
    }
    i = 0;
    while i < wined3d_desc.backbuffer_count {
        texture = wined3d_swapchain_get_back_buffer((*swapchain).wined3d_swapchain, i);
        parent = wined3d_texture_get_parent(texture) as *mut IUnknown;
        IUnknown_AddRef(parent);
        if IUnknown_Release(parent) != 0 {
            wined3d_mutex_unlock();
            return DXGI_ERROR_INVALID_CALL;
        }
        i = i.wrapping_add(1);
    }
    if format as u32 != DXGI_FORMAT_UNKNOWN {
        wined3d_desc.backbuffer_format = wined3dformat_from_dxgi_format(format);
    }
    wined3d_desc.flags = wined3d_swapchain_flags_from_dxgi(flags) as u32;
    hr = wined3d_swapchain_resize_buffers(
        (*swapchain).wined3d_swapchain,
        buffer_count,
        width,
        height,
        wined3d_desc.backbuffer_format,
        wined3d_desc.multisample_type,
        wined3d_desc.multisample_quality,
        wined3d_desc.flags,
    );
    /* wined3d_swapchain_resize_buffers() may recreate swapchain textures.
     * We do not need to remove the reference to the wined3d swapchain from the
     * old d3d11 textures: we just validated above that they have 0 references,
     * and therefore they are not actually holding a reference to the wined3d
     * swapchain, and will not do anything with it when they are destroyed. */
    d3d11_swapchain_create_d3d11_textures(swapchain, (*swapchain).device, &mut wined3d_desc);
    wined3d_mutex_unlock();

    return hr;
}

unsafe extern "system" fn d3d11_swapchain_ResizeTarget(
    iface: *mut IDXGISwapChain4,
    target_mode_desc: *const DXGI_MODE_DESC,
) -> HRESULT {
    let mut swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut state: *mut wined3d_swapchain_state = core::ptr::null_mut();

    TRACE!("iface %p, target_mode_desc %p.\n", iface, target_mode_desc);

    state = wined3d_swapchain_get_state((*swapchain).wined3d_swapchain);

    return dxgi_swapchain_resize_target(state, target_mode_desc);
}

unsafe extern "system" fn d3d11_swapchain_GetContainingOutput(iface: *mut IDXGISwapChain4, output: *mut *mut IDXGIOutput) -> HRESULT {
    let mut swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut window: HWND = core::ptr::null_mut();

    WINE_TRACE!("iface %p, output %p.\n", iface, output);

    if !(*swapchain).target.is_null() {
        *output = (*swapchain).target;
        IDXGIOutput_AddRef(*output);
        return S_OK;
    }

    window = d3d11_swapchain_get_hwnd(swapchain);
    return dxgi_get_output_from_window((*swapchain).factory, window, output);
}
unsafe extern "system" fn d3d11_swapchain_GetFrameStatistics(
    iface: *mut IDXGISwapChain4,
    stats: *mut DXGI_FRAME_STATISTICS,
) -> HRESULT {
    FIXME!("iface %p, stats %p stub!\n", iface, stats);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_swapchain_GetLastPresentCount(iface: *mut IDXGISwapChain4, last_present_count: *mut UINT) -> HRESULT {
    let mut swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);

    *last_present_count = ((*swapchain).present_count) as u32;

    return S_OK;
}

unsafe extern "system" fn d3d11_swapchain_GetDesc1(
    iface: *mut IDXGISwapChain4,
    desc: *mut DXGI_SWAP_CHAIN_DESC1,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();

    TRACE!("iface %p, desc %p.\n", iface, desc);

    if desc.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    wined3d_swapchain_get_desc((*swapchain).wined3d_swapchain, &raw mut wined3d_desc);
    wined3d_mutex_unlock();

    FIXME!("Ignoring Stereo, Scaling and AlphaMode.\n");

    (*desc).Width = wined3d_desc.backbuffer_width as UINT;
    (*desc).Height = wined3d_desc.backbuffer_height as UINT;
    (*desc).Format = dxgi_format_from_wined3dformat(wined3d_desc.backbuffer_format);
    (*desc).Stereo = (FALSE as i32);
    dxgi_sample_desc_from_wined3d(
        &raw mut (*desc).SampleDesc,
        wined3d_desc.multisample_type,
        wined3d_desc.multisample_quality,
    );
    (*desc).BufferUsage = dxgi_usage_from_wined3d_bind_flags(wined3d_desc.backbuffer_bind_flags);
    (*desc).BufferCount = wined3d_desc.backbuffer_count as UINT;
    (*desc).Scaling = DXGI_SCALING_STRETCH;
    (*desc).SwapEffect = dxgi_swap_effect_from_wined3d(wined3d_desc.swap_effect);
    (*desc).AlphaMode = DXGI_ALPHA_MODE_IGNORE;
    (*desc).Flags = dxgi_swapchain_flags_from_wined3d(wined3d_desc.flags as core::ffi::c_uint) as UINT;

    return S_OK;
}
pub unsafe extern "system" fn d3d11_swapchain_GetFullscreenDesc(
    iface: *mut IDXGISwapChain4,
    desc: *mut DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let mut state: *mut wined3d_swapchain_state = core::ptr::null_mut();
    let mut windowed: BOOL;

    if desc.is_null() {
        WARN!(b"Invalid pointer.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    state = wined3d_swapchain_get_state((*swapchain).wined3d_swapchain);
    windowed = wined3d_swapchain_state_is_windowed(state);
    wined3d_mutex_unlock();

    *desc = (*swapchain).fullscreen_desc;
    (*desc).Windowed = windowed;

    return S_OK;
}

unsafe extern "system" fn d3d11_swapchain_GetHwnd(iface: *mut IDXGISwapChain4, hwnd: *mut HWND) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    if hwnd.is_null() {
        WARN!("Invalid pointer.\n");
        return DXGI_ERROR_INVALID_CALL;
    }
    *hwnd = d3d11_swapchain_get_hwnd(swapchain);
    return S_OK;
}
unsafe extern "system" fn d3d11_swapchain_GetCoreWindow(
    iface: *mut IDXGISwapChain4,
    iid: REFIID,
    core_window: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if !core_window.is_null() {
        *core_window = core::ptr::null_mut();
    }

    return DXGI_ERROR_INVALID_CALL;
}

unsafe extern "system" fn d3d11_swapchain_Present1(
    iface: *mut IDXGISwapChain4,
    sync_interval: UINT,
    flags: UINT,
    present_parameters: *const DXGI_PRESENT_PARAMETERS,
) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);

    if !present_parameters.is_null() {
        FIXME!("Ignored present parameters %p.\n", present_parameters);
    }

    return d3d11_swapchain_present(swapchain, sync_interval, flags);
}
unsafe extern "system" fn d3d11_swapchain_IsTemporaryMonoSupported(
    iface: *mut IDXGISwapChain4,
) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3d11_swapchain_GetRestrictToOutput(iface: *mut IDXGISwapChain4, output: *mut *mut IDXGIOutput) -> HRESULT {
    let _ = iface;
    if output.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    *output = core::ptr::null_mut();
    return E_NOTIMPL;
}
unsafe extern "system" fn d3d11_swapchain_SetBackgroundColor(
    iface: *mut IDXGISwapChain4,
    color: *const DXGI_RGBA,
) -> HRESULT {
    FIXME!("iface %p, color %p stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_GetBackgroundColor(
    iface: *mut IDXGISwapChain4,
    color: *mut DXGI_RGBA,
) -> HRESULT {
    FIXME!("iface %p, color %p stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_SetRotation(
    iface: *mut IDXGISwapChain4,
    rotation: DXGI_MODE_ROTATION,
) -> HRESULT {
    FIXME!("iface %p, rotation %#x stub!\n", iface, rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_GetRotation(
    iface: *mut IDXGISwapChain4,
    rotation: *mut DXGI_MODE_ROTATION,
) -> HRESULT {
    FIXME!("iface %p, rotation %p stub!\n", iface, rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_SetSourceSize(
    iface: *mut IDXGISwapChain4,
    width: UINT,
    height: UINT,
) -> HRESULT {
    FIXME!("iface %p, width %u, height %u stub!\n", iface, width, height);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_GetSourceSize(
    iface: *mut IDXGISwapChain4,
    width: *mut UINT,
    height: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, width %p, height %p stub!\n", iface, width, height);
    E_NOTIMPL
}
pub unsafe extern "system" fn d3d11_swapchain_SetMaximumFrameLatency(iface: *mut IDXGISwapChain4, max_latency: UINT) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let hr: HRESULT;

    wined3d_mutex_lock();
    hr = wined3d_swapchain_set_max_frame_latency((*swapchain).wined3d_swapchain, max_latency);
    wined3d_mutex_unlock();
    hr
}
pub unsafe extern "system" fn d3d11_swapchain_GetMaximumFrameLatency(iface: *mut IDXGISwapChain4, max_latency: *mut UINT) -> HRESULT {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);
    let hr: HRESULT;

    wined3d_mutex_lock();
    hr = wined3d_swapchain_get_max_frame_latency((*swapchain).wined3d_swapchain, max_latency);
    wined3d_mutex_unlock();
    hr
}
pub unsafe extern "system" fn d3d11_swapchain_GetFrameLatencyWaitableObject(iface: *mut IDXGISwapChain4) -> HANDLE {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_IDXGISwapChain4(iface);

    return wined3d_swapchain_get_frame_latency_waitable_object((*swapchain).wined3d_swapchain);
}
unsafe extern "system" fn d3d11_swapchain_SetMatrixTransform(
    iface: *mut IDXGISwapChain4,
    matrix: *const DXGI_MATRIX_3X2_F,
) -> HRESULT {
    FIXME!("iface %p, matrix %p stub!\n", iface, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_GetMatrixTransform(
    iface: *mut IDXGISwapChain4,
    matrix: *mut DXGI_MATRIX_3X2_F,
) -> HRESULT {
    FIXME!("iface %p, matrix %p stub!\n", iface, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_GetCurrentBackBufferIndex(
    iface: *mut IDXGISwapChain4,
) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3d11_swapchain_CheckColorSpaceSupport(
    iface: *mut IDXGISwapChain4,
    colour_space: DXGI_COLOR_SPACE_TYPE,
    colour_space_support: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, colour_space %#x, colour_space_support %p stub!\n", iface, colour_space, colour_space_support);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_SetColorSpace1(
    iface: *mut IDXGISwapChain4,
    colour_space: DXGI_COLOR_SPACE_TYPE,
) -> HRESULT {
    FIXME!("iface %p, colour_space %#x stub!\n", iface, colour_space);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_ResizeBuffers1(
    iface: *mut IDXGISwapChain4,
    buffer_count: UINT,
    width: UINT,
    height: UINT,
    format: DXGI_FORMAT,
    flags: UINT,
    node_mask: *const UINT,
    present_queue: *const *mut IUnknown,
) -> HRESULT {
    DPRINT1!(
        "iface %p, buffer_count %u, width %u, height %u, format %s, flags %#x, node_mask %p, present_queue %p stub!\n",
        iface,
        buffer_count,
        width,
        height,
        debug_dxgi_format(format),
        flags,
        node_mask,
        present_queue
    );

    return E_NOTIMPL;
}
unsafe extern "system" fn d3d11_swapchain_SetHDRMetaData(
    iface: *mut IDXGISwapChain4,
    r#type: DXGI_HDR_METADATA_TYPE,
    size: UINT,
    metadata: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, r#type %#x, size %#x, metadata %p stub!\n", iface, r#type, size, metadata);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_swapchain_wined3d_object_released(parent: *mut core::ffi::c_void) {
    let swapchain: *mut d3d11_swapchain = parent as *mut d3d11_swapchain;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*swapchain).private_store));
    free(parent);
}

unsafe extern "C" fn d3d11_swapchain_from_wined3d_swapchain_state_parent(
    parent: *mut wined3d_swapchain_state_parent,
) -> *mut d3d11_swapchain {
    return (parent as usize).wrapping_sub(core::mem::offset_of!(d3d11_swapchain, state_parent))
        as *mut d3d11_swapchain;
}

unsafe extern "C" fn d3d11_swapchain_windowed_state_changed(
    parent: *mut wined3d_swapchain_state_parent,
    windowed: BOOL,
) {
    let swapchain: *mut d3d11_swapchain = d3d11_swapchain_from_wined3d_swapchain_state_parent(parent);

    if windowed != 0 && !(*swapchain).target.is_null() {
        IDXGIOutput_Release((*swapchain).target);
        (*swapchain).target = core::ptr::null_mut();
    }
}

unsafe extern "C" fn d3d11_swapchain_create_d3d11_textures(
    swapchain: *mut d3d11_swapchain,
    device: *mut IWineDXGIDevice,
    desc: *mut wined3d_swapchain_desc,
) -> HRESULT {
    let mut dxgi_device_parent: *mut IWineDXGIDeviceParent = core::ptr::null_mut();
    let mut texture_flags: u32 = 0;
    let mut i: u32 = 0;
    let mut hr: HRESULT;

    if {
        hr = IWineDXGIDevice_QueryInterface(
            device,
            core::ptr::addr_of!(IID_IWineDXGIDeviceParent),
            core::ptr::addr_of_mut!(dxgi_device_parent) as *mut *mut core::ffi::c_void,
        );
        hr
    } < 0
    {
        ERR!("Device should implement IWineDXGIDeviceParent.\n");
        return E_FAIL;
    }

    if ((*desc).flags & (WINED3D_SWAPCHAIN_GDI_COMPATIBLE as u32)) != 0 {
        texture_flags |= WINED3D_TEXTURE_CREATE_GET_DC as u32;
    }

    while i < (*desc).backbuffer_count {
        let mut surface: *mut IDXGISurface = core::ptr::null_mut();

        hr = IWineDXGIDeviceParent_register_swapchain_texture(
            dxgi_device_parent,
            wined3d_swapchain_get_back_buffer((*swapchain).wined3d_swapchain, i),
            texture_flags,
            core::ptr::addr_of_mut!(surface),
        );
        if hr < 0 {
            ERR!("Failed to create parent swapchain texture, hr %#lx.\n", hr);
            break;
        }
        IDXGISurface_Release(surface);
        i = i.wrapping_add(1);
    }

    IWineDXGIDeviceParent_Release(dxgi_device_parent);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d3d11_swapchain_init(
    swapchain: *mut d3d11_swapchain,
    device: *mut dxgi_device,
    desc: *mut wined3d_swapchain_desc,
    fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
) -> HRESULT {
    let mut state: *mut wined3d_swapchain_state = core::ptr::null_mut();
    let mut fullscreen: BOOL;
    let mut hr: HRESULT = 0;

    if (*desc).backbuffer_format == WINED3DFMT_UNKNOWN {
        return E_INVALIDARG;
    }

    hr = IWineDXGIAdapter_GetParent(
        (*device).adapter,
        core::ptr::addr_of!(IID_IWineDXGIFactory),
        core::ptr::addr_of_mut!((*swapchain).factory) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!(b"Failed to get adapter parent, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }
    (*swapchain).device = core::ptr::addr_of_mut!((*device).IWineDXGIDevice_iface);
    IWineDXGIDevice_AddRef((*swapchain).device);

    (*swapchain).IDXGISwapChain4_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_swapchain_vtbl) as *const IDXGISwapChain4Vtbl;
    (*swapchain).state_parent.ops =
        core::ptr::addr_of!(d3d11_swapchain_state_parent_ops) as *const wined3d_swapchain_state_parent_ops;
    (*swapchain).fullscreen_desc = *fullscreen_desc;
    (*swapchain).refcount = 1;
    wined3d_mutex_lock();
    wined3d_private_store_init(core::ptr::addr_of_mut!((*swapchain).private_store));

    if (*desc).windowed == 0 && ((*desc).backbuffer_width == 0 || (*desc).backbuffer_height == 0) {
        FIXME!(
            b"Fullscreen swapchain with back buffer width/height equal to 0 not supported properly.\n\0"
                .as_ptr() as PCHAR,
        );
    }

    fullscreen = ((*desc).windowed == 0) as BOOL;
    (*desc).windowed = (TRUE as i32);

    'body: {
        hr = wined3d_swapchain_create(
            (*device).wined3d_device,
            desc,
            core::ptr::addr_of_mut!((*swapchain).state_parent),
            swapchain as *mut core::ffi::c_void,
            core::ptr::addr_of!(d3d11_swapchain_wined3d_parent_ops),
            core::ptr::addr_of_mut!((*swapchain).wined3d_swapchain),
        );
        if hr < 0 {
            WARN!(b"Failed to create wined3d swapchain, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            if hr == WINED3DERR_INVALIDCALL {
                hr = E_INVALIDARG;
            }
            break 'body;
        }

        state = wined3d_swapchain_get_state((*swapchain).wined3d_swapchain);
        wined3d_swapchain_state_get_size(
            state,
            core::ptr::addr_of_mut!((*desc).backbuffer_width),
            core::ptr::addr_of_mut!((*desc).backbuffer_height),
        );

        hr = d3d11_swapchain_create_d3d11_textures(
            swapchain,
            core::ptr::addr_of_mut!((*device).IWineDXGIDevice_iface),
            desc,
        );
        if hr < 0 {
            ERR!(b"Failed to create d3d11 textures, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            break 'body;
        }

        (*swapchain).target = core::ptr::null_mut();
        if fullscreen != 0 {
            (*desc).windowed = (FALSE as i32);

            hr = IDXGISwapChain4_GetContainingOutput(
                core::ptr::addr_of_mut!((*swapchain).IDXGISwapChain4_iface),
                core::ptr::addr_of_mut!((*swapchain).target),
            );
            if hr < 0 {
                WARN!(
                    b"Failed to get target output for fullscreen swapchain, hr %#lx.\n\0"
                        .as_ptr() as PCHAR,
                    hr,
                );
                wined3d_swapchain_decref((*swapchain).wined3d_swapchain);
                break 'body;
            }

            hr = wined3d_swapchain_state_set_fullscreen(state, desc, core::ptr::null());
            if hr < 0 {
                WARN!(b"Failed to set fullscreen state, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
                IDXGIOutput_Release((*swapchain).target);
                wined3d_swapchain_decref((*swapchain).wined3d_swapchain);
                break 'body;
            }
        }
        wined3d_mutex_unlock();

        return S_OK;
    }

    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*swapchain).private_store));
    wined3d_mutex_unlock();
    IWineDXGIFactory_Release((*swapchain).factory);
    IWineDXGIDevice_Release((*swapchain).device);
    hr
}

unsafe extern "C" fn hresult_from_vk_result(vr: VkResult) -> HRESULT {
    match vr {
        VK_SUCCESS => {
            return S_OK;
        }
        VK_ERROR_OUT_OF_HOST_MEMORY | VK_ERROR_OUT_OF_DEVICE_MEMORY => {
            return E_OUTOFMEMORY;
        }
        _ => {
            FIXME!("Unhandled VkResult %d.\n", vr);
            return E_FAIL;
        }
    }
}

unsafe extern "C" fn d3d12_swapchain_op_destroy(swapchain: *mut d3d12_swapchain, op: *mut d3d12_swapchain_op) {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut i: u32;

    if (*op).type_ as u32 == D3D12_SWAPCHAIN_OP_RESIZE_BUFFERS as u32 {
        assert!(!(*swapchain).vk_device.is_null());

        i = 0 as u32;
        while i < DXGI_MAX_SWAP_CHAIN_BUFFERS as u32 {
            (*vk_funcs)
                .p_vkDestroyImage
                .unwrap_unchecked()(
                (*swapchain).vk_device,
                (*op).__bindgen_anon_1.resize_buffers.vk_images[i as usize],
                core::ptr::null::<VkAllocationCallbacks>(),
            );
            i = i.wrapping_add(1);
        }

        (*vk_funcs)
            .p_vkFreeMemory
            .unwrap_unchecked()(
            (*swapchain).vk_device,
            (*op).__bindgen_anon_1.resize_buffers.vk_memory,
            core::ptr::null::<VkAllocationCallbacks>(),
        );
    }

    free(op as *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d12_swapchain_worker_proc(data: *mut core::ffi::c_void) -> DWORD {
    let swapchain: *mut d3d12_swapchain = data as *mut d3d12_swapchain;

    EnterCriticalSection(&raw mut (*swapchain).worker_cs);

    while (*swapchain).worker_running {
        if list_empty(&raw mut (*swapchain).worker_ops) == 0 {
            let op: *mut d3d12_swapchain_op = LIST_ENTRY!(
                list_head(&raw mut (*swapchain).worker_ops),
                d3d12_swapchain_op,
                entry
            );

            list_remove(&raw mut (*op).entry);

            LeaveCriticalSection(&raw mut (*swapchain).worker_cs);

            match (*op).type_ {
                D3D12_SWAPCHAIN_OP_PRESENT => {
                    d3d12_swapchain_op_present_execute(swapchain, op);
                }

                D3D12_SWAPCHAIN_OP_RESIZE_BUFFERS => {
                    d3d12_swapchain_op_resize_buffers_execute(swapchain, op);
                }

                _ => {}
            }

            d3d12_swapchain_op_destroy(swapchain, op);

            EnterCriticalSection(&raw mut (*swapchain).worker_cs);
        } else if SleepConditionVariableCS(
            &raw mut (*swapchain).worker_cv,
            &raw mut (*swapchain).worker_cs,
            INFINITE,
        ) == 0 {
            ERR!(
                "Cannot sleep on condition variable, last error %ld.\n",
                GetLastError()
            );
            break;
        }
    }

    LeaveCriticalSection(&raw mut (*swapchain).worker_cs);

    return 0;
}

unsafe extern "C" fn dxgi_format_from_vk_format(vk_format: VkFormat) -> DXGI_FORMAT {
    match vk_format {
        VK_FORMAT_B8G8R8A8_UNORM => return DXGI_FORMAT_B8G8R8A8_UNORM,
        VK_FORMAT_R8G8B8A8_UNORM => return DXGI_FORMAT_R8G8B8A8_UNORM,
        VK_FORMAT_A2B10G10R10_UNORM_PACK32 => return DXGI_FORMAT_R10G10B10A2_UNORM,
        VK_FORMAT_R16G16B16A16_SFLOAT => return DXGI_FORMAT_R16G16B16A16_FLOAT,
        _ => {
            WARN!("Unhandled format %#x.\n", vk_format);
            return DXGI_FORMAT_UNKNOWN;
        }
    }
}

unsafe extern "C" fn get_swapchain_fallback_format(vk_format: VkFormat) -> VkFormat {
    match vk_format {
        VK_FORMAT_R8G8B8A8_UNORM | VK_FORMAT_A2B10G10R10_UNORM_PACK32 | VK_FORMAT_R16G16B16A16_SFLOAT => {
            return VK_FORMAT_B8G8R8A8_UNORM;
        }
        _ => {
            WARN!("Unhandled format %#x.\n", vk_format);
            return VK_FORMAT_UNDEFINED;
        }
    }
}

unsafe extern "C" fn select_vk_format(vk_funcs: *const dxgi_vk_funcs, vk_physical_device: VkPhysicalDevice, vk_surface: VkSurfaceKHR, swapchain_desc: *const DXGI_SWAP_CHAIN_DESC1, vk_format: *mut VkFormat) -> HRESULT {
    let mut formats: *mut VkSurfaceFormatKHR;
    let mut format_count: u32 = core::mem::zeroed();
    let mut format: VkFormat;
    let mut i: u32;
    let mut vr: VkResult;

    *vk_format = VK_FORMAT_UNDEFINED;

    format = vkd3d_get_vk_format((*swapchain_desc).Format);

    vr = (*vk_funcs).p_vkGetPhysicalDeviceSurfaceFormatsKHR.unwrap_unchecked()(vk_physical_device, vk_surface, &mut format_count as *mut u32, core::ptr::null_mut());
    if vr < 0 || format_count == 0 {
        WARN!("Failed to get supported surface formats, vr %d.\n", vr);
        return DXGI_ERROR_INVALID_CALL;
    }

    formats = calloc(format_count as usize, core::mem::size_of::<VkSurfaceFormatKHR>()) as *mut VkSurfaceFormatKHR;
    if formats.is_null() {
        return E_OUTOFMEMORY;
    }

    vr = (*vk_funcs).p_vkGetPhysicalDeviceSurfaceFormatsKHR.unwrap_unchecked()(vk_physical_device, vk_surface, &mut format_count as *mut u32, formats);
    if vr < 0 {
        WARN!("Failed to enumerate supported surface formats, vr %d.\n", vr);
        free(formats as *mut core::ffi::c_void);
        return hresult_from_vk_result(vr);
    }

    i = 0;
    while i < format_count {
        if (*formats.offset(i as isize)).format == format && (*formats.offset(i as isize)).colorSpace == VK_COLOR_SPACE_SRGB_NONLINEAR_KHR {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i == format_count {
        /* Try to create a swapchain with format conversion. */
        format = get_swapchain_fallback_format(format);
        WARN!("Failed to find Vulkan swapchain format for %s.\n", debug_dxgi_format((*swapchain_desc).Format));
        i = 0;
        while i < format_count {
            if (*formats.offset(i as isize)).format == format && (*formats.offset(i as isize)).colorSpace == VK_COLOR_SPACE_SRGB_NONLINEAR_KHR {
                format = (*formats.offset(i as isize)).format;
                break;
            }
            i = i.wrapping_add(1);
        }
    }
    free(formats as *mut core::ffi::c_void);
    if i == format_count {
        return DXGI_ERROR_UNSUPPORTED;
    }

    *vk_format = format;
    return S_OK;
}

unsafe extern "C" fn vk_select_memory_type(
    vk_funcs: *const dxgi_vk_funcs,
    vk_physical_device: VkPhysicalDevice,
    memory_type_mask: uint32_t,
    flags: VkMemoryPropertyFlags,
    memory_type_index: *mut uint32_t,
) -> HRESULT {
    let mut memory_properties: VkPhysicalDeviceMemoryProperties = core::mem::zeroed();
    let mut i: u32;

    (*vk_funcs)
        .p_vkGetPhysicalDeviceMemoryProperties
        .unwrap_unchecked()(
        vk_physical_device,
        core::ptr::addr_of_mut!(memory_properties),
    );
    i = 0;
    while i < memory_properties.memoryTypeCount {
        if !((memory_type_mask & (1 << i)) != 0) {
            i = i.wrapping_add(1);
            continue;
        }

        if (memory_properties.memoryTypes[i as usize].propertyFlags & flags) == flags {
            *memory_type_index = i as uint32_t;
            return S_OK;
        }
        i = i.wrapping_add(1);
    }

    FIXME!(
        "Failed to find memory type (allowed types %#x).\n",
        memory_type_mask
    );
    return E_FAIL;
}

unsafe extern "C" fn d3d12_swapchain_is_present_mode_supported(
    swapchain: *mut d3d12_swapchain,
    present_mode: VkPresentModeKHR,
) -> BOOL {
    let vk_physical_device: VkPhysicalDevice = (*swapchain).vk_physical_device;
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut modes: *mut VkPresentModeKHR = core::ptr::null_mut();
    let mut count: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut supported: BOOL;
    let mut vr: VkResult;

    if present_mode == VK_PRESENT_MODE_FIFO_KHR {
        return (TRUE) as BOOL;
    }

    vr = (*vk_funcs)
        .p_vkGetPhysicalDeviceSurfacePresentModesKHR
        .unwrap_unchecked()(
        vk_physical_device,
        (*swapchain).vk_surface,
        core::ptr::addr_of_mut!(count),
        core::ptr::null_mut(),
    );
    if vr < 0 {
        WARN!("Failed to get count of available present modes, vr %d.\n", vr);
        return (FALSE) as BOOL;
    }

    supported = (FALSE) as BOOL;

    modes = calloc(
        count as size_t,
        core::mem::size_of::<VkPresentModeKHR>() as size_t,
    ) as *mut VkPresentModeKHR;
    if modes.is_null() {
        return (FALSE) as BOOL;
    }
    vr = (*vk_funcs)
        .p_vkGetPhysicalDeviceSurfacePresentModesKHR
        .unwrap_unchecked()(
        vk_physical_device,
        (*swapchain).vk_surface,
        core::ptr::addr_of_mut!(count),
        modes,
    );
    if vr >= 0 {
        i = 0;
        while i < count {
            if *modes.offset(i as isize) == present_mode {
                supported = (TRUE) as BOOL;
                break;
            }
            i = i.wrapping_add(1);
        }
    } else {
        WARN!("Failed to get available present modes, vr %d.\n", vr);
    }
    free(modes as *mut core::ffi::c_void);

    return supported;
}

unsafe extern "C" fn d3d12_swapchain_create_user_buffers(swapchain: *mut d3d12_swapchain) -> HRESULT {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut image_offset: [VkDeviceSize; (DXGI_MAX_SWAP_CHAIN_BUFFERS as _)] = [0; (DXGI_MAX_SWAP_CHAIN_BUFFERS as _)];
    let vk_device: VkDevice = (*swapchain).vk_device;
    let mut allocate_info: VkMemoryAllocateInfo = core::mem::zeroed();
    let mut requirements: VkMemoryRequirements = core::mem::zeroed();
    let mut image_info: VkImageCreateInfo = core::mem::zeroed();
    let mut memory_type_mask: u32 = 0;
    let mut memory_size: VkDeviceSize = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut vr: VkResult = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    memset(
        core::ptr::addr_of_mut!(image_info) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<VkImageCreateInfo>(),
    );
    image_info.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
    image_info.flags = VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT;
    image_info.imageType = VK_IMAGE_TYPE_2D;
    image_info.format = (*swapchain).vk_format;
    image_info.extent.width = (*swapchain).desc.Width;
    image_info.extent.height = (*swapchain).desc.Height;
    image_info.extent.depth = 1;
    image_info.mipLevels = 1;
    image_info.arrayLayers = 1;
    image_info.samples = VK_SAMPLE_COUNT_1_BIT;
    image_info.tiling = VK_IMAGE_TILING_OPTIMAL;
    image_info.usage = VK_IMAGE_USAGE_TRANSFER_SRC_BIT
        | VK_IMAGE_USAGE_TRANSFER_DST_BIT
        | VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    if ((*swapchain).desc.BufferUsage & DXGI_USAGE_SHADER_INPUT) != 0 {
        image_info.usage |= VK_IMAGE_USAGE_SAMPLED_BIT;
    }
    image_info.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    image_info.queueFamilyIndexCount = 0;
    image_info.pQueueFamilyIndices = core::ptr::null();
    image_info.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;

    i = 0;
    while i < (*swapchain).desc.BufferCount {
        assert!((*swapchain).vk_images[i as usize] == (VK_NULL_HANDLE as _));
        vr = (*vk_funcs)
            .p_vkCreateImage
            .unwrap_unchecked()(
            vk_device,
            core::ptr::addr_of_mut!(image_info),
            core::ptr::null(),
            core::ptr::addr_of_mut!((*swapchain).vk_images[i as usize]),
        );
        if (vr as i32) < 0 {
            WARN!("Failed to create Vulkan image, vr %d.\n", vr);
            (*swapchain).vk_images[i as usize] = (VK_NULL_HANDLE as _);
            return hresult_from_vk_result(vr);
        }
        i = i.wrapping_add(1);
    }

    memory_size = 0;
    memory_type_mask = !0;
    i = 0;
    while i < (*swapchain).desc.BufferCount {
        (*vk_funcs)
            .p_vkGetImageMemoryRequirements
            .unwrap_unchecked()(
            vk_device,
            (*swapchain).vk_images[i as usize],
            core::ptr::addr_of_mut!(requirements),
        );

        image_offset[i as usize] = memory_size
            .wrapping_add(requirements.alignment.wrapping_sub(1))
            & !(requirements.alignment.wrapping_sub(1));
        memory_size = image_offset[i as usize].wrapping_add(requirements.size);

        memory_type_mask &= requirements.memoryTypeBits;
        i = i.wrapping_add(1);
    }

    allocate_info.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    allocate_info.pNext = core::ptr::null();
    allocate_info.allocationSize = memory_size;

    hr = vk_select_memory_type(
        vk_funcs,
        (*swapchain).vk_physical_device,
        memory_type_mask,
        VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT,
        core::ptr::addr_of_mut!(allocate_info.memoryTypeIndex),
    );
    if hr < 0 {
        return hr;
    }

    assert!((*swapchain).vk_memory == (VK_NULL_HANDLE as VkDeviceMemory));
    vr = (*vk_funcs)
        .p_vkAllocateMemory
        .unwrap_unchecked()(
        vk_device,
        core::ptr::addr_of_mut!(allocate_info),
        core::ptr::null(),
        core::ptr::addr_of_mut!((*swapchain).vk_memory),
    );
    if (vr as i32) < 0 {
        WARN!("Failed to allocate device memory, vr %d.\n", vr);
        (*swapchain).vk_memory = (VK_NULL_HANDLE as _);
        return hresult_from_vk_result(vr);
    }

    i = 0;
    while i < (*swapchain).desc.BufferCount {
        vr = (*vk_funcs)
            .p_vkBindImageMemory
            .unwrap_unchecked()(
            vk_device,
            (*swapchain).vk_images[i as usize],
            (*swapchain).vk_memory,
            image_offset[i as usize],
        );
        if (vr as i32) < 0 {
            WARN!("Failed to bind image memory, vr %d.\n", vr);
            return hresult_from_vk_result(vr);
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn vk_cmd_image_barrier(
    vk_funcs: *const dxgi_vk_funcs,
    cmd_buffer: VkCommandBuffer,
    src_stage_mask: VkPipelineStageFlags,
    dst_stage_mask: VkPipelineStageFlags,
    src_access_mask: VkAccessFlags,
    dst_access_mask: VkAccessFlags,
    old_layout: VkImageLayout,
    new_layout: VkImageLayout,
    image: VkImage,
) {
    let mut barrier: VkImageMemoryBarrier = VkImageMemoryBarrier {
        sType: 0,
        pNext: core::ptr::null::<core::ffi::c_void>(),
        srcAccessMask: 0,
        dstAccessMask: 0,
        oldLayout: 0,
        newLayout: 0,
        srcQueueFamilyIndex: 0,
        dstQueueFamilyIndex: 0,
        image: 0,
        subresourceRange: VkImageSubresourceRange {
            aspectMask: 0,
            baseMipLevel: 0,
            levelCount: 0,
            baseArrayLayer: 0,
            layerCount: 0,
        },
    };
    barrier.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER;
    barrier.pNext = core::ptr::null::<core::ffi::c_void>();
    barrier.srcAccessMask = src_access_mask;
    barrier.dstAccessMask = dst_access_mask;
    barrier.oldLayout = old_layout;
    barrier.newLayout = new_layout;
    barrier.srcQueueFamilyIndex = (VK_QUEUE_FAMILY_IGNORED) as u32;
    barrier.dstQueueFamilyIndex = (VK_QUEUE_FAMILY_IGNORED) as u32;
    barrier.image = image;
    barrier.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    barrier.subresourceRange.baseMipLevel = 0;
    barrier.subresourceRange.levelCount = (VK_REMAINING_MIP_LEVELS) as u32;
    barrier.subresourceRange.baseArrayLayer = 0;
    barrier.subresourceRange.layerCount = (VK_REMAINING_ARRAY_LAYERS) as u32;

    (*vk_funcs)
        .p_vkCmdPipelineBarrier
        .unwrap_unchecked()(
        cmd_buffer,
        src_stage_mask,
        dst_stage_mask,
        0,
        0,
        core::ptr::null::<VkMemoryBarrier>(),
        0,
        core::ptr::null::<VkBufferMemoryBarrier>(),
        1,
        core::ptr::addr_of_mut!(barrier),
    );
}

unsafe extern "C" fn d3d12_swapchain_record_swapchain_blit(
    swapchain: *mut d3d12_swapchain,
    vk_cmd_buffer: VkCommandBuffer,
    vk_dst_image: VkImage,
    vk_src_image: VkImage,
) -> VkResult {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut begin_info: VkCommandBufferBeginInfo = core::mem::zeroed();
    let mut blit: VkImageBlit = core::mem::zeroed();
    let mut filter: VkFilter;
    let mut vr: VkResult;

    if (*swapchain).desc.Width != (*swapchain).vk_swapchain_width
        || (*swapchain).desc.Height != (*swapchain).vk_swapchain_height
    {
        filter = VK_FILTER_LINEAR;
    } else {
        filter = VK_FILTER_NEAREST;
    }

    begin_info.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    begin_info.pNext = core::ptr::null();
    begin_info.flags = 0;
    begin_info.pInheritanceInfo = core::ptr::null();

    vr = (*vk_funcs)
        .p_vkBeginCommandBuffer
        .unwrap_unchecked()(
        vk_cmd_buffer,
        core::ptr::addr_of_mut!(begin_info),
    );
    if vr < 0 {
        WARN!("Failed to begin command buffer, vr %d.\n", vr);
        return vr;
    }

    vk_cmd_image_barrier(
        vk_funcs,
        vk_cmd_buffer,
        VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        0,
        VK_ACCESS_TRANSFER_WRITE_BIT,
        VK_IMAGE_LAYOUT_UNDEFINED,
        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        vk_dst_image,
    );

    blit.srcSubresource.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    blit.srcSubresource.mipLevel = 0;
    blit.srcSubresource.baseArrayLayer = 0;
    blit.srcSubresource.layerCount = 1;
    blit.srcOffsets[0 as usize].x = 0;
    blit.srcOffsets[0 as usize].y = 0;
    blit.srcOffsets[0 as usize].z = 0;
    blit.srcOffsets[1 as usize].x = (*swapchain).desc.Width as int32_t;
    blit.srcOffsets[1 as usize].y = (*swapchain).desc.Height as int32_t;
    blit.srcOffsets[1 as usize].z = 1;
    blit.dstSubresource = blit.srcSubresource;
    blit.dstOffsets[0 as usize].x = 0;
    blit.dstOffsets[0 as usize].y = 0;
    blit.dstOffsets[0 as usize].z = 0;
    if (*swapchain).desc.Scaling == DXGI_SCALING_NONE {
        blit.srcOffsets[1 as usize].x = min!(
            (*swapchain).vk_swapchain_width as int32_t,
            blit.srcOffsets[1 as usize].x,
        ) as int32_t;
        blit.srcOffsets[1 as usize].y = min!(
            (*swapchain).vk_swapchain_height as int32_t,
            blit.srcOffsets[1 as usize].y,
        ) as int32_t;
        blit.dstOffsets[1 as usize].x =
            blit.srcOffsets[1 as usize].x;
        blit.dstOffsets[1 as usize].y =
            blit.srcOffsets[1 as usize].y;
    } else {
        /* FIXME: handle DXGI_SCALING_ASPECT_RATIO_STRETCH. */
        blit.dstOffsets[1 as usize].x =
            (*swapchain).vk_swapchain_width as int32_t;
        blit.dstOffsets[1 as usize].y =
            (*swapchain).vk_swapchain_height as int32_t;
    }
    blit.dstOffsets[1 as usize].z = 1;

    (*vk_funcs)
        .p_vkCmdBlitImage
        .unwrap_unchecked()(
        vk_cmd_buffer,
        vk_src_image,
        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        vk_dst_image,
        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        1,
        core::ptr::addr_of_mut!(blit),
        filter,
    );

    vk_cmd_image_barrier(
        vk_funcs,
        vk_cmd_buffer,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
        VK_ACCESS_TRANSFER_WRITE_BIT,
        0,
        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
        vk_dst_image,
    );

    vr = (*vk_funcs)
        .p_vkEndCommandBuffer
        .unwrap_unchecked()(vk_cmd_buffer);
    if vr < 0 {
        WARN!("Failed to end command buffer, vr %d.\n", vr);
    }

    return vr;
}

unsafe extern "C" fn d3d12_swapchain_create_command_buffers(swapchain: *mut d3d12_swapchain) -> HRESULT {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let vk_device: VkDevice = (*swapchain).vk_device;
    let mut allocate_info: VkCommandBufferAllocateInfo = core::mem::zeroed();
    let mut semaphore_info: VkSemaphoreCreateInfo = core::mem::zeroed();
    let mut pool_info: VkCommandPoolCreateInfo = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;
    let mut vr: VkResult;

    pool_info.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
    pool_info.pNext = core::ptr::null();
    pool_info.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    pool_info.queueFamilyIndex = vkd3d_get_vk_queue_family_index((*swapchain).command_queue);

    assert!((*swapchain).vk_cmd_pool == (VK_NULL_HANDLE as VkCommandPool));
    vr = (*vk_funcs).p_vkCreateCommandPool.unwrap_unchecked()(
        vk_device,
        &mut pool_info,
        core::ptr::null(),
        core::ptr::addr_of_mut!((*swapchain).vk_cmd_pool),
    );
    if vr < 0 {
        WARN!("Failed to create command pool, vr %d.\n", vr);
        (*swapchain).vk_cmd_pool = (VK_NULL_HANDLE as _);
        return hresult_from_vk_result(vr);
    }

    allocate_info.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
    allocate_info.pNext = core::ptr::null();
    allocate_info.commandPool = (*swapchain).vk_cmd_pool;
    allocate_info.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
    allocate_info.commandBufferCount = (*swapchain).buffer_count;

    vr = (*vk_funcs).p_vkAllocateCommandBuffers.unwrap_unchecked()(
        vk_device,
        &mut allocate_info,
        core::ptr::addr_of_mut!((*swapchain).vk_cmd_buffers) as *mut VkCommandBuffer,
    );
    if vr < 0 {
        WARN!("Failed to allocate command buffers, vr %d.\n", vr);
        return hresult_from_vk_result(vr);
    }

    i = 0;
    while i < (*swapchain).buffer_count {
        semaphore_info.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO;
        semaphore_info.pNext = core::ptr::null();
        semaphore_info.flags = 0;

        assert!((*swapchain).vk_semaphores[i as usize] == (VK_NULL_HANDLE as _));
        vr = (*vk_funcs).p_vkCreateSemaphore.unwrap_unchecked()(
            vk_device,
            &mut semaphore_info,
            core::ptr::null(),
            (core::ptr::addr_of_mut!((*swapchain).vk_semaphores) as *mut VkSemaphore).offset(i as isize),
        );
        if vr < 0 {
            WARN!("Failed to create semaphore, vr %d.\n", vr);
            (*swapchain).vk_semaphores[i as usize] = (VK_NULL_HANDLE as _);
            return hresult_from_vk_result(vr);
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn d3d12_swapchain_create_image_resources(swapchain: *mut d3d12_swapchain) -> HRESULT {
    let mut resource_info: vkd3d_image_resource_create_info = core::mem::zeroed();
    let mut device: *mut ID3D12Device = (*swapchain).device;
    let mut i: ::core::ffi::c_uint;
    let mut hr: HRESULT;

    resource_info.type_ = VKD3D_STRUCTURE_TYPE_IMAGE_RESOURCE_CREATE_INFO;
    resource_info.next = core::ptr::null_mut();
    resource_info.desc.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D;
    resource_info.desc.Alignment = 0;
    resource_info.desc.Width = (*swapchain).desc.Width as UINT64;
    resource_info.desc.Height = (*swapchain).desc.Height;
    resource_info.desc.DepthOrArraySize = 1;
    resource_info.desc.MipLevels = 1;
    resource_info.desc.Format = dxgi_format_from_vk_format((*swapchain).vk_format);
    resource_info.desc.SampleDesc.Count = 1;
    resource_info.desc.SampleDesc.Quality = 0;
    resource_info.desc.Layout = D3D12_TEXTURE_LAYOUT_UNKNOWN;
    resource_info.desc.Flags = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    resource_info.flags = VKD3D_RESOURCE_INITIAL_STATE_TRANSITION | VKD3D_RESOURCE_PRESENT_STATE_TRANSITION;
    resource_info.present_state = D3D12_RESOURCE_STATE_COPY_SOURCE;

    i = 0;
    while i < (*swapchain).desc.BufferCount {
        ASSERT!((*swapchain).vk_images[i as usize] != 0);
        ASSERT!((*swapchain).buffers[i as usize].is_null());

        resource_info.vk_image = (*swapchain).vk_images[i as usize];

        hr = vkd3d_create_image_resource(
            device,
            core::ptr::addr_of_mut!(resource_info),
            core::ptr::addr_of_mut!((*swapchain).buffers[i as usize]),
        );
        if hr < 0 {
            WARN!(
                "Failed to create vkd3d resource for Vulkan image %u, hr %#lx.\n",
                i,
                hr
            );
            return hr;
        }

        vkd3d_resource_incref((*swapchain).buffers[i as usize]);
        ID3D12Resource_Release((*swapchain).buffers[i as usize]);

        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn d3d12_swapchain_acquire_next_vulkan_image(swapchain: *mut d3d12_swapchain) -> VkResult {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let vk_device: VkDevice = (*swapchain).vk_device;
    let mut vk_fence: VkFence = (*swapchain).vk_fence;
    let mut vr: VkResult;

    (*swapchain).vk_image_index = INVALID_VK_IMAGE_INDEX;

    vr = (*vk_funcs).p_vkAcquireNextImageKHR.unwrap_unchecked()(
        vk_device,
        (*swapchain).vk_swapchain,
        u64::MAX,
        (VK_NULL_HANDLE as _),
        vk_fence,
        core::ptr::addr_of_mut!((*swapchain).vk_image_index),
    );
    if (vr as i32) < 0 {
        WARN!("Failed to acquire next Vulkan image, vr %d.\n", vr);
        return vr;
    }

    vr = (*vk_funcs).p_vkWaitForFences.unwrap_unchecked()(
        vk_device,
        1,
        core::ptr::addr_of_mut!(vk_fence),
        VK_TRUE,
        u64::MAX,
    );
    if vr != VK_SUCCESS {
        ERR!("Failed to wait for fence, vr %d.\n", vr);
        return vr;
    }

    vr = (*vk_funcs).p_vkResetFences.unwrap_unchecked()(
        vk_device,
        1,
        core::ptr::addr_of_mut!(vk_fence),
    );
    if (vr as i32) < 0 {
        ERR!("Failed to reset fence, vr %d.\n", vr);
    }

    return vr;
}

unsafe extern "C" fn d3d12_swapchain_destroy_vulkan_resources(swapchain: *mut d3d12_swapchain) {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut vk_queue: VkQueue = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;

    if !(*swapchain).command_queue.is_null() {
        vk_queue = vkd3d_acquire_vk_queue((*swapchain).command_queue);
        (*vk_funcs)
            .p_vkQueueWaitIdle
            .unwrap_unchecked()(vk_queue);
        vkd3d_release_vk_queue((*swapchain).command_queue);
    }

    if !(*swapchain).vk_device.is_null() {
        i = 0;
        while i < (*swapchain).buffer_count {
            (*vk_funcs)
                .p_vkDestroySemaphore
                .unwrap_unchecked()(
                (*swapchain).vk_device,
                (*swapchain).vk_semaphores[i as usize],
                core::ptr::null::<VkAllocationCallbacks>(),
            );
            (*swapchain).vk_semaphores[i as usize] = VK_NULL_HANDLE as VkSemaphore;
            i = i.wrapping_add(1);
        }

        (*vk_funcs)
            .p_vkDestroyCommandPool
            .unwrap_unchecked()(
            (*swapchain).vk_device,
            (*swapchain).vk_cmd_pool,
            core::ptr::null::<VkAllocationCallbacks>(),
        );
        (*swapchain).vk_cmd_pool = VK_NULL_HANDLE as VkCommandPool;
    }
}

unsafe extern "C" fn d3d12_swapchain_destroy_d3d12_resources(swapchain: *mut d3d12_swapchain) {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut i: u32 = 0;
    while i < (*swapchain).desc.BufferCount {
        if !(*swapchain).buffers[i as usize].is_null() {
            vkd3d_resource_decref((*swapchain).buffers[i as usize]);
            (*swapchain).buffers[i as usize] = core::ptr::null_mut::<ID3D12Resource>();
        }
        if !(*swapchain).vk_device.is_null() {
            (*vk_funcs)
                .p_vkDestroyImage
                .unwrap_unchecked()(
                (*swapchain).vk_device,
                (*swapchain).vk_images[i as usize],
                core::ptr::null::<VkAllocationCallbacks>(),
            );
            (*swapchain).vk_images[i as usize] = (VK_NULL_HANDLE as _);
        }
        i = i.wrapping_add(1);
    }
    if !(*swapchain).vk_device.is_null() {
        (*vk_funcs)
            .p_vkFreeMemory
            .unwrap_unchecked()(
            (*swapchain).vk_device,
            (*swapchain).vk_memory,
            core::ptr::null::<VkAllocationCallbacks>(),
        );
        (*swapchain).vk_memory = (VK_NULL_HANDLE as _);
    }
}

unsafe extern "C" fn d3d12_swapchain_create_vulkan_swapchain(swapchain: *mut d3d12_swapchain) -> HRESULT {
    let mut vk_physical_device: VkPhysicalDevice = (*swapchain).vk_physical_device;
    let vk_funcs: *const dxgi_vk_funcs = &raw const (*swapchain).vk_funcs;
    let mut vk_swapchain_desc: VkSwapchainCreateInfoKHR = core::mem::zeroed();
    let mut vk_device: VkDevice = (*swapchain).vk_device;
    let mut width: ::core::ffi::c_uint = 0;
    let mut height: ::core::ffi::c_uint = 0;
    let mut image_count: ::core::ffi::c_uint = 0;
    let mut surface_caps: VkSurfaceCapabilitiesKHR = core::mem::zeroed();
    let mut vk_swapchain_format: VkFormat = 0;
    let mut vk_swapchain: VkSwapchainKHR = 0;
    let mut usage: VkImageUsageFlags = 0;
    let mut vr: VkResult = 0;
    let mut hr: HRESULT = 0;

    hr = select_vk_format(
        vk_funcs,
        vk_physical_device,
        (*swapchain).vk_surface,
        &raw mut (*swapchain).backend_desc,
        &raw mut vk_swapchain_format,
    );
    if hr < 0 {
        return hr;
    }

    vr = (*vk_funcs).p_vkGetPhysicalDeviceSurfaceCapabilitiesKHR.unwrap_unchecked()(
        vk_physical_device,
        (*swapchain).vk_surface,
        &raw mut surface_caps,
    );
    if vr < 0 {
        WARN!("Failed to get surface capabilities, vr %d.\n", vr);
        return hresult_from_vk_result(vr);
    }

    image_count = (*swapchain).backend_desc.BufferCount;
    image_count = max!(image_count, surface_caps.minImageCount);
    if surface_caps.maxImageCount != 0 {
        image_count = min!(image_count, surface_caps.maxImageCount);
    }

    if image_count != (*swapchain).backend_desc.BufferCount {
        WARN!(
            "Buffer count %u is not supported (%u-%u).\n",
            (*swapchain).backend_desc.BufferCount,
            surface_caps.minImageCount,
            surface_caps.maxImageCount
        );
    }

    width = (*swapchain).backend_desc.Width;
    height = (*swapchain).backend_desc.Height;
    width = max!(width, surface_caps.minImageExtent.width);
    width = min!(width, surface_caps.maxImageExtent.width);
    height = max!(height, surface_caps.minImageExtent.height);
    height = min!(height, surface_caps.maxImageExtent.height);

    if width != (*swapchain).backend_desc.Width || height != (*swapchain).backend_desc.Height {
        WARN!(
            "Swapchain dimensions %ux%u are not supported (%u-%u x %u-%u).\n",
            (*swapchain).backend_desc.Width,
            (*swapchain).backend_desc.Height,
            surface_caps.minImageExtent.width,
            surface_caps.maxImageExtent.width,
            surface_caps.minImageExtent.height,
            surface_caps.maxImageExtent.height
        );
    }

    if !(surface_caps.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR != 0) {
        return DXGI_ERROR_UNSUPPORTED;
    }

    usage = VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    usage |= surface_caps.supportedUsageFlags & VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    usage |= surface_caps.supportedUsageFlags & VK_IMAGE_USAGE_TRANSFER_DST_BIT;
    if (usage & VK_IMAGE_USAGE_TRANSFER_SRC_BIT == 0) || (usage & VK_IMAGE_USAGE_TRANSFER_DST_BIT == 0) {
        WARN!("Transfer not supported for swapchain images.\n");
    }
    if (*swapchain).backend_desc.BufferUsage & DXGI_USAGE_SHADER_INPUT != 0 {
        usage |= surface_caps.supportedUsageFlags & VK_IMAGE_USAGE_SAMPLED_BIT;
        if usage & VK_IMAGE_USAGE_SAMPLED_BIT == 0 {
            WARN!("Sampling not supported for swapchain images.\n");
        }
    }

    vk_swapchain_desc.sType = VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR;
    vk_swapchain_desc.pNext = core::ptr::null::<core::ffi::c_void>();
    vk_swapchain_desc.flags = 0;
    vk_swapchain_desc.surface = (*swapchain).vk_surface;
    vk_swapchain_desc.minImageCount = image_count;
    vk_swapchain_desc.imageFormat = vk_swapchain_format;
    vk_swapchain_desc.imageColorSpace = VK_COLOR_SPACE_SRGB_NONLINEAR_KHR;
    vk_swapchain_desc.imageExtent.width = width;
    vk_swapchain_desc.imageExtent.height = height;
    vk_swapchain_desc.imageArrayLayers = 1;
    vk_swapchain_desc.imageUsage = usage;
    vk_swapchain_desc.imageSharingMode = VK_SHARING_MODE_EXCLUSIVE;
    vk_swapchain_desc.queueFamilyIndexCount = 0;
    vk_swapchain_desc.pQueueFamilyIndices = core::ptr::null::<u32>();
    vk_swapchain_desc.preTransform = surface_caps.currentTransform;
    vk_swapchain_desc.compositeAlpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
    vk_swapchain_desc.presentMode = (*swapchain).present_mode;
    vk_swapchain_desc.clipped = VK_TRUE;
    vk_swapchain_desc.oldSwapchain = (*swapchain).vk_swapchain;

    vr = (*vk_funcs).p_vkCreateSwapchainKHR.unwrap_unchecked()(
        vk_device,
        &raw mut vk_swapchain_desc,
        core::ptr::null::<VkAllocationCallbacks>(),
        &raw mut vk_swapchain,
    );
    if vr < 0 {
        WARN!("Failed to create Vulkan swapchain, vr %d.\n", vr);
        return hresult_from_vk_result(vr);
    }

    if (*swapchain).vk_swapchain != 0 {
        (*vk_funcs).p_vkDestroySwapchainKHR.unwrap_unchecked()(
            (*swapchain).vk_device,
            (*swapchain).vk_swapchain,
            core::ptr::null::<VkAllocationCallbacks>(),
        );
    }

    vr = (*vk_funcs).p_vkGetSwapchainImagesKHR.unwrap_unchecked()(
        vk_device,
        vk_swapchain,
        &raw mut image_count,
        core::ptr::null_mut::<VkImage>(),
    );
    if vr < 0 {
        WARN!("Failed to get Vulkan swapchain images, vr %d.\n", vr);
        return hresult_from_vk_result(vr);
    }
    if image_count as usize > ARRAY_SIZE!((*swapchain).vk_swapchain_images) as usize {
        return E_FAIL;
    }
    (*swapchain).buffer_count = image_count;
    vr = (*vk_funcs).p_vkGetSwapchainImagesKHR.unwrap_unchecked()(
        vk_device,
        vk_swapchain,
        &raw mut image_count,
        &raw mut (*swapchain).vk_swapchain_images as *mut VkImage,
    );
    if vr < 0 {
        WARN!("Failed to get Vulkan swapchain images, vr %d.\n", vr);
        return hresult_from_vk_result(vr);
    }

    (*swapchain).vk_swapchain = vk_swapchain;
    (*swapchain).vk_swapchain_width = width;
    (*swapchain).vk_swapchain_height = height;

    (*swapchain).vk_image_index = INVALID_VK_IMAGE_INDEX;

    return S_OK;
}

unsafe extern "C" fn d3d12_swapchain_create_vulkan_resources(swapchain: *mut d3d12_swapchain) -> HRESULT {
    let mut hr: HRESULT;

    if {
        hr = d3d12_swapchain_create_vulkan_swapchain(swapchain);
        hr
    } < 0
    {
        return hr;
    }

    return d3d12_swapchain_create_command_buffers(swapchain);
}

unsafe extern "C" fn d3d12_swapchain_create_d3d12_resources(
    swapchain: *mut d3d12_swapchain,
) -> HRESULT {
    let mut hr: HRESULT;

    (*swapchain).vk_format = vkd3d_get_vk_format((*swapchain).desc.Format);
    if (*swapchain).vk_format as u64 == 0 {
        WARN!("Invalid format %#x.\n", (*swapchain).desc.Format);
        return DXGI_ERROR_INVALID_CALL;
    }

    hr = d3d12_swapchain_create_user_buffers(swapchain);
    if hr < 0 {
        return hr;
    }

    return d3d12_swapchain_create_image_resources(swapchain);
}

unsafe extern "C" fn d3d12_swapchain_from_IDXGISwapChain4(iface: *mut IDXGISwapChain4) -> *mut d3d12_swapchain {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d3d12_swapchain, IDXGISwapChain4_iface)) as *mut d3d12_swapchain;
}
unsafe extern "system" fn d3d12_swapchain_QueryInterface(iface: *mut IDXGISwapChain4, iid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIObject))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIDeviceSubObject))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISwapChain))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISwapChain1))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISwapChain2))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISwapChain3))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISwapChain4))
    {
        IUnknown_AddRef((iface).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d3d12_swapchain_AddRef(iface: *mut IDXGISwapChain4) -> ULONG {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*swapchain).refcount)) as ULONG;

    return refcount;
}

unsafe extern "C" fn d3d12_swapchain_destroy(swapchain: *mut d3d12_swapchain) {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let vulkan_module: *mut core::ffi::c_void = (*vk_funcs).vulkan_module;
    let mut op: *mut d3d12_swapchain_op = core::ptr::null_mut();
    let mut op2: *mut d3d12_swapchain_op = core::ptr::null_mut();
    let mut ret: DWORD;

    EnterCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));
    (*swapchain).worker_running = false;
    WakeAllConditionVariable(core::ptr::addr_of_mut!((*swapchain).worker_cv));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));

    if !(*swapchain).worker_thread.is_null() {
        ret = WaitForSingleObject((*swapchain).worker_thread, INFINITE);
        if ret != WAIT_OBJECT_0 {
            ERR!(
                b"Failed to wait for worker thread, return value %ld.\n\0".as_ptr() as *const core::ffi::c_char,
                ret,
            );
        }

        if CloseHandle((*swapchain).worker_thread) == 0 {
            ERR!(
                b"Failed to close worker thread, last error %ld.\n\0".as_ptr() as *const core::ffi::c_char,
                GetLastError(),
            );
        }
    }

    DeleteCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));

    op = ((*swapchain).worker_ops.next as *mut u8)
        .sub(core::mem::offset_of!(d3d12_swapchain_op, entry)) as *mut d3d12_swapchain_op;
    op2 = ((*op).entry.next as *mut u8)
        .sub(core::mem::offset_of!(d3d12_swapchain_op, entry)) as *mut d3d12_swapchain_op;
    while core::ptr::addr_of_mut!((*op).entry) != core::ptr::addr_of_mut!((*swapchain).worker_ops) {
        d3d12_swapchain_op_destroy(swapchain, op);
        op = op2;
        op2 = ((*op).entry.next as *mut u8)
            .sub(core::mem::offset_of!(d3d12_swapchain_op, entry)) as *mut d3d12_swapchain_op;
    }

    d3d12_swapchain_destroy_vulkan_resources(swapchain);
    d3d12_swapchain_destroy_d3d12_resources(swapchain);

    if !(*swapchain).present_fence.is_null() {
        ID3D12Fence_Release((*swapchain).present_fence);
    }

    if !(*swapchain).frame_latency_semaphore.is_null() {
        CloseHandle((*swapchain).frame_latency_semaphore);
    }

    if !(*swapchain).command_queue.is_null() {
        ID3D12CommandQueue_Release((*swapchain).command_queue);
    }

    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*swapchain).private_store));

    if !(*swapchain).vk_device.is_null() {
        (*vk_funcs).p_vkDestroyFence.unwrap_unchecked()(
            (*swapchain).vk_device,
            (*swapchain).vk_fence,
            core::ptr::null(),
        );
        (*vk_funcs).p_vkDestroySwapchainKHR.unwrap_unchecked()(
            (*swapchain).vk_device,
            (*swapchain).vk_swapchain,
            core::ptr::null(),
        );
    }

    if !(*swapchain).vk_instance.is_null() {
        (*vk_funcs).p_vkDestroySurfaceKHR.unwrap_unchecked()(
            (*swapchain).vk_instance,
            (*swapchain).vk_surface,
            core::ptr::null(),
        );
    }

    if !(*swapchain).target.is_null() {
        WARN!(b"Destroying fullscreen swapchain.\n\0".as_ptr() as *const core::ffi::c_char);
        IDXGIOutput_Release((*swapchain).target);
    }

    if !(*swapchain).device.is_null() {
        ID3D12Device_Release((*swapchain).device);
    }

    if !(*swapchain).factory.is_null() {
        IWineDXGIFactory_Release((*swapchain).factory);
    }

    FreeLibrary(vulkan_module as HMODULE);

    wined3d_swapchain_state_destroy((*swapchain).state);
}

unsafe extern "system" fn d3d12_swapchain_Release(iface: *mut IDXGISwapChain4) -> ULONG {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*swapchain).refcount)) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", swapchain, refcount);
    if refcount == 0 {
        d3d12_swapchain_destroy(swapchain);
        free(swapchain as *mut ::core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn d3d12_swapchain_SetPrivateData(
    mut iface: *mut IDXGISwapChain4,
    guid: *const GUID,
    mut data_size: UINT,
    mut data: *const ::core::ffi::c_void,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_set_private_data(
        core::ptr::addr_of_mut!((*swapchain).private_store),
        guid,
        data_size,
        data,
    );
}
unsafe extern "system" fn d3d12_swapchain_SetPrivateDataInterface(
    iface: *mut IDXGISwapChain4,
    guid: REFGUID,
    object: *const IUnknown,
) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    return dxgi_set_private_data_interface(core::ptr::addr_of_mut!((*swapchain).private_store), guid, object);
}
unsafe extern "system" fn d3d12_swapchain_GetPrivateData(
    mut iface: *mut IDXGISwapChain4,
    guid: *const GUID,
    mut data_size: *mut UINT,
    mut data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_get_private_data(&raw mut (*swapchain).private_store, guid, data_size, data);
}

unsafe extern "system" fn d3d12_swapchain_GetParent(iface: *mut IDXGISwapChain4, iid: REFIID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    return IWineDXGIFactory_QueryInterface((*swapchain).factory, iid, parent);
}
unsafe extern "system" fn d3d12_swapchain_GetDevice(mut iface: *mut IDXGISwapChain4, iid: *const IID, mut device: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, iid %s, device %p.\n", iface, debugstr_guid(iid as *const _GUID), device);
    return ID3D12Device_QueryInterface((*swapchain).device, iid, device);
}

unsafe extern "C" fn d3d12_swapchain_set_sync_interval(swapchain: *mut d3d12_swapchain, sync_interval: u32) -> HRESULT {
    let present_mode: VkPresentModeKHR;

    match sync_interval {
        0 => {
            present_mode = VK_PRESENT_MODE_IMMEDIATE_KHR;
        }
        1 => {
            present_mode = VK_PRESENT_MODE_FIFO_KHR;
        }
        _ => {
            FIXME!("Unsupported sync interval %u.\n", sync_interval);
            present_mode = VK_PRESENT_MODE_FIFO_KHR;
        }
    }

    if (*swapchain).present_mode == present_mode {
        return S_OK;
    }

    if d3d12_swapchain_is_present_mode_supported(swapchain, present_mode) == 0 {
        WARN!("Vulkan present mode %#x is not supported.\n", present_mode);
        return S_OK;
    }

    d3d12_swapchain_destroy_vulkan_resources(swapchain);
    (*swapchain).present_mode = present_mode;
    return d3d12_swapchain_create_vulkan_resources(swapchain);
}

unsafe extern "C" fn d3d12_swapchain_queue_present(
    swapchain: *mut d3d12_swapchain,
    vk_src_image: VkImage,
    frame_number: uint64_t,
) -> VkResult {
    let vk_funcs: *const dxgi_vk_funcs = core::ptr::addr_of!((*swapchain).vk_funcs);
    let mut present_info: VkPresentInfoKHR = core::mem::zeroed();
    let mut vk_cmd_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut submit_info: VkSubmitInfo = core::mem::zeroed();
    let mut vk_dst_image: VkImage = 0;
    let mut vk_queue: VkQueue = core::ptr::null_mut();
    let mut vr: VkResult = 0;
    let mut hr: HRESULT = 0;

    if (*swapchain).vk_image_index == INVALID_VK_IMAGE_INDEX {
        vr = d3d12_swapchain_acquire_next_vulkan_image(swapchain);
        if vr < 0 {
            return vr;
        }
    }

    assert!((*swapchain).vk_image_index < (*swapchain).buffer_count);

    vk_cmd_buffer = (*swapchain).vk_cmd_buffers[(*swapchain).vk_image_index as usize];
    vk_dst_image = (*swapchain).vk_swapchain_images[(*swapchain).vk_image_index as usize];

    vr = (*vk_funcs)
        .p_vkResetCommandBuffer
        .unwrap_unchecked()(vk_cmd_buffer, 0);
    if vr < 0 {
        ERR!("Failed to reset command buffer, vr %d.\n", vr);
        return vr;
    }

    vr = d3d12_swapchain_record_swapchain_blit(swapchain, vk_cmd_buffer, vk_dst_image, vk_src_image);
    if vr < 0 {
        return vr;
    }

    hr = ID3D12Fence_SetEventOnCompletion(
        (*swapchain).present_fence,
        frame_number + 1,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        ERR!("Failed to wait for present event, hr %#lx.\n", hr);
        return VK_ERROR_UNKNOWN;
    }

    vk_queue = vkd3d_acquire_vk_queue((*swapchain).command_queue);

    submit_info.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    submit_info.pNext = core::ptr::null();
    submit_info.waitSemaphoreCount = 0;
    submit_info.pWaitSemaphores = core::ptr::null();
    submit_info.pWaitDstStageMask = core::ptr::null();
    submit_info.commandBufferCount = 1;
    submit_info.pCommandBuffers = core::ptr::addr_of_mut!(vk_cmd_buffer);
    submit_info.signalSemaphoreCount = 1;
    submit_info.pSignalSemaphores = (core::ptr::addr_of_mut!((*swapchain).vk_semaphores)
        as *mut VkSemaphore)
        .offset((*swapchain).vk_image_index as isize);

    vr = (*vk_funcs)
        .p_vkQueueSubmit
        .unwrap_unchecked()(
        vk_queue,
        1,
        core::ptr::addr_of_mut!(submit_info),
        (VK_NULL_HANDLE as _),
    );
    if vr < 0 {
        ERR!("Failed to blit swapchain buffer, vr %d.\n", vr);
        vkd3d_release_vk_queue((*swapchain).command_queue);
        return vr;
    }

    present_info.sType = VK_STRUCTURE_TYPE_PRESENT_INFO_KHR;
    present_info.pNext = core::ptr::null();
    present_info.waitSemaphoreCount = 1;
    present_info.pWaitSemaphores = (core::ptr::addr_of_mut!((*swapchain).vk_semaphores)
        as *mut VkSemaphore)
        .offset((*swapchain).vk_image_index as isize);
    present_info.swapchainCount = 1;
    present_info.pSwapchains = core::ptr::addr_of_mut!((*swapchain).vk_swapchain);
    present_info.pImageIndices = core::ptr::addr_of_mut!((*swapchain).vk_image_index);
    present_info.pResults = core::ptr::null_mut();

    vr = (*vk_funcs)
        .p_vkQueuePresentKHR
        .unwrap_unchecked()(vk_queue, core::ptr::addr_of_mut!(present_info));
    if vr >= 0 {
        (*swapchain).vk_image_index = INVALID_VK_IMAGE_INDEX;
    }

    vkd3d_release_vk_queue((*swapchain).command_queue);

    return vr;
}

unsafe extern "C" fn d3d12_swapchain_op_present_execute(swapchain: *mut d3d12_swapchain, op: *mut d3d12_swapchain_op) -> HRESULT {
    let mut vr: VkResult;
    let mut hr: HRESULT;

    hr = d3d12_swapchain_set_sync_interval(swapchain, (*op).__bindgen_anon_1.present.sync_interval);
    if hr < 0 {
        return hr;
    }

    vr = d3d12_swapchain_queue_present(swapchain, (*op).__bindgen_anon_1.present.vk_image, (*op).__bindgen_anon_1.present.frame_number as uint64_t);
    if vr == VK_ERROR_OUT_OF_DATE_KHR {
        d3d12_swapchain_destroy_vulkan_resources(swapchain);
        hr = d3d12_swapchain_create_vulkan_resources(swapchain);
        if hr < 0 {
            return hr;
        }

        vr = d3d12_swapchain_queue_present(swapchain, (*op).__bindgen_anon_1.present.vk_image, (*op).__bindgen_anon_1.present.frame_number as uint64_t);
        if vr < 0 {
            ERR!(b"Failed to present after recreating swapchain, vr %d.\n\0".as_ptr() as PCHAR, vr);
        }
    }

    if vr < 0 {
        ERR!(b"Failed to queue present, vr %d.\n\0".as_ptr() as PCHAR, vr);
        return hresult_from_vk_result(vr);
    }

    if ReleaseSemaphore((*swapchain).frame_latency_semaphore, 1, core::ptr::null_mut()) == 0 {
        ERR!(
            b"Failed to release frame latency semaphore, last error %ld.\n\0".as_ptr() as PCHAR,
            GetLastError(),
        );
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    S_OK
}

unsafe extern "C" fn d3d12_swapchain_present(swapchain: *mut d3d12_swapchain, sync_interval: c_uint, flags: c_uint) -> HRESULT {
    let mut op: *mut d3d12_swapchain_op = core::ptr::null_mut();
    let mut hr: HRESULT;

    if sync_interval > 4 {
        WARN!(b"Invalid sync interval %u.\n\0".as_ptr() as PCHAR, sync_interval);
        return DXGI_ERROR_INVALID_CALL;
    }

    if flags & !DXGI_PRESENT_TEST != 0 {
        FIXME!(b"Unimplemented flags %#x.\n\0".as_ptr() as PCHAR, flags);
    }
    if flags & DXGI_PRESENT_TEST != 0 {
        WARN!(b"Returning S_OK for DXGI_PRESENT_TEST.\n\0".as_ptr() as PCHAR);
        return S_OK;
    }

    if (*swapchain).desc.Flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT == 0 {
        /* After around two seconds Present() will succeed anyway, without any error. */
        let mut ret: DWORD = WaitForSingleObject((*swapchain).frame_latency_semaphore, 2000);
        if ret != WAIT_OBJECT_0 && ret != WAIT_TIMEOUT {
            ERR!(
                b"Failed to wait for frame latency semaphore, last error %ld.\n\0".as_ptr() as PCHAR,
                GetLastError(),
            );
            return HRESULT_FROM_WIN32!(GetLastError());
        }
    }

    op = calloc(1, core::mem::size_of::<d3d12_swapchain_op>() as _) as *mut d3d12_swapchain_op;
    if op.is_null() {
        WARN!(b"Cannot allocate memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    (*op).type_ = D3D12_SWAPCHAIN_OP_PRESENT;
    (*op).__bindgen_anon_1.present.sync_interval = sync_interval;
    (*op).__bindgen_anon_1.present.vk_image = (*swapchain).vk_images[(*swapchain).current_buffer_index as usize];
    (*op).__bindgen_anon_1.present.frame_number = (*swapchain).frame_number as c_uint;

    EnterCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));
    list_add_tail(core::ptr::addr_of_mut!((*swapchain).worker_ops), core::ptr::addr_of_mut!((*op).entry));
    WakeAllConditionVariable(core::ptr::addr_of_mut!((*swapchain).worker_cv));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));

    (*swapchain).frame_number = (*swapchain).frame_number.wrapping_add(1);

    hr = vkd3d_queue_signal_on_cpu(
        (*swapchain).command_queue,
        (*swapchain).present_fence,
        (*swapchain).frame_number,
    );
    if hr < 0 {
        ERR!(b"Failed to signal present fence, hf %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }

    (*swapchain).current_buffer_index = ((*swapchain).current_buffer_index as UINT)
        .wrapping_add(1 as UINT)
        .wrapping_rem((*swapchain).desc.BufferCount) as c_uint;
    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_Present(
    iface: *mut IDXGISwapChain4,
    sync_interval: UINT,
    flags: UINT,
) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, sync_interval %u, flags %#x.\n", iface, sync_interval, flags);
    return d3d12_swapchain_present(
        swapchain,
        sync_interval as core::ffi::c_uint,
        flags as core::ffi::c_uint,
    );
}
unsafe extern "system" fn d3d12_swapchain_GetBuffer(iface: *mut IDXGISwapChain4, buffer_idx: UINT, iid: *const IID, surface: *mut *mut core::ffi::c_void) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    if buffer_idx >= (*swapchain).desc.BufferCount {
        WARN!("Invalid buffer index %u.\n", buffer_idx);
        return DXGI_ERROR_INVALID_CALL;
    }

    assert!((*swapchain).buffers[buffer_idx as usize].is_null() == false);
    return ID3D12Resource_QueryInterface((*swapchain).buffers[buffer_idx as usize], iid, surface);
}
#[no_mangle]
pub unsafe extern "system" fn d3d12_swapchain_SetFullscreenState(
    iface: *mut IDXGISwapChain4,
    fullscreen: BOOL,
    mut target: *mut IDXGIOutput,
) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let fullscreen_desc: *mut DXGI_SWAP_CHAIN_FULLSCREEN_DESC = &raw mut (*swapchain).fullscreen_desc;
    let swapchain_desc: *const DXGI_SWAP_CHAIN_DESC1 = &raw const (*swapchain).desc;
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();
    let window: HWND = (*swapchain).window;
    let mut in_set_fullscreen_state: LONG;
    let mut old_fs: BOOL = 0;
    let mut hr: HRESULT;

    if fullscreen == 0 && !target.is_null() {
        WARN!(b"Invalid call.\n\0".as_ptr() as PCHAR);
        return DXGI_ERROR_INVALID_CALL;
    }

    if fullscreen != 0 {
        let mut test_fullscreen_desc: DXGI_SWAP_CHAIN_FULLSCREEN_DESC = *fullscreen_desc;

        test_fullscreen_desc.Windowed = (FALSE as i32);
        if dxgi_validate_swapchain_fullscreen_desc(&raw mut test_fullscreen_desc) == 0 {
            return DXGI_ERROR_INVALID_CALL;
        }
    }

    if !target.is_null() {
        IDXGIOutput_AddRef(target);
    } else {
        hr = IDXGISwapChain4_GetContainingOutput(iface, &raw mut target);
        if hr < 0 {
            WARN!(b"Failed to get target output for swapchain, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            return hr;
        }
    }

    hr = wined3d_swapchain_desc_from_dxgi(&raw mut wined3d_desc, target, window, swapchain_desc, fullscreen_desc);
    if hr < 0 {
        IDXGIOutput_Release(target);
        return hr;
    }

    in_set_fullscreen_state = InterlockedExchange(
        &raw mut (*swapchain).in_set_fullscreen_state,
        1,
    );
    if in_set_fullscreen_state != 0 {
        WARN!(b"Nested invocation of SetFullscreenState.\n\0".as_ptr() as PCHAR);
        IDXGIOutput_Release(target);
        IDXGISwapChain4_GetFullscreenState(iface, &raw mut old_fs, core::ptr::null_mut());
        return if old_fs == fullscreen {
            S_OK
        } else {
            DXGI_STATUS_MODE_CHANGE_IN_PROGRESS
        };
    }

    'done: {
        wined3d_mutex_lock();
        wined3d_desc.windowed = (fullscreen == 0) as BOOL;
        hr = wined3d_swapchain_state_set_fullscreen((*swapchain).state, &raw mut wined3d_desc, core::ptr::null());
        if hr < 0 {
            IDXGIOutput_Release(target);
            hr = DXGI_ERROR_NOT_CURRENTLY_AVAILABLE;
            break 'done;
        }

        (*fullscreen_desc).Windowed = wined3d_desc.windowed;
        if fullscreen == 0 {
            IDXGIOutput_Release(target);
            target = core::ptr::null_mut();
        }

        if !(*swapchain).target.is_null() {
            IDXGIOutput_Release((*swapchain).target);
        }
        (*swapchain).target = target;
    }

    wined3d_mutex_unlock();
    InterlockedExchange(
        &raw mut (*swapchain).in_set_fullscreen_state,
        0,
    );
    return hr;
}

unsafe extern "system" fn d3d12_swapchain_GetFullscreenState(
    iface: *mut IDXGISwapChain4,
    fullscreen: *mut BOOL,
    target: *mut *mut IDXGIOutput,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let mut windowed: BOOL = 0;
    let mut hr: HRESULT = 0;

    if !fullscreen.is_null() || !target.is_null() {
        wined3d_mutex_lock();
        windowed = wined3d_swapchain_state_is_windowed((*swapchain).state);
        wined3d_mutex_unlock();
    }

    if !fullscreen.is_null() {
        *fullscreen = (windowed == 0) as BOOL;
    }

    if !target.is_null() {
        if windowed == 0 {
            if (*swapchain).target.is_null() && {
                hr = IDXGISwapChain4_GetContainingOutput(iface, core::ptr::addr_of_mut!((*swapchain).target));
                hr < 0
            } {
                return hr;
            }

            *target = (*swapchain).target;
            IDXGIOutput_AddRef(*target);
        } else {
            *target = core::ptr::null_mut();
        }
    }

    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_GetDesc(
    iface: *mut IDXGISwapChain4,
    desc: *mut DXGI_SWAP_CHAIN_DESC,
) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC =
        core::ptr::addr_of!((*swapchain).fullscreen_desc);
    let swapchain_desc: *const DXGI_SWAP_CHAIN_DESC1 = core::ptr::addr_of!((*swapchain).desc);
    let mut windowed: BOOL = 0;

    TRACE!("iface %p, desc %p.\n", iface, desc);

    if desc.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    windowed = wined3d_swapchain_state_is_windowed((*swapchain).state);
    wined3d_mutex_unlock();

    (*desc).BufferDesc.Width = (*swapchain_desc).Width;
    (*desc).BufferDesc.Height = (*swapchain_desc).Height;
    (*desc).BufferDesc.RefreshRate = (*fullscreen_desc).RefreshRate;
    (*desc).BufferDesc.Format = (*swapchain_desc).Format;
    (*desc).BufferDesc.ScanlineOrdering = (*fullscreen_desc).ScanlineOrdering;
    (*desc).BufferDesc.Scaling = (*fullscreen_desc).Scaling;
    (*desc).SampleDesc = (*swapchain_desc).SampleDesc;
    (*desc).BufferUsage = (*swapchain_desc).BufferUsage;
    (*desc).BufferCount = (*swapchain_desc).BufferCount;
    (*desc).OutputWindow = (*swapchain).window;
    (*desc).Windowed = windowed;
    (*desc).SwapEffect = (*swapchain_desc).SwapEffect;
    (*desc).Flags = (*swapchain_desc).Flags;

    return S_OK;
}

unsafe extern "C" fn d3d12_swapchain_op_resize_buffers_execute(mut swapchain: *mut d3d12_swapchain, mut op: *mut d3d12_swapchain_op) -> HRESULT {
    d3d12_swapchain_destroy_vulkan_resources(swapchain);

    (*swapchain).backend_desc = (*op).__bindgen_anon_1.resize_buffers.desc;

    return d3d12_swapchain_create_vulkan_resources(swapchain);
}

unsafe extern "C" fn d3d12_swapchain_resize_buffers(
    swapchain: *mut d3d12_swapchain,
    mut buffer_count: UINT,
    mut width: UINT,
    mut height: UINT,
    format: DXGI_FORMAT,
    flags: UINT,
) -> HRESULT {
    let supported_flags: UINT = (DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH as ::core::ffi::c_int
        | DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_int) as UINT;
    let mut desc: *mut DXGI_SWAP_CHAIN_DESC1 = core::ptr::null_mut();
    let mut new_desc: DXGI_SWAP_CHAIN_DESC1 = core::mem::zeroed();
    let mut op: *mut d3d12_swapchain_op = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut refcount: ULONG = 0;

    if flags & !supported_flags != 0 {
        FIXME!(
            b"Ignoring flags %#x.\n\0" as *const u8 as PCHAR,
            flags & !supported_flags,
        );
    }

    if ((*swapchain).desc.Flags ^ flags) & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT as UINT != 0 {
        return E_INVALIDARG;
    }

    i = 0 as UINT;
    while i < (*swapchain).desc.BufferCount {
        ID3D12Resource_AddRef((*swapchain).buffers[i as usize]);
        refcount = ID3D12Resource_Release((*swapchain).buffers[i as usize]);
        if refcount != 0 {
            WARN!(
                b"Buffer %p has %lu references left.\n\0" as *const u8 as PCHAR,
                (*swapchain).buffers[i as usize],
                refcount,
            );
            return DXGI_ERROR_INVALID_CALL;
        }
        i = i.wrapping_add(1);
    }

    desc = core::ptr::addr_of_mut!((*swapchain).desc);
    new_desc = (*swapchain).desc;
    new_desc.Flags = flags;

    if buffer_count != 0 {
        new_desc.BufferCount = buffer_count;
    }
    if width == 0 || height == 0 {
        let mut client_rect: RECT = core::mem::zeroed();

        if GetClientRect((*swapchain).window, core::ptr::addr_of_mut!(client_rect)) == 0 {
            WARN!(
                b"Failed to get client rect, last error %#lx.\n\0" as *const u8 as PCHAR,
                GetLastError(),
            );
            return DXGI_ERROR_INVALID_CALL;
        }

        if width == 0 {
            width = client_rect.right as UINT;
        }
        if height == 0 {
            height = client_rect.bottom as UINT;
        }
    }
    new_desc.Width = width;
    new_desc.Height = height;

    if format as u64 != 0 {
        new_desc.Format = format;
    }

    if dxgi_validate_swapchain_desc(core::ptr::addr_of_mut!(new_desc)) == 0 {
        return DXGI_ERROR_INVALID_CALL;
    }

    if (*desc).Width == new_desc.Width
        && (*desc).Height == new_desc.Height
        && (*desc).Format == new_desc.Format
        && (*desc).BufferCount == new_desc.BufferCount
    {
        (*swapchain).current_buffer_index = 0;
        (*swapchain).desc.Flags = flags;
        return S_OK;
    }

    op = calloc(
        1 as size_t,
        core::mem::size_of::<d3d12_swapchain_op>() as size_t,
    ) as *mut d3d12_swapchain_op;
    if op.is_null() {
        WARN!(b"Cannot allocate memory.\n\0" as *const u8 as PCHAR);
        return E_OUTOFMEMORY;
    }

    (*op).type_ = D3D12_SWAPCHAIN_OP_RESIZE_BUFFERS;
    (*op).__bindgen_anon_1.resize_buffers.vk_memory = (*swapchain).vk_memory;
    (*swapchain).vk_memory = VK_NULL_HANDLE as VkDeviceMemory;
    memcpy(
        core::ptr::addr_of_mut!((*op).__bindgen_anon_1.resize_buffers.vk_images) as *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*swapchain).vk_images) as *const ::core::ffi::c_void,
        core::mem::size_of::<[VkImage; 16]>() as size_t,
    );
    memset(
        core::ptr::addr_of_mut!((*swapchain).vk_images) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<[VkImage; 16]>() as size_t,
    );
    (*op).__bindgen_anon_1.resize_buffers.desc = new_desc;

    EnterCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));
    list_add_tail(
        core::ptr::addr_of_mut!((*swapchain).worker_ops),
        core::ptr::addr_of_mut!((*op).entry),
    );
    WakeAllConditionVariable(core::ptr::addr_of_mut!((*swapchain).worker_cv));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*swapchain).worker_cs));

    (*swapchain).current_buffer_index = 0;

    d3d12_swapchain_destroy_d3d12_resources(swapchain);

    (*swapchain).desc = new_desc;

    return d3d12_swapchain_create_d3d12_resources(swapchain);
}

unsafe extern "system" fn d3d12_swapchain_ResizeBuffers(
    iface: *mut IDXGISwapChain4,
    buffer_count: UINT,
    width: UINT,
    height: UINT,
    format: DXGI_FORMAT,
    flags: UINT,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    WINE_TRACE!("iface %p, buffer_count %u, width %u, height %u, format %s, flags %#x.\n", iface, buffer_count, width, height, debug_dxgi_format(format), flags);
    return d3d12_swapchain_resize_buffers(swapchain, buffer_count, width, height, format, flags);
}

unsafe extern "system" fn d3d12_swapchain_ResizeTarget(
    iface: *mut IDXGISwapChain4,
    target_mode_desc: *const DXGI_MODE_DESC,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    TRACE!("iface %p, target_mode_desc %p.\n", iface, target_mode_desc);
    return dxgi_swapchain_resize_target((*swapchain).state, target_mode_desc);
}
unsafe extern "system" fn d3d12_swapchain_GetContainingOutput(
    mut iface: *mut IDXGISwapChain4,
    mut output: *mut *mut IDXGIOutput,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let mut device_parent: *mut IUnknown = core::ptr::null_mut();
    let mut factory: *mut IWineDXGIFactory = core::ptr::null_mut();
    let mut adapter: *mut IDXGIAdapter = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !(*swapchain).target.is_null() {
        *output = (*swapchain).target;
        IDXGIOutput_AddRef(*output);
        return S_OK;
    }

    device_parent = vkd3d_get_device_parent((*swapchain).device);

    hr = IUnknown_QueryInterface(
        device_parent,
        &raw const IID_IDXGIAdapter,
        &raw mut adapter as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get adapter, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDXGIAdapter_GetParent(
        adapter,
        &raw const IID_IWineDXGIFactory,
        &raw mut factory as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get factory, hr %#lx.\n", hr);
        IDXGIAdapter_Release(adapter);
        return hr;
    }

    hr = dxgi_get_output_from_window(factory, (*swapchain).window, output);
    IWineDXGIFactory_Release(factory);
    IDXGIAdapter_Release(adapter);
    return hr;
}
unsafe extern "system" fn d3d12_swapchain_GetFrameStatistics(
    iface: *mut IDXGISwapChain4,
    stats: *mut DXGI_FRAME_STATISTICS,
) -> HRESULT {
    FIXME!("iface %p, stats %p stub!\n", iface, stats);
    E_NOTIMPL
}

unsafe extern "system" fn d3d12_swapchain_GetLastPresentCount(
    iface: *mut IDXGISwapChain4,
    last_present_count: *mut UINT,
) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    *last_present_count = (*swapchain).frame_number as UINT;

    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_GetDesc1(
    iface: *mut IDXGISwapChain4,
    desc: *mut DXGI_SWAP_CHAIN_DESC1,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    TRACE!("iface %p, desc %p.\n", iface, desc);

    if desc.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    *desc = (*swapchain).desc;
    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_GetFullscreenDesc(iface: *mut IDXGISwapChain4, desc: *mut DXGI_SWAP_CHAIN_FULLSCREEN_DESC) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let mut windowed: BOOL;

    if desc.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    windowed = wined3d_swapchain_state_is_windowed((*swapchain).state);
    wined3d_mutex_unlock();

    *desc = (*swapchain).fullscreen_desc;
    (*desc).Windowed = windowed;
    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_GetHwnd(iface: *mut IDXGISwapChain4, hwnd: *mut HWND) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    if hwnd.is_null() {
        WARN!("Invalid pointer.\n");
        return DXGI_ERROR_INVALID_CALL;
    }

    *hwnd = (*swapchain).window;
    return S_OK;
}
unsafe extern "system" fn d3d12_swapchain_GetCoreWindow(iface: *mut IDXGISwapChain4, iid: REFIID, core_window: *mut *mut core::ffi::c_void) -> HRESULT {
    if !core_window.is_null() {
        *core_window = core::ptr::null_mut();
    }

    return DXGI_ERROR_INVALID_CALL;
}

unsafe extern "system" fn d3d12_swapchain_Present1(
    iface: *mut IDXGISwapChain4,
    sync_interval: UINT,
    flags: UINT,
    present_parameters: *const DXGI_PRESENT_PARAMETERS,
) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    TRACE!(
        "iface %p, sync_interval %u, flags %#x, present_parameters %p.\n",
        iface,
        sync_interval,
        flags,
        present_parameters
    );

    if !present_parameters.is_null() {
        FIXME!("Ignored present parameters %p.\n", present_parameters);
    }

    return d3d12_swapchain_present(swapchain, sync_interval, flags);
}
unsafe extern "system" fn d3d12_swapchain_IsTemporaryMonoSupported(
    iface: *mut IDXGISwapChain4,
) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (FALSE as i32)
}

unsafe extern "system" fn d3d12_swapchain_GetRestrictToOutput(iface: *mut IDXGISwapChain4, output: *mut *mut IDXGIOutput) -> HRESULT {
    let _ = iface;
    WARN!("Invalid pointer.\n");
    if output.is_null() {
        WARN!("Invalid pointer.\n");
        return E_INVALIDARG;
    }

    *output = core::ptr::null_mut();
    return E_NOTIMPL;
}
unsafe extern "system" fn d3d12_swapchain_SetBackgroundColor(
    iface: *mut IDXGISwapChain4,
    color: *const DXGI_RGBA,
) -> HRESULT {
    FIXME!("iface %p, color %p stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_GetBackgroundColor(
    iface: *mut IDXGISwapChain4,
    color: *mut DXGI_RGBA,
) -> HRESULT {
    FIXME!("iface %p, color %p stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_SetRotation(
    iface: *mut IDXGISwapChain4,
    rotation: DXGI_MODE_ROTATION,
) -> HRESULT {
    FIXME!("iface %p, rotation %#x stub!\n", iface, rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_GetRotation(
    iface: *mut IDXGISwapChain4,
    rotation: *mut DXGI_MODE_ROTATION,
) -> HRESULT {
    FIXME!("iface %p, rotation %p stub!\n", iface, rotation);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_SetSourceSize(
    iface: *mut IDXGISwapChain4,
    width: UINT,
    height: UINT,
) -> HRESULT {
    FIXME!("iface %p, width %u, height %u stub!\n", iface, width, height);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_GetSourceSize(
    iface: *mut IDXGISwapChain4,
    width: *mut UINT,
    height: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, width %p, height %p stub!\n", iface, width, height);
    E_NOTIMPL
}

pub unsafe extern "system" fn d3d12_swapchain_SetMaximumFrameLatency(iface: *mut IDXGISwapChain4, max_latency: UINT) -> HRESULT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    if ((*swapchain).desc.Flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT) == 0 {
        WARN!(b"DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT not set for swap chain %p.\n\0".as_ptr() as PCHAR, iface);
        return DXGI_ERROR_INVALID_CALL;
    }

    if max_latency == 0 {
        WARN!(b"Invalid maximum frame latency %u.\n\0".as_ptr() as PCHAR, max_latency);
        return DXGI_ERROR_INVALID_CALL;
    }

    if max_latency > (*swapchain).frame_latency {
        if ReleaseSemaphore(
            (*swapchain).frame_latency_semaphore,
            (max_latency - (*swapchain).frame_latency) as LONG,
            core::ptr::null_mut(),
        ) == 0
        {
            ERR!(b"Failed to release frame latency semaphore, last error %lu.\n\0".as_ptr() as PCHAR, GetLastError());
            return HRESULT_FROM_WIN32!(GetLastError());
        }
    }

    (*swapchain).frame_latency = max_latency;
    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_GetMaximumFrameLatency(iface: *mut IDXGISwapChain4, max_latency: *mut UINT) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    TRACE!("iface %p, max_latency %p.\n", iface, max_latency);

    if ((*swapchain).desc.Flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT) == 0 {
        WARN!("DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT not set for swap chain %p.\n", iface);
        return DXGI_ERROR_INVALID_CALL;
    }

    *max_latency = (*swapchain).frame_latency as UINT;
    return S_OK;
}

pub unsafe extern "system" fn d3d12_swapchain_GetFrameLatencyWaitableObject(iface: *mut IDXGISwapChain4) -> HANDLE {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let mut dup: HANDLE = core::ptr::null_mut();
    let mut ret: BOOL;

    if ((*swapchain).desc.Flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT) == 0 {
        WARN!(b"DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT not set for swap chain %p.\n\0".as_ptr() as *const core::ffi::c_char, iface);
        return core::ptr::null_mut();
    }

    ret = DuplicateHandle(
        GetCurrentProcess(),
        (*swapchain).frame_latency_semaphore,
        GetCurrentProcess(),
        &mut dup,
        0,
        (FALSE) as BOOL,
        DUPLICATE_SAME_ACCESS,
    );

    if ret == 0 {
        ERR!(b"Cannot duplicate handle, last error %lu.\n\0".as_ptr() as *const core::ffi::c_char, GetLastError());
        return core::ptr::null_mut();
    }

    dup
}
unsafe extern "system" fn d3d12_swapchain_SetMatrixTransform(
    iface: *mut IDXGISwapChain4,
    matrix: *const DXGI_MATRIX_3X2_F,
) -> HRESULT {
    FIXME!("iface %p, matrix %p stub!\n", iface, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_GetMatrixTransform(
    iface: *mut IDXGISwapChain4,
    matrix: *mut DXGI_MATRIX_3X2_F,
) -> HRESULT {
    FIXME!("iface %p, matrix %p stub!\n", iface, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn d3d12_swapchain_GetCurrentBackBufferIndex(iface: *mut IDXGISwapChain4) -> UINT {
    let swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);

    ASSERT!((*swapchain).current_buffer_index < (*swapchain).desc.BufferCount);
    return (*swapchain).current_buffer_index;
}

unsafe extern "system" fn d3d12_swapchain_CheckColorSpaceSupport(iface: *mut IDXGISwapChain4, colour_space: DXGI_COLOR_SPACE_TYPE, colour_space_support: *mut UINT) -> HRESULT {
    let mut support_flags: UINT = 0 as UINT;

    FIXME!("iface %p, colour_space %#x, colour_space_support %p semi-stub!\n", iface, colour_space, colour_space_support);

    if colour_space_support.is_null() {
        return E_INVALIDARG;
    }

    if colour_space as UINT == DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709 as UINT {
        support_flags |= DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT as UINT;
    }

    *colour_space_support = support_flags;
    return S_OK;
}
unsafe extern "system" fn d3d12_swapchain_SetColorSpace1(iface: *mut IDXGISwapChain4, colour_space: DXGI_COLOR_SPACE_TYPE) -> HRESULT {
    FIXME!("iface %p, colour_space %#x semi-stub!\n", iface, colour_space);

    if colour_space != DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709 {
        WARN!("Colour space %u not supported.\n", colour_space);
        return E_INVALIDARG;
    }

    return S_OK;
}

unsafe extern "system" fn d3d12_swapchain_ResizeBuffers1(
    iface: *mut IDXGISwapChain4,
    buffer_count: UINT,
    width: UINT,
    height: UINT,
    format: DXGI_FORMAT,
    flags: UINT,
    node_mask: *const UINT,
    present_queue: *const *mut IUnknown,
) -> HRESULT {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_IDXGISwapChain4(iface);
    let mut i: usize = 0;
    let mut count: usize = 0;

    TRACE!(
        "iface %p, buffer_count %u, width %u, height %u, format %s, flags %#x, node_mask %p, present_queue %p.\n",
        iface,
        buffer_count,
        width,
        height,
        debug_dxgi_format(format),
        flags,
        node_mask,
        present_queue
    );

    if node_mask.is_null() || present_queue.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    count = (if buffer_count != 0 {
        buffer_count
    } else {
        (*swapchain).desc.BufferCount
    }) as usize;
    i = 0;
    while i < count {
        if *node_mask.offset(i as isize) > 1
            || (*present_queue.offset(i as isize)).is_null()
        {
            return DXGI_ERROR_INVALID_CALL;
        }
        if *present_queue.offset(i as isize) as *mut ID3D12CommandQueue
            != (*swapchain).command_queue
        {
            FIXME!(
                "Ignoring present queue %p.\n",
                *present_queue.offset(i as isize)
            );
        }
        i = i.wrapping_add(1);
    }

    return d3d12_swapchain_resize_buffers(swapchain, buffer_count, width, height, format, flags);
}
unsafe extern "system" fn d3d12_swapchain_SetHDRMetaData(
    iface: *mut IDXGISwapChain4,
    r#type: DXGI_HDR_METADATA_TYPE,
    size: UINT,
    metadata: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, r#type %#x, size %#x, metadata %p stub!\n", iface, r#type, size, metadata);
    E_NOTIMPL
}

unsafe extern "C" fn init_vk_funcs(
    mut dxgi: *mut dxgi_vk_funcs,
    mut vk_instance: VkInstance,
    mut vk_device: VkDevice,
) -> BOOL {
    let mut vkGetInstanceProcAddr: PFN_vkGetInstanceProcAddr = None;
    let mut vkGetDeviceProcAddr: PFN_vkGetDeviceProcAddr = None;

    (*dxgi).vulkan_module = LoadLibraryA(b"vulkan-1.dll\0".as_ptr() as LPCSTR) as *mut ::core::ffi::c_void;
    vkGetInstanceProcAddr = core::mem::transmute::<FARPROC, PFN_vkGetInstanceProcAddr>(
        GetProcAddress((*dxgi).vulkan_module as HINSTANCE, b"vkGetInstanceProcAddr\0".as_ptr() as LPCSTR),
    );
    if vkGetInstanceProcAddr.is_none() {
        WINE_ERR_!(__wine_dbch_winediag, "Failed to load Vulkan.\n");
        return (FALSE) as BOOL;
    }

    vkGetDeviceProcAddr = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetDeviceProcAddr>(
        (vkGetInstanceProcAddr.unwrap_unchecked())(vk_instance, b"vkGetDeviceProcAddr\0".as_ptr() as *const ::core::ffi::c_char),
    );

    // LOAD_INSTANCE_PFN(vkCreateWin32SurfaceKHR)
    (*dxgi).p_vkCreateWin32SurfaceKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCreateWin32SurfaceKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkCreateWin32SurfaceKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCreateWin32SurfaceKHR.is_none() {
        ERR!("Failed to get instance proc vkCreateWin32SurfaceKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkDestroySurfaceKHR)
    (*dxgi).p_vkDestroySurfaceKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkDestroySurfaceKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkDestroySurfaceKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkDestroySurfaceKHR.is_none() {
        ERR!("Failed to get instance proc vkDestroySurfaceKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkGetPhysicalDeviceMemoryProperties)
    (*dxgi).p_vkGetPhysicalDeviceMemoryProperties = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetPhysicalDeviceMemoryProperties>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkGetPhysicalDeviceMemoryProperties\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetPhysicalDeviceMemoryProperties.is_none() {
        ERR!("Failed to get instance proc vkGetPhysicalDeviceMemoryProperties.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkGetPhysicalDeviceSurfaceCapabilitiesKHR)
    (*dxgi).p_vkGetPhysicalDeviceSurfaceCapabilitiesKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkGetPhysicalDeviceSurfaceCapabilitiesKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetPhysicalDeviceSurfaceCapabilitiesKHR.is_none() {
        ERR!("Failed to get instance proc vkGetPhysicalDeviceSurfaceCapabilitiesKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkGetPhysicalDeviceSurfaceFormatsKHR)
    (*dxgi).p_vkGetPhysicalDeviceSurfaceFormatsKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetPhysicalDeviceSurfaceFormatsKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkGetPhysicalDeviceSurfaceFormatsKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetPhysicalDeviceSurfaceFormatsKHR.is_none() {
        ERR!("Failed to get instance proc vkGetPhysicalDeviceSurfaceFormatsKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkGetPhysicalDeviceSurfacePresentModesKHR)
    (*dxgi).p_vkGetPhysicalDeviceSurfacePresentModesKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetPhysicalDeviceSurfacePresentModesKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkGetPhysicalDeviceSurfacePresentModesKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetPhysicalDeviceSurfacePresentModesKHR.is_none() {
        ERR!("Failed to get instance proc vkGetPhysicalDeviceSurfacePresentModesKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkGetPhysicalDeviceSurfaceSupportKHR)
    (*dxgi).p_vkGetPhysicalDeviceSurfaceSupportKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetPhysicalDeviceSurfaceSupportKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkGetPhysicalDeviceSurfaceSupportKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetPhysicalDeviceSurfaceSupportKHR.is_none() {
        ERR!("Failed to get instance proc vkGetPhysicalDeviceSurfaceSupportKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_INSTANCE_PFN(vkGetPhysicalDeviceWin32PresentationSupportKHR)
    (*dxgi).p_vkGetPhysicalDeviceWin32PresentationSupportKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetPhysicalDeviceWin32PresentationSupportKHR>(
        vkGetInstanceProcAddr.unwrap_unchecked()(vk_instance, b"vkGetPhysicalDeviceWin32PresentationSupportKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetPhysicalDeviceWin32PresentationSupportKHR.is_none() {
        ERR!("Failed to get instance proc vkGetPhysicalDeviceWin32PresentationSupportKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }

    // LOAD_DEVICE_PFN(vkAcquireNextImageKHR)
    (*dxgi).p_vkAcquireNextImageKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkAcquireNextImageKHR>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkAcquireNextImageKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkAcquireNextImageKHR.is_none() {
        ERR!("Failed to get device proc vkAcquireNextImageKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkAllocateCommandBuffers)
    (*dxgi).p_vkAllocateCommandBuffers = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkAllocateCommandBuffers>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkAllocateCommandBuffers\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkAllocateCommandBuffers.is_none() {
        ERR!("Failed to get device proc vkAllocateCommandBuffers.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkAllocateMemory)
    (*dxgi).p_vkAllocateMemory = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkAllocateMemory>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkAllocateMemory\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkAllocateMemory.is_none() {
        ERR!("Failed to get device proc vkAllocateMemory.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkBeginCommandBuffer)
    (*dxgi).p_vkBeginCommandBuffer = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkBeginCommandBuffer>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkBeginCommandBuffer\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkBeginCommandBuffer.is_none() {
        ERR!("Failed to get device proc vkBeginCommandBuffer.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkBindImageMemory)
    (*dxgi).p_vkBindImageMemory = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkBindImageMemory>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkBindImageMemory\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkBindImageMemory.is_none() {
        ERR!("Failed to get device proc vkBindImageMemory.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCmdBlitImage)
    (*dxgi).p_vkCmdBlitImage = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCmdBlitImage>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCmdBlitImage\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCmdBlitImage.is_none() {
        ERR!("Failed to get device proc vkCmdBlitImage.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCmdPipelineBarrier)
    (*dxgi).p_vkCmdPipelineBarrier = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCmdPipelineBarrier>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCmdPipelineBarrier\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCmdPipelineBarrier.is_none() {
        ERR!("Failed to get device proc vkCmdPipelineBarrier.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCreateCommandPool)
    (*dxgi).p_vkCreateCommandPool = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCreateCommandPool>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCreateCommandPool\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCreateCommandPool.is_none() {
        ERR!("Failed to get device proc vkCreateCommandPool.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCreateFence)
    (*dxgi).p_vkCreateFence = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCreateFence>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCreateFence\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCreateFence.is_none() {
        ERR!("Failed to get device proc vkCreateFence.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCreateImage)
    (*dxgi).p_vkCreateImage = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCreateImage>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCreateImage\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCreateImage.is_none() {
        ERR!("Failed to get device proc vkCreateImage.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCreateSemaphore)
    (*dxgi).p_vkCreateSemaphore = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCreateSemaphore>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCreateSemaphore\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCreateSemaphore.is_none() {
        ERR!("Failed to get device proc vkCreateSemaphore.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkCreateSwapchainKHR)
    (*dxgi).p_vkCreateSwapchainKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkCreateSwapchainKHR>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkCreateSwapchainKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkCreateSwapchainKHR.is_none() {
        ERR!("Failed to get device proc vkCreateSwapchainKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkDestroyCommandPool)
    (*dxgi).p_vkDestroyCommandPool = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkDestroyCommandPool>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkDestroyCommandPool\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkDestroyCommandPool.is_none() {
        ERR!("Failed to get device proc vkDestroyCommandPool.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkDestroyFence)
    (*dxgi).p_vkDestroyFence = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkDestroyFence>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkDestroyFence\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkDestroyFence.is_none() {
        ERR!("Failed to get device proc vkDestroyFence.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkDestroyImage)
    (*dxgi).p_vkDestroyImage = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkDestroyImage>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkDestroyImage\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkDestroyImage.is_none() {
        ERR!("Failed to get device proc vkDestroyImage.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkDestroySemaphore)
    (*dxgi).p_vkDestroySemaphore = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkDestroySemaphore>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkDestroySemaphore\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkDestroySemaphore.is_none() {
        ERR!("Failed to get device proc vkDestroySemaphore.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkDestroySwapchainKHR)
    (*dxgi).p_vkDestroySwapchainKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkDestroySwapchainKHR>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkDestroySwapchainKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkDestroySwapchainKHR.is_none() {
        ERR!("Failed to get device proc vkDestroySwapchainKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkEndCommandBuffer)
    (*dxgi).p_vkEndCommandBuffer = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkEndCommandBuffer>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkEndCommandBuffer\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkEndCommandBuffer.is_none() {
        ERR!("Failed to get device proc vkEndCommandBuffer.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkFreeMemory)
    (*dxgi).p_vkFreeMemory = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkFreeMemory>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkFreeMemory\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkFreeMemory.is_none() {
        ERR!("Failed to get device proc vkFreeMemory.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkResetCommandBuffer)
    (*dxgi).p_vkResetCommandBuffer = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkResetCommandBuffer>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkResetCommandBuffer\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkResetCommandBuffer.is_none() {
        ERR!("Failed to get device proc vkResetCommandBuffer.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkGetImageMemoryRequirements)
    (*dxgi).p_vkGetImageMemoryRequirements = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetImageMemoryRequirements>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkGetImageMemoryRequirements\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetImageMemoryRequirements.is_none() {
        ERR!("Failed to get device proc vkGetImageMemoryRequirements.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkGetSwapchainImagesKHR)
    (*dxgi).p_vkGetSwapchainImagesKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkGetSwapchainImagesKHR>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkGetSwapchainImagesKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkGetSwapchainImagesKHR.is_none() {
        ERR!("Failed to get device proc vkGetSwapchainImagesKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkQueuePresentKHR)
    (*dxgi).p_vkQueuePresentKHR = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkQueuePresentKHR>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkQueuePresentKHR\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkQueuePresentKHR.is_none() {
        ERR!("Failed to get device proc vkQueuePresentKHR.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkQueueSubmit)
    (*dxgi).p_vkQueueSubmit = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkQueueSubmit>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkQueueSubmit\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkQueueSubmit.is_none() {
        ERR!("Failed to get device proc vkQueueSubmit.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkQueueWaitIdle)
    (*dxgi).p_vkQueueWaitIdle = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkQueueWaitIdle>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkQueueWaitIdle\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkQueueWaitIdle.is_none() {
        ERR!("Failed to get device proc vkQueueWaitIdle.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkResetFences)
    (*dxgi).p_vkResetFences = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkResetFences>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkResetFences\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkResetFences.is_none() {
        ERR!("Failed to get device proc vkResetFences.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }
    // LOAD_DEVICE_PFN(vkWaitForFences)
    (*dxgi).p_vkWaitForFences = core::mem::transmute::<PFN_vkVoidFunction, PFN_vkWaitForFences>(
        vkGetDeviceProcAddr.unwrap_unchecked()(vk_device, b"vkWaitForFences\0".as_ptr() as *const ::core::ffi::c_char),
    );
    if (*dxgi).p_vkWaitForFences.is_none() {
        ERR!("Failed to get device proc vkWaitForFences.\n");
        FreeLibrary((*dxgi).vulkan_module as HMODULE);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d3d12_swapchain_from_wined3d_swapchain_state_parent(
    mut parent: *mut wined3d_swapchain_state_parent,
) -> *mut d3d12_swapchain {
    return (parent as usize).wrapping_sub(
        core::mem::offset_of!(d3d12_swapchain, state_parent),
    ) as *mut d3d12_swapchain;
}

unsafe extern "C" fn d3d12_swapchain_windowed_state_changed(parent: *mut wined3d_swapchain_state_parent, windowed: BOOL) {
    let mut swapchain: *mut d3d12_swapchain = d3d12_swapchain_from_wined3d_swapchain_state_parent(parent);

    if windowed != 0 && !(*swapchain).target.is_null() {
        IDXGIOutput_Release((*swapchain).target);
        (*swapchain).target = core::ptr::null_mut();
    }
}

unsafe extern "C" fn d3d12_swapchain_init(
    swapchain: *mut d3d12_swapchain,
    factory: *mut IWineDXGIFactory,
    device: *mut ID3D12Device,
    queue: *mut ID3D12CommandQueue,
    window: HWND,
    swapchain_desc: *const DXGI_SWAP_CHAIN_DESC1,
    fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
) -> HRESULT {
    let vk_funcs: *const dxgi_vk_funcs = &raw const (*swapchain).vk_funcs;
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();
    let mut surface_desc: VkWin32SurfaceCreateInfoKHR = core::mem::zeroed();
    let mut vk_physical_device: VkPhysicalDevice = core::ptr::null_mut();
    let mut dxgi_factory: *mut dxgi_factory = core::ptr::null_mut();
    let mut fence_desc: VkFenceCreateInfo = core::mem::zeroed();
    let mut queue_family_index: uint32_t = 0;
    let mut vk_surface: VkSurfaceKHR = 0;
    let mut vk_instance: VkInstance = core::ptr::null_mut();
    let mut output: *mut IDXGIOutput = core::ptr::null_mut();
    let mut supported: VkBool32 = 0;
    let mut vk_device: VkDevice = core::ptr::null_mut();
    let mut vk_fence: VkFence = 0;
    let mut fullscreen: bool = false;
    let mut vr: VkResult = 0 as _;
    let mut hr: HRESULT = 0;

    if window == GetDesktopWindow() {
        WARN!(b"D3D12 swapchain cannot be created on desktop window.\n\0".as_ptr() as PCHAR);
        return E_ACCESSDENIED;
    }

    (*swapchain).IDXGISwapChain4_iface.lpVtbl = &raw const d3d12_swapchain_vtbl;
    (*swapchain).state_parent.ops = &raw const d3d12_swapchain_state_parent_ops;
    (*swapchain).refcount = 1 as _;

    (*swapchain).window = window;
    (*swapchain).desc = *swapchain_desc;
    (*swapchain).backend_desc = *swapchain_desc;
    (*swapchain).fullscreen_desc = *fullscreen_desc;

    (*swapchain).present_mode = VK_PRESENT_MODE_FIFO_KHR as _;

    match (*swapchain_desc).SwapEffect as u32 {
        DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL | DXGI_SWAP_EFFECT_FLIP_DISCARD => {
            FIXME!(b"Ignoring swap effect %#x.\n\0".as_ptr() as PCHAR, (*swapchain_desc).SwapEffect);
        }
        _ => {
            WARN!(b"Invalid swap effect %#x.\n\0".as_ptr() as PCHAR, (*swapchain_desc).SwapEffect);
            return DXGI_ERROR_INVALID_CALL;
        }
    }

    hr = dxgi_get_output_from_window(factory, window, &raw mut output);
    if hr < 0 {
        WARN!(b"Failed to get output from window %p, hr %#lx.\n\0".as_ptr() as PCHAR, window, hr);
        return hr;
    }

    hr = wined3d_swapchain_desc_from_dxgi(&raw mut wined3d_desc, output, window, swapchain_desc, fullscreen_desc);
    if hr < 0 {
        IDXGIOutput_Release(output);
        return hr;
    }

    fullscreen = wined3d_desc.windowed == 0;
    wined3d_desc.windowed = TRUE as BOOL;

    dxgi_factory = unsafe_impl_from_IDXGIFactory(factory as *mut IDXGIFactory);
    hr = wined3d_swapchain_state_create(
        &raw mut wined3d_desc,
        window,
        (*dxgi_factory).wined3d,
        &raw mut (*swapchain).state_parent,
        &raw mut (*swapchain).state,
    );
    if hr < 0 {
        IDXGIOutput_Release(output);
        return hr;
    }

    wined3d_swapchain_state_get_size((*swapchain).state, &raw mut (*swapchain).desc.Width, &raw mut (*swapchain).desc.Height);

    if fullscreen {
        wined3d_desc.windowed = FALSE as BOOL;
        hr = wined3d_swapchain_state_set_fullscreen((*swapchain).state, &raw mut wined3d_desc, core::ptr::null());
        if hr < 0 {
            wined3d_swapchain_state_destroy((*swapchain).state);
            IDXGIOutput_Release(output);
            return hr;
        }

        (*swapchain).target = output;
    } else {
        IDXGIOutput_Release(output);
    }

    if (*swapchain_desc).BufferUsage & !(DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT) as DXGI_USAGE != 0 {
        FIXME!(
            b"Ignoring buffer usage %#x.\n\0".as_ptr() as PCHAR,
            (*swapchain_desc).BufferUsage & !(DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT) as DXGI_USAGE,
        );
    }
    if (*swapchain_desc).Scaling as u32 != DXGI_SCALING_STRETCH as u32
        && (*swapchain_desc).Scaling as u32 != DXGI_SCALING_NONE as u32
    {
        FIXME!(b"Ignoring scaling %#x.\n\0".as_ptr() as PCHAR, (*swapchain_desc).Scaling as u32);
    }
    if (*swapchain_desc).AlphaMode as u32 != 0
        && (*swapchain_desc).AlphaMode as u32 != DXGI_ALPHA_MODE_IGNORE as u32
    {
        FIXME!(b"Ignoring alpha mode %#x.\n\0".as_ptr() as PCHAR, (*swapchain_desc).AlphaMode as u32);
    }
    if (*swapchain_desc).Flags & !(DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT) as UINT != 0 {
        FIXME!(b"Ignoring swapchain flags %#x.\n\0".as_ptr() as PCHAR, (*swapchain_desc).Flags);
    }

    if (*fullscreen_desc).RefreshRate.Numerator != 0 || (*fullscreen_desc).RefreshRate.Denominator != 0 {
        FIXME!(b"Ignoring refresh rate.\n\0".as_ptr() as PCHAR);
    }
    if (*fullscreen_desc).ScanlineOrdering as u32 != 0 {
        FIXME!(b"Unhandled scanline ordering %#x.\n\0".as_ptr() as PCHAR, (*fullscreen_desc).ScanlineOrdering as u32);
    }
    if (*fullscreen_desc).Scaling as u32 != 0 {
        FIXME!(b"Unhandled mode scaling %#x.\n\0".as_ptr() as PCHAR, (*fullscreen_desc).Scaling as u32);
    }

    vk_instance = vkd3d_instance_get_vk_instance(vkd3d_instance_from_device(device));
    vk_physical_device = vkd3d_get_vk_physical_device(device);
    vk_device = vkd3d_get_vk_device(device);

    (*swapchain).vk_instance = vk_instance;
    (*swapchain).vk_device = vk_device;
    (*swapchain).vk_physical_device = vk_physical_device;

    if init_vk_funcs(&raw mut (*swapchain).vk_funcs, vk_instance, vk_device) == 0 {
        wined3d_swapchain_state_destroy((*swapchain).state);
        return E_FAIL;
    }

    wined3d_private_store_init(&raw mut (*swapchain).private_store);

    InitializeCriticalSection(&raw mut (*swapchain).worker_cs);
    InitializeConditionVariable(&raw mut (*swapchain).worker_cv);
    (*swapchain).worker_running = true;
    list_init(&raw mut (*swapchain).worker_ops);

    surface_desc.sType = VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR as _;
    surface_desc.pNext = core::ptr::null();
    surface_desc.flags = 0 as _;
    surface_desc.hinstance = GetModuleHandleA(b"dxgi.dll\0".as_ptr() as LPCSTR) as HINSTANCE;
    surface_desc.hwnd = window;
    vr = (*vk_funcs).p_vkCreateWin32SurfaceKHR.unwrap_unchecked()(
        vk_instance,
        &raw const surface_desc,
        core::ptr::null(),
        &raw mut vk_surface,
    );
    if (vr as i32) < 0 {
        WARN!(b"Failed to create Vulkan surface, vr %d.\n\0".as_ptr() as PCHAR, vr as i32);
        d3d12_swapchain_destroy(swapchain);
        return hresult_from_vk_result(vr);
    }
    (*swapchain).vk_surface = vk_surface;

    queue_family_index = vkd3d_get_vk_queue_family_index(queue);
    vr = (*vk_funcs).p_vkGetPhysicalDeviceSurfaceSupportKHR.unwrap_unchecked()(
        vk_physical_device,
        queue_family_index,
        vk_surface,
        &raw mut supported,
    );
    if (vr as i32) < 0 || supported == 0 {
        d3d12_swapchain_destroy(swapchain);
        return DXGI_ERROR_UNSUPPORTED;
    }

    (*swapchain).command_queue = queue;
    ID3D12CommandQueue_AddRef((*swapchain).command_queue);
    (*swapchain).device = device;
    ID3D12Device_AddRef((*swapchain).device);

    hr = d3d12_swapchain_create_d3d12_resources(swapchain);
    if hr < 0 {
        d3d12_swapchain_destroy(swapchain);
        return hr;
    }

    hr = d3d12_swapchain_create_vulkan_resources(swapchain);
    if hr < 0 {
        d3d12_swapchain_destroy(swapchain);
        return hr;
    }

    fence_desc.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO as _;
    fence_desc.pNext = core::ptr::null();
    fence_desc.flags = 0 as _;
    vr = (*vk_funcs).p_vkCreateFence.unwrap_unchecked()(
        vk_device,
        &raw const fence_desc,
        core::ptr::null(),
        &raw mut vk_fence,
    );
    if (vr as i32) < 0 {
        WARN!(b"Failed to create Vulkan fence, vr %d.\n\0".as_ptr() as PCHAR, vr as i32);
        d3d12_swapchain_destroy(swapchain);
        return hresult_from_vk_result(vr);
    }
    (*swapchain).vk_fence = vk_fence;

    (*swapchain).current_buffer_index = 0 as _;

    if (*swapchain_desc).Flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT as UINT != 0 {
        (*swapchain).frame_latency = 1 as _;
    } else {
        (*swapchain).frame_latency = 3 as _;
    }

    (*swapchain).frame_latency_semaphore = CreateSemaphoreW(
        core::ptr::null_mut(),
        (*swapchain).frame_latency as LONG,
        LONG_MAX as LONG,
        core::ptr::null(),
    );
    if (*swapchain).frame_latency_semaphore.is_null() {
        hr = HRESULT_FROM_WIN32!(GetLastError());
        WARN!(b"Failed to create frame latency semaphore, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        d3d12_swapchain_destroy(swapchain);
        return hr;
    }

    hr = ID3D12Device_CreateFence(
        device,
        0 as UINT64,
        0,
        &raw const IID_ID3D12Fence,
        &raw mut (*swapchain).present_fence as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!(b"Failed to create present fence, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        d3d12_swapchain_destroy(swapchain);
        return hr;
    }

    (*swapchain).factory = factory;
    IWineDXGIFactory_AddRef((*swapchain).factory);

    (*swapchain).worker_thread = CreateThread(
        core::ptr::null_mut(),
        0 as DWORD,
        Some(d3d12_swapchain_worker_proc),
        swapchain as PVOID,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    if (*swapchain).worker_thread.is_null() {
        hr = HRESULT_FROM_WIN32!(GetLastError());
        WARN!(b"Failed to create worker thread, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        d3d12_swapchain_destroy(swapchain);
        return hr;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d12_swapchain_create(
    factory: *mut IWineDXGIFactory,
    queue: *mut ID3D12CommandQueue,
    window: HWND,
    swapchain_desc: *const DXGI_SWAP_CHAIN_DESC1,
    fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
    swapchain: *mut *mut IDXGISwapChain1,
) -> HRESULT {
    let mut queue_desc: D3D12_COMMAND_QUEUE_DESC;
    let mut object: *mut d3d12_swapchain;
    let mut device: *mut ID3D12Device = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*swapchain_desc).Format == DXGI_FORMAT_UNKNOWN {
        return DXGI_ERROR_INVALID_CALL;
    }

    queue_desc = ID3D12CommandQueue_GetDesc(queue);
    if queue_desc.Type != D3D12_COMMAND_LIST_TYPE_DIRECT {
        return DXGI_ERROR_INVALID_CALL;
    }

    object = calloc(
        1,
        ::core::mem::size_of::<d3d12_swapchain>(),
    ) as *mut d3d12_swapchain;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = ID3D12CommandQueue_GetDevice(
        queue,
        &raw const IID_ID3D12Device,
        &raw mut device as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("Failed to get d3d12 device, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = d3d12_swapchain_init(
        object,
        factory,
        device,
        queue,
        window,
        swapchain_desc,
        fullscreen_desc,
    );
    ID3D12Device_Release(device);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *swapchain = &raw mut (*object).IDXGISwapChain4_iface as *mut IDXGISwapChain1;

    return S_OK;
}

// COM vtable tables — generated from swapchain.c by vtbl_gen.py
/// swapchain.c:866 `static const IDXGISwapChain4Vtbl d3d11_swapchain_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_swapchain_vtbl: IDXGISwapChain4Vtbl = IDXGISwapChain4Vtbl {
    QueryInterface: Some(d3d11_swapchain_QueryInterface),
    AddRef: Some(d3d11_swapchain_AddRef),
    Release: Some(d3d11_swapchain_Release),
    SetPrivateData: Some(d3d11_swapchain_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_swapchain_SetPrivateDataInterface),
    GetPrivateData: Some(d3d11_swapchain_GetPrivateData),
    GetParent: Some(d3d11_swapchain_GetParent),
    GetDevice: Some(d3d11_swapchain_GetDevice),
    Present: Some(d3d11_swapchain_Present),
    GetBuffer: Some(d3d11_swapchain_GetBuffer),
    SetFullscreenState: Some(d3d11_swapchain_SetFullscreenState),
    GetFullscreenState: Some(d3d11_swapchain_GetFullscreenState),
    GetDesc: Some(d3d11_swapchain_GetDesc),
    ResizeBuffers: Some(d3d11_swapchain_ResizeBuffers),
    ResizeTarget: Some(d3d11_swapchain_ResizeTarget),
    GetContainingOutput: Some(d3d11_swapchain_GetContainingOutput),
    GetFrameStatistics: Some(d3d11_swapchain_GetFrameStatistics),
    GetLastPresentCount: Some(d3d11_swapchain_GetLastPresentCount),
    GetDesc1: Some(d3d11_swapchain_GetDesc1),
    GetFullscreenDesc: Some(d3d11_swapchain_GetFullscreenDesc),
    GetHwnd: Some(d3d11_swapchain_GetHwnd),
    GetCoreWindow: Some(d3d11_swapchain_GetCoreWindow),
    Present1: Some(d3d11_swapchain_Present1),
    IsTemporaryMonoSupported: Some(d3d11_swapchain_IsTemporaryMonoSupported),
    GetRestrictToOutput: Some(d3d11_swapchain_GetRestrictToOutput),
    SetBackgroundColor: Some(d3d11_swapchain_SetBackgroundColor),
    GetBackgroundColor: Some(d3d11_swapchain_GetBackgroundColor),
    SetRotation: Some(d3d11_swapchain_SetRotation),
    GetRotation: Some(d3d11_swapchain_GetRotation),
    SetSourceSize: Some(d3d11_swapchain_SetSourceSize),
    GetSourceSize: Some(d3d11_swapchain_GetSourceSize),
    SetMaximumFrameLatency: Some(d3d11_swapchain_SetMaximumFrameLatency),
    GetMaximumFrameLatency: Some(d3d11_swapchain_GetMaximumFrameLatency),
    GetFrameLatencyWaitableObject: Some(d3d11_swapchain_GetFrameLatencyWaitableObject),
    SetMatrixTransform: Some(d3d11_swapchain_SetMatrixTransform),
    GetMatrixTransform: Some(d3d11_swapchain_GetMatrixTransform),
    GetCurrentBackBufferIndex: Some(d3d11_swapchain_GetCurrentBackBufferIndex),
    CheckColorSpaceSupport: Some(d3d11_swapchain_CheckColorSpaceSupport),
    SetColorSpace1: Some(d3d11_swapchain_SetColorSpace1),
    ResizeBuffers1: Some(d3d11_swapchain_ResizeBuffers1),
    SetHDRMetaData: Some(d3d11_swapchain_SetHDRMetaData),
};

/// swapchain.c:3029 `static const IDXGISwapChain4Vtbl d3d12_swapchain_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d12_swapchain_vtbl: IDXGISwapChain4Vtbl = IDXGISwapChain4Vtbl {
    QueryInterface: Some(d3d12_swapchain_QueryInterface),
    AddRef: Some(d3d12_swapchain_AddRef),
    Release: Some(d3d12_swapchain_Release),
    SetPrivateData: Some(d3d12_swapchain_SetPrivateData),
    SetPrivateDataInterface: Some(d3d12_swapchain_SetPrivateDataInterface),
    GetPrivateData: Some(d3d12_swapchain_GetPrivateData),
    GetParent: Some(d3d12_swapchain_GetParent),
    GetDevice: Some(d3d12_swapchain_GetDevice),
    Present: Some(d3d12_swapchain_Present),
    GetBuffer: Some(d3d12_swapchain_GetBuffer),
    SetFullscreenState: Some(d3d12_swapchain_SetFullscreenState),
    GetFullscreenState: Some(d3d12_swapchain_GetFullscreenState),
    GetDesc: Some(d3d12_swapchain_GetDesc),
    ResizeBuffers: Some(d3d12_swapchain_ResizeBuffers),
    ResizeTarget: Some(d3d12_swapchain_ResizeTarget),
    GetContainingOutput: Some(d3d12_swapchain_GetContainingOutput),
    GetFrameStatistics: Some(d3d12_swapchain_GetFrameStatistics),
    GetLastPresentCount: Some(d3d12_swapchain_GetLastPresentCount),
    GetDesc1: Some(d3d12_swapchain_GetDesc1),
    GetFullscreenDesc: Some(d3d12_swapchain_GetFullscreenDesc),
    GetHwnd: Some(d3d12_swapchain_GetHwnd),
    GetCoreWindow: Some(d3d12_swapchain_GetCoreWindow),
    Present1: Some(d3d12_swapchain_Present1),
    IsTemporaryMonoSupported: Some(d3d12_swapchain_IsTemporaryMonoSupported),
    GetRestrictToOutput: Some(d3d12_swapchain_GetRestrictToOutput),
    SetBackgroundColor: Some(d3d12_swapchain_SetBackgroundColor),
    GetBackgroundColor: Some(d3d12_swapchain_GetBackgroundColor),
    SetRotation: Some(d3d12_swapchain_SetRotation),
    GetRotation: Some(d3d12_swapchain_GetRotation),
    SetSourceSize: Some(d3d12_swapchain_SetSourceSize),
    GetSourceSize: Some(d3d12_swapchain_GetSourceSize),
    SetMaximumFrameLatency: Some(d3d12_swapchain_SetMaximumFrameLatency),
    GetMaximumFrameLatency: Some(d3d12_swapchain_GetMaximumFrameLatency),
    GetFrameLatencyWaitableObject: Some(d3d12_swapchain_GetFrameLatencyWaitableObject),
    SetMatrixTransform: Some(d3d12_swapchain_SetMatrixTransform),
    GetMatrixTransform: Some(d3d12_swapchain_GetMatrixTransform),
    GetCurrentBackBufferIndex: Some(d3d12_swapchain_GetCurrentBackBufferIndex),
    CheckColorSpaceSupport: Some(d3d12_swapchain_CheckColorSpaceSupport),
    SetColorSpace1: Some(d3d12_swapchain_SetColorSpace1),
    ResizeBuffers1: Some(d3d12_swapchain_ResizeBuffers1),
    SetHDRMetaData: Some(d3d12_swapchain_SetHDRMetaData),
};

#[no_mangle]
pub unsafe extern "C" fn dxgi_validate_swapchain_fullscreen_desc(desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC) -> BOOL {
    if !desc.is_null() && (*desc).Windowed == 0 {
        if !((*desc).ScanlineOrdering as ::core::ffi::c_uint
            >= DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*desc).ScanlineOrdering as ::core::ffi::c_uint
                <= DXGI_MODE_SCANLINE_ORDER_LOWER_FIELD_FIRST as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            WINE_WARN!("Invalid scaline order %#x.\n", (*desc).ScanlineOrdering as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
        if !((*desc).Scaling as ::core::ffi::c_uint
            >= DXGI_MODE_SCALING_UNSPECIFIED as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*desc).Scaling as ::core::ffi::c_uint
                <= DXGI_MODE_SCALING_STRETCHED as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            WINE_WARN!("Invalid scaling %#x.\n", (*desc).Scaling as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}
