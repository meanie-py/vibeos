// HAND-PORTED (api.cpp). The banked body expanded amd64's KeQuerySystemTime MACRO inline: a
// single 64-bit load of KUSER_SHARED_DATA.SystemTime -- torn against the clock tick (the
// header's macro retries until High1Time == High2Time), and a 64-bit address literal that
// does not fit i386's usize, where KeQuerySystemTime is an export. The prelude's
// KeQuerySystemTime is right on every arch; this is the C, call for call.
#[no_mangle]
pub unsafe extern "system" fn PcGetTimeInterval(Since: ULONGLONG) -> ULONGLONG {
    let mut CurrentTime: LARGE_INTEGER = core::mem::zeroed();

    KeQuerySystemTime(&mut CurrentTime);

    return (CurrentTime.QuadPart as ULONGLONG).wrapping_sub(Since);
}
