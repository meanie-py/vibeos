//! quartz-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
// <stdint.h>/<stddef.h> names: no island allowlists those headers (ddraw used 26 of them).
// Fixed-width, so identical on every target; an island that does carry one shadows nothing
// (a glob import never conflicts with an item the prelude defines).
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type ptrdiff_t = isize;
pub use core::ptr::{addr_of, addr_of_mut};

// ================= debug ======================================================================
// The wine/debug.h channel (TRACE/ERR/WARN/FIXME): wine's own flag test on the default
// channel, then ros_dbg_log -- win32macros-rust's WINE_*! macros, which expand HERE (the
// channel storage and the ros_dbg_log extern are this crate's; `port resolve` writes them).
// MACROS, never out-of-line fns: an out-of-line wrapper is an optimization barrier that
// uncloaks latent ABI mismatches into ud2 (field manual §9.65).
#[macro_export] macro_rules! TRACE { ($($arg:tt)*) => { win32macros_rust::WINE_TRACE!($($arg)*) }; }
#[macro_export] macro_rules! ERR   { ($($arg:tt)*) => { win32macros_rust::WINE_ERR!($($arg)*) }; }
#[macro_export] macro_rules! WARN  { ($($arg:tt)*) => { win32macros_rust::WINE_WARN!($($arg)*) }; }
#[macro_export] macro_rules! FIXME { ($($arg:tt)*) => { win32macros_rust::WINE_FIXME!($($arg)*) }; }
pub use crate::{ERR, FIXME, TRACE, WARN};
// A Wine module's ReactOS-only TUs use reactos/debug.h too (crypt32's unixlib.c:
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS no-ops as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::WINE_UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= CRT ========================================================================
// NEVER hand-write memcpy/memset/memmove/memcmp in Rust: LLVM folds any byte-copy loop back into
// a call to the function itself → infinite self-recursion → silent hang. Import them (AGENTS.md).
extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

// bindgen does not emit NULL (a macro) nor NT_SUCCESS (an inline).
pub const NULL: *mut c_void = core::ptr::null_mut();
#[inline(always)]
pub fn NT_SUCCESS(s: NTSTATUS) -> bool {
    s >= 0
}
// Translations reach for the C MACRO forms too (`NT_SUCCESS!(st)`, `CONTAINING_RECORD!(p, T, f)`)
// and a fresh crate otherwise starts with `cannot find macro` in every module that walks a list.
// Address arithmetic, so neither needs an `unsafe` context of its own.
#[macro_export] macro_rules! NT_SUCCESS { ($s:expr) => { (($s) as i32) >= 0 }; }
#[macro_export] macro_rules! CONTAINING_RECORD {
    // An indexed member (`Tail.Overlay.DriverContext[0]`): offsetof the array plus the
    // element stride, as clang folds it -- offset_of! refuses an index.
    ($addr:expr, $ty:ty, $($field:ident).+ [ $idx:expr ] $(,)?) => {{
        const fn __elem<T, const N: usize>(_: *const [T; N]) -> usize {
            core::mem::size_of::<T>()
        }
        let slot = core::mem::MaybeUninit::<$ty>::uninit();
        let stride = __elem(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($field).+) });
        (($addr) as usize - (core::mem::offset_of!($ty, $($field).+) + ($idx) as usize * stride))
            as *mut $ty
    }};
    // C's field argument is a member PATH (`Tail.Overlay.ListEntry`), and the model
    // often leaves a trailing comma after a multi-line call.
    ($addr:expr, $ty:ty, $($field:ident).+ $(,)?) => {
        (($addr) as usize - core::mem::offset_of!($ty, $($field).+)) as *mut $ty
    };
}
pub use crate::{CONTAINING_RECORD, NT_SUCCESS};
// The Win32 header macros, ported once in win32macros-rust, not per module.
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_time, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const AMAP_ALLOW_SYSMEM: _VMRSurfaceAllocationFlags = _VMRSurfaceAllocationFlags_AMAP_ALLOW_SYSMEM; // island enum // gen:45ad4aa3f205
pub const AMAP_DIRECTED_FLIP: _VMRSurfaceAllocationFlags = _VMRSurfaceAllocationFlags_AMAP_DIRECTED_FLIP; // island enum // gen:98928e5255b3
pub const AM_FILTER_MISC_FLAGS_IS_RENDERER: _AM_FILTER_MISC_FLAGS = _AM_FILTER_MISC_FLAGS_AM_FILTER_MISC_FLAGS_IS_RENDERER; // island enum // gen:50c3a7e70276
pub const AM_MEDIAEVENT_NONOTIFY: tagAM_MEDIAEVENT_FLAGS = tagAM_MEDIAEVENT_FLAGS_AM_MEDIAEVENT_NONOTIFY; // island enum // gen:0eeba6a87a5f
pub const AM_RENDEREX_RENDERTOEXISTINGRENDERERS: _AM_RENSDEREXFLAGS = _AM_RENSDEREXFLAGS_AM_RENDEREX_RENDERTOEXISTINGRENDERERS; // island enum // gen:c4ff6964f518
pub const AM_SAMPLE_DATADISCONTINUITY: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_DATADISCONTINUITY; // island enum // gen:5eaf8a08a9d2
pub const AM_SAMPLE_PREROLL: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_PREROLL; // island enum // gen:69f2a227c574
pub const AM_SAMPLE_SPLICEPOINT: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_SPLICEPOINT; // island enum // gen:0fe301708558
pub const AM_SAMPLE_STOPVALID: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_STOPVALID; // island enum // gen:8eae89247af9
pub const AM_SAMPLE_TIMEVALID: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_TIMEVALID; // island enum // gen:8ca814dbe34c
pub const AM_SAMPLE_TYPECHANGED: tagAM_SAMPLE_PROPERTY_FLAGS = tagAM_SAMPLE_PROPERTY_FLAGS_AM_SAMPLE_TYPECHANGED; // island enum // gen:4f6a1f6040ec
pub const AM_SEEKING_AbsolutePositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_AbsolutePositioning; // island enum // gen:f57558033a9a
pub const AM_SEEKING_NoPositioning: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_NoPositioning; // island enum // gen:b087562bf3bb
pub const AM_SEEKING_ReturnTime: AM_SEEKING_SeekingFlags = AM_SEEKING_SeekingFlags_AM_SEEKING_ReturnTime; // island enum // gen:29b1290ff5a3
pub const CLSCTX_INPROC: u32 = 3; // cleanmgr-rust/src/prelude.rs // gen:cb5fecedc5ff
pub const CLSCTX_INPROC_SERVER: tagCLSCTX = tagCLSCTX_CLSCTX_INPROC_SERVER; // island enum // gen:a0abdc106437
pub const COINIT_MULTITHREADED: DWORD = 0; // appwiz-rust/src/prelude.rs // gen:109120391577
pub const CP_ACP: u32 = 0; // advapi32-sys/src/bindgen_amd64.rs // gen:b2344a3cbdb6
pub const D3DBACKBUFFER_TYPE_MONO: _D3DBACKBUFFER_TYPE = _D3DBACKBUFFER_TYPE_D3DBACKBUFFER_TYPE_MONO; // island enum // gen:52b9a94cad4a
pub const D3DCLEAR_TARGET: u32 = 1; // d3d8-rust/src/types_amd64.rs // gen:3bf549e783c2
pub const D3DDEVCAPS2_CAN_STRETCHRECT_FROM_TEXTURES: i32 = 0x10; // d3d9-rust/src/prelude.rs // gen:63461f315402
pub const D3DDEVTYPE_HAL: _D3DDEVTYPE = _D3DDEVTYPE_D3DDEVTYPE_HAL; // island enum // gen:ed6d85cbb155
pub const D3DFMT_A1R5G5B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_A1R5G5B5; // island enum // gen:6f9a88590099
pub const D3DFMT_A4R4G4B4: _D3DFORMAT = _D3DFORMAT_D3DFMT_A4R4G4B4; // island enum // gen:02f39479f797
pub const D3DFMT_A8R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_A8R8G8B8; // island enum // gen:9f6f0fc4c1b9
pub const D3DFMT_R5G6B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_R5G6B5; // island enum // gen:435d5f64d38c
pub const D3DFMT_R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_R8G8B8; // island enum // gen:f88f76c0d7f8
pub const D3DFMT_UYVY: _D3DFORMAT = _D3DFORMAT_D3DFMT_UYVY; // island enum // gen:c9a9f8fbc41f
pub const D3DFMT_X1R5G5B5: _D3DFORMAT = _D3DFORMAT_D3DFMT_X1R5G5B5; // island enum // gen:b1217078b2eb
pub const D3DFMT_X8R8G8B8: _D3DFORMAT = _D3DFORMAT_D3DFMT_X8R8G8B8; // island enum // gen:c6e7a7970fd6
pub const D3DFMT_YUY2: _D3DFORMAT = _D3DFORMAT_D3DFMT_YUY2; // island enum // gen:4e38141c3af4
pub const D3DLOCK_DISCARD: u32 = 8192; // d3d8-rust/src/types_amd64.rs // gen:4a4d7be81208
pub const D3DLOCK_READONLY: u32 = 16; // d3d8-rust/src/types_amd64.rs // gen:b1ad9f26e84f
pub const D3DMULTISAMPLE_NONE: _D3DMULTISAMPLE_TYPE = _D3DMULTISAMPLE_TYPE_D3DMULTISAMPLE_NONE; // island enum // gen:53293a12110b
pub const D3DPOOL_DEFAULT: _D3DPOOL = _D3DPOOL_D3DPOOL_DEFAULT; // island enum // gen:da3b87a3608d
pub const D3DPOOL_SYSTEMMEM: _D3DPOOL = _D3DPOOL_D3DPOOL_SYSTEMMEM; // island enum // gen:1fd728eeb6dc
pub const D3DPTEXTURECAPS_POW2: u32 = 2; // d3d8-rust/src/types_amd64.rs // gen:79d2e4cf7fc7
pub const D3DPTEXTURECAPS_SQUAREONLY: u32 = 32; // d3d8-rust/src/types_amd64.rs // gen:14bdf4788cfd
pub const D3DSWAPEFFECT_COPY: _D3DSWAPEFFECT = _D3DSWAPEFFECT_D3DSWAPEFFECT_COPY; // island enum // gen:8612e75ea134
pub const D3DTEXF_POINT: _D3DTEXTUREFILTERTYPE = _D3DTEXTUREFILTERTYPE_D3DTEXF_POINT; // island enum // gen:0dd8a7cdb73e
pub const D3DUSAGE_DYNAMIC: u32 = 512; // d3d8-rust/src/types_amd64.rs // gen:224f7392a9c5
pub const IBasicAudio_tid: strmbase_type_id = strmbase_type_id_IBasicAudio_tid; // island enum // gen:4916edcb7ba9
pub const IBasicVideo_tid: strmbase_type_id = strmbase_type_id_IBasicVideo_tid; // island enum // gen:fc4ee64f8ded
pub const IMediaControl_tid: strmbase_type_id = strmbase_type_id_IMediaControl_tid; // island enum // gen:c9497e556efe
pub const IMediaEvent_tid: strmbase_type_id = strmbase_type_id_IMediaEvent_tid; // island enum // gen:2f715135552c
pub const IMediaPosition_tid: strmbase_type_id = strmbase_type_id_IMediaPosition_tid; // island enum // gen:c77637310df3
pub const IVideoWindow_tid: strmbase_type_id = strmbase_type_id_IVideoWindow_tid; // island enum // gen:989349f5f2da
pub const MMSYSERR_MOREDATA: u32 = 21; // audiosrv-rust/src/types_amd64.rs // gen:38a0e03c3e62
pub const MixerPref9_ARAdjustXorY: _VMR9MixerPrefs = _VMR9MixerPrefs_MixerPref9_ARAdjustXorY; // island enum // gen:5cf02b2d6841
pub const MixerPref9_BiLinearFiltering: _VMR9MixerPrefs = _VMR9MixerPrefs_MixerPref9_BiLinearFiltering; // island enum // gen:9af4162c591d
pub const MixerPref9_NoDecimation: _VMR9MixerPrefs = _VMR9MixerPrefs_MixerPref9_NoDecimation; // island enum // gen:516436342268
pub const MixerPref9_RenderTargetRGB: _VMR9MixerPrefs = _VMR9MixerPrefs_MixerPref9_RenderTargetRGB; // island enum // gen:a16f8459416b
pub const PINDIR_INPUT: _PinDirection = _PinDirection_PINDIR_INPUT; // island enum // gen:2902775cbcf7
pub const PINDIR_OUTPUT: _PinDirection = _PinDirection_PINDIR_OUTPUT; // island enum // gen:2fd95f9ee6ea
pub const State_Paused: _FilterState = _FilterState_State_Paused; // island enum // gen:b14b70855898
pub const State_Stopped: _FilterState = _FilterState_State_Stopped; // island enum // gen:c1dc0b45a622
pub const VMR9ARMode_LetterBox: _VMR9AspectRatioMode = _VMR9AspectRatioMode_VMR9ARMode_LetterBox; // island enum // gen:fcc8cc7707d2
pub const VMR9AllocFlag_3DRenderTarget: _VMR9SurfaceAllocationFlags = _VMR9SurfaceAllocationFlags_VMR9AllocFlag_3DRenderTarget; // island enum // gen:fb0cafa73883
pub const VMR9AllocFlag_OffscreenSurface: _VMR9SurfaceAllocationFlags = _VMR9SurfaceAllocationFlags_VMR9AllocFlag_OffscreenSurface; // island enum // gen:2c76a4e2c032
pub const VMR9AllocFlag_TextureSurface: _VMR9SurfaceAllocationFlags = _VMR9SurfaceAllocationFlags_VMR9AllocFlag_TextureSurface; // island enum // gen:720d1e9b5a2b
pub const VMR9Mode_Renderless: _VMR9Mode = _VMR9Mode_VMR9Mode_Renderless; // island enum // gen:afc807143db6
pub const VMR9Mode_Windowed: _VMR9Mode = _VMR9Mode_VMR9Mode_Windowed; // island enum // gen:e002bf48e5d9
pub const VMR9Mode_Windowless: _VMR9Mode = _VMR9Mode_VMR9Mode_Windowless; // island enum // gen:3f329a853af0
pub const VMR9Sample_Discontinuity: _VMR9PresentationFlags = _VMR9PresentationFlags_VMR9Sample_Discontinuity; // island enum // gen:45b9af690a10
pub const VMR9Sample_Preroll: _VMR9PresentationFlags = _VMR9PresentationFlags_VMR9Sample_Preroll; // island enum // gen:044f7130d8aa
pub const VMR9Sample_SrcDstRectsValid: _VMR9PresentationFlags = _VMR9PresentationFlags_VMR9Sample_SrcDstRectsValid; // island enum // gen:f27aa8e83497
pub const VMR9Sample_SyncPoint: _VMR9PresentationFlags = _VMR9PresentationFlags_VMR9Sample_SyncPoint; // island enum // gen:af5adfbaf458
pub const VMR9Sample_TimeValid: _VMR9PresentationFlags = _VMR9PresentationFlags_VMR9Sample_TimeValid; // island enum // gen:83b5e95df8f7
pub const VMRMode_Renderless: _VMRMode = _VMRMode_VMRMode_Renderless; // island enum // gen:7fc70083d7cd
pub const VMRMode_Windowed: _VMRMode = _VMRMode_VMRMode_Windowed; // island enum // gen:8f1ad7f7c70f
pub const VMRMode_Windowless: _VMRMode = _VMRMode_VMRMode_Windowless; // island enum // gen:f717193644ec
pub const VMRSample_SrcDstRectsValid: _VMRPresentationFlags = _VMRPresentationFlags_VMRSample_SrcDstRectsValid; // island enum // gen:9f626fb2af5b
pub const VMRSample_TimeValid: _VMRPresentationFlags = _VMRPresentationFlags_VMRSample_TimeValid; // island enum // gen:a8a5c57b2d1b
pub const VT_ARRAY: VARENUM = VARENUM_VT_ARRAY; // island enum // gen:b7cf6ea32767
pub const VT_BSTR: VARENUM = VARENUM_VT_BSTR; // island enum // gen:a461f7adde45
pub const VT_EMPTY: VARENUM = VARENUM_VT_EMPTY; // island enum // gen:0c7d1552c581
pub const VT_UI1: VARENUM = VARENUM_VT_UI1; // island enum // gen:0a4d59b8f3a6
pub const WAVE_FORMAT_PCM: u32 = 1; // audiosrv-rust/src/types_amd64.rs // gen:a714b3b1550a
pub const __WINE_DBCL_FIXME: __wine_debug_class = 0; // comctl32-rust/src/prelude.rs // gen:2780c6213b17
pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // activeds-rust/src/prelude.rs // gen:845fcd2ce5ae
extern "C" {
    pub fn abs(x: i32) -> i32; // charmap-rust/src/prelude.rs // gen:0d23679e353a
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn qsort(base: *mut c_void, num: usize, width: usize, comp: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>); // cmd-rust/src/prelude.rs // gen:038a9bc4bb3d
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn strmbase_release_typelibs(); // evr-rust/src/prelude.rs // gen:44808a479f6f
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
    pub fn wcscat(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:587742793a2c
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcsdup(s: *const u16) -> *mut u16; // mf-rust/src/prelude.rs // gen:ed586c0aebe1
    pub fn wcslen(s: *const u16) -> usize; // access-rust/src/prelude.rs // gen:1246e81e5c62
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
    pub static GUID_NULL: IID; // evr-rust/src/types_amd64.rs // gen:baf72c332eee
}
extern "system" {
    pub fn AdjustWindowRectEx(arg1: LPRECT, arg2: DWORD, arg3: BOOL, arg4: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a8f999718935
    pub fn CLSIDFromString(arg1: LPCOLESTR, arg2: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:027bd053c436
    pub fn CancelIoEx(hFile: *mut c_void, lpOverlapped: LPOVERLAPPED) -> BOOL; // shell32-rust/src/island_i386.rs // gen:5e57e7ecf1e0
    pub fn ClientToScreen(arg1: HWND, arg2: LPPOINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c97a37b41925
    pub fn CloseHandle(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:4a43278b42fd
    pub fn CoCreateInstance( rclsid: *const CLSID, pUnkOuter: LPUNKNOWN, dwClsContext: DWORD, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:37c979b076a1
    pub fn CoInitializeEx(lpReserved: LPVOID, dwCoInit: DWORD) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:2431352e9bcb
    pub fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:08edf66ac946
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn CoTaskMemRealloc(ptr: LPVOID, size: SIZE_T) -> LPVOID; // aclui-rust/src/types_i386.rs // gen:4860dc8f7b8c
    pub fn CoUninitialize(); // aclui-rust/src/types_i386.rs // gen:663c56975056
    pub fn CreateEventW( arg1: LPSECURITY_ATTRIBUTES, bManualReset: BOOL, bInitialState: BOOL, lpName: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:f162982b6326
    pub fn CreateFileW( arg1: LPCWSTR, arg2: DWORD, arg3: DWORD, arg4: LPSECURITY_ATTRIBUTES, arg5: DWORD, arg6: DWORD, arg7: HANDLE, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:90b2fdf62411
    pub fn CreateIoCompletionPort( FileHandle: *mut ::core::ffi::c_void, ExistingCompletionPort: *mut ::core::ffi::c_void, CompletionKey: ULONG_PTR, NumberOfConcurrentThreads: ::core::ffi::c_ulong, ) -> HANDLE; // winlogon-sys/src/bindgen_i386.rs // gen:a96c56ad524f
    pub fn CreateSemaphoreW( arg1: LPSECURITY_ATTRIBUTES, arg2: LONG, arg3: LONG, arg4: LPCWSTR, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:a8f0a29b02d6
    pub fn CreateThread( arg1: LPSECURITY_ATTRIBUTES, arg2: DWORD, arg3: LPTHREAD_START_ROUTINE, arg4: PVOID, arg5: DWORD, arg6: PDWORD, ) -> HANDLE; // aclui-rust/src/types_i386.rs // gen:29214eec4ab3
    pub fn CreateThreadpoolWork( pfnwk: PTP_WORK_CALLBACK, pv: *mut ::core::ffi::c_void, pcbe: PTP_CALLBACK_ENVIRON, ) -> PTP_WORK; // winlogon-sys/src/bindgen_i386.rs // gen:6847049305c2
    pub fn CreateWindowExW( dwExStyle: DWORD, lpClassName: LPCWSTR, lpWindowName: LPCWSTR, dwStyle: DWORD, X: ::core::ffi::c_int, Y: ::core::ffi::c_int, nWidth: ::core::ffi::c_int, nHeight: ::core::ffi::c_int, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: LPVOID, ) -> HWND; // aclui-rust/src/types_i386.rs // gen:13b93f968a36
    pub fn DefWindowProcW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:aca94375b75d
    pub fn DeleteCriticalSection(arg1: PCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:7893eb6ab4e4
    pub fn DestroyWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:b6137cacf702
    pub fn DirectDrawCreateEx(driver_guid: *mut GUID, ddraw: *mut *mut core::ffi::c_void, interface_iid: *const GUID, outer: *mut IUnknown,) -> HRESULT; // ddraw-rust/src/ddraw/main.rs // gen:1a2c9b1b9b88
    pub fn DirectSoundCreate8( lpGUID: LPCGUID, ppDS8: *mut LPDIRECTSOUND8, pUnkOuter: LPUNKNOWN, ) -> HRESULT; // dxdiag-rust/src/prelude.rs // gen:e73b833129a3
    pub fn DispatchMessageW(arg1: *const MSG) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:a39094df6b0b
    pub fn EnterCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:b4d73724c7aa
    pub fn EnumDisplayMonitors( arg1: HDC, arg2: LPCRECT, arg3: MONITORENUMPROC, arg4: LPARAM, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:e07603f3b1d4
    pub fn FreeLibrary(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fcc80d36382e
    pub fn GetClientRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ef10fc0cc6f5
    pub fn GetCurrentThread() -> HANDLE; // aclui-rust/src/types_i386.rs // gen:dde70d52bf8b
    pub fn GetDC(arg1: HWND) -> HDC; // aclui-rust/src/types_i386.rs // gen:39c5b894d19a
    pub fn GetDesktopWindow() -> HWND; // aclui-rust/src/types_i386.rs // gen:dec8495c75ca
    pub fn GetFileSizeEx(arg1: HANDLE, arg2: PLARGE_INTEGER) -> BOOL; // aclui-rust/src/types_i386.rs // gen:42db974baa0e
    pub fn GetLastError() -> DWORD; // aclui-rust/src/types_i386.rs // gen:50e246193424
    pub fn GetMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:2b769d30b290
    pub fn GetMonitorInfoW(arg1: HMONITOR, arg2: LPMONITORINFO) -> BOOL; // aclui-rust/src/types_i386.rs // gen:961fd7b1cff4
    pub fn GetOverlappedResult( hFile: *mut ::core::ffi::c_void, lpOverlapped: LPOVERLAPPED, lpNumberOfBytesTransferred: LPDWORD, bWait: ::core::ffi::c_int, ) -> BOOL; // winlogon-sys/src/bindgen_i386.rs // gen:8489d752c99f
    pub fn GetProcAddress(arg1: HINSTANCE, arg2: LPCSTR) -> FARPROC; // aclui-rust/src/types_i386.rs // gen:2f213353c565
    pub fn GetQueuedCompletionStatus( CompletionPort: *mut ::core::ffi::c_void, lpNumberOfBytesTransferred: LPDWORD, lpCompletionKey: PULONG_PTR, lpOverlapped: *mut LPOVERLAPPED, dwMilliseconds: ::core::ffi::c_ulong, ) -> BOOL; // winlogon-sys/src/bindgen_i386.rs // gen:7c97f5ca2655
    pub fn GetSystemInfo(arg1: LPSYSTEM_INFO); // aclui-rust/src/types_i386.rs // gen:f081721b8f5f
    pub fn GetSystemMetrics(arg1: ::core::ffi::c_int) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:33a0dab07dca
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    #[cfg_attr(target_arch = "x86", link_name = "GetWindowLongW")]
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: INT) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:79545aae4953
    pub fn GetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int) -> LONG; // aclui-rust/src/types_i386.rs // gen:f8e45f883779
    pub fn GetWindowPlacement(arg1: HWND, arg2: *mut WINDOWPLACEMENT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:fb158f1f4e51
    pub fn GetWindowRect(arg1: HWND, arg2: LPRECT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c643e52829aa
    pub fn GetWindowTextLengthW(arg1: HWND) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:83c4756df742
    pub fn GetWindowTextW( hWnd: HWND, lpString: LPWSTR, nMaxCount: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:26465c0666ad
    pub fn InitializeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:2e9ad6da207d
    pub fn InitializeCriticalSectionEx( lpCriticalSection: LPCRITICAL_SECTION, dwSpinCount: u32, Flags: u32, ) -> BOOL; // msvcrt-sys/src/bindgen_i386.rs // gen:90fdae6c8e87
    pub fn IsWindow(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:40af86961eab
    pub fn IsWindowVisible(arg1: HWND) -> BOOL; // aclui-rust/src/types_i386.rs // gen:284c2890a15a
    pub fn LeaveCriticalSection(arg1: LPCRITICAL_SECTION); // aclui-rust/src/types_i386.rs // gen:d32c25758174
    pub fn LoadLibraryA(arg1: LPCSTR) -> HINSTANCE; // aclui-rust/src/types_i386.rs // gen:fd1cf5811182
    pub fn MonitorFromRect(arg1: LPCRECT, arg2: DWORD) -> HMONITOR; // aclui-rust/src/types_i386.rs // gen:039be62bb17d
    pub fn MonitorFromWindow(arg1: HWND, arg2: DWORD) -> HMONITOR; // aclui-rust/src/types_i386.rs // gen:a7d129f06074
    pub fn OffsetRect(arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:268f21e4edae
    pub fn PeekMessageW(arg1: LPMSG, arg2: HWND, arg3: UINT, arg4: UINT, arg5: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:8662c61ca102
    pub fn PostMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:0a9a5cfcc4a2
    pub fn PostQueuedCompletionStatus( CompletionPort: *mut ::core::ffi::c_void, dwNumberOfBytesTransferred: ::core::ffi::c_ulong, dwCompletionKey: ULONG_PTR, lpOverlapped: LPOVERLAPPED, ) -> BOOL; // winlogon-sys/src/bindgen_i386.rs // gen:4f24e4808499
    pub fn PostThreadMessageW(arg1: DWORD, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> BOOL; // aclui-rust/src/types_i386.rs // gen:715d31b9109d
    pub fn ReadFile( arg1: HANDLE, arg2: PVOID, arg3: DWORD, arg4: PDWORD, arg5: LPOVERLAPPED, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:49bda6930c6d
    pub fn RedrawWindow(arg1: HWND, arg2: LPCRECT, arg3: HRGN, arg4: UINT) -> BOOL; // aclui-rust/src/types_i386.rs // gen:64f80ad809d1
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:d83c13224bef
    pub fn RegCreateKeyExW( hKey: HKEY, lpSubKey: LPCWSTR, Reserved: DWORD, lpClass: LPWSTR, dwOptions: DWORD, samDesired: REGSAM, lpSecurityAttributes: LPSECURITY_ATTRIBUTES, phkResult: PHKEY, lpdwDisposition: PDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:987a8cb30309
    pub fn RegDeleteKeyW(hKey: HKEY, lpSubKey: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:76786a34a2a4
    pub fn RegDeleteTreeW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // fontext-rust/src/types_i386.rs // gen:7e9cdd05f4e1
    pub fn RegDeleteValueW(arg1: HKEY, arg2: LPCWSTR) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:305078a7d5c4
    pub fn RegEnumKeyExW( hKey: HKEY, dwIndex: DWORD, lpName: LPWSTR, lpcchName: LPDWORD, lpReserved: LPDWORD, lpClass: LPWSTR, lpcchClass: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:8762af9c2c00
    pub fn RegEnumValueW( hKey: HKEY, dwIndex: DWORD, lpValueName: LPWSTR, lpcchValueName: LPDWORD, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:9e72c4863aed
    pub fn RegOpenKeyExW( arg1: HKEY, arg2: LPCWSTR, arg3: DWORD, arg4: REGSAM, arg5: PHKEY, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:a5045db5aff0
    pub fn RegQueryInfoKeyW( hKey: HKEY, lpClass: LPWSTR, lpcchClass: LPDWORD, lpReserved: LPDWORD, lpcSubKeys: LPDWORD, lpcbMaxSubKeyLen: LPDWORD, lpcbMaxClassLen: LPDWORD, lpcValues: LPDWORD, lpcbMaxValueNameLen: LPDWORD, lpcbMaxValueLen: LPDWORD, lpcbSecurityDescriptor: LPDWORD, lpftLastWriteTime: PFILETIME, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:39a7cbd12206
    pub fn RegQueryValueExW( hKey: HKEY, lpValueName: LPCWSTR, lpReserved: LPDWORD, lpType: LPDWORD, lpData: LPBYTE, lpcbData: LPDWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:cef016468a4f
    pub fn RegSetValueExW( hKey: HKEY, lpValueName: LPCWSTR, Reserved: DWORD, dwType: DWORD, lpData: *const BYTE, cbData: DWORD, ) -> LSTATUS; // ddraw-rust/src/types_i386.rs // gen:0e225f333c0f
    pub fn RegisterClassW(arg1: *const WNDCLASSW) -> ATOM; // aclui-rust/src/types_i386.rs // gen:a0f3499ecb71
    pub fn ReleaseDC(arg1: HWND, arg2: HDC) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:0952239cd2d2
    pub fn ReleaseSemaphore(arg1: HANDLE, arg2: LONG, arg3: LPLONG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:1ea006080465
    pub fn ResetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:f83aa24fa569
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCreateVector(arg1: ::core::ffi::c_ushort, arg2: LONG, arg3: ULONG) -> *mut SAFEARRAY; // msctf-rust/src/types_i386.rs // gen:f479b416d4f8
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SendMessageW(arg1: HWND, arg2: UINT, arg3: WPARAM, arg4: LPARAM) -> LRESULT; // aclui-rust/src/types_i386.rs // gen:9028b9ea3245
    pub fn SetEvent(arg1: HANDLE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:198f85e2baee
    pub fn SetFilePointer(arg1: HANDLE, arg2: LONG, arg3: PLONG, arg4: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:5bf26683f6db
    pub fn SetParent(arg1: HWND, arg2: HWND) -> HWND; // aclui-rust/src/types_i386.rs // gen:64886cd53ce0
    pub fn SetRect( arg1: LPRECT, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:9d720f054480
    pub fn SetThreadDescription(hThread: *mut ::core::ffi::c_void, lpThreadDescription: PCWSTR) -> HRESULT; // winlogon-sys/src/bindgen_i386.rs // gen:071c8128c0c9
    #[cfg_attr(target_arch = "x86", link_name = "SetWindowLongW")]
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: INT, dwNewLong: LONG_PTR) -> LONG_PTR; // charmap-rust/src/prelude.rs // gen:07cfdf4cb040
    pub fn SetWindowLongW(arg1: HWND, arg2: ::core::ffi::c_int, arg3: LONG) -> LONG; // aclui-rust/src/types_i386.rs // gen:d2848a99266a
    pub fn SetWindowPos( arg1: HWND, arg2: HWND, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: UINT, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bbf7b4058eae
    pub fn SetWindowTextW(arg1: HWND, arg2: LPCWSTR) -> BOOL; // aclui-rust/src/types_i386.rs // gen:ae46b8770144
    pub fn ShowWindow(arg1: HWND, arg2: ::core::ffi::c_int) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a99a94e9f6ba
    pub fn SleepConditionVariableCS(ConditionVariable: PRTL_CONDITION_VARIABLE, CriticalSection: PRTL_CRITICAL_SECTION, Timeout: DWORD,) -> BOOL; // kernel32-vista-rust/src/sync.rs // gen:a1992efda5d9
    pub fn StretchDIBits( arg1: HDC, arg2: ::core::ffi::c_int, arg3: ::core::ffi::c_int, arg4: ::core::ffi::c_int, arg5: ::core::ffi::c_int, arg6: ::core::ffi::c_int, arg7: ::core::ffi::c_int, arg8: ::core::ffi::c_int, arg9: ::core::ffi::c_int, arg10: *const ::core::ffi::c_void, arg11: *const BITMAPINFO, arg12: UINT, arg13: DWORD, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:3a6d984457c1
    pub fn StringFromGUID2(id: *const GUID, str_: LPOLESTR, cmax: INT) -> INT; // aclui-rust/src/types_i386.rs // gen:e4bd2163ab64
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn TranslateMessage(arg1: *const MSG) -> BOOL; // aclui-rust/src/types_i386.rs // gen:66dd7ed322c3
    pub fn TrySubmitThreadpoolCallback(callback: PVOID, userdata: PVOID, environment: PVOID) -> BOOL; // kernel32-vista-rust/src/threadpool.rs // gen:5b6574ad9c05
    pub fn UnregisterClassW(arg1: LPCWSTR, arg2: HINSTANCE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:840c9d3f3b80
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn VirtualAlloc(arg1: PVOID, arg2: SIZE_T, arg3: DWORD, arg4: DWORD) -> PVOID; // aclui-rust/src/types_i386.rs // gen:e1ee9e8e7558
    pub fn VirtualFree(arg1: PVOID, arg2: SIZE_T, arg3: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:372eb986c96a
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD; // aclui-rust/src/types_i386.rs // gen:0d4f240a125e
    pub fn WaitForThreadpoolWorkCallbacks(pwk: PTP_WORK, fCancelPendingCallbacks: ::core::ffi::c_int); // winlogon-sys/src/bindgen_i386.rs // gen:9b4f7a3f73d7
    pub fn WakeAllConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:e164de514767
    pub fn WakeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE); // kernel32-vista-rust/src/sync.rs // gen:328d4f042ce9
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn acmStreamClose(has: HACMSTREAM, fdwClose: DWORD) -> MMRESULT; // sndrec32-rust/src/types_i386.rs // gen:5b190c4ed915
    pub fn acmStreamConvert(has: HACMSTREAM, pash: PACMSTREAMHEADER, fdwConvert: DWORD) -> MMRESULT; // sndrec32-rust/src/types_i386.rs // gen:3c73b7d12217
    pub fn acmStreamOpen( phas: PHACMSTREAM, had: HACMDRIVER, pwfxSrc: PWAVEFORMATEX, pwfxDst: PWAVEFORMATEX, pwfltr: PWAVEFILTER, dwCallback: DWORD_PTR, dwInstance: DWORD_PTR, fdwOpen: DWORD, ) -> MMRESULT; // sndrec32-rust/src/types_i386.rs // gen:ca415b250531
    pub fn acmStreamPrepareHeader( has: HACMSTREAM, pash: PACMSTREAMHEADER, fdwPrepare: DWORD, ) -> MMRESULT; // sndrec32-rust/src/types_i386.rs // gen:137b02fee199
    pub fn acmStreamUnprepareHeader( has: HACMSTREAM, pash: PACMSTREAMHEADER, fdwUnprepare: DWORD, ) -> MMRESULT; // sndrec32-rust/src/types_i386.rs // gen:99655d9222de
    pub fn lstrcpynW(arg1: LPWSTR, arg2: LPCWSTR, arg3: ::core::ffi::c_int) -> LPWSTR; // aclui-rust/src/types_i386.rs // gen:0abd4a9770ae
    pub fn timeGetTime() -> DWORD; // dsound-rust/src/types_i386.rs // gen:901f856d0d48
}
// ==== end port resolve ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::quartz::window::BaseControlWindowImpl_AddRef;
pub use crate::quartz::window::BaseControlWindowImpl_GetIDsOfNames;
pub use crate::quartz::window::BaseControlWindowImpl_GetMaxIdealImageSize;
pub use crate::quartz::window::BaseControlWindowImpl_GetMinIdealImageSize;
pub use crate::quartz::window::BaseControlWindowImpl_GetRestorePosition;
pub use crate::quartz::window::BaseControlWindowImpl_GetTypeInfo;
pub use crate::quartz::window::BaseControlWindowImpl_GetTypeInfoCount;
pub use crate::quartz::window::BaseControlWindowImpl_GetWindowPosition;
pub use crate::quartz::window::BaseControlWindowImpl_HideCursor;
pub use crate::quartz::window::BaseControlWindowImpl_Invoke;
pub use crate::quartz::window::BaseControlWindowImpl_IsCursorHidden;
pub use crate::quartz::window::BaseControlWindowImpl_NotifyOwnerMessage;
pub use crate::quartz::window::BaseControlWindowImpl_QueryInterface;
pub use crate::quartz::window::BaseControlWindowImpl_Release;
pub use crate::quartz::window::BaseControlWindowImpl_SetWindowForeground;
pub use crate::quartz::window::BaseControlWindowImpl_SetWindowPosition;
pub use crate::quartz::window::BaseControlWindowImpl_get_AutoShow;
pub use crate::quartz::window::BaseControlWindowImpl_get_BackgroundPalette;
pub use crate::quartz::window::BaseControlWindowImpl_get_BorderColor;
pub use crate::quartz::window::BaseControlWindowImpl_get_Caption;
pub use crate::quartz::window::BaseControlWindowImpl_get_FullScreenMode;
pub use crate::quartz::window::BaseControlWindowImpl_get_Height;
pub use crate::quartz::window::BaseControlWindowImpl_get_Left;
pub use crate::quartz::window::BaseControlWindowImpl_get_MessageDrain;
pub use crate::quartz::window::BaseControlWindowImpl_get_Owner;
pub use crate::quartz::window::BaseControlWindowImpl_get_Top;
pub use crate::quartz::window::BaseControlWindowImpl_get_Visible;
pub use crate::quartz::window::BaseControlWindowImpl_get_Width;
pub use crate::quartz::window::BaseControlWindowImpl_get_WindowState;
pub use crate::quartz::window::BaseControlWindowImpl_get_WindowStyle;
pub use crate::quartz::window::BaseControlWindowImpl_get_WindowStyleEx;
pub use crate::quartz::window::BaseControlWindowImpl_put_AutoShow;
pub use crate::quartz::window::BaseControlWindowImpl_put_BackgroundPalette;
pub use crate::quartz::window::BaseControlWindowImpl_put_BorderColor;
pub use crate::quartz::window::BaseControlWindowImpl_put_Caption;
pub use crate::quartz::window::BaseControlWindowImpl_put_FullScreenMode;
pub use crate::quartz::window::BaseControlWindowImpl_put_Height;
pub use crate::quartz::window::BaseControlWindowImpl_put_Left;
pub use crate::quartz::window::BaseControlWindowImpl_put_MessageDrain;
pub use crate::quartz::window::BaseControlWindowImpl_put_Owner;
pub use crate::quartz::window::BaseControlWindowImpl_put_Top;
pub use crate::quartz::window::BaseControlWindowImpl_put_Visible;
pub use crate::quartz::window::BaseControlWindowImpl_put_Width;
pub use crate::quartz::window::BaseControlWindowImpl_put_WindowState;
pub use crate::quartz::window::BaseControlWindowImpl_put_WindowStyle;
pub use crate::quartz::window::BaseControlWindowImpl_put_WindowStyleEx;
pub use crate::quartz::dsoundrender::State_Running;
pub use crate::quartz::main::array_reserve;
pub use crate::quartz::parser::avi_splitter_create;
pub use crate::quartz::memallocator::mem_allocator_create;
pub use crate::quartz::parser::mpeg1_splitter_create;
pub use crate::quartz::main::qzdebugstr_guid;
pub use crate::quartz::videorenderer::video_renderer_create;
pub use crate::quartz::videorenderer::video_renderer_default_create;
pub use crate::quartz::window::video_window_cleanup;
pub use crate::quartz::window::video_window_create_window;
pub use crate::quartz::window::video_window_init;
pub use crate::quartz::window::video_window_unregister_class;
pub use crate::quartz::vmr7::vmr7_create;
pub use crate::quartz::vmr7_presenter::vmr7_presenter_create;
pub use crate::quartz::vmr9::vmr9_create;
pub use crate::quartz::parser::wave_parser_create;
// ==== end cross-TU definitions ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const D3DCREATE_MIXED_VERTEXPROCESSING: i32 = 0x80; // clang, vmr9.c
pub const MAX_ERROR_TEXT_LEN: i32 = 0xA0; // clang, main.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// AMVACompBufferInfo: c2rust, vmr7.c
pub type AMVACompBufferInfo = _tag_AMVACompBufferInfo;
// AMVAInternalMemInfo: c2rust, vmr7.c
pub type AMVAInternalMemInfo = _tag_AMVAInternalMemInfo;
// CONDITION_VARIABLE: c2rust, dsoundrender.c
pub type CONDITION_VARIABLE = RTL_CONDITION_VARIABLE;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn ICDecompress(
        hic: HIC,
        dwFlags: DWORD,
        lpbiFormat: LPBITMAPINFOHEADER,
        lpData: LPVOID,
        lpbi: LPBITMAPINFOHEADER,
        lpBits: LPVOID,
    ) -> DWORD; // avidec.c
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // filtergraph.c
    pub fn ros_dbg_log(
        cls: __wine_debug_class,
        ch: *mut __wine_debug_channel,
        file: *const ::core::ffi::c_char,
        func: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int; // acmwrapper.c
    pub fn strmbase_dump_media_type(mt: *const AM_MEDIA_TYPE); // dsoundrender.c
    pub fn strmbase_filter_cleanup(filter: *mut strmbase_filter); // acmwrapper.c
    pub fn strmbase_filter_init(
        filter: *mut strmbase_filter,
        outer: *mut IUnknown,
        clsid: *const CLSID,
        func_table: *const strmbase_filter_ops,
    ); // acmwrapper.c
    pub fn strmbase_get_typeinfo(tid: strmbase_type_id, typeinfo: *mut *mut ITypeInfo) -> HRESULT; // dsoundrender.c
    pub fn strmbase_passthrough_cleanup(passthrough: *mut strmbase_passthrough); // acmwrapper.c
    pub fn strmbase_passthrough_init(passthrough: *mut strmbase_passthrough, outer: *mut IUnknown); // acmwrapper.c
    pub fn strmbase_renderer_cleanup(filter: *mut strmbase_renderer); // videorenderer.c
    pub fn strmbase_renderer_init(
        filter: *mut strmbase_renderer,
        outer: *mut IUnknown,
        clsid: *const CLSID,
        sink_name: *const WCHAR,
        ops: *const strmbase_renderer_ops,
    ); // videorenderer.c
    pub fn strmbase_sink_cleanup(pin: *mut strmbase_sink); // acmwrapper.c
    pub fn strmbase_sink_init(
        pin: *mut strmbase_sink,
        filter: *mut strmbase_filter,
        name: *const WCHAR,
        ops: *const strmbase_sink_ops,
        allocator: *mut IMemAllocator,
    ); // acmwrapper.c
    pub fn strmbase_source_cleanup(pin: *mut strmbase_source); // acmwrapper.c
    pub fn strmbase_source_init(
        pin: *mut strmbase_source,
        filter: *mut strmbase_filter,
        name: *const WCHAR,
        func_table: *const strmbase_source_ops,
    ); // acmwrapper.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // filesource.c
    pub fn wcsrchr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut wchar_t; // filesource.c
}
extern "system" {
    pub fn BaseFilterImpl_IncrementPinVersion(filter: *mut strmbase_filter); // filesource.c
    pub fn BaseOutputPinImpl_AttemptConnection(
        pin: *mut strmbase_source,
        peer: *mut IPin,
        mt: *const AM_MEDIA_TYPE,
    ) -> HRESULT; // acmwrapper.c
    pub fn BaseOutputPinImpl_DecideAllocator(
        pin: *mut strmbase_source,
        peer: *mut IMemInputPin,
        allocator: *mut *mut IMemAllocator,
    ) -> HRESULT; // acmwrapper.c
    pub fn CopyMediaType(pDest: *mut AM_MEDIA_TYPE, pSrc: *const AM_MEDIA_TYPE) -> HRESULT; // acmwrapper.c
    pub fn DeleteMediaType(pMediaType: *mut AM_MEDIA_TYPE); // avidec.c
    pub fn FreeMediaType(pMediaType: *mut AM_MEDIA_TYPE); // acmwrapper.c
    pub fn ICClose(hic: HIC) -> LRESULT; // avidec.c
    pub fn ICLocate(
        fccType: DWORD,
        fccHandler: DWORD,
        lpbiIn: LPBITMAPINFOHEADER,
        lpbiOut: LPBITMAPINFOHEADER,
        wFlags: WORD,
    ) -> HIC; // avidec.c
    pub fn ICSendMessage(hic: HIC, msg: UINT, dw1: DWORD_PTR, dw2: DWORD_PTR) -> LRESULT; // avidec.c
    pub fn ICaptureGraphBuilder2_RemoteFindInterface_Proxy(
        This: *mut ICaptureGraphBuilder2,
        pCategory: *const GUID,
        pType: *const GUID,
        pf: *mut IBaseFilter,
        riid: *const IID,
        ppint: *mut *mut IUnknown,
    ) -> HRESULT; // main.c
    pub fn ICaptureGraphBuilder_RemoteFindInterface_Proxy(
        This: *mut ICaptureGraphBuilder,
        pCategory: *const GUID,
        pf: *mut IBaseFilter,
        riid: *const IID,
        ppint: *mut *mut IUnknown,
    ) -> HRESULT; // main.c
    pub fn QUARTZ_DllGetClassObject(_: *const CLSID, _: *const IID, _: *mut LPVOID) -> HRESULT; // main.c
    pub fn QUARTZ_DllMain(_: HINSTANCE, _: DWORD, _: LPVOID) -> BOOL; // main.c
    pub fn QUARTZ_DllRegisterServer() -> HRESULT; // main.c
    pub fn QUARTZ_DllUnregisterServer() -> HRESULT; // main.c
    pub fn SubmitThreadpoolWork(pwk: PTP_WORK); // filtergraph.c
}
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
pub type __wine_debug_class = ::core::ffi::c_int; // enum, wine/debug.h
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_quartz: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x71\x75\x61\x72\x74\x7a\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_quartz };
// ==== end wine debug channels ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! D3DCOLOR_XRGB { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { (((::win32macros_rust::c_arith::c_or((::win32macros_rust::c_arith::c_or((::win32macros_rust::c_arith::c_or(((0xffi32 & 0xffi32) << 24i32), (::win32macros_rust::c_arith::c_shl((::win32macros_rust::c_arith::c_and($p0, 0xffi32)), 16i32)))), (::win32macros_rust::c_arith::c_shl((::win32macros_rust::c_arith::c_and($p1, 0xffi32)), 8i32)))), (::win32macros_rust::c_arith::c_and($p2, 0xffi32))))) as D3DCOLOR) }; } // gen:c1df0fc36112
#[macro_export] macro_rules! ICDecompressBegin { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 12)) as _), (($p1) as DWORD_PTR), (($p2) as DWORD_PTR)) }; } // gen:f488873244b1
#[macro_export] macro_rules! ICDecompressEnd { ($p0:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 14)) as _), ((0) as _), ((0) as _)) }; } // gen:7dd59d0a353a
#[macro_export] macro_rules! ICDecompressExEnd { ($p0:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 63)) as _), ((0) as _), ((0) as _)) }; } // gen:3135f6a1ab79
#[macro_export] macro_rules! ICDecompressGetFormat { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ((ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 10)) as _), (($p1) as DWORD_PTR), (($p2) as DWORD_PTR))) as LONG) }; } // gen:06ff6b555e38
#[macro_export] macro_rules! ICDecompressGetFormatSize { ($p0:expr, $p1:expr $(,)?) => { ((ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 10)) as _), (($p1) as DWORD_PTR), ((core::ptr::null_mut::<c_void>()) as DWORD_PTR))) as LONG) }; } // gen:55bd3d43cba0
#[macro_export] macro_rules! ICDecompressQuery { ($p0:expr, $p1:expr, $p2:expr $(,)?) => { ICSendMessage((($p0) as _), ((((0x4000 + 0x0000) + 11)) as _), (($p1) as DWORD_PTR), (($p2) as DWORD_PTR)) }; } // gen:d40ce24d58eb
#[macro_export] macro_rules! IsEqualIID { ($p0:expr, $p1:expr $(,)?) => { (((memcmp((($p0) as _), (($p1) as _), ((core::mem::size_of::<GUID>()) as _))) as isize == 0) as c_int) }; } // gen:aa85287a8771
#[macro_export] macro_rules! MAKEFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:67ca4a0bacc7
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_UI4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ulVal }; } // gen:419fb51bc82e
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
#[macro_export] macro_rules! mmioFOURCC { ($p0:expr, $p1:expr, $p2:expr, $p3:expr $(,)?) => { ((((((($p0) as BYTE)) as DWORD) | ((((($p1) as BYTE)) as DWORD) << 8)) | ((((($p2) as BYTE)) as DWORD) << 16)) | ((((($p3) as BYTE)) as DWORD) << 24)) }; } // gen:1c4ece2a2146
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const CW_USEDEFAULT: c_int = ((0x80000000u32) as c_int); // gen:5affe1df4577
pub const DDERR_INVALIDPIXELFORMAT: HRESULT = (((((((1) as c_uint) << 31) | (((0x876) as c_uint) << 16)) | ((145) as c_uint))) as HRESULT); // gen:5c0460af4d38
pub const DSERR_NODRIVER: HRESULT = (((((((1) as c_uint) << 31) | (((0x878) as c_uint) << 16)) | ((120) as c_uint))) as HRESULT); // gen:c7583ebde000
pub const E_ABORT: HRESULT = ((0x80004004u32) as HRESULT); // gen:aace7783eaab
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
pub const HKEY_CLASSES_ROOT: HKEY = ((((((0x80000000u32) as LONG)) as LONG_PTR)) as HKEY); // gen:76d941b315d7
pub const HWND_TOP: HWND = 0x0usize as HWND; // gen:1312707d72c6
#[inline] // gen:c287a0f37e30
pub unsafe fn IAMFilterMiscFlags_GetMiscFlags(This: *mut IAMFilterMiscFlags) -> ULONG { ((*(*This).lpVtbl).GetMiscFlags.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5b3f11945206
pub unsafe fn IAMFilterMiscFlags_Release(This: *mut IAMFilterMiscFlags) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73085ca3875a
pub unsafe fn IAMGraphBuilderCallback_CreatedFilter(This: *mut IAMGraphBuilderCallback, pFil: *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).CreatedFilter.unwrap_unchecked())(This, pFil) } // widl C wrapper
#[inline] // gen:c5cd1f282a35
pub unsafe fn IAMGraphBuilderCallback_Release(This: *mut IAMGraphBuilderCallback) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:96965ab8cf98
pub unsafe fn IAMGraphBuilderCallback_SelectedFilter(This: *mut IAMGraphBuilderCallback, pMon: *mut IMoniker) -> HRESULT { ((*(*This).lpVtbl).SelectedFilter.unwrap_unchecked())(This, pMon) } // widl C wrapper
#[inline] // gen:4fd176083aab
pub unsafe fn IBaseFilter_AddRef(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:58943aad6c87
pub unsafe fn IBaseFilter_EnumPins(This: *mut IBaseFilter, ppEnum: *mut *mut IEnumPins) -> HRESULT { ((*(*This).lpVtbl).EnumPins.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:be2871123a49
pub unsafe fn IBaseFilter_GetState(This: *mut IBaseFilter, dwMilliSecsTimeout: DWORD, State: *mut FILTER_STATE) -> HRESULT { ((*(*This).lpVtbl).GetState.unwrap_unchecked())(This, dwMilliSecsTimeout, State) } // widl C wrapper
#[inline] // gen:142f3d497cc2
pub unsafe fn IBaseFilter_JoinFilterGraph(This: *mut IBaseFilter, pGraph: *mut IFilterGraph, pName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).JoinFilterGraph.unwrap_unchecked())(This, pGraph, pName) } // widl C wrapper
#[inline] // gen:976f4d5f07b6
pub unsafe fn IBaseFilter_Pause(This: *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).Pause.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:41a0e95184d3
pub unsafe fn IBaseFilter_QueryInterface(This: *mut IBaseFilter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cf9c7cfd4955
pub unsafe fn IBaseFilter_Release(This: *mut IBaseFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:099135693937
pub unsafe fn IBaseFilter_Run(This: *mut IBaseFilter, tStart: REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).Run.unwrap_unchecked())(This, tStart) } // widl C wrapper
#[inline] // gen:2e0282f7a65f
pub unsafe fn IBaseFilter_SetSyncSource(This: *mut IBaseFilter, pClock: *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).SetSyncSource.unwrap_unchecked())(This, pClock) } // widl C wrapper
#[inline] // gen:820bb03838b5
pub unsafe fn IBaseFilter_Stop(This: *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d0009027d4ed
pub unsafe fn IBasicAudio_get_Balance(This: *mut IBasicAudio, plBalance: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Balance.unwrap_unchecked())(This, plBalance) } // widl C wrapper
#[inline] // gen:a2d1e85e272b
pub unsafe fn IBasicAudio_get_Volume(This: *mut IBasicAudio, plVolume: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Volume.unwrap_unchecked())(This, plVolume) } // widl C wrapper
#[inline] // gen:6f4b5dfddf57
pub unsafe fn IBasicAudio_put_Balance(This: *mut IBasicAudio, lBalance: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Balance.unwrap_unchecked())(This, lBalance) } // widl C wrapper
#[inline] // gen:eaef2794c7b7
pub unsafe fn IBasicAudio_put_Volume(This: *mut IBasicAudio, lVolume: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Volume.unwrap_unchecked())(This, lVolume) } // widl C wrapper
#[inline] // gen:67cbfcb84d92
pub unsafe fn IBasicVideo_GetCurrentImage(This: *mut IBasicVideo, pBufferSize: *mut LONG, pDIBImage: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetCurrentImage.unwrap_unchecked())(This, pBufferSize, pDIBImage) } // widl C wrapper
#[inline] // gen:7e2e731a5fb7
pub unsafe fn IBasicVideo_GetDestinationPosition(This: *mut IBasicVideo, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetDestinationPosition.unwrap_unchecked())(This, pLeft, pTop, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:abad6c7778dc
pub unsafe fn IBasicVideo_GetSourcePosition(This: *mut IBasicVideo, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetSourcePosition.unwrap_unchecked())(This, pLeft, pTop, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:b88f20bcba59
pub unsafe fn IBasicVideo_GetVideoPaletteEntries(This: *mut IBasicVideo, StartIndex: LONG, Entries: LONG, pRetrieved: *mut LONG, pPalette: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetVideoPaletteEntries.unwrap_unchecked())(This, StartIndex, Entries, pRetrieved, pPalette) } // widl C wrapper
#[inline] // gen:9fc60512f992
pub unsafe fn IBasicVideo_GetVideoSize(This: *mut IBasicVideo, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetVideoSize.unwrap_unchecked())(This, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:e024998432ef
pub unsafe fn IBasicVideo_IsUsingDefaultDestination(This: *mut IBasicVideo) -> HRESULT { ((*(*This).lpVtbl).IsUsingDefaultDestination.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:51cab3d43804
pub unsafe fn IBasicVideo_IsUsingDefaultSource(This: *mut IBasicVideo) -> HRESULT { ((*(*This).lpVtbl).IsUsingDefaultSource.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ec24249ee7d9
pub unsafe fn IBasicVideo_Release(This: *mut IBasicVideo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b5632e3fd751
pub unsafe fn IBasicVideo_SetDefaultDestinationPosition(This: *mut IBasicVideo) -> HRESULT { ((*(*This).lpVtbl).SetDefaultDestinationPosition.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4729f490af5e
pub unsafe fn IBasicVideo_SetDefaultSourcePosition(This: *mut IBasicVideo) -> HRESULT { ((*(*This).lpVtbl).SetDefaultSourcePosition.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e7d6673822c4
pub unsafe fn IBasicVideo_SetDestinationPosition(This: *mut IBasicVideo, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT { ((*(*This).lpVtbl).SetDestinationPosition.unwrap_unchecked())(This, Left, Top, Width, Height) } // widl C wrapper
#[inline] // gen:16ca54bafb54
pub unsafe fn IBasicVideo_SetSourcePosition(This: *mut IBasicVideo, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT { ((*(*This).lpVtbl).SetSourcePosition.unwrap_unchecked())(This, Left, Top, Width, Height) } // widl C wrapper
#[inline] // gen:25b3d9d369fd
pub unsafe fn IBasicVideo_get_AvgTimePerFrame(This: *mut IBasicVideo, pAvgTimePerFrame: *mut REFTIME) -> HRESULT { ((*(*This).lpVtbl).get_AvgTimePerFrame.unwrap_unchecked())(This, pAvgTimePerFrame) } // widl C wrapper
#[inline] // gen:6a6e9f08dfd9
pub unsafe fn IBasicVideo_get_BitErrorRate(This: *mut IBasicVideo, pBitErrorRate: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_BitErrorRate.unwrap_unchecked())(This, pBitErrorRate) } // widl C wrapper
#[inline] // gen:0a74d130ad92
pub unsafe fn IBasicVideo_get_BitRate(This: *mut IBasicVideo, pBitRate: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_BitRate.unwrap_unchecked())(This, pBitRate) } // widl C wrapper
#[inline] // gen:6499c3824eed
pub unsafe fn IBasicVideo_get_DestinationHeight(This: *mut IBasicVideo, pDestinationHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_DestinationHeight.unwrap_unchecked())(This, pDestinationHeight) } // widl C wrapper
#[inline] // gen:81431afcc0eb
pub unsafe fn IBasicVideo_get_DestinationLeft(This: *mut IBasicVideo, pDestinationLeft: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_DestinationLeft.unwrap_unchecked())(This, pDestinationLeft) } // widl C wrapper
#[inline] // gen:1b1bc7c02abe
pub unsafe fn IBasicVideo_get_DestinationTop(This: *mut IBasicVideo, pDestinationTop: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_DestinationTop.unwrap_unchecked())(This, pDestinationTop) } // widl C wrapper
#[inline] // gen:1a6084c1b4a8
pub unsafe fn IBasicVideo_get_DestinationWidth(This: *mut IBasicVideo, pDestinationWidth: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_DestinationWidth.unwrap_unchecked())(This, pDestinationWidth) } // widl C wrapper
#[inline] // gen:b3c7ddae81ab
pub unsafe fn IBasicVideo_get_SourceHeight(This: *mut IBasicVideo, pSourceHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_SourceHeight.unwrap_unchecked())(This, pSourceHeight) } // widl C wrapper
#[inline] // gen:c583995b8ecc
pub unsafe fn IBasicVideo_get_SourceLeft(This: *mut IBasicVideo, pSourceLeft: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_SourceLeft.unwrap_unchecked())(This, pSourceLeft) } // widl C wrapper
#[inline] // gen:6dbe6df663df
pub unsafe fn IBasicVideo_get_SourceTop(This: *mut IBasicVideo, pSourceTop: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_SourceTop.unwrap_unchecked())(This, pSourceTop) } // widl C wrapper
#[inline] // gen:0be4c8cf2775
pub unsafe fn IBasicVideo_get_SourceWidth(This: *mut IBasicVideo, pSourceWidth: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_SourceWidth.unwrap_unchecked())(This, pSourceWidth) } // widl C wrapper
#[inline] // gen:7ffc68aa3325
pub unsafe fn IBasicVideo_get_VideoHeight(This: *mut IBasicVideo, pVideoHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_VideoHeight.unwrap_unchecked())(This, pVideoHeight) } // widl C wrapper
#[inline] // gen:e49c851da7a3
pub unsafe fn IBasicVideo_get_VideoWidth(This: *mut IBasicVideo, pVideoWidth: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_VideoWidth.unwrap_unchecked())(This, pVideoWidth) } // widl C wrapper
#[inline] // gen:9c4d0e4ed134
pub unsafe fn IBasicVideo_put_DestinationHeight(This: *mut IBasicVideo, DestinationHeight: LONG) -> HRESULT { ((*(*This).lpVtbl).put_DestinationHeight.unwrap_unchecked())(This, DestinationHeight) } // widl C wrapper
#[inline] // gen:24d0940f84ae
pub unsafe fn IBasicVideo_put_DestinationLeft(This: *mut IBasicVideo, DestinationLeft: LONG) -> HRESULT { ((*(*This).lpVtbl).put_DestinationLeft.unwrap_unchecked())(This, DestinationLeft) } // widl C wrapper
#[inline] // gen:663d8e9ee5cf
pub unsafe fn IBasicVideo_put_DestinationTop(This: *mut IBasicVideo, DestinationTop: LONG) -> HRESULT { ((*(*This).lpVtbl).put_DestinationTop.unwrap_unchecked())(This, DestinationTop) } // widl C wrapper
#[inline] // gen:a5ba4cbb92d9
pub unsafe fn IBasicVideo_put_DestinationWidth(This: *mut IBasicVideo, DestinationWidth: LONG) -> HRESULT { ((*(*This).lpVtbl).put_DestinationWidth.unwrap_unchecked())(This, DestinationWidth) } // widl C wrapper
#[inline] // gen:e9aede340139
pub unsafe fn IBasicVideo_put_SourceHeight(This: *mut IBasicVideo, SourceHeight: LONG) -> HRESULT { ((*(*This).lpVtbl).put_SourceHeight.unwrap_unchecked())(This, SourceHeight) } // widl C wrapper
#[inline] // gen:655d5c9756ca
pub unsafe fn IBasicVideo_put_SourceLeft(This: *mut IBasicVideo, SourceLeft: LONG) -> HRESULT { ((*(*This).lpVtbl).put_SourceLeft.unwrap_unchecked())(This, SourceLeft) } // widl C wrapper
#[inline] // gen:b82c5a7629a2
pub unsafe fn IBasicVideo_put_SourceTop(This: *mut IBasicVideo, SourceTop: LONG) -> HRESULT { ((*(*This).lpVtbl).put_SourceTop.unwrap_unchecked())(This, SourceTop) } // widl C wrapper
#[inline] // gen:f62ed4fcbcdd
pub unsafe fn IBasicVideo_put_SourceWidth(This: *mut IBasicVideo, SourceWidth: LONG) -> HRESULT { ((*(*This).lpVtbl).put_SourceWidth.unwrap_unchecked())(This, SourceWidth) } // widl C wrapper
#[inline] // gen:b32af8cfd45a
pub unsafe fn ICaptureGraphBuilder2_FindInterface(This: *mut ICaptureGraphBuilder2, pCategory: *const GUID, pType: *const GUID, pf: *mut IBaseFilter, riid: *const IID, ppint: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).FindInterface.unwrap_unchecked())(This, pCategory, pType, pf, riid, ppint) } // widl C wrapper
#[inline] // gen:d07f1dab64a6
pub unsafe fn ICaptureGraphBuilder_FindInterface(This: *mut ICaptureGraphBuilder, pCategory: *const GUID, pf: *mut IBaseFilter, riid: *const IID, ppint: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).FindInterface.unwrap_unchecked())(This, pCategory, pf, riid, ppint) } // widl C wrapper
#[inline] // gen:dc9a16403a7a
pub unsafe fn IClassFactory_AddRef(This: *mut IClassFactory) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:555a8fb026b6
pub unsafe fn ICreateDevEnum_CreateClassEnumerator(This: *mut ICreateDevEnum, clsidDeviceClass: *const CLSID, ppEnumMoniker: *mut *mut IEnumMoniker, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).CreateClassEnumerator.unwrap_unchecked())(This, clsidDeviceClass, ppEnumMoniker, dwFlags) } // widl C wrapper
#[inline] // gen:74bf392dfe8f
pub unsafe fn ICreateDevEnum_Release(This: *mut ICreateDevEnum) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:50c59b1d8961
pub unsafe fn IDirect3D9_CreateDevice(This: *mut IDirect3D9, Adapter: UINT, DeviceType: D3DDEVTYPE, hFocusWindow: HWND, BehaviorFlags: DWORD, pPresentationParameters: *mut D3DPRESENT_PARAMETERS, ppReturnedDeviceInterface: *mut *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).CreateDevice.unwrap_unchecked())(This, Adapter, DeviceType, hFocusWindow, BehaviorFlags, pPresentationParameters, ppReturnedDeviceInterface) } // widl C wrapper
#[inline] // gen:714d3508d7b0
pub unsafe fn IDirect3D9_GetAdapterCount(This: *mut IDirect3D9) -> UINT { ((*(*This).lpVtbl).GetAdapterCount.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9f303a556ca3
pub unsafe fn IDirect3D9_GetAdapterMonitor(This: *mut IDirect3D9, Adapter: UINT) -> HMONITOR { ((*(*This).lpVtbl).GetAdapterMonitor.unwrap_unchecked())(This, Adapter) } // widl C wrapper
#[inline] // gen:5671c13d30f9
pub unsafe fn IDirect3D9_Release(This: *mut IDirect3D9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:75e23bb6e898
pub unsafe fn IDirect3DDevice9_AddRef(This: *mut IDirect3DDevice9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f63390536344
pub unsafe fn IDirect3DDevice9_BeginScene(This: *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).BeginScene.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c3eaa19ae5a0
pub unsafe fn IDirect3DDevice9_Clear(This: *mut IDirect3DDevice9, rect_count: DWORD, rects: *const D3DRECT, flags: DWORD, color: D3DCOLOR, z: f32, stencil: DWORD) -> HRESULT { ((*(*This).lpVtbl).Clear.unwrap_unchecked())(This, rect_count, rects, flags, color, z, stencil) } // widl C wrapper
#[inline] // gen:b2c5b47549a8
pub unsafe fn IDirect3DDevice9_CreateOffscreenPlainSurface(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Format: D3DFORMAT, Pool: D3DPOOL, ppSurface: *mut *mut IDirect3DSurface9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateOffscreenPlainSurface.unwrap_unchecked())(This, Width, Height, Format, Pool, ppSurface, pSharedHandle) } // widl C wrapper
#[inline] // gen:329be346fb22
pub unsafe fn IDirect3DDevice9_CreateRenderTarget(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Format: D3DFORMAT, MultiSample: D3DMULTISAMPLE_TYPE, MultisampleQuality: DWORD, Lockable: BOOL, ppSurface: *mut *mut IDirect3DSurface9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateRenderTarget.unwrap_unchecked())(This, Width, Height, Format, MultiSample, MultisampleQuality, Lockable, ppSurface, pSharedHandle) } // widl C wrapper
#[inline] // gen:00837b760373
pub unsafe fn IDirect3DDevice9_CreateTexture(This: *mut IDirect3DDevice9, Width: UINT, Height: UINT, Levels: UINT, Usage: DWORD, Format: D3DFORMAT, Pool: D3DPOOL, ppTexture: *mut *mut IDirect3DTexture9, pSharedHandle: *mut HANDLE) -> HRESULT { ((*(*This).lpVtbl).CreateTexture.unwrap_unchecked())(This, Width, Height, Levels, Usage, Format, Pool, ppTexture, pSharedHandle) } // widl C wrapper
#[inline] // gen:6d5510afd49d
pub unsafe fn IDirect3DDevice9_EndScene(This: *mut IDirect3DDevice9) -> HRESULT { ((*(*This).lpVtbl).EndScene.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a443203061fe
pub unsafe fn IDirect3DDevice9_GetBackBuffer(This: *mut IDirect3DDevice9, iSwapChain: UINT, iBackBuffer: UINT, Type: D3DBACKBUFFER_TYPE, ppBackBuffer: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetBackBuffer.unwrap_unchecked())(This, iSwapChain, iBackBuffer, Type, ppBackBuffer) } // widl C wrapper
#[inline] // gen:3794983a8839
pub unsafe fn IDirect3DDevice9_GetDeviceCaps(This: *mut IDirect3DDevice9, pCaps: *mut D3DCAPS9) -> HRESULT { ((*(*This).lpVtbl).GetDeviceCaps.unwrap_unchecked())(This, pCaps) } // widl C wrapper
#[inline] // gen:51e359522e84
pub unsafe fn IDirect3DDevice9_GetRenderTarget(This: *mut IDirect3DDevice9, RenderTargetIndex: DWORD, ppRenderTarget: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetRenderTarget.unwrap_unchecked())(This, RenderTargetIndex, ppRenderTarget) } // widl C wrapper
#[inline] // gen:96f9ea244a27
pub unsafe fn IDirect3DDevice9_GetRenderTargetData(This: *mut IDirect3DDevice9, pRenderTarget: *mut IDirect3DSurface9, pDestSurface: *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetRenderTargetData.unwrap_unchecked())(This, pRenderTarget, pDestSurface) } // widl C wrapper
#[inline] // gen:8a2c6ac81464
pub unsafe fn IDirect3DDevice9_Present(This: *mut IDirect3DDevice9, src_rect: *const RECT, dst_rect: *const RECT, dst_window_override: HWND, dirty_region: *const RGNDATA) -> HRESULT { ((*(*This).lpVtbl).Present.unwrap_unchecked())(This, src_rect, dst_rect, dst_window_override, dirty_region) } // widl C wrapper
#[inline] // gen:ef2c9647d1e0
pub unsafe fn IDirect3DDevice9_Release(This: *mut IDirect3DDevice9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e430e505b5ae
pub unsafe fn IDirect3DDevice9_StretchRect(This: *mut IDirect3DDevice9, src_surface: *mut IDirect3DSurface9, src_rect: *const RECT, dst_surface: *mut IDirect3DSurface9, dst_rect: *const RECT, filter: D3DTEXTUREFILTERTYPE) -> HRESULT { ((*(*This).lpVtbl).StretchRect.unwrap_unchecked())(This, src_surface, src_rect, dst_surface, dst_rect, filter) } // widl C wrapper
#[inline] // gen:93de82911b02
pub unsafe fn IDirect3DSurface9_AddRef(This: *mut IDirect3DSurface9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f3a016d815f5
pub unsafe fn IDirect3DSurface9_GetDesc(This: *mut IDirect3DSurface9, pDesc: *mut D3DSURFACE_DESC) -> HRESULT { ((*(*This).lpVtbl).GetDesc.unwrap_unchecked())(This, pDesc) } // widl C wrapper
#[inline] // gen:dd4c7bb38dcb
pub unsafe fn IDirect3DSurface9_LockRect(This: *mut IDirect3DSurface9, locked_rect: *mut D3DLOCKED_RECT, rect: *const RECT, flags: DWORD) -> HRESULT { ((*(*This).lpVtbl).LockRect.unwrap_unchecked())(This, locked_rect, rect, flags) } // widl C wrapper
#[inline] // gen:2e10b40e1110
pub unsafe fn IDirect3DSurface9_Release(This: *mut IDirect3DSurface9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ad7a8dbaebcc
pub unsafe fn IDirect3DSurface9_UnlockRect(This: *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).UnlockRect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:103ffd850181
pub unsafe fn IDirect3DTexture9_GetSurfaceLevel(This: *mut IDirect3DTexture9, Level: UINT, ppSurfaceLevel: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceLevel.unwrap_unchecked())(This, Level, ppSurfaceLevel) } // widl C wrapper
#[inline] // gen:824867331161
pub unsafe fn IDirect3DTexture9_Release(This: *mut IDirect3DTexture9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:318391f93bf9
pub unsafe fn IDirectDraw7_CreateClipper(This: *mut IDirectDraw7, arg1: DWORD, arg2: *mut LPDIRECTDRAWCLIPPER, arg3: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateClipper.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:6f6bf231e259
pub unsafe fn IDirectDraw7_CreateSurface(This: *mut IDirectDraw7, arg1: LPDDSURFACEDESC2, arg2: *mut LPDIRECTDRAWSURFACE7, arg3: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSurface.unwrap_unchecked())(This, arg1, arg2, arg3) } // widl C wrapper
#[inline] // gen:d0ae8ddced79
pub unsafe fn IDirectDraw7_GetFourCCCodes(This: *mut IDirectDraw7, arg1: LPDWORD, arg2: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetFourCCCodes.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:1b8e6bd03da4
pub unsafe fn IDirectDraw7_Release(This: *mut IDirectDraw7) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7939958aa0d8
pub unsafe fn IDirectDraw7_SetCooperativeLevel(This: *mut IDirectDraw7, arg1: HWND, arg2: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:964652e7259b
pub unsafe fn IDirectDrawClipper_Release(This: *mut IDirectDrawClipper) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9aad358fd0bb
pub unsafe fn IDirectDrawClipper_SetHWnd(This: *mut IDirectDrawClipper, arg1: DWORD, arg2: HWND) -> HRESULT { ((*(*This).lpVtbl).SetHWnd.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:7de620943250
pub unsafe fn IDirectDrawSurface7_Blt(This: *mut IDirectDrawSurface7, arg1: LPRECT, arg2: LPDIRECTDRAWSURFACE7, arg3: LPRECT, arg4: DWORD, arg5: LPDDBLTFX) -> HRESULT { ((*(*This).lpVtbl).Blt.unwrap_unchecked())(This, arg1, arg2, arg3, arg4, arg5) } // widl C wrapper
#[inline] // gen:02ad0e42362d
pub unsafe fn IDirectDrawSurface7_GetAttachedSurface(This: *mut IDirectDrawSurface7, arg1: LPDDSCAPS2, arg2: *mut LPDIRECTDRAWSURFACE7) -> HRESULT { ((*(*This).lpVtbl).GetAttachedSurface.unwrap_unchecked())(This, arg1, arg2) } // widl C wrapper
#[inline] // gen:eed3ce34a42d
pub unsafe fn IDirectDrawSurface7_GetSurfaceDesc(This: *mut IDirectDrawSurface7, arg1: LPDDSURFACEDESC2) -> HRESULT { ((*(*This).lpVtbl).GetSurfaceDesc.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:d6bc31ae7dba
pub unsafe fn IDirectDrawSurface7_Lock(This: *mut IDirectDrawSurface7, arg1: LPRECT, arg2: LPDDSURFACEDESC2, arg3: DWORD, arg4: HANDLE) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, arg1, arg2, arg3, arg4) } // widl C wrapper
#[inline] // gen:79c9ca43e46e
pub unsafe fn IDirectDrawSurface7_Release(This: *mut IDirectDrawSurface7) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3ef4c39df695
pub unsafe fn IDirectDrawSurface7_SetClipper(This: *mut IDirectDrawSurface7, arg1: LPDIRECTDRAWCLIPPER) -> HRESULT { ((*(*This).lpVtbl).SetClipper.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:e601f2bb6a3e
pub unsafe fn IDirectDrawSurface7_Unlock(This: *mut IDirectDrawSurface7, arg1: LPRECT) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This, arg1) } // widl C wrapper
#[inline] // gen:2b11d1e55487
pub unsafe fn IDirectSound8_CreateSoundBuffer(This: *mut IDirectSound8, lpcDSBufferDesc: LPCDSBUFFERDESC, lplpDirectSoundBuffer: LPLPDIRECTSOUNDBUFFER, pUnkOuter: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).CreateSoundBuffer.unwrap_unchecked())(This, lpcDSBufferDesc, lplpDirectSoundBuffer, pUnkOuter) } // widl C wrapper
#[inline] // gen:8ce0f56c31e8
pub unsafe fn IDirectSound8_Release(This: *mut IDirectSound8) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9eccaa65a03f
pub unsafe fn IDirectSound8_SetCooperativeLevel(This: *mut IDirectSound8, hwnd: HWND, dwLevel: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetCooperativeLevel.unwrap_unchecked())(This, hwnd, dwLevel) } // widl C wrapper
#[inline] // gen:c666a9aa90cd
pub unsafe fn IDirectSoundBuffer_GetCurrentPosition(This: *mut IDirectSoundBuffer, lpdwCurrentPlayCursor: LPDWORD, lpdwCurrentWriteCursor: LPDWORD) -> HRESULT { ((*(*This).lpVtbl).GetCurrentPosition.unwrap_unchecked())(This, lpdwCurrentPlayCursor, lpdwCurrentWriteCursor) } // widl C wrapper
#[inline] // gen:d492103fccac
pub unsafe fn IDirectSoundBuffer_Lock(This: *mut IDirectSoundBuffer, dwOffset: DWORD, dwBytes: DWORD, ppvAudioPtr1: *mut LPVOID, pdwAudioBytes1: LPDWORD, ppvAudioPtr2: *mut LPVOID, pdwAudioBytes2: LPDWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Lock.unwrap_unchecked())(This, dwOffset, dwBytes, ppvAudioPtr1, pdwAudioBytes1, ppvAudioPtr2, pdwAudioBytes2, dwFlags) } // widl C wrapper
#[inline] // gen:3382662c652e
pub unsafe fn IDirectSoundBuffer_Play(This: *mut IDirectSoundBuffer, dwReserved1: DWORD, dwReserved2: DWORD, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Play.unwrap_unchecked())(This, dwReserved1, dwReserved2, dwFlags) } // widl C wrapper
#[inline] // gen:4ad4ac66aa8a
pub unsafe fn IDirectSoundBuffer_Release(This: *mut IDirectSoundBuffer) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1438c8ed14a2
pub unsafe fn IDirectSoundBuffer_SetFrequency(This: *mut IDirectSoundBuffer, dwFrequency: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetFrequency.unwrap_unchecked())(This, dwFrequency) } // widl C wrapper
#[inline] // gen:037b45583715
pub unsafe fn IDirectSoundBuffer_SetPan(This: *mut IDirectSoundBuffer, lPan: LONG) -> HRESULT { ((*(*This).lpVtbl).SetPan.unwrap_unchecked())(This, lPan) } // widl C wrapper
#[inline] // gen:c277fd331825
pub unsafe fn IDirectSoundBuffer_SetVolume(This: *mut IDirectSoundBuffer, lVolume: LONG) -> HRESULT { ((*(*This).lpVtbl).SetVolume.unwrap_unchecked())(This, lVolume) } // widl C wrapper
#[inline] // gen:65fc5fd17146
pub unsafe fn IDirectSoundBuffer_Stop(This: *mut IDirectSoundBuffer) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:90573472ab44
pub unsafe fn IDirectSoundBuffer_Unlock(This: *mut IDirectSoundBuffer, pvAudioPtr1: LPVOID, dwAudioBytes1: DWORD, pvAudioPtr2: LPVOID, dwAudioPtr2: DWORD) -> HRESULT { ((*(*This).lpVtbl).Unlock.unwrap_unchecked())(This, pvAudioPtr1, dwAudioBytes1, pvAudioPtr2, dwAudioPtr2) } // widl C wrapper
#[inline] // gen:971e5f6af524
pub unsafe fn IEnumFilters_AddRef(This: *mut IEnumFilters) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e1d275be3439
pub unsafe fn IEnumMediaTypes_Next(This: *mut IEnumMediaTypes, cMediaTypes: ULONG, ppMediaTypes: *mut *mut AM_MEDIA_TYPE, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cMediaTypes, ppMediaTypes, pcFetched) } // widl C wrapper
#[inline] // gen:c7c483144e7f
pub unsafe fn IEnumMediaTypes_Release(This: *mut IEnumMediaTypes) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1b9cab79ed9e
pub unsafe fn IEnumMoniker_AddRef(This: *mut IEnumMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d698f3022267
pub unsafe fn IEnumMoniker_Next(This: *mut IEnumMoniker, celt: ULONG, rgelt: *mut *mut IMoniker, pceltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgelt, pceltFetched) } // widl C wrapper
#[inline] // gen:a81ab1aa6edb
pub unsafe fn IEnumMoniker_Release(This: *mut IEnumMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:53ca78f630a5
pub unsafe fn IEnumMoniker_Reset(This: *mut IEnumMoniker) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a1f1f5561228
pub unsafe fn IEnumPins_Next(This: *mut IEnumPins, cPins: ULONG, ppPins: *mut *mut IPin, pcFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, cPins, ppPins, pcFetched) } // widl C wrapper
#[inline] // gen:7778fa45b19f
pub unsafe fn IEnumPins_Release(This: *mut IEnumPins) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7f2dbb68a86d
pub unsafe fn IEnumRegFilters_AddRef(This: *mut IEnumRegFilters) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fa1b78f47f32
pub unsafe fn IFileSourceFilter_Load(This: *mut IFileSourceFilter, pszFileName: LPCOLESTR, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).Load.unwrap_unchecked())(This, pszFileName, pmt) } // widl C wrapper
#[inline] // gen:efd2af78c322
pub unsafe fn IFileSourceFilter_Release(This: *mut IFileSourceFilter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e0817894c8c3
pub unsafe fn IFilterGraph2_AddFilter(This: *mut IFilterGraph2, pFilter: *mut IBaseFilter, pName: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).AddFilter.unwrap_unchecked())(This, pFilter, pName) } // widl C wrapper
#[inline] // gen:68f37bceec57
pub unsafe fn IFilterGraph2_AddSourceFilter(This: *mut IFilterGraph2, lpcwstrFileName: LPCWSTR, lpcwstrFilterName: LPCWSTR, ppFilter: *mut *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).AddSourceFilter.unwrap_unchecked())(This, lpcwstrFileName, lpcwstrFilterName, ppFilter) } // widl C wrapper
#[inline] // gen:e1fe09ad4517
pub unsafe fn IFilterGraph2_ConnectDirect(This: *mut IFilterGraph2, ppinOut: *mut IPin, ppinIn: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ConnectDirect.unwrap_unchecked())(This, ppinOut, ppinIn, pmt) } // widl C wrapper
#[inline] // gen:62a7d26015b9
pub unsafe fn IFilterGraph2_Disconnect(This: *mut IFilterGraph2, ppin: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This, ppin) } // widl C wrapper
#[inline] // gen:b9a40a42bb29
pub unsafe fn IFilterGraph2_ReconnectEx(This: *mut IFilterGraph2, ppin: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ReconnectEx.unwrap_unchecked())(This, ppin, pmt) } // widl C wrapper
#[inline] // gen:9c5db1dad5c7
pub unsafe fn IFilterGraph2_RemoveFilter(This: *mut IFilterGraph2, pFilter: *mut IBaseFilter) -> HRESULT { ((*(*This).lpVtbl).RemoveFilter.unwrap_unchecked())(This, pFilter) } // widl C wrapper
#[inline] // gen:07ed4aeb3646
pub unsafe fn IFilterGraph2_Render(This: *mut IFilterGraph2, ppinOut: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Render.unwrap_unchecked())(This, ppinOut) } // widl C wrapper
#[inline] // gen:d0f6f1554181
pub unsafe fn IFilterGraph2_RenderFile(This: *mut IFilterGraph2, lpcwstrFile: LPCWSTR, lpcwstrPlayList: LPCWSTR) -> HRESULT { ((*(*This).lpVtbl).RenderFile.unwrap_unchecked())(This, lpcwstrFile, lpcwstrPlayList) } // widl C wrapper
#[inline] // gen:a5ceb4582260
pub unsafe fn IFilterGraph2_SetDefaultSyncSource(This: *mut IFilterGraph2) -> HRESULT { ((*(*This).lpVtbl).SetDefaultSyncSource.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:761d063f076e
pub unsafe fn IFilterGraph_QueryInterface(This: *mut IFilterGraph, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:b10f879c5f80
pub unsafe fn IFilterMapper2_EnumMatchingFilters(This: *mut IFilterMapper2, ppEnum: *mut *mut IEnumMoniker, dwFlags: DWORD, bExactMatch: BOOL, dwMerit: DWORD, bInputNeeded: BOOL, cInputTypes: DWORD, pInputTypes: *const GUID, pMedIn: *const REGPINMEDIUM, pPinCategoryIn: *const CLSID, bRender: BOOL, bOutputNeeded: BOOL, cOutputTypes: DWORD, pOutputTypes: *const GUID, pMedOut: *const REGPINMEDIUM, pPinCategoryOut: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).EnumMatchingFilters.unwrap_unchecked())(This, ppEnum, dwFlags, bExactMatch, dwMerit, bInputNeeded, cInputTypes, pInputTypes, pMedIn, pPinCategoryIn, bRender, bOutputNeeded, cOutputTypes, pOutputTypes, pMedOut, pPinCategoryOut) } // widl C wrapper
#[inline] // gen:3edf64f19bd7
pub unsafe fn IFilterMapper2_RegisterFilter(This: *mut IFilterMapper2, clsidFilter: *const CLSID, Name: LPCWSTR, ppMoniker: *mut *mut IMoniker, pclsidCategory: *const CLSID, szInstance: LPCOLESTR, prf2: *const REGFILTER2) -> HRESULT { ((*(*This).lpVtbl).RegisterFilter.unwrap_unchecked())(This, clsidFilter, Name, ppMoniker, pclsidCategory, szInstance, prf2) } // widl C wrapper
#[inline] // gen:24265bd162a3
pub unsafe fn IFilterMapper2_Release(This: *mut IFilterMapper2) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:d1a7ecd92b0d
pub unsafe fn IFilterMapper2_UnregisterFilter(This: *mut IFilterMapper2, pclsidCategory: *const CLSID, szInstance: LPCOLESTR, Filter: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).UnregisterFilter.unwrap_unchecked())(This, pclsidCategory, szInstance, Filter) } // widl C wrapper
#[inline] // gen:ce015d281005
pub unsafe fn IFilterMapper3_EnumMatchingFilters(This: *mut IFilterMapper3, ppEnum: *mut *mut IEnumMoniker, dwFlags: DWORD, bExactMatch: BOOL, dwMerit: DWORD, bInputNeeded: BOOL, cInputTypes: DWORD, pInputTypes: *const GUID, pMedIn: *const REGPINMEDIUM, pPinCategoryIn: *const CLSID, bRender: BOOL, bOutputNeeded: BOOL, cOutputTypes: DWORD, pOutputTypes: *const GUID, pMedOut: *const REGPINMEDIUM, pPinCategoryOut: *const CLSID) -> HRESULT { ((*(*This).lpVtbl).EnumMatchingFilters.unwrap_unchecked())(This, ppEnum, dwFlags, bExactMatch, dwMerit, bInputNeeded, cInputTypes, pInputTypes, pMedIn, pPinCategoryIn, bRender, bOutputNeeded, cOutputTypes, pOutputTypes, pMedOut, pPinCategoryOut) } // widl C wrapper
#[inline] // gen:1e43a5804c8c
pub unsafe fn IGraphConfigCallback_Reconfigure(This: *mut IGraphConfigCallback, pvContext: PVOID, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).Reconfigure.unwrap_unchecked())(This, pvContext, dwFlags) } // widl C wrapper
#[inline] // gen:3751d90fd77c
pub unsafe fn IMediaControl_AddRef(This: *mut IMediaControl) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:000d6ff7bfe2
pub unsafe fn IMediaControl_GetState(This: *mut IMediaControl, msTimeout: LONG, pfs: *mut OAFilterState) -> HRESULT { ((*(*This).lpVtbl).GetState.unwrap_unchecked())(This, msTimeout, pfs) } // widl C wrapper
#[inline] // gen:af3b78df3037
pub unsafe fn IMediaControl_Pause(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Pause.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:052845765645
pub unsafe fn IMediaControl_Release(This: *mut IMediaControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:168d10313c70
pub unsafe fn IMediaControl_Run(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Run.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:51930ff33468
pub unsafe fn IMediaControl_Stop(This: *mut IMediaControl) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e7f5d49ad562
pub unsafe fn IMediaEventSink_Notify(This: *mut IMediaEventSink, EventCode: LONG, EventParam1: LONG_PTR, EventParam2: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, EventCode, EventParam1, EventParam2) } // widl C wrapper
#[inline] // gen:294f12e8e0ee
pub unsafe fn IMediaEventSink_Release(This: *mut IMediaEventSink) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:06e7d62df249
pub unsafe fn IMediaFilter_GetState(This: *mut IMediaFilter, dwMilliSecsTimeout: DWORD, State: *mut FILTER_STATE) -> HRESULT { ((*(*This).lpVtbl).GetState.unwrap_unchecked())(This, dwMilliSecsTimeout, State) } // widl C wrapper
#[inline] // gen:66ca676ee77f
pub unsafe fn IMediaFilter_Pause(This: *mut IMediaFilter) -> HRESULT { ((*(*This).lpVtbl).Pause.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:928b907e8031
pub unsafe fn IMediaFilter_QueryInterface(This: *mut IMediaFilter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:406a336c41c6
pub unsafe fn IMediaFilter_SetSyncSource(This: *mut IMediaFilter, pClock: *mut IReferenceClock) -> HRESULT { ((*(*This).lpVtbl).SetSyncSource.unwrap_unchecked())(This, pClock) } // widl C wrapper
#[inline] // gen:4c01fe2f0f78
pub unsafe fn IMediaFilter_Stop(This: *mut IMediaFilter) -> HRESULT { ((*(*This).lpVtbl).Stop.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e210c489121d
pub unsafe fn IMediaPosition_Release(This: *mut IMediaPosition) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7e64d9c0bf4d
pub unsafe fn IMediaSample2_AddRef(This: *mut IMediaSample2) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e9ce682e5d25
pub unsafe fn IMediaSample_AddRef(This: *mut IMediaSample) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9e11368b184f
pub unsafe fn IMediaSample_GetActualDataLength(This: *mut IMediaSample) -> LONG { ((*(*This).lpVtbl).GetActualDataLength.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:cb69826db3a8
pub unsafe fn IMediaSample_GetMediaTime(This: *mut IMediaSample, pTimeStart: *mut LONGLONG, pTimeEnd: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetMediaTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:13df63af0bd8
pub unsafe fn IMediaSample_GetMediaType(This: *mut IMediaSample, ppMediaType: *mut *mut AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).GetMediaType.unwrap_unchecked())(This, ppMediaType) } // widl C wrapper
#[inline] // gen:3ada4286f22b
pub unsafe fn IMediaSample_GetPointer(This: *mut IMediaSample, ppBuffer: *mut *mut BYTE) -> HRESULT { ((*(*This).lpVtbl).GetPointer.unwrap_unchecked())(This, ppBuffer) } // widl C wrapper
#[inline] // gen:e3b6f408965a
pub unsafe fn IMediaSample_GetSize(This: *mut IMediaSample) -> LONG { ((*(*This).lpVtbl).GetSize.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3951092866d0
pub unsafe fn IMediaSample_GetTime(This: *mut IMediaSample, pTimeStart: *mut REFERENCE_TIME, pTimeEnd: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:c296480d9e28
pub unsafe fn IMediaSample_IsDiscontinuity(This: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).IsDiscontinuity.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7897ec45148e
pub unsafe fn IMediaSample_IsPreroll(This: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).IsPreroll.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:77587939228c
pub unsafe fn IMediaSample_IsSyncPoint(This: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).IsSyncPoint.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:da2b06d851cc
pub unsafe fn IMediaSample_Release(This: *mut IMediaSample) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:9fbbf1156ddd
pub unsafe fn IMediaSample_SetActualDataLength(This: *mut IMediaSample, length: LONG) -> HRESULT { ((*(*This).lpVtbl).SetActualDataLength.unwrap_unchecked())(This, length) } // widl C wrapper
#[inline] // gen:78af711fd8ee
pub unsafe fn IMediaSample_SetDiscontinuity(This: *mut IMediaSample, bDiscontinuity: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetDiscontinuity.unwrap_unchecked())(This, bDiscontinuity) } // widl C wrapper
#[inline] // gen:028e6bfcd306
pub unsafe fn IMediaSample_SetMediaTime(This: *mut IMediaSample, pTimeStart: *mut LONGLONG, pTimeEnd: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).SetMediaTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:2c2b4ac6c858
pub unsafe fn IMediaSample_SetMediaType(This: *mut IMediaSample, pMediaType: *mut AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).SetMediaType.unwrap_unchecked())(This, pMediaType) } // widl C wrapper
#[inline] // gen:a8d91763b7a4
pub unsafe fn IMediaSample_SetPreroll(This: *mut IMediaSample, bIsPreroll: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetPreroll.unwrap_unchecked())(This, bIsPreroll) } // widl C wrapper
#[inline] // gen:db52903a103c
pub unsafe fn IMediaSample_SetSyncPoint(This: *mut IMediaSample, bIsSyncPoint: BOOL) -> HRESULT { ((*(*This).lpVtbl).SetSyncPoint.unwrap_unchecked())(This, bIsSyncPoint) } // widl C wrapper
#[inline] // gen:7dba6e8bce28
pub unsafe fn IMediaSample_SetTime(This: *mut IMediaSample, pTimeStart: *mut REFERENCE_TIME, pTimeEnd: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).SetTime.unwrap_unchecked())(This, pTimeStart, pTimeEnd) } // widl C wrapper
#[inline] // gen:5c282f9d86ae
pub unsafe fn IMediaSeeking_GetCapabilities(This: *mut IMediaSeeking, pCapabilities: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).GetCapabilities.unwrap_unchecked())(This, pCapabilities) } // widl C wrapper
#[inline] // gen:acea297e6ecf
pub unsafe fn IMediaSeeking_GetCurrentPosition(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetCurrentPosition.unwrap_unchecked())(This, pCurrent) } // widl C wrapper
#[inline] // gen:31079dbbd068
pub unsafe fn IMediaSeeking_GetDuration(This: *mut IMediaSeeking, pDuration: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetDuration.unwrap_unchecked())(This, pDuration) } // widl C wrapper
#[inline] // gen:0d128a995306
pub unsafe fn IMediaSeeking_GetRate(This: *mut IMediaSeeking, pdRate: *mut f64) -> HRESULT { ((*(*This).lpVtbl).GetRate.unwrap_unchecked())(This, pdRate) } // widl C wrapper
#[inline] // gen:bbb75a59a859
pub unsafe fn IMediaSeeking_GetStopPosition(This: *mut IMediaSeeking, pStop: *mut LONGLONG) -> HRESULT { ((*(*This).lpVtbl).GetStopPosition.unwrap_unchecked())(This, pStop) } // widl C wrapper
#[inline] // gen:4640a5e50c05
pub unsafe fn IMediaSeeking_IsFormatSupported(This: *mut IMediaSeeking, pFormat: *const GUID) -> HRESULT { ((*(*This).lpVtbl).IsFormatSupported.unwrap_unchecked())(This, pFormat) } // widl C wrapper
#[inline] // gen:a1cd0419d8b3
pub unsafe fn IMediaSeeking_Release(This: *mut IMediaSeeking) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:5ff5130e7291
pub unsafe fn IMediaSeeking_SetPositions(This: *mut IMediaSeeking, pCurrent: *mut LONGLONG, dwCurrentFlags: DWORD, pStop: *mut LONGLONG, dwStopFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetPositions.unwrap_unchecked())(This, pCurrent, dwCurrentFlags, pStop, dwStopFlags) } // widl C wrapper
#[inline] // gen:278f85016538
pub unsafe fn IMediaSeeking_SetRate(This: *mut IMediaSeeking, dRate: f64) -> HRESULT { ((*(*This).lpVtbl).SetRate.unwrap_unchecked())(This, dRate) } // widl C wrapper
#[inline] // gen:c7d906687c86
pub unsafe fn IMemAllocator_AddRef(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a5f51854f7ed
pub unsafe fn IMemAllocator_Commit(This: *mut IMemAllocator) -> HRESULT { ((*(*This).lpVtbl).Commit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:dd9f5116eac4
pub unsafe fn IMemAllocator_Decommit(This: *mut IMemAllocator) -> HRESULT { ((*(*This).lpVtbl).Decommit.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:eeb5b25ce49c
pub unsafe fn IMemAllocator_GetBuffer(This: *mut IMemAllocator, ppBuffer: *mut *mut IMediaSample, pStartTime: *mut REFERENCE_TIME, pEndTime: *mut REFERENCE_TIME, dwFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).GetBuffer.unwrap_unchecked())(This, ppBuffer, pStartTime, pEndTime, dwFlags) } // widl C wrapper
#[inline] // gen:7211da6f6c74
pub unsafe fn IMemAllocator_Release(This: *mut IMemAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1ee08f2e3eb5
pub unsafe fn IMemAllocator_ReleaseBuffer(This: *mut IMemAllocator, pBuffer: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).ReleaseBuffer.unwrap_unchecked())(This, pBuffer) } // widl C wrapper
#[inline] // gen:9623b46766ca
pub unsafe fn IMemAllocator_SetProperties(This: *mut IMemAllocator, pRequest: *mut ALLOCATOR_PROPERTIES, pActual: *mut ALLOCATOR_PROPERTIES) -> HRESULT { ((*(*This).lpVtbl).SetProperties.unwrap_unchecked())(This, pRequest, pActual) } // widl C wrapper
#[inline] // gen:c4371a4b6fdb
pub unsafe fn IMemInputPin_Receive(This: *mut IMemInputPin, pSample: *mut IMediaSample) -> HRESULT { ((*(*This).lpVtbl).Receive.unwrap_unchecked())(This, pSample) } // widl C wrapper
#[inline] // gen:da886eba39c7
pub unsafe fn IMoniker_AddRef(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e4dd8fbc1708
pub unsafe fn IMoniker_BindToObject(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riidResult: *const IID, ppvResult: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToObject.unwrap_unchecked())(This, pbc, pmkToLeft, riidResult, ppvResult) } // widl C wrapper
#[inline] // gen:7a3284198eb0
pub unsafe fn IMoniker_BindToStorage(This: *mut IMoniker, pbc: *mut IBindCtx, pmkToLeft: *mut IMoniker, riid: *const IID, ppvObj: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).BindToStorage.unwrap_unchecked())(This, pbc, pmkToLeft, riid, ppvObj) } // widl C wrapper
#[inline] // gen:614795dfe34f
pub unsafe fn IMoniker_Release(This: *mut IMoniker) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a96f8802a5b8
pub unsafe fn IOverlay_GetWindowHandle(This: *mut IOverlay, pHwnd: *mut HWND) -> HRESULT { ((*(*This).lpVtbl).GetWindowHandle.unwrap_unchecked())(This, pHwnd) } // widl C wrapper
#[inline] // gen:fb34596a6141
pub unsafe fn IOverlay_Release(This: *mut IOverlay) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2d2a8f29212a
pub unsafe fn IParseDisplayName_ParseDisplayName(This: *mut IParseDisplayName, pbc: *mut IBindCtx, pszDisplayName: LPOLESTR, pchEaten: *mut ULONG, ppmkOut: *mut *mut IMoniker) -> HRESULT { ((*(*This).lpVtbl).ParseDisplayName.unwrap_unchecked())(This, pbc, pszDisplayName, pchEaten, ppmkOut) } // widl C wrapper
#[inline] // gen:68e5ba5444e3
pub unsafe fn IParseDisplayName_Release(This: *mut IParseDisplayName) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:c21039cb289d
pub unsafe fn IPin_AddRef(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4986722facd4
pub unsafe fn IPin_Connect(This: *mut IPin, pReceivePin: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).Connect.unwrap_unchecked())(This, pReceivePin, pmt) } // widl C wrapper
#[inline] // gen:edb8751cdd1a
pub unsafe fn IPin_ConnectedTo(This: *mut IPin, pPin: *mut *mut IPin) -> HRESULT { ((*(*This).lpVtbl).ConnectedTo.unwrap_unchecked())(This, pPin) } // widl C wrapper
#[inline] // gen:49dcc41ddabc
pub unsafe fn IPin_Disconnect(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Disconnect.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:85b57be86d8d
pub unsafe fn IPin_EndFlush(This: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).EndFlush.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2f234ece8668
pub unsafe fn IPin_EnumMediaTypes(This: *mut IPin, ppEnum: *mut *mut IEnumMediaTypes) -> HRESULT { ((*(*This).lpVtbl).EnumMediaTypes.unwrap_unchecked())(This, ppEnum) } // widl C wrapper
#[inline] // gen:2040501a8c37
pub unsafe fn IPin_QueryDirection(This: *mut IPin, pPinDir: *mut PIN_DIRECTION) -> HRESULT { ((*(*This).lpVtbl).QueryDirection.unwrap_unchecked())(This, pPinDir) } // widl C wrapper
#[inline] // gen:9c1e5b15e80e
pub unsafe fn IPin_QueryInterface(This: *mut IPin, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:21922c930d52
pub unsafe fn IPin_QueryPinInfo(This: *mut IPin, pInfo: *mut PIN_INFO) -> HRESULT { ((*(*This).lpVtbl).QueryPinInfo.unwrap_unchecked())(This, pInfo) } // widl C wrapper
#[inline] // gen:a965aa104bff
pub unsafe fn IPin_ReceiveConnection(This: *mut IPin, pConnector: *mut IPin, pmt: *const AM_MEDIA_TYPE) -> HRESULT { ((*(*This).lpVtbl).ReceiveConnection.unwrap_unchecked())(This, pConnector, pmt) } // widl C wrapper
#[inline] // gen:dbbb41c5d551
pub unsafe fn IPin_Release(This: *mut IPin) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4fc8c1efeb41
pub unsafe fn IPropertyBag_Read(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT, pErrorLog: *mut IErrorLog) -> HRESULT { ((*(*This).lpVtbl).Read.unwrap_unchecked())(This, pszPropName, pVar, pErrorLog) } // widl C wrapper
#[inline] // gen:649f7e739631
pub unsafe fn IPropertyBag_Release(This: *mut IPropertyBag) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:b69c86059611
pub unsafe fn IPropertyBag_Write(This: *mut IPropertyBag, pszPropName: LPCOLESTR, pVar: *mut VARIANT) -> HRESULT { ((*(*This).lpVtbl).Write.unwrap_unchecked())(This, pszPropName, pVar) } // widl C wrapper
#[inline] // gen:bf92d30dd1d1
pub unsafe fn IQualityControl_Notify(This: *mut IQualityControl, pSelf: *mut IBaseFilter, q: Quality) -> HRESULT { ((*(*This).lpVtbl).Notify.unwrap_unchecked())(This, pSelf, q) } // widl C wrapper
#[inline] // gen:c2fe7e05d81f
pub unsafe fn IQualityControl_Release(This: *mut IQualityControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:73d8cdb9c42d
pub unsafe fn IReferenceClock_AddRef(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1137c42638f3
pub unsafe fn IReferenceClock_GetTime(This: *mut IReferenceClock, pTime: *mut REFERENCE_TIME) -> HRESULT { ((*(*This).lpVtbl).GetTime.unwrap_unchecked())(This, pTime) } // widl C wrapper
#[inline] // gen:10d7957abd0b
pub unsafe fn IReferenceClock_Release(This: *mut IReferenceClock) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:81bca1b2b876
pub unsafe fn ISeekingPassThru_Init(This: *mut ISeekingPassThru, bSupportRendering: BOOL, pPin: *mut IPin) -> HRESULT { ((*(*This).lpVtbl).Init.unwrap_unchecked())(This, bSupportRendering, pPin) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:5f2092d45c2f
pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a930adbba148
pub unsafe fn IVMRFilterConfig9_SetNumberOfStreams(This: *mut IVMRFilterConfig9, max: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetNumberOfStreams.unwrap_unchecked())(This, max) } // widl C wrapper
#[inline] // gen:331b24bc37bd
pub unsafe fn IVMRFilterConfig9_SetRenderingMode(This: *mut IVMRFilterConfig9, mode: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetRenderingMode.unwrap_unchecked())(This, mode) } // widl C wrapper
#[inline] // gen:61a3a300a921
pub unsafe fn IVMRFilterConfig_SetNumberOfStreams(This: *mut IVMRFilterConfig, streams: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetNumberOfStreams.unwrap_unchecked())(This, streams) } // widl C wrapper
#[inline] // gen:e1790acd9bc3
pub unsafe fn IVMRFilterConfig_SetRenderingMode(This: *mut IVMRFilterConfig, mode: DWORD) -> HRESULT { ((*(*This).lpVtbl).SetRenderingMode.unwrap_unchecked())(This, mode) } // widl C wrapper
#[inline] // gen:9f815b231dc6
pub unsafe fn IVMRImagePresenter9_AddRef(This: *mut IVMRImagePresenter9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:97a9d9e6f0cd
pub unsafe fn IVMRImagePresenter9_PresentImage(This: *mut IVMRImagePresenter9, id: DWORD_PTR, info: *mut VMR9PresentationInfo) -> HRESULT { ((*(*This).lpVtbl).PresentImage.unwrap_unchecked())(This, id, info) } // widl C wrapper
#[inline] // gen:d8f89156a967
pub unsafe fn IVMRImagePresenter9_QueryInterface(This: *mut IVMRImagePresenter9, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:e5fa6289d429
pub unsafe fn IVMRImagePresenter9_Release(This: *mut IVMRImagePresenter9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:09d994108240
pub unsafe fn IVMRImagePresenter9_StartPresenting(This: *mut IVMRImagePresenter9, id: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).StartPresenting.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:cfd9a530153e
pub unsafe fn IVMRImagePresenter9_StopPresenting(This: *mut IVMRImagePresenter9, id: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).StopPresenting.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:d40f337b2de1
pub unsafe fn IVMRImagePresenter_AddRef(This: *mut IVMRImagePresenter) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e5957349a878
pub unsafe fn IVMRImagePresenter_PresentImage(This: *mut IVMRImagePresenter, id: DWORD_PTR, info: *mut VMRPRESENTATIONINFO) -> HRESULT { ((*(*This).lpVtbl).PresentImage.unwrap_unchecked())(This, id, info) } // widl C wrapper
#[inline] // gen:c14c01474beb
pub unsafe fn IVMRImagePresenter_QueryInterface(This: *mut IVMRImagePresenter, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2db7694093f8
pub unsafe fn IVMRImagePresenter_Release(This: *mut IVMRImagePresenter) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:982c6e0bdef7
pub unsafe fn IVMRImagePresenter_StartPresenting(This: *mut IVMRImagePresenter, id: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).StartPresenting.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:e46d82ec9c71
pub unsafe fn IVMRImagePresenter_StopPresenting(This: *mut IVMRImagePresenter, id: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).StopPresenting.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:1053c87a091e
pub unsafe fn IVMRSurfaceAllocator9_AddRef(This: *mut IVMRSurfaceAllocator9) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a93d126824fe
pub unsafe fn IVMRSurfaceAllocator9_AdviseNotify(This: *mut IVMRSurfaceAllocator9, allocnotify: *mut IVMRSurfaceAllocatorNotify9) -> HRESULT { ((*(*This).lpVtbl).AdviseNotify.unwrap_unchecked())(This, allocnotify) } // widl C wrapper
#[inline] // gen:5b19879d4c92
pub unsafe fn IVMRSurfaceAllocator9_GetSurface(This: *mut IVMRSurfaceAllocator9, id: DWORD_PTR, surfaceindex: DWORD, flags: DWORD, surface: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).GetSurface.unwrap_unchecked())(This, id, surfaceindex, flags, surface) } // widl C wrapper
#[inline] // gen:03b5902eac87
pub unsafe fn IVMRSurfaceAllocator9_InitializeDevice(This: *mut IVMRSurfaceAllocator9, id: DWORD_PTR, allocinfo: *mut VMR9AllocationInfo, numbuffers: *mut DWORD) -> HRESULT { ((*(*This).lpVtbl).InitializeDevice.unwrap_unchecked())(This, id, allocinfo, numbuffers) } // widl C wrapper
#[inline] // gen:a3862a5b16cf
pub unsafe fn IVMRSurfaceAllocator9_QueryInterface(This: *mut IVMRSurfaceAllocator9, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:f44da0cbb0dc
pub unsafe fn IVMRSurfaceAllocator9_Release(This: *mut IVMRSurfaceAllocator9) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:ea5e96445541
pub unsafe fn IVMRSurfaceAllocator9_TerminateDevice(This: *mut IVMRSurfaceAllocator9, id: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).TerminateDevice.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:6ef0352bf0a8
pub unsafe fn IVMRSurfaceAllocatorNotify9_AllocateSurfaceHelper(This: *mut IVMRSurfaceAllocatorNotify9, allocinfo: *mut VMR9AllocationInfo, numbuffers: *mut DWORD, surface: *mut *mut IDirect3DSurface9) -> HRESULT { ((*(*This).lpVtbl).AllocateSurfaceHelper.unwrap_unchecked())(This, allocinfo, numbuffers, surface) } // widl C wrapper
#[inline] // gen:362211cc9140
pub unsafe fn IVMRSurfaceAllocatorNotify9_SetD3DDevice(This: *mut IVMRSurfaceAllocatorNotify9, device: *mut IDirect3DDevice9, monitor: HMONITOR) -> HRESULT { ((*(*This).lpVtbl).SetD3DDevice.unwrap_unchecked())(This, device, monitor) } // widl C wrapper
#[inline] // gen:61e0c0ed6613
pub unsafe fn IVMRSurfaceAllocatorNotify_SetDDrawDevice(This: *mut IVMRSurfaceAllocatorNotify, device: *mut IDirectDraw7, monitor: HMONITOR) -> HRESULT { ((*(*This).lpVtbl).SetDDrawDevice.unwrap_unchecked())(This, device, monitor) } // widl C wrapper
#[inline] // gen:04b6bef977f9
pub unsafe fn IVMRSurfaceAllocator_AddRef(This: *mut IVMRSurfaceAllocator) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:60afa935a808
pub unsafe fn IVMRSurfaceAllocator_AdviseNotify(This: *mut IVMRSurfaceAllocator, notify: *mut IVMRSurfaceAllocatorNotify) -> HRESULT { ((*(*This).lpVtbl).AdviseNotify.unwrap_unchecked())(This, notify) } // widl C wrapper
#[inline] // gen:81089935fd9d
pub unsafe fn IVMRSurfaceAllocator_AllocateSurface(This: *mut IVMRSurfaceAllocator, id: DWORD_PTR, allocinfo: *mut VMRALLOCATIONINFO, buffers: *mut DWORD, surface: *mut *mut IDirectDrawSurface7) -> HRESULT { ((*(*This).lpVtbl).AllocateSurface.unwrap_unchecked())(This, id, allocinfo, buffers, surface) } // widl C wrapper
#[inline] // gen:ea305ee92b48
pub unsafe fn IVMRSurfaceAllocator_FreeSurface(This: *mut IVMRSurfaceAllocator, id: DWORD_PTR) -> HRESULT { ((*(*This).lpVtbl).FreeSurface.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:f9957fdfb1ac
pub unsafe fn IVMRSurfaceAllocator_PrepareSurface(This: *mut IVMRSurfaceAllocator, id: DWORD_PTR, surface: *mut IDirectDrawSurface7, dwSurfaceFlags: DWORD) -> HRESULT { ((*(*This).lpVtbl).PrepareSurface.unwrap_unchecked())(This, id, surface, dwSurfaceFlags) } // widl C wrapper
#[inline] // gen:f845f96042d1
pub unsafe fn IVMRSurfaceAllocator_QueryInterface(This: *mut IVMRSurfaceAllocator, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2bbca316f7dc
pub unsafe fn IVMRSurfaceAllocator_Release(This: *mut IVMRSurfaceAllocator) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:95e19da51453
pub unsafe fn IVMRWindowlessControl_Release(This: *mut IVMRWindowlessControl) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2085ffb7daca
pub unsafe fn IVMRWindowlessControl_SetVideoClippingWindow(This: *mut IVMRWindowlessControl, hwnd: HWND) -> HRESULT { ((*(*This).lpVtbl).SetVideoClippingWindow.unwrap_unchecked())(This, hwnd) } // widl C wrapper
#[inline] // gen:2124078ca237
pub unsafe fn IVideoWindow_GetMaxIdealImageSize(This: *mut IVideoWindow, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetMaxIdealImageSize.unwrap_unchecked())(This, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:2461f7ae68ad
pub unsafe fn IVideoWindow_GetMinIdealImageSize(This: *mut IVideoWindow, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetMinIdealImageSize.unwrap_unchecked())(This, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:c5fa0f1ad43f
pub unsafe fn IVideoWindow_GetRestorePosition(This: *mut IVideoWindow, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetRestorePosition.unwrap_unchecked())(This, pLeft, pTop, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:6427f28f7041
pub unsafe fn IVideoWindow_GetWindowPosition(This: *mut IVideoWindow, pLeft: *mut LONG, pTop: *mut LONG, pWidth: *mut LONG, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).GetWindowPosition.unwrap_unchecked())(This, pLeft, pTop, pWidth, pHeight) } // widl C wrapper
#[inline] // gen:0f4cbb8d46b9
pub unsafe fn IVideoWindow_HideCursor(This: *mut IVideoWindow, HideCursor: LONG) -> HRESULT { ((*(*This).lpVtbl).HideCursor.unwrap_unchecked())(This, HideCursor) } // widl C wrapper
#[inline] // gen:0f586cbc0858
pub unsafe fn IVideoWindow_IsCursorHidden(This: *mut IVideoWindow, CursorHidden: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).IsCursorHidden.unwrap_unchecked())(This, CursorHidden) } // widl C wrapper
#[inline] // gen:fcdd4d64a32a
pub unsafe fn IVideoWindow_NotifyOwnerMessage(This: *mut IVideoWindow, hwnd: OAHWND, uMsg: LONG, wParam: LONG_PTR, lParam: LONG_PTR) -> HRESULT { ((*(*This).lpVtbl).NotifyOwnerMessage.unwrap_unchecked())(This, hwnd, uMsg, wParam, lParam) } // widl C wrapper
#[inline] // gen:f1a7e00576f9
pub unsafe fn IVideoWindow_QueryInterface(This: *mut IVideoWindow, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:0f6c7b645eee
pub unsafe fn IVideoWindow_SetWindowForeground(This: *mut IVideoWindow, Focus: LONG) -> HRESULT { ((*(*This).lpVtbl).SetWindowForeground.unwrap_unchecked())(This, Focus) } // widl C wrapper
#[inline] // gen:21ff6019cfc7
pub unsafe fn IVideoWindow_SetWindowPosition(This: *mut IVideoWindow, Left: LONG, Top: LONG, Width: LONG, Height: LONG) -> HRESULT { ((*(*This).lpVtbl).SetWindowPosition.unwrap_unchecked())(This, Left, Top, Width, Height) } // widl C wrapper
#[inline] // gen:f20e18127492
pub unsafe fn IVideoWindow_get_AutoShow(This: *mut IVideoWindow, AutoShow: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_AutoShow.unwrap_unchecked())(This, AutoShow) } // widl C wrapper
#[inline] // gen:5a0cd40e409d
pub unsafe fn IVideoWindow_get_BackgroundPalette(This: *mut IVideoWindow, pBackgroundPalette: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_BackgroundPalette.unwrap_unchecked())(This, pBackgroundPalette) } // widl C wrapper
#[inline] // gen:b627d4a81aa1
pub unsafe fn IVideoWindow_get_BorderColor(This: *mut IVideoWindow, Color: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_BorderColor.unwrap_unchecked())(This, Color) } // widl C wrapper
#[inline] // gen:fb5fb757640a
pub unsafe fn IVideoWindow_get_Caption(This: *mut IVideoWindow, strCaption: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).get_Caption.unwrap_unchecked())(This, strCaption) } // widl C wrapper
#[inline] // gen:d5e109793ce1
pub unsafe fn IVideoWindow_get_FullScreenMode(This: *mut IVideoWindow, FullScreenMode: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_FullScreenMode.unwrap_unchecked())(This, FullScreenMode) } // widl C wrapper
#[inline] // gen:e8f3294ab67f
pub unsafe fn IVideoWindow_get_Height(This: *mut IVideoWindow, pHeight: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Height.unwrap_unchecked())(This, pHeight) } // widl C wrapper
#[inline] // gen:80ad10173d39
pub unsafe fn IVideoWindow_get_Left(This: *mut IVideoWindow, pLeft: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Left.unwrap_unchecked())(This, pLeft) } // widl C wrapper
#[inline] // gen:3eec7e40ad02
pub unsafe fn IVideoWindow_get_MessageDrain(This: *mut IVideoWindow, Drain: *mut OAHWND) -> HRESULT { ((*(*This).lpVtbl).get_MessageDrain.unwrap_unchecked())(This, Drain) } // widl C wrapper
#[inline] // gen:627c4efb2935
pub unsafe fn IVideoWindow_get_Owner(This: *mut IVideoWindow, Owner: *mut OAHWND) -> HRESULT { ((*(*This).lpVtbl).get_Owner.unwrap_unchecked())(This, Owner) } // widl C wrapper
#[inline] // gen:f621b9d2b2c7
pub unsafe fn IVideoWindow_get_Top(This: *mut IVideoWindow, pTop: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Top.unwrap_unchecked())(This, pTop) } // widl C wrapper
#[inline] // gen:2d08c712e036
pub unsafe fn IVideoWindow_get_Visible(This: *mut IVideoWindow, pVisible: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Visible.unwrap_unchecked())(This, pVisible) } // widl C wrapper
#[inline] // gen:5be1021dfd5c
pub unsafe fn IVideoWindow_get_Width(This: *mut IVideoWindow, pWidth: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_Width.unwrap_unchecked())(This, pWidth) } // widl C wrapper
#[inline] // gen:e70a0092d5b0
pub unsafe fn IVideoWindow_get_WindowState(This: *mut IVideoWindow, WindowState: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_WindowState.unwrap_unchecked())(This, WindowState) } // widl C wrapper
#[inline] // gen:d27fc304bff8
pub unsafe fn IVideoWindow_get_WindowStyle(This: *mut IVideoWindow, WindowStyle: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_WindowStyle.unwrap_unchecked())(This, WindowStyle) } // widl C wrapper
#[inline] // gen:e69298faad02
pub unsafe fn IVideoWindow_get_WindowStyleEx(This: *mut IVideoWindow, WindowStyleEx: *mut LONG) -> HRESULT { ((*(*This).lpVtbl).get_WindowStyleEx.unwrap_unchecked())(This, WindowStyleEx) } // widl C wrapper
#[inline] // gen:42d5cf6116b8
pub unsafe fn IVideoWindow_put_AutoShow(This: *mut IVideoWindow, AutoShow: LONG) -> HRESULT { ((*(*This).lpVtbl).put_AutoShow.unwrap_unchecked())(This, AutoShow) } // widl C wrapper
#[inline] // gen:c619fe40e3b0
pub unsafe fn IVideoWindow_put_BackgroundPalette(This: *mut IVideoWindow, BackgroundPalette: LONG) -> HRESULT { ((*(*This).lpVtbl).put_BackgroundPalette.unwrap_unchecked())(This, BackgroundPalette) } // widl C wrapper
#[inline] // gen:f85b77760eb7
pub unsafe fn IVideoWindow_put_BorderColor(This: *mut IVideoWindow, Color: LONG) -> HRESULT { ((*(*This).lpVtbl).put_BorderColor.unwrap_unchecked())(This, Color) } // widl C wrapper
#[inline] // gen:7ac7f28a92ce
pub unsafe fn IVideoWindow_put_Caption(This: *mut IVideoWindow, strCaption: BSTR) -> HRESULT { ((*(*This).lpVtbl).put_Caption.unwrap_unchecked())(This, strCaption) } // widl C wrapper
#[inline] // gen:661f5d929f93
pub unsafe fn IVideoWindow_put_FullScreenMode(This: *mut IVideoWindow, FullScreenMode: LONG) -> HRESULT { ((*(*This).lpVtbl).put_FullScreenMode.unwrap_unchecked())(This, FullScreenMode) } // widl C wrapper
#[inline] // gen:bb9e08e8fa7e
pub unsafe fn IVideoWindow_put_Height(This: *mut IVideoWindow, Height: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Height.unwrap_unchecked())(This, Height) } // widl C wrapper
#[inline] // gen:67b5adfa9a40
pub unsafe fn IVideoWindow_put_Left(This: *mut IVideoWindow, Left: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Left.unwrap_unchecked())(This, Left) } // widl C wrapper
#[inline] // gen:f51d1ea649a7
pub unsafe fn IVideoWindow_put_MessageDrain(This: *mut IVideoWindow, Drain: OAHWND) -> HRESULT { ((*(*This).lpVtbl).put_MessageDrain.unwrap_unchecked())(This, Drain) } // widl C wrapper
#[inline] // gen:fdc5adaec004
pub unsafe fn IVideoWindow_put_Owner(This: *mut IVideoWindow, Owner: OAHWND) -> HRESULT { ((*(*This).lpVtbl).put_Owner.unwrap_unchecked())(This, Owner) } // widl C wrapper
#[inline] // gen:c78c1fb59778
pub unsafe fn IVideoWindow_put_Top(This: *mut IVideoWindow, Top: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Top.unwrap_unchecked())(This, Top) } // widl C wrapper
#[inline] // gen:8f8fcad8ebcd
pub unsafe fn IVideoWindow_put_Visible(This: *mut IVideoWindow, Visible: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Visible.unwrap_unchecked())(This, Visible) } // widl C wrapper
#[inline] // gen:dcc7477fdbc0
pub unsafe fn IVideoWindow_put_Width(This: *mut IVideoWindow, Width: LONG) -> HRESULT { ((*(*This).lpVtbl).put_Width.unwrap_unchecked())(This, Width) } // widl C wrapper
#[inline] // gen:ae7adf135b39
pub unsafe fn IVideoWindow_put_WindowState(This: *mut IVideoWindow, WindowState: LONG) -> HRESULT { ((*(*This).lpVtbl).put_WindowState.unwrap_unchecked())(This, WindowState) } // widl C wrapper
#[inline] // gen:4ee1ac6aa5b6
pub unsafe fn IVideoWindow_put_WindowStyle(This: *mut IVideoWindow, WindowStyle: LONG) -> HRESULT { ((*(*This).lpVtbl).put_WindowStyle.unwrap_unchecked())(This, WindowStyle) } // widl C wrapper
#[inline] // gen:b631861752d2
pub unsafe fn IVideoWindow_put_WindowStyleEx(This: *mut IVideoWindow, WindowStyleEx: LONG) -> HRESULT { ((*(*This).lpVtbl).put_WindowStyleEx.unwrap_unchecked())(This, WindowStyleEx) } // widl C wrapper
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const VFW_E_ALREADY_COMMITTED: HRESULT = ((0x8004020Fu32) as HRESULT); // gen:9cf327580e19
pub const VFW_E_ALREADY_CONNECTED: HRESULT = ((0x80040204u32) as HRESULT); // gen:24efc6923c04
pub const VFW_E_BADALIGN: HRESULT = ((0x8004020Eu32) as HRESULT); // gen:5d7add34d1b0
pub const VFW_E_BUFFERS_OUTSTANDING: HRESULT = ((0x80040210u32) as HRESULT); // gen:6dc07c94a0c3
pub const VFW_E_BUFFER_NOTSET: HRESULT = ((0x8004020Cu32) as HRESULT); // gen:288b6a4e86ba
pub const VFW_E_BUFFER_OVERFLOW: HRESULT = ((0x8004020Du32) as HRESULT); // gen:fe4f17cf354b
pub const VFW_E_CANNOT_CONNECT: HRESULT = ((0x80040217u32) as HRESULT); // gen:ad10955d7878
pub const VFW_E_CANNOT_RENDER: HRESULT = ((0x80040218u32) as HRESULT); // gen:62b2e8331744
pub const VFW_E_CIRCULAR_GRAPH: HRESULT = ((0x80040231u32) as HRESULT); // gen:a23e80a552de
pub const VFW_E_DDRAW_CAPS_NOT_SUITABLE: HRESULT = ((0x80040273u32) as HRESULT); // gen:4f7774990ea6
pub const VFW_E_DUPLICATE_NAME: HRESULT = ((0x8004022Du32) as HRESULT); // gen:9a12fd4eb822
pub const VFW_E_ENUM_OUT_OF_SYNC: HRESULT = ((0x80040203u32) as HRESULT); // gen:0c43fdccc3a5
pub const VFW_E_IN_FULLSCREEN_MODE: HRESULT = ((0x8004023Bu32) as HRESULT); // gen:ebb8238b95d1
pub const VFW_E_MEDIA_TIME_NOT_SET: HRESULT = ((0x80040251u32) as HRESULT); // gen:86472083ff5b
pub const VFW_E_NOT_COMMITTED: HRESULT = ((0x80040211u32) as HRESULT); // gen:a245d0ec36bf
pub const VFW_E_NOT_CONNECTED: HRESULT = ((0x80040209u32) as HRESULT); // gen:6f0710f9a94d
pub const VFW_E_NOT_FOUND: HRESULT = ((0x80040216u32) as HRESULT); // gen:ff922b6f09eb
pub const VFW_E_NOT_PAUSED: HRESULT = ((0x80040225u32) as HRESULT); // gen:61dfbf4572ab
pub const VFW_E_NO_AUDIO_HARDWARE: HRESULT = ((0x80040256u32) as HRESULT); // gen:4f5533ab1870
pub const VFW_E_NO_COPP_HW: HRESULT = ((0x8004029Bu32) as HRESULT); // gen:49087170d13a
pub const VFW_E_NO_PALETTE_AVAILABLE: HRESULT = ((0x80040220u32) as HRESULT); // gen:93e23bd61615
pub const VFW_E_SAMPLE_TIME_NOT_SET: HRESULT = ((0x80040249u32) as HRESULT); // gen:b2adc6cdb5cf
pub const VFW_E_SIZENOTSET: HRESULT = ((0x80040212u32) as HRESULT); // gen:d51d5530e6cd
pub const VFW_E_TIMEOUT: HRESULT = ((0x8004022Eu32) as HRESULT); // gen:782683ceea66
pub const VFW_E_TYPE_NOT_ACCEPTED: HRESULT = ((0x8004022Au32) as HRESULT); // gen:43dd54fc9c89
pub const VFW_E_VMR_NOT_IN_MIXER_MODE: HRESULT = ((0x80040296u32) as HRESULT); // gen:07f144cdc218
pub const VFW_E_WRONG_STATE: HRESULT = ((0x80040227u32) as HRESULT); // gen:52d1a15b3ca5
pub const VFW_S_DUPLICATE_NAME: HRESULT = ((0x0004022D) as HRESULT); // gen:4f80a9bd767e
pub const VFW_S_NO_MORE_ITEMS: HRESULT = ((0x00040103) as HRESULT); // gen:acb1e74c7aec
pub const VFW_S_NO_STOP_TIME: HRESULT = ((0x00040270) as HRESULT); // gen:d286d5e4c2f4
pub const VFW_S_PARTIAL_RENDER: HRESULT = ((0x00040242) as HRESULT); // gen:016a9e8b24de
pub const VFW_S_STATE_INTERMEDIATE: HRESULT = ((0x00040237) as HRESULT); // gen:132d6c1b8828
pub use crate::{D3DCOLOR_XRGB, ICDecompressBegin, ICDecompressEnd, ICDecompressExEnd, ICDecompressGetFormat, ICDecompressGetFormatSize, ICDecompressQuery, IsEqualIID, MAKEFOURCC, V_ARRAY, V_BSTR, V_UI4, max, min, mmioFOURCC};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/directx/wine/quartz/quartz_private.h:49: #define BYTES_FROM_MEDIATIME(time) ((time) / 10000000) // gen:0bc5e5957bfa
#[allow(unused_macros)]
macro_rules! BYTES_FROM_MEDIATIME {
    ($time:expr $(,)?) => {
        (::win32macros_rust::c_arith::c_div(($time), 10000000i32))
    };
}
#[allow(unused_imports)]
pub(crate) use BYTES_FROM_MEDIATIME;
// dll/directx/wine/quartz/quartz_private.h:48: #define MEDIATIME_FROM_BYTES(x) ((LONGLONG)(x) * 10000000) // gen:26c9ba246b09
#[allow(unused_macros)]
macro_rules! MEDIATIME_FROM_BYTES {
    ($x:expr $(,)?) => {
        ((($x) as i64) * 10000000)
    };
}
#[allow(unused_imports)]
pub(crate) use MEDIATIME_FROM_BYTES;
// ==== end port macros ====
