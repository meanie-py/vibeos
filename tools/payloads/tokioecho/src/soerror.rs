//! getsockopt(SO_ERROR) after a non-blocking connect, which is how a program learns that it failed.
use super::{say, R};
use std::net::TcpListener;
use std::ptr::null_mut;
use std::time::Duration;

#[repr(C)]
struct FdSet { count: u32, sockets: [usize; 64] }
#[repr(C)]
struct Timeval { sec: i32, usec: i32 }
#[repr(C)]
struct Addr { family: u16, port: u16, ip: [u8; 4], zero: [u8; 8] }

#[link(name = "ws2_32")]
extern "system" {
    fn socket(af: i32, kind: i32, protocol: i32) -> usize;
    fn connect(s: usize, a: *const Addr, n: i32) -> i32;
    fn ioctlsocket(s: usize, cmd: u32, arg: *mut u32) -> i32;
    fn getsockopt(s: usize, level: i32, name: i32, value: *mut i32, n: *mut i32) -> i32;
    fn select(n: i32, r: *mut FdSet, w: *mut FdSet, e: *mut FdSet, t: *const Timeval) -> i32;
    fn closesocket(s: usize) -> i32;
    fn WSAGetLastError() -> i32;
}

fn error(s: usize) -> i32 {
    let (mut v, mut n) = (-1, 4);
    // SAFETY: both outlive the call.
    if unsafe { getsockopt(s, 0xffff, 0x1007, &mut v, &mut n) } == 0 { v } else { -2 }
}
fn start(s: usize, port: u16) -> i32 {
    let a = Addr { family: 2, port: port.to_be(), ip: [127, 0, 0, 1], zero: [0; 8] };
    // SAFETY: the address outlives the call.
    unsafe { if connect(s, &a, 16) == 0 { 0 } else { WSAGetLastError() } }
}
/// What select() says about the connection: (writable, failed).
fn wait(s: usize) -> (u32, u32) {
    let set = || FdSet { count: 1, sockets: [s; 64] };
    let (mut w, mut e, t) = (set(), set(), Timeval { sec: 10, usec: 0 });
    // SAFETY: the sets and the time outlive the call.
    unsafe { select(0, null_mut(), &mut w, &mut e, &t) };
    (w.count, e.count)
}

pub fn soerror() -> R {
    let live = TcpListener::bind("127.0.0.1:0")?;
    let dead = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let mut got = Vec::new();
    for selects in [true, false] {
        // SAFETY: plain calls on a socket of our own.
        let s = unsafe { socket(2, 1, 6) };
        need!(unsafe { ioctlsocket(s, 0x8004_667E, &mut 1) } == 0);
        got.push(error(s));
        got.push(start(s, dead));
        if selects { let (w, e) = wait(s); got.extend([w as i32, e as i32]) } else { std::thread::sleep(Duration::from_secs(4)) }
        got.extend([error(s), error(s)]);
        got.push(start(s, live.local_addr()?.port()));
        got.push(error(s));
        let (w, e) = wait(s);
        got.extend([w as i32, e as i32, error(s)]);
        // SAFETY: closed once.
        need!(unsafe { closesocket(s) } == 0);
    }
    say(&format!("[TOKIOECHO] soerror {got:?}"));
    // Windows 11's: the error stays until the next connect starts, whether or not select() was asked.
    const PENDING: i32 = 10035;
    const REFUSED: i32 = 10061;
    need!(got == [0, PENDING, 0, 1, REFUSED, REFUSED, PENDING, 0, 1, 0, 0, 0, PENDING, REFUSED, REFUSED, PENDING, 0, 1, 0, 0]);
    Ok(())
}
