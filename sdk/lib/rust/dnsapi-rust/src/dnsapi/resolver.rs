//! The Winsock side of dnsapi's stub resolver: the `dns_wire::resolve::Transport` that
//! `Query_Main` drives. The policy (search order, failover, TCP on truncation, aliases) and
//! every byte of parsing are in dns-wire, where they are host-tested and graded against the
//! adns 1.0 this replaced (dns-wire-difftest). This file only moves datagrams.
//!
//! Written from the Winsock reference (socket/bind/sendto/select/recvfrom/connect/send/recv,
//! ioctlsocket FIONBIO) and RFC 5452: a random 16-bit ID per query, a random source port per
//! query, and a reply accepted only from the server's own address and port 53, answering the
//! question that was asked. Anything else is dropped and the wait continues, so a forged
//! datagram cannot cut the wait short.

use crate::prelude::*;
use dns_wire::resolve::{Exchange, Transport};
use dns_wire::{accept_reply, Name, MAX_UDP, TYPE_A};

/// Per-try UDP wait. adns 1.0 used 2 s per try.
const UDP_TRY_MS: u32 = 2000;
/// The whole TCP exchange: connect, send, and read the reply.
const TCP_TOTAL_MS: u32 = 10_000;
/// The largest message TCP can carry (2-octet length prefix, RFC 1035 §4.2.2).
const TCP_MAX: usize = 65_535;
const DNS_PORT: u16 = 53;
/// Source ports are drawn from the IANA dynamic range (RFC 6335 §6), as RFC 5452 §10 asks.
const PORT_LO: u16 = 49_152;
const PORT_SPAN: u16 = 16_384;

pub struct WinsockTransport<'a> {
    /// The servers, IPv4 in network byte order (as `IN_ADDR.S_addr`).
    pub servers: &'a [u32],
}

fn tick() -> u64 {
    unsafe { GetTickCount64() }
}

/// Fill `buf` from the system RNG. dnsapi asks bcrypt, so the IDs and ports improve when the
/// platform RNG does (Known bugs: RtlGenRandom is not yet a CSPRNG).
fn random(buf: &mut [u8]) -> bool {
    unsafe {
        BCryptGenRandom(
            core::ptr::null_mut(),
            buf.as_mut_ptr(),
            buf.len() as ULONG,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        ) == 0
    }
}

fn sockaddr(addr_be: u32, port: u16) -> sockaddr_in {
    let mut sa: sockaddr_in = unsafe { core::mem::zeroed() };
    sa.sin_family = AF_INET as _;
    sa.sin_port = port.to_be();
    sa.sin_addr.S_un.S_addr = addr_be;
    sa
}

/// A socket closed on every path.
struct Sock(SOCKET);
impl Drop for Sock {
    fn drop(&mut self) {
        unsafe { closesocket(self.0) };
    }
}

/// Wait until `s` is readable (or writable) or `deadline` passes. True if ready.
fn wait(s: SOCKET, write: bool, deadline: u64) -> bool {
    let now = tick();
    if now >= deadline {
        return false;
    }
    let ms = (deadline - now).min(u32::MAX as u64);
    let mut set: fd_set = unsafe { core::mem::zeroed() };
    set.fd_count = 1;
    set.fd_array[0] = s;
    let mut tv = timeval { tv_sec: (ms / 1000) as _, tv_usec: ((ms % 1000) * 1000) as _ };
    let (r, w) = if write {
        (core::ptr::null_mut(), &mut set as *mut fd_set)
    } else {
        (&mut set as *mut fd_set, core::ptr::null_mut())
    };
    // nfds is ignored by Winsock.
    unsafe { select(0, r, w, core::ptr::null_mut(), &mut tv) > 0 }
}

impl WinsockTransport<'_> {
    /// A UDP socket bound to a random port in the dynamic range. Windows hands out
    /// ephemeral ports in sequence, which RFC 5452 §4.5 counts as guessable, so we choose.
    /// After a few ports in use, settle for whatever the stack picks rather than fail.
    fn udp_socket(&mut self) -> Option<Sock> {
        let s = unsafe { socket(AF_INET as _, SOCK_DGRAM as _, IPPROTO_UDP as _) };
        if s == INVALID_SOCKET {
            return None;
        }
        let s = Sock(s);
        for _ in 0..8 {
            let mut r = [0u8; 2];
            if !random(&mut r) {
                return None;
            }
            let port = PORT_LO + u16::from_le_bytes(r) % PORT_SPAN;
            let sa = sockaddr(0, port);
            if unsafe { bind(s.0, &sa as *const _ as *const sockaddr, core::mem::size_of::<sockaddr_in>() as _) } == 0 {
                return Some(s);
            }
        }
        let sa = sockaddr(0, 0);
        if unsafe { bind(s.0, &sa as *const _ as *const sockaddr, core::mem::size_of::<sockaddr_in>() as _) } == 0 {
            Some(s)
        } else {
            None
        }
    }
}

impl Transport for WinsockTransport<'_> {
    fn udp(&mut self, server: usize, query: &[u8], id: u16, qname: &Name) -> Exchange {
        let Some(&addr) = self.servers.get(server) else { return Exchange::NetError };
        let Some(s) = self.udp_socket() else { return Exchange::NetError };
        let to = sockaddr(addr, DNS_PORT);
        let sent = unsafe {
            sendto(s.0, query.as_ptr() as *const c_char, query.len() as _, 0, &to as *const _ as *const sockaddr, core::mem::size_of::<sockaddr_in>() as _)
        };
        if sent != query.len() as i32 {
            return Exchange::NetError;
        }
        let deadline = tick() + UDP_TRY_MS as u64;
        let mut buf = [0u8; MAX_UDP];
        loop {
            if !wait(s.0, false, deadline) {
                return Exchange::Timeout;
            }
            let mut from: sockaddr_in = unsafe { core::mem::zeroed() };
            let mut flen = core::mem::size_of::<sockaddr_in>() as i32;
            let n = unsafe {
                recvfrom(s.0, buf.as_mut_ptr() as *mut c_char, buf.len() as _, 0, &mut from as *mut _ as *mut sockaddr, &mut flen)
            };
            if n < 0 {
                // An ICMP port unreachable surfaces as WSAECONNRESET on the next receive;
                // nothing is listening there.
                if unsafe { WSAGetLastError() } == WSAECONNRESET as i32 {
                    return Exchange::NetError;
                }
                // Anything else, an oversized datagram included (WSAEMSGSIZE: no classic DNS
                // server sends more than 512 octets without EDNS0), is not our answer.
                continue;
            }
            // RFC 5452 §9.1: only the server we asked, from port 53.
            if unsafe { from.sin_addr.S_un.S_addr } != addr || u16::from_be(from.sin_port) != DNS_PORT {
                continue;
            }
            let msg = &buf[..n as usize];
            if let Ok(reply) = accept_reply(msg, id, qname, TYPE_A) {
                if let Ok(a) = reply.a_answer(qname) {
                    return Exchange::Answer(a);
                }
            }
        }
    }

    fn tcp(&mut self, server: usize, query: &[u8], id: u16, qname: &Name) -> Exchange {
        let Some(&addr) = self.servers.get(server) else { return Exchange::NetError };
        let deadline = tick() + TCP_TOTAL_MS as u64;
        let s = unsafe { socket(AF_INET as _, SOCK_STREAM as _, IPPROTO_TCP as _) };
        if s == INVALID_SOCKET {
            return Exchange::NetError;
        }
        let s = Sock(s);
        let mut nb: u32 = 1;
        if unsafe { ioctlsocket(s.0, FIONBIO as _, &mut nb) } != 0 {
            return Exchange::NetError;
        }
        let to = sockaddr(addr, DNS_PORT);
        if unsafe { connect(s.0, &to as *const _ as *const sockaddr, core::mem::size_of::<sockaddr_in>() as _) } != 0
            && unsafe { WSAGetLastError() } != WSAEWOULDBLOCK as i32
        {
            return Exchange::NetError;
        }
        if !wait(s.0, true, deadline) {
            return Exchange::Timeout;
        }
        // The length prefix and the query, as one buffer.
        let mut out = [0u8; MAX_UDP + 2];
        out[..2].copy_from_slice(&(query.len() as u16).to_be_bytes());
        out[2..2 + query.len()].copy_from_slice(query);
        if !send_all(s.0, &out[..2 + query.len()], deadline) {
            return Exchange::NetError;
        }
        let mut len = [0u8; 2];
        if !recv_exact(s.0, &mut len, deadline) {
            return Exchange::Timeout;
        }
        let n = u16::from_be_bytes(len) as usize;
        // The reply lives on the process heap: up to 64 KiB is too much for the stack.
        // Zeroed, because the `&mut [u8]` below must not cover uninitialised bytes, even
        // though recv_exact writes them before anything reads them.
        let heap = unsafe { RtlGetProcessHeap() };
        let p = unsafe { RtlAllocateHeap(heap, HEAP_ZERO_MEMORY, TCP_MAX) } as *mut u8;
        if p.is_null() {
            return Exchange::NetError;
        }
        let body = unsafe { core::slice::from_raw_parts_mut(p, TCP_MAX) };
        let got = if recv_exact(s.0, &mut body[..n], deadline) {
            match accept_reply(&body[..n], id, qname, TYPE_A).and_then(|r| r.a_answer(qname)) {
                Ok(a) => Exchange::Answer(a),
                // A stream from the server we connected to is not forgeable the way a
                // datagram is, so a bad reply here is that server failing.
                Err(_) => Exchange::NetError,
            }
        } else {
            Exchange::Timeout
        };
        unsafe { RtlFreeHeap(heap, 0, p as *mut c_void) };
        got
    }

    fn random_id(&mut self) -> Option<u16> {
        let mut b = [0u8; 2];
        random(&mut b).then(|| u16::from_le_bytes(b))
    }
}

fn send_all(s: SOCKET, mut data: &[u8], deadline: u64) -> bool {
    while !data.is_empty() {
        if !wait(s, true, deadline) {
            return false;
        }
        let n = unsafe { send(s, data.as_ptr() as *const c_char, data.len() as _, 0) };
        if n > 0 {
            data = &data[n as usize..];
        } else if n == 0 || unsafe { WSAGetLastError() } != WSAEWOULDBLOCK as i32 {
            // 0: the peer closed; anything but WOULDBLOCK: a real error. WOULDBLOCK goes
            // back to wait() for the same remaining bytes.
            return false;
        }
    }
    true
}

fn recv_exact(s: SOCKET, mut buf: &mut [u8], deadline: u64) -> bool {
    while !buf.is_empty() {
        if !wait(s, false, deadline) {
            return false;
        }
        let n = unsafe { recv(s, buf.as_mut_ptr() as *mut c_char, buf.len() as _, 0) };
        if n > 0 {
            buf = &mut buf[n as usize..];
        } else if n == 0 || unsafe { WSAGetLastError() } != WSAEWOULDBLOCK as i32 {
            // 0: the peer closed; anything but WOULDBLOCK: a real error. WOULDBLOCK goes
            // back to wait() for the same remaining bytes.
            return false;
        }
    }
    true
}

/// Winsock for the duration of one lookup (WSAStartup is reference-counted).
pub struct WsaScope(bool);
impl WsaScope {
    pub fn new() -> Self {
        let mut data: WSADATA = unsafe { core::mem::zeroed() };
        WsaScope(unsafe { WSAStartup(0x0202, &mut data) } == 0)
    }
    pub fn ok(&self) -> bool {
        self.0
    }
}
impl Drop for WsaScope {
    fn drop(&mut self) {
        if self.0 {
            unsafe { WSACleanup() };
        }
    }
}
