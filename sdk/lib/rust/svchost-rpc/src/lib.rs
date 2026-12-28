//! The RPC server that the services of one svchost process share.
//!
//! rpcrt4 has one listening state per process. svchost counts the services that use it: it starts
//! listening for the first and stops after the last. So a service must not call `RpcServerListen` or
//! `RpcMgmtStopServerListening` itself: the one starts a server that svchost doesn't count, the other
//! cuts off every other service in the process.
#![no_std]

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

pub const STATUS_SUCCESS: i32 = 0;
pub const STATUS_NOT_SUPPORTED: i32 = 0xC000_00BB_u32 as i32;

/// The start of svchost's `SVCHOST_GLOBAL_DATA` (sdk/include/reactos/svc.h), as far as it is used here.
#[repr(C)]
pub struct Globals {
    sids: [*mut c_void; 18],
    start: unsafe extern "system" fn(name: *const u16, interface: *mut c_void) -> i32,
    stop: unsafe extern "system" fn(interface: *mut c_void) -> i32,
}

/// One service's use of the shared server.
pub struct SvchostRpc {
    pipe: &'static [u16],
    globals: AtomicPtr<Globals>,
    started: AtomicBool,
}

impl SvchostRpc {
    /// `pipe` is the pipe's name without `\pipe\`, ending with a 0.
    pub const fn new(pipe: &'static [u16]) -> Self {
        assert!(!pipe.is_empty() && pipe[pipe.len() - 1] == 0);
        Self { pipe, globals: AtomicPtr::new(core::ptr::null_mut()), started: AtomicBool::new(false) }
    }

    /// For the DLL's `SvchostPushServiceGlobals`, which svchost calls before `ServiceMain`.
    ///
    /// # Safety
    /// `globals` is svchost's table and lives as long as the process.
    pub unsafe fn push(&self, globals: *mut c_void) {
        self.globals.store(globals.cast(), Ordering::Release);
    }

    /// Registers `interface` on the service's pipe. Nothing to do if it is registered.
    /// `STATUS_NOT_SUPPORTED` in a host that has no shared server.
    ///
    /// # Safety
    /// `interface` is a server interface handle from MIDL.
    pub unsafe fn start(&self, interface: *mut c_void) -> i32 {
        let globals = self.globals.load(Ordering::Acquire);
        if globals.is_null() {
            return STATUS_NOT_SUPPORTED;
        }
        if self.started.swap(true, Ordering::AcqRel) {
            return STATUS_SUCCESS;
        }
        let status = ((*globals).start)(self.pipe.as_ptr(), interface);
        if status != STATUS_SUCCESS {
            self.started.store(false, Ordering::Release);
        }
        status
    }

    /// Unregisters `interface` once its running calls are done; the other services go on. Does nothing
    /// if it isn't registered: svchost counts every call, so stopping a paused service must not count twice.
    ///
    /// # Safety
    /// `interface` is the one given to [`start`](Self::start).
    pub unsafe fn stop(&self, interface: *mut c_void) -> i32 {
        if !self.started.swap(false, Ordering::AcqRel) {
            return STATUS_SUCCESS;
        }
        ((*self.globals.load(Ordering::Acquire)).stop)(interface)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicI32;

    // The interface handle points to the test's counter: +1 for each start, -1 for each stop.
    unsafe extern "system" fn start(name: *const u16, interface: *mut c_void) -> i32 {
        if *name == 0 {
            return -1;
        }
        (*interface.cast::<AtomicI32>()).fetch_add(1, Ordering::Relaxed);
        STATUS_SUCCESS
    }
    unsafe extern "system" fn stop(interface: *mut c_void) -> i32 {
        (*interface.cast::<AtomicI32>()).fetch_sub(1, Ordering::Relaxed);
        STATUS_SUCCESS
    }

    #[test]
    fn a_service_counts_once() {
        let mut table = Globals { sids: [core::ptr::null_mut(); 18], start, stop };
        let globals = core::ptr::addr_of_mut!(table).cast();
        let count = AtomicI32::new(0);
        let interface = core::ptr::addr_of!(count).cast_mut().cast::<c_void>();
        let now = || count.load(Ordering::Relaxed);
        let service = SvchostRpc::new(&['a' as u16, 0]);
        unsafe {
            assert_eq!(service.start(interface), STATUS_NOT_SUPPORTED);
            assert_eq!(service.stop(interface), STATUS_SUCCESS);
            service.push(globals);
            for _ in 0..2 {
                assert_eq!(service.start(interface), STATUS_SUCCESS);
                assert_eq!(now(), 1);
            }
            // Pause, then stop.
            for _ in 0..2 {
                service.stop(interface);
                assert_eq!(now(), 0);
            }
            service.start(interface);
            assert_eq!(now(), 1);

            // A failed start leaves nothing to stop.
            let refused = SvchostRpc::new(&[0]);
            refused.push(globals);
            assert_eq!(refused.start(interface), -1);
            refused.stop(interface);
            assert_eq!(now(), 1);
        }
    }
}
