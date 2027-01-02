use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
unsafe extern "C" fn myprintf_v(format: *const i8, ap_list: *mut ::core::ffi::c_void) -> i32 {
    let mut va: va_list;
    let mut tmp: [i8; 8192] = [0; 8192];
    let mut w: DWORD = 0;
    let mut len: i32;

    va = *(ap_list as *mut va_list);
    len = vsnprintf(
        addr_of_mut!(tmp) as *mut i8,
        core::mem::size_of::<[i8; 8192]>(),
        format,
        va,
    );
    if len > 0 {
        WriteFile(
            GetStdHandle(STD_ERROR_HANDLE),
            addr_of_mut!(tmp) as LPCVOID,
            len as DWORD,
            addr_of_mut!(w),
            core::ptr::null_mut(),
        );
    }
    return w as i32;
}



/// What `set_outfile` finds out: the name of the only file in the cabinet, empty if it can't be used.
struct Original {
    name: [i8; MAX_PATH as usize],
    files: u32,
}

unsafe extern "system" fn set_outfile(
    context: PVOID,
    notification: UINT,
    param1: UINT_PTR,
    _param2: UINT_PTR,
) -> UINT {
    if notification != SPFILENOTIFY_FILEINCABINET as UINT {
        return NO_ERROR as UINT;
    }
    let info = param1 as *const FILE_IN_CABINET_INFO_A;
    let original = &mut *(context as *mut Original);
    original.files += 1;
    original.name[0] = 0;
    if original.files > 1 {
        SetLastError(ERROR_NOT_SUPPORTED as DWORD);
        return FILEOP_ABORT as UINT;
    }
    let mut wide = [0u16; MAX_PATH as usize];
    let mut path = [0u16; MAX_PATH as usize];
    let length = MultiByteToWideChar(
        CP_ACP,
        0,
        (*info).NameInCabinet,
        -1,
        wide.as_mut_ptr(),
        MAX_PATH as i32,
    );
    if length > 0 {
        if let Some(end) = unpack_rust::below(&wide[..length as usize - 1], &mut path) {
            // The file goes beside the cabinet, whatever folder the cabinet names.
            let name = path[..end]
                .iter()
                .rposition(|&c| c == b'\\' as u16)
                .map_or(0, |separator| separator + 1);
            WideCharToMultiByte(
                CP_ACP,
                0,
                path[name..].as_ptr(),
                -1,
                original.name.as_mut_ptr(),
                MAX_PATH as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
        }
    }
    FILEOP_SKIP as UINT
}

/// What `extract_callback` works with.
struct Target {
    name: LPCSTR,
    /// How many files of the cabinet were written to it.
    files: u32,
}

unsafe extern "system" fn extract_callback(
    context: PVOID,
    notification: UINT,
    param1: UINT_PTR,
    param2: UINT_PTR,
) -> UINT {
    let info: *mut FILE_IN_CABINET_INFO_A = param1 as *mut FILE_IN_CABINET_INFO_A;

    match notification {
        SPFILENOTIFY_FILEINCABINET => {
            let target = &mut *(context as *mut Target);
            target.files += 1;

            strcpy(
                core::ptr::addr_of_mut!((*info).FullTargetName) as *mut i8,
                target.name as *const i8,
            );
            return FILEOP_DOIT as UINT;
        }
        _ => return NO_ERROR as UINT,
    }
}

unsafe extern "C" fn option_equal(str1: LPCSTR, str2: LPCSTR) -> BOOL {
    if *str1.offset(0 as isize) as i32 != '/' as i32
        && *str1.offset(0 as isize) as i32 != '-' as i32
    {
        return (FALSE) as BOOL;
    }
    return (lstrcmpA(str1.offset(1 as isize), str2) == 0) as BOOL;
}

/// Expands `infile` to the temporary file. `outfile` is the name for the messages. Returns the exit code.
unsafe fn expand_to(
    pending: &unpack_rust::Pending,
    comp: u32,
    infile: &mut [i8; MAX_PATH as usize],
    outfile: &mut [i8; MAX_PATH as usize],
    program: *const i8,
) -> i32 {
    let mut temporary = [0i8; MAX_PATH as usize];
    if WideCharToMultiByte(
        CP_ACP,
        0,
        pending.path().as_ptr(),
        -1,
        temporary.as_mut_ptr(),
        MAX_PATH as i32,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) == 0
    {
        myprintf(
            b"%s: can't open output file %s\n\0".as_ptr() as *const i8,
            program,
            outfile.as_mut_ptr(),
        );
        return 1;
    }
    match comp {
        FILE_COMPRESSION_MSZIP => {
            let mut target = Target {
                name: temporary.as_ptr(),
                files: 0,
            };
            if SetupIterateCabinetA(
                infile.as_mut_ptr(),
                0,
                Some(extract_callback),
                (&raw mut target).cast(),
            ) == 0
                || target.files == 0
            {
                myprintf(
                    b"%s: cabinet extraction failed\n\0".as_ptr() as *const i8,
                    program,
                );
                return 1;
            }
        }
        FILE_COMPRESSION_WINLZA => {
            let mut hin: i32 = 0;
            let mut hout: i32 = 0;
            let mut ofin: OFSTRUCT = core::mem::zeroed();
            let mut ofout: OFSTRUCT = core::mem::zeroed();
            let mut error: i32 = 0;

            hin = LZOpenFileA(
                infile.as_mut_ptr(),
                core::ptr::addr_of_mut!(ofin),
                (OF_READ) as WORD,
            );
            if hin < 0 {
                myprintf(
                    b"%s: can't open input file %s\n\0".as_ptr() as *const i8,
                    program,
                    infile.as_mut_ptr(),
                );
                return 1;
            }
            hout = LZOpenFileA(
                temporary.as_mut_ptr(),
                core::ptr::addr_of_mut!(ofout),
                (OF_CREATE | OF_WRITE) as WORD,
            );
            if hout < 0 {
                LZClose(hin);
                myprintf(
                    b"%s: can't open output file %s\n\0".as_ptr() as *const i8,
                    program,
                    outfile.as_mut_ptr(),
                );
                return 1;
            }
            error = LZCopy(hin, hout);

            LZClose(hin);
            LZClose(hout);

            if error < 0 {
                myprintf(
                    b"%s: LZCopy failed, error is %d\n\0".as_ptr() as *const i8,
                    program,
                    error,
                );
                return 1;
            }
        }
        _ => {
            if CopyFileA(infile.as_mut_ptr(), temporary.as_mut_ptr(), (FALSE) as BOOL) == 0 {
                myprintf(b"%s: CopyFileA failed\n\0".as_ptr() as *const i8, program);
                return 1;
            }
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut ret: i32 = 0;
    let mut infile: [i8; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut outfile: [i8; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut actual_name: [i8; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut outfile_basename: [i8; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut basename_index: *mut i8 = core::ptr::null_mut();
    let mut comp: u32 = 0;

    if argc < 3 {
        myprintf(b"Usage:\n\0".as_ptr() as *const i8);
        myprintf(b"\t%s infile outfile\n\0".as_ptr() as *const i8, *argv.offset(0));
        myprintf(b"\t%s /r infile\n\0".as_ptr() as *const i8, *argv.offset(0));
        return 1;
    }

    if argc == 3
        && (option_equal(*argv.offset(1), b"R\0".as_ptr() as *const i8) != 0
            || option_equal(*argv.offset(1), b"r\0".as_ptr() as *const i8) != 0)
    {
        GetFullPathNameA(
            *argv.offset(2),
            core::mem::size_of::<[i8; (MAX_PATH) as _]>() as u32,
            infile.as_mut_ptr(),
            core::ptr::null_mut(),
        );
    } else {
        GetFullPathNameA(
            *argv.offset(1),
            core::mem::size_of::<[i8; (MAX_PATH) as _]>() as u32,
            infile.as_mut_ptr(),
            core::ptr::null_mut(),
        );
    }

    if SetupGetFileCompressionInfoExA(
        infile.as_mut_ptr(),
        actual_name.as_mut_ptr(),
        core::mem::size_of::<[i8; (MAX_PATH) as _]>() as u32,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(comp),
    ) == 0
    {
        myprintf(
            b"%s: can't open input file %s\n\0".as_ptr() as *const i8,
            *argv.offset(0),
            infile.as_mut_ptr(),
        );
        return 1;
    }

    if argc == 3
        && (option_equal(*argv.offset(1), b"R\0".as_ptr() as *const i8) != 0
            || option_equal(*argv.offset(1), b"r\0".as_ptr() as *const i8) != 0)
    {
        match comp {
            FILE_COMPRESSION_MSZIP => {
                let mut original = Original {
                    name: [0; MAX_PATH as usize],
                    files: 0,
                };
                if SetupIterateCabinetA(
                    infile.as_mut_ptr(),
                    0,
                    Some(set_outfile),
                    (&raw mut original).cast(),
                ) == 0
                    || original.name[0] == 0
                {
                    myprintf(
                        b"%s: can't determine original name\n\0".as_ptr() as *const i8,
                        *argv.offset(0),
                    );
                    return 1;
                }
                outfile_basename = original.name;
                GetFullPathNameA(
                    infile.as_mut_ptr(),
                    core::mem::size_of::<[i8; (MAX_PATH) as _]>() as u32,
                    outfile.as_mut_ptr(),
                    core::ptr::addr_of_mut!(basename_index),
                );
                *basename_index = 0;
                let length = |text: &[i8]| text.iter().position(|&c| c == 0).unwrap_or(text.len());
                if length(&outfile) + length(&outfile_basename) >= MAX_PATH as usize {
                    myprintf(
                        b"%s: the path is too long\n\0".as_ptr() as *const i8,
                        *argv.offset(0),
                    );
                    return 1;
                }
                strcat(outfile.as_mut_ptr(), outfile_basename.as_mut_ptr());
            }
            FILE_COMPRESSION_WINLZA => {
                GetExpandedNameA(infile.as_mut_ptr(), outfile_basename.as_mut_ptr());
            }
            _ => {
                myprintf(
                    b"%s: can't determine original\n\0".as_ptr() as *const i8,
                    *argv.offset(0),
                );
                return 1;
            }
        }
    } else {
        GetFullPathNameA(
            *argv.offset(2),
            core::mem::size_of::<[i8; (MAX_PATH) as _]>() as u32,
            outfile.as_mut_ptr(),
            core::ptr::null_mut(),
        );
    }

    if lstrcmpiA(infile.as_mut_ptr(), outfile.as_mut_ptr()) == 0 {
        myprintf(
            b"%s: can't expand file to itself\n\0".as_ptr() as *const i8,
            *argv.offset(0),
        );
        return 1;
    }

    // The file gets its name once it's complete; one that it replaces stays until then.
    let mut target = [0u16; MAX_PATH as usize];
    MultiByteToWideChar(
        CP_ACP,
        0,
        outfile.as_ptr(),
        -1,
        target.as_mut_ptr(),
        MAX_PATH as i32,
    );
    let pending = match unpack_rust::Pending::new(target.as_ptr()) {
        Ok(pending) => pending,
        Err(error) => {
            myprintf(
                b"%s: can't open output file %s, error is %d\n\0".as_ptr() as *const i8,
                *argv.offset(0),
                outfile.as_mut_ptr(),
                error,
            );
            return 1;
        }
    };
    ret = expand_to(&pending, comp, &mut infile, &mut outfile, *argv.offset(0));
    if ret != 0 {
        pending.discard();
        return ret;
    }
    if let Err(error) = pending.finish(target.as_ptr()) {
        myprintf(
            b"%s: can't write %s, error is %d\n\0".as_ptr() as *const i8,
            *argv.offset(0),
            outfile.as_mut_ptr(),
            error,
        );
        return 1;
    }
    return ret;
}
