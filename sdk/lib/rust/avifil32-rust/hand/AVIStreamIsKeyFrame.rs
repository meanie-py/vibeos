#[inline]
unsafe fn AVIStreamIsKeyFrame(p: PAVISTREAM, pos: LONG) -> BOOL {
    (AVIStreamFindSample(p, pos, (FIND_PREV | FIND_KEY) as LONG) == pos) as BOOL
}
