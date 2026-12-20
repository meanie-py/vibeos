use crate::d3dcompiler_43::utils::debug_d3dcompiler_d3d_blob_part;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dcompiler_blob {
    pub ID3DBlob_iface: ID3DBlob,
    pub refcount: LONG,
    pub size: SIZE_T,
    pub data: *mut core::ffi::c_void,
}
pub type Pd3dcompiler_blob = *mut d3dcompiler_blob;
unsafe extern "C" fn impl_from_ID3DBlob(iface: *mut ID3DBlob) -> *mut d3dcompiler_blob {
    CONTAINING_RECORD!(iface, d3dcompiler_blob, ID3DBlob_iface)
}
unsafe extern "system" fn d3dcompiler_blob_QueryInterface(
    iface: *mut ID3DBlob,
    riid: REFIID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3D10Blob))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        IUnknown_AddRef((iface as *mut core::ffi::c_void).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        "%s not implemented, returning E_NOINTERFACE\n",
        debugstr_guid(riid)
    );

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d3dcompiler_blob_AddRef(iface: *mut ID3DBlob) -> ULONG {
    let blob: *mut d3dcompiler_blob = impl_from_ID3DBlob(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*blob).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn d3dcompiler_blob_Release(iface: *mut ID3DBlob) -> ULONG {
    let blob: *mut d3dcompiler_blob = impl_from_ID3DBlob(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*blob).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        free((*blob).data);
        free(blob as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3dcompiler_blob_GetBufferPointer(iface: *mut ID3DBlob) -> *mut core::ffi::c_void {
    let blob: *mut d3dcompiler_blob = impl_from_ID3DBlob(iface);

    (*blob).data
}
unsafe extern "system" fn d3dcompiler_blob_GetBufferSize(iface: *mut ID3DBlob) -> SIZE_T {
    let blob: *mut d3dcompiler_blob = impl_from_ID3DBlob(iface);

    return (*blob).size;
}

unsafe extern "C" fn d3dcompiler_blob_init(
    blob: *mut d3dcompiler_blob,
    data_size: SIZE_T,
) -> HRESULT {
    (*blob).ID3DBlob_iface.lpVtbl = &d3dcompiler_blob_vtbl as *const ID3D10BlobVtbl;
    (*blob).refcount = 1;
    (*blob).size = data_size;

    (*blob).data = calloc(1, (data_size) as u32);
    if (*blob).data.is_null()
    {
        ERR!("Failed to allocate D3D blob data memory\n");
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DCreateBlob(data_size: SIZE_T, blob: *mut *mut ID3DBlob) -> HRESULT {
    let mut object: *mut d3dcompiler_blob;
    let mut hr: HRESULT;

    if blob.is_null() {
        WARN!("Invalid blob specified.\n");
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    object = calloc(1, (core::mem::size_of::<d3dcompiler_blob>() as SIZE_T) as u32) as *mut d3dcompiler_blob;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3dcompiler_blob_init(object, data_size);
    if hr < 0 {
        WARN!("Failed to initialize blob, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *blob = core::ptr::addr_of_mut!((*object).ID3DBlob_iface);

    return S_OK;
}

unsafe extern "C" fn check_blob_part(tag: DWORD, part: D3D_BLOB_PART) -> BOOL {
    let mut add: BOOL = (FALSE) as BOOL;

    match part {
        D3D_BLOB_INPUT_SIGNATURE_BLOB => {
            if tag == TAG_ISGN {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_OUTPUT_SIGNATURE_BLOB => {
            if tag == TAG_OSGN || tag == TAG_OSG5 {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB => {
            if tag == TAG_ISGN || tag == TAG_OSGN || tag == TAG_OSG5 {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_PATCH_CONSTANT_SIGNATURE_BLOB => {
            if tag == TAG_PCSG {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_ALL_SIGNATURE_BLOB => {
            if tag == TAG_ISGN || tag == TAG_OSGN || tag == TAG_OSG5 || tag == TAG_PCSG {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_DEBUG_INFO => {
            if tag == TAG_SDBG {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_LEGACY_SHADER => {
            if tag == TAG_Aon9 {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_XNA_PREPASS_SHADER => {
            if tag == TAG_XNAP {
                add = (TRUE) as BOOL;
            }
        }

        D3D_BLOB_XNA_SHADER => {
            if tag == TAG_XNAS {
                add = (TRUE) as BOOL;
            }
        }

        _ => {
            FIXME!("Unhandled D3D_BLOB_PART %s.\n", debug_d3dcompiler_d3d_blob_part(part));
        }
    }

    add
}

unsafe extern "C" fn d3dcompiler_get_blob_part(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    part: UINT,
    flags: UINT,
    blob: *mut *mut ID3DBlob,
) -> HRESULT {
    let src_dxbc: vkd3d_shader_code = vkd3d_shader_code {
        code: data,
        size: data_size as size_t,
    };
    let mut sections: *mut vkd3d_shader_dxbc_section_desc = core::ptr::null_mut();
    let mut src_dxbc_desc: vkd3d_shader_dxbc_desc = vkd3d_shader_dxbc_desc {
        tag: 0,
        checksum: [0; 4],
        version: 0,
        size: 0,
        section_count: 0,
        sections: core::ptr::null_mut(),
    };
    let mut dst_dxbc: vkd3d_shader_code = vkd3d_shader_code {
        code: core::ptr::null(),
        size: 0,
    };
    let mut section_count: core::ffi::c_uint;
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;
    let mut ret: core::ffi::c_int;

    if data.is_null() || (data_size as usize) < (DXBC_HEADER_SIZE as _) || flags != 0 || blob.is_null() {
        WARN!(
            "Invalid arguments: data %p, data_size %Iu, flags %#x, blob %p.\n",
            data, data_size, flags, blob
        );
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    if part > D3D_BLOB_TEST_COMPILE_REPORT
        || (part < D3D_BLOB_TEST_ALTERNATE_SHADER && part > D3D_BLOB_DEBUG_NAME)
    {
        WARN!("Invalid D3D_BLOB_PART: part %s\n", debug_d3dcompiler_d3d_blob_part(part));
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    ret = vkd3d_shader_parse_dxbc(
        &src_dxbc,
        0,
        &mut src_dxbc_desc,
        core::ptr::null_mut(),
    );
    if ret < 0 {
        WARN!("Failed to parse source data, ret %d.\n", ret);
        return E_FAIL;
    }

    sections = calloc(
        (src_dxbc_desc.section_count) as _,
        (core::mem::size_of::<vkd3d_shader_dxbc_section_desc>() as size_t) as _,
    ) as *mut vkd3d_shader_dxbc_section_desc;
    if sections.is_null() {
        ERR!("Failed to allocate sections memory.\n");
        vkd3d_shader_free_dxbc(&mut src_dxbc_desc);
        return E_OUTOFMEMORY;
    }

    i = 0;
    section_count = 0;
    while (i as size_t) < src_dxbc_desc.section_count {
        let src_section: *const vkd3d_shader_dxbc_section_desc =
            src_dxbc_desc.sections.offset(i as isize);

        if check_blob_part((*src_section).tag, part) != 0 {
            *sections.offset(section_count as isize) = *src_section;
            section_count += 1;
        }
        i += 1;
    }

    match part {
        D3D_BLOB_INPUT_SIGNATURE_BLOB
        | D3D_BLOB_OUTPUT_SIGNATURE_BLOB
        | D3D_BLOB_PATCH_CONSTANT_SIGNATURE_BLOB
        | D3D_BLOB_DEBUG_INFO
        | D3D_BLOB_LEGACY_SHADER
        | D3D_BLOB_XNA_PREPASS_SHADER
        | D3D_BLOB_XNA_SHADER => {
            if section_count != 1 {
                section_count = 0;
            }
        }
        D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB => {
            if section_count != 2 {
                section_count = 0;
            }
        }
        D3D_BLOB_ALL_SIGNATURE_BLOB => {
            if section_count != 3 {
                section_count = 0;
            }
        }
        _ => {
            FIXME!("Unhandled D3D_BLOB_PART %s.\n", debug_d3dcompiler_d3d_blob_part(part));
        }
    }

    'done: {
        if section_count == 0 {
            WARN!("Nothing to write into the blob.\n");
            hr = E_FAIL;
            break 'done;
        }

        // some parts aren't full DXBCs, they contain only the data
        if section_count == 1
            && (part == D3D_BLOB_DEBUG_INFO
                || part == D3D_BLOB_LEGACY_SHADER
                || part == D3D_BLOB_XNA_PREPASS_SHADER
                || part == D3D_BLOB_XNA_SHADER)
        {
            dst_dxbc = (*sections.offset(0 as isize)).data;
        } else {
            ret = vkd3d_shader_serialize_dxbc(
                section_count as size_t,
                sections,
                &mut dst_dxbc,
                core::ptr::null_mut(),
            );
            if ret < 0 {
                WARN!("Failed to serialise DXBC, ret %d.\n", ret);
                hr = E_FAIL;
                break 'done;
            }
        }

        hr = D3DCreateBlob(dst_dxbc.size as SIZE_T, blob);
        if hr < 0 {
            WARN!("Failed to create blob, hr %#lx.\n", hr);
        } else {
            memcpy(
                ID3D10Blob_GetBufferPointer(*blob),
                dst_dxbc.code,
                dst_dxbc.size,
            );
        }
        if dst_dxbc.code != (*sections.offset(0 as isize)).data.code {
            vkd3d_shader_free_shader_code(&mut dst_dxbc);
        }
    }

    free(sections as *mut core::ffi::c_void);
    vkd3d_shader_free_dxbc(&mut src_dxbc_desc);

    hr
}

unsafe extern "C" fn check_blob_strip(mut tag: DWORD, mut flags: UINT) -> BOOL {
    let mut add: BOOL = (TRUE) as BOOL;

    if flags & D3DCOMPILER_STRIP_TEST_BLOBS != 0 {
        FIXME!("Unhandled flag D3DCOMPILER_STRIP_TEST_BLOBS.\n");
    }

    match tag {
        TAG_RDEF | TAG_STAT => {
            if flags & D3DCOMPILER_STRIP_REFLECTION_DATA != 0 {
                add = (FALSE) as BOOL;
            }
        }
        TAG_SDBG => {
            if flags & D3DCOMPILER_STRIP_DEBUG_INFO != 0 {
                add = (FALSE) as BOOL;
            }
        }
        _ => {}
    }

    return add;
}

unsafe extern "C" fn d3dcompiler_strip_shader(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    flags: UINT,
    blob: *mut *mut ID3DBlob,
) -> HRESULT {
    let src_dxbc = vkd3d_shader_code {
        code: data,
        size: data_size as size_t,
    };
    let mut sections: *mut vkd3d_shader_dxbc_section_desc = core::ptr::null_mut();
    let mut src_dxbc_desc: vkd3d_shader_dxbc_desc = vkd3d_shader_dxbc_desc {
        tag: 0,
        checksum: [0; 4],
        version: 0,
        size: 0,
        section_count: 0,
        sections: core::ptr::null_mut(),
    };
    let mut dst_dxbc: vkd3d_shader_code = vkd3d_shader_code {
        code: core::ptr::null(),
        size: 0,
    };
    let mut section_count: core::ffi::c_uint;
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;
    let mut ret: core::ffi::c_int;

    if blob.is_null() {
        WARN!("NULL for blob specified\n");
        return E_FAIL;
    }

    if data.is_null() || data_size < (DXBC_HEADER_SIZE as SIZE_T) {
        WARN!("Invalid arguments: data %p, data_size %Iu.\n", data, data_size);
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    ret = vkd3d_shader_parse_dxbc(&src_dxbc, 0, &mut src_dxbc_desc, core::ptr::null_mut());
    if ret < 0 {
        WARN!("Failed to parse source data, ret %d.\n", ret);
        return E_FAIL;
    }

    /* src_dxbc.count >= dst_dxbc.count */
    sections = calloc((src_dxbc_desc.section_count) as _, (core::mem::size_of::<vkd3d_shader_dxbc_section_desc>() as size_t) as _)
        as *mut vkd3d_shader_dxbc_section_desc;
    if sections.is_null() {
        ERR!("Failed to allocate sections memory.\n");
        vkd3d_shader_free_dxbc(&mut src_dxbc_desc);
        return E_OUTOFMEMORY;
    }

    i = 0;
    section_count = 0;
    while (i as size_t) < src_dxbc_desc.section_count {
        let src_section: *const vkd3d_shader_dxbc_section_desc = src_dxbc_desc.sections.add(i as usize);

        if check_blob_strip((*src_section).tag, flags) != 0 {
            *sections.add(section_count as usize) = *src_section;
            section_count += 1;
        }
        i += 1;
    }

    ret = vkd3d_shader_serialize_dxbc(section_count as size_t, sections, &mut dst_dxbc, core::ptr::null_mut());
    if ret < 0 {
        WARN!("Failed to serialise DXBC, ret %d.\n", ret);
        hr = E_FAIL;
        'done: {
            free(sections as *mut core::ffi::c_void);
            vkd3d_shader_free_dxbc(&mut src_dxbc_desc);
        }
        return hr;
    }

    hr = D3DCreateBlob(dst_dxbc.size as SIZE_T, blob);
    if hr < 0 {
        WARN!("Failed to create blob, hr %#lx.\n", hr);
    } else {
        memcpy(ID3D10Blob_GetBufferPointer(*blob), dst_dxbc.code, dst_dxbc.size);
    }
    vkd3d_shader_free_shader_code(&mut dst_dxbc);

    free(sections as *mut core::ffi::c_void);
    vkd3d_shader_free_dxbc(&mut src_dxbc_desc);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DGetBlobPart(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    part: D3D_BLOB_PART,
    flags: UINT,
    blob: *mut *mut ID3DBlob,
) -> HRESULT {
    return d3dcompiler_get_blob_part(data, data_size, part, flags, blob);
}

#[no_mangle]
pub unsafe extern "system" fn D3DGetInputSignatureBlob(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    blob: *mut *mut ID3DBlob,
) -> HRESULT {
    d3dcompiler_get_blob_part(
        data,
        data_size,
        D3D_BLOB_INPUT_SIGNATURE_BLOB,
        0,
        blob,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DGetOutputSignatureBlob(data: *const core::ffi::c_void, data_size: SIZE_T, blob: *mut *mut ID3DBlob) -> HRESULT {
    return d3dcompiler_get_blob_part(data, data_size, D3D_BLOB_OUTPUT_SIGNATURE_BLOB, 0, blob);
}

#[no_mangle]
pub unsafe extern "system" fn D3DGetInputAndOutputSignatureBlob(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    blob: *mut *mut ID3DBlob,
) -> HRESULT {
    d3dcompiler_get_blob_part(data, data_size, D3D_BLOB_INPUT_AND_OUTPUT_SIGNATURE_BLOB, 0, blob)
}

#[no_mangle]
pub unsafe extern "system" fn D3DGetDebugInfo(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    blob: *mut *mut ID3DBlob,
) -> HRESULT {
    d3dcompiler_get_blob_part(
        data,
        data_size,
        D3D_BLOB_DEBUG_INFO,
        0,
        blob,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DStripShader(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    flags: UINT,
    blob: *mut *mut ID3D10Blob,
) -> HRESULT {
    TRACE!("data %p, data_size %Iu, flags %#x, blob %p.\n", data, data_size, flags, blob);
    d3dcompiler_strip_shader(data, data_size, flags, blob)
}

#[no_mangle]
pub unsafe extern "system" fn D3DReadFileToBlob(
    filename: *const WCHAR,
    contents: *mut *mut ID3DBlob,
) -> HRESULT {
    let mut object: *mut d3dcompiler_blob = core::ptr::null_mut();
    let mut data_size: SIZE_T = 0;
    let mut read_size: DWORD = 0;
    let mut file: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!("filename %s, contents %p.\n", debugstr_w(filename), contents);

    file = CreateFileW(
        filename,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    data_size = GetFileSize(file, core::ptr::null_mut()) as SIZE_T;
    if data_size == (INVALID_FILE_SIZE as SIZE_T) {
        CloseHandle(file);
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    object = calloc(
        1,
        (core::mem::size_of::<d3dcompiler_blob>()) as _,
    ) as *mut d3dcompiler_blob;
    if object.is_null() {
        CloseHandle(file);
        return E_OUTOFMEMORY;
    }

    hr = d3dcompiler_blob_init(object, data_size);
    if hr < 0 {
        WARN!("Failed to initialise blob, hr %#lx.\n", hr);
        CloseHandle(file);
        free((object).cast());
        return hr;
    }

    if ReadFile(
        file,
        (*object).data,
        data_size as DWORD,
        &mut read_size,
        core::ptr::null_mut(),
    ) == 0
        || read_size as SIZE_T != data_size
    {
        WARN!("Failed to read file contents.\n");
        CloseHandle(file);
        free((*object).data);
        free((object).cast());
        return E_FAIL;
    }
    CloseHandle(file);
    (*object).size = read_size as SIZE_T;

    *contents = core::ptr::addr_of_mut!((*object).ID3DBlob_iface);

    TRACE!("Returning ID3DBlob %p.\n", *contents);

    S_OK
}
#[no_mangle]
pub unsafe extern "system" fn D3DWriteBlobToFile(blob: *mut ID3DBlob, filename: *const WCHAR, overwrite: BOOL) -> HRESULT {
    let mut written_size: DWORD = core::mem::zeroed();
    let mut data_size: SIZE_T;
    let mut file: HANDLE;
    let mut ret: BOOL;

    file = CreateFileW(filename, GENERIC_WRITE, FILE_SHARE_READ, core::ptr::null_mut(), if overwrite != 0 { CREATE_ALWAYS } else { CREATE_NEW },
            FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if file == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    data_size = ID3D10Blob_GetBufferSize(blob);
    ret = WriteFile(file, ID3D10Blob_GetBufferPointer(blob), (data_size) as DWORD, &mut written_size, core::ptr::null_mut());
    CloseHandle(file);
    if ret == 0 || data_size != written_size as SIZE_T {
        WARN!("Failed to write blob contents.\n");
        return E_FAIL;
    }

    return S_OK;
}

// COM vtable tables — generated from blob.c by vtbl_gen.py
/// blob.c:106 `static const ID3D10BlobVtbl d3dcompiler_blob_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dcompiler_blob_vtbl: ID3D10BlobVtbl = ID3D10BlobVtbl {
    QueryInterface: Some(d3dcompiler_blob_QueryInterface),
    AddRef: Some(d3dcompiler_blob_AddRef),
    Release: Some(d3dcompiler_blob_Release),
    GetBufferPointer: Some(d3dcompiler_blob_GetBufferPointer),
    GetBufferSize: Some(d3dcompiler_blob_GetBufferSize),
};
