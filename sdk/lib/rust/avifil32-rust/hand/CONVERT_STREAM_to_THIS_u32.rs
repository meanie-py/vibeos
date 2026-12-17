#[inline]
pub unsafe fn CONVERT_STREAM_to_THIS_u32(This: *mut IAVIStreamImpl, a: *mut DWORD) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpInFormat).nBlockAlign as DWORD), &raw mut bytes, ACM_STREAMSIZEF_SOURCE);
    *a = bytes / (*(*This).lpOutFormat).nBlockAlign as DWORD;
}
