use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut hDiskVolume: HANDLE = NULL;
#[no_mangle]
pub unsafe extern "C" fn OpenVolume(lpszVolumeName: LPCTSTR) -> BOOL {
    let mut RealVolumeName: [TCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    //
    // If they passed in a drive letter (e.g. "A:")
    // then try to open the physical device volume,
    // otherwise we will assume it is a disk image
    // file they are writing to. (not fully supported yet)
    //
    if (_tcslen(lpszVolumeName) == 2) && (*lpszVolumeName.offset(1 as isize) == (b':' as TCHAR)) {
        _tcscpy(core::ptr::addr_of_mut!(RealVolumeName) as *mut TCHAR, b"\\\\.\\\0".as_ptr() as *const TCHAR);
        _tcscat(core::ptr::addr_of_mut!(RealVolumeName) as *mut TCHAR, lpszVolumeName);
    } else {
        _tcscpy(core::ptr::addr_of_mut!(RealVolumeName) as *mut TCHAR, lpszVolumeName);
    }

    _tprintf(b"Opening volume '%s'\n\0".as_ptr() as *const TCHAR, lpszVolumeName);

    hDiskVolume = CreateFile(
        core::ptr::addr_of_mut!(RealVolumeName) as *mut TCHAR as LPCTSTR,
        (GENERIC_READ | GENERIC_WRITE) as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        0 as DWORD,
        core::ptr::null_mut(),
    );

    if hDiskVolume == INVALID_HANDLE_VALUE {
        _tprintf(b"%s:%d: \0".as_ptr() as *const TCHAR, concat!(file!(), "\0").as_ptr(), (line!() as ::core::ffi::c_int));
        _tprintf(b"Failed. Error code %ld.\n\0".as_ptr() as *const TCHAR, GetLastError());
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn CloseVolume() {
    CloseHandle(hDiskVolume);
}
#[no_mangle]
pub unsafe extern "C" fn ReadVolumeSector(SectorNumber: ULONG, SectorBuffer: PVOID) -> BOOL {
    let mut dwNumberOfBytesRead: DWORD = 0;
    let mut dwFilePosition: DWORD = 0;
    let mut bRetVal: BOOL = 0;

    //
    // FIXME: this doesn't seem to handle the situation
    // properly when SectorNumber is bigger than the
    // amount of sectors on the disk. Seems to me that
    // the call to SetFilePointer() should just give an
    // out of bounds error or something but it doesn't.
    //
    dwFilePosition = SetFilePointer(
        hDiskVolume,
        SectorNumber.wrapping_mul(512 as ULONG) as LONG,
        core::ptr::null_mut(),
        FILE_BEGIN as DWORD,
    );
    if dwFilePosition != SectorNumber.wrapping_mul(512 as ULONG) {
        _tprintf(
            b"%s:%d: \0".as_ptr() as *const TCHAR,
            concat!(file!(), "\0").as_ptr(),
            (line!() as ::core::ffi::c_int),
        );
        _tprintf(
            b"SetFilePointer() failed. Error code %ld.\n\0".as_ptr() as *const TCHAR,
            GetLastError(),
        );
        return FALSE as BOOL;
    }

    bRetVal = ReadFile(
        hDiskVolume,
        SectorBuffer,
        512 as DWORD,
        core::ptr::addr_of_mut!(dwNumberOfBytesRead),
        core::ptr::null_mut(),
    );
    if bRetVal == 0 || (dwNumberOfBytesRead != 512 as DWORD) {
        _tprintf(
            b"%s:%d: \0".as_ptr() as *const TCHAR,
            concat!(file!(), "\0").as_ptr(),
            (line!() as ::core::ffi::c_int),
        );
        _tprintf(
            b"ReadFile() failed. Error code %ld.\n\0".as_ptr() as *const TCHAR,
            GetLastError(),
        );
        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn WriteVolumeSector(mut SectorNumber: ULONG, mut SectorBuffer: PVOID) -> BOOL {
    let mut dwNumberOfBytesWritten: DWORD = 0;
    let mut dwFilePosition: DWORD = 0;
    let mut bRetVal: BOOL = 0;
    dwFilePosition = SetFilePointer(
        hDiskVolume,
        SectorNumber.wrapping_mul(512 as ULONG) as LONG,
        core::ptr::null_mut::<LONG>(),
        FILE_BEGIN as DWORD,
    );
    if dwFilePosition != SectorNumber.wrapping_mul(512 as ULONG) {
        _tprintf(
            b"%s:%d: \0".as_ptr() as *const TCHAR,
            concat!(file!(), "\0").as_ptr(),
            (line!() as ::core::ffi::c_int),
        );
        _tprintf(
            b"SetFilePointer() failed. Error code %ld.\n\0".as_ptr() as *const TCHAR,
            GetLastError(),
        );
        return (FALSE) as BOOL;
    }

    bRetVal = WriteFile(
        hDiskVolume,
        SectorBuffer as LPCVOID,
        512 as DWORD,
        core::ptr::addr_of_mut!(dwNumberOfBytesWritten),
        core::ptr::null_mut(),
    );
    if bRetVal == 0 || (dwNumberOfBytesWritten != 512 as DWORD) {
        _tprintf(
            b"%s:%d: \0".as_ptr() as *const TCHAR,
            concat!(file!(), "\0").as_ptr(),
            (line!() as ::core::ffi::c_int),
        );
        _tprintf(
            b"WriteFile() failed. Error code %ld.\n\0".as_ptr() as *const TCHAR,
            GetLastError(),
        );
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}
