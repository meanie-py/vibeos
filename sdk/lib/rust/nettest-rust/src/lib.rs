//! nettest.exe — usermode winsock proof for the smoltcp netstack (netstack.sys).
//! Hand port of base/applications/network/nettest/nettest.c.
//!
//! The kernel TDI self-tests (netstack-rust) drive the AFD-facing TDI surface directly via
//! IRPs. This program closes the loop from the OTHER end: a REAL usermode winsock
//! (ws2_32 -> msafd -> AFD -> \Device\Tcp|Udp -> netstack) round-trip. It is autostarted
//! from the HKCU..\Run key on the LiveCD and emits its results to the kernel debug serial
//! port via OutputDebugStringA (which, with no usermode debugger attached, calls
//! ntdll!DbgPrint -> COM1), so the markers land in the serial stream tests/qemu/test_net.py
//! reads. Every marker string is byte-identical to the C's: the tests match on them.
//!
//! Targets the test harness's slirp services (tests/qemu/vm.py):
//!   TCP: 10.0.2.100:9997  (guestfwd cmd:cat line echo — OUR port, see TCP_ECHO_PORT)
//!   UDP: 10.0.2.3:53      (slirp's DNS forwarder)
#![cfg_attr(not(test), no_std)]

use core::ffi::{c_char, c_int};
use core::fmt::Write;

type SOCKET = usize;
const INVALID_SOCKET: SOCKET = !0;
const AF_INET: u16 = 2;
const SOCK_STREAM: c_int = 1;
const SOCK_DGRAM: c_int = 2;
const IPPROTO_TCP: c_int = 6;
const IPPROTO_UDP: c_int = 17;
const SOL_SOCKET: c_int = 0xffff;
const SO_RCVTIMEO: c_int = 0x1006;
const WSAETIMEDOUT: c_int = 10060;

/// winsock2.h `struct sockaddr_in` (16 bytes on every arch).
#[repr(C)]
#[derive(Clone, Copy)]
struct SockaddrIn {
    sin_family: u16,
    sin_port: u16,
    sin_addr: [u8; 4],
    sin_zero: [u8; 8],
}
const _: () = assert!(core::mem::size_of::<SockaddrIn>() == 16);

impl SockaddrIn {
    fn new(port: u16, addr: [u8; 4]) -> Self {
        SockaddrIn { sin_family: AF_INET, sin_port: port.to_be(), sin_addr: addr, sin_zero: [0; 8] }
    }
}

/// `WSADATA` is 400 bytes on i386 and 408 on 64-bit; only WSAStartup writes it.
#[repr(C, align(8))]
struct WsaData([u8; 512]);

extern "system" {
    fn WSAStartup(version: u16, data: *mut WsaData) -> c_int;
    fn WSACleanup() -> c_int;
    fn WSAGetLastError() -> c_int;
    fn socket(af: c_int, ty: c_int, protocol: c_int) -> SOCKET;
    fn connect(s: SOCKET, name: *const SockaddrIn, namelen: c_int) -> c_int;
    fn send(s: SOCKET, buf: *const c_char, len: c_int, flags: c_int) -> c_int;
    fn recv(s: SOCKET, buf: *mut c_char, len: c_int, flags: c_int) -> c_int;
    fn sendto(s: SOCKET, buf: *const c_char, len: c_int, flags: c_int, to: *const SockaddrIn, tolen: c_int) -> c_int;
    fn recvfrom(s: SOCKET, buf: *mut c_char, len: c_int, flags: c_int, from: *mut SockaddrIn, fromlen: *mut c_int) -> c_int;
    fn setsockopt(s: SOCKET, level: c_int, optname: c_int, optval: *const c_char, optlen: c_int) -> c_int;
    fn closesocket(s: SOCKET) -> c_int;
    fn OutputDebugStringA(s: *const c_char);
    fn Sleep(ms: u32);
    fn QueryPerformanceCounter(count: *mut i64) -> c_int;
}

/// This test owns guestfwd port 9997 exclusively — see tests/qemu/vm.py GUESTFWD_ECHO_PORTS.
/// Two consumers on one guestfwd is not a sharing win: slirp delivers the echo to the FIRST
/// socket matching (addr, port), so the other one waits forever on a reply that was handed
/// to somebody else.
const TCP_ECHO_IP: [u8; 4] = [10, 0, 2, 100];
const TCP_ECHO_PORT: u16 = 9997;
const DNS_IP: [u8; 4] = [10, 0, 2, 3];
const DNS_PORT: u16 = 53;

/// A NUL-terminated line built with `core::fmt`, in place of the C's `sprintf` into a stack
/// buffer. It truncates where the C's `sprintf` would have overrun.
struct Line<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> Line<N> {
    fn new() -> Self {
        Line { buf: [0; N], len: 0 }
    }
    fn emit(&mut self) {
        let end = self.len.min(N - 1);
        self.buf[end] = 0;
        mark(&self.buf);
    }
}

impl<const N: usize> Write for Line<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let room = (N - 1).saturating_sub(self.len);
        let n = s.len().min(room);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

fn mark(msg: &[u8]) {
    // Callers pass literals with a trailing NUL.
    debug_assert!(msg.last() == Some(&0));
    unsafe { OutputDebugStringA(msg.as_ptr() as *const c_char) };
}

macro_rules! markf {
    ($($arg:tt)*) => {{
        let mut line = Line::<160>::new();
        let _ = write!(line, $($arg)*);
        line.emit();
    }};
}

/// A DNS query for "example.com" A. `send_dns_query` fills in the first two bytes, its ID.
static DNS_QUERY: [u8; 29] = [
    0x00, 0x00, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 7, b'e', b'x', b'a',
    b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0, 0x00, 0x01, 0x00, 0x01,
];

const SOCKADDR_LEN: c_int = core::mem::size_of::<SockaddrIn>() as c_int;

/// Sends the query with a new ID and returns that; None if it can't be sent. With a fixed ID the packet is
/// the same in every boot, and a public resolver stopped answering exactly that packet for a while
/// (2027-01-01). The C has the fixed one.
unsafe fn send_dns_query(s: SOCKET) -> Option<[u8; 2]> {
    let mut count = 0i64;
    QueryPerformanceCounter(&mut count);
    let id = ((count ^ (count >> 16)) as u16).to_be_bytes();
    let mut query = DNS_QUERY;
    query[..2].copy_from_slice(&id);
    let to = SockaddrIn::new(DNS_PORT, DNS_IP);
    let sent = sendto(s, query.as_ptr() as *const c_char, query.len() as c_int, 0, &to, SOCKADDR_LEN);
    (sent > 0).then_some(id)
}

/// Whether these bytes are the reply to the query with this ID.
fn is_reply(reply: &[u8], id: [u8; 2]) -> bool {
    reply.len() >= 12 && reply[..2] == id
}

/// Real usermode TCP round-trip: connect to the slirp echo, send, recv.
unsafe fn test_tcp() -> bool {
    let probe = b"VIBEOS-USERMODE-WINSOCK\n";
    let mut rx = [0u8; 128];

    for attempt in 0..40 {
        let s = socket(AF_INET as c_int, SOCK_STREAM, IPPROTO_TCP);
        if s == INVALID_SOCKET {
            // A failed socket() (e.g. WSAEINVAL 10022 = no provider in the empty Winsock2
            // catalog) is permanent — don't retry, just report + exit.
            markf!("[NETTEST] TCP socket() failed, WSAGetLastError={}\n", WSAGetLastError());
            return false;
        }
        let sa = SockaddrIn::new(TCP_ECHO_PORT, TCP_ECHO_IP);

        if connect(s, &sa, SOCKADDR_LEN) != 0 {
            let err = WSAGetLastError();
            if attempt == 0 {
                markf!("[NETTEST] TCP connect() failed, WSAGetLastError={}\n", err);
            }
            // The retries are for a host listener that is not up YET, which answers with RST
            // at once. A timeout means nothing answers at all: there is no guestfwd on this
            // boot. Stop, because every attempt holds a SYN-SENT that re-ARPs an address
            // nobody answers, and smoltcp rate-limits ARP for the whole interface -- 40 of
            // them kept the DNS server from ever being resolved, for every program on the
            // system.
            if err == WSAETIMEDOUT {
                closesocket(s);
                mark(b"[NETTEST] usermode winsock TCP: no echo host (connect timed out)\n\0");
                return false;
            }
        } else if send(s, probe.as_ptr() as *const c_char, probe.len() as c_int, 0) > 0 {
            let n = recv(s, rx.as_mut_ptr() as *mut c_char, rx.len() as c_int, 0);
            if n > 0 {
                closesocket(s);
                markf!("[NETTEST] usermode winsock TCP echo OK ({} bytes via ws2_32->AFD->netstack)\n", n);
                return true;
            }
        }
        closesocket(s);
        Sleep(1000);
    }
    mark(b"[NETTEST] usermode winsock TCP FAILED\n\0");
    false
}

/// Real usermode UDP round-trip: a DNS query to slirp's forwarder, recvfrom.
unsafe fn test_udp() -> bool {
    let mut rx = [0u8; 512];

    for _ in 0..30 {
        let s = socket(AF_INET as c_int, SOCK_DGRAM, IPPROTO_UDP);
        if s == INVALID_SOCKET {
            // Permanent failure (no provider) — report + exit, don't spin.
            markf!("[NETTEST] UDP socket() failed, WSAGetLastError={}\n", WSAGetLastError());
            return false;
        }

        if let Some(id) = send_dns_query(s) {
            // Bounded receive wait so we don't block forever on a drop.
            let tmo: u32 = 3000;
            setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, &tmo as *const u32 as *const c_char, 4);
            let mut from = SockaddrIn::new(0, [0; 4]);
            let mut fromlen = SOCKADDR_LEN;
            let n = recvfrom(s, rx.as_mut_ptr() as *mut c_char, rx.len() as c_int, 0, &mut from, &mut fromlen);
            if n > 0 && is_reply(&rx[..n as usize], id) {
                closesocket(s);
                markf!("[NETTEST] usermode winsock UDP DNS OK ({} bytes via ws2_32->AFD->netstack)\n", n);
                return true;
            }
        }
        closesocket(s);
        Sleep(1000);
    }
    mark(b"[NETTEST] usermode winsock UDP FAILED\n\0");
    false
}

/// Skip one DNS name (label sequence or compression pointer); the next offset, or None.
fn dns_skip_name(buf: &[u8], mut off: usize) -> Option<usize> {
    while off < buf.len() {
        let b = buf[off];
        if b & 0xC0 == 0xC0 {
            return Some(off + 2); // compression pointer
        }
        if b == 0 {
            return Some(off + 1); // root label
        }
        off += 1 + b as usize; // normal label
    }
    None
}

/// The first A record of a DNS response.
fn dns_get_a(buf: &[u8]) -> Option<[u8; 4]> {
    if buf.len() < 12 {
        return None;
    }
    let ancount = u16::from_be_bytes([buf[6], buf[7]]);
    let mut off = dns_skip_name(buf, 12)?; // question name
    if off + 4 > buf.len() {
        return None;
    }
    off += 4; // QTYPE + QCLASS
    for _ in 0..ancount {
        off = dns_skip_name(buf, off)?;
        if off + 10 > buf.len() {
            return None;
        }
        let ty = u16::from_be_bytes([buf[off], buf[off + 1]]);
        let rdlen = u16::from_be_bytes([buf[off + 8], buf[off + 9]]) as usize;
        off += 10;
        if off + rdlen > buf.len() {
            return None;
        }
        if ty == 1 && rdlen == 4 {
            return Some([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        }
        off += rdlen;
    }
    None
}

/// The real deal: resolve example.com through slirp's DNS forwarder (real recursive DNS),
/// then open a real TCP connection to it on port 80 and pull an actual HTTP response back
/// from the public internet — every byte travelling ws2_32 -> msafd -> AFD -> netstack ->
/// smoltcp -> slirp NAT -> the internet.
unsafe fn test_internet() -> bool {
    let mut rx = [0u8; 1500];
    let mut buf = [0u8; 256];
    let req = b"GET / HTTP/1.0\r\nHost: example.com\r\nConnection: close\r\n\r\n";
    let tmo: u32 = 5000;

    // 1. Resolve example.com (UDP DNS to the slirp forwarder at 10.0.2.3).
    let s = socket(AF_INET as c_int, SOCK_DGRAM, IPPROTO_UDP);
    if s == INVALID_SOCKET {
        markf!("[NETTEST] INET dns socket() failed {}\n", WSAGetLastError());
        return false;
    }
    let Some(id) = send_dns_query(s) else {
        markf!("[NETTEST] INET dns sendto failed {}\n", WSAGetLastError());
        closesocket(s);
        return false;
    };
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, &tmo as *const u32 as *const c_char, 4);
    let mut from = SockaddrIn::new(0, [0; 4]);
    let mut fromlen = SOCKADDR_LEN;
    let n = recvfrom(s, rx.as_mut_ptr() as *mut c_char, rx.len() as c_int, 0, &mut from, &mut fromlen);
    closesocket(s);
    let reply = &rx[..n.max(0) as usize];
    let ip = match if is_reply(reply, id) { dns_get_a(reply) } else { None } {
        Some(ip) => ip,
        None => {
            mark(b"[NETTEST] INET could not resolve example.com\n\0");
            return false;
        }
    };
    markf!("[NETTEST] INET resolved example.com -> {}.{}.{}.{}\n", ip[0], ip[1], ip[2], ip[3]);

    // 2. Real TCP connect to the resolved public host + HTTP GET.
    let s = socket(AF_INET as c_int, SOCK_STREAM, IPPROTO_TCP);
    if s == INVALID_SOCKET {
        markf!("[NETTEST] INET tcp socket() failed {}\n", WSAGetLastError());
        return false;
    }
    let sa = SockaddrIn::new(80, ip);
    if connect(s, &sa, SOCKADDR_LEN) != 0 {
        markf!("[NETTEST] INET connect to internet failed {}\n", WSAGetLastError());
        closesocket(s);
        return false;
    }
    mark(b"[NETTEST] INET TCP connected to the public internet :80\n\0");
    if send(s, req.as_ptr() as *const c_char, req.len() as c_int, 0) <= 0 {
        markf!("[NETTEST] INET send failed {}\n", WSAGetLastError());
        closesocket(s);
        return false;
    }
    let n = recv(s, buf.as_mut_ptr() as *mut c_char, buf.len() as c_int - 1, 0);
    closesocket(s);
    if n <= 0 {
        mark(b"[NETTEST] INET no HTTP response\n\0");
        return false;
    }
    let got = &buf[..n as usize];
    if got.starts_with(b"HTTP") {
        // The status line: up to the first CR/LF, at most 95 bytes.
        let end = got.iter().take(95).position(|&c| c == b'\r' || c == b'\n').unwrap_or(got.len().min(95));
        let mut line = [0u8; 96];
        line[..end].copy_from_slice(&got[..end]);
        markf!("[NETTEST] REAL INTERNET HTTP OK ({} bytes), status: ", n);
        OutputDebugStringA(line.as_ptr() as *const c_char);
        mark(b"\n\0");
        return true;
    }
    mark(b"[NETTEST] INET got bytes but not an HTTP response\n\0");
    false
}

/// The CRT's `main` (msvcrtex ExeAnsi startup calls it). Unexported under the host tests,
/// where it would collide with the test harness's own `main`.
#[cfg_attr(not(test), no_mangle)]
pub unsafe extern "C" fn main(_argc: c_int, _argv: *mut *mut c_char) -> c_int {
    let mut wsd = WsaData([0; 512]);

    mark(b"[NETTEST] usermode winsock proof starting\n\0");
    if WSAStartup(0x0202, &mut wsd) != 0 {
        markf!("[NETTEST] WSAStartup FAILED, error={}\n", WSAGetLastError());
        return 1;
    }
    mark(b"[NETTEST] WSAStartup OK\n\0");

    test_tcp();
    test_udp();
    test_internet();

    mark(b"[NETTEST] usermode winsock proof done\n\0");
    WSACleanup();
    0
}

// staticlib needs a panic handler + eh personality (no_std cohab); std supplies them under test.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    panic_common::panic_common(env!("CARGO_PKG_NAME"), info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_a_record_with_compression() {
        // Header (1 answer), question example.com A IN, answer: ptr name, A IN ttl rdlen 4.
        let mut r = std::vec::Vec::from(&DNS_QUERY[..]);
        r[6] = 0;
        r[7] = 1;
        r.extend_from_slice(&[0xC0, 0x0C, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 93, 184, 216, 34]);
        assert_eq!(dns_get_a(&r), Some([93, 184, 216, 34]));
        assert_eq!(dns_get_a(&r[..r.len() - 1]), None);
        assert_eq!(dns_get_a(&r[..11]), None);
        assert!(is_reply(&r, [0, 0]) && !is_reply(&r, [0, 1]) && !is_reply(&r[..11], [0, 0]));
    }

    #[test]
    fn line_truncates_instead_of_overrunning() {
        let mut l = Line::<8>::new();
        let _ = write!(l, "{}", "0123456789");
        assert_eq!(l.len, 7);
    }
}
