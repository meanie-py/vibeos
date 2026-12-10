//! filobsup.c -> Rust: the file object's FsContext/FsContext2 encoding. Bodies from the
//! 2026-12-07 Haiku 5.5 buy (~/vibeos-rust-staging/ctail/cdfs/filobsup.rs), integrated by hand
//! into this crate's idiom:
//! - PAGED_CODE / ASSERT_* / NT_ASSERTMSG are the crate's token macros (free build: no code);
//!   the buy had expanded PAGED_CODE into the checked build's IRQL test and RtlAssert call.
//! - SetFlag/ClearFlag are the C MACROS on a `ULONG_PTR` lvalue, written as `|=`/`&= !`. The
//!   crate's `ddk_shims::SetFlag` takes `*mut u32`, and the buy passed it the dereferenced value.
#[allow(unused_imports)]
use crate::NT_ASSERT;
use crate::types::{
    PCCB, PFCB, PIRP_CONTEXT, TYPE_OF_OPEN, _TYPE_OF_OPEN_BeyondValidType as BeyondValidType,
    _TYPE_OF_OPEN_UnopenedFileObject as UnopenedFileObject,
};
use ntkrnl_sys::base::{PVOID, ULONG_PTR};
use ntkrnl_sys::ddk::PFILE_OBJECT;

/// filobsup.c: `#define TYPE_OF_OPEN_MASK (0x00000007)` -- the low three bits of FsContext2.
const TYPE_OF_OPEN_MASK: ULONG_PTR = 0x00000007;

#[no_mangle]
pub unsafe extern "C" fn CdSetFileObject(
    IrpContext: PIRP_CONTEXT,
    FileObject: PFILE_OBJECT,
    TypeOfOpen: TYPE_OF_OPEN,
    Fcb: PFCB,
    Ccb: PCCB,
) {
    PAGED_CODE!();
    UNREFERENCED_PARAMETER!(IrpContext);
    NT_ASSERT!(BeyondValidType <= 8);

    if TypeOfOpen == UnopenedFileObject {
        (*FileObject).FsContext2 = core::ptr::null_mut();
        (*FileObject).FsContext = core::ptr::null_mut();
        return;
    }

    NT_ASSERT!((Ccb as ULONG_PTR) & TYPE_OF_OPEN_MASK == 0);

    (*FileObject).FsContext = Fcb as PVOID;
    (*FileObject).FsContext2 = Ccb as PVOID;

    // SetFlag( (*(PULONG_PTR)&FileObject->FsContext2), TypeOfOpen );
    *(core::ptr::addr_of_mut!((*FileObject).FsContext2) as *mut ULONG_PTR) |= TypeOfOpen as ULONG_PTR;

    (*FileObject).Vpb = (*(*Fcb).Vcb).Vpb;
}

#[no_mangle]
pub unsafe extern "C" fn CdDecodeFileObject(
    IrpContext: PIRP_CONTEXT,
    FileObject: PFILE_OBJECT,
    Fcb: *mut PFCB,
    Ccb: *mut PCCB,
) -> TYPE_OF_OPEN {
    PAGED_CODE!();
    UNREFERENCED_PARAMETER!(IrpContext);

    let TypeOfOpen = (((*FileObject).FsContext2 as ULONG_PTR) & TYPE_OF_OPEN_MASK) as TYPE_OF_OPEN;

    if TypeOfOpen == UnopenedFileObject {
        *Fcb = core::ptr::null_mut();
        *Ccb = core::ptr::null_mut();
    } else {
        *Fcb = (*FileObject).FsContext as PFCB;
        *Ccb = (*FileObject).FsContext2 as PCCB;
        // ClearFlag( (*(PULONG_PTR)Ccb), TYPE_OF_OPEN_MASK );
        *(Ccb as *mut ULONG_PTR) &= !TYPE_OF_OPEN_MASK;
    }

    TypeOfOpen
}

#[no_mangle]
pub unsafe extern "C" fn CdFastDecodeFileObject(FileObject: PFILE_OBJECT, Fcb: *mut PFCB) -> TYPE_OF_OPEN {
    PAGED_CODE!();
    ASSERT_FILE_OBJECT!(FileObject);

    *Fcb = (*FileObject).FsContext as PFCB;

    (((*FileObject).FsContext2 as ULONG_PTR) & TYPE_OF_OPEN_MASK) as TYPE_OF_OPEN
}
