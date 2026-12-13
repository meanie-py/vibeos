use crate::windowscodecs::info::WICConvertBitmapSource;
use crate::windowscodecs::clsfactory::create_instance;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "wincodecs";

#[repr(C)]
pub struct PaletteImpl {
    pub IWICPalette_iface: IWICPalette,
    pub ref_: LONG,
    pub count: UINT,
    pub colors: *mut WICColor,
    pub type_: WICBitmapPaletteType,
    pub lock: CRITICAL_SECTION, // must be held when count, colors, or type is accessed
}
pub type PPaletteImpl = *mut PaletteImpl;

pub const R_COUNT: usize = 1 << 5;
pub const R_SHIFT: i32 = 8 - 5;
pub const R_SCALE: i32 = 2;

pub const G_COUNT: usize = 1 << 6;
pub const G_SHIFT: i32 = 8 - 6;
pub const G_SCALE: i32 = 3;

pub const B_COUNT: usize = 1 << 5;
pub const B_SHIFT: i32 = 8 - 5;
pub const B_SCALE: i32 = 1;

#[repr(C)]
pub struct histogram {
    pub data: [[[u32; B_COUNT]; G_COUNT]; R_COUNT],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct r#box {
    pub r_min: i32,
    pub r_max: i32,
    pub g_min: i32,
    pub g_max: i32,
    pub b_min: i32,
    pub b_max: i32,
    pub count: u32,
    pub score: u32,
}

unsafe extern "C" fn impl_from_IWICPalette(iface: *mut IWICPalette) -> *mut PaletteImpl {
    return CONTAINING_RECORD!(iface, PaletteImpl, IWICPalette_iface);
}

unsafe extern "system" fn PaletteImpl_QueryInterface(iface: *mut IWICPalette, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PaletteImpl = impl_from_IWICPalette(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 || IsEqualIID!(core::ptr::addr_of!(IID_IWICPalette), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICPalette_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn PaletteImpl_AddRef(iface: *mut IWICPalette) -> ULONG {
    let This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn PaletteImpl_Release(iface: *mut IWICPalette) -> ULONG {
    let This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        free((*This).colors as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "C" fn generate_gray16_palette(count: *mut UINT) -> *mut WICColor {
    let mut entries: *mut WICColor;
    let mut i: UINT;

    *count = 16;
    entries = malloc((16 as usize) * core::mem::size_of::<WICColor>()) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0;
    while i < 16 {
        *entries.add(i as usize) = 0xff000000 as WICColor;
        *entries.add(i as usize) |= ((i << 20)
            | (i << 16)
            | (i << 12)
            | (i << 8)
            | (i << 4)
            | i) as WICColor;
        i = i.wrapping_add(1);
    }
    return entries;
}

unsafe extern "C" fn generate_gray256_palette(count: *mut UINT) -> *mut WICColor {
    let mut entries: *mut WICColor;
    let mut i: UINT;

    *count = 256 as UINT;
    entries = malloc((256 as usize) * core::mem::size_of::<WICColor>()) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while i < 256 as UINT {
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        *entries.offset(i as isize) |= ((i << 16) | (i << 8) | i) as WICColor;
        i = i.wrapping_add(1);
    }
    return entries;
}

unsafe extern "C" fn generate_halftone8_palette(count: *mut UINT, add_transparent: BOOL) -> *mut WICColor {
    let mut entries: *mut WICColor = core::ptr::null_mut();
    let mut i: UINT;

    *count = if add_transparent != 0 { 17 as UINT } else { 16 as UINT };
    entries = malloc((*count as usize) * core::mem::size_of::<WICColor>()) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while i < 8 as UINT {
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        if i & (1 as UINT) != 0 {
            *entries.offset(i as isize) |= 0xff as WICColor;
        }
        if i & (2 as UINT) != 0 {
            *entries.offset(i as isize) |= 0xff00 as WICColor;
        }
        if i & (4 as UINT) != 0 {
            *entries.offset(i as isize) |= 0xff0000 as WICColor;
        }
        i = i.wrapping_add(1);
    }

    i = 8 as UINT;
    while i < 16 as UINT {
        static mut halftone: [DWORD; 8] = [
            0xc0c0c0 as DWORD,
            0x808080 as DWORD,
            0x800000 as DWORD,
            0x008000 as DWORD,
            0x000080 as DWORD,
            0x808000 as DWORD,
            0x800080 as DWORD,
            0x008080 as DWORD,
        ];
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        let fresh24 = &mut *entries.offset(i as isize);
        *fresh24 = (*fresh24 as DWORD | halftone[i.wrapping_sub(8 as UINT) as usize]) as WICColor;
        i = i.wrapping_add(1);
    }

    if add_transparent != 0 {
        *entries.offset(i as isize) = 0 as WICColor;
    }

    return entries;
}

unsafe extern "C" fn generate_halftone27_palette(count: *mut UINT, add_transparent: BOOL) -> *mut WICColor {
    let mut entries: *mut WICColor = core::ptr::null_mut();
    let mut i: UINT = 0;

    *count = if add_transparent != 0 { 29 as UINT } else { 28 as UINT };
    entries = malloc((*count as usize).wrapping_mul(core::mem::size_of::<WICColor>())) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while i < 27 as UINT {
        static halftone_values: [BYTE; 4] = [
            0x00 as BYTE,
            0x80 as BYTE,
            0xff as BYTE,
            0,
        ];
        *entries.add(i as usize) = 0xff000000 as WICColor;
        *entries.add(i as usize) |= halftone_values[(i % (3 as UINT)) as usize] as WICColor;
        *entries.add(i as usize) |= ((halftone_values
            [((i / (3 as UINT)) % (3 as UINT)) as usize]
            as u32)
            << (8 as u32)) as WICColor;
        *entries.add(i as usize) |= ((halftone_values
            [((i / (9 as UINT)) % (3 as UINT)) as usize]
            as u32)
            << (16 as u32)) as WICColor;
        i = i.wrapping_add(1);
    }

    let fresh23 = i;
    i = i.wrapping_add(1);
    *entries.add(fresh23 as usize) = 0xffc0c0c0 as WICColor;
    if add_transparent != 0 {
        *entries.add(i as usize) = 0 as WICColor;
    }

    entries
}

unsafe extern "C" fn generate_halftone64_palette(
    mut count: *mut UINT,
    mut add_transparent: BOOL,
) -> *mut WICColor {
    let mut entries: *mut WICColor = ::core::ptr::null_mut::<WICColor>();
    let mut i: UINT = 0;
    *count = (if add_transparent != 0 {
        73 as ::core::ffi::c_int
    } else {
        72 as ::core::ffi::c_int
    }) as UINT;
    entries = malloc((*count as size_t).wrapping_mul(::core::mem::size_of::<WICColor>() as size_t))
        as *mut WICColor;
    if entries.is_null() {
        return ::core::ptr::null_mut::<WICColor>();
    }
    i = 0 as UINT;
    while i < 64 as UINT {
        static mut halftone_values: [BYTE; 4] = [
            0x00 as ::core::ffi::c_int as BYTE,
            0x55 as ::core::ffi::c_int as BYTE,
            0xaa as ::core::ffi::c_int as BYTE,
            0xff as ::core::ffi::c_int as BYTE,
        ];
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        *entries.offset(i as isize) |=
            halftone_values[i.wrapping_rem(4 as UINT) as usize] as WICColor;
        *entries.offset(i as isize) |= ((halftone_values
            [i.wrapping_div(4 as UINT).wrapping_rem(4 as UINT) as usize]
            as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as WICColor;
        *entries.offset(i as isize) |= ((halftone_values
            [i.wrapping_div(16 as UINT).wrapping_rem(4 as UINT) as usize]
            as ::core::ffi::c_int)
            << 16 as ::core::ffi::c_int) as WICColor;
        i = i.wrapping_add(1);
    }
    i = 64 as UINT;
    while i < 72 as UINT {
        static mut halftone: [DWORD; 8] = [
            0xc0c0c0 as ::core::ffi::c_int as DWORD,
            0x808080 as ::core::ffi::c_int as DWORD,
            0x800000 as ::core::ffi::c_int as DWORD,
            0x008000 as ::core::ffi::c_int as DWORD,
            0x000080 as ::core::ffi::c_int as DWORD,
            0x808000 as ::core::ffi::c_int as DWORD,
            0x800080 as ::core::ffi::c_int as DWORD,
            0x008080 as ::core::ffi::c_int as DWORD,
        ];
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        let ref mut fresh22 = *entries.offset(i as isize);
        *fresh22 = (*fresh22 as DWORD
            | halftone[i.wrapping_sub(64 as UINT) as usize]) as WICColor;
        i = i.wrapping_add(1);
    }
    if add_transparent != 0 {
        *entries.offset(i as isize) = 0 as WICColor;
    }
    return entries;
}

unsafe extern "C" fn generate_halftone125_palette(count: *mut UINT, add_transparent: BOOL) -> *mut WICColor {
    let mut entries: *mut WICColor;
    let mut i: UINT;

    *count = if add_transparent != 0 { (127) as UINT } else { (126) as UINT };
    entries = malloc((*count as size_t).wrapping_mul(core::mem::size_of::<WICColor>() as size_t)) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = (0) as UINT;
    while i < (125) as UINT {
        static mut halftone_values: [BYTE; 5] = [
            0x00 as BYTE,
            0x40 as BYTE,
            0x80 as BYTE,
            0xbf as BYTE,
            0xff as BYTE,
        ];
        *entries.add(i as usize) = (0xff000000) as WICColor;
        *entries.add(i as usize) |= halftone_values[(i % (5) as UINT) as usize] as WICColor;
        *entries.add(i as usize) |= ((halftone_values[((i / (5) as UINT) % (5) as UINT) as usize] as WICColor)
            << (8)) as WICColor;
        *entries.add(i as usize) |= ((halftone_values[((i / (25) as UINT) % (5) as UINT) as usize] as WICColor)
            << (16)) as WICColor;
        i = i.wrapping_add(1);
    }

    let fresh = i;
    i = i.wrapping_add(1);
    *entries.add(fresh as usize) = (0xffc0c0c0) as WICColor;
    if add_transparent != 0 {
        *entries.add(i as usize) = (0) as WICColor;
    }

    return entries;
}

unsafe extern "C" fn generate_halftone216_palette(count: *mut UINT, add_transparent: BOOL) -> *mut WICColor {
    let mut entries: *mut WICColor = core::ptr::null_mut();
    let mut i: UINT;

    *count = if add_transparent != 0 { 225 as UINT } else { 224 as UINT };
    entries = malloc((*count as usize) * core::mem::size_of::<WICColor>()) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while i < 216 as UINT {
        static halftone_values: [BYTE; 6] = [
            0x00 as BYTE,
            0x33 as BYTE,
            0x66 as BYTE,
            0x99 as BYTE,
            0xcc as BYTE,
            0xff as BYTE,
        ];
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        *entries.offset(i as isize) |= halftone_values[(i % 6 as UINT) as usize] as WICColor;
        *entries.offset(i as isize) |= ((halftone_values[((i / 6 as UINT) % 6 as UINT) as usize] as WICColor)
            << 8) as WICColor;
        *entries.offset(i as isize) |= ((halftone_values[((i / 36 as UINT) % 6 as UINT) as usize] as WICColor)
            << 16) as WICColor;
        i = i.wrapping_add(1);
    }

    i = 216 as UINT;
    while i < 224 as UINT {
        static halftone: [DWORD; 8] = [
            0xc0c0c0 as DWORD,
            0x808080 as DWORD,
            0x800000 as DWORD,
            0x008000 as DWORD,
            0x000080 as DWORD,
            0x808000 as DWORD,
            0x800080 as DWORD,
            0x008080 as DWORD,
        ];
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        *entries.offset(i as isize) |= halftone[(i - 216 as UINT) as usize] as WICColor;
        i = i.wrapping_add(1);
    }

    if add_transparent != 0 {
        *entries.offset(i as isize) = 0 as WICColor;
    }

    return entries;
}

unsafe extern "C" fn generate_halftone252_palette(count: *mut UINT, add_transparent: BOOL) -> *mut WICColor {
    let mut entries: *mut WICColor;
    let mut i: UINT = 0;

    *count = if add_transparent != 0 { 253 } else { 252 } as UINT;
    entries = malloc((*count as usize).wrapping_mul(core::mem::size_of::<WICColor>())) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while i < 252 as UINT {
        static HALFTONE_VALUES_RB: [BYTE; 6] = [
            0x00 as BYTE,
            0x33 as BYTE,
            0x66 as BYTE,
            0x99 as BYTE,
            0xcc as BYTE,
            0xff as BYTE,
        ];
        static HALFTONE_VALUES_G: [BYTE; 7] = [
            0x00 as BYTE,
            0x2b as BYTE,
            0x55 as BYTE,
            0x80 as BYTE,
            0xaa as BYTE,
            0xd5 as BYTE,
            0xff as BYTE,
        ];
        *entries.add(i as usize) = 0xff000000 as WICColor;
        *entries.add(i as usize) |= HALFTONE_VALUES_RB[(i % 6 as UINT) as usize] as WICColor;
        *entries.add(i as usize) |= (HALFTONE_VALUES_G[(((i / 6 as UINT) % 7 as UINT) as usize)] as WICColor) << 8;
        *entries.add(i as usize) |= (HALFTONE_VALUES_RB[(((i / 42 as UINT) % 6 as UINT) as usize)] as WICColor) << 16;
        i = i.wrapping_add(1);
    }

    if add_transparent != 0 {
        *entries.add(i as usize) = 0 as WICColor;
    }

    return entries;
}

unsafe extern "C" fn generate_halftone256_palette(count: *mut UINT, add_transparent: BOOL) -> *mut WICColor {
    let mut entries: *mut WICColor = core::ptr::null_mut();
    let mut i: UINT;

    *count = 256 as UINT;
    entries = malloc((256 as usize) * core::mem::size_of::<WICColor>()) as *mut WICColor;
    if entries.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while i < 256 as UINT {
        static HALFTONE_VALUES_B: [BYTE; 4] = [
            0x00 as BYTE,
            0x55 as BYTE,
            0xaa as BYTE,
            0xff as BYTE,
        ];
        static HALFTONE_VALUES_GR: [BYTE; 8] = [
            0x00 as BYTE,
            0x24 as BYTE,
            0x49 as BYTE,
            0x6d as BYTE,
            0x92 as BYTE,
            0xb6 as BYTE,
            0xdb as BYTE,
            0xff as BYTE,
        ];
        *entries.offset(i as isize) = 0xff000000 as WICColor;
        *entries.offset(i as isize) |=
            HALFTONE_VALUES_B[((i % 4 as UINT) as usize)] as WICColor;
        *entries.offset(i as isize) |=
            ((HALFTONE_VALUES_GR[((((i / 4 as UINT) % 8 as UINT)) as usize)] as WICColor)
                << 8);
        *entries.offset(i as isize) |=
            ((HALFTONE_VALUES_GR[((((i / 32 as UINT) % 8 as UINT)) as usize)] as WICColor)
                << 16);
        i = i.wrapping_add(1);
    }

    if add_transparent != 0 {
        *entries.offset(255 as isize) = 0 as WICColor;
    }

    return entries;
}

unsafe extern "system" fn PaletteImpl_InitializePredefined(
    mut iface: *mut IWICPalette,
    mut type_0: WICBitmapPaletteType,
    mut add_transparent: BOOL,
) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    let mut colors: *mut WICColor = core::ptr::null_mut::<WICColor>();
    let mut count: UINT = 0;

    TRACE!(
        "(%p,%u,%d)\n",
        iface,
        type_0 as u32,
        add_transparent
    );

    match type_0 as u32 {
        // WICBitmapPaletteTypeFixedBW
        2 => {
            count = 2;
            colors = malloc(
                (count as usize).wrapping_mul(core::mem::size_of::<WICColor>()),
            ) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
            *colors.offset(0 as isize) = 0xff000000;
            *colors.offset(1 as isize) = 0xffffffff;
        }
        // WICBitmapPaletteTypeFixedGray4
        10 => {
            count = 4;
            colors = malloc(
                (count as usize).wrapping_mul(core::mem::size_of::<WICColor>()),
            ) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
            *colors.offset(0 as isize) = 0xff000000;
            *colors.offset(1 as isize) = 0xff555555;
            *colors.offset(2 as isize) = 0xffaaaaaa;
            *colors.offset(3 as isize) = 0xffffffff;
        }
        // WICBitmapPaletteTypeFixedGray16
        11 => {
            colors = generate_gray16_palette(&raw mut count) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedGray256
        12 => {
            colors = generate_gray256_palette(&raw mut count) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone8
        3 => {
            colors = generate_halftone8_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone27
        4 => {
            colors = generate_halftone27_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone64
        5 => {
            colors = generate_halftone64_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone125
        6 => {
            colors = generate_halftone125_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone216
        7 => {
            colors = generate_halftone216_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone252
        8 => {
            colors = generate_halftone252_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        // WICBitmapPaletteTypeFixedHalftone256
        9 => {
            colors = generate_halftone256_palette(&raw mut count, add_transparent) as *mut WICColor;
            if colors.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        _ => {
            WARN!("invalid palette type %u\n", type_0 as u32);
            return E_INVALIDARG;
        }
    }

    EnterCriticalSection(&raw mut (*This).lock);
    free((*This).colors as *mut core::ffi::c_void);
    (*This).colors = colors;
    (*This).count = count;
    (*This).type_ = type_0;
    LeaveCriticalSection(&raw mut (*This).lock);

    return S_OK;
}
unsafe extern "system" fn PaletteImpl_InitializeCustom(
    mut iface: *mut IWICPalette,
    mut pColors: *mut WICColor,
    mut colorCount: UINT,
) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    let mut new_colors: *mut WICColor = core::ptr::null_mut::<WICColor>();

    if colorCount == 0 {
        new_colors = core::ptr::null_mut::<WICColor>();
    } else {
        if pColors.is_null() {
            return E_INVALIDARG;
        }
        new_colors = malloc(
            (core::mem::size_of::<WICColor>() as size_t).wrapping_mul(colorCount as size_t),
        ) as *mut WICColor;
        if new_colors.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            new_colors as *mut core::ffi::c_void,
            pColors as *const core::ffi::c_void,
            (core::mem::size_of::<WICColor>() as size_t).wrapping_mul(colorCount as size_t),
        );
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    free((*This).colors as *mut core::ffi::c_void);
    (*This).colors = new_colors;
    (*This).count = colorCount;
    (*This).type_ = WICBitmapPaletteTypeCustom;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return S_OK;
}

unsafe extern "C" fn histogram_count(h: *mut histogram, r_min: ::core::ffi::c_int, r_max: ::core::ffi::c_int, g_min: ::core::ffi::c_int, g_max: ::core::ffi::c_int, b_min: ::core::ffi::c_int, b_max: ::core::ffi::c_int) -> ::core::ffi::c_uint {
    let mut count: ::core::ffi::c_uint = (0) as ::core::ffi::c_uint;
    let mut r: ::core::ffi::c_int;
    let mut g: ::core::ffi::c_int;
    let mut b: ::core::ffi::c_int;
    r = r_min;
    while r <= r_max {
        g = g_min;
        while g <= g_max {
            b = b_min;
            while b <= b_max {
                if (*(*h).data.as_ptr().add(r as usize))[g as usize][b as usize] != (0) as ::core::ffi::c_uint {
                    count = count.wrapping_add(1);
                }
                b += 1;
            }
            g += 1;
        }
        r += 1;
    }
    return count;
}

unsafe extern "C" fn histogram_color(
    h: *mut histogram,
    r_min: ::core::ffi::c_int,
    r_max: ::core::ffi::c_int,
    g_min: ::core::ffi::c_int,
    g_max: ::core::ffi::c_int,
    b_min: ::core::ffi::c_int,
    b_max: ::core::ffi::c_int,
) -> ::core::ffi::c_uint {
    let mut r_sum: u64 = 0;
    let mut g_sum: u64 = 0;
    let mut b_sum: u64 = 0;
    let mut tmp: u32 = 0;
    let mut count: u32 = 0;
    let mut r: i32;
    let mut g: i32;
    let mut b: i32;
    r = r_min;
    while r <= r_max {
        g = g_min;
        while g <= g_max {
            b = b_min;
            while b <= b_max {
                tmp = (*(*h).data.as_ptr().add(r as usize))[g as usize][b as usize];
                if !(tmp == 0) {
                    r_sum = r_sum.wrapping_add(
                        (((r << R_SHIFT)
                            + ((1 << R_SHIFT) / 2))
                            as u32)
                            .wrapping_mul(tmp) as u64,
                    );
                    g_sum = g_sum.wrapping_add(
                        (((g << G_SHIFT)
                            + ((1 << G_SHIFT) / 2))
                            as u32)
                            .wrapping_mul(tmp) as u64,
                    );
                    b_sum = b_sum.wrapping_add(
                        (((b << B_SHIFT)
                            + ((1 << B_SHIFT) / 2))
                            as u32)
                            .wrapping_mul(tmp) as u64,
                    );
                    count = count.wrapping_add(tmp);
                }
                b += 1;
            }
            g += 1;
        }
        r += 1;
    }
    return ((b_sum.wrapping_add((count / 2) as u64)).wrapping_div(count as u64)
        | ((g_sum.wrapping_add((count / 2) as u64)).wrapping_div(count as u64))
            << 8
        | ((r_sum.wrapping_add((count / 2) as u64)).wrapping_div(count as u64))
            << 16
        | 0xff000000) as ::core::ffi::c_uint;
}

unsafe extern "C" fn box_count(h: *mut histogram, b: *mut r#box) -> core::ffi::c_uint {
    return histogram_count(
        h,
        (*b).r_min,
        (*b).r_max,
        (*b).g_min,
        (*b).g_max,
        (*b).b_min,
        (*b).b_max,
    );
}

unsafe extern "C" fn box_color(h: *mut histogram, b: *mut r#box) -> core::ffi::c_uint {
    return histogram_color(
        h,
        (*b).r_min,
        (*b).r_max,
        (*b).g_min,
        (*b).g_max,
        (*b).b_min,
        (*b).b_max,
    );
}

unsafe extern "C" fn box_score(mut b: *mut r#box) -> ::core::ffi::c_uint {
    let mut tmp: ::core::ffi::c_uint = 0;
    let mut sum: ::core::ffi::c_uint = 0;
    tmp = ((((*b).r_max - (*b).r_min) << R_SHIFT) * R_SCALE) as ::core::ffi::c_uint;
    sum = sum.wrapping_add(tmp.wrapping_mul(tmp));
    tmp = ((((*b).g_max - (*b).g_min) << G_SHIFT) * G_SCALE) as ::core::ffi::c_uint;
    sum = sum.wrapping_add(tmp.wrapping_mul(tmp));
    tmp = ((((*b).b_max - (*b).b_min) << B_SHIFT) * B_SCALE) as ::core::ffi::c_uint;
    sum = sum.wrapping_add(tmp.wrapping_mul(tmp));
    return sum;
}

unsafe extern "C" fn shrink_box(mut h: *mut histogram, mut b: *mut r#box) {
    let mut i: ::core::ffi::c_int = 0;
    i = (*b).r_min;
    while i <= (*b).r_max {
        if histogram_count(h, i, i, (*b).g_min, (*b).g_max, (*b).b_min, (*b).b_max) != 0 {
            (*b).r_min = i;
            break;
        } else {
            i += 1;
        }
    }
    i = (*b).r_max;
    while i >= (*b).r_min {
        if histogram_count(h, i, i, (*b).g_min, (*b).g_max, (*b).b_min, (*b).b_max) != 0 {
            (*b).r_max = i;
            break;
        } else {
            i -= 1;
        }
    }
    i = (*b).g_min;
    while i <= (*b).g_max {
        if histogram_count(h, (*b).r_min, (*b).r_max, i, i, (*b).b_min, (*b).b_max) != 0 {
            (*b).g_min = i;
            break;
        } else {
            i += 1;
        }
    }
    i = (*b).g_max;
    while i >= (*b).g_min {
        if histogram_count(h, (*b).r_min, (*b).r_max, i, i, (*b).b_min, (*b).b_max) != 0 {
            (*b).g_max = i;
            break;
        } else {
            i -= 1;
        }
    }
    i = (*b).b_min;
    while i <= (*b).b_max {
        if histogram_count(h, (*b).r_min, (*b).r_max, (*b).g_min, (*b).g_max, i, i) != 0 {
            (*b).b_min = i;
            break;
        } else {
            i += 1;
        }
    }
    i = (*b).b_max;
    while i >= (*b).b_min {
        if histogram_count(h, (*b).r_min, (*b).r_max, (*b).g_min, (*b).g_max, i, i) != 0 {
            (*b).b_max = i;
            break;
        } else {
            i -= 1;
        }
    }
    (*b).count = box_count(h, b);
    (*b).score = box_score(b);
}

unsafe extern "C" fn set_avg(min: *mut i32, max: *mut i32) {
    let avg: i32 = (*min + *max) / 2;
    *min = avg + 1;
    *max = avg;
}

unsafe extern "C" fn split_box(h: *mut histogram, b1: *mut r#box, b2: *mut r#box) {
    let r: ::core::ffi::c_int = (((*b1).r_max - (*b1).r_min) << R_SHIFT) * R_SCALE;
    let g: ::core::ffi::c_int = (((*b1).g_max - (*b1).g_min) << G_SHIFT) * G_SCALE;
    let b: ::core::ffi::c_int = (((*b1).b_max - (*b1).b_min) << B_SHIFT) * B_SCALE;

    *b2 = *b1;

    if r > g {
        if b > r {
            set_avg(core::ptr::addr_of_mut!((*b1).b_min), core::ptr::addr_of_mut!((*b2).b_max));
        } else {
            set_avg(core::ptr::addr_of_mut!((*b1).r_min), core::ptr::addr_of_mut!((*b2).r_max));
        }
    } else {
        if b > g {
            set_avg(core::ptr::addr_of_mut!((*b1).b_min), core::ptr::addr_of_mut!((*b2).b_max));
        } else {
            set_avg(core::ptr::addr_of_mut!((*b1).g_min), core::ptr::addr_of_mut!((*b2).g_max));
        }
    }

    shrink_box(h, b1);
    shrink_box(h, b2);
}

unsafe extern "C" fn find_box_max_count(mut b: *mut r#box, mut count: i32) -> *mut r#box {
    let mut best: *mut r#box = core::ptr::null_mut();
    loop {
        let fresh19 = count;
        count = count - 1;
        if !(fresh19 != 0) {
            break;
        }
        if (*b).score != 0 && (best.is_null() || (*b).count > (*best).count) {
            best = b;
        }
        b = b.offset(1);
    }
    return best;
}

unsafe extern "C" fn find_box_max_score(mut b: *mut r#box, mut count: i32) -> *mut r#box {
    let mut best: *mut r#box = core::ptr::null_mut();
    loop {
        let fresh18 = count;
        count = count - 1;
        if !(fresh18 != 0) {
            break;
        }
        if (*b).score != 0 && (best.is_null() || (*b).score > (*best).score) {
            best = b;
        }
        b = b.offset(1);
    }
    return best;
}

unsafe extern "C" fn median_cut(
    mut image: *mut ::core::ffi::c_uchar,
    mut width: ::core::ffi::c_uint,
    mut height: ::core::ffi::c_uint,
    mut stride: ::core::ffi::c_uint,
    mut desired: ::core::ffi::c_int,
    mut colors: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut boxes: [r#box; 256] = core::mem::zeroed();
    let mut h: *mut histogram = ::core::ptr::null_mut::<histogram>();
    let mut x: ::core::ffi::c_uint = 0;
    let mut y: ::core::ffi::c_uint = 0;
    let mut p: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut b1: *mut r#box = ::core::ptr::null_mut::<r#box>();
    let mut b2: *mut r#box = ::core::ptr::null_mut::<r#box>();
    let mut numboxes: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;

    h = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<histogram>() as size_t) as _,
    ) as *mut histogram;
    if h.is_null() {
        return 0;
    }

    y = 0 as ::core::ffi::c_uint;
    while y < height {
        x = 0 as ::core::ffi::c_uint;
        p = image.offset(y.wrapping_mul(stride) as isize);
        while x < width {
            (*(*h).data.as_mut_ptr().add((*p.offset(2 as isize) as ::core::ffi::c_int
                >> R_SHIFT) as usize))
                [(*p.offset(1 as isize) as ::core::ffi::c_int
                    >> G_SHIFT) as usize]
                [(*p.offset(0 as isize) as ::core::ffi::c_int
                    >> B_SHIFT) as usize] = (*(*h).data.as_ptr().add((*p.offset(2 as isize) as ::core::ffi::c_int
                    >> R_SHIFT) as usize))
                [(*p.offset(1 as isize) as ::core::ffi::c_int
                    >> G_SHIFT) as usize]
                [(*p.offset(0 as isize) as ::core::ffi::c_int
                    >> B_SHIFT) as usize]
                .wrapping_add(1);
            x = x.wrapping_add(1);
            p = p.offset(3 as isize);
        }
        y = y.wrapping_add(1);
    }

    numboxes = 1;
    (*(&raw mut boxes as *mut r#box).offset(0 as isize)).r_min = 0;
    (*(&raw mut boxes as *mut r#box).offset(0 as isize)).r_max = (R_COUNT - 1) as i32;
    (*(&raw mut boxes as *mut r#box).offset(0 as isize)).g_min = 0;
    (*(&raw mut boxes as *mut r#box).offset(0 as isize)).g_max = (G_COUNT - 1) as i32;
    (*(&raw mut boxes as *mut r#box).offset(0 as isize)).b_min = 0;
    (*(&raw mut boxes as *mut r#box).offset(0 as isize)).b_max = (B_COUNT - 1) as i32;
    shrink_box(
        h,
        (&raw mut boxes as *mut r#box).offset(0 as isize) as *mut r#box,
    );

    while numboxes <= desired / 2 as ::core::ffi::c_int {
        b1 = find_box_max_count(&raw mut boxes as *mut r#box, numboxes);
        if b1.is_null() {
            break;
        }
        let fresh16 = numboxes;
        numboxes = numboxes + 1;
        b2 = (&raw mut boxes as *mut r#box).offset(fresh16 as isize) as *mut r#box;
        split_box(h, b1, b2);
    }
    while numboxes < desired {
        b1 = find_box_max_score(&raw mut boxes as *mut r#box, numboxes);
        if b1.is_null() {
            break;
        }
        let fresh17 = numboxes;
        numboxes = numboxes + 1;
        b2 = (&raw mut boxes as *mut r#box).offset(fresh17 as isize) as *mut r#box;
        split_box(h, b1, b2);
    }

    i = 0 as ::core::ffi::c_int;
    while i < numboxes {
        *colors.offset(i as isize) = box_color(
            h,
            (&raw mut boxes as *mut r#box).offset(i as isize) as *mut r#box,
        );
        i += 1;
    }

    free(h as *mut ::core::ffi::c_void);
    return numboxes;
}

unsafe extern "system" fn PaletteImpl_InitializeFromBitmap(
    palette: *mut IWICPalette,
    source: *mut IWICBitmapSource,
    desired: UINT,
    add_transparent: BOOL,
) -> HRESULT {
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut::<IWICImagingFactory>();
    let mut rgb24_bitmap: *mut IWICBitmap = core::ptr::null_mut::<IWICBitmap>();
    let mut rgb24_source: *mut IWICBitmapSource = core::ptr::null_mut::<IWICBitmapSource>();
    let mut lock: *mut IWICBitmapLock = core::ptr::null_mut::<IWICBitmapLock>();
    let mut format: WICPixelFormatGUID = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut stride: UINT = 0;
    let mut size: UINT = 0;
    let mut actual_number_of_colors: UINT = 0;
    let mut src: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut colors: [WICColor; 256] = [0; 256];

    TRACE!(
        "(%p,%p,%u,%d)\n",
        palette,
        source,
        desired,
        add_transparent
    );

    if source.is_null() || desired < 2 || desired > 256 {
        return E_INVALIDARG;
    }

    hr = IWICBitmapSource_GetPixelFormat(source, &raw mut format);
    if hr != S_OK {
        return hr;
    }

    /* For interoperability with gdiplus where PixelFormat24bppRGB is actually stored
     * as BGR (and there is no corresponding RGB format), we have to use 24bppBGR
     * to avoid format conversions.
     */
    if !IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat24bppBGR) {
        hr = WICConvertBitmapSource(
            &raw const GUID_WICPixelFormat24bppBGR,
            source,
            &raw mut rgb24_source,
        );
        if hr != S_OK {
            return hr;
        }
    } else {
        rgb24_source = source;
    }

    'fail: {
        hr = create_instance(
            &raw const CLSID_WICImagingFactory,
            &raw const IID_IWICImagingFactory,
            &raw mut factory as *mut *mut core::ffi::c_void,
        );
        if hr != S_OK {
            break 'fail;
        }

        hr = IWICImagingFactory_CreateBitmapFromSource(
            factory,
            rgb24_source,
            WICBitmapCacheOnLoad,
            &raw mut rgb24_bitmap,
        );
        if hr != S_OK {
            break 'fail;
        }

        hr = IWICBitmap_Lock(
            rgb24_bitmap,
            core::ptr::null::<WICRect>(),
            WICBitmapLockRead,
            &raw mut lock,
        );
        if hr != S_OK {
            break 'fail;
        }

        IWICBitmapLock_GetSize(lock, &raw mut width, &raw mut height);
        IWICBitmapLock_GetStride(lock, &raw mut stride);
        IWICBitmapLock_GetDataPointer(lock, &raw mut size, &raw mut src);

        actual_number_of_colors = median_cut(
            src as *mut core::ffi::c_uchar,
            width as core::ffi::c_uint,
            height as core::ffi::c_uint,
            stride as core::ffi::c_uint,
            (if add_transparent != 0 {
                desired.wrapping_sub(1)
            } else {
                desired
            }) as core::ffi::c_int,
            &raw mut colors as *mut core::ffi::c_uint,
        ) as UINT;

        TRACE!(
            "actual number of colors: %u\n",
            actual_number_of_colors
        );

        if actual_number_of_colors != 0 {
            if add_transparent != 0 {
                let fresh15 = actual_number_of_colors;
                actual_number_of_colors = actual_number_of_colors.wrapping_add(1);
                colors[fresh15 as usize] = 0 as WICColor;
            }
            hr = IWICPalette_InitializeCustom(
                palette,
                &raw mut colors as *mut WICColor,
                actual_number_of_colors,
            );
        } else {
            hr = E_OUTOFMEMORY;
        }
    }

    if !lock.is_null() {
        IWICBitmapLock_Release(lock);
    }

    if !rgb24_bitmap.is_null() {
        IWICBitmap_Release(rgb24_bitmap);
    }

    if !factory.is_null() {
        IWICImagingFactory_Release(factory);
    }

    if rgb24_source != source {
        IWICBitmapSource_Release(rgb24_source);
    }

    return hr;
}
unsafe extern "system" fn PaletteImpl_InitializeFromPalette(iface: *mut IWICPalette, source: *mut IWICPalette) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    let mut count: UINT = 0;
    let mut colors: *mut WICColor = core::ptr::null_mut();
    let mut type_: WICBitmapPaletteType = 0;
    let mut hr: HRESULT;

    if source.is_null() {
        return E_INVALIDARG;
    }

    hr = IWICPalette_GetType(source, &mut type_);
    if hr != S_OK {
        return hr;
    }
    hr = IWICPalette_GetColorCount(source, &mut count);
    if hr != S_OK {
        return hr;
    }
    if count != 0 {
        colors = malloc(core::mem::size_of::<WICColor>().wrapping_mul(count as usize)) as *mut WICColor;
        if colors.is_null() {
            return E_OUTOFMEMORY;
        }
        hr = IWICPalette_GetColors(source, count, colors, &mut count);
        if hr != S_OK {
            free(colors as *mut core::ffi::c_void);
            return hr;
        }
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    free((*This).colors as *mut core::ffi::c_void);
    (*This).colors = colors;
    (*This).count = count;
    (*This).type_ = type_;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return S_OK;
}

unsafe extern "system" fn PaletteImpl_GetType(iface: *mut IWICPalette, pePaletteType: *mut WICBitmapPaletteType) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);

    if pePaletteType.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    *pePaletteType = (*This).type_;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return S_OK;
}

unsafe extern "system" fn PaletteImpl_GetColorCount(iface: *mut IWICPalette, pcCount: *mut UINT) -> HRESULT {
    let This: *mut PaletteImpl = impl_from_IWICPalette(iface);

    if pcCount.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    *pcCount = (*This).count;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return S_OK;
}

unsafe extern "system" fn PaletteImpl_GetColors(iface: *mut IWICPalette, mut colorCount: UINT, pColors: *mut WICColor, pcActualColors: *mut UINT) -> HRESULT {
    let This: *mut PaletteImpl = impl_from_IWICPalette(iface);

    TRACE!("(%p,%i,%p,%p)\n", iface, colorCount, pColors, pcActualColors);

    if pColors.is_null() || pcActualColors.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if (*This).count < colorCount {
        colorCount = (*This).count;
    }

    memcpy(
        pColors as *mut core::ffi::c_void,
        (*This).colors as *const core::ffi::c_void,
        core::mem::size_of::<WICColor>() * colorCount as usize,
    );

    *pcActualColors = colorCount;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return S_OK;
}
unsafe extern "system" fn PaletteImpl_IsBlackWhite(
    mut iface: *mut IWICPalette,
    mut pfIsBlackWhite: *mut BOOL,
) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    WINE_TRACE!("(%p,%p)\n", iface, pfIsBlackWhite);
    if pfIsBlackWhite.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if (*This).type_ as ::core::ffi::c_uint
        == WICBitmapPaletteTypeFixedBW as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *pfIsBlackWhite = (TRUE as i32);
    } else {
        *pfIsBlackWhite = (FALSE as i32);
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    return S_OK;
}

unsafe extern "system" fn PaletteImpl_IsGrayscale(iface: *mut IWICPalette, pfIsGrayscale: *mut BOOL) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);

    if pfIsGrayscale.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut (*This).lock);
    match (*This).type_ as ::core::ffi::c_uint {
        2 | 10 | 11 | 12 => {
            // WICBitmapPaletteTypeFixedBW / FixedGray4 / FixedGray16 / FixedGray256
            *pfIsGrayscale = (TRUE as i32);
        }
        _ => {
            *pfIsGrayscale = (FALSE as i32);
        }
    }
    LeaveCriticalSection(&raw mut (*This).lock);

    return S_OK;
}

unsafe extern "system" fn PaletteImpl_HasAlpha(iface: *mut IWICPalette, pfHasAlpha: *mut BOOL) -> HRESULT {
    let mut This: *mut PaletteImpl = impl_from_IWICPalette(iface);
    let mut i: UINT;

    if pfHasAlpha.is_null() {
        return E_INVALIDARG;
    }

    *pfHasAlpha = (FALSE as i32);

    EnterCriticalSection(&raw mut (*This).lock);
    i = 0;
    while i < (*This).count {
        if ((*(*This).colors.offset(i as isize)) & 0xff000000) != 0xff000000 {
            *pfHasAlpha = (TRUE as i32);
            break;
        }
        i = i.wrapping_add(1);
    }
    LeaveCriticalSection(&raw mut (*This).lock);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn PaletteImpl_Create(palette: *mut *mut IWICPalette) -> HRESULT {
    let mut This: *mut PaletteImpl = core::ptr::null_mut::<PaletteImpl>();

    This = malloc(core::mem::size_of::<PaletteImpl>() as size_t) as *mut PaletteImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICPalette_iface.lpVtbl = &raw const PaletteImpl_Vtbl;
    (*This).ref_ = 1;
    (*This).count = 0;
    (*This).colors = core::ptr::null_mut::<WICColor>();
    (*This).type_ = WICBitmapPaletteTypeCustom;
    InitializeCriticalSection(&raw mut (*This).lock);
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": PaletteImpl.lock", "\0").as_ptr() as DWORD_PTR;

    *palette = &raw mut (*This).IWICPalette_iface;

    return S_OK;
}

// COM vtable tables — generated from palette.c by vtbl_gen.py
/// palette.c:881 `static const IWICPaletteVtbl PaletteImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static PaletteImpl_Vtbl: IWICPaletteVtbl = IWICPaletteVtbl {
    QueryInterface: Some(PaletteImpl_QueryInterface),
    AddRef: Some(PaletteImpl_AddRef),
    Release: Some(PaletteImpl_Release),
    InitializePredefined: Some(PaletteImpl_InitializePredefined),
    InitializeCustom: Some(PaletteImpl_InitializeCustom),
    InitializeFromBitmap: Some(PaletteImpl_InitializeFromBitmap),
    InitializeFromPalette: Some(PaletteImpl_InitializeFromPalette),
    GetType: Some(PaletteImpl_GetType),
    GetColorCount: Some(PaletteImpl_GetColorCount),
    GetColors: Some(PaletteImpl_GetColors),
    IsBlackWhite: Some(PaletteImpl_IsBlackWhite),
    IsGrayscale: Some(PaletteImpl_IsGrayscale),
    HasAlpha: Some(PaletteImpl_HasAlpha),
};
