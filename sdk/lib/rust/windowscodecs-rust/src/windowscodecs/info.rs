use crate::windowscodecs::clsfactory::create_instance;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_09173FC893AA: [u16; 10] = [0x0042u16, 0x0069, 0x0074, 0x004C, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_1F7A38F3D6FA: [u16; 8] = [0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_214B80F3C4A3: [u16; 13] = [
    0x0050u16, 0x0069, 0x0078, 0x0065, 0x006C, 0x0046, 0x006F, 0x0072, 0x006D, 0x0061,
    0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_2BA9CED99457: [u16; 7] = [0x0041u16, 0x0075, 0x0074, 0x0068, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_3A991682E5DB: [u16; 19] = [
    0x0052u16, 0x0065, 0x0071, 0x0075, 0x0069, 0x0072, 0x0065, 0x0073, 0x0046, 0x0075,
    0x006C, 0x006C, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0000,
];
pub static RUSTCONV_WSTR_40E6CCF1D356: [u16; 13] = [
    0x0043u16, 0x0068, 0x0061, 0x006E, 0x006E, 0x0065, 0x006C, 0x0043, 0x006F, 0x0075,
    0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_41E720ED6CAB: [u16; 10] = [0x004Du16, 0x0069, 0x006D, 0x0065, 0x0054, 0x0079, 0x0070, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_462A20427F04: [u16; 11] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0061, 0x0069, 0x006E, 0x0065, 0x0072, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_753E5665A1F7: [u16; 7] = [0x0056u16, 0x0065, 0x006E, 0x0064, 0x006F, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_7DDB53605675: [u16; 13] = [
    0x0043u16, 0x0068, 0x0061, 0x006E, 0x006E, 0x0065, 0x006C, 0x004D, 0x0061, 0x0073,
    0x006B, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_89F6F59980FA: [u16; 16] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0061, 0x0069, 0x006E, 0x0065, 0x0072, 0x0046,
    0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_998D81698B75: [u16; 15] = [
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0045, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073,
    0x0069, 0x006F, 0x006E, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_9F267E470330: [u16; 8] = [0x0050u16, 0x0061, 0x0074, 0x0074, 0x0065, 0x0072, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_A08D58E81B85: [u16; 9] = [0x0050u16, 0x0061, 0x0074, 0x0074, 0x0065, 0x0072, 0x006E, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_A1687C502034: [u16; 15] = [
    0x004Du16, 0x0065, 0x0074, 0x0061, 0x0064, 0x0061, 0x0074, 0x0061, 0x0046, 0x006F,
    0x0072, 0x006D, 0x0061, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_ADF01A63350A: [u16; 12] = [
    0x0053u16, 0x0070, 0x0065, 0x0063, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_AE64031E1128: [u16; 7] = [0x004Cu16, 0x0065, 0x006E, 0x0067, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_B24295EEB75C: [u16; 11] = [
    0x0044u16, 0x0061, 0x0074, 0x0061, 0x004F, 0x0066, 0x0066, 0x0073, 0x0065, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_B5B0A80B585D: [u16; 13] = [
    0x0046u16, 0x0072, 0x0069, 0x0065, 0x006E, 0x0064, 0x006C, 0x0079, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_BB264048C82E: [u16; 21] = [
    0x0053u16, 0x0075, 0x0070, 0x0070, 0x006F, 0x0072, 0x0074, 0x0073, 0x0054, 0x0072,
    0x0061, 0x006E, 0x0073, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E, 0x0063, 0x0079,
    0x0000,
];
pub static RUSTCONV_WSTR_BD071019C92E: [u16; 8] = [0x0046u16, 0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_E2A8DA60CADF: [u16; 9] = [0x0050u16, 0x006F, 0x0073, 0x0069, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_E355DD900A51: [u16; 5] = [0x004Du16, 0x0061, 0x0073, 0x006B, 0x0000];
pub static RUSTCONV_WSTR_EC536E0C52A2: [u16; 12] = [
    0x0045u16, 0x006E, 0x0064, 0x004F, 0x0066, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061,
    0x006D, 0x0000,
];
pub static RUSTCONV_WSTR_ED561120CBD7: [u16; 16] = [
    0x0053u16, 0x0075, 0x0070, 0x0070, 0x006F, 0x0072, 0x0074, 0x0073, 0x0050, 0x0061,
    0x0064, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_ED61CBDC3272: [u16; 22] = [
    0x004Eu16, 0x0075, 0x006D, 0x0065, 0x0072, 0x0069, 0x0063, 0x0052, 0x0065, 0x0070,
    0x0072, 0x0065, 0x0073, 0x0065, 0x006E, 0x0074, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_FC0DB877C28F: [u16; 9] = [0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006E, 0x0063, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_7,
}

static mut categories: [category; 6] = unsafe {
    [
        category {
            type_: WICDecoder,
            catid: &raw const CATID_WICBitmapDecoders,
            constructor: Some(
                BitmapDecoderInfo_Constructor
                    as unsafe extern "C" fn(HKEY, *const CLSID, *mut *mut ComponentInfo) -> HRESULT,
            ),
        },
        category {
            type_: WICEncoder,
            catid: &raw const CATID_WICBitmapEncoders,
            constructor: Some(
                BitmapEncoderInfo_Constructor
                    as unsafe extern "C" fn(HKEY, *const CLSID, *mut *mut ComponentInfo) -> HRESULT,
            ),
        },
        category {
            type_: WICPixelFormatConverter,
            catid: &raw const CATID_WICFormatConverters,
            constructor: Some(
                FormatConverterInfo_Constructor
                    as unsafe extern "C" fn(HKEY, *const CLSID, *mut *mut ComponentInfo) -> HRESULT,
            ),
        },
        category {
            type_: WICPixelFormat,
            catid: &raw const CATID_WICPixelFormats,
            constructor: Some(
                PixelFormatInfo_Constructor
                    as unsafe extern "C" fn(HKEY, *const CLSID, *mut *mut ComponentInfo) -> HRESULT,
            ),
        },
        category {
            type_: WICMetadataReader,
            catid: &raw const CATID_WICMetadataReader,
            constructor: Some(
                MetadataReaderInfo_Constructor
                    as unsafe extern "C" fn(HKEY, *const CLSID, *mut *mut ComponentInfo) -> HRESULT,
            ),
        },
        category {
            type_: 0 as WICComponentType,
            catid: ::core::ptr::null::<GUID>(),
            constructor: None,
        },
    ]
};

static mut component_info_cache: rb_tree = unsafe {
    rb_tree {
        compare: Some(
            ComponentInfo_Compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
        root: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
    }
};

static mut component_info_cache_cs_dbg: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut component_info_cache_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut component_info_cache_cs_dbg.ProcessLocksList,
            Blink: &raw mut component_info_cache_cs_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut component_info_cache_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const component_info_cache_cs_dbg as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

// #define COBJMACROS: no value, nothing to emit.
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug-channel macro, not emitted here.

pub type PComponentInfo = *mut ComponentInfo;

#[repr(C)]
pub struct BitmapDecoderInfo {
    pub base: ComponentInfo,
    pub classkey: HKEY,
    pub patterns: *mut WICBitmapPattern,
    pub pattern_count: UINT,
    pub patterns_size: UINT,
}
pub type PBitmapDecoderInfo = *mut BitmapDecoderInfo;

// static const IWICBitmapDecoderInfoVtbl BitmapDecoderInfo_Vtbl: COM vtable, skipped (vtbl_gen.py).

#[repr(C)]
pub struct BitmapEncoderInfo {
    pub base: ComponentInfo,
    pub classkey: HKEY,
}
pub type PBitmapEncoderInfo = *mut BitmapEncoderInfo;

// static const IWICBitmapEncoderInfoVtbl BitmapEncoderInfo_Vtbl: COM vtable, skipped (vtbl_gen.py).

#[repr(C)]
pub struct FormatConverterInfo {
    pub base: ComponentInfo,
    pub classkey: HKEY,
}
pub type PFormatConverterInfo = *mut FormatConverterInfo;

// static const IWICFormatConverterInfoVtbl FormatConverterInfo_Vtbl: COM vtable, skipped (vtbl_gen.py).

#[repr(C)]
pub struct PixelFormatInfo {
    pub base: ComponentInfo,
    pub classkey: HKEY,
}
pub type PPixelFormatInfo = *mut PixelFormatInfo;

// static const IWICPixelFormatInfo2Vtbl PixelFormatInfo_Vtbl: COM vtable, skipped (vtbl_gen.py).

#[repr(C)]
pub struct metadata_container {
    pub patterns: *mut WICMetadataPattern,
    pub pattern_count: UINT,
    pub patterns_size: UINT,
}
pub type Pmetadata_container = *mut metadata_container;

#[repr(C)]
pub struct MetadataReaderInfo {
    pub base: ComponentInfo,
    pub classkey: HKEY,
    pub container_formats: *mut GUID,
    pub containers: *mut metadata_container,
    pub container_count: UINT,
}
pub type PMetadataReaderInfo = *mut MetadataReaderInfo;

// static const IWICMetadataReaderInfoVtbl MetadataReaderInfo_Vtbl: COM vtable, skipped (vtbl_gen.py).

#[repr(C)]
pub struct category {
    pub type_: WICComponentType,
    pub catid: *const GUID,
    pub constructor: Option<unsafe extern "C" fn(HKEY, REFCLSID, *mut *mut ComponentInfo) -> HRESULT>,
}

// categories: defined by c2rust file-scope data, not emitted.
// component_info_cache: defined by c2rust file-scope data, not emitted.

// component_info_cache_cs_dbg: defined by c2rust file-scope data, not emitted.
// component_info_cache_cs: defined by c2rust file-scope data, not emitted.

#[repr(C)]
pub struct ComponentEnum {
    pub IEnumUnknown_iface: IEnumUnknown,
    pub ref_: LONG,
    pub objects: list,
    pub cursor: *mut list,
    pub lock: CRITICAL_SECTION, // Must be held when reading or writing cursor
}
pub type PComponentEnum = *mut ComponentEnum;

#[repr(C)]
pub struct ComponentEnumItem {
    pub entry: list,
    pub unk: *mut IUnknown,
}
pub type PComponentEnumItem = *mut ComponentEnumItem;

// static const IEnumUnknownVtbl ComponentEnumVtbl (forward decl + definition): COM vtable, skipped (vtbl_gen.py).

#[allow(non_upper_case_globals)]
pub const WICDecoder: WICComponentType = 1;

// WICComponentSigned
const WICComponentSigned: DWORD = 0x0000_0001;
unsafe extern "C" fn ComponentInfo_GetStringValue(
    classkey: HKEY,
    value: LPCWSTR,
    buffer_size: UINT,
    buffer: *mut WCHAR,
    actual_size: *mut UINT,
) -> HRESULT {
    let mut ret: LONG;
    let mut cbdata: DWORD = (buffer_size as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;

    if actual_size.is_null() {
        return E_INVALIDARG;
    }

    ret = RegQueryValueExW(
        classkey,
        value,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        buffer as *mut core::ffi::c_void as LPBYTE,
        core::ptr::addr_of_mut!(cbdata),
    );

    if ret == (ERROR_FILE_NOT_FOUND as LONG) {
        *actual_size = 0;
        return S_OK;
    }

    if ret == 0 || ret == (ERROR_MORE_DATA as LONG) {
        *actual_size = (cbdata as usize).wrapping_div(core::mem::size_of::<WCHAR>()) as UINT;
    }

    if buffer.is_null() && buffer_size != 0 {
        // Yes, native returns the correct size in this case.
        return E_INVALIDARG;
    }

    if ret == (ERROR_MORE_DATA as LONG) {
        return WINCODEC_ERR_INSUFFICIENTBUFFER;
    }

    return HRESULT_FROM_WIN32!(ret);
}

unsafe extern "C" fn ComponentInfo_GetGUIDValue(
    mut classkey: HKEY,
    mut value: LPCWSTR,
    mut result: *mut GUID,
) -> HRESULT {
    let mut ret: LONG = 0;
    let mut guid_string: [WCHAR; 39] = [0; 39];
    let mut cbdata: DWORD = core::mem::size_of::<[WCHAR; 39]>() as DWORD;
    let mut hr: HRESULT = 0;

    if result.is_null() {
        return E_INVALIDARG;
    }

    ret = RegGetValueW(
        classkey,
        core::ptr::null::<WCHAR>(),
        value,
        (RRF_RT_REG_SZ | RRF_NOEXPAND) as DWORD,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(guid_string) as *mut WCHAR as PVOID,
        core::ptr::addr_of_mut!(cbdata),
    ) as LONG;

    if ret != (ERROR_SUCCESS as LONG) {
        return HRESULT_FROM_WIN32!(ret);
    }

    if (cbdata as usize) < core::mem::size_of::<[WCHAR; 39]>() as usize {
        ERR!("incomplete GUID value\n");
        return E_FAIL;
    }

    hr = CLSIDFromString(
        core::ptr::addr_of_mut!(guid_string) as *mut WCHAR as LPCOLESTR,
        result as LPCLSID,
    );

    return hr;
}

unsafe extern "C" fn ComponentInfo_GetUINTValue(classkey: HKEY, value: LPCWSTR, result: *mut core::ffi::c_void) -> HRESULT {
    let mut ret: LONG;
    let mut cbdata: DWORD = core::mem::size_of::<DWORD>() as DWORD;

    if result.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    ret = RegGetValueW(
        classkey,
        core::ptr::null(),
        value,
        RRF_RT_DWORD as DWORD,
        core::ptr::null_mut(),
        result,
        core::ptr::addr_of_mut!(cbdata),
    ) as LONG;

    if ret == ERROR_FILE_NOT_FOUND as LONG {
        *(result as *mut UINT) = 0 as UINT;
        return S_OK as HRESULT;
    }

    return HRESULT_FROM_WIN32!(ret);
}

unsafe extern "C" fn ComponentInfo_GetGuidList(
    classkey: HKEY,
    subkeyname: LPCWSTR,
    buffersize: UINT,
    buffer: *mut GUID,
    actual_size: *mut UINT,
) -> HRESULT {
    let mut ret: LONG = 0;
    let mut subkey: HKEY = core::ptr::null_mut();
    let mut items_returned: UINT = 0;
    let mut guid_string: [WCHAR; 39] = [0; 39];
    let mut guid_string_size: DWORD = 0;
    let mut hr: HRESULT = S_OK as HRESULT;

    if actual_size.is_null() {
        return E_INVALIDARG as HRESULT;
    }

    ret = RegOpenKeyExW(
        classkey,
        subkeyname,
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::addr_of_mut!(subkey),
    ) as LONG;
    if ret == ERROR_FILE_NOT_FOUND as LONG {
        *actual_size = 0 as UINT;
        return S_OK as HRESULT;
    } else if ret != ERROR_SUCCESS as LONG {
        return HRESULT_FROM_WIN32!(ret);
    }

    if !buffer.is_null() {
        items_returned = 0 as UINT;
        guid_string_size = 39 as DWORD;
        while items_returned < buffersize {
            ret = RegEnumKeyExW(
                subkey,
                items_returned as DWORD,
                core::ptr::addr_of_mut!(guid_string) as LPWSTR,
                core::ptr::addr_of_mut!(guid_string_size),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) as LONG;

            if ret != ERROR_SUCCESS as LONG {
                hr = HRESULT_FROM_WIN32!(ret);
                break;
            }

            if guid_string_size != 38 as DWORD {
                hr = E_FAIL as HRESULT;
                break;
            }

            hr = CLSIDFromString(
                core::ptr::addr_of_mut!(guid_string) as *mut WCHAR as LPCOLESTR,
                buffer.offset(items_returned as isize) as LPCLSID,
            );
            if hr < 0 as HRESULT {
                break;
            }

            items_returned = items_returned.wrapping_add(1);
            guid_string_size = 39 as DWORD;
        }

        if ret == ERROR_NO_MORE_ITEMS as LONG {
            hr = S_OK as HRESULT;
        }

        *actual_size = items_returned;
    } else {
        ret = RegQueryInfoKeyW(
            subkey,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            actual_size as LPDWORD,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) as LONG;
        if ret != ERROR_SUCCESS as LONG {
            hr = HRESULT_FROM_WIN32!(ret);
        }
    }

    RegCloseKey(subkey);

    return hr;
}

unsafe extern "C" fn impl_from_IWICBitmapDecoderInfo(
    mut iface: *mut IWICBitmapDecoderInfo,
) -> *mut BitmapDecoderInfo {
    return (iface as *mut IWICComponentInfo as usize)
        .wrapping_sub(core::mem::offset_of!(BitmapDecoderInfo, base.IWICComponentInfo_iface))
        as *mut BitmapDecoderInfo;
}

unsafe extern "system" fn BitmapDecoderInfo_QueryInterface(iface: *mut IWICBitmapDecoderInfo, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    TRACE!("(%p,%s,%p)\n", iface, debugstr_guid(iid), ppv);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICComponentInfo), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapCodecInfo), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapDecoderInfo), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).base.IWICComponentInfo_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BitmapDecoderInfo_AddRef(iface: *mut IWICBitmapDecoderInfo) -> ULONG {
    let This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).base.ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    return ref_0;
}
unsafe extern "system" fn BitmapDecoderInfo_Release(iface: *mut IWICBitmapDecoderInfo) -> ULONG {
    let This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    let ref_: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).base.ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_);

    if ref_ == 0 {
        RegCloseKey((*This).classkey);
        free((*This).patterns as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn BitmapDecoderInfo_GetComponentType(
    iface: *mut IWICBitmapDecoderInfo,
    pType: *mut WICComponentType,
) -> HRESULT {
    if pType.is_null() {
        return E_INVALIDARG;
    }
    *pType = WICDecoder;
    return S_OK;
}

unsafe extern "system" fn BitmapDecoderInfo_GetCLSID(iface: *mut IWICBitmapDecoderInfo, pclsid: *mut CLSID) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    if pclsid.is_null() {
        return E_INVALIDARG;
    }

    *pclsid = (*This).base.clsid;
    return S_OK;
}
unsafe extern "system" fn BitmapDecoderInfo_GetSigningStatus(
    iface: *mut IWICBitmapDecoderInfo,
    pStatus: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pStatus);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_GetAuthor(iface: *mut IWICBitmapDecoderInfo, cchAuthor: UINT, wzAuthor: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_2BA9CED99457.as_ptr() as LPCWSTR, cchAuthor, wzAuthor, pcchActual);
}
unsafe extern "system" fn BitmapDecoderInfo_GetVendorGUID(iface: *mut IWICBitmapDecoderInfo, pguidVendor: *mut GUID) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_753E5665A1F7.as_ptr(), pguidVendor);
}
unsafe extern "system" fn BitmapDecoderInfo_GetVersion(iface: *mut IWICBitmapDecoderInfo, cchVersion: UINT, wzVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr(),
        cchVersion, wzVersion, pcchActual);
}
unsafe extern "system" fn BitmapDecoderInfo_GetSpecVersion(iface: *mut IWICBitmapDecoderInfo, cchSpecVersion: UINT, wzSpecVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_ADF01A63350A.as_ptr() as LPCWSTR, cchSpecVersion, wzSpecVersion, pcchActual);
}
unsafe extern "system" fn BitmapDecoderInfo_GetFriendlyName(iface: *mut IWICBitmapDecoderInfo, cchFriendlyName: UINT, wzFriendlyName: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_B5B0A80B585D.as_ptr() as LPCWSTR, cchFriendlyName, wzFriendlyName, pcchActual);
}
unsafe extern "system" fn BitmapDecoderInfo_GetContainerFormat(iface: *mut IWICBitmapDecoderInfo, pguidContainerFormat: *mut GUID) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_89F6F59980FA.as_ptr() as LPCWSTR, pguidContainerFormat);
}

unsafe extern "system" fn BitmapDecoderInfo_GetPixelFormats(iface: *mut IWICBitmapDecoderInfo, cFormats: UINT, pguidPixelFormats: *mut GUID, pcActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    return ComponentInfo_GetGuidList((*This).classkey, RUSTCONV_WSTR_BD071019C92E.as_ptr(), cFormats, pguidPixelFormats, pcActual);
}
unsafe extern "system" fn BitmapDecoderInfo_GetColorManagementVersion(
    iface: *mut IWICBitmapDecoderInfo,
    cchColorManagementVersion: UINT,
    wzColorManagementVersion: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cchColorManagementVersion, wzColorManagementVersion, pcchActual);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_GetDeviceManufacturer(
    iface: *mut IWICBitmapDecoderInfo,
    cchDeviceManufacturer: UINT,
    wzDeviceManufacturer: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cchDeviceManufacturer, wzDeviceManufacturer, pcchActual);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_GetDeviceModels(
    iface: *mut IWICBitmapDecoderInfo,
    cchDeviceModels: UINT,
    wzDeviceModels: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cchDeviceModels, wzDeviceModels, pcchActual);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_GetMimeTypes(
    iface: *mut IWICBitmapDecoderInfo,
    cchMimeTypes: UINT,
    wzMimeTypes: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_41E720ED6CAB.as_ptr(),
        cchMimeTypes, wzMimeTypes, pcchActual);
}
unsafe extern "system" fn BitmapDecoderInfo_GetFileExtensions(
    iface: *mut IWICBitmapDecoderInfo,
    cchFileExtensions: UINT,
    wzFileExtensions: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_998D81698B75.as_ptr() as LPCWSTR,
        cchFileExtensions, wzFileExtensions, pcchActual);
}
unsafe extern "system" fn BitmapDecoderInfo_DoesSupportAnimation(
    iface: *mut IWICBitmapDecoderInfo,
    pfSupportAnimation: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportAnimation);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_DoesSupportChromaKey(
    iface: *mut IWICBitmapDecoderInfo,
    pfSupportChromaKey: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportChromaKey);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_DoesSupportLossless(
    iface: *mut IWICBitmapDecoderInfo,
    pfSupportLossless: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportLossless);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_DoesSupportMultiframe(
    iface: *mut IWICBitmapDecoderInfo,
    pfSupportMultiframe: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportMultiframe);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapDecoderInfo_MatchesMimeType(
    iface: *mut IWICBitmapDecoderInfo,
    wzMimeType: LPCWSTR,
    pfMatches: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%s,%p): stub\n", iface, debugstr_w(wzMimeType), pfMatches);
    E_NOTIMPL
}

unsafe extern "system" fn BitmapDecoderInfo_GetPatterns(
    iface: *mut IWICBitmapDecoderInfo,
    cbSizePatterns: UINT,
    pPatterns: *mut WICBitmapPattern,
    pcPatterns: *mut UINT,
    pcbPatternsActual: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);

    if pcPatterns.is_null() || pcbPatternsActual.is_null() {
        return E_INVALIDARG;
    }

    *pcPatterns = (*This).pattern_count;
    *pcbPatternsActual = (*This).patterns_size;
    if !pPatterns.is_null() {
        if (*This).patterns_size != 0 && cbSizePatterns < (*This).patterns_size {
            return WINCODEC_ERR_INSUFFICIENTBUFFER;
        }
        memcpy(
            pPatterns as *mut core::ffi::c_void,
            (*This).patterns as *const core::ffi::c_void,
            (*This).patterns_size as usize,
        );
    }
    return S_OK;
}

unsafe extern "system" fn BitmapDecoderInfo_MatchesPattern(
    iface: *mut IWICBitmapDecoderInfo,
    pIStream: *mut IStream,
    pfMatches: *mut BOOL,
) -> HRESULT {
    let This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    let mut hr: HRESULT = 0;
    let mut i: UINT = 0;
    let mut pos: ULONG = 0;
    let mut data: *mut BYTE = core::ptr::null_mut();
    let mut datasize: ULONG = 0;
    let mut bytesread: ULONG = 0;
    let mut seekpos: LARGE_INTEGER = core::mem::zeroed();

    'patterns: while i < (*This).pattern_count {
        'body: {
            if datasize < (*(*This).patterns.add(i as usize)).Length {
                free(data as *mut core::ffi::c_void);
                datasize = (*(*This).patterns.add(i as usize)).Length;
                data = malloc((*(*This).patterns.add(i as usize)).Length as usize) as *mut BYTE;
                if data.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'patterns;
                }
            }

            if (*(*This).patterns.add(i as usize)).EndOfStream != 0 {
                seekpos.QuadPart = ((*(*This).patterns.add(i as usize)).Position.QuadPart.wrapping_neg()) as i64;
            } else {
                seekpos.QuadPart = ((*(*This).patterns.add(i as usize)).Position.QuadPart) as i64;
            }
            hr = IStream_Seek(
                pIStream,
                seekpos,
                (if (*(*This).patterns.add(i as usize)).EndOfStream != 0 {
                    STREAM_SEEK_END
                } else {
                    STREAM_SEEK_SET
                }) as DWORD,
                core::ptr::null_mut(),
            );
            if hr == STG_E_INVALIDFUNCTION {
                break 'body; /* before start of stream */
            }
            if (hr) < 0 {
                break 'patterns;
            }

            hr = IStream_Read(
                pIStream,
                data as *mut core::ffi::c_void,
                (*(*This).patterns.add(i as usize)).Length,
                core::ptr::addr_of_mut!(bytesread),
            );
            if hr == S_FALSE
                || (hr == S_OK && bytesread != (*(*This).patterns.add(i as usize)).Length)
            {
                /* past end of stream */
                break 'body;
            }
            if (hr) < 0 {
                break 'patterns;
            }

            pos = 0;
            while pos < (*(*This).patterns.add(i as usize)).Length {
                if (*data.add(pos as usize) & *(*(*This).patterns.add(i as usize)).Mask.add(pos as usize))
                    != *(*(*This).patterns.add(i as usize)).Pattern.add(pos as usize)
                {
                    break;
                }
                pos = pos.wrapping_add(1);
            }
            if pos == (*(*This).patterns.add(i as usize)).Length {
                /* matches pattern */
                hr = S_OK;
                *pfMatches = (TRUE as i32);
                break 'patterns;
            }
        }
        i = i.wrapping_add(1);
    }

    if i == (*This).pattern_count {
        /* does not match any pattern */
        hr = S_OK;
        *pfMatches = (FALSE as i32);
    }

    free(data as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn BitmapDecoderInfo_CreateInstance(
    iface: *mut IWICBitmapDecoderInfo,
    ppIBitmapDecoder: *mut *mut IWICBitmapDecoder,
) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = impl_from_IWICBitmapDecoderInfo(iface);
    WINE_TRACE!("(%p,%p)\n", iface, ppIBitmapDecoder);
    return create_instance(
        &raw mut (*This).base.clsid,
        &raw const IID_IWICBitmapDecoder,
        ppIBitmapDecoder as *mut *mut ::core::ffi::c_void,
    );
}

unsafe extern "C" fn read_bitmap_patterns(info: *mut BitmapDecoderInfo) {
    let mut pattern_count: DWORD = 0 as DWORD;
    let mut patterns_size: UINT = 0 as UINT;
    let mut subkeyname: [WCHAR; 11] = [0; 11];
    let mut res: LONG = 0;
    let mut patternskey: HKEY = core::ptr::null_mut();
    let mut patternkey: HKEY = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut patterns: *mut WICBitmapPattern = core::ptr::null_mut();
    let mut patterns_ptr: *mut BYTE = core::ptr::null_mut();
    let mut length: DWORD = 0;
    let mut valuesize: DWORD = 0;

    res = RegOpenKeyExW(
        (*info).classkey,
        RUSTCONV_WSTR_A08D58E81B85.as_ptr(),
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::addr_of_mut!(patternskey),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        return;
    }

    res = RegQueryInfoKeyW(
        patternskey,
        core::ptr::null_mut::<WCHAR>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(pattern_count),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<_FILETIME>(),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        RegCloseKey(patternskey);
        return;
    }

    patterns_size = (pattern_count as usize).wrapping_mul(core::mem::size_of::<WICBitmapPattern>()) as UINT;
    patterns = malloc(patterns_size as size_t) as *mut WICBitmapPattern;
    if patterns.is_null() {
        RegCloseKey(patternskey);
        return;
    }

    i = 0 as UINT;
    while res == ERROR_SUCCESS as LONG && (i as DWORD) < pattern_count {
        swprintf(
            core::ptr::addr_of_mut!(subkeyname) as *mut wchar_t,
            11 as size_t,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            i,
        );
        res = RegOpenKeyExW(
            patternskey,
            core::ptr::addr_of_mut!(subkeyname) as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            core::ptr::addr_of_mut!(patternkey),
        ) as LONG;
        if res != ERROR_SUCCESS as LONG {
            break;
        }

        valuesize = core::mem::size_of::<ULONG>() as DWORD;
        res = RegGetValueW(
            patternkey,
            core::ptr::null::<WCHAR>(),
            RUSTCONV_WSTR_AE64031E1128.as_ptr(),
            RRF_RT_DWORD as DWORD,
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(length) as PVOID,
            core::ptr::addr_of_mut!(valuesize),
        ) as LONG;
        if res == ERROR_SUCCESS as LONG {
            patterns_size = (patterns_size as DWORD)
                .wrapping_add(length.wrapping_mul(2 as DWORD)) as UINT;
            (*patterns.add(i as usize)).Length = length as ULONG;

            valuesize = core::mem::size_of::<BOOL>() as DWORD;
            res = RegGetValueW(
                patternkey,
                core::ptr::null::<WCHAR>(),
                RUSTCONV_WSTR_EC536E0C52A2.as_ptr(),
                RRF_RT_DWORD as DWORD,
                core::ptr::null_mut::<DWORD>(),
                core::ptr::addr_of_mut!((*patterns.add(i as usize)).EndOfStream) as PVOID,
                core::ptr::addr_of_mut!(valuesize),
            ) as LONG;
            if res != 0 {
                (*patterns.add(i as usize)).EndOfStream = 0 as BOOL;
            }

            (*patterns.add(i as usize)).Position.QuadPart = 0 as ULONGLONG;
            valuesize = core::mem::size_of::<ULARGE_INTEGER>() as DWORD;
            res = RegGetValueW(
                patternkey,
                core::ptr::null::<WCHAR>(),
                RUSTCONV_WSTR_E2A8DA60CADF.as_ptr(),
                (RRF_RT_DWORD | RRF_RT_QWORD) as DWORD,
                core::ptr::null_mut::<DWORD>(),
                core::ptr::addr_of_mut!((*patterns.add(i as usize)).Position) as PVOID,
                core::ptr::addr_of_mut!(valuesize),
            ) as LONG;
        }

        RegCloseKey(patternkey);
        i = i.wrapping_add(1);
    }

    if res != ERROR_SUCCESS as LONG || {
        patterns_ptr = realloc(
            patterns as *mut core::ffi::c_void,
            patterns_size as size_t,
        ) as *mut BYTE;
        patterns_ptr.is_null()
    } {
        free(patterns as *mut core::ffi::c_void);
        RegCloseKey(patternskey);
        return;
    }
    patterns = patterns_ptr as *mut WICBitmapPattern;
    patterns_ptr = patterns_ptr.add((pattern_count as usize).wrapping_mul(core::mem::size_of::<WICBitmapPattern>()));

    i = 0 as UINT;
    while res == ERROR_SUCCESS as LONG && (i as DWORD) < pattern_count {
        swprintf(
            core::ptr::addr_of_mut!(subkeyname) as *mut wchar_t,
            11 as size_t,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            i,
        );
        res = RegOpenKeyExW(
            patternskey,
            core::ptr::addr_of_mut!(subkeyname) as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            core::ptr::addr_of_mut!(patternkey),
        ) as LONG;
        if res != ERROR_SUCCESS as LONG {
            break;
        }

        length = (*patterns.add(i as usize)).Length as DWORD;
        (*patterns.add(i as usize)).Pattern = patterns_ptr;
        valuesize = length;
        res = RegGetValueW(
            patternkey,
            core::ptr::null::<WCHAR>(),
            RUSTCONV_WSTR_9F267E470330.as_ptr(),
            RRF_RT_REG_BINARY as DWORD,
            core::ptr::null_mut::<DWORD>(),
            (*patterns.add(i as usize)).Pattern as PVOID,
            core::ptr::addr_of_mut!(valuesize),
        ) as LONG;
        patterns_ptr = patterns_ptr.add(length as usize);

        if res == ERROR_SUCCESS as LONG {
            (*patterns.add(i as usize)).Mask = patterns_ptr;
            valuesize = length;
            res = RegGetValueW(
                patternkey,
                core::ptr::null::<WCHAR>(),
                RUSTCONV_WSTR_E355DD900A51.as_ptr(),
                RRF_RT_REG_BINARY as DWORD,
                core::ptr::null_mut::<DWORD>(),
                (*patterns.add(i as usize)).Mask as PVOID,
                core::ptr::addr_of_mut!(valuesize),
            ) as LONG;
            patterns_ptr = patterns_ptr.add(length as usize);
        }

        RegCloseKey(patternkey);
        i = i.wrapping_add(1);
    }

    RegCloseKey(patternskey);

    if res != ERROR_SUCCESS as LONG {
        free(patterns as *mut core::ffi::c_void);
        return;
    }

    (*info).pattern_count = pattern_count as UINT;
    (*info).patterns_size = patterns_size;
    (*info).patterns = patterns;
}

unsafe extern "C" fn BitmapDecoderInfo_Constructor(
    mut classkey: HKEY,
    clsid: *const CLSID,
    mut ret: *mut *mut ComponentInfo,
) -> HRESULT {
    let mut This: *mut BitmapDecoderInfo = ::core::ptr::null_mut::<BitmapDecoderInfo>();
    This = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<BitmapDecoderInfo>() as size_t) as _,
    ) as *mut BitmapDecoderInfo;
    if This.is_null() {
        RegCloseKey(classkey);
        return E_OUTOFMEMORY;
    }
    (*This).base.IWICComponentInfo_iface.lpVtbl =
        &raw const BitmapDecoderInfo_Vtbl as *const IWICComponentInfoVtbl;
    (*This).base.ref_ = 1 as LONG;
    (*This).classkey = classkey;
    (*This).base.clsid = *clsid;
    read_bitmap_patterns(This);
    *ret = &raw mut (*This).base;
    return S_OK;
}

unsafe extern "C" fn impl_from_IWICBitmapEncoderInfo(
    iface: *mut IWICBitmapEncoderInfo,
) -> *mut BitmapEncoderInfo {
    return (iface as *mut IWICComponentInfo as *mut u8)
        .wrapping_sub(core::mem::offset_of!(BitmapEncoderInfo, base.IWICComponentInfo_iface))
        as *mut BitmapEncoderInfo;
}

unsafe extern "system" fn BitmapEncoderInfo_QueryInterface(
    iface: *mut IWICBitmapEncoderInfo,
    iid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    TRACE!("(%p,%s,%p)\n", iface, debugstr_guid(iid), ppv);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown, iid) != 0
        || IsEqualIID!(&raw const IID_IWICComponentInfo, iid) != 0
        || IsEqualIID!(&raw const IID_IWICBitmapCodecInfo, iid) != 0
        || IsEqualIID!(&raw const IID_IWICBitmapEncoderInfo, iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).base.IWICComponentInfo_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BitmapEncoderInfo_AddRef(iface: *mut IWICBitmapEncoderInfo) -> ULONG {
    let This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).base.ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn BitmapEncoderInfo_Release(iface: *mut IWICBitmapEncoderInfo) -> ULONG {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).base.ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    if ref_0 == (0 as ULONG) {
        RegCloseKey((*This).classkey);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn BitmapEncoderInfo_GetComponentType(iface: *mut IWICBitmapEncoderInfo, pType: *mut WICComponentType) -> HRESULT {
    if pType.is_null() { return E_INVALIDARG; }
    *pType = WICEncoder;
    return S_OK;
}

unsafe extern "system" fn BitmapEncoderInfo_GetCLSID(
    iface: *mut IWICBitmapEncoderInfo,
    pclsid: *mut CLSID,
) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    WINE_TRACE!("(%p,%p)\n", iface, pclsid);
    if pclsid.is_null() {
        return E_INVALIDARG;
    }
    *pclsid = (*This).base.clsid;
    return S_OK;
}
unsafe extern "system" fn BitmapEncoderInfo_GetSigningStatus(
    iface: *mut IWICBitmapEncoderInfo,
    pStatus: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pStatus);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_GetAuthor(iface: *mut IWICBitmapEncoderInfo, cchAuthor: UINT, wzAuthor: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_2BA9CED99457.as_ptr() as LPCWSTR, cchAuthor, wzAuthor, pcchActual);
}
unsafe extern "system" fn BitmapEncoderInfo_GetVendorGUID(iface: *mut IWICBitmapEncoderInfo, pguidVendor: *mut GUID) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_753E5665A1F7.as_ptr(), pguidVendor);
}
unsafe extern "system" fn BitmapEncoderInfo_GetVersion(iface: *mut IWICBitmapEncoderInfo, cchVersion: UINT, wzVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr(),
        cchVersion, wzVersion, pcchActual);
}
unsafe extern "system" fn BitmapEncoderInfo_GetSpecVersion(iface: *mut IWICBitmapEncoderInfo, cchSpecVersion: UINT, wzSpecVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_ADF01A63350A.as_ptr() as LPCWSTR,
        cchSpecVersion, wzSpecVersion, pcchActual);
}
unsafe extern "system" fn BitmapEncoderInfo_GetFriendlyName(
    mut iface: *mut IWICBitmapEncoderInfo,
    mut cchFriendlyName: UINT,
    mut wzFriendlyName: *mut WCHAR,
    mut pcchActual: *mut UINT,
) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    return ComponentInfo_GetStringValue(
        (*This).classkey,
        RUSTCONV_WSTR_B5B0A80B585D.as_ptr() as LPCWSTR,
        cchFriendlyName,
        wzFriendlyName,
        pcchActual,
    );
}

unsafe extern "system" fn BitmapEncoderInfo_GetContainerFormat(iface: *mut IWICBitmapEncoderInfo, pguidContainerFormat: *mut GUID) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_89F6F59980FA.as_ptr(), pguidContainerFormat);
}

unsafe extern "system" fn BitmapEncoderInfo_GetPixelFormats(
    iface: *mut IWICBitmapEncoderInfo,
    cFormats: UINT,
    pguidPixelFormats: *mut GUID,
    pcActual: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    return ComponentInfo_GetGuidList(
        (*This).classkey,
        RUSTCONV_WSTR_BD071019C92E.as_ptr(),
        cFormats,
        pguidPixelFormats,
        pcActual,
    );
}
unsafe extern "system" fn BitmapEncoderInfo_GetColorManagementVersion(
    iface: *mut IWICBitmapEncoderInfo,
    cchColorManagementVersion: UINT,
    wzColorManagementVersion: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cchColorManagementVersion, wzColorManagementVersion, pcchActual);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_GetDeviceManufacturer(
    iface: *mut IWICBitmapEncoderInfo,
    cchDeviceManufacturer: UINT,
    wzDeviceManufacturer: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cchDeviceManufacturer, wzDeviceManufacturer, pcchActual);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_GetDeviceModels(
    iface: *mut IWICBitmapEncoderInfo,
    cchDeviceModels: UINT,
    wzDeviceModels: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cchDeviceModels, wzDeviceModels, pcchActual);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_GetMimeTypes(
    iface: *mut IWICBitmapEncoderInfo,
    cchMimeTypes: UINT,
    wzMimeTypes: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    return ComponentInfo_GetStringValue(
        (*This).classkey,
        RUSTCONV_WSTR_41E720ED6CAB.as_ptr() as LPCWSTR,
        cchMimeTypes,
        wzMimeTypes,
        pcchActual,
    );
}

unsafe extern "system" fn BitmapEncoderInfo_GetFileExtensions(
    iface: *mut IWICBitmapEncoderInfo,
    cchFileExtensions: UINT,
    wzFileExtensions: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);

    return ComponentInfo_GetStringValue(
        (*This).classkey,
        RUSTCONV_WSTR_998D81698B75.as_ptr(),
        cchFileExtensions,
        wzFileExtensions,
        pcchActual,
    );
}
unsafe extern "system" fn BitmapEncoderInfo_DoesSupportAnimation(
    iface: *mut IWICBitmapEncoderInfo,
    pfSupportAnimation: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportAnimation);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_DoesSupportChromaKey(
    iface: *mut IWICBitmapEncoderInfo,
    pfSupportChromaKey: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportChromaKey);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_DoesSupportLossless(
    iface: *mut IWICBitmapEncoderInfo,
    pfSupportLossless: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportLossless);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_DoesSupportMultiframe(
    iface: *mut IWICBitmapEncoderInfo,
    pfSupportMultiframe: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pfSupportMultiframe);
    E_NOTIMPL
}
unsafe extern "system" fn BitmapEncoderInfo_MatchesMimeType(
    iface: *mut IWICBitmapEncoderInfo,
    wzMimeType: LPCWSTR,
    pfMatches: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%s,%p): stub\n", iface, debugstr_w(wzMimeType), pfMatches);
    E_NOTIMPL
}

unsafe extern "system" fn BitmapEncoderInfo_CreateInstance(
    iface: *mut IWICBitmapEncoderInfo,
    ppIBitmapEncoder: *mut *mut IWICBitmapEncoder,
) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = impl_from_IWICBitmapEncoderInfo(iface);
    WINE_TRACE!("(%p,%p)\n", iface, ppIBitmapEncoder);
    return create_instance(
        core::ptr::addr_of_mut!((*This).base.clsid),
        core::ptr::addr_of!(IID_IWICBitmapEncoder),
        ppIBitmapEncoder as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "C" fn BitmapEncoderInfo_Constructor(mut classkey: HKEY, clsid: *const CLSID, mut ret: *mut *mut ComponentInfo) -> HRESULT {
    let mut This: *mut BitmapEncoderInfo = core::ptr::null_mut::<BitmapEncoderInfo>();
    This = malloc(core::mem::size_of::<BitmapEncoderInfo>() as usize) as *mut BitmapEncoderInfo;
    if This.is_null() {
        RegCloseKey(classkey);
        return E_OUTOFMEMORY;
    }
    (*This).base.IWICComponentInfo_iface.lpVtbl = core::ptr::addr_of!(BitmapEncoderInfo_Vtbl) as *const IWICComponentInfoVtbl;
    (*This).base.ref_ = 1;
    (*This).classkey = classkey;
    (*This).base.clsid = *clsid;

    *ret = core::ptr::addr_of_mut!((*This).base);
    return S_OK;
}

unsafe extern "C" fn impl_from_IWICFormatConverterInfo(
    mut iface: *mut IWICFormatConverterInfo,
) -> *mut FormatConverterInfo {
    return (iface as *mut IWICComponentInfo as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(FormatConverterInfo, base.IWICComponentInfo_iface) as ULONG_PTR,
    ) as *mut FormatConverterInfo;
}
unsafe extern "system" fn FormatConverterInfo_QueryInterface(iface: *mut IWICFormatConverterInfo, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown) as *const GUID, iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICComponentInfo) as *const GUID, iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICFormatConverterInfo) as *const GUID, iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).base.IWICComponentInfo_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn FormatConverterInfo_AddRef(iface: *mut IWICFormatConverterInfo) -> ULONG {
    let This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).base.ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn FormatConverterInfo_Release(iface: *mut IWICFormatConverterInfo) -> ULONG {
    let This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).base.ref_) as *mut i32,
    ) as ULONG;

    if ref_0 == 0 {
        RegCloseKey((*This).classkey);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn FormatConverterInfo_GetComponentType(iface: *mut IWICFormatConverterInfo, pType: *mut WICComponentType) -> HRESULT {
    if pType.is_null() { return E_INVALIDARG; }
    *pType = WICPixelFormatConverter;
    return S_OK;
}

unsafe extern "system" fn FormatConverterInfo_GetCLSID(iface: *mut IWICFormatConverterInfo, pclsid: *mut CLSID) -> HRESULT {
    let This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    if pclsid.is_null() {
        return E_INVALIDARG;
    }

    *pclsid = (*This).base.clsid;
    return S_OK;
}
unsafe extern "system" fn FormatConverterInfo_GetSigningStatus(
    iface: *mut IWICFormatConverterInfo,
    pStatus: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, pStatus);
    E_NOTIMPL
}
unsafe extern "system" fn FormatConverterInfo_GetAuthor(iface: *mut IWICFormatConverterInfo, cchAuthor: UINT, wzAuthor: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_2BA9CED99457.as_ptr() as LPCWSTR, cchAuthor, wzAuthor, pcchActual);
}
unsafe extern "system" fn FormatConverterInfo_GetVendorGUID(iface: *mut IWICFormatConverterInfo, pguidVendor: *mut GUID) -> HRESULT {
    let mut This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_753E5665A1F7.as_ptr() as LPCWSTR, pguidVendor);
}
unsafe extern "system" fn FormatConverterInfo_GetVersion(iface: *mut IWICFormatConverterInfo, cchVersion: UINT, wzVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr() as LPCWSTR,
        cchVersion, wzVersion, pcchActual);
}

unsafe extern "system" fn FormatConverterInfo_GetSpecVersion(
    iface: *mut IWICFormatConverterInfo,
    cchSpecVersion: UINT,
    wzSpecVersion: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    let This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);
    WINE_TRACE!("(%p,%u,%p,%p)\n", iface, cchSpecVersion, wzSpecVersion, pcchActual);
    return ComponentInfo_GetStringValue(
        (*This).classkey,
        RUSTCONV_WSTR_ADF01A63350A.as_ptr(),
        cchSpecVersion,
        wzSpecVersion,
        pcchActual,
    );
}

unsafe extern "system" fn FormatConverterInfo_GetFriendlyName(iface: *mut IWICFormatConverterInfo, cchFriendlyName: UINT, wzFriendlyName: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_B5B0A80B585D.as_ptr() as LPCWSTR,
        cchFriendlyName, wzFriendlyName, pcchActual);
}
unsafe extern "system" fn FormatConverterInfo_GetPixelFormats(
    iface: *mut IWICFormatConverterInfo,
    cFormats: UINT,
    pguidPixelFormats: *mut GUID,
    pcActual: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, cFormats, pguidPixelFormats, pcActual);
    E_NOTIMPL
}

unsafe extern "system" fn FormatConverterInfo_CreateInstance(
    iface: *mut IWICFormatConverterInfo,
    ppIFormatConverter: *mut *mut IWICFormatConverter,
) -> HRESULT {
    let This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);

    return create_instance(
        core::ptr::addr_of_mut!((*This).base.clsid),
        core::ptr::addr_of!(IID_IWICFormatConverter),
        ppIFormatConverter as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "C" fn ConverterSupportsFormat(iface: *mut IWICFormatConverterInfo, formatguid: *const WCHAR) -> BOOL {
    let mut res: LONG;
    let mut This: *mut FormatConverterInfo = impl_from_IWICFormatConverterInfo(iface);
    let mut formats_key: HKEY = core::ptr::null_mut();
    let mut guid_key: HKEY = core::ptr::null_mut();

    /* Avoid testing using IWICFormatConverter_GetPixelFormats because that
        would be O(n). A registry test should do better. */

    res = RegOpenKeyExW(
        (*This).classkey,
        RUSTCONV_WSTR_214B80F3C4A3.as_ptr(),
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut formats_key,
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        return FALSE as BOOL;
    }

    res = RegOpenKeyExW(
        formats_key,
        formatguid as LPCWSTR,
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut guid_key,
    ) as LONG;
    if res == ERROR_SUCCESS as LONG {
        RegCloseKey(guid_key);
    }

    RegCloseKey(formats_key);

    return (res == ERROR_SUCCESS as LONG) as BOOL;
}

unsafe extern "C" fn FormatConverterInfo_Constructor(mut classkey: HKEY, clsid: *const CLSID, ret: *mut *mut ComponentInfo) -> HRESULT {
    let mut This: *mut FormatConverterInfo = core::ptr::null_mut::<FormatConverterInfo>();
    This = malloc(core::mem::size_of::<FormatConverterInfo>() as usize) as *mut FormatConverterInfo;
    if This.is_null() {
        RegCloseKey(classkey);
        return E_OUTOFMEMORY;
    }

    (*This).base.IWICComponentInfo_iface.lpVtbl = core::ptr::addr_of!(FormatConverterInfo_Vtbl) as *const IWICComponentInfoVtbl;
    (*This).base.ref_ = 1;
    (*This).classkey = classkey;
    (*This).base.clsid = *clsid;

    *ret = core::ptr::addr_of_mut!((*This).base);
    return S_OK;
}

unsafe extern "C" fn impl_from_IWICPixelFormatInfo2(iface: *mut IWICPixelFormatInfo2) -> *mut PixelFormatInfo {
    return (iface as *mut IWICComponentInfo as usize)
        .wrapping_sub(core::mem::offset_of!(PixelFormatInfo, base.IWICComponentInfo_iface))
        as *mut PixelFormatInfo;
}

unsafe extern "system" fn PixelFormatInfo_QueryInterface(iface: *mut IWICPixelFormatInfo2, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICComponentInfo), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICPixelFormatInfo), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICPixelFormatInfo2), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).base.IWICComponentInfo_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn PixelFormatInfo_AddRef(iface: *mut IWICPixelFormatInfo2) -> ULONG {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).base.ref_) as *mut i32) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn PixelFormatInfo_Release(iface: *mut IWICPixelFormatInfo2) -> ULONG {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);
    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).base.ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if ref_0 == 0 {
        RegCloseKey((*This).classkey);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn PixelFormatInfo_GetComponentType(iface: *mut IWICPixelFormatInfo2, pType: *mut WICComponentType) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, pType);
    if pType.is_null() {
        return E_INVALIDARG;
    }
    *pType = WICPixelFormat;
    return S_OK;
}

unsafe extern "system" fn PixelFormatInfo_GetCLSID(
    iface: *mut IWICPixelFormatInfo2,
    pclsid: *mut CLSID,
) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    if pclsid.is_null() {
        return E_INVALIDARG;
    }

    *pclsid = (*This).base.clsid;
    return S_OK;
}

unsafe extern "system" fn PixelFormatInfo_GetSigningStatus(iface: *mut IWICPixelFormatInfo2, pStatus: *mut DWORD) -> HRESULT {
    if pStatus.is_null() {
        return E_INVALIDARG;
    }

    /* Pixel formats don't require code, so they are considered signed. */
    *pStatus = WICComponentSigned;

    return S_OK;
}
unsafe extern "system" fn PixelFormatInfo_GetAuthor(iface: *mut IWICPixelFormatInfo2, cchAuthor: UINT, wzAuthor: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_2BA9CED99457.as_ptr(), cchAuthor, wzAuthor, pcchActual);
}
unsafe extern "system" fn PixelFormatInfo_GetVendorGUID(iface: *mut IWICPixelFormatInfo2, pguidVendor: *mut GUID) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_753E5665A1F7.as_ptr() as LPCWSTR, pguidVendor);
}
unsafe extern "system" fn PixelFormatInfo_GetVersion(
    iface: *mut IWICPixelFormatInfo2,
    cchVersion: UINT,
    wzVersion: *mut WCHAR,
    pcchActual: *mut UINT,
) -> HRESULT {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetStringValue(
        (*This).classkey,
        RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr(),
        cchVersion,
        wzVersion,
        pcchActual,
    );
}

unsafe extern "system" fn PixelFormatInfo_GetSpecVersion(iface: *mut IWICPixelFormatInfo2, cchSpecVersion: UINT, wzSpecVersion: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_ADF01A63350A.as_ptr() as LPCWSTR,
        cchSpecVersion, wzSpecVersion, pcchActual);
}

unsafe extern "system" fn PixelFormatInfo_GetFriendlyName(iface: *mut IWICPixelFormatInfo2, cchFriendlyName: UINT, wzFriendlyName: *mut WCHAR, pcchActual: *mut UINT) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_B5B0A80B585D.as_ptr() as LPCWSTR, cchFriendlyName, wzFriendlyName, pcchActual);
}

unsafe extern "system" fn PixelFormatInfo_GetFormatGUID(
    iface: *mut IWICPixelFormatInfo2,
    pFormat: *mut GUID,
) -> HRESULT {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    if pFormat.is_null() {
        return E_INVALIDARG;
    }

    *pFormat = (*This).base.clsid;
    return S_OK;
}
unsafe extern "system" fn PixelFormatInfo_GetColorContext(
    iface: *mut IWICPixelFormatInfo2,
    ppIColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, ppIColorContext);
    E_NOTIMPL
}

unsafe extern "system" fn PixelFormatInfo_GetBitsPerPixel(iface: *mut IWICPixelFormatInfo2, puiBitsPerPixel: *mut UINT) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetUINTValue((*This).classkey, RUSTCONV_WSTR_09173FC893AA.as_ptr() as LPCWSTR, puiBitsPerPixel as *mut core::ffi::c_void);
}

unsafe extern "system" fn PixelFormatInfo_GetChannelCount(iface: *mut IWICPixelFormatInfo2, puiChannelCount: *mut UINT) -> HRESULT {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetUINTValue((*This).classkey, RUSTCONV_WSTR_40E6CCF1D356.as_ptr(), puiChannelCount as *mut core::ffi::c_void);
}

unsafe extern "system" fn PixelFormatInfo_GetChannelMask(
    iface: *mut IWICPixelFormatInfo2,
    uiChannelIndex: UINT,
    cbMaskBuffer: UINT,
    pbMaskBuffer: *mut BYTE,
    pcbActual: *mut UINT,
) -> HRESULT {
    let This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);
    let mut channel_count: UINT = 0;
    let mut hr: HRESULT;
    let mut ret: LONG;
    let mut valuename: [WCHAR; 11] = [0; 11];
    let mut cbData: DWORD;

    WINE_TRACE!("(%p,%u,%u,%p,%p)\n", iface, uiChannelIndex, cbMaskBuffer, pbMaskBuffer, pcbActual);

    if pcbActual.is_null() {
        return E_INVALIDARG;
    }

    hr = PixelFormatInfo_GetChannelCount(iface, &raw mut channel_count);

    if (hr >= 0) && uiChannelIndex >= channel_count {
        hr = E_INVALIDARG;
    }

    if hr >= 0 {
        swprintf(
            &raw mut valuename as *mut wchar_t,
            11 as size_t,
            RUSTCONV_WSTR_69A283E639E4.as_ptr() as *const wchar_t,
            uiChannelIndex,
        );

        cbData = cbMaskBuffer as DWORD;

        ret = RegGetValueW(
            (*This).classkey,
            RUSTCONV_WSTR_7DDB53605675.as_ptr() as LPCWSTR,
            &raw mut valuename as *mut WCHAR as LPCWSTR,
            RRF_RT_REG_BINARY as DWORD,
            ::core::ptr::null_mut::<DWORD>(),
            pbMaskBuffer as PVOID,
            &raw mut cbData,
        ) as LONG;

        if ret == ERROR_SUCCESS as LONG || ret == ERROR_MORE_DATA as LONG {
            *pcbActual = cbData as UINT;
        }

        if ret == ERROR_MORE_DATA as LONG {
            hr = E_INVALIDARG;
        } else {
            hr = HRESULT_FROM_WIN32!(ret);
        }
    }

    return hr;
}
unsafe extern "system" fn PixelFormatInfo_SupportsTransparency(iface: *mut IWICPixelFormatInfo2, pfSupportsTransparency: *mut BOOL) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetUINTValue((*This).classkey, RUSTCONV_WSTR_BB264048C82E.as_ptr() as LPCWSTR, pfSupportsTransparency as *mut core::ffi::c_void);
}

unsafe extern "system" fn PixelFormatInfo_GetNumericRepresentation(
    iface: *mut IWICPixelFormatInfo2,
    pNumericRepresentation: *mut WICPixelFormatNumericRepresentation,
) -> HRESULT {
    let mut This: *mut PixelFormatInfo = impl_from_IWICPixelFormatInfo2(iface);

    return ComponentInfo_GetUINTValue((*This).classkey, RUSTCONV_WSTR_ED61CBDC3272.as_ptr() as LPCWSTR, pNumericRepresentation as *mut core::ffi::c_void);
}

unsafe extern "C" fn PixelFormatInfo_Constructor(
    mut classkey: HKEY,
    clsid: *const CLSID,
    mut ret: *mut *mut ComponentInfo,
) -> HRESULT {
    let mut This: *mut PixelFormatInfo = core::ptr::null_mut::<PixelFormatInfo>();
    This = malloc(core::mem::size_of::<PixelFormatInfo>() as size_t) as *mut PixelFormatInfo;
    if This.is_null() {
        RegCloseKey(classkey);
        return E_OUTOFMEMORY;
    }
    (*This).base.IWICComponentInfo_iface.lpVtbl =
        core::ptr::addr_of!(PixelFormatInfo_Vtbl) as *const IWICComponentInfoVtbl;
    (*This).base.ref_ = 1;
    (*This).classkey = classkey;
    (*This).base.clsid = *clsid;

    *ret = core::ptr::addr_of_mut!((*This).base);
    return S_OK;
}

unsafe extern "C" fn get_metadata_container(info: *mut MetadataReaderInfo, guid: *const GUID) -> *mut metadata_container {
    let mut i: u32;
    i = 0;
    while i < (*info).container_count {
        if IsEqualGUID!((*info).container_formats.add(i as usize), guid) != false {
            return (*info).containers.add(i as usize);
        }
        i += 1;
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn impl_from_IWICMetadataReaderInfo(
    iface: *mut IWICMetadataReaderInfo,
) -> *mut MetadataReaderInfo {
    return CONTAINING_RECORD!(
        iface as *mut IWICComponentInfo,
        MetadataReaderInfo,
        base.IWICComponentInfo_iface,
    );
}

unsafe extern "system" fn MetadataReaderInfo_QueryInterface(
    iface: *mut IWICMetadataReaderInfo,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    TRACE!("(%p,%s,%p)\n", iface, debugstr_guid(riid as *const GUID), ppv);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(&raw const IID_IUnknown as *const IID, riid) != 0
        || IsEqualIID!(&raw const IID_IWICComponentInfo as *const IID, riid) != 0
        || IsEqualIID!(&raw const IID_IWICMetadataHandlerInfo as *const IID, riid) != 0
        || IsEqualIID!(&raw const IID_IWICMetadataReaderInfo as *const IID, riid) != 0
    {
        *ppv = &raw mut (*This).base.IWICComponentInfo_iface as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn MetadataReaderInfo_AddRef(iface: *mut IWICMetadataReaderInfo) -> ULONG {
    let This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).base.ref_) as *mut core::ffi::c_long) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn MetadataReaderInfo_Release(iface: *mut IWICMetadataReaderInfo) -> ULONG {
    let This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).base.ref_) as *mut i32) as ULONG;

    if ref_ == 0 {
        let mut i: u32;
        RegCloseKey((*This).classkey);
        i = 0;
        while i < (*This).container_count {
            free((*(*This).containers.offset(i as isize)).patterns as *mut core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free((*This).containers as *mut core::ffi::c_void);
        free((*This).container_formats as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }
    return ref_;
}

unsafe extern "system" fn MetadataReaderInfo_GetComponentType(
    iface: *mut IWICMetadataReaderInfo,
    type_: *mut WICComponentType,
) -> HRESULT {
    if type_.is_null() {
        return E_INVALIDARG;
    }
    *type_ = 0x8; // WICMetadataReader
    return S_OK;
}

unsafe extern "system" fn MetadataReaderInfo_GetCLSID(
    iface: *mut IWICMetadataReaderInfo,
    clsid: *mut CLSID,
) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    if clsid.is_null() {
        return E_INVALIDARG;
    }
    *clsid = (*This).base.clsid;
    return S_OK;
}
unsafe extern "system" fn MetadataReaderInfo_GetSigningStatus(
    iface: *mut IWICMetadataReaderInfo,
    status: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, status);
    E_NOTIMPL
}

unsafe extern "system" fn MetadataReaderInfo_GetAuthor(iface: *mut IWICMetadataReaderInfo, length: UINT, author: *mut WCHAR, actual_length: *mut UINT) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_2BA9CED99457.as_ptr() as LPCWSTR, length, author, actual_length);
}
unsafe extern "system" fn MetadataReaderInfo_GetVendorGUID(iface: *mut IWICMetadataReaderInfo, vendor: *mut GUID) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_753E5665A1F7.as_ptr() as LPCWSTR, vendor);
}
unsafe extern "system" fn MetadataReaderInfo_GetVersion(iface: *mut IWICMetadataReaderInfo, length: UINT, version: *mut WCHAR, actual_length: *mut UINT) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr() as LPCWSTR, length, version, actual_length);
}

unsafe extern "system" fn MetadataReaderInfo_GetSpecVersion(iface: *mut IWICMetadataReaderInfo, length: UINT, version: *mut WCHAR, actual_length: *mut UINT) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_ADF01A63350A.as_ptr() as LPCWSTR,
        length, version, actual_length);
}
unsafe extern "system" fn MetadataReaderInfo_GetFriendlyName(
    iface: *mut IWICMetadataReaderInfo,
    length: UINT,
    name: *mut WCHAR,
    actual_length: *mut UINT,
) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    return ComponentInfo_GetStringValue((*This).classkey, RUSTCONV_WSTR_B5B0A80B585D.as_ptr() as LPCWSTR,
                                        length, name, actual_length);
}

unsafe extern "system" fn MetadataReaderInfo_GetMetadataFormat(iface: *mut IWICMetadataReaderInfo, format: *mut GUID) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    return ComponentInfo_GetGUIDValue((*This).classkey, RUSTCONV_WSTR_A1687C502034.as_ptr() as LPCWSTR, format);
}

unsafe extern "system" fn MetadataReaderInfo_GetContainerFormats(
    iface: *mut IWICMetadataReaderInfo,
    length: UINT,
    formats: *mut GUID,
    actual_length: *mut UINT,
) -> HRESULT {
    let This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);

    if actual_length.is_null() {
        return E_INVALIDARG;
    }

    *actual_length = (*This).container_count;
    if !formats.is_null() {
        if (*This).container_count != 0 && length < (*This).container_count {
            return WINCODEC_ERR_INSUFFICIENTBUFFER;
        }
        memcpy(
            formats as *mut core::ffi::c_void,
            (*This).container_formats as *const core::ffi::c_void,
            ((*This).container_count as usize).wrapping_mul(core::mem::size_of::<GUID>()),
        );
    }
    return S_OK;
}
unsafe extern "system" fn MetadataReaderInfo_GetDeviceManufacturer(
    iface: *mut IWICMetadataReaderInfo,
    length: UINT,
    manufacturer: *mut WCHAR,
    actual_length: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, length, manufacturer, actual_length);
    E_NOTIMPL
}
unsafe extern "system" fn MetadataReaderInfo_GetDeviceModels(
    iface: *mut IWICMetadataReaderInfo,
    length: UINT,
    models: *mut WCHAR,
    actual_length: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub\n", iface, length, models, actual_length);
    E_NOTIMPL
}

unsafe extern "system" fn MetadataReaderInfo_DoesRequireFullStream(iface: *mut IWICMetadataReaderInfo, param: *mut BOOL) -> HRESULT {
    let This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    return ComponentInfo_GetUINTValue((*This).classkey, RUSTCONV_WSTR_3A991682E5DB.as_ptr() as LPCWSTR, param as *mut core::ffi::c_void);
}

unsafe extern "system" fn MetadataReaderInfo_DoesSupportPadding(iface: *mut IWICMetadataReaderInfo, param: *mut BOOL) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    return ComponentInfo_GetUINTValue((*This).classkey, RUSTCONV_WSTR_ED561120CBD7.as_ptr() as LPCWSTR, param as *mut core::ffi::c_void);
}
unsafe extern "system" fn MetadataReaderInfo_DoesRequireFixedSize(
    iface: *mut IWICMetadataReaderInfo,
    param: *mut BOOL,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, param);
    E_NOTIMPL
}

unsafe extern "system" fn MetadataReaderInfo_GetPatterns(
    mut iface: *mut IWICMetadataReaderInfo,
    container_guid: *const GUID,
    mut length: UINT,
    mut patterns: *mut WICMetadataPattern,
    mut count: *mut UINT,
    mut actual_length: *mut UINT,
) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    let mut container: *mut metadata_container = ::core::ptr::null_mut::<metadata_container>();
    WINE_TRACE!("(%p,%s,%u,%p,%p,%p)\n", iface, debugstr_guid(container_guid as *const _GUID), length, patterns, count, actual_length);
    if actual_length.is_null() || container_guid.is_null() {
        return E_INVALIDARG;
    }
    container = get_metadata_container(This, container_guid);
    if container.is_null() {
        return WINCODEC_ERR_COMPONENTNOTFOUND;
    }
    *count = (*container).pattern_count;
    *actual_length = (*container).patterns_size;
    if !patterns.is_null() {
        if (*container).patterns_size != 0 && length < (*container).patterns_size {
            return WINCODEC_ERR_INSUFFICIENTBUFFER;
        }
        memcpy(
            patterns as *mut ::core::ffi::c_void,
            (*container).patterns as *const ::core::ffi::c_void,
            (*container).patterns_size as size_t,
        );
    }
    return S_OK;
}

unsafe extern "system" fn MetadataReaderInfo_MatchesPattern(
    iface: *mut IWICMetadataReaderInfo,
    container_guid: REFGUID,
    stream: *mut IStream,
    matches: *mut BOOL,
) -> HRESULT {
    let This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    let mut container: *mut metadata_container;
    let mut hr: HRESULT = 0;
    let mut datasize: ULONG = 0;
    let mut data: *mut BYTE = core::ptr::null_mut();
    let mut bytesread: ULONG = 0;
    let mut i: UINT = 0;
    let mut seekpos: LARGE_INTEGER = core::mem::zeroed();
    let mut pos: ULONG = 0;

    container = get_metadata_container(This, container_guid);
    if container.is_null() {
        return WINCODEC_ERR_COMPONENTNOTFOUND;
    }

    i = 0;
    while i < (*container).pattern_count {
        if datasize < (*(*container).patterns.add(i as usize)).Length {
            free(data as *mut core::ffi::c_void);
            datasize = (*(*container).patterns.add(i as usize)).Length;
            data = malloc((*(*container).patterns.add(i as usize)).Length as size_t) as *mut BYTE;
            if data.is_null() {
                hr = E_OUTOFMEMORY;
                break;
            }
        }

        seekpos.QuadPart = ((*(*container).patterns.add(i as usize)).Position.QuadPart) as i64;
        hr = IStream_Seek(
            stream,
            seekpos,
            STREAM_SEEK_SET,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break;
        }

        hr = IStream_Read(
            stream,
            data as *mut core::ffi::c_void,
            (*(*container).patterns.add(i as usize)).Length,
            core::ptr::addr_of_mut!(bytesread),
        );
        if !(hr == S_FALSE
            || (hr == S_OK
                && bytesread != (*(*container).patterns.add(i as usize)).Length))
        {
            if hr < 0 {
                break;
            }

            pos = 0;
            while pos < (*(*container).patterns.add(i as usize)).Length {
                if (*data.add(pos as usize) as i32
                    & *(*(*container).patterns.add(i as usize)).Mask.add(pos as usize) as i32)
                    != *(*(*container).patterns.add(i as usize)).Pattern.add(pos as usize) as i32
                {
                    break;
                }
                pos = pos.wrapping_add(1);
            }
            if pos == (*(*container).patterns.add(i as usize)).Length {
                hr = S_OK;
                *matches = (TRUE as i32);
                break;
            }
        }
        i = i.wrapping_add(1);
    }

    if i == (*container).pattern_count {
        hr = S_OK;
        *matches = (FALSE as i32);
    }

    free(data as *mut core::ffi::c_void);

    return hr;
}

unsafe extern "system" fn MetadataReaderInfo_CreateInstance(iface: *mut IWICMetadataReaderInfo, reader: *mut *mut IWICMetadataReader) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = impl_from_IWICMetadataReaderInfo(iface);
    WINE_TRACE!("(%p,%p)\n", iface, reader);
    return create_instance(
        core::ptr::addr_of_mut!((*This).base.clsid),
        core::ptr::addr_of!(IID_IWICMetadataReader),
        reader as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "C" fn read_metadata_patterns(
    info: *mut MetadataReaderInfo,
    container_guid: *mut GUID,
    container: *mut metadata_container,
) {
    let mut pattern_count: DWORD = 0 as DWORD;
    let mut patterns_size: UINT = 0 as UINT;
    let mut subkeyname: [WCHAR; 11] = [0; 11];
    let mut guidkeyname: [WCHAR; 39] = [0; 39];
    let mut res: LONG = 0;
    let mut containers_key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut guid_key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut patternkey: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut i: UINT = 0;
    let mut patterns: *mut WICMetadataPattern = core::ptr::null_mut::<WICMetadataPattern>();
    let mut patterns_ptr: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut length: DWORD = 0;
    let mut valuesize: DWORD = 0;

    res = RegOpenKeyExW(
        (*info).classkey,
        RUSTCONV_WSTR_462A20427F04.as_ptr(),
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut containers_key,
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        return;
    }

    StringFromGUID2(
        container_guid,
        &raw mut guidkeyname as LPOLESTR,
        39 as INT,
    );
    res = RegOpenKeyExW(
        containers_key,
        &raw mut guidkeyname as *mut WCHAR as LPCWSTR,
        0 as DWORD,
        KEY_READ as REGSAM,
        &raw mut guid_key,
    ) as LONG;
    RegCloseKey(containers_key);
    if res != ERROR_SUCCESS as LONG {
        return;
    }

    res = RegQueryInfoKeyW(
        guid_key,
        core::ptr::null_mut::<WCHAR>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        &raw mut pattern_count,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::null_mut::<_FILETIME>(),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        RegCloseKey(guid_key);
        return;
    }

    patterns_size = (pattern_count as usize)
        .wrapping_mul(core::mem::size_of::<WICMetadataPattern>() as usize) as UINT;
    patterns = malloc(patterns_size as size_t) as *mut WICMetadataPattern;
    if patterns.is_null() {
        RegCloseKey(guid_key);
        return;
    }

    i = 0 as UINT;
    while res == ERROR_SUCCESS as LONG && (i as DWORD) < pattern_count {
        swprintf(
            &raw mut subkeyname as *mut wchar_t,
            11 as size_t,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            i,
        );
        res = RegOpenKeyExW(
            guid_key,
            &raw mut subkeyname as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            &raw mut patternkey,
        ) as LONG;
        if res != ERROR_SUCCESS as LONG {
            break;
        }

        res = RegGetValueW(
            patternkey,
            core::ptr::null::<WCHAR>(),
            RUSTCONV_WSTR_9F267E470330.as_ptr(),
            RRF_RT_REG_BINARY as DWORD,
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<BYTE>() as PVOID,
            &raw mut length,
        ) as LONG;
        if res == ERROR_SUCCESS as LONG {
            patterns_size = (patterns_size as DWORD)
                .wrapping_add(length.wrapping_mul(2 as DWORD))
                as UINT;
            (*patterns.add(i as usize)).Length = length as ULONG;

            valuesize = core::mem::size_of::<DWORD64>() as DWORD;
            res = RegGetValueW(
                patternkey,
                core::ptr::null::<WCHAR>(),
                RUSTCONV_WSTR_B24295EEB75C.as_ptr(),
                (RRF_RT_DWORD | RRF_RT_QWORD) as DWORD,
                core::ptr::null_mut::<DWORD>(),
                &raw mut (*patterns.add(i as usize)).DataOffset as PVOID,
                &raw mut valuesize,
            ) as LONG;
            if res != 0 {
                (*patterns.add(i as usize)).DataOffset.QuadPart =
                    0 as ULONGLONG;
            }

            (*patterns.add(i as usize)).Position.QuadPart = 0 as ULONGLONG;
            valuesize = core::mem::size_of::<DWORD64>() as DWORD;
            res = RegGetValueW(
                patternkey,
                core::ptr::null::<WCHAR>(),
                RUSTCONV_WSTR_E2A8DA60CADF.as_ptr(),
                (RRF_RT_DWORD | RRF_RT_QWORD) as DWORD,
                core::ptr::null_mut::<DWORD>(),
                &raw mut (*patterns.add(i as usize)).Position as PVOID,
                &raw mut valuesize,
            ) as LONG;
        }

        RegCloseKey(patternkey);
        i = i.wrapping_add(1);
    }

    if res != ERROR_SUCCESS as LONG || {
        patterns_ptr = realloc(
            patterns as *mut core::ffi::c_void,
            patterns_size as size_t,
        ) as *mut BYTE;
        patterns_ptr.is_null()
    } {
        free(patterns as *mut core::ffi::c_void);
        RegCloseKey(guid_key);
        return;
    }
    patterns = patterns_ptr as *mut WICMetadataPattern;
    patterns_ptr = patterns_ptr.add(
        (pattern_count as usize).wrapping_mul(core::mem::size_of::<WICMetadataPattern>() as usize),
    );

    i = 0 as UINT;
    while res == ERROR_SUCCESS as LONG && (i as DWORD) < pattern_count {
        swprintf(
            &raw mut subkeyname as *mut wchar_t,
            11 as size_t,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            i,
        );
        res = RegOpenKeyExW(
            guid_key,
            &raw mut subkeyname as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            &raw mut patternkey,
        ) as LONG;
        if res != ERROR_SUCCESS as LONG {
            break;
        }

        length = (*patterns.add(i as usize)).Length as DWORD;
        (*patterns.add(i as usize)).Pattern = patterns_ptr;
        valuesize = length;
        res = RegGetValueW(
            patternkey,
            core::ptr::null::<WCHAR>(),
            RUSTCONV_WSTR_9F267E470330.as_ptr(),
            RRF_RT_REG_BINARY as DWORD,
            core::ptr::null_mut::<DWORD>(),
            (*patterns.add(i as usize)).Pattern as PVOID,
            &raw mut valuesize,
        ) as LONG;
        patterns_ptr = patterns_ptr.offset(length as isize);

        if res == ERROR_SUCCESS as LONG {
            (*patterns.add(i as usize)).Mask = patterns_ptr;
            valuesize = length;
            res = RegGetValueW(
                patternkey,
                core::ptr::null::<WCHAR>(),
                RUSTCONV_WSTR_E355DD900A51.as_ptr(),
                RRF_RT_REG_BINARY as DWORD,
                core::ptr::null_mut::<DWORD>(),
                (*patterns.add(i as usize)).Mask as PVOID,
                &raw mut valuesize,
            ) as LONG;
            patterns_ptr = patterns_ptr.offset(length as isize);
        }

        RegCloseKey(patternkey);
        i = i.wrapping_add(1);
    }

    RegCloseKey(guid_key);

    if res != ERROR_SUCCESS as LONG {
        free(patterns as *mut core::ffi::c_void);
        return;
    }

    (*container).pattern_count = pattern_count as UINT;
    (*container).patterns_size = patterns_size;
    (*container).patterns = patterns;
}

unsafe extern "C" fn read_metadata_info(info: *mut MetadataReaderInfo) -> BOOL {
    let mut format_count: UINT = 0;
    let mut formats: *mut GUID = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = ComponentInfo_GetGuidList((*info).classkey, RUSTCONV_WSTR_462A20427F04.as_ptr(), 0, core::ptr::null_mut(), &raw mut format_count);
    if hr < 0 { return (TRUE) as BOOL; }

    formats = calloc((format_count as size_t) as _, (core::mem::size_of::<GUID>() as size_t) as _) as *mut GUID;
    if formats.is_null() { return (FALSE) as BOOL; }

    hr = ComponentInfo_GetGuidList((*info).classkey, RUSTCONV_WSTR_462A20427F04.as_ptr(), format_count, formats, &raw mut format_count);
    if hr < 0
    {
        free(formats as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    (*info).container_formats = formats;
    (*info).container_count = format_count;

    if format_count != 0
    {
        let mut i: UINT = 0;

        (*info).containers = calloc((format_count as size_t) as _, (core::mem::size_of::<metadata_container>() as size_t) as _) as *mut metadata_container;
        if (*info).containers.is_null() { return (FALSE) as BOOL; }

        while i < format_count
        {
            read_metadata_patterns(info, (*info).container_formats.offset(i as isize), (*info).containers.offset(i as isize));
            i = i.wrapping_add(1);
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn MetadataReaderInfo_Constructor(classkey: HKEY, clsid: *const CLSID, info: *mut *mut ComponentInfo) -> HRESULT {
    let mut This: *mut MetadataReaderInfo = core::ptr::null_mut::<MetadataReaderInfo>();

    This = calloc(1, (core::mem::size_of::<MetadataReaderInfo>() as usize) as _) as *mut MetadataReaderInfo;
    if This.is_null() {
        RegCloseKey(classkey);
        return E_OUTOFMEMORY;
    }

    (*This).base.IWICComponentInfo_iface.lpVtbl = core::ptr::addr_of!(MetadataReaderInfo_Vtbl) as *const IWICComponentInfoVtbl;
    (*This).base.ref_ = 1;
    (*This).classkey = classkey;
    (*This).base.clsid = *clsid;

    if read_metadata_info(This) == 0 {
        IWICComponentInfo_Release(core::ptr::addr_of_mut!((*This).base.IWICComponentInfo_iface));
        return WINCODEC_ERR_COMPONENTNOTFOUND;
    }

    *info = core::ptr::addr_of_mut!((*This).base);
    return S_OK;
}

unsafe extern "C" fn ComponentInfo_Compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let info: *mut ComponentInfo = (entry as *mut u8).sub(core::mem::offset_of!(ComponentInfo, entry)) as *mut ComponentInfo;
    return memcmp(key, core::ptr::addr_of!((*info).clsid) as *const core::ffi::c_void, core::mem::size_of::<CLSID>());
}
#[no_mangle]
pub unsafe extern "C" fn CreateComponentInfo(clsid: *const CLSID, ppIInfo: *mut *mut IWICComponentInfo) -> HRESULT {
    let mut cache_entry: *mut wine_rb_entry = core::ptr::null_mut();
    let mut info: *mut ComponentInfo = core::ptr::null_mut();
    let mut clsidkey: HKEY = core::ptr::null_mut();
    let mut classkey: HKEY = core::ptr::null_mut();
    let mut catidkey: HKEY = core::ptr::null_mut();
    let mut instancekey: HKEY = core::ptr::null_mut();
    let mut guidstring: [WCHAR; 39] = [0; 39];
    let mut res: LONG = 0;
    let mut category: *const category = core::ptr::null();
    let mut found: BOOL = FALSE as BOOL;
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(component_info_cache_cs));

    cache_entry = wine_rb_get(
        core::ptr::addr_of_mut!(component_info_cache),
        clsid as *const core::ffi::c_void,
    );
    if !cache_entry.is_null() {
        info = WINE_RB_ENTRY_VALUE!(cache_entry, ComponentInfo, entry);
        *ppIInfo = core::ptr::addr_of_mut!((*info).IWICComponentInfo_iface);
        IWICComponentInfo_AddRef(*ppIInfo);
        LeaveCriticalSection(core::ptr::addr_of_mut!(component_info_cache_cs));
        return S_OK as HRESULT;
    }

    res = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::addr_of_mut!(clsidkey),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        LeaveCriticalSection(core::ptr::addr_of_mut!(component_info_cache_cs));
        return HRESULT_FROM_WIN32!(res);
    }

    category = core::ptr::addr_of!(categories) as *const category;
    while (*category).type_ as u64 != 0 {
        StringFromGUID2(
            (*category).catid,
            core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPOLESTR,
            39 as INT,
        );
        res = RegOpenKeyExW(
            clsidkey,
            core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            core::ptr::addr_of_mut!(catidkey),
        ) as LONG;
        if res == ERROR_SUCCESS as LONG {
            res = RegOpenKeyExW(
                catidkey,
                RUSTCONV_WSTR_FC0DB877C28F.as_ptr(),
                0 as DWORD,
                KEY_READ as REGSAM,
                core::ptr::addr_of_mut!(instancekey),
            ) as LONG;
            if res == ERROR_SUCCESS as LONG {
                StringFromGUID2(
                    clsid as *const GUID,
                    core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPOLESTR,
                    39 as INT,
                );
                res = RegOpenKeyExW(
                    instancekey,
                    core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPCWSTR,
                    0 as DWORD,
                    KEY_READ as REGSAM,
                    core::ptr::addr_of_mut!(classkey),
                ) as LONG;
                if res == ERROR_SUCCESS as LONG {
                    RegCloseKey(classkey);
                    found = TRUE as BOOL;
                }
                RegCloseKey(instancekey);
            }
            RegCloseKey(catidkey);
        }
        if found != 0 {
            break;
        }
        category = category.offset(1);
    }

    if found != 0 {
        res = RegOpenKeyExW(
            clsidkey,
            core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPCWSTR,
            0 as DWORD,
            KEY_READ as REGSAM,
            core::ptr::addr_of_mut!(classkey),
        ) as LONG;
        if res == ERROR_SUCCESS as LONG {
            hr = (*category).constructor.unwrap_unchecked()(
                classkey,
                clsid,
                core::ptr::addr_of_mut!(info),
            );
        } else {
            hr = HRESULT_FROM_WIN32!(res);
        }
    } else {
        hr = E_FAIL as HRESULT;
    }

    RegCloseKey(clsidkey);

    if hr >= 0 as HRESULT {
        wine_rb_put(
            core::ptr::addr_of_mut!(component_info_cache),
            clsid as *const core::ffi::c_void,
            core::ptr::addr_of_mut!((*info).entry),
        );
        *ppIInfo = core::ptr::addr_of_mut!((*info).IWICComponentInfo_iface);
        IWICComponentInfo_AddRef(*ppIInfo);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(component_info_cache_cs));
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn ReleaseComponentInfos() {
    let mut info: *mut ComponentInfo = core::ptr::null_mut::<ComponentInfo>();
    let mut next_info: *mut ComponentInfo = core::ptr::null_mut::<ComponentInfo>();
    // WINE_RB_FOR_EACH_ENTRY_DESTRUCTOR with offsetof(ComponentInfo, entry) folded to the
    // 64-bit 32 at all three sites: wrong on i386. Wrapping, because the loop's sentinel is
    // `NULL - offset` (RB_ENTRY_VALUE of a NULL entry), which `.offset()` makes UB.
    info = (rb_postorder_head(component_info_cache.root) as *mut i8)
        .wrapping_sub(core::mem::offset_of!(ComponentInfo, entry)) as *mut ComponentInfo;
    while info
        != (core::ptr::null_mut::<i8>()).wrapping_sub(core::mem::offset_of!(ComponentInfo, entry)) as *mut ComponentInfo
        && {
            next_info = (rb_postorder_next(core::ptr::addr_of_mut!((*info).entry)) as *mut i8)
                .wrapping_sub(core::mem::offset_of!(ComponentInfo, entry)) as *mut ComponentInfo;
            !next_info.is_null() || 1 as i32 != 0
        }
    {
        IWICComponentInfo_Release(core::ptr::addr_of_mut!((*info).IWICComponentInfo_iface));
        info = next_info;
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_decoder_info(clsid: *const CLSID, info: *mut *mut IWICBitmapDecoderInfo) -> HRESULT {
    let mut compinfo: *mut IWICComponentInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = CreateComponentInfo(clsid, core::ptr::addr_of_mut!(compinfo));
    if hr < 0 {
        return hr;
    }

    hr = IWICComponentInfo_QueryInterface(
        compinfo,
        core::ptr::addr_of!(IID_IWICBitmapDecoderInfo),
        info as *mut *mut core::ffi::c_void,
    );

    IWICComponentInfo_Release(compinfo);

    return hr;
}

unsafe extern "C" fn impl_from_IEnumUnknown(mut iface: *mut IEnumUnknown) -> *mut ComponentEnum {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ComponentEnum, IEnumUnknown_iface)) as *mut ComponentEnum;
}

unsafe extern "system" fn ComponentEnum_QueryInterface(iface: *mut IEnumUnknown, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IEnumUnknown), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumUnknown_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ComponentEnum_AddRef(iface: *mut IEnumUnknown) -> ULONG {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}

unsafe extern "system" fn ComponentEnum_Release(iface: *mut IEnumUnknown) -> ULONG {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);
    let ref_0: ULONG =
        InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        let mut cursor: *mut ComponentEnumItem = ((*This).objects.next as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(ComponentEnumItem, entry) as isize))
            as *mut ComponentEnumItem;
        let mut cursor2: *mut ComponentEnumItem =
            ((*cursor).entry.next as *mut ::core::ffi::c_char)
                .offset(-(core::mem::offset_of!(ComponentEnumItem, entry) as isize))
                as *mut ComponentEnumItem;
        while &raw mut (*cursor).entry != &raw mut (*This).objects {
            IUnknown_Release((*cursor).unk);
            list_remove(&raw mut (*cursor).entry);
            free(cursor as *mut ::core::ffi::c_void);
            cursor = cursor2;
            cursor2 = ((*cursor).entry.next as *mut ::core::ffi::c_char)
                .offset(-(core::mem::offset_of!(ComponentEnumItem, entry) as isize))
                as *mut ComponentEnumItem;
        }
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(&raw mut (*This).lock);
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn ComponentEnum_Next(iface: *mut IEnumUnknown, celt: ULONG, rgelt: *mut *mut IUnknown, pceltFetched: *mut ULONG) -> HRESULT {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);
    let mut num_fetched: ULONG = 0;
    let mut item: *mut ComponentEnumItem;
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    while num_fetched < celt {
        if (*This).cursor.is_null() {
            hr = S_FALSE;
            break;
        }
        item = ((*This).cursor as *mut u8).sub(core::mem::offset_of!(ComponentEnumItem, entry)) as *mut ComponentEnumItem;
        IUnknown_AddRef((*item).unk);
        *rgelt.add(num_fetched as usize) = (*item).unk;
        num_fetched += 1;
        (*This).cursor = list_next(core::ptr::addr_of_mut!((*This).objects), (*This).cursor);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    if !pceltFetched.is_null() {
        *pceltFetched = num_fetched;
    }
    return hr;
}

unsafe extern "system" fn ComponentEnum_Skip(iface: *mut IEnumUnknown, celt: ULONG) -> HRESULT {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);
    let mut i: ULONG;
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    i = 0;
    while i < celt {
        if (*This).cursor.is_null() {
            hr = S_FALSE;
            break;
        } else {
            (*This).cursor = list_next(
                core::ptr::addr_of_mut!((*This).objects),
                (*This).cursor,
            );
            i = i.wrapping_add(1);
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return hr;
}

unsafe extern "system" fn ComponentEnum_Reset(iface: *mut IEnumUnknown) -> HRESULT {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);

    EnterCriticalSection(&raw mut (*This).lock);
    (*This).cursor = list_head(&raw mut (*This).objects);
    LeaveCriticalSection(&raw mut (*This).lock);
    return S_OK;
}
unsafe extern "system" fn ComponentEnum_Clone(iface: *mut IEnumUnknown, ppenum: *mut *mut IEnumUnknown) -> HRESULT {
    let This: *mut ComponentEnum = impl_from_IEnumUnknown(iface);
    let mut new_enum: *mut ComponentEnum;
    let mut old_item: *mut ComponentEnumItem;
    let mut new_item: *mut ComponentEnumItem;
    let mut ret: HRESULT = S_OK;
    let mut old_cursor: *mut list;

    new_enum = malloc(core::mem::size_of::<ComponentEnum>() as size_t) as *mut ComponentEnum;
    if new_enum.is_null() {
        *ppenum = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }

    (*new_enum).IEnumUnknown_iface.lpVtbl = core::ptr::addr_of!(ComponentEnumVtbl);
    (*new_enum).ref_ = 1;
    (*new_enum).cursor = core::ptr::null_mut();
    list_init(core::ptr::addr_of_mut!((*new_enum).objects));
    {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*new_enum).lock));
    }
    (*(*new_enum).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        (concat!(file!(), "\0").as_ptr() as DWORD_PTR);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    old_cursor = (*This).cursor;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    old_item = ((*This).objects.next as *mut u8)
        .offset(-(core::mem::offset_of!(ComponentEnumItem, entry) as isize))
        as *mut ComponentEnumItem;
    while core::ptr::addr_of_mut!((*old_item).entry) != core::ptr::addr_of_mut!((*This).objects) {
        new_item = malloc(core::mem::size_of::<ComponentEnumItem>() as size_t) as *mut ComponentEnumItem;
        if new_item.is_null() {
            ret = E_OUTOFMEMORY;
            break;
        } else {
            (*new_item).unk = (*old_item).unk;
            list_add_tail(
                core::ptr::addr_of_mut!((*new_enum).objects),
                core::ptr::addr_of_mut!((*new_item).entry),
            );
            IUnknown_AddRef((*new_item).unk);
            if core::ptr::addr_of_mut!((*old_item).entry) == old_cursor {
                (*new_enum).cursor = core::ptr::addr_of_mut!((*new_item).entry);
            }
            old_item = ((*old_item).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(ComponentEnumItem, entry) as isize))
                as *mut ComponentEnumItem;
        }
    }

    if ret < 0 {
        IEnumUnknown_Release(core::ptr::addr_of_mut!((*new_enum).IEnumUnknown_iface));
        *ppenum = core::ptr::null_mut();
    } else {
        *ppenum = core::ptr::addr_of_mut!((*new_enum).IEnumUnknown_iface);
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn CreateComponentEnumerator(
    componentTypes: DWORD,
    options: DWORD,
    ppIEnumUnknown: *mut *mut IEnumUnknown,
) -> HRESULT {
    let mut This: *mut ComponentEnum = core::ptr::null_mut();
    let mut item: *mut ComponentEnumItem = core::ptr::null_mut();
    let mut category: *const category = core::ptr::null();
    let mut clsidkey: HKEY = core::ptr::null_mut();
    let mut catidkey: HKEY = core::ptr::null_mut();
    let mut instancekey: HKEY = core::ptr::null_mut();
    let mut guidstring: [WCHAR; 39] = [0; 39];
    let mut res: LONG = 0;
    let mut i: core::ffi::c_int = 0;
    let mut hr: HRESULT = S_OK;
    let mut clsid: CLSID = core::mem::zeroed();

    if options != 0 {
        FIXME!("ignoring flags %lx\n", options);
    }

    res = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        0 as DWORD,
        KEY_READ as REGSAM,
        core::ptr::addr_of_mut!(clsidkey),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        return HRESULT_FROM_WIN32!(res);
    }

    This = malloc(core::mem::size_of::<ComponentEnum>() as size_t) as *mut ComponentEnum;
    if This.is_null() {
        RegCloseKey(clsidkey);
        return E_OUTOFMEMORY as HRESULT;
    }

    (*This).IEnumUnknown_iface.lpVtbl = core::ptr::addr_of!(ComponentEnumVtbl);
    (*This).ref_ = 1 as LONG;
    list_init(core::ptr::addr_of_mut!((*This).objects));
    {}
    InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": ComponentEnum.lock\0").as_ptr() as DWORD_PTR;

    category = core::ptr::addr_of!(categories) as *const category;
    while (*category).type_ as core::ffi::c_uint != 0 && hr == S_OK as HRESULT {
        if !((((*category).type_ as DWORD) & componentTypes) == 0 as DWORD) {
            StringFromGUID2(
                (*category).catid,
                core::ptr::addr_of_mut!(guidstring) as *mut WCHAR,
                39 as INT,
            );
            res = RegOpenKeyExW(
                clsidkey,
                core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPCWSTR,
                0 as DWORD,
                KEY_READ as REGSAM,
                core::ptr::addr_of_mut!(catidkey),
            ) as LONG;
            if res == ERROR_SUCCESS as LONG {
                res = RegOpenKeyExW(
                    catidkey,
                    RUSTCONV_WSTR_FC0DB877C28F.as_ptr(),
                    0 as DWORD,
                    KEY_READ as REGSAM,
                    core::ptr::addr_of_mut!(instancekey),
                ) as LONG;
                if res == ERROR_SUCCESS as LONG {
                    i = 0 as core::ffi::c_int;
                    loop {
                        let mut guidstring_size: DWORD = 39 as DWORD;
                        res = RegEnumKeyExW(
                            instancekey,
                            i as DWORD,
                            core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPWSTR,
                            core::ptr::addr_of_mut!(guidstring_size),
                            core::ptr::null_mut::<DWORD>(),
                            core::ptr::null_mut::<WCHAR>(),
                            core::ptr::null_mut::<DWORD>(),
                            core::ptr::null_mut::<_FILETIME>(),
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break;
                        }

                        item = malloc(core::mem::size_of::<ComponentEnumItem>() as size_t)
                            as *mut ComponentEnumItem;
                        if item.is_null() {
                            hr = E_OUTOFMEMORY as HRESULT;
                            break;
                        }

                        hr = CLSIDFromString(
                            core::ptr::addr_of_mut!(guidstring) as *mut WCHAR as LPCOLESTR,
                            core::ptr::addr_of_mut!(clsid),
                        );
                        if hr >= 0 as HRESULT {
                            hr = CreateComponentInfo(
                                core::ptr::addr_of_mut!(clsid),
                                core::ptr::addr_of_mut!((*item).unk) as *mut *mut IWICComponentInfo,
                            );
                            if hr >= 0 as HRESULT {
                                list_add_tail(
                                    core::ptr::addr_of_mut!((*This).objects),
                                    core::ptr::addr_of_mut!((*item).entry),
                                );
                            }
                        }

                        if hr < 0 as HRESULT {
                            free(item as *mut core::ffi::c_void);
                            hr = S_OK as HRESULT;
                        }

                        i += 1;
                    }
                    RegCloseKey(instancekey);
                }
                RegCloseKey(catidkey);
            }
            if res != ERROR_SUCCESS as LONG && res != ERROR_NO_MORE_ITEMS as LONG {
                hr = HRESULT_FROM_WIN32!(res);
            }
        }
        category = category.offset(1);
    }
    RegCloseKey(clsidkey);

    if hr >= 0 as HRESULT {
        IEnumUnknown_Reset(core::ptr::addr_of_mut!((*This).IEnumUnknown_iface));
        *ppIEnumUnknown = core::ptr::addr_of_mut!((*This).IEnumUnknown_iface);
    } else {
        *ppIEnumUnknown = core::ptr::null_mut::<IEnumUnknown>();
        IEnumUnknown_Release(core::ptr::addr_of_mut!((*This).IEnumUnknown_iface));
    }

    return hr;
}

unsafe extern "C" fn is_1bpp_format(format: *const WICPixelFormatGUID) -> BOOL {
    return (IsEqualGUID!(format, core::ptr::addr_of!(GUID_WICPixelFormatBlackWhite)) != false
        || IsEqualGUID!(format, core::ptr::addr_of!(GUID_WICPixelFormat1bppIndexed)) != false)
        as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WICConvertBitmapSource(
    dstFormat: REFWICPixelFormatGUID,
    pISrc: *mut IWICBitmapSource,
    ppIDst: *mut *mut IWICBitmapSource,
) -> HRESULT {
    let mut res: HRESULT;
    let mut enumconverters: *mut IEnumUnknown = core::ptr::null_mut();
    let mut unkconverterinfo: *mut IUnknown = core::ptr::null_mut();
    let mut converterinfo: *mut IWICFormatConverterInfo = core::ptr::null_mut();
    let mut converter: *mut IWICFormatConverter = core::ptr::null_mut();
    let mut srcFormat: GUID = core::mem::zeroed();
    let mut srcformatstr: [WCHAR; 39] = [0; 39];
    let mut dstformatstr: [WCHAR; 39] = [0; 39];
    let mut canconvert: BOOL;
    let mut num_fetched: ULONG = 0;

    res = IWICBitmapSource_GetPixelFormat(pISrc, &raw mut srcFormat);
    if res < 0 {
        return res;
    }

    if IsEqualGUID!(&raw const srcFormat, dstFormat)
        || (is_1bpp_format(&raw const srcFormat) != 0
            && is_1bpp_format(dstFormat) != 0)
    {
        IWICBitmapSource_AddRef(pISrc);
        *ppIDst = pISrc;
        return S_OK;
    }

    StringFromGUID2(&raw mut srcFormat, &raw mut srcformatstr as LPOLESTR, 39);
    StringFromGUID2(dstFormat as *const GUID, &raw mut dstformatstr as LPOLESTR, 39);

    res = CreateComponentEnumerator(
        WICPixelFormatConverter as DWORD,
        0,
        &raw mut enumconverters,
    );
    if res < 0 {
        return res;
    }

    while converter.is_null() {
        res = IEnumUnknown_Next(
            enumconverters,
            1,
            &raw mut unkconverterinfo,
            &raw mut num_fetched,
        );

        if res == S_OK {
            res = IUnknown_QueryInterface(
                unkconverterinfo,
                &raw const IID_IWICFormatConverterInfo,
                &raw mut converterinfo as *mut *mut core::ffi::c_void,
            );

            if res >= 0 {
                canconvert = ConverterSupportsFormat(
                    converterinfo,
                    &raw mut srcformatstr as *mut WCHAR,
                );

                if canconvert != 0 {
                    canconvert = ConverterSupportsFormat(
                        converterinfo,
                        &raw mut dstformatstr as *mut WCHAR,
                    );
                }

                if canconvert != 0 {
                    res = IWICFormatConverterInfo_CreateInstance(converterinfo, &raw mut converter);

                    if res >= 0 {
                        res = IWICFormatConverter_CanConvert(
                            converter,
                            &raw mut srcFormat,
                            dstFormat,
                            &raw mut canconvert,
                        );
                    }

                    if res >= 0 && canconvert != 0 {
                        res = IWICFormatConverter_Initialize(
                            converter,
                            pISrc,
                            dstFormat,
                            WICBitmapDitherTypeNone,
                            core::ptr::null_mut::<IWICPalette>(),
                            0.0f64,
                            WICBitmapPaletteTypeMedianCut,
                        );
                    }

                    if res < 0 || canconvert == 0 {
                        if !converter.is_null() {
                            IWICFormatConverter_Release(converter);
                            converter = core::ptr::null_mut();
                        }
                    }
                }

                IWICFormatConverterInfo_Release(converterinfo);
            }

            IUnknown_Release(unkconverterinfo);
        } else {
            break;
        }
    }

    IEnumUnknown_Release(enumconverters);

    if !converter.is_null() {
        res = IWICFormatConverter_QueryInterface(
            converter,
            &raw const IID_IWICBitmapSource,
            ppIDst as *mut *mut core::ffi::c_void,
        );
        IWICFormatConverter_Release(converter);
        return res;
    } else {
        *ppIDst = core::ptr::null_mut();
        return WINCODEC_ERR_COMPONENTNOTFOUND;
    }
}

// COM vtable tables — generated from info.c by vtbl_gen.py
/// info.c:522 `static const IWICBitmapDecoderInfoVtbl BitmapDecoderInfo_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BitmapDecoderInfo_Vtbl: IWICBitmapDecoderInfoVtbl = IWICBitmapDecoderInfoVtbl {
    QueryInterface: Some(BitmapDecoderInfo_QueryInterface),
    AddRef: Some(BitmapDecoderInfo_AddRef),
    Release: Some(BitmapDecoderInfo_Release),
    GetComponentType: Some(BitmapDecoderInfo_GetComponentType),
    GetCLSID: Some(BitmapDecoderInfo_GetCLSID),
    GetSigningStatus: Some(BitmapDecoderInfo_GetSigningStatus),
    GetAuthor: Some(BitmapDecoderInfo_GetAuthor),
    GetVendorGUID: Some(BitmapDecoderInfo_GetVendorGUID),
    GetVersion: Some(BitmapDecoderInfo_GetVersion),
    GetSpecVersion: Some(BitmapDecoderInfo_GetSpecVersion),
    GetFriendlyName: Some(BitmapDecoderInfo_GetFriendlyName),
    GetContainerFormat: Some(BitmapDecoderInfo_GetContainerFormat),
    GetPixelFormats: Some(BitmapDecoderInfo_GetPixelFormats),
    GetColorManagementVersion: Some(BitmapDecoderInfo_GetColorManagementVersion),
    GetDeviceManufacturer: Some(BitmapDecoderInfo_GetDeviceManufacturer),
    GetDeviceModels: Some(BitmapDecoderInfo_GetDeviceModels),
    GetMimeTypes: Some(BitmapDecoderInfo_GetMimeTypes),
    GetFileExtensions: Some(BitmapDecoderInfo_GetFileExtensions),
    DoesSupportAnimation: Some(BitmapDecoderInfo_DoesSupportAnimation),
    DoesSupportChromaKey: Some(BitmapDecoderInfo_DoesSupportChromaKey),
    DoesSupportLossless: Some(BitmapDecoderInfo_DoesSupportLossless),
    DoesSupportMultiframe: Some(BitmapDecoderInfo_DoesSupportMultiframe),
    MatchesMimeType: Some(BitmapDecoderInfo_MatchesMimeType),
    GetPatterns: Some(BitmapDecoderInfo_GetPatterns),
    MatchesPattern: Some(BitmapDecoderInfo_MatchesPattern),
    CreateInstance: Some(BitmapDecoderInfo_CreateInstance),
};

/// info.c:921 `static const IWICBitmapEncoderInfoVtbl BitmapEncoderInfo_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BitmapEncoderInfo_Vtbl: IWICBitmapEncoderInfoVtbl = IWICBitmapEncoderInfoVtbl {
    QueryInterface: Some(BitmapEncoderInfo_QueryInterface),
    AddRef: Some(BitmapEncoderInfo_AddRef),
    Release: Some(BitmapEncoderInfo_Release),
    GetComponentType: Some(BitmapEncoderInfo_GetComponentType),
    GetCLSID: Some(BitmapEncoderInfo_GetCLSID),
    GetSigningStatus: Some(BitmapEncoderInfo_GetSigningStatus),
    GetAuthor: Some(BitmapEncoderInfo_GetAuthor),
    GetVendorGUID: Some(BitmapEncoderInfo_GetVendorGUID),
    GetVersion: Some(BitmapEncoderInfo_GetVersion),
    GetSpecVersion: Some(BitmapEncoderInfo_GetSpecVersion),
    GetFriendlyName: Some(BitmapEncoderInfo_GetFriendlyName),
    GetContainerFormat: Some(BitmapEncoderInfo_GetContainerFormat),
    GetPixelFormats: Some(BitmapEncoderInfo_GetPixelFormats),
    GetColorManagementVersion: Some(BitmapEncoderInfo_GetColorManagementVersion),
    GetDeviceManufacturer: Some(BitmapEncoderInfo_GetDeviceManufacturer),
    GetDeviceModels: Some(BitmapEncoderInfo_GetDeviceModels),
    GetMimeTypes: Some(BitmapEncoderInfo_GetMimeTypes),
    GetFileExtensions: Some(BitmapEncoderInfo_GetFileExtensions),
    DoesSupportAnimation: Some(BitmapEncoderInfo_DoesSupportAnimation),
    DoesSupportChromaKey: Some(BitmapEncoderInfo_DoesSupportChromaKey),
    DoesSupportLossless: Some(BitmapEncoderInfo_DoesSupportLossless),
    DoesSupportMultiframe: Some(BitmapEncoderInfo_DoesSupportMultiframe),
    MatchesMimeType: Some(BitmapEncoderInfo_MatchesMimeType),
    CreateInstance: Some(BitmapEncoderInfo_CreateInstance),
};

/// info.c:1145 `static const IWICFormatConverterInfoVtbl FormatConverterInfo_Vtbl`  (slot order: rust:types_amd64.rs)
pub static FormatConverterInfo_Vtbl: IWICFormatConverterInfoVtbl = IWICFormatConverterInfoVtbl {
    QueryInterface: Some(FormatConverterInfo_QueryInterface),
    AddRef: Some(FormatConverterInfo_AddRef),
    Release: Some(FormatConverterInfo_Release),
    GetComponentType: Some(FormatConverterInfo_GetComponentType),
    GetCLSID: Some(FormatConverterInfo_GetCLSID),
    GetSigningStatus: Some(FormatConverterInfo_GetSigningStatus),
    GetAuthor: Some(FormatConverterInfo_GetAuthor),
    GetVendorGUID: Some(FormatConverterInfo_GetVendorGUID),
    GetVersion: Some(FormatConverterInfo_GetVersion),
    GetSpecVersion: Some(FormatConverterInfo_GetSpecVersion),
    GetFriendlyName: Some(FormatConverterInfo_GetFriendlyName),
    GetPixelFormats: Some(FormatConverterInfo_GetPixelFormats),
    CreateInstance: Some(FormatConverterInfo_CreateInstance),
};

/// info.c:1428 `static const IWICPixelFormatInfo2Vtbl PixelFormatInfo_Vtbl`  (slot order: rust:types_amd64.rs)
pub static PixelFormatInfo_Vtbl: IWICPixelFormatInfo2Vtbl = IWICPixelFormatInfo2Vtbl {
    QueryInterface: Some(PixelFormatInfo_QueryInterface),
    AddRef: Some(PixelFormatInfo_AddRef),
    Release: Some(PixelFormatInfo_Release),
    GetComponentType: Some(PixelFormatInfo_GetComponentType),
    GetCLSID: Some(PixelFormatInfo_GetCLSID),
    GetSigningStatus: Some(PixelFormatInfo_GetSigningStatus),
    GetAuthor: Some(PixelFormatInfo_GetAuthor),
    GetVendorGUID: Some(PixelFormatInfo_GetVendorGUID),
    GetVersion: Some(PixelFormatInfo_GetVersion),
    GetSpecVersion: Some(PixelFormatInfo_GetSpecVersion),
    GetFriendlyName: Some(PixelFormatInfo_GetFriendlyName),
    GetFormatGUID: Some(PixelFormatInfo_GetFormatGUID),
    GetColorContext: Some(PixelFormatInfo_GetColorContext),
    GetBitsPerPixel: Some(PixelFormatInfo_GetBitsPerPixel),
    GetChannelCount: Some(PixelFormatInfo_GetChannelCount),
    GetChannelMask: Some(PixelFormatInfo_GetChannelMask),
    SupportsTransparency: Some(PixelFormatInfo_SupportsTransparency),
    GetNumericRepresentation: Some(PixelFormatInfo_GetNumericRepresentation),
};

/// info.c:1801 `static const IWICMetadataReaderInfoVtbl MetadataReaderInfo_Vtbl`  (slot order: rust:types_amd64.rs)
pub static MetadataReaderInfo_Vtbl: IWICMetadataReaderInfoVtbl = IWICMetadataReaderInfoVtbl {
    QueryInterface: Some(MetadataReaderInfo_QueryInterface),
    AddRef: Some(MetadataReaderInfo_AddRef),
    Release: Some(MetadataReaderInfo_Release),
    GetComponentType: Some(MetadataReaderInfo_GetComponentType),
    GetCLSID: Some(MetadataReaderInfo_GetCLSID),
    GetSigningStatus: Some(MetadataReaderInfo_GetSigningStatus),
    GetAuthor: Some(MetadataReaderInfo_GetAuthor),
    GetVendorGUID: Some(MetadataReaderInfo_GetVendorGUID),
    GetVersion: Some(MetadataReaderInfo_GetVersion),
    GetSpecVersion: Some(MetadataReaderInfo_GetSpecVersion),
    GetFriendlyName: Some(MetadataReaderInfo_GetFriendlyName),
    GetMetadataFormat: Some(MetadataReaderInfo_GetMetadataFormat),
    GetContainerFormats: Some(MetadataReaderInfo_GetContainerFormats),
    GetDeviceManufacturer: Some(MetadataReaderInfo_GetDeviceManufacturer),
    GetDeviceModels: Some(MetadataReaderInfo_GetDeviceModels),
    DoesRequireFullStream: Some(MetadataReaderInfo_DoesRequireFullStream),
    DoesSupportPadding: Some(MetadataReaderInfo_DoesSupportPadding),
    DoesRequireFixedSize: Some(MetadataReaderInfo_DoesRequireFixedSize),
    GetPatterns: Some(MetadataReaderInfo_GetPatterns),
    MatchesPattern: Some(MetadataReaderInfo_MatchesPattern),
    CreateInstance: Some(MetadataReaderInfo_CreateInstance),
};

/// info.c:2329 `static const IEnumUnknownVtbl ComponentEnumVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ComponentEnumVtbl: IEnumUnknownVtbl = IEnumUnknownVtbl {
    QueryInterface: Some(ComponentEnum_QueryInterface),
    AddRef: Some(ComponentEnum_AddRef),
    Release: Some(ComponentEnum_Release),
    Next: Some(ComponentEnum_Next),
    Skip: Some(ComponentEnum_Skip),
    Reset: Some(ComponentEnum_Reset),
    Clone: Some(ComponentEnum_Clone),
};
