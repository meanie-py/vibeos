use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "C" fn AllocateItem(
    PoolType: POOL_TYPE,
    NumberOfBytes: SIZE_T,
    Tag: ULONG,
) -> PVOID {
    ExAllocatePoolZero(PoolType, NumberOfBytes, Tag)
}

#[no_mangle]
pub unsafe extern "C" fn FreeItem(Item: PVOID, Tag: ULONG) {
    ExFreePoolWithTag(Item, Tag);
}
