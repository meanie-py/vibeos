use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----

#[no_mangle]
pub static mut CLSID_WbemLocator: GUID = _GUID {
    Data1: 0x4590f811 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1d3a as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IWbemLocator: GUID = _GUID {
    Data1: 0xdc12a687 as ::core::ffi::c_uint,
    Data2: 0x737f as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
unsafe extern "C" fn output_string_v(mut handle: HANDLE, mut msg: *const WCHAR, ap_list: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    let mut va_args: va_list;
    let mut len: ::core::ffi::c_int = 0;
    let mut count: DWORD = 0;
    let mut buffer: [WCHAR; 8192] = [0; 8192];

    va_args = *(ap_list as *mut va_list);
    len = vsnprintfW(buffer.as_mut_ptr(), ARRAY_SIZE!(buffer) as usize, msg, va_args);

    if WriteConsoleW(
        handle,
        buffer.as_mut_ptr() as *const ::core::ffi::c_void,
        len as DWORD,
        core::ptr::addr_of_mut!(count),
        core::ptr::null_mut(),
    ) == 0
    {
        WriteFile(
            handle,
            buffer.as_mut_ptr() as LPCVOID,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
            core::ptr::addr_of_mut!(count),
            core::ptr::null_mut(),
        );
    }

    return count as ::core::ffi::c_int;
}

// ---- wmic at Wine 11.23 (5a8bb41c ca629dec 2b3bc201 c00da2e5 bc52693f cd780fe6 a293b2f2
// 6e2b81a0 db33fc3c d83ab365 936abbb6 0df23e28 c0320831), ported over the WineStaging-4.0
// translation it replaces: interactive mode, property lists across arguments, /value, /?.

use core::sync::atomic::{AtomicBool, Ordering};

/// A NUL-terminated UTF-16 copy of an ASCII literal, built at compile time.
macro_rules! wz {
    ($s:literal) => {{
        const S: &[u8] = concat!($s, "\0").as_bytes();
        const N: usize = S.len();
        const W: [u16; N] = {
            let mut w = [0u16; N];
            let mut i = 0;
            while i < N {
                w[i] = S[i] as u16;
                i += 1;
            }
            w
        };
        &W
    }};
}

/// Wine's MAX_STRING: one interactive line, NUL included (renamed: doskey's MAX_STRING is 2000).
const MAX_LINE_CHARS: usize = 4096;
const FILE_TYPE_DISK: DWORD = 1;
const STD_INPUT_HANDLE_: DWORD = -10i32 as DWORD;
const CP_ACP_: u32 = 0;
// wmic.h at 11.23 renamed 101 and added 105/106; types_*.rs predate it
const STRING_COMMAND_NOT_SUPPORTED: i32 = 101;
const STRING_USAGE: i32 = 105;
const STRING_HELP: i32 = 106;

static ALIAS_MAP: [(&[u16], &[u16]); 14] = [
    (wz!("baseboard"), wz!("Win32_BaseBoard")),
    (wz!("bios"), wz!("Win32_BIOS")),
    (wz!("computersystem"), wz!("Win32_ComputerSystem")),
    (wz!("cpu"), wz!("Win32_Processor")),
    (wz!("csproduct"), wz!("Win32_ComputerSystemProduct")),
    (wz!("diskdrive"), wz!("Win32_DiskDrive")),
    (wz!("logicaldisk"), wz!("Win32_LogicalDisk")),
    (wz!("memorychip"), wz!("Win32_PhysicalMemory")),
    (wz!("nic"), wz!("Win32_NetworkAdapter")),
    (wz!("nicconfig"), wz!("Win32_NetworkAdapterConfiguration")),
    (wz!("os"), wz!("Win32_OperatingSystem")),
    (wz!("process"), wz!("Win32_Process")),
    (wz!("qfe"), wz!("Win32_QuickFixEngineering")),
    (wz!("systemenclosure"), wz!("Win32_SystemEnclosure")),
];

/// ASCII case-insensitive equality of `a` (no NUL) with the NUL-terminated literal `lit`.
fn eq_ci(a: &[u16], lit: &[u16]) -> bool {
    let lit = &lit[..lit.len() - 1];
    a.len() == lit.len()
        && a.iter().zip(lit).all(|(&x, &y)| {
            let l = |c: u16| if (b'A' as u16..=b'Z' as u16).contains(&c) { c + 32 } else { c };
            l(x) == l(y)
        })
}

fn find_class(alias: &[u16]) -> Option<&'static [u16]> {
    ALIAS_MAP.iter().find(|(a, _)| eq_ci(alias, a)).map(|(_, c)| *c)
}

/// Wine's strip_spaces on `s` (the string without its NUL): trailing spaces become NULs;
/// returns the index of the first non-space.
fn strip_spaces(s: &mut [u16]) -> usize {
    let mut end = s.len();
    while end > 0 && s[end - 1] == b' ' as u16 {
        end -= 1;
        s[end] = 0;
    }
    s[..end].iter().position(|&c| c != b' ' as u16).unwrap_or(end)
}

/// The NUL-terminated wide string at `p` as a mutable slice (without the NUL).
macro_rules! wslice_mut {
    ($p:expr) => {{
        let p: *mut WCHAR = $p;
        core::slice::from_raw_parts_mut(p, wcslen(p))
    }};
}

// IWbemServices::GetObject and IWbemClassObject::BeginEnumeration/Next, which the
// prelude's widl wrappers lack; macros so the unsafe surface does not grow.
macro_rules! services_get_object {
    ($this:expr, $path:expr, $obj:expr) => {
        ((*(*$this).lpVtbl).GetObject.unwrap_unchecked())($this, $path, 0, core::ptr::null_mut(), $obj, core::ptr::null_mut())
    };
}
macro_rules! object_begin_enumeration {
    ($this:expr, $flags:expr) => {
        ((*(*$this).lpVtbl).BeginEnumeration.unwrap_unchecked())($this, $flags as LONG)
    };
}
macro_rules! object_next {
    ($this:expr, $name:expr, $v:expr) => {
        ((*(*$this).lpVtbl).Next.unwrap_unchecked())($this, 0, $name, $v, core::ptr::null_mut(), core::ptr::null_mut())
    };
}

static BOM_WRITTEN: AtomicBool = AtomicBool::new(false);

/// Wine 11.23 writes through the CRT: to a console as UTF-16; stdout redirected to a file
/// as UTF-16 text after one BOM (`_O_U16TEXT`); anything else (a pipe, stderr to a file)
/// in the ANSI code page. Files and pipes are text mode, so "\n" goes out as "\r\n".
unsafe fn write_out(to_stderr: bool, s: &[u16]) {
    let h = GetStdHandle(if to_stderr { STD_ERROR_HANDLE } else { STD_OUTPUT_HANDLE });
    let mut mode: DWORD = 0;
    let mut written: DWORD = 0;
    if GetConsoleMode(h, &mut mode) != 0 {
        WriteConsoleW(h, s.as_ptr() as *const c_void, s.len() as DWORD, &mut written, core::ptr::null_mut());
        return;
    }
    let utf16 = !to_stderr && GetFileType(h) == FILE_TYPE_DISK;
    if utf16 && !BOM_WRITTEN.swap(true, Ordering::Relaxed) {
        let bom = [0xFEFFu16];
        WriteFile(h, bom.as_ptr() as LPCVOID, 2, &mut written, core::ptr::null_mut());
    }
    let mut chunk = [0u16; 512];
    let mut n = 0usize;
    let mut i = 0usize;
    while i <= s.len() {
        let done = i == s.len();
        if !done {
            if s[i] == b'\n' as u16 {
                chunk[n] = b'\r' as u16;
                n += 1;
            }
            chunk[n] = s[i];
            n += 1;
        }
        // flush when full or finished, never between the halves of a surrogate pair
        if n > 0 && (done || (n >= chunk.len() - 2 && !(0xD800..0xDC00).contains(&chunk[n - 1]))) {
            if utf16 {
                WriteFile(h, chunk.as_ptr() as LPCVOID, (n * 2) as DWORD, &mut written, core::ptr::null_mut());
            } else {
                let mut bytes = [0u8; 512 * 4];
                let len = WideCharToMultiByte(CP_ACP_, 0, chunk.as_ptr(), n as i32, bytes.as_mut_ptr() as *mut i8, bytes.len() as i32, core::ptr::null(), core::ptr::null_mut());
                WriteFile(h, bytes.as_ptr() as LPCVOID, len.max(0) as DWORD, &mut written, core::ptr::null_mut());
            }
            n = 0;
        }
        i += 1;
    }
}

/// `%-*s`: `str`, padded with spaces to `width`.
macro_rules! output_text {
    ($str:expr, $width:expr) => {{
        let s: &[u16] = $str;
        write_out(false, s);
        let spaces = [b' ' as u16; 64];
        let mut pad = ($width as usize).saturating_sub(s.len());
        while pad > 0 {
            let k = pad.min(spaces.len());
            write_out(false, &spaces[..k]);
            pad -= k;
        }
    }};
}

macro_rules! output_newline {
    () => {
        write_out(false, &[b'\n' as u16])
    };
}


unsafe extern "C" fn output_error(msg: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut buffer: [WCHAR; 8192] = [0; 8192];
    let len = LoadStringW(
        GetModuleHandleW(core::ptr::null_mut::<WCHAR>()) as HINSTANCE,
        msg as UINT,
        buffer.as_mut_ptr(),
        buffer.len() as ::core::ffi::c_int,
    );
    let len = (len.max(0) as usize).min(buffer.len());
    write_out(true, &buffer[..len]);
    len as ::core::ffi::c_int
}

/// Wine's convert_to_bstr: the variant as a BSTR for display, string arrays as
/// `{"a", "b"}`; VT_I4 shows unsigned (6e2b81a0).
unsafe fn convert_to_bstr(v: *mut VARIANT) {
    let mut out: BSTR = core::ptr::null_mut();
    if (*v).n1.n2.vt == VARENUM_VT_I4 as VARTYPE {
        (*v).n1.n2.vt = VARENUM_VT_UI4 as VARTYPE;
    }
    if VariantChangeType(v, v, 0, VARENUM_VT_BSTR as _) >= 0 {
        return;
    }
    let vt = (*v).n1.n2.vt;
    if vt == (VARENUM_VT_ARRAY | VARENUM_VT_BSTR) as VARTYPE {
        let sa = (*v).n1.n2.n3.parray;
        let mut strings: *mut BSTR = core::ptr::null_mut();
        if SafeArrayAccessData(sa, &mut strings as *mut *mut BSTR as *mut *mut c_void) < 0 {
            WINE_ERR!(b"Could not access array.\n\0".as_ptr() as *const i8);
        } else {
            let count = (*sa).rgsabound[0].cElements as usize;
            // a NULL BSTR element reads as "" (Wine's wcslen would fault on it)
            let item = |i: usize| -> &[u16] {
                let p = *strings.add(i);
                if p.is_null() { &[] } else { core::slice::from_raw_parts(p, wcslen(p)) }
            };
            let mut len = 2 + count * 2;
            for i in 0..count {
                len += item(i).len();
            }
            if count > 0 {
                len += 2 * (count - 1);
            }
            out = SysAllocStringLen(core::ptr::null(), len as UINT);
            if !out.is_null() {
                let dst = core::slice::from_raw_parts_mut(out, len + 1);
                let mut n = 0;
                dst[n] = b'{' as u16;
                n += 1;
                for i in 0..count {
                    if i > 0 {
                        dst[n] = b',' as u16;
                        dst[n + 1] = b' ' as u16;
                        n += 2;
                    }
                    dst[n] = b'"' as u16;
                    n += 1;
                    let s = item(i);
                    dst[n..n + s.len()].copy_from_slice(s);
                    n += s.len();
                    dst[n] = b'"' as u16;
                    n += 1;
                }
                dst[n] = b'}' as u16;
                dst[n + 1] = 0;
            }
            SafeArrayUnaccessData(sa);
        }
    }
    VariantClear(v);
    (*v).n1.n2.vt = VARENUM_VT_BSTR as VARTYPE;
    (*v).n1.n2.n3.bstrVal = if out.is_null() { SysAllocString(wz!("").as_ptr()) } else { out };
    if vt != VARENUM_VT_NULL as VARTYPE && vt != VARENUM_VT_EMPTY as VARTYPE && out.is_null() {
        WINE_FIXME!(b"Could not convert variant, vt %u.\n\0".as_ptr() as *const i8, vt as u32);
    }
}

/// Wine's output_values (`/value`: Name=Value lines) and output_table (a padded column
/// per property), over the query's result.
unsafe fn output_results(result: *mut IEnumWbemClassObject, values: bool) {
    let mut count: ULONG = 0;
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
    let mut name: BSTR = core::ptr::null_mut();
    let mut v: VARIANT = core::mem::zeroed();
    let bstr = |b: BSTR| -> &[u16] { if b.is_null() { &[] } else { core::slice::from_raw_parts(b, wcslen(b)) } };

    if values {
        IEnumWbemClassObject_Reset(result);
        loop {
            IEnumWbemClassObject_Next(result, WBEM_INFINITE as LONG, 1, &mut obj, &mut count);
            if count == 0 {
                break;
            }
            object_begin_enumeration!(obj, tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_NONSYSTEM_ONLY);
            while object_next!(obj, &mut name, &mut v) == S_OK {
                write_out(false, bstr(name));
                SysFreeString(name);
                write_out(false, &[b'=' as u16]);
                convert_to_bstr(&mut v);
                write_out(false, bstr(V_BSTR!(&raw mut v)));
                VariantClear(&mut v);
                output_newline!();
            }
            output_newline!();
            IWbemClassObject_Release(obj);
        }
        return;
    }

    /* get column width */
    let mut width: ULONG = 0;
    loop {
        IEnumWbemClassObject_Next(result, WBEM_INFINITE as LONG, 1, &mut obj, &mut count);
        if count == 0 {
            break;
        }
        object_begin_enumeration!(obj, tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_NONSYSTEM_ONLY);
        while object_next!(obj, &mut name, &mut v) == S_OK {
            convert_to_bstr(&mut v);
            width = width.max(bstr(V_BSTR!(&raw mut v)).len() as ULONG);
            VariantClear(&mut v);
            SysFreeString(name);
        }
        IWbemClassObject_Release(obj);
    }
    width += 2;

    /* header */
    IEnumWbemClassObject_Reset(result);
    IEnumWbemClassObject_Next(result, WBEM_INFINITE as LONG, 1, &mut obj, &mut count);
    if count != 0 {
        object_begin_enumeration!(obj, tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_NONSYSTEM_ONLY);
        while object_next!(obj, &mut name, core::ptr::null_mut()) == S_OK {
            output_text!(bstr(name), width);
            SysFreeString(name);
        }
        output_newline!();
        IWbemClassObject_Release(obj);
    }

    /* values */
    IEnumWbemClassObject_Reset(result);
    loop {
        IEnumWbemClassObject_Next(result, WBEM_INFINITE as LONG, 1, &mut obj, &mut count);
        if count == 0 {
            break;
        }
        object_begin_enumeration!(obj, tag_WBEM_CONDITION_FLAG_TYPE_WBEM_FLAG_NONSYSTEM_ONLY);
        while object_next!(obj, core::ptr::null_mut(), &mut v) == S_OK {
            convert_to_bstr(&mut v);
            output_text!(bstr(V_BSTR!(&raw mut v)), width);
            VariantClear(&mut v);
        }
        output_newline!();
        IWbemClassObject_Release(obj);
    }
}

/// Wine's process_property_list: every comma-separated property in `args`, validated
/// against `obj` and joined with ','. Wine sized the list from the arguments' lengths
/// alone, one short per argument boundary for its added commas; this sizes it with them.
unsafe fn process_property_list(obj: *mut IWbemClassObject, args: &[*mut WCHAR], ret: *mut *mut WCHAR) -> HRESULT {
    let mut len = 0usize;
    for &a in args {
        len += wcslen(a);
    }
    let cap = len + args.len() + 1;
    let stripped = malloc(cap * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if stripped.is_null() {
        return 0x8007000Eu32 as HRESULT; // E_OUTOFMEMORY
    }
    *stripped = 0;
    let mut used = 0usize;
    // append_property (Wine bc52693f)
    let mut append = |prop: *const WCHAR| -> HRESULT {
        let hr = IWbemClassObject_Get(obj, prop, 0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut());
        if hr < 0 {
            return hr;
        }
        let plen = wcslen(prop);
        let out = core::slice::from_raw_parts_mut(stripped, cap);
        if used > 0 {
            out[used] = b',' as u16;
            used += 1;
        }
        out[used..used + plen].copy_from_slice(core::slice::from_raw_parts(prop, plen));
        used += plen;
        out[used] = 0;
        S_OK
    };

    for &a in args {
        let n = wcslen(a);
        let buf = malloc((n + 1) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if buf.is_null() {
            free(stripped as *mut c_void);
            return 0x8007000Eu32 as HRESULT; // E_OUTOFMEMORY
        }
        let s = core::slice::from_raw_parts_mut(buf, n + 1);
        s[..n].copy_from_slice(core::slice::from_raw_parts(a, n));
        s[n] = 0;
        let mut hr = S_OK;
        if s[..n].iter().all(|&c| c == b',' as u16) {
            // wcstok_s found no token: the whole argument, stripped, is the property
            let start = strip_spaces(&mut s[..n]);
            hr = append(buf.add(start));
        } else {
            // wcstok_s(",") tokens: empty ones skipped
            for c in s[..n].iter_mut() {
                if *c == b',' as u16 {
                    *c = 0;
                }
            }
            let mut i = 0;
            while i < n && hr >= 0 {
                if s[i] == 0 {
                    i += 1;
                    continue;
                }
                let end = i + s[i..n].iter().position(|&c| c == 0).unwrap_or(n - i);
                let start = strip_spaces(&mut s[i..end]);
                hr = append(buf.add(i + start));
                i = end;
            }
        }
        free(buf as *mut c_void);
        if hr < 0 {
            free(stripped as *mut c_void);
            return hr;
        }
    }
    *ret = stripped;
    S_OK
}

/// Wine 11.23's query_prop: `SELECT <props> FROM <class>`, as a table or (`/value`)
/// as Name=Value lines. `values` is per call: Wine kept it in a global that stayed set
/// for every later command of an interactive session.
unsafe fn query_prop(class: *const WCHAR, args: &[*mut WCHAR], values: bool) -> ::core::ffi::c_int {
    let mut hr: HRESULT;
    let mut locator: *mut IWbemLocator = core::ptr::null_mut();
    let mut services: *mut IWbemServices = core::ptr::null_mut();
    let mut result: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let flags: LONG = WBEM_FLAG_RETURN_IMMEDIATELY as LONG;
    let mut path: BSTR = core::ptr::null_mut();
    let mut wql: BSTR = core::ptr::null_mut();
    let mut query: BSTR = core::ptr::null_mut();
    let mut proplist: *mut WCHAR = core::ptr::null_mut();
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
    let mut ret: ::core::ffi::c_int = -1;

    WINE_TRACE!(b"%s\n\0".as_ptr() as *const i8, debugstr_w(class));

    CoInitialize(core::ptr::null_mut());
    CoInitializeSecurity(
        core::ptr::null_mut(),
        -1,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        RPC_C_AUTHN_LEVEL_DEFAULT as DWORD,
        RPC_C_IMP_LEVEL_IMPERSONATE as DWORD,
        core::ptr::null_mut(),
        EOAC_NONE as DWORD,
        core::ptr::null_mut(),
    );

    'done: {
        hr = CoCreateInstance(
            &raw const CLSID_WbemLocator,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER as DWORD,
            &raw const IID_IWbemLocator,
            &raw mut locator as *mut LPVOID,
        );
        if hr != S_OK {
            break 'done;
        }
        path = SysAllocString(wz!("ROOT\\CIMV2").as_ptr());
        if path.is_null() {
            break 'done;
        }
        hr = IWbemLocator_ConnectServer(
            locator,
            path,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &mut services,
        );
        if hr != S_OK {
            break 'done;
        }

        let str = SysAllocString(class);
        if str.is_null() {
            break 'done;
        }
        hr = services_get_object!(services, str, &mut obj);
        SysFreeString(str);
        if hr != S_OK {
            WINE_WARN!(b"Unrecognized class %s.\n\0".as_ptr() as *const i8, debugstr_w(class));
            break 'done;
        }

        /* Check that this class supports all requested properties. */
        hr = process_property_list(obj, args, &mut proplist);
        IWbemClassObject_Release(obj);
        if hr < 0 {
            output_error(STRING_INVALID_QUERY as i32);
            break 'done;
        }

        // "SELECT <proplist> FROM <class>"
        let parts: [&[u16]; 4] = [
            &wz!("SELECT ")[..7],
            core::slice::from_raw_parts(proplist, wcslen(proplist)),
            &wz!(" FROM ")[..6],
            core::slice::from_raw_parts(class, wcslen(class)),
        ];
        let len: usize = parts.iter().map(|p| p.len()).sum();
        query = SysAllocStringLen(core::ptr::null(), len as UINT);
        if query.is_null() {
            break 'done;
        }
        let q = core::slice::from_raw_parts_mut(query, len + 1);
        let mut n = 0;
        for p in parts {
            q[n..n + p.len()].copy_from_slice(p);
            n += p.len();
        }
        q[n] = 0;

        wql = SysAllocString(wz!("WQL").as_ptr());
        if wql.is_null() {
            break 'done;
        }
        hr = IWbemServices_ExecQuery(services, wql, query, flags, core::ptr::null_mut(), &mut result);
        if hr != S_OK {
            break 'done;
        }

        output_results(result, values);
        ret = 0;
    }

    if !result.is_null() {
        IEnumWbemClassObject_Release(result);
    }
    if !services.is_null() {
        IWbemServices_Release(services);
    }
    if !locator.is_null() {
        IWbemLocator_Release(locator);
    }
    SysFreeString(path);
    SysFreeString(query);
    SysFreeString(wql);
    free(proplist as *mut c_void);
    CoUninitialize();
    ret
}

/// Wine 11.23's process_args over one command's arguments (no program name).
unsafe fn process_args(args: &[*mut WCHAR]) -> ::core::ffi::c_int {
    let arg = |i: usize| -> &[u16] { core::slice::from_raw_parts(args[i], wcslen(args[i])) };
    let class: *const WCHAR;
    let mut i: usize;

    'not_supported: {
        if args.is_empty() {
            break 'not_supported;
        }
        if arg(0) == &wz!("/?")[..2] {
            output_error(STRING_HELP);
            return 0;
        }
        for k in 0..args.len() {
            let a = arg(k);
            if a.first() == Some(&(b'/' as u16)) && !eq_ci(&a[1..], wz!("value")) {
                WINE_FIXME!(b"switch %s not supported\n\0".as_ptr() as *const i8, debugstr_w(args[k]));
                break 'not_supported;
            }
        }
        if eq_ci(arg(0), wz!("quit")) || eq_ci(arg(0), wz!("exit")) {
            return 0;
        }
        if eq_ci(arg(0), wz!("class")) || eq_ci(arg(0), wz!("context")) {
            WINE_FIXME!(b"command %s not supported\n\0".as_ptr() as *const i8, debugstr_w(args[0]));
            break 'not_supported;
        }

        let mut class_buf = [0u16; 64];
        if eq_ci(arg(0), wz!("path")) {
            if args.len() < 2 {
                output_error(STRING_INVALID_PATH as i32);
                return 1;
            }
            class = args[1];
            i = 2;
        } else {
            match find_class(arg(0)) {
                Some(c) => {
                    class_buf[..c.len()].copy_from_slice(c);
                    class = class_buf.as_ptr();
                }
                None => {
                    output_error(STRING_ALIAS_NOT_FOUND as i32);
                    return 1;
                }
            }
            i = 1;
        }

        // Wine compared argv[argc] (NULL) here for "wmic bios"; that is not supported
        if i >= args.len() {
            break 'not_supported;
        }
        if eq_ci(arg(i), wz!("get")) {
            i += 1;
            for j in i..args.len() {
                if eq_ci(arg(j), wz!("/value")) {
                    // Wine c0320831: /value is taken as the last argument
                    return query_prop(class, &args[i..args.len() - 1], true);
                }
            }
            return query_prop(class, &args[i..], false);
        }
    }

    output_error(STRING_COMMAND_NOT_SUPPORTED);
    1
}

#[no_mangle]
pub unsafe extern "C" fn wmain(argc: c_int, argv: *mut *mut WCHAR) -> c_int {
    if argc != 1 {
        let args = core::slice::from_raw_parts(argv.add(1), (argc.max(1) - 1) as usize);
        return process_args(args);
    }

    // Interactive mode (Wine 5a8bb41c): one command per line until EOF, exit or quit.
    let prompt = &wz!("wmic:root\\cli>")[..14];
    let stdin = GetStdHandle(STD_INPUT_HANDLE_);
    let mut mode: DWORD = 0;
    let console = GetConsoleMode(stdin, &mut mode) != 0;
    let mut cmd = [0u16; MAX_LINE_CHARS];
    let mut ret = 0;

    write_out(false, prompt);
    loop {
        // fgetws: one line, at most MAX_LINE_CHARS - 1 characters
        let mut len = 0usize;
        if console {
            let mut read: DWORD = 0;
            if ReadConsoleW(stdin, cmd.as_mut_ptr() as *mut c_void, (MAX_LINE_CHARS - 1) as DWORD, &mut read, core::ptr::null_mut()) == 0 || read == 0 {
                break;
            }
            len = read as usize;
        } else {
            let mut bytes = [0u8; MAX_LINE_CHARS];
            let mut nbytes = 0usize;
            loop {
                let mut got: DWORD = 0;
                if ReadFile(stdin, bytes.as_mut_ptr().add(nbytes) as *mut c_void, 1, &mut got, core::ptr::null_mut()) == 0 || got == 0 {
                    break;
                }
                nbytes += 1;
                if bytes[nbytes - 1] == b'\n' || nbytes == MAX_LINE_CHARS - 1 {
                    break;
                }
            }
            if nbytes == 0 {
                break;
            }
            len = MultiByteToWideChar(CP_ACP_, 0, bytes.as_ptr() as *const i8, nbytes as i32, cmd.as_mut_ptr(), (MAX_LINE_CHARS - 1) as i32).max(0) as usize;
        }
        // Wine dropped the last character as the '\n'; drop only an actual line ending
        while len > 0 && (cmd[len - 1] == b'\n' as u16 || cmd[len - 1] == b'\r' as u16) {
            len -= 1;
        }
        cmd[len] = 0;
        let start = strip_spaces(&mut cmd[..len]);
        let stripped = cmd.as_mut_ptr().add(start);
        let line = wslice_mut!(stripped);

        WINE_TRACE!(b"command: %s\n\0".as_ptr() as *const i8, debugstr_w(stripped));
        if eq_ci(line, wz!("exit")) || eq_ci(line, wz!("quit")) {
            return 0;
        }
        if line.is_empty() {
            output_error(STRING_USAGE);
        } else {
            let mut new_argc: c_int = 0;
            let new_argv = CommandLineToArgvW(stripped, &mut new_argc);
            if new_argv.is_null() {
                return 1;
            }
            ret = process_args(core::slice::from_raw_parts(new_argv, new_argc.max(0) as usize));
            LocalFree(new_argv as *mut c_void);
            output_newline!();
        }
        write_out(false, prompt);
    }
    ret
}
