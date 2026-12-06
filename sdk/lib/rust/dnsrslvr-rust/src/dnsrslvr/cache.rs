use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
static mut DnsCache: RESOLVER_CACHE = unsafe { core::mem::zeroed() };
static mut DnsCacheInitialized: BOOL = 0i32;

// cache.c defines these as file-local macros:
//   #define DnsCacheLock!()   do { EnterCriticalSection(&DnsCache.Lock); } while (0)
//   #define DnsCacheUnlock!() do { LeaveCriticalSection(&DnsCache.Lock); } while (0)
// They do REAL work, so they are not no-ops — but they stay macros to match the C's scope
// (file-local, never exported) and to keep the call sites reading identically.
macro_rules! DnsCacheLock {
    () => {
        EnterCriticalSection(core::ptr::addr_of_mut!(DnsCache.Lock))
    };
}
macro_rules! DnsCacheUnlock {
    () => {
        LeaveCriticalSection(core::ptr::addr_of_mut!(DnsCache.Lock))
    };
}
/// Whether an entry keyed by `owner` (its first record's name) answers a query for `name`.
/// dnsapi names records as Windows 11 does, without the trailing dot (winref
/// 20261205-090127-DHlmtS: `one.one.one.one` for the absolute query `one.one.one.one.`), so
/// one trailing dot on either side is not part of the name. The C compared the strings
/// whole, which was right only while dnsapi echoed the caller's string as every owner.
unsafe fn names_match(owner: LPCWSTR, name: LPCWSTR) -> bool {
    if owner.is_null() || name.is_null() {
        return false;
    }
    let bare = |p: LPCWSTR| {
        let mut n = wcslen(p);
        if n > 1 && *p.add(n - 1) == b'.' as u16 {
            n -= 1;
        }
        n
    };
    let n = bare(owner);
    n == bare(name) && _wcsnicmp(owner, name, n) == 0
}

#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheInitialize() {
    DbgPrint(b"DnsIntCacheInitialize()\n\0".as_ptr() as *const c_char);

    if DnsCacheInitialized != (0u8) as i32 {
        return;
    }

    InitializeCriticalSection(core::ptr::addr_of_mut!(DnsCache.Lock) as LPCRITICAL_SECTION);
    InitializeListHead(core::ptr::addr_of_mut!(DnsCache.RecordList));
    DnsCacheInitialized = (1u8) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheFree() {
    if DnsCacheInitialized == 0 {
        return;
    }
    if DnsCache.RecordList.Flink.is_null() {
        return;
    }
    DnsIntCacheFlush(CACHE_FLUSH_ALL);
    DeleteCriticalSection(core::ptr::addr_of_mut!(DnsCache.Lock));
    DnsCacheInitialized = 0;
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheRemoveEntryItem(CacheEntry: *mut RESOLVER_CACHE_ENTRY) {
    RemoveEntryList(core::ptr::addr_of_mut!((*CacheEntry).CacheLink));
    DnsRecordListFree((*CacheEntry).Record, DnsFreeRecordList);
    HeapFree(GetProcessHeap(), 0, CacheEntry as _);
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheFlush(ulFlags: ULONG) -> DNS_STATUS {
    EnterCriticalSection(core::ptr::addr_of_mut!(DnsCache.Lock));

    let mut entry = (*core::ptr::addr_of_mut!(DnsCache)).RecordList.Flink;
    while entry != core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList) {
        let next_entry = (*entry).Flink;

        let cache_entry = (entry as *const u8)
            .sub(core::mem::offset_of!(RESOLVER_CACHE_ENTRY, CacheLink))
            as *mut RESOLVER_CACHE_ENTRY;

        if ((ulFlags & CACHE_FLUSH_HOSTS_FILE_ENTRIES) != 0 && (*cache_entry).bHostsFileEntry != (0u8) as i32)
            || ((ulFlags & CACHE_FLUSH_NON_HOSTS_FILE_ENTRIES) != 0 && (*cache_entry).bHostsFileEntry == (0u8) as i32)
        {
            DnsIntCacheRemoveEntryItem(cache_entry);
        }

        entry = next_entry;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(DnsCache.Lock));

    ERROR_SUCCESS
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntFlushCacheEntry(pszName: LPCWSTR, wType: WORD) -> DNS_STATUS {
    DnsCacheLock!();
    let list_head: *mut LIST_ENTRY = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList);
    let mut entry: *mut LIST_ENTRY = (*list_head).Flink;
    while entry != list_head {
        let next_entry: *mut LIST_ENTRY = (*entry).Flink;
        let cache_entry: *mut RESOLVER_CACHE_ENTRY = (entry as *mut u8).sub(core::mem::offset_of!(RESOLVER_CACHE_ENTRY, CacheLink)) as *mut RESOLVER_CACHE_ENTRY;
        let record_ptr: *mut DNS_RECORD = (*cache_entry).Record;
        if names_match((*record_ptr).pName, pszName) && (*cache_entry).bHostsFileEntry == (0u8) as i32 {
            if wType == (DNS_TYPE_ANY) as u16 || (*record_ptr).wType == wType {
                DnsIntCacheRemoveEntryItem(cache_entry);
            }
        }
        entry = next_entry;
    }
    DnsCacheUnlock!();
    ERROR_SUCCESS
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheGetEntryByName(
    Name: LPCWSTR,
    wType: u16,
    dwFlags: u32,
    Record: *mut *mut DNS_RECORDW,
) -> u32 {
    let mut status: u32 = DNS_INFO_NO_RECORDS;

    *Record = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of!(DnsCache.Lock) as *mut _);

    let mut NextEntry = (*core::ptr::addr_of!(DnsCache.RecordList)).Flink;
    while NextEntry as *const _ != core::ptr::addr_of!(DnsCache.RecordList) as *const _ {
        let CacheEntry = (NextEntry as *const u8)
            .sub(core::mem::offset_of!(RESOLVER_CACHE_ENTRY, CacheLink))
            as *mut RESOLVER_CACHE_ENTRY;

        if names_match((*(*CacheEntry).Record).pName, Name) {
            *Record = DnsRecordSetCopyEx(
                (*CacheEntry).Record,
                DnsCharSetUnicode,
                DnsCharSetUnicode,
            );
            status = ERROR_SUCCESS;
            break;
        }

        NextEntry = (*NextEntry).Flink;
    }

    LeaveCriticalSection(core::ptr::addr_of!(DnsCache.Lock) as *mut _);

    status
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheRemoveEntryByName(Name: LPCWSTR) -> i32 {
    let mut Ret: i32 = 0;
    let mut NextEntry: PLIST_ENTRY;
    let mut CacheEntry: *mut RESOLVER_CACHE_ENTRY;

    /* Lock the cache */
    DnsCacheLock!();

    /* Match the Id with all the entries in the List */
    let record_list = core::ptr::addr_of!(DnsCache.RecordList) as *mut LIST_ENTRY;
    NextEntry = (*record_list).Flink;
    while NextEntry != record_list {
        /* Get the Current Entry */
        let offset = core::mem::offset_of!(RESOLVER_CACHE_ENTRY, CacheLink);
        CacheEntry = (NextEntry as usize - offset) as *mut RESOLVER_CACHE_ENTRY;

        /* Check if this is the Catalog Entry ID we want */
        if names_match((*(*CacheEntry).Record).pName, Name) {
            /* Remove the entry */
            DnsIntCacheRemoveEntryItem(CacheEntry);
            Ret = 1;
            break;
        }

        NextEntry = (*NextEntry).Flink;
    }

    /* Release the cache */
    DnsCacheUnlock!();

    /* Return */
    Ret
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheAddEntry(Record: PDNS_RECORDW, bHostsFileEntry: BOOLEAN) {
    DnsCacheLock!();
    let entry = HeapAlloc(GetProcessHeap(), 0, (core::mem::size_of::<RESOLVER_CACHE_ENTRY>()) as SIZE_T) as *mut RESOLVER_CACHE_ENTRY;
    if entry.is_null() {
        // The C returned here still holding the lock, so the next lookup deadlocked the
        // service.
        DnsCacheUnlock!();
        return;
    }
    // A resolved entry REPLACES an older one for the same name. The C only appended, and a
    // query whose answer is owned by another name never hits (a search-list join asks
    // `host` and is answered for `host.corp.example`), so every repeat of it added another
    // copy for the life of the service. Hosts-file entries are loaded once and kept apart.
    if bHostsFileEntry == 0 && !Record.is_null() {
        let head = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList);
        let mut link = (*head).Flink;
        while link != head {
            let next = (*link).Flink;
            let old = (link as *mut u8).sub(core::mem::offset_of!(RESOLVER_CACHE_ENTRY, CacheLink)) as *mut RESOLVER_CACHE_ENTRY;
            if (*old).bHostsFileEntry == 0 && names_match((*(*old).Record).pName, (*Record).pName) {
                DnsIntCacheRemoveEntryItem(old);
            }
            link = next;
        }
    }
    (*entry).bHostsFileEntry = (bHostsFileEntry) as i32;
    (*entry).Record = DnsRecordSetCopyEx(Record, DnsCharSetUnicode, DnsCharSetUnicode);
    let cache = core::ptr::addr_of_mut!(DnsCache);
    InsertTailList(
        core::ptr::addr_of_mut!((*cache).RecordList),
        core::ptr::addr_of_mut!((*entry).CacheLink),
    );
    DnsCacheUnlock!();
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheGetEntries(
    ppCacheEntries: *mut *mut DNS_CACHE_ENTRY,
) -> u32 {
    let mut p_last_entry: *mut DNS_CACHE_ENTRY = core::ptr::null_mut();

    // Lock the cache
    DnsCacheLock!();

    *ppCacheEntries = core::ptr::null_mut();

    let mut next_entry: *mut LIST_ENTRY = DnsCache.RecordList.Flink;
    let record_list_ptr = core::ptr::addr_of!(DnsCache.RecordList) as *mut LIST_ENTRY;

    while next_entry != record_list_ptr {
        // Get the Current Entry using CONTAINING_RECORD
        let cache_entry: *mut RESOLVER_CACHE_ENTRY = {
            let offset = core::mem::offset_of!(RESOLVER_CACHE_ENTRY, CacheLink);
            (next_entry as *const u8).sub(offset) as *mut _
        };

        // DPRINT lines omitted (debug only)

        let new_entry = midl_user_allocate((core::mem::size_of::<DNS_CACHE_ENTRY>()) as SIZE_T)
            as *mut DNS_CACHE_ENTRY;
        if new_entry.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        let name_ptr = (*(*cache_entry).Record).pName;
        let name_len = wcslen(name_ptr);
        (*new_entry).pszName = midl_user_allocate(
            ((name_len + 1) * core::mem::size_of::<u16>()) as SIZE_T,
        ) as *mut u16;
        if (*new_entry).pszName.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        wcscpy((*new_entry).pszName, name_ptr);
        (*new_entry).wType1 = (*(*cache_entry).Record).wType;
        (*new_entry).wType2 = 0;
        (*new_entry).wFlags = 0;

        if p_last_entry.is_null() {
            *ppCacheEntries = new_entry;
        } else {
            (*p_last_entry).pNext = new_entry;
        }
        p_last_entry = new_entry;

        next_entry = (*next_entry).Flink;
    }

    // Release the cache
    DnsCacheUnlock!();

    ERROR_SUCCESS
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:   See COPYING in the top level directory
//  * PROJECT:     ReactOS system libraries
//  * FILE:        base/services/dnsrslvr/cache.c
//  * PURPOSE:     DNS cache functions
//  * PROGRAMMER:  Peter Hater
//  */
//
// #include "precomp.h"
//
// #define NDEBUG
// #include <debug.h>
//
// static RESOLVER_CACHE DnsCache;
// static BOOL DnsCacheInitialized = FALSE;
//
// #define DnsCacheLock!()          do { EnterCriticalSection(&DnsCache.Lock); } while (0)
// #define DnsCacheUnlock!()        do { LeaveCriticalSection(&DnsCache.Lock); } while (0)
//
// VOID
// DnsIntCacheInitialize(VOID)
// {
//     DPRINT("DnsIntCacheInitialize()\n");
//
//     /* Check if we're initialized */
//     if (DnsCacheInitialized)
//         return;
//
//     /* Initialize the cache lock and namespace list */
//     InitializeCriticalSection((LPCRITICAL_SECTION)&DnsCache.Lock);
//     InitializeListHead(&DnsCache.RecordList);
//     DnsCacheInitialized = TRUE;
// }
//
// VOID
// DnsIntCacheFree(VOID)
// {
//     DPRINT("DnsIntCacheFree()\n");
//
//     /* Check if we're initialized */
//     if (!DnsCacheInitialized)
//         return;
//
//     if (!DnsCache.RecordList.Flink)
//         return;
//
//     DnsIntCacheFlush(CACHE_FLUSH_ALL);
//
//     DeleteCriticalSection(&DnsCache.Lock);
//     DnsCacheInitialized = FALSE;
// }
//
// VOID
// DnsIntCacheRemoveEntryItem(PRESOLVER_CACHE_ENTRY CacheEntry)
// {
//     DPRINT("DnsIntCacheRemoveEntryItem(%p)\n", CacheEntry);
//
//     /* Remove the entry from the list */
//     RemoveEntryList(&CacheEntry->CacheLink);
//
//     /* Free record */
//     DnsRecordListFree(CacheEntry->Record, DnsFreeRecordList);
//
//     /* Delete us */
//     HeapFree(GetProcessHeap(), 0, CacheEntry);
// }
//
// DNS_STATUS
// DnsIntCacheFlush(
//      ULONG ulFlags)
// {
//     PLIST_ENTRY Entry, NextEntry;
//     PRESOLVER_CACHE_ENTRY CacheEntry;
//
//     DPRINT("DnsIntCacheFlush(%lu)\n", ulFlags);
//
//     /* Lock the cache */
//     DnsCacheLock!();
//
//     /* Loop every entry */
//     Entry = DnsCache.RecordList.Flink;
//     while (Entry != &DnsCache.RecordList)
//     {
//         NextEntry = Entry->Flink;
//
//         /* Get this entry */
//         CacheEntry = CONTAINING_RECORD(Entry, RESOLVER_CACHE_ENTRY, CacheLink);
//
//         /* Remove it from list */
//         if (((ulFlags & CACHE_FLUSH_HOSTS_FILE_ENTRIES) && (CacheEntry->bHostsFileEntry != FALSE)) ||
//             ((ulFlags & CACHE_FLUSH_NON_HOSTS_FILE_ENTRIES) && (CacheEntry->bHostsFileEntry == FALSE)))
//             DnsIntCacheRemoveEntryItem(CacheEntry);
//
//         /* Move to the next entry */
//         Entry = NextEntry;
//     }
//
//     /* Unlock the cache */
//     DnsCacheUnlock!();
//
//     return ERROR_SUCCESS;
// }
//
//
// DNS_STATUS
// DnsIntFlushCacheEntry(
//      LPCWSTR pszName,
//      WORD wType)
// {
//     PLIST_ENTRY Entry, NextEntry;
//     PRESOLVER_CACHE_ENTRY CacheEntry;
//
//     DPRINT("DnsIntFlushCacheEntry(%S %x)\n", pszName, wType);
//
//     /* Lock the cache */
//     DnsCacheLock!();
//
//     /* Loop every entry */
//     Entry = DnsCache.RecordList.Flink;
//     while (Entry != &DnsCache.RecordList)
//     {
//         NextEntry = Entry->Flink;
//
//         /* Get this entry */
//         CacheEntry = CONTAINING_RECORD(Entry, RESOLVER_CACHE_ENTRY, CacheLink);
//
//         /* Remove it from the list */
//         if ((_wcsicmp(CacheEntry->Record->pName, pszName) == 0) &&
//             (CacheEntry->bHostsFileEntry == FALSE))
//         {
//             if ((wType == DNS_TYPE_ANY) ||
//                 (CacheEntry->Record->wType == wType))
//             {
//                 DnsIntCacheRemoveEntryItem(CacheEntry);
//             }
//         }
//
//         /* Move to the next entry */
//         Entry = NextEntry;
//     }
//
//     /* Unlock the cache */
//     DnsCacheUnlock!();
//
//     return ERROR_SUCCESS;
// }
//
//
// DNS_STATUS
// DnsIntCacheGetEntryByName(
//     LPCWSTR Name,
//     WORD wType,
//     DWORD dwFlags,
//     PDNS_RECORDW *Record)
// {
//     DNS_STATUS Status = DNS_INFO_NO_RECORDS;
//     PRESOLVER_CACHE_ENTRY CacheEntry;
//     PLIST_ENTRY NextEntry;
//
//     DPRINT("DnsIntCacheGetEntryByName(%S %hu 0x%lx %p)\n",
//            Name, wType, dwFlags, Record);
//
//     /* Assume failure */
//     *Record = NULL;
//
//     /* Lock the cache */
//     DnsCacheLock!();
//
//     /* Match the Id with all the entries in the List */
//     NextEntry = DnsCache.RecordList.Flink;
//     while (NextEntry != &DnsCache.RecordList)
//     {
//         /* Get the Current Entry */
//         CacheEntry = CONTAINING_RECORD(NextEntry, RESOLVER_CACHE_ENTRY, CacheLink);
//
//         /* Check if this is the Catalog Entry ID we want */
//         if (_wcsicmp(CacheEntry->Record->pName, Name) == 0)
//         {
//             /* Copy the entry and return it */
//             *Record = DnsRecordSetCopyEx(CacheEntry->Record, DnsCharSetUnicode, DnsCharSetUnicode);
//             Status = ERROR_SUCCESS;
//             break;
//         }
//
//         NextEntry = NextEntry->Flink;
//     }
//
//     /* Release the cache */
//     DnsCacheUnlock!();
//
//     return Status;
// }
//
// BOOL
// DnsIntCacheRemoveEntryByName(LPCWSTR Name)
// {
//     BOOL Ret = FALSE;
//     PRESOLVER_CACHE_ENTRY CacheEntry;
//     PLIST_ENTRY NextEntry;
//
//     DPRINT("DnsIntCacheRemoveEntryByName(%S)\n", Name);
//
//     /* Lock the cache */
//     DnsCacheLock!();
//
//     /* Match the Id with all the entries in the List */
//     NextEntry = DnsCache.RecordList.Flink;
//     while (NextEntry != &DnsCache.RecordList)
//     {
//         /* Get the Current Entry */
//         CacheEntry = CONTAINING_RECORD(NextEntry, RESOLVER_CACHE_ENTRY, CacheLink);
//
//         /* Check if this is the Catalog Entry ID we want */
//         if (_wcsicmp(CacheEntry->Record->pName, Name) == 0)
//         {
//             /* Remove the entry */
//             DnsIntCacheRemoveEntryItem(CacheEntry);
//             Ret = TRUE;
//             break;
//         }
//
//         NextEntry = NextEntry->Flink;
//     }
//
//     /* Release the cache */
//     DnsCacheUnlock!();
//
//     /* Return */
//     return Ret;
// }
//
// VOID
// DnsIntCacheAddEntry(
//      PDNS_RECORDW Record,
//      BOOL bHostsFileEntry)
// {
//     PRESOLVER_CACHE_ENTRY Entry;
//
//     DPRINT("DnsIntCacheAddEntry(%p %u)\n",
//            Record, bHostsFileEntry);
//
//     DPRINT("Name: %S\n", Record->pName);
//     DPRINT("TTL: %lu\n", Record->dwTtl);
//
//     /* Lock the cache */
//     DnsCacheLock!();
//
//     /* Match the Id with all the entries in the List */
//     Entry = (PRESOLVER_CACHE_ENTRY)HeapAlloc(GetProcessHeap(), 0, sizeof(*Entry));
//     if (!Entry)
//         return;
//
//     Entry->bHostsFileEntry = bHostsFileEntry;
//     Entry->Record = DnsRecordSetCopyEx(Record, DnsCharSetUnicode, DnsCharSetUnicode);
//
//     /* Insert it to our List */
//     InsertTailList(&DnsCache.RecordList, &Entry->CacheLink);
//
//     /* Release the cache */
//     DnsCacheUnlock!();
// }
//
// DNS_STATUS
// DnsIntCacheGetEntries(
//      DNS_CACHE_ENTRY **ppCacheEntries)
// {
//     PRESOLVER_CACHE_ENTRY CacheEntry;
//     PLIST_ENTRY NextEntry;
//     PDNS_CACHE_ENTRY pLastEntry = NULL, pNewEntry;
//
//     /* Lock the cache */
//     DnsCacheLock!();
//
//     *ppCacheEntries = NULL;
//
//     NextEntry = DnsCache.RecordList.Flink;
//     while (NextEntry != &DnsCache.RecordList)
//     {
//         /* Get the Current Entry */
//         CacheEntry = CONTAINING_RECORD(NextEntry, RESOLVER_CACHE_ENTRY, CacheLink);
//
//         DPRINT("1 %S %lu\n", CacheEntry->Record->pName, CacheEntry->Record->wType);
//         if (CacheEntry->Record->pNext)
//         {
//             DPRINT("2 %S %lu\n", CacheEntry->Record->pNext->pName, CacheEntry->Record->pNext->wType);
//         }
//
//         pNewEntry = midl_user_allocate(sizeof(DNS_CACHE_ENTRY));
//         if (pNewEntry == NULL)
//         {
//             return ERROR_OUTOFMEMORY;
//         }
//
//         pNewEntry->pszName = midl_user_allocate((wcslen(CacheEntry->Record->pName) + 1) * sizeof(WCHAR));
//         if (pNewEntry->pszName == NULL)
//         {
//             return ERROR_OUTOFMEMORY;
//         }
//
//         wcscpy(pNewEntry->pszName, CacheEntry->Record->pName);
//         pNewEntry->wType1 = CacheEntry->Record->wType;
//         pNewEntry->wType2 = 0;
//         pNewEntry->wFlags = 0;
//
//         if (pLastEntry == NULL)
//             *ppCacheEntries = pNewEntry;
//         else
//             pLastEntry->pNext = pNewEntry;
//         pLastEntry = pNewEntry;
//
//         NextEntry = NextEntry->Flink;
//     }
//
//     /* Release the cache */
//     DnsCacheUnlock!();
//
//     return ERROR_SUCCESS;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
