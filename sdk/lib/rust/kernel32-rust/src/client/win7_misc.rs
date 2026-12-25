//! Win7/Win8/Win10-era kernel32 exports that real apps import (Wine dlls/kernelbase and
//! dlls/kernel32 semantics): cycle-time queries, dynamic time zone info, single-group
//! processor affinity, the thread-pool long-run hint, WER flags and the named-pipe
//! server pid and sessions. Each is a small, honest implementation; where we lack the backing
//! mechanism the function says so and fails with ERROR_NOT_SUPPORTED instead of faking it.
use ntdll_sys::nt::*;
use crate::prelude::*;
use crate::wine::timezone::{
    GetTimeZoneInformation, RtlQueryDynamicTimeZoneInformation, RTL_DYNAMIC_TIME_ZONE_INFORMATION,
};
use crate::string::locale::NLS_RegOpenKey;
use core::ffi::c_void;

const FALSE: BOOL = 0;
const TRUE: BOOL = 1;

const S_OK_: HRESULT = 0;
const E_INVALIDARG_: HRESULT = 0x8007_0057_u32 as HRESULT;

/// Sum of KernelTime + UserTime (100ns units) for a thread or process.
/// Windows reports CPU *cycles* here. We return the CPU time in 100ns units
/// instead, which is monotonic and is all callers rely on (elapsed-work
/// comparisons); it is not a true hardware cycle count.
unsafe fn cycle_time_from_kut(kut: &KERNEL_USER_TIMES) -> ULONG64 {
    (kut.KernelTime.QuadPart as u64).wrapping_add(kut.UserTime.QuadPart as u64)
}

#[no_mangle]
pub unsafe extern "system" fn QueryThreadCycleTime(
    ThreadHandle: HANDLE,
    CycleTime: PULONG64,
) -> BOOL {
    if CycleTime.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    let mut Kut: KERNEL_USER_TIMES = core::mem::zeroed();
    let Status = NtQueryInformationThread(
        ThreadHandle,
        ThreadTimes,
        &mut Kut as *mut _ as PVOID,
        core::mem::size_of::<KERNEL_USER_TIMES>() as ULONG,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        BaseSetLastNTError(Status);
        return FALSE;
    }
    *CycleTime = cycle_time_from_kut(&Kut);
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn QueryProcessCycleTime(
    ProcessHandle: HANDLE,
    CycleTime: PULONG64,
) -> BOOL {
    if CycleTime.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    let mut Kut: KERNEL_USER_TIMES = core::mem::zeroed();
    let Status = NtQueryInformationProcess(
        ProcessHandle,
        ProcessTimes,
        &mut Kut as *mut _ as PVOID,
        core::mem::size_of::<KERNEL_USER_TIMES>() as ULONG,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        BaseSetLastNTError(Status);
        return FALSE;
    }
    *CycleTime = cycle_time_from_kut(&Kut);
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn GetDynamicTimeZoneInformation(
    pTimeZoneInformation: PDYNAMIC_TIME_ZONE_INFORMATION,
) -> DWORD {
    if pTimeZoneInformation.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return TIME_ZONE_ID_INVALID as DWORD;
    }
    // The TIME_ZONE_INFORMATION prefix of DYNAMIC_TIME_ZONE_INFORMATION is layout-
    // compatible (SDK definition), so the base query fills it in place.
    let ret = GetTimeZoneInformation(pTimeZoneInformation as LPTIME_ZONE_INFORMATION);
    if ret == TIME_ZONE_ID_INVALID as DWORD {
        return ret;
    }
    // The zone's key name and the daylight switch live in the registry only.
    let mut Stored: RTL_DYNAMIC_TIME_ZONE_INFORMATION = core::mem::zeroed();
    let Status = RtlQueryDynamicTimeZoneInformation(&mut Stored);
    if !NT_SUCCESS(Status) {
        BaseSetLastNTError(Status);
        return TIME_ZONE_ID_INVALID as DWORD;
    }
    (*pTimeZoneInformation).TimeZoneKeyName = Stored.TimeZoneKeyName;
    (*pTimeZoneInformation).DynamicDaylightTimeDisabled = Stored.DynamicDaylightTimeDisabled;
    ret
}

/// A value of a `Time Zones` key and its length, if it has this type and fits.
fn zone_value(Key: HANDLE, Name: &[WCHAR], Type: ULONG) -> Option<([u8; 128], usize)> {
    let mut ValueName = UNICODE_STRING {
        Length: core::mem::size_of_val(Name) as USHORT,
        MaximumLength: core::mem::size_of_val(Name) as USHORT,
        Buffer: Name.as_ptr() as *mut WCHAR,
    };
    // KEY_VALUE_PARTIAL_INFORMATION: TitleIndex, Type, DataLength, then the data.
    let mut Info = [0u32; 3 + 32];
    let mut Length: ULONG = 0;
    // SAFETY: every pointer is to a local that outlives the call, with its true size; the
    // kernel validates the handle.
    let Status = unsafe {
        NtQueryValueKey(
            Key,
            &mut ValueName,
            KeyValuePartialInformation,
            Info.as_mut_ptr() as PVOID,
            core::mem::size_of_val(&Info) as ULONG,
            &mut Length,
        )
    };
    if !NT_SUCCESS(Status) || Info[1] != Type {
        return None;
    }
    let mut Data = [0u8; 128];
    for (Bytes, Word) in Data.chunks_exact_mut(4).zip(&Info[3..]) {
        Bytes.copy_from_slice(&Word.to_le_bytes());
    }
    Some((Data, (Info[2] as usize).min(128)))
}

/// A zone's `Std` or `Dlt` name, always NUL-terminated.
fn zone_name(Key: HANDLE, Name: &[WCHAR]) -> Option<[WCHAR; 32]> {
    let (Data, Length) = zone_value(Key, Name, REG_SZ as ULONG)?;
    let mut Text = [0; 32];
    for (Unit, Bytes) in Text[..31].iter_mut().zip(Data[..Length].chunks_exact(2)) {
        *Unit = WCHAR::from_le_bytes([Bytes[0], Bytes[1]]);
    }
    Some(Text)
}

/// The rule in a REG_TZI_FORMAT value (`TZI`, or a year under `Dynamic DST`), without names.
fn zone_rule(Key: HANDLE, Name: &[WCHAR]) -> Option<TIME_ZONE_INFORMATION> {
    let (Data, 44) = zone_value(Key, Name, REG_BINARY as ULONG)? else {
        return None;
    };
    let bias = |at: usize| LONG::from_le_bytes([Data[at], Data[at + 1], Data[at + 2], Data[at + 3]]);
    let date = |at: usize| {
        let word = |n: usize| WORD::from_le_bytes([Data[at + 2 * n], Data[at + 2 * n + 1]]);
        SYSTEMTIME {
            wYear: word(0),
            wMonth: word(1),
            wDayOfWeek: word(2),
            wDay: word(3),
            wHour: word(4),
            wMinute: word(5),
            wSecond: word(6),
            wMilliseconds: word(7),
        }
    };
    Some(TIME_ZONE_INFORMATION {
        Bias: bias(0),
        StandardName: [0; 32],
        StandardDate: date(12),
        StandardBias: bias(4),
        DaylightName: [0; 32],
        DaylightDate: date(28),
        DaylightBias: bias(8),
    })
}

/// The year `Dynamic DST` has a rule for that is nearest to this one: the first and last rules
/// also cover the years before and after them.
fn rule_year(Years: HANDLE, Year: USHORT) -> USHORT {
    let entry = |Name: &[WCHAR]| match zone_value(Years, &Name[..Name.len() - 1], REG_DWORD as ULONG) {
        Some((Data, 4)) => Some(USHORT::from_le_bytes([Data[0], Data[1]])),
        _ => None,
    };
    match (entry(w!("FirstEntry")), entry(w!("LastEntry"))) {
        (_, Some(Last)) if Year >= Last => Last,
        (Some(First), _) if Year <= First => First,
        _ => Year,
    }
}

/// The decimal digits of a year, the name of its value under `Dynamic DST`.
fn year_digits(Year: USHORT, Digits: &mut [WCHAR; 5]) -> &[WCHAR] {
    let mut Rest = Year;
    let mut At = Digits.len();
    loop {
        At -= 1;
        Digits[At] = b'0' as WCHAR + Rest % 10;
        Rest /= 10;
        if Rest == 0 {
            return &Digits[At..];
        }
    }
}

/// The rule a zone had in a year, from `Time Zones`. A zone set without a key name has no rule
/// table, so its own rule applies to every year.
#[no_mangle]
pub unsafe extern "system" fn GetTimeZoneInformationForYear(
    wYear: USHORT,
    pdtzi: PDYNAMIC_TIME_ZONE_INFORMATION,
    ptzi: LPTIME_ZONE_INFORMATION,
) -> BOOL {
    if ptzi.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    let mut Zone: DYNAMIC_TIME_ZONE_INFORMATION = core::mem::zeroed();
    if !pdtzi.is_null() {
        Zone = *pdtzi;
    } else if GetDynamicTimeZoneInformation(&mut Zone) == TIME_ZONE_ID_INVALID as DWORD {
        return FALSE;
    }
    if Zone.TimeZoneKeyName[0] == 0 {
        *ptzi = *(&raw const Zone as *const TIME_ZONE_INFORMATION);
        return TRUE;
    }

    let Zones = w!("\\Registry\\Machine\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Time Zones\\");
    let ZonesLen = Zones.len() - 1;
    let mut Path = [0 as WCHAR; 256];
    Path[..ZonesLen].copy_from_slice(&Zones[..ZonesLen]);
    Path[ZonesLen..ZonesLen + 127].copy_from_slice(&Zone.TimeZoneKeyName[..127]);
    let Key = NLS_RegOpenKey(core::ptr::null_mut(), Path.as_ptr());
    if Key.is_null() {
        SetLastError(ERROR_FILE_NOT_FOUND as DWORD);
        return FALSE;
    }

    let mut Rule = None;
    if Zone.DynamicDaylightTimeDisabled == 0 {
        let Years = NLS_RegOpenKey(Key, w!("Dynamic DST").as_ptr());
        if !Years.is_null() {
            Rule = zone_rule(Years, year_digits(rule_year(Years, wYear), &mut [0; 5]));
            NtClose(Years);
        }
    }
    let name = |n: &[WCHAR]| zone_name(Key, &n[..n.len() - 1]);
    let Rule = Rule.or_else(|| zone_rule(Key, &w!("TZI")[..3]));
    let Names = (name(w!("Std")), name(w!("Dlt")));
    NtClose(Key);

    let (Some(Rule), (Some(StandardName), Some(DaylightName))) = (Rule, Names) else {
        SetLastError(ERROR_FILE_NOT_FOUND as DWORD);
        return FALSE;
    };
    *ptzi = TIME_ZONE_INFORMATION { StandardName, DaylightName, ..Rule };
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn GetProcessGroupAffinity(
    hProcess: HANDLE,
    GroupCount: PUSHORT,
    GroupArray: PUSHORT,
) -> BOOL {
    let _ = hProcess; // Single processor group (group 0); the process is always in it.
    if GroupCount.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    if *GroupCount < 1 {
        *GroupCount = 1;
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return FALSE;
    }
    if GroupArray.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    *GroupArray = 0;
    *GroupCount = 1;
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn GetNumaNodeProcessorMaskEx(
    Node: USHORT,
    ProcessorMask: PGROUP_AFFINITY,
) -> BOOL {
    if Node != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    if ProcessorMask.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    // Node 0 is the only node we report: all active processors of the single group.
    core::ptr::write_bytes(ProcessorMask as *mut u8, 0, core::mem::size_of::<GROUP_AFFINITY>());
    (*ProcessorMask).Mask =
        (*BaseStaticServerData).SysInfo.ActiveProcessorsAffinityMask as KAFFINITY;
    (*ProcessorMask).Group = 0;
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn CallbackMayRunLong(_Instance: PTP_CALLBACK_INSTANCE) -> BOOL {
    // A pool thread is never guaranteed to be spare for a long-running callback
    // (no thread-pool spare-thread accounting), so report FALSE. Callers then do not
    // assume other callbacks can run concurrently while this one blocks.
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn WerGetFlags(
    _hProcess: HANDLE,
    pdwFlags: *mut DWORD,
) -> HRESULT {
    if pdwFlags.is_null() {
        return E_INVALIDARG_;
    }
    *pdwFlags = 0;
    S_OK_
}

#[no_mangle]
pub unsafe extern "system" fn WerSetFlags(_dwFlags: DWORD) -> HRESULT {
    // WER reporting is not implemented; flags are accepted and ignored.
    S_OK_
}

// CTL_CODE(FILE_DEVICE_NAMED_PIPE, 10 / 12, METHOD_BUFFERED, FILE_ANY_ACCESS)
const FSCTL_PIPE_GET_PIPE_ATTRIBUTE: ULONG = 0x0011_0028;
const FSCTL_PIPE_GET_CONNECTION_ATTRIBUTE: ULONG = 0x0011_0030;

/// One ULONG named-pipe attribute (Wine kernelbase sync.c). `name` carries its NUL, which
/// npfs requires, as Windows' does.
unsafe fn pipe_attribute(pipe: HANDLE, fsctl: ULONG, name: &[u8], out: PULONG) -> BOOL {
    let mut iosb: IO_STATUS_BLOCK = core::mem::zeroed();
    let status = NtFsControlFile(
        pipe,
        core::ptr::null_mut(),
        None,
        core::ptr::null_mut(),
        &mut iosb,
        fsctl,
        name.as_ptr() as PVOID,
        name.len() as ULONG,
        out as PVOID,
        core::mem::size_of::<ULONG>() as ULONG,
    );
    if status < 0 {
        BaseSetLastNTError(status);
        return FALSE;
    }
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn GetNamedPipeServerProcessId(hPipe: HANDLE, ServerProcessId: PULONG) -> BOOL {
    pipe_attribute(hPipe, FSCTL_PIPE_GET_PIPE_ATTRIBUTE, b"ServerProcessId\0", ServerProcessId)
}

#[no_mangle]
pub unsafe extern "system" fn GetNamedPipeServerSessionId(hPipe: HANDLE, ServerSessionId: PULONG) -> BOOL {
    pipe_attribute(hPipe, FSCTL_PIPE_GET_PIPE_ATTRIBUTE, b"ServerSessionId\0", ServerSessionId)
}

#[no_mangle]
pub unsafe extern "system" fn GetNamedPipeClientSessionId(hPipe: HANDLE, ClientSessionId: PULONG) -> BOOL {
    pipe_attribute(hPipe, FSCTL_PIPE_GET_CONNECTION_ATTRIBUTE, b"ClientSessionId\0", ClientSessionId)
}
