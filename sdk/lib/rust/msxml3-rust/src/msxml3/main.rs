use crate::msxml3::dispex::release_typelib;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut MSXML_hInstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub unsafe extern "C" fn wineXmlCallbackLog(caller: *const c_char, lvl: xmlErrorLevel, msg: *const c_char, ap: va_list) {
    let mut dbcl: __wine_debug_class;
    let mut buff: [c_char; 200] = [0 as c_char; 200];
    let max_size: c_int = ARRAY_SIZE!(buff) as c_int;
    let mut len: c_int;

    if lvl as c_uint == XML_ERR_NONE {
        dbcl = __WINE_DBCL_TRACE;
    } else if lvl as c_uint == XML_ERR_WARNING {
        dbcl = __WINE_DBCL_WARN;
    } else {
        dbcl = __WINE_DBCL_ERR;
    }

    len = vsnprintf(buff.as_mut_ptr(), max_size as size_t, msg, ap);
    if len == -1 || len >= max_size {
        buff[(max_size - 1) as usize] = 0 as c_char;
    }

    wine_dbg_log(
        dbcl,
        core::ptr::addr_of_mut!(__wine_dbch_msxml),
        caller,
        b"%s\0".as_ptr() as *const c_char,
        buff.as_mut_ptr(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn wineXmlCallbackError(mut caller: *const ::core::ffi::c_char, mut err: *const xmlError) {
    let mut dbcl: __wine_debug_class;
    match (*err).level as ::core::ffi::c_uint {
        XML_ERR_NONE => {
            dbcl = __WINE_DBCL_TRACE;
        }
        XML_ERR_WARNING => {
            dbcl = __WINE_DBCL_WARN;
        }
        _ => {
            dbcl = __WINE_DBCL_ERR;
        }
    }
    wine_dbg_log(
        dbcl,
        &raw mut __wine_dbch_msxml,
        caller,
        b"error code %d\0" as *const u8 as *const ::core::ffi::c_char,
        (*err).code,
    );
    if !(*err).message.is_null() {
        wine_dbg_log(
            dbcl,
            &raw mut __wine_dbch_msxml,
            caller,
            b": %s\0" as *const u8 as *const ::core::ffi::c_char,
            (*err).message,
        );
    } else {
        wine_dbg_log(
            dbcl,
            &raw mut __wine_dbch_msxml,
            caller,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    };
}

unsafe extern "C" fn wineXmlMatchCallback(filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut nRet: ::core::ffi::c_int = 0;

    /*
     * We will deal with loading XML files from the file system
     *   We only care about files that linux cannot find.
     *    e.g. C:,D: etc
     */
    if isalpha(*filename.offset(0 as isize) as ::core::ffi::c_int) != 0
        && *filename.offset(1 as isize) as ::core::ffi::c_int == ':' as ::core::ffi::c_int
    {
        nRet = 1;
    }

    return nRet;
}

unsafe extern "C" fn wineXmlOpenCallback(filename: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_void {
    let mut sFilename: BSTR = bstr_from_xmlChar(filename as *const xmlChar);
    let mut hFile: HANDLE = core::ptr::null_mut();
    WINE_TRACE!("%s\n", debugstr_w(sFilename as *const WCHAR));
    hFile = CreateFileW(
        sFilename as LPCWSTR,
        GENERIC_READ as DWORD,
        FILE_SHARE_READ as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if hFile == INVALID_HANDLE_VALUE {
        hFile = core::ptr::null_mut();
    }
    SysFreeString(sFilename);
    return hFile as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn wineXmlReadCallback(context: *mut core::ffi::c_void, buffer: *mut core::ffi::c_char, len: core::ffi::c_int) -> core::ffi::c_int {
    let mut dwBytesRead: DWORD = 0;

    if (context.is_null()) || (buffer.is_null()) {
        return -1;
    }

    if ReadFile(context as HANDLE, buffer as PVOID, len as DWORD, core::ptr::addr_of_mut!(dwBytesRead), core::ptr::null_mut()) == 0
    {
        ERR!("Failed to read file\n");
        return -1;
    }

    return dwBytesRead as core::ffi::c_int;
}

unsafe extern "C" fn wineXmlFileCloseCallback(context: *mut core::ffi::c_void) -> core::ffi::c_int {
    return if CloseHandle(context as HANDLE) != 0 {
        0
    } else {
        -1
    };
}

unsafe extern "C" fn init_libxslt() {
    xsltInit();
    xsltSetLoaderFunc(Some(xslt_doc_default_loader as unsafe extern "C" fn(*const xmlChar, xmlDictPtr, ::core::ffi::c_int, *mut ::core::ffi::c_void, xsltLoadType) -> xmlDocPtr));
    xsltRegisterExtModuleFunction(
        b"node-set\0".as_ptr() as *const xmlChar,
        b"urn:schemas-microsoft-com:xslt\0".as_ptr() as *const xmlChar,
        Some(xsltFunctionNodeSet as unsafe extern "C" fn(xmlXPathParserContextPtr, ::core::ffi::c_int)),
    );
}

unsafe extern "C" fn to_utf8(
    mut cp: ::core::ffi::c_int,
    mut out: *mut ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_int,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !(in_0.is_null() || inlen.is_null() || *inlen == 0) {
        len = MultiByteToWideChar(
            cp as UINT,
            0 as DWORD,
            in_0 as LPCSTR,
            *inlen,
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        tmp = malloc(
            (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if tmp.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        MultiByteToWideChar(
            cp as UINT,
            0 as DWORD,
            in_0 as LPCSTR,
            *inlen,
            tmp as LPWSTR,
            len,
        );
        len = WideCharToMultiByte(
            CP_UTF8 as UINT,
            0 as DWORD,
            tmp as LPCWSTR,
            len,
            out as LPSTR,
            *outlen,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        free(tmp as *mut ::core::ffi::c_void);
        if len == 0 {
            return -(1 as ::core::ffi::c_int);
        }
    }
    *outlen = len;
    return len;
}

unsafe extern "C" fn from_utf8(
    mut cp: ::core::ffi::c_int,
    mut out: *mut ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_int,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    'done: {
        if in_0.is_null() || inlen.is_null() || *inlen == 0 {
            break 'done;
        }
        len = MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            in_0 as LPCSTR,
            *inlen,
            ::core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        );
        tmp = malloc(
            (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if tmp.is_null() {
            return -(1 as ::core::ffi::c_int);
        }
        MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            in_0 as LPCSTR,
            *inlen,
            tmp as LPWSTR,
            len,
        );
        len = WideCharToMultiByte(
            cp as UINT,
            0 as DWORD,
            tmp as LPCWSTR,
            len,
            out as LPSTR,
            *outlen,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        free(tmp as *mut ::core::ffi::c_void);
        if len == 0 {
            return -(1 as ::core::ffi::c_int);
        }
    }
    *outlen = len;
    return len;
}

unsafe extern "C" fn gbk_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(936, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_gbk(out: *mut core::ffi::c_uchar, outlen: *mut core::ffi::c_int, in_0: *const core::ffi::c_uchar, inlen: *mut core::ffi::c_int) -> core::ffi::c_int {
    return from_utf8(936, out, outlen, in_0, inlen);
}

unsafe extern "C" fn iso8859_1_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(28591, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_iso8859_1(
    mut out: *mut ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_int,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return from_utf8(28591, out, outlen, in_0, inlen);
}

unsafe extern "C" fn win1250_to_utf8(
    mut out: *mut ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_int,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return to_utf8(1250, out, outlen, in_0, inlen);
}

unsafe extern "C" fn utf8_to_win1250(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return from_utf8(1250, out, outlen, in_, inlen);
}

unsafe extern "C" fn win1251_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(1251, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1251(out: *mut ::core::ffi::c_uchar, outlen: *mut ::core::ffi::c_int, in_: *const ::core::ffi::c_uchar, inlen: *mut ::core::ffi::c_int) -> ::core::ffi::c_int {
    return from_utf8(1251, out, outlen, in_, inlen);
}

unsafe extern "C" fn win1252_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(1252, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1252(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return from_utf8(1252, out, outlen, in_, inlen);
}

unsafe extern "C" fn win1253_to_utf8(
    out: *mut u8,
    outlen: *mut i32,
    in_: *const u8,
    inlen: *mut i32,
) -> i32 {
    return to_utf8(1253, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1253(
    out: *mut ::core::ffi::c_uchar,
    outlen: *mut ::core::ffi::c_int,
    in_: *const ::core::ffi::c_uchar,
    inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return from_utf8(1253, out, outlen, in_, inlen);
}

unsafe extern "C" fn win1254_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(1254, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1254(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return from_utf8(1254, out, outlen, in_, inlen);
}

unsafe extern "C" fn win1255_to_utf8(
    out: *mut u8,
    outlen: *mut i32,
    in_0: *const u8,
    inlen: *mut i32,
) -> i32 {
    return to_utf8(1255, out, outlen, in_0, inlen);
}

unsafe extern "C" fn utf8_to_win1255(
    out: *mut ::core::ffi::c_uchar,
    outlen: *mut ::core::ffi::c_int,
    in_0: *const ::core::ffi::c_uchar,
    inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return from_utf8(1255, out, outlen, in_0, inlen);
}

unsafe extern "C" fn win1256_to_utf8(
    out: *mut u8,
    outlen: *mut i32,
    in_: *const u8,
    inlen: *mut i32,
) -> i32 {
    return to_utf8(1256, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1256(
    mut out: *mut ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_int,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return from_utf8(1256, out, outlen, in_0, inlen);
}

unsafe extern "C" fn win1257_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(1257, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1257(out: *mut u8, outlen: *mut i32, in_0: *const u8, inlen: *mut i32) -> i32 {
    return from_utf8(1257, out, outlen, in_0, inlen);
}

unsafe extern "C" fn win1258_to_utf8(out: *mut u8, outlen: *mut i32, in_: *const u8, inlen: *mut i32) -> i32 {
    return to_utf8(1258, out, outlen, in_, inlen);
}

unsafe extern "C" fn utf8_to_win1258(
    mut out: *mut ::core::ffi::c_uchar,
    mut outlen: *mut ::core::ffi::c_int,
    mut in_0: *const ::core::ffi::c_uchar,
    mut inlen: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return from_utf8(1258, out, outlen, in_0, inlen);
}

unsafe extern "C" fn init_char_encoders() {
    // main.c's function-local anonymous `struct { encoding; input; output; } encoder[]`.
    #[repr(C)]
    struct C2RustUnnamed_18 {
        encoding: *const ::core::ffi::c_char,
        input: xmlCharEncodingInputFunc,
        output: xmlCharEncodingOutputFunc,
    }
    unsafe impl Sync for C2RustUnnamed_18 {}
    static encoder: [C2RustUnnamed_18; 11] = [
        C2RustUnnamed_18 {
            encoding: b"gbk\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(gbk_to_utf8),
            output: Some(utf8_to_gbk),
        },
        C2RustUnnamed_18 {
            encoding: b"iso8859-1\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(iso8859_1_to_utf8),
            output: Some(utf8_to_iso8859_1),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1250\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1250_to_utf8),
            output: Some(utf8_to_win1250),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1251\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1251_to_utf8),
            output: Some(utf8_to_win1251),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1252\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1252_to_utf8),
            output: Some(utf8_to_win1252),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1253\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1253_to_utf8),
            output: Some(utf8_to_win1253),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1254\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1254_to_utf8),
            output: Some(utf8_to_win1254),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1255\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1255_to_utf8),
            output: Some(utf8_to_win1255),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1256\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1256_to_utf8),
            output: Some(utf8_to_win1256),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1257\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1257_to_utf8),
            output: Some(utf8_to_win1257),
        },
        C2RustUnnamed_18 {
            encoding: b"windows-1258\0" as *const u8 as *const ::core::ffi::c_char,
            input: Some(win1258_to_utf8),
            output: Some(utf8_to_win1258),
        },
    ];
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < ARRAY_SIZE!(encoder) as ::core::ffi::c_int {
        if xmlFindCharEncodingHandler(encoder[i as usize].encoding).is_null() {
            WINE_TRACE!("Adding %s encoding handler\n", encoder[i as usize].encoding);
            xmlNewCharEncodingHandler(
                encoder[i as usize].encoding,
                encoder[i as usize].input,
                encoder[i as usize].output,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn DOMDocument_version(v: MSXML_VERSION) -> *const CLSID {
    match v as ::core::ffi::c_uint {
        MSXML3 => return core::ptr::addr_of!(CLSID_DOMDocument30),
        MSXML4 => return core::ptr::addr_of!(CLSID_DOMDocument40),
        MSXML6 => return core::ptr::addr_of!(CLSID_DOMDocument60),
        // main.c includes msxml2.h, whose `#define CLSID_DOMDocument CLSID_DOMDocument2` makes
        // this DOMDocument2 (factory.c #undefs it; this TU does not). Wine's domdoc.c:2191.
        MSXML_DEFAULT | _ => return core::ptr::addr_of!(CLSID_DOMDocument2),
    }
}

// The PE entry (DllMainCRTStartup) finds DllMain BY NAME. Without #[no_mangle] it bound the
// CRT's default stub and none of this ran: no xmlInitParser, no input callbacks, no
// schemasInit (datatypes_src stayed NULL: schema.rs's assert, Wine's schema tests).
#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, reserved: LPVOID) -> BOOL {
    MSXML_hInstance = hInstDLL;

    match fdwReason {
        DLL_PROCESS_ATTACH => {
            xmlInitParser();

            /* Set the default indent character to a single tab,
               for this thread and as default for new threads */
            *__xmlTreeIndentString() = b"\t\0".as_ptr() as *const core::ffi::c_char;
            xmlThrDefTreeIndentString(b"\t\0".as_ptr() as *const core::ffi::c_char);

            /* Register callbacks for loading XML files */
            if xmlRegisterInputCallbacks(
                Some(wineXmlMatchCallback
                    as unsafe extern "C" fn(*const core::ffi::c_char) -> core::ffi::c_int),
                Some(wineXmlOpenCallback
                    as unsafe extern "C" fn(*const core::ffi::c_char) -> *mut core::ffi::c_void),
                Some(wineXmlReadCallback
                    as unsafe extern "C" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_char,
                        core::ffi::c_int,
                    ) -> core::ffi::c_int),
                Some(wineXmlFileCloseCallback
                    as unsafe extern "C" fn(*mut core::ffi::c_void) -> core::ffi::c_int),
            ) == -1
            {
                WARN!("Failed to register callbacks\n");
            }

            init_char_encoders();

            schemasInit();
            init_libxslt();
            DisableThreadLibraryCalls(hInstDLL);
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
                // C: if (reserved) break;
            } else {
                xsltCleanupGlobals();
                /* Restore default Callbacks */
                xmlCleanupInputCallbacks();
                xmlRegisterDefaultInputCallbacks();

                xmlCleanupParser();
                schemasCleanup();
                release_typelib();
            }
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}
