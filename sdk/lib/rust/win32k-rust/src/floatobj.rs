// Shared per-arch FLOATOBJ shim for the gdi/ntgdi geometry wave (xformobj, arc,
// stockobj, …).
//
// On i386 (kernel) FLOATOBJ is a {ul1,ul2} struct (EFLOAT_S {lMant,lExp}); the
// arithmetic ops are real ENGAPI functions (APIENTRY=stdcall) from
// gdi/eng/i386/floatobj.{S,c}, while the predicate/convert helpers are
// FORCEINLINE over EFLOAT_S (gdi/eng/floatobj.h — NO exported symbol). On
// amd64/arm64 FLOATOBJ is a plain FLOAT and every op is an inline float macro
// (winddi.h / floatobj.h). FLOATL is the wire form: DWORD(u32) on i386, FLOAT
// on amd64/arm64. Both are reproduced faithfully.

use win32k_sys::win32k::*;

// ── Group A — real engine functions on i386 (stdcall) ──────────────────────
#[cfg(target_arch = "x86")]
extern "system" {
    pub fn FLOATOBJ_Add(pfo: PFLOATOBJ, pfo2: PFLOATOBJ);
    pub fn FLOATOBJ_Sub(pfo: PFLOATOBJ, pfo2: PFLOATOBJ);
    pub fn FLOATOBJ_Mul(pfo: PFLOATOBJ, pfo2: PFLOATOBJ);
    pub fn FLOATOBJ_MulLong(pfo: PFLOATOBJ, l: i32);
    pub fn FLOATOBJ_AddLong(pfo: PFLOATOBJ, l: i32);
    pub fn FLOATOBJ_DivLong(pfo: PFLOATOBJ, l: i32);
    pub fn FLOATOBJ_Div(pfo: *mut FLOATOBJ, pfo2: *mut FLOATOBJ);
    pub fn FLOATOBJ_Neg(pfo: *mut FLOATOBJ);
    pub fn FLOATOBJ_SetFloat(pf: *mut FLOATOBJ, f: FLOATL);
    pub fn FLOATOBJ_SetLong(pf: *mut FLOATOBJ, l: i32);
    pub fn FLOATOBJ_GetFloat(pf: *const FLOATOBJ) -> FLOATL;
}

// ── Group A — inline f32 ops on amd64/arm64 (FLOATOBJ == FLOAT == f32) ───────
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_Add(pf: PFLOATOBJ, pf1: PFLOATOBJ) { *pf += *pf1; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_Sub(pf: PFLOATOBJ, pf1: PFLOATOBJ) { *pf -= *pf1; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_Mul(pf: PFLOATOBJ, pf1: PFLOATOBJ) { *pf *= *pf1; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_MulLong(pf: PFLOATOBJ, l: i32) { *pf *= l as FLOATOBJ; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_AddLong(pf: PFLOATOBJ, l: i32) { *pf += l as FLOATOBJ; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_DivLong(pf: PFLOATOBJ, l: i32) { *pf /= l as FLOATOBJ; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_Div(pf: *mut FLOATOBJ, pf1: *mut FLOATOBJ) { *pf /= *pf1; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_Neg(pf: *mut FLOATOBJ) { *pf = -*pf; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_SetFloat(pf: *mut FLOATOBJ, f: FLOATL) { *pf = f; }
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_SetLong(pf: *mut FLOATOBJ, l: i32) { *pf = l as FLOATOBJ; }
// win32ss/pch.h redefines this as (*(pf)) for win32k: the float itself. winddi.h's
// (*(PULONG)(pf)) only makes sense where FLOATL is DWORD (i386 kernel); here FLOATL is FLOAT,
// and taking the bits and converting them turned 1.0 into 1065353216.0 for every
// GetWorldTransform on amd64/arm64.
#[cfg(not(target_arch = "x86"))]
#[inline(always)] pub unsafe fn FLOATOBJ_GetFloat(pf: *const FLOATOBJ) -> FLOATL { *pf }

// ── Group B — predicate/convert helpers (FORCEINLINE i386 / macro non-x86) ──
// No exported symbol on either arch, so always inline.
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_Equal0(pf: *const FLOATOBJ) -> u32 {
    (((*pf).ul1 == 0) && ((*pf).ul2 == 0)) as u32
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_Equal1(pf: *const FLOATOBJ) -> u32 {
    (((*pf).ul1 == 0x40000000) && ((*pf).ul2 == 2)) as u32
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_GetFix(pf: *const FLOATOBJ) -> i32 {
    let l_mant = (*pf).ul1 as i32;
    let l_exp = (*pf).ul2 as i32;
    let shift = 28 - l_exp;
    if shift >= 0 { l_mant >> shift } else { l_mant << (-shift) }
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_IsLong(pf: *const FLOATOBJ) -> u32 {
    let l_mant = (*pf).ul1 as i32;
    let ul_shift = (*pf).ul2;
    if ul_shift < 32 { (l_mant.wrapping_shl(ul_shift) == 0) as u32 } else { (ul_shift == 32) as u32 }
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_bConvertToLong(pf: *const FLOATOBJ, pl: *mut i32) -> i32 {
    let l_mant = (*pf).ul1 as i32;
    let l_exp = (*pf).ul2 as i32;
    if l_exp > 32 { return 0; }
    if l_exp < 2 { *pl = 0; return 1; }
    *pl = crate::math::eng_mul_div(l_mant, 1 << (l_exp - 2), 0x40000000);
    1
}
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_Set0(pf: *mut core::ffi::c_void) {
    let p = pf as *mut FLOATOBJ;
    (*p).ul1 = 0;
    (*p).ul2 = 0;
}

#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_Equal0(pf: *const FLOATOBJ) -> u32 { (*pf == 0.0) as u32 }
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_Equal1(pf: *const FLOATOBJ) -> u32 { (*pf == 1.0) as u32 }
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_GetFix(pf: *const FLOATOBJ) -> i32 {
    // To the nearest 1/16, as Windows 11 does; the C cuts the rest off.
    let fix = f64::from(*pf) * 16.0;
    (if fix < 0.0 { fix - 0.5 } else { fix + 0.5 }) as i32
}
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_IsLong(pf: *const FLOATOBJ) -> u32 { ((((*pf) as i32) as f32) == *pf) as u32 }
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_bConvertToLong(pf: *const FLOATOBJ, pl: *mut i32) -> i32 {
    // To the nearest number, a half away from zero, as the i386 one does.
    let v = f64::from(*pf);
    let rounded = if v < 0.0 { v - 0.5 } else { v + 0.5 };
    store_long(rounded as i64, v, pl) as i32
}

/// Stores `value` when it is a 32-bit number; false otherwise, also when `source` isn't a number.
#[cfg(not(target_arch = "x86"))]
unsafe fn store_long(value: i64, source: f64, pl: *mut i32) -> bool {
    match i32::try_from(value) {
        Ok(n) if !source.is_nan() => {
            *pl = n;
            true
        }
        _ => false,
    }
}

/// A coordinate in device units: Windows keeps them in 1/16 units and rounds a half up from there.
#[cfg(not(target_arch = "x86"))]
pub(crate) unsafe fn to_device_long(value: FLOATOBJ, pl: *mut i32) -> bool {
    let fix = f64::from(value) * 16.0;
    let fix = if fix < 0.0 { fix - 0.5 } else { fix + 0.5 } as i64;
    store_long(fix.saturating_add(8) >> 4, f64::from(value), pl)
}

/// A coordinate in logical units, rounded to the nearest number, a half up.
#[cfg(not(target_arch = "x86"))]
pub(crate) unsafe fn to_logical_long(value: FLOATOBJ, pl: *mut i32) -> bool {
    let v = f64::from(value) + 0.5;
    let cut = v as i64;
    store_long(
        if (cut as f64) > v {
            cut.saturating_sub(1)
        } else {
            cut
        },
        v,
        pl,
    )
}

#[cfg(target_arch = "x86")]
pub(crate) unsafe fn to_device_long(value: FLOATOBJ, pl: *mut i32) -> bool {
    FLOATOBJ_bConvertToLong(&value, pl) != 0
}

#[cfg(target_arch = "x86")]
pub(crate) unsafe fn to_logical_long(value: FLOATOBJ, pl: *mut i32) -> bool {
    FLOATOBJ_bConvertToLong(&value, pl) != 0
}
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_Set0(pf: *mut core::ffi::c_void) { *(pf as *mut f32) = 0.0; }

// ── Group C — the rest of floatobj.h / winddi.h that callers need (2026-12-10) ──
// These were reached through path_rust_shims.c's cdecl `w32r_*` wrappers until the
// shim was retired; they are ported once here instead.

/// i386: `LONG APIENTRY FLOATOBJ_GetLong(FLOATOBJ*)`, the whole of gdi/eng/i386/floatobj.c
/// (an exported engine function, win32k.spec `@ stdcall -arch=i386`). It truncates through
/// FLOATOBJ_bConvertToLong and returns 0 when that overflows.
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "system" fn FLOATOBJ_GetLong(pf: *mut FLOATOBJ) -> i32 {
    let mut val: i32 = 0;
    let _ = FLOATOBJ_bConvertToLong(pf, &mut val);
    val
}
/// winddi.h: `#define FLOATOBJ_GetLong(pf) ((LONG)*(pf))`.
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_GetLong(pf: *const FLOATOBJ) -> i32 { *pf as i32 }

/// floatobj.h `_FLOATOBJ_Equal` (i386): mantissa and exponent both equal.
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_Equal(pf1: *const FLOATOBJ, pf2: *const FLOATOBJ) -> i32 {
    ((*pf1).ul1 == (*pf2).ul1 && (*pf1).ul2 == (*pf2).ul2) as i32
}
/// winddi.h: `#define FLOATOBJ_Equal(pf, pf1) (*(pf) == *(pf1))`.
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_Equal(pf1: *const FLOATOBJ, pf2: *const FLOATOBJ) -> i32 { (*pf1 == *pf2) as i32 }

/// floatobj.h `FLOATOBJ_Set1`: i386 `{0x40000000, 2}`, else `*(fo) = 1`.
#[cfg(target_arch = "x86")]
#[inline(always)]
pub unsafe fn FLOATOBJ_Set1(pf: *mut FLOATOBJ) {
    (*pf).ul1 = 0x4000_0000;
    (*pf).ul2 = 2;
}
#[cfg(not(target_arch = "x86"))]
#[inline(always)]
pub unsafe fn FLOATOBJ_Set1(pf: *mut FLOATOBJ) { *pf = 1.0; }

// The constants gef0/1/2/16. On i386 they are data in gdi/eng/i386/floatobj.S (`_gef1` etc.);
// elsewhere floatobj.h makes them `static const FLOATOBJ`. Callers pass `&gefN` where a
// PFLOATOBJ is wanted, exactly as the C casts it, and the ops only read through it.
#[cfg(target_arch = "x86")]
extern "C" {
    pub static gef0: FLOATOBJ;
    pub static gef1: FLOATOBJ;
    pub static gef2: FLOATOBJ;
    pub static gef16: FLOATOBJ;
}
#[cfg(not(target_arch = "x86"))]
pub static gef0: FLOATOBJ = 0.0;
#[cfg(not(target_arch = "x86"))]
pub static gef1: FLOATOBJ = 1.0;
#[cfg(not(target_arch = "x86"))]
pub static gef2: FLOATOBJ = 2.0;
#[cfg(not(target_arch = "x86"))]
pub static gef16: FLOATOBJ = 16.0;
