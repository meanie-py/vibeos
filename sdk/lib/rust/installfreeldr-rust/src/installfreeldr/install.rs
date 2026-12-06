use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// No file-scope constants, types, or tables. The two prototypes (`BackupBootSector`, `InstallBootSector`) are function declarations, which are emitted with their function bodies, not here.

#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv: *mut *mut i8) -> i32 {
    if argc < 3 {
        _tprintf(b"syntax: install x: [fs_type]\nwhere fs_type is fat or fat32\n\0".as_ptr() as *const TCHAR);
        return -1;
    }

    if OpenVolume(*argv.add(1 as usize)) == 0 {
        return -1;
    }

    BackupBootSector(*argv.add(1 as usize));

    InstallBootSector(*argv.add(2 as usize));

    _tprintf(b"You must now copy freeldr.sys, rosload.exe and freeldr.ini to %s.\n\0".as_ptr() as *const TCHAR, *argv.add(1 as usize));

    CloseVolume();

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn BackupBootSector(lpszVolumeName: LPCTSTR) -> BOOL {
    let mut hBackupFile: HANDLE;
    let mut szFileName: [TCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut Count: ULONG;
    let mut BootSectorBuffer: [BYTE; 512] = [0; 512];
    let mut dwNumberOfBytesWritten: DWORD = 0;
    let mut bRetVal: BOOL;

    //
    // Find the next unused filename and open it
    //
    Count = 0;
    loop {
        //
        // Generate the next filename
        //
        _stprintf(
            core::ptr::addr_of_mut!(szFileName) as *mut TCHAR,
            b"%s\\bootsect.%03ld\0" as *const u8 as *const ::core::ffi::c_char,
            lpszVolumeName,
            Count,
        );

        //
        // Try to create a new file, fail if exists
        //
        hBackupFile = CreateFile(
            core::ptr::addr_of_mut!(szFileName) as *mut TCHAR,
            GENERIC_WRITE,
            0,
            core::ptr::null_mut(),
            CREATE_NEW,
            // The C passes 0 with FILE_ATTRIBUTE_SYSTEM commented out: no attributes.
            0,
            core::ptr::null_mut(),
        );

        //
        // Check to see if it worked
        //
        if hBackupFile != INVALID_HANDLE_VALUE {
            break;
        }

        //
        // Nope, didn't work
        // Check to see if it already existed
        //
        // DIVERGES FROM THE C, which tests `!(GetLastError() != ERROR_ALREADY_EXISTS)`: it
        // gave up on the ONE error this loop exists to step past (bootsect.000 already there,
        // so a second install never backed up to .001) and retried every other error FOREVER
        // (a volume path that cannot hold a file hung the installer; the modrun suite timed out
        // on it, C and Rust alike). The loop's intent is its own comments': next name if this
        // one exists, fail otherwise.
        if GetLastError() != ERROR_ALREADY_EXISTS {
            _tprintf(
                b"%s:%d: \0" as *const u8 as *const ::core::ffi::c_char,
                concat!(file!(), "\0").as_ptr(),
                (line!() as ::core::ffi::c_int),
            );
            _tprintf(
                b"Boot sector backup failed. Error code %ld.\n\0" as *const u8 as *const ::core::ffi::c_char,
                GetLastError(),
            );
            return (FALSE) as BOOL;
        }
        Count = Count.wrapping_add(1);
    }

    //
    // Try to read the boot sector
    //
    if ReadVolumeSector(
        0,
        core::ptr::addr_of_mut!(BootSectorBuffer) as *mut BYTE as PVOID,
    ) == 0
    {
        CloseHandle(hBackupFile);
        return (FALSE) as BOOL;
    }

    //
    // Try to write the boot sector data to the file
    //
    bRetVal = WriteFile(
        hBackupFile,
        core::ptr::addr_of_mut!(BootSectorBuffer) as *mut BYTE as LPCVOID,
        512,
        core::ptr::addr_of_mut!(dwNumberOfBytesWritten),
        core::ptr::null_mut(),
    );
    if bRetVal == 0 || dwNumberOfBytesWritten != 512 {
        CloseHandle(hBackupFile);
        _tprintf(
            b"%s:%d: \0" as *const u8 as *const ::core::ffi::c_char,
            concat!(file!(), "\0").as_ptr(),
            (line!() as ::core::ffi::c_int),
        );
        _tprintf(
            b"WriteFile() failed. Error code %ld.\n\0" as *const u8 as *const ::core::ffi::c_char,
            GetLastError(),
        );
        return (FALSE) as BOOL;
    }

    _tprintf(
        b"Boot sector backed up to file: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(szFileName) as *mut TCHAR,
    );

    CloseHandle(hBackupFile);

    (TRUE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn InstallBootSector(lpszVolumeType: LPCTSTR) -> BOOL {
    let mut BootSectorBuffer: [BYTE; 512] = [0; 512];

    //
    // Read in the old boot sector
    //
    if ((ReadVolumeSector(0, core::ptr::addr_of_mut!(BootSectorBuffer) as *mut BYTE as PVOID)) == 0) {
        return (FALSE) as BOOL;
    }

    if _tcsicmp(lpszVolumeType, b"fat\0".as_ptr() as *const TCHAR) == 0 {
        //
        // Update the BPB in the new boot sector
        //
        memcpy(
            (core::ptr::addr_of_mut!(fat_data) as *mut BYTE).add(3) as *mut core::ffi::c_void,
            (core::ptr::addr_of_mut!(BootSectorBuffer) as *mut BYTE).add(3) as *const core::ffi::c_void,
            59 /*fat BPB length*/,
        );

        //
        // Write out new boot sector
        //
        if ((WriteVolumeSector(0, core::ptr::addr_of_mut!(fat_data) as *mut BYTE as PVOID)) == 0) {
            return (FALSE) as BOOL;
        }
    } else if _tcsicmp(lpszVolumeType, b"fat32\0".as_ptr() as *const TCHAR) == 0 {
        //
        // Update the BPB in the new boot sector
        //
        memcpy(
            (core::ptr::addr_of_mut!(fat32_data) as *mut BYTE).add(3) as *mut core::ffi::c_void,
            (core::ptr::addr_of_mut!(BootSectorBuffer) as *mut BYTE).add(3) as *const core::ffi::c_void,
            87 /*fat32 BPB length*/,
        );

        //
        // Write out new boot sector
        //
        if ((WriteVolumeSector(0, core::ptr::addr_of_mut!(fat32_data) as *mut BYTE as PVOID)) == 0) {
            return (FALSE) as BOOL;
        }

        //
        // Write out new extra sector
        //
        if ((WriteVolumeSector(
            14,
            (core::ptr::addr_of_mut!(fat32_data) as *mut BYTE).add(512) as PVOID,
        )) == 0) {
            return (FALSE) as BOOL;
        }
    } else {
        _tprintf(b"%s:%d: \0".as_ptr() as *const TCHAR, concat!(file!(), "\0").as_ptr(), (line!() as ::core::ffi::c_int));
        _tprintf(b"File system type %s unknown.\n\0".as_ptr() as *const TCHAR, lpszVolumeType);
        return (FALSE) as BOOL;
    }

    _tprintf(b"%s boot sector installed.\n\0".as_ptr() as *const TCHAR, lpszVolumeType);

    return (TRUE) as BOOL;
}
