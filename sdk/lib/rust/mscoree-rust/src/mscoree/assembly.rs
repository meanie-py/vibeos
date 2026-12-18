use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct METADATAHDR {
    pub Signature: ULONG,
    pub MajorVersion: USHORT,
    pub MinorVersion: USHORT,
    pub Reserved: ULONG,
    pub VersionLength: ULONG,
    pub Version: LPSTR,
    pub Flags: BYTE,
    pub Streams: WORD,
}
pub type PMETADATAHDR = *mut METADATAHDR;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct METADATASTREAMHDR {
    pub Offset: DWORD,
    pub Size: DWORD,
}
pub type PMETADATASTREAMHDR = *mut METADATASTREAMHDR;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagCLRTABLE {
    pub rows: INT,
    pub offset: DWORD,
}
pub type CLRTABLE = tagCLRTABLE;
pub type PCLRTABLE = *mut tagCLRTABLE;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagASSEMBLY {
    pub is_mapped_file: BOOL,

    /* mapped files */
    pub path: LPWSTR,
    pub hfile: HANDLE,
    pub hmap: HANDLE,

    pub data: *mut BYTE,

    pub nthdr: *mut IMAGE_NT_HEADERS,
    pub corhdr: *mut IMAGE_COR20_HEADER,

    pub metadatahdr: *mut METADATAHDR,
}
pub type PASSEMBLY = *mut tagASSEMBLY;

unsafe extern "C" fn assembly_rva_to_va(assembly: *mut ASSEMBLY, rva: ULONG) -> *mut core::ffi::c_void {
    if (*assembly).is_mapped_file != 0 {
        return ImageRvaToVa(
            (*assembly).nthdr,
            ((*assembly).data).cast(),
            rva,
            core::ptr::null_mut(),
        ) as *mut core::ffi::c_void;
    } else {
        return (*assembly).data.offset(rva as isize) as *mut core::ffi::c_void;
    }
}

unsafe extern "C" fn assembly_datadir_get_data(
    assembly: *mut ASSEMBLY,
    datadir: *mut IMAGE_DATA_DIRECTORY,
    data: *mut *mut core::ffi::c_void,
) -> ULONG {
    if (*datadir).VirtualAddress == 0 || (*datadir).Size == 0 {
        *data = core::ptr::null_mut();
        return 0;
    } else {
        *data = assembly_rva_to_va(assembly, (*datadir).VirtualAddress);
        return (*datadir).Size;
    }
}

unsafe extern "C" fn parse_metadata_header(assembly: *mut ASSEMBLY, hdrsz: *mut DWORD) -> HRESULT {
    let mut metadatahdr: *mut METADATAHDR;
    let mut ptr: *mut BYTE;
    let mut dest: *mut BYTE;
    let mut size: DWORD;
    let mut ofs: DWORD;
    let mut rva: ULONG;

    rva = (*(*assembly).corhdr).MetaData.VirtualAddress as ULONG;
    ptr = assembly_rva_to_va(assembly, rva) as *mut BYTE;
    if ptr.is_null() {
        return E_FAIL;
    }

    metadatahdr = ptr as *mut METADATAHDR;

    (*assembly).metadatahdr = malloc(::core::mem::size_of::<METADATAHDR>() as size_t) as *mut METADATAHDR;
    if (*assembly).metadatahdr.is_null() {
        return E_OUTOFMEMORY;
    }

    size = core::mem::offset_of!(METADATAHDR, Version) as DWORD;
    memcpy((*assembly).metadatahdr as *mut core::ffi::c_void, metadatahdr as *const core::ffi::c_void, size as size_t);

    (*(*assembly).metadatahdr).Version = &raw mut (*metadatahdr).Version as LPSTR;

    ofs = core::mem::offset_of!(METADATAHDR, Flags) as DWORD;
    ptr = ptr.offset(
        (core::mem::offset_of!(METADATAHDR, Version) as ULONG)
            .wrapping_add((*metadatahdr).VersionLength)
            .wrapping_add(1 as ULONG) as isize,
    );
    dest = ((*assembly).metadatahdr as *mut BYTE).offset(ofs as isize);
    memcpy(dest as *mut core::ffi::c_void, ptr as *const core::ffi::c_void, (::core::mem::size_of::<METADATAHDR>() as size_t).wrapping_sub(ofs as size_t));

    *hdrsz = (::core::mem::size_of::<METADATAHDR>() as DWORD)
        .wrapping_sub(::core::mem::size_of::<LPSTR>() as DWORD)
        .wrapping_add((*metadatahdr).VersionLength)
        .wrapping_add(1 as DWORD);

    S_OK
}

unsafe extern "C" fn parse_clr_metadata(assembly: *mut ASSEMBLY) -> HRESULT {
    let mut hr: HRESULT;
    let mut hdrsz: DWORD = 0;

    hr = parse_metadata_header(assembly, core::ptr::addr_of_mut!(hdrsz));
    if hr < 0 {
        return hr;
    }

    S_OK
}

unsafe extern "C" fn parse_pe_header(assembly: *mut ASSEMBLY) -> HRESULT {
    let mut datadirs: *mut IMAGE_DATA_DIRECTORY = core::ptr::null_mut::<IMAGE_DATA_DIRECTORY>();
    (*assembly).nthdr = ImageNtHeader((*assembly).data as PVOID) as *mut IMAGE_NT_HEADERS;
    if (*assembly).nthdr.is_null() {
        return E_FAIL;
    }
    if (*(*assembly).nthdr).OptionalHeader.Magic as i32 == (IMAGE_NT_OPTIONAL_HDR64_MAGIC as i32) {
        let opthdr: *mut IMAGE_OPTIONAL_HEADER64 = core::ptr::addr_of_mut!((*(*assembly).nthdr).OptionalHeader) as *mut IMAGE_OPTIONAL_HEADER64;
        datadirs = core::ptr::addr_of_mut!((*opthdr).DataDirectory) as *mut IMAGE_DATA_DIRECTORY;
    } else {
        let opthdr_0: *mut IMAGE_OPTIONAL_HEADER32 =
            core::ptr::addr_of_mut!((*(*assembly).nthdr).OptionalHeader) as *mut IMAGE_OPTIONAL_HEADER32;
        datadirs = core::ptr::addr_of_mut!((*opthdr_0).DataDirectory) as *mut IMAGE_DATA_DIRECTORY;
    }
    if datadirs.is_null() {
        return E_FAIL;
    }
    if assembly_datadir_get_data(
        assembly,
        datadirs.offset(IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR as isize) as *mut IMAGE_DATA_DIRECTORY,
        core::ptr::addr_of_mut!((*assembly).corhdr) as *mut *mut core::ffi::c_void,
    ) == 0
    {
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "C" fn parse_headers(assembly: *mut ASSEMBLY) -> HRESULT {
    let mut hr: HRESULT;

    hr = parse_pe_header(assembly);

    if hr >= 0 {
        hr = parse_clr_metadata(assembly);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_create(out: *mut *mut ASSEMBLY, file: LPCWSTR) -> HRESULT {
    let mut assembly: *mut ASSEMBLY;
    let mut hr: HRESULT;

    *out = core::ptr::null_mut();

    assembly = calloc(1, core::mem::size_of::<ASSEMBLY>()) as *mut ASSEMBLY;
    if assembly.is_null() {
        return E_OUTOFMEMORY;
    }

    (*assembly).is_mapped_file = (TRUE as i32);

    (*assembly).path = wcsdup(file) as LPWSTR;
    if (*assembly).path.is_null() {
        hr = E_OUTOFMEMORY;
        'failed: {
            assembly_release(assembly);
            return hr;
        }
    }

    (*assembly).hfile = CreateFileW(
        file,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if (*assembly).hfile == INVALID_HANDLE_VALUE {
        hr = HRESULT_FROM_WIN32!(GetLastError());
        assembly_release(assembly);
        return hr;
    }

    (*assembly).hmap = CreateFileMappingW(
        (*assembly).hfile,
        core::ptr::null_mut(),
        PAGE_READONLY,
        0,
        0,
        core::ptr::null(),
    );
    if (*assembly).hmap.is_null() {
        hr = HRESULT_FROM_WIN32!(GetLastError());
        assembly_release(assembly);
        return hr;
    }

    (*assembly).data = MapViewOfFile(
        (*assembly).hmap,
        FILE_MAP_READ,
        0,
        0,
        0,
    ) as *mut BYTE;
    if (*assembly).data.is_null() {
        hr = HRESULT_FROM_WIN32!(GetLastError());
        assembly_release(assembly);
        return hr;
    }

    hr = parse_headers(assembly);
    if hr < 0 {
        assembly_release(assembly);
        return hr;
    }

    *out = assembly;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_from_hmodule(out: *mut *mut ASSEMBLY, hmodule: HMODULE) -> HRESULT {
    let mut assembly: *mut ASSEMBLY = core::ptr::null_mut();
    let mut hr: HRESULT;

    *out = core::ptr::null_mut();

    assembly = calloc(1, core::mem::size_of::<ASSEMBLY>()) as *mut ASSEMBLY;
    if assembly.is_null() {
        return E_OUTOFMEMORY;
    }

    (*assembly).is_mapped_file = (FALSE as i32);

    (*assembly).data = hmodule as *mut BYTE;

    hr = parse_headers(assembly);
    if hr >= 0 {
        *out = assembly;
    } else {
        assembly_release(assembly);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_release(assembly: *mut ASSEMBLY) -> HRESULT {
    if assembly.is_null() {
        return S_OK;
    }

    if (*assembly).is_mapped_file != 0 {
        UnmapViewOfFile((*assembly).data as LPCVOID);
        CloseHandle((*assembly).hmap);
        CloseHandle((*assembly).hfile);
    }
    free((*assembly).metadatahdr as *mut ::core::ffi::c_void);
    free((*assembly).path as *mut ::core::ffi::c_void);
    free(assembly as *mut ::core::ffi::c_void);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_runtime_version(assembly: *mut ASSEMBLY, version: *mut LPSTR) -> HRESULT {
    *version = (*(*assembly).metadatahdr).Version;

    S_OK
}

#[no_mangle]
pub unsafe extern "C" fn assembly_get_vtable_fixups(assembly: *mut ASSEMBLY, fixups: *mut *mut VTableFixup, count: *mut DWORD) -> HRESULT {
    let mut size: ULONG;
    size = assembly_datadir_get_data(
        assembly,
        core::ptr::addr_of_mut!((*(*assembly).corhdr).VTableFixups),
        fixups as *mut *mut core::ffi::c_void,
    );
    *count = (size as usize / core::mem::size_of::<VTableFixup>()) as DWORD;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_native_entrypoint(assembly: *mut ASSEMBLY, func: *mut NativeEntryPointFunc) -> HRESULT {
    if (*(*assembly).corhdr).Flags & COMIMAGE_FLAGS_NATIVE_ENTRYPOINT != 0 {
        *func = ::core::mem::transmute::<*mut ::core::ffi::c_void, NativeEntryPointFunc>(
            assembly_rva_to_va(
                assembly,
                (*(*assembly).corhdr).__bindgen_anon_1.EntryPointRVA as ULONG,
            ),
        );
        return S_OK;
    } else {
        *func = None;
        return S_FALSE;
    }
}
