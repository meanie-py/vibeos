// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_531DF8B27D96: [u16; 4] = [0x0050u16, 0x0043, 0x004D, 0x0000];
pub static RUSTCONV_WSTR_ACE3D81B14F0: [u16; 10] = [0x0049u16, 0x004D, 0x0041, 0x0020, 0x0041, 0x0044, 0x0050, 0x0043, 0x004D, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut PCM_Formats: [Format; 16] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 8 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 16 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
];

static mut ADPCM_Formats: [Format; 8] = [
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 8000 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 11025 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 22050 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 1 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
    Format {
        nChannels: 2 as ::core::ffi::c_int,
        nBits: 4 as ::core::ffi::c_int,
        rate: 44100 as ::core::ffi::c_int,
    },
];

static mut IMA_StepTable: [::core::ffi::c_uint; 89] = [
    7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    10 as ::core::ffi::c_int as ::core::ffi::c_uint,
    11 as ::core::ffi::c_int as ::core::ffi::c_uint,
    12 as ::core::ffi::c_int as ::core::ffi::c_uint,
    13 as ::core::ffi::c_int as ::core::ffi::c_uint,
    14 as ::core::ffi::c_int as ::core::ffi::c_uint,
    16 as ::core::ffi::c_int as ::core::ffi::c_uint,
    17 as ::core::ffi::c_int as ::core::ffi::c_uint,
    19 as ::core::ffi::c_int as ::core::ffi::c_uint,
    21 as ::core::ffi::c_int as ::core::ffi::c_uint,
    23 as ::core::ffi::c_int as ::core::ffi::c_uint,
    25 as ::core::ffi::c_int as ::core::ffi::c_uint,
    28 as ::core::ffi::c_int as ::core::ffi::c_uint,
    31 as ::core::ffi::c_int as ::core::ffi::c_uint,
    34 as ::core::ffi::c_int as ::core::ffi::c_uint,
    37 as ::core::ffi::c_int as ::core::ffi::c_uint,
    41 as ::core::ffi::c_int as ::core::ffi::c_uint,
    45 as ::core::ffi::c_int as ::core::ffi::c_uint,
    50 as ::core::ffi::c_int as ::core::ffi::c_uint,
    55 as ::core::ffi::c_int as ::core::ffi::c_uint,
    60 as ::core::ffi::c_int as ::core::ffi::c_uint,
    66 as ::core::ffi::c_int as ::core::ffi::c_uint,
    73 as ::core::ffi::c_int as ::core::ffi::c_uint,
    80 as ::core::ffi::c_int as ::core::ffi::c_uint,
    88 as ::core::ffi::c_int as ::core::ffi::c_uint,
    97 as ::core::ffi::c_int as ::core::ffi::c_uint,
    107 as ::core::ffi::c_int as ::core::ffi::c_uint,
    118 as ::core::ffi::c_int as ::core::ffi::c_uint,
    130 as ::core::ffi::c_int as ::core::ffi::c_uint,
    143 as ::core::ffi::c_int as ::core::ffi::c_uint,
    157 as ::core::ffi::c_int as ::core::ffi::c_uint,
    173 as ::core::ffi::c_int as ::core::ffi::c_uint,
    190 as ::core::ffi::c_int as ::core::ffi::c_uint,
    209 as ::core::ffi::c_int as ::core::ffi::c_uint,
    230 as ::core::ffi::c_int as ::core::ffi::c_uint,
    253 as ::core::ffi::c_int as ::core::ffi::c_uint,
    279 as ::core::ffi::c_int as ::core::ffi::c_uint,
    307 as ::core::ffi::c_int as ::core::ffi::c_uint,
    337 as ::core::ffi::c_int as ::core::ffi::c_uint,
    371 as ::core::ffi::c_int as ::core::ffi::c_uint,
    408 as ::core::ffi::c_int as ::core::ffi::c_uint,
    449 as ::core::ffi::c_int as ::core::ffi::c_uint,
    494 as ::core::ffi::c_int as ::core::ffi::c_uint,
    544 as ::core::ffi::c_int as ::core::ffi::c_uint,
    598 as ::core::ffi::c_int as ::core::ffi::c_uint,
    658 as ::core::ffi::c_int as ::core::ffi::c_uint,
    724 as ::core::ffi::c_int as ::core::ffi::c_uint,
    796 as ::core::ffi::c_int as ::core::ffi::c_uint,
    876 as ::core::ffi::c_int as ::core::ffi::c_uint,
    963 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1060 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1166 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1282 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1411 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1552 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1707 as ::core::ffi::c_int as ::core::ffi::c_uint,
    1878 as ::core::ffi::c_int as ::core::ffi::c_uint,
    2066 as ::core::ffi::c_int as ::core::ffi::c_uint,
    2272 as ::core::ffi::c_int as ::core::ffi::c_uint,
    2499 as ::core::ffi::c_int as ::core::ffi::c_uint,
    2749 as ::core::ffi::c_int as ::core::ffi::c_uint,
    3024 as ::core::ffi::c_int as ::core::ffi::c_uint,
    3327 as ::core::ffi::c_int as ::core::ffi::c_uint,
    3660 as ::core::ffi::c_int as ::core::ffi::c_uint,
    4026 as ::core::ffi::c_int as ::core::ffi::c_uint,
    4428 as ::core::ffi::c_int as ::core::ffi::c_uint,
    4871 as ::core::ffi::c_int as ::core::ffi::c_uint,
    5358 as ::core::ffi::c_int as ::core::ffi::c_uint,
    5894 as ::core::ffi::c_int as ::core::ffi::c_uint,
    6484 as ::core::ffi::c_int as ::core::ffi::c_uint,
    7132 as ::core::ffi::c_int as ::core::ffi::c_uint,
    7845 as ::core::ffi::c_int as ::core::ffi::c_uint,
    8630 as ::core::ffi::c_int as ::core::ffi::c_uint,
    9493 as ::core::ffi::c_int as ::core::ffi::c_uint,
    10442 as ::core::ffi::c_int as ::core::ffi::c_uint,
    11487 as ::core::ffi::c_int as ::core::ffi::c_uint,
    12635 as ::core::ffi::c_int as ::core::ffi::c_uint,
    13899 as ::core::ffi::c_int as ::core::ffi::c_uint,
    15289 as ::core::ffi::c_int as ::core::ffi::c_uint,
    16818 as ::core::ffi::c_int as ::core::ffi::c_uint,
    18500 as ::core::ffi::c_int as ::core::ffi::c_uint,
    20350 as ::core::ffi::c_int as ::core::ffi::c_uint,
    22385 as ::core::ffi::c_int as ::core::ffi::c_uint,
    24623 as ::core::ffi::c_int as ::core::ffi::c_uint,
    27086 as ::core::ffi::c_int as ::core::ffi::c_uint,
    29794 as ::core::ffi::c_int as ::core::ffi::c_uint,
    32767 as ::core::ffi::c_int as ::core::ffi::c_uint,
];

static mut IMA_IndexTable: [::core::ffi::c_int; 16] = [
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    2 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    2 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
];

// WINE_DEFAULT_DEBUG_CHANNEL(adpcm): debug channel is handled by the crate's DPRINT macros.

#[repr(C)]
#[allow(non_snake_case)]
#[derive(Copy, Clone)]
pub struct AcmAdpcmData {
    // C: `void (*convert)(...)` -- a nullable pointer, set per format in ADPCM_Reset/Prepare.
    pub convert: Option<
        unsafe extern "C" fn(
            adsi: PACMDRVSTREAMINSTANCE,
            arg1: *const u8,
            arg2: LPDWORD,
            arg3: *mut u8,
            arg4: LPDWORD,
        ),
    >,
    /// IMA encoding only
    pub stepIndexL: BYTE,
    pub stepIndexR: BYTE,
    // short	sample;
}

pub type PAcmAdpcmData = *mut AcmAdpcmData;

#[repr(C)]
#[allow(non_snake_case)]
#[derive(Copy, Clone)]
pub struct Format {
    pub nChannels: i32,
    pub nBits: i32,
    pub rate: i32,
}

unsafe extern "C" fn ADPCM_drvClose(dwDevID: DWORD_PTR) -> LRESULT {
    1
}

unsafe extern "C" fn ADPCM_GetFormatIndex(wfx: *const WAVEFORMATEX) -> DWORD {
    let mut i: ::core::ffi::c_int;
    let mut hi: ::core::ffi::c_int;
    let mut fmts: *const Format;
    match ((*wfx).wFormatTag as ::core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            hi = ARRAY_SIZE!(PCM_Formats) as ::core::ffi::c_int;
            fmts = ::core::ptr::addr_of!(PCM_Formats) as *const Format;
        }
        WAVE_FORMAT_IMA_ADPCM => {
            hi = ARRAY_SIZE!(ADPCM_Formats) as ::core::ffi::c_int;
            fmts = ::core::ptr::addr_of!(ADPCM_Formats) as *const Format;
        }
        _ => {
            return 0xFFFFFFFF;
        }
    }

    i = 0;
    while i < hi {
        if (*wfx).nChannels as ::core::ffi::c_int == (*fmts.offset(i as isize)).nChannels
            && (*wfx).nSamplesPerSec == (*fmts.offset(i as isize)).rate as DWORD
            && (*wfx).wBitsPerSample as ::core::ffi::c_int == (*fmts.offset(i as isize)).nBits
        {
            return i as DWORD;
        }
        i += 1;
    }

    match ((*wfx).wFormatTag as ::core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            if 3 > (*wfx).nChannels as ::core::ffi::c_int
                && (*wfx).nChannels as ::core::ffi::c_int > 0
                && (*wfx).nAvgBytesPerSec
                    == (2 as DWORD)
                        .wrapping_mul((*wfx).nSamplesPerSec)
                        .wrapping_mul((*wfx).nChannels as DWORD)
                && (*wfx).nBlockAlign as ::core::ffi::c_int
                    == 2 * (*wfx).nChannels as ::core::ffi::c_int
                && (*wfx).wBitsPerSample as ::core::ffi::c_int == 16
            {
                return hi as DWORD;
            }
        }
        WAVE_FORMAT_IMA_ADPCM => {
            if 3 > (*wfx).nChannels as ::core::ffi::c_int
                && (*wfx).nChannels as ::core::ffi::c_int > 0
                && (*wfx).wBitsPerSample as ::core::ffi::c_int == 4
                && (*wfx).cbSize as ::core::ffi::c_int == 2
            {
                return hi as DWORD;
            }
        }
        _ => {}
    }

    return 0xFFFFFFFF;
}

unsafe extern "C" fn init_wfx_ima_adpcm(awfx: *mut IMAADPCMWAVEFORMAT) {
    let pwfx: *mut WAVEFORMATEX = core::ptr::addr_of_mut!((*awfx).wfx);

    /* we assume wFormatTag, nChannels, nSamplesPerSec and wBitsPerSample
     * have been initialized... */

    if (*pwfx).wFormatTag != (WAVE_FORMAT_IMA_ADPCM as u16) {
        return;
    }
    if ADPCM_GetFormatIndex(pwfx) == 0xFFFFFFFF {
        return;
    }

    match (*pwfx).nSamplesPerSec {
        8000 => {
            (*pwfx).nBlockAlign =
                (256 * (*pwfx).nChannels as ::core::ffi::c_int) as WORD;
        }
        11025 => {
            (*pwfx).nBlockAlign =
                (256 * (*pwfx).nChannels as ::core::ffi::c_int) as WORD;
        }
        22050 => {
            (*pwfx).nBlockAlign =
                (512 * (*pwfx).nChannels as ::core::ffi::c_int) as WORD;
        }
        44100 => {
            (*pwfx).nBlockAlign =
                (1024 * (*pwfx).nChannels as ::core::ffi::c_int) as WORD;
        }
        _ => {}
    }
    (*pwfx).cbSize = ::core::mem::size_of::<WORD>() as WORD;

    (*awfx).wSamplesPerBlock = (((*pwfx).nBlockAlign as ::core::ffi::c_int
        - 4 * (*pwfx).nChannels as ::core::ffi::c_int)
        * (2 / (*pwfx).nChannels as ::core::ffi::c_int)
        + 1) as WORD;
    (*pwfx).nAvgBytesPerSec = (*pwfx)
        .nSamplesPerSec
        .wrapping_mul((*pwfx).nBlockAlign as DWORD)
        .wrapping_div((*awfx).wSamplesPerBlock as DWORD);
}

unsafe extern "C" fn R16(src: *const ::core::ffi::c_uchar) -> ::core::ffi::c_short {
    return ((*src.offset(0 as isize) as ::core::ffi::c_ushort
        | ((*src.offset(1 as isize) as ::core::ffi::c_ushort)
            << 8)) as ::core::ffi::c_short);
}

unsafe extern "C" fn W16(dst: *mut u8, s: i16) {
    *dst.add(0 as usize) = LOBYTE!(s) as u8;
    *dst.add(1 as usize) = HIBYTE!(s) as u8;
}

unsafe extern "C" fn W8(dst: *mut ::core::ffi::c_uchar, s: ::core::ffi::c_short) {
    *dst.offset(0 as isize) = ((s as ::core::ffi::c_int + 32768) >> 8) as ::core::ffi::c_uchar;
}

unsafe extern "C" fn W8_16(dst: *mut u8, s: i16, bytes: i32) {
    if bytes == 1 {
        W8(dst, s);
    } else {
        W16(dst, s);
    }
}

unsafe extern "C" fn clamp_step_index(stepIndex: *mut ::core::ffi::c_int) {
    if *stepIndex < 0 {
        *stepIndex = 0;
    }
    if *stepIndex > 88 {
        *stepIndex = 88;
    }
}

unsafe extern "C" fn clamp_sample(sample: *mut ::core::ffi::c_int) {
    if *sample < -32768 {
        *sample = -32768;
    }
    if *sample > 32767 {
        *sample = 32767;
    }
}

unsafe extern "C" fn process_nibble(mut code: u8, mut stepIndex: *mut i32, mut sample: *mut i32) {
    let mut step: u32;
    let mut diff: i32;

    code &= 0x0F;

    step = IMA_StepTable[*stepIndex as usize];
    diff = (step >> 3) as i32;
    if (code & 1) != 0 {
        diff = (diff as u32).wrapping_add(step >> 2) as i32;
    }
    if (code & 2) != 0 {
        diff = (diff as u32).wrapping_add(step >> 1) as i32;
    }
    if (code & 4) != 0 {
        diff = (diff as u32).wrapping_add(step) as i32;
    }
    if (code & 8) != 0 {
        *sample -= diff;
    } else {
        *sample += diff;
    }
    clamp_sample(sample);
    *stepIndex += IMA_IndexTable[code as usize];
    clamp_step_index(stepIndex);
}

unsafe extern "C" fn generate_nibble(in_0: i32, stepIndex: *mut i32, sample: *mut i32) -> u8 {
    let mut effdiff: i32;
    let mut diff: i32 = in_0 - *sample;
    let mut step: u32;
    let mut code: u8;

    if diff < 0 {
        diff = -diff;
        code = 8;
    } else {
        code = 0;
    }

    step = IMA_StepTable[*stepIndex as usize];
    effdiff = (step >> 3) as i32;
    if (diff as u32) >= step {
        code |= 4;
        diff = (diff as u32).wrapping_sub(step) as i32;
        effdiff = (effdiff as u32).wrapping_add(step) as i32;
    }
    step >>= 1;
    if (diff as u32) >= step {
        code |= 2;
        diff = (diff as u32).wrapping_sub(step) as i32;
        effdiff = (effdiff as u32).wrapping_add(step) as i32;
    }
    step >>= 1;
    if (diff as u32) >= step {
        code |= 1;
        effdiff = (effdiff as u32).wrapping_add(step) as i32;
    }
    if (code & 8) != 0 {
        *sample -= effdiff;
    } else {
        *sample += effdiff;
    }
    clamp_sample(sample);
    *stepIndex += IMA_IndexTable[code as usize];
    clamp_step_index(stepIndex);
    return code;
}

unsafe extern "C" fn cvtSSima16K(
    mut adsi: PACMDRVSTREAMINSTANCE,
    mut src: *const u8,
    mut nsrc: LPDWORD,
    mut dst: *mut u8,
    mut ndst: LPDWORD,
) {
    let mut i: i32 = 0;
    let mut sampleL: i32 = 0;
    let mut sampleR: i32 = 0;
    let mut stepIndexL: i32 = 0;
    let mut stepIndexR: i32 = 0;
    let mut nsamp_blk: i32 = (*((*adsi).pwfxSrc as LPIMAADPCMWAVEFORMAT)).wSamplesPerBlock as i32;
    let mut nsamp: i32 = 0;
    /* compute the number of entire blocks we can decode...
     * it's the min of the number of entire blocks in source buffer and the number
     * of entire blocks in destination buffer
     */
    let mut nblock: DWORD = min!(
        *nsrc / (*(*adsi).pwfxSrc).nBlockAlign as DWORD,
        *ndst / ((nsamp_blk * 2 * 2) as DWORD),
    );

    *nsrc = nblock.wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
    *ndst = nblock.wrapping_mul(((nsamp_blk * 2 * 2) as DWORD));

    nsamp_blk -= 1; /* remove the sample in block header */
    while nblock > 0 {
        let in_src: *const u8 = src;

        /* handle headers first */
        sampleL = R16(src) as i32;
        stepIndexL = *src.offset(2 as isize) as u32 as i32;
        clamp_step_index(core::ptr::addr_of_mut!(stepIndexL));
        src = src.offset(4 as isize);
        W16(dst, sampleL as i16);
        dst = dst.offset(2 as isize);

        sampleR = R16(src) as i32;
        stepIndexR = *src.offset(2 as isize) as u32 as i32;
        clamp_step_index(core::ptr::addr_of_mut!(stepIndexR));
        src = src.offset(4 as isize);
        W16(dst, sampleR as i16);
        dst = dst.offset(2 as isize);

        nsamp = nsamp_blk;
        while nsamp > 0 {
            i = 0;
            while i < 4 {
                process_nibble(
                    *src,
                    core::ptr::addr_of_mut!(stepIndexL),
                    core::ptr::addr_of_mut!(sampleL),
                );
                W16(
                    dst.offset((((2 * i + 0) * 4 + 0)) as isize),
                    sampleL as i16,
                );
                let fresh15 = src;
                src = src.offset(1);
                process_nibble(
                    ((*fresh15 as i32) >> 4) as u8,
                    core::ptr::addr_of_mut!(stepIndexL),
                    core::ptr::addr_of_mut!(sampleL),
                );
                W16(
                    dst.offset((((2 * i + 1) * 4 + 0)) as isize),
                    sampleL as i16,
                );
                i += 1;
            }
            i = 0;
            while i < 4 {
                process_nibble(
                    *src,
                    core::ptr::addr_of_mut!(stepIndexR),
                    core::ptr::addr_of_mut!(sampleR),
                );
                W16(
                    dst.offset((((2 * i + 0) * 4 + 2)) as isize),
                    sampleR as i16,
                );
                let fresh16 = src;
                src = src.offset(1);
                process_nibble(
                    ((*fresh16 as i32) >> 4) as u8,
                    core::ptr::addr_of_mut!(stepIndexR),
                    core::ptr::addr_of_mut!(sampleR),
                );
                W16(
                    dst.offset((((2 * i + 1) * 4 + 2)) as isize),
                    sampleR as i16,
                );
                i += 1;
            }
            dst = dst.offset(32 as isize);
            nsamp -= 8;
        }
        /* we have now to realign the source pointer on block */
        src = in_src.offset((*(*adsi).pwfxSrc).nBlockAlign as isize);
        nblock = nblock.wrapping_sub(1);
    }
}

unsafe extern "C" fn cvtMMimaK(adsi: PACMDRVSTREAMINSTANCE, mut src: *const u8, nsrc: LPDWORD, mut dst: *mut u8, ndst: LPDWORD) {
    let mut sample: i32;
    let mut stepIndex: i32;
    let mut nsamp_blk: i32 = (*((*adsi).pwfxSrc as LPIMAADPCMWAVEFORMAT)).wSamplesPerBlock as i32;
    let mut nsamp: i32;
    let mut bytesPerSample: i32 = (*(*adsi).pwfxDst).wBitsPerSample as i32 / 8;
    /* compute the number of entire blocks we can decode...
     * it's the min of the number of entire blocks in source buffer and the number
     * of entire blocks in destination buffer
     */
    let mut nblock: DWORD = min!(
        *nsrc / (*(*adsi).pwfxSrc).nBlockAlign as DWORD,
        *ndst / ((nsamp_blk * bytesPerSample) as DWORD),
    );

    *nsrc = nblock * (*(*adsi).pwfxSrc).nBlockAlign as DWORD;
    *ndst = nblock * nsamp_blk as DWORD * bytesPerSample as DWORD;

    nsamp_blk -= 1; /* remove the sample in block header */
    while nblock > 0 {
        let in_src: *const u8 = src;

        /* handle header first */
        sample = R16(src) as i32;
        stepIndex = *src.offset(2 as isize) as u32 as i32;
        clamp_step_index(core::ptr::addr_of_mut!(stepIndex));
        src = src.offset(4 as isize);
        W8_16(dst, sample as i16, bytesPerSample);
        dst = dst.offset(bytesPerSample as isize);

        nsamp = nsamp_blk;
        while nsamp > 0 {
            process_nibble(*src, core::ptr::addr_of_mut!(stepIndex), core::ptr::addr_of_mut!(sample));
            W8_16(dst, sample as i16, bytesPerSample);
            dst = dst.offset(bytesPerSample as isize);
            let fresh = src;
            src = src.offset(1);
            process_nibble(
                ((*fresh as i32) >> 4) as u8,
                core::ptr::addr_of_mut!(stepIndex),
                core::ptr::addr_of_mut!(sample),
            );
            W8_16(dst, sample as i16, bytesPerSample);
            dst = dst.offset(bytesPerSample as isize);
            nsamp -= 2;
        }
        /* we have now to realign the source pointer on block */
        src = in_src.offset((*(*adsi).pwfxSrc).nBlockAlign as isize);
        nblock -= 1;
    }
}

unsafe extern "C" fn cvtSS16imaK(
    mut adsi: PACMDRVSTREAMINSTANCE,
    mut src: *const ::core::ffi::c_uchar,
    mut nsrc: LPDWORD,
    mut dst: *mut ::core::ffi::c_uchar,
    mut ndst: LPDWORD,
) {
    let mut stepIndexL: ::core::ffi::c_int = 0;
    let mut stepIndexR: ::core::ffi::c_int = 0;
    let mut sampleL: ::core::ffi::c_int = 0;
    let mut sampleR: ::core::ffi::c_int = 0;
    let mut code1: BYTE = 0;
    let mut code2: BYTE = 0;
    let mut nsamp_blk: ::core::ffi::c_int =
        (*((*adsi).pwfxDst as LPIMAADPCMWAVEFORMAT)).wSamplesPerBlock as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut nsamp: ::core::ffi::c_int = 0;
    let mut nblock: DWORD = min!(
        (*nsrc).wrapping_div(
            (nsamp_blk * 2 * 2) as DWORD,
        ),
        (*ndst).wrapping_div((*(*adsi).pwfxDst).nBlockAlign as DWORD),
    );

    *nsrc = nblock.wrapping_mul(
        (nsamp_blk * 2 * 2) as DWORD,
    );
    *ndst = nblock.wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD);

    stepIndexL = (*((*adsi).dwDriver as *mut AcmAdpcmData)).stepIndexL as ::core::ffi::c_int;
    stepIndexR = (*((*adsi).dwDriver as *mut AcmAdpcmData)).stepIndexR as ::core::ffi::c_int;

    nsamp_blk -= 1;

    while nblock > 0 as DWORD {
        let mut in_dst: *mut ::core::ffi::c_uchar = dst;

        sampleL = R16(src) as ::core::ffi::c_int;
        src = src.offset(2 as isize);
        W16(dst, sampleL as ::core::ffi::c_short);
        dst = dst.offset(2 as isize);
        W16(dst, stepIndexL as ::core::ffi::c_short);
        dst = dst.offset(2 as isize);

        sampleR = R16(src) as ::core::ffi::c_int;
        src = src.offset(2 as isize);
        W16(dst, sampleR as ::core::ffi::c_short);
        dst = dst.offset(2 as isize);
        W16(dst, stepIndexR as ::core::ffi::c_short);
        dst = dst.offset(2 as isize);

        nsamp = nsamp_blk;
        while nsamp > 0 {
            i = 0;
            while i < 4 {
                code1 = generate_nibble(
                    R16(
                        src.offset(
                            ((4 * i + 0)
                                * 2) as isize,
                        ),
                    ) as ::core::ffi::c_int,
                    core::ptr::addr_of_mut!(stepIndexL),
                    core::ptr::addr_of_mut!(sampleL),
                ) as BYTE;
                code2 = generate_nibble(
                    R16(
                        src.offset(
                            ((4 * i + 2)
                                * 2) as isize,
                        ),
                    ) as ::core::ffi::c_int,
                    core::ptr::addr_of_mut!(stepIndexL),
                    core::ptr::addr_of_mut!(sampleL),
                ) as BYTE;
                let fresh18 = dst;
                dst = dst.offset(1);
                *fresh18 = ((code2 as ::core::ffi::c_int) << 4
                    | code1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                i += 1;
            }
            i = 0;
            while i < 4 {
                code1 = generate_nibble(
                    R16(
                        src.offset(
                            ((4 * i + 1)
                                * 2) as isize,
                        ),
                    ) as ::core::ffi::c_int,
                    core::ptr::addr_of_mut!(stepIndexR),
                    core::ptr::addr_of_mut!(sampleR),
                ) as BYTE;
                code2 = generate_nibble(
                    R16(
                        src.offset(
                            ((4 * i + 3)
                                * 2) as isize,
                        ),
                    ) as ::core::ffi::c_int,
                    core::ptr::addr_of_mut!(stepIndexR),
                    core::ptr::addr_of_mut!(sampleR),
                ) as BYTE;
                let fresh19 = dst;
                dst = dst.offset(1);
                *fresh19 = ((code2 as ::core::ffi::c_int) << 4
                    | code1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
                i += 1;
            }
            src = src.offset(32 as isize);
            nsamp -= 8;
        }
        dst = in_dst.offset((*(*adsi).pwfxDst).nBlockAlign as ::core::ffi::c_int as isize);
        nblock = nblock.wrapping_sub(1);
    }
    (*((*adsi).dwDriver as *mut AcmAdpcmData)).stepIndexL = stepIndexL as BYTE;
    (*((*adsi).dwDriver as *mut AcmAdpcmData)).stepIndexR = stepIndexR as BYTE;
}

unsafe extern "C" fn cvtMM16imaK(
    adsi: PACMDRVSTREAMINSTANCE,
    mut src: *const ::core::ffi::c_uchar,
    nsrc: LPDWORD,
    mut dst: *mut ::core::ffi::c_uchar,
    ndst: LPDWORD,
) {
    let mut stepIndex: ::core::ffi::c_int = 0;
    let mut sample: ::core::ffi::c_int = 0;
    let mut code1: BYTE = 0;
    let mut code2: BYTE = 0;
    let mut nsamp_blk: ::core::ffi::c_int =
        (*((*adsi).pwfxDst as LPIMAADPCMWAVEFORMAT)).wSamplesPerBlock as ::core::ffi::c_int;
    let mut nsamp: ::core::ffi::c_int = 0;
    let mut nblock: DWORD = min!(
        *nsrc / ((nsamp_blk * 2) as DWORD),
        *ndst / ((*(*adsi).pwfxDst).nBlockAlign as DWORD),
    );

    *nsrc = nblock * ((nsamp_blk * 2) as DWORD);
    *ndst = nblock * ((*(*adsi).pwfxDst).nBlockAlign as DWORD);

    stepIndex = (*((*adsi).dwDriver as *mut AcmAdpcmData)).stepIndexL as ::core::ffi::c_int;
    nsamp_blk -= 1;

    while nblock > 0 {
        let mut in_dst: *mut ::core::ffi::c_uchar = dst;

        sample = R16(src) as ::core::ffi::c_int;
        src = src.offset(2 as isize);
        W16(dst, sample as ::core::ffi::c_short);
        dst = dst.offset(2 as isize);
        *dst = stepIndex as ::core::ffi::c_uint as ::core::ffi::c_uchar;
        dst = dst.offset(2 as isize);

        nsamp = nsamp_blk;
        while nsamp > 0 {
            code1 = generate_nibble(
                R16(src) as ::core::ffi::c_int,
                ::core::ptr::addr_of_mut!(stepIndex),
                ::core::ptr::addr_of_mut!(sample),
            ) as BYTE;
            src = src.offset(2 as isize);
            code2 = generate_nibble(
                R16(src) as ::core::ffi::c_int,
                ::core::ptr::addr_of_mut!(stepIndex),
                ::core::ptr::addr_of_mut!(sample),
            ) as BYTE;
            src = src.offset(2 as isize);
            let fresh = dst;
            dst = dst.offset(1);
            *fresh = ((((code2 as ::core::ffi::c_int) << 4)
                | (code1 as ::core::ffi::c_int)) as ::core::ffi::c_uchar);
            nsamp -= 2;
        }
        dst = in_dst.offset((*(*adsi).pwfxDst).nBlockAlign as ::core::ffi::c_int as isize);
        nblock -= 1;
    }
    (*((*adsi).dwDriver as *mut AcmAdpcmData)).stepIndexL = stepIndex as BYTE;
}

unsafe extern "C" fn ADPCM_DriverDetails(add: PACMDRIVERDETAILSW) -> LRESULT {
    (*add).fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
    (*add).fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
    (*add).wMid = (MM_MICROSOFT as u16);
    (*add).wPid = (MM_MSFT_ACM_IMAADPCM as u16);
    (*add).vdwACM = 0x3320000;
    (*add).vdwDriver = 0x04000000;
    (*add).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    (*add).cFormatTags = 2; /* PCM, IMA ADPCM */
    (*add).cFilterTags = 0;
    (*add).hicon = core::ptr::null_mut();
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Microsoft IMA ADPCM\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szShortName) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szShortName)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Microsoft IMA ADPCM CODEC\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szLongName) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szLongName)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Brought to you by the Wine team...\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szCopyright) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szCopyright)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Refer to LICENSE file\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szLicensing) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szLicensing)) as i32
    );
    (*add).szFeatures[0 as usize] = 0;

    return (MMSYSERR_NOERROR) as LRESULT;
}

unsafe extern "C" fn ADPCM_FormatTagDetails(mut aftd: PACMFORMATTAGDETAILSW, mut dwQuery: DWORD) -> LRESULT {
    let mut run_inner: bool = false;
    match dwQuery {
        ACM_FORMATTAGDETAILSF_INDEX => {
            if (*aftd).dwFormatTagIndex >= 2 as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATTAGDETAILSF_LARGESTSIZE => {
            if (*aftd).dwFormatTag == WAVE_FORMAT_UNKNOWN as DWORD {
                (*aftd).dwFormatTagIndex = 1 as DWORD; /* WAVE_FORMAT_IMA_ADPCM is bigger than PCM */
            } else {
                /* fall through */
                run_inner = true;
            }
        }
        ACM_FORMATTAGDETAILSF_FORMATTAG => {
            run_inner = true;
        }
        _ => {
            WARN!("Unsupported query %08lx\n", dwQuery);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }

    if run_inner {
        match (*aftd).dwFormatTag {
            WAVE_FORMAT_PCM => {
                (*aftd).dwFormatTagIndex = 0 as DWORD;
            }
            WAVE_FORMAT_IMA_ADPCM => {
                (*aftd).dwFormatTagIndex = 1 as DWORD;
            }
            _ => {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
    }

    (*aftd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD;
    match (*aftd).dwFormatTagIndex {
        0 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_PCM as DWORD;
            (*aftd).cbFormatSize = ::core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(PCM_Formats) as DWORD;
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                RUSTCONV_WSTR_531DF8B27D96.as_ptr(),
            );
        }
        1 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_IMA_ADPCM as DWORD;
            (*aftd).cbFormatSize = ::core::mem::size_of::<IMAADPCMWAVEFORMAT>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(ADPCM_Formats) as DWORD;
            lstrcpyW(
                core::ptr::addr_of_mut!((*aftd).szFormatTag) as LPWSTR,
                RUSTCONV_WSTR_ACE3D81B14F0.as_ptr(),
            );
        }
        _ => {}
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_FormatDetails(mut afd: PACMFORMATDETAILSW, mut dwQuery: DWORD) -> LRESULT {
    match dwQuery {
        ACM_FORMATDETAILSF_FORMAT => {
            if ADPCM_GetFormatIndex((*afd).pwfx as *const WAVEFORMATEX) == (0xFFFFFFFF as DWORD) {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATDETAILSF_INDEX => {
            (*(*afd).pwfx).wFormatTag = (*afd).dwFormatTag as WORD;
            match (*afd).dwFormatTag {
                WAVE_FORMAT_PCM => {
                    if ((*afd).dwFormatIndex as usize) >= ARRAY_SIZE!(PCM_Formats) as usize {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = PCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = PCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = PCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    /* native MSACM uses a PCMWAVEFORMAT structure, so cbSize is not accessible
                     * afd->pwfx->cbSize = 0;
                     */
                    (*(*afd).pwfx).nBlockAlign = ((((*(*afd).pwfx).nChannels as i32)
                        * ((*(*afd).pwfx).wBitsPerSample as i32))
                        / (8 as i32)) as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec =
                        (*(*afd).pwfx).nSamplesPerSec.wrapping_mul((*(*afd).pwfx).nBlockAlign as DWORD);
                    // break
                }
                WAVE_FORMAT_IMA_ADPCM => {
                    if ((*afd).dwFormatIndex as usize) >= ARRAY_SIZE!(ADPCM_Formats) as usize {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = ADPCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = ADPCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = ADPCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    init_wfx_ima_adpcm((*afd).pwfx as *mut IMAADPCMWAVEFORMAT);
                    // break
                }
                _ => {
                    WARN!("Unsupported tag %08lx\n", (*afd).dwFormatTag);
                    return MMSYSERR_INVALPARAM as LRESULT;
                }
            }
            // break
        }
        _ => {
            WARN!("Unsupported query %08lx\n", dwQuery);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    }
    (*afd).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC as DWORD;
    (*afd).szFormat[0 as usize] = 0 as WCHAR; /* let MSACM format this for us... */

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_FormatSuggest(adfs: PACMDRVFORMATSUGGEST) -> LRESULT {
    /* some tests ... */
    if ((*adfs).cbwfxSrc as usize) < core::mem::size_of::<PCMWAVEFORMAT>()
        || ((*adfs).cbwfxDst as usize) < core::mem::size_of::<PCMWAVEFORMAT>()
        || (*(*adfs).pwfxSrc).wFormatTag == (*(*adfs).pwfxDst).wFormatTag
        || ADPCM_GetFormatIndex((*adfs).pwfxSrc as *const WAVEFORMATEX) == 0xFFFFFFFF
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }

    /* If no suggestion for destination, then copy source value */
    if ((*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NCHANNELS) == 0 {
        (*(*adfs).pwfxDst).nChannels = (*(*adfs).pwfxSrc).nChannels;
    }
    if ((*adfs).fdwSuggest & ACM_FORMATSUGGESTF_NSAMPLESPERSEC) == 0 {
        (*(*adfs).pwfxDst).nSamplesPerSec = (*(*adfs).pwfxSrc).nSamplesPerSec;
    }

    if ((*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WBITSPERSAMPLE) == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16) {
            (*(*adfs).pwfxDst).wBitsPerSample = 4;
        } else {
            (*(*adfs).pwfxDst).wBitsPerSample = 16;
        }
    }
    if ((*adfs).fdwSuggest & ACM_FORMATSUGGESTF_WFORMATTAG) == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16) {
            (*(*adfs).pwfxDst).wFormatTag = (WAVE_FORMAT_IMA_ADPCM as u16);
        } else {
            (*(*adfs).pwfxDst).wFormatTag = (WAVE_FORMAT_PCM as u16);
        }
    }

    /* recompute other values */
    match ((*(*adfs).pwfxDst).wFormatTag as i32) as u32 {
        WAVE_FORMAT_PCM => {
            if ((*adfs).cbwfxSrc as usize) < core::mem::size_of::<IMAADPCMWAVEFORMAT>() {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            (*(*adfs).pwfxDst).nBlockAlign = (((*(*adfs).pwfxDst).nChannels as i32
                * (*(*adfs).pwfxDst).wBitsPerSample as i32)
                / 8) as WORD;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul((*(*adfs).pwfxDst).nBlockAlign as DWORD);
            /* check if result is ok */
            if ADPCM_GetFormatIndex((*adfs).pwfxDst as *const WAVEFORMATEX) == 0xFFFFFFFF {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        WAVE_FORMAT_IMA_ADPCM => {
            if ((*adfs).cbwfxDst as usize) < core::mem::size_of::<IMAADPCMWAVEFORMAT>() {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            init_wfx_ima_adpcm((*adfs).pwfxDst as *mut IMAADPCMWAVEFORMAT);
            /* FIXME: not handling header overhead */

            /* check if result is ok */
            if ADPCM_GetFormatIndex((*adfs).pwfxDst as *const WAVEFORMATEX) == 0xFFFFFFFF {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        _ => {
            return ACMERR_NOTPOSSIBLE as LRESULT;
        }
    }

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_Reset(adsi: PACMDRVSTREAMINSTANCE, aad: *mut AcmAdpcmData) {
    (*aad).stepIndexR = 0 as BYTE;
    (*aad).stepIndexL = (*aad).stepIndexR;
}

unsafe extern "C" fn ADPCM_StreamOpen(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    let mut aad: *mut AcmAdpcmData = core::ptr::null_mut();
    let mut nspb: u32;

    assert!((((*adsi).fdwOpen & ACM_STREAMOPENF_ASYNC) == 0) as i32);

    if ADPCM_GetFormatIndex((*adsi).pwfxSrc) == 0xFFFFFFFF
        || ADPCM_GetFormatIndex((*adsi).pwfxDst) == 0xFFFFFFFF
    {
        return (ACMERR_NOTPOSSIBLE) as LRESULT;
    }

    aad = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<AcmAdpcmData>()) as SIZE_T,
    ) as *mut AcmAdpcmData;
    if aad == 0 as *mut AcmAdpcmData {
        return (MMSYSERR_NOMEM) as LRESULT;
    }

    (*adsi).dwDriver = aad as DWORD_PTR;

    'theEnd: {
        if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_PCM as u16)
        {
            break 'theEnd;
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_IMA_ADPCM as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_PCM as u16)
        {
            /* resampling or mono <=> stereo not available
             * ADPCM algo only define 16 bit per sample output
             * (The API seems to still allow 8 bit per sample output)
             */
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || ((*(*adsi).pwfxDst).wBitsPerSample != 16
                    && (*(*adsi).pwfxDst).wBitsPerSample != 8)
            {
                break 'theEnd;
            }

            nspb = (*((*adsi).pwfxSrc as LPIMAADPCMWAVEFORMAT)).wSamplesPerBlock as u32;

            /* we check that in a block, after the header, samples are present on
             * 4-sample packet pattern
             * we also check that the block alignment is bigger than the expected size
             */
            if (nspb.wrapping_sub(1) & 3)
                != 0
            {
                break 'theEnd;
            }
            if nspb
                .wrapping_sub(1)
                .wrapping_div(2)
                .wrapping_add(4)
                .wrapping_mul((*(*adsi).pwfxSrc).nChannels as u32)
                < (*(*adsi).pwfxSrc).nBlockAlign as u32
            {
                break 'theEnd;
            }

            /* adpcm decoding... */
            if (*(*adsi).pwfxDst).wBitsPerSample == 16
                && (*(*adsi).pwfxDst).nChannels == 2
            {
                (*aad).convert = Some(cvtSSima16K);
            }
            if (*(*adsi).pwfxDst).wBitsPerSample == 16
                && (*(*adsi).pwfxDst).nChannels == 1
            {
                (*aad).convert = Some(cvtMMimaK);
            }
            if (*(*adsi).pwfxDst).wBitsPerSample == 8
                && (*(*adsi).pwfxDst).nChannels == 1
            {
                (*aad).convert = Some(cvtMMimaK);
            }
            /* FIXME: Stereo support for 8bit samples*/
            if (*(*adsi).pwfxDst).wBitsPerSample == 8
                && (*(*adsi).pwfxDst).nChannels == 2
            {
                break 'theEnd;
            }
        } else if (*(*adsi).pwfxSrc).wFormatTag == (WAVE_FORMAT_PCM as u16)
            && (*(*adsi).pwfxDst).wFormatTag == (WAVE_FORMAT_IMA_ADPCM as u16)
        {
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || (*(*adsi).pwfxSrc).wBitsPerSample != 16
            {
                break 'theEnd;
            }

            nspb = (*((*adsi).pwfxDst as LPIMAADPCMWAVEFORMAT)).wSamplesPerBlock as u32;

            /* we check that in a block, after the header, samples are present on
             * 4-sample packet pattern
             * we also check that the block alignment is bigger than the expected size
             */
            if (nspb.wrapping_sub(1) & 3)
                != 0
            {
                break 'theEnd;
            }
            if nspb
                .wrapping_sub(1)
                .wrapping_div(2)
                .wrapping_add(4)
                .wrapping_mul((*(*adsi).pwfxDst).nChannels as u32)
                < (*(*adsi).pwfxDst).nBlockAlign as u32
            {
                break 'theEnd;
            }

            /* adpcm coding... */
            if (*(*adsi).pwfxSrc).wBitsPerSample == 16
                && (*(*adsi).pwfxSrc).nChannels == 2
            {
                (*aad).convert = Some(cvtSS16imaK);
            }
            if (*(*adsi).pwfxSrc).wBitsPerSample == 16
                && (*(*adsi).pwfxSrc).nChannels == 1
            {
                (*aad).convert = Some(cvtMM16imaK);
            }
        } else {
            break 'theEnd;
        }
        ADPCM_Reset(adsi, aad);

        return (MMSYSERR_NOERROR) as LRESULT;
    }

    HeapFree(GetProcessHeap(), 0, aad as PVOID);
    (*adsi).dwDriver = 0;
    return (MMSYSERR_NOTSUPPORTED) as LRESULT;
}

unsafe extern "C" fn ADPCM_StreamClose(mut adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    HeapFree(GetProcessHeap(), 0 as DWORD, (*adsi).dwDriver as *mut core::ffi::c_void);
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_StreamSize(adsi: *const ACMDRVSTREAMINSTANCE, adss: PACMDRVSTREAMSIZE) -> LRESULT {
    let mut nblocks: DWORD = 0;
    if (*adss).fdwSize == ACM_STREAMSIZEF_DESTINATION {
        /* cbDstLength => cbSrcLength */
        if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
            && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_IMA_ADPCM as i32)
        {
            nblocks = (*adss).cbDstLength.wrapping_div((*(*adsi).pwfxDst).nBlockAlign as DWORD);
            if nblocks == 0 as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            (*adss).cbSrcLength = nblocks
                .wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD)
                .wrapping_mul(((*adsi).pwfxDst as *mut IMAADPCMWAVEFORMAT).read().wSamplesPerBlock as DWORD);
        } else if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_IMA_ADPCM as i32)
            && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
        {
            nblocks = (*adss).cbDstLength.wrapping_div(
                ((*(*adsi).pwfxDst).nBlockAlign as i32
                    * ((*adsi).pwfxSrc as *mut IMAADPCMWAVEFORMAT).read().wSamplesPerBlock as i32) as DWORD,
            );
            if nblocks == 0 as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            (*adss).cbSrcLength = nblocks.wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
        } else {
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    } else if (*adss).fdwSize == ACM_STREAMSIZEF_SOURCE {
        /* cbSrcLength => cbDstLength */
        if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
            && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_IMA_ADPCM as i32)
        {
            nblocks = (*adss).cbSrcLength.wrapping_div(
                ((*(*adsi).pwfxSrc).nBlockAlign as i32
                    * ((*adsi).pwfxDst as *mut IMAADPCMWAVEFORMAT).read().wSamplesPerBlock as i32) as DWORD,
            );
            if nblocks == 0 as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            if (*adss).cbSrcLength.wrapping_rem(
                ((*(*adsi).pwfxSrc).nBlockAlign as i32
                    * ((*adsi).pwfxDst as *mut IMAADPCMWAVEFORMAT).read().wSamplesPerBlock as i32) as DWORD,
            ) != 0
            {
                /* Round block count up. */
                nblocks = nblocks.wrapping_add(1);
            }
            (*adss).cbDstLength = nblocks.wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD);
        } else if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_IMA_ADPCM as i32)
            && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
        {
            nblocks = (*adss).cbSrcLength.wrapping_div((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
            if nblocks == 0 as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            if (*adss).cbSrcLength.wrapping_rem((*(*adsi).pwfxSrc).nBlockAlign as DWORD) != 0 {
                /* Round block count up. */
                nblocks = nblocks.wrapping_add(1);
            }
            (*adss).cbDstLength = nblocks
                .wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD)
                .wrapping_mul(((*adsi).pwfxSrc as *mut IMAADPCMWAVEFORMAT).read().wSamplesPerBlock as DWORD);
        } else {
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
    } else {
        WARN!("Unsupported query %08lx\n", (*adss).fdwSize);
        return MMSYSERR_NOTSUPPORTED as LRESULT;
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_StreamConvert(adsi: PACMDRVSTREAMINSTANCE, adsh: PACMDRVSTREAMHEADER) -> LRESULT {
    let mut aad: *mut AcmAdpcmData = (*adsi).dwDriver as *mut AcmAdpcmData;
    let mut nsrc: DWORD = (*adsh).cbSrcLength;
    let mut ndst: DWORD = (*adsh).cbDstLength;

    if (*adsh).fdwConvert & !(ACM_STREAMCONVERTF_BLOCKALIGN | ACM_STREAMCONVERTF_END | ACM_STREAMCONVERTF_START) as DWORD != 0
    {
        FIXME!("Unsupported fdwConvert (%08lx), ignoring it\n", (*adsh).fdwConvert);
    }
    /* ACM_STREAMCONVERTF_BLOCKALIGN
     *	currently all conversions are block aligned, so do nothing for this flag
     * ACM_STREAMCONVERTF_END
     *	no pending data, so do nothing for this flag
     */
    if (*adsh).fdwConvert & ACM_STREAMCONVERTF_START as DWORD != 0
    {
        ADPCM_Reset(adsi, aad);
    }

    (*aad).convert.unwrap_unchecked()(
        adsi,
        (*adsh).pbSrc as *const ::core::ffi::c_uchar,
        &raw mut nsrc,
        (*adsh).pbDst as *mut ::core::ffi::c_uchar,
        &raw mut ndst,
    );
    (*adsh).cbSrcLengthUsed = nsrc;
    (*adsh).cbDstLengthUsed = ndst;

    return MMSYSERR_NOERROR as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn ADPCM_DriverProc(
    dwDevID: DWORD_PTR,
    hDriv: HDRVR,
    wMsg: UINT,
    dwParam1: LPARAM,
    dwParam2: LPARAM,
) -> LRESULT {
    WINE_TRACE!("(%08Ix %p %04x %08Ix %08Ix);\n", dwDevID, hDriv, wMsg, dwParam1, dwParam2);

    match wMsg {
        DRV_LOAD => return 1,
        DRV_FREE => return 1,
        DRV_OPEN => return 1,
        DRV_CLOSE => return ADPCM_drvClose(dwDevID),
        DRV_ENABLE => return 1,
        DRV_DISABLE => return 1,
        DRV_QUERYCONFIGURE => return 1,
        DRV_CONFIGURE => {
            MessageBoxA(
                core::ptr::null_mut(),
                b"MSACM IMA ADPCM filter !\0" as *const u8 as LPCSTR,
                b"Wine Driver\0" as *const u8 as LPCSTR,
                MB_OK as UINT,
            );
            return 1;
        }
        DRV_INSTALL => return DRVCNF_RESTART as LRESULT,
        DRV_REMOVE => return DRVCNF_RESTART as LRESULT,

        // no caching from other ACM drivers is done so far
        ACMDM_DRIVER_NOTIFY => return MMSYSERR_NOERROR as LRESULT,

        ACMDM_DRIVER_DETAILS => {
            return ADPCM_DriverDetails(dwParam1 as PACMDRIVERDETAILSW);
        }

        ACMDM_FORMATTAG_DETAILS => {
            return ADPCM_FormatTagDetails(dwParam1 as PACMFORMATTAGDETAILSW, dwParam2 as DWORD);
        }

        ACMDM_FORMAT_DETAILS => {
            return ADPCM_FormatDetails(dwParam1 as PACMFORMATDETAILSW, dwParam2 as DWORD);
        }

        ACMDM_FORMAT_SUGGEST => {
            return ADPCM_FormatSuggest(dwParam1 as PACMDRVFORMATSUGGEST);
        }

        ACMDM_STREAM_OPEN => {
            return ADPCM_StreamOpen(dwParam1 as PACMDRVSTREAMINSTANCE);
        }

        ACMDM_STREAM_CLOSE => {
            return ADPCM_StreamClose(dwParam1 as PACMDRVSTREAMINSTANCE);
        }

        ACMDM_STREAM_SIZE => {
            return ADPCM_StreamSize(
                dwParam1 as PACMDRVSTREAMINSTANCE as *const ACMDRVSTREAMINSTANCE,
                dwParam2 as PACMDRVSTREAMSIZE,
            );
        }

        ACMDM_STREAM_CONVERT => {
            return ADPCM_StreamConvert(
                dwParam1 as PACMDRVSTREAMINSTANCE,
                dwParam2 as PACMDRVSTREAMHEADER,
            );
        }

        // this converter is not a hardware driver / not a filter /
        // only needed for asynchronous driver... we aren't, so just say it
        ACMDM_HARDWARE_WAVE_CAPS_INPUT
        | ACMDM_HARDWARE_WAVE_CAPS_OUTPUT
        | ACMDM_FILTERTAG_DETAILS
        | ACMDM_FILTER_DETAILS
        | ACMDM_STREAM_RESET => return MMSYSERR_NOTSUPPORTED as LRESULT,

        // nothing special to do here... so don't do anything
        ACMDM_STREAM_PREPARE | ACMDM_STREAM_UNPREPARE => return MMSYSERR_NOERROR as LRESULT,

        _ => return DefDriverProc(dwDevID, hDriv, wMsg, dwParam1, dwParam2),
    }
}
