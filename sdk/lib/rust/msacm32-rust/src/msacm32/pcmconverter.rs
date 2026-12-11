use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub nChannels: ::core::ffi::c_int,
    pub nBits: ::core::ffi::c_int,
    pub rate: ::core::ffi::c_int,
}

static mut PCM_Formats: [C2RustUnnamed_0; 36] = [
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 48000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 96000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 96000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 96000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 96000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 96000 as ::core::ffi::c_int,
    },
    C2RustUnnamed_0 {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 24 as ::core::ffi::c_int,
        rate: 96000 as ::core::ffi::c_int,
    },
];

static mut PCM_ConvertKeepRate: [PCM_CONVERT_KEEP_RATE; 36] = unsafe {
    [
        Some(
            cvtSS88K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSM88K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMS88K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMM88K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSS816K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSM816K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMS816K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMM816K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        None,
        None,
        None,
        None,
        Some(
            cvtSS168K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSM168K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMS168K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMM168K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSS1616K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSM1616K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMS1616K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMM1616K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        None,
        None,
        None,
        None,
        Some(
            cvtSS248K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSM248K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMS248K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMM248K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSS2416K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtSM2416K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMS2416K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        Some(
            cvtMM2416K
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_uchar,
                    ::core::ffi::c_int,
                    *mut ::core::ffi::c_uchar,
                ) -> (),
        ),
        None,
        None,
        None,
        None,
    ]
};

static mut PCM_ConvertChangeRate: [PCM_CONVERT_CHANGE_RATE; 36] = unsafe {
    [
        Some(
            cvtSS88C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSM88C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMS88C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMM88C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSS816C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSM816C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMS816C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMM816C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        None,
        None,
        None,
        None,
        Some(
            cvtSS168C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSM168C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMS168C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMM168C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSS1616C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSM1616C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMS1616C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMM1616C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some(
            cvtSS2424C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtSM2424C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMS2424C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
        Some(
            cvtMM2424C
                as unsafe extern "C" fn(
                    DWORD,
                    *const ::core::ffi::c_uchar,
                    *mut DWORD,
                    DWORD,
                    *mut ::core::ffi::c_uchar,
                    *mut DWORD,
                ) -> (),
        ),
    ]
};

// NOBITMAP: empty object-like macro, no value to emit.
// WINE_DEFAULT_DEBUG_CHANNEL(msacm): debug-channel macro invocation, handled by the crate's DPRINT machinery.
// NUM_OF(a,b): function-like macro, inlined at use sites.

pub const PCM_RESAMPLE: i32 = 1;

pub type PCM_CONVERT_KEEP_RATE = Option<unsafe extern "C" fn(*const u8, i32, *mut u8)>;
pub type PCM_CONVERT_CHANGE_RATE = Option<unsafe extern "C" fn(DWORD, *const u8, *mut DWORD, DWORD, *mut u8, *mut DWORD)>;

#[repr(C)]
pub union tagAcmPcmData_cvt {
    pub cvtKeepRate: PCM_CONVERT_KEEP_RATE,
    pub cvtChangeRate: PCM_CONVERT_CHANGE_RATE,
}

#[repr(C)]
pub struct tagAcmPcmData {
    /* conversion routine, depending if rate conversion is required */
    pub cvt: tagAcmPcmData_cvt,
}
pub type AcmPcmData = tagAcmPcmData;
pub type PAcmPcmData = *mut AcmPcmData;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PCM_Formats_entry {
    pub nChannels: i32,
    pub nBits: i32,
    pub rate: i32,
}

unsafe extern "C" fn PCM_drvOpen(str: LPCSTR, adod: PACMDRVOPENDESCW) -> DWORD {
    return (adod.is_null()
        || ((*adod).fccType == ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC
            && (*adod).fccComp == ACMDRIVERDETAILS_FCCCOMP_UNDEFINED)) as ::core::ffi::c_int as DWORD;
}

unsafe extern "C" fn PCM_drvClose(dwDevID: DWORD) -> DWORD {
    // TRACE("(%d)\n", dwDevID);
    1
}

unsafe extern "C" fn PCM_GetFormatIndex(wfx: LPWAVEFORMATEX) -> DWORD {
    let mut i: u32 = 0;
    TRACE!("(%p)\n", wfx);
    while (i as usize) < ARRAY_SIZE!(PCM_Formats) as usize {
        if (*wfx).nChannels as i32 == PCM_Formats[i as usize].nChannels
            && (*wfx).nSamplesPerSec == PCM_Formats[i as usize].rate as DWORD
            && (*wfx).wBitsPerSample as i32 == PCM_Formats[i as usize].nBits
        {
            return i as DWORD;
        }
        i = i.wrapping_add(1);
    }
    return 0xFFFFFFFF;
}

unsafe extern "C" fn C816(b: u8) -> i16 {
    return ((b as i32 - 128) << 8) as i16;
}

unsafe extern "C" fn C168(s: i16) -> u8 {
    return (HIBYTE!(s) as u8) ^ (0x80 as u8);
}

unsafe extern "C" fn C248(s: ::core::ffi::c_int) -> ::core::ffi::c_uchar {
    return HIBYTE!(HIWORD!(s as DWORD)) ^ (0x80 as ::core::ffi::c_uchar);
}

unsafe extern "C" fn C2416(s: i32) -> i16 {
    (HIWORD!(s)) as i16
}

unsafe extern "C" fn R16(src: *const u8) -> i16 {
    return ((*src.offset(0 as isize) as u16)
        | ((*src.offset(1 as isize) as u16) << 8)) as i16;
}

unsafe extern "C" fn R24(src: *const u8) -> i32 {
    return (((*src.offset(0 as isize)) as i32)
        | (((*src.offset(1 as isize)) as i32) << 8)
        | (((*src.offset(2 as isize)) as i32) << 16))
        << 8;
}

unsafe extern "C" fn W16(dst: *mut u8, s: i16) {
    *dst.add(0 as usize) = LOBYTE!(s);
    *dst.add(1 as usize) = HIBYTE!(s);
}

unsafe extern "C" fn W24(dst: *mut u8, s: i32) {
    *dst.offset(0 as isize) = HIBYTE!(LOWORD!(s)) as u8;
    *dst.offset(1 as isize) = LOBYTE!(HIWORD!(s)) as u8;
    *dst.offset(2 as isize) = HIBYTE!(HIWORD!(s)) as u8;
}

unsafe extern "C" fn M24(mut l: ::core::ffi::c_int, mut r: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut sum: LONGLONG = (l + r) as LONGLONG;
    if sum > 0x7fffff00 as LONGLONG {
        sum = 0x7fffff00 as LONGLONG;
    } else if sum < -(0x7fffff00 as LONGLONG) {
        sum = -(0x7fffff00 as LONGLONG);
    }
    return sum as ::core::ffi::c_int;
}

unsafe extern "C" fn M16(mut l: i16, mut r: i16) -> i16 {
    let mut sum: i32 = l as i32 + r as i32;

    /* clip sum to saturation */
    if sum > 32767 {
        sum = 32767;
    } else if sum < -32768 {
        sum = -32768;
    }

    return sum as i16;
}

unsafe extern "C" fn M8(mut a: u8, mut b: u8) -> u8 {
    let mut l: i32 = a as i32 - 128;
    let mut r: i32 = b as i32 - 128;
    let mut sum: i32 = (l + r) + 128;

    /* clip sum to saturation */
    if sum > 0xff {
        sum = 0xff;
    } else if sum < 0 {
        sum = 0;
    }

    return sum as u8;
}

unsafe extern "C" fn cvtMM88K(src: *const u8, ns: i32, dst: *mut u8) {
    memcpy(dst as *mut core::ffi::c_void, src as *const core::ffi::c_void, ns as usize);
}

unsafe extern "C" fn cvtSS88K(src: *const u8, ns: i32, dst: *mut u8) {
    memcpy(
        dst as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        (ns * 2) as usize,
    );
}

unsafe extern "C" fn cvtMM1616K(src: *const u8, ns: i32, dst: *mut u8) {
    memcpy((dst).cast(), (src).cast(), (ns * 2) as usize);
}

unsafe extern "C" fn cvtSS1616K(src: *const u8, ns: i32, dst: *mut u8) {
    memcpy(
        dst as *mut core::ffi::c_void,
        src as *const core::ffi::c_void,
        (ns * 4) as usize,
    );
}

unsafe extern "C" fn cvtMS88K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    while ns != 0 {
        ns = ns - 1;
        *dst = *src;
        dst = dst.offset(1);
        *dst = *src;
        dst = dst.offset(1);
        src = src.offset(1);
    }
}

unsafe extern "C" fn cvtMS816K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    let mut v: i16 = 0;
    while ns != 0 {
        ns -= 1;
        let b: u8 = *src;
        src = src.add(1);
        v = C816(b);
        W16(dst, v);
        dst = dst.add(2 as usize);
        W16(dst, v);
        dst = dst.add(2 as usize);
    }
}

unsafe extern "C" fn cvtMS168K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    let mut v: u8 = 0;
    loop {
        let fresh45 = ns;
        ns = ns - 1;
        if !(fresh45 != 0) {
            break;
        }
        v = C168(R16(src));
        src = src.add(2 as usize);
        let fresh46 = dst;
        dst = dst.add(1);
        *fresh46 = v;
        let fresh47 = dst;
        dst = dst.add(1);
        *fresh47 = v;
    }
}

unsafe extern "C" fn cvtMS1616K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    let mut v: i16 = 0;
    TRACE!("(%p, %d, %p)\n", src, ns, dst);
    while ns != 0 {
        ns -= 1;
        v = R16(src);
        src = src.offset(2 as isize);
        W16(dst, v);
        dst = dst.offset(2 as isize);
        W16(dst, v);
        dst = dst.offset(2 as isize);
    }
}

unsafe extern "C" fn cvtSM88K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh65 = ns;
        ns = ns - 1;
        if !(fresh65 != 0) {
            break;
        }
        let fresh66 = dst;
        dst = dst.offset(1);
        *fresh66 = M8(
            *src.offset(0 as isize),
            *src.offset(1 as isize),
        );
        src = src.offset(2 as isize);
    }
}

unsafe extern "C" fn cvtSM816K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    let mut v: i16;
    loop {
        let fresh57 = ns;
        ns = ns - 1;
        if !(fresh57 != 0) {
            break;
        }
        v = M16(
            C816(*src.add(0)),
            C816(*src.add(1)),
        );
        src = src.add(2);
        W16(dst, v);
        dst = dst.add(2);
    }
}

unsafe extern "C" fn cvtSM168K(src: *const u8, ns: i32, dst: *mut u8) {
    let mut src = src;
    let mut ns = ns;
    let mut dst = dst;
    loop {
        let fresh48 = ns;
        ns = ns - 1;
        if !(fresh48 != 0) {
            break;
        }
        let fresh49 = dst;
        dst = dst.add(1);
        *fresh49 = C168(M16(
            R16(src),
            R16(src.add(2)),
        ));
        src = src.add(4);
    }
}

unsafe extern "C" fn cvtSM1616K(src: *const u8, mut ns: i32, mut dst: *mut u8) {
    let mut src = src;
    loop {
        let fresh42 = ns;
        ns = ns - 1;
        if !(fresh42 != 0) {
            break;
        }
        W16(dst, M16(R16(src), R16(src.add(2 as usize))));
        dst = dst.add(2 as usize);
        src = src.add(4 as usize);
    }
}

unsafe extern "C" fn cvtMM816K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh53 = ns;
        ns = ns.wrapping_sub(1);
        if !(fresh53 != 0) {
            break;
        }
        let fresh54 = src;
        src = src.add(1);
        W16(dst, C816(*fresh54));
        dst = dst.add(2 as usize);
    }
}

unsafe extern "C" fn cvtSS816K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    while ns != 0 {
        ns -= 1;
        W16(dst, C816(*src));
        src = src.add(1);
        dst = dst.add(2);
        W16(dst, C816(*src));
        src = src.add(1);
        dst = dst.add(2);
    }
}

unsafe extern "C" fn cvtMM168K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh43 = ns;
        ns = ns - 1;
        if !(fresh43 != 0) {
            break;
        }
        let fresh44 = dst;
        dst = dst.offset(1);
        *fresh44 = C168(R16(src));
        src = src.offset(2 as isize);
    }
}

unsafe extern "C" fn cvtSS168K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh50 = ns;
        ns = ns - 1;
        if !(fresh50 != 0) {
            break;
        }
        let fresh51 = dst;
        dst = dst.offset(1);
        *fresh51 = C168(R16(src));
        src = src.offset(2 as isize);
        let fresh52 = dst;
        dst = dst.offset(1);
        *fresh52 = C168(R16(src));
        src = src.offset(2 as isize);
    }
}

unsafe extern "C" fn cvtMS248K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    let mut v: u8;
    loop {
        let fresh33 = ns;
        ns = ns - 1;
        if !(fresh33 != 0) {
            break;
        }
        v = C248(R24(src));
        src = src.add(3 as usize);
        let fresh34 = dst;
        dst = dst.add(1);
        *fresh34 = v;
        let fresh35 = dst;
        dst = dst.add(1);
        *fresh35 = v;
    }
}

unsafe extern "C" fn cvtSM248K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    WINE_TRACE!("(%p, %d, %p)\n", src, ns, dst);
    loop {
        let fresh36 = ns;
        ns = ns - 1;
        if !(fresh36 != 0) {
            break;
        }
        let fresh37 = dst;
        dst = dst.offset(1);
        *fresh37 = C248(M24(
            R24(src),
            R24(src.offset(3 as isize)),
        ));
        src = src.offset(6 as isize);
    }
}

unsafe extern "C" fn cvtMM248K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh31 = ns;
        ns = ns.wrapping_sub(1);
        if !(fresh31 != 0) {
            break;
        }
        let fresh32 = dst;
        dst = dst.offset(1);
        *fresh32 = C248(R24(src));
        src = src.offset(3 as isize);
    }
}

unsafe extern "C" fn cvtSS248K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh38 = ns;
        ns = ns - 1;
        if !(fresh38 != 0) {
            break;
        }
        let fresh39 = dst;
        dst = dst.offset(1);
        *fresh39 = C248(R24(src));
        src = src.offset(3 as isize);
        let fresh40 = dst;
        dst = dst.offset(1);
        *fresh40 = C248(R24(src));
        src = src.offset(3 as isize);
    }
}

unsafe extern "C" fn cvtMS2416K(src: *const u8, ns: i32, dst: *mut u8) {
    let mut src = src;
    let mut ns = ns;
    let mut dst = dst;
    let mut v: i16 = 0;
    loop {
        let fresh28 = ns;
        ns = ns - 1;
        if !(fresh28 != 0) {
            break;
        }
        v = C2416(R24(src));
        src = src.offset(3 as isize);
        W16(dst, v);
        dst = dst.offset(2 as isize);
        W16(dst, v);
        dst = dst.offset(2 as isize);
    }
}

unsafe extern "C" fn cvtSM2416K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh = ns;
        ns = ns - 1;
        if !(fresh != 0) {
            break;
        }
        W16(dst, C2416(M24(R24(src), R24(src.add(3 as usize)))));
        dst = dst.add(2 as usize);
        src = src.add(6 as usize);
    }
}

unsafe extern "C" fn cvtMM2416K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh27 = ns;
        ns = ns - 1;
        if !(fresh27 != 0) {
            break;
        }
        W16(dst, C2416(R24(src)));
        dst = dst.offset(2 as isize);
        src = src.offset(3 as isize);
    }
}

unsafe extern "C" fn cvtSS2416K(mut src: *const u8, mut ns: i32, mut dst: *mut u8) {
    loop {
        let fresh30 = ns;
        ns = ns.wrapping_sub(1);
        if !(fresh30 != 0) {
            break;
        }
        W16(dst, C2416(R24(src)));
        dst = dst.offset(2 as isize);
        src = src.offset(3 as isize);
        W16(dst, C2416(R24(src)));
        dst = dst.offset(2 as isize);
        src = src.offset(3 as isize);
    }
}

unsafe extern "C" fn cvtSS88C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            *dst = *src.offset(0 as isize);
            dst = dst.offset(1);
            *dst = *src.offset(1 as isize);
            dst = dst.offset(1);
        }
        src = src.offset(2 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSM88C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);
            let fresh = dst;
            dst = dst.offset(1);
            *fresh = M8(
                *src.offset(0 as isize),
                *src.offset(1 as isize),
            );
        }
        src = src.offset(2 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMS88C(
    srcRate: DWORD,
    mut src: *const u8,
    nsrc: *mut DWORD,
    dstRate: DWORD,
    mut dst: *mut u8,
    ndst: *mut DWORD,
) {
    let mut error: DWORD = srcRate / 2;
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            *dst = *src.add(0 as usize);
            dst = dst.add(1);
            *dst = *src.add(0 as usize);
            dst = dst.add(1);
        }
        src = src.add(1 as usize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMM88C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error += dstRate;
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst += 1;
            error -= srcRate;

            *dst = *src.offset(0 as isize);
            dst = dst.offset(1);
        }
        src = src.offset(1 as isize);
        *nsrc += 1;
    }
}

unsafe extern "C" fn cvtSS816C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W16(dst, C816(*src.add(0 as usize)));
            dst = dst.add(2 as usize);
            W16(dst, C816(*src.add(1 as usize)));
            dst = dst.add(2 as usize);
        }
        src = src.add(2 as usize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSM816C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);
            W16(dst, M16(C816(*src.offset(0 as isize)), C816(*src.offset(1 as isize))));
            dst = dst.offset(2 as isize);
        }
        src = src.offset(2 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMS816C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);
            W16(dst, C816(*src.offset(0 as isize)));
            dst = dst.offset(2 as isize);
            W16(dst, C816(*src.offset(0 as isize)));
            dst = dst.offset(2 as isize);
        }
        src = src.offset(1 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMM816C(srcRate: DWORD, src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, dst: *mut u8, ndst: *mut DWORD) {
    let mut src = src;
    let mut dst = dst;
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W16(dst, C816(*src.add(0)));
            dst = dst.add(2);
        }
        src = src.add(1);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSS168C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error += dstRate;
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst += 1;
            error -= srcRate;

            *dst = C168(R16(src));
            dst = dst.add(1);
            *dst = C168(R16(src.add(2)));
            dst = dst.add(1);
        }
        src = src.add(4);
        *nsrc += 1;
    }
}

unsafe extern "C" fn cvtSM168C(srcRate: DWORD, src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    let mut src = src;
    let mut dst = dst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            *dst = C168(M16(R16(src), R16(src.add(2))));
            dst = dst.add(1);
        }
        src = src.add(4);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMS168C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            let fresh16 = dst;
            dst = dst.offset(1);
            *fresh16 = C168(R16(src));
            let fresh17 = dst;
            dst = dst.offset(1);
            *fresh17 = C168(R16(src));
        }
        src = src.offset(2 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMM168C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            let fresh = dst;
            dst = dst.add(1);
            *fresh = C168(R16(src));
        }
        src = src.add(2 as usize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSS1616C(
    srcRate: DWORD,
    mut src: *const u8,
    nsrc: *mut DWORD,
    dstRate: DWORD,
    mut dst: *mut u8,
    ndst: *mut DWORD,
) {
    let mut error: DWORD = srcRate / 2;
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W16(dst, R16(src));
            dst = dst.offset(2 as isize);
            W16(dst, R16(src.offset(2 as isize)));
            dst = dst.offset(2 as isize);
        }
        src = src.offset(4 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSM1616C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);
            W16(dst, M16(R16(src), R16(src.add(2))));
            dst = dst.add(2);
        }
        src = src.add(4);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMS1616C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W16(dst, R16(src));
            dst = dst.add(2);
            W16(dst, R16(src));
            dst = dst.add(2);
        }
        src = src.add(2);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMM1616C(srcRate: DWORD, mut src: *const u8, mut nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, mut ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W16(dst, R16(src));
            dst = dst.add(2);
        }
        src = src.add(2);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSS2424C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate.wrapping_div(2 as DWORD);
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0 as DWORD;
    *nsrc = 0 as DWORD;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W24(dst, R24(src));
            dst = dst.offset(3 as isize);
            W24(dst, R24(src.offset(3 as isize)));
            dst = dst.offset(3 as isize);
        }
        src = src.offset(6 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtSM2424C(srcRate: DWORD, mut src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, mut dst: *mut u8, ndst: *mut DWORD) {
    let mut error: DWORD = srcRate / 2;
    let maxSrc: DWORD = *nsrc;
    let maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W24(dst, M24(R24(src), R24(src.add(3))));
            dst = dst.add(3);
        }
        src = src.add(6);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMS2424C(srcRate: DWORD, src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, dst: *mut u8, ndst: *mut DWORD) {
    let mut src = src;
    let mut dst = dst;
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error = error.wrapping_add(dstRate);
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst = (*ndst).wrapping_add(1);
            error = error.wrapping_sub(srcRate);

            W24(dst, R24(src));
            dst = dst.offset(3 as isize);
            W24(dst, R24(src));
            dst = dst.offset(3 as isize);
        }
        src = src.offset(3 as isize);
        *nsrc = (*nsrc).wrapping_add(1);
    }
}

unsafe extern "C" fn cvtMM2424C(srcRate: DWORD, src: *const u8, nsrc: *mut DWORD, dstRate: DWORD, dst: *mut u8, ndst: *mut DWORD) {
    let mut src = src;
    let mut dst = dst;
    let mut error: DWORD = srcRate / 2;
    let mut maxSrc: DWORD = *nsrc;
    let mut maxDst: DWORD = *ndst;
    *ndst = 0;
    *nsrc = 0;
    while *nsrc < maxSrc {
        error += dstRate;
        while error > srcRate {
            if *ndst == maxDst {
                return;
            }
            *ndst += 1;
            error -= srcRate;

            W24(dst, R24(src));
            dst = dst.offset(3 as isize);
        }
        src = src.offset(3 as isize);
        *nsrc += 1;
    }
}

unsafe extern "C" fn PCM_DriverDetails(add: PACMDRIVERDETAILSW) -> LRESULT {
    (*add).fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
    (*add).fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
    (*add).wMid = (MM_MICROSOFT as u16);
    (*add).wPid = (MM_MSFT_ACM_PCM as u16);
    (*add).vdwACM = 0x01000000;
    (*add).vdwDriver = 0x01000000;
    (*add).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CONVERTER;
    (*add).cFormatTags = 1;
    (*add).cFilterTags = 0;
    (*add).hicon = core::ptr::null_mut();
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"MS-PCM\0" as *const u8 as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szShortName) as LPWSTR,
        (win32macros_rust::ARRAY_SIZE_PACKED!((*add).szShortName)) as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Wine PCM converter\0" as *const u8 as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szLongName) as LPWSTR,
        (win32macros_rust::ARRAY_SIZE_PACKED!((*add).szLongName)) as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Brought to you by the Wine team...\0" as *const u8 as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szCopyright) as LPWSTR,
        (win32macros_rust::ARRAY_SIZE_PACKED!((*add).szCopyright)) as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Refer to LICENSE file\0" as *const u8 as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szLicensing) as LPWSTR,
        (win32macros_rust::ARRAY_SIZE_PACKED!((*add).szLicensing)) as i32,
    );
    (*add).szFeatures[0 as usize] = 0;

    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn PCM_FormatTagDetails(aftd: PACMFORMATTAGDETAILSW, dwQuery: DWORD) -> LRESULT {
    match dwQuery {
        ACM_FORMATTAGDETAILSF_INDEX => {
            if (*aftd).dwFormatTagIndex != 0 as DWORD {
                WARN!("not possible\n");
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATTAGDETAILSF_FORMATTAG => {
            if (*aftd).dwFormatTag != WAVE_FORMAT_PCM as DWORD {
                WARN!("not possible\n");
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATTAGDETAILSF_LARGESTSIZE => {
            if (*aftd).dwFormatTag != WAVE_FORMAT_UNKNOWN as DWORD
                && (*aftd).dwFormatTag != WAVE_FORMAT_PCM as DWORD
            {
                WARN!("not possible\n");
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        _ => {
            WARN!("Unsupported query %08x\n", dwQuery);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }

    (*aftd).dwFormatTagIndex = 0 as DWORD;
    (*aftd).dwFormatTag = WAVE_FORMAT_PCM as DWORD;
    (*aftd).cbFormatSize = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
    (*aftd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CONVERTER as DWORD;
    (*aftd).cStandardFormats = ARRAY_SIZE!(PCM_Formats) as DWORD;
    (*aftd).szFormatTag[0 as usize] = 0 as WCHAR;

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn PCM_FormatDetails(afd: PACMFORMATDETAILSW, dwQuery: DWORD) -> LRESULT {
    if dwQuery == ACM_FORMATDETAILSF_FORMAT {
        if PCM_GetFormatIndex((*afd).pwfx as LPWAVEFORMATEX) == 0xFFFFFFFF as DWORD {
            WARN!("not possible\n");
            return ACMERR_NOTPOSSIBLE as LRESULT;
        }
    } else if dwQuery == ACM_FORMATDETAILSF_INDEX {
        assert!((*afd).dwFormatIndex < ARRAY_SIZE!(PCM_Formats) as DWORD);
        (*(*afd).pwfx).wFormatTag = WAVE_FORMAT_PCM as WORD;
        (*(*afd).pwfx).nChannels = PCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
        (*(*afd).pwfx).nSamplesPerSec = PCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
        (*(*afd).pwfx).wBitsPerSample = PCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
        /* native MSACM uses a PCMWAVEFORMAT structure, so cbSize is not
         * accessible afd->pwfx->cbSize = 0;
         */
        (*(*afd).pwfx).nBlockAlign = (((*(*afd).pwfx).nChannels as i32
            * (*(*afd).pwfx).wBitsPerSample as i32)
            / 8) as WORD;
        (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx)
            .nSamplesPerSec
            .wrapping_mul((*(*afd).pwfx).nBlockAlign as DWORD);
    } else {
        WARN!("Unsupported query %08x\n", dwQuery);
        return MMSYSERR_NOTSUPPORTED as LRESULT;
    }

    (*afd).dwFormatTag = WAVE_FORMAT_PCM as DWORD;
    (*afd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CONVERTER as DWORD;
    (*afd).szFormat[0 as usize] = 0 as WCHAR; /* let MSACM format this for us... */
    (*afd).cbwfx = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn PCM_FormatSuggest(adfs: PACMDRVFORMATSUGGEST) -> LRESULT {
    /* some tests ... */
    if ((*adfs).cbwfxSrc as usize) < core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || ((*adfs).cbwfxDst as usize) < core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || PCM_GetFormatIndex((*adfs).pwfxSrc as LPWAVEFORMATEX) == 0xFFFFFFFF
    {
        WARN!("not possible\n");
        return (ACMERR_NOTPOSSIBLE) as LRESULT;
    }

    /* is no suggestion for destination, then copy source value */
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NCHANNELS == 0 {
        (*(*adfs).pwfxDst).nChannels = (*(*adfs).pwfxSrc).nChannels;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NSAMPLESPERSEC == 0 {
        (*(*adfs).pwfxDst).nSamplesPerSec = (*(*adfs).pwfxSrc).nSamplesPerSec;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WBITSPERSAMPLE == 0 {
        (*(*adfs).pwfxDst).wBitsPerSample = (*(*adfs).pwfxSrc).wBitsPerSample;
    }
    if (*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag as i32 != (WAVE_FORMAT_PCM as i32) {
            WARN!("source format 0x%x not supported\n", (*(*adfs).pwfxSrc).wFormatTag as core::ffi::c_uint);
            return (ACMERR_NOTPOSSIBLE) as LRESULT;
        }
        (*(*adfs).pwfxDst).wFormatTag = (*(*adfs).pwfxSrc).wFormatTag;
    } else {
        if (*(*adfs).pwfxDst).wFormatTag as i32 != (WAVE_FORMAT_PCM as i32) {
            WARN!("destination format 0x%x not supported\n", (*(*adfs).pwfxDst).wFormatTag as core::ffi::c_uint);
            return (ACMERR_NOTPOSSIBLE) as LRESULT;
        }
    }
    /* check if result is ok */
    if PCM_GetFormatIndex((*adfs).pwfxDst as LPWAVEFORMATEX) == 0xFFFFFFFF {
        WARN!("not possible\n");
        return (ACMERR_NOTPOSSIBLE) as LRESULT;
    }

    /* recompute other values */
    (*(*adfs).pwfxDst).nBlockAlign = (((*(*adfs).pwfxDst).nChannels as i32
        * (*(*adfs).pwfxDst).wBitsPerSample as i32)
        / 8) as WORD;
    (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
        .nSamplesPerSec
        .wrapping_mul((*(*adfs).pwfxDst).nBlockAlign as DWORD);

    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn PCM_StreamOpen(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    let mut apd: *mut AcmPcmData;
    let mut idx: ::core::ffi::c_int;
    let mut flags: DWORD;

    assert!(((*adsi).fdwOpen & ACM_STREAMOPENF_ASYNC) == 0);

    match (*(*adsi).pwfxSrc).wBitsPerSample {
        8 => {
            idx = 0;
        }
        16 => {
            idx = 12;
        }
        24 => {
            if (*(*adsi).pwfxSrc).nBlockAlign as ::core::ffi::c_int
                != 3 * (*(*adsi).pwfxSrc).nChannels as ::core::ffi::c_int
            {
                return (MMSYSERR_NOTSUPPORTED) as LRESULT;
            }
            idx = 24;
        }
        _ => {
            FIXME!(
                "Unsupported source bit depth: %u\n",
                (*(*adsi).pwfxSrc).wBitsPerSample as ::core::ffi::c_int
            );
            return (MMSYSERR_NOTSUPPORTED) as LRESULT;
        }
    }

    match (*(*adsi).pwfxDst).wBitsPerSample {
        8 => {}
        16 => {
            idx += 4;
        }
        24 => {
            if (*(*adsi).pwfxDst).nBlockAlign as ::core::ffi::c_int
                != 3 * (*(*adsi).pwfxDst).nChannels as ::core::ffi::c_int
            {
                return (MMSYSERR_NOTSUPPORTED) as LRESULT;
            }
            idx += 8;
        }
        _ => {
            FIXME!(
                "Unsupported destination bit depth: %u\n",
                (*(*adsi).pwfxDst).wBitsPerSample as ::core::ffi::c_int
            );
            return (MMSYSERR_NOTSUPPORTED) as LRESULT;
        }
    }

    if (*(*adsi).pwfxSrc).nChannels as ::core::ffi::c_int == 1 {
        idx += 2;
    }

    if (*(*adsi).pwfxDst).nChannels as ::core::ffi::c_int == 1 {
        idx += 1;
    }

    apd = HeapAlloc(
        GetProcessHeap(),
        0,
        ::core::mem::size_of::<AcmPcmData>() as SIZE_T,
    ) as *mut AcmPcmData;
    if apd.is_null() {
        return (MMSYSERR_NOMEM) as LRESULT;
    }

    if (*(*adsi).pwfxSrc).nSamplesPerSec == (*(*adsi).pwfxDst).nSamplesPerSec {
        flags = 0;
        (*apd).cvt.cvtKeepRate = PCM_ConvertKeepRate[idx as usize];
    } else {
        flags = (PCM_RESAMPLE) as DWORD;
        (*apd).cvt.cvtChangeRate = PCM_ConvertChangeRate[idx as usize];
    }

    if (*apd).cvt.cvtChangeRate.is_none() && (*apd).cvt.cvtKeepRate.is_none() {
        HeapFree(GetProcessHeap(), 0, apd as PVOID);
        return (MMSYSERR_NOTSUPPORTED) as LRESULT;
    }

    (*adsi).dwDriver = apd as DWORD_PTR;
    (*adsi).fdwDriver = flags;

    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn PCM_StreamClose(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    HeapFree(GetProcessHeap(), 0, (*adsi).dwDriver as PVOID);
    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn PCM_round(a: DWORD, b: DWORD, c: DWORD) -> DWORD {
    assert!(c as i32);
    /* to be sure, always return an entire number of c... */
    return (((a as f64) * (b as f64) + (c as f64) - (1 as f64)) / (c as f64)) as DWORD;
}

unsafe extern "C" fn PCM_StreamSize(mut adsi: PACMDRVSTREAMINSTANCE, mut adss: PACMDRVSTREAMSIZE) -> LRESULT {
    let mut srcMask: DWORD = !((*(*adsi).pwfxSrc).nBlockAlign as DWORD).wrapping_sub(1);
    let mut dstMask: DWORD = !((*(*adsi).pwfxDst).nBlockAlign as DWORD).wrapping_sub(1);

    match (*adss).fdwSize {
        ACM_STREAMSIZEF_DESTINATION => {
            /* cbDstLength => cbSrcLength */
            (*adss).cbSrcLength = PCM_round(
                (*adss).cbDstLength & dstMask,
                (*(*adsi).pwfxSrc).nAvgBytesPerSec,
                (*(*adsi).pwfxDst).nAvgBytesPerSec,
            ) & srcMask;
        }
        ACM_STREAMSIZEF_SOURCE => {
            /* cbSrcLength => cbDstLength */
            (*adss).cbDstLength = PCM_round(
                (*adss).cbSrcLength & srcMask,
                (*(*adsi).pwfxDst).nAvgBytesPerSec,
                (*(*adsi).pwfxSrc).nAvgBytesPerSec,
            ) & dstMask;
        }
        _ => {
            WARN!("Unsupported query %08x\n", (*adss).fdwSize);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn PCM_StreamConvert(adsi: PACMDRVSTREAMINSTANCE, adsh: PACMDRVSTREAMHEADER) -> LRESULT {
    let apd: *mut AcmPcmData = (*adsi).dwDriver as *mut AcmPcmData;
    let mut nsrc: DWORD = NUM_OF!((*adsh).cbSrcLength, (*(*adsi).pwfxSrc).nBlockAlign as DWORD);
    let mut ndst: DWORD = NUM_OF!((*adsh).cbDstLength, (*(*adsi).pwfxDst).nBlockAlign as DWORD);

    if ((*adsh).fdwConvert & !(ACM_STREAMCONVERTF_BLOCKALIGN | ACM_STREAMCONVERTF_END | ACM_STREAMCONVERTF_START)) != 0 {
    }
    /* ACM_STREAMCONVERTF_BLOCKALIGN
     *	currently all conversions are block aligned, so do nothing for this flag
     * ACM_STREAMCONVERTF_END
     *	no pending data, so do nothing for this flag
     */
    if ((*adsh).fdwConvert & ACM_STREAMCONVERTF_START) != 0
        && ((*adsi).fdwDriver & (PCM_RESAMPLE as u32)) != 0
    {
    }

    /* do the job */
    if ((*adsi).fdwDriver & (PCM_RESAMPLE as u32)) != 0 {
        (*apd).cvt.cvtChangeRate.unwrap_unchecked()(
            (*(*adsi).pwfxSrc).nSamplesPerSec,
            (*adsh).pbSrc as *const u8,
            core::ptr::addr_of_mut!(nsrc),
            (*(*adsi).pwfxDst).nSamplesPerSec,
            (*adsh).pbDst as *mut u8,
            core::ptr::addr_of_mut!(ndst),
        );
    } else {
        if nsrc < ndst {
            ndst = nsrc;
        } else {
            nsrc = ndst;
        }

        /* nsrc is now equal to ndst */
        (*apd).cvt.cvtKeepRate.unwrap_unchecked()(
            (*adsh).pbSrc as *const u8,
            nsrc as ::core::ffi::c_int,
            (*adsh).pbDst as *mut u8,
        );
    }

    (*adsh).cbSrcLengthUsed = nsrc.wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
    (*adsh).cbDstLengthUsed = ndst.wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD);

    return MMSYSERR_NOERROR as LRESULT;
}
#[no_mangle]
pub unsafe extern "system" fn PCM_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    match wMsg {
        DRV_LOAD => return 1 as LRESULT,
        DRV_FREE => return 1 as LRESULT,
        DRV_OPEN => return PCM_drvOpen(dwParam1 as LPSTR as LPCSTR, dwParam2 as PACMDRVOPENDESCW) as LRESULT,
        DRV_CLOSE => return PCM_drvClose(dwDevID as DWORD) as LRESULT,
        DRV_ENABLE => return 1 as LRESULT,
        DRV_DISABLE => return 1 as LRESULT,
        DRV_QUERYCONFIGURE => return 1 as LRESULT,
        DRV_CONFIGURE => {
            MessageBoxA(
                (0) as usize as HWND,
                b"MSACM PCM filter !\0".as_ptr() as LPCSTR,
                b"Wine Driver\0".as_ptr() as LPCSTR,
                MB_OK as UINT,
            );
            return 1 as LRESULT;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,

        // no caching from other ACM drivers is done so far
        ACMDM_DRIVER_NOTIFY => return MMSYSERR_NOERROR as LRESULT,

        ACMDM_DRIVER_DETAILS => {
            return PCM_DriverDetails(dwParam1 as PACMDRIVERDETAILSW);
        }

        ACMDM_FORMATTAG_DETAILS => {
            return PCM_FormatTagDetails(dwParam1 as PACMFORMATTAGDETAILSW, dwParam2 as DWORD);
        }

        ACMDM_FORMAT_DETAILS => {
            return PCM_FormatDetails(dwParam1 as PACMFORMATDETAILSW, dwParam2 as DWORD);
        }

        ACMDM_FORMAT_SUGGEST => {
            return PCM_FormatSuggest(dwParam1 as PACMDRVFORMATSUGGEST);
        }

        ACMDM_STREAM_OPEN => {
            return PCM_StreamOpen(dwParam1 as PACMDRVSTREAMINSTANCE);
        }

        ACMDM_STREAM_CLOSE => {
            return PCM_StreamClose(dwParam1 as PACMDRVSTREAMINSTANCE);
        }

        ACMDM_STREAM_SIZE => {
            return PCM_StreamSize(dwParam1 as PACMDRVSTREAMINSTANCE, dwParam2 as PACMDRVSTREAMSIZE);
        }

        ACMDM_STREAM_CONVERT => {
            return PCM_StreamConvert(dwParam1 as PACMDRVSTREAMINSTANCE, dwParam2 as PACMDRVSTREAMHEADER);
        }

        // this converter is not a hardware driver / not a filter /
        // only needed for asynchronous driver / nothing special to do here
        ACMDM_HARDWARE_WAVE_CAPS_INPUT
        | ACMDM_HARDWARE_WAVE_CAPS_OUTPUT
        | ACMDM_FILTERTAG_DETAILS
        | ACMDM_FILTER_DETAILS
        | ACMDM_STREAM_RESET
        | ACMDM_STREAM_PREPARE
        | ACMDM_STREAM_UNPREPARE => return MMSYSERR_NOTSUPPORTED as LRESULT,

        _ => return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2),
    }
}
