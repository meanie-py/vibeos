use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut hPortHandle: HANDLE = NULL;
#[no_mangle]
pub unsafe extern "C" fn Rs232OpenPortWin32(CommPort: *mut TCHAR) -> BOOL {
    let mut PortName: [TCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut ErrorCode: DWORD = 0;
    if !hPortHandle.is_null() {
        let Msg1 = ['P' as u16, 'o' as u16, 'r' as u16, 't' as u16, ' ' as u16, 'h' as u16, 'a' as u16, 'n' as u16, 'd' as u16, 'l' as u16, 'e' as u16, ' ' as u16, 'n' as u16, 'o' as u16, 't' as u16, ' ' as u16, 'N' as u16, 'U' as u16, 'L' as u16, 'L' as u16, '.' as u16, ' ' as u16, 'M' as u16, 'u' as u16, 's' as u16, 't' as u16, ' ' as u16, 'b' as u16, 'e' as u16, ' ' as u16, 'a' as u16, 'l' as u16, 'r' as u16, 'e' as u16, 'a' as u16, 'd' as u16, 'y' as u16, ' ' as u16, 'o' as u16, 'p' as u16, 'e' as u16, 'n' as u16, '.' as u16, ' ' as u16, 'R' as u16, 'e' as u16, 't' as u16, 'u' as u16, 'r' as u16, 'n' as u16, 'i' as u16, 'n' as u16, 'g' as u16, ' ' as u16, 'F' as u16, 'A' as u16, 'L' as u16, 'S' as u16, 'E' as u16, '.' as u16, '.' as u16, '.' as u16, '\n' as u16, 0u16];
        _tprintf(Msg1.as_ptr() as *const TCHAR);
        return FALSE as BOOL;
    }

    let Fmt1 = ['\\' as u16, '\\' as u16, '.' as u16, '\\' as u16, '%' as u16, 's' as u16, 0u16];
    _stprintf(&raw mut PortName as *mut TCHAR, Fmt1.as_ptr() as *const TCHAR, CommPort);

    hPortHandle = CreateFile(
        &raw mut PortName as *mut TCHAR as LPCWSTR,
        GENERIC_READ | GENERIC_WRITE,
        0,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );

    if hPortHandle == INVALID_HANDLE_VALUE {
        hPortHandle = core::ptr::null_mut();
        ErrorCode = GetLastError();

        let Fmt2 = ['C' as u16, 'r' as u16, 'e' as u16, 'a' as u16, 't' as u16, 'e' as u16, 'F' as u16, 'i' as u16, 'l' as u16, 'e' as u16, '(' as u16, '"' as u16, '%' as u16, 's' as u16, '"' as u16, ')' as u16, ' ' as u16, 'f' as u16, 'a' as u16, 'i' as u16, 'l' as u16, 'e' as u16, 'd' as u16, '.' as u16, ' ' as u16, 'G' as u16, 'e' as u16, 't' as u16, 'L' as u16, 'a' as u16, 's' as u16, 't' as u16, 'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, '(' as u16, ')' as u16, ' ' as u16, '=' as u16, ' ' as u16, '%' as u16, 'l' as u16, 'u' as u16, '.' as u16, '\n' as u16, 0u16];
        _tprintf(Fmt2.as_ptr() as *const TCHAR, &raw mut PortName as *mut TCHAR, ErrorCode);

        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Rs232ClosePortWin32() -> BOOL {
    let mut hTempPortHandle: HANDLE = hPortHandle;
    hPortHandle = core::ptr::null_mut();
    if hTempPortHandle.is_null() {
        return FALSE as BOOL;
    }
    return CloseHandle(hTempPortHandle);
}
#[no_mangle]
pub unsafe extern "C" fn Rs232ConfigurePortWin32(DeviceControlString: *mut TCHAR) -> BOOL {
    static FMT_BUILD: [u16; 46] = [
        'B' as u16, 'u' as u16, 'i' as u16, 'l' as u16, 'd' as u16, 'C' as u16, 'o' as u16, 'm' as u16,
        'm' as u16, 'D' as u16, 'C' as u16, 'B' as u16, '(' as u16, ')' as u16, ' ' as u16, 'f' as u16,
        'a' as u16, 'i' as u16, 'l' as u16, 'e' as u16, 'd' as u16, '.' as u16, ' ' as u16, 'G' as u16,
        'e' as u16, 't' as u16, 'L' as u16, 'a' as u16, 's' as u16, 't' as u16, 'E' as u16, 'r' as u16,
        'r' as u16, 'o' as u16, 'r' as u16, '(' as u16, ')' as u16, ' ' as u16, '=' as u16, ' ' as u16,
        '%' as u16, 'l' as u16, 'u' as u16, '.' as u16, '\n' as u16, 0,
    ];
    static FMT_SETCOMM: [u16; 46] = [
        'S' as u16, 'e' as u16, 't' as u16, 'C' as u16, 'o' as u16, 'm' as u16, 'm' as u16, 'S' as u16,
        't' as u16, 'a' as u16, 't' as u16, 'e' as u16, '(' as u16, ')' as u16, ' ' as u16, 'f' as u16,
        'a' as u16, 'i' as u16, 'l' as u16, 'e' as u16, 'd' as u16, '.' as u16, ' ' as u16, 'G' as u16,
        'e' as u16, 't' as u16, 'L' as u16, 'a' as u16, 's' as u16, 't' as u16, 'E' as u16, 'r' as u16,
        'r' as u16, 'o' as u16, 'r' as u16, '(' as u16, ')' as u16, ' ' as u16, '=' as u16, ' ' as u16,
        '%' as u16, 'l' as u16, 'u' as u16, '.' as u16, '\n' as u16, 0,
    ];

    let mut dcb: DCB = core::mem::zeroed();
    let mut ErrorCode: DWORD = 0;

    ZeroMemory!(
        core::ptr::addr_of_mut!(dcb) as *mut core::ffi::c_void,
        core::mem::size_of::<DCB>(),
    );
    dcb.DCBlength = core::mem::size_of::<DCB>() as DWORD;
    if BuildCommDCB(DeviceControlString, core::ptr::addr_of_mut!(dcb)) == 0 {
        ErrorCode = GetLastError();

        _tprintf((FMT_BUILD.as_ptr()), ErrorCode);

        return FALSE as BOOL;
    }

    if SetCommState(hPortHandle, core::ptr::addr_of_mut!(dcb)) == 0 {
        ErrorCode = GetLastError();

        _tprintf((FMT_SETCOMM.as_ptr()), ErrorCode);

        return FALSE as BOOL;
    }

    // Set the timeouts
    if Rs232SetCommunicationTimeoutsWin32(
        MAXDWORD,
        0,
        0,
        0,
        0,
    ) == 0
    {
        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Rs232SetCommunicationTimeoutsWin32(ReadIntervalTimeout: DWORD, ReadTotalTimeoutMultiplier: DWORD, ReadTotalTimeoutConstant: DWORD, WriteTotalTimeoutMultiplier: DWORD, WriteTotalTimeoutConstant: DWORD) -> BOOL {
    let mut ct: COMMTIMEOUTS = core::mem::zeroed();
    let mut ErrorCode: DWORD = 0;

    if GetCommTimeouts(hPortHandle, core::ptr::addr_of_mut!(ct)) == 0 {
        ErrorCode = GetLastError();

        _tprintf((['G' as u16, 'e' as u16, 't' as u16, 'C' as u16, 'o' as u16, 'm' as u16, 'm' as u16, 'T' as u16, 'i' as u16, 'm' as u16, 'e' as u16, 'o' as u16, 'u' as u16, 't' as u16, 's' as u16, '(' as u16, ')' as u16, ' ' as u16, 'f' as u16, 'a' as u16, 'i' as u16, 'l' as u16, 'e' as u16, 'd' as u16, '.' as u16, ' ' as u16, 'G' as u16, 'e' as u16, 't' as u16, 'L' as u16, 'a' as u16, 's' as u16, 't' as u16, 'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, '(' as u16, ')' as u16, ' ' as u16, '=' as u16, ' ' as u16, '%' as u16, 'l' as u16, 'u' as u16, '.' as u16, '\n' as u16, 0u16].as_ptr()), ErrorCode);

        return FALSE as BOOL;
    }

    ct.ReadIntervalTimeout = ReadIntervalTimeout;
    ct.ReadTotalTimeoutConstant = ReadTotalTimeoutConstant;
    ct.ReadTotalTimeoutMultiplier = ReadTotalTimeoutMultiplier;
    ct.WriteTotalTimeoutConstant = WriteTotalTimeoutConstant;
    ct.WriteTotalTimeoutMultiplier = WriteTotalTimeoutMultiplier;

    if SetCommTimeouts(hPortHandle, core::ptr::addr_of_mut!(ct)) == 0 {
        ErrorCode = GetLastError();

        _tprintf((['S' as u16, 'e' as u16, 't' as u16, 'C' as u16, 'o' as u16, 'm' as u16, 'm' as u16, 'T' as u16, 'i' as u16, 'm' as u16, 'e' as u16, 'o' as u16, 'u' as u16, 't' as u16, 's' as u16, '(' as u16, ')' as u16, ' ' as u16, 'f' as u16, 'a' as u16, 'i' as u16, 'l' as u16, 'e' as u16, 'd' as u16, '.' as u16, ' ' as u16, 'G' as u16, 'e' as u16, 't' as u16, 'L' as u16, 'a' as u16, 's' as u16, 't' as u16, 'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16, 'r' as u16, '(' as u16, ')' as u16, ' ' as u16, '=' as u16, ' ' as u16, '%' as u16, 'l' as u16, 'u' as u16, '.' as u16, '\n' as u16, 0u16].as_ptr()), ErrorCode);

        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Rs232ReadByteWin32(DataByte: *mut BYTE) -> BOOL {
    let mut BytesRead: DWORD = 0;
    let mut ErrorCode: DWORD;

    // If ReadFile() fails then report error
    if ReadFile(
        hPortHandle,
        DataByte as PVOID,
        1,
        core::ptr::addr_of_mut!(BytesRead),
        core::ptr::null_mut(),
    ) == 0
    {
        ErrorCode = GetLastError();

        static FMT: [u16; 42] = [
            'R' as u16, 'e' as u16, 'a' as u16, 'd' as u16, 'F' as u16, 'i' as u16,
            'l' as u16, 'e' as u16, '(' as u16, ')' as u16, ' ' as u16, 'f' as u16,
            'a' as u16, 'i' as u16, 'l' as u16, 'e' as u16, 'd' as u16, '.' as u16,
            ' ' as u16, 'G' as u16, 'e' as u16, 't' as u16, 'L' as u16, 'a' as u16,
            's' as u16, 't' as u16, 'E' as u16, 'r' as u16, 'r' as u16, 'o' as u16,
            'r' as u16, '(' as u16, ')' as u16, ' ' as u16, '=' as u16, ' ' as u16,
            '%' as u16, 'l' as u16, 'u' as u16, '.' as u16, '\n' as u16, 0,
        ];
        _tprintf(FMT.as_ptr(), ErrorCode);

        return FALSE as BOOL;
    }

    // If ReadFile() succeeds, but BytesRead isn't 1
    // then a timeout occurred.
    if BytesRead != 1 {
        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn Rs232WriteByteWin32(mut DataByte: BYTE) -> BOOL {
    let mut BytesWritten: DWORD = 0;
    let mut Success: BOOL;
    let mut ErrorCode: DWORD;

    Success = WriteFile(
        hPortHandle,
        core::ptr::addr_of_mut!(DataByte) as LPCVOID,
        1,
        core::ptr::addr_of_mut!(BytesWritten),
        core::ptr::null_mut(),
    );

    if Success == 0 || BytesWritten != 1 {
        ErrorCode = GetLastError();

        let fmt: [u16; 43] = [
            'W' as u16, 'r' as u16, 'i' as u16, 't' as u16, 'e' as u16,
            'F' as u16, 'i' as u16, 'l' as u16, 'e' as u16, '(' as u16,
            ')' as u16, ' ' as u16, 'f' as u16, 'a' as u16, 'i' as u16,
            'l' as u16, 'e' as u16, 'd' as u16, '.' as u16, ' ' as u16,
            'G' as u16, 'e' as u16, 't' as u16, 'L' as u16, 'a' as u16,
            's' as u16, 't' as u16, 'E' as u16, 'r' as u16, 'r' as u16,
            'o' as u16, 'r' as u16, '(' as u16, ')' as u16, ' ' as u16,
            '=' as u16, ' ' as u16, '%' as u16, 'l' as u16, 'u' as u16,
            '.' as u16, '\n' as u16, 0,
        ];
        _tprintf(fmt.as_ptr(), ErrorCode);

        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
