// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut MMIOList: *mut WINE_MMIO = ::core::ptr::null::<WINE_MMIO>() as *mut WINE_MMIO;

static mut defaultProcs: [IOProcList; 2] = [
        IOProcList {
            pNext: unsafe {
                (&raw mut defaultProcs as *mut IOProcList).offset(1 as ::core::ffi::c_int as isize)
            },
            fourCC: FOURCC_DOS,
            pIOProc: unsafe {
                ::core::mem::transmute::<
                    Option<unsafe extern "system" fn(LPMMIOINFO, UINT, LPARAM, LPARAM) -> LRESULT>,
                    LPMMIOPROC,
                >(Some(mmioDosIOProc))
            },
            is_unicode: (FALSE as i32),
            count: 0 as ::core::ffi::c_int,
        },
        IOProcList {
            pNext: ::core::ptr::null_mut::<IOProcList>(),
            fourCC: FOURCC_MEM,
            pIOProc: unsafe {
                ::core::mem::transmute::<
                    Option<unsafe extern "system" fn(LPMMIOINFO, UINT, LPARAM, LPARAM) -> LRESULT>,
                    LPMMIOPROC,
                >(Some(mmioMemIOProc))
            },
            is_unicode: (FALSE as i32),
            count: 0 as ::core::ffi::c_int,
        },
    ];

static mut pIOProcListAnchor: *mut IOProcList = unsafe {
    (&raw mut defaultProcs as *mut IOProcList).offset(0 as ::core::ffi::c_int as isize)
};
#[cfg(target_arch = "x86")]
unsafe extern "system" fn mmioDosIOProc(
    lpmmioinfo: LPMMIOINFO,
    uMessage: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    let mut ret: LRESULT = (MMSYSERR_NOERROR) as LRESULT;
    TRACE!(b"(%p, %X, 0x%lx, 0x%lx);\n\0".as_ptr() as PCHAR, lpmmioinfo, uMessage as ::core::ffi::c_uint, lParam1 as ::core::ffi::c_long, lParam2 as ::core::ffi::c_long);

    match uMessage {
        MMIOM_OPEN => {
            let szFileName: LPCSTR = lParam1 as LPCSTR;

            if ((*lpmmioinfo).dwFlags & MMIO_GETTEMP) != 0 {
                FIXME!(b"MMIO_GETTEMP not implemented\n\0".as_ptr() as PCHAR);
                return (MMIOERR_CANNOTOPEN) as LRESULT;
            }

            if !szFileName.is_null() {
                let mut ofs: OFSTRUCT = core::mem::zeroed::<OFSTRUCT>();
                (*lpmmioinfo).adwInfo[0] = OpenFile(
                    szFileName,
                    &mut ofs,
                    ((*lpmmioinfo).dwFlags & 0xFFFF) as UINT,
                ) as DWORD;
            }

            if (*lpmmioinfo).adwInfo[0] == HFILE_ERROR as DWORD {
                ret = (MMIOERR_CANNOTOPEN) as LRESULT;
            }
        }

        MMIOM_CLOSE => {
            if (lParam1 & MMIO_FHOPEN as LPARAM) == 0 {
                _lclose((*lpmmioinfo).adwInfo[0] as HFILE);
            }
        }

        MMIOM_READ => {
            ret = _lread(
                (*lpmmioinfo).adwInfo[0] as HFILE,
                lParam1 as HPSTR as LPVOID,
                lParam2 as LONG as UINT,
            ) as LRESULT;
            if ret != (-1) as LRESULT {
                (*lpmmioinfo).lDiskOffset =
                    ((*lpmmioinfo).lDiskOffset as LRESULT + ret) as LONG;
            }
        }

        MMIOM_WRITE | MMIOM_WRITEFLUSH => {
            ret = _hwrite(
                (*lpmmioinfo).adwInfo[0] as HFILE,
                lParam1 as HPSTR as LPCCH,
                lParam2 as LONG as core::ffi::c_long,
            ) as LRESULT;
            if ret != (-1) as LRESULT {
                (*lpmmioinfo).lDiskOffset =
                    ((*lpmmioinfo).lDiskOffset as LRESULT + ret) as LONG;
            }
        }

        MMIOM_SEEK => {
            ret = _llseek(
                (*lpmmioinfo).adwInfo[0] as HFILE,
                lParam1 as LONG,
                lParam2 as LONG,
            ) as LRESULT;
            if ret != (-1) as LRESULT {
                (*lpmmioinfo).lDiskOffset = ret as LONG;
            }
            return ret;
        }

        MMIOM_RENAME => {
            if MoveFileA(lParam1 as LPCSTR, lParam2 as LPCSTR) == 0 {
                ret = (MMIOERR_FILENOTFOUND) as LRESULT;
            }
        }

        _ => {
            FIXME!(b"unexpected message %u\n\0".as_ptr() as PCHAR, uMessage as ::core::ffi::c_uint);
            return 0;
        }
    }

    ret
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn mmioDosIOProc(
    lpmmioinfo: LPMMIOINFO,
    uMessage: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    let mut ret: LRESULT = (MMSYSERR_NOERROR) as LRESULT;
    TRACE!(b"(%p, %X, 0x%lx, 0x%lx);\n\0".as_ptr() as PCHAR, lpmmioinfo, uMessage as ::core::ffi::c_uint, lParam1 as ::core::ffi::c_long, lParam2 as ::core::ffi::c_long);

    match uMessage {
        MMIOM_OPEN => {
            let szFileName: LPCSTR = lParam1 as LPCSTR;

            if ((*lpmmioinfo).dwFlags & MMIO_GETTEMP) != 0 {
                FIXME!(b"MMIO_GETTEMP not implemented\n\0".as_ptr() as PCHAR);
                return (MMIOERR_CANNOTOPEN) as LRESULT;
            }

            if !szFileName.is_null() {
                let mut ofs: OFSTRUCT = core::mem::zeroed::<OFSTRUCT>();
                (*lpmmioinfo).adwInfo[0] = OpenFile(
                    szFileName,
                    &mut ofs,
                    ((*lpmmioinfo).dwFlags & 0xFFFF) as UINT,
                ) as DWORD;
            }

            if (*lpmmioinfo).adwInfo[0] == HFILE_ERROR as DWORD {
                ret = (MMIOERR_CANNOTOPEN) as LRESULT;
            }
        }

        MMIOM_CLOSE => {
            if (lParam1 & MMIO_FHOPEN as LPARAM) == 0 {
                _lclose((*lpmmioinfo).adwInfo[0] as HFILE);
            }
        }

        MMIOM_READ => {
            ret = _lread(
                (*lpmmioinfo).adwInfo[0] as HFILE,
                lParam1 as HPSTR as LPVOID,
                lParam2 as LONG as UINT,
            ) as LRESULT;
            if ret != (-1) as LRESULT {
                (*lpmmioinfo).lDiskOffset =
                    ((*lpmmioinfo).lDiskOffset as LRESULT + ret) as LONG;
            }
        }

        MMIOM_WRITE | MMIOM_WRITEFLUSH => {
            ret = _hwrite(
                (*lpmmioinfo).adwInfo[0] as HFILE,
                lParam1 as HPSTR as LPCCH,
                lParam2 as LONG as core::ffi::c_long,
            ) as LRESULT;
            if ret != (-1) as LRESULT {
                (*lpmmioinfo).lDiskOffset =
                    ((*lpmmioinfo).lDiskOffset as LRESULT + ret) as LONG;
            }
        }

        MMIOM_SEEK => {
            ret = _llseek(
                (*lpmmioinfo).adwInfo[0] as HFILE,
                lParam1 as LONG,
                lParam2 as LONG,
            ) as LRESULT;
            if ret != (-1) as LRESULT {
                (*lpmmioinfo).lDiskOffset = ret as LONG;
            }
            return ret;
        }

        MMIOM_RENAME => {
            if MoveFileA(lParam1 as LPCSTR, lParam2 as LPCSTR) == 0 {
                ret = (MMIOERR_FILENOTFOUND) as LRESULT;
            }
        }

        _ => {
            FIXME!(b"unexpected message %u\n\0".as_ptr() as PCHAR, uMessage as ::core::ffi::c_uint);
            return 0;
        }
    }

    ret
}
#[cfg(target_arch = "x86")]
unsafe extern "system" fn mmioMemIOProc(
    lpmmioinfo: LPMMIOINFO,
    uMessage: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    WINE_TRACE!("(%p,0x%04x,0x%08lx,0x%08lx)\n", lpmmioinfo, uMessage, lParam1, lParam2);

    match uMessage {
        MMIOM_OPEN => {
            if (*lpmmioinfo).dwFlags & (MMIO_CREATE as DWORD) == 0 {
                (*lpmmioinfo).pchEndRead = (*lpmmioinfo).pchEndWrite;
            }
            (*lpmmioinfo).adwInfo[0 as usize] = HFILE_ERROR as DWORD;
            return 0 as LRESULT;
        }
        MMIOM_CLOSE => {
            return 0 as LRESULT;
        }
        MMIOM_READ => {
            WINE_FIXME!("MMIOM_READ on memory files should not occur, buffer may be lost!\n");
            return 0 as LRESULT;
        }
        MMIOM_WRITE | MMIOM_WRITEFLUSH => {
            WINE_FIXME!("MMIOM_WRITE on memory files should not occur, buffer may be lost!\n");
            return 0 as LRESULT;
        }
        MMIOM_SEEK => {
            WINE_FIXME!("MMIOM_SEEK on memory files should not occur, buffer may be lost!\n");
            return -(1 as LRESULT);
        }
        _ => {
            WINE_FIXME!("unexpected message %u\n", uMessage);
            return 0 as LRESULT;
        }
    }
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "system" fn mmioMemIOProc(
    lpmmioinfo: LPMMIOINFO,
    uMessage: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    WINE_TRACE!("(%p,0x%04x,0x%08lx,0x%08lx)\n", lpmmioinfo, uMessage, lParam1, lParam2);

    match uMessage {
        MMIOM_OPEN => {
            if (*lpmmioinfo).dwFlags & (MMIO_CREATE as DWORD) == 0 {
                (*lpmmioinfo).pchEndRead = (*lpmmioinfo).pchEndWrite;
            }
            (*lpmmioinfo).adwInfo[0 as usize] = HFILE_ERROR as DWORD;
            return 0 as LRESULT;
        }
        MMIOM_CLOSE => {
            return 0 as LRESULT;
        }
        MMIOM_READ => {
            WINE_FIXME!("MMIOM_READ on memory files should not occur, buffer may be lost!\n");
            return 0 as LRESULT;
        }
        MMIOM_WRITE | MMIOM_WRITEFLUSH => {
            WINE_FIXME!("MMIOM_WRITE on memory files should not occur, buffer may be lost!\n");
            return 0 as LRESULT;
        }
        MMIOM_SEEK => {
            WINE_FIXME!("MMIOM_SEEK on memory files should not occur, buffer may be lost!\n");
            return -(1 as LRESULT);
        }
        _ => {
            WINE_FIXME!("unexpected message %u\n", uMessage);
            return 0 as LRESULT;
        }
    }
}
unsafe extern "C" fn MMIO_FindProcNode(fccIOProc: FOURCC) -> *mut IOProcList {
    let mut pListNode: *mut IOProcList = pIOProcListAnchor;
    while !pListNode.is_null() {
        if (*pListNode).fourCC == fccIOProc {
            return pListNode;
        }
        pListNode = (*pListNode).pNext;
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn MMIO_InstallIOProc(
    mut fccIOProc: FOURCC,
    mut pIOProc: LPMMIOPROC,
    mut dwFlags: DWORD,
    mut is_unicode: BOOL,
) -> LPMMIOPROC {
    let mut lpProc: LPMMIOPROC = None;
    let mut pListNode: *mut IOProcList = core::ptr::null_mut::<IOProcList>();
    let mut ppListNode: *mut *mut IOProcList = core::ptr::null_mut::<*mut IOProcList>();
    WINE_TRACE!("(%08x, %p, %08X, %s)\n", fccIOProc, pIOProc, dwFlags, if is_unicode != 0 { b"unicode\0" as *const u8 as *const ::core::ffi::c_char } else { b"ansi\0" as *const u8 as *const ::core::ffi::c_char });
    if dwFlags & MMIO_GLOBALPROC as DWORD != 0 {
        WINE_FIXME!("Global procedures not implemented\n");
    }
    match dwFlags & (MMIO_INSTALLPROC | MMIO_REMOVEPROC | MMIO_FINDPROC) as DWORD {
        MMIO_INSTALLPROC => {
            pListNode = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ::core::mem::size_of::<IOProcList>() as SIZE_T,
            ) as *mut IOProcList;
            if !pListNode.is_null() {
                (*pListNode).fourCC = fccIOProc;
                (*pListNode).pIOProc = pIOProc;
                (*pListNode).is_unicode = is_unicode;
                (*pListNode).count = 0 as ::core::ffi::c_int;
                (*pListNode).pNext = pIOProcListAnchor;
                pIOProcListAnchor = pListNode;
                lpProc = pIOProc;
            }
        }
        MMIO_REMOVEPROC => 'removeproc: {
            ppListNode = &raw mut pIOProcListAnchor;
            while !(*ppListNode).is_null()
                && (if fccIOProc != 0 as FOURCC {
                    ((**ppListNode).fourCC != fccIOProc) as ::core::ffi::c_int
                } else {
                    ((**ppListNode).pIOProc != pIOProc) as ::core::ffi::c_int
                }) != 0
            {
                ppListNode = &raw mut (**ppListNode).pNext;
            }
            if !(*ppListNode).is_null() {
                if (**ppListNode).count != 0 {
                    WINE_ERR!("Cannot remove a mmIOProc while in use\n");
                    break 'removeproc;
                } else if *ppListNode >= &raw mut defaultProcs as *mut IOProcList
                    && *ppListNode
                        < (&raw mut defaultProcs as *mut IOProcList).offset(
                            (::core::mem::size_of::<[IOProcList; 2]>()
                                / ::core::mem::size_of::<IOProcList>())
                                as isize,
                        )
                {
                    WINE_WARN!("Tried to remove built-in mmio proc. Skipping\n");
                } else {
                    let mut ptmpNode: *mut IOProcList = *ppListNode;
                    lpProc = (**ppListNode).pIOProc;
                    *ppListNode = (**ppListNode).pNext;
                    HeapFree(
                        GetProcessHeap(),
                        0 as DWORD,
                        ptmpNode as PVOID,
                    );
                }
            }
        }
        MMIO_FINDPROC => {
            pListNode = MMIO_FindProcNode(fccIOProc);
            if !pListNode.is_null() {
                lpProc = (*pListNode).pIOProc;
            }
        }
        _ => {}
    }
    return lpProc;
}
unsafe extern "C" fn send_message(
    ioProc: *mut IOProcList,
    mmioinfo: LPMMIOINFO,
    wMsg: DWORD,
    lParam1: LPARAM,
    lParam2: LPARAM,
    is_unicode: BOOL,
) -> LRESULT {
    let mut result: LRESULT = MMSYSERR_ERROR as LRESULT;
    let mut lp1: LPARAM = lParam1;
    let mut lp2: LPARAM = lParam2;
    if ioProc.is_null() {
        WINE_ERR!("ioProc NULL\n");
        return MMSYSERR_INVALPARAM as LRESULT;
    }
    if (*ioProc).is_unicode != is_unicode {
        // map (lParam1, lParam2) into (lp1, lp2) 32 A<=>W
        FIXME!(b"NIY 32 A<=>W mapping\n\0".as_ptr() as PCHAR);
    }
    result = (*ioProc).pIOProc.unwrap_unchecked()(
        mmioinfo as LPSTR,
        wMsg as UINT,
        lp1,
        lp2,
    );
    return result;
}
unsafe extern "C" fn MMIO_ParseExtA(szFileName: LPCSTR) -> FOURCC {
    let mut ret: FOURCC = 0;
    let mut extEnd: LPCSTR;
    let mut extStart: LPCSTR;
    let mut ext: [CHAR; 5] = [0; 5];

    if szFileName.is_null() {
        return ret;
    }

    extEnd = strrchr(szFileName as *const CHAR, '+' as ::core::ffi::c_int) as LPCSTR;

    if extEnd.is_null() {
        return ret;
    } else {
        extStart = extEnd.offset(-1);
        while extStart >= szFileName && *extStart != '.' as CHAR {
            extStart = extStart.offset(-1);
        }
        if extStart < szFileName {
            ERR!(
                b"No extension in szFileName: %s\n\0".as_ptr() as PCHAR,
                debugstr_a(szFileName),
            );
            return ret;
        }
    }

    if extEnd.offset_from(extStart) - 1 > 4 {
        WARN!(b"Extension length > 4\n\0".as_ptr() as PCHAR);
    }

    lstrcpynA(
        ext.as_mut_ptr(),
        extStart.offset(1),
        min(
            extEnd.offset_from(extStart) as ::core::ffi::c_int,
            5,
        ),
    );

    ret = mmioStringToFOURCCA(ext.as_ptr() as LPCSTR, MMIO_TOUPPER);

    return ret;
}
unsafe extern "C" fn MMIO_Get(h: HMMIO) -> LPWINE_MMIO {
    let mut wm: LPWINE_MMIO = core::ptr::null_mut();
    EnterCriticalSection(&raw mut WINMM_cs);
    wm = MMIOList as LPWINE_MMIO;
    while !wm.is_null() {
        if (*wm).info.hmmio == h {
            break;
        }
        wm = (*wm).lpNext as LPWINE_MMIO;
    }
    LeaveCriticalSection(&raw mut WINMM_cs);
    wm
}
unsafe extern "C" fn MMIO_Create() -> LPWINE_MMIO {
    static mut MMIO_counter: WORD = 0;
    let mut wm: LPWINE_MMIO;
    wm = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY as DWORD, ::core::mem::size_of::<WINE_MMIO>() as SIZE_T) as LPWINE_MMIO;
    if !wm.is_null() {
        EnterCriticalSection(&raw mut WINMM_cs);
        loop {
            MMIO_counter = MMIO_counter.wrapping_add(1);
            if !(MMIO_counter == 0 || !MMIO_Get(MMIO_counter as ULONG_PTR as HMMIO).is_null()) {
                break;
            }
        }
        (*wm).info.hmmio = MMIO_counter as ULONG_PTR as HMMIO;
        (*wm).lpNext = MMIOList;
        MMIOList = wm;
        LeaveCriticalSection(&raw mut WINMM_cs);
    }
    wm
}
unsafe extern "C" fn MMIO_Destroy(mut wm: LPWINE_MMIO) -> BOOL {
    let mut m: *mut LPWINE_MMIO = &raw mut MMIOList as *mut LPWINE_MMIO;
    EnterCriticalSection(&raw mut WINMM_cs);
    while !(*m).is_null() && *m != wm {
        m = &raw mut (**m).lpNext;
    }
    if !(*m).is_null() {
        *m = (**m).lpNext;
        HeapFree(GetProcessHeap(), 0 as DWORD, wm as PVOID);
        wm = core::ptr::null_mut();
    }
    LeaveCriticalSection(&raw mut WINMM_cs);
    return if !wm.is_null() { (FALSE as i32) } else { (TRUE as i32) };
}
unsafe extern "C" fn MMIO_Flush(wm: *mut WINE_MMIO, uFlags: UINT) -> MMRESULT {
    if (*wm).info.cchBuffer != 0 && (*wm).info.fccIOProc != FOURCC_MEM {
        if ((*wm).info.dwFlags & (MMIO_DIRTY as DWORD)) != 0 {
            send_message(
                (*wm).ioProc,
                &raw mut (*wm).info,
                MMIOM_SEEK as DWORD,
                (*wm).info.lBufOffset as LPARAM,
                SEEK_SET as LPARAM,
                (FALSE) as BOOL,
            );
            send_message(
                (*wm).ioProc,
                &raw mut (*wm).info,
                MMIOM_WRITE as DWORD,
                (*wm).info.pchBuffer as LPARAM,
                (*wm).info.pchNext.offset_from((*wm).info.pchBuffer) as LPARAM,
                (FALSE) as BOOL,
            );
        }
        if (uFlags & (MMIO_EMPTYBUF as UINT)) != 0 {
            (*wm).info.pchEndRead = (*wm).info.pchBuffer;
            (*wm).info.pchNext = (*wm).info.pchEndRead;
        }
    }
    (*wm).info.dwFlags &= !(MMIO_DIRTY as DWORD);

    return MMSYSERR_NOERROR as MMRESULT;
}
unsafe extern "C" fn MMIO_GrabNextBuffer(wm: LPWINE_MMIO, for_read: core::ffi::c_int) -> LONG {
    let mut size: LONG = (*wm).info.cchBuffer;

    (*wm).info.lBufOffset = (*wm).info.lDiskOffset;
    (*wm).info.pchNext = (*wm).info.pchBuffer;
    (*wm).info.pchEndRead = (*wm).info.pchBuffer;
    (*wm).info.pchEndWrite = (*wm).info.pchBuffer.offset((*wm).info.cchBuffer as isize);

    (*wm).set_bBufferLoaded((TRUE) as _);
    if for_read != 0 {
        size = send_message(
            (*wm).ioProc,
            core::ptr::addr_of_mut!((*wm).info),
            MMIOM_READ,
            (*wm).info.pchBuffer as LPARAM,
            size as LPARAM,
            (FALSE) as BOOL,
        ) as LONG;
        if size > 0 {
            (*wm).info.pchEndRead = (*wm).info.pchEndRead.offset(size as isize);
        } else {
            (*wm).set_bBufferLoaded((FALSE) as _);
        }
    }

    size
}
unsafe extern "C" fn MMIO_SetBuffer(wm: *mut WINE_MMIO, pchBuffer: *mut core::ffi::c_void, cchBuffer: LONG, uFlags: UINT) -> MMRESULT {
    if cchBuffer > 0xFFFF {
        WARN!(b"Untested handling of huge mmio buffers (%d >= 64k)\n\0".as_ptr() as PCHAR, cchBuffer);
    }

    if MMIO_Flush(wm, 0) != MMSYSERR_NOERROR {
        return MMIOERR_CANNOTWRITE;
    }

    if ((*wm).info.dwFlags & MMIO_ALLOCBUF) != 0 {
        HeapFree(GetProcessHeap(), 0, (*wm).info.pchBuffer as PVOID);
        (*wm).info.pchBuffer = core::ptr::null_mut();
        (*wm).info.dwFlags &= !MMIO_ALLOCBUF;
    }

    if !pchBuffer.is_null() {
        (*wm).info.pchBuffer = pchBuffer as HPSTR;
    } else if cchBuffer != 0 {
        (*wm).info.pchBuffer = HeapAlloc(GetProcessHeap(), 0, cchBuffer as SIZE_T) as HPSTR;
        if (*wm).info.pchBuffer.is_null() {
            return MMIOERR_OUTOFMEMORY;
        }
        (*wm).info.dwFlags |= MMIO_ALLOCBUF;
    } else {
        (*wm).info.pchBuffer = core::ptr::null_mut();
    }

    (*wm).info.cchBuffer = cchBuffer;
    (*wm).info.pchNext = (*wm).info.pchBuffer;
    (*wm).info.pchEndRead = (*wm).info.pchBuffer;
    (*wm).info.pchEndWrite = (*wm).info.pchBuffer.offset(cchBuffer as isize);
    (*wm).info.lBufOffset = (*wm).info.lDiskOffset;
    (*wm).set_bBufferLoaded((FALSE) as _);

    MMSYSERR_NOERROR
}
unsafe extern "C" fn MMIO_Open(mut szFileName: LPSTR, mut refmminfo: *mut MMIOINFO, mut dwOpenFlags: DWORD, mut is_unicode: BOOL) -> HMMIO {
    let mut wm: LPWINE_MMIO = core::ptr::null_mut();
    let mut mmioinfo: MMIOINFO = core::mem::zeroed();

    if refmminfo.is_null() {
        refmminfo = &raw mut mmioinfo;
        mmioinfo.fccIOProc = 0;
        mmioinfo.pIOProc = None;
        mmioinfo.pchBuffer = core::ptr::null_mut();
        mmioinfo.cchBuffer = 0;
        is_unicode = (FALSE as i32);
    }

    if (dwOpenFlags & (MMIO_PARSE as DWORD | MMIO_EXIST as DWORD)) != 0 {
        let mut buffer: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

        if szFileName.is_null() {
            return FALSE as HMMIO;
        }
        if (GetFullPathNameA(
            szFileName as LPCSTR,
            core::mem::size_of_val(&buffer) as DWORD,
            buffer.as_mut_ptr() as LPSTR,
            core::ptr::null_mut(),
        ) as usize) >= core::mem::size_of_val(&buffer) {
            return FALSE as HMMIO;
        }
        if ((dwOpenFlags & MMIO_EXIST as DWORD) != 0)
            && (GetFileAttributesA(buffer.as_ptr() as LPCSTR) == INVALID_FILE_ATTRIBUTES as DWORD)
        {
            return FALSE as HMMIO;
        }
        strcpy(szFileName, buffer.as_mut_ptr());
        return TRUE as HMMIO;
    }

    wm = MMIO_Create();
    if wm.is_null() {
        return 0 as HMMIO;
    }

    'error2: {
        'error1: {
            if (*refmminfo).fccIOProc == 0 as FOURCC && core::ptr::read_unaligned(&raw const (*refmminfo).pIOProc).is_none() {
                (*wm).info.fccIOProc = MMIO_ParseExtA(szFileName as LPCSTR);
                if (*wm).info.fccIOProc == 0 as FOURCC {
                    (*wm).info.fccIOProc = FOURCC_DOS as FOURCC;
                }
                (*wm).ioProc = MMIO_FindProcNode((*wm).info.fccIOProc);
                if (*wm).ioProc.is_null() {
                    (*wm).info.fccIOProc = FOURCC_DOS as FOURCC;
                    (*wm).ioProc = MMIO_FindProcNode((*wm).info.fccIOProc);
                    if (*wm).ioProc.is_null() {
                        break 'error2;
                    }
                }
                (*wm).set_bTmpIOProc(FALSE as ::core::ffi::c_uint);
            } else if core::ptr::read_unaligned(&raw const (*refmminfo).pIOProc).is_none() {
                (*wm).info.fccIOProc = (*refmminfo).fccIOProc;
                (*wm).ioProc = MMIO_FindProcNode((*wm).info.fccIOProc);
                if (*wm).ioProc.is_null() {
                    break 'error2;
                }
                (*wm).set_bTmpIOProc(FALSE as ::core::ffi::c_uint);
            } else {
                (*wm).info.fccIOProc = (*refmminfo).fccIOProc;
                MMIO_InstallIOProc(
                    (*wm).info.fccIOProc,
                    (*refmminfo).pIOProc,
                    MMIO_INSTALLPROC as DWORD,
                    is_unicode,
                );
                (*wm).ioProc = MMIO_FindProcNode((*wm).info.fccIOProc);
                if (*wm).ioProc.is_null() {
                    break 'error2;
                }
                assert!((*(*wm).ioProc).pIOProc == core::ptr::read_unaligned(&raw const (*refmminfo).pIOProc));
                (*wm).set_bTmpIOProc(TRUE as ::core::ffi::c_uint);
            }

            (*(*wm).ioProc).count += 1;
            (*wm).info.dwFlags = dwOpenFlags;

            if (dwOpenFlags & MMIO_ALLOCBUF as DWORD) != 0 {
                (*refmminfo).wErrorRet = MMIO_SetBuffer(
                    wm,
                    (*refmminfo).pchBuffer as *mut ::core::ffi::c_void,
                    if (*refmminfo).cchBuffer != 0 {
                        (*refmminfo).cchBuffer
                    } else {
                        MMIO_DEFAULTBUFFER as LONG
                    },
                    0 as UINT,
                ) as UINT;
                if (*refmminfo).wErrorRet != MMSYSERR_NOERROR as UINT {
                    break 'error1;
                }
            } else {
                (*refmminfo).wErrorRet = MMIO_SetBuffer(
                    wm,
                    (*refmminfo).pchBuffer as *mut ::core::ffi::c_void,
                    (*refmminfo).cchBuffer,
                    0 as UINT,
                ) as UINT;
                if (*refmminfo).wErrorRet != MMSYSERR_NOERROR as UINT {
                    break 'error1;
                }
            }

            if (*wm).info.fccIOProc == FOURCC_MEM as FOURCC
                && ((*wm).info.dwFlags & (MMIO_ALLOCBUF as DWORD)) == 0
            {
                (*wm).set_bBufferLoaded(TRUE as ::core::ffi::c_uint);
            }

            (*wm).info.adwInfo[0 as usize] =
                (*refmminfo).adwInfo[0 as usize];

            (*refmminfo).wErrorRet = send_message(
                (*wm).ioProc,
                &raw mut (*wm).info,
                MMIOM_OPEN as DWORD,
                szFileName as LPARAM,
                0 as LPARAM,
                FALSE as BOOL,
            ) as UINT;

            (*wm).dwFileSize = GetFileSize(
                (*wm).info.adwInfo[0 as usize] as ULONG_PTR as HANDLE,
                core::ptr::null_mut(),
            );

            if (*refmminfo).wErrorRet == 0 as UINT {
                return (*wm).info.hmmio;
            }
        }
        // error1:
        if !(*wm).ioProc.is_null() {
            (*(*wm).ioProc).count -= 1;
        }
    }
    // error2:
    MMIO_Destroy(wm);
    return 0 as HMMIO;
}

#[no_mangle]
pub unsafe extern "system" fn mmioOpenW(
    mut szFileName: LPWSTR,
    mut lpmmioinfo: *mut MMIOINFO,
    mut dwOpenFlags: DWORD,
) -> HMMIO {
    let mut ret: HMMIO;
    let mut szFn: LPSTR = core::ptr::null_mut();

    if !szFileName.is_null() {
        let len: INT = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            szFileName as LPCWSTR,
            -(1 as core::ffi::c_int),
            core::ptr::null_mut(),
            0 as core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        ) as INT;
        szFn = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            len as SIZE_T,
        ) as LPSTR;
        if szFn.is_null() {
            return core::ptr::null_mut();
        }
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            szFileName as LPCWSTR,
            -(1 as core::ffi::c_int),
            szFn,
            len as core::ffi::c_int,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
    }

    ret = MMIO_Open(
        szFn,
        lpmmioinfo,
        dwOpenFlags,
        TRUE as BOOL,
    );

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        szFn as PVOID,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn mmioOpenA(szFileName: LPSTR, lpmmioinfo: *mut MMIOINFO, dwOpenFlags: DWORD) -> HMMIO {
    return MMIO_Open(szFileName, lpmmioinfo, dwOpenFlags, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn mmioClose(hmmio: HMMIO, uFlags: UINT) -> MMRESULT {
    let mut wm: LPWINE_MMIO;
    let mut result: MMRESULT;

    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    result = MMIO_Flush(wm as *mut WINE_MMIO, 0);
    if result != MMSYSERR_NOERROR {
        return result;
    }

    result = send_message(
        (*wm).ioProc,
        &raw mut (*wm).info,
        MMIOM_CLOSE,
        uFlags as LPARAM,
        0,
        (FALSE) as BOOL,
    ) as MMRESULT;

    MMIO_SetBuffer(
        wm as *mut WINE_MMIO,
        core::ptr::null_mut(),
        0,
        0,
    );

    (*(*wm).ioProc).count -= 1;

    if (*wm).bTmpIOProc() != 0 {
        MMIO_InstallIOProc(
            (*wm).info.fccIOProc,
            (*(*wm).ioProc).pIOProc,
            MMIO_REMOVEPROC,
            (*(*wm).ioProc).is_unicode,
        );
    }

    MMIO_Destroy(wm);

    result
}

#[no_mangle]
pub unsafe extern "system" fn mmioRead(hmmio: HMMIO, mut pch: HPSTR, mut cch: LONG) -> LONG {
    let mut wm: LPWINE_MMIO;
    let mut count: LONG;

    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return -1;
    }

    if (*wm).info.pchBuffer.is_null() {
        return send_message(
            (*wm).ioProc,
            &raw mut (*wm).info,
            MMIOM_READ,
            pch as LPARAM,
            cch as LPARAM,
            (FALSE) as BOOL,
        ) as LONG;
    }

    if (*wm).info.pchNext != (*wm).info.pchEndRead {
        count = (*wm).info.pchEndRead.offset_from((*wm).info.pchNext) as LONG;
        if count > cch || count < 0 {
            count = cch;
        }
        memcpy(
            pch as *mut core::ffi::c_void,
            (*wm).info.pchNext as *const core::ffi::c_void,
            count as usize,
        );
        (*wm).info.pchNext = (*wm).info.pchNext.offset(count as isize);
        pch = pch.offset(count as isize);
        cch -= count;
    } else {
        count = 0;
    }

    if cch != 0 && (*wm).info.fccIOProc != FOURCC_MEM {
        assert!((*wm).info.cchBuffer != 0);

        while cch != 0 {
            let mut size: LONG;

            size = MMIO_GrabNextBuffer(wm, (TRUE as i32));
            if size <= 0 {
                break;
            }
            if size > cch {
                size = cch;
            }
            memcpy(
                pch as *mut core::ffi::c_void,
                (*wm).info.pchBuffer as *const core::ffi::c_void,
                size as usize,
            );
            (*wm).info.pchNext = (*wm).info.pchNext.offset(size as isize);
            pch = pch.offset(size as isize);
            cch -= size;
            count += size;
        }
    }

    return count;
}

#[no_mangle]
pub unsafe extern "system" fn mmioWrite(mut hmmio: HMMIO, mut pch: HPCSTR, mut cch: LONG) -> LONG {
    let mut wm: LPWINE_MMIO = core::ptr::null_mut();
    let mut count: LONG = 0;

    TRACE!(b"(%p, %p, %d);\n\0".as_ptr() as PCHAR, hmmio, pch, cch as ::core::ffi::c_int);
    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return -1;
    }

    if (*wm).info.cchBuffer != 0 {
        let mut bytesW: LONG = 0;

        count = 0;
        while cch != 0 {
            if (*wm).info.pchNext != (*wm).info.pchEndWrite {
                count = (*wm).info.pchEndWrite.offset_from((*wm).info.pchNext) as LONG;
                if count > cch || count < 0 {
                    count = cch;
                }
                memcpy(
                    (*wm).info.pchNext as *mut core::ffi::c_void,
                    pch as *const core::ffi::c_void,
                    count as usize,
                );
                (*wm).info.pchNext = (*wm).info.pchNext.offset(count as isize);
                pch = pch.offset(count as isize);
                cch -= count;
                bytesW += count;
                (*wm).info.dwFlags |= MMIO_DIRTY;
            } else {
                if (*wm).info.fccIOProc == FOURCC_MEM {
                    if (*wm).info.adwInfo[0] != 0 {
                        FIXME!(b"memory file expansion not implemented!\n\0".as_ptr() as PCHAR);
                        break;
                    } else {
                        break;
                    }
                }
            }

            if (*wm).info.pchNext == (*wm).info.pchEndWrite {
                MMIO_Flush(wm, MMIO_EMPTYBUF);
                MMIO_GrabNextBuffer(wm, (FALSE as i32));
            } else {
                break;
            }
        }
        count = bytesW;
    } else {
        count = send_message(
            (*wm).ioProc,
            core::ptr::addr_of_mut!((*wm).info),
            MMIOM_WRITE as DWORD,
            pch as LPARAM,
            cch as LPARAM,
            (FALSE) as BOOL,
        ) as LONG;
        (*wm).info.lBufOffset = (*wm).info.lDiskOffset;
    }

    TRACE!(b"bytes written=%d\n\0".as_ptr() as PCHAR, count as ::core::ffi::c_int);
    count
}

#[no_mangle]
pub unsafe extern "system" fn mmioSeek(hmmio: HMMIO, lOffset: LONG, iOrigin: INT) -> LONG {
    let wm: LPWINE_MMIO;
    let mut offset: LONG;

    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE as LONG;
    }

    if (*wm).info.pchBuffer.is_null() {
        return send_message(
            (*wm).ioProc,
            &raw mut (*wm).info,
            MMIOM_SEEK as DWORD,
            lOffset as LPARAM,
            iOrigin as LPARAM,
            FALSE as BOOL,
        ) as LONG;
    }

    match (iOrigin) as u32 {
        SEEK_SET => {
            offset = lOffset;
        }
        SEEK_CUR => {
            offset = (*wm).info.lBufOffset
                + (*wm).info.pchNext.offset_from((*wm).info.pchBuffer) as LONG
                + lOffset;
        }
        SEEK_END => {
            offset = (if (*wm).info.fccIOProc == FOURCC_MEM as DWORD {
                (*wm).info.cchBuffer as DWORD
            } else {
                (*wm).dwFileSize
            })
            .wrapping_sub(lOffset as DWORD) as LONG;
        }
        _ => {
            return -(1 as LONG);
        }
    }

    if offset != 0
        && (offset as DWORD) >= (*wm).dwFileSize
        && (*wm).info.fccIOProc != FOURCC_MEM as DWORD
    {
        if MMIO_Flush(wm, 0 as UINT) != MMSYSERR_NOERROR as MMRESULT {
            return -(1 as LONG);
        }
        (*wm).info.lBufOffset = offset;
        (*wm).info.pchEndRead = (*wm).info.pchBuffer;
        (*wm).info.pchEndWrite = (*wm).info.pchBuffer.offset((*wm).info.cchBuffer as isize);
        if ((*wm).info.dwFlags & (MMIO_RWMODE as DWORD)) == (MMIO_READ as DWORD) {
            (*wm).info.lDiskOffset = (*wm).dwFileSize as LONG;
        }
    } else if (*wm).info.cchBuffer > 0 as LONG
        && (offset < (*wm).info.lBufOffset
            || offset >= (*wm).info.lBufOffset + (*wm).info.cchBuffer
            || (*wm).bBufferLoaded() == 0)
    {
        if (*wm).info.fccIOProc == FOURCC_MEM as DWORD
            || MMIO_Flush(wm, 0 as UINT) != MMSYSERR_NOERROR as MMRESULT
            || send_message(
                (*wm).ioProc,
                &raw mut (*wm).info,
                MMIOM_SEEK as DWORD,
                ((offset / (*wm).info.cchBuffer) * (*wm).info.cchBuffer) as LPARAM,
                SEEK_SET as LPARAM,
                FALSE as BOOL,
            ) == -(1 as LRESULT)
        {
            return -(1 as LONG);
        }
        MMIO_GrabNextBuffer(wm, TRUE as core::ffi::c_int);
    }

    (*wm).info.pchNext = (*wm)
        .info
        .pchBuffer
        .offset((offset - (*wm).info.lBufOffset) as isize);

    return offset;
}
#[no_mangle]
pub unsafe extern "system" fn mmioGetInfo(hmmio: HMMIO, lpmmioinfo: *mut MMIOINFO, uFlags: UINT) -> MMRESULT {
    let _ = uFlags;
    let mut wm: LPWINE_MMIO = core::ptr::null_mut();

    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE;
    }

    *lpmmioinfo = (*wm).info;

    return MMSYSERR_NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn mmioSetInfo(hmmio: HMMIO, lpmmioinfo: *const MMIOINFO, uFlags: UINT) -> MMRESULT {
    let mut wm: LPWINE_MMIO = core::ptr::null_mut();
    let _ = uFlags;

    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }

    if (*lpmmioinfo).pchNext < (*wm).info.pchBuffer
        || (*lpmmioinfo).pchNext > (*wm).info.pchBuffer.offset((*wm).info.cchBuffer as isize)
        || (*lpmmioinfo).pchEndRead < (*wm).info.pchBuffer
        || (*lpmmioinfo).pchEndRead > (*wm).info.pchBuffer.offset((*wm).info.cchBuffer as isize)
        || (*lpmmioinfo).pchEndWrite < (*wm).info.pchBuffer
        || (*lpmmioinfo).pchEndWrite > (*wm).info.pchBuffer.offset((*wm).info.cchBuffer as isize)
    {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    (*wm).info.pchNext = (*lpmmioinfo).pchNext;
    (*wm).info.pchEndRead = (*lpmmioinfo).pchEndRead;

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mmioSetBuffer(hmmio: HMMIO, pchBuffer: LPSTR, cchBuffer: LONG, uFlags: UINT) -> MMRESULT {
    let wm: LPWINE_MMIO = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    MMIO_SetBuffer(wm, pchBuffer as *mut core::ffi::c_void, cchBuffer, uFlags)
}

#[no_mangle]
pub unsafe extern "system" fn mmioFlush(hmmio: HMMIO, uFlags: UINT) -> MMRESULT {
    let wm: LPWINE_MMIO = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    MMIO_Flush(wm as *mut WINE_MMIO, uFlags)
}

#[no_mangle]
pub unsafe extern "system" fn mmioAdvance(hmmio: HMMIO, lpmmioinfo: LPMMIOINFO, uFlags: UINT) -> MMRESULT {
    let mut wm: LPWINE_MMIO = core::ptr::null_mut();
    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE as MMRESULT;
    }
    if (*wm).info.cchBuffer == 0 {
        return MMIOERR_UNBUFFERED as MMRESULT;
    }
    if uFlags != MMIO_READ as UINT && uFlags != MMIO_WRITE as UINT {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }
    if uFlags == MMIO_WRITE as UINT && (*lpmmioinfo).dwFlags & MMIO_DIRTY as DWORD != 0 {
        send_message(
            (*wm).ioProc,
            core::ptr::addr_of_mut!((*wm).info),
            MMIOM_SEEK as DWORD,
            (*lpmmioinfo).lBufOffset as LPARAM,
            SEEK_SET as LPARAM,
            FALSE as BOOL,
        );
        send_message(
            (*wm).ioProc,
            core::ptr::addr_of_mut!((*wm).info),
            MMIOM_WRITE as DWORD,
            (*lpmmioinfo).pchBuffer as LPARAM,
            (*lpmmioinfo).pchNext.offset_from((*lpmmioinfo).pchBuffer) as LPARAM,
            FALSE as BOOL,
        );
        (*lpmmioinfo).dwFlags &= !(MMIO_DIRTY as DWORD);
    }
    if MMIO_Flush(wm, 0 as UINT) != MMSYSERR_NOERROR as MMRESULT {
        return MMIOERR_CANNOTWRITE as MMRESULT;
    }
    if !lpmmioinfo.is_null() {
        (*wm).dwFileSize = max(
            (*wm).dwFileSize as ::core::ffi::c_longlong,
            (*lpmmioinfo).lBufOffset as ::core::ffi::c_longlong
                + (*lpmmioinfo).pchNext.offset_from((*lpmmioinfo).pchBuffer) as ::core::ffi::c_longlong,
        ) as DWORD;
    }
    MMIO_GrabNextBuffer(wm, (uFlags == MMIO_READ as UINT) as ::core::ffi::c_int);
    if !lpmmioinfo.is_null() {
        (*lpmmioinfo).pchNext = (*lpmmioinfo).pchBuffer;
        (*lpmmioinfo).pchEndRead = (*lpmmioinfo)
            .pchBuffer
            .offset((*wm).info.pchEndRead.offset_from((*wm).info.pchBuffer) as ::core::ffi::c_longlong as isize);
        (*lpmmioinfo).pchEndWrite = (*lpmmioinfo)
            .pchBuffer
            .offset((*wm).info.pchEndWrite.offset_from((*wm).info.pchBuffer) as ::core::ffi::c_longlong as isize);
        (*lpmmioinfo).lDiskOffset = (*wm).info.lDiskOffset;
        (*lpmmioinfo).lBufOffset = (*wm).info.lBufOffset;
    }
    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mmioStringToFOURCCA(sz: LPCSTR, uFlags: UINT) -> FOURCC {
    let mut cc: [CHAR; 4 as usize] = [0; 4 as usize];
    let mut i: core::ffi::c_int = 0;

    i = 0;
    while i < 4 && *sz.offset(i as isize) != 0 {
        if (uFlags & MMIO_TOUPPER as UINT) != 0 {
            cc[i as usize] = toupper(*sz.offset(i as isize) as core::ffi::c_int) as CHAR;
        } else {
            cc[i as usize] = *sz.offset(i as isize);
        }
        i += 1;
    }

    /* Pad with spaces */
    while i < 4 {
        let fresh = i;
        i += 1;
        cc[fresh as usize] = b' ' as CHAR;
    }

    mmioFOURCC(
        cc[0 as usize] as BYTE,
        cc[1 as usize] as BYTE,
        cc[2 as usize] as BYTE,
        cc[3 as usize] as BYTE,
    )
}

#[no_mangle]
pub unsafe extern "system" fn mmioStringToFOURCCW(sz: LPCWSTR, uFlags: UINT) -> FOURCC {
    let mut szA: [::core::ffi::c_char; 4] = [0; 4];
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        sz,
        4 as ::core::ffi::c_int,
        szA.as_mut_ptr() as LPSTR,
        core::mem::size_of::<[::core::ffi::c_char; 4]>() as ::core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );
    mmioStringToFOURCCA(szA.as_mut_ptr() as LPCSTR, uFlags)
}

#[no_mangle]
pub unsafe extern "system" fn mmioInstallIOProcA(
    fccIOProc: FOURCC,
    pIOProc: LPMMIOPROC,
    dwFlags: DWORD,
) -> LPMMIOPROC {
    return MMIO_InstallIOProc(fccIOProc, pIOProc, dwFlags, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn mmioInstallIOProcW(fccIOProc: FOURCC, pIOProc: LPMMIOPROC, dwFlags: DWORD) -> LPMMIOPROC {
    return MMIO_InstallIOProc(fccIOProc, pIOProc, dwFlags, (TRUE) as BOOL);
}
unsafe extern "C" fn MMIO_SendMessage(
    hmmio: HMMIO,
    uMessage: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
    is_unicode: BOOL,
) -> LRESULT {
    let mut wm: LPWINE_MMIO;

    if uMessage < MMIOM_USER as UINT {
        return MMSYSERR_INVALPARAM as LRESULT;
    }

    wm = MMIO_Get(hmmio);
    if wm.is_null() {
        return MMSYSERR_INVALHANDLE as LRESULT;
    }

    return send_message(
        (*wm).ioProc,
        core::ptr::addr_of_mut!((*wm).info),
        uMessage as DWORD,
        lParam1,
        lParam2,
        is_unicode,
    );
}

#[no_mangle]
pub unsafe extern "system" fn mmioSendMessage(hmmio: HMMIO, uMessage: UINT, lParam1: LPARAM, lParam2: LPARAM) -> LRESULT {
    return MMIO_SendMessage(hmmio, uMessage, lParam1, lParam2, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn mmioDescend(hmmio: HMMIO, lpck: LPMMCKINFO, lpckParent: *const MMCKINFO, uFlags: UINT) -> MMRESULT {
    let mut dwOldPos: DWORD = 0;
    let mut srchCkId: FOURCC = 0;
    let mut srchType: FOURCC = 0;

    if lpck.is_null() {
        return MMSYSERR_INVALPARAM as MMRESULT;
    }

    dwOldPos = mmioSeek(hmmio, 0 as LONG, (SEEK_CUR) as INT) as DWORD;

    if !lpckParent.is_null() {
        if dwOldPos < (*lpckParent).dwDataOffset
            || dwOldPos >= (*lpckParent).dwDataOffset.wrapping_add((*lpckParent).cksize)
        {
            WARN!(b"outside parent chunk\n\0" as *const u8 as *const core::ffi::c_char);
            return MMIOERR_CHUNKNOTFOUND as MMRESULT;
        }
    }

    srchCkId = 0 as FOURCC;
    srchType = 0 as FOURCC;

    if uFlags & MMIO_FINDCHUNK as UINT != 0 {
        srchCkId = (*lpck).ckid;
    }

    if uFlags & MMIO_FINDLIST as UINT != 0 {
        srchCkId = FOURCC_LIST as FOURCC;
        srchType = (*lpck).fccType;
    }

    if uFlags & MMIO_FINDRIFF as UINT != 0 {
        srchCkId = FOURCC_RIFF as FOURCC;
        srchType = (*lpck).fccType;
    }

    loop {
        let ix: LONG = mmioRead(
            hmmio,
            lpck as HPSTR,
            ((3 as usize) * core::mem::size_of::<DWORD>()) as LONG,
        );
        if ix < 0 as LONG
            || ix < ((2 as usize) * core::mem::size_of::<DWORD>()) as LONG
        {
            mmioSeek(hmmio, dwOldPos as LONG, (SEEK_SET) as INT);
            WARN!(b"return ChunkNotFound\n\0" as *const u8 as *const core::ffi::c_char);
            return MMIOERR_CHUNKNOTFOUND as MMRESULT;
        }

        (*lpck).dwDataOffset = dwOldPos.wrapping_add(
            (2 as DWORD).wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
        );

        if (srchCkId == 0 || srchCkId == (*lpck).ckid)
            && (srchType == 0 || srchType == (*lpck).fccType)
        {
            break;
        }

        dwOldPos = (*lpck)
            .dwDataOffset
            .wrapping_add(((*lpck).cksize.wrapping_add(1 as DWORD)) & !(1 as DWORD));
        mmioSeek(hmmio, dwOldPos as LONG, (SEEK_SET) as INT);
    }

    (*lpck).dwFlags = 0 as DWORD;

    if (*lpck).ckid == FOURCC_RIFF as FOURCC || (*lpck).ckid == FOURCC_LIST as FOURCC {
        mmioSeek(
            hmmio,
            ((*lpck).dwDataOffset as usize + core::mem::size_of::<DWORD>()) as LONG,
            (SEEK_SET) as INT,
        );
    } else {
        mmioSeek(hmmio, (*lpck).dwDataOffset as LONG, (SEEK_SET) as INT);
        (*lpck).fccType = 0 as FOURCC;
    }

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mmioAscend(hmmio: HMMIO, lpck: LPMMCKINFO, uFlags: UINT) -> MMRESULT {
    if (*lpck).dwFlags & MMIO_DIRTY != 0 {
        let mut dwOldPos: DWORD;
        let mut dwNewSize: DWORD;

        dwOldPos = mmioSeek(hmmio, 0 as LONG, (SEEK_CUR) as INT) as DWORD;
        dwNewSize = dwOldPos.wrapping_sub((*lpck).dwDataOffset);
        if dwNewSize != (*lpck).cksize {
            (*lpck).cksize = dwNewSize;

            if dwNewSize & 1 != 0 {
                let mut ch: core::ffi::c_char = 0 as core::ffi::c_char;
                mmioWrite(hmmio, &raw mut ch, 1 as LONG);
            }
            mmioSeek(
                hmmio,
                ((*lpck).dwDataOffset as usize).wrapping_sub(core::mem::size_of::<DWORD>()) as LONG,
                (SEEK_SET) as INT,
            );
            mmioWrite(
                hmmio,
                &raw mut dwNewSize as LPSTR as HPCSTR,
                core::mem::size_of::<DWORD>() as LONG,
            );
        }
        (*lpck).dwFlags = 0;
    }

    mmioSeek(
        hmmio,
        (*lpck).dwDataOffset.wrapping_add(((*lpck).cksize.wrapping_add(1)) & !1) as LONG,
        (SEEK_SET) as INT,
    );

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mmioCreateChunk(hmmio: HMMIO, lpck: *mut MMCKINFO, uFlags: UINT) -> MMRESULT {
    let mut dwOldPos: DWORD = 0;
    let mut size: LONG = 0;
    let mut ix: LONG = 0;

    dwOldPos = mmioSeek(hmmio, 0, (SEEK_CUR) as INT) as DWORD;

    if uFlags == MMIO_CREATELIST as UINT {
        (*lpck).ckid = FOURCC_LIST as FOURCC;
    } else if uFlags == MMIO_CREATERIFF as UINT {
        (*lpck).ckid = FOURCC_RIFF as FOURCC;
    }

    size = (2 as usize).wrapping_mul(core::mem::size_of::<DWORD>()) as LONG;
    (*lpck).dwDataOffset = dwOldPos.wrapping_add(size as DWORD);

    if (*lpck).ckid == FOURCC_RIFF as FOURCC || (*lpck).ckid == FOURCC_LIST as FOURCC {
        size = (size as core::ffi::c_ulonglong)
            .wrapping_add(core::mem::size_of::<DWORD>() as core::ffi::c_ulonglong) as LONG;
    }
    (*lpck).dwFlags = MMIO_DIRTY as DWORD;

    ix = mmioWrite(hmmio, lpck as LPSTR as HPCSTR, size);

    if ix != size {
        mmioSeek(hmmio, dwOldPos as LONG, (SEEK_SET) as INT);
        WINE_WARN!("return CannotWrite\n");
        return MMIOERR_CANNOTWRITE as MMRESULT;
    }

    return MMSYSERR_NOERROR as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mmioRenameA(
    szFileName: LPCSTR,
    szNewFileName: LPCSTR,
    lpmmioinfo: *const MMIOINFO,
    dwFlags: DWORD,
) -> MMRESULT {
    let mut ioProc: *mut IOProcList = core::ptr::null_mut();
    let mut tmp: IOProcList = IOProcList {
        pNext: core::ptr::null_mut(),
        fourCC: 0,
        pIOProc: None,
        is_unicode: 0,
        count: 0,
    };
    let mut fcc: FOURCC = 0;

    if !lpmmioinfo.is_null()
        && (*lpmmioinfo).fccIOProc == 0
        && core::ptr::read_unaligned(&raw const (*lpmmioinfo).pIOProc).is_none()
    {
        fcc = MMIO_ParseExtA(szFileName);
        if fcc != 0 {
            ioProc = MMIO_FindProcNode(fcc);
        }
    }

    if lpmmioinfo.is_null()
        || ((*lpmmioinfo).fccIOProc == 0
            && core::ptr::read_unaligned(&raw const (*lpmmioinfo).pIOProc).is_none()
            && ioProc.is_null())
    {
        ioProc = MMIO_FindProcNode(FOURCC_DOS);
    } else if core::ptr::read_unaligned(&raw const (*lpmmioinfo).pIOProc).is_none() {
        ioProc = MMIO_FindProcNode((*lpmmioinfo).fccIOProc);
    } else {
        ioProc = core::ptr::addr_of_mut!(tmp);
        tmp.fourCC = (*lpmmioinfo).fccIOProc;
        tmp.pIOProc = (*lpmmioinfo).pIOProc;
        tmp.is_unicode = (FALSE as i32);
        tmp.count = 1;
    }

    return send_message(
        ioProc,
        lpmmioinfo as LPMMIOINFO,
        MMIOM_RENAME as DWORD,
        szFileName as LPARAM,
        szNewFileName as LPARAM,
        (FALSE) as BOOL,
    ) as MMRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn mmioRenameW(
    szFileName: LPCWSTR,
    szNewFileName: LPCWSTR,
    lpmmioinfo: *const MMIOINFO,
    dwFlags: DWORD,
) -> MMRESULT {
    let mut szFn: LPSTR = core::ptr::null_mut();
    let mut sznFn: LPSTR = core::ptr::null_mut();
    let mut ret: UINT = MMSYSERR_NOMEM;
    let mut len: INT = 0;

    'done: {
        if !szFileName.is_null() {
            len = WideCharToMultiByte(CP_ACP, 0, szFileName, -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut());
            szFn = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as LPSTR;
            if szFn.is_null() {
                break 'done;
            }
            WideCharToMultiByte(CP_ACP, 0, szFileName, -1, szFn, len, core::ptr::null_mut(), core::ptr::null_mut());
        }
        if !szNewFileName.is_null() {
            len = WideCharToMultiByte(CP_ACP, 0, szNewFileName, -1, core::ptr::null_mut(), 0, core::ptr::null_mut(), core::ptr::null_mut());
            sznFn = HeapAlloc(GetProcessHeap(), 0, len as SIZE_T) as LPSTR;
            if sznFn.is_null() {
                break 'done;
            }
            WideCharToMultiByte(CP_ACP, 0, szNewFileName, -1, sznFn, len, core::ptr::null_mut(), core::ptr::null_mut());
        }

        ret = mmioRenameA(szFn as LPCSTR, sznFn as LPCSTR, lpmmioinfo, dwFlags) as UINT;
    }

    HeapFree(GetProcessHeap(), 0, szFn as PVOID);
    HeapFree(GetProcessHeap(), 0, sznFn as PVOID);
    return ret as MMRESULT;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * MMIO functions
//  *
//  * Copyright 1998 Andrew Taylor
//  * Copyright 1998 Ove Kåven
//  * Copyright 2000,2002 Eric Pouech
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// /* Still to be done:
//  * 	+ correct handling of global/local IOProcs (and temporary IOProcs)
//  *	+ mode of mmio objects is not used (read vs write vs readwrite)
//  *	+ thread safeness
//  *      + 32 A <=> W message mapping
//  */
//
// #include "winemm.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(mmio);
//
// static WINE_MMIO *MMIOList;
//
// /**************************************************************************
//  *               	mmioDosIOProc           		[internal]
//  */
// static LRESULT __stdcall mmioDosIOProc(LPMMIOINFO lpmmioinfo, UINT uMessage,
// 				      LPARAM lParam1, LPARAM lParam2)
// {
//     LRESULT	ret = MMSYSERR_NOERROR;
//
//     TRACE("(%p, %X, 0x%lx, 0x%lx);\n", lpmmioinfo, uMessage, lParam1, lParam2);
//
//     switch (uMessage) {
//     case MMIOM_OPEN:
// 	{
// 	    /* Parameters:
// 	     * lParam1 = szFileName parameter from mmioOpen
// 	     * lParam2 = reserved
// 	     * Returns: zero on success, error code on error
// 	     * NOTE: lDiskOffset automatically set to zero
// 	     */
// 	    LPCSTR      szFileName = (LPCSTR)lParam1;
//
// 	    if (lpmmioinfo->dwFlags & MMIO_GETTEMP) {
// 		FIXME("MMIO_GETTEMP not implemented\n");
// 		return MMIOERR_CANNOTOPEN;
// 	    }
//
// 	    /* if filename NULL, assume open file handle in adwInfo[0] */
// 	    if (szFileName) {
//                 OFSTRUCT    ofs;
//                 lpmmioinfo->adwInfo[0] = (DWORD)OpenFile(szFileName, &ofs, lpmmioinfo->dwFlags & 0xFFFF);
//             }
// 	    if (lpmmioinfo->adwInfo[0] == (DWORD)HFILE_ERROR)
// 		ret = MMIOERR_CANNOTOPEN;
// 	}
// 	break;
//
//     case MMIOM_CLOSE:
// 	/* Parameters:
// 	 * lParam1 = wFlags parameter from mmioClose
// 	 * lParam2 = unused
// 	 * Returns: zero on success, error code on error
// 	 */
// 	if (!(lParam1 & MMIO_FHOPEN))
// 	    _lclose((HFILE)lpmmioinfo->adwInfo[0]);
// 	break;
//
//     case MMIOM_READ:
// 	/* Parameters:
// 	 * lParam1 = huge pointer to read buffer
// 	 * lParam2 = number of bytes to read
// 	 * Returns: number of bytes read, 0 for EOF, -1 for error (error code
// 	 *	   in wErrorRet)
// 	 */
// 	ret = _lread((HFILE)lpmmioinfo->adwInfo[0], (HPSTR)lParam1, (LONG)lParam2);
// 	if (ret != -1)
// 	    lpmmioinfo->lDiskOffset += ret;
//
// 	break;
//
//     case MMIOM_WRITE:
//     case MMIOM_WRITEFLUSH:
// 	/* no internal buffering, so WRITEFLUSH handled same as WRITE */
//
// 	/* Parameters:
// 	 * lParam1 = huge pointer to write buffer
// 	 * lParam2 = number of bytes to write
// 	 * Returns: number of bytes written, -1 for error (error code in
// 	 *		wErrorRet)
// 	 */
// 	ret = _hwrite((HFILE)lpmmioinfo->adwInfo[0], (HPSTR)lParam1, (LONG)lParam2);
// 	if (ret != -1)
// 	    lpmmioinfo->lDiskOffset += ret;
// 	break;
//
//     case MMIOM_SEEK:
// 	/* Parameters:
// 	 * lParam1 = new position
// 	 * lParam2 = from whence to seek (SEEK_SET, SEEK_CUR, SEEK_END)
// 	 * Returns: new file postion, -1 on error
// 	 */
// 	ret = _llseek((HFILE)lpmmioinfo->adwInfo[0], (LONG)lParam1, (LONG)lParam2);
// 	if (ret != -1)
// 	    lpmmioinfo->lDiskOffset = ret;
// 	return ret;
//
//     case MMIOM_RENAME:
// 	/* Parameters:
// 	 * lParam1 = old name
// 	 * lParam2 = new name
// 	 * Returns: zero on success, non-zero on failure
// 	 */
//  	 if (!MoveFileA((const char*)lParam1, (const char*)lParam2))
// 	     ret = MMIOERR_FILENOTFOUND;
// 	 break;
//
//     default:
// 	FIXME("unexpected message %u\n", uMessage);
// 	return 0;
//     }
//
//     return ret;
// }
//
// /**************************************************************************
//  *               	mmioMemIOProc           		[internal]
//  */
// static LRESULT __stdcall mmioMemIOProc(LPMMIOINFO lpmmioinfo, UINT uMessage,
// 				      LPARAM lParam1, LPARAM lParam2)
// {
//     TRACE("(%p,0x%04x,0x%08lx,0x%08lx)\n", lpmmioinfo, uMessage, lParam1, lParam2);
//
//     switch (uMessage) {
//
//     case MMIOM_OPEN:
// 	/* Parameters:
// 	 * lParam1 = filename (must be NULL)
// 	 * lParam2 = reserved
// 	 * Returns: zero on success, error code on error
// 	 * NOTE: lDiskOffset automatically set to zero
// 	 */
// 	/* FIXME: io proc shouldn't change it */
// 	if (!(lpmmioinfo->dwFlags & MMIO_CREATE))
// 	    lpmmioinfo->pchEndRead = lpmmioinfo->pchEndWrite;
//         lpmmioinfo->adwInfo[0] = HFILE_ERROR;
// 	return 0;
//
//     case MMIOM_CLOSE:
// 	/* Parameters:
// 	 * lParam1 = wFlags parameter from mmioClose
// 	 * lParam2 = unused
// 	 * Returns: zero on success, error code on error
// 	 */
// 	return 0;
//
//     case MMIOM_READ:
// 	/* Parameters:
// 	 * lParam1 = huge pointer to read buffer
// 	 * lParam2 = number of bytes to read
// 	 * Returns: number of bytes read, 0 for EOF, -1 for error (error code
// 	 *	   in wErrorRet)
// 	 * NOTE: lDiskOffset should be updated
// 	 */
// 	FIXME("MMIOM_READ on memory files should not occur, buffer may be lost!\n");
// 	return 0;
//
//     case MMIOM_WRITE:
//     case MMIOM_WRITEFLUSH:
// 	/* no internal buffering, so WRITEFLUSH handled same as WRITE */
//
// 	/* Parameters:
// 	 * lParam1 = huge pointer to write buffer
// 	 * lParam2 = number of bytes to write
// 	 * Returns: number of bytes written, -1 for error (error code in
// 	 *		wErrorRet)
// 	 * NOTE: lDiskOffset should be updated
// 	 */
// 	FIXME("MMIOM_WRITE on memory files should not occur, buffer may be lost!\n");
// 	return 0;
//
//     case MMIOM_SEEK:
// 	/* Parameters:
// 	 * lParam1 = new position
// 	 * lParam2 = from whence to seek (SEEK_SET, SEEK_CUR, SEEK_END)
// 	 * Returns: new file postion, -1 on error
// 	 * NOTE: lDiskOffset should be updated
// 	 */
// 	FIXME("MMIOM_SEEK on memory files should not occur, buffer may be lost!\n");
// 	return -1;
//
//     default:
// 	FIXME("unexpected message %u\n", uMessage);
// 	return 0;
//     }
// }
//
// /* This array will be the entire list for most apps
//  * Note that temporary ioProcs will be stored with a 0 fourCC code
//  */
//
// static struct IOProcList defaultProcs[] = {
//     {&defaultProcs[1], FOURCC_DOS, (LPMMIOPROC)mmioDosIOProc, FALSE, 0},
//     {NULL,             FOURCC_MEM, (LPMMIOPROC)mmioMemIOProc, FALSE, 0},
// };
//
// static struct IOProcList*	pIOProcListAnchor = &defaultProcs[0];
//
// /****************************************************************
//  *       	MMIO_FindProcNode 			[INTERNAL]
//  *
//  * Finds the ProcList node associated with a given FOURCC code.
//  */
// static struct IOProcList*	MMIO_FindProcNode(FOURCC fccIOProc)
// {
//     struct IOProcList*	pListNode;
//
//     for (pListNode = pIOProcListAnchor; pListNode; pListNode = pListNode->pNext) {
// 	if (pListNode->fourCC == fccIOProc) {
// 	    return pListNode;
// 	}
//     }
//     return NULL;
// }
//
// /****************************************************************
//  *       	MMIO_InstallIOProc 			[INTERNAL]
//  */
// static LPMMIOPROC MMIO_InstallIOProc(FOURCC fccIOProc, LPMMIOPROC pIOProc,
//                                      DWORD dwFlags, BOOL is_unicode)
// {
//     LPMMIOPROC	        lpProc = NULL;
//     struct IOProcList*  pListNode;
//     struct IOProcList** ppListNode;
//
//     TRACE("(%08x, %p, %08X, %s)\n", fccIOProc, pIOProc, dwFlags, is_unicode ? "unicode" : "ansi");
//
//     if (dwFlags & MMIO_GLOBALPROC)
// 	FIXME("Global procedures not implemented\n");
//
//     /* just handle the known procedures for now */
//     switch (dwFlags & (MMIO_INSTALLPROC|MMIO_REMOVEPROC|MMIO_FINDPROC)) {
//     case MMIO_INSTALLPROC:
// 	/* Create new entry for the IOProc list */
// 	pListNode = HeapAlloc(GetProcessHeap(), 0, sizeof(*pListNode));
// 	if (pListNode) {
// 	    /* Fill in this node */
// 	    pListNode->fourCC = fccIOProc;
// 	    pListNode->pIOProc = pIOProc;
// 	    pListNode->is_unicode = is_unicode;
// 	    pListNode->count = 0;
//
// 	    /* Stick it on the end of the list */
// 	    pListNode->pNext = pIOProcListAnchor;
// 	    pIOProcListAnchor = pListNode;
//
// 	    /* Return this IOProc - that's how the caller knows we succeeded */
// 	    lpProc = pIOProc;
// 	}
// 	break;
//
//     case MMIO_REMOVEPROC:
// 	/*
// 	 * Search for the node that we're trying to remove
//          * We search for a matching fourCC code if it's non null, or the proc
//          * address otherwise
//          * note that this method won't find the first item on the list, but
// 	 * since the first two items on this list are ones we won't
// 	 * let the user delete anyway, that's okay
// 	 */
// 	ppListNode = &pIOProcListAnchor;
// 	while ((*ppListNode) &&
//                ((fccIOProc != 0) ?
//                 (*ppListNode)->fourCC != fccIOProc :
//                 (*ppListNode)->pIOProc != pIOProc))
// 	    ppListNode = &((*ppListNode)->pNext);
//
// 	if (*ppListNode) { /* found it */
// 	    /* FIXME: what should be done if an open mmio object uses this proc ?
// 	     * shall we return an error, nuke the mmio object ?
// 	     */
// 	    if ((*ppListNode)->count) {
// 		ERR("Cannot remove a mmIOProc while in use\n");
// 		break;
// 	    }
// 	    /* remove it, but only if it isn't builtin */
// 	    if ((*ppListNode) >= defaultProcs &&
// 		(*ppListNode) < defaultProcs + sizeof(defaultProcs) / sizeof(defaultProcs[0])) {
// 		WARN("Tried to remove built-in mmio proc. Skipping\n");
// 	    } else {
// 		/* Okay, nuke it */
// 		struct IOProcList*  ptmpNode = *ppListNode;
// 		lpProc = (*ppListNode)->pIOProc;
// 		*ppListNode = (*ppListNode)->pNext;
// 		HeapFree(GetProcessHeap(), 0, ptmpNode);
// 	    }
// 	}
// 	break;
//
//     case MMIO_FINDPROC:
// 	if ((pListNode = MMIO_FindProcNode(fccIOProc))) {
// 	    lpProc = pListNode->pIOProc;
// 	}
// 	break;
//     }
//
//     return lpProc;
// }
//
// /****************************************************************
//  *       	send_message    			[INTERNAL]
//  */
// static LRESULT	send_message(struct IOProcList* ioProc, LPMMIOINFO mmioinfo,
//                              DWORD wMsg, LPARAM lParam1,
//                              LPARAM lParam2, BOOL is_unicode)
// {
//     LRESULT 		result = MMSYSERR_ERROR;
//     LPARAM		lp1 = lParam1, lp2 = lParam2;
//
//     if (!ioProc) {
// 	ERR("ioProc NULL\n");
// 	return MMSYSERR_INVALPARAM;
//     }
//
//     if (ioProc->is_unicode != is_unicode) {
//         /* map (lParam1, lParam2) into (lp1, lp2) 32 A<=>W */
//         FIXME("NIY 32 A<=>W mapping\n");
//     }
//     result = (ioProc->pIOProc)((LPSTR)mmioinfo, wMsg, lp1, lp2);
//
//
//     return result;
// }
//
// /**************************************************************************
//  *      			MMIO_ParseExtA 		        [internal]
//  *
//  * Parses a filename for the extension.
//  *
//  * RETURNS
//  *  The FOURCC code for the extension if found, else 0.
//  */
// static FOURCC MMIO_ParseExtA(LPCSTR szFileName)
// {
//     /* Filenames are of the form file.ext{+ABC}
//        For now, we take the last '+' if present */
//
//     FOURCC ret = 0;
//
//     /* Note that ext{Start,End} point to the . and + respectively */
//     LPCSTR extEnd;
//     LPCSTR extStart;
//
//     CHAR ext[5];
//
//     TRACE("(%s)\n", debugstr_a(szFileName));
//
//     if (!szFileName)
// 	return ret;
//
//     /* Find the last '+' */
//     extEnd = strrchr(szFileName,'+');
//
//     if (!extEnd) {
//         /* No + so just an extension */
//         return ret;
//     } else {
//         /* Find the first '.' before '+' */
//         extStart = extEnd - 1;
//         while (extStart >= szFileName && *extStart != '.') {
//             extStart--;
//         }
//         if (extStart < szFileName) {
//             ERR("No extension in szFileName: %s\n", debugstr_a(szFileName));
//             return ret;
//         }
//     }
//
//     if (extEnd - extStart - 1 > 4)
//         WARN("Extension length > 4\n");
//     lstrcpynA(ext, extStart + 1, min(extEnd-extStart,5));
//
//     TRACE("Got extension: %s\n", debugstr_a(ext));
//
//     /* FOURCC codes identifying file-extensions must be uppercase */
//     ret = mmioStringToFOURCCA(ext, MMIO_TOUPPER);
//
//     return ret;
// }
//
// /**************************************************************************
//  *				MMIO_Get			[internal]
//  *
//  * Retrieves the mmio object from current process
//  */
// static LPWINE_MMIO      MMIO_Get(HMMIO h)
// {
//     LPWINE_MMIO		wm = NULL;
//
//     EnterCriticalSection(&WINMM_cs);
//     for (wm = MMIOList; wm; wm = wm->lpNext) {
// 	if (wm->info.hmmio == h)
// 	    break;
//     }
//     LeaveCriticalSection(&WINMM_cs);
//     return wm;
// }
//
// /**************************************************************************
//  *				MMIO_Create			[internal]
//  *
//  * Creates an internal representation for a mmio instance
//  */
// static	LPWINE_MMIO		MMIO_Create(void)
// {
//     static	WORD	MMIO_counter = 0;
//     LPWINE_MMIO		wm;
//
//     wm = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(WINE_MMIO));
//     if (wm) {
// 	EnterCriticalSection(&WINMM_cs);
//         /* lookup next unallocated WORD handle, with a non NULL value */
// 	while (++MMIO_counter == 0 || MMIO_Get((HMMIO)(ULONG_PTR)MMIO_counter));
// 	wm->info.hmmio = (HMMIO)(ULONG_PTR)MMIO_counter;
// 	wm->lpNext = MMIOList;
// 	MMIOList = wm;
// 	LeaveCriticalSection(&WINMM_cs);
//     }
//     return wm;
// }
//
// /**************************************************************************
//  *				MMIO_Destroy			[internal]
//  *-
//  * Destroys an internal representation for a mmio instance
//  */
// static	BOOL		MMIO_Destroy(LPWINE_MMIO wm)
// {
//     LPWINE_MMIO*	m;
//
//     EnterCriticalSection(&WINMM_cs);
//     /* search for the matching one... */
//     m = &MMIOList;
//     while (*m && *m != wm) m = &(*m)->lpNext;
//     /* ...and destroy */
//     if (*m) {
// 	*m = (*m)->lpNext;
// 	HeapFree(GetProcessHeap(), 0, wm);
// 	wm = NULL;
//     }
//     LeaveCriticalSection(&WINMM_cs);
//     return wm ? FALSE : TRUE;
// }
//
// /****************************************************************
//  *       		MMIO_Flush 			[INTERNAL]
//  */
// static	MMRESULT MMIO_Flush(WINE_MMIO* wm, UINT uFlags)
// {
//     if (wm->info.cchBuffer && (wm->info.fccIOProc != FOURCC_MEM)) {
// 	/* not quite sure what to do here, but I'll guess */
// 	if (wm->info.dwFlags & MMIO_DIRTY) {
//             /* FIXME: error handling */
// 	    send_message(wm->ioProc, &wm->info, MMIOM_SEEK, wm->info.lBufOffset, SEEK_SET, FALSE);
// 	    send_message(wm->ioProc, &wm->info, MMIOM_WRITE,
//                          (LPARAM)wm->info.pchBuffer,
//                          wm->info.pchNext - wm->info.pchBuffer, FALSE);
// 	}
// 	if (uFlags & MMIO_EMPTYBUF)
// 	    wm->info.pchNext = wm->info.pchEndRead = wm->info.pchBuffer;
//     }
//     wm->info.dwFlags &= ~MMIO_DIRTY;
//
//     return MMSYSERR_NOERROR;
// }
//
// /***************************************************************************
//  *       		MMIO_GrabNextBuffer			[INTERNAL]
//  */
// static LONG	MMIO_GrabNextBuffer(LPWINE_MMIO wm, int for_read)
// {
//     LONG	size = wm->info.cchBuffer;
//
//     TRACE("bo=%x do=%x of=%lx\n",
// 	  wm->info.lBufOffset, wm->info.lDiskOffset,
// 	  send_message(wm->ioProc, &wm->info, MMIOM_SEEK, 0, SEEK_CUR, FALSE));
//
//     wm->info.lBufOffset = wm->info.lDiskOffset;
//     wm->info.pchNext = wm->info.pchBuffer;
//     wm->info.pchEndRead = wm->info.pchBuffer;
//     wm->info.pchEndWrite = wm->info.pchBuffer + wm->info.cchBuffer;
//
//     wm->bBufferLoaded = TRUE;
//     if (for_read) {
// 	size = send_message(wm->ioProc, &wm->info, MMIOM_READ,
//                             (LPARAM)wm->info.pchBuffer, size, FALSE);
// 	if (size > 0)
// 	    wm->info.pchEndRead += size;
//         else
//             wm->bBufferLoaded = FALSE;
//     }
//
//     return size;
// }
//
// /***************************************************************************
//  *       		MMIO_SetBuffer 				[INTERNAL]
//  */
// static MMRESULT MMIO_SetBuffer(WINE_MMIO* wm, void* pchBuffer, LONG cchBuffer,
// 			       UINT uFlags)
// {
//     TRACE("(%p %p %d %u)\n", wm, pchBuffer, cchBuffer, uFlags);
//
//     if (cchBuffer > 0xFFFF)
// 	WARN("Untested handling of huge mmio buffers (%d >= 64k)\n", cchBuffer);
//
//     if (MMIO_Flush(wm, 0) != MMSYSERR_NOERROR)
// 	return MMIOERR_CANNOTWRITE;
//
//     /* free previous buffer if allocated */
//     if (wm->info.dwFlags & MMIO_ALLOCBUF) {
//         HeapFree(GetProcessHeap(), 0, wm->info.pchBuffer);
//         wm->info.pchBuffer = NULL;
// 	wm->info.dwFlags &= ~MMIO_ALLOCBUF;
//     }
//
//     if (pchBuffer) {
//         wm->info.pchBuffer = pchBuffer;
//     } else if (cchBuffer) {
// 	if (!(wm->info.pchBuffer = HeapAlloc(GetProcessHeap(), 0, cchBuffer)))
// 	    return MMIOERR_OUTOFMEMORY;
// 	wm->info.dwFlags |= MMIO_ALLOCBUF;
//     } else {
// 	wm->info.pchBuffer = NULL;
//     }
//
//     wm->info.cchBuffer = cchBuffer;
//     wm->info.pchNext = wm->info.pchBuffer;
//     wm->info.pchEndRead = wm->info.pchBuffer;
//     wm->info.pchEndWrite = wm->info.pchBuffer + cchBuffer;
//     wm->info.lBufOffset = wm->info.lDiskOffset;
//     wm->bBufferLoaded = FALSE;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 			MMIO_Open       			[internal]
//  */
// static HMMIO MMIO_Open(LPSTR szFileName, MMIOINFO* refmminfo, DWORD dwOpenFlags, BOOL is_unicode)
// {
//     LPWINE_MMIO		wm;
//     MMIOINFO    	mmioinfo;
//
//     TRACE("('%s', %p, %08X, %s);\n", szFileName, refmminfo, dwOpenFlags, is_unicode ? "unicode" : "ansi");
//
//     if (!refmminfo) {
//         refmminfo = &mmioinfo;
//
// 	mmioinfo.fccIOProc = 0;
// 	mmioinfo.pIOProc = NULL;
// 	mmioinfo.pchBuffer = NULL;
// 	mmioinfo.cchBuffer = 0;
//         is_unicode = FALSE;
//     }
//
//     if (dwOpenFlags & (MMIO_PARSE|MMIO_EXIST)) {
// 	char	buffer[MAX_PATH];
//
// 	if (!szFileName)
// 	    return (HMMIO)FALSE;
// 	if (GetFullPathNameA(szFileName, sizeof(buffer), buffer, NULL) >= sizeof(buffer))
// 	    return (HMMIO)FALSE;
// 	if ((dwOpenFlags & MMIO_EXIST) && (GetFileAttributesA(buffer) == INVALID_FILE_ATTRIBUTES))
// 	    return (HMMIO)FALSE;
// 	strcpy(szFileName, buffer);
// 	return (HMMIO)TRUE;
//     }
//
//     if ((wm = MMIO_Create()) == NULL)
// 	return 0;
//
//     /* If both params are NULL, then parse the file name if available */
//     if (refmminfo->fccIOProc == 0 && refmminfo->pIOProc == NULL) {
// 	wm->info.fccIOProc = MMIO_ParseExtA(szFileName);
// 	/* Handle any unhandled/error case. Assume DOS file */
// 	if (wm->info.fccIOProc == 0)
// 	    wm->info.fccIOProc = FOURCC_DOS;
// 	if (!(wm->ioProc = MMIO_FindProcNode(wm->info.fccIOProc))) {
// 	    /* If not found, retry with FOURCC_DOS */
// 	    wm->info.fccIOProc = FOURCC_DOS;
// 	    if (!(wm->ioProc = MMIO_FindProcNode(wm->info.fccIOProc)))
// 		goto error2;
// 	}
// 	wm->bTmpIOProc = FALSE;
//     }
//     /* if just the four character code is present, look up IO proc */
//     else if (refmminfo->pIOProc == NULL) {
// 	wm->info.fccIOProc = refmminfo->fccIOProc;
// 	if (!(wm->ioProc = MMIO_FindProcNode(wm->info.fccIOProc))) goto error2;
// 	wm->bTmpIOProc = FALSE;
//     }
//     /* if IO proc specified, use it and specified four character code */
//     else {
// 	wm->info.fccIOProc = refmminfo->fccIOProc;
// 	MMIO_InstallIOProc(wm->info.fccIOProc, refmminfo->pIOProc,
//                            MMIO_INSTALLPROC, is_unicode);
// 	if (!(wm->ioProc = MMIO_FindProcNode(wm->info.fccIOProc))) goto error2;
// 	assert(wm->ioProc->pIOProc == refmminfo->pIOProc);
// 	wm->bTmpIOProc = TRUE;
//     }
//
//     wm->ioProc->count++;
//     wm->info.dwFlags = dwOpenFlags;
//
//     if (dwOpenFlags & MMIO_ALLOCBUF) {
// 	refmminfo->wErrorRet = MMIO_SetBuffer(wm, refmminfo->pchBuffer,
// 	    refmminfo->cchBuffer ? refmminfo->cchBuffer : MMIO_DEFAULTBUFFER, 0);
// 	if (refmminfo->wErrorRet != MMSYSERR_NOERROR)
// 	    goto error1;
//     } else {
//         refmminfo->wErrorRet = MMIO_SetBuffer(wm, refmminfo->pchBuffer, refmminfo->cchBuffer, 0);
// 	if (refmminfo->wErrorRet != MMSYSERR_NOERROR)
// 	    goto error1;
//     }
//
//     if (wm->info.fccIOProc == FOURCC_MEM && !(wm->info.dwFlags & MMIO_ALLOCBUF))
//         wm->bBufferLoaded = TRUE;
//
//     /* see mmioDosIOProc for that one */
//     wm->info.adwInfo[0] = refmminfo->adwInfo[0];
//
//     /* call IO proc to actually open file */
//     refmminfo->wErrorRet = send_message(wm->ioProc, &wm->info, MMIOM_OPEN,
//                                         (LPARAM)szFileName, 0, FALSE);
//
//     /* grab file size, when possible (FIXME: not 64 bit safe) */
//     wm->dwFileSize = GetFileSize((HANDLE)(ULONG_PTR)wm->info.adwInfo[0], NULL);
//
//     if (refmminfo->wErrorRet == 0)
// 	return wm->info.hmmio;
//  error1:
//     if (wm->ioProc) wm->ioProc->count--;
//  error2:
//     MMIO_Destroy(wm);
//     return 0;
// }
//
// /**************************************************************************
//  * 				mmioOpenW       		[WINMM.@]
//  */
// HMMIO WINAPI mmioOpenW(LPWSTR szFileName, MMIOINFO* lpmmioinfo,
// 		       DWORD dwOpenFlags)
// {
//     HMMIO 	ret;
//     LPSTR	szFn = NULL;
//
//     if (szFileName)
//     {
//         INT     len = WideCharToMultiByte( CP_ACP, 0, szFileName, -1, NULL, 0, NULL, NULL );
//         szFn = HeapAlloc( GetProcessHeap(), 0, len );
//         if (!szFn) return NULL;
//         WideCharToMultiByte( CP_ACP, 0, szFileName, -1, szFn, len, NULL, NULL );
//     }
//
//     ret = MMIO_Open(szFn, lpmmioinfo, dwOpenFlags, TRUE);
//
//     HeapFree(GetProcessHeap(), 0, szFn);
//     return ret;
// }
//
// /**************************************************************************
//  * 				mmioOpenA       		[WINMM.@]
//  */
// HMMIO WINAPI mmioOpenA(LPSTR szFileName, MMIOINFO* lpmmioinfo,
// 		       DWORD dwOpenFlags)
// {
//     return  MMIO_Open(szFileName, lpmmioinfo, dwOpenFlags, FALSE);
// }
//
// /**************************************************************************
//  * 				mmioClose      		[WINMM.@]
//  */
// MMRESULT WINAPI mmioClose(HMMIO hmmio, UINT uFlags)
// {
//     LPWINE_MMIO	wm;
//     MMRESULT 	result;
//
//     TRACE("(%p, %04X);\n", hmmio, uFlags);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     if ((result = MMIO_Flush(wm, 0)) != MMSYSERR_NOERROR)
// 	return result;
//
//     result = send_message(wm->ioProc, &wm->info, MMIOM_CLOSE, uFlags, 0, FALSE);
//
//     MMIO_SetBuffer(wm, NULL, 0, 0);
//
//     wm->ioProc->count--;
//
//     if (wm->bTmpIOProc)
// 	MMIO_InstallIOProc(wm->info.fccIOProc, wm->ioProc->pIOProc,
//                            MMIO_REMOVEPROC, wm->ioProc->is_unicode);
//
//     MMIO_Destroy(wm);
//
//     return result;
// }
//
// /**************************************************************************
//  * 				mmioRead	       	[WINMM.@]
//  */
// LONG WINAPI mmioRead(HMMIO hmmio, HPSTR pch, LONG cch)
// {
//     LPWINE_MMIO	wm;
//     LONG 	count;
//
//     TRACE("(%p, %p, %d);\n", hmmio, pch, cch);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return -1;
//
//     /* unbuffered case first */
//     if (!wm->info.pchBuffer)
// 	return send_message(wm->ioProc, &wm->info, MMIOM_READ, (LPARAM)pch, cch, FALSE);
//
//     /* first try from current buffer */
//     if (wm->info.pchNext != wm->info.pchEndRead) {
// 	count = wm->info.pchEndRead - wm->info.pchNext;
// 	if (count > cch || count < 0) count = cch;
// 	memcpy(pch, wm->info.pchNext, count);
// 	wm->info.pchNext += count;
// 	pch += count;
// 	cch -= count;
//     } else
// 	count = 0;
//
//     if (cch && (wm->info.fccIOProc != FOURCC_MEM)) {
// 	assert(wm->info.cchBuffer);
//
// 	while (cch) {
// 	    LONG size;
//
// 	    size = MMIO_GrabNextBuffer(wm, TRUE);
// 	    if (size <= 0) break;
// 	    if (size > cch) size = cch;
// 	    memcpy(pch, wm->info.pchBuffer, size);
// 	    wm->info.pchNext += size;
// 	    pch += size;
// 	    cch -= size;
// 	    count += size;
// 	}
//     }
//
//     TRACE("count=%d\n", count);
//     return count;
// }
//
// /**************************************************************************
//  * 				mmioWrite      		[WINMM.@]
//  */
// LONG WINAPI mmioWrite(HMMIO hmmio, HPCSTR pch, LONG cch)
// {
//     LPWINE_MMIO	wm;
//     LONG	count;
//
//     TRACE("(%p, %p, %d);\n", hmmio, pch, cch);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return -1;
//
//     if (wm->info.cchBuffer) {
// 	LONG	bytesW = 0;
//
//         count = 0;
//         while (cch) {
//             if (wm->info.pchNext != wm->info.pchEndWrite) {
//                 count = wm->info.pchEndWrite - wm->info.pchNext;
//                 if (count > cch || count < 0) count = cch;
//                 memcpy(wm->info.pchNext, pch, count);
//                 wm->info.pchNext += count;
//                 pch += count;
//                 cch -= count;
//                 bytesW += count;
//                 wm->info.dwFlags |= MMIO_DIRTY;
// 	    } else {
//                 if (wm->info.fccIOProc == FOURCC_MEM) {
//                     if (wm->info.adwInfo[0]) {
//                         /* from where would we get the memory handle? */
//                         FIXME("memory file expansion not implemented!\n");
//                         break;
// 		    } else break;
//                 }
//             }
//
//             if (wm->info.pchNext == wm->info.pchEndWrite)
//             {
//                 MMIO_Flush(wm, MMIO_EMPTYBUF);
//                 MMIO_GrabNextBuffer(wm, FALSE);
//             }
//             else break;
//         }
// 	count = bytesW;
//     } else {
// 	count = send_message(wm->ioProc, &wm->info, MMIOM_WRITE, (LPARAM)pch, cch, FALSE);
// 	wm->info.lBufOffset = wm->info.lDiskOffset;
//     }
//
//     TRACE("bytes written=%d\n", count);
//     return count;
// }
//
// /**************************************************************************
//  * 				mmioSeek		[WINMM.@]
//  */
// LONG WINAPI mmioSeek(HMMIO hmmio, LONG lOffset, INT iOrigin)
// {
//     LPWINE_MMIO	wm;
//     LONG 	offset;
//
//     TRACE("(%p, %08X, %d);\n", hmmio, lOffset, iOrigin);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     /* not buffered, direct seek on file */
//     if (!wm->info.pchBuffer)
// 	return send_message(wm->ioProc, &wm->info, MMIOM_SEEK, lOffset, iOrigin, FALSE);
//
//     switch (iOrigin) {
//     case SEEK_SET:
// 	offset = lOffset;
// 	break;
//     case SEEK_CUR:
// 	offset = wm->info.lBufOffset + (wm->info.pchNext - wm->info.pchBuffer) + lOffset;
// 	break;
//     case SEEK_END:
// 	offset = ((wm->info.fccIOProc == FOURCC_MEM)? wm->info.cchBuffer : wm->dwFileSize) - lOffset;
// 	break;
//     default:
// 	return -1;
//     }
//
//     if (offset && offset >= wm->dwFileSize && wm->info.fccIOProc != FOURCC_MEM) {
//         /* should check that write mode exists */
//         if (MMIO_Flush(wm, 0) != MMSYSERR_NOERROR)
//             return -1;
//         wm->info.lBufOffset = offset;
//         wm->info.pchEndRead = wm->info.pchBuffer;
//         wm->info.pchEndWrite = wm->info.pchBuffer + wm->info.cchBuffer;
//         if ((wm->info.dwFlags & MMIO_RWMODE) == MMIO_READ) {
//             wm->info.lDiskOffset = wm->dwFileSize;
//         }
//     } else if ((wm->info.cchBuffer > 0) &&
// 	((offset < wm->info.lBufOffset) ||
// 	 (offset >= wm->info.lBufOffset + wm->info.cchBuffer) ||
// 	 !wm->bBufferLoaded)) {
//         /* stay in same buffer ? */
//         /* some memory mapped buffers are defined with -1 as a size */
//
// 	/* condition to change buffer */
// 	if ((wm->info.fccIOProc == FOURCC_MEM) ||
// 	    MMIO_Flush(wm, 0) != MMSYSERR_NOERROR ||
// 	    /* this also sets the wm->info.lDiskOffset field */
// 	    send_message(wm->ioProc, &wm->info, MMIOM_SEEK,
//                          (offset / wm->info.cchBuffer) * wm->info.cchBuffer,
//                          SEEK_SET, FALSE) == -1)
// 	    return -1;
// 	MMIO_GrabNextBuffer(wm, TRUE);
//     }
//
//     wm->info.pchNext = wm->info.pchBuffer + (offset - wm->info.lBufOffset);
//
//     TRACE("=> %d\n", offset);
//     return offset;
// }
//
// /**************************************************************************
//  * 				mmioGetInfo	       	[WINMM.@]
//  */
// MMRESULT WINAPI mmioGetInfo(HMMIO hmmio, MMIOINFO* lpmmioinfo, UINT uFlags)
// {
//     LPWINE_MMIO		wm;
//
//     TRACE("(%p,%p,0x%08x)\n",hmmio,lpmmioinfo,uFlags);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     *lpmmioinfo = wm->info;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				mmioSetInfo    		[WINMM.@]
//  */
// MMRESULT WINAPI mmioSetInfo(HMMIO hmmio, const MMIOINFO* lpmmioinfo, UINT uFlags)
// {
//     LPWINE_MMIO		wm;
//
//     TRACE("(%p,%p,0x%08x)\n",hmmio,lpmmioinfo,uFlags);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     /* check pointers coherence */
//     if (lpmmioinfo->pchNext < wm->info.pchBuffer ||
// 	lpmmioinfo->pchNext > wm->info.pchBuffer + wm->info.cchBuffer ||
// 	lpmmioinfo->pchEndRead < wm->info.pchBuffer ||
// 	lpmmioinfo->pchEndRead > wm->info.pchBuffer + wm->info.cchBuffer ||
// 	lpmmioinfo->pchEndWrite < wm->info.pchBuffer ||
// 	lpmmioinfo->pchEndWrite > wm->info.pchBuffer + wm->info.cchBuffer)
// 	return MMSYSERR_INVALPARAM;
//
//     wm->info.pchNext = lpmmioinfo->pchNext;
//     wm->info.pchEndRead = lpmmioinfo->pchEndRead;
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
// * 				mmioSetBuffer		[WINMM.@]
// */
// MMRESULT WINAPI mmioSetBuffer(HMMIO hmmio, LPSTR pchBuffer, LONG cchBuffer, UINT uFlags)
// {
//     LPWINE_MMIO		wm;
//
//     TRACE("(hmmio=%p, pchBuf=%p, cchBuf=%d, uFlags=%#08x)\n",
// 	  hmmio, pchBuffer, cchBuffer, uFlags);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMIO_SetBuffer(wm, pchBuffer, cchBuffer, uFlags);
// }
//
// /**************************************************************************
//  * 				mmioFlush      		[WINMM.@]
//  */
// MMRESULT WINAPI mmioFlush(HMMIO hmmio, UINT uFlags)
// {
//     LPWINE_MMIO		wm;
//
//     TRACE("(%p, %04X)\n", hmmio, uFlags);
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return MMIO_Flush(wm, uFlags);
// }
//
// /**************************************************************************
//  * 				mmioAdvance      	[WINMM.@]
//  */
// MMRESULT WINAPI mmioAdvance(HMMIO hmmio, MMIOINFO* lpmmioinfo, UINT uFlags)
// {
//     LPWINE_MMIO		wm;
//
//     TRACE("hmmio=%p, lpmmioinfo=%p, uFlags=%04X\n", hmmio, lpmmioinfo, uFlags);
//
//     /* NOTE: mmioAdvance16 heavily relies on parameters from lpmmioinfo we're using
//      * here. be sure if you change something here to check mmioAdvance16 as well
//      */
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     if (!wm->info.cchBuffer)
// 	return MMIOERR_UNBUFFERED;
//
//     if (uFlags != MMIO_READ && uFlags != MMIO_WRITE)
// 	return MMSYSERR_INVALPARAM;
//
//     if (uFlags == MMIO_WRITE && (lpmmioinfo->dwFlags & MMIO_DIRTY))
//     {
//         send_message(wm->ioProc, &wm->info, MMIOM_SEEK, lpmmioinfo->lBufOffset, SEEK_SET, FALSE);
//         send_message(wm->ioProc, &wm->info, MMIOM_WRITE, (LPARAM)lpmmioinfo->pchBuffer,
//                      lpmmioinfo->pchNext - lpmmioinfo->pchBuffer, FALSE);
//         lpmmioinfo->dwFlags &= ~MMIO_DIRTY;
//     }
//     if (MMIO_Flush(wm, 0) != MMSYSERR_NOERROR)
// 	return MMIOERR_CANNOTWRITE;
//
//     if (lpmmioinfo) {
// 	wm->dwFileSize = max(wm->dwFileSize, lpmmioinfo->lBufOffset +
//                              (lpmmioinfo->pchNext - lpmmioinfo->pchBuffer));
//     }
//     MMIO_GrabNextBuffer(wm, uFlags == MMIO_READ);
//
//     if (lpmmioinfo) {
// 	lpmmioinfo->pchNext = lpmmioinfo->pchBuffer;
// 	lpmmioinfo->pchEndRead  = lpmmioinfo->pchBuffer +
// 	    (wm->info.pchEndRead - wm->info.pchBuffer);
// 	lpmmioinfo->pchEndWrite = lpmmioinfo->pchBuffer +
// 	    (wm->info.pchEndWrite - wm->info.pchBuffer);
// 	lpmmioinfo->lDiskOffset = wm->info.lDiskOffset;
// 	lpmmioinfo->lBufOffset = wm->info.lBufOffset;
//     }
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				mmioStringToFOURCCA	[WINMM.@]
//  */
// FOURCC WINAPI mmioStringToFOURCCA(LPCSTR sz, UINT uFlags)
// {
//     CHAR cc[4];
//     int i = 0;
//
//     for (i = 0; i < 4 && sz[i]; i++) {
// 	if (uFlags & MMIO_TOUPPER) {
// 	    cc[i] = toupper(sz[i]);
// 	} else {
// 	    cc[i] = sz[i];
// 	}
//     }
//
//     /* Pad with spaces */
//     while (i < 4) cc[i++] = ' ';
//
//     TRACE("Got '%.4s'\n",cc);
//     return mmioFOURCC(cc[0],cc[1],cc[2],cc[3]);
// }
//
// /**************************************************************************
//  * 				mmioStringToFOURCCW	[WINMM.@]
//  */
// FOURCC WINAPI mmioStringToFOURCCW(LPCWSTR sz, UINT uFlags)
// {
//     char	szA[4];
//
//     WideCharToMultiByte( CP_ACP, 0, sz, 4, szA, sizeof(szA), NULL, NULL );
//     return mmioStringToFOURCCA(szA,uFlags);
// }
//
// /**************************************************************************
//  * 				mmioInstallIOProcA	   [WINMM.@]
//  */
// LPMMIOPROC WINAPI mmioInstallIOProcA(FOURCC fccIOProc,
// 				     LPMMIOPROC pIOProc, DWORD dwFlags)
// {
//     return MMIO_InstallIOProc(fccIOProc, pIOProc, dwFlags, FALSE);
// }
//
// /**************************************************************************
//  * 				mmioInstallIOProcW	   [WINMM.@]
//  */
// LPMMIOPROC WINAPI mmioInstallIOProcW(FOURCC fccIOProc,
// 				     LPMMIOPROC pIOProc, DWORD dwFlags)
// {
//     return MMIO_InstallIOProc(fccIOProc, pIOProc, dwFlags, TRUE);
// }
//
// /******************************************************************
//  *		MMIO_SendMessage
//  *
//  *
//  */
// static LRESULT  MMIO_SendMessage(HMMIO hmmio, UINT uMessage, LPARAM lParam1,
//                                  LPARAM lParam2, BOOL is_unicode)
// {
//     LPWINE_MMIO		wm;
//
//     TRACE("(%p, %u, %ld, %ld, %s)\n", hmmio, uMessage, lParam1, lParam2, is_unicode ? "unicode" : "ansi");
//
//     if (uMessage < MMIOM_USER)
// 	return MMSYSERR_INVALPARAM;
//
//     if ((wm = MMIO_Get(hmmio)) == NULL)
// 	return MMSYSERR_INVALHANDLE;
//
//     return send_message(wm->ioProc, &wm->info, uMessage, lParam1, lParam2, is_unicode);
// }
//
// /**************************************************************************
//  * 				mmioSendMessage		[WINMM.@]
//  */
// LRESULT WINAPI mmioSendMessage(HMMIO hmmio, UINT uMessage,
// 			       LPARAM lParam1, LPARAM lParam2)
// {
//     return MMIO_SendMessage(hmmio, uMessage, lParam1, lParam2, FALSE);
// }
//
// /**************************************************************************
//  * 				mmioDescend         	[WINMM.@]
//  */
// MMRESULT WINAPI mmioDescend(HMMIO hmmio, LPMMCKINFO lpck,
//                             const MMCKINFO* lpckParent, UINT uFlags)
// {
//     DWORD		dwOldPos;
//     FOURCC		srchCkId;
//     FOURCC		srchType;
//
//     TRACE("(%p, %p, %p, %04X);\n", hmmio, lpck, lpckParent, uFlags);
//
//     if (lpck == NULL)
// 	return MMSYSERR_INVALPARAM;
//
//     dwOldPos = mmioSeek(hmmio, 0, SEEK_CUR);
//     TRACE("dwOldPos=%d\n", dwOldPos);
//
//     if (lpckParent != NULL) {
// 	TRACE("seek inside parent at %d !\n", lpckParent->dwDataOffset);
// 	/* EPP: was dwOldPos = mmioSeek(hmmio,lpckParent->dwDataOffset,SEEK_SET); */
// 	if (dwOldPos < lpckParent->dwDataOffset ||
// 	    dwOldPos >= lpckParent->dwDataOffset + lpckParent->cksize) {
// 	    WARN("outside parent chunk\n");
// 	    return MMIOERR_CHUNKNOTFOUND;
// 	}
//     }
//
//     /* The SDK docu says 'ckid' is used for all cases. Real World
//      * examples disagree -Marcus,990216.
//      */
//
//     srchCkId = 0;
//     srchType = 0;
//
//     /* find_chunk looks for 'ckid' */
//     if (uFlags & MMIO_FINDCHUNK)
// 	srchCkId = lpck->ckid;
//
//     /* find_riff and find_list look for 'fccType' */
//     if (uFlags & MMIO_FINDLIST)
//     {
// 	srchCkId = FOURCC_LIST;
//         srchType = lpck->fccType;
//     }
//
//     if (uFlags & MMIO_FINDRIFF)
//     {
// 	srchCkId = FOURCC_RIFF;
//         srchType = lpck->fccType;
//     }
//
//     TRACE("searching for %4.4s.%4.4s\n",
//           (LPCSTR)&srchCkId, srchType ? (LPCSTR)&srchType : "any");
//
//     while (TRUE)
//     {
//         LONG ix;
//
//         ix = mmioRead(hmmio, (LPSTR)lpck, 3 * sizeof(DWORD));
//         if (ix < 0 || ix < 2*sizeof(DWORD))
//         {
//             mmioSeek(hmmio, dwOldPos, SEEK_SET);
//             WARN("return ChunkNotFound\n");
//             return MMIOERR_CHUNKNOTFOUND;
//         }
//
//         lpck->dwDataOffset = dwOldPos + 2 * sizeof(DWORD);
//         TRACE("ckid=%4.4s fcc=%4.4s cksize=%08X !\n",
//               (LPCSTR)&lpck->ckid,
//               srchType ? (LPCSTR)&lpck->fccType:"<na>",
//               lpck->cksize);
//         if ( (!srchCkId || (srchCkId == lpck->ckid)) &&
//              (!srchType || (srchType == lpck->fccType)) )
//             break;
//
//         dwOldPos = lpck->dwDataOffset + ((lpck->cksize + 1) & ~1);
//         mmioSeek(hmmio, dwOldPos, SEEK_SET);
//     }
//
//     lpck->dwFlags = 0;
//     /* If we were looking for RIFF/LIST chunks, the final file position
//      * is after the chunkid. If we were just looking for the chunk
//      * it is after the cksize. So add 4 in RIFF/LIST case.
//      */
//     if (lpck->ckid == FOURCC_RIFF || lpck->ckid == FOURCC_LIST)
// 	mmioSeek(hmmio, lpck->dwDataOffset + sizeof(DWORD), SEEK_SET);
//     else
//     {
// 	mmioSeek(hmmio, lpck->dwDataOffset, SEEK_SET);
// 	lpck->fccType = 0;
//     }
//     TRACE("lpck: ckid=%.4s, cksize=%d, dwDataOffset=%d fccType=%08X (%.4s)!\n",
// 	  (LPSTR)&lpck->ckid, lpck->cksize, lpck->dwDataOffset,
// 	  lpck->fccType, srchType?(LPSTR)&lpck->fccType:"");
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				mmioAscend     		[WINMM.@]
//  */
// MMRESULT WINAPI mmioAscend(HMMIO hmmio, LPMMCKINFO lpck, UINT uFlags)
// {
//     TRACE("(%p, %p, %04X);\n", hmmio, lpck, uFlags);
//
//     if (lpck->dwFlags & MMIO_DIRTY) {
// 	DWORD	dwOldPos, dwNewSize;
//
// 	TRACE("Chunk is dirty, checking if chunk's size is correct\n");
// 	dwOldPos = mmioSeek(hmmio, 0, SEEK_CUR);
// 	TRACE("dwOldPos=%d lpck->dwDataOffset = %d\n", dwOldPos, lpck->dwDataOffset);
// 	dwNewSize = dwOldPos - lpck->dwDataOffset;
// 	if (dwNewSize != lpck->cksize) {
// 	    TRACE("Nope: lpck->cksize=%d dwNewSize=%d\n", lpck->cksize, dwNewSize);
// 	    lpck->cksize = dwNewSize;
//
// 	    /* pad odd size with 0 */
// 	    if (dwNewSize & 1) {
// 		char ch = 0;
// 		mmioWrite(hmmio, &ch, 1);
// 	    }
// 	    mmioSeek(hmmio, lpck->dwDataOffset - sizeof(DWORD), SEEK_SET);
// 	    mmioWrite(hmmio, (LPSTR)&dwNewSize, sizeof(DWORD));
// 	}
// 	lpck->dwFlags = 0;
//     }
//
//     mmioSeek(hmmio, lpck->dwDataOffset + ((lpck->cksize + 1) & ~1), SEEK_SET);
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 			mmioCreateChunk				[WINMM.@]
//  */
// MMRESULT WINAPI mmioCreateChunk(HMMIO hmmio, MMCKINFO* lpck, UINT uFlags)
// {
//     DWORD	dwOldPos;
//     LONG 	size;
//     LONG 	ix;
//
//     TRACE("(%p, %p, %04X);\n", hmmio, lpck, uFlags);
//
//     dwOldPos = mmioSeek(hmmio, 0, SEEK_CUR);
//     TRACE("dwOldPos=%d\n", dwOldPos);
//
//     if (uFlags == MMIO_CREATELIST)
// 	lpck->ckid = FOURCC_LIST;
//     else if (uFlags == MMIO_CREATERIFF)
// 	lpck->ckid = FOURCC_RIFF;
//
//     TRACE("ckid=%.4s\n", (LPSTR)&lpck->ckid);
//
//     size = 2 * sizeof(DWORD);
//     lpck->dwDataOffset = dwOldPos + size;
//
//     if (lpck->ckid == FOURCC_RIFF || lpck->ckid == FOURCC_LIST)
// 	size += sizeof(DWORD);
//     lpck->dwFlags = MMIO_DIRTY;
//
//     ix = mmioWrite(hmmio, (LPSTR)lpck, size);
//     TRACE("after mmioWrite ix = %d req = %d, errno = %d\n", ix, size, errno);
//     if (ix != size) {
// 	mmioSeek(hmmio, dwOldPos, SEEK_SET);
// 	WARN("return CannotWrite\n");
// 	return MMIOERR_CANNOTWRITE;
//     }
//
//     return MMSYSERR_NOERROR;
// }
//
// /**************************************************************************
//  * 				mmioRenameA    			[WINMM.@]
//  */
// MMRESULT WINAPI mmioRenameA(LPCSTR szFileName, LPCSTR szNewFileName,
//                             const MMIOINFO* lpmmioinfo, DWORD dwFlags)
// {
//     struct IOProcList*  ioProc = NULL;
//     struct IOProcList   tmp;
//     FOURCC              fcc;
//
//     TRACE("('%s', '%s', %p, %08X);\n",
// 	  debugstr_a(szFileName), debugstr_a(szNewFileName), lpmmioinfo, dwFlags);
//
//     /* If both params are NULL, then parse the file name */
//     if (lpmmioinfo && lpmmioinfo->fccIOProc == 0 && lpmmioinfo->pIOProc == NULL)
//     {
// 	fcc = MMIO_ParseExtA(szFileName);
//         if (fcc) ioProc = MMIO_FindProcNode(fcc);
//     }
//
//     /* Handle any unhandled/error case from above. Assume DOS file */
//     if (!lpmmioinfo || (lpmmioinfo->fccIOProc == 0 && lpmmioinfo->pIOProc == NULL && ioProc == NULL))
// 	ioProc = MMIO_FindProcNode(FOURCC_DOS);
//     /* if just the four character code is present, look up IO proc */
//     else if (lpmmioinfo->pIOProc == NULL)
//         ioProc = MMIO_FindProcNode(lpmmioinfo->fccIOProc);
//     else /* use relevant ioProc */
//     {
//         ioProc = &tmp;
//         tmp.fourCC = lpmmioinfo->fccIOProc;
//         tmp.pIOProc = lpmmioinfo->pIOProc;
//         tmp.is_unicode = FALSE;
//         tmp.count = 1;
//     }
//
//     /* FIXME: should we actually pass lpmmioinfo down the drain ???
//      * or make a copy of it because it's const ???
//      */
//     return send_message(ioProc, (MMIOINFO*)lpmmioinfo, MMIOM_RENAME,
//                         (LPARAM)szFileName, (LPARAM)szNewFileName, FALSE);
// }
//
// /**************************************************************************
//  * 				mmioRenameW    			[WINMM.@]
//  */
// MMRESULT WINAPI mmioRenameW(LPCWSTR szFileName, LPCWSTR szNewFileName,
//                             const MMIOINFO* lpmmioinfo, DWORD dwFlags)
// {
//     LPSTR	szFn = NULL;
//     LPSTR	sznFn = NULL;
//     UINT	ret = MMSYSERR_NOMEM;
//     INT         len;
//
//     if (szFileName)
//     {
//         len = WideCharToMultiByte( CP_ACP, 0, szFileName, -1, NULL, 0, NULL, NULL );
//         szFn = HeapAlloc( GetProcessHeap(), 0, len );
//         if (!szFn) goto done;
//         WideCharToMultiByte( CP_ACP, 0, szFileName, -1, szFn, len, NULL, NULL );
//     }
//     if (szNewFileName)
//     {
//         len = WideCharToMultiByte( CP_ACP, 0, szNewFileName, -1, NULL, 0, NULL, NULL );
//         sznFn = HeapAlloc( GetProcessHeap(), 0, len );
//         if (!sznFn) goto done;
//         WideCharToMultiByte( CP_ACP, 0, szNewFileName, -1, sznFn, len, NULL, NULL );
//     }
//
//     ret = mmioRenameA(szFn, sznFn, lpmmioinfo, dwFlags);
//
// done:
//     HeapFree(GetProcessHeap(),0,szFn);
//     HeapFree(GetProcessHeap(),0,sznFn);
//     return ret;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
