use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub word: *const WCHAR,
    pub token: ::core::ffi::c_int,
}

static mut andW: [WCHAR; 4] = [
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut byrefW: [WCHAR; 6] = [
    'b' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut byvalW: [WCHAR; 6] = [
    'b' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut callW: [WCHAR; 5] = [
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut caseW: [WCHAR; 5] = [
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut classW: [WCHAR; 6] = [
    'c' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut constW: [WCHAR; 6] = [
    'c' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut defaultW: [WCHAR; 8] = [
    'd' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut dimW: [WCHAR; 4] = [
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut doW: [WCHAR; 3] = [
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut eachW: [WCHAR; 5] = [
    'e' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut elseW: [WCHAR; 5] = [
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut elseifW: [WCHAR; 7] = [
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut emptyW: [WCHAR; 6] = [
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut endW: [WCHAR; 4] = [
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut eqvW: [WCHAR; 4] = [
    'e' as i32 as WCHAR,
    'q' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut errorW: [WCHAR; 6] = [
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut exitW: [WCHAR; 5] = [
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut explicitW: [WCHAR; 9] = [
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut falseW: [WCHAR; 6] = [
    'f' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut forW: [WCHAR; 4] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut functionW: [WCHAR; 9] = [
    'f' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut getW: [WCHAR; 4] = [
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut gotoW: [WCHAR; 5] = [
    'g' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut ifW: [WCHAR; 3] = [
    'i' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut impW: [WCHAR; 4] = [
    'i' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut inW: [WCHAR; 3] = [
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut isW: [WCHAR; 3] = [
    'i' as i32 as WCHAR,
    's' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut letW: [WCHAR; 4] = [
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut loopW: [WCHAR; 5] = [
    'l' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut meW: [WCHAR; 3] = [
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut modW: [WCHAR; 4] = [
    'm' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut newW: [WCHAR; 4] = [
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut nextW: [WCHAR; 5] = [
    'n' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'x' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut notW: [WCHAR; 4] = [
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut nothingW: [WCHAR; 8] = [
    'n' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut nullW: [WCHAR; 5] = [
    'n' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut onW: [WCHAR; 3] = [
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut optionW: [WCHAR; 7] = [
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut orW: [WCHAR; 3] = [
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut privateW: [WCHAR; 8] = [
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'v' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut propertyW: [WCHAR; 9] = [
    'p' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut publicW: [WCHAR; 7] = [
    'p' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut remW: [WCHAR; 4] = [
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut resumeW: [WCHAR; 7] = [
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut selectW: [WCHAR; 7] = [
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut setW: [WCHAR; 4] = [
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut stepW: [WCHAR; 5] = [
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut stopW: [WCHAR; 5] = [
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut subW: [WCHAR; 4] = [
    's' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut thenW: [WCHAR; 5] = [
    't' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut toW: [WCHAR; 3] = [
    't' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut trueW: [WCHAR; 5] = [
    't' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut untilW: [WCHAR; 6] = [
    'u' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut wendW: [WCHAR; 5] = [
    'w' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut whileW: [WCHAR; 6] = [
    'w' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut xorW: [WCHAR; 4] = [
    'x' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut keywords: [C2RustUnnamed_16; 57] = unsafe {
    [
        C2RustUnnamed_16 {
            word: &raw const andW as *const WCHAR,
            token: tAND as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const byrefW as *const WCHAR,
            token: tBYREF as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const byvalW as *const WCHAR,
            token: tBYVAL as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const callW as *const WCHAR,
            token: tCALL as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const caseW as *const WCHAR,
            token: tCASE as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const classW as *const WCHAR,
            token: tCLASS as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const constW as *const WCHAR,
            token: tCONST as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const defaultW as *const WCHAR,
            token: tDEFAULT as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const dimW as *const WCHAR,
            token: tDIM as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const doW as *const WCHAR,
            token: tDO as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const eachW as *const WCHAR,
            token: tEACH as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const elseW as *const WCHAR,
            token: tELSE as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const elseifW as *const WCHAR,
            token: tELSEIF as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const emptyW as *const WCHAR,
            token: tEMPTY as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const endW as *const WCHAR,
            token: tEND as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const eqvW as *const WCHAR,
            token: tEQV as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const errorW as *const WCHAR,
            token: tERROR as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const exitW as *const WCHAR,
            token: tEXIT as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const explicitW as *const WCHAR,
            token: tEXPLICIT as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const falseW as *const WCHAR,
            token: tFALSE as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const forW as *const WCHAR,
            token: tFOR as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const functionW as *const WCHAR,
            token: tFUNCTION as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const getW as *const WCHAR,
            token: tGET as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const gotoW as *const WCHAR,
            token: tGOTO as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const ifW as *const WCHAR,
            token: tIF as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const impW as *const WCHAR,
            token: tIMP as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const inW as *const WCHAR,
            token: tIN as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const isW as *const WCHAR,
            token: tIS as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const letW as *const WCHAR,
            token: tLET as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const loopW as *const WCHAR,
            token: tLOOP as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const meW as *const WCHAR,
            token: tME as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const modW as *const WCHAR,
            token: tMOD as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const newW as *const WCHAR,
            token: tNEW as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const nextW as *const WCHAR,
            token: tNEXT as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const notW as *const WCHAR,
            token: tNOT as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const nothingW as *const WCHAR,
            token: tNOTHING as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const nullW as *const WCHAR,
            token: tNULL as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const onW as *const WCHAR,
            token: tON as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const optionW as *const WCHAR,
            token: tOPTION as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const orW as *const WCHAR,
            token: tOR as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const privateW as *const WCHAR,
            token: tPRIVATE as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const propertyW as *const WCHAR,
            token: tPROPERTY as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const publicW as *const WCHAR,
            token: tPUBLIC as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const remW as *const WCHAR,
            token: tREM as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const resumeW as *const WCHAR,
            token: tRESUME as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const selectW as *const WCHAR,
            token: tSELECT as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const setW as *const WCHAR,
            token: tSET as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const stepW as *const WCHAR,
            token: tSTEP as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const stopW as *const WCHAR,
            token: tSTOP as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const subW as *const WCHAR,
            token: tSUB as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const thenW as *const WCHAR,
            token: tTHEN as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const toW as *const WCHAR,
            token: tTO as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const trueW as *const WCHAR,
            token: tTRUE as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const untilW as *const WCHAR,
            token: tUNTIL as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const wendW as *const WCHAR,
            token: tWEND as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const whileW as *const WCHAR,
            token: tWHILE as ::core::ffi::c_int,
        },
        C2RustUnnamed_16 {
            word: &raw const xorW as *const WCHAR,
            token: tXOR as ::core::ffi::c_int,
        },
    ]
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct keyword_t {
    pub word: *const WCHAR,
    pub token: i32,
}

unsafe impl Sync for keyword_t {}

// WINE_DEFAULT_DEBUG_CHANNEL(vbscript): debug channel is provided by the ERR!/WARN!/DPRINT1! macros in the crate.

unsafe extern "C" fn is_identifier_char(mut c: WCHAR) -> BOOL {
    return (iswalnum(c as _) != 0 || c == '_' as u16) as i32;
}

unsafe extern "C" fn check_keyword(
    mut ctx: *mut parser_ctx_t,
    mut word: *const WCHAR,
    mut lval: *mut *const WCHAR,
) -> ::core::ffi::c_int {
    let mut p1: *const WCHAR = (*ctx).ptr;
    let mut p2: *const WCHAR = word;
    let mut c: WCHAR = 0;
    while p1 < (*ctx).end && *p2 as ::core::ffi::c_int != 0 {
        c = towlower(*p1) as WCHAR;
        if c as ::core::ffi::c_int != *p2 as ::core::ffi::c_int {
            return c as ::core::ffi::c_int - *p2 as ::core::ffi::c_int;
        }
        p1 = p1.offset(1);
        p2 = p2.offset(1);
    }
    if *p2 as ::core::ffi::c_int != 0
        || (p1 < (*ctx).end && is_identifier_char(*p1) != 0)
    {
        return 1;
    }
    (*ctx).ptr = p1;
    *lval = word;
    return 0;
}

unsafe extern "C" fn check_keywords(ctx: *mut parser_ctx_t, lval: *mut *const WCHAR) -> i32 {
    let mut min: i32 = 0;
    let mut max: i32 = (ARRAY_SIZE!(keywords) as i32) - 1;
    let mut r: i32;
    let mut i: i32;

    while min <= max {
        i = (min + max) / 2;

        r = check_keyword(ctx, keywords[i as usize].word, lval);
        if r == 0 {
            return keywords[i as usize].token;
        }

        if r > 0 {
            min = i + 1;
        } else {
            max = i - 1;
        }
    }

    return 0;
}

unsafe extern "C" fn parse_identifier(ctx: *mut parser_ctx_t, ret: *mut *const WCHAR) -> ::core::ffi::c_int {
    let mut ptr: *const WCHAR = (*ctx).ptr;
    (*ctx).ptr = (*ctx).ptr.add(1);
    let mut str: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0;
    while (*ctx).ptr < (*ctx).end && is_identifier_char(*(*ctx).ptr) != 0 {
        (*ctx).ptr = (*ctx).ptr.add(1);
    }
    len = (*ctx).ptr.offset_from(ptr) as ::core::ffi::c_int;
    str = parser_alloc(
        ctx,
        ((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if str.is_null() {
        return 0;
    }
    memcpy(
        str as *mut ::core::ffi::c_void,
        ptr as *const ::core::ffi::c_void,
        ((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    *str.offset(len as isize) = 0 as WCHAR;
    *ret = str as *const WCHAR;
    return tIdentifier as ::core::ffi::c_int;
}

unsafe extern "C" fn parse_string_literal(
    mut ctx: *mut parser_ctx_t,
    mut ret: *mut *const WCHAR,
) -> ::core::ffi::c_int {
    (*ctx).ptr = (*ctx).ptr.offset(1);
    let mut ptr: *const WCHAR = (*ctx).ptr;
    let mut rptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0;
    while (*ctx).ptr < (*ctx).end {
        if *(*ctx).ptr as ::core::ffi::c_int == '\n' as i32
            || *(*ctx).ptr as ::core::ffi::c_int == '\r' as i32
        {
            WINE_FIXME!("newline inside string literal\n");
            return 0;
        }
        if *(*ctx).ptr as ::core::ffi::c_int == '"' as i32 {
            if *(*ctx).ptr.offset(1) as ::core::ffi::c_int
                != '"' as i32
            {
                break;
            }
            len -= 1;
            (*ctx).ptr = (*ctx).ptr.offset(1);
        }
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }
    if (*ctx).ptr == (*ctx).end {
        WINE_FIXME!("unterminated string literal\n");
        return 0;
    }
    len = (len as ::core::ffi::c_longlong + (*ctx).ptr.offset_from(ptr) as ::core::ffi::c_longlong)
        as ::core::ffi::c_int;
    rptr = parser_alloc(
        ctx,
        ((len + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    *ret = rptr;
    if rptr.is_null() {
        return 0;
    }
    while ptr < (*ctx).ptr {
        if *ptr as ::core::ffi::c_int == '"' as i32 {
            ptr = ptr.offset(1);
        }
        let fresh16 = ptr;
        ptr = ptr.offset(1);
        let fresh17 = rptr;
        rptr = rptr.offset(1);
        *fresh17 = *fresh16;
    }
    *rptr = 0;
    (*ctx).ptr = (*ctx).ptr.offset(1);
    return tString as ::core::ffi::c_int;
}

unsafe extern "C" fn parse_numeric_literal(
    ctx: *mut parser_ctx_t,
    ret: *mut *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut use_int: BOOL = (TRUE) as BOOL;
    let mut d: LONGLONG = 0;
    let mut hlp: LONGLONG;
    let mut exp: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_double;

    if *(*ctx).ptr == '0' as WCHAR
        && !('0' as WCHAR <= *(*ctx).ptr.offset(1 as isize)
            && *(*ctx).ptr.offset(1 as isize) <= '9' as WCHAR)
        && *(*ctx).ptr.offset(1 as isize) != '.' as WCHAR
    {
        let fresh0 = (*ctx).ptr;
        (*ctx).ptr = (*ctx).ptr.offset(1);
        return *fresh0 as ::core::ffi::c_int;
    }

    while (*ctx).ptr < (*ctx).end && iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0 {
        let fresh1 = (*ctx).ptr;
        (*ctx).ptr = (*ctx).ptr.offset(1);
        hlp = d * 10 + *fresh1 as LONGLONG - '0' as LONGLONG;
        if d > (MAXLONGLONG / 10) as LONGLONG || hlp < 0 {
            exp += 1;
            break;
        } else {
            d = hlp;
        }
    }
    while (*ctx).ptr < (*ctx).end && iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0 {
        exp += 1;
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }

    if *(*ctx).ptr == '.' as WCHAR {
        use_int = (FALSE) as BOOL;
        (*ctx).ptr = (*ctx).ptr.offset(1);

        while (*ctx).ptr < (*ctx).end && iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0 {
            let fresh2 = (*ctx).ptr;
            (*ctx).ptr = (*ctx).ptr.offset(1);
            hlp = d * 10 + *fresh2 as LONGLONG - '0' as LONGLONG;
            if d > (MAXLONGLONG / 10) as LONGLONG || hlp < 0 {
                break;
            }

            d = hlp;
            exp -= 1;
        }
        while (*ctx).ptr < (*ctx).end && iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0 {
            (*ctx).ptr = (*ctx).ptr.offset(1);
        }
    }

    if *(*ctx).ptr == 'e' as WCHAR || *(*ctx).ptr == 'E' as WCHAR {
        let mut e: ::core::ffi::c_int = 0;
        let mut sign: ::core::ffi::c_int = 1;

        (*ctx).ptr = (*ctx).ptr.offset(1);
        if *(*ctx).ptr == '-' as WCHAR {
            (*ctx).ptr = (*ctx).ptr.offset(1);
            sign = -1;
        } else if *(*ctx).ptr == '+' as WCHAR {
            (*ctx).ptr = (*ctx).ptr.offset(1);
        }

        if iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) == 0 {
            FIXME!("Invalid numeric literal\n");
            return 0;
        }

        use_int = (FALSE) as BOOL;

        loop {
            let fresh3 = (*ctx).ptr;
            (*ctx).ptr = (*ctx).ptr.offset(1);
            e = e * 10 + *fresh3 as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
            if sign == -1
                && (-e + exp) < -((INT_MAX / 100) as ::core::ffi::c_int)
            {
                /* The literal will be rounded to 0 anyway. */
                while iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0 {
                    (*ctx).ptr = (*ctx).ptr.offset(1);
                }
                *(ret as *mut ::core::ffi::c_double) = 0.0;
                return tDouble as ::core::ffi::c_int;
            }

            if sign * e + exp > ((INT_MAX / 100) as i32) {
                FIXME!("Invalid numeric literal\n");
                return 0;
            }

            if !(iswdigit((*(*ctx).ptr as ::core::ffi::c_int) as u16) != 0) {
                break;
            }
        }

        exp += sign * e;
    }

    if use_int != 0 && ((d as LONG) as LONGLONG) == d {
        *(ret as *mut LONG) = d as LONG;
        return tInt as ::core::ffi::c_int;
    }

    r = if exp >= 0 {
        d as ::core::ffi::c_double
            * pow(
                10 as ::core::ffi::c_double,
                exp as ::core::ffi::c_double,
            )
    } else {
        d as ::core::ffi::c_double
            / pow(
                10 as ::core::ffi::c_double,
                (-exp) as ::core::ffi::c_double,
            )
    };
    if isinf!(r) != 0 {
        FIXME!("Invalid numeric literal\n");
        return 0;
    }

    *(ret as *mut ::core::ffi::c_double) = r;
    return tDouble as ::core::ffi::c_int;
}

unsafe extern "C" fn hex_to_int(c: WCHAR) -> i32 {
    if '0' as i32 <= c as i32 && c as i32 <= '9' as i32 {
        return c as i32 - '0' as i32;
    }
    if 'a' as i32 <= c as i32 && c as i32 <= 'f' as i32 {
        return c as i32 + 10 - 'a' as i32;
    }
    if 'A' as i32 <= c as i32 && c as i32 <= 'F' as i32 {
        return c as i32 + 10 - 'A' as i32;
    }
    return -1;
}

unsafe extern "C" fn parse_hex_literal(
    mut ctx: *mut parser_ctx_t,
    mut ret: *mut LONG,
) -> ::core::ffi::c_int {
    let mut begin: *const WCHAR = (*ctx).ptr;
    let mut l: LONG = 0 as LONG;
    let mut d: LONG = 0;
    loop {
        (*ctx).ptr = (*ctx).ptr.offset(1);
        d = hex_to_int(*(*ctx).ptr) as LONG;
        if !(d != -(1 as LONG)) {
            break;
        }
        l = l * (16 as LONG) + d;
    }
    if begin.offset(9 as isize) < (*ctx).ptr
        || (*(*ctx).ptr as ::core::ffi::c_int != '&' as i32
            && is_identifier_char(*(*ctx).ptr) != 0)
    {
        WINE_FIXME!("invalid literal\n");
        return 0 as ::core::ffi::c_int;
    }
    if *(*ctx).ptr as ::core::ffi::c_int == '&' as i32 {
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }
    *ret = l;
    return tInt as ::core::ffi::c_int;
}

unsafe extern "C" fn skip_spaces(ctx: *mut parser_ctx_t) {
    while *(*ctx).ptr == ' ' as WCHAR || *(*ctx).ptr == '\t' as WCHAR {
        (*ctx).ptr = (*ctx).ptr.offset(1);
    }
}

unsafe extern "C" fn comment_line(ctx: *mut parser_ctx_t) -> ::core::ffi::c_int {
    static mut newlineW: [WCHAR; 3] = [0x000Au16, 0x000D, 0x0000];
    (*ctx).ptr = wcspbrk((*ctx).ptr as *const wchar_t, &raw const newlineW as *const wchar_t) as *mut WCHAR;
    if !(*ctx).ptr.is_null() {
        (*ctx).ptr = (*ctx).ptr.offset(1);
    } else {
        (*ctx).ptr = (*ctx).end;
    }
    return tNL as ::core::ffi::c_int;
}

unsafe extern "C" fn parse_next_token(
    lval: *mut ::core::ffi::c_void,
    ctx: *mut parser_ctx_t,
) -> ::core::ffi::c_int {
    let mut c: WCHAR = 0;

    skip_spaces(ctx);
    if (*ctx).ptr == (*ctx).end {
        return if (*ctx).last_token == tNL as ::core::ffi::c_int {
            tEOF as ::core::ffi::c_int
        } else {
            tNL as ::core::ffi::c_int
        };
    }

    c = *(*ctx).ptr;

    if '0' as ::core::ffi::c_int <= c as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= '9' as ::core::ffi::c_int
    {
        return parse_numeric_literal(ctx, lval as *mut *mut ::core::ffi::c_void);
    }

    if iswalpha(c) != 0 {
        let mut ret: ::core::ffi::c_int =
            check_keywords(ctx, lval as *mut *const WCHAR);
        if ret == 0 {
            return parse_identifier(ctx, lval as *mut *const WCHAR);
        }
        if ret != tREM as ::core::ffi::c_int {
            return ret;
        }
        c = '\'' as ::core::ffi::c_int as WCHAR;
    }

    match c as ::core::ffi::c_int {
        10 | 13 => {
            (*ctx).ptr = (*ctx).ptr.offset(1);
            return tNL as ::core::ffi::c_int;
        }
        39 => return comment_line(ctx),
        58 | 41 | 44 | 61 | 43 | 42 | 47 | 94 | 92 | 46 | 95 => {
            let fresh15 = (*ctx).ptr;
            (*ctx).ptr = (*ctx).ptr.offset(1);
            return *fresh15 as ::core::ffi::c_int;
        }
        45 => {
            if (*ctx).is_html != 0
                && *(*ctx).ptr.offset((1) as isize) as ::core::ffi::c_int
                    == '-' as ::core::ffi::c_int
                && *(*ctx).ptr.offset((2) as isize) as ::core::ffi::c_int
                    == '>' as ::core::ffi::c_int
            {
                return comment_line(ctx);
            }
            (*ctx).ptr = (*ctx).ptr.offset(1);
            return '-' as ::core::ffi::c_int;
        }
        40 => {
            /* NOTE:
             * We resolve empty brackets in lexer instead of parser to avoid complex conflicts
             * in call statement special case |f()| without 'call' keyword
             */
            (*ctx).ptr = (*ctx).ptr.offset(1);
            skip_spaces(ctx);
            if *(*ctx).ptr as ::core::ffi::c_int == ')' as ::core::ffi::c_int {
                (*ctx).ptr = (*ctx).ptr.offset(1);
                return tEMPTYBRACKETS as ::core::ffi::c_int;
            }
            return '(' as ::core::ffi::c_int;
        }
        34 => return parse_string_literal(ctx, lval as *mut *const WCHAR),
        38 => {
            (*ctx).ptr = (*ctx).ptr.offset(1);
            if *(*ctx).ptr as ::core::ffi::c_int == 'h' as ::core::ffi::c_int
                || *(*ctx).ptr as ::core::ffi::c_int == 'H' as ::core::ffi::c_int
            {
                return parse_hex_literal(ctx, lval as *mut LONG);
            }
            return '&' as ::core::ffi::c_int;
        }
        60 => {
            (*ctx).ptr = (*ctx).ptr.offset(1);
            match *(*ctx).ptr as ::core::ffi::c_int {
                62 => {
                    (*ctx).ptr = (*ctx).ptr.offset(1);
                    return tNEQ as ::core::ffi::c_int;
                }
                61 => {
                    (*ctx).ptr = (*ctx).ptr.offset(1);
                    return tLTEQ as ::core::ffi::c_int;
                }
                33 => {
                    if (*ctx).is_html != 0
                        && *(*ctx).ptr.offset((1) as isize)
                            as ::core::ffi::c_int
                            == '-' as ::core::ffi::c_int
                        && *(*ctx).ptr.offset((2) as isize)
                            as ::core::ffi::c_int
                            == '-' as ::core::ffi::c_int
                    {
                        return comment_line(ctx);
                    }
                }
                _ => {}
            }
            return '<' as ::core::ffi::c_int;
        }
        62 => {
            (*ctx).ptr = (*ctx).ptr.offset(1);
            if *(*ctx).ptr as ::core::ffi::c_int == '=' as ::core::ffi::c_int {
                (*ctx).ptr = (*ctx).ptr.offset(1);
                return tGTEQ as ::core::ffi::c_int;
            }
            return '>' as ::core::ffi::c_int;
        }
        _ => {
            FIXME!(
                "Unhandled char %c in %s\n",
                *(*ctx).ptr as ::core::ffi::c_int,
                debugstr_w((*ctx).ptr)
            );
        }
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn parser_lex(
    mut lval: *mut ::core::ffi::c_void,
    mut ctx: *mut parser_ctx_t,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    if (*ctx).last_token == tEXPRESSION as ::core::ffi::c_int {
        (*ctx).last_token = tNL as ::core::ffi::c_int;
        return tEXPRESSION as ::core::ffi::c_int;
    }
    while 1 != 0 { // nolint: dowhile-continue (C's `continue` after a `_` line join skips last_nl too)
        ret = parse_next_token(lval, ctx);
        if ret == '_' as i32 {
            skip_spaces(ctx);
            if *(*ctx).ptr as ::core::ffi::c_int != '\n' as i32
                && *(*ctx).ptr as ::core::ffi::c_int != '\r' as i32
            {
                WINE_FIXME!("'_' not followed by newline\n");
                return 0;
            }
            if *(*ctx).ptr as ::core::ffi::c_int == '\r' as i32 {
                (*ctx).ptr = (*ctx).ptr.offset(1);
            }
            if *(*ctx).ptr as ::core::ffi::c_int == '\n' as i32 {
                (*ctx).ptr = (*ctx).ptr.offset(1);
            }
            continue;
        }
        if ret != tNL as ::core::ffi::c_int || (*ctx).last_token != tNL as ::core::ffi::c_int {
            break;
        }
        (*ctx).last_nl = (*ctx).ptr.offset_from((*ctx).code) as ::core::ffi::c_longlong
            as ::core::ffi::c_uint;
    }
    (*ctx).last_token = ret;
    return (*ctx).last_token;
}
