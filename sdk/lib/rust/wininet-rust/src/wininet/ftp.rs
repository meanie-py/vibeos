// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
// time(3) as ftp.c declares it: `time_t time(time_t *)`, with time_t the 32-bit type this build
// uses (sdk/include/crt/time.h:41). The prelude's generated `time` extern is typed for a 64-bit
// time_t, so this module binds the same symbol under its own name rather than the wrong prototype.
extern "C" {
    #[link_name = "time"]
    fn ftp_time(t: *mut time_t) -> time_t;
}
pub static RUSTCONV_WSTR_0DE6F59B9218: [u16; 10] = [0x0045u16, 0x006D, 0x0061, 0x0069, 0x006C, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_0E96F6B8188A: [u16; 60] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074,
    0x0020, 0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_4930A4C8C5DF: [u16; 18] = [
    0x0025u16, 0x0064, 0x002C, 0x0025, 0x0064, 0x002C, 0x0025, 0x0064, 0x002C, 0x0025,
    0x0064, 0x002C, 0x0025, 0x0064, 0x002C, 0x0025, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_5B4354824105: [u16; 10] = [0x0061u16, 0x006E, 0x006F, 0x006E, 0x0079, 0x006D, 0x006F, 0x0075, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_6AA7DC65BB13: [u16; 10] = [0x006Eu16, 0x006F, 0x0061, 0x0063, 0x0063, 0x006F, 0x0075, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static szCRLF: [::core::ffi::c_char; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"\r\n\0") };

static mut szFtpCommands: [*const CHAR; 20] = [
    b"ACCT\0" as *const u8 as *const ::core::ffi::c_char,
    b"CWD\0" as *const u8 as *const ::core::ffi::c_char,
    b"DELE\0" as *const u8 as *const ::core::ffi::c_char,
    b"MKD\0" as *const u8 as *const ::core::ffi::c_char,
    b"PASS\0" as *const u8 as *const ::core::ffi::c_char,
    b"PORT\0" as *const u8 as *const ::core::ffi::c_char,
    b"RETR\0" as *const u8 as *const ::core::ffi::c_char,
    b"RMD\0" as *const u8 as *const ::core::ffi::c_char,
    b"RNFR\0" as *const u8 as *const ::core::ffi::c_char,
    b"RNTO\0" as *const u8 as *const ::core::ffi::c_char,
    b"STOR\0" as *const u8 as *const ::core::ffi::c_char,
    b"TYPE\0" as *const u8 as *const ::core::ffi::c_char,
    b"USER\0" as *const u8 as *const ::core::ffi::c_char,
    b"SIZE\0" as *const u8 as *const ::core::ffi::c_char,
    b"ABOR\0" as *const u8 as *const ::core::ffi::c_char,
    b"LIST\0" as *const u8 as *const ::core::ffi::c_char,
    b"NLST\0" as *const u8 as *const ::core::ffi::c_char,
    b"PASV\0" as *const u8 as *const ::core::ffi::c_char,
    b"PWD\0" as *const u8 as *const ::core::ffi::c_char,
    b"QUIT\0" as *const u8 as *const ::core::ffi::c_char,
];

static mut szMonths: [CHAR; 37] = unsafe {
    ::core::mem::transmute::<[u8; 37], [CHAR; 37]>(*b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC\0")
};

static mut FTPFILEVtbl: object_vtbl_t = unsafe {
    object_vtbl_t {
        Destroy: Some(FTPFILE_Destroy as unsafe extern "C" fn(*mut object_header_t) -> ()),
        CloseConnection: None,
        QueryOption: Some(
            FTPFILE_QueryOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        SetOption: Some(
            INET_SetOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> DWORD,
        ),
        SetFilePointer: None,
        ReadFile: Some(
            FTPFILE_ReadFile
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    *mut ::core::ffi::c_void,
                    DWORD,
                    *mut DWORD,
                    DWORD,
                    DWORD_PTR,
                ) -> DWORD,
        ),
        WriteFile: Some(
            FTPFILE_WriteFile
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    *const ::core::ffi::c_void,
                    DWORD,
                    *mut DWORD,
                ) -> DWORD,
        ),
        QueryDataAvailable: Some(
            FTPFILE_QueryDataAvailable
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    *mut DWORD,
                    DWORD,
                    DWORD_PTR,
                ) -> DWORD,
        ),
        FindNextFileW: None,
        LockRequestFile: Some(
            FTPFILE_LockRequestFile
                as unsafe extern "C" fn(*mut object_header_t, *mut *mut req_file_t) -> DWORD,
        ),
    }
};

static mut FTPSESSIONVtbl: object_vtbl_t = unsafe {
    object_vtbl_t {
        Destroy: Some(FTPSESSION_Destroy as unsafe extern "C" fn(*mut object_header_t) -> ()),
        CloseConnection: Some(
            FTPSESSION_CloseConnection as unsafe extern "C" fn(*mut object_header_t) -> (),
        ),
        QueryOption: Some(
            FTPSESSION_QueryOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        SetOption: Some(
            INET_SetOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> DWORD,
        ),
        SetFilePointer: None,
        ReadFile: None,
        WriteFile: None,
        QueryDataAvailable: None,
        FindNextFileW: None,
        LockRequestFile: None,
    }
};

static mut FTPFINDNEXTVtbl: object_vtbl_t = unsafe {
    object_vtbl_t {
        Destroy: Some(FTPFINDNEXT_Destroy as unsafe extern "C" fn(*mut object_header_t) -> ()),
        CloseConnection: None,
        QueryOption: Some(
            FTPFINDNEXT_QueryOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        SetOption: Some(
            INET_SetOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> DWORD,
        ),
        SetFilePointer: None,
        ReadFile: None,
        WriteFile: None,
        QueryDataAvailable: None,
        FindNextFileW: Some(
            FTPFINDNEXT_FindNextFileW
                as unsafe extern "C" fn(*mut object_header_t, *mut ::core::ffi::c_void) -> DWORD,
        ),
        LockRequestFile: None,
    }
};

#[repr(C)]
pub struct ftp_file_t {
    pub hdr: object_header_t,
    pub lpFtpSession: *mut ftp_session_t,
    pub session_deleted: BOOL,
    pub nDataSocket: i32,
    pub cache_file: *mut WCHAR,
    pub cache_file_handle: HANDLE,
}

#[repr(C)]
pub struct ftp_session_t {
    pub hdr: object_header_t,
    pub lpAppInfo: *mut appinfo_t,
    pub sndSocket: i32,
    pub lstnSocket: i32,
    pub pasvSocket: i32,
    pub download_in_progress: *mut ftp_file_t,
    pub socketAddress: sockaddr_in,
    pub lstnSocketAddress: sockaddr_in,
    pub servername: LPWSTR,
    pub serverport: INTERNET_PORT,
    pub lpszPassword: LPWSTR,
    pub lpszUserName: LPWSTR,
}

#[repr(C)]
pub struct FILEPROPERTIESW {
    pub bIsDirectory: BOOL,
    pub lpszName: LPWSTR,
    pub nSize: DWORD,
    pub tmLastModified: SYSTEMTIME,
    pub permissions: u16,
}
pub type LPFILEPROPERTIESW = *mut FILEPROPERTIESW;

#[repr(C)]
pub struct WININETFTPFINDNEXTW {
    pub hdr: object_header_t,
    pub lpFtpSession: *mut ftp_session_t,
    pub index: DWORD,
    pub size: DWORD,
    pub lpafp: LPFILEPROPERTIESW,
}
pub type LPWININETFTPFINDNEXTW = *mut WININETFTPFINDNEXTW;

pub const RESPONSE_TIMEOUT: i32 = 30;

pub const DATA_PACKET_SIZE: i32 = 0x2000;

pub const MAX_BACKLOG: i32 = 5;

pub const FTP_CONDITION_MASK: i32 = 0x0007;

pub type FTP_COMMAND = i32;
/* FTP commands with arguments. */
pub const FTP_CMD_ACCT: FTP_COMMAND = 0;
pub const FTP_CMD_CWD: FTP_COMMAND = 1;
pub const FTP_CMD_DELE: FTP_COMMAND = 2;
pub const FTP_CMD_MKD: FTP_COMMAND = 3;
pub const FTP_CMD_PASS: FTP_COMMAND = 4;
pub const FTP_CMD_PORT: FTP_COMMAND = 5;
pub const FTP_CMD_RETR: FTP_COMMAND = 6;
pub const FTP_CMD_RMD: FTP_COMMAND = 7;
pub const FTP_CMD_RNFR: FTP_COMMAND = 8;
pub const FTP_CMD_RNTO: FTP_COMMAND = 9;
pub const FTP_CMD_STOR: FTP_COMMAND = 10;
pub const FTP_CMD_TYPE: FTP_COMMAND = 11;
pub const FTP_CMD_USER: FTP_COMMAND = 12;
pub const FTP_CMD_SIZE: FTP_COMMAND = 13;
/* FTP commands without arguments. */
pub const FTP_CMD_ABOR: FTP_COMMAND = 14;
pub const FTP_CMD_LIST: FTP_COMMAND = 15;
pub const FTP_CMD_NLST: FTP_COMMAND = 16;
pub const FTP_CMD_PASV: FTP_COMMAND = 17;
pub const FTP_CMD_PWD: FTP_COMMAND = 18;
pub const FTP_CMD_QUIT: FTP_COMMAND = 19;

#[repr(C)]
pub struct put_file_task_t {
    pub hdr: task_header_t,
    pub local_file: *mut WCHAR,
    pub remote_file: *mut WCHAR,
    pub flags: DWORD,
    pub context: DWORD_PTR,
}

#[repr(C)]
pub struct directory_task_t {
    pub hdr: task_header_t,
    pub directory: *mut WCHAR,
}

#[repr(C)]
pub struct find_first_file_task_t {
    pub hdr: task_header_t,
    pub search_file: *mut WCHAR,
    pub find_file_data: *mut WIN32_FIND_DATAW,
    pub flags: DWORD,
    pub context: DWORD_PTR,
}

#[repr(C)]
pub struct get_current_dir_task_t {
    pub hdr: task_header_t,
    pub directory: *mut WCHAR,
    pub directory_len: *mut DWORD,
}

#[repr(C)]
pub struct open_file_task_t {
    pub hdr: task_header_t,
    pub file_name: *mut WCHAR,
    pub access: DWORD,
    pub flags: DWORD,
    pub context: DWORD_PTR,
}

#[repr(C)]
pub struct get_file_task_t {
    pub hdr: task_header_t,
    pub remote_file: *mut WCHAR,
    pub new_file: *mut WCHAR,
    pub fail_if_exists: BOOL,
    pub local_attr: DWORD,
    pub flags: DWORD,
    pub context: DWORD_PTR,
}

#[repr(C)]
pub struct delete_file_task_t {
    pub hdr: task_header_t,
    pub file_name: *mut WCHAR,
}

#[repr(C)]
pub struct rename_file_task_t {
    pub hdr: task_header_t,
    pub src_file: *mut WCHAR,
    pub dst_file: *mut WCHAR,
}

#[repr(C)]
pub struct find_next_task_t {
    pub hdr: task_header_t,
    pub find_data: *mut WIN32_FIND_DATAW,
}

unsafe extern "C" fn res_to_le(mut res: DWORD) -> BOOL {
    if res != ERROR_SUCCESS as DWORD {
        INTERNET_SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn FtpPutFileA(
    hConnect: HINTERNET,
    lpszLocalFile: LPCSTR,
    lpszNewRemoteFile: LPCSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut lpwzLocalFile: LPWSTR = core::ptr::null_mut();
    let mut lpwzNewRemoteFile: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL = 0;

    lpwzLocalFile = strdupAtoW(lpszLocalFile as *const ::core::ffi::c_char) as LPWSTR;
    lpwzNewRemoteFile = strdupAtoW(lpszNewRemoteFile as *const ::core::ffi::c_char) as LPWSTR;
    ret = FtpPutFileW(
        hConnect,
        lpwzLocalFile as LPCWSTR,
        lpwzNewRemoteFile as LPCWSTR,
        dwFlags,
        dwContext,
    );
    free(lpwzLocalFile as *mut ::core::ffi::c_void);
    free(lpwzNewRemoteFile as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpPutFileProc(hdr: *mut task_header_t) {
    let task: *mut put_file_task_t = hdr as *mut put_file_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;

    FTP_FtpPutFileW(
        session,
        (*task).local_file as LPCWSTR,
        (*task).remote_file as LPCWSTR,
        (*task).flags,
        (*task).context,
    );

    free((*task).local_file as *mut core::ffi::c_void);
    free((*task).remote_file as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpPutFileW(
    hConnect: HINTERNET,
    lpszLocalFile: LPCWSTR,
    lpszNewRemoteFile: LPCWSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = (FALSE as i32);

    if lpszLocalFile.is_null() || lpszNewRemoteFile.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    lpwfs = get_handle_object(hConnect) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    'lend: {
        if WH_HFTPSESSION as core::ffi::c_uint != (*lpwfs).hdr.htype as core::ffi::c_uint {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }

        if (dwFlags & FTP_CONDITION_MASK as DWORD) > FTP_TRANSFER_TYPE_BINARY as DWORD {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            break 'lend;
        }

        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
            let mut task: *mut put_file_task_t = alloc_async_task(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                Some(AsyncFtpPutFileProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<put_file_task_t>() as usize,
            ) as *mut put_file_task_t;

            (*task).local_file = wcsdup(lpszLocalFile as *const WCHAR) as *mut WCHAR;
            (*task).remote_file = wcsdup(lpszNewRemoteFile as *const WCHAR) as *mut WCHAR;
            (*task).flags = dwFlags;
            (*task).context = dwContext;

            r = res_to_le(INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr)));
        } else {
            r = FTP_FtpPutFileW(lpwfs, lpszLocalFile, lpszNewRemoteFile, dwFlags, dwContext);
        }
    }

    WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));

    return r;
}

unsafe extern "C" fn FTP_FtpPutFileW(
    lpwfs: *mut ftp_session_t,
    lpszLocalFile: LPCWSTR,
    lpszNewRemoteFile: LPCWSTR,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut hFile: HANDLE = core::ptr::null_mut();
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut nResCode: INT;

    TRACE!(
        " lpszLocalFile(%s) lpszNewRemoteFile(%s)\n",
        debugstr_w(lpszLocalFile as *const WCHAR),
        debugstr_w(lpszNewRemoteFile as *const WCHAR)
    );

    /* Clear any error information */
    INTERNET_SetLastError(0);

    /* Open file to be uploaded */
    hFile = CreateFileW(
        lpszLocalFile,
        GENERIC_READ,
        0,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    if INVALID_HANDLE_VALUE == hFile {
        /* Let CreateFile set the appropriate error */
        return (FALSE) as BOOL;
    }

    hIC = (*lpwfs).lpAppInfo;

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*lpwfs).hdr),
        (*lpwfs).hdr.dwContext,
        INTERNET_STATUS_SENDING_REQUEST,
        core::ptr::null_mut(),
        0,
    );

    if FTP_SendStore(lpwfs, lpszNewRemoteFile, dwFlags) != 0 {
        let mut nDataSocket: INT = 0;

        /* Get data socket to server */
        if FTP_GetDataSocket(lpwfs, core::ptr::addr_of_mut!(nDataSocket)) != 0 {
            FTP_SendData(lpwfs, nDataSocket, hFile);
            closesocket((nDataSocket) as SOCKET);
            nResCode = FTP_ReceiveResponse(lpwfs, dwContext);
            if nResCode != 0 {
                if nResCode == 226 {
                    bSuccess = (TRUE as i32);
                } else {
                    FTP_SetResponseError(nResCode as DWORD);
                }
            }
        }
    }

    if (*lpwfs).lstnSocket != -(1) {
        closesocket(((*lpwfs).lstnSocket) as SOCKET);
        (*lpwfs).lstnSocket = -(1);
    }

    if (*hIC).hdr.dwFlags & (INTERNET_FLAG_ASYNC) as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };

        iar.dwResult = bSuccess as DWORD as DWORD_PTR;
        iar.dwError = if bSuccess != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    CloseHandle(hFile);

    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpSetCurrentDirectoryA(
    hConnect: HINTERNET,
    lpszDirectory: LPCSTR,
) -> BOOL {
    let mut lpwzDirectory: LPWSTR;
    let mut ret: BOOL;

    lpwzDirectory = strdupAtoW(lpszDirectory);
    ret = FtpSetCurrentDirectoryW(hConnect, lpwzDirectory);
    free(lpwzDirectory as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpSetCurrentDirectoryProc(mut hdr: *mut task_header_t) {
    let mut task: *mut directory_task_t = hdr as *mut directory_task_t;
    let mut session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;
    WINE_TRACE!("%p\n", session);
    FTP_FtpSetCurrentDirectoryW(session, (*task).directory as LPCWSTR);
    free((*task).directory as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpSetCurrentDirectoryW(hConnect: HINTERNET, lpszDirectory: LPCWSTR) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = ::core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = ::core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = FALSE as BOOL;
    'lend: {
        if lpszDirectory.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            break 'lend;
        }
        lpwfs = get_handle_object(hConnect) as *mut ftp_session_t;
        if lpwfs.is_null()
            || WH_HFTPSESSION as ::core::ffi::c_uint
                != (*lpwfs).hdr.htype as ::core::ffi::c_uint
        {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }
        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }
        hIC = (*lpwfs).lpAppInfo;
        if ((*hIC).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD)) != 0 {
            let mut task: *mut directory_task_t = ::core::ptr::null_mut::<directory_task_t>();
            task = alloc_async_task(
                &raw mut (*lpwfs).hdr,
                Some(
                    AsyncFtpSetCurrentDirectoryProc
                        as unsafe extern "C" fn(*mut task_header_t) -> (),
                ),
                ::core::mem::size_of::<directory_task_t>() as usize,
            ) as *mut directory_task_t;
            (*task).directory = wcsdup(lpszDirectory as *const WCHAR) as *mut WCHAR;
            r = res_to_le(INTERNET_AsyncCall(&raw mut (*task).hdr));
        } else {
            r = FTP_FtpSetCurrentDirectoryW(lpwfs, lpszDirectory);
        }
    }
    if !lpwfs.is_null() {
        WININET_Release(&raw mut (*lpwfs).hdr);
    }
    return r;
}

unsafe extern "C" fn FTP_FtpSetCurrentDirectoryW(
    mut lpwfs: *mut ftp_session_t,
    mut lpszDirectory: LPCWSTR,
) -> BOOL {
    let mut nResCode: INT = 0;
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut bSuccess: BOOL = (FALSE as i32);

    /* Clear any error information */
    INTERNET_SetLastError(0);

    hIC = (*lpwfs).lpAppInfo;
    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_CWD,
            lpszDirectory,
            (*lpwfs).hdr.lpfnStatusCB,
            &raw mut (*lpwfs).hdr,
            (*lpwfs).hdr.dwContext,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);

        if nResCode != 0 {
            if nResCode == 250 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    if ((*hIC).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD)) != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };

        iar.dwResult = bSuccess as DWORD_PTR;
        iar.dwError = (if bSuccess != 0 {
            ERROR_SUCCESS
        } else {
            ERROR_INTERNET_EXTENDED_ERROR
        }) as DWORD;
        INTERNET_SendCallback(
            &raw mut (*lpwfs).hdr,
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            &raw mut iar as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }
    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpCreateDirectoryA(hConnect: HINTERNET, lpszDirectory: LPCSTR) -> BOOL {
    let mut lpwzDirectory: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    lpwzDirectory = strdupAtoW(lpszDirectory) as LPWSTR;
    ret = FtpCreateDirectoryW(hConnect, lpwzDirectory as LPCWSTR);
    free(lpwzDirectory as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpCreateDirectoryProc(hdr: *mut task_header_t) {
    let task: *mut directory_task_t = hdr as *mut directory_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;

    FTP_FtpCreateDirectoryW(session, (*task).directory as LPCWSTR);
    free((*task).directory as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpCreateDirectoryW(hConnect: HINTERNET, lpszDirectory: LPCWSTR) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = (FALSE as i32);
    lpwfs = get_handle_object(hConnect) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    'lend: {
        if WH_HFTPSESSION as ::core::ffi::c_uint != (*lpwfs).hdr.htype as ::core::ffi::c_uint {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE);
            break 'lend;
        }
        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS);
            break 'lend;
        }
        if lpszDirectory.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
            break 'lend;
        }
        hIC = (*lpwfs).lpAppInfo;
        if ((*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC) != 0 {
            let mut task: *mut directory_task_t = core::ptr::null_mut::<directory_task_t>();
            task = alloc_async_task(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                Some(AsyncFtpCreateDirectoryProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<directory_task_t>() as size_t,
            ) as *mut directory_task_t;
            (*task).directory = wcsdup(lpszDirectory as *const wchar_t) as *mut WCHAR;
            r = res_to_le(INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr)));
        } else {
            r = FTP_FtpCreateDirectoryW(lpwfs, lpszDirectory);
        }
    }
    WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));
    return r;
}

unsafe extern "C" fn FTP_FtpCreateDirectoryW(
    mut lpwfs: *mut ftp_session_t,
    mut lpszDirectory: LPCWSTR,
) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();

    /* Clear any error information */
    INTERNET_SetLastError(0);

    'lend: {
        if (FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_MKD,
            lpszDirectory,
            None,
            core::ptr::null_mut(),
            0,
        )) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 257 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    hIC = (*lpwfs).lpAppInfo;
    if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };

        iar.dwResult = bSuccess as DWORD as DWORD_PTR;
        iar.dwError = if bSuccess != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpFindFirstFileA(
    hConnect: HINTERNET,
    lpszSearchFile: LPCSTR,
    lpFindFileData: LPWIN32_FIND_DATAA,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut lpwzSearchFile: LPWSTR = core::ptr::null_mut();
    let mut wfd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut lpFindFileDataW: LPWIN32_FIND_DATAW = core::ptr::null_mut();
    let mut ret: HINTERNET = core::ptr::null_mut();

    lpwzSearchFile = strdupAtoW(lpszSearchFile);
    lpFindFileDataW = if !lpFindFileData.is_null() {
        core::ptr::addr_of_mut!(wfd)
    } else {
        core::ptr::null_mut()
    };
    ret = FtpFindFirstFileW(hConnect, lpwzSearchFile, lpFindFileDataW, dwFlags, dwContext);
    free(lpwzSearchFile as *mut core::ffi::c_void);

    if !ret.is_null() && !lpFindFileData.is_null() {
        WININET_find_data_WtoA(lpFindFileDataW, lpFindFileData);
    }

    return ret;
}

unsafe extern "C" fn AsyncFtpFindFirstFileProc(mut hdr: *mut task_header_t) {
    let mut task: *mut find_first_file_task_t = hdr as *mut find_first_file_task_t;
    let mut session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;
    TRACE!("%p\n", session);
    FTP_FtpFindFirstFileW(
        session,
        (*task).search_file as LPCWSTR,
        (*task).find_file_data as LPWIN32_FIND_DATAW,
        (*task).flags,
        (*task).context,
    );
    free((*task).search_file as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpFindFirstFileW(
    mut hConnect: HINTERNET,
    mut lpszSearchFile: LPCWSTR,
    mut lpFindFileData: LPWIN32_FIND_DATAW,
    mut dwFlags: DWORD,
    mut dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut r: HINTERNET = core::ptr::null_mut();
    'lend: {
        lpwfs = get_handle_object(hConnect) as *mut ftp_session_t;
        if lpwfs.is_null()
            || WH_HFTPSESSION as DWORD != (*lpwfs).hdr.htype as DWORD
        {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }

        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
            let mut task: *mut find_first_file_task_t =
                core::ptr::null_mut::<find_first_file_task_t>();

            task = alloc_async_task(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                Some(AsyncFtpFindFirstFileProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<find_first_file_task_t>() as size_t,
            ) as *mut find_first_file_task_t;
            (*task).search_file = wcsdup(lpszSearchFile as *const wchar_t) as *mut WCHAR;
            (*task).find_file_data = lpFindFileData as *mut WIN32_FIND_DATAW;
            (*task).flags = dwFlags;
            (*task).context = dwContext;

            INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr));
            r = core::ptr::null_mut();
        } else {
            r = FTP_FtpFindFirstFileW(lpwfs, lpszSearchFile, lpFindFileData,
                dwFlags, dwContext);
        }
    }
    if !lpwfs.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));
    }

    return r;
}

unsafe extern "C" fn FTP_FtpFindFirstFileW(
    mut lpwfs: *mut ftp_session_t,
    mut lpszSearchFile: LPCWSTR,
    mut lpFindFileData: LPWIN32_FIND_DATAW,
    mut dwFlags: DWORD,
    mut dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut nResCode: INT = 0;
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut hFindNext: HINTERNET = core::ptr::null_mut();
    let mut lpszSearchPath: LPWSTR = core::ptr::null_mut();

    'lend: {
        /* Clear any error information */
        INTERNET_SetLastError(0);

        if FTP_InitListenSocket(lpwfs) == 0 {
            break 'lend;
        }

        if FTP_SendType(lpwfs, (INTERNET_FLAG_TRANSFER_ASCII) as DWORD) == 0 {
            break 'lend;
        }

        if FTP_SendPortOrPasv(lpwfs) == 0 {
            break 'lend;
        }

        /* split search path into file and path */
        if !lpszSearchFile.is_null() {
            let mut name: LPCWSTR = lpszSearchFile;
            let mut p: LPCWSTR = core::ptr::null();
            p = wcsrchr(name as *const WCHAR, '\\' as u16) as LPCWSTR;
            if !p.is_null() {
                name = p.offset(1 as isize);
            }
            p = wcsrchr(name as *const WCHAR, '/' as u16) as LPCWSTR;
            if !p.is_null() {
                name = p.offset(1 as isize);
            }
            if name != lpszSearchFile {
                lpszSearchPath = strndupW(
                    lpszSearchFile as *const WCHAR,
                    name.offset_from(lpszSearchFile) as UINT,
                ) as LPWSTR;
                lpszSearchFile = name;
            }
        }

        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_LIST,
            lpszSearchPath as LPCWSTR,
            (*lpwfs).hdr.lpfnStatusCB,
            &raw mut (*lpwfs).hdr,
            (*lpwfs).hdr.dwContext,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 125 || nResCode == 150 {
                let mut nDataSocket: INT = 0;

                /* Get data socket to server */
                if FTP_GetDataSocket(lpwfs, &raw mut nDataSocket) != 0 {
                    hFindNext = FTP_ReceiveFileList(
                        lpwfs,
                        nDataSocket,
                        lpszSearchFile,
                        lpFindFileData,
                        dwContext,
                    );
                    closesocket(nDataSocket as SOCKET);
                    nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
                    if nResCode != 226 && nResCode != 250 {
                        INTERNET_SetLastError(ERROR_NO_MORE_FILES as DWORD);
                    }
                }
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    /* lend: */
    free(lpszSearchPath as *mut ::core::ffi::c_void);

    if (*lpwfs).lstnSocket != -1 {
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -1;
    }

    hIC = (*lpwfs).lpAppInfo;
    if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };

        if !hFindNext.is_null() {
            iar.dwResult = hFindNext as DWORD_PTR;
            iar.dwError = ERROR_SUCCESS as DWORD;
            INTERNET_SendCallback(
                &raw mut (*lpwfs).hdr,
                (*lpwfs).hdr.dwContext,
                INTERNET_STATUS_HANDLE_CREATED as DWORD,
                &raw mut iar as LPVOID,
                core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
            );
        }

        iar.dwResult = hFindNext as DWORD_PTR;
        iar.dwError = if !hFindNext.is_null() {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            &raw mut (*lpwfs).hdr,
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            &raw mut iar as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    return hFindNext;
}

#[no_mangle]
pub unsafe extern "system" fn FtpGetCurrentDirectoryA(
    hFtpSession: HINTERNET,
    lpszCurrentDirectory: LPSTR,
    lpdwCurrentDirectory: LPDWORD,
) -> BOOL {
    let mut dir: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut ret: BOOL = 0;

    if !lpdwCurrentDirectory.is_null() {
        len = *lpdwCurrentDirectory;
        if !lpszCurrentDirectory.is_null() {
            dir = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
            if dir.is_null() {
                INTERNET_SetLastError(ERROR_OUTOFMEMORY as DWORD);
                return (FALSE) as BOOL;
            }
        }
    }

    ret = FtpGetCurrentDirectoryW(
        hFtpSession,
        if !lpszCurrentDirectory.is_null() {
            dir as LPWSTR
        } else {
            core::ptr::null_mut::<WCHAR>()
        },
        if !lpdwCurrentDirectory.is_null() {
            core::ptr::addr_of_mut!(len)
        } else {
            core::ptr::null_mut::<DWORD>()
        },
    );

    if ret != 0 && !lpszCurrentDirectory.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            dir as LPCWSTR,
            -(1 as i32),
            lpszCurrentDirectory,
            len as i32,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }

    if !lpdwCurrentDirectory.is_null() {
        *lpdwCurrentDirectory = len;
    }

    free(dir as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpGetCurrentDirectoryProc(hdr: *mut task_header_t) {
    let task: *mut get_current_dir_task_t = hdr as *mut get_current_dir_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;

    FTP_FtpGetCurrentDirectoryW(session, (*task).directory, (*task).directory_len);
}

#[no_mangle]
pub unsafe extern "system" fn FtpGetCurrentDirectoryW(
    hFtpSession: HINTERNET,
    lpszCurrentDirectory: LPWSTR,
    lpdwCurrentDirectory: LPDWORD,
) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = (FALSE as i32);
    WINE_TRACE!("%p %p %p\n", hFtpSession, lpszCurrentDirectory, lpdwCurrentDirectory);
    lpwfs = get_handle_object(hFtpSession) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
    } else if WH_HFTPSESSION as ::core::ffi::c_uint
        != (*lpwfs).hdr.htype as ::core::ffi::c_uint
    {
        INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
    } else if lpdwCurrentDirectory.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
    } else if lpszCurrentDirectory.is_null() {
        INTERNET_SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
    } else if !(*lpwfs).download_in_progress.is_null() {
        INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
    } else {
        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
            let mut task: *mut get_current_dir_task_t =
                core::ptr::null_mut::<get_current_dir_task_t>();
            task = alloc_async_task(
                &raw mut (*lpwfs).hdr,
                Some(
                    AsyncFtpGetCurrentDirectoryProc
                        as unsafe extern "C" fn(*mut task_header_t) -> (),
                ),
                core::mem::size_of::<get_current_dir_task_t>() as size_t,
            ) as *mut get_current_dir_task_t;
            (*task).directory = lpszCurrentDirectory as *mut WCHAR;
            (*task).directory_len = lpdwCurrentDirectory as *mut DWORD;
            r = res_to_le(INTERNET_AsyncCall(&raw mut (*task).hdr));
        } else {
            r = FTP_FtpGetCurrentDirectoryW(lpwfs, lpszCurrentDirectory, lpdwCurrentDirectory);
        }
    }
    if !lpwfs.is_null() {
        WININET_Release(&raw mut (*lpwfs).hdr);
    }
    return r;
}

unsafe extern "C" fn FTP_FtpGetCurrentDirectoryW(
    lpwfs: *mut ftp_session_t,
    lpszCurrentDirectory: LPWSTR,
    lpdwCurrentDirectory: LPDWORD,
) -> BOOL {
    let mut nResCode: INT = 0;
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut bSuccess: BOOL = (FALSE as i32);

    /* Clear any error information */
    INTERNET_SetLastError(0 as DWORD);

    hIC = (*lpwfs).lpAppInfo;
    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_PWD,
            core::ptr::null::<WCHAR>(),
            (*lpwfs).hdr.lpfnStatusCB,
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 257 {
                /* Extract directory name */
                let mut firstpos: DWORD = 0;
                let mut lastpos: DWORD = 0;
                let mut len: DWORD = 0;
                let mut lpszResponseBuffer: *mut WCHAR =
                    strdupAtoW(INTERNET_GetResponseBuffer() as *const core::ffi::c_char);

                firstpos = 0;
                lastpos = 0;
                while *lpszResponseBuffer.offset(lastpos as isize) != 0 {
                    if '"' as i32 == *lpszResponseBuffer.offset(lastpos as isize) as i32 {
                        if !(firstpos == 0) {
                            break;
                        }
                        firstpos = lastpos;
                    }
                    lastpos = lastpos.wrapping_add(1);
                }
                len = lastpos.wrapping_sub(firstpos);
                if *lpdwCurrentDirectory >= len {
                    memcpy(
                        lpszCurrentDirectory as *mut core::ffi::c_void,
                        lpszResponseBuffer.offset(
                            firstpos.wrapping_add(1 as DWORD) as isize,
                        ) as *mut WCHAR as *const core::ffi::c_void,
                        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    *lpszCurrentDirectory
                        .offset(len.wrapping_sub(1 as DWORD) as isize) =
                        0 as WCHAR;
                    *lpdwCurrentDirectory = len;
                    bSuccess = (TRUE as i32);
                } else {
                    INTERNET_SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                }

                free(lpszResponseBuffer as *mut core::ffi::c_void);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = core::mem::zeroed();

        iar.dwResult = bSuccess as DWORD_PTR;
        iar.dwError = (if bSuccess != 0 {
            ERROR_SUCCESS
        } else {
            ERROR_INTERNET_EXTENDED_ERROR
        }) as DWORD;
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    return bSuccess;
}

unsafe extern "C" fn FTPFILE_Destroy(hdr: *mut object_header_t) {
    let lpwh: *mut ftp_file_t = hdr as *mut ftp_file_t;
    let lpwfs: *mut ftp_session_t = (*lpwh).lpFtpSession;
    let nResCode: INT;

    if (*lpwh).cache_file_handle != INVALID_HANDLE_VALUE {
        CloseHandle((*lpwh).cache_file_handle);
    }

    free((*lpwh).cache_file as *mut core::ffi::c_void);

    if (*lpwh).session_deleted == 0 {
        (*lpwfs).download_in_progress = core::ptr::null_mut();
    }

    if (*lpwh).nDataSocket != -1 {
        closesocket((*lpwh).nDataSocket as SOCKET);
    }

    nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
    if nResCode > 0 && nResCode != 226 {
        WARN!("server reports failed transfer\n");
    }

    WININET_Release(core::ptr::addr_of_mut!((*(*lpwh).lpFtpSession).hdr));
}

unsafe extern "C" fn FTPFILE_QueryOption(hdr: *mut object_header_t, option: DWORD, buffer: *mut ::core::ffi::c_void, size: *mut DWORD, unicode: BOOL) -> DWORD {
    match option {
        INTERNET_OPTION_HANDLE_TYPE => {
            TRACE!("INTERNET_OPTION_HANDLE_TYPE\n");

            if (*size as usize) < ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = ::core::mem::size_of::<DWORD>() as DWORD;
            *(buffer as *mut DWORD) = INTERNET_HANDLE_TYPE_FTP_FILE as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_DATAFILE_NAME => {
            let mut required: DWORD = 0;
            let mut file: *mut ftp_file_t = hdr as *mut ftp_file_t;

            if (*file).cache_file.is_null() {
                *size = 0 as DWORD;
                return ERROR_INTERNET_ITEM_NOT_FOUND as DWORD;
            }
            if unicode != 0 {
                required = ((lstrlenW((*file).cache_file as LPCWSTR) + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
                if *size < required {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                *size = required;
                memcpy(
                    buffer,
                    (*file).cache_file as *const ::core::ffi::c_void,
                    *size as usize,
                );
                return ERROR_SUCCESS as DWORD;
            } else {
                required = WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*file).cache_file as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    ::core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                ) as DWORD;
                if required > *size {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                *size = WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*file).cache_file as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    buffer as LPSTR,
                    *size as ::core::ffi::c_int,
                    ::core::ptr::null::<CHAR>(),
                    ::core::ptr::null_mut::<BOOL>(),
                ) as DWORD;
                return ERROR_SUCCESS as DWORD;
            }
        }
        _ => {}
    }
    return INET_QueryOption(hdr, option, buffer, size, unicode);
}

unsafe extern "C" fn FTPFILE_ReadFile(hdr: *mut object_header_t, buffer: *mut core::ffi::c_void, size: DWORD, read: *mut DWORD, flags: DWORD, context: DWORD_PTR) -> DWORD {
    let file: *mut ftp_file_t = hdr as *mut ftp_file_t;
    let mut res: i32 = 0;
    let mut error: DWORD = 0;

    if (*file).nDataSocket == -1 {
        return ERROR_INTERNET_DISCONNECTED;
    }

    /* FIXME: FTP should use NETCON_ stuff */
    res = sock_recv((*file).nDataSocket, buffer, size as usize, (MSG_WAITALL as i32));
    *read = (if res > 0 { res } else { 0 }) as DWORD;

    error = (if res >= 0 { ERROR_SUCCESS } else { INTERNET_ERROR_BASE }) as DWORD; /* FIXME */
    if error == ERROR_SUCCESS && !(*file).cache_file.is_null() {
        let mut bytes_written: DWORD = 0;

        if WriteFile((*file).cache_file_handle, buffer as LPCVOID, *read, core::ptr::addr_of_mut!(bytes_written), core::ptr::null_mut()) == 0 {
            WARN!("WriteFile failed: %lu\n", GetLastError());
        }
    }
    return error;
}

unsafe extern "C" fn FTPFILE_WriteFile(hdr: *mut object_header_t, buffer: *const ::core::ffi::c_void, size: DWORD, written: *mut DWORD) -> DWORD {
    let lpwh: *mut ftp_file_t = hdr as *mut ftp_file_t;
    let mut res: ::core::ffi::c_int = 0;

    res = sock_send((*lpwh).nDataSocket, buffer, (size) as _, 0);

    *written = (if res > 0 { res } else { 0 }) as DWORD;
    return (if res >= 0 { ERROR_SUCCESS } else { (WSAGetLastError()) as u32 }) as DWORD;
}

unsafe extern "C" fn FTP_ReceiveRequestData(file: *mut ftp_file_t, first_notif: BOOL) {
    let mut iar: INTERNET_ASYNC_RESULT = core::mem::zeroed();
    let mut buffer: [BYTE; 4096] = [0; 4096];
    let mut available: ::core::ffi::c_int = 0;

    available = sock_recv(
        (*file).nDataSocket,
        core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_void,
        core::mem::size_of::<[BYTE; 4096]>() as size_t,
        (MSG_PEEK as i32),
    );

    if available != -1 {
        iar.dwResult = (*file).hdr.hInternet as DWORD_PTR;
        iar.dwError = if first_notif != 0 {
            0 as DWORD
        } else {
            available as DWORD
        };
    } else {
        iar.dwResult = 0 as DWORD_PTR;
        iar.dwError = INTERNET_GetLastError();
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*file).hdr),
        (*file).hdr.dwContext,
        INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
        core::ptr::addr_of_mut!(iar) as LPVOID,
        core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
    );
}

unsafe extern "C" fn FTPFILE_AsyncQueryDataAvailableProc(task: *mut task_header_t) {
    let file: *mut ftp_file_t = (*task).hdr as *mut ftp_file_t;

    FTP_ReceiveRequestData(file, (FALSE) as BOOL);
}

unsafe extern "C" fn FTPFILE_QueryDataAvailable(hdr: *mut object_header_t, available: *mut DWORD, flags: DWORD, ctx: DWORD_PTR) -> DWORD {
    let file: *mut ftp_file_t = hdr as *mut ftp_file_t;
    let mut unread: ULONG = 0 as ULONG;
    let mut retval: i32;

    TRACE!("(%p %p %lx %Ix)\n", file, available, flags, ctx);

    retval = ioctlsocket(((*file).nDataSocket) as SOCKET, (FIONREAD) as LONG, core::ptr::addr_of_mut!(unread));
    if retval == 0 {
        TRACE!("%ld bytes of queued, but unread data\n", unread);
    }

    *available = unread as DWORD;

    if unread == 0 {
        let mut byte: BYTE = 0;

        *available = 0 as DWORD;

        retval = sock_recv(
            (*file).nDataSocket,
            core::ptr::addr_of_mut!(byte) as *mut core::ffi::c_void,
            1 as size_t,
            (MSG_PEEK as i32),
        );
        if retval > 0 {
            let mut task: *mut task_header_t = core::ptr::null_mut();

            task = alloc_async_task(
                core::ptr::addr_of_mut!((*file).hdr),
                Some(FTPFILE_AsyncQueryDataAvailableProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<task_header_t>() as size_t,
            ) as *mut task_header_t;
            INTERNET_AsyncCall(task);

            return ERROR_IO_PENDING;
        }
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn FTPFILE_LockRequestFile(hdr: *mut object_header_t, ret: *mut *mut req_file_t) -> DWORD {
    let mut file: *mut ftp_file_t = hdr as *mut ftp_file_t;
    WINE_FIXME!("%p\n", file);
    return ERROR_NOT_SUPPORTED;
}

unsafe extern "C" fn FTP_FtpOpenFileW(
    lpwfs: *mut ftp_session_t,
    lpszFileName: LPCWSTR,
    fdwAccess: DWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut nDataSocket: INT = 0;
    let mut bSuccess: BOOL = FALSE as BOOL;
    let mut lpwh: *mut ftp_file_t = ::core::ptr::null_mut::<ftp_file_t>();
    let mut hIC: *mut appinfo_t = ::core::ptr::null_mut::<appinfo_t>();

    /* Clear any error information */
    INTERNET_SetLastError(0 as DWORD);

    if GENERIC_READ == fdwAccess {
        /* Set up socket to retrieve data */
        bSuccess = FTP_SendRetrieve(lpwfs, lpszFileName, dwFlags);
    } else if GENERIC_WRITE == fdwAccess {
        /* Set up socket to send data */
        bSuccess = FTP_SendStore(lpwfs, lpszFileName, dwFlags);
    }

    /* Get data socket to server */
    if bSuccess != 0 && FTP_GetDataSocket(lpwfs, &raw mut nDataSocket) != 0 {
        lpwh = alloc_object(
            &raw mut (*lpwfs).hdr,
            &raw const FTPFILEVtbl,
            ::core::mem::size_of::<ftp_file_t>() as size_t,
        ) as *mut ftp_file_t;
        (*lpwh).hdr.htype = WH_HFILE as _;
        (*lpwh).hdr.dwFlags = dwFlags;
        (*lpwh).hdr.dwContext = dwContext;
        (*lpwh).nDataSocket = nDataSocket as ::core::ffi::c_int;
        (*lpwh).cache_file = ::core::ptr::null_mut::<WCHAR>();
        (*lpwh).cache_file_handle = INVALID_HANDLE_VALUE as _;
        (*lpwh).session_deleted = FALSE as BOOL;

        WININET_AddRef(&raw mut (*lpwfs).hdr);
        (*lpwh).lpFtpSession = lpwfs;
        list_add_head(&raw mut (*lpwfs).hdr.children, &raw mut (*lpwh).hdr.entry);

        /* Indicate that a download is currently in progress */
        (*lpwfs).download_in_progress = lpwh;
    }

    if (*lpwfs).lstnSocket != -(1 as ::core::ffi::c_int) {
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -(1 as ::core::ffi::c_int);
    }

    if bSuccess != 0 && fdwAccess == GENERIC_READ {
        let mut filename: [WCHAR; (MAX_PATH + 1) as _] =
            [0; (MAX_PATH + 1) as _];
        let mut uc: URL_COMPONENTSW = ::core::mem::zeroed();
        let mut len: DWORD = 0;

        memset(
            &raw mut uc as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<URL_COMPONENTSW>() as size_t,
        );
        uc.dwStructSize = ::core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
        uc.nScheme = INTERNET_SCHEME_FTP as _;
        uc.lpszHostName = (*lpwfs).servername;
        uc.nPort = (*lpwfs).serverport;
        uc.lpszUserName = (*lpwfs).lpszUserName;
        uc.lpszUrlPath = wcsdup(lpszFileName as *const wchar_t) as LPWSTR;

        if InternetCreateUrlW(
            &raw mut uc,
            0 as DWORD,
            ::core::ptr::null_mut::<WCHAR>(),
            &raw mut len,
        ) == 0
            && GetLastError() == ERROR_INSUFFICIENT_BUFFER as DWORD
        {
            let mut url: *mut WCHAR = malloc(
                (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            ) as *mut WCHAR;

            if !url.is_null()
                && InternetCreateUrlW(
                    &raw mut uc,
                    0 as DWORD,
                    url as LPWSTR,
                    &raw mut len,
                ) != 0
                && CreateUrlCacheEntryW(
                    url as LPCWSTR,
                    0 as DWORD,
                    ::core::ptr::null::<WCHAR>(),
                    &raw mut filename as LPWSTR,
                    0 as DWORD,
                ) != 0
            {
                (*lpwh).cache_file = wcsdup(&raw mut filename as *mut WCHAR) as *mut WCHAR;
                (*lpwh).cache_file_handle = CreateFileW(
                    &raw mut filename as *mut WCHAR as LPCWSTR,
                    GENERIC_WRITE as DWORD,
                    FILE_SHARE_READ as DWORD,
                    ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                    OPEN_EXISTING as DWORD,
                    FILE_ATTRIBUTE_NORMAL as DWORD,
                    NULL,
                );
                if (*lpwh).cache_file_handle == INVALID_HANDLE_VALUE {
                    WARN!(
                        "Could not create cache file: %lu\n",
                        GetLastError()
                    );
                    free((*lpwh).cache_file as *mut ::core::ffi::c_void);
                    (*lpwh).cache_file = ::core::ptr::null_mut::<WCHAR>();
                }
            }
            free(url as *mut ::core::ffi::c_void);
        }
        free(uc.lpszUrlPath as *mut ::core::ffi::c_void);
    }

    hIC = (*lpwfs).lpAppInfo;
    if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = ::core::mem::zeroed();

        if !lpwh.is_null() {
            iar.dwResult = (*lpwh).hdr.hInternet as DWORD_PTR;
            iar.dwError = ERROR_SUCCESS as DWORD;
            INTERNET_SendCallback(
                &raw mut (*lpwfs).hdr,
                (*lpwfs).hdr.dwContext,
                INTERNET_STATUS_HANDLE_CREATED as DWORD,
                &raw mut iar as LPVOID,
                core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
            );
        }

        if bSuccess != 0 {
            FTP_ReceiveRequestData(lpwh, TRUE as BOOL);
        } else {
            iar.dwResult = 0 as DWORD_PTR;
            iar.dwError = INTERNET_GetLastError() as DWORD;
            INTERNET_SendCallback(
                &raw mut (*lpwfs).hdr,
                (*lpwfs).hdr.dwContext,
                INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
                &raw mut iar as LPVOID,
                core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
            );
        }
    }

    if bSuccess == 0 {
        return FALSE as *mut ::core::ffi::c_void;
    }

    return (*lpwh).hdr.hInternet;
}

#[no_mangle]
pub unsafe extern "system" fn FtpOpenFileA(
    hFtpSession: HINTERNET,
    lpszFileName: LPCSTR,
    fdwAccess: DWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut lpwzFileName: LPWSTR = core::ptr::null_mut();
    let mut ret: HINTERNET = core::ptr::null_mut();
    lpwzFileName = strdupAtoW(lpszFileName as *const core::ffi::c_char) as LPWSTR;
    ret = FtpOpenFileW(
        hFtpSession,
        lpwzFileName as LPCWSTR,
        fdwAccess,
        dwFlags,
        dwContext,
    );
    free(lpwzFileName as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpOpenFileProc(hdr: *mut task_header_t) {
    let task: *mut open_file_task_t = hdr as *mut open_file_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;

    FTP_FtpOpenFileW(
        session,
        (*task).file_name as LPCWSTR,
        (*task).access,
        (*task).flags,
        (*task).context,
    );
    free((*task).file_name as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpOpenFileW(
    hFtpSession: HINTERNET,
    lpszFileName: LPCWSTR,
    fdwAccess: DWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut lpwfs: *mut ftp_session_t = ::core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = ::core::ptr::null_mut::<appinfo_t>();
    let mut r: HINTERNET = ::core::ptr::null_mut::<::core::ffi::c_void>();
    WINE_TRACE!("(%p,%s,0x%08lx,0x%08lx,0x%08Ix)\n", hFtpSession, debugstr_w(lpszFileName as *const WCHAR), fdwAccess, dwFlags, dwContext);

    lpwfs = get_handle_object(hFtpSession) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE);
        return core::ptr::null_mut();
    }

    'lend: {
        if WH_HFTPSESSION != (*lpwfs).hdr.htype {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE);
            break 'lend;
        }

        if lpszFileName.is_null()
            || (fdwAccess != GENERIC_READ && fdwAccess != GENERIC_WRITE)
            || (dwFlags & (FTP_CONDITION_MASK as DWORD)) > FTP_TRANSFER_TYPE_BINARY
        {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS);
            break 'lend;
        }

        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC != 0 {
            let mut task: *mut open_file_task_t = ::core::ptr::null_mut::<open_file_task_t>();

            task = alloc_async_task(
                &raw mut (*lpwfs).hdr,
                Some(AsyncFtpOpenFileProc as unsafe extern "C" fn(*mut task_header_t)),
                ::core::mem::size_of::<open_file_task_t>() as size_t,
            ) as *mut open_file_task_t;
            (*task).file_name = wcsdup(lpszFileName as *const WCHAR) as *mut WCHAR;
            (*task).access = fdwAccess;
            (*task).flags = dwFlags;
            (*task).context = dwContext;

            INTERNET_AsyncCall(&raw mut (*task).hdr);
            r = ::core::ptr::null_mut::<::core::ffi::c_void>();
        } else {
            r = FTP_FtpOpenFileW(lpwfs, lpszFileName, fdwAccess, dwFlags, dwContext);
        }
    }

    WININET_Release(&raw mut (*lpwfs).hdr);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn FtpGetFileA(
    hInternet: HINTERNET,
    lpszRemoteFile: LPCSTR,
    lpszNewFile: LPCSTR,
    fFailIfExists: BOOL,
    dwLocalFlagsAttribute: DWORD,
    dwInternetFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut lpwzRemoteFile: LPWSTR = core::ptr::null_mut();
    let mut lpwzNewFile: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL;

    lpwzRemoteFile = strdupAtoW(lpszRemoteFile as *const core::ffi::c_char) as LPWSTR;
    lpwzNewFile = strdupAtoW(lpszNewFile as *const core::ffi::c_char) as LPWSTR;
    ret = FtpGetFileW(
        hInternet,
        lpwzRemoteFile as LPCWSTR,
        lpwzNewFile as LPCWSTR,
        fFailIfExists,
        dwLocalFlagsAttribute,
        dwInternetFlags,
        dwContext,
    );
    free(lpwzRemoteFile as *mut core::ffi::c_void);
    free(lpwzNewFile as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpGetFileProc(hdr: *mut task_header_t) {
    let task: *mut get_file_task_t = hdr as *mut get_file_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;

    FTP_FtpGetFileW(
        session,
        (*task).remote_file as LPCWSTR,
        (*task).new_file as LPCWSTR,
        (*task).fail_if_exists,
        (*task).local_attr,
        (*task).flags,
        (*task).context,
    );
    free((*task).remote_file as *mut ::core::ffi::c_void);
    free((*task).new_file as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpGetFileW(hInternet: HINTERNET, lpszRemoteFile: LPCWSTR, lpszNewFile: LPCWSTR, fFailIfExists: BOOL, dwLocalFlagsAttribute: DWORD, dwInternetFlags: DWORD, dwContext: DWORD_PTR) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut r: BOOL = (FALSE as i32);

    if lpszRemoteFile.is_null() || lpszNewFile.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    lpwfs = get_handle_object(hInternet) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    'lend: {
        if WH_HFTPSESSION != (*lpwfs).hdr.htype {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE);
            break 'lend;
        }

        if (dwInternetFlags & (FTP_CONDITION_MASK as DWORD)) > FTP_TRANSFER_TYPE_BINARY {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS);
            break 'lend;
        }

        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC != 0 {
            let mut task: *mut get_file_task_t = core::ptr::null_mut();

            task = alloc_async_task(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                Some(AsyncFtpGetFileProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<get_file_task_t>() as size_t,
            ) as *mut get_file_task_t;
            (*task).remote_file = wcsdup(lpszRemoteFile as *const wchar_t) as *mut WCHAR;
            (*task).new_file = wcsdup(lpszNewFile as *const wchar_t) as *mut WCHAR;
            (*task).local_attr = dwLocalFlagsAttribute;
            (*task).fail_if_exists = fFailIfExists;
            (*task).flags = dwInternetFlags;
            (*task).context = dwContext;

            r = res_to_le(INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr)));
        } else {
            r = FTP_FtpGetFileW(
                lpwfs,
                lpszRemoteFile,
                lpszNewFile,
                fFailIfExists,
                dwLocalFlagsAttribute,
                dwInternetFlags,
                dwContext,
            );
        }
    }

    WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));

    return r;
}

unsafe extern "C" fn FTP_FtpGetFileW(
    mut lpwfs: *mut ftp_session_t,
    mut lpszRemoteFile: LPCWSTR,
    mut lpszNewFile: LPCWSTR,
    mut fFailIfExists: BOOL,
    mut dwLocalFlagsAttribute: DWORD,
    mut dwInternetFlags: DWORD,
    mut dwContext: DWORD_PTR,
) -> BOOL {
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut hFile: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();

    /* Clear any error information */
    INTERNET_SetLastError(0 as DWORD);

    /* Ensure we can write to lpszNewfile by opening it */
    hFile = CreateFileW(
        lpszNewFile,
        GENERIC_WRITE as DWORD,
        0 as DWORD,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        (if fFailIfExists != 0 {
            CREATE_NEW
        } else {
            CREATE_ALWAYS
        }) as DWORD,
        dwLocalFlagsAttribute,
        core::ptr::null_mut(),
    );
    if INVALID_HANDLE_VALUE == hFile {
        return (FALSE) as BOOL;
    }

    /* Set up socket to retrieve data */
    if FTP_SendRetrieve(lpwfs, lpszRemoteFile, dwInternetFlags) != 0 {
        let mut nDataSocket: INT = 0;

        /* Get data socket to server */
        if FTP_GetDataSocket(lpwfs, &raw mut nDataSocket) != 0 {
            let mut nResCode: INT = 0;

            /* Receive data */
            FTP_RetrieveFileData(lpwfs, nDataSocket, hFile);
            closesocket(nDataSocket as SOCKET);

            nResCode = FTP_ReceiveResponse(lpwfs, dwContext);
            if nResCode != 0 {
                if nResCode == 226 as INT {
                    bSuccess = TRUE as BOOL;
                } else {
                    FTP_SetResponseError(nResCode as DWORD);
                }
            }
        }
    }

    if (*lpwfs).lstnSocket != -(1 as INT) {
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -(1 as INT);
    }

    CloseHandle(hFile);

    hIC = (*lpwfs).lpAppInfo;
    if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };

        iar.dwResult = bSuccess as DWORD as DWORD_PTR;
        iar.dwError = if bSuccess != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    if bSuccess == 0 {
        DeleteFileW(lpszNewFile);
    }
    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpGetFileSize(hFile: HINTERNET, lpdwFileSizeHigh: LPDWORD) -> DWORD {
    if !lpdwFileSizeHigh.is_null() {
        *lpdwFileSizeHigh = 0;
    }

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn FtpDeleteFileA(hFtpSession: HINTERNET, lpszFileName: LPCSTR) -> BOOL {
    let mut lpwzFileName: LPWSTR = core::ptr::null_mut();
    let mut ret: BOOL;
    lpwzFileName = strdupAtoW(lpszFileName) as LPWSTR;
    ret = FtpDeleteFileW(hFtpSession, lpwzFileName as LPCWSTR);
    free(lpwzFileName as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpDeleteFileProc(hdr: *mut task_header_t) {
    let mut task: *mut delete_file_task_t = hdr as *mut delete_file_task_t;
    let mut session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;
    WINE_TRACE!("%p\n", session);
    FTP_FtpDeleteFileW(session, (*task).file_name as LPCWSTR);
    free((*task).file_name as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpDeleteFileW(hFtpSession: HINTERNET, lpszFileName: LPCWSTR) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = (FALSE as i32);

    lpwfs = get_handle_object(hFtpSession) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    'lend: {
        if WH_HFTPSESSION as ::core::ffi::c_uint != (*lpwfs).hdr.htype as ::core::ffi::c_uint {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }

        if lpszFileName.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            break 'lend;
        }

        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
            let mut task: *mut delete_file_task_t = core::ptr::null_mut::<delete_file_task_t>();

            task = alloc_async_task(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                Some(AsyncFtpDeleteFileProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<delete_file_task_t>() as size_t,
            ) as *mut delete_file_task_t;
            (*task).file_name = wcsdup(lpszFileName) as *mut WCHAR;

            r = res_to_le(INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr)));
        } else {
            r = FTP_FtpDeleteFileW(lpwfs, lpszFileName);
        }
    }

    WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn FTP_FtpDeleteFileW(
    mut lpwfs: *mut ftp_session_t,
    mut lpszFileName: LPCWSTR,
) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut hIC: *mut appinfo_t = ::core::ptr::null_mut::<appinfo_t>();
    WINE_TRACE!("%p\n", lpwfs);
    'lend: {
        INTERNET_SetLastError(0);
        if (FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_DELE,
            lpszFileName,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0)
        {
            break 'lend;
        }
        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 250 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }
    hIC = (*lpwfs).lpAppInfo;
    if ((*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD) != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };
        iar.dwResult = bSuccess as DWORD as DWORD_PTR;
        iar.dwError = if bSuccess != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            &raw mut (*lpwfs).hdr,
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            &raw mut iar as LPVOID,
            ::core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }
    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpRemoveDirectoryA(hFtpSession: HINTERNET, lpszDirectory: LPCSTR) -> BOOL {
    let mut lpwzDirectory: LPWSTR;
    let mut ret: BOOL;

    lpwzDirectory = strdupAtoW(lpszDirectory);
    ret = FtpRemoveDirectoryW(hFtpSession, lpwzDirectory);
    free(lpwzDirectory as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpRemoveDirectoryProc(hdr: *mut task_header_t) {
    let task: *mut directory_task_t = hdr as *mut directory_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;

    FTP_FtpRemoveDirectoryW(session, (*task).directory as LPCWSTR);
    free((*task).directory as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpRemoveDirectoryW(
    mut hFtpSession: HINTERNET,
    mut lpszDirectory: LPCWSTR,
) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = (FALSE as i32);
    'lend: {
        lpwfs = get_handle_object(hFtpSession) as *mut ftp_session_t;
        if lpwfs.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
            return (FALSE) as BOOL;
        }
        if (WH_HFTPSESSION) as ::core::ffi::c_uint
            != (*lpwfs).hdr.htype as ::core::ffi::c_uint
        {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }
        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }
        if lpszDirectory.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            break 'lend;
        }
        hIC = (*lpwfs).lpAppInfo;
        if (*hIC).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD) != 0 {
            let mut task: *mut directory_task_t = core::ptr::null_mut::<directory_task_t>();
            task = alloc_async_task(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                Some(AsyncFtpRemoveDirectoryProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<directory_task_t>() as size_t,
            ) as *mut directory_task_t;
            (*task).directory =
                wcsdup(lpszDirectory as *const wchar_t) as *mut WCHAR;
            r = res_to_le(INTERNET_AsyncCall(
                core::ptr::addr_of_mut!((*task).hdr),
            ));
        } else {
            r = FTP_FtpRemoveDirectoryW(lpwfs, lpszDirectory);
        }
    }
    WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn FTP_FtpRemoveDirectoryW(lpwfs: *mut ftp_session_t, lpszDirectory: LPCWSTR) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();

    /* Clear any error information */
    INTERNET_SetLastError(0 as DWORD);

    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_RMD,
            lpszDirectory,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 250 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    hIC = (*lpwfs).lpAppInfo;
    if ((*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD) != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = core::mem::zeroed();

        iar.dwResult = bSuccess as DWORD as DWORD_PTR;
        iar.dwError = if bSuccess != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpRenameFileA(hFtpSession: HINTERNET, lpszSrc: LPCSTR, lpszDest: LPCSTR) -> BOOL {
    let mut lpwzSrc: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut lpwzDest: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = 0;

    lpwzSrc = strdupAtoW(lpszSrc as *const ::core::ffi::c_char) as LPWSTR;
    lpwzDest = strdupAtoW(lpszDest as *const ::core::ffi::c_char) as LPWSTR;
    ret = FtpRenameFileW(hFtpSession, lpwzSrc as LPCWSTR, lpwzDest as LPCWSTR);
    free(lpwzSrc as *mut ::core::ffi::c_void);
    free(lpwzDest as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn AsyncFtpRenameFileProc(hdr: *mut task_header_t) {
    let task: *mut rename_file_task_t = hdr as *mut rename_file_task_t;
    let session: *mut ftp_session_t = (*task).hdr.hdr as *mut ftp_session_t;
    TRACE!("%p\n", session);
    FTP_FtpRenameFileW(
        session,
        (*task).src_file as LPCWSTR,
        (*task).dst_file as LPCWSTR,
    );
    free((*task).src_file as *mut core::ffi::c_void);
    free((*task).dst_file as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn FtpRenameFileW(hFtpSession: HINTERNET, lpszSrc: LPCWSTR, lpszDest: LPCWSTR) -> BOOL {
    let mut lpwfs: *mut ftp_session_t = ::core::ptr::null_mut::<ftp_session_t>();
    let mut hIC: *mut appinfo_t = ::core::ptr::null_mut::<appinfo_t>();
    let mut r: BOOL = (FALSE as i32);

    lpwfs = get_handle_object(hFtpSession) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    'lend: {
        if WH_HFTPSESSION as ::core::ffi::c_uint != (*lpwfs).hdr.htype as ::core::ffi::c_uint {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }

        if lpszSrc.is_null() || lpszDest.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            break 'lend;
        }

        hIC = (*lpwfs).lpAppInfo;
        if ((*hIC).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD)) != 0 {
            let mut task: *mut rename_file_task_t = ::core::ptr::null_mut::<rename_file_task_t>();

            task = alloc_async_task(
                &raw mut (*lpwfs).hdr,
                Some(AsyncFtpRenameFileProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                ::core::mem::size_of::<rename_file_task_t>() as size_t,
            ) as *mut rename_file_task_t;
            (*task).src_file = wcsdup(lpszSrc as *const wchar_t) as *mut WCHAR;
            (*task).dst_file = wcsdup(lpszDest as *const wchar_t) as *mut WCHAR;

            r = res_to_le(INTERNET_AsyncCall(&raw mut (*task).hdr));
        } else {
            r = FTP_FtpRenameFileW(lpwfs, lpszSrc, lpszDest);
        }
    }

    WININET_Release(&raw mut (*lpwfs).hdr);

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn FTP_FtpRenameFileW(lpwfs: *mut ftp_session_t, lpszSrc: LPCWSTR, lpszDest: LPCWSTR) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();

    TRACE!("\n");

    /* Clear any error information */
    INTERNET_SetLastError(0 as DWORD);

    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_RNFR,
            lpszSrc,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode == 350 {
            if FTP_SendCommand(
                (*lpwfs).sndSocket as INT,
                FTP_CMD_RNTO,
                lpszDest,
                None,
                core::ptr::null_mut(),
                0,
            ) == 0
            {
                break 'lend;
            }

            nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        }

        if nResCode == 250 {
            bSuccess = (TRUE as i32);
        } else {
            FTP_SetResponseError(nResCode as DWORD);
        }
    }

    hIC = (*lpwfs).lpAppInfo;
    if ((*hIC).hdr.dwFlags & (INTERNET_FLAG_ASYNC as DWORD)) != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = core::mem::zeroed();

        iar.dwResult = bSuccess as DWORD as DWORD_PTR;
        iar.dwError = if bSuccess != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            INTERNET_GetLastError()
        };
        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*lpwfs).hdr),
            (*lpwfs).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    return bSuccess;
}

#[no_mangle]
pub unsafe extern "system" fn FtpCommandA(
    mut hConnect: HINTERNET,
    mut fExpectResponse: BOOL,
    mut dwFlags: DWORD,
    mut lpszCommand: LPCSTR,
    mut dwContext: DWORD_PTR,
    mut phFtpCommand: *mut HINTERNET,
) -> BOOL {
    let mut r: BOOL = 0;
    let mut cmdW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("%p %d 0x%08lx %s 0x%08Ix %p\n", hConnect, fExpectResponse, dwFlags, debugstr_a(lpszCommand as *const ::core::ffi::c_char), dwContext, phFtpCommand);
    if fExpectResponse != 0 {
        WINE_FIXME!("data connection not supported\n");
        return (FALSE) as BOOL;
    }
    if lpszCommand.is_null()
        || *lpszCommand.offset(0 as isize) == 0
    {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    cmdW = strdupAtoW(lpszCommand as *const ::core::ffi::c_char);
    if cmdW.is_null() {
        INTERNET_SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return (FALSE) as BOOL;
    }
    r = FtpCommandW(
        hConnect,
        fExpectResponse,
        dwFlags,
        cmdW as LPCWSTR,
        dwContext,
        phFtpCommand,
    );
    free(cmdW as *mut ::core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn FtpCommandW(
    hConnect: HINTERNET,
    fExpectResponse: BOOL,
    dwFlags: DWORD,
    lpszCommand: LPCWSTR,
    dwContext: DWORD_PTR,
    phFtpCommand: *mut HINTERNET,
) -> BOOL {
    let mut r: BOOL = (FALSE as i32);
    let mut lpwfs: *mut ftp_session_t = ::core::ptr::null_mut::<ftp_session_t>();
    let mut cmd: LPSTR = ::core::ptr::null_mut::<CHAR>();
    let mut len: DWORD = 0;
    let mut nBytesSent: DWORD = 0;
    let mut nResCode: INT = 0;
    let mut nRC: INT = 0;

    TRACE!(
        "%p %d 0x%08lx %s 0x%08Ix %p\n",
        hConnect,
        fExpectResponse,
        dwFlags,
        debugstr_w(lpszCommand as *const WCHAR),
        dwContext,
        phFtpCommand
    );

    if lpszCommand.is_null() || *lpszCommand.offset(0 as isize) == 0 {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    if fExpectResponse != 0 {
        FIXME!("data connection not supported\n");
        return (FALSE) as BOOL;
    }

    lpwfs = get_handle_object(hConnect) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    'lend: {
        if WH_HFTPSESSION as DWORD != (*lpwfs).hdr.htype as DWORD {
            INTERNET_SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }

        if !(*lpwfs).download_in_progress.is_null() {
            INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS as DWORD);
            break 'lend;
        }

        len = (WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            lpszCommand,
            -1 as INT,
            ::core::ptr::null_mut::<CHAR>(),
            0 as INT,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        ) as size_t)
            .wrapping_add(strlen(b"\r\n\0".as_ptr() as *const CHAR) as size_t)
            as DWORD;

        cmd = malloc(len as size_t) as LPSTR;
        if !cmd.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                lpszCommand,
                -1 as INT,
                cmd,
                len as INT,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            INTERNET_SetLastError(ERROR_OUTOFMEMORY as DWORD);
            break 'lend;
        }

        strcat(cmd as *mut ::core::ffi::c_char, b"\r\n\0".as_ptr() as *const CHAR);
        len = len.wrapping_sub(1);

        TRACE!(
            "Sending (%s) len(%ld)\n",
            debugstr_a(cmd as *const ::core::ffi::c_char),
            len
        );

        while nBytesSent < len && nRC != -1 {
            nRC = sock_send(
                (*lpwfs).sndSocket,
                cmd.offset(nBytesSent as isize) as *const ::core::ffi::c_void,
                len.wrapping_sub(nBytesSent) as size_t,
                0 as INT,
            ) as INT;
            if nRC != -1 {
                nBytesSent = nBytesSent.wrapping_add(nRC as DWORD);
                TRACE!("Sent %d bytes\n", nRC);
            }
        }

        if nBytesSent != 0 {
            nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
            if nResCode > 0 && nResCode < 400 {
                r = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    WININET_Release(::core::ptr::addr_of_mut!((*lpwfs).hdr));
    free(cmd as *mut ::core::ffi::c_void);
    return r;
}

unsafe extern "C" fn FTPSESSION_Destroy(hdr: *mut object_header_t) {
    let lpwfs: *mut ftp_session_t = hdr as *mut ftp_session_t;
    TRACE!("\n");

    WININET_Release(core::ptr::addr_of_mut!((*(*lpwfs).lpAppInfo).hdr));

    free((*lpwfs).lpszPassword as *mut core::ffi::c_void);
    free((*lpwfs).lpszUserName as *mut core::ffi::c_void);
    free((*lpwfs).servername as *mut core::ffi::c_void);
}

unsafe extern "C" fn FTPSESSION_CloseConnection(mut hdr: *mut object_header_t) {
    let mut lpwfs: *mut ftp_session_t = hdr as *mut ftp_session_t;
    TRACE!("%p\n", hdr);
    INTERNET_SendCallback(
        &raw mut (*lpwfs).hdr,
        (*lpwfs).hdr.dwContext,
        INTERNET_STATUS_CLOSING_CONNECTION as DWORD,
        0 as LPVOID,
        0 as DWORD,
    );
    if !(*lpwfs).download_in_progress.is_null() {
        (*(*lpwfs).download_in_progress).session_deleted = TRUE as BOOL;
    }
    if (*lpwfs).sndSocket != -1 {
        closesocket((*lpwfs).sndSocket as SOCKET);
    }
    if (*lpwfs).lstnSocket != -1 {
        closesocket((*lpwfs).lstnSocket as SOCKET);
    }
    if (*lpwfs).pasvSocket != -1 {
        closesocket((*lpwfs).pasvSocket as SOCKET);
    }
    INTERNET_SendCallback(
        &raw mut (*lpwfs).hdr,
        (*lpwfs).hdr.dwContext,
        INTERNET_STATUS_CONNECTION_CLOSED as DWORD,
        0 as LPVOID,
        0 as DWORD,
    );
}

unsafe extern "C" fn FTPSESSION_QueryOption(hdr: *mut object_header_t, option: DWORD, buffer: *mut core::ffi::c_void, size: *mut DWORD, unicode: BOOL) -> DWORD {
    match option {
        INTERNET_OPTION_HANDLE_TYPE => {
            TRACE!("INTERNET_OPTION_HANDLE_TYPE\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<DWORD>() as DWORD;
            *(buffer as *mut DWORD) = INTERNET_HANDLE_TYPE_CONNECT_FTP as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        _ => {}
    }

    return INET_QueryOption(hdr, option, buffer, size, unicode);
}

#[no_mangle]
pub unsafe extern "C" fn FTP_Connect(hIC: *mut appinfo_t, lpszServerName: LPCWSTR, nServerPort: INTERNET_PORT, lpszUserName: LPCWSTR, lpszPassword: LPCWSTR, dwFlags: DWORD, dwContext: DWORD_PTR, dwInternalFlags: DWORD) -> HINTERNET {
    let mut socketAddr: sockaddr_in = core::mem::zeroed();
    let mut nsocket: INT = -1;
    let mut sock_namelen: socklen_t;
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut lpwfs: *mut ftp_session_t = core::ptr::null_mut();
    let mut szaddr: [c_char; (INET6_ADDRSTRLEN as _)] = [0; (INET6_ADDRSTRLEN as _)];

    assert!((*hIC).hdr.htype == WH_HINIT);

    if (lpszUserName.is_null() || *lpszUserName == 0)
        && !lpszPassword.is_null()
        && *lpszPassword != 0
    {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }

    lpwfs = alloc_object(
        core::ptr::addr_of_mut!((*hIC).hdr),
        core::ptr::addr_of!(FTPSESSIONVtbl),
        core::mem::size_of::<ftp_session_t>(),
    ) as *mut ftp_session_t;
    if lpwfs.is_null() {
        INTERNET_SetLastError(ERROR_OUTOFMEMORY);
        return core::ptr::null_mut();
    }

    if nServerPort == (INTERNET_INVALID_PORT_NUMBER as INTERNET_PORT) {
        (*lpwfs).serverport = (INTERNET_DEFAULT_FTP_PORT as u16);
    } else {
        (*lpwfs).serverport = nServerPort;
    }

    (*lpwfs).hdr.htype = WH_HFTPSESSION;
    (*lpwfs).hdr.dwFlags = dwFlags;
    (*lpwfs).hdr.dwContext = dwContext;
    (*lpwfs).hdr.dwInternalFlags |= dwInternalFlags;
    (*lpwfs).download_in_progress = core::ptr::null_mut();
    (*lpwfs).sndSocket = -1;
    (*lpwfs).lstnSocket = -1;
    (*lpwfs).pasvSocket = -1;

    WININET_AddRef(core::ptr::addr_of_mut!((*hIC).hdr));
    (*lpwfs).lpAppInfo = hIC;
    list_add_head(
        core::ptr::addr_of_mut!((*hIC).hdr.children),
        core::ptr::addr_of_mut!((*lpwfs).hdr.entry),
    );

    if !(*hIC).proxy.is_null() && (*hIC).accessType == INTERNET_OPEN_TYPE_PROXY {
        if !wcschr((*hIC).proxy as *const wchar_t, ' ' as wchar_t).is_null() {
            FIXME!("Several proxies not implemented.\n");
        }
        if !(*hIC).proxyBypass.is_null() {
            FIXME!("Proxy bypass is ignored.\n");
        }
    }

    if lpszUserName.is_null() || *lpszUserName.offset(0 as isize) == 0 {
        let mut key: HKEY = core::ptr::null_mut();
        let mut szPassword: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut len: DWORD = (MAX_PATH * (core::mem::size_of::<WCHAR>()) as u32) as DWORD;

        (*lpwfs).lpszUserName = wcsdup(RUSTCONV_WSTR_5B4354824105.as_ptr()) as LPWSTR;

        RegOpenKeyW(HKEY_CURRENT_USER, RUSTCONV_WSTR_0E96F6B8188A.as_ptr(), &mut key);
        if RegQueryValueExW(
            key,
            RUSTCONV_WSTR_0DE6F59B9218.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            szPassword.as_mut_ptr() as LPBYTE,
            &mut len,
        ) != 0
        {
            /* Nothing in the registry, get the username and use that as the password */
            if GetUserNameW(szPassword.as_mut_ptr(), &mut len) == 0 {
                /* Should never get here, but use an empty password as failsafe */
                lstrcpyW(szPassword.as_mut_ptr(), RUSTCONV_WSTR_96A296D224F2.as_ptr());
            }
        }
        RegCloseKey(key);

        (*lpwfs).lpszPassword = wcsdup(szPassword.as_mut_ptr()) as LPWSTR;
    } else {
        (*lpwfs).lpszUserName = wcsdup(lpszUserName) as LPWSTR;
        (*lpwfs).lpszPassword = wcsdup(if !lpszPassword.is_null() {
            lpszPassword
        } else {
            RUSTCONV_WSTR_96A296D224F2.as_ptr()
        }) as LPWSTR;
    }
    (*lpwfs).servername = wcsdup(lpszServerName) as LPWSTR;

    /* Don't send a handle created callback if this handle was created with InternetOpenUrl */
    if (*lpwfs).hdr.dwInternalFlags & INET_OPENURL == 0 {
        let mut iar: INTERNET_ASYNC_RESULT = core::mem::zeroed();

        iar.dwResult = (*lpwfs).hdr.hInternet as DWORD_PTR;
        iar.dwError = ERROR_SUCCESS;

        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*hIC).hdr),
            dwContext,
            INTERNET_STATUS_HANDLE_CREATED,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*hIC).hdr),
        dwContext,
        INTERNET_STATUS_RESOLVING_NAME,
        (lpszServerName as LPWSTR).cast(),
        ((lstrlenW(lpszServerName) + 1) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD,
    );

    sock_namelen = core::mem::size_of::<sockaddr_in>() as socklen_t;
    'lerror: {
        if GetAddress(
            lpszServerName,
            (*lpwfs).serverport,
            core::ptr::addr_of_mut!(socketAddr) as *mut SOCKADDR,
            core::ptr::addr_of_mut!(sock_namelen),
            szaddr.as_mut_ptr(),
        ) == 0
        {
            INTERNET_SetLastError(ERROR_INTERNET_NAME_NOT_RESOLVED);
            break 'lerror;
        }

        if (socketAddr.sin_family as INT) != (AF_INET as i32) {
            WARN!("unsupported address family %d\n", socketAddr.sin_family as INT);
            INTERNET_SetLastError(ERROR_INTERNET_CANNOT_CONNECT);
            break 'lerror;
        }

        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*hIC).hdr),
            dwContext,
            INTERNET_STATUS_NAME_RESOLVED,
            szaddr.as_mut_ptr() as LPVOID,
            (strlen(szaddr.as_ptr()) + 1) as DWORD,
        );

        init_winsock();
        nsocket = (socket(
            (AF_INET as i32),
            (SOCK_STREAM as i32),
            0,
        )) as i32;
        if nsocket == -1 {
            INTERNET_SetLastError(ERROR_INTERNET_CANNOT_CONNECT);
            break 'lerror;
        }

        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*hIC).hdr),
            dwContext,
            INTERNET_STATUS_CONNECTING_TO_SERVER,
            szaddr.as_mut_ptr() as LPVOID,
            (strlen(szaddr.as_ptr()) + 1) as DWORD,
        );

        if connect(
            (nsocket) as SOCKET,
            core::ptr::addr_of_mut!(socketAddr) as *mut sockaddr,
            sock_namelen,
        ) < 0
        {
            ERR!("Unable to connect (%d)\n", WSAGetLastError());
            INTERNET_SetLastError(ERROR_INTERNET_CANNOT_CONNECT);
            closesocket((nsocket) as SOCKET);
        } else {
            (*lpwfs).sndSocket = nsocket;
            INTERNET_SendCallback(
                core::ptr::addr_of_mut!((*hIC).hdr),
                dwContext,
                INTERNET_STATUS_CONNECTED_TO_SERVER,
                szaddr.as_mut_ptr() as LPVOID,
                (strlen(szaddr.as_ptr()) + 1) as DWORD,
            );

            sock_namelen = core::mem::size_of::<sockaddr_in>() as socklen_t;
            getsockname(
                (nsocket) as SOCKET,
                core::ptr::addr_of_mut!((*lpwfs).socketAddress) as *mut sockaddr,
                core::ptr::addr_of_mut!(sock_namelen),
            );

            if FTP_ConnectToHost(lpwfs) != 0 {
                bSuccess = (TRUE as i32);
            }
        }
    }

    if bSuccess == 0 {
        WININET_Release(core::ptr::addr_of_mut!((*lpwfs).hdr));
        return core::ptr::null_mut();
    }

    (*lpwfs).hdr.hInternet
}

unsafe extern "C" fn FTP_ConnectToHost(lpwfs: *mut ftp_session_t) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);

    'lend: {
        FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);

        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_USER,
            (*lpwfs).lpszUserName as LPCWSTR,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            /* Login successful... */
            if nResCode == 230 {
                bSuccess = (TRUE as i32);
            }
            /* User name okay, need password... */
            else if nResCode == 331 {
                bSuccess = FTP_SendPassword(lpwfs);
            }
            /* Need account for login... */
            else if nResCode == 332 {
                bSuccess = FTP_SendAccount(lpwfs);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_GetNextLine(nSocket: INT, dwLen: LPDWORD) -> LPSTR {
    let mut tv: timeval = timeval {
        tv_sec: RESPONSE_TIMEOUT as LONG,
        tv_usec: 0 as LONG,
    };
    let mut set: fd_set = core::mem::zeroed();
    let mut nRecv: INT = 0;
    let mut lpszBuffer: LPSTR = INTERNET_GetResponseBuffer();

    FD_ZERO!(&raw mut set);
    FD_SET!(nSocket, &raw mut set);

    while nRecv < (MAX_REPLY_LEN as INT) {
        if select(
            nSocket + 1,
            &raw mut set,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &raw mut tv,
        ) > 0
        {
            if sock_recv(
                nSocket,
                lpszBuffer.offset(nRecv as isize) as *mut CHAR as *mut core::ffi::c_void,
                1,
                0,
            ) <= 0
            {
                INTERNET_SetLastError(ERROR_FTP_TRANSFER_IN_PROGRESS);
                return core::ptr::null_mut();
            }

            if *lpszBuffer.offset(nRecv as isize) == b'\n' as CHAR {
                *lpszBuffer.offset(nRecv as isize) = b'\0' as CHAR;
                *dwLen = (nRecv - 1) as DWORD;
                return lpszBuffer;
            }
            if *lpszBuffer.offset(nRecv as isize) != b'\r' as CHAR {
                nRecv += 1;
            }
        } else {
            INTERNET_SetLastError(ERROR_INTERNET_TIMEOUT);
            return core::ptr::null_mut();
        }
    }

    return core::ptr::null_mut();
}

unsafe extern "C" fn FTP_SendCommandA(
    mut nSocket: INT,
    mut ftpCmd: FTP_COMMAND,
    mut lpszParam: LPCSTR,
    mut lpfnStatusCB: INTERNET_STATUS_CALLBACK,
    mut hdr: *mut object_header_t,
    mut dwContext: DWORD_PTR,
) -> BOOL {
    let mut len: DWORD = 0;
    let mut buf: *mut CHAR = core::ptr::null_mut();
    let mut nBytesSent: DWORD = 0;
    let mut nRC: i32 = 0;
    let mut dwParamLen: DWORD = 0;

    WINE_TRACE!("%d: (%s) %d\n", ftpCmd as u32, debugstr_a(lpszParam as *const i8), nSocket);

    if (lpfnStatusCB).map_or(0, |f| f as usize) as usize != 0 {
        (lpfnStatusCB.unwrap_unchecked())(
            (*hdr).hInternet,
            dwContext,
            INTERNET_STATUS_SENDING_REQUEST,
            core::ptr::null_mut(),
            0,
        );
    }

    dwParamLen = if !lpszParam.is_null() {
        (strlen(lpszParam as *const i8) as DWORD).wrapping_add(1)
    } else {
        0
    };
    len = dwParamLen
        .wrapping_add(strlen(szFtpCommands[ftpCmd as usize]) as DWORD)
        .wrapping_add(strlen(szCRLF.as_ptr()) as DWORD);
    buf = malloc(len.wrapping_add(1) as usize) as *mut CHAR;
    if buf.is_null() {
        INTERNET_SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return (FALSE) as BOOL;
    }
    sprintf(
        buf as *mut i8,
        b"%s%s%s%s\0".as_ptr() as *const i8,
        szFtpCommands[ftpCmd as usize],
        if dwParamLen != 0 {
            b" \0".as_ptr() as *const i8
        } else {
            b"\0".as_ptr() as *const i8
        },
        if dwParamLen != 0 {
            lpszParam as *const i8
        } else {
            b"\0".as_ptr() as *const i8
        },
        szCRLF.as_ptr(),
    );

    WINE_TRACE!("Sending (%s) len(%ld)\n", debugstr_a(buf as *const i8), len);

    while nBytesSent < len && nRC != -(1) {
        nRC = sock_send(
            nSocket,
            buf.offset(nBytesSent as isize) as *const core::ffi::c_void,
            len.wrapping_sub(nBytesSent) as usize,
            0,
        );
        nBytesSent = nBytesSent.wrapping_add(nRC as DWORD);
    }
    free(buf as *mut core::ffi::c_void);

    if (lpfnStatusCB).map_or(0, |f| f as usize) as usize != 0 {
        (lpfnStatusCB.unwrap_unchecked())(
            (*hdr).hInternet,
            dwContext,
            INTERNET_STATUS_REQUEST_SENT,
            core::ptr::addr_of_mut!(nBytesSent) as LPVOID,
            core::mem::size_of::<DWORD>() as DWORD,
        );
    }

    WINE_TRACE!("Sent %ld bytes\n", nBytesSent);

    return (nRC != -(1)) as i32;
}

unsafe extern "C" fn FTP_SendCommand(
    nSocket: INT,
    ftpCmd: FTP_COMMAND,
    lpszParam: LPCWSTR,
    lpfnStatusCB: INTERNET_STATUS_CALLBACK,
    hdr: *mut object_header_t,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut lpszParamA: *mut ::core::ffi::c_char = strdupWtoA(lpszParam as *const WCHAR);
    ret = FTP_SendCommandA(
        nSocket,
        ftpCmd,
        lpszParamA as LPCSTR,
        lpfnStatusCB,
        hdr,
        dwContext,
    );
    free(lpszParamA as *mut ::core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn FTP_ReceiveResponse(lpwfs: *mut ftp_session_t, dwContext: DWORD_PTR) -> INT {
    let lpszResponse: LPSTR = INTERNET_GetResponseBuffer();
    let mut nRecv: DWORD = 0;
    let mut rc: INT = 0 as INT;
    let mut firstprefix: [::core::ffi::c_char; 5 as usize] =
        [0 as ::core::ffi::c_char; 5 as usize];
    let mut multiline: BOOL = FALSE as BOOL;

    INTERNET_SendCallback(
        core::ptr::addr_of_mut!((*lpwfs).hdr),
        dwContext,
        INTERNET_STATUS_RECEIVING_RESPONSE as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
    );

    'lerror: {
        while 1 != 0 {
            if FTP_GetNextLine(
                (*lpwfs).sndSocket as INT,
                core::ptr::addr_of_mut!(nRecv),
            )
            .is_null()
            {
                break 'lerror;
            }

            if nRecv >= 3 as DWORD {
                if multiline == 0 {
                    if *lpszResponse.add(3 as usize) as ::core::ffi::c_int
                        != '-' as ::core::ffi::c_int
                    {
                        break;
                    } else {
                        /* Start of multiline response.  Loop until we get "nnn " */
                        multiline = TRUE as BOOL;
                        memcpy(
                            (firstprefix.as_mut_ptr()).cast(),
                            lpszResponse as *const ::core::ffi::c_void,
                            3 as usize,
                        );
                        firstprefix[3 as usize] = ' ' as ::core::ffi::c_char;
                        firstprefix[4 as usize] = '\0' as ::core::ffi::c_char;
                    }
                } else {
                    if memcmp(
                        (firstprefix.as_ptr()).cast(),
                        lpszResponse as *const ::core::ffi::c_void,
                        4 as usize,
                    ) == 0
                    {
                        break;
                    }
                }
            }
        }

        if nRecv >= 3 as DWORD {
            rc = atoi(lpszResponse) as INT;

            INTERNET_SendCallback(
                core::ptr::addr_of_mut!((*lpwfs).hdr),
                dwContext,
                INTERNET_STATUS_RESPONSE_RECEIVED as DWORD,
                core::ptr::addr_of_mut!(nRecv) as LPVOID,
                ::core::mem::size_of::<DWORD>() as DWORD,
            );
        }
    }

    TRACE!("return %d\n", rc);
    return rc;
}

unsafe extern "C" fn FTP_SendPassword(mut lpwfs: *mut ftp_session_t) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);
    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_PASS,
            (*lpwfs).lpszPassword as LPCWSTR,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            /* Login successful... */
            if nResCode == 230 {
                bSuccess = (TRUE as i32);
            }
            /* Command not implemented, superfluous at the server site... */
            /* Need account for login... */
            else if nResCode == 332 {
                bSuccess = FTP_SendAccount(lpwfs);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }
    WINE_TRACE!("Returning %d\n", bSuccess);
    return bSuccess;
}

unsafe extern "C" fn FTP_SendAccount(lpwfs: *mut ftp_session_t) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);

    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket,
            FTP_CMD_ACCT,
            RUSTCONV_WSTR_6AA7DC65BB13.as_ptr(),
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            bSuccess = (TRUE as i32);
        } else {
            FTP_SetResponseError(nResCode as DWORD);
        }
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_SendStore(lpwfs: *mut ftp_session_t, lpszRemoteFile: LPCWSTR, dwType: DWORD) -> BOOL {
    let mut nResCode: INT;
    let mut bSuccess: BOOL = (FALSE as i32);

    'lend: {
        if FTP_InitListenSocket(lpwfs) == 0 {
            break 'lend;
        }

        if FTP_SendType(lpwfs, dwType) == 0 {
            break 'lend;
        }

        if FTP_SendPortOrPasv(lpwfs) == 0 {
            break 'lend;
        }

        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_STOR,
            lpszRemoteFile,
            None,
            0 as *mut object_header_t,
            0 as DWORD_PTR,
        ) == 0
        {
            break 'lend;
        }
        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 150 || nResCode == 125 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    if bSuccess == 0 && (*lpwfs).lstnSocket != -1 {
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -1;
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_InitListenSocket(lpwfs: *mut ftp_session_t) -> BOOL {
    let mut bSuccess: BOOL = (FALSE as i32);
    let mut namelen: socklen_t = ::core::mem::size_of::<sockaddr_in>() as socklen_t;
    WINE_TRACE!("\n");
    init_winsock();
    (*lpwfs).lstnSocket = (socket(
        (AF_INET as i32),
        (SOCK_STREAM as i32),
        0,
    )) as i32;
    'lend: {
        if (*lpwfs).lstnSocket == -1 {
            WINE_TRACE!("Unable to create listening socket\n");
            break 'lend;
        }

        /* We obtain our ip addr from the name of the command channel socket */
        (*lpwfs).lstnSocketAddress = (*lpwfs).socketAddress;

        /* and get the system to assign us a port */
        (*lpwfs).lstnSocketAddress.sin_port = htons(0) as USHORT;

        if bind(
            (*lpwfs).lstnSocket as SOCKET,
            &raw mut (*lpwfs).lstnSocketAddress as *mut sockaddr,
            ::core::mem::size_of::<sockaddr_in>() as ::core::ffi::c_int,
        ) == -1
        {
            WINE_TRACE!("Unable to bind socket\n");
            break 'lend;
        }

        if listen(((*lpwfs).lstnSocket) as SOCKET, MAX_BACKLOG)
            == -1
        {
            WINE_TRACE!("listen failed\n");
            break 'lend;
        }

        if getsockname(
            (*lpwfs).lstnSocket as SOCKET,
            &raw mut (*lpwfs).lstnSocketAddress as *mut sockaddr,
            &raw mut namelen,
        ) != -1
        {
            bSuccess = (TRUE as i32);
        }
    }

    if bSuccess == 0 && (*lpwfs).lstnSocket != -1 {
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -1;
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_SendType(lpwfs: *mut ftp_session_t, dwType: DWORD) -> BOOL {
    let mut nResCode: INT = 0;
    let mut type_0: [WCHAR; 2] = [0x0049u16, 0x0000];
    let mut bSuccess: BOOL = (FALSE as i32);
    'lend: {
        if (dwType & (INTERNET_FLAG_TRANSFER_ASCII as DWORD)) != 0 {
            type_0[0 as usize] = 'A' as WCHAR;
        }

        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_TYPE,
            core::ptr::addr_of_mut!(type_0) as *mut WCHAR as LPCWSTR,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = (FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext) as INT
            / 100) as INT;
        if nResCode != 0 {
            if nResCode == 2 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }
    return bSuccess;
}

unsafe extern "C" fn FTP_SendPort(lpwfs: *mut ftp_session_t) -> BOOL {
    let mut nResCode: INT;
    let mut szIPAddress: [WCHAR; 64] = [0; 64];
    let mut bSuccess: BOOL = (FALSE as i32);

    _snwprintf(
        core::ptr::addr_of_mut!(szIPAddress) as *mut WCHAR,
        ARRAY_SIZE!(szIPAddress) as usize,
        RUSTCONV_WSTR_4930A4C8C5DF.as_ptr(),
        (*lpwfs).lstnSocketAddress.sin_addr.S_un.S_addr & 0x000000FF,
        ((*lpwfs).lstnSocketAddress.sin_addr.S_un.S_addr & 0x0000FF00) >> 8,
        ((*lpwfs).lstnSocketAddress.sin_addr.S_un.S_addr & 0x00FF0000) >> 16,
        ((*lpwfs).lstnSocketAddress.sin_addr.S_un.S_addr & 0xFF000000) >> 24,
        ((*lpwfs).lstnSocketAddress.sin_port & 0xFF) as ::core::ffi::c_int,
        (((*lpwfs).lstnSocketAddress.sin_port & 0xFF00) >> 8) as ::core::ffi::c_int,
    );

    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket,
            FTP_CMD_PORT,
            core::ptr::addr_of_mut!(szIPAddress) as *mut WCHAR as LPCWSTR,
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 200 {
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError((nResCode) as DWORD);
            }
        }
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_DoPassive(lpwfs: *mut ftp_session_t) -> BOOL {
    let mut nResCode: INT = 0;
    let mut bSuccess: BOOL = (FALSE as i32);

    TRACE!("\n");
    'lend: {
        if FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_PASV,
            core::ptr::null::<WCHAR>(),
            None,
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 0 {
            if nResCode == 227 {
                let lpszResponseBuffer: LPSTR = INTERNET_GetResponseBuffer();
                let mut p: LPSTR = core::ptr::null_mut::<CHAR>();
                let mut f: [::core::ffi::c_int; 6] =
                    [0; 6];
                let mut i: ::core::ffi::c_int = 0;
                let mut pAddr: *mut ::core::ffi::c_char =
                    core::ptr::null_mut::<::core::ffi::c_char>();
                let mut pPort: *mut ::core::ffi::c_char =
                    core::ptr::null_mut::<::core::ffi::c_char>();
                let mut nsocket: INT = -1;
                let mut dataSocketAddress: sockaddr_in = core::mem::zeroed();

                p = lpszResponseBuffer.offset(4 as isize); /* skip status code */
                while *p as ::core::ffi::c_int != '\0' as ::core::ffi::c_int
                    && ((*p as ::core::ffi::c_int) < '0' as ::core::ffi::c_int
                        || *p as ::core::ffi::c_int > '9' as ::core::ffi::c_int)
                {
                    p = p.offset(1);
                }

                if *p as ::core::ffi::c_int == '\0' as ::core::ffi::c_int {
                    ERR!("no address found in response, aborting\n");
                    break 'lend;
                }

                if sscanf(
                    p as *const ::core::ffi::c_char,
                    b"%d,%d,%d,%d,%d,%d\0".as_ptr() as *const ::core::ffi::c_char,
                    core::ptr::addr_of_mut!(f[0]),
                    core::ptr::addr_of_mut!(f[1]),
                    core::ptr::addr_of_mut!(f[2]),
                    core::ptr::addr_of_mut!(f[3]),
                    core::ptr::addr_of_mut!(f[4]),
                    core::ptr::addr_of_mut!(f[5]),
                ) != 6
                {
                    ERR!("unknown response address format '%s', aborting\n", p);
                    break 'lend;
                }
                i = 0;
                while i < 6 {
                    f[i as usize] = f[i as usize] & 0xff;
                    i += 1;
                }

                dataSocketAddress = (*lpwfs).socketAddress;
                pAddr = core::ptr::addr_of_mut!(dataSocketAddress.sin_addr.S_un.S_addr)
                    as *mut ::core::ffi::c_char;
                pPort = core::ptr::addr_of_mut!(dataSocketAddress.sin_port)
                    as *mut ::core::ffi::c_char;
                *pAddr.offset(0 as isize) =
                    f[0 as usize] as ::core::ffi::c_char;
                *pAddr.offset(1 as isize) =
                    f[1 as usize] as ::core::ffi::c_char;
                *pAddr.offset(2 as isize) =
                    f[2 as usize] as ::core::ffi::c_char;
                *pAddr.offset(3 as isize) =
                    f[3 as usize] as ::core::ffi::c_char;
                *pPort.offset(0 as isize) =
                    f[4 as usize] as ::core::ffi::c_char;
                *pPort.offset(1 as isize) =
                    f[5 as usize] as ::core::ffi::c_char;

                nsocket = socket(
                    (AF_INET as i32),
                    (SOCK_STREAM as i32),
                    0,
                ) as INT;
                if nsocket == -1 {
                    break 'lend;
                }

                if connect(
                    nsocket as SOCKET,
                    core::ptr::addr_of_mut!(dataSocketAddress) as *mut sockaddr,
                    core::mem::size_of::<sockaddr_in>() as ::core::ffi::c_int,
                ) != 0
                {
                    ERR!("can't connect passive FTP data port.\n");
                    closesocket(nsocket as SOCKET);
                    break 'lend;
                }
                (*lpwfs).pasvSocket = nsocket as ::core::ffi::c_int;
                bSuccess = (TRUE as i32);
            } else {
                FTP_SetResponseError(nResCode as DWORD);
            }
        }
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_SendPortOrPasv(lpwfs: *mut ftp_session_t) -> BOOL {
    if (*lpwfs).hdr.dwFlags & (INTERNET_FLAG_PASSIVE as DWORD) != 0 {
        if FTP_DoPassive(lpwfs) == 0 {
            return (FALSE) as BOOL;
        }
    } else {
        if FTP_SendPort(lpwfs) == 0 {
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn FTP_GetDataSocket(lpwfs: *mut ftp_session_t, nDataSocket: LPINT) -> BOOL {
    let mut saddr: sockaddr_in = core::mem::zeroed();
    let mut addrlen: socklen_t = core::mem::size_of::<sockaddr_in>() as socklen_t;

    if (*lpwfs).hdr.dwFlags & INTERNET_FLAG_PASSIVE != 0 {
        *nDataSocket = (*lpwfs).pasvSocket;
        (*lpwfs).pasvSocket = -1;
    } else {
        *nDataSocket = accept(
            (*lpwfs).lstnSocket as SOCKET,
            core::ptr::addr_of_mut!(saddr) as *mut sockaddr,
            core::ptr::addr_of_mut!(addrlen),
        ) as i32;
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -1;
    }
    return (*nDataSocket != -1) as BOOL;
}

unsafe extern "C" fn FTP_SendData(lpwfs: *mut ftp_session_t, nDataSocket: INT, hFile: HANDLE) -> BOOL {
    let mut fi: BY_HANDLE_FILE_INFORMATION = _BY_HANDLE_FILE_INFORMATION {
        dwFileAttributes: 0,
        ftCreationTime: _FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        },
        ftLastAccessTime: _FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        },
        ftLastWriteTime: _FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        },
        dwVolumeSerialNumber: 0,
        nFileSizeHigh: 0,
        nFileSizeLow: 0,
        nNumberOfLinks: 0,
        nFileIndexHigh: 0,
        nFileIndexLow: 0,
    };
    let mut nBytesRead: DWORD = 0;
    let mut nBytesSent: DWORD = 0;
    let mut nTotalSent: DWORD = 0;
    let mut nBytesToSend: DWORD = 0;
    let mut nLen: DWORD = 0;
    let mut nRC: ::core::ffi::c_int = 1;
    let mut s_long_time: time_t = 0;
    let mut e_long_time: time_t = 0;
    let mut nSeconds: LONG = 0;
    let mut lpszBuffer: *mut CHAR = ::core::ptr::null_mut::<CHAR>();
    WINE_TRACE!("\n");
    lpszBuffer = calloc(
        (DATA_PACKET_SIZE as size_t) as _,
        (1 as size_t) as _,
    ) as *mut CHAR;

    /* Get the size of the file. */
    GetFileInformationByHandle(hFile, core::ptr::addr_of_mut!(fi));
    ftp_time(core::ptr::addr_of_mut!(s_long_time));

    loop {
        nBytesToSend = nBytesRead.wrapping_sub(nBytesSent);

        if nBytesToSend <= 0 {
            /* Read data from file. */
            nBytesSent = 0;
            if ReadFile(
                hFile,
                lpszBuffer as PVOID,
                DATA_PACKET_SIZE as DWORD,
                core::ptr::addr_of_mut!(nBytesRead),
                core::ptr::null_mut(),
            ) == 0
            {
                ERR!("Failed reading from file\n");
            }

            if !(nBytesRead > 0) {
                break;
            }
            nBytesToSend = nBytesRead;
        }

        nLen = if (DATA_PACKET_SIZE as DWORD) < nBytesToSend {
            DATA_PACKET_SIZE as DWORD
        } else {
            nBytesToSend
        };
        nRC = sock_send(
            nDataSocket as ::core::ffi::c_int,
            lpszBuffer as *const ::core::ffi::c_void,
            nLen as size_t,
            0 as ::core::ffi::c_int,
        );

        if nRC != -1 {
            nBytesSent = nBytesSent.wrapping_add(nRC as DWORD);
            nTotalSent = nTotalSent.wrapping_add(nRC as DWORD);
        }

        /* Do some computation to display the status. */
        ftp_time(core::ptr::addr_of_mut!(e_long_time));
        nSeconds = (e_long_time - s_long_time) as LONG;
        if nSeconds / 60 > 0 {
            WINE_TRACE!("%ld bytes of %ld bytes (%ld%%) in %ld min %ld sec estimated remaining time %ld sec\n", nTotalSent, fi.nFileSizeLow, nTotalSent.wrapping_mul(100 as DWORD).wrapping_div(fi.nFileSizeLow), nSeconds / 60 as LONG, nSeconds % 60 as LONG, fi.nFileSizeLow .wrapping_sub(nTotalSent) .wrapping_mul(nSeconds as DWORD) .wrapping_div(nTotalSent));
        } else { WINE_TRACE!("%ld bytes of %ld bytes (%ld%%) in %ld sec estimated remaining time %ld sec\n", nTotalSent, fi.nFileSizeLow, nTotalSent.wrapping_mul(100 as DWORD).wrapping_div(fi.nFileSizeLow), nSeconds, fi.nFileSizeLow .wrapping_sub(nTotalSent) .wrapping_mul(nSeconds as DWORD) .wrapping_div(nTotalSent)); }

        if !(nRC != -1) {
            break;
        }
    }

    WINE_TRACE!("file transfer complete!\n");

    free(lpszBuffer as *mut ::core::ffi::c_void);
    return nTotalSent as BOOL;
}

unsafe extern "C" fn FTP_SendRetrieve(
    lpwfs: *mut ftp_session_t,
    lpszRemoteFile: LPCWSTR,
    dwType: DWORD,
) -> BOOL {
    let mut nResCode: INT = 0;
    let mut ret: BOOL = 0;
    'lend: {
        ret = FTP_InitListenSocket(lpwfs);
        if ret == 0 {
            break 'lend;
        }

        ret = FTP_SendType(lpwfs, dwType);
        if ret == 0 {
            break 'lend;
        }

        ret = FTP_SendPortOrPasv(lpwfs);
        if ret == 0 {
            break 'lend;
        }

        ret = FTP_SendCommand(
            (*lpwfs).sndSocket as INT,
            FTP_CMD_RETR,
            lpszRemoteFile,
            None,
            core::ptr::null_mut(),
            0,
        );
        if ret == 0 {
            break 'lend;
        }

        nResCode = FTP_ReceiveResponse(lpwfs, (*lpwfs).hdr.dwContext);
        if nResCode != 125 && nResCode != 150 {
            /* That means that we got an error getting the file. */
            FTP_SetResponseError(nResCode as DWORD);
            ret = (FALSE as i32);
        }
    }

    // lend:
    if ret == 0 && (*lpwfs).lstnSocket != -1 {
        closesocket((*lpwfs).lstnSocket as SOCKET);
        (*lpwfs).lstnSocket = -1;
    }

    return ret;
}

unsafe extern "C" fn FTP_RetrieveFileData(lpwfs: *mut ftp_session_t, nDataSocket: INT, hFile: HANDLE) -> BOOL {
    let mut nBytesWritten: DWORD = 0;
    let mut nRC: INT = 0;
    let mut lpszBuffer: *mut CHAR = core::ptr::null_mut::<CHAR>();

    lpszBuffer = calloc((DATA_PACKET_SIZE as size_t) as _, (1 as size_t) as _) as *mut CHAR;
    if lpszBuffer.is_null() {
        INTERNET_SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return (FALSE) as BOOL;
    }

    'recv_end: {
        while nRC != -1 {
            nRC = sock_recv(
                nDataSocket as ::core::ffi::c_int,
                lpszBuffer as *mut ::core::ffi::c_void,
                DATA_PACKET_SIZE as size_t,
                0 as ::core::ffi::c_int,
            ) as INT;
            if nRC != -1 {
                /* other side closed socket. */
                if nRC == 0 {
                    break 'recv_end;
                }
                WriteFile(
                    hFile,
                    lpszBuffer as LPCVOID,
                    nRC as DWORD,
                    core::ptr::addr_of_mut!(nBytesWritten),
                    core::ptr::null_mut::<_OVERLAPPED>(),
                );
            }
        }

        WINE_TRACE!("Data transfer complete\n");
    }

    free(lpszBuffer as *mut ::core::ffi::c_void);
    return (nRC != -1) as BOOL;
}

unsafe extern "C" fn FTPFINDNEXT_Destroy(hdr: *mut object_header_t) {
    let lpwfn: LPWININETFTPFINDNEXTW = hdr as LPWININETFTPFINDNEXTW;
    let mut i: DWORD;

    WININET_Release(core::ptr::addr_of_mut!((*(*lpwfn).lpFtpSession).hdr));

    i = 0;
    while i < (*lpwfn).size {
        free((*(*lpwfn).lpafp.offset(i as isize)).lpszName as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*lpwfn).lpafp as *mut core::ffi::c_void);
}

unsafe extern "C" fn FTPFINDNEXT_FindNextFileProc(mut find: *mut WININETFTPFINDNEXTW, mut data: LPVOID) -> DWORD {
    let mut find_data: *mut WIN32_FIND_DATAW = data as *mut WIN32_FIND_DATAW;
    let mut res: DWORD = ERROR_SUCCESS as DWORD;

    ZeroMemory!(
        find_data as *mut core::ffi::c_void,
        core::mem::size_of::<WIN32_FIND_DATAW>() as size_t,
    );

    if (*find).index < (*find).size {
        FTP_ConvertFileProp(
            (*find).lpafp.offset((*find).index as isize),
            find_data,
        );
        (*find).index = (*find).index.wrapping_add(1);
    } else {
        res = ERROR_NO_MORE_FILES as DWORD;
    }

    if (*find).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut iar: INTERNET_ASYNC_RESULT = INTERNET_ASYNC_RESULT {
            dwResult: 0,
            dwError: 0,
        };

        iar.dwResult = (res == ERROR_SUCCESS as DWORD) as DWORD_PTR;
        iar.dwError = res;

        INTERNET_SendCallback(
            core::ptr::addr_of_mut!((*find).hdr),
            (*find).hdr.dwContext,
            INTERNET_STATUS_REQUEST_COMPLETE as DWORD,
            core::ptr::addr_of_mut!(iar) as LPVOID,
            core::mem::size_of::<INTERNET_ASYNC_RESULT>() as DWORD,
        );
    }

    return res;
}

unsafe extern "C" fn FTPFINDNEXT_AsyncFindNextFileProc(hdr: *mut task_header_t) {
    let task: *mut find_next_task_t = hdr as *mut find_next_task_t;
    FTPFINDNEXT_FindNextFileProc((*task).hdr.hdr as *mut WININETFTPFINDNEXTW, (*task).find_data as LPVOID);
}

unsafe extern "C" fn FTPFINDNEXT_QueryOption(hdr: *mut object_header_t, option: DWORD, buffer: *mut core::ffi::c_void, size: *mut DWORD, unicode: BOOL) -> DWORD {
    match option {
        INTERNET_OPTION_HANDLE_TYPE => {
            TRACE!("INTERNET_OPTION_HANDLE_TYPE\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<DWORD>() as DWORD;
            *(buffer as *mut DWORD) = INTERNET_HANDLE_TYPE_FTP_FIND as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        _ => {}
    }

    return INET_QueryOption(hdr, option, buffer, size, unicode);
}

unsafe extern "C" fn FTPFINDNEXT_FindNextFileW(hdr: *mut object_header_t, data: *mut core::ffi::c_void) -> DWORD {
    let find: *mut WININETFTPFINDNEXTW = hdr as *mut WININETFTPFINDNEXTW;

    if (*(*(*find).lpFtpSession).lpAppInfo).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
        let mut task: *mut find_next_task_t = core::ptr::null_mut::<find_next_task_t>();

        task = alloc_async_task(
            core::ptr::addr_of_mut!((*find).hdr),
            Some(FTPFINDNEXT_AsyncFindNextFileProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
            core::mem::size_of::<find_next_task_t>() as usize,
        ) as *mut find_next_task_t;
        (*task).find_data = data as *mut WIN32_FIND_DATAW;

        INTERNET_AsyncCall(core::ptr::addr_of_mut!((*task).hdr));
        return ERROR_SUCCESS as DWORD;
    }

    return FTPFINDNEXT_FindNextFileProc(find, data as LPVOID);
}

unsafe extern "C" fn FTP_ReceiveFileList(
    mut lpwfs: *mut ftp_session_t,
    mut nSocket: INT,
    mut lpszSearchFile: LPCWSTR,
    mut lpFindFileData: LPWIN32_FIND_DATAW,
    mut dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut dwSize: DWORD = 0;
    let mut lpafp: LPFILEPROPERTIESW = ::core::ptr::null_mut::<FILEPROPERTIESW>();
    let mut lpwfn: LPWININETFTPFINDNEXTW = ::core::ptr::null_mut::<WININETFTPFINDNEXTW>();
    WINE_TRACE!("(%p,%d,%s,%p,%08Ix)\n", lpwfs, nSocket, debugstr_w(lpszSearchFile as *const WCHAR), lpFindFileData, dwContext);
    if FTP_ParseDirectory(
        lpwfs,
        nSocket,
        lpszSearchFile,
        &raw mut lpafp,
        &raw mut dwSize,
    ) != 0
    {
        if !lpFindFileData.is_null() {
            FTP_ConvertFileProp(lpafp, lpFindFileData);
        }
        lpwfn = alloc_object(
            &raw mut (*lpwfs).hdr,
            &raw const FTPFINDNEXTVtbl,
            ::core::mem::size_of::<WININETFTPFINDNEXTW>() as size_t,
        ) as LPWININETFTPFINDNEXTW;
        if !lpwfn.is_null() {
            (*lpwfn).hdr.htype = WH_HFTPFINDNEXT;
            (*lpwfn).hdr.dwContext = dwContext;
            (*lpwfn).index = 1;
            (*lpwfn).size = dwSize;
            (*lpwfn).lpafp = lpafp;
            WININET_AddRef(&raw mut (*lpwfs).hdr);
            (*lpwfn).lpFtpSession = lpwfs;
            list_add_head(
                &raw mut (*lpwfs).hdr.children,
                &raw mut (*lpwfn).hdr.entry,
            );
        }
    }
    WINE_TRACE!("Matched %ld files\n", dwSize);
    return if !lpwfn.is_null() {
        (*lpwfn).hdr.hInternet
    } else {
        NULL
    };
}

unsafe extern "C" fn FTP_ConvertFileProp(
    mut lpafp: LPFILEPROPERTIESW,
    mut lpFindFileData: LPWIN32_FIND_DATAW,
) -> BOOL {
    let mut bSuccess: BOOL = (FALSE as i32);

    ZeroMemory!(
        lpFindFileData as *mut ::core::ffi::c_void,
        core::mem::size_of::<WIN32_FIND_DATAW>(),
    );

    if !lpafp.is_null() {
        SystemTimeToFileTime(
            &raw mut (*lpafp).tmLastModified,
            &raw mut (*lpFindFileData).ftLastAccessTime,
        );
        (*lpFindFileData).ftLastWriteTime = (*lpFindFileData).ftLastAccessTime;
        (*lpFindFileData).ftCreationTime = (*lpFindFileData).ftLastAccessTime;

        /* Not all fields are filled in */
        (*lpFindFileData).nFileSizeHigh = 0; /* We do not handle files bigger than 0xFFFFFFFF bytes yet :-) */
        (*lpFindFileData).nFileSizeLow = (*lpafp).nSize;

        if (*lpafp).bIsDirectory != 0 {
            (*lpFindFileData).dwFileAttributes |= FILE_ATTRIBUTE_DIRECTORY;
        }

        if !(*lpafp).lpszName.is_null() {
            lstrcpynW(
                &raw mut (*lpFindFileData).cFileName as LPWSTR,
                (*lpafp).lpszName as LPCWSTR,
                (MAX_PATH as i32),
            );
        }

        bSuccess = (TRUE as i32);
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_ParseNextFile(
    mut nSocket: INT,
    mut lpszSearchFile: LPCWSTR,
    mut lpfp: LPFILEPROPERTIESW,
) -> BOOL {
    static mut szSpace: [i8; 3] = [b' ' as i8, b'\t' as i8, 0];
    let mut nBufLen: DWORD = 0;
    let mut pszLine: *mut i8 = core::ptr::null_mut();
    let mut pszToken: *mut i8 = core::ptr::null_mut();
    let mut pszTmp: *mut i8 = core::ptr::null_mut();
    let mut found: BOOL = FALSE as BOOL;
    let mut i: i32 = 0;
    (*lpfp).lpszName = core::ptr::null_mut();
    loop {
        'body: {
            pszLine = FTP_GetNextLine(nSocket, core::ptr::addr_of_mut!(nBufLen)) as *mut i8;
            if pszLine.is_null() {
                return FALSE as BOOL;
            }
            pszToken = strtok(pszLine, core::ptr::addr_of!(szSpace) as *const i8);
            /* ls format
             * <Permissions> <NoLinks> <owner>   <group> <size> <date>  <time or year> <filename>
             *
             * For instance:
             * drwx--s---     2         pcarrier  ens     512    Sep 28  1995           pcarrier
             */
            if isdigit(*pszToken.offset(0 as isize) as i32) == 0
                && 10 as usize == strlen(pszToken)
            {
                if FTP_ParsePermission(pszToken as LPCSTR, lpfp) == 0 {
                    (*lpfp).bIsDirectory = FALSE as BOOL;
                }
                i = 0 as i32;
                while i <= 3 as i32 {
                    pszToken = strtok(
                        core::ptr::null_mut(),
                        core::ptr::addr_of!(szSpace) as *const i8,
                    );
                    if pszToken.is_null() {
                        break;
                    }
                    i += 1;
                }
                if pszToken.is_null() {
                    break 'body;
                }
                if (*lpfp).bIsDirectory != 0 {
                    WINE_TRACE!("Is directory\n");
                    (*lpfp).nSize = 0 as DWORD;
                } else {
                    WINE_TRACE!("Size: %s\n", pszToken);
                    (*lpfp).nSize = atol(pszToken) as DWORD;
                }

                (*lpfp).tmLastModified.wSecond = 0 as WORD;
                (*lpfp).tmLastModified.wMinute = 0 as WORD;
                (*lpfp).tmLastModified.wHour = 0 as WORD;
                (*lpfp).tmLastModified.wDay = 0 as WORD;
                (*lpfp).tmLastModified.wMonth = 0 as WORD;
                (*lpfp).tmLastModified.wYear = 0 as WORD;

                /* Determine month */
                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                if strlen(pszToken) >= 3 as usize {
                    *pszToken.offset(3 as isize) =
                        0 as i8;
                    pszTmp = StrStrIA(
                        core::ptr::addr_of!(szMonths) as *const i8,
                        pszToken,
                    );
                    if !pszTmp.is_null() {
                        (*lpfp).tmLastModified.wMonth = ((pszTmp
                            .offset_from(core::ptr::addr_of!(szMonths) as *const i8)
                            as i64
                            / 3 as i64)
                            + 1 as i64)
                            as WORD;
                    }
                }
                /* Determine day */
                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                (*lpfp).tmLastModified.wDay = atoi(pszToken) as WORD;
                /* Determine time or year */
                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                pszTmp = strchr(pszToken, ':' as i32);
                if !pszTmp.is_null() {
                    let mut curr_time: SYSTEMTIME = core::mem::zeroed();
                    *pszTmp = 0 as i8;
                    pszTmp = pszTmp.offset(1);
                    (*lpfp).tmLastModified.wMinute = atoi(pszTmp) as WORD;
                    (*lpfp).tmLastModified.wHour = atoi(pszToken) as WORD;
                    GetLocalTime(core::ptr::addr_of_mut!(curr_time));
                    (*lpfp).tmLastModified.wYear = curr_time.wYear;
                } else {
                    (*lpfp).tmLastModified.wYear = atoi(pszToken) as WORD;
                    (*lpfp).tmLastModified.wHour = 12 as WORD;
                }

                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                (*lpfp).lpszName = strdupAtoW(pszToken) as LPWSTR;
            }
            /* NT way of parsing ... :

                    07-13-03  08:55PM       <DIR>          sakpatch
                    05-09-03  06:02PM             12656686 2003-04-21bgm_cmd_e.rgz
            */
            else if isdigit(*pszToken.offset(0 as isize) as i32) != 0
                && 8 as usize == strlen(pszToken)
            {
                let mut mon: i32 = 0;
                let mut mday: i32 = 0;
                let mut year: i32 = 0;
                let mut hour: i32 = 0;
                let mut min: i32 = 0;
                (*lpfp).permissions = 0xFFFF as u16; /* No idea, put full permission :-) */

                sscanf(
                    pszToken,
                    b"%d-%d-%d\0".as_ptr() as *const i8,
                    core::ptr::addr_of_mut!(mon),
                    core::ptr::addr_of_mut!(mday),
                    core::ptr::addr_of_mut!(year),
                );
                (*lpfp).tmLastModified.wDay = mday as WORD;
                (*lpfp).tmLastModified.wMonth = mon as WORD;
                (*lpfp).tmLastModified.wYear = year as WORD;

                /* Hacky and bad Y2K protection :-) */
                if (*lpfp).tmLastModified.wYear < 70 as WORD {
                    (*lpfp).tmLastModified.wYear += 2000 as WORD;
                }

                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                sscanf(
                    pszToken,
                    b"%d:%d\0".as_ptr() as *const i8,
                    core::ptr::addr_of_mut!(hour),
                    core::ptr::addr_of_mut!(min),
                );
                (*lpfp).tmLastModified.wHour = hour as WORD;
                (*lpfp).tmLastModified.wMinute = min as WORD;
                if (*pszToken.offset(5 as isize) == 'P' as i8)
                    && (*pszToken.offset(6 as isize) == 'M' as i8)
                {
                    (*lpfp).tmLastModified.wHour += 12 as WORD;
                }
                (*lpfp).tmLastModified.wSecond = 0 as WORD;

                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                if stricmp(pszToken, b"<DIR>\0".as_ptr() as *const i8) == 0 {
                    (*lpfp).bIsDirectory = TRUE as BOOL;
                    (*lpfp).nSize = 0 as DWORD;
                } else {
                    (*lpfp).bIsDirectory = FALSE as BOOL;
                    (*lpfp).nSize = atol(pszToken) as DWORD;
                }

                pszToken = strtok(
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(szSpace) as *const i8,
                );
                if pszToken.is_null() {
                    break 'body;
                }
                (*lpfp).lpszName = strdupAtoW(pszToken) as LPWSTR;
            }
            /* EPLF format - http://cr.yp.to/ftp/list/eplf.html */
            else {
                if *pszToken.offset(0 as isize) == '+' as i8 {
                    WINE_FIXME!("EPLF Format not implemented\n");
                }
            }

            if !(*lpfp).lpszName.is_null() {
                if lpszSearchFile.is_null()
                    || PathMatchSpecW((*lpfp).lpszName as LPCWSTR, lpszSearchFile) != 0
                {
                    found = TRUE as BOOL;
                    WINE_TRACE!("Matched: %s\n", debugstr_w((*lpfp).lpszName as *const u16));
                } else {
                    free((*lpfp).lpszName as *mut core::ffi::c_void);
                    (*lpfp).lpszName = core::ptr::null_mut();
                }
            }
        }
        if !(found == 0) {
            break;
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn FTP_ParseDirectory(
    lpwfs: *mut ftp_session_t,
    nSocket: INT,
    lpszSearchFile: LPCWSTR,
    lpafp: *mut LPFILEPROPERTIESW,
    dwfp: LPDWORD,
) -> BOOL {
    let mut bSuccess: BOOL = (TRUE as i32);
    let mut sizeFilePropArray: INT = 500;
    let mut indexFilePropArray: INT = -1;

    /* Allocate initial file properties array */
    *lpafp = calloc(
        (sizeFilePropArray as size_t) as _,
        (core::mem::size_of::<FILEPROPERTIESW>() as size_t) as _,
    ) as LPFILEPROPERTIESW;
    if (*lpafp).is_null() {
        return (FALSE) as BOOL;
    }

    loop {
        if indexFilePropArray + 1 >= sizeFilePropArray {
            let mut tmpafp: LPFILEPROPERTIESW = ::core::ptr::null_mut::<FILEPROPERTIESW>();

            tmpafp = realloc(
                *lpafp as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<FILEPROPERTIESW>() as size_t)
                    .wrapping_mul(sizeFilePropArray as size_t)
                    .wrapping_mul(2 as size_t),
            ) as LPFILEPROPERTIESW;
            if tmpafp.is_null() {
                bSuccess = (FALSE as i32);
                break;
            } else {
                memset(
                    tmpafp.offset(sizeFilePropArray as isize) as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    (::core::mem::size_of::<FILEPROPERTIESW>() as size_t)
                        .wrapping_mul(sizeFilePropArray as size_t),
                );

                *lpafp = tmpafp;
                sizeFilePropArray *= 2;
            }
        }
        indexFilePropArray += 1;
        if !(FTP_ParseNextFile(
            nSocket,
            lpszSearchFile,
            (*lpafp).offset(indexFilePropArray as isize) as LPFILEPROPERTIESW,
        ) != 0)
        {
            break;
        }
    }

    if bSuccess != 0 && indexFilePropArray != 0 {
        if indexFilePropArray < sizeFilePropArray - 1 {
            let mut tmpafp_0: LPFILEPROPERTIESW = ::core::ptr::null_mut::<FILEPROPERTIESW>();

            tmpafp_0 = realloc(
                *lpafp as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<FILEPROPERTIESW>() as size_t)
                    .wrapping_mul(indexFilePropArray as size_t),
            ) as LPFILEPROPERTIESW;
            if !tmpafp_0.is_null() {
                *lpafp = tmpafp_0;
            }
        }
        *dwfp = indexFilePropArray as DWORD;
    } else {
        free(*lpafp as *mut ::core::ffi::c_void);
        INTERNET_SetLastError(ERROR_NO_MORE_FILES as DWORD);
        bSuccess = (FALSE as i32);
    }

    return bSuccess;
}

unsafe extern "C" fn FTP_ParsePermission(
    mut lpszPermission: LPCSTR,
    mut lpfp: LPFILEPROPERTIESW,
) -> BOOL {
    let mut bSuccess: BOOL = (TRUE as i32);
    let mut nPermission: u16 = 0;
    let mut nPos: INT = 1;
    let mut nLast: INT = 9;

    if *lpszPermission as i32 != 'd' as i32
        && *lpszPermission as i32 != '-' as i32
        && *lpszPermission as i32 != 'l' as i32
    {
        bSuccess = (FALSE as i32);
        return bSuccess;
    }

    (*lpfp).bIsDirectory = (*lpszPermission as i32 == 'd' as i32) as i32 as BOOL;
    loop {
        match nPos {
            1 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(1 as isize) as i32 == 'r' as i32 {
                        1
                    } else {
                        0
                    }) << 8)) as u16;
            }
            2 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(2 as isize) as i32 == 'w' as i32 {
                        1
                    } else {
                        0
                    }) << 7)) as u16;
            }
            3 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(3 as isize) as i32 == 'x' as i32 {
                        1
                    } else {
                        0
                    }) << 6)) as u16;
            }
            4 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(4 as isize) as i32 == 'r' as i32 {
                        1
                    } else {
                        0
                    }) << 5)) as u16;
            }
            5 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(5 as isize) as i32 == 'w' as i32 {
                        1
                    } else {
                        0
                    }) << 4)) as u16;
            }
            6 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(6 as isize) as i32 == 'x' as i32 {
                        1
                    } else {
                        0
                    }) << 3)) as u16;
            }
            7 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(7 as isize) as i32 == 'r' as i32 {
                        1
                    } else {
                        0
                    }) << 2)) as u16;
            }
            8 => {
                nPermission = (nPermission as i32
                    | ((if *lpszPermission.offset(8 as isize) as i32 == 'w' as i32 {
                        1
                    } else {
                        0
                    }) << 1)) as u16;
            }
            9 => {
                nPermission = (nPermission as i32
                    | (if *lpszPermission.offset(9 as isize) as i32 == 'x' as i32 {
                        1
                    } else {
                        0
                    })) as u16;
            }
            _ => {}
        }
        nPos += 1;
        if !(nPos <= nLast) {
            break;
        }
    }

    (*lpfp).permissions = nPermission;
    return bSuccess;
}

unsafe extern "C" fn FTP_SetResponseError(dwResponse: DWORD) -> DWORD {
    let mut dwCode: DWORD = 0;

    match dwResponse {
        425 => {
            /* Cannot open data connection. */
            dwCode = ERROR_INTERNET_CANNOT_CONNECT;
        }
        426 => {
            /* Connection closed, transfer aborted. */
            dwCode = ERROR_INTERNET_CONNECTION_ABORTED;
        }
        530 => {
            /* Not logged in. Login incorrect. */
            dwCode = ERROR_INTERNET_LOGIN_FAILURE;
        }
        421
        | 450
        | 451
        | 452
        | 500
        | 501
        | 502
        | 503
        | 504
        | 532
        | 550
        | 551
        | 552
        | 553
        | _ => {
            /* Service not available, file busy, action aborted, syntax errors,
               unimplemented commands, bad sequence, missing account, file not found,
               page type unknown, storage exceeded, file name not allowed, and default. */
            dwCode = ERROR_INTERNET_EXTENDED_ERROR;
        }
    }

    INTERNET_SetLastError(dwCode);
    return dwCode;
}
