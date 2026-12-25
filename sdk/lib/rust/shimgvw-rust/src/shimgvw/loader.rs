use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_E2269F8F46B0: [WCHAR; 6] = [0x002A, 0x002E, 0x0043, 0x0055, 0x0052, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// `using namespace Gdiplus;` has no Rust equivalent; the Gdiplus names are resolved by the caller.
// `#define HResultFromWin32 SHIMGVW_HResultFromWin32` is a function-alias macro, so it is not emitted.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct IMAGESTATS {
    pub w: UINT,
    pub h: UINT,
    pub bpp: BYTE,
}

// `class BitmapInfoHeader : public BITMAPINFOHEADER` adds no data members, so its layout is
// BITMAPINFOHEADER. Its constructors and `Initialize` are member functions and are lowered separately.
pub type BitmapInfoHeader = BITMAPINFOHEADER;

// loader.cpp declares it between <pshpack1.h> and <poppack.h>: 1-byte packed.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub union PNGSIGNATURE {
    pub number: UINT64,
    pub bytes: [BYTE; 8],
}

// loader.cpp declares it between <pshpack1.h> and <poppack.h>: 1-byte packed.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct PNGCHUNKHEADER {
    pub length: UINT,
    pub type_: UINT,
}

// loader.cpp declares it between <pshpack1.h> and <poppack.h>: 1-byte packed.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct PNGCHUNKFOOTER {
    pub crc: UINT,
}

// loader.cpp declares it between <pshpack1.h> and <poppack.h>: 1-byte packed.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct PNGIHDR {
    pub w: UINT,
    pub h: UINT,
    pub depth: BYTE,
    pub type_: BYTE,
    pub compression: BYTE,
    pub filter: BYTE,
    pub interlace: BYTE,
}

// loader.cpp declares it between <pshpack1.h> and <poppack.h>: 1-byte packed.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct PNGSIGANDIHDR {
    pub sig: PNGSIGNATURE,
    pub chunkheader: PNGCHUNKHEADER,
    pub ihdr: PNGIHDR,
    pub chunkfooter: PNGCHUNKFOOTER,
}

// loader.cpp declares it between <pshpack1.h> and <poppack.h>: 1-byte packed.
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct PNGFOOTER {
    pub chunkheader: PNGCHUNKHEADER,
    pub footer: PNGCHUNKFOOTER,
}
unsafe extern "C" fn Read(hFile: HANDLE, Buffer: *mut core::ffi::c_void, Size: DWORD) -> HRESULT {
    let mut Transferred: DWORD = 0;
    if ReadFile(hFile, Buffer, Size, core::ptr::addr_of_mut!(Transferred), core::ptr::null_mut()) == 0 {
        return HResultFromWin32(GetLastError());
    }
    return if Size == Transferred { S_OK } else { HResultFromWin32(ERROR_HANDLE_EOF) };
}

unsafe extern "C" fn IsPngSignature(buffer: *const core::ffi::c_void) -> bool {
    let p: *const u8 = buffer as *const u8;
    *p.add(0) == 0x89
        && *p.add(1) == 'P' as u8
        && *p.add(2) == 'N' as u8
        && *p.add(3) == 'G' as u8
        && *p.add(4) == 0x0D
        && *p.add(5) == 0x0A
        && *p.add(6) == 0x1A
        && *p.add(7) == 0x0A
}

unsafe extern "C" fn IsPngSignature_2(buffer: *const core::ffi::c_void, size: SIZE_T) -> bool {
    return size >= (core::mem::size_of::<PNGSIGNATURE>()) as _ && IsPngSignature(buffer);
}

unsafe extern "C" fn GetPngBppFromIHDRData(buffer: *const core::ffi::c_void) -> BYTE {
    static CHANNELS: [BYTE; 7] = [1, 0, 3, 1, 2, 0, 4];
    let p: *const BYTE = buffer as *const BYTE;
    let depth: BYTE = *p.add(8);
    let type_: BYTE = *p.add(8 + 1);
    if depth <= 16 && type_ <= 6 {
        ((CHANNELS[type_ as usize] as u32 * depth as u32) as BYTE)
    } else {
        0
    }
}

unsafe extern "C" fn GetInfoFromPng(file: *const core::ffi::c_void, size: SIZE_T, info: *mut IMAGESTATS) -> bool {
    C_ASSERT!(core::mem::size_of::<PNGSIGNATURE>() == 8);
    C_ASSERT!(core::mem::size_of::<PNGSIGANDIHDR>() == 8 + (4 + 4 + (4 + 4 + 5) + 4));

    if (size as usize) > core::mem::size_of::<PNGSIGANDIHDR>() + core::mem::size_of::<PNGFOOTER>() && IsPngSignature(file) {
        let PNGIHDRSIG: u32 = 0x52444849; // Note: Big endian
        let chunkhdr: *const u32 = (file as *const u8).add(core::mem::size_of::<PNGSIGNATURE>() as usize) as *const u32;
        if (BigToHost32!(*chunkhdr.add(0 as usize)) as usize) >= core::mem::size_of::<PNGIHDR>()
            && *chunkhdr.add(1 as usize) == PNGIHDRSIG
        {
            (*info).w = BigToHost32!(*chunkhdr.add(2 as usize));
            (*info).h = BigToHost32!(*chunkhdr.add(3 as usize));
            (*info).bpp = GetPngBppFromIHDRData(chunkhdr.add(2 as usize) as *const core::ffi::c_void);
            return (*info).bpp != 0;
        }
    }
    false
}

/// `BitmapInfoHeader(const void*)`, i.e. `BitmapInfoHeader::Initialize`: a BITMAPINFOHEADER
/// copied from `pbmiHeader`, or widened from a BITMAPCOREHEADER. Hand-ported: the bought
/// translation never emitted the member function its comment said was "lowered separately".
unsafe fn BitmapInfoHeader_from(pbmiHeader: *const core::ffi::c_void) -> BitmapInfoHeader {
    let mut this: BITMAPINFOHEADER = core::mem::zeroed();
    let bih = pbmiHeader as *const BITMAPINFOHEADER;
    if (*bih).biSize as usize >= core::mem::size_of::<BITMAPINFOHEADER>() {
        let n = core::cmp::min((*bih).biSize as usize, core::mem::size_of::<BITMAPINFOHEADER>());
        CopyMemory!(
            core::ptr::addr_of_mut!(this) as *mut core::ffi::c_void,
            bih as *const core::ffi::c_void,
            n
        );
    } else {
        // ZeroMemory(this, ..): `this` started zeroed.
        let bch = pbmiHeader as *const BITMAPCOREHEADER;
        if (*bih).biSize as usize >= core::mem::size_of::<BITMAPCOREHEADER>() {
            this.biSize = (*bch).bcSize;
            this.biWidth = (*bch).bcWidth as LONG;
            this.biHeight = (*bch).bcHeight as LONG;
            this.biPlanes = (*bch).bcPlanes;
            this.biBitCount = (*bch).bcBitCount;
            this.biCompression = BI_RGB as DWORD;
        }
    }
    this
}

unsafe extern "C" fn GetInfoFromBmp(pBitmapInfo: *const core::ffi::c_void, info: *mut IMAGESTATS) -> bool {
    let bih = BitmapInfoHeader_from(pBitmapInfo);
    (*info).w = bih.biWidth as u32;
    (*info).h = (abs((bih.biHeight as i32)) as u32);
    let mut bpp: u32 = (bih.biBitCount as u32) * (bih.biPlanes as u32);
    (*info).bpp = LOBYTE!(bpp);
    return (*info).w != 0 && bpp == ((*info).bpp as u32);
}

unsafe extern "C" fn GetInfoFromIcoBmp(pBitmapInfo: *const core::ffi::c_void, info: *mut IMAGESTATS) -> bool {
    let ret: bool = GetInfoFromBmp(pBitmapInfo, info);
    (*info).h /= 2; // Don't include mask
    return ret && (*info).h != 0;
}
#[no_mangle]
pub unsafe extern "C" fn GetExtraExtensionsGdipList() -> PCWSTR {
    return CPP_COM_WSTR_E2269F8F46B0.as_ptr(); // "*.FOO;*.BAR" etc.
}

unsafe extern "C" fn OverrideFileContent(hMem: *mut HGLOBAL, Size: *mut DWORD) {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct ICOHDR { Sig: u16, Type: u16, Count: u16 }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct ICOENTRY { w: u8, h: u8, pal: u8, null: u8, planes: u16, bpp: u16, size: u32, offset: u32 }

    let buffer: PBYTE = GlobalLock(*hMem) as PBYTE;
    if buffer.is_null() {
        return;
    }

    // TODO: We could try to load an ICO/PNG/BMP resource from a PE file here into buffer

    // ICO/CUR
    let pIcoHdr: *mut ICOHDR = buffer as *mut ICOHDR;
    if *Size > core::mem::size_of::<ICOHDR>() as u32
        && (*pIcoHdr).Sig == 0
        && (*pIcoHdr).Type > 0
        && (*pIcoHdr).Type < 3
        && (*pIcoHdr).Count != 0
    {
        let minbmp: u32 = core::mem::size_of::<BITMAPCOREHEADER>() as u32 + 1;
        let minpng: u32 = core::mem::size_of::<PNGSIGANDIHDR>() as u32;
        let minfile: u32 = min!(minbmp, minpng);
        let count: u32 = (*pIcoHdr).Count as u32;
        let entries: *mut ICOENTRY =
            pIcoHdr.add(1 as usize) as *mut ICOENTRY;
        if *Size - core::mem::size_of::<ICOHDR>() as u32
            > (core::mem::size_of::<ICOENTRY>() as u32 + minfile) * count
        {
            let mut best: u64 = 0;
            let mut bestindex: i32 = -1;
            // Inspect all the images and find the "best" image
            let mut i: u32 = 0;
            while i < count {
                let mut valid: i32 = (FALSE as i32);
                let mut info: IMAGESTATS = core::mem::zeroed();
                let data: *const u8 =
                    buffer.add((*entries.add(i as usize)).offset as usize) as *const u8;
                if IsPngSignature_2((data).cast(), (*entries.add(i as usize)).size as SIZE_T) {
                    valid = GetInfoFromPng(
                        (data).cast(),
                        ((*entries.add(i as usize)).size) as SIZE_T,
                        core::ptr::addr_of_mut!(info),
                    ) as i32;
                } else {
                    valid = GetInfoFromIcoBmp((data).cast(), core::ptr::addr_of_mut!(info)) as i32;
                }

                if valid != 0 {
                    // Note: This treats bpp as more important compared to LookupIconIdFromDirectoryEx
                    let score: u64 = (info.w as u64)
                        * (info.h as u64)
                        * (info.bpp as u64);
                    if score > best {
                        best = score;
                        bestindex = i as i32;
                    }
                }
                i += 1;
            }
            if bestindex >= 0 {
                if (*pIcoHdr).Type == 2 {
                    // GDI+ does not support .cur files, convert to .ico
                    (*pIcoHdr).Type = 1;
                }
                // Place the best image first, GDI+ will return the first image
                let temp: ICOENTRY = *entries.add(0 as usize);
                *entries.add(0 as usize) = *entries.add(bestindex as usize);
                *entries.add(bestindex as usize) = temp;
            }
        }
    }

    GlobalUnlock(*hMem);
}

unsafe extern "C" fn LoadImageFromStream(pStream: *mut IStream, ppImage: *mut *mut GpImage) -> HRESULT {
    let status: Status = GdipLoadImageFromStream(pStream, ppImage);
    return HResultFromGdiplus(status);
}

unsafe extern "C" fn LoadImageFromFileHandle(hFile: HANDLE, ppImage: *mut *mut GpImage) -> HRESULT {
    let mut size: DWORD = GetFileSize(hFile, core::ptr::null_mut());
    if size == 0 || size == INVALID_FILE_SIZE {
        return HResultFromWin32(ERROR_NOT_SUPPORTED);
    }

    let mut hMem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, (size) as SIZE_T);
    if hMem.is_null() {
        return HResultFromWin32(ERROR_OUTOFMEMORY);
    }
    let mut hr: HRESULT = E_FAIL;
    let mut buffer: *mut core::ffi::c_void = GlobalLock(hMem);
    if !buffer.is_null() {
        hr = Read(hFile, buffer, size);
        GlobalUnlock(hMem);
        if hr >= 0 {
            OverrideFileContent(core::ptr::addr_of_mut!(hMem), core::ptr::addr_of_mut!(size));
            let mut pStream: *mut IStream = core::ptr::null_mut();
            hr = CreateStreamOnHGlobal(hMem, (TRUE) as BOOL, core::ptr::addr_of_mut!(pStream));
            if hr >= 0 {
                // CreateStreamOnHGlobal does not know the real size, we do
                ((*(*pStream).lpVtbl).SetSize.unwrap_unchecked())(pStream, MakeULargeInteger((size) as UINT64));
                hr = LoadImageFromStream(pStream, ppImage);
                ((*(*pStream).lpVtbl).Release.unwrap_unchecked())(pStream); // Calls GlobalFree
                return hr;
            }
        }
    }
    GlobalFree(hMem);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn LoadImageFromPath(Path: LPCWSTR, ppImage: *mut *mut GpImage) -> HRESULT {
    // NOTE: GdipLoadImageFromFile locks the file.
    //       Avoid file locking by using GdipLoadImageFromStream and memory stream.

    let hFile = CreateFileW(Path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_DELETE,
                               core::ptr::null_mut(), OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, core::ptr::null_mut());
    if hFile != INVALID_HANDLE_VALUE
    {
        let hr: HRESULT = LoadImageFromFileHandle(hFile, ppImage);
        CloseHandle(hFile);
        return hr;
    }
    return HResultFromWin32(GetLastError());
}
