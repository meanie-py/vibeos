use crate::prelude::*;
use core::ffi::c_void;

const __WINE_DBCL_TRACE: ::core::ffi::c_int = 3;

unsafe extern "C" fn impl_from_ID2D1StrokeStyle1(iface: *mut ID2D1StrokeStyle1) -> *mut d2d_stroke_style {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_stroke_style, ID2D1StrokeStyle1_iface)) as *mut d2d_stroke_style;
}

unsafe extern "system" fn d2d_stroke_style_QueryInterface(iface: *mut ID2D1StrokeStyle1, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1StrokeStyle)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1StrokeStyle1_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_stroke_style_AddRef(iface: *mut ID2D1StrokeStyle1) -> ULONG {
    let style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*style).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_stroke_style_Release(iface: *mut ID2D1StrokeStyle1) -> ULONG {
    let style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*style).refcount) as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        ID2D1Factory_Release((*style).factory);
        if (*style).desc.dashStyle as ::core::ffi::c_uint == D2D1_DASH_STYLE_CUSTOM as ::core::ffi::c_uint {
            free((*style).dashes as *mut ::core::ffi::c_void);
        }
        free(style as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_stroke_style_GetFactory(
    iface: *mut ID2D1StrokeStyle1,
    factory: *mut *mut ID2D1Factory,
) {
    let style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*style).factory;
    ID2D1Factory_AddRef(*factory);
}

unsafe extern "system" fn d2d_stroke_style_GetStartCap(
    iface: *mut ID2D1StrokeStyle1,
) -> D2D1_CAP_STYLE {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*style).desc.startCap;
}
unsafe extern "system" fn d2d_stroke_style_GetEndCap(
    mut iface: *mut ID2D1StrokeStyle1,
) -> D2D1_CAP_STYLE {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/directx/wine/d2d1/stroke.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d2d_stroke_style_GetEndCap\0" as *const u8 as *const ::core::ffi::c_char,
            97 as ::core::ffi::c_int,
            b"iface %p.\n\0" as *const u8 as *const ::core::ffi::c_char,
            iface,
        );
    }
    return (*style).desc.endCap;
}

unsafe extern "system" fn d2d_stroke_style_GetDashCap(iface: *mut ID2D1StrokeStyle1) -> D2D1_CAP_STYLE {
    let style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    TRACE!("iface %p.\n", iface);

    return (*style).desc.dashCap;
}

unsafe extern "system" fn d2d_stroke_style_GetMiterLimit(iface: *mut ID2D1StrokeStyle1) -> f32 {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    TRACE!("iface %p.\n", iface);

    return (*style).desc.miterLimit;
}
unsafe extern "system" fn d2d_stroke_style_GetLineJoin(
    mut iface: *mut ID2D1StrokeStyle1,
) -> D2D1_LINE_JOIN {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*style).desc.lineJoin;
}
unsafe extern "system" fn d2d_stroke_style_GetDashOffset(iface: *mut ID2D1StrokeStyle1) -> f32 {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    return (*style).desc.dashOffset;
}
unsafe extern "system" fn d2d_stroke_style_GetDashStyle(iface: *mut ID2D1StrokeStyle1) -> D2D1_DASH_STYLE {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    TRACE!("iface %p.\n", iface);

    return (*style).desc.dashStyle;
}
unsafe extern "system" fn d2d_stroke_style_GetDashesCount(iface: *mut ID2D1StrokeStyle1) -> UINT32 {
    let style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    return (*style).dash_count;
}

unsafe extern "system" fn d2d_stroke_style_GetDashes(iface: *mut ID2D1StrokeStyle1, dashes: *mut f32, dash_count: UINT32) {
    let style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    memcpy(dashes as *mut core::ffi::c_void, (*style).dashes as *const core::ffi::c_void, min!((*style).dash_count, dash_count) as usize * core::mem::size_of::<f32>());
    if dash_count > (*style).dash_count {
        memset(dashes.add((*style).dash_count as usize) as *mut core::ffi::c_void, 0 as core::ffi::c_int, (dash_count.wrapping_sub((*style).dash_count) as usize) * core::mem::size_of::<f32>());
    }
}
unsafe extern "system" fn d2d_stroke_style_GetStrokeTransformType(iface: *mut ID2D1StrokeStyle1) -> D2D1_STROKE_TRANSFORM_TYPE {
    let mut style: *mut d2d_stroke_style = impl_from_ID2D1StrokeStyle1(iface);

    WINE_TRACE!("iface %p.\n", iface);

    return (*style).desc.transformType;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1StrokeStyle(iface: *mut ID2D1StrokeStyle) -> *mut d2d_stroke_style {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    ASSERT!(
        (*iface).lpVtbl as *const ID2D1StrokeStyle1Vtbl
            == core::ptr::addr_of!(d2d_stroke_style_vtbl)
    );
    return (iface as *mut u8)
        .sub(core::mem::offset_of!(d2d_stroke_style, ID2D1StrokeStyle1_iface))
        as *mut d2d_stroke_style;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_stroke_style_init(
    style: *mut d2d_stroke_style,
    factory: *mut ID2D1Factory,
    desc: *const D2D1_STROKE_STYLE_PROPERTIES1,
    dashes: *const f32,
    dash_count: UINT32,
) -> HRESULT {
    static mut builtin_dash_styles: [(UINT32, [f32; 6]); 5] = [
        (0, [0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32]),
        (2, [2.0f32, 2.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32]),
        (2, [0.0f32, 2.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32]),
        (4, [2.0f32, 2.0f32, 0.0f32, 2.0f32, 0.0f32, 0.0f32]),
        (6, [2.0f32, 2.0f32, 0.0f32, 2.0f32, 0.0f32, 2.0f32]),
    ];

    if (*desc).dashStyle as u32 > D2D1_DASH_STYLE_CUSTOM as u32 {
        return E_INVALIDARG;
    }

    if (*desc).transformType as u32 != D2D1_STROKE_TRANSFORM_TYPE_NORMAL as u32 {
        FIXME!("transformType %d is not supported\n", (*desc).transformType);
    }

    (*style).ID2D1StrokeStyle1_iface.lpVtbl =
        core::ptr::addr_of!(d2d_stroke_style_vtbl) as *const ID2D1StrokeStyle1Vtbl;
    (*style).refcount = 1;

    if (*desc).dashStyle as u32 == D2D1_DASH_STYLE_CUSTOM as u32 {
        if dashes.is_null() || dash_count == 0 {
            return E_INVALIDARG;
        }

        (*style).dashes = calloc(
            dash_count as usize,
            core::mem::size_of::<f32>(),
        ) as *mut f32;
        if (*style).dashes.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*style).dashes as *mut core::ffi::c_void,
            dashes as *const core::ffi::c_void,
            (dash_count as usize).wrapping_mul(core::mem::size_of::<f32>()),
        );
        (*style).dash_count = dash_count;
    } else {
        if !dashes.is_null() {
            return E_INVALIDARG;
        }

        (*style).dashes = core::ptr::addr_of!(
            builtin_dash_styles[(*desc).dashStyle as usize].1
        ) as *mut f32;
        (*style).dash_count = builtin_dash_styles[(*desc).dashStyle as usize].0;
    }

    (*style).factory = factory;
    ID2D1Factory_AddRef((*style).factory);
    (*style).desc = *desc;

    return S_OK;
}

// COM vtable tables — generated from stroke.c by vtbl_gen.py
/// stroke.c:176 `static const ID2D1StrokeStyle1Vtbl d2d_stroke_style_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_stroke_style_vtbl: ID2D1StrokeStyle1Vtbl = ID2D1StrokeStyle1Vtbl {
    QueryInterface: Some(d2d_stroke_style_QueryInterface),
    AddRef: Some(d2d_stroke_style_AddRef),
    Release: Some(d2d_stroke_style_Release),
    GetFactory: Some(d2d_stroke_style_GetFactory),
    GetStartCap: Some(d2d_stroke_style_GetStartCap),
    GetEndCap: Some(d2d_stroke_style_GetEndCap),
    GetDashCap: Some(d2d_stroke_style_GetDashCap),
    GetMiterLimit: Some(d2d_stroke_style_GetMiterLimit),
    GetLineJoin: Some(d2d_stroke_style_GetLineJoin),
    GetDashOffset: Some(d2d_stroke_style_GetDashOffset),
    GetDashStyle: Some(d2d_stroke_style_GetDashStyle),
    GetDashesCount: Some(d2d_stroke_style_GetDashesCount),
    GetDashes: Some(d2d_stroke_style_GetDashes),
    GetStrokeTransformType: Some(d2d_stroke_style_GetStrokeTransformType),
};
