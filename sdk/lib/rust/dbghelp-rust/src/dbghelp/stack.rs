use crate::dbghelp::module::SymFunctionTableAccess;
use crate::dbghelp::module::SymFunctionTableAccess64;
use crate::dbghelp::module::SymGetModuleBase;
use crate::dbghelp::module::SymGetModuleBase64;
use crate::dbghelp::dbghelp::cpu_find;
use crate::prelude::*;
use core::ffi::c_void;
unsafe extern "system" fn addr_to_linear(
    hProcess: HANDLE,
    hThread: HANDLE,
    addr: *mut ADDRESS64,
) -> DWORD64 {
    let mut le: LDT_ENTRY = core::mem::zeroed();
    match (*addr).Mode as ::core::ffi::c_uint {
        AddrMode1616 => {
            if GetThreadSelectorEntry(hThread, (*addr).Segment as DWORD, &raw mut le) != 0 {
                return (((le.HighWord.Bits.BaseHi() as ::core::ffi::c_int)
                    << 24)
                    + ((le.HighWord.Bits.BaseMid() as ::core::ffi::c_int)
                        << 16)
                    + le.BaseLow as ::core::ffi::c_int
                    + LOWORD!((*addr).Offset) as ::core::ffi::c_int) as DWORD64;
            }
        }
        AddrMode1632 => {
            if GetThreadSelectorEntry(hThread, (*addr).Segment as DWORD, &raw mut le) != 0 {
                return ((((le.HighWord.Bits.BaseHi() as ::core::ffi::c_int)
                    << 24)
                    + ((le.HighWord.Bits.BaseMid() as ::core::ffi::c_int)
                        << 16)
                    + le.BaseLow as ::core::ffi::c_int) as DWORD64)
                    .wrapping_add((*addr).Offset);
            }
        }
        AddrModeReal => {
            return (((((*addr).Segment as DWORD_PTR & 0xffff as DWORD_PTR) as WORD
                as ::core::ffi::c_int)
                << 4) as DWORD as DWORD64)
                .wrapping_add((*addr).Offset);
        }
        AddrModeFlat => return (*addr).Offset,
        _ => {
            WINE_FIXME!("Unsupported (yet) mode (%x)\n", (*addr).Mode as ::core::ffi::c_uint);
            return 0;
        }
    }
    WINE_FIXME!("Failed to linearize address %04x:%s (mode %x)\n", (*addr).Segment as ::core::ffi::c_int, wine_dbgstr_longlong((*addr).Offset as ULONGLONG), (*addr).Mode as ::core::ffi::c_uint);
    return 0;
}
unsafe extern "system" fn read_mem(hProcess: HANDLE, addr: DWORD, buffer: *mut ::core::ffi::c_void, size: DWORD, nread: LPDWORD) -> BOOL {
    let mut r: SIZE_T = 0;
    if ReadProcessMemory(hProcess, addr as DWORD_PTR as *mut ::core::ffi::c_void as LPCVOID, buffer as LPVOID, size as SIZE_T, &raw mut r) == 0 {
        return FALSE;
    }
    if !nread.is_null() {
        *nread = r as DWORD;
    }
    return TRUE;
}

unsafe extern "system" fn read_mem64(hProcess: HANDLE, addr: DWORD64, buffer: *mut ::core::ffi::c_void, size: DWORD, nread: LPDWORD) -> BOOL {
    let mut r: SIZE_T = 0;
    if ReadProcessMemory(hProcess, (addr as DWORD_PTR) as LPCVOID, buffer as LPVOID, size as SIZE_T, core::ptr::addr_of_mut!(r)) == 0 {
        return FALSE;
    }
    if !nread.is_null() {
        *nread = r as DWORD;
    }
    return TRUE;
}

unsafe extern "C" fn addr_32to64(addr32: *const ADDRESS, addr64: *mut ADDRESS64) {
    (*addr64).Offset = (*addr32).Offset as ULONG64 as DWORD64;
    (*addr64).Segment = (*addr32).Segment;
    (*addr64).Mode = (*addr32).Mode;
}

unsafe extern "C" fn addr_64to32(addr64: *const ADDRESS64, addr32: *mut ADDRESS) {
    (*addr32).Offset = (*addr64).Offset as ULONG as DWORD;
    (*addr32).Segment = (*addr64).Segment;
    (*addr32).Mode = (*addr64).Mode;
}
#[no_mangle]
pub unsafe extern "C" fn sw_read_mem(csw: *mut cpu_stack_walk, addr: DWORD64, ptr: *mut ::core::ffi::c_void, sz: DWORD) -> BOOL {
    let mut bytes_read: DWORD = 0;
    if (*csw).is32 != 0 {
        return (*csw).u.s32.f_read_mem.unwrap_unchecked()(
            (*csw).hProcess,
            addr as DWORD,
            ptr as PVOID,
            sz,
            &raw mut bytes_read,
        );
    } else {
        return (*csw).u.s64.f_read_mem.unwrap_unchecked()(
            (*csw).hProcess,
            addr,
            ptr as PVOID,
            sz,
            &raw mut bytes_read,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn sw_xlat_addr(csw: *mut cpu_stack_walk, addr: *mut ADDRESS64) -> DWORD64 {
    if (*addr).Mode as ::core::ffi::c_uint == AddrModeFlat {
        return (*addr).Offset;
    }
    if (*csw).is32 != 0 {
        let mut addr32: ADDRESS = _tagADDRESS {
            Offset: 0,
            Segment: 0,
            Mode: AddrMode1616,
        };
        addr_64to32(addr, core::ptr::addr_of_mut!(addr32));
        return (*csw).u.s32.f_xlat_adr.unwrap_unchecked()(
            (*csw).hProcess,
            (*csw).hThread,
            core::ptr::addr_of_mut!(addr32),
        ) as DWORD64;
    } else if (*csw).u.s64.f_xlat_adr.is_some() {
        return (*csw).u.s64.f_xlat_adr.unwrap_unchecked()(
            (*csw).hProcess,
            (*csw).hThread,
            addr as LPADDRESS64,
        );
    }
    return addr_to_linear((*csw).hProcess, (*csw).hThread, addr);
}
#[no_mangle]
pub unsafe extern "C" fn sw_table_access(mut csw: *mut cpu_stack_walk, mut addr: DWORD64) -> *mut ::core::ffi::c_void {
    if (*csw).is32 != 0 {
        return (*csw).u.s32.f_tabl_acs.unwrap_unchecked()(
            (*csw).hProcess,
            addr as DWORD,
        ) as *mut ::core::ffi::c_void;
    } else {
        return (*csw).u.s64.f_tabl_acs.unwrap_unchecked()((*csw).hProcess, addr)
            as *mut ::core::ffi::c_void;
    };
}
#[no_mangle]
pub unsafe extern "C" fn sw_module_base(csw: *mut cpu_stack_walk, addr: DWORD64) -> DWORD64 {
    if (*csw).is32 != 0 {
        return (*csw).u.s32.f_modl_bas.unwrap_unchecked()(
            (*csw).hProcess,
            addr as DWORD,
        ) as DWORD64;
    } else {
        return (*csw).u.s64.f_modl_bas.unwrap_unchecked()((*csw).hProcess, addr);
    }
}

#[no_mangle]
pub unsafe extern "system" fn StackWalk(
    MachineType: DWORD,
    hProcess: HANDLE,
    hThread: HANDLE,
    frame32: LPSTACKFRAME,
    ctx: PVOID,
    f_read_mem: PREAD_PROCESS_MEMORY_ROUTINE,
    FunctionTableAccessRoutine: PFUNCTION_TABLE_ACCESS_ROUTINE,
    GetModuleBaseRoutine: PGET_MODULE_BASE_ROUTINE,
    f_xlat_adr: PTRANSLATE_ADDRESS_ROUTINE,
) -> BOOL {
    let mut csw: cpu_stack_walk = core::mem::zeroed();
    let mut frame64: STACKFRAME64 = core::mem::zeroed();
    let mut ret: BOOL = 0;
    let mut cpu: *mut cpu = core::ptr::null_mut::<cpu>();

    WINE_TRACE!("(%d, %p, %p, %p, %p, %p, %p, %p, %p)\n", MachineType, hProcess, hThread, frame32, ctx, f_read_mem, FunctionTableAccessRoutine, GetModuleBaseRoutine, f_xlat_adr);

    cpu = cpu_find(MachineType);
    if cpu.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }

    addr_32to64(
        core::ptr::addr_of_mut!((*frame32).AddrPC),
        core::ptr::addr_of_mut!(frame64.AddrPC),
    );
    addr_32to64(
        core::ptr::addr_of_mut!((*frame32).AddrReturn),
        core::ptr::addr_of_mut!(frame64.AddrReturn),
    );
    addr_32to64(
        core::ptr::addr_of_mut!((*frame32).AddrFrame),
        core::ptr::addr_of_mut!(frame64.AddrFrame),
    );
    addr_32to64(
        core::ptr::addr_of_mut!((*frame32).AddrStack),
        core::ptr::addr_of_mut!(frame64.AddrStack),
    );
    addr_32to64(
        core::ptr::addr_of_mut!((*frame32).AddrBStore),
        core::ptr::addr_of_mut!(frame64.AddrBStore),
    );
    frame64.FuncTableEntry = (*frame32).FuncTableEntry; /* FIXME */
    frame64.Far = (*frame32).Far;
    frame64.Virtual = (*frame32).Virtual;
    frame64.Reserved[0 as usize] =
        (*frame32).Reserved[0 as usize] as DWORD64;
    frame64.Reserved[1 as usize] =
        (*frame32).Reserved[1 as usize] as DWORD64;
    frame64.Reserved[2 as usize] =
        (*frame32).Reserved[2 as usize] as DWORD64;
    /* we don't handle KdHelp */

    csw.hProcess = hProcess;
    csw.hThread = hThread;
    csw.is32 = TRUE;
    csw.cpu = cpu;
    /* sigh... MS isn't even consistent in the func prototypes */
    // stack.c:215-248: one calling convention everywhere ("system", the Win32 callback ABI);
    // the C-ABI casts the first draft mixed in are not allowed between Option<fn> types.
    csw.u.s32.f_read_mem = if f_read_mem.is_some() {
        f_read_mem
    } else {
        Some(read_mem)
    };
    csw.u.s32.f_xlat_adr = f_xlat_adr;
    csw.u.s32.f_tabl_acs = if FunctionTableAccessRoutine.is_some() {
        FunctionTableAccessRoutine
    } else {
        Some(SymFunctionTableAccess)
    };
    csw.u.s32.f_modl_bas = if GetModuleBaseRoutine.is_some() {
        GetModuleBaseRoutine
    } else {
        Some(SymGetModuleBase)
    };

    ret = ((*cpu).stack_walk).unwrap_unchecked()(
        core::ptr::addr_of_mut!(csw),
        core::ptr::addr_of_mut!(frame64),
        ctx as *mut ctx,
    );
    if ret != 0 {
        addr_64to32(
            core::ptr::addr_of_mut!(frame64.AddrPC),
            core::ptr::addr_of_mut!((*frame32).AddrPC),
        );
        addr_64to32(
            core::ptr::addr_of_mut!(frame64.AddrReturn),
            core::ptr::addr_of_mut!((*frame32).AddrReturn),
        );
        addr_64to32(
            core::ptr::addr_of_mut!(frame64.AddrFrame),
            core::ptr::addr_of_mut!((*frame32).AddrFrame),
        );
        addr_64to32(
            core::ptr::addr_of_mut!(frame64.AddrStack),
            core::ptr::addr_of_mut!((*frame32).AddrStack),
        );
        addr_64to32(
            core::ptr::addr_of_mut!(frame64.AddrBStore),
            core::ptr::addr_of_mut!((*frame32).AddrBStore),
        );
        (*frame32).FuncTableEntry = frame64.FuncTableEntry; /* FIXME */
        (*frame32).Params[0 as usize] =
            frame64.Params[0 as usize] as DWORD;
        (*frame32).Params[1 as usize] =
            frame64.Params[1 as usize] as DWORD;
        (*frame32).Params[2 as usize] =
            frame64.Params[2 as usize] as DWORD;
        (*frame32).Params[3 as usize] =
            frame64.Params[3 as usize] as DWORD;
        (*frame32).Far = frame64.Far;
        (*frame32).Virtual = frame64.Virtual;
        (*frame32).Reserved[0 as usize] =
            frame64.Reserved[0 as usize] as DWORD;
        (*frame32).Reserved[1 as usize] =
            frame64.Reserved[1 as usize] as DWORD;
        (*frame32).Reserved[2 as usize] =
            frame64.Reserved[2 as usize] as DWORD;
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn StackWalk64(
    MachineType: DWORD,
    hProcess: HANDLE,
    hThread: HANDLE,
    frame: LPSTACKFRAME64,
    ctx: PVOID,
    f_read_mem: PREAD_PROCESS_MEMORY_ROUTINE64,
    FunctionTableAccessRoutine: PFUNCTION_TABLE_ACCESS_ROUTINE64,
    GetModuleBaseRoutine: PGET_MODULE_BASE_ROUTINE64,
    f_xlat_adr: PTRANSLATE_ADDRESS_ROUTINE64,
) -> BOOL {
    let mut csw: cpu_stack_walk = core::mem::zeroed();
    let mut cpu: *mut cpu = core::ptr::null_mut();

    cpu = cpu_find(MachineType);
    if cpu.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }

    csw.hProcess = hProcess;
    csw.hThread = hThread;
    csw.is32 = FALSE;
    csw.cpu = cpu;
    /* sigh... MS isn't even consistent in the func prototypes */
    csw.u.s64.f_read_mem = if f_read_mem.is_some() {
        f_read_mem
    } else {
        Some(read_mem64)
    };
    csw.u.s64.f_xlat_adr = if f_xlat_adr.is_some() {
        f_xlat_adr
    } else {
        Some(addr_to_linear)
    };
    csw.u.s64.f_tabl_acs = if FunctionTableAccessRoutine.is_some() {
        FunctionTableAccessRoutine
    } else {
        Some(SymFunctionTableAccess64)
    };
    csw.u.s64.f_modl_bas = if GetModuleBaseRoutine.is_some() {
        GetModuleBaseRoutine
    } else {
        Some(SymGetModuleBase64)
    };

    if (*cpu).stack_walk.unwrap_unchecked()(
        core::ptr::addr_of_mut!(csw),
        frame as *mut STACKFRAME64,
        ctx as *mut ctx,
    ) == 0
    {
        return FALSE;
    }

    /* we don't handle KdHelp */

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn SymRegisterFunctionEntryCallback(
    mut hProc: HANDLE,
    mut cb: PSYMBOL_FUNCENTRY_CALLBACK,
    mut user: PVOID,
) -> BOOL {
    WINE_FIXME!("(%p %p %p): stub!\n", hProc, cb, user);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn SymRegisterFunctionEntryCallback64(
    hProc: HANDLE,
    cb: PSYMBOL_FUNCENTRY_CALLBACK64,
    user: ULONG64,
) -> BOOL {
    WINE_FIXME!("(%p %p %s): stub!\n", hProc, cb, wine_dbgstr_longlong(user as ULONGLONG));
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return FALSE;
}
