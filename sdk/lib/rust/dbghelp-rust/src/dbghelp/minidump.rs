use crate::dbghelp::dbghelp::SymCleanup;
use crate::dbghelp::dbghelp::SymInitializeW;
use crate::dbghelp::dbghelp::process_find_by_handle;
use crate::dbghelp::dbghelp::validate_addr64;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// NONAMELESSUNION, NONAMELESSSTRUCT, WIN32_NO_STATUS: empty-valued object-like
// macros with no constant value to emit, so they are omitted.
// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp): debug-channel declaration handled by the
// DPRINT1!/WARN!/ERR! macros in the crate, so no declaration is emitted here.
// do_x86cpuid / have_x86cpuid: function definitions, not emitted in this pass.

unsafe extern "C" fn fetch_process_info(mut dc: *mut dump_context) -> BOOL {
    let mut buf_size: ULONG = 0x1000 as ULONG;
    let mut nts: NTSTATUS = 0;
    let mut pcs_buffer: *mut ::core::ffi::c_void = core::ptr::null_mut();

    pcs_buffer = HeapAlloc(GetProcessHeap(), 0 as DWORD, buf_size as SIZE_T) as *mut ::core::ffi::c_void;
    if pcs_buffer.is_null() {
        return FALSE;
    }
    loop {
        nts = NtQuerySystemInformation(
            SystemProcessInformation,
            pcs_buffer as PVOID,
            buf_size,
            ::core::ptr::null_mut::<ULONG>(),
        );
        if nts != STATUS_INFO_LENGTH_MISMATCH {
            break;
        }
        buf_size = buf_size.wrapping_mul(2 as ULONG);
        pcs_buffer = HeapReAlloc(
            GetProcessHeap(),
            0 as DWORD,
            pcs_buffer as PVOID,
            buf_size as SIZE_T,
        ) as *mut ::core::ffi::c_void;
        if pcs_buffer.is_null() {
            return FALSE;
        }
    }

    'failed: {
        if nts == STATUS_SUCCESS {
            let mut spi: *mut SYSTEM_PROCESS_INFORMATION = pcs_buffer as *mut SYSTEM_PROCESS_INFORMATION;
            let mut i: ::core::ffi::c_uint = 0;

            loop {
                if HandleToUlong!((*spi).UniqueProcessId as *const ::core::ffi::c_void) == (*dc).pid {
                    (*dc).num_threads = (*spi).dwThreadCount as ::core::ffi::c_uint;
                    (*dc).threads = HeapAlloc(
                        GetProcessHeap(),
                        0 as DWORD,
                        ((*dc).num_threads as SIZE_T).wrapping_mul(
                            ({
                                let _ = 0 as usize;
                                ::core::mem::size_of::<dump_thread>()
                            }) as SIZE_T,
                        ),
                    ) as *mut dump_thread;
                    if (*dc).threads.is_null() {
                        break 'failed;
                    }
                    i = 0 as ::core::ffi::c_uint;
                    while i < (*dc).num_threads {
                        (*(*dc).threads.offset(i as isize)).tid = HandleToULong(
                            (*(&raw mut (*spi).ti as *mut SYSTEM_THREAD_INFORMATION).offset(i as isize))
                                .ClientId
                                .UniqueThread as *const ::core::ffi::c_void,
                        ) as ULONG;
                        (*(*dc).threads.offset(i as isize)).prio_class = (*(&raw mut (*spi).ti
                            as *mut SYSTEM_THREAD_INFORMATION)
                            .offset(i as isize))
                        .dwBasePriority as ULONG;
                        (*(*dc).threads.offset(i as isize)).curr_prio = (*(&raw mut (*spi).ti
                            as *mut SYSTEM_THREAD_INFORMATION)
                            .offset(i as isize))
                        .dwCurrentPriority as ULONG;
                        i = i.wrapping_add(1);
                    }
                    HeapFree(
                        GetProcessHeap(),
                        0 as DWORD,
                        pcs_buffer as PVOID,
                    );
                    return TRUE;
                }
                if (*spi).NextEntryOffset == 0 {
                    break;
                }
                spi = (spi as *mut ::core::ffi::c_char).offset((*spi).NextEntryOffset as isize)
                    as *mut SYSTEM_PROCESS_INFORMATION;
            }
        }
    }

    // failed:
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        pcs_buffer as PVOID,
    );
    return FALSE;
}

unsafe extern "C" fn fetch_thread_stack(
    dc: *mut dump_context,
    teb_addr: *const core::ffi::c_void,
    ctx: *const CONTEXT,
    mmd: *mut MINIDUMP_MEMORY_DESCRIPTOR,
) {
    let mut tib: NT_TIB = core::mem::zeroed();
    let mut addr: ADDRESS64 = core::mem::zeroed();
    if ReadProcessMemory(
        (*(*dc).process).handle,
        teb_addr as LPCVOID,
        core::ptr::addr_of_mut!(tib) as LPVOID,
        core::mem::size_of::<NT_TIB>() as SIZE_T,
        core::ptr::null_mut::<ULONG_PTR>(),
    ) != 0
        && !dbghelp_current_cpu.is_null()
        && (*dbghelp_current_cpu).get_addr.unwrap_unchecked()(
            core::ptr::null_mut(),
            ctx,
            cpu_addr_stack,
            core::ptr::addr_of_mut!(addr),
        ) != 0
        && addr.Mode as core::ffi::c_uint == AddrModeFlat as core::ffi::c_int as core::ffi::c_uint
    {
        if addr.Offset != 0 {
            addr.Offset = addr
                .Offset
                .wrapping_sub((*dbghelp_current_cpu).word_size as DWORD64);
            if addr.Offset < tib.StackLimit as DWORD64 || addr.Offset > tib.StackBase as DWORD64
            {
                (*mmd).StartOfMemoryRange = tib.StackLimit as ULONG_PTR as ULONG64;
            } else {
                (*mmd).StartOfMemoryRange = addr.Offset as ULONG64;
            }
        } else {
            (*mmd).StartOfMemoryRange = tib.StackLimit as ULONG_PTR as ULONG64;
        }
        (*mmd).Memory.DataSize =
            (tib.StackBase as ULONG64).wrapping_sub((*mmd).StartOfMemoryRange) as ULONG;
    }
}

unsafe extern "C" fn fetch_thread_info(dc: *mut dump_context, thd_idx: i32, except: *const MINIDUMP_EXCEPTION_INFORMATION, mdThd: *mut MINIDUMP_THREAD, ctx: *mut CONTEXT) -> BOOL {
    let tid: DWORD = (*(*dc).threads.offset(thd_idx as isize)).tid as DWORD;
    let mut hThread: HANDLE = core::ptr::null_mut();
    let mut tbi: THREAD_BASIC_INFORMATION = core::mem::zeroed();

    memset(ctx as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<CONTEXT>() as size_t);

    (*mdThd).ThreadId = tid as ULONG;
    (*mdThd).SuspendCount = 0 as ULONG;
    (*mdThd).Teb = 0 as ULONG64;
    (*mdThd).Stack.StartOfMemoryRange = 0 as ULONG64;
    (*mdThd).Stack.Memory.DataSize = 0 as ULONG;
    (*mdThd).Stack.Memory.Rva = 0 as RVA;
    (*mdThd).ThreadContext.DataSize = 0 as ULONG;
    (*mdThd).ThreadContext.Rva = 0 as RVA;
    (*mdThd).PriorityClass = (*(*dc).threads.offset(thd_idx as isize)).prio_class;
    (*mdThd).Priority = (*(*dc).threads.offset(thd_idx as isize)).curr_prio;

    hThread = OpenThread(THREAD_ALL_ACCESS as DWORD, FALSE, tid);
    if hThread.is_null() {
        WARN!("Couldn't open thread %u (%u)\n", tid, GetLastError());
        return FALSE;
    }

    if NtQueryInformationThread(hThread, ThreadBasicInformation as u32,
        &raw mut tbi as PVOID, core::mem::size_of::<THREAD_BASIC_INFORMATION>() as ULONG,
        core::ptr::null_mut::<ULONG>()) == STATUS_SUCCESS as NTSTATUS
    {
        (*mdThd).Teb = tbi.TebBaseAddress as ULONG_PTR as ULONG64;
        if tbi.ExitStatus == STILL_ACTIVE as i32 {
            if tid != GetCurrentThreadId() && {
                (*mdThd).SuspendCount = SuspendThread(hThread) as ULONG;
                (*mdThd).SuspendCount != (0 as DWORD).wrapping_sub(1 as DWORD)
            } {
                (*ctx).ContextFlags = CONTEXT_FULL as DWORD;
                if GetThreadContext(hThread, ctx as LPCONTEXT) == 0 {
                    memset(ctx as *mut core::ffi::c_void, 0 as i32, core::mem::size_of::<CONTEXT>() as size_t);
                }

                fetch_thread_stack(dc, tbi.TebBaseAddress as *const core::ffi::c_void, ctx, core::ptr::addr_of_mut!((*mdThd).Stack));
                ResumeThread(hThread);
            } else if tid == GetCurrentThreadId() && !except.is_null() {
                let mut lctx: CONTEXT = core::mem::zeroed();
                let mut pctx: *mut CONTEXT = core::ptr::null_mut::<CONTEXT>();
                (*mdThd).SuspendCount = 1 as ULONG;
                if (*except).ClientPointers != 0 {
                    let mut ep: EXCEPTION_POINTERS = core::mem::zeroed();

                    ReadProcessMemory((*(*dc).process).handle, (*except).ExceptionPointers as LPCVOID,
                        core::ptr::addr_of_mut!(ep) as LPVOID, core::mem::size_of::<EXCEPTION_POINTERS>() as SIZE_T,
                        core::ptr::null_mut::<ULONG_PTR>());
                    ReadProcessMemory((*(*dc).process).handle, ep.ContextRecord as LPCVOID,
                        core::ptr::addr_of_mut!(lctx) as LPVOID, core::mem::size_of::<CONTEXT>() as SIZE_T,
                        core::ptr::null_mut::<ULONG_PTR>());
                    pctx = core::ptr::addr_of_mut!(lctx);
                } else {
                    pctx = (*(*except).ExceptionPointers).ContextRecord as *mut CONTEXT;
                }

                *ctx = *pctx;
                fetch_thread_stack(dc, tbi.TebBaseAddress as *const core::ffi::c_void, pctx, core::ptr::addr_of_mut!((*mdThd).Stack));
            } else {
                (*mdThd).SuspendCount = 0 as ULONG;
            }
        }
    }
    CloseHandle(hThread);
    return TRUE;
}

unsafe extern "C" fn add_module(
    mut dc: *mut dump_context,
    mut name: *const WCHAR,
    mut base: DWORD64,
    mut size: DWORD,
    mut timestamp: DWORD,
    mut checksum: DWORD,
    mut is_elf: BOOL,
) -> BOOL {
    if (*dc).modules.is_null() {
        (*dc).alloc_modules = 32;
        (*dc).modules = HeapAlloc(
            GetProcessHeap(),
            0,
            ((*dc).alloc_modules as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<dump_module>() as SIZE_T),
        ) as *mut dump_module;
    } else if (*dc).num_modules >= (*dc).alloc_modules {
        (*dc).alloc_modules = (*dc)
            .alloc_modules
            .wrapping_mul(2);
        (*dc).modules = HeapReAlloc(
            GetProcessHeap(),
            0,
            (*dc).modules as PVOID,
            ((*dc).alloc_modules as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<dump_module>() as SIZE_T),
        ) as *mut dump_module;
    }
    if (*dc).modules.is_null() {
        (*dc).num_modules = 0;
        (*dc).alloc_modules = (*dc).num_modules;
        return FALSE;
    }
    if is_elf != 0
        || GetModuleFileNameExW(
            (*(*dc).process).handle,
            base as HMODULE,
            &raw mut (*(*dc).modules.offset((*dc).num_modules as isize)).name as LPWSTR,
            ARRAY_SIZE!((*(*dc).modules.offset((*dc).num_modules as isize)).name) as DWORD,
        ) == 0
    {
        lstrcpynW(
            &raw mut (*(*dc).modules.offset((*dc).num_modules as isize)).name as LPWSTR,
            name as LPCWSTR,
            ARRAY_SIZE!((*(*dc).modules.offset((*dc).num_modules as isize)).name) as ::core::ffi::c_int,
        );
    }
    (*(*dc).modules.offset((*dc).num_modules as isize)).base = base as ULONG64;
    (*(*dc).modules.offset((*dc).num_modules as isize)).size = size as ULONG;
    (*(*dc).modules.offset((*dc).num_modules as isize)).timestamp = timestamp;
    (*(*dc).modules.offset((*dc).num_modules as isize)).checksum = checksum;
    (*(*dc).modules.offset((*dc).num_modules as isize)).is_elf = is_elf as ::core::ffi::c_uint;
    (*dc).num_modules = (*dc).num_modules.wrapping_add(1);

    return TRUE;
}

unsafe extern "system" fn fetch_pe_module_info_cb(
    name: PCWSTR,
    base: DWORD64,
    size: ULONG,
    user: PVOID,
) -> BOOL {
    let mut dc: *mut dump_context = user as *mut dump_context;
    let mut nth: IMAGE_NT_HEADERS = core::mem::zeroed();

    if validate_addr64(base) == 0 {
        return FALSE;
    }

    if pe_load_nt_header((*(*dc).process).handle, base, &raw mut nth) != 0 {
        add_module(
            user as *mut dump_context,
            name as *const WCHAR,
            base,
            size as DWORD,
            nth.FileHeader.TimeDateStamp,
            nth.OptionalHeader.CheckSum,
            FALSE,
        );
    }
    return TRUE;
}

unsafe extern "C" fn fetch_host_module_info_cb(
    mut name: *const WCHAR,
    mut base: ULONG_PTR,
    mut user: *mut ::core::ffi::c_void,
) -> BOOL {
    let mut dc: *mut dump_context = user as *mut dump_context;
    let mut rbase: DWORD_PTR = 0;
    let mut size: DWORD = 0;
    let mut checksum: DWORD = 0;
    if (*(*(*dc).process).loader)
        .fetch_file_info
        .unwrap_unchecked()(
        (*dc).process,
        name,
        base,
        &raw mut rbase,
        &raw mut size,
        &raw mut checksum,
    ) == 0
    {
        checksum = 0 as DWORD;
        size = checksum;
    }
    add_module(
        dc,
        name,
        if base != 0 {
            base as DWORD64
        } else {
            rbase as DWORD64
        },
        size,
        0 as DWORD,
        checksum,
        TRUE,
    );
    return TRUE;
}

unsafe extern "C" fn minidump_add_memory64_block(
    mut dc: *mut dump_context,
    mut base: ULONG64,
    mut size: ULONG64,
) {
    if (*dc).mem64.is_null() {
        (*dc).alloc_mem64 = 32 as ::core::ffi::c_uint;
        (*dc).mem64 = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ((*dc).alloc_mem64 as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<dump_memory64>() as SIZE_T),
        ) as *mut dump_memory64;
    } else if (*dc).num_mem64 >= (*dc).alloc_mem64 {
        (*dc).alloc_mem64 = (*dc).alloc_mem64.wrapping_mul(2 as ::core::ffi::c_uint);
        (*dc).mem64 = HeapReAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (*dc).mem64 as PVOID,
            ((*dc).alloc_mem64 as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<dump_memory64>() as SIZE_T),
        ) as *mut dump_memory64;
    }
    if !(*dc).mem64.is_null() {
        (*(*dc).mem64.offset((*dc).num_mem64 as isize)).base = base;
        (*(*dc).mem64.offset((*dc).num_mem64 as isize)).size = size;
        (*dc).num_mem64 = (*dc).num_mem64.wrapping_add(1);
    } else {
        (*dc).alloc_mem64 = 0 as ::core::ffi::c_uint;
        (*dc).num_mem64 = (*dc).alloc_mem64;
    };
}

unsafe extern "C" fn fetch_memory64_info(mut dc: *mut dump_context) {
    let mut addr: ULONG_PTR;
    let mut mbi: MEMORY_BASIC_INFORMATION = core::mem::zeroed();

    addr = 0 as ULONG_PTR;
    while VirtualQueryEx(
        (*(*dc).process).handle,
        addr as LPCVOID,
        &mut mbi,
        core::mem::size_of::<MEMORY_BASIC_INFORMATION>() as SIZE_T,
    ) != 0 as SIZE_T
    {
        /* Memory regions with state MEM_COMMIT will be added to the dump */
        if mbi.State == MEM_COMMIT as DWORD {
            minidump_add_memory64_block(
                dc,
                mbi.BaseAddress as ULONG_PTR as ULONG64,
                mbi.RegionSize as ULONG64,
            );
        }

        if (addr as SIZE_T).wrapping_add(mbi.RegionSize as SIZE_T) < addr as SIZE_T {
            break;
        }

        addr = (mbi.BaseAddress as SIZE_T).wrapping_add(mbi.RegionSize as SIZE_T) as ULONG_PTR;
    }
}

unsafe extern "C" fn fetch_modules_info(dc: *mut dump_context) {
    EnumerateLoadedModulesW64(
        (*(*dc).process).handle,
        Some(fetch_pe_module_info_cb as unsafe extern "system" fn(PCWSTR, DWORD64, ULONG, PVOID) -> BOOL),
        dc as PVOID,
    );
    /* Since we include ELF modules in a separate stream from the regular PE ones,
     * we can always include those ELF modules (they don't eat lots of space)
     * And it's always a good idea to have a trace of the loaded ELF modules for
     * a given application in a post mortem debugging condition.
     */
    (*(*(*dc).process).loader)
        .enum_modules
        .unwrap_unchecked()(
        (*dc).process,
        Some(
            fetch_host_module_info_cb
                as unsafe extern "C" fn(*const WCHAR, ULONG_PTR, *mut ::core::ffi::c_void) -> BOOL,
        ),
        dc as *mut ::core::ffi::c_void,
    );
}

unsafe extern "C" fn fetch_module_versioninfo(filename: LPCWSTR, ffi: *mut VS_FIXEDFILEINFO) {
    let mut handle: DWORD = 0;
    let mut sz: DWORD = 0;
    static backslashW: [u16; 2] = [0x005Cu16, 0x0000];

    memset(
        ffi as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<VS_FIXEDFILEINFO>() as size_t,
    );
    sz = GetFileVersionInfoSizeW(filename, core::ptr::addr_of_mut!(handle));
    if sz != 0 {
        let mut info: *mut core::ffi::c_void = HeapAlloc(
            GetProcessHeap(),
            0,
            sz as SIZE_T,
        ) as *mut core::ffi::c_void;
        if !info.is_null()
            && GetFileVersionInfoW(filename, handle, sz, info as PVOID) != 0
        {
            let mut ptr: *mut VS_FIXEDFILEINFO = core::ptr::null_mut();
            let mut len: UINT = 0;

            if VerQueryValueW(
                info as LPCVOID,
                core::ptr::addr_of!(backslashW) as LPCWSTR,
                core::ptr::addr_of_mut!(ptr) as *mut core::ffi::c_void as *mut LPVOID,
                core::ptr::addr_of_mut!(len),
            ) != 0
            {
                memcpy(
                    ffi as *mut core::ffi::c_void,
                    ptr as *const core::ffi::c_void,
                    if (len as usize) < core::mem::size_of::<VS_FIXEDFILEINFO>() as usize {
                        len as size_t
                    } else {
                        core::mem::size_of::<VS_FIXEDFILEINFO>() as size_t
                    },
                );
            }
        }
        HeapFree(GetProcessHeap(), 0, info as PVOID);
    }
}
#[no_mangle]
pub unsafe extern "C" fn minidump_add_memory_block(
    mut dc: *mut dump_context,
    mut base: ULONG64,
    mut size: ULONG,
    mut rva: ULONG,
) {
    if (*dc).mem.is_null() {
        (*dc).alloc_mem = 32 as ::core::ffi::c_uint;
        (*dc).mem = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            ((*dc).alloc_mem as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<dump_memory>() as SIZE_T),
        ) as *mut dump_memory;
    } else if (*dc).num_mem >= (*dc).alloc_mem {
        (*dc).alloc_mem = (*dc).alloc_mem.wrapping_mul(2 as ::core::ffi::c_uint);
        (*dc).mem = HeapReAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (*dc).mem as PVOID,
            ((*dc).alloc_mem as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<dump_memory>() as SIZE_T),
        ) as *mut dump_memory;
    }
    if !(*dc).mem.is_null() {
        (*(*dc).mem.offset((*dc).num_mem as isize)).base = base;
        (*(*dc).mem.offset((*dc).num_mem as isize)).size = size;
        (*(*dc).mem.offset((*dc).num_mem as isize)).rva = rva;
        (*dc).num_mem = (*dc).num_mem.wrapping_add(1);
    } else {
        (*dc).alloc_mem = 0 as ::core::ffi::c_uint;
        (*dc).num_mem = (*dc).alloc_mem;
    };
}

unsafe extern "C" fn writeat(dc: *mut dump_context, rva: RVA, data: *const core::ffi::c_void, size: core::ffi::c_uint) {
    let mut written: DWORD = 0;
    SetFilePointer((*dc).hFile, rva as LONG, core::ptr::null_mut::<LONG>(), FILE_BEGIN);
    WriteFile((*dc).hFile, data as LPCVOID, size as DWORD, core::ptr::addr_of_mut!(written), core::ptr::null_mut::<OVERLAPPED>());
}

unsafe extern "C" fn append(dc: *mut dump_context, data: *const core::ffi::c_void, size: u32) {
    writeat(dc, (*dc).rva, data, size);
    (*dc).rva = (*dc).rva.wrapping_add(size as RVA);
}

unsafe extern "C" fn dump_exception_info(
    dc: *mut dump_context,
    except: *const MINIDUMP_EXCEPTION_INFORMATION,
) -> ::core::ffi::c_uint {
    let mut mdExcpt: MINIDUMP_EXCEPTION_STREAM = core::mem::zeroed();
    let mut rec: EXCEPTION_RECORD = core::mem::zeroed();
    let mut prec: *mut EXCEPTION_RECORD = core::ptr::null_mut::<EXCEPTION_RECORD>();
    let mut ctx: CONTEXT = core::mem::zeroed();
    let mut pctx: *mut CONTEXT = core::ptr::null_mut::<CONTEXT>();
    let mut i: DWORD = 0;

    mdExcpt.ThreadId = (*except).ThreadId as ULONG;
    mdExcpt.__alignment = 0 as ULONG;
    if (*except).ClientPointers != 0 {
        let mut ep: EXCEPTION_POINTERS = core::mem::zeroed();

        ReadProcessMemory(
            (*(*dc).process).handle,
            (*except).ExceptionPointers as LPCVOID,
            core::ptr::addr_of_mut!(ep) as LPVOID,
            core::mem::size_of::<EXCEPTION_POINTERS>() as SIZE_T,
            core::ptr::null_mut::<ULONG_PTR>(),
        );
        ReadProcessMemory(
            (*(*dc).process).handle,
            ep.ExceptionRecord as LPCVOID,
            core::ptr::addr_of_mut!(rec) as LPVOID,
            core::mem::size_of::<EXCEPTION_RECORD>() as SIZE_T,
            core::ptr::null_mut::<ULONG_PTR>(),
        );
        ReadProcessMemory(
            (*(*dc).process).handle,
            ep.ContextRecord as LPCVOID,
            core::ptr::addr_of_mut!(ctx) as LPVOID,
            core::mem::size_of::<CONTEXT>() as SIZE_T,
            core::ptr::null_mut::<ULONG_PTR>(),
        );
        prec = core::ptr::addr_of_mut!(rec);
        pctx = core::ptr::addr_of_mut!(ctx);
    } else {
        prec = (*(*except).ExceptionPointers).ExceptionRecord as *mut EXCEPTION_RECORD;
        pctx = (*(*except).ExceptionPointers).ContextRecord as *mut CONTEXT;
    }
    mdExcpt.ExceptionRecord.ExceptionCode = (*prec).ExceptionCode as ULONG;
    mdExcpt.ExceptionRecord.ExceptionFlags = (*prec).ExceptionFlags as ULONG;
    mdExcpt.ExceptionRecord.ExceptionRecord = (*prec).ExceptionRecord as DWORD_PTR as ULONG64;
    mdExcpt.ExceptionRecord.ExceptionAddress = (*prec).ExceptionAddress as DWORD_PTR as ULONG64;
    mdExcpt.ExceptionRecord.NumberParameters = (*prec).NumberParameters as ULONG;
    mdExcpt.ExceptionRecord.__unusedAlignment = 0 as ULONG;
    i = 0 as DWORD;
    while i < mdExcpt.ExceptionRecord.NumberParameters {
        mdExcpt.ExceptionRecord.ExceptionInformation[i as usize] =
            (*prec).ExceptionInformation[i as usize] as ULONG64;
        i = i.wrapping_add(1);
    }
    mdExcpt.ThreadContext.DataSize = core::mem::size_of::<CONTEXT>() as ULONG;
    mdExcpt.ThreadContext.Rva = ((*dc).rva as usize)
        .wrapping_add(core::mem::size_of::<MINIDUMP_EXCEPTION_STREAM>() as usize)
        as RVA;

    append(
        dc,
        core::ptr::addr_of_mut!(mdExcpt) as *const ::core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_EXCEPTION_STREAM>() as ::core::ffi::c_uint,
    );
    append(
        dc,
        pctx as *const ::core::ffi::c_void,
        core::mem::size_of::<CONTEXT>() as ::core::ffi::c_uint,
    );
    return core::mem::size_of::<MINIDUMP_EXCEPTION_STREAM>() as ::core::ffi::c_uint;
}

unsafe extern "C" fn dump_modules(mut dc: *mut dump_context, mut dump_elf: BOOL) -> ::core::ffi::c_uint {
    let mut mdModule: MINIDUMP_MODULE = core::mem::zeroed();
    let mut mdModuleList: MINIDUMP_MODULE_LIST = core::mem::zeroed();
    let mut tmp: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut ms: *mut MINIDUMP_STRING =
        core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char as *mut MINIDUMP_STRING;
    let mut i: ULONG = 0;
    let mut nmod: ULONG = 0;
    let mut rva_base: RVA = 0;
    let mut flags_out: DWORD = 0;
    let mut sz: ::core::ffi::c_uint = 0;

    nmod = 0 as ULONG;
    i = nmod;
    while i < (*dc).num_modules as ULONG {
        if ((*(*dc).modules.offset(i as isize)).is_elf != 0 && dump_elf != 0)
            || ((*(*dc).modules.offset(i as isize)).is_elf == 0 && dump_elf == 0)
        {
            nmod = nmod.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    mdModuleList.NumberOfModules = 0 as ULONG;

    rva_base = (*dc).rva;
    sz = ((::core::mem::size_of::<ULONG>() as usize).wrapping_add(
        (::core::mem::size_of::<MINIDUMP_MODULE>() as usize).wrapping_mul(nmod as usize),
    )) as ::core::ffi::c_uint;
    (*dc).rva = (*dc).rva.wrapping_add(sz as RVA);

    i = 0 as ULONG;
    while i < (*dc).num_modules as ULONG {
        'body: {
            if ((*(*dc).modules.offset(i as isize)).is_elf != 0 && dump_elf == 0)
                || ((*(*dc).modules.offset(i as isize)).is_elf == 0 && dump_elf != 0)
            {
                break 'body;
            }

            flags_out = ModuleWriteModule as DWORD
                | ModuleWriteMiscRecord as DWORD
                | ModuleWriteCvRecord as DWORD;
            if ((*dc).type_ as DWORD & MiniDumpWithDataSegs as DWORD) != 0 {
                flags_out |= ModuleWriteDataSeg as DWORD;
            }
            if ((*dc).type_ as DWORD & MiniDumpWithProcessThreadData as DWORD) != 0 {
                flags_out |= ModuleWriteTlsData as DWORD;
            }
            if ((*dc).type_ as DWORD & MiniDumpWithCodeSegs as DWORD) != 0 {
                flags_out |= ModuleWriteCodeSegs as DWORD;
            }

            (*ms).Length = (((lstrlenW(
                core::ptr::addr_of_mut!((*(*dc).modules.offset(i as isize)).name) as *mut WCHAR
                    as LPCWSTR,
            ) + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize))
                as ULONG;
            if (::core::mem::size_of::<ULONG>() as usize).wrapping_add((*ms).Length as usize)
                > ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as usize
            {
                FIXME!("Buffer overflow!!!\n");
            }
            lstrcpyW(
                core::ptr::addr_of_mut!((*ms).Buffer) as *mut WCHAR as LPWSTR,
                core::ptr::addr_of_mut!((*(*dc).modules.offset(i as isize)).name) as *mut WCHAR
                    as LPCWSTR,
            );

            if !(*dc).cb.is_null() {
                let mut cbin: MINIDUMP_CALLBACK_INPUT = core::mem::zeroed();
                let mut cbout: MINIDUMP_CALLBACK_OUTPUT = core::mem::zeroed();

                // MINIDUMP_CALLBACK_INPUT is pack(4) around an amd64 CONTEXT, so the island reaches
                // its fields through clang-offset accessors; packed fields are written unaligned.
                let pcbin: *mut MINIDUMP_CALLBACK_INPUT = &raw mut cbin;
                core::ptr::write_unaligned(MINIDUMP_CALLBACK_INPUT::ProcessId(pcbin), (*dc).pid as ULONG);
                core::ptr::write_unaligned(MINIDUMP_CALLBACK_INPUT::ProcessHandle(pcbin), (*(*dc).process).handle);
                core::ptr::write_unaligned(MINIDUMP_CALLBACK_INPUT::CallbackType(pcbin), ModuleCallback as ULONG);

                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.FullPath =
                    core::ptr::addr_of_mut!((*ms).Buffer) as *mut WCHAR as PWCHAR;
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.BaseOfImage = (*(*dc).modules.offset(i as isize)).base;
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.SizeOfImage = (*(*dc).modules.offset(i as isize)).size;
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.CheckSum = (*(*dc).modules.offset(i as isize)).checksum as ULONG;
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.TimeDateStamp =
                    (*(*dc).modules.offset(i as isize)).timestamp as ULONG;
                memset(
                    core::ptr::addr_of_mut!((*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.VersionInfo) as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<VS_FIXEDFILEINFO>() as size_t,
                );
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.CvRecord = core::ptr::null_mut();
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.SizeOfCvRecord = 0 as ULONG;
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.MiscRecord = core::ptr::null_mut();
                (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Module.SizeOfMiscRecord = 0 as ULONG;

                cbout.u.ModuleWriteFlags = flags_out as ULONG;
                if (*(*dc).cb)
                    .CallbackRoutine
                    .unwrap_unchecked()(
                    (*(*dc).cb).CallbackParam as PVOID,
                    pcbin,
                    core::ptr::addr_of_mut!(cbout),
                ) == 0
                {
                    break 'body;
                }
                flags_out &= cbout.u.ModuleWriteFlags as DWORD;
            }

            if flags_out & ModuleWriteModule as DWORD != 0 {
                /* fetch CPU dependent module info (like UNWIND_INFO) */
                (*dbghelp_current_cpu)
                    .fetch_minidump_module
                    .unwrap_unchecked()(
                    dc,
                    i as ::core::ffi::c_uint,
                    flags_out as ::core::ffi::c_uint,
                );

                mdModule.BaseOfImage = (*(*dc).modules.offset(i as isize)).base;
                mdModule.SizeOfImage = (*(*dc).modules.offset(i as isize)).size;
                mdModule.CheckSum = (*(*dc).modules.offset(i as isize)).checksum as ULONG;
                mdModule.TimeDateStamp = (*(*dc).modules.offset(i as isize)).timestamp as ULONG;
                mdModule.ModuleNameRva = (*dc).rva;
                (*ms).Length = ((*ms).Length as ::core::ffi::c_ulonglong).wrapping_sub(
                    ::core::mem::size_of::<WCHAR>() as usize as ::core::ffi::c_ulonglong,
                ) as ULONG;
                append(
                    dc,
                    ms as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<ULONG>() as usize)
                        .wrapping_add((*ms).Length as usize)
                        .wrapping_add(::core::mem::size_of::<WCHAR>() as usize)
                        as ::core::ffi::c_uint,
                );
                fetch_module_versioninfo(
                    core::ptr::addr_of_mut!((*ms).Buffer) as *mut WCHAR as LPCWSTR,
                    core::ptr::addr_of_mut!(mdModule.VersionInfo),
                );
                mdModule.CvRecord.DataSize = 0 as ULONG; /* FIXME */
                mdModule.CvRecord.Rva = 0 as RVA; /* FIXME */
                mdModule.MiscRecord.DataSize = 0 as ULONG; /* FIXME */
                mdModule.MiscRecord.Rva = 0 as RVA; /* FIXME */
                mdModule.Reserved0 = 0 as ULONG64; /* FIXME */
                mdModule.Reserved1 = 0 as ULONG64; /* FIXME */

                let fresh24 = mdModuleList.NumberOfModules;
                mdModuleList.NumberOfModules = mdModuleList.NumberOfModules.wrapping_add(1);
                writeat(
                    dc,
                    (rva_base as usize)
                        .wrapping_add(::core::mem::size_of::<ULONG>() as usize)
                        .wrapping_add(
                            (fresh24 as usize)
                                .wrapping_mul(::core::mem::size_of::<MINIDUMP_MODULE>() as usize),
                        ) as RVA,
                    core::ptr::addr_of_mut!(mdModule) as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<MINIDUMP_MODULE>() as ::core::ffi::c_uint,
                );
            }
        }
        i = i.wrapping_add(1);
    }

    writeat(
        dc,
        rva_base,
        core::ptr::addr_of_mut!(mdModuleList.NumberOfModules) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ULONG>() as ::core::ffi::c_uint,
    );

    return sz;
}

// minidump.c:562-621: the cpuid helpers. `#ifdef __i386__` -> (`#ifdef __REACTOS__` arm, live) the
// MSVC intrinsics; `#else` (amd64, arm64) -> stubs, so have_x86cpuid() is 0 and X86CpuInfo stays
// zeroed there, exactly as in the C. `__cpuid(int*, ax)` writes EAX,EBX,ECX,EDX into p[0..4].
#[cfg(target_arch = "x86")]
#[allow(deprecated)]
unsafe extern "C" fn do_x86cpuid(ax: ::core::ffi::c_uint, p: *mut ::core::ffi::c_uint) {
    let r = core::arch::x86::__cpuid(ax);
    *p.add(0) = r.eax;
    *p.add(1) = r.ebx;
    *p.add(2) = r.ecx;
    *p.add(3) = r.edx;
}

#[cfg(target_arch = "x86")]
#[allow(deprecated)]
unsafe extern "C" fn have_x86cpuid() -> ::core::ffi::c_int {
    let CallerFlags: ULONG;
    let Flags: ULONG;

    /* Read the original flags, and add the CPUID bit */
    CallerFlags = (core::arch::x86::__readeflags() as ULONG) ^ 0x200000;
    core::arch::x86::__writeeflags(CallerFlags as _);

    /* Read our flags now */
    Flags = core::arch::x86::__readeflags() as ULONG;

    /* Check if the bit stuck */
    return ((((CallerFlags ^ Flags) >> 21) & 1) ^ 1) as ::core::ffi::c_int;
}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn do_x86cpuid(_ax: ::core::ffi::c_uint, _p: *mut ::core::ffi::c_uint) {}

#[cfg(not(target_arch = "x86"))]
unsafe extern "C" fn have_x86cpuid() -> ::core::ffi::c_int {
    return 0;
}

unsafe extern "C" fn dump_system_info(dc: *mut dump_context) -> ::core::ffi::c_uint {
    let mut mdSysInfo: MINIDUMP_SYSTEM_INFO = ::core::mem::zeroed();
    let mut sysInfo: SYSTEM_INFO = ::core::mem::zeroed();
    let mut osInfo: OSVERSIONINFOW = ::core::mem::zeroed();
    let mut written: DWORD = 0;
    let mut slen: ULONG = 0;
    let mut wine_extra: DWORD = 0;

    let mut wine_get_build_id_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut wine_get_host_version_ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut build_id: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut sys_name: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut release_name: *const ::core::ffi::c_char = ::core::ptr::null();

    GetSystemInfo(&raw mut sysInfo);
    osInfo.dwOSVersionInfoSize = ::core::mem::size_of::<OSVERSIONINFOW>() as DWORD;
    GetVersionExW(&raw mut osInfo);

    wine_get_build_id_ptr = ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
        GetProcAddress(
            GetModuleHandleA(b"ntdll.dll\0".as_ptr() as LPCSTR) as HINSTANCE,
            b"wine_get_build_id\0".as_ptr() as LPCSTR,
        ),
    );
    wine_get_host_version_ptr = ::core::mem::transmute::<FARPROC, *mut ::core::ffi::c_void>(
        GetProcAddress(
            GetModuleHandleA(b"ntdll.dll\0".as_ptr() as LPCSTR) as HINSTANCE,
            b"wine_get_host_version\0".as_ptr() as LPCSTR,
        ),
    );
    if !wine_get_build_id_ptr.is_null() && !wine_get_host_version_ptr.is_null() {
        let wine_get_build_id: unsafe extern "C" fn() -> *const ::core::ffi::c_char =
            ::core::mem::transmute(wine_get_build_id_ptr);
        let wine_get_host_version: unsafe extern "C" fn(
            *mut *const ::core::ffi::c_char,
            *mut *const ::core::ffi::c_char,
        ) = ::core::mem::transmute(wine_get_host_version_ptr);

        /* cheat minidump system information by adding specific wine information */
        wine_extra = 4
            + 4 * (::core::mem::size_of::<ULONG>() as DWORD);
        build_id = wine_get_build_id();
        wine_get_host_version(&raw mut sys_name, &raw mut release_name);
        wine_extra += (strlen(build_id)
            + 1
            + strlen(sys_name)
            + 1
            + strlen(release_name)
            + 1) as DWORD;
    }

    mdSysInfo.ProcessorArchitecture = sysInfo.__bindgen_anon_1.__bindgen_anon_1.wProcessorArchitecture as USHORT;
    mdSysInfo.ProcessorLevel = sysInfo.wProcessorLevel as USHORT;
    mdSysInfo.ProcessorRevision = sysInfo.wProcessorRevision as USHORT;
    mdSysInfo.u.s.NumberOfProcessors = sysInfo.dwNumberOfProcessors as UCHAR;
    mdSysInfo.u.s.ProductType = VER_NT_WORKSTATION as u8; /* FIXME */
    mdSysInfo.MajorVersion = osInfo.dwMajorVersion as ULONG;
    mdSysInfo.MinorVersion = osInfo.dwMinorVersion as ULONG;
    mdSysInfo.BuildNumber = osInfo.dwBuildNumber as ULONG;
    mdSysInfo.PlatformId = osInfo.dwPlatformId as ULONG;

    mdSysInfo.CSDVersionRva = (((*dc).rva as usize)
        .wrapping_add(::core::mem::size_of::<MINIDUMP_SYSTEM_INFO>())
        .wrapping_add(wine_extra as usize)) as RVA;
    mdSysInfo.u1.Reserved1 = 0;
    mdSysInfo.u1.s.SuiteMask = VER_SUITE_TERMINAL as u16;

    // minidump.c:672: unconditional in the C; have_x86cpuid() is 0 off i386 (see the helpers).
    if have_x86cpuid() != 0 {
        let mut regs0: [::core::ffi::c_uint; 4] = [0; 4];
        let mut regs1: [::core::ffi::c_uint; 4] = [0; 4];

        do_x86cpuid(0, &raw mut regs0 as *mut ::core::ffi::c_uint);
        mdSysInfo.Cpu.X86CpuInfo.VendorId[0] =
            regs0[1] as ULONG;
        mdSysInfo.Cpu.X86CpuInfo.VendorId[1] =
            regs0[3] as ULONG;
        mdSysInfo.Cpu.X86CpuInfo.VendorId[2] =
            regs0[2] as ULONG;
        do_x86cpuid(1, &raw mut regs1 as *mut ::core::ffi::c_uint);
        mdSysInfo.Cpu.X86CpuInfo.VersionInformation =
            regs1[0] as ULONG;
        mdSysInfo.Cpu.X86CpuInfo.FeatureInformation =
            regs1[3] as ULONG;
        mdSysInfo.Cpu.X86CpuInfo.AMDExtendedCpuFeatures = 0;
        if regs0[1] == 0x68747541 /* "Auth" */ &&
            regs0[3] == 0x69746e65 /* "enti" */ &&
            regs0[2] == 0x444d4163 /* "cAMD" */
        {
            do_x86cpuid(0x80000000, &raw mut regs1 as *mut ::core::ffi::c_uint); /* get vendor cpuid level */
            if regs1[0] >= 0x80000001 {
                do_x86cpuid(0x80000001, &raw mut regs1 as *mut ::core::ffi::c_uint); /* get vendor features */
                mdSysInfo.Cpu.X86CpuInfo.AMDExtendedCpuFeatures =
                    regs1[3] as ULONG;
            }
        }
    } else {
        let mut i: ::core::ffi::c_uint = 0;
        let mut one: ULONG64 = 1;

        mdSysInfo.Cpu.OtherCpuInfo.ProcessorFeatures[0] = 0;
        mdSysInfo.Cpu.OtherCpuInfo.ProcessorFeatures[1] = 0;

        i = 0;
        while (i as usize)
            < (::core::mem::size_of_val(
                &{ mdSysInfo.Cpu.OtherCpuInfo.ProcessorFeatures[0] },
            ))
            .wrapping_mul(8 as usize)
        {
            if IsProcessorFeaturePresent(i) != 0 {
                mdSysInfo.Cpu.OtherCpuInfo.ProcessorFeatures[0] |= one << i;
            }
            i = i.wrapping_add(1);
        }
    }
    append(
        dc,
        &raw mut mdSysInfo as *const ::core::ffi::c_void,
        ::core::mem::size_of::<MINIDUMP_SYSTEM_INFO>() as ::core::ffi::c_uint,
    );

    /* write Wine specific system information just behind the structure, and before any string */
    if wine_extra != 0 {
        static code: [::core::ffi::c_char; 4] = [
            b'W' as ::core::ffi::c_char,
            b'I' as ::core::ffi::c_char,
            b'N' as ::core::ffi::c_char,
            b'E' as ::core::ffi::c_char,
        ];

        WriteFile(
            (*dc).hFile,
            &raw const code as *const ::core::ffi::c_char as LPCVOID,
            4 as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        /* number of sub-info, so that we can extend structure if needed */
        slen = 3;
        WriteFile(
            (*dc).hFile,
            &raw mut slen as LPCVOID,
            ::core::mem::size_of::<ULONG>() as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        /* we store offsets from just after the WINE marker */
        slen = 4 * (::core::mem::size_of::<DWORD>() as ULONG);
        WriteFile(
            (*dc).hFile,
            &raw mut slen as LPCVOID,
            ::core::mem::size_of::<ULONG>() as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        slen += (strlen(build_id) + 1) as ULONG;
        WriteFile(
            (*dc).hFile,
            &raw mut slen as LPCVOID,
            ::core::mem::size_of::<ULONG>() as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        slen += (strlen(sys_name) + 1) as ULONG;
        WriteFile(
            (*dc).hFile,
            &raw mut slen as LPCVOID,
            ::core::mem::size_of::<ULONG>() as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        WriteFile(
            (*dc).hFile,
            build_id as LPCVOID,
            (strlen(build_id) + 1) as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        WriteFile(
            (*dc).hFile,
            sys_name as LPCVOID,
            (strlen(sys_name) + 1) as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        WriteFile(
            (*dc).hFile,
            release_name as LPCVOID,
            (strlen(release_name) + 1) as DWORD,
            &raw mut written,
            ::core::ptr::null_mut(),
        );
        (*dc).rva = ((*dc).rva as DWORD).wrapping_add(wine_extra) as RVA;
    }

    /* write the service pack version string after this stream.  It is referenced within the
       stream by its RVA in the file. */
    slen = ((lstrlenW(&raw mut osInfo.szCSDVersion as *mut WCHAR as LPCWSTR)
        as usize)
        .wrapping_mul(::core::mem::size_of::<WCHAR>())) as ULONG;
    WriteFile(
        (*dc).hFile,
        &raw mut slen as LPCVOID,
        ::core::mem::size_of::<ULONG>() as DWORD,
        &raw mut written,
        ::core::ptr::null_mut(),
    );
    WriteFile(
        (*dc).hFile,
        &raw mut osInfo.szCSDVersion as *mut WCHAR as LPCVOID,
        slen as DWORD,
        &raw mut written,
        ::core::ptr::null_mut(),
    );
    (*dc).rva = (((*dc).rva as usize)
        .wrapping_add(::core::mem::size_of::<ULONG>())
        .wrapping_add(slen as usize)) as RVA;

    return ::core::mem::size_of::<MINIDUMP_SYSTEM_INFO>() as ::core::ffi::c_uint;
}

unsafe extern "C" fn dump_threads(
    dc: *mut dump_context,
    except: *const MINIDUMP_EXCEPTION_INFORMATION,
) -> c_uint {
    let mut mdThd: MINIDUMP_THREAD = core::mem::zeroed();
    let mut mdThdList: MINIDUMP_THREAD_LIST = core::mem::zeroed();
    let mut i: c_uint = 0;
    let mut sz: c_uint = 0;
    let mut rva_base: RVA = 0;
    let mut flags_out: DWORD = 0;
    let mut ctx: CONTEXT = core::mem::zeroed();

    mdThdList.NumberOfThreads = 0;

    rva_base = (*dc).rva;
    sz = (core::mem::size_of::<ULONG>() as usize)
        .wrapping_add(((*dc).num_threads as usize).wrapping_mul(core::mem::size_of::<MINIDUMP_THREAD>() as usize))
        as c_uint;
    (*dc).rva = (*dc).rva.wrapping_add(sz as RVA);

    i = 0;
    while i < (*dc).num_threads {
        'iter: {
            fetch_thread_info(
                dc,
                i as c_int,
                except,
                core::ptr::addr_of_mut!(mdThd),
                core::ptr::addr_of_mut!(ctx),
            );

            flags_out = ThreadWriteThread | ThreadWriteStack | ThreadWriteContext | ThreadWriteInstructionWindow;
            if ((*dc).type_ & MiniDumpWithProcessThreadData) != 0 {
                flags_out |= ThreadWriteThreadData;
            }
            if ((*dc).type_ & MiniDumpWithThreadInfo) != 0 {
                flags_out |= ThreadWriteThreadInfo;
            }

            if !(*dc).cb.is_null() {
                let mut cbin: MINIDUMP_CALLBACK_INPUT = core::mem::zeroed();
                let mut cbout: MINIDUMP_CALLBACK_OUTPUT = core::mem::zeroed();

                // MINIDUMP_CALLBACK_INPUT is pack(4) around an amd64 CONTEXT, so the island reaches
                // its fields through clang-offset accessors; packed fields are written unaligned.
                let pcbin: *mut MINIDUMP_CALLBACK_INPUT = &raw mut cbin;
                core::ptr::write_unaligned(MINIDUMP_CALLBACK_INPUT::ProcessId(pcbin), (*dc).pid as ULONG);
                core::ptr::write_unaligned(MINIDUMP_CALLBACK_INPUT::ProcessHandle(pcbin), (*(*dc).process).handle);
                core::ptr::write_unaligned(MINIDUMP_CALLBACK_INPUT::CallbackType(pcbin), ThreadCallback as ULONG);
                // MINIDUMP_THREAD_CALLBACK is opaque on amd64 too (its CONTEXT sits at offset 12).
                let pthr: *mut MINIDUMP_THREAD_CALLBACK = &raw mut (*MINIDUMP_CALLBACK_INPUT::u(pcbin)).Thread;
                core::ptr::write_unaligned(MINIDUMP_THREAD_CALLBACK::ThreadId(pthr), (*(*dc).threads.offset(i as isize)).tid);
                core::ptr::write_unaligned(MINIDUMP_THREAD_CALLBACK::ThreadHandle(pthr), ::core::ptr::null_mut()); /* FIXME */
                core::ptr::write_unaligned(MINIDUMP_THREAD_CALLBACK::Context(pthr), ctx);
                core::ptr::write_unaligned(MINIDUMP_THREAD_CALLBACK::SizeOfContext(pthr), ::core::mem::size_of::<CONTEXT>() as ULONG);
                core::ptr::write_unaligned(MINIDUMP_THREAD_CALLBACK::StackBase(pthr), mdThd.Stack.StartOfMemoryRange);
                core::ptr::write_unaligned(
                    MINIDUMP_THREAD_CALLBACK::StackEnd(pthr),
                    mdThd.Stack.StartOfMemoryRange.wrapping_add(mdThd.Stack.Memory.DataSize as ULONG64),
                );

                cbout.u.ThreadWriteFlags = flags_out as ULONG;
                if ((*(*dc).cb).CallbackRoutine.unwrap_unchecked())(
                    (*(*dc).cb).CallbackParam as PVOID,
                    pcbin,
                    core::ptr::addr_of_mut!(cbout),
                ) == 0
                {
                    break 'iter;
                }
                flags_out &= cbout.u.ThreadWriteFlags as DWORD;
            }

            if (flags_out & ThreadWriteThread) != 0 {
                if ctx.ContextFlags != 0 && (flags_out & ThreadWriteContext) != 0 {
                    mdThd.ThreadContext.Rva = (*dc).rva;
                    mdThd.ThreadContext.DataSize = core::mem::size_of::<CONTEXT>() as ULONG;
                    append(
                        dc,
                        core::ptr::addr_of_mut!(ctx) as *const c_void,
                        core::mem::size_of::<CONTEXT>() as c_uint,
                    );
                }
                if mdThd.Stack.Memory.DataSize != 0 && (flags_out & ThreadWriteStack) != 0 {
                    minidump_add_memory_block(
                        dc,
                        mdThd.Stack.StartOfMemoryRange,
                        mdThd.Stack.Memory.DataSize,
                        (rva_base as usize)
                            .wrapping_add(core::mem::size_of::<ULONG>() as usize)
                            .wrapping_add((mdThdList.NumberOfThreads as usize).wrapping_mul(core::mem::size_of::<MINIDUMP_THREAD>() as usize))
                            .wrapping_add(core::mem::offset_of!(MINIDUMP_THREAD, Stack.Memory.Rva) as usize)
                            as ULONG,
                    );
                }
                writeat(
                    dc,
                    (rva_base as usize)
                        .wrapping_add(core::mem::size_of::<ULONG>() as usize)
                        .wrapping_add((mdThdList.NumberOfThreads as usize).wrapping_mul(core::mem::size_of::<MINIDUMP_THREAD>() as usize))
                        as RVA,
                    core::ptr::addr_of_mut!(mdThd) as *const c_void,
                    core::mem::size_of::<MINIDUMP_THREAD>() as c_uint,
                );
                mdThdList.NumberOfThreads = mdThdList.NumberOfThreads.wrapping_add(1);
            }

            /* fetch CPU dependent thread info (like 256 bytes around program counter */
            ((*dbghelp_current_cpu).fetch_minidump_thread.unwrap_unchecked())(
                dc,
                i,
                flags_out as c_uint,
                core::ptr::addr_of_mut!(ctx),
            );
        }
        i = i.wrapping_add(1);
    }
    writeat(
        dc,
        rva_base,
        core::ptr::addr_of_mut!(mdThdList.NumberOfThreads) as *const c_void,
        core::mem::size_of::<ULONG>() as c_uint,
    );

    return sz;
}

unsafe extern "C" fn dump_memory_info(dc: *mut dump_context) -> ::core::ffi::c_uint {
    let mut mdMemList: MINIDUMP_MEMORY_LIST = ::core::mem::zeroed();
    let mut mdMem: MINIDUMP_MEMORY_DESCRIPTOR = ::core::mem::zeroed();
    let mut written: DWORD = 0;
    let mut i: ::core::ffi::c_uint;
    let mut pos: ::core::ffi::c_uint;
    let mut len: ::core::ffi::c_uint;
    let mut sz: ::core::ffi::c_uint;
    let mut rva_base: RVA;
    let mut tmp: [::core::ffi::c_char; 1024] = [0; 1024];

    mdMemList.NumberOfMemoryRanges = (*dc).num_mem as ULONG;
    append(
        dc,
        ::core::ptr::addr_of_mut!(mdMemList.NumberOfMemoryRanges) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ULONG>() as ::core::ffi::c_uint,
    );
    rva_base = (*dc).rva;
    sz = (mdMemList.NumberOfMemoryRanges as ::core::ffi::c_uint)
        .wrapping_mul(::core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR>() as ::core::ffi::c_uint);
    (*dc).rva = (*dc).rva.wrapping_add(sz as RVA);
    sz = sz.wrapping_add(::core::mem::size_of::<ULONG>() as ::core::ffi::c_uint);

    i = 0 as ::core::ffi::c_uint;
    while i < (*dc).num_mem {
        mdMem.StartOfMemoryRange = (*(*dc).mem.offset(i as isize)).base;
        mdMem.Memory.Rva = (*dc).rva;
        mdMem.Memory.DataSize = (*(*dc).mem.offset(i as isize)).size;
        SetFilePointer(
            (*dc).hFile,
            (*dc).rva as LONG,
            FILE_BEGIN as *mut LONG,
            FILE_BEGIN as DWORD,
        );
        pos = 0 as ::core::ffi::c_uint;
        while (pos as ULONG) < (*(*dc).mem.offset(i as isize)).size {
            len = min!(
                (*(*dc).mem.offset(i as isize)).size.wrapping_sub(pos as ULONG) as ::core::ffi::c_uint,
                ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_uint,
            ) as ::core::ffi::c_uint;
            if read_process_memory(
                (*dc).process,
                ((*(*dc).mem.offset(i as isize)).base as UINT64).wrapping_add(pos as UINT64),
                ::core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_void,
                len as size_t,
            ) != 0
            {
                WriteFile(
                    (*dc).hFile,
                    ::core::ptr::addr_of_mut!(tmp) as LPCVOID,
                    len as DWORD,
                    ::core::ptr::addr_of_mut!(written),
                    ::core::ptr::null_mut::<_OVERLAPPED>(),
                );
            }
            pos = pos.wrapping_add(
                ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_uint,
            );
        }
        (*dc).rva = (*dc).rva.wrapping_add(mdMem.Memory.DataSize as RVA);
        writeat(
            dc,
            (rva_base as usize).wrapping_add(
                (i as usize).wrapping_mul(::core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR>() as usize),
            ) as RVA,
            ::core::ptr::addr_of_mut!(mdMem) as *const ::core::ffi::c_void,
            ::core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR>() as ::core::ffi::c_uint,
        );
        if (*(*dc).mem.offset(i as isize)).rva != 0 {
            writeat(
                dc,
                (*(*dc).mem.offset(i as isize)).rva as RVA,
                ::core::ptr::addr_of_mut!(mdMem.Memory.Rva) as *const ::core::ffi::c_void,
                ::core::mem::size_of::<RVA>() as ::core::ffi::c_uint,
            );
        }
        i = i.wrapping_add(1);
    }

    return sz;
}

unsafe extern "C" fn dump_memory64_info(dc: *mut dump_context) -> ::core::ffi::c_uint {
    let mut mdMem64List: MINIDUMP_MEMORY64_LIST = core::mem::zeroed();
    let mut mdMem64: MINIDUMP_MEMORY_DESCRIPTOR64 = core::mem::zeroed();
    let mut written: DWORD = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_uint = 0;
    let mut sz: ::core::ffi::c_uint = 0;
    let mut rva_base: RVA = 0;
    let mut tmp: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut pos: ULONG64 = 0;
    let mut filepos: LARGE_INTEGER = core::mem::zeroed();

    sz = (core::mem::size_of::<ULONG64>() as usize)
        .wrapping_add(core::mem::size_of::<RVA64>() as usize)
        .wrapping_add(
            ((*dc).num_mem64 as usize)
                .wrapping_mul(core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR64>() as usize),
        ) as ::core::ffi::c_uint;

    mdMem64List.NumberOfMemoryRanges = (*dc).num_mem64 as ULONG64;
    mdMem64List.BaseRva = (*dc).rva.wrapping_add(sz as RVA) as RVA64;

    append(
        dc,
        core::ptr::addr_of_mut!(mdMem64List.NumberOfMemoryRanges) as *const ::core::ffi::c_void,
        core::mem::size_of::<ULONG64>() as ::core::ffi::c_uint,
    );
    append(
        dc,
        core::ptr::addr_of_mut!(mdMem64List.BaseRva) as *const ::core::ffi::c_void,
        core::mem::size_of::<RVA64>() as ::core::ffi::c_uint,
    );

    rva_base = (*dc).rva;
    (*dc).rva = ((*dc).rva as ::core::ffi::c_ulonglong).wrapping_add(
        ((*dc).num_mem64 as usize)
            .wrapping_mul(core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR64>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as RVA;

    /* dc->rva is not updated past this point. The end of the dump
     * is just the full memory data. */
    filepos.QuadPart = (*dc).rva as LONGLONG;
    i = 0 as ::core::ffi::c_uint;
    while i < (*dc).num_mem64 {
        mdMem64.StartOfMemoryRange = (*(*dc).mem64.offset(i as isize)).base;
        mdMem64.DataSize = (*(*dc).mem64.offset(i as isize)).size;
        SetFilePointerEx(
            (*dc).hFile,
            filepos,
            core::ptr::null_mut::<LARGE_INTEGER>(),
            FILE_BEGIN as DWORD,
        );
        pos = 0 as ULONG64;
        while pos < (*(*dc).mem64.offset(i as isize)).size {
            len = min!(
                (*(*dc).mem64.offset(i as isize)).size.wrapping_sub(pos),
                core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ULONG64,
            ) as ::core::ffi::c_uint;
            if read_process_memory(
                (*dc).process,
                ((*(*dc).mem64.offset(i as isize)).base as UINT64).wrapping_add(pos as UINT64),
                core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_void,
                len as size_t,
            ) != 0
            {
                WriteFile(
                    (*dc).hFile,
                    core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char as LPCVOID,
                    len as DWORD,
                    core::ptr::addr_of_mut!(written),
                    core::ptr::null_mut::<OVERLAPPED>(),
                );
            }
            pos = pos.wrapping_add(
                core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ULONG64,
            );
        }
        filepos.QuadPart = (filepos.QuadPart as ULONG64).wrapping_add(mdMem64.DataSize) as LONGLONG;
        writeat(
            dc,
            (rva_base as usize).wrapping_add(
                (i as usize).wrapping_mul(core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR64>() as usize),
            ) as RVA,
            core::ptr::addr_of_mut!(mdMem64) as *const ::core::ffi::c_void,
            core::mem::size_of::<MINIDUMP_MEMORY_DESCRIPTOR64>() as ::core::ffi::c_uint,
        );
        i = i.wrapping_add(1);
    }

    return sz;
}

unsafe extern "C" fn dump_misc_info(dc: *mut dump_context) -> ::core::ffi::c_uint {
    let mut mmi: MINIDUMP_MISC_INFO = core::mem::zeroed();

    mmi.SizeOfInfo = core::mem::size_of::<MINIDUMP_MISC_INFO>() as ULONG;
    mmi.Flags1 = MINIDUMP_MISC1_PROCESS_ID as ULONG;
    mmi.ProcessId = (*dc).pid as ULONG;
    /* FIXME: create/user/kernel time */
    mmi.ProcessCreateTime = 0 as ULONG;
    mmi.ProcessKernelTime = 0 as ULONG;
    mmi.ProcessUserTime = 0 as ULONG;

    append(dc, &raw mut mmi as *const core::ffi::c_void, core::mem::size_of::<MINIDUMP_MISC_INFO>() as ::core::ffi::c_uint);
    return core::mem::size_of::<MINIDUMP_MISC_INFO>() as ::core::ffi::c_uint;
}

#[no_mangle]
pub unsafe extern "system" fn MiniDumpWriteDump(hProcess: HANDLE, pid: DWORD, hFile: HANDLE, DumpType: MINIDUMP_TYPE, ExceptionParam: PMINIDUMP_EXCEPTION_INFORMATION, UserStreamParam: PMINIDUMP_USER_STREAM_INFORMATION, CallbackParam: PMINIDUMP_CALLBACK_INFORMATION) -> BOOL {
    static mut emptyDir: MINIDUMP_DIRECTORY = MINIDUMP_DIRECTORY {
        StreamType: UnusedStream,
        Location: MINIDUMP_LOCATION_DESCRIPTOR {
            DataSize: 0,
            Rva: 0,
        },
    };
    let mut mdHead: MINIDUMP_HEADER = core::mem::zeroed();
    let mut mdDir: MINIDUMP_DIRECTORY = core::mem::zeroed();
    let mut i: DWORD;
    let mut nStreams: DWORD;
    let mut idx_stream: DWORD;
    let mut dc: dump_context = core::mem::zeroed();
    let mut sym_initialized: BOOL = FALSE;

    dc.process = process_find_by_handle(hProcess);
    if dc.process.is_null() {
        sym_initialized = SymInitializeW(hProcess, core::ptr::null(), TRUE);
        if sym_initialized == 0 {
            WARN!("failed to initialize process\n");
            return FALSE;
        }
        dc.process = process_find_by_handle(hProcess);
    }

    dc.hFile = hFile;
    dc.pid = pid;
    dc.modules = core::ptr::null_mut();
    dc.num_modules = 0;
    dc.alloc_modules = 0;
    dc.threads = core::ptr::null_mut();
    dc.num_threads = 0;
    dc.cb = CallbackParam;
    dc.type_ = DumpType;
    dc.mem = core::ptr::null_mut();
    dc.num_mem = 0;
    dc.alloc_mem = 0;
    dc.mem64 = core::ptr::null_mut();
    dc.num_mem64 = 0;
    dc.alloc_mem64 = 0;
    dc.rva = 0;

    if fetch_process_info(core::ptr::addr_of_mut!(dc)) == 0 {
        return FALSE;
    }
    fetch_modules_info(core::ptr::addr_of_mut!(dc));

    /* 1) init */
    nStreams = (6
        + (if !ExceptionParam.is_null() { 1 } else { 0 })
        + (if !UserStreamParam.is_null() { (*UserStreamParam).UserStreamCount } else { 0 })) as DWORD;

    /* pad the directory size to a multiple of 4 for alignment purposes */
    nStreams = (nStreams + 3) & !(3);

    if (DumpType & MiniDumpWithDataSegs) != 0 {
        FIXME!("NIY MiniDumpWithDataSegs\n");
    }
    if (DumpType & MiniDumpWithHandleData) != 0 {
        FIXME!("NIY MiniDumpWithHandleData\n");
    }
    if (DumpType & MiniDumpFilterMemory) != 0 {
        FIXME!("NIY MiniDumpFilterMemory\n");
    }
    if (DumpType & MiniDumpScanMemory) != 0 {
        FIXME!("NIY MiniDumpScanMemory\n");
    }

    /* 2) write header */
    mdHead.Signature = MINIDUMP_SIGNATURE;
    mdHead.Version = MINIDUMP_VERSION;
    mdHead.NumberOfStreams = nStreams;
    mdHead.CheckSum = 0;
    mdHead.StreamDirectoryRva = core::mem::size_of::<MINIDUMP_HEADER>() as RVA;
    mdHead.u.TimeDateStamp = time(core::ptr::null_mut()) as DWORD;
    mdHead.Flags = DumpType as ULONG64;
    append(
        core::ptr::addr_of_mut!(dc),
        core::ptr::addr_of!(mdHead) as *const core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_HEADER>() as u32,
    );

    /* 3) write stream directories */
    dc.rva = dc.rva.wrapping_add(nStreams * core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32);
    idx_stream = 0;

    /* 3.1) write data stream directories */

    /* must be first in minidump */
    mdDir.StreamType = SystemInfoStream;
    mdDir.Location.Rva = dc.rva;
    mdDir.Location.DataSize = dump_system_info(core::ptr::addr_of_mut!(dc));
    let fresh0 = idx_stream;
    idx_stream = idx_stream.wrapping_add(1);
    writeat(
        core::ptr::addr_of_mut!(dc),
        mdHead.StreamDirectoryRva.wrapping_add(fresh0.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
        core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
    );

    mdDir.StreamType = ThreadListStream;
    mdDir.Location.Rva = dc.rva;
    mdDir.Location.DataSize = dump_threads(core::ptr::addr_of_mut!(dc), ExceptionParam);
    let fresh1 = idx_stream;
    idx_stream = idx_stream.wrapping_add(1);
    writeat(
        core::ptr::addr_of_mut!(dc),
        mdHead.StreamDirectoryRva.wrapping_add(fresh1.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
        core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
    );

    mdDir.StreamType = ModuleListStream;
    mdDir.Location.Rva = dc.rva;
    mdDir.Location.DataSize = dump_modules(core::ptr::addr_of_mut!(dc), FALSE);
    let fresh2 = idx_stream;
    idx_stream = idx_stream.wrapping_add(1);
    writeat(
        core::ptr::addr_of_mut!(dc),
        mdHead.StreamDirectoryRva.wrapping_add(fresh2.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
        core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
    );

    mdDir.StreamType = 0xfff0; /* FIXME: this is part of MS reserved streams */
    mdDir.Location.Rva = dc.rva;
    mdDir.Location.DataSize = dump_modules(core::ptr::addr_of_mut!(dc), TRUE);
    let fresh3 = idx_stream;
    idx_stream = idx_stream.wrapping_add(1);
    writeat(
        core::ptr::addr_of_mut!(dc),
        mdHead.StreamDirectoryRva.wrapping_add(fresh3.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
        core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
    );

    if (DumpType & MiniDumpWithFullMemory) == 0 {
        mdDir.StreamType = MemoryListStream;
        mdDir.Location.Rva = dc.rva;
        mdDir.Location.DataSize = dump_memory_info(core::ptr::addr_of_mut!(dc));
        let fresh4 = idx_stream;
        idx_stream = idx_stream.wrapping_add(1);
        writeat(
            core::ptr::addr_of_mut!(dc),
            mdHead.StreamDirectoryRva.wrapping_add(fresh4.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
            core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
            core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
        );
    }

    mdDir.StreamType = MiscInfoStream;
    mdDir.Location.Rva = dc.rva;
    mdDir.Location.DataSize = dump_misc_info(core::ptr::addr_of_mut!(dc));
    let fresh5 = idx_stream;
    idx_stream = idx_stream.wrapping_add(1);
    writeat(
        core::ptr::addr_of_mut!(dc),
        mdHead.StreamDirectoryRva.wrapping_add(fresh5.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
        core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
        core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
    );

    /* 3.2) write exception information (if any) */
    if !ExceptionParam.is_null() {
        mdDir.StreamType = ExceptionStream;
        mdDir.Location.Rva = dc.rva;
        mdDir.Location.DataSize = dump_exception_info(core::ptr::addr_of_mut!(dc), ExceptionParam);
        let fresh6 = idx_stream;
        idx_stream = idx_stream.wrapping_add(1);
        writeat(
            core::ptr::addr_of_mut!(dc),
            mdHead.StreamDirectoryRva.wrapping_add(fresh6.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
            core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
            core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
        );
    }

    /* 3.3) write user defined streams (if any) */
    if !UserStreamParam.is_null() {
        i = 0;
        while i < (*UserStreamParam).UserStreamCount {
            mdDir.StreamType = (*(*UserStreamParam).UserStreamArray.add(i as usize)).Type;
            mdDir.Location.DataSize = (*(*UserStreamParam).UserStreamArray.add(i as usize)).BufferSize;
            mdDir.Location.Rva = dc.rva;
            let fresh7 = idx_stream;
            idx_stream = idx_stream.wrapping_add(1);
            writeat(
                core::ptr::addr_of_mut!(dc),
                mdHead.StreamDirectoryRva.wrapping_add(fresh7.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
                core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
                core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
            );
            append(
                core::ptr::addr_of_mut!(dc),
                (*(*UserStreamParam).UserStreamArray.add(i as usize)).Buffer,
                (*(*UserStreamParam).UserStreamArray.add(i as usize)).BufferSize,
            );
            i = i.wrapping_add(1);
        }
    }

    /* 3.4) write full memory (if requested) */
    if (DumpType & MiniDumpWithFullMemory) != 0 {
        fetch_memory64_info(core::ptr::addr_of_mut!(dc));

        mdDir.StreamType = Memory64ListStream;
        mdDir.Location.Rva = dc.rva;
        mdDir.Location.DataSize = dump_memory64_info(core::ptr::addr_of_mut!(dc));
        let fresh8 = idx_stream;
        idx_stream = idx_stream.wrapping_add(1);
        writeat(
            core::ptr::addr_of_mut!(dc),
            mdHead.StreamDirectoryRva.wrapping_add(fresh8.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
            core::ptr::addr_of!(mdDir) as *const core::ffi::c_void,
            core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
        );
    }

    /* fill the remaining directory entries with 0's (unused stream types) */
    /* NOTE: this should always come last in the dump! */
    i = idx_stream;
    while i < nStreams {
        writeat(
            core::ptr::addr_of_mut!(dc),
            mdHead.StreamDirectoryRva.wrapping_add(i.wrapping_mul(core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32)),
            core::ptr::addr_of!(emptyDir) as *const core::ffi::c_void,
            core::mem::size_of::<MINIDUMP_DIRECTORY>() as u32,
        );
        i = i.wrapping_add(1);
    }

    if sym_initialized != 0 {
        SymCleanup(hProcess);
    }

    HeapFree(GetProcessHeap(), 0, dc.mem as PVOID);
    HeapFree(GetProcessHeap(), 0, dc.mem64 as PVOID);
    HeapFree(GetProcessHeap(), 0, dc.modules as PVOID);
    HeapFree(GetProcessHeap(), 0, dc.threads as PVOID);

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn MiniDumpReadDumpStream(
    base: PVOID,
    str_idx: ULONG,
    pdir: *mut PMINIDUMP_DIRECTORY,
    stream: *mut PVOID,
    size: *mut ULONG,
) -> BOOL {
    let mut mdHead: *mut MINIDUMP_HEADER = base as *mut MINIDUMP_HEADER;

    if (*mdHead).Signature == MINIDUMP_SIGNATURE as DWORD {
        let mut dir: *mut MINIDUMP_DIRECTORY = core::ptr::null_mut::<MINIDUMP_DIRECTORY>();
        let mut i: DWORD;

        dir = (base as *mut core::ffi::c_char).offset((*mdHead).StreamDirectoryRva as isize)
            as *mut MINIDUMP_DIRECTORY;
        i = 0 as DWORD;
        while i < (*mdHead).NumberOfStreams {
            if (*dir).StreamType == str_idx {
                if !pdir.is_null() {
                    *pdir = dir as PMINIDUMP_DIRECTORY;
                }
                if !stream.is_null() {
                    *stream = (base as *mut core::ffi::c_char)
                        .offset((*dir).Location.Rva as isize)
                        as PVOID;
                }
                if !size.is_null() {
                    *size = (*dir).Location.DataSize;
                }
                return TRUE;
            }
            i = i.wrapping_add(1);
            dir = dir.offset(1);
        }
    }

    SetLastError(ERROR_INVALID_PARAMETER as DWORD);
    return FALSE;
}
