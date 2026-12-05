use crate::dbghelp::minidump::minidump_add_memory_block;
use crate::prelude::*;

// cpu_arm.c:62 / cpu_arm64.c:60-61: C macros over the frame's Reserved[] mode word. Macros, not fns,
// because the C spells `frame` as a free identifier: `$frame` is passed in (macro_rules hygiene).
macro_rules! set_curr_mode {
    ($frame:expr, $m:expr $(,)?) => {{
        (*$frame).Reserved[__CurrentModeCount as usize] &= !0x0F;
        (*$frame).Reserved[__CurrentModeCount as usize] |= (($m) as _) & 0x0F;
    }};
}
macro_rules! inc_curr_count {
    ($frame:expr $(,)?) => {
        (*$frame).Reserved[__CurrentModeCount as usize] += 0x10
    };
}
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut cpu_arm: cpu = unsafe {
    cpu {
        machine: IMAGE_FILE_MACHINE_ARMNT as DWORD,
        word_size: 4 as DWORD,
        frame_regno: (CV_ARM_R0 as ::core::ffi::c_int + 11 as ::core::ffi::c_int) as DWORD,
        get_addr: Some(
            arm_get_addr
                as unsafe extern "C" fn(HANDLE, *const CONTEXT, cpu_addr, *mut ADDRESS64) -> BOOL,
        ),
        stack_walk: Some(
            arm_stack_walk
                as unsafe extern "C" fn(*mut cpu_stack_walk, *mut STACKFRAME64, *mut ctx) -> BOOL,
        ),
        find_runtime_function: None,
        map_dwarf_register: Some(
            arm_map_dwarf_register
                as unsafe extern "C" fn(
                    ::core::ffi::c_uint,
                    *const module,
                    BOOL,
                ) -> ::core::ffi::c_uint,
        ),
        fetch_context_reg: Some(
            arm_fetch_context_reg
                as unsafe extern "C" fn(
                    *mut ctx,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_uint,
                ) -> *mut ::core::ffi::c_void,
        ),
        fetch_regname: Some(
            arm_fetch_regname
                as unsafe extern "C" fn(::core::ffi::c_uint) -> *const ::core::ffi::c_char,
        ),
        fetch_minidump_thread: Some(
            arm_fetch_minidump_thread
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *const CONTEXT,
                ) -> BOOL,
        ),
        fetch_minidump_module: Some(
            arm_fetch_minidump_module
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
    }
};

pub const stm_start: u32 = 0;
pub const stm_arm: u32 = 1;
pub const stm_done: u32 = 2;

pub const __CurrentModeCount: u32 = 0;

unsafe extern "C" fn arm_get_addr(
    hThread: HANDLE,
    ctx: *const CONTEXT,
    ca: cpu_addr,
    addr: *mut ADDRESS64,
) -> BOOL {
    (*addr).Mode = AddrModeFlat;
    (*addr).Segment = 0; /* don't need segment */
    match ca {
        #[cfg(any())] // cpu_arm.c:39 `#ifdef __arm__`: 32-bit ARM is never a build target, so this arm is dead
        cpu_addr_pc => {
            (*addr).Offset = (*ctx).Pc;
            return TRUE;
        }
        #[cfg(any())] // cpu_arm.c:39 `#ifdef __arm__`: 32-bit ARM is never a build target, so this arm is dead
        cpu_addr_stack => {
            (*addr).Offset = (*ctx).Sp;
            return TRUE;
        }
        #[cfg(any())] // cpu_arm.c:39 `#ifdef __arm__`: 32-bit ARM is never a build target, so this arm is dead
        cpu_addr_frame => {
            (*addr).Offset = (*ctx).R11;
            return TRUE;
        }
        #[cfg(any())] // cpu_arm.c:39 `#ifdef __arm__`: 32-bit ARM is never a build target, so this arm is dead
        cpu_addr_frame => {
            (*addr).Offset = (*ctx).Fp;
            return TRUE;
        }
        _ => {
            (*addr).Mode = -1i32 as ADDRESS_MODE; // C: `addr->Mode = -1` into the unsigned ADDRESS_MODE
            return FALSE;
        }
    }
}

// cpu_arm.c:70 `static BOOL fetch_next_frame`: modify context.Pc (and Sp) using DWARF unwind
// info, or a simple Lr trace. Private to this file in C, so it is private here too.
#[cfg(any())] // cpu_arm.c:39 `#ifdef __arm__`: 32-bit ARM is never a build target, so this arm is dead
unsafe extern "C" fn fetch_next_frame(
    csw: *mut cpu_stack_walk,
    pcontext: *mut ctx,
    curr_pc: DWORD_PTR,
) -> BOOL {
    let mut xframe: DWORD64 = 0;
    let context: *mut CONTEXT = &raw mut (*pcontext).ctx;
    let oldReturn: DWORD = (*context).Lr;

    if dwarf2_virtual_unwind(csw, curr_pc, pcontext, &raw mut xframe) != 0 {
        (*context).Sp = xframe as DWORD;
        (*context).Pc = oldReturn;
        return TRUE;
    }

    if (*context).Pc == (*context).Lr {
        return FALSE;
    }
    (*context).Pc = oldReturn;

    TRUE
}

// cpu_arm.c:156 `#else`: arm_stack_walk returns FALSE (this is the live definition)
unsafe extern "C" fn arm_stack_walk(csw: *mut cpu_stack_walk, frame: *mut STACKFRAME64, context: *mut ctx) -> BOOL {
    FALSE
}

#[cfg(any())] // cpu_arm.c:39 `#ifdef __arm__`: 32-bit ARM is never a build target, so this arm is dead
unsafe extern "C" fn arm_stack_walk_arm32(csw: *mut cpu_stack_walk, frame: *mut STACKFRAME64, context: *mut ctx) -> BOOL {
    let deltapc: u32 = if (((*frame).Reserved[0] >> 4)) <= 1 { 0 } else { 4 };

    /* sanity check */
    if ((*frame).Reserved[0] & 0x0F) >= 2 /* stm_done */ { return FALSE; }

    'done_err: {
        if ((*frame).Reserved[0] & 0x0F) == 0 /* stm_start */
        {
            /* Init done */
            set_curr_mode!(frame, 1 /* stm_arm */);
            (*frame).AddrReturn.Mode = (*frame).AddrStack.Mode = AddrModeFlat;
            /* don't set up AddrStack on first call. Either the caller has set it up, or
             * we will get it in the next frame
             */
            memset(core::ptr::addr_of_mut!((*frame).AddrBStore) as *mut core::ffi::c_void, 0, core::mem::size_of::<ADDRESS64>());
        }
        else
        {
            if (*context).ctx.Sp != (*frame).AddrStack.Offset { FIXME!("inconsistent Stack Pointer\n"); }
            if (*context).ctx.Pc != (*frame).AddrPC.Offset { FIXME!("inconsistent Program Counter\n"); }

            if (*frame).AddrReturn.Offset == 0 { break 'done_err; }
            if fetch_next_frame(csw, context, ((*frame).AddrPC.Offset - deltapc as u64) as usize) == 0
            {
                break 'done_err;
            }
        }

        memset(core::ptr::addr_of_mut!((*frame).Params) as *mut core::ffi::c_void, 0, core::mem::size_of::<[DWORD64; 4]>());

        /* set frame information */
        (*frame).AddrStack.Offset = (*context).ctx.Sp;
        (*frame).AddrReturn.Offset = (*context).ctx.Lr;
        (*frame).AddrFrame.Offset = (*context).ctx.R11;
        (*frame).AddrPC.Offset = (*context).ctx.Pc;

        (*frame).Far = TRUE;
        (*frame).Virtual = TRUE;
        inc_curr_count!(frame);

        return TRUE;
    }
    set_curr_mode!(frame, 2 /* stm_done */);
    return FALSE;
}

unsafe extern "C" fn arm_map_dwarf_register(
    mut regno: ::core::ffi::c_uint,
    mut module: *const module,
    mut eh_frame: BOOL,
) -> ::core::ffi::c_uint {
    if regno <= 15 as ::core::ffi::c_uint {
        return (CV_ARM_R0 as ::core::ffi::c_int as ::core::ffi::c_uint).wrapping_add(regno);
    }
    if regno == 128 as ::core::ffi::c_uint {
        return CV_ARM_CPSR as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    WINE_FIXME!("Don't know how to map register %d\n", regno);
    return CV_ARM_NOREG as ::core::ffi::c_int as ::core::ffi::c_uint;
}

unsafe extern "C" fn arm_fetch_context_reg(
    pctx: *mut ctx,
    regno: u32,
    size: *mut u32,
) -> *mut core::ffi::c_void {
    let ctx: *mut CONTEXT = core::ptr::addr_of_mut!((*pctx).ctx);

    #[cfg(any())] // cpu_arm.c:175 `#ifdef __arm__`: dead (32-bit ARM is never built)
    {
        if regno == (CV_ARM_R0 + 0) {
            *size = core::mem::size_of_val(&(*ctx).R0) as u32;
            return core::ptr::addr_of_mut!((*ctx).R0) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 1) {
            *size = core::mem::size_of_val(&(*ctx).R1) as u32;
            return core::ptr::addr_of_mut!((*ctx).R1) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 2) {
            *size = core::mem::size_of_val(&(*ctx).R2) as u32;
            return core::ptr::addr_of_mut!((*ctx).R2) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 3) {
            *size = core::mem::size_of_val(&(*ctx).R3) as u32;
            return core::ptr::addr_of_mut!((*ctx).R3) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 4) {
            *size = core::mem::size_of_val(&(*ctx).R4) as u32;
            return core::ptr::addr_of_mut!((*ctx).R4) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 5) {
            *size = core::mem::size_of_val(&(*ctx).R5) as u32;
            return core::ptr::addr_of_mut!((*ctx).R5) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 6) {
            *size = core::mem::size_of_val(&(*ctx).R6) as u32;
            return core::ptr::addr_of_mut!((*ctx).R6) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 7) {
            *size = core::mem::size_of_val(&(*ctx).R7) as u32;
            return core::ptr::addr_of_mut!((*ctx).R7) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 8) {
            *size = core::mem::size_of_val(&(*ctx).R8) as u32;
            return core::ptr::addr_of_mut!((*ctx).R8) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 9) {
            *size = core::mem::size_of_val(&(*ctx).R9) as u32;
            return core::ptr::addr_of_mut!((*ctx).R9) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 10) {
            *size = core::mem::size_of_val(&(*ctx).R10) as u32;
            return core::ptr::addr_of_mut!((*ctx).R10) as *mut core::ffi::c_void;
        }

        // __REACTOS__ branch
        if regno == (CV_ARM_R0 + 11) {
            *size = core::mem::size_of_val(&(*ctx).R11) as u32;
            return core::ptr::addr_of_mut!((*ctx).R11) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 12) {
            *size = core::mem::size_of_val(&(*ctx).R12) as u32;
            return core::ptr::addr_of_mut!((*ctx).R12) as *mut core::ffi::c_void;
        }

        // #else branch (non-ReactOS); its register values coincide with the
        // ReactOS arms above, so these are only reached when those did not match.
        if regno == (CV_ARM_R0 + 11) {
            *size = core::mem::size_of_val(&(*ctx).Fp) as u32;
            return core::ptr::addr_of_mut!((*ctx).Fp) as *mut core::ffi::c_void;
        }
        if regno == (CV_ARM_R0 + 12) {
            *size = core::mem::size_of_val(&(*ctx).Ip) as u32;
            return core::ptr::addr_of_mut!((*ctx).Ip) as *mut core::ffi::c_void;
        }

        if regno == CV_ARM_SP {
            *size = core::mem::size_of_val(&(*ctx).Sp) as u32;
            return core::ptr::addr_of_mut!((*ctx).Sp) as *mut core::ffi::c_void;
        }
        if regno == CV_ARM_LR {
            *size = core::mem::size_of_val(&(*ctx).Lr) as u32;
            return core::ptr::addr_of_mut!((*ctx).Lr) as *mut core::ffi::c_void;
        }
        if regno == CV_ARM_PC {
            *size = core::mem::size_of_val(&(*ctx).Pc) as u32;
            return core::ptr::addr_of_mut!((*ctx).Pc) as *mut core::ffi::c_void;
        }
        if regno == CV_ARM_CPSR {
            *size = core::mem::size_of_val(&(*ctx).Cpsr) as u32;
            return core::ptr::addr_of_mut!((*ctx).Cpsr) as *mut core::ffi::c_void;
        }

    }
    FIXME!("Unknown register %x\n", regno);
    return core::ptr::null_mut();
}

unsafe extern "C" fn arm_fetch_regname(regno: ::core::ffi::c_uint) -> *const ::core::ffi::c_char {
    match regno {
        _ if regno == CV_ARM_R0 + 0 => {
            return b"r0\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 1 => {
            return b"r1\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 2 => {
            return b"r2\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 3 => {
            return b"r3\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 4 => {
            return b"r4\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 5 => {
            return b"r5\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 6 => {
            return b"r6\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 7 => {
            return b"r7\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 8 => {
            return b"r8\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 9 => {
            return b"r9\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 10 => {
            return b"r10\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 11 => {
            return b"r11\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_R0 + 12 => {
            return b"r12\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_SP => {
            return b"sp\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_LR => {
            return b"lr\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_PC => {
            return b"pc\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ if regno == CV_ARM_CPSR => {
            return b"cpsr\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {}
    }
    WINE_FIXME!("Unknown register %x\n", regno);
    return ::core::ptr::null::<::core::ffi::c_char>();
}

unsafe extern "C" fn arm_fetch_minidump_thread(
    dc: *mut dump_context,
    index: ::core::ffi::c_uint,
    flags: ::core::ffi::c_uint,
    ctx: *const CONTEXT,
) -> BOOL {
    if (*ctx).ContextFlags != 0 && (flags & ThreadWriteInstructionWindow as ::core::ffi::c_uint) != 0 {
        /* FIXME: crop values across module boundaries, */
        #[cfg(any())] // cpu_arm.c:241 `#ifdef __arm__`: dead (32-bit ARM is never built)
        if false {
            let base: ULONG = if (*ctx).Pc <= 0x80 {
                0
            } else {
                (*ctx).Pc - 0x80
            };
            minidump_add_memory_block(
                dc,
                base,
                (*ctx).Pc + 0x80 - base,
                0,
            );
        }
    }

    return TRUE;
}

unsafe extern "C" fn arm_fetch_minidump_module(
    dc: *mut dump_context,
    index: c_uint,
    flags: c_uint,
) -> BOOL {
    FALSE
}
