#[inline]
pub unsafe fn CONVERT_STREAM_to_THIS_i32(This: *mut IAVIStreamImpl, a: *mut LONG) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpInFormat).nBlockAlign as LONG) as DWORD, &raw mut bytes, ACM_STREAMSIZEF_SOURCE);
    *a = (bytes / (*(*This).lpOutFormat).nBlockAlign as DWORD) as LONG;
}
