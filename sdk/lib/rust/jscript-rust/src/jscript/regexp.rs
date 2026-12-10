// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::jscript::jsutils::heap_pool_grow;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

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


#[repr(C)]
pub struct RECharSetSrc {
    pub startIndex: usize,
    pub length: usize,
}

#[repr(C)]
pub union RECharSetU {
    pub bits: *mut BYTE,
    pub src: core::mem::ManuallyDrop<RECharSetSrc>,
}

pub const JSMSG_MIN_TOO_BIG: i32 = 47;
pub const JSMSG_MAX_TOO_BIG: i32 = 48;
pub const JSMSG_OUT_OF_ORDER: i32 = 49;
pub const JSMSG_OUT_OF_MEMORY: i32 = 137;

pub const LINE_SEPARATOR: WCHAR = 0x2028;
pub const PARA_SEPARATOR: WCHAR = 0x2029;

pub type REOp = i32;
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
pub const REOP_LIMIT: REOp = 49;

#[repr(C)]
pub struct REProgStateQuantifier {
    pub min: UINT,
    pub max: UINT,
}

#[repr(C)]
pub struct REProgStateAssertion {
    pub top: usize,
    pub sz: usize,
}

#[repr(C)]
pub union REProgStateU {
    pub quantifier: core::mem::ManuallyDrop<REProgStateQuantifier>,
    pub assertion: core::mem::ManuallyDrop<REProgStateAssertion>,
}

#[repr(C)]
pub struct REProgState {
    pub continue_pc: *mut jsbytecode,
    pub continue_op: jsbytecode,
    pub index: isize,
    pub parenSoFar: usize,
    pub u: REProgStateU,
}

#[repr(C)]
pub struct REBackTrackData {
    pub sz: usize,
    pub backtrack_pc: *mut jsbytecode,
    pub backtrack_op: jsbytecode,
    pub cp: *const WCHAR,
    pub parenIndex: usize,
    pub parenCount: usize,
    pub saveStateStackTop: usize,
}

pub const INITIAL_STATESTACK: usize = 100;
pub const INITIAL_BACKTRACK: usize = 8000;

#[repr(C)]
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

pub type RENode = _RENode;

#[repr(C)]
pub struct RENodeRange {
    pub min: UINT,
    pub max: UINT,
    pub greedy: JSPackedBool,
}

#[repr(C)]
pub struct RENodeUcclass {
    pub startIndex: usize,
    pub kidlen: usize,
    pub index: usize,
    pub bmsize: WORD,
    pub sense: JSPackedBool,
}

#[repr(C)]
pub struct RENodeFlat {
    pub chr: WCHAR,
    pub length: usize,
}

#[repr(C)]
pub struct RENodeAltprereq {
    pub kid2: *mut RENode,
    pub ch1: WCHAR,
    pub ch2: WCHAR,
}

#[repr(C)]
pub union RENodeU {
    pub kid2: *mut core::ffi::c_void,
    pub num: INT,
    pub parenIndex: usize,
    pub range: core::mem::ManuallyDrop<RENodeRange>,
    pub ucclass: core::mem::ManuallyDrop<RENodeUcclass>,
    pub flat: core::mem::ManuallyDrop<RENodeFlat>,
    pub altprereq: core::mem::ManuallyDrop<RENodeAltprereq>,
}

#[repr(C)]
pub struct _RENode {
    pub op: REOp,
    pub next: *mut RENode,
    pub kid: *mut core::ffi::c_void,
    pub u: RENodeU,
}

pub const CLASS_CACHE_SIZE: usize = 4;

#[repr(C)]
pub struct CompilerStateClassCache {
    pub start: *const WCHAR,
    pub length: usize,
    pub index: usize,
}

#[repr(C)]
pub struct CompilerState {
    pub context: *mut script_ctx_t,
    pub cpbegin: *const WCHAR,
    pub cpend: *const WCHAR,
    pub cp: *const WCHAR,
    pub parenCount: usize,
    pub classCount: usize,
    pub treeDepth: usize,
    pub progLength: usize,
    pub result: *mut RENode,
    pub classBitmapsMem: usize,
    pub classCache: [CompilerStateClassCache; CLASS_CACHE_SIZE],
    pub flags: WORD,

    pub pool: *mut heap_pool_t,
}

#[repr(C)]
pub struct EmitStateStackEntry {
    pub altHead: *mut jsbytecode,
    pub nextAltFixup: *mut jsbytecode,
    pub nextTermFixup: *mut jsbytecode,
    pub endTermFixup: *mut jsbytecode,
    pub continueNode: *mut RENode,
    pub continueOp: jsbytecode,
    pub jumpToJumpFlag: JSPackedBool,
}

pub const ARG_LEN: usize = 2;
pub const OFFSET_LEN: usize = ARG_LEN;
pub const OFFSET_MAX: u32 = (1u32 << (ARG_LEN * 8)) - 1;

pub const TREE_DEPTH_MAX: usize = (1usize << 24) / core::mem::size_of::<EmitStateStackEntry>();

pub const CLASS_BITMAPS_MEM_LIMIT: usize = 1 << 24;

#[repr(C)]
pub struct REOpData {
    pub op: REOp,
    pub errPos: *const WCHAR,
    pub parenIndex: usize,
}

pub const JSREG_FIND_PAREN_COUNT: i32 = 0x8000;
pub const JSREG_FIND_PAREN_ERROR: i32 = 0x4000;

pub const OVERFLOW_VALUE: UINT = u32::MAX;

pub const INITIAL_STACK_SIZE: usize = 128;
unsafe extern "C" fn GetCompactIndexWidth(mut index: size_t) -> size_t {
    let mut width: size_t = 1;
    loop {
        index >>= 7;
        if !(index != 0) {
            break;
        }
        width = width.wrapping_add(1);
    }
    width
}
unsafe extern "C" fn WriteCompactIndex(mut pc: *mut jsbytecode, mut index: size_t) -> *mut jsbytecode {
    let mut next: size_t;
    loop {
        next = index >> 7;
        if next == 0 {
            break;
        }
        *pc = (index | 0x80) as jsbytecode;
        pc = pc.add(1);
        index = next;
    }
    *pc = index as jsbytecode;
    pc = pc.add(1);
    pc
}
unsafe extern "C" fn ReadCompactIndex(mut pc: *mut jsbytecode, result: *mut size_t) -> *mut jsbytecode {
    let mut nextByte: size_t;
    nextByte = *pc as size_t;
    pc = pc.add(1);
    if (nextByte & 0x80) == 0 {
        *result = nextByte;
    } else {
        let mut shift: size_t = 7;
        *result = 0x7F & nextByte;
        loop {
            nextByte = *pc as size_t;
            pc = pc.add(1);
            *result |= (nextByte & 0x7F) << shift;
            shift += 7;
            if (nextByte & 0x80) == 0 {
                break;
            }
        }
    }
    pc
}
unsafe extern "C" fn NewRENode(state: *mut CompilerState, op: REOp) -> *mut RENode {
    let mut ren: *mut RENode;

    ren = heap_pool_alloc((*state).pool, core::mem::size_of::<RENode>() as _) as *mut RENode;
    if ren.is_null() {
        throw_error((*state).context, E_OUTOFMEMORY, RUSTCONV_WSTR_96A296D224F2.as_ptr());
        return core::ptr::null_mut();
    }
    (*ren).op = op;
    (*ren).next = core::ptr::null_mut();
    (*ren).kid = core::ptr::null_mut();
    ren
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
    assert!(offset >= 2);
    if offset as size_t > (OFFSET_MAX as size_t) {
        return (FALSE) as BOOL;
    }
    *jump.offset(0 as isize) = JUMP_OFFSET_HI!(offset);
    *jump.offset(1 as isize) = JUMP_OFFSET_LO!(offset);
    (TRUE as i32)
}
unsafe extern "C" fn EmitREBytecode(
    state: *mut CompilerState,
    re: *mut regexp_t,
    treeDepth: size_t,
    mut pc: *mut jsbytecode,
    mut t: *mut RENode,
) -> *mut jsbytecode {
    let mut emitStateSP: *mut EmitStateStackEntry;
    let mut emitStateStack: *mut EmitStateStackEntry;
    let mut charSet: *mut RECharSet;
    let mut op: REOp;
    let mut too_big: bool = false;

    if treeDepth == 0 {
        emitStateStack = core::ptr::null_mut();
    } else {
        emitStateStack = malloc(
            (core::mem::size_of::<EmitStateStackEntry>() as size_t) * treeDepth,
        ) as *mut EmitStateStackEntry;
        if emitStateStack.is_null() {
            return core::ptr::null_mut();
        }
    }
    emitStateSP = emitStateStack;
    op = (*t).op;
    assert!((op as ::core::ffi::c_uint) < REOP_LIMIT as ::core::ffi::c_uint);

    'emit: loop {
        *pc = op as jsbytecode;
        pc = pc.offset(1);
        'sw: {
            match (op as ::core::ffi::c_uint) as i32 {
                REOP_EMPTY => {
                    pc = pc.offset(-1);
                }
                REOP_ALTPREREQ2 | REOP_ALTPREREQ => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).altHead = pc.offset(-(1 as isize));
                    (*emitStateSP).endTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    SET_ARG!(pc, (*(*t).u.altprereq).ch1);
                    pc = pc.offset(ARG_LEN as isize);
                    SET_ARG!(pc, (*(*t).u.altprereq).ch2);
                    pc = pc.offset(ARG_LEN as isize);

                    (*emitStateSP).nextAltFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);

                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_JUMP as jsbytecode;
                    (*emitStateSP).jumpToJumpFlag = FALSE as JSPackedBool;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    assert!((op as ::core::ffi::c_uint) < REOP_LIMIT as ::core::ffi::c_uint);
                    continue 'emit;
                }
                REOP_JUMP => {
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    if SetForwardJumpOffset((*emitStateSP).nextAltFixup, pc) == 0 {
                        too_big = true;
                        break 'emit;
                    }
                    (*emitStateSP).continueOp = REOP_ENDALT as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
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
                        too_big = true;
                        break 'emit;
                    }
                    if (*t).op as ::core::ffi::c_uint != REOP_ALT as ::core::ffi::c_uint {
                        if SetForwardJumpOffset((*emitStateSP).endTermFixup, pc) == 0 {
                            too_big = true;
                            break 'emit;
                        }
                    }

                    /*
                     * If the program is bigger than the REOP_JUMP offset range, then
                     * we must check for alternates before this one that are part of
                     * the same group, and fix up their jump offsets to target jumps
                     * close enough to fit in a 16-bit unsigned offset immediate.
                     */
                    if ((pc.offset_from(&raw mut (*re).program as *mut jsbytecode)) as size_t)
                        > OFFSET_MAX as size_t
                        && emitStateSP > emitStateStack
                    {
                        let mut esp: *mut EmitStateStackEntry;
                        let mut esp2: *mut EmitStateStackEntry;
                        let mut alt: *mut jsbytecode;
                        let mut jump: *mut jsbytecode;
                        let mut span: ptrdiff_t;
                        let mut header: ptrdiff_t;

                        esp2 = emitStateSP;
                        alt = (*esp2).altHead;
                        esp = esp2.offset(-(1 as isize));
                        while esp >= emitStateStack {
                            if (*esp).continueOp as ::core::ffi::c_uint
                                == REOP_ENDALT as ::core::ffi::c_uint
                                && (*esp).jumpToJumpFlag == 0
                                && (*esp).nextTermFixup.offset(OFFSET_LEN as isize) == alt
                                && ((pc.offset_from(
                                    if (*(*esp).continueNode).op as ::core::ffi::c_uint
                                        != REOP_ALT as ::core::ffi::c_uint
                                    {
                                        (*esp).endTermFixup
                                    } else {
                                        (*esp).nextTermFixup
                                    },
                                )) as size_t)
                                    > OFFSET_MAX as size_t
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
                                    span = (*esp2).nextTermFixup.offset_from(jump)
                                        - (1 as ptrdiff_t);
                                    if (span as size_t) <= OFFSET_MAX as size_t {
                                        break;
                                    }
                                    loop {
                                        esp2 = esp2.offset(-1);
                                        if esp2 == esp {
                                            too_big = true;
                                            break 'emit;
                                        }
                                        if (*esp2).continueOp as ::core::ffi::c_uint
                                            == REOP_ENDALT as ::core::ffi::c_uint
                                        {
                                            break;
                                        }
                                    }
                                }

                                *jump.offset(0 as isize) = JUMP_OFFSET_HI!(span);
                                *jump.offset(1 as isize) = JUMP_OFFSET_LO!(span);

                                if (*(*esp).continueNode).op as ::core::ffi::c_uint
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
                                    header = (*esp).nextTermFixup.offset_from(jump);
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
                }
                REOP_ALT => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).altHead = pc.offset(-(1 as isize));
                    (*emitStateSP).nextAltFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_JUMP as jsbytecode;
                    (*emitStateSP).jumpToJumpFlag = FALSE as JSPackedBool;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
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
                            && ((*t).kid as *mut WCHAR).offset((*(*t).u.flat).length as isize)
                                == (*(*t).next).kid as *mut WCHAR
                        {
                            (*(*t).u.flat).length =
                                (*(*t).u.flat).length.wrapping_add((*(*(*t).next).u.flat).length);
                            (*t).next = (*(*t).next).next;
                        }
                    }
                    if !(*t).kid.is_null() && (*(*t).u.flat).length > 1 as size_t {
                        *pc.offset(-(1 as isize)) = (if ((*state).flags as ::core::ffi::c_int
                            & REG_FOLD as ::core::ffi::c_int)
                            != 0
                        {
                            REOP_FLATi as ::core::ffi::c_int
                        } else {
                            REOP_FLAT as ::core::ffi::c_int
                        }) as jsbytecode;
                        pc = WriteCompactIndex(
                            pc,
                            ((*t).kid as *mut WCHAR).offset_from((*state).cpbegin) as size_t,
                        );
                        pc = WriteCompactIndex(pc, (*(*t).u.flat).length);
                    } else if (*(*t).u.flat).chr < 256 as WCHAR {
                        *pc.offset(-(1 as isize)) = (if ((*state).flags as ::core::ffi::c_int
                            & REG_FOLD as ::core::ffi::c_int)
                            != 0
                        {
                            REOP_FLAT1i as ::core::ffi::c_int
                        } else {
                            REOP_FLAT1 as ::core::ffi::c_int
                        }) as jsbytecode;
                        *pc = (*(*t).u.flat).chr as jsbytecode;
                        pc = pc.offset(1);
                    } else {
                        *pc.offset(-(1 as isize)) = (if ((*state).flags as ::core::ffi::c_int
                            & REG_FOLD as ::core::ffi::c_int)
                            != 0
                        {
                            REOP_UCFLAT1i as ::core::ffi::c_int
                        } else {
                            REOP_UCFLAT1 as ::core::ffi::c_int
                        }) as jsbytecode;
                        SET_ARG!(pc, (*(*t).u.flat).chr);
                        pc = pc.offset(ARG_LEN as isize);
                    }
                }
                REOP_LPAREN => {
                    assert!(!emitStateSP.is_null());
                    pc = WriteCompactIndex(pc, (*t).u.parenIndex);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_RPAREN as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }
                REOP_RPAREN => {
                    pc = WriteCompactIndex(pc, (*t).u.parenIndex);
                }
                REOP_BACKREF => {
                    pc = WriteCompactIndex(pc, (*t).u.parenIndex);
                }
                REOP_ASSERT => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_ASSERTTEST as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }
                REOP_ASSERTTEST | REOP_ASSERTNOTTEST => {
                    if SetForwardJumpOffset((*emitStateSP).nextTermFixup, pc) == 0 {
                        too_big = true;
                        break 'emit;
                    }
                }
                REOP_ASSERT_NOT => {
                    assert!(!emitStateSP.is_null());
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_ASSERTNOTTEST as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }
                REOP_QUANT => {
                    assert!(!emitStateSP.is_null());
                    if (*(*t).u.range).min == 0 as UINT
                        && (*(*t).u.range).max == (1 as UINT).wrapping_neg()
                    {
                        *pc.offset(-(1 as isize)) = (if (*(*t).u.range).greedy != 0 {
                            REOP_STAR
                        } else {
                            REOP_MINIMALSTAR
                        }) as jsbytecode;
                    } else if (*(*t).u.range).min == 0 as UINT
                        && (*(*t).u.range).max == 1 as UINT
                    {
                        *pc.offset(-(1 as isize)) = (if (*(*t).u.range).greedy != 0 {
                            REOP_OPT
                        } else {
                            REOP_MINIMALOPT
                        }) as jsbytecode;
                    } else if (*(*t).u.range).min == 1 as UINT
                        && (*(*t).u.range).max == (1 as UINT).wrapping_neg()
                    {
                        *pc.offset(-(1 as isize)) = (if (*(*t).u.range).greedy != 0 {
                            REOP_PLUS
                        } else {
                            REOP_MINIMALPLUS
                        }) as jsbytecode;
                    } else {
                        if (*(*t).u.range).greedy == 0 {
                            *pc.offset(-(1 as isize)) =
                                REOP_MINIMALQUANT as jsbytecode;
                        }
                        pc = WriteCompactIndex(pc, (*(*t).u.range).min as size_t);
                        /*
                         * Write max + 1 to avoid using size_t(max) + 1 bytes
                         * for (UINT)-1 sentinel.
                         */
                        pc = WriteCompactIndex(
                            pc,
                            (*(*t).u.range).max.wrapping_add(1 as UINT) as size_t,
                        );
                    }
                    (*emitStateSP).nextTermFixup = pc;
                    pc = pc.offset(OFFSET_LEN as isize);
                    (*emitStateSP).continueNode = t;
                    (*emitStateSP).continueOp = REOP_ENDCHILD as jsbytecode;
                    emitStateSP = emitStateSP.offset(1);
                    assert!((emitStateSP.offset_from(emitStateStack) as size_t) <= treeDepth);
                    t = (*t).kid as *mut RENode;
                    op = (*t).op;
                    continue 'emit;
                }
                REOP_ENDCHILD => {
                    if SetForwardJumpOffset((*emitStateSP).nextTermFixup, pc) == 0 {
                        too_big = true;
                        break 'emit;
                    }
                }
                REOP_CLASS => {
                    if (*(*t).u.ucclass).sense == 0 {
                        *pc.offset(-(1 as isize)) =
                            REOP_NCLASS as jsbytecode;
                    }
                    pc = WriteCompactIndex(pc, (*(*t).u.ucclass).index);
                    charSet = (*re).classList.offset((*(*t).u.ucclass).index as isize) as *mut RECharSet;
                    (*charSet).converted = FALSE as JSPackedBool;
                    (*charSet).length = (*(*t).u.ucclass).bmsize;
                    (*charSet).u.src.startIndex = (*(*t).u.ucclass).startIndex;
                    (*charSet).u.src.length = (*(*t).u.ucclass).kidlen;
                    (*charSet).sense = (*(*t).u.ucclass).sense;
                }
                _ => {}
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

    if too_big {
        ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
        pc = core::ptr::null_mut();
    }
    free(emitStateStack as *mut ::core::ffi::c_void);
    return pc;
}
unsafe extern "C" fn ProcessOp(
    state: *mut CompilerState,
    opData: *mut REOpData,
    operandStack: *mut *mut RENode,
    operandSP: i32,
) -> i32 {
    let mut result: *mut RENode = core::ptr::null_mut();
    match (*opData).op {
        REOP_ALT => {
            result = NewRENode(state, REOP_ALT);
            if result.is_null() {
                return (FALSE as i32);
            }
            (*result).kid = *operandStack.offset((operandSP - 2) as isize) as *mut core::ffi::c_void;
            (*result).u.kid2 = *operandStack.offset((operandSP - 1) as isize) as *mut core::ffi::c_void;
            *operandStack.offset((operandSP - 2) as isize) = result;

            if (*state).treeDepth as usize == TREE_DEPTH_MAX {
                ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
                return (FALSE as i32);
            }
            (*state).treeDepth = (*state).treeDepth.wrapping_add(1);

            if (*((*result).kid as *mut RENode)).op == REOP_FLAT
                && (*((*result).u.kid2 as *mut RENode)).op == REOP_FLAT
                && (((*state).flags as i32) & (REG_FOLD as i32)) == 0
            {
                (*result).op = REOP_ALTPREREQ;
                (*(*result).u.altprereq).ch1 = (*(*((*result).kid as *mut RENode)).u.flat).chr;
                (*(*result).u.altprereq).ch2 = (*(*((*result).u.kid2 as *mut RENode)).u.flat).chr;
                (*state).progLength = (*state).progLength.wrapping_add(13);
            } else if (*((*result).kid as *mut RENode)).op == REOP_CLASS
                && (*(*((*result).kid as *mut RENode)).u.ucclass).index < 256
                && (*((*result).u.kid2 as *mut RENode)).op == REOP_FLAT
                && (((*state).flags as i32) & (REG_FOLD as i32)) == 0
            {
                (*result).op = REOP_ALTPREREQ2;
                (*(*result).u.altprereq).ch1 = (*(*((*result).u.kid2 as *mut RENode)).u.flat).chr;
                (*(*result).u.altprereq).ch2 = (*(*((*result).kid as *mut RENode)).u.ucclass).index as WCHAR;
                (*state).progLength = (*state).progLength.wrapping_add(13);
            } else if (*((*result).kid as *mut RENode)).op == REOP_FLAT
                && (*((*result).u.kid2 as *mut RENode)).op == REOP_CLASS
                && (*(*((*result).u.kid2 as *mut RENode)).u.ucclass).index < 256
                && (((*state).flags as i32) & (REG_FOLD as i32)) == 0
            {
                (*result).op = REOP_ALTPREREQ2;
                (*(*result).u.altprereq).ch1 = (*(*((*result).kid as *mut RENode)).u.flat).chr;
                (*(*result).u.altprereq).ch2 = (*(*((*result).u.kid2 as *mut RENode)).u.ucclass).index as WCHAR;
                (*state).progLength = (*state).progLength.wrapping_add(13);
            } else {
                (*state).progLength = (*state).progLength.wrapping_add(7);
            }
        }

        REOP_CONCAT => {
            result = *operandStack.offset((operandSP - 2) as isize);
            while !(*result).next.is_null() {
                result = (*result).next;
            }
            (*result).next = *operandStack.offset((operandSP - 1) as isize);
        }

        REOP_ASSERT | REOP_ASSERT_NOT | REOP_LPARENNON | REOP_LPAREN => {
            ReportRegExpErrorHelper!(state, JSREPORT_ERROR, JSMSG_MISSING_PAREN, (*opData).errPos);
            return (FALSE as i32);
        }

        _ => {}
    }
    return (TRUE as i32);
}
unsafe extern "C" fn FindParenCount(state: *mut CompilerState) -> UINT {
    let mut temp: CompilerState = core::mem::zeroed();
    let mut i: core::ffi::c_int;

    if (*state).flags as core::ffi::c_int & JSREG_FIND_PAREN_COUNT != 0 {
        return OVERFLOW_VALUE;
    }

    temp = core::ptr::read(state);
    temp.flags = (temp.flags as core::ffi::c_int | JSREG_FIND_PAREN_COUNT) as WORD;
    temp.cp = temp.cpbegin;
    temp.parenCount = 0;
    temp.classCount = 0;
    temp.progLength = 0;
    temp.treeDepth = 0;
    temp.classBitmapsMem = 0;
    i = 0;
    while i < (CLASS_CACHE_SIZE as _) {
        temp.classCache[i as usize].start = core::ptr::null();
        i += 1;
    }

    if ParseRegExp(core::ptr::addr_of_mut!(temp)) == 0 {
        (*state).flags = ((*state).flags as core::ffi::c_int | JSREG_FIND_PAREN_ERROR) as WORD;
        return OVERFLOW_VALUE;
    }
    temp.parenCount as UINT
}
unsafe extern "C" fn GetDecimalValue(mut c: WCHAR, mut max: UINT, mut findMax: Option<unsafe extern "C" fn(*mut CompilerState) -> UINT>, mut state: *mut CompilerState) -> UINT {
    let mut value: UINT = JS7_UNDEC!(c) as UINT;
    let mut overflow: BOOL = (value > max
        && (findMax.is_none() || value > (findMax.unwrap_unchecked())(state))) as BOOL;
    assert!(
        max <= ((0 as UINT)
            .wrapping_sub(1 as UINT)
            .wrapping_sub(9 as UINT))
            / (10 as UINT),
    );
    while (*state).cp < (*state).cpend {
        c = *(*state).cp;
        if !JS7_ISDEC!(c) {
            break;
        }
        value = (10 as UINT)
            .wrapping_mul(value)
            .wrapping_add(JS7_UNDEC!(c) as UINT);
        if overflow == 0
            && value > max
            && (findMax.is_none() || value > (findMax.unwrap_unchecked())(state))
        {
            overflow = TRUE as BOOL;
        }
        (*state).cp = (*state).cp.offset(1);
    }
    return if overflow != 0 {
        OVERFLOW_VALUE as UINT
    } else {
        value
    };
}
unsafe extern "C" fn CalculateBitmapSize(state: *mut CompilerState, target: *mut RENode, mut src: *const WCHAR, end: *const WCHAR) -> BOOL {
    let mut max: UINT = 0;
    let mut inRange: BOOL = (FALSE) as BOOL;
    let mut c: WCHAR = 0;
    let mut rangeStart: WCHAR = 0;
    let mut n: UINT = 0;
    let mut digit: UINT = 0;
    let mut nDigits: UINT = 0;
    let mut i: UINT = 0;

    (*(*target).u.ucclass).bmsize = 0 as WORD;
    (*(*target).u.ucclass).sense = TRUE as JSPackedBool;

    if src == end {
        return (TRUE) as BOOL;
    }

    if *src == ('^' as WCHAR) {
        src = src.offset(1);
        (*(*target).u.ucclass).sense = FALSE as JSPackedBool;
    }

    while src != end {
        let mut canStartRange: BOOL = (TRUE) as BOOL;
        let mut localMax: UINT = 0;

        match *src as u32 {
            92 => {
                src = src.offset(1);
                let fresh = src;
                src = src.offset(1);
                c = *fresh;
                let mut hex = false;
                match c as u32 {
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
                        if src < end && RE_IS_LETTER!(*src) {
                            let fresh2 = src;
                            src = src.offset(1);
                            localMax = (*fresh2 as UINT) & 0x1F;
                        } else {
                            src = src.offset(-1);
                            localMax = '\\' as UINT;
                        }
                    }
                    120 => {
                        nDigits = 2;
                        hex = true;
                    }
                    117 => {
                        nDigits = 4;
                        hex = true;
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
                        if ('0' as WCHAR) <= c && c <= ('7' as WCHAR) {
                            src = src.offset(1);
                            n = 8 * n + JS7_UNDEC!(c) as UINT;
                            c = *src;
                            if ('0' as WCHAR) <= c && c <= ('7' as WCHAR) {
                                src = src.offset(1);
                                i = 8 * n + JS7_UNDEC!(c) as UINT;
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
                if hex {
                    n = 0;
                    i = 0;
                    while i < nDigits && src < end {
                        c = *src;
                        src = src.offset(1);
                        if isASCIIHexDigit(c, &mut digit) == 0 {
                            src = src.offset(-((i + 1) as isize));
                            n = '\\' as UINT;
                            break;
                        }
                        n = (n << 4) | digit;
                        i = i.wrapping_add(1);
                    }
                    localMax = n;
                }
            }
            _ => {
                let fresh3 = src;
                src = src.offset(1);
                localMax = *fresh3 as UINT;
            }
        }

        if inRange != 0 {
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
                if *src == ('-' as WCHAR) {
                    src = src.offset(1);
                    inRange = (TRUE) as BOOL;
                    rangeStart = localMax as WCHAR;
                    continue;
                }
            }
            if (((*state).flags as UINT) & (REG_FOLD as UINT)) != 0 {
                rangeStart = localMax as WCHAR;
            }
        }

        if (((*state).flags as UINT) & (REG_FOLD as UINT)) != 0 {
            let mut maxch: WCHAR = localMax as WCHAR;
            i = rangeStart as UINT;
            while i <= localMax {
                let mut uch: WCHAR;
                let mut dch: WCHAR;
                uch = towupper(i as wint_t) as WCHAR;
                dch = towlower(i as wint_t) as WCHAR;
                if (maxch as UINT) < (uch as UINT) {
                    maxch = uch;
                }
                if (maxch as UINT) < (dch as UINT) {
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

    (*(*target).u.ucclass).bmsize = max as WORD;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn ParseMinMaxQuantifier(state: *mut CompilerState, ignoreValues: BOOL) -> INT {
    let mut min: UINT;
    let mut max: UINT;
    let mut c: WCHAR;
    let errp: *const WCHAR = (*state).cp;
    (*state).cp = (*state).cp.add(1);

    c = *(*state).cp;
    if JS7_ISDEC!(c) {
        (*state).cp = (*state).cp.add(1);
        min = GetDecimalValue(c, 0xFFFF, None, state);
        c = *(*state).cp;

        if ignoreValues == 0 && min == OVERFLOW_VALUE {
            return JSMSG_MIN_TOO_BIG;
        }

        if c == (',' as WCHAR) {
            (*state).cp = (*state).cp.add(1);
            c = *(*state).cp;
            if JS7_ISDEC!(c) {
                (*state).cp = (*state).cp.add(1);
                max = GetDecimalValue(c, 0xFFFF, None, state);
                c = *(*state).cp;
                if ignoreValues == 0 && max == OVERFLOW_VALUE {
                    return JSMSG_MAX_TOO_BIG;
                }
                if ignoreValues == 0 && min > max {
                    return JSMSG_OUT_OF_ORDER;
                }
            } else {
                max = -(1 as INT) as UINT;
            }
        } else {
            max = min;
        }
        if c == ('}' as WCHAR) {
            (*state).result = NewRENode(state, REOP_QUANT);
            if (*state).result.is_null() {
                return JSMSG_OUT_OF_MEMORY;
            }
            (*(*(*state).result).u.range).min = min;
            (*(*(*state).result).u.range).max = max;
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

    (*state).cp = errp;
    return -(1 as INT);
}

unsafe fn ParseQuantifier(state: *mut CompilerState) -> BOOL {
    let term: *mut RENode = (*state).result;
    let mut quant = false;
    if (*state).cp < (*state).cpend {
        let c: WCHAR = *(*state).cp;
        if c == '+' as WCHAR {
            (*state).result = NewRENode(state, REOP_QUANT);
            if (*state).result.is_null() {
                return (FALSE) as BOOL;
            }
            (*(*(*state).result).u.range).min = 1 as UINT;
            (*(*(*state).result).u.range).max = (1 as UINT).wrapping_neg();
            (*state).progLength = (*state).progLength.wrapping_add(4 as size_t);
            quant = true;
        } else if c == '*' as WCHAR {
            (*state).result = NewRENode(state, REOP_QUANT);
            if (*state).result.is_null() {
                return (FALSE) as BOOL;
            }
            (*(*(*state).result).u.range).min = 0 as UINT;
            (*(*(*state).result).u.range).max = (1 as UINT).wrapping_neg();
            (*state).progLength = (*state).progLength.wrapping_add(4 as size_t);
            quant = true;
        } else if c == '?' as WCHAR {
            (*state).result = NewRENode(state, REOP_QUANT);
            if (*state).result.is_null() {
                return (FALSE) as BOOL;
            }
            (*(*(*state).result).u.range).min = 0 as UINT;
            (*(*(*state).result).u.range).max = 1 as UINT;
            (*state).progLength = (*state).progLength.wrapping_add(4 as size_t);
            quant = true;
        } else if c == '{' as WCHAR {
            let err: INT = ParseMinMaxQuantifier(state, (FALSE) as BOOL);
            if err == 0 {
                quant = true;
            } else if err == -(1 as INT) {
                return (TRUE) as BOOL;
            } else {
                ReportRegExpErrorHelper!(state, JSREPORT_ERROR, err, core::ptr::null());
                return (FALSE) as BOOL;
            }
        }
    }
    if !quant {
        return (TRUE) as BOOL;
    }

    if (*state).treeDepth as usize == TREE_DEPTH_MAX as usize {
        ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
        return (FALSE) as BOOL;
    }

    (*state).treeDepth = (*state).treeDepth.wrapping_add(1);
    (*state).cp = (*state).cp.offset(1);
    (*(*state).result).kid = term as *mut core::ffi::c_void;
    if (*state).cp < (*state).cpend && *(*state).cp == '?' as WCHAR {
        (*state).cp = (*state).cp.offset(1);
        (*(*(*state).result).u.range).greedy = FALSE as JSPackedBool;
    } else {
        (*(*(*state).result).u.range).greedy = TRUE as JSPackedBool;
    }
    return (TRUE) as BOOL;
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
    let mut operatorStackSize: INT = (INITIAL_STACK_SIZE) as INT;
    let mut operandSP: INT = 0;
    let mut operandStackSize: INT = (INITIAL_STACK_SIZE) as INT;

    if (*state).cp == (*state).cpend {
        (*state).result = NewRENode(state, REOP_EMPTY);
        return ((*state).result != core::ptr::null_mut()) as BOOL;
    }

    operatorStack = malloc(
        (core::mem::size_of::<REOpData>() as size_t).wrapping_mul(operatorStackSize as size_t),
    ) as *mut REOpData;
    if operatorStack.is_null() {
        return (FALSE) as BOOL;
    }

    'out: {
        operandStack = malloc(
            (core::mem::size_of::<*mut RENode>() as size_t).wrapping_mul(operandStackSize as size_t),
        ) as *mut *mut RENode;
        if operandStack.is_null() {
            break 'out;
        }

        'main: loop {
            parenIndex = (*state).parenCount;
            let mut pushOp: bool = false;
            let mut pushOperand: bool = false;

            if (*state).cp == (*state).cpend {
                if operatorSP >= operandSP {
                    operand = NewRENode(state, REOP_EMPTY);
                    if operand.is_null() {
                        break 'out;
                    }
                    pushOperand = true;
                }
            } else {
                let c = *(*state).cp as i32;
                match c {
                    40 => {
                        (*state).cp = (*state).cp.offset(1);
                        if (*state).cp.offset(1 as isize) < (*state).cpend
                            && *(*state).cp as i32 == '?' as i32
                            && (*(*state).cp.offset(1 as isize) as i32 == '=' as i32
                                || *(*state).cp.offset(1 as isize) as i32 == '!' as i32
                                || *(*state).cp.offset(1 as isize) as i32 == ':' as i32)
                        {
                            match *(*state).cp.offset(1 as isize) as i32 {
                                61 => {
                                    op = REOP_ASSERT;
                                    (*state).progLength += 4 as size_t;
                                }
                                33 => {
                                    op = REOP_ASSERT_NOT;
                                    (*state).progLength += 4 as size_t;
                                }
                                _ => {
                                    op = REOP_LPARENNON;
                                }
                            }
                            (*state).cp = (*state).cp.offset(2 as isize);
                        } else {
                            op = REOP_LPAREN;
                            (*state).progLength += (2 as size_t)
                                .wrapping_mul(
                                    (1 as size_t)
                                        .wrapping_add(GetCompactIndexWidth(parenIndex)),
                                );
                            (*state).parenCount = (*state).parenCount.wrapping_add(1);
                            if (*state).parenCount == 65535 as size_t {
                                ReportRegExpError!(
                                    state,
                                    JSREPORT_ERROR,
                                    JSMSG_TOO_MANY_PARENS,
                                );
                                break 'out;
                            }
                        }
                        pushOp = true;
                    }
                    41 | 124 => {
                        if c == 41 {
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
                                if (*operatorStack.offset(i as isize)).op as i32 == REOP_ASSERT
                                    || (*operatorStack.offset(i as isize)).op as i32 == REOP_ASSERT_NOT
                                    || (*operatorStack.offset(i as isize)).op as i32 == REOP_LPARENNON
                                    || (*operatorStack.offset(i as isize)).op as i32 == REOP_LPAREN
                                {
                                    break;
                                }
                                i -= 1;
                            }
                        }
                        operand = NewRENode(state, REOP_EMPTY);
                        if operand.is_null() {
                            break 'out;
                        }
                        pushOperand = true;
                    }
                    _ => {
                        if ParseTerm(state) == 0 {
                            break 'out;
                        }
                        operand = (*state).result;
                        pushOperand = true;
                    }
                }
            }

            if pushOperand {
                if operandSP == operandStackSize {
                    let mut tmp: *mut *mut RENode;
                    operandStackSize += operandStackSize;
                    tmp = realloc(
                        operandStack as *mut core::ffi::c_void,
                        (core::mem::size_of::<*mut RENode>() as size_t)
                            .wrapping_mul(operandStackSize as size_t),
                    ) as *mut *mut RENode;
                    if tmp.is_null() {
                        break 'out;
                    }
                    operandStack = tmp;
                }
                *operandStack.offset(operandSP as isize) = operand;
                operandSP += 1;
            }

            if !pushOp {
                'restart: loop {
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
                        assert!((operandSP == 1));
                        (*state).result = *operandStack.offset(0 as isize);
                        result = (TRUE) as BOOL;
                        break 'out;
                    }

                    match *(*state).cp as i32 {
                        124 => {
                            (*state).cp = (*state).cp.offset(1);
                            while operatorSP != 0
                                && (*operatorStack.offset((operatorSP - 1) as isize)).op
                                    as i32
                                    == REOP_CONCAT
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
                            pushOp = true;
                            break 'restart;
                        }
                        41 => {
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
                                if (*operatorStack.offset(i as isize)).op as i32 == REOP_ASSERT
                                    || (*operatorStack.offset(i as isize)).op as i32 == REOP_ASSERT_NOT
                                    || (*operatorStack.offset(i as isize)).op as i32 == REOP_LPARENNON
                                    || (*operatorStack.offset(i as isize)).op as i32 == REOP_LPAREN
                                {
                                    break;
                                }
                                i -= 1;
                            }
                            (*state).cp = (*state).cp.offset(1);

                            loop {
                                assert!((operatorSP != 0));
                                operatorSP -= 1;
                                let mut doQuant: bool = false;
                                match (*operatorStack.offset(operatorSP as isize)).op as i32 {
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
                                        assert!((operandSP != 0));
                                        (*operand).kid = *operandStack
                                            .offset((operandSP - 1) as isize)
                                            as *mut core::ffi::c_void;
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
                                        (*state).treeDepth = (*state).treeDepth.wrapping_add(1);
                                        doQuant = true;
                                    }
                                    REOP_LPARENNON => {
                                        doQuant = true;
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
                                if doQuant {
                                    (*state).result =
                                        *operandStack.offset((operandSP - 1) as isize);
                                    if ParseQuantifier(state) == 0 {
                                        break 'out;
                                    }
                                    *operandStack
                                        .offset((operandSP - 1) as isize) =
                                        (*state).result;
                                    continue 'restart;
                                }
                            }
                        }
                        123 => {
                            let errp: *const WCHAR = (*state).cp;
                            if ParseMinMaxQuantifier(state, (TRUE) as BOOL)
                                < 0
                            {
                                op = REOP_CONCAT;
                                pushOp = true;
                                break 'restart;
                            }
                            (*state).cp = errp;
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
                            op = REOP_CONCAT;
                            pushOp = true;
                            break 'restart;
                        }
                    }
                }
            }

            if operatorSP == operatorStackSize {
                let mut tmp: *mut REOpData;
                operatorStackSize += operatorStackSize;
                tmp = realloc(
                    operatorStack as *mut core::ffi::c_void,
                    (core::mem::size_of::<REOpData>() as size_t)
                        .wrapping_mul(operatorStackSize as size_t),
                ) as *mut REOpData;
                if tmp.is_null() {
                    break 'out;
                }
                operatorStack = tmp;
            }
            (*operatorStack.offset(operatorSP as isize)).op = op;
            (*operatorStack.offset(operatorSP as isize)).errPos = (*state).cp;
            (*operatorStack.offset(operatorSP as isize)).parenIndex = parenIndex;
            operatorSP += 1;
        }
    }

    free(operatorStack as *mut core::ffi::c_void);
    free(operandStack as *mut core::ffi::c_void);
    return result;
}
unsafe extern "C" fn PushBackTrackState(gData: *mut REGlobalData, op: REOp, target: *mut jsbytecode, x: *mut match_state_t, cp: *const WCHAR, parenIndex: size_t, parenCount: size_t) -> *mut REBackTrackData {
    let mut i: size_t;
    let mut result: *mut REBackTrackData = ((*gData).backTrackSP as *mut u8).offset((*gData).cursz as isize) as *mut REBackTrackData;

    let sz: size_t = core::mem::size_of::<REBackTrackData>() as size_t
        + (*gData).stateStackTop * core::mem::size_of::<REProgState>() as size_t
        + parenCount * core::mem::size_of::<RECapture>() as size_t;

    let btsize: ptrdiff_t = (*gData).backTrackStackSize as ptrdiff_t;
    let mut btincr: ptrdiff_t = (result as *mut u8).offset(sz as isize).offset_from(((*gData).backTrackStack as *mut u8).offset(btsize as isize));

    JS_COUNT_OPERATION!((*gData).cx, JSOW_JUMP * (1 + parenCount));
    if btincr > 0 as ptrdiff_t {
        let offset: ptrdiff_t = (result as *mut u8).offset_from((*gData).backTrackStack as *mut u8);

        JS_COUNT_OPERATION!((*gData).cx, JSOW_ALLOCATION);
        btincr = ((btincr + btsize - 1 as ptrdiff_t) / btsize) * btsize;
        (*gData).backTrackStack = heap_pool_grow((*gData).pool, (*gData).backTrackStack as *mut core::ffi::c_void, btsize as DWORD, btincr as DWORD) as *mut REBackTrackData;
        if (*gData).backTrackStack.is_null() {
            throw_error((*gData).cx as *mut script_ctx_t, E_OUTOFMEMORY, RUSTCONV_WSTR_96A296D224F2.as_ptr());
            (*gData).ok = FALSE as BOOL;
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
        (result.offset(1 as isize)) as *mut core::ffi::c_void,
        (*gData).stateStack as *const core::ffi::c_void,
        core::mem::size_of::<REProgState>() as size_t * (*result).saveStateStackTop,
    );

    if parenCount != 0 as size_t {
        memcpy(
            ((result.offset(1 as isize)) as *mut u8).offset(
                (core::mem::size_of::<REProgState>() as size_t * (*result).saveStateStackTop) as isize,
            ) as *mut core::ffi::c_void,
            (*x).parens.as_mut_ptr().add(parenIndex) as *const core::ffi::c_void,
            core::mem::size_of::<RECapture>() as size_t * parenCount,
        );
        i = 0 as size_t;
        while i != parenCount {
            (*(*x).parens.as_mut_ptr().add((parenIndex + i) as usize)).index = -(1 as ptrdiff_t);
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
    if length > (*gData).cpend.offset_from((*x).cp) as size_t {
        return core::ptr::null_mut();
    }
    i = 0;
    while i != length {
        if towupper(*matchChars.add(i) as wint_t) as ::core::ffi::c_int
            != towupper(*(*x).cp.add(i) as wint_t) as ::core::ffi::c_int
        {
            return core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
    (*x).cp = (*x).cp.add(length);
    x
}
unsafe extern "C" fn BackrefMatcher(
    gData: *mut REGlobalData,
    x: *mut match_state_t,
    parenIndex: size_t,
) -> *mut match_state_t {
    let mut len: size_t;
    let mut i: size_t;
    let mut parenContent: *const WCHAR;
    let cap: *mut RECapture = core::ptr::addr_of_mut!((*(*x).parens.as_mut_ptr().add(parenIndex as usize)));

    if (*cap).index == -1 {
        return x;
    }

    len = (*cap).length;
    if (*x).cp.add(len as usize) > (*gData).cpend {
        return core::ptr::null_mut();
    }

    parenContent = (*gData).cpbegin.add((*cap).index as usize);
    if ((*(*gData).regexp).flags as core::ffi::c_int & (REG_FOLD as i32)) != 0 {
        i = 0;
        while i < len {
            if towupper(*parenContent.add(i as usize) as wint_t) as core::ffi::c_int
                != towupper(*(*x).cp.add(i as usize) as wint_t) as core::ffi::c_int
            {
                return core::ptr::null_mut();
            }
            i = i.wrapping_add(1);
        }
    } else {
        i = 0;
        while i < len {
            if *parenContent.add(i as usize) as core::ffi::c_int
                != *(*x).cp.add(i as usize) as core::ffi::c_int
            {
                return core::ptr::null_mut();
            }
            i = i.wrapping_add(1);
        }
    }

    (*x).cp = (*x).cp.add(len as usize);
    x
}
unsafe extern "C" fn AddCharacterToCharSet(cs: *mut RECharSet, c: WCHAR) {
    let byteIndex: UINT = (c >> 3) as UINT;
    assert!(c <= (*cs).length);
    *(*cs).u.bits.add(byteIndex as usize) |= ((1 << (c & 0x7)) as BYTE);
}
unsafe extern "C" fn AddCharacterRangeToCharSet(cs: *mut RECharSet, mut c1: UINT, mut c2: UINT) {
    let mut i: UINT;
    let byteIndex1: UINT = c1 >> 3;
    let byteIndex2: UINT = c2 >> 3;

    assert!(c2 <= (*cs).length as UINT && c1 <= c2);

    c1 &= 0x7;
    c2 &= 0x7;

    if byteIndex1 == byteIndex2 {
        *(*cs).u.bits.offset(byteIndex1 as isize) |= (((0xFF as BYTE) >> (7 - (c2 - c1))) << c1) as BYTE;
    } else {
        *(*cs).u.bits.offset(byteIndex1 as isize) |= ((0xFF as BYTE) << c1) as BYTE;
        i = byteIndex1 + 1;
        while i < byteIndex2 {
            *(*cs).u.bits.offset(i as isize) = 0xFF as BYTE;
            i += 1;
        }
        *(*cs).u.bits.offset(byteIndex2 as isize) |= ((0xFF as BYTE) >> (7 - c2)) as BYTE;
    }
}
unsafe extern "C" fn ProcessCharSet(gData: *mut REGlobalData, charSet: *mut RECharSet) -> BOOL {
    let mut src: *const WCHAR = core::ptr::null();
    let mut end: *const WCHAR = core::ptr::null();
    let mut inRange: BOOL = FALSE as BOOL;
    let mut rangeStart: WCHAR = 0 as WCHAR;
    let mut byteLength: UINT = 0;
    let mut n: UINT = 0;
    let mut c: WCHAR = 0;
    let mut thisCh: WCHAR = 0;
    let mut nDigits: INT = 0;
    let mut i: INT = 0;

    assert!((*charSet).converted == 0);
    assert!((1 as size_t) <= (*charSet).u.src.startIndex);
    assert!((*charSet).u.src.startIndex < (*(*gData).regexp).source_len as size_t);
    assert!(
        (*charSet).u.src.length
            <= ((*(*gData).regexp).source_len as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_sub((*charSet).u.src.startIndex),
    );

    (*charSet).converted = TRUE as JSPackedBool;
    src = (*(*gData).regexp)
        .source
        .offset((*charSet).u.src.startIndex as isize);

    end = src.offset((*charSet).u.src.length as isize);

    assert!(
        *src.offset(-(1 as isize)) as INT == '[' as INT
            && *end.offset(0 as isize) as INT == ']' as INT,
    );

    byteLength = ((((*charSet).length as UINT) >> (3 as UINT))
        + (1 as UINT));
    (*charSet).u.bits = malloc(byteLength as size_t) as *mut BYTE;
    if (*charSet).u.bits.is_null() {
        throw_error(
            (*gData).cx as *mut script_ctx_t,
            E_OUTOFMEMORY as HRESULT,
            RUSTCONV_WSTR_96A296D224F2.as_ptr(),
        );
        (*gData).ok = FALSE as BOOL;
        return FALSE as BOOL;
    }
    memset(
        (*charSet).u.bits as *mut core::ffi::c_void,
        0 as INT,
        byteLength as size_t,
    );

    if src == end {
        return TRUE as BOOL;
    }

    if *src as INT == '^' as INT {
        assert!((*charSet).sense as INT == FALSE as INT);
        src = src.offset(1);
    } else {
        assert!((*charSet).sense as INT == TRUE as INT);
    }

    while src != end {
        match *src as INT {
            92 => {
                src = src.offset(1);
                let fresh67 = src;
                src = src.offset(1);
                c = *fresh67;

                let mut lexHex = false;
                match c as INT {
                    98 => thisCh = 0x8 as WCHAR,
                    102 => thisCh = 0xC as WCHAR,
                    110 => thisCh = 0xA as WCHAR,
                    114 => thisCh = 0xD as WCHAR,
                    116 => thisCh = 0x9 as WCHAR,
                    118 => thisCh = 0xB as WCHAR,
                    99 => {
                        if src < end && JS_ISWORD!(*src as INT) {
                            let fresh68 = src;
                            src = src.offset(1);
                            thisCh = (*fresh68 & (0x1F as WCHAR)) as WCHAR;
                        } else {
                            src = src.offset(-1);
                            thisCh = '\\' as WCHAR;
                        }
                    }
                    120 => {
                        nDigits = 2 as INT;
                        lexHex = true;
                    }
                    117 => {
                        nDigits = 4 as INT;
                        lexHex = true;
                    }
                    48..=55 => {
                        n = JS7_UNDEC!(c as INT) as UINT;
                        c = *src;
                        if '0' as INT <= c as INT && c as INT <= '7' as INT {
                            src = src.offset(1);
                            n = (8 as UINT)
                                .wrapping_mul(n)
                                .wrapping_add(JS7_UNDEC!(c as INT) as UINT);
                            c = *src;
                            if '0' as INT <= c as INT && c as INT <= '7' as INT {
                                src = src.offset(1);
                                i = (8 as UINT)
                                    .wrapping_mul(n)
                                    .wrapping_add(JS7_UNDEC!(c as INT) as UINT)
                                    as INT;
                                if i <= 0o377 as INT {
                                    n = i as UINT;
                                } else {
                                    src = src.offset(-1);
                                }
                            }
                        }
                        thisCh = n as WCHAR;
                    }
                    100 => {
                        AddCharacterRangeToCharSet(charSet, '0' as UINT, '9' as UINT);
                        continue;
                    }
                    68 => {
                        AddCharacterRangeToCharSet(
                            charSet,
                            0 as UINT,
                            ('0' as UINT) - (1 as UINT),
                        );
                        AddCharacterRangeToCharSet(
                            charSet,
                            (('9' as INT + 1 as INT) as WCHAR) as UINT,
                            ((*charSet).length as WCHAR) as UINT,
                        );
                        continue;
                    }
                    115 => {
                        i = (*charSet).length as INT;
                        while i >= 0 as INT {
                            if iswspace((i) as u16) != 0 {
                                AddCharacterToCharSet(charSet, i as WCHAR);
                            }
                            i -= 1;
                        }
                        continue;
                    }
                    83 => {
                        i = (*charSet).length as INT;
                        while i >= 0 as INT {
                            if iswspace((i) as u16) == 0 {
                                AddCharacterToCharSet(charSet, i as WCHAR);
                            }
                            i -= 1;
                        }
                        continue;
                    }
                    119 => {
                        i = (*charSet).length as INT;
                        while i >= 0 as INT {
                            if JS_ISWORD!(i) {
                                AddCharacterToCharSet(charSet, i as WCHAR);
                            }
                            i -= 1;
                        }
                        continue;
                    }
                    87 => {
                        i = (*charSet).length as INT;
                        while i >= 0 as INT {
                            if !JS_ISWORD!(i) {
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
                        if isASCIIHexDigit(c, &mut digit) == 0 {
                            src = src.offset(-((i + 1 as INT) as isize));
                            n = '\\' as UINT;
                            break;
                        }
                        n = (n << (4 as UINT)) | digit;
                        i += 1;
                    }
                    thisCh = n as WCHAR;
                }
            }
            _ => {
                let fresh70 = src;
                src = src.offset(1);
                thisCh = *fresh70;
            }
        }

        if inRange != 0 {
            if ((*(*gData).regexp).flags as INT & (REG_FOLD as INT)) != 0 {
                assert!(rangeStart as INT <= thisCh as INT);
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
            inRange = FALSE as BOOL;
        } else {
            if ((*(*gData).regexp).flags as INT & (REG_FOLD as INT)) != 0 {
                AddCharacterToCharSet(
                    charSet,
                    towupper(thisCh as wint_t) as WCHAR,
                );
                AddCharacterToCharSet(
                    charSet,
                    towlower(thisCh as wint_t) as WCHAR,
                );
            } else {
                AddCharacterToCharSet(charSet, thisCh);
            }
            if src < end.offset(-(1 as isize)) {
                if *src as INT == '-' as INT {
                    src = src.offset(1);
                    inRange = TRUE as BOOL;
                    rangeStart = thisCh;
                }
            }
        }
    }
    return TRUE as BOOL;
}
unsafe extern "C" fn ReallocStateStack(gData: *mut REGlobalData) -> BOOL {
    let limit: size_t = (*gData).stateStackLimit;
    let sz: size_t = (::core::mem::size_of::<REProgState>() as size_t).wrapping_mul(limit);
    (*gData).stateStack = heap_pool_grow(
        (*gData).pool,
        (*gData).stateStack as *mut ::core::ffi::c_void,
        sz as DWORD,
        sz as DWORD,
    ) as *mut REProgState;
    if (*gData).stateStack.is_null() {
        throw_error(
            (*gData).cx as *mut script_ctx_t,
            E_OUTOFMEMORY,
            RUSTCONV_WSTR_96A296D224F2.as_ptr(),
        );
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

    'sw: {
        match op {
            REOP_EMPTY => {
                result = x;
            }
            REOP_BOL => {
                if (*x).cp != (*gData).cpbegin {
                    if ((*(*gData).regexp).flags as u32 & (REG_MULTILINE as u32)) == 0 {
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
                    if ((*(*gData).regexp).flags as u32 & (REG_MULTILINE as u32)) == 0 {
                        break 'sw;
                    }
                    if !RE_IS_LINE_TERM!(*(*x).cp) {
                        break 'sw;
                    }
                }
                result = x;
            }
            REOP_WBDRY => {
                let a = (*x).cp == (*gData).cpbegin
                    || !JS_ISWORD!(*(*x).cp.offset(-(1 as isize)));
                let b = (*x).cp != (*gData).cpend && JS_ISWORD!(*(*x).cp);
                if a ^ !b {
                    result = x;
                }
            }
            REOP_WNONBDRY => {
                let a = (*x).cp == (*gData).cpbegin
                    || !JS_ISWORD!(*(*x).cp.offset(-(1 as isize)));
                let b = (*x).cp != (*gData).cpend && JS_ISWORD!(*(*x).cp);
                if a ^ b {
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
                pc = ReadCompactIndex(pc, &mut parenIndex);
                assert!(parenIndex < (*(*gData).regexp).parenCount);
                result = BackrefMatcher(gData, x, parenIndex);
            }
            REOP_FLAT => {
                pc = ReadCompactIndex(pc, &mut offset);
                assert!(offset < ((*(*gData).regexp).source_len) as _);
                pc = ReadCompactIndex(pc, &mut length);
                assert!(1 <= length);
                assert!(length <= ((*(*gData).regexp).source_len - (offset) as u32) as _);
                if length <= ((*gData).cpend.offset_from((*x).cp) as size_t) {
                    source = (*(*gData).regexp).source.offset(offset as isize);
                    index = 0 as size_t;
                    while index != length {
                        if *source.add(index as usize) != *(*x).cp.add(index as usize) {
                            return core::ptr::null_mut();
                        }
                        index += 1;
                    }
                    (*x).cp = (*x).cp.add(length as usize);
                    result = x;
                }
            }
            REOP_FLAT1 => {
                matchCh = *pc as WCHAR;
                pc = pc.add(1);
                if (*x).cp != (*gData).cpend && *(*x).cp == matchCh {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_FLATi => {
                pc = ReadCompactIndex(pc, &mut offset);
                assert!(offset < ((*(*gData).regexp).source_len) as _);
                pc = ReadCompactIndex(pc, &mut length);
                assert!(1 <= length);
                assert!(length <= ((*(*gData).regexp).source_len - (offset) as u32) as _);
                source = (*(*gData).regexp).source;
                result = FlatNIMatcher(gData, x, source.offset(offset as isize), length);
            }
            REOP_FLAT1i => {
                matchCh = *pc as WCHAR;
                pc = pc.add(1);
                if (*x).cp != (*gData).cpend
                    && towupper(*(*x).cp as wint_t)
                        == towupper(matchCh as wint_t)
                {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_UCFLAT1 => {
                matchCh = GET_ARG!(pc) as WCHAR;
                pc = pc.add(ARG_LEN as usize);
                if (*x).cp != (*gData).cpend && *(*x).cp == matchCh {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_UCFLAT1i => {
                matchCh = GET_ARG!(pc) as WCHAR;
                pc = pc.add(ARG_LEN as usize);
                if (*x).cp != (*gData).cpend
                    && towupper(*(*x).cp as wint_t)
                        == towupper(matchCh as wint_t)
                {
                    result = x;
                    (*result).cp = (*result).cp.offset(1);
                }
            }
            REOP_CLASS => {
                pc = ReadCompactIndex(pc, &mut index);
                assert!(index < (*(*gData).regexp).classCount);
                if (*x).cp != (*gData).cpend {
                    charSet = (*(*gData).regexp).classList.offset(index as isize) as *mut RECharSet;
                    assert!((*charSet).converted != 0);
                    ch = *(*x).cp;
                    index = ((ch as u32) >> (3 as u32)) as size_t;
                    if ((*charSet).length as u32) != (0 as u32)
                        && (ch as u32) <= ((*charSet).length as u32)
                        && (((*(*charSet).u.bits.offset(index as isize)) as u32)
                            & ((1 as u32) << ((ch as u32) & (0x7 as u32))))
                            != 0
                    {
                        result = x;
                        (*result).cp = (*result).cp.offset(1);
                    }
                }
            }
            REOP_NCLASS => {
                pc = ReadCompactIndex(pc, &mut index);
                assert!(index < (*(*gData).regexp).classCount);
                if (*x).cp != (*gData).cpend {
                    charSet = (*(*gData).regexp).classList.offset(index as isize) as *mut RECharSet;
                    assert!((*charSet).converted != 0);
                    ch = *(*x).cp;
                    index = ((ch as u32) >> (3 as u32)) as size_t;
                    if ((*charSet).length as u32) == (0 as u32)
                        || (ch as u32) > ((*charSet).length as u32)
                        || (((*(*charSet).u.bits.offset(index as isize)) as u32)
                            & ((1 as u32) << ((ch as u32) & (0x7 as u32))))
                            == 0
                    {
                        result = x;
                        (*result).cp = (*result).cp.offset(1);
                    }
                }
            }
            _ => {
                assert!(FALSE != 0);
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
    core::ptr::null_mut()
}
unsafe extern "C" fn MatchRegExp(gData: *mut REGlobalData, x: *mut match_state_t) -> *mut match_state_t {
    let mut result: *mut match_state_t;
    let cp: *const WCHAR = (*x).cp;
    let mut cp2: *const WCHAR;
    let mut j: UINT;
    cp2 = cp;
    while cp2 <= (*gData).cpend {
        (*gData).skipped = cp2.offset_from(cp) as ptrdiff_t;
        (*x).cp = cp2;
        j = 0;
        while (j as size_t) < (*(*gData).regexp).parenCount {
            (*(*x).parens.as_mut_ptr().add(j as usize)).index = -(1 as ptrdiff_t);
            j = j.wrapping_add(1);
        }
        result = ExecuteREBytecode(gData, x);
        if (*gData).ok == 0
            || !result.is_null()
            || ((*(*gData).regexp).flags & REG_STICKY) != 0
        {
            return result;
        }
        (*gData).backTrackSP = (*gData).backTrackStack;
        (*gData).cursz = 0;
        (*gData).stateStackTop = 0;
        cp2 = cp.offset((*gData).skipped as isize);
        cp2 = cp2.offset(1);
    }
    core::ptr::null_mut::<match_state_t>()
}
unsafe extern "C" fn InitMatch(re: *mut regexp_t, cx: *mut core::ffi::c_void, pool: *mut heap_pool_t, gData: *mut REGlobalData) -> HRESULT {
    let mut i: UINT;
    'bad: {
        (*gData).backTrackStackSize = INITIAL_BACKTRACK as size_t;
        (*gData).backTrackStack = heap_pool_alloc((*gData).pool, INITIAL_BACKTRACK as DWORD) as *mut REBackTrackData;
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
            ((core::mem::size_of::<REProgState>() as usize).wrapping_mul(INITIAL_STATESTACK as usize)) as DWORD,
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
                && ProcessCharSet(gData, (*re).classList.offset(i as isize) as *mut RECharSet) == 0
            {
                return E_FAIL;
            }
            i = i.wrapping_add(1);
        }

        return S_OK;
    }
    (*gData).ok = FALSE as BOOL;
    return E_OUTOFMEMORY;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_execute(regexp: *mut regexp_t, cx: *mut core::ffi::c_void, pool: *mut heap_pool_t, str: *const WCHAR, str_len: DWORD, result: *mut match_state_t) -> HRESULT {
    let mut res: *mut match_state_t;
    let mut gData: REGlobalData = core::mem::zeroed();
    let mark: *mut heap_pool_t = heap_pool_mark(pool);
    let str_beg: *const WCHAR = (*result).cp;
    let mut hres: HRESULT;

    assert!(!(*result).cp.is_null());

    gData.cpbegin = str;
    gData.cpend = str.offset(str_len as isize);
    gData.start = (*result).cp.offset_from(str) as _;
    gData.skipped = 0;
    gData.pool = pool;

    hres = InitMatch(regexp, cx, pool, &mut gData);
    if hres < 0 {
        WARN!(b"InitMatch failed\n\0".as_ptr() as PCHAR);
        heap_pool_clear(mark);
        return hres;
    }

    res = MatchRegExp(&mut gData, result);
    heap_pool_clear(mark);
    if gData.ok == 0 {
        WARN!(b"MatchRegExp failed\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if res.is_null() {
        (*result).match_len = 0;
        return S_FALSE;
    }

    (*result).match_len = (((*result).cp.offset_from(str_beg) as isize) - (gData.skipped as isize)) as DWORD;
    (*result).paren_count = (*regexp).parenCount as DWORD;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn regexp_destroy(re: *mut regexp_t) {
    if !(*re).classList.is_null() {
        let mut i: UINT = 0;
        while (i as size_t) < (*re).classCount {
            if (*(*re).classList.add(i as usize)).converted != 0 {
                free((*(*re).classList.add(i as usize)).u.bits as *mut core::ffi::c_void);
            }
            (*(*re).classList.add(i as usize)).u.bits = core::ptr::null_mut();
            i = i.wrapping_add(1);
        }
        free((*re).classList as *mut core::ffi::c_void);
    }
    free(re as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn regexp_new(cx: *mut ::core::ffi::c_void, pool: *mut heap_pool_t, str: *const WCHAR, str_len: DWORD, flags: WORD, flat: BOOL) -> *mut regexp_t {
    let mut re: *mut regexp_t = core::ptr::null_mut();
    let mut mark: *mut heap_pool_t = core::ptr::null_mut();
    let mut state: CompilerState = core::mem::zeroed();
    let mut resize: size_t = 0;
    let mut endPC: *mut jsbytecode = core::ptr::null_mut();
    let mut i: UINT = 0;
    let mut len: size_t = 0;

    re = core::ptr::null_mut();
    mark = heap_pool_mark(pool);
    len = str_len as size_t;

    state.context = cx as *mut script_ctx_t;
    state.pool = pool;
    state.cp = str;
    'out: {
        if state.cp.is_null() {
            break 'out;
        }
        state.cpbegin = state.cp;
        state.cpend = state.cp.add(len);
        state.flags = flags;
        state.parenCount = 0;
        state.classCount = 0;
        state.progLength = 0;
        state.treeDepth = 0;
        state.classBitmapsMem = 0;
        i = 0;
        while i < (CLASS_CACHE_SIZE as UINT) {
            state.classCache[i as usize].start = core::ptr::null();
            i = i.wrapping_add(1);
        }

        if len != 0 && flat != 0 {
            state.result = NewRENode(&mut state, REOP_FLAT);
            if state.result.is_null() {
                break 'out;
            }
            (*(*state.result).u.flat).chr = *state.cpbegin;
            (*(*state.result).u.flat).length = len;
            (*state.result).kid = state.cpbegin as *mut core::ffi::c_void;
            /* Flat bytecode: REOP_FLAT compact(string_offset) compact(len). */
            state.progLength += 1
                + GetCompactIndexWidth(0)
                + GetCompactIndexWidth(len);
        } else {
            if ParseRegExp(&mut state) == 0 {
                break 'out;
            }
        }

        resize = core::mem::offset_of!(regexp_t, program) + state.progLength + 1;
        re = malloc(resize) as *mut regexp_t;
        if re.is_null() {
            break 'out;
        }

        assert!(state.classBitmapsMem <= CLASS_BITMAPS_MEM_LIMIT);
        (*re).classCount = state.classCount;
        if (*re).classCount != 0 {
            (*re).classList = malloc(
                (*re).classCount * core::mem::size_of::<RECharSet>() as size_t,
            ) as *mut RECharSet;
            if (*re).classList.is_null() {
                regexp_destroy(re);
                re = core::ptr::null_mut();
                break 'out;
            }
            i = 0;
            while (i as size_t) < (*re).classCount {
                (*(*re).classList.offset(i as isize)).converted = (FALSE as u8);
                i = i.wrapping_add(1);
            }
        } else {
            (*re).classList = core::ptr::null_mut();
        }

        endPC = EmitREBytecode(
            &mut state,
            re,
            state.treeDepth,
            core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode,
            state.result,
        );
        if endPC.is_null() {
            regexp_destroy(re);
            re = core::ptr::null_mut();
            break 'out;
        }
        *endPC = (REOP_END as u8);
        endPC = endPC.add(1);
        /*
         * Check whether size was overestimated and shrink using realloc.
         * This is safe since no pointers to newly parsed regexp or its parts
         * besides re exist here.
         */
        if (endPC.offset_from(core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode)
            as core::ffi::c_longlong as size_t)
            != state.progLength + 1
        {
            let mut tmp: *mut regexp_t;
            assert!(
                (endPC.offset_from(core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode)
                    as core::ffi::c_longlong as size_t)
                    < state.progLength + 1,
            );
            resize = core::mem::offset_of!(regexp_t, program)
                + (endPC.offset_from(core::ptr::addr_of_mut!((*re).program) as *mut jsbytecode)
                    as core::ffi::c_longlong as size_t);
            tmp = realloc(re as *mut core::ffi::c_void, resize) as *mut regexp_t;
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


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2008 Jacek Caban for CodeWeavers
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// /*
//  * Code in this file is based on files:
//  * js/src/jsregexp.h
//  * js/src/jsregexp.c
//  * from Mozilla project, released under LGPL 2.1 or later.
//  *
//  * The Original Code is Mozilla Communicator client code, released
//  * March 31, 1998.
//  *
//  * The Initial Developer of the Original Code is
//  * Netscape Communications Corporation.
//  * Portions created by the Initial Developer are Copyright (C) 1998
//  * the Initial Developer. All Rights Reserved.
//  */
//
// #include <assert.h>
//
// #include "jscript.h"
// #include "regexp.h"
//
// #include "wine/debug.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(jscript);
//
// /* FIXME: Better error handling */
// #define ReportRegExpError(a,b,c) throw_error((a)->context, E_FAIL, L"")
// #define ReportRegExpErrorHelper(a,b,c,d) throw_error((a)->context, E_FAIL, L"")
// #define JS_ReportErrorNumber(a,b,c,d) throw_error((a), E_FAIL, L"")
// #define JS_ReportErrorFlagsAndNumber(a,b,c,d,e,f) throw_error((a), E_FAIL, L"")
// #define JS_COUNT_OPERATION(a,b) do { } while(0)
//
//
// typedef BYTE JSPackedBool;
//
// /*
//  * This struct holds a bitmap representation of a class from a regexp.
//  * There's a list of these referenced by the classList field in the regexp_t
//  * struct below. The initial state has startIndex set to the offset in the
//  * original regexp source of the beginning of the class contents. The first
//  * use of the class converts the source representation into a bitmap.
//  *
//  */
// typedef struct RECharSet {
//     JSPackedBool    converted;
//     JSPackedBool    sense;
//     WORD            length;
//     union {
//         BYTE        *bits;
//         struct {
//             size_t  startIndex;
//             size_t  length;
//         } src;
//     } u;
// } RECharSet;
//
// #define JSMSG_MIN_TOO_BIG 47
// #define JSMSG_MAX_TOO_BIG 48
// #define JSMSG_OUT_OF_ORDER 49
// #define JSMSG_OUT_OF_MEMORY 137
//
// #define LINE_SEPARATOR  0x2028
// #define PARA_SEPARATOR  0x2029
//
// #define RE_IS_LETTER(c)     (((c >= 'A') && (c <= 'Z')) ||                    \
//                              ((c >= 'a') && (c <= 'z')) )
// #define RE_IS_LINE_TERM(c)  ((c == '\n') || (c == '\r') ||                    \
//                              (c == LINE_SEPARATOR) || (c == PARA_SEPARATOR))
//
// #define JS_ISWORD(c)    ((c) < 128 && (isalnum(c) || (c) == '_'))
//
// #define JS7_ISDEC(c)    ((((unsigned)(c)) - '0') <= 9)
// #define JS7_UNDEC(c)    ((c) - '0')
//
// typedef enum REOp {
//     REOP_EMPTY,
//     REOP_BOL,
//     REOP_EOL,
//     REOP_WBDRY,
//     REOP_WNONBDRY,
//     REOP_DOT,
//     REOP_DIGIT,
//     REOP_NONDIGIT,
//     REOP_ALNUM,
//     REOP_NONALNUM,
//     REOP_SPACE,
//     REOP_NONSPACE,
//     REOP_BACKREF,
//     REOP_FLAT,
//     REOP_FLAT1,
//     REOP_FLATi,
//     REOP_FLAT1i,
//     REOP_UCFLAT1,
//     REOP_UCFLAT1i,
//     REOP_UCFLAT,
//     REOP_UCFLATi,
//     REOP_CLASS,
//     REOP_NCLASS,
//     REOP_ALT,
//     REOP_QUANT,
//     REOP_STAR,
//     REOP_PLUS,
//     REOP_OPT,
//     REOP_LPAREN,
//     REOP_RPAREN,
//     REOP_JUMP,
//     REOP_DOTSTAR,
//     REOP_LPARENNON,
//     REOP_ASSERT,
//     REOP_ASSERT_NOT,
//     REOP_ASSERTTEST,
//     REOP_ASSERTNOTTEST,
//     REOP_MINIMALSTAR,
//     REOP_MINIMALPLUS,
//     REOP_MINIMALOPT,
//     REOP_MINIMALQUANT,
//     REOP_ENDCHILD,
//     REOP_REPEAT,
//     REOP_MINIMALREPEAT,
//     REOP_ALTPREREQ,
//     REOP_ALTPREREQ2,
//     REOP_ENDALT,
//     REOP_CONCAT,
//     REOP_END,
//     REOP_LIMIT /* META: no operator >= to this */
// } REOp;
//
// #define REOP_IS_SIMPLE(op)  ((op) <= REOP_NCLASS)
//
// static const char *reop_names[] = {
//     "empty",
//     "bol",
//     "eol",
//     "wbdry",
//     "wnonbdry",
//     "dot",
//     "digit",
//     "nondigit",
//     "alnum",
//     "nonalnum",
//     "space",
//     "nonspace",
//     "backref",
//     "flat",
//     "flat1",
//     "flati",
//     "flat1i",
//     "ucflat1",
//     "ucflat1i",
//     "ucflat",
//     "ucflati",
//     "class",
//     "nclass",
//     "alt",
//     "quant",
//     "star",
//     "plus",
//     "opt",
//     "lparen",
//     "rparen",
//     "jump",
//     "dotstar",
//     "lparennon",
//     "assert",
//     "assert_not",
//     "asserttest",
//     "assertnottest",
//     "minimalstar",
//     "minimalplus",
//     "minimalopt",
//     "minimalquant",
//     "endchild",
//     "repeat",
//     "minimalrepeat",
//     "altprereq",
//     "alrprereq2",
//     "endalt",
//     "concat",
//     "end",
//     NULL
// };
//
// typedef struct REProgState {
//     jsbytecode *continue_pc;        /* current continuation data */
//     jsbytecode continue_op;
//     ptrdiff_t index;                /* progress in text */
//     size_t parenSoFar;              /* highest indexed paren started */
//     union {
//         struct {
//             UINT min;               /* current quantifier limits */
//             UINT max;
//         } quantifier;
//         struct {
//             size_t top;             /* backtrack stack state */
//             size_t sz;
//         } assertion;
//     } u;
// } REProgState;
//
// typedef struct REBackTrackData {
//     size_t sz;                      /* size of previous stack entry */
//     jsbytecode *backtrack_pc;       /* where to backtrack to */
//     jsbytecode backtrack_op;
//     const WCHAR *cp;                /* index in text of match at backtrack */
//     size_t parenIndex;              /* start index of saved paren contents */
//     size_t parenCount;              /* # of saved paren contents */
//     size_t saveStateStackTop;       /* number of parent states */
//     /* saved parent states follow */
//     /* saved paren contents follow */
// } REBackTrackData;
//
// #define INITIAL_STATESTACK  100
// #define INITIAL_BACKTRACK   8000
//
// typedef struct REGlobalData {
//     void *cx;
//     regexp_t *regexp;               /* the RE in execution */
//     BOOL ok;                        /* runtime error (out_of_memory only?) */
//     size_t start;                   /* offset to start at */
//     ptrdiff_t skipped;              /* chars skipped anchoring this r.e. */
//     const WCHAR    *cpbegin;        /* text base address */
//     const WCHAR    *cpend;          /* text limit address */
//
//     REProgState *stateStack;        /* stack of state of current parents */
//     size_t stateStackTop;
//     size_t stateStackLimit;
//
//     REBackTrackData *backTrackStack;/* stack of matched-so-far positions */
//     REBackTrackData *backTrackSP;
//     size_t backTrackStackSize;
//     size_t cursz;                   /* size of current stack entry */
//     size_t backTrackCount;          /* how many times we've backtracked */
//     size_t backTrackLimit;          /* upper limit on backtrack states */
//
//     heap_pool_t *pool;              /* It's faster to use one malloc'd pool
//                                        than to malloc/free the three items
//                                        that are allocated from this pool */
// } REGlobalData;
//
// typedef struct RENode RENode;
// struct RENode {
//     REOp            op;         /* r.e. op bytecode */
//     RENode          *next;      /* next in concatenation order */
//     void            *kid;       /* first operand */
//     union {
//         void        *kid2;      /* second operand */
//         INT         num;        /* could be a number */
//         size_t      parenIndex; /* or a parenthesis index */
//         struct {                /* or a quantifier range */
//             UINT  min;
//             UINT  max;
//             JSPackedBool greedy;
//         } range;
//         struct {                /* or a character class */
//             size_t  startIndex;
//             size_t  kidlen;     /* length of string at kid, in jschars */
//             size_t  index;      /* index into class list */
//             WORD  bmsize;       /* bitmap size, based on max char code */
//             JSPackedBool sense;
//         } ucclass;
//         struct {                /* or a literal sequence */
//             WCHAR   chr;        /* of one character */
//             size_t  length;     /* or many (via the kid) */
//         } flat;
//         struct {
//             RENode  *kid2;      /* second operand from ALT */
//             WCHAR   ch1;        /* match char for ALTPREREQ */
//             WCHAR   ch2;        /* ditto, or class index for ALTPREREQ2 */
//         } altprereq;
//     } u;
// };
//
// #define CLASS_CACHE_SIZE    4
//
// typedef struct CompilerState {
//     script_ctx_t    *context;
//     const WCHAR     *cpbegin;
//     const WCHAR     *cpend;
//     const WCHAR     *cp;
//     size_t          parenCount;
//     size_t          classCount;   /* number of [] encountered */
//     size_t          treeDepth;    /* maximum depth of parse tree */
//     size_t          progLength;   /* estimated bytecode length */
//     RENode          *result;
//     size_t          classBitmapsMem; /* memory to hold all class bitmaps */
//     struct {
//         const WCHAR *start;         /* small cache of class strings */
//         size_t length;              /* since they're often the same */
//         size_t index;
//     } classCache[CLASS_CACHE_SIZE];
//     WORD          flags;
//
//     heap_pool_t *pool;              /* It's faster to use one malloc'd pool
//                                        than to malloc/free */
// } CompilerState;
//
// typedef struct EmitStateStackEntry {
//     jsbytecode      *altHead;       /* start of REOP_ALT* opcode */
//     jsbytecode      *nextAltFixup;  /* fixup pointer to next-alt offset */
//     jsbytecode      *nextTermFixup; /* fixup ptr. to REOP_JUMP offset */
//     jsbytecode      *endTermFixup;  /* fixup ptr. to REOPT_ALTPREREQ* offset */
//     RENode          *continueNode;  /* original REOP_ALT* node being stacked */
//     jsbytecode      continueOp;     /* REOP_JUMP or REOP_ENDALT continuation */
//     JSPackedBool    jumpToJumpFlag; /* true if we've patched jump-to-jump to
//                                        avoid 16-bit unsigned offset overflow */
// } EmitStateStackEntry;
//
// /*
//  * Immediate operand sizes and getter/setters.  Unlike the ones in jsopcode.h,
//  * the getters and setters take the pc of the offset, not of the opcode before
//  * the offset.
//  */
// #define ARG_LEN             2
// #define GET_ARG(pc)         ((WORD)(((pc)[0] << 8) | (pc)[1]))
// #define SET_ARG(pc, arg)    ((pc)[0] = (jsbytecode) ((arg) >> 8),       \
//                              (pc)[1] = (jsbytecode) (arg))
//
// #define OFFSET_LEN          ARG_LEN
// #define OFFSET_MAX          ((1 << (ARG_LEN * 8)) - 1)
// #define GET_OFFSET(pc)      GET_ARG(pc)
//
// static BOOL ParseRegExp(CompilerState*);
//
// /*
//  * Maximum supported tree depth is maximum size of EmitStateStackEntry stack.
//  * For sanity, we limit it to 2^24 bytes.
//  */
// #define TREE_DEPTH_MAX  ((1 << 24) / sizeof(EmitStateStackEntry))
//
// /*
//  * The maximum memory that can be allocated for class bitmaps.
//  * For sanity, we limit it to 2^24 bytes.
//  */
// #define CLASS_BITMAPS_MEM_LIMIT (1 << 24)
//
// /*
//  * Functions to get size and write/read bytecode that represent small indexes
//  * compactly.
//  * Each byte in the code represent 7-bit chunk of the index. 8th bit when set
//  * indicates that the following byte brings more bits to the index. Otherwise
//  * this is the last byte in the index bytecode representing highest index bits.
//  */
// static size_t
// GetCompactIndexWidth(size_t index)
// {
//     size_t width;
//
//     for (width = 1; (index >>= 7) != 0; ++width) { }
//     return width;
// }
//
// static inline jsbytecode *
// WriteCompactIndex(jsbytecode *pc, size_t index)
// {
//     size_t next;
//
//     while ((next = index >> 7) != 0) {
//         *pc++ = (jsbytecode)(index | 0x80);
//         index = next;
//     }
//     *pc++ = (jsbytecode)index;
//     return pc;
// }
//
// static inline jsbytecode *
// ReadCompactIndex(jsbytecode *pc, size_t *result)
// {
//     size_t nextByte;
//
//     nextByte = *pc++;
//     if ((nextByte & 0x80) == 0) {
//         /*
//          * Short-circuit the most common case when compact index <= 127.
//          */
//         *result = nextByte;
//     } else {
//         size_t shift = 7;
//         *result = 0x7F & nextByte;
//         do {
//             nextByte = *pc++;
//             *result |= (nextByte & 0x7F) << shift;
//             shift += 7;
//         } while ((nextByte & 0x80) != 0);
//     }
//     return pc;
// }
//
// /* Construct and initialize an RENode, returning NULL for out-of-memory */
// static RENode *
// NewRENode(CompilerState *state, REOp op)
// {
//     RENode *ren;
//
//     ren = heap_pool_alloc(state->pool, sizeof(*ren));
//     if (!ren) {
//         throw_error(state->context, E_OUTOFMEMORY, L"");
//         return NULL;
//     }
//     ren->op = op;
//     ren->next = NULL;
//     ren->kid = NULL;
//     return ren;
// }
//
// /*
//  * Validates and converts hex ascii value.
//  */
// static BOOL
// isASCIIHexDigit(WCHAR c, UINT *digit)
// {
//     UINT cv = c;
//
//     if (cv < '0')
//         return FALSE;
//     if (cv <= '9') {
//         *digit = cv - '0';
//         return TRUE;
//     }
//     cv |= 0x20;
//     if (cv >= 'a' && cv <= 'f') {
//         *digit = cv - 'a' + 10;
//         return TRUE;
//     }
//     return FALSE;
// }
//
// typedef struct {
//     REOp op;
//     const WCHAR *errPos;
//     size_t parenIndex;
// } REOpData;
//
// #define JUMP_OFFSET_HI(off)     ((jsbytecode)((off) >> 8))
// #define JUMP_OFFSET_LO(off)     ((jsbytecode)(off))
//
// static BOOL
// SetForwardJumpOffset(jsbytecode *jump, jsbytecode *target)
// {
//     ptrdiff_t offset = target - jump;
//
//     /* Check that target really points forward. */
//     assert(offset >= 2);
//     if ((size_t)offset > OFFSET_MAX)
//         return FALSE;
//
//     jump[0] = JUMP_OFFSET_HI(offset);
//     jump[1] = JUMP_OFFSET_LO(offset);
//     return TRUE;
// }
//
// /*
//  * Generate bytecode for the tree rooted at t using an explicit stack instead
//  * of recursion.
//  */
// static jsbytecode *
// EmitREBytecode(CompilerState *state, regexp_t *re, size_t treeDepth,
//                jsbytecode *pc, RENode *t)
// {
//     EmitStateStackEntry *emitStateSP, *emitStateStack;
//     RECharSet *charSet;
//     REOp op;
//
//     if (treeDepth == 0) {
//         emitStateStack = NULL;
//     } else {
//         emitStateStack = malloc(sizeof(EmitStateStackEntry) * treeDepth);
//         if (!emitStateStack)
//             return NULL;
//     }
//     emitStateSP = emitStateStack;
//     op = t->op;
//     assert(op < REOP_LIMIT);
//
//     for (;;) {
//         *pc++ = op;
//         switch (op) {
//           case REOP_EMPTY:
//             --pc;
//             break;
//
//           case REOP_ALTPREREQ2:
//           case REOP_ALTPREREQ:
//             assert(emitStateSP);
//             emitStateSP->altHead = pc - 1;
//             emitStateSP->endTermFixup = pc;
//             pc += OFFSET_LEN;
//             SET_ARG(pc, t->u.altprereq.ch1);
//             pc += ARG_LEN;
//             SET_ARG(pc, t->u.altprereq.ch2);
//             pc += ARG_LEN;
//
//             emitStateSP->nextAltFixup = pc;    /* offset to next alternate */
//             pc += OFFSET_LEN;
//
//             emitStateSP->continueNode = t;
//             emitStateSP->continueOp = REOP_JUMP;
//             emitStateSP->jumpToJumpFlag = FALSE;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->kid;
//             op = t->op;
//             assert(op < REOP_LIMIT);
//             continue;
//
//           case REOP_JUMP:
//             emitStateSP->nextTermFixup = pc;    /* offset to following term */
//             pc += OFFSET_LEN;
//             if (!SetForwardJumpOffset(emitStateSP->nextAltFixup, pc))
//                 goto jump_too_big;
//             emitStateSP->continueOp = REOP_ENDALT;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->u.kid2;
//             op = t->op;
//             assert(op < REOP_LIMIT);
//             continue;
//
//           case REOP_ENDALT:
//             /*
//              * If we already patched emitStateSP->nextTermFixup to jump to
//              * a nearer jump, to avoid 16-bit immediate offset overflow, we
//              * are done here.
//              */
//             if (emitStateSP->jumpToJumpFlag)
//                 break;
//
//             /*
//              * Fix up the REOP_JUMP offset to go to the op after REOP_ENDALT.
//              * REOP_ENDALT is executed only on successful match of the last
//              * alternate in a group.
//              */
//             if (!SetForwardJumpOffset(emitStateSP->nextTermFixup, pc))
//                 goto jump_too_big;
//             if (t->op != REOP_ALT) {
//                 if (!SetForwardJumpOffset(emitStateSP->endTermFixup, pc))
//                     goto jump_too_big;
//             }
//
//             /*
//              * If the program is bigger than the REOP_JUMP offset range, then
//              * we must check for alternates before this one that are part of
//              * the same group, and fix up their jump offsets to target jumps
//              * close enough to fit in a 16-bit unsigned offset immediate.
//              */
//             if ((size_t)(pc - re->program) > OFFSET_MAX &&
//                 emitStateSP > emitStateStack) {
//                 EmitStateStackEntry *esp, *esp2;
//                 jsbytecode *alt, *jump;
//                 ptrdiff_t span, header;
//
//                 esp2 = emitStateSP;
//                 alt = esp2->altHead;
//                 for (esp = esp2 - 1; esp >= emitStateStack; --esp) {
//                     if (esp->continueOp == REOP_ENDALT &&
//                         !esp->jumpToJumpFlag &&
//                         esp->nextTermFixup + OFFSET_LEN == alt &&
//                         (size_t)(pc - ((esp->continueNode->op != REOP_ALT)
//                                        ? esp->endTermFixup
//                                        : esp->nextTermFixup)) > OFFSET_MAX) {
//                         alt = esp->altHead;
//                         jump = esp->nextTermFixup;
//
//                         /*
//                          * The span must be 1 less than the distance from
//                          * jump offset to jump offset, so we actually jump
//                          * to a REOP_JUMP bytecode, not to its offset!
//                          */
//                         for (;;) {
//                             assert(jump < esp2->nextTermFixup);
//                             span = esp2->nextTermFixup - jump - 1;
//                             if ((size_t)span <= OFFSET_MAX)
//                                 break;
//                             do {
//                                 if (--esp2 == esp)
//                                     goto jump_too_big;
//                             } while (esp2->continueOp != REOP_ENDALT);
//                         }
//
//                         jump[0] = JUMP_OFFSET_HI(span);
//                         jump[1] = JUMP_OFFSET_LO(span);
//
//                         if (esp->continueNode->op != REOP_ALT) {
//                             /*
//                              * We must patch the offset at esp->endTermFixup
//                              * as well, for the REOP_ALTPREREQ{,2} opcodes.
//                              * If we're unlucky and endTermFixup is more than
//                              * OFFSET_MAX bytes from its target, we cheat by
//                              * jumping 6 bytes to the jump whose offset is at
//                              * esp->nextTermFixup, which has the same target.
//                              */
//                             jump = esp->endTermFixup;
//                             header = esp->nextTermFixup - jump;
//                             span += header;
//                             if ((size_t)span > OFFSET_MAX)
//                                 span = header;
//
//                             jump[0] = JUMP_OFFSET_HI(span);
//                             jump[1] = JUMP_OFFSET_LO(span);
//                         }
//
//                         esp->jumpToJumpFlag = TRUE;
//                     }
//                 }
//             }
//             break;
//
//           case REOP_ALT:
//             assert(emitStateSP);
//             emitStateSP->altHead = pc - 1;
//             emitStateSP->nextAltFixup = pc;     /* offset to next alternate */
//             pc += OFFSET_LEN;
//             emitStateSP->continueNode = t;
//             emitStateSP->continueOp = REOP_JUMP;
//             emitStateSP->jumpToJumpFlag = FALSE;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->kid;
//             op = t->op;
//             assert(op < REOP_LIMIT);
//             continue;
//
//           case REOP_FLAT:
//             /*
//              * Coalesce FLATs if possible and if it would not increase bytecode
//              * beyond preallocated limit. The latter happens only when bytecode
//              * size for coalesced string with offset p and length 2 exceeds 6
//              * bytes preallocated for 2 single char nodes, i.e. when
//              * 1 + GetCompactIndexWidth(p) + GetCompactIndexWidth(2) > 6 or
//              * GetCompactIndexWidth(p) > 4.
//              * Since when GetCompactIndexWidth(p) <= 4 coalescing of 3 or more
//              * nodes strictly decreases bytecode size, the check has to be
//              * done only for the first coalescing.
//              */
//             if (t->kid &&
//                 GetCompactIndexWidth((WCHAR*)t->kid - state->cpbegin) <= 4)
//             {
//                 while (t->next &&
//                        t->next->op == REOP_FLAT &&
//                        (WCHAR*)t->kid + t->u.flat.length ==
//                        t->next->kid) {
//                     t->u.flat.length += t->next->u.flat.length;
//                     t->next = t->next->next;
//                 }
//             }
//             if (t->kid && t->u.flat.length > 1) {
//                 pc[-1] = (state->flags & REG_FOLD) ? REOP_FLATi : REOP_FLAT;
//                 pc = WriteCompactIndex(pc, (WCHAR*)t->kid - state->cpbegin);
//                 pc = WriteCompactIndex(pc, t->u.flat.length);
//             } else if (t->u.flat.chr < 256) {
//                 pc[-1] = (state->flags & REG_FOLD) ? REOP_FLAT1i : REOP_FLAT1;
//                 *pc++ = (jsbytecode) t->u.flat.chr;
//             } else {
//                 pc[-1] = (state->flags & REG_FOLD)
//                          ? REOP_UCFLAT1i
//                          : REOP_UCFLAT1;
//                 SET_ARG(pc, t->u.flat.chr);
//                 pc += ARG_LEN;
//             }
//             break;
//
//           case REOP_LPAREN:
//             assert(emitStateSP);
//             pc = WriteCompactIndex(pc, t->u.parenIndex);
//             emitStateSP->continueNode = t;
//             emitStateSP->continueOp = REOP_RPAREN;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->kid;
//             op = t->op;
//             continue;
//
//           case REOP_RPAREN:
//             pc = WriteCompactIndex(pc, t->u.parenIndex);
//             break;
//
//           case REOP_BACKREF:
//             pc = WriteCompactIndex(pc, t->u.parenIndex);
//             break;
//
//           case REOP_ASSERT:
//             assert(emitStateSP);
//             emitStateSP->nextTermFixup = pc;
//             pc += OFFSET_LEN;
//             emitStateSP->continueNode = t;
//             emitStateSP->continueOp = REOP_ASSERTTEST;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->kid;
//             op = t->op;
//             continue;
//
//           case REOP_ASSERTTEST:
//           case REOP_ASSERTNOTTEST:
//             if (!SetForwardJumpOffset(emitStateSP->nextTermFixup, pc))
//                 goto jump_too_big;
//             break;
//
//           case REOP_ASSERT_NOT:
//             assert(emitStateSP);
//             emitStateSP->nextTermFixup = pc;
//             pc += OFFSET_LEN;
//             emitStateSP->continueNode = t;
//             emitStateSP->continueOp = REOP_ASSERTNOTTEST;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->kid;
//             op = t->op;
//             continue;
//
//           case REOP_QUANT:
//             assert(emitStateSP);
//             if (t->u.range.min == 0 && t->u.range.max == (UINT)-1) {
//                 pc[-1] = (t->u.range.greedy) ? REOP_STAR : REOP_MINIMALSTAR;
//             } else if (t->u.range.min == 0 && t->u.range.max == 1) {
//                 pc[-1] = (t->u.range.greedy) ? REOP_OPT : REOP_MINIMALOPT;
//             } else if (t->u.range.min == 1 && t->u.range.max == (UINT) -1) {
//                 pc[-1] = (t->u.range.greedy) ? REOP_PLUS : REOP_MINIMALPLUS;
//             } else {
//                 if (!t->u.range.greedy)
//                     pc[-1] = REOP_MINIMALQUANT;
//                 pc = WriteCompactIndex(pc, t->u.range.min);
//                 /*
//                  * Write max + 1 to avoid using size_t(max) + 1 bytes
//                  * for (UINT)-1 sentinel.
//                  */
//                 pc = WriteCompactIndex(pc, t->u.range.max + 1);
//             }
//             emitStateSP->nextTermFixup = pc;
//             pc += OFFSET_LEN;
//             emitStateSP->continueNode = t;
//             emitStateSP->continueOp = REOP_ENDCHILD;
//             ++emitStateSP;
//             assert((size_t)(emitStateSP - emitStateStack) <= treeDepth);
//             t = t->kid;
//             op = t->op;
//             continue;
//
//           case REOP_ENDCHILD:
//             if (!SetForwardJumpOffset(emitStateSP->nextTermFixup, pc))
//                 goto jump_too_big;
//             break;
//
//           case REOP_CLASS:
//             if (!t->u.ucclass.sense)
//                 pc[-1] = REOP_NCLASS;
//             pc = WriteCompactIndex(pc, t->u.ucclass.index);
//             charSet = &re->classList[t->u.ucclass.index];
//             charSet->converted = FALSE;
//             charSet->length = t->u.ucclass.bmsize;
//             charSet->u.src.startIndex = t->u.ucclass.startIndex;
//             charSet->u.src.length = t->u.ucclass.kidlen;
//             charSet->sense = t->u.ucclass.sense;
//             break;
//
//           default:
//             break;
//         }
//
//         t = t->next;
//         if (t) {
//             op = t->op;
//         } else {
//             if (emitStateSP == emitStateStack)
//                 break;
//             --emitStateSP;
//             t = emitStateSP->continueNode;
//             op = (REOp) emitStateSP->continueOp;
//         }
//     }
//
//   cleanup:
//     free(emitStateStack);
//     return pc;
//
//   jump_too_big:
//     ReportRegExpError(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
//     pc = NULL;
//     goto cleanup;
// }
//
// /*
//  * Process the op against the two top operands, reducing them to a single
//  * operand in the penultimate slot. Update progLength and treeDepth.
//  */
// static BOOL
// ProcessOp(CompilerState *state, REOpData *opData, RENode **operandStack,
//           INT operandSP)
// {
//     RENode *result;
//
//     switch (opData->op) {
//       case REOP_ALT:
//         result = NewRENode(state, REOP_ALT);
//         if (!result)
//             return FALSE;
//         result->kid = operandStack[operandSP - 2];
//         result->u.kid2 = operandStack[operandSP - 1];
//         operandStack[operandSP - 2] = result;
//
//         if (state->treeDepth == TREE_DEPTH_MAX) {
//             ReportRegExpError(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
//             return FALSE;
//         }
//         ++state->treeDepth;
//
//         /*
//          * Look at both alternates to see if there's a FLAT or a CLASS at
//          * the start of each. If so, use a prerequisite match.
//          */
//         if (((RENode *) result->kid)->op == REOP_FLAT &&
//             ((RENode *) result->u.kid2)->op == REOP_FLAT &&
//             (state->flags & REG_FOLD) == 0) {
//             result->op = REOP_ALTPREREQ;
//             result->u.altprereq.ch1 = ((RENode *) result->kid)->u.flat.chr;
//             result->u.altprereq.ch2 = ((RENode *) result->u.kid2)->u.flat.chr;
//             /* ALTPREREQ, <end>, uch1, uch2, <next>, ...,
//                                             JUMP, <end> ... ENDALT */
//             state->progLength += 13;
//         }
//         else
//         if (((RENode *) result->kid)->op == REOP_CLASS &&
//             ((RENode *) result->kid)->u.ucclass.index < 256 &&
//             ((RENode *) result->u.kid2)->op == REOP_FLAT &&
//             (state->flags & REG_FOLD) == 0) {
//             result->op = REOP_ALTPREREQ2;
//             result->u.altprereq.ch1 = ((RENode *) result->u.kid2)->u.flat.chr;
//             result->u.altprereq.ch2 = ((RENode *) result->kid)->u.ucclass.index;
//             /* ALTPREREQ2, <end>, uch1, uch2, <next>, ...,
//                                             JUMP, <end> ... ENDALT */
//             state->progLength += 13;
//         }
//         else
//         if (((RENode *) result->kid)->op == REOP_FLAT &&
//             ((RENode *) result->u.kid2)->op == REOP_CLASS &&
//             ((RENode *) result->u.kid2)->u.ucclass.index < 256 &&
//             (state->flags & REG_FOLD) == 0) {
//             result->op = REOP_ALTPREREQ2;
//             result->u.altprereq.ch1 = ((RENode *) result->kid)->u.flat.chr;
//             result->u.altprereq.ch2 =
//                 ((RENode *) result->u.kid2)->u.ucclass.index;
//             /* ALTPREREQ2, <end>, uch1, uch2, <next>, ...,
//                                           JUMP, <end> ... ENDALT */
//             state->progLength += 13;
//         }
//         else {
//             /* ALT, <next>, ..., JUMP, <end> ... ENDALT */
//             state->progLength += 7;
//         }
//         break;
//
//       case REOP_CONCAT:
//         result = operandStack[operandSP - 2];
//         while (result->next)
//             result = result->next;
//         result->next = operandStack[operandSP - 1];
//         break;
//
//       case REOP_ASSERT:
//       case REOP_ASSERT_NOT:
//       case REOP_LPARENNON:
//       case REOP_LPAREN:
//         /* These should have been processed by a close paren. */
//         ReportRegExpErrorHelper(state, JSREPORT_ERROR, JSMSG_MISSING_PAREN,
//                                 opData->errPos);
//         return FALSE;
//
//       default:;
//     }
//     return TRUE;
// }
//
// /*
//  * Hack two bits in CompilerState.flags, for use within FindParenCount to flag
//  * it being on the stack, and to propagate errors to its callers.
//  */
// #define JSREG_FIND_PAREN_COUNT  0x8000
// #define JSREG_FIND_PAREN_ERROR  0x4000
//
// /*
//  * Magic return value from FindParenCount and GetDecimalValue, to indicate
//  * overflow beyond GetDecimalValue's max parameter, or a computed maximum if
//  * its findMax parameter is non-null.
//  */
// #define OVERFLOW_VALUE          ((UINT)-1)
//
// static UINT
// FindParenCount(CompilerState *state)
// {
//     CompilerState temp;
//     int i;
//
//     if (state->flags & JSREG_FIND_PAREN_COUNT)
//         return OVERFLOW_VALUE;
//
//     /*
//      * Copy state into temp, flag it so we never report an invalid backref,
//      * and reset its members to parse the entire regexp.  This is obviously
//      * suboptimal, but GetDecimalValue calls us only if a backref appears to
//      * refer to a forward parenthetical, which is rare.
//      */
//     temp = *state;
//     temp.flags |= JSREG_FIND_PAREN_COUNT;
//     temp.cp = temp.cpbegin;
//     temp.parenCount = 0;
//     temp.classCount = 0;
//     temp.progLength = 0;
//     temp.treeDepth = 0;
//     temp.classBitmapsMem = 0;
//     for (i = 0; i < CLASS_CACHE_SIZE; i++)
//         temp.classCache[i].start = NULL;
//
//     if (!ParseRegExp(&temp)) {
//         state->flags |= JSREG_FIND_PAREN_ERROR;
//         return OVERFLOW_VALUE;
//     }
//     return temp.parenCount;
// }
//
// /*
//  * Extract and return a decimal value at state->cp.  The initial character c
//  * has already been read.  Return OVERFLOW_VALUE if the result exceeds max.
//  * Callers who pass a non-null findMax should test JSREG_FIND_PAREN_ERROR in
//  * state->flags to discover whether an error occurred under findMax.
//  */
// static UINT
// GetDecimalValue(WCHAR c, UINT max, UINT (*findMax)(CompilerState *state),
//                 CompilerState *state)
// {
//     UINT value = JS7_UNDEC(c);
//     BOOL overflow = (value > max && (!findMax || value > findMax(state)));
//
//     /* The following restriction allows simpler overflow checks. */
//     assert(max <= ((UINT)-1 - 9) / 10);
//     while (state->cp < state->cpend) {
//         c = *state->cp;
//         if (!JS7_ISDEC(c))
//             break;
//         value = 10 * value + JS7_UNDEC(c);
//         if (!overflow && value > max && (!findMax || value > findMax(state)))
//             overflow = TRUE;
//         ++state->cp;
//     }
//     return overflow ? OVERFLOW_VALUE : value;
// }
//
// /*
//  * Calculate the total size of the bitmap required for a class expression.
//  */
// static BOOL
// CalculateBitmapSize(CompilerState *state, RENode *target, const WCHAR *src,
//                     const WCHAR *end)
// {
//     UINT max = 0;
//     BOOL inRange = FALSE;
//     WCHAR c, rangeStart = 0;
//     UINT n, digit, nDigits, i;
//
//     target->u.ucclass.bmsize = 0;
//     target->u.ucclass.sense = TRUE;
//
//     if (src == end)
//         return TRUE;
//
//     if (*src == '^') {
//         ++src;
//         target->u.ucclass.sense = FALSE;
//     }
//
//     while (src != end) {
//         BOOL canStartRange = TRUE;
//         UINT localMax = 0;
//
//         switch (*src) {
//           case '\\':
//             ++src;
//             c = *src++;
//             switch (c) {
//               case 'b':
//                 localMax = 0x8;
//                 break;
//               case 'f':
//                 localMax = 0xC;
//                 break;
//               case 'n':
//                 localMax = 0xA;
//                 break;
//               case 'r':
//                 localMax = 0xD;
//                 break;
//               case 't':
//                 localMax = 0x9;
//                 break;
//               case 'v':
//                 localMax = 0xB;
//                 break;
//               case 'c':
//                 if (src < end && RE_IS_LETTER(*src)) {
//                     localMax = (UINT) (*src++) & 0x1F;
//                 } else {
//                     --src;
//                     localMax = '\\';
//                 }
//                 break;
//               case 'x':
//                 nDigits = 2;
//                 goto lexHex;
//               case 'u':
//                 nDigits = 4;
// lexHex:
//                 n = 0;
//                 for (i = 0; (i < nDigits) && (src < end); i++) {
//                     c = *src++;
//                     if (!isASCIIHexDigit(c, &digit)) {
//                         /*
//                          * Back off to accepting the original
//                          *'\' as a literal.
//                          */
//                         src -= i + 1;
//                         n = '\\';
//                         break;
//                     }
//                     n = (n << 4) | digit;
//                 }
//                 localMax = n;
//                 break;
//               case 'd':
//                 canStartRange = FALSE;
//                 if (inRange) {
//                     JS_ReportErrorNumber(state->context,
//                                          js_GetErrorMessage, NULL,
//                                          JSMSG_BAD_CLASS_RANGE);
//                     return FALSE;
//                 }
//                 localMax = '9';
//                 break;
//               case 'D':
//               case 's':
//               case 'S':
//               case 'w':
//               case 'W':
//                 canStartRange = FALSE;
//                 if (inRange) {
//                     JS_ReportErrorNumber(state->context,
//                                          js_GetErrorMessage, NULL,
//                                          JSMSG_BAD_CLASS_RANGE);
//                     return FALSE;
//                 }
//                 max = 65535;
//
//                 /*
//                  * If this is the start of a range, ensure that it's less than
//                  * the end.
//                  */
//                 localMax = 0;
//                 break;
//               case '0':
//               case '1':
//               case '2':
//               case '3':
//               case '4':
//               case '5':
//               case '6':
//               case '7':
//                 /*
//                  *  This is a non-ECMA extension - decimal escapes (in this
//                  *  case, octal!) are supposed to be an error inside class
//                  *  ranges, but supported here for backwards compatibility.
//                  *
//                  */
//                 n = JS7_UNDEC(c);
//                 c = *src;
//                 if ('0' <= c && c <= '7') {
//                     src++;
//                     n = 8 * n + JS7_UNDEC(c);
//                     c = *src;
//                     if ('0' <= c && c <= '7') {
//                         src++;
//                         i = 8 * n + JS7_UNDEC(c);
//                         if (i <= 0377)
//                             n = i;
//                         else
//                             src--;
//                     }
//                 }
//                 localMax = n;
//                 break;
//
//               default:
//                 localMax = c;
//                 break;
//             }
//             break;
//           default:
//             localMax = *src++;
//             break;
//         }
//
//         if (inRange) {
//             /* Throw a SyntaxError here, per ECMA-262, 15.10.2.15. */
//             if (rangeStart > localMax) {
//                 JS_ReportErrorNumber(state->context,
//                                      js_GetErrorMessage, NULL,
//                                      JSMSG_BAD_CLASS_RANGE);
//                 return FALSE;
//             }
//             inRange = FALSE;
//         } else {
//             if (canStartRange && src < end - 1) {
//                 if (*src == '-') {
//                     ++src;
//                     inRange = TRUE;
//                     rangeStart = (WCHAR)localMax;
//                     continue;
//                 }
//             }
//             if (state->flags & REG_FOLD)
//                 rangeStart = localMax;   /* one run of the uc/dc loop below */
//         }
//
//         if (state->flags & REG_FOLD) {
//             WCHAR maxch = localMax;
//
//             for (i = rangeStart; i <= localMax; i++) {
//                 WCHAR uch, dch;
//
//                 uch = towupper(i);
//                 dch = towlower(i);
//                 if(maxch < uch)
//                     maxch = uch;
//                 if(maxch < dch)
//                     maxch = dch;
//             }
//             localMax = maxch;
//         }
//
//         if (localMax > max)
//             max = localMax;
//     }
//     target->u.ucclass.bmsize = max;
//     return TRUE;
// }
//
// static INT
// ParseMinMaxQuantifier(CompilerState *state, BOOL ignoreValues)
// {
//     UINT min, max;
//     WCHAR c;
//     const WCHAR *errp = state->cp++;
//
//     c = *state->cp;
//     if (JS7_ISDEC(c)) {
//         ++state->cp;
//         min = GetDecimalValue(c, 0xFFFF, NULL, state);
//         c = *state->cp;
//
//         if (!ignoreValues && min == OVERFLOW_VALUE)
//             return JSMSG_MIN_TOO_BIG;
//
//         if (c == ',') {
//             c = *++state->cp;
//             if (JS7_ISDEC(c)) {
//                 ++state->cp;
//                 max = GetDecimalValue(c, 0xFFFF, NULL, state);
//                 c = *state->cp;
//                 if (!ignoreValues && max == OVERFLOW_VALUE)
//                     return JSMSG_MAX_TOO_BIG;
//                 if (!ignoreValues && min > max)
//                     return JSMSG_OUT_OF_ORDER;
//             } else {
//                 max = (UINT)-1;
//             }
//         } else {
//             max = min;
//         }
//         if (c == '}') {
//             state->result = NewRENode(state, REOP_QUANT);
//             if (!state->result)
//                 return JSMSG_OUT_OF_MEMORY;
//             state->result->u.range.min = min;
//             state->result->u.range.max = max;
//             /*
//              * QUANT, <min>, <max>, <next> ... <ENDCHILD>
//              * where <max> is written as compact(max+1) to make
//              * (UINT)-1 sentinel to occupy 1 byte, not width_of(max)+1.
//              */
//             state->progLength += (1 + GetCompactIndexWidth(min)
//                                   + GetCompactIndexWidth(max + 1)
//                                   +3);
//             return 0;
//         }
//     }
//
//     state->cp = errp;
//     return -1;
// }
//
// static BOOL
// ParseQuantifier(CompilerState *state)
// {
//     RENode *term;
//     term = state->result;
//     if (state->cp < state->cpend) {
//         switch (*state->cp) {
//           case '+':
//             state->result = NewRENode(state, REOP_QUANT);
//             if (!state->result)
//                 return FALSE;
//             state->result->u.range.min = 1;
//             state->result->u.range.max = (UINT)-1;
//             /* <PLUS>, <next> ... <ENDCHILD> */
//             state->progLength += 4;
//             goto quantifier;
//           case '*':
//             state->result = NewRENode(state, REOP_QUANT);
//             if (!state->result)
//                 return FALSE;
//             state->result->u.range.min = 0;
//             state->result->u.range.max = (UINT)-1;
//             /* <STAR>, <next> ... <ENDCHILD> */
//             state->progLength += 4;
//             goto quantifier;
//           case '?':
//             state->result = NewRENode(state, REOP_QUANT);
//             if (!state->result)
//                 return FALSE;
//             state->result->u.range.min = 0;
//             state->result->u.range.max = 1;
//             /* <OPT>, <next> ... <ENDCHILD> */
//             state->progLength += 4;
//             goto quantifier;
//           case '{':       /* balance '}' */
//           {
//             INT err;
//
//             err = ParseMinMaxQuantifier(state, FALSE);
//             if (err == 0)
//                 goto quantifier;
//             if (err == -1)
//                 return TRUE;
//
//             ReportRegExpErrorHelper(state, JSREPORT_ERROR, err, errp);
//             return FALSE;
//           }
//           default:;
//         }
//     }
//     return TRUE;
//
// quantifier:
//     if (state->treeDepth == TREE_DEPTH_MAX) {
//         ReportRegExpError(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
//         return FALSE;
//     }
//
//     ++state->treeDepth;
//     ++state->cp;
//     state->result->kid = term;
//     if (state->cp < state->cpend && *state->cp == '?') {
//         ++state->cp;
//         state->result->u.range.greedy = FALSE;
//     } else {
//         state->result->u.range.greedy = TRUE;
//     }
//     return TRUE;
// }
//
// /*
//  *  item:       assertion               An item is either an assertion or
//  *              quantatom               a quantified atom.
//  *
//  *  assertion:  '^'                     Assertions match beginning of string
//  *                                      (or line if the class static property
//  *                                      RegExp.multiline is true).
//  *              '$'                     End of string (or line if the class
//  *                                      static property RegExp.multiline is
//  *                                      true).
//  *              '\b'                    Word boundary (between \w and \W).
//  *              '\B'                    Word non-boundary.
//  *
//  *  quantatom:  atom                    An unquantified atom.
//  *              quantatom '{' n ',' m '}'
//  *                                      Atom must occur between n and m times.
//  *              quantatom '{' n ',' '}' Atom must occur at least n times.
//  *              quantatom '{' n '}'     Atom must occur exactly n times.
//  *              quantatom '*'           Zero or more times (same as {0,}).
//  *              quantatom '+'           One or more times (same as {1,}).
//  *              quantatom '?'           Zero or one time (same as {0,1}).
//  *
//  *              any of which can be optionally followed by '?' for ungreedy
//  *
//  *  atom:       '(' regexp ')'          A parenthesized regexp (what matched
//  *                                      can be addressed using a backreference,
//  *                                      see '\' n below).
//  *              '.'                     Matches any char except '\n'.
//  *              '[' classlist ']'       A character class.
//  *              '[' '^' classlist ']'   A negated character class.
//  *              '\f'                    Form Feed.
//  *              '\n'                    Newline (Line Feed).
//  *              '\r'                    Carriage Return.
//  *              '\t'                    Horizontal Tab.
//  *              '\v'                    Vertical Tab.
//  *              '\d'                    A digit (same as [0-9]).
//  *              '\D'                    A non-digit.
//  *              '\w'                    A word character, [0-9a-z_A-Z].
//  *              '\W'                    A non-word character.
//  *              '\s'                    A whitespace character, [ \b\f\n\r\t\v].
//  *              '\S'                    A non-whitespace character.
//  *              '\' n                   A backreference to the nth (n decimal
//  *                                      and positive) parenthesized expression.
//  *              '\' octal               An octal escape sequence (octal must be
//  *                                      two or three digits long, unless it is
//  *                                      0 for the null character).
//  *              '\x' hex                A hex escape (hex must be two digits).
//  *              '\u' unicode            A unicode escape (must be four digits).
//  *              '\c' ctrl               A control character, ctrl is a letter.
//  *              '\' literalatomchar     Any character except one of the above
//  *                                      that follow '\' in an atom.
//  *              otheratomchar           Any character not first among the other
//  *                                      atom right-hand sides.
//  */
// static BOOL
// ParseTerm(CompilerState *state)
// {
//     WCHAR c = *state->cp++;
//     UINT nDigits;
//     UINT num, tmp, n, i;
//     const WCHAR *termStart;
//
//     switch (c) {
//     /* assertions and atoms */
//       case '^':
//         state->result = NewRENode(state, REOP_BOL);
//         if (!state->result)
//             return FALSE;
//         state->progLength++;
//         return TRUE;
//       case '$':
//         state->result = NewRENode(state, REOP_EOL);
//         if (!state->result)
//             return FALSE;
//         state->progLength++;
//         return TRUE;
//       case '\\':
//         if (state->cp >= state->cpend) {
//             /* a trailing '\' is an error */
//             ReportRegExpError(state, JSREPORT_ERROR, JSMSG_TRAILING_SLASH);
//             return FALSE;
//         }
//         c = *state->cp++;
//         switch (c) {
//         /* assertion escapes */
//           case 'b' :
//             state->result = NewRENode(state, REOP_WBDRY);
//             if (!state->result)
//                 return FALSE;
//             state->progLength++;
//             return TRUE;
//           case 'B':
//             state->result = NewRENode(state, REOP_WNONBDRY);
//             if (!state->result)
//                 return FALSE;
//             state->progLength++;
//             return TRUE;
//           /* Decimal escape */
//           case '0':
//               /* Give a strict warning. See also the note below. */
//               WARN("non-octal digit in an escape sequence that doesn't match a back-reference\n");
//      doOctal:
//             num = 0;
//             while (state->cp < state->cpend) {
//                 c = *state->cp;
//                 if (c < '0' || '7' < c)
//                     break;
//                 state->cp++;
//                 tmp = 8 * num + (UINT)JS7_UNDEC(c);
//                 if (tmp > 0377)
//                     break;
//                 num = tmp;
//             }
//             c = (WCHAR)num;
//     doFlat:
//             state->result = NewRENode(state, REOP_FLAT);
//             if (!state->result)
//                 return FALSE;
//             state->result->u.flat.chr = c;
//             state->result->u.flat.length = 1;
//             state->progLength += 3;
//             break;
//           case '1':
//           case '2':
//           case '3':
//           case '4':
//           case '5':
//           case '6':
//           case '7':
//           case '8':
//           case '9':
//             termStart = state->cp - 1;
//             num = GetDecimalValue(c, state->parenCount, FindParenCount, state);
//             if (state->flags & JSREG_FIND_PAREN_ERROR)
//                 return FALSE;
//             if (num == OVERFLOW_VALUE) {
//                 /* Give a strict mode warning. */
//                 WARN("back-reference exceeds number of capturing parentheses\n");
//
//                 /*
//                  * Note: ECMA 262, 15.10.2.9 says that we should throw a syntax
//                  * error here. However, for compatibility with IE, we treat the
//                  * whole backref as flat if the first character in it is not a
//                  * valid octal character, and as an octal escape otherwise.
//                  */
//                 state->cp = termStart;
//                 if (c >= '8') {
//                     /* Treat this as flat. termStart - 1 is the \. */
//                     c = '\\';
//                     goto asFlat;
//                 }
//
//                 /* Treat this as an octal escape. */
//                 goto doOctal;
//             }
//             assert(1 <= num && num <= 0x10000);
//             state->result = NewRENode(state, REOP_BACKREF);
//             if (!state->result)
//                 return FALSE;
//             state->result->u.parenIndex = num - 1;
//             state->progLength
//                 += 1 + GetCompactIndexWidth(state->result->u.parenIndex);
//             break;
//           /* Control escape */
//           case 'f':
//             c = 0xC;
//             goto doFlat;
//           case 'n':
//             c = 0xA;
//             goto doFlat;
//           case 'r':
//             c = 0xD;
//             goto doFlat;
//           case 't':
//             c = 0x9;
//             goto doFlat;
//           case 'v':
//             c = 0xB;
//             goto doFlat;
//           /* Control letter */
//           case 'c':
//             if (state->cp < state->cpend && RE_IS_LETTER(*state->cp)) {
//                 c = (WCHAR) (*state->cp++ & 0x1F);
//             } else {
//                 /* back off to accepting the original '\' as a literal */
//                 --state->cp;
//                 c = '\\';
//             }
//             goto doFlat;
//           /* HexEscapeSequence */
//           case 'x':
//             nDigits = 2;
//             goto lexHex;
//           /* UnicodeEscapeSequence */
//           case 'u':
//             nDigits = 4;
// lexHex:
//             n = 0;
//             for (i = 0; i < nDigits && state->cp < state->cpend; i++) {
//                 UINT digit;
//                 c = *state->cp++;
//                 if (!isASCIIHexDigit(c, &digit)) {
//                     /*
//                      * Back off to accepting the original 'u' or 'x' as a
//                      * literal.
//                      */
//                     state->cp -= i + 2;
//                     n = *state->cp++;
//                     break;
//                 }
//                 n = (n << 4) | digit;
//             }
//             c = (WCHAR) n;
//             goto doFlat;
//           /* Character class escapes */
//           case 'd':
//             state->result = NewRENode(state, REOP_DIGIT);
// doSimple:
//             if (!state->result)
//                 return FALSE;
//             state->progLength++;
//             break;
//           case 'D':
//             state->result = NewRENode(state, REOP_NONDIGIT);
//             goto doSimple;
//           case 's':
//             state->result = NewRENode(state, REOP_SPACE);
//             goto doSimple;
//           case 'S':
//             state->result = NewRENode(state, REOP_NONSPACE);
//             goto doSimple;
//           case 'w':
//             state->result = NewRENode(state, REOP_ALNUM);
//             goto doSimple;
//           case 'W':
//             state->result = NewRENode(state, REOP_NONALNUM);
//             goto doSimple;
//           /* IdentityEscape */
//           default:
//             state->result = NewRENode(state, REOP_FLAT);
//             if (!state->result)
//                 return FALSE;
//             state->result->u.flat.chr = c;
//             state->result->u.flat.length = 1;
//             state->result->kid = (void *) (state->cp - 1);
//             state->progLength += 3;
//             break;
//         }
//         break;
//       case '[':
//         state->result = NewRENode(state, REOP_CLASS);
//         if (!state->result)
//             return FALSE;
//         termStart = state->cp;
//         state->result->u.ucclass.startIndex = termStart - state->cpbegin;
//         for (;;) {
//             if (state->cp == state->cpend) {
//                 ReportRegExpErrorHelper(state, JSREPORT_ERROR,
//                                         JSMSG_UNTERM_CLASS, termStart);
//
//                 return FALSE;
//             }
//             if (*state->cp == '\\') {
//                 state->cp++;
//                 if (state->cp != state->cpend)
//                     state->cp++;
//                 continue;
//             }
//             if (*state->cp == ']') {
//                 state->result->u.ucclass.kidlen = state->cp - termStart;
//                 break;
//             }
//             state->cp++;
//         }
//         for (i = 0; i < CLASS_CACHE_SIZE; i++) {
//             if (!state->classCache[i].start) {
//                 state->classCache[i].start = termStart;
//                 state->classCache[i].length = state->result->u.ucclass.kidlen;
//                 state->classCache[i].index = state->classCount;
//                 break;
//             }
//             if (state->classCache[i].length ==
//                 state->result->u.ucclass.kidlen) {
//                 for (n = 0; ; n++) {
//                     if (n == state->classCache[i].length) {
//                         state->result->u.ucclass.index
//                             = state->classCache[i].index;
//                         goto claim;
//                     }
//                     if (state->classCache[i].start[n] != termStart[n])
//                         break;
//                 }
//             }
//         }
//         state->result->u.ucclass.index = state->classCount++;
//
//     claim:
//         /*
//          * Call CalculateBitmapSize now as we want any errors it finds
//          * to be reported during the parse phase, not at execution.
//          */
//         if (!CalculateBitmapSize(state, state->result, termStart, state->cp++))
//             return FALSE;
//         /*
//          * Update classBitmapsMem with number of bytes to hold bmsize bits,
//          * which is (bitsCount + 7) / 8 or (highest_bit + 1 + 7) / 8
//          * or highest_bit / 8 + 1 where highest_bit is u.ucclass.bmsize.
//          */
//         n = (state->result->u.ucclass.bmsize >> 3) + 1;
//         if (n > CLASS_BITMAPS_MEM_LIMIT - state->classBitmapsMem) {
//             ReportRegExpError(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
//             return FALSE;
//         }
//         state->classBitmapsMem += n;
//         /* CLASS, <index> */
//         state->progLength
//             += 1 + GetCompactIndexWidth(state->result->u.ucclass.index);
//         break;
//
//       case '.':
//         state->result = NewRENode(state, REOP_DOT);
//         goto doSimple;
//
//       case '{':
//       {
//         const WCHAR *errp = state->cp--;
//         INT err;
//
//         err = ParseMinMaxQuantifier(state, TRUE);
//         state->cp = errp;
//
//         if (err < 0)
//             goto asFlat;
//
//         /* FALL THROUGH */
//       }
//       case '*':
//       case '+':
//       case '?':
//         throw_error(state->context, state->context->version < SCRIPTLANGUAGEVERSION_ES5 ? JS_E_REGEXP_SYNTAX : JS_E_UNEXPECTED_QUANTIFIER, L"");
//         return FALSE;
//       default:
// asFlat:
//         state->result = NewRENode(state, REOP_FLAT);
//         if (!state->result)
//             return FALSE;
//         state->result->u.flat.chr = c;
//         state->result->u.flat.length = 1;
//         state->result->kid = (void *) (state->cp - 1);
//         state->progLength += 3;
//         break;
//     }
//     return ParseQuantifier(state);
// }
//
// /*
//  * Top-down regular expression grammar, based closely on Perl4.
//  *
//  *  regexp:     altern                  A regular expression is one or more
//  *              altern '|' regexp       alternatives separated by vertical bar.
//  */
// #define INITIAL_STACK_SIZE  128
//
// static BOOL
// ParseRegExp(CompilerState *state)
// {
//     size_t parenIndex;
//     RENode *operand;
//     REOpData *operatorStack;
//     RENode **operandStack;
//     REOp op;
//     INT i;
//     BOOL result = FALSE;
//
//     INT operatorSP = 0, operatorStackSize = INITIAL_STACK_SIZE;
//     INT operandSP = 0, operandStackSize = INITIAL_STACK_SIZE;
//
//     /* Watch out for empty regexp */
//     if (state->cp == state->cpend) {
//         state->result = NewRENode(state, REOP_EMPTY);
//         return (state->result != NULL);
//     }
//
//     operatorStack = malloc(sizeof(REOpData) * operatorStackSize);
//     if (!operatorStack)
//         return FALSE;
//
//     operandStack = malloc(sizeof(RENode *) * operandStackSize);
//     if (!operandStack)
//         goto out;
//
//     for (;;) {
//         parenIndex = state->parenCount;
//         if (state->cp == state->cpend) {
//             /*
//              * If we are at the end of the regexp and we're short one or more
//              * operands, the regexp must have the form /x|/ or some such, with
//              * left parentheses making us short more than one operand.
//              */
//             if (operatorSP >= operandSP) {
//                 operand = NewRENode(state, REOP_EMPTY);
//                 if (!operand)
//                     goto out;
//                 goto pushOperand;
//             }
//         } else {
//             switch (*state->cp) {
//               case '(':
//                 ++state->cp;
//                 if (state->cp + 1 < state->cpend &&
//                     *state->cp == '?' &&
//                     (state->cp[1] == '=' ||
//                      state->cp[1] == '!' ||
//                      state->cp[1] == ':')) {
//                     switch (state->cp[1]) {
//                       case '=':
//                         op = REOP_ASSERT;
//                         /* ASSERT, <next>, ... ASSERTTEST */
//                         state->progLength += 4;
//                         break;
//                       case '!':
//                         op = REOP_ASSERT_NOT;
//                         /* ASSERTNOT, <next>, ... ASSERTNOTTEST */
//                         state->progLength += 4;
//                         break;
//                       default:
//                         op = REOP_LPARENNON;
//                         break;
//                     }
//                     state->cp += 2;
//                 } else {
//                     op = REOP_LPAREN;
//                     /* LPAREN, <index>, ... RPAREN, <index> */
//                     state->progLength
//                         += 2 * (1 + GetCompactIndexWidth(parenIndex));
//                     state->parenCount++;
//                     if (state->parenCount == 65535) {
//                         ReportRegExpError(state, JSREPORT_ERROR,
//                                           JSMSG_TOO_MANY_PARENS);
//                         goto out;
//                     }
//                 }
//                 goto pushOperator;
//
//               case ')':
//                 /*
//                  * If there's no stacked open parenthesis, throw syntax error.
//                  */
//                 for (i = operatorSP - 1; ; i--) {
//                     if (i < 0) {
//                         ReportRegExpError(state, JSREPORT_ERROR,
//                                           JSMSG_UNMATCHED_RIGHT_PAREN);
//                         goto out;
//                     }
//                     if (operatorStack[i].op == REOP_ASSERT ||
//                         operatorStack[i].op == REOP_ASSERT_NOT ||
//                         operatorStack[i].op == REOP_LPARENNON ||
//                         operatorStack[i].op == REOP_LPAREN) {
//                         break;
//                     }
//                 }
//                 /* FALL THROUGH */
//
//               case '|':
//                 /* Expected an operand before these, so make an empty one */
//                 operand = NewRENode(state, REOP_EMPTY);
//                 if (!operand)
//                     goto out;
//                 goto pushOperand;
//
//               default:
//                 if (!ParseTerm(state))
//                     goto out;
//                 operand = state->result;
// pushOperand:
//                 if (operandSP == operandStackSize) {
//                     RENode **tmp;
//                     operandStackSize += operandStackSize;
//                     tmp = realloc(operandStack, sizeof(RENode *) * operandStackSize);
//                     if (!tmp)
//                         goto out;
//                     operandStack = tmp;
//                 }
//                 operandStack[operandSP++] = operand;
//                 break;
//             }
//         }
//
//         /* At the end; process remaining operators. */
// restartOperator:
//         if (state->cp == state->cpend) {
//             while (operatorSP) {
//                 --operatorSP;
//                 if (!ProcessOp(state, &operatorStack[operatorSP],
//                                operandStack, operandSP))
//                     goto out;
//                 --operandSP;
//             }
//             assert(operandSP == 1);
//             state->result = operandStack[0];
//             result = TRUE;
//             goto out;
//         }
//
//         switch (*state->cp) {
//           case '|':
//             /* Process any stacked 'concat' operators */
//             ++state->cp;
//             while (operatorSP &&
//                    operatorStack[operatorSP - 1].op == REOP_CONCAT) {
//                 --operatorSP;
//                 if (!ProcessOp(state, &operatorStack[operatorSP],
//                                operandStack, operandSP)) {
//                     goto out;
//                 }
//                 --operandSP;
//             }
//             op = REOP_ALT;
//             goto pushOperator;
//
//           case ')':
//             /*
//              * If there's no stacked open parenthesis, throw syntax error.
//              */
//             for (i = operatorSP - 1; ; i--) {
//                 if (i < 0) {
//                     ReportRegExpError(state, JSREPORT_ERROR,
//                                       JSMSG_UNMATCHED_RIGHT_PAREN);
//                     goto out;
//                 }
//                 if (operatorStack[i].op == REOP_ASSERT ||
//                     operatorStack[i].op == REOP_ASSERT_NOT ||
//                     operatorStack[i].op == REOP_LPARENNON ||
//                     operatorStack[i].op == REOP_LPAREN) {
//                     break;
//                 }
//             }
//             ++state->cp;
//
//             /* Process everything on the stack until the open parenthesis. */
//             for (;;) {
//                 assert(operatorSP);
//                 --operatorSP;
//                 switch (operatorStack[operatorSP].op) {
//                   case REOP_ASSERT:
//                   case REOP_ASSERT_NOT:
//                   case REOP_LPAREN:
//                     operand = NewRENode(state, operatorStack[operatorSP].op);
//                     if (!operand)
//                         goto out;
//                     operand->u.parenIndex =
//                         operatorStack[operatorSP].parenIndex;
//                     assert(operandSP);
//                     operand->kid = operandStack[operandSP - 1];
//                     operandStack[operandSP - 1] = operand;
//                     if (state->treeDepth == TREE_DEPTH_MAX) {
//                         ReportRegExpError(state, JSREPORT_ERROR,
//                                           JSMSG_REGEXP_TOO_COMPLEX);
//                         goto out;
//                     }
//                     ++state->treeDepth;
//                     /* FALL THROUGH */
//
//                   case REOP_LPARENNON:
//                     state->result = operandStack[operandSP - 1];
//                     if (!ParseQuantifier(state))
//                         goto out;
//                     operandStack[operandSP - 1] = state->result;
//                     goto restartOperator;
//                   default:
//                     if (!ProcessOp(state, &operatorStack[operatorSP],
//                                    operandStack, operandSP))
//                         goto out;
//                     --operandSP;
//                     break;
//                 }
//             }
//             break;
//
//           case '{':
//           {
//             const WCHAR *errp = state->cp;
//
//             if (ParseMinMaxQuantifier(state, TRUE) < 0) {
//                 /*
//                  * This didn't even scan correctly as a quantifier, so we should
//                  * treat it as flat.
//                  */
//                 op = REOP_CONCAT;
//                 goto pushOperator;
//             }
//
//             state->cp = errp;
//             /* FALL THROUGH */
//           }
//
//           case '+':
//           case '*':
//           case '?':
//             ReportRegExpErrorHelper(state, JSREPORT_ERROR, JSMSG_BAD_QUANTIFIER,
//                                     state->cp);
//             result = FALSE;
//             goto out;
//
//           default:
//             /* Anything else is the start of the next term. */
//             op = REOP_CONCAT;
// pushOperator:
//             if (operatorSP == operatorStackSize) {
//                 REOpData *tmp;
//                 operatorStackSize += operatorStackSize;
//                 tmp = realloc(operatorStack, sizeof(REOpData) * operatorStackSize);
//                 if (!tmp)
//                     goto out;
//                 operatorStack = tmp;
//             }
//             operatorStack[operatorSP].op = op;
//             operatorStack[operatorSP].errPos = state->cp;
//             operatorStack[operatorSP++].parenIndex = parenIndex;
//             break;
//         }
//     }
// out:
//     free(operatorStack);
//     free(operandStack);
//     return result;
// }
//
// /*
//  * Save the current state of the match - the position in the input
//  * text as well as the position in the bytecode. The state of any
//  * parent expressions is also saved (preceding state).
//  * Contents of parenCount parentheses from parenIndex are also saved.
//  */
// static REBackTrackData *
// PushBackTrackState(REGlobalData *gData, REOp op,
//                    jsbytecode *target, match_state_t *x, const WCHAR *cp,
//                    size_t parenIndex, size_t parenCount)
// {
//     size_t i;
//     REBackTrackData *result =
//         (REBackTrackData *) ((char *)gData->backTrackSP + gData->cursz);
//
//     size_t sz = sizeof(REBackTrackData) +
//                 gData->stateStackTop * sizeof(REProgState) +
//                 parenCount * sizeof(RECapture);
//
//     ptrdiff_t btsize = gData->backTrackStackSize;
//     ptrdiff_t btincr = ((char *)result + sz) -
//                        ((char *)gData->backTrackStack + btsize);
//
//     TRACE("\tBT_Push: %Iu,%Iu\n", (ULONG_PTR)parenIndex, (ULONG_PTR)parenCount);
//
//     JS_COUNT_OPERATION(gData->cx, JSOW_JUMP * (1 + parenCount));
//     if (btincr > 0) {
//         ptrdiff_t offset = (char *)result - (char *)gData->backTrackStack;
//
//         JS_COUNT_OPERATION(gData->cx, JSOW_ALLOCATION);
//         btincr = ((btincr+btsize-1)/btsize)*btsize;
//         gData->backTrackStack = heap_pool_grow(gData->pool, gData->backTrackStack, btsize, btincr);
//         if (!gData->backTrackStack) {
//             throw_error(gData->cx, E_OUTOFMEMORY, L"");
//             gData->ok = FALSE;
//             return NULL;
//         }
//         gData->backTrackStackSize = btsize + btincr;
//         result = (REBackTrackData *) ((char *)gData->backTrackStack + offset);
//     }
//     gData->backTrackSP = result;
//     result->sz = gData->cursz;
//     gData->cursz = sz;
//
//     result->backtrack_op = op;
//     result->backtrack_pc = target;
//     result->cp = cp;
//     result->parenCount = parenCount;
//     result->parenIndex = parenIndex;
//
//     result->saveStateStackTop = gData->stateStackTop;
//     assert(gData->stateStackTop);
//     memcpy(result + 1, gData->stateStack,
//            sizeof(REProgState) * result->saveStateStackTop);
//
//     if (parenCount != 0) {
//         memcpy((char *)(result + 1) +
//                sizeof(REProgState) * result->saveStateStackTop,
//                &x->parens[parenIndex],
//                sizeof(RECapture) * parenCount);
//         for (i = 0; i != parenCount; i++)
//             x->parens[parenIndex + i].index = -1;
//     }
//
//     return result;
// }
//
// static inline match_state_t *
// FlatNIMatcher(REGlobalData *gData, match_state_t *x, const WCHAR *matchChars,
//               size_t length)
// {
//     size_t i;
//     assert(gData->cpend >= x->cp);
//     if (length > (size_t)(gData->cpend - x->cp))
//         return NULL;
//     for (i = 0; i != length; i++) {
//         if (towupper(matchChars[i]) != towupper(x->cp[i]))
//             return NULL;
//     }
//     x->cp += length;
//     return x;
// }
//
// /*
//  * 1. Evaluate DecimalEscape to obtain an EscapeValue E.
//  * 2. If E is not a character then go to step 6.
//  * 3. Let ch be E's character.
//  * 4. Let A be a one-element RECharSet containing the character ch.
//  * 5. Call CharacterSetMatcher(A, false) and return its Matcher result.
//  * 6. E must be an integer. Let n be that integer.
//  * 7. If n=0 or n>NCapturingParens then throw a SyntaxError exception.
//  * 8. Return an internal Matcher closure that takes two arguments, a State x
//  *    and a Continuation c, and performs the following:
//  *     1. Let cap be x's captures internal array.
//  *     2. Let s be cap[n].
//  *     3. If s is undefined, then call c(x) and return its result.
//  *     4. Let e be x's endIndex.
//  *     5. Let len be s's length.
//  *     6. Let f be e+len.
//  *     7. If f>InputLength, return failure.
//  *     8. If there exists an integer i between 0 (inclusive) and len (exclusive)
//  *        such that Canonicalize(s[i]) is not the same character as
//  *        Canonicalize(Input [e+i]), then return failure.
//  *     9. Let y be the State (f, cap).
//  *     10. Call c(y) and return its result.
//  */
// static match_state_t *
// BackrefMatcher(REGlobalData *gData, match_state_t *x, size_t parenIndex)
// {
//     size_t len, i;
//     const WCHAR *parenContent;
//     RECapture *cap = &x->parens[parenIndex];
//
//     if (cap->index == -1)
//         return x;
//
//     len = cap->length;
//     if (x->cp + len > gData->cpend)
//         return NULL;
//
//     parenContent = &gData->cpbegin[cap->index];
//     if (gData->regexp->flags & REG_FOLD) {
//         for (i = 0; i < len; i++) {
//             if (towupper(parenContent[i]) != towupper(x->cp[i]))
//                 return NULL;
//         }
//     } else {
//         for (i = 0; i < len; i++) {
//             if (parenContent[i] != x->cp[i])
//                 return NULL;
//         }
//     }
//     x->cp += len;
//     return x;
// }
//
// /* Add a single character to the RECharSet */
// static void
// AddCharacterToCharSet(RECharSet *cs, WCHAR c)
// {
//     UINT byteIndex = (UINT)(c >> 3);
//     assert(c <= cs->length);
//     cs->u.bits[byteIndex] |= 1 << (c & 0x7);
// }
//
//
// /* Add a character range, c1 to c2 (inclusive) to the RECharSet */
// static void
// AddCharacterRangeToCharSet(RECharSet *cs, UINT c1, UINT c2)
// {
//     UINT i;
//
//     UINT byteIndex1 = c1 >> 3;
//     UINT byteIndex2 = c2 >> 3;
//
//     assert(c2 <= cs->length && c1 <= c2);
//
//     c1 &= 0x7;
//     c2 &= 0x7;
//
//     if (byteIndex1 == byteIndex2) {
//         cs->u.bits[byteIndex1] |= ((BYTE)0xFF >> (7 - (c2 - c1))) << c1;
//     } else {
//         cs->u.bits[byteIndex1] |= 0xFF << c1;
//         for (i = byteIndex1 + 1; i < byteIndex2; i++)
//             cs->u.bits[i] = 0xFF;
//         cs->u.bits[byteIndex2] |= (BYTE)0xFF >> (7 - c2);
//     }
// }
//
// /* Compile the source of the class into a RECharSet */
// static BOOL
// ProcessCharSet(REGlobalData *gData, RECharSet *charSet)
// {
//     const WCHAR *src, *end;
//     BOOL inRange = FALSE;
//     WCHAR rangeStart = 0;
//     UINT byteLength, n;
//     WCHAR c, thisCh;
//     INT nDigits, i;
//
//     assert(!charSet->converted);
//     /*
//      * Assert that startIndex and length points to chars inside [] inside
//      * source string.
//      */
//     assert(1 <= charSet->u.src.startIndex);
//     assert(charSet->u.src.startIndex < gData->regexp->source_len);
//     assert(charSet->u.src.length <= gData->regexp->source_len
//             - 1 - charSet->u.src.startIndex);
//
//     charSet->converted = TRUE;
//     src = gData->regexp->source + charSet->u.src.startIndex;
//
//     end = src + charSet->u.src.length;
//
//     assert(src[-1] == '[' && end[0] == ']');
//
//     byteLength = (charSet->length >> 3) + 1;
//     charSet->u.bits = malloc(byteLength);
//     if (!charSet->u.bits) {
//         throw_error(gData->cx, E_OUTOFMEMORY, L"");
//         gData->ok = FALSE;
//         return FALSE;
//     }
//     memset(charSet->u.bits, 0, byteLength);
//
//     if (src == end)
//         return TRUE;
//
//     if (*src == '^') {
//         assert(charSet->sense == FALSE);
//         ++src;
//     } else {
//         assert(charSet->sense == TRUE);
//     }
//
//     while (src != end) {
//         switch (*src) {
//           case '\\':
//             ++src;
//             c = *src++;
//             switch (c) {
//               case 'b':
//                 thisCh = 0x8;
//                 break;
//               case 'f':
//                 thisCh = 0xC;
//                 break;
//               case 'n':
//                 thisCh = 0xA;
//                 break;
//               case 'r':
//                 thisCh = 0xD;
//                 break;
//               case 't':
//                 thisCh = 0x9;
//                 break;
//               case 'v':
//                 thisCh = 0xB;
//                 break;
//               case 'c':
//                 if (src < end && JS_ISWORD(*src)) {
//                     thisCh = (WCHAR)(*src++ & 0x1F);
//                 } else {
//                     --src;
//                     thisCh = '\\';
//                 }
//                 break;
//               case 'x':
//                 nDigits = 2;
//                 goto lexHex;
//               case 'u':
//                 nDigits = 4;
//             lexHex:
//                 n = 0;
//                 for (i = 0; (i < nDigits) && (src < end); i++) {
//                     UINT digit;
//                     c = *src++;
//                     if (!isASCIIHexDigit(c, &digit)) {
//                         /*
//                          * Back off to accepting the original '\'
//                          * as a literal
//                          */
//                         src -= i + 1;
//                         n = '\\';
//                         break;
//                     }
//                     n = (n << 4) | digit;
//                 }
//                 thisCh = (WCHAR)n;
//                 break;
//               case '0':
//               case '1':
//               case '2':
//               case '3':
//               case '4':
//               case '5':
//               case '6':
//               case '7':
//                 /*
//                  *  This is a non-ECMA extension - decimal escapes (in this
//                  *  case, octal!) are supposed to be an error inside class
//                  *  ranges, but supported here for backwards compatibility.
//                  */
//                 n = JS7_UNDEC(c);
//                 c = *src;
//                 if ('0' <= c && c <= '7') {
//                     src++;
//                     n = 8 * n + JS7_UNDEC(c);
//                     c = *src;
//                     if ('0' <= c && c <= '7') {
//                         src++;
//                         i = 8 * n + JS7_UNDEC(c);
//                         if (i <= 0377)
//                             n = i;
//                         else
//                             src--;
//                     }
//                 }
//                 thisCh = (WCHAR)n;
//                 break;
//
//               case 'd':
//                 AddCharacterRangeToCharSet(charSet, '0', '9');
//                 continue;   /* don't need range processing */
//               case 'D':
//                 AddCharacterRangeToCharSet(charSet, 0, '0' - 1);
//                 AddCharacterRangeToCharSet(charSet,
//                                            (WCHAR)('9' + 1),
//                                            (WCHAR)charSet->length);
//                 continue;
//               case 's':
//                 for (i = (INT)charSet->length; i >= 0; i--)
//                     if (iswspace(i))
//                         AddCharacterToCharSet(charSet, (WCHAR)i);
//                 continue;
//               case 'S':
//                 for (i = (INT)charSet->length; i >= 0; i--)
//                     if (!iswspace(i))
//                         AddCharacterToCharSet(charSet, (WCHAR)i);
//                 continue;
//               case 'w':
//                 for (i = (INT)charSet->length; i >= 0; i--)
//                     if (JS_ISWORD(i))
//                         AddCharacterToCharSet(charSet, (WCHAR)i);
//                 continue;
//               case 'W':
//                 for (i = (INT)charSet->length; i >= 0; i--)
//                     if (!JS_ISWORD(i))
//                         AddCharacterToCharSet(charSet, (WCHAR)i);
//                 continue;
//               default:
//                 thisCh = c;
//                 break;
//
//             }
//             break;
//
//           default:
//             thisCh = *src++;
//             break;
//
//         }
//         if (inRange) {
//             if (gData->regexp->flags & REG_FOLD) {
//                 assert(rangeStart <= thisCh);
//                 for (i = rangeStart; i <= thisCh; i++) {
//                     WCHAR uch, dch;
//
//                     AddCharacterToCharSet(charSet, i);
//                     uch = towupper(i);
//                     dch = towlower(i);
//                     if (i != uch)
//                         AddCharacterToCharSet(charSet, uch);
//                     if (i != dch)
//                         AddCharacterToCharSet(charSet, dch);
//                 }
//             } else {
//                 AddCharacterRangeToCharSet(charSet, rangeStart, thisCh);
//             }
//             inRange = FALSE;
//         } else {
//             if (gData->regexp->flags & REG_FOLD) {
//                 AddCharacterToCharSet(charSet, towupper(thisCh));
//                 AddCharacterToCharSet(charSet, towlower(thisCh));
//             } else {
//                 AddCharacterToCharSet(charSet, thisCh);
//             }
//             if (src < end - 1) {
//                 if (*src == '-') {
//                     ++src;
//                     inRange = TRUE;
//                     rangeStart = thisCh;
//                 }
//             }
//         }
//     }
//     return TRUE;
// }
//
// static BOOL
// ReallocStateStack(REGlobalData *gData)
// {
//     size_t limit = gData->stateStackLimit;
//     size_t sz = sizeof(REProgState) * limit;
//
//     gData->stateStack = heap_pool_grow(gData->pool, gData->stateStack, sz, sz);
//     if (!gData->stateStack) {
//         throw_error(gData->cx, E_OUTOFMEMORY, L"");
//         gData->ok = FALSE;
//         return FALSE;
//     }
//     gData->stateStackLimit = limit + limit;
//     return TRUE;
// }
//
// #define PUSH_STATE_STACK(data)                                                \
//     do {                                                                      \
//         ++(data)->stateStackTop;                                              \
//         if ((data)->stateStackTop == (data)->stateStackLimit &&               \
//             !ReallocStateStack((data))) {                                     \
//             return NULL;                                                      \
//         }                                                                     \
//     }while(0)
//
// /*
//  * Apply the current op against the given input to see if it's going to match
//  * or fail. Return false if we don't get a match, true if we do. If updatecp is
//  * true, then update the current state's cp. Always update startpc to the next
//  * op.
//  */
// static inline match_state_t *
// SimpleMatch(REGlobalData *gData, match_state_t *x, REOp op,
//             jsbytecode **startpc, BOOL updatecp)
// {
//     match_state_t *result = NULL;
//     WCHAR matchCh;
//     size_t parenIndex;
//     size_t offset, length, index;
//     jsbytecode *pc = *startpc;  /* pc has already been incremented past op */
//     const WCHAR *source;
//     const WCHAR *startcp = x->cp;
//     WCHAR ch;
//     RECharSet *charSet;
//
//     const char *opname = reop_names[op];
//     TRACE("\n%06d: %*s%s\n", (int)(pc - gData->regexp->program),
//           (int)gData->stateStackTop * 2, "", opname);
//
//     switch (op) {
//       case REOP_EMPTY:
//         result = x;
//         break;
//       case REOP_BOL:
//         if (x->cp != gData->cpbegin) {
//             if (/*!gData->cx->regExpStatics.multiline &&  FIXME !!! */
//                 !(gData->regexp->flags & REG_MULTILINE)) {
//                 break;
//             }
//             if (!RE_IS_LINE_TERM(x->cp[-1]))
//                 break;
//         }
//         result = x;
//         break;
//       case REOP_EOL:
//         if (x->cp != gData->cpend) {
//             if (/*!gData->cx->regExpStatics.multiline &&*/
//                 !(gData->regexp->flags & REG_MULTILINE)) {
//                 break;
//             }
//             if (!RE_IS_LINE_TERM(*x->cp))
//                 break;
//         }
//         result = x;
//         break;
//       case REOP_WBDRY:
//         if ((x->cp == gData->cpbegin || !JS_ISWORD(x->cp[-1])) ^
//             !(x->cp != gData->cpend && JS_ISWORD(*x->cp))) {
//             result = x;
//         }
//         break;
//       case REOP_WNONBDRY:
//         if ((x->cp == gData->cpbegin || !JS_ISWORD(x->cp[-1])) ^
//             (x->cp != gData->cpend && JS_ISWORD(*x->cp))) {
//             result = x;
//         }
//         break;
//       case REOP_DOT:
//         if (x->cp != gData->cpend && !RE_IS_LINE_TERM(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_DIGIT:
//         if (x->cp != gData->cpend && JS7_ISDEC(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_NONDIGIT:
//         if (x->cp != gData->cpend && !JS7_ISDEC(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_ALNUM:
//         if (x->cp != gData->cpend && JS_ISWORD(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_NONALNUM:
//         if (x->cp != gData->cpend && !JS_ISWORD(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_SPACE:
//         if (x->cp != gData->cpend && iswspace(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_NONSPACE:
//         if (x->cp != gData->cpend && !iswspace(*x->cp)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_BACKREF:
//         pc = ReadCompactIndex(pc, &parenIndex);
//         assert(parenIndex < gData->regexp->parenCount);
//         result = BackrefMatcher(gData, x, parenIndex);
//         break;
//       case REOP_FLAT:
//         pc = ReadCompactIndex(pc, &offset);
//         assert(offset < gData->regexp->source_len);
//         pc = ReadCompactIndex(pc, &length);
//         assert(1 <= length);
//         assert(length <= gData->regexp->source_len - offset);
//         if (length <= (size_t)(gData->cpend - x->cp)) {
//             source = gData->regexp->source + offset;
//             TRACE("%s\n", debugstr_wn(source, length));
//             for (index = 0; index != length; index++) {
//                 if (source[index] != x->cp[index])
//                     return NULL;
//             }
//             x->cp += length;
//             result = x;
//         }
//         break;
//       case REOP_FLAT1:
//         matchCh = *pc++;
//         TRACE(" '%c' == '%c'\n", (char)matchCh, (char)*x->cp);
//         if (x->cp != gData->cpend && *x->cp == matchCh) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_FLATi:
//         pc = ReadCompactIndex(pc, &offset);
//         assert(offset < gData->regexp->source_len);
//         pc = ReadCompactIndex(pc, &length);
//         assert(1 <= length);
//         assert(length <= gData->regexp->source_len - offset);
//         source = gData->regexp->source;
//         result = FlatNIMatcher(gData, x, source + offset, length);
//         break;
//       case REOP_FLAT1i:
//         matchCh = *pc++;
//         if (x->cp != gData->cpend && towupper(*x->cp) == towupper(matchCh)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_UCFLAT1:
//         matchCh = GET_ARG(pc);
//         TRACE(" '%c' == '%c'\n", (char)matchCh, (char)*x->cp);
//         pc += ARG_LEN;
//         if (x->cp != gData->cpend && *x->cp == matchCh) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_UCFLAT1i:
//         matchCh = GET_ARG(pc);
//         pc += ARG_LEN;
//         if (x->cp != gData->cpend && towupper(*x->cp) == towupper(matchCh)) {
//             result = x;
//             result->cp++;
//         }
//         break;
//       case REOP_CLASS:
//         pc = ReadCompactIndex(pc, &index);
//         assert(index < gData->regexp->classCount);
//         if (x->cp != gData->cpend) {
//             charSet = &gData->regexp->classList[index];
//             assert(charSet->converted);
//             ch = *x->cp;
//             index = ch >> 3;
//             if (charSet->length != 0 &&
//                 ch <= charSet->length &&
//                 (charSet->u.bits[index] & (1 << (ch & 0x7)))) {
//                 result = x;
//                 result->cp++;
//             }
//         }
//         break;
//       case REOP_NCLASS:
//         pc = ReadCompactIndex(pc, &index);
//         assert(index < gData->regexp->classCount);
//         if (x->cp != gData->cpend) {
//             charSet = &gData->regexp->classList[index];
//             assert(charSet->converted);
//             ch = *x->cp;
//             index = ch >> 3;
//             if (charSet->length == 0 ||
//                 ch > charSet->length ||
//                 !(charSet->u.bits[index] & (1 << (ch & 0x7)))) {
//                 result = x;
//                 result->cp++;
//             }
//         }
//         break;
//
//       default:
//         assert(FALSE);
//     }
//     if (result) {
//         if (!updatecp)
//             x->cp = startcp;
//         *startpc = pc;
//         TRACE(" *\n");
//         return result;
//     }
//     x->cp = startcp;
//     return NULL;
// }
//
// static inline match_state_t *
// ExecuteREBytecode(REGlobalData *gData, match_state_t *x)
// {
//     match_state_t *result = NULL;
//     REBackTrackData *backTrackData;
//     jsbytecode *nextpc, *testpc;
//     REOp nextop;
//     RECapture *cap;
//     REProgState *curState;
//     const WCHAR *startcp;
//     size_t parenIndex, k;
//     size_t parenSoFar = 0;
//
//     WCHAR matchCh1, matchCh2;
//     RECharSet *charSet;
//
//     BOOL anchor;
//     jsbytecode *pc = gData->regexp->program;
//     REOp op = (REOp) *pc++;
//
//     /*
//      * If the first node is a simple match, step the index into the string
//      * until that match is made, or fail if it can't be found at all.
//      */
//     if (REOP_IS_SIMPLE(op) && !(gData->regexp->flags & REG_STICKY)) {
//         anchor = FALSE;
//         while (x->cp <= gData->cpend) {
//             nextpc = pc;    /* reset back to start each time */
//             result = SimpleMatch(gData, x, op, &nextpc, TRUE);
//             if (result) {
//                 anchor = TRUE;
//                 x = result;
//                 pc = nextpc;    /* accept skip to next opcode */
//                 op = (REOp) *pc++;
//                 assert(op < REOP_LIMIT);
//                 break;
//             }
//             gData->skipped++;
//             x->cp++;
//         }
//         if (!anchor)
//             goto bad;
//     }
//
//     for (;;) {
//         const char *opname = reop_names[op];
//         TRACE("\n%06d: %*s%s\n", (int)(pc - gData->regexp->program),
//               (int)gData->stateStackTop * 2, "", opname);
//
//         if (REOP_IS_SIMPLE(op)) {
//             result = SimpleMatch(gData, x, op, &pc, TRUE);
//         } else {
//             curState = &gData->stateStack[gData->stateStackTop];
//             switch (op) {
//               case REOP_END:
//                 goto good;
//               case REOP_ALTPREREQ2:
//                 nextpc = pc + GET_OFFSET(pc);   /* start of next op */
//                 pc += ARG_LEN;
//                 matchCh2 = GET_ARG(pc);
//                 pc += ARG_LEN;
//                 k = GET_ARG(pc);
//                 pc += ARG_LEN;
//
//                 if (x->cp != gData->cpend) {
//                     if (*x->cp == matchCh2)
//                         goto doAlt;
//
//                     charSet = &gData->regexp->classList[k];
//                     if (!charSet->converted && !ProcessCharSet(gData, charSet))
//                         goto bad;
//                     matchCh1 = *x->cp;
//                     k = matchCh1 >> 3;
//                     if ((charSet->length == 0 ||
//                          matchCh1 > charSet->length ||
//                          !(charSet->u.bits[k] & (1 << (matchCh1 & 0x7)))) ^
//                         charSet->sense) {
//                         goto doAlt;
//                     }
//                 }
//                 result = NULL;
//                 break;
//
//               case REOP_ALTPREREQ:
//                 nextpc = pc + GET_OFFSET(pc);   /* start of next op */
//                 pc += ARG_LEN;
//                 matchCh1 = GET_ARG(pc);
//                 pc += ARG_LEN;
//                 matchCh2 = GET_ARG(pc);
//                 pc += ARG_LEN;
//                 if (x->cp == gData->cpend ||
//                     (*x->cp != matchCh1 && *x->cp != matchCh2)) {
//                     result = NULL;
//                     break;
//                 }
//                 /* else fall through... */
//
//               case REOP_ALT:
//               doAlt:
//                 nextpc = pc + GET_OFFSET(pc);   /* start of next alternate */
//                 pc += ARG_LEN;                  /* start of this alternate */
//                 curState->parenSoFar = parenSoFar;
//                 PUSH_STATE_STACK(gData);
//                 op = (REOp) *pc++;
//                 startcp = x->cp;
//                 if (REOP_IS_SIMPLE(op)) {
//                     if (!SimpleMatch(gData, x, op, &pc, TRUE)) {
//                         op = (REOp) *nextpc++;
//                         pc = nextpc;
//                         continue;
//                     }
//                     result = x;
//                     op = (REOp) *pc++;
//                 }
//                 nextop = (REOp) *nextpc++;
//                 if (!PushBackTrackState(gData, nextop, nextpc, x, startcp, 0, 0))
//                     goto bad;
//                 continue;
//
//               /*
//                * Occurs at (successful) end of REOP_ALT,
//                */
//               case REOP_JUMP:
//                 /*
//                  * If we have not gotten a result here, it is because of an
//                  * empty match.  Do the same thing REOP_EMPTY would do.
//                  */
//                 if (!result)
//                     result = x;
//
//                 --gData->stateStackTop;
//                 pc += GET_OFFSET(pc);
//                 op = (REOp) *pc++;
//                 continue;
//
//               /*
//                * Occurs at last (successful) end of REOP_ALT,
//                */
//               case REOP_ENDALT:
//                 /*
//                  * If we have not gotten a result here, it is because of an
//                  * empty match.  Do the same thing REOP_EMPTY would do.
//                  */
//                 if (!result)
//                     result = x;
//
//                 --gData->stateStackTop;
//                 op = (REOp) *pc++;
//                 continue;
//
//               case REOP_LPAREN:
//                 pc = ReadCompactIndex(pc, &parenIndex);
//                 TRACE("[ %Iu ]\n", (ULONG_PTR)parenIndex);
//                 assert(parenIndex < gData->regexp->parenCount);
//                 if (parenIndex + 1 > parenSoFar)
//                     parenSoFar = parenIndex + 1;
//                 x->parens[parenIndex].index = x->cp - gData->cpbegin;
//                 x->parens[parenIndex].length = 0;
//                 op = (REOp) *pc++;
//                 continue;
//
//               case REOP_RPAREN:
//               {
//                 ptrdiff_t delta;
//
//                 pc = ReadCompactIndex(pc, &parenIndex);
//                 assert(parenIndex < gData->regexp->parenCount);
//                 cap = &x->parens[parenIndex];
//                 delta = x->cp - (gData->cpbegin + cap->index);
//                 cap->length = (delta < 0) ? 0 : (size_t) delta;
//                 op = (REOp) *pc++;
//
//                 if (!result)
//                     result = x;
//                 continue;
//               }
//               case REOP_ASSERT:
//                 nextpc = pc + GET_OFFSET(pc);  /* start of term after ASSERT */
//                 pc += ARG_LEN;                 /* start of ASSERT child */
//                 op = (REOp) *pc++;
//                 testpc = pc;
//                 if (REOP_IS_SIMPLE(op) &&
//                     !SimpleMatch(gData, x, op, &testpc, FALSE)) {
//                     result = NULL;
//                     break;
//                 }
//                 curState->u.assertion.top =
//                     (char *)gData->backTrackSP - (char *)gData->backTrackStack;
//                 curState->u.assertion.sz = gData->cursz;
//                 curState->index = x->cp - gData->cpbegin;
//                 curState->parenSoFar = parenSoFar;
//                 PUSH_STATE_STACK(gData);
//                 if (!PushBackTrackState(gData, REOP_ASSERTTEST,
//                                         nextpc, x, x->cp, 0, 0)) {
//                     goto bad;
//                 }
//                 continue;
//
//               case REOP_ASSERT_NOT:
//                 nextpc = pc + GET_OFFSET(pc);
//                 pc += ARG_LEN;
//                 op = (REOp) *pc++;
//                 testpc = pc;
//                 if (REOP_IS_SIMPLE(op) /* Note - fail to fail! */ &&
//                     SimpleMatch(gData, x, op, &testpc, FALSE) &&
//                     *testpc == REOP_ASSERTNOTTEST) {
//                     result = NULL;
//                     break;
//                 }
//                 curState->u.assertion.top
//                     = (char *)gData->backTrackSP -
//                       (char *)gData->backTrackStack;
//                 curState->u.assertion.sz = gData->cursz;
//                 curState->index = x->cp - gData->cpbegin;
//                 curState->parenSoFar = parenSoFar;
//                 PUSH_STATE_STACK(gData);
//                 if (!PushBackTrackState(gData, REOP_ASSERTNOTTEST,
//                                         nextpc, x, x->cp, 0, 0)) {
//                     goto bad;
//                 }
//                 continue;
//
//               case REOP_ASSERTTEST:
//                 --gData->stateStackTop;
//                 --curState;
//                 x->cp = gData->cpbegin + curState->index;
//                 gData->backTrackSP =
//                     (REBackTrackData *) ((char *)gData->backTrackStack +
//                                          curState->u.assertion.top);
//                 gData->cursz = curState->u.assertion.sz;
//                 if (result)
//                     result = x;
//                 break;
//
//               case REOP_ASSERTNOTTEST:
//                 --gData->stateStackTop;
//                 --curState;
//                 x->cp = gData->cpbegin + curState->index;
//                 gData->backTrackSP =
//                     (REBackTrackData *) ((char *)gData->backTrackStack +
//                                          curState->u.assertion.top);
//                 gData->cursz = curState->u.assertion.sz;
//                 result = (!result) ? x : NULL;
//                 break;
//               case REOP_STAR:
//                 curState->u.quantifier.min = 0;
//                 curState->u.quantifier.max = (UINT)-1;
//                 goto quantcommon;
//               case REOP_PLUS:
//                 curState->u.quantifier.min = 1;
//                 curState->u.quantifier.max = (UINT)-1;
//                 goto quantcommon;
//               case REOP_OPT:
//                 curState->u.quantifier.min = 0;
//                 curState->u.quantifier.max = 1;
//                 goto quantcommon;
//               case REOP_QUANT:
//                 pc = ReadCompactIndex(pc, &k);
//                 curState->u.quantifier.min = k;
//                 pc = ReadCompactIndex(pc, &k);
//                 /* max is k - 1 to use one byte for (UINT)-1 sentinel. */
//                 curState->u.quantifier.max = k - 1;
//                 assert(curState->u.quantifier.min <= curState->u.quantifier.max);
//               quantcommon:
//                 if (curState->u.quantifier.max == 0) {
//                     pc = pc + GET_OFFSET(pc);
//                     op = (REOp) *pc++;
//                     result = x;
//                     continue;
//                 }
//                 /* Step over <next> */
//                 nextpc = pc + ARG_LEN;
//                 op = (REOp) *nextpc++;
//                 startcp = x->cp;
//                 if (REOP_IS_SIMPLE(op)) {
//                     if (!SimpleMatch(gData, x, op, &nextpc, TRUE)) {
//                         if (curState->u.quantifier.min == 0)
//                             result = x;
//                         else
//                             result = NULL;
//                         pc = pc + GET_OFFSET(pc);
//                         break;
//                     }
//                     op = (REOp) *nextpc++;
//                     result = x;
//                 }
//                 curState->index = startcp - gData->cpbegin;
//                 curState->continue_op = REOP_REPEAT;
//                 curState->continue_pc = pc;
//                 curState->parenSoFar = parenSoFar;
//                 PUSH_STATE_STACK(gData);
//                 if (curState->u.quantifier.min == 0 &&
//                     !PushBackTrackState(gData, REOP_REPEAT, pc, x, startcp,
//                                         0, 0)) {
//                     goto bad;
//                 }
//                 pc = nextpc;
//                 continue;
//
//               case REOP_ENDCHILD: /* marks the end of a quantifier child */
//                 pc = curState[-1].continue_pc;
//                 op = (REOp) curState[-1].continue_op;
//
//                 if (!result)
//                     result = x;
//                 continue;
//
//               case REOP_REPEAT:
//                 --curState;
//                 do {
//                     --gData->stateStackTop;
//                     if (!result) {
//                         /* Failed, see if we have enough children. */
//                         if (curState->u.quantifier.min == 0)
//                             goto repeatDone;
//                         goto break_switch;
//                     }
//                     if (curState->u.quantifier.min == 0 &&
//                         x->cp == gData->cpbegin + curState->index) {
//                         /* matched an empty string, that'll get us nowhere */
//                         result = NULL;
//                         goto break_switch;
//                     }
//                     if (curState->u.quantifier.min != 0)
//                         curState->u.quantifier.min--;
//                     if (curState->u.quantifier.max != (UINT) -1)
//                         curState->u.quantifier.max--;
//                     if (curState->u.quantifier.max == 0)
//                         goto repeatDone;
//                     nextpc = pc + ARG_LEN;
//                     nextop = (REOp) *nextpc;
//                     startcp = x->cp;
//                     if (REOP_IS_SIMPLE(nextop)) {
//                         nextpc++;
//                         if (!SimpleMatch(gData, x, nextop, &nextpc, TRUE)) {
//                             if (curState->u.quantifier.min == 0)
//                                 goto repeatDone;
//                             result = NULL;
//                             goto break_switch;
//                         }
//                         result = x;
//                     }
//                     curState->index = startcp - gData->cpbegin;
//                     PUSH_STATE_STACK(gData);
//                     if (curState->u.quantifier.min == 0 &&
//                         !PushBackTrackState(gData, REOP_REPEAT,
//                                             pc, x, startcp,
//                                             curState->parenSoFar,
//                                             parenSoFar -
//                                             curState->parenSoFar)) {
//                         goto bad;
//                     }
//                 } while (*nextpc == REOP_ENDCHILD);
//                 pc = nextpc;
//                 op = (REOp) *pc++;
//                 parenSoFar = curState->parenSoFar;
//                 continue;
//
//               repeatDone:
//                 result = x;
//                 pc += GET_OFFSET(pc);
//                 goto break_switch;
//
//               case REOP_MINIMALSTAR:
//                 curState->u.quantifier.min = 0;
//                 curState->u.quantifier.max = (UINT)-1;
//                 goto minimalquantcommon;
//               case REOP_MINIMALPLUS:
//                 curState->u.quantifier.min = 1;
//                 curState->u.quantifier.max = (UINT)-1;
//                 goto minimalquantcommon;
//               case REOP_MINIMALOPT:
//                 curState->u.quantifier.min = 0;
//                 curState->u.quantifier.max = 1;
//                 goto minimalquantcommon;
//               case REOP_MINIMALQUANT:
//                 pc = ReadCompactIndex(pc, &k);
//                 curState->u.quantifier.min = k;
//                 pc = ReadCompactIndex(pc, &k);
//                 /* See REOP_QUANT comments about k - 1. */
//                 curState->u.quantifier.max = k - 1;
//                 assert(curState->u.quantifier.min
//                           <= curState->u.quantifier.max);
//               minimalquantcommon:
//                 curState->index = x->cp - gData->cpbegin;
//                 curState->parenSoFar = parenSoFar;
//                 PUSH_STATE_STACK(gData);
//                 if (curState->u.quantifier.min != 0) {
//                     curState->continue_op = REOP_MINIMALREPEAT;
//                     curState->continue_pc = pc;
//                     /* step over <next> */
//                     pc += OFFSET_LEN;
//                     op = (REOp) *pc++;
//                 } else {
//                     if (!PushBackTrackState(gData, REOP_MINIMALREPEAT,
//                                             pc, x, x->cp, 0, 0)) {
//                         goto bad;
//                     }
//                     --gData->stateStackTop;
//                     pc = pc + GET_OFFSET(pc);
//                     op = (REOp) *pc++;
//                 }
//                 continue;
//
//               case REOP_MINIMALREPEAT:
//                 --gData->stateStackTop;
//                 --curState;
//
//                 TRACE("{%d,%d}\n", curState->u.quantifier.min, curState->u.quantifier.max);
// #define PREPARE_REPEAT()                                                      \
//     do {                                                                      \
//         curState->index = x->cp - gData->cpbegin;                          \
//         curState->continue_op = REOP_MINIMALREPEAT;                           \
//         curState->continue_pc = pc;                                           \
//         pc += ARG_LEN;                                                        \
//         for (k = curState->parenSoFar; k < parenSoFar; k++)                   \
//             x->parens[k].index = -1;                                          \
//         PUSH_STATE_STACK(gData);                                              \
//         op = (REOp) *pc++;                                                    \
//         assert(op < REOP_LIMIT);                                              \
//     }while(0)
//
//                 if (!result) {
//                     TRACE(" -\n");
//                     /*
//                      * Non-greedy failure - try to consume another child.
//                      */
//                     if (curState->u.quantifier.max == (UINT) -1 ||
//                         curState->u.quantifier.max > 0) {
//                         PREPARE_REPEAT();
//                         continue;
//                     }
//                     /* Don't need to adjust pc since we're going to pop. */
//                     break;
//                 }
//                 if (curState->u.quantifier.min == 0 &&
//                     x->cp == gData->cpbegin + curState->index) {
//                     /* Matched an empty string, that'll get us nowhere. */
//                     result = NULL;
//                     break;
//                 }
//                 if (curState->u.quantifier.min != 0)
//                     curState->u.quantifier.min--;
//                 if (curState->u.quantifier.max != (UINT) -1)
//                     curState->u.quantifier.max--;
//                 if (curState->u.quantifier.min != 0) {
//                     PREPARE_REPEAT();
//                     continue;
//                 }
//                 curState->index = x->cp - gData->cpbegin;
//                 curState->parenSoFar = parenSoFar;
//                 PUSH_STATE_STACK(gData);
//                 if (!PushBackTrackState(gData, REOP_MINIMALREPEAT,
//                                         pc, x, x->cp,
//                                         curState->parenSoFar,
//                                         parenSoFar - curState->parenSoFar)) {
//                     goto bad;
//                 }
//                 --gData->stateStackTop;
//                 pc = pc + GET_OFFSET(pc);
//                 op = (REOp) *pc++;
//                 assert(op < REOP_LIMIT);
//                 continue;
//               default:
//                 assert(FALSE);
//                 result = NULL;
//             }
//           break_switch:;
//         }
//
//         /*
//          *  If the match failed and there's a backtrack option, take it.
//          *  Otherwise this is a complete and utter failure.
//          */
//         if (!result) {
//             if (gData->cursz == 0)
//                 return NULL;
//
//             /* Potentially detect explosive regex here. */
//             gData->backTrackCount++;
//             if (gData->backTrackLimit &&
//                 gData->backTrackCount >= gData->backTrackLimit) {
//                 JS_ReportErrorNumber(gData->cx, js_GetErrorMessage, NULL,
//                                      JSMSG_REGEXP_TOO_COMPLEX);
//                 gData->ok = FALSE;
//                 return NULL;
//             }
//
//             backTrackData = gData->backTrackSP;
//             gData->cursz = backTrackData->sz;
//             gData->backTrackSP =
//                 (REBackTrackData *) ((char *)backTrackData - backTrackData->sz);
//             x->cp = backTrackData->cp;
//             pc = backTrackData->backtrack_pc;
//             op = (REOp) backTrackData->backtrack_op;
//             assert(op < REOP_LIMIT);
//             gData->stateStackTop = backTrackData->saveStateStackTop;
//             assert(gData->stateStackTop);
//
//             memcpy(gData->stateStack, backTrackData + 1,
//                    sizeof(REProgState) * backTrackData->saveStateStackTop);
//             curState = &gData->stateStack[gData->stateStackTop - 1];
//
//             if (backTrackData->parenCount) {
//                 memcpy(&x->parens[backTrackData->parenIndex],
//                        (char *)(backTrackData + 1) +
//                        sizeof(REProgState) * backTrackData->saveStateStackTop,
//                        sizeof(RECapture) * backTrackData->parenCount);
//                 parenSoFar = backTrackData->parenIndex + backTrackData->parenCount;
//             } else {
//                 for (k = curState->parenSoFar; k < parenSoFar; k++)
//                     x->parens[k].index = -1;
//                 parenSoFar = curState->parenSoFar;
//             }
//
//             TRACE("\tBT_Pop: %Id,%Id\n",
//                      (ULONG_PTR)backTrackData->parenIndex,
//                      (ULONG_PTR)backTrackData->parenCount);
//             continue;
//         }
//         x = result;
//
//         /*
//          *  Continue with the expression.
//          */
//         op = (REOp)*pc++;
//         assert(op < REOP_LIMIT);
//     }
//
// bad:
//     TRACE("\n");
//     return NULL;
//
// good:
//     TRACE("\n");
//     return x;
// }
//
// static match_state_t *MatchRegExp(REGlobalData *gData, match_state_t *x)
// {
//     match_state_t *result;
//     const WCHAR *cp = x->cp;
//     const WCHAR *cp2;
//     UINT j;
//
//     /*
//      * Have to include the position beyond the last character
//      * in order to detect end-of-input/line condition.
//      */
//     for (cp2 = cp; cp2 <= gData->cpend; cp2++) {
//         gData->skipped = cp2 - cp;
//         x->cp = cp2;
//         for (j = 0; j < gData->regexp->parenCount; j++)
//             x->parens[j].index = -1;
//         result = ExecuteREBytecode(gData, x);
//         if (!gData->ok || result || (gData->regexp->flags & REG_STICKY))
//             return result;
//         gData->backTrackSP = gData->backTrackStack;
//         gData->cursz = 0;
//         gData->stateStackTop = 0;
//         cp2 = cp + gData->skipped;
//     }
//     return NULL;
// }
//
// static HRESULT InitMatch(regexp_t *re, void *cx, heap_pool_t *pool, REGlobalData *gData)
// {
//     UINT i;
//
//     gData->backTrackStackSize = INITIAL_BACKTRACK;
//     gData->backTrackStack = heap_pool_alloc(gData->pool, INITIAL_BACKTRACK);
//     if (!gData->backTrackStack)
//         goto bad;
//
//     gData->backTrackSP = gData->backTrackStack;
//     gData->cursz = 0;
//     gData->backTrackCount = 0;
//     gData->backTrackLimit = 0;
//
//     gData->stateStackLimit = INITIAL_STATESTACK;
//     gData->stateStack = heap_pool_alloc(gData->pool, sizeof(REProgState) * INITIAL_STATESTACK);
//     if (!gData->stateStack)
//         goto bad;
//
//     gData->stateStackTop = 0;
//     gData->cx = cx;
//     gData->pool = pool;
//     gData->regexp = re;
//     gData->ok = TRUE;
//
//     for (i = 0; i < re->classCount; i++) {
//         if (!re->classList[i].converted &&
//                 !ProcessCharSet(gData, &re->classList[i])) {
//             return E_FAIL;
//         }
//     }
//
//     return S_OK;
//
// bad:
//     gData->ok = FALSE;
//     return E_OUTOFMEMORY;
// }
//
// HRESULT regexp_execute(regexp_t *regexp, void *cx, heap_pool_t *pool,
//         const WCHAR *str, DWORD str_len, match_state_t *result)
// {
//     match_state_t *res;
//     REGlobalData gData;
//     heap_pool_t *mark = heap_pool_mark(pool);
//     const WCHAR *str_beg = result->cp;
//     HRESULT hres;
//
//     assert(result->cp != NULL);
//
//     gData.cpbegin = str;
//     gData.cpend = str+str_len;
//     gData.start = result->cp-str;
//     gData.skipped = 0;
//     gData.pool = pool;
//
//     hres = InitMatch(regexp, cx, pool, &gData);
//     if(FAILED(hres)) {
//         WARN("InitMatch failed\n");
//         heap_pool_clear(mark);
//         return hres;
//     }
//
//     res = MatchRegExp(&gData, result);
//     heap_pool_clear(mark);
//     if(!gData.ok) {
//         WARN("MatchRegExp failed\n");
//         return E_FAIL;
//     }
//
//     if(!res) {
//         result->match_len = 0;
//         return S_FALSE;
//     }
//
//     result->match_len = (result->cp-str_beg) - gData.skipped;
//     result->paren_count = regexp->parenCount;
//     return S_OK;
// }
//
// void regexp_destroy(regexp_t *re)
// {
//     if (re->classList) {
//         UINT i;
//         for (i = 0; i < re->classCount; i++) {
//             if (re->classList[i].converted)
//                 free(re->classList[i].u.bits);
//             re->classList[i].u.bits = NULL;
//         }
//         free(re->classList);
//     }
//     free(re);
// }
//
// regexp_t* regexp_new(void *cx, heap_pool_t *pool, const WCHAR *str,
//         DWORD str_len, WORD flags, BOOL flat)
// {
//     regexp_t *re;
//     heap_pool_t *mark;
//     CompilerState state;
//     size_t resize;
//     jsbytecode *endPC;
//     UINT i;
//     size_t len;
//
//     re = NULL;
//     mark = heap_pool_mark(pool);
//     len = str_len;
//
//     state.context = cx;
//     state.pool = pool;
//     state.cp = str;
//     if (!state.cp)
//         goto out;
//     state.cpbegin = state.cp;
//     state.cpend = state.cp + len;
//     state.flags = flags;
//     state.parenCount = 0;
//     state.classCount = 0;
//     state.progLength = 0;
//     state.treeDepth = 0;
//     state.classBitmapsMem = 0;
//     for (i = 0; i < CLASS_CACHE_SIZE; i++)
//         state.classCache[i].start = NULL;
//
//     if (len != 0 && flat) {
//         state.result = NewRENode(&state, REOP_FLAT);
//         if (!state.result)
//             goto out;
//         state.result->u.flat.chr = *state.cpbegin;
//         state.result->u.flat.length = len;
//         state.result->kid = (void *) state.cpbegin;
//         /* Flat bytecode: REOP_FLAT compact(string_offset) compact(len). */
//         state.progLength += 1 + GetCompactIndexWidth(0)
//                           + GetCompactIndexWidth(len);
//     } else {
//         if (!ParseRegExp(&state))
//             goto out;
//     }
//     resize = core::mem::offset_of!(regexp_t, program) + state.progLength + 1;
//     re = malloc(resize);
//     if (!re)
//         goto out;
//
//     assert(state.classBitmapsMem <= CLASS_BITMAPS_MEM_LIMIT);
//     re->classCount = state.classCount;
//     if (re->classCount) {
//         re->classList = malloc(re->classCount * sizeof(RECharSet));
//         if (!re->classList) {
//             regexp_destroy(re);
//             re = NULL;
//             goto out;
//         }
//         for (i = 0; i < re->classCount; i++)
//             re->classList[i].converted = FALSE;
//     } else {
//         re->classList = NULL;
//     }
//     endPC = EmitREBytecode(&state, re, state.treeDepth, re->program, state.result);
//     if (!endPC) {
//         regexp_destroy(re);
//         re = NULL;
//         goto out;
//     }
//     *endPC++ = REOP_END;
//     /*
//      * Check whether size was overestimated and shrink using realloc.
//      * This is safe since no pointers to newly parsed regexp or its parts
//      * besides re exist here.
//      */
//     if ((size_t)(endPC - re->program) != state.progLength + 1) {
//         regexp_t *tmp;
//         assert((size_t)(endPC - re->program) < state.progLength + 1);
//         resize = core::mem::offset_of!(regexp_t, program) + (endPC - re->program);
//         tmp = realloc(re, resize);
//         if (tmp)
//             re = tmp;
//     }
//
//     re->flags = flags;
//     re->parenCount = state.parenCount;
//     re->source = str;
//     re->source_len = str_len;
//
// out:
//     heap_pool_clear(mark);
//     return re;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

// dll/win32/jscript/regexp.c:1339 ParseTerm. The C `goto` targets (doOctal, doFlat, lexHex, doSimple,
// asFlat, claim) are the `Esc` states of the escape dispatch below; a C `break` out of a switch is the
// fall-out at the end of the outer match, which returns ParseQuantifier(state).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TermEsc {
    None,
    Octal,
    Flat,
    Hex,
    Simple,
    AsFlat,
}

unsafe fn ParseTerm(state: *mut CompilerState) -> BOOL {
    let mut c: WCHAR;
    let mut nDigits: UINT = 0;
    let mut num: UINT;
    let mut tmp: UINT;
    let mut n: UINT;
    let mut i: UINT;
    let mut termStart: *const WCHAR;

    c = *(*state).cp;
    (*state).cp = (*state).cp.add(1);

    match c as UINT {
        0x5E /* '^' */ => {
            (*state).result = NewRENode(state, REOP_BOL);
            if (*state).result.is_null() {
                return FALSE;
            }
            (*state).progLength += 1;
            return TRUE;
        }
        0x24 /* '$' */ => {
            (*state).result = NewRENode(state, REOP_EOL);
            if (*state).result.is_null() {
                return FALSE;
            }
            (*state).progLength += 1;
            return TRUE;
        }
        0x5C /* '\\' */ => {
            let mut esc = TermEsc::None;
            if (*state).cp >= (*state).cpend {
                // a trailing '\' is an error
                ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_TRAILING_SLASH);
                return FALSE;
            }
            c = *(*state).cp;
            (*state).cp = (*state).cp.add(1);
            match c as UINT {
                0x62 /* 'b' */ => {
                    (*state).result = NewRENode(state, REOP_WBDRY);
                    if (*state).result.is_null() {
                        return FALSE;
                    }
                    (*state).progLength += 1;
                    return TRUE;
                }
                0x42 /* 'B' */ => {
                    (*state).result = NewRENode(state, REOP_WNONBDRY);
                    if (*state).result.is_null() {
                        return FALSE;
                    }
                    (*state).progLength += 1;
                    return TRUE;
                }
                // Decimal escape
                0x30 /* '0' */ => {
                    // Give a strict warning. See also the note below.
                    WARN!(b"non-octal digit in an escape sequence that doesn't match a back-reference\n\0".as_ptr() as PCHAR);
                    esc = TermEsc::Octal;
                }
                0x31..=0x39 /* '1'..'9' */ => {
                    termStart = (*state).cp.sub(1);
                    num = GetDecimalValue(c, (*state).parenCount as UINT, Some(FindParenCount), state);
                    if (*state).flags as i32 & JSREG_FIND_PAREN_ERROR != 0 {
                        return FALSE;
                    }
                    if num == OVERFLOW_VALUE {
                        // Give a strict mode warning.
                        WARN!(b"back-reference exceeds number of capturing parentheses\n\0".as_ptr() as PCHAR);

                        // Note: ECMA 262, 15.10.2.9 says that we should throw a syntax
                        // error here. However, for compatibility with IE, we treat the
                        // whole backref as flat if the first character in it is not a
                        // valid octal character, and as an octal escape otherwise.
                        (*state).cp = termStart;
                        if c >= 0x38 /* '8' */ {
                            // Treat this as flat. termStart - 1 is the \.
                            c = 0x5C;
                            esc = TermEsc::AsFlat;
                        } else {
                            // Treat this as an octal escape.
                            esc = TermEsc::Octal;
                        }
                    } else {
                        assert!(1 <= num && num <= 0x10000);
                        (*state).result = NewRENode(state, REOP_BACKREF);
                        if (*state).result.is_null() {
                            return FALSE;
                        }
                        (*(*state).result).u.parenIndex = (num - 1) as usize;
                        (*state).progLength += 1 + GetCompactIndexWidth((*(*state).result).u.parenIndex);
                    }
                }
                // Control escape
                0x66 /* 'f' */ => {
                    c = 0xC;
                    esc = TermEsc::Flat;
                }
                0x6E /* 'n' */ => {
                    c = 0xA;
                    esc = TermEsc::Flat;
                }
                0x72 /* 'r' */ => {
                    c = 0xD;
                    esc = TermEsc::Flat;
                }
                0x74 /* 't' */ => {
                    c = 0x9;
                    esc = TermEsc::Flat;
                }
                0x76 /* 'v' */ => {
                    c = 0xB;
                    esc = TermEsc::Flat;
                }
                // Control letter
                0x63 /* 'c' */ => {
                    if (*state).cp < (*state).cpend && RE_IS_LETTER!(*(*state).cp) {
                        c = (*(*state).cp & 0x1F) as WCHAR;
                        (*state).cp = (*state).cp.add(1);
                    } else {
                        // back off to accepting the original '\' as a literal
                        (*state).cp = (*state).cp.sub(1);
                        c = 0x5C;
                    }
                    esc = TermEsc::Flat;
                }
                // HexEscapeSequence
                0x78 /* 'x' */ => {
                    nDigits = 2;
                    esc = TermEsc::Hex;
                }
                // UnicodeEscapeSequence
                0x75 /* 'u' */ => {
                    nDigits = 4;
                    esc = TermEsc::Hex;
                }
                // Character class escapes
                0x64 /* 'd' */ => {
                    (*state).result = NewRENode(state, REOP_DIGIT);
                    esc = TermEsc::Simple;
                }
                0x44 /* 'D' */ => {
                    (*state).result = NewRENode(state, REOP_NONDIGIT);
                    esc = TermEsc::Simple;
                }
                0x73 /* 's' */ => {
                    (*state).result = NewRENode(state, REOP_SPACE);
                    esc = TermEsc::Simple;
                }
                0x53 /* 'S' */ => {
                    (*state).result = NewRENode(state, REOP_NONSPACE);
                    esc = TermEsc::Simple;
                }
                0x77 /* 'w' */ => {
                    (*state).result = NewRENode(state, REOP_ALNUM);
                    esc = TermEsc::Simple;
                }
                0x57 /* 'W' */ => {
                    (*state).result = NewRENode(state, REOP_NONALNUM);
                    esc = TermEsc::Simple;
                }
                // IdentityEscape
                _ => {
                    esc = TermEsc::AsFlat;
                }
            }

            // The goto targets, in the order the C labels appear.
            if esc == TermEsc::Hex {
                // lexHex:
                n = 0;
                i = 0;
                while i < nDigits && (*state).cp < (*state).cpend {
                    let mut digit: UINT = 0;
                    c = *(*state).cp;
                    (*state).cp = (*state).cp.add(1);
                    if isASCIIHexDigit(c, &raw mut digit) == 0 {
                        // Back off to accepting the original 'u' or 'x' as a literal.
                        (*state).cp = (*state).cp.sub((i + 2) as usize);
                        n = *(*state).cp as UINT;
                        (*state).cp = (*state).cp.add(1);
                        break;
                    }
                    n = (n << 4) | digit;
                    i += 1;
                }
                c = n as WCHAR;
                esc = TermEsc::Flat;
            }
            if esc == TermEsc::Octal {
                // doOctal:
                num = 0;
                while (*state).cp < (*state).cpend {
                    c = *(*state).cp;
                    if c < (b'0' as WCHAR) || (b'7' as WCHAR) < c {
                        break;
                    }
                    (*state).cp = (*state).cp.add(1);
                    tmp = 8 * num + (JS7_UNDEC!(c) as UINT);
                    if tmp > 0o377 {
                        break;
                    }
                    num = tmp;
                }
                c = num as WCHAR;
                esc = TermEsc::Flat;
            }
            if esc == TermEsc::Flat {
                // doFlat:
                (*state).result = NewRENode(state, REOP_FLAT);
                if (*state).result.is_null() {
                    return FALSE;
                }
                (*(*(*state).result).u.flat).chr = c;
                (*(*(*state).result).u.flat).length = 1;
                (*state).progLength += 3;
            } else if esc == TermEsc::Simple {
                // doSimple:
                if (*state).result.is_null() {
                    return FALSE;
                }
                (*state).progLength += 1;
            } else if esc == TermEsc::AsFlat {
                // asFlat / the IdentityEscape default
                (*state).result = NewRENode(state, REOP_FLAT);
                if (*state).result.is_null() {
                    return FALSE;
                }
                (*(*(*state).result).u.flat).chr = c;
                (*(*(*state).result).u.flat).length = 1;
                (*(*state).result).kid = (*state).cp.sub(1) as *mut c_void;
                (*state).progLength += 3;
            }
        }
        0x5B /* '[' */ => {
            (*state).result = NewRENode(state, REOP_CLASS);
            if (*state).result.is_null() {
                return FALSE;
            }
            termStart = (*state).cp;
            (*(*(*state).result).u.ucclass).startIndex = termStart.offset_from((*state).cpbegin) as usize;
            loop {
                if (*state).cp == (*state).cpend {
                    ReportRegExpErrorHelper!(state, JSREPORT_ERROR, JSMSG_UNTERM_CLASS, termStart);
                    return FALSE;
                }
                if *(*state).cp == 0x5C {
                    (*state).cp = (*state).cp.add(1);
                    if (*state).cp != (*state).cpend {
                        (*state).cp = (*state).cp.add(1);
                    }
                    continue;
                }
                if *(*state).cp == 0x5D /* ']' */ {
                    (*(*(*state).result).u.ucclass).kidlen = (*state).cp.offset_from(termStart) as usize;
                    break;
                }
                (*state).cp = (*state).cp.add(1);
            }
            'claim: {
                i = 0;
                while (i as usize) < CLASS_CACHE_SIZE {
                    let ci = i as usize;
                    if (*state).classCache[ci].start.is_null() {
                        (*state).classCache[ci].start = termStart;
                        (*state).classCache[ci].length = (*(*(*state).result).u.ucclass).kidlen;
                        (*state).classCache[ci].index = (*state).classCount;
                        break;
                    }
                    if (*state).classCache[ci].length == (*(*(*state).result).u.ucclass).kidlen {
                        n = 0;
                        loop {
                            if n as usize == (*state).classCache[ci].length {
                                (*(*(*state).result).u.ucclass).index = (*state).classCache[ci].index;
                                break 'claim;
                            }
                            if *(*state).classCache[ci].start.add(n as usize) != *termStart.add(n as usize) {
                                break;
                            }
                            n += 1;
                        }
                    }
                    i += 1;
                }
                (*(*(*state).result).u.ucclass).index = (*state).classCount;
                (*state).classCount += 1;
            }
            // claim:
            // Call CalculateBitmapSize now as we want any errors it finds to be reported during the parse
            // phase, not at execution.
            let end = (*state).cp;
            (*state).cp = (*state).cp.add(1);
            if CalculateBitmapSize(state, (*state).result, termStart, end) == 0 {
                return FALSE;
            }
            // Update classBitmapsMem with number of bytes to hold bmsize bits, which is (bitsCount + 7) / 8
            // or (highest_bit + 1 + 7) / 8 or highest_bit / 8 + 1 where highest_bit is u.ucclass.bmsize.
            n = ((*(*(*state).result).u.ucclass).bmsize as UINT >> 3) + 1;
            if n as usize > CLASS_BITMAPS_MEM_LIMIT - (*state).classBitmapsMem {
                ReportRegExpError!(state, JSREPORT_ERROR, JSMSG_REGEXP_TOO_COMPLEX);
                return FALSE;
            }
            (*state).classBitmapsMem += n as usize;
            // CLASS, <index>
            (*state).progLength += 1 + GetCompactIndexWidth((*(*(*state).result).u.ucclass).index);
        }
        0x2E /* '.' */ => {
            (*state).result = NewRENode(state, REOP_DOT);
            // doSimple:
            if (*state).result.is_null() {
                return FALSE;
            }
            (*state).progLength += 1;
        }
        0x7B /* '{' */ => {
            let errp: *const WCHAR = (*state).cp;
            let err: INT;
            (*state).cp = (*state).cp.sub(1);

            err = ParseMinMaxQuantifier(state, TRUE);
            (*state).cp = errp;

            if err < 0 {
                // asFlat, the IdentityEscape default
                (*state).result = NewRENode(state, REOP_FLAT);
                if (*state).result.is_null() {
                    return FALSE;
                }
                (*(*(*state).result).u.flat).chr = c;
                (*(*(*state).result).u.flat).length = 1;
                (*(*state).result).kid = (*state).cp.sub(1) as *mut c_void;
                (*state).progLength += 3;
            } else {
                // FALL THROUGH
                throw_error(
                    (*state).context,
                    if (*(*state).context).version < SCRIPTLANGUAGEVERSION_ES5 {
                        JS_E_REGEXP_SYNTAX
                    } else {
                        JS_E_UNEXPECTED_QUANTIFIER
                    },
                    [0 as WCHAR].as_ptr(),
                );
                return FALSE;
            }
        }
        0x2A /* '*' */ | 0x2B /* '+' */ | 0x3F /* '?' */ => {
            throw_error(
                (*state).context,
                if (*(*state).context).version < SCRIPTLANGUAGEVERSION_ES5 {
                    JS_E_REGEXP_SYNTAX
                } else {
                    JS_E_UNEXPECTED_QUANTIFIER
                },
                [0 as WCHAR].as_ptr(),
            );
            return FALSE;
        }
        _ => {
            // asFlat:
            (*state).result = NewRENode(state, REOP_FLAT);
            if (*state).result.is_null() {
                return FALSE;
            }
            (*(*(*state).result).u.flat).chr = c;
            (*(*(*state).result).u.flat).length = 1;
            (*(*state).result).kid = (*state).cp.sub(1) as *mut c_void;
            (*state).progLength += 3;
        }
    }
    return ParseQuantifier(state);
}

// ---- ExecuteREBytecode (dll/win32/jscript/regexp.c:2533) ----
pub const REG_STICKY: WORD = 0x08; // regexp.h:39 `#define REG_STICKY 0x08 /* only match starting at lastIndex */`
macro_rules! REOP_IS_SIMPLE { ($op:expr) => { (($op) <= REOP_NCLASS) }; } // regexp.c:145
macro_rules! PARENS_AT { ($x:expr, $k:expr) => { (&raw mut (*($x)).parens as *mut RECapture).add(($k) as usize) }; } // match_state_t's flexible parens[]
macro_rules! GOTO_BAD { () => {{ TRACE!("\n"); return core::ptr::null_mut(); }}; } // regexp.c `bad:`

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReLbl {
    Case,
    DoAlt,
    QuantCommon,
    RepeatDone,
    MinimalQuantCommon,
}

unsafe fn ExecuteREBytecode(gData: *mut REGlobalData, mut x: *mut match_state_t) -> *mut match_state_t {
    let mut result: *mut match_state_t = core::ptr::null_mut();
    let mut backTrackData: *mut REBackTrackData;
    let mut nextpc: *mut jsbytecode;
    let mut testpc: *mut jsbytecode;
    let mut nextop: REOp;
    let mut cap: *mut RECapture;
    let mut curState: *mut REProgState;
    let mut startcp: *const WCHAR;
    let mut parenIndex: size_t = core::mem::zeroed();
    let mut k: size_t = core::mem::zeroed();
    let mut parenSoFar: size_t = 0;
    let mut matchCh1: WCHAR;
    let mut matchCh2: WCHAR;
    let mut charSet: *mut RECharSet;
    let mut anchor: BOOL;
    let mut pc: *mut jsbytecode = (*(*gData).regexp).program.as_mut_ptr();
    let mut op: REOp = {
        let v = *pc;
        pc = pc.add(1);
        v as REOp
    };

    // The C macros, expanded in place. `BYTE_NEXT` is `*pc++`.
    macro_rules! BYTE_NEXT {
        () => {{
            let v = *pc;
            pc = pc.add(1);
            v
        }};
    }
    macro_rules! PUSH_STATE_STACK {
        () => {
            (*gData).stateStackTop += 1;
            if (*gData).stateStackTop == (*gData).stateStackLimit && ReallocStateStack(gData) == 0 {
                return core::ptr::null_mut();
            }
        };
    }
    macro_rules! PREPARE_REPEAT {
        () => {{
            (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
            (*curState).continue_op = REOP_MINIMALREPEAT as jsbytecode;
            (*curState).continue_pc = pc;
            pc = pc.add(ARG_LEN);
            k = (*curState).parenSoFar;
            while k < parenSoFar {
                (*PARENS_AT!(x, k)).index = -1;
                k += 1;
            }
            PUSH_STATE_STACK!();
            op = BYTE_NEXT!() as REOp;
            assert!(op < REOP_LIMIT);
        }};
    }

    // If the first node is a simple match, step the index into the string until that match is made,
    // or fail if it can't be found at all.
    if REOP_IS_SIMPLE!(op) && ((*(*gData).regexp).flags & REG_STICKY) == 0 {
        anchor = FALSE;
        while (*x).cp <= (*gData).cpend {
            nextpc = pc; // reset back to start each time
            result = SimpleMatch(gData, x, op, &raw mut nextpc, TRUE);
            if !result.is_null() {
                anchor = TRUE;
                x = result;
                pc = nextpc; // accept skip to next opcode
                op = BYTE_NEXT!() as REOp;
                assert!(op < REOP_LIMIT);
                break;
            }
            (*gData).skipped += 1;
            (*x).cp = (*x).cp.add(1);
        }
        if anchor == FALSE {
            GOTO_BAD!();
        }
    }

    'outer: loop {
        let opname = (*&raw const reop_names)[op as usize];
        TRACE!(
            "\n%06d: %*s%s\n",
            pc.offset_from((*(*gData).regexp).program.as_ptr()) as c_int,
            (*gData).stateStackTop as c_int * 2,
            b"\0".as_ptr() as *const c_char,
            opname
        );

        if REOP_IS_SIMPLE!(op) {
            result = SimpleMatch(gData, x, op, &raw mut pc, TRUE);
        } else {
            curState = (*gData).stateStack.add((*gData).stateStackTop);
            let mut lbl: ReLbl = ReLbl::Case;
            // `switch (op)` with `goto` labels as re-entry points; `break 'sw` is the C `break_switch`.
            'sw: loop {
                match lbl {
                    ReLbl::Case => match op {
                        REOP_END => {
                            TRACE!("\n");
                            return x; // goto good
                        }
                        REOP_ALTPREREQ2 => {
                            nextpc = pc.add(GET_ARG!(pc) as usize); // start of next op
                            pc = pc.add(ARG_LEN);
                            matchCh2 = GET_ARG!(pc);
                            pc = pc.add(ARG_LEN);
                            k = GET_ARG!(pc) as size_t;
                            pc = pc.add(ARG_LEN);

                            if (*x).cp != (*gData).cpend {
                                if *(*x).cp == matchCh2 {
                                    lbl = ReLbl::DoAlt;
                                    continue 'sw;
                                }

                                charSet = (*(*gData).regexp).classList.add(k);
                                if (*charSet).converted == 0 && ProcessCharSet(gData, charSet) == 0 {
                                    GOTO_BAD!();
                                }
                                matchCh1 = *(*x).cp;
                                k = (matchCh1 >> 3) as size_t;
                                let bit_set = (*(*charSet).u.bits.add(k) as UINT) & (1 << (matchCh1 & 0x7));
                                let no_match = (*charSet).length == 0
                                    || (matchCh1 as usize) > ((*charSet).length as usize)
                                    || bit_set == 0;
                                if (no_match as i32) ^ ((*charSet).sense as i32) != 0 {
                                    lbl = ReLbl::DoAlt;
                                    continue 'sw;
                                }
                            }
                            result = core::ptr::null_mut();
                            break 'sw;
                        }
                        REOP_ALTPREREQ => {
                            nextpc = pc.add(GET_ARG!(pc) as usize); // start of next op
                            pc = pc.add(ARG_LEN);
                            matchCh1 = GET_ARG!(pc);
                            pc = pc.add(ARG_LEN);
                            matchCh2 = GET_ARG!(pc);
                            pc = pc.add(ARG_LEN);
                            if (*x).cp == (*gData).cpend || (*(*x).cp != matchCh1 && *(*x).cp != matchCh2) {
                                result = core::ptr::null_mut();
                                break 'sw;
                            }
                            // else fall through...
                            lbl = ReLbl::DoAlt;
                            continue 'sw;
                        }
                        REOP_ALT => {
                            lbl = ReLbl::DoAlt;
                            continue 'sw;
                        }
                        REOP_JUMP => {
                            // If we have not gotten a result here, it is because of an empty match.
                            if result.is_null() {
                                result = x;
                            }
                            (*gData).stateStackTop -= 1;
                            pc = pc.add(GET_ARG!(pc) as usize);
                            op = BYTE_NEXT!() as REOp;
                            continue 'outer;
                        }
                        REOP_ENDALT => {
                            // If we have not gotten a result here, it is because of an empty match.
                            if result.is_null() {
                                result = x;
                            }
                            (*gData).stateStackTop -= 1;
                            op = BYTE_NEXT!() as REOp;
                            continue 'outer;
                        }
                        REOP_LPAREN => {
                            pc = ReadCompactIndex(pc, &raw mut parenIndex);
                            TRACE!("[ %Iu ]\n", parenIndex as size_t);
                            assert!(parenIndex < (*(*gData).regexp).parenCount as size_t);
                            if parenIndex + 1 > parenSoFar {
                                parenSoFar = parenIndex + 1;
                            }
                            (*PARENS_AT!(x, parenIndex)).index = (*x).cp.offset_from((*gData).cpbegin);
                            (*PARENS_AT!(x, parenIndex)).length = 0;
                            op = BYTE_NEXT!() as REOp;
                            continue 'outer;
                        }
                        REOP_RPAREN => {
                            let delta: isize;

                            pc = ReadCompactIndex(pc, &raw mut parenIndex);
                            assert!(parenIndex < (*(*gData).regexp).parenCount as size_t);
                            cap = PARENS_AT!(x, parenIndex);
                            delta = (*x).cp.offset_from((*gData).cpbegin.offset((*cap).index));
                            (*cap).length = if delta < 0 { 0 } else { delta as size_t };
                            op = BYTE_NEXT!() as REOp;

                            if result.is_null() {
                                result = x;
                            }
                            continue 'outer;
                        }
                        REOP_ASSERT => {
                            nextpc = pc.add(GET_ARG!(pc) as usize); // start of term after ASSERT
                            pc = pc.add(ARG_LEN); // start of ASSERT child
                            op = BYTE_NEXT!() as REOp;
                            testpc = pc;
                            if REOP_IS_SIMPLE!(op) && SimpleMatch(gData, x, op, &raw mut testpc, FALSE).is_null() {
                                result = core::ptr::null_mut();
                                break 'sw;
                            }
                            (*(*curState).u.assertion).top = (*gData).backTrackSP.cast::<u8>().offset_from((*gData).backTrackStack.cast::<u8>()) as size_t;
                            (*(*curState).u.assertion).sz = (*gData).cursz;
                            (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                            (*curState).parenSoFar = parenSoFar;
                            PUSH_STATE_STACK!();
                            if PushBackTrackState(gData, REOP_ASSERTTEST, nextpc, x, (*x).cp, 0, 0).is_null() {
                                GOTO_BAD!();
                            }
                            continue 'outer;
                        }
                        REOP_ASSERT_NOT => {
                            nextpc = pc.add(GET_ARG!(pc) as usize);
                            pc = pc.add(ARG_LEN);
                            op = BYTE_NEXT!() as REOp;
                            testpc = pc;
                            // Note - fail to fail!
                            if REOP_IS_SIMPLE!(op)
                                && !SimpleMatch(gData, x, op, &raw mut testpc, FALSE).is_null()
                                && (*testpc as REOp) == REOP_ASSERTNOTTEST
                            {
                                result = core::ptr::null_mut();
                                break 'sw;
                            }
                            (*(*curState).u.assertion).top = (*gData).backTrackSP.cast::<u8>().offset_from((*gData).backTrackStack.cast::<u8>()) as size_t;
                            (*(*curState).u.assertion).sz = (*gData).cursz;
                            (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                            (*curState).parenSoFar = parenSoFar;
                            PUSH_STATE_STACK!();
                            if PushBackTrackState(gData, REOP_ASSERTNOTTEST, nextpc, x, (*x).cp, 0, 0).is_null() {
                                GOTO_BAD!();
                            }
                            continue 'outer;
                        }
                        REOP_ASSERTTEST => {
                            (*gData).stateStackTop -= 1;
                            curState = curState.sub(1);
                            (*x).cp = (*gData).cpbegin.offset((*curState).index);
                            (*gData).backTrackSP = (*gData).backTrackStack.cast::<u8>().add((*(*curState).u.assertion).top).cast();
                            (*gData).cursz = (*(*curState).u.assertion).sz;
                            if !result.is_null() {
                                result = x;
                            }
                        }
                        REOP_ASSERTNOTTEST => {
                            (*gData).stateStackTop -= 1;
                            curState = curState.sub(1);
                            (*x).cp = (*gData).cpbegin.offset((*curState).index);
                            (*gData).backTrackSP = (*gData).backTrackStack.cast::<u8>().add((*(*curState).u.assertion).top).cast();
                            (*gData).cursz = (*(*curState).u.assertion).sz;
                            result = if result.is_null() { x } else { core::ptr::null_mut() };
                        }
                        REOP_STAR => {
                            (*(*curState).u.quantifier).min = 0;
                            (*(*curState).u.quantifier).max = UINT::MAX; // (UINT)-1
                            lbl = ReLbl::QuantCommon;
                            continue 'sw;
                        }
                        REOP_PLUS => {
                            (*(*curState).u.quantifier).min = 1;
                            (*(*curState).u.quantifier).max = UINT::MAX;
                            lbl = ReLbl::QuantCommon;
                            continue 'sw;
                        }
                        REOP_OPT => {
                            (*(*curState).u.quantifier).min = 0;
                            (*(*curState).u.quantifier).max = 1;
                            lbl = ReLbl::QuantCommon;
                            continue 'sw;
                        }
                        REOP_QUANT => {
                            pc = ReadCompactIndex(pc, &raw mut k);
                            (*(*curState).u.quantifier).min = k as UINT;
                            pc = ReadCompactIndex(pc, &raw mut k);
                            // max is k - 1 to use one byte for (UINT)-1 sentinel.
                            (*(*curState).u.quantifier).max = k.wrapping_sub(1) as UINT;
                            assert!((*(*curState).u.quantifier).min <= (*(*curState).u.quantifier).max);
                            lbl = ReLbl::QuantCommon;
                            continue 'sw;
                        }
                        REOP_ENDCHILD => {
                            // marks the end of a quantifier child
                            pc = (*curState.sub(1)).continue_pc;
                            op = (*curState.sub(1)).continue_op as REOp;
                            if result.is_null() {
                                result = x;
                            }
                            continue 'outer;
                        }
                        REOP_REPEAT => {
                            curState = curState.sub(1);
                            loop {
                                (*gData).stateStackTop -= 1;
                                if result.is_null() {
                                    // Failed, see if we have enough children.
                                    if (*(*curState).u.quantifier).min == 0 {
                                        lbl = ReLbl::RepeatDone;
                                        continue 'sw;
                                    }
                                    break 'sw;
                                }
                                if (*(*curState).u.quantifier).min == 0
                                    && (*x).cp == (*gData).cpbegin.offset((*curState).index)
                                {
                                    // matched an empty string, that'll get us nowhere
                                    result = core::ptr::null_mut();
                                    break 'sw;
                                }
                                if (*(*curState).u.quantifier).min != 0 {
                                    (*(*curState).u.quantifier).min -= 1;
                                }
                                if (*(*curState).u.quantifier).max != UINT::MAX {
                                    (*(*curState).u.quantifier).max -= 1;
                                }
                                if (*(*curState).u.quantifier).max == 0 {
                                    lbl = ReLbl::RepeatDone;
                                    continue 'sw;
                                }
                                nextpc = pc.add(ARG_LEN);
                                nextop = *nextpc as REOp;
                                startcp = (*x).cp;
                                if REOP_IS_SIMPLE!(nextop) {
                                    nextpc = nextpc.add(1);
                                    if SimpleMatch(gData, x, nextop, &raw mut nextpc, TRUE).is_null() {
                                        if (*(*curState).u.quantifier).min == 0 {
                                            lbl = ReLbl::RepeatDone;
                                            continue 'sw;
                                        }
                                        result = core::ptr::null_mut();
                                        break 'sw;
                                    }
                                    result = x;
                                }
                                (*curState).index = startcp.offset_from((*gData).cpbegin);
                                PUSH_STATE_STACK!();
                                if (*(*curState).u.quantifier).min == 0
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
                                    GOTO_BAD!();
                                }
                                if *nextpc as REOp != REOP_ENDCHILD {
                                    break;
                                }
                            }
                            pc = nextpc;
                            op = BYTE_NEXT!() as REOp;
                            parenSoFar = (*curState).parenSoFar;
                            continue 'outer;
                        }
                        REOP_MINIMALSTAR => {
                            (*(*curState).u.quantifier).min = 0;
                            (*(*curState).u.quantifier).max = UINT::MAX;
                            lbl = ReLbl::MinimalQuantCommon;
                            continue 'sw;
                        }
                        REOP_MINIMALPLUS => {
                            (*(*curState).u.quantifier).min = 1;
                            (*(*curState).u.quantifier).max = UINT::MAX;
                            lbl = ReLbl::MinimalQuantCommon;
                            continue 'sw;
                        }
                        REOP_MINIMALOPT => {
                            (*(*curState).u.quantifier).min = 0;
                            (*(*curState).u.quantifier).max = 1;
                            lbl = ReLbl::MinimalQuantCommon;
                            continue 'sw;
                        }
                        REOP_MINIMALQUANT => {
                            pc = ReadCompactIndex(pc, &raw mut k);
                            (*(*curState).u.quantifier).min = k as UINT;
                            pc = ReadCompactIndex(pc, &raw mut k);
                            // See REOP_QUANT comments about k - 1.
                            (*(*curState).u.quantifier).max = k.wrapping_sub(1) as UINT;
                            assert!((*(*curState).u.quantifier).min <= (*(*curState).u.quantifier).max);
                            lbl = ReLbl::MinimalQuantCommon;
                            continue 'sw;
                        }
                        REOP_MINIMALREPEAT => {
                            (*gData).stateStackTop -= 1;
                            curState = curState.sub(1);

                            TRACE!(
                                "{%d,%d}\n",
                                (*(*curState).u.quantifier).min as c_int,
                                (*(*curState).u.quantifier).max as c_int
                            );

                            if result.is_null() {
                                TRACE!(" -\n");
                                // Non-greedy failure - try to consume another child.
                                if (*(*curState).u.quantifier).max == UINT::MAX || (*(*curState).u.quantifier).max > 0 {
                                    PREPARE_REPEAT!();
                                    continue 'outer;
                                }
                                // Don't need to adjust pc since we're going to pop.
                                break 'sw;
                            }
                            if (*(*curState).u.quantifier).min == 0
                                && (*x).cp == (*gData).cpbegin.offset((*curState).index)
                            {
                                // Matched an empty string, that'll get us nowhere.
                                result = core::ptr::null_mut();
                                break 'sw;
                            }
                            if (*(*curState).u.quantifier).min != 0 {
                                (*(*curState).u.quantifier).min -= 1;
                            }
                            if (*(*curState).u.quantifier).max != UINT::MAX {
                                (*(*curState).u.quantifier).max -= 1;
                            }
                            if (*(*curState).u.quantifier).min != 0 {
                                PREPARE_REPEAT!();
                                continue 'outer;
                            }
                            (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                            (*curState).parenSoFar = parenSoFar;
                            PUSH_STATE_STACK!();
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
                                GOTO_BAD!();
                            }
                            (*gData).stateStackTop -= 1;
                            pc = pc.add(GET_ARG!(pc) as usize);
                            op = BYTE_NEXT!() as REOp;
                            assert!(op < REOP_LIMIT);
                            continue 'outer;
                        }
                        _ => {
                            assert!(false);
                            result = core::ptr::null_mut();
                        }
                    },
                    ReLbl::DoAlt => {
                        // doAlt: the body of REOP_ALT, entered from ALTPREREQ / ALTPREREQ2 as well.
                        nextpc = pc.add(GET_ARG!(pc) as usize); // start of next alternate
                        pc = pc.add(ARG_LEN); // start of this alternate
                        (*curState).parenSoFar = parenSoFar;
                        PUSH_STATE_STACK!();
                        op = BYTE_NEXT!() as REOp;
                        startcp = (*x).cp;
                        if REOP_IS_SIMPLE!(op) {
                            if SimpleMatch(gData, x, op, &raw mut pc, TRUE).is_null() {
                                op = *nextpc as REOp;
                                nextpc = nextpc.add(1);
                                pc = nextpc;
                                continue 'outer;
                            }
                            result = x;
                            op = BYTE_NEXT!() as REOp;
                        }
                        nextop = *nextpc as REOp;
                        nextpc = nextpc.add(1);
                        if PushBackTrackState(gData, nextop, nextpc, x, startcp, 0, 0).is_null() {
                            GOTO_BAD!();
                        }
                        continue 'outer;
                    }
                    ReLbl::QuantCommon => {
                        if (*(*curState).u.quantifier).max == 0 {
                            pc = pc.add(GET_ARG!(pc) as usize);
                            op = BYTE_NEXT!() as REOp;
                            result = x;
                            continue 'outer;
                        }
                        // Step over <next>
                        nextpc = pc.add(ARG_LEN);
                        op = *nextpc as REOp;
                        nextpc = nextpc.add(1);
                        startcp = (*x).cp;
                        if REOP_IS_SIMPLE!(op) {
                            if SimpleMatch(gData, x, op, &raw mut nextpc, TRUE).is_null() {
                                result = if (*(*curState).u.quantifier).min == 0 { x } else { core::ptr::null_mut() };
                                pc = pc.add(GET_ARG!(pc) as usize);
                                break 'sw;
                            }
                            op = *nextpc as REOp;
                            nextpc = nextpc.add(1);
                            result = x;
                        }
                        (*curState).index = startcp.offset_from((*gData).cpbegin);
                        (*curState).continue_op = REOP_REPEAT as jsbytecode;
                        (*curState).continue_pc = pc;
                        (*curState).parenSoFar = parenSoFar;
                        PUSH_STATE_STACK!();
                        if (*(*curState).u.quantifier).min == 0
                            && PushBackTrackState(gData, REOP_REPEAT, pc, x, startcp, 0, 0).is_null()
                        {
                            GOTO_BAD!();
                        }
                        pc = nextpc;
                        continue 'outer;
                    }
                    ReLbl::RepeatDone => {
                        // repeatDone:
                        result = x;
                        pc = pc.add(GET_ARG!(pc) as usize);
                        break 'sw;
                    }
                    ReLbl::MinimalQuantCommon => {
                        // minimalquantcommon:
                        (*curState).index = (*x).cp.offset_from((*gData).cpbegin);
                        (*curState).parenSoFar = parenSoFar;
                        PUSH_STATE_STACK!();
                        if (*(*curState).u.quantifier).min != 0 {
                            (*curState).continue_op = REOP_MINIMALREPEAT as jsbytecode;
                            (*curState).continue_pc = pc;
                            // step over <next>
                            pc = pc.add(OFFSET_LEN);
                            op = BYTE_NEXT!() as REOp;
                        } else {
                            if PushBackTrackState(gData, REOP_MINIMALREPEAT, pc, x, (*x).cp, 0, 0).is_null() {
                                GOTO_BAD!();
                            }
                            (*gData).stateStackTop -= 1;
                            pc = pc.add(GET_ARG!(pc) as usize);
                            op = BYTE_NEXT!() as REOp;
                        }
                        continue 'outer;
                    }
                }
                break 'sw;
            }
        }

        // break_switch: If the match failed and there's a backtrack option, take it. Otherwise this is a
        // complete and utter failure.
        if result.is_null() {
            if (*gData).cursz == 0 {
                return core::ptr::null_mut();
            }

            // Potentially detect explosive regex here.
            (*gData).backTrackCount += 1;
            if (*gData).backTrackLimit != 0 && (*gData).backTrackCount >= (*gData).backTrackLimit {
                JS_ReportErrorNumber!((*gData).cx.cast(), js_GetErrorMessage, core::ptr::null_mut(), JSMSG_REGEXP_TOO_COMPLEX);
                (*gData).ok = FALSE;
                return core::ptr::null_mut();
            }

            backTrackData = (*gData).backTrackSP;
            (*gData).cursz = (*backTrackData).sz;
            (*gData).backTrackSP = (backTrackData as *mut u8).sub((*backTrackData).sz) as *mut REBackTrackData;
            (*x).cp = (*backTrackData).cp;
            pc = (*backTrackData).backtrack_pc;
            op = (*backTrackData).backtrack_op as REOp;
            assert!(op < REOP_LIMIT);
            (*gData).stateStackTop = (*backTrackData).saveStateStackTop;
            assert!((*gData).stateStackTop != 0);

            memcpy(
                (*gData).stateStack as *mut c_void,
                backTrackData.add(1) as *const c_void,
                core::mem::size_of::<REProgState>() * (*backTrackData).saveStateStackTop,
            );
            curState = (*gData).stateStack.add((*gData).stateStackTop - 1);

            if (*backTrackData).parenCount != 0 {
                memcpy(
                    PARENS_AT!(x, (*backTrackData).parenIndex) as *mut c_void,
                    (backTrackData.add(1) as *mut u8)
                        .add(core::mem::size_of::<REProgState>() * (*backTrackData).saveStateStackTop)
                        as *const c_void,
                    core::mem::size_of::<RECapture>() * (*backTrackData).parenCount,
                );
                parenSoFar = (*backTrackData).parenIndex + (*backTrackData).parenCount;
            } else {
                k = (*curState).parenSoFar;
                while k < parenSoFar {
                    (*PARENS_AT!(x, k)).index = -1;
                    k += 1;
                }
                parenSoFar = (*curState).parenSoFar;
            }

            TRACE!(
                "\tBT_Pop: %Id,%Id\n",
                (*backTrackData).parenIndex as size_t,
                (*backTrackData).parenCount as size_t
            );
            continue 'outer;
        }
        x = result;

        // Continue with the expression.
        op = BYTE_NEXT!() as REOp;
        assert!(op < REOP_LIMIT);
    }
}
