// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_370600F30CE2: [u16; 16] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x0020,
    0x0041, 0x0044, 0x0050, 0x0043, 0x004D, 0x0000,
];
pub static RUSTCONV_WSTR_531DF8B27D96: [u16; 4] = [0x0050u16, 0x0043, 0x004D, 0x0000];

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

static mut MS_Delta: [::core::ffi::c_int; 16] = [
    230 as ::core::ffi::c_int,
    230 as ::core::ffi::c_int,
    230 as ::core::ffi::c_int,
    230 as ::core::ffi::c_int,
    307 as ::core::ffi::c_int,
    409 as ::core::ffi::c_int,
    512 as ::core::ffi::c_int,
    614 as ::core::ffi::c_int,
    768 as ::core::ffi::c_int,
    614 as ::core::ffi::c_int,
    512 as ::core::ffi::c_int,
    409 as ::core::ffi::c_int,
    307 as ::core::ffi::c_int,
    230 as ::core::ffi::c_int,
    230 as ::core::ffi::c_int,
    230 as ::core::ffi::c_int,
];

static mut MSADPCM_CoeffSet: [ADPCMCOEFSET; 7] = [
    adpcmcoef_tag {
        iCoef1: 256 as ::core::ffi::c_short,
        iCoef2: 0 as ::core::ffi::c_short,
    },
    adpcmcoef_tag {
        iCoef1: 512 as ::core::ffi::c_short,
        iCoef2: -(256 as ::core::ffi::c_int) as ::core::ffi::c_short,
    },
    adpcmcoef_tag {
        iCoef1: 0 as ::core::ffi::c_short,
        iCoef2: 0 as ::core::ffi::c_short,
    },
    adpcmcoef_tag {
        iCoef1: 192 as ::core::ffi::c_short,
        iCoef2: 64 as ::core::ffi::c_short,
    },
    adpcmcoef_tag {
        iCoef1: 240 as ::core::ffi::c_short,
        iCoef2: 0 as ::core::ffi::c_short,
    },
    adpcmcoef_tag {
        iCoef1: 460 as ::core::ffi::c_short,
        iCoef2: -(208 as ::core::ffi::c_int) as ::core::ffi::c_short,
    },
    adpcmcoef_tag {
        iCoef1: 392 as ::core::ffi::c_short,
        iCoef2: -(232 as ::core::ffi::c_int) as ::core::ffi::c_short,
    },
];

// WINE_DEFAULT_DEBUG_CHANNEL(adpcm): debug channel declaration; logging goes through DPRINT1!/ERR!/WARN! macros.

#[repr(C)]
pub struct AcmAdpcmData {
    // C: `void (*convert)(...)` -- a nullable pointer (ADPCM_Reset/Prepare leave it NULL until chosen).
    pub convert: Option<
        unsafe extern "C" fn(
            adsi: *const ACMDRVSTREAMINSTANCE,
            arg2: *const u8,
            arg3: LPDWORD,
            arg4: *mut u8,
            arg5: LPDWORD,
        ),
    >,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Format {
    pub nChannels: i32,
    pub nBits: i32,
    pub rate: i32,
}

unsafe extern "C" fn ADPCM_drvOpen(str: LPCSTR) -> LRESULT {
    1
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
            fmts = &raw const PCM_Formats as *const Format;
        }
        WAVE_FORMAT_ADPCM => {
            hi = ARRAY_SIZE!(ADPCM_Formats) as ::core::ffi::c_int;
            fmts = &raw const ADPCM_Formats as *const Format;
        }
        _ => {
            return 0xFFFFFFFF as DWORD;
        }
    }

    i = 0 as ::core::ffi::c_int;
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
            if 3 as ::core::ffi::c_int > (*wfx).nChannels as ::core::ffi::c_int
                && (*wfx).nChannels as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && (*wfx).nAvgBytesPerSec
                    == (2 as DWORD)
                        .wrapping_mul((*wfx).nSamplesPerSec)
                        .wrapping_mul((*wfx).nChannels as DWORD)
                && (*wfx).nBlockAlign as ::core::ffi::c_int
                    == 2 as ::core::ffi::c_int * (*wfx).nChannels as ::core::ffi::c_int
                && (*wfx).wBitsPerSample as ::core::ffi::c_int == 16 as ::core::ffi::c_int
            {
                return hi as DWORD;
            }
        }
        WAVE_FORMAT_ADPCM => {
            if 3 as ::core::ffi::c_int > (*wfx).nChannels as ::core::ffi::c_int
                && (*wfx).nChannels as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && (*wfx).wBitsPerSample as ::core::ffi::c_int == 4 as ::core::ffi::c_int
                && (*wfx).cbSize as ::core::ffi::c_int == 32 as ::core::ffi::c_int
            {
                return hi as DWORD;
            }
        }
        _ => {}
    }

    return 0xFFFFFFFF as DWORD;
}

unsafe extern "C" fn init_wfx_adpcm(awfx: *mut ADPCMWAVEFORMAT) {
    let pwfx: *mut WAVEFORMATEX = core::ptr::addr_of_mut!((*awfx).wfx);

    /* we assume wFormatTag, nChannels, nSamplesPerSec and wBitsPerSample
     * have been initialized... */

    if (*pwfx).wFormatTag as ::core::ffi::c_int != (WAVE_FORMAT_ADPCM as i32) {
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
    (*pwfx).cbSize = ((2 as usize)
        .wrapping_mul(::core::mem::size_of::<WORD>())
        .wrapping_add(
            (7 as usize)
                .wrapping_mul(::core::mem::size_of::<ADPCMCOEFSET>()),
        )) as WORD;
    /* 7 is the size of the block head (which contains two samples) */

    (*awfx).wSamplesPerBlock = (((*pwfx).nBlockAlign as ::core::ffi::c_int
        * 2
        / (*pwfx).nChannels as ::core::ffi::c_int)
        - 12) as WORD;
    (*pwfx).nAvgBytesPerSec = (*pwfx)
        .nSamplesPerSec
        .wrapping_mul((*pwfx).nBlockAlign as DWORD)
        / ((*awfx).wSamplesPerBlock as DWORD);
    (*awfx).wNumCoef = 7 as WORD;
    memcpy(
        core::ptr::addr_of_mut!((*awfx).aCoef) as *mut ::core::ffi::c_void,
        core::ptr::addr_of!(MSADPCM_CoeffSet) as *const ::core::ffi::c_void,
        (7 as usize)
            .wrapping_mul(::core::mem::size_of::<ADPCMCOEFSET>()),
    );
}

unsafe extern "C" fn R16(src: *const ::core::ffi::c_uchar) -> ::core::ffi::c_short {
    return ((*src.offset(0 as isize) as ::core::ffi::c_ushort)
        | ((*src.offset(1 as isize) as ::core::ffi::c_ushort)
            << 8)) as ::core::ffi::c_short;
}

unsafe extern "C" fn W16(dst: *mut u8, s: i16) {
    *dst.offset(0 as isize) = LOBYTE!(s);
    *dst.offset(1 as isize) = HIBYTE!(s);
}

unsafe extern "C" fn clamp_sample(sample: *mut i32) {
    if *sample < -32768 {
        *sample = -32768;
    }
    if *sample > 32767 {
        *sample = 32767;
    }
}

unsafe extern "C" fn process_nibble(
    nibble: u32,
    idelta: *mut i32,
    sample1: *mut i32,
    sample2: *mut i32,
    coeff: *const ADPCMCOEFSET,
) {
    let mut sample: i32 = 0;
    let mut snibble: i32 = 0;

    /* nibble is in fact a signed 4 bit integer => propagate sign if needed */
    snibble = (if (nibble & 0x08) != 0 {
        nibble.wrapping_sub(16)
    } else {
        nibble
    }) as i32;
    sample = (((*sample1) * ((*coeff).iCoef1 as i32)) + ((*sample2) * ((*coeff).iCoef2 as i32)))
        / 256
        + snibble * (*idelta);
    clamp_sample(core::ptr::addr_of_mut!(sample));

    *sample2 = *sample1;
    *sample1 = sample;
    *idelta = (MS_Delta[nibble as usize] * (*idelta)) / 256;
    if *idelta < 16 {
        *idelta = 16;
    }
}

unsafe extern "C" fn C168(s: ::core::ffi::c_short) -> ::core::ffi::c_uchar {
    return (HIBYTE!(s) as ::core::ffi::c_uchar) ^ (0x80 as ::core::ffi::c_uchar);
}

unsafe extern "C" fn cvtSSms16K(
    adsi: *const ACMDRVSTREAMINSTANCE,
    mut src: *const u8,
    nsrc: LPDWORD,
    mut dst: *mut u8,
    ndst: LPDWORD,
) {
    let mut ideltaL: i32 = 0;
    let mut ideltaR: i32 = 0;
    let mut sample1L: i32 = 0;
    let mut sample2L: i32 = 0;
    let mut sample1R: i32 = 0;
    let mut sample2R: i32 = 0;
    let mut coeffL: ADPCMCOEFSET = core::mem::zeroed();
    let mut coeffR: ADPCMCOEFSET = core::mem::zeroed();
    let mut nsamp: i32 = 0;
    let mut nsamp_blk: i32 =
        (*((*adsi).pwfxSrc as *mut ADPCMWAVEFORMAT)).wSamplesPerBlock as i32;
    let mut nblock: DWORD = min!(
        *nsrc / (*(*adsi).pwfxSrc).nBlockAlign as DWORD,
        *ndst / (nsamp_blk * (*(*adsi).pwfxDst).nBlockAlign as i32) as DWORD,
    );

    *nsrc = nblock * (*(*adsi).pwfxSrc).nBlockAlign as DWORD;
    *ndst = nblock * nsamp_blk as DWORD * (*(*adsi).pwfxDst).nBlockAlign as DWORD;

    nsamp_blk -= 2; /* see below for samples from block head */
    while nblock > 0 {
        let in_src: *const u8 = src;

        /* Catch a problem from Tomb Raider III (bug 21000) where it passes
         * invalid data after a valid sequence of blocks */
        if *src > 6 || *src.add(1) > 6
        {
            /* Recalculate the amount of used output buffer. We are not changing
             * nsrc, let's assume the bad data was parsed */
            *ndst = (*ndst).wrapping_sub(
                nblock
                    .wrapping_mul(nsamp_blk as DWORD)
                    .wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD),
            );
            WARN!("Invalid ADPCM data, stopping conversion\n");
            break;
        }
        let fresh15 = src;
        src = src.add(1);
        coeffL = MSADPCM_CoeffSet[*fresh15 as usize];
        let fresh16 = src;
        src = src.add(1);
        coeffR = MSADPCM_CoeffSet[*fresh16 as usize];

        ideltaL = R16(src) as i32;    src = src.add(2);
        ideltaR = R16(src) as i32;    src = src.add(2);
        sample1L = R16(src) as i32;   src = src.add(2);
        sample1R = R16(src) as i32;   src = src.add(2);
        sample2L = R16(src) as i32;   src = src.add(2);
        sample2R = R16(src) as i32;   src = src.add(2);

        if (*(*adsi).pwfxDst).wBitsPerSample as i32 == 8 {
            /* store samples from block head */
            *dst = C168(sample2L as i16);      dst = dst.add(1);
            *dst = C168(sample2R as i16);      dst = dst.add(1);
            *dst = C168(sample1L as i16);      dst = dst.add(1);
            *dst = C168(sample1R as i16);      dst = dst.add(1);

            nsamp = nsamp_blk;
            while nsamp > 0 {
                process_nibble(
                    ((*src as i32) >> 4) as u32,
                    addr_of_mut!(ideltaL),
                    addr_of_mut!(sample1L),
                    addr_of_mut!(sample2L),
                    addr_of_mut!(coeffL),
                );
                *dst = C168(sample1L as i16); dst = dst.add(1);
                let fresh17 = src;
                src = src.add(1);
                process_nibble(
                    ((*fresh17 as i32) & 0x0F) as u32,
                    addr_of_mut!(ideltaR),
                    addr_of_mut!(sample1R),
                    addr_of_mut!(sample2R),
                    addr_of_mut!(coeffR),
                );
                *dst = C168(sample1R as i16); dst = dst.add(1);
                nsamp -= 1;
            }
        } else if (*(*adsi).pwfxDst).wBitsPerSample as i32 == 16 {
            /* store samples from block head */
            W16(dst, sample2L as i16);      dst = dst.add(2);
            W16(dst, sample2R as i16);      dst = dst.add(2);
            W16(dst, sample1L as i16);      dst = dst.add(2);
            W16(dst, sample1R as i16);      dst = dst.add(2);

            nsamp = nsamp_blk;
            while nsamp > 0 {
                process_nibble(
                    ((*src as i32) >> 4) as u32,
                    addr_of_mut!(ideltaL),
                    addr_of_mut!(sample1L),
                    addr_of_mut!(sample2L),
                    addr_of_mut!(coeffL),
                );
                W16(dst, sample1L as i16); dst = dst.add(2);
                let fresh18 = src;
                src = src.add(1);
                process_nibble(
                    ((*fresh18 as i32) & 0x0F) as u32,
                    addr_of_mut!(ideltaR),
                    addr_of_mut!(sample1R),
                    addr_of_mut!(sample2R),
                    addr_of_mut!(coeffR),
                );
                W16(dst, sample1R as i16); dst = dst.add(2);
                nsamp -= 1;
            }
        }
        src = in_src.add((*(*adsi).pwfxSrc).nBlockAlign as usize);
        nblock = nblock.wrapping_sub(1);
    }
}

unsafe extern "C" fn cvtMMms16K(
    adsi: *const ACMDRVSTREAMINSTANCE,
    src: *const ::core::ffi::c_uchar,
    nsrc: LPDWORD,
    dst: *mut ::core::ffi::c_uchar,
    ndst: LPDWORD,
) {
    let mut src = src;
    let mut dst = dst;
    let mut idelta: ::core::ffi::c_int = 0;
    let mut sample1: ::core::ffi::c_int = 0;
    let mut sample2: ::core::ffi::c_int = 0;
    let mut coeff: ADPCMCOEFSET = ADPCMCOEFSET { iCoef1: 0, iCoef2: 0 };
    let mut nsamp: ::core::ffi::c_int = 0;
    let mut nsamp_blk: ::core::ffi::c_int =
        (*((*adsi).pwfxSrc as *mut ADPCMWAVEFORMAT)).wSamplesPerBlock as ::core::ffi::c_int;
    let mut nblock: DWORD = {
        let a: DWORD = *nsrc / ((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
        let b: DWORD = *ndst / ((nsamp_blk * (*(*adsi).pwfxDst).nBlockAlign as ::core::ffi::c_int) as DWORD);
        if a < b { a } else { b }
    };

    *nsrc = nblock * ((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
    *ndst = nblock * (nsamp_blk as DWORD) * ((*(*adsi).pwfxDst).nBlockAlign as DWORD);

    nsamp_blk -= 2; /* see below for samples from block head */
    while nblock > 0 {
        let in_src: *const ::core::ffi::c_uchar = src;

        /* Catch a problem from Lord of the Rings War of the Ring where it
         * passes invalid data. */
        if (*src as ::core::ffi::c_int) > 6 {
            *ndst -= nblock * (nsamp_blk as DWORD) * ((*(*adsi).pwfxDst).nBlockAlign as DWORD);
            WARN!("Invalid ADPCM data, stopping conversion\n");
            break;
        } else {
            let fresh19 = src;
            src = src.offset(1);
            coeff = MSADPCM_CoeffSet[*fresh19 as usize];

            idelta = R16(src) as ::core::ffi::c_int;
            src = src.offset(2 as isize);
            sample1 = R16(src) as ::core::ffi::c_int;
            src = src.offset(2 as isize);
            sample2 = R16(src) as ::core::ffi::c_int;
            src = src.offset(2 as isize);

            /* store samples from block head */
            if (*(*adsi).pwfxDst).wBitsPerSample as ::core::ffi::c_int == 8 {
                *dst = C168(sample2 as ::core::ffi::c_short);
                dst = dst.offset(1);
                *dst = C168(sample1 as ::core::ffi::c_short);
                dst = dst.offset(1);

                nsamp = nsamp_blk;
                while nsamp > 0 {
                    process_nibble(
                        ((*src as ::core::ffi::c_int) >> 4) as ::core::ffi::c_uint,
                        core::ptr::addr_of_mut!(idelta),
                        core::ptr::addr_of_mut!(sample1),
                        core::ptr::addr_of_mut!(sample2),
                        core::ptr::addr_of_mut!(coeff),
                    );
                    *dst = C168(sample1 as ::core::ffi::c_short);
                    dst = dst.offset(1);
                    let fresh20 = src;
                    src = src.offset(1);
                    process_nibble(
                        ((*fresh20 as ::core::ffi::c_int) & 0x0F) as ::core::ffi::c_uint,
                        core::ptr::addr_of_mut!(idelta),
                        core::ptr::addr_of_mut!(sample1),
                        core::ptr::addr_of_mut!(sample2),
                        core::ptr::addr_of_mut!(coeff),
                    );
                    *dst = C168(sample1 as ::core::ffi::c_short);
                    dst = dst.offset(1);
                    nsamp -= 2;
                }
            } else if (*(*adsi).pwfxDst).wBitsPerSample as ::core::ffi::c_int == 16 {
                W16(dst, sample2 as ::core::ffi::c_short);
                dst = dst.offset(2 as isize);
                W16(dst, sample1 as ::core::ffi::c_short);
                dst = dst.offset(2 as isize);

                nsamp = nsamp_blk;
                while nsamp > 0 {
                    process_nibble(
                        ((*src as ::core::ffi::c_int) >> 4) as ::core::ffi::c_uint,
                        core::ptr::addr_of_mut!(idelta),
                        core::ptr::addr_of_mut!(sample1),
                        core::ptr::addr_of_mut!(sample2),
                        core::ptr::addr_of_mut!(coeff),
                    );
                    W16(dst, sample1 as ::core::ffi::c_short);
                    dst = dst.offset(2 as isize);
                    let fresh21 = src;
                    src = src.offset(1);
                    process_nibble(
                        ((*fresh21 as ::core::ffi::c_int) & 0x0F) as ::core::ffi::c_uint,
                        core::ptr::addr_of_mut!(idelta),
                        core::ptr::addr_of_mut!(sample1),
                        core::ptr::addr_of_mut!(sample2),
                        core::ptr::addr_of_mut!(coeff),
                    );
                    W16(dst, sample1 as ::core::ffi::c_short);
                    dst = dst.offset(2 as isize);
                    nsamp -= 2;
                }
            }

            src = in_src.offset((*(*adsi).pwfxSrc).nBlockAlign as ::core::ffi::c_int as isize);
            nblock = nblock.wrapping_sub(1);
        }
    }
}
unsafe extern "C" fn ADPCM_DriverDetails(add: PACMDRIVERDETAILSW) -> LRESULT {
    (*add).fccType = ACMDRIVERDETAILS_FCCTYPE_AUDIOCODEC;
    (*add).fccComp = ACMDRIVERDETAILS_FCCCOMP_UNDEFINED;
    (*add).wMid = (MM_MICROSOFT as u16);
    (*add).wPid = (MM_MSFT_ACM_MSADPCM as u16);
    (*add).vdwACM = 0x01000000;
    (*add).vdwDriver = 0x01000000;
    (*add).fdwSupport = ACMDRIVERDETAILS_SUPPORTF_CODEC;
    (*add).cFormatTags = 2; /* PCM, MS ADPCM */
    (*add).cFilterTags = 0;
    (*add).hicon = core::ptr::null_mut();
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"MS-ADPCM\0".as_ptr() as LPCSTR,
        -1,
        core::ptr::addr_of_mut!((*add).szShortName) as LPWSTR,
        (ARRAY_SIZE_PACKED!((*add).szShortName)) as i32
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        b"Wine MS ADPCM converter\0".as_ptr() as LPCSTR,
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
            if (*aftd).dwFormatTagIndex >= 2 {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATTAGDETAILSF_LARGESTSIZE => {
            if (*aftd).dwFormatTag == WAVE_FORMAT_UNKNOWN {
                (*aftd).dwFormatTagIndex = 1 as DWORD; /* WAVE_FORMAT_ADPCM is bigger than PCM */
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
            WAVE_FORMAT_ADPCM => {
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
            (*aftd).cbFormatSize = core::mem::size_of::<PCMWAVEFORMAT>() as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(PCM_Formats) as DWORD;
            lstrcpyW(&raw mut (*aftd).szFormatTag as LPWSTR, RUSTCONV_WSTR_531DF8B27D96.as_ptr());
        }
        1 => {
            (*aftd).dwFormatTag = WAVE_FORMAT_ADPCM as DWORD;
            (*aftd).cbFormatSize = (core::mem::size_of::<ADPCMWAVEFORMAT>()
                + (7 - 1) as usize
                    * core::mem::size_of::<ADPCMCOEFSET>()) as DWORD;
            (*aftd).cStandardFormats = ARRAY_SIZE!(ADPCM_Formats) as DWORD;
            lstrcpyW(&raw mut (*aftd).szFormatTag as LPWSTR, RUSTCONV_WSTR_370600F30CE2.as_ptr());
        }
        _ => {}
    }
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_FormatDetails(afd: PACMFORMATDETAILSW, dwQuery: DWORD) -> LRESULT {
    match dwQuery {
        ACM_FORMATDETAILSF_FORMAT => {
            if ADPCM_GetFormatIndex((*afd).pwfx as *const WAVEFORMATEX) == 0xFFFFFFFF as DWORD {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        ACM_FORMATDETAILSF_INDEX => {
            (*(*afd).pwfx).wFormatTag = (*afd).dwFormatTag as WORD;
            match (*afd).dwFormatTag {
                WAVE_FORMAT_PCM => {
                    if (*afd).dwFormatIndex >= ARRAY_SIZE!(PCM_Formats) as DWORD {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = PCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = PCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = PCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    /* native MSACM uses a PCMWAVEFORMAT structure, so cbSize is not accessible
                     * afd->pwfx->cbSize = 0;
                     */
                    (*(*afd).pwfx).nBlockAlign = ((((*(*afd).pwfx).nChannels as core::ffi::c_int)
                        * ((*(*afd).pwfx).wBitsPerSample as core::ffi::c_int))
                        / (8 as core::ffi::c_int)) as WORD;
                    (*(*afd).pwfx).nAvgBytesPerSec = (*(*afd).pwfx)
                        .nSamplesPerSec
                        .wrapping_mul((*(*afd).pwfx).nBlockAlign as DWORD);
                }
                WAVE_FORMAT_ADPCM => {
                    if (*afd).dwFormatIndex >= ARRAY_SIZE!(ADPCM_Formats) as DWORD {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    if ((*afd).cbwfx as usize)
                        < core::mem::size_of::<ADPCMWAVEFORMAT>()
                            + (7 - 1) as usize
                                * core::mem::size_of::<ADPCMCOEFSET>()
                    {
                        return ACMERR_NOTPOSSIBLE as LRESULT;
                    }
                    (*(*afd).pwfx).nChannels = ADPCM_Formats[(*afd).dwFormatIndex as usize].nChannels as WORD;
                    (*(*afd).pwfx).nSamplesPerSec = ADPCM_Formats[(*afd).dwFormatIndex as usize].rate as DWORD;
                    (*(*afd).pwfx).wBitsPerSample = ADPCM_Formats[(*afd).dwFormatIndex as usize].nBits as WORD;
                    init_wfx_adpcm((*afd).pwfx as *mut ADPCMWAVEFORMAT);
                }
                _ => {
                    WARN!("Unsupported tag %08lx\n", (*afd).dwFormatTag);
                    return MMSYSERR_INVALPARAM as LRESULT;
                }
            }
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

unsafe extern "C" fn ADPCM_FormatSuggest(mut adfs: PACMDRVFORMATSUGGEST) -> LRESULT {
    if ((*adfs).cbwfxSrc as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || ((*adfs).cbwfxDst as usize) < ::core::mem::size_of::<PCMWAVEFORMAT>() as usize
        || (*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int
            == (*(*adfs).pwfxDst).wFormatTag as ::core::ffi::c_int
        || ADPCM_GetFormatIndex((*adfs).pwfxSrc as *const WAVEFORMATEX) == (0xFFFFFFFF as DWORD)
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }
    /* FIXME: should do those tests against the real size (according to format tag */

    /* If no suggestion for destination, then copy source value */
    if (*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_NCHANNELS as DWORD) == 0 {
        (*(*adfs).pwfxDst).nChannels = (*(*adfs).pwfxSrc).nChannels;
    }
    if (*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_NSAMPLESPERSEC as DWORD) == 0 {
        (*(*adfs).pwfxDst).nSamplesPerSec = (*(*adfs).pwfxSrc).nSamplesPerSec;
    }

    if (*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_WBITSPERSAMPLE as DWORD) == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int == WAVE_FORMAT_PCM as ::core::ffi::c_int {
            (*(*adfs).pwfxDst).wBitsPerSample = 4 as WORD;
        } else {
            (*(*adfs).pwfxDst).wBitsPerSample = 16 as WORD;
        }
    }
    if (*adfs).fdwSuggest & (ACM_FORMATSUGGESTF_WFORMATTAG as DWORD) == 0 {
        if (*(*adfs).pwfxSrc).wFormatTag as ::core::ffi::c_int == WAVE_FORMAT_PCM as ::core::ffi::c_int {
            (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_ADPCM as WORD;
        } else {
            (*(*adfs).pwfxDst).wFormatTag = WAVE_FORMAT_PCM as WORD;
        }
    }

    /* recompute other values */
    match ((*(*adfs).pwfxDst).wFormatTag as ::core::ffi::c_int) as u32 {
        WAVE_FORMAT_PCM => {
            (*(*adfs).pwfxDst).nBlockAlign = ((*(*adfs).pwfxDst).nChannels as ::core::ffi::c_int
                * (*(*adfs).pwfxDst).wBitsPerSample as ::core::ffi::c_int
                / (8 as ::core::ffi::c_int)) as WORD;
            (*(*adfs).pwfxDst).nAvgBytesPerSec = (*(*adfs).pwfxDst)
                .nSamplesPerSec
                .wrapping_mul((*(*adfs).pwfxDst).nBlockAlign as DWORD);
            /* check if result is ok */
            if ADPCM_GetFormatIndex((*adfs).pwfxDst as *const WAVEFORMATEX) == (0xFFFFFFFF as DWORD) {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        WAVE_FORMAT_ADPCM => {
            if ((*adfs).cbwfxDst as usize)
                < (::core::mem::size_of::<ADPCMWAVEFORMAT>() as usize).wrapping_add(
                    ((7 as usize).wrapping_sub(1 as usize))
                        .wrapping_mul(::core::mem::size_of::<ADPCMCOEFSET>() as usize),
                )
            {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
            init_wfx_adpcm((*adfs).pwfxDst as *mut ADPCMWAVEFORMAT);
            /* check if result is ok */
            if ADPCM_GetFormatIndex((*adfs).pwfxDst as *const WAVEFORMATEX) == (0xFFFFFFFF as DWORD) {
                return ACMERR_NOTPOSSIBLE as LRESULT;
            }
        }
        _ => {
            return ACMERR_NOTPOSSIBLE as LRESULT;
        }
    }

    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_Reset(adsi: PACMDRVSTREAMINSTANCE, aad: *mut AcmAdpcmData) {}

unsafe extern "C" fn ADPCM_StreamOpen(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    let mut aad: *mut AcmAdpcmData;

    assert!(((*adsi).fdwOpen & ACM_STREAMOPENF_ASYNC as DWORD) == 0);

    if ADPCM_GetFormatIndex((*adsi).pwfxSrc as *const WAVEFORMATEX) == 0xFFFFFFFF as DWORD
        || ADPCM_GetFormatIndex((*adsi).pwfxDst as *const WAVEFORMATEX) == 0xFFFFFFFF as DWORD
    {
        return ACMERR_NOTPOSSIBLE as LRESULT;
    }

    aad = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        core::mem::size_of::<AcmAdpcmData>() as SIZE_T,
    ) as *mut AcmAdpcmData;
    if aad == 0 as *mut AcmAdpcmData {
        return MMSYSERR_NOMEM as LRESULT;
    }

    (*adsi).dwDriver = aad as DWORD_PTR;

    'theEnd: {
        if (*(*adsi).pwfxSrc).wFormatTag == WAVE_FORMAT_PCM as WORD
            && (*(*adsi).pwfxDst).wFormatTag == WAVE_FORMAT_PCM as WORD
        {
            break 'theEnd;
        } else if (*(*adsi).pwfxSrc).wFormatTag == WAVE_FORMAT_ADPCM as WORD
            && (*(*adsi).pwfxDst).wFormatTag == WAVE_FORMAT_PCM as WORD
        {
            /* resampling or mono <=> stereo not available */
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
            {
                break 'theEnd;
            }

            /* adpcm decoding... */
            if (*(*adsi).pwfxDst).nChannels == 2 as WORD {
                (*aad).convert = Some(cvtSSms16K);
            } else if (*(*adsi).pwfxDst).nChannels == 1 as WORD {
                (*aad).convert = Some(cvtMMms16K);
            }
        } else if (*(*adsi).pwfxSrc).wFormatTag == WAVE_FORMAT_PCM as WORD
            && (*(*adsi).pwfxDst).wFormatTag == WAVE_FORMAT_ADPCM as WORD
        {
            if (*(*adsi).pwfxSrc).nSamplesPerSec != (*(*adsi).pwfxDst).nSamplesPerSec
                || (*(*adsi).pwfxSrc).nChannels != (*(*adsi).pwfxDst).nChannels
                || (*(*adsi).pwfxSrc).wBitsPerSample != 16 as WORD
            {
                break 'theEnd;
            }

            break 'theEnd;
        } else {
            break 'theEnd;
        }

        ADPCM_Reset(adsi, aad);

        return MMSYSERR_NOERROR as LRESULT;
    }

    HeapFree(GetProcessHeap(), 0 as DWORD, aad as PVOID);
    (*adsi).dwDriver = 0 as DWORD_PTR;
    return MMSYSERR_NOTSUPPORTED as LRESULT;
}

unsafe extern "C" fn ADPCM_StreamClose(adsi: PACMDRVSTREAMINSTANCE) -> LRESULT {
    HeapFree(GetProcessHeap(), 0 as DWORD, (*adsi).dwDriver as *mut core::ffi::c_void);
    return MMSYSERR_NOERROR as LRESULT;
}

unsafe extern "C" fn ADPCM_StreamSize(adsi: *const ACMDRVSTREAMINSTANCE, adss: PACMDRVSTREAMSIZE) -> LRESULT {
    let mut nblocks: DWORD = 0;
    let mut wSamplesPerBlock: WORD = 0;
    /* wSamplesPerBlock formula comes from MSDN ADPCMWAVEFORMAT page.*/
    match (*adss).fdwSize {
        ACM_STREAMSIZEF_DESTINATION => {
            /* cbDstLength => cbSrcLength */
            if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
                && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_ADPCM as i32)
            {
                wSamplesPerBlock = ((*(*adsi).pwfxDst).nBlockAlign as i32
                    * 2
                    / (*(*adsi).pwfxDst).nChannels as i32
                    - 12) as WORD;
                nblocks = (*adss).cbDstLength.wrapping_div((*(*adsi).pwfxDst).nBlockAlign as DWORD);
                if nblocks == 0 {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                (*adss).cbSrcLength = nblocks
                    .wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD)
                    .wrapping_mul(wSamplesPerBlock as DWORD);
            } else if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_ADPCM as i32)
                && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
            {
                wSamplesPerBlock = ((*(*adsi).pwfxSrc).nBlockAlign as i32
                    * 2
                    / (*(*adsi).pwfxSrc).nChannels as i32
                    - 12) as WORD;
                nblocks = (*adss).cbDstLength.wrapping_div(
                    ((*(*adsi).pwfxDst).nBlockAlign as i32 * wSamplesPerBlock as i32) as DWORD,
                );
                if nblocks == 0 {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                (*adss).cbSrcLength = nblocks.wrapping_mul((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
            } else {
                return MMSYSERR_NOTSUPPORTED as LRESULT;
            }
        }
        ACM_STREAMSIZEF_SOURCE => {
            /* cbSrcLength => cbDstLength */
            if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
                && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_ADPCM as i32)
            {
                wSamplesPerBlock = ((*(*adsi).pwfxDst).nBlockAlign as i32
                    * 2
                    / (*(*adsi).pwfxDst).nChannels as i32
                    - 12) as WORD;
                nblocks = (*adss).cbSrcLength.wrapping_div(
                    ((*(*adsi).pwfxSrc).nBlockAlign as i32 * wSamplesPerBlock as i32) as DWORD,
                );
                if nblocks == 0 {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                if (*adss).cbSrcLength.wrapping_rem(
                    ((*(*adsi).pwfxSrc).nBlockAlign as i32 * wSamplesPerBlock as i32) as DWORD,
                ) != 0
                {
                    /* Round block count up. */
                    nblocks = nblocks.wrapping_add(1);
                }
                (*adss).cbDstLength = nblocks.wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD);
            } else if (*(*adsi).pwfxSrc).wFormatTag as i32 == (WAVE_FORMAT_ADPCM as i32)
                && (*(*adsi).pwfxDst).wFormatTag as i32 == (WAVE_FORMAT_PCM as i32)
            {
                wSamplesPerBlock = ((*(*adsi).pwfxSrc).nBlockAlign as i32
                    * 2
                    / (*(*adsi).pwfxSrc).nChannels as i32
                    - 12) as WORD;
                nblocks = (*adss).cbSrcLength.wrapping_div((*(*adsi).pwfxSrc).nBlockAlign as DWORD);
                if nblocks == 0 {
                    return ACMERR_NOTPOSSIBLE as LRESULT;
                }
                if (*adss).cbSrcLength.wrapping_rem((*(*adsi).pwfxSrc).nBlockAlign as DWORD) != 0 {
                    /* Round block count up. */
                    nblocks = nblocks.wrapping_add(1);
                }
                (*adss).cbDstLength = nblocks
                    .wrapping_mul((*(*adsi).pwfxDst).nBlockAlign as DWORD)
                    .wrapping_mul(wSamplesPerBlock as DWORD);
            } else {
                return MMSYSERR_NOTSUPPORTED as LRESULT;
            }
        }
        _ => {
            WARN!("Unsupported query %08lx\n", (*adss).fdwSize);
            return MMSYSERR_NOTSUPPORTED as LRESULT;
        }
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
        adsi as *const ACMDRVSTREAMINSTANCE,
        (*adsh).pbSrc as *const core::ffi::c_uchar,
        core::ptr::addr_of_mut!(nsrc),
        (*adsh).pbDst as *mut core::ffi::c_uchar,
        core::ptr::addr_of_mut!(ndst),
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
    TRACE!(
        "(%08Ix %p %04x %08Ix %08Ix);\n",
        dwDevID,
        hDriv,
        wMsg,
        dwParam1,
        dwParam2
    );

    match wMsg {
        DRV_LOAD => return 1 as LRESULT,
        DRV_FREE => return 1 as LRESULT,
        DRV_OPEN => return ADPCM_drvOpen(dwParam1 as LPSTR as LPCSTR),
        DRV_CLOSE => return ADPCM_drvClose(dwDevID),
        DRV_ENABLE => return 1 as LRESULT,
        DRV_DISABLE => return 1 as LRESULT,
        DRV_QUERYCONFIGURE => return 1 as LRESULT,
        DRV_CONFIGURE => {
            MessageBoxA(
                0 as HWND,
                b"MSACM MS ADPCM filter !\0" as *const u8 as LPCSTR,
                b"Wine Driver\0" as *const u8 as LPCSTR,
                MB_OK as UINT,
            );
            return 1 as LRESULT;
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
