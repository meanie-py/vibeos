use crate::hand_types::extrachunk::*;
use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn ReadExtraChunk(extra: *const EXTRACHUNKS, ckid: FOURCC, lpData: LPVOID, size: LPLONG) -> HRESULT {
    let mut lp: LPBYTE;
    let mut cb: DWORD;
    assert!(!extra.is_null());
    assert!(!size.is_null());
    lp = ((*extra).lp).cast();
    cb = (*extra).cb;
    if !lp.is_null() {
        while cb > 0 {
            if *(lp as *mut FOURCC).add(0) == ckid {
                if !lpData.is_null() && *size > 0 {
                    memcpy(
                        lpData,
                        lp.add(2 * core::mem::size_of::<DWORD>()) as LPVOID,
                        min(
                            *(lp as LPDWORD).add(1) as usize,
                            *(size as LPDWORD) as usize,
                        ),
                    );
                }
                *(size as LPDWORD) = *(lp as LPDWORD).add(1);
                return (AVIERR_OK) as HRESULT;
            } else {
                cb = cb.wrapping_sub(
                    (*(lp as LPDWORD).add(1))
                        .wrapping_add((2 * core::mem::size_of::<DWORD>()) as DWORD),
                );
                lp = lp.add(
                    (*(lp as LPDWORD).add(1) as usize)
                        + 2 * core::mem::size_of::<DWORD>(),
                );
            }
        }
    }
    *size = 0;
    return AVIERR_NODATA;
}
#[no_mangle]
pub unsafe extern "C" fn WriteExtraChunk(extra: LPEXTRACHUNKS, ckid: FOURCC, lpData: LPCVOID, size: LONG) -> HRESULT {
    let mut lp: LPDWORD;

    assert!(!extra.is_null());
    assert!(!lpData.is_null());
    assert!(size > 0);

    lp = _recalloc(
        (*extra).lp as *mut core::ffi::c_void,
        1 as usize,
        ((*extra).cb as usize)
            .wrapping_add(size as usize)
            .wrapping_add(2 * core::mem::size_of::<DWORD>()),
    ) as LPDWORD;
    if lp.is_null() {
        return AVIERR_MEMORY;
    }

    (*extra).lp = lp as LPVOID;
    lp = (lp as LPBYTE).add((*extra).cb as usize) as LPDWORD;
    (*extra).cb = (*extra).cb.wrapping_add(
        (size as DWORD).wrapping_add((2 * core::mem::size_of::<DWORD>()) as DWORD),
    );

    *lp.add(0) = ckid;
    *lp.add(1) = size as DWORD;

    if !lpData.is_null() && size > 0 {
        memcpy(
            lp.add(2) as *mut core::ffi::c_void,
            lpData as *const core::ffi::c_void,
            size as usize,
        );
    }

    return (AVIERR_OK as LONG);
}
#[no_mangle]
pub unsafe extern "C" fn ReadChunkIntoExtra(extra: LPEXTRACHUNKS, hmmio: HMMIO, lpck: *const MMCKINFO) -> HRESULT {
    let mut lp: LPDWORD;
    let mut cb: DWORD;

    assert!(!extra.is_null());
    assert!(!hmmio.is_null());
    assert!(!lpck.is_null());

    cb = (*lpck).cksize.wrapping_add(2 * core::mem::size_of::<DWORD>() as DWORD);
    cb = cb.wrapping_add(cb & 1);

    lp = _recalloc(
        (*extra).lp as *mut core::ffi::c_void,
        1,
        (*extra).cb.wrapping_add(cb) as usize,
    ) as LPDWORD;
    if lp.is_null() {
        return AVIERR_MEMORY;
    }

    (*extra).lp = lp as LPVOID;
    lp = (lp as LPBYTE).add((*extra).cb as usize) as LPDWORD;
    (*extra).cb = (*extra).cb.wrapping_add(cb);

    *lp.add(0) = (*lpck).ckid as DWORD;
    *lp.add(1) = (*lpck).cksize;

    if (*lpck).cksize > 0 {
        if mmioSeek(hmmio, (*lpck).dwDataOffset as LONG, (SEEK_SET as LONG))
            == -1 as LONG
        {
            return AVIERR_FILEREAD;
        }
        if mmioRead(
            hmmio,
            lp.add(2) as *mut DWORD as HPSTR,
            (*lpck).cksize as LONG,
        ) != (*lpck).cksize as LONG
        {
            return AVIERR_FILEREAD;
        }
    }

    (AVIERR_OK as LONG)
}
#[no_mangle]
pub unsafe extern "C" fn FindChunkAndKeepExtras(extra: LPEXTRACHUNKS, hmmio: HMMIO, lpck: *mut MMCKINFO, lpckParent: *mut MMCKINFO, flags: UINT) -> HRESULT {
    let mut ckid: FOURCC;
    let mut fccType: FOURCC;
    let mut mmr: MMRESULT;

    assert!(!extra.is_null());
    assert!(!hmmio.is_null());
    assert!(!lpck.is_null());

    if (flags & MMIO_FINDCHUNK) != 0 {
        ckid = (*lpck).ckid;
        fccType = 0 as FOURCC;
    } else if (flags & MMIO_FINDLIST) != 0 {
        ckid = FOURCC_LIST as FOURCC;
        fccType = (*lpck).fccType;
    } else if (flags & MMIO_FINDRIFF) != 0 {
        ckid = FOURCC_RIFF as FOURCC;
        fccType = (*lpck).fccType;
    } else {
        fccType = (-(1 as i32)) as FOURCC;
        ckid = fccType;
    }

    loop {
        mmr = mmioDescend(hmmio, lpck, lpckParent, 0 as UINT);
        if mmr != MMSYSERR_NOERROR as MMRESULT {
            if flags == 0 as UINT && mmr == MMIOERR_CHUNKNOTFOUND as MMRESULT {
                return AVIERR_OK as HRESULT;
            } else {
                return AVIERR_FILEREAD as HRESULT;
            }
        }

        if (*lpck).ckid == ckid && (fccType == 0 as FOURCC || (*lpck).fccType == fccType) {
            return AVIERR_OK as HRESULT;
        }

        if (*lpck).ckid == ckidAVIPADDING
            || (*lpck).ckid == mmioFOURCC('p', 'a', 'd', 'd')
        {
            mmr = mmioAscend(hmmio, lpck, 0 as UINT);
            if mmr != MMSYSERR_NOERROR as MMRESULT {
                return AVIERR_FILEREAD as HRESULT;
            }
        } else {
            let hr: HRESULT = ReadChunkIntoExtra(extra, hmmio, lpck);
            if hr < 0 as HRESULT {
                return hr;
            }
        }
    }
}
