use crate::prelude::*;
// Renamed imports of each symbol's one declaration: a crate export or the island's.
use crate::island::HeapAlloc as cpp_com_HeapAlloc;
use crate::island::HeapFree as cpp_com_HeapFree;
// The crate's own functions: the definition is the declaration.
use crate::wine::pidl::ILClone;
use crate::wine::pidl::ILCombine;
use crate::desktop_folder_tu::SHGetDesktopFolder;
use crate::shell32::CFolderItem::CFolderItem_CreateInstance;
use crate::shell32::CFolderItems::CFolderItems_CreateInstance;
use crate::shell_dispatch::CShellDispatch_Constructor;
use crate::shell32::CFolderItem::{CFolderItem_CloneLeafPidl, IParentAndItem};
use crate::shell32::prop::{VariantQueryInterface, VariantToIdlist, VT_I4};
use crate::shell32::shldataobject::DataObj_SetDWORD;
use crate::shell32::shlfolder::{SHELL_GetDetailsOfAsStringVariantSF, SHELL_QueryInfoTipAlloc};
use crate::shell32::shlfileop::Win32CreateDirectoryW;
use crate::shell32::utils::{SHELL_DisplayNameOf, SHELL_GetUIObjectOfAbsoluteItem, SHGetAttributes};
use crate::shellutils::{SHELL_SysAllocString, SHILClone, SHILCloneParent};
use crate::drop_target_helper::SH32_SimulateDropWithSite;
use crate::fs_drop_target::{g_cf_FileOpFlags, CPP_COM_WSTR_FILEOPFLAGS};
use crate::shellcom::IDropTarget;
use crate::cfs_folder::DATE;
use crate::wine::pidl::ILGetDisplayNameExW;
use crate::def_view_support::IsEqualCLSID;
use crate::shell_link::LCID;
use crate::drv_def_ext::ShellObjectCreator;
use crate::shellcom::USHORT;
use crate::win32::_GUID;
// Deterministic from shldisp.h
#[repr(C)]
pub struct Folder2 {
    pub lpVtbl: *const Folder2Vtbl,
}
#[repr(C)]
pub struct Folder2Vtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut Folder2, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut Folder2) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut Folder2) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut Folder2, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut Folder2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut Folder2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut Folder2, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub get_Title: unsafe extern "system" fn(This: *mut Folder2, pbs: *mut BSTR) -> HRESULT,
    pub get_Application: unsafe extern "system" fn(This: *mut Folder2, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Parent: unsafe extern "system" fn(This: *mut Folder2, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_ParentFolder: unsafe extern "system" fn(This: *mut Folder2, ppsf: *mut *mut Folder) -> HRESULT,
    pub Items: unsafe extern "system" fn(This: *mut Folder2, ppid: *mut *mut FolderItems) -> HRESULT,
    pub ParseName: unsafe extern "system" fn(This: *mut Folder2, bName: BSTR, ppid: *mut *mut FolderItem) -> HRESULT,
    pub NewFolder: unsafe extern "system" fn(This: *mut Folder2, bName: BSTR, vOptions: VARIANT) -> HRESULT,
    pub MoveHere: unsafe extern "system" fn(This: *mut Folder2, vItem: VARIANT, vOptions: VARIANT) -> HRESULT,
    pub CopyHere: unsafe extern "system" fn(This: *mut Folder2, vItem: VARIANT, vOptions: VARIANT) -> HRESULT,
    pub GetDetailsOf: unsafe extern "system" fn(This: *mut Folder2, vItem: VARIANT, iColumn: i32, pbs: *mut BSTR) -> HRESULT,
    pub get_Self: unsafe extern "system" fn(This: *mut Folder2, ppfi: *mut *mut FolderItem) -> HRESULT,
    pub get_OfflineStatus: unsafe extern "system" fn(This: *mut Folder2, pul: *mut LONG) -> HRESULT,
    pub Synchronize: unsafe extern "system" fn(This: *mut Folder2) -> HRESULT,
    pub get_HaveToShowWebViewBarricade: unsafe extern "system" fn(This: *mut Folder2, pbHaveToShowWebViewBarricade: *mut VARIANT_BOOL) -> HRESULT,
    pub DismissedWebViewBarricade: unsafe extern "system" fn(This: *mut Folder2) -> HRESULT,
}
extern "C" {
    pub static IID_Folder2: IID;
}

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

// Deterministic COM scaffold for CFolder; method bodies are generated separately.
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
pub struct CFolder {
    pub Folder2_iface: Folder2,
    pub ref_count: core::sync::atomic::AtomicI32,
    pub m_pTypeInfo: *mut ITypeInfo,
    pub m_idlist: *mut ITEMIDLIST,
    // upstream c891aefdcff: the Application object handed in by the creator (CShellDispatch
    // itself, or the Application of the Folder this one was derived from), no longer a fresh
    // CShellDispatch per folder.
    pub m_Application: *mut IDispatch,
}

unsafe fn CFolder_cpp_com_assign_m_pTypeInfo(this: *mut CFolder, value: *mut ITypeInfo) {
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

unsafe fn CFolder_cpp_com_assign_m_Application(this: *mut CFolder, value: *mut IDispatch) {
    let old = (*this).m_Application;
    if old == value { return; }
    if !value.is_null() {
        let unknown = value as *mut IUnknown;
        let add_ref: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).AddRef);
        add_ref(unknown);
    }
    (*this).m_Application = value;
    if !old.is_null() {
        let unknown = old as *mut IUnknown;
        let release: unsafe extern "system" fn(*mut IUnknown) -> ULONG =
            core::mem::transmute((*(*unknown).lpVtbl).Release);
        release(unknown);
    }
}

unsafe extern "system" fn CFolder_Folder2_QueryInterface(This: *mut Folder2, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CFolder_Folder2_AddRef(This: *mut Folder2) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_AddRef(this)
}
unsafe extern "system" fn CFolder_Folder2_Release(This: *mut Folder2) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_Release(this)
}
unsafe extern "system" fn CFolder_Folder2_GetTypeInfoCount(This: *mut Folder2, pctinfo: *mut UINT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_GetTypeInfoCount_v1_body(this, pctinfo)
}
unsafe extern "system" fn CFolder_Folder2_GetTypeInfo(This: *mut Folder2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_GetTypeInfo_v1_body(this, iTInfo, lcid, ppTInfo)
}
unsafe extern "system" fn CFolder_Folder2_GetIDsOfNames(This: *mut Folder2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_GetIDsOfNames_v1_body(this, riid, rgszNames, cNames, lcid, rgDispId)
}
unsafe extern "system" fn CFolder_Folder2_Invoke(This: *mut Folder2, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_Invoke_v1_body(this, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr)
}
unsafe extern "system" fn CFolder_Folder2_get_Title(This: *mut Folder2, pbs: *mut BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_Title_body(this, pbs)
}
unsafe extern "system" fn CFolder_Folder2_get_Application(This: *mut Folder2, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_Application_body(this, ppid)
}
unsafe extern "system" fn CFolder_Folder2_get_Parent(This: *mut Folder2, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_Parent_body(this, ppid)
}
unsafe extern "system" fn CFolder_Folder2_get_ParentFolder(This: *mut Folder2, ppsf: *mut *mut Folder) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_ParentFolder_body(this, ppsf)
}
unsafe extern "system" fn CFolder_Folder2_Items(This: *mut Folder2, ppid: *mut *mut FolderItems) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_Items_body(this, ppid)
}
unsafe extern "system" fn CFolder_Folder2_ParseName(This: *mut Folder2, bName: BSTR, ppid: *mut *mut FolderItem) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_ParseName_body(this, bName, ppid)
}
unsafe extern "system" fn CFolder_Folder2_NewFolder(This: *mut Folder2, bName: BSTR, vOptions: VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_NewFolder_body(this, bName, vOptions)
}
unsafe extern "system" fn CFolder_Folder2_MoveHere(This: *mut Folder2, vItem: VARIANT, vOptions: VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_MoveHere_body(this, vItem, vOptions)
}
unsafe extern "system" fn CFolder_Folder2_CopyHere(This: *mut Folder2, vItem: VARIANT, vOptions: VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_CopyHere_body(this, vItem, vOptions)
}
unsafe extern "system" fn CFolder_Folder2_GetDetailsOf(This: *mut Folder2, vItem: VARIANT, iColumn: i32, pbs: *mut BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_GetDetailsOf_body(this, vItem, iColumn, pbs)
}
unsafe extern "system" fn CFolder_Folder2_get_Self(This: *mut Folder2, ppfi: *mut *mut FolderItem) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_Self_body(this, ppfi)
}
unsafe extern "system" fn CFolder_Folder2_get_OfflineStatus(This: *mut Folder2, pul: *mut LONG) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_OfflineStatus_body(this, pul)
}
unsafe extern "system" fn CFolder_Folder2_Synchronize(This: *mut Folder2) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_Synchronize_body(this)
}
unsafe extern "system" fn CFolder_Folder2_get_HaveToShowWebViewBarricade(This: *mut Folder2, pbHaveToShowWebViewBarricade: *mut VARIANT_BOOL) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_get_HaveToShowWebViewBarricade_body(this, pbHaveToShowWebViewBarricade)
}
unsafe extern "system" fn CFolder_Folder2_DismissedWebViewBarricade(This: *mut Folder2) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolder, Folder2_iface)) as *mut CFolder;
    CFolder_DismissedWebViewBarricade_body(this)
}

pub static CFOLDER_FOLDER2_VTBL: Folder2Vtbl = Folder2Vtbl {
    QueryInterface: CFolder_Folder2_QueryInterface,
    AddRef: CFolder_Folder2_AddRef,
    Release: CFolder_Folder2_Release,
    GetTypeInfoCount: CFolder_Folder2_GetTypeInfoCount,
    GetTypeInfo: CFolder_Folder2_GetTypeInfo,
    GetIDsOfNames: CFolder_Folder2_GetIDsOfNames,
    Invoke: CFolder_Folder2_Invoke,
    get_Title: CFolder_Folder2_get_Title,
    get_Application: CFolder_Folder2_get_Application,
    get_Parent: CFolder_Folder2_get_Parent,
    get_ParentFolder: CFolder_Folder2_get_ParentFolder,
    Items: CFolder_Folder2_Items,
    ParseName: CFolder_Folder2_ParseName,
    NewFolder: CFolder_Folder2_NewFolder,
    MoveHere: CFolder_Folder2_MoveHere,
    CopyHere: CFolder_Folder2_CopyHere,
    GetDetailsOf: CFolder_Folder2_GetDetailsOf,
    get_Self: CFolder_Folder2_get_Self,
    get_OfflineStatus: CFolder_Folder2_get_OfflineStatus,
    Synchronize: CFolder_Folder2_Synchronize,
    get_HaveToShowWebViewBarricade: CFolder_Folder2_get_HaveToShowWebViewBarricade,
    DismissedWebViewBarricade: CFolder_Folder2_DismissedWebViewBarricade,
};

unsafe fn CFolder_QueryInterface(
    this: *mut CFolder, riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IUnknown)) || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_Folder2)) {
        *ppv = core::ptr::addr_of_mut!((*this).Folder2_iface) as *mut core::ffi::c_void;
    }
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_Folder)) {
        *ppv = core::ptr::addr_of_mut!((*this).Folder2_iface) as *mut core::ffi::c_void;
    }
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IDispatch)) {
        *ppv = core::ptr::addr_of_mut!((*this).Folder2_iface) as *mut core::ffi::c_void;
    }
    else { return E_NOINTERFACE; }
    CFolder_AddRef(this);
    S_OK
}

unsafe fn CFolder_AddRef(this: *mut CFolder) -> ULONG {
    (*this).ref_count.fetch_add(1, core::sync::atomic::Ordering::SeqCst) as ULONG + 1
}

unsafe fn CFolder_Release(this: *mut CFolder) -> ULONG {
    let refs = (*this).ref_count.fetch_sub(1, core::sync::atomic::Ordering::SeqCst) - 1;
    if refs == 0 {
        CFolder_dtor_body(this);
        CFolder_cpp_com_assign_m_pTypeInfo(this, core::ptr::null_mut());
        if !(*this).m_idlist.is_null() { CoTaskMemFree((*this).m_idlist.cast()); }
        CFolder_cpp_com_assign_m_Application(this, core::ptr::null_mut());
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
//
// upstream c891aefdcff: `static CFolder::CreateInstance(LPCITEMIDLIST, IDispatch*, REFIID,
// void**)` == `ShellObjectCreatorInit<CFolder>(pidl, pDispatch, riid, ppv)`.
pub unsafe fn CFolder_CreateInstance(
    idlist: LPCITEMIDLIST,
    pDispatch: *mut IDispatch,
    riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    let this = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, core::mem::size_of::<CFolder>()) as *mut CFolder;
    if this.is_null() { return E_OUTOFMEMORY; }
    core::ptr::write(this, CFolder {
        Folder2_iface: Folder2 { lpVtbl: core::ptr::addr_of!(CFOLDER_FOLDER2_VTBL) },
        ref_count: core::sync::atomic::AtomicI32::new(1),
        m_pTypeInfo: core::mem::zeroed(),
        m_idlist: core::mem::zeroed(),
        m_Application: core::mem::zeroed(),
    });
    Shell32RustObjectLock();
    CFolder_ctor_body(this);
    let mut hr = CFolder_Initialize_body(this, idlist, pDispatch);
    if hr >= 0 {
        hr = CFolder_QueryInterface(this, riid, ppv);
    }
    CFolder_Release(this);
    hr
}

/// `static CFolder::CreateInstance(LPCITEMIDLIST pidl, Folder &Instance, REFIID, void**)`
/// (upstream c891aefdcff): a new Folder sharing `Instance`'s Application object.
pub unsafe fn CFolder_CreateInstanceFromFolder(
    pidl: LPCITEMIDLIST,
    Instance: *mut Folder,
    riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pDisp: *mut IDispatch = core::ptr::null_mut();
    let _pDisp_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pDisp));
    let hr = ((*(*Instance).lpVtbl).get_Application)(Instance, &mut pDisp);
    if hr >= 0 { CFolder_CreateInstance(pidl, pDisp, riid, ppv) } else { hr }
}

// Deterministic C++ support closure selected from source identifiers.

pub const ILGDN_INFOLDER: DWORD = 2;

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

// Deterministic from shldisp.h
#[repr(C)]
pub struct IShellDispatch {
    pub lpVtbl: *const IShellDispatchVtbl,
}
#[repr(C)]
pub struct IShellDispatchVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut IShellDispatch, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IShellDispatch) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IShellDispatch) -> ULONG,
    pub GetTypeInfoCount: unsafe extern "system" fn(This: *mut IShellDispatch, pctinfo: *mut UINT) -> HRESULT,
    pub GetTypeInfo: unsafe extern "system" fn(This: *mut IShellDispatch, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT,
    pub GetIDsOfNames: unsafe extern "system" fn(This: *mut IShellDispatch, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT,
    pub Invoke: unsafe extern "system" fn(This: *mut IShellDispatch, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT,
    pub get_Application: unsafe extern "system" fn(This: *mut IShellDispatch, ppid: *mut *mut IDispatch) -> HRESULT,
    pub get_Parent: unsafe extern "system" fn(This: *mut IShellDispatch, ppid: *mut *mut IDispatch) -> HRESULT,
    pub NameSpace: unsafe extern "system" fn(This: *mut IShellDispatch, vDir: VARIANT, ppsdf: *mut *mut Folder) -> HRESULT,
    pub BrowseForFolder: unsafe extern "system" fn(This: *mut IShellDispatch, Hwnd: LONG, Title: BSTR, Options: LONG, RootFolder: VARIANT, ppsdf: *mut *mut Folder) -> HRESULT,
    pub Windows: unsafe extern "system" fn(This: *mut IShellDispatch, ppid: *mut *mut IDispatch) -> HRESULT,
    pub Open: unsafe extern "system" fn(This: *mut IShellDispatch, vDir: VARIANT) -> HRESULT,
    pub Explore: unsafe extern "system" fn(This: *mut IShellDispatch, vDir: VARIANT) -> HRESULT,
    pub MinimizeAll: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub UndoMinimizeALL: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub FileRun: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub CascadeWindows: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub TileVertically: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub TileHorizontally: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub ShutdownWindows: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub Suspend: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub EjectPC: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub SetTime: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub TrayProperties: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub Help: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub FindFiles: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub FindComputer: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub RefreshMenu: unsafe extern "system" fn(This: *mut IShellDispatch) -> HRESULT,
    pub ControlPanelItem: unsafe extern "system" fn(This: *mut IShellDispatch, szDir: BSTR) -> HRESULT,
}
extern "C" {
    pub static IID_IShellDispatch: IID;
}

extern "system" {
    fn CoTaskMemFree(memory: LPVOID);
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
    static IID_IStorage: GUID;
    static IID_IDropTarget: GUID;
    static IID_IDataObject: GUID;
    // pidl.c (plain cdecl, as CDrivesFolder.rs declares it): frees `cidl` PIDLs, then the array.
    fn _ILFreeaPidl(apidl: *mut LPITEMIDLIST, cidl: UINT);
}

/// `CFolder::INFOTIPCOLUMN` (learn.microsoft.com/en-us/windows/win32/shell/folder-getdetailsof):
/// the GetDetailsOf column that asks for the item's info tip.
pub const CFOLDER_INFOTIPCOLUMN: i32 = -1;

/// `HRESULT_FROM_WIN32(ERROR_NO_DATA)` — GetUIObjectFromVariant's "empty collection".
pub const HRESULT_FROM_WIN32_ERROR_NO_DATA: HRESULT = 0x8007_00E8u32 as HRESULT;
/// winerror.h `STG_E_FILEALREADYEXISTS`.
pub const STG_E_FILEALREADYEXISTS: HRESULT = 0x8003_0050u32 as HRESULT;

/// objidl.h `IStorage`, only as far as `CreateStorage`. com-sys renders its slots as
/// `Option<fn>`, which a call site could only `.unwrap()` (a panic in a shipping DLL); the
/// crate's raw `lpVtbl` shape instead, the untyped slots kept at their offsets.
#[repr(C)]
pub struct IStorageCallable {
    pub lpVtbl: *const IStorageCallableVtbl,
}
#[repr(C)]
pub struct IStorageCallableVtbl {
    pub QueryInterface: usize,
    pub AddRef: usize,
    pub Release: unsafe extern "system" fn(*mut IStorageCallable) -> ULONG,
    pub CreateStream: usize,
    pub OpenStream: usize,
    pub CreateStorage: unsafe extern "system" fn(
        *mut IStorageCallable,
        LPCOLESTR,
        DWORD,
        DWORD,
        DWORD,
        *mut *mut IStorageCallable,
    ) -> HRESULT,
}

/// shlobj.h:2525 `ILIsEmpty` — `static inline`, so there is no symbol to link against.
#[inline]
unsafe fn ILIsEmpty(pidl: LPCITEMIDLIST) -> bool {
    !(!pidl.is_null() && (*pidl).mkid.cb != 0)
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

pub unsafe fn CFolder_EnsureTILoaded_body(this: *mut CFolder, lcid: LCID) -> HRESULT {
    // ATL `IDispatchImpl<T, piid, plibid = &CAtlModule::m_libid, wMajor = 1,
    // wMinor = 0>` (atlcom.h:1508) -- these are TEMPLATE PARAMETERS, compile-time
    // constants, NOT members. This class is `IDispatchImpl<Folder2, &IID_Folder2>`,
    // so piid is that IID and the other three take ATL's defaults.
    // THREE nominal GUID families meet here: this file's own `GUID` is `com_sys::_GUID`,
    // the prelude's `LIBID_Shell32`/`LoadRegTypeLib` are typed against `crate::island`
    // (which is `ntdll_sys::nt::_GUID`), and they have identical layout but are distinct
    // Rust types. A local re-declaration of the extern does NOT fix it -- `integrate()`
    // drops extern decls the prelude already provides, so the prelude's wins regardless.
    // Cast at each crossing instead.
    let piid: *const GUID = core::ptr::addr_of!(IID_Folder2);
    let plibid: *const GUID = core::ptr::addr_of!(LIBID_Shell32).cast();
    let wMajor: WORD = 1;
    let wMinor: WORD = 0;
    let mut hr: HRESULT = S_OK;
    if !(*this).m_pTypeInfo.is_null() {
        return hr;
    }

    if IsEqualCLSID(core::ptr::addr_of!(CLSID_NULL), plibid) != 0 {
        OutputDebugStringA(
            b"IDispatchImpl: plibid is CLSID_NULL!\r\n\0".as_ptr() as *const _,
        );
    }

    if wMajor == 0xffff && wMinor == 0xffff {
        OutputDebugStringA(
            b"IDispatchImpl: not fully implemented, missing functionality to load TLB from file!\r\n\0"
                .as_ptr() as *const _,
        );
    }

    let mut spTypeLib: *mut ITypeLib = core::ptr::null_mut();
    let _spTypeLib_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(spTypeLib));
    hr = LoadRegTypeLib(
        plibid.cast(),
        wMajor,
        wMinor,
        lcid,
        core::ptr::addr_of_mut!(spTypeLib).cast(),
    );
    if hr >= 0 {
        hr = ((*(*spTypeLib).lpVtbl).GetTypeInfoOfGuid)(spTypeLib, piid.cast(), &mut (*this).m_pTypeInfo);
    }

    if !spTypeLib.is_null() {
        ((*(*spTypeLib).lpVtbl).Release)(spTypeLib);
        spTypeLib = core::ptr::null_mut();
    }

    return hr;
}

pub unsafe fn CFolder_ctor_body(this: *mut CFolder) -> () {}

pub unsafe fn CFolder_dtor_body(this: *mut CFolder) -> () {}

pub unsafe fn CFolder_Initialize_body(this: *mut CFolder, idlist: LPCITEMIDLIST, pDispatch: *mut IDispatch) -> HRESULT {
    // upstream c891aefdcff: keep the caller's Application (`m_Application = pDispatch`, a
    // CComPtr assignment, so AddRef'd) and clone the PIDL, failing on OOM.
    CFolder_cpp_com_assign_m_Application(this, pDispatch);
    // `m_idlist` is a plain `*mut ITEMIDLIST` field here (not a CComHeapPtr wrapper), so the
    // free-before-overwrite that `&m_idlist` implies is inlined by hand.
    let old_idlist = (*this).m_idlist;
    if !old_idlist.is_null() {
        CoTaskMemFree(old_idlist.cast());
        (*this).m_idlist = core::ptr::null_mut();
    }
    SHILClone(idlist, core::ptr::addr_of_mut!((*this).m_idlist))
}

pub unsafe fn CFolder_GetShellFolder_body(this: *mut CFolder, psfCurrent: &mut CComPtr<IShellFolder>) -> HRESULT {
    // upstream c891aefdcff: SHBindToObject rather than the desktop's BindToObject, so the
    // desktop's own (empty) PIDL binds to the desktop folder instead of failing.
    let hr = SHBindToObject(
        core::ptr::null_mut(),
        (*this).m_idlist as LPCITEMIDLIST,
        core::ptr::addr_of!(IID_IShellFolder).cast(),
        (psfCurrent.as_mut_ptr()).cast(),
    );
    FAILED_UNEXPECTEDLY!(hr);
    hr
}

pub unsafe fn CFolder_GetTypeInfoCount_v1_body(this: *mut CFolder, pctinfo: *mut UINT) -> HRESULT {
    if pctinfo.is_null() {
        return E_POINTER;
    }

    *pctinfo = 1;
    return S_OK;
}

pub unsafe fn CFolder_GetTypeInfo_v1_body(this: *mut CFolder, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    if iTInfo != 0 {
        return DISP_E_BADINDEX;
    }
    if ppTInfo.is_null() {
        return E_POINTER;
    }

    let hr = CFolder_EnsureTILoaded_body(this, lcid);

    *ppTInfo = (*this).m_pTypeInfo;
    let pTypeInfo = *ppTInfo;
    if !pTypeInfo.is_null() {
        ((*(*pTypeInfo).lpVtbl).AddRef)(pTypeInfo);
    }

    return hr;
}

pub unsafe fn CFolder_get_Title_body(this: *mut CFolder, pbs: *mut BSTR) -> HRESULT {
    if pbs.is_null() {
        return E_POINTER;
    }

    // `MAX_PATH` is the island's `u32` constant; an array length needs `usize`.
    let mut path: [u16; MAX_PATH as usize + 2] = [0u16; MAX_PATH as usize + 2];

    let hr: HRESULT = if ILGetDisplayNameExW(
        core::ptr::null_mut(),
        // `m_idlist` is this file's own local `ITEMIDLIST`; the island's `LPCITEMIDLIST`
        // is a different nominal type over the same layout.
        (*this).m_idlist as LPCITEMIDLIST,
        path.as_mut_ptr(),
        ILGDN_INFOLDER,
    ) != 0 {
        S_OK
    } else {
        E_FAIL
    };

    // upstream c891aefdcff: an item with no display name has an empty title, not an error.
    static EMPTY: [u16; 1] = [0];
    *pbs = SysAllocString(if hr >= 0 { path.as_ptr() } else { EMPTY.as_ptr() });
    return S_OK;
}

pub unsafe fn CFolder_GetIDsOfNames_v1_body(this: *mut CFolder, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut hr = CFolder_EnsureTILoaded_body(this, lcid);
    if (hr >= 0) {
        hr = ((*(*(*this).m_pTypeInfo).lpVtbl).GetIDsOfNames)((*this).m_pTypeInfo, rgszNames, cNames, rgDispId);
    }
    hr
}

pub unsafe fn CFolder_get_Application_body(this: *mut CFolder, ppid: *mut *mut IDispatch) -> HRESULT {
    if ppid.is_null() {
        return E_INVALIDARG;
    }

    *ppid = (*this).m_Application as *mut IDispatch;
    ((*(**ppid).lpVtbl).AddRef)(*ppid);

    S_OK
}

pub unsafe fn CFolder_Invoke_v1_body(this: *mut CFolder, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut hr = CFolder_EnsureTILoaded_body(this, lcid);
    if hr >= 0 {
        hr = ((*(*(*this).m_pTypeInfo).lpVtbl).Invoke)(
            (*this).m_pTypeInfo,
            this as *mut core::ffi::c_void,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr
        );
    }
    hr
}

pub unsafe fn CFolder_get_Parent_body(this: *mut CFolder, ppid: *mut *mut IDispatch) -> HRESULT {
    let _ = this;

    if !ppid.is_null() {
        *ppid = core::ptr::null_mut();
    }

    return E_NOTIMPL;
}

pub unsafe fn CFolder_get_ParentFolder_body(this: *mut CFolder, ppsf: *mut *mut Folder) -> HRESULT {
    // upstream c891aefdcff
    *ppsf = core::ptr::null_mut();
    let pidlAbsSelf = (*this).m_idlist as LPCITEMIDLIST;
    if ILIsEmpty(pidlAbsSelf) {
        return S_FALSE;
    }

    let mut pidlParent = CComHeapPtr::<ITEMIDLIST>::empty();
    if SHILCloneParent(pidlAbsSelf, pidlParent.as_mut_slot()) < 0 {
        return E_OUTOFMEMORY;
    }
    CFolder_CreateInstance(
        pidlParent.as_raw() as LPCITEMIDLIST,
        (*this).m_Application,
        core::ptr::addr_of!(IID_Folder), (ppsf).cast(),
    )
}

pub unsafe fn CFolder_Items_body(this: *mut CFolder, ppid: *mut *mut FolderItems) -> HRESULT {
    CFolderItems_CreateInstance(
        (*this).m_idlist as LPITEMIDLIST,
        this.cast(),
        core::ptr::addr_of!(IID_FolderItems), (ppid).cast()
    )
}

pub unsafe fn CFolder_ParseName_body(this: *mut CFolder, bName: BSTR, ppid: *mut *mut FolderItem) -> HRESULT {
    if ppid.is_null() {
        return E_POINTER;
    }
    (*ppid) = core::ptr::null_mut();

    let mut psfCurrent: *mut IShellFolder = core::ptr::null_mut();
    let _psfCurrent_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psfCurrent));
    // `CFolder_GetShellFolder_body` takes `&mut CComPtr<IShellFolder>` (the real ATL smart
    // pointer), but this local is the plain raw pointer the `CppComPtrGuard` above tracks.
    // Bridge with `from_raw`/`Detach` rather than changing the guarded local's type.
    let mut psfCurrent_com: CComPtr<IShellFolder> = CComPtr::from_raw(psfCurrent);
    let hr: HRESULT = CFolder_GetShellFolder_body(this, &mut psfCurrent_com);
    psfCurrent = psfCurrent_com.Detach();
    if hr < 0 {
        return hr;
    }

    // This file's local `CComHeapPtr<T>` (below the vtable structs) is NOT the ATL-shaped
    // `CComHeapPtr` in `atl.rs` -- it is a per-file `{ ptr: *mut T }` wrapper with its own,
    // differently-named surface: `empty()` (not `new()` with no args), `as_raw`/`as_mut_slot`
    // (not `as_ptr`/`as_mut_ptr`), and `Attach` capitalized.
    let mut relativePidl = CComHeapPtr::<ITEMIDLIST_RELATIVE>::empty();
    let pShell = psfCurrent;
    let hr = ((*(*pShell).lpVtbl).ParseDisplayName)(
        pShell,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        bName,
        core::ptr::null_mut(),
        relativePidl.as_mut_slot(),
        core::ptr::null_mut(),
    );
    if !((hr) >= 0) {
        return S_FALSE;
    }

    let mut combined = CComHeapPtr::<ITEMIDLIST>::empty();
    combined.Attach(ILCombine(
        (*this).m_idlist as PCIDLIST_ABSOLUTE,
        relativePidl.as_raw() as PCUITEMID_CHILD,
    ).cast());
    if combined.as_raw().is_null() {
        return E_OUTOFMEMORY;
    }

    // upstream c891aefdcff: the item's Folder is the Folder of its own parent, which for a
    // multi-level relative name ("sub\\file") is not this folder.
    let mut parentPidl = CComHeapPtr::<ITEMIDLIST>::empty();
    let mut hr = SHILCloneParent(combined.as_raw() as LPCITEMIDLIST, parentPidl.as_mut_slot());
    if hr < 0 {
        return hr;
    }
    let mut pParent: *mut Folder = core::ptr::null_mut(); // The parent Folder of the thing we just parsed
    let _pParent_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pParent));
    hr = CFolder_CreateInstance(
        parentPidl.as_raw() as LPCITEMIDLIST,
        (*this).m_Application,
        core::ptr::addr_of!(IID_Folder), core::ptr::addr_of_mut!(pParent).cast(),
    );
    if hr < 0 {
        return hr;
    }

    return CFolderItem_CreateInstance(
        pParent.cast(),
        combined.as_raw() as LPITEMIDLIST,
        core::ptr::addr_of!(IID_FolderItem), (ppid).cast(),
    );
}

pub unsafe fn CFolder_NewFolder_body(this: *mut CFolder, bName: BSTR, vOptions: VARIANT) -> HRESULT {
    // upstream c891aefdcff. Note: MSDN says vOptions "is not currently used".
    let _ = vOptions;
    // Diverges from the C: a NULL BSTR is a legal empty string to script, but the C hands it
    // to wcslen below. Refuse it instead of faulting.
    if bName.is_null() {
        return E_INVALIDARG;
    }
    let pidlAbsSelf = (*this).m_idlist as LPCITEMIDLIST;

    let mut pStg: *mut IStorageCallable = core::ptr::null_mut();
    let _pStg_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pStg));
    let mut pStgNew: *mut IStorageCallable = core::ptr::null_mut();
    let _pStgNew_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pStgNew));
    let mut hr = SHBindToObject(
        core::ptr::null_mut(),
        pidlAbsSelf,
        core::ptr::addr_of!(IID_IStorage).cast(),
        core::ptr::addr_of_mut!(pStg).cast(),
    );
    if hr >= 0 {
        hr = ((*(*pStg).lpVtbl).CreateStorage)(pStg, bName, STGM_FAILIFTHERE as DWORD, 0, 0, &mut pStgNew);
        return if hr == STG_E_FILEALREADYEXISTS { S_OK } else { hr };
    }

    // tryfs: HACKFIX: Our CFSFolder does not yet support IStorage, try it directly
    if SHGetAttributes(core::ptr::null_mut(), pidlAbsSelf, SFGAO_FILESYSTEM as DWORD) == SFGAO_FILESYSTEM as DWORD {
        let mut pszDirPath = CComHeapPtr::<WCHAR>::empty();
        if SHELL_DisplayNameOf(core::ptr::null_mut(), pidlAbsSelf, SHGDN_FORPARSING as u32, pszDirPath.as_mut_slot()) >= 0 {
            let cch: DWORD = (wcslen(pszDirPath.as_raw()) + 1 + wcslen(bName) + 1) as DWORD;
            let mut attr: DWORD = 0;
            let pszPath = SHAlloc((cch as usize * core::mem::size_of::<WCHAR>()) as _) as PWSTR;
            if !pszPath.is_null() {
                static FMT: [u16; 6] = [b'%' as u16, b's' as u16, b'\\' as u16, b'%' as u16, b's' as u16, 0];
                strsafe_rust::StringCchPrintfW!(pszPath, cch as usize, FMT.as_ptr(), pszDirPath.as_raw(), bName);
                if PathFileExistsAndAttributesW(pszPath, &mut attr) != 0 {
                    hr = if (attr & FILE_ATTRIBUTE_DIRECTORY as DWORD) != 0 { S_OK } else { S_FALSE };
                } else {
                    hr = if Win32CreateDirectoryW(pszPath, core::ptr::null_mut()) != 0 { S_OK } else { E_FAIL };
                }
                SHFree(pszPath.cast());
            }
        }
    }
    hr
}

/// `static HRESULT GetFolderItem(FolderItems*, UINT Index, FolderItem**)` (upstream
/// c891aefdcff): `pItems->Item(VT_I4 Index)`.
#[inline]
unsafe fn GetFolderItem(pItems: *mut FolderItems, Index: UINT, ppItem: *mut *mut FolderItem) -> HRESULT {
    let mut v: VARIANT = core::mem::zeroed();
    V_VT!(&mut v) = VT_I4 as VARTYPE;
    V_I4!(&mut v) = Index as LONG;
    ((*(*pItems).lpVtbl).Item)(pItems, v, ppItem)
}

/// `static HRESULT GetFolderItem(FolderItems*, UINT Index, IShellFolder **ppsf,
/// PITEMID_CHILD *ppidlChild)`: the Index'th item's parent folder and child PIDL, through the
/// item's IParentAndItem.
unsafe fn GetFolderItemParentAndChild(
    pItems: *mut FolderItems,
    Index: UINT,
    ppsf: *mut *mut IShellFolder,
    ppidlChild: *mut PITEMID_CHILD,
) -> HRESULT {
    let mut pFI: *mut FolderItem = core::ptr::null_mut();
    let _pFI_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pFI));
    let mut hr = GetFolderItem(pItems, Index, &mut pFI);
    if hr < 0 {
        return hr;
    }
    let mut pPAI: *mut IParentAndItem = core::ptr::null_mut();
    let _pPAI_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pPAI));
    hr = ((*(*pFI).lpVtbl).QueryInterface)(
        pFI,
        core::ptr::addr_of!(IID_IParentAndItem).cast(),
        core::ptr::addr_of_mut!(pPAI).cast(),
    );
    if hr >= 0 {
        return ((*(*pPAI).lpVtbl).GetParentAndItem)(pPAI, core::ptr::null_mut(), ppsf.cast(), ppidlChild);
    }
    hr
}

/// `static HRESULT CFolder::GetUIObjectFromVariant(VARIANT &vItem, REFIID, void**)` (upstream
/// a5f51269c88): a UI object for what a script passed — a path / CSIDL, or a FolderItems
/// collection (whose items must share one parent folder).
pub unsafe fn CFolder_GetUIObjectFromVariant(vItem: *mut VARIANT, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    let hWnd: HWND = core::ptr::null_mut();
    let mut pidlOneItem = CComHeapPtr::<ITEMIDLIST>::empty();
    if VariantToIdlist(vItem.cast(), pidlOneItem.as_mut_slot().cast()) >= 0 {
        return SHELL_GetUIObjectOfAbsoluteItem(hWnd, pidlOneItem.as_raw() as PCIDLIST_ABSOLUTE, riid.cast(), ppv);
    }

    let mut hr: HRESULT = E_NOTIMPL;
    let mut pItems: *mut FolderItems = core::ptr::null_mut();
    let _pItems_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pItems));
    if VariantQueryInterface(vItem, core::ptr::addr_of!(IID_FolderItems).cast(), core::ptr::addr_of_mut!(pItems).cast()) >= 0 {
        let mut count: LONG = 0;
        hr = ((*(*pItems).lpVtbl).get_Count)(pItems, &mut count);
        if hr < 0 {
            return hr;
        }
        if count <= 0 {
            return HRESULT_FROM_WIN32_ERROR_NO_DATA;
        }

        let ppidls = SHAlloc((core::mem::size_of::<LPITEMIDLIST>() * count as usize) as _) as *mut LPITEMIDLIST;
        if ppidls.is_null() {
            return E_OUTOFMEMORY;
        }
        let mut pFolder: *mut IShellFolder = core::ptr::null_mut();
        let _pFolder_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pFolder));
        let mut i: UINT = 0;
        while i < count as UINT {
            let ppsf: *mut *mut IShellFolder = if i == 0 { &mut pFolder } else { core::ptr::null_mut() };
            hr = GetFolderItemParentAndChild(pItems, i, ppsf, ppidls.add(i as usize).cast());
            if hr < 0 {
                *ppidls.add(i as usize) = core::ptr::null_mut();
                count = i as LONG; // Don't free undefined items. Stop the loop.
            }
            i += 1;
        }

        if hr >= 0 {
            hr = ((*(*pFolder).lpVtbl).GetUIObjectOf)(
                pFolder,
                hWnd,
                count as UINT,
                ppidls as *const LPCITEMIDLIST,
                riid.cast(),
                core::ptr::null_mut(),
                ppv,
            );
        }
        _ILFreeaPidl(ppidls, count as UINT);
    }
    hr
}

/// `HRESULT CFolder::CopyMoveOperation(VARIANT &vItem, VARIANT vOptions, BOOL bCopy)`
/// (upstream c891aefdcff): drop the item(s) on this folder's IDropTarget, the same path a
/// drag and drop takes, with any FOF_* options riding on the data object.
unsafe fn CFolder_CopyMoveOperation(this: *mut CFolder, vItem: *mut VARIANT, vOptions: VARIANT, bCopy: BOOL) -> HRESULT {
    let mut psfCurrent_com: CComPtr<IShellFolder> = CComPtr::from_raw(core::ptr::null_mut());
    let mut hr = CFolder_GetShellFolder_body(this, &mut psfCurrent_com);
    let mut psfCurrent: *mut IShellFolder = psfCurrent_com.Detach();
    let _psfCurrent_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psfCurrent));
    if hr < 0 {
        return hr;
    }

    let mut pDT: *mut IDropTarget = core::ptr::null_mut();
    let _pDT_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pDT));
    hr = ((*(*psfCurrent).lpVtbl).CreateViewObject)(
        psfCurrent,
        core::ptr::null_mut(), // GetHwnd()
        core::ptr::addr_of!(IID_IDropTarget).cast(),
        core::ptr::addr_of_mut!(pDT).cast(),
    );
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut pDO: *mut IDataObject = core::ptr::null_mut();
    let _pDO_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pDO));
    hr = CFolder_GetUIObjectFromVariant(vItem, core::ptr::addr_of!(IID_IDataObject).cast(), core::ptr::addr_of_mut!(pDO).cast());
    if hr == HRESULT_FROM_WIN32_ERROR_NO_DATA {
        return S_FALSE;
    }
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    // Diverges from the C: it converts `vOptions` IN PLACE, but a by-value VARIANT parameter is
    // a shallow copy the caller still owns, so turning a VT_BSTR option into VT_I4 there frees
    // the caller's string under it. Convert into a local and clear that instead.
    let mut vFlags: VARIANT = core::mem::zeroed();
    if VariantChangeType(&mut vFlags, &vOptions, 0, VT_I4 as VARTYPE) >= 0 {
        let flags: UINT = (V_I4!(&vFlags) as UINT) & !((FOF_MULTIDESTFILES | FOF_WANTMAPPINGHANDLE) as UINT);
        if flags != 0 {
            if g_cf_FileOpFlags == 0 {
                g_cf_FileOpFlags = RegisterClipboardFormatW(CPP_COM_WSTR_FILEOPFLAGS.as_ptr()) as UINT;
            }
            DataObj_SetDWORD(pDO, g_cf_FileOpFlags, flags);
        }
    }
    VariantClear(&mut vFlags);
    let grfKeyState: DWORD = (MK_LBUTTON | if bCopy != 0 { MK_CONTROL } else { MK_SHIFT }) as DWORD;
    hr = SH32_SimulateDropWithSite(
        pDT.cast(),
        pDO.cast(),
        grfKeyState,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(), // GetSite()
    );
    if hr >= 0 { S_OK } else { S_FALSE }
}

pub unsafe fn CFolder_MoveHere_body(this: *mut CFolder, vItem: VARIANT, vOptions: VARIANT) -> HRESULT {
    let mut vItem = vItem;
    CFolder_CopyMoveOperation(this, &mut vItem, vOptions, FALSE) // upstream c891aefdcff
}

pub unsafe fn CFolder_CopyHere_body(this: *mut CFolder, vItem: VARIANT, vOptions: VARIANT) -> HRESULT {
    let mut vItem = vItem;
    CFolder_CopyMoveOperation(this, &mut vItem, vOptions, TRUE) // upstream c891aefdcff
}

pub unsafe fn CFolder_GetDetailsOf_body(this: *mut CFolder, vItem: VARIANT, iColumn: i32, pbs: *mut BSTR) -> HRESULT {
    // upstream c891aefdcff
    let mut psf_com: CComPtr<IShellFolder> = CComPtr::from_raw(core::ptr::null_mut());
    let mut hr = CFolder_GetShellFolder_body(this, &mut psf_com);
    let mut psf: *mut IShellFolder = psf_com.Detach();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    if hr < 0 {
        return hr;
    }

    static EMPTY: [u16; 1] = [0];
    let pidlItem = CComHeapPtr::<ITEMIDLIST>::new(CFolderItem_CloneLeafPidl(&vItem).cast());
    if !pidlItem.as_raw().is_null() && iColumn == CFOLDER_INFOTIPCOLUMN {
        let mut pszTip: PWSTR = core::ptr::null_mut();
        hr = SHELL_QueryInfoTipAlloc(psf, QITIPF_DEFAULT as DWORD, pidlItem.as_raw() as LPCITEMIDLIST, &mut pszTip);
        if hr >= 0 {
            hr = SHELL_SysAllocString(pszTip, pbs);
            SHFree(pszTip.cast());
            return hr;
        }
    } else {
        let mut v: VARIANT = core::mem::zeroed();
        if !pbs.is_null()
            && SHELL_GetDetailsOfAsStringVariantSF(psf, pidlItem.as_raw() as PCUITEMID_CHILD, iColumn as UINT, &mut v) >= 0
        {
            *pbs = V_BSTR!(&v);
            return S_OK;
        }
    }
    SHELL_SysAllocString(EMPTY.as_ptr(), pbs)
}

pub unsafe fn CFolder_get_Self_body(this: *mut CFolder, ppfi: *mut *mut FolderItem) -> HRESULT {
    if ppfi.is_null() {
        return E_POINTER;
    }

    CFolderItem_CreateInstance(
        this.cast(),
        (*this).m_idlist as LPITEMIDLIST,
        core::ptr::addr_of!(IID_FolderItem), (ppfi).cast()
    )
}

pub unsafe fn CFolder_get_OfflineStatus_body(this: *mut CFolder, pul: *mut LONG) -> HRESULT { E_NOTIMPL }

pub unsafe fn CFolder_Synchronize_body(this: *mut CFolder) -> HRESULT { E_NOTIMPL }

pub unsafe fn CFolder_get_HaveToShowWebViewBarricade_body(this: *mut CFolder, pbHaveToShowWebViewBarricade: *mut VARIANT_BOOL) -> HRESULT { E_NOTIMPL }

pub unsafe fn CFolder_DismissedWebViewBarricade_body(this: *mut CFolder) -> HRESULT { E_NOTIMPL }
