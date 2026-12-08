use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut lpszDplayxSemaName: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"WINE_DPLAYX_SM\0") };

static mut hDplayxSema: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut lpszDplayxFileMapping: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"WINE_DPLAYX_FM\0") };

static mut hDplayxSharedMem: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut lpSharedStaticData: LPVOID = NULL;

static mut lpMemArea: *mut DPLAYX_MEM_SLICE =
    ::core::ptr::null::<DPLAYX_MEM_SLICE>() as *mut DPLAYX_MEM_SLICE;

static mut lobbyData: *mut DPLAYX_LOBBYDATA =
    ::core::ptr::null::<DPLAYX_LOBBYDATA>() as *mut DPLAYX_LOBBYDATA;

static mut sessionData: *mut DPSESSIONDESC2 =
    ::core::ptr::null::<DPSESSIONDESC2>() as *mut DPSESSIONDESC2;

pub const dwStaticSharedSize: usize = 128 * 1024;

pub const dwDynamicSharedSize: usize = 512 * 1024;

pub const dwTotalSharedSize: usize = dwStaticSharedSize + dwDynamicSharedSize;

pub const dwBlockSize: usize = 512;

pub const dwMaxBlock: usize = dwDynamicSharedSize / dwBlockSize;

#[repr(C)]
pub struct DPLAYX_MEM_SLICE {
    pub used: BOOL,
    pub data: [BYTE; dwBlockSize - core::mem::size_of::<BOOL>()],
}

pub type PDPLAYX_MEM_SLICE = *mut DPLAYX_MEM_SLICE;

const _: () = assert!(core::mem::size_of::<DPLAYX_MEM_SLICE>() == dwBlockSize);

pub const numSupportedLobbies: i32 = 32;

pub const numSupportedSessions: i32 = 32;

#[repr(C)]
pub struct DPLAYX_LOBBYDATA {
    /// Points to lpConn + block of contiguous extra memory for dynamic parts
    /// of the struct directly following
    pub lpConn: LPDPLCONNECTION,

    /// Information for dplobby interfaces
    pub dwAppID: DWORD,
    pub dwAppLaunchedFromID: DWORD,

    /// Should this lobby app send messages to creator at important life
    /// stages
    pub hInformOnAppStart: HANDLE,
    pub hInformOnAppDeath: HANDLE,
    pub hInformOnSettingRead: HANDLE,

    /// Sundries
    pub bWaitForConnectionSettings: BOOL,
    pub dwLobbyMsgThreadId: DWORD,
}

pub type LPDPLAYX_LOBBYDATA = *mut DPLAYX_LOBBYDATA;


unsafe extern "C" fn DPLAYX_PrivHeapFree(mut addr: LPVOID) {
    let mut lpAddrStart: LPVOID = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut dwBlockUsed: DWORD = 0;
    if addr.is_null() {
        return;
    }
    lpAddrStart = (addr as usize)
        .wrapping_sub(core::mem::offset_of!(DPLAYX_MEM_SLICE, data))
        as LPVOID;
    dwBlockUsed = ((lpAddrStart as *mut BYTE).offset_from(lpMemArea as *mut BYTE)
        as ::core::ffi::c_longlong
        / dwBlockSize as ::core::ffi::c_longlong) as DWORD;
    (*lpMemArea.offset(dwBlockUsed as isize)).used = FALSE as BOOL;
}

unsafe extern "C" fn DPLAYX_PrivHeapAlloc(mut flags: DWORD, mut size: DWORD) -> LPVOID {
    let mut lpvArea: LPVOID = core::ptr::null_mut();
    let mut uBlockUsed: UINT;

    if size as usize > (dwBlockSize as usize - core::mem::size_of::<BOOL>()) {
        size = (dwBlockSize as usize - core::mem::size_of::<BOOL>()) as DWORD;
    }

    /* Find blank area */
    uBlockUsed = 0;
    while uBlockUsed < dwMaxBlock as UINT && (*lpMemArea.add(uBlockUsed as usize)).used != 0 {
        uBlockUsed += 1;
    }

    if uBlockUsed < dwMaxBlock as UINT {
        /* Set the area used */
        (*lpMemArea.add(uBlockUsed as usize)).used = (TRUE as i32);
        lpvArea = core::ptr::addr_of_mut!((*lpMemArea.add(uBlockUsed as usize)).data) as LPVOID;
    } else {
        ERR!("No free block found\n");
        return core::ptr::null_mut();
    }

    if (flags & HEAP_ZERO_MEMORY) != 0 {
        ZeroMemory!(lpvArea, size as usize);
    }

    return lpvArea;
}

unsafe extern "C" fn DPLAYX_InitializeLobbyDataEntry(lpData: LPDPLAYX_LOBBYDATA) {
    ZeroMemory!(
        lpData as *mut core::ffi::c_void,
        core::mem::size_of::<DPLAYX_LOBBYDATA>(),
    );
}

unsafe extern "C" fn DPLAYX_IsAppIdLobbied(mut dwAppID: DWORD, lplpDplData: *mut LPDPLAYX_LOBBYDATA) -> BOOL {
    let mut i: UINT;

    *lplpDplData = core::ptr::null_mut();

    if dwAppID == 0 {
        dwAppID = GetCurrentProcessId();
    }

    i = 0;
    while i < numSupportedLobbies as UINT {
        if (*lobbyData.offset(i as isize)).dwAppID == dwAppID {
            *lplpDplData = lobbyData.offset(i as isize);
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_CreateLobbyApplication(dwAppID: DWORD) -> BOOL {
    let mut i: UINT;
    if dwAppID == 0 {
        return (FALSE) as BOOL;
    }
    DPLAYX_AcquireSemaphore!();
    i = 0;
    while i < numSupportedLobbies as UINT {
        if (*lobbyData.offset(i as isize)).dwAppID == 0 {
            (*lobbyData.offset(i as isize)).dwAppID = dwAppID;
            (*lobbyData.offset(i as isize)).dwAppLaunchedFromID = GetCurrentProcessId();
            (*lobbyData.offset(i as isize)).hInformOnAppStart = core::ptr::null_mut();
            (*lobbyData.offset(i as isize)).hInformOnAppDeath = core::ptr::null_mut();
            (*lobbyData.offset(i as isize)).hInformOnSettingRead = core::ptr::null_mut();
            DPLAYX_ReleaseSemaphore!();
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    ERR!("No empty lobbies\n");
    DPLAYX_ReleaseSemaphore!();
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_SetLobbyHandles(mut dwAppID: DWORD, mut hStart: HANDLE, mut hDeath: HANDLE, mut hConnRead: HANDLE) -> BOOL {
    let mut lpLData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();

    /* Need to explicitly give lobby application. Can't set for yourself */
    if dwAppID == 0 {
        return (FALSE) as BOOL;
    }

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(dwAppID, core::ptr::addr_of_mut!(lpLData)) == 0 {
        DPLAYX_ReleaseSemaphore!();
        return (FALSE) as BOOL;
    }

    (*lpLData).hInformOnAppStart = hStart;
    (*lpLData).hInformOnAppDeath = hDeath;
    (*lpLData).hInformOnSettingRead = hConnRead;

    DPLAYX_ReleaseSemaphore!();

    return (TRUE) as BOOL;
}

unsafe extern "C" fn DPLAYX_GetThisLobbyHandles(
    mut lphStart: LPHANDLE,
    mut lphDeath: LPHANDLE,
    mut lphConnRead: LPHANDLE,
    mut bClearSetHandles: BOOL,
) -> BOOL {
    let mut lpLData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(0, core::ptr::addr_of_mut!(lpLData)) == 0 {
        DPLAYX_ReleaseSemaphore!();
        return (FALSE) as BOOL;
    }

    if !lphStart.is_null() {
        if (*lpLData).hInformOnAppStart == core::ptr::null_mut() {
            DPLAYX_ReleaseSemaphore!();
            return (FALSE) as BOOL;
        }

        *lphStart = (*lpLData).hInformOnAppStart;

        if bClearSetHandles != 0 {
            CloseHandle((*lpLData).hInformOnAppStart);
            (*lpLData).hInformOnAppStart = core::ptr::null_mut();
        }
    }

    if !lphDeath.is_null() {
        if (*lpLData).hInformOnAppDeath == core::ptr::null_mut() {
            DPLAYX_ReleaseSemaphore!();
            return (FALSE) as BOOL;
        }

        *lphDeath = (*lpLData).hInformOnAppDeath;

        if bClearSetHandles != 0 {
            CloseHandle((*lpLData).hInformOnAppDeath);
            (*lpLData).hInformOnAppDeath = core::ptr::null_mut();
        }
    }

    if !lphConnRead.is_null() {
        if (*lpLData).hInformOnSettingRead == core::ptr::null_mut() {
            DPLAYX_ReleaseSemaphore!();
            return (FALSE) as BOOL;
        }

        *lphConnRead = (*lpLData).hInformOnSettingRead;

        if bClearSetHandles != 0 {
            CloseHandle((*lpLData).hInformOnSettingRead);
            (*lpLData).hInformOnSettingRead = core::ptr::null_mut();
        }
    }

    DPLAYX_ReleaseSemaphore!();

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_ConstructData() -> BOOL {
    let mut s_attrib: SECURITY_ATTRIBUTES = core::mem::zeroed();
    let mut bInitializeSharedMemory: BOOL = FALSE as BOOL;
    let mut lpDesiredMemoryMapStart: LPVOID = 0x50000000 as LPVOID;
    let mut hInformOnStart: HANDLE = core::ptr::null_mut();

    /* Create a semaphore to block access to DPLAYX global data structs */

    s_attrib.bInheritHandle = TRUE as BOOL;
    s_attrib.lpSecurityDescriptor = core::ptr::null_mut();
    s_attrib.nLength = core::mem::size_of::<SECURITY_ATTRIBUTES>() as DWORD;

    hDplayxSema = CreateSemaphoreA(
        core::ptr::addr_of_mut!(s_attrib),
        0 as LONG,
        1 as LONG,
        core::ptr::addr_of!(lpszDplayxSemaName) as LPCSTR,
    );

    /* First instance creates the semaphore. Others just use it */
    if GetLastError() == ERROR_SUCCESS as DWORD {
        TRACE!("Semaphore created\n");

        /* The semaphore creator will also build the shared memory */
        bInitializeSharedMemory = TRUE as BOOL;
    } else if GetLastError() == ERROR_ALREADY_EXISTS as DWORD {
        TRACE!("Found semaphore handle\n");
        DPLAYX_AcquireSemaphore!();
    } else {
        ERR!(": semaphore error %ld\n", GetLastError());
        return (FALSE) as BOOL;
    }

    SetLastError(ERROR_SUCCESS as DWORD);

    hDplayxSharedMem = CreateFileMappingA(
        INVALID_HANDLE_VALUE as HANDLE,
        core::ptr::addr_of_mut!(s_attrib),
        (PAGE_READWRITE | SEC_COMMIT) as DWORD,
        0 as DWORD,
        (128 * 1024 + 512 * 1024) as DWORD,
        core::ptr::addr_of!(lpszDplayxFileMapping) as LPCSTR,
    );

    if GetLastError() == ERROR_SUCCESS as DWORD {
        TRACE!("File mapped created\n");
    } else if GetLastError() == ERROR_ALREADY_EXISTS as DWORD {
        TRACE!("Found FileMapping handle\n");
    } else {
        ERR!(": unable to create shared memory (%ld)\n", GetLastError());
        DPLAYX_ReleaseSemaphore!();
        return (FALSE) as BOOL;
    }

    lpSharedStaticData = MapViewOfFileEx(
        hDplayxSharedMem,
        FILE_MAP_WRITE as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as SIZE_T,
        lpDesiredMemoryMapStart as PVOID,
    ) as LPVOID;

    if lpSharedStaticData.is_null() && GetLastError() == ERROR_INVALID_ADDRESS as DWORD {
        /* We couldn't map the data where we wanted. Try again, allowing any
         * location. */
        lpSharedStaticData = MapViewOfFile(
            hDplayxSharedMem,
            FILE_MAP_WRITE as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as SIZE_T,
        ) as LPVOID;
    }

    if lpSharedStaticData.is_null() {
        ERR!(
            ": unable to map static data into process memory space (%ld)\n",
            GetLastError()
        );
        DPLAYX_ReleaseSemaphore!();
        return (FALSE) as BOOL;
    } else {
        if lpDesiredMemoryMapStart == lpSharedStaticData {
            TRACE!("File mapped to %p\n", lpSharedStaticData);
        } else {
            /* Presently the shared data structures use pointers. If the
             * files are not mapped into the same area, the pointers will no
             * longer make any sense :(
             * FIXME: In the future make the shared data structures have some
             *        sort of fixup to make them independent between data spaces.
             *        This will also require a rework of the session data stuff.
             */
            ERR!(
                "File mapped to %p (not %p). Expect failure\n",
                lpSharedStaticData,
                lpDesiredMemoryMapStart
            );
        }
    }

    /* Dynamic area starts just after the static area */
    lpMemArea = ((lpSharedStaticData as *mut BYTE).offset((128 * 1024) as isize) as LPVOID)
        as *mut DPLAYX_MEM_SLICE;

    /* FIXME: Crude hack */
    lobbyData = lpSharedStaticData as *mut DPLAYX_LOBBYDATA;
    sessionData = (lpSharedStaticData as *mut BYTE)
        .offset(((128 * 1024) / 2) as isize)
        as *mut DPSESSIONDESC2;

    /* Initialize shared data segments. */
    if bInitializeSharedMemory != 0 {
        let mut i: UINT = 0;

        TRACE!("Initializing shared memory\n");

        /* Set all lobbies to be "empty" */
        i = 0 as UINT;
        while i < numSupportedLobbies as UINT {
            DPLAYX_InitializeLobbyDataEntry(lobbyData.offset(i as isize));
            i = i.wrapping_add(1);
        }

        /* Set all sessions to be "empty" */
        i = 0 as UINT;
        while i < numSupportedSessions as UINT {
            (*sessionData.offset(i as isize)).dwSize = 0 as DWORD;
            i = i.wrapping_add(1);
        }

        /* Zero out the dynamic area */
        ZeroMemory!(lpMemArea as LPVOID, (512 * 1024) as SIZE_T);

        /* Just for fun sync the whole data area */
        FlushViewOfFile(lpSharedStaticData as LPCVOID, (128 * 1024 + 512 * 1024) as SIZE_T);
    }

    DPLAYX_ReleaseSemaphore!();

    /* Everything was created correctly. Signal the lobby client that
     * we started up correctly
     */
    if DPLAYX_GetThisLobbyHandles(
        core::ptr::addr_of_mut!(hInformOnStart),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        FALSE as BOOL,
    ) != 0
        && !hInformOnStart.is_null()
    {
        let mut bSuccess: BOOL = 0;
        bSuccess = SetEvent(hInformOnStart);

        TRACE!(
            "Signalling lobby app start event %p %s\n",
            hInformOnStart,
            if bSuccess != 0 { "succeed" } else { "failed" }
        );

        /* Close out handle */
        DPLAYX_GetThisLobbyHandles(
            core::ptr::addr_of_mut!(hInformOnStart),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            TRUE as BOOL,
        );
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_DestructData() -> BOOL {
    let mut hInformOnDeath: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    WINE_TRACE!("DPLAYX dll unloaded - destruct called\n");
    if DPLAYX_GetThisLobbyHandles(
        core::ptr::null_mut::<HANDLE>(),
        core::ptr::addr_of_mut!(hInformOnDeath),
        core::ptr::null_mut::<HANDLE>(),
        (FALSE) as BOOL,
    ) != 0
        && !hInformOnDeath.is_null()
    {
        let mut bSuccess: BOOL = 0;
        bSuccess = SetEvent(hInformOnDeath);
        WINE_TRACE!("Signalling lobby app death event %p %s\n", hInformOnDeath, if bSuccess != 0 { b"succeed\0" as *const u8 as *const core::ffi::c_char } else { b"failed\0" as *const u8 as *const core::ffi::c_char });
        DPLAYX_GetThisLobbyHandles(
            core::ptr::null_mut::<HANDLE>(),
            core::ptr::addr_of_mut!(hInformOnDeath),
            core::ptr::null_mut::<HANDLE>(),
            (TRUE) as BOOL,
        );
    }
    CloseHandle(hDplayxSema);
    UnmapViewOfFile(lpSharedStaticData as *const core::ffi::c_void);
    CloseHandle(hDplayxSharedMem);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn DPLAYX_CopyConnStructA(dest: LPDPLCONNECTION, src: *const DPLCONNECTION) {
    let mut lpStartOfFreeSpace: *mut BYTE;

    *dest = *src;

    lpStartOfFreeSpace = (dest as *mut BYTE).add(core::mem::size_of::<DPLCONNECTION>() as usize);

    /* Copy the LPDPSESSIONDESC2 structure if it exists */
    if !(*src).lpSessionDesc.is_null() {
        (*dest).lpSessionDesc = lpStartOfFreeSpace as LPDPSESSIONDESC2;
        lpStartOfFreeSpace = lpStartOfFreeSpace.add(core::mem::size_of::<DPSESSIONDESC2>() as usize);
        *(*dest).lpSessionDesc = *(*src).lpSessionDesc;

        /* Session names may or may not exist */
        if !(*(*src).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA.is_null() {
            strcpy(
                lpStartOfFreeSpace as LPSTR,
                (*(*src).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA as LPCSTR,
            );
            (*(*dest).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA = lpStartOfFreeSpace as LPSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.add(
                (strlen((*(*dest).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA as LPCSTR)
                    + 1 as usize) as usize,
            );
        }

        if !(*(*src).lpSessionDesc).__bindgen_anon_2.lpszPasswordA.is_null() {
            strcpy(
                lpStartOfFreeSpace as LPSTR,
                (*(*src).lpSessionDesc).__bindgen_anon_2.lpszPasswordA as LPCSTR,
            );
            (*(*dest).lpSessionDesc).__bindgen_anon_2.lpszPasswordA = lpStartOfFreeSpace as LPSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.add(
                (strlen((*(*dest).lpSessionDesc).__bindgen_anon_2.lpszPasswordA as LPCSTR)
                    + 1 as usize) as usize,
            );
        }
    }

    /* DPNAME structure is optional */
    if !(*src).lpPlayerName.is_null() {
        (*dest).lpPlayerName = lpStartOfFreeSpace as LPDPNAME;
        lpStartOfFreeSpace = lpStartOfFreeSpace.add(core::mem::size_of::<DPNAME>() as usize);
        *(*dest).lpPlayerName = *(*src).lpPlayerName;

        if !(*(*src).lpPlayerName).__bindgen_anon_1.lpszShortNameA.is_null() {
            strcpy(
                lpStartOfFreeSpace as LPSTR,
                (*(*src).lpPlayerName).__bindgen_anon_1.lpszShortNameA as LPCSTR,
            );
            (*(*dest).lpPlayerName).__bindgen_anon_1.lpszShortNameA = lpStartOfFreeSpace as LPSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.add(
                (strlen((*(*dest).lpPlayerName).__bindgen_anon_1.lpszShortNameA as LPCSTR)
                    + 1 as usize) as usize,
            );
        }

        if !(*(*src).lpPlayerName).__bindgen_anon_2.lpszLongNameA.is_null() {
            strcpy(
                lpStartOfFreeSpace as LPSTR,
                (*(*src).lpPlayerName).__bindgen_anon_2.lpszLongNameA as LPCSTR,
            );
            (*(*dest).lpPlayerName).__bindgen_anon_2.lpszLongNameA = lpStartOfFreeSpace as LPSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.add(
                (strlen((*(*dest).lpPlayerName).__bindgen_anon_2.lpszLongName as LPSTR as LPCSTR)
                    + 1 as usize) as usize,
            );
        }
    }

    /* Copy address if it exists */
    if !(*src).lpAddress.is_null() {
        (*dest).lpAddress = lpStartOfFreeSpace as LPVOID;
        CopyMemory!(
            lpStartOfFreeSpace as LPVOID,
            (*src).lpAddress as *const core::ffi::c_void,
            (*src).dwAddressSize as usize,
        );
        /* No need to advance lpStartOfFreeSpace as there is no more "dynamic" data */
    }
}

unsafe extern "C" fn DPLAYX_CopyConnStructW(dest: LPDPLCONNECTION, src: *const DPLCONNECTION) {
    let mut lpStartOfFreeSpace: *mut BYTE = core::ptr::null_mut();

    *dest = *src;

    lpStartOfFreeSpace = (dest as *mut BYTE).offset(core::mem::size_of::<DPLCONNECTION>() as isize);

    /* Copy the LPDPSESSIONDESC2 structure if it exists */
    if !(*src).lpSessionDesc.is_null() {
        (*dest).lpSessionDesc = lpStartOfFreeSpace as LPDPSESSIONDESC2;
        lpStartOfFreeSpace = lpStartOfFreeSpace.offset(core::mem::size_of::<DPSESSIONDESC2>() as isize);
        *(*dest).lpSessionDesc = *(*src).lpSessionDesc;

        /* Session names may or may not exist */
        if !(*(*src).lpSessionDesc).__bindgen_anon_1.lpszSessionName.is_null() {
            lstrcpyW(
                lpStartOfFreeSpace as LPWSTR,
                (*(*src).lpSessionDesc).__bindgen_anon_1.lpszSessionName as LPCWSTR,
            );
            (*(*dest).lpSessionDesc).__bindgen_anon_1.lpszSessionName = lpStartOfFreeSpace as LPWSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.offset(
                (core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                    (lstrlenW((*(*dest).lpSessionDesc).__bindgen_anon_1.lpszSessionName as LPCWSTR)
                        + 1) as usize,
                ) as isize,
            );
        }

        if !(*(*src).lpSessionDesc).__bindgen_anon_2.lpszPassword.is_null() {
            lstrcpyW(
                lpStartOfFreeSpace as LPWSTR,
                (*(*src).lpSessionDesc).__bindgen_anon_2.lpszPassword as LPCWSTR,
            );
            (*(*dest).lpSessionDesc).__bindgen_anon_2.lpszPassword = lpStartOfFreeSpace as LPWSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.offset(
                (core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                    (lstrlenW((*(*dest).lpSessionDesc).__bindgen_anon_2.lpszPassword as LPCWSTR)
                        + 1) as usize,
                ) as isize,
            );
        }
    }

    /* DPNAME structure is optional */
    if !(*src).lpPlayerName.is_null() {
        (*dest).lpPlayerName = lpStartOfFreeSpace as LPDPNAME;
        lpStartOfFreeSpace = lpStartOfFreeSpace.offset(core::mem::size_of::<DPNAME>() as isize);
        *(*dest).lpPlayerName = *(*src).lpPlayerName;

        if !(*(*src).lpPlayerName).__bindgen_anon_1.lpszShortName.is_null() {
            lstrcpyW(
                lpStartOfFreeSpace as LPWSTR,
                (*(*src).lpPlayerName).__bindgen_anon_1.lpszShortName as LPCWSTR,
            );
            (*(*dest).lpPlayerName).__bindgen_anon_1.lpszShortName = lpStartOfFreeSpace as LPWSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.offset(
                (core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                    (lstrlenW((*(*dest).lpPlayerName).__bindgen_anon_1.lpszShortName as LPCWSTR)
                        + 1) as usize,
                ) as isize,
            );
        }

        if !(*(*src).lpPlayerName).__bindgen_anon_2.lpszLongName.is_null() {
            lstrcpyW(
                lpStartOfFreeSpace as LPWSTR,
                (*(*src).lpPlayerName).__bindgen_anon_2.lpszLongName as LPCWSTR,
            );
            (*(*dest).lpPlayerName).__bindgen_anon_2.lpszLongName = lpStartOfFreeSpace as LPWSTR;
            lpStartOfFreeSpace = lpStartOfFreeSpace.offset(
                (core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                    (lstrlenW((*(*dest).lpPlayerName).__bindgen_anon_2.lpszLongName as LPCWSTR)
                        + 1) as usize,
                ) as isize,
            );
        }
    }

    /* Copy address if it exists */
    if !(*src).lpAddress.is_null() {
        (*dest).lpAddress = lpStartOfFreeSpace as LPVOID;
        CopyMemory!(lpStartOfFreeSpace as LPVOID, (*src).lpAddress as *const core::ffi::c_void, (*src).dwAddressSize as usize);
        /* No need to advance lpStartOfFreeSpace as there is no more "dynamic" data */
    }
}

unsafe extern "C" fn DPLAYX_SizeOfLobbyDataA(lpConn: *const DPLCONNECTION) -> DWORD {
    let mut dwTotalSize: DWORD = core::mem::size_of::<DPLCONNECTION>() as DWORD;

    /* Just a safety check */
    if lpConn.is_null() {
        ERR!("lpConn is NULL\n");
        return 0;
    }

    if !(*lpConn).lpSessionDesc.is_null() {
        dwTotalSize = dwTotalSize.wrapping_add(
            core::mem::size_of::<DPSESSIONDESC2>() as DWORD,
        );

        if !(*(*lpConn).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA.is_null() {
            dwTotalSize = dwTotalSize
                .wrapping_add(
                    strlen(
                        (*(*lpConn).lpSessionDesc).__bindgen_anon_1.lpszSessionNameA
                            as *const i8,
                    ) as DWORD,
                )
                .wrapping_add(1 as DWORD);
        }

        if !(*(*lpConn).lpSessionDesc).__bindgen_anon_2.lpszPasswordA.is_null() {
            dwTotalSize = dwTotalSize
                .wrapping_add(
                    strlen(
                        (*(*lpConn).lpSessionDesc).__bindgen_anon_2.lpszPasswordA
                            as *const i8,
                    ) as DWORD,
                )
                .wrapping_add(1 as DWORD);
        }
    }

    if !(*lpConn).lpPlayerName.is_null() {
        dwTotalSize = dwTotalSize.wrapping_add(
            core::mem::size_of::<DPNAME>() as DWORD,
        );

        if !(*(*lpConn).lpPlayerName).__bindgen_anon_1.lpszShortNameA.is_null() {
            dwTotalSize = dwTotalSize
                .wrapping_add(
                    strlen(
                        (*(*lpConn).lpPlayerName).__bindgen_anon_1.lpszShortNameA
                            as *const i8,
                    ) as DWORD,
                )
                .wrapping_add(1 as DWORD);
        }

        if !(*(*lpConn).lpPlayerName).__bindgen_anon_2.lpszLongNameA.is_null() {
            dwTotalSize = dwTotalSize
                .wrapping_add(
                    strlen(
                        (*(*lpConn).lpPlayerName).__bindgen_anon_2.lpszLongNameA
                            as *const i8,
                    ) as DWORD,
                )
                .wrapping_add(1 as DWORD);
        }
    }

    dwTotalSize = dwTotalSize.wrapping_add((*lpConn).dwAddressSize);

    return dwTotalSize;
}

unsafe extern "C" fn DPLAYX_SizeOfLobbyDataW(lpConn: *const DPLCONNECTION) -> DWORD {
    let mut dwTotalSize: DWORD = core::mem::size_of::<DPLCONNECTION>() as DWORD;

    /* Just a safety check */
    if lpConn.is_null() {
        ERR!("lpConn is NULL\n");
        return 0;
    }

    if !(*lpConn).lpSessionDesc.is_null() {
        dwTotalSize = dwTotalSize.wrapping_add(
            core::mem::size_of::<DPSESSIONDESC2>() as DWORD,
        );

        if !(*(*lpConn).lpSessionDesc).__bindgen_anon_1.lpszSessionName.is_null() {
            dwTotalSize = dwTotalSize.wrapping_add(
                (core::mem::size_of::<WCHAR>() as DWORD).wrapping_mul(
                    (lstrlenW((*(*lpConn).lpSessionDesc).__bindgen_anon_1.lpszSessionName as LPCWSTR)
                        + 1) as DWORD,
                ),
            );
        }

        if !(*(*lpConn).lpSessionDesc).__bindgen_anon_2.lpszPassword.is_null() {
            dwTotalSize = dwTotalSize.wrapping_add(
                (core::mem::size_of::<WCHAR>() as DWORD).wrapping_mul(
                    (lstrlenW((*(*lpConn).lpSessionDesc).__bindgen_anon_2.lpszPassword as LPCWSTR)
                        + 1) as DWORD,
                ),
            );
        }
    }

    if !(*lpConn).lpPlayerName.is_null() {
        dwTotalSize = dwTotalSize.wrapping_add(
            core::mem::size_of::<DPNAME>() as DWORD,
        );

        if !(*(*lpConn).lpPlayerName).__bindgen_anon_1.lpszShortName.is_null() {
            dwTotalSize = dwTotalSize.wrapping_add(
                (core::mem::size_of::<WCHAR>() as DWORD).wrapping_mul(
                    (lstrlenW((*(*lpConn).lpPlayerName).__bindgen_anon_1.lpszShortName as LPCWSTR)
                        + 1) as DWORD,
                ),
            );
        }

        if !(*(*lpConn).lpPlayerName).__bindgen_anon_2.lpszLongName.is_null() {
            dwTotalSize = dwTotalSize.wrapping_add(
                (core::mem::size_of::<WCHAR>() as DWORD).wrapping_mul(
                    (lstrlenW((*(*lpConn).lpPlayerName).__bindgen_anon_2.lpszLongName as LPCWSTR)
                        + 1) as DWORD,
                ),
            );
        }
    }

    dwTotalSize = dwTotalSize.wrapping_add((*lpConn).dwAddressSize);

    return dwTotalSize;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_GetConnectionSettingsA(dwAppID: DWORD, lpData: LPVOID, lpdwDataSize: LPDWORD) -> HRESULT {
    let mut lpDplData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();
    let mut dwRequiredDataSize: DWORD = 0;
    let mut hInformOnSettingRead: HANDLE = core::ptr::null_mut();

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(dwAppID, core::ptr::addr_of_mut!(lpDplData)) == 0 {
        DPLAYX_ReleaseSemaphore!();

        return DPERR_NOTLOBBIED;
    }

    dwRequiredDataSize = DPLAYX_SizeOfLobbyDataA((*lpDplData).lpConn as *const DPLCONNECTION);

    /* Do they want to know the required buffer size or is the provided buffer
     * big enough?
     */
    if lpData.is_null() || *lpdwDataSize < dwRequiredDataSize {
        DPLAYX_ReleaseSemaphore!();

        *lpdwDataSize = DPLAYX_SizeOfLobbyDataA((*lpDplData).lpConn as *const DPLCONNECTION);

        return DPERR_BUFFERTOOSMALL;
    }

    DPLAYX_CopyConnStructA(
        lpData as LPDPLCONNECTION,
        (*lpDplData).lpConn as *const DPLCONNECTION,
    );

    DPLAYX_ReleaseSemaphore!();

    /* They have gotten the information - signal the event if required */
    if DPLAYX_GetThisLobbyHandles(
        core::ptr::null_mut::<HANDLE>(),
        core::ptr::null_mut::<HANDLE>(),
        core::ptr::addr_of_mut!(hInformOnSettingRead),
        (FALSE) as BOOL,
    ) != 0
        && !hInformOnSettingRead.is_null()
    {
        let mut bSuccess: BOOL = 0;
        bSuccess = SetEvent(hInformOnSettingRead);

        /* Close out handle */
        DPLAYX_GetThisLobbyHandles(
            core::ptr::null_mut::<HANDLE>(),
            core::ptr::null_mut::<HANDLE>(),
            core::ptr::addr_of_mut!(hInformOnSettingRead),
            (TRUE) as BOOL,
        );
    }

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_GetConnectionSettingsW(mut dwAppID: DWORD, mut lpData: LPVOID, mut lpdwDataSize: LPDWORD) -> HRESULT {
    let mut lpDplData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();
    let mut dwRequiredDataSize: DWORD = 0;
    let mut hInformOnSettingRead: HANDLE = core::ptr::null_mut();

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(dwAppID, core::ptr::addr_of_mut!(lpDplData)) == 0 {
        DPLAYX_ReleaseSemaphore!();
        return DPERR_NOTLOBBIED;
    }

    dwRequiredDataSize = DPLAYX_SizeOfLobbyDataW((*lpDplData).lpConn as *const DPLCONNECTION);

    /* Do they want to know the required buffer size or is the provided buffer
     * big enough?
     */
    if lpData.is_null() || *lpdwDataSize < dwRequiredDataSize {
        DPLAYX_ReleaseSemaphore!();

        *lpdwDataSize = DPLAYX_SizeOfLobbyDataW((*lpDplData).lpConn as *const DPLCONNECTION);

        return DPERR_BUFFERTOOSMALL;
    }

    DPLAYX_CopyConnStructW(
        lpData as LPDPLCONNECTION,
        (*lpDplData).lpConn as *const DPLCONNECTION,
    );

    DPLAYX_ReleaseSemaphore!();

    /* They have gotten the information - signal the event if required */
    if DPLAYX_GetThisLobbyHandles(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hInformOnSettingRead),
        (FALSE) as BOOL,
    ) != 0
        && !hInformOnSettingRead.is_null()
    {
        let mut bSuccess: BOOL = 0;
        bSuccess = SetEvent(hInformOnSettingRead);

        /* Close out handle */
        DPLAYX_GetThisLobbyHandles(
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(hInformOnSettingRead),
            (TRUE) as BOOL,
        );
    }

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_SetConnectionSettingsA(dwFlags: DWORD, dwAppID: DWORD, lpConn: *const DPLCONNECTION) -> HRESULT {
    let mut lpDplData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();

    /* Parameter check */
    if dwFlags != 0 || lpConn.is_null() {
        ERR!("invalid parameters.\n");
        return DPERR_INVALIDPARAMS;
    }

    /* Store information */
    if (*lpConn).dwSize as usize != core::mem::size_of::<DPLCONNECTION>() {
        ERR!(": old/new DPLCONNECTION type? Size=%08lx\n", (*lpConn).dwSize);

        return DPERR_INVALIDPARAMS;
    }

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(dwAppID, core::ptr::addr_of_mut!(lpDplData)) == 0 {
        DPLAYX_ReleaseSemaphore!();

        return DPERR_NOTLOBBIED;
    }

    if (*lpConn).lpSessionDesc.is_null()
        || (*(*lpConn).lpSessionDesc).dwSize as usize
            != core::mem::size_of::<DPSESSIONDESC2>() as usize
    {
        DPLAYX_ReleaseSemaphore!();

        ERR!(
            "DPSESSIONDESC passed in? Size=%lu\n",
            if !(*lpConn).lpSessionDesc.is_null() {
                (*(*lpConn).lpSessionDesc).dwSize
            } else {
                0
            }
        );

        return DPERR_INVALIDPARAMS;
    }

    /* Free the existing memory */
    DPLAYX_PrivHeapFree((*lpDplData).lpConn as LPVOID);

    (*lpDplData).lpConn = DPLAYX_PrivHeapAlloc(
        HEAP_ZERO_MEMORY as DWORD,
        DPLAYX_SizeOfLobbyDataA(lpConn),
    ) as LPDPLCONNECTION;

    DPLAYX_CopyConnStructA((*lpDplData).lpConn, lpConn);

    DPLAYX_ReleaseSemaphore!();

    /* FIXME: Send a message - I think */

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_SetConnectionSettingsW(dwFlags: DWORD, dwAppID: DWORD, lpConn: *const DPLCONNECTION) -> HRESULT {
    let mut lpDplData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();

    /* Parameter check */
    if dwFlags != 0 || lpConn.is_null() {
        ERR!("invalid parameters.\n");
        return DPERR_INVALIDPARAMS;
    }

    /* Store information */
    if (*lpConn).dwSize as usize != core::mem::size_of::<DPLCONNECTION>() {
        ERR!(": old/new DPLCONNECTION type? Size=%lu\n", (*lpConn).dwSize);

        return DPERR_INVALIDPARAMS;
    }

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(dwAppID, core::ptr::addr_of_mut!(lpDplData)) == 0 {
        DPLAYX_ReleaseSemaphore!();

        return DPERR_NOTLOBBIED;
    }

    /* Free the existing memory */
    DPLAYX_PrivHeapFree((*lpDplData).lpConn as LPVOID);

    (*lpDplData).lpConn = DPLAYX_PrivHeapAlloc(
        HEAP_ZERO_MEMORY,
        DPLAYX_SizeOfLobbyDataW(lpConn),
    ) as LPDPLCONNECTION;

    DPLAYX_CopyConnStructW((*lpDplData).lpConn, lpConn);

    DPLAYX_ReleaseSemaphore!();

    /* FIXME: Send a message - I think */

    return DP_OK;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_WaitForConnectionSettings(bWait: BOOL) -> BOOL {
    let mut lpLobbyData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(0, core::ptr::addr_of_mut!(lpLobbyData)) == 0 {
        DPLAYX_ReleaseSemaphore!();
        return (FALSE) as BOOL;
    }

    (*lpLobbyData).bWaitForConnectionSettings = bWait;

    DPLAYX_ReleaseSemaphore!();

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_AnyLobbiesWaitingForConnSettings() -> BOOL {
    let mut i: UINT = 0;
    let mut bFound: BOOL = (FALSE) as BOOL;

    DPLAYX_AcquireSemaphore!();

    while i < numSupportedLobbies as UINT {
        if (*lobbyData.add(i as usize)).dwAppID != 0
            && (*lobbyData.add(i as usize)).bWaitForConnectionSettings != 0
        {
            bFound = (TRUE) as BOOL;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }

    DPLAYX_ReleaseSemaphore!();

    return bFound;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_SetLobbyMsgThreadId(dwAppId: DWORD, dwThreadId: DWORD) -> BOOL {
    let mut lpLobbyData: LPDPLAYX_LOBBYDATA = core::ptr::null_mut();

    DPLAYX_AcquireSemaphore!();

    if DPLAYX_IsAppIdLobbied(dwAppId, core::ptr::addr_of_mut!(lpLobbyData)) == 0 {
        DPLAYX_ReleaseSemaphore!();
        return (FALSE) as BOOL;
    }

    (*lpLobbyData).dwLobbyMsgThreadId = dwThreadId;

    DPLAYX_ReleaseSemaphore!();

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DPLAYX_HresultToString(mut hr: HRESULT) -> LPCSTR {
    static mut szTempStr: [::core::ffi::c_char; 12] = [0; 12];
    match hr {
        DP_OK => return b"DP_OK\0".as_ptr() as LPCSTR,
        DPERR_ALREADYINITIALIZED => return b"DPERR_ALREADYINITIALIZED\0".as_ptr() as LPCSTR,
        DPERR_ACCESSDENIED => return b"DPERR_ACCESSDENIED\0".as_ptr() as LPCSTR,
        DPERR_ACTIVEPLAYERS => return b"DPERR_ACTIVEPLAYERS\0".as_ptr() as LPCSTR,
        DPERR_BUFFERTOOSMALL => return b"DPERR_BUFFERTOOSMALL\0".as_ptr() as LPCSTR,
        DPERR_CANTADDPLAYER => return b"DPERR_CANTADDPLAYER\0".as_ptr() as LPCSTR,
        DPERR_CANTCREATEGROUP => return b"DPERR_CANTCREATEGROUP\0".as_ptr() as LPCSTR,
        DPERR_CANTCREATEPLAYER => return b"DPERR_CANTCREATEPLAYER\0".as_ptr() as LPCSTR,
        DPERR_CANTCREATESESSION => return b"DPERR_CANTCREATESESSION\0".as_ptr() as LPCSTR,
        DPERR_CAPSNOTAVAILABLEYET => return b"DPERR_CAPSNOTAVAILABLEYET\0".as_ptr() as LPCSTR,
        DPERR_EXCEPTION => return b"DPERR_EXCEPTION\0".as_ptr() as LPCSTR,
        DPERR_GENERIC => return b"DPERR_GENERIC\0".as_ptr() as LPCSTR,
        DPERR_INVALIDFLAGS => return b"DPERR_INVALIDFLAGS\0".as_ptr() as LPCSTR,
        DPERR_INVALIDOBJECT => return b"DPERR_INVALIDOBJECT\0".as_ptr() as LPCSTR,
        DPERR_INVALIDPARAMS => return b"DPERR_INVALIDPARAMS\0".as_ptr() as LPCSTR,
        DPERR_INVALIDPLAYER => return b"DPERR_INVALIDPLAYER\0".as_ptr() as LPCSTR,
        DPERR_INVALIDGROUP => return b"DPERR_INVALIDGROUP\0".as_ptr() as LPCSTR,
        DPERR_NOCAPS => return b"DPERR_NOCAPS\0".as_ptr() as LPCSTR,
        DPERR_NOCONNECTION => return b"DPERR_NOCONNECTION\0".as_ptr() as LPCSTR,
        DPERR_OUTOFMEMORY => return b"DPERR_OUTOFMEMORY\0".as_ptr() as LPCSTR,
        DPERR_NOMESSAGES => return b"DPERR_NOMESSAGES\0".as_ptr() as LPCSTR,
        DPERR_NONAMESERVERFOUND => return b"DPERR_NONAMESERVERFOUND\0".as_ptr() as LPCSTR,
        DPERR_NOPLAYERS => return b"DPERR_NOPLAYERS\0".as_ptr() as LPCSTR,
        DPERR_NOSESSIONS => return b"DPERR_NOSESSIONS\0".as_ptr() as LPCSTR,
        DPERR_PENDING => return b"DPERR_PENDING\0".as_ptr() as LPCSTR,
        DPERR_SENDTOOBIG => return b"DPERR_SENDTOOBIG\0".as_ptr() as LPCSTR,
        DPERR_TIMEOUT => return b"DPERR_TIMEOUT\0".as_ptr() as LPCSTR,
        DPERR_UNAVAILABLE => return b"DPERR_UNAVAILABLE\0".as_ptr() as LPCSTR,
        DPERR_UNSUPPORTED => return b"DPERR_UNSUPPORTED\0".as_ptr() as LPCSTR,
        DPERR_BUSY => return b"DPERR_BUSY\0".as_ptr() as LPCSTR,
        DPERR_USERCANCEL => return b"DPERR_USERCANCEL\0".as_ptr() as LPCSTR,
        DPERR_NOINTERFACE => return b"DPERR_NOINTERFACE\0".as_ptr() as LPCSTR,
        DPERR_CANNOTCREATESERVER => return b"DPERR_CANNOTCREATESERVER\0".as_ptr() as LPCSTR,
        DPERR_PLAYERLOST => return b"DPERR_PLAYERLOST\0".as_ptr() as LPCSTR,
        DPERR_SESSIONLOST => return b"DPERR_SESSIONLOST\0".as_ptr() as LPCSTR,
        DPERR_UNINITIALIZED => return b"DPERR_UNINITIALIZED\0".as_ptr() as LPCSTR,
        DPERR_NONEWPLAYERS => return b"DPERR_NONEWPLAYERS\0".as_ptr() as LPCSTR,
        DPERR_INVALIDPASSWORD => return b"DPERR_INVALIDPASSWORD\0".as_ptr() as LPCSTR,
        DPERR_CONNECTING => return b"DPERR_CONNECTING\0".as_ptr() as LPCSTR,
        DPERR_CONNECTIONLOST => return b"DPERR_CONNECTIONLOST\0".as_ptr() as LPCSTR,
        DPERR_UNKNOWNMESSAGE => return b"DPERR_UNKNOWNMESSAGE\0".as_ptr() as LPCSTR,
        DPERR_CANCELFAILED => return b"DPERR_CANCELFAILED\0".as_ptr() as LPCSTR,
        DPERR_INVALIDPRIORITY => return b"DPERR_INVALIDPRIORITY\0".as_ptr() as LPCSTR,
        DPERR_NOTHANDLED => return b"DPERR_NOTHANDLED\0".as_ptr() as LPCSTR,
        DPERR_CANCELLED => return b"DPERR_CANCELLED\0".as_ptr() as LPCSTR,
        DPERR_ABORTED => return b"DPERR_ABORTED\0".as_ptr() as LPCSTR,
        DPERR_BUFFERTOOLARGE => return b"DPERR_BUFFERTOOLARGE\0".as_ptr() as LPCSTR,
        DPERR_CANTCREATEPROCESS => return b"DPERR_CANTCREATEPROCESS\0".as_ptr() as LPCSTR,
        DPERR_APPNOTSTARTED => return b"DPERR_APPNOTSTARTED\0".as_ptr() as LPCSTR,
        DPERR_INVALIDINTERFACE => return b"DPERR_INVALIDINTERFACE\0".as_ptr() as LPCSTR,
        DPERR_NOSERVICEPROVIDER => return b"DPERR_NOSERVICEPROVIDER\0".as_ptr() as LPCSTR,
        DPERR_UNKNOWNAPPLICATION => return b"DPERR_UNKNOWNAPPLICATION\0".as_ptr() as LPCSTR,
        DPERR_NOTLOBBIED => return b"DPERR_NOTLOBBIED\0".as_ptr() as LPCSTR,
        DPERR_SERVICEPROVIDERLOADED => return b"DPERR_SERVICEPROVIDERLOADED\0".as_ptr() as LPCSTR,
        DPERR_ALREADYREGISTERED => return b"DPERR_ALREADYREGISTERED\0".as_ptr() as LPCSTR,
        DPERR_NOTREGISTERED => return b"DPERR_NOTREGISTERED\0".as_ptr() as LPCSTR,
        DPERR_AUTHENTICATIONFAILED => return b"DPERR_AUTHENTICATIONFAILED\0".as_ptr() as LPCSTR,
        DPERR_CANTLOADSSPI => return b"DPERR_CANTLOADSSPI\0".as_ptr() as LPCSTR,
        DPERR_ENCRYPTIONFAILED => return b"DPERR_ENCRYPTIONFAILED\0".as_ptr() as LPCSTR,
        DPERR_SIGNFAILED => return b"DPERR_SIGNFAILED\0".as_ptr() as LPCSTR,
        DPERR_CANTLOADSECURITYPACKAGE => return b"DPERR_CANTLOADSECURITYPACKAGE\0".as_ptr() as LPCSTR,
        DPERR_ENCRYPTIONNOTSUPPORTED => return b"DPERR_ENCRYPTIONNOTSUPPORTED\0".as_ptr() as LPCSTR,
        DPERR_CANTLOADCAPI => return b"DPERR_CANTLOADCAPI\0".as_ptr() as LPCSTR,
        DPERR_NOTLOGGEDIN => return b"DPERR_NOTLOGGEDIN\0".as_ptr() as LPCSTR,
        DPERR_LOGONDENIED => return b"DPERR_LOGONDENIED\0".as_ptr() as LPCSTR,
        _ => {
            /* For errors not in the list, return HRESULT as a string
               This part is not thread safe */
            WARN!("Unknown error 0x%08lx\n", hr);
            wsprintfA(
                core::ptr::addr_of_mut!(szTempStr) as LPSTR,
                b"0x%08x\0".as_ptr() as LPCSTR,
                hr,
            );
            return core::ptr::addr_of_mut!(szTempStr) as LPCSTR;
        }
    };
}
