use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn GetClusterInformation(
    hCluster: HCLUSTER,
    lpszClusterName: LPWSTR,
    lpcchClusterName: LPDWORD,
    lpClusterInfo: LPCLUSTERVERSIONINFO,
) -> DWORD {
    FIXME!("(%p, %p, %p, %p) stub!\n", hCluster, lpszClusterName, lpcchClusterName, lpClusterInfo);
    *lpcchClusterName = 0;

    return ERROR_SUCCESS;
}

#[no_mangle]
pub unsafe extern "system" fn GetNodeClusterState(
    mut lpszNodeName: LPCWSTR,
    mut pdwClusterState: LPDWORD,
) -> DWORD {
    WINE_FIXME!("(%s,%p) stub!\n", debugstr_w(lpszNodeName as *const WCHAR), pdwClusterState);

    *pdwClusterState = 0 as DWORD;

    return ERROR_SUCCESS as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn OpenCluster(lpszClusterName: LPCWSTR) -> HCLUSTER {
    WINE_FIXME!("(%s) stub!\n", debugstr_w(lpszClusterName as *const WCHAR));
    return 0xdeadbeef as HCLUSTER;
}

#[no_mangle]
pub unsafe extern "system" fn CloseCluster(hCluster: HCLUSTER) -> BOOL {
    FIXME!("(%p) stub!\n", hCluster);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn ClusterOpenEnum(hCluster: HCLUSTER, dwType: DWORD) -> HCLUSENUM {
    FIXME!("(%p, %lu) stub!\n", hCluster, dwType);
    return 0xdeadbeef as HCLUSENUM;
}

#[no_mangle]
pub unsafe extern "system" fn ClusterCloseEnum(hEnum: HCLUSENUM) -> DWORD {
    FIXME!("(%p) stub!\n", hEnum);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn ClusterEnum(
    hEnum: HCLUSENUM,
    dwIndex: DWORD,
    lpdwType: LPDWORD,
    lpszName: LPWSTR,
    lpcchName: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %lu, %p, %p, %lu) stub!\n", hEnum, dwIndex, lpdwType, lpszName, *lpcchName);
    ERROR_NO_MORE_ITEMS
}
