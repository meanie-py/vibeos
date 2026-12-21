//! dll/win32/browseui/dllinstall.c: browseui's `DllInstall` (spec: `@ stdcall -private
//! DllInstall(long wstr)`) does nothing and reports success.

use crate::prelude::*;

#[no_mangle]
pub extern "system" fn DllInstall(_bInstall: BOOL, _pszCmdLine: LPCWSTR) -> HRESULT {
    S_OK
}
