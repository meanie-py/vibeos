//! Geographic names: GetGeoInfoEx, GetUserDefaultGeoName and SetUserGeoName (upstream
//! 37986cf6e6a), over the geo table of locale.nls. GetGeoInfoW's newer types come from here too.
use crate::string::locale::{create_registry_key, SetUserGeoID, NLS_RegOpenKey};
use crate::string::nls_subst::*;
use ntdll_sys::nt::*;

extern "system" {
    fn SetLastError(code: DWORD);
    fn RtlGetLocaleFileMappingAddress(base: *mut *mut core::ffi::c_void, locale: *mut u32, offset: *mut i64) -> NTSTATUS;
}

/// The world: no nation, and the default when nothing is set.
const WORLD: GEOID = 39070;
const KEY_VALUE_PARTIAL: _KEY_VALUE_INFORMATION_CLASS = 2;

/// An ASCII literal as UTF-16.
const fn wide<const N: usize>(s: &str) -> [u16; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < s.len() {
        out[i] = s.as_bytes()[i] as u16;
        i += 1;
    }
    out
}
const NO_ISO2: [u16; 4] = wide("XX");

/// The geo section of locale.nls: a header, `ids` sorted by id, `index` sorted by name.
#[derive(Clone, Copy)]
struct Table(&'static [u8]);

fn r16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}
fn r32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn text<const N: usize>(b: &[u8], at: usize) -> Option<[u16; N]> {
    let mut out = [0; N];
    for (i, unit) in out.iter_mut().enumerate() {
        *unit = r16(b, at + 2 * i)?;
    }
    Some(out)
}
/// The text before the first NUL.
fn until_nul(s: &[u16]) -> &[u16] {
    &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())]
}

const ID_SIZE: usize = 104;
const INDEX_SIZE: usize = 12;

/// One 104-byte `struct geo_id`.
#[derive(Clone, Copy)]
pub(crate) struct Geo(&'static [u8]);

impl Geo {
    fn number(&self, at: usize) -> u32 {
        r32(self.0, at).unwrap_or(0)
    }
    fn short(&self, at: usize) -> u32 {
        r16(self.0, at).unwrap_or(0).into()
    }
    pub(crate) fn id(&self) -> GEOID {
        self.number(0)
    }
    pub(crate) fn is_nation(&self) -> bool {
        self.number(52) == GEOCLASS_NATION
    }
    fn iso2(&self) -> [u16; 4] {
        text(self.0, 60).unwrap_or(NO_ISO2)
    }
    /// What the user's "Name" setting holds: the two-letter code, or the UN number of a region
    /// that has none. Upstream stores no name for a region; Wine's test_geo_name wants "011"
    /// after SetUserGeoID(42483) and "XX" after 21242, a nation without a code.
    pub(crate) fn name(&self) -> [u16; 4] {
        let iso2 = self.iso2();
        if iso2 != NO_ISO2 || self.is_nation() {
            return iso2;
        }
        let un = self.short(76);
        [un / 100 % 10, un / 10 % 10, un % 10, 10].map(|d| if d == 10 { 0 } else { b'0' as u16 + d as u16 })
    }
}

impl Table {
    fn load() -> Option<Table> {
        let (mut base, mut locale, mut offset) = (core::ptr::null_mut(), 0, 0);
        // SAFETY: on success `base` is ntdll's view of locale.nls, mapped until the process
        // ends. The header's seventh DWORD locates the geo section, which gives its own size.
        let section = unsafe {
            if RtlGetLocaleFileMappingAddress(&mut base, &mut locale, &mut offset) < 0 {
                return None;
            }
            let geo = (base as *const u8).add((base as *const u32).add(6).read() as usize);
            let size = (geo.add(8) as *const u32).read_unaligned();
            core::slice::from_raw_parts(geo, size as usize)
        };
        (text::<4>(section, 0)? == wide("geo")).then_some(Table(section))
    }

    fn geo(&self, n: usize) -> Option<Geo> {
        let at = r32(self.0, 12)? as usize + n * ID_SIZE;
        Some(Geo(self.0.get(at..at + ID_SIZE)?))
    }

    fn by_id(&self, id: GEOID) -> Option<Geo> {
        (0..r32(self.0, 16)? as usize).filter_map(|n| self.geo(n)).find(|geo| geo.id() == id)
    }

    /// By two-letter code or UN region number, ignoring ASCII case.
    fn by_name(&self, name: &[u16]) -> Option<Geo> {
        let upper = |c: &u16| if (b'a' as u16..=b'z' as u16).contains(c) { c - 32 } else { *c };
        let index = r32(self.0, 20)? as usize;
        (0..r32(self.0, 24)? as usize).map(|n| index + n * INDEX_SIZE).find_map(|at| {
            let entry = text::<4>(self.0, at)?;
            if !until_nul(&entry).iter().map(upper).eq(name.iter().map(upper)) {
                return None;
            }
            self.geo(r32(self.0, at + 8)? as usize)
        })
    }
}

pub(crate) fn by_id(id: GEOID) -> Option<Geo> {
    Table::load()?.by_id(id)
}

/// `value` in decimal, zero-padded to `width`, and a NUL.
fn decimal(mut value: u32, width: usize) -> ([u16; 16], usize) {
    let mut out = [0u16; 16];
    let mut digits = 1;
    let mut rest = value / 10;
    while rest != 0 {
        digits += 1;
        rest /= 10;
    }
    let len = digits.max(width);
    for slot in out[..len].iter_mut().rev() {
        *slot = b'0' as u16 + (value % 10) as u16;
        value /= 10;
    }
    (out, len)
}

/// Store `s` and a NUL. The size with the NUL, or 0 and an error if it does not fit; a zero
/// `count` only asks for the size. A short buffer still gets what fits, as GetGeoInfo does.
unsafe fn put(s: &[u16], buffer: LPWSTR, count: INT) -> INT {
    let need = s.len() + 1;
    if buffer.is_null() || count <= 0 {
        return need as INT;
    }
    for (i, &unit) in s.iter().chain(&[0]).take(count as usize).enumerate() {
        *buffer.add(i) = unit;
    }
    if (count as usize) < need {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        return 0;
    }
    need as INT
}

/// The GEOTYPEs that are a field of the table (Wine's get_geo_info).
pub(crate) unsafe fn info(geo: Geo, kind: GEOTYPE, buffer: LPWSTR, count: INT) -> INT {
    let mut long = [0u16; 16];
    let len;
    match kind {
        // GEO_NATION
        1 if !geo.is_nation() => return 0,
        // GEO_NATION, GEO_ID
        1 | 18 => (long, len) = decimal(geo.id(), 1),
        // GEO_ISO_UN_NUMBER, GEO_PARENT, GEO_DIALINGCODE
        12 => (long, len) = decimal(geo.short(76), 3),
        13 => (long, len) = decimal(geo.number(56), 1),
        14 => (long, len) = decimal(geo.short(78), 1),
        // GEO_LATITUDE, GEO_LONGITUDE, GEO_ISO2, GEO_ISO3, GEO_CURRENCYCODE,
        // GEO_CURRENCYSYMBOL, GEO_NAME
        2 | 3 | 4 | 5 | 15 | 16 | 17 => {
            let (at, max) = match kind {
                2 => (4, 12),
                3 => (28, 12),
                5 => (68, 4),
                15 => (80, 4),
                16 => (88, 8),
                _ => (60, 4),
            };
            for (i, unit) in long[..max].iter_mut().enumerate() {
                *unit = geo.short(at + 2 * i) as u16;
            }
            if kind == 17 {
                long[..4].copy_from_slice(&geo.name());
            }
            len = until_nul(&long).len();
        }
        // GEO_FRIENDLYNAME: the localized name, from kernel32's own resources
        8 => return crate::string::locale::GetGeoInfoW(geo.id(), kind, buffer, count, 0),
        // GEO_OFFICIALNAME; GEO_TIMEZONES and GEO_OFFICIALLANGUAGES, which Windows lacks too
        9 => {
            SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
            return 0;
        }
        10 | 11 => return 0,
        _ => {
            SetLastError(ERROR_INVALID_FLAGS as DWORD);
            return 0;
        }
    }
    put(&long[..len], buffer, count)
}

/// The geo entry a caller's name stands for.
unsafe fn by_user_name(name: LPCWSTR) -> Option<Geo> {
    if name.is_null() {
        return None;
    }
    // No name is longer than three units: a fourth that is not the NUL settles it.
    let mut units = [0u16; 4];
    let mut len = 0;
    while *name.add(len) != 0 {
        if len == 3 {
            return None;
        }
        units[len] = *name.add(len);
        len += 1;
    }
    Table::load()?.by_name(&units[..len])
}

#[no_mangle]
pub unsafe extern "system" fn GetGeoInfoEx(location: LPWSTR, kind: GEOTYPE, buffer: LPWSTR, count: INT) -> INT {
    let Some(geo) = by_user_name(location) else {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return 0;
    };
    // GEO_NATION, GEO_RFC1766 and GEO_LCID belong to GetGeoInfo.
    if matches!(kind, 1 | 6 | 7) {
        SetLastError(ERROR_INVALID_FLAGS as DWORD);
        return 0;
    }
    info(geo, kind, buffer, count)
}

/// `HKCU\Control Panel\International\Geo`, or null.
unsafe fn open_geo_key() -> HANDLE {
    let international = create_registry_key();
    if international.is_null() {
        return core::ptr::null_mut();
    }
    let key = NLS_RegOpenKey(international, wide::<4>("Geo").as_ptr());
    NtClose(international);
    key
}

fn counted(name: &[u16]) -> _UNICODE_STRING {
    let bytes = core::mem::size_of_val(until_nul(name)) as u16;
    _UNICODE_STRING { Length: bytes, MaximumLength: bytes, Buffer: name.as_ptr() as *mut u16 }
}

/// Store the setting that goes with `geo`'s id.
pub(crate) unsafe fn store_name(key: HANDLE, geo: Geo) {
    let value_name = wide::<5>("Name");
    let mut value_name = counted(&value_name);
    let mut name = geo.name();
    let bytes = core::mem::size_of_val(until_nul(&name)) + 2;
    NtSetValueKey(key, &mut value_name, 0, REG_SZ as ULONG, name.as_mut_ptr().cast(), bytes as ULONG);
}

/// The stored name, with its length.
unsafe fn stored_name() -> Option<([u16; 32], usize)> {
    #[repr(C, align(8))]
    struct Buffer([u8; 128]);
    let key = open_geo_key();
    if key.is_null() {
        return None;
    }
    let value_name = wide::<5>("Name");
    let mut value_name = counted(&value_name);
    let mut buffer = Buffer([0; 128]);
    let mut size = 0;
    let status = NtQueryValueKey(
        key,
        &mut value_name,
        KEY_VALUE_PARTIAL,
        buffer.0.as_mut_ptr().cast(),
        core::mem::size_of::<Buffer>() as ULONG,
        &mut size,
    );
    NtClose(key);
    // KEY_VALUE_PARTIAL_INFORMATION: TitleIndex, Type, DataLength, Data.
    if status < 0 || r32(&buffer.0, 4)? != REG_SZ as u32 {
        return None;
    }
    let data = buffer.0.get(12..12 + r32(&buffer.0, 8)? as usize)?;
    let mut name = [0u16; 32];
    for (unit, bytes) in name.iter_mut().zip(data.chunks_exact(2)) {
        *unit = u16::from_le_bytes([bytes[0], bytes[1]]);
    }
    let len = until_nul(&name).len();
    Some((name, len))
}

#[no_mangle]
pub unsafe extern "system" fn GetUserDefaultGeoName(buffer: LPWSTR, count: INT) -> INT {
    if count != 0 && buffer.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return 0;
    }
    let (name, len) = stored_name().unwrap_or_else(|| {
        let nation = crate::string::locale::GetUserGeoID(GEOCLASS_NATION);
        let short = by_id(nation).filter(|_| nation != WORLD).map_or(wide("001"), |geo| geo.iso2());
        let mut name = [0u16; 32];
        name[..4].copy_from_slice(&short);
        (name, until_nul(&short).len())
    });
    if count != 0 && (count as usize) <= len {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        return 0;
    }
    put(&name[..len], buffer, count)
}

#[no_mangle]
pub unsafe extern "system" fn SetUserGeoName(name: LPWSTR) -> BOOL {
    match by_user_name(name) {
        Some(geo) => SetUserGeoID(geo.id()),
        None => {
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            0
        }
    }
}
