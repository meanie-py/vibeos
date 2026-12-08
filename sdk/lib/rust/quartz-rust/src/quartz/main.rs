use crate::quartz::acmwrapper::acm_wrapper_create;
use crate::quartz::filesource::async_reader_create;
use crate::quartz::avidec::avi_dec_create;
use crate::quartz::dsoundrender::dsound_render_create;
use crate::quartz::filtergraph::filter_graph_create;
use crate::quartz::filtergraph::filter_graph_no_thread_create;
use crate::quartz::filtermapper::filter_mapper_create;
use crate::quartz::decoder::mpeg_audio_codec_create;
use crate::quartz::decoder::mpeg_video_codec_create;
use crate::quartz::passthrough::seeking_passthrough_create;
use crate::quartz::systemclock::system_clock_create;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1334180E7A4E: [u16; 19] = [
    0x004Du16, 0x0050, 0x0045, 0x0047, 0x0020, 0x0056, 0x0069, 0x0064, 0x0065, 0x006F,
    0x0020, 0x0044, 0x0065, 0x0063, 0x006F, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_2578CE4F7F51: [u16; 15] = [
    0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0020, 0x0052, 0x0065, 0x006E, 0x0064,
    0x0065, 0x0072, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_2BDFA26AC3B6: [u16; 13] = [
    0x0041u16, 0x0056, 0x0049, 0x0020, 0x0053, 0x0070, 0x006C, 0x0069, 0x0074, 0x0074,
    0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_602D4DE054A1: [u16; 17] = [
    0x0041u16, 0x0056, 0x0049, 0x0020, 0x0044, 0x0065, 0x0063, 0x006F, 0x006D, 0x0070,
    0x0072, 0x0065, 0x0073, 0x0073, 0x006F, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_61A113BD253E: [u16; 23] = [
    0x004Du16, 0x0050, 0x0045, 0x0047, 0x002D, 0x0049, 0x0020, 0x0053, 0x0074, 0x0072,
    0x0065, 0x0061, 0x006D, 0x0020, 0x0053, 0x0070, 0x006C, 0x0069, 0x0074, 0x0074,
    0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_630F9F4A3127: [u16; 12] = [
    0x0041u16, 0x0043, 0x004D, 0x0020, 0x0057, 0x0072, 0x0061, 0x0070, 0x0070, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_6D46E7CE0410: [u16; 21] = [
    0x0046u16, 0x0069, 0x006C, 0x0065, 0x0020, 0x0053, 0x006F, 0x0075, 0x0072, 0x0063,
    0x0065, 0x0020, 0x0028, 0x0041, 0x0073, 0x0079, 0x006E, 0x0063, 0x002E, 0x0029,
    0x0000,
];
pub static RUSTCONV_WSTR_7C1512F8FAD2: [u16; 12] = [
    0x0057u16, 0x0061, 0x0076, 0x0065, 0x0020, 0x0050, 0x0061, 0x0072, 0x0073, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_BAFFEE0CFDEC: [u16; 13] = [
    0x0045u16, 0x0072, 0x0072, 0x006F, 0x0072, 0x003A, 0x0020, 0x0030, 0x0078, 0x0025,
    0x006C, 0x0078, 0x0000,
];
pub static RUSTCONV_WSTR_F7C6D1269C39: [u16; 24] = [
    0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0020, 0x004D, 0x0069, 0x0078, 0x0069,
    0x006E, 0x0067, 0x0020, 0x0052, 0x0065, 0x006E, 0x0064, 0x0065, 0x0072, 0x0065,
    0x0072, 0x0020, 0x0039, 0x0000,
];
pub static RUSTCONV_WSTR_F84CD40AD739: [u16; 19] = [
    0x004Du16, 0x0050, 0x0045, 0x0047, 0x0020, 0x0041, 0x0075, 0x0064, 0x0069, 0x006F,
    0x0020, 0x0044, 0x0065, 0x0063, 0x006F, 0x0064, 0x0065, 0x0072, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_43 {
    pub riid: GUID,
    pub name: *const ::core::ffi::c_char,
}

static mut object_creation: [object_creation_info; 22] = unsafe {
    [
        object_creation_info {
            clsid: &raw const CLSID_ACMWrapper,
            create_instance: Some(
                acm_wrapper_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_AllocPresenter,
            create_instance: Some(
                vmr7_presenter_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_AsyncReader,
            create_instance: Some(
                async_reader_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_AudioRender,
            create_instance: Some(
                dsound_render_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_AVIDec,
            create_instance: Some(
                avi_dec_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_AviSplitter,
            create_instance: Some(
                avi_splitter_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_CMpegAudioCodec,
            create_instance: Some(
                mpeg_audio_codec_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_CMpegVideoCodec,
            create_instance: Some(
                mpeg_video_codec_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_DSoundRender,
            create_instance: Some(
                dsound_render_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_FilterGraph,
            create_instance: Some(
                filter_graph_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_FilterGraphNoThread,
            create_instance: Some(
                filter_graph_no_thread_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_FilterMapper,
            create_instance: Some(
                filter_mapper_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_FilterMapper2,
            create_instance: Some(
                filter_mapper_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_MemoryAllocator,
            create_instance: Some(
                mem_allocator_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_MPEG1Splitter,
            create_instance: Some(
                mpeg1_splitter_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_SeekingPassThru,
            create_instance: Some(
                seeking_passthrough_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_SystemClock,
            create_instance: Some(
                system_clock_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_VideoRenderer,
            create_instance: Some(
                video_renderer_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_VideoMixingRenderer,
            create_instance: Some(
                vmr7_create as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_VideoMixingRenderer9,
            create_instance: Some(
                vmr9_create as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_VideoRendererDefault,
            create_instance: Some(
                video_renderer_default_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
        object_creation_info {
            clsid: &raw const CLSID_WAVEParser,
            create_instance: Some(
                wave_parser_create
                    as unsafe extern "C" fn(*mut IUnknown, *mut *mut IUnknown) -> HRESULT,
            ),
        },
    ]
};

static mut InterfaceDesc: [C2RustUnnamed_43; 472] = [
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x9b00f101 as ::core::ffi::c_uint,
            Data2: 0x1567 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AMPROPSETID_Pin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3ed9cb31 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfd10 as ::core::ffi::c_ushort,
            Data3: 0x4ade as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CAPTION_FORMAT_ATSC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe9ca1ce7 as ::core::ffi::c_uint,
            Data2: 0x915e as ::core::ffi::c_ushort,
            Data3: 0x47be as ::core::ffi::c_ushort,
            Data4: [
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CAPTION_FORMAT_DIRECTV\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x12230db4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xff2a as ::core::ffi::c_ushort,
            Data3: 0x447e as ::core::ffi::c_ushort,
            Data4: [
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CAPTION_FORMAT_DVB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xebb1a262 as ::core::ffi::c_uint,
            Data2: 0x1158 as ::core::ffi::c_ushort,
            Data3: 0x4b99 as ::core::ffi::c_ushort,
            Data4: [
                0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CAPTION_FORMAT_ECHOSTAR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6a08cf80 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xe18 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ACMWrapper\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5f2759c0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7685 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AMovie\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe3444d16 as ::core::ffi::c_uint,
            Data2: 0x5ac4 as ::core::ffi::c_ushort,
            Data3: 0x4386 as ::core::ffi::c_ushort,
            Data4: [
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ATSCNetworkPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xdad2fdd as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5fd7 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ATSCNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd76e2820 as ::core::ffi::c_uint,
            Data2: 0x1563 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AVICo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcf49d4e0 as ::core::ffi::c_uint,
            Data2: 0x1115 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AVIDec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd3588ab0 as ::core::ffi::c_uint,
            Data2: 0x781 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AVIDoc\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd3588ab1 as ::core::ffi::c_uint,
            Data2: 0x781 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AVIDocWriter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa888df60 as ::core::ffi::c_uint,
            Data2: 0x1e90 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AVIDraw\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7b65360 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc445 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AVIMIDIRender\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xda4e3da0 as ::core::ffi::c_uint,
            Data2: 0xd07d as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ActiveMovieCategories\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x99d54f63 as ::core::ffi::c_uint,
            Data2: 0x1a69 as ::core::ffi::c_ushort,
            Data3: 0x41ae as ::core::ffi::c_ushort,
            Data4: [
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AllocPresenter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4444ac9e as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x242e as ::core::ffi::c_ushort,
            Data3: 0x471b as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AllocPresenterDDXclMode\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x71f96466 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x78f3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AnalogVideoDecoderPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf560ae42 as ::core::ffi::c_uint,
            Data2: 0x6cdd as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AsfMux\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb5 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AsyncReader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33d9a761 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90c8 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioCompressorCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d32 as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioFileClip\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33d9a762 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90c8 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioInputDeviceCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2ca8ca52 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3c3f as ::core::ffi::c_ushort,
            Data3: 0x11d2 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioInputMixerProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5589faf as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc356 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe30629d2 as ::core::ffi::c_uint,
            Data2: 0x27e5 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioRecord\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe30629d1 as ::core::ffi::c_uint,
            Data2: 0x27e5 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioRender\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x37e92a92 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xd9aa as ::core::ffi::c_ushort,
            Data3: 0x11d2 as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioRendererAdvancedProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe0f158e1 as ::core::ffi::c_uint,
            Data2: 0xcb04 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AudioRendererCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe2510970 as ::core::ffi::c_uint,
            Data2: 0xf137 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AviDest\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc647b5c0 as ::core::ffi::c_uint,
            Data2: 0x157c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AviMuxProptyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa9ae910 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x85c0 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AviMuxProptyPage1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1b544c21 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfd0b as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AviReader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1b544c20 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfd0b as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_AviSplitter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33d9a761 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90c8 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CAcmCoClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3d07a539 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x35ca as ::core::ffi::c_ushort,
            Data3: 0x447c as ::core::ffi::c_ushort,
            Data4: [
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CCAFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4315d437 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5b8c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CDeviceMoniker\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33d9a760 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90c8 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CIcmCoClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4efe2452 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x168a as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CMidiOutClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4a2286e0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7bef as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CMpegAudioCodec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfeb50740 as ::core::ffi::c_uint,
            Data2: 0x7bef as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CMpegVideoCodec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x83863f1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x70de as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CQzFilterClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x860bb310 as ::core::ffi::c_uint,
            Data2: 0x5d01 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CVidCapClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe0f158e1 as ::core::ffi::c_uint,
            Data2: 0xcb04 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CWaveOutClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33d9a762 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90c8 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CWaveinClassManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x71f96465 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x78f3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CameraControlPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2f7ee4b6 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6ff5 as ::core::ffi::c_ushort,
            Data3: 0x4eb4 as ::core::ffi::c_ushort,
            Data4: [
                0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CaptionsFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xbf87b6e0 as ::core::ffi::c_uint,
            Data2: 0x8c27 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CaptureGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xbf87b6e1 as ::core::ffi::c_uint,
            Data2: 0x8c27 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CaptureGraphBuilder2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1b544c22 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfd0b as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CaptureProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1643e180 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90f5 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_Colour\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x71f96461 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x78f3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CrossbarFilterPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d33 as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CutListCacheMemory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d2f as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CutListGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d20 as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_CutListSource\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5500280 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfaa5 as ::core::ffi::c_ushort,
            Data3: 0x4df9 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DShowTVEFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x79376820 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7d0 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DSoundRender\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xdc0c0fe7 as ::core::ffi::c_uint,
            Data2: 0x485 as ::core::ffi::c_ushort,
            Data3: 0x4266 as ::core::ffi::c_ushort,
            Data4: [
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVBCNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfa4b375a as ::core::ffi::c_uint,
            Data2: 0x45b4 as ::core::ffi::c_ushort,
            Data3: 0x4d45 as ::core::ffi::c_ushort,
            Data4: [
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVBSNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x216c62df as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6d7f as ::core::ffi::c_ushort,
            Data3: 0x4e9a as ::core::ffi::c_ushort,
            Data4: [
                0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVBTNetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2721ae20 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7e70 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVDHWDecodersCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x9b8c4620 as ::core::ffi::c_uint,
            Data2: 0x2c1a as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVDNavigator\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf963c5cf as ::core::ffi::c_uint,
            Data2: 0xa659 as ::core::ffi::c_ushort,
            Data3: 0x4a93 as ::core::ffi::c_ushort,
            Data4: [
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVDState\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x101193c0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xbfe as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVDecPropertiesPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4150f050 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xbb6f as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVEncPropertiesPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x129d7e40 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc10d as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVMux\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4db880e0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc10d as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVMuxPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4eb31670 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x9fc6 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVSplitter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb1b77c00 as ::core::ffi::c_uint,
            Data2: 0xc3e4 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVVideoCodec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x13aa3650 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xbb6f as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DVVideoEnc\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcc7bfb46 as ::core::ffi::c_uint,
            Data2: 0xf175 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DeviceControlCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x944d4c00 as ::core::ffi::c_uint,
            Data2: 0xdd52 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DirectDrawProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x8670c736 as ::core::ffi::c_uint,
            Data2: 0xf614 as ::core::ffi::c_ushort,
            Data3: 0x427b as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DirectShowPluginControl\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1da08500 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x9edc as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_Dither\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb056ba0 as ::core::ffi::c_uint,
            Data2: 0x2502 as ::core::ffi::c_ushort,
            Data3: 0x45b9 as ::core::ffi::c_ushort,
            Data4: [
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DtvCcFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfcc152b7 as ::core::ffi::c_uint,
            Data2: 0xf372 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_DvdGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x62079164 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x233b as ::core::ffi::c_ushort,
            Data3: 0x41f8 as ::core::ffi::c_ushort,
            Data4: [
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_EVRPlaybackPipelineOptimizer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa0a7a57b as ::core::ffi::c_uint,
            Data2: 0x59b2 as ::core::ffi::c_ushort,
            Data3: 0x4919 as ::core::ffi::c_ushort,
            Data4: [
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_EVRTearlessWindowPresenter9\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfa10746c as ::core::ffi::c_uint,
            Data2: 0x9b63 as ::core::ffi::c_ushort,
            Data3: 0x4b6c as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_EnhancedVideoRenderer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb4 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FGControl\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x701722e0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8ae3 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FileSource\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x8596e5f0 as ::core::ffi::c_uint,
            Data2: 0xda5 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FileWriter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb3 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FilterGraph\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb8 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FilterGraphNoThread\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa3ecbc41 as ::core::ffi::c_uint,
            Data2: 0x581a as ::core::ffi::c_ushort,
            Data3: 0x4476 as ::core::ffi::c_ushort,
            Data4: [
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FilterGraphPrivateThread\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb2 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FilterMapper\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcda42200 as ::core::ffi::c_uint,
            Data2: 0xbd88 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_FilterMapper2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7ff0997a as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x1999 as ::core::ffi::c_ushort,
            Data3: 0x4286 as ::core::ffi::c_ushort,
            Data4: [
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ICodecAPIProxy\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb05dabd9 as ::core::ffi::c_uint,
            Data2: 0x56e5 as ::core::ffi::c_ushort,
            Data3: 0x4fdc as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_IVideoEncoderCodecAPIProxy\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb43c4eec as ::core::ffi::c_uint,
            Data2: 0x8c32 as ::core::ffi::c_ushort,
            Data3: 0x4791 as ::core::ffi::c_ushort,
            Data4: [
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_IVideoEncoderProxy\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf8388a40 as ::core::ffi::c_uint,
            Data2: 0xd5bb as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_InfTee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x83863f1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x70de as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_LegacyAmFilterCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6e8d4a20 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x310c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_Line21Decoder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe4206432 as ::core::ffi::c_uint,
            Data2: 0x1a1 as ::core::ffi::c_ushort,
            Data3: 0x4bee as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_Line21Decoder2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe474e05a as ::core::ffi::c_uint,
            Data2: 0xab65 as ::core::ffi::c_ushort,
            Data3: 0x4f6a as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MFVideoMixer9\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x98455561 as ::core::ffi::c_uint,
            Data2: 0x5136 as ::core::ffi::c_ushort,
            Data3: 0x4d28 as ::core::ffi::c_ushort,
            Data4: [
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MFVideoPresenter9\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb80ab0a0 as ::core::ffi::c_uint,
            Data2: 0x7416 as ::core::ffi::c_ushort,
            Data3: 0x11d2 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MJPGEnc\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3ae86b20 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7be8 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MMSPLITTER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x44584800 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xf8ee as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MOVReader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe4bbd160 as ::core::ffi::c_uint,
            Data2: 0x4269 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MPEG1Doc\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x26c25940 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x4ca9 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MPEG1PacketPlayer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x336475d0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x942a as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MPEG1Splitter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xafb6c280 as ::core::ffi::c_uint,
            Data2: 0x2c41 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MPEG2Demultiplexer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x687d3367 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3644 as ::core::ffi::c_ushort,
            Data3: 0x467a as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MPEG2Demultiplexer_NoClock\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7d22e920 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5ca9 as ::core::ffi::c_ushort,
            Data3: 0x4787 as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MediaEncoderCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x236c9559 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xadce as ::core::ffi::c_ushort,
            Data3: 0x4736 as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MediaMultiplexerCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcdbd8d00 as ::core::ffi::c_uint,
            Data2: 0xc193 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MediaPropertyBag\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1e651cc0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xb199 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MemoryAllocator\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4efe2452 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x168a as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MidiRendererCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x301056d0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6dff as ::core::ffi::c_ushort,
            Data3: 0x11d2 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_MjpegDec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x618aa30 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6bc4 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ModexProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7167665 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5011 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ModexRenderer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6cfad761 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x735d as ::core::ffi::c_ushort,
            Data3: 0x4aa5 as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_Mpeg2VideoStreamAnalyzer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb2f3a67c as ::core::ffi::c_uint,
            Data2: 0x29da as ::core::ffi::c_ushort,
            Data3: 0x4c78 as ::core::ffi::c_ushort,
            Data4: [
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_NetworkProvider\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc1f400a4 as ::core::ffi::c_uint,
            Data2: 0x3f08 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_NullRenderer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcd8743a1 as ::core::ffi::c_uint,
            Data2: 0x3736 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_OverlayMixer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x59ce6880 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xacf8 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_PerformanceProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb7 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_PersistMonikerPID\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb0 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_ProtoFilterGraph\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfdfe9681 as ::core::ffi::c_uint,
            Data2: 0x74a3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_QTDec\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x418afb70 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xf8b8 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_QualityProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd51bd5a0 as ::core::ffi::c_uint,
            Data2: 0x7548 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_QuickTimeParser\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x93a094d7 as ::core::ffi::c_uint,
            Data2: 0x51e8 as ::core::ffi::c_ushort,
            Data3: 0x485b as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SBE2File\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3e458037 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xca6 as ::core::ffi::c_ushort,
            Data3: 0x41aa as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SBE2FileScan\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1f26a602 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x2b5c as ::core::ffi::c_ushort,
            Data3: 0x4b63 as ::core::ffi::c_ushort,
            Data4: [
                0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SBE2MediaTypeProfile\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe2448508 as ::core::ffi::c_uint,
            Data2: 0x95da as ::core::ffi::c_ushort,
            Data3: 0x4205 as ::core::ffi::c_ushort,
            Data4: [
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SBE2Sink\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x60af76c as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x68dd as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SeekingPassThru\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d30 as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SimpleCutList\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcc58e280 as ::core::ffi::c_uint,
            Data2: 0x8aa1 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SmartTee\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd682c4ba as ::core::ffi::c_uint,
            Data2: 0xa90a as ::core::ffi::c_ushort,
            Data3: 0x42fe as ::core::ffi::c_ushort,
            Data4: [
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferComposeRecording\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfa8a68b2 as ::core::ffi::c_uint,
            Data2: 0xc864 as ::core::ffi::c_ushort,
            Data3: 0x4ba2 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferConfig\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe37a73f8 as ::core::ffi::c_uint,
            Data2: 0xfb01 as ::core::ffi::c_ushort,
            Data3: 0x43dc as ::core::ffi::c_ushort,
            Data4: [
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferPropertyHandler\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xccaa63ac as ::core::ffi::c_uint,
            Data2: 0x1057 as ::core::ffi::c_ushort,
            Data3: 0x4778 as ::core::ffi::c_ushort,
            Data4: [
                0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferRecordingAttributes\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2db47ae5 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xcf39 as ::core::ffi::c_ushort,
            Data3: 0x43c2 as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferSink\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc9f5fe02 as ::core::ffi::c_uint,
            Data2: 0xf851 as ::core::ffi::c_ushort,
            Data3: 0x4eb5 as ::core::ffi::c_ushort,
            Data4: [
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferSource\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x713790ee as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5ee1 as ::core::ffi::c_ushort,
            Data3: 0x45ba as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_StreamBufferThumbnailHandler\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x9f22cfea as ::core::ffi::c_uint,
            Data2: 0xce07 as ::core::ffi::c_ushort,
            Data3: 0x41ab as ::core::ffi::c_ushort,
            Data4: [
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SubtitlesFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb1 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SystemClock\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x62be5d10 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x60eb as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SystemDeviceEnum\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x71f96463 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x78f3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TVAudioFilterPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5500282 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfaa5 as ::core::ffi::c_ushort,
            Data3: 0x4df9 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TVEFilterCCProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5500283 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfaa5 as ::core::ffi::c_ushort,
            Data3: 0x4df9 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TVEFilterStatsProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5500281 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfaa5 as ::core::ffi::c_ushort,
            Data3: 0x4df9 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TVEFilterTuneProperties\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x266eee41 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6c63 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TVTunerFilterPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe30629d3 as ::core::ffi::c_uint,
            Data2: 0x27e5 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TextRender\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcc7bfb41 as ::core::ffi::c_uint,
            Data2: 0xf175 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_TransmitCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436ebb6 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_URLReader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x814b9800 as ::core::ffi::c_uint,
            Data2: 0x1c88 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VBISurfaces\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xce292861 as ::core::ffi::c_uint,
            Data2: 0xfc88 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VPObject\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x814b9801 as ::core::ffi::c_uint,
            Data2: 0x1c88 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VPVBIObject\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1b544c22 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfd0b as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VfwCapture\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33d9a760 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x90c8 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoCompressorCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d31 as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoFileClip\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x860bb310 as ::core::ffi::c_uint,
            Data2: 0x5d01 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoInputDeviceCategory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb87beb7b as ::core::ffi::c_uint,
            Data2: 0x8d29 as ::core::ffi::c_ushort,
            Data3: 0x423f as ::core::ffi::c_ushort,
            Data4: [
                0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoMixingRenderer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x51b4abf3 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x748f as ::core::ffi::c_ushort,
            Data3: 0x4e3b as ::core::ffi::c_ushort,
            Data4: [
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoMixingRenderer9\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6f26a6cd as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x967b as ::core::ffi::c_ushort,
            Data3: 0x47fd as ::core::ffi::c_ushort,
            Data4: [
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoPortManager\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x71f96464 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x78f3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoProcAmpPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x70e102b0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5556 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoRenderer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6bc1cffa as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8fc1 as ::core::ffi::c_ushort,
            Data3: 0x4261 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoRendererDefault\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x71f96467 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x78f3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_VideoStreamConfigPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd51bd5a1 as ::core::ffi::c_uint,
            Data2: 0x7548 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_WAVEParser\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x187463a0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5bb7 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_WMAsfReader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7c23220e as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x55bb as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_WMAsfWriter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x70bc06e0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5666 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_WSTDecoder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4e27f80 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x91e4 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_WstDecoderPropertyPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6a577e92 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x83e1 as ::core::ffi::c_ushort,
            Data3: 0x4113 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xce as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_ALLSETTINGS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb9d19a3e as ::core::ffi::c_uint,
            Data2: 0xf897 as ::core::ffi::c_ushort,
            Data3: 0x429c as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_AUDIO_ENCODER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe0ad4828 as ::core::ffi::c_uint,
            Data2: 0xdf66 as ::core::ffi::c_ushort,
            Data3: 0x4893 as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_AVDecMmcssClass\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x62b12acf as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xf6b0 as ::core::ffi::c_ushort,
            Data3: 0x47d9 as ::core::ffi::c_ushort,
            Data4: [
                0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_CHANGELISTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1cb14e83 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7d72 as ::core::ffi::c_ushort,
            Data3: 0x4657 as ::core::ffi::c_ushort,
            Data4: [
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_CURRENTCHANGELIST\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6c5e6a7c as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xacf8 as ::core::ffi::c_ushort,
            Data3: 0x4f55 as ::core::ffi::c_ushort,
            Data4: [
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_SETALLDEFAULTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x581af97 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7693 as ::core::ffi::c_ushort,
            Data3: 0x4dbd as ::core::ffi::c_ushort,
            Data4: [
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_SUPPORTSEVENTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7112e8e1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3d03 as ::core::ffi::c_ushort,
            Data3: 0x47ef as ::core::ffi::c_ushort,
            Data4: [
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CODECAPI_VIDEO_ENCODER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc1a5614 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x30cd as ::core::ffi::c_ushort,
            Data3: 0x4f40 as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_CAPTURE_STREAMTIME\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe7e050fb as ::core::ffi::c_uint,
            Data2: 0xdd5d as ::core::ffi::c_ushort,
            Data3: 0x40dd as ::core::ffi::c_ushort,
            Data4: [
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_CC_CONTAINER_INFO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5fb5673b as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xa2a as ::core::ffi::c_ushort,
            Data3: 0x4565 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_DSHOW_STREAM_DESC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5a5f08ca as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x55c2 as ::core::ffi::c_ushort,
            Data3: 0x4033 as ::core::ffi::c_ushort,
            Data4: [
                0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_OptionalVideoAttributes\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe0b56679 as ::core::ffi::c_uint,
            Data2: 0x12b9 as ::core::ffi::c_ushort,
            Data3: 0x43cc as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_PBDATAG_ATTRIBUTE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2f5bae02 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7b8f as ::core::ffi::c_ushort,
            Data3: 0x4f60 as ::core::ffi::c_ushort,
            Data4: [
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_PicSampleSeq\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x892cd111 as ::core::ffi::c_uint,
            Data2: 0x72f3 as ::core::ffi::c_ushort,
            Data3: 0x411d as ::core::ffi::c_ushort,
            Data4: [
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_SAMPLE_LIVE_STREAM_TIME\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb622f612 as ::core::ffi::c_uint,
            Data2: 0x47ad as ::core::ffi::c_ushort,
            Data3: 0x4671 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_TRANSPORT_PROPERTIES\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xeb7836ca as ::core::ffi::c_uint,
            Data2: 0x14ff as ::core::ffi::c_ushort,
            Data3: 0x4919 as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"DSATTRIB_UDCRTag\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x49cc4c43 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xca83 as ::core::ffi::c_ushort,
            Data3: 0x4ad4 as ::core::ffi::c_ushort,
            Data4: [
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"ENCAPIPARAM_BITRATE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xee5fb25c as ::core::ffi::c_uint,
            Data2: 0xc713 as ::core::ffi::c_ushort,
            Data3: 0x40d1 as ::core::ffi::c_ushort,
            Data4: [
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"ENCAPIPARAM_BITRATE_MODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x703f16a9 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3d48 as ::core::ffi::c_ushort,
            Data3: 0x44a1 as ::core::ffi::c_ushort,
            Data4: [
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"ENCAPIPARAM_PEAK_BITRATE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc0171db as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xfefc as ::core::ffi::c_ushort,
            Data3: 0x4af7 as ::core::ffi::c_ushort,
            Data4: [
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"ENCAPIPARAM_SAP_MODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df0a as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_AllowBatching\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df02 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_AllowDropToBob\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df06 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_AllowDropToHalfInterlace\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df04 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_AllowDropToThrottle\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df08 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_AllowScaling\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df09 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_ForceBatching\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df01 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_ForceBob\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df05 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_ForceHalfInterlace\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df07 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_ForceScaling\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe447df03 as ::core::ffi::c_uint,
            Data2: 0x10ca as ::core::ffi::c_ushort,
            Data3: 0x4d17 as ::core::ffi::c_ushort,
            Data4: [
                0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"EVRConfig_ForceThrottle\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc7ecf04d as ::core::ffi::c_uint,
            Data2: 0x4582 as ::core::ffi::c_ushort,
            Data3: 0x4869 as ::core::ffi::c_ushort,
            Data4: [
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_525WSS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_AnalogVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa4efc024 as ::core::ffi::c_uint,
            Data2: 0x873e as ::core::ffi::c_ushort,
            Data3: 0x4da3 as ::core::ffi::c_ushort,
            Data4: [
                0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_CAPTIONED_H264VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7ab2ada2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x81b6 as ::core::ffi::c_ushort,
            Data3: 0x4f14 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_CAPTIONED_MPEG2VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x50997a4a as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xe508 as ::core::ffi::c_ushort,
            Data3: 0x4054 as ::core::ffi::c_ushort,
            Data4: [
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_CC_CONTAINER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5589f84 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc356 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_DvInfo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5589f83 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc356 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_MPEGStreams\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5589f82 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc356 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_MPEGVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf6417d6 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc318 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_None\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5589f80 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc356 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_VideoInfo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf72a76a0 as ::core::ffi::c_uint,
            Data2: 0xeb0a as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_VideoInfo2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5589f81 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xc356 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_WaveFormatEx\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcde29524 as ::core::ffi::c_uint,
            Data2: 0x3418 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMAudioCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcde29520 as ::core::ffi::c_uint,
            Data2: 0x3418 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x546f4260 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xd53e as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMDirectSound\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf0947070 as ::core::ffi::c_uint,
            Data2: 0x276c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMFileCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6e8d4a21 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x310c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMLine21Decoder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcde29522 as ::core::ffi::c_uint,
            Data2: 0x3418 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMVideoCutListElement\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc056de21 as ::core::ffi::c_uint,
            Data2: 0x75c2 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IAMWstDecoder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x61ded640 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xe912 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IBaseVideoMixer\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d2c as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_ICutListGraphBuilder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36d39eb0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xdd75 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IDirectDrawVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d2a as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IFileClip\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xdd1d7110 as ::core::ffi::c_uint,
            Data2: 0x7836 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IFullScreenVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x53479470 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xf1dd as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IFullScreenVideoEx\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x593cdde1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x759 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IMixerPinConfig\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xebf47182 as ::core::ffi::c_uint,
            Data2: 0x8764 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IMixerPinConfig2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb45dd570 as ::core::ffi::c_uint,
            Data2: 0x3c77 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IMpegAudioDecoder\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1bd0ecb0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xf8e2 as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IQualProp\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa5ea8d29 as ::core::ffi::c_uint,
            Data2: 0x253d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IStandardCutList\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xbc29a660 as ::core::ffi::c_uint,
            Data2: 0x30e3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPConfig\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x25df12c1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3de0 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPControl\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc76794a1 as ::core::ffi::c_uint,
            Data2: 0xd6c5 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPNotify\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xebf47183 as ::core::ffi::c_uint,
            Data2: 0x8764 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPNotify2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xce292862 as ::core::ffi::c_uint,
            Data2: 0xfc88 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPObject\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xec529b00 as ::core::ffi::c_uint,
            Data2: 0x1a1f as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPVBIConfig\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xec529b01 as ::core::ffi::c_uint,
            Data2: 0x1a1f as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPVBINotify\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x814b9802 as ::core::ffi::c_uint,
            Data2: 0x1c88 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IVPVBIObject\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xac798be1 as ::core::ffi::c_uint,
            Data2: 0x98e3 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"LOOK_DOWNSTREAM_ONLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xac798be0 as ::core::ffi::c_uint,
            Data2: 0x98e3 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"LOOK_UPSTREAM_ONLY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4f303234 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_420O\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xaf414bc as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x4ed2 as ::core::ffi::c_ushort,
            Data3: 0x445e as ::core::ffi::c_ushort,
            Data4: [
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_708_608Data\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x576f7893 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xbdf6 as ::core::ffi::c_ushort,
            Data3: 0x48c4 as ::core::ffi::c_ushort,
            Data4: [
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_A2B10G10R10\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2f8bb76d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xb644 as ::core::ffi::c_ushort,
            Data3: 0x4550 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_A2R10G10B10\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34344941 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AI44\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb8d as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AIFF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x297c55af as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xe209 as ::core::ffi::c_ushort,
            Data3: 0x4cb3 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB1555\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x35314137 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB1555_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x35314139 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB1555_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x773c9ac0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3274 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB32\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x38384137 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB32_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x38384139 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB32_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6e6415e6 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x5c24 as ::core::ffi::c_ushort,
            Data3: 0x425f as ::core::ffi::c_ushort,
            Data4: [
                0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB4444\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34344137 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB4444_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34344139 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ARGB4444_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb8c as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AU\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x56555941 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AYUV\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_NTSC_M\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde5 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_B\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde6 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_D\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde7 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_G\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde8 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_H\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde9 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_I\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddea as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_M\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddeb as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_N\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddec as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_PAL_N_COMBO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_B\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_D\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf2 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_G\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf3 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_H\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_K\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf5 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_K1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482ddf6 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_AnalogVideo_SECAM_L\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3db80f90 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x9412 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Asf\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb88 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Avi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7ea626db as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x54da as ::core::ffi::c_ushort,
            Data3: 0x437b as ::core::ffi::c_ushort,
            Data4: [
                0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_CC_CONTAINER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x43434643 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_CFCC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x524a4c43 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_CLJR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4c504c43 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_CLPL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x414c5043 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_CPLA\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x92 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DOLBY_AC3_SPDIF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x9 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DRM_Audio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34ffcbc3 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xd5b3 as ::core::ffi::c_ushort,
            Data3: 0x4171 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVB_SUBTITLES\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x53435644 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVCS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x44535644 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVSD\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa0af4f82 as ::core::ffi::c_uint,
            Data2: 0xe163 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DssAudio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa0af4f81 as ::core::ffi::c_uint,
            Data2: 0xe163 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DssVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf52addaa as ::core::ffi::c_uint,
            Data2: 0x36f0 as ::core::ffi::c_ushort,
            Data3: 0x43f5 as ::core::ffi::c_ushort,
            Data4: [
                0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DtvCcData\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34363248 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_H264\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34344149 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IA44\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IEEE_FLOAT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x39304649 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IF09\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x47504a49 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IJPG\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x31434d49 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IMC1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x32434d49 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IMC2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x33434d49 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IMC3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x34434d49 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IMC4\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x59dd67d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x2e55 as ::core::ffi::c_ushort,
            Data3: 0x4d41 as ::core::ffi::c_ushort,
            Data4: [
                0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ISDB_CAPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36dc6d28 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xf1a6 as ::core::ffi::c_ushort,
            Data3: 0x4216 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ISDB_SUPERIMPOSE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x56555949 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_IYUV\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6e8d4a22 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x310c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Line21_BytePair\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6e8d4a23 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x310c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Line21_GOPPacket\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6e8d4a24 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x310c as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Line21_VBIRawData\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4656444d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MDVF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x47504a4d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MJPG\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb87 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1Audio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x50 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1AudioPayload\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb80 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1Packet\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb81 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1Payload\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb84 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1System\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb86 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1Video\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb85 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG1VideoCD\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3131564e as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_NV11\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3231564e as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_NV12\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3432564e as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_NV24\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb8e as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_None\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb7f as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Overlay\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x30313050 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_P010\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36313050 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_P016\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x38303250 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_P208\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x30313250 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_P210\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36313250 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_P216\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x38303450 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_P408\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_PCM\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb8a as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_PCMAudio_Obsolete\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6d756c50 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Plum\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6765706a as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_QTJpeg\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb89 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_QTMovie\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x20656c72 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_QTRle\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x617a7072 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_QTRpza\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x20636d73 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_QTSmc\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x240 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RAW_SPORT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb78 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36315237 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB16_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36315239 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB16_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb7d as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB24\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb7e as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB32\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x32335237 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB32_D3D_DX7_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x32335239 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB32_D3D_DX9_RT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb79 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB4\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb7c as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB555\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb7b as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB565\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb7a as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_RGB8\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x30343353 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_S340\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x32343353 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_S342\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x241 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_SPDIF_TAG_241h\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf72a76e3 as ::core::ffi::c_uint,
            Data2: 0xeb0a as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_TELETEXT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x4a4d5654 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_TVMJ\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x59565955 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_UYVY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x663da43c as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3e8 as ::core::ffi::c_ushort,
            Data3: 0x4e9a as ::core::ffi::c_ushort,
            Data4: [
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_VBI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa1b3f620 as ::core::ffi::c_uint,
            Data2: 0x9792 as ::core::ffi::c_ushort,
            Data3: 0x4d8d as ::core::ffi::c_ushort,
            Data4: [
                0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_VPS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5a9b6a41 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x1a22 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_VPVBI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5a9b6a40 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x1a22 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_VPVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x454b4157 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_WAKE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb8b as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_WAVE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x2791d576 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8e7a as ::core::ffi::c_ushort,
            Data3: 0x466f as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_WSS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1ca73e3 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xdce6 as ::core::ffi::c_ushort,
            Data3: 0x4575 as ::core::ffi::c_ushort,
            Data4: [
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_XDS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x30313259 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Y210\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x31313259 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Y211\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36313259 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Y216\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x31313459 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Y411\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x50313459 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_Y41P\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x32595559 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_YUY2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x56595559 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_YUYV\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x32315659 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_YV12\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x39555659 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_YVU9\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x55595659 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_YVYU\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x35327664 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_dv25\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x30357664 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_dv50\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x31687664 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_dvh1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x64687664 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_dvhd\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x64737664 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_dvsd\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6c737664 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_dvsl\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x670aea80 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3a82 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_AUXLine21Data\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x11264acb as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x37de as ::core::ffi::c_ushort,
            Data3: 0x4eba as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_AUXTeletextPage\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dee1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_AnalogAudio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dde1 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_AnalogVideo\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x73647561 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Audio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xaeb312e9 as ::core::ffi::c_uint,
            Data2: 0x3357 as ::core::ffi::c_ushort,
            Data3: 0x43ca as ::core::ffi::c_ushort,
            Data4: [
                0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_CC_CONTAINER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb77e152 as ::core::ffi::c_uint,
            Data2: 0x53b2 as ::core::ffi::c_ushort,
            Data3: 0x499c as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_DTVCCData\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x656c6966 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_File\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x73766169 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Interleaved\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x74726c6d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_LMRT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb82 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_MPEG1SystemStream\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb88b8a89 as ::core::ffi::c_uint,
            Data2: 0xb049 as ::core::ffi::c_ushort,
            Data3: 0x4c80 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_MSTVCaption\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7364696d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Midi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x73636d64 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_ScriptCommand\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe436eb83 as ::core::ffi::c_uint,
            Data2: 0x524f as ::core::ffi::c_ushort,
            Data3: 0x11ce as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Stream\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x73747874 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Text\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x482dee3 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7817 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Timecode\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x736c7275 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_URL_STREAM\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf72a76e1 as ::core::ffi::c_uint,
            Data2: 0xeb0a as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_VBI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x73646976 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0x10 as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_Video\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4283 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_ANALOGVIDEOIN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4281 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4289 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_CC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4287 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_EDS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4286 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_NABTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4282 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_PREVIEW\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c428a as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_STILL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4288 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_TELETEXT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c428b as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_TIMECODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4284 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_VBI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c4285 as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_VIDEOPORT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xfb6c428c as ::core::ffi::c_uint,
            Data2: 0x353 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"PIN_CATEGORY_VIDEOPORT_VBI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7b785571 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8c82 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"TIME_FORMAT_BYTE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7b785573 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8c82 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"TIME_FORMAT_FIELD\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7b785570 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8c82 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"TIME_FORMAT_FRAME\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7b785574 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8c82 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"TIME_FORMAT_MEDIA_TIME\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0 as ::core::ffi::c_ushort,
            Data4: unsafe { ::core::mem::zeroed() },
        },
        name: b"TIME_FORMAT_NONE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7b785572 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8c82 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"TIME_FORMAT_SAMPLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe1b98d74 as ::core::ffi::c_uint,
            Data2: 0x9778 as ::core::ffi::c_ushort,
            Data3: 0x4878 as ::core::ffi::c_ushort,
            Data4: [
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"UUID_UdriTagTables\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5dcd1101 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x9263 as ::core::ffi::c_ushort,
            Data3: 0x45bb as ::core::ffi::c_ushort,
            Data4: [
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"UUID_WMDRMTagTables\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc1f400a0 as ::core::ffi::c_uint,
            Data2: 0x3f08 as ::core::ffi::c_ushort,
            Data3: 0x11d3 as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"CLSID_SampleGrabber\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x36523b13 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8ee5 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_MPEG2_PACK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8020 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_MPEG2_PES\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x18bec4ea as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x4676 as ::core::ffi::c_ushort,
            Data3: 0x450e as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_WMDRM_TRANSPORT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8026 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d80e3 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_MPEG2_VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xf72a76a0 as ::core::ffi::c_uint,
            Data2: 0xeb0a as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xac as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_VIDEOINFO2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8022 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_PROGRAM\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8023 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_TRANSPORT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d802b as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_AUDIO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d802c as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DOLBY_AC3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d802d as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVD_SUBPICTURE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8032 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVD_LPCM_AUDIO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xed0b916a as ::core::ffi::c_uint,
            Data2: 0x44d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_DVD_ENCRYPTED_PACK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d802e as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_DVD_NAVIGATION\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d802f as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVD_NAVIGATION_PCI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8030 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVD_NAVIGATION_DSI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8031 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVD_NAVIGATION_PROVIDER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d80e3 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_MPEG2Video\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d80e4 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_DolbyAC3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d80e5 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_MPEG2Audio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d80e6 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"FORMAT_DVD_LPCMAudio\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xbfabe720 as ::core::ffi::c_uint,
            Data2: 0x6e1f as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_AC3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xac390460 as ::core::ffi::c_uint,
            Data2: 0x43af as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_DvdSubPic\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe8a0a40 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6aef as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_CopyProt\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa503c5c0 as ::core::ffi::c_uint,
            Data2: 0x1d1d as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_TSRateChange\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xff6c4bfa as ::core::ffi::c_uint,
            Data2: 0x7a9 as ::core::ffi::c_ushort,
            Data3: 0x4c7b as ::core::ffi::c_ushort,
            Data4: [
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_MPEG4_MediaType_Attributes\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x65e8773d as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8f56 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_CAPTURE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x65e8773e as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x8f56 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_RENDER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1e84c900 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7e70 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_DATACOMPRESSOR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6994ad04 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x93ef as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_AUDIO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x6994ad05 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x93ef as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_VIDEO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa799a800 as ::core::ffi::c_uint,
            Data2: 0xa46d as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_TVTUNER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa799a801 as ::core::ffi::c_uint,
            Data2: 0xa46d as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_CROSSBAR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa799a802 as ::core::ffi::c_uint,
            Data2: 0xa46d as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_TVAUDIO\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x7dad660 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x22f1 as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_VBICODEC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xa4252a0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x7e70 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_SPLITTER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd3abc7e0 as ::core::ffi::c_uint,
            Data2: 0x9a61 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IKsInterfaceHandler\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x5ffbaa02 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x49a3 as ::core::ffi::c_ushort,
            Data3: 0x11d0 as ::core::ffi::c_ushort,
            Data4: [
                0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IKsDataTypeHandler\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb61178d1 as ::core::ffi::c_uint,
            Data2: 0xa2d9 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IKsPin\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x28f54685 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x6fd as ::core::ffi::c_ushort,
            Data3: 0x11d2 as ::core::ffi::c_ushort,
            Data4: [
                0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IKsControl\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xcd5ebe6b as ::core::ffi::c_uint,
            Data2: 0x8b6e as ::core::ffi::c_ushort,
            Data3: 0x11d1 as ::core::ffi::c_ushort,
            Data4: [
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"IID_IKsPinFactory\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1a8766a0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x62ce as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_INTERFACESETID_Standard\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x455f176c as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x4b06 as ::core::ffi::c_ushort,
            Data3: 0x47ce as ::core::ffi::c_ushort,
            Data4: [
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIATYPE_MPEG2_SECTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x1ed988b0 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x3ffc as ::core::ffi::c_ushort,
            Data3: 0x4523 as ::core::ffi::c_ushort,
            Data4: [
                0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_VERSIONED_TABLES\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xb3c7397c as ::core::ffi::c_uint,
            Data2: 0xd303 as ::core::ffi::c_ushort,
            Data3: 0x414d as ::core::ffi::c_ushort,
            Data4: [
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ATSC_SI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe9dd31a3 as ::core::ffi::c_uint,
            Data2: 0x221d as ::core::ffi::c_ushort,
            Data3: 0x4adb as ::core::ffi::c_ushort,
            Data4: [
                0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DVB_SI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe89ad298 as ::core::ffi::c_uint,
            Data2: 0x3601 as ::core::ffi::c_ushort,
            Data3: 0x4b06 as ::core::ffi::c_ushort,
            Data4: [
                0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_ISDB_SI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xec232eb2 as ::core::ffi::c_uint,
            Data2: 0xcb96 as ::core::ffi::c_ushort,
            Data3: 0x4191 as ::core::ffi::c_ushort,
            Data4: [
                0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_TIF_SI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc892e55b as ::core::ffi::c_uint,
            Data2: 0x252d as ::core::ffi::c_ushort,
            Data3: 0x42b5 as ::core::ffi::c_ushort,
            Data4: [
                0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2DATA\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x138aa9a4 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x1ee2 as ::core::ffi::c_ushort,
            Data3: 0x4c5b as ::core::ffi::c_ushort,
            Data4: [
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_TRANSPORT_STRIDE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x18bec4ea as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x4676 as ::core::ffi::c_ushort,
            Data3: 0x450e as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_UDCR_TRANSPORT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xd7aed42 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0xcb9a as ::core::ffi::c_ushort,
            Data3: 0x11db as ::core::ffi::c_ushort,
            Data4: [
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_RAW\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xaf748dd4 as ::core::ffi::c_uint,
            Data2: 0xd80 as ::core::ffi::c_ushort,
            Data3: 0x11db as ::core::ffi::c_ushort,
            Data4: [
                0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_MPEG2_PBDA_TRANSPORT_PROCESSED\0" as *const u8
            as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8033 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_DTS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xe06d8034 as ::core::ffi::c_uint,
            Data2: 0xdb46 as ::core::ffi::c_ushort,
            Data3: 0x11cf as ::core::ffi::c_ushort,
            Data4: [
                0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"MEDIASUBTYPE_SDDS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x3577eb09 as ::core::ffi::c_int as ::core::ffi::c_uint,
            Data2: 0x9582 as ::core::ffi::c_ushort,
            Data3: 0x477f as ::core::ffi::c_ushort,
            Data4: [
                0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_DVD_RateChange\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xae4720ae as ::core::ffi::c_uint,
            Data2: 0xaa71 as ::core::ffi::c_ushort,
            Data3: 0x42d8 as ::core::ffi::c_ushort,
            Data4: [
                0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_DvdKaraoke\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0xc830acbd as ::core::ffi::c_uint,
            Data2: 0xab07 as ::core::ffi::c_ushort,
            Data3: 0x492f as ::core::ffi::c_ushort,
            Data4: [
                0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSPROPSETID_FrameStep\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0x9c24a977 as ::core::ffi::c_uint,
            Data2: 0x951 as ::core::ffi::c_ushort,
            Data3: 0x451a as ::core::ffi::c_ushort,
            Data4: [
                0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
                0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            ],
        },
        name: b"AM_KSCATEGORY_VBICODEC_MI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_43 {
        riid: _GUID {
            Data1: 0 as ::core::ffi::c_uint,
            Data2: 0 as ::core::ffi::c_ushort,
            Data3: 0 as ::core::ffi::c_ushort,
            Data4: unsafe { ::core::mem::zeroed() },
        },
        name: ::core::ptr::null::<::core::ffi::c_char>(),
    },
];

// WINE_DEFAULT_DEBUG_CHANNEL(quartz) expansion. Exact Wine macro expansion depends on the
// debug-channel definitions in this crate, so this is a best-effort placeholder.

// extern HRESULT WINAPI QUARTZ_DllGetClassObject / QUARTZ_DllMain /
// QUARTZ_DllRegisterServer / QUARTZ_DllUnregisterServer:
// extern declarations, not emitted here (they belong in the crate's extern blocks).

#[repr(C)]
pub struct IClassFactoryImpl {
    pub IClassFactory_iface: IClassFactory,
    pub ref_: LONG, // C field `ref`; renamed because `ref` is a Rust keyword
    pub create_instance: Option<
        unsafe extern "C" fn(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT,
    >,
}

#[repr(C)]
pub struct object_creation_info {
    pub clsid: *const CLSID,
    pub create_instance: Option<
        unsafe extern "C" fn(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT,
    >,
}

// static const IClassFactoryVtbl DSCF_Vtbl = {...};
// SKIPPED: COM vtable table, generated by vtbl_gen.py.

// OUR_GUID_ENTRY(name, ...) macro: applied through #include "uuids.h" below.
#[repr(C)]
pub struct InterfaceDescEntry {
    pub riid: GUID,
    pub name: *const i8,
}

// TODO(uuids.h): the C table is `#include "uuids.h"` followed by the NULL sentinel.
// uuids.h was not provided, so its OUR_GUID_ENTRY entries are NOT present here.
// Insert every entry from uuids.h before the sentinel and update the array length N.
// Until then this table is INCOMPLETE and must not be treated as faithful.
#[no_mangle]
pub unsafe extern "C" fn array_reserve(elements: *mut *mut core::ffi::c_void, capacity: *mut size_t, count: size_t, size: size_t) -> bool {
    let mut new_capacity: core::ffi::c_uint;
    let mut max_capacity: core::ffi::c_uint;
    let mut new_elements: *mut core::ffi::c_void;

    if count <= *capacity {
        return true;
    }

    max_capacity = (!(0 as size_t)).wrapping_div(size) as core::ffi::c_uint;
    if count > max_capacity as size_t {
        return false;
    }

    new_capacity = max!(4 as size_t, *capacity) as core::ffi::c_uint;
    while (new_capacity as size_t) < count && new_capacity <= max_capacity.wrapping_div(2 as core::ffi::c_uint) {
        new_capacity = new_capacity.wrapping_mul(2 as core::ffi::c_uint);
    }
    if (new_capacity as size_t) < count {
        new_capacity = max_capacity;
    }

    new_elements = realloc(*elements, (new_capacity as size_t).wrapping_mul(size));
    if new_elements.is_null() {
        return false;
    }

    *elements = new_elements;
    *capacity = new_capacity as size_t;

    return true;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(instance: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    if reason == DLL_PROCESS_DETACH && reserved.is_null() {
        video_window_unregister_class();
        strmbase_release_typelibs();
    }
    return QUARTZ_DllMain(instance, reason, reserved as LPVOID);
}

unsafe extern "C" fn impl_from_IClassFactory(iface: *mut IClassFactory) -> *mut IClassFactoryImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IClassFactoryImpl, IClassFactory_iface))
        as *mut IClassFactoryImpl;
}

unsafe extern "system" fn DSCF_QueryInterface(iface: *mut IClassFactory, riid: *const IID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IClassFactory)) != false
    {
        IClassFactory_AddRef(iface);
        *ppobj = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *ppobj = core::ptr::null_mut();
    WARN!("(%p)->(%s,%p), not found\n", iface, debugstr_guid(riid), ppobj);
    return E_NOINTERFACE;
}

unsafe extern "system" fn DSCF_AddRef(iface: *mut IClassFactory) -> ULONG {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;
}

unsafe extern "system" fn DSCF_Release(mut iface: *mut IClassFactory) -> ULONG {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;

    if ref_0 == 0 {
        CoTaskMemFree(This as LPVOID);
    }

    return ref_0;
}
unsafe extern "system" fn DSCF_CreateInstance(
    iface: *mut IClassFactory,
    pOuter: *mut IUnknown,
    riid: *const IID,
    ppobj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut IClassFactoryImpl = impl_from_IClassFactory(iface);
    let mut hres: HRESULT;
    let mut punk: LPUNKNOWN = core::ptr::null_mut();

    TRACE!(
        "(%p)->(%p,%s,%p)\n",
        This,
        pOuter,
        debugstr_guid(riid),
        ppobj
    );

    *ppobj = core::ptr::null_mut();
    if !pOuter.is_null() && IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) == false {
        return E_NOINTERFACE;
    }

    hres = (((*This).create_instance).unwrap_unchecked())(pOuter, core::ptr::addr_of_mut!(punk));
    if hres >= 0 {
        hres = IUnknown_QueryInterface(punk, riid, ppobj);
        IUnknown_Release(punk);
    }
    return hres;
}
unsafe extern "system" fn DSCF_LockServer(iface: *mut IClassFactory, lock: BOOL) -> HRESULT {
    // FIXME("iface %p, lock %d, stub!\n", iface, lock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut i: ::core::ffi::c_uint;

    if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false || IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false
    {
        i = 0;
        while (i as usize) < ARRAY_SIZE!(object_creation) as usize
        {
            if IsEqualGUID!(object_creation[i as usize].clsid, rclsid) != false
            {
                let factory: *mut IClassFactoryImpl =
                    CoTaskMemAlloc(core::mem::size_of::<IClassFactoryImpl>() as SIZE_T)
                        as *mut IClassFactoryImpl;
                if factory.is_null() {
                    return E_OUTOFMEMORY;
                }

                (*factory).IClassFactory_iface.lpVtbl = core::ptr::addr_of!(DSCF_Vtbl);
                (*factory).ref_ = 1;

                (*factory).create_instance = object_creation[i as usize].create_instance;

                *ppv = core::ptr::addr_of_mut!((*factory).IClassFactory_iface) as LPVOID;
                return S_OK;
            }
            i = i.wrapping_add(1);
        }
    }
    return QUARTZ_DllGetClassObject(rclsid, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    static mut video_renderer_inputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut video_renderer_pins: [REGFILTERPINS2; 1] = unsafe { [REGFILTERPINS2 {
        nMediaTypes: ARRAY_SIZE!(video_renderer_inputs),
        lpMediaType: &raw const video_renderer_inputs as *const REGPINTYPES,
        dwFlags: REG_PINFLAG_B_RENDERER,
        ..core::mem::zeroed()
    }] };
    static mut video_renderer_default_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_PREFERRED + 1; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(video_renderer_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const video_renderer_pins as *const REGFILTERPINS2; __lit } };
    static mut video_renderer_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_PREFERRED; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(video_renderer_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const video_renderer_pins as *const REGFILTERPINS2; __lit } };

    static mut vmr9_filter_inputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut vmr9_filter_pins: [REGFILTERPINS2; 1] = unsafe { [REGFILTERPINS2 {
        nMediaTypes: ARRAY_SIZE!(vmr9_filter_inputs),
        lpMediaType: &raw const vmr9_filter_inputs as *const REGPINTYPES,
        dwFlags: REG_PINFLAG_B_RENDERER,
        ..core::mem::zeroed()
    }] };
    static mut vmr9_filter_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_DO_NOT_USE; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(vmr9_filter_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const vmr9_filter_pins as *const REGFILTERPINS2; __lit } };

    static mut avi_decompressor_inputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut avi_decompressor_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut avi_decompressor_pins: [REGFILTERPINS2; 2] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(avi_decompressor_inputs),
            lpMediaType: &raw const avi_decompressor_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(avi_decompressor_outputs),
            lpMediaType: &raw const avi_decompressor_outputs as *const REGPINTYPES,
            dwFlags: REG_PINFLAG_B_OUTPUT,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut avi_decompressor_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_NORMAL - 16; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(avi_decompressor_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const avi_decompressor_pins as *const REGFILTERPINS2; __lit } };

    static mut async_reader_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Stream,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut async_reader_pins: [REGFILTERPINS2; 1] = unsafe { [REGFILTERPINS2 {
        nMediaTypes: ARRAY_SIZE!(async_reader_outputs),
        lpMediaType: &raw const async_reader_outputs as *const REGPINTYPES,
        dwFlags: REG_PINFLAG_B_OUTPUT,
        ..core::mem::zeroed()
    }] };
    static mut async_reader_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_UNLIKELY; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(async_reader_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const async_reader_pins as *const REGFILTERPINS2; __lit } };

    static mut acm_wrapper_inputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Audio,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut acm_wrapper_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Audio,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut acm_wrapper_pins: [REGFILTERPINS2; 2] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(acm_wrapper_inputs),
            lpMediaType: &raw const acm_wrapper_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(acm_wrapper_outputs),
            lpMediaType: &raw const acm_wrapper_outputs as *const REGPINTYPES,
            dwFlags: REG_PINFLAG_B_OUTPUT,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut acm_wrapper_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_NORMAL - 16; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(acm_wrapper_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const acm_wrapper_pins as *const REGFILTERPINS2; __lit } };

    static mut mpeg_splitter_inputs: [REGPINTYPES; 4] = [
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Audio,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Video,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1System,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1VideoCD,
        },
    ];
    static mut mpeg_splitter_audio_outputs: [REGPINTYPES; 2] = [
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Audio,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Packet,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Audio,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1AudioPayload,
        },
    ];
    static mut mpeg_splitter_video_outputs: [REGPINTYPES; 2] = [
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Video,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Packet,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Video,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Payload,
        },
    ];
    static mut mpeg_splitter_pins: [REGFILTERPINS2; 3] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(mpeg_splitter_inputs),
            lpMediaType: &raw const mpeg_splitter_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            dwFlags: REG_PINFLAG_B_ZERO | REG_PINFLAG_B_OUTPUT,
            nMediaTypes: ARRAY_SIZE!(mpeg_splitter_audio_outputs),
            lpMediaType: &raw const mpeg_splitter_audio_outputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            dwFlags: REG_PINFLAG_B_ZERO | REG_PINFLAG_B_OUTPUT,
            nMediaTypes: ARRAY_SIZE!(mpeg_splitter_video_outputs),
            lpMediaType: &raw const mpeg_splitter_video_outputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut mpeg_splitter_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_NORMAL; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(mpeg_splitter_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const mpeg_splitter_pins as *const REGFILTERPINS2; __lit } };

    static mut avi_splitter_inputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Stream,
        clsMinorType: &raw const MEDIASUBTYPE_Avi,
    }];
    static mut avi_splitter_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut avi_splitter_pins: [REGFILTERPINS2; 2] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(avi_splitter_inputs),
            lpMediaType: &raw const avi_splitter_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            dwFlags: REG_PINFLAG_B_OUTPUT,
            nMediaTypes: ARRAY_SIZE!(avi_splitter_outputs),
            lpMediaType: &raw const avi_splitter_outputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut avi_splitter_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_NORMAL; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(avi_splitter_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const avi_splitter_pins as *const REGFILTERPINS2; __lit } };

    static mut wave_parser_inputs: [REGPINTYPES; 3] = [
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_WAVE,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_AU,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Stream,
            clsMinorType: &raw const MEDIASUBTYPE_AIFF,
        },
    ];
    static mut wave_parser_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Audio,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut wave_parser_pins: [REGFILTERPINS2; 2] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(wave_parser_inputs),
            lpMediaType: &raw const wave_parser_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            dwFlags: REG_PINFLAG_B_OUTPUT,
            nMediaTypes: ARRAY_SIZE!(wave_parser_outputs),
            lpMediaType: &raw const wave_parser_outputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut wave_parser_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = MERIT_UNLIKELY; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(wave_parser_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const wave_parser_pins as *const REGFILTERPINS2; __lit } };

    static mut mpeg_audio_codec_inputs: [REGPINTYPES; 3] = [
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Audio,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Packet,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Audio,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Payload,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Audio,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1AudioPayload,
        },
    ];
    static mut mpeg_audio_codec_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Audio,
        clsMinorType: &raw const MEDIASUBTYPE_PCM,
    }];
    static mut mpeg_audio_codec_pins: [REGFILTERPINS2; 2] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(mpeg_audio_codec_inputs),
            lpMediaType: &raw const mpeg_audio_codec_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            dwFlags: REG_PINFLAG_B_OUTPUT,
            nMediaTypes: ARRAY_SIZE!(mpeg_audio_codec_outputs),
            lpMediaType: &raw const mpeg_audio_codec_outputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut mpeg_audio_codec_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = 0x03680001; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(mpeg_audio_codec_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const mpeg_audio_codec_pins as *const REGFILTERPINS2; __lit } };

    static mut mpeg_video_codec_inputs: [REGPINTYPES; 2] = [
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Video,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Packet,
        },
        REGPINTYPES {
            clsMajorType: &raw const MEDIATYPE_Video,
            clsMinorType: &raw const MEDIASUBTYPE_MPEG1Payload,
        },
    ];
    static mut mpeg_video_codec_outputs: [REGPINTYPES; 1] = [REGPINTYPES {
        clsMajorType: &raw const MEDIATYPE_Video,
        clsMinorType: &raw const GUID_NULL,
    }];
    static mut mpeg_video_codec_pins: [REGFILTERPINS2; 2] = unsafe { [
        REGFILTERPINS2 {
            nMediaTypes: ARRAY_SIZE!(mpeg_video_codec_inputs),
            lpMediaType: &raw const mpeg_video_codec_inputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
        REGFILTERPINS2 {
            dwFlags: REG_PINFLAG_B_OUTPUT,
            nMediaTypes: ARRAY_SIZE!(mpeg_video_codec_outputs),
            lpMediaType: &raw const mpeg_video_codec_outputs as *const REGPINTYPES,
            ..unsafe { core::mem::zeroed() }
        },
    ] };
    static mut mpeg_video_codec_reg: REGFILTER2 = unsafe { { let mut __lit: REGFILTER2 = core::mem::zeroed(); __lit.dwVersion = 2; __lit.dwMerit = 0x40000001; __lit.__bindgen_anon_1.__bindgen_anon_2.cPins2 = ARRAY_SIZE!(mpeg_video_codec_pins); __lit.__bindgen_anon_1.__bindgen_anon_2.rgPins2 = &raw const mpeg_video_codec_pins as *const REGFILTERPINS2; __lit } };

    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = QUARTZ_DllRegisterServer();
    if hr < 0 {
        return hr;
    }

    hr = CoCreateInstance(
        &raw const CLSID_FilterMapper2,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &raw const IID_IFilterMapper2,
        &raw mut mapper as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    'done: {
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_VideoRenderer,
            RUSTCONV_WSTR_2578CE4F7F51.as_ptr(),
            core::ptr::null_mut(),
            &raw const CLSID_LegacyAmFilterCategory,
            core::ptr::null_mut(),
            &raw const video_renderer_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_VideoRendererDefault,
            RUSTCONV_WSTR_2578CE4F7F51.as_ptr(),
            core::ptr::null_mut(),
            &raw const CLSID_LegacyAmFilterCategory,
            core::ptr::null_mut(),
            &raw const video_renderer_default_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_VideoMixingRenderer9,
            RUSTCONV_WSTR_F7C6D1269C39.as_ptr(),
            core::ptr::null_mut(),
            &raw const CLSID_LegacyAmFilterCategory,
            core::ptr::null_mut(),
            &raw const vmr9_filter_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_AVIDec,
            RUSTCONV_WSTR_602D4DE054A1.as_ptr(),
            core::ptr::null_mut(),
            &raw const CLSID_LegacyAmFilterCategory,
            core::ptr::null_mut(),
            &raw const avi_decompressor_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_AsyncReader,
            RUSTCONV_WSTR_6D46E7CE0410.as_ptr(),
            core::ptr::null_mut(),
            &raw const CLSID_LegacyAmFilterCategory,
            core::ptr::null_mut(),
            &raw const async_reader_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_ACMWrapper,
            RUSTCONV_WSTR_630F9F4A3127.as_ptr(),
            core::ptr::null_mut(),
            &raw const CLSID_LegacyAmFilterCategory,
            core::ptr::null_mut(),
            &raw const acm_wrapper_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_AviSplitter,
            RUSTCONV_WSTR_2BDFA26AC3B6.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null(),
            &raw const avi_splitter_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_MPEG1Splitter,
            RUSTCONV_WSTR_61A113BD253E.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null(),
            &raw const mpeg_splitter_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_WAVEParser,
            RUSTCONV_WSTR_7C1512F8FAD2.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null(),
            &raw const wave_parser_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_CMpegAudioCodec,
            RUSTCONV_WSTR_F84CD40AD739.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null(),
            &raw const mpeg_audio_codec_reg,
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_RegisterFilter(
            mapper,
            &raw const CLSID_CMpegVideoCodec,
            RUSTCONV_WSTR_1334180E7A4E.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null(),
            &raw const mpeg_video_codec_reg,
        );
        if hr < 0 {
            break 'done;
        }
    }

    IFilterMapper2_Release(mapper);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    let mut mapper: *mut IFilterMapper2 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_FilterMapper2),
        core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IFilterMapper2),
        core::ptr::addr_of_mut!(mapper) as *mut LPVOID,
    );
    if hr < 0 {
        return hr;
    }

    'done: {
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::addr_of!(CLSID_LegacyAmFilterCategory),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_VideoRenderer),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::addr_of!(CLSID_LegacyAmFilterCategory),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_VideoRendererDefault),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::addr_of!(CLSID_LegacyAmFilterCategory),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_VideoMixingRenderer9),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::addr_of!(CLSID_LegacyAmFilterCategory),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_AVIDec),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::addr_of!(CLSID_LegacyAmFilterCategory),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_AsyncReader),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::addr_of!(CLSID_LegacyAmFilterCategory),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_ACMWrapper),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::null::<CLSID>(),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_AviSplitter),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::null::<CLSID>(),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_MPEG1Splitter),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::null::<CLSID>(),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_WAVEParser),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::null::<CLSID>(),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_CMpegAudioCodec),
        );
        if hr < 0 {
            break 'done;
        }
        hr = IFilterMapper2_UnregisterFilter(
            mapper,
            core::ptr::null::<CLSID>(),
            core::ptr::null::<OLECHAR>(),
            core::ptr::addr_of!(CLSID_CMpegVideoCodec),
        );
        if hr < 0 {
            break 'done;
        }
    }

    IFilterMapper2_Release(mapper);
    if hr >= 0 {
        hr = QUARTZ_DllUnregisterServer();
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn ICaptureGraphBuilder_FindInterface_Proxy(
    This: *mut ICaptureGraphBuilder,
    pCategory: *const GUID,
    pf: *mut IBaseFilter,
    riid: REFIID,
    ppint: *mut *mut core::ffi::c_void,
) -> HRESULT {
    return ICaptureGraphBuilder_RemoteFindInterface_Proxy(
        This,
        pCategory,
        pf,
        riid,
        ppint as *mut *mut IUnknown,
    );
}
#[no_mangle]
pub unsafe extern "system" fn ICaptureGraphBuilder_FindInterface_Stub(
    This: *mut ICaptureGraphBuilder,
    pCategory: *const GUID,
    pf: *mut IBaseFilter,
    riid: *const IID,
    ppint: *mut *mut IUnknown,
) -> HRESULT {
    return ICaptureGraphBuilder_FindInterface(
        This,
        pCategory,
        pf,
        riid,
        ppint as *mut *mut core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "system" fn ICaptureGraphBuilder2_FindInterface_Proxy(
    This: *mut ICaptureGraphBuilder2,
    pCategory: *const GUID,
    pType: *const GUID,
    pf: *mut IBaseFilter,
    riid: *const GUID,
    ppint: *mut *mut core::ffi::c_void,
) -> HRESULT {
    return ICaptureGraphBuilder2_RemoteFindInterface_Proxy(
        This,
        pCategory,
        pType,
        pf,
        riid,
        ppint as *mut *mut IUnknown,
    );
}
#[no_mangle]
pub unsafe extern "system" fn ICaptureGraphBuilder2_FindInterface_Stub(
    This: *mut ICaptureGraphBuilder2,
    pCategory: *const GUID,
    pType: *const GUID,
    pf: *mut IBaseFilter,
    riid: REFIID,
    ppint: *mut *mut IUnknown,
) -> HRESULT {
    return ICaptureGraphBuilder2_FindInterface(
        This,
        pCategory,
        pType,
        pf,
        riid,
        ppint as *mut *mut core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn qzdebugstr_guid(id: *const GUID) -> *const core::ffi::c_char {
    let mut i: core::ffi::c_int = 0;
    while !InterfaceDesc[i as usize].name.is_null() {
        if IsEqualGUID!(&InterfaceDesc[i as usize].riid, id) != false {
            return InterfaceDesc[i as usize].name;
        }
        i += 1;
    }

    return debugstr_guid(id);
}

#[no_mangle]
pub unsafe extern "system" fn AmpFactorToDB(ampfactor: i32) -> i32 {
    // FIXME("(%d) Stub!\n", ampfactor);
    0
}

#[no_mangle]
pub unsafe extern "system" fn DBToAmpFactor(db: i32) -> i32 {
    // FIXME channel-gated log from the c2rust anchor (__WINE_DBCL_FIXME on quartz default channel)
    FIXME!("(%d) Stub!\n", db);
    if db < -1000 {
        return 0;
    }
    return 100;
}

#[no_mangle]
pub unsafe extern "system" fn AMGetErrorTextA(hr: HRESULT, buffer: LPSTR, maxlen: DWORD) -> DWORD {
    let mut res: DWORD = 0;
    let mut errorW: [WCHAR; (MAX_ERROR_TEXT_LEN as _)] = [0; (MAX_ERROR_TEXT_LEN as _)];

    TRACE!("hr %#lx, buffer %p, maxlen %lu.\n", hr, buffer, maxlen);

    if buffer.is_null() {
        return 0 as DWORD;
    }

    res = AMGetErrorTextW(
        hr,
        core::ptr::addr_of_mut!(errorW) as LPWSTR,
        ARRAY_SIZE!(errorW) as DWORD,
    );
    if res == 0 {
        return 0 as DWORD;
    }

    res = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(errorW) as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        0 as LPCSTR,
        0 as LPBOOL,
    ) as DWORD;
    if res > maxlen || res == 0 {
        return 0 as DWORD;
    }

    return (WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(errorW) as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        buffer,
        maxlen as ::core::ffi::c_int,
        0 as LPCSTR,
        0 as LPBOOL,
    ) - 1 as ::core::ffi::c_int) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn AMGetErrorTextW(hr: HRESULT, buffer: LPWSTR, maxlen: DWORD) -> DWORD {
    let mut len: u32;
    let mut error: [WCHAR; (MAX_ERROR_TEXT_LEN as _)] = [0; (MAX_ERROR_TEXT_LEN as _)];

    if buffer.is_null() {
        return 0;
    }
    swprintf(
        &raw mut error as *mut WCHAR,
        (ARRAY_SIZE!(error)) as _,
        RUSTCONV_WSTR_BAFFEE0CFDEC.as_ptr(),
        hr,
    );
    len = wcslen(&raw mut error as *mut WCHAR) as u32;
    if len >= maxlen {
        return 0;
    }
    wcscpy(buffer, &raw mut error as *mut WCHAR);
    return len;
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:174 `static const IClassFactoryVtbl DSCF_Vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static DSCF_Vtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(DSCF_QueryInterface),
    AddRef: Some(DSCF_AddRef),
    Release: Some(DSCF_Release),
    CreateInstance: Some(DSCF_CreateInstance),
    LockServer: Some(DSCF_LockServer),
};
