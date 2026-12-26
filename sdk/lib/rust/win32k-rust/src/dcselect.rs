//! What a DC holds: its surface, brushes and palette (`DC_vSelect*` in dc.h).
//!
//! A bitmap belongs to one DC at a time, named in the surface's `hdc`. It stays with that DC as
//! long as the DC itself or one of its saved states holds it. A saved state is a DC of its own,
//! with its own handle, and never owns a bitmap.
//!
//! A palette counts the DCs and saved states that hold it, in `PalObj.ulReserved`; it can't be
//! deleted while there are any.
use crate::gdiobj::{same_gdi_handle, DC_LockDc, DC_UnlockDc};
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use core::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
use win32k_sys::win32k::*;

/// Puts `new` in `slot` with a reference of its own and gives back the reference of what was there.
unsafe fn replace<T>(slot: &mut *mut T, new: *mut T) {
    if !new.is_null() {
        GDIOBJ_vReferenceObjectByPointer(new as POBJ);
    }
    let old = core::mem::replace(slot, new);
    if !old.is_null() {
        GDIOBJ_vDereferenceObject(old as POBJ);
    }
}

pub(crate) unsafe fn DC_vSelectFillBrush(pdc: PDC, pbrFill: PBRUSH) {
    replace(&mut (*pdc).dclevel.pbrFill, pbrFill);
}

pub(crate) unsafe fn DC_vSelectLineBrush(pdc: PDC, pbrLine: PBRUSH) {
    replace(&mut (*pdc).dclevel.pbrLine, pbrLine);
}

pub(crate) unsafe fn DC_vSelectColorSpace(pdc: PDC, pcs: PCOLORSPACE) {
    replace(&mut (*pdc).dclevel.pColorSpace, pcs as _);
}

pub(crate) unsafe fn DC_vSelectSurface(pdc: PDC, psurfNew: PSURFACE) {
    let psurfOld = (*pdc).dclevel.pSurface;
    if !psurfOld.is_null() {
        GDIOBJ_vReferenceObjectByPointer(psurfOld as POBJ);
    }
    replace(&mut (*pdc).dclevel.pSurface, psurfNew);
    if !psurfOld.is_null() {
        release_bitmap(pdc, psurfOld);
        GDIOBJ_vDereferenceObject(psurfOld as POBJ);
    }
}

/// Makes `pdc` the owner of the bitmap; false when it belongs to another DC.
pub(crate) unsafe fn claim_bitmap(pdc: PDC, psurf: PSURFACE) -> bool {
    let hdc = (*pdc).BaseObject.hHmgr as *mut c_void;
    let owner = AtomicPtr::from_ptr(addr_of_mut!((*psurf).hdc) as *mut *mut c_void);
    match owner.compare_exchange(null_mut(), hdc, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => true,
        Err(other) => same_gdi_handle(other, hdc),
    }
}

/// Ends the DC's ownership of a bitmap that neither it nor its saved states hold any more.
pub(crate) unsafe fn release_bitmap(pdc: PDC, psurf: PSURFACE) {
    if same_gdi_handle((*psurf).hdc, (*pdc).BaseObject.hHmgr)
        && (*pdc).dclevel.pSurface != psurf
        && !saved_state_holds(pdc, psurf)
    {
        (*psurf).hdc = null_mut();
    }
}

unsafe fn saved_state_holds(pdc: PDC, psurf: PSURFACE) -> bool {
    let mut hdcSave = (*pdc).dclevel.hdcSave;
    while !hdcSave.is_null() {
        let pdcSave = DC_LockDc(hdcSave as HDC);
        if pdcSave.is_null() {
            break;
        }
        let holds = (*pdcSave).dclevel.pSurface == psurf;
        hdcSave = (*pdcSave).dclevel.hdcSave;
        DC_UnlockDc(pdcSave);
        if holds {
            return true;
        }
    }
    false
}

pub(crate) unsafe fn DC_vSelectPalette(pdc: PDC, ppal: PPALETTE) {
    let ppalOld = (*pdc).dclevel.ppal;
    if !ppal.is_null() {
        select_count(ppal).fetch_add(1, Ordering::Relaxed);
    }
    if !ppalOld.is_null() {
        select_count(ppalOld).fetch_sub(1, Ordering::Relaxed);
    }
    replace(&mut (*pdc).dclevel.ppal, ppal);
}

/// Whether a DC or a saved state holds the palette.
pub(crate) unsafe fn palette_is_selected(ppal: PPALETTE) -> bool {
    select_count(ppal).load(Ordering::Relaxed) != 0
}

unsafe fn select_count<'a>(ppal: PPALETTE) -> &'a AtomicU32 {
    AtomicU32::from_ptr(addr_of_mut!((*ppal).PalObj.ulReserved))
}
