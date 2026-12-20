//! `register.c`: register or unregister a module's `WINE_REGISTRY` resources through ATL's
//! registrar (atl100.dll's `AtlCreateRegistrar`).

use crate::win::*;

const fn wide<const N: usize>(s: &[u8; N]) -> [WCHAR; N] {
    let mut w = [0 as WCHAR; N];
    let mut i = 0;
    while i < N {
        w[i] = s[i] as WCHAR;
        i += 1;
    }
    w
}

static atl100W: [WCHAR; 11] = wide(b"atl100.dll\0");
static regtypeW: [WCHAR; 14] = wide(b"WINE_REGISTRY\0");
static moduleW: [WCHAR; 7] = wide(b"MODULE\0");
static systemrootW: [WCHAR; 11] = wide(b"SystemRoot\0");

/// `IRegistrar`'s vtable (atliface.idl): IUnknown, IRegistrarBase, then IRegistrar.
#[repr(C)]
struct IRegistrarVtbl {
    QueryInterface: *const c_void,
    AddRef: *const c_void,
    Release: unsafe extern "system" fn(*mut IRegistrar) -> ULONG,
    AddReplacement: unsafe extern "system" fn(*mut IRegistrar, *const WCHAR, *const WCHAR) -> HRESULT,
    ClearReplacements: *const c_void,
    ResourceRegisterSz: *const c_void,
    ResourceUnregisterSz: *const c_void,
    FileRegister: *const c_void,
    FileUnregister: *const c_void,
    StringRegister: unsafe extern "system" fn(*mut IRegistrar, *const WCHAR) -> HRESULT,
    StringUnregister: unsafe extern "system" fn(*mut IRegistrar, *const WCHAR) -> HRESULT,
    ResourceRegister: *const c_void,
    ResourceUnregister: *const c_void,
}

#[repr(C)]
struct IRegistrar {
    lpVtbl: *const IRegistrarVtbl,
}

#[repr(C)]
struct reg_info {
    registrar: *mut IRegistrar,
    do_register: BOOL,
    result: HRESULT,
}

type AtlCreateRegistrarFn = unsafe extern "system" fn(*mut *mut IRegistrar) -> HRESULT;

static mut atl100: HMODULE = core::ptr::null_mut();
static mut pAtlCreateRegistrar: Option<AtlCreateRegistrarFn> = None;

unsafe fn create_registrar(inst: HMODULE, info: &mut reg_info) -> *mut IRegistrar {
    if core::ptr::read(core::ptr::addr_of!(pAtlCreateRegistrar)).is_none() {
        atl100 = LoadLibraryW(atl100W.as_ptr());
        let p = if atl100.is_null() {
            core::ptr::null_mut()
        } else {
            GetProcAddress(atl100, b"AtlCreateRegistrar\0".as_ptr().cast())
        };
        if p.is_null() {
            info.result = E_NOINTERFACE;
            return core::ptr::null_mut();
        }
        pAtlCreateRegistrar = Some(core::mem::transmute::<*mut c_void, AtlCreateRegistrarFn>(p));
    }

    let create = core::ptr::read(core::ptr::addr_of!(pAtlCreateRegistrar)).unwrap_unchecked();
    info.result = create(&mut info.registrar);
    if info.result >= 0 {
        let mut s = [0 as WCHAR; MAX_PATH];
        let vt = &*(*info.registrar).lpVtbl;
        GetModuleFileNameW(inst, s.as_mut_ptr(), MAX_PATH as DWORD);
        (vt.AddReplacement)(info.registrar, moduleW.as_ptr(), s.as_ptr());
        GetEnvironmentVariableW(systemrootW.as_ptr(), s.as_mut_ptr(), MAX_PATH as DWORD);
        (vt.AddReplacement)(info.registrar, systemrootW.as_ptr(), s.as_ptr());
    }
    info.registrar
}

unsafe extern "system" fn register_resource(module: HMODULE, ty: *const WCHAR, name: *mut WCHAR, arg: LONG_PTR) -> BOOL {
    let info = &mut *(arg as *mut reg_info);
    let rsrc = FindResourceW(module, name, ty);
    let s = LoadResource(module, rsrc).cast::<c_char>();
    let len_a = SizeofResource(module, rsrc);

    if s.is_null() {
        return FALSE;
    }
    if info.registrar.is_null() && create_registrar(module, info).is_null() {
        return FALSE;
    }
    let len_w = MultiByteToWideChar(CP_UTF8, 0, s, len_a as c_int, core::ptr::null_mut(), 0) + 1;
    let buffer = HeapAlloc(GetProcessHeap(), 0, len_w as usize * 2).cast::<WCHAR>();
    if buffer.is_null() {
        info.result = E_OUTOFMEMORY;
        return FALSE;
    }
    MultiByteToWideChar(CP_UTF8, 0, s, len_a as c_int, buffer, len_w);
    *buffer.add(len_w as usize - 1) = 0;

    let vt = &*(*info.registrar).lpVtbl;
    info.result = if info.do_register != 0 {
        (vt.StringRegister)(info.registrar, buffer)
    } else {
        (vt.StringUnregister)(info.registrar, buffer)
    };

    HeapFree(GetProcessHeap(), 0, buffer.cast());
    (info.result >= 0) as BOOL
}

/// Run every `WINE_REGISTRY` resource of `module` through the registrar; the last result.
unsafe fn register_all(module: HMODULE, do_register: BOOL) -> HRESULT {
    let mut info = reg_info { registrar: core::ptr::null_mut(), do_register, result: S_OK };
    EnumResourceNamesW(module, regtypeW.as_ptr(), register_resource, &mut info as *mut reg_info as LONG_PTR);
    if !info.registrar.is_null() {
        ((*(*info.registrar).lpVtbl).Release)(info.registrar);
    }
    info.result
}

#[no_mangle]
pub unsafe extern "C" fn __wine_register_resources(module: HMODULE) -> HRESULT {
    register_all(module, TRUE)
}

#[no_mangle]
pub unsafe extern "C" fn __wine_unregister_resources(module: HMODULE) -> HRESULT {
    register_all(module, FALSE)
}

extern "C" {
    /// The linker's `IMAGE_DOS_HEADER __ImageBase`: the module this code is linked into.
    static __ImageBase: u8;
}

fn image_base() -> HMODULE {
    // Only the address is taken, which is safe.
    core::ptr::addr_of!(__ImageBase) as HMODULE
}

// FIXME (from the C): workaround until all modules use the new prototype; see rpcproxy.h.
#[no_mangle]
pub unsafe extern "C" fn __wine_register_resources_new() -> HRESULT {
    register_all(image_base(), TRUE)
}

#[no_mangle]
pub unsafe extern "C" fn __wine_unregister_resources_new() -> HRESULT {
    register_all(image_base(), FALSE)
}
