use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const GET_BE_WORD_UNUSED: () = ();

pub const CMAP_TAG: u32 = 0x7061_6d63;

pub const GPOS_LOOKUP_ADJUST_SINGLE: i32 = 0x1;
pub const GPOS_LOOKUP_ADJUST_PAIR: i32 = 0x2;
pub const GPOS_LOOKUP_ATTACH_CURSIVE: i32 = 0x3;
pub const GPOS_LOOKUP_ATTACH_MARK_TO_BASE: i32 = 0x4;
pub const GPOS_LOOKUP_ATTACH_MARK_TO_LIGATURE: i32 = 0x5;
pub const GPOS_LOOKUP_ATTACH_MARK_TO_MARK: i32 = 0x6;
pub const GPOS_LOOKUP_POSITION_CONTEXT: i32 = 0x7;
pub const GPOS_LOOKUP_POSITION_CONTEXT_CHAINED: i32 = 0x8;
pub const GPOS_LOOKUP_POSITION_EXTENSION: i32 = 0x9;

pub const GSUB_LOOKUP_SINGLE: i32 = 0x1;
pub const GSUB_LOOKUP_MULTIPLE: i32 = 0x2;
pub const GSUB_LOOKUP_ALTERNATE: i32 = 0x3;
pub const GSUB_LOOKUP_LIGATURE: i32 = 0x4;
pub const GSUB_LOOKUP_CONTEXT: i32 = 0x5;
pub const GSUB_LOOKUP_CONTEXT_CHAINED: i32 = 0x6;
pub const GSUB_LOOKUP_EXTENSION: i32 = 0x7;
pub const GSUB_LOOKUP_CONTEXT_CHAINED_REVERSE: i32 = 0x8;

#[repr(C)]
pub struct CMAP_EncodingRecord {
    pub platformID: WORD,
    pub encodingID: WORD,
    pub offset: DWORD,
}

#[repr(C)]
pub struct CMAP_Header {
    pub version: WORD,
    pub numTables: WORD,
    pub tables: [CMAP_EncodingRecord; 1],
}

#[repr(C)]
pub struct CMAP_SegmentedCoverage_group {
    pub startCharCode: DWORD,
    pub endCharCode: DWORD,
    pub startGlyphID: DWORD,
}

#[repr(C)]
pub struct CMAP_SegmentedCoverage {
    pub format: WORD,
    pub reserved: WORD,
    pub length: DWORD,
    pub language: DWORD,
    pub nGroups: DWORD,
    pub groups: [CMAP_SegmentedCoverage_group; 1],
}

pub const BaseGlyph: i32 = 1;
pub const LigatureGlyph: i32 = 2;
pub const MarkGlyph: i32 = 3;
pub const ComponentGlyph: i32 = 4;

#[repr(C)]
pub struct GDEF_Header {
    pub Version: DWORD,
    pub GlyphClassDef: WORD,
    pub AttachList: WORD,
    pub LigCaretList: WORD,
    pub MarkAttachClassDef: WORD,
}

#[repr(C)]
pub struct OT_ClassDefFormat1 {
    pub ClassFormat: WORD,
    pub StartGlyph: WORD,
    pub GlyphCount: WORD,
    pub ClassValueArray: [WORD; 1],
}

#[repr(C)]
pub struct OT_ClassRangeRecord {
    pub Start: WORD,
    pub End: WORD,
    pub Class: WORD,
}

#[repr(C)]
pub struct OT_ClassDefFormat2 {
    pub ClassFormat: WORD,
    pub ClassRangeCount: WORD,
    pub ClassRangeRecord: [OT_ClassRangeRecord; 1],
}

#[repr(C)]
pub struct GSUB_Header {
    pub version: DWORD,
    pub ScriptList: WORD,
    pub FeatureList: WORD,
    pub LookupList: WORD,
}

#[repr(C)]
pub struct OT_ScriptRecord {
    pub ScriptTag: [CHAR; 4],
    pub Script: WORD,
}

#[repr(C)]
pub struct OT_ScriptList {
    pub ScriptCount: WORD,
    pub ScriptRecord: [OT_ScriptRecord; 1],
}

#[repr(C)]
pub struct OT_LangSysRecord {
    pub LangSysTag: [CHAR; 4],
    pub LangSys: WORD,
}

#[repr(C)]
pub struct OT_Script {
    pub DefaultLangSys: WORD,
    pub LangSysCount: WORD,
    pub LangSysRecord: [OT_LangSysRecord; 1],
}

#[repr(C)]
pub struct OT_LangSys {
    pub LookupOrder: WORD,
    pub ReqFeatureIndex: WORD,
    pub FeatureCount: WORD,
    pub FeatureIndex: [WORD; 1],
}

#[repr(C)]
pub struct OT_FeatureRecord {
    pub FeatureTag: [CHAR; 4],
    pub Feature: WORD,
}

#[repr(C)]
pub struct OT_FeatureList {
    pub FeatureCount: WORD,
    pub FeatureRecord: [OT_FeatureRecord; 1],
}

#[repr(C)]
pub struct OT_Feature {
    pub FeatureParams: WORD,
    pub LookupCount: WORD,
    pub LookupListIndex: [WORD; 1],
}

#[repr(C)]
pub struct OT_LookupList {
    pub LookupCount: WORD,
    pub Lookup: [WORD; 1],
}

#[repr(C)]
pub struct OT_LookupTable {
    pub LookupType: WORD,
    pub LookupFlag: WORD,
    pub SubTableCount: WORD,
    pub SubTable: [WORD; 1],
}

#[repr(C)]
pub struct OT_CoverageFormat1 {
    pub CoverageFormat: WORD,
    pub GlyphCount: WORD,
    pub GlyphArray: [WORD; 1],
}

#[repr(C)]
pub struct OT_RangeRecord {
    pub Start: WORD,
    pub End: WORD,
    pub StartCoverageIndex: WORD,
}

#[repr(C)]
pub struct OT_CoverageFormat2 {
    pub CoverageFormat: WORD,
    pub RangeCount: WORD,
    pub RangeRecord: [OT_RangeRecord; 1],
}

#[repr(C)]
pub struct GSUB_SingleSubstFormat1 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub DeltaGlyphID: WORD,
}

#[repr(C)]
pub struct GSUB_SingleSubstFormat2 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub GlyphCount: WORD,
    pub Substitute: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_MultipleSubstFormat1 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub SequenceCount: WORD,
    pub Sequence: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_Sequence {
    pub GlyphCount: WORD,
    pub Substitute: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_LigatureSubstFormat1 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub LigSetCount: WORD,
    pub LigatureSet: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_LigatureSet {
    pub LigatureCount: WORD,
    pub Ligature: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_Ligature {
    pub LigGlyph: WORD,
    pub CompCount: WORD,
    pub Component: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubstLookupRecord {
    pub SequenceIndex: WORD,
    pub LookupListIndex: WORD,
}

#[repr(C)]
pub struct GSUB_ContextSubstFormat1 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub SubRuleSetCount: WORD,
    pub SubRuleSet: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubRuleSet {
    pub SubRuleCount: WORD,
    pub SubRule: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubRule_1 {
    pub GlyphCount: WORD,
    pub SubstCount: WORD,
    pub Input: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubRule_2 {
    pub SubstLookupRecord: [GSUB_SubstLookupRecord; 1],
}

#[repr(C)]
pub struct GSUB_ContextSubstFormat2 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub ClassDef: WORD,
    pub SubClassSetCnt: WORD,
    pub SubClassSet: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubClassSet {
    pub SubClassRuleCnt: WORD,
    pub SubClassRule: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubClassRule_1 {
    pub GlyphCount: WORD,
    pub SubstCount: WORD,
    pub Class: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_SubClassRule_2 {
    pub SubstLookupRecord: [GSUB_SubstLookupRecord; 1],
}

#[repr(C)]
pub struct GSUB_ChainContextSubstFormat1 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub ChainSubRuleSetCount: WORD,
    pub ChainSubRuleSet: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainContextSubstFormat2 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub BacktrackClassDef: WORD,
    pub InputClassDef: WORD,
    pub LookaheadClassDef: WORD,
    pub ChainSubClassSetCnt: WORD,
    pub ChainSubClassSet: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainSubClassSet {
    pub ChainSubClassRuleCnt: WORD,
    pub ChainSubClassRule: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainSubClassRule_1 {
    pub BacktrackGlyphCount: WORD,
    pub Backtrack: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainSubClassRule_2 {
    pub InputGlyphCount: WORD,
    pub Input: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainSubClassRule_3 {
    pub LookaheadGlyphCount: WORD,
    pub LookAhead: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainSubClassRule_4 {
    pub SubstCount: WORD,
    pub SubstLookupRecord: [GSUB_SubstLookupRecord; 1],
}

#[repr(C)]
pub struct GSUB_ChainContextSubstFormat3_1 {
    pub SubstFormat: WORD,
    pub BacktrackGlyphCount: WORD,
    pub Coverage: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainContextSubstFormat3_2 {
    pub InputGlyphCount: WORD,
    pub Coverage: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainContextSubstFormat3_3 {
    pub LookaheadGlyphCount: WORD,
    pub Coverage: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ChainContextSubstFormat3_4 {
    pub SubstCount: WORD,
    pub SubstLookupRecord: [GSUB_SubstLookupRecord; 1],
}

#[repr(C)]
pub struct GSUB_AlternateSubstFormat1 {
    pub SubstFormat: WORD,
    pub Coverage: WORD,
    pub AlternateSetCount: WORD,
    pub AlternateSet: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_AlternateSet {
    pub GlyphCount: WORD,
    pub Alternate: [WORD; 1],
}

#[repr(C)]
pub struct GSUB_ExtensionPosFormat1 {
    pub SubstFormat: WORD,
    pub ExtensionLookupType: WORD,
    pub ExtensionOffset: DWORD,
}

#[repr(C)]
pub struct GPOS_Header {
    pub version: DWORD,
    pub ScriptList: WORD,
    pub FeatureList: WORD,
    pub LookupList: WORD,
}

#[repr(C)]
pub struct OT_DeviceTable {
    pub StartSize: WORD,
    pub EndSize: WORD,
    pub DeltaFormat: WORD,
    pub DeltaValue: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_AnchorFormat1 {
    pub AnchorFormat: WORD,
    pub XCoordinate: WORD,
    pub YCoordinate: WORD,
}

#[repr(C)]
pub struct GPOS_AnchorFormat2 {
    pub AnchorFormat: WORD,
    pub XCoordinate: WORD,
    pub YCoordinate: WORD,
    pub AnchorPoint: WORD,
}

#[repr(C)]
pub struct GPOS_AnchorFormat3 {
    pub AnchorFormat: WORD,
    pub XCoordinate: WORD,
    pub YCoordinate: WORD,
    pub XDeviceTable: WORD,
    pub YDeviceTable: WORD,
}

#[repr(C)]
pub struct GPOS_ValueRecord {
    pub XPlacement: WORD,
    pub YPlacement: WORD,
    pub XAdvance: WORD,
    pub YAdvance: WORD,
    pub XPlaDevice: WORD,
    pub YPlaDevice: WORD,
    pub XAdvDevice: WORD,
    pub YAdvDevice: WORD,
}

#[repr(C)]
pub struct GPOS_SinglePosFormat1 {
    pub PosFormat: WORD,
    pub Coverage: WORD,
    pub ValueFormat: WORD,
    pub Value: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_SinglePosFormat2 {
    pub PosFormat: WORD,
    pub Coverage: WORD,
    pub ValueFormat: WORD,
    pub ValueCount: WORD,
    pub Value: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PairPosFormat1 {
    pub PosFormat: WORD,
    pub Coverage: WORD,
    pub ValueFormat1: WORD,
    pub ValueFormat2: WORD,
    pub PairSetCount: WORD,
    pub PairSetOffset: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PairPosFormat2 {
    pub PosFormat: WORD,
    pub Coverage: WORD,
    pub ValueFormat1: WORD,
    pub ValueFormat2: WORD,
    pub ClassDef1: WORD,
    pub ClassDef2: WORD,
    pub Class1Count: WORD,
    pub Class2Count: WORD,
    pub Class1Record: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PairValueRecord {
    pub SecondGlyph: WORD,
    pub Value1: [WORD; 1],
    pub Value2: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PairSet {
    pub PairValueCount: WORD,
    pub PairValueRecord: [GPOS_PairValueRecord; 1],
}

#[repr(C)]
pub struct GPOS_EntryExitRecord {
    pub EntryAnchor: WORD,
    pub ExitAnchor: WORD,
}

#[repr(C)]
pub struct GPOS_CursivePosFormat1 {
    pub PosFormat: WORD,
    pub Coverage: WORD,
    pub EntryExitCount: WORD,
    pub EntryExitRecord: [GPOS_EntryExitRecord; 1],
}

#[repr(C)]
pub struct GPOS_MarkBasePosFormat1 {
    pub PosFormat: WORD,
    pub MarkCoverage: WORD,
    pub BaseCoverage: WORD,
    pub ClassCount: WORD,
    pub MarkArray: WORD,
    pub BaseArray: WORD,
}

#[repr(C)]
pub struct GPOS_BaseRecord {
    pub BaseAnchor: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_BaseArray {
    pub BaseCount: WORD,
    pub BaseRecord: [GPOS_BaseRecord; 1],
}

#[repr(C)]
pub struct GPOS_MarkRecord {
    pub Class: WORD,
    pub MarkAnchor: WORD,
}

#[repr(C)]
pub struct GPOS_MarkArray {
    pub MarkCount: WORD,
    pub MarkRecord: [GPOS_MarkRecord; 1],
}

#[repr(C)]
pub struct GPOS_MarkLigPosFormat1 {
    pub PosFormat: WORD,
    pub MarkCoverage: WORD,
    pub LigatureCoverage: WORD,
    pub ClassCount: WORD,
    pub MarkArray: WORD,
    pub LigatureArray: WORD,
}

#[repr(C)]
pub struct GPOS_LigatureArray {
    pub LigatureCount: WORD,
    pub LigatureAttach: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_ComponentRecord {
    pub LigatureAnchor: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_LigatureAttach {
    pub ComponentCount: WORD,
    pub ComponentRecord: [GPOS_ComponentRecord; 1],
}

#[repr(C)]
pub struct GPOS_MarkMarkPosFormat1 {
    pub PosFormat: WORD,
    pub Mark1Coverage: WORD,
    pub Mark2Coverage: WORD,
    pub ClassCount: WORD,
    pub Mark1Array: WORD,
    pub Mark2Array: WORD,
}

#[repr(C)]
pub struct GPOS_Mark2Record {
    pub Mark2Anchor: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_Mark2Array {
    pub Mark2Count: WORD,
    pub Mark2Record: [GPOS_Mark2Record; 1],
}

#[repr(C)]
pub struct GPOS_PosLookupRecord {
    pub SequenceIndex: WORD,
    pub LookupListIndex: WORD,
}

#[repr(C)]
pub struct GPOS_ContextPosFormat2 {
    pub PosFormat: WORD,
    pub Coverage: WORD,
    pub ClassDef: WORD,
    pub PosClassSetCnt: WORD,
    pub PosClassSet: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PosClassSet {
    pub PosClassRuleCnt: WORD,
    pub PosClassRule: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PosClassRule_1 {
    pub GlyphCount: WORD,
    pub PosCount: WORD,
    pub Class: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_PosClassRule_2 {
    pub PosLookupRecord: [GPOS_PosLookupRecord; 1],
}

#[repr(C)]
pub struct GPOS_ChainContextPosFormat3_1 {
    pub PosFormat: WORD,
    pub BacktrackGlyphCount: WORD,
    pub Coverage: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_ChainContextPosFormat3_2 {
    pub InputGlyphCount: WORD,
    pub Coverage: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_ChainContextPosFormat3_3 {
    pub LookaheadGlyphCount: WORD,
    pub Coverage: [WORD; 1],
}

#[repr(C)]
pub struct GPOS_ChainContextPosFormat3_4 {
    pub PosCount: WORD,
    pub PosLookupRecord: [GPOS_PosLookupRecord; 1],
}

#[repr(C)]
pub struct GPOS_ExtensionPosFormat1 {
    pub PosFormat: WORD,
    pub ExtensionLookupType: WORD,
    pub ExtensionOffset: DWORD,
}

unsafe extern "C" fn load_CMAP_format12_table(
    mut hdc: HDC,
    mut psc: *mut ScriptCache,
) -> *mut ::core::ffi::c_void {
    let mut CMAP_Table: *mut CMAP_Header = core::ptr::null_mut();
    let mut length: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;

    if (*psc).CMAP_Table.is_null() {
        length = NtGdiGetFontData!(
            hdc,
            CMAP_TAG,
            0,
            core::ptr::null_mut(),
            0,
        ) as ::core::ffi::c_int;
        if (length as ::core::ffi::c_uint) != GDI_ERROR {
            (*psc).CMAP_Table = malloc(length as size_t);
            NtGdiGetFontData!(
                hdc,
                CMAP_TAG,
                0,
                (*psc).CMAP_Table as PVOID,
                length as DWORD,
            );
            WINE_TRACE!("Loaded cmap table of %i bytes\n", length);
        } else {
            return core::ptr::null_mut();
        }
    }

    CMAP_Table = (*psc).CMAP_Table as *mut CMAP_Header;

    i = 0;
    while i < GET_BE_WORD!((*CMAP_Table).numTables) as ::core::ffi::c_int {
        if GET_BE_WORD!(
            (*(&raw mut (*CMAP_Table).tables as *mut CMAP_EncodingRecord).offset(i as isize))
                .platformID,
        ) as ::core::ffi::c_int
            == 3
            && GET_BE_WORD!(
                (*(&raw mut (*CMAP_Table).tables as *mut CMAP_EncodingRecord).offset(i as isize))
                    .encodingID,
            ) as ::core::ffi::c_int
                == 10
        {
            let mut format: *mut CMAP_SegmentedCoverage =
                (CMAP_Table as *mut BYTE).offset(GET_BE_DWORD!(
                    (*(&raw mut (*CMAP_Table).tables as *mut CMAP_EncodingRecord)
                        .offset(i as isize))
                    .offset,
                ) as isize) as *mut CMAP_SegmentedCoverage;
            if GET_BE_WORD!((*format).format) as ::core::ffi::c_int
                == 12
            {
                return format as *mut ::core::ffi::c_void;
            }
        }
        i += 1;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn compare_group(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let chr: *const DWORD = a as *const DWORD;
    let group: *const CMAP_SegmentedCoverage_group = b as *const CMAP_SegmentedCoverage_group;
    if *chr < GET_BE_DWORD!((*group).startCharCode) {
        return -1;
    }
    if *chr > GET_BE_DWORD!((*group).endCharCode) {
        return 1;
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_CMAP_GetGlyphIndex(hdc: HDC, psc: *mut ScriptCache, utf32c: DWORD, glyph_index: LPWORD, flags: DWORD) -> DWORD {
    /* BMP: use gdi32 for ease */
    if utf32c < 0x10000 {
        let mut ch: WCHAR = utf32c as WCHAR;
        return NtGdiGetGlyphIndicesW!(
            hdc,
            core::ptr::addr_of_mut!(ch) as LPCWSTR,
            1,
            glyph_index as LPWORD,
            flags,
        );
    }

    if (*psc).CMAP_format12_Table.is_null() {
        (*psc).CMAP_format12_Table = load_CMAP_format12_table(hdc, psc);
    }

    if (flags & GGI_MARK_NONEXISTING_GLYPHS) != 0 {
        *glyph_index = 0xffff as WORD;
    } else {
        *glyph_index = 0 as WORD;
    }

    if !(*psc).CMAP_format12_Table.is_null() {
        let mut format: *mut CMAP_SegmentedCoverage = core::ptr::null_mut();
        let mut group: *mut CMAP_SegmentedCoverage_group = core::ptr::null_mut();

        format = (*psc).CMAP_format12_Table as *mut CMAP_SegmentedCoverage;

        group = bsearch(
            core::ptr::addr_of!(utf32c) as *const core::ffi::c_void,
            core::ptr::addr_of!((*format).groups) as *const core::ffi::c_void,
            GET_BE_DWORD!((*format).nGroups) as usize,
            core::mem::size_of::<CMAP_SegmentedCoverage_group>() as usize,
            Some(
                compare_group
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *const core::ffi::c_void,
                    ) -> core::ffi::c_int,
            ),
        ) as *mut CMAP_SegmentedCoverage_group;

        if !group.is_null() {
            let offset: DWORD = utf32c.wrapping_sub(GET_BE_DWORD!((*group).startCharCode));
            *glyph_index = GET_BE_DWORD!((*group).startGlyphID).wrapping_add(offset) as WORD;
            return 0;
        }
    }
    0
}

unsafe extern "C" fn OT_get_glyph_class(table: *const core::ffi::c_void, glyph: WORD) -> WORD {
    let mut class: WORD = 0;
    let cf1: *const OT_ClassDefFormat1 = table as *const OT_ClassDefFormat1;

    if table.is_null() {
        return 0;
    }

    if GET_BE_WORD!((*cf1).ClassFormat) as i32 == 1 as i32 {
        if glyph as i32 >= GET_BE_WORD!((*cf1).StartGlyph) as i32 {
            let index: i32 = glyph as i32 - GET_BE_WORD!((*cf1).StartGlyph) as i32;
            if index < GET_BE_WORD!((*cf1).GlyphCount) as i32 {
                class = GET_BE_WORD!(
                    *(((*cf1).ClassValueArray).as_ptr() as *const WORD).offset(index as isize),
                );
            }
        }
    } else if GET_BE_WORD!((*cf1).ClassFormat) as i32 == 2 as i32 {
        let cf2: *const OT_ClassDefFormat2 = table as *const OT_ClassDefFormat2;
        let mut i: i32;
        let top: i32;
        top = GET_BE_WORD!((*cf2).ClassRangeCount) as i32;
        i = 0 as i32;
        while i < top {
            if glyph as i32
                >= GET_BE_WORD!(
                    (*(((*cf2).ClassRangeRecord).as_ptr() as *const OT_ClassRangeRecord)
                        .offset(i as isize))
                    .Start,
                ) as i32
                && glyph as i32
                    <= GET_BE_WORD!(
                        (*(((*cf2).ClassRangeRecord).as_ptr() as *const OT_ClassRangeRecord)
                            .offset(i as isize))
                        .End,
                    ) as i32
            {
                class = GET_BE_WORD!(
                    (*(((*cf2).ClassRangeRecord).as_ptr() as *const OT_ClassRangeRecord)
                        .offset(i as isize))
                    .Class,
                );
                break;
            }
            i += 1;
        }
    } else {
        ERR!(
            "Unknown Class Format %i\n",
            GET_BE_WORD!((*cf1).ClassFormat) as i32
        );
    }

    return class;
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_GDEF_UpdateGlyphProps(mut psc: *mut ScriptCache, mut pwGlyphs: *const WORD, cGlyphs: WORD, mut pwLogClust: *mut WORD, cChars: WORD, mut pGlyphProp: *mut SCRIPT_GLYPHPROP) {
    let mut i: ::core::ffi::c_int = 0;
    let mut glyph_class_table: *mut ::core::ffi::c_void = core::ptr::null_mut();

    if !(*psc).GDEF_Table.is_null() {
        let header: *const GDEF_Header = (*psc).GDEF_Table as *const GDEF_Header;
        let offset: WORD = GET_BE_WORD!((*header).GlyphClassDef) as WORD;
        if offset != 0 {
            glyph_class_table = ((*psc).GDEF_Table as *mut BYTE)
                .offset(offset as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_void;
        }
    }

    while i < cGlyphs as ::core::ffi::c_int {
        let mut class: WORD = 0;
        let mut char_count: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int;

        k = USP10_FindGlyphInLogClust(pwLogClust, cChars as ::core::ffi::c_int, i as WORD);
        if k >= 0 {
            while k < cChars as ::core::ffi::c_int
                && *pwLogClust.offset(k as isize) as ::core::ffi::c_int == i
            {
                char_count += 1;
                k += 1;
            }
        }

        class = OT_get_glyph_class(glyph_class_table, *pwGlyphs.offset(i as isize));

        match class as ::core::ffi::c_int {
            0 | 1 => {
                // case 0: case BaseGlyph (=1):
                let ref mut fresh27 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh27).set_fClusterStart(1 as WORD);
                let ref mut fresh28 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh28).set_fDiacritic(0 as WORD);
                let ref mut fresh29 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh29).set_fZeroWidth(0 as WORD);
            }
            2 => {
                // LigatureGlyph
                let ref mut fresh30 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh30).set_fClusterStart(1 as WORD);
                let ref mut fresh31 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh31).set_fDiacritic(0 as WORD);
                let ref mut fresh32 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh32).set_fZeroWidth(0 as WORD);
            }
            3 => {
                // MarkGlyph
                let ref mut fresh33 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh33).set_fClusterStart(0 as WORD);
                let ref mut fresh34 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh34).set_fDiacritic(1 as WORD);
                let ref mut fresh35 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh35).set_fZeroWidth(1 as WORD);
            }
            4 => {
                // ComponentGlyph
                let ref mut fresh36 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh36).set_fClusterStart(0 as WORD);
                let ref mut fresh37 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh37).set_fDiacritic(0 as WORD);
                let ref mut fresh38 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh38).set_fZeroWidth(0 as WORD);
            }
            _ => {
                ERR!("Unknown glyph class %i\n", class as ::core::ffi::c_int);
                let ref mut fresh39 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh39).set_fClusterStart(1 as WORD);
                let ref mut fresh40 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh40).set_fDiacritic(0 as WORD);
                let ref mut fresh41 = (*pGlyphProp.offset(i as isize)).sva;
                (*fresh41).set_fZeroWidth(0 as WORD);
            }
        }

        if char_count == 0 {
            let ref mut fresh42 = (*pGlyphProp.offset(i as isize)).sva;
            (*fresh42).set_fClusterStart(0 as WORD);
        }

        i += 1;
    }
}

unsafe extern "C" fn GSUB_is_glyph_covered(table: *const ::core::ffi::c_void, glyph: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    let mut cf1: *const OT_CoverageFormat1 = ::core::ptr::null::<OT_CoverageFormat1>();
    cf1 = table as *const OT_CoverageFormat1;

    if GET_BE_WORD!((*cf1).CoverageFormat) as ::core::ffi::c_int == (1) as ::core::ffi::c_int {
        let count: ::core::ffi::c_int = GET_BE_WORD!((*cf1).GlyphCount) as ::core::ffi::c_int;
        let mut i: ::core::ffi::c_int;

        i = (0) as ::core::ffi::c_int;
        while i < count {
            if glyph == GET_BE_WORD!(*(&raw const (*cf1).GlyphArray as *const WORD).offset(i as isize)) as ::core::ffi::c_uint {
                return i;
            }
            i += 1;
        }
        return -((1) as ::core::ffi::c_int);
    } else if GET_BE_WORD!((*cf1).CoverageFormat) as ::core::ffi::c_int == (2) as ::core::ffi::c_int {
        let cf2: *const OT_CoverageFormat2;
        let mut i: ::core::ffi::c_int;
        let count: ::core::ffi::c_int;
        cf2 = cf1 as *const OT_CoverageFormat2;

        count = GET_BE_WORD!((*cf2).RangeCount) as ::core::ffi::c_int;

        i = (0) as ::core::ffi::c_int;
        while i < count {
            if glyph < GET_BE_WORD!((*(&raw const (*cf2).RangeRecord as *const OT_RangeRecord).offset(i as isize)).Start) as ::core::ffi::c_uint {
                return -((1) as ::core::ffi::c_int);
            }
            if (glyph >= GET_BE_WORD!((*(&raw const (*cf2).RangeRecord as *const OT_RangeRecord).offset(i as isize)).Start) as ::core::ffi::c_uint)
                && (glyph <= GET_BE_WORD!((*(&raw const (*cf2).RangeRecord as *const OT_RangeRecord).offset(i as isize)).End) as ::core::ffi::c_uint)
            {
                return (GET_BE_WORD!((*(&raw const (*cf2).RangeRecord as *const OT_RangeRecord).offset(i as isize)).StartCoverageIndex) as ::core::ffi::c_uint)
                    .wrapping_add(glyph)
                    .wrapping_sub(GET_BE_WORD!((*(&raw const (*cf2).RangeRecord as *const OT_RangeRecord).offset(i as isize)).Start) as ::core::ffi::c_uint)
                    as ::core::ffi::c_int;
            }
            i += 1;
        }
        return -((1) as ::core::ffi::c_int);
    } else {
        ERR!("Unknown CoverageFormat %i\n", GET_BE_WORD!((*cf1).CoverageFormat) as ::core::ffi::c_int);
    }

    return -((1) as ::core::ffi::c_int);
}

unsafe extern "C" fn GSUB_get_subtable(
    look: *const OT_LookupTable,
    index: ::core::ffi::c_int,
) -> *const BYTE {
    let mut offset: ::core::ffi::c_int =
        GET_BE_WORD!(*(&raw const (*look).SubTable as *const WORD).offset(index as isize))
            as ::core::ffi::c_int;

    if GET_BE_WORD!((*look).LookupType) as ::core::ffi::c_int == GSUB_LOOKUP_EXTENSION {
        let ext: *const GSUB_ExtensionPosFormat1 =
            (look as *const BYTE).offset(offset as isize) as *const GSUB_ExtensionPosFormat1;
        if GET_BE_WORD!((*ext).SubstFormat) as ::core::ffi::c_int == 1 {
            offset = (offset as u32).wrapping_add(GET_BE_DWORD!((*ext).ExtensionOffset))
                as ::core::ffi::c_int;
        } else {
        }
    }
    return (look as *const BYTE).offset(offset as isize);
}

unsafe extern "C" fn GSUB_apply_SingleSubst(look: *const OT_LookupTable, glyphs: *mut WORD, glyph_index: INT, write_dir: INT, glyph_count: *mut INT) -> INT {
    let mut j: core::ffi::c_int;
    TRACE!("Single Substitution Subtable\n");
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as INT {
        let ssf1: *const GSUB_SingleSubstFormat1 = GSUB_get_subtable(look, j) as *const GSUB_SingleSubstFormat1;
        if GET_BE_WORD!((*ssf1).SubstFormat) as INT == 1 {
            let offset: INT = GET_BE_WORD!((*ssf1).Coverage) as INT;
            TRACE!("  subtype 1, delta %i\n", GET_BE_WORD!((*ssf1).DeltaGlyphID) as INT);
            if GSUB_is_glyph_covered((ssf1 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void, *glyphs.offset(glyph_index as isize) as core::ffi::c_uint) != -1 {
                TRACE!("  Glyph 0x%x ->", *glyphs.offset(glyph_index as isize) as INT);
                *glyphs.offset(glyph_index as isize) = (*glyphs.offset(glyph_index as isize) as INT + GET_BE_WORD!((*ssf1).DeltaGlyphID) as INT) as WORD;
                TRACE!(" 0x%x\n", *glyphs.offset(glyph_index as isize) as INT);
                return glyph_index + write_dir;
            }
        } else {
            let ssf2: *const GSUB_SingleSubstFormat2;
            let index: INT;
            let offset: INT;

            ssf2 = ssf1 as *const GSUB_SingleSubstFormat2;
            offset = GET_BE_WORD!((*ssf1).Coverage) as INT;
            TRACE!("  subtype 2,  glyph count %i\n", GET_BE_WORD!((*ssf2).GlyphCount) as INT);
            index = GSUB_is_glyph_covered((ssf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void, *glyphs.offset(glyph_index as isize) as core::ffi::c_uint) as INT;
            TRACE!("  Coverage index %i\n", index);
            if index != -1 {
                if *glyphs.offset(glyph_index as isize) as INT
                    == GET_BE_WORD!(*(core::ptr::addr_of!((*ssf2).Substitute) as *const WORD).offset(index as isize)) as INT
                {
                    return GSUB_E_NOGLYPH;
                }
                TRACE!("    Glyph is 0x%x ->", *glyphs.offset(glyph_index as isize) as INT);
                *glyphs.offset(glyph_index as isize) = GET_BE_WORD!(*(core::ptr::addr_of!((*ssf2).Substitute) as *const WORD).offset(index as isize)) as WORD;
                TRACE!("0x%x\n", *glyphs.offset(glyph_index as isize) as INT);
                return glyph_index + write_dir;
            }
        }
        j += 1;
    }
    return GSUB_E_NOGLYPH;
}

unsafe extern "C" fn GSUB_apply_MultipleSubst(look: *const OT_LookupTable, glyphs: *mut WORD, glyph_index: INT, write_dir: INT, glyph_count: *mut INT) -> INT {
    let mut j: INT;
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as INT {
        let mut offset: INT;
        let mut index: INT;
        let mut msf1: *const GSUB_MultipleSubstFormat1;
        msf1 = GSUB_get_subtable(look, j) as *const GSUB_MultipleSubstFormat1;

        offset = GET_BE_WORD!((*msf1).Coverage) as INT;
        index = GSUB_is_glyph_covered(
            (msf1 as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
            *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
        );
        if index != -1 {
            let mut seq: *const GSUB_Sequence;
            let mut sub_count: INT;
            let mut j: INT;
            offset = GET_BE_WORD!(*(&raw const (*msf1).Sequence as *const WORD).offset(index as isize)) as INT;
            seq = (msf1 as *const BYTE).offset(offset as isize) as *const GSUB_Sequence;
            sub_count = GET_BE_WORD!((*seq).GlyphCount) as INT;

            j = *glyph_count + (sub_count - 1);
            while j > glyph_index {
                *glyphs.offset(j as isize) =
                    *glyphs.offset((j - (sub_count - 1)) as isize);
                j -= 1;
            }

            j = 0;
            while j < sub_count {
                if write_dir < 0 {
                    *glyphs.offset((glyph_index + (sub_count - 1) - j) as isize) =
                        GET_BE_WORD!(*(&raw const (*seq).Substitute as *const WORD).offset(j as isize));
                } else {
                    *glyphs.offset((glyph_index + j) as isize) =
                        GET_BE_WORD!(*(&raw const (*seq).Substitute as *const WORD).offset(j as isize));
                }
                j += 1;
            }

            *glyph_count = *glyph_count + (sub_count - 1);

            if TRACE_ON!(__wine_dbch_uniscribe) != 0 {
                j = 0;
                while j < sub_count {
                    TRACE!(" 0x%x", *glyphs.offset((glyph_index + j) as isize) as ::core::ffi::c_int);
                    j += 1;
                }
            }

            if write_dir > 0 {
                return glyph_index + sub_count;
            } else {
                return glyph_index - 1;
            }
        }
        j += 1;
    }
    return GSUB_E_NOGLYPH;
}

unsafe extern "C" fn GSUB_apply_AlternateSubst(look: *const OT_LookupTable, glyphs: *mut WORD, glyph_index: INT, write_dir: INT, glyph_count: *mut INT) -> INT {
    let mut j: ::core::ffi::c_int;
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        let mut offset: ::core::ffi::c_int;
        let mut asf1: *const GSUB_AlternateSubstFormat1;
        let mut index: INT;
        asf1 = GSUB_get_subtable(look, j) as *const GSUB_AlternateSubstFormat1;
        offset = GET_BE_WORD!((*asf1).Coverage) as ::core::ffi::c_int;
        index = GSUB_is_glyph_covered(
            (asf1 as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
            *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
        ) as INT;
        if index != -1 {
            let mut as_0: *const GSUB_AlternateSet;
            offset = GET_BE_WORD!(*(&raw const (*asf1).AlternateSet as *const WORD).offset(index as isize)) as ::core::ffi::c_int;
            as_0 = (asf1 as *const BYTE).offset(offset as isize) as *const GSUB_AlternateSet;
            if *glyphs.offset(glyph_index as isize) as ::core::ffi::c_int
                == GET_BE_WORD!(*(&raw const (*as_0).Alternate as *const WORD).offset(0 as isize)) as ::core::ffi::c_int
            {
                return GSUB_E_NOGLYPH;
            }
            *glyphs.offset(glyph_index as isize) = GET_BE_WORD!(*(&raw const (*as_0).Alternate as *const WORD).offset(0 as isize)) as WORD;
            return glyph_index + write_dir;
        }
        j += 1;
    }
    return GSUB_E_NOGLYPH;
}

unsafe extern "C" fn GSUB_apply_LigatureSubst(
    look: *const OT_LookupTable,
    glyphs: *mut WORD,
    glyph_index: INT,
    write_dir: INT,
    glyph_count: *mut INT,
) -> INT {
    let mut j: INT;
    TRACE!("Ligature Substitution Subtable\n");
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as INT {
        let mut lsf1: *const GSUB_LigatureSubstFormat1;
        let mut offset: INT;
        let mut index: INT;

        lsf1 = GSUB_get_subtable(look, j) as *const GSUB_LigatureSubstFormat1;
        offset = GET_BE_WORD!((*lsf1).Coverage) as INT;
        index = GSUB_is_glyph_covered(
            (lsf1 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void,
            *glyphs.offset(glyph_index as isize) as u32,
        ) as INT;
        TRACE!("  Coverage index %i\n", index);

        if index != -1 {
            let mut ls: *const GSUB_LigatureSet;
            let mut k: INT;
            let mut count: INT;

            offset = GET_BE_WORD!(
                *(core::ptr::addr_of!((*lsf1).LigatureSet) as *const WORD).offset(index as isize),
            ) as INT;
            ls = (lsf1 as *const BYTE).offset(offset as isize) as *const GSUB_LigatureSet;
            count = GET_BE_WORD!((*ls).LigatureCount) as INT;
            TRACE!("  LigatureSet has %i members\n", count);

            k = 0;
            while k < count {
                let mut lig: *const GSUB_Ligature;
                let mut CompCount: INT;
                let mut l: INT;
                let mut CompIndex: INT;

                offset = GET_BE_WORD!(
                    *(core::ptr::addr_of!((*ls).Ligature) as *const WORD).offset(k as isize),
                ) as INT;
                lig = (ls as *const BYTE).offset(offset as isize) as *const GSUB_Ligature;
                CompCount = GET_BE_WORD!((*lig).CompCount) as INT - 1;
                CompIndex = glyph_index + write_dir;

                l = 0;
                while l < CompCount
                    && CompIndex >= 0
                    && CompIndex < *glyph_count
                {
                    let mut CompGlyph: INT;
                    CompGlyph = GET_BE_WORD!(
                        *(core::ptr::addr_of!((*lig).Component) as *const WORD).offset(l as isize),
                    ) as INT;
                    if CompGlyph != *glyphs.offset(CompIndex as isize) as INT {
                        break;
                    }
                    CompIndex += write_dir;
                    l += 1;
                }

                if l == CompCount {
                    let mut replaceIdx: INT = glyph_index;
                    if write_dir < 0 {
                        replaceIdx = glyph_index - CompCount;
                    }
                    TRACE!(
                        "    Glyph is 0x%x (+%i) ->\n",
                        *glyphs.offset(glyph_index as isize) as INT,
                        CompCount
                    );
                    *glyphs.offset(replaceIdx as isize) = GET_BE_WORD!((*lig).LigGlyph);
                    TRACE!("0x%x\n", *glyphs.offset(replaceIdx as isize) as INT);

                    if CompCount > 0 {
                        let mut j_0: u32 = (replaceIdx + 1) as u32;
                        memmove(
                            glyphs.offset(j_0 as isize) as *mut core::ffi::c_void,
                            glyphs.offset(j_0.wrapping_add(CompCount as u32) as isize)
                                as *const core::ffi::c_void,
                            ((*glyph_count as usize).wrapping_sub(j_0 as usize))
                                .wrapping_mul(core::mem::size_of::<WORD>()),
                        );
                        *glyph_count = *glyph_count - CompCount;
                    }
                    return replaceIdx + write_dir;
                }
                k += 1;
            }
        }
        j += 1;
    }
    return GSUB_E_NOGLYPH;
}

unsafe extern "C" fn GSUB_apply_ContextSubst(lookup: *const OT_LookupList, look: *const OT_LookupTable, glyphs: *mut WORD, glyph_index: INT, write_dir: INT, glyph_count: *mut INT) -> INT {
    let mut j: INT;
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as INT {
        'j_body: {
            let mut csf1: *const GSUB_ContextSubstFormat1;
            csf1 = GSUB_get_subtable(look, j) as *const GSUB_ContextSubstFormat1;
            if GET_BE_WORD!((*csf1).SubstFormat) as INT == 1 {
                let mut offset: INT;
                let mut index: INT;
                offset = GET_BE_WORD!((*csf1).Coverage) as INT;
                index = GSUB_is_glyph_covered((csf1 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void, *glyphs.offset(glyph_index as isize) as u32);
                if index != -1 {
                    let mut k: INT;
                    let mut count: INT;
                    let mut srs: *const GSUB_SubRuleSet;
                    offset = GET_BE_WORD!(*(core::ptr::addr_of!((*csf1).SubRuleSet) as *const WORD).offset(index as isize)) as INT;
                    srs = (csf1 as *const BYTE).offset(offset as isize) as *const GSUB_SubRuleSet;
                    count = GET_BE_WORD!((*srs).SubRuleCount) as INT;
                    k = 0;
                    while k < count {
                        'k_body: {
                            let mut sr: *const GSUB_SubRule_1;
                            let mut sr_2: *const GSUB_SubRule_2;
                            let mut g: u32;
                            let mut g_count: INT;
                            let mut l: INT;
                            let mut newIndex: INT = glyph_index;
                            offset = GET_BE_WORD!(*(core::ptr::addr_of!((*srs).SubRule) as *const WORD).offset(k as isize)) as INT;
                            sr = (srs as *const BYTE).offset(offset as isize) as *const GSUB_SubRule_1;
                            g_count = GET_BE_WORD!((*sr).GlyphCount) as INT;
                            g = (glyph_index + write_dir * (g_count - 1)) as u32;
                            if g >= *glyph_count as u32 {
                                break 'k_body;
                            }
                            l = 0;
                            while l < g_count - 1 {
                                if *glyphs.offset((glyph_index + (write_dir * (l + 1))) as isize) as INT
                                    != GET_BE_WORD!(*(core::ptr::addr_of!((*sr).Input) as *const WORD).offset(l as isize)) as INT
                                {
                                    break;
                                }
                                l += 1;
                            }
                            if l < g_count - 1 {
                                break 'k_body;
                            }
                            sr_2 = (core::ptr::addr_of!((*sr).Input) as *const WORD).offset((g_count - 1) as isize) as *const GSUB_SubRule_2;
                            l = 0;
                            while l < GET_BE_WORD!((*sr).SubstCount) as INT {
                                let lookup_index: u32 = GET_BE_WORD!((*(core::ptr::addr_of!((*sr_2).SubstLookupRecord) as *const GSUB_SubstLookupRecord).offset(l as isize)).LookupListIndex) as u32;
                                let sequence_index: u32 = GET_BE_WORD!((*(core::ptr::addr_of!((*sr_2).SubstLookupRecord) as *const GSUB_SubstLookupRecord).offset(l as isize)).SequenceIndex) as u32;
                                g = (glyph_index as u32).wrapping_add((write_dir as u32).wrapping_mul(sequence_index));
                                if g >= *glyph_count as u32 {
                                    WARN!("Invalid sequence index %u (glyph index %u, write dir %d).\n", sequence_index, glyph_index, write_dir);
                                } else {
                                    newIndex = GSUB_apply_lookup(lookup, lookup_index as INT, glyphs, g as INT, write_dir, glyph_count);
                                    if newIndex == GSUB_E_NOGLYPH {
                                        ERR!("   Chain failed to generate a glyph\n");
                                    }
                                }
                                l += 1;
                            }
                            return newIndex;
                        }
                        k += 1;
                    }
                }
            } else if GET_BE_WORD!((*csf1).SubstFormat) as INT == 2 {
                let mut csf2: *const GSUB_ContextSubstFormat2;
                let mut glyph_class_table: *const core::ffi::c_void;
                let mut offset: INT;
                let mut index: INT;
                csf2 = csf1 as *const GSUB_ContextSubstFormat2;
                offset = GET_BE_WORD!((*csf2).Coverage) as INT;
                index = GSUB_is_glyph_covered((csf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void, *glyphs.offset(glyph_index as isize) as u32);
                if index != -1 {
                    let mut k: INT;
                    let mut count: INT;
                    let mut class: INT;
                    let mut scs: *const GSUB_SubClassSet;
                    offset = GET_BE_WORD!((*csf2).ClassDef) as INT;
                    glyph_class_table = (csf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void;
                    class = OT_get_glyph_class(glyph_class_table, *glyphs.offset(glyph_index as isize)) as INT;
                    offset = GET_BE_WORD!(*(core::ptr::addr_of!((*csf2).SubClassSet) as *const WORD).offset(class as isize)) as INT;
                    if offset == 0 {
                        break 'j_body;
                    }
                    scs = (csf2 as *const BYTE).offset(offset as isize) as *const GSUB_SubClassSet;
                    count = GET_BE_WORD!((*scs).SubClassRuleCnt) as INT;
                    k = 0;
                    while k < count {
                        'k_body: {
                            let mut sr: *const GSUB_SubClassRule_1;
                            let mut sr_2: *const GSUB_SubClassRule_2;
                            let mut g: u32;
                            let mut g_count: INT;
                            let mut l: INT;
                            let mut newIndex: INT = glyph_index;
                            offset = GET_BE_WORD!(*(core::ptr::addr_of!((*scs).SubClassRule) as *const WORD).offset(k as isize)) as INT;
                            sr = (scs as *const BYTE).offset(offset as isize) as *const GSUB_SubClassRule_1;
                            g_count = GET_BE_WORD!((*sr).GlyphCount) as INT;
                            g = (glyph_index + write_dir * (g_count - 1)) as u32;
                            if g >= *glyph_count as u32 {
                                break 'k_body;
                            }
                            l = 0;
                            while l < g_count - 1 {
                                let g_class: INT = OT_get_glyph_class(glyph_class_table, *glyphs.offset((glyph_index + (write_dir * (l + 1))) as isize)) as INT;
                                if g_class != GET_BE_WORD!(*(core::ptr::addr_of!((*sr).Class) as *const WORD).offset(l as isize)) as INT {
                                    break;
                                }
                                l += 1;
                            }
                            if l < g_count - 1 {
                                break 'k_body;
                            }
                            sr_2 = (core::ptr::addr_of!((*sr).Class) as *const WORD).offset((g_count - 1) as isize) as *const GSUB_SubClassRule_2;
                            l = 0;
                            while l < GET_BE_WORD!((*sr).SubstCount) as INT {
                                let lookup_index: u32 = GET_BE_WORD!((*(core::ptr::addr_of!((*sr_2).SubstLookupRecord) as *const GSUB_SubstLookupRecord).offset(l as isize)).LookupListIndex) as u32;
                                let sequence_index: u32 = GET_BE_WORD!((*(core::ptr::addr_of!((*sr_2).SubstLookupRecord) as *const GSUB_SubstLookupRecord).offset(l as isize)).SequenceIndex) as u32;
                                g = (glyph_index as u32).wrapping_add((write_dir as u32).wrapping_mul(sequence_index));
                                if g >= *glyph_count as u32 {
                                    WARN!("Invalid sequence index %u (glyph index %u, write dir %d).\n", sequence_index, glyph_index, write_dir);
                                } else {
                                    newIndex = GSUB_apply_lookup(lookup, lookup_index as INT, glyphs, g as INT, write_dir, glyph_count);
                                    if newIndex == GSUB_E_NOGLYPH {
                                        ERR!("   Chain failed to generate a glyph\n");
                                    }
                                }
                                l += 1;
                            }
                            return newIndex;
                        }
                        k += 1;
                    }
                }
            } else {
                FIXME!("Unhandled Context Substitution Format %i\n", GET_BE_WORD!((*csf1).SubstFormat) as INT);
            }
        }
        j += 1;
    }
    return GSUB_E_NOGLYPH;
}

unsafe extern "C" fn GSUB_apply_ChainContextSubst(
    lookup: *const OT_LookupList,
    look: *const OT_LookupTable,
    glyphs: *mut WORD,
    glyph_index: INT,
    write_dir: INT,
    glyph_count: *mut INT,
) -> INT {
    let mut j: INT = 0;

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as INT {
        'jbody: {
            let mut ccsf1: *const GSUB_ChainContextSubstFormat1 = core::ptr::null();
            let mut offset: INT = 0;
            let dirLookahead: INT = write_dir;
            let dirBacktrack: INT = -1 * write_dir;

            ccsf1 = GSUB_get_subtable(look, j) as *const GSUB_ChainContextSubstFormat1;
            if GET_BE_WORD!((*ccsf1).SubstFormat) == 1 {
                static mut once: INT = 0;
                let fresh43 = once;
                once = once + 1;
                if fresh43 == 0 {
                    FIXME!("  TODO: subtype 1 (Simple context glyph substitution)\n");
                }
                break 'jbody;
            } else if GET_BE_WORD!((*ccsf1).SubstFormat) == 2 {
                let mut offset: WORD = 0;
                let mut count: WORD = 0;
                let mut backtrack_class_table: *const core::ffi::c_void = core::ptr::null();
                let mut input_class_table: *const core::ffi::c_void = core::ptr::null();
                let mut lookahead_class_table: *const core::ffi::c_void = core::ptr::null();
                let mut i: INT = 0;
                let mut class: WORD = 0;

                let ccsf2: *const GSUB_ChainContextSubstFormat2 =
                    ccsf1 as *const GSUB_ChainContextSubstFormat2;
                let mut csc: *const GSUB_ChainSubClassSet = core::ptr::null();

                offset = GET_BE_WORD!((*ccsf2).Coverage);

                if GSUB_is_glyph_covered(
                    (ccsf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void,
                    *glyphs.offset(glyph_index as isize) as u32,
                ) == -1
                {
                    break 'jbody;
                }
                offset = GET_BE_WORD!((*ccsf2).BacktrackClassDef);
                backtrack_class_table = (ccsf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void;
                offset = GET_BE_WORD!((*ccsf2).InputClassDef);
                input_class_table = (ccsf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void;
                offset = GET_BE_WORD!((*ccsf2).LookaheadClassDef);
                lookahead_class_table = (ccsf2 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void;
                count = GET_BE_WORD!((*ccsf2).ChainSubClassSetCnt);

                class = OT_get_glyph_class(input_class_table, *glyphs.offset(glyph_index as isize));
                offset = GET_BE_WORD!(*(&raw const (*ccsf2).ChainSubClassSet as *const WORD).offset(class as isize));

                if offset == 0 {
                    break 'jbody;
                }

                csc = (ccsf2 as *const BYTE).offset(offset as isize) as *const GSUB_ChainSubClassSet;
                count = GET_BE_WORD!((*csc).ChainSubClassRuleCnt);

                i = 0;
                while i < count as INT {
                    'ibody: {
                        let mut backtrack_count: WORD = 0;
                        let mut input_count: WORD = 0;
                        let mut lookahead_count: WORD = 0;
                        let mut substitute_count: WORD = 0;
                        let mut k: INT = 0;
                        let mut backtrack: *const GSUB_ChainSubClassRule_1 = core::ptr::null();
                        let mut input: *const GSUB_ChainSubClassRule_2 = core::ptr::null();
                        let mut lookahead: *const GSUB_ChainSubClassRule_3 = core::ptr::null();
                        let mut substitute: *const GSUB_ChainSubClassRule_4 = core::ptr::null();
                        let mut new_index: INT = GSUB_E_NOGLYPH;

                        offset = GET_BE_WORD!(*(&raw const (*csc).ChainSubClassRule as *const WORD).offset(i as isize));
                        backtrack = (csc as *const BYTE).offset(offset as isize) as *const GSUB_ChainSubClassRule_1;
                        backtrack_count = GET_BE_WORD!((*backtrack).BacktrackGlyphCount);
                        k = glyph_index + dirBacktrack * backtrack_count as INT;
                        if k < 0 || k >= *glyph_count {
                            break 'ibody;
                        }

                        input = (&raw const (*backtrack).Backtrack as *const WORD)
                            .offset(backtrack_count as isize) as *const GSUB_ChainSubClassRule_2;
                        input_count = (GET_BE_WORD!((*input).InputGlyphCount) as INT - 1) as WORD;
                        k = glyph_index + write_dir * input_count as INT;
                        if k < 0 || k >= *glyph_count {
                            break 'ibody;
                        }

                        lookahead = (&raw const (*input).Input as *const WORD)
                            .offset(input_count as isize) as *const GSUB_ChainSubClassRule_3;
                        lookahead_count = GET_BE_WORD!((*lookahead).LookaheadGlyphCount);
                        k = glyph_index + dirLookahead * (input_count as INT + lookahead_count as INT);
                        if k < 0 || k >= *glyph_count {
                            break 'ibody;
                        }

                        substitute = (&raw const (*lookahead).LookAhead as *const WORD)
                            .offset(lookahead_count as isize) as *const GSUB_ChainSubClassRule_4;

                        k = 0;
                        while k < backtrack_count as INT {
                            let target_class: WORD =
                                GET_BE_WORD!(*(&raw const (*backtrack).Backtrack as *const WORD).offset(k as isize));
                            let glyph_class: WORD = OT_get_glyph_class(
                                backtrack_class_table,
                                *glyphs.offset((glyph_index + dirBacktrack * (k + 1)) as isize),
                            );
                            if target_class as INT != glyph_class as INT {
                                break;
                            }
                            k += 1;
                        }
                        if k != backtrack_count as INT {
                            break 'ibody;
                        }

                        k = 0;
                        while k < input_count as INT {
                            let target_class: WORD =
                                GET_BE_WORD!(*(&raw const (*input).Input as *const WORD).offset(k as isize));
                            let glyph_class: WORD = OT_get_glyph_class(
                                input_class_table,
                                *glyphs.offset((glyph_index + write_dir * (k + 1)) as isize),
                            );
                            if target_class as INT != glyph_class as INT {
                                break;
                            }
                            k += 1;
                        }
                        if k != input_count as INT {
                            break 'ibody;
                        }

                        k = 0;
                        while k < lookahead_count as INT {
                            let target_class: WORD =
                                GET_BE_WORD!(*(&raw const (*lookahead).LookAhead as *const WORD).offset(k as isize));
                            let glyph_class: WORD = OT_get_glyph_class(
                                lookahead_class_table,
                                *glyphs.offset(
                                    (glyph_index + dirLookahead * (input_count as INT + k + 1))
                                        as isize,
                                ),
                            );
                            if target_class as INT != glyph_class as INT {
                                break;
                            }
                            k += 1;
                        }
                        if k != lookahead_count as INT {
                            break 'ibody;
                        }

                        substitute_count = GET_BE_WORD!((*substitute).SubstCount);
                        k = 0;
                        while k < substitute_count as INT {
                            'kbody: {
                                let lookup_index: u32 = GET_BE_WORD!(
                                    (*(&raw const (*substitute).SubstLookupRecord as *const GSUB_SubstLookupRecord)
                                        .offset(k as isize))
                                    .LookupListIndex,
                                ) as u32;
                                let sequence_index: u32 = GET_BE_WORD!(
                                    (*(&raw const (*substitute).SubstLookupRecord as *const GSUB_SubstLookupRecord)
                                        .offset(k as isize))
                                    .SequenceIndex,
                                ) as u32;
                                let g: u32 = (glyph_index as u32)
                                    .wrapping_add((write_dir as u32).wrapping_mul(sequence_index));

                                if g >= *glyph_count as u32 {
                                    WARN!(
                                        "Skipping invalid sequence index %u (glyph index %u, write dir %d).\n",
                                        sequence_index,
                                        glyph_index,
                                        write_dir
                                    );
                                    break 'kbody;
                                }

                                new_index = GSUB_apply_lookup(
                                    lookup,
                                    lookup_index as INT,
                                    glyphs,
                                    g as INT,
                                    write_dir,
                                    glyph_count,
                                );
                                if new_index == GSUB_E_NOGLYPH {
                                    ERR!("Chain failed to generate a glyph.\n");
                                }
                            }
                            k += 1;
                        }
                        return new_index;
                    }
                    i += 1;
                }
            } else if GET_BE_WORD!((*ccsf1).SubstFormat) == 3 {
                let mut backtrack_count: WORD = 0;
                let mut input_count: WORD = 0;
                let mut lookahead_count: WORD = 0;
                let mut substitution_count: WORD = 0;
                let mut k: INT = 0;
                let mut backtrack: *const GSUB_ChainContextSubstFormat3_1 = core::ptr::null();
                let mut input: *const GSUB_ChainContextSubstFormat3_2 = core::ptr::null();
                let mut lookahead: *const GSUB_ChainContextSubstFormat3_3 = core::ptr::null();
                let mut substitute: *const GSUB_ChainContextSubstFormat3_4 = core::ptr::null();
                let mut new_index: INT = GSUB_E_NOGLYPH;

                backtrack = ccsf1 as *const GSUB_ChainContextSubstFormat3_1;
                backtrack_count = GET_BE_WORD!((*backtrack).BacktrackGlyphCount);
                k = glyph_index + dirBacktrack * backtrack_count as INT;
                if k < 0 || k >= *glyph_count {
                    break 'jbody;
                }

                input = (&raw const (*backtrack).Coverage as *const WORD)
                    .offset(backtrack_count as isize) as *const GSUB_ChainContextSubstFormat3_2;
                input_count = GET_BE_WORD!((*input).InputGlyphCount);
                k = glyph_index + write_dir * (input_count as INT - 1);
                if k < 0 || k >= *glyph_count {
                    break 'jbody;
                }

                lookahead = (&raw const (*input).Coverage as *const WORD)
                    .offset(input_count as isize) as *const GSUB_ChainContextSubstFormat3_3;
                lookahead_count = GET_BE_WORD!((*lookahead).LookaheadGlyphCount);
                k = glyph_index
                    + dirLookahead * (input_count as INT + lookahead_count as INT - 1);
                if k < 0 || k >= *glyph_count {
                    break 'jbody;
                }

                substitute = (&raw const (*lookahead).Coverage as *const WORD)
                    .offset(lookahead_count as isize) as *const GSUB_ChainContextSubstFormat3_4;

                k = 0;
                while k < backtrack_count as INT {
                    offset = GET_BE_WORD!(*(&raw const (*backtrack).Coverage as *const WORD).offset(k as isize)) as INT;
                    if GSUB_is_glyph_covered(
                        (ccsf1 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void,
                        *glyphs.offset((glyph_index + dirBacktrack * (k + 1)) as isize) as u32,
                    ) == -1
                    {
                        break;
                    }
                    k += 1;
                }
                if k != backtrack_count as INT {
                    break 'jbody;
                }

                k = 0;
                while k < input_count as INT {
                    offset = GET_BE_WORD!(*(&raw const (*input).Coverage as *const WORD).offset(k as isize)) as INT;
                    if GSUB_is_glyph_covered(
                        (ccsf1 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void,
                        *glyphs.offset((glyph_index + write_dir * k) as isize) as u32,
                    ) == -1
                    {
                        break;
                    }
                    k += 1;
                }
                if k != input_count as INT {
                    break 'jbody;
                }

                k = 0;
                while k < lookahead_count as INT {
                    offset = GET_BE_WORD!(*(&raw const (*lookahead).Coverage as *const WORD).offset(k as isize)) as INT;
                    if GSUB_is_glyph_covered(
                        (ccsf1 as *const BYTE).offset(offset as isize) as *const core::ffi::c_void,
                        *glyphs.offset((glyph_index + dirLookahead * (input_count as INT + k)) as isize) as u32,
                    ) == -1
                    {
                        break;
                    }
                    k += 1;
                }
                if k != lookahead_count as INT {
                    break 'jbody;
                }

                substitution_count = GET_BE_WORD!((*substitute).SubstCount);
                k = 0;
                while k < substitution_count as INT {
                    'kbody: {
                        let lookup_index: u32 = GET_BE_WORD!(
                            (*(&raw const (*substitute).SubstLookupRecord as *const GSUB_SubstLookupRecord)
                                .offset(k as isize))
                            .LookupListIndex,
                        ) as u32;
                        let sequence_index: u32 = GET_BE_WORD!(
                            (*(&raw const (*substitute).SubstLookupRecord as *const GSUB_SubstLookupRecord)
                                .offset(k as isize))
                            .SequenceIndex,
                        ) as u32;
                        let g: u32 = (glyph_index as u32)
                            .wrapping_add((write_dir as u32).wrapping_mul(sequence_index));

                        if g >= *glyph_count as u32 {
                            WARN!(
                                "Skipping invalid sequence index %u (glyph index %u, write dir %d).\n",
                                sequence_index,
                                glyph_index,
                                write_dir
                            );
                            break 'kbody;
                        }

                        new_index = GSUB_apply_lookup(
                            lookup,
                            lookup_index as INT,
                            glyphs,
                            g as INT,
                            write_dir,
                            glyph_count,
                        );
                        if new_index == GSUB_E_NOGLYPH {
                            ERR!("Chain failed to generate a glyph.\n");
                        }
                    }
                    k += 1;
                }
                return new_index;
            }
        }
        j += 1;
    }
    return GSUB_E_NOGLYPH;
}

unsafe extern "C" fn GSUB_apply_lookup(lookup: *const OT_LookupList, lookup_index: INT, glyphs: *mut WORD, glyph_index: INT, write_dir: INT, glyph_count: *mut INT) -> INT {
    let mut offset: INT;
    let mut type_: INT;
    let mut look: *const OT_LookupTable;

    offset = GET_BE_WORD!(*(core::ptr::addr_of!((*lookup).Lookup) as *const WORD).offset(lookup_index as isize)) as INT;
    look = (lookup as *const BYTE).offset(offset as isize) as *const OT_LookupTable;
    type_ = GET_BE_WORD!((*look).LookupType) as INT;

    if type_ == GSUB_LOOKUP_EXTENSION {
        if GET_BE_WORD!((*look).SubTableCount) != 0 {
            let ext: *const GSUB_ExtensionPosFormat1 = (look as *const BYTE).offset(
                GET_BE_WORD!(*(core::ptr::addr_of!((*look).SubTable) as *const WORD).offset(0 as isize)) as INT as isize,
            ) as *const GSUB_ExtensionPosFormat1;
            if GET_BE_WORD!((*ext).SubstFormat) as INT == 1 {
                type_ = GET_BE_WORD!((*ext).ExtensionLookupType) as INT;
            } else {
                FIXME!("Unhandled Extension Substitution Format %i\n", GET_BE_WORD!((*ext).SubstFormat) as INT);
            }
        } else {
            WARN!("lookup type is Extension Substitution but no extension subtable exists\n");
        }
    }

    match type_ {
        GSUB_LOOKUP_SINGLE => {
            return GSUB_apply_SingleSubst(look, glyphs, glyph_index, write_dir, glyph_count);
        }
        GSUB_LOOKUP_MULTIPLE => {
            return GSUB_apply_MultipleSubst(look, glyphs, glyph_index, write_dir, glyph_count);
        }
        GSUB_LOOKUP_ALTERNATE => {
            return GSUB_apply_AlternateSubst(look, glyphs, glyph_index, write_dir, glyph_count);
        }
        GSUB_LOOKUP_LIGATURE => {
            return GSUB_apply_LigatureSubst(look, glyphs, glyph_index, write_dir, glyph_count);
        }
        GSUB_LOOKUP_CONTEXT => {
            return GSUB_apply_ContextSubst(lookup, look, glyphs, glyph_index, write_dir, glyph_count);
        }
        GSUB_LOOKUP_CONTEXT_CHAINED => {
            return GSUB_apply_ChainContextSubst(lookup, look, glyphs, glyph_index, write_dir, glyph_count);
        }
        GSUB_LOOKUP_EXTENSION => {
            FIXME!("Extension Substitution types not valid here\n");
        }
        _ => {
            FIXME!("Unhandled GSUB lookup type %#x.\n", type_ as u32);
        }
    }
    return GSUB_E_NOGLYPH;
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_apply_GSUB_lookup(table: *const ::core::ffi::c_void, lookup_index: ::core::ffi::c_uint, glyphs: *mut WORD, glyph_index: ::core::ffi::c_uint, write_dir: ::core::ffi::c_int, glyph_count: *mut ::core::ffi::c_int) -> ::core::ffi::c_int {
    let header: *const GSUB_Header = table as *const GSUB_Header;
    let lookup: *const OT_LookupList =
        (header as *const BYTE).offset(GET_BE_WORD!((*header).LookupList) as isize) as *const OT_LookupList;

    return GSUB_apply_lookup(
        lookup,
        lookup_index as INT,
        glyphs,
        glyph_index as INT,
        write_dir as INT,
        glyph_count as *mut INT,
    ) as core::ffi::c_int;
}

unsafe extern "C" fn GPOS_get_device_table_value(DeviceTable: *const OT_DeviceTable, ppem: WORD) -> INT {
    static mut mask: [WORD; 3] = [3, 0xf, 0xff];
    if !DeviceTable.is_null()
        && ((ppem as INT) >= (GET_BE_WORD!((*DeviceTable).StartSize) as INT))
        && ((ppem as INT) <= (GET_BE_WORD!((*DeviceTable).EndSize) as INT))
    {
        let mut format: WORD = GET_BE_WORD!((*DeviceTable).DeltaFormat);
        let mut index: INT = (ppem as INT) - (GET_BE_WORD!((*DeviceTable).StartSize) as INT);
        let mut value: INT;

        if ((format as INT) < 1) || ((format as INT) > 3)
        {
            WARN!("invalid delta format %#x\n", format as c_int);
            return 0;
        }

        index = index << (format as INT);
        value = (((*(core::ptr::addr_of!((*DeviceTable).DeltaValue) as *const WORD)
            .offset((index / (core::mem::size_of::<WORD>()) as i32) as isize)) as INT)
            << (index % (core::mem::size_of::<WORD>()) as i32))
            & (mask[((format as INT) - 1) as usize] as INT);

        if value > ((mask[((format as INT) - 1) as usize] as INT) / 2)
        {
            value = (-1)
                * (((mask[((format as INT) - 1) as usize] as INT) + 1) - value);
        }
        return value;
    }
    return 0;
}

unsafe extern "C" fn GPOS_get_anchor_values(table: *const core::ffi::c_void, pt: *mut POINT, ppem: WORD) {
    let anchor1: *const GPOS_AnchorFormat1 = table as *const GPOS_AnchorFormat1;
    match GET_BE_WORD!((*anchor1).AnchorFormat) {
        1 => {
            (*pt).x = GET_BE_WORD!((*anchor1).XCoordinate) as i16 as LONG;
            (*pt).y = GET_BE_WORD!((*anchor1).YCoordinate) as i16 as LONG;
        }
        2 => {
            let anchor2: *const GPOS_AnchorFormat2 = table as *const GPOS_AnchorFormat2;
            (*pt).x = GET_BE_WORD!((*anchor2).XCoordinate) as i16 as LONG;
            (*pt).y = GET_BE_WORD!((*anchor2).YCoordinate) as i16 as LONG;
        }
        3 => {
            let mut offset: i32;
            let anchor3: *const GPOS_AnchorFormat3 = table as *const GPOS_AnchorFormat3;
            (*pt).x = GET_BE_WORD!((*anchor3).XCoordinate) as i16 as LONG;
            (*pt).y = GET_BE_WORD!((*anchor3).YCoordinate) as i16 as LONG;
            offset = GET_BE_WORD!((*anchor3).XDeviceTable) as i32;
            if offset != 0 {
                let DeviceTableX: *const OT_DeviceTable;
                DeviceTableX = (anchor3 as *const BYTE).offset(offset as isize) as *const OT_DeviceTable;
                (*pt).x += GPOS_get_device_table_value(DeviceTableX, ppem) as LONG;
            }
            offset = GET_BE_WORD!((*anchor3).YDeviceTable) as i32;
            if offset != 0 {
                let DeviceTableY: *const OT_DeviceTable;
                DeviceTableY = (anchor3 as *const BYTE).offset(offset as isize) as *const OT_DeviceTable;
                (*pt).y += GPOS_get_device_table_value(DeviceTableY, ppem) as LONG;
            }
        }
        _ => {
            ERR!("Unknown Anchor Format %i\n", GET_BE_WORD!((*anchor1).AnchorFormat) as c_int);
            (*pt).x = 0;
            (*pt).y = 0;
        }
    }
}

unsafe extern "C" fn GPOS_convert_design_units_to_device(otm: *const OUTLINETEXTMETRICW, logfont: *const LOGFONTW, desX: i32, desY: i32, devX: *mut f64, devY: *mut f64) {
    let emHeight: i32 = (*otm).otmTextMetrics.tmAscent + (*otm).otmTextMetrics.tmDescent - (*otm).otmTextMetrics.tmInternalLeading;
    TRACE!("emHeight %i lfWidth %li\n", emHeight, (*logfont).lfWidth);
    *devX = (desX * emHeight) as f64 / (*otm).otmEMSquare as f64;
    *devY = (desY * emHeight) as f64 / (*otm).otmEMSquare as f64;
    if (*logfont).lfWidth != 0 {
        FIXME!("Font with lfWidth set not handled properly.\n");
    }
}

unsafe extern "C" fn GPOS_get_value_record(ValueFormat: WORD, data: *const WORD, record: *mut GPOS_ValueRecord) -> INT {
    let mut offset: INT = 0;
    if ((ValueFormat as INT) & 0x0001) != 0 {
        if !data.is_null() {
            (*record).XPlacement = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0002) != 0 {
        if !data.is_null() {
            (*record).YPlacement = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0004) != 0 {
        if !data.is_null() {
            (*record).XAdvance = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0008) != 0 {
        if !data.is_null() {
            (*record).YAdvance = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0010) != 0 {
        if !data.is_null() {
            (*record).XPlaDevice = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0020) != 0 {
        if !data.is_null() {
            (*record).YPlaDevice = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0040) != 0 {
        if !data.is_null() {
            (*record).XAdvDevice = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    if ((ValueFormat as INT) & 0x0080) != 0 {
        if !data.is_null() {
            (*record).YAdvDevice = GET_BE_WORD!(*data.offset(offset as isize));
        }
        offset += 1;
    }
    return offset;
}

unsafe extern "C" fn GPOS_get_value_record_offsets(
    head: *const BYTE,
    ValueRecord: *mut GPOS_ValueRecord,
    ValueFormat: WORD,
    ppem: ::core::ffi::c_uint,
    ptPlacement: *mut POINT,
    ptAdvance: *mut POINT,
) {
    if ValueFormat as ::core::ffi::c_int & 0x0001 != 0 {
        (*ptPlacement).x += (*ValueRecord).XPlacement as ::core::ffi::c_short as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0002 != 0 {
        (*ptPlacement).y += (*ValueRecord).YPlacement as ::core::ffi::c_short as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0004 != 0 {
        (*ptAdvance).x += (*ValueRecord).XAdvance as ::core::ffi::c_short as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0008 != 0 {
        (*ptAdvance).y += (*ValueRecord).YAdvance as ::core::ffi::c_short as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0010 != 0 {
        (*ptPlacement).x += GPOS_get_device_table_value(
            head.offset((*ValueRecord).XPlaDevice as ::core::ffi::c_int as isize)
                as *const OT_DeviceTable,
            ppem as WORD,
        ) as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0020 != 0 {
        (*ptPlacement).y += GPOS_get_device_table_value(
            head.offset((*ValueRecord).YPlaDevice as ::core::ffi::c_int as isize)
                as *const OT_DeviceTable,
            ppem as WORD,
        ) as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0040 != 0 {
        (*ptAdvance).x += GPOS_get_device_table_value(
            head.offset((*ValueRecord).XAdvDevice as ::core::ffi::c_int as isize)
                as *const OT_DeviceTable,
            ppem as WORD,
        ) as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0x0080 != 0 {
        (*ptAdvance).y += GPOS_get_device_table_value(
            head.offset((*ValueRecord).YAdvDevice as ::core::ffi::c_int as isize)
                as *const OT_DeviceTable,
            ppem as WORD,
        ) as LONG;
    }
    if ValueFormat as ::core::ffi::c_int & 0xFF00 != 0 {
        FIXME!(
            "Unhandled Value Format %x\n",
            ValueFormat as ::core::ffi::c_int & 0xFF00
        );
    }
}

unsafe extern "C" fn GPOS_get_subtable(look: *const OT_LookupTable, index: core::ffi::c_int) -> *const BYTE {
    let mut offset: core::ffi::c_int = GET_BE_WORD!(*(core::ptr::addr_of!((*look).SubTable) as *const WORD).offset(index as isize)) as core::ffi::c_int;
    if GET_BE_WORD!((*look).LookupType) as core::ffi::c_int == GPOS_LOOKUP_POSITION_EXTENSION {
        let ext: *const GPOS_ExtensionPosFormat1 = (look as *const BYTE).offset(offset as isize) as *const GPOS_ExtensionPosFormat1;
        if GET_BE_WORD!((*ext).PosFormat) as core::ffi::c_int == 1 {
            offset = (offset as u32).wrapping_add(GET_BE_DWORD!((*ext).ExtensionOffset)) as core::ffi::c_int;
        } else {
            FIXME!("Unhandled Extension Positioning Format %i\n", GET_BE_WORD!((*ext).PosFormat) as core::ffi::c_int);
        }
    }
    return (look as *const BYTE).offset(offset as isize);
}

unsafe extern "C" fn GPOS_apply_SingleAdjustment(look: *const OT_LookupTable, analysis: *const SCRIPT_ANALYSIS, glyphs: *const WORD, glyph_index: ::core::ffi::c_uint, glyph_count: ::core::ffi::c_uint, ppem: ::core::ffi::c_uint, adjust: *mut POINT, advance: *mut POINT) {
    let mut j: ::core::ffi::c_int;

    TRACE!("Single Adjustment Positioning Subtable\n");

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        let spf1: *const GPOS_SinglePosFormat1 = GPOS_get_subtable(look, j) as *const GPOS_SinglePosFormat1;
        let mut offset: WORD = 0;
        if GET_BE_WORD!((*spf1).PosFormat) == 1 {
            offset = GET_BE_WORD!((*spf1).Coverage);
            if GSUB_is_glyph_covered((spf1 as *const BYTE).offset(offset as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void, *glyphs.add(glyph_index as usize) as ::core::ffi::c_uint) != -1 {
                let mut ValueRecord: GPOS_ValueRecord = GPOS_ValueRecord {
                    XPlacement: 0 as WORD,
                    YPlacement: 0 as WORD,
                    XAdvance: 0 as WORD,
                    YAdvance: 0 as WORD,
                    XPlaDevice: 0 as WORD,
                    YPlaDevice: 0 as WORD,
                    XAdvDevice: 0 as WORD,
                    YAdvDevice: 0 as WORD,
                };
                let ValueFormat: WORD = GET_BE_WORD!((*spf1).ValueFormat);
                GPOS_get_value_record(ValueFormat, core::ptr::addr_of!((*spf1).Value) as *const WORD, core::ptr::addr_of_mut!(ValueRecord));
                GPOS_get_value_record_offsets(spf1 as *const BYTE, core::ptr::addr_of_mut!(ValueRecord), ValueFormat, ppem, adjust, advance);
                TRACE!("Glyph Adjusted by %i,%i\n", ValueRecord.XPlacement as ::core::ffi::c_int, ValueRecord.YPlacement as ::core::ffi::c_int);
            }
        }
        else if GET_BE_WORD!((*spf1).PosFormat) == 2 {
            let mut index: ::core::ffi::c_int;
            let spf2: *const GPOS_SinglePosFormat2;
            spf2 = spf1 as *const GPOS_SinglePosFormat2;
            offset = GET_BE_WORD!((*spf2).Coverage);
            index = GSUB_is_glyph_covered((spf2 as *const BYTE).offset(offset as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void, *glyphs.add(glyph_index as usize) as ::core::ffi::c_uint);
            if index != -1 {
                let size: ::core::ffi::c_int;
                let mut ValueRecord: GPOS_ValueRecord = GPOS_ValueRecord {
                    XPlacement: 0 as WORD,
                    YPlacement: 0 as WORD,
                    XAdvance: 0 as WORD,
                    YAdvance: 0 as WORD,
                    XPlaDevice: 0 as WORD,
                    YPlaDevice: 0 as WORD,
                    XAdvDevice: 0 as WORD,
                    YAdvDevice: 0 as WORD,
                };
                let ValueFormat: WORD = GET_BE_WORD!((*spf2).ValueFormat);
                size = GPOS_get_value_record(ValueFormat, core::ptr::addr_of!((*spf2).Value) as *const WORD, core::ptr::addr_of_mut!(ValueRecord)) as ::core::ffi::c_int;
                if index > 0 {
                    offset = (size * index) as WORD;
                    GPOS_get_value_record(ValueFormat, (core::ptr::addr_of!((*spf2).Value) as *const WORD).offset(offset as ::core::ffi::c_int as isize) as *const WORD, core::ptr::addr_of_mut!(ValueRecord));
                }
                GPOS_get_value_record_offsets(spf2 as *const BYTE, core::ptr::addr_of_mut!(ValueRecord), ValueFormat, ppem, adjust, advance);
                TRACE!("Glyph Adjusted by %i,%i\n", ValueRecord.XPlacement as ::core::ffi::c_int, ValueRecord.YPlacement as ::core::ffi::c_int);
            }
        }
        else {
            FIXME!("Single Adjustment Positioning: Format %i Unhandled\n", GET_BE_WORD!((*spf1).PosFormat) as ::core::ffi::c_int);
        }
        j += 1;
    }
}

unsafe extern "C" fn apply_pair_value(
    mut pos_table: *const ::core::ffi::c_void,
    mut val_fmt1: WORD,
    mut val_fmt2: WORD,
    mut pair: *const WORD,
    mut ppem: INT,
    mut adjust: *mut POINT,
    mut advance: *mut POINT,
) {
    let mut val_rec1: GPOS_ValueRecord = GPOS_ValueRecord {
        XPlacement: 0 as WORD,
        YPlacement: 0 as WORD,
        XAdvance: 0 as WORD,
        YAdvance: 0 as WORD,
        XPlaDevice: 0 as WORD,
        YPlaDevice: 0 as WORD,
        XAdvDevice: 0 as WORD,
        YAdvDevice: 0 as WORD,
    };
    let mut val_rec2: GPOS_ValueRecord = GPOS_ValueRecord {
        XPlacement: 0 as WORD,
        YPlacement: 0 as WORD,
        XAdvance: 0 as WORD,
        YAdvance: 0 as WORD,
        XPlaDevice: 0 as WORD,
        YPlaDevice: 0 as WORD,
        XAdvDevice: 0 as WORD,
        YAdvDevice: 0 as WORD,
    };
    let mut size: INT = 0;

    size = GPOS_get_value_record(val_fmt1, pair as *const WORD, &raw mut val_rec1);
    GPOS_get_value_record(val_fmt2, pair.offset(size as isize), &raw mut val_rec2);

    if val_fmt1 != 0 {
        GPOS_get_value_record_offsets(
            pos_table as *const BYTE,
            &raw mut val_rec1,
            val_fmt1,
            ppem as ::core::ffi::c_uint,
            adjust,
            advance,
        );
        WINE_TRACE!("Glyph 1 resulting cumulative offset is %s design units\n", wine_dbgstr_point(adjust.offset(0 as ::core::ffi::c_int as isize) as *mut POINT));
        WINE_TRACE!("Glyph 1 resulting cumulative advance is %s design units\n", wine_dbgstr_point(advance.offset(0 as ::core::ffi::c_int as isize) as *mut POINT));
    }
    if val_fmt2 != 0 {
        GPOS_get_value_record_offsets(
            pos_table as *const BYTE,
            &raw mut val_rec2,
            val_fmt2,
            ppem as ::core::ffi::c_uint,
            adjust.offset(1 as isize),
            advance.offset(1 as isize),
        );
        WINE_TRACE!("Glyph 2 resulting cumulative offset is %s design units\n", wine_dbgstr_point(adjust.offset(1 as ::core::ffi::c_int as isize) as *mut POINT));
        WINE_TRACE!("Glyph 2 resulting cumulative advance is %s design units\n", wine_dbgstr_point(advance.offset(1 as ::core::ffi::c_int as isize) as *mut POINT));
    }
}

unsafe extern "C" fn GPOS_apply_PairAdjustment(
    look: *const OT_LookupTable,
    analysis: *const SCRIPT_ANALYSIS,
    glyphs: *const WORD,
    glyph_index: ::core::ffi::c_uint,
    glyph_count: ::core::ffi::c_uint,
    ppem: ::core::ffi::c_uint,
    adjust: *mut POINT,
    advance: *mut POINT,
) -> ::core::ffi::c_int {
    let mut j: ::core::ffi::c_int = 0;
    let write_dir: ::core::ffi::c_int =
        if (*analysis).fRTL() as ::core::ffi::c_int != 0 && (*analysis).fLogicalOrder() == 0 {
            -1
        } else {
            1
        };

    if glyph_index.wrapping_add(write_dir as ::core::ffi::c_uint) >= glyph_count {
        return 1;
    }

    TRACE!("Pair Adjustment Positioning Subtable\n");

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        let ppf1: *const GPOS_PairPosFormat1 =
            GPOS_get_subtable(look, j) as *const GPOS_PairPosFormat1;
        let mut offset: WORD;
        if GET_BE_WORD!((*ppf1).PosFormat) as ::core::ffi::c_int == 1 {
            let mut index: ::core::ffi::c_int;
            let ValueFormat1: WORD = GET_BE_WORD!((*ppf1).ValueFormat1);
            let ValueFormat2: WORD = GET_BE_WORD!((*ppf1).ValueFormat2);
            let val_fmt1_size: INT = GPOS_get_value_record(
                ValueFormat1,
                ::core::ptr::null::<WORD>(),
                ::core::ptr::null_mut::<GPOS_ValueRecord>(),
            );
            let val_fmt2_size: INT = GPOS_get_value_record(
                ValueFormat2,
                ::core::ptr::null::<WORD>(),
                ::core::ptr::null_mut::<GPOS_ValueRecord>(),
            );
            offset = GET_BE_WORD!((*ppf1).Coverage);
            index = GSUB_is_glyph_covered(
                (ppf1 as *const BYTE).offset(offset as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
            );
            if index != -1
                && index < GET_BE_WORD!((*ppf1).PairSetCount) as ::core::ffi::c_int
            {
                let mut k: ::core::ffi::c_int;
                let mut pair_count: ::core::ffi::c_int;
                let mut ps: *const GPOS_PairSet;
                let mut pair_val_rec: *const GPOS_PairValueRecord;
                offset = GET_BE_WORD!(*(&raw const (*ppf1).PairSetOffset as *const WORD).offset(index as isize));
                ps = (ppf1 as *const BYTE).offset(offset as ::core::ffi::c_int as isize)
                    as *const GPOS_PairSet;
                pair_count = GET_BE_WORD!((*ps).PairValueCount) as ::core::ffi::c_int;
                pair_val_rec = &raw const (*ps).PairValueRecord as *const GPOS_PairValueRecord;
                k = 0;
                while k < pair_count {
                    let second_glyph: WORD = GET_BE_WORD!((*pair_val_rec).SecondGlyph);
                    if *glyphs.offset(glyph_index.wrapping_add(write_dir as ::core::ffi::c_uint) as isize)
                        == second_glyph
                    {
                        let mut next: ::core::ffi::c_int = 1;
                        TRACE!(
                            "Format 1: Found Pair %x,%x\n",
                            *glyphs.offset(glyph_index as isize) as ::core::ffi::c_int,
                            *glyphs.offset(glyph_index.wrapping_add(write_dir as ::core::ffi::c_uint) as isize)
                                as ::core::ffi::c_int
                        );
                        apply_pair_value(
                            ppf1 as *const ::core::ffi::c_void,
                            ValueFormat1,
                            ValueFormat2,
                            &raw const (*pair_val_rec).Value1 as *const WORD,
                            ppem as INT,
                            adjust,
                            advance,
                        );
                        if ValueFormat2 != 0 {
                            next += 1;
                        }
                        return next;
                    }
                    pair_val_rec = (&raw const (*pair_val_rec).Value1 as *const WORD)
                        .offset(val_fmt1_size as isize)
                        .offset(val_fmt2_size as isize)
                        as *const GPOS_PairValueRecord;
                    k += 1;
                }
            }
        } else if GET_BE_WORD!((*ppf1).PosFormat) as ::core::ffi::c_int == 2 {
            let ppf2: *const GPOS_PairPosFormat2 = ppf1 as *const GPOS_PairPosFormat2;
            let mut index_0: ::core::ffi::c_int;
            let ValueFormat1_0: WORD = GET_BE_WORD!((*ppf2).ValueFormat1);
            let ValueFormat2_0: WORD = GET_BE_WORD!((*ppf2).ValueFormat2);
            let val_fmt1_size_0: INT = GPOS_get_value_record(
                ValueFormat1_0,
                ::core::ptr::null::<WORD>(),
                ::core::ptr::null_mut::<GPOS_ValueRecord>(),
            );
            let val_fmt2_size_0: INT = GPOS_get_value_record(
                ValueFormat2_0,
                ::core::ptr::null::<WORD>(),
                ::core::ptr::null_mut::<GPOS_ValueRecord>(),
            );
            let class1_count: WORD = GET_BE_WORD!((*ppf2).Class1Count);
            let class2_count: WORD = GET_BE_WORD!((*ppf2).Class2Count);

            offset = GET_BE_WORD!((*ppf2).Coverage);
            index_0 = GSUB_is_glyph_covered(
                (ppf2 as *const BYTE).offset(offset as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
            );
            if index_0 != -1 {
                let mut class1: WORD = 0;
                let mut class2: WORD = 0;
                class1 = OT_get_glyph_class(
                    (ppf2 as *const BYTE).offset(GET_BE_WORD!((*ppf2).ClassDef1) as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    *glyphs.offset(glyph_index as isize),
                );
                class2 = OT_get_glyph_class(
                    (ppf2 as *const BYTE).offset(GET_BE_WORD!((*ppf2).ClassDef2) as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    *glyphs.offset(glyph_index.wrapping_add(write_dir as ::core::ffi::c_uint) as isize),
                );
                if (class1 as ::core::ffi::c_int) < class1_count as ::core::ffi::c_int
                    && (class2 as ::core::ffi::c_int) < class2_count as ::core::ffi::c_int
                {
                    let pair_val: *const WORD = (&raw const (*ppf2).Class1Record as *const WORD).offset(
                        ((class1 as INT * class2_count as INT + class2 as INT)
                            * (val_fmt1_size_0 + val_fmt2_size_0)) as isize,
                    );
                    let mut next_0: ::core::ffi::c_int = 1;
                    TRACE!(
                        "Format 2: Found Pair %x,%x\n",
                        *glyphs.offset(glyph_index as isize) as ::core::ffi::c_int,
                        *glyphs.offset(glyph_index.wrapping_add(write_dir as ::core::ffi::c_uint) as isize)
                            as ::core::ffi::c_int
                    );
                    apply_pair_value(
                        ppf2 as *const ::core::ffi::c_void,
                        ValueFormat1_0,
                        ValueFormat2_0,
                        pair_val,
                        ppem as INT,
                        adjust,
                        advance,
                    );
                    if ValueFormat2_0 != 0 {
                        next_0 += 1;
                    }
                    return next_0;
                }
            }
        } else {
            FIXME!(
                "Pair Adjustment Positioning: Format %i Unhandled\n",
                GET_BE_WORD!((*ppf1).PosFormat) as ::core::ffi::c_int
            );
        }
        j += 1;
    }
    return 1;
}

unsafe extern "C" fn GPOS_apply_CursiveAttachment(
    look: *const OT_LookupTable,
    analysis: *const SCRIPT_ANALYSIS,
    glyphs: *const WORD,
    glyph_index: core::ffi::c_uint,
    glyph_count: core::ffi::c_uint,
    ppem: core::ffi::c_uint,
    pt: *mut POINT,
) {
    let mut j: core::ffi::c_int;
    let write_dir: core::ffi::c_int = if (*analysis).fRTL() != 0 && (*analysis).fLogicalOrder() == 0 {
        -1
    } else {
        1
    };

    if glyph_index.wrapping_add(write_dir as core::ffi::c_uint) >= glyph_count {
        return;
    }

    TRACE!("Cursive Attachment Positioning Subtable\n");

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as core::ffi::c_int {
        let cpf1: *const GPOS_CursivePosFormat1 =
            GPOS_get_subtable(look, j) as *const GPOS_CursivePosFormat1;
        if GET_BE_WORD!((*cpf1).PosFormat) as core::ffi::c_int == 1 {
            let mut index_exit: core::ffi::c_int;
            let mut index_entry: core::ffi::c_int;
            let mut offset: WORD = GET_BE_WORD!((*cpf1).Coverage);
            index_exit = GSUB_is_glyph_covered(
                (cpf1 as *const BYTE).offset(offset as core::ffi::c_int as isize)
                    as *const core::ffi::c_void,
                *glyphs.offset(glyph_index as isize) as core::ffi::c_uint,
            );
            if index_exit != -1
                && GET_BE_WORD!((*core::ptr::addr_of!((*cpf1).EntryExitRecord[0]).add(index_exit as usize)).ExitAnchor)
                    as core::ffi::c_int
                    != 0
            {
                index_entry = GSUB_is_glyph_covered(
                    (cpf1 as *const BYTE).offset(offset as core::ffi::c_int as isize)
                        as *const core::ffi::c_void,
                    *glyphs.offset(glyph_index.wrapping_add(write_dir as core::ffi::c_uint) as isize)
                        as core::ffi::c_uint,
                );
                if index_entry != -1
                    && GET_BE_WORD!((*core::ptr::addr_of!((*cpf1).EntryExitRecord[0]).add(index_entry as usize)).EntryAnchor)
                        as core::ffi::c_int
                        != 0
                {
                    let mut exit_pt: POINT = POINT { x: 0, y: 0 };
                    let mut entry_pt: POINT = POINT { x: 0, y: 0 };
                    offset = GET_BE_WORD!((*core::ptr::addr_of!((*cpf1).EntryExitRecord[0]).add(index_exit as usize)).ExitAnchor);
                    GPOS_get_anchor_values(
                        (cpf1 as *const BYTE).offset(offset as core::ffi::c_int as isize)
                            as *const core::ffi::c_void,
                        core::ptr::addr_of_mut!(exit_pt),
                        ppem as WORD,
                    );
                    offset = GET_BE_WORD!((*core::ptr::addr_of!((*cpf1).EntryExitRecord[0]).add(index_entry as usize)).EntryAnchor);
                    GPOS_get_anchor_values(
                        (cpf1 as *const BYTE).offset(offset as core::ffi::c_int as isize)
                            as *const core::ffi::c_void,
                        core::ptr::addr_of_mut!(entry_pt),
                        ppem as WORD,
                    );
                    TRACE!(
                        "Found linkage %x[%s] %x[%s]\n",
                        *glyphs.offset(glyph_index as isize) as core::ffi::c_int,
                        wine_dbgstr_point(core::ptr::addr_of_mut!(exit_pt)),
                        *glyphs.offset(glyph_index.wrapping_add(write_dir as core::ffi::c_uint) as isize)
                            as core::ffi::c_int,
                        wine_dbgstr_point(core::ptr::addr_of_mut!(entry_pt)),
                    );
                    (*pt).x = entry_pt.x - exit_pt.x;
                    (*pt).y = entry_pt.y - exit_pt.y;
                    return;
                }
            }
        } else {
            FIXME!(
                "Cursive Attachment Positioning: Format %i Unhandled\n",
                GET_BE_WORD!((*cpf1).PosFormat) as core::ffi::c_int
            );
        }
        j += 1;
    }
    return;
}

unsafe extern "C" fn GPOS_apply_MarkToBase(script_cache: *const ScriptCache, look: *const OT_LookupTable, analysis: *const SCRIPT_ANALYSIS, glyphs: *const WORD, glyph_index: ::core::ffi::c_uint, glyph_count: ::core::ffi::c_uint, ppem: ::core::ffi::c_uint, pt: *mut POINT) -> ::core::ffi::c_int {
    let mut j: ::core::ffi::c_int;
    let write_dir: ::core::ffi::c_int = if (*analysis).fRTL() as ::core::ffi::c_int != 0 && (*analysis).fLogicalOrder() == 0 {
        -1
    } else {
        1
    };
    let mut glyph_class_table: *const ::core::ffi::c_void = core::ptr::null();
    let mut rc: ::core::ffi::c_int = -1;

    if !(*script_cache).GDEF_Table.is_null() {
        let header: *const GDEF_Header = (*script_cache).GDEF_Table as *const GDEF_Header;
        let offset: WORD = GET_BE_WORD!((*header).GlyphClassDef);
        if offset != 0 {
            glyph_class_table = ((*script_cache).GDEF_Table as *const BYTE).offset(offset as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void;
        }
    }

    TRACE!("MarkToBase Attachment Positioning Subtable\n");

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        let mbpf1: *const GPOS_MarkBasePosFormat1 = GPOS_get_subtable(look, j) as *const GPOS_MarkBasePosFormat1;
        if GET_BE_WORD!((*mbpf1).PosFormat) as ::core::ffi::c_int == 1 {
            let mut offset: ::core::ffi::c_int = GET_BE_WORD!((*mbpf1).MarkCoverage) as ::core::ffi::c_int;
            let mut mark_index: ::core::ffi::c_int;
            mark_index = GSUB_is_glyph_covered(
                (mbpf1 as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
            );
            if mark_index != -1 {
                let mut base_index: ::core::ffi::c_int;
                let mut base_glyph: ::core::ffi::c_int = glyph_index.wrapping_sub(write_dir as ::core::ffi::c_uint) as ::core::ffi::c_int;

                if !glyph_class_table.is_null() {
                    while OT_get_glyph_class(glyph_class_table, *glyphs.offset(base_glyph as isize)) as ::core::ffi::c_int == MarkGlyph as ::core::ffi::c_int
                        && base_glyph > 0
                        && (base_glyph as ::core::ffi::c_uint) < glyph_count
                    {
                        base_glyph -= write_dir;
                    }
                }

                offset = GET_BE_WORD!((*mbpf1).BaseCoverage) as ::core::ffi::c_int;
                base_index = GSUB_is_glyph_covered(
                    (mbpf1 as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                    *glyphs.offset(base_glyph as isize) as ::core::ffi::c_uint,
                );
                if base_index != -1 {
                    let mut ma: *const GPOS_MarkArray = core::ptr::null();
                    let mut mr: *const GPOS_MarkRecord = core::ptr::null();
                    let mut ba: *const GPOS_BaseArray = core::ptr::null();
                    let mut br: *const GPOS_BaseRecord = core::ptr::null();
                    let mut mark_class: ::core::ffi::c_int;
                    let class_count: ::core::ffi::c_int = GET_BE_WORD!((*mbpf1).ClassCount) as ::core::ffi::c_int;
                    let mut baserecord_size: ::core::ffi::c_int;
                    let mut base_pt: POINT = POINT { x: 0, y: 0 };
                    let mut mark_pt: POINT = POINT { x: 0, y: 0 };

                    TRACE!("Mark %x(%i) and base %x(%i)\n",
                        *glyphs.offset(glyph_index as isize) as ::core::ffi::c_int,
                        mark_index,
                        *glyphs.offset(base_glyph as isize) as ::core::ffi::c_int,
                        base_index,
                    );

                    offset = GET_BE_WORD!((*mbpf1).MarkArray) as ::core::ffi::c_int;
                    ma = (mbpf1 as *const BYTE).offset(offset as isize) as *const GPOS_MarkArray;
                    if mark_index > GET_BE_WORD!((*ma).MarkCount) as ::core::ffi::c_int {
                        ERR!("Mark index exceeded mark count\n");
                        return -1;
                    }
                    mr = (core::ptr::addr_of!((*ma).MarkRecord) as *const GPOS_MarkRecord).offset(mark_index as isize);
                    mark_class = GET_BE_WORD!((*mr).Class) as ::core::ffi::c_int;

                    TRACE!("Mark Class %i total classes %i\n", mark_class, class_count);

                    offset = GET_BE_WORD!((*mbpf1).BaseArray) as ::core::ffi::c_int;
                    ba = (mbpf1 as *const BYTE).offset(offset as isize) as *const GPOS_BaseArray;
                    baserecord_size = (class_count as usize).wrapping_mul(core::mem::size_of::<WORD>() as usize) as ::core::ffi::c_int;
                    br = (ba as *const BYTE)
                        .offset(core::mem::size_of::<WORD>() as usize as isize)
                        .offset((baserecord_size * base_index) as isize) as *const GPOS_BaseRecord;
                    offset = GET_BE_WORD!(*(core::ptr::addr_of!((*br).BaseAnchor) as *const WORD).offset(mark_class as isize)) as ::core::ffi::c_int;
                    GPOS_get_anchor_values(
                        (ba as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                        core::ptr::addr_of_mut!(base_pt),
                        ppem as WORD,
                    );
                    offset = GET_BE_WORD!((*mr).MarkAnchor) as ::core::ffi::c_int;
                    GPOS_get_anchor_values(
                        (ma as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                        core::ptr::addr_of_mut!(mark_pt),
                        ppem as WORD,
                    );

                    TRACE!("Offset on base is %s design units\n", wine_dbgstr_point(core::ptr::addr_of_mut!(base_pt)));
                    TRACE!("Offset on mark is %s design units\n", wine_dbgstr_point(core::ptr::addr_of_mut!(mark_pt)));

                    (*pt).x += base_pt.x - mark_pt.x;
                    (*pt).y += base_pt.y - mark_pt.y;

                    TRACE!("Resulting cumulative offset is %s design units\n", wine_dbgstr_point(pt));

                    rc = base_glyph;
                }
            }
        } else {
            FIXME!("Unhandled Mark To Base Format %i\n", GET_BE_WORD!((*mbpf1).PosFormat) as ::core::ffi::c_int);
        }
        j += 1;
    }
    return rc;
}

unsafe extern "C" fn GPOS_apply_MarkToLigature(look: *const OT_LookupTable, analysis: *const SCRIPT_ANALYSIS, glyphs: *const WORD, glyph_index: ::core::ffi::c_uint, glyph_count: ::core::ffi::c_uint, ppem: ::core::ffi::c_uint, pt: *mut POINT) {
    let mut j: ::core::ffi::c_int = 0;
    let write_dir: ::core::ffi::c_int = if (*analysis).fRTL() as ::core::ffi::c_int != 0 && (*analysis).fLogicalOrder() == 0 {
        -1
    } else {
        1
    };
    TRACE!("MarkToLigature Attachment Positioning Subtable\n");
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        let mlpf1: *const GPOS_MarkLigPosFormat1 = GPOS_get_subtable(look, j) as *const GPOS_MarkLigPosFormat1;
        if GET_BE_WORD!((*mlpf1).PosFormat) as ::core::ffi::c_int == 1 {
            let mut offset: ::core::ffi::c_int = GET_BE_WORD!((*mlpf1).MarkCoverage) as ::core::ffi::c_int;
            let mut mark_index: ::core::ffi::c_int = 0;
            mark_index = GSUB_is_glyph_covered(
                (mlpf1 as *const u8).offset(offset as isize) as *const ::core::ffi::c_void,
                *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
            );
            if mark_index != -1 {
                let mut ligature_index: ::core::ffi::c_int = 0;
                offset = GET_BE_WORD!((*mlpf1).LigatureCoverage) as ::core::ffi::c_int;
                ligature_index = GSUB_is_glyph_covered(
                    (mlpf1 as *const u8).offset(offset as isize) as *const ::core::ffi::c_void,
                    *glyphs.offset(glyph_index.wrapping_sub(write_dir as ::core::ffi::c_uint) as isize) as ::core::ffi::c_uint,
                );
                if ligature_index != -1 {
                    let mut ma: *const GPOS_MarkArray = core::ptr::null::<GPOS_MarkArray>();
                    let mut mr: *const GPOS_MarkRecord = core::ptr::null::<GPOS_MarkRecord>();
                    let mut la: *const GPOS_LigatureArray = core::ptr::null::<GPOS_LigatureArray>();
                    let mut lt: *const GPOS_LigatureAttach = core::ptr::null::<GPOS_LigatureAttach>();
                    let mut mark_class: ::core::ffi::c_int = 0;
                    let class_count: ::core::ffi::c_int = GET_BE_WORD!((*mlpf1).ClassCount) as ::core::ffi::c_int;
                    let mut component_count: ::core::ffi::c_int = 0;
                    let mut component_size: ::core::ffi::c_int = 0;
                    let mut i: ::core::ffi::c_int = 0;
                    let mut ligature_pt: POINT = POINT { x: 0, y: 0 };
                    let mut mark_pt: POINT = POINT { x: 0, y: 0 };
                    TRACE!(
                        "Mark %x(%i) and ligature %x(%i)\n",
                        *glyphs.offset(glyph_index as isize) as ::core::ffi::c_int,
                        mark_index,
                        *glyphs.offset(glyph_index.wrapping_sub(write_dir as ::core::ffi::c_uint) as isize) as ::core::ffi::c_int,
                        ligature_index,
                    );
                    offset = GET_BE_WORD!((*mlpf1).MarkArray) as ::core::ffi::c_int;
                    ma = (mlpf1 as *const u8).offset(offset as isize) as *const GPOS_MarkArray;
                    if mark_index > GET_BE_WORD!((*ma).MarkCount) as ::core::ffi::c_int {
                        ERR!("Mark index exceeded mark count\n");
                        return;
                    }
                    mr = (core::ptr::addr_of!((*ma).MarkRecord) as *const GPOS_MarkRecord).offset(mark_index as isize) as *const GPOS_MarkRecord;
                    mark_class = GET_BE_WORD!((*mr).Class) as ::core::ffi::c_int;
                    TRACE!("Mark Class %i total classes %i\n", mark_class, class_count);
                    offset = GET_BE_WORD!((*mlpf1).LigatureArray) as ::core::ffi::c_int;
                    la = (mlpf1 as *const u8).offset(offset as isize) as *const GPOS_LigatureArray;
                    if ligature_index > GET_BE_WORD!((*la).LigatureCount) as ::core::ffi::c_int {
                        ERR!("Ligature index exceeded ligature count\n");
                        return;
                    }
                    offset = GET_BE_WORD!(*(core::ptr::addr_of!((*la).LigatureAttach) as *const WORD).offset(ligature_index as isize)) as ::core::ffi::c_int;
                    lt = (la as *const u8).offset(offset as isize) as *const GPOS_LigatureAttach;

                    component_count = GET_BE_WORD!((*lt).ComponentCount) as ::core::ffi::c_int;
                    component_size = class_count * core::mem::size_of::<WORD>() as c_int;
                    offset = 0;
                    i = 0;
                    while i < component_count && offset == 0 {
                        let mut k: ::core::ffi::c_int = 0;
                        let mut cr: *const GPOS_ComponentRecord = (core::ptr::addr_of!((*lt).ComponentRecord) as *const u8).offset((component_size * i) as isize) as *const GPOS_ComponentRecord;
                        k = 0;
                        while k < class_count && offset == 0 {
                            offset = GET_BE_WORD!(*(core::ptr::addr_of!((*cr).LigatureAnchor) as *const WORD).offset(k as isize)) as ::core::ffi::c_int;
                            k += 1;
                        }
                        cr = (cr as *const u8).offset(component_size as isize) as *const GPOS_ComponentRecord;
                        i += 1;
                    }
                    if offset == 0 {
                        ERR!("Failed to find available ligature connection point\n");
                        return;
                    }

                    GPOS_get_anchor_values(
                        (lt as *const u8).offset(offset as isize) as *const ::core::ffi::c_void,
                        core::ptr::addr_of_mut!(ligature_pt),
                        ppem as WORD,
                    );
                    offset = GET_BE_WORD!((*mr).MarkAnchor) as ::core::ffi::c_int;
                    GPOS_get_anchor_values(
                        (ma as *const u8).offset(offset as isize) as *const ::core::ffi::c_void,
                        core::ptr::addr_of_mut!(mark_pt),
                        ppem as WORD,
                    );
                    TRACE!("Offset on ligature is %s design units\n", wine_dbgstr_point(core::ptr::addr_of_mut!(ligature_pt)));
                    TRACE!("Offset on mark is %s design units\n", wine_dbgstr_point(core::ptr::addr_of_mut!(mark_pt)));
                    (*pt).x += ligature_pt.x - mark_pt.x;
                    (*pt).y += ligature_pt.y - mark_pt.y;
                    TRACE!("Resulting cumulative offset is %s design units\n", wine_dbgstr_point(pt));
                }
            }
        } else {
            FIXME!("Unhandled Mark To Ligature Format %i\n", GET_BE_WORD!((*mlpf1).PosFormat) as ::core::ffi::c_int);
        }
        j += 1;
    }
}

unsafe extern "C" fn GPOS_apply_MarkToMark(look: *const OT_LookupTable, analysis: *const SCRIPT_ANALYSIS, glyphs: *const WORD, glyph_index: ::core::ffi::c_uint, glyph_count: ::core::ffi::c_uint, ppem: ::core::ffi::c_uint, pt: *mut POINT) -> BOOL {
    let mut j: ::core::ffi::c_int = 0;
    let mut rc: BOOL = (FALSE as i32);
    let mut write_dir: ::core::ffi::c_int =
        if (*analysis).fRTL() as ::core::ffi::c_int != 0 && (*analysis).fLogicalOrder() == 0 {
            -1
        } else {
            1
        };
    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        let mmpf1: *const GPOS_MarkMarkPosFormat1 =
            GPOS_get_subtable(look, j) as *const GPOS_MarkMarkPosFormat1;
        if GET_BE_WORD!((*mmpf1).PosFormat) as ::core::ffi::c_int == 1 {
            let mut offset: ::core::ffi::c_int =
                GET_BE_WORD!((*mmpf1).Mark1Coverage) as ::core::ffi::c_int;
            let mut mark_index: ::core::ffi::c_int = 0;
            mark_index = GSUB_is_glyph_covered(
                (mmpf1 as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
            );
            if mark_index != -1 {
                let mut mark2_index: ::core::ffi::c_int = 0;
                let mut prev_glyph_index: ::core::ffi::c_uint =
                    glyph_index.wrapping_sub(write_dir as ::core::ffi::c_uint);
                if prev_glyph_index >= glyph_count {
                    return (FALSE) as BOOL;
                }
                offset = GET_BE_WORD!((*mmpf1).Mark2Coverage) as ::core::ffi::c_int;
                mark2_index = GSUB_is_glyph_covered(
                    (mmpf1 as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                    *glyphs.offset(prev_glyph_index as isize) as ::core::ffi::c_uint,
                );
                if mark2_index != -1 {
                    let mut ma: *const GPOS_MarkArray = core::ptr::null::<GPOS_MarkArray>();
                    let mut mr: *const GPOS_MarkRecord = core::ptr::null::<GPOS_MarkRecord>();
                    let mut m2a: *const GPOS_Mark2Array = core::ptr::null::<GPOS_Mark2Array>();
                    let mut m2r: *const GPOS_Mark2Record = core::ptr::null::<GPOS_Mark2Record>();
                    let mut mark_class: ::core::ffi::c_int = 0;
                    let mut class_count: ::core::ffi::c_int =
                        GET_BE_WORD!((*mmpf1).ClassCount) as ::core::ffi::c_int;
                    let mut mark2record_size: ::core::ffi::c_int = 0;
                    let mut mark2_pt: POINT = POINT { x: 0, y: 0 };
                    let mut mark_pt: POINT = POINT { x: 0, y: 0 };
                    offset = GET_BE_WORD!((*mmpf1).Mark1Array) as ::core::ffi::c_int;
                    ma = (mmpf1 as *const BYTE).offset(offset as isize) as *const GPOS_MarkArray;
                    if mark_index > GET_BE_WORD!((*ma).MarkCount) as ::core::ffi::c_int {
                        ERR!("Mark index exceeded mark count\n");
                        return (FALSE) as BOOL;
                    }
                    mr = (core::ptr::addr_of!((*ma).MarkRecord) as *const GPOS_MarkRecord)
                        .offset(mark_index as isize);
                    mark_class = GET_BE_WORD!((*mr).Class) as ::core::ffi::c_int;
                    offset = GET_BE_WORD!((*mmpf1).Mark2Array) as ::core::ffi::c_int;
                    m2a = (mmpf1 as *const BYTE).offset(offset as isize) as *const GPOS_Mark2Array;
                    mark2record_size = class_count * (core::mem::size_of::<WORD>() as ::core::ffi::c_int);
                    m2r = (m2a as *const BYTE)
                        .offset(core::mem::size_of::<WORD>() as isize)
                        .offset((mark2record_size * mark2_index) as isize)
                        as *const GPOS_Mark2Record;
                    offset = GET_BE_WORD!(
                        *(core::ptr::addr_of!((*m2r).Mark2Anchor) as *const WORD)
                            .offset(mark_class as isize),
                    ) as ::core::ffi::c_int;
                    GPOS_get_anchor_values(
                        (m2a as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                        core::ptr::addr_of_mut!(mark2_pt),
                        ppem as WORD,
                    );
                    offset = GET_BE_WORD!((*mr).MarkAnchor) as ::core::ffi::c_int;
                    GPOS_get_anchor_values(
                        (ma as *const BYTE).offset(offset as isize) as *const ::core::ffi::c_void,
                        core::ptr::addr_of_mut!(mark_pt),
                        ppem as WORD,
                    );
                    (*pt).x += mark2_pt.x - mark_pt.x;
                    (*pt).y += mark2_pt.y - mark_pt.y;
                    rc = (TRUE as i32);
                }
            }
        } else {
            FIXME!(
                "Unhandled Mark To Mark Format %i\n",
                GET_BE_WORD!((*mmpf1).PosFormat) as ::core::ffi::c_int
            );
        }
        j += 1;
    }
    return rc;
}

unsafe extern "C" fn GPOS_apply_ContextPos(
    script_cache: *const ScriptCache,
    otm: *const OUTLINETEXTMETRICW,
    logfont: *const LOGFONTW,
    analysis: *const SCRIPT_ANALYSIS,
    advance: *mut ::core::ffi::c_int,
    lookup: *const OT_LookupList,
    look: *const OT_LookupTable,
    glyphs: *const WORD,
    glyph_index: ::core::ffi::c_uint,
    glyph_count: ::core::ffi::c_uint,
    goffset: *mut GOFFSET,
) -> ::core::ffi::c_uint {
    let mut j: ::core::ffi::c_int = 0;
    let mut write_dir: ::core::ffi::c_int =
        if (*analysis).fRTL() as ::core::ffi::c_int != 0 && (*analysis).fLogicalOrder() == 0 {
            -1
        } else {
            1
        };

    TRACE!("Contextual Positioning Subtable\n");

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        'jbody: {
            let cpf2: *const GPOS_ContextPosFormat2 =
                GPOS_get_subtable(look, j) as *const GPOS_ContextPosFormat2;

            if GET_BE_WORD!((*cpf2).PosFormat) as ::core::ffi::c_int == 1 {
                static mut once: ::core::ffi::c_int = 0;
                let fresh46 = once;
                once = once + 1;
                if fresh46 == 0 {
                    FIXME!("  TODO: subtype 1\n");
                }
            } else if GET_BE_WORD!((*cpf2).PosFormat) as ::core::ffi::c_int == 2 {
                let mut offset: WORD = GET_BE_WORD!((*cpf2).Coverage);
                let mut index: ::core::ffi::c_int = 0;

                TRACE!("Contextual Positioning Subtable: Format 2\n");

                index = GSUB_is_glyph_covered(
                    (cpf2 as *const BYTE).offset(offset as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void,
                    *glyphs.offset(glyph_index as isize) as ::core::ffi::c_uint,
                );

                TRACE!("Coverage index %i\n", index);

                if index != -1 {
                    let mut k: ::core::ffi::c_int = 0;
                    let mut count: ::core::ffi::c_int = 0;
                    let mut class: ::core::ffi::c_int = 0;
                    let mut pcs: *const GPOS_PosClassSet =
                        ::core::ptr::null::<GPOS_PosClassSet>();
                    let mut glyph_class_table: *const ::core::ffi::c_void =
                        ::core::ptr::null::<::core::ffi::c_void>();

                    offset = GET_BE_WORD!((*cpf2).ClassDef);
                    glyph_class_table = (cpf2 as *const BYTE)
                        .offset(offset as ::core::ffi::c_int as isize)
                        as *const ::core::ffi::c_void;

                    class = OT_get_glyph_class(
                        glyph_class_table,
                        *glyphs.offset(glyph_index as isize),
                    ) as ::core::ffi::c_int;

                    offset = GET_BE_WORD!(
                        *(&raw const (*cpf2).PosClassSet as *const WORD).offset(class as isize),
                    );

                    if offset as ::core::ffi::c_int == 0 {
                        TRACE!("No class rule table for class %i\n", class);
                        break 'jbody;
                    }

                    pcs = (cpf2 as *const BYTE).offset(offset as ::core::ffi::c_int as isize)
                        as *const GPOS_PosClassSet;
                    count = GET_BE_WORD!((*pcs).PosClassRuleCnt) as ::core::ffi::c_int;

                    TRACE!("PosClassSet has %i members\n", count);

                    k = 0;
                    while k < count {
                        'krule: {
                            let mut pr: *const GPOS_PosClassRule_1 =
                                ::core::ptr::null::<GPOS_PosClassRule_1>();
                            let mut pr_2: *const GPOS_PosClassRule_2 =
                                ::core::ptr::null::<GPOS_PosClassRule_2>();
                            let mut g: ::core::ffi::c_uint = 0;
                            let mut g_count: ::core::ffi::c_int = 0;
                            let mut l: ::core::ffi::c_int = 0;

                            offset = GET_BE_WORD!(
                                *(&raw const (*pcs).PosClassRule as *const WORD)
                                    .offset(k as isize),
                            );
                            pr = (pcs as *const BYTE).offset(offset as ::core::ffi::c_int as isize)
                                as *const GPOS_PosClassRule_1;
                            g_count = GET_BE_WORD!((*pr).GlyphCount) as ::core::ffi::c_int;

                            TRACE!("PosClassRule has %i glyphs classes\n", g_count);

                            g = glyph_index.wrapping_add(
                                (write_dir * (g_count - 1))
                                    as ::core::ffi::c_uint,
                            );
                            if g >= glyph_count {
                                break 'krule;
                            }

                            l = 0;
                            while l < g_count - 1 {
                                g = glyph_index.wrapping_add(
                                    (write_dir * (l + 1))
                                        as ::core::ffi::c_uint,
                                );
                                if g < glyph_count {
                                    let g_class: ::core::ffi::c_int = OT_get_glyph_class(
                                        glyph_class_table,
                                        *glyphs.offset(g as isize),
                                    ) as ::core::ffi::c_int;
                                    if g_class
                                        != GET_BE_WORD!(
                                            *(&raw const (*pr).Class as *const WORD)
                                                .offset(l as isize),
                                        ) as ::core::ffi::c_int
                                    {
                                        break;
                                    }
                                }
                                l += 1;
                            }

                            if l < g_count - 1 {
                                TRACE!("Rule does not match\n");
                            } else {
                                TRACE!("Rule matches\n");
                                pr_2 = (&raw const (*pr).Class as *const WORD).offset(
                                    (g_count - 1) as isize,
                                ) as *const WORD as *const GPOS_PosClassRule_2;

                                l = 0;
                                while l < GET_BE_WORD!((*pr).PosCount) as ::core::ffi::c_int {
                                    let mut lookup_index: ::core::ffi::c_uint = GET_BE_WORD!(
                                        (*(&raw const (*pr_2).PosLookupRecord
                                            as *const GPOS_PosLookupRecord)
                                            .offset(l as isize))
                                        .LookupListIndex,
                                    ) as ::core::ffi::c_uint;
                                    let mut sequence_index: ::core::ffi::c_uint = GET_BE_WORD!(
                                        (*(&raw const (*pr_2).PosLookupRecord
                                            as *const GPOS_PosLookupRecord)
                                            .offset(l as isize))
                                        .SequenceIndex,
                                    ) as ::core::ffi::c_uint;

                                    g = glyph_index.wrapping_add(
                                        (write_dir as ::core::ffi::c_uint)
                                            .wrapping_mul(sequence_index),
                                    );
                                    if g >= glyph_count {
                                        WARN!(
                                            "Invalid sequence index %u (glyph index %u, write dir %d).\n",
                                            sequence_index,
                                            glyph_index,
                                            write_dir
                                        );
                                    } else {
                                        TRACE!(
                                            "Position: %u -> %u %u.\n",
                                            l,
                                            sequence_index,
                                            lookup_index
                                        );
                                        GPOS_apply_lookup(
                                            script_cache,
                                            otm,
                                            logfont,
                                            analysis,
                                            advance,
                                            lookup,
                                            lookup_index,
                                            glyphs,
                                            g,
                                            glyph_count,
                                            goffset,
                                        );
                                    }
                                    l += 1;
                                }
                                return 1;
                            }
                        }
                        k += 1;
                    }
                }

                TRACE!("Not covered\n");
                break 'jbody;
            } else if GET_BE_WORD!((*cpf2).PosFormat) as ::core::ffi::c_int == 3 {
                static mut once_0: ::core::ffi::c_int = 0;
                let fresh47 = once_0;
                once_0 = once_0 + 1;
                if fresh47 == 0 {
                    FIXME!("  TODO: subtype 3\n");
                }
                break 'jbody;
            } else {
                FIXME!(
                    "Unhandled Contextual Positioning Format %i\n",
                    GET_BE_WORD!((*cpf2).PosFormat) as ::core::ffi::c_int
                );
            }
        }
        j += 1;
    }
    return 1;
}

unsafe extern "C" fn GPOS_apply_ChainContextPos(
    script_cache: *const ScriptCache,
    otm: *const OUTLINETEXTMETRICW,
    logfont: *const LOGFONTW,
    analysis: *const SCRIPT_ANALYSIS,
    advance: *mut ::core::ffi::c_int,
    lookup: *const OT_LookupList,
    look: *const OT_LookupTable,
    glyphs: *const WORD,
    glyph_index: ::core::ffi::c_uint,
    glyph_count: ::core::ffi::c_uint,
    goffset: *mut GOFFSET,
) -> ::core::ffi::c_uint {
    let mut j: ::core::ffi::c_int = 0;
    let mut write_dir: ::core::ffi::c_int =
        if (*analysis).fRTL() as ::core::ffi::c_int != 0 && (*analysis).fLogicalOrder() == 0 {
            -1
        } else {
            1
        };

    TRACE!("Chaining Contextual Positioning Subtable\n");

    j = 0;
    while j < GET_BE_WORD!((*look).SubTableCount) as ::core::ffi::c_int {
        'next: {
            let mut offset: ::core::ffi::c_int = 0;
            let backtrack: *const GPOS_ChainContextPosFormat3_1 =
                GPOS_get_subtable(look, j) as *const GPOS_ChainContextPosFormat3_1;
            let mut dirLookahead: ::core::ffi::c_int = write_dir;
            let mut dirBacktrack: ::core::ffi::c_int = -1 * write_dir;

            if GET_BE_WORD!((*backtrack).PosFormat) as ::core::ffi::c_int
                == 1
            {
                static mut once: ::core::ffi::c_int = 0;
                let fresh44 = once;
                once = once + 1;
                if fresh44 == 0 {
                    FIXME!("  TODO: subtype 1 (Simple Chaining Context Glyph Positioning)\n");
                }
                break 'next;
            } else if GET_BE_WORD!((*backtrack).PosFormat) as ::core::ffi::c_int
                == 2
            {
                static mut once_0: ::core::ffi::c_int = 0;
                let fresh45 = once_0;
                once_0 = once_0 + 1;
                if fresh45 == 0 {
                    FIXME!("  TODO: subtype 2 (Class-based Chaining Context Glyph Positioning)\n");
                }
                break 'next;
            } else if GET_BE_WORD!((*backtrack).PosFormat) as ::core::ffi::c_int
                == 3
            {
                let mut backtrack_count: WORD = 0;
                let mut input_count: WORD = 0;
                let mut lookahead_count: WORD = 0;
                let mut positioning_count: WORD = 0;
                let mut k: ::core::ffi::c_int = 0;
                let mut input: *const GPOS_ChainContextPosFormat3_2 = core::ptr::null();
                let mut lookahead: *const GPOS_ChainContextPosFormat3_3 = core::ptr::null();
                let mut positioning: *const GPOS_ChainContextPosFormat3_4 = core::ptr::null();

                TRACE!("  subtype 3 (Coverage-based Chaining Context Glyph Positioning)\n");

                backtrack_count = GET_BE_WORD!((*backtrack).BacktrackGlyphCount);
                k = glyph_index.wrapping_add(
                    (dirBacktrack * backtrack_count as ::core::ffi::c_int) as ::core::ffi::c_uint,
                ) as ::core::ffi::c_int;
                if k < 0 || k as ::core::ffi::c_uint >= glyph_count {
                    break 'next;
                }

                input = (core::ptr::addr_of!((*backtrack).Coverage) as *const WORD)
                    .offset(backtrack_count as isize)
                    as *const GPOS_ChainContextPosFormat3_2;
                input_count = GET_BE_WORD!((*input).InputGlyphCount);
                k = glyph_index.wrapping_add(
                    (write_dir * (input_count as ::core::ffi::c_int - 1))
                        as ::core::ffi::c_uint,
                ) as ::core::ffi::c_int;
                if k < 0 || k as ::core::ffi::c_uint >= glyph_count {
                    break 'next;
                }

                lookahead = (core::ptr::addr_of!((*input).Coverage) as *const WORD)
                    .offset(input_count as isize)
                    as *const GPOS_ChainContextPosFormat3_3;
                lookahead_count = GET_BE_WORD!((*lookahead).LookaheadGlyphCount);
                k = glyph_index.wrapping_add(
                    (dirLookahead
                        * (input_count as ::core::ffi::c_int
                            + lookahead_count as ::core::ffi::c_int
                            - 1))
                        as ::core::ffi::c_uint,
                ) as ::core::ffi::c_int;
                if k < 0 || k as ::core::ffi::c_uint >= glyph_count {
                    break 'next;
                }

                positioning = (core::ptr::addr_of!((*lookahead).Coverage) as *const WORD)
                    .offset(lookahead_count as isize)
                    as *const GPOS_ChainContextPosFormat3_4;

                k = 0;
                while k < backtrack_count as ::core::ffi::c_int {
                    let mut prev_glyph_index: ::core::ffi::c_uint = 0;
                    offset = GET_BE_WORD!(
                        *(core::ptr::addr_of!((*backtrack).Coverage) as *const WORD)
                            .offset(k as isize),
                    ) as ::core::ffi::c_int;
                    prev_glyph_index = glyph_index.wrapping_add(
                        (dirBacktrack * (k + 1)) as ::core::ffi::c_uint,
                    );
                    if !(prev_glyph_index >= glyph_count) {
                        if GSUB_is_glyph_covered(
                            (backtrack as *const BYTE).offset(offset as isize)
                                as *const ::core::ffi::c_void,
                            *glyphs.offset(prev_glyph_index as isize) as ::core::ffi::c_uint,
                        ) == -1
                        {
                            break;
                        }
                    }
                    k += 1;
                }
                if k != backtrack_count as ::core::ffi::c_int {
                    break 'next;
                }

                TRACE!("Matched Backtrack\n");

                k = 0;
                while k < input_count as ::core::ffi::c_int {
                    let next_glyph_index: ::core::ffi::c_uint =
                        glyph_index.wrapping_add((write_dir * k) as ::core::ffi::c_uint);
                    if !(next_glyph_index >= glyph_count) {
                        offset = GET_BE_WORD!(
                            *(core::ptr::addr_of!((*input).Coverage) as *const WORD)
                                .offset(k as isize),
                        ) as ::core::ffi::c_int;
                        if GSUB_is_glyph_covered(
                            (backtrack as *const BYTE).offset(offset as isize)
                                as *const ::core::ffi::c_void,
                            *glyphs.offset(next_glyph_index as isize) as ::core::ffi::c_uint,
                        ) == -1
                        {
                            break;
                        }
                    }
                    k += 1;
                }
                if k != input_count as ::core::ffi::c_int {
                    break 'next;
                }

                TRACE!("Matched IndexGlyphs\n");

                k = 0;
                while k < lookahead_count as ::core::ffi::c_int {
                    let next_glyph_index_0: ::core::ffi::c_uint = glyph_index.wrapping_add(
                        (dirLookahead * (input_count as ::core::ffi::c_int + k))
                            as ::core::ffi::c_uint,
                    );
                    if !(next_glyph_index_0 >= glyph_count) {
                        offset = GET_BE_WORD!(
                            *(core::ptr::addr_of!((*lookahead).Coverage) as *const WORD)
                                .offset(k as isize),
                        ) as ::core::ffi::c_int;
                        if GSUB_is_glyph_covered(
                            (backtrack as *const BYTE).offset(offset as isize)
                                as *const ::core::ffi::c_void,
                            *glyphs.offset(next_glyph_index_0 as isize) as ::core::ffi::c_uint,
                        ) == -1
                        {
                            break;
                        }
                    }
                    k += 1;
                }
                if k != lookahead_count as ::core::ffi::c_int {
                    break 'next;
                }

                TRACE!("Matched LookAhead\n");

                positioning_count = GET_BE_WORD!((*positioning).PosCount);
                if positioning_count == 0 {
                    return 1;
                }

                k = 0;
                while k < positioning_count as ::core::ffi::c_int {
                    let lookup_index: ::core::ffi::c_uint = GET_BE_WORD!(
                        (*(core::ptr::addr_of!((*positioning).PosLookupRecord)
                            as *const GPOS_PosLookupRecord)
                            .offset(k as isize))
                        .LookupListIndex,
                    ) as ::core::ffi::c_uint;
                    let sequence_index: ::core::ffi::c_uint = GET_BE_WORD!(
                        (*(core::ptr::addr_of!((*positioning).PosLookupRecord)
                            as *const GPOS_PosLookupRecord)
                            .offset(k as isize))
                        .SequenceIndex,
                    ) as ::core::ffi::c_uint;
                    let g: ::core::ffi::c_uint = glyph_index
                        .wrapping_add((write_dir as ::core::ffi::c_uint).wrapping_mul(sequence_index));

                    if g >= glyph_count {
                        WARN!(
                            "Skipping invalid sequence index %u (glyph index %u, write dir %d).\n",
                            sequence_index,
                            glyph_index,
                            write_dir,
                        );
                    } else {
                        TRACE!(
                            "Position: %u -> %u %u.\n",
                            k,
                            sequence_index,
                            lookup_index,
                        );
                        GPOS_apply_lookup(
                            script_cache,
                            otm,
                            logfont,
                            analysis,
                            advance,
                            lookup,
                            lookup_index,
                            glyphs,
                            g,
                            glyph_count,
                            goffset,
                        );
                    }
                    k += 1;
                }
                return (input_count as ::core::ffi::c_int + lookahead_count as ::core::ffi::c_int)
                    as ::core::ffi::c_uint;
            } else {
                FIXME!(
                    "Unhandled Chaining Contextual Positioning Format %#x.\n",
                    GET_BE_WORD!((*backtrack).PosFormat) as c_int,
                );
            }
        }
        j += 1;
    }
    return 1;
}

unsafe extern "C" fn GPOS_apply_lookup(
    script_cache: *const ScriptCache,
    lpotm: *const OUTLINETEXTMETRICW,
    lplogfont: *const LOGFONTW,
    analysis: *const SCRIPT_ANALYSIS,
    piAdvance: *mut c_int,
    lookup: *const OT_LookupList,
    lookup_index: c_uint,
    glyphs: *const WORD,
    glyph_index: c_uint,
    glyph_count: c_uint,
    pGoffset: *mut GOFFSET,
) -> c_uint {
    let mut offset: c_int = 0;
    let mut look: *const OT_LookupTable = core::ptr::null();
    let ppem: c_int = (*lpotm).otmTextMetrics.tmAscent + (*lpotm).otmTextMetrics.tmDescent
        - (*lpotm).otmTextMetrics.tmInternalLeading;
    let mut type_: c_uint = 0;

    offset = GET_BE_WORD!(
        *(core::ptr::addr_of!((*lookup).Lookup) as *const WORD).offset(lookup_index as isize),
    ) as c_int;
    look = (lookup as *const u8).offset(offset as isize) as *const OT_LookupTable;
    type_ = GET_BE_WORD!((*look).LookupType) as c_uint;

    if type_ == (GPOS_LOOKUP_POSITION_EXTENSION as c_uint) {
        if GET_BE_WORD!((*look).SubTableCount) != 0 {
            let ext: *const GPOS_ExtensionPosFormat1 = (look as *const u8).offset(
                GET_BE_WORD!((*look).SubTable[0 as usize]) as isize,
            ) as *const GPOS_ExtensionPosFormat1;
            if GET_BE_WORD!((*ext).PosFormat) == 1 {
                type_ = GET_BE_WORD!((*ext).ExtensionLookupType) as c_uint;
            }
        } else {
            WARN!("lookup type is Extension Positioning but no extension subtable exists\n");
        }
    }

    match (type_) as i32 {
        GPOS_LOOKUP_ADJUST_SINGLE => {
            let mut devX: c_double = 0.0;
            let mut devY: c_double = 0.0;
            let mut adjust: POINT = POINT {
                x: 0,
                y: 0,
            };
            let mut advance: POINT = POINT {
                x: 0,
                y: 0,
            };
            GPOS_apply_SingleAdjustment(
                look,
                analysis,
                glyphs,
                glyph_index,
                glyph_count,
                ppem as c_uint,
                core::ptr::addr_of_mut!(adjust),
                core::ptr::addr_of_mut!(advance),
            );
            if adjust.x != 0 || adjust.y != 0 {
                GPOS_convert_design_units_to_device(
                    lpotm,
                    lplogfont,
                    adjust.x as c_int,
                    adjust.y as c_int,
                    core::ptr::addr_of_mut!(devX),
                    core::ptr::addr_of_mut!(devY),
                );
                (*pGoffset.offset(glyph_index as isize)).du += round!(devX) as LONG;
                (*pGoffset.offset(glyph_index as isize)).dv += round!(devY) as LONG;
            }
            if advance.x != 0 || advance.y != 0 {
                GPOS_convert_design_units_to_device(
                    lpotm,
                    lplogfont,
                    advance.x as c_int,
                    advance.y as c_int,
                    core::ptr::addr_of_mut!(devX),
                    core::ptr::addr_of_mut!(devY),
                );
                *piAdvance.offset(glyph_index as isize) += round!(devX);
                if advance.y != 0 {
                    FIXME!("Unhandled adjustment to Y advancement\n");
                }
            }
        }

        GPOS_LOOKUP_ADJUST_PAIR => {
            let mut advance: [POINT; 2] = [
                POINT {
                    x: 0,
                    y: 0,
                },
                POINT {
                    x: 0,
                    y: 0,
                },
            ];
            let mut adjust: [POINT; 2] = [
                POINT {
                    x: 0,
                    y: 0,
                },
                POINT {
                    x: 0,
                    y: 0,
                },
            ];
            let mut devX: c_double = 0.0;
            let mut devY: c_double = 0.0;
            let mut index_offset: c_int = 0;
            let mut write_dir: c_int = if (*analysis).fRTL() as c_int != 0
                && (*analysis).fLogicalOrder() == 0
            {
                -1
            } else {
                1
            };
            let mut offset_sign: c_int = if (*analysis).fRTL() as c_int != 0
                && (*analysis).fLogicalOrder() as c_int != 0
            {
                -1
            } else {
                1
            };
            let mut next_glyph_index: c_uint = glyph_index.wrapping_add(write_dir as c_uint);
            if next_glyph_index >= glyph_count {
                WARN!(
                    "Skipping invalid glyph index %u, write dir %d.\n",
                    glyph_index,
                    write_dir
                );
            } else {
                index_offset = GPOS_apply_PairAdjustment(
                    look,
                    analysis,
                    glyphs,
                    glyph_index,
                    glyph_count,
                    ppem as c_uint,
                    core::ptr::addr_of_mut!(adjust) as *mut POINT,
                    core::ptr::addr_of_mut!(advance) as *mut POINT,
                );
                if adjust[0 as usize].x != 0
                    || adjust[0 as usize].y != 0
                {
                    GPOS_convert_design_units_to_device(
                        lpotm,
                        lplogfont,
                        adjust[0 as usize].x as c_int,
                        adjust[0 as usize].y as c_int,
                        core::ptr::addr_of_mut!(devX),
                        core::ptr::addr_of_mut!(devY),
                    );
                    (*pGoffset.offset(glyph_index as isize)).du +=
                        (round!(devX) * offset_sign) as LONG;
                    (*pGoffset.offset(glyph_index as isize)).dv += round!(devY) as LONG;
                }
                if advance[0 as usize].x != 0
                    || advance[0 as usize].y != 0
                {
                    GPOS_convert_design_units_to_device(
                        lpotm,
                        lplogfont,
                        advance[0 as usize].x as c_int,
                        advance[0 as usize].y as c_int,
                        core::ptr::addr_of_mut!(devX),
                        core::ptr::addr_of_mut!(devY),
                    );
                    *piAdvance.offset(glyph_index as isize) += round!(devX);
                }
                if adjust[1 as usize].x != 0
                    || adjust[1 as usize].y != 0
                {
                    GPOS_convert_design_units_to_device(
                        lpotm,
                        lplogfont,
                        adjust[1 as usize].x as c_int,
                        adjust[1 as usize].y as c_int,
                        core::ptr::addr_of_mut!(devX),
                        core::ptr::addr_of_mut!(devY),
                    );
                    (*pGoffset.offset(next_glyph_index as isize)).du +=
                        (round!(devX) * offset_sign) as LONG;
                    (*pGoffset.offset(next_glyph_index as isize)).dv += round!(devY) as LONG;
                }
                if advance[1 as usize].x != 0
                    || advance[1 as usize].y != 0
                {
                    GPOS_convert_design_units_to_device(
                        lpotm,
                        lplogfont,
                        advance[1 as usize].x as c_int,
                        advance[1 as usize].y as c_int,
                        core::ptr::addr_of_mut!(devX),
                        core::ptr::addr_of_mut!(devY),
                    );
                    *piAdvance.offset(next_glyph_index as isize) += round!(devX);
                }
                return index_offset as c_uint;
            }
        }

        GPOS_LOOKUP_ATTACH_CURSIVE => {
            let mut desU: POINT = POINT {
                x: 0,
                y: 0,
            };
            let mut devX: c_double = 0.0;
            let mut devY: c_double = 0.0;
            let mut write_dir: c_int = if (*analysis).fRTL() as c_int != 0
                && (*analysis).fLogicalOrder() == 0
            {
                -1
            } else {
                1
            };
            let mut next_glyph_index: c_uint = glyph_index.wrapping_add(write_dir as c_uint);
            if next_glyph_index >= glyph_count {
                WARN!(
                    "Skipping invalid glyph index %u, write dir %d.\n",
                    glyph_index,
                    write_dir
                );
            } else {
                GPOS_apply_CursiveAttachment(
                    look,
                    analysis,
                    glyphs,
                    glyph_index,
                    glyph_count,
                    ppem as c_uint,
                    core::ptr::addr_of_mut!(desU),
                );
                if desU.x != 0 || desU.y != 0 {
                    GPOS_convert_design_units_to_device(
                        lpotm,
                        lplogfont,
                        desU.x as c_int,
                        desU.y as c_int,
                        core::ptr::addr_of_mut!(devX),
                        core::ptr::addr_of_mut!(devY),
                    );
                    /* Windows does not appear to apply X offsets here */
                    (*pGoffset.offset(glyph_index as isize)).dv = round!(devY) as LONG
                        + (*pGoffset.offset(next_glyph_index as isize)).dv;
                }
            }
        }

        GPOS_LOOKUP_ATTACH_MARK_TO_BASE => {
            let mut devX: c_double = 0.0;
            let mut devY: c_double = 0.0;
            let mut desU: POINT = POINT {
                x: 0,
                y: 0,
            };
            let base_index: c_int = GPOS_apply_MarkToBase(
                script_cache,
                look,
                analysis,
                glyphs,
                glyph_index,
                glyph_count,
                ppem as c_uint,
                core::ptr::addr_of_mut!(desU),
            );
            if base_index != -1 {
                GPOS_convert_design_units_to_device(
                    lpotm,
                    lplogfont,
                    desU.x as c_int,
                    desU.y as c_int,
                    core::ptr::addr_of_mut!(devX),
                    core::ptr::addr_of_mut!(devY),
                );
                if (*analysis).fRTL() == 0 {
                    (*pGoffset.offset(glyph_index as isize)).du =
                        (round!(devX) - *piAdvance.offset(base_index as isize)) as LONG;
                } else {
                    if (*analysis).fLogicalOrder() != 0 {
                        devX *= -(1) as c_double;
                    }
                    (*pGoffset.offset(glyph_index as isize)).du = round!(devX) as LONG;
                }
                (*pGoffset.offset(glyph_index as isize)).dv = round!(devY) as LONG;
            }
        }

        GPOS_LOOKUP_ATTACH_MARK_TO_LIGATURE => {
            let mut devX: c_double = 0.0;
            let mut devY: c_double = 0.0;
            let mut desU: POINT = POINT {
                x: 0,
                y: 0,
            };
            GPOS_apply_MarkToLigature(
                look,
                analysis,
                glyphs,
                glyph_index,
                glyph_count,
                ppem as c_uint,
                core::ptr::addr_of_mut!(desU),
            );
            if desU.x != 0 || desU.y != 0 {
                GPOS_convert_design_units_to_device(
                    lpotm,
                    lplogfont,
                    desU.x as c_int,
                    desU.y as c_int,
                    core::ptr::addr_of_mut!(devX),
                    core::ptr::addr_of_mut!(devY),
                );
                (*pGoffset.offset(glyph_index as isize)).du = (round!(devX)
                    - *piAdvance.offset(glyph_index.wrapping_sub(1 as c_uint) as isize))
                    as LONG;
                (*pGoffset.offset(glyph_index as isize)).dv = round!(devY) as LONG;
            }
        }

        GPOS_LOOKUP_ATTACH_MARK_TO_MARK => {
            let mut devX: c_double = 0.0;
            let mut devY: c_double = 0.0;
            let mut desU: POINT = POINT {
                x: 0,
                y: 0,
            };
            let mut write_dir: c_int = if (*analysis).fRTL() as c_int != 0
                && (*analysis).fLogicalOrder() == 0
            {
                -1
            } else {
                1
            };
            let prev_glyph_index: c_uint = glyph_index.wrapping_sub(write_dir as c_uint);
            if prev_glyph_index >= glyph_count {
                WARN!(
                    "Skipping invalid glyph index %u, write dir %d.\n",
                    glyph_index,
                    write_dir
                );
            } else if GPOS_apply_MarkToMark(
                look,
                analysis,
                glyphs,
                glyph_index,
                glyph_count,
                ppem as c_uint,
                core::ptr::addr_of_mut!(desU),
            ) != 0
            {
                GPOS_convert_design_units_to_device(
                    lpotm,
                    lplogfont,
                    desU.x as c_int,
                    desU.y as c_int,
                    core::ptr::addr_of_mut!(devX),
                    core::ptr::addr_of_mut!(devY),
                );
                if (*analysis).fRTL() as c_int != 0 && (*analysis).fLogicalOrder() as c_int != 0 {
                    devX *= -(1) as c_double;
                }
                (*pGoffset.offset(glyph_index as isize)).du = round!(devX) as LONG
                    + (*pGoffset.offset(prev_glyph_index as isize)).du;
                (*pGoffset.offset(glyph_index as isize)).dv = round!(devY) as LONG
                    + (*pGoffset.offset(prev_glyph_index as isize)).dv;
            }
        }

        GPOS_LOOKUP_POSITION_CONTEXT => {
            return GPOS_apply_ContextPos(
                script_cache,
                lpotm,
                lplogfont,
                analysis,
                piAdvance,
                lookup,
                look,
                glyphs,
                glyph_index,
                glyph_count,
                pGoffset,
            );
        }

        GPOS_LOOKUP_POSITION_CONTEXT_CHAINED => {
            return GPOS_apply_ChainContextPos(
                script_cache,
                lpotm,
                lplogfont,
                analysis,
                piAdvance,
                lookup,
                look,
                glyphs,
                glyph_index,
                glyph_count,
                pGoffset,
            );
        }

        _ => {
            FIXME!("Unhandled GPOS lookup type %#x.\n", type_);
        }
    }
    return 1;
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_apply_GPOS_lookup(script_cache: *const ScriptCache, otm: *const OUTLINETEXTMETRICW, logfont: *const LOGFONTW, analysis: *const SCRIPT_ANALYSIS, advance: *mut ::core::ffi::c_int, lookup_index: ::core::ffi::c_uint, glyphs: *const WORD, glyph_index: ::core::ffi::c_uint, glyph_count: ::core::ffi::c_uint, goffset: *mut GOFFSET) -> ::core::ffi::c_uint {
    let header: *const GPOS_Header = (*script_cache).GPOS_Table as *const GPOS_Header;
    let lookup: *const OT_LookupList = (header as *const BYTE).offset(GET_BE_WORD!((*header).LookupList) as isize) as *const OT_LookupList;

    return GPOS_apply_lookup(script_cache, otm, logfont, analysis, advance, lookup, lookup_index, glyphs, glyph_index, glyph_count, goffset);
}

unsafe extern "C" fn usp10_script_cache_add_script(script_cache: *mut ScriptCache, tag: OPENTYPE_TAG) -> *mut LoadedScript {
    let mut script: *mut LoadedScript;

    if usp10_array_reserve(
        core::ptr::addr_of_mut!((*script_cache).scripts) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*script_cache).scripts_size),
        ((*script_cache).script_count + 1) as SIZE_T,
        core::mem::size_of::<LoadedScript>() as SIZE_T,
    ) == 0
    {
        ERR!("Failed to grow scripts array.\n");
        return core::ptr::null_mut();
    }

    script = (*script_cache).scripts.add((*script_cache).script_count as usize);
    (*script_cache).script_count += 1;
    (*script).tag = tag;

    script
}

unsafe extern "C" fn usp10_script_cache_get_script(script_cache: *mut ScriptCache, tag: OPENTYPE_TAG) -> *mut LoadedScript {
    let mut i: size_t;
    i = 0;
    while (i as SIZE_T) < (*script_cache).script_count {
        if (*(*script_cache).scripts.offset(i as isize)).tag == tag {
            return (*script_cache).scripts.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn usp10_script_cache_add_script_list(
    script_cache: *mut ScriptCache,
    table: usp10_script_table,
    list: *const OT_ScriptList,
) {
    let mut initial_count: SIZE_T;
    let mut count: SIZE_T;
    let mut i: SIZE_T;
    let mut script: *mut LoadedScript;
    let mut tag: OPENTYPE_TAG;

    count = GET_BE_WORD!((*list).ScriptCount) as SIZE_T;
    if count == 0 {
        return;
    }

    initial_count = (*script_cache).script_count;
    i = 0;
    while i < count {
        tag = MS_MAKE_TAG!(
            (*(&raw const (*list).ScriptRecord as *const OT_ScriptRecord).add(i as usize)).ScriptTag[0 as usize],
            (*(&raw const (*list).ScriptRecord as *const OT_ScriptRecord).add(i as usize)).ScriptTag[1 as usize],
            (*(&raw const (*list).ScriptRecord as *const OT_ScriptRecord).add(i as usize)).ScriptTag[2 as usize],
            (*(&raw const (*list).ScriptRecord as *const OT_ScriptRecord).add(i as usize)).ScriptTag[3 as usize],
        ) as OPENTYPE_TAG;

        if !(initial_count != 0 && {
            script = usp10_script_cache_get_script(script_cache, tag);
            !script.is_null()
        }) && {
            script = usp10_script_cache_add_script(script_cache, tag);
            script.is_null()
        } {
            return;
        }

        (*script).table[table as usize] = ((list as *const BYTE).add(
            GET_BE_WORD!((*(&raw const (*list).ScriptRecord as *const OT_ScriptRecord).add(i as usize)).Script) as usize,
        ) as *const BYTE).cast();

        i += 1;
    }
}

unsafe extern "C" fn _initialize_script_cache(script_cache: *mut ScriptCache) {
    let mut gpos_header: *const GPOS_Header = core::ptr::null::<GPOS_Header>();
    let mut gsub_header: *const GSUB_Header = core::ptr::null::<GSUB_Header>();

    if (*script_cache).scripts_initialized != 0 {
        return;
    }

    gsub_header = (*script_cache).GSUB_Table as *const GSUB_Header;
    if !gsub_header.is_null() {
        usp10_script_cache_add_script_list(
            script_cache,
            USP10_SCRIPT_TABLE_GSUB,
            (gsub_header as *const BYTE).offset(GET_BE_WORD!((*gsub_header).ScriptList) as isize)
                as *const OT_ScriptList,
        );
    }

    gpos_header = (*script_cache).GPOS_Table as *const GPOS_Header;
    if !gpos_header.is_null() {
        usp10_script_cache_add_script_list(
            script_cache,
            USP10_SCRIPT_TABLE_GPOS,
            (gpos_header as *const BYTE).offset(GET_BE_WORD!((*gpos_header).ScriptList) as isize)
                as *const OT_ScriptList,
        );
    }

    (*script_cache).scripts_initialized = (TRUE as i32);
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_GetFontScriptTags(mut psc: *mut ScriptCache, mut searchingFor: OPENTYPE_TAG, mut cMaxTags: ::core::ffi::c_int, mut pScriptTags: *mut OPENTYPE_TAG, mut pcTags: *mut ::core::ffi::c_int) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut script: *const LoadedScript = core::ptr::null();
    let mut rc: HRESULT = S_OK;
    _initialize_script_cache(psc);
    *pcTags = (*psc).script_count as ::core::ffi::c_int;
    if searchingFor != 0 {
        script = usp10_script_cache_get_script(psc, searchingFor);
        if script.is_null() {
            return USP_E_SCRIPT_NOT_IN_FONT;
        }
        *pScriptTags = (*script).tag;
        *pcTags = 1;
        return S_OK;
    }
    if cMaxTags < *pcTags {
        rc = E_OUTOFMEMORY;
    }
    cMaxTags = min!(cMaxTags as SIZE_T, (*psc).script_count) as ::core::ffi::c_int;
    i = 0;
    while i < cMaxTags {
        *pScriptTags.offset(i as isize) = (*(*psc).scripts.offset(i as isize)).tag;
        i += 1;
    }
    return rc;
}

unsafe extern "C" fn usp10_script_add_language(script: *mut LoadedScript, tag: OPENTYPE_TAG) -> *mut LoadedLanguage {
    let mut language: *mut LoadedLanguage = core::ptr::null_mut();
    if usp10_array_reserve(
        core::ptr::addr_of_mut!((*script).languages) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*script).languages_size),
        (*script).language_count.wrapping_add(1 as SIZE_T),
        core::mem::size_of::<LoadedLanguage>() as SIZE_T,
    ) == 0
    {
        ERR!("Failed to grow languages array.\n");
        return core::ptr::null_mut();
    }
    let fresh49 = (*script).language_count;
    (*script).language_count = (*script).language_count.wrapping_add(1);
    language = (*script).languages.offset(fresh49 as isize) as *mut LoadedLanguage;
    (*language).tag = tag;
    return language;
}

unsafe extern "C" fn usp10_script_get_language(
    mut script: *mut LoadedScript,
    mut tag: OPENTYPE_TAG,
) -> *mut LoadedLanguage {
    let mut i: size_t = 0 as size_t;
    i = 0 as size_t;
    while (i as SIZE_T) < (*script).language_count {
        if (*(*script).languages.offset(i as isize)).tag == tag {
            return (*script).languages.offset(i as isize) as *mut LoadedLanguage;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<LoadedLanguage>();
}

unsafe extern "C" fn usp10_script_add_language_list(
    script: *mut LoadedScript,
    table: usp10_language_table,
    list: *const OT_Script,
) {
    let mut initial_count: SIZE_T;
    let mut count: SIZE_T;
    let mut i: SIZE_T;
    let mut language: *mut LoadedLanguage = core::ptr::null_mut();
    let mut tag: OPENTYPE_TAG;
    let mut offset: DWORD;

    offset = GET_BE_WORD!((*list).DefaultLangSys) as DWORD;
    if offset != 0 {
        (*script).default_language.tag = MS_MAKE_TAG!('d' as u8, 'f' as u8, 'l' as u8, 't' as u8);
        (*script).default_language.table[table as usize] =
            (list as *const BYTE).add(offset as usize) as *const core::ffi::c_void;
    }

    count = GET_BE_WORD!((*list).LangSysCount) as SIZE_T;
    if count == 0 {
        return;
    }

    initial_count = (*script).language_count;
    i = 0 as SIZE_T;
    while i < count {
        let rec: *const OT_LangSysRecord =
            (&raw const (*list).LangSysRecord as *const OT_LangSysRecord).add(i as usize);
        tag = MS_MAKE_TAG!(
            (*rec).LangSysTag[0 as usize] as u8,
            (*rec).LangSysTag[1 as usize] as u8,
            (*rec).LangSysTag[2 as usize] as u8,
            (*rec).LangSysTag[3 as usize] as u8,
        );

        if !(initial_count != 0 && {
            language = usp10_script_get_language(script, tag);
            !language.is_null()
        }) && {
            language = usp10_script_add_language(script, tag);
            language.is_null()
        } {
            return;
        }

        (*language).table[table as usize] = (list as *const BYTE)
            .add(GET_BE_WORD!((*rec).LangSys) as usize) as *const core::ffi::c_void;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn _initialize_language_cache(script: *mut LoadedScript) {
    let mut list: *const OT_Script = core::ptr::null::<OT_Script>();

    if (*script).languages_initialized != 0 {
        return;
    }

    list = (*script).table[USP10_SCRIPT_TABLE_GSUB as usize] as *const OT_Script;
    if !list.is_null() {
        usp10_script_add_language_list(script, USP10_LANGUAGE_TABLE_GSUB, list);
    }

    list = (*script).table[USP10_SCRIPT_TABLE_GPOS as usize] as *const OT_Script;
    if !list.is_null() {
        usp10_script_add_language_list(script, USP10_LANGUAGE_TABLE_GPOS, list);
    }

    (*script).languages_initialized = (TRUE as i32);
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_GetFontLanguageTags(psc: *mut ScriptCache, script_tag: OPENTYPE_TAG, searchingFor: OPENTYPE_TAG, cMaxTags: ::core::ffi::c_int, pLanguageTags: *mut OPENTYPE_TAG, pcTags: *mut ::core::ffi::c_int) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut rc: HRESULT = S_OK;
    let mut script: *mut LoadedScript = ::core::ptr::null_mut::<LoadedScript>();

    _initialize_script_cache(psc);
    script = usp10_script_cache_get_script(psc, script_tag);
    if script.is_null() {
        return E_INVALIDARG;
    }

    _initialize_language_cache(script);

    if searchingFor == 0 && (cMaxTags as SIZE_T) < (*script).language_count {
        rc = E_OUTOFMEMORY;
    } else if searchingFor != 0 {
        rc = E_INVALIDARG;
    }

    *pcTags = (*script).language_count as ::core::ffi::c_int;

    i = 0 as ::core::ffi::c_int;
    while (i as SIZE_T) < (*script).language_count {
        if i < cMaxTags {
            *pLanguageTags.offset(i as isize) = (*(*script).languages.offset(i as isize)).tag;
        }
        if searchingFor != 0 {
            if searchingFor == (*(*script).languages.offset(i as isize)).tag {
                *pLanguageTags.offset(0 as isize) =
                    (*(*script).languages.offset(i as isize)).tag;
                *pcTags = 1 as ::core::ffi::c_int;
                rc = S_OK;
                break;
            }
        }
        i += 1;
    }

    if !(*script).default_language.table[USP10_LANGUAGE_TABLE_GSUB as usize].is_null() {
        if i < cMaxTags {
            *pLanguageTags.offset(i as isize) = (*script).default_language.tag;
        }
        if searchingFor != 0 && rc < 0 {
            *pLanguageTags.offset(0 as isize) =
                (*script).default_language.tag;
        }
        i += 1;
        *pcTags = *pcTags + 1 as ::core::ffi::c_int;
    }

    return rc;
}

unsafe extern "C" fn usp10_language_add_feature_list(
    language: *mut LoadedLanguage,
    table_type: ::core::ffi::c_char,
    lang: *const OT_LangSys,
    feature_list: *const OT_FeatureList,
) {
    let mut count: ::core::ffi::c_uint = GET_BE_WORD!((*lang).FeatureCount) as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;

    if count == 0
        || usp10_array_reserve(
            core::ptr::addr_of_mut!((*language).features) as *mut *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!((*language).features_size),
            (*language).feature_count.wrapping_add(count as SIZE_T),
            ::core::mem::size_of::<LoadedFeature>() as SIZE_T,
        ) == 0
    {
        return;
    }

    i = 0;
    while i < count {
        let mut record: *const OT_FeatureRecord = ::core::ptr::null::<OT_FeatureRecord>();
        let mut loaded_feature: *mut LoadedFeature = ::core::ptr::null_mut::<LoadedFeature>();
        let mut feature: *const OT_Feature = ::core::ptr::null::<OT_Feature>();

        record = (core::ptr::addr_of!((*feature_list).FeatureRecord) as *const OT_FeatureRecord)
            .offset(
                GET_BE_WORD!(*(core::ptr::addr_of!((*lang).FeatureIndex) as *const WORD).offset(i as isize))
                    as isize,
            );
        feature = (feature_list as *const BYTE)
            .offset(GET_BE_WORD!((*record).Feature) as isize) as *const OT_Feature;

        loaded_feature = (*language)
            .features
            .offset((*language).feature_count.wrapping_add(i as SIZE_T) as isize);
        (*loaded_feature).tag = MS_MAKE_TAG!(
            (*record).FeatureTag[0 as usize],
            (*record).FeatureTag[1 as usize],
            (*record).FeatureTag[2 as usize],
            (*record).FeatureTag[3 as usize],
        );
        (*loaded_feature).tableType = table_type as CHAR;
        (*loaded_feature).feature = feature as *const ::core::ffi::c_void;
        (*loaded_feature).lookup_count = GET_BE_WORD!((*feature).LookupCount) as INT;
        (*loaded_feature).lookups = calloc(
            ((*loaded_feature).lookup_count as size_t) as _,
            (::core::mem::size_of::<WORD>() as size_t) as _,
        ) as *mut WORD;

        j = 0;
        while j < (*loaded_feature).lookup_count as ::core::ffi::c_uint {
            *(*loaded_feature).lookups.offset(j as isize) = GET_BE_WORD!(
                *(core::ptr::addr_of!((*feature).LookupListIndex) as *const WORD).offset(j as isize),
            );
            j = j.wrapping_add(1);
        }

        i = i.wrapping_add(1);
    }
    (*language).feature_count = (*language).feature_count.wrapping_add(count as SIZE_T);
}

unsafe extern "C" fn _initialize_feature_cache(psc: *mut ScriptCache, language: *mut LoadedLanguage) {
    let gsub_header: *const GSUB_Header = (*psc).GSUB_Table as *const GSUB_Header;
    let gpos_header: *const GPOS_Header = (*psc).GPOS_Table as *const GPOS_Header;
    let mut feature_list: *const OT_FeatureList = core::ptr::null::<OT_FeatureList>();
    let mut lang: *const OT_LangSys = core::ptr::null::<OT_LangSys>();

    if (*language).features_initialized != 0 {
        return;
    }

    lang = (*language).table[USP10_LANGUAGE_TABLE_GSUB as usize] as *const OT_LangSys;
    if !lang.is_null() {
        feature_list = (gsub_header as *const BYTE)
            .offset(GET_BE_WORD!((*gsub_header).FeatureList) as isize)
            as *const OT_FeatureList;
        usp10_language_add_feature_list(
            language,
            FEATURE_GSUB_TABLE as core::ffi::c_char,
            lang,
            feature_list,
        );
    }

    lang = (*language).table[USP10_LANGUAGE_TABLE_GPOS as usize] as *const OT_LangSys;
    if !lang.is_null() {
        feature_list = (gpos_header as *const BYTE)
            .offset(GET_BE_WORD!((*gpos_header).FeatureList) as isize)
            as *const OT_FeatureList;
        usp10_language_add_feature_list(
            language,
            FEATURE_GPOS_TABLE as core::ffi::c_char,
            lang,
            feature_list,
        );
    }

    (*language).features_initialized = TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn OpenType_GetFontFeatureTags(mut psc: *mut ScriptCache, mut script_tag: OPENTYPE_TAG, mut language_tag: OPENTYPE_TAG, mut filtered: BOOL, mut searchingFor: OPENTYPE_TAG, mut tableType: ::core::ffi::c_char, mut cMaxTags: ::core::ffi::c_int, mut pFeatureTags: *mut OPENTYPE_TAG, mut pcTags: *mut ::core::ffi::c_int, mut feature: *mut *mut LoadedFeature) -> HRESULT {
    let mut i: ::core::ffi::c_int = 0;
    let mut language: *mut LoadedLanguage = ::core::ptr::null_mut::<LoadedLanguage>();
    let mut script: *mut LoadedScript = ::core::ptr::null_mut::<LoadedScript>();
    let mut rc: HRESULT = S_OK as HRESULT;
    _initialize_script_cache(psc);
    script = usp10_script_cache_get_script(psc, script_tag);
    if script.is_null() {
        *pcTags = 0 as ::core::ffi::c_int;
        if filtered == 0 {
            return S_OK as HRESULT;
        } else {
            return E_INVALIDARG as HRESULT;
        }
    }
    _initialize_language_cache(script);
    language = &raw mut (*script).default_language;
    if (*language).tag != language_tag
        || (*language).table[USP10_LANGUAGE_TABLE_GSUB as ::core::ffi::c_int as usize].is_null()
            && (*language).table[USP10_LANGUAGE_TABLE_GPOS as ::core::ffi::c_int as usize].is_null()
    {
        language = usp10_script_get_language(script, language_tag);
    }
    if language.is_null() {
        *pcTags = 0 as ::core::ffi::c_int;
        return S_OK as HRESULT;
    }
    _initialize_feature_cache(psc, language);
    if tableType != 0 {
        *pcTags = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while (i as SIZE_T) < (*language).feature_count {
            if (*(*language).features.offset(i as isize)).tableType as ::core::ffi::c_int
                == tableType as ::core::ffi::c_int
            {
                *pcTags = *pcTags + 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    } else {
        *pcTags = (*language).feature_count as ::core::ffi::c_int;
    }
    if searchingFor == 0 && cMaxTags < *pcTags {
        rc = E_OUTOFMEMORY as HRESULT;
    } else if searchingFor != 0 {
        rc = E_INVALIDARG as HRESULT;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as SIZE_T) < (*language).feature_count {
        if i < cMaxTags {
            if tableType == 0
                || (*(*language).features.offset(i as isize)).tableType as ::core::ffi::c_int
                    == tableType as ::core::ffi::c_int
            {
                *pFeatureTags.offset(i as isize) = (*(*language).features.offset(i as isize)).tag;
            }
        }
        if searchingFor != 0 {
            if searchingFor == (*(*language).features.offset(i as isize)).tag
                && (tableType == 0
                    || (*(*language).features.offset(i as isize)).tableType as ::core::ffi::c_int
                        == tableType as ::core::ffi::c_int)
            {
                *pFeatureTags.offset(0 as ::core::ffi::c_int as isize) =
                    (*(*language).features.offset(i as isize)).tag;
                *pcTags = 1 as ::core::ffi::c_int;
                if !feature.is_null() {
                    *feature = (*language).features.offset(i as isize) as *mut LoadedFeature;
                }
                rc = S_OK as HRESULT;
                break;
            }
        }
        i += 1;
    }
    return rc;
}
