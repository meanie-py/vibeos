use crate::windowscodecs::ungif::DGifCloseFile;
use crate::windowscodecs::ungif::DGifOpen;
use crate::windowscodecs::ungif::DGifSlurp;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_05F3C233D307: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0061, 0x0000];
pub static RUSTCONV_WSTR_0C7319B93B0B: [u16; 12] = [
    0x0041u16, 0x0070, 0x0070, 0x006C, 0x0069, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_0D18A0BBC4F7: [u16; 7] = [0x0048u16, 0x0065, 0x0069, 0x0067, 0x0068, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_277E5C23D097: [u16; 16] = [
    0x0043u16, 0x006F, 0x006C, 0x006F, 0x0072, 0x0052, 0x0065, 0x0073, 0x006F, 0x006C,
    0x0075, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_2F6AE5CDD154: [u16; 21] = [
    0x0047u16, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0043, 0x006F, 0x006C, 0x006F,
    0x0072, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0053, 0x0069, 0x007A, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_33E3EEFC4A56: [u16; 17] = [
    0x0054u16, 0x0072, 0x0061, 0x006E, 0x0073, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E,
    0x0063, 0x0079, 0x0046, 0x006C, 0x0061, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_38ABA432CEAE: [u16; 6] = [0x0057u16, 0x0069, 0x0064, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_3FB19AA2F69F: [u16; 4] = [0x0054u16, 0x006F, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_464CA43DC6A6: [u16; 5] = [0x004Cu16, 0x0065, 0x0066, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_52B476F42C95: [u16; 17] = [
    0x0050u16, 0x0069, 0x0078, 0x0065, 0x006C, 0x0041, 0x0073, 0x0070, 0x0065, 0x0063,
    0x0074, 0x0052, 0x0061, 0x0074, 0x0069, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_571E5E9DEE75: [u16; 20] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0043, 0x006F, 0x006C, 0x006F, 0x0072,
    0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0046, 0x006C, 0x0061, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_62CF23C278F1: [u16; 10] = [0x0053u16, 0x0069, 0x0067, 0x006E, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_70D5A066BF47: [u16; 10] = [0x0054u16, 0x0065, 0x0078, 0x0074, 0x0045, 0x006E, 0x0074, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_72C153678932: [u16; 22] = [
    0x0054u16, 0x0072, 0x0061, 0x006E, 0x0073, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E,
    0x0074, 0x0043, 0x006F, 0x006C, 0x006F, 0x0072, 0x0049, 0x006E, 0x0064, 0x0065,
    0x0078, 0x0000,
];
pub static RUSTCONV_WSTR_74E0A94FE358: [u16; 14] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0049, 0x006E, 0x0070, 0x0075, 0x0074, 0x0046,
    0x006C, 0x0061, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_84E9672C86B7: [u16; 6] = [0x0044u16, 0x0065, 0x006C, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_90A1B63F27E1: [u16; 21] = [
    0x0042u16, 0x0061, 0x0063, 0x006B, 0x0067, 0x0072, 0x006F, 0x0075, 0x006E, 0x0064,
    0x0043, 0x006F, 0x006C, 0x006F, 0x0072, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078,
    0x0000,
];
pub static RUSTCONV_WSTR_988BD1D897CF: [u16; 20] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0043, 0x006F, 0x006C, 0x006F, 0x0072,
    0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0053, 0x0069, 0x007A, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B6881E6A548E: [u16; 9] = [0x0044u16, 0x0069, 0x0073, 0x0070, 0x006F, 0x0073, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_E4DF80E57766: [u16; 14] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x006C, 0x0061, 0x0063, 0x0065, 0x0046,
    0x006C, 0x0061, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_EC71D96ACC7F: [u16; 9] = [0x0053u16, 0x006F, 0x0072, 0x0074, 0x0046, 0x006C, 0x0061, 0x0067, 0x0000];
pub static RUSTCONV_WSTR_F0EBC1DEB5E5: [u16; 21] = [
    0x0047u16, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0043, 0x006F, 0x006C, 0x006F,
    0x0072, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0046, 0x006C, 0x0061, 0x0067,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: flag-only macro, no Rust declaration needed.
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug channel registration, handled by the DPRINT macros.

// C wraps both on-disk GIF headers in pshpack1.h. Plain repr(C) pads them to 14/10 bytes, and
// the encoder writes size_of::<T>() bytes, so every encoded GIF got a stray byte after the
// screen descriptor that DGifGetRecordType rejected (Initialize -> E_FAIL).
#[repr(C, packed)]
pub struct logical_screen_descriptor {
    pub signature: [i8; 6],
    pub width: USHORT,
    pub height: USHORT,
    pub packed: BYTE,
    // global_color_table_flag : 1;
    // color_resolution : 3;
    // sort_flag : 1;
    // global_color_table_size : 3;
    pub background_color_index: BYTE,
    pub pixel_aspect_ratio: BYTE,
}

#[repr(C, packed)]
pub struct image_descriptor {
    pub left: USHORT,
    pub top: USHORT,
    pub width: USHORT,
    pub height: USHORT,
    pub packed: BYTE,
    // local_color_table_flag : 1;
    // interlace_flag : 1;
    // sort_flag : 1;
    // reserved : 2;
    // local_color_table_size : 3;
}

const _: () = assert!(core::mem::size_of::<logical_screen_descriptor>() == 13);
const _: () = assert!(core::mem::size_of::<image_descriptor>() == 9);

#[repr(C)]
pub struct GifDecoder {
    pub IWICBitmapDecoder_iface: IWICBitmapDecoder,
    pub IWICMetadataBlockReader_iface: IWICMetadataBlockReader,
    pub stream: *mut IStream,
    pub LSD_data: [BYTE; 13], // Logical Screen Descriptor
    pub ref_: LONG,
    pub initialized: BOOL,
    pub gif: *mut GifFileType,
    pub current_frame: UINT,
    pub lock: CRITICAL_SECTION,
}

#[repr(C)]
pub struct GifFrameDecode {
    pub IWICBitmapFrameDecode_iface: IWICBitmapFrameDecode,
    pub IWICMetadataBlockReader_iface: IWICMetadataBlockReader,
    pub ref_: LONG,
    pub frame: *mut SavedImage,
    pub parent: *mut GifDecoder,
}

#[repr(C)]
pub struct GifEncoder {
    pub IWICBitmapEncoder_iface: IWICBitmapEncoder,
    pub ref_: LONG,
    pub stream: *mut IStream,
    pub lock: CRITICAL_SECTION,
    pub initialized: BOOL,
    pub info_written: BOOL,
    pub committed: BOOL,
    pub n_frames: UINT,
    pub palette: [WICColor; 256],
    pub colors: UINT,
}

#[repr(C)]
pub struct GifFrameEncode {
    pub IWICBitmapFrameEncode_iface: IWICBitmapFrameEncode,
    pub IWICMetadataBlockWriter_iface: IWICMetadataBlockWriter,
    pub ref_: LONG,
    pub encoder: *mut GifEncoder,
    pub initialized: BOOL,
    pub interlace: BOOL,
    pub committed: BOOL,
    pub width: UINT,
    pub height: UINT,
    pub lines: UINT,
    pub xres: f64,
    pub yres: f64,
    pub palette: [WICColor; 256],
    pub colors: UINT,
    pub image_data: *mut BYTE,
}

pub const LZW_DICT_SIZE: usize = 1 << 12;

#[repr(C)]
pub struct lzw_dict {
    pub prefix: [i16; LZW_DICT_SIZE],
    pub suffix: [u8; LZW_DICT_SIZE],
}

#[repr(C)]
pub struct lzw_state {
    pub dict: lzw_dict,
    pub init_code_bits: i16,
    pub code_bits: i16,
    pub next_code: i16,
    pub clear_code: i16,
    pub eof_code: i16,
    pub bits_buf: u32,
    pub bits_count: i32,
    pub user_write_data: Option<unsafe extern "C" fn(user_ptr: *mut core::ffi::c_void, data: *mut core::ffi::c_void, length: i32) -> i32>,
    pub user_ptr: *mut core::ffi::c_void,
}

#[repr(C)]
pub struct input_stream {
    pub len: u32,
    pub in_: *const BYTE,
}

#[repr(C)]
pub struct output_stream_gif_block {
    pub len: u8,
    pub data: [i8; 255],
}

#[repr(C)]
pub struct output_stream {
    pub gif_block: output_stream_gif_block,
    pub out: *mut IStream,
}

const WICDecodeMetadataCacheOnDemand: i32 = 0;
// The island's values (0x2/0x4/0x8); these were 0x1/0x2/0x4.
const WICBitmapDecoderCapabilityCanDecodeAllImages: i32 = WICBitmapDecoderCapabilities_WICBitmapDecoderCapabilityCanDecodeAllImages as i32;
const WICBitmapDecoderCapabilityCanDecodeSomeImages: i32 = WICBitmapDecoderCapabilities_WICBitmapDecoderCapabilityCanDecodeSomeImages as i32;
const WICBitmapDecoderCapabilityCanEnumerateMetadata: i32 = WICBitmapDecoderCapabilities_WICBitmapDecoderCapabilityCanEnumerateMetadata as i32;

unsafe extern "C" fn load_LSD_metadata(
    stream: *mut IStream,
    vendor: *const GUID,
    options: DWORD,
    items: *mut *mut MetadataItem,
    count: *mut DWORD,
) -> HRESULT {
    let mut lsd_data: logical_screen_descriptor = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut bytesread: ULONG = core::mem::zeroed();
    let mut i: ULONG;
    let mut result: *mut MetadataItem;

    *items = core::ptr::null_mut();
    *count = 0;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(lsd_data) as *mut ::core::ffi::c_void,
        core::mem::size_of::<logical_screen_descriptor>() as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if hr < 0 || bytesread as usize != core::mem::size_of::<logical_screen_descriptor>() {
        return S_OK;
    }

    result = calloc(
        (9 as usize) as _,
        (core::mem::size_of::<MetadataItem>() as usize) as _,
    ) as *mut MetadataItem;
    if result.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < 9 {
        PropVariantInit!(core::ptr::addr_of_mut!((*result.add(i as usize)).schema));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.add(i as usize)).id));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.add(i as usize)).value));
        i += 1;
    }

    (*result.add(0 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_62CF23C278F1.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(0 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(0 as usize)).value.vt =
        ((VT_UI1 | VT_VECTOR)) as u16;
    (*result.add(0 as usize)).value.__bindgen_anon_1.caub.cElems =
        core::mem::size_of::<[::core::ffi::c_char; 6]>() as ULONG;
    (*result.add(0 as usize)).value.__bindgen_anon_1.caub.pElems =
        CoTaskMemAlloc(core::mem::size_of::<[::core::ffi::c_char; 6]>() as SIZE_T) as *mut u8;
    memcpy(
        (*result.add(0 as usize)).value.__bindgen_anon_1.caub.pElems as *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!(lsd_data.signature) as *const ::core::ffi::c_void,
        core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize,
    );

    (*result.add(1 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_38ABA432CEAE.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(1 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(1 as usize)).value.vt = (VT_UI2) as u16;
    (*result.add(1 as usize)).value.__bindgen_anon_1.uiVal = lsd_data.width;

    (*result.add(2 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_0D18A0BBC4F7.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(2 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(2 as usize)).value.vt = (VT_UI2) as u16;
    (*result.add(2 as usize)).value.__bindgen_anon_1.uiVal = lsd_data.height;

    (*result.add(3 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_F0EBC1DEB5E5.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(3 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(3 as usize)).value.vt = (VT_BOOL) as u16;
    (*result.add(3 as usize)).value.__bindgen_anon_1.boolVal =
        (((lsd_data.packed as i32) >> 7) & 1) as VARIANT_BOOL;

    (*result.add(4 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_277E5C23D097.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(4 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(4 as usize)).value.vt = (VT_UI1) as u16;
    (*result.add(4 as usize)).value.__bindgen_anon_1.bVal =
        (((lsd_data.packed as i32) >> 4) & 7) as UCHAR;

    (*result.add(5 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_EC71D96ACC7F.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(5 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(5 as usize)).value.vt = (VT_BOOL) as u16;
    (*result.add(5 as usize)).value.__bindgen_anon_1.boolVal =
        (((lsd_data.packed as i32) >> 3) & 1) as VARIANT_BOOL;

    (*result.add(6 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_2F6AE5CDD154.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(6 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(6 as usize)).value.vt = (VT_UI1) as u16;
    (*result.add(6 as usize)).value.__bindgen_anon_1.bVal =
        (lsd_data.packed & 7) as UCHAR;

    (*result.add(7 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_90A1B63F27E1.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(7 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(7 as usize)).value.vt = (VT_UI1) as u16;
    (*result.add(7 as usize)).value.__bindgen_anon_1.bVal =
        lsd_data.background_color_index as UCHAR;

    (*result.add(8 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_52B476F42C95.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(8 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(8 as usize)).value.vt = (VT_UI1) as u16;
    (*result.add(8 as usize)).value.__bindgen_anon_1.bVal =
        lsd_data.pixel_aspect_ratio as UCHAR;

    *items = result;
    *count = 9;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn LSDReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(LSDReader_Vtbl), iid, ppv);
}

unsafe extern "C" fn load_IMD_metadata(
    stream: *mut IStream,
    vendor: *const GUID,
    options: DWORD,
    items: *mut *mut MetadataItem,
    count: *mut DWORD,
) -> HRESULT {
    let mut imd_data: image_descriptor = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut bytesread: ULONG = core::mem::zeroed();
    let mut i: ULONG;
    let mut result: *mut MetadataItem;

    *items = core::ptr::null_mut();
    *count = 0 as DWORD;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(imd_data) as *mut core::ffi::c_void,
        core::mem::size_of::<image_descriptor>() as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if (hr < 0 as HRESULT)
        || bytesread != core::mem::size_of::<image_descriptor>() as ULONG
    {
        return S_OK as HRESULT;
    }

    result = calloc(
        (8 as usize) as _,
        (core::mem::size_of::<MetadataItem>() as usize) as _,
    ) as *mut MetadataItem;
    if result.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    i = 0 as ULONG;
    while i < 8 as ULONG {
        PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(i as isize)).schema));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(i as isize)).id));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(i as isize)).value));
        i += 1;
    }

    (*result.offset(0 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_464CA43DC6A6.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(0 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(0 as isize)).value.vt = VT_UI2 as VARTYPE;
    (*result.offset(0 as isize)).value.__bindgen_anon_1.uiVal = imd_data.left;

    (*result.offset(1 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_3FB19AA2F69F.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(1 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(1 as isize)).value.vt = VT_UI2 as VARTYPE;
    (*result.offset(1 as isize)).value.__bindgen_anon_1.uiVal = imd_data.top;

    (*result.offset(2 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_38ABA432CEAE.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(2 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(2 as isize)).value.vt = VT_UI2 as VARTYPE;
    (*result.offset(2 as isize)).value.__bindgen_anon_1.uiVal = imd_data.width;

    (*result.offset(3 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_0D18A0BBC4F7.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(3 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(3 as isize)).value.vt = VT_UI2 as VARTYPE;
    (*result.offset(3 as isize)).value.__bindgen_anon_1.uiVal = imd_data.height;

    (*result.offset(4 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_571E5E9DEE75.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(4 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(4 as isize)).value.vt = VT_BOOL as VARTYPE;
    (*result.offset(4 as isize)).value.__bindgen_anon_1.boolVal =
        ((imd_data.packed as i32 >> 7) & 1) as VARIANT_BOOL;

    (*result.offset(5 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_E4DF80E57766.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(5 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(5 as isize)).value.vt = VT_BOOL as VARTYPE;
    (*result.offset(5 as isize)).value.__bindgen_anon_1.boolVal =
        ((imd_data.packed as i32 >> 6) & 1) as VARIANT_BOOL;

    (*result.offset(6 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_EC71D96ACC7F.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(6 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(6 as isize)).value.vt = VT_BOOL as VARTYPE;
    (*result.offset(6 as isize)).value.__bindgen_anon_1.boolVal =
        ((imd_data.packed as i32 >> 5) & 1) as VARIANT_BOOL;

    (*result.offset(7 as isize)).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_988BD1D897CF.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(7 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(7 as isize)).value.vt = VT_UI1 as VARTYPE;
    (*result.offset(7 as isize)).value.__bindgen_anon_1.bVal =
        ((imd_data.packed as i32 & 7) as UCHAR);

    *items = result;
    *count = 8 as DWORD;

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn IMDReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(IMDReader_Vtbl), iid, ppv);
}

unsafe extern "C" fn load_GCE_metadata(
    stream: *mut IStream,
    vendor: *const GUID,
    options: DWORD,
    items: *mut *mut MetadataItem,
    count: *mut DWORD,
) -> HRESULT {
    #[repr(C, packed)]
    struct graphic_control_extension {
        packed: BYTE,
        delay: USHORT,
        transparent_color_index: BYTE,
    }
    let mut gce_data: graphic_control_extension = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut bytesread: ULONG = core::mem::zeroed();
    let mut i: ULONG;
    let mut result: *mut MetadataItem;

    *items = core::ptr::null_mut();
    *count = 0;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(gce_data) as *mut core::ffi::c_void,
        core::mem::size_of::<graphic_control_extension>() as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if (hr < 0) || bytesread as usize != core::mem::size_of::<graphic_control_extension>() as usize {
        return S_OK;
    }

    result = calloc(5, (core::mem::size_of::<MetadataItem>() as size_t) as _) as *mut MetadataItem;
    if result.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < 5 {
        PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(i as isize)).schema));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(i as isize)).id));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.offset(i as isize)).value));
        i = i.wrapping_add(1);
    }

    (*result.offset(0 as isize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_B6881E6A548E.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(0 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(0 as isize)).value.vt = (VT_UI1) as u16;
    (*result.offset(0 as isize)).value.__bindgen_anon_1.bVal =
        ((gce_data.packed as i32 >> 2) & 7) as UCHAR;

    (*result.offset(1 as isize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_74E0A94FE358.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(1 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(1 as isize)).value.vt = (VT_BOOL) as u16;
    (*result.offset(1 as isize)).value.__bindgen_anon_1.boolVal =
        ((gce_data.packed as i32 >> 1) & 1) as VARIANT_BOOL;

    (*result.offset(2 as isize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_33E3EEFC4A56.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(2 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(2 as isize)).value.vt = (VT_BOOL) as u16;
    (*result.offset(2 as isize)).value.__bindgen_anon_1.boolVal =
        (gce_data.packed as i32 & 1) as VARIANT_BOOL;

    (*result.offset(3 as isize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_84E9672C86B7.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(3 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(3 as isize)).value.vt = (VT_UI2) as u16;
    (*result.offset(3 as isize)).value.__bindgen_anon_1.uiVal = gce_data.delay;

    (*result.offset(4 as isize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_72C153678932.as_ptr(),
        core::ptr::addr_of_mut!((*result.offset(4 as isize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.offset(4 as isize)).value.vt = (VT_UI1) as u16;
    (*result.offset(4 as isize)).value.__bindgen_anon_1.bVal = gce_data.transparent_color_index as UCHAR;

    *items = result;
    *count = 5;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn GCEReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(GCEReader_Vtbl), iid, ppv);
}

unsafe extern "C" fn load_APE_metadata(
    stream: *mut IStream,
    vendor: *const GUID,
    options: DWORD,
    items: *mut *mut MetadataItem,
    count: *mut DWORD,
) -> HRESULT {
    let mut ape_data: application_extension = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut bytesread: ULONG = core::mem::zeroed();
    let mut data_size: ULONG;
    let mut i: ULONG;
    let mut result: *mut MetadataItem;
    let mut subblock_size: BYTE = core::mem::zeroed();
    let mut data: *mut BYTE;

    *items = core::ptr::null_mut();
    *count = 0;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(ape_data) as *mut core::ffi::c_void,
        core::mem::size_of::<application_extension>() as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if hr < 0 || bytesread != core::mem::size_of::<application_extension>() as ULONG {
        return S_OK;
    }
    if ape_data.extension_introducer != 0x21
        || ape_data.extension_label != (APPLICATION_EXT_FUNC_CODE as u8)
        || ape_data.block_size != 11
    {
        return S_OK;
    }

    data = core::ptr::null_mut();
    data_size = 0;

    loop {
        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(subblock_size) as *mut core::ffi::c_void,
            core::mem::size_of::<BYTE>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread != core::mem::size_of::<BYTE>() as ULONG {
            CoTaskMemFree(data as LPVOID);
            return S_OK;
        }
        if subblock_size == 0 {
            break;
        }

        if data.is_null() {
            data = CoTaskMemAlloc(subblock_size as SIZE_T + 1) as *mut BYTE;
        } else {
            let new_data: *mut BYTE = CoTaskMemRealloc(
                data as LPVOID,
                (data_size.wrapping_add(subblock_size as ULONG + 1)) as SIZE_T,
            ) as *mut BYTE;
            if new_data.is_null() {
                CoTaskMemFree(data as LPVOID);
                return S_OK;
            }
            data = new_data;
        }
        *data.add(data_size as usize) = subblock_size;
        hr = IStream_Read(
            stream,
            data.add(data_size as usize + 1) as *mut core::ffi::c_void,
            subblock_size as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread != subblock_size as ULONG {
            CoTaskMemFree(data as LPVOID);
            return S_OK;
        }
        data_size = data_size.wrapping_add(subblock_size as ULONG + 1);
    }

    result = calloc((2 as size_t) as _, (core::mem::size_of::<MetadataItem>() as size_t) as _) as *mut MetadataItem;
    if result.is_null() {
        CoTaskMemFree(data as LPVOID);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < 2 {
        PropVariantInit!(core::ptr::addr_of_mut!((*result.add(i as usize)).schema));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.add(i as usize)).id));
        PropVariantInit!(core::ptr::addr_of_mut!((*result.add(i as usize)).value));
        i = i.wrapping_add(1);
    }

    (*result.add(0 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_0C7319B93B0B.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(0 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(0 as usize)).value.vt =
        (VT_UI1 | VT_VECTOR) as VARTYPE;
    (*result.add(0 as usize)).value.__bindgen_anon_1.caub.cElems =
        core::mem::size_of::<[BYTE; 11]>() as ULONG;
    (*result.add(0 as usize)).value.__bindgen_anon_1.caub.pElems =
        CoTaskMemAlloc(core::mem::size_of::<[BYTE; 11]>() as SIZE_T) as *mut BYTE;
    memcpy(
        (*result.add(0 as usize)).value.__bindgen_anon_1.caub.pElems as *mut core::ffi::c_void,
        core::ptr::addr_of!(ape_data.application) as *const core::ffi::c_void,
        core::mem::size_of::<[BYTE; 11]>() as size_t,
    );

    (*result.add(1 as usize)).id.vt = (VT_LPWSTR) as u16;
    SHStrDupW(
        RUSTCONV_WSTR_05F3C233D307.as_ptr(),
        core::ptr::addr_of_mut!((*result.add(1 as usize)).id.__bindgen_anon_1.pwszVal),
    );
    (*result.add(1 as usize)).value.vt =
        (VT_UI1 | VT_VECTOR) as VARTYPE;
    (*result.add(1 as usize)).value.__bindgen_anon_1.caub.cElems = data_size;
    (*result.add(1 as usize)).value.__bindgen_anon_1.caub.pElems = data;

    *items = result;
    *count = 2;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn APEReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(APEReader_Vtbl), iid, ppv);
}

unsafe extern "C" fn load_GifComment_metadata(
    stream: *mut IStream,
    vendor: *const GUID,
    options: DWORD,
    items: *mut *mut MetadataItem,
    count: *mut DWORD,
) -> HRESULT {
    #[repr(C)]
    struct gif_extension {
        extension_introducer: BYTE,
        extension_label: BYTE,
    }
    let mut ext_data: gif_extension = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut bytesread: ULONG = 0;
    let mut data_size: ULONG = 0;
    let mut result: *mut MetadataItem = core::ptr::null_mut();
    let mut subblock_size: BYTE = 0;
    let mut data: *mut ::core::ffi::c_char = core::ptr::null_mut();

    *items = core::ptr::null_mut();
    *count = 0 as DWORD;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(ext_data) as *mut ::core::ffi::c_void,
        core::mem::size_of::<gif_extension>() as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if hr < 0 as HRESULT
        || bytesread as usize != core::mem::size_of::<gif_extension>() as usize
    {
        return S_OK as HRESULT;
    }
    if ext_data.extension_introducer != 0x21 as BYTE
        || ext_data.extension_label != COMMENT_EXT_FUNC_CODE as BYTE
    {
        return S_OK as HRESULT;
    }

    data = core::ptr::null_mut();
    data_size = 0 as ULONG;

    loop {
        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(subblock_size) as *mut ::core::ffi::c_void,
            core::mem::size_of::<BYTE>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 as HRESULT
            || bytesread as usize != core::mem::size_of::<BYTE>() as usize
        {
            CoTaskMemFree(data as LPVOID);
            return S_OK as HRESULT;
        }
        if subblock_size == 0 {
            break;
        }

        if data.is_null() {
            data = CoTaskMemAlloc(
                (subblock_size as SIZE_T) + (1 as SIZE_T),
            ) as *mut ::core::ffi::c_char;
        } else {
            let mut new_data: *mut ::core::ffi::c_char = CoTaskMemRealloc(
                data as LPVOID,
                (data_size
                    .wrapping_add(subblock_size as ULONG)
                    .wrapping_add(1 as ULONG)) as SIZE_T,
            ) as *mut ::core::ffi::c_char;
            if new_data.is_null() {
                CoTaskMemFree(data as LPVOID);
                return S_OK as HRESULT;
            }
            data = new_data;
        }

        hr = IStream_Read(
            stream,
            data.add(data_size as usize) as *mut ::core::ffi::c_void,
            subblock_size as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 as HRESULT || bytesread != subblock_size as ULONG {
            CoTaskMemFree(data as LPVOID);
            return S_OK as HRESULT;
        }
        data_size = data_size.wrapping_add(subblock_size as ULONG);
    }

    *data.add(data_size as usize) = 0 as ::core::ffi::c_char;

    result = calloc(
        (1 as SIZE_T) as u32,
        (core::mem::size_of::<MetadataItem>() as SIZE_T) as u32,
    ) as *mut MetadataItem;
    if result.is_null() {
        CoTaskMemFree(data as LPVOID);
        return E_OUTOFMEMORY as HRESULT;
    }

    PropVariantInit!(core::ptr::addr_of_mut!((*result).schema));
    PropVariantInit!(core::ptr::addr_of_mut!((*result).id));
    PropVariantInit!(core::ptr::addr_of_mut!((*result).value));

    (*result).id.vt = VT_LPWSTR as VARTYPE;
    SHStrDupW(
        RUSTCONV_WSTR_70D5A066BF47.as_ptr(),
        core::ptr::addr_of_mut!((*result).id.__bindgen_anon_1.pwszVal),
    );
    (*result).value.vt = VT_LPSTR as VARTYPE;
    (*result).value.__bindgen_anon_1.pszVal = data as LPSTR;

    *items = result;
    *count = 1 as DWORD;

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn GifCommentReader_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    return MetadataReader_Create(core::ptr::addr_of!(GifCommentReader_Vtbl), iid, ppv);
}

unsafe extern "C" fn create_stream(data: *const core::ffi::c_void, data_size: core::ffi::c_int) -> *mut IStream {
    let mut hr: HRESULT;
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut hdata: HGLOBAL;
    let mut locked_data: *mut core::ffi::c_void;

    hdata = GlobalAlloc(GMEM_MOVEABLE, data_size as SIZE_T);
    if hdata.is_null() {
        return core::ptr::null_mut();
    }

    locked_data = GlobalLock(hdata) as *mut core::ffi::c_void;
    memcpy(locked_data, data, data_size as usize);
    GlobalUnlock(hdata);

    hr = CreateStreamOnHGlobal(hdata, (TRUE) as BOOL, core::ptr::addr_of_mut!(stream));
    return if hr < 0 {
        core::ptr::null_mut()
    } else {
        stream
    };
}

unsafe extern "C" fn create_metadata_reader(
    data: *const core::ffi::c_void,
    data_size: core::ffi::c_int,
    constructor: class_constructor,
    reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut metadata_reader: *mut IWICMetadataReader = core::ptr::null_mut();
    let mut persist: *mut IWICPersistStream = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();

    hr = (constructor.unwrap_unchecked())(
        core::ptr::addr_of!(IID_IWICMetadataReader),
        core::ptr::addr_of_mut!(metadata_reader) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = IWICMetadataReader_QueryInterface(
        metadata_reader,
        core::ptr::addr_of!(IID_IWICPersistStream),
        core::ptr::addr_of_mut!(persist) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        IWICMetadataReader_Release(metadata_reader);
        return hr;
    }

    stream = create_stream(data, data_size);
    IWICPersistStream_LoadEx(
        persist,
        stream,
        core::ptr::null::<GUID>(),
        WICPersistOptionDefault as core::ffi::c_int as DWORD,
    );
    IStream_Release(stream);

    IWICPersistStream_Release(persist);

    *reader = metadata_reader;
    return S_OK;
}

unsafe extern "C" fn impl_from_IWICBitmapDecoder(iface: *mut IWICBitmapDecoder) -> *mut GifDecoder {
    return (iface as *mut u8).sub(core::mem::offset_of!(GifDecoder, IWICBitmapDecoder_iface)) as *mut GifDecoder;
}

unsafe extern "C" fn impl_from_IWICMetadataBlockReader(
    iface: *mut IWICMetadataBlockReader,
) -> *mut GifDecoder {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(GifDecoder, IWICMetadataBlockReader_iface),
    ) as *mut GifDecoder;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameDecode(
    iface: *mut IWICBitmapFrameDecode,
) -> *mut GifFrameDecode {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(GifFrameDecode, IWICBitmapFrameDecode_iface),
    ) as *mut GifFrameDecode;
}

unsafe extern "C" fn frame_from_IWICMetadataBlockReader(
    iface: *mut IWICMetadataBlockReader,
) -> *mut GifFrameDecode {
    return CONTAINING_RECORD!(iface, GifFrameDecode, IWICMetadataBlockReader_iface);
}

unsafe extern "system" fn GifFrameDecode_QueryInterface(iface: *mut IWICBitmapFrameDecode, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameDecode), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IWICMetadataBlockReader), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IWICMetadataBlockReader_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn GifFrameDecode_AddRef(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    return ref_0;
}

unsafe extern "system" fn GifFrameDecode_Release(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let mut ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_ == 0 {
        IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*(*This).parent).IWICBitmapDecoder_iface));
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn GifFrameDecode_GetSize(iface: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT {
    let mut This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    *puiWidth = (*(*This).frame).ImageDesc.Width as UINT;
    *puiHeight = (*(*This).frame).ImageDesc.Height as UINT;

    return S_OK;
}

unsafe extern "system" fn GifFrameDecode_GetPixelFormat(iface: *mut IWICBitmapFrameDecode, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT {
    let _ = iface;
    memcpy(pPixelFormat as *mut core::ffi::c_void, core::ptr::addr_of!(GUID_WICPixelFormat8bppIndexed) as *const core::ffi::c_void, core::mem::size_of::<GUID>());

    return S_OK;
}

unsafe extern "system" fn GifFrameDecode_GetResolution(iface: *mut IWICBitmapFrameDecode, pDpiX: *mut f64, pDpiY: *mut f64) -> HRESULT {
    let This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let aspect_word: GifWord = (*(*(*This).parent).gif).SAspectRatio;
    let aspect: f64 = if aspect_word > 0 {
        (aspect_word as f64 + 15.0) / 64.0
    } else {
        1.0
    };

    *pDpiX = 96.0 / aspect;
    *pDpiY = 96.0;

    return S_OK;
}

unsafe extern "C" fn copy_palette(
    mut cm: *mut ColorMapObject,
    mut extensions: *mut Extensions,
    mut count: ::core::ffi::c_int,
    mut colors: *mut WICColor,
) {
    let mut i: ::core::ffi::c_int = 0;
    if !cm.is_null() {
        i = 0 as ::core::ffi::c_int;
        while i < count {
            *colors.offset(i as isize) = ((0xff000000 as ::core::ffi::c_uint)
                | (((*(*cm).Colors.offset(i as isize)).Red as ::core::ffi::c_int)
                    << (16 as ::core::ffi::c_int)) as ::core::ffi::c_uint
                | (((*(*cm).Colors.offset(i as isize)).Green as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_int)) as ::core::ffi::c_uint
                | (*(*cm).Colors.offset(i as isize)).Blue as ::core::ffi::c_uint)
                as WICColor;
            i += 1;
        }
    } else {
        *colors.offset((0 as ::core::ffi::c_int) as isize) =
            (0xff000000 as ::core::ffi::c_uint) as WICColor;
        *colors.offset((1 as ::core::ffi::c_int) as isize) =
            (0xffffffff as ::core::ffi::c_uint) as WICColor;
        i = 2 as ::core::ffi::c_int;
        while i < count {
            *colors.offset(i as isize) =
                (0xff000000 as ::core::ffi::c_uint) as WICColor;
            i += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*extensions).ExtensionBlockCount {
        let mut eb: *mut ExtensionBlock = (*extensions).ExtensionBlocks.offset(i as isize);
        if (*eb).Function == GRAPHICS_EXT_FUNC_CODE as ::core::ffi::c_int
            && (*eb).ByteCount == 8 as ::core::ffi::c_int
            && ((*(*eb).Bytes.offset(3 as isize) as ::core::ffi::c_int)
                & (1 as ::core::ffi::c_int))
                != 0
        {
            let mut trans: ::core::ffi::c_int =
                *(*eb).Bytes.offset(6 as isize) as ::core::ffi::c_uchar
                    as ::core::ffi::c_int;
            *colors.offset(trans as isize) &= 0xffffff as WICColor;
            break;
        } else {
            i += 1;
        }
    }
}

unsafe extern "system" fn GifFrameDecode_CopyPalette(
    iface: *mut IWICBitmapFrameDecode,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    let mut This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let mut colors: [WICColor; 256] = [0; 256];
    let mut cm: *mut ColorMapObject = (*(*This).frame).ImageDesc.ColorMap;
    let mut count: ::core::ffi::c_int = 0;
    TRACE!("(%p,%p)\n", iface, pIPalette);
    if !cm.is_null() {
        count = (*cm).ColorCount;
    } else {
        cm = (*(*(*This).parent).gif).SColorMap;
        count = (*(*(*This).parent).gif).SColorTableSize as ::core::ffi::c_int;
    }
    if count > 256 {
        ERR!("GIF contains %i colors???\n", count);
        return E_FAIL;
    }
    copy_palette(
        cm,
        &raw mut (*(*This).frame).Extensions,
        count,
        &raw mut colors as *mut WICColor,
    );
    return IWICPalette_InitializeCustom(
        pIPalette,
        &raw mut colors as *mut WICColor,
        count as UINT,
    );
}

unsafe extern "C" fn copy_interlaced_pixels(
    srcbuffer: *const BYTE,
    srcwidth: UINT,
    srcheight: UINT,
    srcstride: INT,
    mut rc: *const WICRect,
    dststride: UINT,
    dstbuffersize: UINT,
    dstbuffer: *mut BYTE,
) -> HRESULT {
    let mut row_offset: UINT = 0;
    let mut src: *const BYTE = core::ptr::null::<BYTE>();
    let mut dst: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut y: UINT = 0;
    let mut rect: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    if rc.is_null() {
        rect.X = 0 as INT;
        rect.Y = 0 as INT;
        rect.Width = srcwidth as INT;
        rect.Height = srcheight as INT;
        rc = core::ptr::addr_of_mut!(rect);
    } else if (*rc).X < 0 as INT
        || (*rc).Y < 0 as INT
        || ((*rc).X + (*rc).Width) as UINT > srcwidth
        || ((*rc).Y + (*rc).Height) as UINT > srcheight
    {
        return E_INVALIDARG;
    }
    if dststride < (*rc).Width as UINT {
        return E_INVALIDARG;
    }
    if dststride.wrapping_mul((*rc).Height as UINT) > dstbuffersize {
        return E_INVALIDARG;
    }
    row_offset = (*rc).X as UINT;
    dst = dstbuffer;
    y = (*rc).Y as UINT;
    while y.wrapping_sub((*rc).Y as UINT) < (*rc).Height as UINT {
        if y.wrapping_rem(8 as UINT) == 0 as UINT {
            src = srcbuffer
                .offset((srcstride as UINT).wrapping_mul(y.wrapping_div(8 as UINT)) as isize);
        } else if y.wrapping_rem(4 as UINT) == 0 as UINT {
            src = srcbuffer.offset(
                (srcstride as UINT).wrapping_mul(
                    srcheight
                        .wrapping_add(7 as UINT)
                        .wrapping_div(8 as UINT)
                        .wrapping_add(y.wrapping_div(8 as UINT)),
                ) as isize,
            );
        } else if y.wrapping_rem(2 as UINT) == 0 as UINT {
            src = srcbuffer.offset(
                (srcstride as UINT).wrapping_mul(
                    srcheight
                        .wrapping_add(3 as UINT)
                        .wrapping_div(4 as UINT)
                        .wrapping_add(y.wrapping_div(4 as UINT)),
                ) as isize,
            );
        } else {
            src = srcbuffer.offset(
                (srcstride as UINT).wrapping_mul(
                    srcheight
                        .wrapping_add(1 as UINT)
                        .wrapping_div(2 as UINT)
                        .wrapping_add(y.wrapping_div(2 as UINT)),
                ) as isize,
            );
        }
        src = src.offset(row_offset as isize);
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            (*rc).Width as size_t,
        );
        dst = dst.offset(dststride as isize);
        y = y.wrapping_add(1);
    }
    return S_OK;
}
unsafe extern "system" fn GifFrameDecode_CopyPixels(
    mut iface: *mut IWICBitmapFrameDecode,
    mut prc: *const WICRect,
    mut cbStride: UINT,
    mut cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
) -> HRESULT {
    let mut This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);
    if (*(*This).frame).ImageDesc.Interlace != 0 {
        return copy_interlaced_pixels(
            (*(*This).frame).RasterBits,
            (*(*This).frame).ImageDesc.Width as UINT,
            (*(*This).frame).ImageDesc.Height as UINT,
            (*(*This).frame).ImageDesc.Width as INT,
            prc,
            cbStride,
            cbBufferSize,
            pbBuffer,
        );
    } else {
        return copy_pixels(
            8 as UINT,
            (*(*This).frame).RasterBits,
            (*(*This).frame).ImageDesc.Width as UINT,
            (*(*This).frame).ImageDesc.Height as UINT,
            (*(*This).frame).ImageDesc.Width as INT,
            prc,
            cbStride,
            cbBufferSize,
            pbBuffer,
        );
    };
}

unsafe extern "system" fn GifFrameDecode_GetMetadataQueryReader(iface: *mut IWICBitmapFrameDecode, ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader) -> HRESULT {
    let mut This: *mut GifFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    if ppIMetadataQueryReader.is_null() {
        return E_INVALIDARG;
    }

    return MetadataQueryReader_CreateInstance(core::ptr::addr_of_mut!((*This).IWICMetadataBlockReader_iface), core::ptr::null_mut(), ppIMetadataQueryReader);
}
unsafe extern "system" fn GifFrameDecode_GetColorContexts(
    iface: *mut IWICBitmapFrameDecode,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn GifFrameDecode_GetThumbnail(
    iface: *mut IWICBitmapFrameDecode,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIThumbnail);
    WINCODEC_ERR_CODECNOTHUMBNAIL
}

unsafe extern "system" fn GifFrameDecode_Block_QueryInterface(
    iface: *mut IWICMetadataBlockReader,
    iid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut GifFrameDecode = frame_from_IWICMetadataBlockReader(iface);
    return IWICBitmapFrameDecode_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface), iid, ppv);
}

unsafe extern "system" fn GifFrameDecode_Block_AddRef(iface: *mut IWICMetadataBlockReader) -> ULONG {
    let mut This: *mut GifFrameDecode = frame_from_IWICMetadataBlockReader(iface);
    return IWICBitmapFrameDecode_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface));
}

unsafe extern "system" fn GifFrameDecode_Block_Release(iface: *mut IWICMetadataBlockReader) -> ULONG {
    let mut This: *mut GifFrameDecode = frame_from_IWICMetadataBlockReader(iface);
    return IWICBitmapFrameDecode_Release(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface));
}
unsafe extern "system" fn GifFrameDecode_Block_GetContainerFormat(
    mut iface: *mut IWICMetadataBlockReader,
    mut guid: *mut GUID,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, guid);
    if guid.is_null() {
        return E_INVALIDARG;
    }
    *guid = GUID_ContainerFormatGif;
    return S_OK;
}

unsafe extern "system" fn GifFrameDecode_Block_GetCount(iface: *mut IWICMetadataBlockReader, count: *mut UINT) -> HRESULT {
    let mut This: *mut GifFrameDecode = frame_from_IWICMetadataBlockReader(iface);

    if count.is_null() { return E_INVALIDARG; }

    *count = ((*(*This).frame).Extensions.ExtensionBlockCount + 1) as UINT;
    return S_OK;
}

unsafe extern "C" fn create_IMD_metadata_reader(
    mut This: *mut GifFrameDecode,
    mut reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut metadata_reader: *mut IWICMetadataReader = core::ptr::null_mut();
    let mut persist: *mut IWICPersistStream = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut IMD_data: image_descriptor = image_descriptor {
        left: 0,
        top: 0,
        width: 0,
        height: 0,
        packed: 0,
    };

    /* FIXME: Use IWICComponentFactory_CreateMetadataReader once it's implemented */

    hr = IMDReader_CreateInstance(
        core::ptr::addr_of!(IID_IWICMetadataReader),
        core::ptr::addr_of_mut!(metadata_reader) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = IWICMetadataReader_QueryInterface(
        metadata_reader,
        core::ptr::addr_of!(IID_IWICPersistStream),
        core::ptr::addr_of_mut!(persist) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        IWICMetadataReader_Release(metadata_reader);
        return hr;
    }

    /* recreate IMD structure from GIF decoder data */
    IMD_data.left = (*(*This).frame).ImageDesc.Left as USHORT;
    IMD_data.top = (*(*This).frame).ImageDesc.Top as USHORT;
    IMD_data.width = (*(*This).frame).ImageDesc.Width as USHORT;
    IMD_data.height = (*(*This).frame).ImageDesc.Height as USHORT;
    IMD_data.packed = 0 as BYTE;
    /* interlace_flag */
    IMD_data.packed = (IMD_data.packed as core::ffi::c_int
        | if (*(*This).frame).ImageDesc.Interlace != 0 {
            (1 as core::ffi::c_int) << 6
        } else {
            0 as core::ffi::c_int
        }) as BYTE;
    if !(*(*This).frame).ImageDesc.ColorMap.is_null() {
        /* local_color_table_flag */
        IMD_data.packed = (IMD_data.packed as core::ffi::c_int
            | (1 as core::ffi::c_int) << 7)
            as BYTE;
        /* local_color_table_size */
        IMD_data.packed = (IMD_data.packed as core::ffi::c_int
            | ((*(*(*This).frame).ImageDesc.ColorMap).BitsPerPixel - 1))
            as BYTE;
        /* sort_flag */
        IMD_data.packed = (IMD_data.packed as core::ffi::c_int
            | if (*(*(*This).frame).ImageDesc.ColorMap).SortFlag != 0 {
                0x20 as core::ffi::c_int
            } else {
                0 as core::ffi::c_int
            }) as BYTE;
    }

    stream = create_stream(
        core::ptr::addr_of!(IMD_data) as *const core::ffi::c_void,
        core::mem::size_of::<image_descriptor>() as core::ffi::c_int,
    );
    IWICPersistStream_LoadEx(
        persist,
        stream,
        core::ptr::null::<GUID>(),
        WICPersistOptionDefault as DWORD,
    );
    IStream_Release(stream);

    IWICPersistStream_Release(persist);

    *reader = metadata_reader;
    return S_OK;
}

unsafe extern "system" fn GifFrameDecode_Block_GetReaderByIndex(
    iface: *mut IWICMetadataBlockReader,
    index: UINT,
    reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    let This: *mut GifFrameDecode = frame_from_IWICMetadataBlockReader(iface);
    let mut constructor: class_constructor;
    let mut ext: *mut ExtensionBlock;
    let mut data: *const ::core::ffi::c_void;
    let mut data_size: ::core::ffi::c_int;

    TRACE!("(%p,%u,%p)\n", iface, index, reader);

    if reader.is_null() {
        return E_INVALIDARG;
    }

    if index == 0 as UINT {
        return create_IMD_metadata_reader(This, reader);
    }

    if index >= ((*(*This).frame).Extensions.ExtensionBlockCount + 1 as ::core::ffi::c_int) as UINT {
        return E_INVALIDARG;
    }

    ext = (*(*This).frame)
        .Extensions
        .ExtensionBlocks
        .offset(index as isize)
        .offset(-(1 as isize));
    if (*ext).Function == GRAPHICS_EXT_FUNC_CODE as _ {
        constructor = Some(
            GCEReader_CreateInstance
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ) as class_constructor;
        data = (*ext).Bytes.offset(3 as isize) as *const ::core::ffi::c_void;
        data_size = (*ext).ByteCount - 4 as ::core::ffi::c_int;
    } else if (*ext).Function == COMMENT_EXT_FUNC_CODE as _ {
        constructor = Some(
            GifCommentReader_CreateInstance
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ) as class_constructor;
        data = (*ext).Bytes as *const ::core::ffi::c_void;
        data_size = (*ext).ByteCount;
    } else {
        constructor = Some(
            UnknownMetadataReader_CreateInstance
                as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
        ) as class_constructor;
        data = (*ext).Bytes as *const ::core::ffi::c_void;
        data_size = (*ext).ByteCount;
    }

    return create_metadata_reader(data, data_size, constructor, reader);
}
unsafe extern "system" fn GifFrameDecode_Block_GetEnumerator(
    iface: *mut IWICMetadataBlockReader,
    enumerator: *mut *mut IEnumUnknown,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, enumerator);
    E_NOTIMPL
}

unsafe extern "system" fn GifDecoder_QueryInterface(iface: *mut IWICBitmapDecoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);

    TRACE!("(%p,%s,%p)\n", iface, debugstr_guid(iid), ppv);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapDecoder), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(core::ptr::addr_of!(IID_IWICMetadataBlockReader), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICMetadataBlockReader_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn GifDecoder_AddRef(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_);

    return ref_;
}

unsafe extern "system" fn GifDecoder_Release(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface) as *mut GifDecoder;
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
            DGifCloseFile((*This).gif);
        }
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn GifDecoder_QueryCapability(
    iface: *mut IWICBitmapDecoder,
    stream: *mut IStream,
    capability: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT;

    TRACE!("(%p,%p,%p)\n", iface, stream, capability);

    if stream.is_null() || capability.is_null() {
        return E_INVALIDARG;
    }

    hr = IWICBitmapDecoder_Initialize(iface, stream, (WICDecodeMetadataCacheOnDemand) as WICDecodeOptions);
    if hr != S_OK {
        return hr;
    }

    *capability = (WICBitmapDecoderCapabilityCanDecodeAllImages
        | WICBitmapDecoderCapabilityCanDecodeSomeImages
        | WICBitmapDecoderCapabilityCanEnumerateMetadata) as DWORD;
    return S_OK;
}

unsafe extern "C" fn _gif_inputfunc(gif: *mut GifFileType, data: *mut GifByteType, len: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut stream: *mut IStream = (*gif).UserData as *mut IStream;
    let mut bytesread: ULONG = 0;
    let mut hr: HRESULT = 0;

    if stream.is_null() {
        ERR!("attempting to read file after initialization\n");
        return 0;
    }

    hr = IStream_Read(
        stream,
        data as *mut ::core::ffi::c_void,
        len as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if hr < 0 {
        bytesread = 0;
    }
    return bytesread as ::core::ffi::c_int;
}

unsafe extern "system" fn GifDecoder_Initialize(iface: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT {
    let mut This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut ret: i32;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if (*This).initialized != 0 || !(*This).gif.is_null() {
        WARN!("already initialized\n");
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return WINCODEC_ERR_WRONGSTATE;
    }

    /* seek to start of stream */
    seek.QuadPart = 0;
    IStream_Seek(pIStream, seek, STREAM_SEEK_SET, core::ptr::null_mut());

    /* read all data from the stream */
    (*This).gif = DGifOpen(pIStream as *mut core::ffi::c_void, Some(_gif_inputfunc));
    if (*This).gif.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return E_FAIL;
    }

    ret = DGifSlurp((*This).gif);
    if ret == (GIF_ERROR as i32) {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        return E_FAIL;
    }

    /* make sure we don't use the stream after this method returns */
    (*(*This).gif).UserData = core::ptr::null_mut();

    seek.QuadPart = 0;
    IStream_Seek(pIStream, seek, STREAM_SEEK_SET, core::ptr::null_mut());
    IStream_Read(
        pIStream,
        core::ptr::addr_of_mut!((*This).LSD_data) as *mut BYTE as *mut core::ffi::c_void,
        core::mem::size_of::<[BYTE; 13]>() as ULONG,
        core::ptr::null_mut(),
    );

    (*This).stream = pIStream;
    IStream_AddRef((*This).stream);

    (*This).initialized = (TRUE as i32);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return S_OK;
}
unsafe extern "system" fn GifDecoder_GetContainerFormat(
    iface: *mut IWICBitmapDecoder,
    pguidContainerFormat: *mut GUID,
) -> HRESULT {
    memcpy(
        pguidContainerFormat as *mut core::ffi::c_void,
        core::ptr::addr_of!(GUID_ContainerFormatGif) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
    return S_OK;
}

unsafe extern "system" fn GifDecoder_GetDecoderInfo(
    iface: *mut IWICBitmapDecoder,
    ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo,
) -> HRESULT {
    return get_decoder_info(core::ptr::addr_of!(CLSID_WICGifDecoder), ppIDecoderInfo);
}

unsafe extern "system" fn GifDecoder_CopyPalette(iface: *mut IWICBitmapDecoder, palette: *mut IWICPalette) -> HRESULT {
    let This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut colors: [WICColor; 256] = [0; 256];
    let mut cm: *mut ColorMapObject;
    let mut count: i32;

    if (*This).gif.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    cm = (*(*This).gif).SColorMap;
    count = (*(*This).gif).SColorTableSize as i32;

    if count > 256 as i32 {
        ERR!("GIF contains invalid number of colors: %d\n", count);
        return E_FAIL;
    }

    copy_palette(
        cm,
        core::ptr::addr_of_mut!((*(*(*This).gif).SavedImages.offset((*This).current_frame as isize)).Extensions),
        count,
        colors.as_mut_ptr(),
    );

    return IWICPalette_InitializeCustom(palette, colors.as_mut_ptr(), count as UINT);
}

unsafe extern "system" fn GifDecoder_GetMetadataQueryReader(iface: *mut IWICBitmapDecoder, ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader) -> HRESULT {
    let This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);

    if ppIMetadataQueryReader.is_null() { return E_INVALIDARG; }

    return MetadataQueryReader_CreateInstance(core::ptr::addr_of_mut!((*This).IWICMetadataBlockReader_iface), core::ptr::null_mut(), ppIMetadataQueryReader);
}
unsafe extern "system" fn GifDecoder_GetPreview(
    iface: *mut IWICBitmapDecoder,
    ppIBitmapSource: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIBitmapSource);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn GifDecoder_GetColorContexts(
    iface: *mut IWICBitmapDecoder,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppIColorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn GifDecoder_GetThumbnail(
    iface: *mut IWICBitmapDecoder,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIThumbnail);
    WINCODEC_ERR_CODECNOTHUMBNAIL
}
unsafe extern "system" fn GifDecoder_GetFrameCount(
    mut iface: *mut IWICBitmapDecoder,
    mut pCount: *mut UINT,
) -> HRESULT {
    let mut This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);
    if pCount.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    *pCount = (if !(*This).gif.is_null() {
        (*(*This).gif).ImageCount
    } else {
        0
    }) as UINT;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    WINE_TRACE!("(%p) <-- %d\n", iface, *pCount);
    return S_OK;
}

unsafe extern "system" fn GifDecoder_GetFrame(
    iface: *mut IWICBitmapDecoder,
    index: UINT,
    ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode,
) -> HRESULT {
    let mut This: *mut GifDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut result: *mut GifFrameDecode = core::ptr::null_mut::<GifFrameDecode>();
    WINE_TRACE!("(%p,%u,%p)\n", iface, index, ppIBitmapFrame);
    if (*This).initialized == 0 {
        return WINCODEC_ERR_FRAMEMISSING;
    }
    if index >= (*(*This).gif).ImageCount as UINT {
        return E_INVALIDARG;
    }
    result = malloc(core::mem::size_of::<GifFrameDecode>() as size_t) as *mut GifFrameDecode;
    if result.is_null() {
        return E_OUTOFMEMORY;
    }
    (*result).IWICBitmapFrameDecode_iface.lpVtbl = &raw const GifFrameDecode_Vtbl;
    (*result).IWICMetadataBlockReader_iface.lpVtbl = &raw const GifFrameDecode_BlockVtbl;
    (*result).ref_ = 1;
    (*result).frame =
        (*(*This).gif).SavedImages.offset(index as isize) as *mut SavedImage as *mut SavedImage;
    IWICBitmapDecoder_AddRef(iface);
    (*result).parent = This;
    (*This).current_frame = index;
    *ppIBitmapFrame = &raw mut (*result).IWICBitmapFrameDecode_iface;
    return S_OK;
}

unsafe extern "system" fn GifDecoder_Block_QueryInterface(iface: *mut IWICMetadataBlockReader, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut GifDecoder = impl_from_IWICMetadataBlockReader(iface);
    return IWICBitmapDecoder_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface), iid, ppv);
}
unsafe extern "system" fn GifDecoder_Block_AddRef(iface: *mut IWICMetadataBlockReader) -> ULONG {
    let This: *mut GifDecoder = impl_from_IWICMetadataBlockReader(iface);
    return IWICBitmapDecoder_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}

unsafe extern "system" fn GifDecoder_Block_Release(iface: *mut IWICMetadataBlockReader) -> ULONG {
    let This: *mut GifDecoder = impl_from_IWICMetadataBlockReader(iface);
    return IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}

unsafe extern "system" fn GifDecoder_Block_GetContainerFormat(iface: *mut IWICMetadataBlockReader, guid: *mut GUID) -> HRESULT {
    TRACE!("(%p,%p)\n", iface, guid);

    if guid.is_null() { return E_INVALIDARG; }

    *guid = GUID_ContainerFormatGif;
    return S_OK;
}

unsafe extern "system" fn GifDecoder_Block_GetCount(
    iface: *mut IWICMetadataBlockReader,
    count: *mut UINT,
) -> HRESULT {
    let This: *mut GifDecoder = impl_from_IWICMetadataBlockReader(iface);

    if count.is_null() {
        return E_INVALIDARG;
    }

    *count = ((*(*This).gif).Extensions.ExtensionBlockCount + 1) as UINT;
    return S_OK;
}

unsafe extern "system" fn GifDecoder_Block_GetReaderByIndex(iface: *mut IWICMetadataBlockReader, index: UINT, reader: *mut *mut IWICMetadataReader) -> HRESULT {
    let This: *mut GifDecoder = impl_from_IWICMetadataBlockReader(iface);
    let mut i: ::core::ffi::c_int = 0;

    TRACE!("(%p,%u,%p)\n", iface, index, reader);

    if reader.is_null() {
        return E_INVALIDARG;
    }

    if index == 0 as UINT {
        return create_metadata_reader(
            core::ptr::addr_of_mut!((*This).LSD_data) as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[BYTE; 13]>() as ::core::ffi::c_int,
            Some(
                LSDReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ),
            reader,
        );
    }

    i = 0 as ::core::ffi::c_int;
    while i < (*(*This).gif).Extensions.ExtensionBlockCount {
        let mut constructor: class_constructor = None;

        if index != (i + 1) as UINT {
            i += 1;
            continue;
        }

        if (*(*(*This).gif).Extensions.ExtensionBlocks.offset(i as isize)).Function == (APPLICATION_EXT_FUNC_CODE as i32) {
            constructor = Some(
                APEReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ) as class_constructor;
        } else if (*(*(*This).gif).Extensions.ExtensionBlocks.offset(i as isize)).Function == (COMMENT_EXT_FUNC_CODE as i32) {
            constructor = Some(
                GifCommentReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ) as class_constructor;
        } else {
            constructor = Some(
                UnknownMetadataReader_CreateInstance
                    as unsafe extern "C" fn(*const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
            ) as class_constructor;
        }

        return create_metadata_reader(
            (*(*(*This).gif).Extensions.ExtensionBlocks.offset(i as isize)).Bytes as *const ::core::ffi::c_void,
            (*(*(*This).gif).Extensions.ExtensionBlocks.offset(i as isize)).ByteCount,
            constructor,
            reader,
        );
    }

    return E_INVALIDARG;
}
unsafe extern "system" fn GifDecoder_Block_GetEnumerator(
    iface: *mut IWICMetadataBlockReader,
    enumerator: *mut *mut IEnumUnknown,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, enumerator);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn GifDecoder_CreateInstance(iid: *const IID, mut ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut GifDecoder = ::core::ptr::null_mut::<GifDecoder>();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("(%s,%p)\n", debugstr_guid(iid as *const _GUID), ppv);
    *ppv = core::ptr::null_mut();
    This = malloc(core::mem::size_of::<GifDecoder>() as size_t) as *mut GifDecoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IWICBitmapDecoder_iface.lpVtbl = &raw const GifDecoder_Vtbl;
    (*This).IWICMetadataBlockReader_iface.lpVtbl = &raw const GifDecoder_BlockVtbl;
    (*This).stream = core::ptr::null_mut::<IStream>();
    (*This).ref_ = 1 as LONG;
    (*This).initialized = FALSE as BOOL;
    (*This).gif = core::ptr::null_mut::<GifFileType>();
    (*This).current_frame = 0 as UINT;
    {
        InitializeCriticalSection(&raw mut (*This).lock);
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": GifDecoder.lock").as_ptr() as DWORD_PTR;
    ret = IWICBitmapDecoder_QueryInterface(&raw mut (*This).IWICBitmapDecoder_iface, iid, ppv);
    IWICBitmapDecoder_Release(&raw mut (*This).IWICBitmapDecoder_iface);
    return ret;
}

unsafe extern "C" fn impl_from_IWICBitmapEncoder(iface: *mut IWICBitmapEncoder) -> *mut GifEncoder {
    return (iface as *mut u8).sub(core::mem::offset_of!(GifEncoder, IWICBitmapEncoder_iface)) as *mut GifEncoder;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameEncode(
    iface: *mut IWICBitmapFrameEncode,
) -> *mut GifFrameEncode {
    return CONTAINING_RECORD!(iface, GifFrameEncode, IWICBitmapFrameEncode_iface);
}

unsafe extern "C" fn impl_from_IWICMetadataBlockWriter(
    iface: *mut IWICMetadataBlockWriter,
) -> *mut GifFrameEncode {
    return CONTAINING_RECORD!(iface, GifFrameEncode, IWICMetadataBlockWriter_iface);
}

unsafe extern "system" fn GifFrameEncode_QueryInterface(iface: *mut IWICBitmapFrameEncode, iid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    let encoder: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameEncode), iid) != 0
    {
        *ppv = iface as *mut c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IWICMetadataBlockWriter), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*encoder).IWICMetadataBlockWriter_iface) as *mut c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn GifFrameEncode_AddRef(iface: *mut IWICBitmapFrameEncode) -> ULONG {
    let This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut i32
    ) as ULONG;
    WINE_TRACE!("%p -> %lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn GifFrameEncode_Release(mut iface: *mut IWICBitmapFrameEncode) -> ULONG {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("%p -> %lu\n", iface, ref_0);
    if ref_0 == 0 {
        IWICBitmapEncoder_Release(core::ptr::addr_of_mut!(
            (*(*This).encoder).IWICBitmapEncoder_iface
        ));
        free((*This).image_data as *mut ::core::ffi::c_void);
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn GifFrameEncode_Initialize(iface: *mut IWICBitmapFrameEncode, options: *mut IPropertyBag2) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).encoder).lock));

    if (*This).initialized == 0 {
        (*This).initialized = (TRUE as i32);
        hr = S_OK;
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).encoder).lock));

    return hr;
}
unsafe extern "system" fn GifFrameEncode_SetSize(iface: *mut IWICBitmapFrameEncode, width: UINT, height: UINT) -> HRESULT {
    let This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    if width == 0 || height == 0 { return E_INVALIDARG; }

    EnterCriticalSection(&raw mut (*(*This).encoder).lock);

    if (*This).initialized != 0 {
        free((*This).image_data as *mut core::ffi::c_void);

        (*This).image_data = malloc(width.wrapping_mul(height) as usize) as *mut BYTE;
        if !(*This).image_data.is_null() {
            (*This).width = width;
            (*This).height = height;
            hr = S_OK;
        } else {
            hr = E_OUTOFMEMORY;
        }
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(&raw mut (*(*This).encoder).lock);

    return hr;
}

unsafe extern "system" fn GifFrameEncode_SetResolution(iface: *mut IWICBitmapFrameEncode, xres: f64, yres: f64) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(&raw mut (*(*This).encoder).lock);

    if (*This).initialized != 0 {
        (*This).xres = xres;
        (*This).yres = yres;
        hr = S_OK;
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(&raw mut (*(*This).encoder).lock);

    return hr;
}
unsafe extern "system" fn GifFrameEncode_SetPixelFormat(
    mut iface: *mut IWICBitmapFrameEncode,
    mut format: *mut WICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    if format.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut (*(*This).encoder).lock);

    if (*This).initialized != 0 {
        *format = GUID_WICPixelFormat8bppIndexed as WICPixelFormatGUID;
        hr = S_OK;
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(&raw mut (*(*This).encoder).lock);

    return hr;
}
unsafe extern "system" fn GifFrameEncode_SetColorContexts(
    iface: *mut IWICBitmapFrameEncode,
    count: UINT,
    context: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("%p,%u,%p: stub\n", iface, count, context);
    E_NOTIMPL
}

unsafe extern "system" fn GifFrameEncode_SetPalette(
    mut iface: *mut IWICBitmapFrameEncode,
    mut palette: *mut IWICPalette,
) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;
    WINE_TRACE!("%p,%p\n", iface, palette);
    if palette.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).encoder).lock));
    if (*This).initialized != 0 {
        hr = IWICPalette_GetColors(
            palette,
            256,
            core::ptr::addr_of_mut!((*This).palette) as *mut WICColor,
            core::ptr::addr_of_mut!((*This).colors),
        );
    } else {
        hr = WINCODEC_ERR_NOTINITIALIZED;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).encoder).lock));
    return hr;
}
unsafe extern "system" fn GifFrameEncode_SetThumbnail(
    iface: *mut IWICBitmapFrameEncode,
    thumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    // FIXME("%p,%p: stub\n", iface, thumbnail);
    E_NOTIMPL
}
unsafe extern "system" fn GifFrameEncode_WritePixels(
    mut iface: *mut IWICBitmapFrameEncode,
    mut lines: UINT,
    mut stride: UINT,
    mut size: UINT,
    mut pixels: *mut BYTE,
) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT = 0;
    TRACE!("%p,%u,%u,%u,%p\n", iface, lines, stride, size, pixels);
    if pixels.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*(*This).encoder).lock);
    if (*This).initialized != 0 && !(*This).image_data.is_null() {
        if (*This).lines.wrapping_add(lines) <= (*This).height {
            let mut i: UINT = 0;
            let mut src: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
            let mut dst: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
            src = pixels;
            dst = (*This)
                .image_data
                .offset((*This).lines.wrapping_mul((*This).width) as isize);
            i = 0;
            while i < lines {
                memcpy(
                    dst as *mut core::ffi::c_void,
                    src as *const core::ffi::c_void,
                    (*This).width as usize,
                );
                src = src.offset(stride as isize);
                dst = dst.offset((*This).width as isize);
                i = i.wrapping_add(1);
            }
            (*This).lines = (*This).lines.wrapping_add(lines);
            hr = S_OK;
        } else {
            hr = E_INVALIDARG;
        }
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }
    LeaveCriticalSection(&raw mut (*(*This).encoder).lock);
    return hr;
}

unsafe extern "system" fn GifFrameEncode_WriteSource(iface: *mut IWICBitmapFrameEncode, source: *mut IWICBitmapSource, rc: *mut WICRect) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    WINE_TRACE!("%p,%p,%p\n", iface, source, rc);

    if source.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).encoder).lock));

    if (*This).initialized != 0 {
        let format: *const GUID = core::ptr::addr_of!(GUID_WICPixelFormat8bppIndexed);

        hr = configure_write_source(
            iface,
            source,
            rc,
            format as *const WICPixelFormatGUID,
            (*This).width as INT,
            (*This).height as INT,
            (*This).xres,
            (*This).yres,
        );
        if hr == S_OK {
            hr = write_source(
                iface,
                source,
                rc,
                format as *const WICPixelFormatGUID,
                8 as UINT,
                ((*This).colors == 0) as ::core::ffi::c_int,
                (*This).width as INT,
                (*This).height as INT,
            );
        }
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).encoder).lock));
    return hr;
}

unsafe extern "C" fn lzw_output_code(state: *mut lzw_state, code: ::core::ffi::c_short) -> ::core::ffi::c_int {
    (*state).bits_buf |= ((code as ::core::ffi::c_int) << (*state).bits_count) as ::core::ffi::c_uint;
    (*state).bits_count += (*state).code_bits as ::core::ffi::c_int;
    while (*state).bits_count >= 8 {
        let mut byte: ::core::ffi::c_uchar = (*state).bits_buf as ::core::ffi::c_uchar;
        if (*state).user_write_data.unwrap_unchecked()(
            (*state).user_ptr,
            core::ptr::addr_of_mut!(byte) as *mut ::core::ffi::c_void,
            1,
        ) != 1
        {
            return 0;
        }
        (*state).bits_buf >>= 8;
        (*state).bits_count -= 8;
    }

    return 1;
}

unsafe extern "C" fn lzw_output_clear_code(state: *mut lzw_state) -> core::ffi::c_int {
    return lzw_output_code(state, (*state).clear_code);
}

unsafe extern "C" fn lzw_output_eof_code(state: *mut lzw_state) -> ::core::ffi::c_int {
    return lzw_output_code(state, (*state).eof_code);
}

unsafe extern "C" fn lzw_flush_bits(state: *mut lzw_state) -> ::core::ffi::c_int {
    let mut byte: ::core::ffi::c_uchar = 0;
    while (*state).bits_count >= 8 {
        byte = (*state).bits_buf as ::core::ffi::c_uchar;
        if (*state).user_write_data.unwrap_unchecked()(
            (*state).user_ptr,
            ::core::ptr::addr_of_mut!(byte) as *mut ::core::ffi::c_void,
            1,
        ) != 1
        {
            return 0;
        }
        (*state).bits_buf >>= 8;
        (*state).bits_count -= 8;
    }

    if (*state).bits_count != 0 {
        static mask: [::core::ffi::c_char; 8] = [
            0x00,
            0x01,
            0x03,
            0x07,
            0x0f,
            0x1f,
            0x3f,
            0x7f,
        ];

        byte = (((*state).bits_buf as ::core::ffi::c_uchar as ::core::ffi::c_int)
            & (mask[(*state).bits_count as usize] as ::core::ffi::c_int))
            as ::core::ffi::c_uchar;
        if (*state).user_write_data.unwrap_unchecked()(
            (*state).user_ptr,
            ::core::ptr::addr_of_mut!(byte) as *mut ::core::ffi::c_void,
            1,
        ) != 1
        {
            return 0;
        }
    }

    (*state).bits_buf = 0;
    (*state).bits_count = 0;

    return 1;
}

unsafe extern "C" fn lzw_dict_reset(state: *mut lzw_state) {
    let mut i: i32 = 0;
    (*state).code_bits = ((*state).init_code_bits as i32 + 1) as i16;
    (*state).next_code = (((1 as i32) << ((*state).init_code_bits as i32)) + 2) as i16;
    i = 0;
    while i < LZW_DICT_SIZE as i32 {
        (*state).dict.prefix[i as usize] = ((1 as i32) << 12) as i16; /* impossible LZW code value */
        (*state).dict.suffix[i as usize] = 0 as u8;
        i += 1;
    }
}

unsafe extern "C" fn lzw_state_init(
    state: *mut lzw_state,
    init_code_bits: ::core::ffi::c_short,
    user_write_data: *mut ::core::ffi::c_void,
    user_ptr: *mut ::core::ffi::c_void,
) {
    (*state).init_code_bits = init_code_bits;
    (*state).clear_code = (1 as ::core::ffi::c_int)
        .wrapping_shl(init_code_bits as ::core::ffi::c_uint) as ::core::ffi::c_short;
    (*state).eof_code = ((*state).clear_code as ::core::ffi::c_int
        + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
    (*state).bits_buf = 0 as ::core::ffi::c_uint;
    (*state).bits_count = 0 as ::core::ffi::c_int;
    (*state).user_write_data = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut ::core::ffi::c_void,
                ::core::ffi::c_int,
            ) -> ::core::ffi::c_int,
        >,
    >(user_write_data);
    (*state).user_ptr = user_ptr;
    lzw_dict_reset(state);
}

unsafe extern "C" fn lzw_dict_add(mut state: *mut lzw_state, mut prefix: i16, mut suffix: u8) -> i32 {
    if ((*state).next_code as i32) < LZW_DICT_SIZE as i32 {
        (*state).dict.prefix[(*state).next_code as usize] = prefix;
        (*state).dict.suffix[(*state).next_code as usize] = suffix;

        if (((*state).next_code as i32) & ((*state).next_code as i32 - 1)) == 0 {
            (*state).code_bits += 1;
        }

        (*state).next_code += 1;
        return (*state).next_code as i32;
    }

    return -(1);
}

unsafe extern "C" fn lzw_dict_lookup(state: *const lzw_state, prefix: i16, suffix: u8) -> i16 {
    let mut i: i16 = 0 as i16;
    while i < (*state).next_code {
        if (*state).dict.prefix[i as usize] == prefix && (*state).dict.suffix[i as usize] == suffix {
            return i;
        }
        i += 1;
    }

    return -(1 as i16);
}

unsafe extern "C" fn write_byte(mut out: *mut output_stream, mut byte: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if (*out).gif_block.len as ::core::ffi::c_int == 255 {
        if IStream_Write(
            (*out).out,
            core::ptr::addr_of_mut!((*out).gif_block) as *const ::core::ffi::c_void,
            core::mem::size_of::<output_stream_gif_block>() as ULONG,
            core::ptr::null_mut(),
        ) != S_OK
        {
            return 0;
        }
        (*out).gif_block.len = 0 as ::core::ffi::c_uchar;
    }
    let fresh21 = (*out).gif_block.len;
    (*out).gif_block.len = (*out).gif_block.len.wrapping_add(1);
    (*(*out).gif_block.data.as_mut_ptr().add(fresh21 as usize)) = byte;
    return 1;
}

unsafe extern "C" fn write_data(
    mut user_ptr: *mut ::core::ffi::c_void,
    mut user_data: *mut ::core::ffi::c_void,
    mut length: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut data: *mut ::core::ffi::c_uchar = user_data as *mut ::core::ffi::c_uchar;
    let mut out: *mut output_stream = user_ptr as *mut output_stream;
    let mut len: ::core::ffi::c_int = length;
    loop {
        let fresh19 = len;
        len = len - 1;
        if !(fresh19 > 0 as ::core::ffi::c_int) {
            break;
        }
        let fresh20 = data;
        data = data.offset(1);
        if write_byte(out, *fresh20 as ::core::ffi::c_char) == 0 {
            return 0 as ::core::ffi::c_int;
        }
    }
    return length;
}

unsafe extern "C" fn flush_output_data(user_ptr: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let out: *mut output_stream = user_ptr as *mut output_stream;

    if (*out).gif_block.len != 0 {
        if IStream_Write(
            (*out).out,
            core::ptr::addr_of_mut!((*out).gif_block) as *const ::core::ffi::c_void,
            ((*out).gif_block.len as usize + core::mem::size_of::<::core::ffi::c_uchar>()) as ULONG,
            core::ptr::null_mut::<ULONG>(),
        ) != S_OK
        {
            return 0 as ::core::ffi::c_int;
        }
    }

    /* write GIF block terminator */
    (*out).gif_block.len = 0 as ::core::ffi::c_uchar;
    return (IStream_Write(
        (*out).out,
        core::ptr::addr_of_mut!((*out).gif_block) as *const ::core::ffi::c_void,
        core::mem::size_of::<::core::ffi::c_uchar>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    ) == S_OK) as ::core::ffi::c_int;
}

unsafe extern "C" fn read_byte(in_0: *mut input_stream, byte: *mut u8) -> i32 {
    if (*in_0).len != 0 {
        (*in_0).len = (*in_0).len.wrapping_sub(1);
        let fresh18 = (*in_0).in_;
        (*in_0).in_ = (*in_0).in_.add(1);
        *byte = *fresh18;
        return 1;
    }

    return 0;
}

/// `color_bits`: every index in `in_data` must fit in them.
unsafe extern "C" fn gif_compress(
    out_stream: *mut IStream,
    in_data: *const BYTE,
    in_size: ULONG,
    color_bits: u32,
) -> HRESULT {
    let mut in_0: input_stream = core::mem::zeroed();
    let mut out: output_stream = core::mem::zeroed();
    let mut state: lzw_state = core::mem::zeroed();
    let mut init_code_bits: core::ffi::c_short = 0;
    let mut prefix: core::ffi::c_short = 0;
    let mut code: core::ffi::c_short = 0;
    let mut suffix: core::ffi::c_uchar = 0;

    in_0.in_ = in_data;
    in_0.len = in_size as core::ffi::c_uint;

    out.gif_block.len = 0 as core::ffi::c_uchar;
    out.out = out_stream;

    suffix = color_bits.clamp(2, 8) as core::ffi::c_uchar;
    init_code_bits = suffix as core::ffi::c_short;
    if IStream_Write(
        out.out,
        core::ptr::addr_of_mut!(suffix) as *const core::ffi::c_void,
        core::mem::size_of::<core::ffi::c_uchar>() as ULONG,
        core::ptr::null_mut::<ULONG>(),
    ) != S_OK
    {
        return E_FAIL;
    }

    lzw_state_init(
        core::ptr::addr_of_mut!(state),
        init_code_bits,
        core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    core::ffi::c_int,
                ) -> core::ffi::c_int,
            >,
            *mut core::ffi::c_void,
        >(Some(
            write_data
                as unsafe extern "C" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    core::ffi::c_int,
                ) -> core::ffi::c_int,
        )),
        core::ptr::addr_of_mut!(out) as *mut core::ffi::c_void,
    );

    // C `if (!lzw_output_clear_code(&state))`: Rust's `!` on a c_int is BITWISE, nonzero for
    // both 0 and 1, so every GIF encode returned E_FAIL.
    if lzw_output_clear_code(core::ptr::addr_of_mut!(state)) == 0 {
        return E_FAIL;
    }

    if read_byte(core::ptr::addr_of_mut!(in_0), core::ptr::addr_of_mut!(suffix)) != 0 {
        prefix = suffix as core::ffi::c_short;

        while read_byte(core::ptr::addr_of_mut!(in_0), core::ptr::addr_of_mut!(suffix)) != 0 {
            code = lzw_dict_lookup(core::ptr::addr_of_mut!(state), prefix, suffix);
            if code == -1 {
                if lzw_output_code(core::ptr::addr_of_mut!(state), prefix) == 0 {
                    return E_FAIL;
                }

                if lzw_dict_add(core::ptr::addr_of_mut!(state), prefix, suffix) == -1 {
                    if lzw_output_clear_code(core::ptr::addr_of_mut!(state)) == 0 {
                        return E_FAIL;
                    }
                    lzw_dict_reset(core::ptr::addr_of_mut!(state));
                }

                prefix = suffix as core::ffi::c_short;
            } else {
                prefix = code;
            }
        }

        if lzw_output_code(core::ptr::addr_of_mut!(state), prefix) == 0 {
            return E_FAIL;
        }
        if lzw_output_eof_code(core::ptr::addr_of_mut!(state)) == 0 {
            return E_FAIL;
        }
        if lzw_flush_bits(core::ptr::addr_of_mut!(state)) == 0 {
            return E_FAIL;
        }
    }

    return if flush_output_data(core::ptr::addr_of_mut!(out) as *mut core::ffi::c_void) != 0 {
        S_OK
    } else {
        E_FAIL
    };
}
/// The graphic control extension that names the palette's first transparent colour, as Windows
/// writes it. None if all colours are opaque.
fn transparent_color(palette: &[WICColor]) -> Option<[BYTE; 8]> {
    let index = palette.iter().position(|color| color >> 24 == 0)?;
    // Introducer, label, size, "has a transparent colour", two bytes of delay, the colour, end.
    Some([0x21, 0xf9, 4, 1, 0, 0, index as BYTE, 0])
}
unsafe extern "system" fn GifFrameEncode_Commit(mut iface: *mut IWICBitmapFrameEncode) -> HRESULT {
    let mut This: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p\n", iface);
    EnterCriticalSection(&raw mut (*(*This).encoder).lock);
    if !(*This).image_data.is_null()
        && (*This).lines == (*This).height
        && (*This).committed == 0
    {
        // Without colours there is no picture to write. The C wrote a file without one and
        // reported success.
        if (*This).colors == 0 && (*(*This).encoder).colors == 0 {
            LeaveCriticalSection(&raw mut (*(*This).encoder).lock);
            return WINCODEC_ERR_PALETTEUNAVAILABLE;
        }
        let mut gif_palette: [[BYTE; 3]; 256] =
            [[0; 3]; 256];
        hr = S_OK;
        if (*(*This).encoder).info_written == 0 {
            let mut lsd: logical_screen_descriptor = logical_screen_descriptor {
                signature: [0; 6],
                width: 0,
                height: 0,
                packed: 0,
                background_color_index: 0,
                pixel_aspect_ratio: 0,
            };
            memcpy(
                &raw mut lsd.signature as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                b"GIF89a\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                6 as size_t,
            );
            lsd.width = (*This).width as USHORT;
            lsd.height = (*This).height as USHORT;
            lsd.packed = 0 as BYTE;
            if (*(*This).encoder).colors != 0 {
                lsd.packed = (lsd.packed as ::core::ffi::c_int
                    | 0x80 as ::core::ffi::c_int)
                    as BYTE;
            }
            lsd.packed = (lsd.packed as ::core::ffi::c_int
                | ((0x07 as ::core::ffi::c_int)
                    << (4 as ::core::ffi::c_int)))
                as BYTE;
            lsd.packed = (lsd.packed as ::core::ffi::c_int
                | 0x07 as ::core::ffi::c_int) as BYTE;
            lsd.background_color_index = 0 as BYTE;
            lsd.pixel_aspect_ratio = 0 as BYTE;
            hr = IStream_Write(
                (*(*This).encoder).stream,
                &raw mut lsd as *const ::core::ffi::c_void,
                ::core::mem::size_of::<logical_screen_descriptor>() as ULONG,
                ::core::ptr::null_mut::<ULONG>(),
            );
            if hr == S_OK && (*(*This).encoder).colors != 0 {
                let mut i: UINT = 0;
                memset(
                    &raw mut gif_palette as *mut [BYTE; 3] as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<[[BYTE; 3]; 256]>() as size_t,
                );
                i = 0 as UINT;
                while i < (*(*This).encoder).colors {
                    gif_palette[i as usize][0 as usize] =
                        (((*(*This).encoder).palette[i as usize]
                            >> (16 as ::core::ffi::c_int))
                            & (0xff as WICColor)) as BYTE;
                    gif_palette[i as usize][1 as usize] =
                        (((*(*This).encoder).palette[i as usize]
                            >> (8 as ::core::ffi::c_int))
                            & (0xff as WICColor)) as BYTE;
                    gif_palette[i as usize][2 as usize] =
                        ((*(*This).encoder).palette[i as usize]
                            & (0xff as WICColor)) as BYTE;
                    i = i.wrapping_add(1);
                }
                hr = IStream_Write(
                    (*(*This).encoder).stream,
                    &raw mut gif_palette as *mut [BYTE; 3] as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[[BYTE; 3]; 256]>() as ULONG,
                    ::core::ptr::null_mut::<ULONG>(),
                );
            }
            if hr == S_OK {
                (*(*This).encoder).info_written = TRUE as BOOL;
            }
        }
        if hr == S_OK {
            // The C left this out, and a transparent colour came back as an opaque one.
            let encoder = (*This).encoder;
            let (palette, colors) = if (*This).colors != 0 {
                (&(*This).palette, (*This).colors)
            } else {
                (&(*encoder).palette, (*encoder).colors)
            };
            if let Some(extension) = transparent_color(&palette[..colors.min(256) as usize]) {
                hr = IStream_Write(
                    (*encoder).stream,
                    extension.as_ptr().cast(),
                    extension.len() as ULONG,
                    core::ptr::null_mut(),
                );
            }
        }
        if hr == S_OK {
            let mut image_separator: ::core::ffi::c_char =
                0x2c as ::core::ffi::c_char;
            hr = IStream_Write(
                (*(*This).encoder).stream,
                &raw mut image_separator as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as ULONG,
                ::core::ptr::null_mut::<ULONG>(),
            );
            if hr == S_OK {
                let mut imd: image_descriptor = image_descriptor {
                    left: 0,
                    top: 0,
                    width: 0,
                    height: 0,
                    packed: 0,
                };
                imd.left = 0 as USHORT;
                imd.top = 0 as USHORT;
                imd.width = (*This).width as USHORT;
                imd.height = (*This).height as USHORT;
                imd.packed = 0 as BYTE;
                if (*This).colors != 0 {
                    imd.packed = (imd.packed as ::core::ffi::c_int
                        | 0x80 as ::core::ffi::c_int)
                        as BYTE;
                    imd.packed = (imd.packed as ::core::ffi::c_int
                        | 0x07 as ::core::ffi::c_int)
                        as BYTE;
                }
                hr = IStream_Write(
                    (*(*This).encoder).stream,
                    &raw mut imd as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<image_descriptor>() as ULONG,
                    ::core::ptr::null_mut::<ULONG>(),
                );
                if hr == S_OK && (*This).colors != 0 {
                    let mut i_0: UINT = 0;
                    memset(
                        &raw mut gif_palette as *mut [BYTE; 3] as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        ::core::mem::size_of::<[[BYTE; 3]; 256]>() as size_t,
                    );
                    i_0 = 0 as UINT;
                    while i_0 < (*This).colors {
                        gif_palette[i_0 as usize][0 as usize] =
                            (((*This).palette[i_0 as usize]
                                >> (16 as ::core::ffi::c_int))
                                & (0xff as WICColor)) as BYTE;
                        gif_palette[i_0 as usize][1 as usize] =
                            (((*This).palette[i_0 as usize]
                                >> (8 as ::core::ffi::c_int))
                                & (0xff as WICColor)) as BYTE;
                        gif_palette[i_0 as usize][2 as usize] =
                            ((*This).palette[i_0 as usize]
                                & (0xff as WICColor)) as BYTE;
                        i_0 = i_0.wrapping_add(1);
                    }
                    hr = IStream_Write(
                        (*(*This).encoder).stream,
                        &raw mut gif_palette as *mut [BYTE; 3] as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<[[BYTE; 3]; 256]>() as ULONG,
                        ::core::ptr::null_mut::<ULONG>(),
                    );
                }
                // The colours may also be the encoder's. Wine 11 derives the code size from their
                // number alone; an index past them would then not fit.
                if hr == S_OK {
                    let size = (*This).width.wrapping_mul((*This).height);
                    let largest = core::slice::from_raw_parts((*This).image_data, size as usize)
                        .iter()
                        .fold(0, |bits, &index| bits | index);
                    hr = gif_compress(
                        (*(*This).encoder).stream,
                        (*This).image_data,
                        size as ULONG,
                        u8::BITS - largest.leading_zeros(),
                    );
                    if hr == S_OK {
                        (*This).committed = TRUE as BOOL;
                    }
                }
            }
        }
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }
    LeaveCriticalSection(&raw mut (*(*This).encoder).lock);
    return hr;
}

unsafe extern "system" fn GifFrameEncode_GetMetadataQueryWriter(
    iface: *mut IWICBitmapFrameEncode,
    writer: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    let encode: *mut GifFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if writer.is_null() {
        return E_INVALIDARG;
    }

    if (*encode).initialized == 0 {
        return WINCODEC_ERR_NOTINITIALIZED;
    }

    return MetadataQueryWriter_CreateInstance(
        &raw mut (*encode).IWICMetadataBlockWriter_iface,
        core::ptr::null::<WCHAR>(),
        writer,
    );
}

unsafe extern "system" fn GifEncoder_QueryInterface(iface: *mut IWICBitmapEncoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapEncoder), iid) != 0
    {
        IWICBitmapEncoder_AddRef(iface);
        *ppv = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn GifEncoder_AddRef(mut iface: *mut IWICBitmapEncoder) -> ULONG {
    let mut This: *mut GifEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("%p -> %lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn GifEncoder_Release(iface: *mut IWICBitmapEncoder) -> ULONG {
    let This: *mut GifEncoder = impl_from_IWICBitmapEncoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_0 == 0 {
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn GifEncoder_Initialize(iface: *mut IWICBitmapEncoder, stream: *mut IStream, option: WICBitmapEncoderCacheOption) -> HRESULT {
    let mut This: *mut GifEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut hr: HRESULT;

    if stream.is_null() { return E_INVALIDARG; }

    EnterCriticalSection(&raw mut (*This).lock);

    if (*This).initialized == 0 {
        IStream_AddRef(stream);
        (*This).stream = stream;
        (*This).initialized = (TRUE as i32);
        hr = S_OK;
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(&raw mut (*This).lock);

    return hr;
}

unsafe extern "system" fn GifEncoder_GetContainerFormat(iface: *mut IWICBitmapEncoder, format: *mut GUID) -> HRESULT {
    if format.is_null() {
        return E_INVALIDARG;
    }

    *format = GUID_ContainerFormatGif;
    return S_OK;
}

unsafe extern "system" fn GifEncoder_GetEncoderInfo(iface: *mut IWICBitmapEncoder, info: *mut *mut IWICBitmapEncoderInfo) -> HRESULT {
    let mut comp_info: *mut IWICComponentInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    if info.is_null() {
        return E_INVALIDARG;
    }

    hr = CreateComponentInfo(core::ptr::addr_of!(CLSID_WICGifEncoder), core::ptr::addr_of_mut!(comp_info));
    if hr == S_OK {
        hr = IWICComponentInfo_QueryInterface(
            comp_info,
            core::ptr::addr_of!(IID_IWICBitmapEncoderInfo),
            info as *mut *mut core::ffi::c_void,
        );
        IWICComponentInfo_Release(comp_info);
    }
    return hr;
}
unsafe extern "system" fn GifEncoder_SetColorContexts(
    iface: *mut IWICBitmapEncoder,
    count: UINT,
    context: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("%p,%u,%p: stub\n", iface, count, context);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoder_SetPalette(
    mut iface: *mut IWICBitmapEncoder,
    mut palette: *mut IWICPalette,
) -> HRESULT {
    let mut This: *mut GifEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p,%p\n", iface, palette);
    if palette.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if (*This).initialized != 0 {
        hr = IWICPalette_GetColors(
            palette,
            256 as UINT,
            &raw mut (*This).palette as *mut WICColor,
            &raw mut (*This).colors,
        );
    } else {
        hr = WINCODEC_ERR_NOTINITIALIZED;
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    return hr;
}
unsafe extern "system" fn GifEncoder_SetThumbnail(
    iface: *mut IWICBitmapEncoder,
    thumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("%p,%p\n", iface, thumbnail);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn GifEncoder_SetPreview(
    iface: *mut IWICBitmapEncoder,
    preview: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("%p,%p\n", iface, preview);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn GifEncoderFrame_Block_QueryInterface(iface: *mut IWICMetadataBlockWriter, iid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut frame_encoder: *mut GifFrameEncode = impl_from_IWICMetadataBlockWriter(iface);

    return IWICBitmapFrameEncode_QueryInterface(core::ptr::addr_of_mut!((*frame_encoder).IWICBitmapFrameEncode_iface), iid, ppv);
}

unsafe extern "system" fn GifEncoderFrame_Block_AddRef(iface: *mut IWICMetadataBlockWriter) -> ULONG {
    let mut frame_encoder: *mut GifFrameEncode = impl_from_IWICMetadataBlockWriter(iface);

    return IWICBitmapFrameEncode_AddRef(core::ptr::addr_of_mut!((*frame_encoder).IWICBitmapFrameEncode_iface));
}

unsafe extern "system" fn GifEncoderFrame_Block_Release(iface: *mut IWICMetadataBlockWriter) -> ULONG {
    let frame_encoder: *mut GifFrameEncode = impl_from_IWICMetadataBlockWriter(iface);

    return IWICBitmapFrameEncode_Release(core::ptr::addr_of_mut!((*frame_encoder).IWICBitmapFrameEncode_iface));
}
unsafe extern "system" fn GifEncoderFrame_Block_GetContainerFormat(
    iface: *mut IWICMetadataBlockWriter,
    container_format: *mut GUID,
) -> HRESULT {
    // FIXME("iface %p, container_format %p stub.\n", iface, container_format);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_GetCount(
    iface: *mut IWICMetadataBlockWriter,
    count: *mut UINT,
) -> HRESULT {
    // FIXME("iface %p, count %p stub.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_GetReaderByIndex(
    iface: *mut IWICMetadataBlockWriter,
    index: UINT,
    metadata_reader: *mut *mut IWICMetadataReader,
) -> HRESULT {
    // FIXME("iface %p, index %d, metadata_reader %p stub.\n", iface, index, metadata_reader);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_GetEnumerator(
    iface: *mut IWICMetadataBlockWriter,
    enum_metadata: *mut *mut IEnumUnknown,
) -> HRESULT {
    // FIXME("iface %p, enum_metadata %p stub.\n", iface, enum_metadata);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_InitializeFromBlockReader(
    iface: *mut IWICMetadataBlockWriter,
    block_reader: *mut IWICMetadataBlockReader,
) -> HRESULT {
    // FIXME("iface %p, block_reader %p stub.\n", iface, block_reader);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_GetWriterByIndex(
    iface: *mut IWICMetadataBlockWriter,
    index: UINT,
    metadata_writer: *mut *mut IWICMetadataWriter,
) -> HRESULT {
    // FIXME("iface %p, index %u, metadata_writer %p stub.\n", iface, index, metadata_writer);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_AddWriter(
    iface: *mut IWICMetadataBlockWriter,
    metadata_writer: *mut IWICMetadataWriter,
) -> HRESULT {
    // FIXME("iface %p, metadata_writer %p stub.\n", iface, metadata_writer);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_SetWriterByIndex(
    iface: *mut IWICMetadataBlockWriter,
    index: UINT,
    metadata_writer: *mut IWICMetadataWriter,
) -> HRESULT {
    // FIXME("iface %p, index %u, metadata_writer %p stub.\n", iface, index, metadata_writer);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoderFrame_Block_RemoveWriterByIndex(
    iface: *mut IWICMetadataBlockWriter,
    index: UINT,
) -> HRESULT {
    // FIXME("iface %p, index %u stub.\n", iface, index);
    E_NOTIMPL
}
unsafe extern "system" fn GifEncoder_CreateNewFrame(
    iface: *mut IWICBitmapEncoder,
    frame: *mut *mut IWICBitmapFrameEncode,
    options: *mut *mut IPropertyBag2,
) -> HRESULT {
    let This: *mut GifEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut hr: HRESULT;

    if frame.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if (*This).initialized != 0 && (*This).committed == 0 {
        let mut ret: *mut GifFrameEncode =
            malloc(core::mem::size_of::<GifFrameEncode>() as size_t) as *mut GifFrameEncode;
        if !ret.is_null() {
            (*This).n_frames = (*This).n_frames.wrapping_add(1);

            (*ret).IWICBitmapFrameEncode_iface.lpVtbl = core::ptr::addr_of!(GifFrameEncode_Vtbl);
            (*ret).IWICMetadataBlockWriter_iface.lpVtbl = core::ptr::addr_of!(GifFrameEncode_BlockVtbl);

            (*ret).ref_ = 1;
            (*ret).encoder = This;
            (*ret).initialized = (FALSE as i32);
            (*ret).interlace = (FALSE as i32); /* FIXME: read from the properties */
            (*ret).committed = (FALSE as i32);
            (*ret).width = 0;
            (*ret).height = 0;
            (*ret).lines = 0;
            (*ret).xres = 0.0f64;
            (*ret).yres = 0.0f64;
            (*ret).colors = 0;
            (*ret).image_data = core::ptr::null_mut::<BYTE>();
            IWICBitmapEncoder_AddRef(iface);
            *frame = core::ptr::addr_of_mut!((*ret).IWICBitmapFrameEncode_iface);

            hr = S_OK;

            if !options.is_null() {
                hr = CreatePropertyBag2(core::ptr::null::<PROPBAG2>(), 0, options);
                if hr != S_OK {
                    IWICBitmapFrameEncode_Release(*frame);
                    *frame = core::ptr::null_mut::<IWICBitmapFrameEncode>();
                }
            }
        } else {
            hr = E_OUTOFMEMORY;
        }
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn GifEncoder_Commit(iface: *mut IWICBitmapEncoder) -> HRESULT {
    let mut This: *mut GifEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if (*This).initialized != 0 && (*This).committed == 0 {
        let mut gif_trailer: i8 = 0x3b;

        /* FIXME: write text, comment GIF extensions */

        hr = IStream_Write(
            (*This).stream,
            core::ptr::addr_of_mut!(gif_trailer) as *const core::ffi::c_void,
            core::mem::size_of::<i8>() as ULONG,
            core::ptr::null_mut::<ULONG>(),
        );
        if hr == S_OK {
            (*This).committed = (TRUE as i32);
        }
    } else {
        hr = WINCODEC_ERR_WRONGSTATE;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    return hr;
}
unsafe extern "system" fn GifEncoder_GetMetadataQueryWriter(
    iface: *mut IWICBitmapEncoder,
    writer: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    // FIXME("%p,%p: stub\n", iface, writer);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn GifEncoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut GifEncoder = core::ptr::null_mut();
    let mut ret: HRESULT;

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<GifEncoder>() as usize) as *mut GifEncoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapEncoder_iface.lpVtbl = core::ptr::addr_of!(GifEncoder_Vtbl);
    (*This).ref_ = 1;
    (*This).stream = core::ptr::null_mut();
    {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": GifEncoder.lock\0").as_ptr() as DWORD_PTR;
    (*This).initialized = (FALSE as i32);
    (*This).info_written = (FALSE as i32);
    (*This).committed = (FALSE as i32);
    (*This).n_frames = 0;
    (*This).colors = 0;

    ret = IWICBitmapEncoder_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapEncoder_iface), iid, ppv);
    IWICBitmapEncoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapEncoder_iface));

    return ret;
}

// COM vtable tables — generated from gifformat.c by vtbl_gen.py
/// gifformat.c:150 `static const MetadataHandlerVtbl LSDReader_Vtbl`  (slot order: rust:types_amd64.rs)
pub static mut LSDReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &CLSID_WICLSDMetadataReader,
    fnLoad: Some(load_LSD_metadata),
    fnSave: None,
    fnGetSizeMax: None,
};

/// gifformat.c:231 `static const MetadataHandlerVtbl IMDReader_Vtbl`  (slot order: rust:types_amd64.rs)
pub static mut IMDReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &CLSID_WICIMDMetadataReader,
    fnLoad: Some(load_IMD_metadata),
    fnSave: None,
    fnGetSizeMax: None,
};

/// gifformat.c:309 `static const MetadataHandlerVtbl GCEReader_Vtbl`  (slot order: rust:types_amd64.rs)
pub static mut GCEReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &CLSID_WICGCEMetadataReader,
    fnLoad: Some(load_GCE_metadata),
    fnSave: None,
    fnGetSizeMax: None,
};

/// gifformat.c:416 `static const MetadataHandlerVtbl APEReader_Vtbl`  (slot order: rust:types_amd64.rs)
pub static mut APEReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &CLSID_WICAPEMetadataReader,
    fnLoad: Some(load_APE_metadata),
    fnSave: None,
    fnGetSizeMax: None,
};

/// gifformat.c:510 `static const MetadataHandlerVtbl GifCommentReader_Vtbl`  (slot order: rust:types_amd64.rs)
pub static mut GifCommentReader_Vtbl: MetadataHandlerVtbl = MetadataHandlerVtbl {
    is_writer: 0,
    clsid: &CLSID_WICGifCommentMetadataReader,
    fnLoad: Some(load_GifComment_metadata),
    fnSave: None,
    fnGetSizeMax: None,
};

/// gifformat.c:860 `static const IWICBitmapFrameDecodeVtbl GifFrameDecode_Vtbl`  (slot order: rust:types_amd64.rs)
pub static GifFrameDecode_Vtbl: IWICBitmapFrameDecodeVtbl = IWICBitmapFrameDecodeVtbl {
    QueryInterface: Some(GifFrameDecode_QueryInterface),
    AddRef: Some(GifFrameDecode_AddRef),
    Release: Some(GifFrameDecode_Release),
    GetSize: Some(GifFrameDecode_GetSize),
    GetPixelFormat: Some(GifFrameDecode_GetPixelFormat),
    GetResolution: Some(GifFrameDecode_GetResolution),
    CopyPalette: Some(GifFrameDecode_CopyPalette),
    CopyPixels: Some(GifFrameDecode_CopyPixels),
    GetMetadataQueryReader: Some(GifFrameDecode_GetMetadataQueryReader),
    GetColorContexts: Some(GifFrameDecode_GetColorContexts),
    GetThumbnail: Some(GifFrameDecode_GetThumbnail),
};

/// gifformat.c:1014 `static const IWICMetadataBlockReaderVtbl GifFrameDecode_BlockVtbl`  (slot order: rust:types_amd64.rs)
pub static GifFrameDecode_BlockVtbl: IWICMetadataBlockReaderVtbl = IWICMetadataBlockReaderVtbl {
    QueryInterface: Some(GifFrameDecode_Block_QueryInterface),
    AddRef: Some(GifFrameDecode_Block_AddRef),
    Release: Some(GifFrameDecode_Block_Release),
    GetContainerFormat: Some(GifFrameDecode_Block_GetContainerFormat),
    GetCount: Some(GifFrameDecode_Block_GetCount),
    GetReaderByIndex: Some(GifFrameDecode_Block_GetReaderByIndex),
    GetEnumerator: Some(GifFrameDecode_Block_GetEnumerator),
};

/// gifformat.c:1289 `static const IWICBitmapDecoderVtbl GifDecoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static GifDecoder_Vtbl: IWICBitmapDecoderVtbl = IWICBitmapDecoderVtbl {
    QueryInterface: Some(GifDecoder_QueryInterface),
    AddRef: Some(GifDecoder_AddRef),
    Release: Some(GifDecoder_Release),
    QueryCapability: Some(GifDecoder_QueryCapability),
    Initialize: Some(GifDecoder_Initialize),
    GetContainerFormat: Some(GifDecoder_GetContainerFormat),
    GetDecoderInfo: Some(GifDecoder_GetDecoderInfo),
    CopyPalette: Some(GifDecoder_CopyPalette),
    GetMetadataQueryReader: Some(GifDecoder_GetMetadataQueryReader),
    GetPreview: Some(GifDecoder_GetPreview),
    GetColorContexts: Some(GifDecoder_GetColorContexts),
    GetThumbnail: Some(GifDecoder_GetThumbnail),
    GetFrameCount: Some(GifDecoder_GetFrameCount),
    GetFrame: Some(GifDecoder_GetFrame),
};

/// gifformat.c:1391 `static const IWICMetadataBlockReaderVtbl GifDecoder_BlockVtbl`  (slot order: rust:types_amd64.rs)
pub static GifDecoder_BlockVtbl: IWICMetadataBlockReaderVtbl = IWICMetadataBlockReaderVtbl {
    QueryInterface: Some(GifDecoder_Block_QueryInterface),
    AddRef: Some(GifDecoder_Block_AddRef),
    Release: Some(GifDecoder_Block_Release),
    GetContainerFormat: Some(GifDecoder_Block_GetContainerFormat),
    GetCount: Some(GifDecoder_Block_GetCount),
    GetReaderByIndex: Some(GifDecoder_Block_GetReaderByIndex),
    GetEnumerator: Some(GifDecoder_Block_GetEnumerator),
};

/// gifformat.c:2111 `static const IWICBitmapFrameEncodeVtbl GifFrameEncode_Vtbl`  (slot order: rust:types_amd64.rs)
pub static GifFrameEncode_Vtbl: IWICBitmapFrameEncodeVtbl = IWICBitmapFrameEncodeVtbl {
    QueryInterface: Some(GifFrameEncode_QueryInterface),
    AddRef: Some(GifFrameEncode_AddRef),
    Release: Some(GifFrameEncode_Release),
    Initialize: Some(GifFrameEncode_Initialize),
    SetSize: Some(GifFrameEncode_SetSize),
    SetResolution: Some(GifFrameEncode_SetResolution),
    SetPixelFormat: Some(GifFrameEncode_SetPixelFormat),
    SetColorContexts: Some(GifFrameEncode_SetColorContexts),
    SetPalette: Some(GifFrameEncode_SetPalette),
    SetThumbnail: Some(GifFrameEncode_SetThumbnail),
    WritePixels: Some(GifFrameEncode_WritePixels),
    WriteSource: Some(GifFrameEncode_WriteSource),
    Commit: Some(GifFrameEncode_Commit),
    GetMetadataQueryWriter: Some(GifFrameEncode_GetMetadataQueryWriter),
};

/// gifformat.c:2352 `static const IWICMetadataBlockWriterVtbl GifFrameEncode_BlockVtbl`  (slot order: rust:types_amd64.rs)
pub static GifFrameEncode_BlockVtbl: IWICMetadataBlockWriterVtbl = IWICMetadataBlockWriterVtbl {
    QueryInterface: Some(GifEncoderFrame_Block_QueryInterface),
    AddRef: Some(GifEncoderFrame_Block_AddRef),
    Release: Some(GifEncoderFrame_Block_Release),
    GetContainerFormat: Some(GifEncoderFrame_Block_GetContainerFormat),
    GetCount: Some(GifEncoderFrame_Block_GetCount),
    GetReaderByIndex: Some(GifEncoderFrame_Block_GetReaderByIndex),
    GetEnumerator: Some(GifEncoderFrame_Block_GetEnumerator),
    InitializeFromBlockReader: Some(GifEncoderFrame_Block_InitializeFromBlockReader),
    GetWriterByIndex: Some(GifEncoderFrame_Block_GetWriterByIndex),
    AddWriter: Some(GifEncoderFrame_Block_AddWriter),
    SetWriterByIndex: Some(GifEncoderFrame_Block_SetWriterByIndex),
    RemoveWriterByIndex: Some(GifEncoderFrame_Block_RemoveWriterByIndex),
};

/// gifformat.c:2459 `static const IWICBitmapEncoderVtbl GifEncoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static GifEncoder_Vtbl: IWICBitmapEncoderVtbl = IWICBitmapEncoderVtbl {
    QueryInterface: Some(GifEncoder_QueryInterface),
    AddRef: Some(GifEncoder_AddRef),
    Release: Some(GifEncoder_Release),
    Initialize: Some(GifEncoder_Initialize),
    GetContainerFormat: Some(GifEncoder_GetContainerFormat),
    GetEncoderInfo: Some(GifEncoder_GetEncoderInfo),
    SetColorContexts: Some(GifEncoder_SetColorContexts),
    SetPalette: Some(GifEncoder_SetPalette),
    SetThumbnail: Some(GifEncoder_SetThumbnail),
    SetPreview: Some(GifEncoder_SetPreview),
    CreateNewFrame: Some(GifEncoder_CreateNewFrame),
    Commit: Some(GifEncoder_Commit),
    GetMetadataQueryWriter: Some(GifEncoder_GetMetadataQueryWriter),
};
