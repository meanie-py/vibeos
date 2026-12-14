#[inline]
pub unsafe fn EditStreamEnd(This: *mut IAVIEditStreamImpl, streamNr: DWORD) -> DWORD {
    (*(*This).pStreams.add(streamNr as usize)).dwStart.wrapping_add((*(*This).pStreams.add(streamNr as usize)).dwLength)
}
