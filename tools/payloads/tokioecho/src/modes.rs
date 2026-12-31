//! SetFileCompletionNotificationModes, which mio calls for its \Device\Afd handle: what a handle
//! does when a read ends at once. The numbers are Windows 11's.
use super::R;
use std::ffi::c_void;
use std::ptr::null_mut;

type Handle = *mut c_void;
#[repr(C)]
struct Overlapped { internal: usize, high: usize, offset: u64, event: Handle }

#[link(name = "kernel32")]
extern "system" {
    fn CreateNamedPipeW(name: *const u16, open: u32, mode: u32, n: u32, out: u32, i: u32, t: u32, sa: *const c_void) -> Handle;
    fn CreateFileW(name: *const u16, access: u32, share: u32, sa: *const c_void, disposition: u32, flags: u32, template: Handle) -> Handle;
    fn CreateEventW(sa: *const c_void, manual: i32, set: i32, name: *const u16) -> Handle;
    fn CreateIoCompletionPort(f: Handle, port: Handle, key: usize, n: u32) -> Handle;
    fn SetFileCompletionNotificationModes(f: Handle, flags: u8) -> i32;
    fn GetQueuedCompletionStatus(port: Handle, n: *mut u32, key: *mut usize, o: *mut *mut Overlapped, ms: u32) -> i32;
    fn ReadFile(f: Handle, b: *mut u8, n: u32, got: *mut u32, o: *mut Overlapped) -> i32;
    fn WriteFile(f: Handle, b: *const u8, n: u32, got: *mut u32, o: *mut Overlapped) -> i32;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
    fn CloseHandle(h: Handle) -> i32;
    fn GetLastError() -> u32;
}
#[link(name = "ntdll")]
extern "system" {
    fn NtSetInformationFile(f: Handle, iosb: *mut [usize; 2], info: *const c_void, n: u32, class: u32) -> i32;
    fn NtQueryInformationFile(f: Handle, iosb: *mut [usize; 2], info: *mut c_void, n: u32, class: u32) -> i32;
}
const NOTIFICATION: u32 = 41;

unsafe fn set(f: Handle, flags: u32) -> (i32, usize) {
    let mut io = [7, 7];
    let st = NtSetInformationFile(f, &mut io, (&raw const flags).cast(), 4, NOTIFICATION);
    (st, io[1])
}
unsafe fn query(f: Handle) -> (i32, u32, usize) {
    let (mut io, mut flags) = ([7, 7], 0xdead_beef_u32);
    let st = NtQueryInformationFile(f, &mut io, (&raw mut flags).cast(), 4, NOTIFICATION);
    (st, flags, io[1])
}

/// Reads an 8-byte message, which is there or, with `wait`, comes later.
/// Gives ReadFile's result and error, whether a packet came, the handle's and the event's state.
unsafe fn read(flags: u8, own_event: bool, wait: bool) -> (i32, u32, bool, bool, bool) {
    let name: Vec<u16> = format!(r"\\.\pipe\modes{}", std::process::id()).encode_utf16().chain([0]).collect();
    let server = CreateNamedPipeW(name.as_ptr(), 0x4000_0003, 6, 1, 4096, 4096, 0, null_mut());
    let client = CreateFileW(name.as_ptr(), 0xC000_0000, 0, null_mut(), 3, 0, null_mut());
    let port = CreateIoCompletionPort(server, null_mut(), 5, 0);
    assert!(!port.is_null());
    if flags != 0 { assert!(SetFileCompletionNotificationModes(server, flags) != 0) }
    let event = if own_event { CreateEventW(null_mut(), 1, 0, null_mut()) } else { null_mut() };
    let mut o = Overlapped { internal: 0, high: 0, offset: 0, event };
    let (mut b, mut n) = ([0u8; 16], 0);
    if !wait { WriteFile(client, b"12345678".as_ptr(), 8, &mut n, null_mut()); }
    let ok = ReadFile(server, b.as_mut_ptr(), 16, &mut n, &mut o);
    let error = if ok == 0 { GetLastError() } else { 0 };
    if wait { WriteFile(client, b"12345678".as_ptr(), 8, &mut n, null_mut()); }
    let (mut key, mut back) = (0, null_mut());
    let packet = GetQueuedCompletionStatus(port, &mut n, &mut key, &mut back, 200) != 0 || !back.is_null();
    let handle_set = WaitForSingleObject(server, 0) == 0;
    let event_set = own_event && WaitForSingleObject(event, 0) == 0;
    for h in [client, server, port, event] { if !h.is_null() { CloseHandle(h); } }
    (ok, error, packet, handle_set, event_set)
}

pub fn modes() -> R {
    // SAFETY: every buffer outlives its request: read() waits for the request's end.
    unsafe {
        for (flags, own, wait) in (0..12).map(|i| (i / 4, i & 1 != 0, i & 2 != 0)).chain([(3, false, false), (3, true, true)]) {
            let got = read(flags, own, wait);
            // The packet stays away only if the read ended at once.
            let packet = wait || flags & 1 == 0;
            let want = (!wait as i32, if wait { 997 } else { 0 }, packet, !own && flags & 2 == 0, own);
            if got != want { return Err(format!("flags {flags} event {own} wait {wait}: {got:?}, not {want:?}").into()) }
        }
        let exe: Vec<u16> = std::env::current_exe()?.to_str().unwrap().encode_utf16().chain([0]).collect();
        for sync in [true, false] {
            let f = CreateFileW(exe.as_ptr(), 0x8000_0000, 5, null_mut(), 3, if sync { 0 } else { 0x4000_0000 }, null_mut());
            need!(query(f) == (0, 0, 4));
            for (flags, all) in [(2, 2), (4, 6), (0, 6), (1, 7), (0xdead_beef, 7), (8, 7)] {
                need!(set(f, flags) == if sync { (0xC000_000D_u32 as i32, 7) } else { (0, 0) });
                need!(query(f) == (0, if sync { 0 } else { all }, 4));
            }
            need!(SetFileCompletionNotificationModes(f, 4) == 0 && GetLastError() == 87);
            CloseHandle(f);
        }
    }
    Ok(())
}
