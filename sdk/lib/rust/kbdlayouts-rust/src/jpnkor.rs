//! `dll/keyboard/jpnkor.c` (upstream 539b424a612): kbdjpn.dll / kbdkor.dll's multiple-table
//! switcher, ordinals 3, 5 and 6, which user32's layout loader calls in user mode. The kernel
//! never runs this code: win32k keeps only the tables (KbdBuildImage takes `.data`).
//!
//! One body, instantiated per layout by `jpnkor_exports!`: the C compiles jpnkor.c twice,
//! with KBD_JAPANESE or KBD_KOREAN, and only `s_Defaults` differs. Each export is named
//! `<layout>_<export>`, as the layouts' .spec files expect.
//!
//! Hand-ported. `RtlStringCb*` are inlined as the exact length checks they perform:
//! STATUS_BUFFER_OVERFLOW (dest truncated and NUL-terminated) is still a failure.
//!
//! PANIC-FREE BY DESIGN: a layout is one merged `.data` that win32k copies into pool on every
//! load, and one bounds-checked index links panic_common's formatter in (kbdjpn went from
//! 4 KB to 222 KB). Index with `get`/`get_mut` or iterators only.

use crate::prelude::*;
use core::mem::{offset_of, size_of, zeroed};
use core::ptr::{addr_of_mut, null_mut, read_unaligned};

const KBD_TYPE_IBM_ENHANCED: u32 = 4;
const KBD_TYPE_JAPANESE: u32 = 7;
const KBD_TYPE_KOREAN: u32 = 8;
const KBD_SUBTYPE_ENGLISH_101: u32 = 0;
const KBD_SUBTYPE_JAPANESE_106: u32 = 2;
const KBD_SUBTYPE_KOREAN_103: u32 = 6;
const KBD_SUBTYPE_JAPANESE_NEC: u32 = 0x0D02;

const MAX_PATH_: usize = 260;
const F_: BOOL = 0;
const T_: BOOL = 1;
const LANG_JAPANESE_: u16 = 0x11;
const LANG_KOREAN_: u16 = 0x12;
const REG_SZ_: u32 = 1;
const REG_BINARY_: u32 = 3;
const KEY_QUERY_VALUE_: u32 = 0x0001;
const KEY_READ_: u32 = 0x0002_0019;
const OBJ_CASE_INSENSITIVE_: u32 = 0x40;
const STATUS_NO_MORE_ENTRIES_: i32 = 0x8000_001Au32 as i32;

#[repr(C)]
pub struct CLIENTKEYBOARDTYPE {
    pub Type: ULONG,
    pub SubType: ULONG,
    pub FunctionKey: ULONG,
}

/// A wide string built at compile time, NUL-terminated.
macro_rules! w {
    ($s:literal) => {{
        const S: &[u8] = $s.as_bytes();
        const N: usize = S.len() + 1;
        const W: [u16; N] = {
            let mut o = [0u16; N];
            let mut i = 0;
            while i < S.len() {
                o[i] = S[i] as u16;
                i += 1;
            }
            o
        };
        &W
    }};
}

const I8042PRT_PARAMS: &str = "\\Registry\\Machine\\System\\CurrentControlSet\\Services\\i8042prt\\Parameters";
const TS_KBDTYPE_MAPPING: &str = "\\Registry\\Machine\\System\\CurrentControlSet\\Control\\Terminal Server\\KeyboardType Mapping";
const KBD_DYNAMIC_TABLES_KEY: &str = "\\Registry\\Machine\\System\\CurrentControlSet\\Control\\Keyboard Layout\\Dynamic Tables";
/// The original kbdkor.dll also uses "kbdjpn".
const KBD_DYNAMIC_TABLES_NAME: &str = "kbdjpn";

/// A fixed WCHAR buffer filled from ASCII pieces. `None` where `RtlStringCb*` would fail
/// (the text plus its NUL does not fit).
struct WBuf<const N: usize> {
    b: [u16; N],
    n: usize,
}
impl<const N: usize> WBuf<N> {
    fn new() -> Self {
        WBuf { b: [0; N], n: 0 }
    }
    fn push(&mut self, s: &[u8]) -> Option<()> {
        if self.n + s.len() >= N {
            return None;
        }
        for &c in s {
            *self.b.get_mut(self.n)? = c as u16;
            self.n += 1;
        }
        *self.b.get_mut(self.n)? = 0;
        Some(())
    }
}

unsafe fn init_oa(oa: &mut OBJECT_ATTRIBUTES, name: *mut UNICODE_STRING) {
    oa.Length = size_of::<OBJECT_ATTRIBUTES>() as ULONG;
    oa.RootDirectory = null_mut();
    oa.ObjectName = name;
    oa.Attributes = OBJ_CASE_INSENSITIVE_ as ULONG;
    oa.SecurityDescriptor = null_mut();
    oa.SecurityQualityOfService = null_mut();
}

#[repr(C)]
struct PartialBuf {
    info: KEY_VALUE_PARTIAL_INFORMATION,
    extra: [WCHAR; MAX_PATH_ - 1],
}
#[repr(C)]
struct FullBuf {
    info: KEY_VALUE_FULL_INFORMATION,
    extra: [WCHAR; MAX_PATH_ - 1],
}

/// Reads REG_SZ `value` under `key` into `out[..cch]`.
unsafe fn QueryRealDllName(key: *const u16, value: *const u16, out: PWSTR, cch: usize) -> BOOL {
    if cch == 0 {
        return F_;
    }
    let mut KeyName: UNICODE_STRING = zeroed();
    let mut ValueName: UNICODE_STRING = zeroed();
    let mut oa: OBJECT_ATTRIBUTES = zeroed();
    let mut hKey: HANDLE = null_mut();
    let mut buf: PartialBuf = zeroed();
    let cbHeader = offset_of!(KEY_VALUE_PARTIAL_INFORMATION, Data);

    RtlInitUnicodeString(&mut KeyName, key);
    init_oa(&mut oa, &mut KeyName);
    if NtOpenKey(&mut hKey, KEY_QUERY_VALUE_ as ACCESS_MASK, &mut oa) < 0 {
        return F_;
    }
    RtlInitUnicodeString(&mut ValueName, value);
    let mut cbResult: ULONG = 0;
    let Status = NtQueryValueKey(
        hKey,
        &mut ValueName,
        KeyValuePartialInformation,
        addr_of_mut!(buf) as PVOID,
        size_of::<PartialBuf>() as ULONG,
        &mut cbResult,
    );
    NtClose(hKey);
    if Status < 0 {
        return F_;
    }
    let info = &buf.info;
    let cbResult = cbResult as usize;
    let len = info.DataLength as usize;
    if cbResult < cbHeader || info.Type != REG_SZ_ as ULONG || len == 0 || len > cbResult - cbHeader || len % 2 != 0 {
        return F_;
    }
    // RtlStringCbCopyNW(out, cch * 2, Data, DataLength): stop at the first NUL in the source.
    let src = (addr_of_mut!(buf) as *const u8).add(cbHeader) as *const u16;
    let mut n = 0;
    while n < len / 2 && read_unaligned(src.add(n)) != 0 {
        n += 1;
    }
    let ok = n < cch;
    let n = if ok { n } else { cch - 1 };
    for i in 0..n {
        *out.add(i) = read_unaligned(src.add(i));
    }
    *out.add(n) = 0;
    (ok && *out != 0) as BOOL
}

/// Wide copy of an ASCII literal, NUL-terminated (the callers' buffers always fit it).
unsafe fn copy_lit(out: PWSTR, cch: usize, s: &[u16]) -> BOOL {
    if s.len() > cch {
        return F_;
    }
    for (i, &c) in s.iter().enumerate() {
        *out.add(i) = c;
    }
    T_
}

fn primary_lang(hKL: HKL) -> u16 {
    (hKL as usize as u32 & 0x3ff) as u16
}

/// Terminal Server (Hydra) path: `pClientKbdType` non-NULL.
unsafe fn KbdLayerRealDllFileForWBT(hKL: HKL, out: PWSTR, cch: usize, kt: *const CLIENTKEYBOARDTYPE) -> BOOL {
    let wLang = primary_lang(hKL);
    let mut szKey = WBuf::<MAX_PATH_>::new();
    let sub: &[u8] = match wLang {
        LANG_JAPANESE_ => b"\\JPN",
        LANG_KOREAN_ => b"\\KOR",
        _ => return F_,
    };
    if szKey.push(TS_KBDTYPE_MAPPING.as_bytes()).and_then(|_| szKey.push(sub)).is_none() {
        return F_;
    }
    // L"%08X%04u" into WCHAR[8 + 4 + 1]: a FunctionKey of five or more digits overflows.
    let mut szValue = WBuf::<{ 8 + 4 + 1 }>::new();
    let mut hex = [0u8; 8];
    let mut v = (*kt).SubType;
    for i in (0..8).rev() {
        hex[i] = b"0123456789ABCDEF"[(v & 0xF) as usize];
        v >>= 4;
    }
    // %04u: the decimal digits right-aligned in dec, at least four of them.
    let mut dec = [0u8; 10];
    let mut d = (*kt).FunctionKey;
    for c in dec.iter_mut().rev() {
        *c = b'0' + (d % 10) as u8;
        d /= 10;
    }
    let first = dec.iter().position(|&c| c != b'0').unwrap_or(dec.len()).min(dec.len() - 4);
    let digits = dec.get(first..).unwrap_or(&[]);
    if szValue.push(&hex).and_then(|_| szValue.push(digits)).is_none() {
        return F_;
    }
    if QueryRealDllName(szKey.b.as_ptr(), szValue.b.as_ptr(), out, cch) != 0 {
        return T_;
    }
    // Retry with the value name truncated to the subtype.
    szValue.b[8] = 0;
    if QueryRealDllName(szKey.b.as_ptr(), szValue.b.as_ptr(), out, cch) != 0 {
        return T_;
    }
    if wLang == LANG_JAPANESE_ {
        copy_lit(out, cch, w!("kbd101.dll"))
    } else {
        copy_lit(out, cch, w!("kbd101a.dll"))
    }
}

/// `KbdLayerRealDllFileNT4` @3.
pub unsafe fn RealDllFileNT4(out: PWSTR) -> BOOL {
    if out.is_null() {
        return F_;
    }
    *out = 0;
    let mut key = WBuf::<MAX_PATH_>::new();
    key.push(I8042PRT_PARAMS.as_bytes());
    QueryRealDllName(key.b.as_ptr(), w!("LayerDriver").as_ptr(), out, MAX_PATH_)
}

/// `KbdLayerRealDllFile` @5.
pub unsafe fn RealDllFile(hKL: HKL, out: PWSTR, kt: *const CLIENTKEYBOARDTYPE, _reserved: PVOID) -> BOOL {
    if out.is_null() {
        return F_;
    }
    *out = 0;
    if !kt.is_null() {
        return KbdLayerRealDllFileForWBT(hKL, out, MAX_PATH_, kt);
    }
    let suffix: &[u8] = match primary_lang(hKL) {
        LANG_JAPANESE_ => b" JPN",
        LANG_KOREAN_ => b" KOR",
        _ => b"",
    };
    let mut szValue = WBuf::<32>::new();
    if szValue.push(b"LayerDriver").and_then(|_| szValue.push(suffix)).is_none() {
        return F_;
    }
    let mut key = WBuf::<MAX_PATH_>::new();
    key.push(I8042PRT_PARAMS.as_bytes());
    QueryRealDllName(key.b.as_ptr(), szValue.b.as_ptr(), out, MAX_PATH_)
}

unsafe fn ParseDynamicTableEntry(pMulti: &mut KBDTABLE_MULTI, pInfo: *const KEY_VALUE_FULL_INFORMATION, cbInfo: ULONG) -> bool {
    let Some(pDesc) = pMulti.aKbdTables.get_mut(pMulti.nTables as usize) else { return false };
    let cbInfo = cbInfo as usize;
    if cbInfo < size_of::<KEY_VALUE_FULL_INFORMATION>() {
        return false;
    }
    let i = &*pInfo;
    let (nl, dl, doff) = (i.NameLength as usize, i.DataLength as usize, i.DataOffset as usize);
    if i.Type != REG_BINARY_ as ULONG
        || nl == 0
        || offset_of!(KEY_VALUE_FULL_INFORMATION, Name) + nl > cbInfo
        || nl >= size_of::<[WCHAR; 32]>()
        || nl % 2 != 0
        || dl != 3 * size_of::<ULONG>()
        || doff > cbInfo
        || cbInfo - doff < dl
    {
        return false;
    }
    // Make wszDllName NUL-terminated.
    let name = (pInfo as *const u8).add(offset_of!(KEY_VALUE_FULL_INFORMATION, Name)) as *const u16;
    for (k, c) in pDesc.wszDllName.iter_mut().take(nl / 2).enumerate() {
        *c = read_unaligned(name.add(k));
    }
    if let Some(c) = pDesc.wszDllName.get_mut(nl / 2) {
        *c = 0;
    }
    // "kbd106.dll,something" -> "kbd106.dll"
    for c in pDesc.wszDllName.iter_mut() {
        match *c {
            0 => break,
            0x2C => {
                *c = 0;
                break;
            }
            _ => {}
        }
    }
    let pdw = (pInfo as *const u8).add(doff) as *const ULONG;
    if read_unaligned(pdw) != 0 {
        return false;
    }
    pDesc.dwType = read_unaligned(pdw.add(1));
    pDesc.dwSubType = read_unaligned(pdw.add(2));
    true
}

/// T_ if at least one table was read. A malformed entry discards everything.
unsafe fn LoadDynamicTables(name: &str, pMulti: &mut KBDTABLE_MULTI) -> bool {
    *pMulti = zeroed();
    let mut szPath = WBuf::<MAX_PATH_>::new();
    if szPath.push(KBD_DYNAMIC_TABLES_KEY.as_bytes()).and_then(|_| szPath.push(b"\\")).and_then(|_| szPath.push(name.as_bytes())).is_none() {
        return false;
    }
    let mut KeyName: UNICODE_STRING = zeroed();
    let mut oa: OBJECT_ATTRIBUTES = zeroed();
    let mut hKey: HANDLE = null_mut();
    RtlInitUnicodeString(&mut KeyName, szPath.b.as_ptr());
    init_oa(&mut oa, &mut KeyName);
    if NtOpenKey(&mut hKey, KEY_READ_ as ACCESS_MASK, &mut oa) < 0 {
        return false;
    }
    let mut buf: FullBuf = zeroed();
    pMulti.nTables = 0;
    while (pMulti.nTables as u32) < KBDTABLE_MULTI_MAX {
        let mut cbResult: ULONG = 0;
        let Status = NtEnumerateValueKey(
            hKey,
            pMulti.nTables as ULONG,
            KeyValueFullInformation,
            addr_of_mut!(buf) as PVOID,
            size_of::<FullBuf>() as ULONG,
            &mut cbResult,
        );
        if Status == STATUS_NO_MORE_ENTRIES_ {
            break;
        }
        if Status < 0 || !ParseDynamicTableEntry(pMulti, addr_of_mut!(buf.info), cbResult) {
            pMulti.nTables = 0;
            break;
        }
        pMulti.nTables += 1;
    }
    NtClose(hKey);
    pMulti.nTables > 0
}

pub struct DefaultInfo {
    pub dll: &'static [u16],
    pub ty: u32,
    pub sub: u32,
}

unsafe fn SetDefaultTables(pMulti: &mut KBDTABLE_MULTI, defaults: &[DefaultInfo]) {
    *pMulti = zeroed();
    pMulti.nTables = defaults.len() as UINT;
    for (d, s) in pMulti.aKbdTables.iter_mut().zip(defaults) {
        for (w, &c) in d.wszDllName.iter_mut().zip(s.dll) {
            *w = c;
        }
        d.dwType = s.ty;
        d.dwSubType = s.sub;
    }
}

/// `KbdLayerMultiDescriptor` @6.
pub unsafe fn MultiDescriptor(pMulti: PKBDTABLE_MULTI, defaults: &[DefaultInfo]) -> BOOL {
    if pMulti.is_null() {
        return F_;
    }
    if !LoadDynamicTables(KBD_DYNAMIC_TABLES_NAME, &mut *pMulti) {
        SetDefaultTables(&mut *pMulti, defaults);
    }
    T_
}

pub static JPN_DEFAULTS: [DefaultInfo; 3] = [
    DefaultInfo { dll: w!("kbd101.dll"), ty: KBD_TYPE_IBM_ENHANCED, sub: KBD_SUBTYPE_ENGLISH_101 },
    DefaultInfo { dll: w!("kbd106.dll"), ty: KBD_TYPE_JAPANESE, sub: KBD_SUBTYPE_JAPANESE_106 },
    DefaultInfo { dll: w!("kbdnec.dll"), ty: KBD_TYPE_JAPANESE, sub: KBD_SUBTYPE_JAPANESE_NEC },
];
pub static KOR_DEFAULTS: [DefaultInfo; 2] = [
    DefaultInfo { dll: w!("kbd101a.dll"), ty: KBD_TYPE_IBM_ENHANCED, sub: KBD_SUBTYPE_ENGLISH_101 },
    DefaultInfo { dll: w!("kbd103.dll"), ty: KBD_TYPE_KOREAN, sub: KBD_SUBTYPE_KOREAN_103 },
];
const _: () = assert!(JPN_DEFAULTS.len() <= KBDTABLE_MULTI_MAX as usize && KOR_DEFAULTS.len() <= KBDTABLE_MULTI_MAX as usize);

macro_rules! jpnkor_exports {
    ($nt4:literal, $real:literal, $multi:literal, $defaults:ident) => {
        const _: () = {
            #[export_name = $nt4]
            pub unsafe extern "system" fn KbdLayerRealDllFileNT4(p: PWSTR) -> BOOL {
                RealDllFileNT4(p)
            }
            #[export_name = $real]
            pub unsafe extern "system" fn KbdLayerRealDllFile(h: HKL, p: PWSTR, k: *const CLIENTKEYBOARDTYPE, r: PVOID) -> BOOL {
                RealDllFile(h, p, k, r)
            }
            #[export_name = $multi]
            pub unsafe extern "system" fn KbdLayerMultiDescriptor(m: PKBDTABLE_MULTI) -> BOOL {
                MultiDescriptor(m, &$defaults)
            }
        };
    };
}
jpnkor_exports!("kbdjpn_KbdLayerRealDllFileNT4", "kbdjpn_KbdLayerRealDllFile", "kbdjpn_KbdLayerMultiDescriptor", JPN_DEFAULTS);
jpnkor_exports!("kbdkor_KbdLayerRealDllFileNT4", "kbdkor_KbdLayerRealDllFile", "kbdkor_KbdLayerMultiDescriptor", KOR_DEFAULTS);
