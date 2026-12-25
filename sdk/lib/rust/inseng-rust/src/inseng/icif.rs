use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const DEFAULT_INSTALLER_DESC: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"Active Setup Installation\0")
};

#[allow(non_camel_case_types)]
pub static DBCH_DEFAULT: &[u8] = b"inseng\0";

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct cifgroup {
    pub ICifGroup_iface: ICifGroup,
    pub entry: list,
    pub parent: *mut ICifFile,
    pub id: *mut i8,
    pub description: *mut i8,
    pub priority: DWORD,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct ciffenum_components {
    pub IEnumCifComponents_iface: IEnumCifComponents,
    pub ref_: LONG,
    pub file: *mut ICifFile,
    pub start: *mut list,
    pub position: *mut list,
    pub group_id: *mut i8,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct ciffenum_groups {
    pub IEnumCifGroups_iface: IEnumCifGroups,
    pub ref_: LONG,
    pub file: *mut ICifFile,
    pub start: *mut list,
    pub position: *mut list,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct url_info {
    pub entry: list,
    pub index: INT,
    pub url: *mut i8,
    pub flags: DWORD,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct dependency_info {
    pub entry: list,
    pub id: *mut i8,
    pub type_: *mut i8,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct cifcomponent {
    pub ICifComponent_iface: ICifComponent,
    pub entry: list,
    pub parent: *mut ICifFile,
    pub id: *mut i8,
    pub guid: *mut i8,
    pub description: *mut i8,
    pub details: *mut i8,
    pub group: *mut i8,
    pub version: DWORD,
    pub build: DWORD,
    pub patchid: *mut i8,
    pub locale: *mut i8,
    pub key_uninstall: *mut i8,
    pub size_win: DWORD,
    pub size_app: DWORD,
    pub size_download: DWORD,
    pub size_extracted: DWORD,
    pub key_success: *mut i8,
    pub key_progress: *mut i8,
    pub key_cancel: *mut i8,
    pub as_aware: DWORD,
    pub reboot: DWORD,
    pub admin: DWORD,
    pub visibleui: DWORD,
    pub priority: DWORD,
    pub platform: DWORD,
    pub dependencies: list,
    pub urls: list,
    /* in memory state */
    pub queue_state: DWORD,
    pub current_priority: DWORD,
    pub size_actual_download: DWORD,
    pub downloaded: BOOL,
    pub installed: BOOL,
}

#[repr(C)]
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct ciffile {
    pub ICifFile_iface: ICifFile,
    pub ref_: LONG,
    pub components: list,
    pub groups: list,
    pub name: *mut i8,
}



unsafe extern "C" fn impl_from_ICiffile(iface: *mut ICifFile) -> *mut ciffile {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ciffile, ICifFile_iface)) as *mut ciffile;
}

unsafe extern "C" fn impl_from_ICifComponent(iface: *mut ICifComponent) -> *mut cifcomponent {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(cifcomponent, ICifComponent_iface)) as *mut cifcomponent;
}

unsafe extern "C" fn impl_from_ICifGroup(mut iface: *mut ICifGroup) -> *mut cifgroup {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(cifgroup, ICifGroup_iface)) as *mut cifgroup;
}

unsafe extern "C" fn impl_from_IEnumCifComponents(
    iface: *mut IEnumCifComponents,
) -> *mut ciffenum_components {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(ciffenum_components, IEnumCifComponents_iface),
    ) as *mut ciffenum_components;
}

unsafe extern "C" fn impl_from_IEnumCifGroups(iface: *mut IEnumCifGroups) -> *mut ciffenum_groups {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(ciffenum_groups, IEnumCifGroups_iface)) as *mut ciffenum_groups;
}

unsafe extern "C" fn copy_substring_null(
    mut dest: *mut core::ffi::c_char,
    mut max_len: core::ffi::c_int,
    mut src: *mut core::ffi::c_char,
) -> HRESULT {
    if src.is_null() {
        return E_FAIL;
    }
    if max_len <= 0 {
        return S_OK;
    }
    if dest.is_null() {
        return E_FAIL;
    }
    while *src as core::ffi::c_int != 0 && {
        let fresh15 = max_len;
        max_len = max_len - 1;
        fresh15 > 1
    } {
        let fresh16 = src;
        src = src.offset(1);
        let fresh17 = dest;
        dest = dest.offset(1);
        *fresh17 = *fresh16;
    }
    *dest = 0 as core::ffi::c_char;
    return S_OK;
}

unsafe extern "C" fn url_entry_free(url: *mut url_info) {
    heap_free((*url).url as *mut ::core::ffi::c_void);
    heap_free(url as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn dependency_entry_free(dependency: *mut dependency_info) {
    heap_free((*dependency).id as *mut core::ffi::c_void);
    heap_free(dependency as *mut core::ffi::c_void);
}

unsafe extern "C" fn component_free(comp: *mut cifcomponent) {
    let mut dependency: *mut dependency_info;
    let mut dependency_next: *mut dependency_info;
    let mut url: *mut url_info;
    let mut url_next: *mut url_info;
    heap_free((*comp).id as *mut core::ffi::c_void);
    heap_free((*comp).guid as *mut core::ffi::c_void);
    heap_free((*comp).description as *mut core::ffi::c_void);
    heap_free((*comp).details as *mut core::ffi::c_void);
    heap_free((*comp).group as *mut core::ffi::c_void);
    heap_free((*comp).patchid as *mut core::ffi::c_void);
    heap_free((*comp).locale as *mut core::ffi::c_void);
    heap_free((*comp).key_uninstall as *mut core::ffi::c_void);
    heap_free((*comp).key_success as *mut core::ffi::c_void);
    heap_free((*comp).key_progress as *mut core::ffi::c_void);
    heap_free((*comp).key_cancel as *mut core::ffi::c_void);
    dependency = ((*comp).dependencies.next as *mut u8)
        .offset(-(core::mem::offset_of!(dependency_info, entry) as isize))
        as *mut dependency_info;
    dependency_next = ((*dependency).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(dependency_info, entry) as isize))
        as *mut dependency_info;
    while core::ptr::addr_of_mut!((*dependency).entry)
        != core::ptr::addr_of_mut!((*comp).dependencies)
    {
        list_remove(core::ptr::addr_of_mut!((*dependency).entry));
        dependency_entry_free(dependency);
        dependency = dependency_next;
        dependency_next = ((*dependency).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(dependency_info, entry) as isize))
            as *mut dependency_info;
    }
    url = ((*comp).urls.next as *mut u8)
        .offset(-(core::mem::offset_of!(url_info, entry) as isize))
        as *mut url_info;
    url_next = ((*url).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(url_info, entry) as isize))
        as *mut url_info;
    while core::ptr::addr_of_mut!((*url).entry) != core::ptr::addr_of_mut!((*comp).urls) {
        list_remove(core::ptr::addr_of_mut!((*url).entry));
        url_entry_free(url);
        url = url_next;
        url_next = ((*url).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(url_info, entry) as isize))
            as *mut url_info;
    }
    heap_free(comp as *mut core::ffi::c_void);
}

unsafe extern "C" fn group_free(group: *mut cifgroup) {
    heap_free((*group).id as *mut core::ffi::c_void);
    heap_free((*group).description as *mut core::ffi::c_void);
    heap_free(group as *mut core::ffi::c_void);
}

unsafe extern "system" fn group_GetID(iface: *mut ICifGroup, id: *mut core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifgroup = impl_from_ICifGroup(iface);

    return copy_substring_null(id, size as i32, (*This).id);
}

unsafe extern "system" fn group_GetDescription(mut iface: *mut ICifGroup, mut desc: *mut core::ffi::c_char, mut size: DWORD) -> HRESULT {
    let mut This: *mut cifgroup = impl_from_ICifGroup(iface);
    WINE_TRACE!("(%p)->(%p, %u)\n", This, desc, size);
    return copy_substring_null(desc, size as core::ffi::c_int, (*This).description);
}

unsafe extern "system" fn group_GetPriority(iface: *mut ICifGroup) -> DWORD {
    let mut This: *mut cifgroup = impl_from_ICifGroup(iface);

    // C source has a blank line here; the TRACE("(%p)\n", iface) present in the anchor is not in the C source, so it is omitted.

    return (*This).priority;
}

unsafe extern "system" fn group_EnumComponents(iface: *mut ICifGroup, enum_components: *mut *mut IEnumCifComponents, filter: DWORD, pv: LPVOID) -> HRESULT {
    let mut This: *mut cifgroup = impl_from_ICifGroup(iface);
    let mut file: *mut ciffile = core::ptr::null_mut();

    TRACE!("(%p)->(%p, %u, %p)\n", This, enum_components, filter, pv);

    if filter != 0 {
        FIXME!("filter (%x) not supported\n", filter);
    }
    if !pv.is_null() {
        FIXME!("how to handle pv (%p)?\n", pv);
    }

    file = impl_from_ICiffile((*This).parent);
    return enum_components_create((*This).parent, core::ptr::addr_of_mut!((*file).components), (*This).id, enum_components);
}

unsafe extern "system" fn group_GetCurrentPriority(iface: *mut ICifGroup) -> DWORD {
    let This: *mut cifgroup = impl_from_ICifGroup(iface);

    let _ = This;

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn component_set_actual_download_size(iface: *mut ICifComponent, size: DWORD) {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    (*This).size_actual_download = size;
}
#[no_mangle]
pub unsafe extern "C" fn component_set_downloaded(iface: *mut ICifComponent, value: BOOL) {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    (*This).downloaded = value;
}
#[no_mangle]
pub unsafe extern "C" fn component_set_installed(iface: *mut ICifComponent, value: BOOL) {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    (*This).installed = value;
}
#[no_mangle]
pub unsafe extern "C" fn component_get_id(iface: *mut ICifComponent) -> *mut ::core::ffi::c_char {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return (*This).id;
}

unsafe extern "system" fn component_GetID(
    iface: *mut ICifComponent,
    id: *mut core::ffi::c_char,
    size: DWORD,
) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    WINE_TRACE!("(%p)->(%p, %u)\n", This, id, size);
    return copy_substring_null(id, size as core::ffi::c_int, (*This).id);
}

unsafe extern "system" fn component_GetGUID(iface: *mut ICifComponent, guid: *mut core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return copy_substring_null(guid, size as i32, (*This).guid);
}

unsafe extern "system" fn component_GetDescription(iface: *mut ICifComponent, desc: *mut i8, size: DWORD) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return copy_substring_null(desc, size as i32, (*This).description);
}

unsafe extern "system" fn component_GetDetails(iface: *mut ICifComponent, details: *mut ::core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    return copy_substring_null(details, size as i32, (*This).details);
}

unsafe extern "system" fn component_GetUrl(
    iface: *mut ICifComponent,
    index: UINT,
    url: *mut ::core::ffi::c_char,
    size: DWORD,
    flags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    let mut entry: *mut url_info = ::core::ptr::null_mut::<url_info>();
    WINE_TRACE!("(%p)->(%u, %p, %u, %p)\n", This, index, url, size, flags);
    if flags.is_null() {
        return E_FAIL;
    }
    entry = ((*This).urls.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(url_info, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut url_info;
    while &raw mut (*entry).entry != &raw mut (*This).urls {
        if (*entry).index as UINT != index {
            entry = ((*entry).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(url_info, entry) as ::core::ffi::c_ulonglong
                    as isize),
            ) as *mut url_info;
        } else {
            *flags = (*entry).flags;
            return copy_substring_null(url, size as ::core::ffi::c_int, (*entry).url);
        }
    }
    return E_FAIL;
}
unsafe extern "system" fn component_GetFileExtractList(iface: *mut ICifComponent, index: UINT, list: *mut core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    TRACE!("(%p)->(%u, %p, %u): stub\n", This, index, list, size);

    return E_NOTIMPL;
}

unsafe extern "system" fn component_GetUrlCheckRange(iface: *mut ICifComponent, index: UINT, min: *mut DWORD, max: *mut DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    let _ = (This, index, min, max);

    return E_NOTIMPL;
}

unsafe extern "system" fn component_GetCommand(iface: *mut ICifComponent, index: UINT, cmd: *mut i8, cmd_size: DWORD, switches: *mut i8, switch_size: DWORD, type_: *mut DWORD) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn component_GetVersion(iface: *mut ICifComponent, version: *mut DWORD, build: *mut DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    if version.is_null() || build.is_null() {
        return E_FAIL;
    }

    *version = (*This).version;
    *build = (*This).build;

    return S_OK;
}

unsafe extern "system" fn component_GetLocale(iface: *mut ICifComponent, locale: *mut core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    return copy_substring_null(locale, size as core::ffi::c_int, (*This).locale);
}

unsafe extern "system" fn component_GetUninstallKey(
    iface: *mut ICifComponent,
    key: *mut ::core::ffi::c_char,
    size: DWORD,
) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    WINE_TRACE!("(%p)->(%p, %u)\n", This, key, size);
    return copy_substring_null(key, size as ::core::ffi::c_int, (*This).key_uninstall);
}

unsafe extern "system" fn component_GetInstalledSize(iface: *mut ICifComponent, win: *mut DWORD, app: *mut DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    if win.is_null() || app.is_null() {
        return E_FAIL;
    }

    *win = (*This).size_win;
    *app = (*This).size_app;

    return S_OK;
}

unsafe extern "system" fn component_GetDownloadSize(iface: *mut ICifComponent) -> DWORD {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    TRACE!("(%p)\n", This);
    return (*This).size_download;
}
unsafe extern "system" fn component_GetExtractSize(iface: *mut ICifComponent) -> DWORD {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return (*This).size_extracted;
}

unsafe extern "system" fn component_GetSuccessKey(iface: *mut ICifComponent, key: *mut i8, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    TRACE!("(%p)->(%p, %u)\n", This, key, size);

    return copy_substring_null(key, size as i32, (*This).key_success);
}
unsafe extern "system" fn component_GetProgressKeys(iface: *mut ICifComponent, progress: *mut ::core::ffi::c_char, progress_size: DWORD, cancel: *mut ::core::ffi::c_char, cancel_size: DWORD) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);
    let mut hr: HRESULT;

    hr = copy_substring_null(progress, progress_size as ::core::ffi::c_int, (*This).key_progress);
    if hr != S_OK {
        return hr;
    }

    if cancel_size > 0 && !cancel.is_null() {
        *cancel = 0;
    }

    return S_OK;
}

unsafe extern "system" fn component_IsActiveSetupAware(iface: *mut ICifComponent) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return if (*This).as_aware != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn component_IsRebootRequired(iface: *mut ICifComponent) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return if (*This).reboot != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn component_RequiresAdminRights(iface: *mut ICifComponent) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return if (*This).admin != 0 { S_OK } else { S_FALSE };
}
unsafe extern "system" fn component_GetPriority(mut iface: *mut ICifComponent) -> DWORD {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    WINE_TRACE!("(%p)\n", This);
    return (*This).priority;
}

unsafe extern "system" fn component_GetDependency(
    iface: *mut ICifComponent,
    index: UINT,
    id: *mut ::core::ffi::c_char,
    id_size: DWORD,
    type_0: *mut ::core::ffi::c_char,
    ver: *mut DWORD,
    build: *mut DWORD,
) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    let mut entry: *mut dependency_info = core::ptr::null_mut::<dependency_info>();
    let mut dependency: *mut ICifComponent = core::ptr::null_mut::<ICifComponent>();
    let mut pos: ::core::ffi::c_int = 0;

    TRACE!(
        "(%p)->(%u, %p, %u, %p, %p, %p)\n",
        This,
        index,
        id,
        id_size,
        type_0,
        ver,
        build
    );

    if id.is_null() || ver.is_null() || build.is_null() {
        return E_FAIL;
    }

    entry = ((*This).dependencies.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(dependency_info, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut dependency_info;
    while &raw mut (*entry).entry != &raw mut (*This).dependencies {
        let fresh19 = pos;
        pos = pos + 1;
        if (fresh19 as UINT) < index {
            entry = ((*entry).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(dependency_info, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut dependency_info;
            continue;
        }

        if ICifFile_FindComponent((*This).parent, (*entry).id, &raw mut dependency)
            == S_OK
        {
            ICifComponent_GetVersion(dependency, ver, build);
        } else {
            *ver = (-(1 as ::core::ffi::c_int)) as DWORD;
            *build = (-(1 as ::core::ffi::c_int)) as DWORD;
        }

        if !(*entry).type_.is_null() {
            *type_0 = *(*entry).type_;
        } else {
            *type_0 = 'I' as i32 as ::core::ffi::c_char;
        }

        return copy_substring_null(id, id_size as ::core::ffi::c_int, (*entry).id);
    }

    return E_FAIL;
}
unsafe extern "system" fn component_GetPlatform(iface: *mut ICifComponent) -> DWORD {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return (*This).platform;
}

unsafe extern "system" fn component_GetMode(
    mut iface: *mut ICifComponent,
    mut index: UINT,
    mut mode: *mut ::core::ffi::c_char,
    mut size: DWORD,
) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    WINE_FIXME!("(%p)->(%u, %p, %u): stub\n", This, index, mode, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn component_GetGroup(iface: *mut ICifComponent, id: *mut ::core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return copy_substring_null(id, size as ::core::ffi::c_int, (*This).group);
}

unsafe extern "system" fn component_IsUIVisible(iface: *mut ICifComponent) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return if (*This).visibleui != 0 { S_OK } else { S_FALSE };
}
unsafe extern "system" fn component_GetPatchID(iface: *mut ICifComponent, id: *mut ::core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return copy_substring_null(id, size as i32, (*This).patchid);
}

unsafe extern "system" fn component_GetDetVersion(iface: *mut ICifComponent, dll: *mut core::ffi::c_char, dll_size: DWORD, entry: *mut core::ffi::c_char, entry_size: DWORD) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    FIXME!("(%p)->(%p, %u, %p, %u): stub\n", This, dll, dll_size, entry, entry_size);

    return E_NOTIMPL;
}

unsafe extern "system" fn component_GetTreatAsOneComponents(iface: *mut ICifComponent, index: UINT, id: *mut core::ffi::c_char, size: DWORD) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    FIXME!("(%p)->(%u, %p, %u): stub\n", This, index, id, size);

    return E_NOTIMPL;
}

unsafe extern "system" fn component_GetCustomData(iface: *mut ICifComponent, key: *mut c_char, data: *mut c_char, size: DWORD) -> HRESULT {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);
    let _ = (This, key, data, size);

    return E_NOTIMPL;
}
unsafe extern "system" fn component_IsComponentInstalled(iface: *mut ICifComponent) -> DWORD {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return (*This).installed as DWORD;
}

unsafe extern "system" fn component_IsComponentDownloaded(iface: *mut ICifComponent) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    TRACE!("(%p)\n", This);

    return if (*This).downloaded != 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn component_IsThisVersionInstalled(
    iface: *mut ICifComponent,
    version: DWORD,
    build: DWORD,
    ret_version: *mut DWORD,
    ret_build: *mut DWORD,
) -> DWORD {
    let This: *mut cifcomponent = impl_from_ICifComponent(iface);
    WINE_FIXME!("(%p)->(%u, %u, %p, %p): stub\n", This, version, build, ret_version, ret_build);
    return 0;
}
unsafe extern "system" fn component_GetInstallQueueState(iface: *mut ICifComponent) -> DWORD {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    return (*This).queue_state;
}

unsafe extern "system" fn component_SetInstallQueueState(iface: *mut ICifComponent, state: DWORD) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    (*This).queue_state = state;
    return S_OK;
}

unsafe extern "system" fn component_GetActualDownloadSize(iface: *mut ICifComponent) -> DWORD {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    TRACE!("(%p)\n", This);
    return (*This).size_download;
}
unsafe extern "system" fn component_GetCurrentPriority(iface: *mut ICifComponent) -> DWORD {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);

    TRACE!("(%p)\n", This);

    return (*This).current_priority;
}
unsafe extern "system" fn component_SetCurrentPriority(
    iface: *mut ICifComponent,
    priority: DWORD,
) -> HRESULT {
    let mut This: *mut cifcomponent = impl_from_ICifComponent(iface);
    WINE_TRACE!("(%p)->(%u)\n", This, priority);
    (*This).current_priority = priority;
    return S_OK;
}

unsafe extern "system" fn enum_components_QueryInterface(iface: *mut IEnumCifComponents, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ciffenum_components = impl_from_IEnumCifComponents(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumCifComponents_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn enum_components_AddRef(iface: *mut IEnumCifComponents) -> ULONG {
    let This: *mut ciffenum_components = impl_from_IEnumCifComponents(iface);
    let ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_));

    return ref_0 as ULONG;
}

unsafe extern "system" fn enum_components_Release(iface: *mut IEnumCifComponents) -> ULONG {
    let This: *mut ciffenum_components = impl_from_IEnumCifComponents(iface);
    let mut ref_0: LONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    if ref_0 == 0 {
        ICifFile_Release((*This).file);
        heap_free(This as *mut core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn enum_components_Next(iface: *mut IEnumCifComponents, component: *mut *mut ICifComponent) -> HRESULT {
    let mut This: *mut ciffenum_components = impl_from_IEnumCifComponents(iface);
    let mut comp: *mut cifcomponent;

    if component.is_null() {
        return E_FAIL;
    }

    if (*This).position.is_null() {
        *component = core::ptr::null_mut();
        return E_FAIL;
    }

    loop {
        (*This).position = list_next((*This).start, (*This).position);
        if (*This).position.is_null() {
            *component = core::ptr::null_mut();
            return E_FAIL;
        }

        comp = CONTAINING_RECORD!((*This).position, cifcomponent, entry);

        if !((*This).group_id != core::ptr::null_mut()
            && ((*comp).group.is_null() || strcmp((*This).group_id, (*comp).group) != 0))
        {
            break;
        }
    }

    *component = core::ptr::addr_of_mut!((*comp).ICifComponent_iface) as *mut ICifComponent;
    return S_OK;
}

unsafe extern "system" fn enum_components_Reset(iface: *mut IEnumCifComponents) -> HRESULT {
    let mut This: *mut ciffenum_components = impl_from_IEnumCifComponents(iface);
    TRACE!("(%p)\n", This);

    (*This).position = (*This).start;
    return S_OK;
}

unsafe extern "C" fn enum_components_create(mut file: *mut ICifFile, mut start: *mut list, mut group_id: *mut ::core::ffi::c_char, mut iface: *mut *mut IEnumCifComponents) -> HRESULT {
    let mut enumerator: *mut ciffenum_components = ::core::ptr::null_mut::<ciffenum_components>();
    enumerator = heap_alloc_zero((core::mem::size_of::<ciffenum_components>() as SIZE_T) as _) as *mut ciffenum_components;
    if enumerator.is_null() {
        return E_OUTOFMEMORY;
    }
    (*enumerator).IEnumCifComponents_iface.lpVtbl = &raw const enum_componentsVtbl;
    (*enumerator).ref_ = 1;
    (*enumerator).file = file;
    (*enumerator).start = start;
    (*enumerator).position = start;
    (*enumerator).group_id = group_id;
    ICifFile_AddRef(file);
    *iface = &raw mut (*enumerator).IEnumCifComponents_iface;
    return S_OK;
}

unsafe extern "system" fn enum_groups_QueryInterface(iface: *mut IEnumCifGroups, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ciffenum_groups = impl_from_IEnumCifGroups(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).IEnumCifGroups_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn enum_groups_AddRef(iface: *mut IEnumCifGroups) -> ULONG {
    let This: *mut ciffenum_groups = impl_from_IEnumCifGroups(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    TRACE!("(%p) ref=%d\n", This, ref_0);

    return ref_0 as ULONG;
}

unsafe extern "system" fn enum_groups_Release(iface: *mut IEnumCifGroups) -> ULONG {
    let This: *mut ciffenum_groups = impl_from_IEnumCifGroups(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        ICifFile_Release((*This).file);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn enum_groups_Next(
    iface: *mut IEnumCifGroups,
    group: *mut *mut ICifGroup,
) -> HRESULT {
    let mut This: *mut ciffenum_groups = impl_from_IEnumCifGroups(iface);
    let mut gp: *mut cifgroup = core::ptr::null_mut::<cifgroup>();
    WINE_TRACE!("(%p)->(%p)\n", This, group);
    if (*This).position.is_null() || group.is_null() {
        return E_FAIL;
    }
    (*This).position = list_next((*This).start, (*This).position);
    if (*This).position.is_null() {
        return E_FAIL;
    }
    gp = CONTAINING_RECORD!((*This).position, cifgroup, entry);
    *group = core::ptr::addr_of_mut!((*gp).ICifGroup_iface);
    return S_OK;
}

unsafe extern "system" fn enum_groups_Reset(iface: *mut IEnumCifGroups) -> HRESULT {
    let mut This: *mut ciffenum_groups = impl_from_IEnumCifGroups(iface);

    (*This).position = (*This).start;
    return S_OK;
}

unsafe extern "C" fn enum_groups_create(
    file: *mut ICifFile,
    start: *mut list,
    iface: *mut *mut IEnumCifGroups,
) -> HRESULT {
    let mut enumerator: *mut ciffenum_groups = core::ptr::null_mut::<ciffenum_groups>();

    enumerator = heap_alloc_zero((core::mem::size_of::<ciffenum_groups>() as SIZE_T) as _)
        as *mut ciffenum_groups;
    if enumerator.is_null() {
        return E_OUTOFMEMORY;
    }

    (*enumerator).IEnumCifGroups_iface.lpVtbl = core::ptr::addr_of!(enum_groupsVtbl);
    (*enumerator).ref_ = 1 as LONG;
    (*enumerator).file = file;
    (*enumerator).start = start;
    (*enumerator).position = start;

    ICifFile_AddRef(file);

    *iface = core::ptr::addr_of_mut!((*enumerator).IEnumCifGroups_iface);
    return S_OK;
}

unsafe extern "system" fn ciffile_QueryInterface(iface: *mut ICifFile, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ICifFile_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_ICifFile), riid) != false {
        *ppv = core::ptr::addr_of_mut!((*This).ICifFile_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ciffile_AddRef(mut iface: *mut ICifFile) -> ULONG {
    let mut This: *mut ciffile = impl_from_ICiffile(iface);
    let mut ref_0: LONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as LONG;
    WINE_TRACE!("(%p) ref=%d\n", This, ref_0);
    return ref_0 as ULONG;
}

unsafe extern "system" fn ciffile_Release(iface: *mut ICifFile) -> ULONG {
    let This: *mut ciffile = impl_from_ICiffile(iface);
    let ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    TRACE!("(%p) ref=%d\n", This, ref_0);

    if ref_0 == 0 {
        let mut comp: *mut cifcomponent = core::ptr::null_mut::<cifcomponent>();
        let mut comp_next: *mut cifcomponent = core::ptr::null_mut::<cifcomponent>();
        let mut group: *mut cifgroup = core::ptr::null_mut::<cifgroup>();
        let mut group_next: *mut cifgroup = core::ptr::null_mut::<cifgroup>();

        heap_free((*This).name as *mut core::ffi::c_void);

        comp = ((*This).components.next as *mut u8)
            .sub(core::mem::offset_of!(cifcomponent, entry)) as *mut cifcomponent;
        comp_next = ((*comp).entry.next as *mut u8)
            .sub(core::mem::offset_of!(cifcomponent, entry)) as *mut cifcomponent;
        while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*This).components) {
            list_remove(core::ptr::addr_of_mut!((*comp).entry));
            component_free(comp);
            comp = comp_next;
            comp_next = ((*comp).entry.next as *mut u8)
                .sub(core::mem::offset_of!(cifcomponent, entry)) as *mut cifcomponent;
        }

        group = ((*This).groups.next as *mut u8)
            .sub(core::mem::offset_of!(cifgroup, entry)) as *mut cifgroup;
        group_next = ((*group).entry.next as *mut u8)
            .sub(core::mem::offset_of!(cifgroup, entry)) as *mut cifgroup;
        while core::ptr::addr_of_mut!((*group).entry) != core::ptr::addr_of_mut!((*This).groups) {
            list_remove(core::ptr::addr_of_mut!((*group).entry));
            group_free(group);
            group = group_next;
            group_next = ((*group).entry.next as *mut u8)
                .sub(core::mem::offset_of!(cifgroup, entry)) as *mut cifgroup;
        }

        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_0 as ULONG;
}

unsafe extern "system" fn ciffile_EnumComponents(iface: *mut ICifFile, enum_components: *mut *mut IEnumCifComponents, filter: DWORD, pv: *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);

    TRACE!("(%p)->(%p, %u, %p)\n", This, enum_components, filter, pv);

    if filter != 0 {
        FIXME!("filter (%x) not supported\n", filter);
    }
    if !pv.is_null() {
        FIXME!("how to handle pv (%p)?\n", pv);
    }

    return enum_components_create(
        iface,
        core::ptr::addr_of_mut!((*This).components),
        core::ptr::null_mut(),
        enum_components,
    );
}

unsafe extern "system" fn ciffile_FindComponent(iface: *mut ICifFile, id: *const core::ffi::c_char, component: *mut *mut ICifComponent) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);
    let mut comp: *mut cifcomponent = core::ptr::null_mut();

    TRACE!("(%p)->(%s, %p)\n", This, debugstr_a(id), component);

    comp = ((*This).components.next as *mut u8).sub(core::mem::offset_of!(cifcomponent, entry)) as *mut cifcomponent;
    while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*This).components) {
        if strcmp((*comp).id, id) != 0 {
            comp = ((*comp).entry.next as *mut u8).sub(core::mem::offset_of!(cifcomponent, entry)) as *mut cifcomponent;
        } else {
            *component = core::ptr::addr_of_mut!((*comp).ICifComponent_iface);
            return S_OK;
        }
    }

    return E_FAIL;
}
unsafe extern "system" fn ciffile_EnumGroups(iface: *mut ICifFile, enum_groups: *mut *mut IEnumCifGroups, filter: DWORD, pv: LPVOID) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);

    if filter != 0 {
        FIXME!("filter (%x) not supported\n", filter);
    }
    if !pv.is_null() {
        FIXME!("how to handle pv (%p)?\n", pv);
    }

    return enum_groups_create(iface, core::ptr::addr_of_mut!((*This).groups), enum_groups);
}

unsafe extern "system" fn ciffile_FindGroup(iface: *mut ICifFile, id: *const core::ffi::c_char, group: *mut *mut ICifGroup) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);
    let mut gp: *mut cifgroup = core::ptr::null_mut::<cifgroup>();

    gp = ((*This).groups.next as *mut u8).offset(-(core::mem::offset_of!(cifgroup, entry) as isize)) as *mut cifgroup;
    while core::ptr::addr_of_mut!((*gp).entry) != core::ptr::addr_of_mut!((*This).groups) {
        if strcmp((*gp).id, id) != 0 {
            gp = ((*gp).entry.next as *mut u8).offset(-(core::mem::offset_of!(cifgroup, entry) as isize)) as *mut cifgroup;
        } else {
            *group = core::ptr::addr_of_mut!((*gp).ICifGroup_iface);
            return S_OK;
        }
    }
    return E_FAIL;
}

unsafe extern "system" fn ciffile_EnumModes(
    iface: *mut ICifFile,
    cuf_modes: *mut *mut IEnumCifModes,
    filter: DWORD,
    pv: LPVOID,
) -> HRESULT {
    let mut This: *mut ciffile = impl_from_ICiffile(iface);
    FIXME!("(%p)->(%p, %u, %p): stub\n", This, cuf_modes, filter, pv);
    return E_NOTIMPL;
}

unsafe extern "system" fn ciffile_FindMode(
    iface: *mut ICifFile,
    id: *const core::ffi::c_char,
    mode: *mut *mut ICifMode,
) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);
    WINE_FIXME!("(%p)->(%s, %p): stub\n", This, debugstr_a(id), mode);
    return E_NOTIMPL;
}
unsafe extern "system" fn ciffile_GetDescription(iface: *mut ICifFile, desc: *mut ::core::ffi::c_char, size: DWORD) -> HRESULT {
    let mut This: *mut ciffile = impl_from_ICiffile(iface);
    TRACE!("(%p)->(%p, %u)\n", This, desc, size);
    return copy_substring_null(desc, size as i32, (*This).name);
}

unsafe extern "system" fn ciffile_GetDetDlls(iface: *mut ICifFile, dlls: *mut core::ffi::c_char, size: DWORD) -> HRESULT {
    let This: *mut ciffile = impl_from_ICiffile(iface);
    FIXME!("(%p)->(%p, %u): stub\n", This, dlls, size);
    return E_NOTIMPL;
}

unsafe extern "C" fn copy_string(
    mut dest: *mut *mut ::core::ffi::c_char,
    mut source: *const ::core::ffi::c_char,
) -> BOOL {
    if source.is_null() {
        *dest = ::core::ptr::null_mut::<::core::ffi::c_char>();
        return (TRUE) as BOOL;
    }
    *dest = strdupA(source);
    if dest.is_null() {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn section_get_str(mut inf_sec: *mut inf_section, mut key: *const core::ffi::c_char, mut value: *mut *mut core::ffi::c_char, mut def: *const core::ffi::c_char) -> BOOL {
    let mut inf_val: *mut inf_value = core::ptr::null_mut::<inf_value>();

    inf_val = inf_get_value(inf_sec, key);
    if inf_val.is_null() {
        return copy_string(value, def);
    }

    *value = inf_value_get_value(inf_val);
    if (*value).is_null() {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn next_part(str: *mut *mut ::core::ffi::c_char, strip_quotes: BOOL) -> *mut ::core::ffi::c_char {
    let mut start: *mut ::core::ffi::c_char = *str;
    let mut next: *mut ::core::ffi::c_char = *str;
    while *next as ::core::ffi::c_int != 0 && *next as ::core::ffi::c_int != ',' as ::core::ffi::c_int {
        next = next.offset(1);
    }
    if *next as ::core::ffi::c_int == 0 {
        *str = trim(start, ::core::ptr::null_mut(), strip_quotes);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    *next = 0 as ::core::ffi::c_char;
    *str = trim(start, ::core::ptr::null_mut(), strip_quotes);
    next = next.offset(1);
    return next;
}

unsafe extern "C" fn value_get_str_field(
    inf_val: *mut inf_value,
    field: ::core::ffi::c_int,
    value: *mut *mut ::core::ffi::c_char,
    def: *const ::core::ffi::c_char,
) -> BOOL {
    let mut line: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut str: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut next: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut i: ::core::ffi::c_int = 0;

    line = inf_value_get_value(inf_val);
    if line.is_null() {
        return (FALSE) as BOOL;
    }

    str = line;
    loop {
        i += 1;
        next = next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);

        if field == i {
            let ret: BOOL = copy_string(value, str);
            heap_free(line as *mut ::core::ffi::c_void);
            return ret;
        }

        str = next;
        if str.is_null() {
            break;
        }
    }

    return copy_string(value, def);
}

unsafe extern "C" fn section_get_dword(inf_sec: *mut inf_section, key: *const ::core::ffi::c_char, value: *mut DWORD, def: DWORD) -> BOOL {
    let mut inf_val: *mut inf_value;
    let mut str: *mut ::core::ffi::c_char;

    inf_val = inf_get_value(inf_sec, key);
    if inf_val.is_null() {
        *value = def;
        return (TRUE) as BOOL;
    }

    str = inf_value_get_value(inf_val);
    if str.is_null() {
        return (FALSE) as BOOL;
    }

    *value = atoi(str) as DWORD;
    heap_free(str as *mut ::core::ffi::c_void);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn value_get_dword_field(inf_val: *mut inf_value, field: ::core::ffi::c_int, value: *mut DWORD, def: DWORD) -> BOOL {
    let mut value_str: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL;
    ret = value_get_str_field(inf_val, field, core::ptr::addr_of_mut!(value_str), core::ptr::null());
    if ret == 0 { return (FALSE) as BOOL; }
    if value_str.is_null() {
        *value = def;
        return (TRUE) as BOOL;
    }

    *value = atoi(value_str) as DWORD;
    heap_free(value_str as *mut ::core::ffi::c_void);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn section_get_dword_field(inf_sec: *mut inf_section, key: *const core::ffi::c_char, field: core::ffi::c_int, value: *mut DWORD, def: DWORD) -> BOOL {
    let mut inf_val: *mut inf_value;

    inf_val = inf_get_value(inf_sec, key);
    if inf_val.is_null() {
        *value = def;
        return (TRUE) as BOOL;
    }

    return value_get_dword_field(inf_val, field, value, def);
}

unsafe extern "C" fn process_version(file: *mut ciffile, section: *mut inf_section) -> HRESULT {
    if section_get_str(
        section,
        b"DisplayName\0".as_ptr() as *const i8,
        core::ptr::addr_of_mut!((*file).name),
        (DEFAULT_INSTALLER_DESC).as_ptr(),
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

unsafe extern "C" fn read_version_entry(section: *mut inf_section, ret_ver: *mut DWORD, ret_build: *mut DWORD) -> BOOL {
    let mut version: DWORD = 0;
    let mut build: DWORD = 0;
    let mut line: *mut c_char = core::ptr::null_mut();
    let mut str: *mut c_char = core::ptr::null_mut();
    let mut next: *mut c_char = core::ptr::null_mut();

    if section_get_str(section, b"Version\0".as_ptr() as *const c_char, core::ptr::addr_of_mut!(line), core::ptr::null()) == 0 {
        return (FALSE) as BOOL;
    }
    'done: {
        if line.is_null() {
            break 'done;
        }

        str = line;

        next = next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);
        version |= (atoi(str) << 16) as DWORD;
        if next.is_null() {
            break 'done;
        }
        str = next;

        next = next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);
        version |= (atoi(str) & 0xffff) as DWORD;
        if next.is_null() {
            break 'done;
        }
        str = next;

        next = next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);
        build |= (atoi(str) << 16) as DWORD;
        if next.is_null() {
            break 'done;
        }
        str = next;

        next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);
        build |= (atoi(str) & 0xffff) as DWORD;
    }

    heap_free(line as *mut c_void);
    *ret_ver = version;
    *ret_build = build;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn read_platform_entry(section: *mut inf_section, ret_platform: *mut DWORD) -> BOOL {
    let mut platform: DWORD = PLATFORM_ALL;
    let mut line: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut str: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut next: *mut ::core::ffi::c_char = core::ptr::null_mut();

    if section_get_str(
        section,
        b"Platform\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(line),
        core::ptr::null(),
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if line.is_null() {
        // goto done;
    } else {
        platform = 0;
        str = line;
        loop {
            next = next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);

            if strcasecmp(str, b"Win95\0".as_ptr() as *const ::core::ffi::c_char)
                == 0
            {
                platform |= PLATFORM_WIN98;
            } else if strcasecmp(str, b"Win98\0".as_ptr() as *const ::core::ffi::c_char)
                == 0
            {
                platform |= PLATFORM_WIN98;
            } else if strcasecmp(str, b"NT4\0".as_ptr() as *const ::core::ffi::c_char)
                == 0
            {
                platform |= PLATFORM_NT4;
            } else if strcasecmp(str, b"NT5\0".as_ptr() as *const ::core::ffi::c_char)
                == 0
            {
                platform |= PLATFORM_NT5;
            } else if strcasecmp(
                str,
                b"NT4Alpha\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                platform |= PLATFORM_NT4;
            } else if strcasecmp(
                str,
                b"NT5Alpha\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                platform |= PLATFORM_NT5;
            } else if strcasecmp(
                str,
                b"Millen\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                platform |= PLATFORM_MILLEN;
            } else {
                FIXME!(
                    "Unknown platform: %s\n",
                    debugstr_a(str)
                );
            }

            str = next;
            if str.is_null() {
                break;
            }
        }
    }

    // done:
    heap_free(line as *mut ::core::ffi::c_void);
    *ret_platform = platform;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn read_dependencies(component: *mut cifcomponent, section: *mut inf_section) -> BOOL {
    let mut dependency: *mut dependency_info = core::ptr::null_mut();
    let mut line: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut str: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut next: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL = (TRUE) as BOOL;

    if section_get_str(
        section,
        b"Dependencies\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(line),
        core::ptr::null(),
    ) == 0
    {
        return E_OUTOFMEMORY;
    }
    'done: {
        if line.is_null() {
            break 'done;
        }
        ret = (FALSE) as BOOL;
        str = line;
        loop {
            next = next_part(core::ptr::addr_of_mut!(str), (TRUE) as BOOL);

            dependency = heap_alloc_zero((core::mem::size_of::<dependency_info>() as SIZE_T) as _)
                as *mut dependency_info;
            if dependency.is_null() {
                break 'done;
            }

            (*dependency).id = strdupA(str);
            if (*dependency).id.is_null() {
                heap_free(dependency as *mut core::ffi::c_void);
                break 'done;
            }

            (*dependency).type_ = strstr(
                (*dependency).id,
                b":\0".as_ptr() as *const core::ffi::c_char,
            );
            if !(*dependency).type_.is_null() {
                let fresh18 = (*dependency).type_;
                (*dependency).type_ = (*dependency).type_.offset(1);
                *fresh18 = 0 as core::ffi::c_char;
            }

            list_add_tail(
                core::ptr::addr_of_mut!((*component).dependencies),
                core::ptr::addr_of_mut!((*dependency).entry),
            );

            str = next;
            if str.is_null() {
                break;
            }
        }
        ret = (TRUE) as BOOL;
    }
    heap_free(line as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn read_urls(component: *mut cifcomponent, section: *mut inf_section) -> BOOL {
    let mut inf_value: *mut inf_value = core::ptr::null_mut();
    let mut url_entry: *mut url_info = core::ptr::null_mut();
    let mut str: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut next: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut index: core::ffi::c_int = 0;

    'error: {
        while inf_section_next_value(section, &raw mut inf_value) != 0 {
            'next: {
                str = inf_value_get_key(inf_value);
                if str.is_null() {
                    return E_OUTOFMEMORY;
                }

                if strncasecmp(str, b"URL\0".as_ptr() as *const core::ffi::c_char, 3) != 0 {
                    break 'next;
                }

                if *str.offset(3 as isize) == 0 {
                    break 'next;
                }

                index = strtol(
                    str.offset(3 as isize),
                    &raw mut next,
                    10,
                ) as core::ffi::c_int;
                if next == str.offset(3 as isize)
                    || *next != 0
                    || index < 1
                {
                    break 'next;
                }
                index -= 1;

                url_entry = heap_alloc_zero((core::mem::size_of::<url_info>() as SIZE_T) as _) as *mut url_info;
                if url_entry.is_null() {
                    break 'error;
                }

                (*url_entry).index = index as INT;

                if value_get_str_field(
                    inf_value,
                    1,
                    &raw mut (*url_entry).url,
                    core::ptr::null(),
                ) == 0
                {
                    break 'error;
                }
                if (*url_entry).url.is_null() || *(*url_entry).url == 0 {
                    url_entry_free(url_entry);
                    break 'next;
                }

                if value_get_dword_field(
                    inf_value,
                    2,
                    &raw mut (*url_entry).flags,
                    0,
                ) == 0
                {
                    break 'error;
                }

                list_add_tail(&raw mut (*component).urls, &raw mut (*url_entry).entry);
            }
            heap_free(str as *mut core::ffi::c_void);
        }

        return (TRUE) as BOOL;
    }

    // error:
    heap_free(str as *mut core::ffi::c_void);
    url_entry_free(url_entry);
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_component_by_priority(file: *mut ciffile, component: *mut cifcomponent) {
    let mut entry: *mut cifcomponent = core::ptr::null_mut::<cifcomponent>();
    entry = ((*file).components.next as *mut u8)
        .offset(-(core::mem::offset_of!(cifcomponent, entry) as isize))
        as *mut cifcomponent;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*file).components) {
        if (*entry).priority > (*component).priority {
            entry = ((*entry).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cifcomponent, entry) as isize))
                as *mut cifcomponent;
        } else {
            list_add_before(
                core::ptr::addr_of_mut!((*entry).entry),
                core::ptr::addr_of_mut!((*component).entry),
            );
            return;
        }
    }
    list_add_tail(
        core::ptr::addr_of_mut!((*file).components),
        core::ptr::addr_of_mut!((*component).entry),
    );
}

unsafe extern "C" fn process_component(file: *mut ciffile, section: *mut inf_section, section_name: *const ::core::ffi::c_char) -> HRESULT {
    let mut component: *mut cifcomponent = core::ptr::null_mut();
    let hr: HRESULT = E_OUTOFMEMORY;

    component = heap_alloc_zero((core::mem::size_of::<cifcomponent>() as SIZE_T) as _) as *mut cifcomponent;
    if component.is_null() {
        return E_OUTOFMEMORY;
    }

    (*component).ICifComponent_iface.lpVtbl = core::ptr::addr_of!(cifcomponentVtbl);
    (*component).parent = core::ptr::addr_of_mut!((*file).ICifFile_iface);

    list_init(core::ptr::addr_of_mut!((*component).urls));
    list_init(core::ptr::addr_of_mut!((*component).dependencies));

    (*component).queue_state = ActionNone as DWORD;

    (*component).id = strdupA(section_name);
    'error: {
        if (*component).id.is_null() {
            break 'error;
        }

        if section_get_str(section, b"DisplayName\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).description), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"GUID\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).guid), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"Details\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).details), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"Group\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).group), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"Locale\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).locale), b"en\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
            break 'error;
        }
        if section_get_str(section, b"PatchID\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).patchid), core::ptr::null()) == 0 {
            break 'error;
        }

        if section_get_dword_field(section, b"Size\0".as_ptr() as *const ::core::ffi::c_char, 1, core::ptr::addr_of_mut!((*component).size_download), 0) == 0 {
            break 'error;
        }
        if section_get_dword_field(section, b"Size\0".as_ptr() as *const ::core::ffi::c_char, 2, core::ptr::addr_of_mut!((*component).size_extracted), 0) == 0 {
            break 'error;
        }
        if section_get_dword_field(section, b"InstalledSize\0".as_ptr() as *const ::core::ffi::c_char, 1, core::ptr::addr_of_mut!((*component).size_app), 0) == 0 {
            break 'error;
        }
        if section_get_dword_field(section, b"InstalledSize\0".as_ptr() as *const ::core::ffi::c_char, 2, core::ptr::addr_of_mut!((*component).size_win), 0) == 0 {
            break 'error;
        }

        if section_get_str(section, b"SuccessKey\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).key_success), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"CancelKey\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).key_cancel), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"ProgressKey\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).key_progress), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_str(section, b"UninstallKey\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).key_uninstall), core::ptr::null()) == 0 {
            break 'error;
        }
        if section_get_dword(section, b"Reboot\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).reboot), 0) == 0 {
            break 'error;
        }
        if section_get_dword(section, b"AdminCheck\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).admin), 0) == 0 {
            break 'error;
        }
        if section_get_dword(section, b"UIVisible\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).visibleui), 1) == 0 {
            break 'error;
        }
        if section_get_dword(section, b"ActiveSetupAware\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).as_aware), 0) == 0 {
            break 'error;
        }
        if section_get_dword(section, b"Priority\0".as_ptr() as *const ::core::ffi::c_char, core::ptr::addr_of_mut!((*component).priority), 0) == 0 {
            break 'error;
        }

        if read_version_entry(section, core::ptr::addr_of_mut!((*component).version), core::ptr::addr_of_mut!((*component).build)) == 0 {
            break 'error;
        }
        if read_platform_entry(section, core::ptr::addr_of_mut!((*component).platform)) == 0 {
            break 'error;
        }
        if read_urls(component, section) == 0 {
            break 'error;
        }
        if read_dependencies(component, section) == 0 {
            break 'error;
        }

        (*component).current_priority = (*component).priority;

        add_component_by_priority(file, component);
        return S_OK;
    }

    component_free(component);
    return hr;
}

unsafe extern "C" fn process_group(
    file: *mut ciffile,
    section: *mut inf_section,
    section_name: *const i8,
) -> HRESULT {
    let mut group: *mut cifgroup = core::ptr::null_mut();
    let mut hr: HRESULT = E_OUTOFMEMORY;

    group = heap_alloc_zero((core::mem::size_of::<cifgroup>() as SIZE_T) as _) as *mut cifgroup;
    if group.is_null() {
        return E_OUTOFMEMORY;
    }

    (*group).ICifGroup_iface.lpVtbl = core::ptr::addr_of!(cifgroupVtbl);
    (*group).parent = core::ptr::addr_of_mut!((*file).ICifFile_iface);

    (*group).id = strdupA(section_name);
    'error: {
        if (*group).id.is_null() {
            break 'error;
        }

        if section_get_str(
            section,
            b"DisplayName\0".as_ptr() as *const i8,
            core::ptr::addr_of_mut!((*group).description),
            core::ptr::null(),
        ) == 0
        {
            break 'error;
        }
        if section_get_dword(
            section,
            b"Priority\0".as_ptr() as *const i8,
            core::ptr::addr_of_mut!((*group).priority),
            0,
        ) == 0
        {
            break 'error;
        }

        list_add_head(
            core::ptr::addr_of_mut!((*file).groups),
            core::ptr::addr_of_mut!((*group).entry),
        );
        return S_OK;
    }

    group_free(group);
    return hr;
}

unsafe extern "C" fn process_section(
    file: *mut ciffile,
    section: *mut inf_section,
    section_name: *const core::ffi::c_char,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut type_0: *mut core::ffi::c_char = core::ptr::null_mut();

    if section_get_str(
        section,
        b"SectionType\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(type_0),
        b"Component\0".as_ptr() as *const core::ffi::c_char,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    if strcasecmp(
        type_0,
        b"Component\0".as_ptr() as *const core::ffi::c_char,
    ) == 0
    {
        hr = process_component(file, section, section_name);
    } else if strcasecmp(
        type_0,
        b"Group\0".as_ptr() as *const core::ffi::c_char,
    ) == 0
    {
        hr = process_group(file, section, section_name);
    } else {
        FIXME!(
            "Don't know how to process %s\n",
            debugstr_a(type_0)
        );
    }

    heap_free(type_0 as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn process_inf(file: *mut ciffile, inf: *mut inf_file) -> HRESULT {
    let mut section: *mut inf_section = core::ptr::null_mut();
    let mut section_name: *mut core::ffi::c_char;
    let mut hr: HRESULT = S_OK;

    while ((hr) >= 0)
        && inf_next_section(inf, core::ptr::addr_of_mut!(section)) != 0
    {
        section_name = inf_section_get_name(section);
        if section_name.is_null() {
            return E_OUTOFMEMORY;
        }

        // The C is `!strcasecmp(..) || !strncasecmp(..)`: a match is 0. The bought body had
        // `!= 0` on both, which is true for nearly every name, so every section was ignored.
        if strcasecmp(section_name, b"Strings\0".as_ptr() as *const core::ffi::c_char) == 0
            || strncasecmp(
                section_name,
                b"Strings.\0".as_ptr() as *const core::ffi::c_char,
                strlen(b"Strings.\0".as_ptr() as *const core::ffi::c_char),
            ) == 0
        {
            /* Ignore string sections */
        } else if strcasecmp(
            section_name,
            b"Version\0".as_ptr() as *const core::ffi::c_char,
        ) == 0
        {
            hr = process_version(file, section);
        } else {
            hr = process_section(file, section, section_name);
        }

        heap_free(section_name as *mut core::ffi::c_void);
    }

    /* In case there was no version section, set the default installer description */
    if ((hr) >= 0) && (*file).name.is_null() {
        (*file).name = strdupA((DEFAULT_INSTALLER_DESC).as_ptr());
        if (*file).name.is_null() {
            hr = E_OUTOFMEMORY;
        }
    }

    return hr;
}

unsafe extern "C" fn load_ciffile(path: *const ::core::ffi::c_char, icif: *mut *mut ICifFile) -> HRESULT {
    let mut inf: *mut inf_file = core::ptr::null_mut();
    let mut file: *mut ciffile;
    let mut hr: HRESULT = E_FAIL;

    file = heap_alloc_zero((core::mem::size_of::<ciffile>() as SIZE_T) as _) as *mut ciffile;
    if file.is_null() {
        return E_OUTOFMEMORY;
    }

    (*file).ICifFile_iface.lpVtbl = core::ptr::addr_of!(ciffileVtbl);
    (*file).ref_ = 1 as LONG;

    list_init(core::ptr::addr_of_mut!((*file).components));
    list_init(core::ptr::addr_of_mut!((*file).groups));

    'quit: {
        hr = inf_load(path, core::ptr::addr_of_mut!(inf));
        if hr < 0 {
            break 'quit;
        }

        hr = process_inf(file, inf);
        if hr < 0 {
            break 'quit;
        }

        *icif = core::ptr::addr_of_mut!((*file).ICifFile_iface);
        return S_OK;
    }

    // error:
    if !inf.is_null() {
        inf_free(inf);
    }
    ICifFile_Release(core::ptr::addr_of_mut!((*file).ICifFile_iface));
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GetICifFileFromFile(icif: *mut *mut ICifFile, path: *const core::ffi::c_char) -> HRESULT {
    return load_ciffile(path, icif);
}

#[no_mangle]
pub unsafe extern "system" fn GetICifRWFileFromFile(
    icif: *mut *mut ICifRWFile,
    path: *const i8,
) -> HRESULT {
    FIXME!("(%p, %s): stub\n", icif, debugstr_a(path));
    E_NOTIMPL
}

// COM vtable tables — generated from icif.c by vtbl_gen.py
/// icif.c:309 `static const ICifGroupVtbl cifgroupVtbl`  (slot order: rust:types_amd64.rs)
pub static cifgroupVtbl: ICifGroupVtbl = ICifGroupVtbl {
    GetID: Some(group_GetID),
    GetDescription: Some(group_GetDescription),
    GetPriority: Some(group_GetPriority),
    EnumComponents: Some(group_EnumComponents),
    GetCurrentPriority: Some(group_GetCurrentPriority),
};

/// icif.c:746 `static const ICifComponentVtbl cifcomponentVtbl`  (slot order: rust:types_amd64.rs)
pub static cifcomponentVtbl: ICifComponentVtbl = ICifComponentVtbl {
    GetID: Some(component_GetID),
    GetGUID: Some(component_GetGUID),
    GetDescription: Some(component_GetDescription),
    GetDetails: Some(component_GetDetails),
    GetUrl: Some(component_GetUrl),
    GetFileExtractList: Some(component_GetFileExtractList),
    GetUrlCheckRange: Some(component_GetUrlCheckRange),
    GetCommand: Some(component_GetCommand),
    GetVersion: Some(component_GetVersion),
    GetLocale: Some(component_GetLocale),
    GetUninstallKey: Some(component_GetUninstallKey),
    GetInstalledSize: Some(component_GetInstalledSize),
    GetDownloadSize: Some(component_GetDownloadSize),
    GetExtractSize: Some(component_GetExtractSize),
    GetSuccessKey: Some(component_GetSuccessKey),
    GetProgressKeys: Some(component_GetProgressKeys),
    IsActiveSetupAware: Some(component_IsActiveSetupAware),
    IsRebootRequired: Some(component_IsRebootRequired),
    RequiresAdminRights: Some(component_RequiresAdminRights),
    GetPriority: Some(component_GetPriority),
    GetDependency: Some(component_GetDependency),
    GetPlatform: Some(component_GetPlatform),
    GetMode: Some(component_GetMode),
    GetGroup: Some(component_GetGroup),
    IsUIVisible: Some(component_IsUIVisible),
    GetPatchID: Some(component_GetPatchID),
    GetDetVersion: Some(component_GetDetVersion),
    GetTreatAsOneComponents: Some(component_GetTreatAsOneComponents),
    GetCustomData: Some(component_GetCustomData),
    IsComponentInstalled: Some(component_IsComponentInstalled),
    IsComponentDownloaded: Some(component_IsComponentDownloaded),
    IsThisVersionInstalled: Some(component_IsThisVersionInstalled),
    GetInstallQueueState: Some(component_GetInstallQueueState),
    SetInstallQueueState: Some(component_SetInstallQueueState),
    GetActualDownloadSize: Some(component_GetActualDownloadSize),
    GetCurrentPriority: Some(component_GetCurrentPriority),
    SetCurrentPriority: Some(component_SetCurrentPriority),
};

/// icif.c:882 `static const IEnumCifComponentsVtbl enum_componentsVtbl`  (slot order: rust:types_amd64.rs)
pub static enum_componentsVtbl: IEnumCifComponentsVtbl = IEnumCifComponentsVtbl {
    QueryInterface: Some(enum_components_QueryInterface),
    AddRef: Some(enum_components_AddRef),
    Release: Some(enum_components_Release),
    Next: Some(enum_components_Next),
    Reset: Some(enum_components_Reset),
};

/// icif.c:994 `static const IEnumCifGroupsVtbl enum_groupsVtbl`  (slot order: rust:types_amd64.rs)
pub static enum_groupsVtbl: IEnumCifGroupsVtbl = IEnumCifGroupsVtbl {
    QueryInterface: Some(enum_groups_QueryInterface),
    AddRef: Some(enum_groups_AddRef),
    Release: Some(enum_groups_Release),
    Next: Some(enum_groups_Next),
    Reset: Some(enum_groups_Reset),
};

/// icif.c:1191 `static const ICifFileVtbl ciffileVtbl`  (slot order: rust:types_amd64.rs)
pub static ciffileVtbl: ICifFileVtbl = ICifFileVtbl {
    QueryInterface: Some(ciffile_QueryInterface),
    AddRef: Some(ciffile_AddRef),
    Release: Some(ciffile_Release),
    EnumComponents: Some(ciffile_EnumComponents),
    FindComponent: Some(ciffile_FindComponent),
    EnumGroups: Some(ciffile_EnumGroups),
    FindGroup: Some(ciffile_FindGroup),
    EnumModes: Some(ciffile_EnumModes),
    FindMode: Some(ciffile_FindMode),
    GetDescription: Some(ciffile_GetDescription),
    GetDetDlls: Some(ciffile_GetDetDlls),
};
