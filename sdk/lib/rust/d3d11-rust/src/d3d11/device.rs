// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3d11::buffer::d3d_buffer_create;
use crate::d3d11::r#async::d3d_query_create;
use crate::d3d11::decoder::d3d_video_decoder_create;
use crate::d3d11::buffer::unsafe_impl_from_ID3D10Buffer;
use crate::d3d11::r#async::unsafe_impl_from_ID3D10Query;
use crate::d3d11::r#async::unsafe_impl_from_ID3D11Asynchronous;
use crate::d3d11::buffer::unsafe_impl_from_ID3D11Buffer;
use crate::d3d11::r#async::unsafe_impl_from_ID3D11Query;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_40 {
    pub rtype: wined3d_resource_type,
    pub bind_flags: ::core::ffi::c_uint,
    pub usage: ::core::ffi::c_uint,
    pub flag: D3D11_FORMAT_SUPPORT,
}

#[no_mangle]
pub static mut d3d_null_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_null_wined3d_object_destroyed
                as unsafe extern "system" fn(*mut ::core::ffi::c_void) -> (),
        ),
    }
};

static mut d3d_wined3d_device_parent_ops: wined3d_device_parent_ops = unsafe {
    wined3d_device_parent_ops {
        wined3d_device_created: Some(
            device_parent_wined3d_device_created
                as unsafe extern "C" fn(*mut wined3d_device_parent, *mut wined3d_device) -> (),
        ),
        mode_changed: Some(
            device_parent_mode_changed as unsafe extern "C" fn(*mut wined3d_device_parent) -> (),
        ),
        activate: Some(
            device_parent_activate as unsafe extern "C" fn(*mut wined3d_device_parent, BOOL) -> (),
        ),
        texture_sub_resource_created: Some(
            device_parent_texture_sub_resource_created
                as unsafe extern "C" fn(
                    *mut wined3d_device_parent,
                    wined3d_resource_type,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut *mut ::core::ffi::c_void,
                    *mut *const wined3d_parent_ops,
                ) -> HRESULT,
        ),
    }
};
unsafe extern "C" fn d3d_array_reserve(elements: *mut *mut core::ffi::c_void, capacity: *mut SIZE_T, count: SIZE_T, size: SIZE_T) -> BOOL {
    let mut max_capacity: SIZE_T;
    let mut new_capacity: SIZE_T;
    let mut new_elements: *mut core::ffi::c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!(0 as SIZE_T)).wrapping_div(size);
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = max!(1 as SIZE_T, *capacity);
    while new_capacity < count && new_capacity <= max_capacity.wrapping_div(2 as SIZE_T) {
        new_capacity = new_capacity.wrapping_mul(2 as SIZE_T);
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = realloc(*elements, (new_capacity.wrapping_mul(size)) as _);
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}
unsafe extern "system" fn d3d_null_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {}
unsafe extern "C" fn d3d_device_is_d3d10_active(device: *mut d3d_device) -> BOOL {
    ((*device).state.is_null()
        || IsEqualGUID!(&(*(*device).state).emulated_interface, &IID_ID3D10Device)
        || IsEqualGUID!(&(*(*device).state).emulated_interface, &IID_ID3D10Device1)) as BOOL
}
unsafe extern "C" fn d3d_feature_level_from_wined3d(level: wined3d_feature_level) -> D3D_FEATURE_LEVEL {
    return level as D3D_FEATURE_LEVEL;
}
unsafe extern "C" fn impl_from_ID3DDeviceContextState(iface: *mut ID3DDeviceContextState) -> *mut d3d_device_context_state {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d_device_context_state, ID3DDeviceContextState_iface)) as *mut d3d_device_context_state
}

unsafe extern "system" fn d3d_device_context_state_QueryInterface(
    iface: *mut ID3DDeviceContextState,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, &IID_ID3DDeviceContextState)
        || IsEqualGUID!(iid, &IID_ID3D11DeviceChild)
        || IsEqualGUID!(iid, &IID_IUnknown)
    {
        ID3DDeviceContextState_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR,
        debugstr_guid(iid),
    );
    *out = core::ptr::null_mut();

    E_NOINTERFACE
}
unsafe extern "C" fn d3d_device_context_state_private_addref(state: *mut d3d_device_context_state) -> ULONG {
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*state).private_refcount)) as ULONG;

    refcount
}

unsafe extern "system" fn d3d_device_context_state_AddRef(iface: *mut ID3DDeviceContextState) -> ULONG {
    let state: *mut d3d_device_context_state = impl_from_ID3DDeviceContextState(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*state).refcount) as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 1 {
        d3d_device_context_state_private_addref(state);
        ID3D11Device5_AddRef((*state).device);
    }

    refcount
}
unsafe extern "C" fn d3d_device_remove_context_state(device: *mut d3d_device, state: *mut d3d_device_context_state) {
    let mut i: core::ffi::c_uint = 0;
    while (i as SIZE_T) < (*device).context_state_count {
        if *(*device).context_states.offset(i as isize) != state {
            i = i.wrapping_add(1);
            continue;
        }
        if (i as SIZE_T) != (*device).context_state_count.wrapping_sub(1) {
            *(*device).context_states.offset(i as isize) = *(*device)
                .context_states
                .offset((*device).context_state_count.wrapping_sub(1) as isize);
        }
        (*device).context_state_count = (*device).context_state_count.wrapping_sub(1);
        break;
    }
}
unsafe extern "C" fn d3d_device_context_state_private_release(state: *mut d3d_device_context_state) {
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*state).private_refcount)) as ULONG;
    let mut entry: *mut d3d_device_context_state_entry = core::ptr::null_mut();
    let mut device: *mut d3d_device = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;

    if refcount == 0 {
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*state).private_store));
        i = 0;
        while (i as SIZE_T) < (*state).entry_count {
            entry = (*state).entries.add(i as usize);
            device = (*entry).device;

            if (*entry).wined3d_state != wined3d_device_get_state((*device).wined3d_device) {
                wined3d_state_destroy((*entry).wined3d_state);
            }

            d3d_device_remove_context_state(device, state);
            i = i.wrapping_add(1);
        }
        free((*state).entries as *mut core::ffi::c_void);
        wined3d_device_decref((*state).wined3d_device);
        free(state as *mut core::ffi::c_void);
    }
}

unsafe extern "system" fn d3d_device_context_state_Release(iface: *mut ID3DDeviceContextState) -> ULONG {
    let state: *mut d3d_device_context_state = impl_from_ID3DDeviceContextState(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*state).refcount as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        ID3D11Device5_Release((*state).device);
        d3d_device_context_state_private_release(state);
    }

    refcount
}

unsafe extern "system" fn d3d_device_context_state_GetDevice(iface: *mut ID3DDeviceContextState, device: *mut *mut ID3D11Device) {
    let state: *mut d3d_device_context_state = impl_from_ID3DDeviceContextState(iface);
    *device = (*state).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d_device_context_state_GetPrivateData(iface: *mut ID3DDeviceContextState, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let state: *mut d3d_device_context_state = impl_from_ID3DDeviceContextState(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*state).private_store), guid, data_size, data);
}
unsafe extern "system" fn d3d_device_context_state_SetPrivateData(iface: *mut ID3DDeviceContextState, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let state: *mut d3d_device_context_state = impl_from_ID3DDeviceContextState(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*state).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d_device_context_state_SetPrivateDataInterface(iface: *mut ID3DDeviceContextState, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let state: *mut d3d_device_context_state = impl_from_ID3DDeviceContextState(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*state).private_store), guid, data);
}
unsafe extern "C" fn d3d_device_context_state_get_entry(
    state: *mut d3d_device_context_state,
    device: *mut d3d_device,
) -> *mut d3d_device_context_state_entry {
    let mut i: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while (i as SIZE_T) < (*state).entry_count {
        if (*(*state).entries.add(i as usize)).device == device {
            return (*state).entries.add(i as usize);
        }
        i = i.wrapping_add(1);
    }
    ::core::ptr::null_mut()
}
unsafe extern "C" fn d3d_device_context_state_add_entry(state: *mut d3d_device_context_state, device: *mut d3d_device, wined3d_state: *mut wined3d_state) -> BOOL {
    let entry: *mut d3d_device_context_state_entry;
    if d3d_array_reserve(core::ptr::addr_of_mut!((*state).entries) as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!((*state).entries_size), (*state).entry_count.wrapping_add(1 as SIZE_T), core::mem::size_of::<d3d_device_context_state_entry>() as SIZE_T) == 0 {
        return (FALSE) as BOOL;
    }
    if d3d_array_reserve(core::ptr::addr_of_mut!((*device).context_states) as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!((*device).context_states_size), (*device).context_state_count.wrapping_add(1 as SIZE_T), core::mem::size_of::<*mut d3d_device_context_state>() as SIZE_T) == 0 {
        return (FALSE) as BOOL;
    }
    let fresh17 = (*state).entry_count;
    (*state).entry_count = (*state).entry_count.wrapping_add(1);
    entry = (*state).entries.add(fresh17 as usize);
    (*entry).device = device;
    (*entry).wined3d_state = wined3d_state;
    let fresh18 = (*device).context_state_count;
    (*device).context_state_count = (*device).context_state_count.wrapping_add(1);
    *(*device).context_states.add(fresh18 as usize) = state;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn d3d_device_context_state_remove_entry(state: *mut d3d_device_context_state, device: *mut d3d_device) {
    let mut entry: *mut d3d_device_context_state_entry = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    while (i as SIZE_T) < (*state).entry_count {
        entry = (*state).entries.offset(i as isize) as *mut d3d_device_context_state_entry;
        if (*entry).device != device {
            i = i.wrapping_add(1);
        } else {
            if (*entry).wined3d_state != wined3d_device_get_state((*device).wined3d_device) {
                wined3d_state_destroy((*entry).wined3d_state);
            }
            if i as SIZE_T != (*state).entry_count {
                *(*state).entries.offset(i as isize) = *(*state)
                    .entries
                    .offset((*state).entry_count.wrapping_sub(1 as SIZE_T) as isize);
            }
            (*state).entry_count = (*state).entry_count.wrapping_sub(1);
            break;
        }
    }
}
unsafe extern "C" fn d3d_device_context_state_get_wined3d_state(state: *mut d3d_device_context_state, device: *mut d3d_device) -> *mut wined3d_state {
    let mut entry: *mut d3d_device_context_state_entry = core::ptr::null_mut();
    let mut wined3d_state: *mut wined3d_state = core::ptr::null_mut();
    entry = d3d_device_context_state_get_entry(state, device);
    if !entry.is_null() {
        return (*entry).wined3d_state;
    }
    if wined3d_state_create(
        (*device).wined3d_device,
        core::ptr::addr_of_mut!((*state).feature_level) as *mut wined3d_feature_level,
        1,
        &mut wined3d_state as *mut *mut wined3d_state,
    ) < 0
    {
        return core::ptr::null_mut();
    }
    if d3d_device_context_state_add_entry(state, device, wined3d_state) == 0 {
        wined3d_state_destroy(wined3d_state);
        return core::ptr::null_mut();
    }
    wined3d_state
}
unsafe extern "C" fn d3d_device_context_state_init(state: *mut d3d_device_context_state, device: *mut d3d_device, feature_level: D3D_FEATURE_LEVEL, emulated_interface: REFIID) {
    (*state).ID3DDeviceContextState_iface.lpVtbl = core::ptr::addr_of!(d3d_device_context_state_vtbl) as *const ID3DDeviceContextStateVtbl;
    (*state).private_refcount = 0;
    (*state).refcount = (*state).private_refcount;

    wined3d_private_store_init(core::ptr::addr_of_mut!((*state).private_store));

    (*state).feature_level = feature_level;
    (*state).emulated_interface = *emulated_interface;
    (*state).wined3d_device = (*device).wined3d_device;
    wined3d_device_incref((*state).wined3d_device);
    (*state).device = core::ptr::addr_of_mut!((*device).ID3D11Device5_iface);

    d3d_device_context_state_AddRef(core::ptr::addr_of_mut!((*state).ID3DDeviceContextState_iface));
}
unsafe extern "C" fn impl_from_ID3D11CommandList(iface: *mut ID3D11CommandList) -> *mut d3d11_command_list {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d11_command_list, ID3D11CommandList_iface))
        as *mut d3d11_command_list
}

unsafe extern "system" fn d3d11_command_list_QueryInterface(iface: *mut ID3D11CommandList, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, &IID_ID3D11CommandList)
        || IsEqualGUID!(iid, &IID_ID3D11DeviceChild)
        || IsEqualGUID!(iid, &IID_IUnknown)
    {
        ID3D11CommandList_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(iid));
    *out = core::ptr::null_mut();

    E_NOINTERFACE
}

unsafe extern "system" fn d3d11_command_list_AddRef(iface: *mut ID3D11CommandList) -> ULONG {
    let list: *mut d3d11_command_list = impl_from_ID3D11CommandList(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*list).refcount) as *mut core::ffi::c_long) as ULONG;

    refcount
}

unsafe extern "system" fn d3d11_command_list_Release(iface: *mut ID3D11CommandList) -> ULONG {
    let list: *mut d3d11_command_list = impl_from_ID3D11CommandList(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*list).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        wined3d_command_list_decref((*list).wined3d_list);
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*list).private_store));
        ID3D11Device5_Release((*list).device);
        free(list as *mut ::core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3d11_command_list_GetDevice(iface: *mut ID3D11CommandList, device: *mut *mut ID3D11Device) {
    let list: *mut d3d11_command_list = impl_from_ID3D11CommandList(iface);
    *device = (*list).device as *mut ID3D11Device;
    ID3D11Device5_AddRef((*list).device);
}

unsafe extern "system" fn d3d11_command_list_GetPrivateData(
    iface: *mut ID3D11CommandList,
    guid: *const GUID,
    data_size: *mut UINT,
    data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let list: *mut d3d11_command_list = impl_from_ID3D11CommandList(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*list).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_command_list_SetPrivateData(iface: *mut ID3D11CommandList, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let list: *mut d3d11_command_list = impl_from_ID3D11CommandList(iface);
    return d3d_set_private_data(core::ptr::addr_of_mut!((*list).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_command_list_SetPrivateDataInterface(
    iface: *mut ID3D11CommandList,
    guid: *const GUID,
    data: *const IUnknown,
) -> HRESULT {
    let list: *mut d3d11_command_list = impl_from_ID3D11CommandList(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*list).private_store), guid, data);
}
unsafe extern "system" fn d3d11_command_list_GetContextFlags(
    iface: *mut ID3D11CommandList,
) -> UINT {
    TRACE!("iface %p.\n", iface);
    0
}
unsafe extern "C" fn unsafe_impl_from_ID3D11CommandList(iface: *mut ID3D11CommandList) -> *mut d3d11_command_list {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl == &raw const d3d11_command_list_vtbl) as ::core::ffi::c_int);
    impl_from_ID3D11CommandList(iface)
}
unsafe extern "C" fn d3d11_device_context_cleanup(context: *mut d3d11_device_context) {
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*context).private_store));
}

unsafe extern "system" fn d3d11_device_context_QueryInterface(
    iface: *mut ID3D11DeviceContext4,
    iid: REFIID,
    out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    if IsEqualGUID!(iid, &raw const IID_ID3D11DeviceContext4)
        || IsEqualGUID!(iid, &raw const IID_ID3D11DeviceContext3)
        || IsEqualGUID!(iid, &raw const IID_ID3D11DeviceContext2)
        || IsEqualGUID!(iid, &raw const IID_ID3D11DeviceContext1)
        || IsEqualGUID!(iid, &raw const IID_ID3D11DeviceContext)
        || IsEqualGUID!(iid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(iid, &raw const IID_IUnknown)
    {
        *out = &raw mut (*context).ID3D11DeviceContext4_iface as *mut ::core::ffi::c_void;
    } else if (*context).type_ as ::core::ffi::c_uint == D3D11_DEVICE_CONTEXT_IMMEDIATE
        && IsEqualGUID!(iid, &raw const IID_ID3D11Multithread)
    {
        *out = &raw mut (*context).ID3D11Multithread_iface as *mut ::core::ffi::c_void;
    } else if (*context).type_ as ::core::ffi::c_uint == D3D11_DEVICE_CONTEXT_IMMEDIATE
        && IsEqualGUID!(iid, &raw const IID_ID3D11VideoContext)
    {
        *out = &raw mut (*context).ID3D11VideoContext_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(iid, &raw const IID_ID3DUserDefinedAnnotation) {
        *out = &raw mut (*context).ID3DUserDefinedAnnotation_iface as *mut ::core::ffi::c_void;
    } else {
        WARN!(
            b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as *const ::core::ffi::c_char,
            debugstr_guid(iid),
        );
        *out = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    ID3D11DeviceContext4_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn d3d11_device_context_AddRef(iface: *mut ID3D11DeviceContext4) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*context).refcount) as *mut LONG) as ULONG;

    if refcount == 1 {
        ID3D11Device5_AddRef(core::ptr::addr_of_mut!((*(*context).device).ID3D11Device5_iface));
    }

    return refcount;
}

unsafe extern "system" fn d3d11_device_context_Release(iface: *mut ID3D11DeviceContext4) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*context).refcount) as *mut ::core::ffi::c_long) as ULONG;
    if refcount == 0 {
        let device: *mut ID3D11Device5 = core::ptr::addr_of_mut!((*(*context).device).ID3D11Device5_iface);
        if (*context).type_ as ::core::ffi::c_uint != D3D11_DEVICE_CONTEXT_IMMEDIATE as ::core::ffi::c_uint {
            wined3d_deferred_context_destroy((*context).wined3d_context);
            d3d11_device_context_cleanup(context);
            free(context as *mut ::core::ffi::c_void);
        }
        ID3D11Device5_Release(device);
    }
    return refcount;
}
unsafe extern "C" fn d3d11_device_context_get_constant_buffers(iface: *mut ID3D11DeviceContext4, type_: wined3d_shader_type, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *mut *mut ID3D11Buffer, offsets: *mut core::ffi::c_uint, counts: *mut core::ffi::c_uint) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: core::ffi::c_uint;

    wined3d_mutex_lock();
    i = 0;
    while i < buffer_count {
        let mut state: wined3d_constant_buffer_state = wined3d_constant_buffer_state {
            buffer: core::ptr::null_mut(),
            offset: 0,
            size: 0,
        };
        let mut buffer_impl: *mut d3d_buffer;

        wined3d_device_context_get_constant_buffer((*context).wined3d_context, type_, start_slot.wrapping_add(i), &raw mut state);

        if !offsets.is_null() {
            *offsets.offset(i as isize) = (state.offset as usize)
                .wrapping_div(core::mem::size_of::<wined3d_vec4>()) as core::ffi::c_uint;
        }
        if !counts.is_null() {
            *counts.offset(i as isize) = (state.size as usize)
                .wrapping_div(core::mem::size_of::<wined3d_vec4>()) as core::ffi::c_uint;
        }

        if state.buffer.is_null() {
            *buffers.offset(i as isize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        buffer_impl = wined3d_buffer_get_parent(state.buffer) as *mut d3d_buffer;
        *buffers.offset(i as isize) = core::ptr::addr_of_mut!((*buffer_impl).ID3D11Buffer_iface);
        ID3D11Buffer_AddRef(*buffers.offset(i as isize));

        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "C" fn d3d11_device_context_set_constant_buffers(iface: *mut ID3D11DeviceContext4, type_: wined3d_shader_type, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D11Buffer, offsets: *const core::ffi::c_uint, counts: *const core::ffi::c_uint) {
    static alignment: core::ffi::c_uint = D3D11_COMMONSHADER_CONSTANT_BUFFER_PARTIAL_UPDATE_EXTENTS_BYTE_ALIGNMENT;
    let mut wined3d_buffers: [wined3d_constant_buffer_state; (D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as _)] = core::mem::zeroed();
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: core::ffi::c_uint = 0;

    if buffer_count > ARRAY_SIZE!(wined3d_buffers) as core::ffi::c_uint {
        WARN!(b"Buffer count %u exceeds limit; ignoring call.\n\0".as_ptr() as PCHAR, buffer_count);
        return;
    }

    if offsets.is_null() != counts.is_null() {
        WARN!(b"Got offsets pointer %p but counts pointer %p; ignoring call.\n\0".as_ptr() as PCHAR, offsets, counts);
        return;
    }

    i = 0;
    while i < buffer_count {
        let buffer: *mut d3d_buffer = unsafe_impl_from_ID3D11Buffer(*buffers.offset(i as isize));

        if !offsets.is_null() && (*offsets.offset(i as isize) & (alignment - 1)) != 0 {
            WARN!(b"Offset %u is not aligned.\n\0".as_ptr() as PCHAR, *offsets.offset(i as isize));
            return;
        }

        if !counts.is_null() && (*counts.offset(i as isize) & (alignment - 1)) != 0 {
            WARN!(b"Count %u is not aligned.\n\0".as_ptr() as PCHAR, *counts.offset(i as isize));
            return;
        }

        wined3d_buffers[i as usize].buffer = if !buffer.is_null() {
            (*buffer).wined3d_buffer
        } else {
            core::ptr::null_mut()
        };
        wined3d_buffers[i as usize].offset = ((if !offsets.is_null() {
            *offsets.offset(i as isize)
        } else {
            0
        }) as usize)
            .wrapping_mul(core::mem::size_of::<wined3d_vec4>() as usize) as core::ffi::c_uint;
        wined3d_buffers[i as usize].size = ((if !counts.is_null() {
            *counts.offset(i as isize)
        } else {
            WINED3D_MAX_CONSTANT_BUFFER_SIZE
        }) as usize)
            .wrapping_mul(core::mem::size_of::<wined3d_vec4>() as usize) as core::ffi::c_uint;
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_constant_buffers((*context).wined3d_context, type_, start_slot, buffer_count, wined3d_buffers.as_mut_ptr());
}
unsafe extern "C" fn d3d11_device_context_set_shader_resource_views(iface: *mut ID3D11DeviceContext4, type_: wined3d_shader_type, start_slot: core::ffi::c_uint, count: core::ffi::c_uint, views: *const *mut ID3D11ShaderResourceView) {
    let mut wined3d_views: [*mut wined3d_shader_resource_view; (D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as _)] = [core::ptr::null_mut::<wined3d_shader_resource_view>(); (D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as _)];
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: core::ffi::c_uint;

    if count as usize > ARRAY_SIZE!(wined3d_views) as usize {
        WARN!(b"View count %u exceeds limit; ignoring call.\n\0".as_ptr() as PCHAR, count);
        return;
    }

    i = 0;
    while i < count {
        let view: *mut d3d_shader_resource_view = unsafe_impl_from_ID3D11ShaderResourceView(*views.add(i as usize));

        wined3d_views[i as usize] = if !view.is_null() {
            (*view).wined3d_view
        } else {
            core::ptr::null_mut::<wined3d_shader_resource_view>()
        };
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_shader_resource_views((*context).wined3d_context, type_, start_slot, count, wined3d_views.as_mut_ptr());
}
unsafe extern "C" fn d3d11_device_context_set_samplers(iface: *mut ID3D11DeviceContext4, type_: wined3d_shader_type, start_slot: core::ffi::c_uint, count: core::ffi::c_uint, samplers: *const *mut ID3D11SamplerState) {
    let mut wined3d_samplers: [*mut wined3d_sampler; (D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT as _)] = [core::ptr::null_mut(); (D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT as _)];
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: core::ffi::c_uint;

    if (count as usize) > ARRAY_SIZE!(wined3d_samplers) as usize {
        WARN!(b"Sampler count %u exceeds limit; ignoring call.\n\0".as_ptr() as PCHAR, count);
        return;
    }

    i = 0;
    while i < count {
        let sampler: *mut d3d_sampler_state = unsafe_impl_from_ID3D11SamplerState(*samplers.add(i as usize));

        wined3d_samplers[i as usize] = if !sampler.is_null() { (*sampler).wined3d_sampler } else { core::ptr::null_mut() };
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_samplers((*context).wined3d_context, type_, start_slot, count, wined3d_samplers.as_mut_ptr());
}

unsafe extern "system" fn d3d11_device_context_GetDevice(iface: *mut ID3D11DeviceContext4, device: *mut *mut ID3D11Device) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    *device = core::ptr::addr_of_mut!((*(*context).device).ID3D11Device5_iface) as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_device_context_GetPrivateData(
    iface: *mut ID3D11DeviceContext4,
    guid: *const GUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*context).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_device_context_SetPrivateData(
    iface: *mut ID3D11DeviceContext4,
    guid: REFGUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*context).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_device_context_SetPrivateDataInterface(iface: *mut ID3D11DeviceContext4, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*context).private_store), guid, data);
}

unsafe extern "system" fn d3d11_device_context_VSSetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D11Buffer) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, buffer_count, buffers, core::ptr::null(), core::ptr::null());
}

unsafe extern "system" fn d3d11_device_context_PSSetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *const *mut ID3D11ShaderResourceView) {
    d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, view_count, views);
}

unsafe extern "system" fn d3d11_device_context_PSSetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut ID3D11PixelShader,
    class_instances: *const *mut ID3D11ClassInstance,
    class_instance_count: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let ps: *mut d3d_pixel_shader = unsafe_impl_from_ID3D11PixelShader(shader);
    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %u.\n", iface, shader, class_instances, class_instance_count);
    if class_instance_count != 0 {
        WINE_FIXME!("Dynamic linking is not implemented yet.\n");
    }
    wined3d_device_context_set_shader(
        (*context).wined3d_context,
        WINED3D_SHADER_TYPE_PIXEL,
        if !ps.is_null() {
            (*ps).wined3d_shader
        } else {
            ::core::ptr::null_mut::<wined3d_shader>()
        },
    );
}

unsafe extern "system" fn d3d11_device_context_PSSetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D11SamplerState) {
    d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, sampler_count, samplers);
}

unsafe extern "system" fn d3d11_device_context_VSSetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut ID3D11VertexShader,
    class_instances: *const *mut ID3D11ClassInstance,
    class_instance_count: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let vs: *mut d3d_vertex_shader = unsafe_impl_from_ID3D11VertexShader(shader);
    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %u.\n", iface, shader, class_instances, class_instance_count);
    if class_instance_count != 0 {
        WINE_FIXME!("Dynamic linking is not implemented yet.\n");
    }
    wined3d_device_context_set_shader(
        (*context).wined3d_context,
        WINED3D_SHADER_TYPE_VERTEX,
        if !vs.is_null() {
            (*vs).wined3d_shader
        } else {
            ::core::ptr::null_mut::<wined3d_shader>()
        },
    );
}

unsafe extern "system" fn d3d11_device_context_DrawIndexed(iface: *mut ID3D11DeviceContext4, index_count: UINT, start_index_location: UINT, base_vertex_location: INT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    wined3d_device_context_draw_indexed((*context).wined3d_context, base_vertex_location, start_index_location, index_count, 0, 0);
}

unsafe extern "system" fn d3d11_device_context_Draw(
    iface: *mut ID3D11DeviceContext4,
    vertex_count: UINT,
    start_vertex_location: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    WINE_TRACE!("iface %p, vertex_count %u, start_vertex_location %u.\n", iface, vertex_count, start_vertex_location);
    wined3d_device_context_draw(
        (*context).wined3d_context,
        start_vertex_location as ::core::ffi::c_uint,
        vertex_count as ::core::ffi::c_uint,
        0,
        0,
    );
}

unsafe extern "system" fn d3d11_device_context_Map(
    iface: *mut ID3D11DeviceContext4,
    resource: *mut ID3D11Resource,
    subresource_idx: UINT,
    map_type: D3D11_MAP,
    map_flags: UINT,
    mapped_subresource: *mut D3D11_MAPPED_SUBRESOURCE,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut map_desc: wined3d_map_desc = wined3d_map_desc {
        row_pitch: 0,
        slice_pitch: 0,
        data: core::ptr::null_mut(),
    };
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, resource %p, subresource_idx %u, map_type %u, map_flags %#x, mapped_subresource %p.\n", iface, resource, subresource_idx, map_type as ::core::ffi::c_uint, map_flags, mapped_subresource);

    if map_flags != 0 {
        WINE_FIXME!("Ignoring map_flags %#x.\n", map_flags);
    }

    (*mapped_subresource).pData = core::ptr::null_mut();

    if (*context).type_ as ::core::ffi::c_uint != D3D11_DEVICE_CONTEXT_IMMEDIATE as ::core::ffi::c_uint
        && map_type as ::core::ffi::c_uint != D3D11_MAP_WRITE_DISCARD as ::core::ffi::c_uint
        && map_type as ::core::ffi::c_uint != D3D11_MAP_WRITE_NO_OVERWRITE as ::core::ffi::c_uint
    {
        return E_INVALIDARG;
    }

    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);

    hr = wined3d_device_context_map(
        (*context).wined3d_context,
        wined3d_resource,
        subresource_idx as ::core::ffi::c_uint,
        core::ptr::addr_of_mut!(map_desc),
        core::ptr::null::<wined3d_box>(),
        wined3d_map_flags_from_d3d11_map_type(map_type) as ::core::ffi::c_uint,
    );

    if hr >= 0 {
        (*mapped_subresource).pData = map_desc.data;
        (*mapped_subresource).RowPitch = map_desc.row_pitch;
        (*mapped_subresource).DepthPitch = map_desc.slice_pitch;
    }

    return hr;
}

unsafe extern "system" fn d3d11_device_context_Unmap(iface: *mut ID3D11DeviceContext4, resource: *mut ID3D11Resource, subresource_idx: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();

    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);

    wined3d_device_context_unmap((*context).wined3d_context, wined3d_resource, subresource_idx as core::ffi::c_uint);
}
unsafe extern "system" fn d3d11_device_context_PSSetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D11Buffer) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, buffer_count, buffers, core::ptr::null(), core::ptr::null());
}

unsafe extern "system" fn d3d11_device_context_IASetInputLayout(iface: *mut ID3D11DeviceContext4, input_layout: *mut ID3D11InputLayout) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let layout: *mut d3d_input_layout = unsafe_impl_from_ID3D11InputLayout(input_layout);
    wined3d_device_context_set_vertex_declaration(
        (*context).wined3d_context,
        if !layout.is_null() {
            (*layout).wined3d_decl
        } else {
            core::ptr::null_mut()
        },
    );
}
unsafe extern "system" fn d3d11_device_context_IASetVertexBuffers(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    mut buffer_count: UINT,
    buffers: *const *mut ID3D11Buffer,
    strides: *const UINT,
    offsets: *const UINT,
) {
    let mut streams: [wined3d_stream_state; (D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)] = core::mem::zeroed();
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT;

    if buffer_count as usize > ARRAY_SIZE!(streams) as usize {
        WARN!(b"Buffer count %u exceeds limit.\n\0".as_ptr() as PCHAR, buffer_count);
        buffer_count = ARRAY_SIZE!(streams) as UINT;
    }

    i = 0;
    while i < buffer_count {
        let buffer: *mut d3d_buffer = unsafe_impl_from_ID3D11Buffer(*buffers.add(i as usize));

        streams[i as usize].buffer = if !buffer.is_null() {
            (*buffer).wined3d_buffer
        } else {
            core::ptr::null_mut()
        };
        streams[i as usize].offset = *offsets.add(i as usize);
        streams[i as usize].stride = *strides.add(i as usize);
        streams[i as usize].frequency = 1;
        streams[i as usize].flags = 0;
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_stream_sources(
        (*context).wined3d_context,
        start_slot,
        buffer_count,
        streams.as_mut_ptr(),
    );
}
unsafe extern "system" fn d3d11_device_context_IASetIndexBuffer(
    iface: *mut ID3D11DeviceContext4,
    buffer: *mut ID3D11Buffer,
    format: DXGI_FORMAT,
    offset: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let buffer_impl: *mut d3d_buffer = unsafe_impl_from_ID3D11Buffer(buffer);
    WINE_TRACE!("iface %p, buffer %p, format %s, offset %u.\n", iface, buffer, debug_dxgi_format(format), offset);
    wined3d_device_context_set_index_buffer(
        (*context).wined3d_context,
        if !buffer_impl.is_null() {
            (*buffer_impl).wined3d_buffer
        } else {
            core::ptr::null_mut::<wined3d_buffer>()
        },
        wined3dformat_from_dxgi_format(format),
        offset as core::ffi::c_uint,
    );
}

unsafe extern "system" fn d3d11_device_context_DrawIndexedInstanced(
    iface: *mut ID3D11DeviceContext4,
    instance_index_count: UINT,
    instance_count: UINT,
    start_index_location: UINT,
    base_vertex_location: INT,
    start_instance_location: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    wined3d_device_context_draw_indexed(
        (*context).wined3d_context,
        base_vertex_location,
        start_index_location,
        instance_index_count,
        start_instance_location,
        instance_count,
    );
}
unsafe extern "system" fn d3d11_device_context_DrawInstanced(iface: *mut ID3D11DeviceContext4, instance_vertex_count: UINT, instance_count: UINT, start_vertex_location: UINT, start_instance_location: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    wined3d_device_context_draw((*context).wined3d_context, start_vertex_location, instance_vertex_count, start_instance_location, instance_count);
}
unsafe extern "system" fn d3d11_device_context_GSSetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D11Buffer) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count, buffers, core::ptr::null(), core::ptr::null());
}

unsafe extern "system" fn d3d11_device_context_GSSetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut ID3D11GeometryShader,
    class_instances: *const *mut ID3D11ClassInstance,
    class_instance_count: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let gs: *mut d3d_geometry_shader = unsafe_impl_from_ID3D11GeometryShader(shader);
    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %u.\n", iface, shader, class_instances, class_instance_count);
    if class_instance_count != 0 {
        WINE_FIXME!("Dynamic linking is not implemented yet.\n");
    }
    wined3d_device_context_set_shader(
        (*context).wined3d_context,
        WINED3D_SHADER_TYPE_GEOMETRY,
        if !gs.is_null() {
            (*gs).wined3d_shader
        } else {
            ::core::ptr::null_mut::<wined3d_shader>()
        },
    );
}

unsafe extern "system" fn d3d11_device_context_IASetPrimitiveTopology(
    iface: *mut ID3D11DeviceContext4,
    topology: D3D11_PRIMITIVE_TOPOLOGY,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut primitive_type: wined3d_primitive_type = WINED3D_PT_UNDEFINED;
    let mut patch_vertex_count: ::core::ffi::c_uint = 0;

    wined3d_primitive_type_from_d3d11_primitive_topology(
        topology,
        core::ptr::addr_of_mut!(primitive_type),
        core::ptr::addr_of_mut!(patch_vertex_count),
    );

    wined3d_device_context_set_primitive_type((*context).wined3d_context, primitive_type, patch_vertex_count);
}
unsafe extern "system" fn d3d11_device_context_VSSetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, view_count: core::ffi::c_uint, views: *const *mut ID3D11ShaderResourceView) {
    d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, view_count, views);
}

unsafe extern "system" fn d3d11_device_context_VSSetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D11SamplerState) {
    d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, sampler_count, samplers);
}

unsafe extern "system" fn d3d11_device_context_Begin(iface: *mut ID3D11DeviceContext4, asynchronous: *mut ID3D11Asynchronous) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let query: *mut d3d_query = unsafe_impl_from_ID3D11Asynchronous(asynchronous);
    WINE_TRACE!("iface %p, asynchronous %p.\n", iface, asynchronous);
    wined3d_device_context_issue_query((*context).wined3d_context, (*query).wined3d_query, WINED3DISSUE_BEGIN);
}

unsafe extern "system" fn d3d11_device_context_End(iface: *mut ID3D11DeviceContext4, asynchronous: *mut ID3D11Asynchronous) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let query: *mut d3d_query = unsafe_impl_from_ID3D11Asynchronous(asynchronous);
    wined3d_device_context_issue_query((*context).wined3d_context, (*query).wined3d_query, WINED3DISSUE_END);
}

unsafe extern "system" fn d3d11_device_context_GetData(
    iface: *mut ID3D11DeviceContext4,
    asynchronous: *mut ID3D11Asynchronous,
    data: *mut core::ffi::c_void,
    data_size: UINT,
    data_flags: UINT,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let query: *mut d3d_query = unsafe_impl_from_ID3D11Asynchronous(asynchronous);
    let mut wined3d_flags: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    TRACE!(
        b"iface %p, asynchronous %p, data %p, data_size %u, data_flags %#x.\n\0".as_ptr() as PCHAR,
        iface,
        asynchronous,
        data,
        data_size,
        data_flags,
    );

    if (*context).type_ != D3D11_DEVICE_CONTEXT_IMMEDIATE {
        return DXGI_ERROR_INVALID_CALL;
    }

    if data.is_null() && data_size != 0 {
        return E_INVALIDARG;
    }

    wined3d_flags = wined3d_getdata_flags_from_d3d11_async_getdata_flags(data_flags);

    wined3d_mutex_lock();
    if data_size == 0 || wined3d_query_get_data_size((*query).wined3d_query) == data_size {
        hr = wined3d_query_get_data((*query).wined3d_query, data, data_size, wined3d_flags);
        if hr == WINED3DERR_INVALIDCALL {
            hr = DXGI_ERROR_INVALID_CALL;
        }
    } else {
        WARN!(
            b"Invalid data size %u.\n\0".as_ptr() as PCHAR,
            data_size,
        );
        hr = E_INVALIDARG;
    }
    wined3d_mutex_unlock();

    return hr;
}

unsafe extern "system" fn d3d11_device_context_SetPredication(iface: *mut ID3D11DeviceContext4, predicate: *mut ID3D11Predicate, value: BOOL) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut query: *mut d3d_query = core::ptr::null_mut();
    query = unsafe_impl_from_ID3D11Query(predicate as *mut ID3D11Query);
    wined3d_device_context_set_predication(
        (*context).wined3d_context,
        if !query.is_null() {
            (*query).wined3d_query
        } else {
            core::ptr::null_mut()
        },
        value,
    );
}
unsafe extern "system" fn d3d11_device_context_GSSetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *const *mut ID3D11ShaderResourceView) {
    d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, view_count, views);
}

unsafe extern "system" fn d3d11_device_context_GSSetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D11SamplerState) {
    d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, sampler_count, samplers);
}

unsafe extern "system" fn d3d11_device_context_OMSetRenderTargets(
    iface: *mut ID3D11DeviceContext4,
    mut rtv_count: UINT,
    rtvs: *const *mut ID3D11RenderTargetView,
    depth_stencil_view: *mut ID3D11DepthStencilView,
) {
    let mut wined3d_rtvs: [*mut wined3d_rendertarget_view; (D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT as _)] =
        [core::ptr::null_mut::<wined3d_rendertarget_view>(); (D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT as _)];
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut dsv: *mut d3d_depthstencil_view;
    let mut i: core::ffi::c_uint;

    TRACE!(
        "iface %p, rtv_count %u, rtvs %p, depth_stencil_view %p.\n",
        iface,
        rtv_count,
        rtvs,
        depth_stencil_view,
    );

    if rtv_count as usize > ARRAY_SIZE!(wined3d_rtvs) as usize {
        WARN!("View count %u exceeds limit.\n", rtv_count);
        rtv_count = ARRAY_SIZE!(wined3d_rtvs) as UINT;
    }

    i = 0;
    while i < rtv_count {
        let rtv: *mut d3d_rendertarget_view = unsafe_impl_from_ID3D11RenderTargetView(*rtvs.add(i as usize));

        wined3d_rtvs[i as usize] = if !rtv.is_null() {
            (*rtv).wined3d_view
        } else {
            core::ptr::null_mut::<wined3d_rendertarget_view>()
        };
        i = i.wrapping_add(1);
    }

    dsv = unsafe_impl_from_ID3D11DepthStencilView(depth_stencil_view);

    wined3d_device_context_set_render_targets_and_unordered_access_views(
        (*context).wined3d_context,
        ARRAY_SIZE!(wined3d_rtvs) as core::ffi::c_uint,
        wined3d_rtvs.as_mut_ptr(),
        if !dsv.is_null() {
            (*dsv).wined3d_view
        } else {
            core::ptr::null_mut::<wined3d_rendertarget_view>()
        },
        !0,
        core::ptr::null_mut::<*mut wined3d_unordered_access_view>(),
        core::ptr::null::<core::ffi::c_uint>(),
    );
}

unsafe extern "system" fn d3d11_device_context_OMSetRenderTargetsAndUnorderedAccessViews(
    iface: *mut ID3D11DeviceContext4,
    mut render_target_view_count: UINT,
    render_target_views: *const *mut ID3D11RenderTargetView,
    depth_stencil_view: *mut ID3D11DepthStencilView,
    uav_start_idx: UINT,
    mut uav_count: UINT,
    uavs: *const *mut ID3D11UnorderedAccessView,
    initial_counts: *const UINT,
) {
    let dsv: *mut d3d_depthstencil_view = unsafe_impl_from_ID3D11DepthStencilView(depth_stencil_view);
    let mut wined3d_rtvs: [*mut wined3d_rendertarget_view; (D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT as _)] =
        [core::ptr::null_mut(); (D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT as _)];
    let mut wined3d_uavs: [*mut wined3d_unordered_access_view; (D3D11_PS_CS_UAV_REGISTER_COUNT as _)] =
        [core::ptr::null_mut(); (D3D11_PS_CS_UAV_REGISTER_COUNT as _)];
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_initial_counts: [core::ffi::c_uint; (D3D11_PS_CS_UAV_REGISTER_COUNT as _)] =
        [0; (D3D11_PS_CS_UAV_REGISTER_COUNT as _)];
    let mut i: core::ffi::c_uint = 0;

    if render_target_view_count == D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL {
        render_target_view_count = !(0 as UINT);
    } else {
        if render_target_view_count as usize > ARRAY_SIZE!(wined3d_rtvs) as usize {
            WARN!(
                b"View count %u exceeds limit.\n\0".as_ptr() as PCHAR,
                render_target_view_count,
            );
            render_target_view_count = ARRAY_SIZE!(wined3d_rtvs) as UINT;
        }

        i = 0 as core::ffi::c_uint;
        while i < render_target_view_count {
            let rtv: *mut d3d_rendertarget_view =
                unsafe_impl_from_ID3D11RenderTargetView(*render_target_views.offset(i as isize));

            wined3d_rtvs[i as usize] = if !rtv.is_null() {
                (*rtv).wined3d_view
            } else {
                core::ptr::null_mut()
            };
            i = i.wrapping_add(1);
        }
    }

    if uav_count == D3D11_KEEP_UNORDERED_ACCESS_VIEWS {
        uav_count = !(0 as UINT);
    } else {
        if !wined3d_bound_range(
            uav_start_idx,
            uav_count,
            ARRAY_SIZE!(wined3d_uavs) as UINT,
        ) {
            WARN!(
                b"View count %u exceeds limit; ignoring call.\n\0".as_ptr() as PCHAR,
                uav_count,
            );
            return;
        }

        memset(
            wined3d_initial_counts.as_mut_ptr() as *mut core::ffi::c_void,
            0xff as core::ffi::c_int,
            core::mem::size_of_val(&wined3d_initial_counts),
        );

        i = 0 as core::ffi::c_uint;
        while i < uav_count {
            let view: *mut d3d11_unordered_access_view =
                unsafe_impl_from_ID3D11UnorderedAccessView(*uavs.offset(i as isize));

            wined3d_uavs[(uav_start_idx.wrapping_add(i)) as usize] = if !view.is_null() {
                (*view).wined3d_view
            } else {
                core::ptr::null_mut()
            };
            wined3d_initial_counts[(uav_start_idx.wrapping_add(i)) as usize] =
                if !initial_counts.is_null() {
                    *initial_counts.offset(i as isize)
                } else {
                    !(0 as core::ffi::c_uint)
                };
            i = i.wrapping_add(1);
        }
    }

    wined3d_device_context_set_render_targets_and_unordered_access_views(
        (*context).wined3d_context,
        (if render_target_view_count == !(0 as UINT) {
            !(0 as UINT)
        } else {
            ARRAY_SIZE!(wined3d_rtvs) as UINT
        }) as core::ffi::c_uint,
        wined3d_rtvs.as_mut_ptr(),
        if !dsv.is_null() {
            (*dsv).wined3d_view
        } else {
            core::ptr::null_mut()
        },
        (if uav_count == !(0 as UINT) {
            !(0 as UINT)
        } else {
            ARRAY_SIZE!(wined3d_uavs) as UINT
        }) as UINT,
        wined3d_uavs.as_mut_ptr(),
        wined3d_initial_counts.as_mut_ptr(),
    );
}
unsafe extern "system" fn d3d11_device_context_OMSetBlendState(
    iface: *mut ID3D11DeviceContext4,
    blend_state: *mut ID3D11BlendState,
    mut blend_factor: *const f32,
    sample_mask: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    static default_blend_factor: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    let mut blend_state_impl: *mut d3d_blend_state = core::ptr::null_mut();

    WINE_TRACE!("iface %p, blend_state %p, blend_factor %s, sample_mask 0x%08x.\n", iface, blend_state, debug_float4(blend_factor as *const f32), sample_mask);

    if blend_factor.is_null() {
        blend_factor = default_blend_factor.as_ptr();
    }

    blend_state_impl = unsafe_impl_from_ID3D11BlendState(blend_state);
    if blend_state_impl.is_null() {
        wined3d_device_context_set_blend_state(
            (*context).wined3d_context,
            core::ptr::null_mut(),
            blend_factor as *const wined3d_color,
            sample_mask,
        );
    } else {
        wined3d_device_context_set_blend_state(
            (*context).wined3d_context,
            (*blend_state_impl).wined3d_state,
            blend_factor as *const wined3d_color,
            sample_mask,
        );
    }
}

unsafe extern "system" fn d3d11_device_context_OMSetDepthStencilState(iface: *mut ID3D11DeviceContext4, depth_stencil_state: *mut ID3D11DepthStencilState, stencil_ref: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut state_impl: *mut d3d_depthstencil_state;

    state_impl = unsafe_impl_from_ID3D11DepthStencilState(depth_stencil_state);
    if state_impl.is_null() {
        wined3d_device_context_set_depth_stencil_state((*context).wined3d_context, core::ptr::null_mut(), stencil_ref);
        return;
    }

    wined3d_device_context_set_depth_stencil_state((*context).wined3d_context, (*state_impl).wined3d_state, stencil_ref);
}

unsafe extern "system" fn d3d11_device_context_SOSetTargets(iface: *mut ID3D11DeviceContext4, buffer_count: UINT, buffers: *const *mut ID3D11Buffer, offsets: *const UINT) {
    let mut outputs: [wined3d_stream_output; (WINED3D_MAX_STREAM_OUTPUT_BUFFERS as _)] = core::mem::zeroed();
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut count: UINT;
    let mut i: UINT;

    count = min!(buffer_count, ARRAY_SIZE!(outputs) as UINT);
    i = 0;
    while i < count {
        let buffer: *mut d3d_buffer = unsafe_impl_from_ID3D11Buffer(*buffers.add(i as usize));

        outputs[i as usize].buffer = if !buffer.is_null() {
            (*buffer).wined3d_buffer
        } else {
            core::ptr::null_mut()
        };
        outputs[i as usize].offset = if !offsets.is_null() {
            *offsets.add(i as usize)
        } else {
            0
        };
        i += 1;
    }

    wined3d_device_context_set_stream_outputs((*context).wined3d_context, outputs.as_ptr());
}
unsafe extern "system" fn d3d11_device_context_DrawAuto(iface: *mut ID3D11DeviceContext4) {
    FIXME!("iface %p stub!\n", iface);
}

unsafe extern "system" fn d3d11_device_context_DrawIndexedInstancedIndirect(
    iface: *mut ID3D11DeviceContext4,
    buffer: *mut ID3D11Buffer,
    offset: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut d3d_buffer: *mut d3d_buffer = core::ptr::null_mut();

    d3d_buffer = unsafe_impl_from_ID3D11Buffer(buffer);

    wined3d_device_context_draw_indirect((*context).wined3d_context, (*d3d_buffer).wined3d_buffer, offset, true);
}

unsafe extern "system" fn d3d11_device_context_DrawInstancedIndirect(iface: *mut ID3D11DeviceContext4, buffer: *mut ID3D11Buffer, offset: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let d3d_buffer: *mut d3d_buffer;
    d3d_buffer = unsafe_impl_from_ID3D11Buffer(buffer);
    wined3d_device_context_draw_indirect((*context).wined3d_context, (*d3d_buffer).wined3d_buffer, offset, false);
}
unsafe extern "system" fn d3d11_device_context_Dispatch(
    iface: *mut ID3D11DeviceContext4,
    thread_group_count_x: UINT,
    thread_group_count_y: UINT,
    thread_group_count_z: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    wined3d_device_context_dispatch(
        (*context).wined3d_context,
        thread_group_count_x,
        thread_group_count_y,
        thread_group_count_z,
    );
}
unsafe extern "system" fn d3d11_device_context_DispatchIndirect(iface: *mut ID3D11DeviceContext4, buffer: *mut ID3D11Buffer, offset: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let buffer_impl: *mut d3d_buffer;

    buffer_impl = unsafe_impl_from_ID3D11Buffer(buffer);

    wined3d_device_context_dispatch_indirect((*context).wined3d_context, (*buffer_impl).wined3d_buffer, offset);
}

unsafe extern "system" fn d3d11_device_context_RSSetState(iface: *mut ID3D11DeviceContext4, rasterizer_state: *mut ID3D11RasterizerState) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut rasterizer_state_impl: *mut d3d_rasterizer_state = core::ptr::null_mut();

    rasterizer_state_impl = unsafe_impl_from_ID3D11RasterizerState(rasterizer_state);
    wined3d_device_context_set_rasterizer_state(
        (*context).wined3d_context,
        if !rasterizer_state_impl.is_null() {
            (*rasterizer_state_impl).wined3d_state
        } else {
            core::ptr::null_mut()
        },
    );
}

unsafe extern "system" fn d3d11_device_context_RSSetViewports(iface: *mut ID3D11DeviceContext4, viewport_count: UINT, viewports: *const D3D11_VIEWPORT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_vp: [wined3d_viewport; (WINED3D_MAX_VIEWPORTS as _)] = core::mem::zeroed();
    let mut i: UINT;

    if viewport_count > ARRAY_SIZE!(wined3d_vp) {
        return;
    }

    i = 0;
    while i < viewport_count {
        wined3d_vp[i as usize].x = (*viewports.add(i as usize)).TopLeftX;
        wined3d_vp[i as usize].y = (*viewports.add(i as usize)).TopLeftY;
        wined3d_vp[i as usize].width = (*viewports.add(i as usize)).Width;
        wined3d_vp[i as usize].height = (*viewports.add(i as usize)).Height;
        wined3d_vp[i as usize].min_z = (*viewports.add(i as usize)).MinDepth;
        wined3d_vp[i as usize].max_z = (*viewports.add(i as usize)).MaxDepth;
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_viewports((*context).wined3d_context, viewport_count, wined3d_vp.as_mut_ptr());
}

unsafe extern "system" fn d3d11_device_context_RSSetScissorRects(iface: *mut ID3D11DeviceContext4, rect_count: UINT, rects: *const D3D11_RECT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    if rect_count > WINED3D_MAX_VIEWPORTS as UINT {
        return;
    }

    wined3d_device_context_set_scissor_rects((*context).wined3d_context, rect_count, rects as *const RECT);
}

unsafe extern "system" fn d3d11_device_context_CopySubresourceRegion(
    iface: *mut ID3D11DeviceContext4,
    dst_resource: *mut ID3D11Resource,
    dst_subresource_idx: UINT,
    dst_x: UINT,
    dst_y: UINT,
    dst_z: UINT,
    src_resource: *mut ID3D11Resource,
    src_subresource_idx: UINT,
    src_box: *const D3D11_BOX,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_box: wined3d_box = wined3d_box {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
        front: 0,
        back: 0,
    };

    if dst_resource.is_null() || src_resource.is_null() {
        return;
    }

    if !src_box.is_null() {
        wined3d_box_set(
            &raw mut wined3d_src_box,
            (*src_box).left as core::ffi::c_uint,
            (*src_box).top as core::ffi::c_uint,
            (*src_box).right as core::ffi::c_uint,
            (*src_box).bottom as core::ffi::c_uint,
            (*src_box).front as core::ffi::c_uint,
            (*src_box).back as core::ffi::c_uint,
        );
    }

    wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
    wined3d_device_context_copy_sub_resource_region(
        (*context).wined3d_context,
        wined3d_dst_resource,
        dst_subresource_idx as core::ffi::c_uint,
        dst_x as core::ffi::c_uint,
        dst_y as core::ffi::c_uint,
        dst_z as core::ffi::c_uint,
        wined3d_src_resource,
        src_subresource_idx as core::ffi::c_uint,
        if !src_box.is_null() {
            &raw mut wined3d_src_box
        } else {
            core::ptr::null_mut()
        },
        0,
    );
}

unsafe extern "system" fn d3d11_device_context_CopyResource(iface: *mut ID3D11DeviceContext4, dst_resource: *mut ID3D11Resource, src_resource: *mut ID3D11Resource) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_dst_resource: *mut wined3d_resource;
    let mut wined3d_src_resource: *mut wined3d_resource;

    wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
    wined3d_device_context_copy_resource((*context).wined3d_context, wined3d_dst_resource, wined3d_src_resource);
}

unsafe extern "system" fn d3d11_device_context_UpdateSubresource(iface: *mut ID3D11DeviceContext4, resource: *mut ID3D11Resource, subresource_idx: UINT, box_0: *const D3D11_BOX, data: *const core::ffi::c_void, row_pitch: UINT, depth_pitch: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_box: wined3d_box = core::mem::zeroed();

    if !box_0.is_null() {
        wined3d_box_set(&raw mut wined3d_box, (*box_0).left, (*box_0).top, (*box_0).right, (*box_0).bottom, (*box_0).front, (*box_0).back);
    }

    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    wined3d_device_context_update_sub_resource((*context).wined3d_context, wined3d_resource,
            subresource_idx, if !box_0.is_null() { &raw mut wined3d_box } else { core::ptr::null_mut() }, data, row_pitch, depth_pitch, 0);
}

unsafe extern "system" fn d3d11_device_context_CopyStructureCount(
    iface: *mut ID3D11DeviceContext4,
    dst_buffer: *mut ID3D11Buffer,
    dst_offset: UINT,
    src_view: *mut ID3D11UnorderedAccessView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut uav: *mut d3d11_unordered_access_view = core::ptr::null_mut();
    let mut buffer_impl: *mut d3d_buffer = core::ptr::null_mut();

    buffer_impl = unsafe_impl_from_ID3D11Buffer(dst_buffer);
    uav = unsafe_impl_from_ID3D11UnorderedAccessView(src_view);

    wined3d_device_context_copy_uav_counter(
        (*context).wined3d_context,
        (*buffer_impl).wined3d_buffer,
        dst_offset,
        (*uav).wined3d_view,
    );
}

unsafe extern "system" fn d3d11_device_context_ClearRenderTargetView(
    iface: *mut ID3D11DeviceContext4,
    render_target_view: *mut ID3D11RenderTargetView,
    color_rgba: *const f32,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let view: *mut d3d_rendertarget_view = unsafe_impl_from_ID3D11RenderTargetView(render_target_view);
    let color: wined3d_color = wined3d_color {
        r: *color_rgba.add(0 as usize),
        g: *color_rgba.add(1 as usize),
        b: *color_rgba.add(2 as usize),
        a: *color_rgba.add(3 as usize),
    };
    let mut hr: HRESULT;

    if view.is_null() {
        return;
    }

    if {
        hr = wined3d_device_context_clear_rendertarget_view(
            (*context).wined3d_context,
            (*view).wined3d_view,
            core::ptr::null_mut::<RECT>(),
            WINED3DCLEAR_TARGET,
            &color,
            0.0f32,
            0,
        );
        hr < 0
    } {
        ERR!(
            b"Failed to clear view, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
            hr,
        );
    }
}

unsafe extern "system" fn d3d11_device_context_ClearUnorderedAccessViewUint(
    iface: *mut ID3D11DeviceContext4,
    unordered_access_view: *mut ID3D11UnorderedAccessView,
    values: *const UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let view: *mut d3d11_unordered_access_view = unsafe_impl_from_ID3D11UnorderedAccessView(unordered_access_view);
    wined3d_device_context_clear_uav_uint(
        (*context).wined3d_context,
        (*view).wined3d_view,
        values as *const wined3d_uvec4,
    );
}
unsafe extern "system" fn d3d11_device_context_ClearUnorderedAccessViewFloat(
    iface: *mut ID3D11DeviceContext4,
    unordered_access_view: *mut ID3D11UnorderedAccessView,
    values: *const f32,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut view: *mut d3d11_unordered_access_view;

    view = unsafe_impl_from_ID3D11UnorderedAccessView(unordered_access_view);
    wined3d_device_context_clear_uav_float(
        (*context).wined3d_context,
        (*view).wined3d_view,
        values as *const wined3d_vec4,
    );
}

unsafe extern "system" fn d3d11_device_context_ClearDepthStencilView(iface: *mut ID3D11DeviceContext4, depth_stencil_view: *mut ID3D11DepthStencilView, flags: UINT, depth: FLOAT, stencil: UINT8) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let view: *mut d3d_depthstencil_view = unsafe_impl_from_ID3D11DepthStencilView(depth_stencil_view);
    let mut wined3d_flags: DWORD = 0;
    let mut hr: HRESULT = 0;

    if view.is_null() {
        return;
    }

    wined3d_flags = wined3d_clear_flags_from_d3d11_clear_flags(flags);

    hr = wined3d_device_context_clear_rendertarget_view((*context).wined3d_context, (*view).wined3d_view, core::ptr::null_mut(), wined3d_flags, core::ptr::null_mut(), depth, stencil as UINT);

    if hr < 0 {
        ERR!(b"Failed to clear view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
    }
}

unsafe extern "system" fn d3d11_device_context_GenerateMips(
    iface: *mut ID3D11DeviceContext4,
    view: *mut ID3D11ShaderResourceView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let srv: *mut d3d_shader_resource_view = unsafe_impl_from_ID3D11ShaderResourceView(view);
    WINE_TRACE!("iface %p, view %p.\n", iface, view);
    wined3d_device_context_generate_mipmaps((*context).wined3d_context, (*srv).wined3d_view);
}
unsafe extern "system" fn d3d11_device_context_SetResourceMinLOD(
    iface: *mut ID3D11DeviceContext4,
    resource: *mut ID3D11Resource,
    min_lod: FLOAT,
) {
    FIXME!("iface %p, resource %p, min_lod %f stub!\n", iface, resource, min_lod as f64);
}
unsafe extern "system" fn d3d11_device_context_GetResourceMinLOD(
    iface: *mut ID3D11DeviceContext4,
    resource: *mut ID3D11Resource,
) -> FLOAT {
    FIXME!("iface %p, resource %p stub!\n", iface, resource);
    let _ = (iface, resource);
    0.0f32
}
unsafe extern "system" fn d3d11_device_context_ResolveSubresource(
    iface: *mut ID3D11DeviceContext4,
    dst_resource: *mut ID3D11Resource,
    dst_subresource_idx: UINT,
    src_resource: *mut ID3D11Resource,
    src_subresource_idx: UINT,
    format: DXGI_FORMAT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_format: wined3d_format_id;

    wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
    wined3d_format = wined3dformat_from_dxgi_format(format);
    wined3d_device_context_resolve_sub_resource(
        (*context).wined3d_context,
        wined3d_dst_resource,
        dst_subresource_idx,
        wined3d_src_resource,
        src_subresource_idx,
        WINED3D_BLT_RAW,
        wined3d_format,
    );
}

unsafe extern "system" fn d3d11_device_context_ExecuteCommandList(
    iface: *mut ID3D11DeviceContext4,
    command_list: *mut ID3D11CommandList,
    restore_state: BOOL,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let list_impl: *mut d3d11_command_list = unsafe_impl_from_ID3D11CommandList(command_list);
    WINE_TRACE!("iface %p, command_list %p, restore_state %#x.\n", iface, command_list, restore_state);
    wined3d_device_context_execute_command_list(
        (*context).wined3d_context,
        (*list_impl).wined3d_list,
        restore_state != 0,
    );
}
unsafe extern "system" fn d3d11_device_context_HSSetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *const *mut ID3D11ShaderResourceView) {
    d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_HULL, start_slot as core::ffi::c_uint, view_count as core::ffi::c_uint, views);
}

unsafe extern "system" fn d3d11_device_context_HSSetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut ID3D11HullShader,
    class_instances: *const *mut ID3D11ClassInstance,
    class_instance_count: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let hs: *mut d3d11_hull_shader = unsafe_impl_from_ID3D11HullShader(shader);
    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %u.\n", iface, shader, class_instances, class_instance_count);
    if class_instance_count != 0 {
        WINE_FIXME!("Dynamic linking is not implemented yet.\n");
    }
    wined3d_device_context_set_shader(
        (*context).wined3d_context,
        WINED3D_SHADER_TYPE_HULL,
        if !hs.is_null() {
            (*hs).wined3d_shader
        } else {
            ::core::ptr::null_mut::<wined3d_shader>()
        },
    );
}

unsafe extern "system" fn d3d11_device_context_HSSetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, sampler_count: core::ffi::c_uint, samplers: *const *mut ID3D11SamplerState) {
    d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_HULL, start_slot, sampler_count, samplers);
}
unsafe extern "system" fn d3d11_device_context_HSSetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D11Buffer) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot, buffer_count, buffers, core::ptr::null(), core::ptr::null());
}

unsafe extern "system" fn d3d11_device_context_DSSetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *const *mut ID3D11ShaderResourceView) {
    d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, view_count, views);
}

unsafe extern "system" fn d3d11_device_context_DSSetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut ID3D11DomainShader,
    class_instances: *const *mut ID3D11ClassInstance,
    class_instance_count: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let ds: *mut d3d11_domain_shader = unsafe_impl_from_ID3D11DomainShader(shader);
    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %u.\n", iface, shader, class_instances, class_instance_count);
    if class_instance_count != 0 {
        WINE_FIXME!("Dynamic linking is not implemented yet.\n");
    }
    wined3d_device_context_set_shader(
        (*context).wined3d_context,
        WINED3D_SHADER_TYPE_DOMAIN,
        if !ds.is_null() {
            (*ds).wined3d_shader
        } else {
            ::core::ptr::null_mut::<wined3d_shader>()
        },
    );
}
unsafe extern "system" fn d3d11_device_context_DSSetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, sampler_count: core::ffi::c_uint, samplers: *const *mut ID3D11SamplerState) {
    d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, sampler_count, samplers);
}
unsafe extern "system" fn d3d11_device_context_DSSetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D11Buffer) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, buffer_count, buffers, core::ptr::null::<core::ffi::c_uint>(), core::ptr::null::<core::ffi::c_uint>());
}
unsafe extern "system" fn d3d11_device_context_CSSetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *const *mut ID3D11ShaderResourceView) {
    d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, view_count, views);
}

unsafe extern "system" fn d3d11_device_context_CSSetUnorderedAccessViews(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *const *mut ID3D11UnorderedAccessView, initial_counts: *const UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_views: [*mut wined3d_unordered_access_view; (D3D11_PS_CS_UAV_REGISTER_COUNT as _)] = [core::ptr::null_mut::<wined3d_unordered_access_view>(); (D3D11_PS_CS_UAV_REGISTER_COUNT as _)];
    let mut i: UINT;

    if view_count as usize > ARRAY_SIZE!(wined3d_views) as usize {
        WARN!(b"View count %u exceeds limit; ignoring call.\n\0".as_ptr() as *const ::core::ffi::c_char, view_count);
        return;
    }

    i = 0;
    while i < view_count {
        let view: *mut d3d11_unordered_access_view = unsafe_impl_from_ID3D11UnorderedAccessView(*views.offset(i as isize));

        wined3d_views[i as usize] = if !view.is_null() {
            (*view).wined3d_view
        } else {
            core::ptr::null_mut::<wined3d_unordered_access_view>()
        };
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_unordered_access_views((*context).wined3d_context, WINED3D_PIPELINE_COMPUTE,
            start_slot, view_count, wined3d_views.as_mut_ptr(), initial_counts);
}

unsafe extern "system" fn d3d11_device_context_CSSetShader(iface: *mut ID3D11DeviceContext4, shader: *mut ID3D11ComputeShader, class_instances: *const *mut ID3D11ClassInstance, class_instance_count: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let cs: *mut d3d11_compute_shader = unsafe_impl_from_ID3D11ComputeShader(shader);
    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %u.\n", iface, shader, class_instances, class_instance_count);
    if class_instance_count != 0 {
        WINE_FIXME!("Dynamic linking is not implemented yet.\n");
    }
    wined3d_device_context_set_shader(
        (*context).wined3d_context,
        WINED3D_SHADER_TYPE_COMPUTE,
        if !cs.is_null() {
            (*cs).wined3d_shader
        } else {
            ::core::ptr::null_mut()
        },
    );
}
unsafe extern "system" fn d3d11_device_context_CSSetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D11SamplerState) {
    d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, sampler_count, samplers);
}

unsafe extern "system" fn d3d11_device_context_CSSetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D11Buffer) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, buffer_count, buffers, core::ptr::null::<core::ffi::c_uint>(), core::ptr::null::<core::ffi::c_uint>());
}
unsafe extern "system" fn d3d11_device_context_VSGetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot as core::ffi::c_uint, buffer_count as core::ffi::c_uint, buffers, core::ptr::null_mut::<core::ffi::c_uint>(), core::ptr::null_mut::<core::ffi::c_uint>());
}

unsafe extern "system" fn d3d11_device_context_PSGetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *mut *mut ID3D11ShaderResourceView) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view;
        let mut view_impl: *mut d3d_shader_resource_view;

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*context).wined3d_context, WINED3D_SHADER_TYPE_PIXEL, start_slot.wrapping_add(i));
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
        } else {
            view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.offset(i as isize) = core::ptr::addr_of_mut!((*view_impl).ID3D11ShaderResourceView_iface);
            ID3D11ShaderResourceView_AddRef(*views.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_PSGetShader(iface: *mut ID3D11DeviceContext4, shader: *mut *mut ID3D11PixelShader, class_instances: *mut *mut ID3D11ClassInstance, class_instance_count: *mut UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();
    let mut shader_impl: *mut d3d_pixel_shader;

    if !class_instance_count.is_null() {
        *class_instance_count = 0;
    }

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*context).wined3d_context, WINED3D_SHADER_TYPE_PIXEL);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d_pixel_shader;
    wined3d_mutex_unlock();
    *shader = core::ptr::addr_of_mut!((*shader_impl).ID3D11PixelShader_iface);
    ID3D11PixelShader_AddRef(*shader);
}

unsafe extern "system" fn d3d11_device_context_PSGetSamplers(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    sampler_count: UINT,
    samplers: *mut *mut ID3D11SamplerState,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < sampler_count {
        let mut wined3d_sampler: *mut wined3d_sampler = core::ptr::null_mut();
        let mut sampler_impl: *mut d3d_sampler_state;

        wined3d_sampler = wined3d_device_context_get_sampler(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_PIXEL,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.add(i as usize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
        *samplers.add(i as usize) = core::ptr::addr_of_mut!((*sampler_impl).ID3D11SamplerState_iface);
        ID3D11SamplerState_AddRef(*samplers.add(i as usize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_VSGetShader(iface: *mut ID3D11DeviceContext4, shader: *mut *mut ID3D11VertexShader, class_instances: *mut *mut ID3D11ClassInstance, class_instance_count: *mut UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut shader_impl: *mut d3d_vertex_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    if !class_instance_count.is_null() {
        *class_instance_count = 0;
    }

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*context).wined3d_context, WINED3D_SHADER_TYPE_VERTEX);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d_vertex_shader;
    wined3d_mutex_unlock();
    *shader = core::ptr::addr_of_mut!((*shader_impl).ID3D11VertexShader_iface);
    ID3D11VertexShader_AddRef(*shader);
}
unsafe extern "system" fn d3d11_device_context_PSGetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot as core::ffi::c_uint, buffer_count as core::ffi::c_uint, buffers, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "system" fn d3d11_device_context_IAGetInputLayout(iface: *mut ID3D11DeviceContext4, input_layout: *mut *mut ID3D11InputLayout) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_declaration: *mut wined3d_vertex_declaration = core::ptr::null_mut();
    let mut input_layout_impl: *mut d3d_input_layout = core::ptr::null_mut();

    wined3d_mutex_lock();
    wined3d_declaration = wined3d_device_context_get_vertex_declaration((*context).wined3d_context);
    if wined3d_declaration.is_null() {
        wined3d_mutex_unlock();
        *input_layout = core::ptr::null_mut();
        return;
    }

    input_layout_impl = wined3d_vertex_declaration_get_parent(wined3d_declaration) as *mut d3d_input_layout;
    wined3d_mutex_unlock();
    *input_layout = core::ptr::addr_of_mut!((*input_layout_impl).ID3D11InputLayout_iface);
    ID3D11InputLayout_AddRef(*input_layout);
}

unsafe extern "system" fn d3d11_device_context_IAGetVertexBuffers(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    buffer_count: UINT,
    buffers: *mut *mut ID3D11Buffer,
    strides: *mut UINT,
    offsets: *mut UINT,
) {
    TRACE!("iface %p, start_slot %u, buffer_count %u, buffers %p, strides %p, offsets %p.\n", iface, start_slot, buffer_count, buffers, strides, offsets);
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < buffer_count {
        let mut wined3d_buffer: *mut wined3d_buffer = core::ptr::null_mut();
        let mut buffer_impl: *mut d3d_buffer;

        if wined3d_device_context_get_stream_source(
            (*context).wined3d_context,
            start_slot.wrapping_add(i),
            &raw mut wined3d_buffer,
            offsets.offset(i as isize),
            strides.offset(i as isize),
        ) < 0
        {
            FIXME!("Failed to get vertex buffer %u.\n", start_slot.wrapping_add(i));
            if !strides.is_null() {
                *strides.offset(i as isize) = 0;
            }
            if !offsets.is_null() {
                *offsets.offset(i as isize) = 0;
            }
        }

        if wined3d_buffer.is_null() {
            *buffers.offset(i as isize) = core::ptr::null_mut();
        } else {
            buffer_impl = wined3d_buffer_get_parent(wined3d_buffer) as *mut d3d_buffer;
            *buffers.offset(i as isize) = &raw mut (*buffer_impl).ID3D11Buffer_iface;
            ID3D11Buffer_AddRef(*buffers.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_IAGetIndexBuffer(
    iface: *mut ID3D11DeviceContext4,
    buffer: *mut *mut ID3D11Buffer,
    format: *mut DXGI_FORMAT,
    offset: *mut UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_format: wined3d_format_id = WINED3DFMT_UNKNOWN;
    let mut wined3d_buffer: *mut wined3d_buffer = core::ptr::null_mut();
    let mut buffer_impl: *mut d3d_buffer = core::ptr::null_mut();

    wined3d_mutex_lock();
    wined3d_buffer = wined3d_device_context_get_index_buffer(
        (*context).wined3d_context,
        &raw mut wined3d_format,
        offset as *mut core::ffi::c_uint,
    );
    *format = dxgi_format_from_wined3dformat(wined3d_format);
    if wined3d_buffer.is_null() {
        wined3d_mutex_unlock();
        *buffer = core::ptr::null_mut();
        return;
    }

    buffer_impl = wined3d_buffer_get_parent(wined3d_buffer) as *mut d3d_buffer;
    wined3d_mutex_unlock();
    *buffer = &raw mut (*buffer_impl).ID3D11Buffer_iface;
    ID3D11Buffer_AddRef(*buffer);
}

unsafe extern "system" fn d3d11_device_context_GSGetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count, buffers, core::ptr::null_mut(), core::ptr::null_mut());
}
unsafe extern "system" fn d3d11_device_context_GSGetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut *mut ID3D11GeometryShader,
    class_instances: *mut *mut ID3D11ClassInstance,
    class_instance_count: *mut UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut shader_impl: *mut d3d_geometry_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %p.\n", iface, shader, class_instances, class_instance_count);

    if !class_instance_count.is_null() {
        *class_instance_count = 0;
    }

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*context).wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d_geometry_shader;
    wined3d_mutex_unlock();
    *shader = core::ptr::addr_of_mut!((*shader_impl).ID3D11GeometryShader_iface);
    ID3D11GeometryShader_AddRef(*shader);
}

unsafe extern "system" fn d3d11_device_context_IAGetPrimitiveTopology(
    iface: *mut ID3D11DeviceContext4,
    topology: *mut D3D11_PRIMITIVE_TOPOLOGY,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut primitive_type: wined3d_primitive_type = WINED3D_PT_UNDEFINED;
    let mut patch_vertex_count: core::ffi::c_uint = 0;
    WINE_TRACE!("iface %p, topology %p.\n", iface, topology);
    wined3d_mutex_lock();
    wined3d_device_context_get_primitive_type(
        (*context).wined3d_context,
        &raw mut primitive_type,
        &raw mut patch_vertex_count,
    );
    wined3d_mutex_unlock();
    d3d11_primitive_topology_from_wined3d_primitive_type(primitive_type, patch_vertex_count, topology);
}

unsafe extern "system" fn d3d11_device_context_VSGetShaderResources(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *mut *mut ID3D11ShaderResourceView) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*context).wined3d_context, WINED3D_SHADER_TYPE_VERTEX, start_slot.wrapping_add(i));
        if wined3d_view.is_null() {
            *views.add(i as usize) = core::ptr::null_mut();
        } else {
            view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.add(i as usize) = core::ptr::addr_of_mut!((*view_impl).ID3D11ShaderResourceView_iface);
            ID3D11ShaderResourceView_AddRef(*views.add(i as usize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d11_device_context_VSGetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, sampler_count: UINT, samplers: *mut *mut ID3D11SamplerState) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: ::core::ffi::c_uint;

    wined3d_mutex_lock();
    i = 0 as ::core::ffi::c_uint;
    while i < sampler_count {
        let mut wined3d_sampler: *mut wined3d_sampler;
        let mut sampler_impl: *mut d3d_sampler_state;

        wined3d_sampler = wined3d_device_context_get_sampler(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_VERTEX as _,
            (start_slot as ::core::ffi::c_uint).wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.offset(i as isize) = ::core::ptr::null_mut::<ID3D11SamplerState>();
            i = i.wrapping_add(1);
            continue;
        }

        sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
        *samplers.offset(i as isize) = core::ptr::addr_of_mut!((*sampler_impl).ID3D11SamplerState_iface);
        ID3D11SamplerState_AddRef(*samplers.offset(i as isize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_GetPredication(iface: *mut ID3D11DeviceContext4, predicate: *mut *mut ID3D11Predicate, value: *mut BOOL) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_predicate: *mut wined3d_query = core::ptr::null_mut();
    let mut predicate_impl: *mut d3d_query = core::ptr::null_mut();

    WINE_TRACE!("iface %p, predicate %p, value %p.\n", iface, predicate, value);

    wined3d_mutex_lock();
    wined3d_predicate = wined3d_device_context_get_predication((*context).wined3d_context, value);
    if wined3d_predicate.is_null() {
        wined3d_mutex_unlock();
        *predicate = core::ptr::null_mut();
        return;
    }

    predicate_impl = wined3d_query_get_parent(wined3d_predicate) as *mut d3d_query;
    wined3d_mutex_unlock();
    *predicate = core::ptr::addr_of_mut!((*predicate_impl).ID3D11Query_iface) as *mut ID3D11Predicate;
    ID3D11Predicate_AddRef(*predicate);
}
unsafe extern "system" fn d3d11_device_context_GSGetShaderResources(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    view_count: UINT,
    views: *mut *mut ID3D11ShaderResourceView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_GEOMETRY,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
        } else {
            view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.offset(i as isize) =
                core::ptr::addr_of_mut!((*view_impl).ID3D11ShaderResourceView_iface);
            ID3D11ShaderResourceView_AddRef(*views.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d11_device_context_GSGetSamplers(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    sampler_count: UINT,
    samplers: *mut *mut ID3D11SamplerState,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < sampler_count {
        let wined3d_sampler: *mut wined3d_sampler = wined3d_device_context_get_sampler(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_GEOMETRY,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.add(i as usize) = core::ptr::null_mut();
        } else {
            let sampler_impl: *mut d3d_sampler_state =
                wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
            *samplers.add(i as usize) =
                core::ptr::addr_of_mut!((*sampler_impl).ID3D11SamplerState_iface);
            ID3D11SamplerState_AddRef(*samplers.add(i as usize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_OMGetRenderTargets(
    iface: *mut ID3D11DeviceContext4,
    render_target_view_count: UINT,
    render_target_views: *mut *mut ID3D11RenderTargetView,
    depth_stencil_view: *mut *mut ID3D11DepthStencilView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_view: *mut wined3d_rendertarget_view = core::ptr::null_mut();

    wined3d_mutex_lock();
    if !render_target_views.is_null() {
        let mut view_impl: *mut d3d_rendertarget_view = core::ptr::null_mut();
        let mut i: UINT;

        i = 0;
        while i < render_target_view_count {
            wined3d_view = wined3d_device_context_get_rendertarget_view((*context).wined3d_context, i);
            if wined3d_view.is_null() || {
                view_impl = wined3d_rendertarget_view_get_parent(wined3d_view) as *mut d3d_rendertarget_view;
                view_impl.is_null()
            } {
                *render_target_views.add(i as usize) = core::ptr::null_mut();
                i += 1;
                continue;
            }

            *render_target_views.add(i as usize) =
                core::ptr::addr_of_mut!((*view_impl).ID3D11RenderTargetView_iface);
            ID3D11RenderTargetView_AddRef(*render_target_views.add(i as usize));
            i += 1;
        }
    }

    if !depth_stencil_view.is_null() {
        let mut view_impl: *mut d3d_depthstencil_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_depth_stencil_view((*context).wined3d_context);
        if wined3d_view.is_null() || {
            view_impl = wined3d_rendertarget_view_get_parent(wined3d_view) as *mut d3d_depthstencil_view;
            view_impl.is_null()
        } {
            *depth_stencil_view = core::ptr::null_mut();
        } else {
            *depth_stencil_view =
                core::ptr::addr_of_mut!((*view_impl).ID3D11DepthStencilView_iface);
            ID3D11DepthStencilView_AddRef(*depth_stencil_view);
        }
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_OMGetRenderTargetsAndUnorderedAccessViews(
    iface: *mut ID3D11DeviceContext4,
    render_target_view_count: UINT,
    render_target_views: *mut *mut ID3D11RenderTargetView,
    depth_stencil_view: *mut *mut ID3D11DepthStencilView,
    unordered_access_view_start_slot: UINT,
    unordered_access_view_count: UINT,
    unordered_access_views: *mut *mut ID3D11UnorderedAccessView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_view: *mut wined3d_unordered_access_view = core::ptr::null_mut();
    let mut view_impl: *mut d3d11_unordered_access_view = core::ptr::null_mut();
    let mut i: UINT;

    if !render_target_views.is_null() || !depth_stencil_view.is_null() {
        d3d11_device_context_OMGetRenderTargets(
            iface,
            render_target_view_count,
            render_target_views,
            depth_stencil_view,
        );
    }

    if !unordered_access_views.is_null() {
        wined3d_mutex_lock();
        i = 0;
        while i < unordered_access_view_count {
            wined3d_view = wined3d_device_context_get_unordered_access_view(
                (*context).wined3d_context,
                WINED3D_PIPELINE_GRAPHICS,
                unordered_access_view_start_slot.wrapping_add(i),
            );
            if wined3d_view.is_null() {
                *unordered_access_views.add(i as usize) = core::ptr::null_mut();
            } else {
                view_impl = wined3d_unordered_access_view_get_parent(wined3d_view) as *mut d3d11_unordered_access_view;
                *unordered_access_views.add(i as usize) =
                    core::ptr::addr_of_mut!((*view_impl).ID3D11UnorderedAccessView_iface);
                ID3D11UnorderedAccessView_AddRef(*unordered_access_views.add(i as usize));
            }
            i = i.wrapping_add(1);
        }
        wined3d_mutex_unlock();
    }
}

unsafe extern "system" fn d3d11_device_context_OMGetBlendState(
    iface: *mut ID3D11DeviceContext4,
    blend_state: *mut *mut ID3D11BlendState,
    mut blend_factor: *mut FLOAT,
    mut sample_mask: *mut UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_state: *mut wined3d_blend_state = core::ptr::null_mut();
    let mut blend_state_impl: *mut d3d_blend_state = core::ptr::null_mut();
    let mut tmp_sample_mask: UINT = 0;
    let mut tmp_blend_factor: [FLOAT; 4] = [0.0; 4];

    wined3d_mutex_lock();
    if blend_factor.is_null() {
        blend_factor = &raw mut tmp_blend_factor as *mut FLOAT;
    }
    if sample_mask.is_null() {
        sample_mask = &raw mut tmp_sample_mask as *mut UINT;
    }
    wined3d_state = wined3d_device_context_get_blend_state(
        (*context).wined3d_context,
        blend_factor as *mut wined3d_color,
        sample_mask,
    );
    if !blend_state.is_null() {
        if !wined3d_state.is_null() {
            blend_state_impl = wined3d_blend_state_get_parent(wined3d_state) as *mut d3d_blend_state;
            *blend_state = &raw mut (*blend_state_impl).ID3D11BlendState1_iface as *mut ID3D11BlendState;
            ID3D11BlendState_AddRef(*blend_state);
        } else {
            *blend_state = core::ptr::null_mut();
        }
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_OMGetDepthStencilState(
    iface: *mut ID3D11DeviceContext4,
    depth_stencil_state: *mut *mut ID3D11DepthStencilState,
    stencil_ref: *mut UINT,
) {
    let mut stencil_ref = stencil_ref;
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_state: *mut wined3d_depth_stencil_state = core::ptr::null_mut();
    let mut state_impl: *mut d3d_depthstencil_state = core::ptr::null_mut();
    let mut stencil_ref_tmp: UINT = 0;

    WINE_TRACE!("iface %p, depth_stencil_state %p, stencil_ref %p.\n", iface, depth_stencil_state, stencil_ref);

    wined3d_mutex_lock();
    if stencil_ref.is_null() {
        stencil_ref = &raw mut stencil_ref_tmp;
    }
    wined3d_state = wined3d_device_context_get_depth_stencil_state(
        (*context).wined3d_context,
        stencil_ref as *mut ::core::ffi::c_uint,
    );
    if !depth_stencil_state.is_null() {
        if !wined3d_state.is_null() {
            state_impl = wined3d_depth_stencil_state_get_parent(wined3d_state) as *mut d3d_depthstencil_state;
            *depth_stencil_state = &raw mut (*state_impl).ID3D11DepthStencilState_iface;
            ID3D11DepthStencilState_AddRef(*depth_stencil_state);
        } else {
            *depth_stencil_state = core::ptr::null_mut();
        }
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d11_device_context_SOGetTargets(iface: *mut ID3D11DeviceContext4, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < buffer_count {
        let mut wined3d_buffer: *mut wined3d_buffer = core::ptr::null_mut();
        let mut buffer_impl: *mut d3d_buffer = core::ptr::null_mut();

        wined3d_buffer = wined3d_device_context_get_stream_output((*context).wined3d_context, i, core::ptr::null_mut());
        if wined3d_buffer.is_null() {
            *buffers.add(i as usize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        buffer_impl = wined3d_buffer_get_parent(wined3d_buffer) as *mut d3d_buffer;
        *buffers.add(i as usize) = core::ptr::addr_of_mut!((*buffer_impl).ID3D11Buffer_iface);
        ID3D11Buffer_AddRef(*buffers.add(i as usize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_RSGetState(
    iface: *mut ID3D11DeviceContext4,
    rasterizer_state: *mut *mut ID3D11RasterizerState,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut rasterizer_state_impl: *mut d3d_rasterizer_state = core::ptr::null_mut();
    let mut wined3d_state: *mut wined3d_rasterizer_state = core::ptr::null_mut();

    wined3d_mutex_lock();
    wined3d_state = wined3d_device_context_get_rasterizer_state((*context).wined3d_context);
    if !wined3d_state.is_null() {
        rasterizer_state_impl =
            wined3d_rasterizer_state_get_parent(wined3d_state) as *mut d3d_rasterizer_state;
        *rasterizer_state = core::ptr::addr_of_mut!((*rasterizer_state_impl).ID3D11RasterizerState2_iface)
            as *mut ID3D11RasterizerState;
        ID3D11RasterizerState_AddRef(*rasterizer_state);
    } else {
        *rasterizer_state = core::ptr::null_mut();
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_RSGetViewports(iface: *mut ID3D11DeviceContext4, viewport_count: *mut UINT, viewports: *mut D3D11_VIEWPORT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_vp: [wined3d_viewport; (WINED3D_MAX_VIEWPORTS as _)] = core::mem::zeroed();
    let mut actual_count: UINT = ARRAY_SIZE!(wined3d_vp) as UINT;
    let mut i: UINT = 0;

    if viewport_count.is_null() {
        return;
    }

    wined3d_mutex_lock();
    wined3d_device_context_get_viewports(
        (*context).wined3d_context,
        &raw mut actual_count,
        if !viewports.is_null() { wined3d_vp.as_mut_ptr() } else { core::ptr::null_mut() },
    );
    wined3d_mutex_unlock();

    if viewports.is_null() {
        *viewport_count = actual_count;
        return;
    }

    if *viewport_count > actual_count {
        memset(
            viewports.add(actual_count as usize) as *mut core::ffi::c_void,
            0,
            ((*viewport_count - actual_count) as usize) * core::mem::size_of::<D3D11_VIEWPORT>(),
        );
    }

    *viewport_count = min!(actual_count, *viewport_count);
    i = 0;
    while i < *viewport_count {
        (*viewports.add(i as usize)).TopLeftX = wined3d_vp[i as usize].x as FLOAT;
        (*viewports.add(i as usize)).TopLeftY = wined3d_vp[i as usize].y as FLOAT;
        (*viewports.add(i as usize)).Width = wined3d_vp[i as usize].width as FLOAT;
        (*viewports.add(i as usize)).Height = wined3d_vp[i as usize].height as FLOAT;
        (*viewports.add(i as usize)).MinDepth = wined3d_vp[i as usize].min_z as FLOAT;
        (*viewports.add(i as usize)).MaxDepth = wined3d_vp[i as usize].max_z as FLOAT;
        i = i.wrapping_add(1);
    }
}

unsafe extern "system" fn d3d11_device_context_RSGetScissorRects(iface: *mut ID3D11DeviceContext4, rect_count: *mut UINT, rects: *mut D3D11_RECT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut actual_count: UINT;

    if rect_count.is_null() {
        return;
    }

    actual_count = *rect_count;

    wined3d_mutex_lock();
    wined3d_device_context_get_scissor_rects((*context).wined3d_context, core::ptr::addr_of_mut!(actual_count), rects as *mut RECT);
    wined3d_mutex_unlock();

    if !rects.is_null() && *rect_count > actual_count {
        memset(rects.add(actual_count as usize) as *mut ::core::ffi::c_void, 0, (*rect_count - actual_count) as usize * core::mem::size_of::<D3D11_RECT>());
    }
    *rect_count = actual_count;
}
unsafe extern "system" fn d3d11_device_context_HSGetShaderResources(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    view_count: UINT,
    views: *mut *mut ID3D11ShaderResourceView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_HULL,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
        } else {
            view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.offset(i as isize) =
                core::ptr::addr_of_mut!((*view_impl).ID3D11ShaderResourceView_iface);
            ID3D11ShaderResourceView_AddRef(*views.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_HSGetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut *mut ID3D11HullShader,
    class_instances: *mut *mut ID3D11ClassInstance,
    class_instance_count: *mut UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut shader_impl: *mut d3d11_hull_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    if !class_instance_count.is_null() {
        *class_instance_count = 0 as UINT;
    }

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*context).wined3d_context, WINED3D_SHADER_TYPE_HULL);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d11_hull_shader;
    wined3d_mutex_unlock();
    *shader = &raw mut (*shader_impl).ID3D11HullShader_iface;
    ID3D11HullShader_AddRef(*shader);
}
unsafe extern "system" fn d3d11_device_context_HSGetSamplers(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    sampler_count: UINT,
    samplers: *mut *mut ID3D11SamplerState,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < sampler_count {
        let mut wined3d_sampler: *mut wined3d_sampler = core::ptr::null_mut();
        let mut sampler_impl: *mut d3d_sampler_state = core::ptr::null_mut();

        wined3d_sampler = wined3d_device_context_get_sampler(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_HULL,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.add(i as usize) = core::ptr::null_mut();
        } else {
            sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
            let fresh = core::ptr::addr_of_mut!((*sampler_impl).ID3D11SamplerState_iface);
            *samplers.add(i as usize) = fresh;
            ID3D11SamplerState_AddRef(fresh);
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d11_device_context_HSGetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot, buffer_count, buffers, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "system" fn d3d11_device_context_DSGetShaderResources(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    view_count: UINT,
    views: *mut *mut ID3D11ShaderResourceView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < view_count {
        let wined3d_view: *mut wined3d_shader_resource_view = wined3d_device_context_get_shader_resource_view(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_DOMAIN,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
        } else {
            let view_impl: *mut d3d_shader_resource_view =
                wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.offset(i as isize) = &raw mut (*view_impl).ID3D11ShaderResourceView_iface;
            ID3D11ShaderResourceView_AddRef(*views.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_DSGetShader(
    iface: *mut ID3D11DeviceContext4,
    shader: *mut *mut ID3D11DomainShader,
    class_instances: *mut *mut ID3D11ClassInstance,
    class_instance_count: *mut UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut shader_impl: *mut d3d11_domain_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    if !class_instance_count.is_null() {
        *class_instance_count = 0;
    }

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*context).wined3d_context, WINED3D_SHADER_TYPE_DOMAIN);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d11_domain_shader;
    wined3d_mutex_unlock();
    *shader = &raw mut (*shader_impl).ID3D11DomainShader_iface;
    ID3D11DomainShader_AddRef(*shader);
}
unsafe extern "system" fn d3d11_device_context_DSGetSamplers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, sampler_count: UINT, samplers: *mut *mut ID3D11SamplerState) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;
    wined3d_mutex_lock();
    while i < sampler_count {
        let mut wined3d_sampler: *mut wined3d_sampler = core::ptr::null_mut::<wined3d_sampler>();
        let mut sampler_impl: *mut d3d_sampler_state = core::ptr::null_mut::<d3d_sampler_state>();
        wined3d_sampler = wined3d_device_context_get_sampler(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_DOMAIN,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.offset(i as isize) = core::ptr::null_mut::<ID3D11SamplerState>();
        } else {
            sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
            *samplers.offset(i as isize) = core::ptr::addr_of_mut!((*sampler_impl).ID3D11SamplerState_iface);
            ID3D11SamplerState_AddRef(*samplers.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_DSGetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *mut *mut ID3D11Buffer) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, buffer_count, buffers, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "system" fn d3d11_device_context_CSGetShaderResources(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    view_count: UINT,
    views: *mut *mut ID3D11ShaderResourceView,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_COMPUTE,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.add(i as usize) = core::ptr::null_mut();
        } else {
            view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.add(i as usize) = core::ptr::addr_of_mut!((*view_impl).ID3D11ShaderResourceView_iface);
            ID3D11ShaderResourceView_AddRef(*views.add(i as usize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_CSGetUnorderedAccessViews(iface: *mut ID3D11DeviceContext4, start_slot: UINT, view_count: UINT, views: *mut *mut ID3D11UnorderedAccessView) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < view_count {
        let mut wined3d_view: *mut wined3d_unordered_access_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d11_unordered_access_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_unordered_access_view(
            (*context).wined3d_context, WINED3D_PIPELINE_COMPUTE, start_slot.wrapping_add(i));
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        view_impl = wined3d_unordered_access_view_get_parent(wined3d_view) as *mut d3d11_unordered_access_view;
        *views.offset(i as isize) = core::ptr::addr_of_mut!((*view_impl).ID3D11UnorderedAccessView_iface);
        ID3D11UnorderedAccessView_AddRef(*views.offset(i as isize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_CSGetShader(iface: *mut ID3D11DeviceContext4, shader: *mut *mut ID3D11ComputeShader, class_instances: *mut *mut ID3D11ClassInstance, class_instance_count: *mut UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut shader_impl: *mut d3d11_compute_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    WINE_TRACE!("iface %p, shader %p, class_instances %p, class_instance_count %p.\n", iface, shader, class_instances, class_instance_count);

    if !class_instance_count.is_null() {
        *class_instance_count = 0;
    }

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*context).wined3d_context, WINED3D_SHADER_TYPE_COMPUTE);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d11_compute_shader;
    wined3d_mutex_unlock();
    *shader = &raw mut (*shader_impl).ID3D11ComputeShader_iface;
    ID3D11ComputeShader_AddRef(*shader);
}
unsafe extern "system" fn d3d11_device_context_CSGetSamplers(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    sampler_count: UINT,
    samplers: *mut *mut ID3D11SamplerState,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < sampler_count {
        let mut wined3d_sampler: *mut wined3d_sampler;
        let mut sampler_impl: *mut d3d_sampler_state;

        wined3d_sampler = wined3d_device_context_get_sampler(
            (*context).wined3d_context,
            WINED3D_SHADER_TYPE_COMPUTE,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.offset(i as isize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
        *samplers.offset(i as isize) =
            core::ptr::addr_of_mut!((*sampler_impl).ID3D11SamplerState_iface);
        ID3D11SamplerState_AddRef(*samplers.offset(i as isize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d11_device_context_CSGetConstantBuffers(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, buffer_count, buffers, core::ptr::null_mut(), core::ptr::null_mut());
}

unsafe extern "system" fn d3d11_device_context_ClearState(iface: *mut ID3D11DeviceContext4) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    wined3d_device_context_reset_state((*context).wined3d_context);
}

unsafe extern "system" fn d3d11_device_context_Flush(iface: *mut ID3D11DeviceContext4) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    wined3d_device_context_flush((*context).wined3d_context);
}
unsafe extern "system" fn d3d11_device_context_GetType(iface: *mut ID3D11DeviceContext4) -> D3D11_DEVICE_CONTEXT_TYPE {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);

    return (*context).type_;
}
unsafe extern "system" fn d3d11_device_context_GetContextFlags(
    iface: *mut ID3D11DeviceContext4,
) -> UINT {
    TRACE!("iface %p.\n", iface);
    0
}

unsafe extern "system" fn d3d11_device_context_FinishCommandList(
    iface: *mut ID3D11DeviceContext4,
    restore: BOOL,
    command_list: *mut *mut ID3D11CommandList,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut object: *mut d3d11_command_list;
    let mut hr: HRESULT;

    if (*context).type_ == D3D11_DEVICE_CONTEXT_IMMEDIATE {
        WARN!(b"Attempt to record command list on an immediate context; returning DXGI_ERROR_INVALID_CALL.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return DXGI_ERROR_INVALID_CALL;
    }

    object = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<d3d11_command_list>() as size_t) as _,
    ) as *mut d3d11_command_list;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = wined3d_deferred_context_record_command_list(
        (*context).wined3d_context,
        (restore != 0),
        core::ptr::addr_of_mut!((*object).wined3d_list),
    );
    if hr < 0 {
        WARN!(b"Failed to record wined3d command list, hr %#lx.\n\0".as_ptr() as *const ::core::ffi::c_char, hr);
        free(object as *mut ::core::ffi::c_void);
        return hr;
    }

    (*object).ID3D11CommandList_iface.lpVtbl =
        &d3d11_command_list_vtbl as *const _ as *const ID3D11CommandListVtbl;
    (*object).refcount = 1 as LONG;
    (*object).device = core::ptr::addr_of_mut!((*(*context).device).ID3D11Device5_iface);
    wined3d_private_store_init(core::ptr::addr_of_mut!((*object).private_store));

    ID3D11Device5_AddRef((*object).device);

    if command_list.is_null() {
        ID3D11CommandList_Release(core::ptr::addr_of_mut!((*object).ID3D11CommandList_iface));
        return E_UNEXPECTED;
    }
    *command_list = core::ptr::addr_of_mut!((*object).ID3D11CommandList_iface);

    S_OK
}

unsafe extern "system" fn d3d11_device_context_CopySubresourceRegion1(
    iface: *mut ID3D11DeviceContext4,
    dst_resource: *mut ID3D11Resource,
    dst_subresource_idx: UINT,
    dst_x: UINT,
    dst_y: UINT,
    dst_z: UINT,
    src_resource: *mut ID3D11Resource,
    src_subresource_idx: UINT,
    src_box: *const D3D11_BOX,
    flags: UINT,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_box: wined3d_box = core::mem::zeroed();

    if dst_resource.is_null() || src_resource.is_null() {
        return;
    }

    if !src_box.is_null() {
        wined3d_box_set(
            core::ptr::addr_of_mut!(wined3d_src_box),
            (*src_box).left as UINT,
            (*src_box).top as UINT,
            (*src_box).right as UINT,
            (*src_box).bottom as UINT,
            (*src_box).front as UINT,
            (*src_box).back as UINT,
        );
    }

    wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
    wined3d_device_context_copy_sub_resource_region(
        (*context).wined3d_context,
        wined3d_dst_resource,
        dst_subresource_idx,
        dst_x,
        dst_y,
        dst_z,
        wined3d_src_resource,
        src_subresource_idx,
        if !src_box.is_null() {
            core::ptr::addr_of_mut!(wined3d_src_box)
        } else {
            core::ptr::null_mut()
        },
        flags,
    );
}

unsafe extern "system" fn d3d11_device_context_UpdateSubresource1(iface: *mut ID3D11DeviceContext4, resource: *mut ID3D11Resource, subresource_idx: UINT, box_: *const D3D11_BOX, data: *const core::ffi::c_void, row_pitch: UINT, depth_pitch: UINT, flags: UINT) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_box: wined3d_box = core::mem::zeroed();

    if !box_.is_null() {
        wined3d_box_set(
            &raw mut wined3d_box,
            (*box_).left,
            (*box_).top,
            (*box_).right,
            (*box_).bottom,
            (*box_).front,
            (*box_).back,
        );
    }

    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    wined3d_device_context_update_sub_resource(
        (*context).wined3d_context,
        wined3d_resource,
        subresource_idx,
        if !box_.is_null() {
            &raw mut wined3d_box
        } else {
            core::ptr::null_mut()
        },
        data,
        row_pitch,
        depth_pitch,
        flags,
    );
}
unsafe extern "system" fn d3d11_device_context_DiscardResource(iface: *mut ID3D11DeviceContext4, resource: *mut ID3D11Resource) {
    TRACE!("iface %p, resource %p.\n", iface, resource);
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    wined3d_device_context_discard_resource((*context).wined3d_context, wined3d_resource, core::ptr::null_mut());
}
unsafe extern "system" fn d3d11_device_context_DiscardView(iface: *mut ID3D11DeviceContext4, view: *mut ID3D11View) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut desc: wined3d_view_desc = core::mem::zeroed();
    let mut resource: *mut ID3D11Resource = core::ptr::null_mut();
    WINE_TRACE!("iface %p, view %p.\n", iface, view);
    ID3D11View_GetResource(view, core::ptr::addr_of_mut!(resource));
    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    wined3d_view_desc_from_d3d11_view(view, core::ptr::addr_of_mut!(desc));
    wined3d_device_context_discard_resource((*context).wined3d_context, wined3d_resource, core::ptr::addr_of_mut!(desc));
    ID3D11Resource_Release(resource);
}
unsafe extern "system" fn d3d11_device_context_VSSetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D11Buffer, first_constant: *const UINT, num_constants: *const UINT) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot as core::ffi::c_uint, buffer_count as core::ffi::c_uint, buffers, first_constant as *const core::ffi::c_uint, num_constants as *const core::ffi::c_uint)
}

unsafe extern "system" fn d3d11_device_context_HSSetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D11Buffer, first_constant: *const UINT, num_constants: *const UINT) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_DSSetConstantBuffers1(
    iface: *mut ID3D11DeviceContext4,
    start_slot: UINT,
    buffer_count: UINT,
    buffers: *const *mut ID3D11Buffer,
    first_constant: *const UINT,
    num_constants: *const UINT,
) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, buffer_count, buffers, first_constant, num_constants);
}
unsafe extern "system" fn d3d11_device_context_GSSetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D11Buffer, first_constant: *const UINT, num_constants: *const UINT) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_PSSetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D11Buffer, first_constant: *const UINT, num_constants: *const UINT) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_CSSetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D11Buffer, first_constant: *const core::ffi::c_uint, num_constants: *const core::ffi::c_uint) {
    d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_VSGetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *mut *mut ID3D11Buffer, first_constant: *mut core::ffi::c_uint, num_constants: *mut core::ffi::c_uint) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_HSGetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer, first_constant: *mut UINT, num_constants: *mut UINT) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot, buffer_count, buffers, first_constant, num_constants);
}
unsafe extern "system" fn d3d11_device_context_DSGetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer, first_constant: *mut UINT, num_constants: *mut UINT) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, buffer_count, buffers, first_constant, num_constants);
}
unsafe extern "system" fn d3d11_device_context_GSGetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer, first_constant: *mut UINT, num_constants: *mut UINT) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_PSGetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *mut *mut ID3D11Buffer, first_constant: *mut core::ffi::c_uint, num_constants: *mut core::ffi::c_uint) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, buffer_count, buffers, first_constant, num_constants);
}

unsafe extern "system" fn d3d11_device_context_CSGetConstantBuffers1(iface: *mut ID3D11DeviceContext4, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D11Buffer, first_constant: *mut UINT, num_constants: *mut UINT) {
    d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, buffer_count, buffers, first_constant, num_constants);
}
unsafe extern "system" fn d3d11_device_context_SwapDeviceContextState(
    iface: *mut ID3D11DeviceContext4,
    state: *mut ID3DDeviceContextState,
    prev: *mut *mut ID3DDeviceContextState,
) {
    let context: *mut d3d11_device_context = impl_from_ID3D11DeviceContext4(iface);
    let mut state_impl: *mut d3d_device_context_state = core::ptr::null_mut();
    let mut prev_impl: *mut d3d_device_context_state = core::ptr::null_mut();
    let device: *mut d3d_device = (*context).device;
    let mut wined3d_state: *mut wined3d_state = core::ptr::null_mut();
    static mut once: core::ffi::c_uint = 0;

    if !prev.is_null() {
        *prev = core::ptr::null_mut();
    }

    if (*context).type_ != D3D11_DEVICE_CONTEXT_IMMEDIATE {
        WARN!(b"SwapDeviceContextState is not allowed on a deferred context.\n\0".as_ptr() as *const core::ffi::c_char);
        return;
    }

    if state.is_null() {
        return;
    }

    wined3d_mutex_lock();

    prev_impl = (*device).state;
    state_impl = impl_from_ID3DDeviceContextState(state);
    wined3d_state = d3d_device_context_state_get_wined3d_state(state_impl, device);
    if wined3d_state.is_null() {
        ERR!(b"Failed to get wined3d state for device context state %p.\n\0".as_ptr() as *const core::ffi::c_char, state_impl);
    }
    wined3d_device_context_set_state((*context).wined3d_context, wined3d_state);

    if !prev.is_null() {
        *prev = core::ptr::addr_of_mut!((*prev_impl).ID3DDeviceContextState_iface);
        ID3DDeviceContextState_AddRef(*prev);
    }

    d3d_device_context_state_private_addref(state_impl);
    (*device).state = state_impl;
    d3d_device_context_state_private_release(prev_impl);

    if d3d_device_is_d3d10_active(device) != 0 && {
        let fresh = once;
        once = once.wrapping_add(1);
        fresh == 0
    } {
        FIXME!(b"D3D10 interface emulation not fully implemented yet!\n\0".as_ptr() as *const core::ffi::c_char);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d11_device_context_ClearView(
    iface: *mut ID3D11DeviceContext4,
    view: *mut ID3D11View,
    color: *const FLOAT,
    rect: *const D3D11_RECT,
    num_rects: UINT,
) {
    FIXME!("iface %p, view %p, color %p, rect %p, num_rects %u stub!\n", iface, view, color, rect, num_rects);
}
unsafe extern "system" fn d3d11_device_context_DiscardView1(
    iface: *mut ID3D11DeviceContext4,
    view: *mut ID3D11View,
    rects: *const D3D11_RECT,
    num_rects: UINT,
) {
    FIXME!("iface %p, view %p, rects %p, num_rects %u stub!\n", iface, view, rects, num_rects);
}
unsafe extern "C" fn impl_from_ID3D11VideoContext(iface: *mut ID3D11VideoContext) -> *mut d3d11_device_context {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d11_device_context, ID3D11VideoContext_iface)) as *mut d3d11_device_context
}

unsafe extern "system" fn d3d11_video_context_QueryInterface(
    iface: *mut ID3D11VideoContext,
    iid: REFIID,
    out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);

    return d3d11_device_context_QueryInterface(
        &raw mut (*context).ID3D11DeviceContext4_iface,
        iid,
        out,
    );
}

unsafe extern "system" fn d3d11_video_context_AddRef(iface: *mut ID3D11VideoContext) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);
    return d3d11_device_context_AddRef(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d11_video_context_Release(iface: *mut ID3D11VideoContext) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);

    return d3d11_device_context_Release(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d11_video_context_GetDevice(iface: *mut ID3D11VideoContext, device: *mut *mut ID3D11Device) {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);
    return d3d11_device_context_GetDevice(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface), device);
}

unsafe extern "system" fn d3d11_video_context_GetPrivateData(
    iface: *mut ID3D11VideoContext,
    guid: *const GUID,
    size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);

    return d3d11_device_context_GetPrivateData(
        core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface),
        guid,
        size,
        data,
    );
}
unsafe extern "system" fn d3d11_video_context_SetPrivateData(
    iface: *mut ID3D11VideoContext,
    guid: REFGUID,
    size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);

    return d3d11_device_context_SetPrivateData(
        core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface),
        guid,
        size,
        data,
    );
}

unsafe extern "system" fn d3d11_video_context_SetPrivateDataInterface(iface: *mut ID3D11VideoContext, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11VideoContext(iface);
    return d3d11_device_context_SetPrivateDataInterface(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface), guid, data);
}
unsafe extern "system" fn d3d11_video_context_GetDecoderBuffer(
    iface: *mut ID3D11VideoContext,
    decoder: *mut ID3D11VideoDecoder,
    type_: D3D11_VIDEO_DECODER_BUFFER_TYPE,
    size: *mut UINT,
    data: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("iface %p, decoder %p, type %#x, size %p, data %p.\n", iface, decoder, type_, size, data);
    let decoder_impl: *mut d3d_video_decoder = unsafe_impl_from_ID3D11VideoDecoder(decoder);
    let mut map_desc: wined3d_map_desc = wined3d_map_desc {
        row_pitch: 0,
        slice_pitch: 0,
        data: core::ptr::null_mut(),
    };
    let mut buffer: *mut wined3d_resource = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    buffer = wined3d_decoder_get_buffer(
        (*decoder_impl).wined3d_decoder,
        type_ as wined3d_decoder_buffer_type,
    );
    if buffer.is_null() {
        return E_NOTIMPL;
    }

    hr = wined3d_resource_map(
        buffer,
        0,
        &mut map_desc,
        core::ptr::null(),
        WINED3D_MAP_WRITE | WINED3D_MAP_DISCARD,
    );
    if hr >= 0 {
        *size = map_desc.row_pitch;
        *data = map_desc.data;
    }
    hr
}
unsafe extern "system" fn d3d11_video_context_ReleaseDecoderBuffer(
    iface: *mut ID3D11VideoContext,
    decoder: *mut ID3D11VideoDecoder,
    type_: D3D11_VIDEO_DECODER_BUFFER_TYPE,
) -> HRESULT {
    TRACE!("iface %p, decoder %p, type %#x.\n", iface, decoder, type_);
    let decoder_impl: *mut d3d_video_decoder = unsafe_impl_from_ID3D11VideoDecoder(decoder);
    let mut buffer: *mut wined3d_resource = core::ptr::null_mut();

    buffer = wined3d_decoder_get_buffer(
        (*decoder_impl).wined3d_decoder,
        type_ as wined3d_decoder_buffer_type,
    );
    if buffer.is_null() {
        return E_NOTIMPL;
    }

    return wined3d_resource_unmap(buffer, 0);
}
unsafe extern "system" fn d3d11_video_context_DecoderBeginFrame(
    iface: *mut ID3D11VideoContext,
    decoder: *mut ID3D11VideoDecoder,
    view: *mut ID3D11VideoDecoderOutputView,
    key_size: UINT,
    key: *const core::ffi::c_void,
) -> HRESULT {
    let view_impl: *mut d3d_video_decoder_output_view = unsafe_impl_from_ID3D11VideoDecoderOutputView(view);
    let decoder_impl: *mut d3d_video_decoder = unsafe_impl_from_ID3D11VideoDecoder(decoder);

    WINE_TRACE!("iface %p, decoder %p, view %p, key_size %u, key %p.\n", iface, decoder, view, key_size, key);

    if key_size != 0 {
        WINE_FIXME!("Ignoring encryption key.\n");
    }

    return wined3d_decoder_begin_frame((*decoder_impl).wined3d_decoder, (*view_impl).wined3d_view);
}
unsafe extern "system" fn d3d11_video_context_DecoderEndFrame(iface: *mut ID3D11VideoContext, decoder: *mut ID3D11VideoDecoder) -> HRESULT {
    TRACE!("iface %p, decoder %p.\n", iface, decoder);
    let decoder_impl: *mut d3d_video_decoder = unsafe_impl_from_ID3D11VideoDecoder(decoder);

    return wined3d_decoder_end_frame((*decoder_impl).wined3d_decoder);
}
unsafe extern "system" fn d3d11_video_context_SubmitDecoderBuffers(
    iface: *mut ID3D11VideoContext,
    decoder: *mut ID3D11VideoDecoder,
    count: UINT,
    buffers: *const D3D11_VIDEO_DECODER_BUFFER_DESC,
) -> HRESULT {
    TRACE!("iface %p, decoder %p, count %u, buffers %p.\n", iface, decoder, count, buffers);
    let decoder_impl: *mut d3d_video_decoder = unsafe_impl_from_ID3D11VideoDecoder(decoder);
    let mut bitstream_size: UINT = 0;
    let mut slice_control_size: UINT = 0;

    let mut i: UINT = 0;
    while i < count {
        let buffer: *const D3D11_VIDEO_DECODER_BUFFER_DESC = buffers.add(i as usize);
        TRACE!("  [%u] type %#x, size %u, first MB %u, MB count %u.\n", i, (*buffer).BufferType, (*buffer).DataSize, (*buffer).FirstMBaddress, (*buffer).NumMBsInBuffer);

        match (*buffer).BufferType as UINT {
            D3D11_VIDEO_DECODER_BUFFER_BITSTREAM => {
                bitstream_size = (*buffer).DataSize;
            }
            D3D11_VIDEO_DECODER_BUFFER_SLICE_CONTROL => {
                slice_control_size = (*buffer).DataSize;
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }

    wined3d_decoder_decode((*decoder_impl).wined3d_decoder, bitstream_size, slice_control_size)
}
unsafe extern "system" fn d3d11_video_context_DecoderExtension(
    iface: *mut ID3D11VideoContext,
    decoder: *mut ID3D11VideoDecoder,
    extension: *const D3D11_VIDEO_DECODER_EXTENSION,
) -> HRESULT {
    TRACE!("iface %p, decoder %p, extension %p.\n", iface, decoder, extension);
    let decoder_impl: *mut d3d_video_decoder = unsafe_impl_from_ID3D11VideoDecoder(decoder);
    return wined3d_decoder_extension(
        (*decoder_impl).wined3d_decoder,
        (*extension).Function as core::ffi::c_uint,
        (*extension).pPrivateInputData,
        (*extension).PrivateInputDataSize as core::ffi::c_uint,
        (*extension).pPrivateOutputData,
        (*extension).PrivateOutputDataSize as core::ffi::c_uint,
    );
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputTargetRect(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    enable: BOOL,
    rect: *const RECT,
) {
    FIXME!("iface %p, processor %p, enable %d, rect %s, stub!\n", iface, processor, enable, wine_dbgstr_rect(rect));
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputBackgroundColor(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    yuv: BOOL,
    color: *const D3D11_VIDEO_COLOR,
) {
    FIXME!("iface %p, processor %p, yuv %d, color {%.8e, %.8e, %.8e, %.8e}, stub!\n", iface, processor, yuv, (*color).__bindgen_anon_1.RGBA.R as f64, (*color).__bindgen_anon_1.RGBA.G as f64, (*color).__bindgen_anon_1.RGBA.B as f64, (*color).__bindgen_anon_1.RGBA.A as f64);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputColorSpace(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    space: *const D3D11_VIDEO_PROCESSOR_COLOR_SPACE,
) {
    FIXME!("iface %p, processor %p, space %p, stub!\n", iface, processor, space);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputAlphaFillMode(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    mode: D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE,
    stream_idx: UINT,
) {
    FIXME!("iface %p, processor %p, mode %#x, stream_idx %u, stub!\n", iface, processor, mode, stream_idx);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputConstriction(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    enable: BOOL,
    size: SIZE,
) {
    FIXME!("iface %p, processor %p, enable %d, size (%lux%lu), stub!\n", iface, processor, enable, size.cx, size.cy);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputStereoMode(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    enable: BOOL,
) {
    FIXME!("iface %p, processor %p, enable %d, stub!\n", iface, processor, enable);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetOutputExtension(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    guid: *const GUID,
    size: UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, processor %p, guid %s, size %u, data %p, stub!\n", iface, processor, debugstr_guid(guid), size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputTargetRect(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    enabled: *mut BOOL,
    rect: *mut RECT,
) {
    FIXME!("iface %p, processor %p, enabled %p, rect %p, stub!\n", iface, processor, enabled, rect);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputBackgroundColor(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    yuv: *mut BOOL,
    color: *mut D3D11_VIDEO_COLOR,
) {
    FIXME!("iface %p, processor %p, yuv %p, color %p, stub!\n", iface, processor, yuv, color);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputColorSpace(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    space: *mut D3D11_VIDEO_PROCESSOR_COLOR_SPACE,
) {
    FIXME!("iface %p, processor %p, space %p, stub!\n", iface, processor, space);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputAlphaFillMode(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    mode: *mut D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE,
    stream_idx: *mut UINT,
) {
    FIXME!("iface %p, processor %p, mode %p, stream_idx %p, stub!\n", iface, processor, mode, stream_idx);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputConstriction(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    enabled: *mut BOOL,
    size: *mut SIZE,
) {
    FIXME!("iface %p, processor %p, enabled %p, size %p, stub!\n", iface, processor, enabled, size);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputStereoMode(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    enabled: *mut BOOL,
) {
    FIXME!("iface %p, processor %p, enabled %p, stub!\n", iface, processor, enabled);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetOutputExtension(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    guid: *const GUID,
    size: UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, processor %p, guid %s, size %u, data %p, stub!\n", iface, processor, debugstr_guid(guid), size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamFrameFormat(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    format: D3D11_VIDEO_FRAME_FORMAT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, format %#x, stub!\n", iface, processor, stream_idx, format);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamColorSpace(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    space: *const D3D11_VIDEO_PROCESSOR_COLOR_SPACE,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, space %p, stub!\n", iface, processor, stream_idx, space);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamOutputRate(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    rate: D3D11_VIDEO_PROCESSOR_OUTPUT_RATE,
    repeat: BOOL,
    custom_rate: *const DXGI_RATIONAL,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, rate %#x, repeat %d, custom_rate %u/%u, stub!\n", iface, processor, stream_idx, rate, repeat, (*custom_rate).Numerator, (*custom_rate).Denominator);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamSourceRect(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    rect: *const RECT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, rect %s, stub!\n", iface, processor, stream_idx, enable, wine_dbgstr_rect(rect));
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamDestRect(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    rect: *const RECT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, rect %s, stub!\n", iface, processor, stream_idx, enable, wine_dbgstr_rect(rect));
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamAlpha(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    alpha: f32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, alpha %.8e, stub!\n", iface, processor, stream_idx, enable, alpha as core::ffi::c_double);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamPalette(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    entry_count: UINT,
    entries: *const UINT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, entry_count %u, entries %p, stub!\n", iface, processor, stream_idx, entry_count, entries);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamPixelAspectRatio(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    src_ratio: *const DXGI_RATIONAL,
    dst_ratio: *const DXGI_RATIONAL,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, src_ratio %u/%u, dst_ratio %u/%u stub!\n", iface, processor, stream_idx, enable, (*src_ratio).Numerator, (*src_ratio).Denominator, (*dst_ratio).Numerator, (*dst_ratio).Denominator);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamLumaKey(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    lower: f32,
    upper: f32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, lower %.8e, upper %.8e, stub!\n", iface, processor, stream_idx, enable, lower as core::ffi::c_double, upper as core::ffi::c_double);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamStereoFormat(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    format: D3D11_VIDEO_PROCESSOR_STEREO_FORMAT,
    left_view_frame0: BOOL,
    base_view_frame0: BOOL,
    flip_mode: D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE,
    mono_offset: i32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, format %#x, left_view_frame0 %d, base_view_frame0 %d, flip_mode %#x, mono_offset %d, stub!\n", iface, processor, stream_idx, enable, format, left_view_frame0, base_view_frame0, flip_mode, mono_offset);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamAutoProcessingMode(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, stub!\n", iface, processor, stream_idx, enable);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamFilter(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    filter: D3D11_VIDEO_PROCESSOR_FILTER,
    enable: BOOL,
    level: i32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, filter %#x, enable %d, level %d, stub!\n", iface, processor, stream_idx, filter, enable, level);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamExtension(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    guid: *const GUID,
    size: UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, processor %p, stream_idx %u, guid %s, size %u, data %p, stub!\n", iface, processor, stream_idx, debugstr_guid(guid), size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamFrameFormat(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    format: *mut D3D11_VIDEO_FRAME_FORMAT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, format %p, stub!\n", iface, processor, stream_idx, format);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamColorSpace(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    space: *mut D3D11_VIDEO_PROCESSOR_COLOR_SPACE,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, space %p, stub!\n", iface, processor, stream_idx, space);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamOutputRate(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    rate: *mut D3D11_VIDEO_PROCESSOR_OUTPUT_RATE,
    repeat: *mut BOOL,
    custom_rate: *mut DXGI_RATIONAL,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, rate %p, repeat %p, custom_rate %p, stub!\n", iface, processor, stream_idx, rate, repeat, custom_rate);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamSourceRect(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
    rect: *mut RECT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, rect %p, stub!\n", iface, processor, stream_idx, enabled, rect);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamDestRect(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
    rect: *mut RECT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, rect %p, stub!\n", iface, processor, stream_idx, enabled, rect);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamAlpha(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
    alpha: *mut f32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, alpha %p, stub!\n", iface, processor, stream_idx, enabled, alpha);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamPalette(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    count: UINT,
    entries: *mut UINT,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, count %u, entries %p, stub!\n", iface, processor, stream_idx, count, entries);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamPixelAspectRatio(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
    src_ratio: *mut DXGI_RATIONAL,
    dst_ratio: *mut DXGI_RATIONAL,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, src_ratio %p, dst_ratio %p, stub!\n", iface, processor, stream_idx, enabled, src_ratio, dst_ratio);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamLumaKey(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
    lower: *mut f32,
    upper: *mut f32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, lower %p, upper %p, stub!\n", iface, processor, stream_idx, enabled, lower, upper);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamStereoFormat(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
    format: *mut D3D11_VIDEO_PROCESSOR_STEREO_FORMAT,
    left_view_frame0: *mut BOOL,
    base_view_frame0: *mut BOOL,
    flip_mode: *mut D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE,
    mono_offset: *mut i32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, format %p, left_view_frame0 %p, base_view_frame0 %p flip_mode %p, mono_offset %p, stub!\n", iface, processor, stream_idx, enabled, format, left_view_frame0, base_view_frame0, flip_mode, mono_offset);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamAutoProcessingMode(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enabled: *mut BOOL,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enabled %p, stub!\n", iface, processor, stream_idx, enabled);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamFilter(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    filter: D3D11_VIDEO_PROCESSOR_FILTER,
    enabled: *mut BOOL,
    level: *mut i32,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, filter %#x, enabled %p, level %p, stub!\n", iface, processor, stream_idx, filter, enabled, level);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamExtension(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    guid: *const GUID,
    size: UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, processor %p, stream_idx %u, guid %s, size %u, data %p, stub!\n", iface, processor, stream_idx, debugstr_guid(guid), size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorBlt(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    view: *mut ID3D11VideoProcessorOutputView,
    frame_idx: UINT,
    stream_count: UINT,
    streams: *const D3D11_VIDEO_PROCESSOR_STREAM,
) -> HRESULT {
    FIXME!("iface %p, processor %p, view %p, frame_idx %u, stream_count %u, streams %p, stub!\n", iface, processor, view, frame_idx, stream_count, streams);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_NegotiateCryptoSessionKeyExchange(
    iface: *mut ID3D11VideoContext,
    session: *mut ID3D11CryptoSession,
    size: UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, session %p, size %u, data %p, stub!\n", iface, session, size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_EncryptionBlt(
    iface: *mut ID3D11VideoContext,
    session: *mut ID3D11CryptoSession,
    src_surface: *mut ID3D11Texture2D,
    dst_surface: *mut ID3D11Texture2D,
    iv_size: UINT,
    iv: *mut core::ffi::c_void,
) {
    FIXME!("iface %p, session %p, src_surface %p, dst_surface %p, iv_size %u, iv %p, stub!\n", iface, session, src_surface, dst_surface, iv_size, iv);
}
unsafe extern "system" fn d3d11_video_context_DecryptionBlt(
    iface: *mut ID3D11VideoContext,
    session: *mut ID3D11CryptoSession,
    src_surface: *mut ID3D11Texture2D,
    dst_surface: *mut ID3D11Texture2D,
    block_info: *mut D3D11_ENCRYPTED_BLOCK_INFO,
    key_size: UINT,
    key: *const core::ffi::c_void,
    iv_size: UINT,
    iv: *mut core::ffi::c_void,
) {
    FIXME!("iface %p, session %p, src_surface %p, dst_surface %p, block_info %p, key_size %u, key %p, iv_size %u, iv %p, stub!\n", iface, session, src_surface, dst_surface, block_info, key_size, key, iv_size, iv);
}
unsafe extern "system" fn d3d11_video_context_StartSessionKeyRefresh(
    iface: *mut ID3D11VideoContext,
    session: *mut ID3D11CryptoSession,
    random_number_size: UINT,
    random_number: *mut core::ffi::c_void,
) {
    FIXME!("iface %p, session %p, random_number_size %u, random_number %p, stub!\n", iface, session, random_number_size, random_number);
}
unsafe extern "system" fn d3d11_video_context_FinishSessionKeyRefresh(
    iface: *mut ID3D11VideoContext,
    session: *mut ID3D11CryptoSession,
) {
    FIXME!("iface %p, session %p, stub!\n", iface, session);
}
unsafe extern "system" fn d3d11_video_context_GetEncryptionBltKey(
    iface: *mut ID3D11VideoContext,
    session: *mut ID3D11CryptoSession,
    size: UINT,
    key: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, session %p, size %u, key %p, stub!\n", iface, session, size, key);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_NegotiateAuthenticatedChannelKeyExchange(
    iface: *mut ID3D11VideoContext,
    channel: *mut ID3D11AuthenticatedChannel,
    size: UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, channel %p, size %u, data %p, stub!\n", iface, channel, size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_QueryAuthenticatedChannel(
    iface: *mut ID3D11VideoContext,
    channel: *mut ID3D11AuthenticatedChannel,
    input_size: UINT,
    input: *const core::ffi::c_void,
    output_size: UINT,
    output: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, channel %p, input_size %u, input %p, output_size %u, output %p stub!\n", iface, channel, input_size, input, output_size, output);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_ConfigureAuthenticatedChannel(
    iface: *mut ID3D11VideoContext,
    channel: *mut ID3D11AuthenticatedChannel,
    input_size: UINT,
    input: *const core::ffi::c_void,
    output: *mut D3D11_AUTHENTICATED_CONFIGURE_OUTPUT,
) -> HRESULT {
    FIXME!("iface %p, channel %p, input_size %u, input %p, output %p, stub!\n", iface, channel, input_size, input, output);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorSetStreamRotation(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: BOOL,
    rotation: D3D11_VIDEO_PROCESSOR_ROTATION,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %d, rotation %#x, stub!\n", iface, processor, stream_idx, enable, rotation);
}
unsafe extern "system" fn d3d11_video_context_VideoProcessorGetStreamRotation(
    iface: *mut ID3D11VideoContext,
    processor: *mut ID3D11VideoProcessor,
    stream_idx: UINT,
    enable: *mut BOOL,
    rotation: *mut D3D11_VIDEO_PROCESSOR_ROTATION,
) {
    FIXME!("iface %p, processor %p, stream_idx %u, enable %p, rotation %p, stub!\n", iface, processor, stream_idx, enable, rotation);
}
unsafe extern "C" fn impl_from_ID3D11Multithread(iface: *mut ID3D11Multithread) -> *mut d3d11_device_context {
    let offset = core::mem::offset_of!(d3d11_device_context, ID3D11Multithread_iface);
    (iface as *mut u8).wrapping_sub(offset) as *mut d3d11_device_context
}

unsafe extern "system" fn d3d11_multithread_QueryInterface(
    iface: *mut ID3D11Multithread,
    iid: REFIID,
    out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3D11Multithread(iface);

    return d3d11_device_context_QueryInterface(
        core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface),
        iid,
        out,
    );
}

unsafe extern "system" fn d3d11_multithread_AddRef(iface: *mut ID3D11Multithread) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3D11Multithread(iface);

    return d3d11_device_context_AddRef(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d11_multithread_Release(iface: *mut ID3D11Multithread) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3D11Multithread(iface);
    return d3d11_device_context_Release(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d11_multithread_Enter(iface: *mut ID3D11Multithread) {
    let _ = iface;
    wined3d_mutex_lock();
}

unsafe extern "system" fn d3d11_multithread_Leave(iface: *mut ID3D11Multithread) {
    let _ = iface;
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d11_multithread_SetMultithreadProtected(
    iface: *mut ID3D11Multithread,
    enable: BOOL,
) -> BOOL {
    FIXME!("iface %p, enable %#x stub!\n", iface, enable);
    (TRUE as i32)
}
unsafe extern "system" fn d3d11_multithread_GetMultithreadProtected(
    iface: *mut ID3D11Multithread,
) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (TRUE as i32)
}
unsafe extern "C" fn impl_from_ID3DUserDefinedAnnotation(iface: *mut ID3DUserDefinedAnnotation) -> *mut d3d11_device_context {
    ((iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(d3d11_device_context, ID3DUserDefinedAnnotation_iface) as ULONG_PTR,
    )) as *mut d3d11_device_context
}

unsafe extern "system" fn d3d11_user_defined_annotation_QueryInterface(
    iface: *mut ID3DUserDefinedAnnotation,
    iid: REFIID,
    out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let context: *mut d3d11_device_context = impl_from_ID3DUserDefinedAnnotation(iface);
    return d3d11_device_context_QueryInterface(
        core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface),
        iid,
        out,
    );
}

unsafe extern "system" fn d3d11_user_defined_annotation_AddRef(iface: *mut ID3DUserDefinedAnnotation) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3DUserDefinedAnnotation(iface);

    return d3d11_device_context_AddRef(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d11_user_defined_annotation_Release(iface: *mut ID3DUserDefinedAnnotation) -> ULONG {
    let context: *mut d3d11_device_context = impl_from_ID3DUserDefinedAnnotation(iface);

    return d3d11_device_context_Release(core::ptr::addr_of_mut!((*context).ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d11_user_defined_annotation_BeginEvent(iface: *mut ID3DUserDefinedAnnotation, name: *const WCHAR) -> core::ffi::c_int {
    return -1;
}

unsafe extern "system" fn d3d11_user_defined_annotation_EndEvent(iface: *mut ID3DUserDefinedAnnotation) -> i32 {
    let _ = iface;
    return -1;
}
unsafe extern "system" fn d3d11_user_defined_annotation_SetMarker(
    iface: *mut ID3DUserDefinedAnnotation,
    name: *const WCHAR,
) {
    TRACE!("iface %p, name %s.\n", iface, debugstr_w(name));
}
unsafe extern "system" fn d3d11_user_defined_annotation_GetStatus(
    iface: *mut ID3DUserDefinedAnnotation,
) -> BOOL {
    TRACE!("iface %p.\n", iface);
    (FALSE as i32)
}
unsafe extern "C" fn d3d11_device_context_init(
    context: *mut d3d11_device_context,
    device: *mut d3d_device,
    type_0: D3D11_DEVICE_CONTEXT_TYPE,
) {
    (*context).ID3D11DeviceContext4_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_device_context_vtbl) as *const ID3D11DeviceContext4Vtbl;
    (*context).ID3D11Multithread_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_multithread_vtbl) as *const ID3D11MultithreadVtbl;
    (*context).ID3D11VideoContext_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_video_context_vtbl) as *const ID3D11VideoContextVtbl;
    (*context).ID3DUserDefinedAnnotation_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_user_defined_annotation_vtbl) as *const ID3DUserDefinedAnnotationVtbl;
    (*context).refcount = 1 as LONG;
    (*context).type_ = type_0;

    (*context).device = device;
    ID3D11Device5_AddRef(core::ptr::addr_of_mut!((*device).ID3D11Device5_iface));

    wined3d_private_store_init(core::ptr::addr_of_mut!((*context).private_store));
}
unsafe extern "system" fn d3d11_device_QueryInterface(iface: *mut ID3D11Device5, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    IUnknown_QueryInterface((*device).outer_unk, iid, out)
}

unsafe extern "system" fn d3d11_device_AddRef(iface: *mut ID3D11Device5) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    IUnknown_AddRef((*device).outer_unk)
}

unsafe extern "system" fn d3d11_device_Release(iface: *mut ID3D11Device5) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    IUnknown_Release((*device).outer_unk)
}

unsafe extern "system" fn d3d11_device_CreateBuffer(iface: *mut ID3D11Device5, desc: *const D3D11_BUFFER_DESC, data: *const D3D11_SUBRESOURCE_DATA, buffer: *mut *mut ID3D11Buffer) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_buffer = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3d_buffer_create(device, desc, data, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *buffer = core::ptr::addr_of_mut!((*object).ID3D11Buffer_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateTexture1D(iface: *mut ID3D11Device5, desc: *const D3D11_TEXTURE1D_DESC, data: *const D3D11_SUBRESOURCE_DATA, texture: *mut *mut ID3D11Texture1D) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_texture1d = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_texture1d_create(device, desc, data, &mut object);
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).ID3D11Texture1D_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateTexture2D(iface: *mut ID3D11Device5, desc: *const D3D11_TEXTURE2D_DESC, data: *const D3D11_SUBRESOURCE_DATA, texture: *mut *mut ID3D11Texture2D) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_texture2d = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3d_texture2d_create(device, desc, core::ptr::null_mut(), data, &mut object);
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).ID3D11Texture2D_iface) as *mut ID3D11Texture2D;

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateTexture3D(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_TEXTURE3D_DESC,
    data: *const D3D11_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D11Texture3D,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_texture3d = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3d_texture3d_create(device, desc, data, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).ID3D11Texture3D_iface) as *mut ID3D11Texture3D;

    return S_OK;
}
unsafe extern "system" fn d3d11_device_CreateShaderResourceView(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_SHADER_RESOURCE_VIEW_DESC,
    view: *mut *mut ID3D11ShaderResourceView,
) -> HRESULT {
    let mut device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_shader_resource_view = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
    *view = core::ptr::null_mut();
    if resource.is_null() {
        return E_INVALIDARG;
    }
    hr = d3d_shader_resource_view_create(device, resource, desc, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }
    *view = core::ptr::addr_of_mut!((*object).ID3D11ShaderResourceView_iface);
    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateUnorderedAccessView(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_UNORDERED_ACCESS_VIEW_DESC,
    view: *mut *mut ID3D11UnorderedAccessView,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_unordered_access_view = core::ptr::null_mut();
    let mut hr: HRESULT;

    *view = core::ptr::null_mut();

    hr = d3d11_unordered_access_view_create(device, resource, desc, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *view = core::ptr::addr_of_mut!((*object).ID3D11UnorderedAccessView_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateRenderTargetView(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_RENDER_TARGET_VIEW_DESC,
    view: *mut *mut ID3D11RenderTargetView,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_rendertarget_view = core::ptr::null_mut();

    *view = core::ptr::null_mut();

    if resource.is_null() {
        return E_INVALIDARG;
    }

    let hr: HRESULT = d3d_rendertarget_view_create(device, resource, desc, &raw mut object);
    if hr < 0 {
        return hr;
    }

    *view = &raw mut (*object).ID3D11RenderTargetView_iface;

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateDepthStencilView(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_DEPTH_STENCIL_VIEW_DESC,
    view: *mut *mut ID3D11DepthStencilView,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_depthstencil_view = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    *view = core::ptr::null_mut();

    hr = d3d_depthstencil_view_create(device, resource, desc, &mut object);
    if hr < 0 {
        return hr;
    }

    *view = core::ptr::addr_of_mut!((*object).ID3D11DepthStencilView_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateInputLayout(
    iface: *mut ID3D11Device5,
    element_descs: *const D3D11_INPUT_ELEMENT_DESC,
    element_count: UINT,
    shader_byte_code: *const core::ffi::c_void,
    shader_byte_code_length: SIZE_T,
    input_layout: *mut *mut ID3D11InputLayout,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_input_layout = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_input_layout_create(
        device,
        element_descs,
        element_count,
        shader_byte_code,
        shader_byte_code_length,
        core::ptr::addr_of_mut!(object),
    );
    if hr < 0 {
        return hr;
    }

    *input_layout = core::ptr::addr_of_mut!((*object).ID3D11InputLayout_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateVertexShader(
    iface: *mut ID3D11Device5,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    class_linkage: *mut ID3D11ClassLinkage,
    shader: *mut *mut ID3D11VertexShader,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_vertex_shader = core::ptr::null_mut::<d3d_vertex_shader>();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, class_linkage, shader);

    *shader = core::ptr::null_mut::<ID3D11VertexShader>();

    if !class_linkage.is_null() {
        WINE_FIXME!("Class linkage is not implemented yet.\n");
    }

    hr = d3d_vertex_shader_create(device, byte_code, byte_code_length, &raw mut object);
    if hr < 0 {
        return hr;
    }

    *shader = &raw mut (*object).ID3D11VertexShader_iface;

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateGeometryShader(iface: *mut ID3D11Device5, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, class_linkage: *mut ID3D11ClassLinkage, shader: *mut *mut ID3D11GeometryShader) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_geometry_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, class_linkage, shader);

    *shader = core::ptr::null_mut();

    if !class_linkage.is_null() {
        WINE_FIXME!("Class linkage is not implemented yet.\n");
    }

    hr = d3d_geometry_shader_create(
        device,
        byte_code,
        byte_code_length,
        core::ptr::null(),
        0,
        core::ptr::null(),
        0,
        0,
        &mut object,
    );
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D11GeometryShader_iface);

    S_OK
}

unsafe extern "system" fn d3d11_device_CreateGeometryShaderWithStreamOutput(
    iface: *mut ID3D11Device5,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    so_entries: *const D3D11_SO_DECLARATION_ENTRY,
    entry_count: UINT,
    buffer_strides: *const UINT,
    strides_count: UINT,
    rasterizer_stream: UINT,
    class_linkage: *mut ID3D11ClassLinkage,
    shader: *mut *mut ID3D11GeometryShader,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_geometry_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, byte_code %p, byte_code_length %Iu, so_entries %p, entry_count %u, buffer_strides %p, strides_count %u, rasterizer_stream %u, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, so_entries, entry_count, buffer_strides, strides_count, rasterizer_stream, class_linkage, shader);

    *shader = core::ptr::null_mut();

    if !class_linkage.is_null() {
        WINE_FIXME!("Class linkage is not implemented yet.\n");
    }

    hr = d3d_geometry_shader_create(
        device,
        byte_code,
        byte_code_length,
        so_entries,
        entry_count,
        buffer_strides,
        strides_count,
        rasterizer_stream,
        &mut object,
    );
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D11GeometryShader_iface) as *mut ID3D11GeometryShader;

    hr
}

unsafe extern "system" fn d3d11_device_CreatePixelShader(
    iface: *mut ID3D11Device5,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    class_linkage: *mut ID3D11ClassLinkage,
    shader: *mut *mut ID3D11PixelShader,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_pixel_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, class_linkage, shader);

    *shader = core::ptr::null_mut();

    if !class_linkage.is_null() {
        WINE_FIXME!("Class linkage is not implemented yet.\n");
    }

    hr = d3d_pixel_shader_create(
        device,
        byte_code,
        byte_code_length,
        core::ptr::addr_of_mut!(object),
    );
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D11PixelShader_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateHullShader(iface: *mut ID3D11Device5, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, class_linkage: *mut ID3D11ClassLinkage, shader: *mut *mut ID3D11HullShader) -> HRESULT {
    TRACE!("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, class_linkage, shader);
    if !class_linkage.is_null() {
        FIXME!("Class linkage is not implemented yet.\n");
    }
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_hull_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    if !class_linkage.is_null() {
    }

    hr = d3d11_hull_shader_create(device, byte_code, byte_code_length, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D11HullShader_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateDomainShader(iface: *mut ID3D11Device5, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, class_linkage: *mut ID3D11ClassLinkage, shader: *mut *mut ID3D11DomainShader) -> HRESULT {
    TRACE!("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, class_linkage, shader);
    if !class_linkage.is_null() {
        FIXME!("Class linkage is not implemented yet.\n");
    }
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_domain_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    if !class_linkage.is_null() {
    }

    hr = d3d11_domain_shader_create(device, byte_code, byte_code_length, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D11DomainShader_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateComputeShader(iface: *mut ID3D11Device5, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, class_linkage: *mut ID3D11ClassLinkage, shader: *mut *mut ID3D11ComputeShader) -> HRESULT {
    TRACE!("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n", iface, byte_code, byte_code_length, class_linkage, shader);
    if !class_linkage.is_null() {
        FIXME!("Class linkage is not implemented yet.\n");
    }
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_compute_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d11_compute_shader_create(device, byte_code, byte_code_length, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D11ComputeShader_iface);

    S_OK
}

unsafe extern "system" fn d3d11_device_CreateClassLinkage(
    iface: *mut ID3D11Device5,
    class_linkage: *mut *mut ID3D11ClassLinkage,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_class_linkage = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d11_class_linkage_create(device, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *class_linkage = core::ptr::addr_of_mut!((*object).ID3D11ClassLinkage_iface);

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateBlendState1(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_BLEND_DESC1,
    state: *mut *mut ID3D11BlendState1,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_blend_state = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_blend_state_create(device, desc, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *state = core::ptr::addr_of_mut!((*object).ID3D11BlendState1_iface) as *mut ID3D11BlendState1;

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateBlendState(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_BLEND_DESC,
    blend_state: *mut *mut ID3D11BlendState,
) -> HRESULT {
    let mut d3d11_1_desc: D3D11_BLEND_DESC1 = core::mem::zeroed();
    let mut i: u32;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    d3d11_1_desc.AlphaToCoverageEnable = (*desc).AlphaToCoverageEnable;
    d3d11_1_desc.IndependentBlendEnable = (*desc).IndependentBlendEnable;
    i = 0 as u32;
    while i < (D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT) as u32 {
        d3d11_1_desc.RenderTarget[i as usize].BlendEnable = (*desc).RenderTarget[i as usize].BlendEnable;
        d3d11_1_desc.RenderTarget[i as usize].LogicOpEnable = (FALSE as i32);
        d3d11_1_desc.RenderTarget[i as usize].SrcBlend = (*desc).RenderTarget[i as usize].SrcBlend;
        d3d11_1_desc.RenderTarget[i as usize].DestBlend = (*desc).RenderTarget[i as usize].DestBlend;
        d3d11_1_desc.RenderTarget[i as usize].BlendOp = (*desc).RenderTarget[i as usize].BlendOp;
        d3d11_1_desc.RenderTarget[i as usize].SrcBlendAlpha = (*desc).RenderTarget[i as usize].SrcBlendAlpha;
        d3d11_1_desc.RenderTarget[i as usize].DestBlendAlpha = (*desc).RenderTarget[i as usize].DestBlendAlpha;
        d3d11_1_desc.RenderTarget[i as usize].BlendOpAlpha = (*desc).RenderTarget[i as usize].BlendOpAlpha;
        d3d11_1_desc.RenderTarget[i as usize].LogicOp = D3D11_LOGIC_OP_COPY;
        d3d11_1_desc.RenderTarget[i as usize].RenderTargetWriteMask = (*desc).RenderTarget[i as usize].RenderTargetWriteMask;
        i = i.wrapping_add(1);
    }

    return d3d11_device_CreateBlendState1(
        iface,
        core::ptr::addr_of_mut!(d3d11_1_desc),
        blend_state as *mut *mut ID3D11BlendState1,
    );
}

unsafe extern "system" fn d3d11_device_CreateDepthStencilState(iface: *mut ID3D11Device5, desc: *const D3D11_DEPTH_STENCIL_DESC, depth_stencil_state: *mut *mut ID3D11DepthStencilState) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_depthstencil_state = core::ptr::null_mut();
    let hr: HRESULT = d3d_depthstencil_state_create(device, desc, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }
    *depth_stencil_state = core::ptr::addr_of_mut!((*object).ID3D11DepthStencilState_iface);
    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateRasterizerState(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_RASTERIZER_DESC,
    rasterizer_state: *mut *mut ID3D11RasterizerState,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_rasterizer_state = core::ptr::null_mut();
    let mut desc2: D3D11_RASTERIZER_DESC2 = core::mem::zeroed();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    memcpy(
        &raw mut desc2 as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        core::mem::size_of::<D3D11_RASTERIZER_DESC>() as size_t,
    );
    desc2.ForcedSampleCount = 0;
    desc2.ConservativeRaster = D3D11_CONSERVATIVE_RASTERIZATION_MODE_OFF;

    hr = d3d_rasterizer_state_create(device, &raw mut desc2, &raw mut object);
    if hr < 0 {
        return hr;
    }

    *rasterizer_state =
        &raw mut (*object).ID3D11RasterizerState2_iface as *mut ID3D11RasterizerState;

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateSamplerState(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_SAMPLER_DESC,
    sampler_state: *mut *mut ID3D11SamplerState,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_sampler_state = core::ptr::null_mut();
    let hr: HRESULT = d3d_sampler_state_create(device, desc, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }
    *sampler_state = core::ptr::addr_of_mut!((*object).ID3D11SamplerState_iface);
    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateQuery(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_QUERY_DESC,
    query: *mut *mut ID3D11Query,
) -> HRESULT {
    let device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_query = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_query_create(device, desc, (FALSE) as BOOL, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    if !query.is_null() {
        *query = core::ptr::addr_of_mut!((*object).ID3D11Query_iface) as *mut ID3D11Query;
        return S_OK;
    }

    ID3D11Query_Release(core::ptr::addr_of_mut!((*object).ID3D11Query_iface) as *mut ID3D11Query);
    return S_FALSE;
}

unsafe extern "system" fn d3d11_device_CreatePredicate(iface: *mut ID3D11Device5, desc: *const D3D11_QUERY_DESC, predicate: *mut *mut ID3D11Predicate) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_query = core::ptr::null_mut();
    let hr: HRESULT = d3d_query_create(device, desc, (TRUE) as BOOL, &mut object);
    if hr < 0 {
        return hr;
    }
    if !predicate.is_null() {
        *predicate = core::ptr::addr_of_mut!((*object).ID3D11Query_iface) as *mut ID3D11Predicate;
        return S_OK;
    }
    ID3D11Query_Release(core::ptr::addr_of_mut!((*object).ID3D11Query_iface));
    S_FALSE
}
unsafe extern "system" fn d3d11_device_CreateCounter(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_COUNTER_DESC,
    counter: *mut *mut ID3D11Counter,
) -> HRESULT {
    FIXME!("iface %p, desc %p, counter %p stub!\n", iface, desc, counter);
    E_NOTIMPL
}
unsafe extern "C" fn d3d11_deferred_context_create(
    device: *mut d3d_device,
    flags: UINT,
    context: *mut *mut d3d11_device_context,
) -> HRESULT {
    let mut object: *mut d3d11_device_context = core::ptr::null_mut::<d3d11_device_context>();
    let mut hr: HRESULT = 0;
    if flags != 0 {
        WINE_FIXME!("Ignoring flags %#x.\n", flags);
    }
    object = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<d3d11_device_context>() as size_t) as _,
    ) as *mut d3d11_device_context;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    d3d11_device_context_init(object, device, D3D11_DEVICE_CONTEXT_DEFERRED);
    hr = wined3d_deferred_context_create(
        (*device).wined3d_device,
        &raw mut (*object).wined3d_context,
    );
    if hr < 0 {
        WINE_WARN!("Failed to create wined3d deferred context, hr %#lx.\n", hr);
        free(object as *mut ::core::ffi::c_void);
        return hr;
    }
    WINE_TRACE!("Created deferred context %p.\n", object);
    *context = object;
    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateDeferredContext(iface: *mut ID3D11Device5, flags: UINT, context: *mut *mut ID3D11DeviceContext) -> HRESULT {
    let device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_device_context = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d11_deferred_context_create(device, flags, &raw mut object);
    if hr < 0 {
        return hr;
    }

    *context = core::ptr::addr_of_mut!((*object).ID3D11DeviceContext4_iface) as *mut ID3D11DeviceContext;
    return S_OK;
}
unsafe extern "system" fn d3d11_device_OpenSharedResource(
    iface: *mut ID3D11Device5,
    resource: HANDLE,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, resource %p, iid %s, out %p stub!\n", iface, resource, debugstr_guid(iid), out);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CheckFormatSupport(
    iface: *mut ID3D11Device5,
    format: DXGI_FORMAT,
    format_support: *mut UINT,
) -> HRESULT {
    struct FlagMapping {
        rtype: wined3d_resource_type,
        bind_flags: UINT,
        usage: UINT,
        flag: D3D11_FORMAT_SUPPORT,
    }
    static flag_mapping: [FlagMapping; 12] = [
        FlagMapping { rtype: WINED3D_RTYPE_BUFFER, bind_flags: WINED3D_BIND_SHADER_RESOURCE, usage: 0, flag: D3D11_FORMAT_SUPPORT_BUFFER },
        FlagMapping { rtype: WINED3D_RTYPE_BUFFER, bind_flags: WINED3D_BIND_VERTEX_BUFFER, usage: 0, flag: D3D11_FORMAT_SUPPORT_IA_VERTEX_BUFFER },
        FlagMapping { rtype: WINED3D_RTYPE_BUFFER, bind_flags: WINED3D_BIND_INDEX_BUFFER, usage: 0, flag: D3D11_FORMAT_SUPPORT_IA_INDEX_BUFFER },
        FlagMapping { rtype: WINED3D_RTYPE_TEXTURE_1D, bind_flags: WINED3D_BIND_SHADER_RESOURCE, usage: 0, flag: D3D11_FORMAT_SUPPORT_TEXTURE1D },
        FlagMapping { rtype: WINED3D_RTYPE_TEXTURE_2D, bind_flags: WINED3D_BIND_SHADER_RESOURCE, usage: 0, flag: D3D11_FORMAT_SUPPORT_TEXTURE2D },
        FlagMapping { rtype: WINED3D_RTYPE_TEXTURE_3D, bind_flags: WINED3D_BIND_SHADER_RESOURCE, usage: 0, flag: D3D11_FORMAT_SUPPORT_TEXTURE3D },
        FlagMapping { rtype: WINED3D_RTYPE_NONE, bind_flags: WINED3D_BIND_RENDER_TARGET, usage: 0, flag: D3D11_FORMAT_SUPPORT_RENDER_TARGET },
        FlagMapping { rtype: WINED3D_RTYPE_NONE, bind_flags: WINED3D_BIND_DEPTH_STENCIL, usage: 0, flag: D3D11_FORMAT_SUPPORT_DEPTH_STENCIL },
        FlagMapping { rtype: WINED3D_RTYPE_NONE, bind_flags: WINED3D_BIND_UNORDERED_ACCESS, usage: 0, flag: D3D11_FORMAT_SUPPORT_TYPED_UNORDERED_ACCESS_VIEW },
        FlagMapping { rtype: WINED3D_RTYPE_TEXTURE_2D, bind_flags: WINED3D_BIND_SHADER_RESOURCE, usage: WINED3DUSAGE_QUERY_WRAPANDMIP, flag: D3D11_FORMAT_SUPPORT_MIP },
        FlagMapping { rtype: WINED3D_RTYPE_TEXTURE_2D, bind_flags: WINED3D_BIND_SHADER_RESOURCE, usage: WINED3DUSAGE_QUERY_GENMIPMAP, flag: D3D11_FORMAT_SUPPORT_MIP_AUTOGEN },
        FlagMapping { rtype: WINED3D_RTYPE_TEXTURE_2D, bind_flags: WINED3D_BIND_RENDER_TARGET, usage: WINED3DUSAGE_QUERY_POSTPIXELSHADER_BLENDING, flag: D3D11_FORMAT_SUPPORT_BLENDABLE },
    ];

    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut params: wined3d_device_creation_parameters = core::mem::zeroed();
    let mut wined3d_adapter: *mut wined3d_adapter = core::ptr::null_mut();
    let wined3d_format: wined3d_format_id = wined3dformat_from_dxgi_format(format);
    let mut feature_level: D3D_FEATURE_LEVEL;
    let mut wined3d: *mut wined3d;
    let mut i: UINT;
    let mut hr: HRESULT;

    if format != 0 && (wined3d_format as u64) == 0 {
        WARN!(b"Invalid format %#x.\n\0".as_ptr() as PCHAR, format);
        *format_support = 0;
        return E_FAIL;
    }

    *format_support = 0;

    wined3d_mutex_lock();
    feature_level = (*(*device).state).feature_level;
    wined3d = wined3d_device_get_wined3d((*device).wined3d_device);
    wined3d_device_get_creation_parameters((*device).wined3d_device, core::ptr::addr_of_mut!(params));
    wined3d_adapter = wined3d_get_adapter(wined3d, params.adapter_idx as UINT);
    i = 0;
    while (i as usize) < ARRAY_SIZE!(flag_mapping) as usize {
        'iter: {
            hr = wined3d_check_device_format(
                wined3d,
                wined3d_adapter,
                params.device_type,
                WINED3DFMT_UNKNOWN,
                flag_mapping[i as usize].usage,
                flag_mapping[i as usize].bind_flags,
                flag_mapping[i as usize].rtype,
                wined3d_format,
            );
            if hr == WINED3DERR_NOTAVAILABLE || hr == WINED3DOK_NOMIPGEN {
                break 'iter;
            }
            if hr != WINED3D_OK {
                WARN!(b"Failed to check device format support, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
                wined3d_mutex_unlock();
                return E_FAIL;
            }

            *format_support |= flag_mapping[i as usize].flag as UINT;
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();

    if feature_level < D3D_FEATURE_LEVEL_10_0 {
        *format_support &= !(D3D11_FORMAT_SUPPORT_BUFFER as UINT);
    }

    if *format_support
        & (D3D11_FORMAT_SUPPORT_TEXTURE1D as UINT
            | D3D11_FORMAT_SUPPORT_TEXTURE2D as UINT
            | D3D11_FORMAT_SUPPORT_TEXTURE3D as UINT)
        != 0
    {
        *format_support |= D3D11_FORMAT_SUPPORT_SHADER_LOAD as UINT;
        *format_support |= D3D11_FORMAT_SUPPORT_SHADER_SAMPLE as UINT;
        *format_support |= D3D11_FORMAT_SUPPORT_TEXTURECUBE as UINT;

        if feature_level >= D3D_FEATURE_LEVEL_10_1 {
            *format_support |= D3D11_FORMAT_SUPPORT_SHADER_GATHER as UINT;
        }

        if *format_support & (D3D11_FORMAT_SUPPORT_DEPTH_STENCIL as UINT) != 0 {
            if feature_level >= D3D_FEATURE_LEVEL_10_0 {
                *format_support |= D3D11_FORMAT_SUPPORT_SHADER_SAMPLE_COMPARISON as UINT;
            }

            if feature_level >= D3D_FEATURE_LEVEL_10_1 {
                *format_support |= D3D11_FORMAT_SUPPORT_SHADER_GATHER_COMPARISON as UINT;
            }
        }
    }

    /* d3d11 requires 4 and 8 sample counts support for formats reported to
     * support multisample. */
    if wined3d_check_device_multisample_type(
        wined3d_adapter,
        params.device_type,
        wined3d_format,
        (TRUE) as BOOL,
        WINED3D_MULTISAMPLE_4_SAMPLES,
        core::ptr::null_mut(),
    ) == WINED3D_OK
        && wined3d_check_device_multisample_type(
            wined3d_adapter,
            params.device_type,
            wined3d_format,
            (TRUE) as BOOL,
            WINED3D_MULTISAMPLE_8_SAMPLES,
            core::ptr::null_mut(),
        ) == WINED3D_OK
    {
        *format_support |= (D3D11_FORMAT_SUPPORT_MULTISAMPLE_RESOLVE as UINT)
            | (D3D11_FORMAT_SUPPORT_MULTISAMPLE_RENDERTARGET as UINT)
            | (D3D11_FORMAT_SUPPORT_MULTISAMPLE_LOAD as UINT);
    }

    return if *format_support != 0 {
        S_OK
    } else {
        E_FAIL
    };
}
unsafe extern "system" fn d3d11_device_CheckMultisampleQualityLevels(
    iface: *mut ID3D11Device5,
    format: DXGI_FORMAT,
    sample_count: UINT,
    quality_level_count: *mut UINT,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut params: wined3d_device_creation_parameters = core::mem::zeroed();
    let mut wined3d_adapter: *mut wined3d_adapter = core::ptr::null_mut();
    let mut wined3d: *mut wined3d = core::ptr::null_mut();
    let mut hr: HRESULT;

    if quality_level_count.is_null() {
        return E_INVALIDARG;
    }

    *quality_level_count = 0;

    if sample_count == 0 {
        return E_FAIL;
    }
    if sample_count == 1 {
        *quality_level_count = 1;
        return S_OK;
    }
    if sample_count > D3D11_MAX_MULTISAMPLE_SAMPLE_COUNT {
        return E_FAIL;
    }

    wined3d_mutex_lock();
    wined3d = wined3d_device_get_wined3d((*device).wined3d_device);
    wined3d_device_get_creation_parameters((*device).wined3d_device, core::ptr::addr_of_mut!(params));
    wined3d_adapter = wined3d_get_adapter(wined3d, params.adapter_idx);
    hr = wined3d_check_device_multisample_type(
        wined3d_adapter,
        params.device_type,
        wined3dformat_from_dxgi_format(format),
        (TRUE) as BOOL,
        sample_count as wined3d_multisample_type,
        quality_level_count as *mut core::ffi::c_uint,
    );
    wined3d_mutex_unlock();

    if hr == WINED3DERR_INVALIDCALL {
        return E_INVALIDARG;
    }
    if hr == WINED3DERR_NOTAVAILABLE {
        return S_OK;
    }
    hr
}
unsafe extern "system" fn d3d11_device_CheckCounterInfo(
    iface: *mut ID3D11Device5,
    info: *mut D3D11_COUNTER_INFO,
) {
    FIXME!("iface %p, info %p stub!\n", iface, info);
}
unsafe extern "system" fn d3d11_device_CheckCounter(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_COUNTER_DESC,
    r#type: *mut D3D11_COUNTER_TYPE,
    active_counter_count: *mut UINT,
    name: *mut i8,
    name_length: *mut UINT,
    units: *mut i8,
    units_length: *mut UINT,
    description: *mut i8,
    description_length: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, desc %p, r#type %p, active_counter_count %p, name %p, name_length %p, units %p, units_length %p, description %p, description_length %p stub!\n", iface, desc, r#type, active_counter_count, name, name_length, units, units_length, description, description_length);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CheckFeatureSupport(
    iface: *mut ID3D11Device5,
    feature: D3D11_FEATURE,
    feature_support_data: *mut core::ffi::c_void,
    feature_support_data_size: UINT,
) -> HRESULT {
    let device = impl_from_ID3D11Device5(iface);
    let mut wined3d_caps: wined3d_caps = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    match feature {
        D3D11_FEATURE_THREADING => {
            let threading_data = feature_support_data as *mut D3D11_FEATURE_DATA_THREADING;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_THREADING>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            (*threading_data).DriverConcurrentCreates = (TRUE as i32);
            (*threading_data).DriverCommandLists = (TRUE as i32);
            return S_OK;
        }

        D3D11_FEATURE_DOUBLES => {
            let doubles_data = feature_support_data as *mut D3D11_FEATURE_DATA_DOUBLES;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_DOUBLES>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            (*doubles_data).DoublePrecisionFloatShaderOps = wined3d_caps.shader_double_precision as BOOL;
            return S_OK;
        }

        D3D11_FEATURE_D3D9_OPTIONS => {
            let options = feature_support_data as *mut D3D11_FEATURE_DATA_D3D9_OPTIONS;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_D3D9_OPTIONS>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            (*options).FullNonPow2TextureSupport =
                ((wined3d_caps.TextureCaps & WINED3DPTEXTURECAPS_POW2) == 0) as BOOL;
            return S_OK;
        }

        D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS => {
            let options_0 = feature_support_data as *mut D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            (*options_0).ComputeShaders_Plus_RawAndStructuredBuffers_Via_Shader_4_x =
                (wined3d_caps.max_feature_level as core::ffi::c_uint >= WINED3D_FEATURE_LEVEL_11 as core::ffi::c_uint) as BOOL;
            return S_OK;
        }

        D3D11_FEATURE_D3D11_OPTIONS => {
            let options_1 = feature_support_data as *mut D3D11_FEATURE_DATA_D3D11_OPTIONS;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_D3D11_OPTIONS>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            FIXME!("Returning fake Options support data.\n");
            (*options_1).OutputMergerLogicOp = (FALSE as i32);
            (*options_1).UAVOnlyRenderingForcedSampleCount = (FALSE as i32);
            (*options_1).DiscardAPIsSeenByDriver = (FALSE as i32);
            (*options_1).FlagsForUpdateAndCopySeenByDriver = (FALSE as i32);
            (*options_1).ClearView = (FALSE as i32);
            (*options_1).CopyWithOverlap = (FALSE as i32);
            (*options_1).ConstantBufferPartialUpdate = (TRUE as i32);
            (*options_1).ConstantBufferOffsetting = (TRUE as i32);
            (*options_1).MapNoOverwriteOnDynamicConstantBuffer = (TRUE as i32);
            (*options_1).MapNoOverwriteOnDynamicBufferSRV = (TRUE as i32);
            (*options_1).MultisampleRTVWithForcedSampleCountOne = (FALSE as i32);
            (*options_1).SAD4ShaderInstructions = (FALSE as i32);
            (*options_1).ExtendedDoublesShaderInstructions = (FALSE as i32);
            (*options_1).ExtendedResourceSharing = (FALSE as i32);
            return S_OK;
        }

        D3D11_FEATURE_D3D11_OPTIONS1 => {
            let options_2 = feature_support_data as *mut D3D11_FEATURE_DATA_D3D11_OPTIONS1;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_D3D11_OPTIONS1>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            FIXME!("Returning fake Options1 support data.\n");
            (*options_2).TiledResourcesTier = D3D11_TILED_RESOURCES_NOT_SUPPORTED;
            (*options_2).MinMaxFiltering = wined3d_caps.min_max_filtering as BOOL;
            (*options_2).ClearViewAlsoSupportsDepthOnlyFormats = (FALSE as i32);
            (*options_2).MapOnDefaultBuffers = (FALSE as i32);
            return S_OK;
        }

        D3D11_FEATURE_D3D11_OPTIONS2 => {
            let options_3 = feature_support_data as *mut D3D11_FEATURE_DATA_D3D11_OPTIONS2;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_D3D11_OPTIONS2>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            (*options_3).PSSpecifiedStencilRefSupported = wined3d_caps.stencil_export as BOOL;
            (*options_3).TypedUAVLoadAdditionalFormats = (FALSE as i32);
            (*options_3).ROVsSupported = (FALSE as i32);
            (*options_3).ConservativeRasterizationTier = D3D11_CONSERVATIVE_RASTERIZATION_NOT_SUPPORTED;
            (*options_3).TiledResourcesTier = D3D11_TILED_RESOURCES_NOT_SUPPORTED;
            (*options_3).MapOnDefaultTextures = (FALSE as i32);
            (*options_3).StandardSwizzle = (FALSE as i32);
            (*options_3).UnifiedMemoryArchitecture = (FALSE as i32);
            return S_OK;
        }

        D3D11_FEATURE_D3D11_OPTIONS3 => {
            let options_4 = feature_support_data as *mut D3D11_FEATURE_DATA_D3D11_OPTIONS3;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_D3D11_OPTIONS3>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            (*options_4).VPAndRTArrayIndexFromAnyShaderFeedingRasterizer =
                wined3d_caps.viewport_array_index_any_shader as BOOL;
            return S_OK;
        }

        D3D11_FEATURE_ARCHITECTURE_INFO => {
            let options_5 = feature_support_data as *mut D3D11_FEATURE_DATA_ARCHITECTURE_INFO;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_ARCHITECTURE_INFO>() as usize {
                WARN!("Invalid data size.\n");
                return E_INVALIDARG;
            }

            FIXME!("Returning fake data architecture info.\n");
            (*options_5).TileBasedDeferredRenderer = (FALSE as i32);
            return S_OK;
        }

        D3D11_FEATURE_FORMAT_SUPPORT => {
            let data = feature_support_data as *mut D3D11_FEATURE_DATA_FORMAT_SUPPORT;
            if feature_support_data_size as usize != core::mem::size_of::<D3D11_FEATURE_DATA_FORMAT_SUPPORT>() as usize {
                WARN!("Invalid size %u for D3D11_FEATURE_FORMAT_SUPPORT.\n", feature_support_data_size);
                return E_INVALIDARG;
            }

            return d3d11_device_CheckFormatSupport(
                iface,
                (*data).InFormat,
                core::ptr::addr_of_mut!((*data).OutFormatSupport),
            );
        }

        D3D11_FEATURE_D3D9_SIMPLE_INSTANCING_SUPPORT => {
            let data_0 = feature_support_data as *mut D3D11_FEATURE_DATA_D3D9_SIMPLE_INSTANCING_SUPPORT;
            if feature_support_data_size as usize
                != core::mem::size_of::<D3D11_FEATURE_DATA_D3D9_SIMPLE_INSTANCING_SUPPORT>() as usize
            {
                WARN!("Invalid size %u for D3D11_FEATURE_D3D9_SIMPLE_INSTANCING_SUPPORT.\n", feature_support_data_size);
                return E_INVALIDARG;
            }

            wined3d_mutex_lock();
            hr = wined3d_device_get_device_caps((*device).wined3d_device, core::ptr::addr_of_mut!(wined3d_caps));
            wined3d_mutex_unlock();
            if hr < 0 {
                WARN!("Failed to get device caps, hr %#lx.\n", hr);
                return hr;
            }

            (*data_0).SimpleInstancingSupported = wined3d_caps.simple_instancing as BOOL;
            return S_OK;
        }

        _ => {
            FIXME!("Unhandled feature %#x.\n", feature as core::ffi::c_uint);
            return E_NOTIMPL;
        }
    }
}

unsafe extern "system" fn d3d11_device_GetPrivateData(iface: *mut ID3D11Device5, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = ID3D11Device5_QueryInterface(iface, &IID_IDXGIDevice, &mut dxgi_device as *mut *mut IDXGIDevice as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }
    hr = IDXGIDevice_GetPrivateData(dxgi_device, guid, data_size, data);
    IDXGIDevice_Release(dxgi_device);

    hr
}

unsafe extern "system" fn d3d11_device_SetPrivateData(iface: *mut ID3D11Device5, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = ID3D11Device5_QueryInterface(iface, &IID_IDXGIDevice, core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }
    hr = IDXGIDevice_SetPrivateData(dxgi_device, guid, data_size, data);
    IDXGIDevice_Release(dxgi_device);

    hr
}

unsafe extern "system" fn d3d11_device_SetPrivateDataInterface(
    iface: *mut ID3D11Device5,
    guid: REFGUID,
    data: *const IUnknown,
) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut hr: HRESULT;

    if {
        hr = ID3D11Device5_QueryInterface(
            iface,
            core::ptr::addr_of!(IID_IDXGIDevice),
            core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void,
        );
        hr
    } < 0
    {
        return hr;
    }
    hr = IDXGIDevice_SetPrivateDataInterface(dxgi_device, guid, data);
    IDXGIDevice_Release(dxgi_device);

    return hr;
}

unsafe extern "system" fn d3d11_device_GetFeatureLevel(iface: *mut ID3D11Device5) -> D3D_FEATURE_LEVEL {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);

    return (*(*device).state).feature_level;
}
unsafe extern "system" fn d3d11_device_GetCreationFlags(iface: *mut ID3D11Device5) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3d11_device_GetDeviceRemovedReason(
    iface: *mut ID3D11Device5,
) -> HRESULT {
    WARN!("iface %p stub!\n", iface);
    S_OK
}

unsafe extern "system" fn d3d11_device_GetImmediateContext(iface: *mut ID3D11Device5, immediate_context: *mut *mut ID3D11DeviceContext) {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);

    *immediate_context = core::ptr::addr_of_mut!((*device).immediate_context.ID3D11DeviceContext4_iface) as *mut ID3D11DeviceContext;
    ID3D11DeviceContext_AddRef(*immediate_context);
}
unsafe extern "system" fn d3d11_device_SetExceptionMode(
    iface: *mut ID3D11Device5,
    flags: UINT,
) -> HRESULT {
    FIXME!("iface %p, flags %#x stub!\n", iface, flags);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_device_GetExceptionMode(iface: *mut ID3D11Device5) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}

unsafe extern "system" fn d3d11_device_GetImmediateContext1(iface: *mut ID3D11Device5, immediate_context: *mut *mut ID3D11DeviceContext1) {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    *immediate_context = core::ptr::addr_of_mut!((*device).immediate_context.ID3D11DeviceContext4_iface) as *mut ID3D11DeviceContext1;
    ID3D11DeviceContext1_AddRef(*immediate_context);
}

unsafe extern "system" fn d3d11_device_CreateDeferredContext1(
    iface: *mut ID3D11Device5,
    flags: UINT,
    context: *mut *mut ID3D11DeviceContext1,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d11_device_context = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d11_deferred_context_create(device, flags, &raw mut object);
    if hr < 0 {
        return hr;
    }

    *context = core::ptr::addr_of_mut!((*object).ID3D11DeviceContext4_iface) as *mut ID3D11DeviceContext1;
    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateRasterizerState1(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_RASTERIZER_DESC1,
    state: *mut *mut ID3D11RasterizerState1,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_rasterizer_state = core::ptr::null_mut();
    let mut desc2: D3D11_RASTERIZER_DESC2 = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    memcpy(
        &raw mut desc2 as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        core::mem::size_of::<D3D11_RASTERIZER_DESC1>(),
    );
    desc2.ConservativeRaster = D3D11_CONSERVATIVE_RASTERIZATION_MODE_OFF;

    hr = d3d_rasterizer_state_create(device, &raw mut desc2, &raw mut object);
    if hr < 0 {
        return hr;
    }

    *state = core::ptr::addr_of_mut!((*object).ID3D11RasterizerState2_iface) as *mut ID3D11RasterizerState1;

    S_OK
}

unsafe extern "system" fn d3d11_device_CreateDeviceContextState(
    iface: *mut ID3D11Device5,
    flags: UINT,
    feature_levels: *const D3D_FEATURE_LEVEL,
    feature_level_count: UINT,
    sdk_version: UINT,
    emulated_interface: REFIID,
    chosen_feature_level: *mut D3D_FEATURE_LEVEL,
    state: *mut *mut ID3DDeviceContextState,
) -> HRESULT {
    TRACE!("iface %p, flags %#x, feature_levels %p, feature_level_count %u, sdk_version %u, emulated_interface %s, chosen_feature_level %p, state %p.\n", iface, flags, feature_levels, feature_level_count, sdk_version, debugstr_guid(emulated_interface), chosen_feature_level, state);
    if flags != 0 {
        FIXME!("Ignoring flags %#x.\n", flags);
    }
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut state_impl: *mut d3d_device_context_state = core::ptr::null_mut();
    let mut wined3d_state: *mut wined3d_state = core::ptr::null_mut();
    let mut feature_level: D3D_FEATURE_LEVEL = 0 as D3D_FEATURE_LEVEL;
    let mut hr: HRESULT = E_INVALIDARG;

    wined3d_mutex_lock();

    'fail: {
        if feature_level_count == 0 {
            break 'fail;
        }

        hr = wined3d_state_create(
            (*device).wined3d_device,
            feature_levels as *const wined3d_feature_level,
            feature_level_count,
            core::ptr::addr_of_mut!(wined3d_state),
        );
        if hr < 0 {
            break 'fail;
        }

        feature_level = d3d_feature_level_from_wined3d(wined3d_state_get_feature_level(wined3d_state));

        if !chosen_feature_level.is_null() {
            *chosen_feature_level = feature_level;
        }

        if state.is_null() {
            wined3d_state_destroy(wined3d_state);
            wined3d_mutex_unlock();
            return S_FALSE;
        }

        state_impl = calloc(
            1,
            (core::mem::size_of::<d3d_device_context_state>()) as _,
        ) as *mut d3d_device_context_state;
        if state_impl.is_null() {
            wined3d_state_destroy(wined3d_state);
            hr = E_OUTOFMEMORY;
            break 'fail;
        }

        d3d_device_context_state_init(state_impl, device, feature_level, emulated_interface);
        if d3d_device_context_state_add_entry(state_impl, device, wined3d_state) == 0 {
            wined3d_state_destroy(wined3d_state);
            ID3DDeviceContextState_Release(core::ptr::addr_of_mut!((*state_impl).ID3DDeviceContextState_iface));
            hr = E_FAIL;
            break 'fail;
        }

        *state = core::ptr::addr_of_mut!((*state_impl).ID3DDeviceContextState_iface);
        (*device).d3d11_only = (FALSE as i32);
        wined3d_mutex_unlock();

        return S_OK;
    }

    wined3d_mutex_unlock();
    if !chosen_feature_level.is_null() {
        *chosen_feature_level = 0;
    }
    if !state.is_null() {
        *state = core::ptr::null_mut();
    }
    hr
}
unsafe extern "system" fn d3d11_device_OpenSharedResource1(
    iface: *mut ID3D11Device5,
    handle: HANDLE,
    iid: REFIID,
    resource: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, handle %p, iid %s, resource %p stub!\n", iface, handle, debugstr_guid(iid), resource);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_device_OpenSharedResourceByName(
    iface: *mut ID3D11Device5,
    name: *const WCHAR,
    access: DWORD,
    iid: REFIID,
    resource: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, name %s, access %#lx, iid %s, resource %p stub!\n", iface, debugstr_w(name), access, debugstr_guid(iid), resource);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_device_GetImmediateContext2(
    iface: *mut ID3D11Device5,
    context: *mut *mut ID3D11DeviceContext2,
) {
    FIXME!("iface %p, context %p stub!\n", iface, context);
}
unsafe extern "system" fn d3d11_device_CreateDeferredContext2(
    iface: *mut ID3D11Device5,
    flags: UINT,
    context: *mut *mut ID3D11DeviceContext2,
) -> HRESULT {
    FIXME!("iface %p, flags %#x, context %p stub!\n", iface, flags, context);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_device_GetResourceTiling(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    tile_count: *mut UINT,
    mip_desc: *mut D3D11_PACKED_MIP_DESC,
    tile_shape: *mut D3D11_TILE_SHAPE,
    subresource_tiling_count: *mut UINT,
    first_subresource_tiling: UINT,
    subresource_tiling: *mut D3D11_SUBRESOURCE_TILING,
) {
    FIXME!("iface %p, resource %p, tile_count %p, mip_desc %p, tile_shape %p, subresource_tiling_count %p, first_subresource_tiling %u, subresource_tiling %p stub!\n", iface, resource, tile_count, mip_desc, tile_shape, subresource_tiling_count, first_subresource_tiling, subresource_tiling);
}
unsafe extern "system" fn d3d11_device_CheckMultisampleQualityLevels1(
    iface: *mut ID3D11Device5,
    format: DXGI_FORMAT,
    sample_count: UINT,
    flags: UINT,
    quality_level_count: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, format %#x, sample_count %u, flags %#x, quality_level_count %p stub!\n", iface, format, sample_count, flags, quality_level_count);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut d3d_device {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_device, IUnknown_inner)) as *mut d3d_device
}
unsafe extern "system" fn d3d_device_inner_QueryInterface(iface: *mut IUnknown, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let device = impl_from_IUnknown(iface);

    if IsEqualGUID!(riid, &raw const IID_ID3D11Device5)
        || IsEqualGUID!(riid, &raw const IID_ID3D11Device4)
        || IsEqualGUID!(riid, &raw const IID_ID3D11Device3)
        || IsEqualGUID!(riid, &raw const IID_ID3D11Device2)
        || IsEqualGUID!(riid, &raw const IID_ID3D11Device1)
        || IsEqualGUID!(riid, &raw const IID_ID3D11Device)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *out = &raw mut (*device).ID3D11Device5_iface as *mut core::ffi::c_void;
    } else if (*device).d3d11_only == 0
        && (IsEqualGUID!(riid, &raw const IID_ID3D10Device1)
            || IsEqualGUID!(riid, &raw const IID_ID3D10Device))
    {
        *out = &raw mut (*device).ID3D10Device1_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ID3D10Multithread) {
        *out = &raw mut (*device).ID3D10Multithread_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IWineDXGIDeviceParent) {
        *out = &raw mut (*device).IWineDXGIDeviceParent_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_ID3D11VideoDevice)
        || IsEqualGUID!(riid, &raw const IID_ID3D11VideoDevice1)
    {
        *out = &raw mut (*device).ID3D11VideoDevice1_iface as *mut core::ffi::c_void;
    } else {
        WARN!(
            b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR,
            debugstr_guid(riid),
        );
        *out = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn d3d_device_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let device: *mut d3d_device = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*device).refcount) as *mut _) as ULONG;

    refcount
}
unsafe extern "system" fn d3d_device_inner_Release(iface: *mut IUnknown) -> ULONG {
    let device: *mut d3d_device = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*device).refcount) as *mut ::core::ffi::c_long) as ULONG;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    if refcount == 0 {
        if !(*device).state.is_null() {
            d3d_device_context_state_private_release((*device).state);
        }
        i = 0 as ::core::ffi::c_uint;
        while (i as SIZE_T) < (*device).context_state_count {
            d3d_device_context_state_remove_entry(*(*device).context_states.offset(i as isize), device);
            i = i.wrapping_add(1);
        }
        free((*device).context_states as *mut ::core::ffi::c_void);
        d3d11_device_context_cleanup(core::ptr::addr_of_mut!((*device).immediate_context));
        if !(*device).wined3d_device.is_null() {
            wined3d_device_decref((*device).wined3d_device);
        }
        wine_rb_destroy(core::ptr::addr_of_mut!((*device).sampler_states), None, core::ptr::null_mut());
        wine_rb_destroy(core::ptr::addr_of_mut!((*device).rasterizer_states), None, core::ptr::null_mut());
        wine_rb_destroy(core::ptr::addr_of_mut!((*device).depthstencil_states), None, core::ptr::null_mut());
        wine_rb_destroy(core::ptr::addr_of_mut!((*device).blend_states), None, core::ptr::null_mut());
    }

    return refcount;
}

unsafe extern "system" fn d3d10_device_QueryInterface(iface: *mut ID3D10Device1, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    return IUnknown_QueryInterface((*device).outer_unk, iid, out);
}

unsafe extern "system" fn d3d10_device_AddRef(iface: *mut ID3D10Device1) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    IUnknown_AddRef((*device).outer_unk)
}

unsafe extern "system" fn d3d10_device_Release(iface: *mut ID3D10Device1) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    IUnknown_Release((*device).outer_unk)
}
unsafe extern "C" fn d3d10_device_get_constant_buffers(
    iface: *mut ID3D10Device1,
    type_: wined3d_shader_type,
    start_slot: UINT,
    buffer_count: UINT,
    buffers: *mut *mut ID3D10Buffer,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < buffer_count {
        let mut state: wined3d_constant_buffer_state = wined3d_constant_buffer_state {
            buffer: core::ptr::null_mut::<wined3d_buffer>(),
            offset: 0,
            size: 0,
        };
        let mut buffer_impl: *mut d3d_buffer = core::ptr::null_mut::<d3d_buffer>();

        wined3d_device_context_get_constant_buffer(
            (*device).immediate_context.wined3d_context,
            type_,
            start_slot.wrapping_add(i),
            &mut state,
        );

        if state.buffer.is_null() {
            *buffers.add(i as usize) = core::ptr::null_mut::<ID3D10Buffer>();
        } else {
            buffer_impl = wined3d_buffer_get_parent(state.buffer) as *mut d3d_buffer;
            *buffers.add(i as usize) = core::ptr::addr_of_mut!((*buffer_impl).ID3D10Buffer_iface);
            ID3D10Buffer_AddRef(*buffers.add(i as usize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "C" fn d3d10_device_set_constant_buffers(iface: *mut ID3D10Device1, type_0: wined3d_shader_type, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D10Buffer) {
    let mut wined3d_buffers: [wined3d_constant_buffer_state; (D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as _)] = [wined3d_constant_buffer_state {
        buffer: core::ptr::null_mut::<wined3d_buffer>(),
        offset: 0,
        size: 0,
    }; (D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT as _)];
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: core::ffi::c_uint;

    if buffer_count as usize > ARRAY_SIZE!(wined3d_buffers) as usize {
        WARN!(b"Buffer count %u exceeds limit; ignoring call.\n\0".as_ptr() as PCHAR, buffer_count);
        return;
    }

    i = 0;
    while i < buffer_count {
        let buffer: *mut d3d_buffer = unsafe_impl_from_ID3D10Buffer(*buffers.add(i as usize));

        wined3d_buffers[i as usize].buffer = if !buffer.is_null() {
            (*buffer).wined3d_buffer
        } else {
            core::ptr::null_mut::<wined3d_buffer>()
        };
        wined3d_buffers[i as usize].offset = 0;
        wined3d_buffers[i as usize].size = (WINED3D_MAX_CONSTANT_BUFFER_SIZE as usize)
            .wrapping_mul(core::mem::size_of::<wined3d_vec4>() as usize)
            as core::ffi::c_uint;
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_constant_buffers(
        (*device).immediate_context.wined3d_context,
        type_0,
        start_slot,
        buffer_count,
        wined3d_buffers.as_mut_ptr() as *mut wined3d_constant_buffer_state,
    );
}
unsafe extern "C" fn d3d10_device_set_shader_resource_views(
    iface: *mut ID3D10Device1,
    type_0: wined3d_shader_type,
    start_slot: core::ffi::c_uint,
    count: core::ffi::c_uint,
    views: *const *mut ID3D10ShaderResourceView,
) {
    let mut wined3d_views: [*mut wined3d_shader_resource_view; (D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as _)] =
        [core::ptr::null_mut::<wined3d_shader_resource_view>(); (D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as _)];
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: core::ffi::c_uint;

    if count as usize > ARRAY_SIZE!(wined3d_views) as usize {
        WARN!(b"View count %u exceeds limit; ignoring call.\n\0".as_ptr() as PCHAR, count);
        return;
    }

    i = 0;
    while i < count {
        let view: *mut d3d_shader_resource_view =
            unsafe_impl_from_ID3D10ShaderResourceView(*views.offset(i as isize));

        wined3d_views[i as usize] = if !view.is_null() {
            (*view).wined3d_view
        } else {
            core::ptr::null_mut::<wined3d_shader_resource_view>()
        };
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_shader_resource_views(
        (*device).immediate_context.wined3d_context,
        type_0,
        start_slot,
        count,
        wined3d_views.as_mut_ptr(),
    );
}
unsafe extern "C" fn d3d10_device_set_samplers(iface: *mut ID3D10Device1, type_: wined3d_shader_type, start_slot: u32, count: u32, samplers: *const *mut ID3D10SamplerState) {
    let mut wined3d_samplers: [*mut wined3d_sampler; (D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as _)] = [core::ptr::null_mut(); (D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as _)];
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: u32;

    if (count as usize) > ARRAY_SIZE!(wined3d_samplers) as usize {
        WARN!("Sampler count %u exceeds limit; ignoring call.\n", count);
        return;
    }

    i = 0;
    while i < count {
        let sampler: *mut d3d_sampler_state = unsafe_impl_from_ID3D10SamplerState(*samplers.offset(i as isize));

        wined3d_samplers[i as usize] = if !sampler.is_null() {
            (*sampler).wined3d_sampler
        } else {
            core::ptr::null_mut()
        };
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_samplers(
        (*device).immediate_context.wined3d_context,
        type_,
        start_slot,
        count,
        wined3d_samplers.as_mut_ptr(),
    );
}
unsafe extern "system" fn d3d10_device_VSSetConstantBuffers(iface: *mut ID3D10Device1, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D10Buffer) {
    d3d10_device_set_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, buffer_count, buffers);
}
unsafe extern "system" fn d3d10_device_PSSetShaderResources(iface: *mut ID3D10Device1, start_slot: UINT, view_count: UINT, views: *const *mut ID3D10ShaderResourceView) {
    d3d10_device_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, view_count, views);
}

unsafe extern "system" fn d3d10_device_PSSetShader(iface: *mut ID3D10Device1, shader: *mut ID3D10PixelShader) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let ps: *mut d3d_pixel_shader = unsafe_impl_from_ID3D10PixelShader(shader);

    wined3d_device_context_set_shader(
        (*device).immediate_context.wined3d_context,
        WINED3D_SHADER_TYPE_PIXEL,
        if !ps.is_null() { (*ps).wined3d_shader } else { core::ptr::null_mut() },
    );
}

unsafe extern "system" fn d3d10_device_PSSetSamplers(iface: *mut ID3D10Device1, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D10SamplerState) {
    d3d10_device_set_samplers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, sampler_count, samplers);
}

unsafe extern "system" fn d3d10_device_VSSetShader(iface: *mut ID3D10Device1, shader: *mut ID3D10VertexShader) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let vs: *mut d3d_vertex_shader = unsafe_impl_from_ID3D10VertexShader(shader);
    wined3d_device_context_set_shader(
        (*device).immediate_context.wined3d_context,
        WINED3D_SHADER_TYPE_VERTEX,
        if !vs.is_null() { (*vs).wined3d_shader } else { core::ptr::null_mut() },
    );
}

unsafe extern "system" fn d3d10_device_DrawIndexed(iface: *mut ID3D10Device1, index_count: UINT, start_index_location: UINT, base_vertex_location: INT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    wined3d_device_context_draw_indexed((*device).immediate_context.wined3d_context, base_vertex_location as ::core::ffi::c_int, start_index_location as ::core::ffi::c_uint, index_count as ::core::ffi::c_uint, 0, 0);
}

unsafe extern "system" fn d3d10_device_Draw(iface: *mut ID3D10Device1, vertex_count: UINT, start_vertex_location: UINT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    wined3d_device_context_draw((*device).immediate_context.wined3d_context, start_vertex_location, vertex_count, 0, 0);
}
unsafe extern "system" fn d3d10_device_PSSetConstantBuffers(iface: *mut ID3D10Device1, start_slot: core::ffi::c_uint, buffer_count: core::ffi::c_uint, buffers: *const *mut ID3D10Buffer) {
    d3d10_device_set_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, buffer_count, buffers);
}

unsafe extern "system" fn d3d10_device_IASetInputLayout(iface: *mut ID3D10Device1, input_layout: *mut ID3D10InputLayout) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let layout: *mut d3d_input_layout = unsafe_impl_from_ID3D10InputLayout(input_layout);

    wined3d_device_context_set_vertex_declaration(
        (*device).immediate_context.wined3d_context,
        if !layout.is_null() {
            (*layout).wined3d_decl
        } else {
            core::ptr::null_mut::<wined3d_vertex_declaration>()
        },
    );
}

unsafe extern "system" fn d3d10_device_IASetVertexBuffers(iface: *mut ID3D10Device1, start_slot: UINT, mut buffer_count: UINT, buffers: *const *mut ID3D10Buffer, strides: *const UINT, offsets: *const UINT) {
    let mut streams: [wined3d_stream_state; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)] = core::mem::zeroed();
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT;

    if buffer_count as usize > ARRAY_SIZE!(streams) as usize {
        WARN!(b"Buffer count %u exceeds limit.\n\0".as_ptr() as PCHAR, buffer_count);
        buffer_count = ARRAY_SIZE!(streams) as UINT;
    }

    i = 0;
    while i < buffer_count {
        let buffer: *mut d3d_buffer = unsafe_impl_from_ID3D10Buffer(*buffers.add(i as usize));

        streams[i as usize].buffer = if buffer.is_null() {
            core::ptr::null_mut()
        } else {
            (*buffer).wined3d_buffer
        };
        streams[i as usize].offset = *offsets.add(i as usize);
        streams[i as usize].stride = *strides.add(i as usize);
        streams[i as usize].frequency = 1 as UINT;
        streams[i as usize].flags = 0 as UINT;
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_stream_sources((*device).immediate_context.wined3d_context,
            start_slot, buffer_count, core::ptr::addr_of_mut!(streams) as *mut wined3d_stream_state);
}

unsafe extern "system" fn d3d10_device_IASetIndexBuffer(iface: *mut ID3D10Device1, buffer: *mut ID3D10Buffer, format: DXGI_FORMAT, offset: UINT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let buffer_impl: *mut d3d_buffer = unsafe_impl_from_ID3D10Buffer(buffer);
    wined3d_device_context_set_index_buffer(
        (*device).immediate_context.wined3d_context,
        if !buffer_impl.is_null() {
            (*buffer_impl).wined3d_buffer
        } else {
            core::ptr::null_mut()
        },
        wined3dformat_from_dxgi_format(format),
        offset,
    );
}

unsafe extern "system" fn d3d10_device_DrawIndexedInstanced(iface: *mut ID3D10Device1, instance_index_count: UINT, instance_count: UINT, start_index_location: UINT, base_vertex_location: INT, start_instance_location: UINT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    wined3d_device_context_draw_indexed(
        (*device).immediate_context.wined3d_context,
        base_vertex_location as ::core::ffi::c_int,
        start_index_location as ::core::ffi::c_uint,
        instance_index_count as ::core::ffi::c_uint,
        start_instance_location as ::core::ffi::c_uint,
        instance_count as ::core::ffi::c_uint,
    );
}

unsafe extern "system" fn d3d10_device_DrawInstanced(
    iface: *mut ID3D10Device1,
    instance_vertex_count: UINT,
    instance_count: UINT,
    start_vertex_location: UINT,
    start_instance_location: UINT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    wined3d_device_context_draw(
        (*device).immediate_context.wined3d_context,
        start_vertex_location,
        instance_vertex_count,
        start_instance_location,
        instance_count,
    );
}
unsafe extern "system" fn d3d10_device_GSSetConstantBuffers(iface: *mut ID3D10Device1, start_slot: UINT, buffer_count: UINT, buffers: *const *mut ID3D10Buffer) {
    d3d10_device_set_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count, buffers);
}

unsafe extern "system" fn d3d10_device_GSSetShader(iface: *mut ID3D10Device1, shader: *mut ID3D10GeometryShader) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let gs: *mut d3d_geometry_shader = unsafe_impl_from_ID3D10GeometryShader(shader);
    wined3d_device_context_set_shader(
        (*device).immediate_context.wined3d_context,
        WINED3D_SHADER_TYPE_GEOMETRY,
        if !gs.is_null() { (*gs).wined3d_shader } else { core::ptr::null_mut() },
    );
}
unsafe extern "system" fn d3d10_device_IASetPrimitiveTopology(iface: *mut ID3D10Device1, topology: D3D10_PRIMITIVE_TOPOLOGY) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    wined3d_device_context_set_primitive_type((*device).immediate_context.wined3d_context, topology as wined3d_primitive_type, 0);
}
unsafe extern "system" fn d3d10_device_VSSetShaderResources(
    iface: *mut ID3D10Device1,
    start_slot: UINT,
    view_count: UINT,
    views: *const *mut ID3D10ShaderResourceView,
) {
    d3d10_device_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, view_count, views);
}

unsafe extern "system" fn d3d10_device_VSSetSamplers(iface: *mut ID3D10Device1, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D10SamplerState) {
    d3d10_device_set_samplers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, sampler_count, samplers);
}
unsafe extern "system" fn d3d10_device_SetPredication(iface: *mut ID3D10Device1, predicate: *mut ID3D10Predicate, value: BOOL) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let query: *mut d3d_query = unsafe_impl_from_ID3D10Query(predicate as *mut ID3D10Query);
    wined3d_device_context_set_predication(
        (*device).immediate_context.wined3d_context,
        if !query.is_null() {
            (*query).wined3d_query
        } else {
            core::ptr::null_mut()
        },
        value,
    );
}
unsafe extern "system" fn d3d10_device_GSSetShaderResources(
    iface: *mut ID3D10Device1,
    start_slot: UINT,
    view_count: UINT,
    views: *const *mut ID3D10ShaderResourceView,
) {
    d3d10_device_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, view_count, views);
}
unsafe extern "system" fn d3d10_device_GSSetSamplers(iface: *mut ID3D10Device1, start_slot: UINT, sampler_count: UINT, samplers: *const *mut ID3D10SamplerState) {
    d3d10_device_set_samplers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, sampler_count, samplers);
}

unsafe extern "system" fn d3d10_device_OMSetRenderTargets(
    iface: *mut ID3D10Device1,
    mut rtv_count: UINT,
    rtvs: *const *mut ID3D10RenderTargetView,
    depth_stencil_view: *mut ID3D10DepthStencilView,
) {
    let mut wined3d_rtvs: [*mut wined3d_rendertarget_view; (D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as _)] =
        [core::ptr::null_mut(); (D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as _)];
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut dsv: *mut d3d_depthstencil_view = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint;

    WINE_TRACE!("iface %p, rtv_count %u, rtvs %p, depth_stencil_view %p.\n", iface, rtv_count, rtvs, depth_stencil_view);

    if rtv_count > ARRAY_SIZE!(wined3d_rtvs) as UINT {
        WINE_WARN!("View count %u exceeds limit.\n", rtv_count);
        rtv_count = ARRAY_SIZE!(wined3d_rtvs) as UINT;
    }

    i = 0;
    while i < rtv_count {
        let rtv: *mut d3d_rendertarget_view =
            unsafe_impl_from_ID3D10RenderTargetView(*rtvs.offset(i as isize));

        wined3d_rtvs[i as usize] = if !rtv.is_null() {
            (*rtv).wined3d_view
        } else {
            core::ptr::null_mut()
        };
        i = i.wrapping_add(1);
    }

    dsv = unsafe_impl_from_ID3D10DepthStencilView(depth_stencil_view);

    wined3d_device_context_set_render_targets_and_unordered_access_views(
        (*device).immediate_context.wined3d_context,
        ARRAY_SIZE!(wined3d_rtvs) as ::core::ffi::c_uint,
        &raw mut wined3d_rtvs as *mut *mut wined3d_rendertarget_view,
        if !dsv.is_null() {
            (*dsv).wined3d_view
        } else {
            core::ptr::null_mut()
        },
        !(0 as UINT),
        core::ptr::null::<*mut wined3d_unordered_access_view>(),
        core::ptr::null::<::core::ffi::c_uint>(),
    );
}

unsafe extern "system" fn d3d10_device_OMSetBlendState(
    iface: *mut ID3D10Device1,
    blend_state: *mut ID3D10BlendState,
    blend_factor: *const f32,
    sample_mask: UINT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut blend_state_object: *mut d3d_blend_state;

    blend_state_object = unsafe_impl_from_ID3D10BlendState(blend_state);
    d3d11_device_context_OMSetBlendState(
        &raw mut (*device).immediate_context.ID3D11DeviceContext4_iface,
        if !blend_state_object.is_null() {
            &raw mut (*blend_state_object).ID3D11BlendState1_iface as *mut ID3D11BlendState
        } else {
            core::ptr::null_mut()
        },
        blend_factor,
        sample_mask,
    );
}

unsafe extern "system" fn d3d10_device_OMSetDepthStencilState(iface: *mut ID3D10Device1, depth_stencil_state: *mut ID3D10DepthStencilState, stencil_ref: UINT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let ds_state_object: *mut d3d_depthstencil_state;
    ds_state_object = unsafe_impl_from_ID3D10DepthStencilState(depth_stencil_state);
    d3d11_device_context_OMSetDepthStencilState(
        core::ptr::addr_of_mut!((*device).immediate_context.ID3D11DeviceContext4_iface),
        if !ds_state_object.is_null() {
            core::ptr::addr_of_mut!((*ds_state_object).ID3D11DepthStencilState_iface)
        } else {
            core::ptr::null_mut::<ID3D11DepthStencilState>()
        },
        stencil_ref,
    );
}
unsafe extern "system" fn d3d10_device_SOSetTargets(
    iface: *mut ID3D10Device1,
    target_count: UINT,
    targets: *const *mut ID3D10Buffer,
    offsets: *const UINT,
) {
    let mut outputs: [wined3d_stream_output; (WINED3D_MAX_STREAM_OUTPUT_BUFFERS as _)] = core::mem::zeroed();
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut count: u32;
    let mut i: u32;

    count = min!(target_count, ARRAY_SIZE!(outputs) as UINT);
    i = 0;
    while i < count {
        let buffer: *mut d3d_buffer = unsafe_impl_from_ID3D10Buffer(*targets.add(i as usize));

        outputs[i as usize].buffer = if !buffer.is_null() {
            (*buffer).wined3d_buffer
        } else {
            core::ptr::null_mut()
        };
        outputs[i as usize].offset = if !offsets.is_null() {
            *offsets.add(i as usize)
        } else {
            0
        };
        i = i.wrapping_add(1);
    }

    wined3d_device_context_set_stream_outputs(
        (*device).immediate_context.wined3d_context,
        core::ptr::addr_of_mut!(outputs) as *const wined3d_stream_output,
    );
}
unsafe extern "system" fn d3d10_device_DrawAuto(iface: *mut ID3D10Device1) {
    FIXME!("iface %p stub!\n", iface);
}

unsafe extern "system" fn d3d10_device_RSSetState(iface: *mut ID3D10Device1, rasterizer_state: *mut ID3D10RasterizerState) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut rasterizer_state_object: *mut d3d_rasterizer_state;

    rasterizer_state_object = unsafe_impl_from_ID3D10RasterizerState(rasterizer_state);
    d3d11_device_context_RSSetState(
        core::ptr::addr_of_mut!((*device).immediate_context.ID3D11DeviceContext4_iface),
        if !rasterizer_state_object.is_null() {
            core::ptr::addr_of_mut!((*rasterizer_state_object).ID3D11RasterizerState2_iface) as *mut ID3D11RasterizerState
        } else {
            core::ptr::null_mut::<ID3D11RasterizerState>()
        },
    );
}
unsafe extern "system" fn d3d10_device_RSSetViewports(iface: *mut ID3D10Device1, viewport_count: UINT, viewports: *const D3D10_VIEWPORT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_vp: [wined3d_viewport; (WINED3D_MAX_VIEWPORTS as _)] = core::mem::zeroed();
    let mut i: UINT;

    if viewport_count as usize > ARRAY_SIZE!(wined3d_vp) as usize {
        return;
    }

    i = 0;
    while i < viewport_count {
        wined3d_vp[i as usize].x = (*viewports.add(i as usize)).TopLeftX as f32;
        wined3d_vp[i as usize].y = (*viewports.add(i as usize)).TopLeftY as f32;
        wined3d_vp[i as usize].width = (*viewports.add(i as usize)).Width as f32;
        wined3d_vp[i as usize].height = (*viewports.add(i as usize)).Height as f32;
        wined3d_vp[i as usize].min_z = (*viewports.add(i as usize)).MinDepth as f32;
        wined3d_vp[i as usize].max_z = (*viewports.add(i as usize)).MaxDepth as f32;
        i += 1;
    }

    wined3d_device_context_set_viewports((*device).immediate_context.wined3d_context, viewport_count, wined3d_vp.as_mut_ptr());
}
unsafe extern "system" fn d3d10_device_RSSetScissorRects(
    iface: *mut ID3D10Device1,
    rect_count: UINT,
    rects: *const D3D10_RECT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    if rect_count > WINED3D_MAX_VIEWPORTS as UINT {
        return;
    }

    wined3d_device_context_set_scissor_rects(
        (*device).immediate_context.wined3d_context,
        rect_count,
        rects as *const RECT,
    );
}

unsafe extern "system" fn d3d10_device_CopySubresourceRegion(
    iface: *mut ID3D10Device1,
    dst_resource: *mut ID3D10Resource,
    dst_subresource_idx: UINT,
    dst_x: UINT,
    dst_y: UINT,
    dst_z: UINT,
    src_resource: *mut ID3D10Resource,
    src_subresource_idx: UINT,
    src_box: *const D3D10_BOX,
) {
    let mut wined3d_dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_src_box: wined3d_box = wined3d_box {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
        front: 0,
        back: 0,
    };

    if dst_resource.is_null() || src_resource.is_null() {
        return;
    }

    if !src_box.is_null() {
        wined3d_box_set(
            &raw mut wined3d_src_box,
            (*src_box).left as core::ffi::c_uint,
            (*src_box).top as core::ffi::c_uint,
            (*src_box).right as core::ffi::c_uint,
            (*src_box).bottom as core::ffi::c_uint,
            (*src_box).front as core::ffi::c_uint,
            (*src_box).back as core::ffi::c_uint,
        );
    }

    wined3d_dst_resource = wined3d_resource_from_d3d10_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d10_resource(src_resource);
    wined3d_device_context_copy_sub_resource_region(
        (*device).immediate_context.wined3d_context,
        wined3d_dst_resource,
        dst_subresource_idx as core::ffi::c_uint,
        dst_x as core::ffi::c_uint,
        dst_y as core::ffi::c_uint,
        dst_z as core::ffi::c_uint,
        wined3d_src_resource,
        src_subresource_idx as core::ffi::c_uint,
        if !src_box.is_null() {
            &raw mut wined3d_src_box
        } else {
            core::ptr::null_mut::<wined3d_box>()
        },
        0,
    );
}
unsafe extern "system" fn d3d10_device_CopyResource(iface: *mut ID3D10Device1, dst_resource: *mut ID3D10Resource, src_resource: *mut ID3D10Resource) {
    let mut wined3d_dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    WINE_TRACE!("iface %p, dst_resource %p, src_resource %p.\n", iface, dst_resource, src_resource);
    wined3d_dst_resource = wined3d_resource_from_d3d10_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d10_resource(src_resource);
    wined3d_device_context_copy_resource(
        (*device).immediate_context.wined3d_context,
        wined3d_dst_resource,
        wined3d_src_resource,
    );
}

unsafe extern "system" fn d3d10_device_UpdateSubresource(iface: *mut ID3D10Device1, resource: *mut ID3D10Resource, subresource_idx: UINT, box_0: *const D3D10_BOX, data: *const core::ffi::c_void, row_pitch: UINT, depth_pitch: UINT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_resource: *mut ID3D11Resource = core::ptr::null_mut();

    ID3D10Resource_QueryInterface(resource, &raw const IID_ID3D11Resource, core::ptr::addr_of_mut!(d3d11_resource) as *mut *mut core::ffi::c_void);
    d3d11_device_context_UpdateSubresource(core::ptr::addr_of_mut!((*device).immediate_context.ID3D11DeviceContext4_iface),
            d3d11_resource, subresource_idx, box_0 as *const D3D11_BOX, data, row_pitch, depth_pitch);
    ID3D11Resource_Release(d3d11_resource);
}

unsafe extern "system" fn d3d10_device_ClearRenderTargetView(iface: *mut ID3D10Device1, render_target_view: *mut ID3D10RenderTargetView, color_rgba: *const f32) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let view: *mut d3d_rendertarget_view = unsafe_impl_from_ID3D10RenderTargetView(render_target_view);
    let color: wined3d_color = wined3d_color {
        r: *color_rgba.offset(0 as isize),
        g: *color_rgba.offset(1 as isize),
        b: *color_rgba.offset(2 as isize),
        a: *color_rgba.offset(3 as isize),
    };
    let mut hr: HRESULT;

    if view.is_null() {
        return;
    }

    hr = wined3d_device_context_clear_rendertarget_view(
        (*device).immediate_context.wined3d_context,
        (*view).wined3d_view,
        core::ptr::null::<RECT>(),
        WINED3DCLEAR_TARGET as UINT32,
        &color,
        0.0f32,
        0 as UINT32,
    );
    if hr < 0 {
        ERR!(b"Failed to clear view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
    }
}

unsafe extern "system" fn d3d10_device_ClearDepthStencilView(iface: *mut ID3D10Device1, depth_stencil_view: *mut ID3D10DepthStencilView, flags: UINT, depth: FLOAT, stencil: UINT8) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let view: *mut d3d_depthstencil_view = unsafe_impl_from_ID3D10DepthStencilView(depth_stencil_view);
    let mut wined3d_flags: DWORD;
    let mut hr: HRESULT;

    if view.is_null() {
        return;
    }

    wined3d_flags = wined3d_clear_flags_from_d3d11_clear_flags(flags);

    hr = wined3d_device_context_clear_rendertarget_view(
        (*device).immediate_context.wined3d_context,
        (*view).wined3d_view,
        core::ptr::null_mut(),
        wined3d_flags,
        core::ptr::null_mut(),
        depth,
        stencil as UINT,
    );
    if hr < 0 {
        ERR!(b"Failed to clear view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
    }
}

unsafe extern "system" fn d3d10_device_GenerateMips(iface: *mut ID3D10Device1, view: *mut ID3D10ShaderResourceView) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let srv: *mut d3d_shader_resource_view = unsafe_impl_from_ID3D10ShaderResourceView(view);
    wined3d_device_context_generate_mipmaps((*device).immediate_context.wined3d_context, (*srv).wined3d_view);
}

unsafe extern "system" fn d3d10_device_ResolveSubresource(
    iface: *mut ID3D10Device1,
    dst_resource: *mut ID3D10Resource,
    dst_subresource_idx: UINT,
    src_resource: *mut ID3D10Resource,
    src_subresource_idx: UINT,
    format: DXGI_FORMAT,
) {
    let mut wined3d_dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_format: wined3d_format_id = WINED3DFMT_UNKNOWN;

    WINE_TRACE!("iface %p, dst_resource %p, dst_subresource_idx %u, src_resource %p, src_subresource_idx %u, format %s.\n", iface, dst_resource, dst_subresource_idx, src_resource, src_subresource_idx, debug_dxgi_format(format));

    wined3d_dst_resource = wined3d_resource_from_d3d10_resource(dst_resource);
    wined3d_src_resource = wined3d_resource_from_d3d10_resource(src_resource);
    wined3d_format = wined3dformat_from_dxgi_format(format);
    wined3d_device_context_resolve_sub_resource(
        (*device).immediate_context.wined3d_context,
        wined3d_dst_resource,
        dst_subresource_idx as core::ffi::c_uint,
        wined3d_src_resource,
        src_subresource_idx as core::ffi::c_uint,
        WINED3D_BLT_RAW as uint32_t,
        wined3d_format,
    );
}
unsafe extern "system" fn d3d10_device_VSGetConstantBuffers(iface: *mut ID3D10Device1, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D10Buffer) {
    d3d10_device_get_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, buffer_count, buffers);
}
unsafe extern "system" fn d3d10_device_PSGetShaderResources(iface: *mut ID3D10Device1, start_slot: UINT, view_count: UINT, views: *mut *mut ID3D10ShaderResourceView) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*device).immediate_context.wined3d_context,
            WINED3D_SHADER_TYPE_PIXEL,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
        *views.offset(i as isize) =
            core::ptr::addr_of_mut!((*view_impl).ID3D10ShaderResourceView1_iface) as *mut ID3D10ShaderResourceView;
        ID3D10ShaderResourceView_AddRef(*views.offset(i as isize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_PSGetShader(iface: *mut ID3D10Device1, shader: *mut *mut ID3D10PixelShader) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut shader_impl: *mut d3d_pixel_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*device).immediate_context.wined3d_context, WINED3D_SHADER_TYPE_PIXEL);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d_pixel_shader;
    wined3d_mutex_unlock();
    *shader = core::ptr::addr_of_mut!((*shader_impl).ID3D10PixelShader_iface);
    ID3D10PixelShader_AddRef(*shader);
}
unsafe extern "system" fn d3d10_device_PSGetSamplers(iface: *mut ID3D10Device1, start_slot: UINT, sampler_count: UINT, samplers: *mut *mut ID3D10SamplerState) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < sampler_count {
        let mut sampler_impl: *mut d3d_sampler_state = core::ptr::null_mut();
        let mut wined3d_sampler: *mut wined3d_sampler;

        wined3d_sampler = wined3d_device_context_get_sampler(
            (*device).immediate_context.wined3d_context,
            WINED3D_SHADER_TYPE_PIXEL,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.add(i as usize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
        *samplers.add(i as usize) = core::ptr::addr_of_mut!((*sampler_impl).ID3D10SamplerState_iface);
        ID3D10SamplerState_AddRef(*samplers.add(i as usize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_VSGetShader(iface: *mut ID3D10Device1, shader: *mut *mut ID3D10VertexShader) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut shader_impl: *mut d3d_vertex_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    WINE_TRACE!("iface %p, shader %p.\n", iface, shader);

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader(
        (*device).immediate_context.wined3d_context,
        WINED3D_SHADER_TYPE_VERTEX,
    );
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d_vertex_shader;
    wined3d_mutex_unlock();
    *shader = core::ptr::addr_of_mut!((*shader_impl).ID3D10VertexShader_iface);
    ID3D10VertexShader_AddRef(*shader);
}
unsafe extern "system" fn d3d10_device_PSGetConstantBuffers(iface: *mut ID3D10Device1, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D10Buffer) {
    d3d10_device_get_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, buffer_count, buffers);
}
unsafe extern "system" fn d3d10_device_IAGetInputLayout(iface: *mut ID3D10Device1, input_layout: *mut *mut ID3D10InputLayout) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_declaration: *mut wined3d_vertex_declaration = core::ptr::null_mut();
    let mut input_layout_impl: *mut d3d_input_layout = core::ptr::null_mut();

    WINE_TRACE!("iface %p, input_layout %p.\n", iface, input_layout);

    wined3d_mutex_lock();
    wined3d_declaration =
        wined3d_device_context_get_vertex_declaration((*device).immediate_context.wined3d_context);
    if wined3d_declaration.is_null() {
        wined3d_mutex_unlock();
        *input_layout = core::ptr::null_mut();
        return;
    }

    input_layout_impl =
        wined3d_vertex_declaration_get_parent(wined3d_declaration) as *mut d3d_input_layout;
    wined3d_mutex_unlock();
    *input_layout = core::ptr::addr_of_mut!((*input_layout_impl).ID3D10InputLayout_iface);
    ID3D10InputLayout_AddRef(*input_layout);
}
unsafe extern "system" fn d3d10_device_IAGetVertexBuffers(iface: *mut ID3D10Device1, start_slot: UINT, buffer_count: UINT, buffers: *mut *mut ID3D10Buffer, strides: *mut UINT, offsets: *mut UINT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: core::ffi::c_uint;

    wined3d_mutex_lock();
    i = 0 as core::ffi::c_uint;
    while i < buffer_count {
        let mut wined3d_buffer: *mut wined3d_buffer = core::ptr::null_mut();
        let mut buffer_impl: *mut d3d_buffer;

        if (wined3d_device_context_get_stream_source(
            (*device).immediate_context.wined3d_context,
            start_slot.wrapping_add(i),
            core::ptr::addr_of_mut!(wined3d_buffer),
            offsets.add(i as usize),
            strides.add(i as usize),
        )) < 0 as core::ffi::c_int
        {
            ERR!(b"Failed to get vertex buffer.\n\0".as_ptr() as PCHAR);
        }

        if wined3d_buffer.is_null() {
            *buffers.add(i as usize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        buffer_impl = wined3d_buffer_get_parent(wined3d_buffer) as *mut d3d_buffer;
        *buffers.add(i as usize) = core::ptr::addr_of_mut!((*buffer_impl).ID3D10Buffer_iface);
        ID3D10Buffer_AddRef(*buffers.add(i as usize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_IAGetIndexBuffer(
    iface: *mut ID3D10Device1,
    buffer: *mut *mut ID3D10Buffer,
    format: *mut DXGI_FORMAT,
    offset: *mut UINT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_format: wined3d_format_id = WINED3DFMT_UNKNOWN;
    let mut wined3d_buffer: *mut wined3d_buffer = core::ptr::null_mut();
    let mut buffer_impl: *mut d3d_buffer = core::ptr::null_mut();

    WINE_TRACE!("iface %p, buffer %p, format %p, offset %p.\n", iface, buffer, format, offset);

    wined3d_mutex_lock();
    wined3d_buffer = wined3d_device_context_get_index_buffer(
        (*device).immediate_context.wined3d_context,
        &mut wined3d_format,
        offset as *mut core::ffi::c_uint,
    );
    *format = dxgi_format_from_wined3dformat(wined3d_format);
    if wined3d_buffer.is_null() {
        wined3d_mutex_unlock();
        *buffer = core::ptr::null_mut();
        return;
    }

    buffer_impl = wined3d_buffer_get_parent(wined3d_buffer) as *mut d3d_buffer;
    wined3d_mutex_unlock();
    *buffer = core::ptr::addr_of_mut!((*buffer_impl).ID3D10Buffer_iface);
    ID3D10Buffer_AddRef(*buffer);
}

unsafe extern "system" fn d3d10_device_GSGetConstantBuffers(
    iface: *mut ID3D10Device1,
    start_slot: UINT,
    buffer_count: UINT,
    buffers: *mut *mut ID3D10Buffer,
) {
    d3d10_device_get_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count, buffers)
}

unsafe extern "system" fn d3d10_device_GSGetShader(iface: *mut ID3D10Device1, shader: *mut *mut ID3D10GeometryShader) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut shader_impl: *mut d3d_geometry_shader = core::ptr::null_mut();
    let mut wined3d_shader: *mut wined3d_shader = core::ptr::null_mut();

    wined3d_mutex_lock();
    wined3d_shader = wined3d_device_context_get_shader((*device).immediate_context.wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY);
    if wined3d_shader.is_null() {
        wined3d_mutex_unlock();
        *shader = core::ptr::null_mut();
        return;
    }

    shader_impl = wined3d_shader_get_parent(wined3d_shader) as *mut d3d_geometry_shader;
    wined3d_mutex_unlock();
    *shader = core::ptr::addr_of_mut!((*shader_impl).ID3D10GeometryShader_iface);
    ID3D10GeometryShader_AddRef(*shader);
}

unsafe extern "system" fn d3d10_device_IAGetPrimitiveTopology(iface: *mut ID3D10Device1, topology: *mut D3D10_PRIMITIVE_TOPOLOGY) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    wined3d_mutex_lock();
    wined3d_device_context_get_primitive_type((*device).immediate_context.wined3d_context, topology as *mut wined3d_primitive_type, core::ptr::null_mut());
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_VSGetShaderResources(
    iface: *mut ID3D10Device1,
    start_slot: UINT,
    view_count: UINT,
    views: *mut *mut ID3D10ShaderResourceView,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*device).immediate_context.wined3d_context,
            WINED3D_SHADER_TYPE_VERTEX,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.add(i as usize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
        *views.add(i as usize) =
            core::ptr::addr_of_mut!((*view_impl).ID3D10ShaderResourceView1_iface)
                as *mut ID3D10ShaderResourceView;
        ID3D10ShaderResourceView_AddRef(*views.add(i as usize));

        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_VSGetSamplers(iface: *mut ID3D10Device1, start_slot: UINT, sampler_count: UINT, samplers: *mut *mut ID3D10SamplerState) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < sampler_count {
        let mut sampler_impl: *mut d3d_sampler_state = core::ptr::null_mut();
        let mut wined3d_sampler: *mut wined3d_sampler = core::ptr::null_mut();

        wined3d_sampler = wined3d_device_context_get_sampler(
            (*device).immediate_context.wined3d_context,
            WINED3D_SHADER_TYPE_VERTEX,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.add(i as usize) = core::ptr::null_mut();
            i = i.wrapping_add(1);
            continue;
        }

        sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
        *samplers.add(i as usize) = core::ptr::addr_of_mut!((*sampler_impl).ID3D10SamplerState_iface);
        ID3D10SamplerState_AddRef(*samplers.add(i as usize));
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d10_device_GetPredication(iface: *mut ID3D10Device1, predicate: *mut *mut ID3D10Predicate, value: *mut BOOL) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_predicate: *mut wined3d_query = core::ptr::null_mut();
    let mut predicate_impl: *mut d3d_query;

    WINE_TRACE!("iface %p, predicate %p, value %p.\n", iface, predicate, value);

    wined3d_mutex_lock();
    wined3d_predicate = wined3d_device_context_get_predication((*device).immediate_context.wined3d_context, value);
    if wined3d_predicate.is_null() {
        wined3d_mutex_unlock();
        *predicate = core::ptr::null_mut();
        return;
    }

    predicate_impl = wined3d_query_get_parent(wined3d_predicate) as *mut d3d_query;
    wined3d_mutex_unlock();
    *predicate = core::ptr::addr_of_mut!((*predicate_impl).ID3D10Query_iface) as *mut ID3D10Predicate;
    ID3D10Predicate_AddRef(*predicate);
}

unsafe extern "system" fn d3d10_device_GSGetShaderResources(
    iface: *mut ID3D10Device1,
    start_slot: UINT,
    view_count: UINT,
    views: *mut *mut ID3D10ShaderResourceView,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT = 0;

    wined3d_mutex_lock();
    while i < view_count {
        let mut wined3d_view: *mut wined3d_shader_resource_view = core::ptr::null_mut();
        let mut view_impl: *mut d3d_shader_resource_view = core::ptr::null_mut();

        wined3d_view = wined3d_device_context_get_shader_resource_view(
            (*device).immediate_context.wined3d_context,
            WINED3D_SHADER_TYPE_GEOMETRY,
            start_slot.wrapping_add(i),
        );
        if wined3d_view.is_null() {
            *views.offset(i as isize) = core::ptr::null_mut();
        } else {
            view_impl = wined3d_shader_resource_view_get_parent(wined3d_view) as *mut d3d_shader_resource_view;
            *views.offset(i as isize) =
                core::ptr::addr_of_mut!((*view_impl).ID3D10ShaderResourceView1_iface)
                    as *mut ID3D10ShaderResourceView;
            ID3D10ShaderResourceView_AddRef(*views.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_GSGetSamplers(
    iface: *mut ID3D10Device1,
    start_slot: UINT,
    sampler_count: UINT,
    samplers: *mut *mut ID3D10SamplerState,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < sampler_count {
        let mut sampler_impl: *mut d3d_sampler_state = core::ptr::null_mut();
        let mut wined3d_sampler: *mut wined3d_sampler = core::ptr::null_mut();
        wined3d_sampler = wined3d_device_context_get_sampler(
            (*device).immediate_context.wined3d_context,
            WINED3D_SHADER_TYPE_GEOMETRY,
            start_slot.wrapping_add(i),
        );
        if wined3d_sampler.is_null() {
            *samplers.offset(i as isize) = core::ptr::null_mut();
        } else {
            sampler_impl = wined3d_sampler_get_parent(wined3d_sampler) as *mut d3d_sampler_state;
            *samplers.offset(i as isize) =
                core::ptr::addr_of_mut!((*sampler_impl).ID3D10SamplerState_iface);
            ID3D10SamplerState_AddRef(*samplers.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d10_device_OMGetRenderTargets(iface: *mut ID3D10Device1, view_count: UINT, render_target_views: *mut *mut ID3D10RenderTargetView, depth_stencil_view: *mut *mut ID3D10DepthStencilView) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_view: *mut wined3d_rendertarget_view = core::ptr::null_mut();

    wined3d_mutex_lock();
    if !render_target_views.is_null() {
        let mut view_impl: *mut d3d_rendertarget_view = core::ptr::null_mut();
        let mut i: UINT = 0;
        while i < view_count {
            wined3d_view = wined3d_device_context_get_rendertarget_view((*device).immediate_context.wined3d_context, i);
            if wined3d_view.is_null() || {
                view_impl = wined3d_rendertarget_view_get_parent(wined3d_view) as *mut d3d_rendertarget_view;
                view_impl.is_null()
            } {
                *render_target_views.add(i as usize) = core::ptr::null_mut();
            } else {
                *render_target_views.add(i as usize) =
                    core::ptr::addr_of_mut!((*view_impl).ID3D10RenderTargetView_iface);
                ID3D10RenderTargetView_AddRef(*render_target_views.add(i as usize));
            }
            i = i.wrapping_add(1);
        }
    }

    if !depth_stencil_view.is_null() {
        let mut view_impl: *mut d3d_depthstencil_view = core::ptr::null_mut();
        wined3d_view = wined3d_device_context_get_depth_stencil_view((*device).immediate_context.wined3d_context);
        if wined3d_view.is_null() || {
            view_impl = wined3d_rendertarget_view_get_parent(wined3d_view) as *mut d3d_depthstencil_view;
            view_impl.is_null()
        } {
            *depth_stencil_view = core::ptr::null_mut();
        } else {
            *depth_stencil_view =
                core::ptr::addr_of_mut!((*view_impl).ID3D10DepthStencilView_iface);
            ID3D10DepthStencilView_AddRef(*depth_stencil_view);
        }
    }
    wined3d_mutex_unlock();
}

unsafe extern "system" fn d3d10_device_OMGetBlendState(
    iface: *mut ID3D10Device1,
    blend_state: *mut *mut ID3D10BlendState,
    blend_factor: *mut FLOAT,
    sample_mask: *mut UINT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_blend_state: *mut ID3D11BlendState = core::ptr::null_mut();

    d3d11_device_context_OMGetBlendState(
        &raw mut (*device).immediate_context.ID3D11DeviceContext4_iface,
        &raw mut d3d11_blend_state,
        blend_factor,
        sample_mask,
    );

    if !blend_state.is_null() {
        if !d3d11_blend_state.is_null() {
            *blend_state = &raw mut (*impl_from_ID3D11BlendState1(
                d3d11_blend_state as *mut ID3D11BlendState1,
            ))
            .ID3D10BlendState1_iface as *mut ID3D10BlendState;
            ID3D10BlendState_AddRef(*blend_state);
        } else {
            *blend_state = core::ptr::null_mut();
        }
    }

    if !d3d11_blend_state.is_null() {
        ID3D11BlendState_Release(d3d11_blend_state);
    }
}
unsafe extern "system" fn d3d10_device_OMGetDepthStencilState(
    iface: *mut ID3D10Device1,
    depth_stencil_state: *mut *mut ID3D10DepthStencilState,
    stencil_ref: *mut UINT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_iface: *mut ID3D11DepthStencilState = core::ptr::null_mut();

    d3d11_device_context_OMGetDepthStencilState(
        &raw mut (*device).immediate_context.ID3D11DeviceContext4_iface,
        &raw mut d3d11_iface,
        stencil_ref,
    );

    if !depth_stencil_state.is_null() {
        if !d3d11_iface.is_null() {
            *depth_stencil_state =
                &raw mut (*impl_from_ID3D11DepthStencilState(d3d11_iface)).ID3D10DepthStencilState_iface;
            ID3D10DepthStencilState_AddRef(*depth_stencil_state);
        } else {
            *depth_stencil_state = core::ptr::null_mut();
        }
    }

    if !d3d11_iface.is_null() {
        ID3D11DepthStencilState_Release(d3d11_iface);
    }
}

unsafe extern "system" fn d3d10_device_SOGetTargets(
    iface: *mut ID3D10Device1,
    buffer_count: UINT,
    buffers: *mut *mut ID3D10Buffer,
    offsets: *mut UINT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut i: UINT;

    wined3d_mutex_lock();
    i = 0;
    while i < buffer_count {
        let mut wined3d_buffer: *mut wined3d_buffer = core::ptr::null_mut();
        let mut buffer_impl: *mut d3d_buffer = core::ptr::null_mut();

        wined3d_buffer = wined3d_device_context_get_stream_output(
            (*device).immediate_context.wined3d_context,
            i,
            offsets.add(i as usize),
        );
        if wined3d_buffer.is_null() {
            *buffers.add(i as usize) = core::ptr::null_mut();
        } else {
            buffer_impl = wined3d_buffer_get_parent(wined3d_buffer) as *mut d3d_buffer;
            *buffers.add(i as usize) = core::ptr::addr_of_mut!((*buffer_impl).ID3D10Buffer_iface);
            ID3D10Buffer_AddRef(*buffers.add(i as usize));
        }
        i = i.wrapping_add(1);
    }

    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d10_device_RSGetState(iface: *mut ID3D10Device1, rasterizer_state: *mut *mut ID3D10RasterizerState) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut rasterizer_state_impl: *mut d3d_rasterizer_state = core::ptr::null_mut();
    let mut wined3d_state: *mut wined3d_rasterizer_state = core::ptr::null_mut();

    wined3d_mutex_lock();
    wined3d_state = wined3d_device_context_get_rasterizer_state((*device).immediate_context.wined3d_context);
    if !wined3d_state.is_null() {
        rasterizer_state_impl = wined3d_rasterizer_state_get_parent(wined3d_state) as *mut d3d_rasterizer_state;
        *rasterizer_state = &raw mut (*rasterizer_state_impl).ID3D10RasterizerState_iface;
        ID3D10RasterizerState_AddRef(*rasterizer_state);
    } else {
        *rasterizer_state = core::ptr::null_mut::<ID3D10RasterizerState>();
    }
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d10_device_RSGetViewports(
    iface: *mut ID3D10Device1,
    viewport_count: *mut UINT,
    viewports: *mut D3D10_VIEWPORT,
) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut wined3d_vp: [wined3d_viewport; (WINED3D_MAX_VIEWPORTS as _)] = core::mem::zeroed();
    let mut actual_count: core::ffi::c_uint = ARRAY_SIZE!(wined3d_vp) as core::ffi::c_uint;
    let mut i: core::ffi::c_uint;

    if viewport_count.is_null() {
        return;
    }

    wined3d_mutex_lock();
    wined3d_device_context_get_viewports(
        (*device).immediate_context.wined3d_context,
        &mut actual_count,
        if !viewports.is_null() {
            wined3d_vp.as_mut_ptr()
        } else {
            core::ptr::null_mut()
        },
    );
    wined3d_mutex_unlock();

    if viewports.is_null() {
        *viewport_count = actual_count as UINT;
        return;
    }

    if *viewport_count > actual_count {
        memset(
            viewports.add(actual_count as usize) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            ((*viewport_count - actual_count) as usize)
                * core::mem::size_of::<D3D10_VIEWPORT>(),
        );
    }

    *viewport_count = min!(actual_count, *viewport_count) as UINT;
    i = 0;
    while i < *viewport_count {
        (*viewports.add(i as usize)).TopLeftX = wined3d_vp[i as usize].x as INT;
        (*viewports.add(i as usize)).TopLeftY = wined3d_vp[i as usize].y as INT;
        (*viewports.add(i as usize)).Width = wined3d_vp[i as usize].width as UINT;
        (*viewports.add(i as usize)).Height = wined3d_vp[i as usize].height as UINT;
        (*viewports.add(i as usize)).MinDepth = wined3d_vp[i as usize].min_z as FLOAT;
        (*viewports.add(i as usize)).MaxDepth = wined3d_vp[i as usize].max_z as FLOAT;
        i = i.wrapping_add(1);
    }
}
unsafe extern "system" fn d3d10_device_RSGetScissorRects(iface: *mut ID3D10Device1, rect_count: *mut UINT, rects: *mut D3D10_RECT) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut actual_count: UINT = 0;

    if rect_count.is_null() {
        return;
    }

    actual_count = *rect_count;

    wined3d_mutex_lock();
    wined3d_device_context_get_scissor_rects(
        (*device).immediate_context.wined3d_context,
        core::ptr::addr_of_mut!(actual_count),
        rects as *mut RECT,
    );
    wined3d_mutex_unlock();

    if rects.is_null() {
        *rect_count = actual_count;
        return;
    }

    if *rect_count > actual_count {
        memset(
            rects.offset(actual_count as isize) as *mut core::ffi::c_void,
            0,
            ((*rect_count - actual_count) as usize) * core::mem::size_of::<D3D10_RECT>(),
        );
    }
}
unsafe extern "system" fn d3d10_device_GetDeviceRemovedReason(
    iface: *mut ID3D10Device1,
) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    S_OK
}
unsafe extern "system" fn d3d10_device_SetExceptionMode(
    iface: *mut ID3D10Device1,
    flags: UINT,
) -> HRESULT {
    FIXME!("iface %p, flags %#x stub!\n", iface, flags);
    S_OK
}
unsafe extern "system" fn d3d10_device_GetExceptionMode(iface: *mut ID3D10Device1) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}

unsafe extern "system" fn d3d10_device_GetPrivateData(iface: *mut ID3D10Device1, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    return d3d11_device_GetPrivateData(core::ptr::addr_of_mut!((*device).ID3D11Device5_iface), guid, data_size, data);
}

unsafe extern "system" fn d3d10_device_SetPrivateData(iface: *mut ID3D10Device1, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    return d3d11_device_SetPrivateData(core::ptr::addr_of_mut!((*device).ID3D11Device5_iface), guid, data_size, data);
}

unsafe extern "system" fn d3d10_device_SetPrivateDataInterface(
    iface: *mut ID3D10Device1,
    guid: REFGUID,
    data: *const IUnknown,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    return d3d11_device_SetPrivateDataInterface(core::ptr::addr_of_mut!((*device).ID3D11Device5_iface), guid, data);
}
unsafe extern "system" fn d3d10_device_ClearState(iface: *mut ID3D10Device1) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    d3d11_device_context_ClearState(core::ptr::addr_of_mut!((*device).immediate_context.ID3D11DeviceContext4_iface));
}

unsafe extern "system" fn d3d10_device_Flush(iface: *mut ID3D10Device1) {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    wined3d_device_context_flush((*device).immediate_context.wined3d_context);
}

unsafe extern "system" fn d3d10_device_CreateBuffer(iface: *mut ID3D10Device1, desc: *const D3D10_BUFFER_DESC, data: *const D3D10_SUBRESOURCE_DATA, buffer: *mut *mut ID3D10Buffer) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_desc: D3D11_BUFFER_DESC = core::mem::zeroed();
    let mut object: *mut d3d_buffer = core::ptr::null_mut();
    let mut hr: HRESULT;

    d3d11_desc.ByteWidth = (*desc).ByteWidth;
    d3d11_desc.Usage = d3d11_usage_from_d3d10_usage((*desc).Usage as D3D10_USAGE) as D3D11_USAGE;
    d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags((*desc).BindFlags);
    d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags((*desc).CPUAccessFlags);
    d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags((*desc).MiscFlags);
    d3d11_desc.StructureByteStride = 0;

    hr = d3d_buffer_create(device, &mut d3d11_desc, data as *const D3D11_SUBRESOURCE_DATA, &mut object);
    if hr < 0 {
        return hr;
    }

    *buffer = core::ptr::addr_of_mut!((*object).ID3D10Buffer_iface);

    S_OK
}

unsafe extern "system" fn d3d10_device_CreateTexture1D(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_TEXTURE1D_DESC,
    data: *const D3D10_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D10Texture1D,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_desc: D3D11_TEXTURE1D_DESC = core::mem::zeroed();
    let mut object: *mut d3d_texture1d = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    d3d11_desc.Width = (*desc).Width;
    d3d11_desc.MipLevels = (*desc).MipLevels;
    d3d11_desc.ArraySize = (*desc).ArraySize;
    d3d11_desc.Format = (*desc).Format;
    d3d11_desc.Usage = d3d11_usage_from_d3d10_usage((*desc).Usage as D3D10_USAGE) as D3D11_USAGE;
    d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags((*desc).BindFlags);
    d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags((*desc).CPUAccessFlags);
    d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags((*desc).MiscFlags);

    hr = d3d_texture1d_create(
        device,
        &mut d3d11_desc,
        data as *const D3D11_SUBRESOURCE_DATA,
        &mut object,
    );
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).ID3D10Texture1D_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateTexture2D(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_TEXTURE2D_DESC,
    data: *const D3D10_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D10Texture2D,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
    let mut object: *mut d3d_texture2d = core::ptr::null_mut();
    let mut hr: HRESULT;

    d3d11_desc.Width = (*desc).Width;
    d3d11_desc.Height = (*desc).Height;
    d3d11_desc.MipLevels = (*desc).MipLevels;
    d3d11_desc.ArraySize = (*desc).ArraySize;
    d3d11_desc.Format = (*desc).Format;
    d3d11_desc.SampleDesc = (*desc).SampleDesc;
    d3d11_desc.Usage = d3d11_usage_from_d3d10_usage((*desc).Usage as D3D10_USAGE) as D3D11_USAGE;
    d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags((*desc).BindFlags);
    d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags((*desc).CPUAccessFlags);
    d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags((*desc).MiscFlags);

    hr = d3d_texture2d_create(
        device,
        &mut d3d11_desc,
        core::ptr::null_mut(),
        data as *const D3D11_SUBRESOURCE_DATA,
        &mut object,
    );
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).ID3D10Texture2D_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateTexture3D(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_TEXTURE3D_DESC,
    data: *const D3D10_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D10Texture3D,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_desc: D3D11_TEXTURE3D_DESC = core::mem::zeroed();
    let mut object: *mut d3d_texture3d = core::ptr::null_mut();
    let mut hr: HRESULT;

    d3d11_desc.Width = (*desc).Width;
    d3d11_desc.Height = (*desc).Height;
    d3d11_desc.Depth = (*desc).Depth;
    d3d11_desc.MipLevels = (*desc).MipLevels;
    d3d11_desc.Format = (*desc).Format;
    d3d11_desc.Usage = d3d11_usage_from_d3d10_usage((*desc).Usage as D3D10_USAGE) as D3D11_USAGE;
    d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags((*desc).BindFlags);
    d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags((*desc).CPUAccessFlags);
    d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags((*desc).MiscFlags);

    hr = d3d_texture3d_create(
        device,
        core::ptr::addr_of_mut!(d3d11_desc),
        data as *const D3D11_SUBRESOURCE_DATA,
        core::ptr::addr_of_mut!(object),
    );
    if hr < 0 {
        return hr;
    }

    *texture = core::ptr::addr_of_mut!((*object).ID3D10Texture3D_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateShaderResourceView1(
    iface: *mut ID3D10Device1,
    resource: *mut ID3D10Resource,
    desc: *const D3D10_SHADER_RESOURCE_VIEW_DESC1,
    view: *mut *mut ID3D10ShaderResourceView1,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_shader_resource_view = core::ptr::null_mut();
    let mut d3d11_resource: *mut ID3D11Resource = core::ptr::null_mut();
    let mut hr: HRESULT;

    *view = core::ptr::null_mut();

    if resource.is_null() {
        return E_INVALIDARG;
    }

    hr = ID3D10Resource_QueryInterface(
        resource,
        core::ptr::addr_of!(IID_ID3D11Resource),
        &mut d3d11_resource as *mut *mut ID3D11Resource as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!(b"Resource does not implement ID3D11Resource.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    hr = d3d_shader_resource_view_create(
        device,
        d3d11_resource,
        desc as *const D3D11_SHADER_RESOURCE_VIEW_DESC,
        &mut object,
    );
    ID3D11Resource_Release(d3d11_resource);
    if hr < 0 {
        return hr;
    }

    *view = core::ptr::addr_of_mut!((*object).ID3D10ShaderResourceView1_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateShaderResourceView(
    iface: *mut ID3D10Device1,
    resource: *mut ID3D10Resource,
    desc: *const D3D10_SHADER_RESOURCE_VIEW_DESC,
    view: *mut *mut ID3D10ShaderResourceView,
) -> HRESULT {
    return d3d10_device_CreateShaderResourceView1(
        iface,
        resource,
        desc as *const D3D10_SHADER_RESOURCE_VIEW_DESC1,
        view as *mut *mut ID3D10ShaderResourceView1,
    );
}

unsafe extern "system" fn d3d10_device_CreateRenderTargetView(iface: *mut ID3D10Device1, resource: *mut ID3D10Resource, desc: *const D3D10_RENDER_TARGET_VIEW_DESC, view: *mut *mut ID3D10RenderTargetView) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_rendertarget_view = core::ptr::null_mut();
    let mut d3d11_resource: *mut ID3D11Resource = core::ptr::null_mut();
    let mut hr: HRESULT;

    *view = core::ptr::null_mut();

    if resource.is_null() {
        return E_INVALIDARG;
    }

    hr = ID3D10Resource_QueryInterface(resource, &raw const IID_ID3D11Resource, &raw mut d3d11_resource as *mut *mut core::ffi::c_void);
    if hr < 0 {
        ERR!(b"Resource does not implement ID3D11Resource.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    hr = d3d_rendertarget_view_create(device, d3d11_resource, desc as *const D3D11_RENDER_TARGET_VIEW_DESC, &raw mut object);
    ID3D11Resource_Release(d3d11_resource);
    if hr < 0 {
        return hr;
    }

    *view = &raw mut (*object).ID3D10RenderTargetView_iface;

    S_OK
}
unsafe extern "C" fn d3d11_dsv_dimension_from_d3d10(dim: D3D10_DSV_DIMENSION) -> D3D11_DSV_DIMENSION {
    return dim as D3D11_DSV_DIMENSION;
}

unsafe extern "system" fn d3d10_device_CreateDepthStencilView(
    iface: *mut ID3D10Device1,
    resource: *mut ID3D10Resource,
    desc: *const D3D10_DEPTH_STENCIL_VIEW_DESC,
    view: *mut *mut ID3D10DepthStencilView,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut d3d11_desc: D3D11_DEPTH_STENCIL_VIEW_DESC = core::mem::zeroed();
    let mut object: *mut d3d_depthstencil_view = core::ptr::null_mut::<d3d_depthstencil_view>();
    let mut d3d11_resource: *mut ID3D11Resource = core::ptr::null_mut::<ID3D11Resource>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);

    *view = core::ptr::null_mut::<ID3D10DepthStencilView>();

    if !desc.is_null() {
        d3d11_desc.Format = (*desc).Format;
        d3d11_desc.ViewDimension = d3d11_dsv_dimension_from_d3d10((*desc).ViewDimension);
        d3d11_desc.Flags = 0;
        memcpy(
            &raw mut d3d11_desc.__bindgen_anon_1.Texture1DArray as *mut ::core::ffi::c_void,
            &raw const (*desc).__bindgen_anon_1.Texture1DArray as *const ::core::ffi::c_void,
            core::mem::size_of::<D3D11_DEPTH_STENCIL_VIEW_DESC>()
                .wrapping_sub(core::mem::offset_of!(D3D11_DEPTH_STENCIL_VIEW_DESC, __bindgen_anon_1.Texture1DArray)),
        );
    }

    hr = ID3D10Resource_QueryInterface(
        resource,
        &raw const IID_ID3D11Resource,
        &raw mut d3d11_resource as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        WINE_ERR!("Resource does not implement ID3D11Resource.\n");
        return E_FAIL;
    }

    hr = d3d_depthstencil_view_create(
        device,
        d3d11_resource,
        if !desc.is_null() {
            &raw mut d3d11_desc
        } else {
            core::ptr::null_mut::<D3D11_DEPTH_STENCIL_VIEW_DESC>()
        },
        &raw mut object,
    );
    ID3D11Resource_Release(d3d11_resource);
    if hr < 0 {
        return hr;
    }

    *view = &raw mut (*object).ID3D10DepthStencilView_iface;

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateInputLayout(
    iface: *mut ID3D10Device1,
    element_descs: *const D3D10_INPUT_ELEMENT_DESC,
    element_count: UINT,
    shader_byte_code: *const core::ffi::c_void,
    shader_byte_code_length: SIZE_T,
    input_layout: *mut *mut ID3D10InputLayout,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_input_layout = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_input_layout_create(
        device,
        element_descs as *const D3D11_INPUT_ELEMENT_DESC,
        element_count,
        shader_byte_code,
        shader_byte_code_length,
        &raw mut object,
    );
    if hr < 0 {
        return hr;
    }

    *input_layout = core::ptr::addr_of_mut!((*object).ID3D10InputLayout_iface) as *mut ID3D10InputLayout;

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateVertexShader(iface: *mut ID3D10Device1, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, shader: *mut *mut ID3D10VertexShader) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_vertex_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d_vertex_shader_create(device, byte_code, byte_code_length, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D10VertexShader_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateGeometryShader(iface: *mut ID3D10Device1, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, shader: *mut *mut ID3D10GeometryShader) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_geometry_shader = core::ptr::null_mut();
    let hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d_geometry_shader_create(device, byte_code, byte_code_length,
            core::ptr::null(), 0, core::ptr::null(), 0, 0, &mut object);
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D10GeometryShader_iface);

    S_OK
}

unsafe extern "system" fn d3d10_device_CreateGeometryShaderWithStreamOutput(
    iface: *mut ID3D10Device1,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    output_stream_decls: *const D3D10_SO_DECLARATION_ENTRY,
    output_stream_decl_count: UINT,
    mut output_stream_stride: UINT,
    shader: *mut *mut ID3D10GeometryShader,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut so_entries: *mut D3D11_SO_DECLARATION_ENTRY = core::ptr::null_mut();
    let mut object: *mut d3d_geometry_shader = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut stride_count: UINT = 1;
    let hr: HRESULT;

    *shader = core::ptr::null_mut();

    if output_stream_decl_count == 0 && output_stream_stride != 0 {
        WARN!(b"Stride must be 0 when declaration entry count is 0.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    if output_stream_decl_count != 0 {
        so_entries = calloc(
            (output_stream_decl_count as usize) as _,
            (core::mem::size_of::<D3D11_SO_DECLARATION_ENTRY>()) as _,
        ) as *mut D3D11_SO_DECLARATION_ENTRY;
        if so_entries.is_null() {
            ERR!(b"Failed to allocate D3D11 SO declaration array memory.\n\0".as_ptr() as PCHAR);
            return E_OUTOFMEMORY;
        }
    }

    while i < output_stream_decl_count {
        let entry: *mut D3D11_SO_DECLARATION_ENTRY = so_entries.add(i as usize);
        let decl: *const D3D10_SO_DECLARATION_ENTRY = output_stream_decls.add(i as usize);
        (*entry).Stream = 0;
        (*entry).SemanticName = (*decl).SemanticName as LPCSTR;
        (*entry).SemanticIndex = (*decl).SemanticIndex;
        (*entry).StartComponent = (*decl).StartComponent;
        (*entry).ComponentCount = (*decl).ComponentCount;
        (*entry).OutputSlot = (*decl).OutputSlot;

        if (*decl).OutputSlot != 0 {
            stride_count = 0;
            if output_stream_stride != 0 {
                WARN!(b"Stride must be 0 when multiple output slots are used.\n\0".as_ptr() as PCHAR);
                free(so_entries as *mut core::ffi::c_void);
                return E_INVALIDARG;
            }
        }

        i = i.wrapping_add(1);
    }

    hr = d3d_geometry_shader_create(
        device,
        byte_code,
        byte_code_length,
        so_entries,
        output_stream_decl_count,
        &mut output_stream_stride,
        stride_count,
        0,
        &mut object,
    );
    free(so_entries as *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D10GeometryShader_iface);

    hr
}

unsafe extern "system" fn d3d10_device_CreatePixelShader(iface: *mut ID3D10Device1, byte_code: *const core::ffi::c_void, byte_code_length: SIZE_T, shader: *mut *mut ID3D10PixelShader) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_pixel_shader = core::ptr::null_mut();
    let hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d_pixel_shader_create(device, byte_code, byte_code_length, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *shader = core::ptr::addr_of_mut!((*object).ID3D10PixelShader_iface);

    S_OK
}

unsafe extern "system" fn d3d10_device_CreateBlendState1(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_BLEND_DESC1,
    blend_state: *mut *mut ID3D10BlendState1,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut ID3D11BlendState = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = d3d11_device_CreateBlendState(
        core::ptr::addr_of_mut!((*device).ID3D11Device5_iface),
        desc as *const D3D11_BLEND_DESC,
        &mut object,
    );
    if hr < 0 {
        return hr;
    }

    *blend_state = core::ptr::addr_of_mut!(
        (*impl_from_ID3D11BlendState1(object as *mut ID3D11BlendState1)).ID3D10BlendState1_iface
    );
    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateBlendState(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_BLEND_DESC,
    blend_state: *mut *mut ID3D10BlendState,
) -> HRESULT {
    let mut d3d10_1_desc: D3D10_BLEND_DESC1 = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;

    WINE_TRACE!("iface %p, desc %p, blend_state %p.\n", iface, desc, blend_state);

    if desc.is_null() {
        return E_INVALIDARG;
    }

    d3d10_1_desc.AlphaToCoverageEnable = (*desc).AlphaToCoverageEnable;
    d3d10_1_desc.IndependentBlendEnable = (FALSE as i32);
    i = 0;
    while i < (D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT - 1) as ::core::ffi::c_uint {
        if (*desc).BlendEnable[i as usize]
            != (*desc).BlendEnable[i.wrapping_add(1 as ::core::ffi::c_uint) as usize]
            || (*desc).RenderTargetWriteMask[i as usize]
                != (*desc).RenderTargetWriteMask
                    [i.wrapping_add(1 as ::core::ffi::c_uint) as usize]
        {
            d3d10_1_desc.IndependentBlendEnable = (TRUE as i32);
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as ::core::ffi::c_uint {
        d3d10_1_desc.RenderTarget[i as usize].BlendEnable = (*desc).BlendEnable[i as usize];
        d3d10_1_desc.RenderTarget[i as usize].SrcBlend = (*desc).SrcBlend;
        d3d10_1_desc.RenderTarget[i as usize].DestBlend = (*desc).DestBlend;
        d3d10_1_desc.RenderTarget[i as usize].BlendOp = (*desc).BlendOp;
        d3d10_1_desc.RenderTarget[i as usize].SrcBlendAlpha = (*desc).SrcBlendAlpha;
        d3d10_1_desc.RenderTarget[i as usize].DestBlendAlpha = (*desc).DestBlendAlpha;
        d3d10_1_desc.RenderTarget[i as usize].BlendOpAlpha = (*desc).BlendOpAlpha;
        d3d10_1_desc.RenderTarget[i as usize].RenderTargetWriteMask =
            (*desc).RenderTargetWriteMask[i as usize];
        i = i.wrapping_add(1);
    }

    return d3d10_device_CreateBlendState1(
        iface,
        &raw mut d3d10_1_desc,
        blend_state as *mut *mut ID3D10BlendState1,
    );
}

unsafe extern "system" fn d3d10_device_CreateDepthStencilState(iface: *mut ID3D10Device1, desc: *const D3D10_DEPTH_STENCIL_DESC, depth_stencil_state: *mut *mut ID3D10DepthStencilState) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_depthstencil_state = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_depthstencil_state_create(device, desc as *const D3D11_DEPTH_STENCIL_DESC, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *depth_stencil_state = core::ptr::addr_of_mut!((*object).ID3D10DepthStencilState_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateRasterizerState(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_RASTERIZER_DESC,
    rasterizer_state: *mut *mut ID3D10RasterizerState,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_rasterizer_state = core::ptr::null_mut();
    let mut desc2: D3D11_RASTERIZER_DESC2 = core::mem::zeroed();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    memcpy(
        core::ptr::addr_of_mut!(desc2) as *mut core::ffi::c_void,
        desc as *const core::ffi::c_void,
        core::mem::size_of::<D3D10_RASTERIZER_DESC>(),
    );
    desc2.ForcedSampleCount = 0;
    desc2.ConservativeRaster = D3D11_CONSERVATIVE_RASTERIZATION_MODE_OFF;

    hr = d3d_rasterizer_state_create(device, core::ptr::addr_of_mut!(desc2), core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *rasterizer_state = core::ptr::addr_of_mut!((*object).ID3D10RasterizerState_iface);

    S_OK
}

unsafe extern "system" fn d3d10_device_CreateSamplerState(iface: *mut ID3D10Device1, desc: *const D3D10_SAMPLER_DESC, sampler_state: *mut *mut ID3D10SamplerState) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_sampler_state = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_sampler_state_create(device, desc as *const D3D11_SAMPLER_DESC, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *sampler_state = core::ptr::addr_of_mut!((*object).ID3D10SamplerState_iface);

    return S_OK;
}

unsafe extern "system" fn d3d10_device_CreateQuery(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_QUERY_DESC,
    query: *mut *mut ID3D10Query,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_query = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_query_create(
        device,
        desc as *const D3D11_QUERY_DESC,
        (FALSE) as BOOL,
        &raw mut object,
    );
    if hr < 0 {
        return hr;
    }

    if !query.is_null() {
        *query = core::ptr::addr_of_mut!((*object).ID3D10Query_iface);
        return S_OK;
    }

    ID3D10Query_Release(core::ptr::addr_of_mut!((*object).ID3D10Query_iface));
    return S_FALSE;
}

unsafe extern "system" fn d3d10_device_CreatePredicate(iface: *mut ID3D10Device1, desc: *const D3D10_QUERY_DESC, predicate: *mut *mut ID3D10Predicate) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    let mut object: *mut d3d_query = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d_query_create(device, desc as *const D3D11_QUERY_DESC, (TRUE) as BOOL, &mut object);
    if hr < 0 {
        return hr;
    }

    if !predicate.is_null() {
        *predicate = core::ptr::addr_of_mut!((*object).ID3D10Query_iface) as *mut ID3D10Predicate;
        return S_OK;
    }

    ID3D10Query_Release(core::ptr::addr_of_mut!((*object).ID3D10Query_iface));
    return S_FALSE;
}
unsafe extern "system" fn d3d10_device_CreateCounter(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_COUNTER_DESC,
    counter: *mut *mut ID3D10Counter,
) -> HRESULT {
    FIXME!("iface %p, desc %p, counter %p stub!\n", iface, desc, counter);
    E_NOTIMPL
}

unsafe extern "system" fn d3d10_device_CheckFormatSupport(iface: *mut ID3D10Device1, format: DXGI_FORMAT, format_support: *mut UINT) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);
    return d3d11_device_CheckFormatSupport(core::ptr::addr_of_mut!((*device).ID3D11Device5_iface), format, format_support);
}
unsafe extern "system" fn d3d10_device_CheckMultisampleQualityLevels(
    iface: *mut ID3D10Device1,
    format: DXGI_FORMAT,
    sample_count: UINT,
    quality_level_count: *mut UINT,
) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    return d3d11_device_CheckMultisampleQualityLevels(
        core::ptr::addr_of_mut!((*device).ID3D11Device5_iface),
        format,
        sample_count,
        quality_level_count,
    );
}
unsafe extern "system" fn d3d10_device_CheckCounterInfo(
    iface: *mut ID3D10Device1,
    counter_info: *mut D3D10_COUNTER_INFO,
) {
    FIXME!("iface %p, counter_info %p stub!\n", iface, counter_info);
}
unsafe extern "system" fn d3d10_device_CheckCounter(
    iface: *mut ID3D10Device1,
    desc: *const D3D10_COUNTER_DESC,
    r#type: *mut D3D10_COUNTER_TYPE,
    active_counters: *mut UINT,
    name: *mut i8,
    name_length: *mut UINT,
    units: *mut i8,
    units_length: *mut UINT,
    description: *mut i8,
    description_length: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, desc %p, type %p, active_counters %p, name %p, name_length %p, units %p, units_length %p, description %p, description_length %p stub!\n", iface, desc, r#type, active_counters, name, name_length, units, units_length, description, description_length);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_device_GetCreationFlags(iface: *mut ID3D10Device1) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3d10_device_OpenSharedResource(
    iface: *mut ID3D10Device1,
    resource_handle: HANDLE,
    guid: REFIID,
    resource: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, resource_handle %p, guid %s, resource %p stub!\n", iface, resource_handle, debugstr_guid(guid), resource);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_device_SetTextFilterSize(
    iface: *mut ID3D10Device1,
    width: UINT,
    height: UINT,
) {
    FIXME!("iface %p, width %u, height %u stub!\n", iface, width, height);
}
unsafe extern "system" fn d3d10_device_GetTextFilterSize(
    iface: *mut ID3D10Device1,
    width: *mut UINT,
    height: *mut UINT,
) {
    FIXME!("iface %p, width %p, height %p stub!\n", iface, width, height);
}
unsafe extern "C" fn d3d10_feature_level1_from_d3d_feature_level(level: D3D_FEATURE_LEVEL) -> D3D10_FEATURE_LEVEL1 {
    level as D3D10_FEATURE_LEVEL1
}

unsafe extern "system" fn d3d10_device_GetFeatureLevel(iface: *mut ID3D10Device1) -> D3D10_FEATURE_LEVEL1 {
    let device: *mut d3d_device = impl_from_ID3D10Device(iface);

    return d3d10_feature_level1_from_d3d_feature_level((*(*device).state).feature_level);
}
unsafe extern "C" fn impl_from_ID3D10Multithread(iface: *mut ID3D10Multithread) -> *mut d3d_device {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_device, ID3D10Multithread_iface))
        as *mut d3d_device
}

unsafe extern "system" fn d3d10_multithread_QueryInterface(iface: *mut ID3D10Multithread, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D10Multithread(iface);

    IUnknown_QueryInterface((*device).outer_unk, iid, out)
}

unsafe extern "system" fn d3d10_multithread_AddRef(iface: *mut ID3D10Multithread) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D10Multithread(iface);

    return IUnknown_AddRef((*device).outer_unk);
}

unsafe extern "system" fn d3d10_multithread_Release(iface: *mut ID3D10Multithread) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D10Multithread(iface);

    IUnknown_Release((*device).outer_unk)
}
unsafe extern "system" fn d3d10_multithread_Enter(iface: *mut ID3D10Multithread) {
    wined3d_mutex_lock();
}
unsafe extern "system" fn d3d10_multithread_Leave(iface: *mut ID3D10Multithread) {
    let _ = iface;
    wined3d_mutex_unlock();
}
unsafe extern "system" fn d3d10_multithread_SetMultithreadProtected(
    iface: *mut ID3D10Multithread,
    enable: BOOL,
) -> BOOL {
    FIXME!("iface %p, enable %#x stub!\n", iface, enable);
    (TRUE as i32)
}
unsafe extern "system" fn d3d10_multithread_GetMultithreadProtected(
    iface: *mut ID3D10Multithread,
) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (TRUE as i32)
}
unsafe extern "C" fn impl_from_ID3D11VideoDevice1(iface: *mut ID3D11VideoDevice1) -> *mut d3d_device {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d_device, ID3D11VideoDevice1_iface)) as *mut d3d_device
}

unsafe extern "system" fn d3d11_video_device_QueryInterface(iface: *mut ID3D11VideoDevice1, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);
    return IUnknown_QueryInterface((*device).outer_unk, iid, out);
}

unsafe extern "system" fn d3d11_video_device_AddRef(iface: *mut ID3D11VideoDevice1) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);
    return IUnknown_AddRef((*device).outer_unk);
}

unsafe extern "system" fn d3d11_video_device_Release(iface: *mut ID3D11VideoDevice1) -> ULONG {
    let device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);
    IUnknown_Release((*device).outer_unk)
}

unsafe extern "system" fn d3d11_video_device_CreateVideoDecoder(iface: *mut ID3D11VideoDevice1, desc: *const D3D11_VIDEO_DECODER_DESC, config: *const D3D11_VIDEO_DECODER_CONFIG, decoder: *mut *mut ID3D11VideoDecoder) -> HRESULT {
    let mut device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);
    let mut object: *mut d3d_video_decoder = core::ptr::null_mut();
    let mut hr: HRESULT;

    FIXME!("iface %p, desc %p, config %p, decoder %p, stub!\n", iface, desc, config, decoder);

    hr = d3d_video_decoder_create(device, desc, config, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *decoder = core::ptr::addr_of_mut!((*object).ID3D11VideoDecoder_iface);
    return S_OK;
}
unsafe extern "system" fn d3d11_video_device_CreateVideoProcessor(
    iface: *mut ID3D11VideoDevice1,
    enumerator: *mut ID3D11VideoProcessorEnumerator,
    rate_conversion_index: UINT,
    processor: *mut *mut ID3D11VideoProcessor,
) -> HRESULT {
    FIXME!("iface %p, enumerator %p, rate_conversion_index %u, processor %p, stub!\n", iface, enumerator, rate_conversion_index, processor);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_CreateAuthenticatedChannel(
    iface: *mut ID3D11VideoDevice1,
    r#type: D3D11_AUTHENTICATED_CHANNEL_TYPE,
    channel: *mut *mut ID3D11AuthenticatedChannel,
) -> HRESULT {
    FIXME!("iface %p, type %#x, channel %p, stub!\n", iface, r#type, channel);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_CreateCryptoSession(
    iface: *mut ID3D11VideoDevice1,
    encryption_type: *const GUID,
    profile: *const GUID,
    key_exchange_type: *const GUID,
    session: *mut *mut ID3D11CryptoSession,
) -> HRESULT {
    FIXME!("iface %p, encryption_type %s, profile %s, key_exchange_type %s, session %p, stub!\n", iface, debugstr_guid(encryption_type), debugstr_guid(profile), debugstr_guid(key_exchange_type), session);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_video_device_CreateVideoDecoderOutputView(iface: *mut ID3D11VideoDevice1, resource: *mut ID3D11Resource, desc: *const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, view: *mut *mut ID3D11VideoDecoderOutputView) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);
    let mut object: *mut d3d_video_decoder_output_view = core::ptr::null_mut();
    let mut hr: HRESULT;

    *view = core::ptr::null_mut();

    if resource.is_null() {
        return E_INVALIDARG;
    }

    hr = d3d_video_decoder_output_view_create(device, resource, desc, core::ptr::addr_of_mut!(object));
    if hr < 0 {
        return hr;
    }

    *view = core::ptr::addr_of_mut!((*object).ID3D11VideoDecoderOutputView_iface) as *mut ID3D11VideoDecoderOutputView;

    return S_OK;
}
unsafe extern "system" fn d3d11_video_device_CreateVideoProcessorInputView(
    iface: *mut ID3D11VideoDevice1,
    resource: *mut ID3D11Resource,
    enumerator: *mut ID3D11VideoProcessorEnumerator,
    desc: *const D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC,
    view: *mut *mut ID3D11VideoProcessorInputView,
) -> HRESULT {
    FIXME!("iface %p, resource %p, enumerator %p, desc %p, view %p, stub!\n", iface, resource, enumerator, desc, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_CreateVideoProcessorOutputView(
    iface: *mut ID3D11VideoDevice1,
    resource: *mut ID3D11Resource,
    enumerator: *mut ID3D11VideoProcessorEnumerator,
    desc: *const D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    view: *mut *mut ID3D11VideoProcessorOutputView,
) -> HRESULT {
    FIXME!("iface %p, resource %p, enumerator %p, desc %p, view %p, stub!\n", iface, resource, enumerator, desc, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_CreateVideoProcessorEnumerator(
    iface: *mut ID3D11VideoDevice1,
    desc: *const D3D11_VIDEO_PROCESSOR_CONTENT_DESC,
    enumerator: *mut *mut ID3D11VideoProcessorEnumerator,
) -> HRESULT {
    FIXME!("iface %p, desc %p, enumerator %p, stub!\n", iface, desc, enumerator);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_GetVideoDecoderProfileCount(iface: *mut ID3D11VideoDevice1) -> UINT {
    TRACE!("iface %p.\n", iface);
    let device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);

    return wined3d_adapter_get_decode_profile_count(d3d_device_get_adapter(device)) as UINT;
}
unsafe extern "system" fn d3d11_video_device_GetVideoDecoderProfile(
    iface: *mut ID3D11VideoDevice1,
    index: UINT,
    profile: *mut GUID,
) -> HRESULT {
    TRACE!("iface %p, index %u, profile %p.\n", iface, index, profile);
    let device: *mut d3d_device = impl_from_ID3D11VideoDevice1(iface);

    wined3d_adapter_get_decode_profile(d3d_device_get_adapter(device), index, profile)
}
unsafe extern "system" fn d3d11_video_device_CheckVideoDecoderFormat(
    iface: *mut ID3D11VideoDevice1,
    profile: *const GUID,
    format: DXGI_FORMAT,
    supported: *mut BOOL,
) -> HRESULT {
    FIXME!("iface %p, profile %s, format %#x, supported %p, stub!\n", iface, debugstr_guid(profile), format, supported);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_GetVideoDecoderConfigCount(
    iface: *mut ID3D11VideoDevice1,
    desc: *const D3D11_VIDEO_DECODER_DESC,
    count: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, desc %p, count %p, stub!\n", iface, desc, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_GetVideoDecoderConfig(
    iface: *mut ID3D11VideoDevice1,
    desc: *const D3D11_VIDEO_DECODER_DESC,
    index: UINT,
    config: *mut D3D11_VIDEO_DECODER_CONFIG,
) -> HRESULT {
    FIXME!("iface %p, desc %p, index %u, config %p, stub!\n", iface, desc, index, config);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_GetContentProtectionCaps(
    iface: *mut ID3D11VideoDevice1,
    encryption_type: *const GUID,
    profile: *const GUID,
    caps: *mut D3D11_VIDEO_CONTENT_PROTECTION_CAPS,
) -> HRESULT {
    FIXME!("iface %p, encryption_type %s, profile %s, caps %p, stub!\n", iface, debugstr_guid(encryption_type), debugstr_guid(profile), caps);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_CheckCryptoKeyExchange(
    iface: *mut ID3D11VideoDevice1,
    encryption_type: *const GUID,
    profile: *const GUID,
    index: UINT,
    key_exchange_type: *mut GUID,
) -> HRESULT {
    FIXME!("iface %p, encryption_type %s, profile %s, index %u, key_exchange_type %p, stub!\n", iface, debugstr_guid(encryption_type), debugstr_guid(profile), index, key_exchange_type);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_SetPrivateData(
    iface: *mut ID3D11VideoDevice1,
    guid: REFGUID,
    size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    TRACE!("iface %p, guid %s, size %u, data %p.\n", iface, debugstr_guid(guid), size, data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_SetPrivateDataInterface(
    iface: *mut ID3D11VideoDevice1,
    guid: REFGUID,
    data: *const IUnknown,
) -> HRESULT {
    TRACE!("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_GetCryptoSessionPrivateDataSize(
    iface: *mut ID3D11VideoDevice1,
    encryption_type: *const GUID,
    profile: *const GUID,
    key_exchange_type: *const GUID,
    input_size: *mut UINT,
    output_size: *mut UINT,
) -> HRESULT {
    FIXME!("iface %p, encryption_type %s, profile %s, key_exchange_type %s, input_size %p, output_size %p, stub!\n", iface, debugstr_guid(encryption_type), debugstr_guid(profile), debugstr_guid(key_exchange_type), input_size, output_size);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_GetVideoDecoderCaps(
    iface: *mut ID3D11VideoDevice1,
    profile: *const GUID,
    width: UINT,
    height: UINT,
    framerate: *const DXGI_RATIONAL,
    bitrate: UINT,
    encryption_type: *const GUID,
    caps: *mut UINT,
) -> HRESULT {
    TRACE!("iface %p, profile %s, width %u, height %u, framerate %u/%u, bitrate %u, encryption_type %s, caps %p, stub!\n", iface, debugstr_guid(profile), width, height, (*framerate).Numerator, (*framerate).Denominator, bitrate, debugstr_guid(encryption_type), caps);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_CheckVideoDecoderDownsampling(
    iface: *mut ID3D11VideoDevice1,
    input_desc: *const D3D11_VIDEO_DECODER_DESC,
    input_colour_space: DXGI_COLOR_SPACE_TYPE,
    config: *const D3D11_VIDEO_DECODER_CONFIG,
    framerate: *const DXGI_RATIONAL,
    output_desc: *const D3D11_VIDEO_SAMPLE_DESC,
    supported: *mut BOOL,
    real_time_hint: *mut BOOL,
) -> HRESULT {
    TRACE!("iface %p, input_desc %p, input_colour_space %#x, config %p, framerate %u/%u, output_desc %p, supported %p, real_time_hint %p, stub!\n", iface, input_desc, input_colour_space, config, (*framerate).Numerator, (*framerate).Denominator, output_desc, supported, real_time_hint);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_video_device_RecommendVideoDecoderDownsampleParameters(
    iface: *mut ID3D11VideoDevice1,
    input_desc: *const D3D11_VIDEO_DECODER_DESC,
    input_colour_space: DXGI_COLOR_SPACE_TYPE,
    config: *const D3D11_VIDEO_DECODER_CONFIG,
    framerate: *const DXGI_RATIONAL,
    output_desc: *mut D3D11_VIDEO_SAMPLE_DESC,
) -> HRESULT {
    TRACE!("iface %p, input_desc %p, input_colour_space %#x, config %p, framerate %u/%u, output_desc %p, stub!\n", iface, input_desc, input_colour_space, config, (*framerate).Numerator, (*framerate).Denominator, output_desc);
    E_NOTIMPL
}
unsafe extern "C" fn device_from_dxgi_device_parent(iface: *mut IWineDXGIDeviceParent) -> *mut d3d_device {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3d_device, IWineDXGIDeviceParent_iface) as usize,
    ) as *mut d3d_device
}

unsafe extern "system" fn dxgi_device_parent_QueryInterface(iface: *mut IWineDXGIDeviceParent, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let device: *mut d3d_device = device_from_dxgi_device_parent(iface);
    return IUnknown_QueryInterface((*device).outer_unk, iid, out);
}

unsafe extern "system" fn dxgi_device_parent_AddRef(iface: *mut IWineDXGIDeviceParent) -> ULONG {
    let device: *mut d3d_device = device_from_dxgi_device_parent(iface);
    return IUnknown_AddRef((*device).outer_unk);
}

unsafe extern "system" fn dxgi_device_parent_Release(iface: *mut IWineDXGIDeviceParent) -> ULONG {
    let device: *mut d3d_device = device_from_dxgi_device_parent(iface);
    IUnknown_Release((*device).outer_unk)
}
unsafe extern "system" fn dxgi_device_parent_get_wined3d_device_parent(iface: *mut IWineDXGIDeviceParent) -> *mut wined3d_device_parent {
    let device: *mut d3d_device = device_from_dxgi_device_parent(iface);
    return core::ptr::addr_of_mut!((*device).device_parent);
}

unsafe extern "system" fn dxgi_device_parent_register_swapchain_texture(iface: *mut IWineDXGIDeviceParent, wined3d_texture: *mut wined3d_texture, mut texture_flags: ::core::ffi::c_uint, ret_surface: *mut *mut IDXGISurface) -> HRESULT {
    let device: *mut d3d_device = device_from_dxgi_device_parent(iface);
    let mut wined3d_desc: wined3d_resource_desc = core::mem::zeroed();
    let mut object: *mut d3d_texture2d = core::ptr::null_mut();
    let mut desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
    let mut hr: HRESULT;

    wined3d_resource_get_desc(wined3d_texture_get_resource(wined3d_texture), &raw mut wined3d_desc);

    desc.Width = wined3d_desc.width as UINT;
    desc.Height = wined3d_desc.height as UINT;
    desc.MipLevels = 1 as UINT;
    desc.ArraySize = 1 as UINT;
    desc.Format = dxgi_format_from_wined3dformat(wined3d_desc.format);
    desc.SampleDesc.Count = (if wined3d_desc.multisample_type as ::core::ffi::c_uint != 0 {
        wined3d_desc.multisample_type as ::core::ffi::c_uint
    } else {
        1 as ::core::ffi::c_uint
    }) as UINT;
    desc.SampleDesc.Quality = wined3d_desc.multisample_quality as UINT;
    desc.Usage = D3D11_USAGE_DEFAULT;
    desc.BindFlags = d3d11_bind_flags_from_wined3d(wined3d_desc.bind_flags);
    desc.CPUAccessFlags = 0 as UINT;
    desc.MiscFlags = 0 as UINT;

    if texture_flags & (WINED3D_TEXTURE_CREATE_GET_DC as ::core::ffi::c_uint) != 0 {
        desc.MiscFlags |= D3D11_RESOURCE_MISC_GDI_COMPATIBLE as UINT;
        texture_flags &= !(WINED3D_TEXTURE_CREATE_GET_DC as ::core::ffi::c_uint);
    }

    if texture_flags != 0 {
        FIXME!(b"Unhandled flags %#x.\n\0".as_ptr() as PCHAR, texture_flags);
    }

    hr = d3d_texture2d_create(device, &raw mut desc, wined3d_texture, core::ptr::null(), &raw mut object);
    if hr < (0 as HRESULT) {
        return hr;
    }

    hr = IUnknown_QueryInterface((*object).dxgi_resource, &raw const IID_IDXGISurface, ret_surface as *mut *mut ::core::ffi::c_void);
    ID3D11Texture2D_Release(&raw mut (*object).ID3D11Texture2D_iface);
    return hr;
}
unsafe extern "C" fn device_from_wined3d_device_parent(device_parent: *mut wined3d_device_parent) -> *mut d3d_device {
    (device_parent as *mut u8).sub(core::mem::offset_of!(d3d_device, device_parent)) as *mut d3d_device
}

unsafe extern "C" fn device_parent_wined3d_device_created(
    mut device_parent: *mut wined3d_device_parent,
    mut wined3d_device: *mut wined3d_device,
) {
    let mut device: *mut d3d_device = device_from_wined3d_device_parent(device_parent);
    let mut state: *mut d3d_device_context_state = core::ptr::null_mut();
    let mut wined3d_state: *mut wined3d_state = core::ptr::null_mut();
    let mut feature_level: D3D_FEATURE_LEVEL = 0 as D3D_FEATURE_LEVEL;

    wined3d_device_incref(wined3d_device);
    (*device).wined3d_device = wined3d_device;
    (*device).immediate_context.wined3d_context = wined3d_device_get_immediate_context(wined3d_device);

    wined3d_state = wined3d_device_get_state((*device).wined3d_device);
    feature_level = d3d_feature_level_from_wined3d(wined3d_state_get_feature_level(wined3d_state));

    state = calloc(1, (core::mem::size_of::<d3d_device_context_state>()) as _) as *mut d3d_device_context_state;
    if state.is_null() {
        ERR!(b"Failed to create the initial device context state.\n\0".as_ptr() as PCHAR);
        return;
    }

    d3d_device_context_state_init(
        state,
        device,
        feature_level,
        if (*device).d3d11_only != 0 {
            &raw const IID_ID3D11Device5
        } else {
            &raw const IID_ID3D10Device1
        },
    );

    (*device).state = state;
    if d3d_device_context_state_add_entry(state, device, wined3d_state) == 0 {
        ERR!(
            b"Failed to add entry for wined3d state %p, device %p.\n\0".as_ptr() as PCHAR,
            wined3d_state,
            device,
        );
    }

    d3d_device_context_state_private_addref(state);
    ID3DDeviceContextState_Release(&raw mut (*state).ID3DDeviceContextState_iface);
}

unsafe extern "C" fn device_parent_mode_changed(device_parent: *mut wined3d_device_parent) {
    TRACE!("device_parent %p.\n", device_parent);
}

unsafe extern "C" fn device_parent_activate(
    device_parent: *mut wined3d_device_parent,
    activate: BOOL,
) {
    TRACE!("device_parent %p, activate %#x.\n", device_parent, activate);
}

unsafe extern "C" fn device_parent_texture_sub_resource_created(
    device_parent: *mut wined3d_device_parent,
    type_0: wined3d_resource_type,
    wined3d_texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    parent: *mut *mut ::core::ffi::c_void,
    parent_ops: *mut *const wined3d_parent_ops,
) -> HRESULT {
    WINE_TRACE!("device_parent %p, type %#x, wined3d_texture %p, sub_resource_idx %u, parent %p, parent_ops %p.\n", device_parent, type_0 as ::core::ffi::c_uint, wined3d_texture, sub_resource_idx, parent, parent_ops);
    *parent = core::ptr::null_mut();
    *parent_ops = &d3d_null_wined3d_parent_ops;
    return S_OK;
}
unsafe extern "C" fn d3d_sampler_state_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let ka: *const D3D11_SAMPLER_DESC = key as *const D3D11_SAMPLER_DESC;
    let kb: *const D3D11_SAMPLER_DESC = &raw const (*WINE_RB_ENTRY_VALUE!(entry, d3d_sampler_state, entry)).desc;

    memcmp(
        ka as *const core::ffi::c_void,
        kb as *const core::ffi::c_void,
        core::mem::size_of::<D3D11_SAMPLER_DESC>(),
    ) as core::ffi::c_int
}
unsafe extern "C" fn d3d_blend_state_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let ka: *const D3D11_BLEND_DESC1 = key as *const D3D11_BLEND_DESC1;
    let kb: *const D3D11_BLEND_DESC1 = &raw const (*WINE_RB_ENTRY_VALUE!(entry, d3d_blend_state, entry)).desc;

    return memcmp(
        ka as *const core::ffi::c_void,
        kb as *const core::ffi::c_void,
        core::mem::size_of::<D3D11_BLEND_DESC1>(),
    );
}
unsafe extern "C" fn d3d_depthstencil_state_compare(key: *const core::ffi::c_void, entry: *const wine_rb_entry) -> core::ffi::c_int {
    let ka: *const D3D11_DEPTH_STENCIL_DESC = key as *const D3D11_DEPTH_STENCIL_DESC;
    let kb: *const D3D11_DEPTH_STENCIL_DESC = core::ptr::addr_of!(
        (*((entry as *mut core::ffi::c_char).offset(-(104isize)) as *const d3d_depthstencil_state)).desc
    );
    return memcmp(
        ka as *const core::ffi::c_void,
        kb as *const core::ffi::c_void,
        core::mem::size_of::<D3D11_DEPTH_STENCIL_DESC>(),
    );
}
unsafe extern "C" fn d3d_rasterizer_state_compare(
    key: *const core::ffi::c_void,
    entry: *const rb_entry,
) -> core::ffi::c_int {
    let ka: *const D3D11_RASTERIZER_DESC2 = key as *const D3D11_RASTERIZER_DESC2;
    let kb: *const D3D11_RASTERIZER_DESC2 = &raw const (*((entry as *const u8)
        .sub(core::mem::offset_of!(d3d_rasterizer_state, entry))
        as *const d3d_rasterizer_state))
        .desc;
    return memcmp(
        ka as *const core::ffi::c_void,
        kb as *const core::ffi::c_void,
        core::mem::size_of::<D3D11_RASTERIZER_DESC2>() as usize,
    );
}
#[no_mangle]
pub unsafe extern "C" fn d3d_device_init(device: *mut d3d_device, outer_unknown: *mut core::ffi::c_void) {
    (*device).IUnknown_inner.lpVtbl = &raw const d3d_device_inner_unknown_vtbl as *const IUnknownVtbl;
    (*device).ID3D11Device5_iface.lpVtbl = &raw const d3d11_device_vtbl as *const ID3D11Device5Vtbl;
    (*device).ID3D10Device1_iface.lpVtbl = &raw const d3d10_device1_vtbl as *const ID3D10Device1Vtbl;
    (*device).ID3D10Multithread_iface.lpVtbl = &raw const d3d10_multithread_vtbl as *const ID3D10MultithreadVtbl;
    (*device).ID3D11VideoDevice1_iface.lpVtbl = &raw const d3d11_video_device1_vtbl as *const ID3D11VideoDevice1Vtbl;
    (*device).IWineDXGIDeviceParent_iface.lpVtbl = &raw const d3d_dxgi_device_parent_vtbl as *const IWineDXGIDeviceParentVtbl;
    (*device).device_parent.ops = &raw const d3d_wined3d_device_parent_ops as *const wined3d_device_parent_ops;
    (*device).refcount = 1 as LONG;
    (*device).outer_unk = outer_unknown as *mut IUnknown;
    (*device).d3d11_only = FALSE as BOOL;
    (*device).state = core::ptr::null_mut::<d3d_device_context_state>();

    d3d11_device_context_init(&raw mut (*device).immediate_context, device, D3D11_DEVICE_CONTEXT_IMMEDIATE);
    ID3D11DeviceContext4_Release(&raw mut (*device).immediate_context.ID3D11DeviceContext4_iface);

    wine_rb_init(
        &raw mut (*device).blend_states,
        Some(d3d_blend_state_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
    );
    wine_rb_init(
        &raw mut (*device).depthstencil_states,
        Some(d3d_depthstencil_state_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
    );
    wine_rb_init(
        &raw mut (*device).rasterizer_states,
        Some(d3d_rasterizer_state_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
    );
    wine_rb_init(
        &raw mut (*device).sampler_states,
        Some(d3d_sampler_state_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int),
    );
}

// COM vtable tables — generated from device.c by vtbl_gen.py
/// device.c:223 `static const ID3DDeviceContextStateVtbl d3d_device_context_state_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d_device_context_state_vtbl: ID3DDeviceContextStateVtbl = ID3DDeviceContextStateVtbl {
    QueryInterface: Some(d3d_device_context_state_QueryInterface),
    AddRef: Some(d3d_device_context_state_AddRef),
    Release: Some(d3d_device_context_state_Release),
    GetDevice: Some(d3d_device_context_state_GetDevice),
    GetPrivateData: Some(d3d_device_context_state_GetPrivateData),
    SetPrivateData: Some(d3d_device_context_state_SetPrivateData),
    SetPrivateDataInterface: Some(d3d_device_context_state_SetPrivateDataInterface),
};

/// device.c:434 `static const ID3D11CommandListVtbl d3d11_command_list_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_command_list_vtbl: ID3D11CommandListVtbl = ID3D11CommandListVtbl {
    QueryInterface: Some(d3d11_command_list_QueryInterface),
    AddRef: Some(d3d11_command_list_AddRef),
    Release: Some(d3d11_command_list_Release),
    GetDevice: Some(d3d11_command_list_GetDevice),
    GetPrivateData: Some(d3d11_command_list_GetPrivateData),
    SetPrivateData: Some(d3d11_command_list_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_command_list_SetPrivateDataInterface),
    GetContextFlags: Some(d3d11_command_list_GetContextFlags),
};

static mut d3d11_device_context_vtbl: ID3D11DeviceContext4Vtbl = unsafe {
    ID3D11DeviceContext4Vtbl {
        QueryInterface: Some(
            d3d11_device_context_QueryInterface
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        AddRef: Some(
            d3d11_device_context_AddRef as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> ULONG,
        ),
        Release: Some(
            d3d11_device_context_Release
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> ULONG,
        ),
        GetDevice: Some(
            d3d11_device_context_GetDevice
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut *mut ID3D11Device) -> (),
        ),
        GetPrivateData: Some(
            d3d11_device_context_GetPrivateData
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *const GUID,
                    *mut UINT,
                    *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        SetPrivateData: Some(
            d3d11_device_context_SetPrivateData
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *const GUID,
                    UINT,
                    *const ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        SetPrivateDataInterface: Some(
            d3d11_device_context_SetPrivateDataInterface
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *const GUID,
                    *const IUnknown,
                ) -> HRESULT,
        ),
        VSSetConstantBuffers: Some(
            d3d11_device_context_VSSetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                ) -> (),
        ),
        PSSetShaderResources: Some(
            d3d11_device_context_PSSetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        PSSetShader: Some(
            d3d11_device_context_PSSetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11PixelShader,
                    *const *mut ID3D11ClassInstance,
                    UINT,
                ) -> (),
        ),
        PSSetSamplers: Some(
            d3d11_device_context_PSSetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11SamplerState,
                ) -> (),
        ),
        VSSetShader: Some(
            d3d11_device_context_VSSetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11VertexShader,
                    *const *mut ID3D11ClassInstance,
                    UINT,
                ) -> (),
        ),
        DrawIndexed: Some(
            d3d11_device_context_DrawIndexed
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, UINT, UINT, INT) -> (),
        ),
        Draw: Some(
            d3d11_device_context_Draw
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, UINT, UINT) -> (),
        ),
        Map: Some(
            d3d11_device_context_Map
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    D3D11_MAP,
                    UINT,
                    *mut D3D11_MAPPED_SUBRESOURCE,
                ) -> HRESULT,
        ),
        Unmap: Some(
            d3d11_device_context_Unmap
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Resource, UINT) -> (),
        ),
        PSSetConstantBuffers: Some(
            d3d11_device_context_PSSetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                ) -> (),
        ),
        IASetInputLayout: Some(
            d3d11_device_context_IASetInputLayout
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11InputLayout) -> (),
        ),
        IASetVertexBuffers: Some(
            d3d11_device_context_IASetVertexBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        IASetIndexBuffer: Some(
            d3d11_device_context_IASetIndexBuffer
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Buffer,
                    DXGI_FORMAT,
                    UINT,
                ) -> (),
        ),
        DrawIndexedInstanced: Some(
            d3d11_device_context_DrawIndexedInstanced
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    UINT,
                    INT,
                    UINT,
                ) -> (),
        ),
        DrawInstanced: Some(
            d3d11_device_context_DrawInstanced
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, UINT, UINT, UINT, UINT) -> (),
        ),
        GSSetConstantBuffers: Some(
            d3d11_device_context_GSSetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                ) -> (),
        ),
        GSSetShader: Some(
            d3d11_device_context_GSSetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11GeometryShader,
                    *const *mut ID3D11ClassInstance,
                    UINT,
                ) -> (),
        ),
        IASetPrimitiveTopology: Some(
            d3d11_device_context_IASetPrimitiveTopology
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, D3D11_PRIMITIVE_TOPOLOGY) -> (),
        ),
        VSSetShaderResources: Some(
            d3d11_device_context_VSSetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        VSSetSamplers: Some(
            d3d11_device_context_VSSetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11SamplerState,
                ) -> (),
        ),
        Begin: Some(
            d3d11_device_context_Begin
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Asynchronous) -> (),
        ),
        End: Some(
            d3d11_device_context_End
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Asynchronous) -> (),
        ),
        GetData: Some(
            d3d11_device_context_GetData
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Asynchronous,
                    *mut ::core::ffi::c_void,
                    UINT,
                    UINT,
                ) -> HRESULT,
        ),
        SetPredication: Some(
            d3d11_device_context_SetPredication
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Predicate,
                    BOOL,
                ) -> (),
        ),
        GSSetShaderResources: Some(
            d3d11_device_context_GSSetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        GSSetSamplers: Some(
            d3d11_device_context_GSSetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11SamplerState,
                ) -> (),
        ),
        OMSetRenderTargets: Some(
            d3d11_device_context_OMSetRenderTargets
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *const *mut ID3D11RenderTargetView,
                    *mut ID3D11DepthStencilView,
                ) -> (),
        ),
        OMSetRenderTargetsAndUnorderedAccessViews: Some(
            d3d11_device_context_OMSetRenderTargetsAndUnorderedAccessViews
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *const *mut ID3D11RenderTargetView,
                    *mut ID3D11DepthStencilView,
                    UINT,
                    UINT,
                    *const *mut ID3D11UnorderedAccessView,
                    *const UINT,
                ) -> (),
        ),
        OMSetBlendState: Some(
            d3d11_device_context_OMSetBlendState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11BlendState,
                    *const ::core::ffi::c_float,
                    UINT,
                ) -> (),
        ),
        OMSetDepthStencilState: Some(
            d3d11_device_context_OMSetDepthStencilState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11DepthStencilState,
                    UINT,
                ) -> (),
        ),
        SOSetTargets: Some(
            d3d11_device_context_SOSetTargets
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                ) -> (),
        ),
        DrawAuto: Some(
            d3d11_device_context_DrawAuto as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> (),
        ),
        DrawIndexedInstancedIndirect: Some(
            d3d11_device_context_DrawIndexedInstancedIndirect
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Buffer, UINT) -> (),
        ),
        DrawInstancedIndirect: Some(
            d3d11_device_context_DrawInstancedIndirect
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Buffer, UINT) -> (),
        ),
        Dispatch: Some(
            d3d11_device_context_Dispatch
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, UINT, UINT, UINT) -> (),
        ),
        DispatchIndirect: Some(
            d3d11_device_context_DispatchIndirect
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Buffer, UINT) -> (),
        ),
        RSSetState: Some(
            d3d11_device_context_RSSetState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11RasterizerState,
                ) -> (),
        ),
        RSSetViewports: Some(
            d3d11_device_context_RSSetViewports
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *const D3D11_VIEWPORT,
                ) -> (),
        ),
        RSSetScissorRects: Some(
            d3d11_device_context_RSSetScissorRects
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, UINT, *const D3D11_RECT) -> (),
        ),
        CopySubresourceRegion: Some(
            d3d11_device_context_CopySubresourceRegion
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    UINT,
                    UINT,
                    UINT,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_BOX,
                ) -> (),
        ),
        CopyResource: Some(
            d3d11_device_context_CopyResource
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    *mut ID3D11Resource,
                ) -> (),
        ),
        UpdateSubresource: Some(
            d3d11_device_context_UpdateSubresource
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_BOX,
                    *const ::core::ffi::c_void,
                    UINT,
                    UINT,
                ) -> (),
        ),
        CopyStructureCount: Some(
            d3d11_device_context_CopyStructureCount
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Buffer,
                    UINT,
                    *mut ID3D11UnorderedAccessView,
                ) -> (),
        ),
        ClearRenderTargetView: Some(
            d3d11_device_context_ClearRenderTargetView
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11RenderTargetView,
                    *const ::core::ffi::c_float,
                ) -> (),
        ),
        ClearUnorderedAccessViewUint: Some(
            d3d11_device_context_ClearUnorderedAccessViewUint
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11UnorderedAccessView,
                    *const UINT,
                ) -> (),
        ),
        ClearUnorderedAccessViewFloat: Some(
            d3d11_device_context_ClearUnorderedAccessViewFloat
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11UnorderedAccessView,
                    *const ::core::ffi::c_float,
                ) -> (),
        ),
        ClearDepthStencilView: Some(
            d3d11_device_context_ClearDepthStencilView
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11DepthStencilView,
                    UINT,
                    FLOAT,
                    UINT8,
                ) -> (),
        ),
        GenerateMips: Some(
            d3d11_device_context_GenerateMips
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        SetResourceMinLOD: Some(
            d3d11_device_context_SetResourceMinLOD
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    FLOAT,
                ) -> (),
        ),
        GetResourceMinLOD: Some(
            d3d11_device_context_GetResourceMinLOD
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Resource) -> FLOAT,
        ),
        ResolveSubresource: Some(
            d3d11_device_context_ResolveSubresource
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    *mut ID3D11Resource,
                    UINT,
                    DXGI_FORMAT,
                ) -> (),
        ),
        ExecuteCommandList: Some(
            d3d11_device_context_ExecuteCommandList
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11CommandList,
                    BOOL,
                ) -> (),
        ),
        HSSetShaderResources: Some(
            d3d11_device_context_HSSetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        HSSetShader: Some(
            d3d11_device_context_HSSetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11HullShader,
                    *const *mut ID3D11ClassInstance,
                    UINT,
                ) -> (),
        ),
        HSSetSamplers: Some(
            d3d11_device_context_HSSetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11SamplerState,
                ) -> (),
        ),
        HSSetConstantBuffers: Some(
            d3d11_device_context_HSSetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                ) -> (),
        ),
        DSSetShaderResources: Some(
            d3d11_device_context_DSSetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        DSSetShader: Some(
            d3d11_device_context_DSSetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11DomainShader,
                    *const *mut ID3D11ClassInstance,
                    UINT,
                ) -> (),
        ),
        DSSetSamplers: Some(
            d3d11_device_context_DSSetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11SamplerState,
                ) -> (),
        ),
        DSSetConstantBuffers: Some(
            d3d11_device_context_DSSetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                ) -> (),
        ),
        CSSetShaderResources: Some(
            d3d11_device_context_CSSetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        CSSetUnorderedAccessViews: Some(
            d3d11_device_context_CSSetUnorderedAccessViews
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11UnorderedAccessView,
                    *const UINT,
                ) -> (),
        ),
        CSSetShader: Some(
            d3d11_device_context_CSSetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11ComputeShader,
                    *const *mut ID3D11ClassInstance,
                    UINT,
                ) -> (),
        ),
        CSSetSamplers: Some(
            d3d11_device_context_CSSetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11SamplerState,
                ) -> (),
        ),
        CSSetConstantBuffers: Some(
            d3d11_device_context_CSSetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                ) -> (),
        ),
        VSGetConstantBuffers: Some(
            d3d11_device_context_VSGetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        PSGetShaderResources: Some(
            d3d11_device_context_PSGetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        PSGetShader: Some(
            d3d11_device_context_PSGetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11PixelShader,
                    *mut *mut ID3D11ClassInstance,
                    *mut UINT,
                ) -> (),
        ),
        PSGetSamplers: Some(
            d3d11_device_context_PSGetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11SamplerState,
                ) -> (),
        ),
        VSGetShader: Some(
            d3d11_device_context_VSGetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11VertexShader,
                    *mut *mut ID3D11ClassInstance,
                    *mut UINT,
                ) -> (),
        ),
        PSGetConstantBuffers: Some(
            d3d11_device_context_PSGetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        IAGetInputLayout: Some(
            d3d11_device_context_IAGetInputLayout
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11InputLayout,
                ) -> (),
        ),
        IAGetVertexBuffers: Some(
            d3d11_device_context_IAGetVertexBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        IAGetIndexBuffer: Some(
            d3d11_device_context_IAGetIndexBuffer
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11Buffer,
                    *mut DXGI_FORMAT,
                    *mut UINT,
                ) -> (),
        ),
        GSGetConstantBuffers: Some(
            d3d11_device_context_GSGetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        GSGetShader: Some(
            d3d11_device_context_GSGetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11GeometryShader,
                    *mut *mut ID3D11ClassInstance,
                    *mut UINT,
                ) -> (),
        ),
        IAGetPrimitiveTopology: Some(
            d3d11_device_context_IAGetPrimitiveTopology
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut D3D11_PRIMITIVE_TOPOLOGY,
                ) -> (),
        ),
        VSGetShaderResources: Some(
            d3d11_device_context_VSGetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        VSGetSamplers: Some(
            d3d11_device_context_VSGetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11SamplerState,
                ) -> (),
        ),
        GetPredication: Some(
            d3d11_device_context_GetPredication
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11Predicate,
                    *mut BOOL,
                ) -> (),
        ),
        GSGetShaderResources: Some(
            d3d11_device_context_GSGetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        GSGetSamplers: Some(
            d3d11_device_context_GSGetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11SamplerState,
                ) -> (),
        ),
        OMGetRenderTargets: Some(
            d3d11_device_context_OMGetRenderTargets
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *mut *mut ID3D11RenderTargetView,
                    *mut *mut ID3D11DepthStencilView,
                ) -> (),
        ),
        OMGetRenderTargetsAndUnorderedAccessViews: Some(
            d3d11_device_context_OMGetRenderTargetsAndUnorderedAccessViews
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *mut *mut ID3D11RenderTargetView,
                    *mut *mut ID3D11DepthStencilView,
                    UINT,
                    UINT,
                    *mut *mut ID3D11UnorderedAccessView,
                ) -> (),
        ),
        OMGetBlendState: Some(
            d3d11_device_context_OMGetBlendState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11BlendState,
                    *mut FLOAT,
                    *mut UINT,
                ) -> (),
        ),
        OMGetDepthStencilState: Some(
            d3d11_device_context_OMGetDepthStencilState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11DepthStencilState,
                    *mut UINT,
                ) -> (),
        ),
        SOGetTargets: Some(
            d3d11_device_context_SOGetTargets
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        RSGetState: Some(
            d3d11_device_context_RSGetState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11RasterizerState,
                ) -> (),
        ),
        RSGetViewports: Some(
            d3d11_device_context_RSGetViewports
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut UINT,
                    *mut D3D11_VIEWPORT,
                ) -> (),
        ),
        RSGetScissorRects: Some(
            d3d11_device_context_RSGetScissorRects
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut UINT,
                    *mut D3D11_RECT,
                ) -> (),
        ),
        HSGetShaderResources: Some(
            d3d11_device_context_HSGetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        HSGetShader: Some(
            d3d11_device_context_HSGetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11HullShader,
                    *mut *mut ID3D11ClassInstance,
                    *mut UINT,
                ) -> (),
        ),
        HSGetSamplers: Some(
            d3d11_device_context_HSGetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11SamplerState,
                ) -> (),
        ),
        HSGetConstantBuffers: Some(
            d3d11_device_context_HSGetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        DSGetShaderResources: Some(
            d3d11_device_context_DSGetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        DSGetShader: Some(
            d3d11_device_context_DSGetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11DomainShader,
                    *mut *mut ID3D11ClassInstance,
                    *mut UINT,
                ) -> (),
        ),
        DSGetSamplers: Some(
            d3d11_device_context_DSGetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11SamplerState,
                ) -> (),
        ),
        DSGetConstantBuffers: Some(
            d3d11_device_context_DSGetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        CSGetShaderResources: Some(
            d3d11_device_context_CSGetShaderResources
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> (),
        ),
        CSGetUnorderedAccessViews: Some(
            d3d11_device_context_CSGetUnorderedAccessViews
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11UnorderedAccessView,
                ) -> (),
        ),
        CSGetShader: Some(
            d3d11_device_context_CSGetShader
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut *mut ID3D11ComputeShader,
                    *mut *mut ID3D11ClassInstance,
                    *mut UINT,
                ) -> (),
        ),
        CSGetSamplers: Some(
            d3d11_device_context_CSGetSamplers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11SamplerState,
                ) -> (),
        ),
        CSGetConstantBuffers: Some(
            d3d11_device_context_CSGetConstantBuffers
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                ) -> (),
        ),
        ClearState: Some(
            d3d11_device_context_ClearState
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> (),
        ),
        Flush: Some(
            d3d11_device_context_Flush as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> (),
        ),
        GetType: Some(
            d3d11_device_context_GetType
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> D3D11_DEVICE_CONTEXT_TYPE,
        ),
        GetContextFlags: Some(
            d3d11_device_context_GetContextFlags
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> UINT,
        ),
        FinishCommandList: Some(
            d3d11_device_context_FinishCommandList
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    BOOL,
                    *mut *mut ID3D11CommandList,
                ) -> HRESULT,
        ),
        CopySubresourceRegion1: Some(
            d3d11_device_context_CopySubresourceRegion1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    UINT,
                    UINT,
                    UINT,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_BOX,
                    UINT,
                ) -> (),
        ),
        UpdateSubresource1: Some(
            d3d11_device_context_UpdateSubresource1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_BOX,
                    *const ::core::ffi::c_void,
                    UINT,
                    UINT,
                    UINT,
                ) -> (),
        ),
        DiscardResource: Some(
            d3d11_device_context_DiscardResource
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11Resource) -> (),
        ),
        DiscardView: Some(
            d3d11_device_context_DiscardView
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut ID3D11View) -> (),
        ),
        VSSetConstantBuffers1: Some(
            d3d11_device_context_VSSetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        HSSetConstantBuffers1: Some(
            d3d11_device_context_HSSetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        DSSetConstantBuffers1: Some(
            d3d11_device_context_DSSetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        GSSetConstantBuffers1: Some(
            d3d11_device_context_GSSetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        PSSetConstantBuffers1: Some(
            d3d11_device_context_PSSetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        CSSetConstantBuffers1: Some(
            d3d11_device_context_CSSetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *const *mut ID3D11Buffer,
                    *const UINT,
                    *const UINT,
                ) -> (),
        ),
        VSGetConstantBuffers1: Some(
            d3d11_device_context_VSGetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        HSGetConstantBuffers1: Some(
            d3d11_device_context_HSGetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        DSGetConstantBuffers1: Some(
            d3d11_device_context_DSGetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        GSGetConstantBuffers1: Some(
            d3d11_device_context_GSGetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        PSGetConstantBuffers1: Some(
            d3d11_device_context_PSGetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        CSGetConstantBuffers1: Some(
            d3d11_device_context_CSGetConstantBuffers1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    UINT,
                    UINT,
                    *mut *mut ID3D11Buffer,
                    *mut UINT,
                    *mut UINT,
                ) -> (),
        ),
        SwapDeviceContextState: Some(
            d3d11_device_context_SwapDeviceContextState
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3DDeviceContextState,
                    *mut *mut ID3DDeviceContextState,
                ) -> (),
        ),
        ClearView: Some(
            d3d11_device_context_ClearView
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11View,
                    *const FLOAT,
                    *const D3D11_RECT,
                    UINT,
                ) -> (),
        ),
        DiscardView1: Some(
            d3d11_device_context_DiscardView1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11View,
                    *const D3D11_RECT,
                    UINT,
                ) -> (),
        ),
        UpdateTileMappings: Some(
            d3d11_device_context_UpdateTileMappings
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_TILED_RESOURCE_COORDINATE,
                    *const D3D11_TILE_REGION_SIZE,
                    *mut ID3D11Buffer,
                    UINT,
                    *const UINT,
                    *const UINT,
                    *const UINT,
                    UINT,
                ) -> HRESULT,
        ),
        CopyTileMappings: Some(
            d3d11_device_context_CopyTileMappings
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    *const D3D11_TILED_RESOURCE_COORDINATE,
                    *mut ID3D11Resource,
                    *const D3D11_TILED_RESOURCE_COORDINATE,
                    *const D3D11_TILE_REGION_SIZE,
                    UINT,
                ) -> HRESULT,
        ),
        CopyTiles: Some(
            d3d11_device_context_CopyTiles
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    *const D3D11_TILED_RESOURCE_COORDINATE,
                    *const D3D11_TILE_REGION_SIZE,
                    *mut ID3D11Buffer,
                    UINT64,
                    UINT,
                ) -> (),
        ),
        UpdateTiles: Some(
            d3d11_device_context_UpdateTiles
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Resource,
                    *const D3D11_TILED_RESOURCE_COORDINATE,
                    *const D3D11_TILE_REGION_SIZE,
                    *const ::core::ffi::c_void,
                    UINT,
                ) -> (),
        ),
        ResizeTilePool: Some(
            d3d11_device_context_ResizeTilePool
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Buffer,
                    UINT64,
                ) -> HRESULT,
        ),
        TiledResourceBarrier: Some(
            d3d11_device_context_TiledResourceBarrier
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11DeviceChild,
                    *mut ID3D11DeviceChild,
                ) -> (),
        ),
        IsAnnotationEnabled: Some(
            d3d11_device_context_IsAnnotationEnabled
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> BOOL,
        ),
        SetMarkerInt: Some(
            d3d11_device_context_SetMarkerInt
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *const WCHAR,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        BeginEventInt: Some(
            d3d11_device_context_BeginEventInt
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *const WCHAR,
                    ::core::ffi::c_int,
                ) -> (),
        ),
        EndEvent: Some(
            d3d11_device_context_EndEvent as unsafe extern "system" fn(*mut ID3D11DeviceContext4) -> (),
        ),
        Flush1: Some(
            d3d11_device_context_Flush1
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    D3D11_CONTEXT_TYPE,
                    HANDLE,
                ) -> (),
        ),
        SetHardwareProtectionState: Some(
            d3d11_device_context_SetHardwareProtectionState
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, BOOL) -> (),
        ),
        GetHardwareProtectionState: Some(
            d3d11_device_context_GetHardwareProtectionState
                as unsafe extern "system" fn(*mut ID3D11DeviceContext4, *mut BOOL) -> (),
        ),
        Signal: Some(
            d3d11_device_context_Signal
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Fence,
                    UINT64,
                ) -> HRESULT,
        ),
        Wait: Some(
            d3d11_device_context_Wait
                as unsafe extern "system" fn(
                    *mut ID3D11DeviceContext4,
                    *mut ID3D11Fence,
                    UINT64,
                ) -> HRESULT,
        ),
    }
};

/// device.c:3584 `static const ID3D11VideoContextVtbl d3d11_video_context_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_video_context_vtbl: ID3D11VideoContextVtbl = ID3D11VideoContextVtbl {
    QueryInterface: Some(d3d11_video_context_QueryInterface),
    AddRef: Some(d3d11_video_context_AddRef),
    Release: Some(d3d11_video_context_Release),
    GetDevice: Some(d3d11_video_context_GetDevice),
    GetPrivateData: Some(d3d11_video_context_GetPrivateData),
    SetPrivateData: Some(d3d11_video_context_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_video_context_SetPrivateDataInterface),
    GetDecoderBuffer: Some(d3d11_video_context_GetDecoderBuffer),
    ReleaseDecoderBuffer: Some(d3d11_video_context_ReleaseDecoderBuffer),
    DecoderBeginFrame: Some(d3d11_video_context_DecoderBeginFrame),
    DecoderEndFrame: Some(d3d11_video_context_DecoderEndFrame),
    SubmitDecoderBuffers: Some(d3d11_video_context_SubmitDecoderBuffers),
    DecoderExtension: Some(d3d11_video_context_DecoderExtension),
    VideoProcessorSetOutputTargetRect: Some(d3d11_video_context_VideoProcessorSetOutputTargetRect),
    VideoProcessorSetOutputBackgroundColor: Some(d3d11_video_context_VideoProcessorSetOutputBackgroundColor),
    VideoProcessorSetOutputColorSpace: Some(d3d11_video_context_VideoProcessorSetOutputColorSpace),
    VideoProcessorSetOutputAlphaFillMode: Some(d3d11_video_context_VideoProcessorSetOutputAlphaFillMode),
    VideoProcessorSetOutputConstriction: Some(d3d11_video_context_VideoProcessorSetOutputConstriction),
    VideoProcessorSetOutputStereoMode: Some(d3d11_video_context_VideoProcessorSetOutputStereoMode),
    VideoProcessorSetOutputExtension: Some(d3d11_video_context_VideoProcessorSetOutputExtension),
    VideoProcessorGetOutputTargetRect: Some(d3d11_video_context_VideoProcessorGetOutputTargetRect),
    VideoProcessorGetOutputBackgroundColor: Some(d3d11_video_context_VideoProcessorGetOutputBackgroundColor),
    VideoProcessorGetOutputColorSpace: Some(d3d11_video_context_VideoProcessorGetOutputColorSpace),
    VideoProcessorGetOutputAlphaFillMode: Some(d3d11_video_context_VideoProcessorGetOutputAlphaFillMode),
    VideoProcessorGetOutputConstriction: Some(d3d11_video_context_VideoProcessorGetOutputConstriction),
    VideoProcessorGetOutputStereoMode: Some(d3d11_video_context_VideoProcessorGetOutputStereoMode),
    VideoProcessorGetOutputExtension: Some(d3d11_video_context_VideoProcessorGetOutputExtension),
    VideoProcessorSetStreamFrameFormat: Some(d3d11_video_context_VideoProcessorSetStreamFrameFormat),
    VideoProcessorSetStreamColorSpace: Some(d3d11_video_context_VideoProcessorSetStreamColorSpace),
    VideoProcessorSetStreamOutputRate: Some(d3d11_video_context_VideoProcessorSetStreamOutputRate),
    VideoProcessorSetStreamSourceRect: Some(d3d11_video_context_VideoProcessorSetStreamSourceRect),
    VideoProcessorSetStreamDestRect: Some(d3d11_video_context_VideoProcessorSetStreamDestRect),
    VideoProcessorSetStreamAlpha: Some(d3d11_video_context_VideoProcessorSetStreamAlpha),
    VideoProcessorSetStreamPalette: Some(d3d11_video_context_VideoProcessorSetStreamPalette),
    VideoProcessorSetStreamPixelAspectRatio: Some(d3d11_video_context_VideoProcessorSetStreamPixelAspectRatio),
    VideoProcessorSetStreamLumaKey: Some(d3d11_video_context_VideoProcessorSetStreamLumaKey),
    VideoProcessorSetStreamStereoFormat: Some(d3d11_video_context_VideoProcessorSetStreamStereoFormat),
    VideoProcessorSetStreamAutoProcessingMode: Some(d3d11_video_context_VideoProcessorSetStreamAutoProcessingMode),
    VideoProcessorSetStreamFilter: Some(d3d11_video_context_VideoProcessorSetStreamFilter),
    VideoProcessorSetStreamExtension: Some(d3d11_video_context_VideoProcessorSetStreamExtension),
    VideoProcessorGetStreamFrameFormat: Some(d3d11_video_context_VideoProcessorGetStreamFrameFormat),
    VideoProcessorGetStreamColorSpace: Some(d3d11_video_context_VideoProcessorGetStreamColorSpace),
    VideoProcessorGetStreamOutputRate: Some(d3d11_video_context_VideoProcessorGetStreamOutputRate),
    VideoProcessorGetStreamSourceRect: Some(d3d11_video_context_VideoProcessorGetStreamSourceRect),
    VideoProcessorGetStreamDestRect: Some(d3d11_video_context_VideoProcessorGetStreamDestRect),
    VideoProcessorGetStreamAlpha: Some(d3d11_video_context_VideoProcessorGetStreamAlpha),
    VideoProcessorGetStreamPalette: Some(d3d11_video_context_VideoProcessorGetStreamPalette),
    VideoProcessorGetStreamPixelAspectRatio: Some(d3d11_video_context_VideoProcessorGetStreamPixelAspectRatio),
    VideoProcessorGetStreamLumaKey: Some(d3d11_video_context_VideoProcessorGetStreamLumaKey),
    VideoProcessorGetStreamStereoFormat: Some(d3d11_video_context_VideoProcessorGetStreamStereoFormat),
    VideoProcessorGetStreamAutoProcessingMode: Some(d3d11_video_context_VideoProcessorGetStreamAutoProcessingMode),
    VideoProcessorGetStreamFilter: Some(d3d11_video_context_VideoProcessorGetStreamFilter),
    VideoProcessorGetStreamExtension: Some(d3d11_video_context_VideoProcessorGetStreamExtension),
    VideoProcessorBlt: Some(d3d11_video_context_VideoProcessorBlt),
    NegotiateCryptoSessionKeyExchange: Some(d3d11_video_context_NegotiateCryptoSessionKeyExchange),
    EncryptionBlt: Some(d3d11_video_context_EncryptionBlt),
    DecryptionBlt: Some(d3d11_video_context_DecryptionBlt),
    StartSessionKeyRefresh: Some(d3d11_video_context_StartSessionKeyRefresh),
    FinishSessionKeyRefresh: Some(d3d11_video_context_FinishSessionKeyRefresh),
    GetEncryptionBltKey: Some(d3d11_video_context_GetEncryptionBltKey),
    NegotiateAuthenticatedChannelKeyExchange: Some(d3d11_video_context_NegotiateAuthenticatedChannelKeyExchange),
    QueryAuthenticatedChannel: Some(d3d11_video_context_QueryAuthenticatedChannel),
    ConfigureAuthenticatedChannel: Some(d3d11_video_context_ConfigureAuthenticatedChannel),
    VideoProcessorSetStreamRotation: Some(d3d11_video_context_VideoProcessorSetStreamRotation),
    VideoProcessorGetStreamRotation: Some(d3d11_video_context_VideoProcessorGetStreamRotation),
};

/// device.c:3717 `static const ID3D11MultithreadVtbl d3d11_multithread_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_multithread_vtbl: ID3D11MultithreadVtbl = ID3D11MultithreadVtbl {
    QueryInterface: Some(d3d11_multithread_QueryInterface),
    AddRef: Some(d3d11_multithread_AddRef),
    Release: Some(d3d11_multithread_Release),
    Enter: Some(d3d11_multithread_Enter),
    Leave: Some(d3d11_multithread_Leave),
    SetMultithreadProtected: Some(d3d11_multithread_SetMultithreadProtected),
    GetMultithreadProtected: Some(d3d11_multithread_GetMultithreadProtected),
};

/// device.c:3791 `static const ID3DUserDefinedAnnotationVtbl d3d11_user_defined_annotation_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_user_defined_annotation_vtbl: ID3DUserDefinedAnnotationVtbl = ID3DUserDefinedAnnotationVtbl {
    QueryInterface: Some(d3d11_user_defined_annotation_QueryInterface),
    AddRef: Some(d3d11_user_defined_annotation_AddRef),
    Release: Some(d3d11_user_defined_annotation_Release),
    BeginEvent: Some(d3d11_user_defined_annotation_BeginEvent),
    EndEvent: Some(d3d11_user_defined_annotation_EndEvent),
    SetMarker: Some(d3d11_user_defined_annotation_SetMarker),
    GetStatus: Some(d3d11_user_defined_annotation_GetStatus),
};

static mut d3d11_device_vtbl: ID3D11Device5Vtbl = unsafe {
    ID3D11Device5Vtbl {
        QueryInterface: Some(
            d3d11_device_QueryInterface
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        AddRef: Some(d3d11_device_AddRef as unsafe extern "system" fn(*mut ID3D11Device5) -> ULONG),
        Release: Some(d3d11_device_Release as unsafe extern "system" fn(*mut ID3D11Device5) -> ULONG),
        CreateBuffer: Some(
            d3d11_device_CreateBuffer
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_BUFFER_DESC,
                    *const D3D11_SUBRESOURCE_DATA,
                    *mut *mut ID3D11Buffer,
                ) -> HRESULT,
        ),
        CreateTexture1D: Some(
            d3d11_device_CreateTexture1D
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_TEXTURE1D_DESC,
                    *const D3D11_SUBRESOURCE_DATA,
                    *mut *mut ID3D11Texture1D,
                ) -> HRESULT,
        ),
        CreateTexture2D: Some(
            d3d11_device_CreateTexture2D
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_TEXTURE2D_DESC,
                    *const D3D11_SUBRESOURCE_DATA,
                    *mut *mut ID3D11Texture2D,
                ) -> HRESULT,
        ),
        CreateTexture3D: Some(
            d3d11_device_CreateTexture3D
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_TEXTURE3D_DESC,
                    *const D3D11_SUBRESOURCE_DATA,
                    *mut *mut ID3D11Texture3D,
                ) -> HRESULT,
        ),
        CreateShaderResourceView: Some(
            d3d11_device_CreateShaderResourceView
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_SHADER_RESOURCE_VIEW_DESC,
                    *mut *mut ID3D11ShaderResourceView,
                ) -> HRESULT,
        ),
        CreateUnorderedAccessView: Some(
            d3d11_device_CreateUnorderedAccessView
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_UNORDERED_ACCESS_VIEW_DESC,
                    *mut *mut ID3D11UnorderedAccessView,
                ) -> HRESULT,
        ),
        CreateRenderTargetView: Some(
            d3d11_device_CreateRenderTargetView
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_RENDER_TARGET_VIEW_DESC,
                    *mut *mut ID3D11RenderTargetView,
                ) -> HRESULT,
        ),
        CreateDepthStencilView: Some(
            d3d11_device_CreateDepthStencilView
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_DEPTH_STENCIL_VIEW_DESC,
                    *mut *mut ID3D11DepthStencilView,
                ) -> HRESULT,
        ),
        CreateInputLayout: Some(
            d3d11_device_CreateInputLayout
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_INPUT_ELEMENT_DESC,
                    UINT,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut *mut ID3D11InputLayout,
                ) -> HRESULT,
        ),
        CreateVertexShader: Some(
            d3d11_device_CreateVertexShader
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11VertexShader,
                ) -> HRESULT,
        ),
        CreateGeometryShader: Some(
            d3d11_device_CreateGeometryShader
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11GeometryShader,
                ) -> HRESULT,
        ),
        CreateGeometryShaderWithStreamOutput: Some(
            d3d11_device_CreateGeometryShaderWithStreamOutput
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *const D3D11_SO_DECLARATION_ENTRY,
                    UINT,
                    *const UINT,
                    UINT,
                    UINT,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11GeometryShader,
                ) -> HRESULT,
        ),
        CreatePixelShader: Some(
            d3d11_device_CreatePixelShader
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11PixelShader,
                ) -> HRESULT,
        ),
        CreateHullShader: Some(
            d3d11_device_CreateHullShader
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11HullShader,
                ) -> HRESULT,
        ),
        CreateDomainShader: Some(
            d3d11_device_CreateDomainShader
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11DomainShader,
                ) -> HRESULT,
        ),
        CreateComputeShader: Some(
            d3d11_device_CreateComputeShader
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const ::core::ffi::c_void,
                    SIZE_T,
                    *mut ID3D11ClassLinkage,
                    *mut *mut ID3D11ComputeShader,
                ) -> HRESULT,
        ),
        CreateClassLinkage: Some(
            d3d11_device_CreateClassLinkage
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut *mut ID3D11ClassLinkage,
                ) -> HRESULT,
        ),
        CreateBlendState: Some(
            d3d11_device_CreateBlendState
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_BLEND_DESC,
                    *mut *mut ID3D11BlendState,
                ) -> HRESULT,
        ),
        CreateDepthStencilState: Some(
            d3d11_device_CreateDepthStencilState
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_DEPTH_STENCIL_DESC,
                    *mut *mut ID3D11DepthStencilState,
                ) -> HRESULT,
        ),
        CreateRasterizerState: Some(
            d3d11_device_CreateRasterizerState
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_RASTERIZER_DESC,
                    *mut *mut ID3D11RasterizerState,
                ) -> HRESULT,
        ),
        CreateSamplerState: Some(
            d3d11_device_CreateSamplerState
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_SAMPLER_DESC,
                    *mut *mut ID3D11SamplerState,
                ) -> HRESULT,
        ),
        CreateQuery: Some(
            d3d11_device_CreateQuery
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_QUERY_DESC,
                    *mut *mut ID3D11Query,
                ) -> HRESULT,
        ),
        CreatePredicate: Some(
            d3d11_device_CreatePredicate
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_QUERY_DESC,
                    *mut *mut ID3D11Predicate,
                ) -> HRESULT,
        ),
        CreateCounter: Some(
            d3d11_device_CreateCounter
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_COUNTER_DESC,
                    *mut *mut ID3D11Counter,
                ) -> HRESULT,
        ),
        CreateDeferredContext: Some(
            d3d11_device_CreateDeferredContext
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    UINT,
                    *mut *mut ID3D11DeviceContext,
                ) -> HRESULT,
        ),
        OpenSharedResource: Some(
            d3d11_device_OpenSharedResource
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    HANDLE,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        CheckFormatSupport: Some(
            d3d11_device_CheckFormatSupport
                as unsafe extern "system" fn(*mut ID3D11Device5, DXGI_FORMAT, *mut UINT) -> HRESULT,
        ),
        CheckMultisampleQualityLevels: Some(
            d3d11_device_CheckMultisampleQualityLevels
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    DXGI_FORMAT,
                    UINT,
                    *mut UINT,
                ) -> HRESULT,
        ),
        CheckCounterInfo: Some(
            d3d11_device_CheckCounterInfo
                as unsafe extern "system" fn(*mut ID3D11Device5, *mut D3D11_COUNTER_INFO) -> (),
        ),
        CheckCounter: Some(
            d3d11_device_CheckCounter
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_COUNTER_DESC,
                    *mut D3D11_COUNTER_TYPE,
                    *mut UINT,
                    *mut ::core::ffi::c_char,
                    *mut UINT,
                    *mut ::core::ffi::c_char,
                    *mut UINT,
                    *mut ::core::ffi::c_char,
                    *mut UINT,
                ) -> HRESULT,
        ),
        CheckFeatureSupport: Some(
            d3d11_device_CheckFeatureSupport
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    D3D11_FEATURE,
                    *mut ::core::ffi::c_void,
                    UINT,
                ) -> HRESULT,
        ),
        GetPrivateData: Some(
            d3d11_device_GetPrivateData
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const GUID,
                    *mut UINT,
                    *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        SetPrivateData: Some(
            d3d11_device_SetPrivateData
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const GUID,
                    UINT,
                    *const ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        SetPrivateDataInterface: Some(
            d3d11_device_SetPrivateDataInterface
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const GUID,
                    *const IUnknown,
                ) -> HRESULT,
        ),
        GetFeatureLevel: Some(
            d3d11_device_GetFeatureLevel
                as unsafe extern "system" fn(*mut ID3D11Device5) -> D3D_FEATURE_LEVEL,
        ),
        GetCreationFlags: Some(
            d3d11_device_GetCreationFlags as unsafe extern "system" fn(*mut ID3D11Device5) -> UINT,
        ),
        GetDeviceRemovedReason: Some(
            d3d11_device_GetDeviceRemovedReason
                as unsafe extern "system" fn(*mut ID3D11Device5) -> HRESULT,
        ),
        GetImmediateContext: Some(
            d3d11_device_GetImmediateContext
                as unsafe extern "system" fn(*mut ID3D11Device5, *mut *mut ID3D11DeviceContext) -> (),
        ),
        SetExceptionMode: Some(
            d3d11_device_SetExceptionMode
                as unsafe extern "system" fn(*mut ID3D11Device5, UINT) -> HRESULT,
        ),
        GetExceptionMode: Some(
            d3d11_device_GetExceptionMode as unsafe extern "system" fn(*mut ID3D11Device5) -> UINT,
        ),
        GetImmediateContext1: Some(
            d3d11_device_GetImmediateContext1
                as unsafe extern "system" fn(*mut ID3D11Device5, *mut *mut ID3D11DeviceContext1) -> (),
        ),
        CreateDeferredContext1: Some(
            d3d11_device_CreateDeferredContext1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    UINT,
                    *mut *mut ID3D11DeviceContext1,
                ) -> HRESULT,
        ),
        CreateBlendState1: Some(
            d3d11_device_CreateBlendState1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_BLEND_DESC1,
                    *mut *mut ID3D11BlendState1,
                ) -> HRESULT,
        ),
        CreateRasterizerState1: Some(
            d3d11_device_CreateRasterizerState1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_RASTERIZER_DESC1,
                    *mut *mut ID3D11RasterizerState1,
                ) -> HRESULT,
        ),
        CreateDeviceContextState: Some(
            d3d11_device_CreateDeviceContextState
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    UINT,
                    *const D3D_FEATURE_LEVEL,
                    UINT,
                    UINT,
                    *const IID,
                    *mut D3D_FEATURE_LEVEL,
                    *mut *mut ID3DDeviceContextState,
                ) -> HRESULT,
        ),
        OpenSharedResource1: Some(
            d3d11_device_OpenSharedResource1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    HANDLE,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        OpenSharedResourceByName: Some(
            d3d11_device_OpenSharedResourceByName
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const WCHAR,
                    DWORD,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetImmediateContext2: Some(
            d3d11_device_GetImmediateContext2
                as unsafe extern "system" fn(*mut ID3D11Device5, *mut *mut ID3D11DeviceContext2) -> (),
        ),
        CreateDeferredContext2: Some(
            d3d11_device_CreateDeferredContext2
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    UINT,
                    *mut *mut ID3D11DeviceContext2,
                ) -> HRESULT,
        ),
        GetResourceTiling: Some(
            d3d11_device_GetResourceTiling
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *mut UINT,
                    *mut D3D11_PACKED_MIP_DESC,
                    *mut D3D11_TILE_SHAPE,
                    *mut UINT,
                    UINT,
                    *mut D3D11_SUBRESOURCE_TILING,
                ) -> (),
        ),
        CheckMultisampleQualityLevels1: Some(
            d3d11_device_CheckMultisampleQualityLevels1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    DXGI_FORMAT,
                    UINT,
                    UINT,
                    *mut UINT,
                ) -> HRESULT,
        ),
        CreateTexture2D1: Some(
            d3d11_device_CreateTexture2D1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_TEXTURE2D_DESC1,
                    *const D3D11_SUBRESOURCE_DATA,
                    *mut *mut ID3D11Texture2D1,
                ) -> HRESULT,
        ),
        CreateTexture3D1: Some(
            d3d11_device_CreateTexture3D1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_TEXTURE3D_DESC1,
                    *const D3D11_SUBRESOURCE_DATA,
                    *mut *mut ID3D11Texture3D1,
                ) -> HRESULT,
        ),
        CreateRasterizerState2: Some(
            d3d11_device_CreateRasterizerState2
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_RASTERIZER_DESC2,
                    *mut *mut ID3D11RasterizerState2,
                ) -> HRESULT,
        ),
        CreateShaderResourceView1: Some(
            d3d11_device_CreateShaderResourceView1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_SHADER_RESOURCE_VIEW_DESC1,
                    *mut *mut ID3D11ShaderResourceView1,
                ) -> HRESULT,
        ),
        CreateUnorderedAccessView1: Some(
            d3d11_device_CreateUnorderedAccessView1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_UNORDERED_ACCESS_VIEW_DESC1,
                    *mut *mut ID3D11UnorderedAccessView1,
                ) -> HRESULT,
        ),
        CreateRenderTargetView1: Some(
            d3d11_device_CreateRenderTargetView1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    *const D3D11_RENDER_TARGET_VIEW_DESC1,
                    *mut *mut ID3D11RenderTargetView1,
                ) -> HRESULT,
        ),
        CreateQuery1: Some(
            d3d11_device_CreateQuery1
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *const D3D11_QUERY_DESC1,
                    *mut *mut ID3D11Query1,
                ) -> HRESULT,
        ),
        GetImmediateContext3: Some(
            d3d11_device_GetImmediateContext3
                as unsafe extern "system" fn(*mut ID3D11Device5, *mut *mut ID3D11DeviceContext3) -> (),
        ),
        CreateDeferredContext3: Some(
            d3d11_device_CreateDeferredContext3
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    UINT,
                    *mut *mut ID3D11DeviceContext3,
                ) -> HRESULT,
        ),
        WriteToSubresource: Some(
            d3d11_device_WriteToSubresource
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_BOX,
                    *const ::core::ffi::c_void,
                    UINT,
                    UINT,
                ) -> (),
        ),
        ReadFromSubresource: Some(
            d3d11_device_ReadFromSubresource
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    *mut ::core::ffi::c_void,
                    UINT,
                    UINT,
                    *mut ID3D11Resource,
                    UINT,
                    *const D3D11_BOX,
                ) -> (),
        ),
        RegisterDeviceRemovedEvent: Some(
            d3d11_device_RegisterDeviceRemovedEvent
                as unsafe extern "system" fn(*mut ID3D11Device5, HANDLE, *mut DWORD) -> HRESULT,
        ),
        UnregisterDeviceRemoved: Some(
            d3d11_device_UnregisterDeviceRemoved
                as unsafe extern "system" fn(*mut ID3D11Device5, DWORD) -> (),
        ),
        OpenSharedFence: Some(
            d3d11_device_OpenSharedFence
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    HANDLE,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        CreateFence: Some(
            d3d11_device_CreateFence
                as unsafe extern "system" fn(
                    *mut ID3D11Device5,
                    UINT64,
                    D3D11_FENCE_FLAG,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
    }
};

/// device.c:7138 `static const ID3D10Device1Vtbl d3d10_device1_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_device1_vtbl: ID3D10Device1Vtbl = ID3D10Device1Vtbl {
    QueryInterface: Some(d3d10_device_QueryInterface),
    AddRef: Some(d3d10_device_AddRef),
    Release: Some(d3d10_device_Release),
    VSSetConstantBuffers: Some(d3d10_device_VSSetConstantBuffers),
    PSSetShaderResources: Some(d3d10_device_PSSetShaderResources),
    PSSetShader: Some(d3d10_device_PSSetShader),
    PSSetSamplers: Some(d3d10_device_PSSetSamplers),
    VSSetShader: Some(d3d10_device_VSSetShader),
    DrawIndexed: Some(d3d10_device_DrawIndexed),
    Draw: Some(d3d10_device_Draw),
    PSSetConstantBuffers: Some(d3d10_device_PSSetConstantBuffers),
    IASetInputLayout: Some(d3d10_device_IASetInputLayout),
    IASetVertexBuffers: Some(d3d10_device_IASetVertexBuffers),
    IASetIndexBuffer: Some(d3d10_device_IASetIndexBuffer),
    DrawIndexedInstanced: Some(d3d10_device_DrawIndexedInstanced),
    DrawInstanced: Some(d3d10_device_DrawInstanced),
    GSSetConstantBuffers: Some(d3d10_device_GSSetConstantBuffers),
    GSSetShader: Some(d3d10_device_GSSetShader),
    IASetPrimitiveTopology: Some(d3d10_device_IASetPrimitiveTopology),
    VSSetShaderResources: Some(d3d10_device_VSSetShaderResources),
    VSSetSamplers: Some(d3d10_device_VSSetSamplers),
    SetPredication: Some(d3d10_device_SetPredication),
    GSSetShaderResources: Some(d3d10_device_GSSetShaderResources),
    GSSetSamplers: Some(d3d10_device_GSSetSamplers),
    OMSetRenderTargets: Some(d3d10_device_OMSetRenderTargets),
    OMSetBlendState: Some(d3d10_device_OMSetBlendState),
    OMSetDepthStencilState: Some(d3d10_device_OMSetDepthStencilState),
    SOSetTargets: Some(d3d10_device_SOSetTargets),
    DrawAuto: Some(d3d10_device_DrawAuto),
    RSSetState: Some(d3d10_device_RSSetState),
    RSSetViewports: Some(d3d10_device_RSSetViewports),
    RSSetScissorRects: Some(d3d10_device_RSSetScissorRects),
    CopySubresourceRegion: Some(d3d10_device_CopySubresourceRegion),
    CopyResource: Some(d3d10_device_CopyResource),
    UpdateSubresource: Some(d3d10_device_UpdateSubresource),
    ClearRenderTargetView: Some(d3d10_device_ClearRenderTargetView),
    ClearDepthStencilView: Some(d3d10_device_ClearDepthStencilView),
    GenerateMips: Some(d3d10_device_GenerateMips),
    ResolveSubresource: Some(d3d10_device_ResolveSubresource),
    VSGetConstantBuffers: Some(d3d10_device_VSGetConstantBuffers),
    PSGetShaderResources: Some(d3d10_device_PSGetShaderResources),
    PSGetShader: Some(d3d10_device_PSGetShader),
    PSGetSamplers: Some(d3d10_device_PSGetSamplers),
    VSGetShader: Some(d3d10_device_VSGetShader),
    PSGetConstantBuffers: Some(d3d10_device_PSGetConstantBuffers),
    IAGetInputLayout: Some(d3d10_device_IAGetInputLayout),
    IAGetVertexBuffers: Some(d3d10_device_IAGetVertexBuffers),
    IAGetIndexBuffer: Some(d3d10_device_IAGetIndexBuffer),
    GSGetConstantBuffers: Some(d3d10_device_GSGetConstantBuffers),
    GSGetShader: Some(d3d10_device_GSGetShader),
    IAGetPrimitiveTopology: Some(d3d10_device_IAGetPrimitiveTopology),
    VSGetShaderResources: Some(d3d10_device_VSGetShaderResources),
    VSGetSamplers: Some(d3d10_device_VSGetSamplers),
    GetPredication: Some(d3d10_device_GetPredication),
    GSGetShaderResources: Some(d3d10_device_GSGetShaderResources),
    GSGetSamplers: Some(d3d10_device_GSGetSamplers),
    OMGetRenderTargets: Some(d3d10_device_OMGetRenderTargets),
    OMGetBlendState: Some(d3d10_device_OMGetBlendState),
    OMGetDepthStencilState: Some(d3d10_device_OMGetDepthStencilState),
    SOGetTargets: Some(d3d10_device_SOGetTargets),
    RSGetState: Some(d3d10_device_RSGetState),
    RSGetViewports: Some(d3d10_device_RSGetViewports),
    RSGetScissorRects: Some(d3d10_device_RSGetScissorRects),
    GetDeviceRemovedReason: Some(d3d10_device_GetDeviceRemovedReason),
    SetExceptionMode: Some(d3d10_device_SetExceptionMode),
    GetExceptionMode: Some(d3d10_device_GetExceptionMode),
    GetPrivateData: Some(d3d10_device_GetPrivateData),
    SetPrivateData: Some(d3d10_device_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_device_SetPrivateDataInterface),
    ClearState: Some(d3d10_device_ClearState),
    Flush: Some(d3d10_device_Flush),
    CreateBuffer: Some(d3d10_device_CreateBuffer),
    CreateTexture1D: Some(d3d10_device_CreateTexture1D),
    CreateTexture2D: Some(d3d10_device_CreateTexture2D),
    CreateTexture3D: Some(d3d10_device_CreateTexture3D),
    CreateShaderResourceView: Some(d3d10_device_CreateShaderResourceView),
    CreateRenderTargetView: Some(d3d10_device_CreateRenderTargetView),
    CreateDepthStencilView: Some(d3d10_device_CreateDepthStencilView),
    CreateInputLayout: Some(d3d10_device_CreateInputLayout),
    CreateVertexShader: Some(d3d10_device_CreateVertexShader),
    CreateGeometryShader: Some(d3d10_device_CreateGeometryShader),
    CreateGeometryShaderWithStreamOutput: Some(d3d10_device_CreateGeometryShaderWithStreamOutput),
    CreatePixelShader: Some(d3d10_device_CreatePixelShader),
    CreateBlendState: Some(d3d10_device_CreateBlendState),
    CreateDepthStencilState: Some(d3d10_device_CreateDepthStencilState),
    CreateRasterizerState: Some(d3d10_device_CreateRasterizerState),
    CreateSamplerState: Some(d3d10_device_CreateSamplerState),
    CreateQuery: Some(d3d10_device_CreateQuery),
    CreatePredicate: Some(d3d10_device_CreatePredicate),
    CreateCounter: Some(d3d10_device_CreateCounter),
    CheckFormatSupport: Some(d3d10_device_CheckFormatSupport),
    CheckMultisampleQualityLevels: Some(d3d10_device_CheckMultisampleQualityLevels),
    CheckCounterInfo: Some(d3d10_device_CheckCounterInfo),
    CheckCounter: Some(d3d10_device_CheckCounter),
    GetCreationFlags: Some(d3d10_device_GetCreationFlags),
    OpenSharedResource: Some(d3d10_device_OpenSharedResource),
    SetTextFilterSize: Some(d3d10_device_SetTextFilterSize),
    GetTextFilterSize: Some(d3d10_device_GetTextFilterSize),
    CreateShaderResourceView1: Some(d3d10_device_CreateShaderResourceView1),
    CreateBlendState1: Some(d3d10_device_CreateBlendState1),
    GetFeatureLevel: Some(d3d10_device_GetFeatureLevel),
};

/// device.c:7245 `static const IUnknownVtbl d3d_device_inner_unknown_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static d3d_device_inner_unknown_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(d3d_device_inner_QueryInterface),
    AddRef: Some(d3d_device_inner_AddRef),
    Release: Some(d3d_device_inner_Release),
};

/// device.c:7315 `static const ID3D10MultithreadVtbl d3d10_multithread_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_multithread_vtbl: ID3D10MultithreadVtbl = ID3D10MultithreadVtbl {
    QueryInterface: Some(d3d10_multithread_QueryInterface),
    AddRef: Some(d3d10_multithread_AddRef),
    Release: Some(d3d10_multithread_Release),
    Enter: Some(d3d10_multithread_Enter),
    Leave: Some(d3d10_multithread_Leave),
    SetMultithreadProtected: Some(d3d10_multithread_SetMultithreadProtected),
    GetMultithreadProtected: Some(d3d10_multithread_GetMultithreadProtected),
};

/// device.c:7541 `static const ID3D11VideoDevice1Vtbl d3d11_video_device1_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_video_device1_vtbl: ID3D11VideoDevice1Vtbl = ID3D11VideoDevice1Vtbl {
    QueryInterface: Some(d3d11_video_device_QueryInterface),
    AddRef: Some(d3d11_video_device_AddRef),
    Release: Some(d3d11_video_device_Release),
    CreateVideoDecoder: Some(d3d11_video_device_CreateVideoDecoder),
    CreateVideoProcessor: Some(d3d11_video_device_CreateVideoProcessor),
    CreateAuthenticatedChannel: Some(d3d11_video_device_CreateAuthenticatedChannel),
    CreateCryptoSession: Some(d3d11_video_device_CreateCryptoSession),
    CreateVideoDecoderOutputView: Some(d3d11_video_device_CreateVideoDecoderOutputView),
    CreateVideoProcessorInputView: Some(d3d11_video_device_CreateVideoProcessorInputView),
    CreateVideoProcessorOutputView: Some(d3d11_video_device_CreateVideoProcessorOutputView),
    CreateVideoProcessorEnumerator: Some(d3d11_video_device_CreateVideoProcessorEnumerator),
    GetVideoDecoderProfileCount: Some(d3d11_video_device_GetVideoDecoderProfileCount),
    GetVideoDecoderProfile: Some(d3d11_video_device_GetVideoDecoderProfile),
    CheckVideoDecoderFormat: Some(d3d11_video_device_CheckVideoDecoderFormat),
    GetVideoDecoderConfigCount: Some(d3d11_video_device_GetVideoDecoderConfigCount),
    GetVideoDecoderConfig: Some(d3d11_video_device_GetVideoDecoderConfig),
    GetContentProtectionCaps: Some(d3d11_video_device_GetContentProtectionCaps),
    CheckCryptoKeyExchange: Some(d3d11_video_device_CheckCryptoKeyExchange),
    SetPrivateData: Some(d3d11_video_device_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_video_device_SetPrivateDataInterface),
    GetCryptoSessionPrivateDataSize: Some(d3d11_video_device_GetCryptoSessionPrivateDataSize),
    GetVideoDecoderCaps: Some(d3d11_video_device_GetVideoDecoderCaps),
    CheckVideoDecoderDownsampling: Some(d3d11_video_device_CheckVideoDecoderDownsampling),
    RecommendVideoDecoderDownsampleParameters: Some(d3d11_video_device_RecommendVideoDecoderDownsampleParameters),
};

/// device.c:7642 `static const IWineDXGIDeviceParentVtbl d3d_dxgi_device_parent_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d_dxgi_device_parent_vtbl: IWineDXGIDeviceParentVtbl = IWineDXGIDeviceParentVtbl {
    QueryInterface: Some(dxgi_device_parent_QueryInterface),
    AddRef: Some(dxgi_device_parent_AddRef),
    Release: Some(dxgi_device_parent_Release),
    get_wined3d_device_parent: Some(dxgi_device_parent_get_wined3d_device_parent),
    register_swapchain_texture: Some(dxgi_device_parent_register_swapchain_texture),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008-2012 Henri Verbeet for CodeWeavers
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
//  *
//  */
//
// #define NONAMELESSUNION
// #define WINE_NO_NAMELESS_EXTENSION
// #include "d3d11_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3d11);
//
// static BOOL d3d_array_reserve(void **elements, SIZE_T *capacity, SIZE_T count, SIZE_T size)
// {
//     SIZE_T max_capacity, new_capacity;
//     void *new_elements;
//
//     if (count <= *capacity)
//         return TRUE;
//
//     max_capacity = ~(SIZE_T)0 / size;
//     if (count > max_capacity)
//         return FALSE;
//
//     new_capacity = max(1, *capacity);
//     while (new_capacity < count && new_capacity <= max_capacity / 2)
//         new_capacity *= 2;
//     if (new_capacity < count)
//         new_capacity = count;
//
//     if (!(new_elements = realloc(*elements, new_capacity * size)))
//         return FALSE;
//
//     *elements = new_elements;
//     *capacity = new_capacity;
//     return TRUE;
// }
//
// static void STDMETHODCALLTYPE d3d_null_wined3d_object_destroyed(void *parent) {}
//
// static const struct wined3d_parent_ops d3d_null_wined3d_parent_ops =
// {
//     d3d_null_wined3d_object_destroyed,
// };
//
// static inline BOOL d3d_device_is_d3d10_active(struct d3d_device *device)
// {
//     return !device->state
//                 || IsEqualGUID(&device->state->emulated_interface, &IID_ID3D10Device)
//                 || IsEqualGUID(&device->state->emulated_interface, &IID_ID3D10Device1);
// }
//
// static D3D_FEATURE_LEVEL d3d_feature_level_from_wined3d(enum wined3d_feature_level level)
// {
//     return (D3D_FEATURE_LEVEL)level;
// }
//
// /* ID3DDeviceContextState methods */
//
// static inline struct d3d_device_context_state *impl_from_ID3DDeviceContextState(ID3DDeviceContextState *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_device_context_state, ID3DDeviceContextState_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d_device_context_state_QueryInterface(ID3DDeviceContextState *iface,
//         REFIID iid, void **out)
// {
//     TRACE("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
//
//     if (IsEqualGUID(iid, &IID_ID3DDeviceContextState)
//             || IsEqualGUID(iid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(iid, &IID_IUnknown))
//     {
//         ID3DDeviceContextState_AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
//     *out = NULL;
//
//     return E_NOINTERFACE;
// }
//
// static ULONG d3d_device_context_state_private_addref(struct d3d_device_context_state *state)
// {
//     ULONG refcount = InterlockedIncrement(&state->private_refcount);
//
//     TRACE("%p increasing private refcount to %lu.\n", state, refcount);
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d_device_context_state_AddRef(ID3DDeviceContextState *iface)
// {
//     struct d3d_device_context_state *state = impl_from_ID3DDeviceContextState(iface);
//     ULONG refcount = InterlockedIncrement(&state->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", state, refcount);
//
//     if (refcount == 1)
//     {
//         d3d_device_context_state_private_addref(state);
//         ID3D11Device2_AddRef(state->device);
//     }
//
//     return refcount;
// }
//
// static void d3d_device_remove_context_state(struct d3d_device *device, struct d3d_device_context_state *state)
// {
//     unsigned int i;
//
//     for (i = 0; i < device->context_state_count; ++i)
//     {
//         if (device->context_states[i] != state)
//             continue;
//
//         if (i != device->context_state_count - 1)
//             device->context_states[i] = device->context_states[device->context_state_count - 1];
//         --device->context_state_count;
//         break;
//     }
// }
//
// static void d3d_device_context_state_private_release(struct d3d_device_context_state *state)
// {
//     ULONG refcount = InterlockedDecrement(&state->private_refcount);
//     struct d3d_device_context_state_entry *entry;
//     struct d3d_device *device;
//     unsigned int i;
//
//     TRACE("%p decreasing private refcount to %lu.\n", state, refcount);
//
//     if (!refcount)
//     {
//         wined3d_private_store_cleanup(&state->private_store);
//         for (i = 0; i < state->entry_count; ++i)
//         {
//             entry = &state->entries[i];
//             device = entry->device;
//
//             if (entry->wined3d_state != wined3d_device_get_state(device->wined3d_device))
//                 wined3d_state_destroy(entry->wined3d_state);
//
//             d3d_device_remove_context_state(device, state);
//         }
//         free(state->entries);
//         wined3d_device_decref(state->wined3d_device);
//         free(state);
//     }
// }
//
// static ULONG STDMETHODCALLTYPE d3d_device_context_state_Release(ID3DDeviceContextState *iface)
// {
//     struct d3d_device_context_state *state = impl_from_ID3DDeviceContextState(iface);
//     ULONG refcount = InterlockedDecrement(&state->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", state, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2_Release(state->device);
//         d3d_device_context_state_private_release(state);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d_device_context_state_GetDevice(ID3DDeviceContextState *iface, ID3D11Device **device)
// {
//     struct d3d_device_context_state *state = impl_from_ID3DDeviceContextState(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)state->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d_device_context_state_GetPrivateData(ID3DDeviceContextState *iface, REFGUID guid,
//         UINT *data_size, void *data)
// {
//     struct d3d_device_context_state *state = impl_from_ID3DDeviceContextState(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&state->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d_device_context_state_SetPrivateData(ID3DDeviceContextState *iface, REFGUID guid,
//         UINT data_size, const void *data)
// {
//     struct d3d_device_context_state *state = impl_from_ID3DDeviceContextState(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&state->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d_device_context_state_SetPrivateDataInterface(ID3DDeviceContextState *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_device_context_state *state = impl_from_ID3DDeviceContextState(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&state->private_store, guid, data);
// }
//
// static const struct ID3DDeviceContextStateVtbl d3d_device_context_state_vtbl =
// {
//     /* IUnknown methods */
//     d3d_device_context_state_QueryInterface,
//     d3d_device_context_state_AddRef,
//     d3d_device_context_state_Release,
//     /* ID3D11DeviceChild methods */
//     d3d_device_context_state_GetDevice,
//     d3d_device_context_state_GetPrivateData,
//     d3d_device_context_state_SetPrivateData,
//     d3d_device_context_state_SetPrivateDataInterface,
//     /* ID3DDeviceContextState methods */
// };
//
// static struct d3d_device_context_state_entry *d3d_device_context_state_get_entry(
//         struct d3d_device_context_state *state, struct d3d_device *device)
// {
//     unsigned int i;
//
//     for (i = 0; i < state->entry_count; ++i)
//     {
//         if (state->entries[i].device == device)
//             return &state->entries[i];
//     }
//
//     return NULL;
// }
//
// static BOOL d3d_device_context_state_add_entry(struct d3d_device_context_state *state,
//         struct d3d_device *device, struct wined3d_state *wined3d_state)
// {
//     struct d3d_device_context_state_entry *entry;
//
//     if (!d3d_array_reserve((void **)&state->entries, &state->entries_size,
//             state->entry_count + 1, sizeof(*state->entries)))
//         return FALSE;
//
//     if (!d3d_array_reserve((void **)&device->context_states, &device->context_states_size,
//             device->context_state_count + 1, sizeof(*device->context_states)))
//         return FALSE;
//
//     entry = &state->entries[state->entry_count++];
//     entry->device = device;
//     entry->wined3d_state = wined3d_state;
//
//     device->context_states[device->context_state_count++] = state;
//
//     return TRUE;
// }
//
// static void d3d_device_context_state_remove_entry(struct d3d_device_context_state *state, struct d3d_device *device)
// {
//     struct d3d_device_context_state_entry *entry;
//     unsigned int i;
//
//     for (i = 0; i < state->entry_count; ++i)
//     {
//         entry = &state->entries[i];
//         if (entry->device != device)
//             continue;
//
//         if (entry->wined3d_state != wined3d_device_get_state(device->wined3d_device))
//             wined3d_state_destroy(entry->wined3d_state);
//
//         if (i != state->entry_count)
//             state->entries[i] = state->entries[state->entry_count - 1];
//         --state->entry_count;
//
//         break;
//     }
// }
//
// static struct wined3d_state *d3d_device_context_state_get_wined3d_state(struct d3d_device_context_state *state,
//         struct d3d_device *device)
// {
//     struct d3d_device_context_state_entry *entry;
//     struct wined3d_state *wined3d_state;
//
//     if ((entry = d3d_device_context_state_get_entry(state, device)))
//         return entry->wined3d_state;
//
//     if (FAILED(wined3d_state_create(device->wined3d_device,
//             (enum wined3d_feature_level *)&state->feature_level, 1, &wined3d_state)))
//         return NULL;
//
//     if (!d3d_device_context_state_add_entry(state, device, wined3d_state))
//     {
//         wined3d_state_destroy(wined3d_state);
//         return NULL;
//     }
//
//     return wined3d_state;
// }
//
// static void d3d_device_context_state_init(struct d3d_device_context_state *state,
//         struct d3d_device *device, D3D_FEATURE_LEVEL feature_level, REFIID emulated_interface)
// {
//     state->ID3DDeviceContextState_iface.lpVtbl = &d3d_device_context_state_vtbl;
//     state->refcount = state->private_refcount = 0;
//
//     wined3d_private_store_init(&state->private_store);
//
//     state->feature_level = feature_level;
//     state->emulated_interface = *emulated_interface;
//     wined3d_device_incref(state->wined3d_device = device->wined3d_device);
//     state->device = &device->ID3D11Device2_iface;
//
//     d3d_device_context_state_AddRef(&state->ID3DDeviceContextState_iface);
// }
//
// /* ID3D11CommandList methods */
//
// static inline struct d3d11_command_list *impl_from_ID3D11CommandList(ID3D11CommandList *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_command_list, ID3D11CommandList_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_command_list_QueryInterface(ID3D11CommandList *iface, REFIID iid, void **out)
// {
//     TRACE("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
//
//     if (IsEqualGUID(iid, &IID_ID3D11CommandList)
//             || IsEqualGUID(iid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(iid, &IID_IUnknown))
//     {
//         ID3D11CommandList_AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
//     *out = NULL;
//
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_command_list_AddRef(ID3D11CommandList *iface)
// {
//     struct d3d11_command_list *list = impl_from_ID3D11CommandList(iface);
//     ULONG refcount = InterlockedIncrement(&list->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", list, refcount);
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_command_list_Release(ID3D11CommandList *iface)
// {
//     struct d3d11_command_list *list = impl_from_ID3D11CommandList(iface);
//     ULONG refcount = InterlockedDecrement(&list->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", list, refcount);
//
//     if (!refcount)
//     {
//         wined3d_command_list_decref(list->wined3d_list);
//         wined3d_private_store_cleanup(&list->private_store);
//         ID3D11Device2_Release(list->device);
//         free(list);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_command_list_GetDevice(ID3D11CommandList *iface, ID3D11Device **device)
// {
//     struct d3d11_command_list *list = impl_from_ID3D11CommandList(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)list->device;
//     ID3D11Device2_AddRef(list->device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_command_list_GetPrivateData(ID3D11CommandList *iface, REFGUID guid,
//         UINT *data_size, void *data)
// {
//     struct d3d11_command_list *list = impl_from_ID3D11CommandList(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&list->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_command_list_SetPrivateData(ID3D11CommandList *iface, REFGUID guid,
//         UINT data_size, const void *data)
// {
//     struct d3d11_command_list *list = impl_from_ID3D11CommandList(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&list->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_command_list_SetPrivateDataInterface(ID3D11CommandList *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_command_list *list = impl_from_ID3D11CommandList(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&list->private_store, guid, data);
// }
//
// static UINT STDMETHODCALLTYPE d3d11_command_list_GetContextFlags(ID3D11CommandList *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     return 0;
// }
//
// static const struct ID3D11CommandListVtbl d3d11_command_list_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_command_list_QueryInterface,
//     d3d11_command_list_AddRef,
//     d3d11_command_list_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_command_list_GetDevice,
//     d3d11_command_list_GetPrivateData,
//     d3d11_command_list_SetPrivateData,
//     d3d11_command_list_SetPrivateDataInterface,
//     /* ID3D11CommandList methods */
//     d3d11_command_list_GetContextFlags,
// };
//
// static struct d3d11_command_list *unsafe_impl_from_ID3D11CommandList(ID3D11CommandList *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_command_list_vtbl);
//     return impl_from_ID3D11CommandList(iface);
// }
//
// static void d3d11_device_context_cleanup(struct d3d11_device_context *context)
// {
//     wined3d_private_store_cleanup(&context->private_store);
// }
//
// /* ID3D11DeviceContext - immediate context methods */
//
// static inline struct d3d11_device_context *impl_from_ID3D11DeviceContext1(ID3D11DeviceContext1 *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_device_context, ID3D11DeviceContext1_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_QueryInterface(ID3D11DeviceContext1 *iface,
//         REFIID iid, void **out)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
//
//     if (IsEqualGUID(iid, &IID_ID3D11DeviceContext1)
//             || IsEqualGUID(iid, &IID_ID3D11DeviceContext)
//             || IsEqualGUID(iid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(iid, &IID_IUnknown))
//     {
//         *out = &context->ID3D11DeviceContext1_iface;
//     }
//     else if (context->type == D3D11_DEVICE_CONTEXT_IMMEDIATE && IsEqualGUID(iid, &IID_ID3D11Multithread))
//     {
//         *out = &context->ID3D11Multithread_iface;
//     }
//     else if (context->type == D3D11_DEVICE_CONTEXT_IMMEDIATE && IsEqualGUID(iid, &IID_ID3D11VideoContext))
//     {
//         *out = &context->ID3D11VideoContext_iface;
//     }
//     else if (IsEqualGUID(iid, &IID_ID3DUserDefinedAnnotation))
//     {
//         *out = &context->ID3DUserDefinedAnnotation_iface;
//     }
//     else
//     {
//         WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
//         *out = NULL;
//         return E_NOINTERFACE;
//     }
//
//     ID3D11DeviceContext1_AddRef(iface);
//     return S_OK;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_device_context_AddRef(ID3D11DeviceContext1 *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     ULONG refcount = InterlockedIncrement(&context->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", context, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(&context->device->ID3D11Device2_iface);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_device_context_Release(ID3D11DeviceContext1 *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     ULONG refcount = InterlockedDecrement(&context->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", context, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = &context->device->ID3D11Device2_iface;
//         if (context->type != D3D11_DEVICE_CONTEXT_IMMEDIATE)
//         {
//             wined3d_deferred_context_destroy(context->wined3d_context);
//             d3d11_device_context_cleanup(context);
//             free(context);
//         }
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void d3d11_device_context_get_constant_buffers(ID3D11DeviceContext1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int buffer_count, ID3D11Buffer **buffers,
//         unsigned int *offsets, unsigned int *counts)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     wined3d_mutex_lock();
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct wined3d_constant_buffer_state state;
//         struct d3d_buffer *buffer_impl;
//
//         wined3d_device_context_get_constant_buffer(context->wined3d_context, type, start_slot + i, &state);
//
//         if (offsets)
//             offsets[i] = state.offset / sizeof(struct wined3d_vec4);
//         if (counts)
//             counts[i] = state.size / sizeof(struct wined3d_vec4);
//
//         if (!state.buffer)
//         {
//             buffers[i] = NULL;
//             continue;
//         }
//
//         buffer_impl = wined3d_buffer_get_parent(state.buffer);
//         buffers[i] = &buffer_impl->ID3D11Buffer_iface;
//         ID3D11Buffer_AddRef(buffers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void d3d11_device_context_set_constant_buffers(ID3D11DeviceContext1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int buffer_count, ID3D11Buffer *const *buffers,
//         const unsigned int *offsets, const unsigned int *counts)
// {
//     static const unsigned int alignment = D3D11_COMMONSHADER_CONSTANT_BUFFER_PARTIAL_UPDATE_EXTENTS_BYTE_ALIGNMENT;
//     struct wined3d_constant_buffer_state wined3d_buffers[D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT];
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     if (buffer_count > ARRAY_SIZE(wined3d_buffers))
//     {
//         WARN("Buffer count %u exceeds limit; ignoring call.\n", buffer_count);
//         return;
//     }
//
//     if (!offsets != !counts)
//     {
//         WARN("Got offsets pointer %p but counts pointer %p; ignoring call.\n", offsets, counts);
//         return;
//     }
//
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct d3d_buffer *buffer = unsafe_impl_from_ID3D11Buffer(buffers[i]);
//
//         if (offsets && (offsets[i] & (alignment - 1)))
//         {
//             WARN("Offset %u is not aligned.\n", offsets[i]);
//             return;
//         }
//
//         if (counts && (counts[i] & (alignment - 1)))
//         {
//             WARN("Count %u is not aligned.\n", counts[i]);
//             return;
//         }
//
//         wined3d_buffers[i].buffer = buffer ? buffer->wined3d_buffer : NULL;
//         wined3d_buffers[i].offset = (offsets ? offsets[i] : 0) * sizeof(struct wined3d_vec4);
//         wined3d_buffers[i].size = (counts ? counts[i] : WINED3D_MAX_CONSTANT_BUFFER_SIZE) * sizeof(struct wined3d_vec4);
//     }
//
//     wined3d_device_context_set_constant_buffers(context->wined3d_context,
//             type, start_slot, buffer_count, wined3d_buffers);
// }
//
// static void d3d11_device_context_set_shader_resource_views(ID3D11DeviceContext1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int count, ID3D11ShaderResourceView *const *views)
// {
//     struct wined3d_shader_resource_view *wined3d_views[D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT];
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     if (count > ARRAY_SIZE(wined3d_views))
//     {
//         WARN("View count %u exceeds limit; ignoring call.\n", count);
//         return;
//     }
//
//     for (i = 0; i < count; ++i)
//     {
//         struct d3d_shader_resource_view *view = unsafe_impl_from_ID3D11ShaderResourceView(views[i]);
//
//         wined3d_views[i] = view ? view->wined3d_view : NULL;
//     }
//
//     wined3d_device_context_set_shader_resource_views(context->wined3d_context,
//             type, start_slot, count, wined3d_views);
// }
//
// static void d3d11_device_context_set_samplers(ID3D11DeviceContext1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int count, ID3D11SamplerState *const *samplers)
// {
//     struct wined3d_sampler *wined3d_samplers[D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT];
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     if (count > ARRAY_SIZE(wined3d_samplers))
//     {
//         WARN("Sampler count %u exceeds limit; ignoring call.\n", count);
//         return;
//     }
//
//     for (i = 0; i < count; ++i)
//     {
//         struct d3d_sampler_state *sampler = unsafe_impl_from_ID3D11SamplerState(samplers[i]);
//
//         wined3d_samplers[i] = sampler ? sampler->wined3d_sampler : NULL;
//     }
//
//     wined3d_device_context_set_samplers(context->wined3d_context, type, start_slot, count, wined3d_samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GetDevice(ID3D11DeviceContext1 *iface, ID3D11Device **device)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)&context->device->ID3D11Device2_iface;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_GetPrivateData(ID3D11DeviceContext1 *iface, REFGUID guid,
//         UINT *data_size, void *data)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&context->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_SetPrivateData(ID3D11DeviceContext1 *iface, REFGUID guid,
//         UINT data_size, const void *data)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&context->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_SetPrivateDataInterface(ID3D11DeviceContext1 *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&context->private_store, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSSetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSSetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSSetShader(ID3D11DeviceContext1 *iface,
//         ID3D11PixelShader *shader, ID3D11ClassInstance *const *class_instances, UINT class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_pixel_shader *ps = unsafe_impl_from_ID3D11PixelShader(shader);
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %u.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         FIXME("Dynamic linking is not implemented yet.\n");
//
//     wined3d_device_context_set_shader(context->wined3d_context, WINED3D_SHADER_TYPE_PIXEL,
//             ps ? ps->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSSetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSSetShader(ID3D11DeviceContext1 *iface,
//         ID3D11VertexShader *shader, ID3D11ClassInstance *const *class_instances, UINT class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_vertex_shader *vs = unsafe_impl_from_ID3D11VertexShader(shader);
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %u.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         FIXME("Dynamic linking is not implemented yet.\n");
//
//     wined3d_device_context_set_shader(context->wined3d_context, WINED3D_SHADER_TYPE_VERTEX,
//             vs ? vs->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DrawIndexed(ID3D11DeviceContext1 *iface,
//         UINT index_count, UINT start_index_location, INT base_vertex_location)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, index_count %u, start_index_location %u, base_vertex_location %d.\n",
//             iface, index_count, start_index_location, base_vertex_location);
//
//     wined3d_device_context_draw_indexed(context->wined3d_context,
//             base_vertex_location, start_index_location, index_count, 0, 0);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_Draw(ID3D11DeviceContext1 *iface,
//         UINT vertex_count, UINT start_vertex_location)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, vertex_count %u, start_vertex_location %u.\n",
//             iface, vertex_count, start_vertex_location);
//
//     wined3d_device_context_draw(context->wined3d_context, start_vertex_location, vertex_count, 0, 0);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_Map(ID3D11DeviceContext1 *iface, ID3D11Resource *resource,
//         UINT subresource_idx, D3D11_MAP map_type, UINT map_flags, D3D11_MAPPED_SUBRESOURCE *mapped_subresource)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_map_desc map_desc;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, subresource_idx %u, map_type %u, map_flags %#x, mapped_subresource %p.\n",
//             iface, resource, subresource_idx, map_type, map_flags, mapped_subresource);
//
//     if (map_flags)
//         FIXME("Ignoring map_flags %#x.\n", map_flags);
//
//     mapped_subresource->pData = NULL;
//
//     if (context->type != D3D11_DEVICE_CONTEXT_IMMEDIATE
//             && map_type != D3D11_MAP_WRITE_DISCARD && map_type != D3D11_MAP_WRITE_NO_OVERWRITE)
//         return E_INVALIDARG;
//
//     wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
//
//     if (SUCCEEDED(hr = wined3d_device_context_map(context->wined3d_context, wined3d_resource, subresource_idx,
//             &map_desc, NULL, wined3d_map_flags_from_d3d11_map_type(map_type))))
//     {
//         mapped_subresource->pData = map_desc.data;
//         mapped_subresource->RowPitch = map_desc.row_pitch;
//         mapped_subresource->DepthPitch = map_desc.slice_pitch;
//     }
//
//     return hr;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_Unmap(ID3D11DeviceContext1 *iface, ID3D11Resource *resource,
//         UINT subresource_idx)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_resource;
//
//     TRACE("iface %p, resource %p, subresource_idx %u.\n", iface, resource, subresource_idx);
//
//     wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
//
//     wined3d_device_context_unmap(context->wined3d_context, wined3d_resource, subresource_idx);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSSetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IASetInputLayout(ID3D11DeviceContext1 *iface,
//         ID3D11InputLayout *input_layout)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_input_layout *layout = unsafe_impl_from_ID3D11InputLayout(input_layout);
//
//     TRACE("iface %p, input_layout %p.\n", iface, input_layout);
//
//     wined3d_device_context_set_vertex_declaration(context->wined3d_context, layout ? layout->wined3d_decl : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IASetVertexBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers, const UINT *strides, const UINT *offsets)
// {
//     struct wined3d_stream_state streams[D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT];
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, strides %p, offsets %p.\n",
//             iface, start_slot, buffer_count, buffers, strides, offsets);
//
//     if (buffer_count > ARRAY_SIZE(streams))
//     {
//         WARN("Buffer count %u exceeds limit.\n", buffer_count);
//         buffer_count = ARRAY_SIZE(streams);
//     }
//
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct d3d_buffer *buffer = unsafe_impl_from_ID3D11Buffer(buffers[i]);
//
//         streams[i].buffer = buffer ? buffer->wined3d_buffer : NULL;
//         streams[i].offset = offsets[i];
//         streams[i].stride = strides[i];
//         streams[i].frequency = 1;
//         streams[i].flags = 0;
//     }
//
//     wined3d_device_context_set_stream_sources(context->wined3d_context, start_slot, buffer_count, streams);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IASetIndexBuffer(ID3D11DeviceContext1 *iface,
//         ID3D11Buffer *buffer, DXGI_FORMAT format, UINT offset)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_buffer *buffer_impl = unsafe_impl_from_ID3D11Buffer(buffer);
//
//     TRACE("iface %p, buffer %p, format %s, offset %u.\n",
//             iface, buffer, debug_dxgi_format(format), offset);
//
//     wined3d_device_context_set_index_buffer(context->wined3d_context,
//             buffer_impl ? buffer_impl->wined3d_buffer : NULL,
//             wined3dformat_from_dxgi_format(format), offset);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DrawIndexedInstanced(ID3D11DeviceContext1 *iface,
//         UINT instance_index_count, UINT instance_count, UINT start_index_location, INT base_vertex_location,
//         UINT start_instance_location)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, instance_index_count %u, instance_count %u, start_index_location %u, "
//             "base_vertex_location %d, start_instance_location %u.\n",
//             iface, instance_index_count, instance_count, start_index_location,
//             base_vertex_location, start_instance_location);
//
//     wined3d_device_context_draw_indexed(context->wined3d_context, base_vertex_location,
//             start_index_location, instance_index_count, start_instance_location, instance_count);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DrawInstanced(ID3D11DeviceContext1 *iface,
//         UINT instance_vertex_count, UINT instance_count, UINT start_vertex_location, UINT start_instance_location)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, instance_vertex_count %u, instance_count %u, start_vertex_location %u, "
//             "start_instance_location %u.\n",
//             iface, instance_vertex_count, instance_count, start_vertex_location,
//             start_instance_location);
//
//     wined3d_device_context_draw(context->wined3d_context, start_vertex_location,
//             instance_vertex_count, start_instance_location, instance_count);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSSetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSSetShader(ID3D11DeviceContext1 *iface,
//         ID3D11GeometryShader *shader, ID3D11ClassInstance *const *class_instances, UINT class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_geometry_shader *gs = unsafe_impl_from_ID3D11GeometryShader(shader);
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %u.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         FIXME("Dynamic linking is not implemented yet.\n");
//
//     wined3d_device_context_set_shader(context->wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY,
//             gs ? gs->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IASetPrimitiveTopology(ID3D11DeviceContext1 *iface,
//         D3D11_PRIMITIVE_TOPOLOGY topology)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     enum wined3d_primitive_type primitive_type;
//     unsigned int patch_vertex_count;
//
//     TRACE("iface %p, topology %#x.\n", iface, topology);
//
//     wined3d_primitive_type_from_d3d11_primitive_topology(topology, &primitive_type, &patch_vertex_count);
//
//     wined3d_device_context_set_primitive_type(context->wined3d_context, primitive_type, patch_vertex_count);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSSetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSSetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_Begin(ID3D11DeviceContext1 *iface,
//         ID3D11Asynchronous *asynchronous)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_query *query = unsafe_impl_from_ID3D11Asynchronous(asynchronous);
//
//     TRACE("iface %p, asynchronous %p.\n", iface, asynchronous);
//
//     wined3d_device_context_issue_query(context->wined3d_context, query->wined3d_query, WINED3DISSUE_BEGIN);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_End(ID3D11DeviceContext1 *iface,
//         ID3D11Asynchronous *asynchronous)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_query *query = unsafe_impl_from_ID3D11Asynchronous(asynchronous);
//
//     TRACE("iface %p, asynchronous %p.\n", iface, asynchronous);
//
//     wined3d_device_context_issue_query(context->wined3d_context, query->wined3d_query, WINED3DISSUE_END);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_GetData(ID3D11DeviceContext1 *iface,
//         ID3D11Asynchronous *asynchronous, void *data, UINT data_size, UINT data_flags)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_query *query = unsafe_impl_from_ID3D11Asynchronous(asynchronous);
//     unsigned int wined3d_flags;
//     HRESULT hr;
//
//     TRACE("iface %p, asynchronous %p, data %p, data_size %u, data_flags %#x.\n",
//             iface, asynchronous, data, data_size, data_flags);
//
//     if (context->type != D3D11_DEVICE_CONTEXT_IMMEDIATE)
//         return DXGI_ERROR_INVALID_CALL;
//
//     if (!data && data_size)
//         return E_INVALIDARG;
//
//     wined3d_flags = wined3d_getdata_flags_from_d3d11_async_getdata_flags(data_flags);
//
//     wined3d_mutex_lock();
//     if (!data_size || wined3d_query_get_data_size(query->wined3d_query) == data_size)
//     {
//         hr = wined3d_query_get_data(query->wined3d_query, data, data_size, wined3d_flags);
//         if (hr == WINED3DERR_INVALIDCALL)
//             hr = DXGI_ERROR_INVALID_CALL;
//     }
//     else
//     {
//         WARN("Invalid data size %u.\n", data_size);
//         hr = E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     return hr;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_SetPredication(ID3D11DeviceContext1 *iface,
//         ID3D11Predicate *predicate, BOOL value)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_query *query;
//
//     TRACE("iface %p, predicate %p, value %#x.\n", iface, predicate, value);
//
//     query = unsafe_impl_from_ID3D11Query((ID3D11Query *)predicate);
//
//     wined3d_device_context_set_predication(context->wined3d_context, query ? query->wined3d_query : NULL, value);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSSetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSSetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMSetRenderTargets(ID3D11DeviceContext1 *iface,
//         UINT rtv_count, ID3D11RenderTargetView *const *rtvs, ID3D11DepthStencilView *depth_stencil_view)
// {
//     struct wined3d_rendertarget_view *wined3d_rtvs[D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT] = {0};
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_depthstencil_view *dsv;
//     unsigned int i;
//
//     TRACE("iface %p, rtv_count %u, rtvs %p, depth_stencil_view %p.\n", iface, rtv_count, rtvs, depth_stencil_view);
//
//     if (rtv_count > ARRAY_SIZE(wined3d_rtvs))
//     {
//         WARN("View count %u exceeds limit.\n", rtv_count);
//         rtv_count = ARRAY_SIZE(wined3d_rtvs);
//     }
//
//     for (i = 0; i < rtv_count; ++i)
//     {
//         struct d3d_rendertarget_view *rtv = unsafe_impl_from_ID3D11RenderTargetView(rtvs[i]);
//
//         wined3d_rtvs[i] = rtv ? rtv->wined3d_view : NULL;
//     }
//
//     dsv = unsafe_impl_from_ID3D11DepthStencilView(depth_stencil_view);
//
//     wined3d_device_context_set_render_targets_and_unordered_access_views(context->wined3d_context,
//             ARRAY_SIZE(wined3d_rtvs), wined3d_rtvs, dsv ? dsv->wined3d_view : NULL, ~0u, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMSetRenderTargetsAndUnorderedAccessViews(
//         ID3D11DeviceContext1 *iface, UINT render_target_view_count, ID3D11RenderTargetView *const *render_target_views,
//         ID3D11DepthStencilView *depth_stencil_view, UINT uav_start_idx, UINT uav_count,
//         ID3D11UnorderedAccessView *const *uavs, const UINT *initial_counts)
// {
//     struct d3d_depthstencil_view *dsv = unsafe_impl_from_ID3D11DepthStencilView(depth_stencil_view);
//     struct wined3d_rendertarget_view *wined3d_rtvs[D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT] = {0};
//     struct wined3d_unordered_access_view *wined3d_uavs[D3D11_PS_CS_UAV_REGISTER_COUNT] = {0};
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int wined3d_initial_counts[D3D11_PS_CS_UAV_REGISTER_COUNT];
//     unsigned int i;
//
//     TRACE("iface %p, render_target_view_count %u, render_target_views %p, depth_stencil_view %p, "
//             "uav_start_idx %u, uav_count %u, uavs %p, initial_counts %p.\n",
//             iface, render_target_view_count, render_target_views, depth_stencil_view,
//             uav_start_idx, uav_count, uavs, initial_counts);
//
//     if (render_target_view_count == D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL)
//         render_target_view_count = ~0u;
//     else
//     {
//         if (render_target_view_count > ARRAY_SIZE(wined3d_rtvs))
//         {
//             WARN("View count %u exceeds limit.\n", render_target_view_count);
//             render_target_view_count = ARRAY_SIZE(wined3d_rtvs);
//         }
//
//         for (i = 0; i < render_target_view_count; ++i)
//         {
//             struct d3d_rendertarget_view *rtv = unsafe_impl_from_ID3D11RenderTargetView(render_target_views[i]);
//
//             wined3d_rtvs[i] = rtv ? rtv->wined3d_view : NULL;
//         }
//     }
//
//     if (uav_count == D3D11_KEEP_UNORDERED_ACCESS_VIEWS)
//         uav_count = ~0u;
//     else
//     {
//         if (!wined3d_bound_range(uav_start_idx, uav_count, ARRAY_SIZE(wined3d_uavs)))
//         {
//             WARN("View count %u exceeds limit; ignoring call.\n", uav_count);
//             return;
//         }
//
//         memset(wined3d_initial_counts, 0xff, sizeof(wined3d_initial_counts));
//
//         for (i = 0; i < uav_count; ++i)
//         {
//             struct d3d11_unordered_access_view *view =
//                     unsafe_impl_from_ID3D11UnorderedAccessView(uavs[i]);
//
//             wined3d_uavs[uav_start_idx + i] = view ? view->wined3d_view : NULL;
//             wined3d_initial_counts[uav_start_idx + i] = initial_counts ? initial_counts[i] : ~0u;
//         }
//     }
//
//     wined3d_device_context_set_render_targets_and_unordered_access_views(context->wined3d_context,
//             render_target_view_count == ~0u ? ~0u : ARRAY_SIZE(wined3d_rtvs), wined3d_rtvs,
//             dsv ? dsv->wined3d_view : NULL, uav_count == ~0u ? ~0u : ARRAY_SIZE(wined3d_uavs), wined3d_uavs,
//             wined3d_initial_counts);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMSetBlendState(ID3D11DeviceContext1 *iface,
//         ID3D11BlendState *blend_state, const float blend_factor[4], UINT sample_mask)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     static const float default_blend_factor[] = {1.0f, 1.0f, 1.0f, 1.0f};
//     struct d3d_blend_state *blend_state_impl;
//
//     TRACE("iface %p, blend_state %p, blend_factor %s, sample_mask 0x%08x.\n",
//             iface, blend_state, debug_float4(blend_factor), sample_mask);
//
//     if (!blend_factor)
//         blend_factor = default_blend_factor;
//
//     if (!(blend_state_impl = unsafe_impl_from_ID3D11BlendState(blend_state)))
//         wined3d_device_context_set_blend_state(context->wined3d_context, NULL,
//                 (const struct wined3d_color *)blend_factor, sample_mask);
//     else
//         wined3d_device_context_set_blend_state(context->wined3d_context, blend_state_impl->wined3d_state,
//                 (const struct wined3d_color *)blend_factor, sample_mask);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMSetDepthStencilState(ID3D11DeviceContext1 *iface,
//         ID3D11DepthStencilState *depth_stencil_state, UINT stencil_ref)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_depthstencil_state *state_impl;
//
//     TRACE("iface %p, depth_stencil_state %p, stencil_ref %u.\n",
//             iface, depth_stencil_state, stencil_ref);
//
//     if (!(state_impl = unsafe_impl_from_ID3D11DepthStencilState(depth_stencil_state)))
//     {
//         wined3d_device_context_set_depth_stencil_state(context->wined3d_context, NULL, stencil_ref);
//         return;
//     }
//
//     wined3d_device_context_set_depth_stencil_state(context->wined3d_context, state_impl->wined3d_state, stencil_ref);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_SOSetTargets(ID3D11DeviceContext1 *iface, UINT buffer_count,
//         ID3D11Buffer *const *buffers, const UINT *offsets)
// {
//     struct wined3d_stream_output outputs[WINED3D_MAX_STREAM_OUTPUT_BUFFERS] = {0};
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int count, i;
//
//     TRACE("iface %p, buffer_count %u, buffers %p, offsets %p.\n", iface, buffer_count, buffers, offsets);
//
//     count = min(buffer_count, ARRAY_SIZE(outputs));
//     for (i = 0; i < count; ++i)
//     {
//         struct d3d_buffer *buffer = unsafe_impl_from_ID3D11Buffer(buffers[i]);
//
//         outputs[i].buffer = buffer ? buffer->wined3d_buffer : NULL;
//         outputs[i].offset = offsets ? offsets[i] : 0;
//     }
//
//     wined3d_device_context_set_stream_outputs(context->wined3d_context, outputs);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DrawAuto(ID3D11DeviceContext1 *iface)
// {
//     FIXME("iface %p stub!\n", iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DrawIndexedInstancedIndirect(ID3D11DeviceContext1 *iface,
//         ID3D11Buffer *buffer, UINT offset)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_buffer *d3d_buffer;
//
//     TRACE("iface %p, buffer %p, offset %u.\n", iface, buffer, offset);
//
//     d3d_buffer = unsafe_impl_from_ID3D11Buffer(buffer);
//
//     wined3d_device_context_draw_indirect(context->wined3d_context, d3d_buffer->wined3d_buffer, offset, true);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DrawInstancedIndirect(ID3D11DeviceContext1 *iface,
//         ID3D11Buffer *buffer, UINT offset)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_buffer *d3d_buffer;
//
//     TRACE("iface %p, buffer %p, offset %u.\n", iface, buffer, offset);
//
//     d3d_buffer = unsafe_impl_from_ID3D11Buffer(buffer);
//
//     wined3d_device_context_draw_indirect(context->wined3d_context, d3d_buffer->wined3d_buffer, offset, false);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_Dispatch(ID3D11DeviceContext1 *iface,
//         UINT thread_group_count_x, UINT thread_group_count_y, UINT thread_group_count_z)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, thread_group_count_x %u, thread_group_count_y %u, thread_group_count_z %u.\n",
//             iface, thread_group_count_x, thread_group_count_y, thread_group_count_z);
//
//     wined3d_device_context_dispatch(context->wined3d_context,
//             thread_group_count_x, thread_group_count_y, thread_group_count_z);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DispatchIndirect(ID3D11DeviceContext1 *iface,
//         ID3D11Buffer *buffer, UINT offset)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_buffer *buffer_impl;
//
//     TRACE("iface %p, buffer %p, offset %u.\n", iface, buffer, offset);
//
//     buffer_impl = unsafe_impl_from_ID3D11Buffer(buffer);
//
//     wined3d_device_context_dispatch_indirect(context->wined3d_context, buffer_impl->wined3d_buffer, offset);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_RSSetState(ID3D11DeviceContext1 *iface,
//         ID3D11RasterizerState *rasterizer_state)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_rasterizer_state *rasterizer_state_impl;
//
//     TRACE("iface %p, rasterizer_state %p.\n", iface, rasterizer_state);
//
//     rasterizer_state_impl = unsafe_impl_from_ID3D11RasterizerState(rasterizer_state);
//     wined3d_device_context_set_rasterizer_state(context->wined3d_context,
//             rasterizer_state_impl ? rasterizer_state_impl->wined3d_state : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_RSSetViewports(ID3D11DeviceContext1 *iface,
//         UINT viewport_count, const D3D11_VIEWPORT *viewports)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_viewport wined3d_vp[WINED3D_MAX_VIEWPORTS];
//     unsigned int i;
//
//     TRACE("iface %p, viewport_count %u, viewports %p.\n", iface, viewport_count, viewports);
//
//     if (viewport_count > ARRAY_SIZE(wined3d_vp))
//         return;
//
//     for (i = 0; i < viewport_count; ++i)
//     {
//         wined3d_vp[i].x = viewports[i].TopLeftX;
//         wined3d_vp[i].y = viewports[i].TopLeftY;
//         wined3d_vp[i].width = viewports[i].Width;
//         wined3d_vp[i].height = viewports[i].Height;
//         wined3d_vp[i].min_z = viewports[i].MinDepth;
//         wined3d_vp[i].max_z = viewports[i].MaxDepth;
//     }
//
//     wined3d_device_context_set_viewports(context->wined3d_context, viewport_count, wined3d_vp);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_RSSetScissorRects(ID3D11DeviceContext1 *iface,
//         UINT rect_count, const D3D11_RECT *rects)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p, rect_count %u, rects %p.\n", iface, rect_count, rects);
//
//     if (rect_count > WINED3D_MAX_VIEWPORTS)
//         return;
//
//     wined3d_device_context_set_scissor_rects(context->wined3d_context, rect_count, rects);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CopySubresourceRegion(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *dst_resource, UINT dst_subresource_idx, UINT dst_x, UINT dst_y, UINT dst_z,
//         ID3D11Resource *src_resource, UINT src_subresource_idx, const D3D11_BOX *src_box)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//     struct wined3d_box wined3d_src_box;
//
//     TRACE("iface %p, dst_resource %p, dst_subresource_idx %u, dst_x %u, dst_y %u, dst_z %u, "
//             "src_resource %p, src_subresource_idx %u, src_box %p.\n",
//             iface, dst_resource, dst_subresource_idx, dst_x, dst_y, dst_z,
//             src_resource, src_subresource_idx, src_box);
//
//     if (!dst_resource || !src_resource)
//         return;
//
//     if (src_box)
//         wined3d_box_set(&wined3d_src_box, src_box->left, src_box->top,
//                 src_box->right, src_box->bottom, src_box->front, src_box->back);
//
//     wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
//     wined3d_device_context_copy_sub_resource_region(context->wined3d_context, wined3d_dst_resource, dst_subresource_idx,
//             dst_x, dst_y, dst_z, wined3d_src_resource, src_subresource_idx, src_box ? &wined3d_src_box : NULL, 0);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CopyResource(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *dst_resource, ID3D11Resource *src_resource)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//
//     TRACE("iface %p, dst_resource %p, src_resource %p.\n", iface, dst_resource, src_resource);
//
//     wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
//     wined3d_device_context_copy_resource(context->wined3d_context, wined3d_dst_resource, wined3d_src_resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_UpdateSubresource(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *resource, UINT subresource_idx, const D3D11_BOX *box,
//         const void *data, UINT row_pitch, UINT depth_pitch)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_box wined3d_box;
//
//     TRACE("iface %p, resource %p, subresource_idx %u, box %p, data %p, row_pitch %u, depth_pitch %u.\n",
//             iface, resource, subresource_idx, box, data, row_pitch, depth_pitch);
//
//     if (box)
//         wined3d_box_set(&wined3d_box, box->left, box->top, box->right, box->bottom, box->front, box->back);
//
//     wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
//     wined3d_device_context_update_sub_resource(context->wined3d_context, wined3d_resource,
//             subresource_idx, box ? &wined3d_box : NULL, data, row_pitch, depth_pitch, 0);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CopyStructureCount(ID3D11DeviceContext1 *iface,
//         ID3D11Buffer *dst_buffer, UINT dst_offset, ID3D11UnorderedAccessView *src_view)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_unordered_access_view *uav;
//     struct d3d_buffer *buffer_impl;
//
//     TRACE("iface %p, dst_buffer %p, dst_offset %u, src_view %p.\n",
//             iface, dst_buffer, dst_offset, src_view);
//
//     buffer_impl = unsafe_impl_from_ID3D11Buffer(dst_buffer);
//     uav = unsafe_impl_from_ID3D11UnorderedAccessView(src_view);
//
//     wined3d_device_context_copy_uav_counter(context->wined3d_context,
//             buffer_impl->wined3d_buffer, dst_offset, uav->wined3d_view);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ClearRenderTargetView(ID3D11DeviceContext1 *iface,
//         ID3D11RenderTargetView *render_target_view, const float color_rgba[4])
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_rendertarget_view *view = unsafe_impl_from_ID3D11RenderTargetView(render_target_view);
//     const struct wined3d_color color = {color_rgba[0], color_rgba[1], color_rgba[2], color_rgba[3]};
//     HRESULT hr;
//
//     TRACE("iface %p, render_target_view %p, color_rgba %s.\n",
//             iface, render_target_view, debug_float4(color_rgba));
//
//     if (!view)
//         return;
//
//     if (FAILED(hr = wined3d_device_context_clear_rendertarget_view(context->wined3d_context, view->wined3d_view, NULL,
//             WINED3DCLEAR_TARGET, &color, 0.0f, 0)))
//         ERR("Failed to clear view, hr %#lx.\n", hr);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ClearUnorderedAccessViewUint(ID3D11DeviceContext1 *iface,
//         ID3D11UnorderedAccessView *unordered_access_view, const UINT values[4])
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_unordered_access_view *view;
//
//     TRACE("iface %p, unordered_access_view %p, values {%u, %u, %u, %u}.\n",
//             iface, unordered_access_view, values[0], values[1], values[2], values[3]);
//
//     view = unsafe_impl_from_ID3D11UnorderedAccessView(unordered_access_view);
//     wined3d_device_context_clear_uav_uint(context->wined3d_context,
//             view->wined3d_view, (const struct wined3d_uvec4 *)values);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ClearUnorderedAccessViewFloat(ID3D11DeviceContext1 *iface,
//         ID3D11UnorderedAccessView *unordered_access_view, const float values[4])
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_unordered_access_view *view;
//
//     TRACE("iface %p, unordered_access_view %p, values %s.\n",
//             iface, unordered_access_view, debug_float4(values));
//
//     view = unsafe_impl_from_ID3D11UnorderedAccessView(unordered_access_view);
//     wined3d_device_context_clear_uav_float(context->wined3d_context,
//             view->wined3d_view, (const struct wined3d_vec4 *)values);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ClearDepthStencilView(ID3D11DeviceContext1 *iface,
//         ID3D11DepthStencilView *depth_stencil_view, UINT flags, FLOAT depth, UINT8 stencil)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_depthstencil_view *view = unsafe_impl_from_ID3D11DepthStencilView(depth_stencil_view);
//     DWORD wined3d_flags;
//     HRESULT hr;
//
//     TRACE("iface %p, depth_stencil_view %p, flags %#x, depth %.8e, stencil %u.\n",
//             iface, depth_stencil_view, flags, depth, stencil);
//
//     if (!view)
//         return;
//
//     wined3d_flags = wined3d_clear_flags_from_d3d11_clear_flags(flags);
//
//     if (FAILED(hr = wined3d_device_context_clear_rendertarget_view(context->wined3d_context, view->wined3d_view, NULL,
//             wined3d_flags, NULL, depth, stencil)))
//         ERR("Failed to clear view, hr %#lx.\n", hr);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GenerateMips(ID3D11DeviceContext1 *iface,
//         ID3D11ShaderResourceView *view)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_shader_resource_view *srv = unsafe_impl_from_ID3D11ShaderResourceView(view);
//
//     TRACE("iface %p, view %p.\n", iface, view);
//
//     wined3d_device_context_generate_mipmaps(context->wined3d_context, srv->wined3d_view);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_SetResourceMinLOD(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *resource, FLOAT min_lod)
// {
//     FIXME("iface %p, resource %p, min_lod %f stub!\n", iface, resource, min_lod);
// }
//
// static FLOAT STDMETHODCALLTYPE d3d11_device_context_GetResourceMinLOD(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *resource)
// {
//     FIXME("iface %p, resource %p stub!\n", iface, resource);
//
//     return 0.0f;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ResolveSubresource(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *dst_resource, UINT dst_subresource_idx,
//         ID3D11Resource *src_resource, UINT src_subresource_idx,
//         DXGI_FORMAT format)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//     enum wined3d_format_id wined3d_format;
//
//     TRACE("iface %p, dst_resource %p, dst_subresource_idx %u, "
//             "src_resource %p, src_subresource_idx %u, format %s.\n",
//             iface, dst_resource, dst_subresource_idx,
//             src_resource, src_subresource_idx, debug_dxgi_format(format));
//
//     wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
//     wined3d_format = wined3dformat_from_dxgi_format(format);
//     wined3d_device_context_resolve_sub_resource(context->wined3d_context,
//             wined3d_dst_resource, dst_subresource_idx,
//             wined3d_src_resource, src_subresource_idx, wined3d_format);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ExecuteCommandList(ID3D11DeviceContext1 *iface,
//         ID3D11CommandList *command_list, BOOL restore_state)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_command_list *list_impl = unsafe_impl_from_ID3D11CommandList(command_list);
//
//     TRACE("iface %p, command_list %p, restore_state %#x.\n", iface, command_list, restore_state);
//
//     wined3d_device_context_execute_command_list(context->wined3d_context, list_impl->wined3d_list, !!restore_state);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSSetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_HULL, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSSetShader(ID3D11DeviceContext1 *iface,
//         ID3D11HullShader *shader, ID3D11ClassInstance *const *class_instances, UINT class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_hull_shader *hs = unsafe_impl_from_ID3D11HullShader(shader);
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %u.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         FIXME("Dynamic linking is not implemented yet.\n");
//
//     wined3d_device_context_set_shader(context->wined3d_context, WINED3D_SHADER_TYPE_HULL,
//             hs ? hs->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSSetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_HULL, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSSetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSSetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSSetShader(ID3D11DeviceContext1 *iface,
//         ID3D11DomainShader *shader, ID3D11ClassInstance *const *class_instances, UINT class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_domain_shader *ds = unsafe_impl_from_ID3D11DomainShader(shader);
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %u.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         FIXME("Dynamic linking is not implemented yet.\n");
//
//     wined3d_device_context_set_shader(context->wined3d_context, WINED3D_SHADER_TYPE_DOMAIN,
//             ds ? ds->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSSetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSSetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSSetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d11_device_context_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSSetUnorderedAccessViews(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11UnorderedAccessView *const *views, const UINT *initial_counts)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_unordered_access_view *wined3d_views[D3D11_PS_CS_UAV_REGISTER_COUNT];
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p, initial_counts %p.\n",
//             iface, start_slot, view_count, views, initial_counts);
//
//     if (view_count > ARRAY_SIZE(wined3d_views))
//     {
//         WARN("View count %u exceeds limit; ignoring call.\n", view_count);
//         return;
//     }
//
//     for (i = 0; i < view_count; ++i)
//     {
//         struct d3d11_unordered_access_view *view = unsafe_impl_from_ID3D11UnorderedAccessView(views[i]);
//
//         wined3d_views[i] = view ? view->wined3d_view : NULL;
//     }
//
//     wined3d_device_context_set_unordered_access_views(context->wined3d_context, WINED3D_PIPELINE_COMPUTE,
//             start_slot, view_count, wined3d_views, initial_counts);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSSetShader(ID3D11DeviceContext1 *iface,
//         ID3D11ComputeShader *shader, ID3D11ClassInstance *const *class_instances, UINT class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_compute_shader *cs = unsafe_impl_from_ID3D11ComputeShader(shader);
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %u.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         FIXME("Dynamic linking is not implemented yet.\n");
//
//     wined3d_device_context_set_shader(context->wined3d_context, WINED3D_SHADER_TYPE_COMPUTE,
//             cs ? cs->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSSetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d11_device_context_set_samplers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSSetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSGetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSGetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_PIXEL, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         views[i] = &view_impl->ID3D11ShaderResourceView_iface;
//         ID3D11ShaderResourceView_AddRef(views[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSGetShader(ID3D11DeviceContext1 *iface,
//         ID3D11PixelShader **shader, ID3D11ClassInstance **class_instances, UINT *class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_shader *wined3d_shader;
//     struct d3d_pixel_shader *shader_impl;
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %p.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         *class_instance_count = 0;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(context->wined3d_context, WINED3D_SHADER_TYPE_PIXEL)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     *shader = &shader_impl->ID3D11PixelShader_iface;
//     ID3D11PixelShader_AddRef(*shader);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSGetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState **samplers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct wined3d_sampler *wined3d_sampler;
//         struct d3d_sampler_state *sampler_impl;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_PIXEL, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         samplers[i] = &sampler_impl->ID3D11SamplerState_iface;
//         ID3D11SamplerState_AddRef(samplers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSGetShader(ID3D11DeviceContext1 *iface,
//         ID3D11VertexShader **shader, ID3D11ClassInstance **class_instances, UINT *class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_vertex_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %p.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         *class_instance_count = 0;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(context->wined3d_context, WINED3D_SHADER_TYPE_VERTEX)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     *shader = &shader_impl->ID3D11VertexShader_iface;
//     ID3D11VertexShader_AddRef(*shader);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSGetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IAGetInputLayout(ID3D11DeviceContext1 *iface,
//         ID3D11InputLayout **input_layout)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_vertex_declaration *wined3d_declaration;
//     struct d3d_input_layout *input_layout_impl;
//
//     TRACE("iface %p, input_layout %p.\n", iface, input_layout);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_declaration = wined3d_device_context_get_vertex_declaration(context->wined3d_context)))
//     {
//         wined3d_mutex_unlock();
//         *input_layout = NULL;
//         return;
//     }
//
//     input_layout_impl = wined3d_vertex_declaration_get_parent(wined3d_declaration);
//     wined3d_mutex_unlock();
//     *input_layout = &input_layout_impl->ID3D11InputLayout_iface;
//     ID3D11InputLayout_AddRef(*input_layout);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IAGetVertexBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *strides, UINT *offsets)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, strides %p, offsets %p.\n",
//             iface, start_slot, buffer_count, buffers, strides, offsets);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct wined3d_buffer *wined3d_buffer = NULL;
//         struct d3d_buffer *buffer_impl;
//
//         if (FAILED(wined3d_device_context_get_stream_source(context->wined3d_context, start_slot + i,
//                 &wined3d_buffer, &offsets[i], &strides[i])))
//         {
//             FIXME("Failed to get vertex buffer %u.\n", start_slot + i);
//             if (strides)
//                 strides[i] = 0;
//             if (offsets)
//                 offsets[i] = 0;
//         }
//
//         if (!wined3d_buffer)
//         {
//             buffers[i] = NULL;
//             continue;
//         }
//
//         buffer_impl = wined3d_buffer_get_parent(wined3d_buffer);
//         ID3D11Buffer_AddRef(buffers[i] = &buffer_impl->ID3D11Buffer_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IAGetIndexBuffer(ID3D11DeviceContext1 *iface,
//         ID3D11Buffer **buffer, DXGI_FORMAT *format, UINT *offset)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     enum wined3d_format_id wined3d_format;
//     struct wined3d_buffer *wined3d_buffer;
//     struct d3d_buffer *buffer_impl;
//
//     TRACE("iface %p, buffer %p, format %p, offset %p.\n", iface, buffer, format, offset);
//
//     wined3d_mutex_lock();
//     wined3d_buffer = wined3d_device_context_get_index_buffer(context->wined3d_context, &wined3d_format, offset);
//     *format = dxgi_format_from_wined3dformat(wined3d_format);
//     if (!wined3d_buffer)
//     {
//         wined3d_mutex_unlock();
//         *buffer = NULL;
//         return;
//     }
//
//     buffer_impl = wined3d_buffer_get_parent(wined3d_buffer);
//     wined3d_mutex_unlock();
//     ID3D11Buffer_AddRef(*buffer = &buffer_impl->ID3D11Buffer_iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSGetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSGetShader(ID3D11DeviceContext1 *iface,
//         ID3D11GeometryShader **shader, ID3D11ClassInstance **class_instances, UINT *class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_geometry_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %p.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         *class_instance_count = 0;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(context->wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     *shader = &shader_impl->ID3D11GeometryShader_iface;
//     ID3D11GeometryShader_AddRef(*shader);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_IAGetPrimitiveTopology(ID3D11DeviceContext1 *iface,
//         D3D11_PRIMITIVE_TOPOLOGY *topology)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     enum wined3d_primitive_type primitive_type;
//     unsigned int patch_vertex_count;
//
//     TRACE("iface %p, topology %p.\n", iface, topology);
//
//     wined3d_mutex_lock();
//     wined3d_device_context_get_primitive_type(context->wined3d_context, &primitive_type, &patch_vertex_count);
//     wined3d_mutex_unlock();
//
//     d3d11_primitive_topology_from_wined3d_primitive_type(primitive_type, patch_vertex_count, topology);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSGetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_VERTEX, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         views[i] = &view_impl->ID3D11ShaderResourceView_iface;
//         ID3D11ShaderResourceView_AddRef(views[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSGetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState **samplers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct wined3d_sampler *wined3d_sampler;
//         struct d3d_sampler_state *sampler_impl;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_VERTEX, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         samplers[i] = &sampler_impl->ID3D11SamplerState_iface;
//         ID3D11SamplerState_AddRef(samplers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GetPredication(ID3D11DeviceContext1 *iface,
//         ID3D11Predicate **predicate, BOOL *value)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_query *wined3d_predicate;
//     struct d3d_query *predicate_impl;
//
//     TRACE("iface %p, predicate %p, value %p.\n", iface, predicate, value);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_predicate = wined3d_device_context_get_predication(context->wined3d_context, value)))
//     {
//         wined3d_mutex_unlock();
//         *predicate = NULL;
//         return;
//     }
//
//     predicate_impl = wined3d_query_get_parent(wined3d_predicate);
//     wined3d_mutex_unlock();
//     *predicate = (ID3D11Predicate *)&predicate_impl->ID3D11Query_iface;
//     ID3D11Predicate_AddRef(*predicate);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSGetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         views[i] = &view_impl->ID3D11ShaderResourceView_iface;
//         ID3D11ShaderResourceView_AddRef(views[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSGetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState **samplers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct d3d_sampler_state *sampler_impl;
//         struct wined3d_sampler *wined3d_sampler;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         samplers[i] = &sampler_impl->ID3D11SamplerState_iface;
//         ID3D11SamplerState_AddRef(samplers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMGetRenderTargets(ID3D11DeviceContext1 *iface,
//         UINT render_target_view_count, ID3D11RenderTargetView **render_target_views,
//         ID3D11DepthStencilView **depth_stencil_view)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_rendertarget_view *wined3d_view;
//
//     TRACE("iface %p, render_target_view_count %u, render_target_views %p, depth_stencil_view %p.\n",
//             iface, render_target_view_count, render_target_views, depth_stencil_view);
//
//     wined3d_mutex_lock();
//     if (render_target_views)
//     {
//         struct d3d_rendertarget_view *view_impl;
//         unsigned int i;
//
//         for (i = 0; i < render_target_view_count; ++i)
//         {
//             if (!(wined3d_view = wined3d_device_context_get_rendertarget_view(context->wined3d_context, i))
//                     || !(view_impl = wined3d_rendertarget_view_get_parent(wined3d_view)))
//             {
//                 render_target_views[i] = NULL;
//                 continue;
//             }
//
//             render_target_views[i] = &view_impl->ID3D11RenderTargetView_iface;
//             ID3D11RenderTargetView_AddRef(render_target_views[i]);
//         }
//     }
//
//     if (depth_stencil_view)
//     {
//         struct d3d_depthstencil_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_depth_stencil_view(context->wined3d_context))
//                 || !(view_impl = wined3d_rendertarget_view_get_parent(wined3d_view)))
//         {
//             *depth_stencil_view = NULL;
//         }
//         else
//         {
//             *depth_stencil_view = &view_impl->ID3D11DepthStencilView_iface;
//             ID3D11DepthStencilView_AddRef(*depth_stencil_view);
//         }
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMGetRenderTargetsAndUnorderedAccessViews(
//         ID3D11DeviceContext1 *iface,
//         UINT render_target_view_count, ID3D11RenderTargetView **render_target_views,
//         ID3D11DepthStencilView **depth_stencil_view,
//         UINT unordered_access_view_start_slot, UINT unordered_access_view_count,
//         ID3D11UnorderedAccessView **unordered_access_views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_unordered_access_view *wined3d_view;
//     struct d3d11_unordered_access_view *view_impl;
//     unsigned int i;
//
//     TRACE("iface %p, render_target_view_count %u, render_target_views %p, depth_stencil_view %p, "
//             "unordered_access_view_start_slot %u, unordered_access_view_count %u, "
//             "unordered_access_views %p.\n",
//             iface, render_target_view_count, render_target_views, depth_stencil_view,
//             unordered_access_view_start_slot, unordered_access_view_count, unordered_access_views);
//
//     if (render_target_views || depth_stencil_view)
//         d3d11_device_context_OMGetRenderTargets(iface, render_target_view_count,
//                 render_target_views, depth_stencil_view);
//
//     if (unordered_access_views)
//     {
//         wined3d_mutex_lock();
//         for (i = 0; i < unordered_access_view_count; ++i)
//         {
//             if (!(wined3d_view = wined3d_device_context_get_unordered_access_view(context->wined3d_context,
//                     WINED3D_PIPELINE_GRAPHICS, unordered_access_view_start_slot + i)))
//             {
//                 unordered_access_views[i] = NULL;
//                 continue;
//             }
//
//             view_impl = wined3d_unordered_access_view_get_parent(wined3d_view);
//             unordered_access_views[i] = &view_impl->ID3D11UnorderedAccessView_iface;
//             ID3D11UnorderedAccessView_AddRef(unordered_access_views[i]);
//         }
//         wined3d_mutex_unlock();
//     }
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMGetBlendState(ID3D11DeviceContext1 *iface,
//         ID3D11BlendState **blend_state, FLOAT blend_factor[4], UINT *sample_mask)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_blend_state *wined3d_state;
//     struct d3d_blend_state *blend_state_impl;
//     unsigned int tmp_sample_mask;
//     float tmp_blend_factor[4];
//
//     TRACE("iface %p, blend_state %p, blend_factor %p, sample_mask %p.\n",
//             iface, blend_state, blend_factor, sample_mask);
//
//     wined3d_mutex_lock();
//     if (!blend_factor) blend_factor = tmp_blend_factor;
//     if (!sample_mask) sample_mask = &tmp_sample_mask;
//     wined3d_state = wined3d_device_context_get_blend_state(context->wined3d_context,
//             (struct wined3d_color *)blend_factor, sample_mask);
//     if (blend_state)
//     {
//         if (wined3d_state)
//         {
//             blend_state_impl = wined3d_blend_state_get_parent(wined3d_state);
//             ID3D11BlendState_AddRef(*blend_state = (ID3D11BlendState *)&blend_state_impl->ID3D11BlendState1_iface);
//         }
//         else
//             *blend_state = NULL;
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_OMGetDepthStencilState(ID3D11DeviceContext1 *iface,
//         ID3D11DepthStencilState **depth_stencil_state, UINT *stencil_ref)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_depth_stencil_state *wined3d_state;
//     struct d3d_depthstencil_state *state_impl;
//     UINT stencil_ref_tmp;
//
//     TRACE("iface %p, depth_stencil_state %p, stencil_ref %p.\n",
//             iface, depth_stencil_state, stencil_ref);
//
//     wined3d_mutex_lock();
//     if (!stencil_ref) stencil_ref = &stencil_ref_tmp;
//     wined3d_state = wined3d_device_context_get_depth_stencil_state(context->wined3d_context, stencil_ref);
//     if (depth_stencil_state)
//     {
//         if (wined3d_state)
//         {
//             state_impl = wined3d_depth_stencil_state_get_parent(wined3d_state);
//             ID3D11DepthStencilState_AddRef(*depth_stencil_state = &state_impl->ID3D11DepthStencilState_iface);
//         }
//         else
//         {
//             *depth_stencil_state = NULL;
//         }
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_SOGetTargets(ID3D11DeviceContext1 *iface,
//         UINT buffer_count, ID3D11Buffer **buffers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, buffer_count %u, buffers %p.\n", iface, buffer_count, buffers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct wined3d_buffer *wined3d_buffer;
//         struct d3d_buffer *buffer_impl;
//
//         if (!(wined3d_buffer = wined3d_device_context_get_stream_output(context->wined3d_context, i, NULL)))
//         {
//             buffers[i] = NULL;
//             continue;
//         }
//
//         buffer_impl = wined3d_buffer_get_parent(wined3d_buffer);
//         buffers[i] = &buffer_impl->ID3D11Buffer_iface;
//         ID3D11Buffer_AddRef(buffers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_RSGetState(ID3D11DeviceContext1 *iface,
//         ID3D11RasterizerState **rasterizer_state)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_rasterizer_state *rasterizer_state_impl;
//     struct wined3d_rasterizer_state *wined3d_state;
//
//     TRACE("iface %p, rasterizer_state %p.\n", iface, rasterizer_state);
//
//     wined3d_mutex_lock();
//     if ((wined3d_state = wined3d_device_context_get_rasterizer_state(context->wined3d_context)))
//     {
//         rasterizer_state_impl = wined3d_rasterizer_state_get_parent(wined3d_state);
//         *rasterizer_state = (ID3D11RasterizerState *)&rasterizer_state_impl->ID3D11RasterizerState1_iface;
//         ID3D11RasterizerState_AddRef(*rasterizer_state);
//     }
//     else
//     {
//         *rasterizer_state = NULL;
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_RSGetViewports(ID3D11DeviceContext1 *iface,
//         UINT *viewport_count, D3D11_VIEWPORT *viewports)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_viewport wined3d_vp[WINED3D_MAX_VIEWPORTS];
//     unsigned int actual_count = ARRAY_SIZE(wined3d_vp), i;
//
//     TRACE("iface %p, viewport_count %p, viewports %p.\n", iface, viewport_count, viewports);
//
//     if (!viewport_count)
//         return;
//
//     wined3d_mutex_lock();
//     wined3d_device_context_get_viewports(context->wined3d_context, &actual_count, viewports ? wined3d_vp : NULL);
//     wined3d_mutex_unlock();
//
//     if (!viewports)
//     {
//         *viewport_count = actual_count;
//         return;
//     }
//
//     if (*viewport_count > actual_count)
//         memset(&viewports[actual_count], 0, (*viewport_count - actual_count) * sizeof(*viewports));
//
//     *viewport_count = min(actual_count, *viewport_count);
//     for (i = 0; i < *viewport_count; ++i)
//     {
//         viewports[i].TopLeftX = wined3d_vp[i].x;
//         viewports[i].TopLeftY = wined3d_vp[i].y;
//         viewports[i].Width = wined3d_vp[i].width;
//         viewports[i].Height = wined3d_vp[i].height;
//         viewports[i].MinDepth = wined3d_vp[i].min_z;
//         viewports[i].MaxDepth = wined3d_vp[i].max_z;
//     }
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_RSGetScissorRects(ID3D11DeviceContext1 *iface,
//         UINT *rect_count, D3D11_RECT *rects)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int actual_count;
//
//     TRACE("iface %p, rect_count %p, rects %p.\n", iface, rect_count, rects);
//
//     if (!rect_count)
//         return;
//
//     actual_count = *rect_count;
//
//     wined3d_mutex_lock();
//     wined3d_device_context_get_scissor_rects(context->wined3d_context, &actual_count, rects);
//     wined3d_mutex_unlock();
//
//     if (rects && *rect_count > actual_count)
//         memset(&rects[actual_count], 0, (*rect_count - actual_count) * sizeof(*rects));
//     *rect_count = actual_count;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSGetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_HULL, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         ID3D11ShaderResourceView_AddRef(views[i] = &view_impl->ID3D11ShaderResourceView_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSGetShader(ID3D11DeviceContext1 *iface,
//         ID3D11HullShader **shader, ID3D11ClassInstance **class_instances, UINT *class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_hull_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %p.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         *class_instance_count = 0;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(context->wined3d_context, WINED3D_SHADER_TYPE_HULL)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     ID3D11HullShader_AddRef(*shader = &shader_impl->ID3D11HullShader_iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSGetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState **samplers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct wined3d_sampler *wined3d_sampler;
//         struct d3d_sampler_state *sampler_impl;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_HULL, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         ID3D11SamplerState_AddRef(samplers[i] = &sampler_impl->ID3D11SamplerState_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSGetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSGetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_DOMAIN, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         ID3D11ShaderResourceView_AddRef(views[i] = &view_impl->ID3D11ShaderResourceView_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSGetShader(ID3D11DeviceContext1 *iface,
//         ID3D11DomainShader **shader, ID3D11ClassInstance **class_instances, UINT *class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_domain_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %p.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         *class_instance_count = 0;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(context->wined3d_context, WINED3D_SHADER_TYPE_DOMAIN)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     ID3D11DomainShader_AddRef(*shader = &shader_impl->ID3D11DomainShader_iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSGetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState **samplers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct wined3d_sampler *wined3d_sampler;
//         struct d3d_sampler_state *sampler_impl;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_DOMAIN, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         ID3D11SamplerState_AddRef(samplers[i] = &sampler_impl->ID3D11SamplerState_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSGetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSGetShaderResources(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11ShaderResourceView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_COMPUTE, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         ID3D11ShaderResourceView_AddRef(views[i] = &view_impl->ID3D11ShaderResourceView_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSGetUnorderedAccessViews(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT view_count, ID3D11UnorderedAccessView **views)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n", iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_unordered_access_view *wined3d_view;
//         struct d3d11_unordered_access_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_unordered_access_view(
//                 context->wined3d_context, WINED3D_PIPELINE_COMPUTE, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_unordered_access_view_get_parent(wined3d_view);
//         ID3D11UnorderedAccessView_AddRef(views[i] = &view_impl->ID3D11UnorderedAccessView_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSGetShader(ID3D11DeviceContext1 *iface,
//         ID3D11ComputeShader **shader, ID3D11ClassInstance **class_instances, UINT *class_instance_count)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_compute_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p, class_instances %p, class_instance_count %p.\n",
//             iface, shader, class_instances, class_instance_count);
//
//     if (class_instance_count)
//         *class_instance_count = 0;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(context->wined3d_context, WINED3D_SHADER_TYPE_COMPUTE)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     ID3D11ComputeShader_AddRef(*shader = &shader_impl->ID3D11ComputeShader_iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSGetSamplers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D11SamplerState **samplers)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct wined3d_sampler *wined3d_sampler;
//         struct d3d_sampler_state *sampler_impl;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 context->wined3d_context, WINED3D_SHADER_TYPE_COMPUTE, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         ID3D11SamplerState_AddRef(samplers[i] = &sampler_impl->ID3D11SamplerState_iface);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSGetConstantBuffers(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot,
//             buffer_count, buffers, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ClearState(ID3D11DeviceContext1 *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     wined3d_device_context_reset_state(context->wined3d_context);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_Flush(ID3D11DeviceContext1 *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     wined3d_device_context_flush(context->wined3d_context);
// }
//
// static D3D11_DEVICE_CONTEXT_TYPE STDMETHODCALLTYPE d3d11_device_context_GetType(ID3D11DeviceContext1 *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return context->type;
// }
//
// static UINT STDMETHODCALLTYPE d3d11_device_context_GetContextFlags(ID3D11DeviceContext1 *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     return 0;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_context_FinishCommandList(ID3D11DeviceContext1 *iface,
//         BOOL restore, ID3D11CommandList **command_list)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d11_command_list *object;
//     HRESULT hr;
//
//     TRACE("iface %p, restore %#x, command_list %p.\n", iface, restore, command_list);
//
//     if (context->type == D3D11_DEVICE_CONTEXT_IMMEDIATE)
//     {
//         WARN("Attempt to record command list on an immediate context; returning DXGI_ERROR_INVALID_CALL.\n");
//         return DXGI_ERROR_INVALID_CALL;
//     }
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = wined3d_deferred_context_record_command_list(context->wined3d_context,
//             !!restore, &object->wined3d_list)))
//     {
//         WARN("Failed to record wined3d command list, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     object->ID3D11CommandList_iface.lpVtbl = &d3d11_command_list_vtbl;
//     object->refcount = 1;
//     object->device = &context->device->ID3D11Device2_iface;
//     wined3d_private_store_init(&object->private_store);
//
//     ID3D11Device2_AddRef(object->device);
//
//     TRACE("Created command list %p.\n", object);
//     *command_list = &object->ID3D11CommandList_iface;
//
//     return S_OK;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CopySubresourceRegion1(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *dst_resource, UINT dst_subresource_idx, UINT dst_x, UINT dst_y, UINT dst_z,
//         ID3D11Resource *src_resource, UINT src_subresource_idx, const D3D11_BOX *src_box, UINT flags)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//     struct wined3d_box wined3d_src_box;
//
//     TRACE("iface %p, dst_resource %p, dst_subresource_idx %u, dst_x %u, dst_y %u, dst_z %u, "
//             "src_resource %p, src_subresource_idx %u, src_box %p, flags %#x.\n",
//             iface, dst_resource, dst_subresource_idx, dst_x, dst_y, dst_z,
//             src_resource, src_subresource_idx, src_box, flags);
//
//     if (!dst_resource || !src_resource)
//         return;
//
//     if (src_box)
//         wined3d_box_set(&wined3d_src_box, src_box->left, src_box->top,
//                 src_box->right, src_box->bottom, src_box->front, src_box->back);
//
//     wined3d_dst_resource = wined3d_resource_from_d3d11_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d11_resource(src_resource);
//     wined3d_device_context_copy_sub_resource_region(context->wined3d_context, wined3d_dst_resource, dst_subresource_idx,
//             dst_x, dst_y, dst_z, wined3d_src_resource, src_subresource_idx, src_box ? &wined3d_src_box : NULL, flags);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_UpdateSubresource1(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *resource, UINT subresource_idx, const D3D11_BOX *box, const void *data,
//         UINT row_pitch, UINT depth_pitch, UINT flags)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_box wined3d_box;
//
//     TRACE("iface %p, resource %p, subresource_idx %u, box %p, data %p, row_pitch %u, depth_pitch %u, flags %#x.\n",
//             iface, resource, subresource_idx, box, data, row_pitch, depth_pitch, flags);
//
//     if (box)
//         wined3d_box_set(&wined3d_box, box->left, box->top, box->right, box->bottom,
//                 box->front, box->back);
//
//     wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
//     wined3d_device_context_update_sub_resource(context->wined3d_context, wined3d_resource, subresource_idx,
//             box ? &wined3d_box : NULL, data, row_pitch, depth_pitch, flags);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DiscardResource(ID3D11DeviceContext1 *iface,
//         ID3D11Resource *resource)
// {
//     FIXME("iface %p, resource %p stub!\n", iface, resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DiscardView(ID3D11DeviceContext1 *iface, ID3D11View *view)
// {
//     FIXME("iface %p, view %p stub!\n", iface, view);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSSetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer * const *buffers, const UINT *first_constant,
//         const UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSSetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer * const *buffers, const UINT *first_constant,
//         const UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSSetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer * const *buffers, const UINT *first_constant,
//         const UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSSetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer * const *buffers, const UINT *first_constant,
//         const UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSSetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer * const *buffers, const UINT *first_constant,
//         const UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSSetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer * const *buffers, const UINT *first_constant,
//         const UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_set_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_VSGetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *first_constant, UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_HSGetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *first_constant, UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_HULL, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DSGetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *first_constant, UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_DOMAIN, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_GSGetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *first_constant, UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_PSGetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *first_constant, UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_CSGetConstantBuffers1(ID3D11DeviceContext1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D11Buffer **buffers, UINT *first_constant, UINT *num_constants)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, first_constant %p, num_constants %p.\n",
//             iface, start_slot, buffer_count, buffers, first_constant, num_constants);
//
//     d3d11_device_context_get_constant_buffers(iface, WINED3D_SHADER_TYPE_COMPUTE, start_slot,
//             buffer_count, buffers, first_constant, num_constants);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_SwapDeviceContextState(ID3D11DeviceContext1 *iface,
//         ID3DDeviceContextState *state, ID3DDeviceContextState **prev)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11DeviceContext1(iface);
//     struct d3d_device_context_state *state_impl, *prev_impl;
//     struct d3d_device *device = context->device;
//     struct wined3d_state *wined3d_state;
//     static unsigned int once;
//
//     TRACE("iface %p, state %p, prev %p.\n", iface, state, prev);
//
//     if (prev)
//         *prev = NULL;
//
//     if (context->type != D3D11_DEVICE_CONTEXT_IMMEDIATE)
//     {
//         WARN("SwapDeviceContextState is not allowed on a deferred context.\n");
//         return;
//     }
//
//     if (!state)
//         return;
//
//     wined3d_mutex_lock();
//
//     prev_impl = device->state;
//     state_impl = impl_from_ID3DDeviceContextState(state);
//     if (!(wined3d_state = d3d_device_context_state_get_wined3d_state(state_impl, device)))
//         ERR("Failed to get wined3d state for device context state %p.\n", state_impl);
//     wined3d_device_context_set_state(context->wined3d_context, wined3d_state);
//
//     if (prev)
//         ID3DDeviceContextState_AddRef(*prev = &prev_impl->ID3DDeviceContextState_iface);
//
//     d3d_device_context_state_private_addref(state_impl);
//     device->state = state_impl;
//     d3d_device_context_state_private_release(prev_impl);
//
//     if (d3d_device_is_d3d10_active(device) && !once++)
//         FIXME("D3D10 interface emulation not fully implemented yet!\n");
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_ClearView(ID3D11DeviceContext1 *iface, ID3D11View *view,
//         const FLOAT color[4], const D3D11_RECT *rect, UINT num_rects)
// {
//     FIXME("iface %p, view %p, color %p, rect %p, num_rects %u stub!\n", iface, view, color, rect, num_rects);
// }
//
// static void STDMETHODCALLTYPE d3d11_device_context_DiscardView1(ID3D11DeviceContext1 *iface, ID3D11View *view,
//         const D3D11_RECT *rects, UINT num_rects)
// {
//     FIXME("iface %p, view %p, rects %p, num_rects %u stub!\n", iface, view, rects, num_rects);
// }
//
// static const struct ID3D11DeviceContext1Vtbl d3d11_device_context_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_device_context_QueryInterface,
//     d3d11_device_context_AddRef,
//     d3d11_device_context_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_device_context_GetDevice,
//     d3d11_device_context_GetPrivateData,
//     d3d11_device_context_SetPrivateData,
//     d3d11_device_context_SetPrivateDataInterface,
//     /* ID3D11DeviceContext methods */
//     d3d11_device_context_VSSetConstantBuffers,
//     d3d11_device_context_PSSetShaderResources,
//     d3d11_device_context_PSSetShader,
//     d3d11_device_context_PSSetSamplers,
//     d3d11_device_context_VSSetShader,
//     d3d11_device_context_DrawIndexed,
//     d3d11_device_context_Draw,
//     d3d11_device_context_Map,
//     d3d11_device_context_Unmap,
//     d3d11_device_context_PSSetConstantBuffers,
//     d3d11_device_context_IASetInputLayout,
//     d3d11_device_context_IASetVertexBuffers,
//     d3d11_device_context_IASetIndexBuffer,
//     d3d11_device_context_DrawIndexedInstanced,
//     d3d11_device_context_DrawInstanced,
//     d3d11_device_context_GSSetConstantBuffers,
//     d3d11_device_context_GSSetShader,
//     d3d11_device_context_IASetPrimitiveTopology,
//     d3d11_device_context_VSSetShaderResources,
//     d3d11_device_context_VSSetSamplers,
//     d3d11_device_context_Begin,
//     d3d11_device_context_End,
//     d3d11_device_context_GetData,
//     d3d11_device_context_SetPredication,
//     d3d11_device_context_GSSetShaderResources,
//     d3d11_device_context_GSSetSamplers,
//     d3d11_device_context_OMSetRenderTargets,
//     d3d11_device_context_OMSetRenderTargetsAndUnorderedAccessViews,
//     d3d11_device_context_OMSetBlendState,
//     d3d11_device_context_OMSetDepthStencilState,
//     d3d11_device_context_SOSetTargets,
//     d3d11_device_context_DrawAuto,
//     d3d11_device_context_DrawIndexedInstancedIndirect,
//     d3d11_device_context_DrawInstancedIndirect,
//     d3d11_device_context_Dispatch,
//     d3d11_device_context_DispatchIndirect,
//     d3d11_device_context_RSSetState,
//     d3d11_device_context_RSSetViewports,
//     d3d11_device_context_RSSetScissorRects,
//     d3d11_device_context_CopySubresourceRegion,
//     d3d11_device_context_CopyResource,
//     d3d11_device_context_UpdateSubresource,
//     d3d11_device_context_CopyStructureCount,
//     d3d11_device_context_ClearRenderTargetView,
//     d3d11_device_context_ClearUnorderedAccessViewUint,
//     d3d11_device_context_ClearUnorderedAccessViewFloat,
//     d3d11_device_context_ClearDepthStencilView,
//     d3d11_device_context_GenerateMips,
//     d3d11_device_context_SetResourceMinLOD,
//     d3d11_device_context_GetResourceMinLOD,
//     d3d11_device_context_ResolveSubresource,
//     d3d11_device_context_ExecuteCommandList,
//     d3d11_device_context_HSSetShaderResources,
//     d3d11_device_context_HSSetShader,
//     d3d11_device_context_HSSetSamplers,
//     d3d11_device_context_HSSetConstantBuffers,
//     d3d11_device_context_DSSetShaderResources,
//     d3d11_device_context_DSSetShader,
//     d3d11_device_context_DSSetSamplers,
//     d3d11_device_context_DSSetConstantBuffers,
//     d3d11_device_context_CSSetShaderResources,
//     d3d11_device_context_CSSetUnorderedAccessViews,
//     d3d11_device_context_CSSetShader,
//     d3d11_device_context_CSSetSamplers,
//     d3d11_device_context_CSSetConstantBuffers,
//     d3d11_device_context_VSGetConstantBuffers,
//     d3d11_device_context_PSGetShaderResources,
//     d3d11_device_context_PSGetShader,
//     d3d11_device_context_PSGetSamplers,
//     d3d11_device_context_VSGetShader,
//     d3d11_device_context_PSGetConstantBuffers,
//     d3d11_device_context_IAGetInputLayout,
//     d3d11_device_context_IAGetVertexBuffers,
//     d3d11_device_context_IAGetIndexBuffer,
//     d3d11_device_context_GSGetConstantBuffers,
//     d3d11_device_context_GSGetShader,
//     d3d11_device_context_IAGetPrimitiveTopology,
//     d3d11_device_context_VSGetShaderResources,
//     d3d11_device_context_VSGetSamplers,
//     d3d11_device_context_GetPredication,
//     d3d11_device_context_GSGetShaderResources,
//     d3d11_device_context_GSGetSamplers,
//     d3d11_device_context_OMGetRenderTargets,
//     d3d11_device_context_OMGetRenderTargetsAndUnorderedAccessViews,
//     d3d11_device_context_OMGetBlendState,
//     d3d11_device_context_OMGetDepthStencilState,
//     d3d11_device_context_SOGetTargets,
//     d3d11_device_context_RSGetState,
//     d3d11_device_context_RSGetViewports,
//     d3d11_device_context_RSGetScissorRects,
//     d3d11_device_context_HSGetShaderResources,
//     d3d11_device_context_HSGetShader,
//     d3d11_device_context_HSGetSamplers,
//     d3d11_device_context_HSGetConstantBuffers,
//     d3d11_device_context_DSGetShaderResources,
//     d3d11_device_context_DSGetShader,
//     d3d11_device_context_DSGetSamplers,
//     d3d11_device_context_DSGetConstantBuffers,
//     d3d11_device_context_CSGetShaderResources,
//     d3d11_device_context_CSGetUnorderedAccessViews,
//     d3d11_device_context_CSGetShader,
//     d3d11_device_context_CSGetSamplers,
//     d3d11_device_context_CSGetConstantBuffers,
//     d3d11_device_context_ClearState,
//     d3d11_device_context_Flush,
//     d3d11_device_context_GetType,
//     d3d11_device_context_GetContextFlags,
//     d3d11_device_context_FinishCommandList,
//     /* ID3D11DeviceContext1 methods */
//     d3d11_device_context_CopySubresourceRegion1,
//     d3d11_device_context_UpdateSubresource1,
//     d3d11_device_context_DiscardResource,
//     d3d11_device_context_DiscardView,
//     d3d11_device_context_VSSetConstantBuffers1,
//     d3d11_device_context_HSSetConstantBuffers1,
//     d3d11_device_context_DSSetConstantBuffers1,
//     d3d11_device_context_GSSetConstantBuffers1,
//     d3d11_device_context_PSSetConstantBuffers1,
//     d3d11_device_context_CSSetConstantBuffers1,
//     d3d11_device_context_VSGetConstantBuffers1,
//     d3d11_device_context_HSGetConstantBuffers1,
//     d3d11_device_context_DSGetConstantBuffers1,
//     d3d11_device_context_GSGetConstantBuffers1,
//     d3d11_device_context_PSGetConstantBuffers1,
//     d3d11_device_context_CSGetConstantBuffers1,
//     d3d11_device_context_SwapDeviceContextState,
//     d3d11_device_context_ClearView,
//     d3d11_device_context_DiscardView1,
// };
//
// static struct d3d11_device_context *impl_from_ID3D11VideoContext(ID3D11VideoContext *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_device_context, ID3D11VideoContext_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_QueryInterface(ID3D11VideoContext *iface,
//         REFIID iid, void **out)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_QueryInterface(&context->ID3D11DeviceContext1_iface, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_context_AddRef(ID3D11VideoContext *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_AddRef(&context->ID3D11DeviceContext1_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_context_Release(ID3D11VideoContext *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_Release(&context->ID3D11DeviceContext1_iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_GetDevice(ID3D11VideoContext *iface, ID3D11Device **device)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_GetDevice(&context->ID3D11DeviceContext1_iface, device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_GetPrivateData(
//         ID3D11VideoContext *iface, REFGUID guid, UINT *size, void *data)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_GetPrivateData(&context->ID3D11DeviceContext1_iface, guid, size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_SetPrivateData(
//         ID3D11VideoContext *iface, REFGUID guid, UINT size, const void *data)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_SetPrivateData(&context->ID3D11DeviceContext1_iface, guid, size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_SetPrivateDataInterface(
//         ID3D11VideoContext *iface, REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11VideoContext(iface);
//
//     return d3d11_device_context_SetPrivateDataInterface(&context->ID3D11DeviceContext1_iface, guid, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_GetDecoderBuffer(ID3D11VideoContext *iface,
//         ID3D11VideoDecoder *decoder, D3D11_VIDEO_DECODER_BUFFER_TYPE type, UINT *size, void **buffer)
// {
//     FIXME("iface %p, decoder %p, type %#x, size %p, buffer %p, stub!\n", iface, decoder, type, size, buffer);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_ReleaseDecoderBuffer(ID3D11VideoContext *iface,
//         ID3D11VideoDecoder *decoder, D3D11_VIDEO_DECODER_BUFFER_TYPE type)
// {
//     FIXME("iface %p, decoder %p, type %#x, stub!\n", iface, decoder, type);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_DecoderBeginFrame(ID3D11VideoContext *iface,
//         ID3D11VideoDecoder *decoder, ID3D11VideoDecoderOutputView *view, UINT key_size, const void *key)
// {
//     FIXME("iface %p, decoder %p, view %p, key_size %u, key %p, stub!\n", iface, decoder, view, key_size, key);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_DecoderEndFrame(
//         ID3D11VideoContext *iface, ID3D11VideoDecoder *decoder)
// {
//     FIXME("iface %p, decoder %p, stub!\n", iface, decoder);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_SubmitDecoderBuffers(ID3D11VideoContext *iface,
//         ID3D11VideoDecoder *decoder, UINT count, const D3D11_VIDEO_DECODER_BUFFER_DESC *buffers)
// {
//     FIXME("iface %p, decoder %p, count %u, buffers %p, stub!\n", iface, decoder, count, buffers);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_DecoderExtension(ID3D11VideoContext *iface,
//         ID3D11VideoDecoder *decoder, const D3D11_VIDEO_DECODER_EXTENSION *extension)
// {
//     FIXME("iface %p, decoder %p, extension %p, stub!\n", iface, decoder, extension);
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputTargetRect(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL enable, const RECT *rect)
// {
//     FIXME("iface %p, processor %p, enable %d, rect %s, stub!\n", iface, processor, enable, wine_dbgstr_rect(rect));
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputBackgroundColor(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL yuv, const D3D11_VIDEO_COLOR *color)
// {
//     FIXME("iface %p, processor %p, yuv %d, color {%.8e, %.8e, %.8e, %.8e}, stub!\n",
//             iface, processor, yuv, color->u.RGBA.R, color->u.RGBA.G, color->u.RGBA.B, color->u.RGBA.A);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputColorSpace(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *space)
// {
//     FIXME("iface %p, processor %p, space %p, stub!\n", iface, processor, space);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputAlphaFillMode(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE mode, UINT stream_idx)
// {
//     FIXME("iface %p, processor %p, mode %#x, stream_idx %u, stub!\n", iface, processor, mode, stream_idx);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputConstriction(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL enable, SIZE size)
// {
//     FIXME("iface %p, processor %p, enable %d, size (%lux%lu), stub!\n", iface, processor, enable, size.cx, size.cy);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputStereoMode(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL enable)
// {
//     FIXME("iface %p, processor %p, enable %d, stub!\n", iface, processor, enable);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetOutputExtension(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, const GUID *guid, UINT size, void *data)
// {
//     FIXME("iface %p, processor %p, guid %s, size %u, data %p, stub!\n",
//             iface, processor, debugstr_guid(guid), size, data);
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputTargetRect(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL *enabled, RECT *rect)
// {
//     FIXME("iface %p, processor %p, enabled %p, rect %p, stub!\n", iface, processor, enabled, rect);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputBackgroundColor(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL *yuv, D3D11_VIDEO_COLOR *color)
// {
//     FIXME("iface %p, processor %p, yuv %p, color %p, stub!\n", iface, processor, yuv, color);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputColorSpace(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, D3D11_VIDEO_PROCESSOR_COLOR_SPACE *space)
// {
//     FIXME("iface %p, processor %p, space %p, stub!\n", iface, processor, space);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputAlphaFillMode(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE *mode, UINT *stream_idx)
// {
//     FIXME("iface %p, processor %p, mode %p, stream_idx %p, stub!\n", iface, processor, mode, stream_idx);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputConstriction(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL *enabled, SIZE *size)
// {
//     FIXME("iface %p, processor %p, enabled %p, size %p, stub!\n", iface, processor, enabled, size);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputStereoMode(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, BOOL *enabled)
// {
//     FIXME("iface %p, processor %p, enabled %p, stub!\n", iface, processor, enabled);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetOutputExtension(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, const GUID *guid, UINT size, void *data)
// {
//     FIXME("iface %p, processor %p, guid %s, size %u, data %p, stub!\n",
//             iface, processor, debugstr_guid(guid), size, data);
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamFrameFormat(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, D3D11_VIDEO_FRAME_FORMAT format)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, format %#x, stub!\n", iface, processor, stream_idx, format);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamColorSpace(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *space)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, space %p, stub!\n", iface, processor, stream_idx, space);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamOutputRate(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx,
//         D3D11_VIDEO_PROCESSOR_OUTPUT_RATE rate, BOOL repeat, const DXGI_RATIONAL *custom_rate)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, rate %#x, repeat %d, custom_rate %u/%u, stub!\n",
//             iface, processor, stream_idx, rate, repeat, custom_rate->Numerator, custom_rate->Denominator);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamSourceRect(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable, const RECT *rect)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, rect %s, stub!\n",
//             iface, processor, stream_idx, enable, wine_dbgstr_rect(rect));
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamDestRect(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable, const RECT *rect)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, rect %s, stub!\n",
//             iface, processor, stream_idx, enable, wine_dbgstr_rect(rect));
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamAlpha(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable, float alpha)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, alpha %.8e, stub!\n",
//             iface, processor, stream_idx, enable, alpha);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamPalette(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, UINT entry_count, const UINT *entries)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, entry_count %u, entries %p, stub!\n",
//             iface, processor, stream_idx, entry_count, entries);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamPixelAspectRatio(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx,
//         BOOL enable, const DXGI_RATIONAL *src_ratio, const DXGI_RATIONAL *dst_ratio)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, src_ratio %u/%u, dst_ratio %u/%u stub!\n",
//             iface, processor, stream_idx, enable, src_ratio->Numerator, src_ratio->Denominator,
//             dst_ratio->Numerator, dst_ratio->Denominator);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamLumaKey(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable, float lower, float upper)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, lower %.8e, upper %.8e, stub!\n",
//             iface, processor, stream_idx, enable, lower, upper);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamStereoFormat(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable, D3D11_VIDEO_PROCESSOR_STEREO_FORMAT format,
//         BOOL left_view_frame0, BOOL base_view_frame0, D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE flip_mode, int mono_offset)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, format %#x,"
//             " left_view_frame0 %d, base_view_frame0 %d, flip_mode %#x, mono_offset %d, stub!\n",
//             iface, processor, stream_idx, enable, format, left_view_frame0, base_view_frame0, flip_mode, mono_offset);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamAutoProcessingMode(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, stub!\n", iface, processor, stream_idx, enable);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamFilter(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, D3D11_VIDEO_PROCESSOR_FILTER filter, BOOL enable, int level)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, filter %#x, enable %d, level %d, stub!\n",
//             iface, processor, stream_idx, filter, enable, level);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamExtension(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, const GUID *guid, UINT size, void *data)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, guid %s, size %u, data %p, stub!\n",
//             iface, processor, stream_idx, debugstr_guid(guid), size, data);
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamFrameFormat(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, D3D11_VIDEO_FRAME_FORMAT *format)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, format %p, stub!\n", iface, processor, stream_idx, format);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamColorSpace(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, D3D11_VIDEO_PROCESSOR_COLOR_SPACE *space)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, space %p, stub!\n", iface, processor, stream_idx, space);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamOutputRate(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx,
//         D3D11_VIDEO_PROCESSOR_OUTPUT_RATE *rate, BOOL *repeat, DXGI_RATIONAL *custom_rate)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, rate %p, repeat %p, custom_rate %p, stub!\n",
//             iface, processor, stream_idx, rate, repeat, custom_rate);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamSourceRect(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enabled, RECT *rect)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, rect %p, stub!\n",
//             iface, processor, stream_idx, enabled, rect);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamDestRect(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enabled, RECT *rect)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, rect %p, stub!\n",
//             iface, processor, stream_idx, enabled, rect);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamAlpha(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enabled, float *alpha)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, alpha %p, stub!\n",
//             iface, processor, stream_idx, enabled, alpha);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamPalette(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, UINT count, UINT *entries)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, count %u, entries %p, stub!\n",
//             iface, processor, stream_idx, count, entries);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamPixelAspectRatio(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx,
//         BOOL *enabled, DXGI_RATIONAL *src_ratio, DXGI_RATIONAL *dst_ratio)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, src_ratio %p, dst_ratio %p, stub!\n",
//             iface, processor, stream_idx, enabled, src_ratio, dst_ratio);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamLumaKey(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enabled, float *lower, float *upper)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, lower %p, upper %p, stub!\n",
//             iface, processor, stream_idx, enabled, lower, upper);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamStereoFormat(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enabled,
//         D3D11_VIDEO_PROCESSOR_STEREO_FORMAT *format, BOOL *left_view_frame0,
//         BOOL *base_view_frame0, D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE *flip_mode, int *mono_offset)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, format %p, left_view_frame0 %p,"
//             " base_view_frame0 %p flip_mode %p, mono_offset %p, stub!\n",
//             iface, processor, stream_idx, enabled, format, left_view_frame0, base_view_frame0, flip_mode, mono_offset);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamAutoProcessingMode(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enabled)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enabled %p, stub!\n", iface, processor, stream_idx, enabled);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamFilter(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, UINT stream_idx,
//         D3D11_VIDEO_PROCESSOR_FILTER filter, BOOL *enabled, int *level)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, filter %#x, enabled %p, level %p, stub!\n",
//             iface, processor, stream_idx, filter, enabled, level);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamExtension(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, const GUID *guid, UINT size, void *data)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, guid %s, size %u, data %p, stub!\n",
//             iface, processor, stream_idx, debugstr_guid(guid), size, data);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_VideoProcessorBlt(
//         ID3D11VideoContext *iface, ID3D11VideoProcessor *processor, ID3D11VideoProcessorOutputView *view,
//         UINT frame_idx, UINT stream_count, const D3D11_VIDEO_PROCESSOR_STREAM *streams)
// {
//     FIXME("iface %p, processor %p, view %p, frame_idx %u, stream_count %u, streams %p, stub!\n",
//             iface, processor, view, frame_idx, stream_count, streams);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_NegotiateCryptoSessionKeyExchange(
//         ID3D11VideoContext *iface, ID3D11CryptoSession *session, UINT size, void *data)
// {
//     FIXME("iface %p, session %p, size %u, data %p, stub!\n", iface, session, size, data);
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_EncryptionBlt(
//         ID3D11VideoContext *iface, ID3D11CryptoSession *session,
//         ID3D11Texture2D *src_surface, ID3D11Texture2D *dst_surface, UINT iv_size, void *iv)
// {
//     FIXME("iface %p, session %p, src_surface %p, dst_surface %p, iv_size %u, iv %p, stub!\n",
//             iface, session, src_surface, dst_surface, iv_size, iv);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_DecryptionBlt(ID3D11VideoContext *iface,
//         ID3D11CryptoSession *session, ID3D11Texture2D *src_surface, ID3D11Texture2D *dst_surface,
//         D3D11_ENCRYPTED_BLOCK_INFO *block_info, UINT key_size, const void *key, UINT iv_size, void *iv)
// {
//     FIXME("iface %p, session %p, src_surface %p, dst_surface %p, block_info %p,"
//             " key_size %u, key %p, iv_size %u, iv %p, stub!\n",
//             iface, session, src_surface, dst_surface, block_info, key_size, key, iv_size, iv);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_StartSessionKeyRefresh(ID3D11VideoContext *iface,
//         ID3D11CryptoSession *session, UINT random_number_size, void *random_number)
// {
//     FIXME("iface %p, session %p, random_number_size %u, random_number %p, stub!\n",
//             iface, session, random_number_size, random_number);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_FinishSessionKeyRefresh(
//         ID3D11VideoContext *iface, ID3D11CryptoSession *session)
// {
//     FIXME("iface %p, session %p, stub!\n", iface, session);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_GetEncryptionBltKey(
//         ID3D11VideoContext *iface, ID3D11CryptoSession *session, UINT size, void *key)
// {
//     FIXME("iface %p, session %p, size %u, key %p, stub!\n", iface, session, size, key);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_NegotiateAuthenticatedChannelKeyExchange(
//         ID3D11VideoContext *iface, ID3D11AuthenticatedChannel *channel, UINT size, void *data)
// {
//     FIXME("iface %p, channel %p, size %u, data %p, stub!\n", iface, channel, size, data);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_QueryAuthenticatedChannel(ID3D11VideoContext *iface,
//         ID3D11AuthenticatedChannel *channel, UINT input_size, const void *input, UINT output_size, void *output)
// {
//     FIXME("iface %p, channel %p, input_size %u, input %p, output_size %u, output %p stub!\n",
//             iface, channel, input_size, input, output_size, output);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_context_ConfigureAuthenticatedChannel(
//         ID3D11VideoContext *iface, ID3D11AuthenticatedChannel *channel,
//         UINT input_size, const void *input, D3D11_AUTHENTICATED_CONFIGURE_OUTPUT *output)
// {
//     FIXME("iface %p, channel %p, input_size %u, input %p, output %p, stub!\n",
//             iface, channel, input_size, input, output);
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorSetStreamRotation(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL enable, D3D11_VIDEO_PROCESSOR_ROTATION rotation)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %d, rotation %#x, stub!\n",
//             iface, processor, stream_idx, enable, rotation);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_context_VideoProcessorGetStreamRotation(ID3D11VideoContext *iface,
//         ID3D11VideoProcessor *processor, UINT stream_idx, BOOL *enable, D3D11_VIDEO_PROCESSOR_ROTATION *rotation)
// {
//     FIXME("iface %p, processor %p, stream_idx %u, enable %p, rotation %p, stub!\n",
//             iface, processor, stream_idx, enable, rotation);
// }
//
// static const ID3D11VideoContextVtbl d3d11_video_context_vtbl =
// {
//     d3d11_video_context_QueryInterface,
//     d3d11_video_context_AddRef,
//     d3d11_video_context_Release,
//     d3d11_video_context_GetDevice,
//     d3d11_video_context_GetPrivateData,
//     d3d11_video_context_SetPrivateData,
//     d3d11_video_context_SetPrivateDataInterface,
//     d3d11_video_context_GetDecoderBuffer,
//     d3d11_video_context_ReleaseDecoderBuffer,
//     d3d11_video_context_DecoderBeginFrame,
//     d3d11_video_context_DecoderEndFrame,
//     d3d11_video_context_SubmitDecoderBuffers,
//     d3d11_video_context_DecoderExtension,
//     d3d11_video_context_VideoProcessorSetOutputTargetRect,
//     d3d11_video_context_VideoProcessorSetOutputBackgroundColor,
//     d3d11_video_context_VideoProcessorSetOutputColorSpace,
//     d3d11_video_context_VideoProcessorSetOutputAlphaFillMode,
//     d3d11_video_context_VideoProcessorSetOutputConstriction,
//     d3d11_video_context_VideoProcessorSetOutputStereoMode,
//     d3d11_video_context_VideoProcessorSetOutputExtension,
//     d3d11_video_context_VideoProcessorGetOutputTargetRect,
//     d3d11_video_context_VideoProcessorGetOutputBackgroundColor,
//     d3d11_video_context_VideoProcessorGetOutputColorSpace,
//     d3d11_video_context_VideoProcessorGetOutputAlphaFillMode,
//     d3d11_video_context_VideoProcessorGetOutputConstriction,
//     d3d11_video_context_VideoProcessorGetOutputStereoMode,
//     d3d11_video_context_VideoProcessorGetOutputExtension,
//     d3d11_video_context_VideoProcessorSetStreamFrameFormat,
//     d3d11_video_context_VideoProcessorSetStreamColorSpace,
//     d3d11_video_context_VideoProcessorSetStreamOutputRate,
//     d3d11_video_context_VideoProcessorSetStreamSourceRect,
//     d3d11_video_context_VideoProcessorSetStreamDestRect,
//     d3d11_video_context_VideoProcessorSetStreamAlpha,
//     d3d11_video_context_VideoProcessorSetStreamPalette,
//     d3d11_video_context_VideoProcessorSetStreamPixelAspectRatio,
//     d3d11_video_context_VideoProcessorSetStreamLumaKey,
//     d3d11_video_context_VideoProcessorSetStreamStereoFormat,
//     d3d11_video_context_VideoProcessorSetStreamAutoProcessingMode,
//     d3d11_video_context_VideoProcessorSetStreamFilter,
//     d3d11_video_context_VideoProcessorSetStreamExtension,
//     d3d11_video_context_VideoProcessorGetStreamFrameFormat,
//     d3d11_video_context_VideoProcessorGetStreamColorSpace,
//     d3d11_video_context_VideoProcessorGetStreamOutputRate,
//     d3d11_video_context_VideoProcessorGetStreamSourceRect,
//     d3d11_video_context_VideoProcessorGetStreamDestRect,
//     d3d11_video_context_VideoProcessorGetStreamAlpha,
//     d3d11_video_context_VideoProcessorGetStreamPalette,
//     d3d11_video_context_VideoProcessorGetStreamPixelAspectRatio,
//     d3d11_video_context_VideoProcessorGetStreamLumaKey,
//     d3d11_video_context_VideoProcessorGetStreamStereoFormat,
//     d3d11_video_context_VideoProcessorGetStreamAutoProcessingMode,
//     d3d11_video_context_VideoProcessorGetStreamFilter,
//     d3d11_video_context_VideoProcessorGetStreamExtension,
//     d3d11_video_context_VideoProcessorBlt,
//     d3d11_video_context_NegotiateCryptoSessionKeyExchange,
//     d3d11_video_context_EncryptionBlt,
//     d3d11_video_context_DecryptionBlt,
//     d3d11_video_context_StartSessionKeyRefresh,
//     d3d11_video_context_FinishSessionKeyRefresh,
//     d3d11_video_context_GetEncryptionBltKey,
//     d3d11_video_context_NegotiateAuthenticatedChannelKeyExchange,
//     d3d11_video_context_QueryAuthenticatedChannel,
//     d3d11_video_context_ConfigureAuthenticatedChannel,
//     d3d11_video_context_VideoProcessorSetStreamRotation,
//     d3d11_video_context_VideoProcessorGetStreamRotation,
// };
//
// /* ID3D11Multithread methods */
//
// static inline struct d3d11_device_context *impl_from_ID3D11Multithread(ID3D11Multithread *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_device_context, ID3D11Multithread_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_multithread_QueryInterface(ID3D11Multithread *iface,
//         REFIID iid, void **out)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11Multithread(iface);
//
//     TRACE("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
//
//     return d3d11_device_context_QueryInterface(&context->ID3D11DeviceContext1_iface, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_multithread_AddRef(ID3D11Multithread *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11Multithread(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_device_context_AddRef(&context->ID3D11DeviceContext1_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_multithread_Release(ID3D11Multithread *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3D11Multithread(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_device_context_Release(&context->ID3D11DeviceContext1_iface);
// }
//
// static void STDMETHODCALLTYPE d3d11_multithread_Enter(ID3D11Multithread *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     wined3d_mutex_lock();
// }
//
// static void STDMETHODCALLTYPE d3d11_multithread_Leave(ID3D11Multithread *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     wined3d_mutex_unlock();
// }
//
// static BOOL STDMETHODCALLTYPE d3d11_multithread_SetMultithreadProtected(
//         ID3D11Multithread *iface, BOOL enable)
// {
//     FIXME("iface %p, enable %#x stub!\n", iface, enable);
//
//     return TRUE;
// }
//
// static BOOL STDMETHODCALLTYPE d3d11_multithread_GetMultithreadProtected(ID3D11Multithread *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return TRUE;
// }
//
// static const struct ID3D11MultithreadVtbl d3d11_multithread_vtbl =
// {
//     d3d11_multithread_QueryInterface,
//     d3d11_multithread_AddRef,
//     d3d11_multithread_Release,
//     d3d11_multithread_Enter,
//     d3d11_multithread_Leave,
//     d3d11_multithread_SetMultithreadProtected,
//     d3d11_multithread_GetMultithreadProtected,
// };
//
// /* ID3DUserDefinedAnnotation methods */
//
// static inline struct d3d11_device_context *impl_from_ID3DUserDefinedAnnotation(ID3DUserDefinedAnnotation *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_device_context, ID3DUserDefinedAnnotation_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_user_defined_annotation_QueryInterface(ID3DUserDefinedAnnotation *iface,
//         REFIID iid, void **out)
// {
//     struct d3d11_device_context *context = impl_from_ID3DUserDefinedAnnotation(iface);
//
//     TRACE("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
//
//     return d3d11_device_context_QueryInterface(&context->ID3D11DeviceContext1_iface, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_user_defined_annotation_AddRef(ID3DUserDefinedAnnotation *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3DUserDefinedAnnotation(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_device_context_AddRef(&context->ID3D11DeviceContext1_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_user_defined_annotation_Release(ID3DUserDefinedAnnotation *iface)
// {
//     struct d3d11_device_context *context = impl_from_ID3DUserDefinedAnnotation(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_device_context_Release(&context->ID3D11DeviceContext1_iface);
// }
//
// static int STDMETHODCALLTYPE d3d11_user_defined_annotation_BeginEvent(ID3DUserDefinedAnnotation *iface,
//         const WCHAR *name)
// {
//     TRACE("iface %p, name %s.\n", iface, debugstr_w(name));
//
//     return -1;
// }
//
// static int STDMETHODCALLTYPE d3d11_user_defined_annotation_EndEvent(ID3DUserDefinedAnnotation *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     return -1;
// }
//
// static void STDMETHODCALLTYPE d3d11_user_defined_annotation_SetMarker(ID3DUserDefinedAnnotation *iface,
//         const WCHAR *name)
// {
//     TRACE("iface %p, name %s.\n", iface, debugstr_w(name));
// }
//
// static BOOL STDMETHODCALLTYPE d3d11_user_defined_annotation_GetStatus(ID3DUserDefinedAnnotation *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     return FALSE;
// }
//
// static const struct ID3DUserDefinedAnnotationVtbl d3d11_user_defined_annotation_vtbl =
// {
//     d3d11_user_defined_annotation_QueryInterface,
//     d3d11_user_defined_annotation_AddRef,
//     d3d11_user_defined_annotation_Release,
//     d3d11_user_defined_annotation_BeginEvent,
//     d3d11_user_defined_annotation_EndEvent,
//     d3d11_user_defined_annotation_SetMarker,
//     d3d11_user_defined_annotation_GetStatus,
// };
//
// static void d3d11_device_context_init(struct d3d11_device_context *context, struct d3d_device *device,
//         D3D11_DEVICE_CONTEXT_TYPE type)
// {
//     context->ID3D11DeviceContext1_iface.lpVtbl = &d3d11_device_context_vtbl;
//     context->ID3D11Multithread_iface.lpVtbl = &d3d11_multithread_vtbl;
//     context->ID3D11VideoContext_iface.lpVtbl = &d3d11_video_context_vtbl;
//     context->ID3DUserDefinedAnnotation_iface.lpVtbl = &d3d11_user_defined_annotation_vtbl;
//     context->refcount = 1;
//     context->type = type;
//
//     context->device = device;
//     ID3D11Device2_AddRef(&device->ID3D11Device2_iface);
//
//     wined3d_private_store_init(&context->private_store);
// }
//
// /* ID3D11Device methods */
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_QueryInterface(ID3D11Device2 *iface, REFIID iid, void **out)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     return IUnknown_QueryInterface(device->outer_unk, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_device_AddRef(ID3D11Device2 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     return IUnknown_AddRef(device->outer_unk);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_device_Release(ID3D11Device2 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     return IUnknown_Release(device->outer_unk);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateBuffer(ID3D11Device2 *iface, const D3D11_BUFFER_DESC *desc,
//         const D3D11_SUBRESOURCE_DATA *data, ID3D11Buffer **buffer)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_buffer *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, buffer %p.\n", iface, desc, data, buffer);
//
//     if (FAILED(hr = d3d_buffer_create(device, desc, data, &object)))
//         return hr;
//
//     *buffer = &object->ID3D11Buffer_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateTexture1D(ID3D11Device2 *iface,
//         const D3D11_TEXTURE1D_DESC *desc, const D3D11_SUBRESOURCE_DATA *data, ID3D11Texture1D **texture)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_texture1d *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, texture %p.\n", iface, desc, data, texture);
//
//     if (FAILED(hr = d3d_texture1d_create(device, desc, data, &object)))
//         return hr;
//
//     *texture = &object->ID3D11Texture1D_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateTexture2D(ID3D11Device2 *iface,
//         const D3D11_TEXTURE2D_DESC *desc, const D3D11_SUBRESOURCE_DATA *data, ID3D11Texture2D **texture)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_texture2d *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, texture %p.\n", iface, desc, data, texture);
//
//     if (FAILED(hr = d3d_texture2d_create(device, desc, NULL, data, &object)))
//         return hr;
//
//     *texture = &object->ID3D11Texture2D_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateTexture3D(ID3D11Device2 *iface,
//         const D3D11_TEXTURE3D_DESC *desc, const D3D11_SUBRESOURCE_DATA *data, ID3D11Texture3D **texture)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_texture3d *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, texture %p.\n", iface, desc, data, texture);
//
//     if (FAILED(hr = d3d_texture3d_create(device, desc, data, &object)))
//         return hr;
//
//     *texture = &object->ID3D11Texture3D_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateShaderResourceView(ID3D11Device2 *iface,
//         ID3D11Resource *resource, const D3D11_SHADER_RESOURCE_VIEW_DESC *desc, ID3D11ShaderResourceView **view)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_shader_resource_view *object;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (!resource)
//         return E_INVALIDARG;
//
//     if (FAILED(hr = d3d_shader_resource_view_create(device, resource, desc, &object)))
//         return hr;
//
//     *view = &object->ID3D11ShaderResourceView_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateUnorderedAccessView(ID3D11Device2 *iface,
//         ID3D11Resource *resource, const D3D11_UNORDERED_ACCESS_VIEW_DESC *desc, ID3D11UnorderedAccessView **view)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_unordered_access_view *object;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (FAILED(hr = d3d11_unordered_access_view_create(device, resource, desc, &object)))
//         return hr;
//
//     *view = &object->ID3D11UnorderedAccessView_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateRenderTargetView(ID3D11Device2 *iface,
//         ID3D11Resource *resource, const D3D11_RENDER_TARGET_VIEW_DESC *desc, ID3D11RenderTargetView **view)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_rendertarget_view *object;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (!resource)
//         return E_INVALIDARG;
//
//     if (FAILED(hr = d3d_rendertarget_view_create(device, resource, desc, &object)))
//         return hr;
//
//     *view = &object->ID3D11RenderTargetView_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDepthStencilView(ID3D11Device2 *iface,
//         ID3D11Resource *resource, const D3D11_DEPTH_STENCIL_VIEW_DESC *desc, ID3D11DepthStencilView **view)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_depthstencil_view *object;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (FAILED(hr = d3d_depthstencil_view_create(device, resource, desc, &object)))
//         return hr;
//
//     *view = &object->ID3D11DepthStencilView_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateInputLayout(ID3D11Device2 *iface,
//         const D3D11_INPUT_ELEMENT_DESC *element_descs, UINT element_count, const void *shader_byte_code,
//         SIZE_T shader_byte_code_length, ID3D11InputLayout **input_layout)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_input_layout *object;
//     HRESULT hr;
//
//     TRACE("iface %p, element_descs %p, element_count %u, shader_byte_code %p, shader_byte_code_length %Iu, "
//             "input_layout %p.\n", iface, element_descs, element_count, shader_byte_code,
//             shader_byte_code_length, input_layout);
//
//     if (FAILED(hr = d3d_input_layout_create(device, element_descs, element_count,
//             shader_byte_code, shader_byte_code_length, &object)))
//         return hr;
//
//     *input_layout = &object->ID3D11InputLayout_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateVertexShader(ID3D11Device2 *iface, const void *byte_code,
//         SIZE_T byte_code_length, ID3D11ClassLinkage *class_linkage, ID3D11VertexShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_vertex_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d_vertex_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D11VertexShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateGeometryShader(ID3D11Device2 *iface, const void *byte_code,
//         SIZE_T byte_code_length, ID3D11ClassLinkage *class_linkage, ID3D11GeometryShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_geometry_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d_geometry_shader_create(device, byte_code, byte_code_length,
//             NULL, 0, NULL, 0, 0, &object)))
//         return hr;
//
//     *shader = &object->ID3D11GeometryShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateGeometryShaderWithStreamOutput(ID3D11Device2 *iface,
//         const void *byte_code, SIZE_T byte_code_length, const D3D11_SO_DECLARATION_ENTRY *so_entries,
//         UINT entry_count, const UINT *buffer_strides, UINT strides_count, UINT rasterizer_stream,
//         ID3D11ClassLinkage *class_linkage, ID3D11GeometryShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_geometry_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, so_entries %p, entry_count %u, "
//             "buffer_strides %p, strides_count %u, rasterizer_stream %u, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, so_entries, entry_count, buffer_strides, strides_count,
//             rasterizer_stream, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d_geometry_shader_create(device, byte_code, byte_code_length,
//             so_entries, entry_count, buffer_strides, strides_count, rasterizer_stream, &object)))
//     {
//         return hr;
//     }
//
//     *shader = &object->ID3D11GeometryShader_iface;
//
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreatePixelShader(ID3D11Device2 *iface, const void *byte_code,
//         SIZE_T byte_code_length, ID3D11ClassLinkage *class_linkage, ID3D11PixelShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_pixel_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d_pixel_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D11PixelShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateHullShader(ID3D11Device2 *iface, const void *byte_code,
//         SIZE_T byte_code_length, ID3D11ClassLinkage *class_linkage, ID3D11HullShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_hull_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d11_hull_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D11HullShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDomainShader(ID3D11Device2 *iface, const void *byte_code,
//         SIZE_T byte_code_length, ID3D11ClassLinkage *class_linkage, ID3D11DomainShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_domain_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d11_domain_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D11DomainShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateComputeShader(ID3D11Device2 *iface, const void *byte_code,
//         SIZE_T byte_code_length, ID3D11ClassLinkage *class_linkage, ID3D11ComputeShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_compute_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, class_linkage %p, shader %p.\n",
//             iface, byte_code, byte_code_length, class_linkage, shader);
//
//     *shader = NULL;
//
//     if (class_linkage)
//         FIXME("Class linkage is not implemented yet.\n");
//
//     if (FAILED(hr = d3d11_compute_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D11ComputeShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateClassLinkage(ID3D11Device2 *iface,
//         ID3D11ClassLinkage **class_linkage)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_class_linkage *object;
//     HRESULT hr;
//
//     TRACE("iface %p, class_linkage %p.\n", iface, class_linkage);
//
//     if (FAILED(hr = d3d11_class_linkage_create(device, &object)))
//         return hr;
//
//     *class_linkage = &object->ID3D11ClassLinkage_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateBlendState1(ID3D11Device2 *iface,
//         const D3D11_BLEND_DESC1 *desc, ID3D11BlendState1 **state)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_blend_state *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, state %p.\n", iface, desc, state);
//
//     if (FAILED(hr = d3d_blend_state_create(device, desc, &object)))
//         return hr;
//
//     *state = &object->ID3D11BlendState1_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateBlendState(ID3D11Device2 *iface,
//         const D3D11_BLEND_DESC *desc, ID3D11BlendState **blend_state)
// {
//     D3D11_BLEND_DESC1 d3d11_1_desc;
//     unsigned int i;
//
//     TRACE("iface %p, desc %p, blend_state %p.\n", iface, desc, blend_state);
//
//     if (!desc)
//         return E_INVALIDARG;
//
//     d3d11_1_desc.AlphaToCoverageEnable = desc->AlphaToCoverageEnable;
//     d3d11_1_desc.IndependentBlendEnable = desc->IndependentBlendEnable;
//     for (i = 0; i < D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT; ++i)
//     {
//         d3d11_1_desc.RenderTarget[i].BlendEnable = desc->RenderTarget[i].BlendEnable;
//         d3d11_1_desc.RenderTarget[i].LogicOpEnable = FALSE;
//         d3d11_1_desc.RenderTarget[i].SrcBlend = desc->RenderTarget[i].SrcBlend;
//         d3d11_1_desc.RenderTarget[i].DestBlend = desc->RenderTarget[i].DestBlend;
//         d3d11_1_desc.RenderTarget[i].BlendOp = desc->RenderTarget[i].BlendOp;
//         d3d11_1_desc.RenderTarget[i].SrcBlendAlpha = desc->RenderTarget[i].SrcBlendAlpha;
//         d3d11_1_desc.RenderTarget[i].DestBlendAlpha = desc->RenderTarget[i].DestBlendAlpha;
//         d3d11_1_desc.RenderTarget[i].BlendOpAlpha = desc->RenderTarget[i].BlendOpAlpha;
//         d3d11_1_desc.RenderTarget[i].LogicOp = D3D11_LOGIC_OP_COPY;
//         d3d11_1_desc.RenderTarget[i].RenderTargetWriteMask = desc->RenderTarget[i].RenderTargetWriteMask;
//     }
//
//     return d3d11_device_CreateBlendState1(iface, &d3d11_1_desc, (ID3D11BlendState1 **)blend_state);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDepthStencilState(ID3D11Device2 *iface,
//         const D3D11_DEPTH_STENCIL_DESC *desc, ID3D11DepthStencilState **depth_stencil_state)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_depthstencil_state *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, depth_stencil_state %p.\n", iface, desc, depth_stencil_state);
//
//     if (FAILED(hr = d3d_depthstencil_state_create(device, desc, &object)))
//         return hr;
//
//     *depth_stencil_state = &object->ID3D11DepthStencilState_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateRasterizerState(ID3D11Device2 *iface,
//         const D3D11_RASTERIZER_DESC *desc, ID3D11RasterizerState **rasterizer_state)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_rasterizer_state *object;
//     D3D11_RASTERIZER_DESC1 desc1;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, rasterizer_state %p.\n", iface, desc, rasterizer_state);
//
//     if (!desc)
//         return E_INVALIDARG;
//
//     memcpy(&desc1, desc, sizeof(*desc));
//     desc1.ForcedSampleCount = 0;
//
//     if (FAILED(hr = d3d_rasterizer_state_create(device, &desc1, &object)))
//         return hr;
//
//     *rasterizer_state = (ID3D11RasterizerState *)&object->ID3D11RasterizerState1_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateSamplerState(ID3D11Device2 *iface,
//         const D3D11_SAMPLER_DESC *desc, ID3D11SamplerState **sampler_state)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_sampler_state *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, sampler_state %p.\n", iface, desc, sampler_state);
//
//     if (FAILED(hr = d3d_sampler_state_create(device, desc, &object)))
//         return hr;
//
//     *sampler_state = &object->ID3D11SamplerState_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateQuery(ID3D11Device2 *iface,
//         const D3D11_QUERY_DESC *desc, ID3D11Query **query)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_query *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, query %p.\n", iface, desc, query);
//
//     if (FAILED(hr = d3d_query_create(device, desc, FALSE, &object)))
//         return hr;
//
//     if (query)
//     {
//         *query = &object->ID3D11Query_iface;
//         return S_OK;
//     }
//
//     ID3D11Query_Release(&object->ID3D11Query_iface);
//     return S_FALSE;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreatePredicate(ID3D11Device2 *iface, const D3D11_QUERY_DESC *desc,
//         ID3D11Predicate **predicate)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_query *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, predicate %p.\n", iface, desc, predicate);
//
//     if (FAILED(hr = d3d_query_create(device, desc, TRUE, &object)))
//         return hr;
//
//     if (predicate)
//     {
//         *predicate = (ID3D11Predicate *)&object->ID3D11Query_iface;
//         return S_OK;
//     }
//
//     ID3D11Query_Release(&object->ID3D11Query_iface);
//     return S_FALSE;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateCounter(ID3D11Device2 *iface, const D3D11_COUNTER_DESC *desc,
//         ID3D11Counter **counter)
// {
//     FIXME("iface %p, desc %p, counter %p stub!\n", iface, desc, counter);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT d3d11_deferred_context_create(struct d3d_device *device,
//         UINT flags, struct d3d11_device_context **context)
// {
//     struct d3d11_device_context *object;
//     HRESULT hr;
//
//     if (flags)
//         FIXME("Ignoring flags %#x.\n", flags);
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//     d3d11_device_context_init(object, device, D3D11_DEVICE_CONTEXT_DEFERRED);
//
//     if (FAILED(hr = wined3d_deferred_context_create(device->wined3d_device, &object->wined3d_context)))
//     {
//         WARN("Failed to create wined3d deferred context, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created deferred context %p.\n", object);
//     *context = object;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDeferredContext(ID3D11Device2 *iface, UINT flags,
//         ID3D11DeviceContext **context)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_device_context *object;
//     HRESULT hr;
//
//     TRACE("iface %p, flags %#x, context %p.\n", iface, flags, context);
//
//     if (FAILED(hr = d3d11_deferred_context_create(device, flags, &object)))
//         return hr;
//
//     *context = (ID3D11DeviceContext *)&object->ID3D11DeviceContext1_iface;
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_OpenSharedResource(ID3D11Device2 *iface, HANDLE resource, REFIID iid,
//         void **out)
// {
//     FIXME("iface %p, resource %p, iid %s, out %p stub!\n", iface, resource, debugstr_guid(iid), out);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CheckFormatSupport(ID3D11Device2 *iface, DXGI_FORMAT format,
//         UINT *format_support)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct wined3d_device_creation_parameters params;
//     struct wined3d_adapter *wined3d_adapter;
//     enum wined3d_format_id wined3d_format;
//     D3D_FEATURE_LEVEL feature_level;
//     struct wined3d *wined3d;
//     unsigned int i;
//
//     static const struct
//     {
//         enum wined3d_resource_type rtype;
//         unsigned int bind_flags;
//         unsigned int usage;
//         D3D11_FORMAT_SUPPORT flag;
//     }
//     flag_mapping[] =
//     {
//         {WINED3D_RTYPE_BUFFER,     WINED3D_BIND_SHADER_RESOURCE, 0, D3D11_FORMAT_SUPPORT_BUFFER},
//         {WINED3D_RTYPE_BUFFER,     WINED3D_BIND_VERTEX_BUFFER,   0, D3D11_FORMAT_SUPPORT_IA_VERTEX_BUFFER},
//         {WINED3D_RTYPE_BUFFER,     WINED3D_BIND_INDEX_BUFFER,    0, D3D11_FORMAT_SUPPORT_IA_INDEX_BUFFER},
//         {WINED3D_RTYPE_TEXTURE_1D, WINED3D_BIND_SHADER_RESOURCE, 0, D3D11_FORMAT_SUPPORT_TEXTURE1D},
//         {WINED3D_RTYPE_TEXTURE_2D, WINED3D_BIND_SHADER_RESOURCE, 0, D3D11_FORMAT_SUPPORT_TEXTURE2D},
//         {WINED3D_RTYPE_TEXTURE_3D, WINED3D_BIND_SHADER_RESOURCE, 0, D3D11_FORMAT_SUPPORT_TEXTURE3D},
//         {WINED3D_RTYPE_NONE,       WINED3D_BIND_RENDER_TARGET,   0, D3D11_FORMAT_SUPPORT_RENDER_TARGET},
//         {WINED3D_RTYPE_NONE,       WINED3D_BIND_DEPTH_STENCIL,   0, D3D11_FORMAT_SUPPORT_DEPTH_STENCIL},
//         {WINED3D_RTYPE_NONE,       WINED3D_BIND_UNORDERED_ACCESS, 0, D3D11_FORMAT_SUPPORT_TYPED_UNORDERED_ACCESS_VIEW},
//         {WINED3D_RTYPE_TEXTURE_2D, WINED3D_BIND_SHADER_RESOURCE, WINED3DUSAGE_QUERY_WRAPANDMIP, D3D11_FORMAT_SUPPORT_MIP},
//         {WINED3D_RTYPE_TEXTURE_2D, WINED3D_BIND_SHADER_RESOURCE, WINED3DUSAGE_QUERY_GENMIPMAP, D3D11_FORMAT_SUPPORT_MIP_AUTOGEN},
//         {WINED3D_RTYPE_TEXTURE_2D, WINED3D_BIND_RENDER_TARGET, WINED3DUSAGE_QUERY_POSTPIXELSHADER_BLENDING, D3D11_FORMAT_SUPPORT_BLENDABLE},
//     };
//     HRESULT hr;
//
//     FIXME("iface %p, format %u, format_support %p partial-stub!\n", iface, format, format_support);
//
//     wined3d_format = wined3dformat_from_dxgi_format(format);
//     if (format && !wined3d_format)
//     {
//         WARN("Invalid format %#x.\n", format);
//         *format_support = 0;
//         return E_FAIL;
//     }
//
//     *format_support = 0;
//
//     wined3d_mutex_lock();
//     feature_level = device->state->feature_level;
//     wined3d = wined3d_device_get_wined3d(device->wined3d_device);
//     wined3d_device_get_creation_parameters(device->wined3d_device, &params);
//     wined3d_adapter = wined3d_get_adapter(wined3d, params.adapter_idx);
//     for (i = 0; i < ARRAY_SIZE(flag_mapping); ++i)
//     {
//         hr = wined3d_check_device_format(wined3d, wined3d_adapter, params.device_type,
//                 WINED3DFMT_UNKNOWN, flag_mapping[i].usage, flag_mapping[i].bind_flags, flag_mapping[i].rtype, wined3d_format);
//         if (hr == WINED3DERR_NOTAVAILABLE || hr == WINED3DOK_NOMIPGEN)
//             continue;
//         if (hr != WINED3D_OK)
//         {
//             WARN("Failed to check device format support, hr %#lx.\n", hr);
//             wined3d_mutex_unlock();
//             return E_FAIL;
//         }
//
//         *format_support |= flag_mapping[i].flag;
//     }
//     wined3d_mutex_unlock();
//
//     if (feature_level < D3D_FEATURE_LEVEL_10_0)
//         *format_support &= ~D3D11_FORMAT_SUPPORT_BUFFER;
//
//     if (*format_support & (D3D11_FORMAT_SUPPORT_TEXTURE1D
//             | D3D11_FORMAT_SUPPORT_TEXTURE2D | D3D11_FORMAT_SUPPORT_TEXTURE3D))
//     {
//         *format_support |= D3D11_FORMAT_SUPPORT_SHADER_LOAD;
//         *format_support |= D3D11_FORMAT_SUPPORT_SHADER_SAMPLE;
//         *format_support |= D3D11_FORMAT_SUPPORT_TEXTURECUBE;
//
//         if (feature_level >= D3D_FEATURE_LEVEL_10_1)
//             *format_support |= D3D11_FORMAT_SUPPORT_SHADER_GATHER;
//
//         if (*format_support & D3D11_FORMAT_SUPPORT_DEPTH_STENCIL)
//         {
//             if (feature_level >= D3D_FEATURE_LEVEL_10_0)
//                 *format_support |= D3D11_FORMAT_SUPPORT_SHADER_SAMPLE_COMPARISON;
//
//             if (feature_level >= D3D_FEATURE_LEVEL_10_1)
//                 *format_support |= D3D11_FORMAT_SUPPORT_SHADER_GATHER_COMPARISON;
//         }
//     }
//
//     /* d3d11 requires 4 and 8 sample counts support for formats reported to
//      * support multisample. */
//     if (wined3d_check_device_multisample_type(wined3d_adapter, params.device_type, wined3d_format,
//             TRUE, WINED3D_MULTISAMPLE_4_SAMPLES, NULL) == WINED3D_OK &&
//             wined3d_check_device_multisample_type(wined3d_adapter, params.device_type, wined3d_format,
//             TRUE, WINED3D_MULTISAMPLE_8_SAMPLES, NULL) == WINED3D_OK)
//     {
//         *format_support |= D3D11_FORMAT_SUPPORT_MULTISAMPLE_RESOLVE
//                 | D3D11_FORMAT_SUPPORT_MULTISAMPLE_RENDERTARGET
//                 | D3D11_FORMAT_SUPPORT_MULTISAMPLE_LOAD;
//     }
//
//     return *format_support ? S_OK : E_FAIL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CheckMultisampleQualityLevels(ID3D11Device2 *iface,
//         DXGI_FORMAT format, UINT sample_count, UINT *quality_level_count)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct wined3d_device_creation_parameters params;
//     struct wined3d_adapter *wined3d_adapter;
//     struct wined3d *wined3d;
//     HRESULT hr;
//
//     TRACE("iface %p, format %s, sample_count %u, quality_level_count %p.\n",
//             iface, debug_dxgi_format(format), sample_count, quality_level_count);
//
//     if (!quality_level_count)
//         return E_INVALIDARG;
//
//     *quality_level_count = 0;
//
//     if (!sample_count)
//         return E_FAIL;
//     if (sample_count == 1)
//     {
//         *quality_level_count = 1;
//         return S_OK;
//     }
//     if (sample_count > D3D11_MAX_MULTISAMPLE_SAMPLE_COUNT)
//         return E_FAIL;
//
//     wined3d_mutex_lock();
//     wined3d = wined3d_device_get_wined3d(device->wined3d_device);
//     wined3d_device_get_creation_parameters(device->wined3d_device, &params);
//     wined3d_adapter = wined3d_get_adapter(wined3d, params.adapter_idx);
//     hr = wined3d_check_device_multisample_type(wined3d_adapter, params.device_type,
//             wined3dformat_from_dxgi_format(format), TRUE, sample_count, quality_level_count);
//     wined3d_mutex_unlock();
//
//     if (hr == WINED3DERR_INVALIDCALL)
//         return E_INVALIDARG;
//     if (hr == WINED3DERR_NOTAVAILABLE)
//         return S_OK;
//     return hr;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_CheckCounterInfo(ID3D11Device2 *iface, D3D11_COUNTER_INFO *info)
// {
//     FIXME("iface %p, info %p stub!\n", iface, info);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CheckCounter(ID3D11Device2 *iface, const D3D11_COUNTER_DESC *desc,
//         D3D11_COUNTER_TYPE *type, UINT *active_counter_count, char *name, UINT *name_length,
//         char *units, UINT *units_length, char *description, UINT *description_length)
// {
//     FIXME("iface %p, desc %p, type %p, active_counter_count %p, name %p, name_length %p, "
//             "units %p, units_length %p, description %p, description_length %p stub!\n",
//             iface, desc, type, active_counter_count, name, name_length,
//             units, units_length, description, description_length);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CheckFeatureSupport(ID3D11Device2 *iface, D3D11_FEATURE feature,
//         void *feature_support_data, UINT feature_support_data_size)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct wined3d_caps wined3d_caps;
//     HRESULT hr;
//
//     TRACE("iface %p, feature %u, feature_support_data %p, feature_support_data_size %u.\n",
//             iface, feature, feature_support_data, feature_support_data_size);
//
//     switch (feature)
//     {
//         case D3D11_FEATURE_THREADING:
//         {
//             D3D11_FEATURE_DATA_THREADING *threading_data = feature_support_data;
//             if (feature_support_data_size != sizeof(*threading_data))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             /* We lie about the threading support to make Tomb Raider 2013 and
//              * Deus Ex: Human Revolution happy. */
//             FIXME("Returning fake threading support data.\n");
//             threading_data->DriverConcurrentCreates = TRUE;
//             threading_data->DriverCommandLists = TRUE;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_DOUBLES:
//         {
//             D3D11_FEATURE_DATA_DOUBLES *doubles_data = feature_support_data;
//             if (feature_support_data_size != sizeof(*doubles_data))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             wined3d_mutex_lock();
//             hr = wined3d_device_get_device_caps(device->wined3d_device, &wined3d_caps);
//             wined3d_mutex_unlock();
//             if (FAILED(hr))
//             {
//                 WARN("Failed to get device caps, hr %#lx.\n", hr);
//                 return hr;
//             }
//
//             doubles_data->DoublePrecisionFloatShaderOps = wined3d_caps.shader_double_precision;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_D3D9_OPTIONS:
//         {
//             D3D11_FEATURE_DATA_D3D9_OPTIONS *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             wined3d_mutex_lock();
//             hr = wined3d_device_get_device_caps(device->wined3d_device, &wined3d_caps);
//             wined3d_mutex_unlock();
//             if (FAILED(hr))
//             {
//                 WARN("Failed to get device caps, hr %#lx.\n", hr);
//                 return hr;
//             }
//
//             options->FullNonPow2TextureSupport = !(wined3d_caps.TextureCaps & WINED3DPTEXTURECAPS_POW2);
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS:
//         {
//             D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             wined3d_mutex_lock();
//             hr = wined3d_device_get_device_caps(device->wined3d_device, &wined3d_caps);
//             wined3d_mutex_unlock();
//             if (FAILED(hr))
//             {
//                 WARN("Failed to get device caps, hr %#lx.\n", hr);
//                 return hr;
//             }
//
//             options->ComputeShaders_Plus_RawAndStructuredBuffers_Via_Shader_4_x
//                     = wined3d_caps.max_feature_level >= WINED3D_FEATURE_LEVEL_11;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_D3D11_OPTIONS:
//         {
//             D3D11_FEATURE_DATA_D3D11_OPTIONS *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             FIXME("Returning fake Options support data.\n");
//             options->OutputMergerLogicOp = FALSE;
//             options->UAVOnlyRenderingForcedSampleCount = FALSE;
//             options->DiscardAPIsSeenByDriver = FALSE;
//             options->FlagsForUpdateAndCopySeenByDriver = FALSE;
//             options->ClearView = FALSE;
//             options->CopyWithOverlap = FALSE;
//             options->ConstantBufferPartialUpdate = TRUE;
//             options->ConstantBufferOffsetting = TRUE;
//             options->MapNoOverwriteOnDynamicConstantBuffer = TRUE;
//             options->MapNoOverwriteOnDynamicBufferSRV = TRUE;
//             options->MultisampleRTVWithForcedSampleCountOne = FALSE;
//             options->SAD4ShaderInstructions = FALSE;
//             options->ExtendedDoublesShaderInstructions = FALSE;
//             options->ExtendedResourceSharing = FALSE;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_D3D11_OPTIONS1:
//         {
//             D3D11_FEATURE_DATA_D3D11_OPTIONS1 *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             FIXME("Returning fake Options1 support data.\n");
//             options->TiledResourcesTier = D3D11_TILED_RESOURCES_NOT_SUPPORTED;
//             options->MinMaxFiltering = FALSE;
//             options->ClearViewAlsoSupportsDepthOnlyFormats = FALSE;
//             options->MapOnDefaultBuffers = FALSE;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_D3D11_OPTIONS2:
//         {
//             D3D11_FEATURE_DATA_D3D11_OPTIONS2 *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             wined3d_mutex_lock();
//             hr = wined3d_device_get_device_caps(device->wined3d_device, &wined3d_caps);
//             wined3d_mutex_unlock();
//             if (FAILED(hr))
//             {
//                 WARN("Failed to get device caps, hr %#lx.\n", hr);
//                 return hr;
//             }
//
//             options->PSSpecifiedStencilRefSupported = wined3d_caps.stencil_export;
//             options->TypedUAVLoadAdditionalFormats = FALSE;
//             options->ROVsSupported = FALSE;
//             options->ConservativeRasterizationTier = D3D11_CONSERVATIVE_RASTERIZATION_NOT_SUPPORTED;
//             options->TiledResourcesTier = D3D11_TILED_RESOURCES_NOT_SUPPORTED;
//             options->MapOnDefaultTextures = FALSE;
//             options->StandardSwizzle = FALSE;
//             options->UnifiedMemoryArchitecture = FALSE;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_D3D11_OPTIONS3:
//         {
//             D3D11_FEATURE_DATA_D3D11_OPTIONS3 *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             wined3d_mutex_lock();
//             hr = wined3d_device_get_device_caps(device->wined3d_device, &wined3d_caps);
//             wined3d_mutex_unlock();
//             if (FAILED(hr))
//             {
//                 WARN("Failed to get device caps, hr %#lx.\n", hr);
//                 return hr;
//             }
//
//             options->VPAndRTArrayIndexFromAnyShaderFeedingRasterizer
//                     = wined3d_caps.viewport_array_index_any_shader;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_ARCHITECTURE_INFO:
//         {
//             D3D11_FEATURE_DATA_ARCHITECTURE_INFO *options = feature_support_data;
//             if (feature_support_data_size != sizeof(*options))
//             {
//                 WARN("Invalid data size.\n");
//                 return E_INVALIDARG;
//             }
//
//             FIXME("Returning fake data architecture info.\n");
//             options->TileBasedDeferredRenderer = FALSE;
//             return S_OK;
//         }
//
//         case D3D11_FEATURE_FORMAT_SUPPORT:
//         {
//             D3D11_FEATURE_DATA_FORMAT_SUPPORT *data = feature_support_data;
//             if (feature_support_data_size != sizeof(*data))
//             {
//                 WARN("Invalid size %u for D3D11_FEATURE_FORMAT_SUPPORT.\n", feature_support_data_size);
//                 return E_INVALIDARG;
//             }
//
//             return d3d11_device_CheckFormatSupport(iface, data->InFormat, &data->OutFormatSupport);
//         }
//
//         default:
//             FIXME("Unhandled feature %#x.\n", feature);
//             return E_NOTIMPL;
//     }
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_GetPrivateData(ID3D11Device2 *iface, REFGUID guid,
//         UINT *data_size, void *data)
// {
//     IDXGIDevice *dxgi_device;
//     HRESULT hr;
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     if (FAILED(hr = ID3D11Device2_QueryInterface(iface, &IID_IDXGIDevice, (void **)&dxgi_device)))
//         return hr;
//     hr = IDXGIDevice_GetPrivateData(dxgi_device, guid, data_size, data);
//     IDXGIDevice_Release(dxgi_device);
//
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_SetPrivateData(ID3D11Device2 *iface, REFGUID guid,
//         UINT data_size, const void *data)
// {
//     IDXGIDevice *dxgi_device;
//     HRESULT hr;
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     if (FAILED(hr = ID3D11Device2_QueryInterface(iface, &IID_IDXGIDevice, (void **)&dxgi_device)))
//         return hr;
//     hr = IDXGIDevice_SetPrivateData(dxgi_device, guid, data_size, data);
//     IDXGIDevice_Release(dxgi_device);
//
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_SetPrivateDataInterface(ID3D11Device2 *iface, REFGUID guid,
//         const IUnknown *data)
// {
//     IDXGIDevice *dxgi_device;
//     HRESULT hr;
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     if (FAILED(hr = ID3D11Device2_QueryInterface(iface, &IID_IDXGIDevice, (void **)&dxgi_device)))
//         return hr;
//     hr = IDXGIDevice_SetPrivateDataInterface(dxgi_device, guid, data);
//     IDXGIDevice_Release(dxgi_device);
//
//     return hr;
// }
//
// static D3D_FEATURE_LEVEL STDMETHODCALLTYPE d3d11_device_GetFeatureLevel(ID3D11Device2 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return device->state->feature_level;
// }
//
// static UINT STDMETHODCALLTYPE d3d11_device_GetCreationFlags(ID3D11Device2 *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_GetDeviceRemovedReason(ID3D11Device2 *iface)
// {
//     WARN("iface %p stub!\n", iface);
//
//     return S_OK;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_GetImmediateContext(ID3D11Device2 *iface,
//         ID3D11DeviceContext **immediate_context)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//
//     TRACE("iface %p, immediate_context %p.\n", iface, immediate_context);
//
//     *immediate_context = (ID3D11DeviceContext *)&device->immediate_context.ID3D11DeviceContext1_iface;
//     ID3D11DeviceContext_AddRef(*immediate_context);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_SetExceptionMode(ID3D11Device2 *iface, UINT flags)
// {
//     FIXME("iface %p, flags %#x stub!\n", iface, flags);
//
//     return E_NOTIMPL;
// }
//
// static UINT STDMETHODCALLTYPE d3d11_device_GetExceptionMode(ID3D11Device2 *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_GetImmediateContext1(ID3D11Device2 *iface,
//         ID3D11DeviceContext1 **immediate_context)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//
//     TRACE("iface %p, immediate_context %p.\n", iface, immediate_context);
//
//     *immediate_context = &device->immediate_context.ID3D11DeviceContext1_iface;
//     ID3D11DeviceContext1_AddRef(*immediate_context);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDeferredContext1(ID3D11Device2 *iface, UINT flags,
//         ID3D11DeviceContext1 **context)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d11_device_context *object;
//     HRESULT hr;
//
//     TRACE("iface %p, flags %#x, context %p.\n", iface, flags, context);
//
//     if (FAILED(hr = d3d11_deferred_context_create(device, flags, &object)))
//         return hr;
//
//     *context = &object->ID3D11DeviceContext1_iface;
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateRasterizerState1(ID3D11Device2 *iface,
//         const D3D11_RASTERIZER_DESC1 *desc, ID3D11RasterizerState1 **state)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_rasterizer_state *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, state %p.\n", iface, desc, state);
//
//     if (!desc)
//         return E_INVALIDARG;
//
//     if (FAILED(hr = d3d_rasterizer_state_create(device, desc, &object)))
//         return hr;
//
//     *state = &object->ID3D11RasterizerState1_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDeviceContextState(ID3D11Device2 *iface, UINT flags,
//         const D3D_FEATURE_LEVEL *feature_levels, UINT feature_level_count, UINT sdk_version,
//         REFIID emulated_interface, D3D_FEATURE_LEVEL *chosen_feature_level, ID3DDeviceContextState **state)
// {
//     struct d3d_device *device = impl_from_ID3D11Device2(iface);
//     struct d3d_device_context_state *state_impl;
//     struct wined3d_state *wined3d_state;
//     D3D_FEATURE_LEVEL feature_level;
//     HRESULT hr = E_INVALIDARG;
//
//     TRACE("iface %p, flags %#x, feature_levels %p, feature_level_count %u, "
//             "sdk_version %u, emulated_interface %s, chosen_feature_level %p, state %p.\n",
//             iface, flags, feature_levels, feature_level_count,
//             sdk_version, debugstr_guid(emulated_interface), chosen_feature_level, state);
//
//     if (flags)
//         FIXME("Ignoring flags %#x.\n", flags);
//
//     wined3d_mutex_lock();
//
//     if (!feature_level_count)
//         goto fail;
//
//     if (FAILED(hr = wined3d_state_create(device->wined3d_device,
//             (const enum wined3d_feature_level *)feature_levels, feature_level_count, &wined3d_state)))
//         goto fail;
//     feature_level = d3d_feature_level_from_wined3d(wined3d_state_get_feature_level(wined3d_state));
//
//     if (chosen_feature_level)
//         *chosen_feature_level = feature_level;
//
//     if (!state)
//     {
//         wined3d_state_destroy(wined3d_state);
//         wined3d_mutex_unlock();
//         return S_FALSE;
//     }
//
//     if (!(state_impl = calloc(1, sizeof(*state_impl))))
//     {
//         wined3d_state_destroy(wined3d_state);
//         hr = E_OUTOFMEMORY;
//         goto fail;
//     }
//
//     d3d_device_context_state_init(state_impl, device, feature_level, emulated_interface);
//     if (!d3d_device_context_state_add_entry(state_impl, device, wined3d_state))
//     {
//         wined3d_state_destroy(wined3d_state);
//         ID3DDeviceContextState_Release(&state_impl->ID3DDeviceContextState_iface);
//         hr = E_FAIL;
//         goto fail;
//     }
//
//     *state = &state_impl->ID3DDeviceContextState_iface;
//     device->d3d11_only = FALSE;
//     wined3d_mutex_unlock();
//
//     return S_OK;
//
// fail:
//     wined3d_mutex_unlock();
//     if (chosen_feature_level)
//         *chosen_feature_level = 0;
//     if (state)
//         *state = NULL;
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_OpenSharedResource1(ID3D11Device2 *iface, HANDLE handle,
//         REFIID iid, void **resource)
// {
//     FIXME("iface %p, handle %p, iid %s, resource %p stub!\n", iface, handle, debugstr_guid(iid), resource);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_OpenSharedResourceByName(ID3D11Device2 *iface, const WCHAR *name,
//         DWORD access, REFIID iid, void **resource)
// {
//     FIXME("iface %p, name %s, access %#lx, iid %s, resource %p stub!\n", iface, debugstr_w(name), access,
//             debugstr_guid(iid), resource);
//
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_GetImmediateContext2(ID3D11Device2 *iface,
//         ID3D11DeviceContext2 **context)
// {
//     FIXME("iface %p, context %p stub!\n", iface, context);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CreateDeferredContext2(ID3D11Device2 *iface,
//         UINT flags, ID3D11DeviceContext2 **context)
// {
//     FIXME("iface %p, flags %#x, context %p stub!\n", iface, flags, context);
//
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d11_device_GetResourceTiling(ID3D11Device2 *iface,
//         ID3D11Resource *resource, UINT *tile_count, D3D11_PACKED_MIP_DESC *mip_desc,
//         D3D11_TILE_SHAPE *tile_shape, UINT *subresource_tiling_count, UINT first_subresource_tiling,
//         D3D11_SUBRESOURCE_TILING *subresource_tiling)
// {
//     FIXME("iface %p, resource %p, tile_count %p, mip_desc %p, tile_shape %p, "
//             "subresource_tiling_count %p, first_subresource_tiling %u, subresource_tiling %p stub!\n",
//             iface, resource, tile_count, mip_desc, tile_shape,
//             subresource_tiling_count, first_subresource_tiling, subresource_tiling);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_device_CheckMultisampleQualityLevels1(ID3D11Device2 *iface,
//         DXGI_FORMAT format, UINT sample_count, UINT flags, UINT *quality_level_count)
// {
//     FIXME("iface %p, format %#x, sample_count %u, flags %#x, quality_level_count %p stub!\n",
//             iface, format, sample_count, flags, quality_level_count);
//
//     return E_NOTIMPL;
// }
//
// static const struct ID3D11Device2Vtbl d3d11_device_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_device_QueryInterface,
//     d3d11_device_AddRef,
//     d3d11_device_Release,
//     /* ID3D11Device methods */
//     d3d11_device_CreateBuffer,
//     d3d11_device_CreateTexture1D,
//     d3d11_device_CreateTexture2D,
//     d3d11_device_CreateTexture3D,
//     d3d11_device_CreateShaderResourceView,
//     d3d11_device_CreateUnorderedAccessView,
//     d3d11_device_CreateRenderTargetView,
//     d3d11_device_CreateDepthStencilView,
//     d3d11_device_CreateInputLayout,
//     d3d11_device_CreateVertexShader,
//     d3d11_device_CreateGeometryShader,
//     d3d11_device_CreateGeometryShaderWithStreamOutput,
//     d3d11_device_CreatePixelShader,
//     d3d11_device_CreateHullShader,
//     d3d11_device_CreateDomainShader,
//     d3d11_device_CreateComputeShader,
//     d3d11_device_CreateClassLinkage,
//     d3d11_device_CreateBlendState,
//     d3d11_device_CreateDepthStencilState,
//     d3d11_device_CreateRasterizerState,
//     d3d11_device_CreateSamplerState,
//     d3d11_device_CreateQuery,
//     d3d11_device_CreatePredicate,
//     d3d11_device_CreateCounter,
//     d3d11_device_CreateDeferredContext,
//     d3d11_device_OpenSharedResource,
//     d3d11_device_CheckFormatSupport,
//     d3d11_device_CheckMultisampleQualityLevels,
//     d3d11_device_CheckCounterInfo,
//     d3d11_device_CheckCounter,
//     d3d11_device_CheckFeatureSupport,
//     d3d11_device_GetPrivateData,
//     d3d11_device_SetPrivateData,
//     d3d11_device_SetPrivateDataInterface,
//     d3d11_device_GetFeatureLevel,
//     d3d11_device_GetCreationFlags,
//     d3d11_device_GetDeviceRemovedReason,
//     d3d11_device_GetImmediateContext,
//     d3d11_device_SetExceptionMode,
//     d3d11_device_GetExceptionMode,
//     /* ID3D11Device1 methods */
//     d3d11_device_GetImmediateContext1,
//     d3d11_device_CreateDeferredContext1,
//     d3d11_device_CreateBlendState1,
//     d3d11_device_CreateRasterizerState1,
//     d3d11_device_CreateDeviceContextState,
//     d3d11_device_OpenSharedResource1,
//     d3d11_device_OpenSharedResourceByName,
//     /* ID3D11Device2 methods */
//     d3d11_device_GetImmediateContext2,
//     d3d11_device_CreateDeferredContext2,
//     d3d11_device_GetResourceTiling,
//     d3d11_device_CheckMultisampleQualityLevels1,
// };
//
// /* Inner IUnknown methods */
//
// static inline struct d3d_device *impl_from_IUnknown(IUnknown *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_device, IUnknown_inner);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d_device_inner_QueryInterface(IUnknown *iface, REFIID riid, void **out)
// {
//     struct d3d_device *device = impl_from_IUnknown(iface);
//
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3D11Device2)
//             || IsEqualGUID(riid, &IID_ID3D11Device1)
//             || IsEqualGUID(riid, &IID_ID3D11Device)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         *out = &device->ID3D11Device2_iface;
//     }
//     else if (!device->d3d11_only
//             && (IsEqualGUID(riid, &IID_ID3D10Device1)
//             || IsEqualGUID(riid, &IID_ID3D10Device)))
//     {
//         *out = &device->ID3D10Device1_iface;
//     }
//     else if (IsEqualGUID(riid, &IID_ID3D10Multithread))
//     {
//         *out = &device->ID3D10Multithread_iface;
//     }
//     else if (IsEqualGUID(riid, &IID_IWineDXGIDeviceParent))
//     {
//         *out = &device->IWineDXGIDeviceParent_iface;
//     }
//     else if (IsEqualGUID(riid, &IID_ID3D11VideoDevice) || IsEqualGUID(riid, &IID_ID3D11VideoDevice1))
//     {
//         *out = &device->ID3D11VideoDevice1_iface;
//     }
//     else
//     {
//         WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//         *out = NULL;
//         return E_NOINTERFACE;
//     }
//
//     IUnknown_AddRef((IUnknown *)*out);
//     return S_OK;
// }
//
// static ULONG STDMETHODCALLTYPE d3d_device_inner_AddRef(IUnknown *iface)
// {
//     struct d3d_device *device = impl_from_IUnknown(iface);
//     ULONG refcount = InterlockedIncrement(&device->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", device, refcount);
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d_device_inner_Release(IUnknown *iface)
// {
//     struct d3d_device *device = impl_from_IUnknown(iface);
//     ULONG refcount = InterlockedDecrement(&device->refcount);
//     unsigned int i;
//
//     TRACE("%p decreasing refcount to %lu.\n", device, refcount);
//
//     if (!refcount)
//     {
//         if (device->state)
//             d3d_device_context_state_private_release(device->state);
//         for (i = 0; i < device->context_state_count; ++i)
//         {
//             d3d_device_context_state_remove_entry(device->context_states[i], device);
//         }
//         free(device->context_states);
//         d3d11_device_context_cleanup(&device->immediate_context);
//         if (device->wined3d_device)
//         {
//             wined3d_device_decref(device->wined3d_device);
//         }
//         wine_rb_destroy(&device->sampler_states, NULL, NULL);
//         wine_rb_destroy(&device->rasterizer_states, NULL, NULL);
//         wine_rb_destroy(&device->depthstencil_states, NULL, NULL);
//         wine_rb_destroy(&device->blend_states, NULL, NULL);
//     }
//
//     return refcount;
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_QueryInterface(ID3D10Device1 *iface, REFIID iid,
//         void **out)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     return IUnknown_QueryInterface(device->outer_unk, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_device_AddRef(ID3D10Device1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     return IUnknown_AddRef(device->outer_unk);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_device_Release(ID3D10Device1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     return IUnknown_Release(device->outer_unk);
// }
//
// /* ID3D10Device methods */
//
// static void d3d10_device_get_constant_buffers(ID3D10Device1 *iface,
//         enum wined3d_shader_type type, UINT start_slot, UINT buffer_count, ID3D10Buffer **buffers)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     wined3d_mutex_lock();
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct wined3d_constant_buffer_state state;
//         struct d3d_buffer *buffer_impl;
//
//         wined3d_device_context_get_constant_buffer(device->immediate_context.wined3d_context,
//                 type, start_slot + i, &state);
//
//         if (!state.buffer)
//         {
//             buffers[i] = NULL;
//             continue;
//         }
//
//         buffer_impl = wined3d_buffer_get_parent(state.buffer);
//         buffers[i] = &buffer_impl->ID3D10Buffer_iface;
//         ID3D10Buffer_AddRef(buffers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void d3d10_device_set_constant_buffers(ID3D10Device1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int buffer_count, ID3D10Buffer *const *buffers)
// {
//     struct wined3d_constant_buffer_state wined3d_buffers[D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT];
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     if (buffer_count > ARRAY_SIZE(wined3d_buffers))
//     {
//         WARN("Buffer count %u exceeds limit; ignoring call.\n", buffer_count);
//         return;
//     }
//
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct d3d_buffer *buffer = unsafe_impl_from_ID3D10Buffer(buffers[i]);
//
//         wined3d_buffers[i].buffer = buffer ? buffer->wined3d_buffer : NULL;
//         wined3d_buffers[i].offset = 0;
//         wined3d_buffers[i].size = WINED3D_MAX_CONSTANT_BUFFER_SIZE * sizeof(struct wined3d_vec4);
//     }
//
//     wined3d_device_context_set_constant_buffers(device->immediate_context.wined3d_context,
//             type, start_slot, buffer_count, wined3d_buffers);
// }
//
// static void d3d10_device_set_shader_resource_views(ID3D10Device1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int count, ID3D10ShaderResourceView *const *views)
// {
//     struct wined3d_shader_resource_view *wined3d_views[D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT];
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     if (count > ARRAY_SIZE(wined3d_views))
//     {
//         WARN("View count %u exceeds limit; ignoring call.\n", count);
//         return;
//     }
//
//     for (i = 0; i < count; ++i)
//     {
//         struct d3d_shader_resource_view *view = unsafe_impl_from_ID3D10ShaderResourceView(views[i]);
//
//         wined3d_views[i] = view ? view->wined3d_view : NULL;
//     }
//
//     wined3d_device_context_set_shader_resource_views(device->immediate_context.wined3d_context,
//             type, start_slot, count, wined3d_views);
// }
//
// static void d3d10_device_set_samplers(ID3D10Device1 *iface, enum wined3d_shader_type type,
//         unsigned int start_slot, unsigned int count, ID3D10SamplerState *const *samplers)
// {
//     struct wined3d_sampler *wined3d_samplers[D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT];
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     if (count > ARRAY_SIZE(wined3d_samplers))
//     {
//         WARN("Sampler count %u exceeds limit; ignoring call.\n", count);
//         return;
//     }
//
//     for (i = 0; i < count; ++i)
//     {
//         struct d3d_sampler_state *sampler = unsafe_impl_from_ID3D10SamplerState(samplers[i]);
//
//         wined3d_samplers[i] = sampler ? sampler->wined3d_sampler : NULL;
//     }
//
//     wined3d_device_context_set_samplers(device->immediate_context.wined3d_context,
//             type, start_slot, count, wined3d_samplers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSSetConstantBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d10_device_set_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot,
//             buffer_count, buffers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSSetShaderResources(ID3D10Device1 *iface,
//         UINT start_slot, UINT view_count, ID3D10ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d10_device_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSSetShader(ID3D10Device1 *iface,
//         ID3D10PixelShader *shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_pixel_shader *ps = unsafe_impl_from_ID3D10PixelShader(shader);
//
//     TRACE("iface %p, shader %p\n", iface, shader);
//
//     wined3d_device_context_set_shader(device->immediate_context.wined3d_context,
//             WINED3D_SHADER_TYPE_PIXEL, ps ? ps->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSSetSamplers(ID3D10Device1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D10SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d10_device_set_samplers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSSetShader(ID3D10Device1 *iface,
//         ID3D10VertexShader *shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_vertex_shader *vs = unsafe_impl_from_ID3D10VertexShader(shader);
//
//     TRACE("iface %p, shader %p\n", iface, shader);
//
//     wined3d_device_context_set_shader(device->immediate_context.wined3d_context,
//             WINED3D_SHADER_TYPE_VERTEX, vs ? vs->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_DrawIndexed(ID3D10Device1 *iface, UINT index_count,
//         UINT start_index_location, INT base_vertex_location)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, index_count %u, start_index_location %u, base_vertex_location %d.\n",
//             iface, index_count, start_index_location, base_vertex_location);
//
//     wined3d_device_context_draw_indexed(device->immediate_context.wined3d_context,
//             base_vertex_location, start_index_location, index_count, 0, 0);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_Draw(ID3D10Device1 *iface, UINT vertex_count,
//         UINT start_vertex_location)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, vertex_count %u, start_vertex_location %u\n",
//             iface, vertex_count, start_vertex_location);
//
//     wined3d_device_context_draw(device->immediate_context.wined3d_context, start_vertex_location, vertex_count, 0, 0);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSSetConstantBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d10_device_set_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot,
//             buffer_count, buffers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IASetInputLayout(ID3D10Device1 *iface,
//         ID3D10InputLayout *input_layout)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_input_layout *layout = unsafe_impl_from_ID3D10InputLayout(input_layout);
//
//     TRACE("iface %p, input_layout %p\n", iface, input_layout);
//
//     wined3d_device_context_set_vertex_declaration(device->immediate_context.wined3d_context,
//             layout ? layout->wined3d_decl : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IASetVertexBuffers(ID3D10Device1 *iface, UINT start_slot,
//         UINT buffer_count, ID3D10Buffer *const *buffers, const UINT *strides, const UINT *offsets)
// {
//     struct wined3d_stream_state streams[D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT];
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, strides %p, offsets %p\n",
//             iface, start_slot, buffer_count, buffers, strides, offsets);
//
//     if (buffer_count > ARRAY_SIZE(streams))
//     {
//         WARN("Buffer count %u exceeds limit.\n", buffer_count);
//         buffer_count = ARRAY_SIZE(streams);
//     }
//
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct d3d_buffer *buffer = unsafe_impl_from_ID3D10Buffer(buffers[i]);
//
//         streams[i].buffer = buffer ? buffer->wined3d_buffer : NULL;
//         streams[i].offset = offsets[i];
//         streams[i].stride = strides[i];
//         streams[i].frequency = 1;
//         streams[i].flags = 0;
//     }
//
//     wined3d_device_context_set_stream_sources(device->immediate_context.wined3d_context,
//             start_slot, buffer_count, streams);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IASetIndexBuffer(ID3D10Device1 *iface,
//         ID3D10Buffer *buffer, DXGI_FORMAT format, UINT offset)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_buffer *buffer_impl = unsafe_impl_from_ID3D10Buffer(buffer);
//
//     TRACE("iface %p, buffer %p, format %s, offset %u.\n",
//             iface, buffer, debug_dxgi_format(format), offset);
//
//     wined3d_device_context_set_index_buffer(device->immediate_context.wined3d_context,
//             buffer_impl ? buffer_impl->wined3d_buffer : NULL,
//             wined3dformat_from_dxgi_format(format), offset);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_DrawIndexedInstanced(ID3D10Device1 *iface,
//         UINT instance_index_count, UINT instance_count, UINT start_index_location,
//         INT base_vertex_location, UINT start_instance_location)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, instance_index_count %u, instance_count %u, start_index_location %u, "
//             "base_vertex_location %d, start_instance_location %u.\n",
//             iface, instance_index_count, instance_count, start_index_location,
//             base_vertex_location, start_instance_location);
//
//     wined3d_device_context_draw_indexed(device->immediate_context.wined3d_context, base_vertex_location,
//             start_index_location, instance_index_count, start_instance_location, instance_count);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_DrawInstanced(ID3D10Device1 *iface,
//         UINT instance_vertex_count, UINT instance_count,
//         UINT start_vertex_location, UINT start_instance_location)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, instance_vertex_count %u, instance_count %u, start_vertex_location %u, "
//             "start_instance_location %u.\n", iface, instance_vertex_count, instance_count,
//             start_vertex_location, start_instance_location);
//
//     wined3d_device_context_draw(device->immediate_context.wined3d_context, start_vertex_location,
//             instance_vertex_count, start_instance_location, instance_count);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSSetConstantBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer *const *buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d10_device_set_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot,
//             buffer_count, buffers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSSetShader(ID3D10Device1 *iface, ID3D10GeometryShader *shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_geometry_shader *gs = unsafe_impl_from_ID3D10GeometryShader(shader);
//
//     TRACE("iface %p, shader %p.\n", iface, shader);
//
//     wined3d_device_context_set_shader(device->immediate_context.wined3d_context,
//             WINED3D_SHADER_TYPE_GEOMETRY, gs ? gs->wined3d_shader : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IASetPrimitiveTopology(ID3D10Device1 *iface,
//         D3D10_PRIMITIVE_TOPOLOGY topology)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, topology %s.\n", iface, debug_d3d10_primitive_topology(topology));
//
//     wined3d_device_context_set_primitive_type(device->immediate_context.wined3d_context,
//             (enum wined3d_primitive_type)topology, 0);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSSetShaderResources(ID3D10Device1 *iface,
//         UINT start_slot, UINT view_count, ID3D10ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d10_device_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSSetSamplers(ID3D10Device1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D10SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d10_device_set_samplers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_SetPredication(ID3D10Device1 *iface, ID3D10Predicate *predicate, BOOL value)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_query *query;
//
//     TRACE("iface %p, predicate %p, value %#x.\n", iface, predicate, value);
//
//     query = unsafe_impl_from_ID3D10Query((ID3D10Query *)predicate);
//     wined3d_device_context_set_predication(device->immediate_context.wined3d_context,
//             query ? query->wined3d_query : NULL, value);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSSetShaderResources(ID3D10Device1 *iface,
//         UINT start_slot, UINT view_count, ID3D10ShaderResourceView *const *views)
// {
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     d3d10_device_set_shader_resource_views(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, view_count, views);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSSetSamplers(ID3D10Device1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D10SamplerState *const *samplers)
// {
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     d3d10_device_set_samplers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, sampler_count, samplers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_OMSetRenderTargets(ID3D10Device1 *iface,
//         UINT rtv_count, ID3D10RenderTargetView *const *rtvs, ID3D10DepthStencilView *depth_stencil_view)
// {
//     struct wined3d_rendertarget_view *wined3d_rtvs[D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT] = {0};
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_depthstencil_view *dsv;
//     unsigned int i;
//
//     TRACE("iface %p, rtv_count %u, rtvs %p, depth_stencil_view %p.\n", iface, rtv_count, rtvs, depth_stencil_view);
//
//     if (rtv_count > ARRAY_SIZE(wined3d_rtvs))
//     {
//         WARN("View count %u exceeds limit.\n", rtv_count);
//         rtv_count = ARRAY_SIZE(wined3d_rtvs);
//     }
//
//     for (i = 0; i < rtv_count; ++i)
//     {
//         struct d3d_rendertarget_view *rtv = unsafe_impl_from_ID3D10RenderTargetView(rtvs[i]);
//
//         wined3d_rtvs[i] = rtv ? rtv->wined3d_view : NULL;
//     }
//
//     dsv = unsafe_impl_from_ID3D10DepthStencilView(depth_stencil_view);
//
//     wined3d_device_context_set_render_targets_and_unordered_access_views(device->immediate_context.wined3d_context,
//             ARRAY_SIZE(wined3d_rtvs), wined3d_rtvs, dsv ? dsv->wined3d_view : NULL, ~0u, NULL, NULL);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_OMSetBlendState(ID3D10Device1 *iface,
//         ID3D10BlendState *blend_state, const float blend_factor[4], UINT sample_mask)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_blend_state *blend_state_object;
//
//     TRACE("iface %p, blend_state %p, blend_factor %s, sample_mask 0x%08x.\n",
//             iface, blend_state, debug_float4(blend_factor), sample_mask);
//
//     blend_state_object = unsafe_impl_from_ID3D10BlendState(blend_state);
//     d3d11_device_context_OMSetBlendState(&device->immediate_context.ID3D11DeviceContext1_iface,
//             blend_state_object ? (ID3D11BlendState *)&blend_state_object->ID3D11BlendState1_iface : NULL,
//             blend_factor, sample_mask);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_OMSetDepthStencilState(ID3D10Device1 *iface,
//         ID3D10DepthStencilState *depth_stencil_state, UINT stencil_ref)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_depthstencil_state *ds_state_object;
//
//     TRACE("iface %p, depth_stencil_state %p, stencil_ref %u.\n",
//             iface, depth_stencil_state, stencil_ref);
//
//     ds_state_object = unsafe_impl_from_ID3D10DepthStencilState(depth_stencil_state);
//     d3d11_device_context_OMSetDepthStencilState(&device->immediate_context.ID3D11DeviceContext1_iface,
//             ds_state_object ? &ds_state_object->ID3D11DepthStencilState_iface : NULL, stencil_ref);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_SOSetTargets(ID3D10Device1 *iface,
//         UINT target_count, ID3D10Buffer *const *targets, const UINT *offsets)
// {
//     struct wined3d_stream_output outputs[WINED3D_MAX_STREAM_OUTPUT_BUFFERS] = {0};
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int count, i;
//
//     TRACE("iface %p, target_count %u, targets %p, offsets %p.\n", iface, target_count, targets, offsets);
//
//     count = min(target_count, ARRAY_SIZE(outputs));
//     for (i = 0; i < count; ++i)
//     {
//         struct d3d_buffer *buffer = unsafe_impl_from_ID3D10Buffer(targets[i]);
//
//         outputs[i].buffer = buffer ? buffer->wined3d_buffer : NULL;
//         outputs[i].offset = offsets ? offsets[i] : 0;
//     }
//
//     wined3d_device_context_set_stream_outputs(device->immediate_context.wined3d_context, outputs);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_DrawAuto(ID3D10Device1 *iface)
// {
//     FIXME("iface %p stub!\n", iface);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_RSSetState(ID3D10Device1 *iface, ID3D10RasterizerState *rasterizer_state)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_rasterizer_state *rasterizer_state_object;
//
//     TRACE("iface %p, rasterizer_state %p.\n", iface, rasterizer_state);
//
//     rasterizer_state_object = unsafe_impl_from_ID3D10RasterizerState(rasterizer_state);
//     d3d11_device_context_RSSetState(&device->immediate_context.ID3D11DeviceContext1_iface,
//             rasterizer_state_object ? (ID3D11RasterizerState *)&rasterizer_state_object->ID3D11RasterizerState1_iface : NULL);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_RSSetViewports(ID3D10Device1 *iface,
//         UINT viewport_count, const D3D10_VIEWPORT *viewports)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct wined3d_viewport wined3d_vp[WINED3D_MAX_VIEWPORTS];
//     unsigned int i;
//
//     TRACE("iface %p, viewport_count %u, viewports %p.\n", iface, viewport_count, viewports);
//
//     if (viewport_count > ARRAY_SIZE(wined3d_vp))
//         return;
//
//     for (i = 0; i < viewport_count; ++i)
//     {
//         wined3d_vp[i].x = viewports[i].TopLeftX;
//         wined3d_vp[i].y = viewports[i].TopLeftY;
//         wined3d_vp[i].width = viewports[i].Width;
//         wined3d_vp[i].height = viewports[i].Height;
//         wined3d_vp[i].min_z = viewports[i].MinDepth;
//         wined3d_vp[i].max_z = viewports[i].MaxDepth;
//     }
//
//     wined3d_device_context_set_viewports(device->immediate_context.wined3d_context, viewport_count, wined3d_vp);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_RSSetScissorRects(ID3D10Device1 *iface,
//         UINT rect_count, const D3D10_RECT *rects)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, rect_count %u, rects %p.\n", iface, rect_count, rects);
//
//     if (rect_count > WINED3D_MAX_VIEWPORTS)
//         return;
//
//     wined3d_device_context_set_scissor_rects(device->immediate_context.wined3d_context, rect_count, rects);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_CopySubresourceRegion(ID3D10Device1 *iface,
//         ID3D10Resource *dst_resource, UINT dst_subresource_idx, UINT dst_x, UINT dst_y, UINT dst_z,
//         ID3D10Resource *src_resource, UINT src_subresource_idx, const D3D10_BOX *src_box)
// {
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct wined3d_box wined3d_src_box;
//
//     TRACE("iface %p, dst_resource %p, dst_subresource_idx %u, dst_x %u, dst_y %u, dst_z %u, "
//             "src_resource %p, src_subresource_idx %u, src_box %p.\n",
//             iface, dst_resource, dst_subresource_idx, dst_x, dst_y, dst_z,
//             src_resource, src_subresource_idx, src_box);
//
//     if (!dst_resource || !src_resource)
//         return;
//
//     if (src_box)
//         wined3d_box_set(&wined3d_src_box, src_box->left, src_box->top,
//                 src_box->right, src_box->bottom, src_box->front, src_box->back);
//
//     wined3d_dst_resource = wined3d_resource_from_d3d10_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d10_resource(src_resource);
//     wined3d_device_context_copy_sub_resource_region(device->immediate_context.wined3d_context,
//             wined3d_dst_resource, dst_subresource_idx, dst_x, dst_y, dst_z,
//             wined3d_src_resource, src_subresource_idx, src_box ? &wined3d_src_box : NULL, 0);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_CopyResource(ID3D10Device1 *iface,
//         ID3D10Resource *dst_resource, ID3D10Resource *src_resource)
// {
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, dst_resource %p, src_resource %p.\n", iface, dst_resource, src_resource);
//
//     wined3d_dst_resource = wined3d_resource_from_d3d10_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d10_resource(src_resource);
//     wined3d_device_context_copy_resource(device->immediate_context.wined3d_context,
//             wined3d_dst_resource, wined3d_src_resource);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_UpdateSubresource(ID3D10Device1 *iface,
//         ID3D10Resource *resource, UINT subresource_idx, const D3D10_BOX *box,
//         const void *data, UINT row_pitch, UINT depth_pitch)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     ID3D11Resource *d3d11_resource;
//
//     TRACE("iface %p, resource %p, subresource_idx %u, box %p, data %p, row_pitch %u, depth_pitch %u.\n",
//             iface, resource, subresource_idx, box, data, row_pitch, depth_pitch);
//
//     ID3D10Resource_QueryInterface(resource, &IID_ID3D11Resource, (void **)&d3d11_resource);
//     d3d11_device_context_UpdateSubresource(&device->immediate_context.ID3D11DeviceContext1_iface,
//             d3d11_resource, subresource_idx, (const D3D11_BOX *)box, data, row_pitch, depth_pitch);
//     ID3D11Resource_Release(d3d11_resource);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_ClearRenderTargetView(ID3D10Device1 *iface,
//         ID3D10RenderTargetView *render_target_view, const float color_rgba[4])
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_rendertarget_view *view = unsafe_impl_from_ID3D10RenderTargetView(render_target_view);
//     const struct wined3d_color color = {color_rgba[0], color_rgba[1], color_rgba[2], color_rgba[3]};
//     HRESULT hr;
//
//     TRACE("iface %p, render_target_view %p, color_rgba %s.\n",
//             iface, render_target_view, debug_float4(color_rgba));
//
//     if (!view)
//         return;
//
//     if (FAILED(hr = wined3d_device_context_clear_rendertarget_view(device->immediate_context.wined3d_context,
//             view->wined3d_view, NULL, WINED3DCLEAR_TARGET, &color, 0.0f, 0)))
//         ERR("Failed to clear view, hr %#lx.\n", hr);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_ClearDepthStencilView(ID3D10Device1 *iface,
//         ID3D10DepthStencilView *depth_stencil_view, UINT flags, FLOAT depth, UINT8 stencil)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_depthstencil_view *view = unsafe_impl_from_ID3D10DepthStencilView(depth_stencil_view);
//     DWORD wined3d_flags;
//     HRESULT hr;
//
//     TRACE("iface %p, depth_stencil_view %p, flags %#x, depth %.8e, stencil %u.\n",
//             iface, depth_stencil_view, flags, depth, stencil);
//
//     if (!view)
//         return;
//
//     wined3d_flags = wined3d_clear_flags_from_d3d11_clear_flags(flags);
//
//     if (FAILED(hr = wined3d_device_context_clear_rendertarget_view(device->immediate_context.wined3d_context,
//             view->wined3d_view, NULL, wined3d_flags, NULL, depth, stencil)))
//         ERR("Failed to clear view, hr %#lx.\n", hr);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GenerateMips(ID3D10Device1 *iface,
//         ID3D10ShaderResourceView *view)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_shader_resource_view *srv = unsafe_impl_from_ID3D10ShaderResourceView(view);
//
//     TRACE("iface %p, view %p.\n", iface, view);
//
//     wined3d_device_context_generate_mipmaps(device->immediate_context.wined3d_context, srv->wined3d_view);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_ResolveSubresource(ID3D10Device1 *iface,
//         ID3D10Resource *dst_resource, UINT dst_subresource_idx,
//         ID3D10Resource *src_resource, UINT src_subresource_idx, DXGI_FORMAT format)
// {
//     struct wined3d_resource *wined3d_dst_resource, *wined3d_src_resource;
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     enum wined3d_format_id wined3d_format;
//
//     TRACE("iface %p, dst_resource %p, dst_subresource_idx %u, "
//             "src_resource %p, src_subresource_idx %u, format %s.\n",
//             iface, dst_resource, dst_subresource_idx,
//             src_resource, src_subresource_idx, debug_dxgi_format(format));
//
//     wined3d_dst_resource = wined3d_resource_from_d3d10_resource(dst_resource);
//     wined3d_src_resource = wined3d_resource_from_d3d10_resource(src_resource);
//     wined3d_format = wined3dformat_from_dxgi_format(format);
//     wined3d_device_context_resolve_sub_resource(device->immediate_context.wined3d_context,
//             wined3d_dst_resource, dst_subresource_idx,
//             wined3d_src_resource, src_subresource_idx, wined3d_format);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSGetConstantBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d10_device_get_constant_buffers(iface, WINED3D_SHADER_TYPE_VERTEX, start_slot, buffer_count,
//             buffers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSGetShaderResources(ID3D10Device1 *iface,
//         UINT start_slot, UINT view_count, ID3D10ShaderResourceView **views)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 device->immediate_context.wined3d_context, WINED3D_SHADER_TYPE_PIXEL, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         views[i] = (ID3D10ShaderResourceView *)&view_impl->ID3D10ShaderResourceView1_iface;
//         ID3D10ShaderResourceView_AddRef(views[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSGetShader(ID3D10Device1 *iface, ID3D10PixelShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_pixel_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p.\n", iface, shader);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(device->immediate_context.wined3d_context,
//             WINED3D_SHADER_TYPE_PIXEL)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     *shader = &shader_impl->ID3D10PixelShader_iface;
//     ID3D10PixelShader_AddRef(*shader);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSGetSamplers(ID3D10Device1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D10SamplerState **samplers)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct d3d_sampler_state *sampler_impl;
//         struct wined3d_sampler *wined3d_sampler;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 device->immediate_context.wined3d_context, WINED3D_SHADER_TYPE_PIXEL, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         samplers[i] = &sampler_impl->ID3D10SamplerState_iface;
//         ID3D10SamplerState_AddRef(samplers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSGetShader(ID3D10Device1 *iface, ID3D10VertexShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_vertex_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p.\n", iface, shader);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(device->immediate_context.wined3d_context,
//             WINED3D_SHADER_TYPE_VERTEX)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     *shader = &shader_impl->ID3D10VertexShader_iface;
//     ID3D10VertexShader_AddRef(*shader);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_PSGetConstantBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d10_device_get_constant_buffers(iface, WINED3D_SHADER_TYPE_PIXEL, start_slot, buffer_count,
//             buffers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IAGetInputLayout(ID3D10Device1 *iface, ID3D10InputLayout **input_layout)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct wined3d_vertex_declaration *wined3d_declaration;
//     struct d3d_input_layout *input_layout_impl;
//
//     TRACE("iface %p, input_layout %p.\n", iface, input_layout);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_declaration = wined3d_device_context_get_vertex_declaration(
//             device->immediate_context.wined3d_context)))
//     {
//         wined3d_mutex_unlock();
//         *input_layout = NULL;
//         return;
//     }
//
//     input_layout_impl = wined3d_vertex_declaration_get_parent(wined3d_declaration);
//     wined3d_mutex_unlock();
//     *input_layout = &input_layout_impl->ID3D10InputLayout_iface;
//     ID3D10InputLayout_AddRef(*input_layout);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IAGetVertexBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer **buffers, UINT *strides, UINT *offsets)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p, strides %p, offsets %p.\n",
//             iface, start_slot, buffer_count, buffers, strides, offsets);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct wined3d_buffer *wined3d_buffer = NULL;
//         struct d3d_buffer *buffer_impl;
//
//         if (FAILED(wined3d_device_context_get_stream_source(device->immediate_context.wined3d_context, start_slot + i,
//                 &wined3d_buffer, &offsets[i], &strides[i])))
//             ERR("Failed to get vertex buffer.\n");
//
//         if (!wined3d_buffer)
//         {
//             buffers[i] = NULL;
//             continue;
//         }
//
//         buffer_impl = wined3d_buffer_get_parent(wined3d_buffer);
//         buffers[i] = &buffer_impl->ID3D10Buffer_iface;
//         ID3D10Buffer_AddRef(buffers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IAGetIndexBuffer(ID3D10Device1 *iface,
//         ID3D10Buffer **buffer, DXGI_FORMAT *format, UINT *offset)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     enum wined3d_format_id wined3d_format;
//     struct wined3d_buffer *wined3d_buffer;
//     struct d3d_buffer *buffer_impl;
//
//     TRACE("iface %p, buffer %p, format %p, offset %p.\n", iface, buffer, format, offset);
//
//     wined3d_mutex_lock();
//     wined3d_buffer = wined3d_device_context_get_index_buffer(
//             device->immediate_context.wined3d_context, &wined3d_format, offset);
//     *format = dxgi_format_from_wined3dformat(wined3d_format);
//     if (!wined3d_buffer)
//     {
//         wined3d_mutex_unlock();
//         *buffer = NULL;
//         return;
//     }
//
//     buffer_impl = wined3d_buffer_get_parent(wined3d_buffer);
//     wined3d_mutex_unlock();
//     *buffer = &buffer_impl->ID3D10Buffer_iface;
//     ID3D10Buffer_AddRef(*buffer);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSGetConstantBuffers(ID3D10Device1 *iface,
//         UINT start_slot, UINT buffer_count, ID3D10Buffer **buffers)
// {
//     TRACE("iface %p, start_slot %u, buffer_count %u, buffers %p.\n",
//             iface, start_slot, buffer_count, buffers);
//
//     d3d10_device_get_constant_buffers(iface, WINED3D_SHADER_TYPE_GEOMETRY, start_slot, buffer_count,
//             buffers);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSGetShader(ID3D10Device1 *iface, ID3D10GeometryShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_geometry_shader *shader_impl;
//     struct wined3d_shader *wined3d_shader;
//
//     TRACE("iface %p, shader %p.\n", iface, shader);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_shader = wined3d_device_context_get_shader(device->immediate_context.wined3d_context,
//             WINED3D_SHADER_TYPE_GEOMETRY)))
//     {
//         wined3d_mutex_unlock();
//         *shader = NULL;
//         return;
//     }
//
//     shader_impl = wined3d_shader_get_parent(wined3d_shader);
//     wined3d_mutex_unlock();
//     *shader = &shader_impl->ID3D10GeometryShader_iface;
//     ID3D10GeometryShader_AddRef(*shader);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_IAGetPrimitiveTopology(ID3D10Device1 *iface,
//         D3D10_PRIMITIVE_TOPOLOGY *topology)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, topology %p.\n", iface, topology);
//
//     wined3d_mutex_lock();
//     wined3d_device_context_get_primitive_type(device->immediate_context.wined3d_context,
//             (enum wined3d_primitive_type *)topology, NULL);
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSGetShaderResources(ID3D10Device1 *iface,
//         UINT start_slot, UINT view_count, ID3D10ShaderResourceView **views)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 device->immediate_context.wined3d_context, WINED3D_SHADER_TYPE_VERTEX, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         views[i] = (ID3D10ShaderResourceView *)&view_impl->ID3D10ShaderResourceView1_iface;
//         ID3D10ShaderResourceView_AddRef(views[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_VSGetSamplers(ID3D10Device1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D10SamplerState **samplers)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct d3d_sampler_state *sampler_impl;
//         struct wined3d_sampler *wined3d_sampler;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 device->immediate_context.wined3d_context, WINED3D_SHADER_TYPE_VERTEX, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         samplers[i] = &sampler_impl->ID3D10SamplerState_iface;
//         ID3D10SamplerState_AddRef(samplers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GetPredication(ID3D10Device1 *iface,
//         ID3D10Predicate **predicate, BOOL *value)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct wined3d_query *wined3d_predicate;
//     struct d3d_query *predicate_impl;
//
//     TRACE("iface %p, predicate %p, value %p.\n", iface, predicate, value);
//
//     wined3d_mutex_lock();
//     if (!(wined3d_predicate = wined3d_device_context_get_predication(device->immediate_context.wined3d_context, value)))
//     {
//         wined3d_mutex_unlock();
//         *predicate = NULL;
//         return;
//     }
//
//     predicate_impl = wined3d_query_get_parent(wined3d_predicate);
//     wined3d_mutex_unlock();
//     *predicate = (ID3D10Predicate *)&predicate_impl->ID3D10Query_iface;
//     ID3D10Predicate_AddRef(*predicate);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSGetShaderResources(ID3D10Device1 *iface,
//         UINT start_slot, UINT view_count, ID3D10ShaderResourceView **views)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, view_count %u, views %p.\n",
//             iface, start_slot, view_count, views);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < view_count; ++i)
//     {
//         struct wined3d_shader_resource_view *wined3d_view;
//         struct d3d_shader_resource_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_shader_resource_view(
//                 device->immediate_context.wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY, start_slot + i)))
//         {
//             views[i] = NULL;
//             continue;
//         }
//
//         view_impl = wined3d_shader_resource_view_get_parent(wined3d_view);
//         views[i] = (ID3D10ShaderResourceView *)&view_impl->ID3D10ShaderResourceView1_iface;
//         ID3D10ShaderResourceView_AddRef(views[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GSGetSamplers(ID3D10Device1 *iface,
//         UINT start_slot, UINT sampler_count, ID3D10SamplerState **samplers)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, start_slot %u, sampler_count %u, samplers %p.\n",
//             iface, start_slot, sampler_count, samplers);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < sampler_count; ++i)
//     {
//         struct d3d_sampler_state *sampler_impl;
//         struct wined3d_sampler *wined3d_sampler;
//
//         if (!(wined3d_sampler = wined3d_device_context_get_sampler(
//                 device->immediate_context.wined3d_context, WINED3D_SHADER_TYPE_GEOMETRY, start_slot + i)))
//         {
//             samplers[i] = NULL;
//             continue;
//         }
//
//         sampler_impl = wined3d_sampler_get_parent(wined3d_sampler);
//         samplers[i] = &sampler_impl->ID3D10SamplerState_iface;
//         ID3D10SamplerState_AddRef(samplers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_OMGetRenderTargets(ID3D10Device1 *iface,
//         UINT view_count, ID3D10RenderTargetView **render_target_views, ID3D10DepthStencilView **depth_stencil_view)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct wined3d_rendertarget_view *wined3d_view;
//
//     TRACE("iface %p, view_count %u, render_target_views %p, depth_stencil_view %p.\n",
//             iface, view_count, render_target_views, depth_stencil_view);
//
//     wined3d_mutex_lock();
//     if (render_target_views)
//     {
//         struct d3d_rendertarget_view *view_impl;
//         unsigned int i;
//
//         for (i = 0; i < view_count; ++i)
//         {
//             if (!(wined3d_view = wined3d_device_context_get_rendertarget_view(
//                     device->immediate_context.wined3d_context, i))
//                     || !(view_impl = wined3d_rendertarget_view_get_parent(wined3d_view)))
//             {
//                 render_target_views[i] = NULL;
//                 continue;
//             }
//
//             render_target_views[i] = &view_impl->ID3D10RenderTargetView_iface;
//             ID3D10RenderTargetView_AddRef(render_target_views[i]);
//         }
//     }
//
//     if (depth_stencil_view)
//     {
//         struct d3d_depthstencil_view *view_impl;
//
//         if (!(wined3d_view = wined3d_device_context_get_depth_stencil_view(device->immediate_context.wined3d_context))
//                 || !(view_impl = wined3d_rendertarget_view_get_parent(wined3d_view)))
//         {
//             *depth_stencil_view = NULL;
//         }
//         else
//         {
//             *depth_stencil_view = &view_impl->ID3D10DepthStencilView_iface;
//             ID3D10DepthStencilView_AddRef(*depth_stencil_view);
//         }
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_OMGetBlendState(ID3D10Device1 *iface,
//         ID3D10BlendState **blend_state, FLOAT blend_factor[4], UINT *sample_mask)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     ID3D11BlendState *d3d11_blend_state;
//
//     TRACE("iface %p, blend_state %p, blend_factor %p, sample_mask %p.\n",
//             iface, blend_state, blend_factor, sample_mask);
//
//     d3d11_device_context_OMGetBlendState(&device->immediate_context.ID3D11DeviceContext1_iface,
//             &d3d11_blend_state, blend_factor, sample_mask);
//
//     if (blend_state)
//     {
//         if (d3d11_blend_state)
//         {
//             *blend_state = (ID3D10BlendState *)&impl_from_ID3D11BlendState1(
//                     (ID3D11BlendState1 *)d3d11_blend_state)->ID3D10BlendState1_iface;
//             ID3D10BlendState_AddRef(*blend_state);
//         }
//         else
//             *blend_state = NULL;
//     }
//
//     if (d3d11_blend_state)
//         ID3D11BlendState_Release(d3d11_blend_state);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_OMGetDepthStencilState(ID3D10Device1 *iface,
//         ID3D10DepthStencilState **depth_stencil_state, UINT *stencil_ref)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     ID3D11DepthStencilState *d3d11_iface = NULL;
//
//     TRACE("iface %p, depth_stencil_state %p, stencil_ref %p.\n",
//             iface, depth_stencil_state, stencil_ref);
//
//     d3d11_device_context_OMGetDepthStencilState(&device->immediate_context.ID3D11DeviceContext1_iface,
//             &d3d11_iface, stencil_ref);
//
//     if (depth_stencil_state)
//     {
//         if (d3d11_iface)
//         {
//             *depth_stencil_state = &impl_from_ID3D11DepthStencilState(d3d11_iface)->ID3D10DepthStencilState_iface;
//             ID3D10DepthStencilState_AddRef(*depth_stencil_state);
//         }
//         else
//             *depth_stencil_state = NULL;
//     }
//
//     if (d3d11_iface)
//         ID3D11DepthStencilState_Release(d3d11_iface);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_SOGetTargets(ID3D10Device1 *iface,
//         UINT buffer_count, ID3D10Buffer **buffers, UINT *offsets)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int i;
//
//     TRACE("iface %p, buffer_count %u, buffers %p, offsets %p.\n",
//             iface, buffer_count, buffers, offsets);
//
//     wined3d_mutex_lock();
//     for (i = 0; i < buffer_count; ++i)
//     {
//         struct wined3d_buffer *wined3d_buffer;
//         struct d3d_buffer *buffer_impl;
//
//         if (!(wined3d_buffer = wined3d_device_context_get_stream_output(
//                 device->immediate_context.wined3d_context, i, &offsets[i])))
//         {
//             buffers[i] = NULL;
//             continue;
//         }
//
//         buffer_impl = wined3d_buffer_get_parent(wined3d_buffer);
//         buffers[i] = &buffer_impl->ID3D10Buffer_iface;
//         ID3D10Buffer_AddRef(buffers[i]);
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_RSGetState(ID3D10Device1 *iface, ID3D10RasterizerState **rasterizer_state)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_rasterizer_state *rasterizer_state_impl;
//     struct wined3d_rasterizer_state *wined3d_state;
//
//     TRACE("iface %p, rasterizer_state %p.\n", iface, rasterizer_state);
//
//     wined3d_mutex_lock();
//     if ((wined3d_state = wined3d_device_context_get_rasterizer_state(device->immediate_context.wined3d_context)))
//     {
//         rasterizer_state_impl = wined3d_rasterizer_state_get_parent(wined3d_state);
//         ID3D10RasterizerState_AddRef(*rasterizer_state = &rasterizer_state_impl->ID3D10RasterizerState_iface);
//     }
//     else
//     {
//         *rasterizer_state = NULL;
//     }
//     wined3d_mutex_unlock();
// }
//
// static void STDMETHODCALLTYPE d3d10_device_RSGetViewports(ID3D10Device1 *iface,
//         UINT *viewport_count, D3D10_VIEWPORT *viewports)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct wined3d_viewport wined3d_vp[WINED3D_MAX_VIEWPORTS];
//     unsigned int actual_count = ARRAY_SIZE(wined3d_vp), i;
//
//     TRACE("iface %p, viewport_count %p, viewports %p.\n", iface, viewport_count, viewports);
//
//     if (!viewport_count)
//         return;
//
//     wined3d_mutex_lock();
//     wined3d_device_context_get_viewports(device->immediate_context.wined3d_context,
//             &actual_count, viewports ? wined3d_vp : NULL);
//     wined3d_mutex_unlock();
//
//     if (!viewports)
//     {
//         *viewport_count = actual_count;
//         return;
//     }
//
//     if (*viewport_count > actual_count)
//         memset(&viewports[actual_count], 0, (*viewport_count - actual_count) * sizeof(*viewports));
//
//     *viewport_count = min(actual_count, *viewport_count);
//     for (i = 0; i < *viewport_count; ++i)
//     {
//         viewports[i].TopLeftX = wined3d_vp[i].x;
//         viewports[i].TopLeftY = wined3d_vp[i].y;
//         viewports[i].Width = wined3d_vp[i].width;
//         viewports[i].Height = wined3d_vp[i].height;
//         viewports[i].MinDepth = wined3d_vp[i].min_z;
//         viewports[i].MaxDepth = wined3d_vp[i].max_z;
//     }
// }
//
// static void STDMETHODCALLTYPE d3d10_device_RSGetScissorRects(ID3D10Device1 *iface, UINT *rect_count, D3D10_RECT *rects)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     unsigned int actual_count;
//
//     TRACE("iface %p, rect_count %p, rects %p.\n", iface, rect_count, rects);
//
//     if (!rect_count)
//         return;
//
//     actual_count = *rect_count;
//
//     wined3d_mutex_lock();
//     wined3d_device_context_get_scissor_rects(device->immediate_context.wined3d_context, &actual_count, rects);
//     wined3d_mutex_unlock();
//
//     if (!rects)
//     {
//         *rect_count = actual_count;
//         return;
//     }
//
//     if (*rect_count > actual_count)
//         memset(&rects[actual_count], 0, (*rect_count - actual_count) * sizeof(*rects));
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_GetDeviceRemovedReason(ID3D10Device1 *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     /* In the current implementation the device is never removed, so we can
//      * just return S_OK here. */
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_SetExceptionMode(ID3D10Device1 *iface, UINT flags)
// {
//     FIXME("iface %p, flags %#x stub!\n", iface, flags);
//
//     return E_NOTIMPL;
// }
//
// static UINT STDMETHODCALLTYPE d3d10_device_GetExceptionMode(ID3D10Device1 *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_GetPrivateData(ID3D10Device1 *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d11_device_GetPrivateData(&device->ID3D11Device2_iface, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_SetPrivateData(ID3D10Device1 *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d11_device_SetPrivateData(&device->ID3D11Device2_iface, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_SetPrivateDataInterface(ID3D10Device1 *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d11_device_SetPrivateDataInterface(&device->ID3D11Device2_iface, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_ClearState(ID3D10Device1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     d3d11_device_context_ClearState(&device->immediate_context.ID3D11DeviceContext1_iface);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_Flush(ID3D10Device1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     wined3d_device_context_flush(device->immediate_context.wined3d_context);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateBuffer(ID3D10Device1 *iface,
//         const D3D10_BUFFER_DESC *desc, const D3D10_SUBRESOURCE_DATA *data, ID3D10Buffer **buffer)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     D3D11_BUFFER_DESC d3d11_desc;
//     struct d3d_buffer *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, buffer %p.\n", iface, desc, data, buffer);
//
//     d3d11_desc.ByteWidth = desc->ByteWidth;
//     d3d11_desc.Usage = d3d11_usage_from_d3d10_usage(desc->Usage);
//     d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags(desc->BindFlags);
//     d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags(desc->CPUAccessFlags);
//     d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags(desc->MiscFlags);
//     d3d11_desc.StructureByteStride = 0;
//
//     if (FAILED(hr = d3d_buffer_create(device, &d3d11_desc, (const D3D11_SUBRESOURCE_DATA *)data, &object)))
//         return hr;
//
//     *buffer = &object->ID3D10Buffer_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateTexture1D(ID3D10Device1 *iface,
//         const D3D10_TEXTURE1D_DESC *desc, const D3D10_SUBRESOURCE_DATA *data, ID3D10Texture1D **texture)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     D3D11_TEXTURE1D_DESC d3d11_desc;
//     struct d3d_texture1d *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, texture %p.\n", iface, desc, data, texture);
//
//     d3d11_desc.Width = desc->Width;
//     d3d11_desc.MipLevels = desc->MipLevels;
//     d3d11_desc.ArraySize = desc->ArraySize;
//     d3d11_desc.Format = desc->Format;
//     d3d11_desc.Usage = d3d11_usage_from_d3d10_usage(desc->Usage);
//     d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags(desc->BindFlags);
//     d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags(desc->CPUAccessFlags);
//     d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags(desc->MiscFlags);
//
//     if (FAILED(hr = d3d_texture1d_create(device, &d3d11_desc, (const D3D11_SUBRESOURCE_DATA *)data, &object)))
//         return hr;
//
//     *texture = &object->ID3D10Texture1D_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateTexture2D(ID3D10Device1 *iface,
//         const D3D10_TEXTURE2D_DESC *desc, const D3D10_SUBRESOURCE_DATA *data,
//         ID3D10Texture2D **texture)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     D3D11_TEXTURE2D_DESC d3d11_desc;
//     struct d3d_texture2d *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, texture %p.\n", iface, desc, data, texture);
//
//     d3d11_desc.Width = desc->Width;
//     d3d11_desc.Height = desc->Height;
//     d3d11_desc.MipLevels = desc->MipLevels;
//     d3d11_desc.ArraySize = desc->ArraySize;
//     d3d11_desc.Format = desc->Format;
//     d3d11_desc.SampleDesc = desc->SampleDesc;
//     d3d11_desc.Usage = d3d11_usage_from_d3d10_usage(desc->Usage);
//     d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags(desc->BindFlags);
//     d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags(desc->CPUAccessFlags);
//     d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags(desc->MiscFlags);
//
//     if (FAILED(hr = d3d_texture2d_create(device, &d3d11_desc, NULL, (const D3D11_SUBRESOURCE_DATA *)data, &object)))
//         return hr;
//
//     *texture = &object->ID3D10Texture2D_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateTexture3D(ID3D10Device1 *iface,
//         const D3D10_TEXTURE3D_DESC *desc, const D3D10_SUBRESOURCE_DATA *data,
//         ID3D10Texture3D **texture)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     D3D11_TEXTURE3D_DESC d3d11_desc;
//     struct d3d_texture3d *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, data %p, texture %p.\n", iface, desc, data, texture);
//
//     d3d11_desc.Width = desc->Width;
//     d3d11_desc.Height = desc->Height;
//     d3d11_desc.Depth = desc->Depth;
//     d3d11_desc.MipLevels = desc->MipLevels;
//     d3d11_desc.Format = desc->Format;
//     d3d11_desc.Usage = d3d11_usage_from_d3d10_usage(desc->Usage);
//     d3d11_desc.BindFlags = d3d11_bind_flags_from_d3d10_bind_flags(desc->BindFlags);
//     d3d11_desc.CPUAccessFlags = d3d11_cpu_access_flags_from_d3d10_cpu_access_flags(desc->CPUAccessFlags);
//     d3d11_desc.MiscFlags = d3d11_resource_misc_flags_from_d3d10_resource_misc_flags(desc->MiscFlags);
//
//     if (FAILED(hr = d3d_texture3d_create(device, &d3d11_desc, (const D3D11_SUBRESOURCE_DATA *)data, &object)))
//         return hr;
//
//     *texture = &object->ID3D10Texture3D_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateShaderResourceView1(ID3D10Device1 *iface,
//         ID3D10Resource *resource, const D3D10_SHADER_RESOURCE_VIEW_DESC1 *desc, ID3D10ShaderResourceView1 **view)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_shader_resource_view *object;
//     ID3D11Resource *d3d11_resource;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (!resource)
//         return E_INVALIDARG;
//
//     if (FAILED(hr = ID3D10Resource_QueryInterface(resource, &IID_ID3D11Resource, (void **)&d3d11_resource)))
//     {
//         ERR("Resource does not implement ID3D11Resource.\n");
//         return E_FAIL;
//     }
//
//     hr = d3d_shader_resource_view_create(device, d3d11_resource, (const D3D11_SHADER_RESOURCE_VIEW_DESC *)desc,
//             &object);
//     ID3D11Resource_Release(d3d11_resource);
//     if (FAILED(hr))
//         return hr;
//
//     *view = &object->ID3D10ShaderResourceView1_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateShaderResourceView(ID3D10Device1 *iface,
//         ID3D10Resource *resource, const D3D10_SHADER_RESOURCE_VIEW_DESC *desc, ID3D10ShaderResourceView **view)
// {
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     return d3d10_device_CreateShaderResourceView1(iface, resource,
//             (const D3D10_SHADER_RESOURCE_VIEW_DESC1 *)desc, (ID3D10ShaderResourceView1 **)view);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateRenderTargetView(ID3D10Device1 *iface,
//         ID3D10Resource *resource, const D3D10_RENDER_TARGET_VIEW_DESC *desc, ID3D10RenderTargetView **view)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_rendertarget_view *object;
//     ID3D11Resource *d3d11_resource;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (!resource)
//         return E_INVALIDARG;
//
//     if (FAILED(hr = ID3D10Resource_QueryInterface(resource, &IID_ID3D11Resource, (void **)&d3d11_resource)))
//     {
//         ERR("Resource does not implement ID3D11Resource.\n");
//         return E_FAIL;
//     }
//
//     hr = d3d_rendertarget_view_create(device, d3d11_resource, (const D3D11_RENDER_TARGET_VIEW_DESC *)desc, &object);
//     ID3D11Resource_Release(d3d11_resource);
//     if (FAILED(hr))
//         return hr;
//
//     *view = &object->ID3D10RenderTargetView_iface;
//
//     return S_OK;
// }
//
// static D3D11_DSV_DIMENSION d3d11_dsv_dimension_from_d3d10(D3D10_DSV_DIMENSION dim)
// {
//     return (D3D11_DSV_DIMENSION)dim;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateDepthStencilView(ID3D10Device1 *iface,
//         ID3D10Resource *resource, const D3D10_DEPTH_STENCIL_VIEW_DESC *desc, ID3D10DepthStencilView **view)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     D3D11_DEPTH_STENCIL_VIEW_DESC d3d11_desc;
//     struct d3d_depthstencil_view *object;
//     ID3D11Resource *d3d11_resource;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (desc)
//     {
//         d3d11_desc.Format = desc->Format;
//         d3d11_desc.ViewDimension = d3d11_dsv_dimension_from_d3d10(desc->ViewDimension);
//         d3d11_desc.Flags = 0;
//         memcpy(&d3d11_desc.u, &desc->u, sizeof(d3d11_desc.u));
//     }
//
//     if (FAILED(hr = ID3D10Resource_QueryInterface(resource, &IID_ID3D11Resource, (void **)&d3d11_resource)))
//     {
//         ERR("Resource does not implement ID3D11Resource.\n");
//         return E_FAIL;
//     }
//
//     hr = d3d_depthstencil_view_create(device, d3d11_resource, desc ? &d3d11_desc : NULL, &object);
//     ID3D11Resource_Release(d3d11_resource);
//     if (FAILED(hr))
//         return hr;
//
//     *view = &object->ID3D10DepthStencilView_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateInputLayout(ID3D10Device1 *iface,
//         const D3D10_INPUT_ELEMENT_DESC *element_descs, UINT element_count,
//         const void *shader_byte_code, SIZE_T shader_byte_code_length,
//         ID3D10InputLayout **input_layout)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_input_layout *object;
//     HRESULT hr;
//
//     TRACE("iface %p, element_descs %p, element_count %u, shader_byte_code %p, "
//             "shader_byte_code_length %Iu, input_layout %p.\n",
//             iface, element_descs, element_count, shader_byte_code,
//             shader_byte_code_length, input_layout);
//
//     if (FAILED(hr = d3d_input_layout_create(device, (const D3D11_INPUT_ELEMENT_DESC *)element_descs, element_count,
//             shader_byte_code, shader_byte_code_length, &object)))
//         return hr;
//
//     *input_layout = &object->ID3D10InputLayout_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateVertexShader(ID3D10Device1 *iface,
//         const void *byte_code, SIZE_T byte_code_length, ID3D10VertexShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_vertex_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, shader %p.\n",
//             iface, byte_code, byte_code_length, shader);
//
//     *shader = NULL;
//
//     if (FAILED(hr = d3d_vertex_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D10VertexShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateGeometryShader(ID3D10Device1 *iface,
//         const void *byte_code, SIZE_T byte_code_length, ID3D10GeometryShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_geometry_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, shader %p.\n",
//             iface, byte_code, byte_code_length, shader);
//
//     *shader = NULL;
//
//     if (FAILED(hr = d3d_geometry_shader_create(device, byte_code, byte_code_length,
//             NULL, 0, NULL, 0, 0, &object)))
//         return hr;
//
//     *shader = &object->ID3D10GeometryShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateGeometryShaderWithStreamOutput(ID3D10Device1 *iface,
//         const void *byte_code, SIZE_T byte_code_length, const D3D10_SO_DECLARATION_ENTRY *output_stream_decls,
//         UINT output_stream_decl_count, UINT output_stream_stride, ID3D10GeometryShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     D3D11_SO_DECLARATION_ENTRY *so_entries = NULL;
//     struct d3d_geometry_shader *object;
//     unsigned int i, stride_count = 1;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, output_stream_decls %p, "
//             "output_stream_decl_count %u, output_stream_stride %u, shader %p.\n",
//             iface, byte_code, byte_code_length, output_stream_decls,
//             output_stream_decl_count, output_stream_stride, shader);
//
//     *shader = NULL;
//
//     if (!output_stream_decl_count && output_stream_stride)
//     {
//         WARN("Stride must be 0 when declaration entry count is 0.\n");
//         return E_INVALIDARG;
//     }
//
//     if (output_stream_decl_count
//             && !(so_entries = calloc(output_stream_decl_count, sizeof(*so_entries))))
//     {
//         ERR("Failed to allocate D3D11 SO declaration array memory.\n");
//         return E_OUTOFMEMORY;
//     }
//
//     for (i = 0; i < output_stream_decl_count; ++i)
//     {
//         so_entries[i].Stream = 0;
//         so_entries[i].SemanticName = output_stream_decls[i].SemanticName;
//         so_entries[i].SemanticIndex = output_stream_decls[i].SemanticIndex;
//         so_entries[i].StartComponent = output_stream_decls[i].StartComponent;
//         so_entries[i].ComponentCount = output_stream_decls[i].ComponentCount;
//         so_entries[i].OutputSlot = output_stream_decls[i].OutputSlot;
//
//         if (output_stream_decls[i].OutputSlot)
//         {
//             stride_count = 0;
//             if (output_stream_stride)
//             {
//                 WARN("Stride must be 0 when multiple output slots are used.\n");
//                 free(so_entries);
//                 return E_INVALIDARG;
//             }
//         }
//     }
//
//     hr = d3d_geometry_shader_create(device, byte_code, byte_code_length,
//             so_entries, output_stream_decl_count, &output_stream_stride, stride_count, 0, &object);
//     free(so_entries);
//     if (FAILED(hr))
//         return hr;
//
//     *shader = &object->ID3D10GeometryShader_iface;
//
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreatePixelShader(ID3D10Device1 *iface,
//         const void *byte_code, SIZE_T byte_code_length, ID3D10PixelShader **shader)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_pixel_shader *object;
//     HRESULT hr;
//
//     TRACE("iface %p, byte_code %p, byte_code_length %Iu, shader %p.\n",
//             iface, byte_code, byte_code_length, shader);
//
//     *shader = NULL;
//
//     if (FAILED(hr = d3d_pixel_shader_create(device, byte_code, byte_code_length, &object)))
//         return hr;
//
//     *shader = &object->ID3D10PixelShader_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateBlendState1(ID3D10Device1 *iface,
//         const D3D10_BLEND_DESC1 *desc, ID3D10BlendState1 **blend_state)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     ID3D11BlendState *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, blend_state %p.\n", iface, desc, blend_state);
//
//     if (FAILED(hr = d3d11_device_CreateBlendState(&device->ID3D11Device2_iface, (const D3D11_BLEND_DESC *)desc, &object)))
//         return hr;
//
//     *blend_state = &impl_from_ID3D11BlendState1((ID3D11BlendState1 *)object)->ID3D10BlendState1_iface;
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateBlendState(ID3D10Device1 *iface,
//         const D3D10_BLEND_DESC *desc, ID3D10BlendState **blend_state)
// {
//     D3D10_BLEND_DESC1 d3d10_1_desc;
//     unsigned int i;
//
//     TRACE("iface %p, desc %p, blend_state %p.\n", iface, desc, blend_state);
//
//     if (!desc)
//         return E_INVALIDARG;
//
//     d3d10_1_desc.AlphaToCoverageEnable = desc->AlphaToCoverageEnable;
//     d3d10_1_desc.IndependentBlendEnable = FALSE;
//     for (i = 0; i < D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT - 1; ++i)
//     {
//         if (desc->BlendEnable[i] != desc->BlendEnable[i + 1]
//                 || desc->RenderTargetWriteMask[i] != desc->RenderTargetWriteMask[i + 1])
//             d3d10_1_desc.IndependentBlendEnable = TRUE;
//     }
//
//     for (i = 0; i < D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT; ++i)
//     {
//         d3d10_1_desc.RenderTarget[i].BlendEnable = desc->BlendEnable[i];
//         d3d10_1_desc.RenderTarget[i].SrcBlend = desc->SrcBlend;
//         d3d10_1_desc.RenderTarget[i].DestBlend = desc->DestBlend;
//         d3d10_1_desc.RenderTarget[i].BlendOp = desc->BlendOp;
//         d3d10_1_desc.RenderTarget[i].SrcBlendAlpha = desc->SrcBlendAlpha;
//         d3d10_1_desc.RenderTarget[i].DestBlendAlpha = desc->DestBlendAlpha;
//         d3d10_1_desc.RenderTarget[i].BlendOpAlpha = desc->BlendOpAlpha;
//         d3d10_1_desc.RenderTarget[i].RenderTargetWriteMask = desc->RenderTargetWriteMask[i];
//     }
//
//     return d3d10_device_CreateBlendState1(iface, &d3d10_1_desc, (ID3D10BlendState1 **)blend_state);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateDepthStencilState(ID3D10Device1 *iface,
//         const D3D10_DEPTH_STENCIL_DESC *desc, ID3D10DepthStencilState **depth_stencil_state)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_depthstencil_state *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, depth_stencil_state %p.\n", iface, desc, depth_stencil_state);
//
//     if (FAILED(hr = d3d_depthstencil_state_create(device, (const D3D11_DEPTH_STENCIL_DESC *)desc, &object)))
//         return hr;
//
//     *depth_stencil_state = &object->ID3D10DepthStencilState_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateRasterizerState(ID3D10Device1 *iface,
//         const D3D10_RASTERIZER_DESC *desc, ID3D10RasterizerState **rasterizer_state)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_rasterizer_state *object;
//     D3D11_RASTERIZER_DESC1 desc1;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, rasterizer_state %p.\n", iface, desc, rasterizer_state);
//
//     if (!desc)
//         return E_INVALIDARG;
//
//     memcpy(&desc1, desc, sizeof(*desc));
//     desc1.ForcedSampleCount = 0;
//
//     if (FAILED(hr = d3d_rasterizer_state_create(device, &desc1, &object)))
//         return hr;
//
//     *rasterizer_state = &object->ID3D10RasterizerState_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateSamplerState(ID3D10Device1 *iface,
//         const D3D10_SAMPLER_DESC *desc, ID3D10SamplerState **sampler_state)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_sampler_state *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, sampler_state %p.\n", iface, desc, sampler_state);
//
//     if (FAILED(hr = d3d_sampler_state_create(device, (const D3D11_SAMPLER_DESC *)desc, &object)))
//         return hr;
//
//     *sampler_state = &object->ID3D10SamplerState_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateQuery(ID3D10Device1 *iface,
//         const D3D10_QUERY_DESC *desc, ID3D10Query **query)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_query *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, query %p.\n", iface, desc, query);
//
//     if (FAILED(hr = d3d_query_create(device, (const D3D11_QUERY_DESC *)desc, FALSE, &object)))
//         return hr;
//
//     if (query)
//     {
//         *query = &object->ID3D10Query_iface;
//         return S_OK;
//     }
//
//     ID3D10Query_Release(&object->ID3D10Query_iface);
//     return S_FALSE;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreatePredicate(ID3D10Device1 *iface,
//         const D3D10_QUERY_DESC *desc, ID3D10Predicate **predicate)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//     struct d3d_query *object;
//     HRESULT hr;
//
//     TRACE("iface %p, desc %p, predicate %p.\n", iface, desc, predicate);
//
//     if (FAILED(hr = d3d_query_create(device, (const D3D11_QUERY_DESC *)desc, TRUE, &object)))
//         return hr;
//
//     if (predicate)
//     {
//         *predicate = (ID3D10Predicate *)&object->ID3D10Query_iface;
//         return S_OK;
//     }
//
//     ID3D10Query_Release(&object->ID3D10Query_iface);
//     return S_FALSE;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CreateCounter(ID3D10Device1 *iface,
//         const D3D10_COUNTER_DESC *desc, ID3D10Counter **counter)
// {
//     FIXME("iface %p, desc %p, counter %p stub!\n", iface, desc, counter);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CheckFormatSupport(ID3D10Device1 *iface,
//         DXGI_FORMAT format, UINT *format_support)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, format %s, format_support %p.\n",
//             iface, debug_dxgi_format(format), format_support);
//
//     return d3d11_device_CheckFormatSupport(&device->ID3D11Device2_iface, format, format_support);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CheckMultisampleQualityLevels(ID3D10Device1 *iface,
//         DXGI_FORMAT format, UINT sample_count, UINT *quality_level_count)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p, format %s, sample_count %u, quality_level_count %p.\n",
//             iface, debug_dxgi_format(format), sample_count, quality_level_count);
//
//     return d3d11_device_CheckMultisampleQualityLevels(&device->ID3D11Device2_iface, format,
//             sample_count, quality_level_count);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_CheckCounterInfo(ID3D10Device1 *iface, D3D10_COUNTER_INFO *counter_info)
// {
//     FIXME("iface %p, counter_info %p stub!\n", iface, counter_info);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_CheckCounter(ID3D10Device1 *iface,
//         const D3D10_COUNTER_DESC *desc, D3D10_COUNTER_TYPE *type, UINT *active_counters, char *name,
//         UINT *name_length, char *units, UINT *units_length, char *description, UINT *description_length)
// {
//     FIXME("iface %p, desc %p, type %p, active_counters %p, name %p, name_length %p, "
//             "units %p, units_length %p, description %p, description_length %p stub!\n",
//             iface, desc, type, active_counters, name, name_length,
//             units, units_length, description, description_length);
//
//     return E_NOTIMPL;
// }
//
// static UINT STDMETHODCALLTYPE d3d10_device_GetCreationFlags(ID3D10Device1 *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_device_OpenSharedResource(ID3D10Device1 *iface,
//         HANDLE resource_handle, REFIID guid, void **resource)
// {
//     FIXME("iface %p, resource_handle %p, guid %s, resource %p stub!\n",
//             iface, resource_handle, debugstr_guid(guid), resource);
//
//     return E_NOTIMPL;
// }
//
// static void STDMETHODCALLTYPE d3d10_device_SetTextFilterSize(ID3D10Device1 *iface, UINT width, UINT height)
// {
//     FIXME("iface %p, width %u, height %u stub!\n", iface, width, height);
// }
//
// static void STDMETHODCALLTYPE d3d10_device_GetTextFilterSize(ID3D10Device1 *iface, UINT *width, UINT *height)
// {
//     FIXME("iface %p, width %p, height %p stub!\n", iface, width, height);
// }
//
// static D3D10_FEATURE_LEVEL1 d3d10_feature_level1_from_d3d_feature_level(D3D_FEATURE_LEVEL level)
// {
//     return (D3D10_FEATURE_LEVEL1)level;
// }
//
// static D3D10_FEATURE_LEVEL1 STDMETHODCALLTYPE d3d10_device_GetFeatureLevel(ID3D10Device1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Device(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d10_feature_level1_from_d3d_feature_level(device->state->feature_level);
// }
//
// static const struct ID3D10Device1Vtbl d3d10_device1_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_device_QueryInterface,
//     d3d10_device_AddRef,
//     d3d10_device_Release,
//     /* ID3D10Device methods */
//     d3d10_device_VSSetConstantBuffers,
//     d3d10_device_PSSetShaderResources,
//     d3d10_device_PSSetShader,
//     d3d10_device_PSSetSamplers,
//     d3d10_device_VSSetShader,
//     d3d10_device_DrawIndexed,
//     d3d10_device_Draw,
//     d3d10_device_PSSetConstantBuffers,
//     d3d10_device_IASetInputLayout,
//     d3d10_device_IASetVertexBuffers,
//     d3d10_device_IASetIndexBuffer,
//     d3d10_device_DrawIndexedInstanced,
//     d3d10_device_DrawInstanced,
//     d3d10_device_GSSetConstantBuffers,
//     d3d10_device_GSSetShader,
//     d3d10_device_IASetPrimitiveTopology,
//     d3d10_device_VSSetShaderResources,
//     d3d10_device_VSSetSamplers,
//     d3d10_device_SetPredication,
//     d3d10_device_GSSetShaderResources,
//     d3d10_device_GSSetSamplers,
//     d3d10_device_OMSetRenderTargets,
//     d3d10_device_OMSetBlendState,
//     d3d10_device_OMSetDepthStencilState,
//     d3d10_device_SOSetTargets,
//     d3d10_device_DrawAuto,
//     d3d10_device_RSSetState,
//     d3d10_device_RSSetViewports,
//     d3d10_device_RSSetScissorRects,
//     d3d10_device_CopySubresourceRegion,
//     d3d10_device_CopyResource,
//     d3d10_device_UpdateSubresource,
//     d3d10_device_ClearRenderTargetView,
//     d3d10_device_ClearDepthStencilView,
//     d3d10_device_GenerateMips,
//     d3d10_device_ResolveSubresource,
//     d3d10_device_VSGetConstantBuffers,
//     d3d10_device_PSGetShaderResources,
//     d3d10_device_PSGetShader,
//     d3d10_device_PSGetSamplers,
//     d3d10_device_VSGetShader,
//     d3d10_device_PSGetConstantBuffers,
//     d3d10_device_IAGetInputLayout,
//     d3d10_device_IAGetVertexBuffers,
//     d3d10_device_IAGetIndexBuffer,
//     d3d10_device_GSGetConstantBuffers,
//     d3d10_device_GSGetShader,
//     d3d10_device_IAGetPrimitiveTopology,
//     d3d10_device_VSGetShaderResources,
//     d3d10_device_VSGetSamplers,
//     d3d10_device_GetPredication,
//     d3d10_device_GSGetShaderResources,
//     d3d10_device_GSGetSamplers,
//     d3d10_device_OMGetRenderTargets,
//     d3d10_device_OMGetBlendState,
//     d3d10_device_OMGetDepthStencilState,
//     d3d10_device_SOGetTargets,
//     d3d10_device_RSGetState,
//     d3d10_device_RSGetViewports,
//     d3d10_device_RSGetScissorRects,
//     d3d10_device_GetDeviceRemovedReason,
//     d3d10_device_SetExceptionMode,
//     d3d10_device_GetExceptionMode,
//     d3d10_device_GetPrivateData,
//     d3d10_device_SetPrivateData,
//     d3d10_device_SetPrivateDataInterface,
//     d3d10_device_ClearState,
//     d3d10_device_Flush,
//     d3d10_device_CreateBuffer,
//     d3d10_device_CreateTexture1D,
//     d3d10_device_CreateTexture2D,
//     d3d10_device_CreateTexture3D,
//     d3d10_device_CreateShaderResourceView,
//     d3d10_device_CreateRenderTargetView,
//     d3d10_device_CreateDepthStencilView,
//     d3d10_device_CreateInputLayout,
//     d3d10_device_CreateVertexShader,
//     d3d10_device_CreateGeometryShader,
//     d3d10_device_CreateGeometryShaderWithStreamOutput,
//     d3d10_device_CreatePixelShader,
//     d3d10_device_CreateBlendState,
//     d3d10_device_CreateDepthStencilState,
//     d3d10_device_CreateRasterizerState,
//     d3d10_device_CreateSamplerState,
//     d3d10_device_CreateQuery,
//     d3d10_device_CreatePredicate,
//     d3d10_device_CreateCounter,
//     d3d10_device_CheckFormatSupport,
//     d3d10_device_CheckMultisampleQualityLevels,
//     d3d10_device_CheckCounterInfo,
//     d3d10_device_CheckCounter,
//     d3d10_device_GetCreationFlags,
//     d3d10_device_OpenSharedResource,
//     d3d10_device_SetTextFilterSize,
//     d3d10_device_GetTextFilterSize,
//     d3d10_device_CreateShaderResourceView1,
//     d3d10_device_CreateBlendState1,
//     d3d10_device_GetFeatureLevel,
// };
//
// static const struct IUnknownVtbl d3d_device_inner_unknown_vtbl =
// {
//     /* IUnknown methods */
//     d3d_device_inner_QueryInterface,
//     d3d_device_inner_AddRef,
//     d3d_device_inner_Release,
// };
//
// /* ID3D10Multithread methods */
//
// static inline struct d3d_device *impl_from_ID3D10Multithread(ID3D10Multithread *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_device, ID3D10Multithread_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_multithread_QueryInterface(ID3D10Multithread *iface, REFIID iid, void **out)
// {
//     struct d3d_device *device = impl_from_ID3D10Multithread(iface);
//
//     TRACE("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
//
//     return IUnknown_QueryInterface(device->outer_unk, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_multithread_AddRef(ID3D10Multithread *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Multithread(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return IUnknown_AddRef(device->outer_unk);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_multithread_Release(ID3D10Multithread *iface)
// {
//     struct d3d_device *device = impl_from_ID3D10Multithread(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return IUnknown_Release(device->outer_unk);
// }
//
// static void STDMETHODCALLTYPE d3d10_multithread_Enter(ID3D10Multithread *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     wined3d_mutex_lock();
// }
//
// static void STDMETHODCALLTYPE d3d10_multithread_Leave(ID3D10Multithread *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     wined3d_mutex_unlock();
// }
//
// static BOOL STDMETHODCALLTYPE d3d10_multithread_SetMultithreadProtected(ID3D10Multithread *iface, BOOL enable)
// {
//     FIXME("iface %p, enable %#x stub!\n", iface, enable);
//
//     return TRUE;
// }
//
// static BOOL STDMETHODCALLTYPE d3d10_multithread_GetMultithreadProtected(ID3D10Multithread *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return TRUE;
// }
//
// static const struct ID3D10MultithreadVtbl d3d10_multithread_vtbl =
// {
//     d3d10_multithread_QueryInterface,
//     d3d10_multithread_AddRef,
//     d3d10_multithread_Release,
//     d3d10_multithread_Enter,
//     d3d10_multithread_Leave,
//     d3d10_multithread_SetMultithreadProtected,
//     d3d10_multithread_GetMultithreadProtected,
// };
//
// static struct d3d_device *impl_from_ID3D11VideoDevice1(ID3D11VideoDevice1 *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_device, ID3D11VideoDevice1_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_QueryInterface(ID3D11VideoDevice1 *iface,
//         REFIID iid, void **out)
// {
//     struct d3d_device *device = impl_from_ID3D11VideoDevice1(iface);
//     return IUnknown_QueryInterface(device->outer_unk, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_device_AddRef(ID3D11VideoDevice1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D11VideoDevice1(iface);
//     return IUnknown_AddRef(device->outer_unk);
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_device_Release(ID3D11VideoDevice1 *iface)
// {
//     struct d3d_device *device = impl_from_ID3D11VideoDevice1(iface);
//     return IUnknown_Release(device->outer_unk);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateVideoDecoder(ID3D11VideoDevice1 *iface,
//         const D3D11_VIDEO_DECODER_DESC *desc, const D3D11_VIDEO_DECODER_CONFIG *config, ID3D11VideoDecoder **decoder)
// {
//     struct d3d_device *device = impl_from_ID3D11VideoDevice1(iface);
//     struct d3d_video_decoder *object;
//     HRESULT hr;
//
//     FIXME("iface %p, desc %p, config %p, decoder %p, stub!\n", iface, desc, config, decoder);
//
//     if (FAILED(hr = d3d_video_decoder_create(device, desc, config, &object)))
//         return hr;
//
//     *decoder = &object->ID3D11VideoDecoder_iface;
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateVideoProcessor(ID3D11VideoDevice1 *iface,
//         ID3D11VideoProcessorEnumerator *enumerator, UINT rate_conversion_index, ID3D11VideoProcessor **processor)
// {
//     FIXME("iface %p, enumerator %p, rate_conversion_index %u, processor %p, stub!\n",
//             iface, enumerator, rate_conversion_index, processor);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateAuthenticatedChannel(ID3D11VideoDevice1 *iface,
//         D3D11_AUTHENTICATED_CHANNEL_TYPE type, ID3D11AuthenticatedChannel **channel)
// {
//     FIXME("iface %p, type %#x, channel %p, stub!\n", iface, type, channel);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateCryptoSession(ID3D11VideoDevice1 *iface,
//         const GUID *encryption_type, const GUID *profile, const GUID *key_exchange_type,
//         ID3D11CryptoSession **session)
// {
//     FIXME("iface %p, encryption_type %s, profile %s, key_exchange_type %s, session %p, stub!\n",
//             iface, debugstr_guid(encryption_type), debugstr_guid(profile), debugstr_guid(key_exchange_type), session);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateVideoDecoderOutputView(ID3D11VideoDevice1 *iface,
//         ID3D11Resource *resource, const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *desc, ID3D11VideoDecoderOutputView **view)
// {
//     struct d3d_device *device = impl_from_ID3D11VideoDevice1(iface);
//     struct d3d_video_decoder_output_view *object;
//     HRESULT hr;
//
//     TRACE("iface %p, resource %p, desc %p, view %p.\n", iface, resource, desc, view);
//
//     *view = NULL;
//
//     if (!resource)
//         return E_INVALIDARG;
//
//     if (FAILED(hr = d3d_video_decoder_output_view_create(device, resource, desc, &object)))
//         return hr;
//
//     *view = &object->ID3D11VideoDecoderOutputView_iface;
//
//     return S_OK;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateVideoProcessorInputView(
//         ID3D11VideoDevice1 *iface, ID3D11Resource *resource, ID3D11VideoProcessorEnumerator *enumerator,
//         const D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC *desc, ID3D11VideoProcessorInputView **view)
// {
//     FIXME("iface %p, resource %p, enumerator %p, desc %p, view %p, stub!\n", iface, resource, enumerator, desc, view);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateVideoProcessorOutputView(
//         ID3D11VideoDevice1 *iface, ID3D11Resource *resource, ID3D11VideoProcessorEnumerator *enumerator,
//         const D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC *desc, ID3D11VideoProcessorOutputView **view)
// {
//     FIXME("iface %p, resource %p, enumerator %p, desc %p, view %p, stub!\n", iface, resource, enumerator, desc, view);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CreateVideoProcessorEnumerator(ID3D11VideoDevice1 *iface,
//         const D3D11_VIDEO_PROCESSOR_CONTENT_DESC *desc, ID3D11VideoProcessorEnumerator **enumerator)
// {
//     FIXME("iface %p, desc %p, enumerator %p, stub!\n", iface, desc, enumerator);
//     return E_NOTIMPL;
// }
//
// static UINT STDMETHODCALLTYPE d3d11_video_device_GetVideoDecoderProfileCount(ID3D11VideoDevice1 *iface)
// {
//     FIXME("iface %p, stub!\n", iface);
//     return 0;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_GetVideoDecoderProfile(
//         ID3D11VideoDevice1 *iface, UINT index, GUID *profile)
// {
//     FIXME("iface %p, index %u, profile %p, stub!\n", iface, index, profile);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CheckVideoDecoderFormat(
//         ID3D11VideoDevice1 *iface, const GUID *profile, DXGI_FORMAT format, BOOL *supported)
// {
//     FIXME("iface %p, profile %s, format %#x, supported %p, stub!\n", iface, debugstr_guid(profile), format, supported);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_GetVideoDecoderConfigCount(ID3D11VideoDevice1 *iface,
//         const D3D11_VIDEO_DECODER_DESC *desc, UINT *count)
// {
//     FIXME("iface %p, desc %p, count %p, stub!\n", iface, desc, count);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_GetVideoDecoderConfig(ID3D11VideoDevice1 *iface,
//         const D3D11_VIDEO_DECODER_DESC *desc, UINT index, D3D11_VIDEO_DECODER_CONFIG *config)
// {
//     FIXME("iface %p, desc %p, index %u, config %p, stub!\n", iface, desc, index, config);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_GetContentProtectionCaps(ID3D11VideoDevice1 *iface,
//         const GUID *encryption_type, const GUID *profile, D3D11_VIDEO_CONTENT_PROTECTION_CAPS *caps)
// {
//     FIXME("iface %p, encryption_type %s, profile %s, caps %p, stub!\n",
//             iface, debugstr_guid(encryption_type), debugstr_guid(profile), caps);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CheckCryptoKeyExchange(ID3D11VideoDevice1 *iface,
//         const GUID *encryption_type, const GUID *profile, UINT index, GUID *key_exchange_type)
// {
//     FIXME("iface %p, encryption_type %s, profile %s, index %u, key_exchange_type %p, stub!\n",
//             iface, debugstr_guid(encryption_type), debugstr_guid(profile), index, key_exchange_type);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_SetPrivateData(
//         ID3D11VideoDevice1 *iface, REFGUID guid, UINT size, const void *data)
// {
//     TRACE("iface %p, guid %s, size %u, data %p.\n", iface, debugstr_guid(guid), size, data);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_SetPrivateDataInterface(
//         ID3D11VideoDevice1 *iface, REFGUID guid, const IUnknown *data)
// {
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_GetCryptoSessionPrivateDataSize(
//         ID3D11VideoDevice1 *iface, const GUID *encryption_type, const GUID *profile,
//         const GUID *key_exchange_type, UINT *input_size, UINT *output_size)
// {
//     FIXME("iface %p, encryption_type %s, profile %s, key_exchange_type %s, input_size %p, output_size %p, stub!\n",
//             iface, debugstr_guid(encryption_type), debugstr_guid(profile),
//             debugstr_guid(key_exchange_type), input_size, output_size);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_GetVideoDecoderCaps(
//         ID3D11VideoDevice1 *iface, const GUID *profile, UINT width, UINT height,
//         const DXGI_RATIONAL *framerate, UINT bitrate, const GUID *encryption_type, UINT *caps)
// {
//     TRACE("iface %p, profile %s, width %u, height %u, framerate %u/%u, bitrate %u, encryption_type %s, caps %p, stub!\n",
//             iface, debugstr_guid(profile), width, height, framerate->Numerator, framerate->Denominator,
//             bitrate, debugstr_guid(encryption_type), caps);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_CheckVideoDecoderDownsampling(ID3D11VideoDevice1 *iface,
//         const D3D11_VIDEO_DECODER_DESC *input_desc, DXGI_COLOR_SPACE_TYPE input_colour_space,
//         const D3D11_VIDEO_DECODER_CONFIG *config, const DXGI_RATIONAL *framerate,
//         const D3D11_VIDEO_SAMPLE_DESC *output_desc, BOOL *supported, BOOL *real_time_hint)
// {
//     TRACE("iface %p, input_desc %p, input_colour_space %#x, config %p,"
//             " framerate %u/%u, output_desc %p, supported %p, real_time_hint %p, stub!\n",
//             iface, input_desc, input_colour_space, config,
//             framerate->Numerator, framerate->Denominator, output_desc, supported, real_time_hint);
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_device_RecommendVideoDecoderDownsampleParameters(ID3D11VideoDevice1 *iface,
//         const D3D11_VIDEO_DECODER_DESC *input_desc, DXGI_COLOR_SPACE_TYPE input_colour_space,
//         const D3D11_VIDEO_DECODER_CONFIG *config, const DXGI_RATIONAL *framerate,
//         D3D11_VIDEO_SAMPLE_DESC *output_desc)
// {
//     TRACE("iface %p, input_desc %p, input_colour_space %#x, config %p, framerate %u/%u, output_desc %p, stub!\n",
//             iface, input_desc, input_colour_space, config, framerate->Numerator, framerate->Denominator, output_desc);
//     return E_NOTIMPL;
// }
//
// static const struct ID3D11VideoDevice1Vtbl d3d11_video_device1_vtbl =
// {
//     d3d11_video_device_QueryInterface,
//     d3d11_video_device_AddRef,
//     d3d11_video_device_Release,
//     d3d11_video_device_CreateVideoDecoder,
//     d3d11_video_device_CreateVideoProcessor,
//     d3d11_video_device_CreateAuthenticatedChannel,
//     d3d11_video_device_CreateCryptoSession,
//     d3d11_video_device_CreateVideoDecoderOutputView,
//     d3d11_video_device_CreateVideoProcessorInputView,
//     d3d11_video_device_CreateVideoProcessorOutputView,
//     d3d11_video_device_CreateVideoProcessorEnumerator,
//     d3d11_video_device_GetVideoDecoderProfileCount,
//     d3d11_video_device_GetVideoDecoderProfile,
//     d3d11_video_device_CheckVideoDecoderFormat,
//     d3d11_video_device_GetVideoDecoderConfigCount,
//     d3d11_video_device_GetVideoDecoderConfig,
//     d3d11_video_device_GetContentProtectionCaps,
//     d3d11_video_device_CheckCryptoKeyExchange,
//     d3d11_video_device_SetPrivateData,
//     d3d11_video_device_SetPrivateDataInterface,
//     d3d11_video_device_GetCryptoSessionPrivateDataSize,
//     d3d11_video_device_GetVideoDecoderCaps,
//     d3d11_video_device_CheckVideoDecoderDownsampling,
//     d3d11_video_device_RecommendVideoDecoderDownsampleParameters,
// };
//
// /* IWineDXGIDeviceParent IUnknown methods */
//
// static inline struct d3d_device *device_from_dxgi_device_parent(IWineDXGIDeviceParent *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_device, IWineDXGIDeviceParent_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE dxgi_device_parent_QueryInterface(IWineDXGIDeviceParent *iface,
//         REFIID iid, void **out)
// {
//     struct d3d_device *device = device_from_dxgi_device_parent(iface);
//     return IUnknown_QueryInterface(device->outer_unk, iid, out);
// }
//
// static ULONG STDMETHODCALLTYPE dxgi_device_parent_AddRef(IWineDXGIDeviceParent *iface)
// {
//     struct d3d_device *device = device_from_dxgi_device_parent(iface);
//     return IUnknown_AddRef(device->outer_unk);
// }
//
// static ULONG STDMETHODCALLTYPE dxgi_device_parent_Release(IWineDXGIDeviceParent *iface)
// {
//     struct d3d_device *device = device_from_dxgi_device_parent(iface);
//     return IUnknown_Release(device->outer_unk);
// }
//
// static struct wined3d_device_parent *  dxgi_device_parent_get_wined3d_device_parent(
//         IWineDXGIDeviceParent *iface)
// {
//     struct d3d_device *device = device_from_dxgi_device_parent(iface);
//     return &device->device_parent;
// }
//
// static HRESULT STDMETHODCALLTYPE dxgi_device_parent_register_swapchain_texture(IWineDXGIDeviceParent *iface,
//         struct wined3d_texture *wined3d_texture, unsigned int texture_flags, IDXGISurface **ret_surface)
// {
//     struct d3d_device *device = device_from_dxgi_device_parent(iface);
//     struct wined3d_resource_desc wined3d_desc;
//     struct d3d_texture2d *object;
//     D3D11_TEXTURE2D_DESC desc;
//     HRESULT hr;
//
//     wined3d_resource_get_desc(wined3d_texture_get_resource(wined3d_texture), &wined3d_desc);
//
//     desc.Width = wined3d_desc.width;
//     desc.Height = wined3d_desc.height;
//     desc.MipLevels = 1;
//     desc.ArraySize = 1;
//     desc.Format = dxgi_format_from_wined3dformat(wined3d_desc.format);
//     desc.SampleDesc.Count = wined3d_desc.multisample_type ? wined3d_desc.multisample_type : 1;
//     desc.SampleDesc.Quality = wined3d_desc.multisample_quality;
//     desc.Usage = D3D11_USAGE_DEFAULT;
//     desc.BindFlags = d3d11_bind_flags_from_wined3d(wined3d_desc.bind_flags);
//     desc.CPUAccessFlags = 0;
//     desc.MiscFlags = 0;
//
//     if (texture_flags & WINED3D_TEXTURE_CREATE_GET_DC)
//     {
//         desc.MiscFlags |= D3D11_RESOURCE_MISC_GDI_COMPATIBLE;
//         texture_flags &= ~WINED3D_TEXTURE_CREATE_GET_DC;
//     }
//
//     if (texture_flags)
//         FIXME("Unhandled flags %#x.\n", texture_flags);
//
//     if (FAILED(hr = d3d_texture2d_create(device, &desc, wined3d_texture, NULL, &object)))
//         return hr;
//
//     hr = IUnknown_QueryInterface(object->dxgi_resource, &IID_IDXGISurface, (void **)ret_surface);
//     ID3D11Texture2D_Release(&object->ID3D11Texture2D_iface);
//     return hr;
// }
//
// static const struct IWineDXGIDeviceParentVtbl d3d_dxgi_device_parent_vtbl =
// {
//     /* IUnknown methods */
//     dxgi_device_parent_QueryInterface,
//     dxgi_device_parent_AddRef,
//     dxgi_device_parent_Release,
//     /* IWineDXGIDeviceParent methods */
//     dxgi_device_parent_get_wined3d_device_parent,
//     dxgi_device_parent_register_swapchain_texture,
// };
//
// static inline struct d3d_device *device_from_wined3d_device_parent(struct wined3d_device_parent *device_parent)
// {
//     return CONTAINING_RECORD(device_parent, struct d3d_device, device_parent);
// }
//
// static void CDECL device_parent_wined3d_device_created(struct wined3d_device_parent *device_parent,
//         struct wined3d_device *wined3d_device)
// {
//     struct d3d_device *device = device_from_wined3d_device_parent(device_parent);
//     struct d3d_device_context_state *state;
//     struct wined3d_state *wined3d_state;
//     D3D_FEATURE_LEVEL feature_level;
//
//     TRACE("device_parent %p, wined3d_device %p.\n", device_parent, wined3d_device);
//
//     wined3d_device_incref(wined3d_device);
//     device->wined3d_device = wined3d_device;
//     device->immediate_context.wined3d_context = wined3d_device_get_immediate_context(wined3d_device);
//
//     wined3d_state = wined3d_device_get_state(device->wined3d_device);
//     feature_level = d3d_feature_level_from_wined3d(wined3d_state_get_feature_level(wined3d_state));
//
//     if (!(state = calloc(1, sizeof(*state))))
//     {
//         ERR("Failed to create the initial device context state.\n");
//         return;
//     }
//
//     d3d_device_context_state_init(state, device, feature_level,
//             device->d3d11_only ? &IID_ID3D11Device2 : &IID_ID3D10Device1);
//
//     device->state = state;
//     if (!d3d_device_context_state_add_entry(state, device, wined3d_state))
//         ERR("Failed to add entry for wined3d state %p, device %p.\n", wined3d_state, device);
//
//     d3d_device_context_state_private_addref(state);
//     ID3DDeviceContextState_Release(&state->ID3DDeviceContextState_iface);
// }
//
// static void CDECL device_parent_mode_changed(struct wined3d_device_parent *device_parent)
// {
//     TRACE("device_parent %p.\n", device_parent);
// }
//
// static void CDECL device_parent_activate(struct wined3d_device_parent *device_parent, BOOL activate)
// {
//     TRACE("device_parent %p, activate %#x.\n", device_parent, activate);
// }
//
// static HRESULT CDECL device_parent_texture_sub_resource_created(struct wined3d_device_parent *device_parent,
//         enum wined3d_resource_type type, struct wined3d_texture *wined3d_texture, unsigned int sub_resource_idx,
//         void **parent, const struct wined3d_parent_ops **parent_ops)
// {
//     TRACE("device_parent %p, type %#x, wined3d_texture %p, sub_resource_idx %u, parent %p, parent_ops %p.\n",
//             device_parent, type, wined3d_texture, sub_resource_idx, parent, parent_ops);
//
//     *parent = NULL;
//     *parent_ops = &d3d_null_wined3d_parent_ops;
//
//     return S_OK;
// }
//
// static const struct wined3d_device_parent_ops d3d_wined3d_device_parent_ops =
// {
//     device_parent_wined3d_device_created,
//     device_parent_mode_changed,
//     device_parent_activate,
//     device_parent_texture_sub_resource_created,
// };
//
// static int d3d_sampler_state_compare(const void *key, const struct wine_rb_entry *entry)
// {
//     const D3D11_SAMPLER_DESC *ka = key;
//     const D3D11_SAMPLER_DESC *kb = &WINE_RB_ENTRY_VALUE(entry, const struct d3d_sampler_state, entry)->desc;
//
//     return memcmp(ka, kb, sizeof(*ka));
// }
//
// static int d3d_blend_state_compare(const void *key, const struct wine_rb_entry *entry)
// {
//     const D3D11_BLEND_DESC1 *ka = key;
//     const D3D11_BLEND_DESC1 *kb = &WINE_RB_ENTRY_VALUE(entry, const struct d3d_blend_state, entry)->desc;
//
//     return memcmp(ka, kb, sizeof(*ka));
// }
//
// static int d3d_depthstencil_state_compare(const void *key, const struct wine_rb_entry *entry)
// {
//     const D3D11_DEPTH_STENCIL_DESC *ka = key;
//     const D3D11_DEPTH_STENCIL_DESC *kb = &WINE_RB_ENTRY_VALUE(entry,
//             const struct d3d_depthstencil_state, entry)->desc;
//
//     return memcmp(ka, kb, sizeof(*ka));
// }
//
// static int d3d_rasterizer_state_compare(const void *key, const struct wine_rb_entry *entry)
// {
//     const D3D11_RASTERIZER_DESC1 *ka = key;
//     const D3D11_RASTERIZER_DESC1 *kb = &WINE_RB_ENTRY_VALUE(entry, const struct d3d_rasterizer_state, entry)->desc;
//
//     return memcmp(ka, kb, sizeof(*ka));
// }
//
// void d3d_device_init(struct d3d_device *device, void *outer_unknown)
// {
//     device->IUnknown_inner.lpVtbl = &d3d_device_inner_unknown_vtbl;
//     device->ID3D11Device2_iface.lpVtbl = &d3d11_device_vtbl;
//     device->ID3D10Device1_iface.lpVtbl = &d3d10_device1_vtbl;
//     device->ID3D10Multithread_iface.lpVtbl = &d3d10_multithread_vtbl;
//     device->ID3D11VideoDevice1_iface.lpVtbl = &d3d11_video_device1_vtbl;
//     device->IWineDXGIDeviceParent_iface.lpVtbl = &d3d_dxgi_device_parent_vtbl;
//     device->device_parent.ops = &d3d_wined3d_device_parent_ops;
//     device->refcount = 1;
//     /* COM aggregation always takes place */
//     device->outer_unk = outer_unknown;
//     device->d3d11_only = FALSE;
//     device->state = NULL;
//
//     d3d11_device_context_init(&device->immediate_context, device, D3D11_DEVICE_CONTEXT_IMMEDIATE);
//     ID3D11DeviceContext1_Release(&device->immediate_context.ID3D11DeviceContext1_iface);
//
//     wine_rb_init(&device->blend_states, d3d_blend_state_compare);
//     wine_rb_init(&device->depthstencil_states, d3d_depthstencil_state_compare);
//     wine_rb_init(&device->rasterizer_states, d3d_rasterizer_state_compare);
//     wine_rb_init(&device->sampler_states, d3d_sampler_state_compare);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

unsafe extern "C" fn d3d_device_get_adapter(device: *mut d3d_device) -> *mut wined3d_adapter {
    let wined3d: *mut wined3d = wined3d_device_get_wined3d((*device).wined3d_device);
    let mut params: wined3d_device_creation_parameters = core::mem::zeroed();

    wined3d_device_get_creation_parameters((*device).wined3d_device, &mut params);
    return wined3d_get_adapter(wined3d, params.adapter_idx);
}

unsafe extern "C" fn impl_from_ID3D11DeviceContext4(iface: *mut ID3D11DeviceContext4) -> *mut d3d11_device_context {
    (iface as *mut u8).sub(core::mem::offset_of!(d3d11_device_context, ID3D11DeviceContext4_iface))
        as *mut d3d11_device_context
}

unsafe extern "system" fn d3d11_device_context_UpdateTileMappings(
    iface: *mut ID3D11DeviceContext4,
    resource: *mut ID3D11Resource,
    region_count: UINT,
    region_start_coordinates: *const D3D11_TILED_RESOURCE_COORDINATE,
    region_sizes: *const D3D11_TILE_REGION_SIZE,
    pool: *mut ID3D11Buffer,
    range_count: UINT,
    range_flags: *const UINT,
    pool_start_offsets: *const UINT,
    range_tile_counts: *const UINT,
    flags: UINT,
) -> HRESULT {
    FIXME!("iface %p, resource %p, region_count %u, region_start_coordinates %p, region_sizes %p, pool %p, range_count %u, range_flags %p, pool_start_offsets %p, range_tile_counts %p, flags %#x stub!\n", iface, resource, region_count, region_start_coordinates, region_sizes, pool, range_count, range_flags, pool_start_offsets, range_tile_counts, flags);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_context_CopyTileMappings(
    iface: *mut ID3D11DeviceContext4,
    dst_resource: *mut ID3D11Resource,
    dst_start_coordinate: *const D3D11_TILED_RESOURCE_COORDINATE,
    src_resource: *mut ID3D11Resource,
    src_start_coordinate: *const D3D11_TILED_RESOURCE_COORDINATE,
    region_size: *const D3D11_TILE_REGION_SIZE,
    flags: UINT,
) -> HRESULT {
    FIXME!("iface %p, dst_resource %p, dst_start_coordinate %p, src_resource %p, src_start_coordinate %p, region_size %p, flags %#x stub!\n", iface, dst_resource, dst_start_coordinate, src_resource, src_start_coordinate, region_size, flags);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_context_CopyTiles(
    iface: *mut ID3D11DeviceContext4,
    resource: *mut ID3D11Resource,
    start_coordinate: *const D3D11_TILED_RESOURCE_COORDINATE,
    size: *const D3D11_TILE_REGION_SIZE,
    buffer: *mut ID3D11Buffer,
    start_offset: UINT64,
    flags: UINT,
) {
    FIXME!("iface %p, resource %p, start_coordinate %p, size %p, buffer %p, start_offset %I64x, flags %#x stub!\n", iface, resource, start_coordinate, size, buffer, start_offset, flags);
}

unsafe extern "system" fn d3d11_device_context_UpdateTiles(
    iface: *mut ID3D11DeviceContext4,
    dst_resource: *mut ID3D11Resource,
    dst_start_coordinate: *const D3D11_TILED_RESOURCE_COORDINATE,
    dst_region_size: *const D3D11_TILE_REGION_SIZE,
    src_data: *const core::ffi::c_void,
    flags: UINT,
) {
    FIXME!("iface %p, dst_resource %p, dst_start_coordinate %p, dst_region_size %p, src_data %p, flags %#x stub!\n", iface, dst_resource, dst_start_coordinate, dst_region_size, src_data, flags);
}

unsafe extern "system" fn d3d11_device_context_ResizeTilePool(
    iface: *mut ID3D11DeviceContext4,
    pool: *mut ID3D11Buffer,
    size: UINT64,
) -> HRESULT {
    FIXME!("iface %p, pool %p, size %I64x stub!\n", iface, pool, size);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_context_TiledResourceBarrier(
    iface: *mut ID3D11DeviceContext4,
    before_barrier: *mut ID3D11DeviceChild,
    after_barrier: *mut ID3D11DeviceChild,
) {
    FIXME!("iface %p before_barrier %p after_barrier %p stub!\n", iface, before_barrier, after_barrier);
}

unsafe extern "system" fn d3d11_device_context_IsAnnotationEnabled(
    iface: *mut ID3D11DeviceContext4,
) -> BOOL {
    FIXME!("iface %p stub!\n", iface);
    (FALSE as i32)
}

unsafe extern "system" fn d3d11_device_context_SetMarkerInt(
    iface: *mut ID3D11DeviceContext4,
    label: *const WCHAR,
    data: i32,
) {
    FIXME!("iface %p label %s data %d stub!\n", iface, wine_dbgstr_w(label), data);
}

unsafe extern "system" fn d3d11_device_context_BeginEventInt(
    iface: *mut ID3D11DeviceContext4,
    label: *const WCHAR,
    data: i32,
) {
    FIXME!("iface %p label %s data %d stub!\n", iface, wine_dbgstr_w(label), data);
}

unsafe extern "system" fn d3d11_device_context_EndEvent(iface: *mut ID3D11DeviceContext4) {
    FIXME!("iface %p stub!\n", iface);
}

unsafe extern "system" fn d3d11_device_context_Flush1(
    iface: *mut ID3D11DeviceContext4,
    r#type: D3D11_CONTEXT_TYPE,
    event: HANDLE,
) {
    FIXME!("iface %p, r#type %d, event %p stub!\n", iface, r#type, event);
}

unsafe extern "system" fn d3d11_device_context_SetHardwareProtectionState(
    iface: *mut ID3D11DeviceContext4,
    enable: BOOL,
) {
    FIXME!("iface %p, enable %d stub!\n", iface, enable);
}

unsafe extern "system" fn d3d11_device_context_GetHardwareProtectionState(iface: *mut ID3D11DeviceContext4, enable: *mut BOOL) {
    if !enable.is_null() {
        *enable = (FALSE as i32);
    }
}

unsafe extern "system" fn d3d11_device_context_Signal(
    iface: *mut ID3D11DeviceContext4,
    fence: *mut ID3D11Fence,
    value: UINT64,
) -> HRESULT {
    FIXME!("iface %p, fence %p, value %I64x stub!\n", iface, fence, value);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_context_Wait(
    iface: *mut ID3D11DeviceContext4,
    fence: *mut ID3D11Fence,
    value: UINT64,
) -> HRESULT {
    FIXME!("iface %p, fence %p, value %I64x stub!\n", iface, fence, value);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateTexture2D1(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_TEXTURE2D_DESC1,
    initial_data: *const D3D11_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D11Texture2D1,
) -> HRESULT {
    FIXME!("iface %p, desc %p, initial_data %p, texture %p stub!\n", iface, desc, initial_data, texture);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateTexture3D1(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_TEXTURE3D_DESC1,
    initial_data: *const D3D11_SUBRESOURCE_DATA,
    texture: *mut *mut ID3D11Texture3D1,
) -> HRESULT {
    FIXME!("iface %p, desc %p, initial_data %p, texture %p stub!\n", iface, desc, initial_data, texture);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateRasterizerState2(iface: *mut ID3D11Device5, desc: *const D3D11_RASTERIZER_DESC2, state: *mut *mut ID3D11RasterizerState2) -> HRESULT {
    let device: *mut d3d_device = impl_from_ID3D11Device5(iface);
    let mut object: *mut d3d_rasterizer_state = core::ptr::null_mut();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    hr = d3d_rasterizer_state_create(device, desc, &mut object);
    if hr < 0 {
        return hr;
    }

    *state = core::ptr::addr_of_mut!((*object).ID3D11RasterizerState2_iface) as *mut ID3D11RasterizerState2;

    return S_OK;
}

unsafe extern "system" fn d3d11_device_CreateShaderResourceView1(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_SHADER_RESOURCE_VIEW_DESC1,
    view: *mut *mut ID3D11ShaderResourceView1,
) -> HRESULT {
    FIXME!("iface %p, resource %p, desc %p, view %p stub!\n", iface, resource, desc, view);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateUnorderedAccessView1(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_UNORDERED_ACCESS_VIEW_DESC1,
    view: *mut *mut ID3D11UnorderedAccessView1,
) -> HRESULT {
    FIXME!("iface %p, resource %p, desc %p, view %p stub!\n", iface, resource, desc, view);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateRenderTargetView1(
    iface: *mut ID3D11Device5,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_RENDER_TARGET_VIEW_DESC1,
    view: *mut *mut ID3D11RenderTargetView1,
) -> HRESULT {
    FIXME!("iface %p, resource %p, desc %p, view %p stub!\n", iface, resource, desc, view);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateQuery1(
    iface: *mut ID3D11Device5,
    desc: *const D3D11_QUERY_DESC1,
    query: *mut *mut ID3D11Query1,
) -> HRESULT {
    FIXME!("iface %p, desc %p, query %p stub!\n", iface, desc, query);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_GetImmediateContext3(
    iface: *mut ID3D11Device5,
    context: *mut *mut ID3D11DeviceContext3,
) {
    FIXME!("iface %p, context %p stub!\n", iface, context);
}

unsafe extern "system" fn d3d11_device_CreateDeferredContext3(
    iface: *mut ID3D11Device5,
    flags: UINT,
    context: *mut *mut ID3D11DeviceContext3,
) -> HRESULT {
    FIXME!("iface %p, flags %#x, context %p stub!\n", iface, flags, context);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_WriteToSubresource(
    iface: *mut ID3D11Device5,
    dst_resource: *mut ID3D11Resource,
    dst_subresource: UINT,
    dst_box: *const D3D11_BOX,
    src_data: *const core::ffi::c_void,
    src_row_pitch: UINT,
    src_depth_pitch: UINT,
) {
    FIXME!("iface %p, dst_resource %p, dst_subresource %u, dst_box %p, src_data %p, src_row_pitch %u, src_depth_pitch %u stub!\n", iface, dst_resource, dst_subresource, dst_box, src_data, src_row_pitch, src_depth_pitch);
}

unsafe extern "system" fn d3d11_device_ReadFromSubresource(
    iface: *mut ID3D11Device5,
    dst_data: *mut core::ffi::c_void,
    dst_row_pitch: UINT,
    dst_depth_pitch: UINT,
    src_resource: *mut ID3D11Resource,
    src_subresource: UINT,
    src_box: *const D3D11_BOX,
) {
    FIXME!("iface %p, dst_data %p, dst_row_pitch %u, dst_depth_pitch %u, src_resource %p, src_subresource %u, src_box %p stub!\n", iface, dst_data, dst_row_pitch, dst_depth_pitch, src_resource, src_subresource, src_box);
}

unsafe extern "system" fn d3d11_device_RegisterDeviceRemovedEvent(iface: *mut ID3D11Device5, event: HANDLE, cookie: *mut DWORD) -> HRESULT {
    *cookie = 0xdeadbeef;
    return S_OK;
}

unsafe extern "system" fn d3d11_device_UnregisterDeviceRemoved(
    iface: *mut ID3D11Device5,
    cookie: DWORD,
) {
    FIXME!("iface %p, cookie %#lx stub!\n", iface, cookie);
}

unsafe extern "system" fn d3d11_device_OpenSharedFence(
    iface: *mut ID3D11Device5,
    handle: HANDLE,
    iid: REFIID,
    fence: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, handle %p, iid %s, fence %p stub!\n", iface, handle, debugstr_guid(iid), fence);
    E_NOTIMPL
}

unsafe extern "system" fn d3d11_device_CreateFence(
    iface: *mut ID3D11Device5,
    initial_value: UINT64,
    flags: D3D11_FENCE_FLAG,
    iid: REFIID,
    fence: *mut *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("iface %p, initial_value %I64x, flags %d, iid %s, fence %p stub!\n", iface, initial_value, flags, debugstr_guid(iid), fence);
    E_NOTIMPL
}
