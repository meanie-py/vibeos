use ntkrnl_sys::token::{with_token, BelowDispatch};
use ntkrnl_sys::ddk::*;
// ke globals across the crate boundary as link symbols (#[no_mangle] in
// ntoskrnl-rust ke/*). crate-split Phase 1b.
extern "C" {
    static mut KeMaximumIncrement: ntkrnl_sys::base::ULONG;
    static mut KeActiveProcessors: ntkrnl_sys::ddk::KAFFINITY;
}
use ntkrnl_sys::base::{STATUS_SUCCESS, STATUS_NOT_IMPLEMENTED, TRUE, FALSE, PAGE_SHIFT, APC_LEVEL};
use ntkrnl_sys::constants::*;
use ntkrnl_sys::interlocked::*;
use ntkrnl_sys::ps::PsGetCurrentProcess;
use ntkrnl_sys::rtl::*;
use ntkrnl_sys::ob::*;
use ntkrnl_sys::probe::*;
use ntkrnl_sys::macros::NtCurrentProcess;
use ntkrnl_sys::{opaque_ptr, opaque_ptr_const};

// PROCESSINFOCLASS / THREADINFOCLASS type aliases
use crate::class_names;

type PROCESSINFOCLASS = _PROCESSINFOCLASS;
type THREADINFOCLASS = _THREADINFOCLASS;

// Process information class constants
const ProcessBasicInformation: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessBasicInformation;
const ProcessQuotaLimits: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessQuotaLimits;
const ProcessIoCounters: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessIoCounters;
const ProcessVmCounters: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessVmCounters;
const ProcessTimes: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessTimes;
const ProcessBasePriority: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessBasePriority;
const ProcessRaisePriority: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessRaisePriority;
const ProcessDebugPort: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessDebugPort;
const ProcessExceptionPort: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessExceptionPort;
const ProcessAccessToken: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessAccessToken;
const ProcessLdtInformation: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessLdtInformation;
const ProcessLdtSize: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessLdtSize;
const ProcessDefaultHardErrorMode: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessDefaultHardErrorMode;
const ProcessIoPortHandlers: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessIoPortHandlers;
const ProcessPooledUsageAndLimits: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessPooledUsageAndLimits;
const ProcessWorkingSetWatch: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessWorkingSetWatch;
const ProcessUserModeIOPL: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessUserModeIOPL;
const ProcessEnableAlignmentFaultFixup: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessEnableAlignmentFaultFixup;
const ProcessPriorityClass: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessPriorityClass;
const ProcessWx86Information: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessWx86Information;
const ProcessHandleCount: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessHandleCount;
const ProcessAffinityMask: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessAffinityMask;
const ProcessPriorityBoost: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessPriorityBoost;
const ProcessDeviceMap: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessDeviceMap;
const ProcessSessionInformation: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessSessionInformation;
const ProcessForegroundInformation: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessForegroundInformation;
const ProcessWow64Information: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessWow64Information;
const ProcessImageFileName: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessImageFileName;
const ProcessLUIDDeviceMapsEnabled: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessLUIDDeviceMapsEnabled;
const ProcessBreakOnTermination: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessBreakOnTermination;
const ProcessDebugObjectHandle: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessDebugObjectHandle;
const ProcessDebugFlags: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessDebugFlags;
const ProcessHandleTracing: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessHandleTracing;
const ProcessExecuteFlags: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessExecuteFlags;
const ProcessCookie: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessCookie;
const ProcessImageInformation: PROCESSINFOCLASS = _PROCESSINFOCLASS_ProcessImageInformation;
const ProcessImageFileNameWin32: PROCESSINFOCLASS = 43;

// Thread information class constants
const ThreadBasicInformation: THREADINFOCLASS = _THREADINFOCLASS_ThreadBasicInformation;
const ThreadTimes: THREADINFOCLASS = _THREADINFOCLASS_ThreadTimes;
const ThreadPriority: THREADINFOCLASS = _THREADINFOCLASS_ThreadPriority;
const ThreadBasePriority: THREADINFOCLASS = _THREADINFOCLASS_ThreadBasePriority;
const ThreadAffinityMask: THREADINFOCLASS = _THREADINFOCLASS_ThreadAffinityMask;
const ThreadImpersonationToken: THREADINFOCLASS = _THREADINFOCLASS_ThreadImpersonationToken;
const ThreadDescriptorTableEntry: THREADINFOCLASS = _THREADINFOCLASS_ThreadDescriptorTableEntry;
const ThreadQuerySetWin32StartAddress: THREADINFOCLASS = _THREADINFOCLASS_ThreadQuerySetWin32StartAddress;
const ThreadZeroTlsCell: THREADINFOCLASS = _THREADINFOCLASS_ThreadZeroTlsCell;
const ThreadPerformanceCount: THREADINFOCLASS = _THREADINFOCLASS_ThreadPerformanceCount;
const ThreadAmILastThread: THREADINFOCLASS = _THREADINFOCLASS_ThreadAmILastThread;
const ThreadIdealProcessor: THREADINFOCLASS = _THREADINFOCLASS_ThreadIdealProcessor;
const ThreadPriorityBoost: THREADINFOCLASS = _THREADINFOCLASS_ThreadPriorityBoost;
const ThreadIsIoPending: THREADINFOCLASS = _THREADINFOCLASS_ThreadIsIoPending;
const ThreadHideFromDebugger: THREADINFOCLASS = _THREADINFOCLASS_ThreadHideFromDebugger;
const ThreadBreakOnTermination: THREADINFOCLASS = _THREADINFOCLASS_ThreadBreakOnTermination;
const ThreadIsTerminated: THREADINFOCLASS = _THREADINFOCLASS_ThreadIsTerminated;
const ThreadNameInformation: THREADINFOCLASS = _THREADINFOCLASS_ThreadNameInformation;
/// Pool tag of a thread's name (freed by PspDeleteThread too).
pub(crate) const TAG_THREAD_NAME: ULONG = u32::from_be_bytes(*b"mNhT");

// Quota pool index constants
const PsPagedPool: usize = 0x01;
const PsNonPagedPool: usize = 0x00;
const PsPageFile: usize = 2;

// TLS constants
const TLS_MINIMUM_AVAILABLE: usize = 64;
const TLS_EXPANSION_SLOTS: usize = 1024;

// Compatibility version constant
const _WIN32_WINNT_WS03: ULONG = 0x0502;

// Process priority mode constants
const PsProcessPriorityForeground: PSPROCESSPRIORITYMODE = _PSPROCESSPRIORITYMODE_PsProcessPriorityForeground;
const PsProcessPriorityBackground: PSPROCESSPRIORITYMODE = _PSPROCESSPRIORITYMODE_PsProcessPriorityBackground;

// Kernel global variables (not in bindgen)
extern "C" {
    static PsProcessType: POBJECT_TYPE;
    static PsThreadType: POBJECT_TYPE;
    static LpcPortObjectType: POBJECT_TYPE;
    static SeDebugPrivilege: LUID;
    static SeTcbPrivilege: LUID;
    static SeIncreaseBasePriorityPrivilege: LUID;
    static SeAssignPrimaryTokenPrivilege: LUID;
    static mut PspDefaultQuotaBlock: _EPROCESS_QUOTA_BLOCK;
    static PsProcessInfoClass: INFORMATION_CLASS_INFO;
    static PsThreadInfoClass: INFORMATION_CLASS_INFO;
}

// Info class table sizes — must match the actual per-arch entry count in
// ntoskrnl/include/internal/ps_i.h (`PsProcessInfoClass[]` /
// `PsThreadInfoClass[]`). They have 47 / 39 entries (last valid
// indices: ProcessMemoryAllocationMode=46, ThreadNameInformation=38).
//
// DO NOT use the bindgen `Max*InfoClass` enum values: those follow the
// Vista+ NTDDI definition (51 / 56) and used to be (incorrectly)
// transcribed here as 48 / 57. Passing those larger counts to
// `DefaultQueryInfoBufferCheck` skipped the bounds check for classes
// past the actual array end, reading garbage `AlignmentQUERY` bytes
// that tripped `ProbeForRead`'s misalign check and bugchecked (with
// DUMMY_PSEH the resulting STATUS_DATATYPE_MISALIGNMENT is unhandled).
// The C-side `kernel_c_helpers.c` re-include trick happens to leave
// "safe" trailing bytes after the array; the parallel Rust translation
// in `ps/info_class.rs` does not, which is why renaming the Rust
// supplier to the canonical symbol surfaced the latent bug.
const PS_PROCESS_INFO_CLASS_COUNT: ULONG = 47;
const PS_THREAD_INFO_CLASS_COUNT: ULONG = 39;

// Functions not in bindgen (FORCEINLINE/macros in C)
extern "system" {
    fn PspSetPrimaryToken(process: PEPROCESS, token_handle: HANDLE, previous_mode: *const KPROCESSOR_MODE) -> NTSTATUS;
    fn PspSetQuotaLimits(process: PEPROCESS, unused: ULONG, buffer: PVOID, length: ULONG, mode: KPROCESSOR_MODE) -> NTSTATUS;
    fn PspQueryDescriptorThread(thread: PETHREAD, info: PVOID, length: ULONG, return_length: PULONG) -> NTSTATUS;
}
extern "C" {
    fn DefaultQueryInfoBufferCheck(
        info_class: ULONG,
        info_class_table: *const INFORMATION_CLASS_INFO,
        table_entries: ULONG,
        flags: ULONG,
        buffer: PVOID,
        buffer_length: ULONG,
        return_length: PULONG,
        previous_mode_ptr: *const KPROCESSOR_MODE,
        previous_mode: KPROCESSOR_MODE,
    ) -> NTSTATUS;

    fn ProbeAndCaptureUnicodeString(captured: *mut UNICODE_STRING, mode: KPROCESSOR_MODE, string: *const UNICODE_STRING) -> NTSTATUS;
    fn ReleaseCapturedUnicodeString(captured: *mut UNICODE_STRING, mode: KPROCESSOR_MODE);

    fn DefaultSetInfoBufferCheck(
        info_class: ULONG,
        info_class_table: *const INFORMATION_CLASS_INFO,
        table_entries: ULONG,
        buffer: PVOID,
        buffer_length: ULONG,
        previous_mode: KPROCESSOR_MODE,
    ) -> NTSTATUS;

    fn PspSetProcessFlag(process: *mut _EPROCESS, flag: ULONG) -> LONG;
    fn PspClearProcessFlag(process: *mut _EPROCESS, flag: ULONG) -> LONG;
    fn PspSetCrossThreadFlag(thread: *mut _ETHREAD, flag: ULONG) -> LONG;
    fn PspClearCrossThreadFlag(Thread: PETHREAD, Flag: ULONG) -> LONG;
}
unsafe extern "system" {
    fn KeRaiseIrql(new_irql: KIRQL, old_irql: *mut KIRQL);
    fn KeLowerIrql(new_irql: KIRQL);
}
#[cfg(target_arch = "x86")]
extern "fastcall" {
    fn InterlockedCompareExchange(dest: *mut LONG, exchange: LONG, comparand: LONG) -> LONG;
}
#[cfg(not(target_arch = "x86"))]
extern "system" {
    fn InterlockedCompareExchange(dest: *mut LONG, exchange: LONG, comparand: LONG) -> LONG;
}
extern "system" {
    fn KeQuerySystemTime(current_time: *mut LARGE_INTEGER);
}

// ============================================================================
// Helper accessors for _KTHREAD fields with different anonymous union numbering
// on i386 vs amd64/arm64.
// ============================================================================

/// Access Tcb.KernelTime (in SuspendApc overlay union)
#[inline]
unsafe fn kthread_kernel_time(t: *mut _ETHREAD) -> ULONG {
    #[cfg(target_arch = "x86")]
    { (*t).Tcb.__bindgen_anon_9.__bindgen_anon_3.KernelTime }
    #[cfg(not(target_arch = "x86"))]
    { (*t).Tcb.__bindgen_anon_7.__bindgen_anon_3.KernelTime }
}

/// Access Tcb.UserTime
#[inline]
unsafe fn kthread_user_time(t: *mut _ETHREAD) -> ULONG {
    #[cfg(target_arch = "x86")]
    { (*t).Tcb.UserTime }
    #[cfg(not(target_arch = "x86"))]
    { (*t).Tcb.__bindgen_anon_7.__bindgen_anon_6.UserTime }
}

/// Access Tcb.DisableBoost bitfield
#[inline]
unsafe fn kthread_disable_boost(t: *mut _ETHREAD) -> ULONG {
    #[cfg(target_arch = "x86")]
    { (*t).Tcb.__bindgen_anon_6.__bindgen_anon_1.DisableBoost() }
    #[cfg(not(target_arch = "x86"))]
    { (*t).Tcb.__bindgen_anon_4.__bindgen_anon_1.__bindgen_anon_1.__bindgen_anon_1.DisableBoost() }
}

/// IsListEmpty - check if doubly-linked list is empty
#[inline]
unsafe fn IsListEmpty(head: *const LIST_ENTRY) -> BOOLEAN {
    if (*head).Flink == head as *mut LIST_ENTRY { TRUE } else { FALSE }
}

/// CONTAINING_RECORD: compute pointer to containing struct from a field pointer.
macro_rules! CONTAINING_RECORD {
    ($ptr:expr, $type:ty, $field:ident) => {
        ($ptr as *const u8).sub(core::mem::offset_of!($type, $field)) as *mut $type
    };
}

static mut PspTraceLevel: ULONG = 0;

#[no_mangle]
pub unsafe extern "system" fn PsReferenceProcessFilePointer(
    Process: PEPROCESS,
    FileObject: *mut PFILE_OBJECT,
) -> NTSTATUS {
    let Process = opaque_ptr(Process);
    let FileObject = opaque_ptr(FileObject);
    let process = Process as *mut _EPROCESS;
    
    if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect)) == 0 {
        return STATUS_PROCESS_IS_TERMINATING;
    }

    let section = (*process).SectionObject as PSECTION;
    if !section.is_null() {
        *FileObject = MmGetFileObjectForSection(section as PVOID);
        ObReferenceObject(*FileObject as PVOID);
    }

    ExReleaseRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect));

    if !section.is_null() { STATUS_SUCCESS } else { STATUS_UNSUCCESSFUL }
}

// Info classes Windows answers through a handle holding only the LIMITED query right
// (PROCESS_QUERY_LIMITED_INFORMATION 0x1000 / THREAD_QUERY_LIMITED_INFORMATION 0x800).
// Measured on Windows 11 by opening the current process/thread for the LIMITED right
// alone and querying every class with a correctly sized buffer; every class not listed
// answered ACCESS_DENIED there and needs the full QUERY_INFORMATION right. A handle
// opened for the full right holds the LIMITED one too (ob-rust's ObpAddImpliedAccess),
// so this only widens what a LIMITED handle can do.
const PROCESS_QUERY_LIMITED_CLASSES: &[i32] = &[
    0, 1, 2, 3, 4, 12, 14, 18, 20, 21, 22, 24, 26, 27, 29, 33, 37, 38, 39, 43, 45, 46, 49,
    50, 52, 60, 61, 64, 66, 67, 69, 70, 71, 72, 74, 75, 76, 77, 82, 87, 88, 92, 94, 96, 109,
    110, 111, 114,
];
const THREAD_QUERY_LIMITED_CLASSES: &[i32] = &[
    0, 1, 14, 20, 22, 23, 24, 25, 30, 33, 35, 36, 38, 39, 40, 41, 42, 43, 45, 54, 55, 59,
];

// The same measurement for NtSetInformation{Process,Thread} (a throwaway suspended child
// process and thread, zero-filled buffers): only these classes accept a handle holding
// just PROCESS_SET_LIMITED_INFORMATION 0x2000 / THREAD_SET_LIMITED_INFORMATION 0x400.
const PROCESS_SET_LIMITED_CLASSES: &[i32] = &[25, 66, 72, 95];
const THREAD_SET_LIMITED_CLASSES: &[i32] = &[3, 14, 38, 39];

fn process_set_access(class: PROCESSINFOCLASS) -> ACCESS_MASK {
    if PROCESS_SET_LIMITED_CLASSES.contains(&(class as i32)) {
        PROCESS_SET_LIMITED_INFORMATION
    } else {
        PROCESS_SET_INFORMATION
    }
}

fn thread_set_access(class: THREADINFOCLASS) -> ACCESS_MASK {
    if THREAD_SET_LIMITED_CLASSES.contains(&(class as i32)) {
        THREAD_SET_LIMITED_INFORMATION
    } else {
        THREAD_SET_INFORMATION
    }
}

fn process_query_access(class: PROCESSINFOCLASS) -> ACCESS_MASK {
    if PROCESS_QUERY_LIMITED_CLASSES.contains(&(class as i32)) {
        PROCESS_QUERY_LIMITED_INFORMATION
    } else {
        PROCESS_QUERY_INFORMATION
    }
}

fn thread_query_access(class: THREADINFOCLASS) -> ACCESS_MASK {
    if THREAD_QUERY_LIMITED_CLASSES.contains(&(class as i32)) {
        THREAD_QUERY_LIMITED_INFORMATION
    } else {
        THREAD_QUERY_INFORMATION
    }
}

#[no_mangle]
pub unsafe extern "system" fn NtQueryInformationProcess(
    ProcessHandle: HANDLE,
    ProcessInformationClass: PROCESSINFOCLASS,
    ProcessInformation: PVOID,
    ProcessInformationLength: ULONG,
    ReturnLength: PULONG,
) -> NTSTATUS {
    let ProcessHandle = opaque_ptr(ProcessHandle);
    let ProcessInformation = opaque_ptr(ProcessInformation);
    let ReturnLength = opaque_ptr(ReturnLength);
    let mut Process: PEPROCESS = core::ptr::null_mut();
    let PreviousMode: KPROCESSOR_MODE = ExGetPreviousMode();
    let mut Status: NTSTATUS;
    let mut Length: ULONG = 0;
    let QueryAccess = process_query_access(ProcessInformationClass);

    // Past the info-class table, so before its bounds check (mitigation.rs).
    if ProcessInformationClass as u32 == crate::mitigation::PROCESS_MITIGATION_POLICY_CLASS {
        return crate::mitigation::query_process_mitigation(
            ProcessHandle, ProcessInformation, ProcessInformationLength, ReturnLength, PreviousMode);
    }
    if ProcessInformationClass as u32 == crate::handle_table::PROCESS_HANDLE_TABLE_CLASS {
        return crate::handle_table::query_process_handle_table(
            ProcessHandle, ProcessInformation, ProcessInformationLength, ReturnLength, PreviousMode);
    }

    Status = DefaultQueryInfoBufferCheck(
        ProcessInformationClass,
        core::ptr::addr_of!(PsProcessInfoClass),
        PS_PROCESS_INFO_CLASS_COUNT,
        ICIF_PROBE_READ,
        ProcessInformation,
        ProcessInformationLength,
        ReturnLength,
        core::ptr::null_mut(),
        PreviousMode,
    );
    if Status < 0 {
        let class = class_names::process_class(ProcessInformationClass as u32);
        DPRINT1!(
            "NtQueryInformationProcess(ProcessInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
            class.as_ptr(),
            Status
        );
        return Status;
    }

    if ((ProcessInformationClass == ProcessCookie) ||
        (ProcessInformationClass == ProcessImageInformation)) &&
       (ProcessHandle != NtCurrentProcess())
    {
        return STATUS_INVALID_PARAMETER;
    }

    // The C fills ProcessInformation in place under _SEH2_TRY. A user-mode caller's
    // buffer is replaced by a pool copy and copied back once, at the end, with the
    // fault-tolerant copy; that also makes the write-failure `return`s below
    // unreachable for user callers, which skipped the ObDereferenceObject.
    let bounce = match OutputBounce::new(ProcessInformation, ProcessInformationLength as usize, PreviousMode) {
        Ok(b) => b,
        Err(s) => return s,
    };
    let ProcessInformation = bounce.buffer();
    let InfoMode = bounce.mode(PreviousMode);

    match ProcessInformationClass {
        ProcessBasicInformation => {
            // The caller asks for PROCESS_EXTENDED_BASIC_INFORMATION by its length. Windows 11
            // does not look at the `Size` it passes in, and fills it.
            const BASIC: ULONG = core::mem::size_of::<PROCESS_BASIC_INFORMATION>() as ULONG;
            const EXTENDED: ULONG = core::mem::size_of::<_PROCESS_EXTENDED_BASIC_INFORMATION>() as ULONG;

            if ProcessInformationLength != BASIC && ProcessInformationLength != EXTENDED {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = ProcessInformationLength;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    let ProcessBasicInfo = if Length == EXTENDED {
                        let Extended = ProcessInformation as *mut _PROCESS_EXTENDED_BASIC_INFORMATION;
                        // IsWow64Process stays true when the process has ended, unlike the
                        // answer to ProcessWow64Information. We have no protected processes
                        // (bit 0; System is one on Windows) and nothing behind bits 3 and up.
                        let mut Flags: ULONG = 0;
                        #[cfg(target_pointer_width = "64")]
                        if !(*process).Wow64Process.is_null() {
                            Flags |= 1 << 1;
                        }
                        if (*process).__bindgen_anon_2.__bindgen_anon_1.ProcessDelete() != 0 {
                            Flags |= 1 << 2;
                        }
                        (*Extended).Size = EXTENDED as SIZE_T;
                        (*Extended).__bindgen_anon_1.Flags = Flags;
                        &raw mut (*Extended).BasicInfo
                    } else {
                        ProcessInformation as PPROCESS_BASIC_INFORMATION
                    };
                    (*ProcessBasicInfo).ExitStatus = (*process).ExitStatus;
                    (*ProcessBasicInfo).PebBaseAddress = (*process).Peb;
                    (*ProcessBasicInfo).AffinityMask = (*process).Pcb.Affinity;
                    (*ProcessBasicInfo).UniqueProcessId = (*process).UniqueProcessId as ULONG_PTR;
                    (*ProcessBasicInfo).InheritedFromUniqueProcessId = (*process).InheritedFromUniqueProcessId as ULONG_PTR;
                    (*ProcessBasicInfo).BasePriority = (*process).Pcb.BasePriority as LONG;

                    drop(Process);
                }
            }
        }

        ProcessQuotaLimits => {
            let mut QuotaLimits: QUOTA_LIMITS_EX = core::mem::zeroed();
            let Extended: BOOLEAN;

            if ProcessInformationLength != core::mem::size_of::<QUOTA_LIMITS>() as ULONG &&
               ProcessInformationLength != core::mem::size_of::<QUOTA_LIMITS_EX>() as ULONG
            {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = ProcessInformationLength;
                Extended = if Length == core::mem::size_of::<QUOTA_LIMITS_EX>() as ULONG { 1u8 } else { 0u8 };

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    Status = STATUS_SUCCESS;

                    RtlZeroMemory(&mut QuotaLimits as *mut _ as PVOID, core::mem::size_of::<QUOTA_LIMITS_EX>());

                    QuotaLimits.MaximumWorkingSetSize = ((*process).Vm.MaximumWorkingSetSize as SIZE_T) << PAGE_SHIFT;
                    QuotaLimits.MinimumWorkingSetSize = ((*process).Vm.MinimumWorkingSetSize as SIZE_T) << PAGE_SHIFT;

                    QuotaLimits.TimeLimit.QuadPart = -1i64;

                    if (*process).QuotaBlock == &raw const PspDefaultQuotaBlock as *const _ as *mut _ {
                        QuotaLimits.PagedPoolLimit = SIZE_T::MAX;
                        QuotaLimits.NonPagedPoolLimit = SIZE_T::MAX;
                        QuotaLimits.PagefileLimit = SIZE_T::MAX;
                    } else {
                        QuotaLimits.PagedPoolLimit = (*(*process).QuotaBlock).QuotaEntry[PsPagedPool as usize].Limit;
                        QuotaLimits.NonPagedPoolLimit = (*(*process).QuotaBlock).QuotaEntry[PsNonPagedPool as usize].Limit;
                        QuotaLimits.PagefileLimit = (*(*process).QuotaBlock).QuotaEntry[PsPageFile as usize].Limit;
                    }

                    if Extended != 0 {
                        QuotaLimits.Flags |= if (*process).Vm.Flags.MaximumWorkingSetHard() != 0 {
                            QUOTA_LIMITS_HARDWS_MAX_ENABLE
                        } else {
                            QUOTA_LIMITS_HARDWS_MAX_DISABLE
                        };
                        QuotaLimits.Flags |= if (*process).Vm.Flags.MinimumWorkingSetHard() != 0 {
                            QUOTA_LIMITS_HARDWS_MIN_ENABLE
                        } else {
                            QUOTA_LIMITS_HARDWS_MIN_DISABLE
                        };

                        QuotaLimits.CpuRateLimit.RateData = 0;
                    }

                    if let Err(s) = safe_copy_to_user(ProcessInformation, &QuotaLimits as *const _ as PVOID, Length as usize, core::mem::align_of::<ULONG>(), InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessIoCounters => {
            let IoCounters = ProcessInformation as PIO_COUNTERS;
            let mut ProcessValues: PROCESS_VALUES = core::mem::zeroed();

            if ProcessInformationLength != core::mem::size_of::<IO_COUNTERS>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<IO_COUNTERS>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    KeQueryValuesProcess(
                        core::ptr::addr_of_mut!((*process).Pcb),
                        &mut ProcessValues,
                    );

                    if let Err(s) = safe_copy_to_user(
                        IoCounters as PVOID,
                        &ProcessValues.IoInfo as *const _ as PVOID,
                        core::mem::size_of::<IO_COUNTERS>(),
                        core::mem::align_of::<ULONG>(),
                        InfoMode,
                    ) {
                        return s;
                    }

                    Status = STATUS_SUCCESS;

                    drop(Process);
                }
            }
        }

        ProcessTimes => {
            let ProcessTime = ProcessInformation as PKERNEL_USER_TIMES;
            let mut UserTime: ULONG = 0;
            let mut KernelTime: ULONG;

            if ProcessInformationLength != core::mem::size_of::<KERNEL_USER_TIMES>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<KERNEL_USER_TIMES>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    KernelTime = KeQueryRuntimeProcess(core::ptr::addr_of_mut!((*process).Pcb), &mut UserTime);
                    (*ProcessTime).CreateTime = (*process).CreateTime;
                    (*ProcessTime).UserTime.QuadPart = (UserTime as LONGLONG) * (KeMaximumIncrement as LONGLONG);
                    (*ProcessTime).KernelTime.QuadPart = (KernelTime as LONGLONG) * (KeMaximumIncrement as LONGLONG);
                    (*ProcessTime).ExitTime = (*process).ExitTime;

                    drop(Process);
                }
            }
        }

        ProcessDebugPort => {
            if ProcessInformationLength != core::mem::size_of::<HANDLE>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<HANDLE>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    let debug_handle = if !(*process).DebugPort.is_null() {
                        -1isize as HANDLE
                    } else {
                        core::ptr::null_mut()
                    };
                    if let Err(s) = probe_write_user::<PVOID>(ProcessInformation as *mut PVOID, debug_handle as PVOID, InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessHandleCount => {
            let mut HandleCount: ULONG;

            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    HandleCount = ObGetProcessHandleCount(Process.as_ptr());

                    if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, HandleCount, InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessSessionInformation => {
            let SessionInfo = ProcessInformation as PPROCESS_SESSION_INFORMATION;

            if ProcessInformationLength != core::mem::size_of::<PROCESS_SESSION_INFORMATION>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<PROCESS_SESSION_INFORMATION>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    (*SessionInfo).SessionId = PsGetProcessSessionId(Process.as_ptr());

                    drop(Process);
                }
            }
        }

        ProcessVmCounters => {
            let VmCounters = ProcessInformation as PVM_COUNTERS;

            if (ProcessInformationLength != core::mem::size_of::<VM_COUNTERS>() as ULONG) &&
               (ProcessInformationLength != core::mem::size_of::<VM_COUNTERS_EX>() as ULONG)
            {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    (*VmCounters).PeakVirtualSize = (*process).PeakVirtualSize;
                    (*VmCounters).VirtualSize = (*process).VirtualSize;
                    (*VmCounters).PageFaultCount = (*process).Vm.PageFaultCount;
                    (*VmCounters).PeakWorkingSetSize = (*process).Vm.PeakWorkingSetSize as SIZE_T;
                    (*VmCounters).WorkingSetSize = (*process).Vm.WorkingSetSize as SIZE_T;
                    (*VmCounters).QuotaPeakPagedPoolUsage = (*process).QuotaPeak[PsPagedPool as usize];
                    (*VmCounters).QuotaPagedPoolUsage = (*process).QuotaUsage[PsPagedPool as usize];
                    (*VmCounters).QuotaPeakNonPagedPoolUsage = (*process).QuotaPeak[PsNonPagedPool as usize];
                    (*VmCounters).QuotaNonPagedPoolUsage = (*process).QuotaUsage[PsNonPagedPool as usize];
                    (*VmCounters).PagefileUsage = (*process).QuotaUsage[PsPageFile as usize] << PAGE_SHIFT;
                    (*VmCounters).PeakPagefileUsage = (*process).QuotaPeak[PsPageFile as usize] << PAGE_SHIFT;

                    Length = ProcessInformationLength;

                    drop(Process);
                }
            }
        }

        ProcessDefaultHardErrorMode => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, (*process).DefaultHardErrorProcessing, InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessPriorityBoost => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    let boost_val = if (*process).Pcb.__bindgen_anon_1.__bindgen_anon_1.DisableBoost() != 0 { 1u32 } else { 0u32 };
                    if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, boost_val, InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessDeviceMap => {
            let mut Flags: ULONG = 0;

            if ProcessInformationLength == core::mem::size_of::<PROCESS_DEVICEMAP_INFORMATION_EX>() as ULONG {
                let DeviceMapEx = ProcessInformation as PPROCESS_DEVICEMAP_INFORMATION_EX;
                Flags = (*DeviceMapEx).Flags;

                if ((Flags & !PROCESS_LUID_DOSDEVICES_ONLY) != 0) ||
                   (ObIsLUIDDeviceMapsEnabled() == 0)
                {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    Length = ProcessInformationLength;

                    Status = ObReferenceObjectByHandle(
                        ProcessHandle,
                        QueryAccess,
                        PsProcessType,
                        PreviousMode,
                        &mut Process as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        Status = ObQueryDeviceMapInformation(Process.as_ptr(), ProcessInformation as PPROCESS_DEVICEMAP_INFORMATION, Flags);
                        drop(Process);
                    }
                }
            } else {
                if ProcessInformationLength != core::mem::size_of::<_PROCESS_DEVICEMAP_INFORMATION__bindgen_ty_1__bindgen_ty_2>() as ULONG {
                    Status = STATUS_INFO_LENGTH_MISMATCH;
                } else {
                    Flags = 0;
                    Length = ProcessInformationLength;

                    Status = ObReferenceObjectByHandle(
                        ProcessHandle,
                        QueryAccess,
                        PsProcessType,
                        PreviousMode,
                        &mut Process as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        Status = ObQueryDeviceMapInformation(Process.as_ptr(), ProcessInformation as PPROCESS_DEVICEMAP_INFORMATION, Flags);
                        drop(Process);
                    }
                }
            }
        }

        ProcessPriorityClass => {
            let PsPriorityClass = ProcessInformation as PPROCESS_PRIORITY_CLASS;

            if ProcessInformationLength != core::mem::size_of::<PROCESS_PRIORITY_CLASS>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<PROCESS_PRIORITY_CLASS>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    (*PsPriorityClass).PriorityClass = (*process).PriorityClass;
                    (*PsPriorityClass).Foreground = 0u8;

                    drop(Process);
                }
            }
        }

        ProcessImageFileName => {
            let mut ImageName: PUNICODE_STRING = core::ptr::null_mut();

            Status = ObReferenceObjectByHandle(
                ProcessHandle,
                QueryAccess,
                PsProcessType,
                PreviousMode,
                &mut Process as *mut _ as *mut PVOID,
                core::ptr::null_mut(),
            );
            if Status >= 0 {
                // SAFETY: the successful handle lookup transferred one reference.
                let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                    return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                };
                Status = SeLocateProcessImageName(Process.as_ptr(), &mut ImageName);
                if Status >= 0 {
                    // SAFETY: SeLocateProcessImageName returns one TAG_SEPA allocation.
                    // Free it before the process reference even on a failed copy.
                    let Some(ImageName) = kernel_safety::PoolBuffer::adopt(ImageName, TAG_SEPA, ExFreePoolWithTag) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    Length = (*ImageName.as_ptr()).MaximumLength as ULONG + core::mem::size_of::<OBJECT_NAME_INFORMATION>() as ULONG;

                    if Length <= ProcessInformationLength {
                        if let Err(s) = safe_copy_to_user(ProcessInformation, ImageName.as_ptr() as PVOID, Length as usize, core::mem::align_of::<ULONG>(), InfoMode) {
                            return s;
                        }

                        (*(ProcessInformation as PUNICODE_STRING)).Buffer =
                            (ProcessInformation as PUNICODE_STRING).add(1) as *mut u16;
                    } else {
                        Status = STATUS_INFO_LENGTH_MISMATCH;
                    }

                    drop(ImageName);
                }
                drop(Process);
            }
        }

        ProcessImageFileNameWin32 => {
            let mut FileObject: PFILE_OBJECT = core::ptr::null_mut();
            let mut ObjectNameInfo: POBJECT_NAME_INFORMATION = core::ptr::null_mut();

            Status = ObReferenceObjectByHandle(
                ProcessHandle,
                QueryAccess,
                PsProcessType,
                PreviousMode,
                &mut Process as *mut _ as *mut PVOID,
                core::ptr::null_mut(),
            );
            if Status >= 0 {
                // SAFETY: the successful handle lookup transferred one reference.
                let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                    return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                };
                Status = PsReferenceProcessFilePointer(Process.as_ptr(), &mut FileObject);
                drop(Process);
                if Status >= 0 {
                    // SAFETY: PsReferenceProcessFilePointer returns one independent file reference.
                    let Some(FileObject) = crate::HANDLE_REFS.adopt(FileObject) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    Status = IoQueryFileDosDeviceName(FileObject.as_ptr(), &mut ObjectNameInfo);
                    drop(FileObject);
                    if Status >= 0 {
                        // SAFETY: IoQueryFileDosDeviceName transfers the original paged
                        // allocation. No caller retains the name after this copy.
                        let Some(ObjectNameInfo) = kernel_safety::PoolBuffer::adopt(
                            ObjectNameInfo, u32::from_le_bytes(*b"nDoI"), ExFreePoolWithTag,
                        ) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        Length = core::mem::size_of::<_UNICODE_STRING>() as ULONG + (*ObjectNameInfo.as_ptr()).Name.MaximumLength as ULONG;
                        if Length <= ProcessInformationLength {
                            let ImageName = ProcessInformation as PUNICODE_STRING;
                            (*ImageName).Length = (*ObjectNameInfo.as_ptr()).Name.Length;
                            (*ImageName).MaximumLength = (*ObjectNameInfo.as_ptr()).Name.MaximumLength;
                            if (*ObjectNameInfo.as_ptr()).Name.MaximumLength != 0 {
                                (*ImageName).Buffer = (ImageName as *mut _UNICODE_STRING).add(1) as *mut u16;
                                if let Err(s) = safe_copy_to_user(
                                    (*ImageName).Buffer as PVOID,
                                    (*ObjectNameInfo.as_ptr()).Name.Buffer as PVOID,
                                    (*ObjectNameInfo.as_ptr()).Name.MaximumLength as usize,
                                    core::mem::align_of::<ULONG>(),
                                    InfoMode,
                                ) {
                                    return s;
                                }
                            } else {
                                (*ImageName).Buffer = core::ptr::null_mut();
                            }
                        } else {
                            Status = STATUS_INFO_LENGTH_MISMATCH;
                        }
                        drop(ObjectNameInfo);
                    }
                }
            }
        }

        ProcessDebugFlags => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    let debug_val = if (*process).__bindgen_anon_2.__bindgen_anon_1.NoDebugInherit() != 0 { 0u32 } else { 1u32 };
                    if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, debug_val, InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessBreakOnTermination => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, (*process).__bindgen_anon_2.__bindgen_anon_1.BreakOnTermination(), InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessCookie => {
            let mut Cookie: ULONG;

            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Process = PsGetCurrentProcess() as PEPROCESS;
                let process = Process as *mut _EPROCESS;
                Cookie = (*process).Cookie;
                if Cookie == 0 {
                    let mut SystemTime: LARGE_INTEGER = core::mem::zeroed();
                    let NewCookie: ULONG;

                    KeQuerySystemTime(&mut SystemTime);
                    let (calls, interrupts) = ntkrnl_sys::cpu::current_activity();
                    NewCookie = calls ^ interrupts ^
                                SystemTime.QuadPart as ULONG ^ (SystemTime.QuadPart >> 32) as ULONG;

                    Cookie = InterlockedCompareExchange(
                        core::ptr::addr_of_mut!((*process).Cookie) as *mut LONG,
                        NewCookie as LONG,
                        Cookie as LONG,
                    ) as ULONG;
                    if Cookie == 0 {
                        Cookie = NewCookie;
                    }

                    Length = core::mem::size_of::<ULONG>() as ULONG;
                }

                Status = STATUS_SUCCESS;

                if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, Cookie, InfoMode) {
                    return s;
                }
            }
        }

        ProcessImageInformation => {
            if ProcessInformationLength != core::mem::size_of::<SECTION_IMAGE_INFORMATION>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<SECTION_IMAGE_INFORMATION>() as ULONG;

                Status = STATUS_SUCCESS;

                MmGetImageInformation(ProcessInformation as PSECTION_IMAGE_INFORMATION);
            }
        }

        ProcessDebugObjectHandle => {
            let mut DebugPort: HANDLE = core::ptr::null_mut();

            if ProcessInformationLength != core::mem::size_of::<HANDLE>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<HANDLE>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    Status = DbgkOpenProcessDebugPort(Process.as_ptr(), PreviousMode, &mut DebugPort);

                    drop(Process);

                    if Status >= 0 {
                        if let Err(s) = probe_write_user::<PVOID>(ProcessInformation as *mut PVOID, DebugPort as PVOID, InfoMode) {
                            return s;
                        }
                    } else if !DebugPort.is_null() {
                        ObCloseHandle(DebugPort, PreviousMode);
                    }
                }
            }
        }

        ProcessHandleTracing => {
            DPRINT1!("Handle tracing not implemented: %lu\n", ProcessInformationClass);
            Status = STATUS_NOT_IMPLEMENTED;
        }

        ProcessLUIDDeviceMapsEnabled => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = STATUS_SUCCESS;

                if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, ObIsLUIDDeviceMapsEnabled(), InfoMode) {
                    return s;
                }
            }
        }

        ProcessWx86Information => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;
                    if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, (*process).__bindgen_anon_2.__bindgen_anon_1.VdmAllowed(), InfoMode) {
                        return s;
                    }

                    drop(Process);
                }
            }
        }

        ProcessWow64Information => {
            let mut Wow64: ULONG_PTR = 0;

            if ProcessInformationLength != core::mem::size_of::<ULONG_PTR>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG_PTR>() as ULONG;

                Status = ObReferenceObjectByHandle(
                    ProcessHandle,
                    QueryAccess,
                    PsProcessType,
                    PreviousMode,
                    &mut Process as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Process) = crate::HANDLE_REFS.adopt(Process) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let process = Process.as_ptr() as *mut _EPROCESS;

                    #[cfg(target_pointer_width = "64")]
                    {
                        if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect)) != 0 {
                            Wow64 = (*process).Wow64Process as ULONG_PTR;
                            ExReleaseRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect));
                        }
                    }

                    drop(Process);

                    if let Err(s) = probe_write_user::<ULONG_PTR>(ProcessInformation as *mut ULONG_PTR, Wow64, InfoMode) {
                        return s;
                    }
                }
            }
        }

        ProcessExecuteFlags => {
            let mut ExecuteOptions: ULONG = 0;

            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Length = core::mem::size_of::<ULONG>() as ULONG;

                if ProcessHandle != NtCurrentProcess() {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    Status = MmGetExecuteOptions(&mut ExecuteOptions);
                    if Status >= 0 {
                        if let Err(s) = probe_write_user::<ULONG>(ProcessInformation as PULONG, ExecuteOptions, InfoMode) {
                            return s;
                        }
                    }
                }
            }
        }

        ProcessLdtInformation => {
            DPRINT1!("VDM/16-bit not implemented: %lu\n", ProcessInformationClass);
            Status = STATUS_NOT_IMPLEMENTED;
        }

        ProcessWorkingSetWatch => {
            DPRINT1!("WS Watch not implemented: %lu\n", ProcessInformationClass);
            Status = STATUS_NOT_IMPLEMENTED;
        }

        ProcessPooledUsageAndLimits => {
            DPRINT1!("Pool limits not implemented: %lu\n", ProcessInformationClass);
            Status = STATUS_NOT_IMPLEMENTED;
        }

        _ => {
            let class = class_names::process_class(ProcessInformationClass as u32);
            DPRINT1!("Unsupported info class: %s\n", class.as_ptr());
            Status = STATUS_INVALID_INFO_CLASS;
        }
    }

    // ProcessImageFileName(Win32) return a UNICODE_STRING whose Buffer points just
    // past it, inside the output buffer.
    if Status >= 0
        && (ProcessInformationClass == ProcessImageFileName
            || ProcessInformationClass == ProcessImageFileNameWin32)
        && bounce.contains(ProcessInformation, core::mem::size_of::<UNICODE_STRING>())
    {
        bounce.rebase(core::ptr::addr_of_mut!((*(ProcessInformation as PUNICODE_STRING)).Buffer));
    }
    if let Err(s) = bounce.finish(Status) {
        return s;
    }

    if !ReturnLength.is_null() && Length != 0 {
        if let Err(s) = probe_write_user::<ULONG>(ReturnLength as PULONG, Length, PreviousMode) {
            return s;
        }
    }

    Status
}

#[no_mangle]
pub unsafe extern "system" fn NtSetInformationProcess(
    ProcessHandle: HANDLE,
    ProcessInformationClass: PROCESSINFOCLASS,
    ProcessInformation: PVOID,
    ProcessInformationLength: ULONG,
) -> NTSTATUS {
    with_token::<BelowDispatch, _>(|mut run| {
        set_process_information(
            &mut run, ProcessHandle, ProcessInformationClass, ProcessInformation, ProcessInformationLength,
        )
    })
}

unsafe fn set_process_information(
    run: &mut ntkrnl_sys::token::RunToken<'_, BelowDispatch>,
    ProcessHandle: HANDLE,
    ProcessInformationClass: PROCESSINFOCLASS,
    ProcessInformation: PVOID,
    ProcessInformationLength: ULONG,
) -> NTSTATUS {
    let ProcessHandle = opaque_ptr(ProcessHandle);
    let ProcessInformation = opaque_ptr(ProcessInformation);
    let mut Process: PEPROCESS = core::ptr::null_mut();
    let PreviousMode: KPROCESSOR_MODE = ExGetPreviousMode();
    let mut Access: ACCESS_MASK;
    let mut Status: NTSTATUS;
    let mut PortHandle: HANDLE = core::ptr::null_mut();
    let mut TokenHandle: HANDLE = core::ptr::null_mut();
    let mut DirectoryHandle: HANDLE = core::ptr::null_mut();
    let mut SessionInfo: PROCESS_SESSION_INFORMATION = core::mem::zeroed();
    let mut PriorityClass: PROCESS_PRIORITY_CLASS = core::mem::zeroed();
    let mut Foreground: PROCESS_FOREGROUND_BACKGROUND = core::mem::zeroed();
    let mut ExceptionPort: PVOID = core::ptr::null_mut();
    let mut Break: ULONG;
    let mut ValidAffinity: KAFFINITY;
    let mut Affinity: KAFFINITY = 0;
    let mut BasePriority: KPRIORITY = 0;
    let mut MemoryPriority: UCHAR = 0;
    let mut DisableBoost: BOOLEAN = 0;
    let mut DefaultHardErrorMode: ULONG = 0;
    let mut DebugFlags: ULONG = 0;
    let mut EnableFixup: ULONG = 0;
    let mut Boost: ULONG = 0;
    let mut NoExecute: ULONG = 0;
    let mut VdmPower: ULONG = 0;
    let mut HasPrivilege: BOOLEAN;

    if ProcessInformationClass as u32 == crate::mitigation::PROCESS_MITIGATION_POLICY_CLASS {
        return crate::mitigation::set_process_mitigation(
            ProcessHandle, ProcessInformation, ProcessInformationLength, PreviousMode);
    }

    Status = DefaultSetInfoBufferCheck(
        ProcessInformationClass,
        core::ptr::addr_of!(PsProcessInfoClass),
        PS_PROCESS_INFO_CLASS_COUNT,
        ProcessInformation,
        ProcessInformationLength,
        PreviousMode,
    );
    if Status < 0 {
        let class = class_names::process_class(ProcessInformationClass as u32);
        DPRINT1!(
            "NtSetInformationProcess(ProcessInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
            class.as_ptr(),
            Status
        );
        return Status;
    }

    Access = process_set_access(ProcessInformationClass);
    if ProcessInformationClass == ProcessSessionInformation {
        Access |= PROCESS_SET_SESSIONID;
    } else if ProcessInformationClass == ProcessExceptionPort {
        Access |= PROCESS_SUSPEND_RESUME;
    }

    Status = ObReferenceObjectByHandle(
        ProcessHandle,
        Access,
        PsProcessType,
        PreviousMode,
        &mut Process as *mut _ as *mut PVOID,
        core::ptr::null_mut(),
    );
    if Status < 0 {
        return Status;
    }

    let process = Process as *mut _EPROCESS;

    'class: { match ProcessInformationClass {
        ProcessWx86Information => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                VdmPower = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode) == 0 {
                    DPRINT1!("Need TCB privilege\n");
                    Status = STATUS_PRIVILEGE_NOT_HELD;
                } else {
                    if VdmPower != 0 {
                        PspSetProcessFlag(process, PSF_VDM_ALLOWED_BIT);
                    } else {
                        PspClearProcessFlag(process, PSF_VDM_ALLOWED_BIT);
                    }
                }
            }
        }

        ProcessExceptionPort => {
            if ProcessInformationLength != core::mem::size_of::<HANDLE>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                PortHandle = match ntkrnl_sys::probe::read_back(ProcessInformation as PHANDLE) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode) == 0 {
                    Status = STATUS_PRIVILEGE_NOT_HELD;
                } else {
                    Status = ObReferenceObjectByHandle(
                        PortHandle,
                        0,
                        LpcPortObjectType,
                        PreviousMode,
                        &mut ExceptionPort,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        if !InterlockedCompareExchangePointer(
                            core::ptr::addr_of_mut!((*process).ExceptionPort),
                            ExceptionPort,
                            core::ptr::null_mut(),
                        ).is_null() {
                            ObDereferenceObject(ExceptionPort);
                            Status = STATUS_PORT_ALREADY_SET;
                        }
                    }
                }
            }
        }

        ProcessAccessToken => {
            if ProcessInformationLength != core::mem::size_of::<PROCESS_ACCESS_TOKEN>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                TokenHandle = match ntkrnl_sys::probe::read_back(ProcessInformation as *const PROCESS_ACCESS_TOKEN) { Ok(v) => v.Token, Err(s) => { Status = s; break 'class; } };

                Status = PspSetPrimaryToken(Process, TokenHandle, core::ptr::null_mut());
            }
        }

        ProcessDefaultHardErrorMode => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                DefaultHardErrorMode = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                (*process).DefaultHardErrorProcessing = DefaultHardErrorMode;

                if (DefaultHardErrorMode & SEM_NOALIGNMENTFAULTEXCEPT) != 0 {
                    KeSetAutoAlignmentProcess(core::ptr::addr_of_mut!((*process).Pcb), 1u8);
                } else {
                    KeSetAutoAlignmentProcess(core::ptr::addr_of_mut!((*process).Pcb), 0u8);
                }
                Status = STATUS_SUCCESS;
            }
        }

        ProcessSessionInformation => {
            if ProcessInformationLength != core::mem::size_of::<PROCESS_SESSION_INFORMATION>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                SessionInfo = match ntkrnl_sys::probe::read_back(ProcessInformation as PPROCESS_SESSION_INFORMATION) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode) == 0 {
                    Status = STATUS_PRIVILEGE_NOT_HELD;
                } else {
                    if SessionInfo.SessionId == PsGetProcessSessionId(Process) {
                        Status = STATUS_SUCCESS;
                    } else {
                        Status = STATUS_ACCESS_DENIED;
                    }
                }
            }
        }

        ProcessPriorityClass => {
            if ProcessInformationLength != core::mem::size_of::<PROCESS_PRIORITY_CLASS>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                PriorityClass = match ntkrnl_sys::probe::read_back(ProcessInformation as PPROCESS_PRIORITY_CLASS) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if PriorityClass.PriorityClass > PROCESS_PRIORITY_CLASS_ABOVE_NORMAL as u8 {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    if (PriorityClass.PriorityClass != (*process).PriorityClass) &&
                       (PriorityClass.PriorityClass == PROCESS_PRIORITY_CLASS_REALTIME as u8)
                    {
                        HasPrivilege = SeCheckPrivilegedObject(
                            SeIncreaseBasePriorityPrivilege,
                            ProcessHandle,
                            PROCESS_SET_INFORMATION,
                            PreviousMode,
                        );
                        if HasPrivilege == 0 {
                            DPRINT1!("Privilege to change priority to realtime lacking\n");
                            ObDereferenceObject(Process as PVOID);
                            return STATUS_PRIVILEGE_NOT_HELD;
                        }
                    }

                    if !(*process).Job.is_null() {
                        DPRINT1!("Jobs not yet supported\n");
                    }

                    (*process).PriorityClass = PriorityClass.PriorityClass;

                    PsSetProcessPriorityByClass(
                        Process,
                        if PriorityClass.Foreground != 0 {
                            PsProcessPriorityForeground
                        } else {
                            PsProcessPriorityBackground
                        },
                    );
                    Status = STATUS_SUCCESS;
                }
            }
        }

        ProcessForegroundInformation => {
            if ProcessInformationLength != core::mem::size_of::<PROCESS_FOREGROUND_BACKGROUND>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Foreground = match ntkrnl_sys::probe::read_back(ProcessInformation as PPROCESS_FOREGROUND_BACKGROUND) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                PsSetProcessPriorityByClass(
                    Process,
                    if Foreground.Foreground != 0 {
                        PsProcessPriorityForeground
                    } else {
                        PsProcessPriorityBackground
                    },
                );
                Status = STATUS_SUCCESS;
            }
        }

        ProcessBasePriority => {
            if ProcessInformationLength != core::mem::size_of::<KPRIORITY>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                BasePriority = match ntkrnl_sys::probe::read_back(ProcessInformation as *const KPRIORITY) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if (BasePriority & 0x80000000u32 as KPRIORITY) != 0 {
                    MemoryPriority = MEMORY_PRIORITY_FOREGROUND as UCHAR;
                    BasePriority &= !0x80000000u32 as KPRIORITY;
                } else {
                    MemoryPriority = MEMORY_PRIORITY_BACKGROUND as UCHAR;
                }

                if (BasePriority > HIGH_PRIORITY as KPRIORITY) || (BasePriority <= LOW_PRIORITY as KPRIORITY) {
                    ObDereferenceObject(Process as PVOID);
                    return STATUS_INVALID_PARAMETER;
                }

                if BasePriority > (*process).Pcb.BasePriority as KPRIORITY {
                    HasPrivilege = SeCheckPrivilegedObject(
                        SeIncreaseBasePriorityPrivilege,
                        ProcessHandle,
                        PROCESS_SET_INFORMATION,
                        PreviousMode,
                    );
                    if HasPrivilege == 0 {
                        DPRINT1!(
                            "Privilege to change priority from %lx to %lx lacking\n",
                            (*process).Pcb.BasePriority as KPRIORITY,
                            BasePriority
                        );
                        ObDereferenceObject(Process as PVOID);
                        return STATUS_PRIVILEGE_NOT_HELD;
                    }
                }

                KeSetPriorityAndQuantumProcess(core::ptr::addr_of_mut!((*process).Pcb), BasePriority, 0);

                MmSetMemoryPriorityProcess(Process, MemoryPriority);
                Status = STATUS_SUCCESS;
            }
        }

        ProcessRaisePriority => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Boost = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect)) != 0 {
                    run.with_push_lock(&raw mut (*process).ProcessLock, ntkrnl_sys::locks::Mode::Shared, || {
                        let mut Next = (*process).ThreadListHead.Flink;
                        while Next != core::ptr::addr_of_mut!((*process).ThreadListHead) {
                            let Thread = CONTAINING_RECORD!(Next, _ETHREAD, ThreadListEntry) as PETHREAD;
                            KeBoostPriorityThread(core::ptr::addr_of_mut!((*(Thread as *mut _ETHREAD)).Tcb), Boost as KPRIORITY);
                            Next = (*Next).Flink;
                        }
                    });
                    ExReleaseRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect));

                    Status = STATUS_SUCCESS;
                } else {
                    Status = STATUS_PROCESS_IS_TERMINATING;
                }
            }
        }

        ProcessBreakOnTermination => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Break = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if SeSinglePrivilegeCheck(SeDebugPrivilege, PreviousMode) == 0 {
                    Status = STATUS_PRIVILEGE_NOT_HELD;
                } else {
                    if Break != 0 {
                        PspSetProcessFlag(process, PSF_BREAK_ON_TERMINATION_BIT);
                    } else {
                        PspClearProcessFlag(process, PSF_BREAK_ON_TERMINATION_BIT);
                    }
                }
            }
        }

        ProcessAffinityMask => {
            if ProcessInformationLength != core::mem::size_of::<KAFFINITY>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Affinity = match ntkrnl_sys::probe::read_back(ProcessInformation as *const KAFFINITY) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                ValidAffinity = Affinity & KeActiveProcessors;
                if (Affinity == 0) || (ValidAffinity != Affinity) {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    if !(*process).Job.is_null() {
                        Status = STATUS_NOT_IMPLEMENTED;
                    } else if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect)) != 0 {
                        run.with_push_lock(&raw mut (*process).ProcessLock, ntkrnl_sys::locks::Mode::Shared, || {
                            KeSetAffinityProcess(core::ptr::addr_of_mut!((*process).Pcb), ValidAffinity);
                        });
                        ExReleaseRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect));

                        Status = STATUS_SUCCESS;
                    } else {
                        Status = STATUS_PROCESS_IS_TERMINATING;
                    }
                }
            }
        }

        ProcessPriorityBoost => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                DisableBoost = match ntkrnl_sys::probe::read_back(ProcessInformation as *const BOOLEAN) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect)) != 0 {
                    run.with_push_lock(&raw mut (*process).ProcessLock, ntkrnl_sys::locks::Mode::Shared, || {
                        KeSetDisableBoostProcess(core::ptr::addr_of_mut!((*process).Pcb), DisableBoost);

                        let mut Next = (*process).ThreadListHead.Flink;
                        while Next != core::ptr::addr_of_mut!((*process).ThreadListHead) {
                            let Thread = CONTAINING_RECORD!(Next, _ETHREAD, ThreadListEntry) as PETHREAD;
                            KeSetDisableBoostThread(core::ptr::addr_of_mut!((*(Thread as *mut _ETHREAD)).Tcb), DisableBoost);
                            Next = (*Next).Flink;
                        }
                    });
                    ExReleaseRundownProtection(core::ptr::addr_of_mut!((*process).RundownProtect));

                    Status = STATUS_SUCCESS;
                } else {
                    Status = STATUS_PROCESS_IS_TERMINATING;
                }
            }
        }

        ProcessDebugFlags => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                DebugFlags = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if (DebugFlags & !1) != 0 {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    if (DebugFlags & 1) != 0 {
                        PspClearProcessFlag(process, PSF_NO_DEBUG_INHERIT_BIT);
                    } else {
                        PspSetProcessFlag(process, PSF_NO_DEBUG_INHERIT_BIT);
                    }
                    Status = STATUS_SUCCESS;
                }
            }
        }

        ProcessEnableAlignmentFaultFixup => {
            if ProcessInformationLength != core::mem::size_of::<BOOLEAN>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                EnableFixup = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if EnableFixup != 0 {
                    (*process).DefaultHardErrorProcessing |= SEM_NOALIGNMENTFAULTEXCEPT;
                } else {
                    (*process).DefaultHardErrorProcessing &= !SEM_NOALIGNMENTFAULTEXCEPT;
                }

                KeSetAutoAlignmentProcess(core::ptr::addr_of_mut!((*process).Pcb), 0u8);
                Status = STATUS_SUCCESS;
            }
        }

        ProcessUserModeIOPL => {
            if SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode) == 0 {
                DPRINT1!("Need TCB to set IOPL\n");
                Status = STATUS_PRIVILEGE_NOT_HELD;
            } else {
                #[cfg(target_arch = "x86")]
                {
                    Ke386SetIOPL();
                }
                #[cfg(target_arch = "x86_64")]
                {
                    if (ExGetPreviousMode() != 0i8) &&
                       (RtlRosGetAppcompatVersion() > _WIN32_WINNT_WS03)
                    {
                        Status = STATUS_NOT_IMPLEMENTED;
                    }
                }
                #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
                {
                    Status = STATUS_NOT_IMPLEMENTED;
                }
            }
        }

        ProcessExecuteFlags => {
            if ProcessInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else if ProcessHandle != NtCurrentProcess() {
                Status = STATUS_INVALID_PARAMETER;
            } else {
                NoExecute = match ntkrnl_sys::probe::read_back(ProcessInformation as PULONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                Status = MmSetExecuteOptions(NoExecute);
            }
        }

        ProcessDeviceMap => {
            if ProcessInformationLength != core::mem::size_of::<HANDLE>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                DirectoryHandle = match ntkrnl_sys::probe::read_back(ProcessInformation as PHANDLE) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                Status = ObSetDeviceMap(Process, DirectoryHandle);
            }
        }

        ProcessLdtInformation | ProcessLdtSize | ProcessIoPortHandlers => {
            DPRINT1!("VDM/16-bit Request not implemented: %lu\n", ProcessInformationClass);
            Status = STATUS_NOT_IMPLEMENTED;
        }

        ProcessQuotaLimits => {
            Status = PspSetQuotaLimits(
                Process,
                1,
                ProcessInformation,
                ProcessInformationLength,
                PreviousMode,
            );
        }

        ProcessWorkingSetWatch => {
            DPRINT1!("WS watch not implemented\n");
            Status = STATUS_NOT_IMPLEMENTED;
        }

        ProcessHandleTracing => {
            DPRINT1!("Handle tracing not implemented\n");
            Status = STATUS_NOT_IMPLEMENTED;
        }

        _ => {
            let class = class_names::process_class(ProcessInformationClass as u32);
            DPRINT1!("Invalid Server 2003 Info Class: %s\n", class.as_ptr());
            Status = STATUS_INVALID_INFO_CLASS;
        }
    } }

    ObDereferenceObject(Process as PVOID);
    Status
}

/// vibeos-private NtSetInformationThread class: stage the calling thread's
/// PROC_THREAD_ATTRIBUTE_HANDLE_LIST for its next NtCreateProcessEx (`length` 0 clears it).
/// Far above Windows' THREADINFOCLASS range so it can never collide; only kernel32 uses it.
pub const VIBE_THREAD_INHERIT_HANDLE_LIST_CLASS: u32 = 0x5642_0001;

#[no_mangle]
pub unsafe extern "system" fn NtSetInformationThread(
    ThreadHandle: HANDLE,
    ThreadInformationClass: THREADINFOCLASS,
    ThreadInformation: PVOID,
    ThreadInformationLength: ULONG,
) -> NTSTATUS {
    let SetAccess = thread_set_access(ThreadInformationClass);
    let ThreadHandle = opaque_ptr(ThreadHandle);
    let ThreadInformation = opaque_ptr(ThreadInformation);
    let mut Thread: PETHREAD = core::ptr::null_mut();
    let PreviousMode: KPROCESSOR_MODE = ExGetPreviousMode();
    let mut TokenHandle: HANDLE = core::ptr::null_mut();
    let mut Priority: KPRIORITY = 0;
    let mut Affinity: KAFFINITY = 0;
    let mut Address: PVOID = core::ptr::null_mut();
    let mut DisableBoost: ULONG_PTR = 0;
    let mut IdealProcessor: ULONG_PTR = 0;
    let mut Break: ULONG_PTR = 0;
    let mut TlsIndex: ULONG_PTR = 0;

    if ThreadInformationClass as u32 == VIBE_THREAD_INHERIT_HANDLE_LIST_CLASS {
        // kernel32's PROC_THREAD_ATTRIBUTE_HANDLE_LIST staging (ob-rust inherit_list.rs). Only
        // the calling thread: the list describes the next process it creates.
        extern "system" {
            fn ObVibeStageInheritList(Handles: *const HANDLE, Length: ULONG, Mode: KPROCESSOR_MODE) -> NTSTATUS;
        }
        if ThreadHandle as isize != -2 {
            return STATUS_INVALID_PARAMETER;
        }
        return ObVibeStageInheritList(ThreadInformation as *const HANDLE, ThreadInformationLength, PreviousMode);
    }
    if ThreadInformationClass as u32 == crate::mitigation::THREAD_DYNAMIC_CODE_POLICY_CLASS {
        return crate::mitigation::set_thread_dynamic_code(
            ThreadHandle, ThreadInformation, ThreadInformationLength, PreviousMode);
    }

    let Status = DefaultSetInfoBufferCheck(
        ThreadInformationClass,
        core::ptr::addr_of!(PsThreadInfoClass),
        PS_THREAD_INFO_CLASS_COUNT,
        ThreadInformation,
        ThreadInformationLength,
        PreviousMode,
    );
    if Status < 0 {
        let class = class_names::thread_class(ThreadInformationClass as u32);
        DPRINT1!(
            "NtSetInformationThread(ThreadInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
            class.as_ptr(),
            Status
        );
        return Status;
    }

    // One token for the whole call; a `return` below leaves the closure with the status.
    with_token::<BelowDispatch, _>(|mut run| {
    let mut Status: NTSTATUS;
    let mut Process: PEPROCESS;
    let mut Teb: PTEB;
    let mut ProcThread: PETHREAD;
    let mut HasPrivilege: BOOLEAN;
    let mut ExpansionSlots: *mut PVOID;
    'class: { match ThreadInformationClass {
        ThreadPriority => {
            if ThreadInformationLength != core::mem::size_of::<KPRIORITY>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Priority = match ntkrnl_sys::probe::read_back(ThreadInformation as *const LONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if (Priority > HIGH_PRIORITY as LONG) || (Priority <= LOW_PRIORITY as LONG) {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    if Priority >= LOW_REALTIME_PRIORITY as LONG {
                        HasPrivilege = SeCheckPrivilegedObject(
                            SeIncreaseBasePriorityPrivilege,
                            ThreadHandle,
                            SetAccess,
                            PreviousMode,
                        );
                        if HasPrivilege == 0 {
                            DPRINT1!("Privilege to change priority to %lx lacking\n", Priority);
                            return STATUS_PRIVILEGE_NOT_HELD;
                        }
                    }

                    Status = ObReferenceObjectByHandle(
                        ThreadHandle,
                        SetAccess,
                        PsThreadType,
                        PreviousMode,
                        &mut Thread as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        KeSetPriorityThread(core::ptr::addr_of_mut!((*(Thread.as_ptr() as *mut _ETHREAD)).Tcb), Priority);

                        drop(Thread);
                    }
                }
            }
        }

        ThreadBasePriority => {
            if ThreadInformationLength != core::mem::size_of::<LONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Priority = match ntkrnl_sys::probe::read_back(ThreadInformation as *const LONG) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                // The two special priorities are permitted outside the normal
                // range. Other outliers require a real-time process.
                if (Priority > THREAD_BASE_PRIORITY_MAX || Priority < THREAD_BASE_PRIORITY_MIN)
                    && Priority != THREAD_BASE_PRIORITY_LOWRT + 1
                    && Priority != THREAD_BASE_PRIORITY_IDLE - 1
                    && (*(PsGetCurrentProcess() as *mut _EPROCESS)).PriorityClass
                        != PROCESS_PRIORITY_CLASS_REALTIME as UCHAR
                {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    Status = ObReferenceObjectByHandle(
                        ThreadHandle,
                        SetAccess,
                        PsThreadType,
                        PreviousMode,
                        &mut Thread as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        KeSetBasePriorityThread(core::ptr::addr_of_mut!((*(Thread.as_ptr() as *mut _ETHREAD)).Tcb), Priority);
                        drop(Thread);
                    }
                }
            }
        }

        ThreadAffinityMask => {
            if ThreadInformationLength != core::mem::size_of::<ULONG_PTR>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Affinity = match ntkrnl_sys::probe::read_back(ThreadInformation as *const ULONG_PTR) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                if Affinity == 0 {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    Status = ObReferenceObjectByHandle(
                        ThreadHandle,
                        SetAccess,
                        PsThreadType,
                        PreviousMode,
                        &mut Thread as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        Process = (*(Thread.as_ptr() as *mut _ETHREAD)).ThreadsProcess as PEPROCESS;

                        if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*(Process as *mut _EPROCESS)).RundownProtect)) != 0 {
                            // The thread reference and process rundown outlive this shared hold.
                            run.with_push_lock(
                                &raw mut (*(Process as *mut _EPROCESS)).ProcessLock,
                                ntkrnl_sys::locks::Mode::Shared,
                                || {
                                    let combined = Affinity & (*(Process as *mut _EPROCESS)).Pcb.Affinity;
                                    if combined != Affinity {
                                        Status = STATUS_INVALID_PARAMETER;
                                    } else {
                                        KeSetAffinityThread(
                                            &raw mut (*(Thread.as_ptr() as *mut _ETHREAD)).Tcb,
                                            combined,
                                        );
                                    }
                                },
                            );
                            ExReleaseRundownProtection(core::ptr::addr_of_mut!((*(Process as *mut _EPROCESS)).RundownProtect));
                        } else {
                            Status = STATUS_PROCESS_IS_TERMINATING;
                        }

                        drop(Thread);
                    }
                }
            }
        }

        ThreadImpersonationToken => {
            if ThreadInformationLength != core::mem::size_of::<HANDLE>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                TokenHandle = match ntkrnl_sys::probe::read_back(ThreadInformation as PHANDLE) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    THREAD_SET_THREAD_TOKEN,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    Status = PsAssignImpersonationToken(Thread.as_ptr(), TokenHandle);

                    drop(Thread);
                }
            }
        }

        ThreadQuerySetWin32StartAddress => {
            if ThreadInformationLength != core::mem::size_of::<ULONG_PTR>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Address = match ntkrnl_sys::probe::read_back(ThreadInformation as *mut PVOID) { Ok(v) => v, Err(s) => { Status = s; break 'class; } };

                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    SetAccess,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    (*(Thread.as_ptr() as *mut _ETHREAD)).Win32StartAddress = Address;

                    drop(Thread);
                }
            }
        }

        ThreadIdealProcessor => {
            // A ULONG on every arch (Windows 11 accepts exactly 4 bytes), and the success
            // status is the PREVIOUS ideal processor, which kernel32's SetThreadIdealProcessor
            // returns as its result. The C wanted a ULONG_PTR and returned STATUS_SUCCESS.
            if ThreadInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                IdealProcessor = match ntkrnl_sys::probe::read_back(ThreadInformation as PULONG) { Ok(v) => v as ULONG_PTR, Err(s) => { Status = s; break 'class; } };

                if IdealProcessor > MAXIMUM_PROCESSORS as ULONG_PTR {
                    Status = STATUS_INVALID_PARAMETER;
                } else {
                    Status = ObReferenceObjectByHandle(
                        ThreadHandle,
                        SetAccess,
                        PsThreadType,
                        PreviousMode,
                        &mut Thread as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        Status = KeSetIdealProcessorThread(
                            core::ptr::addr_of_mut!((*(Thread.as_ptr() as *mut _ETHREAD)).Tcb),
                            IdealProcessor as UCHAR,
                        ) as NTSTATUS;

                        let ideal = (*(Thread.as_ptr() as *mut _ETHREAD)).Tcb.IdealProcessor;
                        crate::security::with_teb(Thread.as_ptr(), PsGetCurrentThread(), |teb| {
                            let _ = ntkrnl_sys::probe::write_back(
                                core::ptr::addr_of_mut!((*teb).IdealProcessor), ideal);
                        });

                        drop(Thread);
                    }
                }
            }
        }

        ThreadPriorityBoost => {
            // A ULONG, as the query side and kernel32's SetThreadPriorityBoost have it. The C
            // demands sizeof(ULONG_PTR), so SetThreadPriorityBoost failed with ERROR_BAD_LENGTH
            // on every 64-bit arch; Windows 11 accepts exactly 4 bytes on x64 and x86 alike.
            if ThreadInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                DisableBoost = match ntkrnl_sys::probe::read_back(ThreadInformation as PULONG) { Ok(v) => v as ULONG_PTR, Err(s) => { Status = s; break 'class; } };

                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    SetAccess,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    KeSetDisableBoostThread(core::ptr::addr_of_mut!((*(Thread.as_ptr() as *mut _ETHREAD)).Tcb), (DisableBoost != 0) as BOOLEAN);

                    drop(Thread);
                }
            }
        }

        ThreadZeroTlsCell => {
            if ThreadInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                TlsIndex = match ntkrnl_sys::probe::read_back(ThreadInformation as PULONG) { Ok(v) => v as ULONG_PTR, Err(s) => { Status = s; break 'class; } };

                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    SetAccess,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    if Thread.as_ptr() != PsGetCurrentThread() {
                        Status = STATUS_INVALID_PARAMETER;
                        drop(Thread);
                    } else {
                        Process = (*(Thread.as_ptr() as *mut _ETHREAD)).ThreadsProcess as PEPROCESS;

                        // A 32-bit guest's TLS cells live in TEB32, not TEB64.
                        // TEB64's low slots belong to WoW64 itself (slot 1 is
                        // WOW64_TLS_CPURESERVED, wow64.dll's per-thread guest
                        // register file), so zeroing TEB64 here let a guest
                        // TlsFree() wipe that pointer for EVERY thread in the
                        // process — the guest then took a breakpoint with no CPU
                        // area and wow64.dll faulted inside its own VEH.
                        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
                        let IsWow64 = !(*(Process as *mut _EPROCESS)).Wow64Process.is_null();
                        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
                        let IsWow64 = false;

                        ProcThread = PsGetNextProcessThread(Process, core::ptr::null_mut());
                        while !ProcThread.is_null() {
                            if ExAcquireRundownProtection(core::ptr::addr_of_mut!((*(ProcThread as *mut _ETHREAD)).RundownProtect)) != 0 {
                                Teb = (*(ProcThread as *mut _ETHREAD)).Tcb.Teb;
                                // The slots are user memory. The last expansion slot counts too; the C leaves it out.
                                if !Teb.is_null() && IsWow64 {
                                    // TEB32 shares TEB64's combined region
                                    // (MmCreateTeb); its TlsSlots are ULONG.
                                    let Teb32 =
                                        (Teb as *mut u8).add(ntkrnl_sys::wow64::WOW64_TEB32_OFFSET);
                                    if TlsIndex > (TLS_MINIMUM_AVAILABLE - 1) as ULONG_PTR {
                                        if TlsIndex < (TLS_MINIMUM_AVAILABLE + TLS_EXPANSION_SLOTS) as ULONG_PTR {
                                            let Exp32 = ntkrnl_sys::probe::read_back(Teb32.add(0xF94) as *const u32).unwrap_or(0); // nolint: magic-offset (TEB32.TlsExpansionSlots)
                                            if Exp32 != 0 {
                                                let _ = ntkrnl_sys::probe::probe_write_user(
                                                    (Exp32 as ULONG_PTR as *mut u32)
                                                        .wrapping_add((TlsIndex - TLS_MINIMUM_AVAILABLE as ULONG_PTR) as usize),
                                                    0,
                                                    UserMode as KPROCESSOR_MODE,
                                                );
                                            }
                                        }
                                    } else {
                                        let _ = ntkrnl_sys::probe::write_back(Teb32.add(0xE10 + TlsIndex as usize * 4) as *mut u32, 0); // nolint: magic-offset (TEB32.TlsSlots)
                                    }
                                } else if !Teb.is_null() {
                                    if TlsIndex > (TLS_MINIMUM_AVAILABLE - 1) as ULONG_PTR {
                                        if TlsIndex < (TLS_MINIMUM_AVAILABLE + TLS_EXPANSION_SLOTS) as ULONG_PTR {
                                            ExpansionSlots = ntkrnl_sys::probe::read_back(core::ptr::addr_of!((*Teb).TlsExpansionSlots)).unwrap_or(core::ptr::null_mut());
                                            if !ExpansionSlots.is_null() {
                                                let _ = ntkrnl_sys::probe::probe_write_user(
                                                    ExpansionSlots.wrapping_add((TlsIndex - TLS_MINIMUM_AVAILABLE as ULONG_PTR) as usize),
                                                    core::ptr::null_mut(),
                                                    UserMode as KPROCESSOR_MODE,
                                                );
                                            }
                                        }
                                    } else {
                                        let _ = ntkrnl_sys::probe::write_back(
                                            core::ptr::addr_of_mut!((*Teb).TlsSlots[TlsIndex as usize]), core::ptr::null_mut());
                                    }
                                }

                                ExReleaseRundownProtection(core::ptr::addr_of_mut!((*(ProcThread as *mut _ETHREAD)).RundownProtect));
                            }

                            ProcThread = PsGetNextProcessThread(Process, ProcThread);
                        }

                        drop(Thread);
                    }
                }
            }
        }

        ThreadBreakOnTermination => {
            if ThreadInformationLength != core::mem::size_of::<ULONG>() as ULONG {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Break = match ntkrnl_sys::probe::read_back(ThreadInformation as PULONG) { Ok(v) => v as ULONG_PTR, Err(s) => { Status = s; break 'class; } };

                if SeSinglePrivilegeCheck(SeDebugPrivilege, PreviousMode) == 0 {
                    Status = STATUS_PRIVILEGE_NOT_HELD;
                } else {
                    Status = ObReferenceObjectByHandle(
                        ThreadHandle,
                        SetAccess,
                        PsThreadType,
                        PreviousMode,
                        &mut Thread as *mut _ as *mut PVOID,
                        core::ptr::null_mut(),
                    );
                    if Status >= 0 {
                        // SAFETY: the successful handle lookup transferred one reference.
                        let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                            return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                        };
                        if Break != 0 {
                            PspSetCrossThreadFlag(Thread.as_ptr() as *mut _ETHREAD, CT_BREAK_ON_TERMINATION_BIT);
                        } else {
                            PspClearCrossThreadFlag(Thread.as_ptr() as *mut _ETHREAD, CT_BREAK_ON_TERMINATION_BIT);
                        }

                        drop(Thread);
                    }
                }
            }
        }

        ThreadHideFromDebugger => {
            if ThreadInformationLength != 0 {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    SetAccess,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    PspSetCrossThreadFlag(Thread.as_ptr() as *mut _ETHREAD, CT_HIDE_FROM_DEBUGGER_BIT);

                    drop(Thread);
                }
            }
        }

        ThreadNameInformation => {
            if ThreadInformationLength != core::mem::size_of::<UNICODE_STRING>() as ULONG {
                return STATUS_INFO_LENGTH_MISMATCH;
            }
            // Windows 10 takes THREAD_SET_LIMITED_INFORMATION here (SetAccess); the C asks for
            // the full right on purpose, since some tools misuse thread names.
            Status = ObReferenceObjectByHandle(
                ThreadHandle,
                THREAD_SET_INFORMATION,
                PsThreadType,
                PreviousMode,
                &mut Thread as *mut _ as *mut PVOID,
                core::ptr::null_mut(),
            );
            if Status < 0 {
                return Status;
            }
            // SAFETY: the successful handle lookup transferred one reference.
            let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
            };

            // The capture below reads a string without a buffer as empty; Windows refuses one that has a length.
            match ntkrnl_sys::probe::read_back(ThreadInformation as *const UNICODE_STRING) {
                Ok(Name) if Name.Length != 0 && Name.Buffer.is_null() => return ntkrnl_sys::constants::STATUS_ACCESS_VIOLATION,
                Ok(_) => {}
                Err(s) => return s,
            }
            let mut Captured: UNICODE_STRING = core::mem::zeroed();
            Status = ProbeAndCaptureUnicodeString(&mut Captured, PreviousMode, ThreadInformation as *const UNICODE_STRING);
            if Status < 0 {
                return Status;
            }
            // An empty name is no name. The string and its text share one allocation.
            let mut NewName: PUNICODE_STRING = core::ptr::null_mut();
            if Captured.Length > 0 {
                let size = core::mem::size_of::<UNICODE_STRING>() + Captured.Length as usize;
                NewName = ExAllocatePoolWithTag(ntkrnl_sys::mm::NonPagedPool, size as _, TAG_THREAD_NAME) as PUNICODE_STRING;
                if NewName.is_null() {
                    Status = ntkrnl_sys::base::STATUS_INSUFFICIENT_RESOURCES;
                } else {
                    (*NewName).Length = Captured.Length;
                    (*NewName).MaximumLength = Captured.Length;
                    (*NewName).Buffer = NewName.add(1) as _;
                    RtlCopyMemory((*NewName).Buffer as PVOID, Captured.Buffer as PVOID, Captured.Length as usize);
                }
            }
            ReleaseCapturedUnicodeString(&mut Captured, PreviousMode);

            if Status >= 0 {
                let thread = Thread.as_ptr() as *mut _ETHREAD;
                let OldName = run.with_push_lock(&raw mut (*thread).ThreadLock, ntkrnl_sys::locks::Mode::Exclusive, || {
                    core::mem::replace(&mut (*thread).ThreadName, NewName)
                });
                if !OldName.is_null() {
                    ExFreePoolWithTag(OldName as PVOID, TAG_THREAD_NAME);
                }
            }
            drop(Thread);
        }

        _ => {
            let class = class_names::thread_class(ThreadInformationClass as u32);
            DPRINT1!("Not implemented: %s\n", class.as_ptr());
            Status = STATUS_NOT_IMPLEMENTED;
        }
    } }

    Status
    })
}

#[no_mangle]
pub unsafe extern "system" fn NtQueryInformationThread(
    ThreadHandle: HANDLE,
    ThreadInformationClass: THREADINFOCLASS,
    ThreadInformation: PVOID,
    ThreadInformationLength: ULONG,
    ReturnLength: PULONG,
) -> NTSTATUS {
    let ThreadHandle = opaque_ptr(ThreadHandle);
    let ThreadInformation = opaque_ptr(ThreadInformation);
    let ReturnLength = opaque_ptr(ReturnLength);
    let mut Thread: PETHREAD = core::ptr::null_mut();
    let PreviousMode: KPROCESSOR_MODE = ExGetPreviousMode();
    let mut Status: NTSTATUS;
    let Access: ULONG;
    let mut Length: ULONG = 0;
    let mut OldIrql: KIRQL = 0;
    let mut ThreadTerminated: ULONG;

    Status = DefaultQueryInfoBufferCheck(
        ThreadInformationClass,
        core::ptr::addr_of!(PsThreadInfoClass),
        PS_THREAD_INFO_CLASS_COUNT,
        ICIF_PROBE_READ,
        ThreadInformation,
        ThreadInformationLength,
        ReturnLength,
        core::ptr::null_mut(),
        PreviousMode,
    );
    if Status < 0 {
        let class = class_names::thread_class(ThreadInformationClass as u32);
        DPRINT1!(
            "NtQueryInformationThread(ThreadInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
            class.as_ptr(),
            Status
        );
        return Status;
    }

    Access = thread_query_access(ThreadInformationClass);

    // The C fills ThreadInformation in place under _SEH2_TRY; a user-mode caller's
    // buffer is a pool copy here, copied back once at the end (OutputBounce).
    let bounce = match OutputBounce::new(ThreadInformation, ThreadInformationLength as usize, PreviousMode) {
        Ok(b) => b,
        Err(s) => return s,
    };
    let ThreadInformation = bounce.buffer();
    let InfoMode = bounce.mode(PreviousMode);
    let ThreadBasicInfo = ThreadInformation as PTHREAD_BASIC_INFORMATION;
    let ThreadTime = ThreadInformation as PKERNEL_USER_TIMES;

    match ThreadInformationClass {
        ThreadBasicInformation => {
            Length = core::mem::size_of::<THREAD_BASIC_INFORMATION>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let thread = Thread.as_ptr() as *mut _ETHREAD;
                    (*ThreadBasicInfo).ExitStatus = (*thread).__bindgen_anon_2.ExitStatus;
                    (*ThreadBasicInfo).TebBaseAddress = (*thread).Tcb.Teb as PVOID;
                    (*ThreadBasicInfo).ClientId = (*thread).Cid;
                    (*ThreadBasicInfo).AffinityMask = (*thread).Tcb.Affinity;
                    (*ThreadBasicInfo).Priority = (*thread).Tcb.Priority as LONG;
                    (*ThreadBasicInfo).BasePriority = KeQueryBasePriorityThread(core::ptr::addr_of_mut!((*thread).Tcb));

                    drop(Thread);
                }
            }
        }

        ThreadTimes => {
            Length = core::mem::size_of::<KERNEL_USER_TIMES>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let thread = Thread.as_ptr() as *mut _ETHREAD;
                    (*ThreadTime).KernelTime.QuadPart = (kthread_kernel_time(thread) as LONGLONG) * (KeMaximumIncrement as LONGLONG);
                    (*ThreadTime).UserTime.QuadPart = (kthread_user_time(thread) as LONGLONG) * (KeMaximumIncrement as LONGLONG);
                    (*ThreadTime).CreateTime = (*thread).CreateTime;

                    if KeReadStateThread(core::ptr::addr_of_mut!((*thread).Tcb)) != 0 {
                        (*ThreadTime).ExitTime = (*thread).__bindgen_anon_1.ExitTime;
                    } else {
                        (*ThreadTime).ExitTime.QuadPart = 0;
                    }

                    drop(Thread);
                }
            }
        }

        ThreadQuerySetWin32StartAddress => {
            Length = core::mem::size_of::<PVOID>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    *(ThreadInformation as *mut PVOID) = (*(Thread.as_ptr() as *mut _ETHREAD)).Win32StartAddress;

                    drop(Thread);
                }
            }
        }

        ThreadPerformanceCount => {
            Length = core::mem::size_of::<LARGE_INTEGER>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    (*(ThreadInformation as *mut LARGE_INTEGER)).QuadPart = 0;

                    drop(Thread);
                }
            }
        }

        ThreadAmILastThread => {
            Length = core::mem::size_of::<ULONG>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                // This class always refers to the CURRENT thread, whatever handle came
                // with it (upstream 32bb061415f).
                let process = (*(PsGetCurrentThread() as *mut _ETHREAD)).ThreadsProcess as *mut _EPROCESS;
                // Divergence from the old C, which answered "is ThreadListHead one entry
                // long". That list still holds EXITED threads whose objects a handle keeps
                // alive, while NtTerminateThread(NULL) refuses with STATUS_CANT_TERMINATE_SELF
                // on ActiveThreads == 1 (LIVE threads). With the two disagreeing, kernel32's
                // ExitThread was told "not last", had its self-termination refused, and spun
                // in its unreachable loop: svchost's main thread did it on arm64 once its
                // services had all exited. Upstream reached the same answer in 32bb061415f.
                *(ThreadInformation as PULONG) = ((*process).ActiveThreads == 1) as ULONG;
                Status = STATUS_SUCCESS;
            }
        }

        ThreadIsIoPending => {
            Length = core::mem::size_of::<ULONG>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    // [guard] KeRaiseIrql(APC_LEVEL as KIRQL, &mut OldIrql);
                    let irql_guard = unsafe { ntkrnl_sys::guards::IrqlGuard::raise(APC_LEVEL as KIRQL) };

                    *(ThreadInformation as PULONG) = if IsListEmpty(core::ptr::addr_of_mut!((*(Thread.as_ptr() as *mut _ETHREAD)).IrpList)) == 0 {
                        1
                    } else {
                        0
                    };

                    drop(irql_guard);

                    drop(Thread);
                }
            }
        }

        ThreadDescriptorTableEntry => {
            #[cfg(target_arch = "x86")]
            {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    Status = PspQueryDescriptorThread(
                        Thread.as_ptr(),
                        ThreadInformation,
                        ThreadInformationLength,
                        ReturnLength,
                    );

                    drop(Thread);
                }
            }
            #[cfg(not(target_arch = "x86"))]
            {
                Status = STATUS_NOT_IMPLEMENTED;
            }
        }

        ThreadPriorityBoost => {
            Length = core::mem::size_of::<ULONG>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let boost_val = if kthread_disable_boost(Thread.as_ptr() as *mut _ETHREAD) != 0 { 1u32 } else { 0u32 };
                    if let Err(s) = probe_write_user::<ULONG>(ThreadInformation as PULONG, boost_val, InfoMode) {
                        return s;
                    }

                    drop(Thread);
                }
            }
        }

        ThreadBreakOnTermination => {
            Length = core::mem::size_of::<ULONG>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    if let Err(s) = probe_write_user::<ULONG>(ThreadInformation as PULONG, (*(Thread.as_ptr() as *mut _ETHREAD)).__bindgen_anon_7.__bindgen_anon_1.BreakOnTermination(), InfoMode) {
                        return s;
                    }

                    drop(Thread);
                }
            }
        }

        // Not in the C (Windows 2003 has only the set).
        ThreadHideFromDebugger => {
            Length = core::mem::size_of::<BOOLEAN>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    let hidden = (*(Thread.as_ptr() as *mut _ETHREAD)).__bindgen_anon_7.__bindgen_anon_1.HideFromDebugger();
                    if let Err(s) = probe_write_user::<BOOLEAN>(ThreadInformation as *mut BOOLEAN, (hidden != 0) as BOOLEAN, InfoMode) {
                        return s;
                    }

                    drop(Thread);
                }
            }
        }

        ThreadIsTerminated => {
            Length = core::mem::size_of::<ULONG>() as ULONG;

            if ThreadInformationLength != Length {
                Status = STATUS_INFO_LENGTH_MISMATCH;
            } else {
                Status = ObReferenceObjectByHandle(
                    ThreadHandle,
                    Access,
                    PsThreadType,
                    PreviousMode,
                    &mut Thread as *mut _ as *mut PVOID,
                    core::ptr::null_mut(),
                );
                if Status >= 0 {
                    // SAFETY: the successful handle lookup transferred one reference.
                    let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                        return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                    };
                    ThreadTerminated = PsIsThreadTerminating(Thread.as_ptr()) as ULONG;

                    let term_val = if ThreadTerminated != 0 { 1u32 } else { 0u32 };
                    if let Err(s) = probe_write_user::<ULONG>(ThreadInformation as PULONG, term_val, InfoMode) {
                        return s;
                    }

                    drop(Thread);
                }
            }
        }

        ThreadNameInformation => {
            Status = ObReferenceObjectByHandle(
                ThreadHandle,
                Access,
                PsThreadType,
                PreviousMode,
                &mut Thread as *mut _ as *mut PVOID,
                core::ptr::null_mut(),
            );
            if Status >= 0 {
                // SAFETY: the successful handle lookup transferred one reference.
                let Some(Thread) = crate::HANDLE_REFS.adopt(Thread) else {
                    return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;
                };
                let thread = Thread.as_ptr() as *mut _ETHREAD;
                let Info = ThreadInformation as PUNICODE_STRING;
                with_token::<BelowDispatch, _>(|mut run| {
                    run.with_push_lock(&raw mut (*thread).ThreadLock, ntkrnl_sys::locks::Mode::Shared, || {
                        let Name = (*thread).ThreadName;
                        let bytes = if Name.is_null() { 0 } else { (*Name).Length };
                        Length = core::mem::size_of::<UNICODE_STRING>() as ULONG + bytes as ULONG;
                        if ThreadInformationLength < Length {
                            // As on Windows, not STATUS_INFO_LENGTH_MISMATCH.
                            Status = STATUS_BUFFER_TOO_SMALL;
                            return;
                        }
                        (*Info).Length = bytes;
                        (*Info).MaximumLength = bytes;
                        // NULL for an empty name, as in the C; Windows points past the end of the data.
                        (*Info).Buffer = core::ptr::null_mut();
                        if bytes > 0 {
                            (*Info).Buffer = Info.add(1) as _;
                            RtlCopyMemory((*Info).Buffer as PVOID, (*Name).Buffer as PVOID, bytes as usize);
                        }
                    })
                });
                if Status >= 0 {
                    // The text's address in the caller's buffer, not in the pool copy.
                    bounce.rebase(&raw mut (*Info).Buffer);
                }
                drop(Thread);
            }
        }

        _ => {
            let class = class_names::thread_class(ThreadInformationClass as u32);
            DPRINT1!("Not implemented: %s\n", class.as_ptr());
            Status = STATUS_NOT_IMPLEMENTED;
        }
    }

    if let Err(s) = bounce.finish(Status) {
        return s;
    }

    if !ReturnLength.is_null() {
        if let Err(s) = probe_write_user::<ULONG>(ReturnLength as PULONG, Length, PreviousMode) {
            return s;
        }
    }

    Status
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:         ReactOS Kernel
//  * LICENSE:         GPL - See COPYING in the top level directory
//  * FILE:            ntoskrnl/ps/query.c
//  * PURPOSE:         Process Manager: Thread/Process Query/Set Information
//  * PROGRAMMERS:     Alex Ionescu (alex.ionescu@reactos.org)
//  *                  Thomas Weidenmueller (w3seek@reactos.org)
//  *                  Eric Kohl
//  */
//
// /* INCLUDES ******************************************************************/
//
// #include <ntoskrnl.h>
// #define NDEBUG
// #include <debug.h>
//
// /* Debugging Level */
// ULONG PspTraceLevel = 0;
//
// /* PRIVATE FUNCTIONS *********************************************************/
//
// NTSTATUS
// NTAPI
// PsReferenceProcessFilePointer(
//     _In_ PEPROCESS Process,
//     _Outptr_ PFILE_OBJECT *FileObject)
// {
//     PSECTION Section;
//     PAGED_CODE();
//
//     /* Lock the process */
//     if (!ExAcquireRundownProtection(&Process->RundownProtect))
//     {
//         return STATUS_PROCESS_IS_TERMINATING;
//     }
//
//     /* Get the section */
//     Section = Process->SectionObject;
//     if (Section)
//     {
//         /* Get the file object and reference it */
//         *FileObject = MmGetFileObjectForSection((PVOID)Section);
//         ObReferenceObject(*FileObject);
//     }
//
//     /* Release the protection */
//     ExReleaseRundownProtection(&Process->RundownProtect);
//
//     /* Return status */
//     return Section ? STATUS_SUCCESS : STATUS_UNSUCCESSFUL;
// }
//
// #if DBG
// static
// PCSTR
// PspDumpProcessInfoClassName(
//     _In_ PROCESSINFOCLASS ProcessInformationClass)
// {
//     static CHAR UnknownClassName[11];
//
// #define DBG_PROCESS_INFO_CLASS(InfoClass)   [InfoClass] = #InfoClass
//     static const PCSTR ProcessInfoClasses[] =
//     {
//         DBG_PROCESS_INFO_CLASS(ProcessBasicInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessQuotaLimits),
//         DBG_PROCESS_INFO_CLASS(ProcessVmCounters),
//         DBG_PROCESS_INFO_CLASS(ProcessTimes),
//         DBG_PROCESS_INFO_CLASS(ProcessBasePriority),
//         DBG_PROCESS_INFO_CLASS(ProcessRaisePriority),
//         DBG_PROCESS_INFO_CLASS(ProcessDebugPort),
//         DBG_PROCESS_INFO_CLASS(ProcessExceptionPort),
//         DBG_PROCESS_INFO_CLASS(ProcessAccessToken),
//         DBG_PROCESS_INFO_CLASS(ProcessLdtInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessLdtSize),
//         DBG_PROCESS_INFO_CLASS(ProcessDefaultHardErrorMode),
//         DBG_PROCESS_INFO_CLASS(ProcessIoPortHandlers),
//         DBG_PROCESS_INFO_CLASS(ProcessPooledUsageAndLimits),
//         DBG_PROCESS_INFO_CLASS(ProcessWorkingSetWatch),
//         DBG_PROCESS_INFO_CLASS(ProcessUserModeIOPL),
//         DBG_PROCESS_INFO_CLASS(ProcessEnableAlignmentFaultFixup),
//         DBG_PROCESS_INFO_CLASS(ProcessPriorityClass),
//         DBG_PROCESS_INFO_CLASS(ProcessWx86Information),
//         DBG_PROCESS_INFO_CLASS(ProcessHandleCount),
//         DBG_PROCESS_INFO_CLASS(ProcessAffinityMask),
//         DBG_PROCESS_INFO_CLASS(ProcessPriorityBoost),
//         DBG_PROCESS_INFO_CLASS(ProcessDeviceMap),
//         DBG_PROCESS_INFO_CLASS(ProcessSessionInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessForegroundInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessWow64Information),
//         DBG_PROCESS_INFO_CLASS(ProcessImageFileName),
//         DBG_PROCESS_INFO_CLASS(ProcessLUIDDeviceMapsEnabled),
//         DBG_PROCESS_INFO_CLASS(ProcessBreakOnTermination),
//         DBG_PROCESS_INFO_CLASS(ProcessDebugObjectHandle),
//         DBG_PROCESS_INFO_CLASS(ProcessDebugFlags),
//         DBG_PROCESS_INFO_CLASS(ProcessHandleTracing),
//         DBG_PROCESS_INFO_CLASS(ProcessIoPriority),
//         DBG_PROCESS_INFO_CLASS(ProcessExecuteFlags),
//         DBG_PROCESS_INFO_CLASS(ProcessTlsInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessCookie),
//         DBG_PROCESS_INFO_CLASS(ProcessImageInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessCycleTime),
//         DBG_PROCESS_INFO_CLASS(ProcessPagePriority),
//         DBG_PROCESS_INFO_CLASS(ProcessInstrumentationCallback),
//         DBG_PROCESS_INFO_CLASS(ProcessThreadStackAllocation),
//         DBG_PROCESS_INFO_CLASS(ProcessWorkingSetWatchEx),
//         DBG_PROCESS_INFO_CLASS(ProcessImageFileNameWin32),
//         DBG_PROCESS_INFO_CLASS(ProcessImageFileMapping),
//         DBG_PROCESS_INFO_CLASS(ProcessAffinityUpdateMode),
//         DBG_PROCESS_INFO_CLASS(ProcessMemoryAllocationMode),
//         DBG_PROCESS_INFO_CLASS(ProcessGroupInformation),
//         DBG_PROCESS_INFO_CLASS(ProcessConsoleHostProcess),
//         DBG_PROCESS_INFO_CLASS(ProcessWindowInformation),
//     };
// #undef DBG_PROCESS_INFO_CLASS
//
//     if (ProcessInformationClass < RTL_NUMBER_OF(ProcessInfoClasses))
//     {
//         return ProcessInfoClasses[ProcessInformationClass];
//     }
//
//     sprintf(UnknownClassName, "%lu", ProcessInformationClass);
//     return UnknownClassName;
// }
//
// static
// PCSTR
// PspDumpThreadInfoClassName(
//     _In_ THREADINFOCLASS ThreadInformationClass)
// {
//     static CHAR UnknownClassName[11];
//
// #define DBG_THREAD_INFO_CLASS(InfoClass)   [InfoClass] = #InfoClass
//     static const PCSTR ThreadInfoClasses[] =
//     {
//         DBG_THREAD_INFO_CLASS(ThreadBasicInformation),
//         DBG_THREAD_INFO_CLASS(ThreadTimes),
//         DBG_THREAD_INFO_CLASS(ThreadPriority),
//         DBG_THREAD_INFO_CLASS(ThreadBasePriority),
//         DBG_THREAD_INFO_CLASS(ThreadAffinityMask),
//         DBG_THREAD_INFO_CLASS(ThreadImpersonationToken),
//         DBG_THREAD_INFO_CLASS(ThreadDescriptorTableEntry),
//         DBG_THREAD_INFO_CLASS(ThreadEnableAlignmentFaultFixup),
//         DBG_THREAD_INFO_CLASS(ThreadEventPair_Reusable),
//         DBG_THREAD_INFO_CLASS(ThreadQuerySetWin32StartAddress),
//         DBG_THREAD_INFO_CLASS(ThreadZeroTlsCell),
//         DBG_THREAD_INFO_CLASS(ThreadPerformanceCount),
//         DBG_THREAD_INFO_CLASS(ThreadAmILastThread),
//         DBG_THREAD_INFO_CLASS(ThreadIdealProcessor),
//         DBG_THREAD_INFO_CLASS(ThreadPriorityBoost),
//         DBG_THREAD_INFO_CLASS(ThreadSetTlsArrayAddress),
//         DBG_THREAD_INFO_CLASS(ThreadIsIoPending),
//         DBG_THREAD_INFO_CLASS(ThreadHideFromDebugger),
//         DBG_THREAD_INFO_CLASS(ThreadBreakOnTermination),
//         DBG_THREAD_INFO_CLASS(ThreadSwitchLegacyState),
//         DBG_THREAD_INFO_CLASS(ThreadIsTerminated),
//         DBG_THREAD_INFO_CLASS(ThreadLastSystemCall),
//         DBG_THREAD_INFO_CLASS(ThreadIoPriority),
//         DBG_THREAD_INFO_CLASS(ThreadCycleTime),
//         DBG_THREAD_INFO_CLASS(ThreadPagePriority),
//         DBG_THREAD_INFO_CLASS(ThreadActualBasePriority),
//         DBG_THREAD_INFO_CLASS(ThreadTebInformation),
//         DBG_THREAD_INFO_CLASS(ThreadCSwitchMon),
//         DBG_THREAD_INFO_CLASS(ThreadCSwitchPmu),
//         DBG_THREAD_INFO_CLASS(ThreadWow64Context),
//         DBG_THREAD_INFO_CLASS(ThreadGroupInformation),
//         DBG_THREAD_INFO_CLASS(ThreadUmsInformation),
//         DBG_THREAD_INFO_CLASS(ThreadCounterProfiling),
//         DBG_THREAD_INFO_CLASS(ThreadIdealProcessorEx),
//         DBG_THREAD_INFO_CLASS(ThreadCpuAccountingInformation),
//         DBG_THREAD_INFO_CLASS(ThreadSuspendCount),
//         DBG_THREAD_INFO_CLASS(ThreadHeterogeneousCpuPolicy),
//         DBG_THREAD_INFO_CLASS(ThreadContainerId),
//         DBG_THREAD_INFO_CLASS(ThreadNameInformation),
//         DBG_THREAD_INFO_CLASS(ThreadSelectedCpuSets),
//         DBG_THREAD_INFO_CLASS(ThreadSystemThreadInformation),
//         DBG_THREAD_INFO_CLASS(ThreadActualGroupAffinity),
//         DBG_THREAD_INFO_CLASS(ThreadDynamicCodePolicyInfo),
//         DBG_THREAD_INFO_CLASS(ThreadExplicitCaseSensitivity),
//         DBG_THREAD_INFO_CLASS(ThreadWorkOnBehalfTicket),
//         DBG_THREAD_INFO_CLASS(ThreadSubsystemInformation),
//         DBG_THREAD_INFO_CLASS(ThreadDbgkWerReportActive),
//         DBG_THREAD_INFO_CLASS(ThreadAttachContainer),
//         DBG_THREAD_INFO_CLASS(ThreadManageWritesToExecutableMemory),
//         DBG_THREAD_INFO_CLASS(ThreadPowerThrottlingState),
//         DBG_THREAD_INFO_CLASS(ThreadWorkloadClass),
//         DBG_THREAD_INFO_CLASS(ThreadCreateStateChange),
//         DBG_THREAD_INFO_CLASS(ThreadApplyStateChange),
//         DBG_THREAD_INFO_CLASS(ThreadStrongerBadHandleChecks),
//         DBG_THREAD_INFO_CLASS(ThreadEffectiveIoPriority),
//         DBG_THREAD_INFO_CLASS(ThreadEffectivePagePriority),
//     };
// #undef DBG_THREAD_INFO_CLASS
//
//     if (ThreadInformationClass < RTL_NUMBER_OF(ThreadInfoClasses))
//     {
//         return ThreadInfoClasses[ThreadInformationClass];
//     }
//
//     sprintf(UnknownClassName, "%lu", ThreadInformationClass);
//     return UnknownClassName;
// }
// #endif // #if DBG
//
// /* PUBLIC FUNCTIONS **********************************************************/
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// NtQueryInformationProcess(
//     _In_ HANDLE ProcessHandle,
//     _In_ PROCESSINFOCLASS ProcessInformationClass,
//     _Out_writes_bytes_to_opt_(ProcessInformationLength, *ReturnLength)
//         PVOID ProcessInformation,
//     _In_ ULONG ProcessInformationLength,
//     _Out_opt_ PULONG ReturnLength)
// {
//     PEPROCESS Process;
//     KPROCESSOR_MODE PreviousMode = ExGetPreviousMode();
//     NTSTATUS Status;
//     ULONG Length = 0;
//
//     PAGED_CODE();
//
//     /* Validate the information class */
//     Status = DefaultQueryInfoBufferCheck(ProcessInformationClass,
//                                          PsProcessInfoClass,
//                                          RTL_NUMBER_OF(PsProcessInfoClass),
//                                          ICIF_PROBE_READ,
//                                          ProcessInformation,
//                                          ProcessInformationLength,
//                                          ReturnLength,
//                                          NULL,
//                                          PreviousMode);
//     if (!NT_SUCCESS(Status))
//     {
// #if DBG
//         DPRINT1("NtQueryInformationProcess(ProcessInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
//                 PspDumpProcessInfoClassName(ProcessInformationClass), Status);
// #endif
//         return Status;
//     }
//
//     if (((ProcessInformationClass == ProcessCookie) ||
//          (ProcessInformationClass == ProcessImageInformation)) &&
//         (ProcessHandle != NtCurrentProcess()))
//     {
//         /*
//          * Retrieving the process cookie is only allowed for the calling process
//          * itself! XP only allows NtCurrentProcess() as process handles even if
//          * a real handle actually represents the current process.
//          */
//         return STATUS_INVALID_PARAMETER;
//     }
//
//     /* Check the information class */
//     switch (ProcessInformationClass)
//     {
//         /* Basic process information */
//         case ProcessBasicInformation:
//         {
//             PPROCESS_BASIC_INFORMATION ProcessBasicInfo = (PPROCESS_BASIC_INFORMATION)ProcessInformation;
//
//             if (ProcessInformationLength != sizeof(PROCESS_BASIC_INFORMATION))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(PROCESS_BASIC_INFORMATION);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Protect writes with SEH */
//             _SEH2_TRY
//             {
//                 /* Write all the information from the EPROCESS/KPROCESS */
//                 ProcessBasicInfo->ExitStatus = Process->ExitStatus;
//                 ProcessBasicInfo->PebBaseAddress = Process->Peb;
//                 ProcessBasicInfo->AffinityMask = Process->Pcb.Affinity;
//                 ProcessBasicInfo->UniqueProcessId = (ULONG_PTR)Process->
//                                                     UniqueProcessId;
//                 ProcessBasicInfo->InheritedFromUniqueProcessId =
//                     (ULONG_PTR)Process->InheritedFromUniqueProcessId;
//                 ProcessBasicInfo->BasePriority = Process->Pcb.BasePriority;
//
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Process quota limits */
//         case ProcessQuotaLimits:
//         {
//             QUOTA_LIMITS_EX QuotaLimits;
//             BOOLEAN Extended;
//
//             if (ProcessInformationLength != sizeof(QUOTA_LIMITS) &&
//                 ProcessInformationLength != sizeof(QUOTA_LIMITS_EX))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = ProcessInformationLength;
//             Extended = (Length == sizeof(QUOTA_LIMITS_EX));
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Indicate success */
//             Status = STATUS_SUCCESS;
//
//             RtlZeroMemory(&QuotaLimits, sizeof(QuotaLimits));
//
//             /* Get max/min working set sizes */
//             QuotaLimits.MaximumWorkingSetSize =
//                 Process->Vm.MaximumWorkingSetSize << PAGE_SHIFT;
//             QuotaLimits.MinimumWorkingSetSize =
//                 Process->Vm.MinimumWorkingSetSize << PAGE_SHIFT;
//
//             /* Get default time limits */
//             QuotaLimits.TimeLimit.QuadPart = -1LL;
//
//             /* Is quota block a default one? */
//             if (Process->QuotaBlock == &PspDefaultQuotaBlock)
//             {
//                 /* Get default pools and pagefile limits */
//                 QuotaLimits.PagedPoolLimit = (SIZE_T)-1;
//                 QuotaLimits.NonPagedPoolLimit = (SIZE_T)-1;
//                 QuotaLimits.PagefileLimit = (SIZE_T)-1;
//             }
//             else
//             {
//                 /* Get limits from non-default quota block */
//                 QuotaLimits.PagedPoolLimit =
//                     Process->QuotaBlock->QuotaEntry[PsPagedPool].Limit;
//                 QuotaLimits.NonPagedPoolLimit =
//                     Process->QuotaBlock->QuotaEntry[PsNonPagedPool].Limit;
//                 QuotaLimits.PagefileLimit =
//                     Process->QuotaBlock->QuotaEntry[PsPageFile].Limit;
//             }
//
//             /* Get additional information, if needed */
//             if (Extended)
//             {
//                 QuotaLimits.Flags |= (Process->Vm.Flags.MaximumWorkingSetHard ?
//                     QUOTA_LIMITS_HARDWS_MAX_ENABLE : QUOTA_LIMITS_HARDWS_MAX_DISABLE);
//                 QuotaLimits.Flags |= (Process->Vm.Flags.MinimumWorkingSetHard ?
//                     QUOTA_LIMITS_HARDWS_MIN_ENABLE : QUOTA_LIMITS_HARDWS_MIN_DISABLE);
//
//                 /* FIXME: Get the correct information */
//                 //QuotaLimits.WorkingSetLimit = (SIZE_T)-1; // Not used on Win2k3, it is set to 0
//                 QuotaLimits.CpuRateLimit.RateData = 0;
//             }
//
//             /* Protect writes with SEH */
//             _SEH2_TRY
//             {
//                 RtlCopyMemory(ProcessInformation, &QuotaLimits, Length);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         case ProcessIoCounters:
//         {
//             PIO_COUNTERS IoCounters = (PIO_COUNTERS)ProcessInformation;
//             PROCESS_VALUES ProcessValues;
//
//             if (ProcessInformationLength != sizeof(IO_COUNTERS))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             Length = sizeof(IO_COUNTERS);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Query IO counters from the process */
//             KeQueryValuesProcess(&Process->Pcb, &ProcessValues);
//
//             _SEH2_TRY
//             {
//                 RtlCopyMemory(IoCounters, &ProcessValues.IoInfo, sizeof(IO_COUNTERS));
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Ignore exception */
//             }
//             _SEH2_END;
//
//             /* Set status to success in any case */
//             Status = STATUS_SUCCESS;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Timing */
//         case ProcessTimes:
//         {
//             PKERNEL_USER_TIMES ProcessTime = (PKERNEL_USER_TIMES)ProcessInformation;
//             ULONG UserTime, KernelTime;
//
//             /* Set the return length */
//             if (ProcessInformationLength != sizeof(KERNEL_USER_TIMES))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             Length = sizeof(KERNEL_USER_TIMES);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Protect writes with SEH */
//             _SEH2_TRY
//             {
//                 /* Copy time information from EPROCESS/KPROCESS */
//                 KernelTime = KeQueryRuntimeProcess(&Process->Pcb, &UserTime);
//                 ProcessTime->CreateTime = Process->CreateTime;
//                 ProcessTime->UserTime.QuadPart = (LONGLONG)UserTime * KeMaximumIncrement;
//                 ProcessTime->KernelTime.QuadPart = (LONGLONG)KernelTime * KeMaximumIncrement;
//                 ProcessTime->ExitTime = Process->ExitTime;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Process Debug Port */
//         case ProcessDebugPort:
//
//             if (ProcessInformationLength != sizeof(HANDLE))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(HANDLE);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Protect write with SEH */
//             _SEH2_TRY
//             {
//                 /* Return whether or not we have a debug port */
//                 *(PHANDLE)ProcessInformation = (Process->DebugPort ?
//                                                 (HANDLE)-1 : NULL);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//
//         case ProcessHandleCount:
//         {
//             ULONG HandleCount;
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length*/
//             Length = sizeof(ULONG);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Count the number of handles this process has */
//             HandleCount = ObGetProcessHandleCount(Process);
//
//             /* Protect write in SEH */
//             _SEH2_TRY
//             {
//                 /* Return the count of handles */
//                 *(PULONG)ProcessInformation = HandleCount;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Session ID for the process */
//         case ProcessSessionInformation:
//         {
//             PPROCESS_SESSION_INFORMATION SessionInfo = (PPROCESS_SESSION_INFORMATION)ProcessInformation;
//
//             if (ProcessInformationLength != sizeof(PROCESS_SESSION_INFORMATION))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length*/
//             Length = sizeof(PROCESS_SESSION_INFORMATION);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for write safety */
//             _SEH2_TRY
//             {
//                 /* Write back the Session ID */
//                 SessionInfo->SessionId = PsGetProcessSessionId(Process);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Virtual Memory Statistics */
//         case ProcessVmCounters:
//         {
//             PVM_COUNTERS VmCounters = (PVM_COUNTERS)ProcessInformation;
//
//             /* Validate the input length */
//             if ((ProcessInformationLength != sizeof(VM_COUNTERS)) &&
//                 (ProcessInformationLength != sizeof(VM_COUNTERS_EX)))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for write safety */
//             _SEH2_TRY
//             {
//                 /* Return data from EPROCESS */
//                 VmCounters->PeakVirtualSize = Process->PeakVirtualSize;
//                 VmCounters->VirtualSize = Process->VirtualSize;
//                 VmCounters->PageFaultCount = Process->Vm.PageFaultCount;
//                 VmCounters->PeakWorkingSetSize = Process->Vm.PeakWorkingSetSize;
//                 VmCounters->WorkingSetSize = Process->Vm.WorkingSetSize;
//                 VmCounters->QuotaPeakPagedPoolUsage = Process->QuotaPeak[PsPagedPool];
//                 VmCounters->QuotaPagedPoolUsage = Process->QuotaUsage[PsPagedPool];
//                 VmCounters->QuotaPeakNonPagedPoolUsage = Process->QuotaPeak[PsNonPagedPool];
//                 VmCounters->QuotaNonPagedPoolUsage = Process->QuotaUsage[PsNonPagedPool];
//                 VmCounters->PagefileUsage = Process->QuotaUsage[PsPageFile] << PAGE_SHIFT;
//                 VmCounters->PeakPagefileUsage = Process->QuotaPeak[PsPageFile] << PAGE_SHIFT;
//                 //VmCounters->PrivateUsage = Process->CommitCharge << PAGE_SHIFT;
//                 //
//
//                 /* Set the return length */
//                 Length = ProcessInformationLength;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Hard Error Processing Mode */
//         case ProcessDefaultHardErrorMode:
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length*/
//             Length = sizeof(ULONG);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for writing back data */
//             _SEH2_TRY
//             {
//                 /* Write the current processing mode */
//                 *(PULONG)ProcessInformation = Process->
//                                               DefaultHardErrorProcessing;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//
//         /* Priority Boosting status */
//         case ProcessPriorityBoost:
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(ULONG);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for writing back data */
//             _SEH2_TRY
//             {
//                 /* Return boost status */
//                 *(PULONG)ProcessInformation = Process->Pcb.DisableBoost ?
//                                               TRUE : FALSE;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//
//         /* DOS Device Map */
//         case ProcessDeviceMap:
//         {
//             ULONG Flags;
//
//             if (ProcessInformationLength == sizeof(PROCESS_DEVICEMAP_INFORMATION_EX))
//             {
//                 /* Protect read in SEH */
//                 _SEH2_TRY
//                 {
//                     PPROCESS_DEVICEMAP_INFORMATION_EX DeviceMapEx = ProcessInformation;
//
//                     Flags = DeviceMapEx->Flags;
//                 }
//                 _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//                 {
//                     /* Get the exception code */
//                     Status = _SEH2_GetExceptionCode();
//                     _SEH2_YIELD(break);
//                 }
//                 _SEH2_END;
//
//                 /* Only one flag is supported and it needs LUID mappings */
//                 if ((Flags & ~PROCESS_LUID_DOSDEVICES_ONLY) != 0 ||
//                     !ObIsLUIDDeviceMapsEnabled())
//                 {
//                     Status = STATUS_INVALID_PARAMETER;
//                     break;
//                 }
//             }
//             else
//             {
//                 /* This has to be the size of the Query union field for x64 compatibility! */
//                 if (ProcessInformationLength != RTL_FIELD_SIZE(PROCESS_DEVICEMAP_INFORMATION, Query))
//                 {
//                     Status = STATUS_INFO_LENGTH_MISMATCH;
//                     break;
//                 }
//
//                 /* No flags for standard call */
//                 Flags = 0;
//             }
//
//             /* Set the return length */
//             Length = ProcessInformationLength;
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Query the device map information */
//             Status = ObQueryDeviceMapInformation(Process,
//                                                  ProcessInformation,
//                                                  Flags);
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         /* Priority class */
//         case ProcessPriorityClass:
//         {
//             PPROCESS_PRIORITY_CLASS PsPriorityClass = (PPROCESS_PRIORITY_CLASS)ProcessInformation;
//
//             if (ProcessInformationLength != sizeof(PROCESS_PRIORITY_CLASS))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length*/
//             Length = sizeof(PROCESS_PRIORITY_CLASS);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for writing back data */
//             _SEH2_TRY
//             {
//                 /* Return current priority class */
//                 PsPriorityClass->PriorityClass = Process->PriorityClass;
//                 PsPriorityClass->Foreground = FALSE;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
//         case ProcessImageFileName:
//         {
//             PUNICODE_STRING ImageName;
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Get the image path */
//             Status = SeLocateProcessImageName(Process, &ImageName);
//             if (NT_SUCCESS(Status))
//             {
//                 /* Set the return length */
//                 Length = ImageName->MaximumLength +
//                          sizeof(OBJECT_NAME_INFORMATION);
//
//                 /* Make sure it's large enough */
//                 if (Length <= ProcessInformationLength)
//                 {
//                     /* Enter SEH to protect write */
//                     _SEH2_TRY
//                     {
//                         /* Copy it */
//                         RtlCopyMemory(ProcessInformation,
//                                       ImageName,
//                                       Length);
//
//                         /* Update pointer */
//                         ((PUNICODE_STRING)ProcessInformation)->Buffer =
//                             (PWSTR)((PUNICODE_STRING)ProcessInformation + 1);
//                    }
//                     _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//                     {
//                         /* Get the exception code */
//                         Status = _SEH2_GetExceptionCode();
//                     }
//                     _SEH2_END;
//                 }
//                 else
//                 {
//                     /* Buffer too small */
//                     Status = STATUS_INFO_LENGTH_MISMATCH;
//                 }
//
//                 /* Free the image path */
//                 ExFreePoolWithTag(ImageName, TAG_SEPA);
//             }
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//         }
//
// #if (NTDDI_VERSION >= NTDDI_VISTA) || (DLL_EXPORT_VERSION >= _WIN32_WINNT_VISTA)
//         case ProcessImageFileNameWin32:
//         {
//             PFILE_OBJECT FileObject;
//             POBJECT_NAME_INFORMATION ObjectNameInformation;
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION, // FIXME: Use PROCESS_QUERY_LIMITED_INFORMATION if implemented
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//             {
//                 break;
//             }
//
//             /* Get the image path */
//             Status = PsReferenceProcessFilePointer(Process, &FileObject);
//             ObDereferenceObject(Process);
//             if (!NT_SUCCESS(Status))
//             {
//                 break;
//             }
//             Status = IoQueryFileDosDeviceName(FileObject, &ObjectNameInformation);
//             ObDereferenceObject(FileObject);
//             if (!NT_SUCCESS(Status))
//             {
//                 break;
//             }
//
//             /* Determine return length and output */
//             Length = sizeof(UNICODE_STRING) + ObjectNameInformation->Name.MaximumLength;
//             if (Length <= ProcessInformationLength)
//             {
//                 _SEH2_TRY
//                 {
//                     PUNICODE_STRING ImageName = (PUNICODE_STRING)ProcessInformation;
//                     ImageName->Length = ObjectNameInformation->Name.Length;
//                     ImageName->MaximumLength = ObjectNameInformation->Name.MaximumLength;
//                     if (ObjectNameInformation->Name.MaximumLength)
//                     {
//                         ImageName->Buffer = (PWSTR)(ImageName + 1);
//                         RtlCopyMemory(ImageName->Buffer,
//                                       ObjectNameInformation->Name.Buffer,
//                                       ObjectNameInformation->Name.MaximumLength);
//                     }
//                     else
//                     {
//                         ASSERT(ImageName->Length == 0);
//                         ImageName->Buffer = NULL;
//                     }
//                 }
//                 _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//                 {
//                     Status = _SEH2_GetExceptionCode();
//                 }
//                 _SEH2_END;
//             }
//             else
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//             }
//             ExFreePool(ObjectNameInformation);
//
//             break;
//         }
// #endif /* (NTDDI_VERSION >= NTDDI_VISTA) || (DLL_EXPORT_VERSION >= _WIN32_WINNT_VISTA) */
//
//         case ProcessDebugFlags:
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length*/
//             Length = sizeof(ULONG);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for writing back data */
//             _SEH2_TRY
//             {
//                 /* Return the debug flag state */
//                 *(PULONG)ProcessInformation = Process->NoDebugInherit ? 0 : 1;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//
//         case ProcessBreakOnTermination:
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(ULONG);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Enter SEH for writing back data */
//             _SEH2_TRY
//             {
//                 /* Return the BreakOnTermination state */
//                 *(PULONG)ProcessInformation = Process->BreakOnTermination;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//
//         /* Per-process security cookie */
//         case ProcessCookie:
//         {
//             ULONG Cookie;
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 /* Length size wrong, bail out */
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Get the current process and cookie */
//             Process = PsGetCurrentProcess();
//             Cookie = Process->Cookie;
//             if (!Cookie)
//             {
//                 LARGE_INTEGER SystemTime;
//                 ULONG NewCookie;
//                 PKPRCB Prcb;
//
//                 /* Generate a new cookie */
//                 KeQuerySystemTime(&SystemTime);
//                 Prcb = KeGetCurrentPrcb();
//                 NewCookie = Prcb->KeSystemCalls ^ Prcb->InterruptTime ^
//                             SystemTime.u.LowPart ^ SystemTime.u.HighPart;
//
//                 /* Set the new cookie or return the current one */
//                 Cookie = InterlockedCompareExchange((LONG*)&Process->Cookie,
//                                                     NewCookie,
//                                                     Cookie);
//                 if (!Cookie) Cookie = NewCookie;
//
//                 /* Set the return length */
//                 Length = sizeof(ULONG);
//             }
//
//             /* Indicate success */
//             Status = STATUS_SUCCESS;
//
//             /* Enter SEH to protect write */
//             _SEH2_TRY
//             {
//                 /* Write back the cookie */
//                 *(PULONG)ProcessInformation = Cookie;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//             break;
//         }
//
//         case ProcessImageInformation:
//
//             if (ProcessInformationLength != sizeof(SECTION_IMAGE_INFORMATION))
//             {
//                 /* Break out */
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the length required and validate it */
//             Length = sizeof(SECTION_IMAGE_INFORMATION);
//
//             /* Indicate success */
//             Status = STATUS_SUCCESS;
//
//             /* Enter SEH to protect write */
//             _SEH2_TRY
//             {
//                 MmGetImageInformation((PSECTION_IMAGE_INFORMATION)ProcessInformation);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//             break;
//
//         case ProcessDebugObjectHandle:
//         {
//             HANDLE DebugPort = NULL;
//
//             if (ProcessInformationLength != sizeof(HANDLE))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(HANDLE);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Get the debug port. Continue even if this fails. */
//             Status = DbgkOpenProcessDebugPort(Process, PreviousMode, &DebugPort);
//
//             /* Let go of the process */
//             ObDereferenceObject(Process);
//
//             /* Protect write in SEH */
//             _SEH2_TRY
//             {
//                 /* Return debug port's handle */
//                 *(PHANDLE)ProcessInformation = DebugPort;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 if (DebugPort)
//                     ObCloseHandle(DebugPort, PreviousMode);
//
//                 /* Get the exception code.
//                  * Note: This overwrites any previous failure status. */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//             break;
//         }
//
//         case ProcessHandleTracing:
//             DPRINT1("Handle tracing not implemented: %lu\n", ProcessInformationClass);
//             Status = STATUS_NOT_IMPLEMENTED;
//             break;
//
//         case ProcessLUIDDeviceMapsEnabled:
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(ULONG);
//
//             /* Indicate success */
//             Status = STATUS_SUCCESS;
//
//             /* Protect write in SEH */
//             _SEH2_TRY
//             {
//                 /* Query Ob */
//                 *(PULONG)ProcessInformation = ObIsLUIDDeviceMapsEnabled();
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//             break;
//
//         case ProcessWx86Information:
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(ULONG);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Protect write in SEH */
//             _SEH2_TRY
//             {
//                 /* Return if the flag is set */
//                 *(PULONG)ProcessInformation = (ULONG)Process->VdmAllowed;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//             break;
//
//         case ProcessWow64Information:
//         {
//             ULONG_PTR Wow64 = 0;
//
//             if (ProcessInformationLength != sizeof(ULONG_PTR))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(ULONG_PTR);
//
//             /* Reference the process */
//             Status = ObReferenceObjectByHandle(ProcessHandle,
//                                                PROCESS_QUERY_INFORMATION,
//                                                PsProcessType,
//                                                PreviousMode,
//                                                (PVOID*)&Process,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
// #ifdef _WIN64
//             /* Make sure the process isn't dying */
//             if (ExAcquireRundownProtection(&Process->RundownProtect))
//             {
//                 /* Get the WOW64 process structure */
//                 Wow64 = (ULONG_PTR)Process->Wow64Process;
//                 /* Release the lock */
//                 ExReleaseRundownProtection(&Process->RundownProtect);
//             }
// #endif
//
//             /* Dereference the process */
//             ObDereferenceObject(Process);
//
//             /* Protect write with SEH */
//             _SEH2_TRY
//             {
//                 /* Return the Wow64 process information */
//                 *(PULONG_PTR)ProcessInformation = Wow64;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//             break;
//         }
//
//         case ProcessExecuteFlags:
//         {
//             ULONG ExecuteOptions = 0;
//
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Set the return length */
//             Length = sizeof(ULONG);
//
//             if (ProcessHandle != NtCurrentProcess())
//             {
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             /* Get the options */
//             Status = MmGetExecuteOptions(&ExecuteOptions);
//             if (NT_SUCCESS(Status))
//             {
//                 /* Protect write with SEH */
//                 _SEH2_TRY
//                 {
//                     /* Return them */
//                     *(PULONG)ProcessInformation = ExecuteOptions;
//                 }
//                 _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//                 {
//                     /* Get exception code */
//                     Status = _SEH2_GetExceptionCode();
//                 }
//                 _SEH2_END;
//             }
//             break;
//         }
//
//         case ProcessLdtInformation:
//             DPRINT1("VDM/16-bit not implemented: %lu\n", ProcessInformationClass);
//             Status = STATUS_NOT_IMPLEMENTED;
//             break;
//
//         case ProcessWorkingSetWatch:
//             DPRINT1("WS Watch not implemented: %lu\n", ProcessInformationClass);
//             Status = STATUS_NOT_IMPLEMENTED;
//             break;
//
//         case ProcessPooledUsageAndLimits:
//             DPRINT1("Pool limits not implemented: %lu\n", ProcessInformationClass);
//             Status = STATUS_NOT_IMPLEMENTED;
//             break;
//
//         /* Not supported by Server 2003 */
//         default:
// #if DBG
//             DPRINT1("Unsupported info class: %s\n", PspDumpProcessInfoClassName(ProcessInformationClass));
// #endif
//             Status = STATUS_INVALID_INFO_CLASS;
//     }
//
//     /* Check if caller wants the return length and if there is one */
//     if (ReturnLength != NULL && Length != 0)
//     {
//         /* Protect write with SEH */
//         _SEH2_TRY
//         {
//             *ReturnLength = Length;
//         }
//         _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//         {
//             /* Get exception code.
//              * Note: This overwrites any previous failure status. */
//             Status = _SEH2_GetExceptionCode();
//         }
//         _SEH2_END;
//     }
//
//     return Status;
// }
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// NtSetInformationProcess(
//     _In_ HANDLE ProcessHandle,
//     _In_ PROCESSINFOCLASS ProcessInformationClass,
//     _In_reads_bytes_(ProcessInformationLength) PVOID ProcessInformation,
//     _In_ ULONG ProcessInformationLength)
// {
//     PEPROCESS Process;
//     KPROCESSOR_MODE PreviousMode = ExGetPreviousMode();
//     ACCESS_MASK Access;
//     NTSTATUS Status;
//     HANDLE PortHandle = NULL;
//     HANDLE TokenHandle = NULL;
//     HANDLE DirectoryHandle = NULL;
//     PROCESS_SESSION_INFORMATION SessionInfo = {0};
//     PROCESS_PRIORITY_CLASS PriorityClass = {0};
//     PROCESS_FOREGROUND_BACKGROUND Foreground = {0};
//     PVOID ExceptionPort;
//     ULONG Break;
//     KAFFINITY ValidAffinity, Affinity = 0;
//     KPRIORITY BasePriority = 0;
//     UCHAR MemoryPriority = 0;
//     BOOLEAN DisableBoost = 0;
//     ULONG DefaultHardErrorMode = 0;
//     ULONG DebugFlags = 0, EnableFixup = 0, Boost = 0;
//     ULONG NoExecute = 0, VdmPower = 0;
//     BOOLEAN HasPrivilege;
//     PLIST_ENTRY Next;
//     PETHREAD Thread;
//     PAGED_CODE();
//
//     /* Validate the information class */
//     Status = DefaultSetInfoBufferCheck(ProcessInformationClass,
//                                        PsProcessInfoClass,
//                                        RTL_NUMBER_OF(PsProcessInfoClass),
//                                        ProcessInformation,
//                                        ProcessInformationLength,
//                                        PreviousMode);
//     if (!NT_SUCCESS(Status))
//     {
// #if DBG
//         DPRINT1("NtSetInformationProcess(ProcessInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
//                 PspDumpProcessInfoClassName(ProcessInformationClass), Status);
// #endif
//         return Status;
//     }
//
//     /* Check what class this is */
//     Access = PROCESS_SET_INFORMATION;
//     if (ProcessInformationClass == ProcessSessionInformation)
//     {
//         /* Setting the Session ID needs a special mask */
//         Access |= PROCESS_SET_SESSIONID;
//     }
//     else if (ProcessInformationClass == ProcessExceptionPort)
//     {
//         /* Setting the exception port needs a special mask */
//         Access |= PROCESS_SUSPEND_RESUME;
//     }
//
//     /* Reference the process */
//     Status = ObReferenceObjectByHandle(ProcessHandle,
//                                        Access,
//                                        PsProcessType,
//                                        PreviousMode,
//                                        (PVOID*)&Process,
//                                        NULL);
//     if (!NT_SUCCESS(Status)) return Status;
//
//     /* Check what kind of information class this is */
//     switch (ProcessInformationClass)
//     {
//         case ProcessWx86Information:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Capture the boolean */
//                 VdmPower = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Getting VDM powers requires the SeTcbPrivilege */
//             if (!SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode))
//             {
//                 /* We don't hold the privilege, bail out */
//                 Status = STATUS_PRIVILEGE_NOT_HELD;
//                 DPRINT1("Need TCB privilege\n");
//                 break;
//             }
//
//             /* Set or clear the flag */
//             if (VdmPower)
//             {
//                 PspSetProcessFlag(Process, PSF_VDM_ALLOWED_BIT);
//             }
//             else
//             {
//                 PspClearProcessFlag(Process, PSF_VDM_ALLOWED_BIT);
//             }
//             break;
//
//         /* Error/Exception Port */
//         case ProcessExceptionPort:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(HANDLE))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Capture the handle */
//                 PortHandle = *(PHANDLE)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Setting the error port requires the SeTcbPrivilege */
//             if (!SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode))
//             {
//                 /* We don't hold the privilege, bail out */
//                 Status = STATUS_PRIVILEGE_NOT_HELD;
//                 break;
//             }
//
//             /* Get the LPC Port */
//             Status = ObReferenceObjectByHandle(PortHandle,
//                                                0,
//                                                LpcPortObjectType,
//                                                PreviousMode,
//                                                (PVOID)&ExceptionPort,
//                                                NULL);
//             if (!NT_SUCCESS(Status)) break;
//
//             /* Change the pointer */
//             if (InterlockedCompareExchangePointer(&Process->ExceptionPort,
//                                                   ExceptionPort,
//                                                   NULL))
//             {
//                 /* We already had one, fail */
//                 ObDereferenceObject(ExceptionPort);
//                 Status = STATUS_PORT_ALREADY_SET;
//             }
//             break;
//
//         /* Security Token */
//         case ProcessAccessToken:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(PROCESS_ACCESS_TOKEN))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Save the token handle */
//                 TokenHandle = ((PPROCESS_ACCESS_TOKEN)ProcessInformation)->
//                                Token;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Assign the actual token */
//             Status = PspSetPrimaryToken(Process, TokenHandle, NULL);
//             break;
//
//         /* Hard error processing */
//         case ProcessDefaultHardErrorMode:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 DefaultHardErrorMode = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Set the mode */
//             Process->DefaultHardErrorProcessing = DefaultHardErrorMode;
//
//             /* Call Ke for the update */
//             if (DefaultHardErrorMode & SEM_NOALIGNMENTFAULTEXCEPT)
//             {
//                 KeSetAutoAlignmentProcess(&Process->Pcb, TRUE);
//             }
//             else
//             {
//                 KeSetAutoAlignmentProcess(&Process->Pcb, FALSE);
//             }
//             Status = STATUS_SUCCESS;
//             break;
//
//         /* Session ID */
//         case ProcessSessionInformation:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(PROCESS_SESSION_INFORMATION))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Capture the caller's buffer */
//                 SessionInfo = *(PPROCESS_SESSION_INFORMATION)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Setting the session id requires the SeTcbPrivilege */
//             if (!SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode))
//             {
//                 /* We don't hold the privilege, bail out */
//                 Status = STATUS_PRIVILEGE_NOT_HELD;
//                 break;
//             }
//
//             /*
//              * Since we cannot change the session ID of the given
//              * process anymore because it is set once and for all
//              * at process creation time and because it is stored
//              * inside the Process->Session structure managed by MM,
//              * we fake changing it: we just return success if the
//              * user-defined value is the same as the session ID of
//              * the process, and otherwise we fail.
//              */
//             if (SessionInfo.SessionId == PsGetProcessSessionId(Process))
//             {
//                 Status = STATUS_SUCCESS;
//             }
//             else
//             {
//                 Status = STATUS_ACCESS_DENIED;
//             }
//
//             break;
//
//         case ProcessPriorityClass:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(PROCESS_PRIORITY_CLASS))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Capture the caller's buffer */
//                 PriorityClass = *(PPROCESS_PRIORITY_CLASS)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Return the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Check for invalid PriorityClass value */
//             if (PriorityClass.PriorityClass > PROCESS_PRIORITY_CLASS_ABOVE_NORMAL)
//             {
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             if ((PriorityClass.PriorityClass != Process->PriorityClass) &&
//                 (PriorityClass.PriorityClass == PROCESS_PRIORITY_CLASS_REALTIME))
//             {
//                 /* Check the privilege */
//                 HasPrivilege = SeCheckPrivilegedObject(SeIncreaseBasePriorityPrivilege,
//                                                        ProcessHandle,
//                                                        PROCESS_SET_INFORMATION,
//                                                        PreviousMode);
//                 if (!HasPrivilege)
//                 {
//                     ObDereferenceObject(Process);
//                     DPRINT1("Privilege to change priority to realtime lacking\n");
//                     return STATUS_PRIVILEGE_NOT_HELD;
//                 }
//             }
//
//             /* Check if we have a job */
//             if (Process->Job)
//             {
//                 DPRINT1("Jobs not yet supported\n");
//             }
//
//             /* Set process priority class */
//             Process->PriorityClass = PriorityClass.PriorityClass;
//
//             /* Set process priority mode (foreground or background) */
//             PsSetProcessPriorityByClass(Process,
//                                         PriorityClass.Foreground ?
//                                         PsProcessPriorityForeground :
//                                         PsProcessPriorityBackground);
//             Status = STATUS_SUCCESS;
//             break;
//
//         case ProcessForegroundInformation:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(PROCESS_FOREGROUND_BACKGROUND))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Capture the caller's buffer */
//                 Foreground = *(PPROCESS_FOREGROUND_BACKGROUND)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Return the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Set process priority mode (foreground or background) */
//             PsSetProcessPriorityByClass(Process,
//                                         Foreground.Foreground ?
//                                         PsProcessPriorityForeground :
//                                         PsProcessPriorityBackground);
//             Status = STATUS_SUCCESS;
//             break;
//
//         case ProcessBasePriority:
//
//             /* Validate input length */
//             if (ProcessInformationLength != sizeof(KPRIORITY))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 BasePriority = *(KPRIORITY*)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Break = 0;
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Extract the memory priority out of there */
//             if (BasePriority & 0x80000000)
//             {
//                 MemoryPriority = MEMORY_PRIORITY_FOREGROUND;
//                 BasePriority &= ~0x80000000;
//             }
//             else
//             {
//                 MemoryPriority = MEMORY_PRIORITY_BACKGROUND;
//             }
//
//             /* Validate the number */
//             if ((BasePriority > HIGH_PRIORITY) || (BasePriority <= LOW_PRIORITY))
//             {
//                 ObDereferenceObject(Process);
//                 return STATUS_INVALID_PARAMETER;
//             }
//
//             /* Check if the new base is higher */
//             if (BasePriority > Process->Pcb.BasePriority)
//             {
//                 HasPrivilege = SeCheckPrivilegedObject(SeIncreaseBasePriorityPrivilege,
//                                                        ProcessHandle,
//                                                        PROCESS_SET_INFORMATION,
//                                                        PreviousMode);
//                 if (!HasPrivilege)
//                 {
//                     ObDereferenceObject(Process);
//                     DPRINT1("Privilege to change priority from %lx to %lx lacking\n", Process->Pcb.BasePriority, BasePriority);
//                     return STATUS_PRIVILEGE_NOT_HELD;
//                 }
//             }
//
//             /* Call Ke */
//             KeSetPriorityAndQuantumProcess(&Process->Pcb, BasePriority, 0);
//
//             /* Now set the memory priority */
//             MmSetMemoryPriorityProcess(Process, MemoryPriority);
//             Status = STATUS_SUCCESS;
//             break;
//
//         case ProcessRaisePriority:
//
//             /* Validate input length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 Boost = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Break = 0;
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Make sure the process isn't dying */
//             if (ExAcquireRundownProtection(&Process->RundownProtect))
//             {
//                 /* Lock it */
//                 KeEnterCriticalRegion();
//                 ExAcquirePushLockShared(&Process->ProcessLock);
//
//                 /* Loop the threads */
//                 for (Next = Process->ThreadListHead.Flink;
//                      Next != &Process->ThreadListHead;
//                      Next = Next->Flink)
//                 {
//                     /* Call Ke for the thread */
//                     Thread = CONTAINING_RECORD(Next, ETHREAD, ThreadListEntry);
//                     KeBoostPriorityThread(&Thread->Tcb, Boost);
//                 }
//
//                 /* Release the lock and rundown */
//                 ExReleasePushLockShared(&Process->ProcessLock);
//                 KeLeaveCriticalRegion();
//                 ExReleaseRundownProtection(&Process->RundownProtect);
//
//                 /* Set success code */
//                 Status = STATUS_SUCCESS;
//             }
//             else
//             {
//                 /* Avoid race conditions */
//                 Status = STATUS_PROCESS_IS_TERMINATING;
//             }
//             break;
//
//         case ProcessBreakOnTermination:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 Break = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Break = 0;
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Setting 'break on termination' requires the SeDebugPrivilege */
//             if (!SeSinglePrivilegeCheck(SeDebugPrivilege, PreviousMode))
//             {
//                 /* We don't hold the privilege, bail out */
//                 Status = STATUS_PRIVILEGE_NOT_HELD;
//                 break;
//             }
//
//             /* Set or clear the flag */
//             if (Break)
//             {
//                 PspSetProcessFlag(Process, PSF_BREAK_ON_TERMINATION_BIT);
//             }
//             else
//             {
//                 PspClearProcessFlag(Process, PSF_BREAK_ON_TERMINATION_BIT);
//             }
//
//             break;
//
//         case ProcessAffinityMask:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(KAFFINITY))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 Affinity = *(PKAFFINITY)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Break = 0;
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Make sure it's valid for the CPUs present */
//             ValidAffinity = Affinity & KeActiveProcessors;
//             if (!Affinity || (ValidAffinity != Affinity))
//             {
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             /* Check if it's within job affinity limits */
//             if (Process->Job)
//             {
//                 /* Not yet implemented */
//                 UNIMPLEMENTED;
//                 Status = STATUS_NOT_IMPLEMENTED;
//                 break;
//             }
//
//             /* Make sure the process isn't dying */
//             if (ExAcquireRundownProtection(&Process->RundownProtect))
//             {
//                 /* Lock it */
//                 KeEnterCriticalRegion();
//                 ExAcquirePushLockShared(&Process->ProcessLock);
//
//                 /* Call Ke to do the work */
//                 KeSetAffinityProcess(&Process->Pcb, ValidAffinity);
//
//                 /* Release the lock and rundown */
//                 ExReleasePushLockShared(&Process->ProcessLock);
//                 KeLeaveCriticalRegion();
//                 ExReleaseRundownProtection(&Process->RundownProtect);
//
//                 /* Set success code */
//                 Status = STATUS_SUCCESS;
//             }
//             else
//             {
//                 /* Avoid race conditions */
//                 Status = STATUS_PROCESS_IS_TERMINATING;
//             }
//             break;
//
//         /* Priority Boosting status */
//         case ProcessPriorityBoost:
//
//             /* Validate input length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 DisableBoost = *(PBOOLEAN)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Break = 0;
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Make sure the process isn't dying */
//             if (ExAcquireRundownProtection(&Process->RundownProtect))
//             {
//                 /* Lock it */
//                 KeEnterCriticalRegion();
//                 ExAcquirePushLockShared(&Process->ProcessLock);
//
//                 /* Call Ke to do the work */
//                 KeSetDisableBoostProcess(&Process->Pcb, DisableBoost);
//
//                 /* Loop the threads too */
//                 for (Next = Process->ThreadListHead.Flink;
//                      Next != &Process->ThreadListHead;
//                      Next = Next->Flink)
//                 {
//                     /* Call Ke for the thread */
//                     Thread = CONTAINING_RECORD(Next, ETHREAD, ThreadListEntry);
//                     KeSetDisableBoostThread(&Thread->Tcb, DisableBoost);
//                 }
//
//                 /* Release the lock and rundown */
//                 ExReleasePushLockShared(&Process->ProcessLock);
//                 KeLeaveCriticalRegion();
//                 ExReleaseRundownProtection(&Process->RundownProtect);
//
//                 /* Set success code */
//                 Status = STATUS_SUCCESS;
//             }
//             else
//             {
//                 /* Avoid race conditions */
//                 Status = STATUS_PROCESS_IS_TERMINATING;
//             }
//             break;
//
//         case ProcessDebugFlags:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 DebugFlags = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Set the mode */
//             if (DebugFlags & ~1)
//             {
//                 Status = STATUS_INVALID_PARAMETER;
//             }
//             else
//             {
//                 if (DebugFlags & 1)
//                 {
//                     PspClearProcessFlag(Process, PSF_NO_DEBUG_INHERIT_BIT);
//                 }
//                 else
//                 {
//                     PspSetProcessFlag(Process, PSF_NO_DEBUG_INHERIT_BIT);
//                 }
//             }
//
//             /* Done */
//             Status = STATUS_SUCCESS;
//             break;
//
//         case ProcessEnableAlignmentFaultFixup:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(BOOLEAN))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 EnableFixup = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Set the mode */
//             if (EnableFixup)
//             {
//                 Process->DefaultHardErrorProcessing |= SEM_NOALIGNMENTFAULTEXCEPT;
//             }
//             else
//             {
//                 Process->DefaultHardErrorProcessing &= ~SEM_NOALIGNMENTFAULTEXCEPT;
//             }
//
//             /* Call Ke for the update */
//             KeSetAutoAlignmentProcess(&Process->Pcb, FALSE);
//             Status = STATUS_SUCCESS;
//             break;
//
//         case ProcessUserModeIOPL:
//
//             /* Only TCB can do this */
//             if (!SeSinglePrivilegeCheck(SeTcbPrivilege, PreviousMode))
//             {
//                 /* We don't hold the privilege, bail out */
//                 DPRINT1("Need TCB to set IOPL\n");
//                 Status = STATUS_PRIVILEGE_NOT_HELD;
//                 break;
//             }
//
//             /* Only supported on x86 */
// #if defined (_X86_)
//             Ke386SetIOPL();
// #elif defined(_M_AMD64)
//             /* On x64 this function isn't implemented.
//                On Windows 2003 it returns success.
//                On Vista+ it returns STATUS_NOT_IMPLEMENTED. */
//             if ((ExGetPreviousMode() != KernelMode) &&
//                 (RtlRosGetAppcompatVersion() > _WIN32_WINNT_WS03))
//             {
//                 Status = STATUS_NOT_IMPLEMENTED;
//             }
// #else
//             Status = STATUS_NOT_IMPLEMENTED;
// #endif
//             /* Done */
//             break;
//
//         case ProcessExecuteFlags:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             if (ProcessHandle != NtCurrentProcess())
//             {
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 NoExecute = *(PULONG)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Call Mm for the update */
//             Status = MmSetExecuteOptions(NoExecute);
//             break;
//
//         case ProcessDeviceMap:
//
//             /* Check buffer length */
//             if (ProcessInformationLength != sizeof(HANDLE))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Capture the handle */
//                 DirectoryHandle = *(PHANDLE)ProcessInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Call Ob to set the device map */
//             Status = ObSetDeviceMap(Process, DirectoryHandle);
//             break;
//
//
//         /* We currently don't implement any of these */
//         case ProcessLdtInformation:
//         case ProcessLdtSize:
//         case ProcessIoPortHandlers:
//              DPRINT1("VDM/16-bit Request not implemented: %lu\n", ProcessInformationClass);
//              Status = STATUS_NOT_IMPLEMENTED;
//              break;
//
//         case ProcessQuotaLimits:
//
//             Status = PspSetQuotaLimits(Process,
//                                      1,
//                                      ProcessInformation,
//                                      ProcessInformationLength,
//                                      PreviousMode);
//             break;
//
//         case ProcessWorkingSetWatch:
//             DPRINT1("WS watch not implemented\n");
//             Status = STATUS_NOT_IMPLEMENTED;
//             break;
//
//         case ProcessHandleTracing:
//             DPRINT1("Handle tracing not implemented\n");
//             Status = STATUS_NOT_IMPLEMENTED;
//             break;
//
//         /* Anything else is invalid */
//         default:
// #if DBG
//             DPRINT1("Invalid Server 2003 Info Class: %s\n", PspDumpProcessInfoClassName(ProcessInformationClass));
// #endif
//             Status = STATUS_INVALID_INFO_CLASS;
//     }
//
//     /* Dereference and return status */
//     ObDereferenceObject(Process);
//     return Status;
// }
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// NtSetInformationThread(
//     _In_ HANDLE ThreadHandle,
//     _In_ THREADINFOCLASS ThreadInformationClass,
//     _In_reads_bytes_(ThreadInformationLength) PVOID ThreadInformation,
//     _In_ ULONG ThreadInformationLength)
// {
//     PETHREAD Thread;
//     KPROCESSOR_MODE PreviousMode = ExGetPreviousMode();
//     NTSTATUS Status;
//     HANDLE TokenHandle = NULL;
//     KPRIORITY Priority = 0;
//     KAFFINITY Affinity = 0, CombinedAffinity;
//     PVOID Address = NULL;
//     PEPROCESS Process;
//     ULONG_PTR DisableBoost = 0;
//     ULONG_PTR IdealProcessor = 0;
//     ULONG_PTR Break = 0;
//     PTEB Teb;
//     ULONG_PTR TlsIndex = 0;
//     PVOID *ExpansionSlots;
//     PETHREAD ProcThread;
//     BOOLEAN HasPrivilege;
//     PAGED_CODE();
//
//     /* Validate the information class */
//     Status = DefaultSetInfoBufferCheck(ThreadInformationClass,
//                                        PsThreadInfoClass,
//                                        RTL_NUMBER_OF(PsThreadInfoClass),
//                                        ThreadInformation,
//                                        ThreadInformationLength,
//                                        PreviousMode);
//     if (!NT_SUCCESS(Status))
//     {
// #if DBG
//         DPRINT1("NtSetInformationThread(ThreadInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
//                 PspDumpThreadInfoClassName(ThreadInformationClass), Status);
// #endif
//         return Status;
//     }
//
//     /* Check what kind of information class this is */
//     switch (ThreadInformationClass)
//     {
//         /* Thread priority */
//         case ThreadPriority:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(KPRIORITY))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 Priority = *(PLONG)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Validate it */
//             if ((Priority > HIGH_PRIORITY) ||
//                 (Priority <= LOW_PRIORITY))
//             {
//                 /* Fail */
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             /* Check for the required privilege */
//             if (Priority >= LOW_REALTIME_PRIORITY)
//             {
//                 HasPrivilege = SeCheckPrivilegedObject(SeIncreaseBasePriorityPrivilege,
//                                                        ThreadHandle,
//                                                        THREAD_SET_INFORMATION,
//                                                        PreviousMode);
//                 if (!HasPrivilege)
//                 {
//                     DPRINT1("Privilege to change priority to %lx lacking\n", Priority);
//                     return STATUS_PRIVILEGE_NOT_HELD;
//                 }
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Set the priority */
//             KeSetPriorityThread(&Thread->Tcb, Priority);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadBasePriority:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(LONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 Priority = *(PLONG)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Validate it */
//             if ((Priority > THREAD_BASE_PRIORITY_MAX) ||
//                 (Priority < THREAD_BASE_PRIORITY_MIN))
//             {
//                 /* These ones are OK */
//                 if ((Priority != THREAD_BASE_PRIORITY_LOWRT + 1) &&
//                     (Priority != THREAD_BASE_PRIORITY_IDLE - 1))
//                 {
//                     /* Check if the process is real time */
//                     if (PsGetCurrentProcess()->PriorityClass !=
//                         PROCESS_PRIORITY_CLASS_REALTIME)
//                     {
//                         /* It isn't, fail */
//                         Status = STATUS_INVALID_PARAMETER;
//                         break;
//                     }
//                 }
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Set the base priority */
//             KeSetBasePriorityThread(&Thread->Tcb, Priority);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadAffinityMask:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(ULONG_PTR))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 Affinity = *(PULONG_PTR)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Validate it */
//             if (!Affinity)
//             {
//                 /* Fail */
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Get the process */
//             Process = Thread->ThreadsProcess;
//
//             /* Try to acquire rundown */
//             if (ExAcquireRundownProtection(&Process->RundownProtect))
//             {
//                 /* Lock it */
//                 KeEnterCriticalRegion();
//                 ExAcquirePushLockShared(&Process->ProcessLock);
//
//                 /* Combine masks */
//                 CombinedAffinity = Affinity & Process->Pcb.Affinity;
//                 if (CombinedAffinity != Affinity)
//                 {
//                     /* Fail */
//                     Status = STATUS_INVALID_PARAMETER;
//                 }
//                 else
//                 {
//                     /* Set the affinity */
//                     KeSetAffinityThread(&Thread->Tcb, CombinedAffinity);
//                 }
//
//                 /* Release the lock and rundown */
//                 ExReleasePushLockShared(&Process->ProcessLock);
//                 KeLeaveCriticalRegion();
//                 ExReleaseRundownProtection(&Process->RundownProtect);
//             }
//             else
//             {
//                 /* Too late */
//                 Status = STATUS_PROCESS_IS_TERMINATING;
//             }
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadImpersonationToken:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(HANDLE))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Save the token handle */
//                 TokenHandle = *(PHANDLE)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_THREAD_TOKEN,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Assign the actual token */
//             Status = PsAssignImpersonationToken(Thread, TokenHandle);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadQuerySetWin32StartAddress:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(ULONG_PTR))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 Address = *(PVOID*)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Set the address */
//             Thread->Win32StartAddress = Address;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadIdealProcessor:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(ULONG_PTR))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 IdealProcessor = *(PULONG_PTR)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Validate it */
//             if (IdealProcessor > MAXIMUM_PROCESSORS)
//             {
//                 /* Fail */
//                 Status = STATUS_INVALID_PARAMETER;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Set the ideal */
//             Status = KeSetIdealProcessorThread(&Thread->Tcb,
//                                                (CCHAR)IdealProcessor);
//
//             /* Get the TEB and protect the thread */
//             Teb = Thread->Tcb.Teb;
//             if ((Teb) && (ExAcquireRundownProtection(&Thread->RundownProtect)))
//             {
//                 /* Save the ideal processor */
//                 Teb->IdealProcessor = Thread->Tcb.IdealProcessor;
//
//                 /* Release rundown protection */
//                 ExReleaseRundownProtection(&Thread->RundownProtect);
//             }
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadPriorityBoost:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(ULONG_PTR))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 DisableBoost = *(PULONG_PTR)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Call the kernel */
//             KeSetDisableBoostThread(&Thread->Tcb, (BOOLEAN)DisableBoost);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadZeroTlsCell:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Use SEH for capture */
//             _SEH2_TRY
//             {
//                 /* Get the priority */
//                 TlsIndex = *(PULONG)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get the exception code */
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* This is only valid for the current thread */
//             if (Thread != PsGetCurrentThread())
//             {
//                 /* Fail */
//                 Status = STATUS_INVALID_PARAMETER;
//                 ObDereferenceObject(Thread);
//                 break;
//             }
//
//             /* Get the process */
//             Process = Thread->ThreadsProcess;
//
//             /* Loop the threads */
//             ProcThread = PsGetNextProcessThread(Process, NULL);
//             while (ProcThread)
//             {
//                 /* Acquire rundown */
//                 if (ExAcquireRundownProtection(&ProcThread->RundownProtect))
//                 {
//                     /* Get the TEB */
//                     Teb = ProcThread->Tcb.Teb;
//                     if (Teb)
//                     {
//                         /* Check if we're in the expansion range */
//                         if (TlsIndex > TLS_MINIMUM_AVAILABLE - 1)
//                         {
//                             if (TlsIndex < (TLS_MINIMUM_AVAILABLE +
//                                             TLS_EXPANSION_SLOTS) - 1)
//                             {
//                                 /* Check if we have expansion slots */
//                                 ExpansionSlots = Teb->TlsExpansionSlots;
//                                 if (ExpansionSlots)
//                                 {
//                                     /* Clear the index */
//                                     ExpansionSlots[TlsIndex - TLS_MINIMUM_AVAILABLE] = 0;
//                                 }
//                             }
//                         }
//                         else
//                         {
//                             /* Clear the index */
//                             Teb->TlsSlots[TlsIndex] = NULL;
//                         }
//                     }
//
//                     /* Release rundown */
//                     ExReleaseRundownProtection(&ProcThread->RundownProtect);
//                 }
//
//                 /* Go to the next thread */
//                 ProcThread = PsGetNextProcessThread(Process, ProcThread);
//             }
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadBreakOnTermination:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != sizeof(ULONG))
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Enter SEH for direct buffer read */
//             _SEH2_TRY
//             {
//                 Break = *(PULONG)ThreadInformation;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Break = 0;
//                 Status = _SEH2_GetExceptionCode();
//                 _SEH2_YIELD(break);
//             }
//             _SEH2_END;
//
//             /* Setting 'break on termination' requires the SeDebugPrivilege */
//             if (!SeSinglePrivilegeCheck(SeDebugPrivilege, PreviousMode))
//             {
//                 /* We don't hold the privilege, bail out */
//                 Status = STATUS_PRIVILEGE_NOT_HELD;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Set or clear the flag */
//             if (Break)
//             {
//                 PspSetCrossThreadFlag(Thread, CT_BREAK_ON_TERMINATION_BIT);
//             }
//             else
//             {
//                 PspClearCrossThreadFlag(Thread, CT_BREAK_ON_TERMINATION_BIT);
//             }
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadHideFromDebugger:
//
//             /* Check buffer length */
//             if (ThreadInformationLength != 0)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                THREAD_SET_INFORMATION,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Set the flag */
//             PspSetCrossThreadFlag(Thread, CT_HIDE_FROM_DEBUGGER_BIT);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         /* Anything else */
//         default:
//             /* Not yet implemented */
// #if DBG
//             DPRINT1("Not implemented: %s\n", PspDumpThreadInfoClassName(ThreadInformationClass));
// #endif
//             Status = STATUS_NOT_IMPLEMENTED;
//     }
//
//     return Status;
// }
//
// /*
//  * @implemented
//  */
// NTSTATUS
// NTAPI
// NtQueryInformationThread(
//     _In_ HANDLE ThreadHandle,
//     _In_ THREADINFOCLASS ThreadInformationClass,
//     _Out_writes_bytes_to_opt_(ThreadInformationLength, *ReturnLength)
//         PVOID ThreadInformation,
//     _In_ ULONG ThreadInformationLength,
//     _Out_opt_ PULONG ReturnLength)
// {
//     PETHREAD Thread;
//     KPROCESSOR_MODE PreviousMode = ExGetPreviousMode();
//     NTSTATUS Status;
//     ULONG Access;
//     ULONG Length = 0;
//     PTHREAD_BASIC_INFORMATION ThreadBasicInfo =
//         (PTHREAD_BASIC_INFORMATION)ThreadInformation;
//     PKERNEL_USER_TIMES ThreadTime = (PKERNEL_USER_TIMES)ThreadInformation;
//     KIRQL OldIrql;
//     ULONG ThreadTerminated;
//     PAGED_CODE();
//
//     /* Validate the information class */
//     Status = DefaultQueryInfoBufferCheck(ThreadInformationClass,
//                                          PsThreadInfoClass,
//                                          RTL_NUMBER_OF(PsThreadInfoClass),
//                                          ICIF_PROBE_READ,
//                                          ThreadInformation,
//                                          ThreadInformationLength,
//                                          ReturnLength,
//                                          NULL,
//                                          PreviousMode);
//     if (!NT_SUCCESS(Status))
//     {
// #if DBG
//         DPRINT1("NtQueryInformationThread(ThreadInformationClass: %s): Class validation failed! (Status: 0x%lx)\n",
//                 PspDumpThreadInfoClassName(ThreadInformationClass), Status);
// #endif
//         return Status;
//     }
//
//     /* Check what class this is */
//     Access = THREAD_QUERY_INFORMATION;
//
//     /* Check what kind of information class this is */
//     switch (ThreadInformationClass)
//     {
//         /* Basic thread information */
//         case ThreadBasicInformation:
//
//             /* Set the return length */
//             Length = sizeof(THREAD_BASIC_INFORMATION);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Protect writes with SEH */
//             _SEH2_TRY
//             {
//                 /* Write all the information from the ETHREAD/KTHREAD */
//                 ThreadBasicInfo->ExitStatus = Thread->ExitStatus;
//                 ThreadBasicInfo->TebBaseAddress = (PVOID)Thread->Tcb.Teb;
//                 ThreadBasicInfo->ClientId = Thread->Cid;
//                 ThreadBasicInfo->AffinityMask = Thread->Tcb.Affinity;
//                 ThreadBasicInfo->Priority = Thread->Tcb.Priority;
//                 ThreadBasicInfo->BasePriority = KeQueryBasePriorityThread(&Thread->Tcb);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         /* Thread time information */
//         case ThreadTimes:
//
//             /* Set the return length */
//             Length = sizeof(KERNEL_USER_TIMES);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Protect writes with SEH */
//             _SEH2_TRY
//             {
//                 /* Copy time information from ETHREAD/KTHREAD */
//                 ThreadTime->KernelTime.QuadPart = Thread->Tcb.KernelTime * KeMaximumIncrement;
//                 ThreadTime->UserTime.QuadPart = Thread->Tcb.UserTime * KeMaximumIncrement;
//                 ThreadTime->CreateTime = Thread->CreateTime;
//
//                 /* Exit time is in a union and only valid on actual exit! */
//                 if (KeReadStateThread(&Thread->Tcb))
//                 {
//                     ThreadTime->ExitTime = Thread->ExitTime;
//                 }
//                 else
//                 {
//                     ThreadTime->ExitTime.QuadPart = 0;
//                 }
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadQuerySetWin32StartAddress:
//
//             /* Set the return length*/
//             Length = sizeof(PVOID);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Protect write with SEH */
//             _SEH2_TRY
//             {
//                 /* Return the Win32 Start Address */
//                 *(PVOID*)ThreadInformation = Thread->Win32StartAddress;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadPerformanceCount:
//
//             /* Set the return length*/
//             Length = sizeof(LARGE_INTEGER);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Protect write with SEH */
//             _SEH2_TRY
//             {
//                 /* FIXME */
//                 (*(PLARGE_INTEGER)ThreadInformation).QuadPart = 0;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadAmILastThread:
//
//             /* Set the return length*/
//             Length = sizeof(ULONG);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Protect write with SEH */
//             _SEH2_TRY
//             {
//                 /* Return whether or not we are the last thread */
//                 *(PULONG)ThreadInformation = ((Thread->ThreadsProcess->
//                                                ThreadListHead.Flink->Flink ==
//                                                &Thread->ThreadsProcess->
//                                                ThreadListHead) ?
//                                               TRUE : FALSE);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadIsIoPending:
//
//             /* Set the return length*/
//             Length = sizeof(ULONG);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Raise the IRQL to protect the IRP list */
//             KeRaiseIrql(APC_LEVEL, &OldIrql);
//
//             /* Protect write with SEH */
//             _SEH2_TRY
//             {
//                 /* Check if the IRP list is empty or not */
//                 *(PULONG)ThreadInformation = !IsListEmpty(&Thread->IrpList);
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 /* Get exception code */
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Lower IRQL back */
//             KeLowerIrql(OldIrql);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         /* LDT and GDT information */
//         case ThreadDescriptorTableEntry:
//
// #if defined(_X86_)
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             /* Call the worker routine */
//             Status = PspQueryDescriptorThread(Thread,
//                                               ThreadInformation,
//                                               ThreadInformationLength,
//                                               ReturnLength);
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
// #else
//             /* Only implemented on x86 */
//             Status = STATUS_NOT_IMPLEMENTED;
// #endif
//             break;
//
//         case ThreadPriorityBoost:
//
//             /* Set the return length*/
//             Length = sizeof(ULONG);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             _SEH2_TRY
//             {
//                 *(PULONG)ThreadInformation = Thread->Tcb.DisableBoost ? 1 : 0;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadBreakOnTermination:
//
//             /* Set the return length */
//             Length = sizeof(ULONG);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             _SEH2_TRY
//             {
//                 *(PULONG)ThreadInformation = Thread->BreakOnTermination;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         case ThreadIsTerminated:
//
//             /* Set the return length*/
//             Length = sizeof(ThreadTerminated);
//
//             if (ThreadInformationLength != Length)
//             {
//                 Status = STATUS_INFO_LENGTH_MISMATCH;
//                 break;
//             }
//
//             /* Reference the thread */
//             Status = ObReferenceObjectByHandle(ThreadHandle,
//                                                Access,
//                                                PsThreadType,
//                                                PreviousMode,
//                                                (PVOID*)&Thread,
//                                                NULL);
//             if (!NT_SUCCESS(Status))
//                 break;
//
//             ThreadTerminated = PsIsThreadTerminating(Thread);
//
//             _SEH2_TRY
//             {
//                 *(PULONG)ThreadInformation = ThreadTerminated ? 1 : 0;
//             }
//             _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//             {
//                 Status = _SEH2_GetExceptionCode();
//             }
//             _SEH2_END;
//
//             /* Dereference the thread */
//             ObDereferenceObject(Thread);
//             break;
//
//         /* Anything else */
//         default:
//             /* Not yet implemented */
// #if DBG
//             DPRINT1("Not implemented: %s\n", PspDumpThreadInfoClassName(ThreadInformationClass));
// #endif
//             Status = STATUS_NOT_IMPLEMENTED;
//     }
//
//     /* Protect write with SEH */
//     _SEH2_TRY
//     {
//         /* Check if caller wanted return length */
//         if (ReturnLength) *ReturnLength = Length;
//     }
//     _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
//     {
//         /* Get exception code */
//         Status = _SEH2_GetExceptionCode();
//     }
//     _SEH2_END;
//
//     return Status;
// }
//
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
