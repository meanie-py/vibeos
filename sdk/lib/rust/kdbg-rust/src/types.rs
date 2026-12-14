//! kdbg-private types — translated from ntoskrnl/kdbg/kdb.h.
//!
//! These types are local to the kernel debugger subsystem and are not
//! exported via ntkrnl-sys.

use ntkrnl_sys::base::*;
use ntkrnl_sys::ddk::{CONTEXT, PEPROCESS};

pub type KDB_KTRAP_FRAME = CONTEXT;
pub type PKDB_KTRAP_FRAME = *mut CONTEXT;

// C's enum, so `int` (scan_foreign_enum burn-down): as a Rust enum any value it does
// not list is UB for every reader, and rustc deletes the default/range checks.
pub type KDB_BREAKPOINT_TYPE = i32;
pub const KdbBreakPointNone: KDB_BREAKPOINT_TYPE = 0;
pub const KdbBreakPointSoftware: KDB_BREAKPOINT_TYPE = 1;
pub const KdbBreakPointHardware: KDB_BREAKPOINT_TYPE = 2;
pub const KdbBreakPointTemporary: KDB_BREAKPOINT_TYPE = 3;

// C's enum, so `int` (scan_foreign_enum burn-down): as a Rust enum any value it does
// not list is UB for every reader, and rustc deletes the default/range checks.
pub type KDB_ACCESS_TYPE = i32;
pub const KdbAccessRead: KDB_ACCESS_TYPE = 0;
pub const KdbAccessWrite: KDB_ACCESS_TYPE = 1;
pub const KdbAccessReadWrite: KDB_ACCESS_TYPE = 2;
pub const KdbAccessExec: KDB_ACCESS_TYPE = 3;

/// Hardware breakpoint sub-fields. C uses bitfields; we use full bytes
/// since this struct is internal to ntoskrnl and never marshalled.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KDB_BREAKPOINT_HW {
    pub DebugReg: UCHAR,
    pub Size: UCHAR,
    pub AccessType: KDB_ACCESS_TYPE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union KDB_BREAKPOINT_DATA {
    pub SavedInstruction: UCHAR,
    pub Hw: KDB_BREAKPOINT_HW,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct KDB_BREAKPOINT {
    pub Type: KDB_BREAKPOINT_TYPE,
    pub Enabled: BOOLEAN,
    pub Address: ULONG_PTR,
    pub Global: BOOLEAN,
    pub Process: PEPROCESS,
    pub ConditionExpression: PCHAR,
    pub Condition: PVOID,
    pub Data: KDB_BREAKPOINT_DATA,
}
pub type PKDB_BREAKPOINT = *mut KDB_BREAKPOINT;

// C's enum, so `int` (scan_foreign_enum burn-down): as a Rust enum any value it does
// not list is UB for every reader, and rustc deletes the default/range checks.
pub type KDB_ENTER_CONDITION = i32;
pub const KdbDoNotEnter: KDB_ENTER_CONDITION = 0;
pub const KdbEnterAlways: KDB_ENTER_CONDITION = 1;
pub const KdbEnterFromKmode: KDB_ENTER_CONDITION = 2;
pub const KdbEnterFromUmode: KDB_ENTER_CONDITION = 3;

#[repr(C)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum KD_CONTINUE_TYPE {
    kdContinue = 0,
    kdDoNotHandleException = 1,
    kdHandleException = 2,
}
pub use KD_CONTINUE_TYPE::*;
