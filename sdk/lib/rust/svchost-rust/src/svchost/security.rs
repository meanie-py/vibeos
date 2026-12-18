// rustconv-assembly: free-functions
use crate::prelude::*;
use crate::svchost::globals::MemAlloc;
use crate::svchost::globals::MemFree;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub static mut NtSid: SID = SID {
    Revision: SID_REVISION as u8,
    SubAuthorityCount: 1,
    IdentifierAuthority: SID_IDENTIFIER_AUTHORITY { Value: [0, 0, 0, 0, 0, 5] },
    SubAuthority: [SECURITY_LOCAL_SYSTEM_RID],
};
#[no_mangle]
pub unsafe extern "system" fn DwInitializeSdFromThreadToken(ppSecurityDescriptor: *mut PVOID, ppAcl: *mut PACL) -> DWORD {
    let mut hToken: HANDLE = core::ptr::null_mut();
    let mut dwGroupLength: DWORD = core::mem::zeroed();
    let mut dwUserLength: DWORD = core::mem::zeroed();
    let mut dwError: DWORD;
    let mut dwAlignLength: DWORD;
    let mut pTokenGroup: PTOKEN_PRIMARY_GROUP;
    let mut pTokenUser: PTOKEN_USER;
    let mut pListOfExplicitEntries: _EXPLICIT_ACCESS_W = core::mem::zeroed();
    let mut pAcl: PACL = core::ptr::null_mut();
    let mut pSd: PISECURITY_DESCRIPTOR;

    *ppSecurityDescriptor = core::ptr::null_mut();
    *ppAcl = core::ptr::null_mut();

    if OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 0, &mut hToken) == (FALSE as i32)
    {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut hToken) == (FALSE as i32)
        {
            return GetLastError();
        }
    }

    if (GetTokenInformation(hToken, TokenUser, core::ptr::null_mut(), 0, &mut dwUserLength) != (FALSE as i32)) ||
        (GetLastError() != ERROR_INSUFFICIENT_BUFFER)
    {
        return GetLastError();
    }

    if (GetTokenInformation(hToken, TokenPrimaryGroup, core::ptr::null_mut(), 0, &mut dwGroupLength) != (FALSE as i32)) ||
        (GetLastError() != ERROR_INSUFFICIENT_BUFFER)
    {
        return GetLastError();
    }

    dwAlignLength = (ALIGN_UP!(dwUserLength, ULONG)) as u32;
    pSd = MemAlloc(0,
        dwAlignLength +
        dwGroupLength +
        core::mem::size_of::<_SECURITY_DESCRIPTOR>() as DWORD) as PISECURITY_DESCRIPTOR;
    if pSd.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    dwError = ERROR_SUCCESS;

    pTokenUser = pSd.add(1 as usize) as PTOKEN_USER;
    pTokenGroup = (pTokenUser as usize + dwAlignLength as usize) as PTOKEN_PRIMARY_GROUP;

    if InitializeSecurityDescriptor((pSd).cast(), SECURITY_DESCRIPTOR_REVISION) == (FALSE as i32)
    {
        dwError = GetLastError();
    }

    if GetTokenInformation(hToken,
        TokenUser,
        pTokenUser as *mut core::ffi::c_void,
        dwUserLength,
        &mut dwUserLength) == (FALSE as i32)
    {
        dwError = GetLastError();
    }

    if GetTokenInformation(hToken,
        TokenPrimaryGroup,
        pTokenGroup as *mut core::ffi::c_void,
        dwGroupLength,
        &mut dwGroupLength) == (FALSE as i32)
    {
        dwError = GetLastError();
    }

    if SetSecurityDescriptorOwner((pSd).cast(), (*pTokenUser).User.Sid, (FALSE) as BOOL) == (FALSE as i32)
    {
        dwError = GetLastError();
    }

    if SetSecurityDescriptorGroup((pSd).cast(), (*pTokenGroup).PrimaryGroup, (FALSE) as BOOL) == (FALSE as i32)
    {
        dwError = GetLastError();
    }

    if dwError == ERROR_SUCCESS
    {
        pListOfExplicitEntries.grfAccessMode = SET_ACCESS;
        pListOfExplicitEntries.Trustee.TrusteeType = TRUSTEE_IS_GROUP;
        pListOfExplicitEntries.grfAccessPermissions = 1;
        pListOfExplicitEntries.grfInheritance = 0;
        pListOfExplicitEntries.Trustee.pMultipleTrustee = core::ptr::null_mut();
        pListOfExplicitEntries.Trustee.MultipleTrusteeOperation = NO_MULTIPLE_TRUSTEE;
        pListOfExplicitEntries.Trustee.TrusteeForm = TRUSTEE_IS_SID;
        pListOfExplicitEntries.Trustee.ptstrName = core::ptr::addr_of_mut!(NtSid) as LPWSTR;
        dwError = SetEntriesInAclW(1, core::ptr::addr_of_mut!(pListOfExplicitEntries), core::ptr::null_mut(), &mut pAcl);
        if dwError == ERROR_SUCCESS
        {
            if SetSecurityDescriptorDacl((pSd).cast(), 1, pAcl, (FALSE) as BOOL) == (FALSE as i32)
            {
                LocalFree((pAcl).cast());
                dwError = GetLastError();
            }
            else
            {
                *ppSecurityDescriptor = pSd as PVOID;
                *ppAcl = pAcl;
                return ERROR_SUCCESS;
            }
        }
    }

    MemFree((pSd).cast());
    dwError
}
#[no_mangle]
pub unsafe extern "system" fn InitializeSecurity(dwParam: DWORD, dwAuthnLevel: DWORD, dwImpLevel: DWORD, dwCapabilities: DWORD) -> BOOL {
    let mut hr: HRESULT;
    let mut pAcl: PACL = core::ptr::null_mut();
    let mut pSecurityDescriptor: PSECURITY_DESCRIPTOR = core::ptr::null_mut();
    let mut pGlobalOptions: *mut IGlobalOptions = core::ptr::null_mut();

    if DwInitializeSdFromThreadToken(&mut pSecurityDescriptor as *mut _ as *mut PVOID, &mut pAcl) == ERROR_SUCCESS {
        hr = CoInitializeEx(core::ptr::null_mut(), COINIT_DISABLE_OLE1DDE);
    } else {
        hr = E_FAIL;
    }

    if hr >= 0 {
        DBG_TRACE!("Calling CoInitializeSecurity (dwAuthCapabilities = 0x%08x)\n", dwCapabilities);
        hr = CoInitializeSecurity(
            pSecurityDescriptor,
            -1,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            dwAuthnLevel,
            dwImpLevel,
            core::ptr::null_mut(),
            dwCapabilities,
            core::ptr::null_mut(),
        );
        if hr < 0 {
            DBG_ERR!("CoInitializeSecurity returned hr=0x%08x\n", hr);
        }
    }

    MemFree(pSecurityDescriptor);
    LocalFree((pAcl).cast());

    if hr >= 0 {
        hr = CoCreateInstance(
            &CLSID_GlobalOptions,
            core::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_IGlobalOptions,
            &mut pGlobalOptions as *mut _ as *mut LPVOID,
        );
        if hr >= 0 {
            hr = (*pGlobalOptions).Set(COMGLB_EXCEPTION_HANDLING, COMGLB_EXCEPTION_DONOT_HANDLE);
            (*pGlobalOptions).Release();
        }
    }

    (hr >= 0) as BOOL
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * PROJECT:     ReactOS Service Host
//  * LICENSE:     BSD - See COPYING.ARM in the top level directory
//  * FILE:        base/services/svchost/security.cxx
//  * PURPOSE:     Initializes the COM Object Security Model and Parameters
//  * PROGRAMMERS: ReactOS Portable Systems Group
//  */
//
// /* INCLUDES ******************************************************************/
//
// extern "C"
// {
// #include "svchost.h"
//
// #include <aclapi.h>
// #include <objidl.h>
// }
//
// /* GLOBALS *******************************************************************/
//
// SID NtSid = { SID_REVISION, 1, { SECURITY_NT_AUTHORITY }, { SECURITY_LOCAL_SYSTEM_RID } };
//
// /* FUNCTIONS *****************************************************************/
//
// DWORD
// WINAPI
// DwInitializeSdFromThreadToken (
//           PVOID *ppSecurityDescriptor,
//           PACL *ppAcl
//     )
// {
//     HANDLE hToken;
//     DWORD dwGroupLength, dwUserLength, dwError, dwAlignLength;
//     PTOKEN_PRIMARY_GROUP pTokenGroup;
//     PTOKEN_USER pTokenUser;
//     EXPLICIT_ACCESS_W pListOfExplicitEntries;
//     PACL pAcl = NULL;
//     PISECURITY_DESCRIPTOR pSd;
//
//     /* Assume failure */
//     *ppSecurityDescriptor = NULL;
//     *ppAcl = NULL;
//
//     /* Open the token of the current thread */
//     if (OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 0, &hToken) == FALSE)
//     {
//         /* The thread is not impersonating, use the process token */
//         if (OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &hToken) == FALSE)
//         {
//             /* No token could be queried, fail */
//             return GetLastError();
//         }
//     }
//
//     /* Get the size of the token's user */
//     if ((GetTokenInformation(hToken, TokenUser, NULL, 0, &dwUserLength) != FALSE) ||
//         (GetLastError() != ERROR_INSUFFICIENT_BUFFER))
//     {
//         return GetLastError();
//     }
//
//     /* Get the size of the token's primary group */
//     if ((GetTokenInformation(hToken, TokenPrimaryGroup, NULL, 0, &dwGroupLength) != FALSE) ||
//         (GetLastError() != ERROR_INSUFFICIENT_BUFFER))
//     {
//         return GetLastError();
//     }
//
//     /* Allocate an SD large enough to hold the SIDs for the above */
//     dwAlignLength = ALIGN_UP(dwUserLength, ULONG);
//     pSd = (PISECURITY_DESCRIPTOR)MemAlloc(0,
//                                           dwAlignLength +
//                                           dwGroupLength +
//                                           sizeof(*pSd));
//     if (pSd == NULL) return ERROR_OUTOFMEMORY;
//
//     /* Assume success for now */
//     dwError = ERROR_SUCCESS;
//
//     /* We'll put them right after the SD itself */
//     pTokenUser = (PTOKEN_USER)(pSd + 1);
//     pTokenGroup = (PTOKEN_PRIMARY_GROUP)((ULONG_PTR)pTokenUser + dwAlignLength);
//
//     /* Now initialize it */
//     if (InitializeSecurityDescriptor(pSd, SECURITY_DESCRIPTOR_REVISION) == FALSE)
//     {
//         dwError = GetLastError();
//     }
//
//     /* And do the actual query for the user */
//     if (GetTokenInformation(hToken,
//                             TokenUser,
//                             pTokenUser,
//                             dwUserLength,
//                             &dwUserLength) == FALSE)
//     {
//         dwError = GetLastError();
//     }
//
//     /* And then the actual query for the primary group */
//     if (GetTokenInformation(hToken,
//                             TokenPrimaryGroup,
//                             pTokenGroup,
//                             dwGroupLength,
//                             &dwGroupLength) == FALSE)
//     {
//         dwError = GetLastError();
//     }
//
//     /* Set the user as owner */
//     if (SetSecurityDescriptorOwner(pSd, pTokenUser->User.Sid, FALSE) == FALSE)
//     {
//         dwError = GetLastError();
//     }
//
//     /* Set the group as primary */
//     if (SetSecurityDescriptorGroup(pSd, pTokenGroup->PrimaryGroup, FALSE) == FALSE)
//     {
//         dwError = GetLastError();
//     }
//
//     /* Did everything so far work out? */
//     if (dwError == ERROR_SUCCESS)
//     {
//         /* Yes, create an ACL granting the SYSTEM account access */
//         pListOfExplicitEntries.grfAccessMode = SET_ACCESS;
//         pListOfExplicitEntries.Trustee.TrusteeType = TRUSTEE_IS_GROUP;
//         pListOfExplicitEntries.grfAccessPermissions = 1;
//         pListOfExplicitEntries.grfInheritance = 0;
//         pListOfExplicitEntries.Trustee.pMultipleTrustee = 0;
//         pListOfExplicitEntries.Trustee.MultipleTrusteeOperation = NO_MULTIPLE_TRUSTEE;
//         pListOfExplicitEntries.Trustee.TrusteeForm = TRUSTEE_IS_SID;
//         pListOfExplicitEntries.Trustee.ptstrName = (LPWSTR)&NtSid;
//         dwError = SetEntriesInAclW(1, &pListOfExplicitEntries, NULL, &pAcl);
//         if (dwError == ERROR_SUCCESS)
//         {
//             /* Make that ACL the DACL of the SD we just built */
//             if (SetSecurityDescriptorDacl(pSd, 1, pAcl, FALSE) == FALSE)
//             {
//                 /* We failed, bail out */
//                 LocalFree(pAcl);
//                 dwError = GetLastError();
//             }
//             else
//             {
//                 /* Now we have the SD and the ACL all ready to go */
//                 *ppSecurityDescriptor = pSd;
//                 *ppAcl = pAcl;
//                 return ERROR_SUCCESS;
//             }
//         }
//     }
//
//     /* Failure path, we'll free the SD since the caller can't use it */
//     MemFree(pSd);
//     return dwError;
// }
// BOOL
// WINAPI
// InitializeSecurity (
//          DWORD dwParam,
//          DWORD dwAuthnLevel,
//          DWORD dwImpLevel,
//          DWORD dwCapabilities
//     )
// {
//     HRESULT hr;
//     PACL pAcl;
//     PSECURITY_DESCRIPTOR pSecurityDescriptor;
//     IGlobalOptions *pGlobalOptions;
//     ASSERT(dwParam != 0);
//
//     /* Create a valid SD and ACL based on the current thread's token */
//     if (DwInitializeSdFromThreadToken(&pSecurityDescriptor, &pAcl) == ERROR_SUCCESS)
//     {
//         /* It worked -- initialize COM without DDE support */
//         hr = CoInitializeEx(NULL, COINIT_DISABLE_OLE1DDE);
//     }
//     else
//     {
//         /* Don't keep going if we don't have an SD */
//         hr = E_FAIL;
//     }
//
//     /* Did we make it? */
//     if (SUCCEEDED(hr))
//     {
//         /* Indeed, initialize COM security now */
//         DBG_TRACE("Calling CoInitializeSecurity (dwAuthCapabilities = 0x%08x)\n",
//                   dwCapabilities);
//         hr = CoInitializeSecurity(pSecurityDescriptor,
//                                   -1,
//                                   NULL,
//                                   NULL,
//                                   dwAuthnLevel,
//                                   dwImpLevel,
//                                   NULL,
//                                   dwCapabilities,
//                                   NULL);
//         if (FAILED(hr)) DBG_ERR("CoInitializeSecurity returned hr=0x%08x\n", hr);
//     }
//
//     /* Free the SD and ACL since we no longer need it */
//     MemFree(pSecurityDescriptor);
//     LocalFree(pAcl);
//
//     /* Did we initialize COM correctly? */
//     if (SUCCEEDED(hr))
//     {
//         /* Get the COM Global Options Interface */
//         hr = CoCreateInstance(CLSID_GlobalOptions,
//                               NULL,
//                               CLSCTX_INPROC_SERVER,
//                               IID_IGlobalOptions,
//                               (LPVOID*)&pGlobalOptions);
//         if (SUCCEEDED(hr))
//         {
//             /* Use it to disable COM exception handling */
//             hr = pGlobalOptions->Set(COMGLB_EXCEPTION_HANDLING,
//                                      COMGLB_EXCEPTION_DONOT_HANDLE);
//             pGlobalOptions->Release();
//             ASSERT(SUCCEEDED(hr));
//         }
//     }
//
//     /* Return whether all COM calls were successful or not */
//     return SUCCEEDED(hr);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
