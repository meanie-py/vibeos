use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut cpu_x86_64: cpu = unsafe {
    cpu {
        machine: IMAGE_FILE_MACHINE_AMD64 as DWORD,
        word_size: 8 as DWORD,
        frame_regno: CV_AMD64_RSP as ::core::ffi::c_int as DWORD,
        get_addr: Some(
            x86_64_get_addr
                as unsafe extern "C" fn(HANDLE, *const CONTEXT, cpu_addr, *mut ADDRESS64) -> BOOL,
        ),
        stack_walk: Some(
            x86_64_stack_walk
                as unsafe extern "C" fn(*mut cpu_stack_walk, *mut STACKFRAME64, *mut ctx) -> BOOL,
        ),
        find_runtime_function: Some(
            x86_64_find_runtime_function
                as unsafe extern "C" fn(*mut module, DWORD64) -> *mut ::core::ffi::c_void,
        ),
        map_dwarf_register: Some(
            x86_64_map_dwarf_register
                as unsafe extern "C" fn(
                    ::core::ffi::c_uint,
                    *const module,
                    BOOL,
                ) -> ::core::ffi::c_uint,
        ),
        fetch_context_reg: Some(
            x86_64_fetch_context_reg
                as unsafe extern "C" fn(
                    *mut ctx,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_uint,
                ) -> *mut ::core::ffi::c_void,
        ),
        fetch_regname: Some(
            x86_64_fetch_regname
                as unsafe extern "C" fn(::core::ffi::c_uint) -> *const ::core::ffi::c_char,
        ),
        fetch_minidump_thread: Some(
            x86_64_fetch_minidump_thread
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *const CONTEXT,
                ) -> BOOL,
        ),
        fetch_minidump_module: Some(
            x86_64_fetch_minidump_module
                as unsafe extern "C" fn(
                    *mut dump_context,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
    }
};

pub const UWOP_PUSH_NONVOL: i32 = 0;
pub const UWOP_ALLOC_LARGE: i32 = 1;
pub const UWOP_ALLOC_SMALL: i32 = 2;
pub const UWOP_SET_FPREG: i32 = 3;
pub const UWOP_SAVE_NONVOL: i32 = 4;
pub const UWOP_SAVE_NONVOL_FAR: i32 = 5;
// DIVERGES FROM THE C: cpu_x86_64.c:36-47 numbers these with an implicit enum, giving
// SAVE_XMM128=6, _FAR=7, PUSH_MACHFRAME=8. Those are the pre-release slots (old
// UWOP_SAVE_XMM/_FAR). The shipped x64 unwind format, as our own unwinder
// (sdk/lib/rtl/amd64/unwind.c:26-34), the RtlVirtualUnwind apitest and Wine's ntdll
// unwind test all spell it, is 6=EPILOG (version-2 info), 7=SPARE, 8=SAVE_XMM128,
// 9=SAVE_XMM128_FAR, 10=PUSH_MACHFRAME. With the C's numbering, dbghelp read every real
// xmm save as "unknown code 8/9" and a machine frame as nothing at all.
pub const UWOP_EPILOG: i32 = 6;
pub const UWOP_SPARE_CODE: i32 = 7;
pub const UWOP_SAVE_XMM128: i32 = 8;
pub const UWOP_SAVE_XMM128_FAR: i32 = 9;
pub const UWOP_PUSH_MACHFRAME: i32 = 10;
pub type UNWIND_CODE_OPS = i32;

/// Wine debug channel descriptor (WINE_DEFAULT_DEBUG_CHANNEL(dbghelp)).

// cpu_x86_64.c:49-77 defines UNWIND_CODE / UNWIND_INFO ITSELF, unconditionally (they are not
// taken from winnt.h), so this is a translation of dbghelp's own types, not an SDK layout.
// C bitfields: each `BYTE x : n` pair shares one byte, allocated low bits first (clang/gcc/MSVC
// on every target we build), so `UnwindOp:4` is the low nibble and `OpInfo:4` the high one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UNWIND_CODE_u {
    pub CodeOffset: BYTE,
    /// bits 0..4: UnwindOp, bits 4..8: OpInfo
    pub UnwindOp_OpInfo: BYTE,
}
impl UNWIND_CODE_u {
    #[inline] pub fn UnwindOp(&self) -> BYTE { self.UnwindOp_OpInfo & 0x0F }
    #[inline] pub fn OpInfo(&self) -> BYTE { self.UnwindOp_OpInfo >> 4 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union UNWIND_CODE {
    pub u: UNWIND_CODE_u,
    pub FrameOffset: USHORT,
}
pub type PUNWIND_CODE = *mut UNWIND_CODE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UNWIND_INFO {
    /// bits 0..3: Version, bits 3..8: Flags
    pub VersionFlags: BYTE,
    pub SizeOfProlog: BYTE,
    pub CountOfCodes: BYTE,
    /// bits 0..4: FrameRegister, bits 4..8: FrameOffset
    pub FrameRegisterOffset: BYTE,
    pub UnwindCode: [UNWIND_CODE; 1], // actually CountOfCodes (aligned)
}
impl UNWIND_INFO {
    #[inline] pub fn Version(&self) -> BYTE { self.VersionFlags & 0x07 }
    #[inline] pub fn Flags(&self) -> BYTE { self.VersionFlags >> 3 }
    #[inline] pub fn FrameRegister(&self) -> BYTE { self.FrameRegisterOffset & 0x0F }
    #[inline] pub fn FrameOffset(&self) -> BYTE { self.FrameRegisterOffset >> 4 }
}
pub type PUNWIND_INFO = *mut UNWIND_INFO;
const _: () = assert!(::core::mem::size_of::<UNWIND_CODE>() == 2 && ::core::mem::size_of::<UNWIND_INFO>() == 6);

#[cfg(target_arch = "x86_64")] // cpu_x86_64.c:95-706 `#ifdef __x86_64__`
pub const __CurrentMode: usize = 0;
pub const __CurrentCount: usize = 1;

#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
#[repr(C)]
pub union handler_data {
    pub chain: RUNTIME_FUNCTION,
    pub handler: ULONG,
}

#[cfg(target_arch = "x86_64")]
pub const stm_start: i32 = 0;
#[cfg(target_arch = "x86_64")]
pub const stm_64bit: i32 = 1;
#[cfg(target_arch = "x86_64")]
pub const stm_done: i32 = 2;

#[cfg(target_arch = "x86_64")]
pub static reg_names: [&str; 16] = [
    "rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi",
    "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15",
];

unsafe extern "C" fn x86_64_get_addr(hThread: HANDLE, ctx: *const CONTEXT, ca: cpu_addr, addr: *mut ADDRESS64) -> BOOL {
    (*addr).Mode = AddrModeFlat;
    match ca {
        #[cfg(target_arch = "x86_64")] // cpu_x86_64.c:85 `#ifdef __x86_64__`
        cpu_addr_pc => {
            (*addr).Segment = (*ctx).SegCs;
            (*addr).Offset = (*ctx).Rip;
            return TRUE;
        }
        #[cfg(target_arch = "x86_64")] // cpu_x86_64.c:85 `#ifdef __x86_64__`
        cpu_addr_stack => {
            (*addr).Segment = (*ctx).SegSs;
            (*addr).Offset = (*ctx).Rsp;
            return TRUE;
        }
        #[cfg(target_arch = "x86_64")] // cpu_x86_64.c:85 `#ifdef __x86_64__`
        cpu_addr_frame => {
            (*addr).Segment = (*ctx).SegSs;
            (*addr).Offset = (*ctx).Rbp;
            return TRUE;
        }
        _ => {
            (*addr).Mode = (-(1 as i64)) as ADDRESS_MODE;
            return FALSE;
        }
    }
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn dump_unwind_info(
    csw: *mut cpu_stack_walk,
    base: ULONG64,
    mut function: *mut RUNTIME_FUNCTION,
) {
    let reg_name_ptrs: [*const ::core::ffi::c_char; 16] = [
        b"rax\0".as_ptr() as *const ::core::ffi::c_char,
        b"rcx\0".as_ptr() as *const ::core::ffi::c_char,
        b"rdx\0".as_ptr() as *const ::core::ffi::c_char,
        b"rbx\0".as_ptr() as *const ::core::ffi::c_char,
        b"rsp\0".as_ptr() as *const ::core::ffi::c_char,
        b"rbp\0".as_ptr() as *const ::core::ffi::c_char,
        b"rsi\0".as_ptr() as *const ::core::ffi::c_char,
        b"rdi\0".as_ptr() as *const ::core::ffi::c_char,
        b"r8\0".as_ptr() as *const ::core::ffi::c_char,
        b"r9\0".as_ptr() as *const ::core::ffi::c_char,
        b"r10\0".as_ptr() as *const ::core::ffi::c_char,
        b"r11\0".as_ptr() as *const ::core::ffi::c_char,
        b"r12\0".as_ptr() as *const ::core::ffi::c_char,
        b"r13\0".as_ptr() as *const ::core::ffi::c_char,
        b"r14\0".as_ptr() as *const ::core::ffi::c_char,
        b"r15\0".as_ptr() as *const ::core::ffi::c_char,
    ];

    let mut handler_data: handler_data = core::mem::zeroed();
    let mut buffer = [0u16;
        (core::mem::size_of::<UNWIND_INFO>()
            + 256 * core::mem::size_of::<UNWIND_CODE>()
            + 1)
            / 2];
    let mut info: *mut UNWIND_INFO = buffer.as_mut_ptr() as *mut UNWIND_INFO;
    let codes: *mut UNWIND_CODE = core::ptr::addr_of_mut!((*info).UnwindCode) as *mut UNWIND_CODE;
    let mut i: ::core::ffi::c_uint;
    let mut count: ::core::ffi::c_uint;
    let mut snext: RUNTIME_FUNCTION = core::mem::zeroed();
    let mut addr: ULONG64;

    TRACE!("**** func %x-%x\n", (*function).BeginAddress, (*function).EndAddress);
    loop {
        if ((*function).UnwindData & (1 as DWORD)) != 0 {
            if sw_read_mem(
                csw,
                base.wrapping_add((*function).UnwindData as ULONG64) as DWORD64,
                core::ptr::addr_of_mut!(snext) as *mut ::core::ffi::c_void,
                core::mem::size_of::<RUNTIME_FUNCTION>() as DWORD,
            ) == 0
            {
                TRACE!(
                    "Couldn't unwind RUNTIME_INFO at %lx\n",
                    base.wrapping_add((*function).UnwindData as ULONG64)
                );
                return;
            }
            TRACE!(
                "unwind info for function %p-%p chained to function %p-%p\n",
                (base as *mut ::core::ffi::c_char).offset((*function).BeginAddress as isize),
                (base as *mut ::core::ffi::c_char).offset((*function).EndAddress as isize),
                (base as *mut ::core::ffi::c_char).offset(snext.BeginAddress as isize),
                (base as *mut ::core::ffi::c_char).offset(snext.EndAddress as isize)
            );
            function = core::ptr::addr_of_mut!(snext);
            continue;
        }
        addr = base.wrapping_add((*function).UnwindData as ULONG64);
        if sw_read_mem(
            csw,
            addr as DWORD64,
            info as *mut ::core::ffi::c_void,
            FIELD_OFFSET!(UNWIND_INFO, UnwindCode) as DWORD,
        ) == 0
            || sw_read_mem(
                csw,
                (addr as DWORD64).wrapping_add(
                    FIELD_OFFSET!(UNWIND_INFO, UnwindCode) as DWORD64,
                ),
                codes as *mut ::core::ffi::c_void,
                ((*info).CountOfCodes as usize
                    * core::mem::size_of::<UNWIND_CODE>())
                    as DWORD,
            ) == 0
        {
            FIXME!("couldn't read memory for UNWIND_INFO at %lx\n", addr);
            return;
        }

        TRACE!(
            "unwind info at %p flags %x prolog 0x%x bytes function %p-%p\n",
            addr as *mut ::core::ffi::c_char,
            (*info).Flags() as ::core::ffi::c_int,
            (*info).SizeOfProlog as ::core::ffi::c_int,
            (base as *mut ::core::ffi::c_char).offset((*function).BeginAddress as isize),
            (base as *mut ::core::ffi::c_char).offset((*function).EndAddress as isize)
        );

        if (*info).FrameRegister() != 0 {
            TRACE!(
                "    frame register %s offset 0x%x(%%rsp)\n",
                reg_name_ptrs[(*info).FrameRegister() as usize],
                (*info).FrameOffset() as ::core::ffi::c_int * 16
            );
        }

        i = 0;
        while i < (*info).CountOfCodes as ::core::ffi::c_uint {
            TRACE!(
                "    0x%x: ",
                (*codes.offset(i as isize)).u.CodeOffset as ::core::ffi::c_int
            );
            match (*codes.offset(i as isize)).u.UnwindOp() as ::core::ffi::c_int {
                UWOP_PUSH_NONVOL => {
                    TRACE!(
                        "pushq %%%s\n",
                        reg_name_ptrs[(*codes.offset(i as isize)).u.OpInfo() as usize]
                    );
                }
                UWOP_ALLOC_LARGE => {
                    if (*codes.offset(i as isize)).u.OpInfo() != 0 {
                        count = *(codes.offset(i.wrapping_add(1) as isize)
                            as *mut DWORD) as ::core::ffi::c_uint;
                        i = i.wrapping_add(2);
                    } else {
                        count = *(codes.offset(i.wrapping_add(1) as isize)
                            as *mut USHORT) as ::core::ffi::c_uint
                            * 8;
                        i = i.wrapping_add(1);
                    }
                    TRACE!("subq $0x%x,%%rsp\n", count);
                }
                UWOP_ALLOC_SMALL => {
                    count = (((*codes.offset(i as isize)).u.OpInfo() as ::core::ffi::c_uint
                        + 1)
                        * 8) as ::core::ffi::c_uint;
                    TRACE!("subq $0x%x,%%rsp\n", count);
                }
                UWOP_SET_FPREG => {
                    TRACE!(
                        "leaq 0x%x(%%rsp),%s\n",
                        (*info).FrameOffset() as ::core::ffi::c_int * 16,
                        reg_name_ptrs[(*info).FrameRegister() as usize]
                    );
                }
                UWOP_SAVE_NONVOL => {
                    count = *(codes.offset(i.wrapping_add(1) as isize)
                        as *mut USHORT) as ::core::ffi::c_uint
                        * 8;
                    TRACE!(
                        "movq %%%s,0x%x(%%rsp)\n",
                        reg_name_ptrs[(*codes.offset(i as isize)).u.OpInfo() as usize],
                        count
                    );
                    i = i.wrapping_add(1);
                }
                UWOP_SAVE_NONVOL_FAR => {
                    count = *(codes.offset(i.wrapping_add(1) as isize)
                        as *mut DWORD) as ::core::ffi::c_uint;
                    TRACE!(
                        "movq %%%s,0x%x(%%rsp)\n",
                        reg_name_ptrs[(*codes.offset(i as isize)).u.OpInfo() as usize],
                        count
                    );
                    i = i.wrapping_add(2);
                }
                UWOP_SAVE_XMM128 => {
                    count = *(codes.offset(i.wrapping_add(1) as isize)
                        as *mut USHORT) as ::core::ffi::c_uint
                        * 16;
                    TRACE!(
                        "movaps %%xmm%u,0x%x(%%rsp)\n",
                        (*codes.offset(i as isize)).u.OpInfo() as ::core::ffi::c_int,
                        count
                    );
                    i = i.wrapping_add(1);
                }
                UWOP_SAVE_XMM128_FAR => {
                    count = *(codes.offset(i.wrapping_add(1) as isize)
                        as *mut DWORD) as ::core::ffi::c_uint;
                    TRACE!(
                        "movaps %%xmm%u,0x%x(%%rsp)\n",
                        (*codes.offset(i as isize)).u.OpInfo() as ::core::ffi::c_int,
                        count
                    );
                    i = i.wrapping_add(2);
                }
                UWOP_PUSH_MACHFRAME => {
                    TRACE!(
                        "PUSH_MACHFRAME %u\n",
                        (*codes.offset(i as isize)).u.OpInfo() as ::core::ffi::c_int
                    );
                }
                UWOP_EPILOG | UWOP_SPARE_CODE => {
                    let op = (*codes.offset(i as isize)).u.UnwindOp() as ::core::ffi::c_int;
                    TRACE!("%s\n", if op == UWOP_EPILOG { c"EPILOG".as_ptr() } else { c"SPARE".as_ptr() });
                    i = i.wrapping_add((get_opcode_size(*codes.offset(i as isize)) - 1) as ::core::ffi::c_uint);
                }
                _ => {
                    FIXME!(
                        "unknown code %u\n",
                        (*codes.offset(i as isize)).u.UnwindOp() as ::core::ffi::c_int
                    );
                }
            }
            i = i.wrapping_add(1);
        }

        addr = addr.wrapping_add(
            FIELD_OFFSET!(UNWIND_INFO, UnwindCode) as ULONG64
                + ((((*info).CountOfCodes as ULONG64 + 1)
                    & !(1 as ULONG64))
                    * core::mem::size_of::<UNWIND_CODE>() as ULONG64),
        );
        if ((*info).Flags() as ::core::ffi::c_int & (UNW_FLAG_CHAININFO as ::core::ffi::c_int))
            != 0
        {
            if sw_read_mem(
                csw,
                addr as DWORD64,
                core::ptr::addr_of_mut!(handler_data) as *mut ::core::ffi::c_void,
                core::mem::size_of::<RUNTIME_FUNCTION>() as DWORD,
            ) == 0
            {
                FIXME!("couldn't read memory for handler_data.chain\n");
                return;
            }
            TRACE!(
                "    chained to function %p-%p\n",
                (base as *mut ::core::ffi::c_char).offset(handler_data.chain.BeginAddress as isize),
                (base as *mut ::core::ffi::c_char).offset(handler_data.chain.EndAddress as isize)
            );
            function = core::ptr::addr_of_mut!(handler_data.chain);
            continue;
        }
        if ((*info).Flags() as ::core::ffi::c_int
            & ((UNW_FLAG_EHANDLER | UNW_FLAG_UHANDLER) as ::core::ffi::c_int))
            != 0
        {
            if sw_read_mem(
                csw,
                addr as DWORD64,
                core::ptr::addr_of_mut!(handler_data) as *mut ::core::ffi::c_void,
                core::mem::size_of::<ULONG>() as DWORD,
            ) == 0
            {
                FIXME!("couldn't read memory for handler_data.handler\n");
                return;
            }
            TRACE!(
                "    handler %p data at %p\n",
                (base as *mut ::core::ffi::c_char).offset(handler_data.handler as isize),
                (addr as *mut ::core::ffi::c_char)
                    .offset(core::mem::size_of::<ULONG>() as isize)
            );
        }
        break;
    }
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn get_int_reg(context: *mut CONTEXT, reg: i32) -> DWORD64 {
    return *(&raw mut (*context).Rax).offset(reg as isize);
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn set_int_reg(context: *mut CONTEXT, reg: i32, val: DWORD64) {
    *(core::ptr::addr_of_mut!((*context).Rax) as *mut DWORD64).offset(reg as isize) = val;
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn set_float_reg(context: *mut CONTEXT, reg: i32, val: M128A) {
    *(core::ptr::addr_of_mut!((*context).__bindgen_anon_1.__bindgen_anon_1.Xmm0)).offset(reg as isize) = val;
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn get_opcode_size(op: UNWIND_CODE) -> ::core::ffi::c_int {
    match op.u.UnwindOp() as ::core::ffi::c_int {
        UWOP_ALLOC_LARGE => {
            return 2 as ::core::ffi::c_int
                + (op.u.OpInfo() as ::core::ffi::c_int != 0) as ::core::ffi::c_int;
        }
        UWOP_SAVE_NONVOL | UWOP_SAVE_XMM128 => return 2 as ::core::ffi::c_int,
        UWOP_SAVE_NONVOL_FAR | UWOP_SAVE_XMM128_FAR => return 3 as ::core::ffi::c_int,
        // Slot counts as rtl's UnwindOpExtraSlotTable (+1 for the code itself).
        UWOP_EPILOG => return 2 as ::core::ffi::c_int,
        UWOP_SPARE_CODE => return 3 as ::core::ffi::c_int,
        _ => return 1 as ::core::ffi::c_int,
    }
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn is_inside_epilog(
    mut csw: *mut cpu_stack_walk,
    mut pc: DWORD64,
    mut base: DWORD64,
    function: *const RUNTIME_FUNCTION,
) -> BOOL {
    let mut op0: BYTE = 0;
    let mut op1: BYTE = 0;
    let mut op2: BYTE = 0;
    let mut val32: LONG = 0;

    if sw_read_mem(csw, pc, core::ptr::addr_of_mut!(op0) as *mut core::ffi::c_void, 1) == 0 {
        return FALSE;
    }

    /* add or lea must be the first instruction, and it must have a rex.W prefix */
    if ((op0 as i32) & 0xf8) == 0x48 {
        if sw_read_mem(csw, pc.wrapping_add(1), core::ptr::addr_of_mut!(op1) as *mut core::ffi::c_void, 1) == 0 {
            return FALSE;
        }
        if sw_read_mem(csw, pc.wrapping_add(2), core::ptr::addr_of_mut!(op2) as *mut core::ffi::c_void, 1) == 0 {
            return FALSE;
        }
        match op1 as i32 {
            0x81 => {
                /* add $nnnn,%rsp */
                if op0 as i32 == 0x48 && op2 as i32 == 0xc4 {
                    pc = pc.wrapping_add(7);
                } else {
                    return FALSE;
                }
            }
            0x83 => {
                /* add $n,%rsp */
                if op0 as i32 == 0x48 && op2 as i32 == 0xc4 {
                    pc = pc.wrapping_add(4);
                } else {
                    return FALSE;
                }
            }
            0x8d => {
                /* lea n(reg),%rsp */
                if ((op0 as i32) & 0x06) != 0 {
                    return FALSE; /* rex.RX must be cleared */
                }
                if ((((op2 as i32) >> 3) & 7)) != 4 {
                    return FALSE; /* dest reg mus be %rsp */
                }
                if ((op2 as i32) & 7) == 4 {
                    return FALSE; /* no SIB byte allowed */
                }
                if ((op2 as i32) >> 6) == 1 {
                    /* 8-bit offset */
                    pc = pc.wrapping_add(4);
                } else if ((op2 as i32) >> 6) == 2 {
                    /* 32-bit offset */
                    pc = pc.wrapping_add(7);
                } else {
                    return FALSE;
                }
            }
            _ => {}
        }
    }

    /* now check for various pop instructions */
    loop {
        if sw_read_mem(csw, pc, core::ptr::addr_of_mut!(op0) as *mut core::ffi::c_void, 1) == 0 {
            return FALSE;
        }
        if ((op0 as i32) & 0xf0) == 0x40 {
            /* rex prefix */
            pc = pc.wrapping_add(1);
            if sw_read_mem(csw, pc, core::ptr::addr_of_mut!(op0) as *mut core::ffi::c_void, 1) == 0 {
                return FALSE;
            }
        }

        match op0 as i32 {
            0x58
            | 0x59
            | 0x5a
            | 0x5b
            | 0x5c
            | 0x5d
            | 0x5e
            | 0x5f => {
                /* pop %reg */
                pc = pc.wrapping_add(1);
                continue;
            }
            0xc2 | 0xc3 => {
                /* ret $nn / ret */
                return TRUE;
            }
            0xe9 => {
                /* jmp nnnn */
                if sw_read_mem(csw, pc.wrapping_add(1), core::ptr::addr_of_mut!(val32) as *mut core::ffi::c_void, core::mem::size_of::<LONG>() as DWORD) == 0 {
                    return FALSE;
                }
                pc = pc.wrapping_add((5 + val32) as DWORD64);
                if pc.wrapping_sub(base) >= (*function).BeginAddress as DWORD64
                    && pc.wrapping_sub(base) < (*function).EndAddress as DWORD64
                {
                    continue;
                }
            }
            0xeb => {
                /* jmp n */
                if sw_read_mem(csw, pc.wrapping_add(1), core::ptr::addr_of_mut!(op1) as *mut core::ffi::c_void, 1) == 0 {
                    return FALSE;
                }
                pc = pc.wrapping_add((2 + (op1 as i8) as i32) as DWORD64);
                if pc.wrapping_sub(base) >= (*function).BeginAddress as DWORD64
                    && pc.wrapping_sub(base) < (*function).EndAddress as DWORD64
                {
                    continue;
                }
            }
            0xf3 => {
                /* rep; ret (for amd64 prediction bug) */
                if sw_read_mem(csw, pc.wrapping_add(1), core::ptr::addr_of_mut!(op1) as *mut core::ffi::c_void, 1) == 0 {
                    return FALSE;
                }
                return (op1 as i32 == 0xc3) as BOOL;
            }
            _ => {}
        }
        return FALSE;
    }
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn interpret_epilog(
    mut csw: *mut cpu_stack_walk,
    mut pc: ULONG64,
    mut context: *mut CONTEXT,
) -> BOOL {
    let mut insn: BYTE = 0;
    let mut val8: BYTE = 0;
    let mut val16: WORD = 0;
    let mut val32: LONG = 0;
    let mut val64: DWORD64 = 0;

    loop {
        let mut rex: BYTE = 0;

        if sw_read_mem(
            csw,
            pc,
            core::ptr::addr_of_mut!(insn) as *mut core::ffi::c_void,
            1,
        ) == 0
        {
            return FALSE;
        }
        if (insn & 0xf0) == 0x40 {
            rex = insn & 0x0f; /* rex prefix */
            pc = pc.wrapping_add(1);
            if sw_read_mem(
                csw,
                pc,
                core::ptr::addr_of_mut!(insn) as *mut core::ffi::c_void,
                1,
            ) == 0
            {
                return FALSE;
            }
        }

        match insn {
            0x58
            | 0x59
            | 0x5a
            | 0x5b
            | 0x5c
            | 0x5d
            | 0x5e
            | 0x5f => {
                /* pop %reg */
                if sw_read_mem(
                    csw,
                    (*context).Rsp,
                    core::ptr::addr_of_mut!(val64) as *mut core::ffi::c_void,
                    core::mem::size_of::<DWORD64>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                set_int_reg(
                    context,
                    insn as i32 - 0x58
                        + (rex as i32 & 1) * 8,
                    val64,
                );
                (*context).Rsp = (*context)
                    .Rsp
                    .wrapping_add(core::mem::size_of::<ULONG64>() as DWORD64);
                pc = pc.wrapping_add(1);
                continue;
            }
            0x81 => {
                /* add $nnnn,%rsp */
                if sw_read_mem(
                    csw,
                    pc.wrapping_add(2),
                    core::ptr::addr_of_mut!(val32) as *mut core::ffi::c_void,
                    core::mem::size_of::<LONG>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                (*context).Rsp = (*context).Rsp.wrapping_add(val32 as DWORD64);
                pc = pc.wrapping_add(
                    (2 + core::mem::size_of::<LONG>()) as ULONG64,
                );
                continue;
            }
            0x83 => {
                /* add $n,%rsp */
                if sw_read_mem(
                    csw,
                    pc.wrapping_add(2),
                    core::ptr::addr_of_mut!(val8) as *mut core::ffi::c_void,
                    core::mem::size_of::<BYTE>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                (*context).Rsp = (*context).Rsp.wrapping_add(val8 as i8 as DWORD64);
                pc = pc.wrapping_add(3);
                continue;
            }
            0x8d => {
                if sw_read_mem(
                    csw,
                    pc.wrapping_add(1),
                    core::ptr::addr_of_mut!(insn) as *mut core::ffi::c_void,
                    core::mem::size_of::<BYTE>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                if (insn >> 6) == 1 {
                    /* lea n(reg),%rsp */
                    if sw_read_mem(
                        csw,
                        pc.wrapping_add(2),
                        core::ptr::addr_of_mut!(val8) as *mut core::ffi::c_void,
                        core::mem::size_of::<BYTE>() as DWORD,
                    ) == 0
                    {
                        return FALSE;
                    }
                    (*context).Rsp = get_int_reg(
                        context,
                        (insn & 7) as i32
                            + (rex & 1) as i32 * 8,
                    )
                    .wrapping_add(val8 as i8 as ULONG64);
                    pc = pc.wrapping_add(3);
                } else {
                    /* lea nnnn(reg),%rsp */
                    if sw_read_mem(
                        csw,
                        pc.wrapping_add(2),
                        core::ptr::addr_of_mut!(val32) as *mut core::ffi::c_void,
                        core::mem::size_of::<LONG>() as DWORD,
                    ) == 0
                    {
                        return FALSE;
                    }
                    (*context).Rsp = get_int_reg(
                        context,
                        (insn & 7) as i32
                            + (rex & 1) as i32 * 8,
                    )
                    .wrapping_add(val32 as ULONG64);
                    pc = pc.wrapping_add(
                        (2 + core::mem::size_of::<LONG>()) as ULONG64,
                    );
                }
                continue;
            }
            0xc2 => {
                /* ret $nn */
                if sw_read_mem(
                    csw,
                    (*context).Rsp,
                    core::ptr::addr_of_mut!(val64) as *mut core::ffi::c_void,
                    core::mem::size_of::<DWORD64>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                if sw_read_mem(
                    csw,
                    pc.wrapping_add(1),
                    core::ptr::addr_of_mut!(val16) as *mut core::ffi::c_void,
                    core::mem::size_of::<WORD>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                (*context).Rip = val64;
                (*context).Rsp = (*context).Rsp.wrapping_add(
                    (core::mem::size_of::<ULONG64>() + val16 as usize) as DWORD64,
                );
                return TRUE;
            }
            0xc3 | 0xf3 => {
                /* ret / rep; ret */
                if sw_read_mem(
                    csw,
                    (*context).Rsp,
                    core::ptr::addr_of_mut!(val64) as *mut core::ffi::c_void,
                    core::mem::size_of::<DWORD64>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                (*context).Rip = val64;
                (*context).Rsp = (*context)
                    .Rsp
                    .wrapping_add(core::mem::size_of::<ULONG64>() as DWORD64);
                return TRUE;
            }
            0xe9 => {
                /* jmp nnnn */
                if sw_read_mem(
                    csw,
                    pc.wrapping_add(1),
                    core::ptr::addr_of_mut!(val32) as *mut core::ffi::c_void,
                    core::mem::size_of::<LONG>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                pc = pc.wrapping_add((5 + val32) as ULONG64);
                continue;
            }
            0xeb => {
                /* jmp n */
                if sw_read_mem(
                    csw,
                    pc.wrapping_add(1),
                    core::ptr::addr_of_mut!(val8) as *mut core::ffi::c_void,
                    core::mem::size_of::<BYTE>() as DWORD,
                ) == 0
                {
                    return FALSE;
                }
                pc = pc.wrapping_add(
                    (2 + val8 as i8 as i32) as ULONG64,
                );
                continue;
            }
            _ => {}
        }

        FIXME!("unsupported insn %x\n", insn as i32);
        return FALSE;
    }
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn default_unwind(csw: *mut cpu_stack_walk, context: *mut CONTEXT) -> BOOL {
    if sw_read_mem(
        csw,
        (*context).Rsp,
        core::ptr::addr_of_mut!((*context).Rip) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD64>() as DWORD,
    ) == 0
    {
        WARN!(
            "Cannot read new frame offset %s\n",
            wine_dbgstr_longlong((*context).Rsp)
        );
        return FALSE as BOOL;
    }
    (*context).Rsp = (*context)
        .Rsp
        .wrapping_add(core::mem::size_of::<DWORD64>() as DWORD64);
    return TRUE as BOOL;
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn interpret_function_table_entry(
    mut csw: *mut cpu_stack_walk,
    mut context: *mut CONTEXT,
    mut function: *mut RUNTIME_FUNCTION,
    mut base: DWORD64,
) -> BOOL {
    let mut buffer = [0 as ::core::ffi::c_char; ::core::mem::size_of::<UNWIND_INFO>() + 256 * ::core::mem::size_of::<UNWIND_CODE>()];
    let mut info: *mut UNWIND_INFO = &raw mut buffer as *mut ::core::ffi::c_char as *mut UNWIND_INFO;
    let mut i: ::core::ffi::c_uint = 0;
    let mut newframe: DWORD64 = 0;
    let mut prolog_offset: DWORD64 = 0;
    let mut off: DWORD64 = 0;
    let mut value: DWORD64 = 0;
    let mut floatvalue: M128A = ::core::mem::zeroed::<M128A>();
    let mut handler_data: handler_data = ::core::mem::zeroed::<handler_data>();

    /* FIXME: we have some assumptions here */
    assert!(!context.is_null());
    dump_unwind_info(csw, sw_module_base(csw, (*context).Rip) as ULONG64, function);
    newframe = (*context).Rsp;
    loop {
        if sw_read_mem(
            csw,
            base.wrapping_add((*function).UnwindData as DWORD64),
            info as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<UNWIND_INFO>() as DWORD,
        ) == 0
            || sw_read_mem(
                csw,
                base.wrapping_add((*function).UnwindData as DWORD64)
                    .wrapping_add(::core::mem::offset_of!(UNWIND_INFO, UnwindCode) as DWORD64),
                &raw mut (*info).UnwindCode as *mut UNWIND_CODE as *mut ::core::ffi::c_void,
                ((*info).CountOfCodes as usize)
                    .wrapping_mul(::core::mem::size_of::<UNWIND_CODE>() as usize)
                    as DWORD,
            ) == 0
        {
            WARN!("Couldn't read unwind_code at %lx\n", base.wrapping_add((*function).UnwindData as DWORD64));
            return FALSE;
        }

        if (*info).Version() as ::core::ffi::c_int != 1 {
            WARN!(
                "unknown unwind info version %u at %lx\n",
                (*info).Version() as ::core::ffi::c_int,
                base.wrapping_add((*function).UnwindData as DWORD64)
            );
            return FALSE;
        }

        if (*info).FrameRegister() != 0 {
            newframe = get_int_reg(context, (*info).FrameRegister() as ::core::ffi::c_int)
                .wrapping_sub(
                    (((*info).FrameOffset() as ::core::ffi::c_int) * 16) as ULONG64,
                ) as DWORD64;
        }

        /* check if in prolog */
        if (*context).Rip >= base.wrapping_add((*function).BeginAddress as DWORD64)
            && (*context).Rip
                < base
                    .wrapping_add((*function).BeginAddress as DWORD64)
                    .wrapping_add((*info).SizeOfProlog as DWORD64)
        {
            prolog_offset = (*context)
                .Rip
                .wrapping_sub(base)
                .wrapping_sub((*function).BeginAddress as DWORD64);
        } else {
            prolog_offset = !(0 as DWORD64);
            if is_inside_epilog(csw, (*context).Rip, base, function as *const RUNTIME_FUNCTION) != 0 {
                interpret_epilog(csw, (*context).Rip as ULONG64, context);
                return TRUE;
            }
        }

        let codes: *mut UNWIND_CODE = &raw mut (*info).UnwindCode as *mut UNWIND_CODE;

        i = 0;
        while i < (*info).CountOfCodes as ::core::ffi::c_uint {
            'body: {
                if prolog_offset < (*codes.add(i as usize)).u.CodeOffset as DWORD64 {
                    break 'body; /* skip it */
                }

                match (*codes.add(i as usize)).u.UnwindOp() as ::core::ffi::c_int {
                    UWOP_PUSH_NONVOL => {
                        /* pushq %reg */
                        if sw_read_mem(
                            csw,
                            (*context).Rsp,
                            &raw mut value as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<DWORD64>() as DWORD,
                        ) == 0
                        {
                            return FALSE;
                        }
                        set_int_reg(
                            context,
                            (*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int,
                            value as ULONG64,
                        );
                        (*context).Rsp = (*context)
                            .Rsp
                            .wrapping_add(::core::mem::size_of::<ULONG64>() as DWORD64);
                    }
                    UWOP_ALLOC_LARGE => {
                        /* subq $nn,%rsp */
                        if (*codes.add(i as usize)).u.OpInfo() != 0 {
                            (*context).Rsp = (*context).Rsp.wrapping_add(
                                *(codes.add((i + 1 as ::core::ffi::c_uint) as usize)
                                    as *mut DWORD) as DWORD64,
                            );
                        } else {
                            (*context).Rsp = (*context).Rsp.wrapping_add(
                                ((*(codes.add((i + 1 as ::core::ffi::c_uint) as usize)
                                    as *mut USHORT)) as ::core::ffi::c_int
                                    * 8) as DWORD64,
                            );
                        }
                    }
                    UWOP_ALLOC_SMALL => {
                        /* subq $n,%rsp */
                        (*context).Rsp = (*context).Rsp.wrapping_add(
                            ((((*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int)
                                + 1)
                                * 8) as DWORD64,
                        );
                    }
                    UWOP_SET_FPREG => {
                        /* leaq nn(%rsp),%framereg */
                        (*context).Rsp = newframe;
                    }
                    UWOP_SAVE_NONVOL => {
                        /* movq %reg,n(%rsp) */
                        off = newframe.wrapping_add(
                            ((*(codes.add((i + 1 as ::core::ffi::c_uint) as usize)
                                as *mut USHORT)) as ::core::ffi::c_int
                                * 8) as DWORD64,
                        );
                        if sw_read_mem(
                            csw,
                            off,
                            &raw mut value as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<DWORD64>() as DWORD,
                        ) == 0
                        {
                            return FALSE;
                        }
                        set_int_reg(
                            context,
                            (*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int,
                            value as ULONG64,
                        );
                    }
                    UWOP_SAVE_NONVOL_FAR => {
                        /* movq %reg,nn(%rsp) */
                        off = newframe.wrapping_add(
                            *(codes.add((i + 1 as ::core::ffi::c_uint) as usize)
                                as *mut DWORD) as DWORD64,
                        );
                        if sw_read_mem(
                            csw,
                            off,
                            &raw mut value as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<DWORD64>() as DWORD,
                        ) == 0
                        {
                            return FALSE;
                        }
                        set_int_reg(
                            context,
                            (*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int,
                            value as ULONG64,
                        );
                    }
                    UWOP_SAVE_XMM128 => {
                        /* movaps %xmmreg,n(%rsp) */
                        off = newframe.wrapping_add(
                            ((*(codes.add((i + 1 as ::core::ffi::c_uint) as usize)
                                as *mut USHORT)) as ::core::ffi::c_int
                                * 16) as DWORD64,
                        );
                        if sw_read_mem(
                            csw,
                            off,
                            &raw mut floatvalue as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<M128A>() as DWORD,
                        ) == 0
                        {
                            return FALSE;
                        }
                        set_float_reg(
                            context,
                            (*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int,
                            floatvalue,
                        );
                    }
                    UWOP_SAVE_XMM128_FAR => {
                        /* movaps %xmmreg,nn(%rsp) */
                        off = newframe.wrapping_add(
                            *(codes.add((i + 1 as ::core::ffi::c_uint) as usize)
                                as *mut DWORD) as DWORD64,
                        );
                        if sw_read_mem(
                            csw,
                            off,
                            &raw mut floatvalue as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<M128A>() as DWORD,
                        ) == 0
                        {
                            return FALSE;
                        }
                        set_float_reg(
                            context,
                            (*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int,
                            floatvalue,
                        );
                    }
                    UWOP_PUSH_MACHFRAME => {
                        FIXME!(
                            "PUSH_MACHFRAME %u\n",
                            (*codes.add(i as usize)).u.OpInfo() as ::core::ffi::c_int
                        );
                    }
                    // Epilog descriptors say nothing about undoing the prolog; the
                    // epilog itself is recognised by is_inside_epilog.
                    UWOP_EPILOG | UWOP_SPARE_CODE => {}
                    _ => {
                        FIXME!(
                            "unknown code %u\n",
                            (*codes.add(i as usize)).u.UnwindOp() as ::core::ffi::c_int
                        );
                    }
                }
            }
            i = i.wrapping_add(get_opcode_size(*codes.add(i as usize)) as ::core::ffi::c_uint);
        }

        if ((*info).Flags() as ::core::ffi::c_int & UNW_FLAG_CHAININFO as ::core::ffi::c_int) == 0 {
            break;
        }
        if sw_read_mem(
            csw,
            base.wrapping_add((*function).UnwindData as DWORD64)
                .wrapping_add(::core::mem::offset_of!(UNWIND_INFO, UnwindCode) as DWORD64)
                .wrapping_add(
                    ((((*info).CountOfCodes as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        & !(1 as ::core::ffi::c_int)) as DWORD64)
                        .wrapping_mul(::core::mem::size_of::<UNWIND_CODE>() as DWORD64),
                ),
            &raw mut handler_data as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<handler_data>() as DWORD,
        ) == 0
        {
            return FALSE;
        }
        function = &raw mut handler_data.chain; /* restart with the chained info */
    }
    return default_unwind(csw, context);
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn fetch_next_frame(csw: *mut cpu_stack_walk, pcontext: *mut ctx, curr_pc: DWORD_PTR, prtf: *mut *mut ::core::ffi::c_void) -> BOOL {
    let mut cfa: DWORD64 = 0;
    let mut rtf: *mut RUNTIME_FUNCTION = core::ptr::null_mut();
    let mut base: DWORD64 = 0;
    let context: *mut CONTEXT = core::ptr::addr_of_mut!((*pcontext).ctx);

    if curr_pc == 0 || { base = sw_module_base(csw, curr_pc as DWORD64); base == 0 } {
        return FALSE;
    }
    rtf = sw_table_access(csw, curr_pc as DWORD64) as *mut RUNTIME_FUNCTION;
    if !prtf.is_null() {
        *prtf = rtf as *mut ::core::ffi::c_void;
    }
    if !rtf.is_null() {
        return interpret_function_table_entry(csw, context, rtf, base);
    } else if dwarf2_virtual_unwind(csw, curr_pc as DWORD64, pcontext, core::ptr::addr_of_mut!(cfa)) != 0 {
        (*context).Rsp = cfa;
        TRACE!("next function rip=%016lx\n", (*context).Rip);
        TRACE!("  rax=%016lx rbx=%016lx rcx=%016lx rdx=%016lx\n",
              (*context).Rax, (*context).Rbx, (*context).Rcx, (*context).Rdx);
        TRACE!("  rsi=%016lx rdi=%016lx rbp=%016lx rsp=%016lx\n",
              (*context).Rsi, (*context).Rdi, (*context).Rbp, (*context).Rsp);
        TRACE!("   r8=%016lx  r9=%016lx r10=%016lx r11=%016lx\n",
              (*context).R8, (*context).R9, (*context).R10, (*context).R11);
        TRACE!("  r12=%016lx r13=%016lx r14=%016lx r15=%016lx\n",
              (*context).R12, (*context).R13, (*context).R14, (*context).R15);
        return TRUE;
    } else {
        return default_unwind(csw, context);
    };
}

#[cfg(target_arch = "x86_64")]
unsafe extern "C" fn x86_64_stack_walk(csw: *mut cpu_stack_walk, frame: *mut STACKFRAME64, context: *mut ctx) -> BOOL {
    let mut deltapc: u32 = if (*frame).Reserved[1] <= 1 { 0 as u32 } else { 1 as u32 };

    /* sanity check: `curr_mode >= stm_done` (curr_mode is Reserved[0], curr_count Reserved[1]).
     * This read `>= FALSE`, which every mode satisfies, so StackWalk64 failed on its first
     * call on amd64 and no x64 stack ever walked. */
    if (*frame).Reserved[0] >= stm_done as u64 {
        return FALSE;
    }
    assert!((*csw).is32 == 0);

    'done_err: {
        if (*frame).Reserved[0] == stm_start as u64 {
            if (*frame).AddrPC.Mode == AddrModeFlat && (*frame).AddrFrame.Mode != AddrModeFlat {
                WARN!("Bad AddrPC.Mode / AddrFrame.Mode combination\n");
                break 'done_err;
            }

            /* Init done */
            (*frame).Reserved[0] = stm_64bit as u64;
            (*frame).AddrReturn.Mode = AddrModeFlat;
            (*frame).AddrStack.Mode = AddrModeFlat;
            /* don't set up AddrStack on first call. Either the caller has set it up, or
             * we will get it in the next frame
             */
            memset(
                core::ptr::addr_of_mut!((*frame).AddrBStore) as *mut ::core::ffi::c_void,
                0,
                core::mem::size_of::<ADDRESS64>(),
            );
        } else {
            if (*context).ctx.Rsp != (*frame).AddrStack.Offset {
                FIXME!("inconsistent Stack Pointer\n");
            }
            if (*context).ctx.Rip != (*frame).AddrPC.Offset {
                FIXME!("inconsistent Instruction Pointer\n");
            }

            if (*frame).AddrReturn.Offset == 0 {
                break 'done_err;
            }
            if (fetch_next_frame(
                csw,
                context,
                (*frame).AddrPC.Offset - deltapc as u64,
                core::ptr::addr_of_mut!((*frame).FuncTableEntry) as *mut *mut ::core::ffi::c_void,
            )) == 0
            {
                break 'done_err;
            }
            deltapc = 1 as u32;
        }

        memset(
            core::ptr::addr_of_mut!((*frame).Params) as *mut ::core::ffi::c_void,
            0,
            core::mem::size_of::<[DWORD64; 4]>(),
        );

        /* set frame information */
        (*frame).AddrStack.Offset = (*context).ctx.Rsp;
        (*frame).AddrFrame.Offset = (*context).ctx.Rbp;
        (*frame).AddrPC.Offset = (*context).ctx.Rip;
        if (1) != 0 {
            let mut newctx: ctx = *context;

            if fetch_next_frame(
                csw,
                core::ptr::addr_of_mut!(newctx),
                (*frame).AddrPC.Offset - deltapc as u64,
                core::ptr::null_mut(),
            ) == 0
            {
                /*
                 * The current frame is valid, but there is no parent frame to
                 * report (end-of-stack). Return this frame and terminate the walk
                 * on the next call, which matches Windows-observed behavior.
                 */
                (*frame).AddrReturn.Mode = AddrModeFlat;
                (*frame).AddrReturn.Offset = 0;
            } else {
                (*frame).AddrReturn.Mode = AddrModeFlat;
                (*frame).AddrReturn.Offset = newctx.ctx.Rip;
            }
        }

        (*frame).Far = TRUE;
        (*frame).Virtual = TRUE;
        (*frame).Reserved[1] += 1;

        return TRUE;
    }
    /* done_err: */
    (*frame).Reserved[0] = stm_done as u64;
    return FALSE;
}

// cpu_x86_64.c:700-706, the `#else` arm: no x86_64 unwinder off x86_64.
#[cfg(not(target_arch = "x86_64"))]
unsafe extern "C" fn x86_64_stack_walk(_csw: *mut cpu_stack_walk, _frame: *mut STACKFRAME64, _context: *mut ctx) -> BOOL {
    return FALSE;
}

unsafe extern "C" fn x86_64_find_runtime_function(
    mut module: *mut module,
    mut addr: DWORD64,
) -> *mut ::core::ffi::c_void {
    #[cfg(target_arch = "x86_64")] // cpu_x86_64.c:710 `#ifdef __x86_64__`
    {
    let mut rtf: *mut RUNTIME_FUNCTION;
    let mut size: ULONG = 0;
    let mut min: i32;
    let mut max: i32;

    rtf = pe_map_directory(module, IMAGE_DIRECTORY_ENTRY_EXCEPTION as ::core::ffi::c_int, core::ptr::addr_of_mut!(size)) as *mut RUNTIME_FUNCTION;
    if !rtf.is_null() {
        min = 0;
        max = (size as usize / core::mem::size_of::<RUNTIME_FUNCTION>()) as i32;
        while min <= max {
            let pos: i32 = (min + max) / 2;
            if addr < (*module).module.BaseOfImage + (*rtf.offset(pos as isize)).BeginAddress as DWORD64 {
                max = pos - 1;
            } else if addr >= (*module).module.BaseOfImage + (*rtf.offset(pos as isize)).EndAddress as DWORD64 {
                min = pos + 1;
            } else {
                rtf = rtf.offset(pos as isize);
                while ((*rtf).UnwindData & 1) != 0 {
                    /* follow chained entry */
                    FIXME!("RunTime_Function outside IMAGE_DIRECTORY_ENTRY_EXCEPTION unimplemented yet!\n");
                    return core::ptr::null_mut();
                    /* we need to read into the other process */
                    /* rtf = (RUNTIME_FUNCTION*)(module->module.BaseOfImage + (rtf->UnwindData & ~1)); */
                }
                return rtf as *mut ::core::ffi::c_void;
            }
        }
    }
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn x86_64_map_dwarf_register(
    mut regno: ::core::ffi::c_uint,
    mut module: *const module,
    mut eh_frame: BOOL,
) -> ::core::ffi::c_uint {
    let mut reg: ::core::ffi::c_uint = 0;
    if regno >= 17 as ::core::ffi::c_uint && regno <= 24 as ::core::ffi::c_uint {
        reg = (CV_AMD64_XMM0 as ::core::ffi::c_uint)
            .wrapping_add(regno)
            .wrapping_sub(17 as ::core::ffi::c_uint);
    } else if regno >= 25 as ::core::ffi::c_uint && regno <= 32 as ::core::ffi::c_uint {
        reg = (CV_AMD64_XMM8 as ::core::ffi::c_uint)
            .wrapping_add(regno)
            .wrapping_sub(25 as ::core::ffi::c_uint);
    } else if regno >= 33 as ::core::ffi::c_uint && regno <= 40 as ::core::ffi::c_uint {
        reg = (CV_AMD64_ST0 as ::core::ffi::c_uint)
            .wrapping_add(regno)
            .wrapping_sub(33 as ::core::ffi::c_uint);
    } else {
        match regno {
            0 => {
                reg = CV_AMD64_RAX as ::core::ffi::c_uint;
            }
            1 => {
                reg = CV_AMD64_RDX as ::core::ffi::c_uint;
            }
            2 => {
                reg = CV_AMD64_RCX as ::core::ffi::c_uint;
            }
            3 => {
                reg = CV_AMD64_RBX as ::core::ffi::c_uint;
            }
            4 => {
                reg = CV_AMD64_RSI as ::core::ffi::c_uint;
            }
            5 => {
                reg = CV_AMD64_RDI as ::core::ffi::c_uint;
            }
            6 => {
                reg = CV_AMD64_RBP as ::core::ffi::c_uint;
            }
            7 => {
                reg = CV_AMD64_RSP as ::core::ffi::c_uint;
            }
            8 => {
                reg = CV_AMD64_R8 as ::core::ffi::c_uint;
            }
            9 => {
                reg = CV_AMD64_R9 as ::core::ffi::c_uint;
            }
            10 => {
                reg = CV_AMD64_R10 as ::core::ffi::c_uint;
            }
            11 => {
                reg = CV_AMD64_R11 as ::core::ffi::c_uint;
            }
            12 => {
                reg = CV_AMD64_R12 as ::core::ffi::c_uint;
            }
            13 => {
                reg = CV_AMD64_R13 as ::core::ffi::c_uint;
            }
            14 => {
                reg = CV_AMD64_R14 as ::core::ffi::c_uint;
            }
            15 => {
                reg = CV_AMD64_R15 as ::core::ffi::c_uint;
            }
            16 => {
                reg = CV_AMD64_RIP as ::core::ffi::c_uint;
            }
            49 => {
                reg = CV_AMD64_EFLAGS as ::core::ffi::c_uint;
            }
            50 => {
                reg = CV_AMD64_ES as ::core::ffi::c_uint;
            }
            51 => {
                reg = CV_AMD64_CS as ::core::ffi::c_uint;
            }
            52 => {
                reg = CV_AMD64_SS as ::core::ffi::c_uint;
            }
            53 => {
                reg = CV_AMD64_DS as ::core::ffi::c_uint;
            }
            54 => {
                reg = CV_AMD64_FS as ::core::ffi::c_uint;
            }
            55 => {
                reg = CV_AMD64_GS as ::core::ffi::c_uint;
            }
            62 => {
                reg = CV_AMD64_TR as ::core::ffi::c_uint;
            }
            63 => {
                reg = CV_AMD64_LDTR as ::core::ffi::c_uint;
            }
            64 => {
                reg = CV_AMD64_MXCSR as ::core::ffi::c_uint;
            }
            65 => {
                reg = CV_AMD64_CTRL as ::core::ffi::c_uint;
            }
            66 => {
                reg = CV_AMD64_STAT as ::core::ffi::c_uint;
            }
            _ => {
                WINE_FIXME!("Don't know how to map register %d\n", regno);
                return 0 as ::core::ffi::c_uint;
            }
        }
    }
    return reg;
}

unsafe extern "C" fn x86_64_fetch_context_reg(
    pctx: *mut ctx,
    regno: ::core::ffi::c_uint,
    size: *mut ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    #[cfg(target_arch = "x86_64")] // cpu_x86_64.c:794 `#ifdef __x86_64__`
    {
    let ctx: *mut CONTEXT = core::ptr::addr_of_mut!((*pctx).ctx);

    if regno == CV_AMD64_RAX {
        let p = core::ptr::addr_of_mut!((*ctx).Rax);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RDX {
        let p = core::ptr::addr_of_mut!((*ctx).Rdx);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RCX {
        let p = core::ptr::addr_of_mut!((*ctx).Rcx);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RBX {
        let p = core::ptr::addr_of_mut!((*ctx).Rbx);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RSI {
        let p = core::ptr::addr_of_mut!((*ctx).Rsi);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RDI {
        let p = core::ptr::addr_of_mut!((*ctx).Rdi);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RBP {
        let p = core::ptr::addr_of_mut!((*ctx).Rbp);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RSP {
        let p = core::ptr::addr_of_mut!((*ctx).Rsp);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R8 {
        let p = core::ptr::addr_of_mut!((*ctx).R8);
        *size = core::mem::size_of_val(&(*ctx).R8) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R9 {
        let p = core::ptr::addr_of_mut!((*ctx).R9);
        *size = core::mem::size_of_val(&(*ctx).R9) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R10 {
        let p = core::ptr::addr_of_mut!((*ctx).R10);
        *size = core::mem::size_of_val(&(*ctx).R10) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R11 {
        let p = core::ptr::addr_of_mut!((*ctx).R11);
        *size = core::mem::size_of_val(&(*ctx).R11) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R12 {
        let p = core::ptr::addr_of_mut!((*ctx).R12);
        *size = core::mem::size_of_val(&(*ctx).R12) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R13 {
        let p = core::ptr::addr_of_mut!((*ctx).R13);
        *size = core::mem::size_of_val(&(*ctx).R13) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R14 {
        let p = core::ptr::addr_of_mut!((*ctx).R14);
        *size = core::mem::size_of_val(&(*ctx).R14) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_R15 {
        let p = core::ptr::addr_of_mut!((*ctx).R15);
        *size = core::mem::size_of_val(&(*ctx).R15) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_RIP {
        let p = core::ptr::addr_of_mut!((*ctx).Rip);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }

    if regno == CV_AMD64_XMM0 + 0 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm0);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 1 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm1);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 2 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm2);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 3 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm3);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 4 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm4);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 5 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm5);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 6 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm6);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM0 + 7 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm7);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 0 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm8);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 1 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm9);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 2 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm10);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 3 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm11);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 4 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm12);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 5 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm13);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 6 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm14);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_XMM8 + 7 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Xmm15);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }

    if regno == CV_AMD64_ST0 + 0 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[0]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[0]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 1 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[1]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[1]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 2 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[2]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[2]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 3 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[3]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[3]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 4 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[4]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[4]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 5 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[5]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[5]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 6 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[6]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[6]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ST0 + 7 {
        let p = core::ptr::addr_of_mut!((*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[7]);
        *size = core::mem::size_of_val(&(*ctx).__bindgen_anon_1.__bindgen_anon_1.Legacy[7]) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }

    if regno == CV_AMD64_EFLAGS {
        let p = core::ptr::addr_of_mut!((*ctx).EFlags);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_ES {
        let p = core::ptr::addr_of_mut!((*ctx).SegEs);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_CS {
        let p = core::ptr::addr_of_mut!((*ctx).SegCs);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_SS {
        let p = core::ptr::addr_of_mut!((*ctx).SegSs);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_DS {
        let p = core::ptr::addr_of_mut!((*ctx).SegDs);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_FS {
        let p = core::ptr::addr_of_mut!((*ctx).SegFs);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }
    if regno == CV_AMD64_GS {
        let p = core::ptr::addr_of_mut!((*ctx).SegGs);
        *size = core::mem::size_of_val(&*p) as ::core::ffi::c_uint;
        return p as *mut ::core::ffi::c_void;
    }

    }

    FIXME!("Unknown register %x\n", regno);
    return core::ptr::null_mut();
}

unsafe extern "C" fn x86_64_fetch_regname(
    mut regno: ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    if regno == CV_AMD64_RAX {
        return b"rax\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RDX {
        return b"rdx\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RCX {
        return b"rcx\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RBX {
        return b"rbx\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RSI {
        return b"rsi\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RDI {
        return b"rdi\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RBP {
        return b"rbp\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RSP {
        return b"rsp\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R8 {
        return b"r8\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R9 {
        return b"r9\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R10 {
        return b"r10\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R11 {
        return b"r11\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R12 {
        return b"r12\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R13 {
        return b"r13\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R14 {
        return b"r14\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_R15 {
        return b"r15\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_RIP {
        return b"rip\0" as *const u8 as *const ::core::ffi::c_char;
    }

    if regno == CV_AMD64_XMM0 + 0 {
        return b"xmm0\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 1 {
        return b"xmm1\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 2 {
        return b"xmm2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 3 {
        return b"xmm3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 4 {
        return b"xmm4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 5 {
        return b"xmm5\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 6 {
        return b"xmm6\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM0 + 7 {
        return b"xmm7\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 0 {
        return b"xmm8\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 1 {
        return b"xmm9\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 2 {
        return b"xmm10\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 3 {
        return b"xmm11\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 4 {
        return b"xmm12\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 5 {
        return b"xmm13\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 6 {
        return b"xmm14\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_XMM8 + 7 {
        return b"xmm15\0" as *const u8 as *const ::core::ffi::c_char;
    }

    if regno == CV_AMD64_ST0 + 0 {
        return b"st0\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 1 {
        return b"st1\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 2 {
        return b"st2\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 3 {
        return b"st3\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 4 {
        return b"st4\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 5 {
        return b"st5\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 6 {
        return b"st6\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ST0 + 7 {
        return b"st7\0" as *const u8 as *const ::core::ffi::c_char;
    }

    if regno == CV_AMD64_EFLAGS {
        return b"eflags\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_ES {
        return b"es\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_CS {
        return b"cs\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_SS {
        return b"ss\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_DS {
        return b"ds\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_FS {
        return b"fs\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if regno == CV_AMD64_GS {
        return b"gs\0" as *const u8 as *const ::core::ffi::c_char;
    }

    WINE_FIXME!("Unknown register %x\n", regno);
    return ::core::ptr::null::<::core::ffi::c_char>();
}

unsafe extern "C" fn x86_64_fetch_minidump_thread(
    dc: *mut dump_context,
    index: ::core::ffi::c_uint,
    flags: ::core::ffi::c_uint,
    ctx: *const CONTEXT,
) -> BOOL {
    if (*ctx).ContextFlags != 0 && (flags & ThreadWriteInstructionWindow) != 0 {
        /* FIXME: crop values across module boundaries, */
        #[cfg(target_arch = "x86_64")]
        {
            let base: u64 = if (*ctx).Rip <= 0x80 {
                0
            } else {
                (*ctx).Rip - 0x80
            };
            minidump_add_memory_block(
                dc,
                base,
                ((*ctx).Rip + 0x80 - base) as ULONG,
                0,
            );
        }
    }

    return TRUE;
}

unsafe extern "C" fn x86_64_fetch_minidump_module(dc: *mut dump_context, index: ::core::ffi::c_uint, flags: ::core::ffi::c_uint) -> BOOL {
    /* FIXME: not sure about the flags... */
    if (1) != 0 {
        /* FIXME: crop values across module boundaries, */
        #[cfg(target_arch = "x86_64")] // cpu_x86_64.c:937 `#ifdef __x86_64__`
        {
        let mut pcs: *mut process;
        let mut module: *mut module;
        let mut rtf: *const RUNTIME_FUNCTION;
        let mut size: ULONG = 0;

        pcs = process_find_by_handle((*dc).process.read().handle);
        if pcs.is_null() {
            return FALSE;
        }
        module = module_find_by_addr(pcs, (*(*dc).modules.add(index as usize)).base, DMT_UNKNOWN);
        if module.is_null() {
            return FALSE;
        }
        rtf = pe_map_directory(module, IMAGE_DIRECTORY_ENTRY_EXCEPTION as ::core::ffi::c_int, &mut size) as *const RUNTIME_FUNCTION;
        if !rtf.is_null() {
            let end: *const RUNTIME_FUNCTION = (rtf as *const u8).add(size as usize) as *const RUNTIME_FUNCTION;
            let mut ui: UNWIND_INFO = core::mem::zeroed();

            while rtf.add(1 as usize) < end {
                while ((*rtf).UnwindData & 1) != 0 {
                    /* follow chained entry */
                    return FALSE;
                    /* we need to read into the other process */
                    /* rtf = (RUNTIME_FUNCTION*)(module->module.BaseOfImage + (rtf->UnwindData & ~1)); */
                }
                if read_process_memory(
                    (*dc).process,
                    (*(*dc).modules.add(index as usize)).base + (*rtf).UnwindData as u64,
                    &mut ui as *mut UNWIND_INFO as *mut core::ffi::c_void,
                    core::mem::size_of::<UNWIND_INFO>(),
                ) != 0
                {
                    minidump_add_memory_block(
                        dc,
                        (*(*dc).modules.add(index as usize)).base + (*rtf).UnwindData as u64,
                        (core::mem::offset_of!(UNWIND_INFO, UnwindCode) + ui.CountOfCodes as usize * core::mem::size_of::<UNWIND_CODE>()) as ULONG,
                        0,
                    );
                }
                rtf = rtf.add(1);
            }
        }
        }
    }

    return TRUE;
}
