//! Process mitigation policies: the dynamic-code policy (ACG), which Chrome's sandbox turns on
//! for its own browser process (ProhibitDynamicCode + AllowThreadOptOut, so V8's JIT thread
//! can opt back out), and strict handle checks, which its sandboxed children turn on. Every
//! other policy is accepted LOUDLY marked not enforced (a debug-port line and a per-process
//! bit), per the sandbox contract's bring-up phase; a query reports it off.
//!
//! Not in the C: ReactOS has no ProcessMitigationPolicy class. The layout is Windows':
//! PROCESS_MITIGATION_POLICY_INFORMATION { PROCESS_MITIGATION_POLICY Policy; ULONG Flags },
//! classes ProcessMitigationPolicy (52) and ThreadDynamicCodePolicyInfo (42).
//!
//! Enforcement (ARM3 virtual.rs / section.rs, through `PsVibeDynamicCodeBlocked`): while a
//! process has ProhibitDynamicCode on, its own threads (except one that opted out) may not
//! allocate executable memory, add execute to non-image memory, or map a non-image section
//! executable. As on Windows, ACG restricts a process only on its own address space.
//! Divergence: Windows relocates images in the kernel; our ntdll loader relocates in user
//! mode by making image pages writable for a moment, so re-protecting IMAGE pages is
//! allowed. No new executable memory can appear either way.

use ntkrnl_sys::base::STATUS_SUCCESS;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::probe::*;
use ntkrnl_sys::ps::PsGetCurrentProcess;

extern "C" {
    static PsProcessType: POBJECT_TYPE;
    static PsThreadType: POBJECT_TYPE;
}

pub const PROCESS_MITIGATION_POLICY_CLASS: u32 = 52; // ProcessMitigationPolicy
pub const THREAD_DYNAMIC_CODE_POLICY_CLASS: u32 = 42; // ThreadDynamicCodePolicyInfo
const PROCESS_DYNAMIC_CODE_POLICY: i32 = 2;
const PROCESS_STRICT_HANDLE_CHECK_POLICY: i32 = 3;
// PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY flags: RaiseExceptionOnInvalidHandleReference,
// HandleExceptionsPermanentlyEnabled. Enforced by ob-rust (ObReferenceObjectByHandle, NtClose)
// through `PsVibeStrictHandleChecks`: a user-mode reference to a handle that is not in the
// process's table raises STATUS_INVALID_HANDLE in the process, as on Windows. Chrome's
// sandboxed children turn it on for themselves and CHECK the call (sandbox quest, step 7).
const RAISE_ON_INVALID_HANDLE: u32 = 0x1;
const HANDLE_EXCEPTIONS_PERMANENT: u32 = 0x2;
const STRICT_HANDLE_KNOWN: u32 = RAISE_ON_INVALID_HANDLE | HANDLE_EXCEPTIONS_PERMANENT;

// PROCESS_MITIGATION_DYNAMIC_CODE_POLICY flags.
const PROHIBIT_DYNAMIC_CODE: u32 = 0x1;
const ALLOW_THREAD_OPT_OUT: u32 = 0x2;
const ALLOW_REMOTE_DOWNGRADE: u32 = 0x4;
// AuditProhibitDynamicCode (0x8) would need an audit log instead of a refusal: not offered.
const KNOWN: u32 = PROHIBIT_DYNAMIC_CODE | ALLOW_THREAD_OPT_OUT | ALLOW_REMOTE_DOWNGRADE;

/// THREAD_DYNAMIC_CODE_ALLOW: this thread may generate code despite the process policy.
/// Kept in a bit of ETHREAD.SameThreadPassiveFlags no other code uses (bits 0-5 are taken),
/// which only the thread itself writes, at passive level: the opt-out is same-thread only.
const ETHREAD_DYNAMIC_CODE_OPT_OUT: u32 = 0x8000_0000;

const STATUS_DYNAMIC_CODE_BLOCKED: NTSTATUS = 0xC000_0604_u32 as NTSTATUS;

#[repr(C)]
#[derive(Copy, Clone)]
struct PolicyInformation {
    policy: i32,
    flags: u32,
}

/// The policy lives in the two spare bits of EPROCESS.Flags (Spare1/Spare2, bits 30-31 of the
/// pre-Longhorn layout every arch builds: ndk pstypes.h), the word the kernel already updates
/// with interlocked ops. Only what MM enforces is stored; AllowRemoteDowngrade is accepted
/// (it grants a capability vibeos does not offer) but not stored, so a query does not echo
/// it back, unlike Windows.
const EPROCESS_FLAG_PROHIBIT_DYNAMIC_CODE: u32 = 1 << 30;
const EPROCESS_FLAG_DYNAMIC_CODE_OPT_OUT: u32 = 1 << 31;

#[inline]
unsafe fn process_flags(process: *mut _EPROCESS) -> *mut u32 {
    core::ptr::addr_of_mut!((*process).__bindgen_anon_2.Flags)
}

/// The dynamic-code policy flags (PROHIBIT_DYNAMIC_CODE | ALLOW_THREAD_OPT_OUT) of `process`.
#[inline]
unsafe fn dynamic_code_flags(process: *mut _EPROCESS) -> u32 {
    let f = core::ptr::read_volatile(process_flags(process));
    (if f & EPROCESS_FLAG_PROHIBIT_DYNAMIC_CODE != 0 { PROHIBIT_DYNAMIC_CODE } else { 0 })
        | (if f & EPROCESS_FLAG_DYNAMIC_CODE_OPT_OUT != 0 { ALLOW_THREAD_OPT_OUT } else { 0 })
}

/// Policies beyond ACG live in EPROCESS.Spare0[0] (unused by every arch's C and Rust; zeroed
/// at process creation), the strict-handle-check flags in its low bits. Only the process
/// itself sets them, and a set only ever adds bits.
#[inline]
unsafe fn vibe_mitigation_word(process: *mut _EPROCESS) -> *mut usize {
    core::ptr::addr_of_mut!((*process).Spare0) as *mut usize
}

#[inline]
unsafe fn strict_handle_flags(process: *mut _EPROCESS) -> u32 {
    (core::ptr::read_volatile(vibe_mitigation_word(process)) as u32) & STRICT_HANDLE_KNOWN
}

/// Does `process` raise on a reference to an invalid handle (strict handle checks)?
#[no_mangle]
pub unsafe extern "C" fn PsVibeStrictHandleChecks(process: PVOID) -> u8 {
    (!process.is_null() && strict_handle_flags(process as *mut _EPROCESS) & RAISE_ON_INVALID_HANDLE != 0) as u8
}

#[inline]
unsafe fn thread_flags(thread: *mut _ETHREAD) -> *mut u32 {
    core::ptr::addr_of_mut!((*thread).__bindgen_anon_8.SameThreadPassiveFlags)
}

/// Is dynamic code forbidden for a change the CURRENT thread makes to `process`'s memory?
/// Called by ARM3 for allocations, protection changes and section views that ask for execute.
#[no_mangle]
pub unsafe extern "C" fn PsVibeDynamicCodeBlocked(process: PVOID) -> u8 {
    let current = PsGetCurrentProcess() as *mut _EPROCESS;
    if process as *mut _EPROCESS != current {
        return 0;
    }
    let word = dynamic_code_flags(current);
    if word & PROHIBIT_DYNAMIC_CODE == 0 {
        return 0;
    }
    let thread = PsGetCurrentThread() as *mut _ETHREAD;
    if word & ALLOW_THREAD_OPT_OUT != 0
        && core::ptr::read_volatile(thread_flags(thread)) & ETHREAD_DYNAMIC_CODE_OPT_OUT != 0
    {
        return 0;
    }
    1
}

unsafe fn reference_process(handle: HANDLE, access: ACCESS_MASK, mode: KPROCESSOR_MODE) -> Result<kernel_safety::ObRef<_EPROCESS>, NTSTATUS> {
    let mut process: PVOID = core::ptr::null_mut();
    let status = ObReferenceObjectByHandle(handle, access, PsProcessType, mode, &mut process, core::ptr::null_mut());
    if status < 0 {
        Err(status)
    } else {
        // SAFETY: pass on exactly the count returned by the successful lookup.
        crate::HANDLE_REFS.adopt(process as *mut _EPROCESS)
            .ok_or(ntkrnl_sys::constants::STATUS_UNSUCCESSFUL)
    }
}

/// NtSetInformationProcess(ProcessMitigationPolicy). Only the current process may set its
/// own policy (SetProcessMitigationPolicy has no process handle), and once ProhibitDynamicCode
/// is on it stays on.
pub unsafe fn set_process_mitigation(handle: HANDLE, buffer: PVOID, length: ULONG, mode: KPROCESSOR_MODE) -> NTSTATUS {
    if length as usize != core::mem::size_of::<PolicyInformation>() {
        return STATUS_INFO_LENGTH_MISMATCH;
    }
    let info = match probe_read_user::<PolicyInformation>(buffer as *const PolicyInformation, mode) {
        Ok(v) => v,
        Err(s) => return s,
    };
    let process = match reference_process(handle, PROCESS_SET_INFORMATION, mode) {
        Ok(p) => p,
        Err(s) => return s,
    };
    let status = if process.as_ptr() != PsGetCurrentProcess() as *mut _EPROCESS {
        STATUS_INVALID_PARAMETER
    } else if info.policy == PROCESS_STRICT_HANDLE_CHECK_POLICY {
        let old = strict_handle_flags(process.as_ptr());
        if info.flags & !STRICT_HANDLE_KNOWN != 0 {
            STATUS_NOT_SUPPORTED
        } else if old & !info.flags != 0 {
            STATUS_ACCESS_DENIED // a mitigation, once on, stays on
        } else {
            let atomic = &*(vibe_mitigation_word(process.as_ptr()) as *const core::sync::atomic::AtomicUsize);
            atomic.fetch_or(info.flags as usize, core::sync::atomic::Ordering::SeqCst);
            STATUS_SUCCESS
        }
    } else if info.policy != PROCESS_DYNAMIC_CODE_POLICY {
        // Every other policy is a restriction nothing here enforces yet. Per the sandbox
        // contract (modern-windows-compat-roadmap.md, "The sandbox"), bring-up ACCEPTS it,
        // loudly marked not enforced: a debug-port line, and a per-process bit (bits 8+ of
        // the mitigation word, one per policy number) so the state can be inspected. A query
        // still reports the policy off, because it is. Chrome's sandboxed children turn on
        // the signature policy and others and CHECK each call (sandbox quest, step 8).
        if info.flags != 0 && (1..32).contains(&info.policy) && info.policy != 5 {
            let bit = 1usize << (8 + info.policy as usize);
            let atomic = &*(vibe_mitigation_word(process.as_ptr()) as *const core::sync::atomic::AtomicUsize);
            atomic.fetch_or(bit, core::sync::atomic::Ordering::SeqCst);
            let name = core::ptr::addr_of!((*process.as_ptr()).ImageFileName) as *const u8;
            dbgprint_rust::dbg_print!(
                b"[PS] %.16s: mitigation policy %d flags 0x%x accepted, NOT ENFORCED\n\0",
                name,
                info.policy,
                info.flags
            );
            STATUS_SUCCESS
        } else if info.flags == 0 {
            STATUS_SUCCESS
        } else {
            STATUS_NOT_SUPPORTED
        }
    } else if info.flags & !KNOWN != 0 {
        STATUS_NOT_SUPPORTED
    } else {
        let old = dynamic_code_flags(process.as_ptr());
        if old & PROHIBIT_DYNAMIC_CODE != 0 && info.flags & PROHIBIT_DYNAMIC_CODE == 0 {
            STATUS_ACCESS_DENIED // a process cannot lift ACG from itself
        } else {
            let bits = (if info.flags & PROHIBIT_DYNAMIC_CODE != 0 { EPROCESS_FLAG_PROHIBIT_DYNAMIC_CODE } else { 0 })
                | (if info.flags & ALLOW_THREAD_OPT_OUT != 0 { EPROCESS_FLAG_DYNAMIC_CODE_OPT_OUT } else { 0 });
            let atomic = &*(process_flags(process.as_ptr()) as *const core::sync::atomic::AtomicU32);
            atomic.fetch_or(bits, core::sync::atomic::Ordering::SeqCst);
            STATUS_SUCCESS
        }
    };
    drop(process);
    status
}

/// NtQueryInformationProcess(ProcessMitigationPolicy): the caller names the policy in the
/// buffer; the dynamic-code policy reports its flags, every other policy reports none on.
pub unsafe fn query_process_mitigation(handle: HANDLE, buffer: PVOID, length: ULONG, ret: PULONG, mode: KPROCESSOR_MODE) -> NTSTATUS {
    if length as usize != core::mem::size_of::<PolicyInformation>() {
        return STATUS_INFO_LENGTH_MISMATCH;
    }
    let mut info = match probe_read_user::<PolicyInformation>(buffer as *const PolicyInformation, mode) {
        Ok(v) => v,
        Err(s) => return s,
    };
    let process = match reference_process(handle, PROCESS_QUERY_LIMITED_INFORMATION, mode) {
        Ok(p) => p,
        Err(s) => return s,
    };
    info.flags = match info.policy {
        PROCESS_DYNAMIC_CODE_POLICY => dynamic_code_flags(process.as_ptr()),
        PROCESS_STRICT_HANDLE_CHECK_POLICY => strict_handle_flags(process.as_ptr()),
        _ => 0,
    };
    drop(process);
    if let Err(s) = probe_write_user::<PolicyInformation>(buffer as *mut PolicyInformation, info, mode) {
        return s;
    }
    if !ret.is_null() {
        if let Err(s) = probe_write_user::<ULONG>(ret, length, mode) {
            return s;
        }
    }
    STATUS_SUCCESS
}

/// NtSetInformationThread(ThreadDynamicCodePolicyInfo): a ULONG, 1 = this thread may generate
/// code. Same-thread only, and only when the process policy allows thread opt-out.
pub unsafe fn set_thread_dynamic_code(handle: HANDLE, buffer: PVOID, length: ULONG, mode: KPROCESSOR_MODE) -> NTSTATUS {
    if length as usize != core::mem::size_of::<ULONG>() {
        return STATUS_INFO_LENGTH_MISMATCH;
    }
    let value = match probe_read_user::<ULONG>(buffer as *const ULONG, mode) {
        Ok(v) => v,
        Err(s) => return s,
    };
    let mut thread: PVOID = core::ptr::null_mut();
    let status = ObReferenceObjectByHandle(handle, THREAD_SET_INFORMATION, PsThreadType, mode, &mut thread, core::ptr::null_mut());
    if status < 0 {
        return status;
    }
    // SAFETY: the successful handle lookup transferred one reference.
    let Some(thread) = crate::HANDLE_REFS.adopt(thread) else {
        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
    };
    let current = PsGetCurrentThread() as *mut _ETHREAD;
    let status = if thread.as_ptr() as *mut _ETHREAD != current {
        STATUS_INVALID_PARAMETER
    } else if value > 1 {
        STATUS_INVALID_PARAMETER
    } else if dynamic_code_flags(PsGetCurrentProcess() as *mut _EPROCESS) & ALLOW_THREAD_OPT_OUT == 0 {
        STATUS_ACCESS_DENIED
    } else {
        let flags = thread_flags(current);
        let v = core::ptr::read_volatile(flags);
        core::ptr::write_volatile(
            flags,
            if value != 0 { v | ETHREAD_DYNAMIC_CODE_OPT_OUT } else { v & !ETHREAD_DYNAMIC_CODE_OPT_OUT },
        );
        STATUS_SUCCESS
    };
    drop(thread);
    status
}
