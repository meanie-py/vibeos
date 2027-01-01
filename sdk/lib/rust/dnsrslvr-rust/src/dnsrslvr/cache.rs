use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
static mut DnsCache: RESOLVER_CACHE = RESOLVER_CACHE {
    Lock: RTL_CRITICAL_SECTION {
        DebugInfo: core::ptr::null_mut(),
        LockCount: 0,
        RecursionCount: 0,
        OwningThread: core::ptr::null_mut(),
        LockSemaphore: core::ptr::null_mut(),
        SpinCount: 0,
    },
    RecordList: LIST_ENTRY {
        Flink: core::ptr::null_mut(),
        Blink: core::ptr::null_mut(),
    },
};
static mut DnsCacheInitialized: BOOL = 0i32;

/// winerror.h: the cache holds nothing about the name and type.
pub const DNS_ERROR_RECORD_DOES_NOT_EXIST: u32 = 9701;
/// How long "no such name", "no data" and a server failure are remembered. Windows 11 still had
/// the first two after 4 s and asked again after 10 s, whatever the server's SOA said (winref
/// 20261231-162201-EA114e).
const NEGATIVE_MS: u64 = 5000;
/// The longest an answer is kept, however large its TTL.
const MAX_TTL: u32 = 86400;

extern "system" {
    fn GetTickCount64() -> u64;
}

/// What is known about one name and record type. The C's RESOLVER_CACHE_ENTRY held only the
/// records and had no way to say when they expire, which type was asked for, or that there are
/// none.
#[repr(C)]
struct Entry {
    link: LIST_ENTRY,
    /// The name asked for, in memory of its own.
    name: &'static [u16],
    /// The first record's name, which is the full one if the name was found through the search
    /// list; without records `name` again. Lives as long as `records`.
    owner: &'static [u16],
    kind: u16,
    hosts: bool,
    /// ERROR_SUCCESS with records, or the error remembered without any.
    status: u32,
    added: u64,
    /// In ms from `added`; a hosts-file entry ignores it.
    life: u64,
    records: PDNS_RECORDW,
}

impl Entry {
    fn at(link: *mut LIST_ENTRY) -> *mut Entry {
        link.wrapping_byte_sub(core::mem::offset_of!(Entry, link)) as *mut Entry
    }
    fn is_about(&self, name: &[u16]) -> bool {
        names_match(self.name, name) || names_match(self.owner, name)
    }
    /// Whether this answers a query for `kind`. To Windows 11's cache ANY is one more type: the
    /// records of other types do not answer it, nor does it answer for them. A name that does not
    /// exist has no records of any type (winref 20270101-004737-Pb9BqQ).
    fn answers(&self, kind: u16) -> bool {
        self.kind == kind || self.status == DNS_ERROR_RCODE_NAME_ERROR
    }
    fn expired(&self, now: u64) -> bool {
        !self.hosts && now.saturating_sub(self.added) >= self.life
    }
}

/// Remove every entry `gone` picks. The caller holds the lock.
unsafe fn remove_where(mut gone: impl FnMut(&Entry) -> bool) -> bool {
    let head = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList);
    let mut link = (*head).Flink;
    let mut any = false;
    while link != head {
        let next = (*link).Flink;
        let entry = Entry::at(link);
        if gone(&*entry) {
            RemoveEntryList(link);
            if !(*entry).records.is_null() {
                DnsRecordListFree((*entry).records, DnsFreeRecordList);
            }
            HeapFree(GetProcessHeap(), 0, (*entry).name.as_ptr() as _);
            HeapFree(GetProcessHeap(), 0, entry as _);
            any = true;
        }
        link = next;
    }
    any
}

/// The characters of a string that ends with 0; none for a null pointer.
unsafe fn text(s: LPCWSTR) -> &'static [u16] {
    if s.is_null() {
        return &[];
    }
    core::slice::from_raw_parts(s, wcslen(s) as usize)
}

/// Remember how a query ended, in place of what was known: the records for as long as the
/// shortest of their TTLs says, an answer without any for a few seconds, and other errors not at
/// all. The names in the hosts file are loaded once and stay, and one may have several records.
pub unsafe fn remember(name: LPCWSTR, kind: u16, status: u32, records: PDNS_RECORDW, hosts: bool) {
    // A server that has no answer for ANY may still have records: some send an empty one on
    // purpose. If nothing is known about the name, Windows 11 remembers it as "no such name" all
    // the same, and for some seconds asks for no other type either. If something is known, it
    // doesn't remember the empty answer (winref 20270101-022511-99KEin, 20270101-050139-HSW4LF).
    let empty_any = kind == DNS_TYPE_ANY as u16 && status == DNS_INFO_NO_RECORDS;
    let status = if empty_any {
        DNS_ERROR_RCODE_NAME_ERROR
    } else {
        status
    };
    let life = match status {
        ERROR_SUCCESS if !records.is_null() => {
            let mut ttl = MAX_TTL;
            let mut r = records;
            while !r.is_null() {
                ttl = ttl.min((*r).dwTtl);
                r = (*r).pNext;
            }
            u64::from(ttl) * 1000
        }
        DNS_ERROR_RCODE_NAME_ERROR | DNS_INFO_NO_RECORDS | DNS_ERROR_RCODE_SERVER_FAILURE => {
            NEGATIVE_MS
        }
        _ => 0,
    };
    let name = text(name);
    if life == 0 || name.is_empty() {
        return;
    }
    let own = if status == ERROR_SUCCESS {
        DnsRecordSetCopyEx(records, DnsCharSetUnicode, DnsCharSetUnicode)
    } else {
        core::ptr::null_mut()
    };
    let size = core::mem::size_of::<Entry>() as SIZE_T;
    let entry = HeapAlloc(GetProcessHeap(), 0, size) as *mut Entry;
    let copy = HeapAlloc(GetProcessHeap(), 0, core::mem::size_of_val(name) as SIZE_T) as *mut u16;
    if entry.is_null() || copy.is_null() || (own.is_null() && status == ERROR_SUCCESS) {
        HeapFree(GetProcessHeap(), 0, entry as _);
        HeapFree(GetProcessHeap(), 0, copy as _);
        if !own.is_null() {
            DnsRecordListFree(own, DnsFreeRecordList);
        }
        return;
    }
    core::ptr::copy_nonoverlapping(name.as_ptr(), copy, name.len());
    let name: &'static [u16] = core::slice::from_raw_parts(copy, name.len());
    let now = GetTickCount64();
    core::ptr::write(
        entry,
        Entry {
            link: core::mem::zeroed(),
            name,
            owner: if own.is_null() {
                name
            } else {
                text((*own).pName)
            },
            kind,
            hosts,
            status,
            added: now,
            life,
            records: own,
        },
    );
    seh_lock::with_critsec(core::ptr::addr_of_mut!(DnsCache.Lock), || {
        remove_where(|e| {
            e.expired(now) || (!hosts && !e.hosts && e.answers(kind) && names_match(e.name, name))
        });
        let mut known = false;
        remove_where(|e| {
            known |= names_match(e.name, name);
            false
        });
        InsertTailList(
            core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList),
            core::ptr::addr_of_mut!((*entry).link),
        );
        if empty_any && known {
            remove_where(|e| core::ptr::eq(e, entry));
        }
    })
}
// winerror.h
const DNS_ERROR_RCODE_SERVER_FAILURE: u32 = 9002;
const DNS_ERROR_RCODE_NAME_ERROR: u32 = 9003;

/// Whether `owner` (the name an entry was asked for, or its first record's) is `name`.
/// dnsapi names records as Windows 11 does, without the trailing dot (winref
/// 20261205-090127-DHlmtS: `one.one.one.one` for the absolute query `one.one.one.one.`), so
/// one trailing dot on either side is not part of the name. The C compared the strings
/// whole, which was right only while dnsapi echoed the caller's string as every owner.
fn names_match(owner: &[u16], name: &[u16]) -> bool {
    fn bare(s: &[u16]) -> &[u16] {
        match s {
            [rest @ .., last] if !rest.is_empty() && *last == b'.' as u16 => rest,
            _ => s,
        }
    }
    let lower = |c: &u16| u8::try_from(*c).map_or(*c, |b| b.to_ascii_lowercase() as u16);
    bare(owner)
        .iter()
        .map(lower)
        .eq(bare(name).iter().map(lower))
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
pub unsafe extern "C" fn DnsIntCacheFlush(ulFlags: ULONG) -> DNS_STATUS {
    seh_lock::with_critsec(core::ptr::addr_of_mut!(DnsCache.Lock), || {
        remove_where(|e| {
            let flag = if e.hosts {
                CACHE_FLUSH_HOSTS_FILE_ENTRIES
            } else {
                CACHE_FLUSH_NON_HOSTS_FILE_ENTRIES
            };
            ulFlags & flag != 0
        });
    });
    ERROR_SUCCESS
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntFlushCacheEntry(pszName: LPCWSTR, wType: WORD) -> DNS_STATUS {
    let name = text(pszName);
    seh_lock::with_critsec(core::ptr::addr_of_mut!(DnsCache.Lock), || {
        remove_where(|e| {
            !e.hosts && (e.kind == wType || wType == DNS_TYPE_ANY as u16) && e.is_about(name)
        });
    });
    ERROR_SUCCESS
}
/// The answer the cache holds: ERROR_SUCCESS with a copy of the records, a remembered error, or
/// DNS_ERROR_RECORD_DOES_NOT_EXIST if it knows nothing.
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheGetEntryByName(
    Name: LPCWSTR,
    wType: u16,
    dwFlags: u32,
    Record: *mut *mut DNS_RECORDW,
) -> u32 {
    let _ = dwFlags;
    *Record = core::ptr::null_mut();
    let name = text(Name);
    seh_lock::with_critsec(core::ptr::addr_of_mut!(DnsCache.Lock), || {
        let now = GetTickCount64();
        let head = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList);
        let mut status = DNS_ERROR_RECORD_DOES_NOT_EXIST;
        let mut link = (*head).Flink;
        while link != head {
            let entry = &*Entry::at(link);
            link = (*link).Flink;
            if entry.expired(now) || !entry.is_about(name) {
                continue;
            }
            // The hosts file's entries come first. A name in it is answered from it alone: with
            // another type only, there is no data (Windows 11, winref 20261231-162201-EA114e).
            // A query for ANY does not use it.
            if !entry.hosts && status == DNS_INFO_NO_RECORDS {
                break;
            }
            if !entry.answers(wType) {
                if entry.hosts && wType != DNS_TYPE_ANY as u16 {
                    status = DNS_INFO_NO_RECORDS;
                }
                continue;
            }
            if entry.status != ERROR_SUCCESS {
                return entry.status;
            }
            let copy = DnsRecordSetCopyEx(entry.records, DnsCharSetUnicode, DnsCharSetUnicode);
            if copy.is_null() {
                return ERROR_OUTOFMEMORY;
            }
            // Windows 11 returns what is left of the TTL, also for the hosts file's names.
            let age = (now.saturating_sub(entry.added) / 1000) as u32;
            let mut r = copy;
            while !r.is_null() {
                (*r).dwTtl = (*r).dwTtl.saturating_sub(age);
                r = (*r).pNext;
            }
            *Record = copy;
            return ERROR_SUCCESS;
        }
        status
    })
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheRemoveEntryByName(Name: LPCWSTR) -> i32 {
    seh_lock::with_critsec(core::ptr::addr_of_mut!(DnsCache.Lock), || {
        remove_where(|e| e.is_about(text(Name)))
    }) as i32
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheAddEntry(Record: PDNS_RECORDW, bHostsFileEntry: BOOLEAN) {
    if Record.is_null() {
        return;
    }
    let (name, kind, hosts) = ((*Record).pName, (*Record).wType, bHostsFileEntry != 0);
    remember(name, kind, ERROR_SUCCESS, Record, hosts);
}
#[no_mangle]
pub unsafe extern "C" fn DnsIntCacheGetEntries(ppCacheEntries: *mut *mut DNS_CACHE_ENTRY) -> u32 {
    // The C returned with the lock still held when it ran out of memory.
    seh_lock::with_critsec(core::ptr::addr_of_mut!(DnsCache.Lock), || {
        *ppCacheEntries = core::ptr::null_mut();
        let now = GetTickCount64();
        let mut tail = ppCacheEntries;
        let head = core::ptr::addr_of_mut!((*core::ptr::addr_of_mut!(DnsCache)).RecordList);
        let mut link = (*head).Flink;
        while link != head {
            let entry = &*Entry::at(link);
            link = (*link).Flink;
            if entry.expired(now) {
                continue;
            }
            // Windows, too, lists the full name of one that was found through the search list.
            let name = entry.owner;
            let new_entry = midl_user_allocate(core::mem::size_of::<DNS_CACHE_ENTRY>() as SIZE_T)
                as *mut DNS_CACHE_ENTRY;
            if new_entry.is_null() {
                return ERROR_OUTOFMEMORY;
            }
            (*new_entry).pNext = core::ptr::null_mut();
            (*new_entry).pszName =
                midl_user_allocate((core::mem::size_of_val(name) + 2) as SIZE_T) as *mut u16;
            (*new_entry).wType1 = entry.kind;
            (*new_entry).wType2 = 0;
            (*new_entry).wFlags = 0;
            *tail = new_entry;
            tail = core::ptr::addr_of_mut!((*new_entry).pNext) as *mut *mut DNS_CACHE_ENTRY;
            if (*new_entry).pszName.is_null() {
                return ERROR_OUTOFMEMORY;
            }
            core::ptr::copy_nonoverlapping(name.as_ptr(), (*new_entry).pszName, name.len());
            *(*new_entry).pszName.add(name.len()) = 0;
        }
        ERROR_SUCCESS
    })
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
