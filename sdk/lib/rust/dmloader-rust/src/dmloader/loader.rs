// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B0A5BB9B18DE: [u16; 31] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0044,
    0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x004D, 0x0075, 0x0073, 0x0069, 0x0063,
    0x0000,
];
pub static RUSTCONV_WSTR_B30F48C3430E: [u16; 11] = [
    0x0047u16, 0x004D, 0x0046, 0x0069, 0x006C, 0x0065, 0x0050, 0x0061, 0x0074, 0x0068,
    0x0000,
];
pub static RUSTCONV_WSTR_C30FEFAF7BEF: [u16; 11] = [
    0x005Cu16, 0x003F, 0x003F, 0x005C, 0x0075, 0x006E, 0x0069, 0x0078, 0x0025, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];
pub static RUSTCONV_WSTR_EEA9338A99F3: [u16; 35] = [
    0x0043u16, 0x003A, 0x005C, 0x0077, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073,
    0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033, 0x0032, 0x005C,
    0x0064, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0073, 0x005C, 0x0067, 0x006D,
    0x002E, 0x0064, 0x006C, 0x0073, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_C01E0C5FD564: [u16; 34] = [
    0x002Fu16, 0x0075, 0x0073, 0x0072, 0x002F, 0x0073, 0x0068, 0x0061, 0x0072, 0x0065,
    0x002F, 0x0073, 0x006F, 0x0075, 0x006E, 0x0064, 0x0066, 0x006F, 0x006E, 0x0074,
    0x0073, 0x002F, 0x0064, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x002E,
    0x0073, 0x0066, 0x0032, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EEF847A522C9: [u16; 37] = [
    0x002Fu16, 0x0075, 0x0073, 0x0072, 0x002F, 0x0073, 0x0068, 0x0061, 0x0072, 0x0065,
    0x002F, 0x0073, 0x006F, 0x0075, 0x006E, 0x0064, 0x0073, 0x002F, 0x0073, 0x0066,
    0x0032, 0x002F, 0x0064, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x002D,
    0x0047, 0x004D, 0x002E, 0x0073, 0x0066, 0x0032, 0x0000,
];

static mut system_default_gm_paths: [*const WCHAR; 2] = unsafe {
    [
        RUSTCONV_C2R_WSTR_EEF847A522C9.as_ptr(),
        RUSTCONV_C2R_WSTR_C01E0C5FD564.as_ptr(),
    ]
};

static mut classes: [*const GUID; CLASSES_LEN] = unsafe {
    [
        &raw const GUID_DirectMusicAllTypes,
        &raw const CLSID_DirectMusicAudioPathConfig,
        &raw const CLSID_DirectMusicBand,
        &raw const CLSID_DirectMusicContainer,
        &raw const CLSID_DirectMusicCollection,
        &raw const CLSID_DirectMusicChordMap,
        &raw const CLSID_DirectMusicSegment,
        &raw const CLSID_DirectMusicScript,
        &raw const CLSID_DirectMusicSong,
        &raw const CLSID_DirectMusicStyle,
        &raw const CLSID_DirectMusicGraph,
        &raw const CLSID_DirectSoundWave,
    ]
};

// ARRAY_SIZE(classes): the C sizes `search_paths` by the table, so the table's own type is
// spelled with this constant and the two cannot drift. (It once said 7 against a 12-entry
// table: the final Release freed past search_paths, and Script/Song/Style/Graph/Wave search
// directories indexed out of it.)
pub const CLASSES_LEN: usize = 12;

#[repr(C)]
pub struct cache_entry {
    pub entry: list,
    pub Desc: DMUS_OBJECTDESC,
    pub pObject: *mut IDirectMusicObject,
}

#[repr(C)]
pub struct loader {
    pub IDirectMusicLoader8_iface: IDirectMusicLoader8,
    pub ref_: i32,
    pub search_paths: [*mut u16; CLASSES_LEN],
    pub cache_class: u32,
    pub cache: list,
}

unsafe extern "C" fn get_system_default_gm_path(path: *mut WCHAR, max_len: UINT) -> HRESULT {
    let mut i: UINT;
    i = 0;
    while i < ARRAY_SIZE!(system_default_gm_paths) as UINT {
        swprintf(
            path,
            (max_len) as _,
            RUSTCONV_WSTR_C30FEFAF7BEF.as_ptr(),
            system_default_gm_paths[i as usize],
        );
        if GetFileAttributesW(path as LPCWSTR) != INVALID_FILE_ATTRIBUTES {
            break;
        }
        i += 1;
    }

    if i < ARRAY_SIZE!(system_default_gm_paths) as UINT {
        WARN!(
            "Using system %s for the default collection\n",
            debugstr_w(path)
        );
        return S_OK;
    }

    ERR!("Unable to find system path, default collection will not be available\n");
    return DMUS_E_LOADER_FAILEDOPEN;
}

unsafe extern "C" fn impl_from_IDirectMusicLoader8(iface: *mut IDirectMusicLoader8) -> *mut loader {
    return (iface as *mut u8).sub(core::mem::offset_of!(loader, IDirectMusicLoader8_iface)) as *mut loader;
}

unsafe extern "C" fn index_from_class(class: *const CLSID) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    while (i as usize) < ARRAY_SIZE!(classes) as usize {
        if IsEqualGUID!(class, classes[i as usize]) != false {
            return i;
        }
        i += 1;
    }
    return -1;
}

unsafe extern "C" fn is_cache_enabled(This: *mut loader, class: *const GUID) -> BOOL {
    // Diverges from the C, which shifts by -1 for a class outside the table (undefined); such
    // a class is never cached.
    let index = index_from_class(class);
    if index < 0 {
        return FALSE as BOOL;
    }
    return (((*This).cache_class & 1 << index) != 0) as BOOL;
}

unsafe extern "C" fn get_search_path(This: *mut loader, class: *const GUID, path: *mut WCHAR) {
    let mut index: core::ffi::c_int = index_from_class(class);

    if index < 0 || (*This).search_paths[index as usize].is_null() {
        index = 0; /* Default to GUID_DirectMusicAllTypes */
    }

    if !(*This).search_paths[index as usize].is_null() {
        lstrcpynW(path, (*This).search_paths[index as usize], (MAX_PATH as i32));
    } else {
        *path.offset(0 as isize) = 0;
    }
}

unsafe extern "C" fn DMUSIC_CopyDescriptor(
    mut pDst: *mut DMUS_OBJECTDESC,
    mut pSrc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    if ((TRACE_ON!(__wine_dbch_dmloader)) != 0) {
        dump_DMUS_OBJECTDESC(pSrc);
    }

    /* copy field by field */
    if (*pSrc).dwValidData & DMUS_OBJ_CLASS != 0 {
        (*pDst).guidClass = (*pSrc).guidClass;
    }
    if (*pSrc).dwValidData & DMUS_OBJ_OBJECT != 0 {
        (*pDst).guidObject = (*pSrc).guidObject;
    }
    if (*pSrc).dwValidData & DMUS_OBJ_DATE != 0 {
        (*pDst).ftDate = (*pSrc).ftDate;
    }
    if (*pSrc).dwValidData & DMUS_OBJ_VERSION != 0 {
        (*pDst).vVersion = (*pSrc).vVersion;
    }
    if (*pSrc).dwValidData & DMUS_OBJ_NAME != 0 {
        lstrcpyW(
            core::ptr::addr_of_mut!((*pDst).wszName) as LPWSTR,
            core::ptr::addr_of!((*pSrc).wszName) as *mut WCHAR as LPCWSTR,
        );
    }
    if (*pSrc).dwValidData & DMUS_OBJ_CATEGORY != 0 {
        lstrcpyW(
            core::ptr::addr_of_mut!((*pDst).wszCategory) as LPWSTR,
            core::ptr::addr_of!((*pSrc).wszCategory) as *mut WCHAR as LPCWSTR,
        );
    }
    if (*pSrc).dwValidData & DMUS_OBJ_FILENAME != 0 {
        lstrcpyW(
            core::ptr::addr_of_mut!((*pDst).wszFileName) as LPWSTR,
            core::ptr::addr_of!((*pSrc).wszFileName) as *mut WCHAR as LPCWSTR,
        );
    }
    if (*pSrc).dwValidData & DMUS_OBJ_STREAM != 0 {
        IStream_Clone((*pSrc).pStream, core::ptr::addr_of_mut!((*pDst).pStream));
    }
    if (*pSrc).dwValidData & DMUS_OBJ_MEMORY != 0 {
        (*pDst).pbMemData = (*pSrc).pbMemData;
        (*pDst).llMemLength = (*pSrc).llMemLength;
    }
    /* set flags */
    (*pDst).dwValidData |= (*pSrc).dwValidData;
    return S_OK;
}

unsafe extern "system" fn loader_QueryInterface(iface: *mut IDirectMusicLoader8, riid: REFIID, ppobj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut loader = impl_from_IDirectMusicLoader8(iface);

    // Diverges from the C, which writes through a NULL ppobj.
    if ppobj.is_null() {
        return E_POINTER;
    }

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicLoader)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectMusicLoader8)) != 0
    {
        IDirectMusicLoader_AddRef((iface).cast());
        *ppobj = This as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(": not found\n");
    return E_NOINTERFACE;
}

unsafe extern "system" fn loader_AddRef(iface: *mut IDirectMusicLoader8) -> ULONG {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    return ref_0;
}

unsafe extern "system" fn loader_Release(iface: *mut IDirectMusicLoader8) -> ULONG {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;

    WINE_TRACE!("(%p)->(): new ref = %lu\n", iface, ref_0);

    if ref_0 == 0 {
        let mut i: ::core::ffi::c_uint;
        IDirectMusicLoader8_ClearCache(iface, core::ptr::addr_of!(GUID_DirectMusicAllTypes));
        i = 0 as ::core::ffi::c_uint;
        while (i as usize) < ARRAY_SIZE!(classes) as usize {
            free((*This).search_paths[i as usize] as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "C" fn find_cache_object(
    This: *mut loader,
    desc: *mut DMUS_OBJECTDESC,
) -> *mut cache_entry {
    let mut existing: *mut cache_entry = core::ptr::null_mut();

    if (*desc).dwValidData & DMUS_OBJ_OBJECT != 0 {
        existing = ((*This).cache.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        while core::ptr::addr_of_mut!((*existing).entry) != core::ptr::addr_of_mut!((*This).cache) {
            if (*existing).Desc.dwValidData & DMUS_OBJ_OBJECT != 0
                && IsEqualGUID!(
                    core::ptr::addr_of_mut!((*desc).guidObject),
                    core::ptr::addr_of_mut!((*existing).Desc.guidObject),
                ) != false
            {
                TRACE!("Found by DMUS_OBJ_OBJECT\n");
                return existing;
            }
            existing = ((*existing).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        }
    }

    if (*desc).dwValidData & DMUS_OBJ_STREAM != 0 {
        FIXME!("Finding DMUS_OBJ_STREAM cached objects currently not supported.\n");
    }

    if (*desc).dwValidData & DMUS_OBJ_MEMORY != 0 {
        existing = ((*This).cache.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        while core::ptr::addr_of_mut!((*existing).entry) != core::ptr::addr_of_mut!((*This).cache) {
            if (*existing).Desc.dwValidData & DMUS_OBJ_MEMORY != 0
                && (*desc).llMemLength == (*existing).Desc.llMemLength
                // Diverges from the C, which memcmp's a NULL pbMemData against an entry's data.
                && ((*desc).pbMemData == (*existing).Desc.pbMemData
                    || !(*desc).pbMemData.is_null()
                        && !(*existing).Desc.pbMemData.is_null()
                        && memcmp(
                        (*desc).pbMemData as *const core::ffi::c_void,
                        (*existing).Desc.pbMemData as *const core::ffi::c_void,
                        (*desc).llMemLength as usize,
                    ) == 0)
            {
                TRACE!(
                    "Found by DMUS_OBJ_MEMORY (%d)\n",
                    ((*desc).pbMemData == (*existing).Desc.pbMemData) as i32
                );
                return existing;
            }
            existing = ((*existing).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        }
    }

    if ((*desc).dwValidData & (DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH))
        == (DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH)
    {
        existing = ((*This).cache.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        while core::ptr::addr_of_mut!((*existing).entry) != core::ptr::addr_of_mut!((*This).cache) {
            if ((*existing).Desc.dwValidData & (DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH))
                == (DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH)
                && wcsncmp(
                    core::ptr::addr_of_mut!((*desc).wszFileName) as *mut WCHAR,
                    core::ptr::addr_of_mut!((*existing).Desc.wszFileName) as *mut WCHAR,
                    DMUS_MAX_FILENAME as usize,
                ) == 0
            {
                TRACE!("Found by DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH\n");
                return existing;
            }
            existing = ((*existing).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        }
    }

    if ((*desc).dwValidData & (DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY))
        == (DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY)
    {
        existing = ((*This).cache.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        while core::ptr::addr_of_mut!((*existing).entry) != core::ptr::addr_of_mut!((*This).cache) {
            if ((*existing).Desc.dwValidData & (DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY))
                == (DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY)
                && wcsncmp(
                    core::ptr::addr_of_mut!((*desc).wszName) as *mut WCHAR,
                    core::ptr::addr_of_mut!((*existing).Desc.wszName) as *mut WCHAR,
                    DMUS_MAX_NAME as usize,
                ) == 0
                && wcsncmp(
                    core::ptr::addr_of_mut!((*desc).wszCategory) as *mut WCHAR,
                    core::ptr::addr_of_mut!((*existing).Desc.wszCategory) as *mut WCHAR,
                    DMUS_MAX_CATEGORY as usize,
                ) == 0
            {
                TRACE!("Found by DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY\n");
                return existing;
            }
            existing = ((*existing).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        }
    }

    if ((*desc).dwValidData & DMUS_OBJ_NAME) == DMUS_OBJ_NAME {
        existing = ((*This).cache.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        while core::ptr::addr_of_mut!((*existing).entry) != core::ptr::addr_of_mut!((*This).cache) {
            if ((*existing).Desc.dwValidData & DMUS_OBJ_NAME) == DMUS_OBJ_NAME
                && wcsncmp(
                    core::ptr::addr_of_mut!((*desc).wszName) as *mut WCHAR,
                    core::ptr::addr_of_mut!((*existing).Desc.wszName) as *mut WCHAR,
                    DMUS_MAX_NAME as usize,
                ) == 0
            {
                TRACE!("Found by DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY\n");
                return existing;
            }
            existing = ((*existing).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        }
    }

    if ((*desc).dwValidData & DMUS_OBJ_FILENAME) == DMUS_OBJ_FILENAME {
        existing = ((*This).cache.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        while core::ptr::addr_of_mut!((*existing).entry) != core::ptr::addr_of_mut!((*This).cache) {
            if ((*existing).Desc.dwValidData & DMUS_OBJ_FILENAME) == DMUS_OBJ_FILENAME
                && wcsncmp(
                    core::ptr::addr_of_mut!((*desc).wszFileName) as *mut WCHAR,
                    core::ptr::addr_of_mut!((*existing).Desc.wszFileName) as *mut WCHAR,
                    DMUS_MAX_FILENAME as usize,
                ) == 0
            {
                TRACE!("Found by DMUS_OBJ_FILENAME\n");
                return existing;
            }
            existing = ((*existing).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
        }
    }

    return core::ptr::null_mut();
}

unsafe extern "system" fn loader_GetObject(
    iface: *mut IDirectMusicLoader8,
    pDesc: *mut DMUS_OBJECTDESC,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let source_flags: DWORD = DMUS_OBJ_STREAM | DMUS_OBJ_FILENAME | DMUS_OBJ_URL;
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut result: HRESULT = S_OK;
    let mut ret: HRESULT = S_OK; /* used at the end of function, to determine whether everything went OK */
    let mut pExistingEntry: *mut cache_entry = core::ptr::null_mut();
    let mut pObjectEntry: *mut cache_entry = core::ptr::null_mut();
    let mut pStream: LPSTREAM = core::ptr::null_mut();
    let mut pPersistStream: *mut IPersistStream = core::ptr::null_mut();
    let mut pObject: LPDIRECTMUSICOBJECT = core::ptr::null_mut();
    let mut GotDesc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut bCache: BOOL = 0;
    let mut loader_stream: *mut IStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which dereferences a NULL pDesc or ppv.
    if pDesc.is_null() || ppv.is_null() {
        return E_POINTER;
    }

    if ((TRACE_ON!(__wine_dbch_dmloader)) != 0) {
        dump_DMUS_OBJECTDESC(pDesc);
    }

    /* sometimes it happens that guidClass is missing... which is a BadThingTM */
    if ((*pDesc).dwValidData & DMUS_OBJ_CLASS) == 0 {
        ERR!(": guidClass not valid but needed\n");
        *ppv = core::ptr::null_mut();
        return DMUS_E_LOADER_NOCLASSID;
    }

    /* Iterate through the list of objects we know about; these are either loaded
     * (GetObject, LoadObjectFromFile) or set via SetObject; */
    pExistingEntry = find_cache_object(This, pDesc);
    if !pExistingEntry.is_null() {
        if ((*pExistingEntry).Desc.dwValidData & DMUS_OBJ_LOADED) != 0 {
            return IDirectMusicObject_QueryInterface((*pExistingEntry).pObject, riid, ppv);
        }

        pObjectEntry = pExistingEntry;
    }

    /* basically, if we found alias, we use its descriptor to load...
       else we use info we were given */
    if !pObjectEntry.is_null() {
        /* I think in certain cases it can happen that entry's descriptor lacks info about
           where to load from (e.g.: if we loaded from stream and then released object
           from cache; then only its CLSID, GUID and perhaps name are left); so just
           overwrite whatever info the entry has (since it ought to be 100% correct) */
        DMUSIC_CopyDescriptor(pDesc, &raw mut (*pObjectEntry).Desc);
        /*pDesc = &pObjectEntry->Desc; */ /* FIXME: is this OK? */
    } else {
    }

    if ((*pDesc).dwValidData & DMUS_OBJ_URL) != 0
    {
        /* loading from URLs is not supported */
        return DMUS_E_LOADER_FORMATNOTSUPPORTED;
    }
    else if ((*pDesc).dwValidData & DMUS_OBJ_FILENAME) != 0
    {
        let mut file_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

        if ((*pDesc).dwValidData & DMUS_OBJ_FULLPATH) != 0 {
            lstrcpyW(
                &raw mut file_name as LPWSTR,
                &raw mut (*pDesc).wszFileName as *mut WCHAR as LPCWSTR,
            );
        }
        else
        {
            let mut p: *mut WCHAR = core::ptr::null_mut();
            get_search_path(This, &raw mut (*pDesc).guidClass, &raw mut file_name as *mut WCHAR);
            p = (&raw mut file_name as *mut WCHAR)
                .offset(lstrlenW(&raw mut file_name as *mut WCHAR as LPCWSTR) as isize);
            if p > (&raw mut file_name as *mut WCHAR)
                && *p.offset(-(1 as isize)) as i32 != '\\' as i32
            {
                let fresh19 = p;
                p = p.offset(1);
                *fresh19 = '\\' as i32 as WCHAR;
            }
            lstrcpyW(
                p as LPWSTR,
                &raw mut (*pDesc).wszFileName as *mut WCHAR as LPCWSTR,
            );
        }

        /* TRACE: loading from file */
        TRACE!(": loading from file (%s)\n", debugstr_w(&raw mut file_name as *mut WCHAR));
        hr = file_stream_create(&raw mut file_name as *mut WCHAR, &raw mut pStream);
        if hr < 0 {
            return hr;
        }
    }
    else if ((*pDesc).dwValidData & DMUS_OBJ_MEMORY) != 0 {
        /* load object from resource */
        /* create stream and associate it with given resource */
        result = DMUSIC_CreateDirectMusicLoaderResourceStream(&raw mut pStream as *mut LPVOID);
        if result < 0 {
            ERR!(": could not create resource stream\n");
            return result;
        }
        result = IDirectMusicLoaderResourceStream_Attach(
            pStream,
            (*pDesc).pbMemData,
            (*pDesc).llMemLength,
            0,
        );
        if result < 0
        {
            ERR!(": could not attach stream to resource\n");
            IStream_Release(pStream);
            return result;
        }
    }
    else if ((*pDesc).dwValidData & DMUS_OBJ_STREAM) != 0
    {
        pStream = (*pDesc).pStream as LPSTREAM;
        IStream_AddRef(pStream);
    }
    else
    {
        /* unknown/unsupported way of loading */
        return DMUS_E_LOADER_NOFILENAME;
    }

    hr = loader_stream_create(iface as *mut IDirectMusicLoader, pStream, &raw mut loader_stream);
    if hr < 0 {
        return hr;
    }
    IStream_Release(pStream);
    pStream = loader_stream as LPSTREAM;

    /* create object */
    result = CoCreateInstance(
        &raw mut (*pDesc).guidClass,
        core::ptr::null_mut::<IUnknown>(),
        CLSCTX_INPROC_SERVER as DWORD,
        &raw const IID_IDirectMusicObject,
        &raw mut pObject as *mut LPVOID,
    );
    if result < 0 {
        IStream_Release(pStream);
        ERR!(": could not create object\n");
        return result;
    }
    /* acquire PersistStream interface */
    result = IDirectMusicObject_QueryInterface(
        pObject,
        &raw const IID_IPersistStream,
        &raw mut pPersistStream as *mut *mut core::ffi::c_void,
    );
    if result < 0 {
        IStream_Release(pStream);
        IDirectMusicObject_Release(pObject);
        ERR!("failed to Query\n");
        return result;
    }
    /* load */
    result = IPersistStream_Load(pPersistStream, pStream);
    if result != S_OK {
        IStream_Release(pStream);
        IPersistStream_Release(pPersistStream);
        IDirectMusicObject_Release(pObject);
        WARN!(": failed to (completely) load object (%#lx)\n", result);
        return result;
    }
    /* get descriptor */
    DM_STRUCT_INIT!(&raw mut GotDesc);
    result = IDirectMusicObject_GetDescriptor(pObject, &raw mut GotDesc);
    /* set filename (if we loaded via filename) */
    if ((*pDesc).dwValidData & DMUS_OBJ_FILENAME) != 0 {
        GotDesc.dwValidData |= ((*pDesc).dwValidData & (DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH));
        lstrcpyW(
            &raw mut GotDesc.wszFileName as LPWSTR,
            &raw mut (*pDesc).wszFileName as *mut WCHAR as LPCWSTR,
        );
    }
    if result < 0 {
        IStream_Release(pStream);
        IPersistStream_Release(pPersistStream);
        IDirectMusicObject_Release(pObject);
        ERR!(": failed to get descriptor\n");
        return result;
    }
    /* release all loading related stuff */
    IStream_Release(pStream);
    IPersistStream_Release(pPersistStream);

    /* add object to cache/overwrite existing info (if cache is enabled) */
    bCache = is_cache_enabled(This, &raw mut (*pDesc).guidClass);
    if bCache == 0 {
        TRACE!(": caching disabled\n");
    }
    else if ((*pDesc).dwValidData & source_flags) == DMUS_OBJ_STREAM
    {
        /* Skipping cache for DMUS_OBJ_STREAM object */
        bCache = FALSE as BOOL;
    }
    else
    {
        if pObjectEntry.is_null()
        {
            pObjectEntry = calloc(
                1 as size_t,
                core::mem::size_of::<cache_entry>() as size_t,
            ) as *mut cache_entry;
            DM_STRUCT_INIT!(&raw mut (*pObjectEntry).Desc);
            DMUSIC_CopyDescriptor(&raw mut (*pObjectEntry).Desc, &raw mut GotDesc);
            (*pObjectEntry).pObject = pObject as *mut IDirectMusicObject;
            list_add_head(&raw mut (*This).cache, &raw mut (*pObjectEntry).entry);
        }
        else
        {
            DMUSIC_CopyDescriptor(&raw mut (*pObjectEntry).Desc, &raw mut GotDesc);
            (*pObjectEntry).pObject = pObject as *mut IDirectMusicObject;
        }
        TRACE!(": filled in cache entry\n");
    }

    result = IDirectMusicObject_QueryInterface(pObject, riid, ppv);
    if bCache == 0 {
        IDirectMusicObject_Release(pObject); /* since loader's reference is not needed */
    }
    /* if there was trouble with loading, and if no other error occurred,
       we should return DMUS_S_PARTIALLOAD; else, error is returned */
    if result == S_OK {
        return ret;
    } else {
        return result;
    }
}

unsafe extern "system" fn loader_SetObject(iface: *mut IDirectMusicLoader8, pDesc: *mut DMUS_OBJECTDESC) -> HRESULT {
    let mut This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut pStream: LPSTREAM = core::ptr::null_mut();
    let mut pObject: LPDIRECTMUSICOBJECT = core::ptr::null_mut();
    let mut Desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut pObjectEntry: *mut cache_entry = core::ptr::null_mut();
    let mut pNewEntry: *mut cache_entry = core::ptr::null_mut();
    let mut loader_stream: *mut IStream = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which dereferences a NULL pDesc.
    if pDesc.is_null() {
        return E_POINTER;
    }

    if ((TRACE_ON!(__wine_dbch_dmloader)) != 0) {
        dump_DMUS_OBJECTDESC(pDesc);
    }

    if ((*pDesc).dwValidData & DMUS_OBJ_FILENAME) != 0 {
        let mut file_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

        if ((*pDesc).dwValidData & DMUS_OBJ_FULLPATH) != 0 {
            lstrcpyW(
                &raw mut file_name as *mut WCHAR,
                &raw mut (*pDesc).wszFileName as *mut WCHAR,
            );
        } else {
            let mut p: *mut WCHAR = core::ptr::null_mut();
            get_search_path(This, &raw mut (*pDesc).guidClass, &raw mut file_name as *mut WCHAR);
            p = (&raw mut file_name as *mut WCHAR)
                .offset(lstrlenW(&raw mut file_name as *mut WCHAR as LPCWSTR) as isize);
            if p > (&raw mut file_name as *mut WCHAR)
                && *p.offset(-(1 as isize)) != '\\' as WCHAR
            {
                let fresh = p;
                p = p.offset(1);
                *fresh = '\\' as WCHAR;
            }
            lstrcpyW(
                p as LPWSTR,
                &raw mut (*pDesc).wszFileName as *mut WCHAR as LPCWSTR,
            );
        }

        if wcsicmp(&raw mut file_name as *mut WCHAR, RUSTCONV_WSTR_EEA9338A99F3.as_ptr()) == 0
            && GetFileAttributesW(&raw mut file_name as *mut WCHAR as LPCWSTR) == INVALID_FILE_ATTRIBUTES
        {
            hr = get_system_default_gm_path(
                &raw mut file_name as *mut WCHAR,
                ARRAY_SIZE!(file_name) as UINT,
            );
            if (hr) < 0 {
                return hr;
            }
        }

        hr = file_stream_create(&raw mut file_name as *mut WCHAR, &raw mut pStream);
        if (hr) < 0 {
            return hr;
        }
    } else if ((*pDesc).dwValidData & DMUS_OBJ_STREAM) != 0 {
        pStream = (*pDesc).pStream as LPSTREAM;
        IStream_AddRef(pStream);
    } else if ((*pDesc).dwValidData & DMUS_OBJ_MEMORY) != 0 {
        /* create stream */
        hr = DMUSIC_CreateDirectMusicLoaderResourceStream(&raw mut pStream as *mut LPVOID);
        if (hr) < 0 {
            ERR!(": could not create resource stream\n");
            return DMUS_E_LOADER_FAILEDOPEN;
        }
        /* attach stream */
        hr = IDirectMusicLoaderResourceStream_Attach(
            pStream,
            (*pDesc).pbMemData,
            (*pDesc).llMemLength,
            0,
        );
        if (hr) < 0 {
            ERR!(": could not attach stream to resource\n");
            IStream_Release(pStream);
            return DMUS_E_LOADER_FAILEDOPEN;
        }
    } else {
        ERR!(": no way to get additional info\n");
        return DMUS_E_LOADER_FAILEDOPEN;
    }

    hr = loader_stream_create(iface as *mut IDirectMusicLoader, pStream, &raw mut loader_stream);
    if (hr) < 0 {
        return hr;
    }
    IStream_Release(pStream);
    pStream = loader_stream as LPSTREAM;

    /* create object */
    hr = CoCreateInstance(
        &raw mut (*pDesc).guidClass,
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &raw const IID_IDirectMusicObject,
        &raw mut pObject as *mut LPVOID,
    );
    if (hr) < 0 {
        IStream_Release(pStream);
        ERR!(
            "Object creation of %s failed %#lx\n",
            debugstr_guid(&raw mut (*pDesc).guidClass),
            hr
        );
        return DMUS_E_LOADER_FAILEDOPEN;
    }

    DM_STRUCT_INIT!(&raw mut Desc);
    if (IDirectMusicObject_ParseDescriptor(pObject, pStream, &raw mut Desc)) < 0 {
        IStream_Release(pStream);
        IDirectMusicObject_Release(pObject);
        ERR!(": couldn't parse descriptor\n");
        return DMUS_E_LOADER_FORMATNOTSUPPORTED;
    }

    /* copy elements from parsed descriptor into input descriptor; this sets new info, overwriting if necessary,
       but leaves info that's provided by input and not available from stream */
    DMUSIC_CopyDescriptor(pDesc, &raw mut Desc);

    /* release everything */
    IDirectMusicObject_Release(pObject);
    IStream_Release(pStream);

    /* sometimes it happens that twisted programs call SetObject for same object twice...
       in such cases, native loader returns S_OK and does nothing... a sound plan */
    pObjectEntry = ((*This).cache.next as *mut u8)
        .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
    while &raw mut (*pObjectEntry).entry != &raw mut (*This).cache {
        if memcmp(
            &raw mut (*pObjectEntry).Desc as *const core::ffi::c_void,
            pDesc as *const core::ffi::c_void,
            core::mem::size_of::<DMUS_OBJECTDESC>() as size_t,
        ) == 0
        {
            return S_OK;
        }
        pObjectEntry = ((*pObjectEntry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize)) as *mut cache_entry;
    }

    /* add new entry */
    if ((TRACE_ON!(__wine_dbch_dmloader)) != 0) {
        dump_DMUS_OBJECTDESC(pDesc);
    }
    pNewEntry = calloc(
        1 as size_t,
        core::mem::size_of::<cache_entry>() as size_t,
    ) as *mut cache_entry;
    /* use this function instead of pure memcpy due to streams (memcpy just copies pointer),
       which is basically used further by app that called SetDescriptor... better safety than exception */
    DMUSIC_CopyDescriptor(&raw mut (*pNewEntry).Desc, pDesc);
    list_add_head(&raw mut (*This).cache, &raw mut (*pNewEntry).entry);

    return S_OK;
}

unsafe extern "system" fn loader_SetSearchDirectory(
    iface: *mut IDirectMusicLoader8,
    class: *const GUID,
    path: *mut WCHAR,
    clear: BOOL,
) -> HRESULT {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let index: i32 = index_from_class(class);
    let mut attr: DWORD = 0;

    TRACE!("(%p, %s, %s, %d)\n", This, debugstr_dmguid(class), debugstr_w(path), clear);

    if path.is_null() {
        return E_POINTER;
    }

    if *path.offset(0 as isize) != 0 {
        attr = GetFileAttributesW(path as LPCWSTR);
        if attr == INVALID_FILE_ATTRIBUTES || (attr & (FILE_ATTRIBUTE_DIRECTORY as DWORD)) == 0 {
            return DMUS_E_LOADER_BADPATH;
        }
    }

    if clear != 0 {
        FIXME!("clear flag ignored\n");
    }

    /* Ignore invalid GUIDs */
    if index < 0 as i32 {
        return S_OK;
    }

    if (*This).search_paths[index as usize].is_null() {
        (*This).search_paths[index as usize] =
            // Diverges from the C, which allocated MAX_PATH BYTES and copied up to MAX_PATH
            // WCHARs into it.
            calloc(MAX_PATH as usize, core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    } else if wcsncmp(
        (*This).search_paths[index as usize],
        path,
        MAX_PATH as usize,
    ) == 0
    {
        return S_FALSE;
    }

    lstrcpynW(
        (*This).search_paths[index as usize],
        path as LPCWSTR,
        (MAX_PATH as i32),
    );

    return S_OK;
}
unsafe extern "system" fn loader_ScanDirectory(iface: *mut IDirectMusicLoader8, rguidClass: *const GUID, pwzFileExtension: *mut WCHAR, pwzScanFileName: *mut WCHAR) -> HRESULT {
    let mut This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut FileData: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut hSearch: HANDLE = core::ptr::null_mut();
    let mut wszSearchString: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut result: HRESULT = 0;

    // Diverges from the C, which compares a NULL class GUID.
    if rguidClass.is_null() {
        return E_POINTER;
    }

    if index_from_class(rguidClass) <= 0 {
        ERR!(": rguidClass invalid CLSID\n");
        return REGDB_E_CLASSNOTREG;
    }

    if pwzFileExtension.is_null() {
        return S_FALSE;
    }

    /* get search path for given class */
    get_search_path(This, rguidClass, wszSearchString.as_mut_ptr());

    p = wszSearchString
        .as_mut_ptr()
        .offset(lstrlenW(wszSearchString.as_mut_ptr() as LPCWSTR) as isize);
    if p > wszSearchString.as_mut_ptr() && *p.offset(-(1 as isize)) != '\\' as WCHAR {
        let fresh_sep = p;
        p = p.offset(1);
        *fresh_sep = '\\' as WCHAR;
    }
    let fresh_star = p;
    p = p.offset(1);
    *fresh_star = '*' as WCHAR; /* any file */
    if lstrcmpW(pwzFileExtension as LPCWSTR, RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr()) != 0 {
        let fresh_dot = p;
        p = p.offset(1);
        *fresh_dot = '.' as WCHAR; /* if we have actual extension, put a dot */
    }
    lstrcpyW(p as LPWSTR, pwzFileExtension as LPCWSTR);

    hSearch = FindFirstFileW(wszSearchString.as_mut_ptr() as LPCWSTR, core::ptr::addr_of_mut!(FileData));
    if hSearch == INVALID_HANDLE_VALUE {
        return S_FALSE;
    }

    loop {
        let mut Desc: DMUS_OBJECTDESC = core::mem::zeroed();
        DM_STRUCT_INIT!(core::ptr::addr_of_mut!(Desc));
        Desc.dwValidData = (DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_DATE) as DWORD;
        Desc.guidClass = *rguidClass;
        lstrcpyW(core::ptr::addr_of_mut!(Desc.wszFileName) as LPWSTR, core::ptr::addr_of!(FileData.cFileName) as *const WCHAR as LPCWSTR);
        FileTimeToLocalFileTime(core::ptr::addr_of_mut!(FileData.ftCreationTime), core::ptr::addr_of_mut!(Desc.ftDate));
        IDirectMusicLoader8_SetObject(iface, core::ptr::addr_of_mut!(Desc));

        if FindNextFileW(hSearch, core::ptr::addr_of_mut!(FileData)) == 0 {
            if GetLastError() == ERROR_NO_MORE_FILES {
                result = S_OK;
            } else {
                ERR!(": could not get next file\n");
                result = E_FAIL;
            }
            FindClose(hSearch);
            return result;
        }

        if !((1) != 0) {
            break;
        }
    }
    return result;
}

unsafe extern "system" fn loader_CacheObject(
    iface: *mut IDirectMusicLoader8,
    object: *mut IDirectMusicObject,
) -> HRESULT {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut entry: *mut cache_entry;

    WINE_TRACE!("(%p, %p)\n", This, object);

    // Diverges from the C, which calls GetDescriptor on a NULL object.
    if object.is_null() {
        return E_POINTER;
    }

    DM_STRUCT_INIT!(&raw mut desc);
    IDirectMusicObject_GetDescriptor(object, &raw mut desc);

    /* Iterate through the list and check if we have an alias (without object), corresponding
        to the descriptor of the input object */
    entry = find_cache_object(This, &raw mut desc);
    if !entry.is_null() {
        if ((*entry).Desc.dwValidData & DMUS_OBJ_LOADED != 0) && !(*entry).pObject.is_null() {
            WINE_TRACE!("Object already loaded.\n");
            return S_FALSE;
        }

        (*entry).Desc.dwValidData |= DMUS_OBJ_LOADED;
        (*entry).pObject = object;
        IDirectMusicObject_AddRef((*entry).pObject);
        return S_OK;
    }

    return DMUS_E_LOADER_OBJECTNOTFOUND;
}

unsafe extern "system" fn loader_ReleaseObject(iface: *mut IDirectMusicLoader8, object: *mut IDirectMusicObject) -> HRESULT {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut desc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut entry: *mut cache_entry;

    if object.is_null() {
        return E_POINTER;
    }

    DM_STRUCT_INIT!(&raw mut desc);
    IDirectMusicObject_GetDescriptor(object, &raw mut desc);

    entry = find_cache_object(This, &raw mut desc);
    if !entry.is_null() {
        dump_DMUS_OBJECTDESC(&raw mut (*entry).Desc);

        if !(*entry).pObject.is_null() && ((*entry).Desc.dwValidData & DMUS_OBJ_LOADED) != 0 {
            IDirectMusicObject_Release((*entry).pObject);
            (*entry).pObject = core::ptr::null_mut();
            (*entry).Desc.dwValidData &= !DMUS_OBJ_LOADED;
            return S_OK;
        }
    }

    return S_FALSE;
}

unsafe extern "system" fn loader_ClearCache(
    iface: *mut IDirectMusicLoader8,
    class: *const GUID,
) -> HRESULT {
    let mut This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut obj: *mut cache_entry;
    let mut obj2: *mut cache_entry;

    obj = ((*This).cache.next as *mut u8)
        .sub(core::mem::offset_of!(cache_entry, entry)) as *mut cache_entry;
    obj2 = ((*obj).entry.next as *mut u8)
        .sub(core::mem::offset_of!(cache_entry, entry)) as *mut cache_entry;
    while core::ptr::addr_of_mut!((*obj).entry) != core::ptr::addr_of_mut!((*This).cache) {
        if (IsEqualGUID!(class, &raw const GUID_DirectMusicAllTypes) != false
            || IsEqualGUID!(class, core::ptr::addr_of!((*obj).Desc.guidClass)) != false)
            && ((*obj).Desc.dwValidData & DMUS_OBJ_LOADED) != 0
        {
            /* basically, wrap to ReleaseObject for each object found */
            IDirectMusicLoader8_ReleaseObject(iface, (*obj).pObject);
            list_remove(core::ptr::addr_of_mut!((*obj).entry));
            free(obj as *mut core::ffi::c_void);
        }
        obj = obj2;
        obj2 = ((*obj).entry.next as *mut u8)
            .sub(core::mem::offset_of!(cache_entry, entry)) as *mut cache_entry;
    }

    return S_OK;
}

unsafe extern "system" fn loader_EnableCache(iface: *mut IDirectMusicLoader8, class: REFGUID, enable: BOOL) -> HRESULT {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let current: BOOL;

    current = is_cache_enabled(This, class);

    if IsEqualGUID!(class, core::ptr::addr_of!(GUID_DirectMusicAllTypes)) != false {
        (*This).cache_class = if enable != 0 {
            (!(0 as core::ffi::c_uint))
        } else {
            0 as core::ffi::c_uint
        };
    } else {
        let idx: core::ffi::c_int = index_from_class(class);
        if idx == -(1 as core::ffi::c_int) {
            return S_FALSE;
        }
        if enable != 0 {
            (*This).cache_class |= (1 as core::ffi::c_uint) << idx;
        } else {
            (*This).cache_class &= !((1 as core::ffi::c_uint) << idx);
        }
    }

    if enable == 0 {
        IDirectMusicLoader8_ClearCache(iface, class);
    }

    if current == enable {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "system" fn loader_EnumObject(
    iface: *mut IDirectMusicLoader8,
    rguidClass: *const GUID,
    dwIndex: DWORD,
    pDesc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut dwCount: DWORD = 0;
    let mut pObjectEntry: *mut cache_entry = core::ptr::null_mut();

    WINE_TRACE!("(%p, %s, %ld, %p)\n", This, debugstr_dmguid(rguidClass), dwIndex, pDesc);

    // Diverges from the C, which initializes a NULL pDesc.
    if pDesc.is_null() {
        return E_POINTER;
    }

    DM_STRUCT_INIT!(pDesc);

    pObjectEntry = ((*This).cache.next as *mut u8)
        .offset(-(core::mem::offset_of!(cache_entry, entry) as isize))
        as *mut cache_entry;
    while core::ptr::addr_of_mut!((*pObjectEntry).entry) != core::ptr::addr_of_mut!((*This).cache) {
        if IsEqualGUID!(rguidClass, core::ptr::addr_of!(GUID_DirectMusicAllTypes)) != false
            || IsEqualGUID!(rguidClass, core::ptr::addr_of!((*pObjectEntry).Desc.guidClass)) != false
        {
            if dwCount == dwIndex {
                *pDesc = (*pObjectEntry).Desc;
                /* we aren't supposed to reveal this info */
                (*pDesc).dwValidData &= !(DMUS_OBJ_MEMORY | DMUS_OBJ_STREAM);
                (*pDesc).pbMemData = core::ptr::null_mut();
                (*pDesc).llMemLength = 0;
                (*pDesc).pStream = core::ptr::null_mut();
                return S_OK;
            }
            dwCount = dwCount.wrapping_add(1);
        }
        pObjectEntry = ((*pObjectEntry).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_entry, entry) as isize))
            as *mut cache_entry;
    }

    WINE_TRACE!(": not found\n");

    S_FALSE
}
unsafe extern "system" fn loader_CollectGarbage(iface: *mut IDirectMusicLoader8) {
    // FIXME("(%p)->(): stub\n", iface);
}

unsafe extern "system" fn loader_ReleaseObjectByUnknown(iface: *mut IDirectMusicLoader8, pObject: *mut IUnknown) -> HRESULT {
	let mut This: *mut loader = impl_from_IDirectMusicLoader8(iface);
	let mut result: HRESULT;
	let mut pObjectInterface: LPDIRECTMUSICOBJECT = core::ptr::null_mut();

	TRACE!("(%p, %p)\n", This, pObject);

	if IsBadReadPtr(pObject as *const core::ffi::c_void, core::mem::size_of::<IUnknown>() as UINT_PTR) != 0 {
		ERR!(": pObject bad write pointer\n");
		return E_POINTER;
	}
	/* we simply get IDirectMusicObject interface */
	result = IUnknown_QueryInterface(pObject, core::ptr::addr_of!(IID_IDirectMusicObject), core::ptr::addr_of_mut!(pObjectInterface) as *mut LPVOID);
	if result < 0 {
		return result;
	}
	/* and release it in old-fashioned way */
	result = IDirectMusicLoader8_ReleaseObject(iface, pObjectInterface);
	IDirectMusicObject_Release(pObjectInterface);

	return result;
}

unsafe extern "system" fn loader_LoadObjectFromFile(
    iface: *mut IDirectMusicLoader8,
    rguidClassID: *const GUID,
    iidInterfaceID: *const IID,
    pwzFilePath: *mut WCHAR,
    ppObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut loader = impl_from_IDirectMusicLoader8(iface);
    let mut ObjDesc: DMUS_OBJECTDESC = core::mem::zeroed();
    let mut wszLoaderSearchPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    WINE_TRACE!("(%p, %s, %s, %s, %p): wrapping to loader_GetObject\n", This, debugstr_dmguid(rguidClassID), debugstr_dmguid(iidInterfaceID as *const GUID), debugstr_w(pwzFilePath), ppObject);

    DM_STRUCT_INIT!(&raw mut ObjDesc);
    ObjDesc.dwValidData = (DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH | DMUS_OBJ_CLASS) as DWORD;
    ObjDesc.guidClass = *rguidClassID;

    get_search_path(
        This,
        rguidClassID,
        &raw mut wszLoaderSearchPath as *mut WCHAR,
    );

    if SearchPathW(
        ::core::ptr::null::<WCHAR>(),
        pwzFilePath as LPCWSTR,
        ::core::ptr::null::<WCHAR>(),
        ARRAY_SIZE!(ObjDesc.wszFileName) as DWORD,
        &raw mut ObjDesc.wszFileName as LPWSTR,
        ::core::ptr::null_mut::<LPWSTR>(),
    ) == 0
        && SearchPathW(
            &raw mut wszLoaderSearchPath as *mut WCHAR as LPCWSTR,
            pwzFilePath as LPCWSTR,
            ::core::ptr::null::<WCHAR>(),
            ARRAY_SIZE!(ObjDesc.wszFileName) as DWORD,
            &raw mut ObjDesc.wszFileName as LPWSTR,
            ::core::ptr::null_mut::<LPWSTR>(),
        ) == 0
    {
        WINE_TRACE!(": cannot find file\n");
        return DMUS_E_LOADER_FAILEDOPEN as HRESULT;
    }

    WINE_TRACE!(": full file path = %s\n", debugstr_w(&raw mut ObjDesc.wszFileName as *mut WCHAR));

    return IDirectMusicLoader_GetObject!(
        iface,
        &raw mut ObjDesc,
        iidInterfaceID,
        ppObject as *mut LPVOID,
    );
}

unsafe extern "C" fn get_default_gm_path(path: *mut WCHAR, max_len: DWORD) -> HRESULT {
    let mut ret: DWORD = 0;
    let mut hkey: HKEY = core::ptr::null_mut();

    ret = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        RUSTCONV_WSTR_B0A5BB9B18DE.as_ptr(),
        0,
        KEY_READ,
        core::ptr::addr_of_mut!(hkey),
    ) as DWORD;
    if ret == 0 {
        let mut type_: DWORD = 0;
        let mut size: DWORD = max_len.wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD);
        ret = RegQueryValueExW(
            hkey,
            RUSTCONV_WSTR_B30F48C3430E.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            path as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) as DWORD;
        RegCloseKey(hkey);

        if ret == 0 && GetFileAttributesW(path as LPCWSTR) != INVALID_FILE_ATTRIBUTES {
            return S_OK;
        }
    }

    if ret == 0 {
        WARN!(
            "Failed to find %s, using system fallbacks\n",
            debugstr_w(path as LPCWSTR)
        );
    } else {
        WARN!("Failed to open GMFilePath registry key, using system fallbacks\n");
    }

    return get_system_default_gm_path(path, max_len as UINT);
}
#[no_mangle]
pub unsafe extern "C" fn create_dmloader(lpcGUID: *const IID, ppobj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut loader = ::core::ptr::null_mut::<loader>();
    let mut Desc: DMUS_OBJECTDESC = ::core::mem::zeroed();
    let mut hr: HRESULT = 0;

    // Diverges from the C, which writes through a NULL ppobj.
    if ppobj.is_null() {
        return E_POINTER;
    }
    *ppobj = ::core::ptr::null_mut();
    obj = calloc(1, ::core::mem::size_of::<loader>() as size_t) as *mut loader;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicLoader8_iface.lpVtbl = ::core::ptr::addr_of!(loader_vtbl) as *const IDirectMusicLoader8Vtbl;
    (*obj).ref_ = 1 as LONG;
    list_init(::core::ptr::addr_of_mut!((*obj).cache));
    /* Caching is enabled by default for all classes */
    (*obj).cache_class = !(0) as ::core::ffi::c_uint;

    /* set default DLS collection (via SetObject... so that loading via DMUS_OBJ_OBJECT is possible) */
    DM_STRUCT_INIT!(::core::ptr::addr_of_mut!(Desc));
    Desc.dwValidData = (DMUS_OBJ_CLASS | DMUS_OBJ_FILENAME | DMUS_OBJ_FULLPATH | DMUS_OBJ_OBJECT) as DWORD;
    Desc.guidClass = CLSID_DirectMusicCollection;
    Desc.guidObject = GUID_DefaultGMCollection;
    hr = get_default_gm_path(
        ::core::ptr::addr_of_mut!(Desc.wszFileName) as *mut WCHAR,
        ARRAY_SIZE!(Desc.wszFileName) as DWORD,
    );
    if hr >= 0 {
        hr = IDirectMusicLoader_SetObject(
            (::core::ptr::addr_of_mut!((*obj).IDirectMusicLoader8_iface)).cast(),
            ::core::ptr::addr_of_mut!(Desc),
        );
    }
    if hr < 0 {
        WARN!("Failed to load the default collection, hr %#lx\n", hr);
    }

    hr = IDirectMusicLoader_QueryInterface(
        (::core::ptr::addr_of_mut!((*obj).IDirectMusicLoader8_iface)).cast(),
        lpcGUID,
        ppobj,
    );
    IDirectMusicLoader_Release((::core::ptr::addr_of_mut!((*obj).IDirectMusicLoader8_iface)).cast());
    return hr;
}

// COM vtable tables — generated from loader.c by vtbl_gen.py
/// loader.c:870 `static const IDirectMusicLoader8Vtbl loader_vtbl`  (slot order: rust:types_amd64.rs)
pub static loader_vtbl: IDirectMusicLoader8Vtbl = IDirectMusicLoader8Vtbl {
    QueryInterface: Some(loader_QueryInterface),
    AddRef: Some(loader_AddRef),
    Release: Some(loader_Release),
    _GetObject: Some(loader_GetObject),
    SetObject: Some(loader_SetObject),
    SetSearchDirectory: Some(loader_SetSearchDirectory),
    ScanDirectory: Some(loader_ScanDirectory),
    CacheObject: Some(loader_CacheObject),
    ReleaseObject: Some(loader_ReleaseObject),
    ClearCache: Some(loader_ClearCache),
    EnableCache: Some(loader_EnableCache),
    EnumObject: Some(loader_EnumObject),
    CollectGarbage: Some(loader_CollectGarbage),
    ReleaseObjectByUnknown: Some(loader_ReleaseObjectByUnknown),
    LoadObjectFromFile: Some(loader_LoadObjectFromFile),
};
