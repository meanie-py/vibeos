use ntkrnl_sys::token::{with_token, BelowDispatch};
use crate::types::*;
use crate::glue::*;
use ntkrnl_sys::globals::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::interlocked::*;
use ntkrnl_sys::mm::*;
use ntkrnl_sys::ddk::ExFreePool;

// Each bag borrows a live device KMUTEX. The owner keeps it resident
// through release, including recursive calls during copy and edit.
// As before, either ownership result grants one acquisition. These kernel
// mutexes require callers to return on the acquiring thread.
use crate::misc::{AllocateItem, FreeItem};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct KSIOBJECT_BAG_ENTRY {
    pub Entry: LIST_ENTRY,
    pub Item: PVOID,
    pub Free: PFNKSFREE,
    pub References: ULONG,
}
pub type PKSIOBJECT_BAG_ENTRY = *mut KSIOBJECT_BAG_ENTRY;

#[no_mangle]
pub unsafe extern "system" fn KsAllocateObjectBag(
    Device: PKSDEVICE,
    ObjectBag: *mut KSOBJECT_BAG,
) -> NTSTATUS {
    let DeviceHeader: PKSIDEVICE_HEADER;
    let Bag: PKSIOBJECT_BAG;
    let KsDevice: *mut IKsDevice;

    DeviceHeader = (Device as usize)
        .wrapping_sub(core::mem::offset_of!(KSIDEVICE_HEADER, KsDevice))
        as *mut KSIDEVICE_HEADER as PKSIDEVICE_HEADER;

    Bag = AllocateItem(NonPagedPool, core::mem::size_of::<KSIOBJECT_BAG>()) as PKSIOBJECT_BAG;
    if Bag.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    KsDevice = core::ptr::addr_of_mut!((*DeviceHeader).BasicHeader.OuterUnknown) as *mut IKsDevice;

    (*(*KsDevice).lpVtbl).InitializeObjectBag.expect("non-null function pointer")(
        KsDevice,
        Bag,
        core::ptr::null_mut(),
    )
}

#[no_mangle]
pub unsafe extern "system" fn KspFindObjectBagItem(
    ObjectList: PLIST_ENTRY,
    Item: PVOID,
) -> PKSIOBJECT_BAG_ENTRY {
    let mut Entry: PLIST_ENTRY = (*ObjectList).Flink;
    while Entry != ObjectList {
        let BagEntry: PKSIOBJECT_BAG_ENTRY = {
            let offset = core::mem::offset_of!(KSIOBJECT_BAG_ENTRY, Entry);
            (Entry as usize).wrapping_sub(offset) as *mut KSIOBJECT_BAG_ENTRY
        };
        if (*BagEntry).Item == Item {
            return BagEntry;
        }
        Entry = (*Entry).Flink;
    }
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn KsAddItemToObjectBag(
    ObjectBag: KSOBJECT_BAG,
    Item: PVOID,
    Free: PFNKSFREE,
) -> NTSTATUS {
    let Bag = ObjectBag as PKSIOBJECT_BAG;

    with_token::<BelowDispatch, _>(|token| {
        token.with_mutant((*Bag).BagMutex.cast(), |_, _| {
            let BagEntry = KspFindObjectBagItem(&raw mut (*Bag).ObjectList, Item);

            if !BagEntry.is_null() {
                InterlockedIncrement(&raw mut (*BagEntry).References as PLONG);
                return STATUS_SUCCESS;
            }

            let BagEntry = AllocateItem(
                NonPagedPool,
                core::mem::size_of::<KSIOBJECT_BAG_ENTRY>() as SIZE_T,
            ) as PKSIOBJECT_BAG_ENTRY;

            if BagEntry.is_null() {
                return STATUS_INSUFFICIENT_RESOURCES;
            }

            (*BagEntry).References = 1;
            (*BagEntry).Item = Item;
            if Free.is_some() {
                (*BagEntry).Free = Free;
            } else {
                (*BagEntry).Free = cb!(ExFreePool);
            }

            InsertTailList(&raw mut (*Bag).ObjectList, &raw mut (*BagEntry).Entry);
            STATUS_SUCCESS
        })
    })
}
#[no_mangle]
pub unsafe extern "C" fn KspGetObjectItemReferenceCount(
    DeviceHeader: PKSIDEVICE_HEADER,
    Item: PVOID,
) -> ULONG {
    let mut Entry: PLIST_ENTRY;
    let mut OtherBag: PKSIOBJECT_BAG;
    let mut OtherBagEntry: PKSIOBJECT_BAG_ENTRY;
    let mut TotalRefs: ULONG = 0;

    Entry = (*DeviceHeader).ObjectBags.Flink;
    while Entry != &mut (*DeviceHeader).ObjectBags {
        OtherBag = CONTAINING_RECORD!(Entry, KSIOBJECT_BAG, Entry);
        OtherBagEntry = KspFindObjectBagItem(&mut (*OtherBag).ObjectList, Item);
        if !OtherBagEntry.is_null() {
            TotalRefs += 1;
        }
        Entry = (*Entry).Flink;
    }

    TotalRefs
}

#[no_mangle]
pub unsafe extern "system" fn KsRemoveItemFromObjectBag(
    ObjectBag: KSOBJECT_BAG,
    Item: PVOID,
    Free: BOOLEAN,
) -> ULONG {
    let Bag = ObjectBag as PKSIOBJECT_BAG;
    with_token::<BelowDispatch, _>(|token| {
        token.with_mutant((*Bag).BagMutex.cast(), |_, _| {
            let BagEntry: PKSIOBJECT_BAG_ENTRY;
            let mut TotalRefs: ULONG;
            BagEntry = KspFindObjectBagItem(&mut (*Bag).ObjectList, Item);

            if BagEntry.is_null() {
                return 0;
            }

            TotalRefs = (*BagEntry).References;
            TotalRefs = TotalRefs.wrapping_add(KspGetObjectItemReferenceCount(
                (*Bag).DeviceHeader as PKSIDEVICE_HEADER,
                Item,
            ));

            InterlockedDecrement(&mut (*BagEntry).References as *mut ULONG as PLONG);

            if (*BagEntry).References == 0 {
                RemoveEntryList(&mut (*BagEntry).Entry);
            }

            if TotalRefs == 1 {
                if Free != 0 {
                    if let Some(free_fn) = (*BagEntry).Free {
                        free_fn((*BagEntry).Item);
                    }
                }
            }

            if (*BagEntry).References == 0 {
                FreeItem(BagEntry as PVOID);
            }
            TotalRefs
        })
    })
}

#[no_mangle]
pub unsafe extern "system" fn KsCopyObjectBagItems(
    ObjectBagDestination: KSOBJECT_BAG,
    ObjectBagSource: KSOBJECT_BAG,
) -> NTSTATUS {
    let ObjectBagSrc = ObjectBagSource as PKSIOBJECT_BAG;
    let ObjectBagDest = ObjectBagDestination as PKSIOBJECT_BAG;

    // The source remains held across any destination acquisition. If
    // both bags use the same mutex only one outer hold is required.
    with_token::<BelowDispatch, _>(|token| {
        let source = (*ObjectBagSrc).BagMutex;
        token.with_mutant(source.cast(), |next, _| {
            let destination = (*ObjectBagDest).BagMutex;
            if source == destination {
                copy_locked_bag(ObjectBagSrc, ObjectBagDestination)
            } else {
                next.with_mutant(destination.cast(), |_, _| {
                    copy_locked_bag(ObjectBagSrc, ObjectBagDestination)
                })
            }
        })
    })
}

/// # Safety
/// The caller holds both live bag mutexes (possibly the same mutex).
/// KsAddItemToObjectBag acquires the destination recursively.
unsafe fn copy_locked_bag(
    ObjectBagSrc: PKSIOBJECT_BAG,
    ObjectBagDestination: KSOBJECT_BAG,
) -> NTSTATUS {
    let mut Entry = (*ObjectBagSrc).ObjectList.Flink;
    let mut Status = STATUS_SUCCESS;

    while Entry != &raw mut (*ObjectBagSrc).ObjectList {
        let BagEntry = (Entry as usize)
            .wrapping_sub(core::mem::offset_of!(KSIOBJECT_BAG_ENTRY, Entry))
            as PKSIOBJECT_BAG_ENTRY;

        Status = KsAddItemToObjectBag(ObjectBagDestination, (*BagEntry).Item, (*BagEntry).Free);

        if !NT_SUCCESS(Status) {
            break;
        }

        Entry = (*Entry).Flink;
    }
    Status
}

#[no_mangle]
pub unsafe extern "system" fn KsFreeObjectBag(
    ObjectBag: KSOBJECT_BAG,
) {
    let Bag = ObjectBag as PKSIOBJECT_BAG;
    // Unlink under the device mutex. Release before freeing the bag itself.
    with_token::<BelowDispatch, _>(|token| {
        token.with_mutant((*Bag).BagMutex.cast(), |_, _| {
            let mut Entry: PLIST_ENTRY;
            let mut BagEntry: PKSIOBJECT_BAG_ENTRY;
            let mut TotalRefs: ULONG;
            while !IsListEmpty(&mut (*Bag).ObjectList) {
                Entry = RemoveHeadList(&mut (*Bag).ObjectList);
                BagEntry = (Entry as usize)
                    .wrapping_sub(core::mem::offset_of!(KSIOBJECT_BAG_ENTRY, Entry))
                    as *mut KSIOBJECT_BAG_ENTRY;

                TotalRefs = KspGetObjectItemReferenceCount(
                    (*Bag).DeviceHeader as PKSIDEVICE_HEADER,
                    &raw mut (*BagEntry).Item as PVOID,
                );

                if TotalRefs == 0 {
                    let free_fn = (*BagEntry).Free;
                    free_fn.expect("non-null function pointer")((*BagEntry).Item);
                }

                FreeItem(BagEntry as PVOID);
            }

            RemoveEntryList(&mut (*Bag).Entry);
        })
    });
    FreeItem(Bag as PVOID);
}

#[no_mangle]
pub unsafe extern "system" fn _KsEdit(
    ObjectBag: KSOBJECT_BAG,
    PointerToPointerToItem: *mut PVOID,
    NewSize: ULONG,
    OldSize: ULONG,
    Tag: ULONG,
) -> NTSTATUS {
    let Bag = ObjectBag as PKSIOBJECT_BAG;
    with_token::<BelowDispatch, _>(|token| {
        token.with_mutant((*Bag).BagMutex.cast(), |_, _| {
            let mut BagEntry: PKSIOBJECT_BAG_ENTRY;
            let mut Item: PVOID;
            let mut Status: NTSTATUS;
            if !(*PointerToPointerToItem).is_null() {
                BagEntry = KspFindObjectBagItem(&mut (*Bag).ObjectList, *PointerToPointerToItem);
            } else {
                BagEntry = core::ptr::null_mut();
            }

            if BagEntry.is_null() || NewSize > OldSize {
                Item = AllocateItem(NonPagedPool, NewSize as usize);
                if Item.is_null() {
                    return STATUS_INSUFFICIENT_RESOURCES;
                }

                Status = KsAddItemToObjectBag(Bag as KSOBJECT_BAG, Item, None);
                if !NT_SUCCESS(Status) {
                    FreeItem(Item);
                    return Status;
                }

                if !(*PointerToPointerToItem).is_null() {
                    if OldSize >= NewSize {
                        core::ptr::copy(
                            *PointerToPointerToItem as *const u8,
                            Item as *mut u8,
                            NewSize as usize,
                        );
                    } else {
                        core::ptr::copy(
                            *PointerToPointerToItem as *const u8,
                            Item as *mut u8,
                            OldSize as usize,
                        );
                    }
                }

                if !BagEntry.is_null() {
                    KsRemoveItemFromObjectBag(ObjectBag, (*BagEntry).Item, TRUE);
                }

                *PointerToPointerToItem = Item;
            }
            STATUS_SUCCESS
        })
    })
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS Kernel Streaming
//  * FILE:            drivers/ksfilter/ks/bag.c
//  * PURPOSE:         KS Object Bag functions
//  * PROGRAMMER:      Johannes Anderwald
//  */
//
// #include "precomp.h"
//
// #define NDEBUG
// #include <debug.h>
//
// typedef struct
// {
//     LIST_ENTRY Entry;
//     PVOID Item;
//     PFNKSFREE Free;
//     ULONG References;
// }KSIOBJECT_BAG_ENTRY, *PKSIOBJECT_BAG_ENTRY;
//
//
// /*
//     @implemented
// */
// KSDDKAPI
// NTSTATUS
// NTAPI
// KsAllocateObjectBag(
//     IN PKSDEVICE Device,
//     OUT KSOBJECT_BAG* ObjectBag)
// {
//     PKSIDEVICE_HEADER DeviceHeader;
//     PKSIOBJECT_BAG Bag;
//     IKsDevice *KsDevice;
//
//     /* get real device header */
//     DeviceHeader = (PKSIDEVICE_HEADER)CONTAINING_RECORD!(Device, KSIDEVICE_HEADER, KsDevice);
//
//     /* allocate a object bag ctx */
//     Bag = AllocateItem(NonPagedPool, sizeof(KSIOBJECT_BAG));
//     if (!Bag)
//         return STATUS_INSUFFICIENT_RESOURCES;
//
//     /* get device interface */
//     KsDevice = (IKsDevice*)&DeviceHeader->BasicHeader.OuterUnknown;
//
//     /* initialize object bag */
//     return KsDevice->lpVtbl->InitializeObjectBag(KsDevice, Bag, NULL);
// }
//
// PKSIOBJECT_BAG_ENTRY
// KspFindObjectBagItem(
//     IN PLIST_ENTRY ObjectList,
//     IN PVOID Item)
// {
//     PLIST_ENTRY Entry;
//     PKSIOBJECT_BAG_ENTRY BagEntry;
//
//     /* point to first item */
//     Entry = ObjectList->Flink;
//     /* first scan the list if the item is already inserted */
//     while(Entry != ObjectList)
//     {
//         /* get bag entry */
//         BagEntry = (PKSIOBJECT_BAG_ENTRY)CONTAINING_RECORD!(Entry, KSIOBJECT_BAG_ENTRY, Entry);
//
//         if (BagEntry->Item == Item)
//         {
//             /* found entry */
//             return BagEntry;
//         }
//         /* move to next entry */
//         Entry = Entry->Flink;
//     }
//     /* item not in this object bag */
//     return NULL;
// }
//
//
// /*
//     @implemented
// */
// NTSTATUS
// NTAPI
// KsAddItemToObjectBag(
//     IN KSOBJECT_BAG  ObjectBag,
//     IN PVOID  Item,
//     IN PFNKSFREE  Free  OPTIONAL)
// {
//     PKSIOBJECT_BAG Bag;
//     PKSIOBJECT_BAG_ENTRY BagEntry;
//
//     DPRINT("KsAddItemToObjectBag\n");
//
//     /* get real object bag */
//     Bag = (PKSIOBJECT_BAG)ObjectBag;
//
//     /* acquire bag mutex */
//     KeWaitForSingleObject(Bag->BagMutex, Executive, KernelMode, FALSE, NULL);
//
//     /* is the item already present in this object bag */
//     BagEntry = KspFindObjectBagItem(&Bag->ObjectList, Item);
//
//     if (BagEntry)
//     {
//         /* is is, update reference count */
//         InterlockedIncrement((PLONG)&BagEntry->References);
//         /* release mutex */
//         KeReleaseMutex(Bag->BagMutex, FALSE);
//         /* return result */
//         return STATUS_SUCCESS;
//     }
//
//     /* item is new, allocate entry */
//     BagEntry = AllocateItem(NonPagedPool, sizeof(KSIOBJECT_BAG_ENTRY));
//     if (!BagEntry)
//     {
//         /* no memory */
//         KeReleaseMutex(Bag->BagMutex, FALSE);
//         /* return result */
//         return STATUS_INSUFFICIENT_RESOURCES;
//     }
//
//     /* initialize bag entry */
//     BagEntry->References = 1;
//     BagEntry->Item = Item;
//     if (Free)
//         BagEntry->Free = Free;
//     else
//         BagEntry->Free = ExFreePool;
//
//     /* insert item */
//     InsertTailList(&Bag->ObjectList, &BagEntry->Entry);
//
//     /* release mutex */
//     KeReleaseMutex(Bag->BagMutex, FALSE);
//
//     /* done */
//     return STATUS_SUCCESS;
// }
//
// ULONG
// KspGetObjectItemReferenceCount(
//     IN PKSIDEVICE_HEADER DeviceHeader,
//     IN PVOID Item)
// {
//     PLIST_ENTRY Entry;
//     PKSIOBJECT_BAG OtherBag;
//     PKSIOBJECT_BAG_ENTRY OtherBagEntry;
//     ULONG TotalRefs = 0;
//
//     /* scan all object bags and see if item is present there */
//     Entry = DeviceHeader->ObjectBags.Flink;
//     while(Entry != &DeviceHeader->ObjectBags)
//     {
//         /* get other bag */
//         OtherBag = (PKSIOBJECT_BAG)CONTAINING_RECORD!(Entry, KSIOBJECT_BAG, Entry);
//
//         /* is the item present there */
//         OtherBagEntry = KspFindObjectBagItem(&OtherBag->ObjectList, Item);
//
//         if (OtherBagEntry)
//             TotalRefs++;
//
//         /* move to next item */
//         Entry = Entry->Flink;
//     }
//
//     return TotalRefs;
// }
//
// /*
//     @implemented
// */
// KSDDKAPI
// ULONG
// NTAPI
// KsRemoveItemFromObjectBag(
//     IN KSOBJECT_BAG ObjectBag,
//     IN PVOID Item,
//     IN BOOLEAN Free)
// {
//     PKSIOBJECT_BAG Bag;
//     PKSIOBJECT_BAG_ENTRY BagEntry;
//     ULONG TotalRefs;
//
//     /* get real object bag */
//     Bag = (PKSIOBJECT_BAG)ObjectBag;
//
//     /* acquire bag mutex */
//     KeWaitForSingleObject(Bag->BagMutex, Executive, KernelMode, FALSE, NULL);
//
//     /* is the item already present in this object bag */
//     BagEntry = KspFindObjectBagItem(&Bag->ObjectList, Item);
//
//     if (!BagEntry)
//     {
//         /* item was not in this object bag */
//         KeReleaseMutex(Bag->BagMutex, FALSE);
//         return 0;
//     }
//
//     /* set current refs count */
//     TotalRefs = BagEntry->References;
//
//     /* get total refs count */
//     TotalRefs += KspGetObjectItemReferenceCount((PKSIDEVICE_HEADER)Bag->DeviceHeader, Item);
//
//     /* decrease reference count */
//     InterlockedDecrement((PLONG)&BagEntry->References);
//
//     if (BagEntry->References == 0)
//     {
//         /* remove the entry */
//         RemoveEntryList(&BagEntry->Entry);
//     }
//
//     if (TotalRefs == 1)
//     {
//         /* does the caller want to free the item */
//         if (Free)
//         {
//             /* free the item */
//             BagEntry->Free(BagEntry->Item);
//         }
//     }
//     if (BagEntry->References == 0)
//     {
//         /* free bag item entry */
//         FreeItem(BagEntry);
//     }
//
//     /* release mutex */
//     KeReleaseMutex(Bag->BagMutex, FALSE);
//
//
//     return TotalRefs;
// }
//
// /*
//     @implemented
// */
// KSDDKAPI
// NTSTATUS
// NTAPI
// KsCopyObjectBagItems(
//     IN KSOBJECT_BAG ObjectBagDestination,
//     IN KSOBJECT_BAG ObjectBagSource)
// {
//     PKSIOBJECT_BAG ObjectBagDest, ObjectBagSrc;
//     PLIST_ENTRY Entry;
//     PKSIOBJECT_BAG_ENTRY BagEntry;
//     NTSTATUS Status = STATUS_SUCCESS;
//
//     /* get object bag src */
//     ObjectBagSrc = (PKSIOBJECT_BAG)ObjectBagSource;
//
//     /* get object bag dst */
//     ObjectBagDest = (PKSIOBJECT_BAG)ObjectBagDestination;
//
//     /* acquire source mutex */
//     KeWaitForSingleObject(ObjectBagSrc->BagMutex, Executive, KernelMode, FALSE, NULL);
//
//     if (ObjectBagSrc->BagMutex != ObjectBagDest->BagMutex)
//     {
//         /* acquire destination mutex */
//         KeWaitForSingleObject(ObjectBagDest->BagMutex, Executive, KernelMode, FALSE, NULL);
//     }
//
//     /* point to first item */
//     Entry = ObjectBagSrc->ObjectList.Flink;
//     /* first scan the list if the item is already inserted */
//     while(Entry != &ObjectBagSrc->ObjectList)
//     {
//         /* get bag entry */
//         BagEntry = (PKSIOBJECT_BAG_ENTRY)CONTAINING_RECORD!(Entry, KSIOBJECT_BAG_ENTRY, Entry);
//
//         /* add the item */
//         Status = KsAddItemToObjectBag(ObjectBagDestination, BagEntry->Item, BagEntry->Free);
//
//         /* check for success */
//         if (!NT_SUCCESS(Status))
//             break;
//
//         /* move to next entry */
//         Entry = Entry->Flink;
//     }
//
//     if (ObjectBagSrc->BagMutex != ObjectBagDest->BagMutex)
//     {
//         /* release destination mutex */
//         KeReleaseMutex(ObjectBagDest->BagMutex, FALSE);
//     }
//
//     /* release source mutex */
//      KeReleaseMutex(ObjectBagSrc->BagMutex, FALSE);
//
//     return Status;
// }
//
// /*
//     @implemented
// */
// KSDDKAPI
// VOID
// NTAPI
// KsFreeObjectBag(
//     IN KSOBJECT_BAG ObjectBag)
// {
//     PLIST_ENTRY Entry;
//     PKSIOBJECT_BAG Bag;
//     PKSIOBJECT_BAG_ENTRY BagEntry;
//     ULONG TotalRefs;
//
//     /* get real object bag */
//     Bag = (PKSIOBJECT_BAG)ObjectBag;
//
//     /* acquire bag mutex */
//     KeWaitForSingleObject(Bag->BagMutex, Executive, KernelMode, FALSE, NULL);
//
//     while(!IsListEmpty(&Bag->ObjectList))
//     {
//         /* get an bag entry */
//         Entry = RemoveHeadList(&Bag->ObjectList);
//         /* access bag entry item */
//         BagEntry = (PKSIOBJECT_BAG_ENTRY)CONTAINING_RECORD!(Entry, KSIOBJECT_BAG, Entry);
//
//         /* check if the item is present in some other bag */
//         TotalRefs = KspGetObjectItemReferenceCount((PKSIDEVICE_HEADER)Bag->DeviceHeader, &BagEntry->Item);
//
//         if (TotalRefs == 0)
//         {
//             /* item is ready to be freed */
//             BagEntry->Free(BagEntry->Item);
//         }
//
//         /* free bag entry item */
//         FreeItem(BagEntry);
//     }
//
//     /* remove bag entry from device object list */
//     RemoveEntryList(&Bag->Entry);
//
//     /* release bag mutex */
//     KeReleaseMutex(Bag->BagMutex, FALSE);
//
//     /* now free object bag */
//     FreeItem(Bag);
// }
//
// /*
//     @implemented
// */
// KSDDKAPI
// NTSTATUS
// NTAPI
// _KsEdit(
//     IN KSOBJECT_BAG ObjectBag,
//     IN OUT PVOID* PointerToPointerToItem,
//     IN ULONG NewSize,
//     IN ULONG OldSize,
//     IN ULONG Tag)
// {
//     PKSIOBJECT_BAG Bag;
//     PKSIOBJECT_BAG_ENTRY BagEntry;
//     PVOID Item;
//     NTSTATUS Status;
//
//     DPRINT("_KsEdit\n");
//
//     /* get real object bag */
//     Bag = (PKSIOBJECT_BAG)ObjectBag;
//
//     /* acquire bag mutex */
//     KeWaitForSingleObject(Bag->BagMutex, Executive, KernelMode, FALSE, NULL);
//
//
//     if (*PointerToPointerToItem)
//     {
//         /* search object bag for this entry */
//         BagEntry = KspFindObjectBagItem(&Bag->ObjectList, *PointerToPointerToItem);
//     }
//     else
//     {
//         /* pointer to null, allocate new entry */
//         BagEntry = NULL;
//     }
//
//     if (!BagEntry || NewSize > OldSize)
//     {
//         /* entry does not exist or new entry must be allocated */
//         Item = AllocateItem(NonPagedPool, NewSize);
//
//         if (!Item)
//         {
//             /* not enough resources */
//             KeReleaseMutex(Bag->BagMutex, FALSE);
//             return STATUS_INSUFFICIENT_RESOURCES;
//         }
//
//         /* now add the item to the object bag */
//         Status = KsAddItemToObjectBag((KSOBJECT_BAG)Bag, Item, NULL);
//         /* check for success */
//         if (!NT_SUCCESS(Status))
//         {
//             /* failed to add item */
//             FreeItem(Item);
//             KeReleaseMutex(Bag->BagMutex, FALSE);
//             return Status;
//         }
//
//         if (*PointerToPointerToItem)
//         {
//             /* object exists */
//             if (OldSize >= NewSize)
//             {
//                 /* copy old contents */
//                 RtlMoveMemory(Item, *PointerToPointerToItem, NewSize);
//             }
//             else
//             {
//                 /* copy new contents */
//                 RtlMoveMemory(Item, *PointerToPointerToItem, OldSize);
//             }
//         }
//
//         if (BagEntry)
//         {
//             /* remove old entry */
//             KsRemoveItemFromObjectBag(ObjectBag, BagEntry->Item, TRUE);
//         }
//
//         /* store item */
//        *PointerToPointerToItem = Item;
//     }
//
//     /* release bag mutex */
//     KeReleaseMutex(Bag->BagMutex, FALSE);
//
//     return STATUS_SUCCESS;
// }
//
//
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
