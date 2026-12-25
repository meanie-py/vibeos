use crate::dbghelp::path::FindExecutableImageExW;
use crate::dbghelp::dwarf::dwarf2_parse;
use crate::dbghelp::module::image_check_alternate;
use crate::dbghelp::module::module_new;
use crate::dbghelp::path::path_find_symbol_file;
use crate::dbghelp::msc::pe_load_debug_directory;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut builtin_signature: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"Wine builtin DLL\0")
};

static mut pe_file_map_ops: image_file_map_ops =
    image_file_map_ops {
        map_section: Some(
            pe_map_section
                as unsafe extern "C" fn(*mut image_section_map) -> *const ::core::ffi::c_char,
        ),
        unmap_section: Some(pe_unmap_section as unsafe extern "C" fn(*mut image_section_map) -> ()),
        find_section: Some(
            pe_find_section
                as unsafe extern "C" fn(
                    *mut image_file_map,
                    *const ::core::ffi::c_char,
                    *mut image_section_map,
                ) -> BOOL,
        ),
        get_map_rva: Some(
            pe_get_map_rva as unsafe extern "C" fn(*const image_section_map) -> DWORD_PTR,
        ),
        get_map_size: Some(
            pe_get_map_size
                as unsafe extern "C" fn(*const image_section_map) -> ::core::ffi::c_uint,
        ),
        unmap_file: Some(pe_unmap_file as unsafe extern "C" fn(*mut image_file_map) -> ()),
    };

// WINE_DEFAULT_DEBUG_CHANNEL(dbghelp): debug-channel macro, supplied by the crate's TRACE!/ERR! machinery; no declaration emitted here.

#[repr(C)]
pub struct builtin_search {
    pub path: *mut WCHAR,
    pub fmap: image_file_map,
}

unsafe extern "C" fn pe_map_full(
    fmap: *mut image_file_map,
    nth: *mut *mut IMAGE_NT_HEADERS,
) -> *mut ::core::ffi::c_void {
    if (*fmap).u.pe.full_map.is_null() {
        (*fmap).u.pe.full_map = MapViewOfFile(
            (*fmap).u.pe.hMap,
            FILE_MAP_READ as DWORD,
            0 as DWORD,
            0 as DWORD,
            0 as SIZE_T,
        ) as *mut ::core::ffi::c_void;
    }
    if !(*fmap).u.pe.full_map.is_null() {
        if !nth.is_null() {
            *nth = RtlImageNtHeader((*fmap).u.pe.full_map as *mut c_void) as *mut IMAGE_NT_HEADERS;
        }
        (*fmap).u.pe.full_count = (*fmap).u.pe.full_count.wrapping_add(1);
        return (*fmap).u.pe.full_map;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn pe_unmap_full(fmap: *mut image_file_map) {
    if (*fmap).u.pe.full_count != 0 && {
        (*fmap).u.pe.full_count -= 1;
        (*fmap).u.pe.full_count == 0
    } {
        UnmapViewOfFile((*fmap).u.pe.full_map as LPCVOID);
        (*fmap).u.pe.full_map = core::ptr::null_mut();
    }
}

unsafe extern "C" fn pe_map_section(mut ism: *mut image_section_map) -> *const ::core::ffi::c_char {
    let mut mapping: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut fmap: *mut pe_file_map = ::core::ptr::addr_of_mut!((*(*ism).fmap).u.pe);

    if (*ism).sidx >= 0 as LONG_PTR
        && (*ism).sidx < (*fmap).ntheader.FileHeader.NumberOfSections as LONG_PTR
        && (*(*fmap).sect.offset((*ism).sidx as isize)).mapped
            == IMAGE_NO_MAP as *const ::core::ffi::c_char
    {
        let mut nth: *mut IMAGE_NT_HEADERS = ::core::ptr::null_mut::<IMAGE_NT_HEADERS>();

        if (*(*fmap).sect.offset((*ism).sidx as isize))
            .shdr
            .Misc
            .VirtualSize
            > (*(*fmap).sect.offset((*ism).sidx as isize))
                .shdr
                .SizeOfRawData
        {
            WINE_FIXME!("Section %ld: virtual (0x%x) > raw (0x%x) size - not supported\n", (*ism).sidx, (*(*fmap).sect.offset((*ism).sidx as isize)).shdr.Misc.VirtualSize, (*(*fmap).sect.offset((*ism).sidx as isize)).shdr.SizeOfRawData);
            return IMAGE_NO_MAP as *const ::core::ffi::c_char;
        }

        mapping = pe_map_full((*ism).fmap, ::core::ptr::addr_of_mut!(nth));
        if !mapping.is_null() {
            (*(*fmap).sect.offset((*ism).sidx as isize)).mapped = RtlImageRvaToVa(
                nth,
                mapping as *mut c_void,
                (*(*fmap).sect.offset((*ism).sidx as isize))
                    .shdr
                    .VirtualAddress,
                ::core::ptr::null_mut::<*mut IMAGE_SECTION_HEADER>(),
            ) as *const ::core::ffi::c_char;
            return (*(*fmap).sect.offset((*ism).sidx as isize)).mapped;
        }
    }
    return IMAGE_NO_MAP as *const ::core::ffi::c_char;
}

unsafe extern "C" fn pe_find_section(fmap: *mut image_file_map, name: *const ::core::ffi::c_char, ism: *mut image_section_map) -> BOOL {
    let mut sectname: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint;
    let mut tmp: [::core::ffi::c_char; (IMAGE_SIZEOF_SHORT_NAME + 1) as usize] = [0; (IMAGE_SIZEOF_SHORT_NAME + 1) as usize];

    i = 0 as ::core::ffi::c_uint;
    while i < (*fmap).u.pe.ntheader.FileHeader.NumberOfSections as ::core::ffi::c_uint {
        sectname = &raw mut (*(*fmap).u.pe.sect.offset(i as isize)).shdr.Name as *mut BYTE
            as *const ::core::ffi::c_char;
        if *sectname.offset(0 as isize) as ::core::ffi::c_int == '/' as ::core::ffi::c_int
            && !(*fmap).u.pe.strtable.is_null()
        {
            sectname = (*fmap)
                .u
                .pe
                .strtable
                .offset(atoi(sectname.offset(1 as isize)) as isize);
        } else {
            sectname = memcpy(
                &raw mut tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                sectname as *const ::core::ffi::c_void,
                IMAGE_SIZEOF_SHORT_NAME as size_t,
            ) as *const ::core::ffi::c_char;
            tmp[IMAGE_SIZEOF_SHORT_NAME as usize] = '\0' as ::core::ffi::c_char;
        }
        if stricmp(sectname, name) == 0 {
            (*ism).fmap = fmap;
            (*ism).sidx = i as LONG_PTR;
            return TRUE;
        }
        i = i.wrapping_add(1);
    }
    (*ism).fmap = ::core::ptr::null_mut::<image_file_map>();
    (*ism).sidx = -(1 as LONG_PTR);

    return FALSE;
}

unsafe extern "C" fn pe_unmap_section(ism: *mut image_section_map) {
    if (*ism).sidx >= 0 as LONG_PTR
        && (*ism).sidx < (*(*ism).fmap).u.pe.ntheader.FileHeader.NumberOfSections as LONG_PTR
        && (*(*(*ism).fmap).u.pe.sect.offset((*ism).sidx as isize)).mapped != IMAGE_NO_MAP as *const c_char
    {
        pe_unmap_full((*ism).fmap);
        (*(*(*ism).fmap).u.pe.sect.offset((*ism).sidx as isize)).mapped = IMAGE_NO_MAP as *const c_char;
    }
}

unsafe extern "C" fn pe_get_map_rva(ism: *const image_section_map) -> DWORD_PTR {
    if (*ism).sidx < 0 as LONG_PTR
        || (*ism).sidx >= (*(*ism).fmap).u.pe.ntheader.FileHeader.NumberOfSections as LONG_PTR
    {
        return 0 as DWORD_PTR;
    }
    return (*(*(*ism).fmap).u.pe.sect.offset((*ism).sidx as isize))
        .shdr
        .VirtualAddress as DWORD_PTR;
}

unsafe extern "C" fn pe_get_map_size(ism: *const image_section_map) -> ::core::ffi::c_uint {
    if (*ism).sidx < 0 as LONG_PTR || (*ism).sidx >= (*(*ism).fmap).u.pe.ntheader.FileHeader.NumberOfSections as LONG_PTR {
        return 0 as ::core::ffi::c_uint;
    }
    return (*(*(*ism).fmap).u.pe.sect.offset((*ism).sidx as isize))
        .shdr
        .Misc
        .VirtualSize as ::core::ffi::c_uint;
}

unsafe extern "C" fn pe_unmap_file(mut fmap: *mut image_file_map) {
    if (*fmap).u.pe.hMap != core::ptr::null_mut() {
        let mut ism: image_section_map = image_section_map {
            fmap: core::ptr::null_mut::<image_file_map>(),
            sidx: 0,
        };
        ism.fmap = fmap;
        ism.sidx = 0;
        while ism.sidx < (*fmap).u.pe.ntheader.FileHeader.NumberOfSections as LONG_PTR {
            pe_unmap_section(core::ptr::addr_of_mut!(ism));
            ism.sidx += 1;
        }
        while (*fmap).u.pe.full_count != 0 {
            pe_unmap_full(fmap);
        }
        HeapFree(GetProcessHeap(), 0, (*fmap).u.pe.sect as PVOID);
        HeapFree(GetProcessHeap(), 0, (*fmap).u.pe.strtable as PVOID);
        CloseHandle((*fmap).u.pe.hMap);
        (*fmap).u.pe.hMap = core::ptr::null_mut();
    }
}

unsafe extern "C" fn pe_is_valid_pointer_table(nthdr: *const IMAGE_NT_HEADERS, mapping: *const core::ffi::c_void, sz: DWORD64) -> BOOL {
    let mut offset: DWORD64;

    /* is the iSym table inside file size ? (including first DWORD of string table, which is its size) */
    offset = (*nthdr).FileHeader.PointerToSymbolTable as DWORD64;
    offset += (*nthdr).FileHeader.NumberOfSymbols as DWORD64 * core::mem::size_of::<IMAGE_SYMBOL>() as DWORD64;
    if offset + core::mem::size_of::<DWORD>() as DWORD64 > sz {
        return FALSE;
    }
    /* is string table (following iSym table) inside file size ? */
    offset += core::ptr::read_unaligned((mapping as *const u8).add(offset as usize) as *const DWORD) as DWORD64;
    return (offset <= sz) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn pe_map_file(
    file: HANDLE,
    fmap: *mut image_file_map,
    mt: module_type,
) -> BOOL {
    let mut mapping: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    (*fmap).modtype = mt;
    (*fmap).ops = &raw const pe_file_map_ops as *const image_file_map_ops;
    (*fmap).alternate = ::core::ptr::null_mut();
    (*fmap).u.pe.hMap = CreateFileMappingW(
        file,
        ::core::ptr::null_mut(),
        PAGE_READONLY,
        0,
        0,
        ::core::ptr::null_mut(),
    );
    if (*fmap).u.pe.hMap == core::ptr::null_mut() {
        return FALSE;
    }
    (*fmap).u.pe.full_count = 0;
    (*fmap).u.pe.full_map = ::core::ptr::null_mut();

    'error: {
        mapping = pe_map_full(fmap, ::core::ptr::null_mut());
        if mapping.is_null() {
            break 'error;
        }

        match mt as ::core::ffi::c_uint {
            DMT_PE => {
                let mut nthdr: *mut IMAGE_NT_HEADERS = ::core::ptr::null_mut();
                let mut section: *mut IMAGE_SECTION_HEADER = ::core::ptr::null_mut();
                let mut i: ::core::ffi::c_uint = 0;

                nthdr = RtlImageNtHeader(mapping) as *mut IMAGE_NT_HEADERS;
                if nthdr.is_null() {
                    break 'error;
                }
                memcpy(
                    &raw mut (*fmap).u.pe.ntheader as *mut ::core::ffi::c_void,
                    nthdr as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<IMAGE_NT_HEADERS>(),
                );
                match (*nthdr).OptionalHeader.Magic as ::core::ffi::c_int {
                    0x10b => {
                        (*fmap).addr_size = 32;
                    }
                    0x20b => {
                        (*fmap).addr_size = 64;
                    }
                    _ => return FALSE,
                }
                (*fmap).u.pe.builtin = (memcmp(
                    (mapping as *const IMAGE_DOS_HEADER).add(1 as usize)
                        as *const ::core::ffi::c_void,
                    &raw const builtin_signature as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_char; 17]>(),
                ) == 0) as ::core::ffi::c_int as BOOL;
                section = ((&raw mut (*nthdr).OptionalHeader) as *mut ::core::ffi::c_char)
                    .offset((*nthdr).FileHeader.SizeOfOptionalHeader as isize)
                    as *mut IMAGE_SECTION_HEADER;
                // pe_module.c:279 sizes this by `sizeof(fmap->u.pe.sect[0])`: the element is
                // `{ IMAGE_SECTION_HEADER shdr; const char* mapped; }`, not a bare header.
                // Sizing by IMAGE_SECTION_HEADER (40) under-allocates every element by the
                // `mapped` pointer, so the copy loop below wrote 4*N (8*N on 64-bit) bytes past
                // the block -- the last section's Characteristics (.reloc's 0x42000040) landed
                // on the next heap block's free-list links.
                (*fmap).u.pe.sect = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    ((*nthdr).FileHeader.NumberOfSections as SIZE_T).wrapping_mul(
                        core::mem::size_of::<image_file_map__bindgen_ty_1_pe_file_map__bindgen_ty_1>()
                            as SIZE_T,
                    ),
                ) as *mut image_file_map__bindgen_ty_1_pe_file_map__bindgen_ty_1;
                if (*fmap).u.pe.sect.is_null() {
                    break 'error;
                }
                i = 0;
                while i < (*nthdr).FileHeader.NumberOfSections as ::core::ffi::c_uint {
                    memcpy(
                        &raw mut (*(*fmap).u.pe.sect.offset(i as isize)).shdr
                            as *mut ::core::ffi::c_void,
                        section.offset(i as isize) as *const ::core::ffi::c_void,
                        core::mem::size_of::<IMAGE_SECTION_HEADER>(),
                    );
                    (*(*fmap).u.pe.sect.offset(i as isize)).mapped = IMAGE_NO_MAP as _;
                    i = i.wrapping_add(1);
                }
                if (*nthdr).FileHeader.PointerToSymbolTable != 0
                    && (*nthdr).FileHeader.NumberOfSymbols != 0
                {
                    let mut li: LARGE_INTEGER = core::mem::zeroed();

                    if GetFileSizeEx(file, &raw mut li) != 0
                        && pe_is_valid_pointer_table(nthdr, mapping, li.QuadPart as DWORD64) != 0
                    {
                        /* FIXME ugly: should rather map the relevant content instead of copying it */
                        let mut src: *const ::core::ffi::c_char = (mapping
                            as *const ::core::ffi::c_char)
                            .offset((*nthdr).FileHeader.PointerToSymbolTable as isize)
                            .offset(
                                ((*nthdr).FileHeader.NumberOfSymbols as usize).wrapping_mul(
                                    core::mem::size_of::<IMAGE_SYMBOL>(),
                                ) as isize,
                            );
                        let mut dst: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                        let mut sz: DWORD = *(src as *mut DWORD);

                        dst = HeapAlloc(
                            GetProcessHeap(),
                            0,
                            (sz as usize) as SIZE_T,
                        ) as *mut ::core::ffi::c_char;
                        if !dst.is_null() {
                            memcpy(
                                dst as *mut ::core::ffi::c_void,
                                src as *const ::core::ffi::c_void,
                                sz as usize,
                            );
                        }
                        (*fmap).u.pe.strtable = dst;
                    } else {
                        WARN!("Bad coff table... wipping out\n");
                        /* we have bad information here, wipe it out */
                        (*fmap).u.pe.ntheader.FileHeader.PointerToSymbolTable = 0;
                        (*fmap).u.pe.ntheader.FileHeader.NumberOfSymbols = 0;
                        (*fmap).u.pe.strtable = ::core::ptr::null_mut();
                    }
                } else {
                    (*fmap).u.pe.strtable = ::core::ptr::null_mut();
                }
            }
            _ => {
                assert!(false);
                break 'error;
            }
        }
        pe_unmap_full(fmap);
        return TRUE;
    }

    pe_unmap_full(fmap);
    CloseHandle((*fmap).u.pe.hMap);
    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn pe_map_directory(
    module: *mut module,
    dirno: ::core::ffi::c_int,
    size: *mut DWORD,
) -> *const ::core::ffi::c_char {
    let mut nth: *mut IMAGE_NT_HEADERS = core::ptr::null_mut();
    let mut mapping: *mut ::core::ffi::c_void = core::ptr::null_mut();

    if (*module).type_() as ::core::ffi::c_int != DMT_PE as ::core::ffi::c_int
        || (*module).format_info[DFI_PE as usize].is_null()
    {
        return core::ptr::null::<::core::ffi::c_char>();
    }
    if dirno >= IMAGE_NUMBEROF_DIRECTORY_ENTRIES as ::core::ffi::c_int || {
        mapping = pe_map_full(
            &raw mut (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap,
            &raw mut nth,
        );
        mapping.is_null()
    } {
        return core::ptr::null::<::core::ffi::c_char>();
    }
    if !size.is_null() {
        *size = (*nth).OptionalHeader.DataDirectory[dirno as usize].Size;
    }
    return RtlImageRvaToVa(
        nth,
        mapping,
        (*nth).OptionalHeader.DataDirectory[dirno as usize].VirtualAddress,
        core::ptr::null_mut::<*mut IMAGE_SECTION_HEADER>(),
    ) as *const ::core::ffi::c_char;
}

unsafe extern "C" fn pe_module_remove(pcs: *mut process, modfmt: *mut module_format) {
    image_unmap_file(core::ptr::addr_of_mut!((*(*modfmt).u.pe_info).fmap));
    HeapFree(GetProcessHeap(), 0, modfmt as PVOID);
}

unsafe extern "C" fn pe_locate_with_coff_symbol_table(mut module: *mut module) -> BOOL {
    let mut fmap: *mut image_file_map = &raw mut (*(**(&raw mut (*module).format_info
        as *mut *mut module_format)
        .offset(DFI_PE as ::core::ffi::c_int as isize))
    .u
    .pe_info)
        .fmap;
    let mut isym: *const IMAGE_SYMBOL = ::core::ptr::null::<IMAGE_SYMBOL>();
    let mut i: ::core::ffi::c_int = 0;
    let mut numsym: ::core::ffi::c_int = 0;
    let mut naux: ::core::ffi::c_int = 0;
    let mut tmp: [::core::ffi::c_char; 9] = [0; 9];
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut hti: hash_table_iter = hash_table_iter {
        ht: ::core::ptr::null::<hash_table>(),
        element: ::core::ptr::null_mut::<hash_table_elt>(),
        index: 0,
        last: 0,
    };
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut sym: *mut symt_data = ::core::ptr::null_mut::<symt_data>();
    let mut mapping: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    numsym = (*fmap).u.pe.ntheader.FileHeader.NumberOfSymbols as ::core::ffi::c_int;
    if (*fmap).u.pe.ntheader.FileHeader.PointerToSymbolTable == 0 || numsym == 0 {
        return TRUE;
    }
    mapping = pe_map_full(fmap, ::core::ptr::null_mut::<*mut IMAGE_NT_HEADERS>())
        as *const ::core::ffi::c_char;
    if mapping.is_null() {
        return FALSE;
    }
    isym = mapping.offset((*fmap).u.pe.ntheader.FileHeader.PointerToSymbolTable as isize)
        as *const IMAGE_SYMBOL;
    i = 0 as ::core::ffi::c_int;
    while i < numsym {
        if (*isym).StorageClass as u32 == IMAGE_SYM_CLASS_EXTERNAL
            && (*isym).SectionNumber as ::core::ffi::c_int > 0 as ::core::ffi::c_int
            && (*isym).SectionNumber as ::core::ffi::c_int
                <= (*fmap).u.pe.ntheader.FileHeader.NumberOfSections as ::core::ffi::c_int
        {
            if (*isym).N.Name.Short != 0 {
                name = memcpy(
                    &raw mut tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                    &raw const (*isym).N.ShortName as *const BYTE as *const ::core::ffi::c_void,
                    8 as size_t,
                ) as *const ::core::ffi::c_char;
                tmp[8 as usize] = '\0' as i32 as ::core::ffi::c_char;
            } else {
                name = (*fmap).u.pe.strtable.offset((*isym).N.Name.Long as isize);
            }
            if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '_' as i32
            {
                name = name.offset(1);
            }
            hash_table_iter_init(&raw mut (*module).ht_symbols, &raw mut hti, name);
            loop {
                ptr = hash_table_iter_up(&raw mut hti);
                if ptr.is_null() {
                    break;
                }
                sym = (ptr as ULONG_PTR).wrapping_sub(
                    core::mem::offset_of!(symt_data, hash_elt) as ULONG_PTR,
                ) as *mut symt_data;
                if !((*sym).symt.tag as ::core::ffi::c_uint
                    == SymTagData as ::core::ffi::c_int as ::core::ffi::c_uint
                    && ((*sym).kind as ::core::ffi::c_uint
                        == DataIsGlobal as ::core::ffi::c_int as ::core::ffi::c_uint
                        || (*sym).kind as ::core::ffi::c_uint
                            == DataIsFileStatic as ::core::ffi::c_int as ::core::ffi::c_uint)
                    && (*sym).u.var.kind() as ::core::ffi::c_int
                        == loc_absolute as ::core::ffi::c_int
                    && strcmp((*sym).hash_elt.name, name) == 0)
                {
                    continue;
                }
                WINE_TRACE!("Changing absolute address for %d.%s: %lx -> %s\n", (*isym).SectionNumber as ::core::ffi::c_int, name, (*sym).u.var.offset, wine_dbgstr_longlong( ((*module).module.BaseOfImage as ULONGLONG) .wrapping_add( (*(*fmap) .u .pe .sect .offset( ((*isym).SectionNumber as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize, )) .shdr .VirtualAddress as ULONGLONG, ) .wrapping_add((*isym).Value as ULONGLONG), ));
                (*sym).u.var.offset = (*module)
                    .module
                    .BaseOfImage
                    .wrapping_add(
                        (*(*fmap).u.pe.sect.offset(
                            ((*isym).SectionNumber as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int)
                                as isize,
                        ))
                        .shdr
                        .VirtualAddress as DWORD64,
                    )
                    .wrapping_add((*isym).Value as DWORD64)
                    as ULONG_PTR;
                break;
            }
        }
        naux = (*isym).NumberOfAuxSymbols as ::core::ffi::c_int
            + 1 as ::core::ffi::c_int;
        i += naux;
        isym = isym.offset(naux as isize);
    }
    pe_unmap_full(fmap);
    return TRUE;
}

unsafe extern "C" fn pe_load_coff_symbol_table(module: *mut module) -> BOOL {
    let mut fmap: *mut image_file_map = core::ptr::addr_of_mut!(
        (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap
    );
    let mut isym: *const IMAGE_SYMBOL = core::ptr::null();
    let mut i: c_int;
    let mut numsym: c_int;
    let mut naux: c_int;
    let mut strtable: *const c_char = core::ptr::null();
    let mut tmp: [c_char; 9] = [0; 9];
    let mut name: *const c_char;
    let mut lastfilename: *const c_char = core::ptr::null();
    let mut compiland: *mut symt_compiland = core::ptr::null_mut();
    let mut sect: *const IMAGE_SECTION_HEADER = core::ptr::null();
    let mut mapping: *const c_char;

    numsym = (*fmap).u.pe.ntheader.FileHeader.NumberOfSymbols as c_int;
    if (*fmap).u.pe.ntheader.FileHeader.PointerToSymbolTable == 0 || numsym == 0 {
        return TRUE;
    }
    mapping = pe_map_full(fmap, core::ptr::null_mut()) as *const c_char;
    if mapping.is_null() {
        return FALSE;
    }
    isym = mapping
        .offset((*fmap).u.pe.ntheader.FileHeader.PointerToSymbolTable as isize)
        as *const IMAGE_SYMBOL;
    /* FIXME: no way to get strtable size */
    strtable = isym.offset(numsym as isize) as *const c_char;
    let nth = RtlImageNtHeader(mapping as *mut c_void);
    sect = IMAGE_FIRST_SECTION!(nth) as *const IMAGE_SECTION_HEADER;

    i = 0 as c_int;
    while i < numsym {
        if (*isym).StorageClass as c_int == IMAGE_SYM_CLASS_FILE as c_int {
            lastfilename = isym.offset(1 as isize) as *const c_char;
            compiland = core::ptr::null_mut();
        }
        if (*isym).StorageClass as c_int == IMAGE_SYM_CLASS_EXTERNAL as c_int
            && (*isym).SectionNumber as c_int > 0 as c_int
            && (*isym).SectionNumber as c_int
                <= (*fmap).u.pe.ntheader.FileHeader.NumberOfSections as c_int
        {
            if (*isym).N.Name.Short != 0 {
                name = memcpy(
                    tmp.as_mut_ptr() as *mut c_void,
                    core::ptr::addr_of!((*isym).N.ShortName) as *const c_void,
                    8 as size_t,
                ) as *const c_char;
                tmp[8 as usize] = 0 as c_char;
            } else {
                name = strtable.offset((*isym).N.Name.Long as isize);
            }
            if *name.offset(0 as isize) as c_int == '_' as c_int {
                name = name.offset(1);
            }

            if compiland.is_null() && !lastfilename.is_null() {
                compiland = symt_new_compiland(
                    module,
                    0 as ULONG_PTR,
                    source_new(module, core::ptr::null(), lastfilename),
                );
            }

            if dbghelp_options & SYMOPT_NO_PUBLICS as c_uint == 0 {
                symt_new_public(
                    module,
                    compiland,
                    name,
                    FALSE,
                    ((*module).module.BaseOfImage as ULONG_PTR)
                        .wrapping_add(
                            (*sect.offset(
                                ((*isym).SectionNumber as c_int
                                    - 1 as c_int) as isize,
                            ))
                            .VirtualAddress as ULONG_PTR,
                        )
                        .wrapping_add((*isym).Value as ULONG_PTR),
                    1 as c_uint,
                );
            }
        }
        naux = (*isym).NumberOfAuxSymbols as c_int + 1 as c_int;
        i += naux;
        isym = isym.offset(naux as isize);
    }
    (*module).module.SymType = SymCoff;
    (*module).module.LineNumbers = FALSE;
    (*module).module.GlobalSymbols = FALSE;
    (*module).module.TypeInfo = FALSE;
    (*module).module.SourceIndexed = FALSE;
    (*module).module.Publics = TRUE;
    pe_unmap_full(fmap);

    return TRUE;
}

unsafe extern "C" fn pe_load_stabs(pcs: *const process, module: *mut module) -> BOOL {
    let mut fmap: *mut image_file_map = &raw mut (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap;
    let mut sect_stabs: image_section_map = image_section_map {
        fmap: core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut sect_stabstr: image_section_map = image_section_map {
        fmap: core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut ret: BOOL = FALSE;

    if pe_find_section(fmap, b".stab\0".as_ptr() as *const ::core::ffi::c_char, &raw mut sect_stabs) != 0
        && pe_find_section(fmap, b".stabstr\0".as_ptr() as *const ::core::ffi::c_char, &raw mut sect_stabstr) != 0
    {
        let mut stab: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
        let mut stabstr: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();

        stab = image_map_section(&raw mut sect_stabs) as *const ::core::ffi::c_char;
        stabstr = image_map_section(&raw mut sect_stabstr) as *const ::core::ffi::c_char;
        if stab != (IMAGE_NO_MAP) as *const ::core::ffi::c_char
            && stabstr != (IMAGE_NO_MAP) as *const ::core::ffi::c_char
        {
            ret = stabs_parse(
                module,
                ((*module).module.BaseOfImage as DWORD64)
                    .wrapping_sub((*fmap).u.pe.ntheader.OptionalHeader.ImageBase as DWORD64) as ULONG_PTR,
                stab,
                (image_get_map_size(&raw mut sect_stabs) as usize)
                    .wrapping_div(core::mem::size_of::<stab_nlist>()),
                core::mem::size_of::<stab_nlist>(),
                stabstr,
                image_get_map_size(&raw mut sect_stabstr) as ::core::ffi::c_int,
                None,
                core::ptr::null_mut(),
            );
        }
        image_unmap_section(&raw mut sect_stabs);
        image_unmap_section(&raw mut sect_stabstr);
        if ret != 0 {
            pe_locate_with_coff_symbol_table(module);
        }
    }

    TRACE!(
        "%s the STABS debug info\n",
        if ret != 0 {
            "successfully loaded"
        } else {
            "failed to load"
        }
    );

    return ret;
}

unsafe extern "C" fn pe_load_dwarf(mut module: *mut module) -> BOOL {
    let mut fmap: *mut image_file_map = &raw mut (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap;
    let mut ret: BOOL = 0;
    ret = dwarf2_parse(
        module,
        ((*module).module.BaseOfImage as ULONG_PTR)
            .wrapping_sub((*fmap).u.pe.ntheader.OptionalHeader.ImageBase as ULONG_PTR),
        ::core::ptr::null::<elf_thunk_area>(),
        fmap,
    );
    WINE_TRACE!("%s the DWARF debug info\n", if ret != 0 { b"successfully loaded\0" as *const u8 as *const ::core::ffi::c_char } else { b"failed to load\0" as *const u8 as *const ::core::ffi::c_char });
    return ret;
}

unsafe extern "C" fn pe_load_rsym(mut module: *mut module) -> BOOL {
    let mut fmap: *mut image_file_map = &raw mut (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap;
    let mut sect_rsym: image_section_map = image_section_map {
        fmap: ::core::ptr::null_mut::<image_file_map>(),
        sidx: 0,
    };
    let mut ret: BOOL = FALSE;
    if pe_find_section(
        fmap,
        b".rossym\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut sect_rsym,
    ) != 0
    {
        let rsym: *const ::core::ffi::c_char = image_map_section(&raw mut sect_rsym);
        if rsym != IMAGE_NO_MAP as *const ::core::ffi::c_char {
            ret = rsym_parse(
                module,
                (*module).module.BaseOfImage as ::core::ffi::c_ulong,
                rsym as *const ::core::ffi::c_void,
                image_get_map_size(&raw mut sect_rsym) as ::core::ffi::c_int,
            );
        }
        image_unmap_section(&raw mut sect_rsym);
    }
    TRACE!(
        "%s the RSYM debug info\n",
        if ret != 0 {
            b"successfully loaded\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"failed to load\0".as_ptr() as *const ::core::ffi::c_char
        }
    );
    return ret;
}

unsafe extern "C" fn pe_load_dbg_file(
    pcs: *const process,
    module: *mut module,
    dbg_name: *const ::core::ffi::c_char,
    timestamp: DWORD,
) -> BOOL {
    let mut tmp: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut hFile: HANDLE = INVALID_HANDLE_VALUE;
    let mut hMap: HANDLE = core::ptr::null_mut();
    let mut dbg_mapping: *const BYTE = ::core::ptr::null::<BYTE>();
    let mut ret: BOOL = FALSE;

    if path_find_symbol_file(
        pcs,
        module,
        dbg_name as PCSTR,
        DMT_DBG as DWORD,
        ::core::ptr::null::<GUID>(),
        timestamp,
        0 as DWORD,
        ::core::ptr::addr_of_mut!(tmp) as *mut WCHAR,
        ::core::ptr::addr_of_mut!((*module).module.DbgUnmatched),
    ) != 0
        && {
            hFile = CreateFileW(
                ::core::ptr::addr_of_mut!(tmp) as *mut WCHAR as LPCWSTR,
                GENERIC_READ as DWORD,
                FILE_SHARE_READ as DWORD,
                ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                OPEN_EXISTING as DWORD,
                FILE_ATTRIBUTE_NORMAL as DWORD,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            );
            hFile != INVALID_HANDLE_VALUE
        }
        && {
            hMap = CreateFileMappingW(
                hFile,
                ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                PAGE_READONLY as DWORD,
                0 as DWORD,
                0 as DWORD,
                ::core::ptr::null::<WCHAR>(),
            );
            hMap != core::ptr::null_mut()
        }
        && {
            dbg_mapping = MapViewOfFile(
                hMap,
                FILE_MAP_READ as DWORD,
                0 as DWORD,
                0 as DWORD,
                0 as SIZE_T,
            ) as *const BYTE;
            !dbg_mapping.is_null()
        }
    {
        let mut hdr: *const IMAGE_SEPARATE_DEBUG_HEADER =
            ::core::ptr::null::<IMAGE_SEPARATE_DEBUG_HEADER>();
        let mut sectp: *const IMAGE_SECTION_HEADER =
            ::core::ptr::null::<IMAGE_SECTION_HEADER>();
        let mut dbg: *const IMAGE_DEBUG_DIRECTORY =
            ::core::ptr::null::<IMAGE_DEBUG_DIRECTORY>();

        hdr = dbg_mapping as *const IMAGE_SEPARATE_DEBUG_HEADER;
        /* section headers come immediately after debug header */
        sectp = hdr.add(1 as usize) as *const IMAGE_SECTION_HEADER;
        /* and after that and the exported names comes the debug directory */
        dbg = dbg_mapping
            .add(::core::mem::size_of::<IMAGE_SEPARATE_DEBUG_HEADER>())
            .add(
                ((*hdr).NumberOfSections as usize)
                    .wrapping_mul(::core::mem::size_of::<IMAGE_SECTION_HEADER>()),
            )
            .add((*hdr).ExportedNamesSize as usize)
            as *const IMAGE_DEBUG_DIRECTORY;

        ret = pe_load_debug_directory(
            pcs,
            module,
            dbg_mapping,
            sectp,
            (*hdr).NumberOfSections,
            dbg,
            ((*hdr).DebugDirectorySize as usize)
                .wrapping_div(::core::mem::size_of::<IMAGE_DEBUG_DIRECTORY>())
                as ::core::ffi::c_int,
        );
    } else {
        ERR!(
            "Couldn't find .DBG file %s (%s)\n",
            debugstr_a(dbg_name),
            debugstr_w(::core::ptr::addr_of_mut!(tmp) as *mut WCHAR)
        );
    }
    if !dbg_mapping.is_null() {
        UnmapViewOfFile(dbg_mapping as LPCVOID);
    }
    if !hMap.is_null() {
        CloseHandle(hMap);
    }
    if hFile != INVALID_HANDLE_VALUE {
        CloseHandle(hFile);
    }
    return ret;
}

unsafe extern "C" fn pe_load_msc_debug_info(
    pcs: *const process,
    module: *mut module,
) -> BOOL {
    let fmap: *mut image_file_map = &raw mut (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap;
    let mut ret: BOOL = FALSE as BOOL;
    let mut dbg: *const IMAGE_DEBUG_DIRECTORY = core::ptr::null();
    let mut nDbg: ULONG = 0;
    let mut mapping: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut nth: *mut IMAGE_NT_HEADERS = core::ptr::null_mut();

    mapping = pe_map_full(fmap, &raw mut nth);
    if mapping.is_null() {
        return FALSE as BOOL;
    }
    /* Read in debug directory */
    dbg = RtlImageDirectoryEntryToData(
        mapping as *mut c_void,
        FALSE as _,
        IMAGE_DIRECTORY_ENTRY_DEBUG as WORD,
        &raw mut nDbg,
    ) as *const IMAGE_DEBUG_DIRECTORY;

    'done: {
        if dbg.is_null() || {
            nDbg /= core::mem::size_of::<IMAGE_DEBUG_DIRECTORY>() as ULONG;
            nDbg == 0
        } {
            break 'done;
        }

        /* Parse debug directory */
        if ((*nth).FileHeader.Characteristics as DWORD & IMAGE_FILE_DEBUG_STRIPPED as DWORD) != 0 {
            /* Debug info is stripped to .DBG file */
            let misc: *const IMAGE_DEBUG_MISC = (mapping as *const core::ffi::c_char)
                .offset((*dbg).PointerToRawData as isize)
                as *const IMAGE_DEBUG_MISC;

            if nDbg != 1 as ULONG
                || (*dbg).Type as DWORD != IMAGE_DEBUG_TYPE_MISC as DWORD
                || (*misc).DataType as DWORD != IMAGE_DEBUG_MISC_EXENAME as DWORD
            {
                ERR!(
                    "-Debug info stripped, but no .DBG file in module %s\n",
                    debugstr_w(&raw mut (*module).module.ModuleName as *mut WCHAR),
                );
            } else {
                ret = pe_load_dbg_file(
                    pcs,
                    module,
                    &raw const (*misc).Data as *const BYTE as *const core::ffi::c_char,
                    (*nth).FileHeader.TimeDateStamp,
                );
            }
        } else {
            let sectp: *const IMAGE_SECTION_HEADER = (&raw mut (*nth).OptionalHeader
                as *const core::ffi::c_char)
                .offset((*nth).FileHeader.SizeOfOptionalHeader as isize)
                as *const IMAGE_SECTION_HEADER;
            /* Debug info is embedded into PE module */
            ret = pe_load_debug_directory(
                pcs,
                module,
                mapping as *const BYTE,
                sectp,
                (*nth).FileHeader.NumberOfSections as DWORD,
                dbg,
                nDbg as ::core::ffi::c_int,
            );
        }
    }
    // done:
    pe_unmap_full(fmap);
    return ret;
}

unsafe extern "C" fn pe_load_export_debug_info(
    mut pcs: *const process,
    mut module: *mut module,
) -> BOOL {
    let mut fmap: *mut image_file_map = &raw mut (*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap;
    let mut i: ::core::ffi::c_uint = 0;
    let mut exports: *const IMAGE_EXPORT_DIRECTORY = ::core::ptr::null::<IMAGE_EXPORT_DIRECTORY>();
    let mut base: DWORD = (*module).module.BaseOfImage as DWORD;
    let mut size: DWORD = 0;
    let mut nth: *mut IMAGE_NT_HEADERS = ::core::ptr::null_mut::<IMAGE_NT_HEADERS>();
    let mut mapping: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if dbghelp_options & SYMOPT_NO_PUBLICS as ::core::ffi::c_uint != 0 {
        return TRUE;
    }
    mapping = pe_map_full(fmap, &raw mut nth);
    if mapping.is_null() {
        return FALSE;
    }
    /* Add entry point */
    symt_new_public(
        module,
        ::core::ptr::null_mut::<symt_compiland>(),
        b"EntryPoint\0" as *const u8 as *const ::core::ffi::c_char,
        FALSE,
        base.wrapping_add((*nth).OptionalHeader.AddressOfEntryPoint) as ULONG_PTR,
        1 as ::core::ffi::c_uint,
    );
    /* Add exported functions */
    exports = RtlImageDirectoryEntryToData(
        mapping as *mut ::core::ffi::c_void,
        FALSE as u8,
        IMAGE_DIRECTORY_ENTRY_EXPORT as USHORT,
        &raw mut size,
    ) as *const IMAGE_EXPORT_DIRECTORY;
    if !exports.is_null() {
        let mut ordinals: *const WORD = ::core::ptr::null::<WORD>();
        let mut functions: *const DWORD_PTR = ::core::ptr::null::<DWORD_PTR>();
        let mut names: *const DWORD = ::core::ptr::null::<DWORD>();
        let mut j: ::core::ffi::c_uint = 0;
        let mut buffer: [::core::ffi::c_char; 16] = [0; 16];

        functions = RtlImageRvaToVa(
            nth,
            mapping as *mut c_void,
            (*exports).AddressOfFunctions,
            ::core::ptr::null_mut::<*mut IMAGE_SECTION_HEADER>(),
        ) as *const DWORD_PTR;
        ordinals = RtlImageRvaToVa(
            nth,
            mapping as *mut c_void,
            (*exports).AddressOfNameOrdinals,
            ::core::ptr::null_mut::<*mut IMAGE_SECTION_HEADER>(),
        ) as *const WORD;
        names = RtlImageRvaToVa(
            nth,
            mapping as *mut c_void,
            (*exports).AddressOfNames,
            ::core::ptr::null_mut::<*mut IMAGE_SECTION_HEADER>(),
        ) as *const DWORD;

        if !functions.is_null() && !ordinals.is_null() && !names.is_null() {
            i = 0 as ::core::ffi::c_uint;
            while (i as DWORD) < (*exports).NumberOfNames {
                if !(*names.offset(i as isize) == 0) {
                    symt_new_public(
                        module,
                        ::core::ptr::null_mut::<symt_compiland>(),
                        RtlImageRvaToVa(
                            nth,
                            mapping as *mut c_void,
                            *names.offset(i as isize),
                            ::core::ptr::null_mut::<*mut IMAGE_SECTION_HEADER>(),
                        ) as *const ::core::ffi::c_char,
                        FALSE,
                        (base as ULONG_PTR).wrapping_add(
                            *functions.offset(*ordinals.offset(i as isize) as isize) as ULONG_PTR,
                        ),
                        1 as ::core::ffi::c_uint,
                    );
                }
                i = i.wrapping_add(1);
            }
            i = 0 as ::core::ffi::c_uint;
            while (i as DWORD) < (*exports).NumberOfFunctions {
                if !(*functions.offset(i as isize) == 0) {
                    j = 0 as ::core::ffi::c_uint;
                    while (j as DWORD) < (*exports).NumberOfNames {
                        if *ordinals.offset(j as isize) as ::core::ffi::c_uint == i
                            && *names.offset(j as isize) != 0
                        {
                            break;
                        }
                        j = j.wrapping_add(1);
                    }
                    if !((j as DWORD) < (*exports).NumberOfNames) {
                        snprintf(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
                            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                            (i as DWORD).wrapping_add((*exports).Base),
                        );
                        symt_new_public(
                            module,
                            ::core::ptr::null_mut::<symt_compiland>(),
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            FALSE,
                            base.wrapping_add(*functions.offset(i as isize) as DWORD) as ULONG_PTR,
                            1 as ::core::ffi::c_uint,
                        );
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
    /* no real debug info, only entry points */
    if (*module).module.SymType as ::core::ffi::c_uint
        == SymDeferred as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*module).module.SymType = SymExport;
    }
    pe_unmap_full(fmap);

    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn pe_load_debug_info(pcs: *const process, module: *mut module) -> BOOL {
    let mut ret: BOOL = FALSE;

    if dbghelp_options & SYMOPT_PUBLICS_ONLY as core::ffi::c_uint == 0 {
        ret = image_check_alternate(
            core::ptr::addr_of_mut!((*(*(*module).format_info[DFI_PE as usize]).u.pe_info).fmap),
            module,
        );
        ret = (pe_load_stabs(pcs, module) != 0 || ret != 0) as core::ffi::c_int as BOOL;
        ret = (pe_load_dwarf(module) != 0 || ret != 0) as core::ffi::c_int as BOOL;
        ret = (pe_load_msc_debug_info(pcs, module) != 0 || ret != 0) as core::ffi::c_int as BOOL;
        ret = (pe_load_rsym(module) != 0 || ret != 0) as core::ffi::c_int as BOOL;
        ret = (ret != 0 || pe_load_coff_symbol_table(module) != 0) as core::ffi::c_int as BOOL;
    }
    /* FIXME shouldn't we check that? if (!module_get_debug(pcs, module)) */
    if pe_load_export_debug_info(pcs, module) != 0 && ret == 0 {
        ret = TRUE as BOOL;
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn pe_load_native_module(
    pcs: *mut process,
    name: *const WCHAR,
    mut hFile: HANDLE,
    mut base: DWORD64,
    mut size: DWORD,
) -> *mut module {
    let mut module: *mut module = core::ptr::null_mut();
    let mut opened: BOOL = FALSE;
    let mut modfmt: *mut module_format = core::ptr::null_mut();
    let mut loaded_name: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];

    loaded_name[0] = '\0' as WCHAR;
    if hFile.is_null() {
        assert!(!name.is_null());

        hFile = FindExecutableImageExW(
            name,
            (*pcs).search_path,
            &raw mut loaded_name as PWSTR,
            None,
            core::ptr::null_mut(),
        );
        if hFile.is_null() {
            return core::ptr::null_mut();
        }
        opened = TRUE;
    } else if !name.is_null() {
        lstrcpyW(&raw mut loaded_name as LPWSTR, name as LPCWSTR);
    } else if (dbghelp_options & SYMOPT_DEFERRED_LOADS) != 0 {
        FIXME!("Trouble ahead (no module name passed in deferred mode)\n");
    }

    modfmt = HeapAlloc(
        GetProcessHeap(),
        0,
        (core::mem::size_of::<module_format>() as SIZE_T)
            .wrapping_add(core::mem::size_of::<pe_module_info>() as SIZE_T),
    ) as *mut module_format;
    if modfmt.is_null() {
        return core::ptr::null_mut();
    }
    (*modfmt).u.pe_info =
        modfmt.offset(1 as isize) as *mut pe_module_info;

    if pe_map_file(
        hFile,
        &raw mut (*(*modfmt).u.pe_info).fmap,
        DMT_PE,
    ) != 0
    {
        #[cfg(any())] // C: #ifndef __REACTOS__
        {
            // Non-__REACTOS__ builtin-search path (not compiled in the ReactOS build).
            let mut builtin: builtin_search = builtin_search {
                path: core::ptr::null_mut(),
                fmap: core::mem::zeroed(),
            };
            if (*(*modfmt).u.pe_info).fmap.u.pe.builtin != 0
                && search_dll_path(
                    pcs,
                    &raw mut loaded_name as *mut WCHAR,
                    search_builtin_pe,
                    &raw mut builtin as *mut _,
                ) != 0
            {
                image_unmap_file(&raw mut (*(*modfmt).u.pe_info).fmap);
                (*(*modfmt).u.pe_info).fmap = builtin.fmap;
            }
        }

        if base == 0 {
            base = (*(*modfmt).u.pe_info)
                .fmap
                .u
                .pe
                .ntheader
                .OptionalHeader
                .ImageBase as DWORD64;
        }
        if size == 0 {
            size = (*(*modfmt).u.pe_info)
                .fmap
                .u
                .pe
                .ntheader
                .OptionalHeader
                .SizeOfImage;
        }

        module = module_new(
            pcs,
            &raw mut loaded_name as *mut WCHAR,
            DMT_PE,
            FALSE,
            base,
            size as DWORD64,
            (*(*modfmt).u.pe_info)
                .fmap
                .u
                .pe
                .ntheader
                .FileHeader
                .TimeDateStamp as ULONG_PTR,
            (*(*modfmt).u.pe_info)
                .fmap
                .u
                .pe
                .ntheader
                .OptionalHeader
                .CheckSum as ULONG_PTR,
        );
        if !module.is_null() {
            (*module).real_path = core::ptr::null_mut();
            (*modfmt).module = module;
            (*modfmt).remove = Some(pe_module_remove);
            (*modfmt).loc_compute = None;

            (*module).format_info[(DFI_PE) as usize] = modfmt;
            if (dbghelp_options & SYMOPT_DEFERRED_LOADS) != 0 {
                (*module).module.SymType = SymDeferred;
            } else {
                pe_load_debug_info(pcs, module);
            }
            (*module).reloc_delta = (base as ULONGLONG).wrapping_sub(
                (*(*modfmt).u.pe_info)
                    .fmap
                    .u
                    .pe
                    .ntheader
                    .OptionalHeader
                    .ImageBase as ULONGLONG,
            ) as DWORD64;
        } else {
            ERR!(
                "could not load the module '%s'\n",
                debugstr_w(&raw mut loaded_name as *mut WCHAR)
            );
            #[cfg(any())] // C: #ifndef __REACTOS__
            {
                heap_free(builtin.path);
            }
            image_unmap_file(&raw mut (*(*modfmt).u.pe_info).fmap);
        }
    }

    if module.is_null() {
        HeapFree(
            GetProcessHeap(),
            0,
            modfmt as PVOID,
        );
    }

    if opened != 0 {
        CloseHandle(hFile);
    }

    return module;
}
#[no_mangle]
pub unsafe extern "C" fn pe_load_nt_header(
    hProc: HANDLE,
    base: DWORD64,
    nth: *mut IMAGE_NT_HEADERS,
) -> BOOL {
    let mut dos: IMAGE_DOS_HEADER = IMAGE_DOS_HEADER {
        e_magic: 0,
        e_cblp: 0,
        e_cp: 0,
        e_crlc: 0,
        e_cparhdr: 0,
        e_minalloc: 0,
        e_maxalloc: 0,
        e_ss: 0,
        e_sp: 0,
        e_csum: 0,
        e_ip: 0,
        e_cs: 0,
        e_lfarlc: 0,
        e_ovno: 0,
        e_res: [0; 4],
        e_oemid: 0,
        e_oeminfo: 0,
        e_res2: [0; 10],
        e_lfanew: 0,
    };
    return (ReadProcessMemory(
        hProc,
        base as *mut ::core::ffi::c_char as LPCVOID,
        core::ptr::addr_of_mut!(dos) as LPVOID,
        ::core::mem::size_of::<IMAGE_DOS_HEADER>() as SIZE_T,
        ::core::ptr::null_mut::<ULONG_PTR>(),
    ) != 0
        && dos.e_magic as u32 == IMAGE_DOS_SIGNATURE
        && ReadProcessMemory(
            hProc,
            base.wrapping_add(dos.e_lfanew as DWORD64) as *mut ::core::ffi::c_char as LPCVOID,
            nth as LPVOID,
            ::core::mem::size_of::<IMAGE_NT_HEADERS>() as SIZE_T,
            ::core::ptr::null_mut::<ULONG_PTR>(),
        ) != 0
        && (*nth).Signature == IMAGE_NT_SIGNATURE) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn pe_load_builtin_module(
    pcs: *mut process,
    name: *const WCHAR,
    base: DWORD64,
    size: DWORD64,
) -> *mut module {
    let mut size = size;
    let mut module: *mut module = core::ptr::null_mut();

    if base != 0 && (*pcs).dbg_hdr_addr != 0 {
        let mut nth: IMAGE_NT_HEADERS = core::mem::zeroed();

        if pe_load_nt_header((*pcs).handle, base, &raw mut nth) != 0 {
            if size == 0 {
                size = nth.OptionalHeader.SizeOfImage as DWORD64;
            }
            module = module_new(
                pcs,
                name,
                DMT_PE,
                FALSE,
                base,
                size,
                nth.FileHeader.TimeDateStamp as ULONG_PTR,
                nth.OptionalHeader.CheckSum as ULONG_PTR,
            );
        }
    }
    return module;
}

#[no_mangle]
pub unsafe extern "system" fn ImageDirectoryEntryToDataEx(
    base: PVOID,
    image: BOOLEAN,
    dir: USHORT,
    size: PULONG,
    section: *mut PIMAGE_SECTION_HEADER,
) -> PVOID {
    let mut nt: *const IMAGE_NT_HEADERS = core::ptr::null();
    let mut addr: DWORD = 0;

    *size = 0;
    if !section.is_null() {
        *section = core::ptr::null_mut();
    }

    nt = RtlImageNtHeader(base as *mut c_void) as *const IMAGE_NT_HEADERS;
    if nt.is_null() {
        return core::ptr::null_mut();
    }
    if (*nt).OptionalHeader.Magic as u32 == IMAGE_NT_OPTIONAL_HDR64_MAGIC {
        let nt64: *const IMAGE_NT_HEADERS64 = nt as *const IMAGE_NT_HEADERS64;

        if dir as DWORD >= (*nt64).OptionalHeader.NumberOfRvaAndSizes {
            return core::ptr::null_mut();
        }
        addr = (*nt64).OptionalHeader.DataDirectory[dir as usize].VirtualAddress;
        if addr == 0 {
            return core::ptr::null_mut();
        }
        *size = (*nt64).OptionalHeader.DataDirectory[dir as usize].Size as ULONG;
        if image as ::core::ffi::c_int != 0 || addr < (*nt64).OptionalHeader.SizeOfHeaders {
            return (base as *mut ::core::ffi::c_char).offset(addr as isize) as PVOID;
        }
    } else if (*nt).OptionalHeader.Magic as u32 == IMAGE_NT_OPTIONAL_HDR32_MAGIC {
        let nt32: *const IMAGE_NT_HEADERS32 = nt as *const IMAGE_NT_HEADERS32;

        if dir as DWORD >= (*nt32).OptionalHeader.NumberOfRvaAndSizes {
            return core::ptr::null_mut();
        }
        addr = (*nt32).OptionalHeader.DataDirectory[dir as usize].VirtualAddress;
        if addr == 0 {
            return core::ptr::null_mut();
        }
        *size = (*nt32).OptionalHeader.DataDirectory[dir as usize].Size as ULONG;
        if image as ::core::ffi::c_int != 0 || addr < (*nt32).OptionalHeader.SizeOfHeaders {
            return (base as *mut ::core::ffi::c_char).offset(addr as isize) as PVOID;
        }
    } else {
        return core::ptr::null_mut();
    }

    return RtlImageRvaToVa(
        nt as *mut _,
        base as *mut ::core::ffi::c_void,
        addr,
        section as *mut *mut IMAGE_SECTION_HEADER,
    );
}

#[no_mangle]
pub unsafe extern "system" fn ImageDirectoryEntryToData(
    base: PVOID,
    image: BOOLEAN,
    dir: USHORT,
    size: PULONG,
) -> PVOID {
    ImageDirectoryEntryToDataEx(base, image, dir, size, core::ptr::null_mut())
}

// pe_module.c:43-46 `struct pe_module_info` (module-private, translated from its C definition).
#[repr(C)]
pub struct pe_module_info {
    pub fmap: image_file_map,
}
