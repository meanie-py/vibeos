#[inline]
pub unsafe fn AVIStreamSampleToSample(p1: PAVISTREAM, p2: PAVISTREAM, samp2: LONG) -> LONG {
    AVIStreamTimeToSample(p1, AVIStreamSampleToTime(p2, samp2))
}
