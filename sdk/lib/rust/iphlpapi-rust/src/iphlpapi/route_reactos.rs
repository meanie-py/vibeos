use crate::prelude::*;
use core::ffi::c_void;

// What the driver is asked to do with the route (ire_type). SET is ours: the C had no such request.
const IP_FORWARD_DEL: u32 = 2;
const IP_FORWARD_ADD: u32 = 3;
const IP_FORWARD_SET: u32 = 4;

/// Sends the route to the driver, which knows the adapters and the routes and checks the caller's rights.
/// The errors are Windows 11's.
unsafe fn program(route: &MIB_IPFORWARDROW, action: u32) -> u32 {
    let mut file: HANDLE = core::ptr::null_mut();
    let status = openTcpFile(&mut file, FILE_READ_DATA | FILE_WRITE_DATA);
    if !NT_SUCCESS(status) {
        return RtlNtStatusToDosError(status);
    }

    // There is one IP entity for all adapters; dwForwardIfIndex says which adapter is meant.
    let mut entity: TDIEntityID = core::mem::zeroed();
    let status = getNthIpEntity(file, 0, &mut entity);
    let mut error = RtlNtStatusToDosError(status);
    if NT_SUCCESS(status) {
        let mut request: TCP_REQUEST_SET_INFORMATION_EX_ROUTE_ENTRY = core::mem::zeroed();
        let set = request.Req.as_mut();
        set.ID.toi_class = INFO_CLASS_PROTOCOL;
        set.ID.toi_type = INFO_TYPE_PROVIDER;
        set.ID.toi_id = IP_MIB_ARPTABLE_ENTRY_ID;
        set.ID.toi_entity.tei_instance = entity.tei_instance;
        set.ID.toi_entity.tei_entity = CL_NL_ENTITY;
        set.BufferSize = core::mem::size_of::<IPRouteEntry>() as u32;

        let mut entry: IPRouteEntry = core::mem::zeroed();
        entry.ire_dest = route.dwForwardDest;
        entry.ire_mask = route.dwForwardMask;
        entry.ire_gw = route.dwForwardNextHop;
        entry.ire_index = route.dwForwardIfIndex;
        entry.ire_type = action;
        entry.ire_proto = *route.__bindgen_anon_2.dwForwardProto.as_ref();
        entry.ire_age = route.dwForwardAge;
        entry.ire_metric1 = route.dwForwardMetric1;
        entry.ire_metric2 = route.dwForwardMetric2;
        entry.ire_metric3 = route.dwForwardMetric3;
        entry.ire_metric4 = route.dwForwardMetric4;
        entry.ire_metric5 = route.dwForwardMetric5;
        (set.Buffer.as_mut_ptr() as *mut IPRouteEntry).write_unaligned(entry);

        let mut returned: u32 = 0;
        error = NO_ERROR;
        if DeviceIoControl(
            file,
            IOCTL_TCP_SET_INFORMATION_EX,
            &mut request as *mut _ as *mut c_void,
            core::mem::size_of_val(&request) as u32,
            core::ptr::null_mut(),
            0,
            &mut returned,
            core::ptr::null_mut(),
        ) == 0
        {
            error = GetLastError();
        }
    }
    closeTcpFile(file);

    if error == ERROR_ALREADY_EXISTS {
        ERROR_OBJECT_ALREADY_EXISTS
    } else {
        error
    }
}

/// What Windows 11 checks before the caller's rights: an ordinary user gets these errors, too, but can't
/// open the driver for changes.
unsafe fn plausible(route: &MIB_IPFORWARDROW) -> Result<(), u32> {
    // Less than any adapter's own metric.
    if route.dwForwardMetric1 == 0 {
        return Err(ERROR_BAD_ARGUMENTS);
    }
    let name = getInterfaceNameByIndex(route.dwForwardIfIndex);
    if name.is_null() {
        return Err(ERROR_FILE_NOT_FOUND);
    }
    consumeInterfaceName(name as *const u8);
    let mask = u32::from_be(route.dwForwardMask);
    let local = *route.__bindgen_anon_2.dwForwardProto.as_ref() == MIB_IPPROTO_LOCAL as u32;
    if mask.leading_ones() + mask.trailing_zeros() != 32 || local {
        return Err(ERROR_INVALID_PARAMETER);
    }
    Ok(())
}

unsafe fn checked(route: &MIB_IPFORWARDROW, action: u32) -> u32 {
    match plausible(route) {
        Ok(()) => program(route, action),
        Err(error) => error,
    }
}

#[no_mangle]
pub unsafe extern "C" fn createIpForwardEntry(pRoute: *mut MIB_IPFORWARDROW) -> u32 {
    checked(&*pRoute, IP_FORWARD_ADD)
}

#[no_mangle]
pub unsafe extern "C" fn setIpForwardEntry(pRoute: *mut MIB_IPFORWARDROW) -> u32 {
    checked(&*pRoute, IP_FORWARD_SET)
}

#[no_mangle]
pub unsafe extern "C" fn deleteIpForwardEntry(pRoute: *mut MIB_IPFORWARDROW) -> u32 {
    program(&*pRoute, IP_FORWARD_DEL)
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * iphlpapi dll implementation -- Setting and storing route information
//  *
//  * These are stubs for functions that set routing information on the target
//  * operating system.  They are grouped here because their implementation will
//  * vary widely by operating system.
//  *
//  * Copyright (C) 2004 Art Yerkes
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
//  * Foundation, Inc., 51 Franklin Street, Fifth Floor, Boston, MA  02110-1301  USA
//  */
//
// #include <config.h>
// #include "iphlpapi_private.h"
//
// #define IP_FORWARD_ADD 3
// #define IP_FORWARD_DEL 2
//
// WINE_DEFAULT_DEBUG_CHANNEL(iphlpapi);
//
// DWORD createIpForwardEntry( PMIB_IPFORWARDROW pRoute ) {
//     HANDLE tcpFile;
//     NTSTATUS status = openTcpFile( &tcpFile, FILE_READ_DATA | FILE_WRITE_DATA );
//     TCP_REQUEST_SET_INFORMATION_EX_ROUTE_ENTRY req =
//         TCP_REQUEST_SET_INFORMATION_INIT;
//     IPRouteEntry *rte;
//     TDIEntityID   id;
//     DWORD         returnSize = 0;
//
//     TRACE!("Called.\n");
//
//     if( NT_SUCCESS(status) ) {
//         status = getNthIpEntity( tcpFile, pRoute->dwForwardIfIndex, &id );
//
//         if( NT_SUCCESS(status) ) {
//             req.Req.ID.toi_class                = INFO_CLASS_PROTOCOL;
//             req.Req.ID.toi_type                 = INFO_TYPE_PROVIDER;
//             req.Req.ID.toi_id                   = IP_MIB_ARPTABLE_ENTRY_ID;
//             req.Req.ID.toi_entity.tei_instance  = id.tei_instance;
//             req.Req.ID.toi_entity.tei_entity    = CL_NL_ENTITY;
//             req.Req.BufferSize                  = sizeof(*rte);
//             rte                                 =
//                 (IPRouteEntry *)&req.Req.Buffer[0];
//
//             // dwForwardPolicy
//             // dwForwardNextHopAS
//             rte->ire_dest    = pRoute->dwForwardDest;
//             rte->ire_mask    = pRoute->dwForwardMask;
//             rte->ire_gw      = pRoute->dwForwardNextHop;
//             rte->ire_index   = pRoute->dwForwardIfIndex;
//             rte->ire_type    = IP_FORWARD_ADD;
//             rte->ire_proto   = pRoute->dwForwardProto;
//             rte->ire_age     = pRoute->dwForwardAge;
//             rte->ire_metric1 = pRoute->dwForwardMetric1;
//             rte->ire_metric2 = pRoute->dwForwardMetric2;
//             rte->ire_metric3 = pRoute->dwForwardMetric3;
//             rte->ire_metric4 = pRoute->dwForwardMetric4;
//             rte->ire_metric5 = pRoute->dwForwardMetric5;
//
//             status = DeviceIoControl( tcpFile,
//                                       IOCTL_TCP_SET_INFORMATION_EX,
//                                       &req,
//                                       sizeof(req),
//                                       NULL,
//                                       0,
//                                       &returnSize,
//                                       NULL );
//         }
//
//         closeTcpFile( tcpFile );
//     }
//
//     TRACE!("Returning: %08x (IOCTL was %08x)\n", status, IOCTL_TCP_SET_INFORMATION_EX);
//
//     if( NT_SUCCESS(status) )
// 	return NO_ERROR;
//     else
// 	return status;
// }
//
// DWORD setIpForwardEntry( PMIB_IPFORWARDROW pRoute ) {
//     FIXME!(":stub\n");
//     return (DWORD) 0;
// }
//
// DWORD deleteIpForwardEntry( PMIB_IPFORWARDROW pRoute ) {
//     HANDLE tcpFile;
//     NTSTATUS status = openTcpFile( &tcpFile, FILE_READ_DATA | FILE_WRITE_DATA );
//     TCP_REQUEST_SET_INFORMATION_EX_ROUTE_ENTRY req =
//         TCP_REQUEST_SET_INFORMATION_INIT;
//     IPRouteEntry *rte;
//     TDIEntityID   id;
//     DWORD         returnSize = 0;
//
//     TRACE!("Called.\n");
//
//     if( NT_SUCCESS(status) ) {
//         status = getNthIpEntity( tcpFile, pRoute->dwForwardIfIndex, &id );
//
//         if( NT_SUCCESS(status) ) {
//             req.Req.ID.toi_class                = INFO_CLASS_PROTOCOL;
//             req.Req.ID.toi_type                 = INFO_TYPE_PROVIDER;
//             req.Req.ID.toi_id                   = IP_MIB_ARPTABLE_ENTRY_ID;
//             req.Req.ID.toi_entity.tei_instance  = id.tei_instance;
//             req.Req.ID.toi_entity.tei_entity    = CL_NL_ENTITY;
//             req.Req.BufferSize                  = sizeof(*rte);
//             rte                                 =
//                 (IPRouteEntry *)&req.Req.Buffer[0];
//
//             // dwForwardPolicy
//             // dwForwardNextHopAS
//             rte->ire_dest    = pRoute->dwForwardDest;
//             rte->ire_mask    = INADDR_NONE;
//             rte->ire_gw      = pRoute->dwForwardNextHop;
//             rte->ire_index   = pRoute->dwForwardIfIndex;
//             rte->ire_type    = IP_FORWARD_DEL;
//             rte->ire_proto   = pRoute->dwForwardProto;
//             rte->ire_age     = pRoute->dwForwardAge;
//             rte->ire_metric1 = pRoute->dwForwardMetric1;
//             rte->ire_metric2 = INADDR_NONE;
//             rte->ire_metric3 = INADDR_NONE;
//             rte->ire_metric4 = INADDR_NONE;
//             rte->ire_metric5 = INADDR_NONE;
//
//             status = DeviceIoControl( tcpFile,
//                                       IOCTL_TCP_SET_INFORMATION_EX,
//                                       &req,
//                                       sizeof(req),
//                                       NULL,
//                                       0,
//                                       &returnSize,
//                                       NULL );
//         }
//
//         closeTcpFile( tcpFile );
//     }
//
//     TRACE!("Returning: %08x (IOCTL was %08x)\n", status, IOCTL_TCP_SET_INFORMATION_EX);
//
//     if( NT_SUCCESS(status) )
// 	return NO_ERROR;
//     else
// 	return status;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
