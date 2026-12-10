// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx9_file {
    pub ID3DXFile_iface: ID3DXFile,
    pub ref_: LONG,
    pub dxfile: *mut IDirectXFile,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx9_file_enum_object {
    pub ID3DXFileEnumObject_iface: ID3DXFileEnumObject,
    pub ref_: LONG,
    pub child_count: core::ffi::c_uint,
    pub children: *mut *mut ID3DXFileData,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx9_file_data {
    pub ID3DXFileData_iface: ID3DXFileData,
    pub ref_: LONG,
    pub reference: BOOL,
    pub dxfile_data: *mut IDirectXFileData,
    pub child_count: core::ffi::c_uint,
    pub children: *mut *mut ID3DXFileData,
}
unsafe extern "C" fn error_dxfile_to_d3dxfile(mut error: HRESULT) -> HRESULT {
    match error {
        DXFILEERR_BADFILETYPE => return D3DXFERR_BADFILETYPE,
        DXFILEERR_BADFILEVERSION => return D3DXFERR_BADFILEVERSION,
        DXFILEERR_BADFILEFLOATSIZE => return D3DXFERR_BADFILEFLOATSIZE,
        DXFILEERR_PARSEERROR => return D3DXFERR_PARSEERROR,
        DXFILEERR_BADVALUE => return D3DXFERR_BADVALUE,
        _ => {
            WINE_FIXME!("Cannot map error %#lx.\n", error);
            return E_FAIL;
        }
    }
}
unsafe extern "C" fn impl_from_ID3DXFile(iface: *mut ID3DXFile) -> *mut d3dx9_file {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3dx9_file, ID3DXFile_iface)) as *mut d3dx9_file
}
unsafe extern "C" fn impl_from_ID3DXFileEnumObject(iface: *mut ID3DXFileEnumObject) -> *mut d3dx9_file_enum_object {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3dx9_file_enum_object, ID3DXFileEnumObject_iface)) as *mut d3dx9_file_enum_object
}
unsafe extern "C" fn impl_from_ID3DXFileData(iface: *mut ID3DXFileData) -> *mut d3dx9_file_data {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3dx9_file_data, ID3DXFileData_iface))
        as *mut d3dx9_file_data
}

unsafe extern "system" fn d3dx9_file_data_QueryInterface(iface: *mut ID3DXFileData, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3DXFileData) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"Interface %s not found.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_file_data_AddRef(iface: *mut ID3DXFileData) -> ULONG {
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*file_data).ref_) as *mut core::ffi::c_long) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", file_data, refcount);

    refcount
}

unsafe extern "system" fn d3dx9_file_data_Release(iface: *mut ID3DXFileData) -> ULONG {
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*file_data).ref_)) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", file_data, refcount);

    if refcount == 0 {
        let mut i: ULONG = 0;

        while i < (*file_data).child_count {
            let child: *mut ID3DXFileData = *(*file_data).children.add(i as usize);
            (*(*child).lpVtbl).Release.unwrap_unchecked()(child);
            i = i.wrapping_add(1);
        }
        free((*file_data).children as *mut core::ffi::c_void);
        IDirectXFileData_Release((*file_data).dxfile_data);
        free(file_data as *mut core::ffi::c_void);
    }

    refcount
}
unsafe extern "system" fn d3dx9_file_data_GetEnum(
    iface: *mut ID3DXFileData,
    enum_object: *mut *mut ID3DXFileEnumObject,
) -> HRESULT {
    FIXME!("iface %p, enum_object %p stub!\n", iface, enum_object);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_file_data_GetName(iface: *mut ID3DXFileData, name: *mut ::core::ffi::c_char, size: *mut SIZE_T) -> HRESULT {
    TRACE!("iface %p, name %p, size %p.\n", iface, name, size);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    let mut dxfile_size: DWORD = 0;
    let mut ret: HRESULT;

    if size.is_null() {
        return D3DXFERR_BADVALUE as HRESULT;
    }

    dxfile_size = *size as DWORD;

    ret = IDirectXFileData_GetName((*file_data).dxfile_data, name, &raw mut dxfile_size);
    if ret != DXFILE_OK as HRESULT {
        return error_dxfile_to_d3dxfile(ret);
    }

    if dxfile_size == 0 {
        dxfile_size = 1 as DWORD;
        if !name.is_null() && *size != 0 {
            *name.offset(0 as isize) = 0 as ::core::ffi::c_char;
        }
    }

    *size = dxfile_size as SIZE_T;

    return S_OK as HRESULT;
}
unsafe extern "system" fn d3dx9_file_data_GetId(iface: *mut ID3DXFileData, guid: *mut GUID) -> HRESULT {
    TRACE!("iface %p, guid %p.\n", iface, guid);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    let mut ret: HRESULT;

    if guid.is_null() {
        return E_POINTER;
    }

    ret = IDirectXFileData_GetId((*file_data).dxfile_data, guid);
    if ret != (DXFILE_OK as HRESULT) {
        return error_dxfile_to_d3dxfile(ret);
    }

    return S_OK;
}

unsafe extern "system" fn d3dx9_file_data_Lock(iface: *mut ID3DXFileData, size: *mut SIZE_T, data: *mut *const core::ffi::c_void) -> HRESULT {
    TRACE!("iface %p, size %p, data %p.\n", iface, size, data);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    let mut dxfile_size: DWORD = 0;
    let mut ret: HRESULT;

    if size.is_null() || data.is_null() {
        return E_POINTER;
    }

    ret = IDirectXFileData_GetData((*file_data).dxfile_data, core::ptr::null_mut(), &raw mut dxfile_size, data as *mut *mut core::ffi::c_void);
    if ret != (DXFILE_OK as HRESULT) {
        return error_dxfile_to_d3dxfile(ret);
    }

    *size = dxfile_size as SIZE_T;

    return S_OK;
}
unsafe extern "system" fn d3dx9_file_data_Unlock(iface: *mut ID3DXFileData) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    S_OK
}

unsafe extern "system" fn d3dx9_file_data_GetType(iface: *mut ID3DXFileData, guid: *mut GUID) -> HRESULT {
    TRACE!("iface %p, guid %p.\n", iface, guid);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    let mut dxfile_guid: *const GUID = core::ptr::null();
    let ret: HRESULT;

    ret = IDirectXFileData_GetType((*file_data).dxfile_data, &raw mut dxfile_guid);
    if ret != (DXFILE_OK as HRESULT) {
        return error_dxfile_to_d3dxfile(ret);
    }

    *guid = *dxfile_guid;

    return S_OK;
}

unsafe extern "system" fn d3dx9_file_data_IsReference(iface: *mut ID3DXFileData) -> BOOL {
    TRACE!("iface %p.\n", iface);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);

    (*file_data).reference
}

unsafe extern "system" fn d3dx9_file_data_GetChildren(iface: *mut ID3DXFileData, children: *mut SIZE_T) -> HRESULT {
    TRACE!("iface %p, children %p.\n", iface, children);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);
    if children.is_null() {
        return E_POINTER;
    }
    *children = (*file_data).child_count as SIZE_T;
    S_OK
}

unsafe extern "system" fn d3dx9_file_data_GetChild(iface: *mut ID3DXFileData, id: SIZE_T, object: *mut *mut ID3DXFileData) -> HRESULT {
    TRACE!("iface %p, id %#Ix, object %p.\n", iface, id, object);
    let file_data: *mut d3dx9_file_data = impl_from_ID3DXFileData(iface);

    if object.is_null() {
        return E_POINTER;
    }

    *object = *(*file_data).children.offset(id as isize);
    (*(**object).lpVtbl).AddRef.unwrap_unchecked()(*object);

    return S_OK;
}
unsafe extern "C" fn d3dx9_file_data_create(dxfile_object: *mut IDirectXFileObject, ret_iface: *mut *mut ID3DXFileData) -> HRESULT {
    TRACE!("dxfile_object %p, ret_iface %p.\n", dxfile_object, ret_iface);
    let mut object: *mut d3dx9_file_data = core::ptr::null_mut();
    let mut data_object: *mut IDirectXFileObject = core::ptr::null_mut();
    let mut children_array_size: core::ffi::c_uint = 0;
    let mut ret: HRESULT = 0;

    *ret_iface = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<d3dx9_file_data>()) as *mut d3dx9_file_data;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXFileData_iface.lpVtbl = &raw const d3dx9_file_data_vtbl as *const ID3DXFileDataVtbl;
    (*object).ref_ = 1;

    ret = IDirectXFileObject_QueryInterface(dxfile_object, &raw const IID_IDirectXFileData, &raw mut (*object).dxfile_data as *mut *mut core::ffi::c_void);
    if ret < 0 {
        let mut reference: *mut IDirectXFileDataReference = core::ptr::null_mut();

        ret = IDirectXFileObject_QueryInterface(dxfile_object, &raw const IID_IDirectXFileDataReference, &raw mut reference as *mut *mut core::ffi::c_void);
        if ret >= 0 {
            ret = IDirectXFileDataReference_Resolve(reference, &raw mut (*object).dxfile_data);
            IUnknown_Release((reference).cast());
            if ret < 0 {
                free(object as *mut core::ffi::c_void);
                return E_FAIL;
            }
            (*object).reference = (TRUE as i32);
        } else {
            free(object as *mut core::ffi::c_void);
            return E_FAIL;
        }
    }

    loop {
        ret = IDirectXFileData_GetNextObject((*object).dxfile_data, &raw mut data_object);
        if !(ret >= 0) {
            break;
        }
        if (*object).child_count >= children_array_size {
            let mut new_children: *mut *mut ID3DXFileData = core::ptr::null_mut();

            children_array_size = if !(*object).children.is_null() {
                children_array_size.wrapping_mul(2)
            } else {
                4
            };
            new_children = realloc(
                (*object).children as *mut core::ffi::c_void,
                (core::mem::size_of::<*mut ID3DXFileData>()).wrapping_mul(children_array_size as usize),
            ) as *mut *mut ID3DXFileData;
            if new_children.is_null() {
                ret = E_OUTOFMEMORY;
                break;
            } else {
                (*object).children = new_children;
            }
        }
        ret = d3dx9_file_data_create(
            data_object,
            (*object).children.offset((*object).child_count as isize),
        );
        IUnknown_Release((data_object).cast());
        if ret < 0 {
            break;
        }
        (*object).child_count = (*object).child_count.wrapping_add(1);
    }
    if ret != DXFILEERR_NOMOREOBJECTS {
        ((*(*object).ID3DXFileData_iface.lpVtbl).Release
            .unwrap_unchecked())(&raw mut (*object).ID3DXFileData_iface);
        return ret;
    }
    if !(*object).children.is_null() {
        let mut new_children: *mut *mut ID3DXFileData = core::ptr::null_mut();

        new_children = realloc(
            (*object).children as *mut core::ffi::c_void,
            (core::mem::size_of::<*mut ID3DXFileData>()).wrapping_mul((*object).child_count as usize),
        ) as *mut *mut ID3DXFileData;
        if !new_children.is_null() {
            (*object).children = new_children;
        }
    }

    *ret_iface = &raw mut (*object).ID3DXFileData_iface;

    return S_OK;
}
unsafe extern "system" fn d3dx9_file_enum_object_QueryInterface(iface: *mut ID3DXFileEnumObject, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3DXFileEnumObject)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_file_enum_object_AddRef(iface: *mut ID3DXFileEnumObject) -> ULONG {
    let file_enum: *mut d3dx9_file_enum_object = impl_from_ID3DXFileEnumObject(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*file_enum).ref_) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", file_enum, refcount);

    return refcount;
}

unsafe extern "system" fn d3dx9_file_enum_object_Release(iface: *mut ID3DXFileEnumObject) -> ULONG {
    let file_enum: *mut d3dx9_file_enum_object = impl_from_ID3DXFileEnumObject(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*file_enum).ref_)) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", file_enum, refcount);

    if refcount == 0 {
        let mut i: ULONG = 0;
        while i < (*file_enum).child_count {
            let child: *mut ID3DXFileData = *(*file_enum).children.offset(i as isize);
            ((*(*child).lpVtbl).Release.unwrap_unchecked())(child);
            i = i.wrapping_add(1);
        }
        free((*file_enum).children as *mut core::ffi::c_void);
        free(file_enum as *mut core::ffi::c_void);
    }

    refcount
}
unsafe extern "system" fn d3dx9_file_enum_object_GetFile(
    iface: *mut ID3DXFileEnumObject,
    file: *mut *mut ID3DXFile,
) -> HRESULT {
    FIXME!("iface %p, file %p stub!\n", iface, file);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_file_enum_object_GetChildren(iface: *mut ID3DXFileEnumObject, children: *mut SIZE_T) -> HRESULT {
    TRACE!("iface %p, children %p.\n", iface, children);
    let file_enum: *mut d3dx9_file_enum_object = impl_from_ID3DXFileEnumObject(iface);

    if children.is_null() {
        return E_POINTER;
    }

    *children = (*file_enum).child_count as SIZE_T;

    return S_OK;
}

unsafe extern "system" fn d3dx9_file_enum_object_GetChild(iface: *mut ID3DXFileEnumObject, id: SIZE_T, object: *mut *mut ID3DXFileData) -> HRESULT {
    TRACE!("iface %p, id %#Ix, object %p.\n", iface, id, object);
    let file_enum: *mut d3dx9_file_enum_object = impl_from_ID3DXFileEnumObject(iface);

    if object.is_null() {
        return E_POINTER;
    }

    *object = *(*file_enum).children.offset(id as isize);
    ((*(**object).lpVtbl).AddRef.unwrap_unchecked())(*object);

    return S_OK;
}
unsafe extern "system" fn d3dx9_file_enum_object_GetDataObjectById(
    iface: *mut ID3DXFileEnumObject,
    guid: REFGUID,
    object: *mut *mut ID3DXFileData,
) -> HRESULT {
    FIXME!("iface %p, guid %s, object %p stub!\n", iface, debugstr_guid(guid), object);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx9_file_enum_object_GetDataObjectByName(
    iface: *mut ID3DXFileEnumObject,
    name: *const i8,
    object: *mut *mut ID3DXFileData,
) -> HRESULT {
    FIXME!("iface %p, name %s, object %p stub!\n", iface, debugstr_a(name), object);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_file_QueryInterface(iface: *mut ID3DXFile, riid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DXFile))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as *const core::ffi::c_char,
        debugstr_guid(riid),
    );

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_file_AddRef(iface: *mut ID3DXFile) -> ULONG {
    let file: *mut d3dx9_file = impl_from_ID3DXFile(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*file).ref_) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", file, refcount);

    refcount
}

unsafe extern "system" fn d3dx9_file_Release(iface: *mut ID3DXFile) -> ULONG {
    let file: *mut d3dx9_file = impl_from_ID3DXFile(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*file).ref_) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", file, refcount);

    if refcount == 0 {
        IDirectXFile_Release((*file).dxfile);
        free(file as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_file_CreateEnumObject(iface: *mut ID3DXFile, source: *const core::ffi::c_void, options: D3DXF_FILELOADOPTIONS, enum_object: *mut *mut ID3DXFileEnumObject) -> HRESULT {
    let file: *mut d3dx9_file = impl_from_ID3DXFile(iface);
    let mut object: *mut d3dx9_file_enum_object = core::ptr::null_mut();
    let mut dxfile_enum_object: *mut IDirectXFileEnumObject = core::ptr::null_mut();
    let mut dxfile_source: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut dxfile_options: DXFILELOADOPTIONS = 0;
    let mut dxfile_resource: DXFILELOADRESOURCE = core::mem::zeroed();
    let mut dxfile_memory: DXFILELOADMEMORY = core::mem::zeroed();
    let mut data_object: *mut IDirectXFileData = core::ptr::null_mut();
    let mut children_array_size: core::ffi::c_uint = 0;
    let mut ret: HRESULT;

    TRACE!(b"iface %p, source %p, options %#lx, enum_object %p.\n\0".as_ptr() as PCHAR, iface, source, options, enum_object);

    if enum_object.is_null() {
        return E_POINTER;
    }

    *enum_object = core::ptr::null_mut();

    if options == D3DXF_FILELOAD_FROMFILE {
        dxfile_source = source as *mut core::ffi::c_void;
        dxfile_options = (DXFILELOAD_FROMFILE) as DXFILELOADOPTIONS;
    } else if options == D3DXF_FILELOAD_FROMRESOURCE {
        let resource: *mut D3DXF_FILELOADRESOURCE = source as *mut D3DXF_FILELOADRESOURCE;

        dxfile_resource.hModule = (*resource).hModule;
        dxfile_resource.lpName = (*resource).lpName;
        dxfile_resource.lpType = (*resource).lpType;
        dxfile_source = &raw mut dxfile_resource as *mut core::ffi::c_void;
        dxfile_options = (DXFILELOAD_FROMRESOURCE) as DXFILELOADOPTIONS;
    } else if options == D3DXF_FILELOAD_FROMMEMORY {
        let memory: *mut D3DXF_FILELOADMEMORY = source as *mut D3DXF_FILELOADMEMORY;

        dxfile_memory.lpMemory = (*memory).lpMemory as *mut core::ffi::c_void;
        dxfile_memory.dSize = ((*memory).dSize) as u32;
        dxfile_source = &raw mut dxfile_memory as *mut core::ffi::c_void;
        dxfile_options = (DXFILELOAD_FROMMEMORY) as DXFILELOADOPTIONS;
    } else {
        FIXME!(b"Source type %lu not handled yet.\n\0".as_ptr() as PCHAR, options);
        return E_NOTIMPL;
    }

    object = calloc(1, core::mem::size_of::<d3dx9_file_enum_object>()) as *mut d3dx9_file_enum_object;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXFileEnumObject_iface.lpVtbl = &raw const d3dx9_file_enum_object_vtbl as *const ID3DXFileEnumObjectVtbl;
    (*object).ref_ = 1;

    ret = IDirectXFile_CreateEnumObject((*file).dxfile, dxfile_source, dxfile_options, &raw mut dxfile_enum_object);

    if ret != S_OK {
        free(object as *mut core::ffi::c_void);
        return ret;
    }

    loop {
        ret = IDirectXFileEnumObject_GetNextDataObject(dxfile_enum_object, &raw mut data_object);
        if !(ret >= 0) {
            break;
        }

        if (*object).child_count >= children_array_size {
            let new_children: *mut *mut ID3DXFileData;
            children_array_size = if !(*object).children.is_null() {
                children_array_size.wrapping_mul(2)
            } else {
                4
            };
            new_children = realloc(
                (*object).children as *mut core::ffi::c_void,
                core::mem::size_of::<*mut ID3DXFileData>().wrapping_mul(children_array_size as usize),
            ) as *mut *mut ID3DXFileData;
            if new_children.is_null() {
                ret = E_OUTOFMEMORY;
                break;
            }
            (*object).children = new_children;
        }

        ret = d3dx9_file_data_create(
            data_object as *mut IDirectXFileObject,
            (*object).children.add((*object).child_count as usize),
        );
        IUnknown_Release((data_object).cast());
        if ret < 0 {
            break;
        }
        (*object).child_count = (*object).child_count.wrapping_add(1);
    }

    if !(*object).children.is_null() {
        let new_children: *mut *mut ID3DXFileData = realloc(
            (*object).children as *mut core::ffi::c_void,
            core::mem::size_of::<*mut ID3DXFileData>().wrapping_mul((*object).child_count as usize),
        ) as *mut *mut ID3DXFileData;
        if !new_children.is_null() {
            (*object).children = new_children;
        }
    }

    IDirectXFileEnumObject_Release(dxfile_enum_object);

    if ret != DXFILEERR_NOMOREOBJECTS {
        WARN!(b"Cannot get all top level data objects\n\0".as_ptr() as PCHAR);
    }

    TRACE!(b"Found %u children.\n\0".as_ptr() as PCHAR, (*object).child_count);

    *enum_object = &raw mut (*object).ID3DXFileEnumObject_iface;

    return S_OK;
}
unsafe extern "system" fn d3dx9_file_CreateSaveObject(
    iface: *mut ID3DXFile,
    data: *const core::ffi::c_void,
    options: D3DXF_FILESAVEOPTIONS,
    format: D3DXF_FILEFORMAT,
    save_object: *mut *mut ID3DXFileSaveObject,
) -> HRESULT {
    FIXME!("iface %p, data %p, options %#lx, format %#lx, save_object %p stub!\n", iface, data, options, format, save_object);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx9_file_RegisterTemplates(iface: *mut ID3DXFile, data: *const core::ffi::c_void, size: SIZE_T) -> HRESULT {
    let file: *mut d3dx9_file = impl_from_ID3DXFile(iface);
    let mut ret: HRESULT;

    ret = IDirectXFile_RegisterTemplates((*file).dxfile, data as *mut core::ffi::c_void, (size) as DWORD);
    if ret != (DXFILE_OK as HRESULT) {
        WARN!("Error registering templates, hr %#lx.\n", ret);
        return error_dxfile_to_d3dxfile(ret);
    }

    return S_OK;
}
unsafe extern "system" fn d3dx9_file_RegisterEnumTemplates(
    iface: *mut ID3DXFile,
    enum_object: *mut ID3DXFileEnumObject,
) -> HRESULT {
    FIXME!("iface %p, enum_object %p stub!\n", iface, enum_object);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn D3DXFileCreate(d3dxfile: *mut *mut ID3DXFile) -> HRESULT {
    TRACE!("d3dxfile %p.\n", d3dxfile);
    let mut object: *mut d3dx9_file;
    let mut ret: HRESULT;
    if d3dxfile.is_null() {
        return E_POINTER;
    }
    *d3dxfile = core::ptr::null_mut();
    object = calloc(1, core::mem::size_of::<d3dx9_file>() as usize) as *mut d3dx9_file;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    ret = DirectXFileCreate(core::ptr::addr_of_mut!((*object).dxfile));
    if ret != S_OK {
        free(object as *mut core::ffi::c_void);
        if ret == E_OUTOFMEMORY {
            return ret;
        }
        return E_FAIL;
    }
    (*object).ID3DXFile_iface.lpVtbl = &raw const d3dx9_file_vtbl as *const ID3DXFileVtbl;
    (*object).ref_ = 1;
    *d3dxfile = core::ptr::addr_of_mut!((*object).ID3DXFile_iface);
    return S_OK;
}

// COM vtable tables — generated from xfile.c by vtbl_gen.py
/// xfile.c:279 `static const ID3DXFileDataVtbl d3dx9_file_data_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_file_data_vtbl: ID3DXFileDataVtbl = ID3DXFileDataVtbl {
    QueryInterface: Some(d3dx9_file_data_QueryInterface),
    AddRef: Some(d3dx9_file_data_AddRef),
    Release: Some(d3dx9_file_data_Release),
    GetEnum: Some(d3dx9_file_data_GetEnum),
    GetName: Some(d3dx9_file_data_GetName),
    GetId: Some(d3dx9_file_data_GetId),
    Lock: Some(d3dx9_file_data_Lock),
    Unlock: Some(d3dx9_file_data_Unlock),
    GetType: Some(d3dx9_file_data_GetType),
    IsReference: Some(d3dx9_file_data_IsReference),
    GetChildren: Some(d3dx9_file_data_GetChildren),
    GetChild: Some(d3dx9_file_data_GetChild),
};

/// xfile.c:483 `static const ID3DXFileEnumObjectVtbl d3dx9_file_enum_object_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_file_enum_object_vtbl: ID3DXFileEnumObjectVtbl = ID3DXFileEnumObjectVtbl {
    QueryInterface: Some(d3dx9_file_enum_object_QueryInterface),
    AddRef: Some(d3dx9_file_enum_object_AddRef),
    Release: Some(d3dx9_file_enum_object_Release),
    GetFile: Some(d3dx9_file_enum_object_GetFile),
    GetChildren: Some(d3dx9_file_enum_object_GetChildren),
    GetChild: Some(d3dx9_file_enum_object_GetChild),
    GetDataObjectById: Some(d3dx9_file_enum_object_GetDataObjectById),
    GetDataObjectByName: Some(d3dx9_file_enum_object_GetDataObjectByName),
};

/// xfile.c:682 `static const ID3DXFileVtbl d3dx9_file_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3dx9_file_vtbl: ID3DXFileVtbl = ID3DXFileVtbl {
    QueryInterface: Some(d3dx9_file_QueryInterface),
    AddRef: Some(d3dx9_file_AddRef),
    Release: Some(d3dx9_file_Release),
    CreateEnumObject: Some(d3dx9_file_CreateEnumObject),
    CreateSaveObject: Some(d3dx9_file_CreateSaveObject),
    RegisterTemplates: Some(d3dx9_file_RegisterTemplates),
    RegisterEnumTemplates: Some(d3dx9_file_RegisterEnumTemplates),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright (C) 2012 Christian Costa
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  *
//  */
//
//
// #include "d3dx9_private.h"
// #include "d3dx9xof.h"
// #undef MAKE_DDHRESULT
// #include "dxfile.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// static HRESULT error_dxfile_to_d3dxfile(HRESULT error)
// {
//     switch (error)
//     {
//         case DXFILEERR_BADFILETYPE:
//             return D3DXFERR_BADFILETYPE;
//         case DXFILEERR_BADFILEVERSION:
//             return D3DXFERR_BADFILEVERSION;
//         case DXFILEERR_BADFILEFLOATSIZE:
//             return D3DXFERR_BADFILEFLOATSIZE;
//         case DXFILEERR_PARSEERROR:
//             return D3DXFERR_PARSEERROR;
//         case DXFILEERR_BADVALUE:
//             return D3DXFERR_BADVALUE;
//         default:
//             FIXME("Cannot map error %#lx.\n", error);
//             return E_FAIL;
//     }
// }
//
// struct d3dx9_file
// {
//     ID3DXFile ID3DXFile_iface;
//     LONG ref;
//     IDirectXFile *dxfile;
// };
//
// struct d3dx9_file_enum_object
// {
//     ID3DXFileEnumObject ID3DXFileEnumObject_iface;
//     LONG ref;
//     unsigned int child_count;
//     ID3DXFileData **children;
// };
//
// struct d3dx9_file_data
// {
//     ID3DXFileData ID3DXFileData_iface;
//     LONG ref;
//     BOOL reference;
//     IDirectXFileData *dxfile_data;
//     unsigned int child_count;
//     ID3DXFileData **children;
// };
//
// static inline struct d3dx9_file *impl_from_ID3DXFile(ID3DXFile *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_file, ID3DXFile_iface);
// }
//
// static inline struct d3dx9_file_enum_object *impl_from_ID3DXFileEnumObject(ID3DXFileEnumObject *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_file_enum_object, ID3DXFileEnumObject_iface);
// }
//
// static inline struct d3dx9_file_data *impl_from_ID3DXFileData(ID3DXFileData *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_file_data, ID3DXFileData_iface);
// }
//
// static HRESULT WINAPI d3dx9_file_data_QueryInterface(ID3DXFileData *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXFileData)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("Interface %s not found.\n", debugstr_guid(riid));
//
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_file_data_AddRef(ID3DXFileData *iface)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//     ULONG refcount = InterlockedIncrement(&file_data->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", file_data, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_file_data_Release(ID3DXFileData *iface)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//     ULONG refcount = InterlockedDecrement(&file_data->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", file_data, refcount);
//
//     if (!refcount)
//     {
//         ULONG i;
//
//         for (i = 0; i < file_data->child_count; ++i)
//         {
//             ID3DXFileData *child = file_data->children[i];
//             child->lpVtbl->Release(child);
//         }
//         free(file_data->children);
//         IDirectXFileData_Release(file_data->dxfile_data);
//         free(file_data);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_file_data_GetEnum(ID3DXFileData *iface, ID3DXFileEnumObject **enum_object)
// {
//     FIXME("iface %p, enum_object %p stub!\n", iface, enum_object);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_file_data_GetName(ID3DXFileData *iface, char *name, SIZE_T *size)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//     DWORD dxfile_size;
//     HRESULT ret;
//
//     TRACE("iface %p, name %p, size %p.\n", iface, name, size);
//
//     if (!size)
//         return D3DXFERR_BADVALUE;
//
//     dxfile_size = *size;
//
//     ret = IDirectXFileData_GetName(file_data->dxfile_data, name, &dxfile_size);
//     if (ret != DXFILE_OK)
//         return error_dxfile_to_d3dxfile(ret);
//
//     if (!dxfile_size)
//     {
//         /* Contrary to d3dxof, d3dx9_36 returns an empty string with a null byte when no name is available.
//          * If the input size is 0, it returns a length of 1 without touching the buffer */
//         dxfile_size = 1;
//         if (name && *size)
//             name[0] = 0;
//     }
//
//     *size = dxfile_size;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_data_GetId(ID3DXFileData *iface, GUID *guid)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//     HRESULT ret;
//
//     TRACE("iface %p, guid %p.\n", iface, guid);
//
//     if (!guid)
//         return E_POINTER;
//
//     ret = IDirectXFileData_GetId(file_data->dxfile_data, guid);
//     if (ret != DXFILE_OK)
//         return error_dxfile_to_d3dxfile(ret);
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_data_Lock(ID3DXFileData *iface, SIZE_T *size, const void **data)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//     DWORD dxfile_size;
//     HRESULT ret;
//
//     TRACE("iface %p, size %p, data %p.\n", iface, size, data);
//
//     if (!size || !data)
//         return E_POINTER;
//
//     ret = IDirectXFileData_GetData(file_data->dxfile_data, NULL, &dxfile_size, (void **)data);
//     if (ret != DXFILE_OK)
//         return error_dxfile_to_d3dxfile(ret);
//
//     *size = dxfile_size;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_data_Unlock(ID3DXFileData *iface)
// {
//     TRACE("iface %p.\n", iface);
//
//     /* Nothing to do */
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_data_GetType(ID3DXFileData *iface, GUID *guid)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//     const GUID *dxfile_guid;
//     HRESULT ret;
//
//     TRACE("iface %p, guid %p.\n", iface, guid);
//
//     ret = IDirectXFileData_GetType(file_data->dxfile_data, &dxfile_guid);
//     if (ret != DXFILE_OK)
//         return error_dxfile_to_d3dxfile(ret);
//
//     *guid = *dxfile_guid;
//
//     return S_OK;
// }
//
// static BOOL WINAPI d3dx9_file_data_IsReference(ID3DXFileData *iface)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return file_data->reference;
// }
//
// static HRESULT WINAPI d3dx9_file_data_GetChildren(ID3DXFileData *iface, SIZE_T *children)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//
//     TRACE("iface %p, children %p.\n", iface, children);
//
//     if (!children)
//         return E_POINTER;
//
//     *children = file_data->child_count;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_data_GetChild(ID3DXFileData *iface, SIZE_T id, ID3DXFileData **object)
// {
//     struct d3dx9_file_data *file_data = impl_from_ID3DXFileData(iface);
//
//     TRACE("iface %p, id %#Ix, object %p.\n", iface, id, object);
//
//     if (!object)
//         return E_POINTER;
//
//     *object = file_data->children[id];
//     (*object)->lpVtbl->AddRef(*object);
//
//     return S_OK;
// }
//
// static const ID3DXFileDataVtbl d3dx9_file_data_vtbl =
// {
//     d3dx9_file_data_QueryInterface,
//     d3dx9_file_data_AddRef,
//     d3dx9_file_data_Release,
//     d3dx9_file_data_GetEnum,
//     d3dx9_file_data_GetName,
//     d3dx9_file_data_GetId,
//     d3dx9_file_data_Lock,
//     d3dx9_file_data_Unlock,
//     d3dx9_file_data_GetType,
//     d3dx9_file_data_IsReference,
//     d3dx9_file_data_GetChildren,
//     d3dx9_file_data_GetChild,
// };
//
// static HRESULT d3dx9_file_data_create(IDirectXFileObject *dxfile_object, ID3DXFileData **ret_iface)
// {
//     struct d3dx9_file_data *object;
//     IDirectXFileObject *data_object;
//     unsigned int children_array_size = 0;
//     HRESULT ret;
//
//     TRACE("dxfile_object %p, ret_iface %p.\n", dxfile_object, ret_iface);
//
//     *ret_iface = NULL;
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     object->ID3DXFileData_iface.lpVtbl = &d3dx9_file_data_vtbl;
//     object->ref = 1;
//
//     ret = IDirectXFileObject_QueryInterface(dxfile_object, &IID_IDirectXFileData, (void **)&object->dxfile_data);
//     if (FAILED(ret))
//     {
//         IDirectXFileDataReference *reference;
//
//         ret = IDirectXFileObject_QueryInterface(dxfile_object, &IID_IDirectXFileDataReference, (void **)&reference);
//         if (SUCCEEDED(ret))
//         {
//             ret = IDirectXFileDataReference_Resolve(reference, &object->dxfile_data);
//             IUnknown_Release(reference);
//             if (FAILED(ret))
//             {
//                 free(object);
//                 return E_FAIL;
//             }
//             object->reference = TRUE;
//         }
//         else
//         {
//             FIXME("Don't know what to do with binary object\n");
//             free(object);
//             return E_FAIL;
//         }
//     }
//
//     while (SUCCEEDED(ret = IDirectXFileData_GetNextObject(object->dxfile_data, &data_object)))
//     {
//         if (object->child_count >= children_array_size)
//         {
//             ID3DXFileData **new_children;
//
//             children_array_size = object->children ? children_array_size * 2 : 4;
//             new_children = realloc(object->children, sizeof(*object->children) * children_array_size);
//             if (!new_children)
//             {
//                 ret = E_OUTOFMEMORY;
//                 break;
//             }
//             object->children = new_children;
//         }
//         ret = d3dx9_file_data_create(data_object, &object->children[object->child_count]);
//         IUnknown_Release(data_object);
//         if (FAILED(ret))
//             break;
//         ++object->child_count;
//     }
//     if (ret != DXFILEERR_NOMOREOBJECTS)
//     {
//         (&object->ID3DXFileData_iface)->lpVtbl->Release(&object->ID3DXFileData_iface);
//         return ret;
//     }
//     if (object->children)
//     {
//         ID3DXFileData **new_children;
//
//         new_children = realloc(object->children, sizeof(*object->children) * object->child_count);
//         if (new_children)
//             object->children = new_children;
//     }
//
//     TRACE("Found %u children.\n", object->child_count);
//
//     *ret_iface = &object->ID3DXFileData_iface;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_enum_object_QueryInterface(ID3DXFileEnumObject *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXFileEnumObject)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_file_enum_object_AddRef(ID3DXFileEnumObject *iface)
// {
//     struct d3dx9_file_enum_object *file_enum = impl_from_ID3DXFileEnumObject(iface);
//     ULONG refcount = InterlockedIncrement(&file_enum->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", file_enum, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_file_enum_object_Release(ID3DXFileEnumObject *iface)
// {
//     struct d3dx9_file_enum_object *file_enum = impl_from_ID3DXFileEnumObject(iface);
//     ULONG refcount = InterlockedDecrement(&file_enum->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", file_enum, refcount);
//
//     if (!refcount)
//     {
//         ULONG i;
//
//         for (i = 0; i < file_enum->child_count; ++i)
//         {
//             ID3DXFileData *child = file_enum->children[i];
//             child->lpVtbl->Release(child);
//         }
//         free(file_enum->children);
//         free(file_enum);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_file_enum_object_GetFile(ID3DXFileEnumObject *iface, ID3DXFile **file)
// {
//     FIXME("iface %p, file %p stub!\n", iface, file);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_file_enum_object_GetChildren(ID3DXFileEnumObject *iface, SIZE_T *children)
// {
//     struct d3dx9_file_enum_object *file_enum = impl_from_ID3DXFileEnumObject(iface);
//
//     TRACE("iface %p, children %p.\n", iface, children);
//
//     if (!children)
//         return E_POINTER;
//
//     *children = file_enum->child_count;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_enum_object_GetChild(ID3DXFileEnumObject *iface, SIZE_T id, ID3DXFileData **object)
// {
//     struct d3dx9_file_enum_object *file_enum = impl_from_ID3DXFileEnumObject(iface);
//
//     TRACE("iface %p, id %#Ix, object %p.\n", iface, id, object);
//
//     if (!object)
//         return E_POINTER;
//
//     *object = file_enum->children[id];
//     (*object)->lpVtbl->AddRef(*object);
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_enum_object_GetDataObjectById(ID3DXFileEnumObject *iface,
//         REFGUID guid, ID3DXFileData **object)
// {
//     FIXME("iface %p, guid %s, object %p stub!\n", iface, debugstr_guid(guid), object);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_file_enum_object_GetDataObjectByName(ID3DXFileEnumObject *iface,
//         const char *name, ID3DXFileData **object)
// {
//     FIXME("iface %p, name %s, object %p stub!\n", iface, debugstr_a(name), object);
//
//     return E_NOTIMPL;
// }
//
// static const ID3DXFileEnumObjectVtbl d3dx9_file_enum_object_vtbl =
// {
//     d3dx9_file_enum_object_QueryInterface,
//     d3dx9_file_enum_object_AddRef,
//     d3dx9_file_enum_object_Release,
//     d3dx9_file_enum_object_GetFile,
//     d3dx9_file_enum_object_GetChildren,
//     d3dx9_file_enum_object_GetChild,
//     d3dx9_file_enum_object_GetDataObjectById,
//     d3dx9_file_enum_object_GetDataObjectByName,
// };
//
// static HRESULT WINAPI d3dx9_file_QueryInterface(ID3DXFile *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3DXFile)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *out = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_file_AddRef(ID3DXFile *iface)
// {
//     struct d3dx9_file *file = impl_from_ID3DXFile(iface);
//     ULONG refcount = InterlockedIncrement(&file->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", file, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_file_Release(ID3DXFile *iface)
// {
//     struct d3dx9_file *file = impl_from_ID3DXFile(iface);
//     ULONG refcount = InterlockedDecrement(&file->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", file, refcount);
//
//     if (!refcount)
//     {
//         IDirectXFile_Release(file->dxfile);
//         free(file);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_file_CreateEnumObject(ID3DXFile *iface, const void *source,
//         D3DXF_FILELOADOPTIONS options, ID3DXFileEnumObject **enum_object)
// {
//     struct d3dx9_file *file = impl_from_ID3DXFile(iface);
//     struct d3dx9_file_enum_object *object;
//     IDirectXFileEnumObject *dxfile_enum_object;
//     void *dxfile_source;
//     DXFILELOADOPTIONS dxfile_options;
//     DXFILELOADRESOURCE dxfile_resource;
//     DXFILELOADMEMORY dxfile_memory;
//     IDirectXFileData *data_object;
//     unsigned children_array_size = 0;
//     HRESULT ret;
//
//     TRACE("iface %p, source %p, options %#lx, enum_object %p.\n", iface, source, options, enum_object);
//
//     if (!enum_object)
//         return E_POINTER;
//
//     *enum_object = NULL;
//
//     if (options == D3DXF_FILELOAD_FROMFILE)
//     {
//         dxfile_source = (void*)source;
//         dxfile_options = DXFILELOAD_FROMFILE;
//     }
//     else if (options == D3DXF_FILELOAD_FROMRESOURCE)
//     {
//         D3DXF_FILELOADRESOURCE *resource = (D3DXF_FILELOADRESOURCE*)source;
//
//         dxfile_resource.hModule = resource->hModule;
//         dxfile_resource.lpName = resource->lpName;
//         dxfile_resource.lpType = resource->lpType;
//         dxfile_source = &dxfile_resource;
//         dxfile_options = DXFILELOAD_FROMRESOURCE;
//     }
//     else if (options == D3DXF_FILELOAD_FROMMEMORY)
//     {
//         D3DXF_FILELOADMEMORY *memory = (D3DXF_FILELOADMEMORY*)source;
//
//         dxfile_memory.lpMemory = (void *)memory->lpMemory;
//         dxfile_memory.dSize = memory->dSize;
//         dxfile_source = &dxfile_memory;
//         dxfile_options = DXFILELOAD_FROMMEMORY;
//     }
//     else
//     {
//         FIXME("Source type %lu not handled yet.\n", options);
//         return E_NOTIMPL;
//     }
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     object->ID3DXFileEnumObject_iface.lpVtbl = &d3dx9_file_enum_object_vtbl;
//     object->ref = 1;
//
//     ret = IDirectXFile_CreateEnumObject(file->dxfile, dxfile_source, dxfile_options, &dxfile_enum_object);
//
//     if (ret != S_OK)
//     {
//         free(object);
//         return ret;
//     }
//
//     /* Fill enum object with top level data objects */
//     while (SUCCEEDED(ret = IDirectXFileEnumObject_GetNextDataObject(dxfile_enum_object, &data_object)))
//     {
//         if (object->child_count >= children_array_size)
//         {
//             ID3DXFileData **new_children;
//
//             children_array_size = object->children ? children_array_size * 2 : 4;
//             new_children = realloc(object->children, sizeof(*object->children) * children_array_size);
//             if (!new_children)
//             {
//                 ret = E_OUTOFMEMORY;
//                 break;
//             }
//             object->children = new_children;
//         }
//         ret = d3dx9_file_data_create((IDirectXFileObject*)data_object,
//                 &object->children[object->child_count]);
//         IUnknown_Release(data_object);
//         if (FAILED(ret))
//             break;
//         ++object->child_count;
//     }
//     if (object->children)
//     {
//         ID3DXFileData **new_children;
//
//         new_children = realloc(object->children, sizeof(*object->children) * object->child_count);
//         if (new_children)
//             object->children = new_children;
//     }
//
//     IDirectXFileEnumObject_Release(dxfile_enum_object);
//
//     if (ret != DXFILEERR_NOMOREOBJECTS)
//         WARN("Cannot get all top level data objects\n");
//
//     TRACE("Found %u children.\n", object->child_count);
//
//     *enum_object = &object->ID3DXFileEnumObject_iface;
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_CreateSaveObject(ID3DXFile *iface, const void *data,
//         D3DXF_FILESAVEOPTIONS options, D3DXF_FILEFORMAT format, ID3DXFileSaveObject **save_object)
// {
//     FIXME("iface %p, data %p, options %#lx, format %#lx, save_object %p stub!\n",
//             iface, data, options, format, save_object);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx9_file_RegisterTemplates(ID3DXFile *iface, const void *data, SIZE_T size)
// {
//     struct d3dx9_file *file = impl_from_ID3DXFile(iface);
//     HRESULT ret;
//
//     TRACE("iface %p, data %p, size %Iu.\n", iface, data, size);
//
//     ret = IDirectXFile_RegisterTemplates(file->dxfile, (void *)data, size);
//     if (ret != DXFILE_OK)
//     {
//         WARN("Error registering templates, hr %#lx.\n", ret);
//         return error_dxfile_to_d3dxfile(ret);
//     }
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx9_file_RegisterEnumTemplates(ID3DXFile *iface, ID3DXFileEnumObject *enum_object)
// {
//     FIXME("iface %p, enum_object %p stub!\n", iface, enum_object);
//
//     return E_NOTIMPL;
// }
//
// static const ID3DXFileVtbl d3dx9_file_vtbl =
// {
//     d3dx9_file_QueryInterface,
//     d3dx9_file_AddRef,
//     d3dx9_file_Release,
//     d3dx9_file_CreateEnumObject,
//     d3dx9_file_CreateSaveObject,
//     d3dx9_file_RegisterTemplates,
//     d3dx9_file_RegisterEnumTemplates,
// };
//
// HRESULT WINAPI D3DXFileCreate(ID3DXFile **d3dxfile)
// {
//     struct d3dx9_file *object;
//     HRESULT ret;
//
//     TRACE("d3dxfile %p.\n", d3dxfile);
//
//     if (!d3dxfile)
//         return E_POINTER;
//
//     *d3dxfile = NULL;
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     ret = DirectXFileCreate(&object->dxfile);
//     if (ret != S_OK)
//     {
//         free(object);
//         if (ret == E_OUTOFMEMORY)
//             return ret;
//         return E_FAIL;
//     }
//
//     object->ID3DXFile_iface.lpVtbl = &d3dx9_file_vtbl;
//     object->ref = 1;
//
//     *d3dxfile = &object->ID3DXFile_iface;
//
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
