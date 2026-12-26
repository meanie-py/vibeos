use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp_coff) is a debug-channel macro with no runtime
// declaration to transliterate; diagnostics go through ERR!/WARN!/DPRINT1! instead.

#[repr(C)]
pub struct CoffFile {
    pub startaddr: u32,
    pub endaddr: u32,
    pub compiland: *mut symt_compiland,
    pub linetab_offset: i32,
    pub linecnt: i32,
    pub entries: *mut *mut symt,
    pub neps: i32,
    pub neps_alloc: i32,
}

pub type PCoffFile = *mut CoffFile;

#[repr(C)]
pub struct CoffFileSet {
    pub files: *mut CoffFile,
    pub nfiles: i32,
    pub nfiles_alloc: i32,
}

pub type PCoffFileSet = *mut CoffFileSet;

unsafe extern "C" fn coff_get_name(
    coff_sym: *const IMAGE_SYMBOL,
    coff_strtab: *const i8,
) -> *const i8 {
    static mut namebuff: [i8; 9] = [0; 9];
    let mut nampnt: *const i8;
    if (*coff_sym).N.Name.Short != 0 {
        memcpy(
            core::ptr::addr_of_mut!(namebuff) as *mut core::ffi::c_void,
            core::ptr::addr_of!((*coff_sym).N.ShortName) as *const core::ffi::c_void,
            8 as usize,
        );
        namebuff[8 as usize] = 0;
        nampnt = (core::ptr::addr_of_mut!(namebuff) as *mut i8).add(0 as usize) as *const i8;
    } else {
        nampnt = coff_strtab.offset((*coff_sym).N.Name.Long as isize);
    }
    if *nampnt.offset(0 as isize) as i32 == '_' as i32 {
        nampnt = nampnt.offset(1);
    }
    return nampnt;
}

unsafe extern "C" fn coff_add_file(
    coff_files: *mut CoffFileSet,
    module: *mut module,
    filename: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut file: *mut CoffFile;

    if (*coff_files).nfiles + 1 as ::core::ffi::c_int >= (*coff_files).nfiles_alloc {
        if !(*coff_files).files.is_null() {
            (*coff_files).nfiles_alloc *= 2 as ::core::ffi::c_int;
            (*coff_files).files = HeapReAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (*coff_files).files as PVOID,
                ((*coff_files).nfiles_alloc as SIZE_T)
                    .wrapping_mul(::core::mem::size_of::<CoffFile>() as SIZE_T),
            ) as *mut CoffFile;
        } else {
            (*coff_files).nfiles_alloc = 16 as ::core::ffi::c_int;
            (*coff_files).files = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ((*coff_files).nfiles_alloc as SIZE_T)
                    .wrapping_mul(::core::mem::size_of::<CoffFile>() as SIZE_T),
            ) as *mut CoffFile;
        }
    }
    file = (*coff_files).files.offset((*coff_files).nfiles as isize);
    (*file).startaddr = 0xffffffff as ::core::ffi::c_uint;
    (*file).endaddr = 0 as ::core::ffi::c_uint;
    (*file).compiland = symt_new_compiland(
        module,
        0 as ULONG_PTR,
        source_new(module, ::core::ptr::null_mut(), filename),
    );
    (*file).linetab_offset = -(1 as ::core::ffi::c_int);
    (*file).linecnt = 0 as ::core::ffi::c_int;
    (*file).entries = ::core::ptr::null_mut::<*mut symt>();
    (*file).neps_alloc = 0 as ::core::ffi::c_int;
    (*file).neps = (*file).neps_alloc;

    let fresh17 = (*coff_files).nfiles;
    (*coff_files).nfiles = (*coff_files).nfiles + 1;
    return fresh17;
}

unsafe extern "C" fn coff_add_symbol(coff_file: *mut CoffFile, sym: *mut symt) {
    if (*coff_file).neps + 1 >= (*coff_file).neps_alloc {
        if !(*coff_file).entries.is_null() {
            (*coff_file).neps_alloc *= 2;
            (*coff_file).entries = HeapReAlloc(
                GetProcessHeap(),
                0 as DWORD,
                (*coff_file).entries as PVOID,
                ((*coff_file).neps_alloc as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<*mut symt>() as SIZE_T),
            ) as *mut *mut symt;
        } else {
            (*coff_file).neps_alloc = 32;
            (*coff_file).entries = HeapAlloc(
                GetProcessHeap(),
                0 as DWORD,
                ((*coff_file).neps_alloc as SIZE_T)
                    .wrapping_mul(core::mem::size_of::<*mut symt>() as SIZE_T),
            ) as *mut *mut symt;
        }
    }
    let idx = (*coff_file).neps;
    (*coff_file).neps = idx + 1;
    *(*coff_file).entries.offset(idx as isize) = sym;
}
#[no_mangle]
pub unsafe extern "C" fn coff_process_info(msc_dbg: *const msc_debug_info) -> BOOL {
    let mut aux: *const IMAGE_AUX_SYMBOL = core::ptr::null();
    let mut coff: *const IMAGE_COFF_SYMBOLS_HEADER = core::ptr::null();
    let mut coff_linetab: *const IMAGE_LINENUMBER = core::ptr::null();
    let mut linepnt: *const IMAGE_LINENUMBER = core::ptr::null();
    let mut coff_strtab: *const ::core::ffi::c_char = core::ptr::null();
    let mut coff_sym: *const IMAGE_SYMBOL = core::ptr::null();
    let mut coff_symbols: *const IMAGE_SYMBOL = core::ptr::null();
    let mut coff_files: CoffFileSet = CoffFileSet {
        files: core::ptr::null_mut(),
        nfiles: 0,
        nfiles_alloc: 0,
    };
    let mut curr_file_idx: ::core::ffi::c_int = -1;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut linetab_indx: ::core::ffi::c_int = 0;
    let mut nampnt: *const ::core::ffi::c_char = core::ptr::null();
    let mut naux: ::core::ffi::c_int = 0;
    let mut ret: BOOL = FALSE;
    let mut addr: ULONG64 = 0;

    const _: () = assert!(core::mem::size_of::<IMAGE_SYMBOL>() == IMAGE_SIZEOF_SYMBOL as usize);
    const _: () =
        assert!(core::mem::size_of::<IMAGE_LINENUMBER>() == IMAGE_SIZEOF_LINENUMBER as usize);

    coff_files.files = core::ptr::null_mut();
    coff_files.nfiles_alloc = 0;
    coff_files.nfiles = coff_files.nfiles_alloc;

    coff = (*msc_dbg).root as *const IMAGE_COFF_SYMBOLS_HEADER;

    coff_symbols = (coff as *const ::core::ffi::c_char).offset((*coff).LvaToFirstSymbol as isize)
        as *const IMAGE_SYMBOL;
    coff_linetab = (coff as *const ::core::ffi::c_char)
        .offset((*coff).LvaToFirstLinenumber as isize)
        as *const IMAGE_LINENUMBER;
    coff_strtab =
        coff_symbols.offset((*coff).NumberOfSymbols as isize) as *const ::core::ffi::c_char;

    linetab_indx = 0;

    i = 0;
    while (i as DWORD) < (*coff).NumberOfSymbols {
        coff_sym = coff_symbols.offset(i as isize);
        naux = (*coff_sym).NumberOfAuxSymbols as ::core::ffi::c_int;

        if (*coff_sym).StorageClass as u32 == IMAGE_SYM_CLASS_FILE {
            curr_file_idx = coff_add_file(
                core::ptr::addr_of_mut!(coff_files),
                (*msc_dbg).module,
                coff_sym.offset(1 as isize) as *const ::core::ffi::c_char,
            );
            i = i.wrapping_add(naux as ::core::ffi::c_uint);
        } else {
            if curr_file_idx < 0 {
                assert!(
                    coff_files.nfiles == 0
                        && coff_files.nfiles_alloc == 0,
                );
                curr_file_idx = coff_add_file(
                    core::ptr::addr_of_mut!(coff_files),
                    (*msc_dbg).module,
                    b"<none>\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }

            /*
             * This guy marks the size and location of the text section
             * for the current file.  We need to keep track of this so
             * we can figure out what file the different global functions
             * go with.
             */
            if (*coff_sym).StorageClass as u32 == IMAGE_SYM_CLASS_STATIC
                && naux != 0
                && (*coff_sym).Type as ::core::ffi::c_int == 0
                && (*coff_sym).SectionNumber as ::core::ffi::c_int == 1
            {
                aux = coff_sym.offset(1 as isize) as *const IMAGE_AUX_SYMBOL;

                if (*coff_files.files.offset(curr_file_idx as isize)).linetab_offset
                    != -1
                {
                    /*
                     * Save this so we can still get the old name.
                     */
                    let mut fn_0: *const ::core::ffi::c_char = core::ptr::null();

                    fn_0 = source_get(
                        (*msc_dbg).module,
                        (*(*coff_files.files.offset(curr_file_idx as isize)).compiland).source,
                    );

                    /*
                     * Duplicate the file entry.  We have no way to describe
                     * multiple text sections in our current way of handling things.
                     */
                    coff_add_file(
                        core::ptr::addr_of_mut!(coff_files),
                        (*msc_dbg).module,
                        fn_0,
                    );
                } else {
                }

                if (*coff_files.files.offset(curr_file_idx as isize)).startaddr as DWORD
                    > (*coff_sym).Value
                {
                    (*coff_files.files.offset(curr_file_idx as isize)).startaddr =
                        (*coff_sym).Value as ::core::ffi::c_uint;
                }

                if ((*coff_files.files.offset(curr_file_idx as isize)).endaddr as DWORD)
                    < (*coff_sym).Value.wrapping_add((*aux).Section.Length)
                {
                    (*coff_files.files.offset(curr_file_idx as isize)).endaddr =
                        (*coff_sym).Value.wrapping_add((*aux).Section.Length)
                            as ::core::ffi::c_uint;
                }

                (*coff_files.files.offset(curr_file_idx as isize)).linetab_offset = linetab_indx;
                (*coff_files.files.offset(curr_file_idx as isize)).linecnt =
                    (*aux).Section.NumberOfLinenumbers as ::core::ffi::c_int;
                linetab_indx += (*aux).Section.NumberOfLinenumbers as ::core::ffi::c_int;
                i = i.wrapping_add(naux as ::core::ffi::c_uint);
            } else if (*coff_sym).StorageClass as u32 == IMAGE_SYM_CLASS_STATIC
                && naux == 0
                && (*coff_sym).SectionNumber as ::core::ffi::c_int == 1
            {
                /*
                 * This is a normal static function when naux == 0.
                 * Just register it.  The current file is the correct
                 * one in this instance.
                 */
                let mut base: DWORD = (*(*msc_dbg).sectp.offset(
                    ((*coff_sym).SectionNumber as ::core::ffi::c_int - 1)
                        as isize,
                ))
                .VirtualAddress;
                nampnt = coff_get_name(coff_sym, coff_strtab);

                /* FIXME: was adding symbol to this_file ??? */
                coff_add_symbol(
                    coff_files.files.offset(curr_file_idx as isize) as *mut CoffFile,
                    core::ptr::addr_of_mut!(
                        (*symt_new_function(
                            (*msc_dbg).module,
                            (*coff_files.files.offset(curr_file_idx as isize)).compiland,
                            nampnt,
                            ((*(*msc_dbg).module).module.BaseOfImage as ULONG_PTR)
                                .wrapping_add(base as ULONG_PTR)
                                .wrapping_add((*coff_sym).Value as ULONG_PTR),
                            0 as ULONG_PTR, /* FIXME */
                            core::ptr::null_mut(), /* FIXME */
                        ))
                        .symt
                    ),
                );
            } else if (*coff_sym).StorageClass as u32 == IMAGE_SYM_CLASS_EXTERNAL
                && ISFCN!((*coff_sym).Type) != 0 // ISFCN yields c_int; the C tests it as a boolean (coff.c:ISFCN in the storage-class test)
                && (*coff_sym).SectionNumber as ::core::ffi::c_int > 0
            {
                let mut compiland: *mut symt_compiland = core::ptr::null_mut();
                let mut base_0: DWORD = (*(*msc_dbg).sectp.offset(
                    ((*coff_sym).SectionNumber as ::core::ffi::c_int - 1)
                        as isize,
                ))
                .VirtualAddress;
                nampnt = coff_get_name(coff_sym, coff_strtab);

                /*
                 * Now we need to figure out which file this guy belongs to.
                 */
                j = 0;
                while j < coff_files.nfiles {
                    if (*coff_files.files.offset(j as isize)).startaddr as DWORD
                        <= base_0.wrapping_add((*coff_sym).Value)
                        && (*coff_files.files.offset(j as isize)).endaddr as DWORD
                            > base_0.wrapping_add((*coff_sym).Value)
                    {
                        compiland = (*coff_files.files.offset(j as isize)).compiland;
                        break;
                    } else {
                        j += 1;
                    }
                }
                if j < coff_files.nfiles {
                    coff_add_symbol(
                        coff_files.files.offset(j as isize) as *mut CoffFile,
                        core::ptr::addr_of_mut!(
                            (*symt_new_function(
                                (*msc_dbg).module,
                                compiland,
                                nampnt,
                                ((*(*msc_dbg).module).module.BaseOfImage as ULONG_PTR)
                                    .wrapping_add(base_0 as ULONG_PTR)
                                    .wrapping_add((*coff_sym).Value as ULONG_PTR),
                                0 as ULONG_PTR, /* FIXME */
                                core::ptr::null_mut(), /* FIXME */
                            ))
                            .symt
                        ),
                    );
                } else {
                    symt_new_function(
                        (*msc_dbg).module,
                        core::ptr::null_mut(),
                        nampnt,
                        ((*(*msc_dbg).module).module.BaseOfImage as ULONG_PTR)
                            .wrapping_add(base_0 as ULONG_PTR)
                            .wrapping_add((*coff_sym).Value as ULONG_PTR),
                        0 as ULONG_PTR, /* FIXME */
                        core::ptr::null_mut(), /* FIXME */
                    );
                }
                i = i.wrapping_add(naux as ::core::ffi::c_uint);
            } else if (*coff_sym).StorageClass as u32 == IMAGE_SYM_CLASS_EXTERNAL
                && (*coff_sym).SectionNumber as ::core::ffi::c_int > 0
            {
                let mut base_1: DWORD = (*(*msc_dbg).sectp.offset(
                    ((*coff_sym).SectionNumber as ::core::ffi::c_int - 1)
                        as isize,
                ))
                .VirtualAddress;
                let mut loc: location = core::mem::zeroed();

                /*
                 * Similar to above, but for the case of data symbols.
                 * These aren't treated as entrypoints.
                 */
                nampnt = coff_get_name(coff_sym, coff_strtab);

                /*
                 * Now we need to figure out which file this guy belongs to.
                 */
                loc.set_kind(loc_absolute as ::core::ffi::c_int as ::core::ffi::c_uint);
                loc.reg = 0;
                loc.offset = (*(*msc_dbg).module)
                    .module
                    .BaseOfImage
                    .wrapping_add(base_1 as DWORD64)
                    .wrapping_add((*coff_sym).Value as DWORD64)
                    as ULONG_PTR;
                symt_new_global_variable(
                    (*msc_dbg).module,
                    core::ptr::null_mut(),
                    nampnt,
                    TRUE as ::core::ffi::c_uint, /* FIXME */
                    loc,
                    0, /* FIXME */
                    core::ptr::null_mut(), /* FIXME */
                );
                i = i.wrapping_add(naux as ::core::ffi::c_uint);
            } else if !((*coff_sym).StorageClass as u32 == IMAGE_SYM_CLASS_STATIC
                && naux == 0)
            {
                /*
                 * For now, skip past the aux entries.
                 */
                i = i.wrapping_add(naux as ::core::ffi::c_uint);
            }
        }
        i = i.wrapping_add(1);
    }

    if !coff_files.files.is_null() {
        /*
         * OK, we now should have a list of files, and we should have a list
         * of entrypoints.  We need to sort the entrypoints so that we are
         * able to tie the line numbers with the given functions within the
         * file.
         */
        j = 0;
        while j < coff_files.nfiles {
            if !(*coff_files.files.offset(j as isize)).entries.is_null() {
                qsort(
                    (*coff_files.files.offset(j as isize)).entries as *mut ::core::ffi::c_void,
                    (*coff_files.files.offset(j as isize)).neps as size_t,
                    core::mem::size_of::<*mut symt>() as size_t,
                    Some(
                        symt_cmp_addr
                            as unsafe extern "C" fn(
                                *const ::core::ffi::c_void,
                                *const ::core::ffi::c_void,
                            ) -> ::core::ffi::c_int,
                    ),
                );
            }
            j += 1;
        }

        /*
         * Now pick apart the line number tables, and attach the entries
         * to the given functions.
         */
        j = 0;
        while j < coff_files.nfiles {
            l = 0;
            if (*coff_files.files.offset(j as isize)).neps != 0 {
                k = 0;
                while k < (*coff_files.files.offset(j as isize)).linecnt {
                    linepnt = coff_linetab
                        .offset((*coff_files.files.offset(j as isize)).linetab_offset as isize)
                        .offset(k as isize);
                    /*
                     * If we have spilled onto the next entrypoint, then
                     * bump the counter..
                     */
                    while (l + 1)
                        < (*coff_files.files.offset(j as isize)).neps
                    {
                        if symt_get_address(
                            *(*coff_files.files.offset(j as isize))
                                .entries
                                .offset((l + 1) as isize),
                            core::ptr::addr_of_mut!(addr),
                        ) != 0
                            && (*(*msc_dbg).module)
                                .module
                                .BaseOfImage
                                .wrapping_add((*linepnt).Type.VirtualAddress as DWORD64)
                                < addr
                        {
                            if (**(*coff_files.files.offset(j as isize))
                                .entries
                                .offset((l + 1) as isize))
                            .tag as ::core::ffi::c_uint
                                == SymTagFunction as ::core::ffi::c_uint
                            {
                                /*
                                 * Add the line number.  This is always relative to the
                                 * start of the function, so we need to subtract that offset
                                 * first.
                                 */
                                symt_add_func_line(
                                    (*msc_dbg).module,
                                    *(*coff_files.files.offset(j as isize))
                                        .entries
                                        .offset((l + 1) as isize)
                                        as *mut symt_function,
                                    (*(*coff_files.files.offset(j as isize)).compiland).source,
                                    (*linepnt).Linenumber as ::core::ffi::c_int,
                                    ((*(*msc_dbg).module).module.BaseOfImage as ULONG_PTR)
                                        .wrapping_add((*linepnt).Type.VirtualAddress as ULONG_PTR)
                                        .wrapping_sub(addr as ULONG_PTR),
                                );
                            }
                            break;
                        } else {
                            l += 1;
                        }
                    }
                    k += 1;
                }
            }
            j += 1;
        }

        j = 0;
        while j < coff_files.nfiles {
            HeapFree(
                GetProcessHeap(),
                0,
                (*coff_files.files.offset(j as isize)).entries as PVOID,
            );
            j += 1;
        }
        HeapFree(
            GetProcessHeap(),
            0,
            coff_files.files as PVOID,
        );
        (*(*msc_dbg).module).module.SymType = SymCoff;
        /* FIXME: we could have a finer grain here */
        (*(*msc_dbg).module).module.LineNumbers = TRUE;
        (*(*msc_dbg).module).module.GlobalSymbols = TRUE;
        (*(*msc_dbg).module).module.TypeInfo = FALSE;
        (*(*msc_dbg).module).module.SourceIndexed = TRUE;
        (*(*msc_dbg).module).module.Publics = TRUE;
        ret = TRUE;
    }

    return ret;
}
