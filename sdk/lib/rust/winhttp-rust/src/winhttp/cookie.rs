// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winhttp::request::add_request_headers;
use core::ffi::c_void;
use winelist_rust::{list, list_add_head, list_add_tail, list_init, list_remove};

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct cookie {
    pub entry: list,
    pub name: *mut u16,
    pub value: *mut u16,
    pub path: *mut u16,
}

#[repr(C)]
pub struct domain {
    pub entry: list,
    pub name: *mut u16,
    pub cookies: list,
}

#[repr(C)]
pub struct attr {
    pub name: *mut u16,
    pub value: *mut u16,
}
unsafe extern "C" fn add_domain(session: *mut session, name: *mut WCHAR) -> *mut domain {
    let mut domain: *mut domain = heap_alloc_zero((core::mem::size_of::<domain>() as SIZE_T) as _) as *mut domain;
    if domain.is_null() {
        return core::ptr::null_mut();
    }

    list_init(core::ptr::addr_of_mut!((*domain).entry));
    list_init(core::ptr::addr_of_mut!((*domain).cookies));

    (*domain).name = strdupW(name);
    list_add_tail(core::ptr::addr_of_mut!((*session).cookie_cache), core::ptr::addr_of_mut!((*domain).entry));

    domain
}
unsafe extern "C" fn find_cookie(domain: *mut domain, path: *const WCHAR, name: *const WCHAR) -> *mut cookie {
    let mut item: *mut list;
    let mut cookie: *mut cookie;
    item = (*domain).cookies.next;
    while item != core::ptr::addr_of_mut!((*domain).cookies) {
        cookie = (item as *mut u8).sub(core::mem::offset_of!(cookie, entry)) as *mut cookie;
        if strcmpW((*cookie).path, path) == 0 && strcmpW((*cookie).name, name) == 0 {
            return cookie;
        }
        item = (*item).next;
    }
    core::ptr::null_mut::<cookie>()
}
unsafe extern "C" fn domain_match(name: *const WCHAR, domain: *mut domain, partial: BOOL) -> BOOL {
    if partial != 0 && strstrW(name, (*domain).name).is_null() {
        return (FALSE) as BOOL;
    } else if partial == 0 && strcmpW(name, (*domain).name) != 0 {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn free_cookie(cookie: *mut cookie) {
    heap_free((*cookie).name as *mut ::core::ffi::c_void);
    heap_free((*cookie).value as *mut ::core::ffi::c_void);
    heap_free((*cookie).path as *mut ::core::ffi::c_void);
    heap_free(cookie as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn delete_cookie(cookie: *mut cookie) {
    list_remove(core::ptr::addr_of_mut!((*cookie).entry));
    free_cookie(cookie);
}
unsafe extern "C" fn delete_domain(domain: *mut domain) {
    let mut cookie: *mut cookie;
    let mut item: *mut list = (*domain).cookies.next;
    let mut next: *mut list = (*item).next;
    while item != &raw mut (*domain).cookies {
        cookie = winelist_rust::LIST_ENTRY!(item, cookie, entry);
        delete_cookie(cookie);
        item = next;
        next = (*item).next;
    }
    list_remove(&raw mut (*domain).entry);
    heap_free((*domain).name as *mut core::ffi::c_void);
    heap_free(domain as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn destroy_cookies(session: *mut session) {
    let mut item: *mut list = core::ptr::null_mut();
    let mut next: *mut list = core::ptr::null_mut();
    let mut domain: *mut domain = core::ptr::null_mut();
    item = (*session).cookie_cache.next;
    next = (*item).next;
    while item != core::ptr::addr_of_mut!((*session).cookie_cache) {
        domain = winelist_rust::LIST_ENTRY!(item, domain, entry);
        delete_domain(domain);
        item = next;
        next = (*item).next;
    }
}
unsafe extern "C" fn add_cookie(session: *mut session, cookie: *mut cookie, domain_name: *mut WCHAR, path: *mut WCHAR) -> BOOL {
    let mut domain: *mut domain = core::ptr::null_mut();
    let mut old_cookie: *mut cookie = core::ptr::null_mut();
    let mut item: *mut list = core::ptr::null_mut();

    (*cookie).path = strdupW(path);
    if (*cookie).path.is_null() {
        return (FALSE) as BOOL;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*session).cs));

    item = (*session).cookie_cache.next;
    while item != core::ptr::addr_of_mut!((*session).cookie_cache) as *mut list {
        domain = (item as *mut u8).sub(core::mem::offset_of!(domain, entry)) as *mut domain;
        if domain_match(domain_name, domain, (FALSE) as BOOL) != 0 {
            break;
        }
        domain = core::ptr::null_mut();
        item = (*item).next;
    }

    if domain.is_null() {
        domain = add_domain(session, domain_name);
    } else {
        old_cookie = find_cookie(domain, path, (*cookie).name);
        if !old_cookie.is_null() {
            delete_cookie(old_cookie);
        }
    }

    if !domain.is_null() {
        list_add_head(core::ptr::addr_of_mut!((*domain).cookies), core::ptr::addr_of_mut!((*cookie).entry));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*session).cs));
    (!domain.is_null()) as BOOL
}
unsafe extern "C" fn parse_cookie(string: *const WCHAR) -> *mut cookie {
    let mut cookie: *mut cookie = core::ptr::null_mut();
    let mut p: *const WCHAR = strchrW(string, '=' as u16);
    if p.is_null() {
        p = string.offset(strlenW(string) as isize);
    }
    let mut len: i32 = p.offset_from(string) as i32;
    while len != 0
        && *string.offset((len - 1) as isize) as i32 == ' ' as i32
    {
        len -= 1;
    }
    if len == 0 {
        return core::ptr::null_mut();
    }

    cookie = heap_alloc_zero((core::mem::size_of::<cookie>() as SIZE_T) as _) as *mut cookie;
    if cookie.is_null() {
        return core::ptr::null_mut();
    }
    list_init(core::ptr::addr_of_mut!((*cookie).entry));

    (*cookie).name = heap_alloc(
        ((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
    ) as *mut WCHAR;
    if (*cookie).name.is_null() {
        heap_free(cookie as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    memcpy(
        (*cookie).name as *mut core::ffi::c_void,
        string as *const core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
    );
    *(*cookie).name.offset(len as isize) = 0 as WCHAR;

    let fresh = p;
    p = p.offset(1);
    if *fresh == '=' as WCHAR {
        while *p == ' ' as WCHAR {
            p = p.offset(1);
        }
        len = strlenW(p) as i32;
        while len != 0 && *p.offset((len - 1) as isize) == ' ' as WCHAR {
            len -= 1;
        }

        (*cookie).value = heap_alloc(
            ((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        ) as *mut WCHAR;
        if (*cookie).value.is_null() {
            free_cookie(cookie);
            return core::ptr::null_mut();
        }
        memcpy(
            (*cookie).value as *mut core::ffi::c_void,
            p as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        );
        *(*cookie).value.offset(len as isize) = 0 as WCHAR;
    }
    cookie
}
unsafe extern "C" fn free_attr(attr: *mut attr) {
    if attr.is_null() {
        return;
    }
    heap_free((*attr).name as *mut core::ffi::c_void);
    heap_free((*attr).value as *mut core::ffi::c_void);
    heap_free(attr as *mut core::ffi::c_void);
}
unsafe extern "C" fn parse_attr(str: *const WCHAR, used: *mut ::core::ffi::c_int) -> *mut attr {
    let mut p: *const WCHAR = str;
    let mut q: *const WCHAR = core::ptr::null();
    let mut attr: *mut attr = core::ptr::null_mut();
    let mut len: ::core::ffi::c_int;

    while *p == ' ' as WCHAR {
        p = p.offset(1);
    }
    q = p;
    while *q != 0 && *q != ' ' as WCHAR && *q != '=' as WCHAR && *q != ';' as WCHAR {
        q = q.offset(1);
    }
    len = q.offset_from(p) as ::core::ffi::c_int;
    if len == 0 {
        return core::ptr::null_mut();
    }

    attr = heap_alloc((core::mem::size_of::<attr>() as SIZE_T) as _) as *mut attr;
    if attr.is_null() {
        return core::ptr::null_mut();
    }
    (*attr).name = heap_alloc(
        (((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize)) as _,
    ) as *mut WCHAR;
    if (*attr).name.is_null() {
        heap_free(attr as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    }
    memcpy(
        (*attr).name as *mut ::core::ffi::c_void,
        p as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    );
    *(*attr).name.offset(len as isize) = 0 as WCHAR;
    (*attr).value = core::ptr::null_mut();

    p = q;
    while *p == ' ' as WCHAR {
        p = p.offset(1);
    }
    let fresh = p;
    p = p.offset(1);
    if *fresh == '=' as WCHAR {
        while *p == ' ' as WCHAR {
            p = p.offset(1);
        }
        q = p;
        while *q != 0 && *q != ';' as WCHAR {
            q = q.offset(1);
        }
        len = q.offset_from(p) as ::core::ffi::c_int;
        while len != 0 && *p.offset((len - 1) as isize) == ' ' as WCHAR {
            len -= 1;
        }

        (*attr).value = heap_alloc(
            (((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize)) as _,
        ) as *mut WCHAR;
        if (*attr).value.is_null() {
            free_attr(attr);
            return core::ptr::null_mut();
        }
        memcpy(
            (*attr).value as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        *(*attr).value.offset(len as isize) = 0 as WCHAR;
    }

    while *q == ' ' as WCHAR {
        q = q.offset(1);
    }
    if *q == ';' as WCHAR {
        q = q.offset(1);
    }
    *used = q.offset_from(str) as ::core::ffi::c_int;

    return attr;
}
#[no_mangle]
pub unsafe extern "C" fn set_cookies(request: *mut request, cookies: *const WCHAR) -> BOOL {
    static pathW: [u16; 5] = [0x0070u16, 0x0061, 0x0074, 0x0068, 0x0000];
    static domainW: [u16; 7] = [0x0064u16, 0x006F, 0x006D, 0x0061, 0x0069, 0x006E, 0x0000];
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut buffer: *mut WCHAR;
    let mut p: *mut WCHAR;
    let mut cookie_domain: *mut WCHAR = core::ptr::null_mut();
    let mut cookie_path: *mut WCHAR = core::ptr::null_mut();
    let mut attr: *mut attr;
    let mut domain: *mut attr = core::ptr::null_mut();
    let mut path: *mut attr = core::ptr::null_mut();
    let session: *mut session = (*(*request).connect).session;
    let mut cookie: *mut cookie;
    let mut len: ::core::ffi::c_int;
    let mut used: ::core::ffi::c_int = 0;

    len = (strlenW(cookies)) as i32;
    buffer = heap_alloc(
        (((len + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize)) as _,
    ) as *mut WCHAR;
    if buffer.is_null() {
        return (FALSE) as BOOL;
    }
    strcpyW(buffer, cookies);

    p = buffer;
    while *p != 0 && *p != (';' as WCHAR) {
        p = p.add(1);
    }
    if *p == (';' as WCHAR) {
        let fresh = p;
        p = p.add(1);
        *fresh = 0;
    }
    cookie = parse_cookie(buffer);
    if cookie.is_null() {
        heap_free(buffer as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }
    len = (strlenW(p)) as i32;
    while len != 0 && {
        attr = parse_attr(p, &mut used);
        !attr.is_null()
    } {
        if strcmpiW((*attr).name, domainW.as_ptr()) == 0 {
            domain = attr;
            cookie_domain = (*attr).value;
        } else if strcmpiW((*attr).name, pathW.as_ptr()) == 0 {
            path = attr;
            cookie_path = (*attr).value;
        } else {
            FIXME!(b"unhandled attribute %s\n\0".as_ptr() as PCHAR, debugstr_w((*attr).name));
            free_attr(attr);
        }
        len -= used;
        p = p.add(used as usize);
    }

    'end: {
        if cookie_domain.is_null() {
            cookie_domain = strdupW((*(*request).connect).servername);
            if cookie_domain.is_null() {
                break 'end;
            }
        }
        if cookie_path.is_null() {
            cookie_path = strdupW((*request).path);
            if cookie_path.is_null() {
                break 'end;
            }
        }

        p = strrchrW(cookie_path, '/' as WCHAR);
        if !p.is_null() && p != cookie_path {
            *p = 0;
        }
        ret = add_cookie(session, cookie, cookie_domain, cookie_path);
    }

    if ret == 0 {
        free_cookie(cookie);
    }
    if !domain.is_null() {
        free_attr(domain);
    } else {
        heap_free(cookie_domain as *mut ::core::ffi::c_void);
    }
    if !path.is_null() {
        free_attr(path);
    } else {
        heap_free(cookie_path as *mut ::core::ffi::c_void);
    }
    heap_free(buffer as *mut ::core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn add_cookie_headers(request: *mut request) -> BOOL {
    let session: *mut session = (*(*request).connect).session;

    EnterCriticalSection(&raw mut (*session).cs);

    let mut domain_cursor: *mut list = (*session).cookie_cache.next;
    while domain_cursor != &raw mut (*session).cookie_cache {
        let domain: *mut domain = (domain_cursor as *mut u8)
            .sub(core::mem::offset_of!(domain, entry)) as *mut domain;
        if domain_match((*(*request).connect).servername, domain, (TRUE) as BOOL) != 0 {
            let mut cookie_cursor: *mut list = (*domain).cookies.next;
            while cookie_cursor != &raw mut (*domain).cookies {
                let cookie: *mut cookie = (cookie_cursor as *mut u8)
                    .sub(core::mem::offset_of!(cookie, entry)) as *mut cookie;

                if strstrW((*request).path, (*cookie).path) == (*request).path {
                    static cookieW: [WCHAR; 8] = [0x0043u16, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065, 0x003A, 0x0020];
                    let len_cookie: core::ffi::c_int = ARRAY_SIZE!(cookieW) as core::ffi::c_int;
                    let len_name: core::ffi::c_int = strlenW((*cookie).name) as core::ffi::c_int;
                    let mut len: core::ffi::c_int = len_cookie + len_name;
                    if !(*cookie).value.is_null() {
                        len += strlenW((*cookie).value) as core::ffi::c_int + 1;
                    }
                    let header: *mut WCHAR = heap_alloc(
                        (((len + 1) as SIZE_T)
                            * core::mem::size_of::<WCHAR>() as SIZE_T) as _,
                    ) as *mut WCHAR;
                    if header.is_null() {
                        LeaveCriticalSection(&raw mut (*session).cs);
                        return (FALSE) as BOOL;
                    }

                    memcpy(
                        header as *mut core::ffi::c_void,
                        cookieW.as_ptr() as *const core::ffi::c_void,
                        ((len_cookie as SIZE_T) * core::mem::size_of::<WCHAR>() as SIZE_T) as _,
                    );
                    strcpyW(header.add(len_cookie as usize), (*cookie).name);
                    if !(*cookie).value.is_null() {
                        *header.add((len_cookie + len_name) as usize) = '=' as WCHAR;
                        strcpyW(
                            header.add((len_cookie + len_name + 1) as usize),
                            (*cookie).value,
                        );
                    }

                    add_request_headers(
                        request,
                        header,
                        len as DWORD,
                        (WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON) as DWORD,
                    );
                    heap_free(header as *mut core::ffi::c_void);
                }
                cookie_cursor = (*cookie_cursor).next;
            }
        }
        domain_cursor = (*domain_cursor).next;
    }

    LeaveCriticalSection(&raw mut (*session).cs);
    return (TRUE) as BOOL;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Hans Leidekker for CodeWeavers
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
// #include "wine/list.h"
// #include "winhttp_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winhttp);
//
// struct cookie
// {
//     struct list entry;
//     WCHAR *name;
//     WCHAR *value;
//     WCHAR *path;
// };
//
// struct domain
// {
//     struct list entry;
//     WCHAR *name;
//     struct list cookies;
// };
//
// static struct domain *add_domain( struct session *session, WCHAR *name )
// {
//     struct domain *domain;
//
//     if (!(domain = heap_alloc_zero( sizeof(struct domain) ))) return NULL;
//
//     list_init( &domain->entry );
//     list_init( &domain->cookies );
//
//     domain->name = strdupW( name );
//     list_add_tail( &session->cookie_cache, &domain->entry );
//
//     TRACE("%s\n", debugstr_w(domain->name));
//     return domain;
// }
//
// static struct cookie *find_cookie( struct domain *domain, const WCHAR *path, const WCHAR *name )
// {
//     struct list *item;
//     struct cookie *cookie;
//
//     LIST_FOR_EACH( item, &domain->cookies )
//     {
//         cookie = LIST_ENTRY!( item, struct cookie, entry );
//         if (!strcmpW( cookie->path, path ) && !strcmpW( cookie->name, name ))
//         {
//             TRACE("found %s=%s\n", debugstr_w(cookie->name), debugstr_w(cookie->value));
//             return cookie;
//          }
//     }
//     return NULL;
// }
//
// static BOOL domain_match( const WCHAR *name, struct domain *domain, BOOL partial )
// {
//     TRACE("comparing %s with %s\n", debugstr_w(name), debugstr_w(domain->name));
//
//     if (partial && !strstrW( name, domain->name )) return FALSE;
//     else if (!partial && strcmpW( name, domain->name )) return FALSE;
//     return TRUE;
// }
//
// static void free_cookie( struct cookie *cookie )
// {
//     heap_free( cookie->name );
//     heap_free( cookie->value );
//     heap_free( cookie->path );
//     heap_free( cookie );
// }
//
// static void delete_cookie( struct cookie *cookie )
// {
//     list_remove( &cookie->entry );
//     free_cookie( cookie );
// }
//
// static void delete_domain( struct domain *domain )
// {
//     struct cookie *cookie;
//     struct list *item, *next;
//
//     LIST_FOR_EACH_SAFE( item, next, &domain->cookies )
//     {
//         cookie = LIST_ENTRY!( item, struct cookie, entry );
//         delete_cookie( cookie );
//     }
//
//     list_remove( &domain->entry );
//     heap_free( domain->name );
//     heap_free( domain );
// }
//
// void destroy_cookies( struct session *session )
// {
//     struct list *item, *next;
//     struct domain *domain;
//
//     LIST_FOR_EACH_SAFE( item, next, &session->cookie_cache )
//     {
//         domain = LIST_ENTRY!( item, struct domain, entry );
//         delete_domain( domain );
//     }
// }
//
// static BOOL add_cookie( struct session *session, struct cookie *cookie, WCHAR *domain_name, WCHAR *path )
// {
//     struct domain *domain = NULL;
//     struct cookie *old_cookie;
//     struct list *item;
//
//     if (!(cookie->path = strdupW( path ))) return FALSE;
//
//     EnterCriticalSection( &session->cs );
//
//     LIST_FOR_EACH( item, &session->cookie_cache )
//     {
//         domain = LIST_ENTRY!( item, struct domain, entry );
//         if (domain_match( domain_name, domain, FALSE )) break;
//         domain = NULL;
//     }
//     if (!domain) domain = add_domain( session, domain_name );
//     else if ((old_cookie = find_cookie( domain, path, cookie->name ))) delete_cookie( old_cookie );
//
//     if (domain)
//     {
//         list_add_head( &domain->cookies, &cookie->entry );
//         TRACE("domain %s path %s <- %s=%s\n", debugstr_w(domain_name), debugstr_w(cookie->path),
//               debugstr_w(cookie->name), debugstr_w(cookie->value));
//     }
//
//     LeaveCriticalSection( &session->cs );
//     return domain != NULL;
// }
//
// static struct cookie *parse_cookie( const WCHAR *string )
// {
//     struct cookie *cookie;
//     const WCHAR *p;
//     int len;
//
//     if (!(p = strchrW( string, '=' ))) p = string + strlenW( string );
//     len = p - string;
//     while (len && string[len - 1] == ' ') len--;
//     if (!len) return NULL;
//
//     if (!(cookie = heap_alloc_zero( sizeof(struct cookie) ))) return NULL;
//     list_init( &cookie->entry );
//
//     if (!(cookie->name = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         heap_free( cookie );
//         return NULL;
//     }
//     memcpy( cookie->name, string, len * sizeof(WCHAR) );
//     cookie->name[len] = 0;
//
//     if (*p++ == '=')
//     {
//         while (*p == ' ') p++;
//         len = strlenW( p );
//         while (len && p[len - 1] == ' ') len--;
//
//         if (!(cookie->value = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//         {
//             free_cookie( cookie );
//             return NULL;
//         }
//         memcpy( cookie->value, p, len * sizeof(WCHAR) );
//         cookie->value[len] = 0;
//     }
//     return cookie;
// }
//
// struct attr
// {
//     WCHAR *name;
//     WCHAR *value;
// };
//
// static void free_attr( struct attr *attr )
// {
//     if (!attr) return;
//     heap_free( attr->name );
//     heap_free( attr->value );
//     heap_free( attr );
// }
//
// static struct attr *parse_attr( const WCHAR *str, int *used )
// {
//     const WCHAR *p = str, *q;
//     struct attr *attr;
//     int len;
//
//     while (*p == ' ') p++;
//     q = p;
//     while (*q && *q != ' ' && *q != '=' && *q != ';') q++;
//     len = q - p;
//     if (!len) return NULL;
//
//     if (!(attr = heap_alloc( sizeof(struct attr) ))) return NULL;
//     if (!(attr->name = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//     {
//         heap_free( attr );
//         return NULL;
//     }
//     memcpy( attr->name, p, len * sizeof(WCHAR) );
//     attr->name[len] = 0;
//     attr->value = NULL;
//
//     p = q;
//     while (*p == ' ') p++;
//     if (*p++ == '=')
//     {
//         while (*p == ' ') p++;
//         q = p;
//         while (*q && *q != ';') q++;
//         len = q - p;
//         while (len && p[len - 1] == ' ') len--;
//
//         if (!(attr->value = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//         {
//             free_attr( attr );
//             return NULL;
//         }
//         memcpy( attr->value, p, len * sizeof(WCHAR) );
//         attr->value[len] = 0;
//     }
//
//     while (*q == ' ') q++;
//     if (*q == ';') q++;
//     *used = q - str;
//
//     return attr;
// }
//
// BOOL set_cookies( struct request *request, const WCHAR *cookies )
// {
//     static const WCHAR pathW[] = {'p','a','t','h',0};
//     static const WCHAR domainW[] = {'d','o','m','a','i','n',0};
//     BOOL ret = FALSE;
//     WCHAR *buffer, *p;
//     WCHAR *cookie_domain = NULL, *cookie_path = NULL;
//     struct attr *attr, *domain = NULL, *path = NULL;
//     struct session *session = request->connect->session;
//     struct cookie *cookie;
//     int len, used;
//
//     len = strlenW( cookies );
//     if (!(buffer = heap_alloc( (len + 1) * sizeof(WCHAR) ))) return FALSE;
//     strcpyW( buffer, cookies );
//
//     p = buffer;
//     while (*p && *p != ';') p++;
//     if (*p == ';') *p++ = 0;
//     if (!(cookie = parse_cookie( buffer )))
//     {
//         heap_free( buffer );
//         return FALSE;
//     }
//     len = strlenW( p );
//     while (len && (attr = parse_attr( p, &used )))
//     {
//         if (!strcmpiW( attr->name, domainW ))
//         {
//             domain = attr;
//             cookie_domain = attr->value;
//         }
//         else if (!strcmpiW( attr->name, pathW ))
//         {
//             path = attr;
//             cookie_path = attr->value;
//         }
//         else
//         {
//             FIXME( "unhandled attribute %s\n", debugstr_w(attr->name) );
//             free_attr( attr );
//         }
//         len -= used;
//         p += used;
//     }
//     if (!cookie_domain && !(cookie_domain = strdupW( request->connect->servername ))) goto end;
//     if (!cookie_path && !(cookie_path = strdupW( request->path ))) goto end;
//
//     if ((p = strrchrW( cookie_path, '/' )) && p != cookie_path) *p = 0;
//     ret = add_cookie( session, cookie, cookie_domain, cookie_path );
//
// end:
//     if (!ret) free_cookie( cookie );
//     if (domain) free_attr( domain );
//     else heap_free( cookie_domain );
//     if (path) free_attr( path );
//     else heap_free( cookie_path );
//     heap_free( buffer );
//     return ret;
// }
//
// BOOL add_cookie_headers( struct request *request )
// {
//     struct list *domain_cursor;
//     struct session *session = request->connect->session;
//
//     EnterCriticalSection( &session->cs );
//
//     LIST_FOR_EACH( domain_cursor, &session->cookie_cache )
//     {
//         struct domain *domain = LIST_ENTRY!( domain_cursor, struct domain, entry );
//         if (domain_match( request->connect->servername, domain, TRUE ))
//         {
//             struct list *cookie_cursor;
//             TRACE("found domain %s\n", debugstr_w(domain->name));
//
//             LIST_FOR_EACH( cookie_cursor, &domain->cookies )
//             {
//                 struct cookie *cookie = LIST_ENTRY!( cookie_cursor, struct cookie, entry );
//
//                 TRACE("comparing path %s with %s\n", debugstr_w(request->path), debugstr_w(cookie->path));
//
//                 if (strstrW( request->path, cookie->path ) == request->path)
//                 {
//                     static const WCHAR cookieW[] = {'C','o','o','k','i','e',':',' '};
//                     int len, len_cookie = ARRAY_SIZE( cookieW ), len_name = strlenW( cookie->name );
//                     WCHAR *header;
//
//                     len = len_cookie + len_name;
//                     if (cookie->value) len += strlenW( cookie->value ) + 1;
//                     if (!(header = heap_alloc( (len + 1) * sizeof(WCHAR) )))
//                     {
//                         LeaveCriticalSection( &session->cs );
//                         return FALSE;
//                     }
//
//                     memcpy( header, cookieW, len_cookie * sizeof(WCHAR) );
//                     strcpyW( header + len_cookie, cookie->name );
//                     if (cookie->value)
//                     {
//                         header[len_cookie + len_name] = '=';
//                         strcpyW( header + len_cookie + len_name + 1, cookie->value );
//                     }
//
//                     TRACE("%s\n", debugstr_w(header));
//                     add_request_headers( request, header, len,
//                                          WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_COALESCE_WITH_SEMICOLON );
//                     heap_free( header );
//                 }
//             }
//         }
//     }
//
//     LeaveCriticalSection( &session->cs );
//     return TRUE;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
