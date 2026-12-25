use crate::d2d1::bitmap::unsafe_impl_from_ID2D1Bitmap;
use crate::prelude::*;
use core::ffi::c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub m11: ::core::ffi::c_float,
    pub m12: ::core::ffi::c_float,
    pub m21: ::core::ffi::c_float,
    pub m22: ::core::ffi::c_float,
    pub dx: ::core::ffi::c_float,
    pub dy: ::core::ffi::c_float,
}

unsafe extern "C" fn impl_from_ID2D1GradientStopCollection(
    iface: *mut ID2D1GradientStopCollection,
) -> *mut d2d_gradient {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d2d_gradient, ID2D1GradientStopCollection_iface),
    ) as *mut d2d_gradient;
}
unsafe extern "system" fn d2d_gradient_QueryInterface(
    iface: *mut ID2D1GradientStopCollection,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1GradientStopCollection))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1GradientStopCollection_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_gradient_AddRef(iface: *mut ID2D1GradientStopCollection) -> ULONG {
    let gradient: *mut d2d_gradient = impl_from_ID2D1GradientStopCollection(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*gradient).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}
unsafe extern "system" fn d2d_gradient_Release(mut iface: *mut ID2D1GradientStopCollection) -> ULONG {
    let mut gradient: *mut d2d_gradient = impl_from_ID2D1GradientStopCollection(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        &raw mut (*gradient).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        free((*gradient).stops as *mut ::core::ffi::c_void);
        ID3D11ShaderResourceView_Release((*gradient).view);
        ID2D1Factory_Release((*gradient).factory);
        free(gradient as *mut ::core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn d2d_gradient_GetFactory(iface: *mut ID2D1GradientStopCollection, factory: *mut *mut ID2D1Factory) {
    let gradient: *mut d2d_gradient = impl_from_ID2D1GradientStopCollection(iface);
    *factory = (*gradient).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_gradient_GetGradientStopCount(iface: *mut ID2D1GradientStopCollection) -> UINT32 {
    let mut gradient: *mut d2d_gradient = impl_from_ID2D1GradientStopCollection(iface);

    return (*gradient).stop_count;
}
unsafe extern "system" fn d2d_gradient_GetGradientStops(
    iface: *mut ID2D1GradientStopCollection,
    stops: *mut D2D1_GRADIENT_STOP,
    stop_count: UINT32,
) {
    let gradient: *mut d2d_gradient = impl_from_ID2D1GradientStopCollection(iface);

    memcpy(
        stops as *mut core::ffi::c_void,
        (*gradient).stops as *const core::ffi::c_void,
        (min!((*gradient).stop_count, stop_count) as usize)
            .wrapping_mul(core::mem::size_of::<D2D1_GRADIENT_STOP>()),
    );
}
unsafe extern "system" fn d2d_gradient_GetColorInterpolationGamma(
    iface: *mut ID2D1GradientStopCollection,
) -> D2D1_GAMMA {
    // FIXME("iface %p stub!\n", iface);
    D2D1_GAMMA_1_0
}
unsafe extern "system" fn d2d_gradient_GetExtendMode(
    iface: *mut ID2D1GradientStopCollection,
) -> D2D1_EXTEND_MODE {
    // FIXME("iface %p stub!\n", iface);
    D2D1_EXTEND_MODE_CLAMP
}
#[no_mangle]
pub unsafe extern "C" fn d2d_gradient_create(factory: *mut ID2D1Factory, device: *mut ID3D11Device1, stops: *const D2D1_GRADIENT_STOP, stop_count: UINT32, gamma: D2D1_GAMMA, extend_mode: D2D1_EXTEND_MODE, out: *mut *mut d2d_gradient) -> HRESULT {
    let mut srv_desc: D3D11_SHADER_RESOURCE_VIEW_DESC = core::mem::zeroed();
    let mut buffer_data: D3D11_SUBRESOURCE_DATA = core::mem::zeroed();
    let mut view: *mut ID3D11ShaderResourceView = core::ptr::null_mut();
    let mut gradient: *mut d2d_gradient = core::ptr::null_mut();
    let mut buffer_desc: D3D11_BUFFER_DESC = core::mem::zeroed();
    let mut data: *mut d2d_vec4 = core::ptr::null_mut();
    let mut buffer: *mut ID3D11Buffer = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    *out = core::ptr::null_mut();
    data = calloc(
        stop_count as usize,
        (2 as usize).wrapping_mul(core::mem::size_of::<d2d_vec4>() as usize),
    ) as *mut d2d_vec4;
    if data.is_null() {
        ERR!("Failed to allocate data.\n");
        return E_OUTOFMEMORY;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < stop_count {
        (*data.offset(
            i.wrapping_mul(2 as ::core::ffi::c_uint) as isize,
        ))
        .x = (*stops.offset(i as isize)).position;
        (*data.offset(
            i.wrapping_mul(2 as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint) as isize,
        ))
        .x = (*stops.offset(i as isize)).color.r;
        (*data.offset(
            i.wrapping_mul(2 as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint) as isize,
        ))
        .y = (*stops.offset(i as isize)).color.g;
        (*data.offset(
            i.wrapping_mul(2 as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint) as isize,
        ))
        .z = (*stops.offset(i as isize)).color.b;
        (*data.offset(
            i.wrapping_mul(2 as ::core::ffi::c_uint)
                .wrapping_add(1 as ::core::ffi::c_uint) as isize,
        ))
        .w = (*stops.offset(i as isize)).color.a;
        i = i.wrapping_add(1);
    }

    buffer_desc.ByteWidth = ((2 as UINT32).wrapping_mul(stop_count) as usize)
        .wrapping_mul(core::mem::size_of::<d2d_vec4>() as usize) as UINT;
    buffer_desc.Usage = D3D11_USAGE_DEFAULT;
    buffer_desc.BindFlags = D3D11_BIND_SHADER_RESOURCE;
    buffer_desc.CPUAccessFlags = 0;
    buffer_desc.MiscFlags = 0;

    buffer_data.pSysMem = data as *const ::core::ffi::c_void;
    buffer_data.SysMemPitch = 0;
    buffer_data.SysMemSlicePitch = 0;

    hr = ID3D11Device1_CreateBuffer(
        device,
        core::ptr::addr_of_mut!(buffer_desc),
        core::ptr::addr_of_mut!(buffer_data),
        core::ptr::addr_of_mut!(buffer),
    );
    free(data as *mut ::core::ffi::c_void);
    if hr < 0 {
        ERR!("Failed to create buffer, hr %#lx.\n", hr);
        return hr;
    }

    srv_desc.Format = DXGI_FORMAT_R32G32B32A32_FLOAT;
    srv_desc.ViewDimension = D3D11_SRV_DIMENSION_BUFFER;
    srv_desc.__bindgen_anon_1.Buffer.__bindgen_anon_1.ElementOffset = 0;
    srv_desc.__bindgen_anon_1.Buffer.__bindgen_anon_2.ElementWidth =
        (2 as UINT32).wrapping_mul(stop_count) as UINT;

    hr = ID3D11Device1_CreateShaderResourceView(
        device,
        buffer as *mut ID3D11Resource,
        core::ptr::addr_of_mut!(srv_desc),
        core::ptr::addr_of_mut!(view),
    );
    ID3D11Buffer_Release(buffer);
    if hr < 0 {
        ERR!("Failed to create view, hr %#lx.\n", hr);
        return hr;
    }

    gradient = calloc(
        1 as usize,
        core::mem::size_of::<d2d_gradient>() as usize,
    ) as *mut d2d_gradient;
    if gradient.is_null() {
        ID3D11ShaderResourceView_Release(view);
        return E_OUTOFMEMORY;
    }

    if gamma as ::core::ffi::c_uint != D2D1_GAMMA_2_2 as ::core::ffi::c_uint {
        FIXME!("Ignoring gamma %#x.\n", gamma as ::core::ffi::c_uint);
    }
    if extend_mode as ::core::ffi::c_uint != D2D1_EXTEND_MODE_CLAMP as ::core::ffi::c_uint {
        FIXME!("Ignoring extend mode %#x.\n", extend_mode as ::core::ffi::c_uint);
    }

    (*gradient).ID2D1GradientStopCollection_iface.lpVtbl =
        core::ptr::addr_of!(d2d_gradient_vtbl) as *const ID2D1GradientStopCollectionVtbl;
    (*gradient).refcount = 1 as LONG;
    (*gradient).factory = factory;
    ID2D1Factory_AddRef((*gradient).factory);
    (*gradient).view = view;

    (*gradient).stop_count = stop_count;
    (*gradient).stops = calloc(
        stop_count as usize,
        core::mem::size_of::<D2D1_GRADIENT_STOP>() as usize,
    ) as *mut D2D1_GRADIENT_STOP;
    if (*gradient).stops.is_null() {
        ID3D11ShaderResourceView_Release(view);
        free(gradient as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    memcpy(
        (*gradient).stops as *mut ::core::ffi::c_void,
        stops as *const ::core::ffi::c_void,
        (stop_count as usize).wrapping_mul(core::mem::size_of::<D2D1_GRADIENT_STOP>() as usize),
    );

    TRACE!("Created gradient %p.\n", gradient);
    *out = gradient;
    return S_OK;
}

unsafe extern "C" fn unsafe_impl_from_ID2D1GradientStopCollection(
    iface: *mut ID2D1GradientStopCollection,
) -> *mut d2d_gradient {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == core::ptr::addr_of!(d2d_gradient_vtbl));
    return (iface as usize).wrapping_sub(core::mem::offset_of!(
        d2d_gradient,
        ID2D1GradientStopCollection_iface
    )) as *mut d2d_gradient;
}

unsafe extern "C" fn d2d_gradient_bind(gradient: *mut d2d_gradient, device: *mut ID3D11Device1, brush_idx: UINT32) {
    let mut context: *mut ID3D11DeviceContext = core::ptr::null_mut();
    ID3D11Device1_GetImmediateContext(device, core::ptr::addr_of_mut!(context));
    ID3D11DeviceContext_PSSetShaderResources(
        context,
        (2 as UINT32).wrapping_add(brush_idx),
        1 as UINT32,
        core::ptr::addr_of_mut!((*gradient).view),
    );
    ID3D11DeviceContext_Release(context);
}

unsafe extern "C" fn d2d_brush_destroy(brush: *mut d2d_brush) {
    ID2D1Factory_Release((*brush).factory);
    free(brush as *mut core::ffi::c_void);
}

unsafe extern "C" fn d2d_brush_init(
    brush: *mut d2d_brush,
    factory: *mut ID2D1Factory,
    type_0: d2d_brush_type,
    desc: *const D2D1_BRUSH_PROPERTIES,
    vtbl: *const ID2D1BrushVtbl,
) {
    static mut identity: D2D1_MATRIX_3X2_F = D2D_MATRIX_3X2_F {
        __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1 { __bindgen_anon_1: D2D_MATRIX_3X2_F__bindgen_ty_1__bindgen_ty_1 {
                m11: 1.0f32,
                m12: 0.0f32,
                m21: 0.0f32,
                m22: 1.0f32,
                dx: 0.0f32,
                dy: 0.0f32,
            },
        },
    };
    (*brush).ID2D1Brush_iface.lpVtbl = vtbl as *const ID2D1BrushVtbl;
    (*brush).refcount = 1 as LONG;
    (*brush).factory = factory;
    ID2D1Factory_AddRef((*brush).factory);
    (*brush).opacity = if !desc.is_null() {
        (*desc).opacity
    } else {
        1.0f32
    };
    (*brush).transform = if !desc.is_null() {
        (*desc).transform
    } else {
        identity
    };
    (*brush).type_ = type_0;
}

unsafe extern "C" fn impl_from_ID2D1SolidColorBrush(mut iface: *mut ID2D1SolidColorBrush) -> *mut d2d_brush {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_brush, ID2D1Brush_iface)) as *mut d2d_brush;
}
unsafe extern "system" fn d2d_solid_color_brush_QueryInterface(
    iface: *mut ID2D1SolidColorBrush,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1SolidColorBrush))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Brush))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1SolidColorBrush_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_solid_color_brush_AddRef(iface: *mut ID2D1SolidColorBrush) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*brush).refcount as *mut i32) as ULONG;

    return refcount;
}

unsafe extern "system" fn d2d_solid_color_brush_Release(iface: *mut ID2D1SolidColorBrush) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*brush).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        d2d_brush_destroy(brush);
    }

    return refcount;
}

unsafe extern "system" fn d2d_solid_color_brush_GetFactory(iface: *mut ID2D1SolidColorBrush, factory: *mut *mut ID2D1Factory) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);

    *factory = (*brush).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_solid_color_brush_SetOpacity(iface: *mut ID2D1SolidColorBrush, opacity: f32) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);

    (*brush).opacity = opacity;
}
unsafe extern "system" fn d2d_solid_color_brush_SetTransform(
    mut iface: *mut ID2D1SolidColorBrush,
    mut transform: *const D2D1_MATRIX_3X2_F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);
    (*brush).transform = *transform;
}
unsafe extern "system" fn d2d_solid_color_brush_GetOpacity(iface: *mut ID2D1SolidColorBrush) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);

    return (*brush).opacity;
}

unsafe extern "system" fn d2d_solid_color_brush_GetTransform(iface: *mut ID2D1SolidColorBrush, transform: *mut D2D1_MATRIX_3X2_F) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);

    *transform = (*brush).transform;
}
unsafe extern "system" fn d2d_solid_color_brush_SetColor(iface: *mut ID2D1SolidColorBrush, color: *const D2D1_COLOR_F) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);

    (*brush).u.solid.color = *color;
}
unsafe extern "system" fn d2d_solid_color_brush_GetColor(
    mut iface: *mut ID2D1SolidColorBrush,
    mut color: *mut D2D1_COLOR_F,
) -> *mut D2D1_COLOR_F {
    let mut brush: *mut d2d_brush = impl_from_ID2D1SolidColorBrush(iface);
    WINE_TRACE!("iface %p, color %p.\n", iface, color);
    *color = (*brush).u.solid.color;
    return color;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_solid_color_brush_create(mut factory: *mut ID2D1Factory, mut color: *const D2D1_COLOR_F, mut desc: *const D2D1_BRUSH_PROPERTIES, mut brush: *mut *mut d2d_brush) -> HRESULT {
    *brush = calloc(1 as size_t, ::core::mem::size_of::<d2d_brush>() as size_t) as *mut d2d_brush;
    if (*brush).is_null() {
        return E_OUTOFMEMORY;
    }
    d2d_brush_init(
        *brush,
        factory,
        D2D_BRUSH_TYPE_SOLID,
        desc,
        &raw const d2d_solid_color_brush_vtbl as *mut ID2D1BrushVtbl,
    );
    (**brush).u.solid.color = *color;
    WINE_TRACE!("Created brush %p.\n", *brush);
    return S_OK;
}

unsafe extern "C" fn impl_from_ID2D1LinearGradientBrush(
    mut iface: *mut ID2D1LinearGradientBrush,
) -> *mut d2d_brush {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_brush, ID2D1Brush_iface),
    ) as *mut d2d_brush;
}

unsafe extern "system" fn d2d_linear_gradient_brush_QueryInterface(iface: *mut ID2D1LinearGradientBrush, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1LinearGradientBrush))
        != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Brush)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1LinearGradientBrush_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_linear_gradient_brush_AddRef(iface: *mut ID2D1LinearGradientBrush) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    let refcount: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*brush).refcount))) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_linear_gradient_brush_Release(iface: *mut ID2D1LinearGradientBrush) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*brush).refcount) as *mut core::ffi::c_long,
    ) as ULONG;
    if refcount == 0 {
        ID2D1GradientStopCollection_Release(
            core::ptr::addr_of_mut!((*(*brush).u.linear.gradient).ID2D1GradientStopCollection_iface),
        );
        d2d_brush_destroy(brush);
    }
    return refcount;
}

unsafe extern "system" fn d2d_linear_gradient_brush_GetFactory(iface: *mut ID2D1LinearGradientBrush, factory: *mut *mut ID2D1Factory) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    *factory = (*brush).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_linear_gradient_brush_SetOpacity(iface: *mut ID2D1LinearGradientBrush, opacity: f32) {
    let brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);

    (*brush).opacity = opacity;
}
unsafe extern "system" fn d2d_linear_gradient_brush_SetTransform(
    iface: *mut ID2D1LinearGradientBrush,
    transform: *const D2D1_MATRIX_3X2_F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    WINE_TRACE!("iface %p, transform %p.\n", iface, transform);
    (*brush).transform = *transform;
}
unsafe extern "system" fn d2d_linear_gradient_brush_GetOpacity(
    iface: *mut ID2D1LinearGradientBrush,
) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*brush).opacity;
}
unsafe extern "system" fn d2d_linear_gradient_brush_GetTransform(
    mut iface: *mut ID2D1LinearGradientBrush,
    mut transform: *mut D2D1_MATRIX_3X2_F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    *transform = (*brush).transform;
}

unsafe extern "system" fn d2d_linear_gradient_brush_SetStartPoint(iface: *mut ID2D1LinearGradientBrush, start_point: D2D1_POINT_2F) {
    let mut start_point = start_point;
    let brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);

    WINE_TRACE!("iface %p, start_point %s.\n", iface, debug_d2d_point_2f(core::ptr::addr_of_mut!(start_point)));

    (*brush).u.linear.start = start_point;
}
unsafe extern "system" fn d2d_linear_gradient_brush_SetEndPoint(iface: *mut ID2D1LinearGradientBrush, end_point: D2D1_POINT_2F) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);

    (*brush).u.linear.end = end_point;
}
unsafe extern "system" fn d2d_linear_gradient_brush_GetStartPoint(
    iface: *mut ID2D1LinearGradientBrush,
    point: *mut D2D1_POINT_2F,
) -> *mut D2D1_POINT_2F {
    let brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);

    *point = (*brush).u.linear.start;
    return point;
}
unsafe extern "system" fn d2d_linear_gradient_brush_GetEndPoint(
    iface: *mut ID2D1LinearGradientBrush,
    point: *mut D2D1_POINT_2F,
) -> *mut D2D1_POINT_2F {
    let brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);

    *point = (*brush).u.linear.end;
    return point;
}

unsafe extern "system" fn d2d_linear_gradient_brush_GetGradientStopCollection(
    mut iface: *mut ID2D1LinearGradientBrush,
    mut gradient: *mut *mut ID2D1GradientStopCollection,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1LinearGradientBrush(iface);
    TRACE!("iface %p, gradient %p.\n", iface, gradient);
    *gradient = core::ptr::addr_of_mut!((*(*brush).u.linear.gradient).ID2D1GradientStopCollection_iface);
    ID2D1GradientStopCollection_AddRef(*gradient);
}
#[no_mangle]
pub unsafe extern "C" fn d2d_linear_gradient_brush_create(mut factory: *mut ID2D1Factory, mut gradient_brush_desc: *const D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, mut brush_desc: *const D2D1_BRUSH_PROPERTIES, mut gradient: *mut ID2D1GradientStopCollection, mut brush: *mut *mut d2d_brush) -> HRESULT {
    *brush = calloc(
        1,
        ::core::mem::size_of::<d2d_brush>() as size_t,
    ) as *mut d2d_brush;
    if (*brush).is_null() {
        return E_OUTOFMEMORY;
    }
    d2d_brush_init(
        *brush,
        factory,
        D2D_BRUSH_TYPE_LINEAR,
        brush_desc,
        &raw const d2d_linear_gradient_brush_vtbl as *mut ID2D1BrushVtbl,
    );
    (**brush).u.linear.gradient = unsafe_impl_from_ID2D1GradientStopCollection(gradient);
    ID2D1GradientStopCollection_AddRef(
        &raw mut (*(**brush).u.linear.gradient).ID2D1GradientStopCollection_iface,
    );
    (**brush).u.linear.start = (*gradient_brush_desc).startPoint;
    (**brush).u.linear.end = (*gradient_brush_desc).endPoint;
    WINE_TRACE!("Created brush %p.\n", *brush);
    return S_OK;
}

unsafe extern "C" fn impl_from_ID2D1RadialGradientBrush(iface: *mut ID2D1RadialGradientBrush) -> *mut d2d_brush {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_brush, ID2D1Brush_iface)) as *mut d2d_brush;
}

unsafe extern "system" fn d2d_radial_gradient_brush_QueryInterface(iface: *mut ID2D1RadialGradientBrush, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RadialGradientBrush)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Brush)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
            || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1RadialGradientBrush_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_radial_gradient_brush_AddRef(mut iface: *mut ID2D1RadialGradientBrush) -> ULONG {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*brush).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_radial_gradient_brush_Release(
    iface: *mut ID2D1RadialGradientBrush,
) -> ULONG {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*brush).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        ID2D1GradientStopCollection_Release(core::ptr::addr_of_mut!(
            (*(*brush).u.radial.gradient).ID2D1GradientStopCollection_iface
        ));
        d2d_brush_destroy(brush);
    }

    return refcount;
}

unsafe extern "system" fn d2d_radial_gradient_brush_GetFactory(
    iface: *mut ID2D1RadialGradientBrush,
    factory: *mut *mut ID2D1Factory,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    *factory = (*brush).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_radial_gradient_brush_SetOpacity(
    iface: *mut ID2D1RadialGradientBrush,
    opacity: f32,
) {
    let brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    (*brush).opacity = opacity;
}
unsafe extern "system" fn d2d_radial_gradient_brush_SetTransform(
    iface: *mut ID2D1RadialGradientBrush,
    transform: *const D2D1_MATRIX_3X2_F,
) {
    let brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    (*brush).transform = *transform;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetOpacity(iface: *mut ID2D1RadialGradientBrush) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    TRACE!("iface %p.\n", iface);
    return (*brush).opacity;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetTransform(
    mut iface: *mut ID2D1RadialGradientBrush,
    mut transform: *mut D2D1_MATRIX_3X2_F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    *transform = (*brush).transform;
}
unsafe extern "system" fn d2d_radial_gradient_brush_SetCenter(iface: *mut ID2D1RadialGradientBrush, centre: D2D1_POINT_2F) {
    let brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    (*brush).u.radial.centre = centre;
}
unsafe extern "system" fn d2d_radial_gradient_brush_SetGradientOriginOffset(
    iface: *mut ID2D1RadialGradientBrush,
    offset: D2D1_POINT_2F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    (*brush).u.radial.offset = offset;
}

unsafe extern "system" fn d2d_radial_gradient_brush_SetRadiusX(iface: *mut ID2D1RadialGradientBrush, radius: f32) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    (*brush).u.radial.radius.x = radius;
}

unsafe extern "system" fn d2d_radial_gradient_brush_SetRadiusY(iface: *mut ID2D1RadialGradientBrush, radius: f32) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    WINE_TRACE!("iface %p, radius %.8e.\n", iface, radius as f64);
    (*brush).u.radial.radius.y = radius;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetCenter(
    iface: *mut ID2D1RadialGradientBrush,
    centre: *mut D2D1_POINT_2F,
) -> *mut D2D1_POINT_2F {
    let brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        TRACE!("iface %p, centre %p.\n", iface, centre);
    }
    *centre = (*brush).u.radial.centre;
    return centre;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetGradientOriginOffset(
    iface: *mut ID2D1RadialGradientBrush,
    offset: *mut D2D1_POINT_2F,
) -> *mut D2D1_POINT_2F {
    let brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    *offset = (*brush).u.radial.offset;
    return offset;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetRadiusX(iface: *mut ID2D1RadialGradientBrush) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    return (*brush).u.radial.radius.x;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetRadiusY(iface: *mut ID2D1RadialGradientBrush) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);

    return (*brush).u.radial.radius.y;
}
unsafe extern "system" fn d2d_radial_gradient_brush_GetGradientStopCollection(
    iface: *mut ID2D1RadialGradientBrush,
    gradient: *mut *mut ID2D1GradientStopCollection,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1RadialGradientBrush(iface);
    TRACE!("iface %p, gradient %p.\n", iface, gradient);
    *gradient = &raw mut (*(*brush).u.radial.gradient).ID2D1GradientStopCollection_iface;
    ID2D1GradientStopCollection_AddRef(*gradient);
}
#[no_mangle]
pub unsafe extern "C" fn d2d_radial_gradient_brush_create(mut factory: *mut ID2D1Factory, mut gradient_desc: *const D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, mut brush_desc: *const D2D1_BRUSH_PROPERTIES, mut gradient: *mut ID2D1GradientStopCollection, mut brush: *mut *mut d2d_brush) -> HRESULT {
    let mut b: *mut d2d_brush = core::ptr::null_mut::<d2d_brush>();

    b = calloc(1, core::mem::size_of::<d2d_brush>()) as *mut d2d_brush;
    if b.is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_brush_init(
        b,
        factory,
        D2D_BRUSH_TYPE_RADIAL,
        brush_desc,
        core::ptr::addr_of!(d2d_radial_gradient_brush_vtbl) as *mut ID2D1BrushVtbl,
    );
    (*b).u.radial.gradient = unsafe_impl_from_ID2D1GradientStopCollection(gradient);
    ID2D1GradientStopCollection_AddRef(core::ptr::addr_of_mut!(
        (*(*b).u.radial.gradient).ID2D1GradientStopCollection_iface
    ));
    (*b).u.radial.centre = (*gradient_desc).center;
    (*b).u.radial.offset = (*gradient_desc).gradientOriginOffset;
    (*b).u.radial.radius.x = (*gradient_desc).radiusX;
    (*b).u.radial.radius.y = (*gradient_desc).radiusY;

    WINE_TRACE!("Created brush %p.\n", b);

    *brush = b;

    return S_OK;
}

unsafe extern "C" fn impl_from_ID2D1BitmapBrush1(iface: *mut ID2D1BitmapBrush1) -> *mut d2d_brush {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(d2d_brush, ID2D1Brush_iface)) as *mut d2d_brush;
}

unsafe extern "system" fn d2d_bitmap_brush_QueryInterface(
    iface: *mut ID2D1BitmapBrush1,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1BitmapBrush1)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1BitmapBrush)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Brush)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1BitmapBrush1_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE.\n",
        debugstr_guid(iid)
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_bitmap_brush_AddRef(iface: *mut ID2D1BitmapBrush1) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*brush).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_bitmap_brush_Release(iface: *mut ID2D1BitmapBrush1) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    let refcount: ULONG = InterlockedDecrement(
        &raw mut (*brush).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        if !(*brush).u.bitmap.bitmap.is_null() {
            ID2D1Bitmap1_Release(&raw mut (*(*brush).u.bitmap.bitmap).ID2D1Bitmap1_iface);
        }
        d2d_brush_destroy(brush);
    }
    return refcount;
}
unsafe extern "system" fn d2d_bitmap_brush_GetFactory(iface: *mut ID2D1BitmapBrush1, factory: *mut *mut ID2D1Factory) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    *factory = (*brush).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_bitmap_brush_SetOpacity(iface: *mut ID2D1BitmapBrush1, opacity: f32) {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    (*brush).opacity = opacity;
}

unsafe extern "system" fn d2d_bitmap_brush_SetTransform(
    iface: *mut ID2D1BitmapBrush1,
    transform: *const D2D1_MATRIX_3X2_F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    TRACE!("iface %p, transform %p.\n", iface, transform);
    (*brush).transform = *transform;
}

unsafe extern "system" fn d2d_bitmap_brush_GetOpacity(iface: *mut ID2D1BitmapBrush1) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    TRACE!("iface %p.\n", iface);

    return (*brush).opacity;
}

unsafe extern "system" fn d2d_bitmap_brush_GetTransform(
    iface: *mut ID2D1BitmapBrush1,
    transform: *mut D2D1_MATRIX_3X2_F,
) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    WINE_TRACE!("iface %p, transform %p.\n", iface, transform);
    *transform = (*brush).transform;
}
unsafe extern "system" fn d2d_bitmap_brush_SetExtendModeX(iface: *mut ID2D1BitmapBrush1, mode: D2D1_EXTEND_MODE) {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    (*brush).u.bitmap.extend_mode_x = mode;
}
unsafe extern "system" fn d2d_bitmap_brush_SetExtendModeY(iface: *mut ID2D1BitmapBrush1, mode: D2D1_EXTEND_MODE) {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    (*brush).u.bitmap.extend_mode_y = mode;
}

unsafe extern "system" fn d2d_bitmap_brush_SetInterpolationMode(iface: *mut ID2D1BitmapBrush1, mode: D2D1_BITMAP_INTERPOLATION_MODE) {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    match mode {
        D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR | D2D1_BITMAP_INTERPOLATION_MODE_LINEAR => {}
        _ => {
            WARN!("Unknown interpolation mode %#x.\n", mode);
            return;
        }
    }

    (*brush).u.bitmap.interpolation_mode = d2d1_1_interp_mode_from_d2d1(mode);
}
unsafe extern "system" fn d2d_bitmap_brush_SetBitmap(iface: *mut ID2D1BitmapBrush1, bitmap: *mut ID2D1Bitmap) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    if !bitmap.is_null() {
        ID2D1Bitmap_AddRef(bitmap);
    }
    if !(*brush).u.bitmap.bitmap.is_null() {
        ID2D1Bitmap1_Release(&raw mut (*(*brush).u.bitmap.bitmap).ID2D1Bitmap1_iface);
    }
    (*brush).u.bitmap.bitmap = unsafe_impl_from_ID2D1Bitmap(bitmap);
}
unsafe extern "system" fn d2d_bitmap_brush_GetExtendModeX(mut iface: *mut ID2D1BitmapBrush1) -> D2D1_EXTEND_MODE {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    TRACE!("iface %p.\n", iface);
    return (*brush).u.bitmap.extend_mode_x;
}

unsafe extern "system" fn d2d_bitmap_brush_GetExtendModeY(iface: *mut ID2D1BitmapBrush1) -> D2D1_EXTEND_MODE {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    TRACE!("iface %p.\n", iface);
    return (*brush).u.bitmap.extend_mode_y;
}

unsafe extern "system" fn d2d_bitmap_brush_GetInterpolationMode(iface: *mut ID2D1BitmapBrush1) -> D2D1_BITMAP_INTERPOLATION_MODE {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    match (*brush).u.bitmap.interpolation_mode {
        D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR => {
            return D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR;
        }
        D2D1_INTERPOLATION_MODE_LINEAR | _ => {
            return D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
        }
    }
}
unsafe extern "system" fn d2d_bitmap_brush_GetBitmap(iface: *mut ID2D1BitmapBrush1, bitmap: *mut *mut ID2D1Bitmap) {
    let brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    *bitmap = &raw mut (*(*brush).u.bitmap.bitmap).ID2D1Bitmap1_iface as *mut ID2D1Bitmap;
    if !(*bitmap).is_null() {
        ID2D1Bitmap_AddRef(*bitmap);
    }
}

unsafe extern "system" fn d2d_bitmap_brush_SetInterpolationMode1(iface: *mut ID2D1BitmapBrush1, mode: D2D1_INTERPOLATION_MODE) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);

    match mode {
        D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR | D2D1_INTERPOLATION_MODE_LINEAR => {
        }
        D2D1_INTERPOLATION_MODE_CUBIC | D2D1_INTERPOLATION_MODE_MULTI_SAMPLE_LINEAR | D2D1_INTERPOLATION_MODE_ANISOTROPIC | D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC => {
            FIXME!("Unhandled interpolation mode %#x.\n", mode);
        }
        _ => {
            WARN!("Unknown interpolation mode %#x.\n", mode);
            return;
        }
    }

    (*brush).u.bitmap.interpolation_mode = mode;
}
unsafe extern "system" fn d2d_bitmap_brush_GetInterpolationMode1(
    iface: *mut ID2D1BitmapBrush1,
) -> D2D1_INTERPOLATION_MODE {
    let mut brush: *mut d2d_brush = impl_from_ID2D1BitmapBrush1(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*brush).u.bitmap.interpolation_mode;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_bitmap_brush_create(mut factory: *mut ID2D1Factory, mut bitmap: *mut ID2D1Bitmap, mut bitmap_brush_desc: *const D2D1_BITMAP_BRUSH_PROPERTIES1, mut brush_desc: *const D2D1_BRUSH_PROPERTIES, mut brush: *mut *mut d2d_brush) -> HRESULT {
    *brush = calloc(1 as size_t, ::core::mem::size_of::<d2d_brush>() as size_t) as *mut d2d_brush;
    if (*brush).is_null() {
        return E_OUTOFMEMORY;
    }
    d2d_brush_init(
        *brush,
        factory,
        D2D_BRUSH_TYPE_BITMAP,
        brush_desc,
        (&raw const d2d_bitmap_brush_vtbl) as *mut ID2D1BrushVtbl,
    );
    (**brush).u.bitmap.bitmap = unsafe_impl_from_ID2D1Bitmap(bitmap);
    if !(**brush).u.bitmap.bitmap.is_null() {
        ID2D1Bitmap1_AddRef(&raw mut (*(**brush).u.bitmap.bitmap).ID2D1Bitmap1_iface);
    }
    if !bitmap_brush_desc.is_null() {
        (**brush).u.bitmap.extend_mode_x = (*bitmap_brush_desc).extendModeX;
        (**brush).u.bitmap.extend_mode_y = (*bitmap_brush_desc).extendModeY;
        (**brush).u.bitmap.interpolation_mode = (*bitmap_brush_desc).interpolationMode;
    } else {
        (**brush).u.bitmap.extend_mode_x = D2D1_EXTEND_MODE_CLAMP;
        (**brush).u.bitmap.extend_mode_y = D2D1_EXTEND_MODE_CLAMP;
        (**brush).u.bitmap.interpolation_mode = D2D1_INTERPOLATION_MODE_LINEAR;
    }
    WINE_TRACE!("Created brush %p.\n", *brush);
    return S_OK;
}

unsafe extern "C" fn impl_from_ID2D1ImageBrush(iface: *mut ID2D1ImageBrush) -> *mut d2d_brush {
    return ((iface as *mut ID2D1Brush as usize).wrapping_sub(core::mem::offset_of!(d2d_brush, ID2D1Brush_iface))) as *mut d2d_brush;
}
unsafe extern "system" fn d2d_image_brush_QueryInterface(iface: *mut ID2D1ImageBrush, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1ImageBrush)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Brush)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1ImageBrush_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_image_brush_AddRef(iface: *mut ID2D1ImageBrush) -> ULONG {
    let brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*brush).refcount) as *mut core::ffi::c_long) as ULONG;

    TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn d2d_image_brush_Release(mut iface: *mut ID2D1ImageBrush) -> ULONG {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*brush).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        if !(*brush).u.image.image.is_null() {
            ID2D1Image_Release((*brush).u.image.image);
        }
        d2d_brush_destroy(brush);
    }
    return refcount;
}
unsafe extern "system" fn d2d_image_brush_GetFactory(iface: *mut ID2D1ImageBrush, factory: *mut *mut ID2D1Factory) {
    let brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);
    TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*brush).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_image_brush_SetOpacity(iface: *mut ID2D1ImageBrush, opacity: f32) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    (*brush).opacity = opacity;
}
unsafe extern "system" fn d2d_image_brush_SetTransform(iface: *mut ID2D1ImageBrush, transform: *const D2D1_MATRIX_3X2_F) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    (*brush).transform = *transform;
}
unsafe extern "system" fn d2d_image_brush_GetOpacity(iface: *mut ID2D1ImageBrush) -> f32 {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    return (*brush).opacity;
}
unsafe extern "system" fn d2d_image_brush_GetTransform(iface: *mut ID2D1ImageBrush, transform: *mut D2D1_MATRIX_3X2_F) {
    let brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);
    *transform = (*brush).transform;
}
unsafe extern "system" fn d2d_image_brush_SetImage(iface: *mut ID2D1ImageBrush, image: *mut ID2D1Image) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    if !image.is_null() {
        ID2D1Image_AddRef(image);
    }
    if !(*brush).u.image.image.is_null() {
        ID2D1Image_Release((*brush).u.image.image);
    }
    (*brush).u.image.image = image;
}
unsafe extern "system" fn d2d_image_brush_SetExtendModeX(iface: *mut ID2D1ImageBrush, mode: D2D1_EXTEND_MODE) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    (*brush).u.image.extend_mode_x = mode;
}
unsafe extern "system" fn d2d_image_brush_SetExtendModeY(iface: *mut ID2D1ImageBrush, mode: D2D1_EXTEND_MODE) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    (*brush).u.image.extend_mode_y = mode;
}

unsafe extern "system" fn d2d_image_brush_SetInterpolationMode(iface: *mut ID2D1ImageBrush, mode: D2D1_INTERPOLATION_MODE) {
    let brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    (*brush).u.image.interpolation_mode = mode;
}

unsafe extern "system" fn d2d_image_brush_SetSourceRectangle(iface: *mut ID2D1ImageBrush, rect: *const D2D1_RECT_F) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    (*brush).u.image.source_rect = *rect;
}
unsafe extern "system" fn d2d_image_brush_GetImage(iface: *mut ID2D1ImageBrush, image: *mut *mut ID2D1Image) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);
    *image = (*brush).u.image.image;
    if !(*image).is_null() {
        ID2D1Image_AddRef(*image);
    }
}
unsafe extern "system" fn d2d_image_brush_GetExtendModeX(iface: *mut ID2D1ImageBrush) -> D2D1_EXTEND_MODE {
    let brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    return (*brush).u.image.extend_mode_x;
}
unsafe extern "system" fn d2d_image_brush_GetExtendModeY(iface: *mut ID2D1ImageBrush) -> D2D1_EXTEND_MODE {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    return (*brush).u.image.extend_mode_y;
}
unsafe extern "system" fn d2d_image_brush_GetInterpolationMode(iface: *mut ID2D1ImageBrush) -> D2D1_INTERPOLATION_MODE {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    return (*brush).u.image.interpolation_mode;
}
unsafe extern "system" fn d2d_image_brush_GetSourceRectangle(iface: *mut ID2D1ImageBrush, rect: *mut D2D1_RECT_F) {
    let mut brush: *mut d2d_brush = impl_from_ID2D1ImageBrush(iface);

    *rect = (*brush).u.image.source_rect;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_image_brush_create(factory: *mut ID2D1Factory, image: *mut ID2D1Image, image_brush_desc: *const D2D1_IMAGE_BRUSH_PROPERTIES, brush_desc: *const D2D1_BRUSH_PROPERTIES, brush: *mut *mut d2d_brush) -> HRESULT {
    *brush = calloc(1 as usize, core::mem::size_of::<d2d_brush>() as usize) as *mut d2d_brush;
    if (*brush).is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_brush_init(
        *brush,
        factory,
        D2D_BRUSH_TYPE_IMAGE,
        brush_desc,
        core::ptr::addr_of!(d2d_image_brush_vtbl) as *mut ID2D1BrushVtbl,
    );
    (**brush).u.image.image = image;
    if !(**brush).u.image.image.is_null() {
        ID2D1Image_AddRef((**brush).u.image.image);
    }

    (**brush).u.image.source_rect = (*image_brush_desc).sourceRectangle;
    (**brush).u.image.extend_mode_x = (*image_brush_desc).extendModeX;
    (**brush).u.image.extend_mode_y = (*image_brush_desc).extendModeY;
    (**brush).u.image.interpolation_mode = (*image_brush_desc).interpolationMode;

    TRACE!("Created brush %p.\n", *brush);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1Brush(iface: *mut ID2D1Brush) -> *mut d2d_brush {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(
        (((*iface).lpVtbl == core::ptr::addr_of!(d2d_solid_color_brush_vtbl) as *const ID2D1BrushVtbl)
            || ((*iface).lpVtbl == core::ptr::addr_of!(d2d_linear_gradient_brush_vtbl) as *const ID2D1BrushVtbl)
            || ((*iface).lpVtbl == core::ptr::addr_of!(d2d_radial_gradient_brush_vtbl) as *const ID2D1BrushVtbl)
            || ((*iface).lpVtbl == core::ptr::addr_of!(d2d_bitmap_brush_vtbl) as *const ID2D1BrushVtbl)
            || ((*iface).lpVtbl == core::ptr::addr_of!(d2d_image_brush_vtbl) as *const ID2D1BrushVtbl)) as c_int,
    );
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(d2d_brush, ID2D1Brush_iface) as ULONG_PTR,
    ) as *mut d2d_brush;
}

unsafe extern "C" fn texture_address_mode_from_extend_mode(mode: D2D1_EXTEND_MODE) -> D3D11_TEXTURE_ADDRESS_MODE {
    match mode {
        D2D1_EXTEND_MODE_CLAMP => {
            return D3D11_TEXTURE_ADDRESS_CLAMP;
        }
        D2D1_EXTEND_MODE_WRAP => {
            return D3D11_TEXTURE_ADDRESS_WRAP;
        }
        D2D1_EXTEND_MODE_MIRROR => {
            return D3D11_TEXTURE_ADDRESS_MIRROR;
        }
        _ => {
            FIXME!("Unhandled extend mode %#x.\n", mode);
            return D3D11_TEXTURE_ADDRESS_CLAMP;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn d2d_brush_fill_cb(brush: *const d2d_brush, cb: *mut d2d_brush_cb) -> BOOL {
    let mut theta: ::core::ffi::c_float = 0.0;
    let mut sin_theta: ::core::ffi::c_float = 0.0;
    let mut cos_theta: ::core::ffi::c_float = 0.0;
    let mut dpi_scale: ::core::ffi::c_float = 0.0;
    let mut d: ::core::ffi::c_float = 0.0;
    let mut s1: ::core::ffi::c_float = 0.0;
    let mut s2: ::core::ffi::c_float = 0.0;
    let mut t: ::core::ffi::c_float = 0.0;
    let mut u: ::core::ffi::c_float = 0.0;
    let mut bitmap: *mut d2d_bitmap = core::ptr::null_mut();
    let mut v_p: D2D1_POINT_2F = core::mem::zeroed();
    let mut v_q: D2D1_POINT_2F = core::mem::zeroed();
    let mut colour: *mut D2D1_COLOR_F = core::ptr::null_mut();
    let mut b: D2D_MATRIX_3X2_F = core::mem::zeroed();

    if brush.is_null() {
        (*cb).type_ = D2D_BRUSH_TYPE_COUNT;
        return (TRUE) as BOOL;
    }

    (*cb).type_ = (*brush).type_;
    (*cb).opacity = (*brush).opacity;

    match (*brush).type_ {
        D2D_BRUSH_TYPE_SOLID => {
            colour = core::ptr::addr_of_mut!((*cb).u.solid.colour);

            *colour = (*brush).u.solid.color;
            (*colour).r *= (*colour).a;
            (*colour).g *= (*colour).a;
            (*colour).b *= (*colour).a;

            return (TRUE) as BOOL;
        }
        D2D_BRUSH_TYPE_LINEAR => {
            b = (*brush).transform;
            d2d_point_transform(
                core::ptr::addr_of_mut!((*cb).u.linear.start),
                core::ptr::addr_of_mut!(b),
                (*brush).u.linear.start.x,
                (*brush).u.linear.start.y,
            );
            d2d_point_transform(
                core::ptr::addr_of_mut!((*cb).u.linear.end),
                core::ptr::addr_of_mut!(b),
                (*brush).u.linear.end.x,
                (*brush).u.linear.end.y,
            );
            (*cb).u.linear.stop_count = (*(*brush).u.linear.gradient).stop_count;

            return (TRUE) as BOOL;
        }
        D2D_BRUSH_TYPE_RADIAL => {
            b = (*brush).transform;
            d2d_point_transform(
                core::ptr::addr_of_mut!((*cb).u.radial.centre),
                core::ptr::addr_of_mut!(b),
                (*brush).u.radial.centre.x,
                (*brush).u.radial.centre.y,
            );
            b.__bindgen_anon_1.__bindgen_anon_2._32 = 0.0f32;
            b.__bindgen_anon_1.__bindgen_anon_2._31 = b.__bindgen_anon_1.__bindgen_anon_2._32;
            d2d_point_transform(
                core::ptr::addr_of_mut!((*cb).u.radial.offset),
                core::ptr::addr_of_mut!(b),
                (*brush).u.radial.offset.x,
                (*brush).u.radial.offset.y,
            );

            /* After a transformation, the axes of the ellipse are no longer
             * necessarily orthogonal, but they are conjugate diameters.
             *
             * A = ⎡a.x b.x⎤
             *     ⎣a.y b.y⎦
             *
             *   = ⎡cos(θ) -sin(θ)⎤⎡σ₁ 0 ⎤⎡cos(φ) -sin(φ)⎤
             *     ⎣sin(θ)  cos(θ)⎦⎣0  σ₂⎦⎣sin(φ)  cos(φ)⎦
             *
             * a' = [σ₁· cos(θ) σ₁·sin(θ)]
             * b' = [σ₂·-sin(θ) σ₂·cos(θ)] */

            d2d_point_set(
                core::ptr::addr_of_mut!(v_p),
                (*brush).u.radial.radius.x * b.__bindgen_anon_1.__bindgen_anon_2._11,
                (*brush).u.radial.radius.y * b.__bindgen_anon_1.__bindgen_anon_2._21,
            );
            d2d_point_set(
                core::ptr::addr_of_mut!(v_q),
                (*brush).u.radial.radius.x * b.__bindgen_anon_1.__bindgen_anon_2._12,
                (*brush).u.radial.radius.y * b.__bindgen_anon_1.__bindgen_anon_2._22,
            );

            t = 0.5f32 * d2d_point_dot(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of_mut!(v_p));
            u = 0.5f32 * d2d_point_dot(core::ptr::addr_of_mut!(v_q), core::ptr::addr_of_mut!(v_q));
            s1 = t + u;

            t = t - u;
            u = d2d_point_dot(core::ptr::addr_of_mut!(v_p), core::ptr::addr_of_mut!(v_q));
            s2 = sqrtf(t * t + u * u);

            theta = (0.5f32 as f64 * atan2(u as f64, t as f64)) as f32;
            sin_theta = sinf(theta);
            cos_theta = cosf(theta);

            t = sqrtf(s1 + s2);
            d2d_point_set(
                core::ptr::addr_of_mut!((*cb).u.radial.ra),
                t * cos_theta,
                t * sin_theta,
            );
            t = sqrtf(s1 - s2);
            d2d_point_set(
                core::ptr::addr_of_mut!((*cb).u.radial.rb),
                t * -sin_theta,
                t * cos_theta,
            );

            (*cb).u.radial.stop_count = (*(*brush).u.linear.gradient).stop_count;

            return (TRUE) as BOOL;
        }
        D2D_BRUSH_TYPE_BITMAP | D2D_BRUSH_TYPE_IMAGE => {
            let mut image_bitmap: *mut ID2D1Bitmap = core::ptr::null_mut();

            if (*brush).type_ == D2D_BRUSH_TYPE_BITMAP {
                bitmap = (*brush).u.bitmap.bitmap;
            } else {
                if ID2D1Image_QueryInterface(
                    (*brush).u.image.image,
                    core::ptr::addr_of!(IID_ID2D1Bitmap),
                    core::ptr::addr_of_mut!(image_bitmap) as *mut *mut ::core::ffi::c_void,
                ) < 0
                {
                    WINE_FIXME!("Only image brushes with bitmaps are supported.\n");
                    return (FALSE) as BOOL;
                }

                bitmap = unsafe_impl_from_ID2D1Bitmap(image_bitmap);
                (*cb).type_ = D2D_BRUSH_TYPE_BITMAP;
            }

            /* Scale for bitmap size and dpi. */
            b = (*brush).transform;
            dpi_scale = (*bitmap).pixel_size.width as ::core::ffi::c_float
                * (96.0f32 / (*bitmap).dpi_x);
            b.__bindgen_anon_1.__bindgen_anon_2._11 *= dpi_scale;
            b.__bindgen_anon_1.__bindgen_anon_2._21 *= dpi_scale;
            dpi_scale = (*bitmap).pixel_size.height as ::core::ffi::c_float
                * (96.0f32 / (*bitmap).dpi_y);
            b.__bindgen_anon_1.__bindgen_anon_2._12 *= dpi_scale;
            b.__bindgen_anon_1.__bindgen_anon_2._22 *= dpi_scale;

            /* Invert the matrix. (Because the matrix is applied to the
             * sampling coordinates. I.e., to scale the bitmap by 2 we need to
             * divide the coordinates by 2.) */
            d = b.__bindgen_anon_1.__bindgen_anon_2._11 * b.__bindgen_anon_1.__bindgen_anon_2._22 - b.__bindgen_anon_1.__bindgen_anon_2._21 * b.__bindgen_anon_1.__bindgen_anon_2._12;
            if d != 0.0f32 {
                (*cb).u.bitmap._11 = b.__bindgen_anon_1.__bindgen_anon_2._22 / d;
                (*cb).u.bitmap._21 = -b.__bindgen_anon_1.__bindgen_anon_2._21 / d;
                (*cb).u.bitmap._31 = (b.__bindgen_anon_1.__bindgen_anon_2._21 * b.__bindgen_anon_1.__bindgen_anon_2._32 - b.__bindgen_anon_1.__bindgen_anon_2._31 * b.__bindgen_anon_1.__bindgen_anon_2._22) / d;
                (*cb).u.bitmap._12 = -b.__bindgen_anon_1.__bindgen_anon_2._12 / d;
                (*cb).u.bitmap._22 = b.__bindgen_anon_1.__bindgen_anon_2._11 / d;
                (*cb).u.bitmap._32 = -(b.__bindgen_anon_1.__bindgen_anon_2._11 * b.__bindgen_anon_1.__bindgen_anon_2._32 - b.__bindgen_anon_1.__bindgen_anon_2._31 * b.__bindgen_anon_1.__bindgen_anon_2._12) / d;
            }

            (*cb).u.bitmap.ignore_alpha =
                ((*bitmap).format.alphaMode == D2D1_ALPHA_MODE_IGNORE) as ::core::ffi::c_int as BOOL;

            if !image_bitmap.is_null() {
                ID2D1Bitmap_Release(image_bitmap);
            }

            return (TRUE) as BOOL;
        }
        _ => {
            WINE_FIXME!("Unhandled brush type %#x.\n", (*brush).type_ as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn d2d_brush_bind_bitmap(
    bitmap: *mut d2d_bitmap,
    context: *mut d2d_device_context,
    extend_mode_x: D2D1_EXTEND_MODE,
    extend_mode_y: D2D1_EXTEND_MODE,
    interpolation_mode: D2D1_INTERPOLATION_MODE,
    brush_idx: ::core::ffi::c_uint,
) {
    let mut sampler_state: *mut *mut ID3D11SamplerState = ::core::ptr::null_mut();
    let mut d3d_context: *mut ID3D11DeviceContext = ::core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    ID3D11Device1_GetImmediateContext((*context).d3d_device, &raw mut d3d_context);
    ID3D11DeviceContext_PSSetShaderResources(
        d3d_context,
        brush_idx as UINT,
        1 as UINT,
        &raw mut (*bitmap).srv,
    );

    sampler_state = (&raw mut *(&raw mut *(&raw mut (*context).sampler_states
        as *mut [[*mut ID3D11SamplerState; 3]; 3])
        .offset((interpolation_mode as ::core::ffi::c_uint).wrapping_rem(
            D2D_SAMPLER_INTERPOLATION_MODE_COUNT as ::core::ffi::c_uint,
        ) as isize) as *mut [*mut ID3D11SamplerState; 3])
        .offset((extend_mode_x as ::core::ffi::c_uint).wrapping_rem(
            D2D_SAMPLER_EXTEND_MODE_COUNT as ::core::ffi::c_uint,
        ) as isize) as *mut *mut ID3D11SamplerState)
        .offset((extend_mode_y as ::core::ffi::c_uint).wrapping_rem(
            D2D_SAMPLER_EXTEND_MODE_COUNT as ::core::ffi::c_uint,
        ) as isize) as *mut *mut ID3D11SamplerState;

    if (*sampler_state).is_null() {
        let mut sampler_desc: D3D11_SAMPLER_DESC = core::mem::zeroed();

        if interpolation_mode as ::core::ffi::c_uint
            == D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR as ::core::ffi::c_uint
        {
            sampler_desc.Filter = D3D11_FILTER_MIN_MAG_MIP_POINT;
        } else {
            sampler_desc.Filter = D3D11_FILTER_MIN_MAG_MIP_LINEAR;
        }
        sampler_desc.AddressU = texture_address_mode_from_extend_mode(extend_mode_x);
        sampler_desc.AddressV = texture_address_mode_from_extend_mode(extend_mode_y);
        sampler_desc.AddressW = D3D11_TEXTURE_ADDRESS_CLAMP;
        sampler_desc.MipLODBias = 0.0f32 as FLOAT;
        sampler_desc.MaxAnisotropy = 0;
        sampler_desc.ComparisonFunc = D3D11_COMPARISON_NEVER;
        sampler_desc.BorderColor[0 as usize] = 0.0f32 as FLOAT;
        sampler_desc.BorderColor[1 as usize] = 0.0f32 as FLOAT;
        sampler_desc.BorderColor[2 as usize] = 0.0f32 as FLOAT;
        sampler_desc.BorderColor[3 as usize] = 0.0f32 as FLOAT;
        sampler_desc.MinLOD = 0.0f32 as FLOAT;
        sampler_desc.MaxLOD = 0.0f32 as FLOAT;

        hr = ID3D11Device1_CreateSamplerState((*context).d3d_device, &raw mut sampler_desc, sampler_state);
        if hr < 0 {
            ERR!("Failed to create sampler state, hr %#lx.\n", hr);
        }
    }

    ID3D11DeviceContext_PSSetSamplers(
        d3d_context,
        brush_idx as UINT,
        1 as UINT,
        sampler_state,
    );
    ID3D11DeviceContext_Release(d3d_context);
}

unsafe extern "C" fn d2d_brush_bind_image(
    brush: *mut d2d_brush,
    context: *mut d2d_device_context,
    brush_idx: u32,
) {
    let mut image_bitmap: *mut ID2D1Bitmap = core::ptr::null_mut();
    let mut bitmap: *mut d2d_bitmap = core::ptr::null_mut();

    if ID2D1Image_QueryInterface(
        (*brush).u.image.image,
        &raw const IID_ID2D1Bitmap,
        &raw mut image_bitmap as *mut *mut core::ffi::c_void,
    ) < 0
    {
        WINE_FIXME!("Only image brushes with bitmaps are supported.\n");
        return;
    }

    bitmap = unsafe_impl_from_ID2D1Bitmap(image_bitmap);

    d2d_brush_bind_bitmap(
        bitmap,
        context,
        (*brush).u.image.extend_mode_x,
        (*brush).u.image.extend_mode_y,
        (*brush).u.image.interpolation_mode,
        brush_idx,
    );

    ID2D1Bitmap_Release(image_bitmap);
}
#[no_mangle]
pub unsafe extern "C" fn d2d_brush_bind_resources(brush: *mut d2d_brush, context: *mut d2d_device_context, brush_idx: ::core::ffi::c_uint) {
    if (*brush).type_ == D2D_BRUSH_TYPE_SOLID {
    } else if (*brush).type_ == D2D_BRUSH_TYPE_LINEAR {
        d2d_gradient_bind((*brush).u.linear.gradient, (*context).d3d_device, brush_idx);
    } else if (*brush).type_ == D2D_BRUSH_TYPE_RADIAL {
        d2d_gradient_bind((*brush).u.radial.gradient, (*context).d3d_device, brush_idx);
    } else if (*brush).type_ == D2D_BRUSH_TYPE_BITMAP {
        d2d_brush_bind_bitmap(
            (*brush).u.bitmap.bitmap,
            context,
            (*brush).u.bitmap.extend_mode_x,
            (*brush).u.bitmap.extend_mode_y,
            (*brush).u.bitmap.interpolation_mode,
            brush_idx,
        );
    } else if (*brush).type_ == D2D_BRUSH_TYPE_IMAGE {
        d2d_brush_bind_image(brush, context, brush_idx);
    } else {
        FIXME!("Unhandled brush type %#x.\n", (*brush).type_);
    }
}

// COM vtable tables — generated from brush.c by vtbl_gen.py
/// brush.c:118 `static const ID2D1GradientStopCollectionVtbl d2d_gradient_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_gradient_vtbl: ID2D1GradientStopCollectionVtbl = ID2D1GradientStopCollectionVtbl {
    QueryInterface: Some(d2d_gradient_QueryInterface),
    AddRef: Some(d2d_gradient_AddRef),
    Release: Some(d2d_gradient_Release),
    GetFactory: Some(d2d_gradient_GetFactory),
    GetGradientStopCount: Some(d2d_gradient_GetGradientStopCount),
    GetGradientStops: Some(d2d_gradient_GetGradientStops),
    GetColorInterpolationGamma: Some(d2d_gradient_GetColorInterpolationGamma),
    GetExtendMode: Some(d2d_gradient_GetExtendMode),
};

/// brush.c:375 `static const ID2D1SolidColorBrushVtbl d2d_solid_color_brush_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_solid_color_brush_vtbl: ID2D1SolidColorBrushVtbl = ID2D1SolidColorBrushVtbl {
    QueryInterface: Some(d2d_solid_color_brush_QueryInterface),
    AddRef: Some(d2d_solid_color_brush_AddRef),
    Release: Some(d2d_solid_color_brush_Release),
    GetFactory: Some(d2d_solid_color_brush_GetFactory),
    SetOpacity: Some(d2d_solid_color_brush_SetOpacity),
    SetTransform: Some(d2d_solid_color_brush_SetTransform),
    GetOpacity: Some(d2d_solid_color_brush_GetOpacity),
    GetTransform: Some(d2d_solid_color_brush_GetTransform),
    SetColor: Some(d2d_solid_color_brush_SetColor),
    GetColor: Some(d2d_solid_color_brush_GetColor),
};

/// brush.c:555 `static const ID2D1LinearGradientBrushVtbl d2d_linear_gradient_brush_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_linear_gradient_brush_vtbl: ID2D1LinearGradientBrushVtbl = ID2D1LinearGradientBrushVtbl {
    QueryInterface: Some(d2d_linear_gradient_brush_QueryInterface),
    AddRef: Some(d2d_linear_gradient_brush_AddRef),
    Release: Some(d2d_linear_gradient_brush_Release),
    GetFactory: Some(d2d_linear_gradient_brush_GetFactory),
    SetOpacity: Some(d2d_linear_gradient_brush_SetOpacity),
    SetTransform: Some(d2d_linear_gradient_brush_SetTransform),
    GetOpacity: Some(d2d_linear_gradient_brush_GetOpacity),
    GetTransform: Some(d2d_linear_gradient_brush_GetTransform),
    SetStartPoint: Some(d2d_linear_gradient_brush_SetStartPoint),
    SetEndPoint: Some(d2d_linear_gradient_brush_SetEndPoint),
    GetStartPoint: Some(d2d_linear_gradient_brush_GetStartPoint),
    GetEndPoint: Some(d2d_linear_gradient_brush_GetEndPoint),
    GetGradientStopCollection: Some(d2d_linear_gradient_brush_GetGradientStopCollection),
};

/// brush.c:778 `static const ID2D1RadialGradientBrushVtbl d2d_radial_gradient_brush_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_radial_gradient_brush_vtbl: ID2D1RadialGradientBrushVtbl = ID2D1RadialGradientBrushVtbl {
    QueryInterface: Some(d2d_radial_gradient_brush_QueryInterface),
    AddRef: Some(d2d_radial_gradient_brush_AddRef),
    Release: Some(d2d_radial_gradient_brush_Release),
    GetFactory: Some(d2d_radial_gradient_brush_GetFactory),
    SetOpacity: Some(d2d_radial_gradient_brush_SetOpacity),
    SetTransform: Some(d2d_radial_gradient_brush_SetTransform),
    GetOpacity: Some(d2d_radial_gradient_brush_GetOpacity),
    GetTransform: Some(d2d_radial_gradient_brush_GetTransform),
    SetCenter: Some(d2d_radial_gradient_brush_SetCenter),
    SetGradientOriginOffset: Some(d2d_radial_gradient_brush_SetGradientOriginOffset),
    SetRadiusX: Some(d2d_radial_gradient_brush_SetRadiusX),
    SetRadiusY: Some(d2d_radial_gradient_brush_SetRadiusY),
    GetCenter: Some(d2d_radial_gradient_brush_GetCenter),
    GetGradientOriginOffset: Some(d2d_radial_gradient_brush_GetGradientOriginOffset),
    GetRadiusX: Some(d2d_radial_gradient_brush_GetRadiusX),
    GetRadiusY: Some(d2d_radial_gradient_brush_GetRadiusY),
    GetGradientStopCollection: Some(d2d_radial_gradient_brush_GetGradientStopCollection),
};

/// brush.c:1054 `static const ID2D1BitmapBrush1Vtbl d2d_bitmap_brush_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_bitmap_brush_vtbl: ID2D1BitmapBrush1Vtbl = ID2D1BitmapBrush1Vtbl {
    QueryInterface: Some(d2d_bitmap_brush_QueryInterface),
    AddRef: Some(d2d_bitmap_brush_AddRef),
    Release: Some(d2d_bitmap_brush_Release),
    GetFactory: Some(d2d_bitmap_brush_GetFactory),
    SetOpacity: Some(d2d_bitmap_brush_SetOpacity),
    SetTransform: Some(d2d_bitmap_brush_SetTransform),
    GetOpacity: Some(d2d_bitmap_brush_GetOpacity),
    GetTransform: Some(d2d_bitmap_brush_GetTransform),
    SetExtendModeX: Some(d2d_bitmap_brush_SetExtendModeX),
    SetExtendModeY: Some(d2d_bitmap_brush_SetExtendModeY),
    SetInterpolationMode: Some(d2d_bitmap_brush_SetInterpolationMode),
    SetBitmap: Some(d2d_bitmap_brush_SetBitmap),
    GetExtendModeX: Some(d2d_bitmap_brush_GetExtendModeX),
    GetExtendModeY: Some(d2d_bitmap_brush_GetExtendModeY),
    GetInterpolationMode: Some(d2d_bitmap_brush_GetInterpolationMode),
    GetBitmap: Some(d2d_bitmap_brush_GetBitmap),
    SetInterpolationMode1: Some(d2d_bitmap_brush_SetInterpolationMode1),
    GetInterpolationMode1: Some(d2d_bitmap_brush_GetInterpolationMode1),
};

/// brush.c:1301 `static const ID2D1ImageBrushVtbl d2d_image_brush_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_image_brush_vtbl: ID2D1ImageBrushVtbl = ID2D1ImageBrushVtbl {
    QueryInterface: Some(d2d_image_brush_QueryInterface),
    AddRef: Some(d2d_image_brush_AddRef),
    Release: Some(d2d_image_brush_Release),
    GetFactory: Some(d2d_image_brush_GetFactory),
    SetOpacity: Some(d2d_image_brush_SetOpacity),
    SetTransform: Some(d2d_image_brush_SetTransform),
    GetOpacity: Some(d2d_image_brush_GetOpacity),
    GetTransform: Some(d2d_image_brush_GetTransform),
    SetImage: Some(d2d_image_brush_SetImage),
    SetExtendModeX: Some(d2d_image_brush_SetExtendModeX),
    SetExtendModeY: Some(d2d_image_brush_SetExtendModeY),
    SetInterpolationMode: Some(d2d_image_brush_SetInterpolationMode),
    SetSourceRectangle: Some(d2d_image_brush_SetSourceRectangle),
    GetImage: Some(d2d_image_brush_GetImage),
    GetExtendModeX: Some(d2d_image_brush_GetExtendModeX),
    GetExtendModeY: Some(d2d_image_brush_GetExtendModeY),
    GetInterpolationMode: Some(d2d_image_brush_GetInterpolationMode),
    GetSourceRectangle: Some(d2d_image_brush_GetSourceRectangle),
};
