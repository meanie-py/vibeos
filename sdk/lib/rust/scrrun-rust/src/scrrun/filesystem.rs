// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_08A161513451: [u16; 12] = [
    0x0072u16, 0x0061, 0x0064, 0x0025, 0x0030, 0x0035, 0x0058, 0x002E, 0x0074, 0x006D,
    0x0070, 0x0000,
];
pub static RUSTCONV_WSTR_735FCF7BF2FC: [u16; 12] = [
    0x0025u16, 0x0064, 0x002E, 0x0025, 0x0064, 0x002E, 0x0025, 0x0064, 0x002E, 0x0025,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_77ECA80E282A: [u16; 3] = [0x002Eu16, 0x002E, 0x0000];
pub static RUSTCONV_WSTR_7F8732C542BA: [u16; 4] = [0x0041u16, 0x003A, 0x005C, 0x0000];
pub static RUSTCONV_WSTR_91C9DC2992DB: [u16; 3] = [0x005Cu16, 0x002A, 0x0000];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_C245AFF91259: [u16; 2] = [0x002Eu16, 0x0000];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];

use core::ffi::c_void;

// debugstr_w is win32macros' inline (prelude glob), never an import: the model's extern
// for it compiled and failed to link -- nothing exports it.
extern "system" {
    fn FindClose(hObject: HANDLE) -> BOOL;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut filesystem: filesystem = filesystem {
    classinfo: provideclassinfo {
        IProvideClassInfo_iface: IProvideClassInfo {
            lpVtbl: ::core::ptr::null::<IProvideClassInfoVtbl>(),
        },
        outer: ::core::ptr::null::<IUnknown>() as *mut IUnknown,
        guid: ::core::ptr::null::<GUID>(),
    },
    IFileSystem3_iface: IFileSystem3 {
        lpVtbl: ::core::ptr::null::<IFileSystem3Vtbl>(),
    },
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct filesystem {
    pub classinfo: provideclassinfo,
    pub IFileSystem3_iface: IFileSystem3,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct foldercollection {
    pub classinfo: provideclassinfo,
    pub IFolderCollection_iface: IFolderCollection,
    pub ref_: LONG,
    pub path: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct filecollection {
    pub classinfo: provideclassinfo,
    pub IFileCollection_iface: IFileCollection,
    pub ref_: LONG,
    pub path: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct drivecollection {
    pub classinfo: provideclassinfo,
    pub IDriveCollection_iface: IDriveCollection,
    pub ref_: LONG,
    pub drives: DWORD,
    pub count: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumdata_u_foldercoll {
    pub coll: *mut foldercollection,
    pub find: HANDLE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumdata_u_filecoll {
    pub coll: *mut filecollection,
    pub find: HANDLE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumdata_u_drivecoll {
    pub coll: *mut drivecollection,
    pub cur: INT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union enumdata_u {
    pub foldercoll: enumdata_u_foldercoll,
    pub filecoll: enumdata_u_filecoll,
    pub drivecoll: enumdata_u_drivecoll,}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumdata {
    pub u: enumdata_u,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumvariant {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,

    pub data: enumdata,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct drive {
    pub classinfo: provideclassinfo,
    pub IDrive_iface: IDrive,
    pub ref_: LONG,
    pub root: [WCHAR; 4],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct folder {
    pub classinfo: provideclassinfo,
    pub IFolder_iface: IFolder,
    pub ref_: LONG,
    pub path: BSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    pub classinfo: provideclassinfo,
    pub IFile_iface: IFile,
    pub ref_: LONG,

    pub path: *mut WCHAR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct textstream {
    pub classinfo: provideclassinfo,
    pub ITextStream_iface: ITextStream,
    pub ref_: LONG,

    pub mode: IOMode,
    pub unicode: BOOL,
    pub size: LARGE_INTEGER,
    pub file: HANDLE,

    pub eof: BOOL,
    pub read_buf: *mut WCHAR,
    pub read_buf_size: usize,
}

pub const IORead: i32 = 0;
pub const IOWrite: i32 = 1;

static mut __wine_dbch___default_dummy: u8 = 0;

static mut FOLDER_GET_SHORTNAME_FILE: &[u8] = b"dll/win32/scrrun/filesystem.c\0";

static mut folder_get_DateLastAccessed_FIXME_placeholder: i32 = 0;
unsafe extern "C" fn impl_from_IFileSystem3(iface: *mut IFileSystem3) -> *mut filesystem {
    return CONTAINING_RECORD!(iface, filesystem, IFileSystem3_iface);
}

unsafe extern "C" fn impl_from_IDrive(iface: *mut IDrive) -> *mut drive {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(drive, IDrive_iface)) as *mut drive;
}

unsafe extern "C" fn impl_from_IFolder(iface: *mut IFolder) -> *mut folder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(folder, IFolder_iface)) as *mut folder;
}

unsafe extern "C" fn impl_from_IFile(iface: *mut IFile) -> *mut file {
    return CONTAINING_RECORD!(iface, file, IFile_iface);
}

unsafe extern "C" fn impl_from_ITextStream(iface: *mut ITextStream) -> *mut textstream {
    return CONTAINING_RECORD!(iface, textstream, ITextStream_iface);
}

unsafe extern "C" fn impl_from_IFolderCollection(iface: *mut IFolderCollection) -> *mut foldercollection {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(foldercollection, IFolderCollection_iface)) as *mut foldercollection;
}

unsafe extern "C" fn impl_from_IFileCollection(iface: *mut IFileCollection) -> *mut filecollection {
    return (iface as *mut u8).sub(core::mem::offset_of!(filecollection, IFileCollection_iface))
        as *mut filecollection;
}

unsafe extern "C" fn impl_from_IDriveCollection(iface: *mut IDriveCollection) -> *mut drivecollection {
    return (iface as *mut u8).sub(core::mem::offset_of!(drivecollection, IDriveCollection_iface)) as *mut drivecollection;
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut enumvariant {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(enumvariant, IEnumVARIANT_iface)) as *mut enumvariant;
}

unsafe extern "C" fn create_error(err: DWORD) -> HRESULT {
    if err == ERROR_FILE_NOT_FOUND {
        return CTL_E_FILENOTFOUND;
    }
    if err == ERROR_PATH_NOT_FOUND {
        return CTL_E_PATHNOTFOUND;
    }
    if err == ERROR_ACCESS_DENIED {
        return CTL_E_PERMISSIONDENIED;
    }
    if err == ERROR_FILE_EXISTS {
        return CTL_E_FILEALREADYEXISTS;
    }
    if err == ERROR_ALREADY_EXISTS {
        return CTL_E_FILEALREADYEXISTS;
    }
    FIXME!("Unsupported error code: %ld\n", err);
    return E_FAIL;
}

unsafe extern "C" fn is_dir_data(data: *const WIN32_FIND_DATAW) -> BOOL {
    return ((((*data).dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) != 0)
        && (wcscmp(
            core::ptr::addr_of!((*data).cFileName) as *const u16,
            RUSTCONV_WSTR_77ECA80E282A.as_ptr(),
        ) != 0)
        && (wcscmp(
            core::ptr::addr_of!((*data).cFileName) as *const u16,
            RUSTCONV_WSTR_C245AFF91259.as_ptr(),
        ) != 0)) as BOOL;
}

unsafe extern "C" fn is_file_data(data: *const WIN32_FIND_DATAW) -> BOOL {
    return (((*data).dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0) as BOOL;
}

unsafe extern "C" fn get_full_path(path: BSTR, data: *const WIN32_FIND_DATAW) -> BSTR {
    let len: ::core::ffi::c_int = SysStringLen(path) as ::core::ffi::c_int;
    let mut buffW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    lstrcpyW(core::ptr::addr_of_mut!(buffW) as LPWSTR, path as LPCWSTR);
    if *path.offset((len - 1) as isize) != '\\' as WCHAR {
        wcscat(
            core::ptr::addr_of_mut!(buffW) as *mut WCHAR,
            RUSTCONV_WSTR_B7FC02907B1F.as_ptr(),
        );
    }
    lstrcatW(
        core::ptr::addr_of_mut!(buffW) as LPWSTR,
        core::ptr::addr_of!((*data).cFileName) as LPCWSTR,
    );

    return SysAllocString(core::ptr::addr_of_mut!(buffW) as *mut WCHAR);
}

unsafe extern "C" fn build_path(Path: BSTR, Name: BSTR, Result: *mut BSTR) -> HRESULT {
    let mut ret: BSTR = core::ptr::null_mut();

    if !Path.is_null() && !Name.is_null() {
        let mut path_len: i32 = SysStringLen(Path) as i32;
        let mut name_len: i32 = SysStringLen(Name) as i32;

        /* if both parts have backslashes strip one from Path */
        if *Path.offset((path_len - 1) as isize) == '\\' as OLECHAR
            && *Name.offset(0 as isize) == '\\' as OLECHAR
        {
            path_len -= 1;

            ret = SysAllocStringLen(core::ptr::null_mut(), (path_len + name_len) as UINT);
            if !ret.is_null() {
                lstrcpyW(ret as LPWSTR, Path as LPCWSTR);
                *ret.offset(path_len as isize) = 0 as OLECHAR;
                lstrcatW(ret as LPWSTR, Name as LPCWSTR);
            }
        } else if *Path.offset((path_len - 1) as isize) != '\\' as OLECHAR
            && *Name.offset(0 as isize) != '\\' as OLECHAR
        {
            ret = SysAllocStringLen(
                core::ptr::null_mut(),
                (path_len + name_len + 1) as UINT,
            );
            if !ret.is_null() {
                lstrcpyW(ret as LPWSTR, Path as LPCWSTR);
                if *Path.offset((path_len - 1) as isize) != ':' as OLECHAR {
                    wcscat(ret as *mut u16, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
                }
                lstrcatW(ret as LPWSTR, Name as LPCWSTR);
            }
        } else {
            ret = SysAllocStringLen(core::ptr::null_mut(), (path_len + name_len) as UINT);
            if !ret.is_null() {
                lstrcpyW(ret as LPWSTR, Path as LPCWSTR);
                lstrcatW(ret as LPWSTR, Name as LPCWSTR);
            }
        }
    } else if !Path.is_null() || !Name.is_null() {
        ret = SysAllocString(if !Path.is_null() { Path } else { Name } as *const OLECHAR);
    } else {
        ret = SysAllocStringLen(core::ptr::null_mut(), 0 as UINT);
    }

    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    *Result = ret;

    return S_OK;
}

unsafe extern "C" fn textstream_check_iomode(This: *mut textstream, type_: iotype) -> BOOL {
    if type_ as ::core::ffi::c_uint == IORead as ::core::ffi::c_uint {
        return ((*This).mode as ::core::ffi::c_uint == ForWriting as ::core::ffi::c_uint
            || (*This).mode as ::core::ffi::c_uint == ForAppending as ::core::ffi::c_uint)
            as BOOL;
    } else {
        return ((*This).mode as ::core::ffi::c_uint == ForReading as ::core::ffi::c_uint) as BOOL;
    }
}

unsafe extern "system" fn textstream_QueryInterface(iface: *mut ITextStream, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut textstream = impl_from_ITextStream(iface);

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_ITextStream))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
    {
        *obj = core::ptr::addr_of_mut!((*This).ITextStream_iface) as *mut core::ffi::c_void;
    }
    else if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo))) != 0)
    {
        *obj = core::ptr::addr_of_mut!((*This).classinfo.IProvideClassInfo_iface) as *mut core::ffi::c_void;
    }
    else
    {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn textstream_AddRef(iface: *mut ITextStream) -> ULONG {
    let stream: *mut textstream = impl_from_ITextStream(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*stream).ref_) as *mut i32) as ULONG;
    TRACE!("%p, refcount %ld.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn textstream_Release(iface: *mut ITextStream) -> ULONG {
    let stream: *mut textstream = impl_from_ITextStream(iface);
    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*stream).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);
    if ref_0 == 0 {
        if (*stream).read_buf_size != 0 {
            free((*stream).read_buf as *mut core::ffi::c_void);
        }
        CloseHandle((*stream).file);
        free(stream as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn textstream_GetTypeInfoCount(iface: *mut ITextStream, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut textstream = impl_from_ITextStream(iface);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn textstream_GetTypeInfo(iface: *mut ITextStream, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    return get_typeinfo(ITextStream_tid, ppTInfo);
}

unsafe extern "system" fn textstream_GetIDsOfNames(
    mut iface: *mut ITextStream,
    riid: REFIID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    hr = get_typeinfo(ITextStream_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn textstream_Invoke(
    iface: *mut ITextStream,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ITextStream_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn textstream_get_Line(iface: *mut ITextStream, line: *mut LONG) -> HRESULT {
    let This: *mut textstream = impl_from_ITextStream(iface);
    FIXME!("(%p)->(%p): stub\n", This, line);
    return E_NOTIMPL;
}

unsafe extern "system" fn textstream_get_Column(
    iface: *mut ITextStream,
    column: *mut LONG,
) -> HRESULT {
    let mut This: *mut textstream = impl_from_ITextStream(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, column);
    return E_NOTIMPL;
}

unsafe extern "system" fn textstream_get_AtEndOfStream(iface: *mut ITextStream, eos: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut textstream = impl_from_ITextStream(iface);

    if eos.is_null() {
        return E_POINTER;
    }

    if textstream_check_iomode(This, (IORead) as iotype) != 0 {
        *eos = VARIANT_TRUE;
        return CTL_E_BADFILEMODE;
    }

    *eos = if (*This).eof != 0 && (*This).read_buf_size == 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return S_OK;
}

unsafe extern "system" fn textstream_get_AtEndOfLine(iface: *mut ITextStream, eol: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut textstream = impl_from_ITextStream(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn append_read_data(mut stream: *mut textstream, mut buf: *const ::core::ffi::c_char, mut buf_size: size_t) -> HRESULT {
    let mut revert: LARGE_INTEGER = core::mem::zeroed();
    let mut len: size_t = 0;
    let mut new_buf: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    revert.QuadPart = 0 as LONGLONG;
    if (*stream).unicode != 0 {
        len = (buf_size as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize) as size_t;
        if (buf_size & (1 as size_t)) != 0 {
            revert.QuadPart = -(1 as LONGLONG);
        }
    } else {
        len = 0 as size_t;
        while len < buf_size {
            if !(IsDBCSLeadByte(*buf.offset(len as isize) as BYTE) == 0) {
                if len.wrapping_add(1 as size_t) == buf_size {
                    revert.QuadPart = -(1 as LONGLONG);
                    buf_size = buf_size.wrapping_sub(1);
                    break;
                } else {
                    len = len.wrapping_add(1);
                }
            }
            len = len.wrapping_add(1);
        }
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            buf as LPCSTR,
            buf_size as ::core::ffi::c_int,
            core::ptr::null_mut::<WCHAR>(),
            0 as ::core::ffi::c_int,
        ) as size_t;
    }
    if len == 0 {
        return S_OK;
    }
    if revert.QuadPart != 0 {
        SetFilePointerEx(
            (*stream).file,
            revert,
            core::ptr::null_mut::<LARGE_INTEGER>(),
            FILE_CURRENT as DWORD,
        );
    }
    if (*stream).read_buf_size == 0 {
        new_buf = malloc(len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
    } else {
        new_buf = realloc(
            (*stream).read_buf as *mut ::core::ffi::c_void,
            len.wrapping_add((*stream).read_buf_size)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
    }
    if new_buf.is_null() {
        return E_OUTOFMEMORY;
    }
    if (*stream).unicode != 0 {
        memcpy(
            new_buf.offset((*stream).read_buf_size as isize) as *mut ::core::ffi::c_void,
            buf as *const ::core::ffi::c_void,
            len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
    } else {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            buf as LPCSTR,
            buf_size as ::core::ffi::c_int,
            new_buf.offset((*stream).read_buf_size as isize),
            len as ::core::ffi::c_int,
        );
    }
    (*stream).read_buf = new_buf;
    (*stream).read_buf_size = (*stream).read_buf_size.wrapping_add(len);
    return S_OK;
}

unsafe extern "C" fn read_more_data(stream: *mut textstream) -> HRESULT {
    let mut buf: [::core::ffi::c_char; 256] = [0; 256];
    let mut read: DWORD = 0;

    if (*stream).eof != 0 {
        return S_OK;
    }

    if ReadFile(
        (*stream).file,
        core::ptr::addr_of_mut!(buf) as PVOID,
        core::mem::size_of::<[::core::ffi::c_char; 256]>() as DWORD,
        core::ptr::addr_of_mut!(read),
        core::ptr::null_mut::<OVERLAPPED>(),
    ) == 0
    {
        ITextStream_Release(core::ptr::addr_of_mut!((*stream).ITextStream_iface));
        return create_error(GetLastError());
    }

    (*stream).eof = (read as usize != core::mem::size_of::<[::core::ffi::c_char; 256]>()) as BOOL;
    return append_read_data(
        stream,
        core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char,
        read as size_t,
    );
}

unsafe extern "C" fn read_from_buffer(stream: *mut textstream, mut len: size_t, ret: *mut BSTR, mut skip: size_t) -> BOOL {
    assert!(len.wrapping_add(skip) <= (*stream).read_buf_size);

    *ret = SysAllocStringLen((*stream).read_buf, len as UINT);
    if (*ret).is_null() {
        return (FALSE) as BOOL;
    }

    len = len.wrapping_add(skip);
    (*stream).read_buf_size = (*stream).read_buf_size.wrapping_sub(len);
    if (*stream).read_buf_size != 0 {
        memmove(
            (*stream).read_buf as *mut core::ffi::c_void,
            (*stream).read_buf.offset(len as isize) as *const core::ffi::c_void,
            (*stream).read_buf_size.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        );
    } else {
        free((*stream).read_buf as *mut core::ffi::c_void);
    }
    return (TRUE) as BOOL;
}
unsafe extern "system" fn textstream_Read(iface: *mut ITextStream, mut len: LONG, text: *mut BSTR) -> HRESULT {
    let This: *mut textstream = impl_from_ITextStream(iface);
    let mut hr: HRESULT = S_OK;
    TRACE!("%p, %ld, %p.\n", iface, len, text);
    if text.is_null() {
        return E_POINTER;
    }
    *text = core::ptr::null_mut();
    if len <= 0 {
        return if len == 0 {
            S_OK
        } else {
            E_INVALIDARG
        };
    }
    if textstream_check_iomode(This, (IORead) as iotype) != 0 {
        return CTL_E_BADFILEMODE;
    }
    while (*This).eof == 0 && (len as usize) > (*This).read_buf_size {
        hr = read_more_data(This);
        if hr < 0 {
            return hr;
        }
    }
    if (*This).eof != 0 && (*This).read_buf_size == 0 {
        return CTL_E_ENDOFFILE;
    }
    if (len as usize) > (*This).read_buf_size {
        len = (*This).read_buf_size as LONG;
        hr = S_FALSE;
    }
    return if read_from_buffer(This, len as usize, text, 0) != 0 {
        hr
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn textstream_ReadLine(iface: *mut ITextStream, text: *mut BSTR) -> HRESULT {
    let This: *mut textstream = impl_from_ITextStream(iface);
    let mut skip: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut nl: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = S_OK;

    if text.is_null() {
        return E_POINTER;
    }

    *text = ::core::ptr::null_mut::<OLECHAR>();
    if textstream_check_iomode(This, (IORead) as iotype) != 0 {
        return CTL_E_BADFILEMODE;
    }

    loop {
        nl = wmemchr(
            (*This).read_buf,
            '\n' as u16,
            (*This).read_buf_size,
        );
        if !(nl.is_null() && (*This).eof == 0) {
            break;
        }
        hr = read_more_data(This);
        if hr < 0 {
            return hr;
        }
    }

    if (*This).eof != 0 && (*This).read_buf_size == 0 {
        return CTL_E_ENDOFFILE;
    }

    if nl.is_null() {
        nl = (*This).read_buf.offset((*This).read_buf_size as isize);
        hr = S_FALSE;
    } else if nl > (*This).read_buf as *const WCHAR
        && *nl.offset(-(1 as isize)) as ::core::ffi::c_int == '\r' as ::core::ffi::c_int
    {
        nl = nl.offset(-1);
        skip = 2 as ::core::ffi::c_uint;
    } else {
        skip = 1 as ::core::ffi::c_uint;
    }

    return if read_from_buffer(
        This,
        nl.offset_from((*This).read_buf as *const WCHAR) as ::core::ffi::c_longlong as size_t,
        text,
        skip as size_t,
    ) != 0
    {
        hr
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "system" fn textstream_ReadAll(iface: *mut ITextStream, text: *mut BSTR) -> HRESULT {
    let This: *mut textstream = impl_from_ITextStream(iface);
    let mut hr: HRESULT = 0;

    if text.is_null() {
        return E_POINTER;
    }

    *text = core::ptr::null_mut();
    if textstream_check_iomode(This, (IORead) as iotype) != 0 {
        return CTL_E_BADFILEMODE;
    }

    while (*This).eof == 0 {
        hr = read_more_data(This);
        if hr < 0 {
            return hr;
        }
    }

    if (*This).eof != 0 && (*This).read_buf_size == 0 {
        return CTL_E_ENDOFFILE;
    }

    return if read_from_buffer(This, (*This).read_buf_size, text, 0) != 0 {
        S_FALSE
    } else {
        E_OUTOFMEMORY
    };
}

unsafe extern "C" fn textstream_write(stream: *mut textstream, text: BSTR) -> HRESULT {
    let mut written: DWORD = 0;
    let mut ret: BOOL;

    if textstream_check_iomode(stream, (IOWrite) as iotype) != 0 {
        return CTL_E_BADFILEMODE;
    }

    if (*stream).unicode != 0 {
        ret = WriteFile(
            (*stream).file,
            text as LPCVOID,
            SysStringByteLen(text) as DWORD,
            core::ptr::addr_of_mut!(written),
            core::ptr::null_mut(),
        );
        return if ret != 0 && written == SysStringByteLen(text) {
            S_OK
        } else {
            create_error(GetLastError())
        };
    } else {
        let mut len: DWORD = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            text as LPCWSTR,
            SysStringLen(text) as ::core::ffi::c_int,
            core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        let mut buffA: *mut ::core::ffi::c_char;
        let mut hr: HRESULT;

        buffA = malloc(len as size_t) as *mut ::core::ffi::c_char;
        if buffA.is_null() {
            return E_OUTOFMEMORY;
        }

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            text as LPCWSTR,
            SysStringLen(text) as ::core::ffi::c_int,
            buffA as LPSTR,
            len as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        ret = WriteFile(
            (*stream).file,
            buffA as LPCVOID,
            len,
            core::ptr::addr_of_mut!(written),
            core::ptr::null_mut(),
        );
        hr = if ret != 0 && written == len {
            S_OK
        } else {
            create_error(GetLastError())
        };
        free(buffA as *mut ::core::ffi::c_void);
        return hr;
    }
}

unsafe extern "system" fn textstream_Write(iface: *mut ITextStream, text: BSTR) -> HRESULT {
    let mut stream: *mut textstream = impl_from_ITextStream(iface);
    WINE_TRACE!("%p, %s.\n", iface, debugstr_w(text as *const WCHAR));
    return textstream_write(stream, text);
}

unsafe extern "C" fn textstream_writecrlf(stream: *mut textstream) -> HRESULT {
    static crlfW: [u16; 2] = [0x000Du16, 0x000A];
    static crlfA: [::core::ffi::c_char; 2] = [
        '\r' as i32 as ::core::ffi::c_char,
        '\n' as i32 as ::core::ffi::c_char,
    ];
    let mut written: DWORD = 0;
    let mut len: DWORD;
    let mut ptr: *const ::core::ffi::c_void;
    let mut ret: BOOL;

    if (*stream).unicode != 0 {
        ptr = core::ptr::addr_of!(crlfW) as *const ::core::ffi::c_void;
        len = core::mem::size_of::<[u16; 2]>() as DWORD;
    } else {
        ptr = core::ptr::addr_of!(crlfA) as *const ::core::ffi::c_void;
        len = core::mem::size_of::<[::core::ffi::c_char; 2]>() as DWORD;
    }

    ret = WriteFile(
        (*stream).file,
        ptr,
        len,
        core::ptr::addr_of_mut!(written),
        core::ptr::null_mut(),
    );
    return if ret != 0 && written == len {
        S_OK
    } else {
        create_error(GetLastError())
    };
}

unsafe extern "system" fn textstream_WriteLine(iface: *mut ITextStream, text: BSTR) -> HRESULT {
    let stream: *mut textstream = impl_from_ITextStream(iface);
    let mut hr: HRESULT;

    TRACE!("%p, %s.\n", iface, debugstr_w(text as *const WCHAR));

    hr = textstream_write(stream, text);
    if hr >= 0 {
        hr = textstream_writecrlf(stream);
    }
    return hr;
}
unsafe extern "system" fn textstream_WriteBlankLines(
    iface: *mut ITextStream,
    lines: LONG,
) -> HRESULT {
    // FIXME("%p, %ld stub\n", iface, lines);
    E_NOTIMPL
}
unsafe extern "system" fn textstream_Skip(iface: *mut ITextStream, count: LONG) -> HRESULT {
    // FIXME("%p, %ld stub\n", iface, count);
    E_NOTIMPL
}

unsafe extern "system" fn textstream_SkipLine(iface: *mut ITextStream) -> HRESULT {
    let mut This: *mut textstream = impl_from_ITextStream(iface);
    FIXME!("(%p): stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn textstream_Close(iface: *mut ITextStream) -> HRESULT {
    let stream: *mut textstream = impl_from_ITextStream(iface);
    let mut hr: HRESULT = S_OK;

    if CloseHandle((*stream).file) == 0 {
        hr = S_FALSE;
    }

    (*stream).file = core::ptr::null_mut();

    return hr;
}
unsafe extern "system" fn pipestream_get_Line(
    iface: *mut ITextStream,
    line: *mut LONG,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, line);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_get_Column(
    iface: *mut ITextStream,
    column: *mut LONG,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, column);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_get_AtEndOfStream(
    iface: *mut ITextStream,
    eos: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, eos);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_get_AtEndOfLine(
    iface: *mut ITextStream,
    eol: *mut VARIANT_BOOL,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, eol);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_Read(
    iface: *mut ITextStream,
    len: LONG,
    text: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %ld, %p.\n", iface, len, text);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_ReadLine(
    iface: *mut ITextStream,
    text: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, text);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_ReadAll(
    iface: *mut ITextStream,
    text: *mut BSTR,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, text);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_Write(mut iface: *mut ITextStream, mut text: BSTR) -> HRESULT {
    let mut stream: *mut textstream = impl_from_ITextStream(iface);
    WINE_TRACE!("%p, %s.\n", iface, debugstr_w(text as *const WCHAR));
    return textstream_write(stream, text);
}
unsafe extern "system" fn pipestream_WriteLine(
    iface: *mut ITextStream,
    text: BSTR,
) -> HRESULT {
    // FIXME("%p, %s.\n", iface, debugstr_w(text));
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_WriteBlankLines(
    iface: *mut ITextStream,
    lines: LONG,
) -> HRESULT {
    // FIXME("%p, %ld.\n", iface, lines);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_Skip(iface: *mut ITextStream, count: LONG) -> HRESULT {
    // FIXME("%p, %ld.\n", iface, count);
    E_NOTIMPL
}
unsafe extern "system" fn pipestream_SkipLine(iface: *mut ITextStream) -> HRESULT {
    // FIXME("%p.\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn create_textstream(filename: *const WCHAR, disposition: DWORD, mode: IOMode, format: Tristate, ret: *mut *mut ITextStream) -> HRESULT {
    static mut utf16bom: ::core::ffi::c_ushort = 0xfeff as ::core::ffi::c_ushort;
    let mut stream: *mut textstream = core::ptr::null_mut::<textstream>();
    let mut access: DWORD = 0 as DWORD;
    let mut hr: HRESULT = 0;

    /* map access mode */
    match mode as ::core::ffi::c_uint {
        1 => {
            access = GENERIC_READ as DWORD;
        }
        2 => {
            access = GENERIC_WRITE as DWORD;
        }
        8 => {
            access = (GENERIC_READ | GENERIC_WRITE) as DWORD;
        }
        _ => return E_INVALIDARG,
    }

    stream = calloc(1 as size_t, core::mem::size_of::<textstream>() as size_t) as *mut textstream;
    if stream.is_null() {
        return E_OUTOFMEMORY;
    }

    (*stream).ITextStream_iface.lpVtbl = core::ptr::addr_of!(textstreamvtbl);
    (*stream).ref_ = 1 as LONG;
    (*stream).mode = mode;

    (*stream).file = CreateFileW(
        filename as LPCWSTR,
        access,
        0 as DWORD,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        disposition,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if (*stream).file == INVALID_HANDLE_VALUE {
        let mut hr_0: HRESULT = create_error(GetLastError());
        free(stream as *mut ::core::ffi::c_void);
        return hr_0;
    }

    if mode as ::core::ffi::c_uint == ForReading as ::core::ffi::c_uint {
        GetFileSizeEx((*stream).file, core::ptr::addr_of_mut!((*stream).size));
    } else {
        (*stream).size.QuadPart = 0 as LONGLONG;
    }

    if mode as ::core::ffi::c_uint == ForWriting as ::core::ffi::c_uint {
        (*stream).unicode = (format as ::core::ffi::c_int == TristateTrue as ::core::ffi::c_int) as ::core::ffi::c_int as BOOL;
        /* Write Unicode BOM */
        if (*stream).unicode != 0
            && (disposition == CREATE_ALWAYS as DWORD
                || disposition == CREATE_NEW as DWORD
                || disposition == TRUNCATE_EXISTING as DWORD)
        {
            let mut written: DWORD = 0 as DWORD;
            let mut ret_0: BOOL = WriteFile(
                (*stream).file,
                core::ptr::addr_of!(utf16bom) as LPCVOID,
                core::mem::size_of::<::core::ffi::c_ushort>() as DWORD,
                core::ptr::addr_of_mut!(written),
                core::ptr::null_mut::<_OVERLAPPED>(),
            );
            if ret_0 == 0 || written as usize != core::mem::size_of::<::core::ffi::c_ushort>() as usize {
                ITextStream_Release(core::ptr::addr_of_mut!((*stream).ITextStream_iface));
                return create_error(GetLastError());
            }
        }
    } else {
        let mut read: DWORD = 0;
        let mut buf_offset: DWORD = 0 as DWORD;
        let mut buf: [BYTE; 64] = [0; 64];

        if format as ::core::ffi::c_int == TristateUseDefault as ::core::ffi::c_int
            || mode as ::core::ffi::c_uint == ForReading as ::core::ffi::c_uint
        {
            if ReadFile(
                (*stream).file,
                core::ptr::addr_of_mut!(buf) as *mut BYTE as PVOID,
                core::mem::size_of::<[BYTE; 64]>() as DWORD,
                core::ptr::addr_of_mut!(read),
                core::ptr::null_mut::<_OVERLAPPED>(),
            ) == 0
            {
                ITextStream_Release(core::ptr::addr_of_mut!((*stream).ITextStream_iface));
                return create_error(GetLastError());
            }
        }

        if format as ::core::ffi::c_int == TristateUseDefault as ::core::ffi::c_int {
            (*stream).unicode = IsTextUnicode(
                core::ptr::addr_of_mut!(buf) as *mut BYTE as *const ::core::ffi::c_void,
                read as ::core::ffi::c_int,
                core::ptr::null_mut::<::core::ffi::c_int>(),
            );
        } else {
            (*stream).unicode = (format as ::core::ffi::c_int != TristateFalse as ::core::ffi::c_int) as ::core::ffi::c_int as BOOL;
        }

        if mode as ::core::ffi::c_uint == ForReading as ::core::ffi::c_uint {
            if (*stream).unicode != 0
                && read >= 2 as DWORD
                && buf[0 as usize] as ::core::ffi::c_int == 0xff as ::core::ffi::c_int
                && buf[1 as usize] as ::core::ffi::c_int == 0xfe as ::core::ffi::c_int
            {
                buf_offset = buf_offset.wrapping_add(2 as DWORD); /* skip utf16 BOM */
            }

            hr = append_read_data(
                stream,
                (core::ptr::addr_of_mut!(buf) as *mut BYTE as *const ::core::ffi::c_char).offset(buf_offset as isize),
                read.wrapping_sub(buf_offset) as size_t,
            );
            if hr < 0 {
                ITextStream_Release(core::ptr::addr_of_mut!((*stream).ITextStream_iface));
                return hr;
            }

            (*stream).eof = (read as usize != core::mem::size_of::<[BYTE; 64]>() as usize) as ::core::ffi::c_int as BOOL;
        } else {
            let mut filePosHigh: LONG = 0 as LONG;
            let mut filePosLow: DWORD = SetFilePointer(
                (*stream).file,
                0 as LONG,
                core::ptr::addr_of_mut!(filePosHigh),
                FILE_END as DWORD,
            );
            if (*stream).unicode != 0
                && filePosHigh == 0 as LONG
                && filePosLow == 0 as DWORD
            {
                /* unicode ForAppending to an empty file, write BOM */
                let mut written_0: DWORD = 0 as DWORD;
                let mut ret_1: BOOL = WriteFile(
                    (*stream).file,
                    core::ptr::addr_of!(utf16bom) as LPCVOID,
                    core::mem::size_of::<::core::ffi::c_ushort>() as DWORD,
                    core::ptr::addr_of_mut!(written_0),
                    core::ptr::null_mut::<_OVERLAPPED>(),
                );
                if ret_1 == 0 || written_0 as usize != core::mem::size_of::<::core::ffi::c_ushort>() as usize {
                    ITextStream_Release(core::ptr::addr_of_mut!((*stream).ITextStream_iface));
                    return create_error(GetLastError());
                }
            }
        }
    }

    init_classinfo(
        core::ptr::addr_of!(CLSID_TextStream),
        core::ptr::addr_of_mut!((*stream).ITextStream_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*stream).classinfo),
    );
    // The C has no null guard on `ret`: its `if (!ret || ...)` tests a local `BOOL ret` (WriteFile's
    // result) that shadows the out-parameter, which the Rust names `ret_1`.
    *ret = core::ptr::addr_of_mut!((*stream).ITextStream_iface); // nolint: dropped-null-guard
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DoOpenPipeStream(pipe: HANDLE, mode: IOMode, ret: *mut *mut ITextStream) -> HRESULT {
    let mut stream: *mut textstream;

    stream = calloc(1, core::mem::size_of::<textstream>() as usize) as *mut textstream;
    if stream.is_null() {
        return E_OUTOFMEMORY;
    }

    (*stream).ITextStream_iface.lpVtbl = core::ptr::addr_of!(pipestreamvtbl);
    (*stream).ref_ = 1;
    (*stream).mode = mode;
    (*stream).file = pipe;

    init_classinfo(
        core::ptr::addr_of!(CLSID_TextStream),
        core::ptr::addr_of_mut!((*stream).ITextStream_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*stream).classinfo),
    );
    *ret = core::ptr::addr_of_mut!((*stream).ITextStream_iface);

    return S_OK;
}

unsafe extern "system" fn drive_QueryInterface(iface: *mut IDrive, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDrive)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = core::ptr::addr_of_mut!((*This).IDrive_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo)) != 0 {
        *obj = core::ptr::addr_of_mut!((*This).classinfo.IProvideClassInfo_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn drive_AddRef(iface: *mut IDrive) -> ULONG {
    let drive: *mut drive = impl_from_IDrive(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*drive).ref_) as *mut LONG) as ULONG;

    return ref_;
}

unsafe extern "system" fn drive_Release(iface: *mut IDrive) -> ULONG {
    let drive: *mut drive = impl_from_IDrive(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*drive).ref_)) as ULONG;

    TRACE!("%p, refcount %ld.\n", iface, ref_0);

    if ref_0 == 0 {
        free(drive as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn drive_GetTypeInfoCount(iface: *mut IDrive, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn drive_GetTypeInfo(iface: *mut IDrive, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let _ = iface;
    let _ = iTInfo;
    let _ = lcid;
    return get_typeinfo(IDrive_tid, ppTInfo);
}

unsafe extern "system" fn drive_GetIDsOfNames(
    iface: *mut IDrive,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "%p, %s, %p, %u, %lx, %p.\n",
        iface,
        debugstr_guid(riid),
        rgszNames,
        cNames,
        lcid,
        rgDispId
    );

    hr = get_typeinfo(IDrive_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn drive_Invoke(
    iface: *mut IDrive,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IDrive_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn drive_get_Path(iface: *mut IDrive, path: *mut BSTR) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    FIXME!("(%p)->(%p): stub\n", This, path);
    return E_NOTIMPL;
}

unsafe extern "system" fn drive_get_DriveLetter(iface: *mut IDrive, letter: *mut BSTR) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);

    if letter.is_null() {
        return E_POINTER;
    }

    *letter = SysAllocStringLen(core::ptr::addr_of_mut!((*This).root) as *mut WCHAR, 1 as UINT);
    if (*letter).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "system" fn drive_get_ShareName(iface: *mut IDrive, share_name: *mut BSTR) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, share_name);
    return E_NOTIMPL;
}
unsafe extern "system" fn drive_get_DriveType(iface: *mut IDrive, type_0: *mut DriveTypeConst) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    TRACE!("(%p)->(%p)\n", This, type_0);

    match GetDriveTypeW(core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR) {
        DRIVE_REMOVABLE => {
            *type_0 = Removable;
        }
        DRIVE_FIXED => {
            *type_0 = Fixed;
        }
        DRIVE_REMOTE => {
            *type_0 = Remote;
        }
        DRIVE_CDROM => {
            *type_0 = CDRom;
        }
        DRIVE_RAMDISK => {
            *type_0 = RamDisk;
        }
        _ => {
            *type_0 = UnknownType;
        }
    }

    return S_OK;
}

unsafe extern "system" fn drive_get_RootFolder(iface: *mut IDrive, folder: *mut *mut IFolder) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    FIXME!("(%p)->(%p): stub\n", This, folder);
    return E_NOTIMPL;
}

unsafe extern "C" fn variant_from_largeint(src: *const ULARGE_INTEGER, v: *mut VARIANT) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    if (*src).u.HighPart != 0 || (*src).u.LowPart > INT_MAX as DWORD {
        V_VT!(v) = VT_R8 as VARTYPE;
        hr = VarR8FromUI8((*src).QuadPart as ULONG64, core::ptr::addr_of_mut!(V_R8!(v)));
    } else {
        V_VT!(v) = VT_I4 as VARTYPE;
        V_I4!(v) = (*src).u.LowPart as LONG;
    }
    return hr;
}

unsafe extern "system" fn drive_get_AvailableSpace(iface: *mut IDrive, v: *mut VARIANT) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);
    let mut avail: ULARGE_INTEGER = core::mem::zeroed();

    if v.is_null() {
        return E_POINTER;
    }

    if GetDiskFreeSpaceExW(
        core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR,
        &raw mut avail,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) == 0
    {
        return E_FAIL;
    }

    return variant_from_largeint(&raw mut avail, v);
}

unsafe extern "system" fn drive_get_FreeSpace(iface: *mut IDrive, v: *mut VARIANT) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    let mut freespace: ULARGE_INTEGER = core::mem::zeroed();

    if v.is_null() {
        return E_POINTER;
    }
    if GetDiskFreeSpaceExW(
        core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR,
        &mut freespace as *mut ULARGE_INTEGER,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) == 0
    {
        return E_FAIL;
    }
    return variant_from_largeint(&mut freespace as *mut ULARGE_INTEGER, v);
}

unsafe extern "system" fn drive_get_TotalSize(iface: *mut IDrive, v: *mut VARIANT) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);
    let mut total: ULARGE_INTEGER = core::mem::zeroed();

    TRACE!("(%p)->(%p)\n", This, v);

    if v.is_null() {
        return E_POINTER;
    }

    if GetDiskFreeSpaceExW(
        core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(total),
        core::ptr::null_mut(),
    ) == 0
    {
        return E_FAIL;
    }

    return variant_from_largeint(core::ptr::addr_of_mut!(total), v);
}

unsafe extern "system" fn drive_get_VolumeName(iface: *mut IDrive, name: *mut BSTR) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);
    let mut nameW: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut ret: BOOL;

    TRACE!("(%p)->(%p)\n", This, name);

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut();
    ret = GetVolumeInformationW(
        core::ptr::addr_of_mut!((*This).root) as *const WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!(nameW) as *mut WCHAR as LPWSTR,
        ARRAY_SIZE!(nameW) as DWORD,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
    );
    if ret != 0 {
        *name = SysAllocString(core::ptr::addr_of_mut!(nameW) as *mut WCHAR);
    }
    return if ret != 0 { S_OK } else { E_FAIL };
}
unsafe extern "system" fn drive_put_VolumeName(mut iface: *mut IDrive, mut name: BSTR) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_w(name as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn drive_get_FileSystem(iface: *mut IDrive, fs: *mut BSTR) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);
    let mut nameW: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut ret: BOOL;

    TRACE!("(%p)->(%p)\n", This, fs);

    if fs.is_null() {
        return E_POINTER;
    }

    *fs = core::ptr::null_mut();
    ret = GetVolumeInformationW(
        core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR,
        core::ptr::null_mut(),
        0 as DWORD,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(nameW) as *mut WCHAR as LPWSTR,
        ARRAY_SIZE!(nameW) as DWORD,
    );
    if ret != 0 {
        *fs = SysAllocString(core::ptr::addr_of_mut!(nameW) as *mut WCHAR);
    }
    return if ret != 0 { S_OK } else { E_FAIL };
}

unsafe extern "system" fn drive_get_SerialNumber(iface: *mut IDrive, serial: *mut LONG) -> HRESULT {
    let This: *mut drive = impl_from_IDrive(iface);
    let mut ret: BOOL;

    if serial.is_null() {
        return E_POINTER;
    }

    ret = GetVolumeInformationW(
        core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR,
        core::ptr::null_mut(),
        0,
        serial as *mut DWORD,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
    );
    return if ret != 0 { S_OK } else { E_FAIL };
}

unsafe extern "system" fn drive_get_IsReady(iface: *mut IDrive, ready: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut drive = impl_from_IDrive(iface);
    let mut freespace: ULARGE_INTEGER = core::mem::zeroed();
    let mut ret: BOOL = 0;

    if ready.is_null() {
        return E_POINTER;
    }

    ret = GetDiskFreeSpaceExW(
        core::ptr::addr_of_mut!((*This).root) as *mut WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!(freespace),
        core::ptr::null_mut::<ULARGE_INTEGER>(),
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    *ready = (if ret != 0 {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    }) as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "C" fn create_drive(mut letter: WCHAR, mut drive: *mut *mut IDrive) -> HRESULT {
    let mut object: *mut drive = core::ptr::null_mut::<drive>();
    *drive = core::ptr::null_mut::<IDrive>();
    object = malloc(core::mem::size_of::<drive>() as size_t) as *mut drive;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IDrive_iface.lpVtbl = core::ptr::addr_of!(drivevtbl);
    (*object).ref_ = 1;
    wcscpy(
        core::ptr::addr_of_mut!((*object).root) as *mut WCHAR,
        RUSTCONV_WSTR_7F8732C542BA.as_ptr(),
    );
    *(core::ptr::addr_of_mut!((*object).root) as *mut WCHAR) = letter;

    init_classinfo(
        core::ptr::addr_of!(CLSID_Drive),
        core::ptr::addr_of_mut!((*object).IDrive_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*object).classinfo),
    );
    *drive = core::ptr::addr_of_mut!((*object).IDrive_iface);

    return S_OK;
}

unsafe extern "system" fn enumvariant_QueryInterface(iface: *mut IEnumVARIANT, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IEnumVARIANT_AddRef(iface);
    } else {
        return E_NOINTERFACE;
    }

    return S_OK;
}

unsafe extern "system" fn enumvariant_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn foldercoll_enumvariant_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_ == 0 {
        IFolderCollection_Release(core::ptr::addr_of_mut!((*(*This).data.u.foldercoll.coll).IFolderCollection_iface));
        FindClose((*This).data.u.foldercoll.find);
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "C" fn start_enumeration(path: *const WCHAR, data: *mut WIN32_FIND_DATAW, file: BOOL) -> HANDLE {
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut len: i32;
    let mut handle: HANDLE;

    lstrcpyW(addr_of_mut!(pathW) as *mut WCHAR, path);
    len = lstrlenW(addr_of_mut!(pathW) as *mut WCHAR as LPCWSTR);
    if len != 0 && pathW[(len - 1) as usize] != ('\\' as WCHAR) {
        wcscat(addr_of_mut!(pathW) as *mut WCHAR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    }
    wcscat(addr_of_mut!(pathW) as *mut WCHAR, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr());
    handle = FindFirstFileW(addr_of_mut!(pathW) as *mut WCHAR as LPCWSTR, data);
    if handle == INVALID_HANDLE_VALUE {
        return core::ptr::null_mut();
    }

    /* find first dir/file */
    while 1 != 0 {
        if (if file != 0 {
            is_file_data(data)
        } else {
            is_dir_data(data)
        }) != 0
        {
            break;
        }

        if FindNextFileW(handle, data) == 0 {
            FindClose(handle);
            return core::ptr::null_mut();
        }
    }
    return handle;
}

unsafe extern "system" fn foldercoll_enumvariant_Next(iface: *mut IEnumVARIANT, celt: ULONG, var: *mut VARIANT, fetched: *mut ULONG) -> HRESULT {
    let mut This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut handle: HANDLE = (*This).data.u.foldercoll.find;
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut count: ULONG = 0;

    if !fetched.is_null() {
        *fetched = 0;
    }

    if celt == 0 {
        return S_OK;
    }

    if handle.is_null() {
        handle = start_enumeration(
            (*(*This).data.u.foldercoll.coll).path as *const WCHAR,
            core::ptr::addr_of_mut!(data),
            (FALSE) as BOOL,
        );
        if handle.is_null() {
            return S_FALSE;
        }

        (*This).data.u.foldercoll.find = handle;
    } else {
        if FindNextFileW(handle, core::ptr::addr_of_mut!(data)) == 0 {
            return S_FALSE;
        }
    }

    loop {
        if is_dir_data(core::ptr::addr_of_mut!(data)) != 0 {
            let mut folder: *mut IFolder = core::ptr::null_mut::<IFolder>();
            let mut hr: HRESULT = 0;
            let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();

            str = get_full_path((*(*This).data.u.foldercoll.coll).path, core::ptr::addr_of_mut!(data));
            hr = create_folder(str as *const WCHAR, core::ptr::addr_of_mut!(folder));
            SysFreeString(str);
            if hr < 0 {
                return hr;
            }

            V_VT!(var.offset(count as isize)) = VT_DISPATCH as VARTYPE;
            V_DISPATCH!(var.offset(count as isize)) = folder as *mut IDispatch;
            count = count.wrapping_add(1);

            if count >= celt {
                break;
            }
        }
        if !(FindNextFileW(handle, core::ptr::addr_of_mut!(data)) != 0) {
            break;
        }
    }

    if !fetched.is_null() {
        *fetched = count;
    }

    return if count < celt { S_FALSE } else { S_OK };
}

unsafe extern "system" fn foldercoll_enumvariant_Skip(iface: *mut IEnumVARIANT, mut celt: ULONG) -> HRESULT {
    let mut This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut handle: HANDLE = (*This).data.u.foldercoll.find;
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();

    WINE_TRACE!("%p, %lu.\n", iface, celt);

    if celt == 0 {
        return S_OK;
    }

    if handle.is_null() {
        handle = start_enumeration(
            (*(*This).data.u.foldercoll.coll).path as *const WCHAR,
            &raw mut data,
            (FALSE) as BOOL,
        );
        if handle.is_null() {
            return S_FALSE;
        }

        (*This).data.u.foldercoll.find = handle;
    } else {
        if FindNextFileW(handle, &raw mut data) == 0 {
            return S_FALSE;
        }
    }

    loop {
        if is_dir_data(&raw mut data) != 0 {
            celt = celt.wrapping_sub(1);
        }

        if celt == 0 {
            break;
        }

        if !(FindNextFileW(handle, &raw mut data) != 0) {
            break;
        }
    }

    return if celt != 0 { S_FALSE } else { S_OK };
}

unsafe extern "system" fn foldercoll_enumvariant_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);

    FindClose((*This).data.u.foldercoll.find);
    (*This).data.u.foldercoll.find = core::ptr::null_mut();

    return S_OK;
}

unsafe extern "system" fn foldercoll_enumvariant_Clone(iface: *mut IEnumVARIANT, pclone: *mut *mut IEnumVARIANT) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    return create_foldercoll_enum((*This).data.u.foldercoll.coll, pclone as *mut *mut IUnknown);
}

unsafe extern "C" fn create_foldercoll_enum(collection: *mut foldercollection, newenum: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut enumvariant;

    *newenum = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<enumvariant>() as size_t) as *mut enumvariant;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IEnumVARIANT_iface.lpVtbl = &raw const foldercollenumvariantvtbl;
    (*This).ref_ = 1;
    (*This).data.u.foldercoll.find = core::ptr::null_mut();
    (*This).data.u.foldercoll.coll = collection;
    IFolderCollection_AddRef(core::ptr::addr_of_mut!((*collection).IFolderCollection_iface));

    *newenum = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut IUnknown;

    return S_OK;
}

unsafe extern "system" fn filecoll_enumvariant_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    TRACE!("%p, refcount %ld.\n", iface, ref_0);
    if ref_0 == 0 {
        IFileCollection_Release(core::ptr::addr_of_mut!((*(*This).data.u.filecoll.coll).IFileCollection_iface));
        FindClose((*This).data.u.filecoll.find);
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}
unsafe extern "system" fn filecoll_enumvariant_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    var: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut handle: HANDLE = (*This).data.u.filecoll.find;
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut count: ULONG = 0;

    if !fetched.is_null() {
        *fetched = 0;
    }

    if celt == 0 {
        return S_OK;
    }

    if handle.is_null() {
        handle = start_enumeration(
            (*(*This).data.u.filecoll.coll).path as *const WCHAR,
            &raw mut data,
            (TRUE) as BOOL,
        );
        if handle.is_null() {
            return S_FALSE;
        }
        (*This).data.u.filecoll.find = handle;
    } else if FindNextFileW(handle, &raw mut data) == 0 {
        return S_FALSE;
    }

    loop {
        if is_file_data(&raw mut data) != 0 {
            let mut file: *mut IFile = core::ptr::null_mut::<IFile>();
            let mut hr: HRESULT = 0;
            let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();

            str = get_full_path((*(*This).data.u.filecoll.coll).path, &raw mut data);
            hr = create_file(str, &raw mut file);
            SysFreeString(str);
            if hr < 0 {
                return hr;
            }

            V_VT!(var.offset(count as isize)) = VT_DISPATCH as VARTYPE;
            V_DISPATCH!(var.offset(count as isize)) = file as *mut IDispatch;
            count = count.wrapping_add(1);
            if count >= celt {
                break;
            }
        }
        if !(FindNextFileW(handle, &raw mut data) != 0) {
            break;
        }
    }

    if !fetched.is_null() {
        *fetched = count;
    }

    if count < celt {
        return S_FALSE;
    } else {
        return S_OK;
    }
}

unsafe extern "system" fn filecoll_enumvariant_Skip(mut iface: *mut IEnumVARIANT, mut celt: ULONG) -> HRESULT {
    let mut This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut handle: HANDLE = (*This).data.u.filecoll.find;
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();

    if celt == 0 {
        return S_OK;
    }

    if handle.is_null() {
        handle = start_enumeration(
            (*(*This).data.u.filecoll.coll).path as *const WCHAR,
            &raw mut data,
            (TRUE) as BOOL,
        );
        if handle.is_null() {
            return S_FALSE;
        }
        (*This).data.u.filecoll.find = handle;
    } else if FindNextFileW(handle, &raw mut data) == 0 {
        return S_FALSE;
    }

    loop {
        if is_file_data(&raw mut data) != 0 {
            celt = celt.wrapping_sub(1);
        }
        if !(celt != 0 && FindNextFileW(handle, &raw mut data) != 0) {
            break;
        }
    }

    return if celt != 0 { S_FALSE } else { S_OK };
}

unsafe extern "system" fn filecoll_enumvariant_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);

    FindClose((*This).data.u.filecoll.find);
    (*This).data.u.filecoll.find = core::ptr::null_mut();

    return S_OK;
}

unsafe extern "system" fn filecoll_enumvariant_Clone(iface: *mut IEnumVARIANT, pclone: *mut *mut IEnumVARIANT) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    return create_filecoll_enum((*This).data.u.filecoll.coll, pclone as *mut *mut IUnknown);
}

unsafe extern "C" fn create_filecoll_enum(collection: *mut filecollection, newenum: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut enumvariant = core::ptr::null_mut();

    *newenum = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<enumvariant>()) as *mut enumvariant;
    if This.is_null() { return E_OUTOFMEMORY; }

    (*This).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(filecollenumvariantvtbl);
    (*This).ref_ = 1;
    (*This).data.u.filecoll.find = core::ptr::null_mut();
    (*This).data.u.filecoll.coll = collection;
    IFileCollection_AddRef(core::ptr::addr_of_mut!((*collection).IFileCollection_iface));

    *newenum = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut IUnknown;

    return S_OK;
}

unsafe extern "system" fn drivecoll_enumvariant_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    if ref_0 == 0 {
        IDriveCollection_Release(core::ptr::addr_of_mut!(
            (*(*This).data.u.drivecoll.coll).IDriveCollection_iface
        ));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "C" fn find_next_drive(penum: *mut enumvariant) -> HRESULT {
    let mut i: ::core::ffi::c_int = if (*penum).data.u.drivecoll.cur == -1 {
        0
    } else {
        (*penum).data.u.drivecoll.cur + 1
    };

    while i < 32 {
        if (*(*penum).data.u.drivecoll.coll).drives & (1 << i) != 0 {
            (*penum).data.u.drivecoll.cur = i;
            return S_OK;
        }
        i += 1;
    }

    return S_FALSE;
}

unsafe extern "system" fn drivecoll_enumvariant_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    var: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    let mut count: ULONG = 0;

    TRACE!("%p, %lu, %p, %p.\n", iface, celt, var, fetched);

    if !fetched.is_null() {
        *fetched = 0;
    }

    if celt == 0 {
        return S_OK;
    }

    while find_next_drive(This) == S_OK {
        let mut drive: *mut IDrive = core::ptr::null_mut::<IDrive>();
        let mut hr: HRESULT;

        hr = create_drive(
            ('A' as i32 + (*This).data.u.drivecoll.cur) as WCHAR,
            core::ptr::addr_of_mut!(drive),
        );
        if hr < 0 {
            return hr;
        }

        V_VT!(var.offset(count as isize)) = VT_DISPATCH as VARTYPE;
        V_DISPATCH!(var.offset(count as isize)) = drive as *mut IDispatch;

        count = count.wrapping_add(1);
        if count >= celt {
            break;
        }
    }

    if !fetched.is_null() {
        *fetched = count;
    }

    return if count < celt {
        S_FALSE
    } else {
        S_OK
    };
}

unsafe extern "system" fn drivecoll_enumvariant_Skip(iface: *mut IEnumVARIANT, mut celt: ULONG) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);

    if celt == 0 { return S_OK; }

    while celt != 0 && find_next_drive(This) == S_OK {
        celt = celt.wrapping_sub(1);
    }

    return if celt != 0 { S_FALSE } else { S_OK };
}

unsafe extern "system" fn drivecoll_enumvariant_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut enumvariant = impl_from_IEnumVARIANT(iface);

    (*This).data.u.drivecoll.cur = -1 as INT;
    return S_OK;
}
unsafe extern "system" fn drivecoll_enumvariant_Clone(
    mut iface: *mut IEnumVARIANT,
    mut pclone: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut This: *mut enumvariant = impl_from_IEnumVARIANT(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pclone);
    return create_drivecoll_enum((*This).data.u.drivecoll.coll, pclone as *mut *mut IUnknown);
}

unsafe extern "C" fn create_drivecoll_enum(collection: *mut drivecollection, newenum: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut enumvariant;

    *newenum = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<enumvariant>() as size_t) as *mut enumvariant;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(drivecollenumvariantvtbl);
    (*This).ref_ = 1 as LONG;
    (*This).data.u.drivecoll.coll = collection;
    (*This).data.u.drivecoll.cur = -(1) as INT;
    IDriveCollection_AddRef(core::ptr::addr_of_mut!((*collection).IDriveCollection_iface));

    *newenum = core::ptr::addr_of_mut!((*This).IEnumVARIANT_iface) as *mut IUnknown;

    return S_OK;
}

unsafe extern "system" fn foldercoll_QueryInterface(iface: *mut IFolderCollection, riid: REFIID, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut foldercollection = impl_from_IFolderCollection(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), obj);
    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IFolderCollection)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = core::ptr::addr_of_mut!((*This).IFolderCollection_iface) as *mut ::core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo)) != 0 {
        *obj = core::ptr::addr_of_mut!((*This).classinfo.IProvideClassInfo_iface) as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn foldercoll_AddRef(iface: *mut IFolderCollection) -> ULONG {
    let collection: *mut foldercollection = impl_from_IFolderCollection(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*collection).ref_) as *mut core::ffi::c_long) as ULONG;

    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn foldercoll_Release(iface: *mut IFolderCollection) -> ULONG {
    let collection: *mut foldercollection = impl_from_IFolderCollection(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*collection).ref_)) as ULONG;

    if ref_0 == 0 {
        SysFreeString((*collection).path);
        free(collection as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn foldercoll_GetTypeInfoCount(
    mut iface: *mut IFolderCollection,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut foldercollection = impl_from_IFolderCollection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn foldercoll_GetTypeInfo(
    iface: *mut IFolderCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("%p, %u, %lx, %p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IFolderCollection_tid, ppTInfo);
}

unsafe extern "system" fn foldercoll_GetIDsOfNames(
    iface: *mut IFolderCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    hr = get_typeinfo(IFolderCollection_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn foldercoll_Invoke(iface: *mut IFolderCollection, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IFolderCollection_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn foldercoll_Add(iface: *mut IFolderCollection, name: BSTR, folder: *mut *mut IFolder) -> HRESULT {
    let This: *mut foldercollection = impl_from_IFolderCollection(iface);
    FIXME!("(%p)->(%s %p): stub\n", This, debugstr_w(name as *const WCHAR), folder);
    return E_NOTIMPL;
}

unsafe extern "system" fn foldercoll_get_Item(iface: *mut IFolderCollection, key: VARIANT, folder: *mut *mut IFolder) -> HRESULT {
    let mut This: *mut foldercollection = impl_from_IFolderCollection(iface);
    FIXME!("(%p)->(%p): stub\n", This, folder);
    return E_NOTIMPL;
}

unsafe extern "system" fn foldercoll_get__NewEnum(
    iface: *mut IFolderCollection,
    newenum: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut foldercollection = impl_from_IFolderCollection(iface);
    TRACE!("(%p)->(%p)\n", This, newenum);
    if newenum.is_null() {
        return E_POINTER;
    }
    return create_foldercoll_enum(This, newenum);
}

unsafe extern "system" fn foldercoll_get_Count(
    iface: *mut IFolderCollection,
    count: *mut LONG,
) -> HRESULT {
    let mut This: *mut foldercollection = impl_from_IFolderCollection(iface);
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut handle: HANDLE = core::ptr::null_mut();
    WINE_TRACE!("(%p)->(%p)\n", This, count);
    if count.is_null() {
        return E_POINTER;
    }
    *count = 0;
    wcscpy(&raw mut pathW as *mut WCHAR, (*This).path as *const WCHAR);
    wcscat(&raw mut pathW as *mut WCHAR, RUSTCONV_WSTR_91C9DC2992DB.as_ptr());
    handle = FindFirstFileW(&raw mut pathW as *mut WCHAR as LPCWSTR, &raw mut data);
    if handle == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }
    loop {
        if is_dir_data(&raw mut data) != 0 {
            *count += 1;
        }
        if !(FindNextFileW(handle, &raw mut data) != 0) {
            break;
        }
    }
    FindClose(handle);
    return S_OK;
}

unsafe extern "C" fn create_foldercoll(path: BSTR, folders: *mut *mut IFolderCollection) -> HRESULT {
    let mut This: *mut foldercollection = ::core::ptr::null_mut::<foldercollection>();

    *folders = ::core::ptr::null_mut::<IFolderCollection>();

    This = malloc(core::mem::size_of::<foldercollection>() as size_t) as *mut foldercollection;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IFolderCollection_iface.lpVtbl = &raw const foldercollvtbl;
    (*This).ref_ = 1 as LONG;
    (*This).path = SysAllocString(path as *const OLECHAR);
    if (*This).path.is_null() {
        free(This as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    init_classinfo(
        &raw const CLSID_Folders,
        &raw mut (*This).IFolderCollection_iface as *mut IUnknown,
        &raw mut (*This).classinfo,
    );
    *folders = &raw mut (*This).IFolderCollection_iface;

    return S_OK;
}

unsafe extern "system" fn filecoll_QueryInterface(iface: *mut IFileCollection, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut filecollection = impl_from_IFileCollection(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IFileCollection)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch)) != 0 ||
        IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = core::ptr::addr_of_mut!((*This).IFileCollection_iface) as *mut core::ffi::c_void;
    }
    else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo)) != 0
    {
        *obj = core::ptr::addr_of_mut!((*This).classinfo.IProvideClassInfo_iface) as *mut core::ffi::c_void;
    }
    else
    {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn filecoll_AddRef(iface: *mut IFileCollection) -> ULONG {
    let collection: *mut filecollection = impl_from_IFileCollection(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*collection).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}
unsafe extern "system" fn filecoll_Release(iface: *mut IFileCollection) -> ULONG {
    let collection: *mut filecollection = impl_from_IFileCollection(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*collection).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        SysFreeString((*collection).path);
        free(collection as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn filecoll_GetTypeInfoCount(iface: *mut IFileCollection, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut filecollection = impl_from_IFileCollection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn filecoll_GetTypeInfo(
    mut iface: *mut IFileCollection,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("%p, %u, %lx, %p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IFileCollection_tid, ppTInfo);
}

unsafe extern "system" fn filecoll_GetIDsOfNames(
    iface: *mut IFileCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = get_typeinfo(IFileCollection_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}
unsafe extern "system" fn filecoll_Invoke(iface: *mut IFileCollection, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IFileCollection_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, (iface).cast(), dispIdMember, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn filecoll_get_Item(iface: *mut IFileCollection, Key: VARIANT, file: *mut *mut IFile) -> HRESULT {
    let mut This: *mut filecollection = impl_from_IFileCollection(iface);
    TRACE!("(%p)->(%p)\n", This, file);
    return E_NOTIMPL;
}

unsafe extern "system" fn filecoll_get__NewEnum(
    iface: *mut IFileCollection,
    ppenum: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut filecollection = impl_from_IFileCollection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ppenum);
    if ppenum.is_null() {
        return E_POINTER;
    }
    return create_filecoll_enum(This, ppenum);
}

unsafe extern "system" fn filecoll_get_Count(iface: *mut IFileCollection, count: *mut LONG) -> HRESULT {
    let This: *mut filecollection = impl_from_IFileCollection(iface);
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut handle: HANDLE;

    TRACE!("(%p)->(%p)\n", This, count);

    if count.is_null() {
        return E_POINTER;
    }

    *count = 0;

    wcscpy(core::ptr::addr_of_mut!(pathW) as *mut WCHAR, (*This).path);
    wcscat(core::ptr::addr_of_mut!(pathW) as *mut WCHAR, RUSTCONV_WSTR_91C9DC2992DB.as_ptr());
    handle = FindFirstFileW(core::ptr::addr_of_mut!(pathW) as *mut WCHAR as LPCWSTR, core::ptr::addr_of_mut!(data));
    if handle == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    loop {
        if is_file_data(core::ptr::addr_of_mut!(data)) != 0 {
            *count += 1;
        }
        if !(FindNextFileW(handle, core::ptr::addr_of_mut!(data)) != 0) {
            break;
        }
    }
    FindClose(handle);

    return S_OK;
}

unsafe extern "C" fn create_filecoll(path: BSTR, files: *mut *mut IFileCollection) -> HRESULT {
    let mut This: *mut filecollection = core::ptr::null_mut::<filecollection>();

    *files = core::ptr::null_mut::<IFileCollection>();

    This = malloc(core::mem::size_of::<filecollection>() as size_t) as *mut filecollection;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IFileCollection_iface.lpVtbl = core::ptr::addr_of!(filecollectionvtbl);
    (*This).ref_ = 1 as LONG;
    (*This).path = SysAllocString(path as *const OLECHAR);
    if (*This).path.is_null() {
        free(This as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    init_classinfo(
        core::ptr::addr_of!(CLSID_Files),
        core::ptr::addr_of_mut!((*This).IFileCollection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*This).classinfo),
    );
    *files = core::ptr::addr_of_mut!((*This).IFileCollection_iface);
    return S_OK;
}

unsafe extern "system" fn drivecoll_QueryInterface(iface: *mut IDriveCollection, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut drivecollection = impl_from_IDriveCollection(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDriveCollection)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = core::ptr::addr_of_mut!((*This).IDriveCollection_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo)) != 0 {
        *obj = core::ptr::addr_of_mut!((*This).classinfo.IProvideClassInfo_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn drivecoll_AddRef(iface: *mut IDriveCollection) -> ULONG {
    let collection: *mut drivecollection = impl_from_IDriveCollection(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        &raw mut (*collection).ref_ as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn drivecoll_Release(iface: *mut IDriveCollection) -> ULONG {
    let collection: *mut drivecollection = impl_from_IDriveCollection(iface);
    let mut ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*collection).ref_) as *mut i32,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, ref_0);
    if ref_0 == 0 {
        free(collection as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn drivecoll_GetTypeInfoCount(iface: *mut IDriveCollection, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut drivecollection = impl_from_IDriveCollection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn drivecoll_GetTypeInfo(
    mut iface: *mut IDriveCollection,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("%p, %u, %lx, %p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IDriveCollection_tid, ppTInfo);
}

unsafe extern "system" fn drivecoll_GetIDsOfNames(
    iface: *mut IDriveCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    hr = get_typeinfo(IDriveCollection_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn drivecoll_Invoke(
    iface: *mut IDriveCollection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IDriveCollection_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn drivecoll_get_Item(iface: *mut IDriveCollection, key: VARIANT, drive: *mut *mut IDrive) -> HRESULT {
    let mut This: *mut drivecollection = impl_from_IDriveCollection(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, drive);
    return E_NOTIMPL;
}

unsafe extern "system" fn drivecoll_get__NewEnum(
    mut iface: *mut IDriveCollection,
    mut ppenum: *mut *mut IUnknown,
) -> HRESULT {
    let mut This: *mut drivecollection = impl_from_IDriveCollection(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ppenum);
    if ppenum.is_null() {
        return E_POINTER;
    }
    return create_drivecoll_enum(This, ppenum);
}

unsafe extern "system" fn drivecoll_get_Count(iface: *mut IDriveCollection, count: *mut LONG) -> HRESULT {
    let This: *mut drivecollection = impl_from_IDriveCollection(iface);
    TRACE!("(%p)->(%p)\n", This, count);

    if count.is_null() {
        return E_POINTER;
    }

    *count = (*This).count;
    return S_OK;
}

unsafe extern "C" fn create_drivecoll(drives: *mut *mut IDriveCollection) -> HRESULT {
    let mut This: *mut drivecollection = core::ptr::null_mut::<drivecollection>();
    let mut mask: DWORD = 0;

    *drives = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<drivecollection>() as usize) as *mut drivecollection;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IDriveCollection_iface.lpVtbl = core::ptr::addr_of!(drivecollectionvtbl);
    (*This).ref_ = 1;
    mask = GetLogicalDrives();
    (*This).drives = mask;
    /* count set bits */
    (*This).count = 0;
    while mask != 0 {
        mask &= mask.wrapping_sub(1);
        (*This).count += 1;
    }

    init_classinfo(
        core::ptr::addr_of!(CLSID_Drives),
        core::ptr::addr_of_mut!((*This).IDriveCollection_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*This).classinfo),
    );
    *drives = core::ptr::addr_of_mut!((*This).IDriveCollection_iface);
    return S_OK;
}

unsafe extern "system" fn folder_QueryInterface(iface: *mut IFolder, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);

    *obj = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IFolder) != 0
        || IsEqualIID!(riid, &raw const IID_IDispatch) != 0
        || IsEqualIID!(riid, &raw const IID_IUnknown) != 0
    {
        *obj = &raw mut (*This).IFolder_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IProvideClassInfo) != 0 {
        *obj = &raw mut (*This).classinfo.IProvideClassInfo_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn folder_AddRef(iface: *mut IFolder) -> ULONG {
    let folder: *mut folder = impl_from_IFolder(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*folder).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_;
}
unsafe extern "system" fn folder_Release(iface: *mut IFolder) -> ULONG {
    let folder: *mut folder = impl_from_IFolder(iface);
    let mut ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*folder).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        SysFreeString((*folder).path);
        free(folder as *mut core::ffi::c_void);
    }

    return ref_;
}

unsafe extern "system" fn folder_GetTypeInfoCount(iface: *mut IFolder, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);
    TRACE!("(%p)->(%p)\n", This, pctinfo);
    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn folder_GetTypeInfo(
    mut iface: *mut IFolder,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    WINE_TRACE!("%p, %u, %lx, %p.\n", iface, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IFolder_tid, ppTInfo);
}

unsafe extern "system" fn folder_GetIDsOfNames(iface: *mut IFolder, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);

    hr = get_typeinfo(IFolder_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn folder_Invoke(iface: *mut IFolder, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IFolder_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, iface as PVOID, dispIdMember as MEMBERID, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn folder_get_Path(iface: *mut IFolder, path: *mut BSTR) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);

    if path.is_null() {
        return E_POINTER;
    }

    *path = SysAllocString((*This).path as *const OLECHAR);
    return if !(*path).is_null() { S_OK } else { E_OUTOFMEMORY };
}

unsafe extern "system" fn folder_get_Name(iface: *mut IFolder, name: *mut BSTR) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);
    let mut ptr: *mut WCHAR;

    TRACE!("(%p)->(%p)\n", This, name);

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut();

    ptr = wcsrchr((*This).path as *const wchar_t, '\\' as i32 as wchar_t) as *mut WCHAR;
    if !ptr.is_null() {
        *name = SysAllocString(ptr.offset(1 as isize));
        TRACE!("%s\n", debugstr_w(*name as *const WCHAR));
        if (*name).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn folder_put_Name(iface: *mut IFolder, name: BSTR) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_w(name as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_ShortPath(iface: *mut IFolder, path: *mut BSTR) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, path);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_ShortName(iface: *mut IFolder, name: *mut BSTR) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, name);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_Drive(iface: *mut IFolder, drive: *mut *mut IDrive) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, drive);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_ParentFolder(iface: *mut IFolder, parent: *mut *mut IFolder) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    FIXME!("(%p)->(%p): stub\n", This, parent);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_Attributes(iface: *mut IFolder, attr: *mut FileAttribute) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);
    FIXME!("(%p)->(%p): stub\n", This, attr);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_put_Attributes(iface: *mut IFolder, attr: FileAttribute) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    FIXME!("(%p)->(0x%x): stub\n", This, attr as u32);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_DateCreated(iface: *mut IFolder, date: *mut DATE) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, date);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_DateLastModified(
    mut iface: *mut IFolder,
    mut date: *mut DATE,
) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, date);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_DateLastAccessed(iface: *mut IFolder, date: *mut DATE) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, date);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_Type(iface: *mut IFolder, type_0: *mut BSTR) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, type_0);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_Delete(iface: *mut IFolder, force: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    FIXME!("(%p)->(%x): stub\n", This, force as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_Copy(iface: *mut IFolder, dest: BSTR, overwrite: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%s %x): stub\n", This, debugstr_w(dest as *const WCHAR), overwrite as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_Move(iface: *mut IFolder, dest: BSTR) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%s): stub\n", This, debugstr_w(dest as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_IsRootFolder(iface: *mut IFolder, isroot: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", This, isroot);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_Size(iface: *mut IFolder, size: *mut VARIANT) -> HRESULT {
    let mut This: *mut folder = impl_from_IFolder(iface);
    FIXME!("(%p)->(%p): stub\n", This, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn folder_get_SubFolders(iface: *mut IFolder, folders: *mut *mut IFolderCollection) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);

    if folders.is_null() {
        return E_POINTER;
    }

    return create_foldercoll((*This).path, folders);
}

unsafe extern "system" fn folder_get_Files(iface: *mut IFolder, files: *mut *mut IFileCollection) -> HRESULT {
    let This: *mut folder = impl_from_IFolder(iface);

    TRACE!("(%p)->(%p)\n", This, files);

    if files.is_null() {
        return E_POINTER;
    }

    return create_filecoll((*This).path, files);
}

unsafe extern "system" fn folder_CreateTextFile(
    iface: *mut IFolder,
    filename: BSTR,
    overwrite: VARIANT_BOOL,
    unicode: VARIANT_BOOL,
    stream: *mut *mut ITextStream,
) -> HRESULT {
    let mut disposition: DWORD = 0;
    let mut path: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    let This: *mut folder = impl_from_IFolder(iface);

    WINE_TRACE!("%p %s %d %d %p\n", iface, debugstr_w(filename as *const WCHAR), overwrite as ::core::ffi::c_int, unicode as ::core::ffi::c_int, stream);

    hres = build_path((*This).path, filename, core::ptr::addr_of_mut!(path));
    if hres < 0 {
        return hres;
    }

    disposition = (if overwrite as ::core::ffi::c_int == (VARIANT_TRUE) as _ {
        CREATE_ALWAYS
    } else {
        CREATE_NEW
    }) as DWORD;

    hres = create_textstream(
        path as *const WCHAR,
        disposition,
        ForWriting,
        (if unicode as ::core::ffi::c_int != 0 {
            TristateTrue as ::core::ffi::c_int
        } else {
            TristateFalse as ::core::ffi::c_int
        }) as Tristate,
        stream,
    );
    SysFreeString(path);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn create_folder(path: *const WCHAR, folder: *mut *mut IFolder) -> HRESULT {
    let mut object: *mut folder = core::ptr::null_mut();
    let mut len: DWORD;

    *folder = core::ptr::null_mut();

    object = malloc(core::mem::size_of::<folder>()) as *mut folder;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IFolder_iface.lpVtbl = core::ptr::addr_of!(foldervtbl);
    (*object).ref_ = 1 as LONG;

    len = GetFullPathNameW(
        path as LPCWSTR,
        0 as DWORD,
        core::ptr::null_mut::<WCHAR>(),
        core::ptr::null_mut::<LPWSTR>(),
    );
    if len == 0 {
        free(object as *mut core::ffi::c_void);
        return E_FAIL;
    }

    (*object).path = SysAllocStringLen(core::ptr::null::<OLECHAR>(), len as UINT);
    if (*object).path.is_null() {
        free(object as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    if GetFullPathNameW(
        path as LPCWSTR,
        len,
        (*object).path as LPWSTR,
        core::ptr::null_mut::<LPWSTR>(),
    ) == 0
    {
        SysFreeString((*object).path);
        free(object as *mut core::ffi::c_void);
        return E_FAIL;
    }

    init_classinfo(
        core::ptr::addr_of!(CLSID_Folder),
        core::ptr::addr_of_mut!((*object).IFolder_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*object).classinfo),
    );
    *folder = core::ptr::addr_of_mut!((*object).IFolder_iface);

    return S_OK;
}
unsafe extern "system" fn file_QueryInterface(iface: *mut IFile, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_TRACE!("(%p)->(%s %p)\n", This, debugstr_guid(riid as *const _GUID), obj);

    *obj = core::ptr::null_mut();

    if ((IsEqualIID!(riid, &raw const IID_IFile)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IDispatch)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0)
    {
        *obj = &raw mut (*This).IFile_iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IProvideClassInfo) != 0 {
        *obj = &raw mut (*This).classinfo.IProvideClassInfo_iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn file_AddRef(iface: *mut IFile) -> ULONG {
    let file: *mut file = impl_from_IFile(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*file).ref_) as *mut LONG);

    return ref_ as ULONG;
}

unsafe extern "system" fn file_Release(iface: *mut IFile) -> ULONG {
    let file: *mut file = impl_from_IFile(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*file).ref_) as *mut LONG);

    if ref_0 == 0 {
        free((*file).path as *mut core::ffi::c_void);
        free(file as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn file_GetTypeInfoCount(
    mut iface: *mut IFile,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn file_GetTypeInfo(
    iface: *mut IFile,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return get_typeinfo(IFile_tid, ppTInfo);
}

unsafe extern "system" fn file_GetIDsOfNames(
    mut iface: *mut IFile,
    riid: REFIID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    hr = get_typeinfo(IFile_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn file_Invoke(
    iface: *mut IFile,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as core::ffi::c_int, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IFile_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn file_get_Path(iface: *mut IFile, path: *mut BSTR) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, path);
    if path.is_null() {
        return E_POINTER;
    }
    *path = SysAllocString((*This).path);
    if (*path).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn file_get_Name(iface: *mut IFile, name: *mut BSTR) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    let mut ptr: *mut WCHAR;

    TRACE!("(%p)->(%p)\n", This, name);

    if name.is_null() {
        return E_POINTER;
    }

    *name = core::ptr::null_mut();

    ptr = wcsrchr((*This).path, '\\' as u16) as *mut WCHAR;
    if !ptr.is_null() {
        *name = SysAllocString(ptr.offset(1 as isize));

        TRACE!("%s\n", debugstr_w(*name as *const WCHAR));

        if (*name).is_null() {
            return E_OUTOFMEMORY;
        }
    } else {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn file_put_Name(iface: *mut IFile, pbstrName: BSTR) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(pbstrName as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn file_get_ShortPath(
    mut iface: *mut IFile,
    mut pbstrPath: *mut BSTR,
) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pbstrPath);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_get_ShortName(iface: *mut IFile, pbstrName: *mut BSTR) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pbstrName);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_get_Drive(iface: *mut IFile, ppdrive: *mut *mut IDrive) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    TRACE!("(%p)->(%p)\n", This, ppdrive);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_get_ParentFolder(iface: *mut IFile, ppfolder: *mut *mut IFolder) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, ppfolder);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_get_Attributes(iface: *mut IFile, pfa: *mut FileAttribute) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    let mut fa: DWORD = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, pfa);
    if pfa.is_null() {
        return E_POINTER;
    }
    fa = GetFileAttributesW((*This).path as LPCWSTR);
    if fa == INVALID_FILE_ATTRIBUTES {
        return create_error(GetLastError());
    }
    *pfa = (fa
        & (FILE_ATTRIBUTE_READONLY
            | FILE_ATTRIBUTE_HIDDEN
            | FILE_ATTRIBUTE_SYSTEM
            | FILE_ATTRIBUTE_DIRECTORY
            | FILE_ATTRIBUTE_ARCHIVE
            | FILE_ATTRIBUTE_REPARSE_POINT
            | FILE_ATTRIBUTE_COMPRESSED) as DWORD) as FileAttribute;
    return S_OK;
}

unsafe extern "system" fn file_put_Attributes(iface: *mut IFile, pfa: FileAttribute) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);

    return if SetFileAttributesW((*This).path as LPCWSTR, pfa as DWORD) != 0 {
        S_OK
    } else {
        create_error(GetLastError())
    };
}

unsafe extern "C" fn get_date_from_filetime(ft: *const FILETIME, date: *mut DATE) -> HRESULT {
    let mut ftlocal: FILETIME = core::mem::zeroed();
    let mut st: SYSTEMTIME = core::mem::zeroed();

    if date.is_null() {
        return E_POINTER;
    }

    FileTimeToLocalFileTime(ft, core::ptr::addr_of_mut!(ftlocal));
    FileTimeToSystemTime(core::ptr::addr_of_mut!(ftlocal), core::ptr::addr_of_mut!(st));
    SystemTimeToVariantTime(core::ptr::addr_of_mut!(st), date as *mut ::core::ffi::c_double);

    return S_OK;
}

unsafe extern "system" fn file_get_DateCreated(iface: *mut IFile, date: *mut DATE) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    let mut attrs: WIN32_FILE_ATTRIBUTE_DATA = core::mem::zeroed();

    WINE_TRACE!("(%p)->(%p)\n", This, date);

    if GetFileAttributesExW(
        (*This).path as LPCWSTR,
        GetFileExInfoStandard,
        core::ptr::addr_of_mut!(attrs) as PVOID,
    ) != 0
    {
        return get_date_from_filetime(
            core::ptr::addr_of_mut!(attrs.ftCreationTime),
            date,
        );
    }

    return E_FAIL;
}

unsafe extern "system" fn file_get_DateLastModified(iface: *mut IFile, date: *mut DATE) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    let mut attrs: WIN32_FILE_ATTRIBUTE_DATA = core::mem::zeroed();
    WINE_TRACE!("(%p)->(%p)\n", This, date);
    if GetFileAttributesExW(
        (*This).path as LPCWSTR,
        GetFileExInfoStandard,
        &raw mut attrs as PVOID,
    ) != 0
    {
        return get_date_from_filetime(&raw mut attrs.ftLastWriteTime, date);
    }
    return E_FAIL;
}

unsafe extern "system" fn file_get_DateLastAccessed(iface: *mut IFile, pdate: *mut DATE) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    TRACE!("(%p)->(%p)\n", This, pdate);
    return E_NOTIMPL;
}
unsafe extern "system" fn file_get_Size(mut iface: *mut IFile, mut pvarSize: *mut VARIANT) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut fd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut f: HANDLE = core::ptr::null_mut();

    TRACE!("(%p)->(%p)\n", This, pvarSize);

    if pvarSize.is_null() {
        return E_POINTER;
    }

    f = FindFirstFileW((*This).path as LPCWSTR, core::ptr::addr_of_mut!(fd));
    if f == INVALID_HANDLE_VALUE {
        return create_error(GetLastError());
    }
    FindClose(f);

    size.u.LowPart = fd.nFileSizeLow;
    size.u.HighPart = fd.nFileSizeHigh;

    return variant_from_largeint(core::ptr::addr_of_mut!(size), pvarSize);
}

unsafe extern "system" fn file_get_Type(iface: *mut IFile, pbstrType: *mut BSTR) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    FIXME!("(%p)->(%p)\n", This, pbstrType);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_Delete(iface: *mut IFile, Force: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, Force as ::core::ffi::c_int);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_Copy(iface: *mut IFile, Destination: BSTR, OverWriteFiles: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_FIXME!("(%p)->(%s %x)\n", This, debugstr_w(Destination as *const WCHAR), OverWriteFiles as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn file_Move(iface: *mut IFile, Destination: BSTR) -> HRESULT {
    let This: *mut file = impl_from_IFile(iface);
    TRACE!("(%p)->(%s)\n", This, debugstr_w(Destination as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn file_OpenAsTextStream(iface: *mut IFile, mode: IOMode, format: Tristate, stream: *mut *mut ITextStream) -> HRESULT {
    let mut This: *mut file = impl_from_IFile(iface);
    WINE_TRACE!("(%p)->(%d %d %p)\n", This, mode as ::core::ffi::c_uint, format as ::core::ffi::c_int, stream);
    return create_textstream((*This).path, OPEN_EXISTING as DWORD, mode, format, stream);
}

unsafe extern "C" fn create_file(path: BSTR, file: *mut *mut IFile) -> HRESULT {
    let mut f: *mut file = core::ptr::null_mut();
    let mut len: DWORD;
    let mut attrs: DWORD;

    *file = core::ptr::null_mut();

    f = malloc(core::mem::size_of::<file>() as size_t) as *mut file;
    if f.is_null() {
        return E_OUTOFMEMORY;
    }

    (*f).IFile_iface.lpVtbl = core::ptr::addr_of!(file_vtbl);
    (*f).ref_ = 1;

    len = GetFullPathNameW(path as LPCWSTR, 0, core::ptr::null_mut(), core::ptr::null_mut());
    if len == 0 {
        free(f as *mut core::ffi::c_void);
        return E_FAIL;
    }

    (*f).path = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
    if (*f).path.is_null() {
        free(f as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    if GetFullPathNameW(path as LPCWSTR, len, (*f).path as LPWSTR, core::ptr::null_mut()) == 0 {
        free((*f).path as *mut core::ffi::c_void);
        free(f as *mut core::ffi::c_void);
        return E_FAIL;
    }

    attrs = GetFileAttributesW((*f).path as LPCWSTR);
    if attrs == INVALID_FILE_ATTRIBUTES || (attrs & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_DEVICE)) != 0 {
        free((*f).path as *mut core::ffi::c_void);
        free(f as *mut core::ffi::c_void);
        return create_error(GetLastError());
    }

    init_classinfo(
        core::ptr::addr_of!(CLSID_File),
        core::ptr::addr_of_mut!((*f).IFile_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*f).classinfo),
    );
    *file = core::ptr::addr_of_mut!((*f).IFile_iface);
    return S_OK;
}

unsafe extern "system" fn filesys_QueryInterface(iface: *mut IFileSystem3, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut filesystem = impl_from_IFileSystem3(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IFileSystem3)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IFileSystem)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *ppvObject = core::ptr::addr_of_mut!((*This).IFileSystem3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo)) != false {
        *ppvObject = core::ptr::addr_of_mut!((*This).classinfo.IProvideClassInfo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatchEx)) != false {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IObjectWithSite)) != false {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppvObject as *mut IUnknown);

    return S_OK;
}
unsafe extern "system" fn filesys_AddRef(iface: *mut IFileSystem3) -> ULONG {
    // TRACE("%p\n", iface);
    2
}
unsafe extern "system" fn filesys_Release(iface: *mut IFileSystem3) -> ULONG {
    // TRACE("%p\n", iface);
    1
}
unsafe extern "system" fn filesys_GetTypeInfoCount(
    mut iface: *mut IFileSystem3,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    WINE_TRACE!("(%p)->(%p)\n", iface, pctinfo);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn filesys_GetTypeInfo(
    iface: *mut IFileSystem3,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    return get_typeinfo(IFileSystem3_tid, ppTInfo);
}

unsafe extern "system" fn filesys_GetIDsOfNames(
    iface: *mut IFileSystem3,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IFileSystem3_tid, core::ptr::addr_of_mut!(typeinfo));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn filesys_Invoke(iface: *mut IFileSystem3, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IFileSystem3_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, (iface).cast(), dispIdMember, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }

    return hr;
}

unsafe extern "system" fn filesys_get_Drives(
    mut iface: *mut IFileSystem3,
    mut ppdrives: *mut *mut IDriveCollection,
) -> HRESULT {
    WINE_TRACE!("%p %p\n", iface, ppdrives);
    return create_drivecoll(ppdrives);
}
unsafe extern "system" fn filesys_BuildPath(
    iface: *mut IFileSystem3,
    Path: BSTR,
    Name: BSTR,
    Result: *mut BSTR,
) -> HRESULT {
    if Result.is_null() {
        return E_POINTER;
    }

    return build_path(Path, Name, Result);
}

unsafe extern "system" fn filesys_GetDriveName(iface: *mut IFileSystem3, path: BSTR, drive: *mut BSTR) -> HRESULT {
    if drive.is_null() {
        return E_POINTER;
    }
    *drive = core::ptr::null_mut();
    if !path.is_null()
        && lstrlenW(path as LPCWSTR) > 1
        && *path.offset(1 as isize) as i32 == ':' as i32
    {
        *drive = SysAllocStringLen(path as *const OLECHAR, 2 as UINT);
    }
    return S_OK;
}

unsafe extern "C" fn get_parent_folder_name(path: *const WCHAR, len: DWORD) -> DWORD {
    let mut i: ::core::ffi::c_int = 0;

    if path.is_null() {
        return 0 as DWORD;
    }

    i = len.wrapping_sub(1 as DWORD) as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        if *path.offset(i as isize) as ::core::ffi::c_int != '/' as i32
            && *path.offset(i as isize) as ::core::ffi::c_int != '\\' as i32
        {
            break;
        }
        i -= 1;
    }

    while i >= 0 as ::core::ffi::c_int {
        if *path.offset(i as isize) as ::core::ffi::c_int == '/' as i32
            || *path.offset(i as isize) as ::core::ffi::c_int == '\\' as i32
        {
            break;
        }
        i -= 1;
    }

    while i >= 0 as ::core::ffi::c_int {
        if *path.offset(i as isize) as ::core::ffi::c_int != '/' as i32
            && *path.offset(i as isize) as ::core::ffi::c_int != '\\' as i32
        {
            break;
        }
        i -= 1;
    }

    if i < 0 as ::core::ffi::c_int {
        return 0 as DWORD;
    }

    if *path.offset(i as isize) as ::core::ffi::c_int == ':' as i32
        && i == 1 as ::core::ffi::c_int
    {
        i += 1;
    }
    return (i + 1 as ::core::ffi::c_int) as DWORD;
}

unsafe extern "system" fn filesys_GetParentFolderName(
    iface: *mut IFileSystem3,
    Path: BSTR,
    pbstrResult: *mut BSTR,
) -> HRESULT {
    let mut len: DWORD;

    if pbstrResult.is_null() {
        return E_POINTER;
    }

    len = get_parent_folder_name(Path as *const WCHAR, SysStringLen(Path) as DWORD);
    if len == 0 {
        *pbstrResult = core::ptr::null_mut();
        return S_OK;
    }

    *pbstrResult = SysAllocStringLen(Path as *const OLECHAR, len as UINT);
    if (*pbstrResult).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}
unsafe extern "system" fn filesys_GetFileName(
    mut iface: *mut IFileSystem3,
    mut Path: BSTR,
    mut pbstrResult: *mut BSTR,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    WINE_TRACE!("%p %s %p\n", iface, debugstr_w(Path as *const WCHAR), pbstrResult);
    if pbstrResult.is_null() {
        return E_POINTER;
    }
    if Path.is_null() {
        *pbstrResult = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    end = lstrlenW(Path as LPCWSTR) - 1;
    while end >= 0 {
        if *Path.offset(end as isize) as ::core::ffi::c_int != '/' as i32
            && *Path.offset(end as isize) as ::core::ffi::c_int != '\\' as i32
        {
            break;
        }
        end -= 1;
    }
    i = end;
    while i >= 0 {
        if *Path.offset(i as isize) as ::core::ffi::c_int == '/' as i32
            || *Path.offset(i as isize) as ::core::ffi::c_int == '\\' as i32
        {
            break;
        }
        i -= 1;
    }
    i += 1;
    if i > end
        || i == 0
            && end == 1
            && *Path.offset(1 as isize) as ::core::ffi::c_int == ':' as i32
    {
        *pbstrResult = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    *pbstrResult = SysAllocStringLen(
        Path.offset(i as isize) as *const OLECHAR,
        (end - i + 1) as UINT,
    );
    if (*pbstrResult).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}
unsafe extern "system" fn filesys_GetBaseName(
    mut iface: *mut IFileSystem3,
    mut Path: BSTR,
    mut pbstrResult: *mut BSTR,
) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    WINE_TRACE!("%p %s %p\n", iface, debugstr_w(Path as *const WCHAR), pbstrResult);
    if pbstrResult.is_null() {
        return E_POINTER;
    }
    if Path.is_null() {
        *pbstrResult = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    end = lstrlenW(Path as LPCWSTR) - 1;
    while end >= 0 {
        if *Path.offset(end as isize) as ::core::ffi::c_int != '/' as i32
            && *Path.offset(end as isize) as ::core::ffi::c_int != '\\' as i32
        {
            break;
        }
        end -= 1;
    }
    i = end;
    while i >= 0 {
        if *Path.offset(i as isize) as ::core::ffi::c_int == '.' as i32
            && *Path.offset((end + 1) as isize) as ::core::ffi::c_int
                != '.' as i32
        {
            end = i - 1;
        }
        if *Path.offset(i as isize) as ::core::ffi::c_int == '/' as i32
            || *Path.offset(i as isize) as ::core::ffi::c_int == '\\' as i32
        {
            break;
        }
        i -= 1;
    }
    i += 1;
    if i > end
        && *Path.offset((end + 1) as isize) as ::core::ffi::c_int
            != '.' as i32
        || i == 0
            && end == 1
            && *Path.offset(1 as isize) as ::core::ffi::c_int == ':' as i32
    {
        *pbstrResult = ::core::ptr::null_mut::<OLECHAR>();
        return S_OK;
    }
    *pbstrResult = SysAllocStringLen(
        Path.offset(i as isize) as *const OLECHAR,
        (end - i + 1) as UINT,
    );
    if (*pbstrResult).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn filesys_GetExtensionName(iface: *mut IFileSystem3, path: BSTR, ext: *mut BSTR) -> HRESULT {
    let mut len: INT;

    *ext = core::ptr::null_mut();
    len = SysStringLen(path) as INT;
    while len != 0 {
        if *path.offset((len - 1) as isize) == '.' as u16 {
            *ext = SysAllocString(path.offset(len as isize));
            if (*ext).is_null() {
                return E_OUTOFMEMORY;
            }
            break;
        }
        len -= 1;
    }

    return S_OK;
}

unsafe extern "system" fn filesys_GetAbsolutePathName(
    mut iface: *mut IFileSystem3,
    mut path: BSTR,
    mut pbstrResult: *mut BSTR,
) -> HRESULT {
    let mut buf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ch: WCHAR = 0;
    let mut i: DWORD = 0;
    let mut beg: DWORD = 0;
    let mut len: DWORD = 0;
    let mut exp_len: DWORD = 0;
    let mut fdata: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut fh: HANDLE = core::ptr::null_mut();
    WINE_TRACE!("%p, %s, %p.\n", iface, debugstr_w(path as *const WCHAR), pbstrResult);
    if pbstrResult.is_null() {
        return E_POINTER;
    }
    len = GetFullPathNameW(
        if !path.is_null() {
            path as *const u16
        } else {
            RUSTCONV_WSTR_C245AFF91259.as_ptr()
        },
        MAX_PATH as DWORD,
        &raw mut buf as LPWSTR,
        core::ptr::null_mut(),
    );
    if len == 0 {
        return E_FAIL;
    }
    buf[0 as usize] =
        towupper(buf[0 as usize]) as WCHAR;
    if len > 3 as DWORD
        && buf[len.wrapping_sub(1 as DWORD) as usize] as ::core::ffi::c_int
            == '\\' as i32
    {
        len = len.wrapping_sub(1);
        buf[len as usize] = 0 as WCHAR;
    }
    beg = 3 as DWORD;
    i = 3 as DWORD;
    while i <= len {
        if !(buf[i as usize] as ::core::ffi::c_int != '\\' as i32
            && buf[i as usize] as ::core::ffi::c_int != 0)
        {
            ch = buf[i as usize];
            buf[i as usize] = 0 as WCHAR;
            fh = FindFirstFileW(&raw mut buf as *mut WCHAR as LPCWSTR, &raw mut fdata);
            if fh == INVALID_HANDLE_VALUE {
                break;
            }
            exp_len = lstrlenW(&raw mut fdata.cFileName as *mut WCHAR as LPCWSTR)
                as DWORD;
            if exp_len == i.wrapping_sub(beg) {
                memcpy(
                    (&raw mut buf as *mut WCHAR).offset(beg as isize) as *mut ::core::ffi::c_void,
                    &raw mut fdata.cFileName as *mut WCHAR as *const ::core::ffi::c_void,
                    (exp_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                );
            }
            FindClose(fh);
            buf[i as usize] = ch;
            beg = i.wrapping_add(1 as DWORD);
        }
        i = i.wrapping_add(1);
    }
    *pbstrResult = SysAllocString(&raw mut buf as *mut WCHAR);
    if (*pbstrResult).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn filesys_GetTempName(iface: *mut IFileSystem3, result: *mut BSTR) -> HRESULT {
    let mut random: DWORD = 0;

    if result.is_null() {
        return E_POINTER;
    }

    *result = SysAllocStringLen(core::ptr::null_mut(), 12);
    if (*result).is_null() {
        return E_OUTOFMEMORY;
    }

    if RtlGenRandom(
        core::ptr::addr_of_mut!(random) as PVOID,
        core::mem::size_of::<DWORD>() as ULONG,
    ) == 0
    {
        SysFreeString(*result);
        return E_FAIL;
    }

    swprintf(
        *result,
        13,
        RUSTCONV_WSTR_08A161513451.as_ptr(),
        random & 0xfffff,
    );
    return S_OK;
}

unsafe extern "system" fn filesys_DriveExists(
    iface: *mut IFileSystem3,
    DriveSpec: BSTR,
    pfExists: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut len: UINT = 0;
    let mut driveletter: WCHAR = 0;
    if pfExists.is_null() {
        return E_POINTER;
    }
    *pfExists = VARIANT_FALSE;
    len = SysStringLen(DriveSpec);
    if len >= 1 as UINT {
        driveletter = towupper(
            *DriveSpec.offset(0 as isize) as wint_t
        ) as WCHAR;
        if driveletter as i32 >= 'A' as i32
            && driveletter as i32 <= 'Z' as i32
            && (len < 2 as UINT
                || *DriveSpec.offset(1 as isize) as i32 == ':' as i32)
            && (len < 3 as UINT
                || *DriveSpec.offset(2 as isize) as i32 == '\\' as i32)
        {
            let root: [WCHAR; 4] = [
                driveletter,
                ':' as i32 as WCHAR,
                '\\' as i32 as WCHAR,
                0 as WCHAR,
            ];
            let mut drivetype: UINT = GetDriveTypeW(&raw const root as LPCWSTR);
            *pfExists = (if drivetype != DRIVE_NO_ROOT_DIR as UINT
                && drivetype != DRIVE_UNKNOWN as UINT
            {
                VARIANT_TRUE as i32
            } else {
                VARIANT_FALSE as i32
            }) as VARIANT_BOOL;
        }
    }
    return S_OK;
}

unsafe extern "system" fn filesys_FileExists(iface: *mut IFileSystem3, path: BSTR, ret: *mut VARIANT_BOOL) -> HRESULT {
    let mut attrs: DWORD;

    if ret.is_null() { return E_POINTER; }

    attrs = GetFileAttributesW(path as LPCWSTR);
    *ret = if attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_DIRECTORY) == 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn filesys_FolderExists(iface: *mut IFileSystem3, path: BSTR, ret: *mut VARIANT_BOOL) -> HRESULT {
    let mut attrs: DWORD = 0;
    let _ = iface;

    if ret.is_null() { return E_POINTER; }

    attrs = GetFileAttributesW(path as LPCWSTR);
    *ret = if attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    return S_OK;
}

unsafe extern "system" fn filesys_GetDrive(
    mut iface: *mut IFileSystem3,
    mut DriveSpec: BSTR,
    mut ppdrive: *mut *mut IDrive,
) -> HRESULT {
    let mut len: UINT = 0;
    let mut hr: HRESULT = 0;
    let mut driveletter: WCHAR = 0;
    let mut drive_exists: VARIANT_BOOL = 0;
    TRACE!(
        "%p %s %p\n",
        iface,
        debugstr_w(DriveSpec as *const WCHAR),
        ppdrive
    );
    if ppdrive.is_null() {
        return E_POINTER;
    }
    *ppdrive = core::ptr::null_mut::<IDrive>();
    len = SysStringLen(DriveSpec);
    if len == 0 {
        return E_INVALIDARG;
    } else if len <= 3 as UINT {
        driveletter = towupper(
            *DriveSpec.offset(0 as isize) as wint_t
        ) as WCHAR;
        if (driveletter as i32) < 'A' as i32
            || driveletter as i32 > 'Z' as i32
            || (len >= 2 as UINT
                && *DriveSpec.offset(1 as isize) as i32 != ':' as i32)
            || (len == 3 as UINT
                && *DriveSpec.offset(2 as isize) as i32 != '\\' as i32)
        {
            return E_INVALIDARG;
        }
        hr = IFileSystem3_DriveExists(
            iface,
            DriveSpec,
            core::ptr::addr_of_mut!(drive_exists),
        );
        if hr < 0 {
            return hr;
        }
        if drive_exists == VARIANT_FALSE {
            return CTL_E_DEVICEUNAVAILABLE;
        }
        return create_drive(driveletter, ppdrive);
    } else {
        if *DriveSpec.offset(0 as isize) as i32 != '\\' as i32
            || *DriveSpec.offset(1 as isize) as i32 != '\\' as i32
        {
            return E_INVALIDARG;
        }
        FIXME!(
            "%s not implemented yet\n",
            debugstr_w(DriveSpec as *const WCHAR)
        );
        return E_NOTIMPL;
    }
}

unsafe extern "system" fn filesys_GetFile(
    iface: *mut IFileSystem3,
    FilePath: BSTR,
    ppfile: *mut *mut IFile,
) -> HRESULT {
    if ppfile.is_null() {
        return E_POINTER;
    }
    if FilePath.is_null() {
        return E_INVALIDARG;
    }
    return create_file(FilePath, ppfile);
}
unsafe extern "system" fn filesys_GetFolder(
    iface: *mut IFileSystem3,
    FolderPath: BSTR,
    folder: *mut *mut IFolder,
) -> HRESULT {
    let mut attrs: DWORD = 0;
    WINE_TRACE!("%p %s %p\n", iface, debugstr_w(FolderPath as *const WCHAR), folder);
    if folder.is_null() {
        return E_POINTER;
    }
    *folder = core::ptr::null_mut::<IFolder>();
    if FolderPath.is_null() {
        return E_INVALIDARG;
    }
    attrs = GetFileAttributesW(FolderPath as LPCWSTR);
    if attrs == INVALID_FILE_ATTRIBUTES || (attrs & (FILE_ATTRIBUTE_DIRECTORY as DWORD)) == 0 {
        return CTL_E_PATHNOTFOUND;
    }
    return create_folder(FolderPath as *const WCHAR, folder);
}

unsafe extern "system" fn filesys_GetSpecialFolder(
    iface: *mut IFileSystem3,
    SpecialFolder: SpecialFolderConst,
    folder: *mut *mut IFolder,
) -> HRESULT {
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ret: DWORD;

    if folder.is_null() {
        return E_POINTER;
    }

    *folder = core::ptr::null_mut::<IFolder>();

    match SpecialFolder as u32 {
        // WindowsFolder
        0 => {
            ret = GetWindowsDirectoryW(
                core::ptr::addr_of_mut!(pathW) as LPWSTR,
                ARRAY_SIZE!(pathW) as UINT,
            ) as DWORD;
        }
        // SystemFolder
        1 => {
            ret = GetSystemDirectoryW(
                core::ptr::addr_of_mut!(pathW) as LPWSTR,
                ARRAY_SIZE!(pathW) as UINT,
            ) as DWORD;
        }
        // TemporaryFolder
        2 => {
            ret = GetTempPathW(
                ARRAY_SIZE!(pathW) as DWORD,
                core::ptr::addr_of_mut!(pathW) as LPWSTR,
            );
            /* we don't want trailing backslash */
            if ret != 0
                && pathW[ret.wrapping_sub(1 as DWORD) as usize] as i32
                    == '\\' as i32
            {
                pathW[ret.wrapping_sub(1 as DWORD) as usize] =
                    0 as WCHAR;
            }
        }
        _ => {
            FIXME!("unknown special folder type, %d\n", SpecialFolder as u32);
            return E_INVALIDARG;
        }
    }

    if ret == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    return create_folder(core::ptr::addr_of_mut!(pathW) as *mut WCHAR, folder);
}

unsafe extern "C" fn delete_file(
    mut file: *const WCHAR,
    mut file_len: DWORD,
    mut force: VARIANT_BOOL,
) -> HRESULT {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut len: DWORD = 0;
    let mut name_len: DWORD = 0;
    let mut ffd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut f: HANDLE = core::ptr::null_mut();

    f = FindFirstFileW(file as LPCWSTR, &raw mut ffd);
    if f == INVALID_HANDLE_VALUE {
        return create_error(GetLastError());
    }

    len = get_parent_folder_name(file, file_len);
    if len.wrapping_add(1) >= MAX_PATH {
        FindClose(f);
        return E_FAIL;
    }
    if len != 0 {
        memcpy(
            &raw mut path as *mut WCHAR as *mut core::ffi::c_void,
            file as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        let fresh0 = len;
        len = len.wrapping_add(1);
        path[fresh0 as usize] = '\\' as u16;
    }

    loop {
        'body: {
            if (ffd.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_DEVICE)) != 0 {
                break 'body;
            }

            name_len = lstrlenW(&raw mut ffd.cFileName as *mut WCHAR as LPCWSTR) as DWORD;
            if len.wrapping_add(name_len).wrapping_add(1) >= MAX_PATH {
                FindClose(f);
                return E_FAIL;
            }
            memcpy(
                (&raw mut path as *mut WCHAR).add(len as usize) as *mut core::ffi::c_void,
                &raw mut ffd.cFileName as *mut WCHAR as *const core::ffi::c_void,
                (name_len.wrapping_add(1) as usize)
                    * core::mem::size_of::<WCHAR>(),
            );

            TRACE!(
                "deleting %s\n",
                debugstr_w(&raw mut path as *mut WCHAR)
            );

            if DeleteFileW(&raw mut path as *mut WCHAR as LPCWSTR) == 0 {
                if force == 0
                    || SetFileAttributesW(
                        &raw mut path as *mut WCHAR as LPCWSTR,
                        FILE_ATTRIBUTE_NORMAL,
                    ) == 0
                    || DeleteFileW(&raw mut path as *mut WCHAR as LPCWSTR) == 0
                {
                    FindClose(f);
                    return create_error(GetLastError());
                }
            }
        }
        if !(FindNextFileW(f, &raw mut ffd) != 0) {
            break;
        }
    }
    FindClose(f);

    return S_OK;
}

unsafe extern "system" fn filesys_DeleteFile(
    mut iface: *mut IFileSystem3,
    mut FileSpec: BSTR,
    mut Force: VARIANT_BOOL,
) -> HRESULT {
    WINE_TRACE!("%p %s %d\n", iface, debugstr_w(FileSpec as *const WCHAR), Force as ::core::ffi::c_int);

    if FileSpec.is_null() {
        return E_POINTER;
    }

    return delete_file(
        FileSpec as *const WCHAR,
        SysStringLen(FileSpec) as DWORD,
        Force,
    );
}

unsafe extern "C" fn delete_folder(folder: *const WCHAR, folder_len: DWORD, force: VARIANT_BOOL) -> HRESULT {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut len: DWORD = 0;
    let mut name_len: DWORD = 0;
    let mut ffd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut f: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    f = FindFirstFileW(folder, core::ptr::addr_of_mut!(ffd));
    if f == INVALID_HANDLE_VALUE {
        return create_error(GetLastError());
    }

    len = get_parent_folder_name(folder, folder_len);
    if len.wrapping_add(1 as DWORD) >= MAX_PATH as DWORD {
        FindClose(f);
        return E_FAIL;
    }
    if len != 0 {
        memcpy(
            core::ptr::addr_of_mut!(path) as *mut WCHAR as *mut core::ffi::c_void,
            folder as *const core::ffi::c_void,
            (len as usize) * core::mem::size_of::<WCHAR>(),
        );
        let idx = len;
        len = len.wrapping_add(1);
        path[idx as usize] = '\\' as u16;
    }

    loop {
        loop {
            if (ffd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0 {
                break;
            }
            if ffd.cFileName[0 as usize] as i32 == '.' as i32
                && (ffd.cFileName[1 as usize] as i32 == 0
                    || (ffd.cFileName[1 as usize] as i32 == '.' as i32
                        && ffd.cFileName[2 as usize] as i32 == 0))
            {
                break;
            }

            name_len = lstrlenW(core::ptr::addr_of!(ffd.cFileName) as *const WCHAR) as DWORD;
            if len.wrapping_add(name_len).wrapping_add(3 as DWORD) >= MAX_PATH as DWORD {
                FindClose(f);
                return E_FAIL;
            }
            memcpy(
                (core::ptr::addr_of_mut!(path) as *mut WCHAR).add(len as usize) as *mut core::ffi::c_void,
                core::ptr::addr_of!(ffd.cFileName) as *const core::ffi::c_void,
                (name_len as usize) * core::mem::size_of::<WCHAR>(),
            );
            path[len.wrapping_add(name_len) as usize] = '\\' as u16;
            path[len.wrapping_add(name_len).wrapping_add(1 as DWORD) as usize] = '*' as u16;
            path[len.wrapping_add(name_len).wrapping_add(2 as DWORD) as usize] = 0 as u16;

            hr = delete_file(
                core::ptr::addr_of_mut!(path) as *mut WCHAR,
                len.wrapping_add(name_len).wrapping_add(2 as DWORD),
                force,
            );
            if hr < 0 {
                FindClose(f);
                return hr;
            }

            hr = delete_folder(
                core::ptr::addr_of_mut!(path) as *mut WCHAR,
                len.wrapping_add(name_len).wrapping_add(2 as DWORD),
                force,
            );
            if hr < 0 {
                FindClose(f);
                return hr;
            }

            path[len.wrapping_add(name_len) as usize] = 0 as u16;

            WINE_TRACE!("deleting %s\n", debugstr_w(core::ptr::addr_of_mut!(path) as *mut WCHAR));

            if RemoveDirectoryW(core::ptr::addr_of_mut!(path) as *mut WCHAR as LPCWSTR) == 0 {
                FindClose(f);
                return create_error(GetLastError());
            }

            break;
        }
        // C: `} while(FindNextFileW(f, &ffd));`. The translation exited here unconditionally
        // (`if 0 == 0 { break; }`), so only the first entry -- `.` for `dir\*` -- was ever
        // seen: delete_folder deleted nothing, the parent's RemoveDirectoryW then failed on
        // a non-empty directory and DeleteFolder returned E_FAIL (Wine filesystem.c:866).
        if !(FindNextFileW(f, core::ptr::addr_of_mut!(ffd)) != 0) {
            break;
        }
    }
    FindClose(f);

    return S_OK;
}
unsafe extern "system" fn filesys_DeleteFolder(
    mut iface: *mut IFileSystem3,
    mut FolderSpec: BSTR,
    mut Force: VARIANT_BOOL,
) -> HRESULT {
    TRACE!(
        "%p %s %d\n",
        iface,
        debugstr_w(FolderSpec as *const WCHAR),
        Force as i32
    );

    if FolderSpec.is_null() {
        return E_POINTER;
    }

    return delete_folder(
        FolderSpec as *const WCHAR,
        SysStringLen(FolderSpec) as DWORD,
        Force,
    );
}

unsafe extern "system" fn filesys_MoveFile(
    iface: *mut IFileSystem3,
    source: BSTR,
    destination: BSTR,
) -> HRESULT {
    WINE_TRACE!("%p %s %s\n", iface, debugstr_w(source as *const WCHAR), debugstr_w(destination as *const WCHAR));

    if source.is_null() || destination.is_null() {
        return E_INVALIDARG;
    }

    return if MoveFileW(source as LPCWSTR, destination as LPCWSTR) != 0 {
        S_OK
    } else {
        create_error(GetLastError())
    };
}
unsafe extern "system" fn filesys_MoveFolder(
    iface: *mut IFileSystem3,
    Source: BSTR,
    Destination: BSTR,
) -> HRESULT {
    // FIXME("%p %s %s\n", iface, debugstr_w(Source), debugstr_w(Destination));
    E_NOTIMPL
}

unsafe extern "C" fn copy_file(source: *const WCHAR, source_len: DWORD, destination: *const WCHAR, destination_len: DWORD, overwrite: VARIANT_BOOL) -> HRESULT {
    let mut attrs: DWORD = 0;
    let mut src_path: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut dst_path: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut src_len: DWORD = 0;
    let mut dst_len: DWORD = 0;
    let mut name_len: DWORD = 0;
    let mut ffd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut f: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if *source.offset(0 as isize) == 0 || *destination.offset(0 as isize) == 0 {
        return E_INVALIDARG;
    }

    attrs = GetFileAttributesW(destination);
    if attrs == INVALID_FILE_ATTRIBUTES || (attrs & FILE_ATTRIBUTE_DIRECTORY) == 0 {
        attrs = GetFileAttributesW(source);
        if attrs == INVALID_FILE_ATTRIBUTES {
            return create_error(GetLastError());
        } else if (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0 {
            return CTL_E_FILENOTFOUND;
        }

        if CopyFileW(source, destination, (overwrite == 0) as i32) == 0 {
            return create_error(GetLastError());
        }
        return S_OK;
    }

    f = FindFirstFileW(source, core::ptr::addr_of_mut!(ffd));
    if f == INVALID_HANDLE_VALUE {
        return CTL_E_FILENOTFOUND;
    }

    src_len = get_parent_folder_name(source, source_len);
    if src_len.wrapping_add(1) >= MAX_PATH {
        FindClose(f);
        return E_FAIL;
    }
    if src_len != 0 {
        memcpy(
            src_path.as_mut_ptr() as *mut core::ffi::c_void,
            source as *const core::ffi::c_void,
            (src_len as usize) * core::mem::size_of::<WCHAR>(),
        );
        src_path[src_len as usize] = '\\' as WCHAR;
        src_len = src_len.wrapping_add(1);
    }

    dst_len = destination_len;
    if dst_len.wrapping_add(1) >= MAX_PATH {
        FindClose(f);
        return E_FAIL;
    }
    memcpy(
        dst_path.as_mut_ptr() as *mut core::ffi::c_void,
        destination as *const core::ffi::c_void,
        (dst_len as usize) * core::mem::size_of::<WCHAR>(),
    );
    if dst_path[dst_len.wrapping_sub(1) as usize] as i32 != '\\' as i32
        && dst_path[dst_len.wrapping_sub(1) as usize] as i32 != '/' as i32
    {
        dst_path[dst_len as usize] = '\\' as WCHAR;
        dst_len = dst_len.wrapping_add(1);
    }

    hr = CTL_E_FILENOTFOUND;
    loop {
        loop {
            if (ffd.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_DEVICE)) != 0 {
                break;
            }

            name_len = lstrlenW(ffd.cFileName.as_ptr()) as DWORD;
            if src_len.wrapping_add(name_len).wrapping_add(1) >= MAX_PATH
                || dst_len.wrapping_add(name_len).wrapping_add(1) >= MAX_PATH
            {
                FindClose(f);
                return E_FAIL;
            }
            memcpy(
                src_path.as_mut_ptr().add(src_len as usize) as *mut core::ffi::c_void,
                ffd.cFileName.as_ptr() as *const core::ffi::c_void,
                (name_len.wrapping_add(1) as usize) * core::mem::size_of::<WCHAR>(),
            );
            memcpy(
                dst_path.as_mut_ptr().add(dst_len as usize) as *mut core::ffi::c_void,
                ffd.cFileName.as_ptr() as *const core::ffi::c_void,
                (name_len.wrapping_add(1) as usize) * core::mem::size_of::<WCHAR>(),
            );

            if CopyFileW(src_path.as_ptr(), dst_path.as_ptr(), (overwrite == 0) as i32) == 0 {
                FindClose(f);
                return create_error(GetLastError());
            } else {
                hr = S_OK;
            }
            if !(0 != 0) {
                break;
            }
        }
        if !(FindNextFileW(f, core::ptr::addr_of_mut!(ffd)) != 0) {
            break;
        }
    }
    FindClose(f);

    return hr;
}
unsafe extern "system" fn filesys_CopyFile(
    iface: *mut IFileSystem3,
    Source: BSTR,
    Destination: BSTR,
    OverWriteFiles: VARIANT_BOOL,
) -> HRESULT {
    WINE_TRACE!("%p %s %s %d\n", iface, debugstr_w(Source as *const WCHAR), debugstr_w(Destination as *const WCHAR), OverWriteFiles as i32);
    if Source.is_null() || Destination.is_null() {
        return E_POINTER;
    }
    return copy_file(
        Source as *const WCHAR,
        SysStringLen(Source) as DWORD,
        Destination as *const WCHAR,
        SysStringLen(Destination) as DWORD,
        OverWriteFiles,
    );
}

unsafe extern "C" fn copy_folder(source: *const WCHAR, source_len: DWORD, destination: *const WCHAR, destination_len: DWORD, overwrite: VARIANT_BOOL) -> HRESULT {
    let mut tmp: DWORD = 0;
    let mut src_len: DWORD = 0;
    let mut dst_len: DWORD = 0;
    let mut name_len: DWORD = 0;
    let mut src: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut dst: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ffd: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut f: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut copied: BOOL = (FALSE) as BOOL;

    if *source.add(0 as usize) == 0 || *destination.add(0 as usize) == 0 {
        return E_INVALIDARG;
    }

    dst_len = destination_len;
    if dst_len.wrapping_add(1) >= MAX_PATH {
        return E_FAIL;
    }
    memcpy(
        core::ptr::addr_of_mut!(dst) as *mut WCHAR as *mut core::ffi::c_void,
        destination as *const core::ffi::c_void,
        (dst_len.wrapping_add(1) as usize) * core::mem::size_of::<WCHAR>(),
    );

    if dst[(dst_len.wrapping_sub(1)) as usize] != '\\' as WCHAR
        && dst[(dst_len.wrapping_sub(1)) as usize] != '/' as WCHAR
        && {
            tmp = GetFileAttributesW(source);
            tmp != INVALID_FILE_ATTRIBUTES
        }
        && (tmp & FILE_ATTRIBUTE_DIRECTORY) != 0
    {
        if CreateDirectoryW(core::ptr::addr_of_mut!(dst) as *mut WCHAR as LPCWSTR, core::ptr::null_mut()) == 0 {
            if overwrite as i32 != 0 && GetLastError() == ERROR_ALREADY_EXISTS {
                tmp = GetFileAttributesW(core::ptr::addr_of_mut!(dst) as *mut WCHAR as LPCWSTR);
                if tmp == INVALID_FILE_ATTRIBUTES || (tmp & FILE_ATTRIBUTE_DIRECTORY) == 0 {
                    return CTL_E_FILEALREADYEXISTS;
                }
            } else {
                return create_error(GetLastError());
            }
        }
        copied = (TRUE) as BOOL;

        src_len = source_len;
        if src_len.wrapping_add(2) >= MAX_PATH {
            return E_FAIL;
        }
        memcpy(
            core::ptr::addr_of_mut!(src) as *mut WCHAR as *mut core::ffi::c_void,
            source as *const core::ffi::c_void,
            (src_len as usize) * core::mem::size_of::<WCHAR>(),
        );
        src[src_len as usize] = '\\' as WCHAR;
        src_len = src_len.wrapping_add(1);
        src[src_len as usize] = '*' as WCHAR;
        src[src_len.wrapping_add(1) as usize] = 0;

        hr = copy_file(
            core::ptr::addr_of_mut!(src) as *mut WCHAR,
            src_len.wrapping_add(1),
            core::ptr::addr_of_mut!(dst) as *mut WCHAR,
            dst_len,
            overwrite,
        );
        if hr < 0 && hr != CTL_E_FILENOTFOUND {
            return create_error(GetLastError());
        }

        f = FindFirstFileW(core::ptr::addr_of_mut!(src) as *mut WCHAR as LPCWSTR, core::ptr::addr_of_mut!(ffd));
    } else {
        src_len = get_parent_folder_name(source, source_len);
        if src_len.wrapping_add(2) >= MAX_PATH {
            return E_FAIL;
        }
        memcpy(
            core::ptr::addr_of_mut!(src) as *mut WCHAR as *mut core::ffi::c_void,
            source as *const core::ffi::c_void,
            (src_len as usize) * core::mem::size_of::<WCHAR>(),
        );
        if src_len != 0 {
            src[src_len as usize] = '\\' as WCHAR;
            src_len = src_len.wrapping_add(1);
        }

        f = FindFirstFileW(source as LPCWSTR, core::ptr::addr_of_mut!(ffd));
    }
    if f == INVALID_HANDLE_VALUE {
        return CTL_E_PATHNOTFOUND;
    }

    dst[dst_len as usize] = '\\' as WCHAR;
    dst_len = dst_len.wrapping_add(1);
    dst[dst_len as usize] = 0;

    loop {
        loop {
            if (ffd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0 {
                break;
            }
            if ffd.cFileName[0] == '.' as WCHAR
                && (ffd.cFileName[1] == 0
                    || (ffd.cFileName[1] == '.' as WCHAR
                        && ffd.cFileName[2] == 0))
            {
                break;
            }

            name_len = lstrlenW(core::ptr::addr_of_mut!(ffd.cFileName) as *mut WCHAR as LPCWSTR) as DWORD;
            if dst_len.wrapping_add(name_len) >= MAX_PATH
                || src_len.wrapping_add(name_len).wrapping_add(2) >= MAX_PATH
            {
                FindClose(f);
                return E_FAIL;
            }
            memcpy(
                (core::ptr::addr_of_mut!(dst) as *mut WCHAR).offset(dst_len as isize) as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(ffd.cFileName) as *mut WCHAR as *const core::ffi::c_void,
                (name_len as usize) * core::mem::size_of::<WCHAR>(),
            );
            dst[dst_len.wrapping_add(name_len) as usize] = 0;
            memcpy(
                (core::ptr::addr_of_mut!(src) as *mut WCHAR).offset(src_len as isize) as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(ffd.cFileName) as *mut WCHAR as *const core::ffi::c_void,
                (name_len as usize) * core::mem::size_of::<WCHAR>(),
            );
            src[src_len.wrapping_add(name_len) as usize] = '\\' as WCHAR;
            src[src_len.wrapping_add(name_len).wrapping_add(1) as usize] = '*' as WCHAR;
            src[src_len.wrapping_add(name_len).wrapping_add(2) as usize] = 0;

            WINE_TRACE!("copying %s to %s\n", debugstr_w(core::ptr::addr_of_mut!(src) as *mut WCHAR), debugstr_w(core::ptr::addr_of_mut!(dst) as *mut WCHAR));

            if CreateDirectoryW(core::ptr::addr_of_mut!(dst) as *mut WCHAR as LPCWSTR, core::ptr::null_mut()) == 0 {
                if overwrite as i32 != 0 && GetLastError() == ERROR_ALREADY_EXISTS {
                    tmp = GetFileAttributesW(core::ptr::addr_of_mut!(dst) as *mut WCHAR as LPCWSTR);
                    if tmp == INVALID_FILE_ATTRIBUTES || (tmp & FILE_ATTRIBUTE_DIRECTORY) == 0 {
                        FindClose(f);
                        return CTL_E_FILEALREADYEXISTS;
                    }
                }

                FindClose(f);
                return create_error(GetLastError());
            }
            copied = (TRUE) as BOOL;

            hr = copy_file(
                core::ptr::addr_of_mut!(src) as *mut WCHAR,
                src_len.wrapping_add(name_len).wrapping_add(2),
                core::ptr::addr_of_mut!(dst) as *mut WCHAR,
                dst_len.wrapping_add(name_len),
                overwrite,
            );
            if hr < 0 && hr != CTL_E_FILENOTFOUND {
                FindClose(f);
                return hr;
            }

            hr = copy_folder(
                core::ptr::addr_of_mut!(src) as *mut WCHAR,
                src_len.wrapping_add(name_len).wrapping_add(2),
                core::ptr::addr_of_mut!(dst) as *mut WCHAR,
                dst_len.wrapping_add(name_len),
                overwrite,
            );
            if hr < 0 && hr != CTL_E_PATHNOTFOUND {
                FindClose(f);
                return hr;
            }

            if !(0 != 0) {
                break;
            }
        }
        if FindNextFileW(f, core::ptr::addr_of_mut!(ffd)) == 0 {
            break;
        }
    }
    FindClose(f);

    return if copied != 0 { S_OK } else { CTL_E_PATHNOTFOUND };
}

unsafe extern "system" fn filesys_CopyFolder(iface: *mut IFileSystem3, Source: BSTR, Destination: BSTR, OverWriteFiles: VARIANT_BOOL) -> HRESULT {
    TRACE!("%p %s %s %d\n", iface, debugstr_w(Source as *const WCHAR), debugstr_w(Destination as *const WCHAR), OverWriteFiles as i32);

    if Source.is_null() || Destination.is_null() {
        return E_POINTER;
    }

    return copy_folder(
        Source as *const WCHAR,
        SysStringLen(Source) as DWORD,
        Destination as *const WCHAR,
        SysStringLen(Destination) as DWORD,
        OverWriteFiles,
    );
}

unsafe extern "system" fn filesys_CreateFolder(iface: *mut IFileSystem3, path: BSTR, folder: *mut *mut IFolder) -> HRESULT {
    let mut ret: BOOL = 0;
    WINE_TRACE!("(%p)->(%s %p)\n", iface, debugstr_w(path as *const WCHAR), folder);

    ret = CreateDirectoryW(path as LPCWSTR, core::ptr::null_mut::<_SECURITY_ATTRIBUTES>());
    if ret == 0 {
        *folder = core::ptr::null_mut::<IFolder>();
        if GetLastError() == ERROR_ALREADY_EXISTS as DWORD {
            return CTL_E_FILEALREADYEXISTS;
        }
        return HRESULT_FROM_WIN32!(GetLastError()) as HRESULT;
    }

    return create_folder(path as *const WCHAR, folder);
}

unsafe extern "system" fn filesys_CreateTextFile(iface: *mut IFileSystem3, filename: BSTR, overwrite: VARIANT_BOOL, unicode: VARIANT_BOOL, stream: *mut *mut ITextStream) -> HRESULT {
    let mut disposition: DWORD = 0;

    disposition = if overwrite == VARIANT_TRUE { CREATE_ALWAYS } else { CREATE_NEW };
    return create_textstream(filename, disposition, 2 /* ForWriting */, if unicode != 0 { -1 /* TristateTrue */ } else { 0 /* TristateFalse */ }, stream);
}

unsafe extern "system" fn filesys_OpenTextFile(
    iface: *mut IFileSystem3,
    filename: BSTR,
    mode: IOMode,
    create: VARIANT_BOOL,
    format: Tristate,
    stream: *mut *mut ITextStream,
) -> HRESULT {
    let mut disposition: DWORD;
    if mode as ::core::ffi::c_uint == ForWriting as ::core::ffi::c_int as ::core::ffi::c_uint {
        disposition = (if create == VARIANT_TRUE {
            CREATE_ALWAYS
        } else {
            TRUNCATE_EXISTING
        }) as DWORD;
    } else {
        disposition = (if create == VARIANT_TRUE {
            OPEN_ALWAYS
        } else {
            OPEN_EXISTING
        }) as DWORD;
    }
    return create_textstream(filename as *const WCHAR, disposition, mode, format, stream);
}
unsafe extern "system" fn filesys_GetStandardStream(
    iface: *mut IFileSystem3,
    StandardStreamType: StandardStreamTypes,
    Unicode: VARIANT_BOOL,
    ppts: *mut *mut ITextStream,
) -> HRESULT {
    // FIXME("%p %d %d %p\n", iface, StandardStreamType, Unicode, ppts);
    E_NOTIMPL
}

unsafe extern "C" fn get_versionstring(mut info: *mut VS_FIXEDFILEINFO, mut ver: *mut WCHAR) {
    let mut version: DWORDLONG = 0;
    let mut a: WORD = 0;
    let mut b: WORD = 0;
    let mut c: WORD = 0;
    let mut d: WORD = 0;
    version = (((*info).dwFileVersionMS as DWORDLONG) << 32)
        .wrapping_add((*info).dwFileVersionLS as DWORDLONG);
    a = (version >> 48) as WORD;
    b = ((version >> 32) & 0xffff as DWORDLONG) as WORD;
    c = ((version >> 16) & 0xffff as DWORDLONG) as WORD;
    d = (version & 0xffff as DWORDLONG) as WORD;
    swprintf(
        ver as *mut wchar_t,
        30 as size_t,
        RUSTCONV_WSTR_735FCF7BF2FC.as_ptr() as *const wchar_t,
        a as ::core::ffi::c_int,
        b as ::core::ffi::c_int,
        c as ::core::ffi::c_int,
        d as ::core::ffi::c_int,
    );
}

unsafe extern "system" fn filesys_GetFileVersion(iface: *mut IFileSystem3, name: BSTR, version: *mut BSTR) -> HRESULT {
    let mut info: *mut VS_FIXEDFILEINFO = core::ptr::null_mut();
    let mut ver: [WCHAR; 30] = [0; 30];
    let mut ptr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut ret: BOOL = 0;

    len = GetFileVersionInfoSizeW(name, core::ptr::null_mut::<DWORD>());
    if len == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    ptr = malloc(len as usize);
    if GetFileVersionInfoW(name, 0, len, ptr) == 0 {
        free(ptr);
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    ret = VerQueryValueW(
        ptr as LPCVOID,
        RUSTCONV_WSTR_B7FC02907B1F.as_ptr(),
        core::ptr::addr_of_mut!(info) as *mut LPVOID,
        core::ptr::null_mut::<core::ffi::c_uint>(),
    );
    if ret == 0 {
        free(ptr);
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    get_versionstring(info, core::ptr::addr_of_mut!(ver) as *mut WCHAR);
    free(ptr);

    *version = SysAllocString(core::ptr::addr_of_mut!(ver) as *mut WCHAR);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn FileSystem_CreateInstance(iface: *mut IClassFactory, outer: *mut IUnknown, riid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let _ = (iface, outer);
    (*core::ptr::addr_of_mut!(filesystem)).IFileSystem3_iface.lpVtbl = core::ptr::addr_of!(filesys_vtbl);
    init_classinfo(core::ptr::addr_of!(CLSID_FileSystemObject), core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(filesystem)).IFileSystem3_iface) as *mut IUnknown, core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(filesystem)).classinfo));
    return IFileSystem3_QueryInterface(core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(filesystem)).IFileSystem3_iface), riid, ppv);
}

// COM vtable tables — generated from filesystem.c by vtbl_gen.py
/// filesystem.c:722 `static const ITextStreamVtbl textstreamvtbl`  (slot order: rust:types_amd64.rs)
pub static textstreamvtbl: ITextStreamVtbl = ITextStreamVtbl {
    QueryInterface: Some(textstream_QueryInterface),
    AddRef: Some(textstream_AddRef),
    Release: Some(textstream_Release),
    GetTypeInfoCount: Some(textstream_GetTypeInfoCount),
    GetTypeInfo: Some(textstream_GetTypeInfo),
    GetIDsOfNames: Some(textstream_GetIDsOfNames),
    Invoke: Some(textstream_Invoke),
    get_Line: Some(textstream_get_Line),
    get_Column: Some(textstream_get_Column),
    get_AtEndOfStream: Some(textstream_get_AtEndOfStream),
    get_AtEndOfLine: Some(textstream_get_AtEndOfLine),
    Read: Some(textstream_Read),
    ReadLine: Some(textstream_ReadLine),
    ReadAll: Some(textstream_ReadAll),
    Write: Some(textstream_Write),
    WriteLine: Some(textstream_WriteLine),
    WriteBlankLines: Some(textstream_WriteBlankLines),
    Skip: Some(textstream_Skip),
    SkipLine: Some(textstream_SkipLine),
    Close: Some(textstream_Close),
};

/// filesystem.c:832 `static const ITextStreamVtbl pipestreamvtbl`  (slot order: rust:types_amd64.rs)
pub static pipestreamvtbl: ITextStreamVtbl = ITextStreamVtbl {
    QueryInterface: Some(textstream_QueryInterface),
    AddRef: Some(textstream_AddRef),
    Release: Some(textstream_Release),
    GetTypeInfoCount: Some(textstream_GetTypeInfoCount),
    GetTypeInfo: Some(textstream_GetTypeInfo),
    GetIDsOfNames: Some(textstream_GetIDsOfNames),
    Invoke: Some(textstream_Invoke),
    get_Line: Some(pipestream_get_Line),
    get_Column: Some(pipestream_get_Column),
    get_AtEndOfStream: Some(pipestream_get_AtEndOfStream),
    get_AtEndOfLine: Some(pipestream_get_AtEndOfLine),
    Read: Some(pipestream_Read),
    ReadLine: Some(pipestream_ReadLine),
    ReadAll: Some(pipestream_ReadAll),
    Write: Some(pipestream_Write),
    WriteLine: Some(pipestream_WriteLine),
    WriteBlankLines: Some(pipestream_WriteBlankLines),
    Skip: Some(pipestream_Skip),
    SkipLine: Some(pipestream_SkipLine),
    Close: Some(textstream_Close),
};

/// filesystem.c:1298 `static const IDriveVtbl drivevtbl`  (slot order: rust:types_amd64.rs)
pub static drivevtbl: IDriveVtbl = IDriveVtbl {
    QueryInterface: Some(drive_QueryInterface),
    AddRef: Some(drive_AddRef),
    Release: Some(drive_Release),
    GetTypeInfoCount: Some(drive_GetTypeInfoCount),
    GetTypeInfo: Some(drive_GetTypeInfo),
    GetIDsOfNames: Some(drive_GetIDsOfNames),
    Invoke: Some(drive_Invoke),
    get_Path: Some(drive_get_Path),
    get_DriveLetter: Some(drive_get_DriveLetter),
    get_ShareName: Some(drive_get_ShareName),
    get_DriveType: Some(drive_get_DriveType),
    get_RootFolder: Some(drive_get_RootFolder),
    get_AvailableSpace: Some(drive_get_AvailableSpace),
    get_FreeSpace: Some(drive_get_FreeSpace),
    get_TotalSize: Some(drive_get_TotalSize),
    get_VolumeName: Some(drive_get_VolumeName),
    put_VolumeName: Some(drive_put_VolumeName),
    get_FileSystem: Some(drive_get_FileSystem),
    get_SerialNumber: Some(drive_get_SerialNumber),
    get_IsReady: Some(drive_get_IsReady),
};

/// filesystem.c:1521 `static const IEnumVARIANTVtbl foldercollenumvariantvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static foldercollenumvariantvtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(enumvariant_QueryInterface),
    AddRef: Some(enumvariant_AddRef),
    Release: Some(foldercoll_enumvariant_Release),
    Next: Some(foldercoll_enumvariant_Next),
    Skip: Some(foldercoll_enumvariant_Skip),
    Reset: Some(foldercoll_enumvariant_Reset),
    Clone: Some(foldercoll_enumvariant_Clone),
};

/// filesystem.c:1663 `static const IEnumVARIANTVtbl filecollenumvariantvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static filecollenumvariantvtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(enumvariant_QueryInterface),
    AddRef: Some(enumvariant_AddRef),
    Release: Some(filecoll_enumvariant_Release),
    Next: Some(filecoll_enumvariant_Next),
    Skip: Some(filecoll_enumvariant_Skip),
    Reset: Some(filecoll_enumvariant_Reset),
    Clone: Some(filecoll_enumvariant_Clone),
};

/// filesystem.c:1786 `static const IEnumVARIANTVtbl drivecollenumvariantvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static drivecollenumvariantvtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(enumvariant_QueryInterface),
    AddRef: Some(enumvariant_AddRef),
    Release: Some(drivecoll_enumvariant_Release),
    Next: Some(drivecoll_enumvariant_Next),
    Skip: Some(drivecoll_enumvariant_Skip),
    Reset: Some(drivecoll_enumvariant_Reset),
    Clone: Some(drivecoll_enumvariant_Clone),
};

/// filesystem.c:1980 `static const IFolderCollectionVtbl foldercollvtbl`  (slot order: rust:types_amd64.rs)
pub static foldercollvtbl: IFolderCollectionVtbl = IFolderCollectionVtbl {
    QueryInterface: Some(foldercoll_QueryInterface),
    AddRef: Some(foldercoll_AddRef),
    Release: Some(foldercoll_Release),
    GetTypeInfoCount: Some(foldercoll_GetTypeInfoCount),
    GetTypeInfo: Some(foldercoll_GetTypeInfo),
    GetIDsOfNames: Some(foldercoll_GetIDsOfNames),
    Invoke: Some(foldercoll_Invoke),
    Add: Some(foldercoll_Add),
    get_Item: Some(foldercoll_get_Item),
    get__NewEnum: Some(foldercoll_get__NewEnum),
    get_Count: Some(foldercoll_get_Count),
};

/// filesystem.c:2175 `static const IFileCollectionVtbl filecollectionvtbl`  (slot order: rust:types_amd64.rs)
pub static filecollectionvtbl: IFileCollectionVtbl = IFileCollectionVtbl {
    QueryInterface: Some(filecoll_QueryInterface),
    AddRef: Some(filecoll_AddRef),
    Release: Some(filecoll_Release),
    GetTypeInfoCount: Some(filecoll_GetTypeInfoCount),
    GetTypeInfo: Some(filecoll_GetTypeInfo),
    GetIDsOfNames: Some(filecoll_GetIDsOfNames),
    Invoke: Some(filecoll_Invoke),
    get_Item: Some(filecoll_get_Item),
    get__NewEnum: Some(filecoll_get__NewEnum),
    get_Count: Some(filecoll_get_Count),
};

/// filesystem.c:2347 `static const IDriveCollectionVtbl drivecollectionvtbl`  (slot order: rust:types_amd64.rs)
pub static drivecollectionvtbl: IDriveCollectionVtbl = IDriveCollectionVtbl {
    QueryInterface: Some(drivecoll_QueryInterface),
    AddRef: Some(drivecoll_AddRef),
    Release: Some(drivecoll_Release),
    GetTypeInfoCount: Some(drivecoll_GetTypeInfoCount),
    GetTypeInfo: Some(drivecoll_GetTypeInfo),
    GetIDsOfNames: Some(drivecoll_GetIDsOfNames),
    Invoke: Some(drivecoll_Invoke),
    get_Item: Some(drivecoll_get_Item),
    get__NewEnum: Some(drivecoll_get__NewEnum),
    get_Count: Some(drivecoll_get_Count),
};

/// filesystem.c:2684 `static const IFolderVtbl foldervtbl`  (slot order: rust:types_amd64.rs)
pub static foldervtbl: IFolderVtbl = IFolderVtbl {
    QueryInterface: Some(folder_QueryInterface),
    AddRef: Some(folder_AddRef),
    Release: Some(folder_Release),
    GetTypeInfoCount: Some(folder_GetTypeInfoCount),
    GetTypeInfo: Some(folder_GetTypeInfo),
    GetIDsOfNames: Some(folder_GetIDsOfNames),
    Invoke: Some(folder_Invoke),
    get_Path: Some(folder_get_Path),
    get_Name: Some(folder_get_Name),
    put_Name: Some(folder_put_Name),
    get_ShortPath: Some(folder_get_ShortPath),
    get_ShortName: Some(folder_get_ShortName),
    get_Drive: Some(folder_get_Drive),
    get_ParentFolder: Some(folder_get_ParentFolder),
    get_Attributes: Some(folder_get_Attributes),
    put_Attributes: Some(folder_put_Attributes),
    get_DateCreated: Some(folder_get_DateCreated),
    get_DateLastModified: Some(folder_get_DateLastModified),
    get_DateLastAccessed: Some(folder_get_DateLastAccessed),
    get_Type: Some(folder_get_Type),
    Delete: Some(folder_Delete),
    Copy: Some(folder_Copy),
    Move: Some(folder_Move),
    get_IsRootFolder: Some(folder_get_IsRootFolder),
    get_Size: Some(folder_get_Size),
    get_SubFolders: Some(folder_get_SubFolders),
    get_Files: Some(folder_get_Files),
    CreateTextFile: Some(folder_CreateTextFile),
};

/// filesystem.c:3075 `static const IFileVtbl file_vtbl`  (slot order: rust:types_amd64.rs)
pub static file_vtbl: IFileVtbl = IFileVtbl {
    QueryInterface: Some(file_QueryInterface),
    AddRef: Some(file_AddRef),
    Release: Some(file_Release),
    GetTypeInfoCount: Some(file_GetTypeInfoCount),
    GetTypeInfo: Some(file_GetTypeInfo),
    GetIDsOfNames: Some(file_GetIDsOfNames),
    Invoke: Some(file_Invoke),
    get_Path: Some(file_get_Path),
    get_Name: Some(file_get_Name),
    put_Name: Some(file_put_Name),
    get_ShortPath: Some(file_get_ShortPath),
    get_ShortName: Some(file_get_ShortName),
    get_Drive: Some(file_get_Drive),
    get_ParentFolder: Some(file_get_ParentFolder),
    get_Attributes: Some(file_get_Attributes),
    put_Attributes: Some(file_put_Attributes),
    get_DateCreated: Some(file_get_DateCreated),
    get_DateLastModified: Some(file_get_DateLastModified),
    get_DateLastAccessed: Some(file_get_DateLastAccessed),
    get_Size: Some(file_get_Size),
    get_Type: Some(file_get_Type),
    Delete: Some(file_Delete),
    Copy: Some(file_Copy),
    Move: Some(file_Move),
    OpenAsTextStream: Some(file_OpenAsTextStream),
};

/// filesystem.c:4137 `static const IFileSystem3Vtbl filesys_vtbl`  (slot order: rust:types_amd64.rs)
pub static filesys_vtbl: IFileSystem3Vtbl = IFileSystem3Vtbl {
    QueryInterface: Some(filesys_QueryInterface),
    AddRef: Some(filesys_AddRef),
    Release: Some(filesys_Release),
    GetTypeInfoCount: Some(filesys_GetTypeInfoCount),
    GetTypeInfo: Some(filesys_GetTypeInfo),
    GetIDsOfNames: Some(filesys_GetIDsOfNames),
    Invoke: Some(filesys_Invoke),
    get_Drives: Some(filesys_get_Drives),
    BuildPath: Some(filesys_BuildPath),
    GetDriveName: Some(filesys_GetDriveName),
    GetParentFolderName: Some(filesys_GetParentFolderName),
    GetFileName: Some(filesys_GetFileName),
    GetBaseName: Some(filesys_GetBaseName),
    GetExtensionName: Some(filesys_GetExtensionName),
    GetAbsolutePathName: Some(filesys_GetAbsolutePathName),
    GetTempName: Some(filesys_GetTempName),
    DriveExists: Some(filesys_DriveExists),
    FileExists: Some(filesys_FileExists),
    FolderExists: Some(filesys_FolderExists),
    GetDrive: Some(filesys_GetDrive),
    GetFile: Some(filesys_GetFile),
    GetFolder: Some(filesys_GetFolder),
    GetSpecialFolder: Some(filesys_GetSpecialFolder),
    DeleteFile: Some(filesys_DeleteFile),
    DeleteFolder: Some(filesys_DeleteFolder),
    MoveFile: Some(filesys_MoveFile),
    MoveFolder: Some(filesys_MoveFolder),
    CopyFile: Some(filesys_CopyFile),
    CopyFolder: Some(filesys_CopyFolder),
    CreateFolder: Some(filesys_CreateFolder),
    CreateTextFile: Some(filesys_CreateTextFile),
    OpenTextFile: Some(filesys_OpenTextFile),
    GetStandardStream: Some(filesys_GetStandardStream),
    GetFileVersion: Some(filesys_GetFileVersion),
};
