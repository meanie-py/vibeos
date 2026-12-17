use crate::prelude::*;
// Renamed imports of each symbol's one declaration: a crate export or the island's.
use crate::island::HeapAlloc as cpp_com_HeapAlloc;
use crate::island::HeapFree as cpp_com_HeapFree;
// The crate's own functions: the definition is the declaration.
use crate::wine::pidl::ILClone;
use crate::desktop_folder_tu::SHGetDesktopFolder;
use crate::shell32::CFolderItemVerbs::CFolderItemVerbs_CreateInstance;
use crate::shell32::CFolderItemVerbs::CFolderItemVerbs_Init_body;
use crate::cfs_folder::DATE;
use crate::def_view_support::IsEqualCLSID;
use crate::shell_link::LCID;
use crate::drv_def_ext::ShellObjectCreator;
use crate::shellcom::USHORT;
use crate::cfs_folder::DosDateTimeToVariantTime;
use crate::shell32::CFolder::{CFolder_CreateInstanceFromFolder, CFOLDER_INFOTIPCOLUMN};
use crate::shell32::CFolderItems::CFolderItems_InvokeVerbHelper;
use crate::shell32::folderitemverbs_support::ShellIContextMenu;
use crate::shell32::prop::{
    SHELL_GetPropertyKeyFromString, VariantDerefVariant, PKEY_ItemTypeText, VT_BYREF, VT_DISPATCH,
};
use crate::shell32::utils::SHGetAttributes;
use crate::shell32::sdk_consts::VT_EMPTY;
use crate::shell_dispatch::{VARIANT_FALSE, VARIANT_TRUE};
use crate::shellutils::{SHELL_SysAllocString, SHILClone, SHILCloneParent};
use crate::wine::pidl::SHGetDataFromIDListW;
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

// Deterministic COM scaffold for CFolderItem; method bodies are generated separately.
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
pub struct CFolderItem {
    // Since upstream c891aefdcff this is a FolderItem2 (FolderItem + InvokeVerbEx +
    // ExtendedProperty); its vtable is `CFOLDERITEM_FOLDERITEM_VTBL`, a FolderItem2Vtbl whose
    // FolderItem prefix this field's `*const FolderItemVtbl` points at.
    pub FolderItem_iface: FolderItem,
    pub ref_count: core::sync::atomic::AtomicI32,
    pub m_pTypeInfo: *mut ITypeInfo,
    pub m_idlist: *mut ITEMIDLIST,
    pub m_Folder: *mut Folder,
    // upstream c891aefdcff: `public IParentAndItem`.
    pub IParentAndItem_iface: IParentAndItem,
}

unsafe fn CFolderItem_cpp_com_assign_m_pTypeInfo(this: *mut CFolderItem, value: *mut ITypeInfo) {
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

unsafe fn CFolderItem_cpp_com_assign_m_Folder(this: *mut CFolderItem, value: *mut Folder) {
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

unsafe extern "system" fn CFolderItem_FolderItem_QueryInterface(This: *mut FolderItem, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CFolderItem_FolderItem_AddRef(This: *mut FolderItem) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_AddRef(this)
}
unsafe extern "system" fn CFolderItem_FolderItem_Release(This: *mut FolderItem) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_Release(this)
}
unsafe extern "system" fn CFolderItem_FolderItem_GetTypeInfoCount(This: *mut FolderItem, pctinfo: *mut UINT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_GetTypeInfoCount_v1_body(this, pctinfo)
}
unsafe extern "system" fn CFolderItem_FolderItem_GetTypeInfo(This: *mut FolderItem, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_GetTypeInfo_v1_body(this, iTInfo, lcid, ppTInfo)
}
unsafe extern "system" fn CFolderItem_FolderItem_GetIDsOfNames(This: *mut FolderItem, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_GetIDsOfNames_v1_body(this, riid, rgszNames, cNames, lcid, rgDispId)
}
unsafe extern "system" fn CFolderItem_FolderItem_Invoke(This: *mut FolderItem, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_Invoke_v1_body(this, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_Application(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_Application_body(this, ppid)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_Parent(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_Parent_body(this, ppid)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_Name(This: *mut FolderItem, pbs: *mut BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_Name_body(this, pbs)
}
unsafe extern "system" fn CFolderItem_FolderItem_put_Name(This: *mut FolderItem, bs: BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_put_Name_body(this, bs)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_Path(This: *mut FolderItem, pbs: *mut BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_Path_body(this, pbs)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_GetLink(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_GetLink_body(this, ppid)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_GetFolder(This: *mut FolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_GetFolder_body(this, ppid)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_IsLink(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_IsLink_body(this, pb)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_IsFolder(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_IsFolder_body(this, pb)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_IsFileSystem(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_IsFileSystem_body(this, pb)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_IsBrowsable(This: *mut FolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_IsBrowsable_body(this, pb)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_ModifyDate(This: *mut FolderItem, pdt: *mut DATE) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_ModifyDate_body(this, pdt)
}
unsafe extern "system" fn CFolderItem_FolderItem_put_ModifyDate(This: *mut FolderItem, dt: DATE) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_put_ModifyDate_body(this, dt)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_Size(This: *mut FolderItem, pul: *mut LONG) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_Size_body(this, pul)
}
unsafe extern "system" fn CFolderItem_FolderItem_get_Type(This: *mut FolderItem, pbs: *mut BSTR) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_get_Type_body(this, pbs)
}
unsafe extern "system" fn CFolderItem_FolderItem_Verbs(This: *mut FolderItem, ppfic: *mut *mut FolderItemVerbs) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_Verbs_body(this, ppfic)
}
unsafe extern "system" fn CFolderItem_FolderItem_InvokeVerb(This: *mut FolderItem, vVerb: VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_InvokeVerb_body(this, vVerb)
}

unsafe extern "system" fn CFolderItem_FolderItem2_InvokeVerbEx(This: *mut FolderItem, vVerb: VARIANT, vArgs: VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_InvokeVerbEx_body(this, vVerb, vArgs)
}
unsafe extern "system" fn CFolderItem_FolderItem2_ExtendedProperty(This: *mut FolderItem, bsPropName: BSTR, pv: *mut VARIANT) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, FolderItem_iface)) as *mut CFolderItem;
    CFolderItem_ExtendedProperty_body(this, bsPropName, pv)
}

unsafe extern "system" fn CFolderItem_IParentAndItem_QueryInterface(This: *mut IParentAndItem, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, IParentAndItem_iface)) as *mut CFolderItem;
    CFolderItem_QueryInterface(this, riid, ppvObject)
}
unsafe extern "system" fn CFolderItem_IParentAndItem_AddRef(This: *mut IParentAndItem) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, IParentAndItem_iface)) as *mut CFolderItem;
    CFolderItem_AddRef(this)
}
unsafe extern "system" fn CFolderItem_IParentAndItem_Release(This: *mut IParentAndItem) -> ULONG {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, IParentAndItem_iface)) as *mut CFolderItem;
    CFolderItem_Release(this)
}
unsafe extern "system" fn CFolderItem_IParentAndItem_SetParentAndItem(This: *mut IParentAndItem, pidlParent: PCIDLIST_ABSOLUTE, psf: *mut IShellFolder, pidlChild: PCUITEMID_CHILD) -> HRESULT {
    let _ = (This, pidlParent, psf, pidlChild);
    E_NOTIMPL
}
unsafe extern "system" fn CFolderItem_IParentAndItem_GetParentAndItem(This: *mut IParentAndItem, ppidlParent: *mut PIDLIST_ABSOLUTE, ppsf: *mut *mut IShellFolder, ppidlChild: *mut PITEMID_CHILD) -> HRESULT {
    let this = (This as *mut u8).sub(core::mem::offset_of!(CFolderItem, IParentAndItem_iface)) as *mut CFolderItem;
    CFolderItem_GetParentAndItem_body(this, ppidlParent, ppsf, ppidlChild)
}

pub static CFOLDERITEM_IPARENTANDITEM_VTBL: IParentAndItemVtbl = IParentAndItemVtbl {
    QueryInterface: CFolderItem_IParentAndItem_QueryInterface,
    AddRef: CFolderItem_IParentAndItem_AddRef,
    Release: CFolderItem_IParentAndItem_Release,
    SetParentAndItem: CFolderItem_IParentAndItem_SetParentAndItem,
    GetParentAndItem: CFolderItem_IParentAndItem_GetParentAndItem,
};

pub static CFOLDERITEM_FOLDERITEM_VTBL: FolderItem2Vtbl = FolderItem2Vtbl { base: FolderItemVtbl {
    QueryInterface: CFolderItem_FolderItem_QueryInterface,
    AddRef: CFolderItem_FolderItem_AddRef,
    Release: CFolderItem_FolderItem_Release,
    GetTypeInfoCount: CFolderItem_FolderItem_GetTypeInfoCount,
    GetTypeInfo: CFolderItem_FolderItem_GetTypeInfo,
    GetIDsOfNames: CFolderItem_FolderItem_GetIDsOfNames,
    Invoke: CFolderItem_FolderItem_Invoke,
    get_Application: CFolderItem_FolderItem_get_Application,
    get_Parent: CFolderItem_FolderItem_get_Parent,
    get_Name: CFolderItem_FolderItem_get_Name,
    put_Name: CFolderItem_FolderItem_put_Name,
    get_Path: CFolderItem_FolderItem_get_Path,
    get_GetLink: CFolderItem_FolderItem_get_GetLink,
    get_GetFolder: CFolderItem_FolderItem_get_GetFolder,
    get_IsLink: CFolderItem_FolderItem_get_IsLink,
    get_IsFolder: CFolderItem_FolderItem_get_IsFolder,
    get_IsFileSystem: CFolderItem_FolderItem_get_IsFileSystem,
    get_IsBrowsable: CFolderItem_FolderItem_get_IsBrowsable,
    get_ModifyDate: CFolderItem_FolderItem_get_ModifyDate,
    put_ModifyDate: CFolderItem_FolderItem_put_ModifyDate,
    get_Size: CFolderItem_FolderItem_get_Size,
    get_Type: CFolderItem_FolderItem_get_Type,
    Verbs: CFolderItem_FolderItem_Verbs,
    InvokeVerb: CFolderItem_FolderItem_InvokeVerb,
},
    InvokeVerbEx: CFolderItem_FolderItem2_InvokeVerbEx,
    ExtendedProperty: CFolderItem_FolderItem2_ExtendedProperty,
};

unsafe fn CFolderItem_QueryInterface(
    this: *mut CFolderItem, riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IUnknown)) || cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_FolderItem)) {
        *ppv = core::ptr::addr_of_mut!((*this).FolderItem_iface) as *mut core::ffi::c_void;
    }
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_FolderItem2)) {
        *ppv = core::ptr::addr_of_mut!((*this).FolderItem_iface) as *mut core::ffi::c_void;
    }
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IDispatch)) {
        *ppv = core::ptr::addr_of_mut!((*this).FolderItem_iface) as *mut core::ffi::c_void;
    }
    else if cpp_com_iid_equal(riid, core::ptr::addr_of!(IID_IParentAndItem).cast()) {
        *ppv = core::ptr::addr_of_mut!((*this).IParentAndItem_iface) as *mut core::ffi::c_void;
    }
    else { return E_NOINTERFACE; }
    CFolderItem_AddRef(this);
    S_OK
}

unsafe fn CFolderItem_AddRef(this: *mut CFolderItem) -> ULONG {
    (*this).ref_count.fetch_add(1, core::sync::atomic::Ordering::SeqCst) as ULONG + 1
}

unsafe fn CFolderItem_Release(this: *mut CFolderItem) -> ULONG {
    let refs = (*this).ref_count.fetch_sub(1, core::sync::atomic::Ordering::SeqCst) - 1;
    if refs == 0 {
        CFolderItem_dtor_body(this);
        CFolderItem_cpp_com_assign_m_pTypeInfo(this, core::ptr::null_mut());
        if !(*this).m_idlist.is_null() { CoTaskMemFree((*this).m_idlist.cast()); }
        CFolderItem_cpp_com_assign_m_Folder(this, core::ptr::null_mut());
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
pub unsafe fn CFolderItem_CreateInstance(
    folder: *mut Folder,
    idlist: LPCITEMIDLIST,
    riid: REFIID, ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if ppv.is_null() { return E_POINTER; }
    *ppv = core::ptr::null_mut();
    let this = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, core::mem::size_of::<CFolderItem>()) as *mut CFolderItem;
    if this.is_null() { return E_OUTOFMEMORY; }
    core::ptr::write(this, CFolderItem {
        FolderItem_iface: FolderItem { lpVtbl: core::ptr::addr_of!(CFOLDERITEM_FOLDERITEM_VTBL.base) },
        ref_count: core::sync::atomic::AtomicI32::new(1),
        m_pTypeInfo: core::mem::zeroed(),
        m_idlist: core::mem::zeroed(),
        m_Folder: core::mem::zeroed(),
        IParentAndItem_iface: IParentAndItem { lpVtbl: core::ptr::addr_of!(CFOLDERITEM_IPARENTANDITEM_VTBL) },
    });
    Shell32RustObjectLock();
    CFolderItem_ctor_body(this);
    let mut hr = CFolderItem_Initialize_body(this, folder, idlist);
    if hr >= 0 {
        hr = CFolderItem_QueryInterface(this, riid, ppv);
    }
    CFolderItem_Release(this);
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

// Deterministic from shldisp.h: `interface FolderItem2 : FolderItem`. Nested rather than
// flattened so the FolderItem thunks above keep their `*mut FolderItem` receivers; #[repr(C)]
// puts the two FolderItem2 slots straight after FolderItem's, as the C vtable has them.
#[repr(C)]
pub struct FolderItem2Vtbl {
    pub base: FolderItemVtbl,
    pub InvokeVerbEx: unsafe extern "system" fn(This: *mut FolderItem, vVerb: VARIANT, vArgs: VARIANT) -> HRESULT,
    pub ExtendedProperty: unsafe extern "system" fn(This: *mut FolderItem, bsPropName: BSTR, pv: *mut VARIANT) -> HRESULT,
}
extern "C" {
    pub static IID_FolderItem2: IID;
}

// shobjidl.idl `IParentAndItem`, in the crate's `lpVtbl` shape (the island's is an opaque
// bindgen class). Shared with CFolder.rs, which reaches a FolderItem's parent through it.
#[repr(C)]
pub struct IParentAndItem {
    pub lpVtbl: *const IParentAndItemVtbl,
}
#[repr(C)]
pub struct IParentAndItemVtbl {
    pub QueryInterface: unsafe extern "system" fn(This: *mut IParentAndItem, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IParentAndItem) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IParentAndItem) -> ULONG,
    pub SetParentAndItem: unsafe extern "system" fn(This: *mut IParentAndItem, pidlParent: PCIDLIST_ABSOLUTE, psf: *mut IShellFolder, pidlChild: PCUITEMID_CHILD) -> HRESULT,
    pub GetParentAndItem: unsafe extern "system" fn(This: *mut IParentAndItem, ppidlParent: *mut PIDLIST_ABSOLUTE, ppsf: *mut *mut IShellFolder, ppidlChild: *mut PITEMID_CHILD) -> HRESULT,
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

pub unsafe fn CFolderItem_EnsureTILoaded_body(this: *mut CFolderItem, lcid: LCID) -> HRESULT {
    // ATL `IDispatchImpl<T, piid, plibid = &CAtlModule::m_libid, wMajor = 1,
    // wMinor = 0>` (atlcom.h:1508) -- these are TEMPLATE PARAMETERS, compile-time
    // constants, NOT members. This class is `IDispatchImpl<FolderItem, &IID_FolderItem>`,
    // so piid is that IID and the other three take ATL's defaults. Upstream c891aefdcff made
    // the class `IDispatchImpl<FolderItem2, &IID_FolderItem2>`, so script sees the two new
    // methods.
    let piid: *const GUID = &IID_FolderItem2;
    let plibid: *const GUID = core::ptr::addr_of!(LIBID_Shell32).cast();
    let wMajor: WORD = 1;
    let wMinor: WORD = 0;
    let mut hr: HRESULT = S_OK;
    if (*this).m_pTypeInfo != core::ptr::null_mut() {
        return hr;
    }

    if IsEqualCLSID(&CLSID_NULL, plibid) != 0 {
        OutputDebugStringA(b"IDispatchImpl: plibid is CLSID_NULL!\r\n\0".as_ptr() as *const _);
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
        (&mut spTypeLib as *mut *mut ITypeLib).cast(),
    );

    if hr >= 0 {
        hr = ((*(*spTypeLib).lpVtbl).GetTypeInfoOfGuid)(
            spTypeLib,
            piid.cast(),
            &mut (*this).m_pTypeInfo,
        );
    }

    hr
}

pub unsafe fn CFolderItem_ctor_body(this: *mut CFolderItem) -> () {}

pub unsafe fn CFolderItem_dtor_body(this: *mut CFolderItem) -> () {}

pub unsafe fn CFolderItem_Initialize_body(this: *mut CFolderItem, folder: *mut Folder, idlist: LPCITEMIDLIST) -> HRESULT {
    CFolderItem_cpp_com_assign_m_Folder(this, folder);
    // upstream c891aefdcff: fail on OOM instead of carrying a NULL PIDL.
    SHILClone(idlist, core::ptr::addr_of_mut!((*this).m_idlist).cast())
}

/// `inline HRESULT CFolderItem::GetParentShellFolderAndItem(REFIID, void**, PCUITEMID_CHILD&)`
/// (upstream c891aefdcff): bind to this item's parent folder.
#[inline]
unsafe fn CFolderItem_GetParentShellFolderAndItem(this: *mut CFolderItem, riid: *const GUID, ppv: *mut *mut c_void, pidlLast: *mut LPCITEMIDLIST) -> HRESULT {
    SHBindToParent((*this).m_idlist.cast(), riid.cast(), ppv.cast(), pidlLast)
}

/// `static HRESULT CFolderItem::GetParentAndItem(const VARIANT *pV, IParentAndItem **ppPAI)`
/// (upstream c891aefdcff): the IParentAndItem of the object a VT_DISPATCH variant holds. Named
/// apart from the IParentAndItem method of the same C++ name.
pub unsafe fn CFolderItem_GetParentAndItemFromVariant(pV: *const VARIANT, ppPAI: *mut *mut IParentAndItem) -> HRESULT {
    if pV.is_null() {
        return E_POINTER;
    }
    let pV = VariantDerefVariant(pV);

    let vt = V_VT!(pV);
    let pUnk: *mut IUnknown = if vt == (VT_DISPATCH | VT_BYREF) {
        let pp = (*pV).n1.n2.n3.ppdispVal;
        if pp.is_null() { core::ptr::null_mut() } else { (*pp).cast() }
    } else if vt == VT_DISPATCH {
        (*pV).n1.n2.n3.pdispVal.cast()
    } else {
        core::ptr::null_mut()
    };
    if pUnk.is_null() {
        return E_INVALIDARG;
    }
    ((*(*pUnk).lpVtbl).QueryInterface)(pUnk, core::ptr::addr_of!(IID_IParentAndItem).cast(), ppPAI.cast())
}

/// `static PITEMID_CHILD CFolderItem::CloneLeafPidl(const VARIANT *pV)` (upstream
/// c891aefdcff): a copy of the child PIDL of the FolderItem in `pV`, or NULL.
pub unsafe fn CFolderItem_CloneLeafPidl(pV: *const VARIANT) -> PITEMID_CHILD {
    let mut pPAI: *mut IParentAndItem = core::ptr::null_mut();
    let _pPAI_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pPAI));
    let mut pidl: PITEMID_CHILD = core::ptr::null_mut();
    if CFolderItem_GetParentAndItemFromVariant(pV, &mut pPAI) >= 0
        && ((*(*pPAI).lpVtbl).GetParentAndItem)(pPAI, core::ptr::null_mut(), core::ptr::null_mut(), &mut pidl) >= 0
    {
        return pidl;
    }
    core::ptr::null_mut()
}

/// `HRESULT CFolderItem::GetFindDataFromIDList(WIN32_FIND_DATA &wfd)` (upstream c891aefdcff).
unsafe fn CFolderItem_GetFindDataFromIDList(this: *mut CFolderItem, wfd: *mut WIN32_FIND_DATAW) -> HRESULT {
    let mut psf: *mut IShellFolder2 = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut pidlLeaf: LPCITEMIDLIST = core::ptr::null();
    let hr = CFolderItem_GetParentShellFolderAndItem(this, core::ptr::addr_of!(IID_IShellFolder2), core::ptr::addr_of_mut!(psf).cast(), &mut pidlLeaf);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }
    SHGetDataFromIDListW(psf.cast(), pidlLeaf, SHGDFIL_FINDDATA as INT, wfd.cast(), core::mem::size_of::<WIN32_FIND_DATAW>() as INT)
}

/// `HRESULT CFolderItem::HasAttribute(DWORD sfgaof, VARIANT_BOOL *pB)` (upstream c891aefdcff).
unsafe fn CFolderItem_HasAttribute(this: *mut CFolderItem, sfgaof: DWORD, pB: *mut VARIANT_BOOL) -> HRESULT {
    *pB = if SHGetAttributes(core::ptr::null_mut(), (*this).m_idlist.cast(), sfgaof) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    S_OK
}

/// `HRESULT CFolderItem::GetExtendedProperty(REFPROPERTYKEY pkey, VARIANT *pv)` (upstream
/// c891aefdcff): IShellFolder2::GetDetailsEx on the parent; a PROPERTYKEY is an SHCOLUMNID.
unsafe fn CFolderItem_GetExtendedProperty(this: *mut CFolderItem, pkey: *const PROPERTYKEY, pv: *mut VARIANT) -> HRESULT {
    let mut psf: *mut IShellFolder2 = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut pidlLeaf: LPCITEMIDLIST = core::ptr::null();
    let hr = CFolderItem_GetParentShellFolderAndItem(this, core::ptr::addr_of!(IID_IShellFolder2), core::ptr::addr_of_mut!(psf).cast(), &mut pidlLeaf);
    if hr < 0 {
        return hr;
    }
    ((*(*psf).lpVtbl).GetDetailsEx)(psf, pidlLeaf.cast(), pkey.cast(), pv.cast())
}

pub unsafe fn CFolderItem_get_Application_body(this: *mut CFolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    ((*(*(*this).m_Folder).lpVtbl).get_Application)((*this).m_Folder, ppid)
}

pub unsafe fn CFolderItem_GetTypeInfoCount_v1_body(this: *mut CFolderItem, pctinfo: *mut UINT) -> HRESULT {
    if pctinfo.is_null() {
        return E_POINTER;
    }
    *pctinfo = 1;
    return S_OK;
}

pub unsafe fn CFolderItem_get_Parent_body(this: *mut CFolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    // upstream c891aefdcff: the parent Folder's IDispatch, reported as success.
    if ppid.is_null() {
        return E_INVALIDARG;
    }
    ((*(*(*this).m_Folder).lpVtbl).QueryInterface)((*this).m_Folder, core::ptr::addr_of!(IID_IDispatch).cast(), ppid.cast())
}

pub unsafe fn CFolderItem_GetTypeInfo_v1_body(this: *mut CFolderItem, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    if iTInfo != 0 {
        return DISP_E_BADINDEX;
    }
    if ppTInfo.is_null() {
        return E_POINTER;
    }

    let hr = CFolderItem_EnsureTILoaded_body(this, lcid);
    let type_info = (*this).m_pTypeInfo;
    *ppTInfo = type_info;
    if !type_info.is_null() {
        ((*(*type_info).lpVtbl).AddRef)(type_info);
    }

    hr
}

pub unsafe fn CFolderItem_get_Name_body(this: *mut CFolderItem, pbs: *mut BSTR) -> HRESULT {
    *pbs = core::ptr::null_mut();

    // upstream c891aefdcff: the parent as a plain IShellFolder (not every folder is an
    // IShellFolder2, and GetDisplayNameOf needs only the base interface).
    let mut Parent: *mut IShellFolder = core::ptr::null_mut();
    let _Parent_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(Parent));
    let mut last_part: LPCITEMIDLIST = core::ptr::null();
    let mut hr = CFolderItem_GetParentShellFolderAndItem(this, core::ptr::addr_of!(IID_IShellFolder), core::ptr::addr_of_mut!(Parent).cast(), &mut last_part);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut strret: STRRET = core::mem::zeroed();
    hr = ((*(*Parent).lpVtbl).GetDisplayNameOf)(Parent, last_part, SHGDN_INFOLDER, core::ptr::addr_of_mut!(strret).cast());
    if !FAILED_UNEXPECTEDLY!(hr) {
        hr = StrRetToBSTR(&mut strret, last_part, pbs);
    }

    hr
}

pub unsafe fn CFolderItem_GetIDsOfNames_v1_body(this: *mut CFolderItem, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut hr = CFolderItem_EnsureTILoaded_body(this, lcid);
    if hr >= 0 {
        let p_type_info = (*this).m_pTypeInfo;
        hr = ((*(*p_type_info).lpVtbl).GetIDsOfNames)(p_type_info, rgszNames, cNames, rgDispId);
    }
    hr
}

pub unsafe fn CFolderItem_Invoke_v1_body(this: *mut CFolderItem, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut hr: HRESULT = CFolderItem_EnsureTILoaded_body(this, lcid);
    if hr >= 0 {
        hr = ((*(*(*this).m_pTypeInfo).lpVtbl).Invoke)(
            (*this).m_pTypeInfo,
            this.cast(),
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
    }
    hr
}

pub unsafe fn CFolderItem_put_Name_body(this: *mut CFolderItem, bs: BSTR) -> HRESULT {
    // upstream c891aefdcff: rename through the parent, then follow the item to its new PIDL.
    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut pidlLeaf: LPCITEMIDLIST = core::ptr::null();
    let mut hr = CFolderItem_GetParentShellFolderAndItem(this, core::ptr::addr_of!(IID_IShellFolder), core::ptr::addr_of_mut!(psf).cast(), &mut pidlLeaf);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut pidlNew: LPITEMIDLIST = core::ptr::null_mut();
    hr = ((*(*psf).lpVtbl).SetNameOf)(psf, core::ptr::null_mut(), pidlLeaf.cast(), bs, SHGDN_INFOLDER, core::ptr::addr_of_mut!(pidlNew).cast());
    if hr >= 0 && !pidlNew.is_null() {
        let mut pidlClone: LPITEMIDLIST = ILClone((*this).m_idlist.cast());
        ILRemoveLastID(pidlClone);
        if !pidlClone.is_null() && SHILAppend(pidlNew, &mut pidlClone) >= 0 {
            if !(*this).m_idlist.is_null() {
                CoTaskMemFree((*this).m_idlist.cast());
            }
            (*this).m_idlist = pidlClone.cast();
        }
    }
    hr
}

pub unsafe fn CFolderItem_get_Path_body(this: *mut CFolderItem, pbs: *mut BSTR) -> HRESULT {
    let mut psfDesktop: *mut IShellFolder = core::ptr::null_mut();
    let _psfDesktop_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psfDesktop));
    let mut hr: HRESULT = unsafe { SHGetDesktopFolder(&mut psfDesktop) };
    if !(hr >= 0) {
        return hr;
    }

    let mut strret = core::mem::MaybeUninit::<STRRET>::uninit();
    hr = unsafe {
        ((*(*psfDesktop).lpVtbl).GetDisplayNameOf)(
            psfDesktop,
            (*this).m_idlist.cast(),
            SHGDN_FORPARSING,
            strret.as_mut_ptr().cast(),
        )
    };
    if ((hr) < 0) {
        unsafe {
            ((*(*psfDesktop).lpVtbl).Release)(psfDesktop);
            psfDesktop = core::ptr::null_mut();
        }
        return hr;
    }

    hr = unsafe { StrRetToBSTR(strret.as_mut_ptr(), core::ptr::null(), pbs) };
    unsafe {
        ((*(*psfDesktop).lpVtbl).Release)(psfDesktop);
        psfDesktop = core::ptr::null_mut();
    }
    hr
}

pub unsafe fn CFolderItem_get_GetLink_body(this: *mut CFolderItem, ppid: *mut *mut IDispatch) -> HRESULT { E_NOTIMPL }

pub unsafe fn CFolderItem_get_GetFolder_body(this: *mut CFolderItem, ppid: *mut *mut IDispatch) -> HRESULT {
    // upstream c891aefdcff: this item as a Folder, sharing our Folder's Application.
    CFolder_CreateInstanceFromFolder(
        (*this).m_idlist.cast(),
        (*this).m_Folder.cast(),
        core::ptr::addr_of!(IID_IDispatch).cast(),
        ppid.cast(),
    )
}

// upstream c891aefdcff: the four SFGAO_* getters.
pub unsafe fn CFolderItem_get_IsLink_body(this: *mut CFolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    CFolderItem_HasAttribute(this, SFGAO_LINK as DWORD, pb)
}

pub unsafe fn CFolderItem_get_IsFolder_body(this: *mut CFolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    CFolderItem_HasAttribute(this, SFGAO_FOLDER as DWORD, pb)
}

pub unsafe fn CFolderItem_get_IsFileSystem_body(this: *mut CFolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    CFolderItem_HasAttribute(this, SFGAO_FILESYSTEM as DWORD, pb)
}

pub unsafe fn CFolderItem_get_IsBrowsable_body(this: *mut CFolderItem, pb: *mut VARIANT_BOOL) -> HRESULT {
    CFolderItem_HasAttribute(this, SFGAO_BROWSABLE as DWORD, pb)
}

pub unsafe fn CFolderItem_get_ModifyDate_body(this: *mut CFolderItem, pdt: *mut DATE) -> HRESULT {
    // upstream c891aefdcff: last-write time, local, as an OLE date.
    let mut wfd: WIN32_FIND_DATAW = core::mem::zeroed();
    if CFolderItem_GetFindDataFromIDList(this, &mut wfd) >= 0 {
        let mut ft: FILETIME = core::mem::zeroed();
        FileTimeToLocalFileTime(&wfd.ftLastWriteTime, &mut ft);
        let mut dd: WORD = 0;
        let mut dt: WORD = 0;
        if FileTimeToDosDateTime(&ft, &mut dd, &mut dt) != 0 && DosDateTimeToVariantTime(dd, dt, pdt) != 0 {
            return S_OK;
        }
    }
    *pdt = 0.0;
    S_FALSE
}

pub unsafe fn CFolderItem_put_ModifyDate_body(this: *mut CFolderItem, dt: DATE) -> HRESULT { E_NOTIMPL }

pub unsafe fn CFolderItem_get_Size_body(this: *mut CFolderItem, pul: *mut LONG) -> HRESULT {
    // upstream c891aefdcff: the low 32 bits, as the LONG-typed property has always reported.
    let mut wfd: WIN32_FIND_DATAW = core::mem::zeroed();
    if CFolderItem_GetFindDataFromIDList(this, &mut wfd) >= 0 {
        *pul = wfd.nFileSizeLow as LONG;
        return S_OK;
    }
    *pul = 0;
    S_FALSE
}

pub unsafe fn CFolderItem_get_Type_body(this: *mut CFolderItem, pbs: *mut BSTR) -> HRESULT {
    // upstream c891aefdcff: PKEY_ItemTypeText as a string, else "" with S_FALSE.
    let mut v: VARIANT = core::mem::zeroed();
    V_VT!(&mut v) = VT_EMPTY as VARTYPE;
    if CFolderItem_GetExtendedProperty(this, &PKEY_ItemTypeText, &mut v) >= 0 {
        if VariantChangeType(&mut v, &v, 0, VT_BSTR as VARTYPE) >= 0 {
            *pbs = V_BSTR!(&v);
            return S_OK;
        }
        VariantClear(&mut v);
    }
    static EMPTY: [u16; 1] = [0];
    let hr = SHELL_SysAllocString(EMPTY.as_ptr(), pbs);
    if hr == S_OK { S_FALSE } else { hr }
}

pub unsafe fn CFolderItem_Verbs_body(this: *mut CFolderItem, ppfic: *mut *mut FolderItemVerbs) -> HRESULT {
    if ppfic.is_null() {
        return E_POINTER;
    }
    // C++: `new CComObject<CFolderItemVerbs>()`, then Init, then AddRef, then publish.
    // CFolderItemVerbs is Rust now, so this goes through its generated creator and the
    // rust_folderitemverbs_bridge.cpp shim that used to stand in for it is gone.
    //
    // REFCOUNTS MATCH, and that is the part worth checking: ATL's `new CComObject<T>()`
    // yields refcount 0 and the C++ then AddRefs to 1 before publishing. The generated
    // CreateInstance already returns its interface at 1 (it allocates at 1, QueryInterface
    // AddRefs to 2, then Releases back to 1), so publishing it directly is the same net 1 —
    // adding an AddRef here would leak the object forever.
    let mut verbs: *mut FolderItemVerbs = core::ptr::null_mut();
    let hr = CFolderItemVerbs_CreateInstance(
        core::ptr::null_mut(),
        core::ptr::addr_of!(IID_FolderItemVerbs).cast(),
        core::ptr::addr_of_mut!(verbs).cast(),
    );
    if ((hr) < 0) {
        return hr;
    }
    // `FolderItemVerbs_iface` is the FIRST field of the generated CFolderItemVerbs, so the
    // interface pointer and the object pointer are the same address.
    let hr = CFolderItemVerbs_Init_body(verbs.cast(), (*this).m_idlist.cast());
    if ((hr) < 0) {
        // The C++ `delete verbs` on the failure path; here the object is already
        // refcounted, so releasing it is what frees it.
        ((*(*verbs).lpVtbl).Release)(verbs);
        return hr;
    }
    *ppfic = verbs.cast();
    return S_OK;
}

pub unsafe fn CFolderItem_InvokeVerb_body(this: *mut CFolderItem, vVerb: VARIANT) -> HRESULT {
    // upstream c891aefdcff: InvokeVerbEx with no arguments.
    let mut empty: VARIANT = core::mem::zeroed();
    V_VT!(&mut empty) = VT_EMPTY as VARTYPE;
    CFolderItem_InvokeVerbEx_body(this, vVerb, empty)
}

// *** FolderItem2 methods *** (upstream c891aefdcff)

pub unsafe fn CFolderItem_InvokeVerbEx_body(this: *mut CFolderItem, vVerb: VARIANT, vArgs: VARIANT) -> HRESULT {
    let mut vVerb = vVerb;
    let mut vArgs = vArgs;
    let hWnd: HWND = core::ptr::null_mut(); // GetHwnd()
    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut pidlItem: LPCITEMIDLIST = core::ptr::null();
    let mut hr = CFolderItem_GetParentShellFolderAndItem(this, core::ptr::addr_of!(IID_IShellFolder), core::ptr::addr_of_mut!(psf).cast(), &mut pidlItem);
    if FAILED_UNEXPECTEDLY!(hr) {
        return hr;
    }

    let mut pCM: *mut ShellIContextMenu = core::ptr::null_mut();
    let _pCM_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pCM));
    hr = ((*(*psf).lpVtbl).GetUIObjectOf)(
        psf,
        hWnd,
        1,
        &pidlItem,
        core::ptr::addr_of!(IID_IContextMenu).cast(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(pCM).cast(),
    );
    if hr >= 0 {
        hr = CFolderItems_InvokeVerbHelper(hWnd, pCM, &mut vVerb, &mut vArgs, core::ptr::null_mut() /* GetSite() */);
    }
    hr
}

pub unsafe fn CFolderItem_ExtendedProperty_body(this: *mut CFolderItem, bsPropName: BSTR, pv: *mut VARIANT) -> HRESULT {
    if pv.is_null() {
        return E_INVALIDARG;
    }

    static WZ_INFOTIP: [u16; 8] = [
        b'I' as u16, b'n' as u16, b'f' as u16, b'o' as u16, b'T' as u16, b'i' as u16, b'p' as u16, 0,
    ];
    if lstrcmpiW(bsPropName, WZ_INFOTIP.as_ptr()) == 0 {
        let mut v: VARIANT = core::mem::zeroed();
        V_VT!(&mut v) = VT_DISPATCH as VARTYPE;
        (*(&mut v as *mut VARIANT)).n1.n2.n3.pdispVal = core::ptr::addr_of_mut!((*this).FolderItem_iface).cast();
        if ((*(*(*this).m_Folder).lpVtbl).GetDetailsOf)((*this).m_Folder, v, CFOLDER_INFOTIPCOLUMN, core::ptr::addr_of_mut!(V_BSTR!(pv))) >= 0 {
            V_VT!(pv) = VT_BSTR as VARTYPE;
            return S_OK;
        }
    }

    let mut pkeybuf: PROPERTYKEY = core::mem::zeroed();
    let pPK = SHELL_GetPropertyKeyFromString(bsPropName, &mut pkeybuf);
    if !pPK.is_null() && CFolderItem_GetExtendedProperty(this, pPK, pv) == S_OK {
        return S_OK;
    }

    V_VT!(pv) = VT_EMPTY as VARTYPE;
    S_FALSE
}

// *** IParentAndItem *** (upstream c891aefdcff)

pub unsafe fn CFolderItem_GetParentAndItem_body(this: *mut CFolderItem, ppidlParent: *mut PIDLIST_ABSOLUTE, ppsf: *mut *mut IShellFolder, ppidlChild: *mut PITEMID_CHILD) -> HRESULT {
    if !ppidlParent.is_null() {
        *ppidlParent = core::ptr::null_mut();
    }
    if !ppsf.is_null() {
        *ppsf = core::ptr::null_mut();
    }
    if !ppidlChild.is_null() {
        *ppidlChild = core::ptr::null_mut();
    }

    let mut hr: HRESULT = S_FALSE;
    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let _psf_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(psf));
    let mut pidlChild: LPCITEMIDLIST = core::ptr::null();
    if !ppsf.is_null() || !ppidlChild.is_null() {
        hr = CFolderItem_GetParentShellFolderAndItem(this, core::ptr::addr_of!(IID_IShellFolder), core::ptr::addr_of_mut!(psf).cast(), &mut pidlChild);
        if hr < 0 {
            return hr;
        }
    }

    if !ppidlParent.is_null() {
        hr = SHILCloneParent((*this).m_idlist.cast(), ppidlParent.cast());
        if hr < 0 {
            return hr;
        }
    }
    if !ppidlChild.is_null() {
        hr = SHILClone(pidlChild, ppidlChild.cast());
        if hr < 0 {
            if !ppidlParent.is_null() {
                ILFree((*ppidlParent).cast());
                *ppidlParent = core::ptr::null_mut();
            }
            return hr;
        }
    }
    if !ppsf.is_null() {
        // `psf.Detach()`
        *ppsf = psf;
        psf = core::ptr::null_mut();
    }
    hr
}
