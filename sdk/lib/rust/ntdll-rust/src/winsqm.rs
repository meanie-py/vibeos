//! `WinSqm*`: software quality metrics, the usage statistics Windows once collected.
//!
//! Windows 11 keeps the names and collects nothing: the functions only return, nobody is opted
//! in and no session can be started. So these bodies are the whole behaviour, not stand-ins. The
//! values and the argument sizes were measured on Windows 11 26300 (`popped` bytes, 32-bit).

type Word = usize;
type Ulong = u32;

macro_rules! sqm {
    ($($name:ident($($arg:ty),*) = $value:expr;)*) => { $(
        #[no_mangle]
        pub extern "system" fn $name($(_: $arg),*) -> usize { $value }
    )* };
}

/// `WinSqmStartSession`: no session, INVALID_HANDLE_VALUE.
const NO_SESSION: usize = usize::MAX;

sqm! {
    WinSqmAddToAverageDWORD(Word, Ulong, Ulong) = 0;
    WinSqmAddToStream(Word, Ulong, Ulong, Word) = 0;
    WinSqmAddToStreamEx(Word, Ulong, Ulong, Word, Ulong) = 0;
    WinSqmCheckEscalationAddToStreamEx(Word, Ulong, Ulong, Word, Ulong) = 0;
    WinSqmCheckEscalationSetDWORD(Word, Ulong, Ulong, Ulong) = 0;
    WinSqmCheckEscalationSetDWORD64(Word, Ulong, u64, Ulong) = 0;
    WinSqmCheckEscalationSetString(Word, Ulong, Word, Ulong) = 0;
    WinSqmCommonDatapointDelete(Ulong) = 1;
    WinSqmCommonDatapointSetDWORD(Ulong, Ulong, Ulong) = 1;
    WinSqmCommonDatapointSetDWORD64(Ulong, u64, Ulong) = 1;
    WinSqmCommonDatapointSetStreamEx(Ulong, Ulong, Word, Ulong, Ulong) = 1;
    WinSqmCommonDatapointSetString(Ulong, Word, Ulong) = 1;
    WinSqmEndSession(Word) = 0;
    WinSqmEventEnabled(Ulong, Word) = 0;
    WinSqmEventWrite(Word, Ulong, Word) = 0;
    WinSqmGetEscalationRuleStatus(Ulong, Ulong) = 0;
    WinSqmGetInstrumentationProperty(Word, Word, Word, Word) = 0;
    WinSqmIncrementDWORD(Word, Ulong, Ulong) = 0;
    WinSqmIsOptedIn() = 0;
    WinSqmIsOptedInEx(Ulong) = 0;
    WinSqmIsSessionDisabled(Word) = 1;
    WinSqmSetDWORD(Word, Ulong, Ulong) = 0;
    WinSqmSetDWORD64(Word, Ulong, u64) = 0;
    WinSqmSetEscalationInfo(Word, Ulong, Word, Word) = 1;
    WinSqmSetIfMaxDWORD(Word, Ulong, Ulong) = 0;
    WinSqmSetIfMinDWORD(Word, Ulong, Ulong) = 0;
    WinSqmSetString(Word, Ulong, Word) = 0;
    WinSqmStartSession(Word, Ulong, Ulong) = NO_SESSION;
    WinSqmStartSessionForPartner(Word, Ulong, Ulong, Word) = NO_SESSION;
    WinSqmStartSqmOptinListener() = 0;
}
