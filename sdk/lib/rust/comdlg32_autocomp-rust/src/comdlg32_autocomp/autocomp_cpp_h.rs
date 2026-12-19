use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];

use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn DoInitAutoCompleteWithCWD(pInfo: *mut FileOpenDlgInfos, mut hwndEdit: HWND) -> HRESULT {
    (*pInfo).pvCWD = core::ptr::null_mut();
    (*pInfo).pvDropDown = core::ptr::null_mut();
    (*pInfo).pvACList = core::ptr::null_mut();

    let mut szClass = [0u16; 32];
    GetClassNameW(hwndEdit, szClass.as_mut_ptr(), (_countof!(szClass)) as i32);
    if lstrcmpiW(szClass.as_ptr(), (WC_COMBOBOXW).as_ptr()) == 0
    {
        let mut info: COMBOBOXINFO = core::mem::zeroed();
        info.cbSize = core::mem::size_of::<COMBOBOXINFO>() as u32;
        GetComboBoxInfo(hwndEdit, core::ptr::addr_of_mut!(info));
        hwndEdit = info.hwndItem;
    }
    else if lstrcmpiW(szClass.as_ptr(), (WC_COMBOBOXEXW).as_ptr()) == 0
    {
        hwndEdit = SendMessageW(hwndEdit, CBEM_GETEDITCONTROL, 0, 0) as HWND;
    }

    let mut pACList: *mut IACList2 = core::ptr::null_mut();
    let mut hr: HRESULT = CoCreateInstance(
        core::ptr::addr_of!(CLSID_ACListISF),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IACList2),
        core::ptr::addr_of_mut!(pACList) as *mut LPVOID,
    );
    if hr < 0
    {
        TRACE!("CoCreateInstance(CLSID_ACListISF): 0x%08lX\n", hr);
        return hr;
    }
    (*pInfo).pvACList = pACList as LPVOID;

    let mut pAC: *mut IAutoComplete2 = core::ptr::null_mut();
    hr = CoCreateInstance(
        core::ptr::addr_of!(CLSID_AutoComplete),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IAutoComplete2),
        core::ptr::addr_of_mut!(pAC) as *mut LPVOID,
    );
    if hr >= 0
    {
        (*pAC).Init(hwndEdit, (pACList).cast(), core::ptr::null_mut(), core::ptr::null_mut());
        (*pAC).SetOptions(ACO_AUTOSUGGEST);
        (*pAC).QueryInterface(&IID_IAutoCompleteDropDown, core::ptr::addr_of_mut!((*pInfo).pvDropDown) as *mut *mut core::ffi::c_void);
        (*pAC).Release();
    }
    else
    {
        TRACE!("CoCreateInstance(CLSID_AutoComplete): 0x%08lX\n", hr);
        (*pACList).Release();
        (*pInfo).pvACList = core::ptr::null_mut();
        return hr;
    }

    (*pACList).QueryInterface(&IID_ICurrentWorkingDirectory, core::ptr::addr_of_mut!((*pInfo).pvCWD) as *mut *mut core::ffi::c_void);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn DoUpdateAutoCompleteWithCWD(info: *const FileOpenDlgInfos, pidl: LPCITEMIDLIST) -> HRESULT {
    let pInfo: *mut FileOpenDlgInfos = info as *mut FileOpenDlgInfos;
    if pInfo.is_null() {
        return E_POINTER;
    }

    let pCWD: *mut ICurrentWorkingDirectory = (*pInfo).pvCWD as *mut ICurrentWorkingDirectory;

    let pDropDown: *mut IAutoCompleteDropDown = (*pInfo).pvDropDown as *mut IAutoCompleteDropDown;

    let pACList: *mut IACList2 = (*pInfo).pvACList as *mut IACList2;

    let mut szPath: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    if pidl.is_null() || SHGetPathFromIDListW(pidl, szPath.as_mut_ptr()) == 0 {
        GetCurrentDirectoryW(_countof!(szPath) as u32, szPath.as_mut_ptr());
    }

    if !pCWD.is_null() {
        (*pCWD).SetDirectory(szPath.as_ptr());
    }
    if !pDropDown.is_null() {
        (*pDropDown).ResetEnumerator();
    }
    if !pACList.is_null() {
        (*pACList).Expand(CPP_COM_WSTR_96A296D224F2.as_ptr());
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DoReleaseAutoCompleteWithCWD(pInfo: *mut FileOpenDlgInfos) -> HRESULT {
    if pInfo.is_null() {
        return E_POINTER;
    }

    let pCWD: *mut ICurrentWorkingDirectory = (*pInfo).pvCWD as *mut ICurrentWorkingDirectory;
    if !pCWD.is_null() {
        (*pCWD).Release();
    }

    let pDropDown: *mut IAutoCompleteDropDown = (*pInfo).pvDropDown as *mut IAutoCompleteDropDown;
    if !pDropDown.is_null() {
        (*pDropDown).Release();
    }

    let pACList: *mut IACList2 = (*pInfo).pvACList as *mut IACList2;
    if !pACList.is_null() {
        (*pACList).Release();
    }

    (*pInfo).pvACList = core::ptr::null_mut();
    (*pInfo).pvDropDown = core::ptr::null_mut();
    (*pInfo).pvCWD = core::ptr::null_mut();
    return S_OK;
}
