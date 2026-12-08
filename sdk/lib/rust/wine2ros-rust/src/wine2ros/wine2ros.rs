use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const DEBUGSTR_HEX: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"0123456789ABCDEF\0")
};

pub const DEBUGSTR_QUOTE_TAIL_LEN: usize = 8;

pub const DEBUGSTR_NUM_BUFFS: usize = 5;

pub const DEBUGSTR_BUFF_SIZE: usize = MAX_PATH as usize;
#[no_mangle]
pub unsafe extern "C" fn IntIsDebugChannelEnabled(channel: PCSTR) -> BOOL {
    let mut szValue: [CHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut pch0: PCHAR = core::ptr::null_mut::<CHAR>();
    let mut pch1: PCHAR = core::ptr::null_mut::<CHAR>();
    let mut ret: BOOL = 0;
    let mut error: DWORD = 0;

    error = GetLastError();
    ret = GetEnvironmentVariableA(
        b"DEBUGCHANNEL\0".as_ptr() as LPCSTR,
        &raw mut szValue as LPSTR,
        _countof!(szValue) as DWORD,
    ) as BOOL;
    SetLastError(error);

    if ret == 0 {
        return FALSE as BOOL;
    }

    pch0 = &raw mut szValue as *mut CHAR as PCHAR;
    loop {
        pch1 = strchr(pch0 as *const i8, ',' as i32) as PCHAR;
        if !pch1.is_null() {
            *pch1 = ANSI_NULL;
        }
        if _stricmp(pch0 as *const i8, channel as *const i8) == 0 {
            return TRUE as BOOL;
        }
        if pch1.is_null() {
            return FALSE as BOOL;
        }
        pch0 = pch1.offset(1 as isize);
    }
}

unsafe extern "C" fn debugstr_quote_a(
    mut pszBuf: PSTR,
    mut cchBuf: SIZE_T,
    mut pszSrc: PCSTR,
) -> PSTR {
    let mut pch: PCH = pszBuf as PCH;
    let mut pchSrc: PCCH = pszSrc as PCCH;
    if pszSrc.is_null() {
        return b"(null)\0" as *const u8 as *const ::core::ffi::c_char as PSTR;
    }
    if (pszSrc as ULONG_PTR >> 16) == 0 {
        snprintf(
            pszBuf as *mut ::core::ffi::c_char,
            cchBuf as usize,
            b"%p\0" as *const u8 as *const ::core::ffi::c_char,
            pszSrc,
        );
        return pszBuf;
    }
    let fresh15 = pch;
    pch = pch.offset(1);
    *fresh15 = '"' as i32 as CHAR;
    cchBuf = cchBuf.wrapping_sub(1);
    while cchBuf > DEBUGSTR_QUOTE_TAIL_LEN as SIZE_T {
        match *pchSrc as ::core::ffi::c_int {
            39 | 34 | 92 | 9 | 13 | 10 => {
                let fresh16 = pch;
                pch = pch.offset(1);
                *fresh16 = '\\' as i32 as CHAR;
                if *pchSrc as ::core::ffi::c_int == '\t' as i32 {
                    let fresh17 = pch;
                    pch = pch.offset(1);
                    *fresh17 = 't' as i32 as CHAR;
                } else if *pchSrc as ::core::ffi::c_int == '\r' as i32 {
                    let fresh18 = pch;
                    pch = pch.offset(1);
                    *fresh18 = 'r' as i32 as CHAR;
                } else if *pchSrc as ::core::ffi::c_int == '\n' as i32 {
                    let fresh19 = pch;
                    pch = pch.offset(1);
                    *fresh19 = 'n' as i32 as CHAR;
                } else {
                    let fresh20 = pch;
                    pch = pch.offset(1);
                    *fresh20 = *pchSrc;
                }
                cchBuf = cchBuf.wrapping_sub(2 as SIZE_T);
            }
            _ => {
                if *pchSrc as ::core::ffi::c_int >= ' ' as i32 {
                    let fresh21 = pch;
                    pch = pch.offset(1);
                    *fresh21 = *pchSrc;
                    cchBuf = cchBuf.wrapping_sub(1);
                } else {
                    let fresh22 = pch;
                    pch = pch.offset(1);
                    *fresh22 = '\\' as i32 as CHAR;
                    let fresh23 = pch;
                    pch = pch.offset(1);
                    *fresh23 = 'x' as i32 as CHAR;
                    let fresh24 = pch;
                    pch = pch.offset(1);
                    *fresh24 = DEBUGSTR_HEX[(*pchSrc as ::core::ffi::c_int
                        >> 4
                        & 0xF)
                        as usize] as CHAR;
                    let fresh25 = pch;
                    pch = pch.offset(1);
                    *fresh25 = DEBUGSTR_HEX
                        [(*pchSrc as ::core::ffi::c_int & 0xF) as usize]
                        as CHAR;
                    cchBuf = cchBuf.wrapping_sub(4 as SIZE_T);
                }
            }
        }
        pchSrc = pchSrc.offset(1);
    }
    if cchBuf <= DEBUGSTR_QUOTE_TAIL_LEN as SIZE_T {
        let fresh26 = pch;
        pch = pch.offset(1);
        *fresh26 = '.' as i32 as CHAR;
        let fresh27 = pch;
        pch = pch.offset(1);
        *fresh27 = '.' as i32 as CHAR;
        let fresh28 = pch;
        pch = pch.offset(1);
        *fresh28 = '.' as i32 as CHAR;
    }
    let fresh29 = pch;
    pch = pch.offset(1);
    *fresh29 = '"' as i32 as CHAR;
    *pch = ANSI_NULL;
    return pszBuf;
}

unsafe extern "C" fn debugstr_quote_w(
    mut pszBuf: PSTR,
    mut cchBuf: SIZE_T,
    mut pszSrc: PCWSTR,
) -> PSTR {
    let mut pch: PCH = pszBuf as PCH;
    let mut pchSrc: PCWCH = pszSrc as PCWCH;
    if pszSrc.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char as PSTR;
    }
    if (pszSrc as ULONG_PTR >> 16) == 0 {
        snprintf(
            pszBuf as *mut ::core::ffi::c_char,
            cchBuf as size_t,
            b"%p\0".as_ptr() as *const ::core::ffi::c_char,
            pszSrc,
        );
        return pszBuf;
    }
    let fresh30 = pch;
    pch = pch.offset(1);
    *fresh30 = b'"' as CHAR;
    cchBuf = cchBuf.wrapping_sub(1);
    while cchBuf > DEBUGSTR_QUOTE_TAIL_LEN as SIZE_T {
        match *pchSrc {
            0x0027u16
            | 0x0022u16
            | 0x005Cu16
            | 0x0009u16
            | 0x000Du16
            | 0x000Au16 => {
                let fresh31 = pch;
                pch = pch.offset(1);
                *fresh31 = b'\\' as CHAR;
                if *pchSrc == 0x0009u16 {
                    let fresh32 = pch;
                    pch = pch.offset(1);
                    *fresh32 = b't' as CHAR;
                } else if *pchSrc == 0x000Du16 {
                    let fresh33 = pch;
                    pch = pch.offset(1);
                    *fresh33 = b'r' as CHAR;
                } else if *pchSrc == 0x000Au16 {
                    let fresh34 = pch;
                    pch = pch.offset(1);
                    *fresh34 = b'n' as CHAR;
                } else {
                    let fresh35 = pch;
                    pch = pch.offset(1);
                    *fresh35 = *pchSrc as CHAR;
                }
                cchBuf = cchBuf.wrapping_sub(2 as SIZE_T);
            }
            _ => {
                if *pchSrc >= 0x0020u16 && *pchSrc < 0x100 as u16 {
                    let fresh36 = pch;
                    pch = pch.offset(1);
                    *fresh36 = *pchSrc as CHAR;
                    cchBuf = cchBuf.wrapping_sub(1);
                } else {
                    let fresh37 = pch;
                    pch = pch.offset(1);
                    *fresh37 = b'\\' as CHAR;
                    let fresh38 = pch;
                    pch = pch.offset(1);
                    *fresh38 = b'x' as CHAR;
                    let fresh39 = pch;
                    pch = pch.offset(1);
                    *fresh39 = DEBUGSTR_HEX
                        [((*pchSrc as ::core::ffi::c_int >> 12)
                            & 0xF) as usize] as CHAR;
                    let fresh40 = pch;
                    pch = pch.offset(1);
                    *fresh40 = DEBUGSTR_HEX
                        [((*pchSrc as ::core::ffi::c_int >> 8)
                            & 0xF) as usize] as CHAR;
                    let fresh41 = pch;
                    pch = pch.offset(1);
                    *fresh41 = DEBUGSTR_HEX
                        [((*pchSrc as ::core::ffi::c_int >> 4)
                            & 0xF) as usize] as CHAR;
                    let fresh42 = pch;
                    pch = pch.offset(1);
                    *fresh42 = DEBUGSTR_HEX
                        [((*pchSrc as ::core::ffi::c_int) & 0xF) as usize]
                        as CHAR;
                    cchBuf = cchBuf.wrapping_sub(6 as SIZE_T);
                }
            }
        }
        pchSrc = pchSrc.offset(1);
    }
    if cchBuf <= DEBUGSTR_QUOTE_TAIL_LEN as SIZE_T {
        let fresh43 = pch;
        pch = pch.offset(1);
        *fresh43 = b'.' as CHAR;
        let fresh44 = pch;
        pch = pch.offset(1);
        *fresh44 = b'.' as CHAR;
        let fresh45 = pch;
        pch = pch.offset(1);
        *fresh45 = b'.' as CHAR;
    }
    let fresh46 = pch;
    pch = pch.offset(1);
    *fresh46 = b'"' as CHAR;
    *pch = ANSI_NULL as CHAR;
    return pszBuf;
}

unsafe extern "C" fn debugstr_next_buff() -> LPSTR {
    static mut s_bufs: [[CHAR; DEBUGSTR_BUFF_SIZE]; DEBUGSTR_NUM_BUFFS] = [[0; DEBUGSTR_BUFF_SIZE]; DEBUGSTR_NUM_BUFFS];
    static mut s_index: SIZE_T = 0;
    let mut ptr: PCHAR = (core::ptr::addr_of_mut!(s_bufs) as *mut [CHAR; DEBUGSTR_BUFF_SIZE])
        .offset(s_index as isize) as PCHAR;
    s_index = (s_index + 1) % (_countof!(s_bufs) as SIZE_T);
    return ptr as LPSTR;
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_a(pszA: PCSTR) -> PCSTR {
    return debugstr_quote_a(debugstr_next_buff() as PSTR, DEBUGSTR_BUFF_SIZE as SIZE_T, pszA) as PCSTR;
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_w(mut pszW: PCWSTR) -> PCSTR {
    return debugstr_quote_w(
        debugstr_next_buff() as PSTR,
        DEBUGSTR_BUFF_SIZE as SIZE_T,
        pszW,
    ) as PCSTR;
}
#[no_mangle]
pub unsafe extern "C" fn debugstr_guid(id: *const GUID) -> PCSTR {
    let mut ptr: PCHAR = ::core::ptr::null_mut::<CHAR>();
    if id.is_null() {
        return b"(null)\0" as *const u8 as PCSTR;
    }
    ptr = debugstr_next_buff() as PCHAR;
    if ((id as ULONG_PTR) >> 16) == 0 {
        snprintf(
            ptr as *mut ::core::ffi::c_char,
            DEBUGSTR_BUFF_SIZE as usize,
            b"%p\0" as *const u8 as *const ::core::ffi::c_char,
            id,
        );
    } else {
        snprintf(
            ptr as *mut ::core::ffi::c_char,
            DEBUGSTR_BUFF_SIZE as usize,
            b"{%08x-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x}\0" as *const u8
                as *const ::core::ffi::c_char,
            (*id).Data1,
            (*id).Data2 as ::core::ffi::c_int,
            (*id).Data3 as ::core::ffi::c_int,
            (*id).Data4[0 as usize] as ::core::ffi::c_int,
            (*id).Data4[1 as usize] as ::core::ffi::c_int,
            (*id).Data4[2 as usize] as ::core::ffi::c_int,
            (*id).Data4[3 as usize] as ::core::ffi::c_int,
            (*id).Data4[4 as usize] as ::core::ffi::c_int,
            (*id).Data4[5 as usize] as ::core::ffi::c_int,
            (*id).Data4[6 as usize] as ::core::ffi::c_int,
            (*id).Data4[7 as usize] as ::core::ffi::c_int,
        );
    }
    return ptr as PCSTR;
}
