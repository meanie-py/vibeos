//! `entropy_hardware_poll.c` (LGPL-2.1+, Copyright 2026 The vibeos contributors).
//!
//! mbedTLS 3.x's built-in Windows entropy source calls BCryptGenRandom, and here that is a
//! dependency cycle: bcrypt.dll imports mbedtls.dll for its hashing. So
//! MBEDTLS_NO_PLATFORM_ENTROPY turns it off and MBEDTLS_ENTROPY_HARDWARE_ALT hands the job to
//! this function, over RtlGenRandom: advapi32's SystemFunction036, the generator Windows' own
//! CryptGenRandom is built on.

use core::ffi::{c_int, c_uchar, c_void};

extern "system" {
    // advapi32's RtlGenRandom, under its ordinal-era export name.
    fn SystemFunction036(RandomBuffer: *mut c_void, RandomBufferLength: u32) -> u8;
}

/// `int mbedtls_hardware_poll(void *data, unsigned char *output, size_t len, size_t *olen)`.
/// RtlGenRandom takes a ULONG length, so the buffer is filled in chunks rather than truncated.
#[no_mangle]
pub unsafe extern "C" fn mbedtls_hardware_poll(
    _data: *mut c_void,
    mut output: *mut c_uchar,
    mut len: usize,
    olen: *mut usize,
) -> c_int {
    *olen = 0;
    while len > 0 {
        let chunk: u32 = if len > 0x1000_0000 { 0x1000_0000 } else { len as u32 };
        if SystemFunction036(output.cast(), chunk) == 0 {
            return -1; // MBEDTLS_ERR_ENTROPY_SOURCE_FAILED, without the header
        }
        output = output.add(chunk as usize);
        *olen += chunk as usize;
        len -= chunk as usize;
    }
    0
}
