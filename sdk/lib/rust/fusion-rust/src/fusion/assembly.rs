use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const MAX_CLR_TABLES: usize = 64;

pub const MD_STRINGS_BIT: DWORD = 0x1;

pub const MD_GUIDS_BIT: DWORD = 0x2;

pub const MD_BLOBS_BIT: DWORD = 0x4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagCLRTABLE {
    pub rows: INT,
    pub offset: DWORD,
}
pub type CLRTABLE = tagCLRTABLE;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct tagASSEMBLY {
    pub path: LPWSTR,

    pub hfile: HANDLE,
    pub hmap: HANDLE,
    pub data: *mut BYTE,

    pub nthdr: *mut IMAGE_NT_HEADERS,
    pub corhdr: *mut IMAGE_COR20_HEADER,

    pub metadatahdr: *mut METADATAHDR,

    pub tableshdr: *mut METADATATABLESHDR,
    pub numtables: DWORD,
    pub numrows: *mut DWORD,
    pub tables: [CLRTABLE; MAX_CLR_TABLES],

    pub stringsz: DWORD,
    pub guidsz: DWORD,
    pub blobsz: DWORD,

    pub strings: *mut BYTE,
    pub blobs: *mut BYTE,
}

pub const MAX_TABLES_WORD: INT = 0xFFFF;

pub const MAX_TABLES_1BIT_ENCODE: INT = 32767;

pub const MAX_TABLES_2BIT_ENCODE: INT = 16383;

pub const MAX_TABLES_3BIT_ENCODE: INT = 8191;

pub const MAX_TABLES_5BIT_ENCODE: INT = 2047;

const mdtModule: DWORD = 0x00000000;
const mdtTypeRef: DWORD = 0x01000000;
const mdtTypeDef: DWORD = 0x02000000;
const mdtFieldDef: DWORD = 0x04000000;
const mdtMethodDef: DWORD = 0x06000000;
const mdtParamDef: DWORD = 0x08000000;
const mdtInterfaceImpl: DWORD = 0x09000000;
const mdtMemberRef: DWORD = 0x0A000000;
const mdtCustomAttribute: DWORD = 0x0C000000;
const mdtPermission: DWORD = 0x0E000000;
const mdtSignature: DWORD = 0x11000000;
const mdtEvent: DWORD = 0x14000000;
const mdtProperty: DWORD = 0x17000000;
const mdtModuleRef: DWORD = 0x1A000000;
const mdtTypeSpec: DWORD = 0x1B000000;
const mdtAssembly: DWORD = 0x20000000;
const mdtAssemblyRef: DWORD = 0x23000000;
const mdtFile: DWORD = 0x26000000;
const mdtExportedType: DWORD = 0x27000000;
const mdtManifestResource: DWORD = 0x28000000;
unsafe extern "C" fn rva_to_offset(nthdrs: *mut IMAGE_NT_HEADERS, rva: DWORD) -> DWORD {
    let mut offset: DWORD = rva;
    let mut limit: DWORD;
    let mut img: *mut IMAGE_SECTION_HEADER;
    let mut i: WORD;

    img = IMAGE_FIRST_SECTION!(nthdrs);

    if rva < (*img).PointerToRawData {
        return rva;
    }

    i = 0;
    while (i as ::core::ffi::c_int) < (*nthdrs).FileHeader.NumberOfSections as ::core::ffi::c_int {
        if (*img.offset(i as isize)).SizeOfRawData != 0 {
            limit = (*img.offset(i as isize)).SizeOfRawData;
        } else {
            limit = (*img.offset(i as isize)).Misc.VirtualSize;
        }

        if rva >= (*img.offset(i as isize)).VirtualAddress
            && rva < (*img.offset(i as isize)).VirtualAddress.wrapping_add(limit)
        {
            if (*img.offset(i as isize)).PointerToRawData != 0 {
                offset = offset.wrapping_sub((*img.offset(i as isize)).VirtualAddress);
                offset = offset.wrapping_add((*img.offset(i as isize)).PointerToRawData);
            }

            return offset;
        }

        i = i.wrapping_add(1);
    }

    return 0;
}

unsafe extern "C" fn GetData(pData: *mut BYTE, pLength: *mut ULONG) -> *mut BYTE {
    if (*pData as ULONG & 0x80) == 0x00 {
        *pLength = (*pData as ULONG & 0x7f);
        return pData.offset(1 as isize);
    }

    if (*pData as ULONG & 0xC0) == 0x80 {
        *pLength = (((*pData as ULONG & 0x3f) << 8)
            | (*pData.offset(1 as isize) as ULONG));
        return pData.offset(2 as isize);
    }

    if (*pData as ULONG & 0xE0) == 0xC0 {
        *pLength = (((*pData as ULONG & 0x1f) << 24)
            | ((*pData.offset(1 as isize) as ULONG) << 16)
            | ((*pData.offset(2 as isize) as ULONG) << 8)
            | (*pData.offset(3 as isize) as ULONG));
        return pData.offset(4 as isize);
    }

    *pLength = (-(1 as ::core::ffi::c_int)) as ULONG;
    return (0 as usize) as *mut BYTE;
}

unsafe extern "C" fn assembly_data_offset(assembly: *mut ASSEMBLY, offset: ULONG) -> *mut core::ffi::c_void {
    return (*assembly).data.offset(offset as isize) as *mut BYTE as *mut core::ffi::c_void;
}

unsafe extern "C" fn get_table_size(assembly: *const ASSEMBLY, index: DWORD) -> ULONG {
    let mut size: DWORD;
    let mut tables: INT;

    let token: DWORD = TokenFromTable!(index);
    match token {
        mdtModule => {
            size = (core::mem::size_of::<MODULETABLE>() as usize)
                .wrapping_add(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                )
                .wrapping_add(
                    (2 as usize).wrapping_mul(
                        ((*assembly).guidsz as usize)
                            .wrapping_sub(core::mem::size_of::<WORD>()),
                    ),
                ) as DWORD;
        }
        mdtTypeRef => {
            size = (core::mem::size_of::<TYPEREFTABLE>() as usize).wrapping_add(
                (2 as usize).wrapping_mul(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ),
            ) as DWORD;

            /* ResolutionScope:ResolutionScope */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtModule) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtModuleRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtAssemblyRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeRef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtTypeDef => {
            size = (core::mem::size_of::<TYPEDEFTABLE>() as usize).wrapping_add(
                (2 as usize).wrapping_mul(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ),
            ) as DWORD;

            /* Extends:TypeDefOrRef */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtTypeRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeSpec) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;

            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtFieldDef => {
            size = (core::mem::size_of::<FIELDTABLE>() as usize)
                .wrapping_add(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                )
                .wrapping_add(
                    ((*assembly).blobsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ) as DWORD;
        }
        mdtMethodDef => {
            size = (core::mem::size_of::<METHODDEFTABLE>() as usize)
                .wrapping_add(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                )
                .wrapping_add(
                    ((*assembly).blobsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ) as DWORD;

            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtParamDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtParamDef => {
            size = (core::mem::size_of::<PARAMTABLE>() as usize).wrapping_add(
                ((*assembly).stringsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;
        }
        mdtInterfaceImpl => {
            size = core::mem::size_of::<INTERFACEIMPLTABLE>() as DWORD;

            /* Interface:TypeDefOrRef */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtTypeRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeSpec) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtMemberRef => {
            size = (core::mem::size_of::<MEMBERREFTABLE>() as usize)
                .wrapping_add(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                )
                .wrapping_add(
                    ((*assembly).blobsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ) as DWORD;

            /* Class:MemberRefParent */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtTypeRef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtModuleRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeSpec) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_3BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x0B000000 => { /* FIXME */
            size = (core::mem::size_of::<CONSTANTTABLE>() as usize).wrapping_add(
                ((*assembly).blobsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* Parent:HasConstant */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtParamDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtProperty) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtCustomAttribute => {
            size = (core::mem::size_of::<CUSTOMATTRIBUTETABLE>() as usize).wrapping_add(
                ((*assembly).blobsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* Parent:HasCustomAttribute */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtParamDef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtInterfaceImpl) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtMemberRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtPermission) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtProperty) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtEvent) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtSignature) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtModuleRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeSpec) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtAssembly) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtFile) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtExportedType) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtManifestResource) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_5BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;

            /* Type:CustomAttributeType */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtMemberRef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_3BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x0D000000 => { /* FIXME */
            size = (core::mem::size_of::<FIELDMARSHALTABLE>() as usize).wrapping_add(
                ((*assembly).blobsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* Parent:HasFieldMarshal */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtParamDef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_1BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtPermission => {
            size = (core::mem::size_of::<DECLSECURITYTABLE>() as usize).wrapping_add(
                ((*assembly).blobsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* Parent:HasDeclSecurity */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtAssembly) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x0F000000 => { /* FIXME */
            size = core::mem::size_of::<CLASSLAYOUTTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x10000000 => { /* FIXME */
            size = core::mem::size_of::<FIELDLAYOUTTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtSignature => {
            size = (core::mem::size_of::<STANDALONESIGTABLE>() as usize).wrapping_add(
                ((*assembly).blobsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;
        }
        t if t == 0x12000000 => { /* FIXME */
            size = core::mem::size_of::<EVENTMAPTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtEvent) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtEvent => {
            size = (core::mem::size_of::<EVENTTABLE>() as usize).wrapping_add(
                ((*assembly).stringsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* EventType:TypeDefOrRef */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtTypeRef) as usize].rows,
            );
            tables = max!(
                tables,
                (*assembly).tables[TableFromToken!(mdtTypeSpec) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x15000000 => { /* FIXME */
            size = core::mem::size_of::<PROPERTYMAPTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtProperty) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtProperty => {
            size = (core::mem::size_of::<PROPERTYTABLE>() as usize)
                .wrapping_add(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                )
                .wrapping_add(
                    ((*assembly).blobsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ) as DWORD;
        }
        t if t == 0x18000000 => { /* FIXME */
            size = core::mem::size_of::<METHODSEMANTICSTABLE>() as DWORD;

            /* Association:HasSemantics */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtEvent) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtProperty) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_1BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;

            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x19000000 => { /* FIXME */
            size = core::mem::size_of::<METHODIMPLTABLE>() as DWORD;

            /* MethodBody:MethodDefOrRef, MethodDeclaration:MethodDefOrRef */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtMemberRef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_1BIT_ENCODE as INT) {
                    (2 as usize).wrapping_mul(core::mem::size_of::<WORD>())
                } else {
                    0 as usize
                },
            ) as DWORD;

            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtModuleRef => {
            size = (core::mem::size_of::<MODULEREFTABLE>() as usize).wrapping_add(
                ((*assembly).stringsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;
        }
        mdtTypeSpec => {
            size = (core::mem::size_of::<TYPESPECTABLE>() as usize).wrapping_add(
                ((*assembly).blobsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;
        }
        t if t == 0x1C000000 => { /* FIXME */
            size = (core::mem::size_of::<IMPLMAPTABLE>() as usize).wrapping_add(
                ((*assembly).stringsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* MemberForwarded:MemberForwarded */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_1BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;

            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtModuleRef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x1D000000 => { /* FIXME */
            size = core::mem::size_of::<FIELDRVATABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtFieldDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtAssembly => {
            size = (core::mem::size_of::<ASSEMBLYTABLE>() as usize)
                .wrapping_add(
                    (2 as usize).wrapping_mul(
                        ((*assembly).stringsz as usize)
                            .wrapping_sub(core::mem::size_of::<WORD>()),
                    ),
                )
                .wrapping_add(
                    ((*assembly).blobsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ) as DWORD;
        }
        t if t == 0x20000001 => { /* FIXME */
            size = core::mem::size_of::<ASSEMBLYPROCESSORTABLE>() as DWORD;
        }
        t if t == 0x22000000 => { /* FIXME */
            size = core::mem::size_of::<ASSEMBLYOSTABLE>() as DWORD;
        }
        mdtAssemblyRef => {
            size = (core::mem::size_of::<ASSEMBLYREFTABLE>() as usize)
                .wrapping_add(
                    (2 as usize).wrapping_mul(
                        ((*assembly).stringsz as usize)
                            .wrapping_sub(core::mem::size_of::<WORD>()),
                    ),
                )
                .wrapping_add(
                    (2 as usize).wrapping_mul(
                        ((*assembly).blobsz as usize)
                            .wrapping_sub(core::mem::size_of::<WORD>()),
                    ),
                ) as DWORD;
        }
        t if t == 0x24000000 => { /* FIXME */
            size = core::mem::size_of::<ASSEMBLYREFPROCESSORTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtAssemblyRef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x25000000 => { /* FIXME */
            size = core::mem::size_of::<ASSEMBLYREFOSTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtAssemblyRef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtFile => {
            size = (core::mem::size_of::<FILETABLE>() as usize)
                .wrapping_add(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                )
                .wrapping_add(
                    ((*assembly).blobsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ) as DWORD;
        }
        mdtExportedType => {
            size = (core::mem::size_of::<EXPORTEDTYPETABLE>() as usize).wrapping_add(
                (2 as usize).wrapping_mul(
                    ((*assembly).stringsz as usize)
                        .wrapping_sub(core::mem::size_of::<WORD>()),
                ),
            ) as DWORD;

            /* Implementation:Implementation */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtFile) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtMethodDef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        mdtManifestResource => {
            size = (core::mem::size_of::<MANIFESTRESTABLE>() as usize).wrapping_add(
                ((*assembly).stringsz as usize)
                    .wrapping_sub(core::mem::size_of::<WORD>()),
            ) as DWORD;

            /* Implementation:Implementation */
            tables = max!(
                (*assembly).tables[TableFromToken!(mdtFile) as usize].rows,
                (*assembly).tables[TableFromToken!(mdtAssemblyRef) as usize].rows,
            );
            size = (size as usize).wrapping_add(
                if tables > (MAX_TABLES_2BIT_ENCODE as INT) {
                    core::mem::size_of::<WORD>()
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        t if t == 0x29000000 => { /* FIXME */
            size = core::mem::size_of::<NESTEDCLASSTABLE>() as DWORD;
            size = (size as usize).wrapping_add(
                if (*assembly).tables[TableFromToken!(mdtTypeDef) as usize].rows
                    > MAX_TABLES_WORD
                {
                    (2 as usize).wrapping_mul(core::mem::size_of::<WORD>())
                } else {
                    0 as usize
                },
            ) as DWORD;
        }
        _ => return 0 as ULONG,
    }

    return size as ULONG;
}

unsafe extern "C" fn parse_clr_tables(assembly: *mut ASSEMBLY, offset: ULONG) -> HRESULT {
    let mut i: DWORD;
    let mut count: DWORD;
    let mut currofs: ULONG;
    let mut mask: ULONGLONG;

    currofs = offset;
    (*assembly).tableshdr = assembly_data_offset(assembly, currofs) as *mut METADATATABLESHDR;
    if (*assembly).tableshdr.is_null() {
        return E_FAIL;
    }

    (*assembly).stringsz = (if (*(*assembly).tableshdr).HeapOffsetSizes as ::core::ffi::c_int
        & (MD_STRINGS_BIT as i32)
        != 0
    {
        ::core::mem::size_of::<DWORD>() as usize
    } else {
        ::core::mem::size_of::<WORD>() as usize
    }) as DWORD;
    (*assembly).guidsz = (if (*(*assembly).tableshdr).HeapOffsetSizes as ::core::ffi::c_int
        & (MD_GUIDS_BIT as i32)
        != 0
    {
        ::core::mem::size_of::<DWORD>() as usize
    } else {
        ::core::mem::size_of::<WORD>() as usize
    }) as DWORD;
    (*assembly).blobsz = (if (*(*assembly).tableshdr).HeapOffsetSizes as ::core::ffi::c_int
        & (MD_BLOBS_BIT as i32)
        != 0
    {
        ::core::mem::size_of::<DWORD>() as usize
    } else {
        ::core::mem::size_of::<WORD>() as usize
    }) as DWORD;

    currofs = (currofs as ::core::ffi::c_ulonglong).wrapping_add(
        ::core::mem::size_of::<METADATATABLESHDR>() as usize as ::core::ffi::c_ulonglong,
    ) as ULONG as ULONG;
    (*assembly).numrows = assembly_data_offset(assembly, currofs) as *mut DWORD;
    if (*assembly).numrows.is_null() {
        return E_FAIL;
    }

    memset(
        &raw mut (*assembly).tables as *mut CLRTABLE as *mut ::core::ffi::c_void,
        -(1 as ::core::ffi::c_int),
        (MAX_CLR_TABLES as usize).wrapping_mul(::core::mem::size_of::<CLRTABLE>() as usize),
    );

    count = 0 as DWORD;
    i = count;
    mask = 1 as ULONGLONG;
    while i < MAX_CLR_TABLES as DWORD {
        if (*(*assembly).tableshdr).MaskValid.QuadPart as ULONGLONG & mask != 0 {
            let fresh15 = count;
            count = count.wrapping_add(1);
            (*assembly).tables[i as usize].rows =
                *(*assembly).numrows.offset(fresh15 as isize) as INT;
        }
        i = i.wrapping_add(1);
        mask <<= 1 as ::core::ffi::c_int;
    }
    (*assembly).numtables = count;
    currofs = (currofs as ::core::ffi::c_ulonglong).wrapping_add(
        ((*assembly).numtables as usize).wrapping_mul(::core::mem::size_of::<DWORD>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as ULONG as ULONG;

    i = 0 as DWORD;
    mask = 1 as ULONGLONG;
    while i < MAX_CLR_TABLES as DWORD {
        if (*(*assembly).tableshdr).MaskValid.QuadPart as ULONGLONG & mask != 0 {
            (*assembly).tables[i as usize].offset = currofs as DWORD;
            currofs = currofs.wrapping_add(
                get_table_size(assembly, i)
                    .wrapping_mul((*assembly).tables[i as usize].rows as ULONG),
            );
        }
        i = i.wrapping_add(1);
        mask <<= 1 as ::core::ffi::c_int;
    }

    return S_OK;
}

unsafe extern "C" fn parse_metadata_header(assembly: *mut ASSEMBLY, hdrsz: *mut DWORD) -> HRESULT {
    let mut metadatahdr: *mut METADATAHDR = core::ptr::null_mut();
    let mut ptr: *mut BYTE = core::ptr::null_mut();
    let mut dest: *mut BYTE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut ofs: DWORD = 0;
    let mut rva: ULONG = 0;

    rva = (*(*assembly).corhdr).MetaData.VirtualAddress as ULONG;
    ptr = ImageRvaToVa(
        (*assembly).nthdr as PIMAGE_NT_HEADERS,
        (*assembly).data as PVOID,
        rva,
        core::ptr::null_mut::<PIMAGE_SECTION_HEADER>(),
    ) as *mut BYTE;
    if ptr.is_null() {
        return E_FAIL;
    }

    metadatahdr = ptr as *mut METADATAHDR;

    (*assembly).metadatahdr =
        malloc(core::mem::size_of::<METADATAHDR>() as size_t) as *mut METADATAHDR;
    if (*assembly).metadatahdr.is_null() {
        return E_OUTOFMEMORY;
    }

    size = core::mem::offset_of!(METADATAHDR, Version) as DWORD;
    memcpy(
        (*assembly).metadatahdr as *mut core::ffi::c_void,
        metadatahdr as *const core::ffi::c_void,
        size as size_t,
    );

    (*(*assembly).metadatahdr).Version = core::ptr::addr_of_mut!((*metadatahdr).Version) as LPSTR;

    ofs = core::mem::offset_of!(METADATAHDR, Flags) as DWORD;
    ptr = ptr.add(
        (core::mem::offset_of!(METADATAHDR, Version)
            + (*metadatahdr).VersionLength as usize
            + 1) as usize,
    );
    dest = ((*assembly).metadatahdr as *mut BYTE).add(ofs as usize);
    memcpy(
        dest as *mut core::ffi::c_void,
        ptr as *const core::ffi::c_void,
        (core::mem::size_of::<METADATAHDR>() - ofs as usize) as size_t,
    );

    *hdrsz = (core::mem::size_of::<METADATAHDR>()
        - core::mem::size_of::<LPSTR>()
        + (*metadatahdr).VersionLength as usize
        + 1) as DWORD;

    return S_OK;
}

unsafe extern "C" fn parse_clr_metadata(mut assembly: *mut ASSEMBLY) -> HRESULT {
    let mut streamhdr: *mut METADATASTREAMHDR = core::ptr::null_mut::<METADATASTREAMHDR>();
    let mut rva: ULONG = 0;
    let mut i: ULONG = 0;
    let mut ofs: ULONG = 0;
    let mut stream: LPSTR = core::ptr::null_mut::<CHAR>();
    let mut hr: HRESULT = 0;
    let mut hdrsz: DWORD = 0;
    let mut ptr: *mut BYTE = core::ptr::null_mut::<BYTE>();

    hr = parse_metadata_header(assembly, core::ptr::addr_of_mut!(hdrsz));
    if hr < 0 {
        return hr;
    }

    rva = (*(*assembly).corhdr).MetaData.VirtualAddress as ULONG;
    ptr = ImageRvaToVa(
        (*assembly).nthdr as PIMAGE_NT_HEADERS,
        (*assembly).data as PVOID,
        rva.wrapping_add(hdrsz as ULONG),
        core::ptr::null_mut::<PIMAGE_SECTION_HEADER>(),
    ) as *mut BYTE;
    if ptr.is_null() {
        return E_FAIL;
    }

    i = 0 as ULONG;
    while i < (*(*assembly).metadatahdr).Streams as ULONG {
        streamhdr = ptr as *mut METADATASTREAMHDR;
        ofs = rva_to_offset(
            (*assembly).nthdr,
            (rva as DWORD).wrapping_add((*streamhdr).Offset),
        ) as ULONG;

        ptr = ptr.offset(core::mem::size_of::<METADATASTREAMHDR>() as isize);
        stream = ptr as LPSTR;

        if lstrcmpA(stream as LPCSTR, b"#~\0" as *const u8 as LPCSTR) == 0 {
            hr = parse_clr_tables(assembly, ofs);
            if hr < 0 {
                return hr;
            }
        } else if lstrcmpA(stream as LPCSTR, b"#Strings\0" as *const u8 as LPCSTR) == 0
            || lstrcmpA(stream as LPCSTR, b"Strings\0" as *const u8 as LPCSTR) == 0
        {
            (*assembly).strings = assembly_data_offset(assembly, ofs) as *mut BYTE;
        } else if lstrcmpA(stream as LPCSTR, b"#Blob\0" as *const u8 as LPCSTR) == 0
            || lstrcmpA(stream as LPCSTR, b"Blob\0" as *const u8 as LPCSTR) == 0
        {
            (*assembly).blobs = assembly_data_offset(assembly, ofs) as *mut BYTE;
        }

        ptr = ptr.offset(
            ((lstrlenA(stream as LPCSTR) + 1 + 3)
                & !3) as isize,
        );
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn parse_pe_header(assembly: *mut ASSEMBLY) -> HRESULT {
    let mut datadirs: *mut IMAGE_DATA_DIRECTORY = core::ptr::null_mut::<IMAGE_DATA_DIRECTORY>();

    (*assembly).nthdr = ImageNtHeader((*assembly).data as PVOID) as *mut IMAGE_NT_HEADERS;
    if (*assembly).nthdr.is_null() {
        return E_FAIL;
    }

    if (*(*assembly).nthdr).OptionalHeader.Magic as ::core::ffi::c_int == (IMAGE_NT_OPTIONAL_HDR64_MAGIC as i32) {
        let opthdr: *mut IMAGE_OPTIONAL_HEADER64 = core::ptr::addr_of_mut!((*(*assembly).nthdr).OptionalHeader) as *mut IMAGE_OPTIONAL_HEADER64;
        datadirs = core::ptr::addr_of_mut!((*opthdr).DataDirectory) as *mut IMAGE_DATA_DIRECTORY;
    } else {
        let opthdr_0: *mut IMAGE_OPTIONAL_HEADER32 = core::ptr::addr_of_mut!((*(*assembly).nthdr).OptionalHeader) as *mut IMAGE_OPTIONAL_HEADER32;
        datadirs = core::ptr::addr_of_mut!((*opthdr_0).DataDirectory) as *mut IMAGE_DATA_DIRECTORY;
    }

    if datadirs.is_null() {
        return E_FAIL;
    }

    if (*datadirs.offset(IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR as isize)).VirtualAddress == 0
        || (*datadirs.offset(IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR as isize)).Size == 0
    {
        return E_FAIL;
    }

    (*assembly).corhdr = ImageRvaToVa(
        (*assembly).nthdr as PIMAGE_NT_HEADERS,
        (*assembly).data as PVOID,
        (*datadirs.offset(IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR as isize)).VirtualAddress as ULONG,
        core::ptr::null_mut::<PIMAGE_SECTION_HEADER>(),
    ) as *mut IMAGE_COR20_HEADER;
    if (*assembly).corhdr.is_null() {
        return E_FAIL;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_create(out: *mut *mut ASSEMBLY, file: LPCWSTR) -> HRESULT {
    let mut assembly: *mut ASSEMBLY = core::ptr::null_mut();
    let mut hr: HRESULT;

    *out = core::ptr::null_mut();

    assembly = calloc(1, core::mem::size_of::<ASSEMBLY>()) as *mut ASSEMBLY;
    if assembly.is_null() {
        return E_OUTOFMEMORY;
    }

    'failed: {
        (*assembly).path = wcsdup(file);
        if (*assembly).path.is_null() {
            hr = E_OUTOFMEMORY;
            break 'failed;
        }

        (*assembly).hfile = CreateFileW(
            file,
            GENERIC_READ,
            FILE_SHARE_READ,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            core::ptr::null_mut(),
        );
        if (*assembly).hfile == INVALID_HANDLE_VALUE {
            hr = HRESULT_FROM_WIN32!(GetLastError());
            break 'failed;
        }

        (*assembly).hmap = CreateFileMappingW(
            (*assembly).hfile,
            core::ptr::null_mut(),
            PAGE_READONLY,
            0,
            0,
            core::ptr::null(),
        );
        if (*assembly).hmap.is_null() {
            hr = HRESULT_FROM_WIN32!(GetLastError());
            break 'failed;
        }

        (*assembly).data = MapViewOfFile(
            (*assembly).hmap,
            FILE_MAP_READ,
            0,
            0,
            0,
        ) as *mut BYTE;
        if (*assembly).data.is_null() {
            hr = HRESULT_FROM_WIN32!(GetLastError());
            break 'failed;
        }

        hr = parse_pe_header(assembly);
        if hr < 0 {
            break 'failed;
        }

        hr = parse_clr_metadata(assembly);
        if hr < 0 {
            break 'failed;
        }

        *out = assembly;
        return S_OK;
    }

    assembly_release(assembly);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_release(assembly: *mut ASSEMBLY) -> HRESULT {
    if assembly.is_null() {
        return S_OK;
    }
    free((*assembly).metadatahdr as *mut core::ffi::c_void);
    free((*assembly).path as *mut core::ffi::c_void);
    UnmapViewOfFile((*assembly).data as LPCVOID);
    CloseHandle((*assembly).hmap);
    CloseHandle((*assembly).hfile);
    free(assembly as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "C" fn assembly_dup_str(assembly: *const ASSEMBLY, index: DWORD) -> LPWSTR {
    let mut len: ::core::ffi::c_int = 0;
    let mut cpy: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let str: LPCSTR = (*assembly).strings.add(index as usize) as *mut BYTE as LPCSTR;

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        str,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );

    cpy = malloc((len as usize) * ::core::mem::size_of::<WCHAR>()) as LPWSTR;
    if !cpy.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            str,
            -(1 as ::core::ffi::c_int),
            cpy,
            len,
        );
    }

    return cpy;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_name(assembly: *mut ASSEMBLY, name: *mut LPWSTR) -> HRESULT {
    let mut ptr: *mut BYTE = core::ptr::null_mut();
    let mut offset: LONG;
    let mut stridx: DWORD;

    // mdtAssembly: token table id 0x20 << 24 (value not in import list)
    offset = (*assembly).tables[TableFromToken!(0x20000000u32) as usize].offset as LONG;
    if offset == -(1 as LONG) {
        return E_FAIL;
    }

    ptr = assembly_data_offset(assembly, offset as ULONG) as *mut BYTE;
    if ptr.is_null() {
        return E_FAIL;
    }

    ptr = ptr.add(core::mem::offset_of!(ASSEMBLYTABLE, PublicKey) + (*assembly).blobsz as usize);
    if (*assembly).stringsz as usize == core::mem::size_of::<DWORD>() {
        stridx = *(ptr as *mut DWORD);
    } else {
        stridx = *(ptr as *mut WORD) as DWORD;
    }

    *name = assembly_dup_str(assembly, stridx);
    if (*name).is_null() {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_path(assembly: *const ASSEMBLY, path: *mut LPWSTR) -> HRESULT {
    let cpy: *mut WCHAR = malloc(
        ((lstrlenW((*assembly).path as LPCWSTR) + 1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    *path = cpy as LPWSTR;
    if !cpy.is_null() {
        lstrcpyW(cpy as LPWSTR, (*assembly).path as LPCWSTR);
    } else {
        return E_OUTOFMEMORY;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_version(assembly: *mut ASSEMBLY, version: *mut LPWSTR) -> HRESULT {
    static format: [WCHAR; 12] = [
    0x0025u16, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0025, 0x0075, 0x002E, 0x0025,
    0x0075, 0x0000,
];

    let mut asmtbl: *mut ASSEMBLYTABLE = core::ptr::null_mut();
    let mut offset: LONG;

    *version = core::ptr::null_mut();

    offset = (*assembly).tables[TableFromToken!(mdtAssembly) as usize].offset as LONG;
    if offset == -1 {
        return E_FAIL;
    }

    asmtbl = assembly_data_offset(assembly, offset as ULONG) as *mut ASSEMBLYTABLE;
    if asmtbl.is_null() {
        return E_FAIL;
    }

    *version = malloc((24 as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
    if (*version).is_null() {
        return E_OUTOFMEMORY;
    }

    swprintf(
        *version,
        24 as usize,
        core::ptr::addr_of!(format) as *const WCHAR,
        (*asmtbl).MajorVersion as i32,
        (*asmtbl).MinorVersion as i32,
        (*asmtbl).BuildNumber as i32,
        (*asmtbl).RevisionNumber as i32,
    );

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_architecture(assembly: *mut ASSEMBLY) -> PEKIND {
    if (*(*assembly).corhdr).MajorRuntimeVersion as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        && (*(*assembly).corhdr).MinorRuntimeVersion as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        return peNone;
    }
    if (*(*assembly).nthdr).OptionalHeader.Magic as ::core::ffi::c_int == IMAGE_NT_OPTIONAL_HDR64_MAGIC as ::core::ffi::c_int {
        return peAMD64;
    }
    if ((*(*assembly).corhdr).Flags & (COMIMAGE_FLAGS_ILONLY as DWORD)) != 0
        && ((*(*assembly).corhdr).Flags & (COMIMAGE_FLAGS_32BITREQUIRED as DWORD)) == 0
    {
        return peMSIL;
    }
    return peI386;
}

unsafe extern "C" fn assembly_get_blob(assembly: *mut ASSEMBLY, index: DWORD, size: *mut ULONG) -> *mut BYTE {
    return GetData((*assembly).blobs.offset(index as isize) as *mut BYTE, size);
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_pubkey_token(
    assembly: *mut ASSEMBLY,
    token: *mut LPWSTR,
) -> HRESULT {
    let mut i: ULONG = 0;
    let mut size: ULONG = 0;
    let mut offset: LONG = 0;
    let mut hashdata: [BYTE; 20] = [0; 20];
    let mut pubkey: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut ptr: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut tokbytes: [BYTE; (BYTES_PER_TOKEN as _)] = [0; (BYTES_PER_TOKEN as _)];
    let mut tok: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut idx: DWORD = 0;

    *token = core::ptr::null_mut::<WCHAR>();

    offset = (*assembly).tables[((TableFromToken!(mdtAssembly) as ULONG) >> 24) as usize].offset as LONG;
    if offset == -(1 as LONG) {
        return E_FAIL;
    }

    ptr = assembly_data_offset(assembly, offset as ULONG) as *mut BYTE;
    if ptr.is_null() {
        return E_FAIL;
    }

    ptr = ptr.offset(core::mem::offset_of!(ASSEMBLYTABLE, PublicKey) as isize);
    if (*assembly).blobsz as usize == core::mem::size_of::<DWORD>() as usize {
        idx = *(ptr as *mut DWORD);
    } else {
        idx = *(ptr as *mut WORD) as DWORD;
    }

    pubkey = assembly_get_blob(assembly, idx, &raw mut size);

    if BCryptHash(
        BCRYPT_SHA1_ALG_HANDLE,
        core::ptr::null_mut::<UCHAR>(),
        0 as ULONG,
        pubkey as PUCHAR,
        size,
        &raw mut hashdata as PUCHAR,
        core::mem::size_of::<[BYTE; 20]>() as ULONG,
    ) != STATUS_SUCCESS
    {
        return E_FAIL;
    }

    size = core::mem::size_of::<[BYTE; 20]>() as ULONG;
    i = size.wrapping_sub(1 as ULONG);
    while i >= size.wrapping_sub(8 as ULONG) {
        tokbytes[size.wrapping_sub(i).wrapping_sub(1 as ULONG) as usize] =
            hashdata[i as usize];
        i = i.wrapping_sub(1);
    }

    tok = malloc(
        ((TOKEN_LENGTH + 1) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if tok.is_null() {
        return E_OUTOFMEMORY;
    }

    token_to_str(&raw mut tokbytes as *mut BYTE, tok as LPWSTR);

    *token = tok as LPWSTR;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_runtime_version(assembly: *mut ASSEMBLY, version: *mut LPSTR) -> HRESULT {
    *version = (*(*assembly).metadatahdr).Version;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn assembly_get_external_files(assembly: *mut ASSEMBLY, files: *mut *mut LPWSTR, count: *mut DWORD) -> HRESULT {
    let mut offset: LONG;
    let mut i: INT;
    let mut num_rows: INT;
    let mut ret: *mut *mut WCHAR;
    let mut ptr: *mut BYTE;
    let mut idx: DWORD;

    *count = 0;

    offset = (*assembly).tables[TableFromToken!(mdtFile) as usize].offset as LONG;
    if offset == -1 {
        return S_OK;
    }

    ptr = assembly_data_offset(assembly, offset as ULONG) as *mut BYTE;
    if ptr.is_null() {
        return S_OK;
    }

    num_rows = (*assembly).tables[TableFromToken!(mdtFile) as usize].rows;
    if num_rows <= 0 {
        return S_OK;
    }

    ret = malloc((num_rows as usize).wrapping_mul(core::mem::size_of::<*mut WCHAR>()))
        as *mut *mut WCHAR;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < num_rows {
        ptr = ptr.offset(core::mem::size_of::<DWORD>() as isize);
        if (*assembly).stringsz as usize == core::mem::size_of::<DWORD>() {
            idx = *(ptr as *mut DWORD);
        } else {
            idx = *(ptr as *mut WORD) as DWORD;
        }

        *ret.offset(i as isize) = assembly_dup_str(assembly, idx) as *mut WCHAR;
        if (*ret.offset(i as isize)).is_null() {
            while i >= 0 {
                free(*ret.offset(i as isize) as *mut core::ffi::c_void);
                i -= 1;
            }
            free(ret as *mut core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
        ptr = ptr.offset((*assembly).stringsz as isize);
        ptr = ptr.offset((*assembly).blobsz as isize);
        i += 1;
    }
    *count = num_rows as DWORD;
    *files = ret as *mut LPWSTR;
    return S_OK;
}
