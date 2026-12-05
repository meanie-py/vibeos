use crate::prelude::*;

// cpu_i386.c:151-152: the same frame-mode macros as cpu_arm.c (see the note there).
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub BaseMid: BYTE,
    pub Flags1: BYTE,
    pub Flags2: BYTE,
    pub BaseHi: BYTE,
}

#[no_mangle]
pub static mut cpu_i386: cpu = unsafe {
    cpu {
        machine: IMAGE_FILE_MACHINE_I386 as DWORD,
        word_size: 4 as DWORD,
        frame_regno: CV_REG_EBP as ::core::ffi::c_int as DWORD,
        get_addr: Some(
            i386_get_addr
                as unsafe extern "C" fn(HANDLE, *const CONTEXT, cpu_addr, *mut ADDRESS64) -> BOOL,
        ),
        stack_walk: Some(
            i386_stack_walk
                as unsafe extern "C" fn(*mut cpu_stack_walk, *mut STACKFRAME64, *mut ctx) -> BOOL,
        ),
        find_runtime_function: None,
        map_dwarf_register: Some(
            i386_map_dwarf_register
                as unsafe extern "C" fn(
                    ::core::ffi::c_uint,
                    *const module,
                    BOOL,
                ) -> ::core::ffi::c_uint,
        ),
        fetch_context_reg: Some(
            i386_fetch_context_reg
                as unsafe extern "C" fn(
                    *mut ctx,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_uint,
                ) -> *mut ::core::ffi::c_void,
        ),
        fetch_regname: Some(
            i386_fetch_regname
                as unsafe extern "C" fn(::core::ffi::c_uint) -> *const ::core::ffi::c_char,
        ),
        fetch_minidump_thread: Some(
            i386_fetch_minidump_thread
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *const CONTEXT,
                ) -> BOOL,
        ),
        fetch_minidump_module: Some(
            i386_fetch_minidump_module
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
    }
};

pub const V86_FLAG: u32 = 0x00020000;

pub const stm_start: i32 = 0;
pub const stm_32bit: i32 = 1;
pub const stm_16bit: i32 = 2;
pub const stm_done: i32 = 3;

pub const __CurrentModeCount: usize = 0;
pub const __CurrentSwitch: usize = 1;
pub const __NextSwitch: usize = 2;

// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp): debug channel declaration is provided by the crate's TRACE!/WARN!/FIXME! logging macros.

#[cfg(target_arch = "x86")] // cpu_i386.c:40 `#if defined(__i386__) && !defined(DBGHELP_STATIC_LIB)`
unsafe extern "C" fn get_selector_type(hThread: HANDLE, ctx: *const CONTEXT, sel: WORD) -> ADDRESS_MODE {
    let mut le: LDT_ENTRY = _LDT_ENTRY {
        LimitLow: 0,
        BaseLow: 0,
        HighWord: _LDT_ENTRY__bindgen_ty_1 { Bytes: _LDT_ENTRY__bindgen_ty_1__bindgen_ty_1 { BaseMid: 0,
                Flags1: 0,
                Flags2: 0,
                BaseHi: 0,
            },
        },
    };
    if (IS_VM86_MODE!(ctx) & 0x00020000 as DWORD) != 0 {
        return AddrModeReal;
    }
    if (sel as ::core::ffi::c_int & 4) == 0
        || ((sel as ::core::ffi::c_int >> 3) < 17)
    {
        return AddrModeFlat;
    }
    if !hThread.is_null()
        && GetThreadSelectorEntry(hThread, sel as DWORD, core::ptr::addr_of_mut!(le)) != 0
    {
        return (if le.HighWord.Bits.Default_Big() as ::core::ffi::c_int != 0 {
            AddrMode1632 as ::core::ffi::c_int
        } else {
            AddrMode1616 as ::core::ffi::c_int
        }) as ADDRESS_MODE;
    }
    return -1i32 as ADDRESS_MODE; // C: `return -1`, widened to the unsigned ADDRESS_MODE
}

#[cfg(target_arch = "x86")] // cpu_i386.c:40 `#if defined(__i386__) && !defined(DBGHELP_STATIC_LIB)`
unsafe extern "C" fn i386_build_addr(
    hThread: HANDLE,
    ctx: *const CONTEXT,
    addr: *mut ADDRESS64,
    seg: ::core::ffi::c_uint,
    offset: ULONG_PTR,
) -> BOOL {
    (*addr).Mode = AddrModeFlat;
    (*addr).Segment = seg as WORD;
    (*addr).Offset = offset as DWORD64;
    if seg != 0 {
        (*addr).Mode = get_selector_type(hThread, ctx, seg as WORD);
        match (*addr).Mode {
            AddrModeReal | AddrMode1616 => {
                (*addr).Offset &= 0xffff as DWORD64;
            }
            AddrModeFlat | AddrMode1632 => {}
            _ => return FALSE,
        }
    }
    return TRUE;
}

unsafe extern "C" fn i386_get_addr(hThread: HANDLE, ctx: *const CONTEXT, ca: cpu_addr, addr: *mut ADDRESS64) -> BOOL {
    #[cfg(target_arch = "x86")] // cpu_i386.c:83 `#ifdef __i386__`
    {
        match ca {
            cpu_addr_pc => return i386_build_addr(hThread, ctx, addr, (*ctx).SegCs, (*ctx).Eip),
            cpu_addr_stack => return i386_build_addr(hThread, ctx, addr, (*ctx).SegSs, (*ctx).Esp),
            cpu_addr_frame => return i386_build_addr(hThread, ctx, addr, (*ctx).SegSs, (*ctx).Ebp),
            _ => {}
        }
    }
    return FALSE;
}

unsafe extern "C" fn fetch_next_frame32(csw: *mut cpu_stack_walk, pcontext: *mut ctx, curr_pc: DWORD_PTR) -> BOOL {
    let mut xframe: DWORD64 = 0;
    let mut cpair: [pdb_cmd_pair; 4] = core::mem::zeroed();
    let mut val32: DWORD = 0;
    let mut context: *mut WOW64_CONTEXT = core::ptr::addr_of_mut!((*pcontext).x86);

    if dwarf2_virtual_unwind(csw, curr_pc, pcontext, core::ptr::addr_of_mut!(xframe)) != 0 {
        (*context).Esp = xframe as DWORD;
        return TRUE;
    }
    cpair[0 as usize].name = b"$ebp\0".as_ptr() as *const ::core::ffi::c_char;
    cpair[0 as usize].pvalue = core::ptr::addr_of_mut!((*context).Ebp);
    cpair[1 as usize].name = b"$esp\0".as_ptr() as *const ::core::ffi::c_char;
    cpair[1 as usize].pvalue = core::ptr::addr_of_mut!((*context).Esp);
    cpair[2 as usize].name = b"$eip\0".as_ptr() as *const ::core::ffi::c_char;
    cpair[2 as usize].pvalue = core::ptr::addr_of_mut!((*context).Eip);
    cpair[3 as usize].name = core::ptr::null();
    cpair[3 as usize].pvalue = core::ptr::null_mut();

    if pdb_virtual_unwind(csw, curr_pc, pcontext, core::ptr::addr_of_mut!(cpair) as *mut pdb_cmd_pair) == 0 {
        /* do a simple unwind using ebp
         * we assume a "regular" prologue in the function has been used
         */
        if (*context).Ebp == 0 {
            return FALSE;
        }
        (*context).Esp = (*context)
            .Ebp
            .wrapping_add((2 as DWORD).wrapping_mul(core::mem::size_of::<DWORD>() as DWORD));
        if sw_read_mem(
            csw,
            ((*context).Ebp as DWORD64).wrapping_add(core::mem::size_of::<DWORD>() as DWORD64),
            core::ptr::addr_of_mut!(val32) as *mut ::core::ffi::c_void,
            core::mem::size_of::<DWORD>() as DWORD,
        ) == 0
        {
            WARN!(
                "Cannot read new frame offset %p\n",
                (*context).Ebp.wrapping_add(core::mem::size_of::<DWORD>() as DWORD) as DWORD_PTR as *mut ::core::ffi::c_void
            );
            return FALSE;
        }
        (*context).Eip = val32;
        /* "pop up" previous EBP value */
        if sw_read_mem(
            csw,
            (*context).Ebp as DWORD64,
            core::ptr::addr_of_mut!(val32) as *mut ::core::ffi::c_void,
            core::mem::size_of::<DWORD>() as DWORD,
        ) == 0
        {
            return FALSE;
        }
        (*context).Ebp = val32;
    }
    return TRUE;
}

unsafe extern "C" fn i386_stack_walk(
    csw: *mut cpu_stack_walk,
    frame: *mut STACKFRAME64,
    mut context: *mut ctx,
) -> BOOL {
    let mut frame32: STACK32FRAME = core::mem::zeroed();
    let mut frame16: STACK16FRAME = core::mem::zeroed();
    let mut ch: ::core::ffi::c_char = 0;
    let mut tmp: ADDRESS64 = core::mem::zeroed();
    let mut p: DWORD = 0;
    let mut val16: WORD = 0;
    let mut val32: DWORD = 0;
    let mut do_switch: BOOL = 0;
    let mut deltapc: ::core::ffi::c_uint = 0;
    let mut _context: ctx = core::mem::zeroed();

    'done_err: {
        /* sanity check */
        if ((*frame).Reserved[0] & 0xf) >= stm_done as ::core::ffi::c_int as DWORD64 {
            return FALSE;
        }

        TRACE!(
            "Enter: PC=%s Frame=%s Return=%s Stack=%s Mode=%s Count=%s cSwitch=%p nSwitch=%p\n",
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrPC)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrFrame)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrReturn)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrStack)),
            if ((*frame).Reserved[0] & 0xf) == stm_start as ::core::ffi::c_int as DWORD64 {
                b"start\0".as_ptr() as *const ::core::ffi::c_char
            } else if ((*frame).Reserved[0] & 0xf) == stm_16bit as ::core::ffi::c_int as DWORD64 {
                b"16bit\0".as_ptr() as *const ::core::ffi::c_char
            } else {
                b"32bit\0".as_ptr() as *const ::core::ffi::c_char
            },
            wine_dbgstr_longlong((*frame).Reserved[0] >> 4),
            (*frame).Reserved[1] as *mut ::core::ffi::c_void,
            (*frame).Reserved[2] as *mut ::core::ffi::c_void
        );

        /* if we're at first call (which doesn't actually unwind, it just computes ReturnPC,
         * or if we're doing the first real unwind (count == 1), then we can directly use
         * eip. otherwise, eip is *after* the insn that actually made the call to
         * previous frame, so decrease eip by delta pc (1!) so that we're inside previous
         * insn.
         * Doing so, we ensure that the pc used for unwinding is always inside the function
         * we want to use for next frame
         */
        deltapc = (if ((*frame).Reserved[0] >> 4) <= 1 {
            0
        } else {
            1
        }) as ::core::ffi::c_uint;

        if context.is_null() {
            /* setup a pseudo context for the rest of the code (esp. unwinding) */
            context = core::ptr::addr_of_mut!(_context);
            memset(
                context as *mut ::core::ffi::c_void,
                0,
                ::core::mem::size_of::<ctx>() as size_t,
            );
            (*context).x86.ContextFlags =
                (WOW64_CONTEXT_CONTROL | WOW64_CONTEXT_SEGMENTS) as DWORD;
            if (*frame).AddrPC.Mode != AddrModeFlat {
                (*context).x86.SegCs = (*frame).AddrPC.Segment as DWORD;
            }
            (*context).x86.Eip = (*frame).AddrPC.Offset as DWORD;
            if (*frame).AddrFrame.Mode != AddrModeFlat {
                (*context).x86.SegSs = (*frame).AddrFrame.Segment as DWORD;
            }
            (*context).x86.Ebp = (*frame).AddrFrame.Offset as DWORD;
            if (*frame).AddrStack.Mode != AddrModeFlat {
                (*context).x86.SegSs = (*frame).AddrStack.Segment as DWORD;
            }
            (*context).x86.Esp = (*frame).AddrStack.Offset as DWORD;
        }

        if ((*frame).Reserved[0] & 0xf) == stm_start as ::core::ffi::c_int as DWORD64 {
            let mut info: THREAD_BASIC_INFORMATION = core::mem::zeroed();

            if (*frame).AddrPC.Mode == AddrModeFlat
                && (*frame).AddrFrame.Mode != AddrModeFlat
            {
                WARN!("Bad AddrPC.Mode / AddrFrame.Mode combination\n");
                break 'done_err;
            }

            /* Init done */
            set_curr_mode!(frame,
                (if (*frame).AddrPC.Mode == AddrModeFlat {
                    stm_32bit as ::core::ffi::c_int
                } else {
                    stm_16bit as ::core::ffi::c_int
                }),
            );

            /* cur_switch holds address of SystemReserved1[0] field in TEB in debuggee
             * address space
             */
            if NtQueryInformationThread(
                (*csw).hThread,
                ThreadBasicInformation,
                core::ptr::addr_of_mut!(info) as PVOID,
                ::core::mem::size_of::<THREAD_BASIC_INFORMATION>() as ULONG,
                core::ptr::null_mut::<ULONG>(),
            ) == STATUS_SUCCESS
            {
                (*frame).Reserved[1] = (info.TebBaseAddress as DWORD_PTR).wrapping_add(
                    FIELD_OFFSET!(
                        TEB,
                        SystemReserved1[0],
                    ) as DWORD_PTR,
                ) as DWORD64;
                if sw_read_mem(
                    csw,
                    (*frame).Reserved[1],
                    core::ptr::addr_of_mut!(p) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<DWORD>() as DWORD,
                ) == 0
                {
                    WARN!("Can't read TEB:SystemReserved1[0]\n");
                    break 'done_err;
                }
                (*frame).Reserved[2] = p as DWORD64;
                if (*frame).Reserved[2] == 0 {
                    /* no 16-bit stack */
                    (*frame).Reserved[1] = 0 as DWORD64;
                } else if ((*frame).Reserved[0] & 0xf)
                    == stm_16bit as ::core::ffi::c_int as DWORD64
                {
                    if sw_read_mem(
                        csw,
                        (*frame).Reserved[2],
                        core::ptr::addr_of_mut!(frame32) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<STACK32FRAME>() as DWORD,
                    ) == 0
                    {
                        WARN!("Bad stack frame %p\n", (*frame).Reserved[2] as *mut ::core::ffi::c_void);
                        break 'done_err;
                    }
                    (*frame).Reserved[1] = frame32.frame16 as DWORD64;
                    tmp.Mode = AddrMode1616;
                    tmp.Segment = SELECTOROF!((*frame).Reserved[1]);
                    tmp.Offset = OFFSETOF!((*frame).Reserved[1]) as DWORD64 /* OFFSETOF yields WORD; widened to the u64 Offset as the C does */;
                    if sw_read_mem(
                        csw,
                        sw_xlat_addr(csw, core::ptr::addr_of_mut!(tmp)),
                        core::ptr::addr_of_mut!(ch) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as DWORD,
                    ) == 0
                    {
                        (*frame).Reserved[1] = 0xFFFFFFFF as DWORD64;
                    }
                } else {
                    tmp.Mode = AddrMode1616;
                    tmp.Segment = SELECTOROF!((*frame).Reserved[2]);
                    tmp.Offset = OFFSETOF!((*frame).Reserved[2]) as DWORD64 /* OFFSETOF yields WORD; widened to the u64 Offset as the C does */;
                    p = sw_xlat_addr(csw, core::ptr::addr_of_mut!(tmp)) as DWORD;
                    if sw_read_mem(
                        csw,
                        p as DWORD64,
                        core::ptr::addr_of_mut!(frame16) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<STACK16FRAME>() as DWORD,
                    ) == 0
                    {
                        WARN!("Bad stack frame 0x%08x\n", p);
                        break 'done_err;
                    }
                    (*frame).Reserved[1] = frame16.frame32 as DWORD_PTR as DWORD64;
                    if sw_read_mem(
                        csw,
                        (*frame).Reserved[1],
                        core::ptr::addr_of_mut!(ch) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as DWORD,
                    ) == 0
                    {
                        (*frame).Reserved[1] = 0xFFFFFFFF as DWORD64;
                    }
                }
            } else {
                /* FIXME: this will allow it to work when we're not attached to a live target,
                 * but the 16 <=> 32 switch facility won't be available.
                 */
                (*frame).Reserved[1] = 0 as DWORD64;
            }
            (*frame).AddrStack.Mode = if ((*frame).Reserved[0] & 0xf)
                == stm_16bit as ::core::ffi::c_int as DWORD64
            {
                AddrMode1616
            } else {
                AddrModeFlat
            };
            (*frame).AddrReturn.Mode = (*frame).AddrStack.Mode;
            /* don't set up AddrStack on first call. Either the caller has set it up, or
             * we will get it in the next frame
             */
            memset(
                core::ptr::addr_of_mut!((*frame).AddrBStore) as *mut ::core::ffi::c_void,
                0,
                ::core::mem::size_of::<ADDRESS64>() as size_t,
            );
        } else {
            if (*frame).AddrFrame.Mode == AddrModeFlat {
                assert!(((*frame).Reserved[0] & 0xf) == stm_32bit as ::core::ffi::c_int as DWORD64);
                do_switch = ((*frame).Reserved[1] != 0
                    && (*frame).AddrFrame.Offset >= (*frame).Reserved[1])
                    as ::core::ffi::c_int as BOOL;
            } else {
                assert!(((*frame).Reserved[0] & 0xf) == stm_16bit as ::core::ffi::c_int as DWORD64);
                do_switch = ((*frame).Reserved[1] != 0
                    && (*frame).AddrFrame.Segment == SELECTOROF!((*frame).Reserved[1])
                    && (*frame).AddrFrame.Offset >= OFFSETOF!((*frame).Reserved[1]) as DWORD64)
                    as ::core::ffi::c_int as BOOL;
            }

            if do_switch != 0 {
                if ((*frame).Reserved[0] & 0xf) == stm_16bit as ::core::ffi::c_int as DWORD64 {
                    if sw_read_mem(
                        csw,
                        (*frame).Reserved[2],
                        core::ptr::addr_of_mut!(frame32) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<STACK32FRAME>() as DWORD,
                    ) == 0
                    {
                        WARN!("Bad stack frame %p\n", (*frame).Reserved[2] as *mut ::core::ffi::c_void);
                        break 'done_err;
                    }

                    (*frame).AddrPC.Mode = AddrModeFlat;
                    (*frame).AddrPC.Segment = 0 as WORD;
                    (*frame).AddrPC.Offset = frame32.retaddr as DWORD64;
                    (*frame).AddrFrame.Mode = AddrModeFlat;
                    (*frame).AddrFrame.Segment = 0 as WORD;
                    (*frame).AddrFrame.Offset = frame32.ebp as DWORD64;

                    (*frame).AddrStack.Mode = AddrModeFlat;
                    (*frame).AddrStack.Segment = 0 as WORD;
                    (*frame).AddrReturn.Mode = AddrModeFlat;
                    (*frame).AddrReturn.Segment = 0 as WORD;

                    (*frame).Reserved[2] = (*frame).Reserved[1];
                    tmp.Mode = AddrMode1616;
                    tmp.Segment = SELECTOROF!((*frame).Reserved[2]);
                    tmp.Offset = OFFSETOF!((*frame).Reserved[2]) as DWORD64 /* OFFSETOF yields WORD; widened to the u64 Offset as the C does */;
                    p = sw_xlat_addr(csw, core::ptr::addr_of_mut!(tmp)) as DWORD;

                    if sw_read_mem(
                        csw,
                        p as DWORD64,
                        core::ptr::addr_of_mut!(frame16) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<STACK16FRAME>() as DWORD,
                    ) == 0
                    {
                        WARN!("Bad stack frame 0x%08x\n", p);
                        break 'done_err;
                    }
                    (*frame).Reserved[1] = frame16.frame32 as DWORD_PTR as DWORD64;
                    set_curr_mode!(frame, stm_32bit as ::core::ffi::c_int);
                    if sw_read_mem(
                        csw,
                        (*frame).Reserved[1],
                        core::ptr::addr_of_mut!(ch) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as DWORD,
                    ) == 0
                    {
                        (*frame).Reserved[1] = 0 as DWORD64;
                    }
                } else {
                    tmp.Mode = AddrMode1616;
                    tmp.Segment = SELECTOROF!((*frame).Reserved[2]);
                    tmp.Offset = OFFSETOF!((*frame).Reserved[2]) as DWORD64 /* OFFSETOF yields WORD; widened to the u64 Offset as the C does */;
                    p = sw_xlat_addr(csw, core::ptr::addr_of_mut!(tmp)) as DWORD;

                    if sw_read_mem(
                        csw,
                        p as DWORD64,
                        core::ptr::addr_of_mut!(frame16) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<STACK16FRAME>() as DWORD,
                    ) == 0
                    {
                        WARN!("Bad stack frame 0x%08x\n", p);
                        break 'done_err;
                    }

                    TRACE!(
                        "Got a 16 bit stack switch:\n\tframe32: %p\n\tedx:%08x ecx:%08x ebp:%08x\n\tds:%04x es:%04x fs:%04x gs:%04x\n\tcall_from_ip:%08x module_cs:%04x relay=%08x\n\tentry_ip:%04x entry_point:%08x\n\tbp:%04x ip:%04x cs:%04x\n",
                        frame16.frame32,
                        frame16.edx,
                        frame16.ecx,
                        frame16.ebp,
                        frame16.ds as ::core::ffi::c_int,
                        frame16.es as ::core::ffi::c_int,
                        frame16.fs as ::core::ffi::c_int,
                        frame16.gs as ::core::ffi::c_int,
                        frame16.callfrom_ip,
                        frame16.module_cs,
                        frame16.relay,
                        frame16.entry_ip as ::core::ffi::c_int,
                        frame16.entry_point,
                        frame16.bp as ::core::ffi::c_int,
                        frame16.ip as ::core::ffi::c_int,
                        frame16.cs as ::core::ffi::c_int
                    );

                    (*frame).AddrPC.Mode = AddrMode1616;
                    (*frame).AddrPC.Segment = frame16.cs;
                    (*frame).AddrPC.Offset = frame16.ip as DWORD64;

                    (*frame).AddrFrame.Mode = AddrMode1616;
                    (*frame).AddrFrame.Segment = SELECTOROF!((*frame).Reserved[2]);
                    (*frame).AddrFrame.Offset = frame16.bp as DWORD64;

                    (*frame).AddrStack.Mode = AddrMode1616;
                    (*frame).AddrStack.Segment = SELECTOROF!((*frame).Reserved[2]);

                    (*frame).AddrReturn.Mode = AddrMode1616;
                    (*frame).AddrReturn.Segment = frame16.cs;

                    (*frame).Reserved[2] = (*frame).Reserved[1];
                    if sw_read_mem(
                        csw,
                        (*frame).Reserved[2],
                        core::ptr::addr_of_mut!(frame32) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<STACK32FRAME>() as DWORD,
                    ) == 0
                    {
                        WARN!("Bad stack frame %p\n", (*frame).Reserved[2] as *mut ::core::ffi::c_void);
                        break 'done_err;
                    }
                    (*frame).Reserved[1] = frame32.frame16 as DWORD64;
                    tmp.Mode = AddrMode1616;
                    tmp.Segment = SELECTOROF!((*frame).Reserved[1]);
                    tmp.Offset = OFFSETOF!((*frame).Reserved[1]) as DWORD64 /* OFFSETOF yields WORD; widened to the u64 Offset as the C does */;

                    if sw_read_mem(
                        csw,
                        sw_xlat_addr(csw, core::ptr::addr_of_mut!(tmp)),
                        core::ptr::addr_of_mut!(ch) as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as DWORD,
                    ) == 0
                    {
                        (*frame).Reserved[1] = 0 as DWORD64;
                    }
                    set_curr_mode!(frame, stm_16bit as ::core::ffi::c_int);
                }
            } else {
                if ((*frame).Reserved[0] & 0xf) == stm_16bit as ::core::ffi::c_int as DWORD64 {
                    (*frame).AddrPC = (*frame).AddrReturn;
                    (*frame).AddrStack.Offset = (*frame).AddrFrame.Offset.wrapping_add(
                        2
                            * (::core::mem::size_of::<WORD>() as DWORD64),
                    );
                    /* "pop up" previous BP value */
                    if (*frame).AddrFrame.Offset == 0
                        || sw_read_mem(
                            csw,
                            sw_xlat_addr(csw, core::ptr::addr_of_mut!((*frame).AddrFrame)),
                            core::ptr::addr_of_mut!(val16) as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<WORD>() as DWORD,
                        ) == 0
                    {
                        break 'done_err;
                    }
                    (*frame).AddrFrame.Offset = val16 as DWORD64;
                } else {
                    if fetch_next_frame32(
                        csw,
                        context,
                        (sw_xlat_addr(csw, core::ptr::addr_of_mut!((*frame).AddrPC))
                            as DWORD_PTR)
                            .wrapping_sub(deltapc as DWORD_PTR),
                    ) == 0
                    {
                        break 'done_err;
                    }

                    (*frame).AddrPC.Mode = AddrModeFlat;
                    (*frame).AddrFrame.Mode = (*frame).AddrPC.Mode;
                    (*frame).AddrStack.Mode = (*frame).AddrFrame.Mode;
                    (*frame).AddrStack.Offset = (*context).x86.Esp as DWORD64;
                    (*frame).AddrFrame.Offset = (*context).x86.Ebp as DWORD64;
                    if (*frame).AddrReturn.Offset != (*context).x86.Eip as DWORD64 {
                        FIXME!(
                            "new PC=%s different from Eip=%x\n",
                            wine_dbgstr_longlong((*frame).AddrReturn.Offset),
                            (*context).x86.Eip
                        );
                    }
                    (*frame).AddrPC.Offset = (*context).x86.Eip as DWORD64;
                }
            }
        }

        if ((*frame).Reserved[0] & 0xf) == stm_16bit as ::core::ffi::c_int as DWORD64 {
            let mut i: ::core::ffi::c_uint = 0;

            p = sw_xlat_addr(csw, core::ptr::addr_of_mut!((*frame).AddrFrame)) as DWORD;
            if sw_read_mem(
                csw,
                (p as DWORD64).wrapping_add(::core::mem::size_of::<WORD>() as DWORD64),
                core::ptr::addr_of_mut!(val16) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<WORD>() as DWORD,
            ) == 0
            {
                break 'done_err;
            }
            (*frame).AddrReturn.Offset = val16 as DWORD64;
            /* get potential cs if a far call was used */
            if sw_read_mem(
                csw,
                (p as DWORD64).wrapping_add(
                    2 as DWORD64
                        * (::core::mem::size_of::<WORD>() as DWORD64),
                ),
                core::ptr::addr_of_mut!(val16) as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<WORD>() as DWORD,
            ) == 0
            {
                break 'done_err;
            }
            if ((*frame).AddrFrame.Offset & (1 as DWORD64)) != 0 {
                (*frame).AddrReturn.Segment = val16; /* far call assumed */
            } else {
                /* not explicitly marked as far call,
                 * but check whether it could be anyway
                 */
                if (val16 & 7) == 7
                    && val16 != (*frame).AddrReturn.Segment
                {
                    let mut le: LDT_ENTRY = core::mem::zeroed();

                    if GetThreadSelectorEntry(
                        (*csw).hThread,
                        val16 as DWORD,
                        core::ptr::addr_of_mut!(le),
                    ) != 0
                        && (le.HighWord.Bits.Type() as ::core::ffi::c_int
                            & 0x08 as ::core::ffi::c_int)
                            != 0
                    {
                        /* it is very uncommon to push a code segment cs as
                         * a parameter, so this should work in most cases
                         */
                        (*frame).AddrReturn.Segment = val16;
                    }
                }
            }
            (*frame).AddrFrame.Offset &= !(1 as DWORD64);
            /* we "pop" parameters as 16 bit entities... of course, this won't
             * work if the parameter is in fact bigger than 16bit, but
             * there's no way to know that here
             */
            i = 0 as ::core::ffi::c_uint;
            while i < ARRAY_SIZE!((*frame).Params) as ::core::ffi::c_uint {
                sw_read_mem(
                    csw,
                    (p as DWORD64).wrapping_add(
                        ((2 + i) as DWORD64)
                            .wrapping_mul(::core::mem::size_of::<WORD>() as DWORD64),
                    ),
                    core::ptr::addr_of_mut!(val16) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<WORD>() as DWORD,
                );
                (*frame).Params[i as usize] = val16 as DWORD64;
                i = i.wrapping_add(1);
            }
            if !context.is_null() {
                if (*frame).AddrStack.Mode == AddrModeFlat {
                    (*context).x86.Esp = (*frame).AddrStack.Offset as DWORD;
                } else if (*frame).AddrStack.Mode == AddrMode1616 {
                    (*context).x86.SegSs = (*frame).AddrStack.Segment as DWORD;
                    (*context).x86.Esp = (*frame).AddrStack.Offset as DWORD;
                } else {
                    assert!(0 != 0);
                }
                if (*frame).AddrFrame.Mode == AddrModeFlat {
                    (*context).x86.Ebp = (*frame).AddrFrame.Offset as DWORD;
                } else if (*frame).AddrFrame.Mode == AddrMode1616 {
                    (*context).x86.SegSs = (*frame).AddrFrame.Segment as DWORD;
                    (*context).x86.Ebp = (*frame).AddrFrame.Offset as DWORD;
                } else {
                    assert!(0 != 0);
                }
                if (*frame).AddrReturn.Mode == AddrModeFlat {
                    (*context).x86.Eip = (*frame).AddrReturn.Offset as DWORD;
                } else if (*frame).AddrReturn.Mode == AddrMode1616 {
                    (*context).x86.SegCs = (*frame).AddrReturn.Segment as DWORD;
                    (*context).x86.Eip = (*frame).AddrReturn.Offset as DWORD;
                } else {
                    assert!(0 != 0);
                }
            }
        } else {
            let mut i_0: ::core::ffi::c_uint = 0;
            let mut newctx: ctx = *context;

            if fetch_next_frame32(
                csw,
                core::ptr::addr_of_mut!(newctx),
                ((*frame).AddrPC.Offset as DWORD_PTR).wrapping_sub(deltapc as DWORD_PTR),
            ) == 0
            {
                break 'done_err;
            }
            (*frame).AddrReturn.Mode = AddrModeFlat;
            (*frame).AddrReturn.Offset = newctx.x86.Eip as DWORD64;

            i_0 = 0;
            while i_0 < ARRAY_SIZE!((*frame).Params) as ::core::ffi::c_uint {
                sw_read_mem(
                    csw,
                    (*frame).AddrFrame.Offset.wrapping_add(
                        ((2 as ::core::ffi::c_uint).wrapping_add(i_0) as DWORD64)
                            .wrapping_mul(::core::mem::size_of::<DWORD>() as DWORD64),
                    ),
                    core::ptr::addr_of_mut!(val32) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<DWORD>() as DWORD,
                );
                (*frame).Params[i_0 as usize] = val32 as DWORD64;
                i_0 = i_0.wrapping_add(1);
            }
        }

        (*frame).Far = 1;
        (*frame).Virtual = 1;
        p = sw_xlat_addr(csw, core::ptr::addr_of_mut!((*frame).AddrPC)) as DWORD;
        if p != 0 && sw_module_base(csw, p as DWORD64) != 0 {
            (*frame).FuncTableEntry = sw_table_access(csw, p as DWORD64) as PVOID;
        } else {
            (*frame).FuncTableEntry = core::ptr::null_mut();
        }

        (*frame).Reserved[0] = (*frame).Reserved[0].wrapping_add(0x10);

        TRACE!(
            "Leave: PC=%s Frame=%s Return=%s Stack=%s Mode=%s Count=%s cSwitch=%p nSwitch=%p FuncTable=%p\n",
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrPC)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrFrame)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrReturn)),
            wine_dbgstr_addr(core::ptr::addr_of_mut!((*frame).AddrStack)),
            if ((*frame).Reserved[0] & 0xf) == stm_start as ::core::ffi::c_int as DWORD64 {
                b"start\0".as_ptr() as *const ::core::ffi::c_char
            } else if ((*frame).Reserved[0] & 0xf) == stm_16bit as ::core::ffi::c_int as DWORD64 {
                b"16bit\0".as_ptr() as *const ::core::ffi::c_char
            } else {
                b"32bit\0".as_ptr() as *const ::core::ffi::c_char
            },
            wine_dbgstr_longlong((*frame).Reserved[0] >> 4),
            (*frame).Reserved[1] as *mut ::core::ffi::c_void,
            (*frame).Reserved[2] as *mut ::core::ffi::c_void,
            (*frame).FuncTableEntry
        );

        return 1;
    }
    set_curr_mode!(frame, stm_done as ::core::ffi::c_int);
    return 0;
}

unsafe extern "C" fn i386_map_dwarf_register(
    mut regno: ::core::ffi::c_uint,
    mut module: *const module,
    mut eh_frame: BOOL,
) -> ::core::ffi::c_uint {
    let mut reg: ::core::ffi::c_uint = 0;
    match regno {
        0 => {
            reg = CV_REG_EAX as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        1 => {
            reg = CV_REG_ECX as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        2 => {
            reg = CV_REG_EDX as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        3 => {
            reg = CV_REG_EBX as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        4 | 5 => {
            if eh_frame != 0
                && (*module).type_() as ::core::ffi::c_int == DMT_MACHO as ::core::ffi::c_int
            {
                reg = (if regno == 4 as ::core::ffi::c_uint {
                    CV_REG_EBP as ::core::ffi::c_int
                } else {
                    CV_REG_ESP as ::core::ffi::c_int
                }) as ::core::ffi::c_uint;
            } else {
                reg = (if regno == 4 as ::core::ffi::c_uint {
                    CV_REG_ESP as ::core::ffi::c_int
                } else {
                    CV_REG_EBP as ::core::ffi::c_int
                }) as ::core::ffi::c_uint;
            }
        }
        6 => {
            reg = CV_REG_ESI as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        7 => {
            reg = CV_REG_EDI as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        8 => {
            reg = CV_REG_EIP as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        9 => {
            reg = CV_REG_EFLAGS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        10 => {
            reg = CV_REG_CS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        11 => {
            reg = CV_REG_SS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        12 => {
            reg = CV_REG_DS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        13 => {
            reg = CV_REG_ES as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        14 => {
            reg = CV_REG_FS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        15 => {
            reg = CV_REG_GS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 => {
            reg = (CV_REG_ST0 as ::core::ffi::c_int as ::core::ffi::c_uint)
                .wrapping_add(regno)
                .wrapping_sub(16 as ::core::ffi::c_uint);
        }
        24 => {
            reg = CV_REG_CTRL as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        25 => {
            reg = CV_REG_STAT as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        26 => {
            reg = CV_REG_TAG as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        27 => {
            reg = CV_REG_FPCS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        28 => {
            reg = CV_REG_FPIP as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        29 => {
            reg = CV_REG_FPDS as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        30 => {
            reg = CV_REG_FPDO as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        /*
        reg: fop   31
        */
        32 | 33 | 34 | 35
        | 36 | 37 | 38 | 39 => {
            reg = (CV_REG_XMM0 as ::core::ffi::c_int as ::core::ffi::c_uint)
                .wrapping_add(regno)
                .wrapping_sub(32 as ::core::ffi::c_uint);
        }
        40 => {
            reg = CV_REG_MXCSR as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        _ => {
            FIXME!("Don't know how to map register %d\n", regno);
            return 0 as ::core::ffi::c_uint;
        }
    }
    return reg;
}

unsafe extern "C" fn i386_fetch_context_reg(pctx: *mut ctx, regno: core::ffi::c_uint, size: *mut core::ffi::c_uint) -> *mut core::ffi::c_void {
    const FR0: core::ffi::c_uint = CV_REG_ST0 + 0;
    const FR1: core::ffi::c_uint = CV_REG_ST0 + 1;
    const FR2: core::ffi::c_uint = CV_REG_ST0 + 2;
    const FR3: core::ffi::c_uint = CV_REG_ST0 + 3;
    const FR4: core::ffi::c_uint = CV_REG_ST0 + 4;
    const FR5: core::ffi::c_uint = CV_REG_ST0 + 5;
    const FR6: core::ffi::c_uint = CV_REG_ST0 + 6;
    const FR7: core::ffi::c_uint = CV_REG_ST0 + 7;
    const ER0: core::ffi::c_uint = CV_REG_XMM0 + 0;
    const ER1: core::ffi::c_uint = CV_REG_XMM0 + 1;
    const ER2: core::ffi::c_uint = CV_REG_XMM0 + 2;
    const ER3: core::ffi::c_uint = CV_REG_XMM0 + 3;
    const ER4: core::ffi::c_uint = CV_REG_XMM0 + 4;
    const ER5: core::ffi::c_uint = CV_REG_XMM0 + 5;
    const ER6: core::ffi::c_uint = CV_REG_XMM0 + 6;
    const ER7: core::ffi::c_uint = CV_REG_XMM0 + 7;

    let ctx: *mut WOW64_CONTEXT = core::ptr::addr_of_mut!((*pctx).x86);

    match regno {
        CV_REG_EAX => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Eax) as *mut core::ffi::c_void;
        }
        CV_REG_EDX => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Edx) as *mut core::ffi::c_void;
        }
        CV_REG_ECX => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Ecx) as *mut core::ffi::c_void;
        }
        CV_REG_EBX => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Ebx) as *mut core::ffi::c_void;
        }
        CV_REG_ESI => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Esi) as *mut core::ffi::c_void;
        }
        CV_REG_EDI => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Edi) as *mut core::ffi::c_void;
        }
        CV_REG_EBP => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Ebp) as *mut core::ffi::c_void;
        }
        CV_REG_ESP => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Esp) as *mut core::ffi::c_void;
        }
        CV_REG_EIP => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).Eip) as *mut core::ffi::c_void;
        }

        FR0 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((0 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR1 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((1 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR2 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((2 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR3 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((3 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR4 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((4 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR5 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((5 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR6 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((6 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        FR7 => {
            *size = 10;
            return (core::ptr::addr_of_mut!((*ctx).FloatSave.RegisterArea) as *mut BYTE)
                .offset((7 * 10) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }

        CV_REG_CTRL => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.ControlWord) as *mut core::ffi::c_void;
        }
        CV_REG_STAT => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.StatusWord) as *mut core::ffi::c_void;
        }
        CV_REG_TAG => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.TagWord) as *mut core::ffi::c_void;
        }
        CV_REG_FPCS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.ErrorSelector) as *mut core::ffi::c_void;
        }
        CV_REG_FPIP => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.ErrorOffset) as *mut core::ffi::c_void;
        }
        CV_REG_FPDS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.DataSelector) as *mut core::ffi::c_void;
        }
        CV_REG_FPDO => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).FloatSave.DataOffset) as *mut core::ffi::c_void;
        }

        CV_REG_EFLAGS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).EFlags) as *mut core::ffi::c_void;
        }
        CV_REG_ES => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).SegEs) as *mut core::ffi::c_void;
        }
        CV_REG_CS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).SegCs) as *mut core::ffi::c_void;
        }
        CV_REG_SS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).SegSs) as *mut core::ffi::c_void;
        }
        CV_REG_DS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).SegDs) as *mut core::ffi::c_void;
        }
        CV_REG_FS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).SegFs) as *mut core::ffi::c_void;
        }
        CV_REG_GS => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return core::ptr::addr_of_mut!((*ctx).SegGs) as *mut core::ffi::c_void;
        }

        ER0 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((10 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER1 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((11 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER2 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((12 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER3 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((13 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER4 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((14 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER5 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((15 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER6 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((16 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        ER7 => {
            *size = 16;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset((17 * 16) as isize) as *mut BYTE as *mut core::ffi::c_void;
        }

        CV_REG_MXCSR => {
            *size = core::mem::size_of::<DWORD>() as core::ffi::c_uint;
            return (core::ptr::addr_of_mut!((*ctx).ExtendedRegisters) as *mut BYTE)
                .offset(24 as isize) as *mut BYTE as *mut core::ffi::c_void;
        }
        _ => {}
    }
    WINE_FIXME!("Unknown register %x\n", regno);
    return core::ptr::null_mut();
}

unsafe extern "C" fn i386_fetch_regname(
    mut regno: ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    match regno {
        v if v == CV_REG_EAX => return b"eax\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_EDX => return b"edx\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ECX => return b"ecx\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_EBX => return b"ebx\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ESI => return b"esi\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_EDI => return b"edi\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_EBP => return b"ebp\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ESP => return b"esp\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_EIP => return b"eip\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 0 => return b"st0\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 1 => return b"st1\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 2 => return b"st2\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 3 => return b"st3\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 4 => return b"st4\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 5 => return b"st5\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 6 => return b"st6\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ST0 + 7 => return b"st7\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_EFLAGS => return b"eflags\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_ES => return b"es\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_CS => return b"cs\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_SS => return b"ss\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_DS => return b"ds\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_FS => return b"fs\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_GS => return b"gs\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_CTRL => return b"fpControl\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_STAT => return b"fpStatus\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_TAG => return b"fpTag\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_FPCS => return b"fpCS\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_FPIP => return b"fpIP\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_FPDS => return b"fpDS\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_FPDO => return b"fpData\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 0 => return b"xmm0\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 1 => return b"xmm1\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 2 => return b"xmm2\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 3 => return b"xmm3\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 4 => return b"xmm4\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 5 => return b"xmm5\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 6 => return b"xmm6\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_XMM0 + 7 => return b"xmm7\0" as *const u8 as *const ::core::ffi::c_char,
        v if v == CV_REG_MXCSR => return b"MxCSR\0" as *const u8 as *const ::core::ffi::c_char,
        _ => {}
    }
    WINE_FIXME!("Unknown register %x\n", regno);
    return ::core::ptr::null::<::core::ffi::c_char>();
}

unsafe extern "C" fn i386_fetch_minidump_thread(dc: *mut dump_context, index: ::core::ffi::c_uint, flags: ::core::ffi::c_uint, ctx: *const CONTEXT) -> BOOL {
    if (*ctx).ContextFlags != 0 && flags & ThreadWriteInstructionWindow != 0 {
        #[cfg(target_arch = "x86")] // cpu_i386.c:688 `#ifdef __i386__`
        {
            let base: ULONG = if (*ctx).Eip <= 0x80 { 0 } else { (*ctx).Eip - 0x80 };
            minidump_add_memory_block(dc, base as ULONG64, (*ctx).Eip + 0x80 - base, 0);
        }
    }

    return TRUE;
}

unsafe extern "C" fn i386_fetch_minidump_module(
    dc: *mut dump_context,
    index: c_uint,
    flags: c_uint,
) -> BOOL {
    FALSE
}
