use crate::vbscript::vbscript::VBScriptFactory_CreateInstance;
use crate::vbscript::vbregexp::VBScriptRegExpFactory_CreateInstance;
use crate::vbscript::vbregexp::release_regexp_typelib;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut vbscript_hinstance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut VBScriptFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const VBScriptFactoryVtbl,
    }
};

static mut VBScriptRegExpFactory: IClassFactory = unsafe {
    IClassFactory {
        lpVtbl: &raw const VBScriptRegExpFactoryVtbl,
    }
};


// WINE_DEFAULT_DEBUG_CHANNEL(vbscript)

// WINE_DECLARE_DEBUG_CHANNEL(heap)

// DEFINE_GUID(GUID_NULL,0,0,0,0,0,0,0,0,0,0,0)

pub const MIN_BLOCK_SIZE: i32 = 128;

pub const ARENA_FREE_FILLER: i32 = 0xaa;
#[no_mangle]
pub unsafe extern "C" fn get_vbscript_string(id: ::core::ffi::c_int) -> BSTR {
    let mut buf: [WCHAR; 512] = [0; 512];
    if LoadStringW(
        vbscript_hinstance,
        id as UINT,
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        ARRAY_SIZE!(buf) as ::core::ffi::c_int,
    ) == 0
    {
        return core::ptr::null_mut();
    }
    return SysAllocString(core::ptr::addr_of_mut!(buf) as *mut WCHAR);
}
#[no_mangle]
pub unsafe extern "C" fn get_vbscript_error_string(error: HRESULT) -> BSTR {
    let mut ret: BSTR = core::ptr::null_mut();
    if HRESULT_FACILITY!(error) != (FACILITY_VBS as i32)
        || {
            ret = get_vbscript_string(HRESULT_CODE!(error));
            ret.is_null()
        }
    {
        ret = get_vbscript_string((VBS_UNKNOWN_RUNTIME_ERROR as i32));
    }
    return ret;
}

unsafe extern "C" fn block_size(mut block: DWORD) -> DWORD {
    return (MIN_BLOCK_SIZE << block) as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_init(heap: *mut heap_pool_t) {
    memset(heap as *mut core::ffi::c_void, 0, core::mem::size_of::<heap_pool_t>());
    list_init(core::ptr::addr_of_mut!((*heap).custom_blocks));
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_alloc(heap: *mut heap_pool_t, mut size: size_t) -> *mut core::ffi::c_void {
    let mut list: *mut list = core::ptr::null_mut();
    let mut tmp: *mut core::ffi::c_void = core::ptr::null_mut();

    size = (size.wrapping_add(3 as size_t)) & !(3 as size_t);

    if (*heap).block_cnt == 0 {
        if (*heap).blocks.is_null() {
            (*heap).blocks = heap_alloc((core::mem::size_of::<*mut core::ffi::c_void>() as SIZE_T) as _)
                as *mut *mut core::ffi::c_void;
            if (*heap).blocks.is_null() {
                return core::ptr::null_mut();
            }
        }

        tmp = heap_alloc((block_size(0 as DWORD) as SIZE_T) as _)
            as *mut core::ffi::c_void;
        if tmp.is_null() {
            return core::ptr::null_mut();
        }

        *(*heap).blocks.offset(0 as isize) = tmp;
        (*heap).block_cnt = 1 as DWORD;
    }

    if ((*heap).offset as size_t).wrapping_add(size)
        <= block_size((*heap).last_block) as size_t
    {
        tmp = (*(*heap).blocks.offset((*heap).last_block as isize) as *mut BYTE)
            .offset((*heap).offset as isize) as *mut core::ffi::c_void;
        (*heap).offset = ((*heap).offset as size_t).wrapping_add(size) as DWORD;
        return tmp;
    }

    if size
        <= block_size((*heap).last_block.wrapping_add(1 as DWORD)) as size_t
    {
        if (*heap).last_block.wrapping_add(1 as DWORD) == (*heap).block_cnt {
            tmp = heap_realloc(
                (*heap).blocks as *mut core::ffi::c_void,
                (((*heap).block_cnt.wrapping_add(1 as DWORD) as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>() as SIZE_T)) as _,
            );
            if tmp.is_null() {
                return core::ptr::null_mut();
            }

            (*heap).blocks = tmp as *mut *mut core::ffi::c_void;
            *(*heap).blocks.offset((*heap).block_cnt as isize) =
                heap_alloc((block_size((*heap).block_cnt) as SIZE_T) as _)
                    as *mut core::ffi::c_void;
            if (*(*heap).blocks.offset((*heap).block_cnt as isize)).is_null() {
                return core::ptr::null_mut();
            }

            (*heap).block_cnt = (*heap).block_cnt.wrapping_add(1);
        }

        (*heap).last_block = (*heap).last_block.wrapping_add(1);
        (*heap).offset = size as DWORD;
        return *(*heap).blocks.offset((*heap).last_block as isize);
    }

    list = heap_alloc(
        ((size as SIZE_T).wrapping_add(core::mem::size_of::<list>() as SIZE_T)) as _,
    ) as *mut list;
    if list.is_null() {
        return core::ptr::null_mut();
    }

    list_add_head(core::ptr::addr_of_mut!((*heap).custom_blocks), list);
    return list.offset(1 as isize) as *mut core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_grow(mut heap: *mut heap_pool_t, mut mem: *mut ::core::ffi::c_void, mut size: DWORD, mut inc: DWORD) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if mem
        == (*(*heap).blocks.offset((*heap).last_block as isize) as *mut BYTE)
            .offset((*heap).offset as isize)
            .offset(-(size as isize)) as *mut ::core::ffi::c_void
        && (*heap).offset.wrapping_add(inc) < block_size((*heap).last_block)
    {
        (*heap).offset = (*heap).offset.wrapping_add(inc);
        return mem;
    }
    ret = heap_pool_alloc(heap, size.wrapping_add(inc) as size_t);
    if !ret.is_null() {
        memcpy(ret, mem, size as size_t);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_clear(heap: *mut heap_pool_t) {
    let mut tmp: *mut list;

    if heap.is_null() {
        return;
    }

    loop {
        tmp = list_next(
            core::ptr::addr_of_mut!((*heap).custom_blocks),
            core::ptr::addr_of_mut!((*heap).custom_blocks),
        );
        if tmp.is_null() {
            break;
        }
        list_remove(tmp);
        heap_free(tmp as *mut core::ffi::c_void);
    }

    if WARN_ON!(__wine_dbch_heap) != 0 {
        let mut i: DWORD;

        i = 0;
        while i < (*heap).block_cnt {
            memset(
                *(*heap).blocks.offset(i as isize) as *mut core::ffi::c_void,
                ARENA_FREE_FILLER,
                block_size(i) as usize,
            );
            i += 1;
        }
    }

    (*heap).last_block = 0;
    (*heap).offset = 0;
    (*heap).mark = (FALSE as i32);
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_free(mut heap: *mut heap_pool_t) {
    let mut i: DWORD = 0;
    heap_pool_clear(heap);
    while i < (*heap).block_cnt {
        heap_free(*(*heap).blocks.offset(i as isize));
        i = i.wrapping_add(1);
    }
    heap_free((*heap).blocks as *mut ::core::ffi::c_void);
    heap_pool_init(heap);
}
#[no_mangle]
pub unsafe extern "C" fn heap_pool_mark(heap: *mut heap_pool_t) -> *mut heap_pool_t {
    if (*heap).mark != 0 {
        return core::ptr::null_mut();
    }
    (*heap).mark = (TRUE as i32);
    return heap;
}

unsafe extern "system" fn ClassFactory_QueryInterface(iface: *mut IClassFactory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IClassFactory), riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}
unsafe extern "system" fn ClassFactory_AddRef(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    2
}
unsafe extern "system" fn ClassFactory_Release(iface: *mut IClassFactory) -> ULONG {
    // TRACE("(%p)\n", iface);
    1
}
unsafe extern "system" fn ClassFactory_LockServer(
    iface: *mut IClassFactory,
    fLock: BOOL,
) -> HRESULT {
    // TRACE("(%p)->(%x)\n", iface, fLock);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, lpv: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
            vbscript_hinstance = hInstDLL;
        }
        DLL_PROCESS_DETACH => {
            if lpv.is_null() {
                release_regexp_typelib();
            }
        }
        _ => {}
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const CLSID,
    riid: *const IID,
    ppv: *mut LPVOID,
) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(CLSID_VBScript) as *const GUID, rclsid as *const GUID) != false {
        WINE_TRACE!("(CLSID_VBScript %s %p)\n", debugstr_guid(riid as *const _GUID), ppv);
        return IClassFactory_QueryInterface(
            core::ptr::addr_of_mut!(VBScriptFactory),
            riid,
            ppv,
        );
    } else if IsEqualGUID!(core::ptr::addr_of!(CLSID_VBScriptRegExp) as *const GUID, rclsid as *const GUID) != false {
        WINE_TRACE!("(CLSID_VBScriptRegExp %s %p)\n", debugstr_guid(riid as *const _GUID), ppv);
        return IClassFactory_QueryInterface(
            core::ptr::addr_of_mut!(VBScriptRegExpFactory),
            riid,
            ppv,
        );
    }

    WINE_FIXME!("%s %s %p\n", debugstr_guid(rclsid as *const _GUID), debugstr_guid(riid as *const _GUID), ppv);
    return CLASS_E_CLASSNOTAVAILABLE;
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    __wine_register_resources(vbscript_hinstance)
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    return __wine_unregister_resources(vbscript_hinstance);
}

// COM vtable tables — generated from vbscript_main.c by vtbl_gen.py
/// vbscript_main.c:222 `static const IClassFactoryVtbl VBScriptFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static VBScriptFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(VBScriptFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};

/// vbscript_main.c:232 `static const IClassFactoryVtbl VBScriptRegExpFactoryVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static VBScriptRegExpFactoryVtbl: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: Some(ClassFactory_QueryInterface),
    AddRef: Some(ClassFactory_AddRef),
    Release: Some(ClassFactory_Release),
    CreateInstance: Some(VBScriptRegExpFactory_CreateInstance),
    LockServer: Some(ClassFactory_LockServer),
};
