use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn DbgPrint(Format: *const i8, ...) -> u32;
}

// ---- file-scope preamble (translated) ----
// UNIMPLEMENTED is a statement macro (DbgPrint call with __FUNCTION__), not a constant; the functions that use it inline it, so no declaration is emitted here.

#[no_mangle]
pub unsafe extern "system" fn LpkInitialize(x1: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"LpkInitialize\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn LpkTabbedTextOut(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD, x6: DWORD, x7: DWORD, x8: DWORD, x9: DWORD, x10: DWORD, x11: DWORD, x12: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"LpkTabbedTextOut\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn LpkDrawTextEx(
    x1: DWORD,
    x2: DWORD,
    x3: DWORD,
    x4: DWORD,
    x5: DWORD,
    x6: DWORD,
    x7: DWORD,
    x8: DWORD,
    x9: DWORD,
    x10: DWORD,
) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const ::core::ffi::c_char,
        b"LpkDrawTextEx\0".as_ptr() as *const ::core::ffi::c_char,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn LpkUseGDIWidthCache(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"LpkUseGDIWidthCache\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn ftsWordBreak(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"ftsWordBreak\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditCreate(x1: DWORD, x2: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditCreate\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditIchToXY(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditIchToXY\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditMouseToIch(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditMouseToIch\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditCchInWidth(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditCchInWidth\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditGetLineWidth(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditGetLineWidth\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditDrawText(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD, x6: DWORD, x7: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const core::ffi::c_char,
        b"EditDrawText\0".as_ptr() as *const core::ffi::c_char,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditHScroll(x1: DWORD, x2: DWORD, x3: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditHScroll\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditMoveSelection(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditMoveSelection\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditVerifyText(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD, x6: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditVerifyText\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditNextWord(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD, x6: DWORD, x7: DWORD) -> DWORD {
    let _ = (x1, x2, x3, x4, x5, x6, x7);
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditNextWord\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditSetMenu(x1: DWORD, x2: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditSetMenu\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditProcessMenu(x1: DWORD, x2: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditProcessMenu\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditCreateCaret(x1: DWORD, x2: DWORD, x3: DWORD, x4: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditCreateCaret\0".as_ptr() as *const i8,
    );
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn EditAdjustCaret(x1: DWORD, x2: DWORD, x3: DWORD, x5: DWORD) -> DWORD {
    DbgPrint(
        b"LPK: %s is unimplemented, please try again later.\n\0".as_ptr() as *const i8,
        b"EditAdjustCaret\0".as_ptr() as *const i8,
    );
    return 0;
}
