use crate::prelude::*;
use core::ffi::c_void;
/// Reads a chunk of `size` bytes into a descriptor field of `cap` bytes, skipping what does
/// not fit. Diverges from the C, which read the chunk's declared size straight into the field
/// -- an oversized `guid`, `name`, `file` or `UNAM` chunk ran over the DMUS_OBJECTDESC.
unsafe fn read_field(stm: *mut IStream, dst: *mut core::ffi::c_void, cap: usize, size: DWORD) {
    let take = (size as usize).min(cap);
    IStream_Read(stm, dst, take as ULONG, core::ptr::null_mut());
    if (size as usize) > take {
        let mut rest: LARGE_INTEGER = core::mem::zeroed();
        rest.QuadPart = (size as usize - take) as LONGLONG;
        IStream_Seek(stm, rest, STREAM_SEEK_CUR as DWORD, core::ptr::null_mut());
    }
}

#[no_mangle]
pub unsafe extern "C" fn IDirectMusicUtils_IPersistStream_ParseDescGeneric(pChunk: *mut DMUS_PRIVATE_CHUNK, pStm: *mut IStream, pDesc: LPDMUS_OBJECTDESC) -> HRESULT {
    match (*pChunk).fccID {
        DMUS_FOURCC_GUID_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_OBJECT;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).guidObject) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).guidObject), (*pChunk).dwSize);
        }
        DMUS_FOURCC_DATE_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_DATE;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).ftDate) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).ftDate), (*pChunk).dwSize);
        }
        DMUS_FOURCC_NAME_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_NAME;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).wszName) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).wszName), (*pChunk).dwSize);
        }
        DMUS_FOURCC_FILE_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_FILENAME;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).wszFileName) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).wszFileName), (*pChunk).dwSize);
        }
        DMUS_FOURCC_VERSION_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_VERSION;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).vVersion) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).vVersion), (*pChunk).dwSize);
        }
        DMUS_FOURCC_CATEGORY_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_CATEGORY;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).wszCategory) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).wszCategory), (*pChunk).dwSize);
        }
        _ => {
            return S_FALSE;
        }
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn IDirectMusicUtils_IPersistStream_ParseUNFOGeneric(pChunk: *mut DMUS_PRIVATE_CHUNK, pStm: *mut IStream, pDesc: LPDMUS_OBJECTDESC) -> HRESULT {
    let mut liMove: LARGE_INTEGER = core::mem::zeroed();
    match (*pChunk).fccID {
        1296125513 /* mmioFOURCC('I','N','A','M') */ | DMUS_FOURCC_UNAM_CHUNK => {
            (*pDesc).dwValidData |= DMUS_OBJ_NAME;
            read_field(pStm, core::ptr::addr_of_mut!((*pDesc).wszName) as *mut core::ffi::c_void, core::mem::size_of_val(&(*pDesc).wszName), (*pChunk).dwSize);
        }
        1414676809 /* mmioFOURCC('I','A','R','T') */ | DMUS_FOURCC_UART_CHUNK => {
            liMove.QuadPart = (*pChunk).dwSize as LONGLONG;
            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
        }
        1347371849 /* mmioFOURCC('I','C','O','P') */ | DMUS_FOURCC_UCOP_CHUNK => {
            liMove.QuadPart = (*pChunk).dwSize as LONGLONG;
            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
        }
        1245860681 /* mmioFOURCC('I','S','B','J') */ | DMUS_FOURCC_USBJ_CHUNK => {
            liMove.QuadPart = (*pChunk).dwSize as LONGLONG;
            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
        }
        1414349641 /* mmioFOURCC('I','C','M','T') */ | DMUS_FOURCC_UCMT_CHUNK => {
            liMove.QuadPart = (*pChunk).dwSize as LONGLONG;
            IStream_Seek(pStm, liMove, STREAM_SEEK_CUR, core::ptr::null_mut());
        }
        _ => {
            /* not handled */
            return S_FALSE;
        }
    }
    return S_OK;
}
