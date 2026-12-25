// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::uxtheme::errinfo::UXTHEME_DeleteParseErrorInfo;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDLL: HINSTANCE, fdwReason: DWORD, lpv: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hInstDLL as HMODULE);
            UXTHEME_InitSystem(hInstDLL);
        }
        DLL_PROCESS_DETACH => {
            UXTHEME_UnInitSystem(hInstDLL);
        }
        DLL_THREAD_ATTACH => {}
        DLL_THREAD_DETACH => {
            UXTHEME_DeleteParseErrorInfo();
        }
        _ => {}
    }
    (TRUE as i32)
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Win32 5.1 Themes
//  *
//  * Copyright (C) 2003 Kevin Koltzau
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "uxthemep.h"
//
// /***********************************************************************/
//
// BOOL WINAPI DllMain(HINSTANCE hInstDLL, DWORD fdwReason, LPVOID lpv)
// {
//     TRACE("%p 0x%x %p: stub\n", hInstDLL, fdwReason, lpv);
//     switch(fdwReason) {
//         case DLL_PROCESS_ATTACH:
//             DisableThreadLibraryCalls(hInstDLL);
//             UXTHEME_InitSystem(hInstDLL);
//             break;
//         case DLL_PROCESS_DETACH:
//             UXTHEME_UnInitSystem(hInstDLL);
//             break;
//         case DLL_THREAD_ATTACH:
//             break;
//         case DLL_THREAD_DETACH:
//             UXTHEME_DeleteParseErrorInfo();
//             break;
//     }
//     return TRUE;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
