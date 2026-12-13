use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(mscms) is a macro that defines the debug channel static; it is not emitted here.

pub static mut mscms_handle_cs_debug: CRITICAL_SECTION_DEBUG = CRITICAL_SECTION_DEBUG {
    Type: 0,
    CreatorBackTraceIndex: 0,
    CriticalSection: unsafe { core::ptr::addr_of_mut!(mscms_handle_cs) },
    ProcessLocksList: _LIST_ENTRY {
        Flink: unsafe { core::ptr::addr_of_mut!(mscms_handle_cs_debug.ProcessLocksList) as *mut _LIST_ENTRY },
        Blink: unsafe { core::ptr::addr_of_mut!(mscms_handle_cs_debug.ProcessLocksList) as *mut _LIST_ENTRY },
    },
    EntryCount: 0,
    ContentionCount: 0,
    // __FILE__ ": mscms_handle_cs" ("handle.c: mscms_handle_cs"): pointer-to-integer casts are not
    // const-evaluable in a static initializer, so the debug string slot is left as 0.
    Spare: [0, 0],
};

pub static mut mscms_handle_cs: CRITICAL_SECTION = CRITICAL_SECTION {
    DebugInfo: unsafe { core::ptr::addr_of_mut!(mscms_handle_cs_debug) },
    LockCount: -1,
    RecursionCount: 0,
    OwningThread: core::ptr::null_mut(),
    LockSemaphore: core::ptr::null_mut(),
    SpinCount: 0,
};

pub static mut profiletable: *mut profile = core::ptr::null_mut();
pub static mut transformtable: *mut transform = core::ptr::null_mut();

pub static mut num_profile_handles: u32 = 0;
pub static mut num_transform_handles: u32 = 0;
