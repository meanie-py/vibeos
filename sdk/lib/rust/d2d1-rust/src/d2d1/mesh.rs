use crate::prelude::*;
use core::ffi::c_void;


static mut IID_ID2D1MESH_PLACEHOLDER_UNUSED: u8 = 0;

unsafe extern "C" fn impl_from_ID2D1Mesh(iface: *mut ID2D1Mesh) -> *mut d2d_mesh {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_mesh, ID2D1Mesh_iface)) as *mut d2d_mesh;
}
unsafe extern "system" fn d2d_mesh_QueryInterface(iface: *mut ID2D1Mesh, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Mesh)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1Mesh_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_mesh_AddRef(iface: *mut ID2D1Mesh) -> ULONG {
    let mesh: *mut d2d_mesh = impl_from_ID2D1Mesh(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*mesh).refcount) as *mut i32) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn d2d_mesh_Release(iface: *mut ID2D1Mesh) -> ULONG {
    let mesh: *mut d2d_mesh = impl_from_ID2D1Mesh(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*mesh).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        ID2D1Factory_Release((*mesh).factory);
        free(mesh as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_mesh_GetFactory(iface: *mut ID2D1Mesh, factory: *mut *mut ID2D1Factory) {
    let mut mesh: *mut d2d_mesh = impl_from_ID2D1Mesh(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*mesh).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_mesh_Open(
    iface: *mut ID2D1Mesh,
    sink: *mut *mut ID2D1TessellationSink,
) -> HRESULT {
    // FIXME("iface %p, sink %p stub!\n", iface, sink);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn d2d_mesh_create(factory: *mut ID2D1Factory, mesh: *mut *mut d2d_mesh) -> HRESULT {
    *mesh = calloc(1 as usize, core::mem::size_of::<d2d_mesh>() as usize) as *mut d2d_mesh;
    if (*mesh).is_null() {
        return E_OUTOFMEMORY;
    }
    (**mesh).ID2D1Mesh_iface.lpVtbl = core::ptr::addr_of!(d2d_mesh_vtbl) as *const ID2D1MeshVtbl;
    (**mesh).refcount = 1;
    (**mesh).factory = factory;
    ID2D1Factory_AddRef((**mesh).factory);
    WINE_TRACE!("Created mesh %p.\n", *mesh);
    return S_OK;
}

// COM vtable tables — generated from mesh.c by vtbl_gen.py
/// mesh.c:89 `static const ID2D1MeshVtbl d2d_mesh_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_mesh_vtbl: ID2D1MeshVtbl = ID2D1MeshVtbl {
    QueryInterface: Some(d2d_mesh_QueryInterface),
    AddRef: Some(d2d_mesh_AddRef),
    Release: Some(d2d_mesh_Release),
    GetFactory: Some(d2d_mesh_GetFactory),
    Open: Some(d2d_mesh_Open),
};
