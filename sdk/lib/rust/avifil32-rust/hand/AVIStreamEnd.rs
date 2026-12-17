#[inline]
unsafe fn AVIStreamEnd(p: PAVISTREAM) -> LONG {
    AVIStreamStart(p) + AVIStreamLength(p)
}
