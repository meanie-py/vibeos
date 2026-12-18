#[inline]
pub unsafe fn CONVERT_THIS_to_STREAM_i32(This: *mut IAVIStreamImpl, a: *mut LONG) {
    let mut bytes: DWORD = 0;
    acmStreamSize((*This).has, (*a).wrapping_mul((*(*This).lpOutFormat).nBlockAlign as LONG) as DWORD, &raw mut bytes, ACM_STREAMSIZEF_DESTINATION);
    *a = (bytes / (*(*This).lpInFormat).nBlockAlign as DWORD) as LONG;
}
