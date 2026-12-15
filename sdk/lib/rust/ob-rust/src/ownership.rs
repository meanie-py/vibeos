//! Bind the ownership primitives to the Object Manager's existing ABI.
//! Use the architecture-specific ntkrnl-sys wrappers, including x86 fastcall.
use kernel_safety::{ObjectReferences, TaggedPool, UnicodeParts};
use ntkrnl_sys::{
    constants::{OB_NAME_TAG, TAG_OB_TEMP_STORAGE},
    ddk::UNICODE_STRING,
    ex::{ExAllocatePoolWithTag, ExFreePoolWithTag},
    mm::{NonPagedPool, PagedPool},
    ob::{ObDereferenceObject, ObReferenceObject},
};

pub(crate) const OBJECTS: ObjectReferences = ObjectReferences {
    reference: ObReferenceObject,
    dereference: ObDereferenceObject,
};

// Only for ordinary paged name allocations. ObpFreeObjectNameBuffer also
// supports lookaside storage and cannot be paired with this allocator.
pub(crate) const NAMES: TaggedPool = TaggedPool {
    kind: PagedPool,
    tag: OB_NAME_TAG,
    allocate: ExAllocatePoolWithTag,
    free: ExFreePoolWithTag,
};

pub(crate) const OPEN_TEMP: TaggedPool = TaggedPool {
    kind: NonPagedPool,
    tag: TAG_OB_TEMP_STORAGE,
    allocate: ExAllocatePoolWithTag,
    free: ExFreePoolWithTag,
};

/// Field conversion only. A borrowed descriptor must stay read-only.
pub(crate) fn descriptor(parts: UnicodeParts) -> UNICODE_STRING {
    UNICODE_STRING {
        Buffer: parts.buffer.cast_mut(),
        Length: parts.length,
        MaximumLength: parts.maximum_length,
    }
}
