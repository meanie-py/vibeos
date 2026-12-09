// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winhttp::request::close_connection;
use crate::winhttp::session::send_callback;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_0,
}

static mut handle_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut handle_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut handle_cs_debug.ProcessLocksList,
            Blink: &raw mut handle_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 {
            // handle.c: WineDebugString = "dll/win32/winhttp/handle.c: handle_cs". A pointer-to-integer
            // cast is not allowed in a const initializer and the label is debug-only, so it stays 0.
            WineDebugString: 0,
        },
    }};

static mut handle_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const handle_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut handles: *mut *mut object_header =
    ::core::ptr::null::<*mut object_header>() as *mut *mut object_header;

static mut next_handle: ULONG_PTR = 0;

static mut max_handles: ULONG_PTR = 0;

pub const HANDLE_CHUNK_SIZE: ULONG_PTR = 0x10;
#[no_mangle]
pub unsafe extern "C" fn addref_object(hdr: *mut object_header) -> *mut object_header {
    let refs: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*hdr).refs) as *mut ::core::ffi::c_long) as ULONG;
    let _ = refs;
    hdr
}
#[no_mangle]
pub unsafe extern "C" fn grab_object(hinternet: HINTERNET) -> *mut object_header {
    let mut hdr: *mut object_header = core::ptr::null_mut();
    let mut handle: ULONG_PTR = hinternet as ULONG_PTR;

    EnterCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    if handle > 0
        && handle <= max_handles
        && !(*handles.offset((handle - 1) as isize)).is_null()
    {
        hdr = addref_object(*handles.offset((handle - 1) as isize));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(handle_cs));

    hdr
}
#[no_mangle]
pub unsafe extern "C" fn release_object(hdr: *mut object_header) {
    let refs: ULONG = InterlockedDecrement(&raw mut (*hdr).refs as *mut ::core::ffi::c_long) as ULONG;
    if refs == 0 {
        if (*hdr).type_ == WINHTTP_HANDLE_TYPE_REQUEST as DWORD {
            close_connection(hdr as *mut request);
        }
        send_callback(
            hdr,
            WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING as DWORD,
            &raw mut (*hdr).handle as LPVOID,
            ::core::mem::size_of::<HINTERNET>() as DWORD,
        );
        if (*hdr).type_ != WINHTTP_HANDLE_TYPE_SESSION as DWORD {
            list_remove(&raw mut (*hdr).entry);
        }
        (*(*hdr).vtbl).destroy.unwrap_unchecked()(hdr);
    }
}
#[no_mangle]
pub unsafe extern "C" fn alloc_handle(hdr: *mut object_header) -> HINTERNET {
    let mut p: *mut *mut object_header = core::ptr::null_mut();
    let mut handle: ULONG_PTR = 0;
    let mut num: ULONG_PTR = 0;
    list_init(&raw mut (*hdr).children);
    (*hdr).handle = NULL as HINTERNET;
    EnterCriticalSection(&raw mut handle_cs);
    'end: {
        if max_handles == 0 {
            num = HANDLE_CHUNK_SIZE;
            p = heap_alloc_zero(((core::mem::size_of::<ULONG_PTR>() as SIZE_T).wrapping_mul(num as SIZE_T)) as _) as *mut *mut object_header;
            if p.is_null() {
                break 'end;
            }
            handles = p;
            max_handles = num;
        }
        if max_handles == next_handle {
            num = max_handles * 2;
            p = heap_realloc_zero(handles as LPVOID, (core::mem::size_of::<ULONG_PTR>() as SIZE_T).wrapping_mul(num as SIZE_T)) as *mut *mut object_header;
            if p.is_null() {
                break 'end;
            }
            handles = p;
            max_handles = num;
        }
        handle = next_handle;
        if !(*handles.offset(handle as isize)).is_null() {
            ERR!(b"handle isn't free but should be\n\0".as_ptr() as PCHAR);
        }
        let slot = handles.offset(handle as isize);
        *slot = addref_object(hdr);
        (*hdr).handle = (handle + 1) as HINTERNET;
        while (next_handle < max_handles) && !(*handles.offset(next_handle as isize)).is_null() {
            next_handle += 1;
        }
    }
    LeaveCriticalSection(&raw mut handle_cs);
    (*hdr).handle
}
#[no_mangle]
pub unsafe extern "C" fn free_handle(hinternet: HINTERNET) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut handle: ULONG_PTR = hinternet as ULONG_PTR;
    let mut hdr: *mut object_header = core::ptr::null_mut();
    let mut child: *mut object_header;
    let mut next: *mut object_header;

    EnterCriticalSection(&raw mut handle_cs);

    if handle > 0 && handle <= max_handles {
        handle = handle.wrapping_sub(1);
        if !(*handles.add(handle as usize)).is_null() {
            hdr = *handles.add(handle as usize);
            *handles.add(handle as usize) = core::ptr::null_mut();
            ret = (TRUE) as BOOL;
        }
    }

    LeaveCriticalSection(&raw mut handle_cs);

    if !hdr.is_null() {
        child = ((*hdr).children.next as *mut u8)
            .sub(core::mem::offset_of!(object_header, entry)) as *mut object_header;
        next = ((*child).entry.next as *mut u8)
            .sub(core::mem::offset_of!(object_header, entry)) as *mut object_header;
        while &raw mut (*child).entry != &raw mut (*hdr).children {
            free_handle((*child).handle);
            child = next;
            next = ((*child).entry.next as *mut u8)
                .sub(core::mem::offset_of!(object_header, entry)) as *mut object_header;
        }
        release_object(hdr);
    }

    EnterCriticalSection(&raw mut handle_cs);
    if next_handle > handle && (*handles.add(handle as usize)).is_null() {
        next_handle = handle;
    }
    LeaveCriticalSection(&raw mut handle_cs);

    ret
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Hans Leidekker for CodeWeavers
//  *
//  * Based on the handle implementation from wininet.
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
// #include "config.h"
// #include "ws2tcpip.h"
// #include <stdarg.h>
//
// #include "windef.h"
// #include "winbase.h"
// #include "winhttp.h"
//
// #include "wine/debug.h"
// #include "winhttp_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// #define HANDLE_CHUNK_SIZE 0x10
//
// static CRITICAL_SECTION handle_cs;
// static CRITICAL_SECTION_DEBUG handle_cs_debug =
// {
//     0, 0, &handle_cs,
//     { &handle_cs_debug.ProcessLocksList, &handle_cs_debug.ProcessLocksList },
//       0, 0, { (ULONG_PTR)(__FILE__ ": handle_cs") }
// };
// static CRITICAL_SECTION handle_cs = { &handle_cs_debug, -1, 0, 0, 0, 0 };
//
// static struct object_header **handles;
// static ULONG_PTR next_handle;
// static ULONG_PTR max_handles;
//
// struct object_header *addref_object( struct object_header *hdr )
// {
//     ULONG refs = InterlockedIncrement( &hdr->refs );
//     TRACE("%p -> refcount = %d\n", hdr, refs);
//     return hdr;
// }
//
// struct object_header *grab_object( HINTERNET hinternet )
// {
//     struct object_header *hdr = NULL;
//     ULONG_PTR handle = (ULONG_PTR)hinternet;
//
//     EnterCriticalSection( &handle_cs );
//
//     if ((handle > 0) && (handle <= max_handles) && handles[handle - 1])
//         hdr = addref_object( handles[handle - 1] );
//
//     LeaveCriticalSection( &handle_cs );
//
//     TRACE("handle 0x%lx -> %p\n", handle, hdr);
//     return hdr;
// }
//
// void release_object( struct object_header *hdr )
// {
//     ULONG refs = InterlockedDecrement( &hdr->refs );
//     TRACE("object %p refcount = %d\n", hdr, refs);
//     if (!refs)
//     {
//         if (hdr->type == WINHTTP_HANDLE_TYPE_REQUEST) close_connection( (struct request *)hdr );
//
//         send_callback( hdr, WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING, &hdr->handle, sizeof(HINTERNET) );
//
//         TRACE("destroying object %p\n", hdr);
//         if (hdr->type != WINHTTP_HANDLE_TYPE_SESSION) list_remove( &hdr->entry );
//         hdr->vtbl->destroy( hdr );
//     }
// }
//
// HINTERNET alloc_handle( struct object_header *hdr )
// {
//     struct object_header **p;
//     ULONG_PTR handle, num;
//
//     list_init( &hdr->children );
//     hdr->handle = NULL;
//
//     EnterCriticalSection( &handle_cs );
//     if (!max_handles)
//     {
//         num = HANDLE_CHUNK_SIZE;
//         if (!(p = heap_alloc_zero( sizeof(ULONG_PTR) * num ))) goto end;
//         handles = p;
//         max_handles = num;
//     }
//     if (max_handles == next_handle)
//     {
//         num = max_handles * 2;
//         if (!(p = heap_realloc_zero( handles, sizeof(ULONG_PTR) * num ))) goto end;
//         handles = p;
//         max_handles = num;
//     }
//     handle = next_handle;
//     if (handles[handle]) ERR("handle isn't free but should be\n");
//
//     handles[handle] = addref_object( hdr );
//     hdr->handle = (HINTERNET)(handle + 1);
//     while ((next_handle < max_handles) && handles[next_handle]) next_handle++;
//
// end:
//     LeaveCriticalSection( &handle_cs );
//     return hdr->handle;
// }
//
// BOOL free_handle( HINTERNET hinternet )
// {
//     BOOL ret = FALSE;
//     ULONG_PTR handle = (ULONG_PTR)hinternet;
//     struct object_header *hdr = NULL, *child, *next;
//
//     EnterCriticalSection( &handle_cs );
//
//     if ((handle > 0) && (handle <= max_handles))
//     {
//         handle--;
//         if (handles[handle])
//         {
//             hdr = handles[handle];
//             TRACE("destroying handle 0x%lx for object %p\n", handle + 1, hdr);
//             handles[handle] = NULL;
//             ret = TRUE;
//         }
//     }
//
//     LeaveCriticalSection( &handle_cs );
//
//     if (hdr)
//     {
//         LIST_FOR_EACH_ENTRY_SAFE( child, next, &hdr->children, struct object_header, entry )
//         {
//             TRACE("freeing child handle %p for parent handle 0x%lx\n", child->handle, handle + 1);
//             free_handle( child->handle );
//         }
//         release_object( hdr );
//     }
//
//     EnterCriticalSection( &handle_cs );
//     if (next_handle > handle && !handles[handle]) next_handle = handle;
//     LeaveCriticalSection( &handle_cs );
//
//     return ret;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
