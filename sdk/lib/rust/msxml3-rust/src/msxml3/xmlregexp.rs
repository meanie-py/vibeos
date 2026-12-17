use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const MAX_PUSH: i32 = 10000000;

pub const XML_REGEXP_OK: i32 = 0;
pub const XML_REGEXP_NOT_FOUND: i32 = -1;
pub const XML_REGEXP_INTERNAL_ERROR: i32 = -4;
pub const XML_REGEXP_OUT_OF_MEMORY: i32 = -5;
pub const XML_REGEXP_INTERNAL_LIMIT: i32 = -6;

pub const XML_REGEXP_STRING: i32 = 1;

pub const XML_REGEXP_QUANT_EPSILON: i32 = 1;
pub const XML_REGEXP_QUANT_ONCE: i32 = 2;
pub const XML_REGEXP_QUANT_OPT: i32 = 3;
pub const XML_REGEXP_QUANT_MULT: i32 = 4;
pub const XML_REGEXP_QUANT_PLUS: i32 = 5;
pub const XML_REGEXP_QUANT_ONCEONLY: i32 = 6;
pub const XML_REGEXP_QUANT_ALL: i32 = 7;
pub const XML_REGEXP_QUANT_RANGE: i32 = 8;

pub const XML_REGEXP_START_STATE: i32 = 1;
pub const XML_REGEXP_FINAL_STATE: i32 = 2;
pub const XML_REGEXP_TRANS_STATE: i32 = 3;
pub const XML_REGEXP_SINK_STATE: i32 = 4;
pub const XML_REGEXP_UNREACH_STATE: i32 = 5;

pub const XML_REGEXP_MARK_NORMAL: i32 = 0;
pub const XML_REGEXP_MARK_START: i32 = 1;
pub const XML_REGEXP_MARK_VISITED: i32 = 2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_atom {
    pub no: i32,
    pub type_: i32,
    pub quant: i32,
    pub min: i32,
    pub max: i32,

    pub valuep: *mut core::ffi::c_void,
    pub valuep2: *mut core::ffi::c_void,
    pub neg: i32,
    pub codepoint: i32,
    pub start: *mut xmlregex_state,
    pub start0: *mut xmlregex_state,
    pub stop: *mut xmlregex_state,
    pub data: *mut core::ffi::c_void,
}
pub type Pxmlregex_atom = *mut xmlregex_atom;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_counter {
    pub min: i32,
    pub max: i32,
}
pub type Pxmlregex_counter = *mut xmlregex_counter;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_trans {
    pub atom: *mut xmlregex_atom,
    pub to: i32,
    pub counter: i32,
    pub count: i32,
    pub nd: i32,
}
pub type Pxmlregex_trans = *mut xmlregex_trans;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_state {
    pub type_: i32,
    pub mark: i32,
    pub markd: i32,
    pub reached: i32,
    pub no: i32,

    pub trans: xmlregex_state_trans,

    /* States pointing to this state */
    pub to: xmlregex_state_to,
}
pub type Pxmlregex_state = *mut xmlregex_state;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_state_trans {
    pub count: usize,
    pub capacity: usize,
    pub items: *mut xmlregex_trans,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_state_to {
    pub count: usize,
    pub capacity: usize,
    pub values: *mut i32,
}

pub const AM_AUTOMATA_RNG: i32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_parser_context {
    pub string: *mut WCHAR,
    pub cur: *mut WCHAR,

    pub error: i32,
    pub neg: i32,

    pub start: *mut xmlregex_state,
    pub end: *mut xmlregex_state,
    pub state: *mut xmlregex_state,

    pub atom: *mut xmlregex_atom,

    pub atoms: xmlregex_parser_context_atoms,

    pub states: xmlregex_parser_context_states,

    pub maxCounters: i32,
    pub nbCounters: i32,
    pub counters: *mut xmlregex_counter,

    pub determinist: i32,
    pub negs: i32,
    pub flags: i32,

    pub depth: i32,
}
pub type Pxmlregex_parser_context = *mut xmlregex_parser_context;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_parser_context_atoms {
    pub count: usize,
    pub capacity: usize,
    pub values: *mut *mut xmlregex_atom,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_parser_context_states {
    pub count: usize,
    pub capacity: usize,
    pub values: *mut *mut xmlregex_state,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex {
    pub string: *mut WCHAR,
    pub nbStates: i32,
    pub states: *mut *mut xmlregex_state,
    pub nbAtoms: i32,
    pub atoms: *mut *mut xmlregex_atom,
    pub nbCounters: i32,
    pub counters: *mut xmlregex_counter,
    pub determinist: i32,
    pub flags: i32,
    /*
     * That's the compact form for determinists automatas
     */
    pub nbstates: i32,
    pub compact: *mut i32,
    pub transdata: *mut *mut core::ffi::c_void,
    pub nbstrings: i32,
    pub stringMap: *mut *mut WCHAR,
}
pub type Pxmlregex = *mut xmlregex;

#[repr(C)]
pub struct xmlregex_exec_rollback {
    pub state: *mut xmlregex_state, /* the current state */
    pub index: i32,                  /* the index in the input stack */
    pub nextbranch: i32,             /* the next transition to explore in that state */
    pub counts: *mut i32,            /* save the automata state if it has some */
}
pub type Pxmlregex_exec_rollback = *mut xmlregex_exec_rollback;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_input_token {
    pub value: *mut WCHAR,
    pub data: *mut core::ffi::c_void,
}
pub type Pxmlregex_input_token = *mut xmlregex_input_token;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_exec_context {
    pub status: i32,      /* execution status != 0 indicate an error */
    pub determinist: i32, /* did we find an indeterministic behaviour */
    pub comp: *mut xmlregex, /* the compiled regexp */
    pub callback: xmlregex_exec_callbacks,
    pub data: *mut core::ffi::c_void,

    pub state: *mut xmlregex_state, /* the current state */
    pub transno: i32,               /* the current transition on that state */
    pub transcount: i32,            /* the number of chars in char counted transitions */

    /* A stack of rollback states */
    pub rollbacks: xmlregex_exec_context_rollbacks,

    /* The state of the automata if any */
    pub counts: *mut i32,

    /* The input stack */
    pub index: i32,
    pub input_stack: xmlregex_exec_context_input_stack,

    /* Error handling */
    pub errStateNo: i32,                /* the error state number */
    pub errState: *mut xmlregex_state,  /* the error state */
    pub errString: *mut WCHAR,          /* the string raising the error */
    pub errCounts: *mut i32,            /* counters at the error state */
    pub nbPush: i32,
}
pub type Pxmlregex_exec_context = *mut xmlregex_exec_context;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_exec_context_rollbacks {
    pub count: usize,
    pub capacity: usize,
    pub items: *mut xmlregex_exec_rollback,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xmlregex_exec_context_input_stack {
    pub count: usize,
    pub capacity: usize,
    pub tokens: *mut xmlregex_input_token,
}

pub const REGEXP_ALL_COUNTER: i32 = 0x123456;

pub const REGEXP_ALL_LAX_COUNTER: i32 = 0x123457;

unsafe extern "C" fn xmlregex_parser_context_set_error(ctxt: *mut xmlregex_parser_context, error: i32) {
    if (*ctxt).error == XML_REGEXP_OK {
        (*ctxt).error = error;
    }
}

unsafe extern "C" fn xmlregex_malloc(ctxt: *mut xmlregex_parser_context, size: size_t) -> *mut core::ffi::c_void {
    let mut ret: *mut core::ffi::c_void;
    ret = malloc(size);
    if ret.is_null() {
        xmlregex_parser_context_set_error(ctxt, XML_REGEXP_OUT_OF_MEMORY);
    }
    return ret;
}
unsafe extern "C" fn xmlregex_calloc(
    ctxt: *mut xmlregex_parser_context,
    count: usize,
    size: usize,
) -> *mut core::ffi::c_void {
    let mut ret: *mut core::ffi::c_void = core::ptr::null_mut();

    if {
        ret = calloc((count) as _, (size) as _);
        ret.is_null()
    } {
        xmlregex_parser_context_set_error(ctxt, XML_REGEXP_OUT_OF_MEMORY);
    }

    ret
}

unsafe extern "C" fn xmlregex_calloc2(
    ctxt: *mut xmlregex_parser_context,
    dim1: size_t,
    dim2: size_t,
    size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = core::ptr::null_mut::<::core::ffi::c_void>();

    /* Overflow */
    if dim2 == 0 as size_t
        || size == 0 as size_t
        || (dim1 > (!(0 as size_t)).wrapping_div(dim2).wrapping_div(size))
    {
        return core::ptr::null_mut();
    }

    ret = calloc((dim1) as _, (dim2.wrapping_mul(size)) as _);
    if ret.is_null() {
        xmlregex_parser_context_set_error(ctxt, XML_REGEXP_OUT_OF_MEMORY as ::core::ffi::c_int);
    }

    return ret;
}

unsafe extern "C" fn xmlregex_array_reserve(
    ctxt: *mut xmlregex_parser_context,
    elements: *mut *mut ::core::ffi::c_void,
    capacity: *mut size_t,
    count: size_t,
    size: size_t,
) -> bool {
    let ret: bool = array_reserve(elements, capacity, count, size);

    if !ret {
        xmlregex_parser_context_set_error(ctxt, XML_REGEXP_OUT_OF_MEMORY);
    }

    return ret;
}

unsafe extern "C" fn xmlRegEpxFromParse(ctxt: *mut xmlregex_parser_context) -> *mut xmlregex {
    let mut current_block: u64;
    let mut ret: *mut xmlregex = ::core::ptr::null_mut::<xmlregex>();
    ret = xmlregex_calloc(
        ctxt,
        1 as size_t,
        ::core::mem::size_of::<xmlregex>() as size_t,
    ) as *mut xmlregex;
    if ret.is_null() {
        return ::core::ptr::null_mut::<xmlregex>();
    }
    (*ret).string = (*ctxt).string;
    (*ret).nbStates = (*ctxt).states.count as ::core::ffi::c_int;
    (*ret).states = (*ctxt).states.values;
    (*ret).nbAtoms = (*ctxt).atoms.count as ::core::ffi::c_int;
    (*ret).atoms = (*ctxt).atoms.values;
    (*ret).nbCounters = (*ctxt).nbCounters;
    (*ret).counters = (*ctxt).counters;
    (*ret).determinist = (*ctxt).determinist;
    (*ret).flags = (*ctxt).flags;
    if (*ret).determinist == -(1 as ::core::ffi::c_int)
        && xmlregex_is_determinist(ret) < 0 as ::core::ffi::c_int
    {
        (*ctxt).error = XML_REGEXP_OUT_OF_MEMORY as ::core::ffi::c_int;
        free((ret).cast());
        return ::core::ptr::null_mut::<xmlregex>();
    }
    if (*ret).determinist != 0
        && (*ret).nbCounters == 0 as ::core::ffi::c_int
        && (*ctxt).negs == 0 as ::core::ffi::c_int
        && !(*ret).atoms.is_null()
        && !(*(*ret).atoms.offset(0 as isize)).is_null()
        && (**(*ret).atoms.offset(0 as isize)).type_ as ::core::ffi::c_uint
            == XML_REGEXP_STRING as ::core::ffi::c_uint
    {
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut nbstates: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut nbatoms: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut stateRemap: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut stringRemap: *mut ::core::ffi::c_int =
            ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut transitions: *mut ::core::ffi::c_int =
            ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut transdata: *mut *mut ::core::ffi::c_void =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        let mut stringMap: *mut *mut WCHAR = ::core::ptr::null_mut::<*mut WCHAR>();
        let mut value: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        stateRemap = xmlregex_malloc(
            ctxt,
            ((*ret).nbStates as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        ) as *mut ::core::ffi::c_int;
        if stateRemap.is_null() {
            free((ret).cast());
            return ::core::ptr::null_mut::<xmlregex>();
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*ret).nbStates {
            if !(*(*ret).states.offset(i as isize)).is_null() {
                *stateRemap.offset(i as isize) = nbstates;
                nbstates += 1;
            } else {
                *stateRemap.offset(i as isize) = -(1 as ::core::ffi::c_int);
            }
            i += 1;
        }
        stringMap = xmlregex_malloc(
            ctxt,
            ((*ret).nbAtoms as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
        ) as *mut *mut WCHAR;
        if stringMap.is_null() {
            free((stateRemap).cast());
            free((ret).cast());
            return ::core::ptr::null_mut::<xmlregex>();
        }
        stringRemap = xmlregex_malloc(
            ctxt,
            ((*ret).nbAtoms as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        ) as *mut ::core::ffi::c_int;
        if stringRemap.is_null() {
            free((stringMap).cast());
            free((stateRemap).cast());
            free((ret).cast());
            return ::core::ptr::null_mut::<xmlregex>();
        }
        i = 0 as ::core::ffi::c_int;
        while i < (*ret).nbAtoms {
            if (**(*ret).atoms.offset(i as isize)).type_ as ::core::ffi::c_uint
                == XML_REGEXP_STRING as ::core::ffi::c_uint
                && (**(*ret).atoms.offset(i as isize)).quant as ::core::ffi::c_uint
                    == XML_REGEXP_QUANT_ONCE as ::core::ffi::c_uint
            {
                value = (**(*ret).atoms.offset(i as isize)).valuep as *mut WCHAR;
                j = 0 as ::core::ffi::c_int;
                while j < nbatoms {
                    if wcscmp(*stringMap.offset(j as isize), value) == 0 {
                        *stringRemap.offset(i as isize) = j;
                        break;
                    } else {
                        j += 1;
                    }
                }
                if j >= nbatoms {
                    *stringRemap.offset(i as isize) = nbatoms;
                    let ref mut fresh21 = *stringMap.offset(nbatoms as isize);
                    *fresh21 = wcsdup(value) as *mut WCHAR;
                    if (*stringMap.offset(nbatoms as isize)).is_null() {
                        i = 0 as ::core::ffi::c_int;
                        while i < nbatoms {
                            free(*stringMap.offset(i as isize) as *mut ::core::ffi::c_void);
                            i += 1;
                        }
                        free(stringRemap as *mut ::core::ffi::c_void);
                        free(stringMap as *mut ::core::ffi::c_void);
                        free(stateRemap as *mut ::core::ffi::c_void);
                        free(ret as *mut ::core::ffi::c_void);
                        return ::core::ptr::null_mut::<xmlregex>();
                    }
                    nbatoms += 1;
                }
            } else {
                free(stateRemap as *mut ::core::ffi::c_void);
                free(stringRemap as *mut ::core::ffi::c_void);
                i = 0 as ::core::ffi::c_int;
                while i < nbatoms {
                    free(*stringMap.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
                free(stringMap as *mut ::core::ffi::c_void);
                free(ret as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<xmlregex>();
            }
            i += 1;
        }
        transitions = xmlregex_calloc2(
            ctxt,
            (nbstates + 1 as ::core::ffi::c_int) as size_t,
            (nbatoms + 1 as ::core::ffi::c_int) as size_t,
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        ) as *mut ::core::ffi::c_int;
        if transitions.is_null() {
            free(stateRemap as *mut ::core::ffi::c_void);
            free(stringRemap as *mut ::core::ffi::c_void);
            i = 0 as ::core::ffi::c_int;
            while i < nbatoms {
                free(*stringMap.offset(i as isize) as *mut ::core::ffi::c_void);
                i += 1;
            }
            free(stringMap as *mut ::core::ffi::c_void);
            free(ret as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<xmlregex>();
        }
        transdata = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        i = 0 as ::core::ffi::c_int;
        's_333: loop {
            if !(i < (*ret).nbStates) {
                current_block = 8723848109087415604;
                break;
            }
            let mut stateno: ::core::ffi::c_int = 0;
            let mut atomno: ::core::ffi::c_int = 0;
            let mut targetno: ::core::ffi::c_int = 0;
            let mut prev: ::core::ffi::c_int = 0;
            let mut state: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
            let mut trans: *mut xmlregex_trans = ::core::ptr::null_mut::<xmlregex_trans>();
            stateno = *stateRemap.offset(i as isize);
            if !(stateno == -(1 as ::core::ffi::c_int)) {
                state = *(*ret).states.offset(i as isize);
                *transitions.offset((stateno * (nbatoms + 1 as ::core::ffi::c_int)) as isize) =
                    (*state).type_ as ::core::ffi::c_int;
                j = 0 as ::core::ffi::c_int;
                while (j as size_t) < (*state).trans.count {
                    trans = (*state).trans.items.offset(j as isize) as *mut xmlregex_trans;
                    if !((*trans).to < 0 as ::core::ffi::c_int || (*trans).atom.is_null()) {
                        atomno = *stringRemap.offset((*(*trans).atom).no as isize);
                        if !(*(*trans).atom).data.is_null() && transdata.is_null() {
                            transdata = xmlregex_calloc2(
                                ctxt,
                                nbstates as size_t,
                                nbatoms as size_t,
                                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                            ) as *mut *mut ::core::ffi::c_void;
                            if transdata.is_null() {
                                break;
                            }
                        }
                        targetno = *stateRemap.offset((*trans).to as isize);
                        prev = *transitions.offset(
                            (stateno * (nbatoms + 1 as ::core::ffi::c_int)
                                + atomno
                                + 1 as ::core::ffi::c_int) as isize,
                        );
                        if prev != 0 as ::core::ffi::c_int {
                            if prev != targetno + 1 as ::core::ffi::c_int {
                                (*ret).determinist = 0 as ::core::ffi::c_int;
                                free(transdata as *mut ::core::ffi::c_void);
                                free(transitions as *mut ::core::ffi::c_void);
                                free(stateRemap as *mut ::core::ffi::c_void);
                                free(stringRemap as *mut ::core::ffi::c_void);
                                i = 0 as ::core::ffi::c_int;
                                while i < nbatoms {
                                    free(*stringMap.offset(i as isize) as *mut ::core::ffi::c_void);
                                    i += 1;
                                }
                                free(stringMap as *mut ::core::ffi::c_void);
                                current_block = 6901476530715452034;
                                break 's_333;
                            }
                        } else {
                            *transitions.offset(
                                (stateno * (nbatoms + 1 as ::core::ffi::c_int)
                                    + atomno
                                    + 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = targetno + 1 as ::core::ffi::c_int;
                            if !transdata.is_null() {
                                let ref mut fresh22 =
                                    *transdata.offset((stateno * nbatoms + atomno) as isize);
                                *fresh22 = (*(*trans).atom).data;
                            }
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        match current_block {
            6901476530715452034 => {}
            _ => {
                (*ret).determinist = 1 as ::core::ffi::c_int;
                i = 0 as ::core::ffi::c_int;
                while i < (*ret).nbStates {
                    xmlregex_free_state(*(*ret).states.offset(i as isize));
                    i += 1;
                }
                free((*ret).states as *mut ::core::ffi::c_void);
                (*ret).states = ::core::ptr::null_mut::<*mut xmlregex_state>();
                (*ret).nbStates = 0 as ::core::ffi::c_int;
                i = 0 as ::core::ffi::c_int;
                while i < (*ret).nbAtoms {
                    xmlregex_free_atom(*(*ret).atoms.offset(i as isize));
                    i += 1;
                }
                free((*ret).atoms as *mut ::core::ffi::c_void);
                (*ret).atoms = ::core::ptr::null_mut::<*mut xmlregex_atom>();
                (*ret).nbAtoms = 0 as ::core::ffi::c_int;
                (*ret).compact = transitions;
                (*ret).transdata = transdata;
                (*ret).stringMap = stringMap;
                (*ret).nbstrings = nbatoms;
                (*ret).nbstates = nbstates;
                free(stateRemap as *mut ::core::ffi::c_void);
                free(stringRemap as *mut ::core::ffi::c_void);
            }
        }
    }
    (*ctxt).string = ::core::ptr::null_mut::<WCHAR>();
    memset(
        &raw mut (*ctxt).states as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlregex_parser_context_states>() as size_t,
    );
    memset(
        &raw mut (*ctxt).atoms as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlregex_parser_context_atoms>() as size_t,
    );
    (*ctxt).nbCounters = 0 as ::core::ffi::c_int;
    (*ctxt).counters = ::core::ptr::null_mut::<xmlregex_counter>();
    return ret;
}
unsafe extern "C" fn xmlregex_new_atom(
    ctxt: *mut xmlregex_parser_context,
    type_: regex_atom_type,
) -> *mut xmlregex_atom {
    let mut ret: *mut xmlregex_atom = core::ptr::null_mut::<xmlregex_atom>();

    ret = xmlregex_calloc(
        ctxt,
        1,
        core::mem::size_of::<xmlregex_atom>(),
    ) as *mut xmlregex_atom;
    if ret.is_null() {
        return core::ptr::null_mut::<xmlregex_atom>();
    }

    (*ret).type_ = (type_) as i32;
    (*ret).quant = XML_REGEXP_QUANT_ONCE;
    return ret;
}

unsafe extern "C" fn xmlregex_free_atom(atom: *mut xmlregex_atom) {
    if atom.is_null() {
        return;
    }
    if (*atom).type_ as ::core::ffi::c_uint
        == XML_REGEXP_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        free((*atom).valuep);
    }
    if (*atom).type_ as ::core::ffi::c_uint
        == XML_REGEXP_STRING as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        free((*atom).valuep2);
    }
    free(atom as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn xmlRegNewState(ctxt: *mut xmlregex_parser_context) -> *mut xmlregex_state {
    let mut ret: *mut xmlregex_state = core::ptr::null_mut();

    ret = xmlregex_calloc(ctxt, 1, core::mem::size_of::<xmlregex_state>()) as *mut xmlregex_state;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    (*ret).type_ = XML_REGEXP_TRANS_STATE;
    (*ret).mark = XML_REGEXP_MARK_NORMAL;
    return ret;
}

unsafe extern "C" fn xmlregex_free_state(state: *mut xmlregex_state) {
    if state.is_null() {
        return;
    }
    free((*state).trans.items as *mut ::core::ffi::c_void);
    free((*state).to.values as *mut ::core::ffi::c_void);
    free(state as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn xmlregex_free_parser_context(ctxt: *mut xmlregex_parser_context) {
    let mut i: ::core::ffi::c_int;

    if ctxt.is_null() {
        return;
    }

    free((*ctxt).string as *mut ::core::ffi::c_void);
    i = 0;
    while (i as size_t) < (*ctxt).states.count {
        xmlregex_free_state(*(*ctxt).states.values.offset(i as isize));
        i += 1;
    }
    free((*ctxt).states.values as *mut ::core::ffi::c_void);
    i = 0;
    while (i as size_t) < (*ctxt).atoms.count {
        xmlregex_free_atom(*(*ctxt).atoms.values.offset(i as isize));
        i += 1;
    }
    free((*ctxt).atoms.values as *mut ::core::ffi::c_void);
    free((*ctxt).counters as *mut ::core::ffi::c_void);
    free(ctxt as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn xmlregex_push_atom(
    ctxt: *mut xmlregex_parser_context,
    atom: *mut xmlregex_atom,
) -> i32 {
    if atom.is_null() {
        xmlregex_parser_context_set_error(ctxt, (XML_REGEXP_COMPILE_ERROR) as i32);
        return -1;
    }

    if !xmlregex_array_reserve(
        ctxt,
        core::ptr::addr_of_mut!((*ctxt).atoms.values) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*ctxt).atoms.capacity),
        (*ctxt).atoms.count + 1,
        core::mem::size_of::<*mut xmlregex_atom>(),
    ) {
        return -1;
    }

    (*atom).no = (*ctxt).atoms.count as i32;
    let idx = (*ctxt).atoms.count;
    (*ctxt).atoms.count += 1;
    *(*ctxt).atoms.values.add(idx) = atom;

    0
}
unsafe extern "C" fn xmlRegStateAddTransTo(ctxt: *mut xmlregex_parser_context, target: *mut xmlregex_state, from: i32) {
    if !xmlregex_array_reserve(
        ctxt,
        &raw mut (*target).to.values as *mut *mut core::ffi::c_void,
        &raw mut (*target).to.capacity,
        (*target).to.count + 1,
        core::mem::size_of::<i32>(),
    ) {
        return;
    }

    *(*target).to.values.add((*target).to.count) = from;
    (*target).to.count += 1;
}

unsafe extern "C" fn xmlRegStateAddTrans(ctxt: *mut xmlregex_parser_context, state: *mut xmlregex_state, atom: *mut xmlregex_atom, target: *mut xmlregex_state, counter: ::core::ffi::c_int, count: ::core::ffi::c_int) {
    let mut nrtrans: ::core::ffi::c_int;

    if state.is_null() || target.is_null() {
        return xmlregex_parser_context_set_error(ctxt, (XML_REGEXP_COMPILE_ERROR) as i32);
    }

    nrtrans = (*state).trans.count.wrapping_sub(1 as size_t) as ::core::ffi::c_int;
    while (*state).trans.count != 0 && nrtrans >= 0 {
        let trans: *mut xmlregex_trans = (*state).trans.items.offset(nrtrans as isize);
        if (*trans).atom == atom
            && (*trans).to == (*target).no
            && (*trans).counter == counter
            && (*trans).count == count
        {
            return;
        }
        nrtrans -= 1;
    }

    if !xmlregex_array_reserve(
        ctxt,
        &raw mut (*state).trans.items as *mut *mut ::core::ffi::c_void,
        &raw mut (*state).trans.capacity,
        (*state).trans.count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<xmlregex_trans>() as size_t,
    ) {
        return;
    }

    (*(*state).trans.items.offset((*state).trans.count as isize)).atom = atom;
    (*(*state).trans.items.offset((*state).trans.count as isize)).to = (*target).no;
    (*(*state).trans.items.offset((*state).trans.count as isize)).counter = counter;
    (*(*state).trans.items.offset((*state).trans.count as isize)).count = count;
    (*(*state).trans.items.offset((*state).trans.count as isize)).nd = 0;
    (*state).trans.count = (*state).trans.count.wrapping_add(1);
    xmlRegStateAddTransTo(ctxt, target, (*state).no);
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_parser_push_state(ctxt: *mut xmlregex_parser_context) -> *mut xmlregex_state {
    let mut state: *mut xmlregex_state;

    if !xmlregex_array_reserve(
        ctxt,
        &raw mut (*ctxt).states.values as *mut *mut ::core::ffi::c_void,
        &raw mut (*ctxt).states.capacity,
        (*ctxt).states.count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<*mut xmlregex_state>() as size_t,
    ) {
        return ::core::ptr::null_mut::<xmlregex_state>();
    }

    state = xmlRegNewState(ctxt);
    if state.is_null() {
        return ::core::ptr::null_mut::<xmlregex_state>();
    }

    (*state).no = (*ctxt).states.count as ::core::ffi::c_int;
    let idx = (*ctxt).states.count;
    (*ctxt).states.count = (*ctxt).states.count.wrapping_add(1);
    *(*ctxt).states.values.add(idx) = state;

    return state;
}

unsafe extern "C" fn xmlFAGenerateEpsilonTransition(
    ctxt: *mut xmlregex_parser_context,
    from: *mut xmlregex_state,
    mut to: *mut xmlregex_state,
) -> core::ffi::c_int {
    if to.is_null() {
        to = xmlregex_parser_push_state(ctxt);
        if to.is_null() {
            return -1;
        }
        (*ctxt).state = to;
    }
    xmlRegStateAddTrans(
        ctxt,
        from,
        core::ptr::null_mut::<xmlregex_atom>(),
        to,
        -1,
        -1,
    );
    0
}

unsafe extern "C" fn xmlFAGenerateTransitions(
    ctxt: *mut xmlregex_parser_context,
    from: *mut xmlregex_state,
    mut to: *mut xmlregex_state,
    atom: *mut xmlregex_atom,
) -> ::core::ffi::c_int {
    let mut end: *mut xmlregex_state;
    let mut state: *mut xmlregex_state;
    let mut nullable: ::core::ffi::c_int = 0;

    if atom.is_null() {
        return -1;
    }

    if to.is_null() {
        to = xmlregex_parser_push_state(ctxt);
        if to.is_null() {
            return -1;
        }
    }

    if ((*atom).min == 0)
        && ((*atom).max == 0)
        && ((*atom).quant == XML_REGEXP_QUANT_RANGE)
    {
        /* We can discard the atom and generate an epsilon transition instead */
        xmlFAGenerateEpsilonTransition(ctxt, from, to);
        (*ctxt).state = to;
        xmlregex_free_atom(atom);

        return 0;
    }

    end = to;
    if ((*atom).quant == XML_REGEXP_QUANT_MULT) || ((*atom).quant == XML_REGEXP_QUANT_PLUS) {
        /*
         * Do not pollute the target state by adding transitions from
         * it as it is likely to be the shared target of multiple branches.
         * So isolate with an epsilon transition.
         */
        state = xmlregex_parser_push_state(ctxt);
        if state.is_null() {
            return -1;
        }
        xmlFAGenerateEpsilonTransition(ctxt, state, to);
        to = state;
    }

    if ((*atom).quant == XML_REGEXP_QUANT_RANGE)
        && ((*atom).min == 0)
        && ((*atom).max > 0)
    {
        nullable = 1;
        (*atom).min = 1;
        if (*atom).max == 1 {
            (*atom).quant = XML_REGEXP_QUANT_OPT;
        }
    }
    xmlRegStateAddTrans(ctxt, from, atom, to, -1, -1);
    (*ctxt).state = end;
    match (*atom).quant {
        XML_REGEXP_QUANT_OPT => {
            (*atom).quant = XML_REGEXP_QUANT_ONCE;
            xmlFAGenerateEpsilonTransition(ctxt, from, to);
        }
        XML_REGEXP_QUANT_MULT => {
            (*atom).quant = XML_REGEXP_QUANT_ONCE;
            xmlFAGenerateEpsilonTransition(ctxt, from, to);
            xmlRegStateAddTrans(ctxt, to, atom, to, -1, -1);
        }
        XML_REGEXP_QUANT_PLUS => {
            (*atom).quant = XML_REGEXP_QUANT_ONCE;
            xmlRegStateAddTrans(ctxt, to, atom, to, -1, -1);
        }
        XML_REGEXP_QUANT_RANGE => {
            if nullable != 0 {
                xmlFAGenerateEpsilonTransition(ctxt, from, to);
            }
        }
        _ => {}
    }

    xmlregex_push_atom(ctxt, atom)
}

unsafe extern "C" fn xmlFAReduceEpsilonTransitions(
    ctxt: *mut xmlregex_parser_context,
    fromnr: ::core::ffi::c_int,
    tonr: ::core::ffi::c_int,
    counter: ::core::ffi::c_int,
) {
    let mut from: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
    let mut to: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
    let mut transnr: ::core::ffi::c_int = 0;

    from = *(*ctxt).states.values.offset(fromnr as isize);
    if from.is_null() {
        return;
    }

    to = *(*ctxt).states.values.offset(tonr as isize);
    if to.is_null() {
        return;
    }

    if (*to).mark as ::core::ffi::c_uint
        == XML_REGEXP_MARK_START as ::core::ffi::c_uint
        || (*to).mark as ::core::ffi::c_uint
            == XML_REGEXP_MARK_VISITED as ::core::ffi::c_uint
    {
        return;
    }

    (*to).mark = XML_REGEXP_MARK_VISITED;
    if (*to).type_ as ::core::ffi::c_uint
        == XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint
    {
        (*from).type_ = XML_REGEXP_FINAL_STATE;
    }

    transnr = 0;
    while (transnr as size_t) < (*to).trans.count {
        let mut t1: *mut xmlregex_trans =
            (*to).trans.items.offset(transnr as isize) as *mut xmlregex_trans;
        let mut tcounter: ::core::ffi::c_int = 0;

        if !((*t1).to < 0 as ::core::ffi::c_int) {
            tcounter = if (*t1).counter >= 0 as ::core::ffi::c_int {
                (*t1).counter
            } else {
                counter
            };

            if !(*t1).atom.is_null() {
                xmlRegStateAddTrans(
                    ctxt,
                    from,
                    (*t1).atom,
                    *(*ctxt).states.values.offset((*t1).to as isize),
                    tcounter,
                    -(1 as ::core::ffi::c_int),
                );
            } else if (*t1).to != fromnr {
                if (*t1).count >= 0 as ::core::ffi::c_int {
                    xmlRegStateAddTrans(
                        ctxt,
                        from,
                        ::core::ptr::null_mut::<xmlregex_atom>(),
                        *(*ctxt).states.values.offset((*t1).to as isize),
                        -(1 as ::core::ffi::c_int),
                        (*t1).count,
                    );
                } else {
                    xmlFAReduceEpsilonTransitions(ctxt, fromnr, (*t1).to, tcounter);
                }
            }
        }
        transnr += 1;
    }
}

unsafe extern "C" fn xmlFAFinishReduceEpsilonTransitions(
    ctxt: *mut xmlregex_parser_context,
    tonr: ::core::ffi::c_int,
) {
    let mut to: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
    let mut transnr: ::core::ffi::c_int = 0;
    to = *(*ctxt).states.values.offset(tonr as isize);
    if to.is_null() {
        return;
    }
    if (*to).mark as ::core::ffi::c_uint == XML_REGEXP_MARK_START as ::core::ffi::c_uint
        || (*to).mark as ::core::ffi::c_uint == XML_REGEXP_MARK_NORMAL as ::core::ffi::c_uint
    {
        return;
    }
    (*to).mark = XML_REGEXP_MARK_NORMAL;
    transnr = 0 as ::core::ffi::c_int;
    while (transnr as size_t) < (*to).trans.count {
        let t1: *mut xmlregex_trans = (*to).trans.items.offset(transnr as isize);
        if ((*t1).to >= 0 as ::core::ffi::c_int) && (*t1).atom.is_null() {
            xmlFAFinishReduceEpsilonTransitions(ctxt, (*t1).to);
        }
        transnr += 1;
    }
}

unsafe extern "C" fn xmlFAEliminateSimpleEpsilonTransitions(ctxt: *mut xmlregex_parser_context) {
    let mut statenr: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut newto: ::core::ffi::c_int = 0;
    let mut state: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
    let mut tmp: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();

    statenr = 0 as ::core::ffi::c_int;
    while (statenr as size_t) < (*ctxt).states.count {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if state.is_null() {
            statenr += 1;
            continue;
        }
        if (*state).trans.count != 1 as size_t {
            statenr += 1;
            continue;
        }
        if (*state).type_ as ::core::ffi::c_uint
            == XML_REGEXP_UNREACH_STATE as ::core::ffi::c_uint
            || (*state).type_ as ::core::ffi::c_uint
                == XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint
        {
            statenr += 1;
            continue;
        }
        /* Is the only transition out a basic transition */
        if (*(*state).trans.items.offset(0 as isize)).atom.is_null()
            && (*(*state).trans.items.offset(0 as isize)).to
                >= 0 as ::core::ffi::c_int
            && (*(*state).trans.items.offset(0 as isize)).to != statenr
            && (*(*state).trans.items.offset(0 as isize)).counter
                < 0 as ::core::ffi::c_int
            && (*(*state).trans.items.offset(0 as isize)).count
                < 0 as ::core::ffi::c_int
        {
            newto = (*(*state).trans.items.offset(0 as isize)).to;

            if (*state).type_ as ::core::ffi::c_uint
                != XML_REGEXP_START_STATE as ::core::ffi::c_uint
            {
                i = 0 as ::core::ffi::c_int;
                while (i as size_t) < (*state).to.count {
                    tmp = *(*ctxt)
                        .states
                        .values
                        .offset(*(*state).to.values.offset(i as isize) as isize);
                    j = 0 as ::core::ffi::c_int;
                    while (j as size_t) < (*tmp).trans.count {
                        if (*(*tmp).trans.items.offset(j as isize)).to == statenr {
                            (*(*tmp).trans.items.offset(j as isize)).to =
                                -(1 as ::core::ffi::c_int);
                            xmlRegStateAddTrans(
                                ctxt,
                                tmp,
                                (*(*tmp).trans.items.offset(j as isize)).atom,
                                *(*ctxt).states.values.offset(newto as isize),
                                (*(*tmp).trans.items.offset(j as isize)).counter,
                                (*(*tmp).trans.items.offset(j as isize)).count,
                            );
                        }
                        j += 1;
                    }
                    i += 1;
                }
                if (*state).type_ as ::core::ffi::c_uint
                    == XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint
                {
                    (**(*ctxt).states.values.offset(newto as isize)).type_ =
                        XML_REGEXP_FINAL_STATE as _;
                }
                /* eliminate the transition completely */
                (*state).trans.count = 0 as size_t;

                (*state).type_ = XML_REGEXP_UNREACH_STATE as _;
            }
        }
        statenr += 1;
    }
}

unsafe extern "C" fn xmlFAEliminateEpsilonTransitions(mut ctxt: *mut xmlregex_parser_context) {
    let mut statenr: ::core::ffi::c_int;
    let mut transnr: ::core::ffi::c_int;
    let mut state: *mut xmlregex_state;
    let mut has_epsilon: ::core::ffi::c_int;

    if (*ctxt).states.values.is_null() {
        return;
    }

    xmlFAEliminateSimpleEpsilonTransitions(ctxt);
    statenr = 0;
    while (statenr as size_t) < (*ctxt).states.count {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if !state.is_null() && ((*state).type_ as ::core::ffi::c_uint == XML_REGEXP_UNREACH_STATE as ::core::ffi::c_uint) {
            xmlregex_free_state(state);
            let ref mut fresh = *(*ctxt).states.values.offset(statenr as isize);
            *fresh = ::core::ptr::null_mut::<xmlregex_state>();
        }
        statenr += 1;
    }

    has_epsilon = 0;

    statenr = (*ctxt).states.count.wrapping_sub(1 as size_t) as ::core::ffi::c_int;
    while statenr >= 0 {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if state.is_null() {
            statenr -= 1;
            continue;
        }
        if (*state).trans.count == 0 as size_t
            && ((*state).type_ as ::core::ffi::c_uint != XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint)
        {
            (*state).type_ = XML_REGEXP_SINK_STATE;
        }

        transnr = 0;
        while (transnr as size_t) < (*state).trans.count {
            if (*(*state).trans.items.offset(transnr as isize)).atom.is_null()
                && (*(*state).trans.items.offset(transnr as isize)).to >= 0
            {
                if (*(*state).trans.items.offset(transnr as isize)).to == statenr {
                    (*(*state).trans.items.offset(transnr as isize)).to = -1;
                } else if (*(*state).trans.items.offset(transnr as isize)).count < 0 {
                    let newto: ::core::ffi::c_int = (*(*state).trans.items.offset(transnr as isize)).to;
                    has_epsilon = 1;
                    (*(*state).trans.items.offset(transnr as isize)).to = -2;
                    (*state).mark = XML_REGEXP_MARK_START;
                    xmlFAReduceEpsilonTransitions(
                        ctxt,
                        statenr,
                        newto,
                        (*(*state).trans.items.offset(transnr as isize)).counter,
                    );
                    xmlFAFinishReduceEpsilonTransitions(ctxt, newto);
                    (*state).mark = XML_REGEXP_MARK_NORMAL;
                }
            }
            transnr += 1;
        }
        statenr -= 1;
    }

    if has_epsilon != 0 {
        statenr = 0;
        while (statenr as size_t) < (*ctxt).states.count {
            state = *(*ctxt).states.values.offset(statenr as isize);
            if !state.is_null() {
                transnr = 0;
                while (transnr as size_t) < (*state).trans.count {
                    let trans: *mut xmlregex_trans = (*state).trans.items.offset(transnr as isize);
                    if (*trans).atom.is_null()
                        && (*trans).count < 0
                        && (*trans).to >= 0
                    {
                        (*trans).to = -1;
                    }
                    transnr += 1;
                }
            }
            statenr += 1;
        }
    }

    statenr = 0;
    while (statenr as size_t) < (*ctxt).states.count {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if !state.is_null() {
            (*state).reached = XML_REGEXP_MARK_NORMAL;
        }
        statenr += 1;
    }
    state = *(*ctxt).states.values.offset(0 as isize);
    if !state.is_null() {
        (*state).reached = XML_REGEXP_MARK_START;
    }

    while !state.is_null() {
        let mut target: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
        (*state).reached = XML_REGEXP_MARK_VISITED;

        transnr = 0;
        while (transnr as size_t) < (*state).trans.count {
            if (*(*state).trans.items.offset(transnr as isize)).to >= 0
                && ((!(*(*state).trans.items.offset(transnr as isize)).atom.is_null())
                    || (*(*state).trans.items.offset(transnr as isize)).count >= 0)
            {
                let newto: ::core::ffi::c_int = (*(*state).trans.items.offset(transnr as isize)).to;
                if !(*(*ctxt).states.values.offset(newto as isize)).is_null()
                    && (**(*ctxt).states.values.offset(newto as isize)).reached as ::core::ffi::c_uint
                        == XML_REGEXP_MARK_NORMAL as ::core::ffi::c_uint
                {
                    (**(*ctxt).states.values.offset(newto as isize)).reached = XML_REGEXP_MARK_START;
                    target = *(*ctxt).states.values.offset(newto as isize);
                }
            }
            transnr += 1;
        }

        if target.is_null() {
            statenr = 1;
            while (statenr as size_t) < (*ctxt).states.count {
                state = *(*ctxt).states.values.offset(statenr as isize);
                if !state.is_null() && (*state).reached as ::core::ffi::c_uint == XML_REGEXP_MARK_START as ::core::ffi::c_uint {
                    target = state;
                    break;
                }
                statenr += 1;
            }
        }
        state = target;
    }

    statenr = 0;
    while (statenr as size_t) < (*ctxt).states.count {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if !state.is_null() && (*state).reached as ::core::ffi::c_uint == XML_REGEXP_MARK_NORMAL as ::core::ffi::c_uint {
            xmlregex_free_state(state);
            let ref mut fresh = *(*ctxt).states.values.offset(statenr as isize);
            *fresh = ::core::ptr::null_mut::<xmlregex_state>();
        }
        statenr += 1;
    }
}

unsafe extern "C" fn xmlFACompareAtomTypes(
    type1: regex_atom_type,
    type2: regex_atom_type,
) -> i32 {
    1
}

unsafe extern "C" fn xmlFAEqualAtoms(
    atom1: *mut xmlregex_atom,
    atom2: *mut xmlregex_atom,
    deep: ::core::ffi::c_int,
) -> bool {
    let mut ret: bool = false;

    if atom1 == atom2 {
        return true;
    }
    if atom1.is_null() || atom2.is_null() {
        return false;
    }
    if (*atom1).type_ as ::core::ffi::c_uint != (*atom2).type_ as ::core::ffi::c_uint {
        return false;
    }

    match ((*atom1).type_ as ::core::ffi::c_uint) as i32 {
        XML_REGEXP_STRING => {
            if deep == 0 {
                ret = (*atom1).valuep == (*atom2).valuep;
            } else {
                ret = !(wcscmp((*atom1).valuep as *mut WCHAR, (*atom2).valuep as *mut WCHAR) != 0);
            }
        }
        _ => {}
    }

    return ret;
}

unsafe extern "C" fn xmlFACompareAtoms(
    mut atom1: *mut xmlregex_atom,
    mut atom2: *mut xmlregex_atom,
    mut deep: i32,
) -> bool {
    let mut tmp: *mut xmlregex_atom;
    let mut ret: i32 = 1;

    if atom1 == atom2 {
        return true;
    }
    if atom1.is_null() || atom2.is_null() {
        return false;
    }

    if (*atom1).type_ as u32 > (*atom2).type_ as u32 {
        tmp = atom1;
        atom1 = atom2;
        atom2 = tmp;
    }

    if (*atom1).type_ as u32 != (*atom2).type_ as u32 {
        ret = xmlFACompareAtomTypes(((*atom1).type_) as regex_atom_type, ((*atom2).type_) as regex_atom_type);
        if ret == 0 {
            return false;
        }
    }
    match ((*atom1).type_ as u32) as i32 {
        XML_REGEXP_STRING => {
            if deep == 0 {
                ret = ((*atom1).valuep != (*atom2).valuep) as i32;
            } else {
                let val1: *mut WCHAR = (*atom1).valuep as *mut WCHAR;
                let val2: *mut WCHAR = (*atom2).valuep as *mut WCHAR;
                let compound1: i32 = !wcschr(val1, '|' as u16).is_null() as i32;
                let compound2: i32 = !wcschr(val2, '|' as u16).is_null() as i32;

                if compound1 != compound2 {
                    return false;
                }

                ret = xmlRegStrEqualWildcard(val1, val2);
            }
        }
        _ => {
            // goto not_determinist
            return true;
        }
    }

    if (*atom1).neg != (*atom2).neg {
        ret = (ret == 0) as i32;
    }

    if ret == 0 {
        return false;
    }

    true
}

unsafe extern "C" fn xmlFARecurseDeterminism(
    ctxt: *mut xmlregex_parser_context,
    state: *mut xmlregex_state,
    fromnr: ::core::ffi::c_int,
    tonr: ::core::ffi::c_int,
    atom: *mut xmlregex_atom,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 1;
    let mut res: ::core::ffi::c_int;
    let mut transnr: ::core::ffi::c_int;
    let mut nbTrans: ::core::ffi::c_int;
    let mut t1: *mut xmlregex_trans;
    let mut deep: ::core::ffi::c_int = 1;

    if state.is_null() {
        return ret;
    }
    if (*state).markd as ::core::ffi::c_uint
        == XML_REGEXP_MARK_VISITED as ::core::ffi::c_uint
    {
        return ret;
    }

    if (*ctxt).flags & AM_AUTOMATA_RNG != 0 {
        deep = 0;
    }

    /* Don't recurse on transitions potentially added in the course of the elimination. */
    nbTrans = (*state).trans.count as ::core::ffi::c_int;
    transnr = 0;
    while transnr < nbTrans {
        t1 = (*state).trans.items.offset(transnr as isize);

        /* Check transitions conflicting with the one looked at */
        if ((*t1).to < 0) || ((*t1).to == fromnr) {
            transnr += 1;
            continue;
        }
        if (*t1).atom.is_null() {
            (*state).markd = XML_REGEXP_MARK_VISITED;
            res = xmlFARecurseDeterminism(
                ctxt,
                *(*ctxt).states.values.offset((*t1).to as isize),
                fromnr,
                tonr,
                atom,
            );
            if res == 0 {
                ret = 0;
            }
            transnr += 1;
            continue;
        }

        if xmlFACompareAtoms((*t1).atom, atom, deep) != false {
            /* Treat equal transitions as deterministic. */
            if ((*t1).to != tonr) || xmlFAEqualAtoms((*t1).atom, atom, deep) == false {
                ret = 0;
            }

            /* mark the transition as non-deterministic */
            (*t1).nd = 1;
        }
        transnr += 1;
    }
    ret
}

unsafe extern "C" fn xmlFAFinishRecurseDeterminism(ctxt: *mut xmlregex_parser_context, state: *mut xmlregex_state) {
    let mut transnr: i32;
    let mut nbTrans: i32;

    if state.is_null() {
        return;
    }
    if (*state).markd as u32 != XML_REGEXP_MARK_VISITED as u32 {
        return;
    }
    (*state).markd = 0 as _;

    nbTrans = (*state).trans.count as i32;
    transnr = 0 as i32;
    while transnr < nbTrans {
        let t1: *mut xmlregex_trans = (*state).trans.items.offset(transnr as isize);
        if (*t1).atom.is_null() && ((*t1).to >= 0 as i32) {
            xmlFAFinishRecurseDeterminism(ctxt, *(*ctxt).states.values.offset((*t1).to as isize));
        }
        transnr += 1;
    }
}

unsafe extern "C" fn xmlFAComputesDeterminism(mut ctxt: *mut xmlregex_parser_context) -> ::core::ffi::c_int {
    let mut statenr: ::core::ffi::c_int = 0;
    let mut transnr: ::core::ffi::c_int = 0;
    let mut state: *mut xmlregex_state = ::core::ptr::null_mut::<xmlregex_state>();
    let mut t1: *mut xmlregex_trans = ::core::ptr::null_mut::<xmlregex_trans>();
    let mut t2: *mut xmlregex_trans = ::core::ptr::null_mut::<xmlregex_trans>();
    let mut last: *mut xmlregex_trans = ::core::ptr::null_mut::<xmlregex_trans>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 1;
    let mut deep: ::core::ffi::c_int = 1;
    if (*ctxt).determinist != -1 {
        return (*ctxt).determinist;
    }
    if (*ctxt).flags & AM_AUTOMATA_RNG != 0 {
        deep = 0;
    }
    statenr = 0;
    while (statenr as size_t) < (*ctxt).states.count {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if !state.is_null() {
            if !((*state).trans.count < 2 as size_t) {
                transnr = 0;
                while (transnr as size_t) < (*state).trans.count {
                    t1 = (*state).trans.items.offset(transnr as isize) as *mut xmlregex_trans;
                    if !(*t1).atom.is_null() {
                        if !((*t1).to < 0) {
                            i = 0;
                            while i < transnr {
                                t2 = (*state).trans.items.offset(i as isize) as *mut xmlregex_trans;
                                if !((*t2).to < 0) {
                                    if !(*t2).atom.is_null() {
                                        if (*t1).to == (*t2).to {
                                            if xmlFAEqualAtoms((*t1).atom, (*t2).atom, deep) as ::core::ffi::c_int != 0
                                                && (*t1).counter == (*t2).counter
                                                && (*t1).count == (*t2).count
                                            {
                                                (*t2).to = -1;
                                            }
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    transnr += 1;
                }
            }
        }
        statenr += 1;
    }
    statenr = 0;
    while (statenr as size_t) < (*ctxt).states.count {
        state = *(*ctxt).states.values.offset(statenr as isize);
        if !state.is_null() {
            if !((*state).trans.count < 2 as size_t) {
                last = ::core::ptr::null_mut::<xmlregex_trans>();
                transnr = 0;
                while (transnr as size_t) < (*state).trans.count {
                    t1 = (*state).trans.items.offset(transnr as isize) as *mut xmlregex_trans;
                    if !(*t1).atom.is_null() {
                        if !((*t1).to < 0) {
                            i = 0;
                            while i < transnr {
                                t2 = (*state).trans.items.offset(i as isize) as *mut xmlregex_trans;
                                if !((*t2).to < 0) {
                                    if !(*t2).atom.is_null() {
                                        if xmlFACompareAtoms((*t1).atom, (*t2).atom, 1) {
                                            if (*t1).to != (*t2).to
                                                || (*t1).counter == (*t2).counter
                                                || !xmlFAEqualAtoms((*t1).atom, (*t2).atom, deep)
                                            {
                                                ret = 0;
                                            }
                                            (*t1).nd = 1;
                                            (*t2).nd = 1;
                                            last = t1;
                                        }
                                    } else {
                                        let mut res: ::core::ffi::c_int = 0;
                                        res = xmlFARecurseDeterminism(
                                            ctxt,
                                            *(*ctxt).states.values.offset((*t2).to as isize),
                                            statenr,
                                            (*t1).to,
                                            (*t1).atom,
                                        );
                                        xmlFAFinishRecurseDeterminism(
                                            ctxt,
                                            *(*ctxt).states.values.offset((*t2).to as isize),
                                        );
                                        if res == 0 {
                                            (*t1).nd = 1;
                                            last = t1;
                                            ret = 0;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    transnr += 1;
                }
                if !last.is_null() {
                    (*last).nd = 2;
                }
            }
        }
        statenr += 1;
    }
    (*ctxt).determinist = ret;
    return ret;
}

unsafe extern "C" fn xmlFARegExecSave(exec: *mut xmlregex_exec_context) {
    let mut idx: size_t;

    if (*exec).nbPush > MAX_PUSH {
        (*exec).status = XML_REGEXP_INTERNAL_LIMIT;
        return;
    }
    (*exec).nbPush += 1;

    if !(array_reserve(
        &raw mut (*exec).rollbacks.items as *mut *mut ::core::ffi::c_void,
        &raw mut (*exec).rollbacks.capacity,
        (*exec).rollbacks.count + 1,
        ::core::mem::size_of::<xmlregex_exec_rollback>() as size_t,
    ) != false)
    {
        (*exec).status = XML_REGEXP_OUT_OF_MEMORY;
        return;
    }
    idx = (*exec).rollbacks.count;

    memset(
        (*exec).rollbacks.items.offset(idx as isize) as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<xmlregex_exec_rollback>() as size_t,
    );

    (*(*exec).rollbacks.items.offset(idx as isize)).state = (*exec).state;
    (*(*exec).rollbacks.items.offset(idx as isize)).index = (*exec).index;
    (*(*exec).rollbacks.items.offset(idx as isize)).nextbranch =
        (*exec).transno + 1;
    if (*(*exec).comp).nbCounters > 0 {
        if (*(*exec).rollbacks.items.offset(idx as isize))
            .counts
            .is_null()
        {
            (*(*exec).rollbacks.items.offset(idx as isize)).counts =
                malloc(
                    ((*(*exec).comp).nbCounters as size_t)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                ) as *mut ::core::ffi::c_int;
            if (*(*exec).rollbacks.items.offset(idx as isize))
                .counts
                .is_null()
            {
                (*exec).status = XML_REGEXP_OUT_OF_MEMORY;
                return;
            }
        }
        memcpy(
            (*(*exec).rollbacks.items.offset(idx as isize)).counts as *mut ::core::ffi::c_void,
            (*exec).counts as *const ::core::ffi::c_void,
            ((*(*exec).comp).nbCounters as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
        );
    }
    (*exec).rollbacks.count = (*exec).rollbacks.count.wrapping_add(1);
}

unsafe extern "C" fn xmlFARegExecRollBack(exec: *mut xmlregex_exec_context) {
    let mut idx: size_t;

    if (*exec).status != XML_REGEXP_OK {
        return;
    }
    if (*exec).rollbacks.count == 0 {
        (*exec).status = XML_REGEXP_NOT_FOUND;
        return;
    }
    (*exec).rollbacks.count = (*exec).rollbacks.count.wrapping_sub(1);
    idx = (*exec).rollbacks.count;
    (*exec).state = (*(*exec).rollbacks.items.offset(idx as isize)).state;
    (*exec).index = (*(*exec).rollbacks.items.offset(idx as isize)).index;
    (*exec).transno = (*(*exec).rollbacks.items.offset(idx as isize)).nextbranch;
    if (*(*exec).comp).nbCounters > 0 {
        if (*(*exec).rollbacks.items.offset(idx as isize)).counts.is_null() {
            (*exec).status = XML_REGEXP_INTERNAL_ERROR;
            return;
        }

        if !(*exec).counts.is_null() {
            memcpy(
                (*exec).counts as *mut ::core::ffi::c_void,
                (*(*exec).rollbacks.items.offset(idx as isize)).counts as *const ::core::ffi::c_void,
                ((*(*exec).comp).nbCounters as size_t)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_new_exec_context(mut comp: *mut xmlregex, mut callback: xmlregex_exec_callbacks, mut data: *mut ::core::ffi::c_void) -> *mut xmlregex_exec_context {
    let mut exec: *mut xmlregex_exec_context = ::core::ptr::null_mut::<xmlregex_exec_context>();
    if comp.is_null() {
        return ::core::ptr::null_mut::<xmlregex_exec_context>();
    }
    if (*comp).compact.is_null() && (*comp).states.is_null() {
        return ::core::ptr::null_mut::<xmlregex_exec_context>();
    }
    exec = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<xmlregex_exec_context>() as size_t) as _,
    ) as *mut xmlregex_exec_context;
    if exec.is_null() {
        return ::core::ptr::null_mut::<xmlregex_exec_context>();
    }
    (*exec).determinist = 1 as ::core::ffi::c_int;
    (*exec).status = XML_REGEXP_OK as ::core::ffi::c_int;
    (*exec).comp = comp;
    if (*comp).compact.is_null() {
        (*exec).state = *(*comp).states.offset(0 as isize);
    }
    (*exec).callback = callback;
    (*exec).data = data;
    if (*comp).nbCounters > 0 as ::core::ffi::c_int {
        (*exec).counts = malloc(
            ((*comp).nbCounters as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(2 as size_t),
        ) as *mut ::core::ffi::c_int;
        if (*exec).counts.is_null() {
            free(exec as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<xmlregex_exec_context>();
        }
        memset(
            (*exec).counts as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ((*comp).nbCounters as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(2 as size_t),
        );
        (*exec).errCounts =
            (*exec).counts.offset((*comp).nbCounters as isize) as *mut ::core::ffi::c_int;
    }
    (*exec).errStateNo = -(1 as ::core::ffi::c_int);
    return exec;
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_free_exec_context(exec: *mut xmlregex_exec_context) {
    let mut i: core::ffi::c_int;

    if exec.is_null() {
        return;
    }

    if !(*exec).counts.is_null() {
        i = 0;
        while (i as usize) < (*exec).rollbacks.count {
            free((*(*exec).rollbacks.items.offset(i as isize)).counts as *mut core::ffi::c_void);
            i += 1;
        }
    }
    free((*exec).rollbacks.items as *mut core::ffi::c_void);
    free((*exec).counts as *mut core::ffi::c_void);
    i = 0;
    while (i as usize) < (*exec).input_stack.count {
        free((*(*exec).input_stack.tokens.offset(i as isize)).value as *mut core::ffi::c_void);
        i += 1;
    }
    free((*exec).input_stack.tokens as *mut core::ffi::c_void);
    free((*exec).errString as *mut core::ffi::c_void);
    free(exec as *mut core::ffi::c_void);
}

unsafe extern "C" fn xmlFARegExecSaveInputString(
    exec: *mut xmlregex_exec_context,
    value: *const WCHAR,
    data: *mut ::core::ffi::c_void,
) {
    if !(array_reserve(
        &raw mut (*exec).input_stack.tokens as *mut *mut ::core::ffi::c_void,
        &raw mut (*exec).input_stack.capacity,
        if (*exec).input_stack.count.wrapping_add(1) > 2 {
            (*exec).input_stack.count.wrapping_add(1)
        } else {
            2
        },
        ::core::mem::size_of::<xmlregex_input_token>(),
    ) != false)
    {
        return;
    }

    (*(*exec).input_stack.tokens.offset((*exec).input_stack.count as isize)).value =
        wcsdup(value as *const wchar_t) as *mut WCHAR;
    (*(*exec).input_stack.tokens.offset((*exec).input_stack.count as isize)).data = data;
    (*exec).input_stack.count = (*exec).input_stack.count.wrapping_add(1);

    (*(*exec).input_stack.tokens.offset((*exec).input_stack.count as isize)).value =
        ::core::ptr::null_mut::<WCHAR>();
    (*(*exec).input_stack.tokens.offset((*exec).input_stack.count as isize)).data =
        ::core::ptr::null_mut();
}

unsafe extern "C" fn xmlRegStrEqualWildcard(
    mut expStr: *const WCHAR,
    mut valStr: *const WCHAR,
) -> ::core::ffi::c_int {
    if expStr == valStr {
        return 1;
    }
    if expStr.is_null() {
        return 0;
    }
    if valStr.is_null() {
        return 0;
    }

    loop {
        loop {
            if *expStr != *valStr {
                if *valStr == '*' as WCHAR {
                    let mut tmp: *const WCHAR = core::ptr::null();
                    tmp = valStr;
                    valStr = expStr;
                    expStr = tmp;
                }
                if *valStr != 0 && *expStr != 0 && {
                    let fresh = expStr;
                    expStr = expStr.offset(1);
                    *fresh == '*' as WCHAR
                } {
                    loop {
                        if *valStr == '|' as WCHAR {
                            break;
                        }
                        valStr = valStr.offset(1);
                        if *valStr == 0 {
                            break;
                        }
                    }
                    break;
                } else {
                    return 0;
                }
            }
            expStr = expStr.offset(1);
            valStr = valStr.offset(1);
            // `do { .. } while (0)`: the wrapper that lowers C's `continue` to `break`.
            break;
        }
        if *valStr == 0 {
            break;
        }
    }

    (*expStr == 0) as ::core::ffi::c_int
}

unsafe extern "C" fn xmlRegCompactPushString(exec: *mut xmlregex_exec_context, comp: *mut xmlregex, value: *const WCHAR, data: *mut core::ffi::c_void) -> i32 {
    let mut state: i32 = (*exec).index;
    let mut i: i32;
    let mut target: i32;

    if comp.is_null() || (*comp).compact.is_null() || (*comp).stringMap.is_null() {
        return -1;
    }

    if value.is_null() {
        if *(*comp).compact.offset((state * ((*comp).nbstrings + 1)) as isize) == XML_REGEXP_FINAL_STATE {
            return 1;
        }
        return 0;
    }

    i = 0;
    while i < (*comp).nbstrings {
        target = *(*comp).compact.offset((state * ((*comp).nbstrings + 1) + i + 1) as isize);
        if (target > 0) && (target <= (*comp).nbstates) {
            target -= 1;
            if xmlRegStrEqualWildcard(*(*comp).stringMap.offset(i as isize), value) != 0 {
                (*exec).index = target;
                if (*exec).callback.is_some() && !(*comp).transdata.is_null() {
                    (*exec).callback.unwrap_unchecked()(
                        ((*exec).data).cast(),
                        value,
                        *(*comp).transdata.offset((state * (*comp).nbstrings + i) as isize),
                        data,
                    );
                }
                if *(*comp).compact.offset((target * ((*comp).nbstrings + 1)) as isize) == XML_REGEXP_SINK_STATE {
                    break;
                }

                if *(*comp).compact.offset((target * ((*comp).nbstrings + 1)) as isize) == XML_REGEXP_FINAL_STATE {
                    return 1;
                }
                return 0;
            }
        }
        i += 1;
    }

    free((*exec).errString as *mut core::ffi::c_void);
    (*exec).errString = wcsdup(value) as *mut WCHAR;
    (*exec).errStateNo = state;
    (*exec).status = XML_REGEXP_NOT_FOUND;
    return XML_REGEXP_NOT_FOUND;
}

unsafe extern "C" fn xmlRegExecPushStringInternal(
    exec: *mut xmlregex_exec_context,
    mut value: *const WCHAR,
    mut data: *mut ::core::ffi::c_void,
    compound: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut trans: *mut xmlregex_trans;
    let mut atom: *mut xmlregex_atom;
    let mut ret: ::core::ffi::c_int;
    let mut final_: ::core::ffi::c_int = 0;
    let mut progress: ::core::ffi::c_int = 1;

    if exec.is_null() {
        return -1;
    }

    if (*exec).comp.is_null() {
        return -1;
    }

    if (*exec).status != XML_REGEXP_OK {
        return (*exec).status;
    }

    if !(*(*exec).comp).compact.is_null() {
        return xmlRegCompactPushString(exec, (*exec).comp, value, data);
    }

    if value.is_null() {
        if (*(*exec).state).type_ as ::core::ffi::c_uint
            == XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint
        {
            return 1;
        }
        final_ = 1;
    }

    if !value.is_null() && ((*exec).input_stack.count > 0 as size_t) {
        xmlFARegExecSaveInputString(exec, value, data);
        value = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).value;
        data = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).data;
    }

    while (*exec).status == XML_REGEXP_OK
        && (!value.is_null()
            || (final_ == 1
                && (*(*exec).state).type_ as ::core::ffi::c_uint
                    != XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint))
    {
        if value.is_null() && (*exec).counts.is_null() {
            // rollback (goto target lowered below)
            if progress != 0
                && !(*exec).state.is_null()
                && (*(*exec).state).type_ as ::core::ffi::c_uint
                    != XML_REGEXP_SINK_STATE as ::core::ffi::c_uint
            {
                progress = 0;
                free(((*exec).errString).cast());
                (*exec).errString = wcsdup(value);
                (*exec).errState = (*exec).state;
                if (*(*exec).comp).nbCounters != 0 {
                    memcpy(
                        ((*exec).errCounts).cast(),
                        ((*exec).counts).cast_const().cast(),
                        ((*(*exec).comp).nbCounters as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                    );
                }
            }
            (*exec).determinist = 0;
            xmlFARegExecRollBack(exec);
            if !(*exec).input_stack.tokens.is_null()
                && (*exec).status == XML_REGEXP_OK
            {
                value = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).value;
                data = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).data;
            }
            continue;
        }

        (*exec).transcount = 0;
        // 'progress label reached via break 'scan, then progress = ... ; continue
        let mut goto_progress = false;
        let mut goto_rollback = false;
        while ((*exec).transno as size_t) < (*(*exec).state).trans.count {
            trans = (*(*exec).state).trans.items.offset((*exec).transno as isize)
                as *mut xmlregex_trans;
            if (*trans).to < 0 {
                (*exec).transno += 1;
                continue;
            }
            atom = (*trans).atom;
            ret = 0;
            if (*trans).count == REGEXP_ALL_LAX_COUNTER {
                let mut i: ::core::ffi::c_int;
                let mut count: ::core::ffi::c_int;
                let mut t: *mut xmlregex_trans;
                let mut counter: *mut xmlregex_counter;

                ret = 0;

                if value.is_null() && final_ != 0 {
                    ret = 1;
                } else if !value.is_null() {
                    i = 0;
                    while (i as size_t) < (*(*exec).state).trans.count {
                        t = (*(*exec).state).trans.items.offset(i as isize) as *mut xmlregex_trans;
                        if (*t).counter < 0 || t == trans {
                            i += 1;
                            continue;
                        }
                        counter = (*(*exec).comp).counters.offset((*t).counter as isize)
                            as *mut xmlregex_counter;
                        count = *(*exec).counts.offset((*t).counter as isize);
                        if count < (*counter).max
                            && !(*t).atom.is_null()
                            && wcscmp(value, ((*(*t).atom).valuep).cast_const().cast()) == 0
                        {
                            ret = 0;
                            break;
                        }
                        if count >= (*counter).min
                            && count < (*counter).max
                            && !(*t).atom.is_null()
                            && wcscmp(value, ((*(*t).atom).valuep).cast_const().cast()) == 0
                        {
                            ret = 1;
                            break;
                        }
                        i += 1;
                    }
                }
            } else if (*trans).count == REGEXP_ALL_COUNTER {
                let mut i: ::core::ffi::c_int;
                let mut count: ::core::ffi::c_int;
                let mut t: *mut xmlregex_trans;
                let mut counter: *mut xmlregex_counter;

                ret = 1;

                i = 0;
                while (i as size_t) < (*(*exec).state).trans.count {
                    t = (*(*exec).state).trans.items.offset(i as isize) as *mut xmlregex_trans;
                    if (*t).counter < 0 || t == trans {
                        i += 1;
                        continue;
                    }
                    counter = (*(*exec).comp).counters.offset((*t).counter as isize)
                        as *mut xmlregex_counter;
                    count = *(*exec).counts.offset((*t).counter as isize);
                    if count < (*counter).min || count > (*counter).max {
                        ret = 0;
                        break;
                    }
                    i += 1;
                }
            } else if (*trans).count >= 0 {
                let count: ::core::ffi::c_int;
                let counter: *mut xmlregex_counter;

                count = *(*exec).counts.offset((*trans).count as isize);
                counter = (*(*exec).comp).counters.offset((*trans).count as isize)
                    as *mut xmlregex_counter;
                ret = ((count >= (*counter).min) && (count <= (*counter).max)) as ::core::ffi::c_int;
            } else if atom.is_null() {
                (*exec).status = XML_REGEXP_INTERNAL_ERROR;
                break;
            } else if !value.is_null() {
                ret = xmlRegStrEqualWildcard(((*atom).valuep).cast_const().cast(), value);
                if (*atom).neg != 0 {
                    ret = (ret == 0) as ::core::ffi::c_int;
                    if compound == 0 {
                        ret = 0;
                    }
                }
                if ret == 1 && (*trans).counter >= 0 {
                    let counter: *mut xmlregex_counter;
                    let count: ::core::ffi::c_int;

                    count = *(*exec).counts.offset((*trans).counter as isize);
                    counter = (*(*exec).comp).counters.offset((*trans).counter as isize)
                        as *mut xmlregex_counter;
                    if count >= (*counter).max {
                        ret = 0;
                    }
                }

                if ret == 1
                    && (*atom).min > 0
                    && (*atom).max > 0
                {
                    let to: *mut xmlregex_state =
                        *(*(*exec).comp).states.offset((*trans).to as isize);

                    if (*(*exec).state).trans.count
                        > ((*exec).transno + 1) as size_t
                    {
                        if (*exec).input_stack.count <= 0 as size_t {
                            xmlFARegExecSaveInputString(exec, value, data);
                        }
                        xmlFARegExecSave(exec);
                    }
                    (*exec).transcount = 1;
                    loop {
                        if (*exec).transcount == (*atom).max {
                            break;
                        }
                        (*exec).index += 1;
                        value = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).value;
                        data = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).data;

                        if value.is_null() {
                            (*exec).index -= 1;
                            break;
                        }
                        if (*exec).transcount >= (*atom).min {
                            let transno = (*exec).transno;
                            let state = (*exec).state;

                            (*exec).transno = -1;
                            (*exec).state = to;
                            if (*exec).input_stack.count <= 0 as size_t {
                                xmlFARegExecSaveInputString(exec, value, data);
                            }
                            xmlFARegExecSave(exec);
                            (*exec).transno = transno;
                            (*exec).state = state;
                        }
                        ret = (wcscmp(value, ((*atom).valuep).cast_const().cast()) == 0) as ::core::ffi::c_int; // C `!wcscmp` (Rust `!` is bitwise)
                        (*exec).transcount += 1;
                        if ret != 1 {
                            break;
                        }
                    }
                    if (*exec).transcount < (*atom).min {
                        ret = 0;
                    }

                    if ret < 0 {
                        ret = 0;
                    }
                    if ret == 0 {
                        goto_rollback = true;
                        break;
                    }
                }
            }
            if ret == 1 {
                if (*exec).callback.is_some() && !atom.is_null() && !data.is_null() {
                    (*exec).callback.unwrap_unchecked()(
                        ((*exec).data).cast(),
                        ((*atom).valuep).cast_const().cast(),
                        (*atom).data,
                        data,
                    );
                }
                if (*(*exec).state).trans.count
                    > ((*exec).transno + 1) as size_t
                {
                    if (*exec).input_stack.count <= 0 as size_t {
                        xmlFARegExecSaveInputString(exec, value, data);
                    }
                    xmlFARegExecSave(exec);
                }
                if (*trans).counter >= 0 {
                    *(*exec).counts.offset((*trans).counter as isize) += 1;
                }
                if (*trans).count >= 0 && (*trans).count < REGEXP_ALL_COUNTER
                {
                    *(*exec).counts.offset((*trans).count as isize) = 0;
                }

                if !(*(*exec).comp).states.offset((*trans).to as isize).is_null()
                    && !(*(*(*exec).comp).states.offset((*trans).to as isize)).is_null()
                    && (**(*(*exec).comp).states.offset((*trans).to as isize)).type_
                        as ::core::ffi::c_uint
                        == XML_REGEXP_SINK_STATE as ::core::ffi::c_uint
                {
                    free((*exec).errString as *mut ::core::ffi::c_void);
                    (*exec).errString = wcsdup(value);
                    (*exec).errState = (*exec).state;
                    memcpy(
                        (*exec).errCounts as *mut ::core::ffi::c_void,
                        (*exec).counts as *const ::core::ffi::c_void,
                        ((*(*exec).comp).nbCounters as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                    );
                }

                (*exec).state = *(*(*exec).comp).states.offset((*trans).to as isize);
                (*exec).transno = 0;
                if !(*trans).atom.is_null() {
                    value = core::ptr::null();
                    data = core::ptr::null_mut();
                    if !(*exec).input_stack.tokens.is_null() {
                        (*exec).index += 1;
                        if ((*exec).index as size_t) < (*exec).input_stack.count {
                            value =
                                (*(*exec).input_stack.tokens.offset((*exec).index as isize)).value;
                            data =
                                (*(*exec).input_stack.tokens.offset((*exec).index as isize)).data;
                        }
                    }
                }
                goto_progress = true;
                break;
            } else if ret < 0 {
                (*exec).status = XML_REGEXP_INTERNAL_ERROR;
                break;
            }
            (*exec).transno += 1;
        }

        if goto_progress {
            progress = 1;
            continue;
        }
        if goto_rollback
            || ((*exec).transno == 0 || (*(*exec).state).trans.count == 0)
        {
            // rollback label
            if progress != 0
                && !(*exec).state.is_null()
                && (*(*exec).state).type_ as ::core::ffi::c_uint
                    != XML_REGEXP_SINK_STATE as ::core::ffi::c_uint
            {
                progress = 0;
                free((*exec).errString as *mut ::core::ffi::c_void);
                (*exec).errString = wcsdup(value);
                (*exec).errState = (*exec).state;
                if (*(*exec).comp).nbCounters != 0 {
                    memcpy(
                        (*exec).errCounts as *mut ::core::ffi::c_void,
                        (*exec).counts as *const ::core::ffi::c_void,
                        ((*(*exec).comp).nbCounters as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
                    );
                }
            }
            (*exec).determinist = 0;
            xmlFARegExecRollBack(exec);
            if !(*exec).input_stack.tokens.is_null()
                && (*exec).status == XML_REGEXP_OK
            {
                value = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).value;
                data = (*(*exec).input_stack.tokens.offset((*exec).index as isize)).data;
            }
        }
    }

    if (*exec).status == XML_REGEXP_OK {
        return ((*(*exec).state).type_ as ::core::ffi::c_uint
            == XML_REGEXP_FINAL_STATE as ::core::ffi::c_uint) as ::core::ffi::c_int;
    }

    (*exec).status
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_exec_push_string(exec: *mut xmlregex_exec_context, value: *const WCHAR, data: *mut ::core::ffi::c_void) -> ::core::ffi::c_int {
    return xmlRegExecPushStringInternal(exec, value, data, 0);
}

unsafe extern "C" fn xmlregex_new_parser_context(string: *const WCHAR) -> *mut xmlregex_parser_context {
    let mut ret: *mut xmlregex_parser_context = core::ptr::null_mut();
    ret = calloc((1 as size_t) as _, (core::mem::size_of::<xmlregex_parser_context>() as size_t) as _) as *mut xmlregex_parser_context;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    if !string.is_null() {
        (*ret).string = wcsdup(string as *const wchar_t) as *mut WCHAR;
    }
    (*ret).cur = (*ret).string;
    (*ret).determinist = -1;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_is_determinist(mut comp: *mut xmlregex) -> ::core::ffi::c_int {
    let mut ctxt: *mut xmlregex_parser_context = ::core::ptr::null_mut::<xmlregex_parser_context>();
    let mut ret: ::core::ffi::c_int = 0;
    if comp.is_null() {
        return -1;
    }
    if (*comp).determinist != -1 {
        return (*comp).determinist;
    }
    ctxt = xmlregex_new_parser_context(::core::ptr::null::<WCHAR>());
    if ctxt.is_null() {
        return -1;
    }
    (*ctxt).atoms.count = (*comp).nbAtoms as size_t;
    (*ctxt).atoms.values = (*comp).atoms;
    (*ctxt).states.count = (*comp).nbStates as size_t;
    (*ctxt).states.values = (*comp).states;
    (*ctxt).determinist = -1;
    (*ctxt).flags = (*comp).flags;
    ret = xmlFAComputesDeterminism(ctxt);
    memset(
        &raw mut (*ctxt).atoms as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlregex_parser_context_atoms>() as size_t,
    );
    memset(
        &raw mut (*ctxt).states as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<xmlregex_parser_context_states>() as size_t,
    );
    xmlregex_free_parser_context(ctxt);
    (*comp).determinist = ret;
    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn xmlregex_free(regexp: *mut xmlregex) {
    let mut i: ::core::ffi::c_int;

    if regexp.is_null() {
        return;
    }

    free((*regexp).string as *mut ::core::ffi::c_void);
    i = 0;
    while i < (*regexp).nbStates {
        xmlregex_free_state(*(*regexp).states.offset(i as isize));
        i += 1;
    }
    free((*regexp).states as *mut ::core::ffi::c_void);
    i = 0;
    while i < (*regexp).nbAtoms {
        xmlregex_free_atom(*(*regexp).atoms.offset(i as isize));
        i += 1;
    }
    free((*regexp).atoms as *mut ::core::ffi::c_void);
    free((*regexp).counters as *mut ::core::ffi::c_void);
    free((*regexp).compact as *mut ::core::ffi::c_void);
    free((*regexp).transdata as *mut ::core::ffi::c_void);
    i = 0;
    while i < (*regexp).nbstrings {
        free(*(*regexp).stringMap.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free((*regexp).stringMap as *mut ::core::ffi::c_void);
    free(regexp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_new_fa() -> *mut xmlregex_parser_context {
    let mut ctxt: *mut xmlregex_parser_context;

    ctxt = xmlregex_new_parser_context(core::ptr::null());
    if ctxt.is_null() {
        return core::ptr::null_mut();
    }

    /* initialize the parser */
    (*ctxt).state = xmlregex_parser_push_state(ctxt);
    if (*ctxt).state.is_null() {
        xmlregex_free_parser_context(ctxt);
        return core::ptr::null_mut();
    }
    (*ctxt).start = (*ctxt).state;
    (*ctxt).end = core::ptr::null_mut();

    (*(*ctxt).start).type_ = XML_REGEXP_START_STATE;
    (*ctxt).flags = 0;

    return ctxt;
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_parser_get_init_state(ctxt: *mut xmlregex_parser_context) -> *mut xmlregex_state {
    if !ctxt.is_null() {
        (*ctxt).start
    } else {
        core::ptr::null_mut()
    }
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_parser_set_final_state(ctxt: *mut xmlregex_parser_context, state: *mut xmlregex_state) -> ::core::ffi::c_int {
    if ctxt.is_null() || state.is_null() {
        return -1;
    }
    (*state).type_ = XML_REGEXP_FINAL_STATE;
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_parser_new_transition(ctxt: *mut xmlregex_parser_context, from: *mut xmlregex_state, to: *mut xmlregex_state, token: *const WCHAR, data: *mut ::core::ffi::c_void) -> *mut xmlregex_state {
    let mut atom: *mut xmlregex_atom = ::core::ptr::null_mut::<xmlregex_atom>();
    if from.is_null() || token.is_null() {
        return ::core::ptr::null_mut::<xmlregex_state>();
    }
    atom = xmlregex_new_atom(ctxt, (XML_REGEXP_STRING) as regex_atom_type);
    if atom.is_null() {
        return ::core::ptr::null_mut::<xmlregex_state>();
    }
    (*atom).data = data;
    (*atom).valuep = wcsdup(token as *const wchar_t) as *mut ::core::ffi::c_void;
    if xmlFAGenerateTransitions(ctxt, from, to, atom) < 0 {
        xmlregex_free_atom(atom);
        return ::core::ptr::null_mut::<xmlregex_state>();
    }
    return if !to.is_null() { to } else { (*ctxt).state };
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_parser_new_epsilon(ctxt: *mut xmlregex_parser_context, from: *mut xmlregex_state, to: *mut xmlregex_state) -> *mut xmlregex_state {
    if ctxt.is_null() || from.is_null() {
        return core::ptr::null_mut();
    }

    xmlFAGenerateEpsilonTransition(ctxt, from, to);
    if !to.is_null() { to } else { (*ctxt).state }
}
#[no_mangle]
pub unsafe extern "C" fn xmlregex_parser_compile(ctxt: *mut xmlregex_parser_context) -> *mut xmlregex {
    if ctxt.is_null() || (*ctxt).error != 0 {
        return core::ptr::null_mut();
    }
    xmlFAEliminateEpsilonTransitions(ctxt);
    return xmlRegEpxFromParse(ctxt);
}
