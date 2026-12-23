use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const NDEBUG: i32 = 1;
// L".Default"
static DOT_DEFAULT_KEY: [u16; 9] = [
    b'.' as u16, b'D' as u16, b'e' as u16, b'f' as u16, b'a' as u16, b'u' as u16, b'l' as u16,
    b't' as u16, 0,
];
unsafe extern "C" fn CopyKey(mut hDstKey: HKEY, mut hSrcKey: HKEY) -> BOOL {
    let mut Error: LONG;
    Error = RegCopyTreeW(hSrcKey, core::ptr::null(), hDstKey) as LONG;
    if Error != ERROR_SUCCESS as LONG {
        SetLastError(Error as DWORD);
        return 0;
    }
    return 1;
}

/// A user hive's DACLs, split where the user's SID goes, as Windows 11 (build 26300) has them on
/// `HKEY_USERS\<SID>`: RESTRICTED read; SYSTEM, Administrators and the user full.
const USER_ACES: &str = "(A;OICI;0x20019;;;S-1-5-12)(A;OICI;0xf003f;;;S-1-5-18)\
                         (A;OICI;0xf003f;;;S-1-5-32-544)(A;OICI;0xf003f;;;";
/// The same for the two policy keys: the user may only read, so cannot lift a policy.
const POLICY_ACES: &str = "(A;OICI;0x20019;;;S-1-5-12)(A;OICI;0xf003f;;;S-1-5-18)\
                           (A;OICI;0xf003f;;;S-1-5-32-544)(A;OICI;0x20019;;;";
/// What the hive's root and the policy keys add for themselves, not for the keys below: ALL
/// APPLICATION PACKAGES and one capability, as CmpHiveRootSecurityDescriptor grants on every root.
const PACKAGES_READ: &str = ")(A;;0x20019;;;S-1-15-2-1)(A;;0x20019;;;S-1-15-3-1024-1065365936-\
                             1281604716-3511738428-1654721687-432734479-3232135806-4053264122-\
                             3456934681)";
const POLICY_KEYS: [&str; 2] =
    ["Software\\Policies", "Software\\Microsoft\\Windows\\CurrentVersion\\Policies"];

/// Writes the DACL `start` `aces` `sid` `end` into `out` in UTF-16, terminated. False if it does
/// not fit.
fn JoinSddl(out: &mut [WCHAR], start: &str, aces: &str, sid: &[WCHAR], end: &str) -> bool {
    let text = start.bytes().chain(aces.bytes()).map(WCHAR::from);
    let text = text.chain(sid.iter().copied()).chain(end.bytes().map(WCHAR::from));
    let mut len = 0;
    for c in text.chain(core::iter::once(0)) {
        let Some(slot) = out.get_mut(len) else { return false };
        *slot = c;
        len += 1;
    }
    true
}

extern "C" {
    fn wcslen(s: *const WCHAR) -> usize;
}
const SDDL_REVISION_1: DWORD = 1; // sddl.h
const DACL_SECURITY_INFORMATION: DWORD = 4; // winnt.h
const ERROR_NO_MORE_ITEMS: DWORD = 259; // winerror.h
/// How deep a new user's hive may be. The default user's is 9 deep.
const HIVE_DEPTH: usize = 64;

/// `lpKeyName` is the user's SID as a string: the hive is loaded at `HKEY_USERS\<SID>`.
#[no_mangle]
pub unsafe extern "C" fn CreateUserHive(mut lpKeyName: LPCWSTR, mut lpProfilePath: LPCWSTR) -> BOOL {
    let mut hDefaultKey: HKEY = core::ptr::null_mut();
    let mut hUserKey: HKEY = core::ptr::null_mut();
    let mut Error: LONG = 0;
    let mut Ret: BOOL = FALSE;

    'cleanup: {
    Error = RegOpenKeyExW(
        HKEY_USERS,
        DOT_DEFAULT_KEY.as_ptr() as LPCWSTR,
        0,
        KEY_READ,
        &mut hDefaultKey,
    );
    if Error != (ERROR_SUCCESS as i32) {
        SetLastError(Error as DWORD);
        break 'cleanup;
    }

    Error = RegOpenKeyExW(
        HKEY_USERS,
        lpKeyName,
        0,
        KEY_ALL_ACCESS,
        &mut hUserKey,
    );
    if Error != (ERROR_SUCCESS as i32) {
        SetLastError(Error as DWORD);
        break 'cleanup;
    }

    // Gives the user their own hive, and other users no part in it. Not in the C, whose kernel
    // never checks access to keys. The hive starts as a copy of the default user's, so its keys
    // are there already, with that user's rights; those copied in below inherit.
    let sid = core::slice::from_raw_parts(lpKeyName, wcslen(lpKeyName));
    let SetTreeRights = |key: HKEY, aces: &str| -> LONG {
        // The top key's rights, then those of every key below it.
        let mut sd: [PSECURITY_DESCRIPTOR; 2] = [core::ptr::null_mut(); 2];
        let mut Error = ERROR_SUCCESS as LONG;
        for (sd, (start, end)) in sd.iter_mut().zip([("D:P", PACKAGES_READ), ("D:", ")")]) {
            let mut sddl: [WCHAR; 640] = [0; 640];
            if !JoinSddl(&mut sddl, start, aces, sid, end) {
                Error = ERROR_INSUFFICIENT_BUFFER as LONG;
            } else if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                sd,
                core::ptr::null_mut(),
            ) == 0
            {
                Error = GetLastError() as LONG;
            }
        }
        if Error == ERROR_SUCCESS as LONG {
            Error = RegSetKeySecurity(key, DACL_SECURITY_INFORMATION, sd[0]) as LONG;
        }
        // Depth first: `open` is the path to the current key, `next` the subkey to visit in each.
        let mut open: [HKEY; HIVE_DEPTH] = [core::ptr::null_mut(); HIVE_DEPTH];
        let mut next: [DWORD; HIVE_DEPTH] = [0; HIVE_DEPTH];
        let mut depth = 0;
        open[0] = key;
        while Error == ERROR_SUCCESS as LONG {
            let mut name: [WCHAR; 256] = [0; 256];
            let mut len = name.len() as DWORD;
            Error = RegEnumKeyExW(
                open[depth],
                next[depth],
                name.as_mut_ptr(),
                &mut len,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) as LONG;
            if Error == ERROR_NO_MORE_ITEMS as LONG {
                Error = ERROR_SUCCESS as LONG;
                if depth == 0 {
                    break;
                }
                RegCloseKey(open[depth]);
                depth -= 1;
                continue;
            }
            if Error != ERROR_SUCCESS as LONG {
                break;
            }
            next[depth] += 1;
            if depth + 1 == HIVE_DEPTH {
                Error = ERROR_INSUFFICIENT_BUFFER as LONG;
                break;
            }
            let mut sub: HKEY = core::ptr::null_mut();
            Error = RegOpenKeyExW(open[depth], name.as_ptr(), 0, KEY_ALL_ACCESS, &mut sub) as LONG;
            if Error == ERROR_SUCCESS as LONG {
                depth += 1;
                open[depth] = sub;
                next[depth] = 0;
                Error = RegSetKeySecurity(sub, DACL_SECURITY_INFORMATION, sd[1]) as LONG;
            }
        }
        for key in &open[1..=depth] {
            RegCloseKey(*key);
        }
        for sd in sd {
            LocalFree(sd as HLOCAL);
        }
        Error
    };

    Error = SetTreeRights(hUserKey, USER_ACES);
    for name in POLICY_KEYS {
        if Error != ERROR_SUCCESS as LONG {
            break;
        }
        let mut path: [WCHAR; 64] = [0; 64];
        for (to, from) in path.iter_mut().zip(name.bytes()) {
            *to = WCHAR::from(from);
        }
        let mut hKey: HKEY = core::ptr::null_mut();
        Error = RegCreateKeyExW(
            hUserKey,
            path.as_ptr(),
            0,
            core::ptr::null_mut(),
            0,
            KEY_ALL_ACCESS as DWORD,
            core::ptr::null_mut(),
            &mut hKey,
            core::ptr::null_mut(),
        );
        if Error == ERROR_SUCCESS as LONG {
            Error = SetTreeRights(hKey, POLICY_ACES);
            RegCloseKey(hKey);
        }
    }
    if Error != (ERROR_SUCCESS as i32) {
        DPRINT1!("Setting the rights on the user's hive failed (Error %lu)\n", Error);
        SetLastError(Error as DWORD);
        break 'cleanup;
    }

    if CopyKey(hUserKey, hDefaultKey) == 0 {
        break 'cleanup;
    }

    if UpdateUsersShellFolderSettings(lpProfilePath, hUserKey) == 0 {
        break 'cleanup;
    }

    RegFlushKey(hUserKey);
    Ret = TRUE;

} // cleanup:
    if !hUserKey.is_null() {
        RegCloseKey(hUserKey);
    }

    if !hDefaultKey.is_null() {
        RegCloseKey(hDefaultKey);
    }

    Ret
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  *  ReactOS kernel
//  *  Copyright (C) 2004 ReactOS Team
//  *
//  *  This program is free software; you can redistribute it and/or modify
//  *  it under the terms of the GNU General Public License as published by
//  *  the Free Software Foundation; either version 2 of the License, or
//  *  (at your option) any later version.
//  *
//  *  This program is distributed in the hope that it will be useful,
//  *  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  *  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  *  GNU General Public License for more details.
//  *
//  *  You should have received a copy of the GNU General Public License along
//  *  with this program; if not, write to the Free Software Foundation, Inc.,
//  *  51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.
//  */
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS system libraries
//  * FILE:            dll/win32/userenv/registry.c
//  * PURPOSE:         User profile code
//  * PROGRAMMER:      Eric Kohl
//  */
//
// #include "precomp.h"
//
// #define NDEBUG
// #include <debug.h>
//
// LSTATUS WINAPI RegCopyTreeW( HKEY,  LPCWSTR,  HKEY);
//
// /* FUNCTIONS ***************************************************************/
//
// static
// BOOL
// CopyKey(HKEY hDstKey,
//         HKEY hSrcKey)
// {
//     LONG Error;
//
//     Error = RegCopyTreeW(hSrcKey,
//                          NULL,
//                          hDstKey);
//     if (Error != ERROR_SUCCESS)
//     {
//         SetLastError((DWORD)Error);
//         return FALSE;
//     }
//
//     return TRUE;
// }
//
//
// BOOL
// CreateUserHive(LPCWSTR lpKeyName,
//                LPCWSTR lpProfilePath)
// {
//     HKEY hDefaultKey = NULL;
//     HKEY hUserKey = NULL;
//     LONG Error;
//     BOOL Ret = FALSE;
//
//     DPRINT("CreateUserHive(%S) called\n", lpKeyName);
//
//     Error = RegOpenKeyExW(HKEY_USERS,
//                           L".Default",
//                           0,
//                           KEY_READ,
//                           &hDefaultKey);
//     if (Error != ERROR_SUCCESS)
//     {
//         SetLastError((DWORD)Error);
//         goto Cleanup;
//     }
//
//     Error = RegOpenKeyExW(HKEY_USERS,
//                           lpKeyName,
//                           0,
//                           KEY_ALL_ACCESS,
//                           &hUserKey);
//     if (Error != ERROR_SUCCESS)
//     {
//         SetLastError((DWORD)Error);
//         goto Cleanup;
//     }
//
//     if (!CopyKey(hUserKey, hDefaultKey))
//     {
//         goto Cleanup;
//     }
//
//     if (!UpdateUsersShellFolderSettings(lpProfilePath,
//                                         hUserKey))
//     {
//         goto Cleanup;
//     }
//
//     RegFlushKey(hUserKey);
//     Ret = TRUE;
//
// Cleanup:
//     if (hUserKey != NULL)
//         RegCloseKey (hUserKey);
//
//     if (hDefaultKey != NULL)
//         RegCloseKey (hDefaultKey);
//
//     return Ret;
// }
//
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
