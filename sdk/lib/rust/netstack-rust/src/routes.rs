//! The IPv4 routes of each adapter: the lease's default route and those that programs set.
//!
//! The dispatch thread changes the table and answers at once; the poll worker, which alone owns the
//! smoltcp interfaces, copies a changed table into its interface (`install`). The stack's sockets live
//! on the primary adapter, so only that adapter's routes steer connections.
//!
//! Addresses are network-order `in_addr` ULONGs, as in netcfg.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

use ntkrnl_sys::ddk::NTSTATUS;
use ntkrnl_sys::guards::SpinLockGuard;
use ntkrnl_sys::ke::KSPIN_LOCK;
use smoltcp::iface::{Interface, Route as StackRoute};
use smoltcp::wire::{IpAddress, IpCidr};

use crate::netcfg::ADAPTER_SLOTS;

/// As many as smoltcp's table takes (its feature `iface-max-route-count-16`).
pub const PER_ADAPTER: usize = 16;

const STATUS_INVALID_PARAMETER: NTSTATUS = 0xC000_000Du32 as NTSTATUS;
const STATUS_OBJECT_NAME_COLLISION: NTSTATUS = 0xC000_0035u32 as NTSTATUS;
const STATUS_INSUFFICIENT_RESOURCES: NTSTATUS = 0xC000_009Au32 as NTSTATUS;
const STATUS_NOT_FOUND: NTSTATUS = 0xC000_0225u32 as NTSTATUS;

#[derive(Clone, Copy)]
pub struct Route {
    pub dest: u32,
    pub mask: u32,
    pub gateway: u32,
    pub metric: u32,
    pub proto: u32,
    /// Came with the DHCP lease and goes with it.
    pub leased: bool,
}

impl Route {
    fn is(&self, dest: u32, mask: u32, gateway: u32) -> bool {
        (self.dest, self.mask, self.gateway) == (dest, mask, gateway)
    }
}

/// The prefix length of a network-order mask; None if the mask has a hole.
pub fn prefix_len(mask: u32) -> Option<u8> {
    let bits = u32::from_be(mask);
    (bits.leading_ones() + bits.trailing_zeros() == 32).then_some(bits.leading_ones() as u8)
}

type Table = [Option<Route>; PER_ADAPTER];

struct Shared {
    lock: UnsafeCell<KSPIN_LOCK>,
    tables: UnsafeCell<[Table; ADAPTER_SLOTS]>,
    changed: [AtomicBool; ADAPTER_SLOTS],
}
// SAFETY: `tables` is only touched under `lock` (see `with`).
unsafe impl Sync for Shared {}

static SHARED: Shared = Shared {
    lock: UnsafeCell::new(0),
    tables: UnsafeCell::new([[None; PER_ADAPTER]; ADAPTER_SLOTS]),
    changed: [const { AtomicBool::new(false) }; ADAPTER_SLOTS],
};

fn with<R>(slot: usize, body: impl FnOnce(&mut Table) -> R) -> R {
    // SAFETY: the lock makes this the only reference to the tables; no caller nests.
    unsafe {
        let _lock = SpinLockGuard::acquire(SHARED.lock.get());
        body(&mut (*SHARED.tables.get())[slot])
    }
}

fn change<R>(
    slot: usize,
    body: impl FnOnce(&mut Table) -> Result<R, NTSTATUS>,
) -> Result<R, NTSTATUS> {
    let done = with(slot, body)?;
    SHARED.changed[slot].store(true, Ordering::Release);
    Ok(done)
}

fn insert(table: &mut Table, route: Route) -> Result<(), NTSTATUS> {
    let free = table
        .iter_mut()
        .find(|r| r.is_none())
        .ok_or(STATUS_INSUFFICIENT_RESOURCES)?;
    *free = Some(route);
    Ok(())
}

/// Adds a route. The errors are those that iphlpapi turns into Windows 11's.
pub fn add(slot: usize, route: Route) -> Result<(), NTSTATUS> {
    if route.dest & !route.mask != 0 {
        return Err(STATUS_INVALID_PARAMETER);
    }
    change(slot, |table| {
        if table
            .iter()
            .flatten()
            .any(|r| r.is(route.dest, route.mask, route.gateway))
        {
            return Err(STATUS_OBJECT_NAME_COLLISION);
        }
        insert(table, route)
    })
}

/// Gives a route that is there another metric.
pub fn set_metric(
    slot: usize,
    dest: u32,
    mask: u32,
    gateway: u32,
    metric: u32,
) -> Result<(), NTSTATUS> {
    change(slot, |table| {
        let found = table
            .iter_mut()
            .flatten()
            .find(|r| r.is(dest, mask, gateway));
        found.ok_or(STATUS_NOT_FOUND)?.metric = metric;
        Ok(())
    })
}

/// Removes a route, whatever its metric.
pub fn remove(slot: usize, dest: u32, mask: u32, gateway: u32) -> Result<(), NTSTATUS> {
    change(slot, |table| {
        let found = table
            .iter_mut()
            .find(|r| r.is_some_and(|r| r.is(dest, mask, gateway)));
        *found.ok_or(STATUS_NOT_FOUND)? = None;
        Ok(())
    })
}

/// The adapter has a new lease with this gateway (network order), or none (0): the last lease's default
/// route goes, and the new one's comes. Routes that programs set stay.
pub fn set_lease(slot: usize, gateway: u32) {
    let _ = change(slot, |table| {
        for entry in table.iter_mut() {
            if entry.is_some_and(|r| r.leased) {
                *entry = None;
            }
        }
        if gateway == 0 || table.iter().flatten().any(|r| r.is(0, 0, gateway)) {
            return Ok(());
        }
        let route = Route {
            dest: 0,
            mask: 0,
            gateway,
            metric: metric_of(slot),
            proto: 3,
            leased: true,
        };
        // A lease must not fail for a table full of a program's routes.
        if insert(table, route).is_err() {
            table[PER_ADAPTER - 1] = Some(route);
        }
        Ok(())
    });
}

/// An adapter's own metric, the lowest that a route over it may have: the primary one goes first.
pub fn metric_of(slot: usize) -> u32 {
    if slot == crate::netcfg::primary() {
        1
    } else {
        2
    }
}

/// The primary adapter is now `slot`: the leases' routes get their adapters' new metrics.
pub fn primary_is(slot: usize) {
    for i in 0..ADAPTER_SLOTS {
        let metric = if i == slot { 1 } else { 2 };
        let _ = change(i, |table| {
            table
                .iter_mut()
                .flatten()
                .filter(|r| r.leased)
                .for_each(|r| r.metric = metric);
            Ok(())
        });
    }
}

/// A copy of the adapter's routes.
pub fn of(slot: usize) -> Table {
    with(slot, |table| *table)
}

pub fn count(slot: usize) -> usize {
    of(slot).iter().flatten().count()
}

/// The poll worker: puts the adapter's routes into its interface, if they have changed.
pub fn install(slot: usize, iface: &mut Interface) {
    if !SHARED.changed[slot].swap(false, Ordering::AcqRel) {
        return;
    }
    let mut table = of(slot);
    // Of two routes to the same network smoltcp takes the later one, which must be the cheaper.
    table.sort_unstable_by_key(|r| core::cmp::Reverse(r.map_or(0, |r| r.metric)));
    iface.routes_mut().update(|routes| {
        routes.clear();
        for r in table.iter().flatten() {
            let [a, b, c, d] = r.dest.to_ne_bytes();
            let [e, f, g, h] = r.gateway.to_ne_bytes();
            let _ = routes.push(StackRoute {
                cidr: IpCidr::new(IpAddress::v4(a, b, c, d), prefix_len(r.mask).unwrap_or(32)),
                via_router: IpAddress::v4(e, f, g, h),
                preferred_until: None,
                expires_at: None,
            });
        }
    });
}
