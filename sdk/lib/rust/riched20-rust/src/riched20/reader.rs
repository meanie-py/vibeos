use crate::riched20::para::editor_set_selection_para_fmt;
use crate::riched20::para::{para_mark_rewrap, para_num_clear};
use crate::riched20::string::ME_DestroyString;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut rtfKey: [RTFKey; 692] = [
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIIntVersion as i32),
        rtfKStr: b"vern\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfICreateTime as i32),
        rtfKStr: b"creatim\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIRevisionTime as i32),
        rtfKStr: b"revtim\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIPrintTime as i32),
        rtfKStr: b"printim\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIBackupTime as i32),
        rtfKStr: b"buptim\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIEditTime as i32),
        rtfKStr: b"edmins\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIYear as i32),
        rtfKStr: b"yr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIMonth as i32),
        rtfKStr: b"mo\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIDay as i32),
        rtfKStr: b"dy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIHour as i32),
        rtfKStr: b"hr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIMinute as i32),
        rtfKStr: b"min\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfISecond as i32),
        rtfKStr: b"sec\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfINPages as i32),
        rtfKStr: b"nofpages\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfINWords as i32),
        rtfKStr: b"nofwords\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfINChars as i32),
        rtfKStr: b"nofchars\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfIIntID as i32),
        rtfKStr: b"id\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurHeadDate as i32),
        rtfKStr: b"chdate\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurHeadDateLong as i32),
        rtfKStr: b"chdpl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurHeadDateAbbrev as i32),
        rtfKStr: b"chdpa\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurHeadTime as i32),
        rtfKStr: b"chtime\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurHeadPage as i32),
        rtfKStr: b"chpgn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfSectNum as i32),
        rtfKStr: b"sectnum\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurFNote as i32),
        rtfKStr: b"chftn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurAnnotRef as i32),
        rtfKStr: b"chatn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfFNoteSep as i32),
        rtfKStr: b"chftnsep\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfFNoteCont as i32),
        rtfKStr: b"chftnsepc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCell as i32),
        rtfKStr: b"cell\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfRow as i32),
        rtfKStr: b"row\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfPar as i32),
        rtfKStr: b"par\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfPar as i32),
        rtfKStr: b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfPar as i32),
        rtfKStr: b"\r\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfSect as i32),
        rtfKStr: b"sect\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfPage as i32),
        rtfKStr: b"page\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfColumn as i32),
        rtfKStr: b"column\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfLine as i32),
        rtfKStr: b"line\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfSoftPage as i32),
        rtfKStr: b"softpage\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfSoftColumn as i32),
        rtfKStr: b"softcol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfSoftLine as i32),
        rtfKStr: b"softline\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfSoftLineHt as i32),
        rtfKStr: b"softlheight\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfTab as i32),
        rtfKStr: b"tab\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfEmDash as i32),
        rtfKStr: b"emdash\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfEnDash as i32),
        rtfKStr: b"endash\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfEmSpace as i32),
        rtfKStr: b"emspace\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfEnSpace as i32),
        rtfKStr: b"enspace\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfBullet as i32),
        rtfKStr: b"bullet\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfLQuote as i32),
        rtfKStr: b"lquote\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfRQuote as i32),
        rtfKStr: b"rquote\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfLDblQuote as i32),
        rtfKStr: b"ldblquote\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfRDblQuote as i32),
        rtfKStr: b"rdblquote\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfFormula as i32),
        rtfKStr: b"|\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNoBrkSpace as i32),
        rtfKStr: b"~\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNoReqHyphen as i32),
        rtfKStr: b"-\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNoBrkHyphen as i32),
        rtfKStr: b"_\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfOptDest as i32),
        rtfKStr: b"*\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfLTRMark as i32),
        rtfKStr: b"ltrmark\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfRTLMark as i32),
        rtfKStr: b"rtlmark\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNoWidthJoiner as i32),
        rtfKStr: b"zwj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNoWidthNonJoiner as i32),
        rtfKStr: b"zwnj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfCurHeadPict as i32),
        rtfKStr: b"chpict\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfUnicode as i32),
        rtfKStr: b"u\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNestCell as i32),
        rtfKStr: b"nestcell\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSpecialChar as i32),
        rtfKMinor: (rtfNestRow as i32),
        rtfKStr: b"nestrow\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfPlain as i32),
        rtfKStr: b"plain\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfBold as i32),
        rtfKStr: b"b\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfAllCaps as i32),
        rtfKStr: b"caps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfDeleted as i32),
        rtfKStr: b"deleted\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfSubScript as i32),
        rtfKStr: b"dn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfSubScrShrink as i32),
        rtfKStr: b"sub\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfNoSuperSub as i32),
        rtfKStr: b"nosupersub\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfExpand as i32),
        rtfKStr: b"expnd\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfExpandTwips as i32),
        rtfKStr: b"expndtw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfKerning as i32),
        rtfKStr: b"kerning\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfFontNum as i32),
        rtfKStr: b"f\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfFontSize as i32),
        rtfKStr: b"fs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfItalic as i32),
        rtfKStr: b"i\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfOutline as i32),
        rtfKStr: b"outl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfRevised as i32),
        rtfKStr: b"revised\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfRevAuthor as i32),
        rtfKStr: b"revauth\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfRevDTTM as i32),
        rtfKStr: b"revdttm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfSmallCaps as i32),
        rtfKStr: b"scaps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfShadow as i32),
        rtfKStr: b"shad\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfStrikeThru as i32),
        rtfKStr: b"strike\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfUnderline as i32),
        rtfKStr: b"ul\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfDotUnderline as i32),
        rtfKStr: b"uld\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfDbUnderline as i32),
        rtfKStr: b"uldb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfNoUnderline as i32),
        rtfKStr: b"ulnone\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfWordUnderline as i32),
        rtfKStr: b"ulw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfSuperScript as i32),
        rtfKStr: b"up\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfSuperScrShrink as i32),
        rtfKStr: b"super\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfInvisible as i32),
        rtfKStr: b"v\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfForeColor as i32),
        rtfKStr: b"cf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfBackColor as i32),
        rtfKStr: b"highlight\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfRTLChar as i32),
        rtfKStr: b"rtlch\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfLTRChar as i32),
        rtfKStr: b"ltrch\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfCharStyleNum as i32),
        rtfKStr: b"cs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfCharCharSet as i32),
        rtfKStr: b"cchs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfLanguage as i32),
        rtfKStr: b"lang\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfGray as i32),
        rtfKStr: b"gray\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharAttr as i32),
        rtfKMinor: (rtfUnicodeLength as i32),
        rtfKStr: b"uc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParDef as i32),
        rtfKStr: b"pard\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfStyleNum as i32),
        rtfKStr: b"s\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfHyphenate as i32),
        rtfKStr: b"hyphpar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfInTable as i32),
        rtfKStr: b"intbl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfKeep as i32),
        rtfKStr: b"keep\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfNoWidowControl as i32),
        rtfKStr: b"nowidctlpar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfKeepNext as i32),
        rtfKStr: b"keepn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfOutlineLevel as i32),
        rtfKStr: b"level\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfNoLineNum as i32),
        rtfKStr: b"noline\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfPBBefore as i32),
        rtfKStr: b"pagebb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfSideBySide as i32),
        rtfKStr: b"sbys\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfQuadLeft as i32),
        rtfKStr: b"ql\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfQuadRight as i32),
        rtfKStr: b"qr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfQuadJust as i32),
        rtfKStr: b"qj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfQuadCenter as i32),
        rtfKStr: b"qc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfFirstIndent as i32),
        rtfKStr: b"fi\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLeftIndent as i32),
        rtfKStr: b"li\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfRightIndent as i32),
        rtfKStr: b"ri\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfSpaceBefore as i32),
        rtfKStr: b"sb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfSpaceAfter as i32),
        rtfKStr: b"sa\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfSpaceBetween as i32),
        rtfKStr: b"sl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfSpaceMultiply as i32),
        rtfKStr: b"slmult\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfSubDocument as i32),
        rtfKStr: b"subdocument\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfRTLPar as i32),
        rtfKStr: b"rtlpar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLTRPar as i32),
        rtfKStr: b"ltrpar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfTabPos as i32),
        rtfKStr: b"tx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfTabLeft as i32),
        rtfKStr: b"tql\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfTabRight as i32),
        rtfKStr: b"tqr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfTabCenter as i32),
        rtfKStr: b"tqc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfTabDecimal as i32),
        rtfKStr: b"tqdec\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfTabBar as i32),
        rtfKStr: b"tb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLeaderDot as i32),
        rtfKStr: b"tldot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLeaderHyphen as i32),
        rtfKStr: b"tlhyph\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLeaderUnder as i32),
        rtfKStr: b"tlul\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLeaderThick as i32),
        rtfKStr: b"tlth\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfLeaderEqual as i32),
        rtfKStr: b"tleq\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParLevel as i32),
        rtfKStr: b"pnlvl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParBullet as i32),
        rtfKStr: b"pnlvlblt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParSimple as i32),
        rtfKStr: b"pnlvlbody\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumCont as i32),
        rtfKStr: b"pnlvlcont\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumOnce as i32),
        rtfKStr: b"pnnumonce\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumAcross as i32),
        rtfKStr: b"pnacross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParHangIndent as i32),
        rtfKStr: b"pnhang\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumRestart as i32),
        rtfKStr: b"pnrestart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumCardinal as i32),
        rtfKStr: b"pncard\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumDecimal as i32),
        rtfKStr: b"pndec\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumULetter as i32),
        rtfKStr: b"pnucltr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumURoman as i32),
        rtfKStr: b"pnucrm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumLLetter as i32),
        rtfKStr: b"pnlcltr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumLRoman as i32),
        rtfKStr: b"pnlcrm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumOrdinal as i32),
        rtfKStr: b"pnord\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumOrdinalText as i32),
        rtfKStr: b"pnordt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumBold as i32),
        rtfKStr: b"pnb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumItalic as i32),
        rtfKStr: b"pni\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumAllCaps as i32),
        rtfKStr: b"pncaps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumSmallCaps as i32),
        rtfKStr: b"pnscaps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumUnder as i32),
        rtfKStr: b"pnul\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumDotUnder as i32),
        rtfKStr: b"pnuld\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumDbUnder as i32),
        rtfKStr: b"pnuldb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumNoUnder as i32),
        rtfKStr: b"pnulnone\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumWordUnder as i32),
        rtfKStr: b"pnulw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumStrikethru as i32),
        rtfKStr: b"pnstrike\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumForeColor as i32),
        rtfKStr: b"pncf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumFont as i32),
        rtfKStr: b"pnf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumFontSize as i32),
        rtfKStr: b"pnfs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumIndent as i32),
        rtfKStr: b"pnindent\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumSpacing as i32),
        rtfKStr: b"pnsp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumInclPrev as i32),
        rtfKStr: b"pnprev\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumCenter as i32),
        rtfKStr: b"pnqc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumLeft as i32),
        rtfKStr: b"pnql\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumRight as i32),
        rtfKStr: b"pnqr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfParNumStartAt as i32),
        rtfKStr: b"pnstart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderTop as i32),
        rtfKStr: b"brdrt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderBottom as i32),
        rtfKStr: b"brdrb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderLeft as i32),
        rtfKStr: b"brdrl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderRight as i32),
        rtfKStr: b"brdrr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderBetween as i32),
        rtfKStr: b"brdrbtw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderBar as i32),
        rtfKStr: b"brdrbar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderBox as i32),
        rtfKStr: b"box\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderSingle as i32),
        rtfKStr: b"brdrs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderThick as i32),
        rtfKStr: b"brdrth\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderShadow as i32),
        rtfKStr: b"brdrsh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderDouble as i32),
        rtfKStr: b"brdrdb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderDot as i32),
        rtfKStr: b"brdrdot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderDot as i32),
        rtfKStr: b"brdrdash\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderHair as i32),
        rtfKStr: b"brdrhair\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderWidth as i32),
        rtfKStr: b"brdrw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderColor as i32),
        rtfKStr: b"brdrcf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBorderSpace as i32),
        rtfKStr: b"brsp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfShading as i32),
        rtfKStr: b"shading\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBgPatH as i32),
        rtfKStr: b"bghoriz\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBgPatV as i32),
        rtfKStr: b"bgvert\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfFwdDiagBgPat as i32),
        rtfKStr: b"bgfdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBwdDiagBgPat as i32),
        rtfKStr: b"bgbdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfHatchBgPat as i32),
        rtfKStr: b"bgcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfDiagHatchBgPat as i32),
        rtfKStr: b"bgdcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfDarkBgPatH as i32),
        rtfKStr: b"bgdkhoriz\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfDarkBgPatV as i32),
        rtfKStr: b"bgdkvert\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfFwdDarkBgPat as i32),
        rtfKStr: b"bgdkfdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBwdDarkBgPat as i32),
        rtfKStr: b"bgdkbdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfDarkHatchBgPat as i32),
        rtfKStr: b"bgdkcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfDarkDiagHatchBgPat as i32),
        rtfKStr: b"bgdkdcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBgPatLineColor as i32),
        rtfKStr: b"cfpat\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfBgPatColor as i32),
        rtfKStr: b"cbpat\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfParAttr as i32),
        rtfKMinor: (rtfNestLevel as i32),
        rtfKStr: b"itap\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectDef as i32),
        rtfKStr: b"sectd\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfENoteHere as i32),
        rtfKStr: b"endnhere\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPrtBinFirst as i32),
        rtfKStr: b"binfsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPrtBin as i32),
        rtfKStr: b"binsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectStyleNum as i32),
        rtfKStr: b"ds\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfNoBreak as i32),
        rtfKStr: b"sbknone\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColBreak as i32),
        rtfKStr: b"sbkcol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageBreak as i32),
        rtfKStr: b"sbkpage\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfEvenBreak as i32),
        rtfKStr: b"sbkeven\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfOddBreak as i32),
        rtfKStr: b"sbkodd\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColumns as i32),
        rtfKStr: b"cols\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColumnSpace as i32),
        rtfKStr: b"colsx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColumnNumber as i32),
        rtfKStr: b"colno\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColumnSpRight as i32),
        rtfKStr: b"colsr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColumnWidth as i32),
        rtfKStr: b"colw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfColumnLine as i32),
        rtfKStr: b"linebetcol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLineModulus as i32),
        rtfKStr: b"linemod\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLineDist as i32),
        rtfKStr: b"linex\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLineStarts as i32),
        rtfKStr: b"linestarts\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLineRestart as i32),
        rtfKStr: b"linerestart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLineRestartPg as i32),
        rtfKStr: b"lineppage\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLineCont as i32),
        rtfKStr: b"linecont\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectPageWid as i32),
        rtfKStr: b"pgwsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectPageHt as i32),
        rtfKStr: b"pghsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectMarginLeft as i32),
        rtfKStr: b"marglsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectMarginRight as i32),
        rtfKStr: b"margrsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectMarginTop as i32),
        rtfKStr: b"margtsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectMarginBottom as i32),
        rtfKStr: b"margbsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectMarginGutter as i32),
        rtfKStr: b"guttersxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfSectLandscape as i32),
        rtfKStr: b"lndscpsxn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfTitleSpecial as i32),
        rtfKStr: b"titlepg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfHeaderY as i32),
        rtfKStr: b"headery\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfFooterY as i32),
        rtfKStr: b"footery\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageStarts as i32),
        rtfKStr: b"pgnstarts\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageCont as i32),
        rtfKStr: b"pgncont\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageRestart as i32),
        rtfKStr: b"pgnrestart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumRight as i32),
        rtfKStr: b"pgnx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumTop as i32),
        rtfKStr: b"pgny\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageDecimal as i32),
        rtfKStr: b"pgndec\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageURoman as i32),
        rtfKStr: b"pgnucrm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageLRoman as i32),
        rtfKStr: b"pgnlcrm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageULetter as i32),
        rtfKStr: b"pgnucltr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageLLetter as i32),
        rtfKStr: b"pgnlcltr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumHyphSep as i32),
        rtfKStr: b"pgnhnsh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumSpaceSep as i32),
        rtfKStr: b"pgnhnsp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumColonSep as i32),
        rtfKStr: b"pgnhnsc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumEmdashSep as i32),
        rtfKStr: b"pgnhnsm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfPageNumEndashSep as i32),
        rtfKStr: b"pgnhnsn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfTopVAlign as i32),
        rtfKStr: b"vertalt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfBottomVAlign as i32),
        rtfKStr: b"vertalb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfCenterVAlign as i32),
        rtfKStr: b"vertalc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfJustVAlign as i32),
        rtfKStr: b"vertalj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfRTLSect as i32),
        rtfKStr: b"rtlsect\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfSectAttr as i32),
        rtfKMinor: (rtfLTRSect as i32),
        rtfKStr: b"ltrsect\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfDefTab as i32),
        rtfKStr: b"deftab\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfHyphHotZone as i32),
        rtfKStr: b"hyphhotz\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfHyphConsecLines as i32),
        rtfKStr: b"hyphconsec\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfHyphCaps as i32),
        rtfKStr: b"hyphcaps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfHyphAuto as i32),
        rtfKStr: b"hyphauto\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfLineStart as i32),
        rtfKStr: b"linestart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFracWidth as i32),
        rtfKStr: b"fracwidth\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfMakeBackup as i32),
        rtfKStr: b"makeback\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfMakeBackup as i32),
        rtfKStr: b"makebackup\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRTFDefault as i32),
        rtfKStr: b"defformat\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPSOverlay as i32),
        rtfKStr: b"psover\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfDocTemplate as i32),
        rtfKStr: b"doctemp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfDefLanguage as i32),
        rtfKStr: b"deflang\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFENoteType as i32),
        rtfKStr: b"fet\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteEndSect as i32),
        rtfKStr: b"endnotes\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteEndDoc as i32),
        rtfKStr: b"enddoc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteText as i32),
        rtfKStr: b"ftntj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteBottom as i32),
        rtfKStr: b"ftnbj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteEndSect as i32),
        rtfKStr: b"aendnotes\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteEndDoc as i32),
        rtfKStr: b"aenddoc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteText as i32),
        rtfKStr: b"aftntj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteBottom as i32),
        rtfKStr: b"aftnbj\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteStart as i32),
        rtfKStr: b"ftnstart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteStart as i32),
        rtfKStr: b"aftnstart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteRestartPage as i32),
        rtfKStr: b"ftnrstpg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteRestart as i32),
        rtfKStr: b"ftnrestart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteRestartCont as i32),
        rtfKStr: b"ftnrstcont\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteRestart as i32),
        rtfKStr: b"aftnrestart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteRestartCont as i32),
        rtfKStr: b"aftnrstcont\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteNumArabic as i32),
        rtfKStr: b"ftnnar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteNumLLetter as i32),
        rtfKStr: b"ftnnalc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteNumULetter as i32),
        rtfKStr: b"ftnnauc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteNumLRoman as i32),
        rtfKStr: b"ftnnrlc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteNumURoman as i32),
        rtfKStr: b"ftnnruc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFNoteNumChicago as i32),
        rtfKStr: b"ftnnchi\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteNumArabic as i32),
        rtfKStr: b"aftnnar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteNumLLetter as i32),
        rtfKStr: b"aftnnalc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteNumULetter as i32),
        rtfKStr: b"aftnnauc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteNumLRoman as i32),
        rtfKStr: b"aftnnrlc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteNumURoman as i32),
        rtfKStr: b"aftnnruc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfENoteNumChicago as i32),
        rtfKStr: b"aftnnchi\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPaperWidth as i32),
        rtfKStr: b"paperw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPaperHeight as i32),
        rtfKStr: b"paperh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPaperSize as i32),
        rtfKStr: b"psz\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfLeftMargin as i32),
        rtfKStr: b"margl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRightMargin as i32),
        rtfKStr: b"margr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfTopMargin as i32),
        rtfKStr: b"margt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfBottomMargin as i32),
        rtfKStr: b"margb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFacingPage as i32),
        rtfKStr: b"facingp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfGutterWid as i32),
        rtfKStr: b"gutter\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfMirrorMargin as i32),
        rtfKStr: b"margmirror\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfLandscape as i32),
        rtfKStr: b"landscape\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPageStart as i32),
        rtfKStr: b"pgnstart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfWidowCtrl as i32),
        rtfKStr: b"widowctrl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfLinkStyles as i32),
        rtfKStr: b"linkstyles\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfNoAutoTabIndent as i32),
        rtfKStr: b"notabind\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfWrapSpaces as i32),
        rtfKStr: b"wraptrsp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPrintColorsBlack as i32),
        rtfKStr: b"prcolbl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfNoExtraSpaceRL as i32),
        rtfKStr: b"noextrasprl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfNoColumnBalance as i32),
        rtfKStr: b"nocolbal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfCvtMailMergeQuote as i32),
        rtfKStr: b"cvmme\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfSuppressTopSpace as i32),
        rtfKStr: b"sprstsp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfSuppressPreParSpace as i32),
        rtfKStr: b"sprsspbf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfCombineTblBorders as i32),
        rtfKStr: b"otblrul\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfTranspMetafiles as i32),
        rtfKStr: b"transmf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfSwapBorders as i32),
        rtfKStr: b"swpbdr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfShowHardBreaks as i32),
        rtfKStr: b"brkfrm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFormProtected as i32),
        rtfKStr: b"formprot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfAllProtected as i32),
        rtfKStr: b"allprot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFormShading as i32),
        rtfKStr: b"formshade\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfFormDisplay as i32),
        rtfKStr: b"formdisp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfPrintData as i32),
        rtfKStr: b"printdata\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRevProtected as i32),
        rtfKStr: b"revprot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRevisions as i32),
        rtfKStr: b"revisions\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRevDisplay as i32),
        rtfKStr: b"revprop\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRevBar as i32),
        rtfKStr: b"revbar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfAnnotProtected as i32),
        rtfKStr: b"annotprot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfRTLDoc as i32),
        rtfKStr: b"rtldoc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfLTRDoc as i32),
        rtfKStr: b"ltrdoc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfAnsiCodePage as i32),
        rtfKStr: b"ansicpg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDocAttr as i32),
        rtfKMinor: (rtfUTF8RTF as i32),
        rtfKStr: b"urtf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfStyleAttr as i32),
        rtfKMinor: (rtfAdditive as i32),
        rtfKStr: b"additive\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfStyleAttr as i32),
        rtfKMinor: (rtfBasedOn as i32),
        rtfKStr: b"sbasedon\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfStyleAttr as i32),
        rtfKMinor: (rtfNext as i32),
        rtfKStr: b"snext\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfMacQD as i32),
        rtfKStr: b"macpict\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPMMetafile as i32),
        rtfKStr: b"pmmetafile\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfWinMetafile as i32),
        rtfKStr: b"wmetafile\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfDevIndBitmap as i32),
        rtfKStr: b"dibitmap\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfWinBitmap as i32),
        rtfKStr: b"wbitmap\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfEmfBlip as i32),
        rtfKStr: b"emfblip\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPixelBits as i32),
        rtfKStr: b"wbmbitspixel\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfBitmapPlanes as i32),
        rtfKStr: b"wbmplanes\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfBitmapWid as i32),
        rtfKStr: b"wbmwidthbytes\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicWid as i32),
        rtfKStr: b"picw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicHt as i32),
        rtfKStr: b"pich\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicGoalWid as i32),
        rtfKStr: b"picwgoal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicGoalHt as i32),
        rtfKStr: b"pichgoal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicGoalWid as i32),
        rtfKStr: b"picwGoal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicGoalHt as i32),
        rtfKStr: b"pichGoal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicScaleX as i32),
        rtfKStr: b"picscalex\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicScaleY as i32),
        rtfKStr: b"picscaley\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicScaled as i32),
        rtfKStr: b"picscaled\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicCropTop as i32),
        rtfKStr: b"piccropt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicCropBottom as i32),
        rtfKStr: b"piccropb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicCropLeft as i32),
        rtfKStr: b"piccropl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicCropRight as i32),
        rtfKStr: b"piccropr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicMFHasBitmap as i32),
        rtfKStr: b"picbmp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicMFBitsPerPixel as i32),
        rtfKStr: b"picbpp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPictAttr as i32),
        rtfKMinor: (rtfPicBinary as i32),
        rtfKStr: b"bin\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfNeXTGrAttr as i32),
        rtfKMinor: (rtfNeXTGWidth as i32),
        rtfKStr: b"width\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfNeXTGrAttr as i32),
        rtfKMinor: (rtfNeXTGHeight as i32),
        rtfKStr: b"height\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFontTbl as i32),
        rtfKStr: b"fonttbl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFontAltName as i32),
        rtfKStr: b"falt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfEmbeddedFont as i32),
        rtfKStr: b"fonteb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFontFile as i32),
        rtfKStr: b"fontfile\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFileTbl as i32),
        rtfKStr: b"filetbl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFileInfo as i32),
        rtfKStr: b"file\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfColorTbl as i32),
        rtfKStr: b"colortbl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfStyleSheet as i32),
        rtfKStr: b"stylesheet\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfKeyCode as i32),
        rtfKStr: b"keycode\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfRevisionTbl as i32),
        rtfKStr: b"revtbl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfGenerator as i32),
        rtfKStr: b"generator\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfInfo as i32),
        rtfKStr: b"info\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfITitle as i32),
        rtfKStr: b"title\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfISubject as i32),
        rtfKStr: b"subject\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIAuthor as i32),
        rtfKStr: b"author\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIOperator as i32),
        rtfKStr: b"operator\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIKeywords as i32),
        rtfKStr: b"keywords\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIComment as i32),
        rtfKStr: b"comment\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIVersion as i32),
        rtfKStr: b"version\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIDoccomm as i32),
        rtfKStr: b"doccomm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIVerscomm as i32),
        rtfKStr: b"verscomm\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfNextFile as i32),
        rtfKStr: b"nextfile\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfTemplate as i32),
        rtfKStr: b"template\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFNSep as i32),
        rtfKStr: b"ftnsep\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFNContSep as i32),
        rtfKStr: b"ftnsepc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFNContNotice as i32),
        rtfKStr: b"ftncn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfENSep as i32),
        rtfKStr: b"aftnsep\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfENContSep as i32),
        rtfKStr: b"aftnsepc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfENContNotice as i32),
        rtfKStr: b"aftncn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfPageNumLevel as i32),
        rtfKStr: b"pgnhn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfParNumLevelStyle as i32),
        rtfKStr: b"pnseclvl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfHeader as i32),
        rtfKStr: b"header\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFooter as i32),
        rtfKStr: b"footer\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfHeaderLeft as i32),
        rtfKStr: b"headerl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfHeaderRight as i32),
        rtfKStr: b"headerr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfHeaderFirst as i32),
        rtfKStr: b"headerf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFooterLeft as i32),
        rtfKStr: b"footerl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFooterRight as i32),
        rtfKStr: b"footerr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFooterFirst as i32),
        rtfKStr: b"footerf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfParNumText as i32),
        rtfKStr: b"pntext\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfParNumbering as i32),
        rtfKStr: b"pn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfParNumTextAfter as i32),
        rtfKStr: b"pntxta\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfParNumTextBefore as i32),
        rtfKStr: b"pntxtb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfBookmarkStart as i32),
        rtfKStr: b"bkmkstart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfBookmarkEnd as i32),
        rtfKStr: b"bkmkend\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfPict as i32),
        rtfKStr: b"pict\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObject as i32),
        rtfKStr: b"object\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjClass as i32),
        rtfKStr: b"objclass\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjName as i32),
        rtfKStr: b"objname\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjTime as i32),
        rtfKStr: b"objtime\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjData as i32),
        rtfKStr: b"objdata\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjAlias as i32),
        rtfKStr: b"objalias\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjSection as i32),
        rtfKStr: b"objsect\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjItem as i32),
        rtfKStr: b"objitem\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjTopic as i32),
        rtfKStr: b"objtopic\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfObjResult as i32),
        rtfKStr: b"result\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfDrawObject as i32),
        rtfKStr: b"do\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFootnote as i32),
        rtfKStr: b"footnote\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotRefStart as i32),
        rtfKStr: b"atrfstart\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotRefEnd as i32),
        rtfKStr: b"atrfend\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotID as i32),
        rtfKStr: b"atnid\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotAuthor as i32),
        rtfKStr: b"atnauthor\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotation as i32),
        rtfKStr: b"annotation\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotRef as i32),
        rtfKStr: b"atnref\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotTime as i32),
        rtfKStr: b"atntime\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfAnnotIcon as i32),
        rtfKStr: b"atnicn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfField as i32),
        rtfKStr: b"field\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFieldInst as i32),
        rtfKStr: b"fldinst\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfFieldResult as i32),
        rtfKStr: b"fldrslt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfDataField as i32),
        rtfKStr: b"datafield\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIndex as i32),
        rtfKStr: b"xe\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIndexText as i32),
        rtfKStr: b"txe\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfIndexRange as i32),
        rtfKStr: b"rxe\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfTOC as i32),
        rtfKStr: b"tc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfNeXTGraphic as i32),
        rtfKStr: b"NeXTGraphic\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfNestTableProps as i32),
        rtfKStr: b"nesttableprops\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfNoNestTables as i32),
        rtfKStr: b"nonesttables\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfShpPict as i32),
        rtfKStr: b"shppict\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDestination as i32),
        rtfKMinor: (rtfNonShpPict as i32),
        rtfKStr: b"nonshppict\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFNil as i32),
        rtfKStr: b"fnil\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFRoman as i32),
        rtfKStr: b"froman\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFSwiss as i32),
        rtfKStr: b"fswiss\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFModern as i32),
        rtfKStr: b"fmodern\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFScript as i32),
        rtfKStr: b"fscript\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFDecor as i32),
        rtfKStr: b"fdecor\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFTech as i32),
        rtfKStr: b"ftech\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontFamily as i32),
        rtfKMinor: (rtfFFBidirectional as i32),
        rtfKStr: b"fbidi\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontAttr as i32),
        rtfKMinor: (rtfFontCharSet as i32),
        rtfKStr: b"fcharset\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontAttr as i32),
        rtfKMinor: (rtfFontPitch as i32),
        rtfKStr: b"fprq\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontAttr as i32),
        rtfKMinor: (rtfFontCodePage as i32),
        rtfKStr: b"cpg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontAttr as i32),
        rtfKMinor: (rtfFTypeNil as i32),
        rtfKStr: b"ftnil\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFontAttr as i32),
        rtfKMinor: (rtfFTypeTrueType as i32),
        rtfKStr: b"fttruetype\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileAttr as i32),
        rtfKMinor: (rtfFileNum as i32),
        rtfKStr: b"fid\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileAttr as i32),
        rtfKMinor: (rtfFileRelPath as i32),
        rtfKStr: b"frelative\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileAttr as i32),
        rtfKMinor: (rtfFileOSNum as i32),
        rtfKStr: b"fosnum\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileSource as i32),
        rtfKMinor: (rtfSrcMacintosh as i32),
        rtfKStr: b"fvalidmac\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileSource as i32),
        rtfKMinor: (rtfSrcDOS as i32),
        rtfKStr: b"fvaliddos\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileSource as i32),
        rtfKMinor: (rtfSrcNTFS as i32),
        rtfKStr: b"fvalidntfs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileSource as i32),
        rtfKMinor: (rtfSrcHPFS as i32),
        rtfKStr: b"fvalidhpfs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFileSource as i32),
        rtfKMinor: (rtfSrcNetwork as i32),
        rtfKStr: b"fnetwork\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfColorName as i32),
        rtfKMinor: (rtfRed as i32),
        rtfKStr: b"red\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfColorName as i32),
        rtfKMinor: (rtfGreen as i32),
        rtfKStr: b"green\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfColorName as i32),
        rtfKMinor: (rtfBlue as i32),
        rtfKStr: b"blue\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharSet as i32),
        rtfKMinor: (rtfMacCharSet as i32),
        rtfKStr: b"mac\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharSet as i32),
        rtfKMinor: (rtfAnsiCharSet as i32),
        rtfKStr: b"ansi\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharSet as i32),
        rtfKMinor: (rtfPcCharSet as i32),
        rtfKStr: b"pc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfCharSet as i32),
        rtfKMinor: (rtfPcaCharSet as i32),
        rtfKStr: b"pca\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowDef as i32),
        rtfKStr: b"trowd\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowGapH as i32),
        rtfKStr: b"trgaph\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellPos as i32),
        rtfKStr: b"cellx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfMergeRngFirst as i32),
        rtfKStr: b"clmgf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfMergePrevious as i32),
        rtfKStr: b"clmrg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowLeft as i32),
        rtfKStr: b"trql\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowRight as i32),
        rtfKStr: b"trqr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowCenter as i32),
        rtfKStr: b"trqc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowLeftEdge as i32),
        rtfKStr: b"trleft\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowHt as i32),
        rtfKStr: b"trrh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowHeader as i32),
        rtfKStr: b"trhdr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowKeep as i32),
        rtfKStr: b"trkeep\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRTLRow as i32),
        rtfKStr: b"rtlrow\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfLTRRow as i32),
        rtfKStr: b"ltrrow\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowBordTop as i32),
        rtfKStr: b"trbrdrt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowBordLeft as i32),
        rtfKStr: b"trbrdrl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowBordBottom as i32),
        rtfKStr: b"trbrdrb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowBordRight as i32),
        rtfKStr: b"trbrdrr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowBordHoriz as i32),
        rtfKStr: b"trbrdrh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfRowBordVert as i32),
        rtfKStr: b"trbrdrv\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBordBottom as i32),
        rtfKStr: b"clbrdrb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBordTop as i32),
        rtfKStr: b"clbrdrt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBordLeft as i32),
        rtfKStr: b"clbrdrl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBordRight as i32),
        rtfKStr: b"clbrdrr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellShading as i32),
        rtfKStr: b"clshdng\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBgPatH as i32),
        rtfKStr: b"clbghoriz\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBgPatV as i32),
        rtfKStr: b"clbgvert\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellFwdDiagBgPat as i32),
        rtfKStr: b"clbgfdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBwdDiagBgPat as i32),
        rtfKStr: b"clbgbdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellHatchBgPat as i32),
        rtfKStr: b"clbgcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellDiagHatchBgPat as i32),
        rtfKStr: b"clbgdcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellDarkBgPatH as i32),
        rtfKStr: b"clbgdkhoriz\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellDarkBgPatH as i32),
        rtfKStr: b"clbgdkhor\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellDarkBgPatV as i32),
        rtfKStr: b"clbgdkvert\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellFwdDarkBgPat as i32),
        rtfKStr: b"clbgdkfdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBwdDarkBgPat as i32),
        rtfKStr: b"clbgdkbdiag\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellDarkHatchBgPat as i32),
        rtfKStr: b"clbgdkcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellDarkDiagHatchBgPat as i32),
        rtfKStr: b"clbgdkdcross\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBgPatLineColor as i32),
        rtfKStr: b"clcfpat\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTblAttr as i32),
        rtfKMinor: (rtfCellBgPatColor as i32),
        rtfKStr: b"clcbpat\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFieldAttr as i32),
        rtfKMinor: (rtfFieldDirty as i32),
        rtfKStr: b"flddirty\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFieldAttr as i32),
        rtfKMinor: (rtfFieldEdited as i32),
        rtfKStr: b"fldedit\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFieldAttr as i32),
        rtfKMinor: (rtfFieldLocked as i32),
        rtfKStr: b"fldlock\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFieldAttr as i32),
        rtfKMinor: (rtfFieldPrivate as i32),
        rtfKStr: b"fldpriv\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFieldAttr as i32),
        rtfKMinor: (rtfFieldAlt as i32),
        rtfKStr: b"fldalt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfAbsWid as i32),
        rtfKStr: b"absw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfAbsHt as i32),
        rtfKStr: b"absh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfRPosMargH as i32),
        rtfKStr: b"phmrg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfRPosPageH as i32),
        rtfKStr: b"phpg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfRPosColH as i32),
        rtfKStr: b"phcol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosX as i32),
        rtfKStr: b"posx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosNegX as i32),
        rtfKStr: b"posnegx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosXCenter as i32),
        rtfKStr: b"posxc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosXInside as i32),
        rtfKStr: b"posxi\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosXOutSide as i32),
        rtfKStr: b"posxo\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosXRight as i32),
        rtfKStr: b"posxr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosXLeft as i32),
        rtfKStr: b"posxl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfRPosMargV as i32),
        rtfKStr: b"pvmrg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfRPosPageV as i32),
        rtfKStr: b"pvpg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfRPosParaV as i32),
        rtfKStr: b"pvpara\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosY as i32),
        rtfKStr: b"posy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosNegY as i32),
        rtfKStr: b"posnegy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosYInline as i32),
        rtfKStr: b"posyil\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosYTop as i32),
        rtfKStr: b"posyt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosYCenter as i32),
        rtfKStr: b"posyc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfPosYBottom as i32),
        rtfKStr: b"posyb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfNoWrap as i32),
        rtfKStr: b"nowrap\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfDistFromTextAll as i32),
        rtfKStr: b"dxfrtext\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfDistFromTextX as i32),
        rtfKStr: b"dfrmtxtx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfDistFromTextY as i32),
        rtfKStr: b"dfrmtxty\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfTextDistY as i32),
        rtfKStr: b"dyfrtext\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfDropCapLines as i32),
        rtfKStr: b"dropcapli\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfPosAttr as i32),
        rtfKMinor: (rtfDropCapType as i32),
        rtfKStr: b"dropcapt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjEmb as i32),
        rtfKStr: b"objemb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjLink as i32),
        rtfKStr: b"objlink\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjAutoLink as i32),
        rtfKStr: b"objautlink\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjSubscriber as i32),
        rtfKStr: b"objsub\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjPublisher as i32),
        rtfKStr: b"objpub\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjICEmb as i32),
        rtfKStr: b"objicemb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjLinkSelf as i32),
        rtfKStr: b"linkself\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjLock as i32),
        rtfKStr: b"objlock\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjUpdate as i32),
        rtfKStr: b"objupdate\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjHt as i32),
        rtfKStr: b"objh\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjWid as i32),
        rtfKStr: b"objw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjSetSize as i32),
        rtfKStr: b"objsetsize\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjAlign as i32),
        rtfKStr: b"objalign\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjTransposeY as i32),
        rtfKStr: b"objtransy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjCropTop as i32),
        rtfKStr: b"objcropt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjCropBottom as i32),
        rtfKStr: b"objcropb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjCropLeft as i32),
        rtfKStr: b"objcropl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjCropRight as i32),
        rtfKStr: b"objcropr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjScaleX as i32),
        rtfKStr: b"objscalex\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjScaleY as i32),
        rtfKStr: b"objscaley\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjResRTF as i32),
        rtfKStr: b"rsltrtf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjResPict as i32),
        rtfKStr: b"rsltpict\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjResBitmap as i32),
        rtfKStr: b"rsltbmp\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjResText as i32),
        rtfKStr: b"rslttxt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjResMerge as i32),
        rtfKStr: b"rsltmerge\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjBookmarkPubObj as i32),
        rtfKStr: b"bkmkpub\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfObjAttr as i32),
        rtfKMinor: (rtfObjPubAutoUpdate as i32),
        rtfKStr: b"pubauto\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACBold as i32),
        rtfKStr: b"ab\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACAllCaps as i32),
        rtfKStr: b"caps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACForeColor as i32),
        rtfKStr: b"acf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACSubScript as i32),
        rtfKStr: b"adn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACExpand as i32),
        rtfKStr: b"aexpnd\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACFontNum as i32),
        rtfKStr: b"af\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACFontSize as i32),
        rtfKStr: b"afs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACItalic as i32),
        rtfKStr: b"ai\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACLanguage as i32),
        rtfKStr: b"alang\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACOutline as i32),
        rtfKStr: b"aoutl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACSmallCaps as i32),
        rtfKStr: b"ascaps\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACShadow as i32),
        rtfKStr: b"ashad\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACStrikeThru as i32),
        rtfKStr: b"astrike\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACUnderline as i32),
        rtfKStr: b"aul\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACDotUnderline as i32),
        rtfKStr: b"auld\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACDbUnderline as i32),
        rtfKStr: b"auldb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACNoUnderline as i32),
        rtfKStr: b"aulnone\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACWordUnderline as i32),
        rtfKStr: b"aulw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfACharAttr as i32),
        rtfKMinor: (rtfACSuperScript as i32),
        rtfKStr: b"aup\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfFNoteAttr as i32),
        rtfKMinor: (rtfFNAlt as i32),
        rtfKStr: b"ftnalt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfKeyCodeAttr as i32),
        rtfKMinor: (rtfAltKey as i32),
        rtfKStr: b"alt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfKeyCodeAttr as i32),
        rtfKMinor: (rtfShiftKey as i32),
        rtfKStr: b"shift\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfKeyCodeAttr as i32),
        rtfKMinor: (rtfControlKey as i32),
        rtfKStr: b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfKeyCodeAttr as i32),
        rtfKMinor: (rtfFunctionKey as i32),
        rtfKStr: b"fn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfBookmarkAttr as i32),
        rtfKMinor: (rtfBookmarkFirstCol as i32),
        rtfKStr: b"bkmkcolf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfBookmarkAttr as i32),
        rtfKMinor: (rtfBookmarkLastCol as i32),
        rtfKStr: b"bkmkcoll\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfIndexAttr as i32),
        rtfKMinor: (rtfIndexNumber as i32),
        rtfKStr: b"xef\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfIndexAttr as i32),
        rtfKMinor: (rtfIndexBold as i32),
        rtfKStr: b"bxe\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfIndexAttr as i32),
        rtfKMinor: (rtfIndexItalic as i32),
        rtfKStr: b"ixe\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTOCAttr as i32),
        rtfKMinor: (rtfTOCType as i32),
        rtfKStr: b"tcf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfTOCAttr as i32),
        rtfKMinor: (rtfTOCLevel as i32),
        rtfKStr: b"tcl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLock as i32),
        rtfKStr: b"dolock\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPageRelX as i32),
        rtfKStr: b"doxpage\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawColumnRelX as i32),
        rtfKStr: b"dobxcolumn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawMarginRelX as i32),
        rtfKStr: b"dobxmargin\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPageRelY as i32),
        rtfKStr: b"dobypage\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawColumnRelY as i32),
        rtfKStr: b"dobycolumn\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawMarginRelY as i32),
        rtfKStr: b"dobymargin\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawHeight as i32),
        rtfKStr: b"dobhgt\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawBeginGroup as i32),
        rtfKStr: b"dpgroup\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawGroupCount as i32),
        rtfKStr: b"dpcount\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawEndGroup as i32),
        rtfKStr: b"dpendgroup\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawArc as i32),
        rtfKStr: b"dparc\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawCallout as i32),
        rtfKStr: b"dpcallout\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawEllipse as i32),
        rtfKStr: b"dpellipse\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLine as i32),
        rtfKStr: b"dpline\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPolygon as i32),
        rtfKStr: b"dppolygon\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPolyLine as i32),
        rtfKStr: b"dppolyline\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawRect as i32),
        rtfKStr: b"dprect\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawTextBox as i32),
        rtfKStr: b"dptxbx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawOffsetX as i32),
        rtfKStr: b"dpx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawSizeX as i32),
        rtfKStr: b"dpxsize\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawOffsetY as i32),
        rtfKStr: b"dpy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawSizeY as i32),
        rtfKStr: b"dpysize\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAngle as i32),
        rtfKStr: b"dpcoa\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAccentBar as i32),
        rtfKStr: b"dpcoaccent\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOBestFit as i32),
        rtfKStr: b"dpcobestfit\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOBorder as i32),
        rtfKStr: b"dpcoborder\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAttachAbsDist as i32),
        rtfKStr: b"dpcodabs\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAttachBottom as i32),
        rtfKStr: b"dpcodbottom\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAttachCenter as i32),
        rtfKStr: b"dpcodcenter\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAttachTop as i32),
        rtfKStr: b"dpcodtop\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOLength as i32),
        rtfKStr: b"dpcolength\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCONegXQuadrant as i32),
        rtfKStr: b"dpcominusx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCONegYQuadrant as i32),
        rtfKStr: b"dpcominusy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOOffset as i32),
        rtfKStr: b"dpcooffset\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOAttachSmart as i32),
        rtfKStr: b"dpcosmarta\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCODoubleLine as i32),
        rtfKStr: b"dpcotdouble\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCORightAngle as i32),
        rtfKStr: b"dpcotright\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOSingleLine as i32),
        rtfKStr: b"dpcotsingle\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfCOTripleLine as i32),
        rtfKStr: b"dpcottriple\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawTextBoxMargin as i32),
        rtfKStr: b"dptxbxmar\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawTextBoxText as i32),
        rtfKStr: b"dptxbxtext\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawRoundRect as i32),
        rtfKStr: b"dproundr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPointX as i32),
        rtfKStr: b"dpptx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPointY as i32),
        rtfKStr: b"dppty\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawPolyCount as i32),
        rtfKStr: b"dppolycount\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawArcFlipX as i32),
        rtfKStr: b"dparcflipx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawArcFlipY as i32),
        rtfKStr: b"dparcflipy\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineBlue as i32),
        rtfKStr: b"dplinecob\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineGreen as i32),
        rtfKStr: b"dplinecog\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineRed as i32),
        rtfKStr: b"dplinecor\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLinePalette as i32),
        rtfKStr: b"dplinepal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineDashDot as i32),
        rtfKStr: b"dplinedado\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineDashDotDot as i32),
        rtfKStr: b"dplinedadodo\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineDash as i32),
        rtfKStr: b"dplinedash\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineDot as i32),
        rtfKStr: b"dplinedot\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineGray as i32),
        rtfKStr: b"dplinegray\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineHollow as i32),
        rtfKStr: b"dplinehollow\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineSolid as i32),
        rtfKStr: b"dplinesolid\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawLineWidth as i32),
        rtfKStr: b"dplinew\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawHollowEndArrow as i32),
        rtfKStr: b"dpaendhol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawEndArrowLength as i32),
        rtfKStr: b"dpaendl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawSolidEndArrow as i32),
        rtfKStr: b"dpaendsol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawEndArrowWidth as i32),
        rtfKStr: b"dpaendw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawHollowStartArrow as i32),
        rtfKStr: b"dpastarthol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawStartArrowLength as i32),
        rtfKStr: b"dpastartl\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawSolidStartArrow as i32),
        rtfKStr: b"dpastartsol\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawStartArrowWidth as i32),
        rtfKStr: b"dpastartw\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawBgFillBlue as i32),
        rtfKStr: b"dpfillbgcb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawBgFillGreen as i32),
        rtfKStr: b"dpfillbgcg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawBgFillRed as i32),
        rtfKStr: b"dpfillbgcr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawBgFillPalette as i32),
        rtfKStr: b"dpfillbgpal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawBgFillGray as i32),
        rtfKStr: b"dpfillbggray\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawFgFillBlue as i32),
        rtfKStr: b"dpfillfgcb\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawFgFillGreen as i32),
        rtfKStr: b"dpfillfgcg\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawFgFillRed as i32),
        rtfKStr: b"dpfillfgcr\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawFgFillPalette as i32),
        rtfKStr: b"dpfillfgpal\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawFgFillGray as i32),
        rtfKStr: b"dpfillfggray\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawFillPatIndex as i32),
        rtfKStr: b"dpfillpat\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawShadow as i32),
        rtfKStr: b"dpshadow\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawShadowXOffset as i32),
        rtfKStr: b"dpshadx\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDrawAttr as i32),
        rtfKMinor: (rtfDrawShadowYOffset as i32),
        rtfKStr: b"dpshady\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfVersion as i32),
        rtfKMinor: -(1 as ::core::ffi::c_int),
        rtfKStr: b"rtf\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: (rtfDefFont as i32),
        rtfKMinor: -(1 as ::core::ffi::c_int),
        rtfKStr: b"deff\0" as *const u8 as *const ::core::ffi::c_char,
        rtfKHash: 0 as ::core::ffi::c_int,
    },
    RTFKey {
        rtfKMajor: 0 as ::core::ffi::c_int,
        rtfKMinor: -(1 as ::core::ffi::c_int),
        rtfKStr: ::core::ptr::null::<::core::ffi::c_char>(),
        rtfKHash: 0 as ::core::ffi::c_int,
    },
];

static mut rtfHashTable: [RTFHashTableEntry; 1384] = [tagRTFHashTableEntry {
    count: 0,
    value: ::core::ptr::null::<*mut RTFKey>() as *mut *mut RTFKey,
}; 1384];

// WINE_DEFAULT_DEBUG_CHANNEL(richedit): debug channel declaration, handled by the crate's debug-channel setup.

// Forward declarations of static functions (_RTFGetChar, _RTFGetToken, _RTFGetToken2, GetChar,
// ReadFontTbl, ReadColorTbl, ReadStyleSheet, ReadInfoGroup, ReadPictGroup, ReadObjGroup, Lookup,
// Hash, CharAttr, CharSet, DocAttr, RTFFlushCPOutputBuffer, RTFPutCodePageChar, TextClass,
// ControlClass, DefFont, Destination, SpecialChar, RTFPutUnicodeChar) are prototypes only and are
// not emitted here; the function translations provide them.

#[repr(C)]
pub struct RTFKey {
    pub rtfKMajor: i32,
    pub rtfKMinor: i32,
    pub rtfKStr: *const i8,
    pub rtfKHash: i32,
}

pub type RTFHashTableEntry = tagRTFHashTableEntry;

// rtfKey: defined by c2rust's file-scope data -- not emitted here.
// rtfHashTable is declared as ARRAY_SIZE(rtfKey) * 2 entries. The element count of rtfKey must be
// supplied as RTF_KEY_COUNT by the crate (the length of the rtfKey table in the C source).
// reader.c:1257 `rtfKey[]` has 692 elements including the `{ 0,-1,NULL,0 }` sentinel (= the Rust table length).
pub const RTF_KEY_COUNT: usize = 692;
pub const RTF_HASH_TABLE_LEN: usize = RTF_KEY_COUNT * 2;
#[no_mangle]
pub unsafe extern "C" fn _RTFGetChar(info: *mut RTF_Info) -> ::core::ffi::c_int {
    let mut ch: ::core::ffi::c_int;
    let stream: *mut ME_InStream = (*info).stream;

    if (*stream).dwSize <= (*stream).dwUsed {
        ME_StreamInFill(stream);
        /* if error, it's EOF */
        if (*(*stream).editstream).dwError != 0 {
            return EOF;
        }
        /* if no bytes read, it's EOF */
        if (*stream).dwSize == 0 {
            return EOF;
        }
    }
    let fresh18 = (*stream).dwUsed;
    (*stream).dwUsed = (*stream).dwUsed.wrapping_add(1);
    ch = (*stream).buffer[fresh18 as usize] as ::core::ffi::c_uchar as ::core::ffi::c_int;
    if ch == 0 {
        return ' ' as i32;
    }
    return ch;
}

#[no_mangle]
pub unsafe extern "C" fn RTFSetEditStream(info: *mut RTF_Info, stream: *mut ME_InStream) {
    (*info).stream = stream;
}

unsafe extern "C" fn RTFDestroyAttrs(info: *mut RTF_Info) {
    let mut cp: *mut RTFColor = core::ptr::null_mut();
    let mut fp: *mut RTFFont = core::ptr::null_mut();
    let mut sp: *mut RTFStyle = core::ptr::null_mut();
    let mut eltList: *mut RTFStyleElt = core::ptr::null_mut();
    let mut ep: *mut RTFStyleElt = core::ptr::null_mut();
    while !(*info).fontList.is_null() {
        fp = (*(*info).fontList).rtfNextFont;
        free((*(*info).fontList).rtfFName as *mut core::ffi::c_void);
        free((*info).fontList as *mut core::ffi::c_void);
        (*info).fontList = fp;
    }
    while !(*info).colorList.is_null() {
        cp = (*(*info).colorList).rtfNextColor;
        free((*info).colorList as *mut core::ffi::c_void);
        (*info).colorList = cp;
    }
    while !(*info).styleList.is_null() {
        sp = (*(*info).styleList).rtfNextStyle;
        eltList = (*(*info).styleList).rtfSSEList;
        while !eltList.is_null() {
            ep = (*eltList).rtfNextSE;
            free((*eltList).rtfSEText as *mut core::ffi::c_void);
            free(eltList as *mut core::ffi::c_void);
            eltList = ep;
        }
        free((*(*info).styleList).rtfSName as *mut core::ffi::c_void);
        free((*info).styleList as *mut core::ffi::c_void);
        (*info).styleList = sp;
    }
}

#[no_mangle]
pub unsafe extern "C" fn RTFDestroy(info: *mut RTF_Info) {
	if !(*info).rtfTextBuf.is_null() {
		free((*info).rtfTextBuf as *mut core::ffi::c_void);
		free((*info).pushedTextBuf as *mut core::ffi::c_void);
	}
	RTFDestroyAttrs(info);
	free((*info).cpOutputBuffer as *mut core::ffi::c_void);
	ME_DestroyString((*info).pntext);
	while !(*info).tableDef.is_null() {
		let tableDef: *mut RTFTable = (*info).tableDef;
		(*info).tableDef = (*tableDef).parent;
		free(tableDef as *mut core::ffi::c_void);
	}
}

unsafe extern "C" fn RTFSetClassCallback(
    mut info: *mut RTF_Info,
    mut class: ::core::ffi::c_int,
    mut callback: RTFFuncPtr,
) {
    if class >= 0 && class < (rtfMaxClass as i32) {
        (*info).ccb[class as usize] = callback;
    }
}

unsafe extern "C" fn RTFGetClassCallback(info: *const RTF_Info, class: ::core::ffi::c_int) -> RTFFuncPtr {
    if class >= 0 && class < (rtfMaxClass as i32) {
        return (*info).ccb[class as usize];
    }
    return None;
}

#[no_mangle]
pub unsafe extern "C" fn RTFInit(info: *mut RTF_Info) {
    let mut i: ::core::ffi::c_int;

    if (*info).rtfTextBuf.is_null() {
        (*info).rtfTextBuf = malloc(rtfBufSiz as usize) as *mut ::core::ffi::c_char;
        (*info).pushedTextBuf = malloc(rtfBufSiz as usize) as *mut ::core::ffi::c_char;
        if (*info).rtfTextBuf.is_null() || (*info).pushedTextBuf.is_null() {
            ERR!("Cannot allocate text buffers.\n");
            return;
        }
        let nul: ::core::ffi::c_char = 0;
        *(*info).pushedTextBuf.offset(0 as isize) = nul;
        *(*info).rtfTextBuf.offset(0 as isize) =
            *(*info).pushedTextBuf.offset(0 as isize);
    }

    i = 0 as ::core::ffi::c_int;
    while i < (rtfMaxClass as i32) {
        RTFSetClassCallback(info, i, None);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (rtfMaxDestination as i32) {
        RTFSetDestinationCallback(info, i, None);
        i += 1;
    }

    /* install built-in destination readers */
    RTFSetDestinationCallback(
        info,
        (rtfFontTbl as i32),
        Some(ReadFontTbl as unsafe extern "C" fn(*mut RTF_Info) -> ()),
    );
    RTFSetDestinationCallback(
        info,
        (rtfColorTbl as i32),
        Some(ReadColorTbl as unsafe extern "C" fn(*mut RTF_Info) -> ()),
    );
    RTFSetDestinationCallback(
        info,
        (rtfStyleSheet as i32),
        Some(ReadStyleSheet as unsafe extern "C" fn(*mut RTF_Info) -> ()),
    );
    RTFSetDestinationCallback(
        info,
        (rtfInfo as i32),
        Some(ReadInfoGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
    );
    RTFSetDestinationCallback(
        info,
        (rtfPict as i32),
        Some(ReadPictGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
    );
    RTFSetDestinationCallback(
        info,
        (rtfObject as i32),
        Some(ReadObjGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
    );

    RTFSetReadHook(info, None);

    /* dump old lists if necessary */
    RTFDestroyAttrs(info);

    (*info).ansiCodePage = 1252 as ::core::ffi::c_int; /* Latin-1; actually unused */
    (*info).unicodeLength = 1 as ::core::ffi::c_int; /* \uc1 is the default */
    (*info).codePage = (*info).ansiCodePage;
    (*info).defFont = 0 as ::core::ffi::c_int;

    (*info).rtfClass = -(1 as ::core::ffi::c_int);
    (*info).pushedClass = -(1 as ::core::ffi::c_int);
    (*info).pushedChar = EOF as ::core::ffi::c_int;

    (*info).rtfLineNum = 0 as ::core::ffi::c_int;
    (*info).rtfLinePos = 0 as ::core::ffi::c_int;
    (*info).prevChar = EOF as ::core::ffi::c_int;
    (*info).bumpLine = FALSE as BOOL;

    (*info).dwCPOutputCount = 0 as DWORD;
    if (*info).cpOutputBuffer.is_null() {
        (*info).dwMaxCPOutputCount = 0x1000 as DWORD;
        (*info).cpOutputBuffer =
            malloc((*info).dwMaxCPOutputCount as usize) as *mut ::core::ffi::c_char;
    }

    (*info).tableDef = ::core::ptr::null_mut::<RTFTable>();
    (*info).nestingLevel = 0 as ::core::ffi::c_int;
    (*info).canInheritInTbl = FALSE as BOOL;
    (*info).borderType = 0 as ::core::ffi::c_int;
    (*info).pntext = ::core::ptr::null_mut();

    memset(
        core::ptr::addr_of_mut!((*info).fmt) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<PARAFORMAT2>() as usize,
    );
    (*info).fmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn RTFSetDestinationCallback(mut info: *mut RTF_Info, mut dest: ::core::ffi::c_int, mut callback: RTFFuncPtr) {
    if dest >= 0 && dest < (rtfMaxDestination as i32) {
        (*info).dcb[dest as usize] = callback;
    }
}

unsafe extern "C" fn RTFGetDestinationCallback(info: *const RTF_Info, dest: ::core::ffi::c_int) -> RTFFuncPtr {
    if dest >= 0 && dest < (rtfMaxDestination as i32) {
        return (*info).dcb[dest as usize];
    }
    return None;
}
#[no_mangle]
pub unsafe extern "C" fn RTFRead(info: *mut RTF_Info) {
    while RTFGetToken(info) != (rtfEOF as i32) {
        RTFRouteToken(info);
    }
}
#[no_mangle]
pub unsafe extern "C" fn RTFRouteToken(info: *mut RTF_Info) {
    let mut p: RTFFuncPtr = None;
    if (*info).rtfClass < 0 || (*info).rtfClass >= (rtfMaxClass as i32) {
        ERR!(
            "Unknown class %d: %s (reader malfunction)\n",
            (*info).rtfClass,
            (*info).rtfTextBuf
        );
    }
    if RTFCheckCM(info, (rtfControl as i32), (rtfDestination as i32)) != 0 {
        /* invoke destination-specific callback if there is one */
        p = RTFGetDestinationCallback(info, (*info).rtfMinor);
        if let Some(f) = p {
            f(info);
            return;
        }
    }
    /* invoke class callback if there is one */
    p = RTFGetClassCallback(info, (*info).rtfClass);
    if let Some(f) = p {
        f(info);
    }
}
#[no_mangle]
pub unsafe extern "C" fn RTFSkipGroup(info: *mut RTF_Info) {
    let mut level: ::core::ffi::c_int = 1;
    while RTFGetToken(info) != (rtfEOF as i32) {
        if (*info).rtfClass == (rtfGroup as i32) {
            if (*info).rtfMajor == (rtfBeginGroup as i32) {
                level += 1;
            } else if (*info).rtfMajor == (rtfEndGroup as i32) {
                level -= 1;
                if level < 1 {
                    break;
                }
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn RTFReadGroup(info: *mut RTF_Info) {}

#[no_mangle]
pub unsafe extern "C" fn RTFSetReadHook(info: *mut RTF_Info, f: RTFFuncPtr) {
    (*info).readHook = f;
}

unsafe extern "C" fn RTFGetReadHook(info: *const RTF_Info) -> RTFFuncPtr {
    return (*info).readHook;
}

#[no_mangle]
pub unsafe extern "C" fn RTFGetToken(info: *mut RTF_Info) -> ::core::ffi::c_int {
    let mut p: RTFFuncPtr;

    /* don't try to return anything once EOF is reached */
    if (*info).rtfClass == (rtfEOF as i32) {
        return (rtfEOF as i32);
    }

    loop {
        _RTFGetToken(info);
        p = RTFGetReadHook(info);
        if let Some(f) = p {
            f(info); /* give read hook a look at token */
        }

        /* Silently discard newlines, carriage returns, nulls.  */
        if !((*info).rtfClass == (rtfText as i32)
            && (*info).rtfFormat != (SF_TEXT as i32)
            && ((*info).rtfMajor == '\r' as i32
                || (*info).rtfMajor == '\n' as i32
                || (*info).rtfMajor == '\0' as i32))
        {
            break;
        }
    }
    return (*info).rtfClass;
}

unsafe extern "C" fn RTFUngetToken(info: *mut RTF_Info) {
    if (*info).pushedClass >= 0 {
        /* there's already an ungotten token */
        ERR!("cannot unget two tokens\n");
    }
    if (*info).rtfClass < 0 {
        ERR!("no token to unget\n");
    }
    (*info).pushedClass = (*info).rtfClass;
    (*info).pushedMajor = (*info).rtfMajor;
    (*info).pushedMinor = (*info).rtfMinor;
    (*info).pushedParam = (*info).rtfParam;
    lstrcpyA((*info).pushedTextBuf as LPSTR, (*info).rtfTextBuf as LPCSTR);
    /* The read hook decrements stackTop on rtfEndGroup, so
     * increment the value to compensate for it being decremented
     * twice due to the RTFUngetToken. */
    if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
        (*info).stack[(*info).stackTop as usize].style = (*info).style;
        ME_AddRefStyle((*info).style);
        (*info).stackTop += 1;
    }
}

unsafe extern "C" fn _RTFGetToken(mut info: *mut RTF_Info) {
    if (*info).rtfFormat == (SF_TEXT as i32) {
        (*info).rtfMajor = GetChar(info);
        (*info).rtfMinor = 0;
        (*info).rtfParam = rtfNoParam;
        (*info).rtfTextLen = 0;
        *(*info).rtfTextBuf.offset((*info).rtfTextLen as isize) = '\0' as i32 as ::core::ffi::c_char;
        if (*info).rtfMajor == EOF {
            (*info).rtfClass = (rtfEOF as i32);
        } else {
            (*info).rtfClass = (rtfText as i32);
        }
        return;
    }

    /* first check for pushed token from RTFUngetToken() */

    if (*info).pushedClass >= 0 {
        (*info).rtfClass = (*info).pushedClass;
        (*info).rtfMajor = (*info).pushedMajor;
        (*info).rtfMinor = (*info).pushedMinor;
        (*info).rtfParam = (*info).pushedParam;
        lstrcpyA((*info).rtfTextBuf as LPSTR, (*info).pushedTextBuf as LPCSTR);
        (*info).rtfTextLen = lstrlenA((*info).rtfTextBuf as LPCSTR);
        (*info).pushedClass = -1;
        return;
    }

    /*
     * Beyond this point, no token is ever seen twice, which is
     * important, e.g., for making sure no "}" pops the font stack twice.
     */

    _RTFGetToken2(info);
}
#[no_mangle]
pub unsafe extern "C" fn RTFCharSetToCodePage(mut info: *mut RTF_Info, mut charset: ::core::ffi::c_int) -> ::core::ffi::c_int {
    match (charset) as u32 {
        ANSI_CHARSET => return 1252,
        DEFAULT_CHARSET => return (CP_ACP as i32),
        SYMBOL_CHARSET => return (CP_SYMBOL as i32),
        MAC_CHARSET => return (CP_MACCP as i32),
        SHIFTJIS_CHARSET => return 932,
        HANGEUL_CHARSET => return 949,
        JOHAB_CHARSET => return 1361,
        GB2312_CHARSET => return 936,
        CHINESEBIG5_CHARSET => return 950,
        GREEK_CHARSET => return 1253,
        TURKISH_CHARSET => return 1254,
        VIETNAMESE_CHARSET => return 1258,
        HEBREW_CHARSET => return 1255,
        ARABIC_CHARSET => return 1256,
        BALTIC_CHARSET => return 1257,
        RUSSIAN_CHARSET => return 1251,
        THAI_CHARSET => return 874,
        EASTEUROPE_CHARSET => return 1250,
        OEM_CHARSET => return (CP_OEMCP as i32),
        _ => {
            let mut csi: CHARSETINFO = core::mem::zeroed();
            let mut n: DWORD = charset as DWORD;

            /* FIXME: TranslateCharsetInfo does not work as good as it
             * should, so let's use it only when all else fails */
            if TranslateCharsetInfo(
                core::ptr::addr_of_mut!(n),
                core::ptr::addr_of_mut!(csi),
                TCI_SRCCHARSET,
            ) == 0
            {
                ERR!("unknown charset %d\n", charset);
            } else {
                return csi.ciACP as i32;
            }
        }
    }
    return 0;
}

unsafe extern "C" fn _RTFGetToken2(info: *mut RTF_Info) {
    let mut sign: ::core::ffi::c_int;
    let mut c: ::core::ffi::c_int;

    /* initialize token vars */

    (*info).rtfClass = (rtfUnknown as i32);
    (*info).rtfParam = rtfNoParam;
    (*info).rtfTextLen = 0;
    *(*info).rtfTextBuf.offset((*info).rtfTextLen as isize) = '\0' as i32 as ::core::ffi::c_char;

    /* get first character, which may be a pushback from previous token */

    if (*info).pushedChar != EOF {
        c = (*info).pushedChar;
        let fresh16 = (*info).rtfTextLen;
        (*info).rtfTextLen = (*info).rtfTextLen + 1;
        *(*info).rtfTextBuf.offset(fresh16 as isize) = c as ::core::ffi::c_char;
        *(*info).rtfTextBuf.offset((*info).rtfTextLen as isize) = '\0' as i32 as ::core::ffi::c_char;
        (*info).pushedChar = EOF;
    } else {
        c = GetChar(info);
        if c == EOF {
            (*info).rtfClass = (rtfEOF as i32);
            return;
        }
    }

    if c == '{' as i32 {
        (*info).rtfClass = (rtfGroup as i32);
        (*info).rtfMajor = (rtfBeginGroup as i32);
        return;
    }
    if c == '}' as i32 {
        (*info).rtfClass = (rtfGroup as i32);
        (*info).rtfMajor = (rtfEndGroup as i32);
        return;
    }
    if c != '\\' as i32 {
        /*
         * Two possibilities here:
         * 1) ASCII 9, effectively like \tab control symbol
         * 2) literal text char
         */
        if c == '\t' as i32 {
            /* ASCII 9 */
            (*info).rtfClass = (rtfControl as i32);
            (*info).rtfMajor = (rtfSpecialChar as i32);
            (*info).rtfMinor = (rtfTab as i32);
        } else {
            (*info).rtfClass = (rtfText as i32);
            (*info).rtfMajor = c;
        }
        return;
    }
    c = GetChar(info);
    if c == EOF {
        /* early eof, whoops (class is rtfUnknown) */
        return;
    }
    if isalpha(c) == 0 {
        /*
         * Three possibilities here:
         * 1) hex encoded text char, e.g., \'d5, \'d3
         * 2) special escaped text char, e.g., \{, \}
         * 3) control symbol, e.g., \_, \-, \|, \<10>
         */
        if c == '\'' as i32 {
            /* hex char */
            let mut c2: ::core::ffi::c_int = 0;

            if { c = GetChar(info); c != EOF }
                && { c2 = GetChar(info); c2 != EOF }
                && isxdigit(c) != 0
                && isxdigit(c2) != 0
            {
                (*info).rtfClass = (rtfText as i32);
                (*info).rtfMajor = RTFCharToHex(c as ::core::ffi::c_char)
                    * 16
                    + RTFCharToHex(c2 as ::core::ffi::c_char);
                return;
            }
            /* early eof, whoops */
            (*info).rtfClass = (rtfEOF as i32);
            (*(*(*info).stream).editstream).dwError = -(14 as ::core::ffi::c_int) as DWORD;
            return;
        }

        /* escaped char */
        /*if (index (":{}\\", c) != NULL)*/ /* escaped char */
        if c == ':' as i32 || c == '{' as i32 || c == '}' as i32 || c == '\\' as i32 {
            (*info).rtfClass = (rtfText as i32);
            (*info).rtfMajor = c;
            return;
        }

        /* control symbol */
        Lookup(info, (*info).rtfTextBuf); /* sets class, major, minor */
        return;
    }
    /* control word */
    while isalpha(c) != 0 {
        c = GetChar(info);
        if c == EOF {
            break;
        }
    }

    /*
     * At this point, the control word is all collected, so the
     * major/minor numbers are determined before the parameter
     * (if any) is scanned.  There will be one too many characters
     * in the buffer, though, so fix up before and restore after
     * looking up.
     */

    if c != EOF {
        *(*info).rtfTextBuf.offset(((*info).rtfTextLen - 1) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
    Lookup(info, (*info).rtfTextBuf); /* sets class, major, minor */
    if c != EOF {
        *(*info).rtfTextBuf.offset(((*info).rtfTextLen - 1) as isize) =
            c as ::core::ffi::c_char;
    }

    /*
     * Should be looking at first digit of parameter if there
     * is one, unless it's negative.  In that case, next char
     * is '-', so need to gobble next char, and remember sign.
     */

    sign = 1;
    if c == '-' as i32 {
        sign = -1;
        c = GetChar(info);
    }
    if c != EOF && isdigit(c) != 0 {
        (*info).rtfParam = 0;
        while isdigit(c) != 0 {
            /* gobble parameter */
            (*info).rtfParam = (*info).rtfParam * 10 + c - '0' as i32;
            c = GetChar(info);
            if c == EOF {
                break;
            }
        }
        (*info).rtfParam *= sign;
    }
    /*
     * If control symbol delimiter was a blank, gobble it.
     * Otherwise the character is first char of next token, so
     * push it back for next call.  In either case, delete the
     * delimiter from the token buffer.
     */
    if c != EOF {
        if c != ' ' as i32 {
            (*info).pushedChar = c;
        }
        (*info).rtfTextLen -= 1;
        *(*info).rtfTextBuf.offset((*info).rtfTextLen as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}

unsafe extern "C" fn GetChar(mut info: *mut RTF_Info) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_int = 0;
    let mut oldBumpLine: BOOL = 0;
    c = _RTFGetChar(info);
    if c != EOF {
        let fresh17 = (*info).rtfTextLen;
        (*info).rtfTextLen = (*info).rtfTextLen + 1;
        *(*info).rtfTextBuf.offset(fresh17 as isize) = c as ::core::ffi::c_char;
        *(*info).rtfTextBuf.offset((*info).rtfTextLen as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
    if (*info).prevChar == EOF {
        (*info).bumpLine = TRUE as BOOL;
    }
    oldBumpLine = (*info).bumpLine;
    (*info).bumpLine = FALSE as BOOL;
    if c == '\r' as i32 {
        (*info).bumpLine = TRUE as BOOL;
    } else if c == '\n' as i32 {
        (*info).bumpLine = TRUE as BOOL;
        if (*info).prevChar == '\r' as i32 {
            oldBumpLine = FALSE as BOOL;
        }
    }
    (*info).rtfLinePos += 1;
    if oldBumpLine != 0 {
        (*info).rtfLineNum += 1;
        (*info).rtfLinePos = 1 as ::core::ffi::c_int;
    }
    (*info).prevChar = c;
    return c;
}

unsafe extern "C" fn ReadFontTbl(mut info: *mut RTF_Info) {
    let mut fp: *mut RTFFont = core::ptr::null_mut::<RTFFont>();
    let mut buf: [::core::ffi::c_char; 1024] = [0 as ::core::ffi::c_char; 1024];
    let mut bp: *mut ::core::ffi::c_char = core::ptr::null_mut::<::core::ffi::c_char>();
    let mut old: ::core::ffi::c_int = -1;

    loop {
        RTFGetToken(info);
        if (*info).rtfClass == (rtfEOF as i32) {
            break;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            break;
        }
        if old < 0 {
            if RTFCheckCMM(info, (rtfControl as i32), (rtfCharAttr as i32), (rtfFontNum as i32)) != 0 {
                old = 1;
            } else if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
                old = 0;
            } else {
                ERR!("cannot determine format\n");
            }
        }
        if old == 0 {
            if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) == 0 {
                ERR!("missing \"{\"\n");
            }
            RTFGetToken(info);
            if (*info).rtfClass == (rtfEOF as i32) {
                break;
            }
        }
        fp = malloc(core::mem::size_of::<RTFFont>() as size_t) as *mut RTFFont;
        if fp.is_null() {
            ERR!("cannot allocate font entry\n");
            break;
        }

        (*fp).rtfNextFont = (*info).fontList;
        (*info).fontList = fp;

        (*fp).rtfFName = core::ptr::null_mut::<::core::ffi::c_char>();
        (*fp).rtfFAltName = core::ptr::null_mut::<::core::ffi::c_char>();
        (*fp).rtfFNum = -1;
        (*fp).rtfFFamily = (FF_DONTCARE as i32);
        (*fp).rtfFCharSet = (DEFAULT_CHARSET as i32);
        (*fp).rtfFPitch = (DEFAULT_PITCH as i32);
        (*fp).rtfFType = 0;
        (*fp).rtfFCodePage = (CP_ACP as i32);

        while (*info).rtfClass != (rtfEOF as i32)
            && RTFCheckCM(info, (rtfText as i32), ';' as i32) == 0
            && RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) == 0
        {
            if (*info).rtfClass == (rtfControl as i32) {
                match ((*info).rtfMajor) as u32 {
                    rtfFontFamily => {
                        (*fp).rtfFFamily = (*info).rtfMinor;
                    }
                    rtfCharAttr => match ((*info).rtfMinor) as u32 {
                        rtfFontNum => {
                            (*fp).rtfFNum = (*info).rtfParam;
                        }
                        _ => {}
                    },
                    rtfFontAttr => match ((*info).rtfMinor) as u32 {
                        rtfFontCharSet => {
                            (*fp).rtfFCharSet = (*info).rtfParam;
                            if (*fp).rtfFCodePage == 0 {
                                (*fp).rtfFCodePage =
                                    RTFCharSetToCodePage(info, (*info).rtfParam);
                            }
                        }
                        rtfFontPitch => {
                            (*fp).rtfFPitch = (*info).rtfParam;
                        }
                        rtfFontCodePage => {
                            (*fp).rtfFCodePage = (*info).rtfParam;
                        }
                        rtfFTypeNil | rtfFTypeTrueType => {
                            (*fp).rtfFType = (*info).rtfParam;
                        }
                        _ => {}
                    },
                    _ => {
                        WARN!("unknown token \"%s\"\n", (*info).rtfTextBuf);
                    }
                }
            } else if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
                RTFSkipGroup(info);
            } else if (*info).rtfClass == (rtfText as i32) {
                bp = core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char;
                while (*info).rtfClass == (rtfText as i32)
                    && RTFCheckCM(info, (rtfText as i32), ';' as i32) == 0
                {
                    *bp = (*info).rtfMajor as ::core::ffi::c_char;
                    bp = bp.offset(1);
                    RTFGetToken(info);
                }

                if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
                    RTFUngetToken(info);
                }
                *bp = 0 as ::core::ffi::c_char;
                (*fp).rtfFName = strdup(
                    core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char
                );
                if (*fp).rtfFName.is_null() {
                    ERR!("cannot allocate font name\n");
                }
                continue;
            } else {
                WARN!("unknown token \"%s\"\n", (*info).rtfTextBuf);
            }
            RTFGetToken(info);
            if (*info).rtfClass == (rtfEOF as i32) {
                break;
            }
        }
        if (*info).rtfClass == (rtfEOF as i32) {
            break;
        }
        if old == 0 {
            RTFGetToken(info);
            if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) == 0 {
                ERR!("missing \"}\"\n");
            }
            if (*info).rtfClass == (rtfEOF as i32) {
                break;
            }
        }

        if (*fp).rtfFNum == (*info).defFont {
            if (*info).ansiCodePage != (CP_UTF8 as i32) {
                (*info).codePage = (*fp).rtfFCodePage;
            }
        }
    }
    if fp.is_null() || (*fp).rtfFNum == -1 {
        ERR!("missing font number\n");
    }

    RTFRouteToken(info);

    (*info).rtfClass = (rtfControl as i32);
    (*info).rtfMajor = (rtfCharAttr as i32);
    (*info).rtfMinor = (rtfFontNum as i32);
    (*info).rtfParam = (*info).defFont;
    lstrcpyA((*info).rtfTextBuf as LPSTR, b"f\0" as *const u8 as LPCSTR);
    RTFUngetToken(info);
}

unsafe extern "C" fn ReadColorTbl(mut info: *mut RTF_Info) {
    let mut cp: *mut RTFColor = core::ptr::null_mut::<RTFColor>();
    let mut cnum: core::ffi::c_int = 0;
    let mut group_level: core::ffi::c_int = 1;

    loop {
        RTFGetToken(info);
        if (*info).rtfClass == (rtfEOF as i32) {
            break;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            group_level -= 1;
            if group_level == 0 {
                break;
            }
            continue;
        } else if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
            group_level += 1;
            continue;
        }

        cp = malloc(core::mem::size_of::<RTFColor>()) as *mut RTFColor;
        if cp.is_null() {
            ERR!("cannot allocate color entry\n");
            break;
        }
        let fresh_cnum = cnum;
        cnum = cnum + 1;
        (*cp).rtfCNum = fresh_cnum;
        (*cp).rtfNextColor = (*info).colorList;
        (*info).colorList = cp;
        if RTFCheckCM(info, (rtfControl as i32), (rtfColorName as i32)) == 0 {
            (*cp).rtfCBlue = -1;
            (*cp).rtfCGreen = (*cp).rtfCBlue;
            (*cp).rtfCRed = (*cp).rtfCGreen;
        } else {
            (*cp).rtfCBlue = 0;
            (*cp).rtfCGreen = (*cp).rtfCBlue;
            (*cp).rtfCRed = (*cp).rtfCGreen;
            loop {
                match ((*info).rtfMinor) as u32 {
                    rtfRed => {
                        (*cp).rtfCRed = (*info).rtfParam & 0xFF;
                    }
                    rtfGreen => {
                        (*cp).rtfCGreen = (*info).rtfParam & 0xFF;
                    }
                    rtfBlue => {
                        (*cp).rtfCBlue = (*info).rtfParam & 0xFF;
                    }
                    _ => {}
                }
                RTFGetToken(info);
                if !(RTFCheckCM(info, (rtfControl as i32), (rtfColorName as i32)) != 0) {
                    break;
                }
            }
        }
        if (*info).rtfClass == (rtfEOF as i32) {
            break;
        }
        if RTFCheckCM(info, (rtfText as i32), ';' as i32) == 0 {
            ERR!("malformed entry\n");
        }
    }
    RTFRouteToken(info); /* feed "}" back to router */
}

unsafe extern "C" fn ReadStyleSheet(info: *mut RTF_Info) {
    let mut sp: *mut RTFStyle = core::ptr::null_mut();
    let mut sep: *mut RTFStyleElt = core::ptr::null_mut();
    let mut sepLast: *mut RTFStyleElt = core::ptr::null_mut();
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut bp: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut real_style: ::core::ffi::c_int;

    loop {
        RTFGetToken(info);
        if (*info).rtfClass == (rtfEOF as i32) {
            break;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            break;
        }
        sp = malloc(core::mem::size_of::<RTFStyle>() as usize) as *mut RTFStyle;
        if sp.is_null() {
            ERR!("cannot allocate stylesheet entry\n");
            break;
        }
        (*sp).rtfSName = core::ptr::null_mut();
        (*sp).rtfSNum = -1;
        (*sp).rtfSType = (rtfParStyle as i32);
        (*sp).rtfSAdditive = 0;
        (*sp).rtfSBasedOn = (rtfNoStyleNum as i32);
        (*sp).rtfSNextPar = -1;
        sepLast = core::ptr::null_mut();
        (*sp).rtfSSEList = sepLast;
        (*sp).rtfNextStyle = (*info).styleList;
        (*sp).rtfExpanding = 0;
        (*info).styleList = sp;
        if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) == 0 {
            ERR!("missing \"{\"\n");
        }
        real_style = (TRUE as i32);
        loop {
            RTFGetToken(info);
            if (*info).rtfClass == (rtfEOF as i32)
                || RTFCheckCM(info, (rtfText as i32), ';' as i32) != 0
            {
                break;
            }
            if (*info).rtfClass == (rtfControl as i32) {
                if RTFCheckMM(info, (rtfSpecialChar as i32), (rtfOptDest as i32)) != 0 {
                    RTFGetToken(info);
                    ERR!("skipping optional destination\n");
                    RTFSkipGroup(info);
                    (*info).rtfClass = (rtfGroup as i32);
                    (*info).rtfMajor = (rtfEndGroup as i32);
                    real_style = (FALSE as i32);
                    break; /* ignore "\*" */
                }
                if RTFCheckMM(info, (rtfParAttr as i32), (rtfStyleNum as i32)) != 0 {
                    (*sp).rtfSNum = (*info).rtfParam;
                    (*sp).rtfSType = (rtfParStyle as i32);
                    continue;
                }
                if RTFCheckMM(info, (rtfCharAttr as i32), (rtfCharStyleNum as i32)) != 0 {
                    (*sp).rtfSNum = (*info).rtfParam;
                    (*sp).rtfSType = (rtfCharStyle as i32);
                    continue;
                }
                if RTFCheckMM(info, (rtfSectAttr as i32), (rtfSectStyleNum as i32)) != 0 {
                    (*sp).rtfSNum = (*info).rtfParam;
                    (*sp).rtfSType = (rtfSectStyle as i32);
                    continue;
                }
                if RTFCheckMM(info, (rtfStyleAttr as i32), (rtfBasedOn as i32)) != 0 {
                    (*sp).rtfSBasedOn = (*info).rtfParam;
                    continue;
                }
                if RTFCheckMM(info, (rtfStyleAttr as i32), (rtfAdditive as i32)) != 0 {
                    (*sp).rtfSAdditive = 1;
                    continue;
                }
                if RTFCheckMM(info, (rtfStyleAttr as i32), (rtfNext as i32)) != 0 {
                    (*sp).rtfSNextPar = (*info).rtfParam;
                    continue;
                }
                sep = malloc(core::mem::size_of::<RTFStyleElt>() as usize)
                    as *mut RTFStyleElt;
                if sep.is_null() {
                    ERR!("cannot allocate style element\n");
                    break;
                }
                (*sep).rtfSEClass = (*info).rtfClass;
                (*sep).rtfSEMajor = (*info).rtfMajor;
                (*sep).rtfSEMinor = (*info).rtfMinor;
                (*sep).rtfSEParam = (*info).rtfParam;
                (*sep).rtfSEText = strdup((*info).rtfTextBuf);
                if (*sep).rtfSEText.is_null() {
                    ERR!("cannot allocate style element text\n");
                }
                if sepLast.is_null() {
                    (*sp).rtfSSEList = sep; /* first element */
                } else {
                    /* add to end */
                    (*sepLast).rtfNextSE = sep;
                }
                (*sep).rtfNextSE = core::ptr::null_mut();
                sepLast = sep;
            } else if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
                /*
                 * This passes over "{\*\keycode ... }, among
                 * other things. A temporary (perhaps) hack.
                 */
                ERR!("skipping begin\n");
                RTFSkipGroup(info);
                continue;
            } else if (*info).rtfClass == (rtfText as i32) {
                /* style name */
                bp = core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char;
                while (*info).rtfClass == (rtfText as i32) {
                    if (*info).rtfMajor == ';' as i32 {
                        /* put back for "for" loop */
                        RTFUngetToken(info);
                        break;
                    }
                    *bp = (*info).rtfMajor as ::core::ffi::c_char;
                    bp = bp.add(1);
                    RTFGetToken(info);
                }
                *bp = 0 as ::core::ffi::c_char;
                (*sp).rtfSName =
                    strdup(core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char);
                if (*sp).rtfSName.is_null() {
                    ERR!("cannot allocate style name\n");
                }
            } else {
                /* unrecognized */
                /* ignore token but announce it */
                WARN!("unknown token \"%s\"\n", (*info).rtfTextBuf);
            }
        }
        if real_style != 0 {
            RTFGetToken(info);
            if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) == 0 {
                ERR!("missing \"}\"\n");
            }
            /*
             * Check over the style structure.  A name is a must.
             * If no style number was specified, check whether it's the
             * Normal style (in which case it's given style number
             * rtfNormalStyleNum).  Note that some "normal" style names
             * just begin with "Normal" and can have other stuff following,
             * e.g., "Normal,Times 10 point".  Ugh.
             *
             * Some German RTF writers use "Standard" instead of "Normal".
             */
            if (*sp).rtfSName.is_null() {
                ERR!("missing style name\n");
            }
            if (*sp).rtfSNum < 0 {
                if strncmp(
                    core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char,
                    b"Normal\0".as_ptr() as *const ::core::ffi::c_char,
                    6 as usize,
                ) != 0
                    && strncmp(
                        core::ptr::addr_of_mut!(buf) as *mut ::core::ffi::c_char,
                        b"Standard\0".as_ptr() as *const ::core::ffi::c_char,
                        8 as usize,
                    ) != 0
                {
                    ERR!("missing style number\n");
                }
                (*sp).rtfSNum = (rtfNormalStyleNum as i32);
            }
            if (*sp).rtfSNextPar == -1 {
                /* if \snext not given, */
                (*sp).rtfSNextPar = (*sp).rtfSNum; /* next is itself */
            }
        }
        /* otherwise we're just dealing with fake end group from skipped group */
    }
    RTFRouteToken(info); /* feed "}" back to router */
}

unsafe extern "C" fn ReadInfoGroup(info: *mut RTF_Info) {
    RTFSkipGroup(info);
    RTFRouteToken(info); /* feed "}" back to router */
}

unsafe extern "C" fn ReadPictGroup(info: *mut RTF_Info) {
    RTFSkipGroup(info);
    RTFRouteToken(info); /* feed "}" back to router */
}

unsafe extern "C" fn ReadObjGroup(info: *mut RTF_Info) {
    RTFSkipGroup(info);
    RTFRouteToken(info); /* feed "}" back to router */
}
#[no_mangle]
pub unsafe extern "C" fn RTFGetFont(info: *const RTF_Info, num: ::core::ffi::c_int) -> *mut RTFFont {
    let mut f: *mut RTFFont = core::ptr::null_mut();

    if num == -1 {
        return (*info).fontList;
    }
    f = (*info).fontList;
    while !f.is_null() {
        if (*f).rtfFNum == num {
            break;
        }
        f = (*f).rtfNextFont;
    }
    return f; /* NULL if not found */
}

#[no_mangle]
pub unsafe extern "C" fn RTFGetColor(info: *const RTF_Info, num: ::core::ffi::c_int) -> *mut RTFColor {
    let mut c: *mut RTFColor;

    if num == -1 {
        return (*info).colorList;
    }
    c = (*info).colorList;
    while !c.is_null() {
        if (*c).rtfCNum == num {
            break;
        }
        c = (*c).rtfNextColor;
    }
    return c; /* NULL if not found */
}
#[no_mangle]
pub unsafe extern "C" fn LookupInit() {
    let mut rp: *mut RTFKey = core::ptr::null_mut::<RTFKey>();
    memset(
        core::ptr::addr_of_mut!(rtfHashTable) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<RTFHashTableEntry>().wrapping_mul((ARRAY_SIZE!(rtfKey)) as _).wrapping_mul(2),
    );
    rp = core::ptr::addr_of_mut!(rtfKey) as *mut RTFKey;
    while !(*rp).rtfKStr.is_null() {
        let mut index: i32 = 0;
        (*rp).rtfKHash = Hash((*rp).rtfKStr);
        index = ((*rp).rtfKHash as usize).wrapping_rem(
            (ARRAY_SIZE!(rtfKey).wrapping_mul(2)) as _,
        ) as i32;
        rtfHashTable[index as usize].value = realloc(
            rtfHashTable[index as usize].value as *mut core::ffi::c_void,
            (core::mem::size_of::<*mut RTFKey>()).wrapping_mul(
                (rtfHashTable[index as usize].count + 1) as usize,
            ),
        ) as *mut *mut RTFKey;
        let fresh25 = rtfHashTable[index as usize].count;
        rtfHashTable[index as usize].count = rtfHashTable[index as usize].count + 1;
        *rtfHashTable[index as usize].value.offset(fresh25 as isize) = rp;
        rp = rp.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn LookupCleanup() {
    let mut i: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(rtfKey) as usize * 2 as usize {
        free(rtfHashTable[i as usize].value as *mut ::core::ffi::c_void);
        rtfHashTable[i as usize].value = core::ptr::null_mut();
        rtfHashTable[i as usize].count = 0 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn Lookup(info: *mut RTF_Info, mut s: *mut ::core::ffi::c_char) {
    let mut rp: *mut RTFKey = ::core::ptr::null_mut::<RTFKey>();
    let mut hash: ::core::ffi::c_int = 0;
    let mut entry: *mut RTFHashTableEntry = ::core::ptr::null_mut::<RTFHashTableEntry>();
    let mut i: ::core::ffi::c_int = 0;
    s = s.offset(1);
    hash = Hash(s);
    entry = (&raw mut rtfHashTable as *mut RTFHashTableEntry).offset(
        (hash as usize).wrapping_rem(ARRAY_SIZE!(rtfKey) as usize * 2 as usize)
            as isize,
    ) as *mut RTFHashTableEntry;
    i = 0;
    while i < (*entry).count {
        rp = *(*entry).value.offset(i as isize);
        if hash == (*rp).rtfKHash
            && strcmp(s, (*rp).rtfKStr) == 0
        {
            (*info).rtfClass = (rtfControl as i32);
            (*info).rtfMajor = (*rp).rtfKMajor;
            (*info).rtfMinor = (*rp).rtfKMinor;
            return;
        }
        i += 1;
    }
    (*info).rtfClass = (rtfUnknown as i32);
}

unsafe extern "C" fn Hash(mut s: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_char;
    let mut val: ::core::ffi::c_int = 0;
    loop {
        let fresh19 = s;
        s = s.offset(1);
        c = *fresh19;
        if !(c as ::core::ffi::c_int != '\0' as i32) {
            break;
        }
        val += c as ::core::ffi::c_int;
    }
    return val;
}
#[no_mangle]
pub unsafe extern "C" fn RTFCheckCM(info: *const RTF_Info, class: ::core::ffi::c_int, major: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((*info).rtfClass == class && (*info).rtfMajor == major) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn RTFCheckCMM(info: *const RTF_Info, class: ::core::ffi::c_int, major: ::core::ffi::c_int, minor: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((*info).rtfClass == class && (*info).rtfMajor == major && (*info).rtfMinor == minor)
        as core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn RTFCheckMM(info: *const RTF_Info, major: ::core::ffi::c_int, minor: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ((*info).rtfMajor == major && (*info).rtfMinor == minor) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn RTFCharToHex(mut c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if isupper(c as ::core::ffi::c_int) != 0 {
        c = tolower(c as ::core::ffi::c_int) as ::core::ffi::c_char;
    }
    if isdigit(c as ::core::ffi::c_int) != 0 {
        return c as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
    }
    return c as ::core::ffi::c_int - 'a' as ::core::ffi::c_int + 10;
}

#[no_mangle]
pub unsafe extern "C" fn WriterInit(info: *mut RTF_Info) {}
#[no_mangle]
pub unsafe extern "C" fn BeginFile(info: *mut RTF_Info) -> ::core::ffi::c_int {
    RTFSetClassCallback(info, (rtfText as i32), Some(TextClass as unsafe extern "C" fn(*mut RTF_Info)));
    RTFSetClassCallback(info, (rtfControl as i32), Some(ControlClass as unsafe extern "C" fn(*mut RTF_Info)));

    return 1;
}

unsafe extern "C" fn TextClass(info: *mut RTF_Info) {
    RTFPutCodePageChar(info, (*info).rtfMajor);
}

unsafe extern "C" fn ControlClass(mut info: *mut RTF_Info) {
    match ((*info).rtfMajor) as u32 {
        rtfCharAttr => {
            CharAttr(info);
            ME_RTFCharAttrHook(info as *mut _RTF_Info);
        }
        rtfParAttr => {
            ME_RTFParAttrHook(info as *mut _RTF_Info);
        }
        rtfTblAttr => {
            ME_RTFTblAttrHook(info as *mut _RTF_Info);
        }
        rtfCharSet => {
            CharSet(info);
        }
        rtfDefFont => {
            DefFont(info);
        }
        rtfDestination => {
            Destination(info);
        }
        rtfDocAttr => {
            DocAttr(info);
        }
        rtfSpecialChar => {
            SpecialChar(info);
            ME_RTFSpecialCharHook(info as *mut _RTF_Info);
        }
        _ => {}
    }
}

unsafe extern "C" fn CharAttr(info: *mut RTF_Info) {
    let mut font: *mut RTFFont = core::ptr::null_mut();

    match ((*info).rtfMinor) as u32 {
        rtfFontNum => {
            font = RTFGetFont(info, (*info).rtfParam);
            if !font.is_null() {
                if (*info).ansiCodePage != (CP_UTF8 as i32) && (*info).codePage != (*font).rtfFCodePage {
                    RTFFlushOutputBuffer(info);
                    (*info).codePage = (*font).rtfFCodePage;
                }
            } else {
                ERR!("unknown font %d\n", (*info).rtfParam);
            }
        }
        rtfUnicodeLength => {
            (*info).unicodeLength = (*info).rtfParam;
        }
        _ => {}
    }
}

unsafe extern "C" fn CharSet(info: *mut RTF_Info) {
    if (*info).ansiCodePage == (CP_UTF8 as i32) {
        return;
    }

    match ((*info).rtfMinor) as u32 {
        rtfAnsiCharSet => {
            (*info).ansiCodePage = 1252; /* Latin-1 */
        }
        rtfMacCharSet => {
            (*info).ansiCodePage = 10000; /* MacRoman */
        }
        rtfPcCharSet => {
            (*info).ansiCodePage = 437;
        }
        rtfPcaCharSet => {
            (*info).ansiCodePage = 850;
        }
        _ => {}
    }
}

unsafe extern "C" fn Destination(mut info: *mut RTF_Info) {
    if RTFGetDestinationCallback(info, (*info).rtfMinor).is_none() {
        RTFSkipGroup(info);
    }
}

unsafe extern "C" fn DefFont(mut info: *mut RTF_Info) {
    // TRACE("%d\n", info->rtfParam) elided: the C source has no trace call here.
    (*info).defFont = (*info).rtfParam;
}

unsafe extern "C" fn DocAttr(info: *mut RTF_Info) {
    match ((*info).rtfMinor) as u32 {
        rtfAnsiCodePage => {
            (*info).ansiCodePage = (*info).rtfParam;
            (*info).codePage = (*info).ansiCodePage;
        }
        rtfUTF8RTF => {
            (*info).ansiCodePage = (CP_UTF8 as i32);
            (*info).codePage = (*info).ansiCodePage;
        }
        _ => {}
    }
}

unsafe extern "C" fn SpecialChar(mut info: *mut RTF_Info) {
    match ((*info).rtfMinor) as u32 {
        rtfOptDest => {
            /* the next token determines destination, if it's unknown, skip the group */
            /* this way we filter out the garbage coming from unknown destinations */
            RTFGetToken(info);
            if (*info).rtfClass != (rtfDestination as i32) {
                RTFSkipGroup(info);
            } else {
                RTFRouteToken(info); /* "\*" is ignored with known destinations */
            }
        }
        rtfUnicode => {
            let mut i: ::core::ffi::c_int = 0;

            RTFPutUnicodeChar(info, (*info).rtfParam);

            /* After \u we must skip number of character tokens set by \ucN */
            i = 0;
            while i < (*info).unicodeLength {
                RTFGetToken(info);
                if (*info).rtfClass != (rtfText as i32) {
                    ERR!(
                        "The token behind \\u is not text, but (%d,%d,%d)\n",
                        (*info).rtfClass,
                        (*info).rtfMajor,
                        (*info).rtfMinor
                    );
                    RTFUngetToken(info);
                    break;
                } else {
                    i += 1;
                }
            }
        }
        rtfLine => {
            RTFFlushOutputBuffer(info);
            ME_InsertEndRowFromCursor((*info).editor, 0);
        }
        rtfPage | rtfSect | rtfPar => {
            RTFFlushOutputBuffer(info);
            let pntext = (*info).pntext;
            if ((*info).fmt.dwMask & PFM_NUMBERING as DWORD) != 0 && pntext.is_null() {
                (*info).fmt.wNumbering = 0;
            }
            if !pntext.is_null() && (*pntext).nLen != 0 && *(*pntext).szData.add((*pntext).nLen as usize - 1) == '\t' as WCHAR {
                (*pntext).nLen -= 1;
                *(*pntext).szData.add((*pntext).nLen as usize) = 0;
                if ((*info).fmt.dwMask & PFM_NUMBERINGTAB as DWORD) != 0 && (*info).fmt.wNumberingTab == 0 {
                    (*info).fmt.wNumberingTab = lDefaultTab as WORD;
                }
            }
            editor_set_selection_para_fmt((*info).editor, core::ptr::addr_of_mut!((*info).fmt));
            let para: *mut ME_Paragraph = (*(*info).editor).pCursors.read().para;
            memset(
                core::ptr::addr_of_mut!((*info).fmt) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<PARAFORMAT2>() as size_t,
            );
            (*info).fmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
            RTFPutUnicodeChar(info, '\r' as i32);
            if (*(*info).editor).bEmulateVersion10() != 0 {
                RTFPutUnicodeChar(info, '\n' as i32);
            }
            if !(*info).pntext.is_null() {
                if (*(*info).pntext).nLen != 0 && (*para).fmt.wNumbering != 0 {
                    para_num_clear(&raw mut (*para).para_num);
                    (*para).para_num.text = (*info).pntext;
                    (*info).pntext = ::core::ptr::null_mut();
                    para_mark_rewrap((*info).editor, para);
                }
                ME_DestroyString((*info).pntext);
                (*info).pntext = ::core::ptr::null_mut();
            }
        }
        rtfNoBrkSpace => {
            RTFPutUnicodeChar(info, 0x00A0);
        }
        rtfTab => {
            RTFPutUnicodeChar(info, '\t' as i32);
        }
        rtfNoBrkHyphen => {
            RTFPutUnicodeChar(info, 0x2011);
        }
        rtfBullet => {
            RTFPutUnicodeChar(info, 0x2022);
        }
        rtfEmDash => {
            RTFPutUnicodeChar(info, 0x2014);
        }
        rtfEnDash => {
            RTFPutUnicodeChar(info, 0x2013);
        }
        rtfEmSpace => {
            RTFPutUnicodeChar(info, ' ' as i32);
        }
        rtfEnSpace => {
            RTFPutUnicodeChar(info, ' ' as i32);
        }
        rtfLQuote => {
            RTFPutUnicodeChar(info, 0x2018);
        }
        rtfRQuote => {
            RTFPutUnicodeChar(info, 0x2019);
        }
        rtfLDblQuote => {
            RTFPutUnicodeChar(info, 0x201C);
        }
        rtfRDblQuote => {
            RTFPutUnicodeChar(info, 0x201D);
        }
        rtfLTRMark => {
            RTFPutUnicodeChar(info, 0x200E);
        }
        rtfRTLMark => {
            RTFPutUnicodeChar(info, 0x200F);
        }
        rtfNoWidthJoiner => {
            RTFPutUnicodeChar(info, 0x200D);
        }
        rtfNoWidthNonJoiner => {
            RTFPutUnicodeChar(info, 0x200C);
        }
        _ => {}
    }
}

unsafe extern "C" fn RTFFlushUnicodeOutputBuffer(info: *mut RTF_Info) {
    if (*info).dwOutputCount != 0 {
        ME_InsertTextFromCursor(
            (*info).editor,
            0,
            core::ptr::addr_of_mut!((*info).OutputBuffer) as *mut WCHAR,
            (*info).dwOutputCount as i32,
            (*info).style,
        );
        (*info).dwOutputCount = 0;
    }
}

unsafe extern "C" fn RTFPutUnicodeString(
    mut info: *mut RTF_Info,
    mut string: *const WCHAR,
    mut length: ::core::ffi::c_int,
) {
    if (*info).dwCPOutputCount != 0 {
        RTFFlushCPOutputBuffer(info);
    }
    while length != 0 {
        let mut fit: ::core::ffi::c_int = min!(
            length,
            ARRAY_SIZE!((*info).OutputBuffer) as ::core::ffi::c_int
                - (*info).dwOutputCount as ::core::ffi::c_int,
        );

        memmove(
            (core::ptr::addr_of_mut!((*info).OutputBuffer) as *mut WCHAR)
                .offset((*info).dwOutputCount as isize) as *mut ::core::ffi::c_void,
            string as *const ::core::ffi::c_void,
            (fit as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        );
        (*info).dwOutputCount = (*info).dwOutputCount.wrapping_add(fit as DWORD);
        length -= fit;
        string = string.offset(fit as isize);
        if ARRAY_SIZE!((*info).OutputBuffer) as DWORD == (*info).dwOutputCount {
            RTFFlushUnicodeOutputBuffer(info);
        }
    }
}

unsafe extern "C" fn RTFFlushCPOutputBuffer(info: *mut RTF_Info) {
    let mut bufferMax: ::core::ffi::c_int = ((*info).dwCPOutputCount as ::core::ffi::c_int)
        .wrapping_mul(2 as ::core::ffi::c_int)
        .wrapping_mul(::core::mem::size_of::<WCHAR>() as ::core::ffi::c_int);
    let mut buffer: *mut WCHAR = malloc(bufferMax as size_t) as *mut WCHAR;
    let mut length: ::core::ffi::c_int = 0;
    length = MultiByteToWideChar(
        (*info).codePage as UINT,
        0 as DWORD,
        (*info).cpOutputBuffer as LPCSTR,
        (*info).dwCPOutputCount as ::core::ffi::c_int,
        buffer as LPWSTR,
        ((bufferMax as usize) / (::core::mem::size_of::<WCHAR>() as usize)) as ::core::ffi::c_int,
    );
    (*info).dwCPOutputCount = 0 as DWORD;

    RTFPutUnicodeString(info, buffer, length);
    free(buffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn RTFFlushOutputBuffer(info: *mut RTF_Info) {
    if (*info).dwCPOutputCount != 0 {
        RTFFlushCPOutputBuffer(info);
    }
    RTFFlushUnicodeOutputBuffer(info);
}

unsafe extern "C" fn RTFPutUnicodeChar(info: *mut RTF_Info, c: ::core::ffi::c_int) {
    if (*info).dwCPOutputCount != 0 {
        RTFFlushCPOutputBuffer(info);
    }
    if ((*info).dwOutputCount as usize).wrapping_mul(core::mem::size_of::<WCHAR>())
        >= (core::mem::size_of::<[WCHAR; 4096]>()).wrapping_sub(1 as usize)
    {
        RTFFlushUnicodeOutputBuffer(info);
    }
    let fresh23 = (*info).dwOutputCount;
    (*info).dwOutputCount = (*info).dwOutputCount.wrapping_add(1);
    (*info).OutputBuffer[fresh23 as usize] = c as WCHAR;
}

unsafe extern "C" fn RTFPutCodePageChar(info: *mut RTF_Info, c: ::core::ffi::c_int) {
    if (*info).dwCPOutputCount >= (*info).dwMaxCPOutputCount {
        (*info).dwMaxCPOutputCount = (*info).dwMaxCPOutputCount.wrapping_mul(2);
        (*info).cpOutputBuffer = realloc(
            (*info).cpOutputBuffer as *mut ::core::ffi::c_void,
            (*info).dwMaxCPOutputCount as usize,
        ) as *mut ::core::ffi::c_char;
    }
    let fresh24 = (*info).dwCPOutputCount;
    (*info).dwCPOutputCount = (*info).dwCPOutputCount.wrapping_add(1);
    *(*info).cpOutputBuffer.offset(fresh24 as isize) = c as ::core::ffi::c_char;
}
