//! The poll request below tokio, sent by hand: select(), and a request that ends in several ways
//! at the same moment.
use super::R;
use std::ffi::c_void;
use std::net::UdpSocket;
use std::os::windows::io::AsRawSocket;
use std::ptr::null_mut;
use std::sync::Barrier;
use std::time::{Duration, Instant};

type Handle = *mut c_void;
#[repr(C)]
struct Iosb { status: usize, information: usize }
#[repr(C)]
struct UnicodeString { length: u16, maximum: u16, buffer: *const u16 }
#[repr(C)]
struct ObjectAttributes { length: u32, root: Handle, name: *const UnicodeString, attributes: u32, sd: *const c_void, qos: *const c_void }
#[repr(C)]
#[derive(Clone, Copy)]
struct PollHandle { handle: usize, events: u32, status: i32 }
#[repr(C)]
struct PollInfo { timeout: i64, count: u32, exclusive: u32, handles: [PollHandle; 2] }
#[repr(C)]
struct FdSet { count: u32, sockets: [usize; 64] }
#[repr(C)]
struct Timeval { sec: i32, usec: i32 }

#[link(name = "ntdll")]
extern "system" {
    fn NtCreateFile(h: *mut Handle, access: u32, oa: *const ObjectAttributes, iosb: *mut Iosb, size: *const i64, attr: u32, share: u32, disposition: u32, options: u32, ea: *const c_void, ea_len: u32) -> i32;
    fn NtDeviceIoControlFile(h: Handle, event: Handle, apc: *const c_void, ctx: *const c_void, iosb: *mut Iosb, code: u32, i: *const c_void, i_len: u32, o: *mut c_void, o_len: u32) -> i32;
    fn NtCancelIoFileEx(h: Handle, iosb: *const Iosb, out: *mut Iosb) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(sa: *const c_void, manual: i32, set: i32, name: *const u16) -> Handle;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
    fn CloseHandle(h: Handle) -> i32;
}
#[link(name = "ws2_32")]
extern "system" { fn select(n: i32, r: *mut FdSet, w: *mut FdSet, e: *mut FdSet, t: *const Timeval) -> i32; }

const IOCTL_AFD_POLL: u32 = 0x12024;
const POLL_RECEIVE: u32 = 1;
const PENDING: i32 = 0x103;
const TIMEOUT: i32 = 0x102;
const CANCELLED: i32 = 0xC000_0120_u32 as i32;

pub fn selects() -> R {
    let (a, b, c) = (UdpSocket::bind("127.0.0.1:0")?, UdpSocket::bind("127.0.0.1:0")?, UdpSocket::bind("127.0.0.1:0")?);
    let set = |s: &[&UdpSocket]| { let mut f = FdSet { count: s.len() as u32, sockets: [0; 64] }; for (to, s) in f.sockets.iter_mut().zip(s) { *to = s.as_raw_socket() as usize } f };
    let t = Timeval { sec: 0, usec: 50_000 };
    let mut r = set(&[&b, &c]);
    // SAFETY: the sets and the time outlive each call.
    unsafe {
        need!(select(0, &mut r, null_mut(), null_mut(), &t) == 0 && r.count == 0);
        a.send_to(b"x", c.local_addr()?)?;
        let (mut r, t) = (set(&[&b, &c]), Timeval { sec: 5, usec: 0 });
        need!(select(0, &mut r, null_mut(), null_mut(), &t) == 1 && r.count == 1 && r.sockets[0] == c.as_raw_socket() as usize);
        let (mut r, mut w) = (set(&[&b, &c]), set(&[&a, &c]));
        need!(select(0, &mut r, &mut w, null_mut(), &t) == 3 && r.count == 1 && w.count == 2);
    }
    Ok(())
}

/// A request that names its socket twice and runs out after 0 to 2 ms, while another thread at
/// that moment sends a datagram, cancels the request or closes the socket. It ends exactly once.
pub fn races() -> R {
    let name: Vec<u16> = r"\Device\Afd\Races".encode_utf16().collect();
    let us = UnicodeString { length: name.len() as u16 * 2, maximum: name.len() as u16 * 2, buffer: name.as_ptr() };
    let oa = ObjectAttributes { length: size_of::<ObjectAttributes>() as u32, root: null_mut(), name: &us, attributes: 0, sd: null_mut(), qos: null_mut() };
    let mut afd = null_mut();
    let mut io = Iosb { status: 0, information: 0 };
    let sender = UdpSocket::bind("127.0.0.1:0")?;
    let mut ends = [0u32; 3];
    // SAFETY: the request, its status block and its event live until the event is set; a request
    // that never ends leaks them.
    unsafe {
        let st = NtCreateFile(&mut afd, 0x0010_0000, &oa, &mut io, null_mut(), 0, 3, 1, 0, null_mut(), 0);
        need!(st == 0);
        let event = CreateEventW(null_mut(), 1, 0, null_mut());
        for round in 0..1500u32 {
            let socket = UdpSocket::bind("127.0.0.1:0")?;
            let to = socket.local_addr()?;
            let h = PollHandle { handle: socket.as_raw_socket() as usize, events: POLL_RECEIVE, status: 0 };
            let us = round * 7 % 2000;
            let info = Box::into_raw(Box::new(PollInfo { timeout: -(us as i64 * 10), count: 2, exclusive: 0, handles: [h, h] }));
            let iosb = Box::into_raw(Box::new(Iosb { status: PENDING as usize, information: 0 }));
            let len = size_of::<PollInfo>() as u32;
            let mut socket = Some(socket); // the other thread takes it only to close it
            let start = Barrier::new(2);
            let (afd_, iosb_) = (afd as usize, iosb as usize);
            std::thread::scope(|s| -> R {
                s.spawn(|| {
                    start.wait();
                    let from = Instant::now();
                    while from.elapsed() < Duration::from_micros(us as u64) { std::hint::spin_loop() }
                    match round % 3 {
                        0 => { let _ = sender.send_to(b"x", to); }
                        1 => { let mut out = Iosb { status: 0, information: 0 }; NtCancelIoFileEx(afd_ as Handle, iosb_ as *const Iosb, &mut out); }
                        _ => drop(socket.take()),
                    }
                });
                start.wait();
                let st = NtDeviceIoControlFile(afd, event, null_mut(), null_mut(), iosb, IOCTL_AFD_POLL, info.cast(), len, info.cast(), len);
                // The socket can be closed before the request gets there. The status stays as it was.
                if st < 0 && round % 3 == 2 { return Ok(()) }
                if ![PENDING, 0, TIMEOUT].contains(&st) { return Err(format!("round {round}: the call gave {st:#x}").into()) }
                if WaitForSingleObject(event, 20_000) != 0 { return Err(format!("round {round}: no end").into()) }
                Ok(())
            })?;
            let (status, info) = ((*Box::from_raw(iosb)).status as i32, Box::from_raw(info));
            match status {
                0 => { need!(info.count <= 2); ends[0] += 1 }
                TIMEOUT => ends[1] += 1,
                // Closed: Windows reports it as an event, we cancel the request.
                CANCELLED | PENDING => ends[2] += 1,
                other => return Err(format!("round {round}: status {other:#x}").into()),
            }
        }
        CloseHandle(event);
        CloseHandle(afd);
    }
    super::say(&format!("[TOKIOECHO] races: {} ready, {} ran out, {} ended otherwise", ends[0], ends[1], ends[2]));
    Ok(())
}
