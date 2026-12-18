use crate::combase::marshal::CoGetMarshalSizeMax;
use crate::combase::marshal::CoMarshalInterface;
use crate::combase::marshal::CoUnmarshalInterface;
use crate::combase::hglobalstream::CreateStreamOnHGlobal;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// `#define COBJMACROS`, `WINE_DEFAULT_DEBUG_CHANNEL` (logging channel setup) and the
// `ALIGNED_*` / `ALIGN_*` function-like macros are not emitted: the macros are inlined
// by the functions that use them, and the debug channel is handled by the crate's
// logging macros. `IMPL_WIREM_HANDLE` is a function-generating macro, not a declaration;
// its expansions are emitted per-function by the translation pass.

pub const ALIGN_MASK_UNUSED: () = ();

unsafe extern "C" fn debugstr_user_flags(pFlags: *mut ULONG) -> *const ::core::ffi::c_char {
    let mut buf: [::core::ffi::c_char; 12] = [0; 12];
    let mut loword: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    match (*pFlags as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int {
        MSHCTX_LOCAL => {
            loword = b"MSHCTX_LOCAL\0" as *const u8 as *const ::core::ffi::c_char;
        }
        MSHCTX_NOSHAREDMEM => {
            loword = b"MSHCTX_NOSHAREDMEM\0" as *const u8 as *const ::core::ffi::c_char;
        }
        MSHCTX_DIFFERENTMACHINE => {
            loword = b"MSHCTX_DIFFERENTMACHINE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        MSHCTX_INPROC => {
            loword = b"MSHCTX_INPROC\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            sprintf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*pFlags as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as ::core::ffi::c_int,
            );
            loword = &raw mut buf as *mut ::core::ffi::c_char;
        }
    }
    if (*pFlags as DWORD_PTR >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD as ULONG
        == NDR_LOCAL_DATA_REPRESENTATION
    {
        return wine_dbg_sprintf(
            b"MAKELONG(%s, NDR_LOCAL_DATA_REPRESENTATION)\0" as *const u8
                as *const ::core::ffi::c_char,
            loword,
        );
    } else {
        return wine_dbg_sprintf(
            b"MAKELONG(%s, 0x%04x)\0" as *const u8 as *const ::core::ffi::c_char,
            loword,
            (*pFlags as DWORD_PTR >> 16 as ::core::ffi::c_int & 0xffff as DWORD_PTR) as WORD
                as ::core::ffi::c_int,
        );
    }
}

unsafe extern "C" fn handle_UserSize(pFlags: *mut ULONG, StartingSize: ULONG, handle: *mut HANDLE) -> ULONG {
    let mut StartingSize = StartingSize;
    if ((*pFlags) & 0xffff) as WORD as u32 == MSHCTX_DIFFERENTMACHINE as u32 {
        ERR!("can't remote a local handle\n");
        RaiseException(RPC_S_INVALID_TAG, 0, 0, core::ptr::null_mut());
        return StartingSize;
    }

    StartingSize = ((StartingSize + 3) & !3);
    StartingSize + core::mem::size_of::<RemotableHandle>() as ULONG
}

unsafe extern "C" fn handle_UserMarshal(
    pFlags: *mut ULONG,
    pBuffer: *mut u8,
    handle: *mut HANDLE,
) -> *mut u8 {
    let mut pBuffer = pBuffer;
    let mut remhandle: *mut RemotableHandle;
    if (*pFlags & 0xffff) as WORD == MSHCTX_DIFFERENTMACHINE as WORD {
        ERR!("can't remote a local handle\n");
        RaiseException(
            RPC_S_INVALID_TAG,
            0,
            0,
            core::ptr::null::<ULONG_PTR>(),
        );
        return pBuffer;
    }

    pBuffer = ((pBuffer as ULONG_PTR)
        .wrapping_add(3 as ULONG_PTR)
        & !(3 as ULONG_PTR)) as LPVOID as *mut u8;
    remhandle = pBuffer as *mut RemotableHandle;
    (*remhandle).fContext = WDT_INPROC_CALL as LONG;
    (*remhandle).u.hInproc = *handle as LONG_PTR as LONG;
    return pBuffer.add(core::mem::size_of::<RemotableHandle>());
}

unsafe extern "C" fn handle_UserUnmarshal(pFlags: *mut ULONG, pBuffer: *mut u8, handle: *mut HANDLE) -> *mut u8 {
    let mut pBuffer = pBuffer;
    let mut remhandle: *mut RemotableHandle;
    pBuffer = ((pBuffer as ULONG_PTR).wrapping_add(3) & !(3)) as LPVOID as *mut u8;
    remhandle = pBuffer as *mut RemotableHandle;
    if (*remhandle).fContext != (WDT_INPROC_CALL as i32) {
        RaiseException(RPC_X_BAD_STUB_DATA, 0, 0, core::ptr::null::<ULONG_PTR>());
    }
    *handle = (*remhandle).u.hInproc as LONG_PTR as HANDLE;
    pBuffer.add(core::mem::size_of::<RemotableHandle>())
}

unsafe extern "C" fn handle_UserFree(pFlags: *mut ULONG, handle: *mut HANDLE) {}
/// usrmarshal.c `IMPL_WIREM_HANDLE(type)`: the four exported thunks per window-system handle
/// type, each forwarding to the generic `handle_User*` above. File-scope macro invocations,
/// which the translation scanner cannot see, so this is hand-written (as ole32-rust's).
macro_rules! IMPL_WIREM_HANDLE {
    ($ty:ty, $size:ident, $marshal:ident, $unmarshal:ident, $free:ident) => {
        #[no_mangle]
        pub unsafe extern "system" fn $size(pFlags: *mut ULONG, StartingSize: ULONG, handle: *mut $ty) -> ULONG {
            TRACE!("%s, %lu, %p.\n", debugstr_user_flags(pFlags), StartingSize, handle);
            handle_UserSize(pFlags, StartingSize, handle as *mut HANDLE)
        }

        #[no_mangle]
        pub unsafe extern "system" fn $marshal(pFlags: *mut ULONG, pBuffer: *mut u8, handle: *mut $ty) -> *mut u8 {
            TRACE!("%s, %p, &%p.\n", debugstr_user_flags(pFlags), pBuffer, *handle);
            handle_UserMarshal(pFlags, pBuffer, handle as *mut HANDLE)
        }

        #[no_mangle]
        pub unsafe extern "system" fn $unmarshal(pFlags: *mut ULONG, pBuffer: *mut u8, handle: *mut $ty) -> *mut u8 {
            TRACE!("%s, %p, %p.\n", debugstr_user_flags(pFlags), pBuffer, handle);
            handle_UserUnmarshal(pFlags, pBuffer, handle as *mut HANDLE)
        }

        #[no_mangle]
        pub unsafe extern "system" fn $free(pFlags: *mut ULONG, handle: *mut $ty) {
            TRACE!("%s, &%p.\n", debugstr_user_flags(pFlags), *handle);
            handle_UserFree(pFlags, handle as *mut HANDLE)
        }
    };
}

IMPL_WIREM_HANDLE!(HACCEL, HACCEL_UserSize, HACCEL_UserMarshal, HACCEL_UserUnmarshal, HACCEL_UserFree);
IMPL_WIREM_HANDLE!(HBRUSH, HBRUSH_UserSize, HBRUSH_UserMarshal, HBRUSH_UserUnmarshal, HBRUSH_UserFree);
IMPL_WIREM_HANDLE!(HDC, HDC_UserSize, HDC_UserMarshal, HDC_UserUnmarshal, HDC_UserFree);
IMPL_WIREM_HANDLE!(HICON, HICON_UserSize, HICON_UserMarshal, HICON_UserUnmarshal, HICON_UserFree);
IMPL_WIREM_HANDLE!(HMENU, HMENU_UserSize, HMENU_UserMarshal, HMENU_UserUnmarshal, HMENU_UserFree);
IMPL_WIREM_HANDLE!(HWND, HWND_UserSize, HWND_UserMarshal, HWND_UserUnmarshal, HWND_UserFree);

/// CLIPFORMAT_UserSize: hand-written -- the scanner lost it behind the IMPL_WIREM_HANDLE
/// invocations above it in the C.
#[no_mangle]
pub unsafe extern "system" fn CLIPFORMAT_UserSize(pFlags: *mut ULONG, size: ULONG, pCF: *mut CLIPFORMAT) -> ULONG {
    TRACE!("%s, %lu, %p.\n", debugstr_user_flags(pFlags), size, pCF);

    // ALIGN_LENGTH(size, 3)
    let mut size = (size.wrapping_add(3)) & !3;

    size += 8;

    /* only need to marshal the name if it is not a pre-defined type and
     * we are going remote */
    if (*pCF as u32 >= 0xc000) && (LOWORD!(*pFlags) as u32 == MSHCTX_DIFFERENTMACHINE as u32) {
        let mut format: [WCHAR; 255] = [0; 255];
        size += 3 * core::mem::size_of::<UINT>() as ULONG;
        /* urg! this function is badly designed because it won't tell us how
         * much space is needed without doing a dummy run of storing the
         * name into a buffer */
        let ret: INT = GetClipboardFormatNameW(*pCF as UINT, format.as_mut_ptr(), (format.len() - 1) as INT);
        if ret == 0 {
            RaiseException(DV_E_CLIPFORMAT as DWORD, 0, 0, core::ptr::null());
        }
        size += (ret + 1) as ULONG * core::mem::size_of::<WCHAR>() as ULONG;
    }
    size
}

#[no_mangle]
pub unsafe extern "system" fn CLIPFORMAT_UserMarshal(
    pFlags: *mut ULONG,
    pBuffer: *mut u8,
    pCF: *mut CLIPFORMAT,
) -> *mut u8 {
    let mut pBuffer = pBuffer;
    pBuffer = ((((pBuffer as ULONG_PTR).wrapping_add(3))
        & !3) as LPVOID) as *mut u8;

    if (*pCF >= 0xc000) && (LOWORD!(*pFlags) == (MSHCTX_DIFFERENTMACHINE as u16)) {
        let mut format: [WCHAR; 255] = [0; 255];
        let mut len: UINT;

        *(pBuffer as *mut DWORD) = WDT_REMOTE_CALL;
        pBuffer = pBuffer.offset(4 as isize);
        *(pBuffer as *mut DWORD) = (*pCF) as _;
        pBuffer = pBuffer.offset(4 as isize);

        len = (GetClipboardFormatNameW(
            (*pCF) as UINT,
            format.as_mut_ptr(),
            (ARRAY_SIZE!(format) - 1) as _,
        )) as UINT;
        if len == 0 {
            RaiseException(
                (DV_E_CLIPFORMAT) as DWORD,
                0,
                0,
                core::ptr::null(),
            );
        }
        len += 1;
        *(pBuffer as *mut UINT) = len;
        pBuffer = pBuffer.offset(core::mem::size_of::<UINT>() as isize);
        *(pBuffer as *mut UINT) = 0;
        pBuffer = pBuffer.offset(core::mem::size_of::<UINT>() as isize);
        *(pBuffer as *mut UINT) = len;
        pBuffer = pBuffer.offset(core::mem::size_of::<UINT>() as isize);

        memcpy(
            pBuffer as *mut core::ffi::c_void,
            format.as_ptr() as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        pBuffer = pBuffer.offset(((len as usize) * core::mem::size_of::<WCHAR>()) as isize);
    } else {
        *(pBuffer as *mut DWORD) = WDT_INPROC_CALL;
        pBuffer = pBuffer.offset(4 as isize);
        *(pBuffer as *mut DWORD) = (*pCF) as _;
        pBuffer = pBuffer.offset(4 as isize);
    }

    pBuffer
}

#[no_mangle]
pub unsafe extern "system" fn CLIPFORMAT_UserUnmarshal(
    pFlags: *mut ULONG,
    mut pBuffer: *mut u8,
    pCF: *mut CLIPFORMAT,
) -> *mut u8 {
    let mut fContext: LONG;

    pBuffer = ((((pBuffer as ULONG_PTR) + 3) & !3) as LPVOID) as *mut u8;

    fContext = *(pBuffer as *mut DWORD) as LONG;
    pBuffer = pBuffer.offset(4 as isize);

    if fContext == (WDT_INPROC_CALL as LONG) {
        *pCF = *(pBuffer as *mut CLIPFORMAT);
        pBuffer = pBuffer.offset(4 as isize);
    } else if fContext == (WDT_REMOTE_CALL as LONG) {
        let mut cf: CLIPFORMAT;
        let mut len: UINT;

        /* pointer ID for registered clip format string */
        if *(pBuffer as *mut DWORD) == 0 {
            RaiseException(RPC_S_INVALID_BOUND, 0, 0, core::ptr::null::<ULONG_PTR>());
        }
        pBuffer = pBuffer.offset(4 as isize);

        len = *(pBuffer as *mut UINT);
        pBuffer = pBuffer.offset(core::mem::size_of::<UINT>() as isize);
        if *(pBuffer as *mut UINT) != 0 {
            RaiseException(RPC_S_INVALID_BOUND, 0, 0, core::ptr::null::<ULONG_PTR>());
        }
        pBuffer = pBuffer.offset(core::mem::size_of::<UINT>() as isize);
        if *(pBuffer as *mut UINT) != len {
            RaiseException(RPC_S_INVALID_BOUND, 0, 0, core::ptr::null::<ULONG_PTR>());
        }
        pBuffer = pBuffer.offset(core::mem::size_of::<UINT>() as isize);
        if *(pBuffer as *mut WCHAR).offset((len - 1) as isize) as i32 != '\0' as i32 {
            RaiseException(RPC_S_INVALID_BOUND, 0, 0, core::ptr::null::<ULONG_PTR>());
        }
        cf = RegisterClipboardFormatW(pBuffer as LPCWSTR) as CLIPFORMAT;
        pBuffer = pBuffer.offset((len as usize * core::mem::size_of::<WCHAR>()) as isize);
        if cf == 0 {
            RaiseException((DV_E_CLIPFORMAT) as DWORD, 0, 0, core::ptr::null::<ULONG_PTR>());
        }
        *pCF = cf;
    } else {
        /* code not really appropriate, but nearest I can find */
        RaiseException(RPC_S_INVALID_TAG, 0, 0, core::ptr::null::<ULONG_PTR>());
    }
    pBuffer
}

#[no_mangle]
pub unsafe extern "system" fn CLIPFORMAT_UserFree(pFlags: *mut ULONG, pCF: *mut CLIPFORMAT) {}

#[no_mangle]
pub unsafe extern "system" fn HBITMAP_UserSize(flags: *mut ULONG, mut size: ULONG, bmp: *mut HBITMAP) -> ULONG {
    size = (((size) + (3)) & !(3));

    size += core::mem::size_of::<ULONG>() as ULONG;
    if LOWORD!(*flags) == (MSHCTX_INPROC as u16) {
        size += core::mem::size_of::<ULONG>() as ULONG;
    } else {
        size += core::mem::size_of::<ULONG>() as ULONG;

        if *bmp != core::ptr::null_mut() {
            size += core::mem::size_of::<ULONG>() as ULONG;
            size += FIELD_OFFSET!(userBITMAP, cbSize) as ULONG;
            size += GetBitmapBits(*bmp, 0, core::ptr::null_mut()) as ULONG;
        }
    }

    return size;
}

#[no_mangle]
pub unsafe extern "system" fn HBITMAP_UserMarshal(
    flags: *mut ULONG,
    buffer: *mut u8,
    bmp: *mut HBITMAP,
) -> *mut u8 {
    let mut buffer = buffer;
    buffer = ((buffer as ULONG_PTR).wrapping_add(3) & !(3)) as LPVOID as *mut u8;

    if (*flags as DWORD_PTR & 0xffff as DWORD_PTR) as WORD as core::ffi::c_int == MSHCTX_INPROC {
        *(buffer as *mut ULONG) = WDT_INPROC_CALL;
        buffer = buffer.offset(core::mem::size_of::<ULONG>() as isize);
        *(buffer as *mut ULONG) = *bmp as ULONG_PTR as ULONG;
        buffer = buffer.offset(core::mem::size_of::<ULONG>() as isize);
    } else {
        *(buffer as *mut ULONG) = WDT_REMOTE_CALL;
        buffer = buffer.offset(core::mem::size_of::<ULONG>() as isize);
        *(buffer as *mut ULONG) = *bmp as ULONG_PTR as ULONG;
        buffer = buffer.offset(core::mem::size_of::<ULONG>() as isize);

        if !(*bmp).is_null() {
            static mut header_size: ULONG = 0;
            header_size = core::mem::offset_of!(userBITMAP, cbSize) as ULONG;
            let mut bitmap: BITMAP = core::mem::zeroed();
            let mut bitmap_size: ULONG;

            bitmap_size = GetBitmapBits(*bmp, 0, core::ptr::null_mut()) as ULONG;
            *(buffer as *mut ULONG) = bitmap_size;
            buffer = buffer.offset(core::mem::size_of::<ULONG>() as isize);

            GetObjectW((*bmp).cast(), core::mem::size_of::<BITMAP>() as core::ffi::c_int, &raw mut bitmap as LPVOID);
            memcpy(buffer as *mut core::ffi::c_void, &raw const bitmap as *const core::ffi::c_void, header_size as usize);
            buffer = buffer.offset(header_size as isize);

            GetBitmapBits(*bmp, bitmap_size as LONG, buffer as LPVOID);
            buffer = buffer.offset(bitmap_size as isize);
        }
    }
    buffer
}

#[no_mangle]
pub unsafe extern "system" fn HBITMAP_UserUnmarshal(flags: *mut ULONG, buffer: *mut u8, bmp: *mut HBITMAP) -> *mut u8 {
    let mut buffer = buffer;
    let mut context: ULONG;

    buffer = ((((buffer as ULONG_PTR).wrapping_add(3 as ULONG_PTR))
        & !(3 as ULONG_PTR)) as LPVOID) as *mut u8;

    context = *(buffer as *mut ULONG);
    buffer = buffer.add(core::mem::size_of::<ULONG>());

    if context == WDT_INPROC_CALL as ULONG {
        *bmp = *(buffer as *mut HBITMAP);
        buffer = buffer.add(core::mem::size_of::<HBITMAP>());
    } else if context == WDT_REMOTE_CALL as ULONG {
        let handle: ULONG = *(buffer as *mut ULONG);
        buffer = buffer.add(core::mem::size_of::<ULONG>());

        if handle != 0 {
            static mut header_size: ULONG = core::mem::offset_of!(userBITMAP, cbSize) as ULONG;
            let mut bitmap: BITMAP = core::mem::zeroed();
            let bitmap_size: ULONG;
            let bits: *mut u8;

            bitmap_size = *(buffer as *mut ULONG);
            buffer = buffer.add(core::mem::size_of::<ULONG>());
            bits = malloc(bitmap_size as usize) as *mut u8;

            memcpy(&mut bitmap as *mut BITMAP as *mut core::ffi::c_void, buffer as *const core::ffi::c_void, header_size as usize);
            buffer = buffer.add(header_size as usize);

            memcpy(bits as *mut core::ffi::c_void, buffer as *const core::ffi::c_void, bitmap_size as usize);
            buffer = buffer.add(bitmap_size as usize);

            bitmap.bmBits = bits as LPVOID;
            *bmp = CreateBitmapIndirect(&mut bitmap as *mut BITMAP);

            free(bits as *mut core::ffi::c_void);
        } else {
            *bmp = core::ptr::null_mut();
        }
    } else {
        RaiseException(RPC_S_INVALID_TAG as DWORD, 0 as DWORD, 0 as DWORD, core::ptr::null());
    }

    buffer
}

#[no_mangle]
pub unsafe extern "system" fn HBITMAP_UserFree(flags: *mut ULONG, bmp: *mut HBITMAP) {
    if (*flags & 0xffff) as WORD as i32 != MSHCTX_INPROC as i32 {
        DeleteObject(*bmp as HGDIOBJ);
    }
}

#[no_mangle]
pub unsafe extern "system" fn HPALETTE_UserSize(
    pFlags: *mut ULONG,
    StartingSize: ULONG,
    phPal: *mut HPALETTE,
) -> ULONG {
    // FIXME(":stub\n");
    StartingSize
}
#[no_mangle]
pub unsafe extern "system" fn HPALETTE_UserMarshal(
    pFlags: *mut ULONG,
    pBuffer: *mut u8,
    phPal: *mut HPALETTE,
) -> *mut u8 {
    // FIXME(":stub\n");
    pBuffer
}
#[no_mangle]
pub unsafe extern "system" fn HPALETTE_UserUnmarshal(
    pFlags: *mut ULONG,
    pBuffer: *mut u8,
    phPal: *mut HPALETTE,
) -> *mut u8 {
    // FIXME(":stub\n");
    pBuffer
}

#[no_mangle]
pub unsafe extern "system" fn HGLOBAL_UserSize(
    pFlags: *mut ULONG,
    StartingSize: ULONG,
    phGlobal: *mut HGLOBAL,
) -> ULONG {
    let mut size: ULONG = StartingSize;

    size = ((size + 3) & !3);

    size += core::mem::size_of::<ULONG>() as ULONG;

    if LOWORD!(*pFlags) == (MSHCTX_INPROC as u16) {
        size += core::mem::size_of::<HGLOBAL>() as ULONG;
    } else {
        size += core::mem::size_of::<ULONG>() as ULONG;
        if !(*phGlobal).is_null() {
            let mut ret: SIZE_T;
            size += 3 * core::mem::size_of::<ULONG>() as ULONG;
            ret = GlobalSize(*phGlobal);
            size += ret as ULONG;
        }
    }

    size
}

unsafe extern "system" fn helper_placeholder() {}

#[no_mangle]
pub unsafe extern "system" fn HGLOBAL_UserMarshal(
    pFlags: *mut ULONG,
    pBuffer: *mut u8,
    phGlobal: *mut HGLOBAL,
) -> *mut u8 {
    let mut pBuffer = pBuffer;
    pBuffer = ((pBuffer as ULONG_PTR).wrapping_add(3 as ULONG_PTR)
        & !(3 as ULONG_PTR)) as LPVOID as *mut u8;

    if (((*pFlags) as DWORD_PTR & 0xffff) as WORD) as i32 == MSHCTX_INPROC as i32 {
        if core::mem::size_of::<HGLOBAL>() == 8 as usize {
            *(pBuffer as *mut ULONG) = WDT_INPROC64_CALL as ULONG;
        } else {
            *(pBuffer as *mut ULONG) = WDT_INPROC_CALL as ULONG;
        }
        pBuffer = pBuffer.offset(core::mem::size_of::<ULONG>() as isize);
        *(pBuffer as *mut HGLOBAL) = *phGlobal;
        pBuffer = pBuffer.offset(core::mem::size_of::<HGLOBAL>() as isize);
    } else {
        *(pBuffer as *mut ULONG) = WDT_REMOTE_CALL as ULONG;
        pBuffer = pBuffer.offset(core::mem::size_of::<ULONG>() as isize);
        *(pBuffer as *mut ULONG) = HandleToULong!(*phGlobal as *const core::ffi::c_void) as ULONG;
        pBuffer = pBuffer.offset(core::mem::size_of::<ULONG>() as isize);
        if !(*phGlobal).is_null() {
            let mut memory: *const u8;
            let size: SIZE_T = GlobalSize(*phGlobal);
            *(pBuffer as *mut ULONG) = size as ULONG;
            pBuffer = pBuffer.offset(core::mem::size_of::<ULONG>() as isize);
            *(pBuffer as *mut ULONG) = HandleToULong!(*phGlobal as *const core::ffi::c_void) as ULONG;
            pBuffer = pBuffer.offset(core::mem::size_of::<ULONG>() as isize);
            *(pBuffer as *mut ULONG) = size as ULONG;
            pBuffer = pBuffer.offset(core::mem::size_of::<ULONG>() as isize);

            memory = GlobalLock(*phGlobal) as *const u8;
            memcpy(pBuffer as *mut core::ffi::c_void, memory as *const core::ffi::c_void, size as usize);
            pBuffer = pBuffer.offset(size as isize);
            GlobalUnlock(*phGlobal);
        }
    }

    pBuffer
}

#[no_mangle]
pub unsafe extern "system" fn HGLOBAL_UserUnmarshal(
    pFlags: *mut ULONG,
    mut pBuffer: *mut ::core::ffi::c_uchar,
    phGlobal: *mut HGLOBAL,
) -> *mut ::core::ffi::c_uchar {
    let mut fContext: ULONG;

    pBuffer = ((pBuffer as ULONG_PTR).wrapping_add(3 as ULONG_PTR)
        & !(3 as ULONG_PTR)) as LPVOID as *mut ::core::ffi::c_uchar;

    fContext = *(pBuffer as *mut ULONG);
    pBuffer = pBuffer.offset(::core::mem::size_of::<ULONG>() as isize);

    if (fContext == WDT_INPROC_CALL as ULONG
        && (::core::mem::size_of::<HGLOBAL>() as usize) < 8 as usize)
        || (fContext == WDT_INPROC64_CALL as ULONG
            && ::core::mem::size_of::<HGLOBAL>() as usize == 8 as usize)
    {
        *phGlobal = *(pBuffer as *mut HGLOBAL);
        pBuffer = pBuffer.offset(::core::mem::size_of::<HGLOBAL>() as isize);
    } else if fContext == WDT_REMOTE_CALL as ULONG {
        let mut handle: ULONG;

        handle = *(pBuffer as *mut ULONG);
        pBuffer = pBuffer.offset(::core::mem::size_of::<ULONG>() as isize);

        if handle != 0 {
            let mut size: ULONG;
            let mut memory: *mut ::core::ffi::c_void;

            size = *(pBuffer as *mut ULONG);
            pBuffer = pBuffer.offset(::core::mem::size_of::<ULONG>() as isize);
            if *(pBuffer as *mut ULONG) != handle {
                RaiseException(
                    RPC_X_BAD_STUB_DATA as DWORD,
                    0 as DWORD,
                    0 as DWORD,
                    ::core::ptr::null::<ULONG_PTR>(),
                );
                return pBuffer;
            }
            pBuffer = pBuffer.offset(::core::mem::size_of::<ULONG>() as isize);
            if *(pBuffer as *mut ULONG) != size {
                RaiseException(
                    RPC_X_BAD_STUB_DATA as DWORD,
                    0 as DWORD,
                    0 as DWORD,
                    ::core::ptr::null::<ULONG_PTR>(),
                );
                return pBuffer;
            }
            pBuffer = pBuffer.offset(::core::mem::size_of::<ULONG>() as isize);

            *phGlobal = GlobalAlloc(GMEM_MOVEABLE as UINT, size as SIZE_T);
            memory = GlobalLock(*phGlobal) as *mut ::core::ffi::c_void;
            memcpy(memory, pBuffer as *const ::core::ffi::c_void, size as usize);
            pBuffer = pBuffer.offset(size as isize);
            GlobalUnlock(*phGlobal);
        } else {
            *phGlobal = core::ptr::null_mut::<core::ffi::c_void>() as HGLOBAL;
        }
    } else {
        RaiseException(
            RPC_S_INVALID_TAG as DWORD,
            0 as DWORD,
            0 as DWORD,
            ::core::ptr::null::<ULONG_PTR>(),
        );
    }

    return pBuffer;
}

#[no_mangle]
pub unsafe extern "system" fn HGLOBAL_UserFree(pFlags: *mut ULONG, phGlobal: *mut HGLOBAL) {
    if LOWORD!(*pFlags) != (MSHCTX_INPROC as u16) && !(*phGlobal).is_null() {
        GlobalFree(*phGlobal);
    }
}

#[no_mangle]
pub unsafe extern "system" fn HPALETTE_UserFree(pFlags: *mut ULONG, phPal: *mut HPALETTE) {
    // FIXME(":stub\n");
}

#[no_mangle]
pub unsafe extern "system" fn WdtpInterfacePointer_UserSize(
    pFlags: *mut ULONG,
    RealFlags: ULONG,
    mut StartingSize: ULONG,
    punk: *mut IUnknown,
    riid: REFIID,
) -> ULONG {
    let mut marshal_size: DWORD = 0;
    let mut hr: HRESULT;

    hr = CoGetMarshalSizeMax(
        &mut marshal_size,
        riid,
        punk as LPUNKNOWN,
        LOWORD!(RealFlags) as DWORD,
        core::ptr::null_mut(),
        MSHLFLAGS_NORMAL,
    );
    if hr < 0 {
        return StartingSize;
    }

    StartingSize = ((StartingSize + 3) & !3);
    StartingSize += 2 * core::mem::size_of::<DWORD>() as ULONG;
    return StartingSize + marshal_size;
}
#[no_mangle]
pub unsafe extern "system" fn WdtpInterfacePointer_UserMarshal(pFlags: *mut ULONG, RealFlags: ULONG, pBuffer: *mut u8, punk: *mut IUnknown, riid: REFIID) -> *mut u8 {
    let mut pBuffer = pBuffer;
    let h: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, 0);
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut size: DWORD;
    let mut ptr: *mut core::ffi::c_void;

    if h.is_null() {
        return core::ptr::null_mut();
    }
    if CreateStreamOnHGlobal(h, (TRUE) as BOOL, &mut stm) != S_OK {
        GlobalFree(h);
        return core::ptr::null_mut();
    }

    if CoMarshalInterface(stm, riid, punk, (RealFlags & 0xffff) as WORD as DWORD, core::ptr::null_mut(), MSHLFLAGS_NORMAL) != S_OK {
        IStream_Release(stm);
        return pBuffer;
    }

    pBuffer = (((pBuffer as ULONG_PTR).wrapping_add(3)) & !(3)) as *mut u8;
    size = (GlobalSize(h)) as DWORD;

    *(pBuffer as *mut DWORD) = size;
    pBuffer = pBuffer.add(core::mem::size_of::<DWORD>());
    *(pBuffer as *mut DWORD) = size;
    pBuffer = pBuffer.add(core::mem::size_of::<DWORD>());

    ptr = GlobalLock(h);
    memcpy(pBuffer as *mut core::ffi::c_void, ptr, size as usize);
    GlobalUnlock(h);

    IStream_Release(stm);
    pBuffer.add(size as usize)
}

#[no_mangle]
pub unsafe extern "system" fn WdtpInterfacePointer_UserUnmarshal(pFlags: *mut ULONG, pBuffer: *mut u8, ppunk: *mut *mut IUnknown, riid: REFIID) -> *mut u8 {
    let mut hr: HRESULT;
    let mut h: HGLOBAL;
    let mut stm: *mut IStream = core::mem::zeroed();
    let mut size: DWORD;
    let mut ptr: *mut core::ffi::c_void;
    let mut orig: *mut IUnknown;

    let mut pBuffer = pBuffer;
    pBuffer = ((((pBuffer as ULONG_PTR) + (3)) & !(3)) as LPVOID) as *mut u8;

    size = *(pBuffer as *mut DWORD);
    pBuffer = pBuffer.add(core::mem::size_of::<DWORD>());
    if size != *(pBuffer as *mut DWORD) {
        RaiseException(RPC_X_BAD_STUB_DATA, 0, 0, core::ptr::null());
    }

    pBuffer = pBuffer.add(core::mem::size_of::<DWORD>());

    /* FIXME: sanity check on size */

    h = GlobalAlloc(GMEM_MOVEABLE, size as SIZE_T);
    if h.is_null() {
        RaiseException(RPC_X_NO_MEMORY, 0, 0, core::ptr::null());
    }

    if CreateStreamOnHGlobal(h, (TRUE) as BOOL, &raw mut stm) != S_OK {
        GlobalFree(h);
        RaiseException(RPC_X_NO_MEMORY, 0, 0, core::ptr::null());
    }

    ptr = GlobalLock(h);
    memcpy(ptr, pBuffer as *const core::ffi::c_void, size as usize);
    GlobalUnlock(h);

    orig = *ppunk;
    hr = CoUnmarshalInterface(stm, riid, ppunk as *mut LPVOID);
    IStream_Release(stm);

    if hr != S_OK {
        RaiseException((hr) as DWORD, 0, 0, core::ptr::null());
    }

    if !orig.is_null() {
        IUnknown_Release(orig);
    }

    pBuffer.add(size as usize)
}

#[no_mangle]
pub unsafe extern "system" fn WdtpInterfacePointer_UserFree(punk: *mut IUnknown) {
    if !punk.is_null() {
        IUnknown_Release(punk);
    }
}
