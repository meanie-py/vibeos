use crate::prelude::*;
use core::ffi::c_void;

/// RtlGenRandom's size has 32 bits, and it holds a lock while it works.
const PIECE: usize = 1 << 20;

/// Always returns TRUE, as Windows documents. Without random bytes the process ends.
#[no_mangle]
pub unsafe extern "system" fn ProcessPrng(data: *mut BYTE, size: SIZE_T) -> BOOL {
    let fill = |piece: &mut [u8]| RtlGenRandom(piece.as_mut_ptr().cast(), piece.len() as ULONG) != 0;
    if size != 0 && !core::slice::from_raw_parts_mut(data, size as usize).chunks_mut(PIECE).all(fill) {
        DPRINT1!(c"ProcessPrng: no random numbers, ending the process\n".as_ptr());
        NtTerminateProcess(NtCurrentProcess(), STATUS_UNSUCCESSFUL);
    }
    1
}
