// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn DllMain(inst: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    match reason {
        DLL_WINE_PREATTACH if false => return (FALSE as i32),
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(inst as HMODULE);
        }
        _ => {}
    }
    let _ = reserved;
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCheckVersion(d3d_sdk_ver: UINT, d3dx_sdk_ver: UINT) -> BOOL {
    (d3d_sdk_ver == D3D_SDK_VERSION && d3dx_sdk_ver == D3DX_SDK_VERSION) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCpuOptimizations(enable: BOOL) -> DWORD {
    FIXME!("%#x - stub\n", enable);
    0
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Direct3D X 9 main file
//  *
//  * Copyright (C) 2007 David Adam
//  * Copyright (C) 2008 Tony Wasserka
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
//  *
//  */
//
//
// #include "initguid.h"
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// BOOL WINAPI DllMain(HINSTANCE inst, DWORD reason, void *reserved)
// {
//     switch(reason)
//     {
// #ifndef __REACTOS__
//     case DLL_WINE_PREATTACH:
//         return FALSE; /* prefer native version */
// #endif
//     case DLL_PROCESS_ATTACH:
//         DisableThreadLibraryCalls(inst);
//         break;
//     }
//     return TRUE;
// }
//
// BOOL WINAPI D3DXCheckVersion(UINT d3d_sdk_ver, UINT d3dx_sdk_ver)
// {
//     return d3d_sdk_ver == D3D_SDK_VERSION && d3dx_sdk_ver == D3DX_SDK_VERSION;
// }
//
// DWORD WINAPI D3DXCpuOptimizations(BOOL enable)
// {
//     FIXME("%#x - stub\n", enable);
//     return 0;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
