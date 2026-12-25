use crate::msi::action::msi_get_component_action;
use core::sync::atomic::{AtomicPtr, Ordering};
use crate::msi::action::msi_get_loaded_feature;
use crate::msi::action::msi_get_loaded_file;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_06CE3B723CD4: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0031, 0x002E, 0x0034, 0x0033, 0x0032, 0x0032, 0x0000];
pub static RUSTCONV_WSTR_07133D0D3B1D: [u16; 33] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D,
    0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0047, 0x006C, 0x006F, 0x0062,
    0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_135203996591: [u16; 23] = [
    0x004Du16, 0x0073, 0x0069, 0x0055, 0x006E, 0x0070, 0x0075, 0x0062, 0x006C, 0x0069,
    0x0073, 0x0068, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_2968A8384EC9: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0030, 0x002E, 0x0033, 0x0037, 0x0030, 0x0035, 0x0000];
pub static RUSTCONV_WSTR_2D600709D440: [u16; 13] = [
    0x005Cu16, 0x006D, 0x0073, 0x0063, 0x006F, 0x0072, 0x0065, 0x0065, 0x002E, 0x0064,
    0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_2DFBBF5C3AD0: [u16; 41] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0041,
    0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C,
    0x0000,
];
pub static RUSTCONV_WSTR_32434DC5B0F7: [u16; 2] = [0x002Cu16, 0x0000];
pub static RUSTCONV_WSTR_3C40C364AEC0: [u16; 11] = [
    0x0076u16, 0x0032, 0x002E, 0x0030, 0x002E, 0x0035, 0x0030, 0x0037, 0x0032, 0x0037,
    0x0000,
];
pub static RUSTCONV_WSTR_5842F9B403C0: [u16; 27] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D,
    0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_5BD25A4C97C7: [u16; 28] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073,
    0x005C, 0x0047, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_6B04803ED4D0: [u16; 11] = [
    0x0076u16, 0x0034, 0x002E, 0x0030, 0x002E, 0x0033, 0x0030, 0x0033, 0x0031, 0x0039,
    0x0000,
];
pub static RUSTCONV_WSTR_6C579D99B758: [u16; 54] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0073, 0x0069, 0x0041, 0x0073,
    0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x0060, 0x0020, 0x0057, 0x0048,
    0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043, 0x006F, 0x006D, 0x0070, 0x006F,
    0x006E, 0x0065, 0x006E, 0x0074, 0x005F, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027,
    0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_7E95E8427FF4: [u16; 8] = [0x0025u16, 0x0073, 0x003D, 0x0022, 0x0025, 0x0073, 0x0022, 0x0000];
pub static RUSTCONV_WSTR_805E45FC9925: [u16; 22] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C,
    0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073,
    0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_8787715B70EF: [u16; 46] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062,
    0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_9773654AA6CF: [u16; 5] = [0x006Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C27AFAFE4601: [u16; 21] = [
    0x004Du16, 0x0073, 0x0069, 0x0050, 0x0075, 0x0062, 0x006C, 0x0069, 0x0073, 0x0068,
    0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_C5AACCF045AB: [u16; 47] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0041,
    0x0073, 0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0069, 0x0065, 0x0073, 0x005C,
    0x0047, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_D4FC9152F41D: [u16; 58] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0073, 0x0069, 0x0041, 0x0073,
    0x0073, 0x0065, 0x006D, 0x0062, 0x006C, 0x0079, 0x004E, 0x0061, 0x006D, 0x0065,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0043,
    0x006F, 0x006D, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074, 0x005F, 0x0060,
    0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_DFE522255E55: [u16; 11] = [
    0x0066u16, 0x0075, 0x0073, 0x0069, 0x006F, 0x006E, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
pub static RUSTCONV_WSTR_FDAEA842648D: [u16; 52] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049,
    0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0033, 0x0032, 0x0041, 0x0073, 0x0073, 0x0065, 0x006D, 0x0062,
    0x006C, 0x0069, 0x0065, 0x0073, 0x005C, 0x0047, 0x006C, 0x006F, 0x0062, 0x0061,
    0x006C, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_0A34A2FCEB1B: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0032, 0x002E, 0x0034, 0x0033, 0x0032, 0x0032, 0x0000];
pub static RUSTCONV_C2R_WSTR_2968A8384EC9: [u16; 10] = [0x0076u16, 0x0031, 0x002E, 0x0030, 0x002E, 0x0033, 0x0037, 0x0030, 0x0035, 0x0000];
pub static RUSTCONV_C2R_WSTR_3C40C364AEC0: [u16; 11] = [
    0x0076u16, 0x0032, 0x002E, 0x0030, 0x002E, 0x0035, 0x0030, 0x0037, 0x0032, 0x0037,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_6B04803ED4D0: [u16; 11] = [
    0x0076u16, 0x0034, 0x002E, 0x0030, 0x002E, 0x0033, 0x0030, 0x0033, 0x0031, 0x0039,
    0x0000,
];

/// Each `cache_net`/`clr_version` slot's runtime name, as GetFileVersion reports it.
static CLR_VERSION_NAMES: [&[u16]; 4] = [
    &RUSTCONV_C2R_WSTR_2968A8384EC9,
    &RUSTCONV_C2R_WSTR_0A34A2FCEB1B,
    &RUSTCONV_C2R_WSTR_3C40C364AEC0,
    &RUSTCONV_C2R_WSTR_6B04803ED4D0,
];

/// The runtime each fusion.dll is shimmed from, in CLR_VERSION order. v1.1 loads as
/// "v1.1.4322" although GetFileVersion names it "v1.2.4322", as in the C.
static SHIM_VERSIONS: [&[u16]; 4] = [
    &RUSTCONV_WSTR_2968A8384EC9,
    &RUSTCONV_WSTR_06CE3B723CD4,
    &RUSTCONV_WSTR_3C40C364AEC0,
    &RUSTCONV_WSTR_6B04803ED4D0,
];

// WINE_DEFAULT_DEBUG_CHANNEL(msi): declares the default debug channel for this file.

#[repr(C)]
pub struct assembly_name {
    pub count: DWORD,
    pub index: UINT,
    pub attrs: *mut *mut WCHAR,
}

const msidbAssemblyAttributesWin32: DWORD = 1;

type RawProc = *mut core::ffi::c_void;
type GetFileVersionFn = unsafe extern "system" fn(*const WCHAR, *mut WCHAR, DWORD, *mut DWORD) -> HRESULT;
type CreateAssemblyNameObjectFn =
    unsafe extern "system" fn(*mut *mut IAssemblyName, *const WCHAR, DWORD, *mut core::ffi::c_void) -> HRESULT;
type CreateAssemblyEnumFn = unsafe extern "system" fn(
    *mut *mut IAssemblyEnum,
    *mut IUnknown,
    *mut IAssemblyName,
    DWORD,
    *mut core::ffi::c_void,
) -> HRESULT;
type CreateAssemblyCacheFn = unsafe extern "system" fn(*mut *mut IAssemblyCache, DWORD) -> HRESULT;
type LoadLibraryShimFn =
    unsafe extern "system" fn(*const WCHAR, *const WCHAR, *mut core::ffi::c_void, *mut HMODULE) -> HRESULT;

/// The fusion/mscoree state, process-wide (Wine 138d9da3 moved it off MSIPACKAGE so
/// MSI_GetComponentPath can resolve a .NET assembly with no package open). The MSIPACKAGE
/// fields it replaced stay in the struct, dead: msipriv.h is still shared with the C
/// grammars, so dropping them is a layout change for a later regen.
///
/// Atomics, not `static mut`. Two packages initialising at once each publish with a
/// compare-exchange and the loser releases its copy. Wine's plain globals leak or
/// double-free in that race.
struct Fusion {
    hfusion: [AtomicPtr<core::ffi::c_void>; 4],
    hmscoree: AtomicPtr<core::ffi::c_void>,
    get_file_version: AtomicPtr<core::ffi::c_void>,
    create_assembly_name_object: AtomicPtr<core::ffi::c_void>,
    create_assembly_enum: AtomicPtr<core::ffi::c_void>,
    cache_net: [AtomicPtr<IAssemblyCache>; 4],
    cache_sxs: AtomicPtr<IAssemblyCache>,
}

static FUSION: Fusion = Fusion {
    hfusion: [const { AtomicPtr::new(core::ptr::null_mut()) }; 4],
    hmscoree: AtomicPtr::new(core::ptr::null_mut()),
    get_file_version: AtomicPtr::new(core::ptr::null_mut()),
    create_assembly_name_object: AtomicPtr::new(core::ptr::null_mut()),
    create_assembly_enum: AtomicPtr::new(core::ptr::null_mut()),
    cache_net: [const { AtomicPtr::new(core::ptr::null_mut()) }; 4],
    cache_sxs: AtomicPtr::new(core::ptr::null_mut()),
};

/// Installs `new` into an empty slot. False means another thread won the race, and the
/// caller must release `new`.
fn publish<T>(slot: &AtomicPtr<T>, new: *mut T) -> bool {
    slot.compare_exchange(core::ptr::null_mut(), new, Ordering::AcqRel, Ordering::Acquire).is_ok()
}

/// GetProcAddress with a null module looks the name up in the EXE. The C passed a null
/// hmscoree when mscoree was absent; this answers null instead.
/// (A macro rather than a fn so it adds no unsafe surface: it expands inside the
/// callers' unsafe bodies.)
macro_rules! proc_address {
    ($module:expr, $name:expr) => {{
        let module: *mut core::ffi::c_void = $module;
        if module.is_null() {
            core::ptr::null_mut::<core::ffi::c_void>()
        } else {
            core::mem::transmute::<FARPROC, RawProc>(GetProcAddress(
                module as HINSTANCE,
                ($name as &core::ffi::CStr).as_ptr() as LPCSTR,
            ))
        }
    }};
}

unsafe extern "C" fn load_fusion_dlls() {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let len = GetSystemDirectoryW(path.as_mut_ptr(), MAX_PATH) as usize;
    // On failure the C appended to an unset prefix. A result too long for the suffix
    // would also have overflowed `path`.
    if len == 0 || len + RUSTCONV_WSTR_2D600709D440.len() > path.len() {
        return;
    }
    lstrcpyW(path.as_mut_ptr().add(len), RUSTCONV_WSTR_2D600709D440.as_ptr());

    let mut hmscoree = FUSION.hmscoree.load(Ordering::Acquire);
    if hmscoree.is_null() {
        let loaded = LoadLibraryW(path.as_ptr()) as *mut core::ffi::c_void;
        if loaded.is_null() {
            return;
        }
        if !publish(&FUSION.hmscoree, loaded) {
            FreeLibrary(loaded as HMODULE);
        }
        hmscoree = FUSION.hmscoree.load(Ordering::Acquire);
    }
    let raw = proc_address!(hmscoree, c"LoadLibraryShim");
    if raw.is_null() {
        // only the thread that clears the slot frees the module
        if FUSION
            .hmscoree
            .compare_exchange(hmscoree, core::ptr::null_mut(), Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            FreeLibrary(hmscoree as HMODULE);
        }
        return;
    }
    let shim: LoadLibraryShimFn = core::mem::transmute(raw);

    for (slot, version) in FUSION.hfusion.iter().zip(SHIM_VERSIONS) {
        if !slot.load(Ordering::Acquire).is_null() {
            continue;
        }
        let mut module: HMODULE = core::ptr::null_mut();
        shim(RUSTCONV_WSTR_DFE522255E55.as_ptr(), version.as_ptr(), core::ptr::null_mut(), &mut module);
        if !module.is_null() && !publish(slot, module as *mut core::ffi::c_void) {
            FreeLibrary(module);
        }
    }
}

unsafe extern "C" fn init_assembly_caches() -> BOOL {
    if FUSION.cache_sxs.load(Ordering::Acquire).is_null() {
        let mut cache: *mut IAssemblyCache = core::ptr::null_mut();
        if CreateAssemblyCache(&mut cache, 0 as DWORD) != S_OK {
            return FALSE as BOOL;
        }
        if !publish(&FUSION.cache_sxs, cache) {
            IAssemblyCache_Release(cache);
        }
    }

    load_fusion_dlls();
    let hmscoree = FUSION.hmscoree.load(Ordering::Acquire);
    /* missing from v1.0.3705 */
    FUSION.get_file_version.store(proc_address!(hmscoree, c"GetFileVersion"), Ordering::Release);

    for (i, slot) in FUSION.hfusion.iter().enumerate() {
        let module = slot.load(Ordering::Acquire);
        if module.is_null() || !FUSION.cache_net[i].load(Ordering::Acquire).is_null() {
            continue;
        }
        // The C called through this pointer unchecked: a fusion.dll without the export crashed.
        let create = proc_address!(module, c"CreateAssemblyCache");
        if !create.is_null() {
            let create: CreateAssemblyCacheFn = core::mem::transmute(create);
            let mut cache: *mut IAssemblyCache = core::ptr::null_mut();
            create(&mut cache, 0 as DWORD);
            if !cache.is_null() && !publish(&FUSION.cache_net[i], cache) {
                IAssemblyCache_Release(cache);
            }
        }
        if i == CLR_VERSION_V40 as usize {
            FUSION
                .create_assembly_name_object
                .store(proc_address!(module, c"CreateAssemblyNameObject"), Ordering::Release);
            FUSION.create_assembly_enum.store(proc_address!(module, c"CreateAssemblyEnum"), Ordering::Release);
        }
    }
    TRUE as BOOL
}

/// Runs at DLL_PROCESS_DETACH (msi_main.rs), not per package: the caches are process-wide.
#[no_mangle]
pub unsafe extern "C" fn msi_destroy_assembly_caches() {
    for slot in FUSION.cache_net.iter().chain(core::iter::once(&FUSION.cache_sxs)) {
        let cache = slot.swap(core::ptr::null_mut(), Ordering::AcqRel);
        if !cache.is_null() {
            IAssemblyCache_Release(cache);
        }
    }
    for f in [&FUSION.get_file_version, &FUSION.create_assembly_name_object, &FUSION.create_assembly_enum] {
        f.store(core::ptr::null_mut(), Ordering::Release);
    }
    for slot in FUSION.hfusion.iter().chain(core::iter::once(&FUSION.hmscoree)) {
        let module = slot.swap(core::ptr::null_mut(), Ordering::AcqRel);
        if !module.is_null() {
            FreeLibrary(module as HMODULE);
        }
    }
}

/// .NET 4 has its own cache. Older assemblies go to the newest pre-4 runtime present
/// (Wine ee6edca4), instead of failing when their exact runtime is missing.
fn get_net_cache(version: clr_version) -> *mut IAssemblyCache {
    if version == CLR_VERSION_V40 {
        return FUSION.cache_net[CLR_VERSION_V40 as usize].load(Ordering::Acquire);
    }
    (CLR_VERSION_V10 as usize..=CLR_VERSION_V20 as usize)
        .rev()
        .map(|i| FUSION.cache_net[i].load(Ordering::Acquire))
        .find(|c| !c.is_null())
        .unwrap_or(core::ptr::null_mut())
}

unsafe extern "C" fn get_assembly_record(package: *mut MSIPACKAGE, comp: *const WCHAR) -> *mut MSIRECORD {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT = 0;

    r = MSI_OpenQuery((*package).db, core::ptr::addr_of_mut!(view), RUSTCONV_WSTR_6C579D99B758.as_ptr(), comp);
    if r != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    r = MSI_ViewExecute(view, core::ptr::null_mut());
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return core::ptr::null_mut();
    }
    r = MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec));
    if r != ERROR_SUCCESS {
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return core::ptr::null_mut();
    }
    if (MSI_RecordGetString(rec, 4)).is_null() {
        TRACE!("component is a global assembly\n");
    }

    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return rec;
}

unsafe extern "C" fn get_assembly_name_attribute(rec: *mut MSIRECORD, param: LPVOID) -> UINT {
    let name: *mut assembly_name = param as *mut assembly_name;
    let attr: *const WCHAR = MSI_RecordGetString(rec, 2 as UINT);
    let value: *const WCHAR = MSI_RecordGetString(rec, 3 as UINT);
    let mut len: core::ffi::c_int = lstrlenW(RUSTCONV_WSTR_7E95E8427FF4.as_ptr())
        + lstrlenW(attr as LPCWSTR)
        + lstrlenW(value as LPCWSTR);

    *(*name).attrs.offset((*name).index as isize) =
        malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()))
            as *mut WCHAR;
    if (*(*name).attrs.offset((*name).index as isize)).is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    if wcsicmp(attr as *const u16, RUSTCONV_WSTR_9773654AA6CF.as_ptr()) == 0 {
        let fresh16 = (*name).index;
        (*name).index = (*name).index.wrapping_add(1);
        lstrcpyW(
            *(*name).attrs.offset(fresh16 as isize) as LPWSTR,
            value as LPCWSTR,
        );
    } else {
        let fresh17 = (*name).index;
        (*name).index = (*name).index.wrapping_add(1);
        swprintf(
            *(*name).attrs.offset(fresh17 as isize) as *mut u16,
            len as usize,
            RUSTCONV_WSTR_7E95E8427FF4.as_ptr(),
            attr,
            value,
        );
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn get_assembly_display_name(
    db: *mut MSIDATABASE,
    comp: *const WCHAR,
    assembly: *mut MSIASSEMBLY,
) -> *mut WCHAR {
    let mut name: assembly_name = assembly_name {
        count: 0,
        index: 0,
        attrs: core::ptr::null_mut(),
    };
    let mut display_name: *mut WCHAR = core::ptr::null_mut();
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut len: ::core::ffi::c_int = 0;

    r = MSI_OpenQuery(
        db,
        core::ptr::addr_of_mut!(view),
        RUSTCONV_WSTR_D4FC9152F41D.as_ptr(),
        comp,
    );
    if r != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    name.count = 0;
    name.index = 0;
    name.attrs = core::ptr::null_mut();
    MSI_IterateRecords(
        view,
        core::ptr::addr_of_mut!(name.count),
        None,
        core::ptr::null_mut(),
    );

    'done: {
        if name.count == 0 {
            break 'done;
        }

        name.attrs = malloc(
            (name.count as size_t).wrapping_mul(::core::mem::size_of::<*mut WCHAR>() as size_t),
        ) as *mut *mut WCHAR;
        if name.attrs.is_null() {
            break 'done;
        }

        MSI_IterateRecords(
            view,
            core::ptr::null_mut::<DWORD>(),
            Some(
                get_assembly_name_attribute
                    as unsafe extern "C" fn(*mut MSIRECORD, LPVOID) -> UINT,
            ),
            core::ptr::addr_of_mut!(name) as LPVOID,
        );

        len = 0;
        i = 0;
        while (i as DWORD) < name.count {
            len += lstrlenW(*name.attrs.offset(i as isize) as LPCWSTR)
                + 1;
            i = i.wrapping_add(1);
        }

        display_name = malloc(
            ((len + 1) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if !display_name.is_null() {
            *display_name.offset(0 as isize) = 0;
            i = 0;
            while (i as DWORD) < name.count {
                lstrcatW(display_name, *name.attrs.offset(i as isize) as LPCWSTR);
                if (i as DWORD) < name.count.wrapping_sub(1 as DWORD) {
                    lstrcatW(display_name, RUSTCONV_WSTR_32434DC5B0F7.as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    if !name.attrs.is_null() {
        i = 0;
        while (i as DWORD) < name.count {
            free(*name.attrs.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free(name.attrs as *mut ::core::ffi::c_void);
    }
    return display_name;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_assembly_path(displayname: *const WCHAR) -> *mut WCHAR {
    let mut hr: HRESULT;
    let mut info: ASSEMBLY_INFO = core::mem::zeroed();
    let mut cache: *mut IAssemblyCache;

    if init_assembly_caches() == 0 {
        return core::ptr::null_mut();
    }
    cache = FUSION.cache_net[CLR_VERSION_V40 as usize].load(Ordering::Acquire);
    if cache.is_null() {
        return core::ptr::null_mut();
    }

    memset(
        core::ptr::addr_of_mut!(info) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<ASSEMBLY_INFO>() as usize,
    );
    info.cbAssemblyInfo = core::mem::size_of::<ASSEMBLY_INFO>() as ULONG;
    hr = IAssemblyCache_QueryAssemblyInfo(
        cache,
        0 as DWORD,
        displayname as LPCWSTR,
        core::ptr::addr_of_mut!(info),
    );
    if hr != E_NOT_SUFFICIENT_BUFFER as HRESULT {
        return core::ptr::null_mut();
    }

    info.pszCurrentAssemblyPathBuf =
        malloc((info.cchBuf as usize).wrapping_mul(core::mem::size_of::<WCHAR>()))
            as *mut WCHAR;
    if info.pszCurrentAssemblyPathBuf.is_null() {
        return core::ptr::null_mut();
    }

    hr = IAssemblyCache_QueryAssemblyInfo(
        cache,
        0 as DWORD,
        displayname as LPCWSTR,
        core::ptr::addr_of_mut!(info),
    );
    if hr < 0 as HRESULT {
        free(info.pszCurrentAssemblyPathBuf as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    info.pszCurrentAssemblyPathBuf
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_assembly_enum(displayname: *const WCHAR) -> *mut IAssemblyEnum {
    let mut hr: HRESULT = 0;
    let mut name: *mut IAssemblyName = core::ptr::null_mut();
    let mut ret: *mut IAssemblyEnum = core::ptr::null_mut();
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;

    if init_assembly_caches() == 0 {
        return core::ptr::null_mut();
    }
    let create_name = FUSION.create_assembly_name_object.load(Ordering::Acquire);
    let create_enum = FUSION.create_assembly_enum.load(Ordering::Acquire);
    if create_name.is_null() || create_enum.is_null() {
        return core::ptr::null_mut();
    }
    let create_name: CreateAssemblyNameObjectFn = core::mem::transmute(create_name);
    let create_enum: CreateAssemblyEnumFn = core::mem::transmute(create_enum);

    hr = create_name(
        core::ptr::addr_of_mut!(name),
        displayname,
        CANOF_PARSE_DISPLAY_NAME as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return core::ptr::null_mut();
    }

    hr = IAssemblyName_GetName(
        name,
        core::ptr::addr_of_mut!(len),
        core::ptr::null_mut(),
    );
    if hr != E_NOT_SUFFICIENT_BUFFER || {
        str = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        str.is_null()
    } {
        IAssemblyName_Release(name);
        return core::ptr::null_mut();
    }

    hr = IAssemblyName_GetName(name, core::ptr::addr_of_mut!(len), str);
    IAssemblyName_Release(name);
    if hr < 0 {
        free(str as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    hr = create_name(
        core::ptr::addr_of_mut!(name),
        str,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    free(str as *mut core::ffi::c_void);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    hr = create_enum(
        core::ptr::addr_of_mut!(ret),
        core::ptr::null_mut(),
        name,
        ASM_CACHE_GAC as DWORD,
        core::ptr::null_mut(),
    );
    IAssemblyName_Release(name);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_load_assembly(package: *mut MSIPACKAGE, comp: *mut MSICOMPONENT) -> *mut MSIASSEMBLY {
    let mut rec: *mut MSIRECORD;
    let mut a: *mut MSIASSEMBLY;

    rec = get_assembly_record(package, (*comp).Component as *const WCHAR);
    if rec.is_null() {
        return core::ptr::null_mut();
    }
    a = calloc(1, (core::mem::size_of::<MSIASSEMBLY>()) as _) as *mut MSIASSEMBLY;
    if a.is_null() {
        msiobj_release(&raw mut (*rec).hdr);
        return core::ptr::null_mut();
    }
    (*a).feature = wcsdup(MSI_RecordGetString(rec, 2) as *const wchar_t) as LPWSTR;

    (*a).manifest = wcsdup(MSI_RecordGetString(rec, 3) as *const wchar_t) as LPWSTR;

    (*a).application = wcsdup(MSI_RecordGetString(rec, 4) as *const wchar_t) as LPWSTR;

    (*a).attributes = MSI_RecordGetInteger(rec, 5) as DWORD;

    (*a).display_name = get_assembly_display_name((*package).db, (*comp).Component as *const WCHAR, a) as LPWSTR;
    if (*a).display_name.is_null() {
        WARN!("can't get display name\n");
        msiobj_release(&raw mut (*rec).hdr);
        free((*a).feature as *mut core::ffi::c_void);
        free((*a).manifest as *mut core::ffi::c_void);
        free((*a).application as *mut core::ffi::c_void);
        free(a as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }

    msiobj_release(&raw mut (*rec).hdr);
    return a;
}

unsafe extern "C" fn get_clr_version(mut filename: *const WCHAR) -> clr_version {
    let mut len: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut version: clr_version = CLR_VERSION_V11;
    let mut strW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let get_file_version = FUSION.get_file_version.load(Ordering::Acquire);
    if get_file_version.is_null() {
        return CLR_VERSION_V10;
    }
    let get_file_version: GetFileVersionFn = core::mem::transmute(get_file_version);
    hr = get_file_version(
        filename,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as DWORD,
        &raw mut len,
    );
    if hr != E_NOT_SUFFICIENT_BUFFER {
        return CLR_VERSION_V11;
    }
    strW = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if !strW.is_null() {
        hr = get_file_version(filename, strW, len, &raw mut len);
        if hr == S_OK {
            let mut i: UINT = 0;
            i = 0 as UINT;
            while i < CLR_VERSION_MAX as UINT {
                if wcscmp(strW, CLR_VERSION_NAMES[i as usize].as_ptr()) == 0 {
                    version = i as clr_version;
                }
                i = i.wrapping_add(1);
            }
        }
        free(strW as *mut ::core::ffi::c_void);
    }
    return version;
}
#[no_mangle]
pub unsafe extern "C" fn msi_install_assembly(package: *mut MSIPACKAGE, comp: *mut MSICOMPONENT) -> UINT {
    let mut hr: HRESULT;
    let mut manifest: *const WCHAR;
    let mut cache: *mut IAssemblyCache;
    let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut();

    // C: if (!init_assembly_caches(..)). `!` on the int BOOL was a bitwise not: always true.
    if init_assembly_caches() == 0 {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if !(*(*comp).assembly).feature.is_null() {
        feature = msi_get_loaded_feature(package, (*(*comp).assembly).feature as *const WCHAR);
    }

    if !(*assembly).application.is_null() {
        if !feature.is_null() {
            (*feature).Action = INSTALLSTATE_LOCAL;
        }
        return ERROR_SUCCESS as UINT;
    }

    if (*assembly).attributes == msidbAssemblyAttributesWin32 as DWORD {
        // a manifest naming no loaded file was a NULL dereference (Wine 80c7a427)
        let file = msi_get_loaded_file(package, (*assembly).manifest as *const WCHAR);
        if file.is_null() {
            WARN!("no matching file for %s\n", debugstr_w((*assembly).manifest as *const WCHAR));
            return ERROR_FUNCTION_FAILED as UINT;
        }
        manifest = (*file).TargetPath as *const WCHAR;
        cache = FUSION.cache_sxs.load(Ordering::Acquire);
    } else {
        let file = msi_get_loaded_file(package, (*comp).KeyPath as *const WCHAR);
        if file.is_null() {
            WARN!("no matching file for %s\n", debugstr_w((*comp).KeyPath as *const WCHAR));
            return ERROR_FUNCTION_FAILED as UINT;
        }
        manifest = (*file).TargetPath as *const WCHAR;
        cache = get_net_cache(get_clr_version(manifest));
        if cache.is_null() {
            return ERROR_SUCCESS as UINT;
        }
    }

    hr = IAssemblyCache_InstallAssembly(cache, 0, manifest, core::ptr::null());
    if hr != S_OK {
        ERR!(
            "failed to install assembly %s (%#lx)\n",
            debugstr_w(manifest),
            hr
        );
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if !feature.is_null() {
        (*feature).Action = INSTALLSTATE_LOCAL;
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_uninstall_assembly(mut package: *mut MSIPACKAGE, mut comp: *mut MSICOMPONENT) -> UINT {
    let mut hr: HRESULT = 0;
    let mut cache: *mut IAssemblyCache = core::ptr::null_mut::<IAssemblyCache>();
    let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
    let mut feature: *mut MSIFEATURE = core::ptr::null_mut::<MSIFEATURE>();

    if init_assembly_caches() == 0 {
        return ERROR_FUNCTION_FAILED;
    }

    if !(*(*comp).assembly).feature.is_null() {
        feature = msi_get_loaded_feature(package, (*(*comp).assembly).feature as *const WCHAR);
    }

    if !(*assembly).application.is_null() {
        if !feature.is_null() {
            (*feature).Action = INSTALLSTATE_ABSENT;
        }
        return ERROR_SUCCESS;
    }

    if (*assembly).attributes == msidbAssemblyAttributesWin32 {
        cache = FUSION.cache_sxs.load(Ordering::Acquire);
        hr = IAssemblyCache_UninstallAssembly(
            cache,
            0,
            (*assembly).display_name as LPCWSTR,
            core::ptr::null::<FUSION_INSTALL_REFERENCE>(),
            core::ptr::null_mut::<ULONG>(),
        );
        if hr < 0 {
            WARN!("failed to uninstall assembly %#lx\n", hr);
        }
    } else {
        let mut i: u32 = 0;
        i = 0;
        while i < CLR_VERSION_MAX {
            if !((*assembly).clr_version[i as usize] == 0) {
                cache = FUSION.cache_net[i as usize].load(Ordering::Acquire);
                if !cache.is_null() {
                    hr = IAssemblyCache_UninstallAssembly(
                        cache,
                        0,
                        (*assembly).display_name as LPCWSTR,
                        core::ptr::null::<FUSION_INSTALL_REFERENCE>(),
                        core::ptr::null_mut::<ULONG>(),
                    );
                    if hr < 0 {
                        WARN!("failed to uninstall assembly %#lx\n", hr);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }

    if !feature.is_null() {
        (*feature).Action = INSTALLSTATE_ABSENT;
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn build_local_assembly_path(filename: *const WCHAR) -> *mut WCHAR {
    let mut i: UINT = 0;
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    ret = malloc(
        (wcslen(filename) as usize + 1)
            * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    i = 0 as UINT;
    while *filename.offset(i as isize) != 0 {
        if *filename.offset(i as isize) == '\\' as WCHAR || *filename.offset(i as isize) == '/' as WCHAR {
            *ret.offset(i as isize) = '|' as WCHAR;
        } else {
            *ret.offset(i as isize) = *filename.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    *ret.offset(i as isize) = 0 as WCHAR;
    return ret;
}

unsafe extern "C" fn open_assemblies_key(
    mut context: UINT,
    mut win32: BOOL,
    mut hkey: *mut HKEY,
) -> LONG {
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *const u16 = core::ptr::null();
    if context == MSIINSTALLCONTEXT_MACHINE {
        root = HKEY_CLASSES_ROOT;
        if win32 != 0 {
            path = RUSTCONV_WSTR_5842F9B403C0.as_ptr();
        } else {
            path = RUSTCONV_WSTR_805E45FC9925.as_ptr();
        }
    } else {
        root = HKEY_CURRENT_USER;
        if win32 != 0 {
            path = RUSTCONV_WSTR_8787715B70EF.as_ptr();
        } else {
            path = RUSTCONV_WSTR_2DFBBF5C3AD0.as_ptr();
        }
    }
    return RegCreateKeyW(root, path, hkey as *mut HKEY) as LONG;
}

unsafe extern "C" fn open_local_assembly_key(context: UINT, win32: BOOL, filename: *const WCHAR, hkey: *mut HKEY) -> LONG {
    let mut res: LONG;
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *mut WCHAR;

    path = build_local_assembly_path(filename);
    if path.is_null() {
        return ERROR_OUTOFMEMORY as LONG;
    }

    res = open_assemblies_key(context, win32, core::ptr::addr_of_mut!(root));
    if res != 0 {
        free(path as *mut core::ffi::c_void);
        return res;
    }
    res = RegCreateKeyW(root, path as *const WCHAR, hkey) as LONG;
    RegCloseKey(root);
    free(path as *mut core::ffi::c_void);
    return res;
}

unsafe extern "C" fn delete_local_assembly_key(mut context: UINT, mut win32: BOOL, mut filename: *const WCHAR) -> LONG {
    let mut res: LONG;
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *mut WCHAR;

    path = build_local_assembly_path(filename);
    if path.is_null() {
        return ERROR_OUTOFMEMORY as LONG;
    }

    res = open_assemblies_key(context, win32, core::ptr::addr_of_mut!(root));
    if res != 0 {
        free(path as *mut ::core::ffi::c_void);
        return res;
    }
    res = RegDeleteKeyW(root, path as *const WCHAR) as LONG;
    RegCloseKey(root);
    free(path as *mut ::core::ffi::c_void);
    return res;
}

unsafe extern "C" fn open_global_assembly_key(
    mut context: UINT,
    mut win32: BOOL,
    mut hkey: *mut HKEY,
) -> LONG {
    let mut root: HKEY = core::ptr::null_mut();
    let mut path: *const WCHAR = core::ptr::null();
    if context == MSIINSTALLCONTEXT_MACHINE {
        root = HKEY_CLASSES_ROOT;
        if win32 != 0 {
            path = RUSTCONV_WSTR_07133D0D3B1D.as_ptr();
        } else {
            path = RUSTCONV_WSTR_5BD25A4C97C7.as_ptr();
        }
    } else {
        root = HKEY_CURRENT_USER;
        if win32 != 0 {
            path = RUSTCONV_WSTR_FDAEA842648D.as_ptr();
        } else {
            path = RUSTCONV_WSTR_C5AACCF045AB.as_ptr();
        }
    }
    return RegCreateKeyW(root, path, hkey as PHKEY) as LONG;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_MsiPublishAssemblies(mut package: *mut MSIPACKAGE) -> UINT {
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();

    if (*package).script as i32 == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_C27AFAFE4601.as_ptr());
    }

    // C: list_count(&package->features) >= 2
    let has_several_features = {
        let head = core::ptr::addr_of_mut!((*package).features);
        let first = (*head).next;
        first != head && (*first).next != head
    };

    comp = ((*package).components.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSICOMPONENT, entry) as isize))
        as *mut MSICOMPONENT;
    while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*package).components) {
        'body: {
            let mut res: LONG = 0;
            let mut hkey: HKEY = core::ptr::null_mut();
            let mut guid: GUID = core::mem::zeroed();
            let mut size: DWORD = 0;
            let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
            let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
            let mut win32: BOOL = 0;

            if assembly.is_null() || (*comp).ComponentId.is_null() {
                break 'body;
            }

            (*comp).Action = msi_get_component_action(package, comp);
            if (*comp).Action as i32 != INSTALLSTATE_LOCAL {
                break 'body;
            }

            // The descriptor is <product><feature>'>'<component>, double-NUL for REG_MULTI_SZ.
            // With two or more features the feature must be named, or
            // MsiProvideAssembly can't tell which one to install (Wine db8f8967). The C
            // value had only one NUL, an unterminated REG_MULTI_SZ.
            let feature: *const WCHAR = if has_several_features && !(*assembly).feature.is_null() {
                (*assembly).feature as *const WCHAR
            } else {
                core::ptr::null()
            };
            let feature_len: usize = if feature.is_null() { 0 } else { wcslen(feature) as usize };
            let buffer_len: usize = 20 + feature_len + 1 + 20 + 2;
            size = (buffer_len * core::mem::size_of::<WCHAR>()) as DWORD;
            let buffer = malloc(size as usize) as *mut WCHAR;
            if buffer.is_null() {
                return ERROR_OUTOFMEMORY as UINT;
            }
            let mut i: usize = 0;
            CLSIDFromString((*package).ProductCode as LPCOLESTR, core::ptr::addr_of_mut!(guid));
            encode_base85_guid(core::ptr::addr_of_mut!(guid), buffer);
            i += 20;
            if !feature.is_null() {
                memcpy(
                    buffer.add(i) as *mut core::ffi::c_void,
                    feature as *const core::ffi::c_void,
                    feature_len * core::mem::size_of::<WCHAR>(),
                );
                i += feature_len;
            }
            *buffer.add(i) = '>' as WCHAR;
            i += 1;
            CLSIDFromString((*comp).ComponentId as LPCOLESTR, core::ptr::addr_of_mut!(guid));
            encode_base85_guid(core::ptr::addr_of_mut!(guid), buffer.add(i));
            i += 20;
            *buffer.add(i) = 0;
            *buffer.add(i + 1) = 0;
            debug_assert!(i + 2 == buffer_len);

            win32 = ((*assembly).attributes & msidbAssemblyAttributesWin32) as BOOL;
            if !(*assembly).application.is_null() {
                let mut file: *mut MSIFILE =
                    msi_get_loaded_file(package, (*assembly).application);
                if file.is_null() {
                    WARN!(
                        "no matching file %s for local assembly\n",
                        debugstr_w((*assembly).application as *const WCHAR)
                    );
                    free(buffer as *mut core::ffi::c_void);
                    break 'body;
                }
                res = open_local_assembly_key(
                    (*package).Context as UINT,
                    win32,
                    (*file).TargetPath as *const WCHAR,
                    core::ptr::addr_of_mut!(hkey),
                );
                if res != 0 {
                    WARN!("failed to open local assembly key %ld\n", res);
                    free(buffer as *mut core::ffi::c_void);
                    return ERROR_FUNCTION_FAILED;
                }
            } else {
                res = open_global_assembly_key(
                    (*package).Context as UINT,
                    win32,
                    core::ptr::addr_of_mut!(hkey),
                );
                if res != 0 {
                    WARN!("failed to open global assembly key %ld\n", res);
                    free(buffer as *mut core::ffi::c_void);
                    return ERROR_FUNCTION_FAILED;
                }
            }

            res = RegSetValueExW(
                hkey,
                (*assembly).display_name as LPCWSTR,
                0 as DWORD,
                REG_MULTI_SZ as DWORD,
                buffer as *const BYTE,
                size,
            ) as LONG;
            if res != 0 {
                WARN!("failed to set assembly value %ld\n", res);
            }
            RegCloseKey(hkey);
            free(buffer as *mut core::ffi::c_void);

            uirow = MSI_CreateRecord(2);
            MSI_RecordSetStringW(uirow, 2, (*assembly).display_name as LPCWSTR);
            MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
            msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
        }
        comp = ((*comp).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSICOMPONENT, entry) as isize))
            as *mut MSICOMPONENT;
    }
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ACTION_MsiUnpublishAssemblies(mut package: *mut MSIPACKAGE) -> UINT {
    let mut comp: *mut MSICOMPONENT = core::ptr::null_mut();
    if (*package).script == SCRIPT_NONE {
        return msi_schedule_action(package, (SCRIPT_INSTALL) as UINT, RUSTCONV_WSTR_135203996591.as_ptr());
    }
    comp = ((*package).components.next as *mut u8).offset(
        -(core::mem::offset_of!(MSICOMPONENT, entry) as isize),
    ) as *mut MSICOMPONENT;
    while core::ptr::addr_of_mut!((*comp).entry) != core::ptr::addr_of_mut!((*package).components) {
        let mut res: LONG = 0;
        let mut uirow: *mut MSIRECORD = core::ptr::null_mut();
        let mut assembly: *mut MSIASSEMBLY = (*comp).assembly;
        let mut win32: BOOL = 0;
        if !(assembly.is_null() || (*comp).ComponentId.is_null()) {
            (*comp).Action = msi_get_component_action(package, comp);
            if (*comp).Action == INSTALLSTATE_ABSENT {
                win32 = (((*assembly).attributes & msidbAssemblyAttributesWin32 as DWORD) != 0) as BOOL;
                let mut do_ui: bool = true;
                if !(*assembly).application.is_null() {
                    let mut file: *mut MSIFILE =
                        msi_get_loaded_file(package, (*assembly).application);
                    if file.is_null() {
                        WARN!(
                            b"no matching file %s for local assembly\n\0".as_ptr() as *const ::core::ffi::c_char,
                            debugstr_w((*assembly).application)
                        );
                        do_ui = false;
                    } else {
                        res = delete_local_assembly_key(
                            (*package).Context as UINT,
                            win32,
                            (*file).TargetPath as *const WCHAR,
                        );
                        if res != 0 {
                            WARN!(
                                b"failed to delete local assembly key %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
                                res
                            );
                        }
                    }
                } else {
                    let mut hkey: HKEY = core::ptr::null_mut();
                    res = open_global_assembly_key(
                        (*package).Context as UINT,
                        win32,
                        core::ptr::addr_of_mut!(hkey),
                    );
                    if res != 0 {
                        WARN!(
                            b"failed to delete global assembly key %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
                            res
                        );
                    } else {
                        res = RegDeleteValueW(hkey, (*assembly).display_name as LPCWSTR) as LONG;
                        if res != 0 {
                            WARN!(
                                b"failed to delete global assembly value %ld\n\0".as_ptr() as *const ::core::ffi::c_char,
                                res
                            );
                        }
                        RegCloseKey(hkey);
                    }
                }
                if do_ui {
                    uirow = MSI_CreateRecord(2);
                    MSI_RecordSetStringW(uirow, 2, (*assembly).display_name as LPCWSTR);
                    MSI_ProcessMessage(package, INSTALLMESSAGE_ACTIONDATA, uirow);
                    msiobj_release(core::ptr::addr_of_mut!((*uirow).hdr));
                }
            }
        }
        comp = ((*comp).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSICOMPONENT, entry) as isize),
        ) as *mut MSICOMPONENT;
    }
    return ERROR_SUCCESS;
}
