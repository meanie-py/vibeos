use crate::prelude::*;

// cpu_arm.c:62 / cpu_arm64.c:60-61: C macros over the frame's Reserved[] mode word. Macros, not fns,
// because the C spells `frame` as a free identifier: `$frame` is passed in (macro_rules hygiene).
macro_rules! set_curr_mode {
    ($frame:expr, $m:expr $(,)?) => {{
        (*$frame).Reserved[__CurrentModeCount as usize] &= !0x0F;
        (*$frame).Reserved[__CurrentModeCount as usize] |= (($m) as DWORD64) & 0x0F;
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
pub static mut cpu_arm64: cpu = unsafe {
    cpu {
        machine: IMAGE_FILE_MACHINE_ARM64 as DWORD,
        word_size: 8 as DWORD,
        frame_regno: CV_ARM64_FP as ::core::ffi::c_int as DWORD,
        get_addr: Some(
            arm64_get_addr
                as unsafe extern "C" fn(HANDLE, *const CONTEXT, cpu_addr, *mut ADDRESS64) -> BOOL,
        ),
        stack_walk: Some(
            arm64_stack_walk
                as unsafe extern "C" fn(*mut cpu_stack_walk, *mut STACKFRAME64, *mut ctx) -> BOOL,
        ),
        find_runtime_function: None,
        map_dwarf_register: Some(
            arm64_map_dwarf_register
                as unsafe extern "C" fn(
                    ::core::ffi::c_uint,
                    *const module,
                    BOOL,
                ) -> ::core::ffi::c_uint,
        ),
        fetch_context_reg: Some(
            arm64_fetch_context_reg
                as unsafe extern "C" fn(
                    *mut ctx,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_uint,
                ) -> *mut ::core::ffi::c_void,
        ),
        fetch_regname: Some(
            arm64_fetch_regname
                as unsafe extern "C" fn(::core::ffi::c_uint) -> *const ::core::ffi::c_char,
        ),
        fetch_minidump_thread: Some(
            arm64_fetch_minidump_thread
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *const CONTEXT,
                ) -> BOOL,
        ),
        fetch_minidump_module: Some(
            arm64_fetch_minidump_module
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
    }
};

pub const stm_start: i32 = 0;
pub const stm_arm64: i32 = 1;
pub const stm_done: i32 = 2;

pub const __CurrentModeCount: usize = 0;

unsafe extern "C" fn arm64_get_addr(
    mut hThread: HANDLE,
    mut ctx: *const CONTEXT,
    mut ca: cpu_addr,
    mut addr: *mut ADDRESS64,
) -> BOOL {
    (*addr).Mode = AddrModeFlat as ADDRESS_MODE;
    (*addr).Segment = 0 as WORD; /* don't need segment */
    match ca as ::core::ffi::c_uint {
        #[cfg(target_arch = "aarch64")] // cpu_arm64.c:41 `#ifdef __aarch64__`
        0 => {
            (*addr).Offset = (*ctx).Pc;
            return TRUE;
        }
        #[cfg(target_arch = "aarch64")]
        1 => {
            (*addr).Offset = (*ctx).Sp;
            return TRUE;
        }
        #[cfg(target_arch = "aarch64")]
        2 => {
            (*addr).Offset = (*ctx).__bindgen_anon_1.__bindgen_anon_1.Fp;
            return TRUE;
        }
        _ => {
            (*addr).Mode = (0u32.wrapping_sub(1 as u32)) as ADDRESS_MODE;
            return FALSE;
        }
    };
}

#[cfg(target_arch = "aarch64")] // cpu_arm64.c:51 `#ifdef __aarch64__`
unsafe extern "C" fn fetch_next_frame(
    csw: *mut cpu_stack_walk,
    pcontext: *mut ctx,
    curr_pc: DWORD_PTR,
) -> BOOL {
    let mut xframe: DWORD64 = 0;
    let context: *mut CONTEXT = core::ptr::addr_of_mut!((*pcontext).ctx);
    let oldReturn: DWORD_PTR = (*context).__bindgen_anon_1.__bindgen_anon_1.Lr as DWORD_PTR;
    if dwarf2_virtual_unwind(csw, curr_pc, pcontext, core::ptr::addr_of_mut!(xframe)) != 0 {
        (*context).Sp = xframe;
        (*context).Pc = oldReturn as DWORD64;
        return TRUE;
    }
    if (*context).Pc == (*context).__bindgen_anon_1.__bindgen_anon_1.Lr as DWORD64 {
        return FALSE;
    }
    (*context).Pc = oldReturn as DWORD64;
    return TRUE;
}

#[cfg(not(target_arch = "aarch64"))] // cpu_arm64.c:150 `#else`: stub returns FALSE
unsafe extern "C" fn arm64_stack_walk(csw: *mut cpu_stack_walk, frame: *mut STACKFRAME64, context: *mut ctx) -> BOOL {
    FALSE
}

#[cfg(target_arch = "aarch64")] // cpu_arm64.c:51 `#ifdef __aarch64__`
unsafe extern "C" fn arm64_stack_walk(csw: *mut cpu_stack_walk, frame: *mut STACKFRAME64, context: *mut ctx) -> BOOL {
    let mut deltapc: u32 = (if ((*frame).Reserved[0] & !0x0F_u64) >> 4 <= 1 {
        0
    } else {
        4
    }) as u32;

    /* sanity check */
    if ((*frame).Reserved[0] & 0x0F) >= stm_done as DWORD64 {
        return FALSE;
    }

    if (*frame).Reserved[0] & 0x0F == stm_start as DWORD64 {
        TRACE!(
            "Enter: PC=%s Frame=%s Return=%s Stack=%s Mode=%s Count=%s\n",
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrPC)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrFrame)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrReturn)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrStack)),
            if (*frame).Reserved[0] & 0x0F == stm_start as DWORD64 {
                b"start\0".as_ptr() as *const i8
            } else {
                b"ARM64\0".as_ptr() as *const i8
            },
            wine_dbgstr_longlong((*frame).Reserved[0] >> 4)
        );
    }

    if (*frame).Reserved[0] & 0x0F == stm_start as DWORD64 {
        /* Init done */
        set_curr_mode!(frame, stm_arm64);
        (*frame).AddrStack.Mode = AddrModeFlat;
        (*frame).AddrReturn.Mode = (*frame).AddrStack.Mode;
        /* don't set up AddrStack on first call. Either the caller has set it up, or
         * we will get it in the next frame
         */
        memset(
            core::ptr::addr_of_mut!((*frame).AddrBStore) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<ADDRESS64>(),
        );
    } else {
        if (*context).ctx.Sp != (*frame).AddrStack.Offset {
            FIXME!("inconsistent Stack Pointer\n");
        }
        if (*context).ctx.Pc != (*frame).AddrPC.Offset {
            FIXME!("inconsistent Program Counter\n");
        }

        'done_err: {
            if (*frame).AddrReturn.Offset == 0 {
                break 'done_err;
            }
            if fetch_next_frame(
                csw,
                context,
                ((*frame).AddrPC.Offset as DWORD_PTR).wrapping_sub(deltapc as DWORD_PTR),
            ) == 0
            {
                break 'done_err;
            }

            memset(
                core::ptr::addr_of_mut!((*frame).Params) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<[DWORD64; 4]>(),
            );

            /* set frame information */
            (*frame).AddrStack.Offset = (*context).ctx.Sp;
            (*frame).AddrReturn.Offset = (*context).ctx.__bindgen_anon_1.__bindgen_anon_1.Lr;
            (*frame).AddrFrame.Offset = (*context).ctx.__bindgen_anon_1.__bindgen_anon_1.Fp;
            (*frame).AddrPC.Offset = (*context).ctx.Pc;

            (*frame).Far = TRUE;
            (*frame).Virtual = TRUE;
            inc_curr_count!(frame);

            TRACE!(
                "Leave: PC=%s Frame=%s Return=%s Stack=%s Mode=%s Count=%s FuncTable=%p\n",
                wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrPC)),
                wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrFrame)),
                wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrReturn)),
                wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrStack)),
                if (*frame).Reserved[0] & 0x0F == stm_start as DWORD64 {
                    b"start\0".as_ptr() as *const i8
                } else {
                    b"ARM64\0".as_ptr() as *const i8
                },
                wine_dbgstr_longlong((*frame).Reserved[0] >> 4),
                (*frame).FuncTableEntry
            );

            return TRUE;
        }

        /* done_err: */
        set_curr_mode!(frame, stm_done);
        return FALSE;
    }

    memset(
        core::ptr::addr_of_mut!((*frame).Params) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<[DWORD64; 4]>(),
    );

    /* set frame information */
    (*frame).AddrStack.Offset = (*context).ctx.Sp;
    (*frame).AddrReturn.Offset = (*context).ctx.__bindgen_anon_1.__bindgen_anon_1.Lr;
    (*frame).AddrFrame.Offset = (*context).ctx.__bindgen_anon_1.__bindgen_anon_1.Fp;
    (*frame).AddrPC.Offset = (*context).ctx.Pc;

    (*frame).Far = TRUE;
    (*frame).Virtual = TRUE;
    inc_curr_count!(frame);

    TRACE!(
        "Leave: PC=%s Frame=%s Return=%s Stack=%s Mode=%s Count=%s FuncTable=%p\n",
        wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrPC)),
        wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrFrame)),
        wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrReturn)),
        wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrStack)),
        if (*frame).Reserved[0] & 0x0F == stm_start as DWORD64 {
            b"start\0".as_ptr() as *const i8
        } else {
            b"ARM64\0".as_ptr() as *const i8
        },
        wine_dbgstr_longlong((*frame).Reserved[0] >> 4),
        (*frame).FuncTableEntry
    );

    return TRUE;
}

unsafe extern "C" fn arm64_map_dwarf_register(
    mut regno: ::core::ffi::c_uint,
    mut module: *const module,
    mut eh_frame: BOOL,
) -> ::core::ffi::c_uint {
    if regno <= 28 as ::core::ffi::c_uint {
        return (CV_ARM64_X0 as ::core::ffi::c_uint).wrapping_add(regno);
    }
    if regno == 29 as ::core::ffi::c_uint {
        return CV_ARM64_FP as ::core::ffi::c_uint;
    }
    if regno == 30 as ::core::ffi::c_uint {
        return CV_ARM64_LR as ::core::ffi::c_uint;
    }
    if regno == 31 as ::core::ffi::c_uint {
        return CV_ARM64_SP as ::core::ffi::c_uint;
    }
    if regno >= 64 as ::core::ffi::c_uint
        && regno <= 95 as ::core::ffi::c_uint
    {
        return (CV_ARM64_Q0 as ::core::ffi::c_uint)
            .wrapping_add(regno)
            .wrapping_sub(64 as ::core::ffi::c_uint);
    }
    WINE_FIXME!("Don't know how to map register %d\n", regno);
    return CV_ARM64_NOREG as ::core::ffi::c_uint;
}

unsafe extern "C" fn arm64_fetch_context_reg(
    mut pctx: *mut ctx,
    mut regno: ::core::ffi::c_uint,
    mut size: *mut ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut ctx: *mut CONTEXT = pctx as *mut CONTEXT;
    #[cfg(target_arch = "aarch64")] // cpu_arm64.c:172 `#ifdef __aarch64__`
    {
        if regno == CV_ARM64_X0 + 0
            || regno == CV_ARM64_X0 + 1
            || regno == CV_ARM64_X0 + 2
            || regno == CV_ARM64_X0 + 3
            || regno == CV_ARM64_X0 + 4
            || regno == CV_ARM64_X0 + 5
            || regno == CV_ARM64_X0 + 6
            || regno == CV_ARM64_X0 + 7
            || regno == CV_ARM64_X0 + 8
            || regno == CV_ARM64_X0 + 9
            || regno == CV_ARM64_X0 + 10
            || regno == CV_ARM64_X0 + 11
            || regno == CV_ARM64_X0 + 12
            || regno == CV_ARM64_X0 + 13
            || regno == CV_ARM64_X0 + 14
            || regno == CV_ARM64_X0 + 15
            || regno == CV_ARM64_X0 + 16
            || regno == CV_ARM64_X0 + 17
            || regno == CV_ARM64_X0 + 18
            || regno == CV_ARM64_X0 + 19
            || regno == CV_ARM64_X0 + 20
            || regno == CV_ARM64_X0 + 21
            || regno == CV_ARM64_X0 + 22
            || regno == CV_ARM64_X0 + 23
            || regno == CV_ARM64_X0 + 24
            || regno == CV_ARM64_X0 + 25
            || regno == CV_ARM64_X0 + 26
            || regno == CV_ARM64_X0 + 27
            || regno == CV_ARM64_X0 + 28
        {
            *size = ::core::mem::size_of_val(&(*ctx).__bindgen_anon_1.X[0 as usize]) as ::core::ffi::c_uint;
            return (&raw mut (*ctx).__bindgen_anon_1.X as *mut DWORD64).offset(
                regno.wrapping_sub(CV_ARM64_X0 as ::core::ffi::c_uint) as isize,
            ) as *mut DWORD64 as *mut ::core::ffi::c_void;
        } else if regno == CV_ARM64_PSTATE {
            *size = ::core::mem::size_of::<DWORD>() as ::core::ffi::c_uint;
            return &raw mut (*ctx).Cpsr as *mut ::core::ffi::c_void;
        } else if regno == CV_ARM64_FP {
            *size = ::core::mem::size_of::<DWORD64>() as ::core::ffi::c_uint;
            return &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.Fp as *mut ::core::ffi::c_void;
        } else if regno == CV_ARM64_LR {
            *size = ::core::mem::size_of::<DWORD64>() as ::core::ffi::c_uint;
            return &raw mut (*ctx).__bindgen_anon_1.__bindgen_anon_1.Lr as *mut ::core::ffi::c_void;
        } else if regno == CV_ARM64_SP {
            *size = ::core::mem::size_of::<DWORD64>() as ::core::ffi::c_uint;
            return &raw mut (*ctx).Sp as *mut ::core::ffi::c_void;
        } else if regno == CV_ARM64_PC {
            *size = ::core::mem::size_of::<DWORD64>() as ::core::ffi::c_uint;
            return &raw mut (*ctx).Pc as *mut ::core::ffi::c_void;
        }
    }
    WINE_FIXME!("Unknown register %x\n", regno);
    return core::ptr::null_mut();
}

unsafe extern "C" fn arm64_fetch_regname(
    mut regno: ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    if regno == CV_ARM64_PSTATE {
        return b"cpsr\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 0 {
        return b"x0\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 1 {
        return b"x1\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 2 {
        return b"x2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 3 {
        return b"x3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 4 {
        return b"x4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 5 {
        return b"x5\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 6 {
        return b"x6\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 7 {
        return b"x7\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 8 {
        return b"x8\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 9 {
        return b"x9\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 10 {
        return b"x10\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 11 {
        return b"x11\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 12 {
        return b"x12\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 13 {
        return b"x13\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 14 {
        return b"x14\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 15 {
        return b"x15\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 16 {
        return b"x16\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 17 {
        return b"x17\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 18 {
        return b"x18\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 19 {
        return b"x19\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 20 {
        return b"x20\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 21 {
        return b"x21\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 22 {
        return b"x22\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 23 {
        return b"x23\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 24 {
        return b"x24\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 25 {
        return b"x25\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 26 {
        return b"x26\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 27 {
        return b"x27\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_X0 + 28 {
        return b"x28\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_FP {
        return b"fp\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_LR {
        return b"lr\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_SP {
        return b"sp\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_ARM64_PC {
        return b"pc\0" as *const u8 as *const ::core::ffi::c_char;
    }
    WINE_FIXME!("Unknown register %x\n", regno);
    return ::core::ptr::null::<::core::ffi::c_char>();
}

unsafe extern "C" fn arm64_fetch_minidump_thread(
    dc: *mut dump_context,
    index: ::core::ffi::c_uint,
    flags: ::core::ffi::c_uint,
    ctx: *const CONTEXT,
) -> BOOL {
    if (*ctx).ContextFlags != 0 && (flags & ThreadWriteInstructionWindow) != 0 {
        /* FIXME: crop values across module boundaries, */
        #[cfg(target_arch = "aarch64")] // cpu_arm64.c:266 `#ifdef __aarch64__`
    {
            let mut base: ULONG = (if (*ctx).Pc <= 0x80 {
                0
            } else {
                (*ctx).Pc.wrapping_sub(0x80)
            }) as ULONG;
            minidump_add_memory_block(
                dc,
                base as ULONG64,
                (*ctx)
                    .Pc
                    .wrapping_add(0x80)
                    .wrapping_sub(base as DWORD64) as ULONG,
                0 as ULONG,
            );
    }
    }

    return TRUE;
}

unsafe extern "C" fn arm64_fetch_minidump_module(
    dc: *mut dump_context,
    index: c_uint,
    flags: c_uint,
) -> BOOL {
    FALSE
}
