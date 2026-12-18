use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut allocator: allocator = unsafe {
    allocator {
        IMalloc_iface: IMalloc {
            lpVtbl: &raw const allocator_vtbl,
        },
        spy: ::core::ptr::null::<IMallocSpy>() as *mut IMallocSpy,
        spyed_allocations: 0,
        spy_release_pending: 0,
        blocks: ::core::ptr::null::<*mut ::core::ffi::c_void>() as *mut *mut ::core::ffi::c_void,
        blocks_length: 0,
    }
};

static mut allocspy_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut allocspy_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut allocspy_cs_debug.ProcessLocksList,
            Blink: &raw mut allocspy_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        // C: `{ (DWORD_PTR)(__FILE__ ": cs") }` (WineDebugString); a pointer-to-integer cast is not
        // const-evaluable in Rust, so the debug name is left zero. Only debug output reads it.
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut allocspy_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const allocspy_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct allocator {
    pub IMalloc_iface: IMalloc,
    pub spy: *mut IMallocSpy,
    pub spyed_allocations: DWORD,
    pub spy_release_pending: BOOL,
    pub blocks: *mut *mut core::ffi::c_void,
    pub blocks_length: DWORD,
}

unsafe extern "C" fn mallocspy_grow(length: DWORD) -> BOOL {
    let mut blocks: *mut *mut core::ffi::c_void = core::ptr::null_mut();
    if allocator.blocks.is_null() {
        blocks = LocalAlloc(
            LMEM_ZEROINIT,
            (length as SIZE_T).wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>() as SIZE_T),
        ) as *mut *mut core::ffi::c_void;
    } else {
        blocks = LocalReAlloc(
            allocator.blocks as HLOCAL,
            (length as SIZE_T).wrapping_mul(core::mem::size_of::<*mut core::ffi::c_void>() as SIZE_T),
            LMEM_ZEROINIT | LMEM_MOVEABLE,
        ) as *mut *mut core::ffi::c_void;
    }
    if !blocks.is_null() {
        allocator.blocks = blocks;
        allocator.blocks_length = length;
    }
    (blocks != core::ptr::null_mut()) as BOOL
}

unsafe extern "C" fn mallocspy_add_mem(mem: *mut ::core::ffi::c_void) {
    let mut current: *mut *mut ::core::ffi::c_void;

    if mem.is_null() || (allocator.blocks_length == 0 && mallocspy_grow(0x1000) == 0) {
        return;
    }

    /* Find a free location */
    current = allocator.blocks;
    while !(*current).is_null() {
        current = current.offset(1);
        if current >= allocator.blocks.offset(allocator.blocks_length as isize) {
            let old_length: DWORD = allocator.blocks_length;
            if mallocspy_grow(allocator.blocks_length.wrapping_add(0x1000)) == 0 {
                return;
            }
            current = allocator.blocks.offset(old_length as isize);
        }
    }

    *current = mem;
    allocator.spyed_allocations = allocator.spyed_allocations.wrapping_add(1);
}

unsafe extern "C" fn mallocspy_is_allocation_spyed(mem: *const core::ffi::c_void) -> *mut *mut core::ffi::c_void {
    let mut current: *mut *mut core::ffi::c_void = allocator.blocks;

    while *current != mem as *mut core::ffi::c_void {
        current = current.offset(1);
        if current >= allocator.blocks.offset(allocator.blocks_length as isize) {
            return core::ptr::null_mut::<*mut core::ffi::c_void>();
        }
    }

    return current;
}

unsafe extern "C" fn mallocspy_remove_spyed_memory(mem: *const core::ffi::c_void) -> BOOL {
    let mut current: *mut *mut core::ffi::c_void;

    if allocator.blocks_length == 0 {
        return (FALSE) as BOOL;
    }

    current = mallocspy_is_allocation_spyed(mem);
    if current.is_null() {
        return (FALSE) as BOOL;
    }

    allocator.spyed_allocations = allocator.spyed_allocations.wrapping_sub(1);
    *current = core::ptr::null_mut();
    return (TRUE) as BOOL;
}
unsafe extern "system" fn allocator_QueryInterface(iface: *mut IMalloc, riid: *const IID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(&IID_IUnknown as *const IID, riid) != 0 || IsEqualIID!(&IID_IMalloc as *const IID, riid) != 0 {
        *obj = core::ptr::addr_of_mut!(allocator.IMalloc_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    E_NOINTERFACE
}
unsafe extern "system" fn allocator_AddRef(iface: *mut IMalloc) -> ULONG {
    2
}
unsafe extern "system" fn allocator_Release(iface: *mut IMalloc) -> ULONG {
    1
}
unsafe extern "system" fn allocator_Alloc(iface: *mut IMalloc, cb: SIZE_T) -> *mut core::ffi::c_void {
    let mut addr: *mut core::ffi::c_void;

    if !allocator.spy.is_null() {
        let mut preAllocResult: SIZE_T;

        EnterCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
        preAllocResult = IMallocSpy_PreAlloc(allocator.spy, cb);
        if cb != 0 && preAllocResult == 0 {
            LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
            return core::ptr::null_mut();
        }
    }

    addr = HeapAlloc(GetProcessHeap(), 0, cb) as *mut core::ffi::c_void;

    if !allocator.spy.is_null() {
        addr = IMallocSpy_PostAlloc(allocator.spy, addr) as *mut core::ffi::c_void;
        mallocspy_add_mem(addr);
        LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
    }

    return addr;
}
unsafe extern "system" fn allocator_Realloc(iface: *mut IMalloc, pv: *mut core::ffi::c_void, cb: SIZE_T) -> *mut core::ffi::c_void {
    let mut pv = pv;
    let mut cb = cb;
    let mut addr: *mut core::ffi::c_void;

    if !allocator.spy.is_null() {
        let mut real_mem: *mut core::ffi::c_void = core::ptr::null_mut();
        let mut spyed: BOOL;

        EnterCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
        spyed = mallocspy_remove_spyed_memory(pv);
        cb = IMallocSpy_PreRealloc(allocator.spy, pv as LPVOID, cb, core::ptr::addr_of_mut!(real_mem), spyed);

        /* check if can release the spy */
        if allocator.spy_release_pending != 0 && allocator.spyed_allocations == 0 {
            IMallocSpy_Release(allocator.spy);
            allocator.spy_release_pending = FALSE as BOOL;
            allocator.spy = core::ptr::null_mut();
            LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
        }

        if cb == 0 {
            /* PreRealloc can force Realloc to fail */
            if !allocator.spy.is_null() {
                LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
            }
            return core::ptr::null_mut();
        }

        pv = real_mem;
    }

    if pv.is_null() {
        addr = HeapAlloc(GetProcessHeap(), 0 as DWORD, cb) as *mut core::ffi::c_void;
    } else if cb != 0 {
        addr = HeapReAlloc(GetProcessHeap(), 0 as DWORD, pv as PVOID, cb) as *mut core::ffi::c_void;
    } else {
        HeapFree(GetProcessHeap(), 0 as DWORD, pv as PVOID);
        addr = core::ptr::null_mut();
    }

    if !allocator.spy.is_null() {
        addr = IMallocSpy_PostRealloc(allocator.spy, addr as LPVOID, (TRUE) as BOOL) as *mut core::ffi::c_void;
        mallocspy_add_mem(addr);
        LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
    }

    return addr;
}

unsafe extern "system" fn allocator_Free(iface: *mut IMalloc, mut mem: *mut ::core::ffi::c_void) {
    let mut spyed_block: BOOL = (FALSE) as BOOL;
    let mut spy_active: BOOL = (FALSE) as BOOL;

    if mem.is_null() {
        return;
    }

    if !allocator.spy.is_null() {
        EnterCriticalSection(&raw mut allocspy_cs);
        spyed_block = mallocspy_remove_spyed_memory(mem);
        spy_active = (TRUE) as BOOL;
        mem = IMallocSpy_PreFree(allocator.spy, mem as LPVOID, spyed_block) as *mut ::core::ffi::c_void;
    }

    HeapFree(GetProcessHeap(), 0, mem as PVOID);

    if spy_active != 0 {
        IMallocSpy_PostFree(allocator.spy, spyed_block);

        /* check if can release the spy */
        if allocator.spy_release_pending != 0 && allocator.spyed_allocations == 0 {
            IMallocSpy_Release(allocator.spy);
            allocator.spy_release_pending = (FALSE as i32);
            allocator.spy = ::core::ptr::null_mut::<IMallocSpy>();
        }

        LeaveCriticalSection(&raw mut allocspy_cs);
    }
}
unsafe extern "system" fn allocator_GetSize(iface: *mut IMalloc, mut mem: *mut core::ffi::c_void) -> SIZE_T {
    let mut spyed_block: BOOL = (FALSE) as BOOL;
    let mut spy_active: BOOL = (FALSE) as BOOL;
    let mut size: SIZE_T;

    if mem.is_null() {
        return (-(1 as i64)) as SIZE_T;
    }

    if !allocator.spy.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
        spyed_block = (!mallocspy_is_allocation_spyed(mem).is_null()) as BOOL;
        spy_active = (TRUE) as BOOL;
        mem = IMallocSpy_PreGetSize(allocator.spy, mem as LPVOID, spyed_block) as *mut core::ffi::c_void;
    }

    size = HeapSize(GetProcessHeap(), 0, mem as LPCVOID);

    if spy_active != 0 {
        size = IMallocSpy_PostGetSize(allocator.spy, size, spyed_block);
        LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
    }

    return size;
}

unsafe extern "system" fn allocator_DidAlloc(iface: *mut IMalloc, mem: *mut core::ffi::c_void) -> INT {
    let mut spyed_block: BOOL = (FALSE) as BOOL;
    let mut spy_active: BOOL = (FALSE) as BOOL;
    let mut did_alloc: core::ffi::c_int;

    let mut mem = mem;

    if mem.is_null() {
        return -1;
    }

    if !allocator.spy.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
        spyed_block = (!mallocspy_is_allocation_spyed(mem as *const core::ffi::c_void).is_null()) as BOOL;
        spy_active = (TRUE) as BOOL;
        mem = IMallocSpy_PreDidAlloc(allocator.spy, mem as LPVOID, spyed_block) as *mut core::ffi::c_void;
    }

    did_alloc = HeapValidate(GetProcessHeap(), 0, mem as LPCVOID) as core::ffi::c_int;

    if spy_active != 0 {
        did_alloc = IMallocSpy_PostDidAlloc(allocator.spy, mem as LPVOID, spyed_block, did_alloc);
        LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
    }

    did_alloc as INT
}
unsafe extern "system" fn allocator_HeapMinimize(iface: *mut IMalloc) {
    let mut spy_active: BOOL = (FALSE) as BOOL;

    if !allocator.spy.is_null() {
        EnterCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
        spy_active = (TRUE) as BOOL;
        IMallocSpy_PreHeapMinimize(allocator.spy);
    }

    if spy_active != 0 {
        IMallocSpy_PostHeapMinimize(allocator.spy);
        LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));
    }
}

#[no_mangle]
pub unsafe extern "system" fn CoGetMalloc(context: DWORD, imalloc: *mut *mut IMalloc) -> HRESULT {
    if context != MEMCTX_TASK {
        *imalloc = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    *imalloc = core::ptr::addr_of_mut!(allocator.IMalloc_iface);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn CoTaskMemAlloc(size: SIZE_T) -> LPVOID {
    return IMalloc_Alloc(core::ptr::addr_of_mut!(allocator.IMalloc_iface), size);
}

#[no_mangle]
pub unsafe extern "system" fn CoTaskMemFree(ptr: *mut core::ffi::c_void) {
    IMalloc_Free(core::ptr::addr_of_mut!(allocator.IMalloc_iface), ptr as LPVOID);
}

#[no_mangle]
pub unsafe extern "system" fn CoTaskMemRealloc(ptr: *mut core::ffi::c_void, size: SIZE_T) -> LPVOID {
    return IMalloc_Realloc(core::ptr::addr_of_mut!(allocator.IMalloc_iface), ptr as LPVOID, size);
}

#[no_mangle]
pub unsafe extern "system" fn CoRegisterMallocSpy(mut spy: *mut IMallocSpy) -> HRESULT {
    let mut hr: HRESULT = E_INVALIDARG;

    if spy.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));

    if !allocator.spy.is_null() {
        hr = CO_E_OBJISREG;
    } else if IMallocSpy_QueryInterface(
        spy,
        core::ptr::addr_of!(IID_IMallocSpy),
        core::ptr::addr_of_mut!(spy) as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        allocator.spy = spy;
        hr = S_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(allocspy_cs));

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CoRevokeMallocSpy() -> HRESULT {
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(&raw mut allocspy_cs);

    if allocator.spy.is_null() {
        hr = CO_E_OBJNOTREG;
    } else if allocator.spyed_allocations != 0 {
        allocator.spy_release_pending = (TRUE as i32);
        hr = E_ACCESSDENIED;
    } else {
        IMallocSpy_Release(allocator.spy);
        allocator.spy = core::ptr::null_mut();
    }

    LeaveCriticalSection(&raw mut allocspy_cs);

    hr
}

// COM vtable tables — generated from malloc.c by vtbl_gen.py
/// malloc.c:349 `static const IMallocVtbl allocator_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static allocator_vtbl: IMallocVtbl = IMallocVtbl {
    QueryInterface: Some(allocator_QueryInterface),
    AddRef: Some(allocator_AddRef),
    Release: Some(allocator_Release),
    Alloc: Some(allocator_Alloc),
    Realloc: Some(allocator_Realloc),
    Free: Some(allocator_Free),
    GetSize: Some(allocator_GetSize),
    DidAlloc: Some(allocator_DidAlloc),
    HeapMinimize: Some(allocator_HeapMinimize),
};
