use crate::prelude::*;
// Renamed imports of each symbol's one declaration: a crate export or the island's.
use crate::island::HeapAlloc as cpp_com_HeapAlloc;
use crate::island::HeapFree as cpp_com_HeapFree;
// The crate's own functions: the definition is the declaration.
use crate::wine::pidl::ILClone;
use crate::desktop_folder_tu::SHGetDesktopFolder;
use crate::shell32::CFolderItem::CFolderItem_CreateInstance;
use crate::cfs_folder::DATE;
use crate::def_view_support::IsEqualCLSID;
use crate::shell_link::LCID;
use crate::drv_def_ext::ShellObjectCreator;
use crate::shellcom::USHORT;
use crate::shell32::CEnumIDListBase::CEnumIDListBase_CreateFilteredInstance;
use crate::shell32::CFolder::{CFolder_GetUIObjectFromVariant, HRESULT_FROM_WIN32_ERROR_NO_DATA};
use crate::shell32::CFolderItemVerbs::{CFolderItemVerbs_CreateInstance, CFolderItemVerbs_InitFromContextMenu_body};
use crate::shell32::folderitemverbs_support::ShellIContextMenu;
use crate::shell32::prop::VT_DISPATCH;
use crate::shell32::sdk_consts::CMIC_MASK_UNICODE;
use crate::shell32::utils::SHELL_DisplayNameOf;
use crate::shell_link::CMINVOKECOMMANDINFOEX;
use crate::shellutils::SHILClone;
// Deterministic from shldisp.h
#[repr(C)]
pub struct FolderItems {
    pub lpVtbl: *const FolderItemsVtbl,
}
#[repr(C)]
pub struct FolderItemsVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut FolderItems, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut FolderItems) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut FolderItems) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut FolderItems, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut FolderItems, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut FolderItems, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut FolderItems, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub get_Count: unsafe extern "system" fn(This: *mut FolderItems, plCount: *mut LONG) -> HRESULT,
    pub get_Application: unsafe extern "system" fn(This: *mut FolderItems, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Parent: unsafe extern "system" fn(This: *mut FolderItems, ppid: *mut *mut IDispatch) -> HRESULT,
    pub Item: unsafe extern "system" fn(This: *mut FolderItems, index: VARIANT, ppid: *mut *mut FolderItem) -> HRESULT,
    pub _NewEnum: unsafe extern "system" fn(This: *mut FolderItems, ppunk: *mut *mut IUnknown) -> HRESULT,
}
extern "C" {
    pub static IID_FolderItems: IID;
}

// Deterministic from oaidl.h
#[repr(C)]
pub struct IDispatch {
    pub lpVtbl: *const IDispatchVtbl,
}
#[repr(C)]
pub struct IDispatchVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut IDispatch, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IDispatch) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IDispatch) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut IDispatch, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut IDispatch, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut IDispatch, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut IDispatch, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
}
extern "C" {
    pub static IID_IDispatch: IID;
}

// Deterministic from oaidl.h
#[repr(C)]
pub struct ITypeInfo {
    pub lpVtbl: *const ITypeInfoVtbl,
}
#[repr(C)]
pub struct ITypeInfoVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut ITypeInfo, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITypeInfo) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITypeInfo) -> ULONG,
    pub GetTypeAttr: unsafe extern "system" fn(This: *mut ITypeInfo, ppTypeAttr: *mut *mut TYPEATTR) -> HRESULT,
    pub GetTypeComp: unsafe extern "system" fn(This: *mut ITypeInfo, ppTComp: *mut *mut ITypeComp) -> HRESULT,
    pub GetFuncDesc: unsafe extern "system" fn(This: *mut ITypeInfo, index: UINT, ppFuncDesc: *mut *mut FUNCDESC) -> HRESULT,
    pub GetVarDesc: unsafe extern "system" fn(This: *mut ITypeInfo, index: UINT, ppVarDesc: *mut *mut VARDESC) -> HRESULT,
    pub GetNames: unsafe extern "system" fn(This: *mut ITypeInfo, memid: MEMBERID, rgBstrNames: *mut BSTR, cMaxNames: UINT, pcNames: *mut UINT) -> HRESULT,
    pub GetRefTypeOfImplType: unsafe extern "system" fn(This: *mut ITypeInfo, index: UINT, pRefType: *mut HREFTYPE) -> HRESULT,
    pub GetImplTypeFlags: unsafe extern "system" fn(This: *mut ITypeInfo, index: UINT, pImplTypeFlags: *mut INT) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub GetDocumentation: unsafe extern "system" fn(This: *mut ITypeInfo, memid: MEMBERID, pBstrName: *mut BSTR, pBstrDocString: *mut BSTR, pdwHelpContext: *mut DWORD, pBstrHelpFile: *mut BSTR) -> HRESULT,
    pub GetDllEntry: unsafe extern "system" fn(This: *mut ITypeInfo, memid: MEMBERID, invKind: INVOKEKIND, pBstrDllName: *mut BSTR, pBstrName: *mut BSTR, pwOrdinal: *mut WORD) -> HRESULT,
    pub GetRefTypeInfo: unsafe extern "system" fn(This: *mut ITypeInfo, hRefType: HREFTYPE, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub AddressOfMember: unsafe extern "system" fn(This: *mut ITypeInfo, memid: MEMBERID, invKind: INVOKEKIND, ppv: *mut PVOID) -> HRESULT,
    pub CreateInstance: unsafe extern "system" fn(This: *mut ITypeInfo, pUnkOuter: *mut IUnknown, riid: REFIID, ppvObj: *mut PVOID) -> HRESULT,
    pub GetMops: unsafe extern "system" fn(This: *mut ITypeInfo, memid: MEMBERID, pBstrMops: *mut BSTR) -> HRESULT,
    pub GetContainingTypeLib: unsafe extern "system" fn(This: *mut ITypeInfo, ppTLib: *mut *mut ITypeLib, pIndex: *mut UINT) -> HRESULT,
    pub ReleaseTypeAttr: unsafe extern "system" fn(This: *mut ITypeInfo, pTypeAttr: *mut TYPEATTR) -> core::ffi::c_void,
    pub ReleaseFuncDesc: unsafe extern "system" fn(This: *mut ITypeInfo, pFuncDesc: *mut FUNCDESC) -> core::ffi::c_void,
    pub ReleaseVarDesc: unsafe extern "system" fn(This: *mut ITypeInfo, pVarDesc: *mut VARDESC) -> core::ffi::c_void,
}
extern "C" {
    pub static IID_ITypeInfo: IID;
}

// Deterministic from unknwn.h
#[repr(C)]
pub struct IUnknown {
    pub lpVtbl: *const IUnknownVtbl,
}
#[repr(C)]
pub struct IUnknownVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut IUnknown, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
}
extern "C" {
    pub static IID_IUnknown: IID;
}

// Deterministic from oaidl.h
#[repr(C)]
pub struct ITypeComp {
    pub lpVtbl: *const ITypeCompVtbl,
}
#[repr(C)]
pub struct ITypeCompVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut ITypeComp, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITypeComp) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITypeComp) -> ULONG,
    pub Bind: unsafe extern "system" fn(This: *mut ITypeComp, szName: LPOLESTR, lHashVal: ULONG, wFlags: WORD, ppTInfo: *mut *mut ITypeInfo, pDescKind: *mut DESCKIND, pBindPtr: *mut BINDPTR) -> HRESULT,
    pub BindType: unsafe extern "system" fn(This: *mut ITypeComp, szName: LPOLESTR, lHashVal: ULONG, ppTInfo: *mut *mut ITypeInfo, ppTComp: *mut *mut ITypeComp) -> HRESULT,
}
extern "C" {
    pub static IID_ITypeComp: IID;
}

// Deterministic from oaidl.h
#[repr(C)]
pub struct ITypeLib {
    pub lpVtbl: *const ITypeLibVtbl,
}
#[repr(C)]
pub struct ITypeLibVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut ITypeLib, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITypeLib) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITypeLib) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut ITypeLib) -> UINT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut ITypeLib, index: UINT, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetTypeInfoType: unsafe extern "system" fn(This: *mut ITypeLib, index: UINT, pTKind: *mut TYPEKIND) -> HRESULT,
    pub GetTypeInfoOfGuid: unsafe extern "system" fn(This: *mut ITypeLib, guid: REFGUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetLibAttr: unsafe extern "system" fn(This: *mut ITypeLib, ppTLibAttr: *mut *mut TLIBATTR) -> HRESULT,
    pub GetTypeComp: unsafe extern "system" fn(This: *mut ITypeLib, ppTComp: *mut *mut ITypeComp) -> HRESULT,
    pub GetDocumentation: unsafe extern "system" fn(This: *mut ITypeLib, index: INT, pBstrName: *mut BSTR, pBstrDocString: *mut BSTR, pdwHelpContext: *mut DWORD, pBstrHelpFile: *mut BSTR) -> HRESULT,
    pub IsName: unsafe extern "system" fn(This: *mut ITypeLib, szNameBuf: LPOLESTR, lHashVal: ULONG, pfName: *mut BOOL) -> HRESULT,
    pub FindName: unsafe extern "system" fn(This: *mut ITypeLib, szNameBuf: LPOLESTR, lHashVal: ULONG, ppTInfo: *mut *mut ITypeInfo, rgMemId: *mut MEMBERID, pcFound: *mut USHORT) -> HRESULT,
    pub ReleaseTLibAttr: unsafe extern "system" fn(This: *mut ITypeLib, pTLibAttr: *mut TLIBATTR) -> core::ffi::c_void,
}
extern "C" {
    pub static IID_ITypeLib: IID;
}

// Deterministic COM scaffold for CFolderItems; method bodies are generated separately.
extern "system" {
    fn GetProcessHeap() -> HANDLE;
    fn Shell32RustObjectLock();
    fn Shell32RustObjectUnlock();
}
trait CppComSize { fn cpp_com_size(self) -> usize; }
impl CppComSize for usize { fn cpp_com_size(self) -> usize { self } }
impl CppComSize for u32 { fn cpp_com_size(self) -> usize { self as usize } }
#[inline]
unsafe fn HeapAlloc<N: CppComSize>(heap: HANDLE, flags: DWORD, bytes: N) -> *mut core::ffi::c_void {
    cpp_com_HeapAlloc(heap, flags, (bytes.cpp_com_size()) as _)
}
#[inline]
unsafe fn HeapFree<T>(heap: HANDLE, flags: DWORD, memory: *mut T) -> BOOL {
    cpp_com_HeapFree(heap, flags, memory.cast())
}

#[repr(C)]
pub struct CFolderItems {
    pub FolderItems_iface: FolderItems,
    pub ref_count: core::sync::atomic::AtomicI32,
    pub m_pTypeInfo: *mut ITypeInfo,
    pub m_idlist: *mut ITEMIDLIST,
    pub m_EnumIDList: *mut IEnumIDList,
    pub m_Folder: *mut Folder,
    pub m_Count: i32,
    // upstream a5f51269c88 (FolderItems3::Filter): what to enumerate, and an optional
    // PathMatchSpec filter (owned BSTR, NULL for "everything").
    pub m_Contf: LONG,
    pub m_bstrFilter: BSTR,
}

unsafe fn CFolderItems_cpp_com_assign_m_pTypeInfo(this: *mut CFolderItems, value: *mut ITypeInfo) {
    let old = (*this).m_pTypeInfo;
    if old == value { return; }
    if !value.is_null() {
        let unknown = value as *mut IUnknown;
        let add_ref: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).AddRef);
        add_ref(unknown);
    }
    (*this).m_pTypeInfo = value;
    if !old.is_null() {
        let unknown = old as *mut IUnknown;
        let release: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).Release);
        release(unknown);
    }
}

unsafe fn CFolderItems_cpp_com_assign_m_EnumIDList(this: *mut CFolderItems, value: *mut IEnumIDList) {
    let old = (*this).m_EnumIDList;
    if old == value { return; }
    if !value.is_null() {
        let unknown = value as *mut IUnknown;
        let add_ref: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).AddRef);
        add_ref(unknown);
    }
    (*this).m_EnumIDList = value;
    if !old.is_null() {
        let unknown = old as *mut IUnknown;
        let release: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).Release);
        release(unknown);
    }
}

unsafe fn CFolderItems_cpp_com_assign_m_Folder(this: *mut CFolderItems, value: *mut Folder) {
    let old = (*this).m_Folder;
    if old == value { return; }
    if !value.is_null() {
        let unknown = value as *mut IUnknown;
        let add_ref: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).AddRef);
        add_ref(unknown);
    }
    (*this).m_Folder = value;
    if !old.is_null() {
        let unknown = old as *mut IUnknown;
        let release: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).Release);
        release(unknown);
    }
}

unsafe extern "system" fn CFolderItems_FolderItems_QueryInterface(This: *mut FolderItems, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CFolderItems_FolderItems_AddRef(This: *mut FolderItems) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_AddRef(this)
}
unsafe extern "system" fn CFolderItems_FolderItems_Release(This: *mut FolderItems) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_Release(this)
}
unsafe extern "system" fn CFolderItems_FolderItems_GetTypeInfoCount(This: *mut FolderItems, pctinfo: *mut UINT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_GetTypeInfoCount_v1_body(this, pctinfo)
}
unsafe extern "system" fn CFolderItems_FolderItems_GetTypeInfo(This: *mut FolderItems, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_GetTypeInfo_v1_body(this, iTInfo, lcid, ppTInfo)
}
unsafe extern "system" fn CFolderItems_FolderItems_GetIDsOfNames(This: *mut FolderItems, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_GetIDsOfNames_v1_body(this, riid, rgszNames, cNames, lcid, rgDispId)
}
unsafe extern "system" fn CFolderItems_FolderItems_Invoke(This: *mut FolderItems, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_Invoke_v1_body(this, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr)
}
unsafe extern "system" fn CFolderItems_FolderItems_get_Count(This: *mut FolderItems, plCount: *mut LONG) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_get_Count_body(this, plCount)
}
unsafe extern "system" fn CFolderItems_FolderItems_get_Application(This: *mut FolderItems, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_get_Application_body(this, ppid)
}
unsafe extern "system" fn CFolderItems_FolderItems_get_Parent(This: *mut FolderItems, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_get_Parent_body(this, ppid)
}
unsafe extern "system" fn CFolderItems_FolderItems_Item(This: *mut FolderItems, index: VARIANT, ppid: *mut *mut FolderItem) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_Item_body(this, index, ppid)
}
unsafe extern "system" fn CFolderItems_FolderItems__NewEnum(This: *mut FolderItems, ppunk: *mut *mut IUnknown) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems__NewEnum_body(this, ppunk)
}

unsafe extern "system" fn CFolderItems_FolderItems2_InvokeVerbEx(This: *mut FolderItems, vVerb: VARIANT, vArgs: VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_InvokeVerbEx_body(this, vVerb, vArgs)
}
unsafe extern "system" fn CFolderItems_FolderItems3_Filter(This: *mut FolderItems, grfFlags: LONG, bstrFilter: BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_Filter_body(this, grfFlags, bstrFilter)
}
unsafe extern "system" fn CFolderItems_FolderItems3_get_Verbs(This: *mut FolderItems, ppfic: *mut *mut FolderItemVerbs) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItems, FolderItems_iface)) as *mut CFolderItems;
    CFolderItems_get_Verbs_body(this, ppfic)
}

pub static CFOLDERITEMS_FOLDERITEMS_VTBL: FolderItems3Vtbl = FolderItems3Vtbl { base: FolderItemsVtbl {
    QueryInterface: CFolderItems_FolderItems_QueryInterface,
    AddRef: CFolderItems_FolderItems_AddRef,
    Release: CFolderItems_FolderItems_Release,
    GetTypeInfoCount: CFolderItems_FolderItems_GetTypeInfoCount,
    GetTypeInfo: CFolderItems_FolderItems_GetTypeInfo,
    GetIDsOfNames: CFolderItems_FolderItems_GetIDsOfNames,
    Invoke: CFolderItems_FolderItems_Invoke,
    get_Count: CFolderItems_FolderItems_get_Count,
    get_Application: CFolderItems_FolderItems_get_Application,
    get_Parent: CFolderItems_FolderItems_get_Parent,
    Item: CFolderItems_FolderItems_Item,
    _NewEnum: CFolderItems_FolderItems__NewEnum,
},
    InvokeVerbEx: CFolderItems_FolderItems2_InvokeVerbEx,
    Filter: CFolderItems_FolderItems3_Filter,
    get_Verbs: CFolderItems_FolderItems3_get_Verbs,
};

unsafe fn CFolderItems_QueryInterface(
    this: *mut CFolderItems, riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IUnknown)) || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_FolderItems)) {
        *ppv = core::ptr::addr_of_mut!((*this).FolderItems_iface) as *mut core::ffi::c_void;
    }
    // Diverges from the C: its COM map (upstream a5f51269c88) lists FolderItems2 and FolderItems3
    // under IID_FolderItems, a copy-paste slip that makes both interfaces unreachable by QI even
    // though the class implements them and dispatches through FolderItems3's type info.
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_FolderItems2)) || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_FolderItems3)) {
        *ppv = core::ptr::addr_of_mut!((*this).FolderItems_iface) as *mut core::ffi::c_void;
    }
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IDispatch)) {
        *ppv = core::ptr::addr_of_mut!((*this).FolderItems_iface) as *mut core::ffi::c_void;
    }
    else { return E_NOINTERFACE; }
    CFolderItems_AddRef(this);
    S_OK
}

unsafe fn CFolderItems_AddRef(this: *mut CFolderItems) -> ULONG {
    (*this).ref_count.fetch_add(1, core::sync::atomic::Ordering::SeqCst) as ULONG + 1
}

unsafe fn CFolderItems_Release(this: *mut CFolderItems) -> ULONG {
    let refs = (*this).ref_count.fetch_sub(1, core::sync::atomic::Ordering::SeqCst) - 1;
    if refs == 0 {
        CFolderItems_dtor_body(this);
        CFolderItems_cpp_com_assign_m_pTypeInfo(this, core::ptr::null_mut());
        if !(*this).m_idlist.is_null() { CoTaskMemFree((*this).m_idlist.cast()); }
        CFolderItems_cpp_com_assign_m_EnumIDList(this, core::ptr::null_mut());
        CFolderItems_cpp_com_assign_m_Folder(this, core::ptr::null_mut());
        Shell32RustObjectUnlock();
        HeapFree(GetProcessHeap(), 0, this as *mut core::ffi::c_void);
    }
    refs as ULONG
}

#[inline]
unsafe fn cpp_com_iid_equal(left: REFIID, right: REFIID) -> bool {
    !left.is_null() && !right.is_null()
        && (*left).Data1 == (*right).Data1
        && (*left).Data2 == (*right).Data2
        && (*left).Data3 == (*right).Data3
        && (*left).Data4 == (*right).Data4
}

// Internal activation: this class has no CLSID; the DLL constructs it directly through
// shellutils.h ShellObjectCreator<T> or ATL's own _CreatorClass::CreateInstance, both of
// which take (outer, riid, ppv) — the signature of this factory.
pub unsafe fn CFolderItems_CreateInstance(
    idlist: LPCITEMIDLIST,
    parent: *mut Folder,
    riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    let this = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, core::mem::size_of::<CFolderItems>()) as *mut CFolderItems;
    if this.is_null() { return E_OUTOFMEMORY; }
    core::ptr::write(this, CFolderItems {
        FolderItems_iface: FolderItems { lpVtbl: core::ptr::addr_of!(CFOLDERITEMS_FOLDERITEMS_VTBL.base) },
        ref_count: core::sync::atomic::AtomicI32::new(1),
        m_pTypeInfo: core::mem::zeroed(),
        m_idlist: core::mem::zeroed(),
        m_EnumIDList: core::mem::zeroed(),
        m_Folder: core::mem::zeroed(),
        m_Count: core::mem::zeroed(),
        m_Contf: core::mem::zeroed(),
        m_bstrFilter: core::mem::zeroed(),
    });
    Shell32RustObjectLock();
    CFolderItems_ctor_body(this);
    let mut hr = CFolderItems_Initialize_body(this, idlist, parent);
    if hr >= 0 {
        hr = CFolderItems_QueryInterface(this, riid, ppv);
    }
    CFolderItems_Release(this);
    hr
}

// Deterministic C++ support closure selected from source identifiers.

pub const SHCONTF_FOLDERS: DWORD = 32;

pub const SHCONTF_NONFOLDERS: DWORD = 64;

pub const SHGDN_INFOLDER: DWORD = 1;

pub const VT_BSTR: DWORD = 8;

pub const VT_I2: DWORD = 2;

pub const VT_I4: DWORD = 3;

#[repr(C)]
pub struct DISPPARAMS {
    pub rgvarg: *mut VARIANTARG,
    pub rgdispidNamedArgs: *mut DISPID,
    pub cArgs: UINT,
    pub cNamedArgs: UINT,
}

#[repr(C)]
pub struct IDLDESC {
    pub dwReserved: ULONG_PTR,
    pub wIDLFlags: USHORT,
}

pub use crate::island::ITEMIDLIST;

#[repr(C)]
pub struct PARAMDESC {
    pub pparamdescex: LPPARAMDESCEX,
    pub wParamFlags: USHORT,
}

pub use crate::island::SHITEMID;

// Deterministic from shldisp.h
#[repr(C)]
pub struct Folder {
    pub lpVtbl: *const FolderVtbl,
}
#[repr(C)]
pub struct FolderVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut Folder, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut Folder) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut Folder) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut Folder, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut Folder, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut Folder, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut Folder, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub get_Title: unsafe extern "system" fn(This: *mut Folder, pbs: *mut BSTR) -> HRESULT,
    pub get_Application: unsafe extern "system" fn(This: *mut Folder, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Parent: unsafe extern "system" fn(This: *mut Folder, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_ParentFolder: unsafe extern "system" fn(This: *mut Folder, ppsf: *mut *mut Folder) -> HRESULT,
    pub Items: unsafe extern "system" fn(This: *mut Folder, ppid: *mut *mut FolderItems) -> HRESULT,
    pub ParseName: unsafe extern "system" fn(This: *mut Folder, bName: BSTR, ppid: *mut *mut FolderItem) -> HRESULT,
    pub NewFolder: unsafe extern "system" fn(This: *mut Folder, bName: BSTR, vOptions: VARIANT) -> HRESULT,
    pub MoveHere: unsafe extern "system" fn(This: *mut Folder, vItem: VARIANT, vOptions: VARIANT) -> HRESULT,
    pub CopyHere: unsafe extern "system" fn(This: *mut Folder, vItem: VARIANT, vOptions: VARIANT) -> HRESULT,
    pub GetDetailsOf: unsafe extern "system" fn(This: *mut Folder, vItem: VARIANT, iColumn: i32, pbs: *mut BSTR) -> HRESULT,
}
extern "C" {
    pub static IID_Folder: IID;
}

// Deterministic from shldisp.h
#[repr(C)]
pub struct FolderItem {
    pub lpVtbl: *const FolderItemVtbl,
}
#[repr(C)]
pub struct FolderItemVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut FolderItem, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut FolderItem) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut FolderItem) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut FolderItem, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut FolderItem, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut FolderItem, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut FolderItem, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub get_Application: unsafe extern "system" fn(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Parent: unsafe extern "system" fn(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Name: unsafe extern "system" fn(This: *mut FolderItem, pbs: *mut BSTR) -> HRESULT,
    pub put_Name: unsafe extern "system" fn(This: *mut FolderItem, bs: BSTR) -> HRESULT,
    pub get_Path: unsafe extern "system" fn(This: *mut FolderItem, pbs: *mut BSTR) -> HRESULT,
    pub get_GetLink: unsafe extern "system" fn(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_GetFolder: unsafe extern "system" fn(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_IsLink: unsafe extern "system" fn(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT,
    pub get_IsFolder: unsafe extern "system" fn(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT,
    pub get_IsFileSystem: unsafe extern "system" fn(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT,
    pub get_IsBrowsable: unsafe extern "system" fn(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT,
    pub get_ModifyDate: unsafe extern "system" fn(This: *mut FolderItem, pdt: *mut DATE) -> HRESULT,
    pub put_ModifyDate: unsafe extern "system" fn(This: *mut FolderItem, dt: DATE) -> HRESULT,
    pub get_Size: unsafe extern "system" fn(This: *mut FolderItem, pul: *mut LONG) -> HRESULT,
    pub get_Type: unsafe extern "system" fn(This: *mut FolderItem, pbs: *mut BSTR) -> HRESULT,
    pub Verbs: unsafe extern "system" fn(This: *mut FolderItem, ppfic: *mut *mut FolderItemVerbs) -> HRESULT,
    pub InvokeVerb: unsafe extern "system" fn(This: *mut FolderItem, vVerb: VARIANT) -> HRESULT,
}
extern "C" {
    pub static IID_FolderItem: IID;
}

// Deterministic from shldisp.h
#[repr(C)]
pub struct FolderItemVerbs {
    pub lpVtbl: *const FolderItemVerbsVtbl,
}
#[repr(C)]
pub struct FolderItemVerbsVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut FolderItemVerbs, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut FolderItemVerbs) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut FolderItemVerbs) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut FolderItemVerbs, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut FolderItemVerbs, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut FolderItemVerbs, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut FolderItemVerbs, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub get_Count: unsafe extern "system" fn(This: *mut FolderItemVerbs, plCount: *mut LONG) -> HRESULT,
    pub get_Application: unsafe extern "system" fn(This: *mut FolderItemVerbs, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Parent: unsafe extern "system" fn(This: *mut FolderItemVerbs, ppid: *mut *mut IDispatch) -> HRESULT,
    pub Item: unsafe extern "system" fn(This: *mut FolderItemVerbs, index: VARIANT, ppid: *mut *mut FolderItemVerb) -> HRESULT,
    pub _NewEnum: unsafe extern "system" fn(This: *mut FolderItemVerbs, ppunk: *mut *mut IUnknown) -> HRESULT,
}
extern "C" {
    pub static IID_FolderItemVerbs: IID;
}

// Deterministic from shldisp.h: `FolderItems2 : FolderItems` adds InvokeVerbEx, and
// `FolderItems3 : FolderItems2` adds Filter and the Verbs property (upstream a5f51269c88).
// Nested so the FolderItems thunks keep their receivers; #[repr(C)] keeps the C slot order.
#[repr(C)]
pub struct FolderItems3Vtbl {
    pub base: FolderItemsVtbl,
    pub InvokeVerbEx: unsafe extern "system" fn(This: *mut FolderItems, vVerb: VARIANT, vArgs: VARIANT) -> HRESULT,
    pub Filter: unsafe extern "system" fn(This: *mut FolderItems, grfFlags: LONG, bstrFilter: BSTR) -> HRESULT,
    pub get_Verbs: unsafe extern "system" fn(This: *mut FolderItems, ppfic: *mut *mut FolderItemVerbs) -> HRESULT,
}
extern "C" {
    pub static IID_FolderItems2: IID;
    pub static IID_FolderItems3: IID;
}

extern "system" {
    fn CoTaskMemFree(memory: LPVOID);
    fn SysFreeString(bstrString: BSTR);
}

#[repr(transparent)]
pub struct CComHeapPtr<T> { ptr: *mut T }
impl<T> CComHeapPtr<T> {
    pub const fn empty() -> Self { Self { ptr: core::ptr::null_mut() } }
    pub const fn new(ptr: *mut T) -> Self { Self { ptr } }
    pub const fn as_raw(&self) -> *mut T { self.ptr }
    pub fn as_mut_slot(&mut self) -> *mut *mut T { core::ptr::addr_of_mut!(self.ptr) }
    pub unsafe fn Attach(&mut self, ptr: *mut T) {
        if !self.ptr.is_null() { CoTaskMemFree(self.ptr.cast()); }
        self.ptr = ptr;
    }
    pub fn Detach(&mut self) -> *mut T {
        let ptr = self.ptr; self.ptr = core::ptr::null_mut(); ptr
    }
}
impl<T> Drop for CComHeapPtr<T> {
    fn drop(&mut self) {
        unsafe { if !self.ptr.is_null() { CoTaskMemFree(self.ptr.cast()); } }
    }
}

extern "C" {
    #[link_name = "GUID_NULL"] static CLSID_NULL: GUID;
    static IID_IShellFolder: GUID;
    static IID_IShellFolder2: GUID;
}

pub struct CppComPtrGuard<T> { slot: *mut *mut T }
impl<T> CppComPtrGuard<T> {
    pub const fn new(slot: *mut *mut T) -> Self { Self { slot } }
}
impl<T> Drop for CppComPtrGuard<T> {
    fn drop(&mut self) {
        unsafe {
            let value = *self.slot;
            if !value.is_null() {
                let unknown = value as *mut IUnknown;
                ((*(*unknown).lpVtbl).Release)(unknown);
                *self.slot = core::ptr::null_mut();
            }
        }
    }
}

use core::ffi::c_void;

pub unsafe fn CFolderItems_EnsureTILoaded_body(this: *mut CFolderItems, lcid: LCID) -> HRESULT {
    // ATL `IDispatchImpl<T, piid, plibid = &CAtlModule::m_libid, wMajor = 1,
    // wMinor = 0>` (atlcom.h:1508) -- these are TEMPLATE PARAMETERS, compile-time
    // constants, NOT members. This class is `IDispatchImpl<FolderItems, &IID_FolderItems>`,
    // so piid is that IID and the other three take ATL's defaults. Upstream a5f51269c88 made
    // the class `IDispatchImpl<FolderItems3, &IID_FolderItems3>`.
    let piid: *const GUID = &IID_FolderItems3;
    let plibid: *const GUID = core::ptr::addr_of!(LIBID_Shell32).cast();
    let wMajor: WORD = 1;
    let wMinor: WORD = 0;
    let mut hr: HRESULT = S_OK;
    if !(*this).m_pTypeInfo.is_null() {
        return hr;
    }

    if IsEqualCLSID(&CLSID_NULL, plibid) != 0 {
        OutputDebugStringA(b"IDispatchImpl: plibid is CLSID_NULL!\r\n\0".as_ptr() as *const _);
    }

    if wMajor == 0xffff && wMinor == 0xffff {
        OutputDebugStringA(b"IDispatchImpl: not fully implemented, missing functionality to load TLB from file!\r\n\0".as_ptr() as *const _);
    }

    let mut spTypeLib: *mut ITypeLib = core::ptr::null_mut();
    let _spTypeLib_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(spTypeLib));
    hr = LoadRegTypeLib(plibid.cast(), wMajor, wMinor, lcid, (&mut spTypeLib as *mut *mut ITypeLib).cast());
    if hr >= 0 {
        hr = ((*(*spTypeLib).lpVtbl).GetTypeInfoOfGuid)(spTypeLib, piid.cast(), &mut (*this).m_pTypeInfo);
    }
    return hr;
}

pub unsafe fn CFolderItems_GetTypeInfoCount_v1_body(this: *mut CFolderItems, pctinfo: *mut UINT) -> HRESULT {
    if pctinfo.is_null() {
        return E_POINTER;
    }

    *pctinfo = 1;
    S_OK
}

pub unsafe fn CFolderItems_GetTypeInfo_v1_body(this: *mut CFolderItems, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    if iTInfo != 0 {
        return DISP_E_BADINDEX;
    }
    if ppTInfo.is_null() {
        return E_POINTER;
    }

    let hr: HRESULT = CFolderItems_EnsureTILoaded_body(this, lcid);
    *ppTInfo = (*this).m_pTypeInfo;
    if !(*ppTInfo).is_null() {
        ((*(**ppTInfo).lpVtbl).AddRef)(*ppTInfo);
    }

    hr
}

pub unsafe fn CFolderItems_GetIDsOfNames_v1_body(this: *mut CFolderItems, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut hr: HRESULT = CFolderItems_EnsureTILoaded_body(this, lcid);
    if hr >= 0 {
        hr = ((*(*(*this).m_pTypeInfo).lpVtbl).GetIDsOfNames)((*this).m_pTypeInfo, rgszNames, cNames, rgDispId);
    }
    hr
}

pub unsafe fn CFolderItems_Invoke_v1_body(this: *mut CFolderItems, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut hr = CFolderItems_EnsureTILoaded_body(this, lcid);
    if hr >= 0 {
        hr = ((*(*(*this).m_pTypeInfo).lpVtbl).Invoke)((*this).m_pTypeInfo, this as *mut core::ffi::c_void, dispIdMember, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
    }
    hr
}

pub unsafe fn CFolderItems_ctor_body(this: *mut CFolderItems) -> () {
    (*this).m_Count = -1 as _;
    (*this).m_Contf = (SHCONTF_FOLDERS | SHCONTF_NONFOLDERS) as LONG;
    (*this).m_bstrFilter = core::ptr::null_mut();
}

pub unsafe fn CFolderItems_dtor_body(this: *mut CFolderItems) -> () {
    SysFreeString((*this).m_bstrFilter);
}

pub unsafe fn CFolderItems_Initialize_body(this: *mut CFolderItems, idlist: LPCITEMIDLIST, parent: *mut Folder) -> HRESULT {
    // upstream a5f51269c88: enumeration is deferred to EnumObjects(), so a later Filter() can
    // still change what gets enumerated.
    CFolderItems_cpp_com_assign_m_Folder(this, parent);
    SHILClone(idlist, core::ptr::addr_of_mut!((*this).m_idlist).cast())
}

/// `void CFolderItems::ResetEnum()` (upstream a5f51269c88).
unsafe fn CFolderItems_ResetEnum(this: *mut CFolderItems) {
    CFolderItems_cpp_com_assign_m_EnumIDList(this, core::ptr::null_mut());
    (*this).m_Count = -1;
}

/// `BOOL CFolderItems::IncludeItem(LPCITEMIDLIST pidl)` (upstream a5f51269c88): does the
/// item's in-folder parsing name match the Filter() spec?
unsafe fn CFolderItems_IncludeItem(this: *mut CFolderItems, pidl: LPCITEMIDLIST) -> BOOL {
    if (*this).m_bstrFilter.is_null() {
        return TRUE;
    }

    let mut pidlFull = CComHeapPtr::<ITEMIDLIST>::empty();
    if SHILCombine((*this).m_idlist.cast(), pidl, pidlFull.as_mut_slot().cast()) < 0 {
        return FALSE;
    }
    let mut pszPath = CComHeapPtr::<WCHAR>::empty();
    if SHELL_DisplayNameOf(core::ptr::null_mut(), pidlFull.as_raw().cast(), (SHGDN_FORPARSING | SHGDN_INFOLDER) as u32, pszPath.as_mut_slot()) < 0 {
        return FALSE;
    }
    PathMatchSpecW(pszPath.as_raw(), (*this).m_bstrFilter)
}

/// `static HRESULT CALLBACK CFolderItems::ItemsEnumFilter(void *Cookie, LPCITEMIDLIST pidl)`.
unsafe extern "system" fn CFolderItems_ItemsEnumFilter(Cookie: *mut c_void, pidl: LPCITEMIDLIST) -> HRESULT {
    if CFolderItems_IncludeItem(Cookie as *mut CFolderItems, pidl) != 0 { S_OK } else { S_FALSE }
}

/// `HRESULT CFolderItems::EnumObjects()` (upstream a5f51269c88): create the enumerator on first
/// use, with the current SHCONTF flags and filter.
unsafe fn CFolderItems_EnumObjects(this: *mut CFolderItems) -> HRESULT {
    if !(*this).m_EnumIDList.is_null() {
        return S_OK;
    }

    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut hr = SHBindToObject(core::ptr::null_mut(), (*this).m_idlist.cast(), core::ptr::addr_of!(IID_IShellFolder).cast(), core::ptr::addr_of_mut!(psf).cast());
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut pEnum: *mut IEnumIDList = core::ptr::null_mut();
    let _pEnum_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pEnum));
    hr = ((*(*psf).lpVtbl).EnumObjects)(psf, core::ptr::null_mut(), (*this).m_Contf as DWORD, &mut pEnum);
    if hr < 0 {
        return hr;
    }
    hr = if !pEnum.is_null() { S_OK } else { E_UNEXPECTED };
    if hr >= 0 && !(*this).m_bstrFilter.is_null() {
        let mut pFilteredEnum: *mut IEnumIDList = core::ptr::null_mut();
        hr = CEnumIDListBase_CreateFilteredInstance(
            pEnum.cast(),
            Some(CFolderItems_ItemsEnumFilter),
            this.cast(),
            core::ptr::addr_of_mut!(pFilteredEnum).cast(),
        );
        if hr >= 0 {
            // `pEnum = pFilteredEnum`: the guard now owns the filtered one.
            ((*(*pEnum).lpVtbl).Release)(pEnum);
            pEnum = pFilteredEnum;
        }
    }

    if hr < 0 {
        return hr;
    }
    CFolderItems_cpp_com_assign_m_EnumIDList(this, pEnum);
    S_OK
}

/// `HRESULT GetNext(LPITEMIDLIST *ppidl) { return m_EnumIDList->Next(1, ppidl, NULL); }`
#[inline]
unsafe fn CFolderItems_GetNext(this: *mut CFolderItems, ppidl: *mut LPITEMIDLIST) -> HRESULT {
    ((*(*(*this).m_EnumIDList).lpVtbl).Next)((*this).m_EnumIDList, 1, ppidl.cast(), core::ptr::null_mut())
}

pub unsafe fn CFolderItems_get_Count_body(this: *mut CFolderItems, plCount: *mut LONG) -> HRESULT {
    if plCount.is_null() {
        return E_POINTER;
    }

    if (*this).m_Count == -1 {
        let mut count: LONG = 0;

        if CFolderItems_EnumObjects(this) < 0 {
            return E_FAIL;
        }
        let mut hr: HRESULT = ((*(*(*this).m_EnumIDList).lpVtbl).Reset)((*this).m_EnumIDList);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        // upstream a5f51269c88: stop on anything but S_OK; the old `!= S_FALSE` loop spun
        // forever on an enumerator that fails.
        let mut Pidl = CComHeapPtr::<ITEMIDLIST>::empty();
        loop {
            hr = CFolderItems_GetNext(this, Pidl.as_mut_slot().cast());
            if hr != S_OK {
                break;
            }
            count += 1;
            Pidl.Attach(core::ptr::null_mut()); // `Pidl.Free()`
        }
        (*this).m_Count = count;
    }
    *plCount = (*this).m_Count;

    return S_OK;
}

pub unsafe fn CFolderItems_get_Application_body(this: *mut CFolderItems, ppid: *mut *mut IDispatch) -> HRESULT {
    ((*(*(*this).m_Folder).lpVtbl).get_Application)((*this).m_Folder, ppid)
}

pub unsafe fn CFolderItems_get_Parent_body(this: *mut CFolderItems, ppid: *mut *mut IDispatch) -> HRESULT {
    if !ppid.is_null() {
        *ppid = core::ptr::null_mut();
    }

    E_NOTIMPL
}

pub unsafe fn CFolderItems_Item_body(this: *mut CFolderItems, var: VARIANT, ppid: *mut *mut FolderItem) -> HRESULT {
    let mut index: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = VariantCopyInd(&mut index, &var);
    if hr < 0 {
        return hr;
    }

    if V_VT!(&index) == VT_I2 as VARTYPE {
        let index_ptr = &mut index as *mut VARIANT;
        VariantChangeType(index_ptr, index_ptr, 0, VT_I4 as VARTYPE);
    }

    if V_VT!(&index) == VT_I4 as VARTYPE {
        if CFolderItems_EnumObjects(this) < 0 {
            return E_FAIL;
        }

        let count = V_UI4!(&index);

        hr = ((*(*(*this).m_EnumIDList).lpVtbl).Reset)((*this).m_EnumIDList);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        hr = ((*(*(*this).m_EnumIDList).lpVtbl).Skip)((*this).m_EnumIDList, count);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }

        let mut pidlChild = CComHeapPtr::<ITEMIDLIST>::empty();
        hr = CFolderItems_GetNext(this, pidlChild.as_mut_slot().cast());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        // upstream a5f51269c88: past the end is an error, not an item made from a NULL PIDL.
        if hr != S_OK {
            return E_INVALIDARG;
        }

        // upstream c891aefdcff: the FolderItem gets the item's ABSOLUTE PIDL; it used to get the
        // bare child PIDL (and leak it).
        let mut pidlFull = CComHeapPtr::<ITEMIDLIST>::empty();
        hr = SHILCombine((*this).m_idlist.cast(), pidlChild.as_raw().cast(), pidlFull.as_mut_slot().cast());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        hr = CFolderItem_CreateInstance((*this).m_Folder.cast(), pidlFull.as_raw().cast(), core::ptr::addr_of!(IID_FolderItem), (ppid).cast());
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return hr;
    } else if V_VT!(&index) == VT_BSTR as VARTYPE {
        if V_BSTR!(&index).is_null() {
            return S_FALSE;
        }

        hr = ((*(*(*this).m_Folder).lpVtbl).ParseName)((*this).m_Folder, V_BSTR!(&index), ppid);
        if FAILED_UNEXPECTEDLY!(hr) {
            return hr;
        }
        return hr;
    }

    return E_NOTIMPL;
}

pub unsafe fn CFolderItems__NewEnum_body(this: *mut CFolderItems, ppunk: *mut *mut IUnknown) -> HRESULT {
    CFolderItems_CreateInstance(
        (*this).m_idlist as LPITEMIDLIST,
        (*this).m_Folder,
        &IID_FolderItems,
        ppunk as *mut *mut core::ffi::c_void
    )
}

// *** FolderItems2 / FolderItems3 methods *** (upstream a5f51269c88)

/// `HRESULT SHELL_InvokeCommandOnContextMenu(HWND, IContextMenu*, PCWSTR pszVerb, UINT cVerbs,
/// PCWSTR pszArgs, UINT fCMIC, UINT fCMF, IUnknown *pSite)` (upstream c891aefdcff). Not
/// SHLWAPI's SHInvokeCommandOnContextMenu because that one has no arguments parameter. A NULL
/// or integer `pszVerb` with `cVerbs == 0` runs the menu's default item.
pub unsafe fn SHELL_InvokeCommandOnContextMenu(
    hWnd: HWND,
    pCM: *mut ShellIContextMenu,
    pszVerb: LPCWSTR,
    cVerbs: UINT,
    pszArgs: LPCWSTR,
    fCMIC: UINT,
    fCMF: UINT,
    pSite: *mut IUnknown,
) -> HRESULT {
    if pCM.is_null() {
        return E_INVALIDARG;
    }

    let mut hr: HRESULT = S_OK;
    let mut iDefItem: i32 = 0;
    let mut hMenu: HMENU = core::ptr::null_mut();
    let hOldCursor = SetCursor(LoadCursorW(core::ptr::null_mut(), IDC_WAIT));
    let mut ici: CMINVOKECOMMANDINFOEX = core::mem::zeroed();
    ici.cbSize = core::mem::size_of::<CMINVOKECOMMANDINFOEX>() as DWORD;
    ici.fMask = fCMIC as DWORD;
    ici.hwnd = hWnd.cast();
    ici.nShow = SW_SHOWNORMAL as _;
    let mut szVerb: [CHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut szArgs: [CHAR; MAX_PATH as usize * 3] = [0; MAX_PATH as usize * 3];

    if !pSite.is_null() {
        IUnknown_SetSite(pCM.cast(), pSite.cast());
    }

    if (pszVerb as usize) >> 16 == 0 {
        // IS_INTRESOURCE(pszVerb): MAKEINTRESOURCEA(pszVerb)
        ici.lpVerb = pszVerb as usize as LPCSTR;
        if cVerbs == 0 {
            hMenu = CreatePopupMenu().cast();
            if !hMenu.is_null() {
                hr = ((*(*pCM).lpVtbl).QueryContextMenu)(pCM, hMenu.cast(), 0, 1, MAXSHORT, fCMF | CMF_DEFAULTONLY as UINT);
                iDefItem = GetMenuDefaultItem(hMenu.cast(), 0, 0) as i32;
                if iDefItem != -1 {
                    ici.lpVerb = (iDefItem - 1) as usize as LPCSTR;
                }
            }
        }
        ici.lpVerbW = ici.lpVerb as usize as LPCWSTR;
    } else {
        ici.fMask |= CMIC_MASK_UNICODE as DWORD;
        ici.lpVerbW = pszVerb;
        if !pszVerb.is_null() && SHUnicodeToAnsi(pszVerb, szVerb.as_mut_ptr().cast(), szVerb.len() as INT) != 0 {
            ici.lpVerb = szVerb.as_ptr().cast();
        }
    }

    if !pszArgs.is_null() {
        ici.fMask |= CMIC_MASK_UNICODE as DWORD;
        ici.lpParametersW = pszArgs;
        if SHUnicodeToAnsi(pszArgs, szArgs.as_mut_ptr().cast(), szArgs.len() as INT) != 0 {
            ici.lpParameters = szArgs.as_ptr().cast();
        }
    }

    SetCursor(hOldCursor);

    if !FAILED_UNEXPECTEDLY!(hr) && (iDefItem != -1 || !ici.lpVerbW.is_null()) {
        hr = ((*(*pCM).lpVtbl).InvokeCommand)(pCM, (&mut ici as *mut CMINVOKECOMMANDINFOEX).cast());
    }
    if !pSite.is_null() {
        IUnknown_SetSite(pCM.cast(), core::ptr::null_mut());
    }
    if !hMenu.is_null() {
        DestroyMenu(hMenu.cast());
    }
    hr
}

/// `static inline HRESULT GetUIObjectOfFolderItems(FolderItems*, REFIID, void**)`: the
/// collection's items as one UI object (context menu, data object).
#[inline]
unsafe fn GetUIObjectOfFolderItems(pFI: *mut FolderItems, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    V_VT!(&mut v) = VT_DISPATCH as VARTYPE;
    (*(&mut v as *mut VARIANT)).n1.n2.n3.pdispVal = pFI.cast();
    CFolder_GetUIObjectFromVariant(&mut v, riid.cast(), ppv)
}

/// `static HRESULT CFolderItems::InvokeVerbHelper(HWND, IContextMenu &cm, VARIANT &vVerb,
/// VARIANT &vArgs, IUnknown *pSite)`: a non-empty BSTR verb by name, else the default verb;
/// failures are reported as S_FALSE, as script expects.
pub unsafe fn CFolderItems_InvokeVerbHelper(
    hWnd: HWND,
    cm: *mut ShellIContextMenu,
    vVerb: *mut VARIANT,
    vArgs: *mut VARIANT,
    pSite: *mut IUnknown,
) -> HRESULT {
    let pszVerb: LPCWSTR = if V_VT!(vVerb) == VT_BSTR as VARTYPE && !StrIsNullOrEmpty(V_BSTR!(vVerb)) { V_BSTR!(vVerb) } else { core::ptr::null() };
    let pszArgs: LPCWSTR = if V_VT!(vArgs) == VT_BSTR as VARTYPE && !StrIsNullOrEmpty(V_BSTR!(vArgs)) { V_BSTR!(vArgs) } else { core::ptr::null() };
    let hr = SHELL_InvokeCommandOnContextMenu(hWnd, cm, pszVerb, (!pszVerb.is_null()) as UINT, pszArgs, 0, 0, pSite);
    if hr >= 0 { hr } else { S_FALSE }
}

pub unsafe fn CFolderItems_InvokeVerbEx_body(this: *mut CFolderItems, vVerb: VARIANT, vArgs: VARIANT) -> HRESULT {
    let mut vVerb = vVerb;
    let mut vArgs = vArgs;
    let mut pCM: *mut ShellIContextMenu = core::ptr::null_mut();
    let _pCM_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pCM));
    let hr = GetUIObjectOfFolderItems(core::ptr::addr_of_mut!((*this).FolderItems_iface), core::ptr::addr_of!(IID_IContextMenu).cast(), core::ptr::addr_of_mut!(pCM).cast());
    if hr < 0 {
        return if hr == HRESULT_FROM_WIN32_ERROR_NO_DATA { S_FALSE } else { hr };
    }
    CFolderItems_InvokeVerbHelper(core::ptr::null_mut() /* GetHwnd() */, pCM, &mut vVerb, &mut vArgs, core::ptr::null_mut() /* GetSite() */)
}

pub unsafe fn CFolderItems_Filter_body(this: *mut CFolderItems, grfFlags: LONG, bstrFilter: BSTR) -> HRESULT {
    let mut bstrFilter = bstrFilter;
    if !bstrFilter.is_null() {
        if *bstrFilter == 0 {
            bstrFilter = core::ptr::null_mut();
        } else {
            bstrFilter = SysAllocString(bstrFilter);
            if bstrFilter.is_null() {
                return E_OUTOFMEMORY;
            }
        }
    }
    CFolderItems_ResetEnum(this);
    SysFreeString((*this).m_bstrFilter);
    (*this).m_bstrFilter = bstrFilter;
    (*this).m_Contf = grfFlags;
    S_OK
}

pub unsafe fn CFolderItems_get_Verbs_body(this: *mut CFolderItems, ppfic: *mut *mut FolderItemVerbs) -> HRESULT {
    if ppfic.is_null() {
        return E_POINTER;
    }

    // Same refcount reasoning as CFolderItem::Verbs: the generated creator hands back 1.
    let mut pVerbs: *mut FolderItemVerbs = core::ptr::null_mut();
    let mut hr = CFolderItemVerbs_CreateInstance(
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_FolderItemVerbs).cast(),
        core::ptr::addr_of_mut!(pVerbs).cast(),
    );
    if hr < 0 {
        return hr;
    }
    let mut count: LONG = 0;
    hr = CFolderItems_get_Count_body(this, &mut count);
    if hr >= 0 && count != 0 {
        let mut pCM: *mut ShellIContextMenu = core::ptr::null_mut();
        let _pCM_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pCM));
        hr = GetUIObjectOfFolderItems(core::ptr::addr_of_mut!((*this).FolderItems_iface), core::ptr::addr_of!(IID_IContextMenu).cast(), core::ptr::addr_of_mut!(pCM).cast());
        if hr >= 0 {
            // `FolderItemVerbs_iface` is the first field, so the interface is the object.
            hr = CFolderItemVerbs_InitFromContextMenu_body(pVerbs.cast(), pCM.cast());
        }
    }
    // Like the C, an empty or failed menu still yields a (verb-less) collection.
    let _ = hr;
    *ppfic = pVerbs;
    S_OK
}
