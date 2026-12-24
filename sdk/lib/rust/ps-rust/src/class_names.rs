//! The names of the process and thread information classes, for messages
//! (`PspDumpProcessInfoClassName` and `PspDumpThreadInfoClassName` in `ntoskrnl/ps/query.c`).

use core::ffi::CStr;
use ntkrnl_sys::ddk;

/// The text of a class: its name, or its number when it has none.
pub struct ClassName {
    name: Option<&'static CStr>,
    number: [u8; 11],
}

impl ClassName {
    fn new(name: Option<&'static CStr>, class: u32) -> Self {
        let mut number = [0; 11];
        if name.is_none() {
            // The last byte stays 0. A u32 has at most ten digits.
            let digits = class.checked_ilog10().unwrap_or(0) as usize + 1;
            let mut rest = class;
            for digit in number[..digits].iter_mut().rev() {
                *digit = b'0' + (rest % 10) as u8;
                rest /= 10;
            }
        }
        Self { name, number }
    }

    /// Terminated, and valid while `self` is.
    pub fn as_ptr(&self) -> *const u8 {
        self.name.map_or(self.number.as_ptr(), |name| name.as_ptr().cast())
    }
}

macro_rules! class_names {
    ($(#[$doc:meta])* $function:ident: $($name:ident = $value:ident,)*) => {
        $(#[$doc])*
        pub fn $function(class: u32) -> ClassName {
            let name = match class {
                $(ddk::$value => match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) {
                    Ok(name) => Some(name),
                    Err(_) => None,
                },)*
                _ => None,
            };
            ClassName::new(name, class)
        }
    };
}

class_names! {
    /// The name of a `PROCESSINFOCLASS`.
    process_class:
    ProcessBasicInformation = _PROCESSINFOCLASS_ProcessBasicInformation,
    ProcessQuotaLimits = _PROCESSINFOCLASS_ProcessQuotaLimits,
    ProcessIoCounters = _PROCESSINFOCLASS_ProcessIoCounters,
    ProcessVmCounters = _PROCESSINFOCLASS_ProcessVmCounters,
    ProcessTimes = _PROCESSINFOCLASS_ProcessTimes,
    ProcessBasePriority = _PROCESSINFOCLASS_ProcessBasePriority,
    ProcessRaisePriority = _PROCESSINFOCLASS_ProcessRaisePriority,
    ProcessDebugPort = _PROCESSINFOCLASS_ProcessDebugPort,
    ProcessExceptionPort = _PROCESSINFOCLASS_ProcessExceptionPort,
    ProcessAccessToken = _PROCESSINFOCLASS_ProcessAccessToken,
    ProcessLdtInformation = _PROCESSINFOCLASS_ProcessLdtInformation,
    ProcessLdtSize = _PROCESSINFOCLASS_ProcessLdtSize,
    ProcessDefaultHardErrorMode = _PROCESSINFOCLASS_ProcessDefaultHardErrorMode,
    ProcessIoPortHandlers = _PROCESSINFOCLASS_ProcessIoPortHandlers,
    ProcessPooledUsageAndLimits = _PROCESSINFOCLASS_ProcessPooledUsageAndLimits,
    ProcessWorkingSetWatch = _PROCESSINFOCLASS_ProcessWorkingSetWatch,
    ProcessUserModeIOPL = _PROCESSINFOCLASS_ProcessUserModeIOPL,
    ProcessEnableAlignmentFaultFixup = _PROCESSINFOCLASS_ProcessEnableAlignmentFaultFixup,
    ProcessPriorityClass = _PROCESSINFOCLASS_ProcessPriorityClass,
    ProcessWx86Information = _PROCESSINFOCLASS_ProcessWx86Information,
    ProcessHandleCount = _PROCESSINFOCLASS_ProcessHandleCount,
    ProcessAffinityMask = _PROCESSINFOCLASS_ProcessAffinityMask,
    ProcessPriorityBoost = _PROCESSINFOCLASS_ProcessPriorityBoost,
    ProcessDeviceMap = _PROCESSINFOCLASS_ProcessDeviceMap,
    ProcessSessionInformation = _PROCESSINFOCLASS_ProcessSessionInformation,
    ProcessForegroundInformation = _PROCESSINFOCLASS_ProcessForegroundInformation,
    ProcessWow64Information = _PROCESSINFOCLASS_ProcessWow64Information,
    ProcessImageFileName = _PROCESSINFOCLASS_ProcessImageFileName,
    ProcessLUIDDeviceMapsEnabled = _PROCESSINFOCLASS_ProcessLUIDDeviceMapsEnabled,
    ProcessBreakOnTermination = _PROCESSINFOCLASS_ProcessBreakOnTermination,
    ProcessDebugObjectHandle = _PROCESSINFOCLASS_ProcessDebugObjectHandle,
    ProcessDebugFlags = _PROCESSINFOCLASS_ProcessDebugFlags,
    ProcessHandleTracing = _PROCESSINFOCLASS_ProcessHandleTracing,
    ProcessIoPriority = _PROCESSINFOCLASS_ProcessIoPriority,
    ProcessExecuteFlags = _PROCESSINFOCLASS_ProcessExecuteFlags,
    ProcessTlsInformation = _PROCESSINFOCLASS_ProcessTlsInformation,
    ProcessCookie = _PROCESSINFOCLASS_ProcessCookie,
    ProcessImageInformation = _PROCESSINFOCLASS_ProcessImageInformation,
    ProcessCycleTime = _PROCESSINFOCLASS_ProcessCycleTime,
    ProcessPagePriority = _PROCESSINFOCLASS_ProcessPagePriority,
    ProcessInstrumentationCallback = _PROCESSINFOCLASS_ProcessInstrumentationCallback,
    ProcessThreadStackAllocation = _PROCESSINFOCLASS_ProcessThreadStackAllocation,
    ProcessWorkingSetWatchEx = _PROCESSINFOCLASS_ProcessWorkingSetWatchEx,
    ProcessImageFileNameWin32 = _PROCESSINFOCLASS_ProcessImageFileNameWin32,
    ProcessImageFileMapping = _PROCESSINFOCLASS_ProcessImageFileMapping,
    ProcessAffinityUpdateMode = _PROCESSINFOCLASS_ProcessAffinityUpdateMode,
    ProcessMemoryAllocationMode = _PROCESSINFOCLASS_ProcessMemoryAllocationMode,
    ProcessGroupInformation = _PROCESSINFOCLASS_ProcessGroupInformation,
    ProcessTokenVirtualizationEnabled = _PROCESSINFOCLASS_ProcessTokenVirtualizationEnabled,
    ProcessConsoleHostProcess = _PROCESSINFOCLASS_ProcessConsoleHostProcess,
    ProcessWindowInformation = _PROCESSINFOCLASS_ProcessWindowInformation,
}

class_names! {
    /// The name of a `THREADINFOCLASS`.
    thread_class:
    ThreadBasicInformation = _THREADINFOCLASS_ThreadBasicInformation,
    ThreadTimes = _THREADINFOCLASS_ThreadTimes,
    ThreadPriority = _THREADINFOCLASS_ThreadPriority,
    ThreadBasePriority = _THREADINFOCLASS_ThreadBasePriority,
    ThreadAffinityMask = _THREADINFOCLASS_ThreadAffinityMask,
    ThreadImpersonationToken = _THREADINFOCLASS_ThreadImpersonationToken,
    ThreadDescriptorTableEntry = _THREADINFOCLASS_ThreadDescriptorTableEntry,
    ThreadEnableAlignmentFaultFixup = _THREADINFOCLASS_ThreadEnableAlignmentFaultFixup,
    ThreadEventPair_Reusable = _THREADINFOCLASS_ThreadEventPair_Reusable,
    ThreadQuerySetWin32StartAddress = _THREADINFOCLASS_ThreadQuerySetWin32StartAddress,
    ThreadZeroTlsCell = _THREADINFOCLASS_ThreadZeroTlsCell,
    ThreadPerformanceCount = _THREADINFOCLASS_ThreadPerformanceCount,
    ThreadAmILastThread = _THREADINFOCLASS_ThreadAmILastThread,
    ThreadIdealProcessor = _THREADINFOCLASS_ThreadIdealProcessor,
    ThreadPriorityBoost = _THREADINFOCLASS_ThreadPriorityBoost,
    ThreadSetTlsArrayAddress = _THREADINFOCLASS_ThreadSetTlsArrayAddress,
    ThreadIsIoPending = _THREADINFOCLASS_ThreadIsIoPending,
    ThreadHideFromDebugger = _THREADINFOCLASS_ThreadHideFromDebugger,
    ThreadBreakOnTermination = _THREADINFOCLASS_ThreadBreakOnTermination,
    ThreadSwitchLegacyState = _THREADINFOCLASS_ThreadSwitchLegacyState,
    ThreadIsTerminated = _THREADINFOCLASS_ThreadIsTerminated,
    ThreadLastSystemCall = _THREADINFOCLASS_ThreadLastSystemCall,
    ThreadIoPriority = _THREADINFOCLASS_ThreadIoPriority,
    ThreadCycleTime = _THREADINFOCLASS_ThreadCycleTime,
    ThreadPagePriority = _THREADINFOCLASS_ThreadPagePriority,
    ThreadActualBasePriority = _THREADINFOCLASS_ThreadActualBasePriority,
    ThreadTebInformation = _THREADINFOCLASS_ThreadTebInformation,
    ThreadCSwitchMon = _THREADINFOCLASS_ThreadCSwitchMon,
    ThreadCSwitchPmu = _THREADINFOCLASS_ThreadCSwitchPmu,
    ThreadWow64Context = _THREADINFOCLASS_ThreadWow64Context,
    ThreadGroupInformation = _THREADINFOCLASS_ThreadGroupInformation,
    ThreadUmsInformation = _THREADINFOCLASS_ThreadUmsInformation,
    ThreadCounterProfiling = _THREADINFOCLASS_ThreadCounterProfiling,
    ThreadIdealProcessorEx = _THREADINFOCLASS_ThreadIdealProcessorEx,
    ThreadCpuAccountingInformation = _THREADINFOCLASS_ThreadCpuAccountingInformation,
    ThreadSuspendCount = _THREADINFOCLASS_ThreadSuspendCount,
    ThreadHeterogeneousCpuPolicy = _THREADINFOCLASS_ThreadHeterogeneousCpuPolicy,
    ThreadContainerId = _THREADINFOCLASS_ThreadContainerId,
    ThreadNameInformation = _THREADINFOCLASS_ThreadNameInformation,
    ThreadSelectedCpuSets = _THREADINFOCLASS_ThreadSelectedCpuSets,
    ThreadSystemThreadInformation = _THREADINFOCLASS_ThreadSystemThreadInformation,
    ThreadActualGroupAffinity = _THREADINFOCLASS_ThreadActualGroupAffinity,
    ThreadDynamicCodePolicyInfo = _THREADINFOCLASS_ThreadDynamicCodePolicyInfo,
    ThreadExplicitCaseSensitivity = _THREADINFOCLASS_ThreadExplicitCaseSensitivity,
    ThreadWorkOnBehalfTicket = _THREADINFOCLASS_ThreadWorkOnBehalfTicket,
    ThreadSubsystemInformation = _THREADINFOCLASS_ThreadSubsystemInformation,
    ThreadDbgkWerReportActive = _THREADINFOCLASS_ThreadDbgkWerReportActive,
    ThreadAttachContainer = _THREADINFOCLASS_ThreadAttachContainer,
    ThreadManageWritesToExecutableMemory = _THREADINFOCLASS_ThreadManageWritesToExecutableMemory,
    ThreadPowerThrottlingState = _THREADINFOCLASS_ThreadPowerThrottlingState,
    ThreadWorkloadClass = _THREADINFOCLASS_ThreadWorkloadClass,
    ThreadCreateStateChange = _THREADINFOCLASS_ThreadCreateStateChange,
    ThreadApplyStateChange = _THREADINFOCLASS_ThreadApplyStateChange,
    ThreadStrongerBadHandleChecks = _THREADINFOCLASS_ThreadStrongerBadHandleChecks,
    ThreadEffectiveIoPriority = _THREADINFOCLASS_ThreadEffectiveIoPriority,
    ThreadEffectivePagePriority = _THREADINFOCLASS_ThreadEffectivePagePriority,
}
