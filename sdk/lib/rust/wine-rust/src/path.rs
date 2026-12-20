//! `path.c` (ReactOS build): `wine_get_dos_file_name`, a Unix-or-DOS name to a DOS path.

use crate::debug::{__wine_debug_channel, channel, ros_dbg_log, __WINE_DBCL_ERR};
use crate::win::*;

static mut __wine_dbch_path: __wine_debug_channel = channel(b"path");

unsafe fn set_ntstatus(status: NTSTATUS) -> bool {
    if status != 0 {
        SetLastError(RtlNtStatusToDosError(status));
    }
    status == 0
}

/// `ERR(...)`: the channel's own err bit, then `ros_dbg_log` (which checks the configured flags).
macro_rules! err {
    ($line:expr, $fmt:expr $(, $arg:expr)*) => {{
        let ch = core::ptr::addr_of_mut!(__wine_dbch_path);
        if ((*ch).flags & (1 << __WINE_DBCL_ERR)) != 0 {
            ros_dbg_log(
                __WINE_DBCL_ERR,
                ch,
                b"sdk/lib/libwine/path.c\0".as_ptr().cast(),
                b"wine_get_dos_file_name\0".as_ptr().cast(),
                $line,
                $fmt.as_ptr().cast()
                $(, $arg)*
            );
        }
    }};
}

/// `WCHAR * CDECL wine_get_dos_file_name(LPCSTR str)`. The result is on the process heap.
#[no_mangle]
pub unsafe extern "C" fn wine_get_dos_file_name(s: *const c_char) -> *mut WCHAR {
    let mut len = strlen(s) + 1;
    let buffer: *mut WCHAR;
    if *s as u8 != b'/' {
        // a DOS name
        let tmp = RtlAllocateHeap(GetProcessHeap(), 0, len * 2).cast::<WCHAR>();
        if tmp.is_null() {
            return core::ptr::null_mut();
        }
        MultiByteToWideChar(CP_ACP, 0, s, len as c_int, tmp, len as c_int); // CP_UNIXCP
        let mut nt_name = UNICODE_STRING { Length: 0, MaximumLength: 0, Buffer: core::ptr::null_mut() };
        let status = RtlDosPathNameToNtPathName_U_WithStatus(tmp, &mut nt_name, core::ptr::null_mut(), core::ptr::null_mut());
        RtlFreeHeap(GetProcessHeap(), 0, tmp.cast());
        if !set_ntstatus(status) {
            return core::ptr::null_mut();
        }
        buffer = nt_name.Buffer;
        len = nt_name.Length as usize / 2 + 1;
    } else {
        // An absolute Unix name: ReactOS has no Unix namespace to map it into.
        err!(61, b"Got absolute UNIX path name in function wine_get_dos_file_name. This is not UNIX. Please fix the caller!\n\0");
        err!(62, b"File name: %s\n\0", s);
        // Return empty path
        return RtlAllocateHeap(GetProcessHeap(), HEAP_ZERO_MEMORY, 2).cast();
    }
    if *buffer.add(5) == b':' as WCHAR {
        // get rid of the \??\ prefix
        // FIXME: should implement RtlNtPathNameToDosPathName and use that instead
        core::ptr::copy(buffer.add(4), buffer, len - 4);
    } else {
        *buffer.add(1) = b'\\' as WCHAR;
    }
    buffer
}
