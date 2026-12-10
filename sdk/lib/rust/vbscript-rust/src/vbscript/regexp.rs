use crate::vbscript::vbscript_main::heap_pool_clear;
use crate::vbscript::vbscript_main::heap_pool_grow;
use crate::vbscript::vbscript_main::heap_pool_mark;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut reop_names: [*const ::core::ffi::c_char; 50] = [
    b"empty\0" as *const u8 as *const ::core::ffi::c_char,
    b"bol\0" as *const u8 as *const ::core::ffi::c_char,
    b"eol\0" as *const u8 as *const ::core::ffi::c_char,
    b"wbdry\0" as *const u8 as *const ::core::ffi::c_char,
    b"wnonbdry\0" as *const u8 as *const ::core::ffi::c_char,
    b"dot\0" as *const u8 as *const ::core::ffi::c_char,
    b"digit\0" as *const u8 as *const ::core::ffi::c_char,
    b"nondigit\0" as *const u8 as *const ::core::ffi::c_char,
    b"alnum\0" as *const u8 as *const ::core::ffi::c_char,
    b"nonalnum\0" as *const u8 as *const ::core::ffi::c_char,
    b"space\0" as *const u8 as *const ::core::ffi::c_char,
    b"nonspace\0" as *const u8 as *const ::core::ffi::c_char,
    b"backref\0" as *const u8 as *const ::core::ffi::c_char,
    b"flat\0" as *const u8 as *const ::core::ffi::c_char,
    b"flat1\0" as *const u8 as *const ::core::ffi::c_char,
    b"flati\0" as *const u8 as *const ::core::ffi::c_char,
    b"flat1i\0" as *const u8 as *const ::core::ffi::c_char,
    b"ucflat1\0" as *const u8 as *const ::core::ffi::c_char,
    b"ucflat1i\0" as *const u8 as *const ::core::ffi::c_char,
    b"ucflat\0" as *const u8 as *const ::core::ffi::c_char,
    b"ucflati\0" as *const u8 as *const ::core::ffi::c_char,
    b"class\0" as *const u8 as *const ::core::ffi::c_char,
    b"nclass\0" as *const u8 as *const ::core::ffi::c_char,
    b"alt\0" as *const u8 as *const ::core::ffi::c_char,
    b"quant\0" as *const u8 as *const ::core::ffi::c_char,
    b"star\0" as *const u8 as *const ::core::ffi::c_char,
    b"plus\0" as *const u8 as *const ::core::ffi::c_char,
    b"opt\0" as *const u8 as *const ::core::ffi::c_char,
    b"lparen\0" as *const u8 as *const ::core::ffi::c_char,
    b"rparen\0" as *const u8 as *const ::core::ffi::c_char,
    b"jump\0" as *const u8 as *const ::core::ffi::c_char,
    b"dotstar\0" as *const u8 as *const ::core::ffi::c_char,
    b"lparennon\0" as *const u8 as *const ::core::ffi::c_char,
    b"assert\0" as *const u8 as *const ::core::ffi::c_char,
    b"assert_not\0" as *const u8 as *const ::core::ffi::c_char,
    b"asserttest\0" as *const u8 as *const ::core::ffi::c_char,
    b"assertnottest\0" as *const u8 as *const ::core::ffi::c_char,
    b"minimalstar\0" as *const u8 as *const ::core::ffi::c_char,
    b"minimalplus\0" as *const u8 as *const ::core::ffi::c_char,
    b"minimalopt\0" as *const u8 as *const ::core::ffi::c_char,
    b"minimalquant\0" as *const u8 as *const ::core::ffi::c_char,
    b"endchild\0" as *const u8 as *const ::core::ffi::c_char,
    b"repeat\0" as *const u8 as *const ::core::ffi::c_char,
    b"minimalrepeat\0" as *const u8 as *const ::core::ffi::c_char,
    b"altprereq\0" as *const u8 as *const ::core::ffi::c_char,
    b"alrprereq2\0" as *const u8 as *const ::core::ffi::c_char,
    b"endalt\0" as *const u8 as *const ::core::ffi::c_char,
    b"concat\0" as *const u8 as *const ::core::ffi::c_char,
    b"end\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];

// WINE_DEFAULT_DEBUG_CHANNEL(vbscript): debug-channel registration, no Rust declaration emitted here.

// ReportRegExpError, ReportRegExpErrorHelper, JS_ReportErrorNumber,
// JS_ReportErrorFlagsAndNumber, js_ReportOutOfScriptQuota, JS_ReportOutOfMemory,
// JS_COUNT_OPERATION: empty function-like macros, skipped.

pub type JSPackedBool = BYTE;

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct RECharSet {
    pub converted: JSPackedBool,
    pub sense: JSPackedBool,
    pub length: WORD,
    pub u: RECharSet_u,
}

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub union RECharSet_u {
    pub bits: *mut BYTE,
    pub src: RECharSet_u_src,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RECharSet_u_src {
    pub startIndex: usize,
    pub length: usize,
}

pub const JSMSG_MIN_TOO_BIG: i32 = 47;
pub const JSMSG_MAX_TOO_BIG: i32 = 48;
pub const JSMSG_OUT_OF_ORDER: i32 = 49;
pub const JSMSG_OUT_OF_MEMORY: i32 = 137;

pub const LINE_SEPARATOR: i32 = 0x2028;
pub const PARA_SEPARATOR: i32 = 0x2029;

// RE_IS_LETTER, RE_IS_LINE_TERM, JS_ISWORD, JS7_ISDEC, JS7_UNDEC: function-like macros, skipped.

pub type REOp = core::ffi::c_int;

pub const REOP_EMPTY: REOp = 0;
pub const REOP_BOL: REOp = 1;
pub const REOP_EOL: REOp = 2;
pub const REOP_WBDRY: REOp = 3;
pub const REOP_WNONBDRY: REOp = 4;
pub const REOP_DOT: REOp = 5;
pub const REOP_DIGIT: REOp = 6;
pub const REOP_NONDIGIT: REOp = 7;
pub const REOP_ALNUM: REOp = 8;
pub const REOP_NONALNUM: REOp = 9;
pub const REOP_SPACE: REOp = 10;
pub const REOP_NONSPACE: REOp = 11;
pub const REOP_BACKREF: REOp = 12;
pub const REOP_FLAT: REOp = 13;
pub const REOP_FLAT1: REOp = 14;
pub const REOP_FLATi: REOp = 15;
pub const REOP_FLAT1i: REOp = 16;
pub const REOP_UCFLAT1: REOp = 17;
pub const REOP_UCFLAT1i: REOp = 18;
pub const REOP_UCFLAT: REOp = 19;
pub const REOP_UCFLATi: REOp = 20;
pub const REOP_CLASS: REOp = 21;
pub const REOP_NCLASS: REOp = 22;
pub const REOP_ALT: REOp = 23;
pub const REOP_QUANT: REOp = 24;
pub const REOP_STAR: REOp = 25;
pub const REOP_PLUS: REOp = 26;
pub const REOP_OPT: REOp = 27;
pub const REOP_LPAREN: REOp = 28;
pub const REOP_RPAREN: REOp = 29;
pub const REOP_JUMP: REOp = 30;
pub const REOP_DOTSTAR: REOp = 31;
pub const REOP_LPARENNON: REOp = 32;
pub const REOP_ASSERT: REOp = 33;
pub const REOP_ASSERT_NOT: REOp = 34;
pub const REOP_ASSERTTEST: REOp = 35;
pub const REOP_ASSERTNOTTEST: REOp = 36;
pub const REOP_MINIMALSTAR: REOp = 37;
pub const REOP_MINIMALPLUS: REOp = 38;
pub const REOP_MINIMALOPT: REOp = 39;
pub const REOP_MINIMALQUANT: REOp = 40;
pub const REOP_ENDCHILD: REOp = 41;
pub const REOP_REPEAT: REOp = 42;
pub const REOP_MINIMALREPEAT: REOp = 43;
pub const REOP_ALTPREREQ: REOp = 44;
pub const REOP_ALTPREREQ2: REOp = 45;
pub const REOP_ENDALT: REOp = 46;
pub const REOP_CONCAT: REOp = 47;
pub const REOP_END: REOp = 48;
pub const REOP_LIMIT: REOp = 49; /* META: no operator >= to this */

// REOP_IS_SIMPLE(op): function-like macro, skipped.

/* reop_names: defined exactly by c2rust's file-scope data -- do not emit it */

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct REProgState {
    pub continue_pc: *mut jsbytecode,
    pub continue_op: jsbytecode,
    pub index: isize,
    pub parenSoFar: usize,
    pub u: REProgState_u,
}

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub union REProgState_u {
    pub quantifier: REProgState_u_quantifier,
    pub assertion: REProgState_u_assertion,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct REProgState_u_quantifier {
    pub min: UINT,
    pub max: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct REProgState_u_assertion {
    pub top: usize,
    pub sz: usize,
}

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct REBackTrackData {
    pub sz: usize,
    pub backtrack_pc: *mut jsbytecode,
    pub backtrack_op: jsbytecode,
    pub cp: *const WCHAR,
    pub parenIndex: usize,
    pub parenCount: usize,
    pub saveStateStackTop: usize,
    /* saved parent states follow */
    /* saved paren contents follow */
}

pub const INITIAL_STATESTACK: i32 = 100;
pub const INITIAL_BACKTRACK: i32 = 8000;

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct REGlobalData {
    pub cx: *mut core::ffi::c_void,
    pub regexp: *mut regexp_t,
    pub ok: BOOL,
    pub start: usize,
    pub skipped: isize,
    pub cpbegin: *const WCHAR,
    pub cpend: *const WCHAR,

    pub stateStack: *mut REProgState,
    pub stateStackTop: usize,
    pub stateStackLimit: usize,

    pub backTrackStack: *mut REBackTrackData,
    pub backTrackSP: *mut REBackTrackData,
    pub backTrackStackSize: usize,
    pub cursz: usize,
    pub backTrackCount: usize,
    pub backTrackLimit: usize,

    pub pool: *mut heap_pool_t,
}

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct RENode {
    pub op: REOp,
    pub next: *mut RENode,
    pub kid: *mut core::ffi::c_void,
    pub u: RENode_u,
}

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub union RENode_u {
    pub kid2: *mut core::ffi::c_void,
    pub num: INT,
    pub parenIndex: usize,
    pub range: RENode_u_range,
    pub ucclass: RENode_u_ucclass,
    pub flat: RENode_u_flat,
    pub altprereq: RENode_u_altprereq,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RENode_u_range {
    pub min: UINT,
    pub max: UINT,
    pub greedy: JSPackedBool,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RENode_u_ucclass {
    pub startIndex: usize,
    pub kidlen: usize,
    pub index: usize,
    pub bmsize: WORD,
    pub sense: JSPackedBool,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RENode_u_flat {
    pub chr: WCHAR,
    pub length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RENode_u_altprereq {
    pub kid2: *mut RENode,
    pub ch1: WCHAR,
    pub ch2: WCHAR,
}

pub const CLASS_CACHE_SIZE: usize = 4;

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct CompilerState {
    pub context: *mut core::ffi::c_void,
    pub cpbegin: *const WCHAR,
    pub cpend: *const WCHAR,
    pub cp: *const WCHAR,
    pub parenCount: usize,
    pub classCount: usize,   /* number of [] encountered */
    pub treeDepth: usize,    /* maximum depth of parse tree */
    pub progLength: usize,   /* estimated bytecode length */
    pub result: *mut RENode,
    pub classBitmapsMem: usize, /* memory to hold all class bitmaps */
    pub classCache: [CompilerState_classCache; CLASS_CACHE_SIZE],
    pub flags: WORD,

    pub pool: *mut heap_pool_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CompilerState_classCache {
    pub start: *const WCHAR,
    pub length: usize,
    pub index: usize,
}

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct EmitStateStackEntry {
    pub altHead: *mut jsbytecode,
    pub nextAltFixup: *mut jsbytecode,
    pub nextTermFixup: *mut jsbytecode,
    pub endTermFixup: *mut jsbytecode,
    pub continueNode: *mut RENode,
    pub continueOp: jsbytecode,
    pub jumpToJumpFlag: JSPackedBool,
}

pub const ARG_LEN: i32 = 2;

// GET_ARG, SET_ARG: function-like macros, skipped.

pub const OFFSET_LEN: i32 = ARG_LEN;

pub const OFFSET_MAX: i32 = (1 << (ARG_LEN * 8)) - 1;

// GET_OFFSET(pc): function-like macro, skipped.

// static BOOL ParseRegExp(CompilerState*): prototype, skipped.

pub const TREE_DEPTH_MAX: usize =
    (1usize << 24) / core::mem::size_of::<EmitStateStackEntry>();

pub const CLASS_BITMAPS_MEM_LIMIT: i32 = 1 << 24;

#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Copy, Clone)]
pub struct REOpData {
    pub op: REOp,
    pub errPos: *const WCHAR,
    pub parenIndex: usize,
}

// JUMP_OFFSET_HI, JUMP_OFFSET_LO: function-like macros, skipped.

pub const JSREG_FIND_PAREN_COUNT: i32 = 0x8000;

pub const JSREG_FIND_PAREN_ERROR: i32 = 0x4000;

pub const OVERFLOW_VALUE: UINT = u32::MAX; // ((UINT)-1)

pub const INITIAL_STACK_SIZE: i32 = 128;

// PUSH_STATE_STACK(data): function-like macro, skipped.

unsafe extern "C" fn GetCompactIndexWidth(mut index: size_t) -> size_t {
    let mut width: size_t;
    width = 1;
    loop {
        index >>= 7;
        if !(index != 0) {
            break;
        }
        width = width.wrapping_add(1);
    }
    return width;
}

unsafe extern "C" fn WriteCompactIndex(
    mut pc: *mut jsbytecode,
    mut index: size_t,
) -> *mut jsbytecode {
    let mut next: size_t = 0;
    loop {
        next = index >> 7;
        if !(next != 0) {
            break;
        }
        let fresh19 = pc;
        pc = pc.offset(1);
        *fresh19 = (index | 0x80) as jsbytecode;
        index = next;
    }
    let fresh20 = pc;
    pc = pc.offset(1);
    *fresh20 = index as jsbytecode;
    return pc;
}

unsafe extern "C" fn ReadCompactIndex(
    mut pc: *mut jsbytecode,
    mut result: *mut size_t,
) -> *mut jsbytecode {
    let mut nextByte: size_t = 0;
    let fresh63 = pc;
    pc = pc.offset(1);
    nextByte = *fresh63 as size_t;
    if (nextByte & 0x80) == 0 {
        *result = nextByte;
    } else {
        let mut shift: size_t = 7;
        *result = 0x7F & nextByte;
        loop {
            let fresh64 = pc;
            pc = pc.offset(1);
            nextByte = *fresh64 as size_t;
            *result |= (nextByte & 0x7F) << shift;
            shift = shift.wrapping_add(7);
            if !((nextByte & 0x80) != 0) {
                break;
            }
        }
    }
    return pc;
}

unsafe extern "C" fn NewRENode(state: *mut CompilerState, op: REOp) -> *mut RENode {
    let mut ren: *mut RENode = core::ptr::null_mut();
    ren = (heap_pool_alloc((*state).pool, core::mem::size_of::<RENode>())).cast();
    if ren.is_null() {
        return core::ptr::null_mut();
    }
    (*ren).op = op;
    (*ren).next = core::ptr::null_mut();
    (*ren).kid = core::ptr::null_mut();
    return ren;
}

unsafe extern "C" fn isASCIIHexDigit(c: WCHAR, digit: *mut UINT) -> BOOL {
    let mut cv: UINT = c as UINT;

    if cv < '0' as UINT {
        return (FALSE) as BOOL;
    }
    if cv <= '9' as UINT {
        *digit = cv.wrapping_sub('0' as UINT);
        return (TRUE) as BOOL;
    }
    cv |= 0x20;
    if cv >= 'a' as UINT && cv <= 'f' as UINT {
        *digit = cv.wrapping_sub('a' as UINT).wrapping_add(10);
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn SetForwardJumpOffset(jump: *mut jsbytecode, target: *mut jsbytecode) -> BOOL {
    let offset: ptrdiff_t = target.offset_from(jump) as ptrdiff_t;

    /* Check that target really points forward. */
    assert!(offset >= 2);
    if offset as usize > OFFSET_MAX as usize {
        return (FALSE) as BOOL;
    }

    *jump.offset(0 as isize) = JUMP_OFFSET_HI!(offset);
    *jump.offset(1 as isize) = JUMP_OFFSET_LO!(offset);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn EmitREBytecode(
    mut state: *mut CompilerState,
    mut re: *mut regexp_t,
    mut treeDepth: size_t,
    mut pc: *mut jsbytecode,
    mut t: *mut RENode,
) -> *mut jsbytecode {
    let mut emitStateSP: *mut EmitStateStackEntry = ::core::ptr::null_mut::<EmitStateStackEntry>();
    let mut emitStateStack: *mut EmitStateStackEntry =
        ::core::ptr::null_mut::<EmitStateStackEntry>();
    let mut charSet: *mut RECharSet = ::core::ptr::null_mut::<RECharSet>();
    let mut op: REOp = REOP_EMPTY;
    let mut jump_too_big: bool = false;

    if treeDepth == 0 {
        emitStateStack = ::core::ptr::null_mut::<EmitStateStackEntry>();
    } else {
        emitStateStack = heap_alloc(
            ((::core::mem::size_of::<EmitStateStackEntry>() as SIZE_T)
                .wrapping_mul(treeDepth as SIZE_T)) as _,
        ) as *mut EmitStateStackEntry;
        if emitStateStack.is_null() {
            return ::core::ptr::null_mut::<jsbytecode>();
        }
    }
    emitStateSP = emitStateStack;
    op = (*t).op;
    assert!((op as ::core::ffi::c_uint) < REOP_LIMIT as ::core::ffi::c_uint);

    'emit: loop {
        let fresh_pc = pc;
        pc = pc.offset(1);
        *fresh_pc = op as jsbytecode;
        'sw: {
            match (op as ::core::ffi::c_uint) as i32 {
                REOP_EMPTY => {
                    pc = pc.offset(-1);
                    break 'sw;
                }

                REOP_ALTPREREQ2 | REOP_ALTPREREQ => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).altHead = pc.offset(-(1 as isize));
                    (*emitStateSP).endTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    SET_ARG!(pc, (*t).u.altprereq.ch1);
                    pc = pc.offset(ARG_LEN as isize);
                    SET_ARG!(pc, (*t).u.altprereq.ch2);
                    pc = pc.offset(ARG_LEN as isize);

                    (*emitStateSP).nextAltFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);

                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_JUMP as jsbytecode;
                    (*emitStateSP).jumpToJumpFlag = FALSE as JSPackedBool;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    assert!((op as ::core::ffi::c_uint) < REOP_LIMIT as ::core::ffi::c_uint);
                    continue 'emit;
                }

                REOP_JUMP => {
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    if SetForwardJumpOffset((*emitStateSP).nextAltFixup, pc) == 0 {
                        jump_too_big = true;
                        break 'emit;
                    }
                    (*emitStateSP).continueOp = REOP_ENDALT as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).u.kid2 as *mut RENode;
                    op = (*t).op;
                    assert!((op as ::core::ffi::c_uint) < REOP_LIMIT as ::core::ffi::c_uint);
                    continue 'emit;
                }

                REOP_ENDALT => {
                    /*
                     * If we already patched emitStateSP->nextTermFixup to jump to
                     * a nearer jump, to avoid 16-bit immediate offset overflow, we
                     * are done here.
                     */
                    if (*emitStateSP).jumpToJumpFlag != 0 {
                        break 'sw;
                    }

                    /*
                     * Fix up the REOP_JUMP offset to go to the op after REOP_ENDALT.
                     * REOP_ENDALT is executed only on successful match of the last
                     * alternate in a group.
                     */
                    if SetForwardJumpOffset((*emitStateSP).nextTermFixup, pc) == 0 {
                        jump_too_big = true;
                        break 'emit;
                    }
                    if ((*t).op as ::core::ffi::c_uint) != REOP_ALT as ::core::ffi::c_uint {
                        if SetForwardJumpOffset((*emitStateSP).endTermFixup, pc) == 0 {
                            jump_too_big = true;
                            break 'emit;
                        }
                    }

                    /*
                     * If the program is bigger than the REOP_JUMP offset range, then
                     * we must check for alternates before this one that are part of
                     * the same group, and fix up their jump offsets to target jumps
                     * close enough to fit in a 16-bit unsigned offset immediate.
                     */
                    if (pc.offset_from(
                        core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode,
                    ) as size_t)
                        > OFFSET_MAX as size_t
                        && emitStateSP > emitStateStack
                    {
                        let mut esp: *mut EmitStateStackEntry =
                            ::core::ptr::null_mut::<EmitStateStackEntry>();
                        let mut esp2: *mut EmitStateStackEntry =
                            ::core::ptr::null_mut::<EmitStateStackEntry>();
                        let mut alt: *mut jsbytecode = ::core::ptr::null_mut::<jsbytecode>();
                        let mut jump: *mut jsbytecode = ::core::ptr::null_mut::<jsbytecode>();
                        let mut span: ptrdiff_t = 0;
                        let mut header: ptrdiff_t = 0;

                        esp2 = emitStateSP;
                        alt = (*esp2).altHead;
                        esp = esp2.offset(-(1 as isize));
                        while esp >= emitStateStack {
                            if ((*esp).continueOp as ::core::ffi::c_uint)
                                == REOP_ENDALT as ::core::ffi::c_uint
                                && (*esp).jumpToJumpFlag == 0
                                && (*esp).nextTermFixup.offset(OFFSET_LEN as isize)
                                    == alt
                                && ((pc.offset_from(
                                    (if ((*(*esp).continueNode).op as ::core::ffi::c_uint)
                                        != REOP_ALT as ::core::ffi::c_uint
                                    {
                                        (*esp).endTermFixup
                                    } else {
                                        (*esp).nextTermFixup
                                    }),
                                ) as ::core::ffi::c_longlong as size_t)
                                    > OFFSET_MAX as size_t)
                            {
                                alt = (*esp).altHead;
                                jump = (*esp).nextTermFixup;

                                /*
                                 * The span must be 1 less than the distance from
                                 * jump offset to jump offset, so we actually jump
                                 * to a REOP_JUMP bytecode, not to its offset!
                                 */
                                loop {
                                    assert!(jump < (*esp2).nextTermFixup);
                                    span = (*esp2).nextTermFixup.offset_from(jump) as ptrdiff_t
                                        - 1 as ptrdiff_t;
                                    if (span as size_t) <= OFFSET_MAX as size_t {
                                        break;
                                    }
                                    loop {
                                        esp2 = esp2.offset(-1);
                                        if esp2 == esp {
                                            jump_too_big = true;
                                            break 'emit;
                                        }
                                        if !((*esp2).continueOp as ::core::ffi::c_uint
                                            != REOP_ENDALT as ::core::ffi::c_uint)
                                        {
                                            break;
                                        }
                                    }
                                }

                                *jump.offset(0 as isize) = JUMP_OFFSET_HI!(span);
                                *jump.offset(1 as isize) = JUMP_OFFSET_LO!(span);

                                if ((*(*esp).continueNode).op as ::core::ffi::c_uint)
                                    != REOP_ALT as ::core::ffi::c_uint
                                {
                                    /*
                                     * We must patch the offset at esp->endTermFixup
                                     * as well, for the REOP_ALTPREREQ{,2} opcodes.
                                     * If we're unlucky and endTermFixup is more than
                                     * OFFSET_MAX bytes from its target, we cheat by
                                     * jumping 6 bytes to the jump whose offset is at
                                     * esp->nextTermFixup, which has the same target.
                                     */
                                    jump = (*esp).endTermFixup;
                                    header = (*esp).nextTermFixup.offset_from(jump) as ptrdiff_t;
                                    span += header;
                                    if (span as size_t) > OFFSET_MAX as size_t {
                                        span = header;
                                    }

                                    *jump.offset(0 as isize) = JUMP_OFFSET_HI!(span);
                                    *jump.offset(1 as isize) = JUMP_OFFSET_LO!(span);
                                }

                                (*esp).jumpToJumpFlag = TRUE as JSPackedBool;
                            }
                            esp = esp.offset(-1);
                        }
                    }
                    break 'sw;
                }

                REOP_ALT => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).altHead = pc.offset(-(1 as isize));
                    (*emitStateSP).nextAltFixup = pc; /* offset to next alternate */
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_JUMP as jsbytecode;
                    (*emitStateSP).jumpToJumpFlag = FALSE as JSPackedBool;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    assert!((op as ::core::ffi::c_uint) < REOP_LIMIT as ::core::ffi::c_uint);
                    continue 'emit;
                }

                REOP_FLAT => {
                    /*
                     * Coalesce FLATs if possible and if it would not increase bytecode
                     * beyond preallocated limit. The latter happens only when bytecode
                     * size for coalesced string with offset p and length 2 exceeds 6
                     * bytes preallocated for 2 single char nodes, i.e. when
                     * 1 + GetCompactIndexWidth(p) + GetCompactIndexWidth(2) > 6 or
                     * GetCompactIndexWidth(p) > 4.
                     * Since when GetCompactIndexWidth(p) <= 4 coalescing of 3 or more
                     * nodes strictly decreases bytecode size, the check has to be
                     * done only for the first coalescing.
                     */
                    if !(*t).kid.is_null()
                        && GetCompactIndexWidth(
                            ((*t).kid as *mut WCHAR).offset_from((*state).cpbegin) as size_t,
                        ) <= 4 as size_t
                    {
                        while !(*t).next.is_null()
                            && (*(*t).next).op as ::core::ffi::c_uint
                                == REOP_FLAT as ::core::ffi::c_uint
                            && ((*t).kid as *mut WCHAR).offset((*t).u.flat.length as isize)
                                == (*(*t).next).kid as *mut WCHAR
                        {
                            (*t).u.flat.length =
                                (*t).u.flat.length.wrapping_add((*(*t).next).u.flat.length);
                            (*t).next = (*(*t).next).next;
                        }
                    }
                    if !(*t).kid.is_null() && (*t).u.flat.length > 1 as size_t {
                        *pc.offset(-(1 as isize)) =
                            (if ((*state).flags as ::core::ffi::c_int & (REG_FOLD as ::core::ffi::c_int)) != 0 {
                                REOP_FLATi as ::core::ffi::c_int
                            } else {
                                REOP_FLAT as ::core::ffi::c_int
                            }) as jsbytecode;
                        pc = WriteCompactIndex(
                            pc,
                            ((*t).kid as *mut WCHAR).offset_from((*state).cpbegin) as size_t,
                        );
                        pc = WriteCompactIndex(pc, (*t).u.flat.length);
                    } else if ((*t).u.flat.chr as ::core::ffi::c_int)
                        < 256 as ::core::ffi::c_int
                    {
                        *pc.offset(-(1 as isize)) =
                            (if ((*state).flags as ::core::ffi::c_int & (REG_FOLD as ::core::ffi::c_int)) != 0 {
                                REOP_FLAT1i as ::core::ffi::c_int
                            } else {
                                REOP_FLAT1 as ::core::ffi::c_int
                            }) as jsbytecode;
                        let fresh_c = pc;
                        pc = pc.offset(1);
                        *fresh_c = (*t).u.flat.chr as jsbytecode;
                    } else {
                        *pc.offset(-(1 as isize)) =
                            (if ((*state).flags as ::core::ffi::c_int & (REG_FOLD as ::core::ffi::c_int)) != 0 {
                                REOP_UCFLAT1i as ::core::ffi::c_int
                            } else {
                                REOP_UCFLAT1 as ::core::ffi::c_int
                            }) as jsbytecode;
                        SET_ARG!(pc, (*t).u.flat.chr);
                        pc = pc.offset(ARG_LEN as isize);
                    }
                    break 'sw;
                }

                REOP_LPAREN => {
                    assert!(!emitStateSP.is_null());
                    pc = WriteCompactIndex(pc, (*t).u.parenIndex);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_RPAREN as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }

                REOP_RPAREN => {
                    pc = WriteCompactIndex(pc, (*t).u.parenIndex);
                    break 'sw;
                }

                REOP_BACKREF => {
                    pc = WriteCompactIndex(pc, (*t).u.parenIndex);
                    break 'sw;
                }

                REOP_ASSERT => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_ASSERTTEST as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }

                REOP_ASSERTTEST | REOP_ASSERTNOTTEST => {
                    if SetForwardJumpOffset((*emitStateSP).nextTermFixup, pc) == 0 {
                        jump_too_big = true;
                        break 'emit;
                    }
                    break 'sw;
                }

                REOP_ASSERT_NOT => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_ASSERTNOTTEST as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }

                REOP_QUANT => {
                    assert!(!emitStateSP.is_null());
                    if (*t).u.range.min == 0 as UINT
                        && (*t).u.range.max
                            == ((-(1 as ::core::ffi::c_int)) as UINT)
                    {
                        *pc.offset(-(1 as isize)) =
                            (if (*t).u.range.greedy as ::core::ffi::c_int != 0 {
                                REOP_STAR as ::core::ffi::c_int
                            } else {
                                REOP_MINIMALSTAR as ::core::ffi::c_int
                            }) as jsbytecode;
                    } else if (*t).u.range.min == 0 as UINT
                        && (*t).u.range.max == 1 as UINT
                    {
                        *pc.offset(-(1 as isize)) =
                            (if (*t).u.range.greedy as ::core::ffi::c_int != 0 {
                                REOP_OPT as ::core::ffi::c_int
                            } else {
                                REOP_MINIMALOPT as ::core::ffi::c_int
                            }) as jsbytecode;
                    } else if (*t).u.range.min == 1 as UINT
                        && (*t).u.range.max
                            == ((-(1 as ::core::ffi::c_int)) as UINT)
                    {
                        *pc.offset(-(1 as isize)) =
                            (if (*t).u.range.greedy as ::core::ffi::c_int != 0 {
                                REOP_PLUS as ::core::ffi::c_int
                            } else {
                                REOP_MINIMALPLUS as ::core::ffi::c_int
                            }) as jsbytecode;
                    } else {
                        if (*t).u.range.greedy == 0 {
                            *pc.offset(-(1 as isize)) =
                                REOP_MINIMALQUANT as jsbytecode;
                        }
                        pc = WriteCompactIndex(pc, (*t).u.range.min as size_t);
                        /*
                         * Write max + 1 to avoid using size_t(max) + 1 bytes
                         * for (UINT)-1 sentinel.
                         */
                        pc = WriteCompactIndex(
                            pc,
                            (*t).u.range.max.wrapping_add(1 as UINT) as size_t,
                        );
                    }
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_ENDCHILD as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!(
                        (emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth,
                    );
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }

                REOP_ENDCHILD => {
                    if SetForwardJumpOffset((*emitStateSP).nextTermFixup, pc) == 0 {
                        jump_too_big = true;
                        break 'emit;
                    }
                    break 'sw;
                }

                REOP_CLASS => {
                    if (*t).u.ucclass.sense == 0 {
                        *pc.offset(-(1 as isize)) =
                            REOP_NCLASS as jsbytecode;
                    }
                    pc = WriteCompactIndex(pc, (*t).u.ucclass.index);
                    charSet = ((*re).classList.offset((*t).u.ucclass.index as isize))
                        as *mut RECharSet;
                    (*charSet).converted = FALSE as JSPackedBool;
                    (*charSet).length = (*t).u.ucclass.bmsize;
                    (*charSet).u.src.startIndex = (*t).u.ucclass.startIndex;
                    (*charSet).u.src.length = (*t).u.ucclass.kidlen;
                    (*charSet).sense = (*t).u.ucclass.sense;
                    break 'sw;
                }

                _ => {
                    break 'sw;
                }
            }
        }

        t = (*t).next;
        if !t.is_null() {
            op = (*t).op;
        } else {
            if emitStateSP == emitStateStack {
                break 'emit;
            }
            emitStateSP = emitStateSP.offset(-1);
            t = (*emitStateSP).continueNode;
            op = (*emitStateSP).continueOp as REOp;
        }
    }

    /* cleanup: */
    if jump_too_big {
        ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
        pc = ::core::ptr::null_mut::<jsbytecode>();
    }
    heap_free(emitStateStack as *mut ::core::ffi::c_void);
    return pc;
}

unsafe extern "C" fn ProcessOp(
    mut state: *mut CompilerState,
    mut opData: *mut REOpData,
    mut operandStack: *mut *mut RENode,
    mut operandSP: INT,
) -> BOOL {
    let mut result: *mut RENode = ::core::ptr::null_mut::<RENode>();
    match ((*opData).op as ::core::ffi::c_uint) as i32 {
        REOP_ALT => {
            result = NewRENode(state, REOP_ALT);
            if result.is_null() {
                return (FALSE) as BOOL;
            }
            (*result).kid = *operandStack
                .offset((operandSP - 2) as isize)
                as *mut ::core::ffi::c_void;
            (*result).u.kid2 = *operandStack
                .offset((operandSP - 1) as isize)
                as *mut ::core::ffi::c_void;
            *operandStack
                .offset((operandSP - 2) as isize) = result;

            if (*state).treeDepth as usize == TREE_DEPTH_MAX as usize {
                ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
                return (FALSE) as BOOL;
            }
            (*state).treeDepth = (*state).treeDepth.wrapping_add(1);

            /*
             * Look at both alternates to see if there's a FLAT or a CLASS at
             * the start of each. If so, use a prerequisite match.
             */
            if (*((*result).kid as *mut RENode)).op as ::core::ffi::c_uint
                == REOP_FLAT as ::core::ffi::c_uint
                && (*((*result).u.kid2 as *mut RENode)).op as ::core::ffi::c_uint
                    == REOP_FLAT as ::core::ffi::c_uint
                && ((*state).flags as ::core::ffi::c_int & REG_FOLD as ::core::ffi::c_int)
                    == 0 as ::core::ffi::c_int
            {
                (*result).op = REOP_ALTPREREQ;
                (*result).u.altprereq.ch1 = (*((*result).kid as *mut RENode)).u.flat.chr;
                (*result).u.altprereq.ch2 = (*((*result).u.kid2 as *mut RENode)).u.flat.chr;
                /* ALTPREREQ, <end>, uch1, uch2, <next>, ...,
                                                JUMP, <end> ... ENDALT */
                (*state).progLength = (*state).progLength.wrapping_add(13 as size_t);
            } else if (*((*result).kid as *mut RENode)).op as ::core::ffi::c_uint
                == REOP_CLASS as ::core::ffi::c_uint
                && (*((*result).kid as *mut RENode)).u.ucclass.index < 256 as size_t
                && (*((*result).u.kid2 as *mut RENode)).op as ::core::ffi::c_uint
                    == REOP_FLAT as ::core::ffi::c_uint
                && ((*state).flags as ::core::ffi::c_int & REG_FOLD as ::core::ffi::c_int)
                    == 0 as ::core::ffi::c_int
            {
                (*result).op = REOP_ALTPREREQ2;
                (*result).u.altprereq.ch1 = (*((*result).u.kid2 as *mut RENode)).u.flat.chr;
                (*result).u.altprereq.ch2 = (*((*result).kid as *mut RENode)).u.ucclass.index as WCHAR;
                /* ALTPREREQ2, <end>, uch1, uch2, <next>, ...,
                                                JUMP, <end> ... ENDALT */
                (*state).progLength = (*state).progLength.wrapping_add(13 as size_t);
            } else if (*((*result).kid as *mut RENode)).op as ::core::ffi::c_uint
                == REOP_FLAT as ::core::ffi::c_uint
                && (*((*result).u.kid2 as *mut RENode)).op as ::core::ffi::c_uint
                    == REOP_CLASS as ::core::ffi::c_uint
                && (*((*result).u.kid2 as *mut RENode)).u.ucclass.index < 256 as size_t
                && ((*state).flags as ::core::ffi::c_int & REG_FOLD as ::core::ffi::c_int)
                    == 0 as ::core::ffi::c_int
            {
                (*result).op = REOP_ALTPREREQ2;
                (*result).u.altprereq.ch1 = (*((*result).kid as *mut RENode)).u.flat.chr;
                (*result).u.altprereq.ch2 =
                    (*((*result).u.kid2 as *mut RENode)).u.ucclass.index as WCHAR;
                /* ALTPREREQ2, <end>, uch1, uch2, <next>, ...,
                                              JUMP, <end> ... ENDALT */
                (*state).progLength = (*state).progLength.wrapping_add(13 as size_t);
            } else {
                /* ALT, <next>, ..., JUMP, <end> ... ENDALT */
                (*state).progLength = (*state).progLength.wrapping_add(7 as size_t);
            }
        }

        REOP_CONCAT => {
            result = *operandStack
                .offset((operandSP - 2) as isize);
            while !(*result).next.is_null() {
                result = (*result).next;
            }
            (*result).next = *operandStack
                .offset((operandSP - 1) as isize);
        }

        REOP_ASSERT | REOP_ASSERT_NOT | REOP_LPARENNON | REOP_LPAREN => {
            /* These should have been processed by a close paren. */
            ReportRegExpErrorHelper!(state, JSREPORT_ERROR, JSMSG_MISSING_PAREN,
                                    (*opData).errPos);
            return (FALSE) as BOOL;
        }

        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn FindParenCount(mut state: *mut CompilerState) -> UINT {
    let mut temp: CompilerState = core::mem::zeroed();
    let mut i: ::core::ffi::c_int = 0;
    if (*state).flags as ::core::ffi::c_int & JSREG_FIND_PAREN_COUNT != 0 {
        return OVERFLOW_VALUE;
    }
    temp = *state;
    temp.flags = (temp.flags as ::core::ffi::c_int | JSREG_FIND_PAREN_COUNT) as WORD;
    temp.cp = temp.cpbegin;
    temp.parenCount = 0 as size_t;
    temp.classCount = 0 as size_t;
    temp.progLength = 0 as size_t;
    temp.treeDepth = 0 as size_t;
    temp.classBitmapsMem = 0 as size_t;
    i = 0 as ::core::ffi::c_int;
    while i < (CLASS_CACHE_SIZE as i32) {
        temp.classCache[i as usize].start = ::core::ptr::null::<WCHAR>();
        i += 1;
    }
    if ParseRegExp(&raw mut temp) == 0 {
        (*state).flags = ((*state).flags as ::core::ffi::c_int | JSREG_FIND_PAREN_ERROR) as WORD;
        return OVERFLOW_VALUE;
    }
    return temp.parenCount as UINT;
}

unsafe extern "C" fn GetDecimalValue(
    mut c: WCHAR,
    mut max: UINT,
    mut findMax: Option<unsafe extern "C" fn(*mut CompilerState) -> UINT>,
    mut state: *mut CompilerState,
) -> UINT {
    let mut value: UINT = (JS7_UNDEC!(c)) as u32;
    let mut overflow: BOOL = (value > max
        && (findMax.is_none() || value > (findMax.unwrap_unchecked())(state))) as BOOL;

    /* The following restriction allows simpler overflow checks. */
    assert!(max <= (0 as UINT).wrapping_sub(1).wrapping_sub(9) / 10);
    while (*state).cp < (*state).cpend {
        c = *(*state).cp;
        if !JS7_ISDEC!(c) {
            break;
        }
        value = (10 as UINT)
            .wrapping_mul(value)
            .wrapping_add((JS7_UNDEC!(c)) as u32);
        if overflow == 0
            && value > max
            && (findMax.is_none() || value > (findMax.unwrap_unchecked())(state))
        {
            overflow = TRUE as BOOL;
        }
        (*state).cp = (*state).cp.offset(1);
    }
    return if overflow != 0 { OVERFLOW_VALUE } else { value };
}

unsafe extern "C" fn CalculateBitmapSize(
    state: *mut CompilerState,
    target: *mut RENode,
    mut src: *const WCHAR,
    end: *const WCHAR,
) -> BOOL {
    let mut max: UINT = 0;
    let mut inRange: BOOL = (FALSE) as BOOL;
    let mut c: WCHAR = 0;
    let mut rangeStart: WCHAR = 0;
    let mut n: UINT = 0;
    let mut digit: UINT = 0;
    let mut nDigits: UINT = 0;
    let mut i: UINT = 0;

    (*target).u.ucclass.bmsize = 0;
    (*target).u.ucclass.sense = (TRUE as u8);

    if src == end {
        return (TRUE) as BOOL;
    }

    if *src as i32 == '^' as i32 {
        src = src.offset(1);
        (*target).u.ucclass.sense = (FALSE as u8);
    }

    while src != end {
        let mut canStartRange: BOOL = (TRUE) as BOOL;
        let mut localMax: UINT = 0;

        match *src as i32 {
            92 => {
                src = src.offset(1);
                let fresh37 = src;
                src = src.offset(1);
                c = *fresh37;
                let mut lex_hex = false;
                match c as i32 {
                    98 => {
                        localMax = 0x8;
                    }
                    102 => {
                        localMax = 0xC;
                    }
                    110 => {
                        localMax = 0xA;
                    }
                    114 => {
                        localMax = 0xD;
                    }
                    116 => {
                        localMax = 0x9;
                    }
                    118 => {
                        localMax = 0xB;
                    }
                    99 => {
                        if src < end && (RE_IS_LETTER!(*src) != false) {
                            let fresh38 = src;
                            src = src.offset(1);
                            localMax = (*fresh38 as UINT) & 0x1F;
                        } else {
                            src = src.offset(-1);
                            localMax = '\\' as UINT;
                        }
                    }
                    120 => {
                        nDigits = 2;
                        lex_hex = true;
                    }
                    117 => {
                        nDigits = 4;
                        lex_hex = true;
                    }
                    100 => {
                        canStartRange = (FALSE) as BOOL;
                        if inRange != 0 {
                            JS_ReportErrorNumber!(
                                (*state).context,
                                js_GetErrorMessage,
                                core::ptr::null_mut(),
                                JSMSG_BAD_CLASS_RANGE,
                            );
                            return (FALSE) as BOOL;
                        }
                        localMax = '9' as UINT;
                    }
                    68 | 115 | 83 | 119 | 87 => {
                        canStartRange = (FALSE) as BOOL;
                        if inRange != 0 {
                            JS_ReportErrorNumber!(
                                (*state).context,
                                js_GetErrorMessage,
                                core::ptr::null_mut(),
                                JSMSG_BAD_CLASS_RANGE,
                            );
                            return (FALSE) as BOOL;
                        }
                        max = 65535;
                        localMax = 0;
                    }
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 => {
                        n = JS7_UNDEC!(c) as UINT;
                        c = *src;
                        if ('0' as i32 <= (c as i32)) && ((c as i32) <= ('7' as i32)) {
                            src = src.offset(1);
                            n = 8 * n + (JS7_UNDEC!(c) as UINT);
                            c = *src;
                            if ('0' as i32 <= (c as i32)) && ((c as i32) <= ('7' as i32)) {
                                src = src.offset(1);
                                i = 8 * n + (JS7_UNDEC!(c) as UINT);
                                if i <= 0o377 {
                                    n = i;
                                } else {
                                    src = src.offset(-1);
                                }
                            }
                        }
                        localMax = n;
                    }
                    _ => {
                        localMax = c as UINT;
                    }
                }
                if lex_hex {
                    n = 0;
                    i = 0;
                    while (i < nDigits) && (src < end) {
                        let fresh39 = src;
                        src = src.offset(1);
                        c = *fresh39;
                        if isASCIIHexDigit(c, core::ptr::addr_of_mut!(digit)) == 0 {
                            src = src.offset(-((i + 1) as isize));
                            n = '\\' as UINT;
                            break;
                        }
                        n = (n << 4) | digit;
                        i = i + 1;
                    }
                    localMax = n;
                }
            }
            _ => {
                let fresh40 = src;
                src = src.offset(1);
                localMax = *fresh40 as UINT;
            }
        }

        if inRange != 0 {
            /* Throw a SyntaxError here, per ECMA-262, 15.10.2.15. */
            if (rangeStart as UINT) > localMax {
                JS_ReportErrorNumber!(
                    (*state).context,
                    js_GetErrorMessage,
                    core::ptr::null_mut(),
                    JSMSG_BAD_CLASS_RANGE,
                );
                return (FALSE) as BOOL;
            }
            inRange = (FALSE) as BOOL;
        } else {
            if canStartRange != 0 && src < end.offset(-(1 as isize)) {
                if *src as i32 == '-' as i32 {
                    src = src.offset(1);
                    inRange = (TRUE) as BOOL;
                    rangeStart = localMax as WCHAR;
                    continue;
                }
            }
            if ((*state).flags as UINT) & REG_FOLD != 0 {
                rangeStart = localMax as WCHAR;
            }
        }

        if ((*state).flags as UINT) & REG_FOLD != 0 {
            let mut maxch: WCHAR = localMax as WCHAR;
            i = rangeStart as UINT;
            while i <= localMax {
                let mut uch: WCHAR = 0;
                let mut dch: WCHAR = 0;
                uch = towupper(i as wint_t) as WCHAR;
                dch = towlower(i as wint_t) as WCHAR;
                if (maxch as i32) < (uch as i32) {
                    maxch = uch;
                }
                if (maxch as i32) < (dch as i32) {
                    maxch = dch;
                }
                i = i.wrapping_add(1);
            }
            localMax = maxch as UINT;
        }

        if localMax > max {
            max = localMax;
        }
    }

    (*target).u.ucclass.bmsize = max as WORD;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ParseMinMaxQuantifier(
    mut state: *mut CompilerState,
    mut ignoreValues: BOOL,
) -> INT {
    let mut min: UINT = 0;
    let mut max: UINT = 0;
    let mut c: WCHAR = 0;
    let errp: *const WCHAR = (*state).cp;
    (*state).cp = (*state).cp.offset(1);

    c = *(*state).cp;
    if JS7_ISDEC!(c) != false {
        (*state).cp = (*state).cp.offset(1);
        min = GetDecimalValue(c, 0xFFFF as UINT, None, state);
        c = *(*state).cp;

        if ignoreValues == 0 && min == (OVERFLOW_VALUE as UINT) {
            return JSMSG_MIN_TOO_BIG;
        }

        if (c as ::core::ffi::c_int) == (',' as ::core::ffi::c_int) {
            (*state).cp = (*state).cp.offset(1);
            c = *(*state).cp;
            if JS7_ISDEC!(c) != false {
                (*state).cp = (*state).cp.offset(1);
                max = GetDecimalValue(c, 0xFFFF as UINT, None, state);
                c = *(*state).cp;
                if ignoreValues == 0 && max == (OVERFLOW_VALUE as UINT) {
                    return JSMSG_MAX_TOO_BIG;
                }
                if ignoreValues == 0 && min > max {
                    return JSMSG_OUT_OF_ORDER;
                }
            } else {
                max = (-(1 as ::core::ffi::c_int)) as UINT;
            }
        } else {
            max = min;
        }

        if (c as ::core::ffi::c_int) == ('}' as ::core::ffi::c_int) {
            (*state).result = NewRENode(state, REOP_QUANT);
            if (*state).result.is_null() {
                return JSMSG_OUT_OF_MEMORY;
            }
            (*(*state).result).u.range.min = min;
            (*(*state).result).u.range.max = max;
            /*
             * QUANT, <min>, <max>, <next> ... <ENDCHILD>
             * where <max> is written as compact(max+1) to make
             * (UINT)-1 sentinel to occupy 1 byte, not width_of(max)+1.
             */
            (*state).progLength = (*state).progLength.wrapping_add(
                (1 as size_t)
                    .wrapping_add(GetCompactIndexWidth(min as size_t))
                    .wrapping_add(GetCompactIndexWidth(
                        max.wrapping_add(1 as UINT) as size_t,
                    ))
                    .wrapping_add(3 as size_t),
            );
            return 0;
        }
    }

    (*state).cp = errp as *mut WCHAR;
    return -(1 as INT);
}

unsafe extern "C" fn ParseQuantifier(state: *mut CompilerState) -> BOOL {
    let mut term: *mut RENode = core::ptr::null_mut::<RENode>();
    term = (*state).result;
    'quantifier: {
        if (*state).cp < (*state).cpend {
            // switch (*state->cp)
            match *(*state).cp as i32 {
                43 => {
                    // case '+':
                    (*state).result = NewRENode(state, REOP_QUANT);
                    if (*state).result.is_null() {
                        return (FALSE) as BOOL;
                    }
                    (*(*state).result).u.range.min = 1 as UINT;
                    (*(*state).result).u.range.max = (-(1 as i32)) as UINT;
                    // <PLUS>, <next> ... <ENDCHILD>
                    (*state).progLength = (*state).progLength.wrapping_add(4 as size_t);
                    break 'quantifier;
                }
                42 => {
                    // case '*':
                    (*state).result = NewRENode(state, REOP_QUANT);
                    if (*state).result.is_null() {
                        return (FALSE) as BOOL;
                    }
                    (*(*state).result).u.range.min = 0 as UINT;
                    (*(*state).result).u.range.max = (-(1 as i32)) as UINT;
                    // <STAR>, <next> ... <ENDCHILD>
                    (*state).progLength = (*state).progLength.wrapping_add(4 as size_t);
                    break 'quantifier;
                }
                63 => {
                    // case '?':
                    (*state).result = NewRENode(state, REOP_QUANT);
                    if (*state).result.is_null() {
                        return (FALSE) as BOOL;
                    }
                    (*(*state).result).u.range.min = 0 as UINT;
                    (*(*state).result).u.range.max = 1 as UINT;
                    // <OPT>, <next> ... <ENDCHILD>
                    (*state).progLength = (*state).progLength.wrapping_add(4 as size_t);
                    break 'quantifier;
                }
                123 => {
                    // case '{': /* balance '}' */
                    let mut err: INT;
                    err = ParseMinMaxQuantifier(state, (FALSE) as BOOL);
                    if err == 0 {
                        break 'quantifier;
                    }
                    if err == -(1 as i32) {
                        return (TRUE) as BOOL;
                    }

                    ReportRegExpErrorHelper!(state, JSREPORT_ERROR, err, core::ptr::null_mut::<u16>());
                    return (FALSE) as BOOL;
                }
                _ => {}
            }
        }
        return (TRUE) as BOOL;
    }

    // quantifier:
    if (*state).treeDepth as usize == TREE_DEPTH_MAX {
        ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
        return (FALSE) as BOOL;
    }

    (*state).treeDepth = (*state).treeDepth.wrapping_add(1);
    (*state).cp = (*state).cp.offset(1);
    (*(*state).result).kid = term as *mut core::ffi::c_void;
    if (*state).cp < (*state).cpend && *(*state).cp as i32 == '?' as i32 {
        (*state).cp = (*state).cp.offset(1);
        (*(*state).result).u.range.greedy = FALSE as JSPackedBool;
    } else {
        (*(*state).result).u.range.greedy = TRUE as JSPackedBool;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ParseTerm(state: *mut CompilerState) -> BOOL {
    let mut c: WCHAR = *(*state).cp;
    (*state).cp = (*state).cp.offset(1);
    let mut nDigits: UINT = 0;
    let mut num: UINT = 0;
    let mut tmp: UINT = 0;
    let mut n: UINT = 0;
    let mut i: UINT = 0;
    let mut termStart: *const WCHAR = core::ptr::null();
    // at: 0 = outer switch, 1 = inner escape switch, 2 = doOctal, 3 = doFlat,
    // 4 = lexHex, 5 = doSimple, 6 = asFlat, 7 = class '[', 8 = inner default,
    // 9 = tail (return ParseQuantifier), 10 = '*'/'+'/'?' error
    let mut at: u8 = 0;
    'sm: loop {
        match at {
            0 => {
                match c as i32 {
                    94 => {
                        (*state).result = NewRENode(state, REOP_BOL);
                        if (*state).result.is_null() {
                            return (FALSE) as BOOL;
                        }
                        (*state).progLength = (*state).progLength.wrapping_add(1);
                        return (TRUE) as BOOL;
                    }
                    36 => {
                        (*state).result = NewRENode(state, REOP_EOL);
                        if (*state).result.is_null() {
                            return (FALSE) as BOOL;
                        }
                        (*state).progLength = (*state).progLength.wrapping_add(1);
                        return (TRUE) as BOOL;
                    }
                    92 => {
                        if (*state).cp >= (*state).cpend {
                            ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_TRAILING_SLASH);
                            return (FALSE) as BOOL;
                        }
                        let fresh = (*state).cp;
                        (*state).cp = (*state).cp.offset(1);
                        c = *fresh;
                        at = 1;
                        continue 'sm;
                    }
                    91 => {
                        at = 7;
                        continue 'sm;
                    }
                    46 => {
                        (*state).result = NewRENode(state, REOP_DOT);
                        at = 5;
                        continue 'sm;
                    }
                    123 => {
                        let errp: *const WCHAR = (*state).cp;
                        (*state).cp = (*state).cp.offset(-1);
                        let err: INT = ParseMinMaxQuantifier(state, (TRUE) as BOOL);
                        (*state).cp = errp;
                        if err < 0 {
                            at = 6;
                            continue 'sm;
                        }
                        at = 10;
                        continue 'sm;
                    }
                    42 | 43 | 63 => {
                        at = 10;
                        continue 'sm;
                    }
                    _ => {
                        at = 6;
                        continue 'sm;
                    }
                }
            }
            1 => {
                match c as i32 {
                    98 => {
                        // 'b'
                        (*state).result = NewRENode(state, REOP_WBDRY);
                        if (*state).result.is_null() {
                            return (FALSE) as BOOL;
                        }
                        (*state).progLength = (*state).progLength.wrapping_add(1);
                        return (TRUE) as BOOL;
                    }
                    66 => {
                        // 'B'
                        (*state).result = NewRENode(state, REOP_WNONBDRY);
                        if (*state).result.is_null() {
                            return (FALSE) as BOOL;
                        }
                        (*state).progLength = (*state).progLength.wrapping_add(1);
                        return (TRUE) as BOOL;
                    }
                    48 => {
                        // '0'
                        WARN!("non-octal digit in an escape sequence that doesn't match a back-reference\n");
                        at = 2;
                        continue 'sm;
                    }
                    49..=57 => {
                        // '1'..'9'
                        termStart = (*state).cp.offset(-(1 as isize));
                        num = GetDecimalValue(
                            c,
                            (*state).parenCount as UINT,
                            Some(FindParenCount as unsafe extern "C" fn(*mut CompilerState) -> UINT),
                            state,
                        );
                        if ((*state).flags as i32 & JSREG_FIND_PAREN_ERROR) != 0 {
                            return (FALSE) as BOOL;
                        }
                        if num == OVERFLOW_VALUE {
                            WARN!("back-reference exceeds number of capturing parentheses\n");
                            (*state).cp = termStart;
                            if (c as i32) >= ('8' as i32) {
                                c = '\\' as WCHAR;
                                at = 6;
                                continue 'sm;
                            }
                            at = 2;
                            continue 'sm;
                        }
                        assert!(1 <= num && num <= 0x10000);
                        (*state).result = NewRENode(state, REOP_BACKREF);
                        if (*state).result.is_null() {
                            return (FALSE) as BOOL;
                        }
                        (*(*state).result).u.parenIndex = (num - 1) as size_t;
                        (*state).progLength = (*state).progLength.wrapping_add(
                            1
                                + GetCompactIndexWidth((*(*state).result).u.parenIndex),
                        );
                        at = 9;
                        continue 'sm;
                    }
                    102 => {
                        // 'f'
                        c = 0xC;
                        at = 3;
                        continue 'sm;
                    }
                    110 => {
                        // 'n'
                        c = 0xA;
                        at = 3;
                        continue 'sm;
                    }
                    114 => {
                        // 'r'
                        c = 0xD;
                        at = 3;
                        continue 'sm;
                    }
                    116 => {
                        // 't'
                        c = 0x9;
                        at = 3;
                        continue 'sm;
                    }
                    118 => {
                        // 'v'
                        c = 0xB;
                        at = 3;
                        continue 'sm;
                    }
                    99 => {
                        // 'c'
                        if (*state).cp < (*state).cpend && RE_IS_LETTER!(*(*state).cp) {
                            let fresh = (*state).cp;
                            (*state).cp = (*state).cp.offset(1);
                            c = ((*fresh) & 0x1F) as WCHAR;
                        } else {
                            (*state).cp = (*state).cp.offset(-1);
                            c = '\\' as WCHAR;
                        }
                        at = 3;
                        continue 'sm;
                    }
                    120 => {
                        // 'x'
                        nDigits = 2;
                        at = 4;
                        continue 'sm;
                    }
                    117 => {
                        // 'u'
                        nDigits = 4;
                        at = 4;
                        continue 'sm;
                    }
                    100 => {
                        // 'd'
                        (*state).result = NewRENode(state, REOP_DIGIT);
                        at = 5;
                        continue 'sm;
                    }
                    68 => {
                        // 'D'
                        (*state).result = NewRENode(state, REOP_NONDIGIT);
                        at = 5;
                        continue 'sm;
                    }
                    115 => {
                        // 's'
                        (*state).result = NewRENode(state, REOP_SPACE);
                        at = 5;
                        continue 'sm;
                    }
                    83 => {
                        // 'S'
                        (*state).result = NewRENode(state, REOP_NONSPACE);
                        at = 5;
                        continue 'sm;
                    }
                    119 => {
                        // 'w'
                        (*state).result = NewRENode(state, REOP_ALNUM);
                        at = 5;
                        continue 'sm;
                    }
                    87 => {
                        // 'W'
                        (*state).result = NewRENode(state, REOP_NONALNUM);
                        at = 5;
                        continue 'sm;
                    }
                    _ => {
                        at = 8;
                        continue 'sm;
                    }
                }
            }
            2 => {
                // doOctal
                num = 0;
                while (*state).cp < (*state).cpend {
                    c = *(*state).cp;
                    if ((c as i32) < ('0' as i32)) || (('7' as i32) < (c as i32)) {
                        break;
                    }
                    (*state).cp = (*state).cp.offset(1);
                    tmp = 8 * num + (JS7_UNDEC!(c) as UINT);
                    if tmp > 0o377 {
                        break;
                    }
                    num = tmp;
                }
                c = num as WCHAR;
                at = 3;
                continue 'sm;
            }
            3 => {
                // doFlat
                (*state).result = NewRENode(state, REOP_FLAT);
                if (*state).result.is_null() {
                    return (FALSE) as BOOL;
                }
                (*(*state).result).u.flat.chr = c;
                (*(*state).result).u.flat.length = 1;
                (*state).progLength = (*state).progLength.wrapping_add(3);
                at = 9;
                continue 'sm;
            }
            4 => {
                // lexHex
                n = 0;
                i = 0;
                while i < nDigits && (*state).cp < (*state).cpend {
                    let mut digit: UINT = 0;
                    let fresh = (*state).cp;
                    (*state).cp = (*state).cp.offset(1);
                    c = *fresh;
                    if isASCIIHexDigit(c, core::ptr::addr_of_mut!(digit)) == 0 {
                        (*state).cp =
                            (*state).cp.offset(-((i + 2) as isize));
                        let fresh2 = (*state).cp;
                        (*state).cp = (*state).cp.offset(1);
                        n = *fresh2 as UINT;
                        break;
                    }
                    n = (n << 4) | digit;
                    i = i.wrapping_add(1);
                }
                c = n as WCHAR;
                at = 3;
                continue 'sm;
            }
            5 => {
                // doSimple
                if (*state).result.is_null() {
                    return (FALSE) as BOOL;
                }
                (*state).progLength = (*state).progLength.wrapping_add(1);
                at = 9;
                continue 'sm;
            }
            6 => {
                // asFlat
                (*state).result = NewRENode(state, REOP_FLAT);
                if (*state).result.is_null() {
                    return (FALSE) as BOOL;
                }
                (*(*state).result).u.flat.chr = c;
                (*(*state).result).u.flat.length = 1;
                (*(*state).result).kid =
                    (*state).cp.offset(-(1 as isize)) as *mut ::core::ffi::c_void;
                (*state).progLength = (*state).progLength.wrapping_add(3);
                at = 9;
                continue 'sm;
            }
            7 => {
                // class '['
                (*state).result = NewRENode(state, REOP_CLASS);
                if (*state).result.is_null() {
                    return (FALSE) as BOOL;
                }
                termStart = (*state).cp;
                (*(*state).result).u.ucclass.startIndex =
                    termStart.offset_from((*state).cpbegin) as size_t;
                loop {
                    if (*state).cp == (*state).cpend {
                        ReportRegExpErrorHelper!(
                            state,
                            JSREPORT_ERROR,
                            JSMSG_UNTERM_CLASS,
                            termStart,
                        );
                        return (FALSE) as BOOL;
                    }
                    if *(*state).cp == ('\\' as WCHAR) {
                        (*state).cp = (*state).cp.offset(1);
                        if (*state).cp != (*state).cpend {
                            (*state).cp = (*state).cp.offset(1);
                        }
                        continue;
                    }
                    if *(*state).cp == (']' as WCHAR) {
                        (*(*state).result).u.ucclass.kidlen =
                            (*state).cp.offset_from(termStart) as size_t;
                        break;
                    }
                    (*state).cp = (*state).cp.offset(1);
                }
                'claim_blk: {
                    i = 0;
                    while i < (CLASS_CACHE_SIZE as UINT) {
                        if (*state).classCache[i as usize].start.is_null() {
                            (*state).classCache[i as usize].start = termStart;
                            (*state).classCache[i as usize].length =
                                (*(*state).result).u.ucclass.kidlen;
                            (*state).classCache[i as usize].index = (*state).classCount;
                            break;
                        }
                        if (*state).classCache[i as usize].length
                            == (*(*state).result).u.ucclass.kidlen
                        {
                            n = 0;
                            loop {
                                if (n as size_t) == (*state).classCache[i as usize].length {
                                    (*(*state).result).u.ucclass.index =
                                        (*state).classCache[i as usize].index;
                                    break 'claim_blk;
                                }
                                if (*(*state).classCache[i as usize].start.offset(n as isize)
                                    as i32)
                                    != (*termStart.offset(n as isize) as i32)
                                {
                                    break;
                                }
                                n = n.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    let fresh3 = (*state).classCount;
                    (*state).classCount = (*state).classCount.wrapping_add(1);
                    (*(*state).result).u.ucclass.index = fresh3;
                }
                // claim:
                let fresh4 = (*state).cp;
                (*state).cp = (*state).cp.offset(1);
                if CalculateBitmapSize(state, (*state).result, termStart, fresh4) == 0 {
                    return (FALSE) as BOOL;
                }
                n = (((*(*state).result).u.ucclass.bmsize >> 3)
                    + 1) as UINT;
                if (n as size_t) > (CLASS_BITMAPS_MEM_LIMIT as size_t - (*state).classBitmapsMem) {
                    ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
                    return (FALSE) as BOOL;
                }
                (*state).classBitmapsMem = (*state).classBitmapsMem.wrapping_add(n as size_t);
                (*state).progLength = (*state).progLength.wrapping_add(
                    1
                        + GetCompactIndexWidth((*(*state).result).u.ucclass.index),
                );
                at = 9;
                continue 'sm;
            }
            8 => {
                // inner default (IdentityEscape)
                (*state).result = NewRENode(state, REOP_FLAT);
                if (*state).result.is_null() {
                    return (FALSE) as BOOL;
                }
                (*(*state).result).u.flat.chr = c;
                (*(*state).result).u.flat.length = 1;
                (*(*state).result).kid =
                    (*state).cp.offset(-(1 as isize)) as *mut ::core::ffi::c_void;
                (*state).progLength = (*state).progLength.wrapping_add(3);
                at = 9;
                continue 'sm;
            }
            10 => {
                // '*', '+', '?' (and '{' that is not a valid quantifier)
                ReportRegExpErrorHelper!(
                    state,
                    JSREPORT_ERROR,
                    JSMSG_BAD_QUANTIFIER,
                    (*state).cp.offset(-(1 as isize)),
                );
                return (FALSE) as BOOL;
            }
            9 => {
                return ParseQuantifier(state);
            }
            _ => break 'sm,
        }
    }
    0
}

unsafe extern "C" fn ParseRegExp(state: *mut CompilerState) -> BOOL {
    let mut parenIndex: size_t = 0;
    let mut operand: *mut RENode = core::ptr::null_mut();
    let mut operatorStack: *mut REOpData = core::ptr::null_mut();
    let mut operandStack: *mut *mut RENode = core::ptr::null_mut();
    let mut op: REOp = REOP_EMPTY;
    let mut i: INT = 0;
    let mut result: BOOL = (FALSE) as BOOL;

    let mut operatorSP: INT = 0;
    let mut operatorStackSize: INT = INITIAL_STACK_SIZE;
    let mut operandSP: INT = 0;
    let mut operandStackSize: INT = INITIAL_STACK_SIZE;

    /* Watch out for empty regexp */
    if (*state).cp == (*state).cpend {
        (*state).result = NewRENode(state, REOP_EMPTY);
        return ((*state).result != core::ptr::null_mut()) as BOOL;
    }

    operatorStack = heap_alloc(
        core::mem::size_of::<REOpData>() as size_t * (operatorStackSize as size_t),
    ) as *mut REOpData;
    if operatorStack.is_null() {
        return (FALSE) as BOOL;
    }

    operandStack = heap_alloc(
        core::mem::size_of::<*mut RENode>() as size_t * (operandStackSize as size_t),
    ) as *mut *mut RENode;

    'out: {
        if operandStack.is_null() {
            break 'out;
        }

        let mut at: u8 = 0;
        'disp: loop {
            match at {
                0 => {
                    /* top of for(;;) body */
                    parenIndex = (*state).parenCount;
                    if (*state).cp == (*state).cpend {
                        /*
                         * If we are at the end of the regexp and we're short one or more
                         * operands, the regexp must have the form /x|/ or some such, with
                         * left parentheses making us short more than one operand.
                         */
                        if operatorSP >= operandSP {
                            operand = NewRENode(state, REOP_EMPTY);
                            if operand.is_null() {
                                break 'out;
                            }
                            at = 1;
                            continue 'disp;
                        }
                    } else {
                        match *(*state).cp as ::core::ffi::c_int {
                            40 => {
                                /* '(' */
                                (*state).cp = (*state).cp.offset(1);
                                if (*state).cp.offset(1 as isize) < (*state).cpend
                                    && *(*state).cp as ::core::ffi::c_int == '?' as ::core::ffi::c_int
                                    && (*(*state).cp.offset(1 as isize)
                                        as ::core::ffi::c_int
                                        == '=' as ::core::ffi::c_int
                                        || *(*state).cp.offset(1 as isize)
                                            as ::core::ffi::c_int
                                            == '!' as ::core::ffi::c_int
                                        || *(*state).cp.offset(1 as isize)
                                            as ::core::ffi::c_int
                                            == ':' as ::core::ffi::c_int)
                                {
                                    match *(*state).cp.offset(1 as isize)
                                        as ::core::ffi::c_int
                                    {
                                        61 => {
                                            op = REOP_ASSERT;
                                            /* ASSERT, <next>, ... ASSERTTEST */
                                            (*state).progLength += 4 as size_t;
                                        }
                                        33 => {
                                            op = REOP_ASSERT_NOT;
                                            /* ASSERTNOT, <next>, ... ASSERTNOTTEST */
                                            (*state).progLength += 4 as size_t;
                                        }
                                        _ => {
                                            op = REOP_LPARENNON;
                                        }
                                    }
                                    (*state).cp = (*state).cp.offset(2 as isize);
                                } else {
                                    op = REOP_LPAREN;
                                    /* LPAREN, <index>, ... RPAREN, <index> */
                                    (*state).progLength += (2 as size_t)
                                        * ((1 as size_t)
                                            + GetCompactIndexWidth(parenIndex));
                                    (*state).parenCount += 1;
                                    if (*state).parenCount == 65535 as size_t {
                                        ReportRegExpError!(
                                            state,
                                            JSREPORT_ERROR,
                                            JSMSG_TOO_MANY_PARENS,
                                        );
                                        break 'out;
                                    }
                                }
                                at = 3;
                                continue 'disp;
                            }
                            41 => {
                                /* ')' */
                                /*
                                 * If there's no stacked open parenthesis, throw syntax error.
                                 */
                                i = operatorSP - 1;
                                loop {
                                    if i < 0 {
                                        ReportRegExpError!(
                                            state,
                                            JSREPORT_ERROR,
                                            JSMSG_UNMATCHED_RIGHT_PAREN,
                                        );
                                        break 'out;
                                    }
                                    if (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                        == REOP_ASSERT as ::core::ffi::c_uint
                                        || (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                            == REOP_ASSERT_NOT as ::core::ffi::c_uint
                                        || (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                            == REOP_LPARENNON as ::core::ffi::c_uint
                                        || (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                            == REOP_LPAREN as ::core::ffi::c_uint
                                    {
                                        break;
                                    }
                                    i -= 1;
                                }
                                /* FALL THROUGH */
                                operand = NewRENode(state, REOP_EMPTY);
                                if operand.is_null() {
                                    break 'out;
                                }
                                at = 1;
                                continue 'disp;
                            }
                            124 => {
                                /* '|' */
                                /* Expected an operand before these, so make an empty one */
                                operand = NewRENode(state, REOP_EMPTY);
                                if operand.is_null() {
                                    break 'out;
                                }
                                at = 1;
                                continue 'disp;
                            }
                            _ => {
                                /* default */
                                if ParseTerm(state) == 0 {
                                    break 'out;
                                }
                                operand = (*state).result;
                                at = 1;
                                continue 'disp;
                            }
                        }
                    }
                    at = 2;
                    continue 'disp;
                }
                1 => {
                    /* pushOperand: */
                    if operandSP == operandStackSize {
                        let mut tmp: *mut *mut RENode = core::ptr::null_mut();
                        operandStackSize += operandStackSize;
                        tmp = heap_realloc(
                            operandStack as *mut ::core::ffi::c_void,
                            core::mem::size_of::<*mut RENode>() as size_t
                                * (operandStackSize as size_t),
                        ) as *mut *mut RENode;
                        if tmp.is_null() {
                            break 'out;
                        }
                        operandStack = tmp;
                    }
                    *operandStack.offset(operandSP as isize) = operand;
                    operandSP += 1;
                    at = 2;
                    continue 'disp;
                }
                2 => {
                    /* restartOperator: */
                    if (*state).cp == (*state).cpend {
                        while operatorSP != 0 {
                            operatorSP -= 1;
                            if ProcessOp(
                                state,
                                operatorStack.offset(operatorSP as isize),
                                operandStack,
                                operandSP,
                            ) == 0
                            {
                                break 'out;
                            }
                            operandSP -= 1;
                        }
                        assert!(operandSP == 1);
                        (*state).result = *operandStack.offset(0 as isize);
                        result = (TRUE) as BOOL;
                        break 'out;
                    }

                    match *(*state).cp as ::core::ffi::c_int {
                        124 => {
                            /* '|' */
                            /* Process any stacked 'concat' operators */
                            (*state).cp = (*state).cp.offset(1);
                            while operatorSP != 0
                                && (*operatorStack.offset((operatorSP - 1) as isize)).op
                                    as ::core::ffi::c_uint
                                    == REOP_CONCAT as ::core::ffi::c_uint
                            {
                                operatorSP -= 1;
                                if ProcessOp(
                                    state,
                                    operatorStack.offset(operatorSP as isize),
                                    operandStack,
                                    operandSP,
                                ) == 0
                                {
                                    break 'out;
                                }
                                operandSP -= 1;
                            }
                            op = REOP_ALT;
                            at = 3;
                            continue 'disp;
                        }
                        41 => {
                            /* ')' */
                            /*
                             * If there's no stacked open parenthesis, throw syntax error.
                             */
                            i = operatorSP - 1;
                            loop {
                                if i < 0 {
                                    ReportRegExpError!(
                                        state,
                                        JSREPORT_ERROR,
                                        JSMSG_UNMATCHED_RIGHT_PAREN,
                                    );
                                    break 'out;
                                }
                                if (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                    == REOP_ASSERT as ::core::ffi::c_uint
                                    || (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                        == REOP_ASSERT_NOT as ::core::ffi::c_uint
                                    || (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                        == REOP_LPARENNON as ::core::ffi::c_uint
                                    || (*operatorStack.offset(i as isize)).op as ::core::ffi::c_uint
                                        == REOP_LPAREN as ::core::ffi::c_uint
                                {
                                    break;
                                }
                                i -= 1;
                            }
                            (*state).cp = (*state).cp.offset(1);

                            /* Process everything on the stack until the open parenthesis. */
                            loop {
                                assert!(operatorSP != 0);
                                operatorSP -= 1;
                                match ((*operatorStack.offset(operatorSP as isize)).op as ::core::ffi::c_uint) as i32 {
                                    REOP_ASSERT
                                    | REOP_ASSERT_NOT
                                    | REOP_LPAREN => {
                                        operand = NewRENode(
                                            state,
                                            (*operatorStack.offset(operatorSP as isize)).op,
                                        );
                                        if operand.is_null() {
                                            break 'out;
                                        }
                                        (*operand).u.parenIndex =
                                            (*operatorStack.offset(operatorSP as isize)).parenIndex;
                                        assert!(operandSP != 0);
                                        (*operand).kid = *operandStack
                                            .offset((operandSP - 1) as isize)
                                            as *mut ::core::ffi::c_void;
                                        *operandStack
                                            .offset((operandSP - 1) as isize) = operand;
                                        if (*state).treeDepth == TREE_DEPTH_MAX as size_t {
                                            ReportRegExpError!(
                                                state,
                                                JSREPORT_ERROR,
                                                JSMSG_REGEXP_TOO_COMPLEX,
                                            );
                                            break 'out;
                                        }
                                        (*state).treeDepth += 1;
                                        /* FALL THROUGH into the FACT_0056 case */
                                        (*state).result =
                                            *operandStack.offset((operandSP - 1) as isize);
                                        if ParseQuantifier(state) == 0 {
                                            break 'out;
                                        }
                                        *operandStack
                                            .offset((operandSP - 1) as isize) =
                                            (*state).result;
                                        at = 2;
                                        continue 'disp;
                                    }
                                    REOP_LPARENNON => {
                                        (*state).result =
                                            *operandStack.offset((operandSP - 1) as isize);
                                        if ParseQuantifier(state) == 0 {
                                            break 'out;
                                        }
                                        *operandStack
                                            .offset((operandSP - 1) as isize) =
                                            (*state).result;
                                        at = 2;
                                        continue 'disp;
                                    }
                                    _ => {
                                        if ProcessOp(
                                            state,
                                            operatorStack.offset(operatorSP as isize),
                                            operandStack,
                                            operandSP,
                                        ) == 0
                                        {
                                            break 'out;
                                        }
                                        operandSP -= 1;
                                    }
                                }
                            }
                        }
                        123 => {
                            /* '{' */
                            let errp: *const WCHAR = (*state).cp;

                            if ParseMinMaxQuantifier(state, (TRUE) as BOOL)
                                < 0
                            {
                                /*
                                 * This didn't even scan correctly as a quantifier, so we should
                                 * treat it as flat.
                                 */
                                op = REOP_CONCAT;
                                at = 3;
                                continue 'disp;
                            }

                            (*state).cp = errp;
                            /* FALL THROUGH */
                            ReportRegExpErrorHelper!(
                                state,
                                JSREPORT_ERROR,
                                JSMSG_BAD_QUANTIFIER,
                                (*state).cp,
                            );
                            result = (FALSE) as BOOL;
                            break 'out;
                        }
                        43 | 42 | 63 => {
                            /* '+' '*' '?' */
                            ReportRegExpErrorHelper!(
                                state,
                                JSREPORT_ERROR,
                                JSMSG_BAD_QUANTIFIER,
                                (*state).cp,
                            );
                            result = (FALSE) as BOOL;
                            break 'out;
                        }
                        _ => {
                            /* Anything else is the start of the next term. */
                            op = REOP_CONCAT;
                            at = 3;
                            continue 'disp;
                        }
                    }
                }
                3 => {
                    /* pushOperator: */
                    if operatorSP == operatorStackSize {
                        let mut tmp_0: *mut REOpData = core::ptr::null_mut();
                        operatorStackSize += operatorStackSize;
                        tmp_0 = heap_realloc(
                            operatorStack as *mut ::core::ffi::c_void,
                            core::mem::size_of::<REOpData>() as size_t
                                * (operatorStackSize as size_t),
                        ) as *mut REOpData;
                        if tmp_0.is_null() {
                            break 'out;
                        }
                        operatorStack = tmp_0;
                    }
                    (*operatorStack.offset(operatorSP as isize)).op = op;
                    (*operatorStack.offset(operatorSP as isize)).errPos = (*state).cp;
                    let fresh_sp = operatorSP;
                    operatorSP += 1;
                    (*operatorStack.offset(fresh_sp as isize)).parenIndex = parenIndex;
                    /* end of for(;;) body: loop back to the top */
                    at = 0;
                    continue 'disp;
                }
                _ => {
                    break 'out;
                }
            }
        }
    }

    /* out: */
    heap_free(operatorStack as *mut ::core::ffi::c_void);
    heap_free(operandStack as *mut ::core::ffi::c_void);
    return result;
}

unsafe extern "C" fn PushBackTrackState(gData: *mut REGlobalData, op: REOp, target: *mut jsbytecode, x: *mut match_state_t, cp: *const WCHAR, parenIndex: size_t, parenCount: size_t) -> *mut REBackTrackData {
    let mut i: size_t = 0;
    let mut result: *mut REBackTrackData = ((*gData).backTrackSP as *mut u8).add((*gData).cursz) as *mut REBackTrackData;
    let sz: size_t = core::mem::size_of::<REBackTrackData>()
        + (*gData).stateStackTop * core::mem::size_of::<REProgState>()
        + parenCount * core::mem::size_of::<RECapture>();

    let btsize: ptrdiff_t = (*gData).backTrackStackSize as ptrdiff_t;
    let mut btincr: ptrdiff_t = (result as *mut u8).offset(sz as isize)
        .offset_from(((*gData).backTrackStack as *mut u8).offset(btsize as isize)) as ptrdiff_t;

    JS_COUNT_OPERATION!((*gData).cx, JSOW_JUMP * (1 + parenCount));
    if btincr > 0 {
        let offset: ptrdiff_t = (result as *mut u8).offset_from((*gData).backTrackStack as *mut u8) as ptrdiff_t;

        JS_COUNT_OPERATION!((*gData).cx, JSOW_ALLOCATION);
        btincr = ((btincr + btsize - 1) / btsize) * btsize;
        (*gData).backTrackStack = heap_pool_grow(
            (*gData).pool,
            (*gData).backTrackStack as *mut core::ffi::c_void,
            btsize as DWORD,
            btincr as DWORD,
        ) as *mut REBackTrackData;
        if (*gData).backTrackStack.is_null() {
            js_ReportOutOfScriptQuota!((*gData).cx);
            (*gData).ok = (FALSE as i32);
            return core::ptr::null_mut();
        }
        (*gData).backTrackStackSize = (btsize + btincr) as size_t;
        result = ((*gData).backTrackStack as *mut u8).offset(offset as isize) as *mut REBackTrackData;
    }
    (*gData).backTrackSP = result;
    (*result).sz = (*gData).cursz;
    (*gData).cursz = sz;

    (*result).backtrack_op = op as jsbytecode;
    (*result).backtrack_pc = target;
    (*result).cp = cp;
    (*result).parenCount = parenCount;
    (*result).parenIndex = parenIndex;

    (*result).saveStateStackTop = (*gData).stateStackTop;
    assert!((*gData).stateStackTop != 0);
    memcpy(
        result.add(1) as *mut core::ffi::c_void,
        (*gData).stateStack as *const core::ffi::c_void,
        core::mem::size_of::<REProgState>() * (*result).saveStateStackTop,
    );

    if parenCount != 0 {
        memcpy(
            ((result.add(1)) as *mut core::ffi::c_char)
                .add(core::mem::size_of::<REProgState>() * (*result).saveStateStackTop) as *mut core::ffi::c_void,
            (core::ptr::addr_of_mut!((*x).parens) as *mut RECapture).add(parenIndex) as *const core::ffi::c_void,
            core::mem::size_of::<RECapture>() * parenCount,
        );
        i = 0;
        while i != parenCount {
            (*(core::ptr::addr_of_mut!((*x).parens) as *mut RECapture).offset((parenIndex + i) as isize)).index =
                -(1 as ptrdiff_t);
            i += 1;
        }
    }

    result
}

unsafe extern "C" fn FlatNIMatcher(
    gData: *mut REGlobalData,
    x: *mut match_state_t,
    matchChars: *const WCHAR,
    length: size_t,
) -> *mut match_state_t {
    let mut i: size_t;
    assert!((*gData).cpend >= (*x).cp);
    if length > (*gData).cpend.offset_from((*x).cp) as usize {
        return core::ptr::null_mut();
    }
    i = 0 as size_t;
    while i != length {
        if towupper(*matchChars.offset(i as isize) as wint_t) as i32
            != towupper(*(*x).cp.offset(i as isize) as wint_t) as i32
        {
            return core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    (*x).cp = (*x).cp.offset(length as isize);
    return x;
}

unsafe extern "C" fn BackrefMatcher(
    mut gData: *mut REGlobalData,
    mut x: *mut match_state_t,
    mut parenIndex: size_t,
) -> *mut match_state_t {
    let mut len: size_t = 0;
    let mut i: size_t = 0;
    let mut parenContent: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut cap: *mut RECapture =
        (&raw mut (*x).parens as *mut RECapture).offset(parenIndex as isize) as *mut RECapture;
    if (*cap).index == -(1 as ptrdiff_t) {
        return x;
    }
    len = (*cap).length;
    if (*x).cp.offset(len as isize) > (*gData).cpend {
        return ::core::ptr::null_mut::<match_state_t>();
    }
    parenContent = (*gData).cpbegin.offset((*cap).index as isize) as *const WCHAR;
    if (*(*gData).regexp).flags as ::core::ffi::c_int & (REG_FOLD as i32) != 0 {
        i = 0 as size_t;
        while i < len {
            if towupper(*parenContent.offset(i as isize) as wint_t) as ::core::ffi::c_int
                != towupper(*(*x).cp.offset(i as isize) as wint_t) as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<match_state_t>();
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = 0 as size_t;
        while i < len {
            if *parenContent.offset(i as isize) as ::core::ffi::c_int
                != *(*x).cp.offset(i as isize) as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<match_state_t>();
            }
            i = i.wrapping_add(1);
        }
    }
    (*x).cp = (*x).cp.offset(len as isize);
    return x;
}

unsafe extern "C" fn AddCharacterToCharSet(cs: *mut RECharSet, c: WCHAR) {
    let byteIndex: UINT = (c >> 3) as UINT;
    assert!(((c as ::core::ffi::c_int) <= ((*cs).length as ::core::ffi::c_int)) as ::core::ffi::c_int);
    let p: *mut BYTE = (*cs).u.bits.add(byteIndex as usize);
    *p |= ((1 as BYTE) << (c & 0x7)) as BYTE;
}

unsafe extern "C" fn AddCharacterRangeToCharSet(
    cs: *mut RECharSet,
    mut c1: UINT,
    mut c2: UINT,
) {
    let mut i: UINT = 0;

    let byteIndex1: UINT = c1 >> 3;
    let byteIndex2: UINT = c2 >> 3;

    assert!(c2 <= (*cs).length as UINT && c1 <= c2);

    c1 &= 0x7;
    c2 &= 0x7;

    if byteIndex1 == byteIndex2 {
        let p = (*cs).u.bits.add(byteIndex1 as usize);
        *p = (*p as UINT
            | ((0xFF as UINT)
                >> (7 as UINT).wrapping_sub(c2.wrapping_sub(c1)))
                << c1) as BYTE;
    } else {
        let p1 = (*cs).u.bits.add(byteIndex1 as usize);
        *p1 = (*p1 as UINT | (0xFF as UINT) << c1) as BYTE;
        i = byteIndex1.wrapping_add(1);
        while i < byteIndex2 {
            *(*cs).u.bits.add(i as usize) = 0xFF as BYTE;
            i = i.wrapping_add(1);
        }
        let p2 = (*cs).u.bits.add(byteIndex2 as usize);
        *p2 = (*p2 as UINT
            | ((0xFF as BYTE) as UINT
                >> (7 as UINT).wrapping_sub(c2))) as BYTE;
    }
}

unsafe extern "C" fn ProcessCharSet(gData: *mut REGlobalData, charSet: *mut RECharSet) -> BOOL {
    let mut src: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut end: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut inRange: BOOL = (FALSE) as BOOL;
    let mut rangeStart: WCHAR = 0;
    let mut byteLength: UINT = 0;
    let mut n: UINT = 0;
    let mut c: WCHAR = 0;
    let mut thisCh: WCHAR = 0;
    let mut nDigits: INT = 0;
    let mut i: INT = 0;

    assert!((*charSet).converted == 0);
    assert!(1 <= (*charSet).u.src.startIndex);
    assert!((*charSet).u.src.startIndex < (*(*gData).regexp).source_len as usize);
    assert!(
        (*charSet).u.src.length
            <= ((*(*gData).regexp).source_len as usize - 1 - (*charSet).u.src.startIndex)
    );

    (*charSet).converted = TRUE as JSPackedBool;
    src = (*(*gData).regexp).source.offset((*charSet).u.src.startIndex as isize);

    end = src.offset((*charSet).u.src.length as isize);

    assert!(
        *src.offset(-(1 as isize)) as i32 == '[' as i32
            && *end.offset(0 as isize) as i32 == ']' as i32
    );

    byteLength = ((((*charSet).length as UINT) >> 3) + 1) as UINT;
    (*charSet).u.bits = heap_alloc((byteLength as SIZE_T) as _) as *mut BYTE;
    if (*charSet).u.bits.is_null() {
        JS_ReportOutOfMemory!((*gData).cx);
        (*gData).ok = (FALSE as i32);
        return (FALSE) as BOOL;
    }
    memset(
        (*charSet).u.bits as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        byteLength as usize,
    );

    if src == end {
        return (TRUE) as BOOL;
    }

    if *src as i32 == '^' as i32 {
        assert!((*charSet).sense as i32 == (FALSE as i32));
        src = src.offset(1);
    } else {
        assert!((*charSet).sense as i32 == (TRUE as i32));
    }

    while src != end {
        if *src as i32 == '\\' as i32 {
            src = src.offset(1);
            let fresh67 = src;
            src = src.offset(1);
            c = *fresh67;
            let mut lexHex = false;
            match c as i32 {
                98 /* 'b' */ => {
                    thisCh = 0x8;
                }
                102 /* 'f' */ => {
                    thisCh = 0xC;
                }
                110 /* 'n' */ => {
                    thisCh = 0xA;
                }
                114 /* 'r' */ => {
                    thisCh = 0xD;
                }
                116 /* 't' */ => {
                    thisCh = 0x9;
                }
                118 /* 'v' */ => {
                    thisCh = 0xB;
                }
                99 /* 'c' */ => {
                    if src < end && JS_ISWORD!(*src) != false {
                        let fresh68 = src;
                        src = src.offset(1);
                        thisCh = ((*fresh68) & 0x1F) as WCHAR;
                    } else {
                        src = src.offset(-1);
                        thisCh = '\\' as WCHAR;
                    }
                }
                120 /* 'x' */ => {
                    nDigits = 2 as INT;
                    lexHex = true;
                }
                117 /* 'u' */ => {
                    nDigits = 4 as INT;
                    lexHex = true;
                }
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 /* '0'..'7' */ => {
                    n = JS7_UNDEC!(c) as UINT;
                    c = *src;
                    if ('0' as WCHAR) <= c && c <= ('7' as WCHAR) {
                        src = src.offset(1);
                        n = 8 * n + JS7_UNDEC!(c) as UINT;
                        c = *src;
                        if ('0' as WCHAR) <= c && c <= ('7' as WCHAR) {
                            src = src.offset(1);
                            i = (8 * n + JS7_UNDEC!(c) as UINT) as INT;
                            if i <= 0o377 {
                                n = i as UINT;
                            } else {
                                src = src.offset(-1);
                            }
                        }
                    }
                    thisCh = n as WCHAR;
                }
                100 /* 'd' */ => {
                    AddCharacterRangeToCharSet(charSet, '0' as UINT, '9' as UINT);
                    continue;
                }
                68 /* 'D' */ => {
                    AddCharacterRangeToCharSet(
                        charSet,
                        0 as UINT,
                        ('0' as i32 - 1) as UINT,
                    );
                    AddCharacterRangeToCharSet(
                        charSet,
                        ('9' as i32 + 1) as WCHAR as UINT,
                        (*charSet).length as UINT,
                    );
                    continue;
                }
                115 /* 's' */ => {
                    i = (*charSet).length as INT;
                    while i >= 0 {
                        if iswspace((i) as u16) != 0 {
                            AddCharacterToCharSet(charSet, i as WCHAR);
                        }
                        i -= 1;
                    }
                    continue;
                }
                83 /* 'S' */ => {
                    i = (*charSet).length as INT;
                    while i >= 0 {
                        if iswspace((i) as u16) == 0 {
                            AddCharacterToCharSet(charSet, i as WCHAR);
                        }
                        i -= 1;
                    }
                    continue;
                }
                119 /* 'w' */ => {
                    i = (*charSet).length as INT;
                    while i >= 0 {
                        if JS_ISWORD!(i) != false {
                            AddCharacterToCharSet(charSet, i as WCHAR);
                        }
                        i -= 1;
                    }
                    continue;
                }
                87 /* 'W' */ => {
                    i = (*charSet).length as INT;
                    while i >= 0 {
                        if JS_ISWORD!(i) == false {
                            AddCharacterToCharSet(charSet, i as WCHAR);
                        }
                        i -= 1;
                    }
                    continue;
                }
                _ => {
                    thisCh = c;
                }
            }
            if lexHex {
                n = 0 as UINT;
                i = 0 as INT;
                while i < nDigits && src < end {
                    let mut digit: UINT = 0;
                    let fresh69 = src;
                    src = src.offset(1);
                    c = *fresh69;
                    if isASCIIHexDigit(c, core::ptr::addr_of_mut!(digit)) == 0 {
                        src = src.offset(-((i + 1) as isize));
                        n = '\\' as UINT;
                        break;
                    }
                    n = (n << 4) | digit;
                    i += 1;
                }
                thisCh = n as WCHAR;
            }
        } else {
            let fresh70 = src;
            src = src.offset(1);
            thisCh = *fresh70;
        }

        if inRange != 0 {
            if ((*(*gData).regexp).flags as i32 & (REG_FOLD as i32)) != 0 {
                assert!(rangeStart <= thisCh);
                i = rangeStart as INT;
                while i <= thisCh as INT {
                    let mut uch: WCHAR = 0;
                    let mut dch: WCHAR = 0;

                    AddCharacterToCharSet(charSet, i as WCHAR);
                    uch = towupper(i as wint_t) as WCHAR;
                    dch = towlower(i as wint_t) as WCHAR;
                    if i != uch as INT {
                        AddCharacterToCharSet(charSet, uch);
                    }
                    if i != dch as INT {
                        AddCharacterToCharSet(charSet, dch);
                    }
                    i += 1;
                }
            } else {
                AddCharacterRangeToCharSet(charSet, rangeStart as UINT, thisCh as UINT);
            }
            inRange = (FALSE) as BOOL;
        } else {
            if ((*(*gData).regexp).flags as i32 & (REG_FOLD as i32)) != 0 {
                AddCharacterToCharSet(charSet, towupper(thisCh as wint_t) as WCHAR);
                AddCharacterToCharSet(charSet, towlower(thisCh as wint_t) as WCHAR);
            } else {
                AddCharacterToCharSet(charSet, thisCh);
            }
            if src < end.offset(-(1 as isize)) {
                if *src as i32 == '-' as i32 {
                    src = src.offset(1);
                    inRange = (TRUE) as BOOL;
                    rangeStart = thisCh;
                }
            }
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ReallocStateStack(gData: *mut REGlobalData) -> BOOL {
    let limit: size_t = (*gData).stateStackLimit;
    let sz: size_t = (::core::mem::size_of::<REProgState>() as size_t).wrapping_mul(limit);

    (*gData).stateStack = heap_pool_grow(
        (*gData).pool,
        (*gData).stateStack as *mut core::ffi::c_void,
        (sz) as DWORD,
        (sz) as DWORD,
    ) as *mut REProgState;
    if (*gData).stateStack.is_null() {
        js_ReportOutOfScriptQuota!((*gData).cx);
        (*gData).ok = (FALSE as i32);
        return (FALSE) as BOOL;
    }
    (*gData).stateStackLimit = limit.wrapping_add(limit);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn SimpleMatch(
    gData: *mut REGlobalData,
    x: *mut match_state_t,
    op: REOp,
    startpc: *mut *mut jsbytecode,
    updatecp: BOOL,
) -> *mut match_state_t {
    let mut result: *mut match_state_t = core::ptr::null_mut();
    let mut matchCh: WCHAR = 0;
    let mut parenIndex: size_t = 0;
    let mut offset: size_t = 0;
    let mut length: size_t = 0;
    let mut index: size_t = 0;
    let mut pc: *mut jsbytecode = *startpc;
    let mut source: *const WCHAR = core::ptr::null();
    let startcp: *const WCHAR = (*x).cp;
    let mut ch: WCHAR = 0;
    let mut charSet: *mut RECharSet = core::ptr::null_mut();

    let opname: *const core::ffi::c_char = reop_names[op as usize];
    let _ = opname;

    'sw: {
        match op {
            REOP_EMPTY => {
                result = x;
            }
            REOP_BOL => {
                if (*x).cp != (*gData).cpbegin {
                    if ((*(*gData).regexp).flags & (REG_MULTILINE as WORD)) == 0 {
                        break 'sw;
                    }
                    if !RE_IS_LINE_TERM!(*(*x).cp.offset(-(1 as isize))) {
                        break 'sw;
                    }
                }
                result = x;
            }
            REOP_EOL => {
                if (*x).cp != (*gData).cpend {
                    if ((*(*gData).regexp).flags & (REG_MULTILINE as WORD)) == 0 {
                        break 'sw;
                    }
                    if !RE_IS_LINE_TERM!(*(*x).cp) {
                        break 'sw;
                    }
                }
                result = x;
            }
            REOP_WBDRY => {
                if ((*x).cp == (*gData).cpbegin
                    || !JS_ISWORD!(*(*x).cp.offset(-(1 as isize))))
                    ^ !((*x).cp != (*gData).cpend && JS_ISWORD!(*(*x).cp))
                {
                    result = x;
                }
            }
            REOP_WNONBDRY => {
                if ((*x).cp == (*gData).cpbegin
                    || !JS_ISWORD!(*(*x).cp.offset(-(1 as isize))))
                    ^ ((*x).cp != (*gData).cpend && JS_ISWORD!(*(*x).cp))
                {
                    result = x;
                }
            }
            REOP_DOT => {
                if (*x).cp != (*gData).cpend && !RE_IS_LINE_TERM!(*(*x).cp) {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_DIGIT => {
                if (*x).cp != (*gData).cpend && JS7_ISDEC!(*(*x).cp) {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_NONDIGIT => {
                if (*x).cp != (*gData).cpend && !JS7_ISDEC!(*(*x).cp) {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_ALNUM => {
                if (*x).cp != (*gData).cpend && JS_ISWORD!(*(*x).cp) {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_NONALNUM => {
                if (*x).cp != (*gData).cpend && !JS_ISWORD!(*(*x).cp) {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_SPACE => {
                if (*x).cp != (*gData).cpend && iswspace(*(*x).cp) != 0 {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_NONSPACE => {
                if (*x).cp != (*gData).cpend && iswspace(*(*x).cp) == 0 {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_BACKREF => {
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(parenIndex));
                assert!(parenIndex < (*(*gData).regexp).parenCount);
                result = BackrefMatcher(gData, x, parenIndex);
            }
            REOP_FLAT => {
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(offset));
                assert!(offset < ((*(*gData).regexp).source_len) as _);
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(length));
                assert!(1 <= length);
                assert!(length <= ((*(*gData).regexp).source_len - (offset) as u32) as _);
                if length <= ((*gData).cpend.offset_from((*x).cp)) as size_t {
                    source = (*(*gData).regexp).source.offset(offset as isize);
                    index = 0 as size_t;
                    while index != length {
                        if *source.offset(index as isize) != *(*x).cp.offset(index as isize) {
                            return core::ptr::null_mut();
                        }
                        index = index.wrapping_add(1);
                    }
                    (*x).cp = (*x).cp.offset(length as isize);
                    result = x;
                }
            }
            REOP_FLAT1 => {
                matchCh = *pc as WCHAR;
                pc = pc.offset(1);
                if (*x).cp != (*gData).cpend && *(*x).cp == matchCh {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_FLATi => {
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(offset));
                assert!(offset < ((*(*gData).regexp).source_len) as _);
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(length));
                assert!(1 <= length);
                assert!(length <= ((*(*gData).regexp).source_len - (offset) as u32) as _);
                source = (*(*gData).regexp).source;
                result = FlatNIMatcher(gData, x, source.offset(offset as isize), length);
            }
            REOP_FLAT1i => {
                matchCh = *pc as WCHAR;
                pc = pc.offset(1);
                if (*x).cp != (*gData).cpend
                    && towupper(*(*x).cp) == towupper(matchCh)
                {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_UCFLAT1 => {
                matchCh = GET_ARG!(pc);
                pc = pc.offset(ARG_LEN as isize);
                if (*x).cp != (*gData).cpend && *(*x).cp == matchCh {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_UCFLAT1i => {
                matchCh = GET_ARG!(pc);
                pc = pc.offset(ARG_LEN as isize);
                if (*x).cp != (*gData).cpend
                    && towupper(*(*x).cp) == towupper(matchCh)
                {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_CLASS => {
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(index));
                assert!(index < (*(*gData).regexp).classCount);
                if (*x).cp != (*gData).cpend {
                    charSet = (*(*gData).regexp).classList.offset(index as isize) as *mut RECharSet;
                    assert!((*charSet).converted != 0);
                    ch = *(*x).cp;
                    index = (ch >> 3) as size_t;
                    if (*charSet).length != 0
                        && ch <= (*charSet).length
                        && ((*(*charSet).u.bits.offset(index as isize) as u16)
                            & (1 << (ch & 0x7)))
                            != 0
                    {
                        result = x;
                        (*result).cp = (*result).cp.offset(1);
                    }
                }
            }
            REOP_NCLASS => {
                pc = ReadCompactIndex(pc, core::ptr::addr_of_mut!(index));
                assert!(index < (*(*gData).regexp).classCount);
                if (*x).cp != (*gData).cpend {
                    charSet = (*(*gData).regexp).classList.offset(index as isize) as *mut RECharSet;
                    assert!((*charSet).converted != 0);
                    ch = *(*x).cp;
                    index = (ch >> 3) as size_t;
                    if (*charSet).length == 0
                        || ch > (*charSet).length
                        || ((*(*charSet).u.bits.offset(index as isize) as u16)
                            & (1 << (ch & 0x7)))
                            == 0
                    {
                        result = x;
                        (*result).cp = (*result).cp.offset(1);
                    }
                }
            }
            _ => {
                assert!(FALSE);
            }
        }
    }

    if !result.is_null() {
        if updatecp == 0 {
            (*x).cp = startcp;
        }
        *startpc = pc;
        return result;
    }
    (*x).cp = startcp;
    return core::ptr::null_mut();
}

unsafe extern "C" fn ExecuteREBytecode(
    mut gData: *mut REGlobalData,
    mut x: *mut match_state_t,
) -> *mut match_state_t {
    let mut result: *mut match_state_t = ::core::ptr::null_mut::<match_state_t>();
    let mut backTrackData: *mut REBackTrackData = ::core::ptr::null_mut::<REBackTrackData>();
    let mut nextpc: *mut jsbytecode = ::core::ptr::null_mut::<jsbytecode>();
    let mut testpc: *mut jsbytecode = ::core::ptr::null_mut::<jsbytecode>();
    let mut nextop: REOp = REOP_EMPTY;
    let mut cap: *mut RECapture = ::core::ptr::null_mut::<RECapture>();
    let mut curState: *mut REProgState = ::core::ptr::null_mut::<REProgState>();
    let mut startcp: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut parenIndex: size_t = 0;
    let mut k: size_t = 0;
    let mut parenSoFar: size_t = 0;

    let mut matchCh1: WCHAR = 0;
    let mut matchCh2: WCHAR = 0;
    let mut charSet: *mut RECharSet = ::core::ptr::null_mut::<RECharSet>();

    let mut anchor: BOOL = 0;
    let mut pc: *mut jsbytecode = &raw mut (*(*gData).regexp).program as *mut jsbytecode;
    let mut op: REOp = *pc as REOp;
    pc = pc.offset(1);

    /*
     * If the first node is a simple match, step the index into the string
     * until that match is made, or fail if it can't be found at all.
     */
    if REOP_IS_SIMPLE!(op)
        && ((((*(*gData).regexp).flags) as ::core::ffi::c_int) & (REG_STICKY as i32)) == 0
    {
        anchor = (FALSE) as BOOL;
        while (*x).cp <= (*gData).cpend {
            nextpc = pc; /* reset back to start each time */
            result = SimpleMatch(gData, x, op, &raw mut nextpc, (TRUE) as BOOL);
            if !result.is_null() {
                anchor = (TRUE) as BOOL;
                x = result;
                pc = nextpc; /* accept skip to next opcode */
                op = *pc as REOp;
                pc = pc.offset(1);
                assert!(
                    (((op as ::core::ffi::c_uint) < (REOP_LIMIT as u32)) as ::core::ffi::c_int),
                );
                break;
            }
            (*gData).skipped += 1;
            (*x).cp = (*x).cp.offset(1);
        }
        if anchor == 0 {
            TRACE!("\n");
            return ::core::ptr::null_mut();
        }
    }

    'outer: loop {
        let opname: *const ::core::ffi::c_char = reop_names[op as usize];
        TRACE!(
            "\n%06d: %*s%s\n",
            pc.offset_from(&raw mut (*(*gData).regexp).program as *mut jsbytecode)
                as ::core::ffi::c_int,
            (*gData).stateStackTop as ::core::ffi::c_int * 2,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            opname
        );

        if REOP_IS_SIMPLE!(op) {
            result = SimpleMatch(gData, x, op, &raw mut pc, (TRUE) as BOOL);
        } else {
            curState = (*gData).stateStack.offset((*gData).stateStackTop as isize);
            let mut at: ::core::ffi::c_int = 0;
            'sw: loop {
                match at {
                    0 => {
                        match (op as ::core::ffi::c_uint) as i32 {
                            REOP_END => {
                                TRACE!("\n");
                                return x;
                            }
                            REOP_ALTPREREQ2 => {
                                nextpc = pc.offset(GET_OFFSET!(pc) as isize); /* start of next op */
                                pc = pc.offset(ARG_LEN as isize);
                                matchCh2 = GET_ARG!(pc) as WCHAR;
                                pc = pc.offset(ARG_LEN as isize);
                                k = GET_ARG!(pc) as size_t;
                                pc = pc.offset(ARG_LEN as isize);

                                if (*x).cp != (*gData).cpend {
                                    if *(*x).cp == matchCh2 {
                                        at = 1;
                                        continue 'sw;
                                    }

                                    charSet = (*(*gData).regexp).classList.offset(k as isize);
                                    if (*charSet).converted == 0
                                        && ProcessCharSet(gData, charSet) == 0
                                    {
                                        TRACE!("\n");
                                        return ::core::ptr::null_mut();
                                    }
                                    matchCh1 = *(*x).cp;
                                    k = (((matchCh1 as ::core::ffi::c_int))
                                        >> 3)
                                        as size_t;
                                    let cond = (((*charSet).length as ::core::ffi::c_int)
                                        == 0)
                                        || ((matchCh1 as ::core::ffi::c_int)
                                            > ((*charSet).length as ::core::ffi::c_int))
                                        || ((((*(*charSet).u.bits.offset(k as isize))
                                            as ::core::ffi::c_int)
                                            & (1
                                                << ((matchCh1 as ::core::ffi::c_int)
                                                    & 0x7)))
                                            == 0);
                                    if ((cond as ::core::ffi::c_int)
                                        ^ ((*charSet).sense as ::core::ffi::c_int))
                                        != 0
                                    {
                                        at = 1;
                                        continue 'sw;
                                    }
                                }
                                result = ::core::ptr::null_mut();
                                break 'sw;
                            }

                            REOP_ALTPREREQ => {
                                nextpc = pc.offset(GET_OFFSET!(pc) as isize); /* start of next op */
                                pc = pc.offset(ARG_LEN as isize);
                                matchCh1 = GET_ARG!(pc) as WCHAR;
                                pc = pc.offset(ARG_LEN as isize);
                                matchCh2 = GET_ARG!(pc) as WCHAR;
                                pc = pc.offset(ARG_LEN as isize);
                                if (*x).cp == (*gData).cpend
                                    || (*(*x).cp != matchCh1 && *(*x).cp != matchCh2)
                                {
                                    result = ::core::ptr::null_mut();
                                    break 'sw;
                                }
                                /* else fall through... */
                                at = 1;
                                continue 'sw;
                            }

                            REOP_ALT => {
                                /* doAlt */
                                at = 1;
                                continue 'sw;
                            }

                            REOP_JUMP => {
                                /*
                                 * If we have not gotten a result here, it is because of an
                                 * empty match.  Do the same thing REOP_EMPTY would do.
                                 */
                                if result.is_null() {
                                    result = x;
                                }

                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                                pc = pc.offset(GET_OFFSET!(pc) as isize);
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                continue 'outer;
                            }

                            REOP_ENDALT => {
                                /*
                                 * If we have not gotten a result here, it is because of an
                                 * empty match.  Do the same thing REOP_EMPTY would do.
                                 */
                                if result.is_null() {
                                    result = x;
                                }

                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                continue 'outer;
                            }

                            REOP_LPAREN => {
                                pc = ReadCompactIndex(pc, &raw mut parenIndex);
                                assert!(
                                    ((parenIndex < (*(*gData).regexp).parenCount)
                                        as ::core::ffi::c_int),
                                );
                                if parenIndex.wrapping_add(1 as size_t)
                                    > parenSoFar
                                {
                                    parenSoFar =
                                        parenIndex.wrapping_add(1 as size_t);
                                }
                                (*(&raw mut (*x).parens as *mut RECapture)
                                    .offset(parenIndex as isize))
                                .index = (*x).cp.offset_from((*gData).cpbegin) as ptrdiff_t;
                                (*(&raw mut (*x).parens as *mut RECapture)
                                    .offset(parenIndex as isize))
                                .length = 0;
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                continue 'outer;
                            }

                            REOP_RPAREN => {
                                pc = ReadCompactIndex(pc, &raw mut parenIndex);
                                assert!(
                                    ((parenIndex < (*(*gData).regexp).parenCount)
                                        as ::core::ffi::c_int),
                                );
                                cap = (&raw mut (*x).parens as *mut RECapture)
                                    .offset(parenIndex as isize);
                                let delta: ptrdiff_t = (*x)
                                    .cp
                                    .offset_from((*gData).cpbegin.offset((*cap).index as isize));
                                (*cap).length = if delta < 0 {
                                    0
                                } else {
                                    delta as size_t
                                };
                                op = *pc as REOp;
                                pc = pc.offset(1);

                                if result.is_null() {
                                    result = x;
                                }
                                continue 'outer;
                            }

                            REOP_ASSERT => {
                                nextpc = pc.offset(GET_OFFSET!(pc) as isize); /* start of term after ASSERT */
                                pc = pc.offset(ARG_LEN as isize); /* start of ASSERT child */
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                testpc = pc;
                                if REOP_IS_SIMPLE!(op)
                                    && SimpleMatch(
                                        gData,
                                        x,
                                        op,
                                        &raw mut testpc,
                                        (FALSE) as BOOL,
                                    )
                                    .is_null()
                                {
                                    result = ::core::ptr::null_mut();
                                    break 'sw;
                                }
                                (*curState).u.assertion.top = ((*gData).backTrackSP
                                    as *mut ::core::ffi::c_char)
                                    .offset_from((*gData).backTrackStack as *mut ::core::ffi::c_char)
                                    as size_t;
                                (*curState).u.assertion.sz = (*gData).cursz;
                                (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                                (*curState).parenSoFar = parenSoFar;
                                /* PUSH_STATE_STACK(gData) */
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_add(1);
                                if (*gData).stateStackTop == (*gData).stateStackLimit
                                    && ReallocStateStack(gData) == 0
                                {
                                    return ::core::ptr::null_mut();
                                }
                                if PushBackTrackState(
                                    gData,
                                    REOP_ASSERTTEST,
                                    nextpc,
                                    x,
                                    (*x).cp,
                                    0,
                                    0,
                                )
                                .is_null()
                                {
                                    TRACE!("\n");
                                    return ::core::ptr::null_mut();
                                }
                                continue 'outer;
                            }

                            REOP_ASSERT_NOT => {
                                nextpc = pc.offset(GET_OFFSET!(pc) as isize);
                                pc = pc.offset(ARG_LEN as isize);
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                testpc = pc;
                                if REOP_IS_SIMPLE!(op) /* Note - fail to fail! */
                                    && !SimpleMatch(
                                        gData,
                                        x,
                                        op,
                                        &raw mut testpc,
                                        (FALSE) as BOOL,
                                    )
                                    .is_null()
                                    && (*testpc as ::core::ffi::c_int) == REOP_ASSERTNOTTEST
                                {
                                    result = ::core::ptr::null_mut();
                                    break 'sw;
                                }
                                (*curState).u.assertion.top = ((*gData).backTrackSP
                                    as *mut ::core::ffi::c_char)
                                    .offset_from((*gData).backTrackStack as *mut ::core::ffi::c_char)
                                    as size_t;
                                (*curState).u.assertion.sz = (*gData).cursz;
                                (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                                (*curState).parenSoFar = parenSoFar;
                                /* PUSH_STATE_STACK(gData) */
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_add(1);
                                if (*gData).stateStackTop == (*gData).stateStackLimit
                                    && ReallocStateStack(gData) == 0
                                {
                                    return ::core::ptr::null_mut();
                                }
                                if PushBackTrackState(
                                    gData,
                                    REOP_ASSERTNOTTEST,
                                    nextpc,
                                    x,
                                    (*x).cp,
                                    0,
                                    0,
                                )
                                .is_null()
                                {
                                    TRACE!("\n");
                                    return ::core::ptr::null_mut();
                                }
                                continue 'outer;
                            }

                            REOP_ASSERTTEST => {
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                                curState = curState.offset(-1);
                                (*x).cp = (*gData).cpbegin.offset((*curState).index as isize);
                                (*gData).backTrackSP = ((*gData).backTrackStack
                                    as *mut ::core::ffi::c_char)
                                    .offset((*curState).u.assertion.top as isize)
                                    as *mut REBackTrackData;
                                (*gData).cursz = (*curState).u.assertion.sz;
                                if !result.is_null() {
                                    result = x;
                                }
                                break 'sw;
                            }

                            REOP_ASSERTNOTTEST => {
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                                curState = curState.offset(-1);
                                (*x).cp = (*gData).cpbegin.offset((*curState).index as isize);
                                (*gData).backTrackSP = ((*gData).backTrackStack
                                    as *mut ::core::ffi::c_char)
                                    .offset((*curState).u.assertion.top as isize)
                                    as *mut REBackTrackData;
                                (*gData).cursz = (*curState).u.assertion.sz;
                                result = if result.is_null() {
                                    x
                                } else {
                                    ::core::ptr::null_mut()
                                };
                                break 'sw;
                            }

                            REOP_STAR => {
                                (*curState).u.quantifier.min = 0;
                                (*curState).u.quantifier.max =
                                    (-(1 as ::core::ffi::c_int)) as UINT;
                                at = 2;
                                continue 'sw;
                            }

                            REOP_PLUS => {
                                (*curState).u.quantifier.min = 1;
                                (*curState).u.quantifier.max =
                                    (-(1 as ::core::ffi::c_int)) as UINT;
                                at = 2;
                                continue 'sw;
                            }

                            REOP_OPT => {
                                (*curState).u.quantifier.min = 0;
                                (*curState).u.quantifier.max = 1;
                                at = 2;
                                continue 'sw;
                            }

                            REOP_QUANT => {
                                pc = ReadCompactIndex(pc, &raw mut k);
                                (*curState).u.quantifier.min = k as UINT;
                                pc = ReadCompactIndex(pc, &raw mut k);
                                /* max is k - 1 to use one byte for (UINT)-1 sentinel. */
                                (*curState).u.quantifier.max =
                                    k.wrapping_sub(1 as size_t) as UINT;
                                assert!(
                                    (((*curState).u.quantifier.min
                                        <= (*curState).u.quantifier.max)
                                        as ::core::ffi::c_int),
                                );
                                at = 2;
                                continue 'sw;
                            }

                            REOP_ENDCHILD => {
                                /* marks the end of a quantifier child */
                                pc = (*curState.offset(-(1 as isize)))
                                    .continue_pc;
                                op = (*curState.offset(-(1 as isize)))
                                    .continue_op as REOp;

                                if result.is_null() {
                                    result = x;
                                }
                                continue 'outer;
                            }

                            REOP_REPEAT => {
                                curState = curState.offset(-1);
                                loop {
                                    (*gData).stateStackTop =
                                        (*gData).stateStackTop.wrapping_sub(1);
                                    if result.is_null() {
                                        /* Failed, see if we have enough children. */
                                        if (*curState).u.quantifier.min == 0
                                        {
                                            at = 3;
                                            continue 'sw;
                                        }
                                        break 'sw;
                                    }
                                    if (*curState).u.quantifier.min == 0
                                        && (*x).cp
                                            == (*gData).cpbegin.offset((*curState).index as isize)
                                    {
                                        /* matched an empty string, that'll get us nowhere */
                                        result = ::core::ptr::null_mut();
                                        break 'sw;
                                    }
                                    if (*curState).u.quantifier.min != 0 {
                                        (*curState).u.quantifier.min =
                                            (*curState).u.quantifier.min.wrapping_sub(1);
                                    }
                                    if (*curState).u.quantifier.max
                                        != (-(1 as ::core::ffi::c_int))
                                            as UINT
                                    {
                                        (*curState).u.quantifier.max =
                                            (*curState).u.quantifier.max.wrapping_sub(1);
                                    }
                                    if (*curState).u.quantifier.max == 0 {
                                        at = 3;
                                        continue 'sw;
                                    }
                                    nextpc = pc.offset(ARG_LEN as isize);
                                    nextop = *nextpc as REOp;
                                    startcp = (*x).cp;
                                    if REOP_IS_SIMPLE!(nextop) {
                                        nextpc = nextpc.offset(1);
                                        if SimpleMatch(
                                            gData,
                                            x,
                                            nextop,
                                            &raw mut nextpc,
                                            (TRUE) as BOOL,
                                        )
                                        .is_null()
                                        {
                                            if (*curState).u.quantifier.min == 0
                                            {
                                                at = 3;
                                                continue 'sw;
                                            }
                                            result = ::core::ptr::null_mut();
                                            break 'sw;
                                        }
                                        result = x;
                                    }
                                    (*curState).index = startcp.offset_from((*gData).cpbegin);
                                    /* PUSH_STATE_STACK(gData) */
                                    (*gData).stateStackTop =
                                        (*gData).stateStackTop.wrapping_add(1);
                                    if (*gData).stateStackTop == (*gData).stateStackLimit
                                        && ReallocStateStack(gData) == 0
                                    {
                                        return ::core::ptr::null_mut();
                                    }
                                    if (*curState).u.quantifier.min == 0
                                        && PushBackTrackState(
                                            gData,
                                            REOP_REPEAT,
                                            pc,
                                            x,
                                            startcp,
                                            (*curState).parenSoFar,
                                            parenSoFar.wrapping_sub((*curState).parenSoFar),
                                        )
                                        .is_null()
                                    {
                                        TRACE!("\n");
                                        return ::core::ptr::null_mut();
                                    }
                                    if !((*nextpc as ::core::ffi::c_int)
                                        == REOP_ENDCHILD)
                                    {
                                        break;
                                    }
                                }
                                pc = nextpc;
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                parenSoFar = (*curState).parenSoFar;
                                continue 'outer;
                            }

                            REOP_MINIMALSTAR => {
                                (*curState).u.quantifier.min = 0;
                                (*curState).u.quantifier.max =
                                    (-(1 as ::core::ffi::c_int)) as UINT;
                                at = 4;
                                continue 'sw;
                            }

                            REOP_MINIMALPLUS => {
                                (*curState).u.quantifier.min = 1;
                                (*curState).u.quantifier.max =
                                    (-(1 as ::core::ffi::c_int)) as UINT;
                                at = 4;
                                continue 'sw;
                            }

                            REOP_MINIMALOPT => {
                                (*curState).u.quantifier.min = 0;
                                (*curState).u.quantifier.max = 1;
                                at = 4;
                                continue 'sw;
                            }

                            REOP_MINIMALQUANT => {
                                pc = ReadCompactIndex(pc, &raw mut k);
                                (*curState).u.quantifier.min = k as UINT;
                                pc = ReadCompactIndex(pc, &raw mut k);
                                /* See REOP_QUANT comments about k - 1. */
                                (*curState).u.quantifier.max =
                                    k.wrapping_sub(1 as size_t) as UINT;
                                assert!(
                                    (((*curState).u.quantifier.min
                                        <= (*curState).u.quantifier.max)
                                        as ::core::ffi::c_int),
                                );
                                at = 4;
                                continue 'sw;
                            }

                            REOP_MINIMALREPEAT => {
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                                curState = curState.offset(-1);

                                if result.is_null() {
                                    /*
                                     * Non-greedy failure - try to consume another child.
                                     */
                                    if (*curState).u.quantifier.max
                                        == (-(1 as ::core::ffi::c_int))
                                            as UINT
                                        || (*curState).u.quantifier.max > 0
                                    {
                                        /* PREPARE_REPEAT() */
                                        (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                                        (*curState).continue_op = REOP_MINIMALREPEAT as jsbytecode;
                                        (*curState).continue_pc = pc;
                                        pc = pc.offset(ARG_LEN as isize);
                                        k = (*curState).parenSoFar;
                                        while k < parenSoFar {
                                            (*(&raw mut (*x).parens as *mut RECapture)
                                                .offset(k as isize))
                                            .index = -1 as ptrdiff_t;
                                            k = k.wrapping_add(1);
                                        }
                                        (*gData).stateStackTop =
                                            (*gData).stateStackTop.wrapping_add(1);
                                        if (*gData).stateStackTop == (*gData).stateStackLimit
                                            && ReallocStateStack(gData) == 0
                                        {
                                            return ::core::ptr::null_mut();
                                        }
                                        op = *pc as REOp;
                                        pc = pc.offset(1);
                                        assert!(
                                            (((op as ::core::ffi::c_uint)
                                                < REOP_LIMIT as ::core::ffi::c_uint)
                                                as ::core::ffi::c_int),
                                        );
                                        continue 'outer;
                                    }
                                    /* Don't need to adjust pc since we're going to pop. */
                                    break 'sw;
                                }
                                if (*curState).u.quantifier.min == 0
                                    && (*x).cp
                                        == (*gData).cpbegin.offset((*curState).index as isize)
                                {
                                    /* Matched an empty string, that'll get us nowhere. */
                                    result = ::core::ptr::null_mut();
                                    break 'sw;
                                }
                                if (*curState).u.quantifier.min != 0 {
                                    (*curState).u.quantifier.min =
                                        (*curState).u.quantifier.min.wrapping_sub(1);
                                }
                                if (*curState).u.quantifier.max
                                    != (-(1 as ::core::ffi::c_int)) as UINT
                                {
                                    (*curState).u.quantifier.max =
                                        (*curState).u.quantifier.max.wrapping_sub(1);
                                }
                                if (*curState).u.quantifier.min != 0 {
                                    /* PREPARE_REPEAT() */
                                    (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                                    (*curState).continue_op = REOP_MINIMALREPEAT as jsbytecode;
                                    (*curState).continue_pc = pc;
                                    pc = pc.offset(ARG_LEN as isize);
                                    k = (*curState).parenSoFar;
                                    while k < parenSoFar {
                                        (*(&raw mut (*x).parens as *mut RECapture)
                                            .offset(k as isize))
                                        .index = -1 as ptrdiff_t;
                                        k = k.wrapping_add(1);
                                    }
                                    (*gData).stateStackTop =
                                        (*gData).stateStackTop.wrapping_add(1);
                                    if (*gData).stateStackTop == (*gData).stateStackLimit
                                        && ReallocStateStack(gData) == 0
                                    {
                                        return ::core::ptr::null_mut();
                                    }
                                    op = *pc as REOp;
                                    pc = pc.offset(1);
                                    assert!(
                                        (((op as ::core::ffi::c_uint)
                                            < REOP_LIMIT as ::core::ffi::c_uint)
                                            as ::core::ffi::c_int),
                                    );
                                    continue 'outer;
                                }
                                (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                                (*curState).parenSoFar = parenSoFar;
                                /* PUSH_STATE_STACK(gData) */
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_add(1);
                                if (*gData).stateStackTop == (*gData).stateStackLimit
                                    && ReallocStateStack(gData) == 0
                                {
                                    return ::core::ptr::null_mut();
                                }
                                if PushBackTrackState(
                                    gData,
                                    REOP_MINIMALREPEAT,
                                    pc,
                                    x,
                                    (*x).cp,
                                    (*curState).parenSoFar,
                                    parenSoFar.wrapping_sub((*curState).parenSoFar),
                                )
                                .is_null()
                                {
                                    TRACE!("\n");
                                    return ::core::ptr::null_mut();
                                }
                                (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                                pc = pc.offset(GET_OFFSET!(pc) as isize);
                                op = *pc as REOp;
                                pc = pc.offset(1);
                                assert!(
                                    (((op as ::core::ffi::c_uint)
                                        < (REOP_LIMIT as u32))
                                        as ::core::ffi::c_int),
                                );
                                continue 'outer;
                            }

                            _ => {
                                assert!((FALSE) as ::core::ffi::c_int);
                                result = ::core::ptr::null_mut();
                            }
                        }
                        break 'sw;
                    }

                    1 => {
                        /* doAlt: */
                        nextpc = pc.offset(GET_OFFSET!(pc) as isize); /* start of next alternate */
                        pc = pc.offset(ARG_LEN as isize); /* start of this alternate */
                        (*curState).parenSoFar = parenSoFar;
                        /* PUSH_STATE_STACK(gData) */
                        (*gData).stateStackTop = (*gData).stateStackTop.wrapping_add(1);
                        if (*gData).stateStackTop == (*gData).stateStackLimit
                            && ReallocStateStack(gData) == 0
                        {
                            return ::core::ptr::null_mut();
                        }
                        op = *pc as REOp;
                        pc = pc.offset(1);
                        startcp = (*x).cp;
                        if REOP_IS_SIMPLE!(op) {
                            if SimpleMatch(
                                gData,
                                x,
                                op,
                                &raw mut pc,
                                (TRUE) as BOOL,
                            )
                            .is_null()
                            {
                                op = *nextpc as REOp;
                                nextpc = nextpc.offset(1);
                                pc = nextpc;
                                continue 'outer;
                            }
                            result = x;
                            op = *pc as REOp;
                            pc = pc.offset(1);
                        }
                        nextop = *nextpc as REOp;
                        nextpc = nextpc.offset(1);
                        if PushBackTrackState(
                            gData,
                            nextop,
                            nextpc,
                            x,
                            startcp,
                            0,
                            0,
                        )
                        .is_null()
                        {
                            TRACE!("\n");
                            return ::core::ptr::null_mut();
                        }
                        continue 'outer;
                    }

                    2 => {
                        /* quantcommon: */
                        if (*curState).u.quantifier.max == 0 {
                            pc = pc.offset(GET_OFFSET!(pc) as isize);
                            op = *pc as REOp;
                            pc = pc.offset(1);
                            result = x;
                            continue 'outer;
                        }
                        /* Step over <next> */
                        nextpc = pc.offset(ARG_LEN as isize);
                        op = *nextpc as REOp;
                        nextpc = nextpc.offset(1);
                        startcp = (*x).cp;
                        if REOP_IS_SIMPLE!(op) {
                            if SimpleMatch(
                                gData,
                                x,
                                op,
                                &raw mut nextpc,
                                (TRUE) as BOOL,
                            )
                            .is_null()
                            {
                                if (*curState).u.quantifier.min == 0 {
                                    result = x;
                                } else {
                                    result = ::core::ptr::null_mut();
                                }
                                pc = pc.offset(GET_OFFSET!(pc) as isize);
                                break 'sw;
                            }
                            op = *nextpc as REOp;
                            nextpc = nextpc.offset(1);
                            result = x;
                        }
                        (*curState).index = startcp.offset_from((*gData).cpbegin);
                        (*curState).continue_op = REOP_REPEAT as jsbytecode;
                        (*curState).continue_pc = pc;
                        (*curState).parenSoFar = parenSoFar;
                        /* PUSH_STATE_STACK(gData) */
                        (*gData).stateStackTop = (*gData).stateStackTop.wrapping_add(1);
                        if (*gData).stateStackTop == (*gData).stateStackLimit
                            && ReallocStateStack(gData) == 0
                        {
                            return ::core::ptr::null_mut();
                        }
                        if (*curState).u.quantifier.min == 0
                            && PushBackTrackState(
                                gData,
                                REOP_REPEAT,
                                pc,
                                x,
                                startcp,
                                0,
                                0,
                            )
                            .is_null()
                        {
                            TRACE!("\n");
                            return ::core::ptr::null_mut();
                        }
                        pc = nextpc;
                        continue 'outer;
                    }

                    3 => {
                        /* repeatDone: */
                        result = x;
                        pc = pc.offset(GET_OFFSET!(pc) as isize);
                        break 'sw;
                    }

                    4 => {
                        /* minimalquantcommon: */
                        (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                        (*curState).parenSoFar = parenSoFar;
                        /* PUSH_STATE_STACK(gData) */
                        (*gData).stateStackTop = (*gData).stateStackTop.wrapping_add(1);
                        if (*gData).stateStackTop == (*gData).stateStackLimit
                            && ReallocStateStack(gData) == 0
                        {
                            return ::core::ptr::null_mut();
                        }
                        if (*curState).u.quantifier.min != 0 {
                            (*curState).continue_op = REOP_MINIMALREPEAT as jsbytecode;
                            (*curState).continue_pc = pc;
                            /* step over <next> */
                            pc = pc.offset(OFFSET_LEN as isize);
                            op = *pc as REOp;
                            pc = pc.offset(1);
                        } else {
                            if PushBackTrackState(
                                gData,
                                REOP_MINIMALREPEAT,
                                pc,
                                x,
                                (*x).cp,
                                0,
                                0,
                            )
                            .is_null()
                            {
                                TRACE!("\n");
                                return ::core::ptr::null_mut();
                            }
                            (*gData).stateStackTop = (*gData).stateStackTop.wrapping_sub(1);
                            pc = pc.offset(GET_OFFSET!(pc) as isize);
                            op = *pc as REOp;
                            pc = pc.offset(1);
                        }
                        continue 'outer;
                    }

                    _ => break 'sw,
                }
                break 'sw;
            }
        }

        /*
         *  If the match failed and there's a backtrack option, take it.
         *  Otherwise this is a complete and utter failure.
         */
        if result.is_null() {
            if (*gData).cursz == 0 {
                return ::core::ptr::null_mut();
            }

            /* Potentially detect explosive regex here. */
            (*gData).backTrackCount = (*gData).backTrackCount.wrapping_add(1);
            if (*gData).backTrackLimit != 0
                && (*gData).backTrackCount >= (*gData).backTrackLimit
            {
                JS_ReportErrorNumber!(
                    (*gData).cx,
                    js_GetErrorMessage,
                    ::core::ptr::null_mut(),
                    JSMSG_REGEXP_TOO_COMPLEX,
                );
                (*gData).ok = (FALSE as i32);
                return ::core::ptr::null_mut();
            }

            backTrackData = (*gData).backTrackSP;
            (*gData).cursz = (*backTrackData).sz;
            (*gData).backTrackSP = ((backTrackData as *mut ::core::ffi::c_char)
                .offset(-((*backTrackData).sz as isize)))
                as *mut REBackTrackData;
            (*x).cp = (*backTrackData).cp;
            pc = (*backTrackData).backtrack_pc;
            op = (*backTrackData).backtrack_op as REOp;
            assert!(
                (((op as ::core::ffi::c_uint) < (REOP_LIMIT as u32)) as ::core::ffi::c_int),
            );
            (*gData).stateStackTop = (*backTrackData).saveStateStackTop;
            assert!(((*gData).stateStackTop != 0) as ::core::ffi::c_int);

            memcpy(
                (*gData).stateStack as *mut ::core::ffi::c_void,
                backTrackData.offset(1 as isize)
                    as *const ::core::ffi::c_void,
                (::core::mem::size_of::<REProgState>() as size_t)
                    * (*backTrackData).saveStateStackTop,
            );
            curState = (*gData).stateStack.offset(
                (*gData)
                    .stateStackTop
                    .wrapping_sub(1 as size_t) as isize,
            );

            if (*backTrackData).parenCount != 0 {
                memcpy(
                    (&raw mut (*x).parens as *mut RECapture)
                        .offset((*backTrackData).parenIndex as isize)
                        as *mut ::core::ffi::c_void,
                    ((backTrackData.offset(1 as isize))
                        as *mut ::core::ffi::c_char)
                        .offset(
                            ((::core::mem::size_of::<REProgState>() as size_t)
                                * (*backTrackData).saveStateStackTop)
                                as isize,
                        ) as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<RECapture>() as size_t) * (*backTrackData).parenCount,
                );
                parenSoFar = (*backTrackData)
                    .parenIndex
                    .wrapping_add((*backTrackData).parenCount);
            } else {
                k = (*curState).parenSoFar;
                while k < parenSoFar {
                    (*(&raw mut (*x).parens as *mut RECapture).offset(k as isize)).index =
                        -(1 as ptrdiff_t);
                    k = k.wrapping_add(1);
                }
                parenSoFar = (*curState).parenSoFar;
            }

            TRACE!(
                "\tBT_Pop: %ld,%ld\n",
                (*backTrackData).parenIndex,
                (*backTrackData).parenCount
            );
        } else {
            x = result;

            /*
             *  Continue with the expression.
             */
            op = *pc as REOp;
            pc = pc.offset(1);
            assert!(
                (((op as ::core::ffi::c_uint) < (REOP_LIMIT as u32)) as ::core::ffi::c_int),
            );
        }
    }
}

unsafe extern "C" fn MatchRegExp(gData: *mut REGlobalData, x: *mut match_state_t) -> *mut match_state_t {
    let mut result: *mut match_state_t = core::ptr::null_mut::<match_state_t>();
    let cp: *const WCHAR = (*x).cp;
    let mut cp2: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut j: UINT = 0;

    cp2 = cp;
    while cp2 <= (*gData).cpend {
        (*gData).skipped = cp2.offset_from(cp) as ptrdiff_t;
        (*x).cp = cp2;
        j = (0) as UINT;
        while (j as size_t) < (*(*gData).regexp).parenCount {
            (*((core::ptr::addr_of_mut!((*x).parens) as *mut RECapture).offset(j as isize))).index =
                -((1) as ptrdiff_t);
            j = j.wrapping_add(1);
        }
        result = ExecuteREBytecode(gData, x);
        if (*gData).ok == 0
            || !result.is_null()
            || (((*(*gData).regexp).flags as ::core::ffi::c_int) & (REG_STICKY as ::core::ffi::c_int)) != 0
        {
            return result;
        }
        (*gData).backTrackSP = (*gData).backTrackStack;
        (*gData).cursz = (0) as size_t;
        (*gData).stateStackTop = (0) as size_t;
        cp2 = cp.offset((*gData).skipped as isize);
        cp2 = cp2.offset(1);
    }
    return core::ptr::null_mut::<match_state_t>();
}

unsafe extern "C" fn InitMatch(
    re: *mut regexp_t,
    cx: *mut ::core::ffi::c_void,
    pool: *mut heap_pool_t,
    gData: *mut REGlobalData,
) -> HRESULT {
    let mut i: UINT = 0;
    'bad: {
        (*gData).backTrackStackSize = INITIAL_BACKTRACK as size_t;
        (*gData).backTrackStack =
            heap_pool_alloc((*gData).pool, INITIAL_BACKTRACK as size_t) as *mut REBackTrackData;
        if (*gData).backTrackStack.is_null() {
            break 'bad;
        }

        (*gData).backTrackSP = (*gData).backTrackStack;
        (*gData).cursz = 0 as size_t;
        (*gData).backTrackCount = 0 as size_t;
        (*gData).backTrackLimit = 0 as size_t;

        (*gData).stateStackLimit = INITIAL_STATESTACK as size_t;
        (*gData).stateStack = heap_pool_alloc(
            (*gData).pool,
            (::core::mem::size_of::<REProgState>() as size_t)
                .wrapping_mul(INITIAL_STATESTACK as size_t),
        ) as *mut REProgState;
        if (*gData).stateStack.is_null() {
            break 'bad;
        }

        (*gData).stateStackTop = 0 as size_t;
        (*gData).cx = cx;
        (*gData).pool = pool;
        (*gData).regexp = re;
        (*gData).ok = TRUE as BOOL;

        i = 0 as UINT;
        while (i as size_t) < (*re).classCount {
            if (*(*re).classList.offset(i as isize)).converted == 0
                && ProcessCharSet(gData, (*re).classList.offset(i as isize) as *mut RECharSet)
                    == 0
            {
                return E_FAIL;
            }
            i = i.wrapping_add(1);
        }

        return S_OK;
    }
    js_ReportOutOfScriptQuota!(cx);
    (*gData).ok = FALSE as BOOL;
    return E_OUTOFMEMORY;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_execute(regexp: *mut regexp_t, cx: *mut ::core::ffi::c_void, pool: *mut heap_pool_t, str: *const WCHAR, str_len: DWORD, result: *mut match_state_t) -> HRESULT {
    let mut res: *mut match_state_t = core::ptr::null_mut();
    let mut gData: REGlobalData = core::mem::zeroed();
    let mark: *mut heap_pool_t = heap_pool_mark(pool);
    let str_beg: *const WCHAR = (*result).cp;
    let mut hres: HRESULT = 0;

    assert!(!(*result).cp.is_null());

    gData.cpbegin = str;
    gData.cpend = str.offset(str_len as isize);
    gData.start = (*result).cp.offset_from(str) as core::ffi::c_longlong as usize;
    gData.skipped = 0;
    gData.pool = pool;

    hres = InitMatch(regexp, cx, pool, &raw mut gData);
    if hres < 0 {
        WARN!("InitMatch failed\n");
        heap_pool_clear(mark);
        return hres;
    }

    res = MatchRegExp(&raw mut gData, result);
    heap_pool_clear(mark);
    if gData.ok == 0 {
        WARN!("MatchRegExp failed\n");
        return E_FAIL;
    }

    if res.is_null() {
        (*result).match_len = 0;
        return S_FALSE;
    }

    (*result).match_len = (((*result).cp.offset_from(str_beg) as ptrdiff_t) - gData.skipped) as DWORD;
    (*result).paren_count = (*regexp).parenCount as DWORD;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_destroy(re: *mut regexp_t) {
    if !(*re).classList.is_null() {
        let mut i: UINT = 0;
        while (i as size_t) < (*re).classCount {
            if (*(*re).classList.offset(i as isize)).converted != 0 {
                heap_free((*(*re).classList.offset(i as isize)).u.bits as *mut core::ffi::c_void);
            }
            (*(*re).classList.offset(i as isize)).u.bits = core::ptr::null_mut::<BYTE>();
            i = i.wrapping_add(1);
        }
        heap_free((*re).classList as *mut core::ffi::c_void);
    }
    heap_free(re as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn regexp_new(cx: *mut ::core::ffi::c_void, pool: *mut heap_pool_t, str: *const WCHAR, str_len: DWORD, flags: WORD, flat: BOOL) -> *mut regexp_t {
    let mut re: *mut regexp_t = ::core::ptr::null_mut::<regexp_t>();
    let mut mark: *mut heap_pool_t = ::core::ptr::null_mut::<heap_pool_t>();
    let mut state: CompilerState = core::mem::zeroed::<CompilerState>();
    let mut resize: size_t = 0;
    let mut endPC: *mut jsbytecode = ::core::ptr::null_mut::<jsbytecode>();
    let mut i: UINT = 0;
    let mut len: size_t = 0;

    'out: {
        re = ::core::ptr::null_mut::<regexp_t>();
        mark = heap_pool_mark(pool);
        len = str_len as size_t;

        state.context = cx;
        state.pool = pool;
        state.cp = str;
        if state.cp.is_null() {
            break 'out;
        }
        state.cpbegin = state.cp;
        state.cpend = state.cp.offset(len as isize);
        state.flags = flags;
        state.parenCount = 0;
        state.classCount = 0;
        state.progLength = 0;
        state.treeDepth = 0;
        state.classBitmapsMem = 0;
        i = 0;
        while i < (CLASS_CACHE_SIZE as UINT) {
            state.classCache[i as usize].start = ::core::ptr::null::<WCHAR>();
            i = i + 1;
        }

        if len != 0 && flat != 0 {
            state.result = NewRENode(core::ptr::addr_of_mut!(state), REOP_FLAT);
            if state.result.is_null() {
                break 'out;
            }
            (*state.result).u.flat.chr = *state.cpbegin;
            (*state.result).u.flat.length = len;
            (*state.result).kid = state.cpbegin as *mut ::core::ffi::c_void;
            /* Flat bytecode: REOP_FLAT compact(string_offset) compact(len). */
            state.progLength = state.progLength + (1 + GetCompactIndexWidth(0)
                              + GetCompactIndexWidth(len));
        } else {
            if ParseRegExp(core::ptr::addr_of_mut!(state)) == 0 {
                break 'out;
            }
        }
        resize = core::mem::offset_of!(regexp_t, program) + state.progLength + 1;
        re = heap_alloc((resize as SIZE_T) as _) as *mut regexp_t;
        if re.is_null() {
            break 'out;
        }

        assert!((state.classBitmapsMem <= (CLASS_BITMAPS_MEM_LIMIT) as usize) as i32);
        (*re).classCount = state.classCount;
        if (*re).classCount != 0 {
            (*re).classList = heap_alloc((((*re).classCount * core::mem::size_of::<RECharSet>()) as SIZE_T) as _) as *mut RECharSet;
            if (*re).classList.is_null() {
                regexp_destroy(re);
                re = ::core::ptr::null_mut::<regexp_t>();
                break 'out;
            }
            i = 0;
            while (i as size_t) < (*re).classCount {
                (*(*re).classList.offset(i as isize)).converted = (FALSE as u8);
                i = i + 1;
            }
        } else {
            (*re).classList = ::core::ptr::null_mut::<RECharSet>();
        }
        endPC = EmitREBytecode(core::ptr::addr_of_mut!(state), re, state.treeDepth, core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode, state.result);
        if endPC.is_null() {
            regexp_destroy(re);
            re = ::core::ptr::null_mut::<regexp_t>();
            break 'out;
        }
        *endPC = (REOP_END as u8);
        endPC = endPC.add(1);
        /*
         * Check whether size was overestimated and shrink using realloc.
         * This is safe since no pointers to newly parsed regexp or its parts
         * besides re exist here.
         */
        if (endPC.offset_from(core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode) as ::core::ffi::c_longlong as size_t) != state.progLength + 1 {
            let mut tmp: *mut regexp_t = ::core::ptr::null_mut::<regexp_t>();
            assert!(((endPC.offset_from(core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode) as ::core::ffi::c_longlong as size_t) < state.progLength + 1) as i32);
            resize = core::mem::offset_of!(regexp_t, program) + (endPC.offset_from(core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode) as ::core::ffi::c_longlong as size_t);
            tmp = heap_realloc(re as *mut ::core::ffi::c_void, (resize as SIZE_T) as _) as *mut regexp_t;
            if !tmp.is_null() {
                re = tmp;
            }
        }

        (*re).flags = flags;
        (*re).parenCount = state.parenCount;
        (*re).source = str;
        (*re).source_len = str_len;
    }

    heap_pool_clear(mark);
    return re;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_set_flags(regexp: *mut *mut regexp_t, cx: *mut ::core::ffi::c_void, pool: *mut heap_pool_t, flags: WORD) -> HRESULT {
    if ((**regexp).flags & (REG_FOLD as WORD)) != (flags & (REG_FOLD as WORD)) {
        let new_regexp: *mut regexp_t = regexp_new(
            cx,
            pool,
            (**regexp).source,
            (**regexp).source_len,
            flags,
            (FALSE) as BOOL,
        );

        if new_regexp.is_null() {
            return E_FAIL;
        }

        regexp_destroy(*regexp);
        *regexp = new_regexp;
    } else {
        (**regexp).flags = flags;
    }

    return S_OK;
}
