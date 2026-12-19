// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_A81BBA76BC84: [u16; 18] = [
    0x0005u16, 0x0044, 0x0069, 0x0067, 0x0069, 0x0074, 0x0061, 0x006C, 0x0053, 0x0069,
    0x0067, 0x006E, 0x0061, 0x0074, 0x0075, 0x0072, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut mySubject: GUID = _GUID {
    Data1: 0xc10f1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MsiTransform: GUID = _GUID {
    Data1: 0xc1082 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MsiDatabase: GUID = _GUID {
    Data1: 0xc1084 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut CLSID_MsiPatch: GUID = _GUID {
    Data1: 0xc1086 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

// WINE_DEFAULT_DEBUG_CHANNEL(msisip): debug channel setup, handled by the crate's ERR!/WARN!/DPRINT1! macros.
// COBJMACROS: valueless object-like macro, no declaration to emit.

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    static mut msisip: [WCHAR; 11] = [
    0x004Du16, 0x0053, 0x0049, 0x0053, 0x0049, 0x0050, 0x002E, 0x0044, 0x004C, 0x004C,
    0x0000,
];
    static mut getSignedDataMsg: [WCHAR; 23] = [
    0x004Du16, 0x0073, 0x0069, 0x0053, 0x0049, 0x0050, 0x0047, 0x0065, 0x0074, 0x0053,
    0x0069, 0x0067, 0x006E, 0x0065, 0x0064, 0x0044, 0x0061, 0x0074, 0x0061, 0x004D,
    0x0073, 0x0067, 0x0000,
];
    static mut putSignedDataMsg: [WCHAR; 23] = [
    0x004Du16, 0x0073, 0x0069, 0x0053, 0x0049, 0x0050, 0x0050, 0x0075, 0x0074, 0x0053,
    0x0069, 0x0067, 0x006E, 0x0065, 0x0064, 0x0044, 0x0061, 0x0074, 0x0061, 0x004D,
    0x0073, 0x0067, 0x0000,
];
    static mut createIndirectData: [WCHAR; 25] = [
    0x004Du16, 0x0073, 0x0069, 0x0053, 0x0049, 0x0050, 0x0043, 0x0072, 0x0065, 0x0061,
    0x0074, 0x0065, 0x0049, 0x006E, 0x0064, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074,
    0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
    static mut verifyIndirectData: [WCHAR; 25] = [
    0x004Du16, 0x0073, 0x0069, 0x0053, 0x0049, 0x0050, 0x0056, 0x0065, 0x0072, 0x0069,
    0x0066, 0x0079, 0x0049, 0x006E, 0x0064, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074,
    0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
    static mut removeSignedDataMsg: [WCHAR; 26] = [
    0x004Du16, 0x0073, 0x0069, 0x0053, 0x0049, 0x0050, 0x0052, 0x0065, 0x006D, 0x006F,
    0x0076, 0x0065, 0x0053, 0x0069, 0x0067, 0x006E, 0x0065, 0x0064, 0x0044, 0x0061,
    0x0074, 0x0061, 0x004D, 0x0073, 0x0067, 0x0000,
];
    static mut isMyTypeOfFile: [WCHAR; 21] = [
    0x004Du16, 0x0073, 0x0069, 0x0053, 0x0049, 0x0050, 0x0049, 0x0073, 0x004D, 0x0079,
    0x0054, 0x0079, 0x0070, 0x0065, 0x004F, 0x0066, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0000,
];

    let mut prov: SIP_ADD_NEWPROVIDER = SIP_ADD_NEWPROVIDER_ {
        cbStruct: 0,
        pgSubject: core::ptr::null_mut::<GUID>(),
        pwszDLLFileName: core::ptr::null_mut::<WCHAR>(),
        pwszMagicNumber: core::ptr::null_mut::<WCHAR>(),
        pwszIsFunctionName: core::ptr::null_mut::<WCHAR>(),
        pwszGetFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszPutFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszCreateFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszVerifyFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszRemoveFuncName: core::ptr::null_mut::<WCHAR>(),
        pwszIsFunctionNameFmt2: core::ptr::null_mut::<WCHAR>(),
        pwszGetCapFuncName: core::ptr::null_mut::<WCHAR>(),
    };
    memset(
        &raw mut prov as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<SIP_ADD_NEWPROVIDER>() as size_t,
    );
    prov.cbStruct = core::mem::size_of::<SIP_ADD_NEWPROVIDER>() as DWORD;
    prov.pwszDLLFileName = &raw mut msisip as *mut WCHAR;
    prov.pgSubject = &raw mut mySubject;
    prov.pwszGetFuncName = &raw mut getSignedDataMsg as *mut WCHAR;
    prov.pwszPutFuncName = &raw mut putSignedDataMsg as *mut WCHAR;
    prov.pwszCreateFuncName = &raw mut createIndirectData as *mut WCHAR;
    prov.pwszVerifyFuncName = &raw mut verifyIndirectData as *mut WCHAR;
    prov.pwszRemoveFuncName = &raw mut removeSignedDataMsg as *mut WCHAR;
    prov.pwszIsFunctionNameFmt2 = &raw mut isMyTypeOfFile as *mut WCHAR;
    prov.pwszGetCapFuncName = core::ptr::null_mut::<WCHAR>();
    return if CryptSIPAddProvider(&raw mut prov) != 0 {
        S_OK
    } else {
        S_FALSE
    };
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    CryptSIPRemoveProvider(core::ptr::addr_of_mut!(mySubject));
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSIPGetSignedDataMsg(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pdwEncodingType: *mut DWORD,
    dwIndex: DWORD,
    pcbSignedDataMsg: *mut DWORD,
    pbSignedDataMsg: *mut BYTE,
) -> BOOL {
    TRACE!("(%p %p %ld %p %p)\n", pSubjectInfo, pdwEncodingType, dwIndex, pcbSignedDataMsg, pbSignedDataMsg);
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut stg: *mut IStorage = core::ptr::null_mut();
    let mut r: HRESULT = 0;
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut hdr: [BYTE; 2] = [0 as BYTE; 2];
    let mut len: [BYTE; core::mem::size_of::<DWORD>()] = [0 as BYTE; core::mem::size_of::<DWORD>()];
    let mut count: DWORD = 0;
    let mut lenBytes: DWORD = 0;
    let mut dataBytes: DWORD = 0;

    'end: {
        r = StgOpenStorage(
            (*pSubjectInfo).pwsFileName,
            core::ptr::null_mut(),
            STGM_DIRECT | STGM_READ | STGM_SHARE_DENY_WRITE,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(stg),
        );
        if ((r) < 0) {
            TRACE!("couldn't open %s\n", debugstr_w((*pSubjectInfo).pwsFileName));
            break 'end;
        }

        'freestorage: {
            r = IStorage_OpenStream(
                stg,
                RUSTCONV_WSTR_A81BBA76BC84.as_ptr(),
                core::ptr::null_mut(),
                STGM_READ | STGM_SHARE_EXCLUSIVE,
                0,
                core::ptr::addr_of_mut!(stm),
            );
            if ((r) < 0) {
                TRACE!("couldn't find digital signature stream\n");
                break 'freestorage;
            }

            'freestream: {
                r = IStream_Read!(
                    stm,
                    core::ptr::addr_of_mut!(hdr) as *mut BYTE,
                    core::mem::size_of::<[BYTE; 2]>() as ULONG,
                    core::ptr::addr_of_mut!(count),
                );
                if ((r) < 0)
                    || count != core::mem::size_of::<[BYTE; 2]>() as DWORD
                {
                    break 'freestream;
                }
                if hdr[0] != 0x30 {
                    WARN!(
                        "unexpected data in digital sig: 0x%02x%02x\n",
                        hdr[0] as i32,
                        hdr[1] as i32
                    );
                    break 'freestream;
                }

                /* Read the asn.1 length from the stream.  Only supports definite-length
                 * values, which DER-encoded signatures should be.
                 */
                if hdr[1] == 0x80 {
                    WARN!("indefinite-length encoding not supported!\n");
                    break 'freestream;
                } else if (hdr[1] as DWORD & 0x80) != 0 {
                    let mut temp: DWORD = 0;
                    let mut ptr: LPBYTE = core::ptr::null_mut();

                    lenBytes = hdr[1] as DWORD & 0x7f;
                    if lenBytes > core::mem::size_of::<DWORD>() as DWORD {
                        WARN!("asn.1 length too long (%ld)\n", lenBytes);
                        break 'freestream;
                    }
                    r = IStream_Read!(
                        stm,
                        core::ptr::addr_of_mut!(len) as *mut BYTE,
                        lenBytes,
                        core::ptr::addr_of_mut!(count),
                    );
                    if ((r) < 0) || count != lenBytes {
                        break 'freestream;
                    }
                    dataBytes = 0;
                    temp = lenBytes;
                    ptr = core::ptr::addr_of_mut!(len) as *mut BYTE;
                    loop {
                        let fresh = temp;
                        temp = temp.wrapping_sub(1);
                        if !(fresh != 0) {
                            break;
                        }
                        dataBytes <<= 8;
                        dataBytes |= *ptr as DWORD;
                        ptr = ptr.add(1);
                    }
                } else {
                    lenBytes = 0;
                    dataBytes = hdr[1] as DWORD;
                }

                if pbSignedDataMsg.is_null() {
                    *pcbSignedDataMsg = 2 + lenBytes + dataBytes;
                    ret = (TRUE) as BOOL;
                } else if *pcbSignedDataMsg < 2 + lenBytes + dataBytes {
                    SetLastError(ERROR_INSUFFICIENT_BUFFER);
                    *pcbSignedDataMsg = 2 + lenBytes + dataBytes;
                } else {
                    let mut ptr: LPBYTE = pbSignedDataMsg;

                    memcpy(
                        ptr as *mut core::ffi::c_void,
                        core::ptr::addr_of_mut!(hdr) as *mut BYTE as *const core::ffi::c_void,
                        core::mem::size_of::<[BYTE; 2]>() as size_t,
                    );
                    ptr = ptr.add(core::mem::size_of::<[BYTE; 2]>());
                    if lenBytes != 0 {
                        memcpy(
                            ptr as *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!(len) as *mut BYTE as *const core::ffi::c_void,
                            lenBytes as size_t,
                        );
                        ptr = ptr.add(lenBytes as usize);
                    }
                    r = IStream_Read!(
                        stm,
                        ptr as *mut core::ffi::c_void,
                        dataBytes,
                        core::ptr::addr_of_mut!(count),
                    );
                    if ((r) >= 0) && count == dataBytes {
                        *pdwEncodingType = X509_ASN_ENCODING | PKCS_7_ASN_ENCODING;
                        *pcbSignedDataMsg = 2 + lenBytes + dataBytes;
                        ret = (TRUE) as BOOL;
                    }
                }
            }
            IStream_Release!(stm);
        }
        IStorage_Release(stg);
    }

    TRACE!("returning %d\n", ret);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSIPIsMyTypeOfFile(name: *mut WCHAR, subject: *mut GUID) -> BOOL {
    TRACE!("(%s, %p)\n", debugstr_w(name), subject);
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut stg: *mut IStorage = core::ptr::null_mut();
    let mut r: HRESULT;

    r = StgOpenStorage(
        name,
        core::ptr::null_mut(),
        (STGM_DIRECT | STGM_READ | STGM_SHARE_DENY_WRITE) as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        core::ptr::addr_of_mut!(stg),
    );
    if r >= 0 {
        let mut stat: STATSTG = core::mem::zeroed();

        r = IStorage_Stat(stg, core::ptr::addr_of_mut!(stat), STATFLAG_NONAME as DWORD);
        if r >= 0 {
            if IsEqualGUID!(core::ptr::addr_of!(stat.clsid), core::ptr::addr_of!(CLSID_MsiDatabase))
                != false
                || IsEqualGUID!(core::ptr::addr_of!(stat.clsid), core::ptr::addr_of!(CLSID_MsiPatch))
                    != false
                || IsEqualGUID!(
                    core::ptr::addr_of!(stat.clsid),
                    core::ptr::addr_of!(CLSID_MsiTransform),
                ) != false
            {
                ret = (TRUE) as BOOL;
                *subject = core::ptr::addr_of!(mySubject).read();
            }
        }
        IStorage_Release(stg);
    }
    ret
}
