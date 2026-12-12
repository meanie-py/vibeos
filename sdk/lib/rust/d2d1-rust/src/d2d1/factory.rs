use crate::d2d1::dc_render_target::d2d_dc_render_target_init;
use crate::d2d1::effect::d2d_effect_init_properties;
use crate::d2d1::effect::d2d_effect_properties_add;
use crate::d2d1::effect::d2d_effect_properties_get_property_by_name;
use crate::d2d1::effect::d2d_effect_property_get_uint32_value;
use crate::d2d1::effect::d2d_effect_subproperties_add;
use crate::d2d1::effect::d2d_effects_init_builtins;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d2d_settings_tag {
    pub max_version_factory: ::core::ffi::c_uint,
}

pub static RUSTCONV_WSTR_0270F6511F27: [u16; 8] = [0x006Du16, 0x0061, 0x0078, 0x0069, 0x006D, 0x0075, 0x006D, 0x0000];
pub static RUSTCONV_WSTR_24CF904861B5: [u16; 5] = [0x0062u16, 0x006F, 0x006F, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_2BA9CED99457: [u16; 7] = [0x0041u16, 0x0075, 0x0074, 0x0068, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_37A90784C970: [u16; 7] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_3B8BF4000A7A: [u16; 5] = [0x0074u16, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_400E44E0C82C: [u16; 7] = [0x0075u16, 0x0069, 0x006E, 0x0074, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_415A7A584334: [u16; 4] = [0x0078u16, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_415F6862B75E: [u16; 6] = [0x0061u16, 0x0072, 0x0072, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_43D6A50A9C79: [u16; 13] = [
    0x0063u16, 0x006F, 0x006C, 0x006F, 0x0072, 0x0063, 0x006F, 0x006E, 0x0074, 0x0065,
    0x0078, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_53BFCAB632F6: [u16; 10] = [0x006Du16, 0x0061, 0x0074, 0x0072, 0x0069, 0x0078, 0x0033, 0x0078, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_5A3663C0DAA6: [u16; 8] = [0x0076u16, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_5D42FE36FC7E: [u16; 6] = [0x0066u16, 0x006C, 0x006F, 0x0061, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_672398BDC9EA: [u16; 6] = [0x0049u16, 0x006E, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_6AC123285056: [u16; 12] = [
    0x0044u16, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_7226F28FF7C9: [u16; 5] = [0x0065u16, 0x006E, 0x0075, 0x006D, 0x0000];
pub static RUSTCONV_WSTR_80A21E5645D5: [u16; 6] = [0x0069u16, 0x006E, 0x0074, 0x0033, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_891FFBB8BE4A: [u16; 11] = [
    0x0049u16, 0x0073, 0x0052, 0x0065, 0x0061, 0x0064, 0x004F, 0x006E, 0x006C, 0x0079,
    0x0000,
];
pub static RUSTCONV_WSTR_8964B53111B4: [u16; 8] = [0x0076u16, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9773654AA6CF: [u16; 5] = [0x006Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_9DCD07A980FB: [u16; 7] = [0x0045u16, 0x0066, 0x0066, 0x0065, 0x0063, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_A023D6E63D3A: [u16; 9] = [0x0069u16, 0x0075, 0x006E, 0x006B, 0x006E, 0x006F, 0x0077, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_A883C0AFCAE8: [u16; 5] = [0x0062u16, 0x006C, 0x006F, 0x0062, 0x0000];
pub static RUSTCONV_WSTR_ABAFDB67F6F7: [u16; 6] = [0x0076u16, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_B242AF06724D: [u16; 12] = [
    0x0044u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x004E, 0x0061, 0x006D,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B4361B9E4EB6: [u16; 8] = [0x0076u16, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0033, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_D1D22F5E5730: [u16; 10] = [0x004Du16, 0x0061, 0x0078, 0x0049, 0x006E, 0x0070, 0x0075, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_DE0F5798895E: [u16; 10] = [0x006Du16, 0x0061, 0x0074, 0x0072, 0x0069, 0x0078, 0x0035, 0x0078, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_E400A611C7BA: [u16; 10] = [0x004Du16, 0x0069, 0x006E, 0x0049, 0x006E, 0x0070, 0x0075, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_E8E929BA166D: [u16; 10] = [0x006Du16, 0x0061, 0x0074, 0x0072, 0x0069, 0x0078, 0x0034, 0x0078, 0x0033, 0x0000];
pub static RUSTCONV_WSTR_E8ECEDB861EA: [u16; 9] = [0x0050u16, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_EB5C3AE46538: [u16; 10] = [0x006Du16, 0x0061, 0x0074, 0x0072, 0x0069, 0x0078, 0x0034, 0x0078, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_EB944F3541D4: [u16; 6] = [0x0063u16, 0x006C, 0x0073, 0x0069, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F1BB1BF3F07D: [u16; 7] = [0x0073u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_F3C6A8F2AC47: [u16; 4] = [0x0025u16, 0x006C, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_F7F7FC361077: [u16; 9] = [0x0043u16, 0x0061, 0x0074, 0x0065, 0x0067, 0x006F, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_FACDF013779D: [u16; 8] = [0x006Du16, 0x0069, 0x006E, 0x0069, 0x006D, 0x0075, 0x006D, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut d2d_settings: d2d_settings_tag = d2d_settings_tag {
    max_version_factory: !(0 as ::core::ffi::c_uint),
};

unsafe extern "C" fn d2d_effect_registration_cleanup(reg: *mut d2d_effect_registration) {
    ID2D1Properties_Release(core::ptr::addr_of_mut!((*(*reg).properties).ID2D1Properties_iface));
    free(reg as *mut core::ffi::c_void);
}

unsafe extern "C" fn impl_from_ID2D1Factory7(iface: *mut ID2D1Factory7) -> *mut d2d_factory {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(d2d_factory, ID2D1Factory7_iface),
    ) as *mut d2d_factory;
}

unsafe extern "C" fn impl_from_ID2D1Multithread(iface: *mut ID2D1Multithread) -> *mut d2d_factory {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(d2d_factory, ID2D1Multithread_iface)))
        as *mut d2d_factory;
}
unsafe extern "system" fn d2d_factory_builtins_initonce(once: *mut INIT_ONCE, param: *mut core::ffi::c_void, context: *mut *mut core::ffi::c_void) -> BOOL {
    d2d_effects_init_builtins(param as *mut d2d_factory);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn d2d_factory_init_builtin_effects(factory: *mut d2d_factory) {
    InitOnceExecuteOnce(
        core::ptr::addr_of_mut!((*factory).init_builtins),
        Some(d2d_factory_builtins_initonce),
        factory as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn d2d_factory_register_effect(
    factory: *mut d2d_factory,
    effect: *mut d2d_effect_registration,
) {
    list_add_tail(
        core::ptr::addr_of_mut!((*factory).effects),
        core::ptr::addr_of_mut!((*effect).entry),
    );
}
#[no_mangle]
pub unsafe extern "C" fn d2d_factory_get_registered_effect(iface: *mut ID2D1Factory, id: *const GUID) -> *mut d2d_effect_registration {
    let factory: *mut d2d_factory = unsafe_impl_from_ID2D1Factory(iface);
    let mut reg: *mut d2d_effect_registration = core::ptr::null_mut::<d2d_effect_registration>();

    d2d_factory_init_builtin_effects(factory);

    reg = ((*factory).effects.next as *mut u8).offset(
        -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
    ) as *mut d2d_effect_registration;
    while &raw mut (*reg).entry != &raw mut (*factory).effects {
        if IsEqualGUID!(id, &raw const (*reg).id) != false {
            return reg;
        }
        reg = ((*reg).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
        ) as *mut d2d_effect_registration;
    }

    core::ptr::null_mut::<d2d_effect_registration>()
}

unsafe extern "C" fn d2d_factory_reload_sysmetrics(factory: *mut d2d_factory) -> HRESULT {
    let mut hdc: HDC = core::ptr::null_mut();
    hdc = GetDC(core::ptr::null_mut());
    if hdc.is_null() {
        (*factory).dpi_y = 96.0f32;
        (*factory).dpi_x = (*factory).dpi_y;
        return E_FAIL;
    }
    (*factory).dpi_x = GetDeviceCaps(hdc, (LOGPIXELSX as i32)) as f32;
    (*factory).dpi_y = GetDeviceCaps(hdc, (LOGPIXELSY as i32)) as f32;
    ReleaseDC(core::ptr::null_mut(), hdc);
    return S_OK;
}

unsafe extern "system" fn d2d_factory_QueryInterface(iface: *mut ID2D1Factory7, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);

    if (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory7)) && d2d_settings.max_version_factory >= 7)
        || (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory6)) && d2d_settings.max_version_factory >= 6)
        || (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory5)) && d2d_settings.max_version_factory >= 5)
        || (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory4)) && d2d_settings.max_version_factory >= 4)
        || (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory3)) && d2d_settings.max_version_factory >= 3)
        || (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory2)) && d2d_settings.max_version_factory >= 2)
        || (IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory1)) && d2d_settings.max_version_factory >= 1)
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Factory))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1Factory7_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Multithread)) {
        ID2D1Factory7_AddRef(iface);
        *out = core::ptr::addr_of_mut!((*factory).ID2D1Multithread_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_factory_AddRef(iface: *mut ID2D1Factory7) -> ULONG {
    let factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*factory).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_factory_Release(mut iface: *mut ID2D1Factory7) -> ULONG {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        &raw mut (*factory).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    let mut reg: *mut d2d_effect_registration = ::core::ptr::null_mut::<d2d_effect_registration>();
    let mut reg2: *mut d2d_effect_registration = ::core::ptr::null_mut::<d2d_effect_registration>();
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        if !(*factory).device.is_null() {
            ID3D10Device1_Release((*factory).device);
        }
        reg = ((*factory).effects.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
        ) as *mut d2d_effect_registration;
        reg2 = ((*reg).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
        ) as *mut d2d_effect_registration;
        while &raw mut (*reg).entry != &raw mut (*factory).effects {
            d2d_effect_registration_cleanup(reg);
            reg = reg2;
            reg2 = ((*reg).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
            ) as *mut d2d_effect_registration;
        }
        DeleteCriticalSection(&raw mut (*factory).cs);
        free(factory as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn d2d_factory_ReloadSystemMetrics(iface: *mut ID2D1Factory7) -> HRESULT {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    TRACE!("iface %p.\n", iface);
    return d2d_factory_reload_sysmetrics(factory);
}

unsafe extern "system" fn d2d_factory_GetDesktopDpi(iface: *mut ID2D1Factory7, dpi_x: *mut f32, dpi_y: *mut f32) {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);

    *dpi_x = (*factory).dpi_x;
    *dpi_y = (*factory).dpi_y;
}

unsafe extern "system" fn d2d_factory_CreateRectangleGeometry(
    iface: *mut ID2D1Factory7,
    rect: *const D2D1_RECT_F,
    geometry: *mut *mut ID2D1RectangleGeometry,
) -> HRESULT {
    let mut object: *mut d2d_geometry;
    let mut hr: HRESULT;

    object = calloc(
        1 as size_t,
        core::mem::size_of::<d2d_geometry>() as size_t,
    ) as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_rectangle_geometry_init(object, iface as *mut ID2D1Factory, rect);
    if hr < 0 {
        WARN!("Failed to initialise rectangle geometry, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *geometry = core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1RectangleGeometry;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreateRoundedRectangleGeometry(
    iface: *mut ID2D1Factory7,
    rounded_rect: *const D2D1_ROUNDED_RECT,
    geometry: *mut *mut ID2D1RoundedRectangleGeometry,
) -> HRESULT {
    let mut object: *mut d2d_geometry = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, rounded_rect %s, geometry %p.\n",
        iface,
        debug_d2d_rounded_rect(rounded_rect),
        geometry
    );

    object = calloc(
        1 as usize,
        core::mem::size_of::<d2d_geometry>(),
    ) as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_rounded_rectangle_geometry_init(object, iface as *mut ID2D1Factory, rounded_rect);
    if hr < 0 {
        WARN!(
            "Failed to initialise rounded rectangle geometry, hr %#lx.\n",
            hr
        );
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    TRACE!("Created rounded rectangle geometry %p.\n", object);

    *geometry = core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1RoundedRectangleGeometry;

    return S_OK;
}
unsafe extern "system" fn d2d_factory_CreateEllipseGeometry(
    iface: *mut ID2D1Factory7,
    ellipse: *const D2D1_ELLIPSE,
    geometry: *mut *mut ID2D1EllipseGeometry,
) -> HRESULT {
    let mut object: *mut d2d_geometry = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, ellipse %s, geometry %p.\n",
        iface,
        debug_d2d_ellipse(ellipse),
        geometry
    );

    object = calloc(1, core::mem::size_of::<d2d_geometry>() as usize)
        as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_ellipse_geometry_init(object, iface as *mut ID2D1Factory, ellipse);
    if hr < 0 {
        WARN!(
            "Failed to initialise ellipse geometry, hr %#lx.\n",
            hr
        );
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    TRACE!("Created ellipse geometry %p.\n", object);

    *geometry = core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1EllipseGeometry;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreateGeometryGroup(
    iface: *mut ID2D1Factory7,
    fill_mode: D2D1_FILL_MODE,
    geometries: *mut *mut ID2D1Geometry,
    geometry_count: UINT32,
    group: *mut *mut ID2D1GeometryGroup,
) -> HRESULT {
    let mut object: *mut d2d_geometry;
    let mut hr: HRESULT;

    TRACE!("iface %p, fill_mode %#x, geometries %p, geometry_count %u, group %p.\n", iface, fill_mode, geometries, geometry_count, group);

    object = calloc(1, core::mem::size_of::<d2d_geometry>()) as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_geometry_group_init(object, iface as *mut ID2D1Factory, fill_mode, geometries, geometry_count);
    if hr < 0 {
        WARN!("Failed to initialise geometry group, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    TRACE!("Created geometry group %p.\n", object);

    *group = core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1GeometryGroup;

    return S_OK;
}
unsafe extern "system" fn d2d_factory_CreateTransformedGeometry(
    mut iface: *mut ID2D1Factory7,
    mut src_geometry: *mut ID2D1Geometry,
    mut transform: *const D2D1_MATRIX_3X2_F,
    mut transformed_geometry: *mut *mut ID2D1TransformedGeometry,
) -> HRESULT {
    let mut object: *mut d2d_geometry = core::ptr::null_mut::<d2d_geometry>();

    object = calloc(
        1,
        core::mem::size_of::<d2d_geometry>(),
    ) as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_transformed_geometry_init(
        object,
        iface as *mut ID2D1Factory,
        src_geometry,
        transform as *const D2D_MATRIX_3X2_F,
    );

    *transformed_geometry =
        core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1TransformedGeometry;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreatePathGeometry(iface: *mut ID2D1Factory7, geometry: *mut *mut ID2D1PathGeometry) -> HRESULT {
    let mut object: *mut d2d_geometry = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<d2d_geometry>() as size_t) as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_path_geometry_init(object, iface as *mut ID2D1Factory);

    *geometry = core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1PathGeometry;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreateStrokeStyle(
    iface: *mut ID2D1Factory7,
    desc: *const D2D1_STROKE_STYLE_PROPERTIES,
    dashes: *const f32,
    dash_count: UINT32,
    stroke_style: *mut *mut ID2D1StrokeStyle,
) -> HRESULT {
    let mut object: *mut d2d_stroke_style = core::ptr::null_mut();
    let mut desc1: D2D1_STROKE_STYLE_PROPERTIES1 = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    object = calloc(
        1,
        core::mem::size_of::<d2d_stroke_style>() as size_t,
    ) as *mut d2d_stroke_style;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    desc1.startCap = (*desc).startCap;
    desc1.endCap = (*desc).endCap;
    desc1.dashCap = (*desc).dashCap;
    desc1.lineJoin = (*desc).lineJoin;
    desc1.miterLimit = (*desc).miterLimit;
    desc1.dashStyle = (*desc).dashStyle;
    desc1.dashOffset = (*desc).dashOffset;
    desc1.transformType = D2D1_STROKE_TRANSFORM_TYPE_NORMAL;

    hr = d2d_stroke_style_init(
        object,
        iface as *mut ID2D1Factory,
        core::ptr::addr_of_mut!(desc1),
        dashes,
        dash_count,
    );
    if hr < 0 {
        WARN!("Failed to initialise stroke style, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *stroke_style = core::ptr::addr_of_mut!((*object).ID2D1StrokeStyle1_iface) as *mut ID2D1StrokeStyle;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreateDrawingStateBlock(
    iface: *mut ID2D1Factory7,
    desc: *const D2D1_DRAWING_STATE_DESCRIPTION,
    text_rendering_params: *mut IDWriteRenderingParams,
    state_block: *mut *mut ID2D1DrawingStateBlock,
) -> HRESULT {
    let mut state_desc: D2D1_DRAWING_STATE_DESCRIPTION1 = core::mem::zeroed();
    let mut object: *mut d2d_state_block = core::ptr::null_mut::<d2d_state_block>();
    WINE_TRACE!("iface %p, desc %p, text_rendering_params %p, state_block %p.\n", iface, desc, text_rendering_params, state_block);

    object = calloc(1 as usize, core::mem::size_of::<d2d_state_block>())
        as *mut d2d_state_block;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    if !desc.is_null() {
        memcpy(
            core::ptr::addr_of_mut!(state_desc) as *mut ::core::ffi::c_void,
            desc as *const ::core::ffi::c_void,
            core::mem::size_of::<D2D1_DRAWING_STATE_DESCRIPTION>(),
        );
        state_desc.primitiveBlend = D2D1_PRIMITIVE_BLEND_SOURCE_OVER;
        state_desc.unitMode = D2D1_UNIT_MODE_DIPS;
    }

    d2d_state_block_init(
        object,
        iface as *mut ID2D1Factory,
        if !desc.is_null() {
            core::ptr::addr_of_mut!(state_desc)
        } else {
            core::ptr::null_mut::<D2D1_DRAWING_STATE_DESCRIPTION1>()
        },
        text_rendering_params,
    );

    WINE_TRACE!("Created state block %p.\n", object);

    *state_block = core::ptr::addr_of_mut!((*object).ID2D1DrawingStateBlock1_iface)
        as *mut ID2D1DrawingStateBlock;
    return S_OK;
}

unsafe extern "C" fn d2d_factory_get_device(factory: *mut d2d_factory, device: *mut *mut ID3D10Device1) -> HRESULT {
    let mut hr: HRESULT = S_OK;

    if (*factory).device.is_null() && ({
        hr = D3D10CreateDevice1(
            core::ptr::null_mut(),
            D3D10_DRIVER_TYPE_HARDWARE,
            core::ptr::null_mut(),
            D3D10_CREATE_DEVICE_BGRA_SUPPORT,
            D3D10_FEATURE_LEVEL_10_0,
            D3D10_1_SDK_VERSION,
            core::ptr::addr_of_mut!((*factory).device),
        );
        hr < 0
    }) {
        WARN!("Failed to create device, hr %#lx.\n", hr);
    }

    *device = (*factory).device;
    return hr;
}
unsafe extern "system" fn d2d_factory_CreateWicBitmapRenderTarget(
    iface: *mut ID2D1Factory7,
    target: *mut IWICBitmap,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
    render_target: *mut *mut ID2D1RenderTarget,
) -> HRESULT {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let mut object: *mut d2d_wic_render_target = core::ptr::null_mut();
    let mut device: *mut ID3D10Device1 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    object = calloc(
        1,
        core::mem::size_of::<d2d_wic_render_target>(),
    ) as *mut d2d_wic_render_target;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_factory_get_device(factory, core::ptr::addr_of_mut!(device));
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = d2d_wic_render_target_init(
        object,
        iface as *mut ID2D1Factory1,
        device,
        target,
        desc,
    );
    if hr < 0 {
        WARN!("Failed to initialise render target, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *render_target = (*object).dxgi_target;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreateHwndRenderTarget(
    iface: *mut ID2D1Factory7,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
    hwnd_rt_desc: *const D2D1_HWND_RENDER_TARGET_PROPERTIES,
    render_target: *mut *mut ID2D1HwndRenderTarget,
) -> HRESULT {
    let factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let mut object: *mut d2d_hwnd_render_target;
    let mut device: *mut ID3D10Device1 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d2d_factory_get_device(factory, &raw mut device);
    if hr < 0 {
        return hr;
    }

    object = calloc(
        1 as size_t,
        core::mem::size_of::<d2d_hwnd_render_target>() as size_t,
    ) as *mut d2d_hwnd_render_target;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_hwnd_render_target_init(
        object,
        iface as *mut ID2D1Factory1,
        device,
        desc,
        hwnd_rt_desc,
    );
    if hr < 0 {
        WARN!("Failed to initialise render target, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *render_target = &raw mut (*object).ID2D1HwndRenderTarget_iface;

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreateDxgiSurfaceRenderTarget(
    iface: *mut ID2D1Factory7,
    surface: *mut IDXGISurface,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
    render_target: *mut *mut ID2D1RenderTarget,
) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut device: *mut ID2D1Device = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, surface %p, desc %p, render_target %p.\n",
        iface,
        surface,
        desc,
        render_target
    );

    hr = IDXGISurface_GetDevice(
        surface,
        core::ptr::addr_of!(IID_IDXGIDevice),
        &raw mut dxgi_device as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to get DXGI device, hr %#lx.\n", hr);
        return hr;
    }

    hr = ID2D1Factory1_CreateDevice(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        &raw mut device,
    );
    IDXGIDevice_Release(dxgi_device);
    if hr < 0 {
        WARN!("Failed to create D2D device, hr %#lx.\n", hr);
        return hr;
    }

    hr = d2d_d3d_create_render_target(
        unsafe_impl_from_ID2D1Device(device as *mut ID2D1Device1),
        surface,
        core::ptr::null_mut::<IUnknown>(),
        core::ptr::null::<d2d_device_context_ops>(),
        desc,
        render_target as *mut *mut core::ffi::c_void,
    );
    ID2D1Device_Release(device);
    return hr;
}

unsafe extern "system" fn d2d_factory_CreateDCRenderTarget(
    iface: *mut ID2D1Factory7,
    desc: *const D2D1_RENDER_TARGET_PROPERTIES,
    render_target: *mut *mut ID2D1DCRenderTarget,
) -> HRESULT {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let mut object: *mut d2d_dc_render_target;
    let mut device: *mut ID3D10Device1 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d2d_factory_get_device(factory, core::ptr::addr_of_mut!(device));
    if hr < 0 {
        return hr;
    }

    object = calloc(1, core::mem::size_of::<d2d_dc_render_target>()) as *mut d2d_dc_render_target;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_dc_render_target_init(object, iface as *mut ID2D1Factory1, device, desc);
    if hr < 0 {
        WARN!("Failed to initialise render target, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *render_target = core::ptr::addr_of_mut!((*object).ID2D1DCRenderTarget_iface);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_factory_create_device(factory: *mut ID2D1Factory1, dxgi_device: *mut IDXGIDevice, allow_get_dxgi_device: bool, iid: *const IID, device: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut d2d_device = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, core::mem::size_of::<d2d_device>()) as *mut d2d_device;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_device_init(object, factory, dxgi_device, allow_get_dxgi_device);

    hr = ID2D1Device6_QueryInterface(core::ptr::addr_of_mut!((*object).ID2D1Device6_iface), iid, device);
    ID2D1Device6_Release(core::ptr::addr_of_mut!((*object).ID2D1Device6_iface));

    return hr;
}

unsafe extern "system" fn d2d_factory_CreateDevice(iface: *mut ID2D1Factory7, dxgi_device: *mut IDXGIDevice, device: *mut *mut ID2D1Device) -> HRESULT {
    return d2d_factory_create_device(iface as *mut ID2D1Factory1, dxgi_device, true, core::ptr::addr_of!(IID_ID2D1Device), device as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn d2d_factory_CreateStrokeStyle1(
    iface: *mut ID2D1Factory7,
    desc: *const D2D1_STROKE_STYLE_PROPERTIES1,
    dashes: *const f32,
    dash_count: UINT32,
    stroke_style: *mut *mut ID2D1StrokeStyle1,
) -> HRESULT {
    let mut object: *mut d2d_stroke_style;
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, desc %p, dashes %p, dash_count %u, stroke_style %p.\n",
        iface,
        desc,
        dashes,
        dash_count,
        stroke_style
    );

    object = calloc(
        1 as size_t,
        core::mem::size_of::<d2d_stroke_style>() as size_t,
    ) as *mut d2d_stroke_style;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d2d_stroke_style_init(
        object,
        iface as *mut ID2D1Factory,
        desc,
        dashes,
        dash_count,
    );
    if hr < 0 as HRESULT {
        WARN!("Failed to initialise stroke style, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    TRACE!("Created stroke style %p.\n", object);

    *stroke_style = core::ptr::addr_of_mut!((*object).ID2D1StrokeStyle1_iface);

    return S_OK;
}

unsafe extern "system" fn d2d_factory_CreatePathGeometry1(
    iface: *mut ID2D1Factory7,
    geometry: *mut *mut ID2D1PathGeometry1,
) -> HRESULT {
    let mut object: *mut d2d_geometry = core::ptr::null_mut();

    object = calloc(
        1 as size_t,
        core::mem::size_of::<d2d_geometry>() as size_t,
    ) as *mut d2d_geometry;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_path_geometry_init(object, iface as *mut ID2D1Factory);

    *geometry = core::ptr::addr_of_mut!((*object).ID2D1Geometry_iface) as *mut ID2D1PathGeometry1;

    return S_OK;
}
unsafe extern "system" fn d2d_factory_CreateDrawingStateBlock1(
    mut iface: *mut ID2D1Factory7,
    mut desc: *const D2D1_DRAWING_STATE_DESCRIPTION1,
    mut text_rendering_params: *mut IDWriteRenderingParams,
    mut state_block: *mut *mut ID2D1DrawingStateBlock1,
) -> HRESULT {
    let mut object: *mut d2d_state_block = core::ptr::null_mut::<d2d_state_block>();
    WINE_TRACE!("iface %p, desc %p, text_rendering_params %p, state_block %p.\n", iface, desc, text_rendering_params, state_block);
    object = calloc(
        1,
        core::mem::size_of::<d2d_state_block>(),
    ) as *mut d2d_state_block;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    d2d_state_block_init(
        object,
        iface as *mut ID2D1Factory,
        desc,
        text_rendering_params,
    );
    WINE_TRACE!("Created state block %p.\n", object);
    *state_block = core::ptr::addr_of_mut!((*object).ID2D1DrawingStateBlock1_iface);
    return S_OK;
}
unsafe extern "system" fn d2d_factory_CreateGdiMetafile(
    iface: *mut ID2D1Factory7,
    stream: *mut IStream,
    metafile: *mut *mut ID2D1GdiMetafile,
) -> HRESULT {
    // FIXME("iface %p, stream %p, metafile %p stub!\n", iface, stream, metafile);
    E_NOTIMPL
}

unsafe extern "C" fn parse_effect_get_next_xml_node(
    reader: *mut IXmlReader,
    expected_type: XmlNodeType,
    expected_name: *const WCHAR,
    depth: *mut core::ffi::c_uint,
) -> HRESULT {
    let mut node_name: *const WCHAR = core::ptr::null();
    let mut node_type: XmlNodeType = XmlNodeType_None;
    let mut hr: HRESULT = 0;

    assert!(expected_type as core::ffi::c_uint != XmlNodeType_Whitespace as core::ffi::c_uint);

    loop {
        hr = IXmlReader_Read(reader, core::ptr::addr_of_mut!(node_type));
        if !(hr == S_OK) {
            break;
        }

        if node_type as core::ffi::c_uint == XmlNodeType_Whitespace as core::ffi::c_uint {
            continue;
        }

        if expected_type as core::ffi::c_uint != XmlNodeType_None as core::ffi::c_uint
            && node_type as core::ffi::c_uint != expected_type as core::ffi::c_uint
        {
            return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
        }

        if !expected_name.is_null() {
            hr = IXmlReader_GetLocalName(
                reader,
                core::ptr::addr_of_mut!(node_name),
                core::ptr::null_mut(),
            );
            if hr < 0 {
                return hr;
            }

            if wcscmp(node_name, expected_name) != 0 {
                return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
            }
        }

        if !depth.is_null() {
            IXmlReader_GetDepth(reader, depth);
        }
        return S_OK;
    }

    return hr;
}

unsafe extern "C" fn parse_effect_skip_element(mut reader: *mut IXmlReader, mut element_depth: ::core::ffi::c_uint) -> HRESULT {
    let mut node_type: XmlNodeType = core::mem::zeroed();
    let mut depth: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    if IXmlReader_IsEmptyElement(reader) != 0 {
        return S_OK;
    }

    loop {
        hr = IXmlReader_Read(reader, core::ptr::addr_of_mut!(node_type));
        if !(hr == S_OK) {
            break;
        }
        IXmlReader_GetDepth(reader, core::ptr::addr_of_mut!(depth));
        if node_type as ::core::ffi::c_uint == XmlNodeType_EndElement as ::core::ffi::c_uint
            && depth == element_depth.wrapping_add(1)
        {
            return S_OK;
        }
    }

    return hr;
}

unsafe extern "C" fn parse_effect_get_attribute(reader: *mut IXmlReader, name: *const WCHAR, ret: *mut *mut WCHAR) -> HRESULT {
    let mut value: *const WCHAR = core::ptr::null();

    *ret = core::ptr::null_mut();

    if IXmlReader_MoveToAttributeByName(reader, name, core::ptr::null()) != S_OK {
        return E_INVALIDARG;
    }
    if IXmlReader_GetValue(reader, core::ptr::addr_of_mut!(value), core::ptr::null_mut()) != S_OK {
        return E_INVALIDARG;
    }
    *ret = wcsdup(value as *const WCHAR) as *mut WCHAR;
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "C" fn parse_effect_get_property_type(
    reader: *mut IXmlReader,
    type_0: *mut D2D1_PROPERTY_TYPE,
) -> HRESULT {
    let mut types: [*const WCHAR; 19] = [core::ptr::null(); 19];
    types[D2D1_PROPERTY_TYPE_UNKNOWN as usize] = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    types[D2D1_PROPERTY_TYPE_STRING as usize] = RUSTCONV_WSTR_F1BB1BF3F07D.as_ptr();
    types[D2D1_PROPERTY_TYPE_BOOL as usize] = RUSTCONV_WSTR_24CF904861B5.as_ptr();
    types[D2D1_PROPERTY_TYPE_UINT32 as usize] = RUSTCONV_WSTR_400E44E0C82C.as_ptr();
    types[D2D1_PROPERTY_TYPE_INT32 as usize] = RUSTCONV_WSTR_80A21E5645D5.as_ptr();
    types[D2D1_PROPERTY_TYPE_FLOAT as usize] = RUSTCONV_WSTR_5D42FE36FC7E.as_ptr();
    types[D2D1_PROPERTY_TYPE_VECTOR2 as usize] = RUSTCONV_WSTR_8964B53111B4.as_ptr();
    types[D2D1_PROPERTY_TYPE_VECTOR3 as usize] = RUSTCONV_WSTR_B4361B9E4EB6.as_ptr();
    types[D2D1_PROPERTY_TYPE_VECTOR4 as usize] = RUSTCONV_WSTR_5A3663C0DAA6.as_ptr();
    types[D2D1_PROPERTY_TYPE_BLOB as usize] = RUSTCONV_WSTR_A883C0AFCAE8.as_ptr();
    types[D2D1_PROPERTY_TYPE_IUNKNOWN as usize] = RUSTCONV_WSTR_A023D6E63D3A.as_ptr();
    types[D2D1_PROPERTY_TYPE_ENUM as usize] = RUSTCONV_WSTR_7226F28FF7C9.as_ptr();
    types[D2D1_PROPERTY_TYPE_ARRAY as usize] = RUSTCONV_WSTR_415F6862B75E.as_ptr();
    types[D2D1_PROPERTY_TYPE_CLSID as usize] = RUSTCONV_WSTR_EB944F3541D4.as_ptr();
    types[D2D1_PROPERTY_TYPE_MATRIX_3X2 as usize] = RUSTCONV_WSTR_53BFCAB632F6.as_ptr();
    types[D2D1_PROPERTY_TYPE_MATRIX_4X3 as usize] = RUSTCONV_WSTR_E8E929BA166D.as_ptr();
    types[D2D1_PROPERTY_TYPE_MATRIX_4X4 as usize] = RUSTCONV_WSTR_EB5C3AE46538.as_ptr();
    types[D2D1_PROPERTY_TYPE_MATRIX_5X4 as usize] = RUSTCONV_WSTR_DE0F5798895E.as_ptr();
    types[D2D1_PROPERTY_TYPE_COLOR_CONTEXT as usize] = RUSTCONV_WSTR_43D6A50A9C79.as_ptr();

    let mut i: u32;
    let mut value: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT;

    hr = parse_effect_get_attribute(
        reader,
        RUSTCONV_WSTR_3B8BF4000A7A.as_ptr(),
        core::ptr::addr_of_mut!(value),
    );
    if hr < 0 {
        return hr;
    }

    *type_0 = D2D1_PROPERTY_TYPE_UNKNOWN;

    i = 0;
    while (i as usize) < ARRAY_SIZE!(types) as usize {
        if wcscmp(value, types[i as usize]) == 0 {
            *type_0 = i as D2D1_PROPERTY_TYPE;
            break;
        }
        i = i.wrapping_add(1);
    }

    free(value as *mut core::ffi::c_void);

    return if (*type_0 as u32) == D2D1_PROPERTY_TYPE_UNKNOWN {
        E_INVALIDARG
    } else {
        S_OK
    };
}

unsafe extern "C" fn parse_effect_get_property(
    effect: *const d2d_effect_registration,
    name: *const WCHAR,
) -> *mut d2d_effect_property {
    let mut i: u32;
    i = 0;
    while (i as usize) < (*(*effect).properties).count as usize {
        if wcscmp(name, (*(*(*effect).properties).properties.add(i as usize)).name) == 0 {
            return (*(*effect).properties).properties.add(i as usize) as *mut d2d_effect_property;
        }
        i = i.wrapping_add(1);
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn parse_effect_get_property_index(
    props: *mut d2d_effect_properties,
    name: *const WCHAR,
) -> UINT32 {
    if wcscmp(name, RUSTCONV_WSTR_B242AF06724D.as_ptr()) == 0 { // C: !wcscmp(...)
        return D2D1_PROPERTY_DISPLAYNAME;
    }
    if wcscmp(name, RUSTCONV_WSTR_2BA9CED99457.as_ptr()) == 0 { // C: !wcscmp(...)
        return D2D1_PROPERTY_AUTHOR;
    }
    if wcscmp(name, RUSTCONV_WSTR_F7F7FC361077.as_ptr()) == 0 { // C: !wcscmp(...)
        return D2D1_PROPERTY_CATEGORY;
    }
    if wcscmp(name, RUSTCONV_WSTR_6AC123285056.as_ptr()) == 0 { // C: !wcscmp(...)
        return D2D1_PROPERTY_DESCRIPTION;
    }
    return (*props).custom_count as UINT32;
}

unsafe extern "C" fn parse_effect_property(reader: *mut IXmlReader, effect: *mut d2d_effect_registration) -> HRESULT {
    let mut name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut value: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut type_0: D2D1_PROPERTY_TYPE = core::mem::zeroed::<D2D1_PROPERTY_TYPE>();
    let mut depth: core::ffi::c_uint = 0;
    let mut index: UINT32 = 0;
    let mut hr: HRESULT = 0;

    hr = parse_effect_get_attribute(reader, RUSTCONV_WSTR_9773654AA6CF.as_ptr(), core::ptr::addr_of_mut!(name));
    if hr < 0 {
        return hr;
    }

    hr = parse_effect_get_property_type(reader, core::ptr::addr_of_mut!(type_0));
    if hr < 0 {
        free(name as *mut core::ffi::c_void);
        return hr;
    }

    /* Check for duplicates. */
    if !parse_effect_get_property(effect, name).is_null() {
        hr = E_INVALIDARG;
    }

    parse_effect_get_attribute(reader, RUSTCONV_WSTR_ABAFDB67F6F7.as_ptr(), core::ptr::addr_of_mut!(value));

    if hr >= 0 {
        /* FIXME: sub properties are ignored */
        IXmlReader_MoveToElement(reader);
        IXmlReader_GetDepth(reader, core::ptr::addr_of_mut!(depth));
        hr = parse_effect_skip_element(reader, depth);
    }

    if hr >= 0 {
        index = parse_effect_get_property_index((*effect).properties, name);
        hr = d2d_effect_properties_add((*effect).properties, name, index, type_0, value);
    }

    free(value as *mut core::ffi::c_void);
    free(name as *mut core::ffi::c_void);

    return hr;
}

unsafe extern "C" fn parse_effect_inputs(reader: *mut IXmlReader, effect: *mut d2d_effect_registration) -> HRESULT {
    let mut inputs: *mut d2d_effect_property = core::ptr::null_mut();
    let mut min_inputs: *mut d2d_effect_property = core::ptr::null_mut();
    let mut max_inputs: *mut d2d_effect_property = core::ptr::null_mut();
    let mut subproperties: *mut d2d_effect_properties = core::ptr::null_mut();
    let mut min_inputs_value: UINT32 = 0;
    let mut max_inputs_value: UINT32 = 0;
    let mut depth: core::ffi::c_uint = 0;
    let mut input_count: core::ffi::c_uint = 0;
    let mut node_type: XmlNodeType = XmlNodeType_None;
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut value: *mut WCHAR = core::ptr::null_mut();
    let mut buffW: [WCHAR; 16] = [0; 16];
    let mut hr: HRESULT = 0;

    hr = d2d_effect_properties_add(
        (*effect).properties,
        RUSTCONV_WSTR_37A90784C970.as_ptr(),
        D2D1_PROPERTY_INPUTS,
        D2D1_PROPERTY_TYPE_ARRAY,
        core::ptr::null::<WCHAR>(),
    );
    if hr < 0 {
        return hr;
    }

    inputs = d2d_effect_properties_get_property_by_name((*effect).properties, RUSTCONV_WSTR_37A90784C970.as_ptr());
    if inputs.is_null() {
        return E_FAIL;
    }
    (*inputs).subproperties = calloc(
        1,
        core::mem::size_of::<d2d_effect_properties>(),
    ) as *mut d2d_effect_properties;
    if (*inputs).subproperties.is_null() {
        return E_OUTOFMEMORY;
    }
    d2d_effect_init_properties(core::ptr::null_mut(), (*inputs).subproperties);
    subproperties = (*inputs).subproperties;

    d2d_effect_subproperties_add(
        subproperties,
        RUSTCONV_WSTR_891FFBB8BE4A.as_ptr(),
        D2D1_SUBPROPERTY_ISREADONLY,
        D2D1_PROPERTY_TYPE_BOOL,
        RUSTCONV_WSTR_CD28B1A69262.as_ptr(),
    );
    d2d_effect_subproperties_add(
        subproperties,
        RUSTCONV_WSTR_B242AF06724D.as_ptr(),
        D2D1_SUBPROPERTY_DISPLAYNAME,
        D2D1_PROPERTY_TYPE_STRING,
        RUSTCONV_WSTR_37A90784C970.as_ptr(),
    );

    if parse_effect_get_attribute(reader, RUSTCONV_WSTR_FACDF013779D.as_ptr(), &raw mut value) >= 0 {
        hr = d2d_effect_properties_add(
            (*effect).properties,
            RUSTCONV_WSTR_E400A611C7BA.as_ptr(),
            D2D1_PROPERTY_MIN_INPUTS,
            D2D1_PROPERTY_TYPE_UINT32,
            value,
        );
        free(value as *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }
    }
    if parse_effect_get_attribute(reader, RUSTCONV_WSTR_0270F6511F27.as_ptr(), &raw mut value) >= 0 {
        hr = d2d_effect_properties_add(
            (*effect).properties,
            RUSTCONV_WSTR_D1D22F5E5730.as_ptr(),
            D2D1_PROPERTY_MAX_INPUTS,
            D2D1_PROPERTY_TYPE_UINT32,
            value,
        );
        free(value as *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }
    }

    min_inputs = d2d_effect_properties_get_property_by_name((*effect).properties, RUSTCONV_WSTR_E400A611C7BA.as_ptr());
    max_inputs = d2d_effect_properties_get_property_by_name((*effect).properties, RUSTCONV_WSTR_D1D22F5E5730.as_ptr());

    if IXmlReader_IsEmptyElement(reader) == 0 {
        while parse_effect_get_next_xml_node(
            reader,
            XmlNodeType_None,
            RUSTCONV_WSTR_672398BDC9EA.as_ptr(),
            &raw mut depth,
        ) == S_OK
        {
            hr = IXmlReader_GetNodeType(reader, &raw mut node_type);
            if hr < 0 {
                return hr;
            }
            if node_type as core::ffi::c_uint
                == XmlNodeType_EndElement as core::ffi::c_int as core::ffi::c_uint
            {
                continue;
            }
            if node_type as core::ffi::c_uint
                != XmlNodeType_Element as core::ffi::c_int as core::ffi::c_uint
            {
                return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
            }

            hr = parse_effect_get_attribute(reader, RUSTCONV_WSTR_9773654AA6CF.as_ptr(), &raw mut name);
            if hr < 0 {
                return hr;
            }

            swprintf(
                &raw mut buffW as *mut WCHAR,
                (ARRAY_SIZE!(buffW)) as _,
                RUSTCONV_WSTR_F3C6A8F2AC47.as_ptr(),
                input_count,
            );
            d2d_effect_subproperties_add(
                subproperties,
                &raw mut buffW as *mut WCHAR,
                input_count as UINT32,
                D2D1_PROPERTY_TYPE_STRING,
                name,
            );
            input_count = input_count.wrapping_add(1);

            free(name as *mut core::ffi::c_void);
        }
        *((*(*effect).properties)
            .data
            .ptr
            .offset((*inputs).data.offset as isize) as *mut UINT32) = input_count as UINT32;

        hr = IXmlReader_GetNodeType(reader, &raw mut node_type);
        if hr < 0 {
            return hr;
        }
        if node_type as core::ffi::c_uint
            != XmlNodeType_EndElement as core::ffi::c_int as core::ffi::c_uint
        {
            return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
        }
    }

    if !min_inputs.is_null() {
        d2d_effect_property_get_uint32_value(
            (*effect).properties,
            min_inputs,
            &raw mut min_inputs_value,
        );
    }
    if !max_inputs.is_null() {
        d2d_effect_property_get_uint32_value(
            (*effect).properties,
            max_inputs,
            &raw mut max_inputs_value,
        );
    }

    /* Validate the range */
    if !min_inputs.is_null() && !max_inputs.is_null() {
        if min_inputs_value > max_inputs_value {
            WARN!("Invalid input count range %u - %u.\n", min_inputs_value, max_inputs_value);
            return E_INVALIDARG;
        }
    }

    /* Validate actual input count with specified range. */
    if !min_inputs.is_null() && min_inputs_value > input_count {
        WARN!("Too few inputs were declared, expected at least %u.\n", min_inputs_value);
        return E_INVALIDARG;
    }

    if !max_inputs.is_null() && max_inputs_value < input_count {
        WARN!("Too many inputs were declared, expected at most %u.\n", max_inputs_value);
        return E_INVALIDARG;
    }

    /* Apply default value to a missing property. If both properties are missing, add them. */
    if min_inputs != max_inputs {
        swprintf(
            &raw mut buffW as *mut WCHAR,
            (ARRAY_SIZE!(buffW)) as _,
            RUSTCONV_WSTR_F3C6A8F2AC47.as_ptr(),
            if !min_inputs.is_null() {
                min_inputs_value
            } else {
                max_inputs_value
            },
        );
        if !min_inputs.is_null() {
            hr = d2d_effect_properties_add(
                (*effect).properties,
                RUSTCONV_WSTR_D1D22F5E5730.as_ptr(),
                D2D1_PROPERTY_MAX_INPUTS,
                D2D1_PROPERTY_TYPE_UINT32,
                &raw mut buffW as *mut WCHAR,
            );
        } else {
            hr = d2d_effect_properties_add(
                (*effect).properties,
                RUSTCONV_WSTR_E400A611C7BA.as_ptr(),
                D2D1_PROPERTY_MIN_INPUTS,
                D2D1_PROPERTY_TYPE_UINT32,
                &raw mut buffW as *mut WCHAR,
            );
        }
    } else if min_inputs.is_null() {
        swprintf(
            &raw mut buffW as *mut WCHAR,
            (ARRAY_SIZE!(buffW)) as _,
            RUSTCONV_WSTR_F3C6A8F2AC47.as_ptr(),
            input_count,
        );
        hr = d2d_effect_properties_add(
            (*effect).properties,
            RUSTCONV_WSTR_E400A611C7BA.as_ptr(),
            D2D1_PROPERTY_MIN_INPUTS,
            D2D1_PROPERTY_TYPE_UINT32,
            &raw mut buffW as *mut WCHAR,
        );
        if hr >= 0 {
            hr = d2d_effect_properties_add(
                (*effect).properties,
                RUSTCONV_WSTR_D1D22F5E5730.as_ptr(),
                D2D1_PROPERTY_MAX_INPUTS,
                D2D1_PROPERTY_TYPE_UINT32,
                &raw mut buffW as *mut WCHAR,
            );
        }
    }

    return hr;
}

unsafe extern "C" fn parse_effect_xml(reader: *mut IXmlReader, effect: *mut d2d_effect_registration) -> HRESULT {
    let mut node_name: *const WCHAR = core::ptr::null();
    let mut node_type: XmlNodeType = XmlNodeType_None;
    let mut depth: core::ffi::c_uint = 0;
    let mut hr: HRESULT;

    /* Xml declaration node is mandatory. */
    hr = parse_effect_get_next_xml_node(reader, XmlNodeType_XmlDeclaration, RUSTCONV_WSTR_415A7A584334.as_ptr(), core::ptr::null_mut());
    if hr != S_OK {
        return hr;
    }

    /* Top level "Effect" element. */
    hr = parse_effect_get_next_xml_node(reader, XmlNodeType_Element, RUSTCONV_WSTR_9DCD07A980FB.as_ptr(), core::ptr::null_mut());
    if hr != S_OK {
        return hr;
    }

    /* Loop inside effect node */
    loop {
        hr = parse_effect_get_next_xml_node(reader, XmlNodeType_None, core::ptr::null(), core::ptr::addr_of_mut!(depth));
        if !(hr == S_OK) {
            break;
        }

        hr = IXmlReader_GetNodeType(reader, core::ptr::addr_of_mut!(node_type));
        if hr < 0 {
            return hr;
        }
        if node_type != XmlNodeType_Element && node_type != XmlNodeType_EndElement {
            continue;
        }

        hr = IXmlReader_GetLocalName(reader, core::ptr::addr_of_mut!(node_name), core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }

        if node_type == XmlNodeType_EndElement {
            break;
        }

        if wcscmp(node_name, RUSTCONV_WSTR_E8ECEDB861EA.as_ptr()) == 0 {
            hr = parse_effect_property(reader, effect);
        } else if wcscmp(node_name, RUSTCONV_WSTR_37A90784C970.as_ptr()) == 0 {
            hr = parse_effect_inputs(reader, effect);
        } else {
            WARN!("Unexpected element %s.\n", debugstr_w(node_name));
            hr = parse_effect_skip_element(reader, depth);
        }

        if hr < 0 {
            return hr;
        }
    }

    return hr;
}

unsafe extern "C" fn d2d_factory_register_effect_from_stream(
    factory: *mut d2d_factory,
    effect_id: *const CLSID,
    property_xml: *mut IStream,
    bindings: *const D2D1_PROPERTY_BINDING,
    binding_count: UINT32,
    effect_factory: PD2D1_EFFECT_FACTORY,
    builtin: BOOL,
) -> HRESULT {
    let mut effect: *mut d2d_effect_registration = core::ptr::null_mut();
    let mut reader: *mut IXmlReader = core::ptr::null_mut();
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;

    effect = ((*factory).effects.prev as *mut u8)
        .offset(-(core::mem::offset_of!(d2d_effect_registration, entry) as isize))
        as *mut d2d_effect_registration;
    while core::ptr::addr_of_mut!((*effect).entry) != core::ptr::addr_of_mut!((*factory).effects) {
        if IsEqualGUID!(effect_id, core::ptr::addr_of!((*effect).id)) != false {
            if (*effect).builtin != 0 {
                return E_INVALIDARG;
            }
            (*effect).registration_count = (*effect).registration_count.wrapping_add(1);
            return S_OK;
        }
        effect = ((*effect).entry.prev as *mut u8)
            .offset(-(core::mem::offset_of!(d2d_effect_registration, entry) as isize))
            as *mut d2d_effect_registration;
    }

    hr = CreateXmlReader(
        core::ptr::addr_of!(IID_IXmlReader),
        core::ptr::addr_of_mut!(reader) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    hr = IXmlReader_SetInput(reader, property_xml as *mut IUnknown);
    if hr < 0 {
        IXmlReader_Release(reader);
        return hr;
    }

    effect = calloc(
        1,
        core::mem::size_of::<d2d_effect_registration>() as size_t,
    ) as *mut d2d_effect_registration;
    if effect.is_null() {
        IXmlReader_Release(reader);
        return E_OUTOFMEMORY;
    }
    (*effect).properties = calloc(
        1,
        core::mem::size_of::<d2d_effect_properties>() as size_t,
    ) as *mut d2d_effect_properties;
    if (*effect).properties.is_null() {
        IXmlReader_Release(reader);
        free(effect as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    d2d_effect_init_properties(core::ptr::null_mut(), (*effect).properties);
    (*effect).builtin = builtin;

    hr = parse_effect_xml(reader, effect);
    IXmlReader_Release(reader);
    if hr < 0 {
        WARN!("Failed to parse effect xml, hr %#lx.\n", hr);
        d2d_effect_registration_cleanup(effect);
        return hr;
    }

    /* Check required properties. */
    if parse_effect_get_property(effect, RUSTCONV_WSTR_B242AF06724D.as_ptr()).is_null()
        || parse_effect_get_property(effect, RUSTCONV_WSTR_2BA9CED99457.as_ptr()).is_null()
        || parse_effect_get_property(effect, RUSTCONV_WSTR_F7F7FC361077.as_ptr()).is_null()
        || parse_effect_get_property(effect, RUSTCONV_WSTR_6AC123285056.as_ptr()).is_null()
        || parse_effect_get_property(effect, RUSTCONV_WSTR_37A90784C970.as_ptr()).is_null()
    {
        WARN!("Missing required properties.\n");
        d2d_effect_registration_cleanup(effect);
        return E_INVALIDARG;
    }

    /* Bind getter and setter. */
    i = 0;
    while i < binding_count {
        let mut property: *mut d2d_effect_property = core::ptr::null_mut();

        property = parse_effect_get_property(effect, (*bindings.offset(i as isize)).propertyName);
        if property.is_null() {
            WARN!("Failed to bind to missing property.\n");
            d2d_effect_registration_cleanup(effect);
            return D2DERR_INVALID_PROPERTY;
        }

        (*property).get_function = (*bindings.offset(i as isize)).getFunction;
        (*property).set_function = (*bindings.offset(i as isize)).setFunction;
        i = i.wrapping_add(1);
    }

    (*effect).registration_count = 1;
    (*effect).id = *effect_id;
    (*effect).factory = effect_factory;

    d2d_factory_register_effect(factory, effect);

    return S_OK;
}
unsafe extern "system" fn d2d_factory_RegisterEffectFromStream(
    mut iface: *mut ID2D1Factory7,
    effect_id: *const CLSID,
    mut property_xml: *mut IStream,
    mut bindings: *const D2D1_PROPERTY_BINDING,
    mut binding_count: UINT32,
    mut effect_factory: PD2D1_EFFECT_FACTORY,
) -> HRESULT {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    WINE_TRACE!("iface %p, effect_id %s, property_xml %p, bindings %p, binding_count %u, effect_factory %p.\n", iface, debugstr_guid(effect_id as *const _GUID), property_xml, bindings, binding_count, effect_factory);
    d2d_factory_init_builtin_effects(factory);
    return d2d_factory_register_effect_from_stream(
        factory,
        effect_id,
        property_xml,
        bindings,
        binding_count,
        effect_factory,
        (FALSE) as BOOL,
    );
}

unsafe extern "C" fn d2d_factory_register_effect_from_string(
    factory: *mut d2d_factory,
    effect_id: *const CLSID,
    property_xml: *const WCHAR,
    bindings: *const D2D1_PROPERTY_BINDING,
    binding_count: UINT32,
    effect_factory: PD2D1_EFFECT_FACTORY,
    builtin: BOOL,
) -> HRESULT {
    static mut zero: LARGE_INTEGER = unsafe { core::mem::zeroed() };
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    let mut size: ULONG = 0;
    let mut hr: HRESULT = 0;

    hr = CreateStreamOnHGlobal(
        core::ptr::null_mut::<core::ffi::c_void>(),
        TRUE as BOOL,
        &raw mut stream,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    size = (core::mem::size_of::<WCHAR>() as usize)
        .wrapping_mul(
            (wcslen(property_xml as *const wchar_t) as usize)
                .wrapping_add(1 as usize),
        ) as ULONG;
    hr = IStream_Write(
        stream,
        property_xml as *const core::ffi::c_void,
        size,
        core::ptr::null_mut::<ULONG>(),
    );
    if hr >= 0 as HRESULT {
        hr = IStream_Seek(
            stream,
            zero,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
    }

    if hr >= 0 as HRESULT {
        hr = d2d_factory_register_effect_from_stream(
            factory,
            effect_id,
            stream,
            bindings,
            binding_count,
            effect_factory,
            builtin,
        );
    }

    IStream_Release(stream);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_factory_register_builtin_effect(
    factory: *mut d2d_factory,
    effect_id: *const CLSID,
    property_xml: *const WCHAR,
    bindings: *const D2D1_PROPERTY_BINDING,
    binding_count: UINT32,
    effect_factory: PD2D1_EFFECT_FACTORY,
) -> HRESULT {
    return d2d_factory_register_effect_from_string(
        factory,
        effect_id,
        property_xml,
        bindings,
        binding_count,
        effect_factory,
        (TRUE) as BOOL,
    );
}

unsafe extern "system" fn d2d_factory_RegisterEffectFromString(
    iface: *mut ID2D1Factory7,
    effect_id: REFCLSID,
    property_xml: *const WCHAR,
    bindings: *const D2D1_PROPERTY_BINDING,
    binding_count: UINT32,
    effect_factory: PD2D1_EFFECT_FACTORY,
) -> HRESULT {
    let factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);

    d2d_factory_init_builtin_effects(factory);

    return d2d_factory_register_effect_from_string(
        factory,
        effect_id,
        property_xml,
        bindings,
        binding_count,
        effect_factory,
        (FALSE) as BOOL,
    );
}

unsafe extern "system" fn d2d_factory_UnregisterEffect(
    iface: *mut ID2D1Factory7,
    effect_id: *const CLSID,
) -> HRESULT {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let mut effect: *mut d2d_effect_registration = core::ptr::null_mut();

    d2d_factory_init_builtin_effects(factory);

    effect = ((*factory).effects.prev as *mut u8).offset(
        -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
    ) as *mut d2d_effect_registration;
    while &raw mut (*effect).entry != &raw mut (*factory).effects {
        if IsEqualGUID!(effect_id as *const GUID, &raw mut (*effect).id as *const GUID) {
            if (*effect).builtin != 0 {
                break;
            }
            (*effect).registration_count = (*effect).registration_count.wrapping_sub(1);
            if (*effect).registration_count == 0 {
                list_remove(&raw mut (*effect).entry);
                d2d_effect_registration_cleanup(effect);
            }
            return S_OK;
        } else {
            effect = ((*effect).entry.prev as *mut u8).offset(
                -(core::mem::offset_of!(d2d_effect_registration, entry) as isize),
            ) as *mut d2d_effect_registration;
        }
    }

    return D2DERR_EFFECT_IS_NOT_REGISTERED;
}

unsafe extern "system" fn d2d_factory_GetRegisteredEffects(
    iface: *mut ID2D1Factory7,
    mut effects: *mut CLSID,
    mut effect_count: UINT32,
    mut returned: *mut UINT32,
    mut registered: *mut UINT32,
) -> HRESULT {
    let factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let mut effect: *mut d2d_effect_registration = core::ptr::null_mut::<d2d_effect_registration>();
    let mut ret: UINT32 = 0;
    let mut reg: UINT32 = 0;

    WINE_TRACE!("iface %p, effects %p, effect_count %u, returned %p, registered %p.\n", iface, effects, effect_count, returned, registered);

    if returned.is_null() {
        returned = core::ptr::addr_of_mut!(ret);
    }
    if registered.is_null() {
        registered = core::ptr::addr_of_mut!(reg);
    }

    *registered = 0;
    *returned = 0;

    d2d_factory_init_builtin_effects(factory);

    // LIST_FOR_EACH_ENTRY(effect, &factory->effects, struct d2d_effect_registration, entry)
    effect = ((*factory).effects.next as *mut i8)
        .offset(-(core::mem::offset_of!(d2d_effect_registration, entry) as isize))
        as *mut d2d_effect_registration;
    while core::ptr::addr_of_mut!((*effect).entry) != core::ptr::addr_of_mut!((*factory).effects) {
        {
            if !effects.is_null() && effect_count != 0 {
                *effects = (*effect).id;
                effects = effects.offset(1);
                effect_count = effect_count.wrapping_sub(1);
                *returned = (*returned).wrapping_add(1);
            }

            *registered = (*registered).wrapping_add(1);
        }
        effect = ((*effect).entry.next as *mut i8)
            .offset(-(core::mem::offset_of!(d2d_effect_registration, entry) as isize))
            as *mut d2d_effect_registration;
    }

    if effects.is_null() {
        return S_OK;
    }
    if *returned == *registered {
        S_OK
    } else {
        D2DERR_INSUFFICIENT_BUFFER
    }
}

unsafe extern "system" fn d2d_factory_GetEffectProperties(
    iface: *mut ID2D1Factory7,
    effect_id: *const CLSID,
    props: *mut *mut ID2D1Properties,
) -> HRESULT {
    let factory: *mut d2d_factory = impl_from_ID2D1Factory7(iface);
    let reg: *const d2d_effect_registration;

    d2d_factory_init_builtin_effects(factory);

    reg = d2d_factory_get_registered_effect(iface as *mut ID2D1Factory, effect_id as *const GUID);
    if reg.is_null() {
        WARN!("Effect id %s not found.\n", wine_dbgstr_guid(effect_id as *const GUID));
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }

    *props = &raw mut (*(*reg).properties).ID2D1Properties_iface;
    ID2D1Properties_AddRef(*props);

    return S_OK;
}
unsafe extern "system" fn d2d_factory_ID2D1Factory2_CreateDevice(
    iface: *mut ID2D1Factory7,
    dxgi_device: *mut IDXGIDevice,
    device: *mut *mut ID2D1Device1,
) -> HRESULT {
    return d2d_factory_create_device(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        true,
        core::ptr::addr_of!(IID_ID2D1Device1),
        device as *mut *mut core::ffi::c_void,
    );
}
unsafe extern "system" fn d2d_factory_ID2D1Factory3_CreateDevice(
    iface: *mut ID2D1Factory7,
    dxgi_device: *mut IDXGIDevice,
    device: *mut *mut ID2D1Device2,
) -> HRESULT {
    WINE_TRACE!("iface %p, dxgi_device %p, device %p.\n", iface, dxgi_device, device);
    return d2d_factory_create_device(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        true,
        core::ptr::addr_of!(IID_ID2D1Device2),
        device as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn d2d_factory_ID2D1Factory4_CreateDevice(
    iface: *mut ID2D1Factory7,
    dxgi_device: *mut IDXGIDevice,
    device: *mut *mut ID2D1Device3,
) -> HRESULT {
    WINE_TRACE!("iface %p, dxgi_device %p, device %p.\n", iface, dxgi_device, device);
    return d2d_factory_create_device(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        true,
        core::ptr::addr_of!(IID_ID2D1Device3),
        device as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn d2d_factory_ID2D1Factory5_CreateDevice(iface: *mut ID2D1Factory7, dxgi_device: *mut IDXGIDevice, device: *mut *mut ID2D1Device4) -> HRESULT {
    WINE_TRACE!("iface %p, dxgi_device %p, device %p.\n", iface, dxgi_device, device);
    return d2d_factory_create_device(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        true,
        core::ptr::addr_of!(IID_ID2D1Device4),
        device as *mut *mut ::core::ffi::c_void,
    );
}
unsafe extern "system" fn d2d_factory_ID2D1Factory6_CreateDevice(
    mut iface: *mut ID2D1Factory7,
    mut dxgi_device: *mut IDXGIDevice,
    mut device: *mut *mut ID2D1Device5,
) -> HRESULT {
    WINE_TRACE!("iface %p, dxgi_device %p, device %p.\n", iface, dxgi_device, device);
    return d2d_factory_create_device(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        true,
        core::ptr::addr_of!(IID_ID2D1Device5),
        device as *mut *mut core::ffi::c_void,
    );
}
unsafe extern "system" fn d2d_factory_ID2D1Factory7_CreateDevice(
    mut iface: *mut ID2D1Factory7,
    mut dxgi_device: *mut IDXGIDevice,
    mut device: *mut *mut ID2D1Device6,
) -> HRESULT {
    WINE_TRACE!("iface %p, dxgi_device %p, device %p.\n", iface, dxgi_device, device);
    return d2d_factory_create_device(
        iface as *mut ID2D1Factory1,
        dxgi_device,
        true,
        core::ptr::addr_of!(IID_ID2D1Device6),
        device as *mut *mut core::ffi::c_void,
    );
}
unsafe extern "system" fn d2d_factory_mt_QueryInterface(
    iface: *mut ID2D1Multithread,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let factory: *mut d2d_factory = impl_from_ID2D1Multithread(iface);
    return d2d_factory_QueryInterface(core::ptr::addr_of_mut!((*factory).ID2D1Factory7_iface), iid, out);
}
unsafe extern "system" fn d2d_factory_mt_AddRef(iface: *mut ID2D1Multithread) -> ULONG {
    let factory: *mut d2d_factory = impl_from_ID2D1Multithread(iface);
    return d2d_factory_AddRef(core::ptr::addr_of_mut!((*factory).ID2D1Factory7_iface));
}
unsafe extern "system" fn d2d_factory_mt_Release(mut iface: *mut ID2D1Multithread) -> ULONG {
    let mut factory: *mut d2d_factory = impl_from_ID2D1Multithread(iface);
    return d2d_factory_Release(core::ptr::addr_of_mut!((*factory).ID2D1Factory7_iface));
}
unsafe extern "system" fn d2d_factory_mt_GetMultithreadProtected(
    iface: *mut ID2D1Multithread,
) -> BOOL {
    (TRUE as i32)
}
unsafe extern "system" fn d2d_factory_mt_Enter(iface: *mut ID2D1Multithread) {
    let factory: *mut d2d_factory = impl_from_ID2D1Multithread(iface);
    WINE_TRACE!("%p.\n", iface);
    EnterCriticalSection(core::ptr::addr_of_mut!((*factory).cs));
}

unsafe extern "system" fn d2d_factory_mt_Leave(iface: *mut ID2D1Multithread) {
    let factory: *mut d2d_factory = impl_from_ID2D1Multithread(iface);

    WINE_TRACE!("%p.\n", iface);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*factory).cs));
}
unsafe extern "system" fn d2d_factory_st_GetMultithreadProtected(
    iface: *mut ID2D1Multithread,
) -> BOOL {
    (FALSE as i32)
}
unsafe extern "system" fn d2d_factory_st_Enter(iface: *mut ID2D1Multithread) {}
unsafe extern "system" fn d2d_factory_st_Leave(iface: *mut ID2D1Multithread) {}

unsafe extern "C" fn d2d_factory_init(
    factory: *mut d2d_factory,
    factory_type: D2D1_FACTORY_TYPE,
    factory_options: *const D2D1_FACTORY_OPTIONS,
) {
    if !factory_options.is_null() && (*factory_options).debugLevel != D2D1_DEBUG_LEVEL_NONE {
        WARN!("Ignoring debug level %#x.\n", (*factory_options).debugLevel);
    }

    (*factory).ID2D1Factory7_iface.lpVtbl =
        core::ptr::addr_of!(d2d_factory_vtbl) as *const ID2D1Factory7Vtbl;
    (*factory).ID2D1Multithread_iface.lpVtbl = (if factory_type == D2D1_FACTORY_TYPE_SINGLE_THREADED {
        core::ptr::addr_of!(d2d_factory_multithread_noop_vtbl)
    } else {
        core::ptr::addr_of!(d2d_factory_multithread_vtbl)
    }) as *const ID2D1MultithreadVtbl;
    (*factory).factory_type = factory_type;
    (*factory).refcount = 1;
    d2d_factory_reload_sysmetrics(factory);
    list_init(core::ptr::addr_of_mut!((*factory).effects));
    InitializeCriticalSection(core::ptr::addr_of_mut!((*factory).cs));
    InitOnceInitialize(core::ptr::addr_of_mut!((*factory).init_builtins));
}

#[no_mangle]
pub unsafe extern "system" fn D2D1CreateFactory(
    factory_type: D2D1_FACTORY_TYPE,
    iid: REFIID,
    factory_options: *const D2D1_FACTORY_OPTIONS,
    factory: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut object: *mut d2d_factory;
    let mut hr: HRESULT;

    if factory_type != D2D1_FACTORY_TYPE_SINGLE_THREADED &&
            factory_type != D2D1_FACTORY_TYPE_MULTI_THREADED
    {
        return E_INVALIDARG;
    }

    object = calloc(1 as usize, core::mem::size_of::<d2d_factory>() as usize) as *mut d2d_factory;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    d2d_factory_init(object, factory_type, factory_options);

    hr = ID2D1Factory7_QueryInterface(&raw mut (*object).ID2D1Factory7_iface, iid, factory);
    ID2D1Factory7_Release(&raw mut (*object).ID2D1Factory7_iface);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D2D1MakeRotateMatrix(angle: f32, center: D2D1_POINT_2F, matrix: *mut D2D1_MATRIX_3X2_F) {
    let mut theta: f32;
    let mut sin_theta: f32;
    let mut cos_theta: f32;

    theta = (angle as f64 * (M_PI / 180.0f32 as f64)) as f32;
    sin_theta = sinf(theta);
    cos_theta = cosf(theta);

    /* translate(center) * rotate(theta) * translate(-center) */
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._11 = cos_theta;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._12 = sin_theta;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._21 = -sin_theta;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._22 = cos_theta;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._31 = center.x - center.x * cos_theta + center.y * sin_theta;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._32 = center.y - center.x * sin_theta - center.y * cos_theta;
}

#[no_mangle]
pub unsafe extern "system" fn D2D1MakeSkewMatrix(
    angle_x: f32,
    angle_y: f32,
    center: D2D1_POINT_2F,
    matrix: *mut D2D1_MATRIX_3X2_F,
) {
    let mut tan_x: f32;
    let mut tan_y: f32;

    tan_x = tan(angle_x as f64 * (M_PI / 180.0f32 as f64)) as f32;
    tan_y = tan(angle_y as f64 * (M_PI / 180.0f32 as f64)) as f32;

    /* translate(-center) * skew() * translate(center) */
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._11 = 1.0f32;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._12 = tan_y;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._21 = tan_x;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._22 = 1.0f32;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._31 = -tan_x * center.y;
    (*matrix).__bindgen_anon_1.__bindgen_anon_2._32 = -tan_y * center.x;
}

#[no_mangle]
pub unsafe extern "system" fn D2D1IsMatrixInvertible(matrix: *const D2D1_MATRIX_3X2_F) -> BOOL {
    return ((*matrix).__bindgen_anon_1.__bindgen_anon_2._11 * (*matrix).__bindgen_anon_1.__bindgen_anon_2._22 - (*matrix).__bindgen_anon_1.__bindgen_anon_2._21 * (*matrix).__bindgen_anon_1.__bindgen_anon_2._12 != 0.0f32) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn D2D1InvertMatrix(matrix: *mut D2D1_MATRIX_3X2_F) -> BOOL {
    let mut m: D2D1_MATRIX_3X2_F = *matrix;

    return d2d_matrix_invert(matrix, core::ptr::addr_of_mut!(m));
}

#[no_mangle]
pub unsafe extern "system" fn D2D1CreateDevice(
    mut dxgi_device: *mut IDXGIDevice,
    mut properties: *const D2D1_CREATION_PROPERTIES,
    mut device: *mut *mut ID2D1Device,
) -> HRESULT {
    let mut default_properties: D2D1_CREATION_PROPERTIES = D2D1_CREATION_PROPERTIES {
        threadingMode: D2D1_THREADING_MODE_SINGLE_THREADED,
        debugLevel: D2D1_DEBUG_LEVEL_NONE,
        options: D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    };
    let mut factory_options: D2D1_FACTORY_OPTIONS = D2D1_FACTORY_OPTIONS {
        debugLevel: D2D1_DEBUG_LEVEL_NONE,
    };
    let mut factory_type: D2D1_FACTORY_TYPE = D2D1_FACTORY_TYPE_SINGLE_THREADED;
    let mut d3d_device: *mut ID3D11Device = ::core::ptr::null_mut::<ID3D11Device>();
    let mut factory: *mut ID2D1Factory1 = ::core::ptr::null_mut::<ID2D1Factory1>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("dxgi_device %p, properties %p, device %p.\n", dxgi_device, properties, device);
    if properties.is_null() {
        if IDXGIDevice_QueryInterface(
            dxgi_device,
            &raw const IID_ID3D11Device,
            &raw mut d3d_device as *mut *mut ::core::ffi::c_void,
        ) >= 0 as HRESULT
        {
            if ID3D11Device_GetCreationFlags(d3d_device)
                & D3D11_CREATE_DEVICE_SINGLETHREADED as ::core::ffi::c_int as UINT
                == 0
            {
                default_properties.threadingMode = D2D1_THREADING_MODE_MULTI_THREADED;
            }
            ID3D11Device_Release(d3d_device);
        }
        properties = &raw mut default_properties;
    }
    match (*properties).threadingMode as ::core::ffi::c_uint {
        D2D1_THREADING_MODE_SINGLE_THREADED => {
            factory_type = D2D1_FACTORY_TYPE_SINGLE_THREADED;
        }
        D2D1_THREADING_MODE_MULTI_THREADED => {
            factory_type = D2D1_FACTORY_TYPE_MULTI_THREADED;
        }
        _ => return E_INVALIDARG,
    }
    factory_options.debugLevel = (*properties).debugLevel;
    hr = D2D1CreateFactory(
        factory_type,
        &raw const IID_ID2D1Factory1,
        &raw mut factory_options,
        &raw mut factory as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 as HRESULT {
        return hr;
    }
    hr = ID2D1Factory1_CreateDevice(factory, dxgi_device, device);
    ID2D1Factory1_Release(factory);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D2D1SinCos(angle: f32, s: *mut f32, c: *mut f32) {
    *s = sinf(angle);
    *c = cosf(angle);
}

#[no_mangle]
pub unsafe extern "system" fn D2D1Tan(angle: f32) -> f32 {
    // TRACE("angle %.8e.\n", angle);
    tanf(angle)
}

#[no_mangle]
pub unsafe extern "system" fn D2D1Vec3Length(x: f32, y: f32, z: f32) -> f32 {
    return sqrtf(x * x + y * y + z * z);
}

unsafe extern "C" fn srgb_transfer_function(x: f32) -> f32 {
    if x <= 0.0f32 {
        return 0.0f32;
    } else if x >= 1.0f32 {
        return 1.0f32;
    } else if x <= 0.0031308f32 {
        return 12.92f32 * x;
    } else {
        return 1.055f32 * powf(x, 1.0f32 / 2.4f32) - 0.055f32;
    }
}

unsafe extern "C" fn srgb_inverse_transfer_function(mut x: f32) -> f32 {
    if x <= 0.0f32 {
        return 0.0f32;
    } else if x >= 1.0f32 {
        return 1.0f32;
    } else if x <= 0.04045f32 {
        return x / 12.92f32;
    } else {
        return powf((x + 0.055f32) / 1.055f32, 2.4f32);
    }
}

#[no_mangle]
pub unsafe extern "system" fn D2D1ConvertColorSpace(
    mut src_colour_space: D2D1_COLOR_SPACE,
    mut dst_colour_space: D2D1_COLOR_SPACE,
    mut colour: *const D2D1_COLOR_F,
) -> D2D1_COLOR_F {
    let mut ret: D2D1_COLOR_F = D2D1_COLOR_F {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    WINE_TRACE!("src_colour_space %#x, dst_colour_space %#x, colour %s.\n", src_colour_space as u32, dst_colour_space as u32, debug_d2d_color_f(colour));
    if src_colour_space == D2D1_COLOR_SPACE_CUSTOM || dst_colour_space == D2D1_COLOR_SPACE_CUSTOM {
        ret.r = 0.0f32;
        ret.g = 0.0f32;
        ret.b = 0.0f32;
        ret.a = 0.0f32;
        return ret;
    }
    if src_colour_space == dst_colour_space {
        return *colour;
    }
    if src_colour_space == D2D1_COLOR_SPACE_SRGB && dst_colour_space == D2D1_COLOR_SPACE_SCRGB {
        ret.r = srgb_inverse_transfer_function((*colour).r);
        ret.g = srgb_inverse_transfer_function((*colour).g);
        ret.b = srgb_inverse_transfer_function((*colour).b);
        ret.a = (*colour).a;
        return ret;
    }
    if src_colour_space == D2D1_COLOR_SPACE_SCRGB && dst_colour_space == D2D1_COLOR_SPACE_SRGB {
        ret.r = srgb_transfer_function((*colour).r);
        ret.g = srgb_transfer_function((*colour).g);
        ret.b = srgb_transfer_function((*colour).b);
        ret.a = (*colour).a;
        return ret;
    }
    WINE_FIXME!("Unhandled conversion from source colour space %#x to destination colour space %#x.\n", src_colour_space as u32, dst_colour_space as u32);
    ret.r = 0.0f32;
    ret.g = 0.0f32;
    ret.b = 0.0f32;
    ret.a = 0.0f32;
    return ret;
}

unsafe extern "C" fn get_config_key_u32(
    default_key: HKEY,
    application_key: HKEY,
    name: *const core::ffi::c_char,
    value: *mut uint32_t,
) -> bool {
    let mut type_0: DWORD = 0;
    let mut size: DWORD = 0;
    let mut data: uint32_t = 0;

    'success: {
        size = core::mem::size_of::<uint32_t>() as DWORD;
        if !application_key.is_null()
            && RegQueryValueExA(
                application_key,
                name as LPCSTR,
                0 as LPDWORD,
                core::ptr::addr_of_mut!(type_0),
                core::ptr::addr_of_mut!(data) as LPBYTE,
                core::ptr::addr_of_mut!(size),
            ) == 0
            && type_0 == REG_DWORD as DWORD
        {
            break 'success;
        }

        size = core::mem::size_of::<uint32_t>() as DWORD;
        if !default_key.is_null()
            && RegQueryValueExA(
                default_key,
                name as LPCSTR,
                0 as LPDWORD,
                core::ptr::addr_of_mut!(type_0),
                core::ptr::addr_of_mut!(data) as LPBYTE,
                core::ptr::addr_of_mut!(size),
            ) == 0
            && type_0 == REG_DWORD as DWORD
        {
            break 'success;
        }

        return false;
    }

    *value = data;
    return true;
}

unsafe extern "C" fn d2d_settings_init() {
    let mut default_key: HKEY = core::ptr::null_mut();
    let mut tmp_key: HKEY = core::ptr::null_mut();
    let mut application_key: HKEY = core::ptr::null_mut();
    let mut buffer: [core::ffi::c_char; (MAX_PATH + 10) as _] =
        [0; (MAX_PATH + 10) as _];
    let mut len: DWORD;

    if RegOpenKeyA(
        HKEY_CURRENT_USER,
        b"Software\\Wine\\Direct2D\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(default_key),
    ) != 0
    {
        default_key = core::ptr::null_mut();
    }

    len = GetModuleFileNameA(
        core::ptr::null_mut(),
        buffer.as_mut_ptr(),
        MAX_PATH as DWORD,
    );
    if len != 0 && len < (MAX_PATH) as DWORD {
        let mut p: *mut core::ffi::c_char = core::ptr::null_mut();
        let mut appname: *mut core::ffi::c_char = buffer.as_mut_ptr();

        p = strrchr(appname, '/' as i32) as *mut c_char;
        if !p.is_null() {
            appname = p.offset(1 as isize);
        }
        p = strrchr(appname, '\\' as i32) as *mut c_char;
        if !p.is_null() {
            appname = p.offset(1 as isize);
        }
        strcat(
            appname,
            b"\\Direct2D\0".as_ptr() as *const core::ffi::c_char,
        );

        if RegOpenKeyA(
            HKEY_CURRENT_USER,
            b"Software\\Wine\\AppDefaults\0".as_ptr() as *const core::ffi::c_char,
            core::ptr::addr_of_mut!(tmp_key),
        ) == 0
        {
            if RegOpenKeyA(
                tmp_key,
                appname as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(application_key),
            ) != 0
            {
                application_key = core::ptr::null_mut();
            }
            RegCloseKey(tmp_key);
        }
    }

    if default_key.is_null() && application_key.is_null() {
        return;
    }

    if get_config_key_u32(
        default_key,
        application_key,
        b"max_version_factory\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(d2d_settings.max_version_factory),
    ) {
        WINE_ERR_!(__wine_dbch_winediag,
            b"Limiting maximum Direct2D factory version to %#x.\n\0".as_ptr()
                as *const core::ffi::c_char,
            d2d_settings.max_version_factory,
        );
    }

    if !application_key.is_null() {
        RegCloseKey(application_key);
    }
    if !default_key.is_null() {
        RegCloseKey(default_key);
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(inst: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        d2d_settings_init();
    }
    return (TRUE) as BOOL;
}

// COM vtable tables — generated from factory.c by vtbl_gen.py
/// factory.c:1235 `static const ID2D1Factory7Vtbl d2d_factory_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_factory_vtbl: ID2D1Factory7Vtbl = ID2D1Factory7Vtbl {
    QueryInterface: Some(d2d_factory_QueryInterface),
    AddRef: Some(d2d_factory_AddRef),
    Release: Some(d2d_factory_Release),
    ReloadSystemMetrics: Some(d2d_factory_ReloadSystemMetrics),
    GetDesktopDpi: Some(d2d_factory_GetDesktopDpi),
    CreateRectangleGeometry: Some(d2d_factory_CreateRectangleGeometry),
    CreateRoundedRectangleGeometry: Some(d2d_factory_CreateRoundedRectangleGeometry),
    CreateEllipseGeometry: Some(d2d_factory_CreateEllipseGeometry),
    CreateGeometryGroup: Some(d2d_factory_CreateGeometryGroup),
    CreateTransformedGeometry: Some(d2d_factory_CreateTransformedGeometry),
    CreatePathGeometry: Some(d2d_factory_CreatePathGeometry),
    CreateStrokeStyle: Some(d2d_factory_CreateStrokeStyle),
    CreateDrawingStateBlock: Some(d2d_factory_CreateDrawingStateBlock),
    CreateWicBitmapRenderTarget: Some(d2d_factory_CreateWicBitmapRenderTarget),
    CreateHwndRenderTarget: Some(d2d_factory_CreateHwndRenderTarget),
    CreateDxgiSurfaceRenderTarget: Some(d2d_factory_CreateDxgiSurfaceRenderTarget),
    CreateDCRenderTarget: Some(d2d_factory_CreateDCRenderTarget),
    CreateDevice: Some(d2d_factory_CreateDevice),
    ID2D1Factory1_CreateStrokeStyle: Some(d2d_factory_CreateStrokeStyle1),
    ID2D1Factory1_CreatePathGeometry: Some(d2d_factory_CreatePathGeometry1),
    ID2D1Factory1_CreateDrawingStateBlock: Some(d2d_factory_CreateDrawingStateBlock1),
    CreateGdiMetafile: Some(d2d_factory_CreateGdiMetafile),
    RegisterEffectFromStream: Some(d2d_factory_RegisterEffectFromStream),
    RegisterEffectFromString: Some(d2d_factory_RegisterEffectFromString),
    UnregisterEffect: Some(d2d_factory_UnregisterEffect),
    GetRegisteredEffects: Some(d2d_factory_GetRegisteredEffects),
    GetEffectProperties: Some(d2d_factory_GetEffectProperties),
    ID2D1Factory2_CreateDevice: Some(d2d_factory_ID2D1Factory2_CreateDevice),
    ID2D1Factory3_CreateDevice: Some(d2d_factory_ID2D1Factory3_CreateDevice),
    ID2D1Factory4_CreateDevice: Some(d2d_factory_ID2D1Factory4_CreateDevice),
    ID2D1Factory5_CreateDevice: Some(d2d_factory_ID2D1Factory5_CreateDevice),
    ID2D1Factory6_CreateDevice: Some(d2d_factory_ID2D1Factory6_CreateDevice),
    ID2D1Factory7_CreateDevice: Some(d2d_factory_ID2D1Factory7_CreateDevice),
};

/// factory.c:1326 `static const ID2D1MultithreadVtbl d2d_factory_multithread_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_factory_multithread_vtbl: ID2D1MultithreadVtbl = ID2D1MultithreadVtbl {
    QueryInterface: Some(d2d_factory_mt_QueryInterface),
    AddRef: Some(d2d_factory_mt_AddRef),
    Release: Some(d2d_factory_mt_Release),
    GetMultithreadProtected: Some(d2d_factory_mt_GetMultithreadProtected),
    Enter: Some(d2d_factory_mt_Enter),
    Leave: Some(d2d_factory_mt_Leave),
};

/// factory.c:1336 `static const ID2D1MultithreadVtbl d2d_factory_multithread_noop_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_factory_multithread_noop_vtbl: ID2D1MultithreadVtbl = ID2D1MultithreadVtbl {
    QueryInterface: Some(d2d_factory_mt_QueryInterface),
    AddRef: Some(d2d_factory_mt_AddRef),
    Release: Some(d2d_factory_mt_Release),
    GetMultithreadProtected: Some(d2d_factory_st_GetMultithreadProtected),
    Enter: Some(d2d_factory_st_Enter),
    Leave: Some(d2d_factory_st_Leave),
};
