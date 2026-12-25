//! `debug.c` as `debug_ros.c` builds it: Wine's debug channels and dbgstr helpers, with
//! malloc/free/realloc/_strdup over the Local heap (debug_ros.c renames them `libwine_*` so the
//! module's own CRT is untouched; here they are private functions and are not exported).
//!
//! The four C-variadic entries are va_entry! thunks (src/va_entries.rs) that land in the
//! `libwine_dbg_*` va_list twins below.

use crate::win::*;
use core::sync::atomic::{AtomicU32, Ordering};

// ---- wine/debug.h ----------------------------------------------------------------------

/// `enum __wine_debug_class`.
pub const __WINE_DBCL_FIXME: c_int = 0;
pub const __WINE_DBCL_ERR: c_int = 1;
pub const __WINE_DBCL_WARN: c_int = 2;
pub const __WINE_DBCL_TRACE: c_int = 3;
/// The lazy-init flag: a channel still carrying it takes the default flags on first query.
pub const __WINE_DBCL_INIT: c_int = 7;

/// `struct __wine_debug_channel`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wine_debug_channel {
    pub flags: u8,
    pub name: [c_char; 15],
}

/// `struct __wine_debug_functions`: every pointer is a plain (cdecl) C function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wine_debug_functions {
    pub get_temp_buffer: unsafe extern "C" fn(n: usize) -> *mut c_char,
    pub release_temp_buffer: unsafe extern "C" fn(buffer: *mut c_char, n: usize),
    pub dbgstr_an: unsafe extern "C" fn(s: *const c_char, n: c_int) -> *const c_char,
    pub dbgstr_wn: unsafe extern "C" fn(s: *const WCHAR, n: c_int) -> *const c_char,
    pub dbg_vprintf: unsafe extern "C" fn(format: *const c_char, args: va_list) -> c_int,
    pub dbg_vlog: unsafe extern "C" fn(
        cls: c_int,
        channel: *mut __wine_debug_channel,
        file: *const c_char,
        function: *const c_char,
        line: c_int,
        format: *const c_char,
        args: va_list,
    ) -> c_int,
}

/// A channel name as `WINE_DECLARE_DEBUG_CHANNEL` stores it: NUL-padded to 15 bytes.
pub const fn channel(name: &[u8]) -> __wine_debug_channel {
    let mut n = [0 as c_char; 15];
    let mut i = 0;
    while i < name.len() && i < 14 {
        n[i] = name[i] as c_char;
        i += 1;
    }
    __wine_debug_channel { flags: !0, name: n }
}

// The C-variadic entries, defined by the va_entry! thunks in va_entries.rs. Calling a variadic is stable.
extern "C" {
    pub fn wine_dbg_printf(format: *const c_char, ...) -> c_int;
    pub fn ros_dbg_log(
        cls: c_int,
        channel: *mut __wine_debug_channel,
        file: *const c_char,
        func: *const c_char,
        line: c_int,
        format: *const c_char, ...
    ) -> c_int;
}

// ---- state -----------------------------------------------------------------------------

static debug_classes: [&[u8]; 4] = [b"fixme", b"err", b"warn", b"trace"];

const MAX_DEBUG_OPTIONS: usize = 256;

static mut default_flags: u8 = (1 << __WINE_DBCL_ERR) | (1 << __WINE_DBCL_FIXME);
static mut nb_debug_options: c_int = -1;
static mut debug_options: [__wine_debug_channel; MAX_DEBUG_OPTIONS] =
    [__wine_debug_channel { flags: 0, name: [0; 15] }; MAX_DEBUG_OPTIONS];

static mut __wine_dbch_pid: __wine_debug_channel = channel(b"pid");
static mut __wine_dbch_tid: __wine_debug_channel = channel(b"tid");

static mut funcs: __wine_debug_functions = __wine_debug_functions {
    get_temp_buffer,
    release_temp_buffer,
    dbgstr_an: default_dbgstr_an,
    dbgstr_wn: default_dbgstr_wn,
    dbg_vprintf: default_dbg_vprintf,
    dbg_vlog: rosfmt_default_dbg_vlog,
};

// ---- debug_ros.c's allocator -------------------------------------------------------------

unsafe fn malloc(size: usize) -> *mut c_char {
    LocalAlloc(0, size).cast()
}

unsafe fn free(ptr: *mut c_char) {
    LocalFree(ptr.cast());
}

unsafe fn realloc(ptr: *mut c_char, size: usize) -> *mut c_char {
    if ptr.is_null() {
        return malloc(size);
    }
    LocalReAlloc(ptr.cast(), size, LMEM_MOVEABLE).cast()
}

// ---- helpers -----------------------------------------------------------------------------

/// `strcmp` over the channel-name arrays: unsigned bytes, up to the first NUL.
fn name_cmp(a: &[u8], b: &[c_char; 15]) -> core::cmp::Ordering {
    let blen = b.iter().position(|&c| c == 0).unwrap_or(15);
    let bb: [u8; 15] = b.map(|c| c as u8);
    a.cmp(&bb[..blen])
}

/// The channel's name, up to its NUL.
fn chan_name(c: &__wine_debug_channel) -> &[u8] {
    // SAFETY: c_char and u8 have one layout.
    let bytes: &[u8; 15] = unsafe { &*(&c.name as *const [c_char; 15] as *const [u8; 15]) };
    let n = bytes.iter().position(|&b| b == 0).unwrap_or(15);
    &bytes[..n]
}

/// `bsearch(channel->name, debug_options, nb_debug_options, …, cmp_name)`.
unsafe fn find_option(name: &[u8]) -> *mut __wine_debug_channel {
    let opts = &mut *core::ptr::addr_of_mut!(debug_options);
    match opts[..nb_debug_options as usize].binary_search_by(|o| name_cmp(name, &o.name).reverse()) {
        Ok(i) => &mut opts[i],
        Err(_) => core::ptr::null_mut(),
    }
}

/// `TRACE_ON(ch)`: the channel's own trace bit, then the configured flags.
unsafe fn trace_on(ch: *mut __wine_debug_channel) -> bool {
    ((*ch).flags & (1 << __WINE_DBCL_TRACE)) != 0
        && (__wine_dbg_get_channel_flags(ch) & (1 << __WINE_DBCL_TRACE)) != 0
}

// ---- channels ----------------------------------------------------------------------------

/// Get the flags to use for a given channel, possibly setting them too in case of lazy init.
#[no_mangle]
pub unsafe extern "C" fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> u8 {
    if nb_debug_options == -1 {
        debug_init();
    }
    if nb_debug_options != 0 {
        let opt = find_option(chan_name(&*channel));
        if !opt.is_null() {
            return (*opt).flags;
        }
    }
    // no option for this channel
    if ((*channel).flags & (1 << __WINE_DBCL_INIT)) != 0 {
        (*channel).flags = default_flags;
    }
    default_flags
}

/// Set the flags to use for a given channel; 0 if the channel is not available to set.
#[no_mangle]
pub unsafe extern "C" fn __wine_dbg_set_channel_flags(channel: *mut __wine_debug_channel, set: u8, clear: u8) -> c_int {
    if nb_debug_options == -1 {
        debug_init();
    }
    if nb_debug_options != 0 {
        let opt = find_option(chan_name(&*channel));
        if !opt.is_null() {
            (*opt).flags = ((*opt).flags & !clear) | set;
            return 1;
        }
    }
    0
}

/// Add a debug option, keeping the list sorted by name.
unsafe fn add_option(name: &[u8], set: u8, clear: u8) {
    if name.is_empty() {
        // "all" option
        default_flags = (default_flags & !clear) | set;
        return;
    }
    if name.len() >= 15 {
        return;
    }
    let opts = &mut *core::ptr::addr_of_mut!(debug_options);
    let n = nb_debug_options as usize;
    let pos = match opts[..n].binary_search_by(|o| name_cmp(name, &o.name).reverse()) {
        Ok(i) => {
            opts[i].flags = (opts[i].flags & !clear) | set;
            return;
        }
        Err(i) => i,
    };
    if n >= MAX_DEBUG_OPTIONS {
        return;
    }
    opts.copy_within(pos..n, pos + 1);
    let mut entry = __wine_debug_channel { flags: (default_flags & !clear) | set, name: [0; 15] };
    for (d, &s) in entry.name.iter_mut().zip(name) {
        *d = s as c_char;
    }
    opts[pos] = entry;
    nb_debug_options += 1;
}

/// Parse a set of debugging option specifications (`[class]+xxx,[class]-yyy,…`) and add them
/// to the option list.
unsafe fn parse_options(s: &[u8]) {
    for opt in s.split(|&c| c == b',') {
        let mut set: u8 = 0;
        let mut clear: u8 = 0;
        // p = opt + strcspn(opt, "+-"); a spec with neither is a bare channel name.
        let mut p = opt.iter().position(|&c| c == b'+' || c == b'-').unwrap_or(opt.len());
        if p == opt.len() {
            p = 0;
        }
        if p > 0 {
            let class = &opt[..p];
            let Some(i) = debug_classes.iter().position(|c| *c == class) else {
                continue; // bad class name, skip it
            };
            if opt[p] == b'+' {
                set |= 1 << i;
            } else {
                clear |= 1 << i;
            }
        } else if opt.first() == Some(&b'-') {
            clear = !0;
        } else {
            set = !0;
        }
        if matches!(opt.get(p), Some(b'+') | Some(b'-')) {
            p += 1;
        }
        let rest = &opt[p..];
        if rest.is_empty() {
            continue;
        }
        if rest == b"all" {
            default_flags = (default_flags & !clear) | set;
        } else {
            add_option(rest, set, clear);
        }
    }
}

/// `GetEnvironmentVariableA(name)` into a Local-heap buffer, handed to `f` and freed.
unsafe fn with_env(name: &[u8], f: impl FnOnce(&[u8])) {
    let len = GetEnvironmentVariableA(name.as_ptr().cast(), core::ptr::null_mut(), 0);
    if len == 0 {
        return;
    }
    let buf = malloc(len as usize);
    if buf.is_null() {
        return;
    }
    if GetEnvironmentVariableA(name.as_ptr().cast(), buf, len) < len {
        f(cstr_bytes(buf));
    }
    free(buf);
}

/// Read DEBUGCHANNEL (`+all,warn-heap`, …) and DEBUGFORMAT (`wine`, `extended`/`ext`, or
/// anything else for the ReactOS default) once.
unsafe fn debug_init() {
    // GetEnvironmentVariableA will change LastError!
    let last_error = GetLastError();
    if nb_debug_options != -1 {
        return; // already initialized
    }
    nb_debug_options = 0;

    // The C _strdup()s the value before parse_options cuts it up in place; the Rust reads
    // the slices directly, so there is no copy to make.
    with_env(b"DEBUGCHANNEL\0", |s| parse_options(s));
    with_env(b"DEBUGFORMAT\0", |s| {
        funcs.dbg_vlog = match s {
            b"wine" => winefmt_default_dbg_vlog,
            b"extended" | b"ext" => extfmt_default_dbg_vlog,
            _ => rosfmt_default_dbg_vlog,
        };
    });

    SetLastError(last_error);
}

// ---- the varargs entries' bodies (va_entries.rs) ------------------------------------------

/// `wine_dbg_printf`'s body: `funcs.dbg_vprintf`.
#[no_mangle]
pub unsafe extern "C" fn libwine_dbg_vprintf(format: *const c_char, args: va_list) -> c_int {
    (funcs.dbg_vprintf)(format, args)
}

/// `wine_dbg_sprintf`'s body: printf into a 200-byte temp buffer.
#[no_mangle]
pub unsafe extern "C" fn libwine_dbg_vsprintf(format: *const c_char, args: va_list) -> *const c_char {
    const MAX_SIZE: usize = 200;
    let ret = (funcs.get_temp_buffer)(MAX_SIZE);
    // Diverges from the C: a failed temp-buffer allocation returned NULL into vsnprintf,
    // which wrote through it. Return an empty string instead.
    if ret.is_null() {
        return b"\0".as_ptr().cast();
    }
    let len = _vsnprintf(ret, MAX_SIZE, format, args);
    if len == -1 || len as usize >= MAX_SIZE {
        *ret.add(MAX_SIZE - 1) = 0;
    } else {
        (funcs.release_temp_buffer)(ret, len as usize + 1);
    }
    ret
}

/// `wine_dbg_log` / `ros_dbg_log`'s body: the channel's class check, then `funcs.dbg_vlog`.
#[no_mangle]
pub unsafe extern "C" fn libwine_dbg_vlog(
    cls: c_int,
    channel: *mut __wine_debug_channel,
    file: *const c_char,
    func: *const c_char,
    line: c_int,
    format: *const c_char,
    args: va_list,
) -> c_int {
    // `1 << cls` in C int arithmetic: a class past 7 tests no flag bit and logs nothing.
    if (__wine_dbg_get_channel_flags(channel) as u32 & 1u32.wrapping_shl(cls as u32)) == 0 {
        return -1;
    }
    (funcs.dbg_vlog)(cls, channel, file, func, line, format, args)
}

#[no_mangle]
pub unsafe extern "C" fn __wine_dbg_output(s: *const c_char) -> c_int {
    wine_dbg_printf(b"%s\0".as_ptr().cast(), s)
}

// ---- temp buffers ------------------------------------------------------------------------

static mut temp_list: [*mut c_char; 32] = [core::ptr::null_mut(); 32];
static temp_pos: AtomicU32 = AtomicU32::new(0);

/// Allocate some tmp string space: a ring of 32 buffers. Not 100% thread-safe, as the C says:
/// two threads 32 calls apart share a slot.
unsafe extern "C" fn get_temp_buffer(size: usize) -> *mut c_char {
    // The C's `long pos` wraps by signed overflow; the unsigned counter wraps cleanly.
    let idx = (temp_pos.fetch_add(1, Ordering::SeqCst) % 32) as usize;
    let list = &mut *core::ptr::addr_of_mut!(temp_list);
    let ret = realloc(list[idx], size);
    if !ret.is_null() {
        list[idx] = ret;
    }
    ret
}

/// Release the unused part of the buffer: nothing to do.
unsafe extern "C" fn release_temp_buffer(_buffer: *mut c_char, _size: usize) {}

// ---- dbgstr ------------------------------------------------------------------------------

const HEX: &[u8; 16] = b"0123456789abcdef";

/// `"#%04x"` of a resource ordinal (a pointer below 64K).
unsafe fn ordinal_str(p: usize) -> *const c_char {
    let res = (funcs.get_temp_buffer)(6);
    if res.is_null() {
        return core::ptr::null();
    }
    let w = (p & 0xffff) as u16;
    let out = [b'#', HEX[(w >> 12) as usize], HEX[((w >> 8) & 15) as usize], HEX[((w >> 4) & 15) as usize], HEX[(w & 15) as usize], 0];
    core::ptr::copy_nonoverlapping(out.as_ptr(), res.cast(), 6);
    res
}

/// The common escape: `\n \r \t \" \\` as themselves, printable ASCII verbatim.
fn escape(c: u32) -> Option<[u8; 2]> {
    match c {
        0x0a => Some(*b"\\n"),
        0x0d => Some(*b"\\r"),
        0x09 => Some(*b"\\t"),
        0x22 => Some(*b"\\\""),
        0x5c => Some(*b"\\\\"),
        _ => None,
    }
}

/// Default `wine_dbgstr_an`: a quoted, escaped copy of at most ~300 chars.
unsafe extern "C" fn default_dbgstr_an(mut s: *const c_char, mut n: c_int) -> *const c_char {
    if (s as usize >> 16) == 0 {
        if s.is_null() {
            return b"(null)\0".as_ptr().cast();
        }
        return ordinal_str(s as usize);
    }
    if n == -1 {
        n = strlen(s) as c_int;
    }
    if n < 0 {
        n = 0;
    }
    let size = 10 + core::cmp::min(300, n as usize * 4);
    let res = (funcs.get_temp_buffer)(size).cast::<u8>();
    if res.is_null() {
        return core::ptr::null();
    }
    let mut dst = res;
    let limit = res.add(size - 9);
    *dst = b'"';
    dst = dst.add(1);
    while n > 0 && dst <= limit {
        n -= 1;
        let c = *s as u8;
        s = s.add(1);
        if let Some(e) = escape(c as u32) {
            *dst = e[0];
            *dst.add(1) = e[1];
            dst = dst.add(2);
        } else if (b' '..=126).contains(&c) {
            *dst = c;
            dst = dst.add(1);
        } else {
            *dst = b'\\';
            *dst.add(1) = b'x';
            *dst.add(2) = HEX[(c >> 4) as usize & 0x0f];
            *dst.add(3) = HEX[c as usize & 0x0f];
            dst = dst.add(4);
        }
    }
    finish_dbgstr(res, dst, n)
}

/// Default `wine_dbgstr_wn`: `L"…"`, non-ASCII as `\xxxx`.
unsafe extern "C" fn default_dbgstr_wn(mut s: *const WCHAR, mut n: c_int) -> *const c_char {
    if (s as usize >> 16) == 0 {
        if s.is_null() {
            return b"(null)\0".as_ptr().cast();
        }
        return ordinal_str(s as usize);
    }
    if n == -1 {
        let mut end = s;
        while *end != 0 {
            end = end.add(1);
        }
        n = end.offset_from(s) as c_int;
    }
    if n < 0 {
        n = 0;
    }
    let size = 12 + core::cmp::min(300, n as usize * 5);
    let res = (funcs.get_temp_buffer)(size).cast::<u8>();
    if res.is_null() {
        return core::ptr::null();
    }
    let mut dst = res;
    let limit = res.add(size - 10);
    *dst = b'L';
    *dst.add(1) = b'"';
    dst = dst.add(2);
    while n > 0 && dst <= limit {
        n -= 1;
        let c = *s;
        s = s.add(1);
        if let Some(e) = escape(c as u32) {
            *dst = e[0];
            *dst.add(1) = e[1];
            dst = dst.add(2);
        } else if (0x20..=126).contains(&c) {
            *dst = c as u8;
            dst = dst.add(1);
        } else {
            // sprintf(dst, "%04x", c): four lowercase hex digits after the backslash.
            *dst = b'\\';
            for k in 0..4 {
                *dst.add(1 + k) = HEX[((c >> (12 - 4 * k)) & 15) as usize];
            }
            dst = dst.add(5);
        }
    }
    finish_dbgstr(res, dst, n)
}

/// The closing quote, `...` when the string was cut, the NUL, and the release.
unsafe fn finish_dbgstr(res: *mut u8, mut dst: *mut u8, n: c_int) -> *const c_char {
    *dst = b'"';
    dst = dst.add(1);
    if n > 0 {
        for _ in 0..3 {
            *dst = b'.';
            dst = dst.add(1);
        }
    }
    *dst = 0;
    dst = dst.add(1);
    (funcs.release_temp_buffer)(res.cast(), dst.offset_from(res) as usize);
    res.cast()
}

// ---- output ------------------------------------------------------------------------------

/// Default `wine_dbg_vprintf`: the debugger, with no prefix.
unsafe extern "C" fn default_dbg_vprintf(format: *const c_char, args: va_list) -> c_int {
    vDbgPrintExWithPrefix(b"\0".as_ptr().cast(), !0, 0, format, args) as c_int
}

/// The 256-byte log prefix. Diverges from the C: the C summed `_snprintf` returns into `len`,
/// and those are -1 on truncation and can carry `len` past the buffer, so the next
/// `prefix + len` / `max_len - len` pointed outside it. Here every append is bounded and the
/// result is always NUL-terminated; output that fits is byte-identical.
struct Prefix {
    buf: [u8; 256],
    len: usize,
}

impl Prefix {
    fn new() -> Self {
        Prefix { buf: [0; 256], len: 0 }
    }
    fn bytes(&mut self, s: &[u8]) {
        let room = 255 - self.len;
        let n = core::cmp::min(room, s.len());
        self.buf[self.len..self.len + n].copy_from_slice(&s[..n]);
        self.len += n;
    }
    unsafe fn cstr(&mut self, s: *const c_char) {
        if s.is_null() {
            self.bytes(b"(null)"); // msvcrt's %s of NULL
        } else {
            self.bytes(cstr_bytes(s));
        }
    }
    fn hex4(&mut self, v: u32) {
        // "%04x": at least four digits.
        let mut digits = [0u8; 8];
        let mut n = 0;
        let mut x = v;
        loop {
            digits[n] = HEX[(x & 15) as usize];
            n += 1;
            x >>= 4;
            if x == 0 {
                break;
            }
        }
        while n < 4 {
            digits[n] = b'0';
            n += 1;
        }
        digits[..n].reverse();
        self.bytes(&digits[..n]);
    }
    fn dec(&mut self, v: c_int) {
        let mut digits = [0u8; 11];
        let mut n = 0;
        let neg = v < 0;
        let mut x = v.unsigned_abs();
        loop {
            digits[n] = b'0' + (x % 10) as u8;
            n += 1;
            x /= 10;
            if x == 0 {
                break;
            }
        }
        if neg {
            digits[n] = b'-';
            n += 1;
        }
        digits[..n].reverse();
        self.bytes(&digits[..n]);
    }
    fn ptr(&self) -> *const c_char {
        self.buf.as_ptr().cast()
    }
}

unsafe fn class_name(cls: c_int) -> Option<&'static [u8]> {
    usize::try_from(cls).ok().and_then(|i| debug_classes.get(i).copied())
}

/// Wine format: `[pid:]tid:class:channel:func `.
unsafe extern "C" fn winefmt_default_dbg_vlog(
    cls: c_int,
    channel: *mut __wine_debug_channel,
    _file: *const c_char,
    func: *const c_char,
    _line: c_int,
    format: *const c_char,
    args: va_list,
) -> c_int {
    let mut p = Prefix::new();
    if trace_on(core::ptr::addr_of_mut!(__wine_dbch_pid)) {
        p.hex4(GetCurrentProcessId());
        p.bytes(b":");
    }
    // Diverges from the C: it sent the thread id to the debugger on its own line
    // (`len += wine_dbg_printf("%04x:", tid)`) instead of into the prefix, where the pid
    // beside it goes and where Wine's own format puts it, and added that call's return value
    // to the prefix length. The thread id is part of the prefix.
    p.hex4(GetCurrentThreadId());
    p.bytes(b":");
    if let Some(c) = class_name(cls) {
        p.bytes(c);
        p.bytes(b":");
        p.bytes(chan_name(&*channel));
        p.bytes(b":");
        p.cstr(func);
        p.bytes(b" ");
    }
    vDbgPrintExWithPrefix(p.ptr(), !0, 0, format, args) as c_int
}

/// ReactOS format (the default): `[tid:]class:(file:line) ` or `[tid:]class:channel:func: `.
unsafe extern "C" fn rosfmt_default_dbg_vlog(
    cls: c_int,
    channel: *mut __wine_debug_channel,
    file: *const c_char,
    func: *const c_char,
    line: c_int,
    format: *const c_char,
    args: va_list,
) -> c_int {
    let mut p = Prefix::new();
    if trace_on(core::ptr::addr_of_mut!(__wine_dbch_tid)) {
        p.hex4(GetCurrentThreadId());
        p.bytes(b":");
    }
    if let Some(c) = class_name(cls) {
        p.bytes(c);
        p.bytes(b":");
    }
    if !file.is_null() && line != 0 {
        p.bytes(b"(");
        p.cstr(file);
        p.bytes(b":");
        p.dec(line);
        p.bytes(b") ");
    } else {
        p.bytes(chan_name(&*channel));
        p.bytes(b":");
        p.cstr(func);
        p.bytes(b": ");
    }
    vDbgPrintExWithPrefix(p.ptr(), !0, 0, format, args) as c_int
}

/// Extended format: `[pid:tid]:class:(file:line):channel:func `.
unsafe extern "C" fn extfmt_default_dbg_vlog(
    cls: c_int,
    channel: *mut __wine_debug_channel,
    file: *const c_char,
    func: *const c_char,
    line: c_int,
    format: *const c_char,
    args: va_list,
) -> c_int {
    let mut p = Prefix::new();
    let pid = trace_on(core::ptr::addr_of_mut!(__wine_dbch_pid));
    let tid = trace_on(core::ptr::addr_of_mut!(__wine_dbch_tid));
    if pid || tid {
        p.bytes(b"[");
        p.hex4(if pid { GetCurrentProcessId() } else { 0 });
        p.bytes(b":");
        p.hex4(if tid { GetCurrentThreadId() } else { 0 });
        p.bytes(b"]:");
    }
    if let Some(c) = class_name(cls) {
        p.bytes(c);
        p.bytes(b":");
    }
    if !file.is_null() && line != 0 {
        p.bytes(b"(");
        p.cstr(file);
        p.bytes(b":");
        p.dec(line);
        p.bytes(b"):");
    }
    p.bytes(chan_name(&*channel));
    p.bytes(b":");
    p.cstr(func);
    p.bytes(b" ");
    vDbgPrintExWithPrefix(p.ptr(), !0, 0, format, args) as c_int
}

// ---- wrappers to use the function pointers -----------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn wine_dbgstr_an(s: *const c_char, n: c_int) -> *const c_char {
    (funcs.dbgstr_an)(s, n)
}

#[no_mangle]
pub unsafe extern "C" fn wine_dbgstr_wn(s: *const WCHAR, n: c_int) -> *const c_char {
    (funcs.dbgstr_wn)(s, n)
}

#[no_mangle]
pub unsafe extern "C" fn __wine_dbg_set_functions(
    new_funcs: *const __wine_debug_functions,
    old_funcs: *mut __wine_debug_functions,
    size: usize,
) {
    let n = core::cmp::min(core::mem::size_of::<__wine_debug_functions>(), size);
    let cur = core::ptr::addr_of_mut!(funcs).cast::<u8>();
    if !old_funcs.is_null() {
        core::ptr::copy_nonoverlapping(cur, old_funcs.cast::<u8>(), n);
    }
    if !new_funcs.is_null() {
        core::ptr::copy_nonoverlapping(new_funcs.cast::<u8>(), cur, n);
    }
}
