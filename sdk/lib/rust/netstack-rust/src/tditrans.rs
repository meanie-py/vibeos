//! TDI transport data path — message-passing between the TDI dispatch (any
//! thread, via IRPs) and the smoltcp poll worker (sole owner of iface/sockets).
//!
//! The dispatch parses a TDI request, posts a `Cmd` to a spinlock'd inbox, marks
//! the IRP pending (for the ops that wait on the network), and returns. The
//! worker drains the inbox each poll iteration, applies commands to smoltcp, and
//! — in the completion bridge — completes pended IRPs once the socket condition
//! is met (connect→Established, data available for a receive). All IRP
//! completion happens in the worker at PASSIVE with no lock held.

use alloc::vec;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering};

use smoltcp::iface::{Interface, SocketHandle, SocketSet};
use smoltcp::phy::ChecksumCapabilities;
use smoltcp::socket::{icmp, tcp, udp};
use smoltcp::wire::{Icmpv4Packet, Icmpv4Repr, IpAddress, IpEndpoint};

use ntkrnl_sys::ddk::{
    IoAcquireCancelSpinLock, IoReleaseCancelSpinLock, IofCompleteRequest, KIRQL, NTSTATUS,
    PDEVICE_OBJECT, PIRP,
};
use ntkrnl_sys::inline::tier1::IoSetCancelRoutine;
use ntkrnl_sys::guards::{IrqlGuard, SpinLockGuard};
use ntkrnl_sys::ke::KSPIN_LOCK;

use crate::serial::nsprint;
use crate::time::now;

const STATUS_SUCCESS: NTSTATUS = 0;
const STATUS_TIMEOUT: NTSTATUS = 0x0000_0102;
const STATUS_CONNECTION_REFUSED: NTSTATUS = 0xC000_0236u32 as NTSTATUS;
const STATUS_INSUFFICIENT_RESOURCES: NTSTATUS = 0xC000_009Au32 as NTSTATUS;
const STATUS_IO_TIMEOUT: NTSTATUS = 0xC000_00B5u32 as NTSTATUS;
/// Windows' default connect timeout: the initial SYN plus two retries (3s, 6s, 12s).
const CONNECT_TIMEOUT_MS: i64 = 21_000;
const STATUS_LOCAL_DISCONNECT: NTSTATUS = 0xC000_013Bu32 as NTSTATUS;
const STATUS_INVALID_ADDRESS: NTSTATUS = 0xC000_0141u32 as NTSTATUS;
const STATUS_CONNECTION_RESET: NTSTATUS = 0xC000_020Du32 as NTSTATUS;
/// What a request gets once there is no engine to carry it (WSAENETUNREACH).
const STATUS_ADDRESS_NOT_ASSOCIATED: NTSTATUS = 0xC000_0239u32 as NTSTATUS;
const STATUS_NETWORK_UNREACHABLE: NTSTATUS = 0xC000_023Cu32 as NTSTATUS;

/// Identifier the management ICMP socket binds to (distinct from the boot
/// self-test's 0x022b) — replies are correlated back to pending pings by seq.
const MGMT_ICMP_IDENT: u16 = 0x4944;

const STATUS_CANCELLED: NTSTATUS = 0xC000_0120u32 as NTSTATUS;

/// Complete an IRP nobody else can claim: the receive IRP an AFD event handler hands
/// back, which was never pended here.
unsafe fn complete_unregistered(irp: usize, status: NTSTATUS, info: usize) {
    if irp == 0 {
        return;
    }
    let irp = irp as PIRP;
    (*irp).IoStatus.__bindgen_anon_1.Status = status;
    (*irp).IoStatus.Information = info as _;
    let sl = ntkrnl_sys::inline::tier1::IoGetCurrentIrpStackLocation(irp);
    crate::watch::routine(if sl.is_null() { 0 } else { (*sl).CompletionRoutine.map_or(0, |f| f as usize) });
    IofCompleteRequest(irp, 0);
}

/// Worker→IRP completion of a pended IRP, named by its pend TOKEN (see PENDING). Call it
/// at PASSIVE with no engine lock held. A no-op if the cancel routine claimed the IRP
/// first: it has completed it, and it may already be freed, so it must not be touched.
fn complete(tok: usize, status: NTSTATUS, info: usize) {
    let Some(irp) = (if tok == 0 { None } else { claim(tok) }) else {
        return;
    };
    // SAFETY: the claim makes this the only owner of a request that isn't completed yet.
    unsafe {
        crate::watch::phase(crate::watch::Phase::Complete, irp);
        if IoSetCancelRoutine(irp as PIRP, None).is_none() {
            // IoCancelIrp has already called the routine, which lost the claim to us. It
            // holds the cancel spinlock until its first statement has read CancelIrql;
            // wait for that before the IRP can be freed under it.
            let mut irql: KIRQL = 0;
            IoAcquireCancelSpinLock(&mut irql);
            IoReleaseCancelSpinLock(irql);
        }
        complete_unregistered(irp, status, info);
    }
}

// --------------------------------------------------------------------------- #
// Cancellation. AFD closes a socket by IoCancelIrp-ing its in-flight TDI requests
// and then freeing the FCB those requests' completion routines point at, so a cancel
// must complete the IRP INSIDE the cancel routine, as tcpip's DispCancelRequest does.
// Completing it later from the worker ran AFD's StreamSocketConnectComplete on a freed
// FCB and called TdiReceive on a freed connection object (arm64 BUGCHECK 0x1E in
// IoGetRelatedDeviceObject, rapps closed mid-download, 2026-10-04).
//
// Every pended IRP sits in PENDING until exactly one side claims it: the cancel
// routine (completes STATUS_CANCELLED) or the worker (`complete`). The worker touches
// a pended IRP's buffer only through `with_pending`, under the same lock, so a
// cancelled IRP's memory is never written after its completion.
//
// The worker never names an IRP by its ADDRESS: `pend` hands out a token, unique for the
// life of the driver, and every command, queued entry and completion carries that. IRPs
// come from a lookaside list, so a completed IRP's address comes straight back as a new
// request, often from inside the completion routine itself; keyed by address, a stale
// command or `(irp, buf)` entry of the dead request found the new one in PENDING, passed
// `with_pending`, and the worker copied through the dead request's unmapped MDL mapping
// (BUGCHECK 0xA in recv_slice, 0x50 in a UDP send_slice; tools/payloads/cancelstorm
// crashes the address-keyed version within about a minute). Ordering the cancel against
// completion could not close it: a command already queued for the dead IRP is ahead of
// any Cancel, and a cancel can land between `pend` and the dispatch's `post`.
// --------------------------------------------------------------------------- #

// --------------------------------------------------------------------------- #
// getsockname without the worker. AFD's AfdGetSockName holds the socket's FCB lock while
// it waits SYNCHRONOUSLY for TDI_QUERY_ADDRESS_INFO (afd-rust info.rs). Answered by the
// worker, that wait deadlocked against the worker itself: completing another IRP of the
// same socket runs AFD's completion routine, which blocks on that FCB lock, so the worker
// never reached the query (ABBA; the dhcpcsvc ApiLock deadlock was its victim, its
// DHCP send stranded behind the stuck worker). tcpip answers the query in its dispatch,
// and so does netstack now: the worker publishes every live object's local endpoint here
// at the end of each pump, with the same logic the query used, and tdidev reads it.
// --------------------------------------------------------------------------- #

struct Endpoints {
    lock: UnsafeCell<KSPIN_LOCK>,
    table: UnsafeCell<Vec<(u64, [u8; 4], u16)>>,
}
unsafe impl Sync for Endpoints {}

static ENDPOINTS: Endpoints = Endpoints { lock: UnsafeCell::new(0), table: UnsafeCell::new(Vec::new()) };

/// The local endpoint the worker last published for object `id` (an address or a
/// connection), or None if the worker has not seen it yet.
pub fn published_endpoint(id: u64) -> Option<([u8; 4], u16)> {
    with_endpoints(|t| t.iter().find(|e| e.0 == id).map(|e| (e.1, e.2)))
}

/// `body` runs under a spinlock: it must neither allocate nor free.
fn with_endpoints<R>(body: impl FnOnce(&mut Vec<(u64, [u8; 4], u16)>) -> R) -> R {
    // SAFETY: the lock makes this the only reference to the table; no caller nests.
    unsafe {
        let _lock = SpinLockGuard::acquire(ENDPOINTS.lock.get());
        body(&mut *ENDPOINTS.table.get())
    }
}

/// The local endpoint of object `id`, as getsockname reports it: a connection's socket
/// endpoint, or before it has one, its address object's; an address object's bound ip and
/// port (127.0.0.1 for a loopback bind, 0.0.0.0 for a wildcard one). None for a connection
/// with neither.
fn local_endpoint(id: u64, iface: &Interface, sockets: &SocketSet<'static>, state: &TdiState) -> Option<([u8; 4], u16)> {
    let bound = |aid: u64| state.addrs.iter().find(|a| a.id == aid).map(|a| (a.local_ip, a.local_port));
    if let Some(c) = state.conns.iter().find(|c| c.id == id) {
        match c.handle.and_then(|h| sockets.get::<tcp::Socket>(h).local_endpoint()) {
            Some(e) => Some((ip_octets(e.addr, iface), e.port)),
            None => bound(c.addr_id),
        }
    } else {
        bound(id)
    }
}

fn publish_one(id: u64, ip: [u8; 4], port: u16) {
    with_endpoints(|t| {
        // Growing allocates; never under the spinlock. Rare: the end-of-pump publish
        // rebuilds the table with room for every object.
        if t.len() < t.capacity() {
            t.push((id, ip, port));
        }
    });
}

fn publish_endpoints(iface: &Interface, sockets: &SocketSet<'static>, state: &TdiState) {
    // Spare capacity lets publish_one add new addresses without allocating under the lock.
    let mut fresh: Vec<(u64, [u8; 4], u16)> = Vec::with_capacity(state.addrs.len() + state.conns.len() + 32);
    for id in state.addrs.iter().map(|a| a.id).chain(state.conns.iter().map(|c| c.id)) {
        if let Some((ip, port)) = local_endpoint(id, iface, sockets, state) {
            fresh.push((id, ip, port));
        }
    }
    with_endpoints(|t| core::mem::swap(t, &mut fresh));
    // `fresh` (the old table) is freed here, outside the spinlock.
}

struct Pending {
    lock: UnsafeCell<KSPIN_LOCK>,
    /// (token, IRP address) for every pended IRP nobody has claimed yet.
    irps: UnsafeCell<Vec<(usize, usize)>>,
}
unsafe impl Sync for Pending {}

static PENDING: Pending = Pending {
    lock: UnsafeCell::new(0),
    irps: UnsafeCell::new(Vec::new()),
};

/// Pend tokens; never 0 (the "no IRP" value), never reused short of a usize wrap.
static NEXT_TOKEN: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(1);

/// Take ownership of a pended IRP by its token: its address if it was still registered.
fn claim(tok: usize) -> Option<usize> {
    unsafe {
        let _lock = SpinLockGuard::acquire(PENDING.lock.get());
        let irps = &mut *PENDING.irps.get();
        let pos = irps.iter().position(|&(t, _)| t == tok)?;
        Some(irps.swap_remove(pos).1)
    }
}

/// Copies what waiting sends still have to pass on to the end of `tail` and completes them. Whether
/// there was any, or None if there is no pool: then the rest stay where they are.
fn take_over(sends: &mut Vec<(usize, usize, usize, usize)>, tail: &mut Vec<u8>) -> Option<bool> {
    let mut any = false;
    while let Some(&(irp, data, len, off)) = sends.first() {
        // Allocated outside the PENDING spinlock; filled under it.
        tail.try_reserve_exact(len - off).ok()?;
        let copied = with_pending(irp, || {
            tail.extend_from_slice(unsafe {
                core::slice::from_raw_parts((data + off) as *const u8, len - off)
            });
        });
        sends.remove(0);
        if copied.is_some() {
            complete(irp, STATUS_SUCCESS, len);
        }
        any = true;
    }
    Some(any)
}

/// The cancel routine's claim: it knows only the IRP. An IRP is pended at most once at a
/// time, so its address names one live entry. Returns that entry's token.
fn claim_irp(irp: usize) -> Option<usize> {
    unsafe {
        let _lock = SpinLockGuard::acquire(PENDING.lock.get());
        let irps = &mut *PENDING.irps.get();
        let pos = irps.iter().position(|&(_, i)| i == irp)?;
        Some(irps.swap_remove(pos).0)
    }
}

/// Run `f` on a pended IRP's buffers while no cancel can complete it underneath;
/// None if it has been cancelled (drop the entry). Runs at DISPATCH_LEVEL under the
/// lock, so `f` must only copy (smoltcp's slice copies are fine) and must not
/// complete anything.
fn with_pending<R>(tok: usize, f: impl FnOnce() -> R) -> Option<R> {
    unsafe {
        let _lock = SpinLockGuard::acquire(PENDING.lock.get());
        if (*PENDING.irps.get()).iter().any(|&(t, _)| t == tok) {
            Some(f())
        } else {
            None
        }
    }
}

unsafe extern "system" fn cancel_routine(_dev: PDEVICE_OBJECT, irp: PIRP) {
    IoReleaseCancelSpinLock((*irp).CancelIrql);
    if let Some(tok) = claim_irp(irp as usize) {
        // The worker drops every reference to this token (and aborts a pending connect).
        // Tokens are never reused, so this needs no ordering against the completion.
        post(Cmd::Cancel { irp: tok });
        complete_unregistered(irp as usize, STATUS_CANCELLED, 0);
    }
}

/// Register an IRP the dispatch is about to pend (already IoMarkIrpPending'd), and return
/// the token the worker will know it by: pass it as the command's `irp`. None if it was
/// cancelled before the cancel routine was in place: it has been completed
/// STATUS_CANCELLED here, and the caller must not post it to the worker.
pub unsafe fn pend(irp: PIRP) -> Option<usize> {
    let mut tok = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    if tok == 0 {
        tok = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    }
    {
        let _lock = SpinLockGuard::acquire(PENDING.lock.get());
        (*PENDING.irps.get()).push((tok, irp as usize));
    }
    IoSetCancelRoutine(irp, Some(cancel_routine));
    if (*irp).Cancel != 0 && IoSetCancelRoutine(irp, None).is_some() {
        // IoCancelIrp ran before the routine existed and found nothing to call.
        if claim(tok).is_some() {
            complete_unregistered(irp as usize, STATUS_CANCELLED, 0);
        }
        return None;
    }
    Some(tok)
}

// --------------------------------------------------------------------------- #
// Commands (dispatch -> worker). Raw pointers are valid across threads (kernel). Every
// `irp` field is the pend TOKEN `pend` returned, not the IRP's address (see PENDING), and
// a buffer pointer may be touched only inside `with_pending(irp, ..)`.
// --------------------------------------------------------------------------- #

pub enum Cmd {
    CreateAddr { id: u64, ip: [u8; 4], port: u16 },
    CreateConn { id: u64, conn_ctx: usize },
    SetEvent { addr_id: u64, ev_type: u32, handler: usize, context: usize },
    Associate { conn_id: u64, addr_id: u64 },
    Connect { conn_id: u64, ip: [u8; 4], port: u16, irp: usize },
    /// Server-side: bind a fresh socket to the connection's associated local port
    /// and listen; the IRP completes when an inbound connection is established.
    /// TDI_LISTEN; `backlog` is what the program gave listen(), if the client passed it on.
    Listen {
        conn_id: u64,
        irp: usize,
        ret_info: usize,
        backlog: Option<i32>,
    },
    /// getsockname: report the local address of a connection or address object
    /// into the IRP's MDL (out/out_len), then complete.
    QueryAddress {
        id: u64,
        irp: usize,
        out: usize,
        out_len: usize,
    },
    Send {
        conn_id: u64,
        irp: usize,
        data: usize,
        len: usize,
    },
    Receive {
        conn_id: u64,
        irp: usize,
        buf: usize,
        len: usize,
    },
    /// `abort`: end the connection with a reset instead of after what was sent.
    Disconnect {
        conn_id: u64,
        irp: usize,
        abort: bool,
    },
    // Connectionless (UDP) datagram path — rides on the ADDRESS object.
    SendDatagram { addr_id: u64, irp: usize, data: usize, len: usize, ip: [u8; 4], port: u16 },
    ReceiveDatagram { addr_id: u64, irp: usize, buf: usize, len: usize, ret_info: usize },
    CloseConn { id: u64 },
    CloseAddr { id: u64 },
    /// The cancel routine completed this IRP: forget every reference to it.
    Cancel { irp: usize },
    /// ICMP echo (ping): emit an echo request on the management ICMP socket and
    /// complete the IRP with the ICMP_ECHO_REPLY once a reply arrives (or on
    /// timeout). `sysbuf` is the METHOD_BUFFERED SystemBuffer (kernel, written by
    /// the worker); `user_buffer` is the caller's output VA (used only to compute
    /// the reply's `Data` back-pointer — never dereferenced in the kernel).
    IcmpEcho {
        irp: usize,
        sysbuf: usize,
        out_len: usize,
        user_buffer: usize,
        /// The caller is a WoW64 process: write ICMP_ECHO_REPLY32.
        wow64: bool,
        dst: [u8; 4],
        timeout_ms: u32,
        data: Vec<u8>,
    },
}

/// The inbox is a real MPSC command queue: many producers (TDI dispatch, any
/// thread) push; one consumer (the poll worker) drains via `mem::swap`. It is
/// guarded by a **real `KSPIN_LOCK`** (`KeAcquireSpinLock`), which raises IRQL
/// to DISPATCH *and* spins on the lock word.
///
/// HISTORY — the `-smp 2` TDI dgram TIMED OUT flake (~1/3, field manual §9.55):
/// this used to guard the queue with only `IrqlGuard::raise_to_dpc()`, on the
/// premise that "QEMU runs a SINGLE vCPU, so DISPATCH_LEVEL masks all thread
/// preemption = full mutual exclusion." That is a **UP-only** assumption. Under
/// `-smp 2` a raise on CPU0 does nothing to a producer thread on CPU1: two
/// producers (plus the consumer's `mem::swap`) raced the `Vec`'s (ptr,len,cap)
/// — a `push` that reallocates while the consumer swaps = torn read / lost
/// command → the SEND_DATAGRAM or SET_EVENT command vanished → the datagram
/// upcall never fired → the self-test timed out. The comment itself flagged the
/// hazard ("an unsynchronized Vec race between two threads = UB/heap
/// corruption") — it just wrongly trusted the single-vCPU premise.
///
/// `KeAcquireSpinLock` is the exported kernel symbol, so it resolves per-boot:
/// the SMP kernel's `KxAcquireSpinLock` really spins (`feature=smp`); the UP
/// kernel's is a no-op compiler fence — identical to the old raise-only path
/// there. NB: `KeAcquireSpinLockForDpc` (a *different* function) IS still a
/// no-op stub in this tree — do not reach for it.
struct Inbox {
    /// Cross-CPU exclusion for the queue below (see the type doc). `0` = the
    /// KeInitializeSpinLock initial state.
    lock: UnsafeCell<KSPIN_LOCK>,
    queue: UnsafeCell<Vec<Cmd>>,
}
unsafe impl Sync for Inbox {}

static INBOX: Inbox = Inbox {
    lock: UnsafeCell::new(0),
    queue: UnsafeCell::new(Vec::new()),
};
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Allocate a unique file-object id (address or connection).
pub fn alloc_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// Set (under the inbox lock) when the worker has exited for good. Nothing drains
/// the inbox after that, so a command posted then would never be seen.
static ENGINE_DEAD: AtomicBool = AtomicBool::new(false);

/// The event the worker waits on, set by `post` so that it sees a command at once instead of at its
/// next timeout. Null until the worker has made it.
pub static WAKE: AtomicPtr<ntkrnl_sys::ddk::KEVENT> = AtomicPtr::new(core::ptr::null_mut());

/// Post a command from the TDI dispatch (any thread).
pub fn post(cmd: Cmd) {
    unsafe {
        {
            let _lock = SpinLockGuard::acquire(INBOX.lock.get());
            if !ENGINE_DEAD.load(Ordering::Relaxed) {
                (*INBOX.queue.get()).push(cmd);
                drop(_lock);
                let wake = WAKE.load(Ordering::Acquire);
                if !wake.is_null() {
                    ntkrnl_sys::ddk::KeSetEvent(wake, 0, 0);
                }
                return;
            }
        }
        fail_dead(cmd); // outside the lock: completion runs the caller's routine
    }
}

/// The worker is exiting and will never poll again (no network device: the Pi 4's
/// GENET, or any NIC netstack does not drive). Fail everything already queued, and
/// make `post` fail everything after.
///
/// Without this every IRP the dispatch had marked pending waited forever on an
/// inbox nobody drained: a loopback `sendto(127.0.0.1:9)` hung its caller for good
/// on the board (marshal32's sendto rung, winlogon reading `exit = 0x103`), and
/// QEMU never showed it only because QEMU attaches a default NIC to every smoke
/// boot. Reproduce with `VIBEOS_QEMU_EXTRA_ARGS="-nic user,model=rtl8139"`.
/// Loopback with no NIC at all still does not WORK, it now fails fast.
pub fn mark_engine_dead() {
    let mut queued = Vec::new();
    unsafe {
        let _lock = SpinLockGuard::acquire(INBOX.lock.get());
        ENGINE_DEAD.store(true, Ordering::Relaxed);
        core::mem::swap(&mut queued, &mut *INBOX.queue.get());
    }
    for cmd in queued {
        unsafe { fail_dead(cmd) };
    }
}

/// The worker has a device again (an NDIS miniport bound after `mark_engine_dead`):
/// accept commands from here on. Objects opened while it was dead were dropped, so
/// their later commands fail as unknown; a caller reopens.
pub fn revive_engine() {
    unsafe {
        let _lock = SpinLockGuard::acquire(INBOX.lock.get());
        ENGINE_DEAD.store(false, Ordering::Relaxed);
    }
}

/// Complete a command's IRP, if it carries one, with STATUS_NETWORK_UNREACHABLE.
/// The IRP-less commands (create/associate/close/route/event) only update worker
/// state that no longer exists, so dropping them is the whole of their effect.
unsafe fn fail_dead(cmd: Cmd) {
    let irp = match cmd {
        // getsockname is local: an address object is bound whether or not a NIC
        // exists (AFD's implicit bind is to a NULL address, port 0 by
        // construction). Answer as the worker does for an id it has no
        // endpoint for -- unspecified IP, port 0 -- instead of failing a
        // query that has nothing to do with the network.
        Cmd::QueryAddress { irp, out, out_len, .. } => {
            let info = crate::tdi::TdiAddressInfo::new([0; 4], 0);
            let need = core::mem::size_of::<crate::tdi::TdiAddressInfo>();
            if out != 0 && out_len >= need {
                with_pending(irp, || {
                    core::ptr::copy_nonoverlapping(&info as *const _ as *const u8, out as *mut u8, need)
                });
            }
            complete(irp, STATUS_SUCCESS, need);
            return;
        }
        Cmd::Connect { irp, .. }
        | Cmd::Listen { irp, .. }
        | Cmd::Send { irp, .. }
        | Cmd::Receive { irp, .. }
        | Cmd::Disconnect { irp, .. }
        | Cmd::SendDatagram { irp, .. }
        | Cmd::ReceiveDatagram { irp, .. }
        | Cmd::IcmpEcho { irp, .. } => irp,
        Cmd::CreateAddr { .. }
        | Cmd::CreateConn { .. }
        | Cmd::SetEvent { .. }
        | Cmd::Associate { .. }
        | Cmd::CloseConn { .. }
        | Cmd::CloseAddr { .. }
        // The cancel routine already completed this IRP; completing it again would
        // be a double completion (and `complete` would refuse the unclaimed IRP).
        | Cmd::Cancel { .. } => 0,
    };
    complete(irp, STATUS_NETWORK_UNREACHABLE, 0);
}

fn drain_into(out: &mut Vec<Cmd>) {
    unsafe {
        let _lock = SpinLockGuard::acquire(INBOX.lock.get());
        core::mem::swap(out, &mut *INBOX.queue.get());
    }
}

// --------------------------------------------------------------------------- #
// Worker-private connection/address tables + the completion bridge.
// --------------------------------------------------------------------------- #

struct Addr {
    id: u64,
    /// The IP the caller bound (0.0.0.0 = any), as getsockname reports it.
    local_ip: [u8; 4],
    /// Local port. Never 0: a bind to port 0 is given an ephemeral port at creation.
    local_port: u16,
    /// Lazily-created bound UDP socket for the connectionless datagram path.
    udp: Option<SocketHandle>,
    ev_recv: Option<(usize, usize)>,
    ev_disc: Option<(usize, usize)>,
    /// Registered TDI_EVENT_RECEIVE_DATAGRAM handler (handler, context).
    ev_recv_dg: Option<(usize, usize)>,
    /// Pended RECEIVE_DATAGRAM IRPs (irp, buf_va, buf_len) — used when no
    /// datagram event handler is registered.
    recv_dg: Vec<(usize, usize, usize, usize)>,
    /// Broadcasts this host sent to our port: (payload, source ip, source port), awaiting
    /// delivery. See `loop_back_broadcast`.
    local_dg: Vec<(Vec<u8>, [u8; 4], u16)>,
}

struct Conn {
    id: u64,
    addr_id: u64,
    conn_ctx: usize,
    handle: Option<SocketHandle>,
    connect_irp: usize,
    /// When the pending TDI_CONNECT was issued (ms), for the SYN-SENT timeout.
    connect_ms: i64,
    /// Pended TDI_LISTEN IRP + the caller's ReturnConnectionInformation (filled
    /// with the remote address on accept). 0 when not listening.
    listen_irp: usize,
    listen_ret: usize,
    /// Port this conn's pending TDI_LISTEN waits on (0 = none) — consumed
    /// from the ListenPort ready queue by the bridge.
    listen_port: u16,
    /// The listener gave a backlog, so its connections count against it until accepted.
    counts_as_waiting: bool,
    /// The port whose backlog this connection still fills: from its delivery to a TDI_LISTEN
    /// until its first TDI_RECEIVE, which AFD posts when the program accepts it. 0 = none.
    unaccepted: u16,
    recv: Vec<(usize, usize, usize)>, // (irp, buf_va, buf_len)
    /// Pended TDI_SEND IRPs: (irp, data_va, len, offset-already-queued).
    /// TDI semantics: a send completes only when the transport has consumed
    /// the WHOLE buffer. The old early-complete (short count on a full tx
    /// buffer, REFUSED when can_send()==false) silently truncated large
    /// responses at 8KiB-multiples — the httpd/tcp_hammer 64KiB find,
    /// 2026-07-08.
    send_q: Vec<(usize, usize, usize, usize)>,
    connected: bool,
    /// The peer has sent all it had. smoltcp forgets that when TIME-WAIT ends.
    ended: bool,
    /// What had arrived and was not yet received at TIME-WAIT, whose end empties the socket.
    rest: Vec<u8>,
    /// AFD asked for the connection to end, so closing it lets the data already sent arrive.
    disconnected: bool,
    /// Taken over from sends when AFD asked for the end, still to go into the socket: AFD's request
    /// does not wait for a peer that reads slowly.
    tail: Vec<u8>,
    /// End the connection in order as soon as `tail` and `send_q` are empty.
    ending: bool,
    /// Ended by this machine, whose address it used is gone (`address_gone`).
    ended_here: bool,
}

/// Puts what fits of `tail` into the socket, and drops it when the connection is gone.
fn push_tail(s: &mut tcp::Socket, tail: &mut Vec<u8>) {
    if !s.may_send() {
        *tail = Vec::new();
    } else if !tail.is_empty() && s.can_send() {
        let n = s.send_slice(tail).unwrap_or(0);
        tail.drain(..n);
    }
}

/// A closed connection whose last data and FIN, or whose reset, are still on their way.
struct Closing {
    socket: SocketHandle,
    /// The program ended with the connection open: it is reset once the peer has what was sent,
    /// as on Windows 11.
    reset: bool,
    local_port: u16,
    /// See `Conn::tail`.
    tail: Vec<u8>,
    /// What the peer has not yet acknowledged, and when it stops being worth waiting for.
    unsent: usize,
    until_ms: i64,
}

/// How long a closed connection waits without progress. A peer may leave data unread for a long time,
/// such as a paused download; one that has everything has only its own end to send.
const fn closing_ms(unsent: usize) -> i64 {
    if unsent > 0 { 600_000 } else { 60_000 }
}
/// Then for a reset to leave; also how long TIME-WAIT is kept, in case the last ACK was lost.
const LAST_PACKET_MS: i64 = 1000;
/// Each keeps its buffers, so peers that never answer must not pile up: past this many, the one
/// with the least time left is reset for each new one: first those whose peer has everything, then the
/// one longest without progress.
const CLOSING_MAX: usize = 200;

/// An in-flight ICMP echo IOCTL awaiting its reply (or timeout).
struct PendingPing {
    irp: usize,
    sysbuf: usize,
    out_len: usize,
    user_buffer: usize,
    wow64: bool,
    dst: [u8; 4],
    seq: u16,
    /// Request payload to echo (copied out of SystemBuffer at dispatch time).
    data: Vec<u8>,
    /// False until the echo request has actually been emitted (socket may be full).
    sent: bool,
    start_ms: i64,
    deadline_ms: i64,
}

/// The connections waiting on one listened port. smoltcp has no SYN queue: a listening socket
/// takes one connection, and a request that finds no listening socket is reset. So a socket is
/// put in LISTEN when a request arrives (`before_frame`), while fewer than `cap` connections
/// wait, and an idle port holds none. Waiting are those in handshake, those in `ready`, and
/// those a TDI_LISTEN delivered that the program has not accepted (`Conn::unaccepted`), which
/// AFD queues without a limit of its own. Past `cap` the request is reset, as on Windows 11
/// (tools/payloads/hostapps/backlog.win11.txt).
struct ListenPort {
    port: u16,
    cap: usize,
    /// Sockets in LISTEN or in handshake.
    shadows: Vec<SocketHandle>,
    /// Established, awaiting a TDI_LISTEN to claim them (FIFO). What the peer has sent waits
    /// in the socket's buffer.
    ready: Vec<SocketHandle>,
}

/// The most a program can have waiting on a port; SOMAXCONN means this.
const BACKLOG_MAX: usize = 200;

/// How many connections may wait for a `listen(asked)`. Windows holds one for 0, and reads a
/// negative number as SOMAXCONN_HINT.
const fn backlog_cap(asked: i32) -> usize {
    match asked {
        0 => 1,
        n if n < 0 || n as usize > BACKLOG_MAX => BACKLOG_MAX,
        n => n as usize,
    }
}
const _: () = {
    assert!(backlog_cap(0) == 1 && backlog_cap(1) == 1 && backlog_cap(16) == 16);
    assert!(backlog_cap(-1) == BACKLOG_MAX && backlog_cap(i32::MAX) == BACKLOG_MAX);
};

/// A handshake the peer never finishes gives its place back after this long.
const HANDSHAKE_TIMEOUT: smoltcp::time::Duration = smoltcp::time::Duration::from_secs(20);

const WINDOW_MIN: usize = 4096;
/// Without window scaling, and smoltcp's clamp to the NIC's frames compares unscaled values.
const WINDOW_MAX: usize = 65535;
const TX_BUF_MIN: usize = 8192;

/// The receive buffer, and so the window, of a new connection, when the open ones have `in_use` bytes.
/// Every peer may fill its window at once and the NIC has `rx_frames` buffers for all of them, a
/// quarter of them kept for other traffic. Each new connection takes a third of what is left, so the
/// sum stays within the NIC's buffers until connections get the minimum.
const fn window_for(rx_frames: usize, in_use: usize) -> usize {
    let third = (rx_frames * 1460 * 3 / 4).saturating_sub(in_use) / 3;
    if third < WINDOW_MIN {
        WINDOW_MIN
    } else if third > WINDOW_MAX {
        WINDOW_MAX
    } else {
        third
    }
}
const _: () = {
    assert!(
        window_for(1, 0) == WINDOW_MIN
            && window_for(128, 0) == 46720
            && window_for(256, 0) == WINDOW_MAX
    );
    assert!(window_for(128, 46720) == 31146 && window_for(128, usize::MAX) == WINDOW_MIN);
};

/// The windows of all connections that can receive. A closed one takes no more data: the first
/// that comes after its own has arrived resets it.
fn windows_in_use(sockets: &SocketSet<'static>, closing: &[Closing]) -> usize {
    sockets
        .iter()
        .filter_map(|(h, s)| match s {
            smoltcp::socket::Socket::Tcp(t)
                if t.is_active() && !closing.iter().any(|c| c.socket == h) =>
            {
                Some(t.recv_capacity())
            }
            _ => None,
        })
        .sum()
}

/// A zeroed buffer, or None: a `vec!` that finds no pool stops the system.
fn buffer(len: usize) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    v.try_reserve_exact(len).ok()?;
    v.resize(len, 0);
    Some(v)
}

/// Per-connection buffer (rx and tx each). 2KiB holds a request; larger responses stream via
/// the pended-send path across pumps.
const SHADOW_BUF: usize = 2048;

/// The peer and local port of an Ethernet frame that asks for a TCP connection (SYN, no ACK).
const fn connection_request(f: &[u8]) -> Option<([u8; 4], u16, u16)> {
    // Ethernet 14, IPv4 with its header length in words, TCP protocol, first fragment.
    if f.len() < 34 || f[12] != 0x08 || f[13] != 0x00 || f[14] >> 4 != 4 || f[23] != 6 {
        return None;
    }
    if f[20] & 0x1f != 0 || f[21] != 0 {
        return None;
    }
    let t = 14 + (f[14] & 0xf) as usize * 4;
    if t < 34 || f.len() < t + 20 || f[t + 13] & 0x17 != 0x02 {
        return None;
    }
    Some((
        [f[26], f[27], f[28], f[29]],
        u16::from_be_bytes([f[t], f[t + 1]]),
        u16::from_be_bytes([f[t + 2], f[t + 3]]),
    ))
}
const _: () = {
    let mut f = [0u8; 54];
    f[12] = 0x08;
    f[14] = 0x45;
    f[23] = 6;
    f[26] = 10;
    f[35] = 7; // source port
    f[36] = 0x1f;
    f[37] = 0x90; // destination port 8080
    f[47] = 0x02; // SYN
    assert!(matches!(
        connection_request(&f),
        Some(([10, 0, 0, 0], 7, 8080))
    ));
    f[47] = 0x12; // SYN+ACK: an answer to ours
    assert!(connection_request(&f).is_none());
    f[47] = 0x02;
    f[14] = 0x4f; // options past the end of the frame
    assert!(connection_request(&f).is_none());
};

/// Called with each frame before smoltcp processes it: a connection request to a listened port
/// gets a listening socket if there is room for another waiting connection.
pub fn before_frame(frame: &[u8], sockets: &mut SocketSet<'static>, state: &mut TdiState) {
    use tcp::State;
    let Some((ip, sport, dport)) = connection_request(frame) else {
        return;
    };
    let Some(lp) = state.listen_ports.iter_mut().find(|lp| lp.port == dport) else {
        return;
    };
    // A request sent again, for a connection that has its socket: a second one would take it.
    let peer = smoltcp::wire::IpEndpoint::new(IpAddress::v4(ip[0], ip[1], ip[2], ip[3]), sport);
    let known = sockets.iter().any(|(_, s)| {
        matches!(s, smoltcp::socket::Socket::Tcp(t)
            if t.remote_endpoint() == Some(peer)
                && t.local_endpoint().is_some_and(|l| l.port == dport)
                && !matches!(t.state(), State::Closed | State::TimeWait))
    });
    if known {
        return;
    }
    let state_of = |sockets: &SocketSet<'static>, h| sockets.get::<tcp::Socket>(h).state();
    let handshakes = lp
        .shadows
        .iter()
        .filter(|h| !matches!(state_of(sockets, **h), State::Listen | State::Closed))
        .count();
    let unaccepted = state.conns.iter().filter(|c| c.unaccepted == dport).count();
    let room = handshakes + lp.ready.len() + unaccepted < lp.cap;
    let listening = lp
        .shadows
        .iter()
        .position(|h| state_of(sockets, *h) == State::Listen);
    match (room, listening) {
        (true, None) => {
            let mut sock = tcp::Socket::new(
                tcp::SocketBuffer::new(vec![0u8; SHADOW_BUF]),
                tcp::SocketBuffer::new(vec![0u8; SHADOW_BUF]),
            );
            sock.set_timeout(Some(HANDSHAKE_TIMEOUT));
            sock.set_ack_delay(None);
            if sock.listen(dport).is_ok() {
                lp.shadows.push(sockets.add(sock));
            }
        }
        // Left by a request smoltcp dropped (a bad checksum): it must not take this one.
        (false, Some(i)) => {
            sockets.remove(lp.shadows.swap_remove(i));
        }
        _ => {}
    }
}

pub struct TdiState {
    addrs: Vec<Addr>,
    conns: Vec<Conn>,
    cmds: Vec<Cmd>,
    listen_ports: Vec<ListenPort>,
    /// Lazily-created management ICMP socket backing the ping IOCTL.
    icmp: Option<SocketHandle>,
    icmp_seq: u16,
    pings: Vec<PendingPing>,
    closing: Vec<Closing>,
}

impl TdiState {
    pub fn new() -> Self {
        Self {
            addrs: Vec::new(),
            conns: Vec::new(),
            cmds: Vec::new(),
            listen_ports: Vec::new(),
            icmp: None,
            icmp_seq: 0,
            pings: Vec::new(),
            closing: Vec::new(),
        }
    }

    fn conn(&mut self, id: u64) -> Option<&mut Conn> {
        self.conns.iter_mut().find(|c| c.id == id)
    }
    fn addr(&mut self, id: u64) -> Option<&mut Addr> {
        self.addrs.iter_mut().find(|a| a.id == id)
    }
}

/// Called by the worker each poll iteration: drain the inbox, apply commands,
/// then reconcile pended IRPs against socket state.
/// `rx_frames`: how many frames the NIC can hold for us, which bounds the TCP windows.
pub fn pump(
    iface: &mut Interface,
    sockets: &mut SocketSet<'static>,
    state: &mut TdiState,
    rx_frames: usize,
) {
    let mut cmds = Vec::new();
    drain_into(&mut cmds);
    for cmd in cmds.drain(..) {
        // The command's discriminant, for the watchdog (crate::watch).
        crate::watch::phase(crate::watch::Phase::Apply, cmd_kind(&cmd));
        apply(cmd, iface, sockets, state, rx_frames);
    }
    crate::watch::phase(crate::watch::Phase::Bridge, 0);
    bridge(sockets, state);
    finish_closing(sockets, state);
    pump_icmp(sockets, state);
    publish_endpoints(iface, sockets, state);
}

/// The command's kind for the watchdog (crate::watch): 1-based, in `Cmd`'s declaration order
/// (1 CreateAddr, 2 CreateConn, 3 SetEvent, 4 Associate, 5 Connect, 6 Listen, 7 QueryAddress, 9 Send, 10 Receive, 11 Disconnect, 12 SendDatagram, 13 ReceiveDatagram, 14 CloseConn, 15 CloseAddr, 16 Cancel, 17 IcmpEcho).
fn cmd_kind(cmd: &Cmd) -> usize {
    match cmd {
        Cmd::CreateAddr { .. } => 1,
        Cmd::CreateConn { .. } => 2,
        Cmd::SetEvent { .. } => 3,
        Cmd::Associate { .. } => 4,
        Cmd::Connect { .. } => 5,
        Cmd::Listen { .. } => 6,
        Cmd::QueryAddress { .. } => 7,
        Cmd::Send { .. } => 9,
        Cmd::Receive { .. } => 10,
        Cmd::Disconnect { .. } => 11,
        Cmd::SendDatagram { .. } => 12,
        Cmd::ReceiveDatagram { .. } => 13,
        Cmd::CloseConn { .. } => 14,
        Cmd::CloseAddr { .. } => 15,
        Cmd::Cancel { .. } => 16,
        Cmd::IcmpEcho { .. } => 17,
    }
}

fn apply(
    cmd: Cmd,
    iface: &mut Interface,
    sockets: &mut SocketSet<'static>,
    state: &mut TdiState,
    rx_frames: usize,
) {
    match cmd {
        Cmd::CreateAddr { id, ip, port } => {
            // Windows picks the ephemeral port at bind(), so getsockname reports it and a
            // listen on the socket works. Choosing it later (first send, or never for a
            // listener) left gpg-agent's 127.0.0.1:0 listener reporting port 0, so libassuan
            // wrote port 0 to the socket file and no client could reach the agent.
            let port = if port != 0 { port } else { ephemeral_port(state, id) };
            // Published NOW, not at the end of the pump: a getsockname racing in after this
            // pump took its inbox snapshot would otherwise go to the worker holding the FCB
            // lock, while a receive on this address completes later in the same pump and
            // needs that lock (the ABBA above, through a narrow window; rustconv-speedrun).
            publish_one(id, ip, port);
            state.addrs.push(Addr {
                id,
                local_ip: ip,
                local_port: port,
                udp: None,
                ev_recv: None,
                ev_disc: None,
                ev_recv_dg: None,
                recv_dg: Vec::new(),
                local_dg: Vec::new(),
            });
        }
        Cmd::CreateConn { id, conn_ctx } => {
            state.conns.push(Conn {
                id,
                addr_id: 0,
                conn_ctx,
                handle: None,
                connect_irp: 0,
                connect_ms: 0,
                listen_irp: 0,
                listen_ret: 0,
                listen_port: 0,
                counts_as_waiting: false,
                unaccepted: 0,
                recv: Vec::new(),
                send_q: Vec::new(),
                connected: false,
                ended: false,
                rest: Vec::new(),
                disconnected: false,
                tail: Vec::new(),
                ending: false,
                ended_here: false,
            });
        }
        Cmd::SetEvent { addr_id, ev_type, handler, context } => {
            if let Some(a) = state.addr(addr_id) {
                match ev_type as i32 {
                    crate::tdi::TDI_EVENT_RECEIVE => a.ev_recv = Some((handler, context)),
                    crate::tdi::TDI_EVENT_DISCONNECT => a.ev_disc = Some((handler, context)),
                    crate::tdi::TDI_EVENT_RECEIVE_DATAGRAM => {
                        a.ev_recv_dg = Some((handler, context))
                    }
                    _ => {}
                }
            }
        }
        Cmd::Associate { conn_id, addr_id } => {
            if let Some(c) = state.conn(conn_id) {
                c.addr_id = addr_id;
            }
        }
        Cmd::Connect { conn_id, ip, port, irp } => {
            if !reachable(iface, ip) {
                complete(irp, STATUS_NETWORK_UNREACHABLE, 0);
                return;
            }
            // Fresh tcp socket for this connection.
            let want = window_for(rx_frames, windows_in_use(sockets, &state.closing));
            let Some((rx, tx)) = buffer(want).zip(buffer(want.max(TX_BUF_MIN))) else {
                complete(irp, STATUS_INSUFFICIENT_RESOURCES, 0);
                return;
            };
            let mut sock = tcp::Socket::new(tcp::SocketBuffer::new(rx), tcp::SocketBuffer::new(tx));
            // Off: smoltcp sends an ACK at once only for more than one segment, and the sender may be
            // waiting for this one. The 10 ms delay, rounded up to a tick, cost 10 to 20 ms per packet.
            sock.set_ack_delay(None);
            let handle = sockets.add(sock);
            // Connect FROM the port the associated address object was bound to, as Windows
            // does (kmtest TcpIpConnect binds 54321 and checks accept() sees it); only an
            // unbound (port 0) address gets an ephemeral port, like ensure_udp.
            let bound = state
                .conn(conn_id)
                .map(|c| c.addr_id)
                .and_then(|aid| state.addrs.iter().find(|a| a.id == aid))
                .map(|a| a.local_port)
                .unwrap_or(0);
            let local = if bound != 0 { bound } else { 50000u16.wrapping_add((conn_id & 0x3fff) as u16) };
            // An older connection between the same two ends would take the new one's packets.
            let peer = IpEndpoint::new(IpAddress::v4(ip[0], ip[1], ip[2], ip[3]), port);
            state.closing.retain(|c| {
                let same = c.local_port == local
                    && sockets.get::<tcp::Socket>(c.socket).remote_endpoint() == Some(peer);
                if same {
                    sockets.remove(c.socket);
                }
                !same
            });
            let r = sockets.get_mut::<tcp::Socket>(handle).connect(
                iface.context(),
                (IpAddress::v4(ip[0], ip[1], ip[2], ip[3]), port),
                local,
            );
            let conn = state.conn(conn_id).map(|c| {
                c.handle = Some(handle);
                c
            });
            match conn {
                Some(c) if r.is_ok() => {
                    c.connect_irp = irp;
                    c.connect_ms = crate::time::now().total_millis();
                }
                _ => complete(irp, STATUS_CONNECTION_REFUSED, 0),
            }
        }
        Cmd::Listen {
            conn_id,
            irp,
            ret_info,
            backlog,
        } => {
            // The bound local port comes from the address object AFD associated to
            // this connection before posting TDI_LISTEN (port 0 = no bind = reject).
            let local_port = state
                .conn(conn_id)
                .map(|c| c.addr_id)
                .and_then(|aid| state.addrs.iter().find(|a| a.id == aid))
                .map(|a| a.local_port)
                .unwrap_or(0);
            if local_port == 0 || state.conn(conn_id).is_none() {
                complete(irp, STATUS_CONNECTION_REFUSED, 0);
            } else {
                let lpi = match state
                    .listen_ports
                    .iter()
                    .position(|lp| lp.port == local_port)
                {
                    Some(i) => i,
                    None => {
                        state.listen_ports.push(ListenPort {
                            port: local_port,
                            cap: BACKLOG_MAX,
                            shadows: Vec::new(),
                            ready: Vec::new(),
                        });
                        nsprint!("[NETSTACK] TDI LISTEN backlog armed on :{}\n", local_port);
                        state.listen_ports.len() - 1
                    }
                };
                if let Some(asked) = backlog {
                    state.listen_ports[lpi].cap = backlog_cap(asked);
                }
                // Park the TDI_LISTEN; the bridge satisfies it from `ready`
                // (possibly this same pump iteration). conn checked non-None above.
                if let Some(c) = state.conn(conn_id) {
                    c.listen_irp = irp;
                    c.listen_ret = ret_info;
                    c.listen_port = local_port;
                    c.counts_as_waiting = backlog.is_some();
                }
                nsprint!("[NETSTACK] TDI LISTEN conn {} on :{}\n", conn_id, local_port);
            }
        }
        Cmd::QueryAddress { id, irp, out, out_len } => {
            // A connection object reports its socket's local endpoint, or before it has
            // one, the address object it is associated with. An address object reports
            // what was bound, as Windows' getsockname does: 127.0.0.1 for a loopback bind
            // and 0.0.0.0 for a wildcard one, with the port picked at bind time. ids are
            // unique across both tables (single allocator), so a miss has no address.
            // Only an object the worker had not yet published gets here (tdidev answers the
            // rest inline); a brand-new socket has no other IRP whose completion could
            // block this one.
            let (status, written) = match local_endpoint(id, iface, sockets, state) {
                Some((ip, port)) => {
                    let info = crate::tdi::TdiAddressInfo::new(ip, port);
                    let need = core::mem::size_of::<crate::tdi::TdiAddressInfo>();
                    if out != 0 && out_len >= need {
                        with_pending(irp, || unsafe {
                            core::ptr::copy_nonoverlapping(
                                &info as *const _ as *const u8,
                                out as *mut u8,
                                need,
                            );
                        });
                    }
                    (STATUS_SUCCESS, need)
                }
                // Upstream d1a2948f95's tcpip answer; this used to succeed with port 0.
                None => (STATUS_ADDRESS_NOT_ASSOCIATED, 0),
            };
            complete(irp, status, written);
        }
        Cmd::Send { conn_id, irp, data, len } => {
            // Queue; the bridge drains into the socket as tx space frees and
            // completes the IRP only once ALL bytes are accepted (see send_q).
            match state.conn(conn_id) {
                Some(c) if c.handle.is_some() => c.send_q.push((irp, data, len, 0)),
                _ => complete(irp, STATUS_CONNECTION_REFUSED, 0),
            }
        }
        Cmd::Receive { conn_id, irp, buf, len } => {
            if let Some(c) = state.conn(conn_id) {
                c.unaccepted = 0;
                c.recv.push((irp, buf, len));
            } else {
                complete(irp, STATUS_CONNECTION_REFUSED, 0);
            }
        }
        Cmd::Disconnect {
            conn_id,
            irp,
            abort,
        } => {
            if let Some(c) = state.conn(conn_id) {
                c.disconnected = true;
                if let Some(h) = c.handle {
                    let s = sockets.get_mut::<tcp::Socket>(h);
                    let took = if abort { None } else { take_over(&mut c.send_q, &mut c.tail) };
                    match took {
                        // AFD may have passed on more bytes when these sends completed. They are in
                        // the inbox now, so look again after them.
                        Some(true) => {
                            post(Cmd::Disconnect { conn_id, irp, abort });
                            return;
                        }
                        // bridge() closes it, in this pass if there is nothing to send.
                        Some(false) => c.ending = true,
                        // Without pool too: the peer must not take what it got for everything.
                        None => {
                            c.tail = Vec::new();
                            c.ending = false;
                            s.abort();
                        }
                    }
                }
            }
            complete(irp, STATUS_SUCCESS, 0);
        }
        Cmd::SendDatagram { addr_id, irp, data, len, ip, port } => {
            // `data` is the request's MDL mapping: read it only inside with_pending. The
            // request can be cancelled, completed and its mapping torn down while this
            // command is still queued (BUGCHECK 0x50 in send_slice under cancelstorm).
            let mut done = STATUS_CONNECTION_REFUSED;
            let mut sent = 0usize;
            let mut src_port = 0u16;
            let broadcast = is_broadcast(iface, ip);
            if !broadcast && !reachable(iface, ip) {
                // Windows 11 tells a socket bound to the address that is gone from any other.
                let bound = state
                    .addr(addr_id)
                    .is_some_and(|a| a.local_ip != [0; 4] && a.local_ip[0] != 127);
                complete(
                    irp,
                    if bound {
                        STATUS_INVALID_ADDRESS
                    } else {
                        STATUS_NETWORK_UNREACHABLE
                    },
                    0,
                );
                return;
            }
            // Allocated outside the PENDING spinlock; filled under it.
            let mut local_copy: Vec<u8> = if broadcast { alloc::vec![0u8; len] } else { Vec::new() };
            if let Some(a) = state.addr(addr_id) {
                if let Some(h) = ensure_udp(a, sockets) {
                    let s = sockets.get_mut::<udp::Socket>(h);
                    src_port = s.endpoint().port;
                    if s.can_send() {
                        let ep = (IpAddress::v4(ip[0], ip[1], ip[2], ip[3]), port);
                        let ok = with_pending(irp, || {
                            // An empty datagram has no MDL.
                            let slice = match len {
                                0 => &[],
                                _ => unsafe { core::slice::from_raw_parts(data as *const u8, len) },
                            };
                            if broadcast {
                                local_copy.copy_from_slice(slice);
                            }
                            s.send_slice(slice, ep).is_ok()
                        });
                        match ok {
                            Some(true) => {
                                sent = len;
                                done = STATUS_SUCCESS;
                            }
                            Some(false) => {}
                            None => return, // cancelled: already completed, buffer gone
                        }
                    }
                }
            }
            if done == STATUS_SUCCESS && broadcast {
                loop_back_broadcast(state, sockets, iface_ipv4(iface), src_port, port, &local_copy);
            }
            complete(irp, done, sent);
        }
        Cmd::ReceiveDatagram { addr_id, irp, buf, len, ret_info } => {
            if let Some(a) = state.addr(addr_id) {
                ensure_udp(a, sockets);
                a.recv_dg.push((irp, buf, len, ret_info));
            } else {
                complete(irp, STATUS_CONNECTION_REFUSED, 0);
            }
        }
        Cmd::Cancel { irp } => {
            // Completed by the cancel routine. `irp` is its pend token, which no later
            // request can carry, so every entry holding it is the cancelled one's.
            for c in state.conns.iter_mut() {
                if c.connect_irp == irp {
                    c.connect_irp = 0;
                    if let Some(h) = c.handle {
                        sockets.get_mut::<tcp::Socket>(h).abort();
                    }
                }
                if c.listen_irp == irp {
                    c.listen_irp = 0;
                    c.listen_port = 0;
                }
                c.recv.retain(|e| e.0 != irp);
                c.send_q.retain(|e| e.0 != irp);
            }
            for a in state.addrs.iter_mut() {
                a.recv_dg.retain(|e| e.0 != irp);
            }
            state.pings.retain(|p| p.irp != irp);
        }
        Cmd::CloseConn { id } => {
            if let Some(pos) = state.conns.iter().position(|c| c.id == id) {
                let conn = state.conns.swap_remove(pos);
                if let Some(h) = conn.handle {
                    let s = sockets.get_mut::<tcp::Socket>(h);
                    if conn.disconnected && conn.tail.is_empty() {
                        s.close();
                    }
                    let (local_port, unsent) = (
                        s.local_endpoint().map_or(0, |e| e.port),
                        s.send_queue() + conn.tail.len(),
                    );
                    let until_ms = now().total_millis() + closing_ms(unsent);
                    state.closing.push(Closing {
                        socket: h,
                        reset: !conn.disconnected,
                        local_port,
                        tail: conn.tail,
                        unsent,
                        until_ms,
                    });
                }
            }
        }
        Cmd::CloseAddr { id } => {
            if let Some(pos) = state.addrs.iter().position(|a| a.id == id) {
                if let Some(h) = state.addrs[pos].udp {
                    sockets.remove(h);
                }
                let port = state.addrs[pos].local_port;
                state.addrs.swap_remove(pos);
                // Last address object on a listened port tears down its
                // shadow-listener backlog (hygiene — server FCBs usually live
                // until process exit).
                if port != 0 && !state.addrs.iter().any(|a| a.local_port == port) {
                    if let Some(lpi) = state.listen_ports.iter().position(|lp| lp.port == port) {
                        let lp = state.listen_ports.swap_remove(lpi);
                        for h in lp.shadows.into_iter().chain(lp.ready.into_iter()) {
                            sockets.get_mut::<tcp::Socket>(h).abort();
                            sockets.remove(h);
                        }
                        nsprint!("[NETSTACK] TDI LISTEN backlog torn down on :{}\n", port);
                    }
                }
            }
        }
        Cmd::IcmpEcho { irp, sysbuf, out_len, user_buffer, wow64, dst, timeout_ms, data } => {
            ensure_icmp(state, sockets);
            // Unique non-zero sequence number to correlate the reply.
            state.icmp_seq = state.icmp_seq.wrapping_add(1);
            if state.icmp_seq == 0 {
                state.icmp_seq = 1;
            }
            let seq = state.icmp_seq;
            let now_ms = now().total_millis();
            // A 0 (or absurd) timeout must neither wedge the IRP nor fire instantly.
            let to = (timeout_ms as i64).clamp(1, 60_000);
            state.pings.push(PendingPing {
                irp,
                sysbuf,
                out_len,
                user_buffer,
                wow64,
                dst,
                seq,
                data,
                sent: false,
                start_ms: now_ms,
                deadline_ms: now_ms + to,
            });
            try_send_pings(state, sockets);
        }
    }
}

/// Lazily create + bind the management ICMP socket (the ping IOCTL backing).
fn ensure_icmp(state: &mut TdiState, sockets: &mut SocketSet<'static>) -> SocketHandle {
    if let Some(h) = state.icmp {
        return h;
    }
    let sock = icmp::Socket::new(
        icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 8], vec![0u8; 2048]),
        icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 8], vec![0u8; 2048]),
    );
    let h = sockets.add(sock);
    let _ = sockets
        .get_mut::<icmp::Socket>(h)
        .bind(icmp::Endpoint::Ident(MGMT_ICMP_IDENT));
    state.icmp = Some(h);
    h
}

/// Emit echo requests for any not-yet-sent pending pings (the ICMP send buffer
/// may have been full when the command was first applied — retry each poll).
fn try_send_pings(state: &mut TdiState, sockets: &mut SocketSet<'static>) {
    let Some(h) = state.icmp else { return };
    for p in state.pings.iter_mut() {
        if p.sent {
            continue;
        }
        let s = sockets.get_mut::<icmp::Socket>(h);
        if !s.can_send() {
            break;
        }
        let dst = IpAddress::v4(p.dst[0], p.dst[1], p.dst[2], p.dst[3]);
        let mut sent_ok = false;
        {
            let repr = Icmpv4Repr::EchoRequest {
                ident: MGMT_ICMP_IDENT,
                seq_no: p.seq,
                data: &p.data,
            };
            if let Ok(buf) = s.send(repr.buffer_len(), dst) {
                let mut pkt = Icmpv4Packet::new_unchecked(buf);
                repr.emit(&mut pkt, &ChecksumCapabilities::default());
                sent_ok = true;
            }
        }
        if sent_ok {
            p.sent = true;
        } else {
            break; // buffer full mid-batch — try again next poll
        }
    }
}

/// ICMP management path: flush pending echo requests, deliver replies to their
/// pending IRPs (matched by sequence number), and time out the rest.
fn pump_icmp(sockets: &mut SocketSet<'static>, state: &mut TdiState) {
    if state.icmp.is_none() {
        return;
    }
    try_send_pings(state, sockets);
    let Some(h) = state.icmp else { return };

    // Drain all available replies into owned tuples (so the socket borrow ends
    // before we touch the pending table / SystemBuffers).
    let mut replies: Vec<(u16, [u8; 4], Vec<u8>)> = Vec::new();
    loop {
        let s = sockets.get_mut::<icmp::Socket>(h);
        if !s.can_recv() {
            break;
        }
        let Ok((payload, src)) = s.recv() else { break };
        let Ok(pkt) = Icmpv4Packet::new_checked(payload) else { continue };
        let Ok(repr) = Icmpv4Repr::parse(&pkt, &ChecksumCapabilities::default()) else {
            continue;
        };
        if let Icmpv4Repr::EchoReply { ident, seq_no, data } = repr {
            if ident == MGMT_ICMP_IDENT {
                let octets = match src {
                    IpAddress::Ipv4(a) => a.octets(),
                };
                replies.push((seq_no, octets, data.to_vec()));
            }
        }
    }

    let now_ms = now().total_millis();
    for (seq, octets, data) in replies {
        if let Some(pos) = state.pings.iter().position(|p| p.sent && p.seq == seq) {
            let p = state.pings.swap_remove(pos);
            let rtt = (now_ms - p.start_ms).max(0) as u32;
            unsafe { complete_ping_success(&p, octets, &data, rtt) };
        }
    }

    // Time out pings whose deadline has passed.
    let mut i = 0;
    while i < state.pings.len() {
        if now_ms >= state.pings[i].deadline_ms {
            let p = state.pings.swap_remove(i);
            unsafe { complete_ping_timeout(&p) };
        } else {
            i += 1;
        }
    }
}

/// Fill the ICMP_ECHO_REPLY for a successful ping and complete the IRP. Mirrors
/// the C transport's ProcessEchoData: header at the front, echoed data at the END
/// of the output buffer, `Data` a back-pointer into the caller's address space.
unsafe fn complete_ping_success(p: &PendingPing, octets: [u8; 4], data: &[u8], rtt_ms: u32) {
    use crate::tdi::{IcmpEchoReply, IcmpEchoReply32, IpOptionInformation, IP_SUCCESS};
    let reply_sz = ping_reply_size(p);
    // Written only while no cancel can complete the IRP underneath.
    let written = with_pending(p.irp, || {
        // Zero the header region (the tail data area is filled below; the gap between
        // is irrelevant — only `Data`/`DataSize` bytes are read by the caller).
        core::ptr::write_bytes(p.sysbuf as *mut u8, 0, reply_sz);

        let remaining = p.out_len - reply_sz;
        let dsize = remaining.min(data.len());
        // The echoed data sits at the very end of the buffer (out_len - dsize >= reply_sz);
        // `Data` is its address in the caller's view of the buffer.
        let data_va = if dsize > 0 {
            let dst = (p.sysbuf + p.out_len - dsize) as *mut u8;
            core::ptr::copy_nonoverlapping(data.as_ptr(), dst, dsize);
            p.user_buffer + p.out_len - dsize
        } else {
            0
        };
        // smoltcp's ICMP socket doesn't surface the reply's IP TTL; report a plausible
        // default (cosmetic — ping's TTL column only).
        let ttl = 128;
        if p.wow64 {
            let reply = p.sysbuf as *mut IcmpEchoReply32;
            (*reply).address = u32::from_ne_bytes(octets);
            (*reply).status = IP_SUCCESS;
            (*reply).round_trip_time = rtt_ms;
            (*reply).reserved = 1; // nReplies — IcmpParseReplies returns this
            (*reply).data = data_va as u32;
            (*reply).data_size = dsize as u16;
            (*reply).ttl = ttl;
        } else {
            let reply = p.sysbuf as *mut IcmpEchoReply;
            (*reply).address = u32::from_ne_bytes(octets);
            (*reply).status = IP_SUCCESS;
            (*reply).round_trip_time = rtt_ms;
            (*reply).reserved = 1; // nReplies — IcmpParseReplies returns this
            (*reply).options = IpOptionInformation {
                ttl,
                tos: 0,
                flags: 0,
                options_size: 0,
                options_data: core::ptr::null_mut(),
            };
            (*reply).data = data_va as *mut u8;
            (*reply).data_size = dsize as u16;
        }
    });
    if written.is_some() {
        complete(p.irp, STATUS_SUCCESS, p.out_len);
    }
}

/// The reply header the caller reads: ICMP_ECHO_REPLY32 for a WoW64 process.
fn ping_reply_size(p: &PendingPing) -> usize {
    if p.wow64 {
        core::mem::size_of::<crate::tdi::IcmpEchoReply32>()
    } else {
        core::mem::size_of::<crate::tdi::IcmpEchoReply>()
    }
}

/// Complete a timed-out ping: a zeroed ICMP_ECHO_REPLY with Status = IP_REQ_TIMED_OUT
/// (Reserved stays 0, so IcmpSendEcho2 reports the failure). Mirrors EndRequestHandler.
unsafe fn complete_ping_timeout(p: &PendingPing) {
    use crate::tdi::IP_REQ_TIMED_OUT;
    let reply_sz = ping_reply_size(p);
    let written = with_pending(p.irp, || {
        core::ptr::write_bytes(p.sysbuf as *mut u8, 0, reply_sz);
        // Status is at offset 4 in both layouts.
        *((p.sysbuf + 4) as *mut u32) = IP_REQ_TIMED_OUT;
    });
    if written.is_some() {
        complete(p.irp, STATUS_TIMEOUT, reply_sz);
    }
}

/// An ephemeral port (49152-65535) that no address object, listen backlog or closing connection
/// holds, starting from one derived from the address id so successive binds spread out.
fn ephemeral_port(state: &TdiState, id: u64) -> u16 {
    let base = (id & 0x3fff) as u16;
    (0..0x4000u16)
        .map(|i| 49152 + (base.wrapping_add(i) & 0x3fff))
        .find(|&p| {
            !state.addrs.iter().any(|a| a.local_port == p)
                && !state.listen_ports.iter().any(|lp| lp.port == p)
                && !state.closing.iter().any(|c| c.local_port == p)
        })
        .unwrap_or(49152 + base)
}

/// Lazily create + bind the UDP socket backing an address object (connectionless
/// datagram path). Bind to the requested local port, or an ephemeral derived from
/// the address id when AFD passed port 0 ("let the stack choose").
fn ensure_udp(addr: &mut Addr, sockets: &mut SocketSet<'static>) -> Option<SocketHandle> {
    if let Some(h) = addr.udp {
        return Some(h);
    }
    let sock = udp::Socket::new(
        udp::PacketBuffer::new(vec![udp::PacketMetadata::EMPTY; 8], vec![0u8; 8192]),
        udp::PacketBuffer::new(vec![udp::PacketMetadata::EMPTY; 8], vec![0u8; 8192]),
    );
    let h = sockets.add(sock);
    let port = if addr.local_port != 0 {
        addr.local_port
    } else {
        49152u16.wrapping_add((addr.id & 0x3fff) as u16)
    };
    if sockets.get_mut::<udp::Socket>(h).bind(port).is_err() {
        sockets.remove(h);
        return None;
    }
    addr.udp = Some(h);
    Some(h)
}

/// The limited broadcast, or the directed broadcast of the interface's subnet.
fn is_broadcast(iface: &Interface, ip: [u8; 4]) -> bool {
    if ip == [255, 255, 255, 255] {
        return true;
    }
    iface.ip_addrs().iter().any(|c| match c {
        smoltcp::wire::IpCidr::Ipv4(v4) => v4.broadcast().map(|b| b.octets()) == Some(ip),
    })
}

/// Hand a broadcast this host just sent to every local address object bound to its
/// destination port. NDIS never loops a broadcast back to its sender and neither does
/// smoltcp, which handles broadcast only on egress. So without this, a socket on this host
/// never sees a broadcast another local socket sent (NetBIOS, SSDP-style self-discovery).
/// Upstream tcpip does the same thing through its loopback NCE (b8ee7950af4). The wire copy
/// has already gone out through `send_slice`.
fn loop_back_broadcast(
    state: &mut TdiState,
    sockets: &mut SocketSet<'static>,
    src_ip: [u8; 4],
    src_port: u16,
    dst_port: u16,
    payload: &[u8],
) {
    /// Per address object; a listener nobody drains must not grow without bound.
    const LOCAL_DG_MAX: usize = 8;
    for a in state.addrs.iter_mut() {
        let bound = match a.udp {
            Some(h) => sockets.get_mut::<udp::Socket>(h).endpoint().port,
            None => a.local_port,
        };
        if bound == dst_port && a.local_dg.len() < LOCAL_DG_MAX {
            a.local_dg.push((payload.to_vec(), src_ip, src_port));
        }
    }
}

/// IpEndpoint -> (IPv4 octets, port). proto-ipv4 only, so the match is exhaustive.
fn ep_to_v4(ep: smoltcp::wire::IpEndpoint) -> ([u8; 4], u16) {
    let octets = match ep.addr {
        IpAddress::Ipv4(a) => a.octets(),
    };
    (octets, ep.port)
}

/// The interface's first IPv4 address (0.0.0.0 if unconfigured).
fn iface_ipv4(iface: &Interface) -> [u8; 4] {
    iface.ipv4_addr().map(|a| a.octets()).unwrap_or([0, 0, 0, 0])
}

/// Without an address of its own this machine reaches only itself.
fn reachable(iface: &Interface, ip: [u8; 4]) -> bool {
    ip[0] == 127
        || iface
            .ip_addrs()
            .iter()
            .any(|c| matches!(c.address(), IpAddress::Ipv4(a) if a.octets()[0] != 127))
}

/// An IpAddress's octets, falling back to the interface IP when unspecified
/// (a socket's local endpoint can read 0.0.0.0 until traffic flows).
fn ip_octets(a: IpAddress, iface: &Interface) -> [u8; 4] {
    match a {
        IpAddress::Ipv4(v4) => {
            let o = v4.octets();
            if o == [0, 0, 0, 0] { iface_ipv4(iface) } else { o }
        }
    }
}

/// Fill a TDI_CONNECTION_INFORMATION's RemoteAddress with a TA_IP_ADDRESS (the
/// accepted peer), updating RemoteAddressLength to the bytes written. AFD's
/// ListenComplete reads this to cache the connection's remote (getpeername).
unsafe fn fill_remote_address(ret_info: usize, octets: [u8; 4], port: u16) {
    let ci = ret_info as *mut crate::tdi::TDI_CONNECTION_INFORMATION;
    let dst = (*ci).RemoteAddress as *mut u8;
    if dst.is_null() {
        return;
    }
    let cap = (*ci).RemoteAddressLength as usize;
    let ta = crate::tdi::TaIpFull::new(octets, port);
    let n = core::mem::size_of::<crate::tdi::TaIpFull>().min(cap);
    core::ptr::copy_nonoverlapping(&ta as *const _ as *const u8, dst, n);
    (*ci).RemoteAddressLength = n as i32;
}

/// Deliver all queued datagrams on `s` via the AFD datagram event-indication
/// upcall (TDI_EVENT_RECEIVE_DATAGRAM). Each datagram is a whole message: smoltcp
/// dequeues it on recv() regardless of how many bytes AFD takes; if AFD returns a
/// receive IRP for the remainder we fill it with the untaken tail.
fn deliver_datagrams_event(s: &mut udp::Socket, handler: usize, context: usize) {
    while s.can_recv() {
        let Ok((payload, meta)) = s.recv() else { break };
        let (octets, port) = ep_to_v4(meta.endpoint);
        indicate_datagram(handler, context, payload, octets, port);
    }
}

/// One datagram to AFD's TDI_EVENT_RECEIVE_DATAGRAM handler.
fn indicate_datagram(handler: usize, context: usize, payload: &[u8], octets: [u8; 4], port: u16) {
    use crate::tdi::{
        PtdiIndReceiveDatagram, TaIpFull, TDI_RECEIVE_ENTIRE_MESSAGE, TDI_RECEIVE_NORMAL,
    };
    let mut src = TaIpFull::new(octets, port);
    let len = payload.len() as u32;
    let mut taken: u32 = 0;
    let mut irp_out: PIRP = core::ptr::null_mut();
    let f: PtdiIndReceiveDatagram = unsafe { core::mem::transmute(handler) };
    crate::watch::phase(crate::watch::Phase::IndicateDatagram, handler);
    unsafe {
        // AFD datagram indications run at DISPATCH_LEVEL.
        let _irql = IrqlGuard::raise_to_dpc();
        f(
            context as *mut _,
            core::mem::size_of::<TaIpFull>() as i32,
            &mut src as *mut _ as *mut _,
            0,
            core::ptr::null_mut(),
            TDI_RECEIVE_NORMAL | TDI_RECEIVE_ENTIRE_MESSAGE,
            len,
            len,
            &mut taken,
            payload.as_ptr() as *mut _,
            &mut irp_out,
        );
    }
    let taken = (taken as usize).min(payload.len());
    if !irp_out.is_null() {
        unsafe { complete_indication_irp(irp_out, &payload[taken..]) };
    }
}

/// Deliver queued datagrams to pended RECEIVE_DATAGRAM IRPs (no event handler).
///
/// The sender's address goes in the IRP's ReturnDatagramInformation, which AFD copies
/// into the datagram it queues: left empty, recvfrom() reported every UDP reply as
/// coming from 0.0.0.0, and a resolver that checks the reply's source drops it.
fn deliver_datagrams_irp(s: &mut udp::Socket, recv_dg: &mut Vec<(usize, usize, usize, usize)>) {
    while !recv_dg.is_empty() && s.can_recv() {
        let (irp, buf, len, ret_info) = recv_dg.remove(0);
        // A cancelled IRP leaves the datagram queued for the next one.
        let got = with_pending(irp, || match s.recv() {
            Ok((payload, meta)) => {
                let n = payload.len().min(len);
                let dst = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, n) };
                dst.copy_from_slice(&payload[..n]);
                if ret_info != 0 {
                    let (octets, port) = ep_to_v4(meta.endpoint);
                    unsafe { fill_remote_address(ret_info, octets, port) };
                }
                Ok(n)
            }
            Err(_) => Err(()),
        });
        match got {
            Some(Ok(n)) => complete(irp, STATUS_SUCCESS, n),
            Some(Err(())) => complete(irp, STATUS_CONNECTION_REFUSED, 0),
            None => {}
        }
    }
}

/// Backlog bridge pass: move finished handshakes into `ready`, drop dead ones, then satisfy
/// pended TDI_LISTEN IRPs FIFO from `ready`.
fn bridge_listen_backlog(sockets: &mut SocketSet<'static>, state: &mut TdiState) {
    use tcp::State;
    for lp in state.listen_ports.iter_mut() {
        let mut i = 0;
        while i < lp.shadows.len() {
            let h = lp.shadows[i];
            let sock = sockets.get_mut::<tcp::Socket>(h);
            match sock.state() {
                // A real inbound accept has a genuine peer endpoint. Require it:
                // an Established socket whose remote is absent/unspecified is NOT
                // a completed handshake we can hand to an accept — completing a
                // TDI_LISTEN with such a phantom made the kernel TDI-server
                // self-test (tdisrvtest.rs, raw TDI_LISTEN on :8888 that must
                // PEND until a real host connects) proceed into its post-accept
                // path against a peerless "connection" and wedge arm64 boot
                // (field manual §9.43 follow-up). Leave it a shadow until a real
                // peer arrives; when none does, the LISTEN pends — the correct
                // behavior, matching the pre-backlog path.
                // CloseWait: it also sent all it had and closed its side already.
                State::Established | State::CloseWait
                    if sock
                        .remote_endpoint()
                        .is_some_and(|ep| ep.port != 0 && !ep.addr.is_unspecified()) =>
                {
                    sock.set_timeout(None);
                    lp.shadows.swap_remove(i);
                    lp.ready.push(h);
                }
                // Handshake died (RST mid-SYN, peer gave up): recycle.
                State::Closed => {
                    lp.shadows.swap_remove(i);
                    sockets.remove(h);
                }
                _ => i += 1,
            }
        }
        // Established-but-unclaimed connections the peer already abandoned are
        // useless to hand to an accept — drop them.
        let mut j = 0;
        while j < lp.ready.len() {
            let h = lp.ready[j];
            match sockets.get::<tcp::Socket>(h).state() {
                State::Closed => {
                    lp.ready.swap_remove(j);
                    sockets.remove(h);
                }
                _ => j += 1,
            }
        }
    }
    // Satisfy pended TDI_LISTENs from ready queues (FIFO by conn order).
    for ci in 0..state.conns.len() {
        if state.conns[ci].listen_irp == 0 || state.conns[ci].listen_port == 0 {
            continue;
        }
        let port = state.conns[ci].listen_port;
        let Some(lp) = state.listen_ports.iter_mut().find(|lp| lp.port == port) else {
            continue;
        };
        if lp.ready.is_empty() {
            continue;
        }
        let h = lp.ready.remove(0);
        let irp = state.conns[ci].listen_irp;
        let ret_info = state.conns[ci].listen_ret;
        state.conns[ci].listen_irp = 0;
        state.conns[ci].listen_ret = 0;
        state.conns[ci].listen_port = 0;
        state.conns[ci].unaccepted = if state.conns[ci].counts_as_waiting {
            port
        } else {
            0
        };
        state.conns[ci].handle = Some(h);
        state.conns[ci].connected = true;
        if ret_info != 0 {
            if let Some(ep) = sockets.get::<tcp::Socket>(h).remote_endpoint() {
                let (octets, port) = ep_to_v4(ep);
                with_pending(irp, || unsafe { fill_remote_address(ret_info, octets, port) });
            }
        }
        nsprint!("[NETSTACK] TDI LISTEN accepted (conn {})\n", state.conns[ci].id);
        complete(irp, STATUS_SUCCESS, 0);
    }
}

/// Completion bridge: for each connection, complete a pended connect IRP once
/// ESTABLISHED, and deliver received data — via the AFD event-indication upcall
/// when a TDI_EVENT_RECEIVE handler is registered, else to pended receive IRPs.
fn bridge(sockets: &mut SocketSet<'static>, state: &mut TdiState) {
    bridge_listen_backlog(sockets, state);
    for ci in 0..state.conns.len() {
        let Some(h) = state.conns[ci].handle else { continue };
        // Snapshot what we need from immutable lookups BEFORE the mutable socket /
        // conn[ci] borrows (the address object holds the receive event handler).
        let addr_id = state.conns[ci].addr_id;
        let conn_ctx = state.conns[ci].conn_ctx;
        let ev_recv = state
            .addrs
            .iter()
            .find(|a| a.id == addr_id)
            .and_then(|a| a.ev_recv);

        let s = sockets.get_mut::<tcp::Socket>(h);

        // Connect completion.
        if state.conns[ci].connect_irp != 0 {
            use tcp::State;
            match s.state() {
                State::Established => {
                    let irp = state.conns[ci].connect_irp;
                    state.conns[ci].connect_irp = 0;
                    state.conns[ci].connected = true;
                    nsprint!("[NETSTACK] TDI connect ESTABLISHED (conn {})\n", state.conns[ci].id);
                    complete(irp, STATUS_SUCCESS, 0);
                }
                State::Closed | State::TimeWait | State::Closing => {
                    let irp = state.conns[ci].connect_irp;
                    state.conns[ci].connect_irp = 0;
                    complete(irp, STATUS_CONNECTION_REFUSED, 0);
                }
                // smoltcp never gives up on a SYN by itself, and one parked in SYN-SENT
                // for a host that never answers ARP re-ARPs every second -- smoltcp
                // rate-limits ARP for the whole interface, so that starves every other
                // new destination (the DNS server, for one). Fail it the way Windows
                // does, after ~21s of SYN retries.
                State::SynSent
                    if crate::time::now().total_millis() - state.conns[ci].connect_ms
                        > CONNECT_TIMEOUT_MS =>
                {
                    s.abort();
                    let irp = state.conns[ci].connect_irp;
                    state.conns[ci].connect_irp = 0;
                    nsprint!("[NETSTACK] TDI connect timed out in SYN-SENT (conn {})\n", state.conns[ci].id);
                    complete(irp, STATUS_IO_TIMEOUT, 0);
                }
                _ => {}
            }
        }

        // Listen completion now lives in bridge_listen_backlog (the shadow-
        // listener backlog): a conn with a pended TDI_LISTEN has NO socket
        // handle until the backlog assigns one, so this per-handle pass never
        // sees it. (Kept here as a comment for archaeology: the old model
        // armed one socket per TDI_LISTEN and completed it on Established.)
        {
        }

        // Send drain: push pended TDI_SEND bytes as tx space frees; complete
        // each IRP only when its WHOLE buffer is queued (TDI semantics — see
        // Conn.send_q). A dead socket fails the remaining queue loudly. A tail goes first: it is older.
        push_tail(s, &mut state.conns[ci].tail);
        while state.conns[ci].tail.is_empty() && !state.conns[ci].send_q.is_empty() {
            use tcp::State;
            match s.state() {
                State::Established | State::CloseWait => {}
                _ => {
                    for (irp, _, _, _) in state.conns[ci].send_q.drain(..) {
                        complete(irp, STATUS_CONNECTION_RESET, 0);
                    }
                    break;
                }
            }
            let (irp, data, len, off) = state.conns[ci].send_q[0];
            let Some(n) = with_pending(irp, || {
                let remainder =
                    unsafe { core::slice::from_raw_parts((data + off) as *const u8, len - off) };
                if s.can_send() { s.send_slice(remainder).unwrap_or(0) } else { 0 }
            }) else {
                state.conns[ci].send_q.remove(0); // cancelled
                continue;
            };
            if off + n == len {
                state.conns[ci].send_q.remove(0);
                complete(irp, STATUS_SUCCESS, len);
            } else {
                state.conns[ci].send_q[0].3 = off + n;
                break; // tx buffer full — resume next pump iteration
            }
        }
        let c = &mut state.conns[ci];
        if c.ending && c.tail.is_empty() && c.send_q.is_empty() {
            c.ending = false;
            s.close();
        }

        // Receive delivery.
        if let Some((handler, context)) = ev_recv {
            // AFD model: upcall the registered TDI_EVENT_RECEIVE handler.
            indicate_receive(s, handler, context, conn_ctx);
        } else {
            // AFD's way: a waiting TDI_RECEIVE. (The event handler above has only the kernel
            // self-test as a user, which does not look for the end of the stream.)
            deliver_received(s, &mut state.conns[ci]);
        }
    }

    // Connectionless (UDP) datagram delivery on address objects.
    for ai in 0..state.addrs.len() {
        // Locally looped broadcasts first (they need no smoltcp socket behind the address).
        let a = &mut state.addrs[ai];
        if let Some((handler, context)) = a.ev_recv_dg {
            for (payload, ip, port) in a.local_dg.drain(..) {
                indicate_datagram(handler, context, &payload, ip, port);
            }
        } else {
            while !a.local_dg.is_empty() && !a.recv_dg.is_empty() {
                let (irp, buf, len, ret_info) = a.recv_dg.remove(0);
                let (payload, ip, port) = &a.local_dg[0];
                let n = payload.len().min(len);
                let copied = with_pending(irp, || unsafe {
                    core::ptr::copy_nonoverlapping(payload.as_ptr(), buf as *mut u8, n);
                    if ret_info != 0 {
                        fill_remote_address(ret_info, *ip, *port);
                    }
                });
                if copied.is_some() {
                    a.local_dg.remove(0);
                    complete(irp, STATUS_SUCCESS, n);
                }
            }
        }
        let Some(h) = state.addrs[ai].udp else { continue };
        let ev = state.addrs[ai].ev_recv_dg;
        let s = sockets.get_mut::<udp::Socket>(h);
        if let Some((handler, context)) = ev {
            deliver_datagrams_event(s, handler, context);
        } else {
            deliver_datagrams_irp(s, &mut state.addrs[ai].recv_dg);
        }
    }
}

/// Completes a connection's waiting receives: first with all that has arrived, then, when nothing
/// more can come, with 0 bytes if the peer has ended its stream and an error if the connection broke.
fn deliver_received(s: &mut tcp::Socket, c: &mut Conn) {
    use tcp::State;
    if matches!(
        s.state(),
        State::CloseWait | State::LastAck | State::Closing | State::TimeWait
    ) {
        c.ended = true;
    }
    if s.state() == State::TimeWait && s.can_recv() {
        // No pool: the next pass tries again.
        if let Some(mut rest) = buffer(s.recv_queue()) {
            let n = s.recv_slice(&mut rest).unwrap_or(0);
            rest.truncate(n);
            c.rest = rest;
        }
    }
    while !c.recv.is_empty() && (!c.rest.is_empty() || s.can_recv()) {
        let (irp, buf, len) = c.recv.remove(0);
        let got = with_pending(irp, || {
            let dst = unsafe { core::slice::from_raw_parts_mut(buf as *mut u8, len) };
            if c.rest.is_empty() {
                return s.recv_slice(dst).unwrap_or(0);
            }
            let n = len.min(c.rest.len());
            dst[..n].copy_from_slice(&c.rest[..n]);
            c.rest.drain(..n);
            n
        });
        // None: cancelled.
        if let Some(n) = got {
            complete(irp, STATUS_SUCCESS, n);
        }
    }
    if c.connected && c.rest.is_empty() && !s.may_recv() {
        // A FIN and a reset can arrive together, and only this shows the FIN then.
        c.ended |= matches!(s.recv(|_| (0, ())), Err(tcp::RecvError::Finished));
        let status = if c.ended {
            STATUS_SUCCESS
        } else if c.ended_here {
            STATUS_LOCAL_DISCONNECT
        } else {
            STATUS_CONNECTION_RESET
        };
        for (irp, _, _) in c.recv.drain(..) {
            complete(irp, status, 0);
        }
    }
}

/// This machine no longer has the address `ip`: the connections that use it end at once (smoltcp would reset
/// them itself, without saying why). As on Windows 11, a waiting receive gets WSAECONNABORTED, a later send
/// WSAECONNRESET, and a listening socket stays.
pub fn address_gone(sockets: &mut SocketSet<'static>, state: &mut TdiState, ip: [u8; 4]) {
    let ip = IpAddress::v4(ip[0], ip[1], ip[2], ip[3]);
    let mut end = |h: SocketHandle| {
        let s = sockets.get_mut::<tcp::Socket>(h);
        let uses = s.is_open() && s.local_endpoint().is_some_and(|e| e.addr == ip);
        if uses {
            s.abort();
        }
        uses
    };
    for c in state.conns.iter_mut() {
        c.ended_here |= c.handle.is_some_and(&mut end);
    }
    for lp in &state.listen_ports {
        for &h in lp.shadows.iter().chain(&lp.ready) {
            end(h);
        }
    }
    for c in &state.closing {
        end(c.socket);
    }
}

/// Lets closed connections finish: the peer still gets what was sent before the close.
fn finish_closing(sockets: &mut SocketSet<'static>, state: &mut TdiState) {
    use tcp::State;
    let now_ms = now().total_millis();
    let open = |sockets: &SocketSet<'static>, c: &Closing| {
        sockets.get::<tcp::Socket>(c.socket).state() != State::Closed
    };
    for _ in CLOSING_MAX..state.closing.iter().filter(|c| open(sockets, c)).count() {
        let Some(h) = state
            .closing
            .iter()
            .filter(|c| open(sockets, c))
            .min_by_key(|c| c.until_ms)
            .map(|c| c.socket)
        else {
            break;
        };
        sockets.get_mut::<tcp::Socket>(h).abort();
    }
    state.closing.retain_mut(|c| {
        let s = sockets.get_mut::<tcp::Socket>(c.socket);
        if s.can_recv() {
            if s.state() == State::FinWait2 {
                // The peer has all our data and goes on sending: tell it that nobody reads.
                s.abort();
            } else {
                let _ = s.recv(|b| (b.len(), ()));
            }
        }
        if !c.tail.is_empty() {
            push_tail(s, &mut c.tail);
            if c.tail.is_empty() {
                s.close();
            }
        }
        let unsent = s.send_queue() + c.tail.len();
        if unsent < c.unsent {
            c.unsent = unsent;
            c.until_ms = now_ms + closing_ms(c.unsent);
        }
        if c.reset && c.unsent == 0 {
            s.abort();
        }
        if matches!(s.state(), State::Closed | State::TimeWait) {
            c.until_ms = c.until_ms.min(now_ms + LAST_PACKET_MS);
        }
        let over = now_ms >= c.until_ms;
        let done = match s.state() {
            // smoltcp drops the endpoint once the reset has left.
            State::Closed => over || s.remote_endpoint().is_none(),
            State::TimeWait => over,
            _ => {
                if over {
                    s.abort();
                }
                false
            }
        };
        if done {
            sockets.remove(c.socket);
        }
        !done
    });
}

/// Upcall AFD's TDI_EVENT_RECEIVE handler for all currently-available stream data
/// on `s`. The handler returns how many bytes it took (BytesTaken); we consume
/// exactly that from the socket. If it takes nothing (STATUS_DATA_NOT_ACCEPTED)
/// we stop and re-indicate next poll. A returned receive IRP is completed with
/// whatever the handler didn't take inline.
fn indicate_receive(s: &mut tcp::Socket, handler: usize, context: usize, conn_ctx: usize) {
    use crate::tdi::{PtdiIndReceive, TDI_RECEIVE_ENTIRE_MESSAGE, TDI_RECEIVE_NORMAL};
    loop {
        if !s.can_recv() {
            break;
        }
        // recv() hands us a contiguous slice of the receive ring; we return how many
        // bytes to consume (and surface that count as the call's result).
        let consumed = s
            .recv(|buf: &mut [u8]| {
                if buf.is_empty() {
                    return (0usize, 0usize);
                }
                let len = buf.len() as u32;
                let mut taken: u32 = 0;
                let mut irp_out: PIRP = core::ptr::null_mut();
                let f: PtdiIndReceive = unsafe { core::mem::transmute(handler) };
                crate::watch::phase(crate::watch::Phase::IndicateReceive, handler);
                let st = unsafe {
                    // AFD receive indications run at DISPATCH_LEVEL.
                    let _irql = IrqlGuard::raise_to_dpc();
                    f(
                        context as *mut _,
                        conn_ctx as *mut _,
                        TDI_RECEIVE_NORMAL | TDI_RECEIVE_ENTIRE_MESSAGE,
                        len,
                        len,
                        &mut taken,
                        buf.as_ptr() as *mut _,
                        &mut irp_out,
                    )
                };
                let mut consumed = (taken as usize).min(buf.len());
                if !irp_out.is_null() {
                    // AFD posted an IRP for the remainder — fill its MDL.
                    let extra = unsafe { complete_indication_irp(irp_out, &buf[consumed..]) };
                    consumed += extra;
                }
                let _ = st;
                (consumed, consumed)
            })
            .unwrap_or(0);
        if consumed == 0 {
            break;
        }
    }
}

/// Complete a TDI receive IRP returned from an event indication by copying the
/// remaining indicated data into its MDL. Returns the number of bytes delivered.
unsafe fn complete_indication_irp(irp: PIRP, data: &[u8]) -> usize {
    let mdl = (*irp).MdlAddress;
    let mut n = 0usize;
    if !mdl.is_null() {
        let va = ntkrnl_sys::inline::mm::MmGetSystemAddressForMdlSafe(mdl, 16);
        if !va.is_null() {
            let cap = (*(mdl as *const ntkrnl_sys::ddk::_MDL)).ByteCount as usize;
            n = data.len().min(cap);
            core::ptr::copy_nonoverlapping(data.as_ptr(), va as *mut u8, n);
        }
    }
    complete_unregistered(irp as usize, STATUS_SUCCESS, n);
    n
}
