// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_5344D3A63698: [u16; 7] = [0x006Du16, 0x0068, 0x0074, 0x006D, 0x006C, 0x003A, 0x0000];

use core::ffi::c_void;

// The model forward-declared IMimeAllocator_AddRef as an `extern "system"` IMPORT. It is a
// COBJMACROS vtable call, not an export of any DLL: the local declaration shadowed the
// prelude's wrapper and would have been an unresolved symbol at link. Removed.

extern "C" {
    // string.h's `stricmp` is the oldnames alias of `_stricmp`; msvcrt exports only the latter.
    #[link_name = "_stricmp"]
    fn stricmp(_Str1: *const ::core::ffi::c_char, _Str2: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut default_props: [property_t; 75] = [
    property_t {
        name: b"X-Newsgroup\0" as *const u8 as LPCSTR,
        id: PID_HDR_NEWSGROUP as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Newsgroups\0" as *const u8 as LPCSTR,
        id: PID_HDR_NEWSGROUPS as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"References\0" as *const u8 as LPCSTR,
        id: PID_HDR_REFS as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Subject\0" as *const u8 as LPCSTR,
        id: PID_HDR_SUBJECT as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"From\0" as *const u8 as LPCSTR,
        id: PID_HDR_FROM as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Message-ID\0" as *const u8 as LPCSTR,
        id: PID_HDR_MESSAGEID as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Return-Path\0" as *const u8 as LPCSTR,
        id: PID_HDR_RETURNPATH as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Rr\0" as *const u8 as LPCSTR,
        id: PID_HDR_RR as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Return-Receipt-To\0" as *const u8 as LPCSTR,
        id: PID_HDR_RETRCPTO as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Apparently-To\0" as *const u8 as LPCSTR,
        id: PID_HDR_APPARTO as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Date\0" as *const u8 as LPCSTR,
        id: PID_HDR_DATE as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Received\0" as *const u8 as LPCSTR,
        id: PID_HDR_RECEIVED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Reply-To\0" as *const u8 as LPCSTR,
        id: PID_HDR_REPLYTO as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-Mailer\0" as *const u8 as LPCSTR,
        id: PID_HDR_XMAILER as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Bcc\0" as *const u8 as LPCSTR,
        id: PID_HDR_BCC as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"MIME-Version\0" as *const u8 as LPCSTR,
        id: PID_HDR_MIMEVER as ::core::ffi::c_int as DWORD,
        flags: MPF_MIME as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-Type\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTTYPE as ::core::ffi::c_int as DWORD,
        flags: (MPF_MIME as ::core::ffi::c_int | MPF_HASPARAMS as ::core::ffi::c_int) as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-Transfer-Encoding\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTXFER as ::core::ffi::c_int as DWORD,
        flags: MPF_MIME as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-ID\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTID as ::core::ffi::c_int as DWORD,
        flags: MPF_MIME as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-Description\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTDESC as ::core::ffi::c_int as DWORD,
        flags: MPF_MIME as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-Disposition\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTDISP as ::core::ffi::c_int as DWORD,
        flags: (MPF_MIME as ::core::ffi::c_int | MPF_HASPARAMS as ::core::ffi::c_int) as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-Base\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTBASE as ::core::ffi::c_int as DWORD,
        flags: MPF_MIME as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Content-Location\0" as *const u8 as LPCSTR,
        id: PID_HDR_CNTLOC as ::core::ffi::c_int as DWORD,
        flags: MPF_MIME as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"To\0" as *const u8 as LPCSTR,
        id: PID_HDR_TO as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Path\0" as *const u8 as LPCSTR,
        id: PID_HDR_PATH as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Followup-To\0" as *const u8 as LPCSTR,
        id: PID_HDR_FOLLOWUPTO as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Expires\0" as *const u8 as LPCSTR,
        id: PID_HDR_EXPIRES as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Cc\0" as *const u8 as LPCSTR,
        id: PID_HDR_CC as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Control\0" as *const u8 as LPCSTR,
        id: PID_HDR_CONTROL as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Distribution\0" as *const u8 as LPCSTR,
        id: PID_HDR_DISTRIB as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Keywords\0" as *const u8 as LPCSTR,
        id: PID_HDR_KEYWORDS as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Summary\0" as *const u8 as LPCSTR,
        id: PID_HDR_SUMMARY as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Approved\0" as *const u8 as LPCSTR,
        id: PID_HDR_APPROVED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Lines\0" as *const u8 as LPCSTR,
        id: PID_HDR_LINES as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Xref\0" as *const u8 as LPCSTR,
        id: PID_HDR_XREF as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Organization\0" as *const u8 as LPCSTR,
        id: PID_HDR_ORG as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-Newsreader\0" as *const u8 as LPCSTR,
        id: PID_HDR_XNEWSRDR as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-Priority\0" as *const u8 as LPCSTR,
        id: PID_HDR_XPRI as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-MSMail-Priority\0" as *const u8 as LPCSTR,
        id: PID_HDR_XMSPRI as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"par:content-disposition:filename\0" as *const u8 as LPCSTR,
        id: PID_PAR_FILENAME as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"par:content-type:boundary\0" as *const u8 as LPCSTR,
        id: PID_PAR_BOUNDARY as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"par:content-type:charset\0" as *const u8 as LPCSTR,
        id: PID_PAR_CHARSET as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"par:content-type:name\0" as *const u8 as LPCSTR,
        id: PID_PAR_NAME as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:filename\0" as *const u8 as LPCSTR,
        id: PID_ATT_FILENAME as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:pri-content-type\0" as *const u8 as LPCSTR,
        id: PID_ATT_PRITYPE as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:sub-content-type\0" as *const u8 as LPCSTR,
        id: PID_ATT_SUBTYPE as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:illegal-lines\0" as *const u8 as LPCSTR,
        id: PID_ATT_ILLEGAL as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:rendered\0" as *const u8 as LPCSTR,
        id: PID_ATT_RENDERED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:sent-time\0" as *const u8 as LPCSTR,
        id: PID_ATT_SENTTIME as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:priority\0" as *const u8 as LPCSTR,
        id: PID_ATT_PRIORITY as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Comment\0" as *const u8 as LPCSTR,
        id: PID_HDR_COMMENT as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Encoding\0" as *const u8 as LPCSTR,
        id: PID_HDR_ENCODING as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Encrypted\0" as *const u8 as LPCSTR,
        id: PID_HDR_ENCRYPTED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-Offsets\0" as *const u8 as LPCSTR,
        id: PID_HDR_OFFSETS as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-Unsent\0" as *const u8 as LPCSTR,
        id: PID_HDR_XUNSENT as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"X-ArticleId\0" as *const u8 as LPCSTR,
        id: PID_HDR_ARTICLEID as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Sender\0" as *const u8 as LPCSTR,
        id: PID_HDR_SENDER as ::core::ffi::c_int as DWORD,
        flags: MPF_ADDRESS as ::core::ffi::c_int as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-server\0" as *const u8 as LPCSTR,
        id: PID_ATT_SERVER as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-account-id\0" as *const u8 as LPCSTR,
        id: PID_ATT_ACCOUNT as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-pop3-uidl\0" as *const u8 as LPCSTR,
        id: PID_ATT_UIDL as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-store-msgid\0" as *const u8 as LPCSTR,
        id: PID_ATT_STOREMSGID as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-user-name\0" as *const u8 as LPCSTR,
        id: PID_ATT_USERNAME as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-forward-to\0" as *const u8 as LPCSTR,
        id: PID_ATT_FORWARDTO as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-store-fdrid\0" as *const u8 as LPCSTR,
        id: PID_ATT_STOREFOLDERID as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-ghosted\0" as *const u8 as LPCSTR,
        id: PID_ATT_GHOSTED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-uncachedsize\0" as *const u8 as LPCSTR,
        id: PID_ATT_UNCACHEDSIZE as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-combined\0" as *const u8 as LPCSTR,
        id: PID_ATT_COMBINED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:auto-inlined\0" as *const u8 as LPCSTR,
        id: PID_ATT_AUTOINLINED as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"Disposition-Notification-To\0" as *const u8 as LPCSTR,
        id: PID_HDR_DISP_NOTIFICATION_TO as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"par:Content-Type:reply-type\0" as *const u8 as LPCSTR,
        id: PID_PAR_REPLYTYPE as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"par:Content-Type:format\0" as *const u8 as LPCSTR,
        id: PID_PAR_FORMAT as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:format\0" as *const u8 as LPCSTR,
        id: PID_ATT_FORMAT as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"In-Reply-To\0" as *const u8 as LPCSTR,
        id: PID_HDR_INREPLYTO as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: b"att:athena-account-name\0" as *const u8 as LPCSTR,
        id: PID_ATT_ACCOUNTNAME as ::core::ffi::c_int as DWORD,
        flags: 0 as DWORD,
        default_vt: VT_LPSTR as ::core::ffi::c_int as VARTYPE,
    },
    property_t {
        name: ::core::ptr::null::<CHAR>(),
        id: 0 as DWORD,
        flags: 0 as DWORD,
        default_vt: 0 as VARTYPE,
    },
];

static mut base64_decode_table: [::core::ffi::c_schar; 128] = [
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    62 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    63 as ::core::ffi::c_int as ::core::ffi::c_schar,
    52 as ::core::ffi::c_int as ::core::ffi::c_schar,
    53 as ::core::ffi::c_int as ::core::ffi::c_schar,
    54 as ::core::ffi::c_int as ::core::ffi::c_schar,
    55 as ::core::ffi::c_int as ::core::ffi::c_schar,
    56 as ::core::ffi::c_int as ::core::ffi::c_schar,
    57 as ::core::ffi::c_int as ::core::ffi::c_schar,
    58 as ::core::ffi::c_int as ::core::ffi::c_schar,
    59 as ::core::ffi::c_int as ::core::ffi::c_schar,
    60 as ::core::ffi::c_int as ::core::ffi::c_schar,
    61 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    0 as ::core::ffi::c_int as ::core::ffi::c_schar,
    1 as ::core::ffi::c_int as ::core::ffi::c_schar,
    2 as ::core::ffi::c_int as ::core::ffi::c_schar,
    3 as ::core::ffi::c_int as ::core::ffi::c_schar,
    4 as ::core::ffi::c_int as ::core::ffi::c_schar,
    5 as ::core::ffi::c_int as ::core::ffi::c_schar,
    6 as ::core::ffi::c_int as ::core::ffi::c_schar,
    7 as ::core::ffi::c_int as ::core::ffi::c_schar,
    8 as ::core::ffi::c_int as ::core::ffi::c_schar,
    9 as ::core::ffi::c_int as ::core::ffi::c_schar,
    10 as ::core::ffi::c_int as ::core::ffi::c_schar,
    11 as ::core::ffi::c_int as ::core::ffi::c_schar,
    12 as ::core::ffi::c_int as ::core::ffi::c_schar,
    13 as ::core::ffi::c_int as ::core::ffi::c_schar,
    14 as ::core::ffi::c_int as ::core::ffi::c_schar,
    15 as ::core::ffi::c_int as ::core::ffi::c_schar,
    16 as ::core::ffi::c_int as ::core::ffi::c_schar,
    17 as ::core::ffi::c_int as ::core::ffi::c_schar,
    18 as ::core::ffi::c_int as ::core::ffi::c_schar,
    19 as ::core::ffi::c_int as ::core::ffi::c_schar,
    20 as ::core::ffi::c_int as ::core::ffi::c_schar,
    21 as ::core::ffi::c_int as ::core::ffi::c_schar,
    22 as ::core::ffi::c_int as ::core::ffi::c_schar,
    23 as ::core::ffi::c_int as ::core::ffi::c_schar,
    24 as ::core::ffi::c_int as ::core::ffi::c_schar,
    25 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    26 as ::core::ffi::c_int as ::core::ffi::c_schar,
    27 as ::core::ffi::c_int as ::core::ffi::c_schar,
    28 as ::core::ffi::c_int as ::core::ffi::c_schar,
    29 as ::core::ffi::c_int as ::core::ffi::c_schar,
    30 as ::core::ffi::c_int as ::core::ffi::c_schar,
    31 as ::core::ffi::c_int as ::core::ffi::c_schar,
    32 as ::core::ffi::c_int as ::core::ffi::c_schar,
    33 as ::core::ffi::c_int as ::core::ffi::c_schar,
    34 as ::core::ffi::c_int as ::core::ffi::c_schar,
    35 as ::core::ffi::c_int as ::core::ffi::c_schar,
    36 as ::core::ffi::c_int as ::core::ffi::c_schar,
    37 as ::core::ffi::c_int as ::core::ffi::c_schar,
    38 as ::core::ffi::c_int as ::core::ffi::c_schar,
    39 as ::core::ffi::c_int as ::core::ffi::c_schar,
    40 as ::core::ffi::c_int as ::core::ffi::c_schar,
    41 as ::core::ffi::c_int as ::core::ffi::c_schar,
    42 as ::core::ffi::c_int as ::core::ffi::c_schar,
    43 as ::core::ffi::c_int as ::core::ffi::c_schar,
    44 as ::core::ffi::c_int as ::core::ffi::c_schar,
    45 as ::core::ffi::c_int as ::core::ffi::c_schar,
    46 as ::core::ffi::c_int as ::core::ffi::c_schar,
    47 as ::core::ffi::c_int as ::core::ffi::c_schar,
    48 as ::core::ffi::c_int as ::core::ffi::c_schar,
    49 as ::core::ffi::c_int as ::core::ffi::c_schar,
    50 as ::core::ffi::c_int as ::core::ffi::c_schar,
    51 as ::core::ffi::c_int as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
    -(1 as ::core::ffi::c_int) as ::core::ffi::c_schar,
];

static mut mime_allocator: IMimeAllocator = unsafe {
    IMimeAllocator {
        lpVtbl: &raw const mime_alloc_vtbl as *mut IMimeAllocatorVtbl,
    }
};

static mut mime_obj: IUnknown = unsafe {
    IUnknown {
        lpVtbl: &raw const mime_obj_vtbl,
    }
};

pub type LPCSTR = *const i8;
pub type DWORD = u32;
pub type LONG = i32;
pub type ENCODINGTYPE = u32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct property_t {
    pub name: LPCSTR,
    pub id: DWORD,
    pub flags: DWORD,
    pub default_vt: VARTYPE,
}
pub type Pproperty_t = *mut property_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct property_list_entry_t {
    pub entry: list,
    pub prop: property_t,
}
pub type Pproperty_list_entry_t = *mut property_list_entry_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct param_t {
    pub entry: list,
    pub name: *mut i8,
    pub value: *mut i8,
}
pub type Pparam_t = *mut param_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct header_t {
    pub entry: list,
    pub prop: *const property_t,
    pub value: PROPVARIANT,
    pub params: list,
}
pub type Pheader_t = *mut header_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MimeBody {
    pub IMimeBody_iface: IMimeBody,
    pub ref_: LONG,
    pub handle: HBODY,
    pub headers: list,
    pub new_props: list,
    pub next_prop_id: DWORD,
    pub content_pri_type: *mut i8,
    pub content_sub_type: *mut i8,
    pub encoding: ENCODINGTYPE,
    pub data: *mut core::ffi::c_void,
    pub data_iid: IID,
    pub body_offsets: BODYOFFSETS,
}
pub type PMimeBody = *mut MimeBody;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct sub_stream_t {
    pub IStream_iface: IStream,
    pub ref_: LONG,
    pub base: *mut IStream,
    pub pos: ULARGE_INTEGER,
    pub start: ULARGE_INTEGER,
    pub length: ULARGE_INTEGER,
}
pub type Psub_stream_t = *mut sub_stream_t;

pub static sub_stream_vtbl: IStreamVtbl = IStreamVtbl {
    QueryInterface: Some(sub_stream_QueryInterface),
    AddRef: Some(sub_stream_AddRef),
    Release: Some(sub_stream_Release),
    Read: Some(sub_stream_Read),
    Write: Some(sub_stream_Write),
    Seek: Some(sub_stream_Seek),
    SetSize: Some(sub_stream_SetSize),
    CopyTo: Some(sub_stream_CopyTo),
    Commit: Some(sub_stream_Commit),
    Revert: Some(sub_stream_Revert),
    LockRegion: Some(sub_stream_LockRegion),
    UnlockRegion: Some(sub_stream_UnlockRegion),
    Stat: Some(sub_stream_Stat),
    Clone: Some(sub_stream_Clone),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct propschema {
    pub IMimePropertySchema_iface: IMimePropertySchema,
    pub ref_: LONG,
}
pub type Ppropschema = *mut propschema;

pub const PARSER_BUF_SIZE: usize = 1024;

pub static mut body_vtbl: IMimeBodyVtbl = IMimeBodyVtbl {
    QueryInterface: Some(MimeBody_QueryInterface),
    AddRef: Some(MimeBody_AddRef),
    Release: Some(MimeBody_Release),
    GetClassID: Some(MimeBody_GetClassID),
    IsDirty: Some(MimeBody_IsDirty),
    Load: Some(MimeBody_Load),
    Save: Some(MimeBody_Save),
    GetSizeMax: Some(MimeBody_GetSizeMax),
    InitNew: Some(MimeBody_InitNew),
    GetPropInfo: Some(MimeBody_GetPropInfo),
    SetPropInfo: Some(MimeBody_SetPropInfo),
    GetProp: Some(MimeBody_GetProp),
    SetProp: Some(MimeBody_SetProp),
    AppendProp: Some(MimeBody_AppendProp),
    DeleteProp: Some(MimeBody_DeleteProp),
    CopyProps: Some(MimeBody_CopyProps),
    MoveProps: Some(MimeBody_MoveProps),
    DeleteExcept: Some(MimeBody_DeleteExcept),
    QueryProp: Some(MimeBody_QueryProp),
    GetCharset: Some(MimeBody_GetCharset),
    SetCharset: Some(MimeBody_SetCharset),
    GetParameters: Some(MimeBody_GetParameters),
    IsContentType: Some(MimeBody_IsContentType),
    BindToObject: Some(MimeBody_BindToObject),
    Clone: Some(MimeBody_Clone),
    SetOption: Some(MimeBody_SetOption),
    GetOption: Some(MimeBody_GetOption),
    EnumProps: Some(MimeBody_EnumProps),
    IsType: Some(MimeBody_IsType),
    SetDisplayName: Some(MimeBody_SetDisplayName),
    GetDisplayName: Some(MimeBody_GetDisplayName),
    GetOffsets: Some(MimeBody_GetOffsets),
    GetCurrentEncoding: Some(MimeBody_GetCurrentEncoding),
    SetCurrentEncoding: Some(MimeBody_SetCurrentEncoding),
    GetEstimatedSize: Some(MimeBody_GetEstimatedSize),
    GetDataHere: Some(MimeBody_GetDataHere),
    GetData: Some(MimeBody_GetData),
    SetData: Some(MimeBody_SetData),
    EmptyData: Some(MimeBody_EmptyData),
    CopyTo: Some(MimeBody_CopyTo),
    GetTransmitInfo: Some(MimeBody_GetTransmitInfo),
    SaveToFile: Some(MimeBody_SaveToFile),
    GetHandle: Some(MimeBody_GetHandle),
};

pub const FIRST_CUSTOM_PROP_ID: DWORD = 0x100;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct body_t {
    pub entry: list,
    pub index: DWORD,
    pub mime_body: *mut MimeBody,
    pub parent: *mut body_t,
    pub children: list,
}
pub type Pbody_t = *mut body_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MimeMessage {
    pub IMimeMessage_iface: IMimeMessage,
    pub ref_: LONG,
    pub stream: *mut IStream,
    pub body_tree: list,
    pub next_index: DWORD,
}
pub type PMimeMessage = *mut MimeMessage;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct offset_entry_t {
    pub entry: list,
    pub offsets: BODYOFFSETS,
}
pub type Poffset_entry_t = *mut offset_entry_t;

pub static MimeMessageVtbl: IMimeMessageVtbl = IMimeMessageVtbl {
    QueryInterface: Some(MimeMessage_QueryInterface),
    AddRef: Some(MimeMessage_AddRef),
    Release: Some(MimeMessage_Release),
    GetClassID: Some(MimeMessage_GetClassID),
    IsDirty: Some(MimeMessage_IsDirty),
    Load: Some(MimeMessage_Load),
    Save: Some(MimeMessage_Save),
    GetSizeMax: Some(MimeMessage_GetSizeMax),
    InitNew: Some(MimeMessage_InitNew),
    GetMessageSource: Some(MimeMessage_GetMessageSource),
    GetMessageSize: Some(MimeMessage_GetMessageSize),
    LoadOffsetTable: Some(MimeMessage_LoadOffsetTable),
    SaveOffsetTable: Some(MimeMessage_SaveOffsetTable),
    GetFlags: Some(MimeMessage_GetFlags),
    Commit: Some(MimeMessage_Commit),
    HandsOffStorage: Some(MimeMessage_HandsOffStorage),
    BindToObject: Some(MimeMessage_BindToObject),
    SaveBody: Some(MimeMessage_SaveBody),
    InsertBody: Some(MimeMessage_InsertBody),
    GetBody: Some(MimeMessage_GetBody),
    DeleteBody: Some(MimeMessage_DeleteBody),
    MoveBody: Some(MimeMessage_MoveBody),
    CountBodies: Some(MimeMessage_CountBodies),
    FindFirst: Some(MimeMessage_FindFirst),
    FindNext: Some(MimeMessage_FindNext),
    ResolveURL: Some(MimeMessage_ResolveURL),
    ToMultipart: Some(MimeMessage_ToMultipart),
    GetBodyOffsets: Some(MimeMessage_GetBodyOffsets),
    GetCharset: Some(MimeMessage_GetCharset),
    SetCharset: Some(MimeMessage_SetCharset),
    IsBodyType: Some(MimeMessage_IsBodyType),
    IsContentType: Some(MimeMessage_IsContentType),
    QueryBodyProp: Some(MimeMessage_QueryBodyProp),
    GetBodyProp: Some(MimeMessage_GetBodyProp),
    SetBodyProp: Some(MimeMessage_SetBodyProp),
    DeleteBodyProp: Some(MimeMessage_DeleteBodyProp),
    SetOption: Some(MimeMessage_SetOption),
    GetOption: Some(MimeMessage_GetOption),
    CreateWebPage: Some(MimeMessage_CreateWebPage),
    GetProp: Some(MimeMessage_GetProp),
    SetProp: Some(MimeMessage_SetProp),
    DeleteProp: Some(MimeMessage_DeleteProp),
    QueryProp: Some(MimeMessage_QueryProp),
    GetTextBody: Some(MimeMessage_GetTextBody),
    SetTextBody: Some(MimeMessage_SetTextBody),
    AttachObject: Some(MimeMessage_AttachObject),
    AttachFile: Some(MimeMessage_AttachFile),
    AttachURL: Some(MimeMessage_AttachURL),
    GetAttachments: Some(MimeMessage_GetAttachments),
    GetAddressTable: Some(MimeMessage_GetAddressTable),
    GetSender: Some(MimeMessage_GetSender),
    GetAddressTypes: Some(MimeMessage_GetAddressTypes),
    GetAddressFormat: Some(MimeMessage_GetAddressFormat),
    EnumAddressTypes: Some(MimeMessage_EnumAddressTypes),
    SplitMessage: Some(MimeMessage_SplitMessage),
    GetRootMoniker: Some(MimeMessage_GetRootMoniker),
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MimeSecurity {
    pub IMimeSecurity_iface: IMimeSecurity,
    pub ref_: LONG,
}
pub type PMimeSecurity = *mut MimeSecurity;

pub static MimeSecurityVtbl: IMimeSecurityVtbl = IMimeSecurityVtbl {
    QueryInterface: Some(MimeSecurity_QueryInterface),
    AddRef: Some(MimeSecurity_AddRef),
    Release: Some(MimeSecurity_Release),
    InitNew: Some(MimeSecurity_InitNew),
    CheckInit: Some(MimeSecurity_CheckInit),
    EncodeMessage: Some(MimeSecurity_EncodeMessage),
    EncodeBody: Some(MimeSecurity_EncodeBody),
    DecodeMessage: Some(MimeSecurity_DecodeMessage),
    DecodeBody: Some(MimeSecurity_DecodeBody),
    EnumCertificates: Some(MimeSecurity_EnumCertificates),
    GetCertificateName: Some(MimeSecurity_GetCertificateName),
    GetMessageType: Some(MimeSecurity_GetMessageType),
    GetCertData: Some(MimeSecurity_GetCertData),
};

pub static mut mime_alloc_vtbl: IMimeAllocatorVtbl = IMimeAllocatorVtbl {
    QueryInterface: Some(MimeAlloc_QueryInterface),
    AddRef: Some(MimeAlloc_AddRef),
    Release: Some(MimeAlloc_Release),
    Alloc: Some(MimeAlloc_Alloc),
    Realloc: Some(MimeAlloc_Realloc),
    Free: Some(MimeAlloc_Free),
    GetSize: Some(MimeAlloc_GetSize),
    DidAlloc: Some(MimeAlloc_DidAlloc),
    HeapMinimize: Some(MimeAlloc_HeapMinimize),
    FreeParamInfoArray: Some(MimeAlloc_FreeParamInfoArray),
    FreeAddressList: Some(MimeAlloc_FreeAddressList),
    FreeAddressProps: Some(MimeAlloc_FreeAddressProps),
    ReleaseObjects: Some(MimeAlloc_ReleaseObjects),
    FreeEnumHeaderRowArray: Some(MimeAlloc_FreeEnumHeaderRowArray),
    FreeEnumPropertyArray: Some(MimeAlloc_FreeEnumPropertyArray),
    FreeThumbprint: Some(MimeAlloc_FreeThumbprint),
    PropVariantClear: Some(MimeAlloc_PropVariantClear),
};

pub static mut prop_schema_vtbl: IMimePropertySchemaVtbl = IMimePropertySchemaVtbl {
    QueryInterface: Some(propschema_QueryInterface),
    AddRef: Some(propschema_AddRef),
    Release: Some(propschema_Release),
    RegisterProperty: Some(propschema_RegisterProperty),
    ModifyProperty: Some(propschema_ModifyProperty),
    GetPropertyId: Some(propschema_GetPropertyId),
    GetPropertyName: Some(propschema_GetPropertyName),
    RegisterAddressType: Some(propschema_RegisterAddressType),
};

pub static mime_obj_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(mime_obj_QueryInterface),
    AddRef: Some(mime_obj_AddRef),
    Release: Some(mime_obj_Release),
};

unsafe extern "C" fn impl_from_IStream(iface: *mut IStream) -> *mut sub_stream_t {
    return CONTAINING_RECORD!(iface, sub_stream_t, IStream_iface);
}
unsafe extern "system" fn sub_stream_QueryInterface(iface: *mut IStream, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut sub_stream_t = impl_from_IStream(iface);

    *ppv = core::ptr::null_mut();

    if ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_ISequentialStream)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IStream)) != 0)
    {
        IStream_AddRef(iface);
        *ppv = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    return E_NOINTERFACE;
}
unsafe extern "system" fn sub_stream_AddRef(iface: *mut IStream) -> ULONG {
    let This: *mut sub_stream_t = impl_from_IStream(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    ref_ as ULONG
}
unsafe extern "system" fn sub_stream_Release(iface: *mut IStream) -> ULONG {
    let This: *mut sub_stream_t = impl_from_IStream(iface);
    let mut ref_: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut LONG);

    if ref_ == 0 {
        IStream_Release((*This).base);
        free(This as *mut core::ffi::c_void);
    }
    return ref_ as ULONG;
}

unsafe extern "system" fn sub_stream_Read(
    iface: *mut IStream,
    pv: *mut ::core::ffi::c_void,
    mut cb: ULONG,
    pcbRead: *mut ULONG,
) -> HRESULT {
    let This: *mut sub_stream_t = impl_from_IStream(iface);
    let mut hr: HRESULT;
    let mut tmp_pos: LARGE_INTEGER = core::mem::zeroed();

    tmp_pos.QuadPart = ((*This).pos.QuadPart + (*This).start.QuadPart) as i64;
    IStream_Seek((*This).base, tmp_pos, STREAM_SEEK_SET, core::ptr::null_mut());

    if (*This).pos.QuadPart + cb as ULONGLONG > (*This).length.QuadPart {
        cb = ((*This).length.QuadPart - (*This).pos.QuadPart) as ULONG;
    }

    hr = IStream_Read((*This).base, pv, cb, pcbRead);

    (*This).pos.QuadPart += *pcbRead as ULONGLONG;

    return hr;
}
unsafe extern "system" fn sub_stream_Write(
    iface: *mut IStream,
    pv: *const core::ffi::c_void,
    cb: ULONG,
    pcbWritten: *mut ULONG,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn sub_stream_Seek(
    iface: *mut IStream,
    dlibMove: LARGE_INTEGER,
    dwOrigin: DWORD,
    plibNewPosition: *mut ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut sub_stream_t = impl_from_IStream(iface);
    let mut new_pos: LARGE_INTEGER = LARGE_INTEGER { QuadPart: 0 };

    match dwOrigin {
        STREAM_SEEK_SET => {
            new_pos = dlibMove;
        }
        STREAM_SEEK_CUR => {
            new_pos.QuadPart = (*This).pos.QuadPart.wrapping_add(dlibMove.QuadPart as ULONGLONG) as LONGLONG;
        }
        STREAM_SEEK_END => {
            new_pos.QuadPart = (*This).length.QuadPart.wrapping_add(dlibMove.QuadPart as ULONGLONG) as LONGLONG;
        }
        _ => return STG_E_INVALIDFUNCTION,
    }

    if new_pos.QuadPart < 0 {
        new_pos.QuadPart = 0;
    } else if new_pos.QuadPart as ULONGLONG > (*This).length.QuadPart {
        new_pos.QuadPart = (*This).length.QuadPart as LONGLONG;
    }

    (*This).pos.QuadPart = new_pos.QuadPart as ULONGLONG;

    if !plibNewPosition.is_null() {
        *plibNewPosition = (*This).pos;
    }
    return S_OK;
}
unsafe extern "system" fn sub_stream_SetSize(
    iface: *mut IStream,
    libNewSize: ULARGE_INTEGER,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn sub_stream_CopyTo(
    iface: *mut IStream,
    pstm: *mut IStream,
    cb: ULARGE_INTEGER,
    pcbRead: *mut ULARGE_INTEGER,
    pcbWritten: *mut ULARGE_INTEGER,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut tmpBuffer: [BYTE; 128] = [0; 128];
    let mut bytesRead: ULONG = 0;
    let mut bytesWritten: ULONG = 0;
    let mut copySize: ULONG = 0;
    let mut totalBytesRead: ULARGE_INTEGER = core::mem::zeroed();
    let mut totalBytesWritten: ULARGE_INTEGER = core::mem::zeroed();
    let mut cb = cb;

    totalBytesRead.QuadPart = 0;
    totalBytesWritten.QuadPart = 0;

    while cb.QuadPart > 0 {
        if cb.QuadPart >= core::mem::size_of_val(&tmpBuffer) as u64 {
            copySize = core::mem::size_of_val(&tmpBuffer) as ULONG;
        } else {
            copySize = cb.u.LowPart as ULONG;
        }

        hr = IStream_Read(
            iface,
            tmpBuffer.as_mut_ptr() as *mut core::ffi::c_void,
            copySize,
            &mut bytesRead,
        );
        if hr < 0 {
            break;
        }

        totalBytesRead.QuadPart += bytesRead as u64;

        if bytesRead != 0 {
            hr = IStream_Write(
                pstm,
                tmpBuffer.as_ptr() as *const core::ffi::c_void,
                bytesRead,
                &mut bytesWritten,
            );
            if hr < 0 {
                break;
            }
            totalBytesWritten.QuadPart += bytesWritten as u64;
        }

        if bytesRead != copySize {
            cb.QuadPart = 0;
        } else {
            cb.QuadPart -= bytesRead as u64;
        }
    }

    if !pcbRead.is_null() {
        (*pcbRead).QuadPart = totalBytesRead.QuadPart;
    }
    if !pcbWritten.is_null() {
        (*pcbWritten).QuadPart = totalBytesWritten.QuadPart;
    }

    hr
}
unsafe extern "system" fn sub_stream_Commit(
    iface: *mut IStream,
    grfCommitFlags: DWORD,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn sub_stream_Revert(iface: *mut IStream) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn sub_stream_LockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn sub_stream_UnlockRegion(
    iface: *mut IStream,
    libOffset: ULARGE_INTEGER,
    cb: ULARGE_INTEGER,
    dwLockType: DWORD,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}

unsafe extern "system" fn sub_stream_Stat(
    iface: *mut IStream,
    pstatstg: *mut STATSTG,
    grfStatFlag: DWORD,
) -> HRESULT {
    let This: *mut sub_stream_t = impl_from_IStream(iface);
    memset(
        pstatstg as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<STATSTG>(),
    );
    (*pstatstg).cbSize = (*This).length;
    return S_OK;
}
unsafe extern "system" fn sub_stream_Clone(
    iface: *mut IStream,
    ppstm: *mut *mut IStream,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}

unsafe extern "C" fn create_sub_stream(
    stream: *mut IStream,
    start: ULARGE_INTEGER,
    length: ULARGE_INTEGER,
    out: *mut *mut IStream,
) -> HRESULT {
    let mut This: *mut sub_stream_t;

    *out = core::ptr::null_mut();
    This = malloc(core::mem::size_of::<sub_stream_t>()) as *mut sub_stream_t;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IStream_iface.lpVtbl = core::ptr::addr_of!(sub_stream_vtbl) as _;
    (*This).ref_ = 1;
    (*This).start = start;
    (*This).length = length;
    (*This).pos.QuadPart = 0;
    IStream_AddRef(stream);
    (*This).base = stream;

    *out = core::ptr::addr_of_mut!((*This).IStream_iface);
    return S_OK;
}

unsafe extern "C" fn get_stream_size(stream: *mut IStream, size: *mut ULARGE_INTEGER) -> HRESULT {
    let mut statstg: STATSTG = tagSTATSTG {
        pwcsName: core::ptr::null_mut(),
        type_: 0,
        cbSize: ULARGE_INTEGER { QuadPart: 0 },
        mtime: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
        ctime: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
        atime: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
        grfMode: 0,
        grfLocksSupported: 0,
        clsid: CLSID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] },
        grfStateBits: 0,
        reserved: 0,
    };
    let mut zero: LARGE_INTEGER = LARGE_INTEGER { QuadPart: 0 };
    let mut hres: HRESULT;

    hres = IStream_Stat(stream, &mut statstg, STATFLAG_NONAME);
    if hres >= 0 {
        *size = statstg.cbSize;
        return S_OK;
    }

    zero.QuadPart = 0;
    return IStream_Seek(stream, zero, STREAM_SEEK_END, size);
}

unsafe extern "C" fn impl_from_IMimeBody(iface: *mut IMimeBody) -> *mut MimeBody {
    return CONTAINING_RECORD!(iface, MimeBody, IMimeBody_iface);
}

unsafe extern "C" fn impl_from_IMimePropertySchema(iface: *mut IMimePropertySchema) -> *mut propschema {
    return CONTAINING_RECORD!(iface, propschema, IMimePropertySchema_iface);
}

unsafe extern "C" fn copy_headers_to_buf(stm: *mut IStream, ptr: *mut *mut ::core::ffi::c_char) -> HRESULT {
    let mut buf: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut new_buf: *mut ::core::ffi::c_char;
    let mut size: DWORD = (PARSER_BUF_SIZE) as DWORD;
    let mut offset: DWORD = 0;
    let mut last_end: DWORD = 0;
    let mut hr: HRESULT;
    let mut done: BOOL = (FALSE) as BOOL;

    *ptr = core::ptr::null_mut();

    'outer: loop {
        let mut end: *mut ::core::ffi::c_char;
        let mut read: DWORD = core::mem::zeroed();

        if !buf.is_null() {
            size = size.wrapping_mul(2);
        }
        new_buf = realloc(buf as *mut ::core::ffi::c_void, (size + 1) as size_t) as *mut ::core::ffi::c_char;
        if new_buf.is_null() {
            hr = E_OUTOFMEMORY;
            break 'outer;
        }
        buf = new_buf;

        hr = IStream_Read(
            stm,
            buf.offset(offset as isize) as *mut ::core::ffi::c_void,
            size - offset,
            &raw mut read,
        );
        if hr < 0 {
            break 'outer;
        }

        offset += read;
        *buf.offset(offset as isize) = '\0' as ::core::ffi::c_char;

        if read == 0 {
            done = (TRUE) as BOOL;
        }

        loop {
            if done != 0 {
                break;
            }
            end = strstr(buf.offset(last_end as isize), b"\r\n\0".as_ptr() as *const ::core::ffi::c_char);
            if end.is_null() {
                break;
            }
            let new_end: DWORD = (end.offset_from(buf) as DWORD) + 2;
            if new_end - last_end == 2 {
                let mut off: LARGE_INTEGER = core::mem::zeroed();
                off.QuadPart = (new_end as LONGLONG) - (offset as LONGLONG);
                IStream_Seek(stm, off, STREAM_SEEK_CUR, core::ptr::null_mut());
                *buf.offset(new_end as isize) = '\0' as ::core::ffi::c_char;
                done = (TRUE) as BOOL;
            } else {
                last_end = new_end;
            }
        }

        if done != 0 {
            break 'outer;
        }
    }

    if done != 0 && !buf.is_null() && hr >= 0 {
        *ptr = buf;
        return S_OK;
    }

    free(buf as *mut ::core::ffi::c_void);
    hr
}

unsafe extern "C" fn read_prop(
    body: *mut MimeBody,
    ptr: *mut *mut ::core::ffi::c_char,
) -> *mut header_t {
    let colon: *mut ::core::ffi::c_char = strchr(*ptr, ':' as i32);
    let mut prop: *const property_t;
    let mut ret: *mut header_t;

    if colon.is_null() {
        return ::core::ptr::null_mut::<header_t>();
    }

    *colon = '\0' as i32 as ::core::ffi::c_char;

    prop = &raw const default_props as *const property_t;
    while !(*prop).name.is_null() {
        if lstrcmpiA(*ptr as LPCSTR, (*prop).name) == 0 {
            break;
        } else {
            prop = prop.offset(1);
        }
    }

    if (*prop).name.is_null() {
        let mut prop_entry: *mut property_list_entry_t;
        prop_entry = ((*body).new_props.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(property_list_entry_t, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut property_list_entry_t;
        while &raw mut (*prop_entry).entry != &raw mut (*body).new_props {
            if lstrcmpiA(*ptr as LPCSTR, (*prop_entry).prop.name) == 0 {
                prop = &raw mut (*prop_entry).prop;
                break;
            } else {
                prop_entry = ((*prop_entry).entry.next as *mut ::core::ffi::c_char).offset(
                    -(core::mem::offset_of!(property_list_entry_t, entry)
                        as ::core::ffi::c_ulonglong as isize),
                ) as *mut property_list_entry_t;
            }
        }
        if (*prop).name.is_null() {
            prop_entry = malloc(::core::mem::size_of::<property_list_entry_t>() as size_t)
                as *mut property_list_entry_t;
            (*prop_entry).prop.name = strdup(*ptr) as LPCSTR;
            let fresh26 = (*body).next_prop_id;
            (*body).next_prop_id = (*body).next_prop_id.wrapping_add(1);
            (*prop_entry).prop.id = fresh26;
            (*prop_entry).prop.flags = 0;
            (*prop_entry).prop.default_vt = (VT_LPSTR as u16);
            list_add_tail(&raw mut (*body).new_props, &raw mut (*prop_entry).entry);
            prop = &raw mut (*prop_entry).prop;
        }
    }

    ret = malloc(::core::mem::size_of::<header_t>() as size_t) as *mut header_t;
    (*ret).prop = prop;
    core::ptr::write_bytes(
        &raw mut (*ret).value as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<PROPVARIANT>() as size_t,
    );
    list_init(&raw mut (*ret).params);
    *ptr = colon.offset(1);

    ret
}

unsafe extern "C" fn unfold_header(mut header: *mut ::core::ffi::c_char, mut len: ::core::ffi::c_int) {
    let mut start: *mut ::core::ffi::c_char = header;
    let mut cp: *mut ::core::ffi::c_char = header;
    loop {
        while *cp as ::core::ffi::c_int == ' ' as i32 || *cp as ::core::ffi::c_int == '\t' as i32 {
            cp = cp.offset(1);
            len -= 1;
        }
        if cp != start {
            memmove(
                start as *mut ::core::ffi::c_void,
                cp as *const ::core::ffi::c_void,
                (len + 1 as ::core::ffi::c_int) as size_t,
            );
        }
        cp = strstr(start, b"\r\n\0" as *const u8 as *const ::core::ffi::c_char);
        len = (len as ::core::ffi::c_longlong - cp.offset_from(start) as ::core::ffi::c_longlong)
            as ::core::ffi::c_int;
        start = cp;
        *start = ' ' as i32 as ::core::ffi::c_char;
        start = start.offset(1);
        len -= 1;
        cp = cp.offset(2 as isize);
        if !(*cp as ::core::ffi::c_int == ' ' as i32 || *cp as ::core::ffi::c_int == '\t' as i32) {
            break;
        }
    }
    *start.offset(-(1 as isize)) = '\0' as i32 as ::core::ffi::c_char;
}

unsafe extern "C" fn unquote_string(str: *const core::ffi::c_char) -> *mut core::ffi::c_char {
    let mut str = str;
    let mut quoted: BOOL = (FALSE) as BOOL;
    let mut ret: *mut core::ffi::c_char;
    let mut cp: *mut core::ffi::c_char;

    while *str as core::ffi::c_int == ' ' as i32 || *str as core::ffi::c_int == '\t' as i32 {
        str = str.offset(1);
    }

    if *str as core::ffi::c_int == '"' as i32 {
        quoted = (TRUE) as BOOL;
        str = str.offset(1);
    }
    ret = strdup(str);
    cp = ret;
    while *cp != 0 {
        if *cp as core::ffi::c_int == '\\' as i32 {
            memmove(
                cp as *mut core::ffi::c_void,
                cp.offset(1) as *const core::ffi::c_void,
                strlen(cp.offset(1)).wrapping_add(1),
            );
        } else if *cp as core::ffi::c_int == '"' as i32 {
            if quoted == 0 {
                WARN!("quote in unquoted string\n");
            } else {
                *cp = '\0' as core::ffi::c_char;
                break;
            }
        }
        cp = cp.offset(1);
    }
    ret
}

unsafe extern "C" fn add_param(header: *mut header_t, p: *const ::core::ffi::c_char) {
    TRACE!("got param %s\n", p);
    let mut key: *const ::core::ffi::c_char = p;
    let mut value: *const ::core::ffi::c_char;
    let mut cp: *const ::core::ffi::c_char = p;
    let mut param: *mut param_t;
    let mut name: *mut ::core::ffi::c_char;

    while *key as ::core::ffi::c_int == ' ' as i32 || *key as ::core::ffi::c_int == '\t' as i32 {
        key = key.offset(1);
    }

    cp = strchr(key, '=' as i32);
    if cp.is_null() {
        WARN!("malformed parameter - skipping\n");
        return;
    }

    name = malloc(cp.offset_from(key) as usize + 1) as *mut ::core::ffi::c_char;
    memcpy(name as *mut ::core::ffi::c_void, key as *const ::core::ffi::c_void, cp.offset_from(key) as usize);
    *name.offset(cp.offset_from(key) as isize) = '\0' as ::core::ffi::c_char;

    value = cp.offset(1 as isize);

    param = malloc(::core::mem::size_of::<param_t>()) as *mut param_t;
    (*param).name = name;
    (*param).value = unquote_string(value);
    list_add_tail(&raw mut (*header).params, &raw mut (*param).entry);
}

unsafe extern "C" fn split_params(header: *mut header_t, value: *mut ::core::ffi::c_char) {
    let mut cp: *mut ::core::ffi::c_char = value;
    let mut start: *mut ::core::ffi::c_char = value;
    let mut in_quotes: BOOL = (FALSE) as BOOL;
    let mut done_value: BOOL = (FALSE) as BOOL;

    while *cp != 0 {
        if in_quotes == 0 && *cp as ::core::ffi::c_int == ';' as i32 {
            *cp = '\0' as i32 as ::core::ffi::c_char;
            if done_value != 0 {
                add_param(header, start);
            }
            done_value = (TRUE) as BOOL;
            start = cp.offset(1 as isize);
        } else if *cp as ::core::ffi::c_int == '"' as i32 {
            in_quotes = (in_quotes == 0) as ::core::ffi::c_int as BOOL;
        }
        cp = cp.offset(1);
    }
    if done_value != 0 {
        add_param(header, start);
    }
}

unsafe extern "C" fn read_value(header: *mut header_t, cur: *mut *mut c_char) {
    let mut end: *mut c_char = *cur;
    let mut value: *mut c_char;
    let mut len: DWORD;

    loop {
        end = strstr(end, b"\r\n\0".as_ptr() as *const c_char);
        end = end.offset(2 as isize);
        if !(*end == b' ' as c_char || *end == b'\t' as c_char) {
            break;
        }
    }

    len = end.offset_from(*cur) as DWORD;
    value = CoTaskMemAlloc((len + 1) as SIZE_T) as *mut c_char;
    memcpy(value as *mut c_void, *cur as *const c_void, len as size_t);
    *value.offset(len as isize) = b'\0' as c_char;

    unfold_header(value, len as c_int);

    if (*(*header).prop).flags & MPF_HASPARAMS != 0 {
        split_params(header, value);
    }

    (*header).value.vt = VT_LPSTR as VARTYPE;
    (*header).value.__bindgen_anon_1.pszVal = value as LPSTR;

    *cur = end;
}

unsafe extern "C" fn init_content_type(body: *mut MimeBody, header: *mut header_t) {
    let mut slash: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut len: DWORD;

    slash = strchr((*header).value.__bindgen_anon_1.pszVal as *const ::core::ffi::c_char, '/' as i32);
    if slash.is_null() {
        WARN!("malformed context type value\n");
        return;
    }
    len = slash.offset_from((*header).value.__bindgen_anon_1.pszVal) as ::core::ffi::c_longlong as DWORD;
    (*body).content_pri_type =
        malloc(len.wrapping_add(1 as DWORD) as size_t) as *mut ::core::ffi::c_char;
    memcpy(
        (*body).content_pri_type as *mut ::core::ffi::c_void,
        (*header).value.__bindgen_anon_1.pszVal as *const ::core::ffi::c_void,
        len as size_t,
    );
    *(*body).content_pri_type.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*body).content_sub_type = strdup(slash.offset(1 as isize));
}

unsafe extern "C" fn init_content_encoding(body: *mut MimeBody, header: *mut header_t) {
    let encoding: *const i8 = (*header).value.__bindgen_anon_1.pszVal as *const i8;
    if stricmp(encoding, b"base64\0".as_ptr() as *const i8) == 0 {
        (*body).encoding = IET_BASE64;
    } else if stricmp(encoding, b"quoted-printable\0".as_ptr() as *const i8) == 0 {
        (*body).encoding = IET_QP;
    } else if stricmp(encoding, b"7bit\0".as_ptr() as *const i8) == 0 {
        (*body).encoding = IET_7BIT;
    } else if stricmp(encoding, b"8bit\0".as_ptr() as *const i8) == 0 {
        (*body).encoding = IET_8BIT;
    } else {
        ERR!("unknown encoding %s\n", debugstr_a(encoding));
    }
}

unsafe extern "C" fn parse_headers(body: *mut MimeBody, stm: *mut IStream) -> HRESULT {
    let mut header_buf: *mut c_char = core::ptr::null_mut();
    let mut cur_header_ptr: *mut c_char = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut header: *mut header_t;

    hr = copy_headers_to_buf(stm, &mut header_buf);
    if hr < 0 {
        return hr;
    }

    cur_header_ptr = header_buf;
    loop {
        header = read_prop(body, &mut cur_header_ptr);
        if header.is_null() {
            break;
        }
        read_value(header, &mut cur_header_ptr);
        list_add_tail(core::ptr::addr_of_mut!((*body).headers), core::ptr::addr_of_mut!((*header).entry));

        match (*(*header).prop).id {
            PID_HDR_CNTTYPE => {
                init_content_type(body, header);
            }
            PID_HDR_CNTXFER => {
                init_content_encoding(body, header);
            }
            _ => {}
        }
    }

    free(header_buf as *mut core::ffi::c_void);
    hr
}

unsafe extern "C" fn empty_param_list(list: *mut list) {
    let mut param: *mut param_t;
    let mut cursor2: *mut param_t;
    param = ((*list).next as *mut u8).offset(-(core::mem::offset_of!(param_t, entry) as isize)) as *mut param_t;
    cursor2 = ((*param).entry.next as *mut u8).offset(-(core::mem::offset_of!(param_t, entry) as isize)) as *mut param_t;
    while &raw mut (*param).entry != list {
        list_remove(&raw mut (*param).entry);
        free((*param).name as *mut core::ffi::c_void);
        free((*param).value as *mut core::ffi::c_void);
        free(param as *mut core::ffi::c_void);
        param = cursor2;
        cursor2 = ((*param).entry.next as *mut u8).offset(-(core::mem::offset_of!(param_t, entry) as isize)) as *mut param_t;
    }
}

unsafe extern "C" fn free_header(header: *mut header_t) {
    list_remove(core::ptr::addr_of_mut!((*header).entry));
    PropVariantClear(core::ptr::addr_of_mut!((*header).value));
    empty_param_list(core::ptr::addr_of_mut!((*header).params));
    free(header as *mut core::ffi::c_void);
}

unsafe extern "C" fn empty_header_list(list: *mut list) {
    let mut header: *mut header_t = ::core::ptr::null_mut::<header_t>();
    let mut cursor2: *mut header_t = ::core::ptr::null_mut::<header_t>();
    header = ((*list).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(header_t, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut header_t;
    cursor2 = ((*header).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(header_t, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut header_t;
    while &raw mut (*header).entry != list {
        free_header(header);
        header = cursor2;
        cursor2 = ((*header).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(header_t, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut header_t;
    }
}

unsafe extern "C" fn empty_new_prop_list(list: *mut list) {
    let mut prop: *mut property_list_entry_t = ::core::ptr::null_mut::<property_list_entry_t>();
    let mut cursor2: *mut property_list_entry_t = ::core::ptr::null_mut::<property_list_entry_t>();
    prop = ((*list).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(property_list_entry_t, entry) as isize),
    ) as *mut property_list_entry_t;
    cursor2 = ((*prop).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(property_list_entry_t, entry) as isize),
    ) as *mut property_list_entry_t;
    while core::ptr::addr_of_mut!((*prop).entry) != list {
        list_remove(core::ptr::addr_of_mut!((*prop).entry));
        free((*prop).prop.name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
        free(prop as *mut ::core::ffi::c_void);
        prop = cursor2;
        cursor2 = ((*prop).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(property_list_entry_t, entry) as isize),
        ) as *mut property_list_entry_t;
    }
}

unsafe extern "C" fn release_data(riid: REFIID, data: *mut core::ffi::c_void) {
    if data.is_null() {
        return;
    }

    if IsEqualIID!(riid, &IID_IStream) != 0 {
        IStream_Release(data as *mut IStream);
    } else {
        FIXME!("Unhandled data format %s\n", debugstr_guid(riid));
    }
}

unsafe extern "C" fn find_prop(body: *mut MimeBody, name: *const i8, prop: *mut *mut header_t) -> HRESULT {
    let mut header: *mut header_t = core::ptr::null_mut();

    *prop = core::ptr::null_mut();

    header = ((*body).headers.next as *mut i8).offset(
        -(core::mem::offset_of!(header_t, entry) as isize),
    ) as *mut header_t;
    while core::ptr::addr_of_mut!((*header).entry) != core::ptr::addr_of_mut!((*body).headers) {
        if ((ISPIDSTR!(name)) != 0) {
            if STRTOPID!(name) == (*(*header).prop).id {
                *prop = header;
                return S_OK;
            }
        } else if lstrcmpiA(name, (*(*header).prop).name) == 0 {
            *prop = header;
            return S_OK;
        }
        header = ((*header).entry.next as *mut i8).offset(
            -(core::mem::offset_of!(header_t, entry) as isize),
        ) as *mut header_t;
    }

    (MIME_E_NOT_FOUND) as i32
}

unsafe extern "C" fn find_default_prop(name: *const ::core::ffi::c_char) -> *const property_t {
    let mut prop_def: *const property_t = ::core::ptr::null::<property_t>();

    prop_def = &raw const default_props as *const property_t;
    while !(*prop_def).name.is_null() {
        if ((ISPIDSTR!(name)) != 0) {
            if STRTOPID!(name) == (*prop_def).id {
                break;
            }
        } else if ((lstrcmpiA(name, (*prop_def).name)) == 0) {
            break;
        }
        prop_def = prop_def.offset(1);
    }

    if (*prop_def).id != 0 {
        TRACE!("%s: found match with default property id %ld\n", (*prop_def).name, (*prop_def).id);
    } else {
        prop_def = ::core::ptr::null::<property_t>();
    }

    return prop_def;
}

unsafe extern "system" fn MimeBody_QueryInterface(iface: *mut IMimeBody, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%p)->(%s, %p)\n", iface, debugstr_guid(riid), ppvObject);
    *ppvObject = core::ptr::null_mut();

    if ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IPersist)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IPersistStreamInit)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IMimePropertySet)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IMimeBody)) != 0)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    }

    if !(*ppvObject).is_null() {
        IUnknown_AddRef(*ppvObject as *mut IUnknown);
        return S_OK;
    }

    E_NOINTERFACE
}

unsafe extern "system" fn MimeBody_AddRef(iface: *mut IMimeBody) -> ULONG {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn MimeBody_Release(iface: *mut IMimeBody) -> ULONG {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    if ref_ == 0 {
        empty_header_list(core::ptr::addr_of_mut!((*This).headers));
        empty_new_prop_list(core::ptr::addr_of_mut!((*This).new_props));

        free((*This).content_pri_type as *mut core::ffi::c_void);
        free((*This).content_sub_type as *mut core::ffi::c_void);

        release_data(core::ptr::addr_of_mut!((*This).data_iid), (*This).data);

        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn MimeBody_GetClassID(
    iface: *mut IMimeBody,
    pClassID: *mut CLSID,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    if pClassID.is_null() {
        return E_INVALIDARG;
    }

    *pClassID = IID_IMimeBody as CLSID;
    return S_OK;
}
unsafe extern "system" fn MimeBody_IsDirty(iface: *mut IMimeBody) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_Load(iface: *mut IMimeBody, pStm: *mut IStream) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return parse_headers(This, pStm);
}

unsafe extern "system" fn MimeBody_Save(iface: *mut IMimeBody, pStm: *mut IStream, fClearDirty: BOOL) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    WINE_FIXME!("(%p)->(%p, %d)\n", This, pStm, fClearDirty);
    E_NOTIMPL
}

unsafe extern "system" fn MimeBody_GetSizeMax(
    iface: *mut IMimeBody,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let _ = pcbSize;
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_InitNew(iface: *mut IMimeBody) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return S_OK;
}

unsafe extern "system" fn MimeBody_GetPropInfo(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
    pInfo: LPMIMEPROPINFO,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut header: *mut header_t = core::ptr::null_mut();
    let mut hr: HRESULT;
    let supported: DWORD = PIM_PROPID | PIM_VTDEFAULT;

    if pszName.is_null() || pInfo.is_null() {
        return E_INVALIDARG;
    }

    if (*pInfo).dwMask & !supported != 0 {
        FIXME!("Unsupported mask flags 0x%04lx\n", (*pInfo).dwMask & !supported);
    }

    hr = find_prop(This, pszName, &mut header);
    if hr == S_OK {
        if (*pInfo).dwMask & PIM_CHARSET != 0 {
            (*pInfo).hCharset = core::ptr::null_mut();
        }
        if (*pInfo).dwMask & PIM_FLAGS != 0 {
            (*pInfo).dwFlags = 0x00000000;
        }
        if (*pInfo).dwMask & PIM_ROWNUMBER != 0 {
            (*pInfo).dwRowNumber = 0;
        }
        if (*pInfo).dwMask & PIM_ENCODINGTYPE != 0 {
            (*pInfo).ietEncoding = 0;
        }
        if (*pInfo).dwMask & PIM_VALUES != 0 {
            (*pInfo).cValues = 0;
        }
        if (*pInfo).dwMask & PIM_PROPID != 0 {
            (*pInfo).dwPropId = (*(*header).prop).id;
        }
        if (*pInfo).dwMask & PIM_VTDEFAULT != 0 {
            (*pInfo).vtDefault = (*(*header).prop).default_vt;
        }
        if (*pInfo).dwMask & PIM_VTCURRENT != 0 {
            (*pInfo).vtCurrent = 0;
        }
    }

    return hr;
}

unsafe extern "system" fn MimeBody_SetPropInfo(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
    pInfo: LPCMIMEPROPINFO,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn MimeBody_GetProp(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
    dwFlags: DWORD,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut header: *mut header_t = core::ptr::null_mut();
    let mut hr: HRESULT;

    if pszName.is_null() || pValue.is_null() {
        return E_INVALIDARG;
    }

    if ((ISPIDSTR!(pszName)) == 0) && lstrcmpiA(pszName, b"att:pri-content-type\0".as_ptr() as LPCSTR) == 0 {
        PropVariantClear(pValue);
        (*pValue).vt = (VT_LPSTR as u16);
        (*pValue).__bindgen_anon_1.pszVal = (CoTaskMemAlloc((strlen((*This).content_pri_type) + 1) as SIZE_T)).cast();
        strcpy((*pValue).__bindgen_anon_1.pszVal, (*This).content_pri_type);
        return S_OK;
    }

    hr = find_prop(This, pszName, &mut header);
    if hr == S_OK {
        hr = PropVariantChangeType(pValue, &mut (*header).value, 0, (*pValue).vt);
        if hr < 0 {
            FIXME!("Conversion not currently supported ({}->{})\n", (*header).value.vt as core::ffi::c_uint, (*pValue).vt as core::ffi::c_uint);
        }
    }

    hr
}
unsafe extern "system" fn MimeBody_SetProp(
    mut iface: *mut IMimeBody,
    mut pszName: LPCSTR,
    mut dwFlags: DWORD,
    mut pValue: LPCPROPVARIANT,
) -> HRESULT {
    let mut This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut header: *mut header_t = core::ptr::null_mut::<header_t>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p)->(%s, 0x%lx, %p)\n", This, debugstr_a(pszName as *const i8), dwFlags, pValue);

    if pszName.is_null() || pValue.is_null() {
        return E_INVALIDARG;
    }

    hr = find_prop(This, pszName as *const i8, &raw mut header);
    if hr != S_OK {
        let mut prop_entry: *mut property_list_entry_t =
            core::ptr::null_mut::<property_list_entry_t>();
        let mut prop: *const property_t = core::ptr::null::<property_t>();
        prop_entry = ((*This).new_props.next as *mut i8).offset(
            -(core::mem::offset_of!(property_list_entry_t, entry)
                as u64 as isize),
        ) as *mut property_list_entry_t;
        while &raw mut (*prop_entry).entry != &raw mut (*This).new_props {
            if pszName as DWORD_PTR >> 16 as i32 == 0 as DWORD_PTR {
                if pszName as DWORD_PTR as DWORD == (*prop_entry).prop.id {
                    WINE_TRACE!("Found match with already added new property id %ld\n", (*prop_entry).prop.id);
                    prop = &raw mut (*prop_entry).prop;
                    break;
                }
            } else if lstrcmpiA(pszName, (*prop_entry).prop.name) == 0 {
                WINE_TRACE!("Found match with already added new property id %ld\n", (*prop_entry).prop.id);
                prop = &raw mut (*prop_entry).prop;
                break;
            }
            prop_entry = ((*prop_entry).entry.next as *mut i8).offset(
                -(core::mem::offset_of!(property_list_entry_t, entry)
                    as u64 as isize),
            ) as *mut property_list_entry_t;
        }

        header = malloc(core::mem::size_of::<header_t>() as size_t) as *mut header_t;
        if header.is_null() {
            return E_OUTOFMEMORY;
        }

        if prop.is_null() {
            let mut prop_def: *const property_t = core::ptr::null::<property_t>();
            prop_entry = malloc(core::mem::size_of::<property_list_entry_t>() as size_t)
                as *mut property_list_entry_t;
            if prop_entry.is_null() {
                free(header as *mut core::ffi::c_void);
                return E_OUTOFMEMORY;
            }

            prop_def = find_default_prop(pszName as *const i8);
            if !prop_def.is_null() {
                (*prop_entry).prop.name =
                    strdup((*prop_def).name as *const i8) as LPCSTR;
                (*prop_entry).prop.id = (*prop_def).id;
            } else {
                if pszName as DWORD_PTR >> 16 as i32 == 0 as DWORD_PTR {
                    free(prop_entry as *mut core::ffi::c_void);
                    free(header as *mut core::ffi::c_void);
                    return MIME_E_NOT_FOUND as HRESULT;
                }
                (*prop_entry).prop.name = strdup(pszName as *const i8) as LPCSTR;
                let fresh25 = (*This).next_prop_id;
                (*This).next_prop_id = (*This).next_prop_id.wrapping_add(1);
                (*prop_entry).prop.id = fresh25;
            }
            (*prop_entry).prop.flags = 0 as DWORD;
            (*prop_entry).prop.default_vt = (*pValue).vt;
            list_add_tail(&raw mut (*This).new_props, &raw mut (*prop_entry).entry);
            prop = &raw mut (*prop_entry).prop;
            WINE_TRACE!("Allocating new prop id %ld\n", (*prop_entry).prop.id);
        }

        (*header).prop = prop;
        memset(
            &raw mut (*header).value as *mut core::ffi::c_void,
            0 as i32,
            core::mem::size_of::<PROPVARIANT>() as size_t,
        );
        list_init(&raw mut (*header).params);
        list_add_tail(&raw mut (*This).headers, &raw mut (*header).entry);
    }

    PropVariantCopy(&raw mut (*header).value, pValue);

    return S_OK;
}
unsafe extern "system" fn MimeBody_AppendProp(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
    dwFlags: DWORD,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    WINE_FIXME!("(%p)->(%s, 0x%lx, %p) stub\n", This, debugstr_a(pszName as *const i8), dwFlags, pValue);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_DeleteProp(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut cursor: *mut header_t;
    let mut found: BOOL;

    cursor = ((*This).headers.next as *mut u8).offset(
        -(core::mem::offset_of!(header_t, entry) as isize),
    ) as *mut header_t;
    while &raw mut (*cursor).entry != &raw mut (*This).headers {
        if ((ISPIDSTR!(pszName)) != 0) {
            found = (STRTOPID!(pszName) == (*(*cursor).prop).id) as i32;
        } else {
            found = (lstrcmpiA(pszName, (*(*cursor).prop).name) == 0) as i32;
        }

        if found != 0 {
            free_header(cursor);
            return S_OK;
        }

        cursor = ((*cursor).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(header_t, entry) as isize),
        ) as *mut header_t;
    }

    (MIME_E_NOT_FOUND) as i32
}

unsafe extern "system" fn MimeBody_CopyProps(
    iface: *mut IMimeBody,
    cNames: ULONG,
    prgszName: *mut LPCSTR,
    pPropertySet: *mut IMimePropertySet,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    E_NOTIMPL
}

unsafe extern "system" fn MimeBody_MoveProps(
    iface: *mut IMimeBody,
    cNames: ULONG,
    prgszName: *mut LPCSTR,
    pPropertySet: *mut IMimePropertySet,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_DeleteExcept(
    iface: *mut IMimeBody,
    cNames: ULONG,
    prgszName: *mut LPCSTR,
) -> HRESULT {
    let mut This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_QueryProp(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
    pszCriteria: LPCSTR,
    fSubString: boolean,
    fCaseSensitive: boolean,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_GetCharset(
    iface: *mut IMimeBody,
    phCharset: LPHCHARSET,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    *phCharset = core::ptr::null_mut();
    return S_OK;
}

unsafe extern "system" fn MimeBody_SetCharset(
    iface: *mut IMimeBody,
    hCharset: HCHARSET,
    applytype: CSETAPPLYTYPE,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn MimeBody_GetParameters(
    iface: *mut IMimeBody,
    pszName: LPCSTR,
    pcParams: *mut ULONG,
    pprgParam: *mut LPMIMEPARAMINFO,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut hr: HRESULT;
    let mut header: *mut header_t = core::ptr::null_mut();

    *pprgParam = core::ptr::null_mut();
    *pcParams = 0;

    hr = find_prop(This, pszName, &mut header);
    if hr != S_OK {
        return hr;
    }

    *pcParams = list_count(&mut (*header).params);
    if *pcParams != 0 {
        let mut alloc: *mut IMimeAllocator = core::ptr::null_mut();
        let mut param: *mut param_t;
        let mut info: *mut MIMEPARAMINFO;

        MimeOleGetAllocator(&mut alloc);

        info = IMimeAllocator_Alloc(
            alloc,
            ((*pcParams as usize) * core::mem::size_of::<MIMEPARAMINFO>()) as SIZE_T,
        ) as *mut MIMEPARAMINFO;
        *pprgParam = info;
        param = ((*header).params.next as *mut u8)
            .sub(core::mem::offset_of!(param_t, entry)) as *mut param_t;
        while &mut (*param).entry as *mut _ != &mut (*header).params as *mut _ {
            let mut len: i32;

            len = strlen((*param).name) as i32 + 1;
            (*info).pszName = IMimeAllocator_Alloc(alloc, (len) as SIZE_T) as LPSTR;
            memcpy(((*info).pszName).cast(), ((*param).name).cast_const().cast(), len as usize);
            len = strlen((*param).value) as i32 + 1;
            (*info).pszData = IMimeAllocator_Alloc(alloc, (len) as SIZE_T) as LPSTR;
            memcpy(((*info).pszData).cast(), ((*param).value).cast_const().cast(), len as usize);
            info = info.add(1);
            param = ((*param).entry.next as *mut u8)
                .sub(core::mem::offset_of!(param_t, entry)) as *mut param_t;
        }
        IMimeAllocator_Release(alloc);
    }
    S_OK
}

unsafe extern "system" fn MimeBody_IsContentType(
    iface: *mut IMimeBody,
    pszPriType: LPCSTR,
    pszSubType: LPCSTR,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    if !pszPriType.is_null() {
        let mut pri: *const i8 = (*This).content_pri_type as *const i8;
        if pri.is_null() {
            pri = b"text\0".as_ptr() as *const i8;
        }
        if lstrcmpiA(pri as LPCSTR, pszPriType) != 0 {
            return S_FALSE;
        }
    }

    if !pszSubType.is_null() {
        let mut sub: *const i8 = (*This).content_sub_type as *const i8;
        if sub.is_null() {
            sub = b"plain\0".as_ptr() as *const i8;
        }
        if lstrcmpiA(sub as LPCSTR, pszSubType) != 0 {
            return S_FALSE;
        }
    }

    return S_OK;
}

unsafe extern "system" fn MimeBody_BindToObject(
    iface: *mut IMimeBody,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_Clone(
    iface: *mut IMimeBody,
    ppPropertySet: *mut *mut IMimePropertySet,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    E_NOTIMPL
}
unsafe extern "system" fn MimeBody_SetOption(
    iface: *mut IMimeBody,
    oid: TYPEDID,
    pValue: LPCPROPVARIANT,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut hr: HRESULT = E_NOTIMPL;

    if (*pValue).vt != TYPEDID_TYPE!(oid) {
        WARN!("Called with vartype %04x and oid %08lx\n", (*pValue).vt as core::ffi::c_uint, oid);
        return E_INVALIDARG;
    }

    match (oid) as i32 {
        OID_SECURITY_HWND_OWNER => {
            FIXME!("OID_SECURITY_HWND_OWNER (value %08lx): ignoring\n", (*pValue).__bindgen_anon_1.ulVal);
            hr = S_OK;
        }
        OID_TRANSMIT_BODY_ENCODING => {
            FIXME!("OID_TRANSMIT_BODY_ENCODING (value %08lx): ignoring\n", (*pValue).__bindgen_anon_1.ulVal);
            hr = S_OK;
        }
        _ => {
            FIXME!("Unhandled oid %08lx\n", oid);
        }
    }

    return hr;
}

unsafe extern "system" fn MimeBody_GetOption(
    iface: *mut IMimeBody,
    oid: TYPEDID,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    E_NOTIMPL
}

unsafe extern "system" fn MimeBody_EnumProps(
    iface: *mut IMimeBody,
    dwFlags: DWORD,
    ppEnum: *mut *mut IMimeEnumProperties,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_IsType(
    iface: *mut IMimeBody,
    bodytype: IMSGBODYTYPE,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    match bodytype {
        IBT_EMPTY => {
            return if !(*This).data.is_null() { S_FALSE } else { S_OK };
        }
        _ => {
            FIXME!("Unimplemented bodytype %d - returning S_OK\n", bodytype);
        }
    }
    return S_OK;
}

unsafe extern "system" fn MimeBody_SetDisplayName(
    iface: *mut IMimeBody,
    pszDisplay: LPCSTR,
) -> HRESULT {
    let mut This: *mut MimeBody = impl_from_IMimeBody(iface);
    FIXME!("(%p)->(%s) stub\n", This, debugstr_a(pszDisplay));
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_GetDisplayName(
    iface: *mut IMimeBody,
    ppszDisplay: *mut LPSTR,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    E_NOTIMPL
}

unsafe extern "system" fn MimeBody_GetOffsets(
    iface: *mut IMimeBody,
    pOffsets: LPBODYOFFSETS,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    *pOffsets = (*This).body_offsets;

    if (*This).body_offsets.cbBodyEnd == 0 {
        return (MIME_E_NO_DATA) as HRESULT;
    }
    return S_OK;
}

unsafe extern "system" fn MimeBody_GetCurrentEncoding(
    iface: *mut IMimeBody,
    pietEncoding: *mut ENCODINGTYPE,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    *pietEncoding = (*This).encoding;
    return S_OK;
}
unsafe extern "system" fn MimeBody_SetCurrentEncoding(
    iface: *mut IMimeBody,
    ietEncoding: ENCODINGTYPE,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    (*This).encoding = ietEncoding;
    return S_OK;
}

unsafe extern "system" fn MimeBody_GetEstimatedSize(
    iface: *mut IMimeBody,
    ietEncoding: ENCODINGTYPE,
    pcbSize: *mut ULONG,
) -> HRESULT {
    let mut This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_GetDataHere(
    iface: *mut IMimeBody,
    ietEncoding: ENCODINGTYPE,
    pStream: *mut IStream,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn decode_base64(input: *mut IStream, ret_stream: *mut *mut IStream) -> HRESULT {
    let mut ptr: *const u8;
    let mut end: *const u8;
    let mut buf: [u8; 1024] = [0; 1024];
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut ret: *mut u8;
    let mut in_: [u8; 4] = [0; 4];
    let mut output: *mut IStream = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut n: i32 = 0;
    let mut hres: HRESULT;

    pos.QuadPart = 0;
    hres = IStream_Seek(input, pos, STREAM_SEEK_SET, core::ptr::null_mut());
    if hres < 0 {
        return hres;
    }

    hres = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, &mut output);
    if hres < 0 {
        return hres;
    }

    while true {
        hres = IStream_Read(
            input,
            buf.as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of::<[u8; 1024]>() as ULONG,
            &mut size,
        );
        if hres < 0 || size == 0 {
            break;
        }

        ret = buf.as_mut_ptr();
        ptr = ret;
        end = buf.as_ptr().add(size as usize);

        while true {
            /* skip invalid chars */
            while ptr < end
                && (*ptr as usize >= ARRAY_SIZE!(base64_decode_table) as usize
                    || base64_decode_table[*ptr as usize] == -(1) as i8)
            {
                ptr = ptr.add(1);
            }
            if ptr == end {
                break;
            }

            in_[n as usize] = base64_decode_table[*ptr as usize] as u8;
            ptr = ptr.add(1);
            n += 1;
            match n {
                2 => {
                    *ret = (in_[0] << 2)
                        | (in_[1] >> 4);
                    ret = ret.add(1);
                    continue;
                }
                3 => {
                    *ret = (in_[1] << 4)
                        | (in_[2] >> 2);
                    ret = ret.add(1);
                    continue;
                }
                4 => {
                    *ret = ((in_[2] << 6)
                        & 0xc0)
                        | in_[3];
                    ret = ret.add(1);
                    n = 0;
                }
                _ => {}
            }
        }

        if ret > buf.as_mut_ptr() {
            hres = IStream_Write(
                output,
                buf.as_ptr() as *const core::ffi::c_void,
                ret.offset_from(buf.as_mut_ptr()) as ULONG,
                core::ptr::null_mut(),
            );
            if hres < 0 {
                break;
            }
        }
    }

    if hres >= 0 {
        hres = IStream_Seek(output, pos, STREAM_SEEK_SET, core::ptr::null_mut());
    }
    if hres < 0 {
        IStream_Release(output);
        return hres;
    }

    *ret_stream = output;
    S_OK
}

unsafe extern "C" fn hex_digit(c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if '0' as i32 <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= '9' as i32 {
        return c as ::core::ffi::c_int - '0' as i32;
    }
    if 'A' as i32 <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'F' as i32 {
        return c as ::core::ffi::c_int - 'A' as i32 + 10;
    }
    if 'a' as i32 <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'f' as i32 {
        return c as ::core::ffi::c_int - 'a' as i32 + 10;
    }
    return -1;
}

unsafe extern "C" fn decode_qp(input: *mut IStream, ret_stream: *mut *mut IStream) -> HRESULT {
    let mut ptr: *const u8;
    let mut end: *const u8;
    let mut ret: *mut u8;
    let mut prev: u8 = 0;
    let mut buf: [u8; 1024] = [0; 1024];
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut output: *mut IStream = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut n: i32 = -1;
    let mut hres: HRESULT;

    pos.QuadPart = 0;
    hres = IStream_Seek(input, pos, STREAM_SEEK_SET, core::ptr::null_mut());
    if hres < 0 {
        return hres;
    }

    hres = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, &mut output);
    if hres < 0 {
        return hres;
    }

    while true {
        hres = IStream_Read(input, buf.as_mut_ptr() as *mut _, buf.len() as ULONG, &mut size);
        if hres < 0 || size == 0 {
            break;
        }

        ret = buf.as_mut_ptr();
        ptr = ret;
        end = buf.as_ptr().add(size as usize);

        while ptr < end {
            let byte: u8 = *ptr;
            ptr = ptr.add(1);

            match n {
                x if x == -1 => {
                    if byte == b'=' {
                        n = 0;
                    } else {
                        *ret = byte;
                        ret = ret.add(1);
                    }
                    continue;
                }
                x if x == 0 => {
                    prev = byte;
                    n = 1;
                    continue;
                }
                x if x == 1 => {
                    if prev != b'\r' || byte != b'\n' {
                        let h1 = hex_digit(prev as _);
                        let h2 = hex_digit(byte as _);
                        if h1 != -1 && h2 != -1 {
                            *ret = ((h1 << 4) | h2) as u8;
                        } else {
                            *ret = b'=';
                        }
                        ret = ret.add(1);
                    }
                    n = -1;
                    continue;
                }
                _ => {}
            }
        }

        if ret > buf.as_mut_ptr() {
            hres = IStream_Write(output, buf.as_ptr() as *const _, ret.offset_from(buf.as_ptr()) as ULONG, core::ptr::null_mut());
            if hres < 0 {
                break;
            }
        }
    }

    if hres >= 0 {
        hres = IStream_Seek(output, pos, STREAM_SEEK_SET, core::ptr::null_mut());
    }
    if hres < 0 {
        IStream_Release(output);
        return hres;
    }

    *ret_stream = output;
    S_OK
}
unsafe extern "system" fn MimeBody_GetData(
    iface: *mut IMimeBody,
    ietEncoding: ENCODINGTYPE,
    ppStream: *mut *mut IStream,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    let mut start: ULARGE_INTEGER = core::mem::zeroed();
    let mut size: ULARGE_INTEGER = core::mem::zeroed();
    let mut hres: HRESULT;

    TRACE!("(%p)->(%d %p)\n", This, ietEncoding as u32, ppStream);

    if (*This).encoding as u32 != ietEncoding as u32 {
        match (*This).encoding as u32 {
            IET_BASE64 => {
                hres = decode_base64((*This).data as *mut IStream, ppStream);
            }
            IET_QP => {
                hres = decode_qp((*This).data as *mut IStream, ppStream);
            }
            _ => {
                FIXME!("Decoding %d is not supported.\n", (*This).encoding as u32);
                hres = S_FALSE;
            }
        }
        if ietEncoding as u32 != IET_BINARY as u32 {
            FIXME!("Encoding %d is not supported.\n", ietEncoding as u32);
        }
        if hres != S_FALSE {
            return hres;
        }
    }

    start.QuadPart = 0 as u64;
    hres = get_stream_size((*This).data as *mut IStream, &mut size);
    if hres >= 0 {
        hres = create_sub_stream((*This).data as *mut IStream, start, size, ppStream);
    }
    return hres;
}

unsafe extern "system" fn MimeBody_SetData(
    iface: *mut IMimeBody,
    ietEncoding: ENCODINGTYPE,
    pszPriType: LPCSTR,
    pszSubType: LPCSTR,
    riid: REFIID,
    pvObject: LPVOID,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    if ((IsEqualIID!(riid, &IID_IStream)) != 0) {
        IStream_AddRef(pvObject as *mut IStream);
    } else {
        return E_INVALIDARG;
    }

    if !(*This).data.is_null() {
        release_data(&mut (*This).data_iid, (*This).data);
    }

    (*This).data_iid = *riid;
    (*This).data = pvObject;

    IMimeBody_SetCurrentEncoding(iface, ietEncoding);

    S_OK
}
unsafe extern "system" fn MimeBody_EmptyData(iface: *mut IMimeBody) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    FIXME!("(%p)->() stub\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_CopyTo(
    iface: *mut IMimeBody,
    pBody: *mut IMimeBody,
) -> HRESULT {
    let mut This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_GetTransmitInfo(
    iface: *mut IMimeBody,
    pTransmitInfo: LPTRANSMITINFO,
) -> HRESULT {
    let mut This: *mut MimeBody = impl_from_IMimeBody(iface);
    E_NOTIMPL
}

unsafe extern "system" fn MimeBody_SaveToFile(
    iface: *mut IMimeBody,
    ietEncoding: ENCODINGTYPE,
    pszFilePath: LPCSTR,
) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn MimeBody_GetHandle(iface: *mut IMimeBody, phBody: LPHBODY) -> HRESULT {
    let This: *mut MimeBody = impl_from_IMimeBody(iface);

    if phBody.is_null() {
        return E_INVALIDARG;
    }

    *phBody = (*This).handle;
    return if !(*This).handle.is_null() { S_OK } else { (MIME_E_NO_DATA) as i32 };
}

unsafe extern "C" fn MimeBody_set_offsets(body: *mut MimeBody, offsets: *const BODYOFFSETS) -> HRESULT {
    (*body).body_offsets = *offsets;
    S_OK
}

unsafe extern "C" fn mimebody_create() -> *mut MimeBody {
    let mut This: *mut MimeBody = malloc(core::mem::size_of::<MimeBody>() as size_t) as *mut MimeBody;
    let mut body_offsets: BODYOFFSETS = core::mem::zeroed();
    if This.is_null() {
        return core::ptr::null_mut();
    }

    (*This).IMimeBody_iface.lpVtbl = &raw mut body_vtbl;
    (*This).ref_ = 1 as LONG;
    (*This).handle = core::ptr::null_mut();
    list_init(&raw mut (*This).headers);
    list_init(&raw mut (*This).new_props);
    (*This).next_prop_id = FIRST_CUSTOM_PROP_ID as DWORD;
    (*This).content_pri_type = core::ptr::null_mut();
    (*This).content_sub_type = core::ptr::null_mut();
    (*This).encoding = IET_7BIT;
    (*This).data = core::ptr::null_mut();
    (*This).data_iid = GUID_NULL; // guiddef.h: `#define IID_NULL GUID_NULL`

    body_offsets.cbBoundaryStart = 0 as DWORD;
    body_offsets.cbHeaderStart = body_offsets.cbBoundaryStart;
    body_offsets.cbBodyStart = 0 as DWORD;
    body_offsets.cbBodyEnd = body_offsets.cbBodyStart;
    MimeBody_set_offsets(This, &raw mut body_offsets);

    return This;
}
#[no_mangle]
pub unsafe extern "C" fn MimeBody_create(outer: *mut IUnknown, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut mb: *mut MimeBody;

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    mb = mimebody_create();
    if !mb.is_null() {
        *ppv = core::ptr::addr_of_mut!((*mb).IMimeBody_iface) as *mut core::ffi::c_void;
        return S_OK;
    } else {
        *ppv = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
}

unsafe extern "C" fn impl_from_IMimeMessage(iface: *mut IMimeMessage) -> *mut MimeMessage {
    return CONTAINING_RECORD!(iface, MimeMessage, IMimeMessage_iface);
}

unsafe extern "system" fn MimeMessage_QueryInterface(iface: *mut IMimeMessage, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%p)->(%s, %p)\n", iface, debugstr_guid(riid), ppv);
    if ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IPersist)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IPersistStreamInit)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IMimeMessageTree)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IMimeMessage)) != 0)
    {
        *ppv = iface as *mut core::ffi::c_void;
        IMimeMessage_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn MimeMessage_AddRef(iface: *mut IMimeMessage) -> ULONG {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let ref_: ULONG = InterlockedIncrement(&raw mut (*This).ref_) as ULONG;

    return ref_;
}

unsafe extern "C" fn empty_body_list(list: *mut list) {
    let mut body: *mut body_t = core::ptr::null_mut::<body_t>();
    let mut cursor2: *mut body_t = core::ptr::null_mut::<body_t>();
    body = ((*list).next as *mut i8).offset(
        -(core::mem::offset_of!(body_t, entry) as usize as isize),
    ) as *mut body_t;
    cursor2 = ((*body).entry.next as *mut i8).offset(
        -(core::mem::offset_of!(body_t, entry) as usize as isize),
    ) as *mut body_t;
    while core::ptr::addr_of_mut!((*body).entry) != list {
        empty_body_list(core::ptr::addr_of_mut!((*body).children));
        list_remove(core::ptr::addr_of_mut!((*body).entry));
        IMimeBody_Release(core::ptr::addr_of_mut!((*(*body).mime_body).IMimeBody_iface));
        free(body as *mut core::ffi::c_void);
        body = cursor2;
        cursor2 = ((*body).entry.next as *mut i8).offset(
            -(core::mem::offset_of!(body_t, entry) as usize as isize),
        ) as *mut body_t;
    }
}

unsafe extern "system" fn MimeMessage_Release(iface: *mut IMimeMessage) -> ULONG {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let ref_: ULONG = InterlockedDecrement(&raw mut (*This).ref_) as ULONG;

    if ref_ == 0 {
        empty_body_list(&raw mut (*This).body_tree);

        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}
unsafe extern "system" fn MimeMessage_GetClassID(
    iface: *mut IMimeMessage,
    pClassID: *mut CLSID,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, pClassID);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_IsDirty(iface: *mut IMimeMessage) -> HRESULT {
    FIXME!("(%p)->()\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn new_body_entry(
    mut mime_body: *mut MimeBody,
    mut index: DWORD,
    mut parent: *mut body_t,
) -> *mut body_t {
    let mut body: *mut body_t = malloc(::core::mem::size_of::<body_t>()) as *mut body_t;
    if !body.is_null() {
        (*body).mime_body = mime_body;
        (*body).index = index;
        list_init(&raw mut (*body).children);
        (*body).parent = parent;

        (*mime_body).handle = UlongToHandle!((*body).index) as HBODY;
    }
    return body;
}

unsafe extern "C" fn create_body_offset_list(stm: *mut IStream, boundary: *const ::core::ffi::c_char, body_offsets: *mut list) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut read: DWORD = 0;
    let mut boundary_start: DWORD = 0;
    let mut boundary_len: ::core::ffi::c_int = strlen(boundary as *const _) as ::core::ffi::c_int;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut overlap: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut start: DWORD = 0 as DWORD;
    let mut overlap_no: DWORD = 0;
    let mut cur_body: *mut offset_entry_t = ::core::ptr::null_mut();
    let mut is_first_line: BOOL = TRUE as BOOL;
    let mut cur: ULARGE_INTEGER = core::mem::zeroed();
    let mut zero: LARGE_INTEGER = core::mem::zeroed();

    list_init(body_offsets);

    overlap_no = (boundary_len + 5 as ::core::ffi::c_int) as DWORD;

    buf = malloc((overlap_no + PARSER_BUF_SIZE as DWORD + 1 as DWORD) as size_t) as *mut ::core::ffi::c_char;
    overlap = buf;

    zero.QuadPart = 0 as LONGLONG;
    hr = IStream_Seek(stm, zero, STREAM_SEEK_CUR as DWORD, &mut cur);
    start = cur.__bindgen_anon_1.LowPart;

    's_end: loop {
        hr = IStream_Read(stm, overlap as *mut ::core::ffi::c_void, PARSER_BUF_SIZE as ULONG, &mut read);
        if hr < 0 as HRESULT {
            break 's_end;
        }
        if read == 0 as DWORD {
            break 's_end;
        }
        *overlap.offset(read as isize) = 0;

        ptr = buf;
        while 1 != 0 {
            if is_first_line != 0 {
                is_first_line = FALSE as BOOL;
            } else {
                ptr = strstr(ptr, b"\r\n\0".as_ptr() as *const ::core::ffi::c_char);
                if ptr.is_null() {
                    break;
                }
                ptr = ptr.offset(2 as isize);
            }

            boundary_start = (start as isize + ptr.offset_from(buf)) as DWORD;

            if *ptr as ::core::ffi::c_int == '-' as i32
                && *ptr.offset(1 as isize) as ::core::ffi::c_int == '-' as i32
                && memcmp(ptr.offset(2 as isize) as *const ::core::ffi::c_void, boundary as *const ::core::ffi::c_void, boundary_len as size_t) == 0
            {
                ptr = ptr.offset((boundary_len + 2 as ::core::ffi::c_int) as isize);

                if *ptr as ::core::ffi::c_int == '\r' as i32
                    && *ptr.offset(1 as isize) as ::core::ffi::c_int == '\n' as i32
                {
                    ptr = ptr.offset(2 as isize);
                    if !cur_body.is_null() {
                        (*cur_body).offsets.cbBodyEnd = boundary_start.wrapping_sub(2 as DWORD);
                        list_add_tail(body_offsets, &mut (*cur_body).entry);
                    }
                    cur_body = malloc(core::mem::size_of::<offset_entry_t>() as size_t) as *mut offset_entry_t;
                    (*cur_body).offsets.cbBoundaryStart = boundary_start;
                    (*cur_body).offsets.cbHeaderStart = (start as isize + ptr.offset_from(buf)) as DWORD;
                } else if *ptr as ::core::ffi::c_int == '-' as i32
                    && *ptr.offset(1 as isize) as ::core::ffi::c_int == '-' as i32
                {
                    if !cur_body.is_null() {
                        (*cur_body).offsets.cbBodyEnd = boundary_start.wrapping_sub(2 as DWORD);
                        list_add_tail(body_offsets, &mut (*cur_body).entry);
                        break 's_end;
                    }
                }
            }
        }

        if overlap == buf {
            memmove(buf as *mut ::core::ffi::c_void, buf.offset((PARSER_BUF_SIZE as isize) - overlap_no as isize) as *const ::core::ffi::c_void, overlap_no as size_t);
            overlap = buf.offset(overlap_no as isize);
            start = start.wrapping_add(read.wrapping_sub(overlap_no));
        } else {
            memmove(buf as *mut ::core::ffi::c_void, buf.offset(PARSER_BUF_SIZE as isize) as *const ::core::ffi::c_void, overlap_no as size_t);
            start = start.wrapping_add(read);
        }

        if !(1 != 0) {
            break 's_end;
        }
    }

    free(buf as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn create_sub_body(
    msg: *mut MimeMessage,
    pStm: *mut IStream,
    offset: *mut BODYOFFSETS,
    parent: *mut body_t,
) -> *mut body_t {
    let mut start: ULARGE_INTEGER = core::mem::zeroed();
    let mut length: ULARGE_INTEGER = core::mem::zeroed();
    let mut mime_body: *mut MimeBody = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut body: *mut body_t;
    let mut pos: LARGE_INTEGER = core::mem::zeroed();

    pos.QuadPart = (*offset).cbHeaderStart as _;
    IStream_Seek(pStm, pos, STREAM_SEEK_SET, core::ptr::null_mut());

    mime_body = mimebody_create();
    IMimeBody_Load(core::ptr::addr_of_mut!((*mime_body).IMimeBody_iface), pStm);

    pos.QuadPart = 0;
    hr = IStream_Seek(pStm, pos, STREAM_SEEK_CUR, core::ptr::addr_of_mut!(start));
    (*offset).cbBodyStart = start.QuadPart as _;
    if !parent.is_null() {
        MimeBody_set_offsets(mime_body, offset);
    }

    length.QuadPart = ((*offset).cbBodyEnd - (*offset).cbBodyStart) as _;
    create_sub_stream(
        pStm,
        start,
        length,
        core::ptr::addr_of_mut!((*mime_body).data) as *mut *mut IStream,
    );
    (*mime_body).data_iid = IID_IStream;

    let idx = (*msg).next_index;
    (*msg).next_index = (*msg).next_index.wrapping_add(1);
    body = new_body_entry(mime_body, idx, parent);

    if IMimeBody_IsContentType(
        core::ptr::addr_of_mut!((*mime_body).IMimeBody_iface),
        b"multipart\0".as_ptr() as *const i8,
        core::ptr::null(),
    ) == S_OK
    {
        let mut param_info: *mut MIMEPARAMINFO = core::ptr::null_mut();
        let mut count: ULONG = core::mem::zeroed();
        let mut i: ULONG;
        let mut alloc: *mut IMimeAllocator = core::ptr::null_mut();

        hr = IMimeBody_GetParameters(
            core::ptr::addr_of_mut!((*mime_body).IMimeBody_iface),
            b"Content-Type\0".as_ptr() as *const i8,
            core::ptr::addr_of_mut!(count),
            core::ptr::addr_of_mut!(param_info),
        );
        if hr != S_OK || count == 0 {
            return body;
        }

        MimeOleGetAllocator(core::ptr::addr_of_mut!(alloc));

        i = 0;
        while i < count {
            if lstrcmpiA(
                (*param_info.add(i as usize)).pszName,
                b"boundary\0".as_ptr() as *const i8,
            ) == 0
            {
                let mut offset_list: list = core::mem::zeroed();
                let mut cur: *mut offset_entry_t;
                let mut cursor2: *mut offset_entry_t;
                hr = create_body_offset_list(
                    pStm,
                    (*param_info.add(i as usize)).pszData,
                    core::ptr::addr_of_mut!(offset_list),
                );
                cur = CONTAINING_RECORD!(offset_list.next, offset_entry_t, entry);
                cursor2 = CONTAINING_RECORD!((*cur).entry.next, offset_entry_t, entry);
                while core::ptr::addr_of_mut!((*cur).entry) != core::ptr::addr_of_mut!(offset_list) {
                    let mut sub_body: *mut body_t;

                    sub_body = create_sub_body(msg, pStm, core::ptr::addr_of_mut!((*cur).offsets), body);
                    list_add_tail(core::ptr::addr_of_mut!((*body).children), core::ptr::addr_of_mut!((*sub_body).entry));
                    list_remove(core::ptr::addr_of_mut!((*cur).entry));
                    free(cur as *mut core::ffi::c_void);
                    cur = cursor2;
                    cursor2 = CONTAINING_RECORD!((*cur).entry.next, offset_entry_t, entry);
                }
                break;
            }
            i = i.wrapping_add(1);
        }
        IMimeAllocator_FreeParamInfoArray(alloc, count, param_info, (TRUE) as boolean);
        IMimeAllocator_Release(alloc);
    }
    body
}

unsafe extern "system" fn MimeMessage_Load(iface: *mut IMimeMessage, pStm: *mut IStream) -> HRESULT {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let mut root_body: *mut body_t;
    let mut offsets: BODYOFFSETS = core::mem::zeroed();
    let mut cur: ULARGE_INTEGER = core::mem::zeroed();
    let mut zero: LARGE_INTEGER = core::mem::zeroed();

    if !(*This).stream.is_null() {
        return E_FAIL;
    }

    empty_body_list(core::ptr::addr_of_mut!((*This).body_tree));

    IStream_AddRef(pStm);
    (*This).stream = pStm;
    offsets.cbBoundaryStart = 0;
    offsets.cbHeaderStart = offsets.cbBoundaryStart;
    offsets.cbBodyStart = 0;
    offsets.cbBodyEnd = offsets.cbBodyStart;

    root_body = create_sub_body(This, pStm, core::ptr::addr_of_mut!(offsets), core::ptr::null_mut());

    zero.QuadPart = 0;
    IStream_Seek(pStm, zero, STREAM_SEEK_END, core::ptr::addr_of_mut!(cur));
    offsets.cbBodyEnd = cur.__bindgen_anon_1.LowPart;
    MimeBody_set_offsets((*root_body).mime_body, core::ptr::addr_of_mut!(offsets));

    list_add_head(core::ptr::addr_of_mut!((*This).body_tree), core::ptr::addr_of_mut!((*root_body).entry));

    S_OK
}
unsafe extern "system" fn MimeMessage_Save(
    iface: *mut IMimeMessage,
    pStm: *mut IStream,
    fClearDirty: BOOL,
) -> HRESULT {
    // FIXME("(%p)->(%p, %s)\n", iface, pStm, fClearDirty ? "TRUE" : "FALSE");
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetSizeMax(
    iface: *mut IMimeMessage,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, pcbSize);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_InitNew(iface: *mut IMimeMessage) -> HRESULT {
    FIXME!("(%p)->()\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn MimeMessage_GetMessageSource(iface: *mut IMimeMessage, ppStream: *mut *mut IStream, dwFlags: DWORD) -> HRESULT {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    IStream_AddRef((*This).stream);
    *ppStream = (*This).stream;
    return S_OK;
}
unsafe extern "system" fn MimeMessage_GetMessageSize(
    iface: *mut IMimeMessage,
    pcbSize: *mut ULONG,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, 0x%lx)\n", iface, pcbSize, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_LoadOffsetTable(
    iface: *mut IMimeMessage,
    pStream: *mut IStream,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, pStream);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_SaveOffsetTable(
    iface: *mut IMimeMessage,
    pStream: *mut IStream,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, 0x%lx)\n", iface, pStream, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetFlags(
    iface: *mut IMimeMessage,
    pdwFlags: *mut DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, pdwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_Commit(
    iface: *mut IMimeMessage,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(0x%lx)\n", iface, dwFlags);
    S_OK
}
unsafe extern "system" fn MimeMessage_HandsOffStorage(iface: *mut IMimeMessage) -> HRESULT {
    FIXME!("(%p)->()\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn find_body(
    list: *mut list,
    hbody: HBODY,
    body: *mut *mut body_t,
) -> HRESULT {
    let mut cur: *mut body_t = ::core::ptr::null_mut::<body_t>();
    let mut hr: HRESULT;

    if hbody == HBODY_ROOT {
        *body = (list_head(list) as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(body_t, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut body_t;
        return S_OK;
    }

    cur = ((*list).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(body_t, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut body_t;
    while &raw mut (*cur).entry != list {
        if (*cur).index == HandleToUlong!(hbody as *const ::core::ffi::c_void) {
            *body = cur;
            return S_OK;
        }
        hr = find_body(&raw mut (*cur).children, hbody, body);
        if hr == S_OK {
            return S_OK;
        }
        cur = ((*cur).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(body_t, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut body_t;
    }
    return S_FALSE;
}
unsafe extern "system" fn MimeMessage_BindToObject(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let mut hr: HRESULT;
    let mut body: *mut body_t = core::mem::zeroed();

    hr = find_body(core::ptr::addr_of_mut!((*This).body_tree), hBody, core::ptr::addr_of_mut!(body));

    if hr != S_OK {
        return hr;
    }

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IMimeBody)) != 0 {
        IMimeBody_AddRef(core::ptr::addr_of_mut!((*(*body).mime_body).IMimeBody_iface));
        *ppvObject = core::ptr::addr_of_mut!((*(*body).mime_body).IMimeBody_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    E_NOINTERFACE
}
unsafe extern "system" fn MimeMessage_SaveBody(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    dwFlags: DWORD,
    pStream: *mut IStream,
) -> HRESULT {
    FIXME!("(%p)->(%p, 0x%lx, %p)\n", iface, hBody, dwFlags, pStream);
    E_NOTIMPL
}

unsafe extern "C" fn get_body(
    msg: *mut MimeMessage,
    location: BODYLOCATION,
    pivot: HBODY,
    out: *mut *mut body_t,
) -> HRESULT {
    let root: *mut body_t = (list_head(&raw mut (*msg).body_tree) as *mut u8)
        .offset(-(core::mem::offset_of!(body_t, entry) as isize)) as *mut body_t;
    let mut body: *mut body_t = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut list: *mut list;

    if location == IBL_ROOT {
        *out = root;
        return S_OK;
    }

    hr = find_body(&raw mut (*msg).body_tree, pivot, &raw mut body);

    if hr == S_OK {
        match location {
            IBL_PARENT => {
                if !(*body).parent.is_null() {
                    *out = (*body).parent;
                } else {
                    hr = (MIME_E_NOT_FOUND) as HRESULT;
                }
            }
            IBL_FIRST => {
                list = list_head(&raw mut (*body).children);
                if !list.is_null() {
                    *out = (list as *mut u8).offset(-(core::mem::offset_of!(body_t, entry) as isize))
                        as *mut body_t;
                } else {
                    hr = (MIME_E_NOT_FOUND) as HRESULT;
                }
            }
            IBL_LAST => {
                list = list_tail(&raw mut (*body).children);
                if !list.is_null() {
                    *out = (list as *mut u8).offset(-(core::mem::offset_of!(body_t, entry) as isize))
                        as *mut body_t;
                } else {
                    hr = (MIME_E_NOT_FOUND) as HRESULT;
                }
            }
            IBL_NEXT => {
                list = list_next(&raw mut (*(*body).parent).children, &raw mut (*body).entry);
                if !list.is_null() {
                    *out = (list as *mut u8).offset(-(core::mem::offset_of!(body_t, entry) as isize))
                        as *mut body_t;
                } else {
                    hr = (MIME_E_NOT_FOUND) as HRESULT;
                }
            }
            IBL_PREVIOUS => {
                list = list_prev(&raw mut (*(*body).parent).children, &raw mut (*body).entry);
                if !list.is_null() {
                    *out = (list as *mut u8).offset(-(core::mem::offset_of!(body_t, entry) as isize))
                        as *mut body_t;
                } else {
                    hr = (MIME_E_NOT_FOUND) as HRESULT;
                }
            }
            _ => {
                hr = E_FAIL;
            }
        }
    }

    hr
}
unsafe extern "system" fn MimeMessage_InsertBody(
    iface: *mut IMimeMessage,
    location: BODYLOCATION,
    hPivot: HBODY,
    phBody: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%d, %p, %p)\n", iface, location, hPivot, phBody);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetBody(
    iface: *mut IMimeMessage,
    location: BODYLOCATION,
    hPivot: HBODY,
    phBody: *mut HBODY,
) -> HRESULT {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let mut body: *mut body_t = core::ptr::null_mut();
    let mut hr: HRESULT;

    if phBody.is_null() {
        return E_INVALIDARG;
    }

    *phBody = core::ptr::null_mut();

    hr = get_body(This, location, hPivot, &mut body);

    if hr == S_OK {
        *phBody = UlongToHandle!((*body).index);
    }

    return hr;
}
unsafe extern "system" fn MimeMessage_DeleteBody(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, %08lx)\n", iface, hBody, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_MoveBody(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    location: BODYLOCATION,
) -> HRESULT {
    FIXME!("(%p)->(%d)\n", iface, location);
    E_NOTIMPL
}

unsafe extern "C" fn count_children(body: *mut body_t, recurse: boolean, count: *mut ULONG) {
    let mut child: *mut body_t = ::core::ptr::null_mut::<body_t>();
    child = ((*body).children.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(body_t, entry) as isize),
    ) as *mut body_t;
    while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of_mut!((*body).children) {
        *count = (*count).wrapping_add(1);
        if recurse != 0 {
            count_children(child, recurse, count);
        }
        child = ((*child).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(body_t, entry) as isize),
        ) as *mut body_t;
    }
}

unsafe extern "system" fn MimeMessage_CountBodies(
    iface: *mut IMimeMessage,
    hParent: HBODY,
    fRecurse: boolean,
    pcBodies: *mut ULONG,
) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let mut body: *mut body_t = core::ptr::null_mut();

    hr = find_body(core::ptr::addr_of_mut!((*This).body_tree), hParent, &mut body);
    if hr != S_OK {
        return hr;
    }

    *pcBodies = 1;
    count_children(body, fRecurse, pcBodies);

    return S_OK;
}

unsafe extern "C" fn find_next(
    This: *mut MimeMessage,
    mut body: *mut body_t,
    find: *mut FINDBODY,
    out: *mut HBODY,
) -> HRESULT {
    let mut ptr: *mut list;
    let mut next: HBODY;
    loop {
        if body.is_null() {
            ptr = list_head(&raw mut (*This).body_tree);
        } else {
            ptr = list_head(&raw mut (*body).children);
            while ptr.is_null() {
                if (*body).parent.is_null() {
                    return (MIME_E_NOT_FOUND) as HRESULT;
                }
                ptr = list_next(&raw mut (*(*body).parent).children, &raw mut (*body).entry);
                if ptr.is_null() {
                    body = (*body).parent;
                }
            }
        }

        body = (ptr as *mut u8).sub(core::mem::offset_of!(body_t, entry)) as *mut body_t;
        next = UlongToHandle!((*body).index);
        (*find).dwReserved = (*body).index;
        if IMimeBody_IsContentType(
            &raw mut (*(*body).mime_body).IMimeBody_iface,
            (*find).pszPriType,
            (*find).pszSubType,
        ) == S_OK
        {
            *out = next;
            return S_OK;
        }
    }
    (MIME_E_NOT_FOUND) as i32
}

unsafe extern "system" fn MimeMessage_FindFirst(iface: *mut IMimeMessage, pFindBody: *mut FINDBODY, phBody: *mut HBODY) -> HRESULT {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);

    (*pFindBody).dwReserved = 0;
    return find_next(This, core::ptr::null_mut(), pFindBody, phBody);
}

unsafe extern "system" fn MimeMessage_FindNext(
    iface: *mut IMimeMessage,
    pFindBody: *mut FINDBODY,
    phBody: *mut HBODY,
) -> HRESULT {
    let This: *mut MimeMessage = impl_from_IMimeMessage(iface);
    let mut body: *mut body_t = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = find_body(
        core::ptr::addr_of_mut!((*This).body_tree),
        UlongToHandle!((*pFindBody).dwReserved) as HBODY,
        &mut body,
    );
    if hr != S_OK {
        return (MIME_E_NOT_FOUND) as HRESULT;
    }
    return find_next(This, body, pFindBody, phBody);
}
unsafe extern "system" fn MimeMessage_ResolveURL(
    iface: *mut IMimeMessage,
    hRelated: HBODY,
    pszBase: LPCSTR,
    pszURL: LPCSTR,
    dwFlags: DWORD,
    phBody: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%p, %s, %s, 0x%lx, %p)\n", iface, hRelated, pszBase, pszURL, dwFlags, phBody);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_ToMultipart(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pszSubType: LPCSTR,
    phMultipart: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%p, %s, %p)\n", iface, hBody, pszSubType, phMultipart);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetBodyOffsets(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pOffsets: LPBODYOFFSETS,
) -> HRESULT {
    FIXME!("(%p)->(%p, %p)\n", iface, hBody, pOffsets);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetCharset(
    iface: *mut IMimeMessage,
    phCharset: LPHCHARSET,
) -> HRESULT {
    WINE_FIXME!("(%p)->(%p)\n", iface, phCharset);
    *phCharset = core::ptr::null_mut();
    return S_OK;
}
unsafe extern "system" fn MimeMessage_SetCharset(
    iface: *mut IMimeMessage,
    hCharset: HCHARSET,
    applytype: CSETAPPLYTYPE,
) -> HRESULT {
    FIXME!("(%p)->(%p, %d)\n", iface, hCharset, applytype);
    E_NOTIMPL
}

unsafe extern "system" fn MimeMessage_IsBodyType(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    bodytype: IMSGBODYTYPE,
) -> HRESULT {
    TRACE!("(%p)->(%p, %d)\n", iface, hBody, bodytype);
    let mut hr: HRESULT;
    let mut mime_body: *mut IMimeBody = core::ptr::null_mut();

    hr = IMimeMessage_BindToObject(iface, hBody, &raw const IID_IMimeBody, &raw mut mime_body as *mut *mut core::ffi::c_void);
    if hr != S_OK {
        return hr;
    }

    hr = IMimeBody_IsType(mime_body, bodytype);
    MimeBody_Release(mime_body);
    return hr;
}

unsafe extern "system" fn MimeMessage_IsContentType(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pszPriType: LPCSTR,
    pszSubType: LPCSTR,
) -> HRESULT {
    TRACE!("(%p)->(%p, %s, %s)\n", iface, hBody, debugstr_a(pszPriType), debugstr_a(pszSubType));
    let mut hr: HRESULT;
    let mut mime_body: *mut IMimeBody = core::ptr::null_mut();

    hr = IMimeMessage_BindToObject(
        iface,
        hBody,
        core::ptr::addr_of!(IID_IMimeBody),
        core::ptr::addr_of_mut!(mime_body) as *mut LPVOID,
    );
    if ((hr) < 0) {
        return hr;
    }

    hr = IMimeBody_IsContentType(mime_body, pszPriType, pszSubType);
    IMimeBody_Release(mime_body);
    return hr;
}
unsafe extern "system" fn MimeMessage_QueryBodyProp(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pszName: LPCSTR,
    pszCriteria: LPCSTR,
    fSubString: boolean,
    fCaseSensitive: boolean,
) -> HRESULT {
    // FIXME("(%p)->(%p, %s, %s, %s, %s)\n", iface, hBody, pszName, pszCriteria, fSubString ? "TRUE" : "FALSE", fCaseSensitive ? "TRUE" : "FALSE");
    E_NOTIMPL
}

unsafe extern "system" fn MimeMessage_GetBodyProp(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pszName: LPCSTR,
    dwFlags: DWORD,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    TRACE!("(%p)->(%p, %s, 0x%lx, %p)\n", iface, hBody, pszName, dwFlags, pValue);
    let mut hr: HRESULT;
    let mut mime_body: *mut IMimeBody = core::ptr::null_mut();

    hr = IMimeMessage_BindToObject(iface, hBody, &raw const IID_IMimeBody, &raw mut mime_body as *mut *mut core::ffi::c_void);
    if hr != S_OK {
        return hr;
    }

    hr = IMimeBody_GetProp(mime_body, pszName, dwFlags, pValue);
    IMimeBody_Release(mime_body);

    return hr;
}
unsafe extern "system" fn MimeMessage_SetBodyProp(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pszName: LPCSTR,
    dwFlags: DWORD,
    pValue: LPCPROPVARIANT,
) -> HRESULT {
    FIXME!("(%p)->(%p, %s, 0x%lx, %p)\n", iface, hBody, pszName, dwFlags, pValue);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_DeleteBodyProp(
    iface: *mut IMimeMessage,
    hBody: HBODY,
    pszName: LPCSTR,
) -> HRESULT {
    FIXME!("(%p)->(%p, %s)\n", iface, hBody, pszName);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_SetOption(
    iface: *mut IMimeMessage,
    oid: TYPEDID,
    pValue: LPCPROPVARIANT,
) -> HRESULT {
    TRACE!("(%p)->(%08lx, %p)\n", iface, oid, pValue);
    let mut hr: HRESULT = S_OK;

    /* Message ID is checked before type.
     *  OID 0x4D -> 0x56 and 0x58 aren't defined but will filtered out later.
     */
    if TYPEDID_ID!(oid) < TYPEDID_ID!(OID_ALLOW_8BIT_HEADER) || TYPEDID_ID!(oid) > TYPEDID_ID!(OID_SECURITY_2KEY_CERT_BAG_64)
    {
        WARN!("oid (%08lx) out of range\n", oid);
        return (MIME_E_INVALID_OPTION_ID) as HRESULT;
    }

    if (*pValue).vt != TYPEDID_TYPE!(oid)
    {
        WARN!("Called with vartype %04x and oid %08lx\n", (*pValue).vt as core::ffi::c_uint, oid);
        return S_OK;
    }

    match (oid) as i32 {
        OID_HIDE_TNEF_ATTACHMENTS => {
            FIXME!("OID_HIDE_TNEF_ATTACHMENTS (value %d): ignoring\n", (*pValue).__bindgen_anon_1.boolVal as core::ffi::c_int);
        }
        OID_SHOW_MACBINARY => {
            FIXME!("OID_SHOW_MACBINARY (value %d): ignoring\n", (*pValue).__bindgen_anon_1.boolVal as core::ffi::c_int);
        }
        OID_SAVEBODY_KEEPBOUNDARY => {
            FIXME!("OID_SAVEBODY_KEEPBOUNDARY (value %d): ignoring\n", (*pValue).__bindgen_anon_1.boolVal as core::ffi::c_int);
        }
        OID_CLEANUP_TREE_ON_SAVE => {
            FIXME!("OID_CLEANUP_TREE_ON_SAVE (value %d): ignoring\n", (*pValue).__bindgen_anon_1.boolVal as core::ffi::c_int);
        }
        _ => {
            FIXME!("Unhandled oid %08lx\n", oid);
            hr = (MIME_E_INVALID_OPTION_ID) as HRESULT;
        }
    }

    return hr;
}
unsafe extern "system" fn MimeMessage_GetOption(
    iface: *mut IMimeMessage,
    oid: TYPEDID,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    FIXME!("(%p)->(%08lx, %p)\n", iface, oid, pValue);
    E_NOTIMPL
}

unsafe extern "system" fn MimeMessage_CreateWebPage(
    iface: *mut IMimeMessage,
    pRootStm: *mut IStream,
    pOptions: LPWEBPAGEOPTIONS,
    pCallback: *mut IMimeMessageCallback,
    ppMoniker: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!(
        "(%p)->(%p, %p, %p, %p)\n",
        iface,
        pRootStm,
        pOptions,
        pCallback,
        ppMoniker
    );
    *ppMoniker = core::ptr::null_mut();
    return E_NOTIMPL;
}
unsafe extern "system" fn MimeMessage_GetProp(
    iface: *mut IMimeMessage,
    pszName: LPCSTR,
    dwFlags: DWORD,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    FIXME!("(%p)->(%s, 0x%lx, %p)\n", iface, pszName, dwFlags, pValue);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_SetProp(
    iface: *mut IMimeMessage,
    pszName: LPCSTR,
    dwFlags: DWORD,
    pValue: LPCPROPVARIANT,
) -> HRESULT {
    FIXME!("(%p)->(%s, 0x%lx, %p)\n", iface, pszName, dwFlags, pValue);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_DeleteProp(
    iface: *mut IMimeMessage,
    pszName: LPCSTR,
) -> HRESULT {
    FIXME!("(%p)->(%s)\n", iface, pszName);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_QueryProp(
    iface: *mut IMimeMessage,
    pszName: LPCSTR,
    pszCriteria: LPCSTR,
    fSubString: boolean,
    fCaseSensitive: boolean,
) -> HRESULT {
    // FIXME("(%p)->(%s, %s, %s, %s)\n", iface, pszName, pszCriteria, fSubString ? "TRUE" : "FALSE", fCaseSensitive ? "TRUE" : "FALSE");
    E_NOTIMPL
}

unsafe extern "system" fn MimeMessage_GetTextBody(
    iface: *mut IMimeMessage,
    dwTxtType: DWORD,
    ietEncoding: ENCODINGTYPE,
    pStream: *mut *mut IStream,
    phBody: LPHBODY,
) -> HRESULT {
    TRACE!("(%p)->(%ld, %d, %p, %p)\n", iface, dwTxtType, ietEncoding, pStream, phBody);
    let mut hr: HRESULT;
    let mut hbody: HBODY = core::mem::zeroed();
    let mut find_struct: FINDBODY = core::mem::zeroed();
    let mut mime_body: *mut IMimeBody = core::mem::zeroed();
    static mut text: [u8; 5] = *b"text\0";
    static mut plain: [u8; 6] = *b"plain\0";
    static mut html: [u8; 5] = *b"html\0";

    find_struct.pszPriType = core::ptr::addr_of_mut!(text) as *mut u8 as *mut i8 as LPSTR;

    match dwTxtType {
        TXT_PLAIN => {
            find_struct.pszSubType = core::ptr::addr_of_mut!(plain) as *mut u8 as *mut i8 as LPSTR;
        }
        TXT_HTML => {
            find_struct.pszSubType = core::ptr::addr_of_mut!(html) as *mut u8 as *mut i8 as LPSTR;
        }
        _ => return (MIME_E_INVALID_TEXT_TYPE) as i32,
    }

    hr = IMimeMessage_FindFirst(iface, &mut find_struct, &mut hbody);
    if hr != S_OK {
        *phBody = core::ptr::null_mut();
        return hr;
    }

    IMimeMessage_BindToObject(
        iface,
        hbody,
        &IID_IMimeBody,
        &mut mime_body as *mut *mut IMimeBody as *mut *mut core::ffi::c_void,
    );

    IMimeBody_GetData(mime_body, ietEncoding, pStream);
    *phBody = hbody;
    IMimeBody_Release(mime_body);
    return hr;
}
unsafe extern "system" fn MimeMessage_SetTextBody(
    iface: *mut IMimeMessage,
    dwTxtType: DWORD,
    ietEncoding: ENCODINGTYPE,
    hAlternative: HBODY,
    pStream: *mut IStream,
    phBody: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%ld, %d, %p, %p, %p)\n", iface, dwTxtType, ietEncoding, hAlternative, pStream, phBody);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_AttachObject(
    iface: *mut IMimeMessage,
    riid: REFIID,
    pvObject: *mut core::ffi::c_void,
    phBody: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%s, %p, %p)\n", iface, debugstr_guid(riid), pvObject, phBody);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_AttachFile(
    iface: *mut IMimeMessage,
    pszFilePath: LPCSTR,
    pstmFile: *mut IStream,
    phBody: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%s, %p, %p)\n", iface, pszFilePath, pstmFile, phBody);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_AttachURL(
    iface: *mut IMimeMessage,
    pszBase: LPCSTR,
    pszURL: LPCSTR,
    dwFlags: DWORD,
    pstmURL: *mut IStream,
    ppszCIDURL: *mut LPSTR,
    phBody: LPHBODY,
) -> HRESULT {
    FIXME!("(%p)->(%s, %s, 0x%lx, %p, %p, %p)\n", iface, pszBase, pszURL, dwFlags, pstmURL, ppszCIDURL, phBody);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetAttachments(
    iface: *mut IMimeMessage,
    pcAttach: *mut ULONG,
    pprghAttach: *mut LPHBODY,
) -> HRESULT {
    TRACE!("(%p)->(%p, %p)\n", iface, pcAttach, pprghAttach);
    let mut hr: HRESULT;
    let mut find_struct: FINDBODY = core::mem::zeroed();
    let mut hbody: HBODY = core::mem::zeroed();
    let mut array: LPHBODY;
    let mut size: ULONG = 10;

    *pcAttach = 0;
    array = CoTaskMemAlloc((size as SIZE_T).wrapping_mul(core::mem::size_of::<HBODY>() as SIZE_T)) as LPHBODY;

    find_struct.pszPriType = core::ptr::null_mut();
    find_struct.pszSubType = find_struct.pszPriType;
    hr = IMimeMessage_FindFirst(iface, &mut find_struct, &mut hbody);
    while hr == S_OK {
        hr = IMimeMessage_IsContentType(iface, hbody, b"multipart\0".as_ptr() as LPCSTR, core::ptr::null());
        if hr != S_OK {
            if (*pcAttach).wrapping_add(1) > size {
                size = size.wrapping_mul(2);
                array = CoTaskMemRealloc(array as LPVOID, (size as SIZE_T).wrapping_mul(core::mem::size_of::<HBODY>() as SIZE_T)) as LPHBODY;
            }
            *array.offset(*pcAttach as isize) = hbody;
            *pcAttach = (*pcAttach).wrapping_add(1);
        }
        hr = IMimeMessage_FindNext(iface, &mut find_struct, &mut hbody);
    }

    *pprghAttach = array;
    S_OK
}
unsafe extern "system" fn MimeMessage_GetAddressTable(
    iface: *mut IMimeMessage,
    ppTable: *mut *mut IMimeAddressTable,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, ppTable);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetSender(
    iface: *mut IMimeMessage,
    pAddress: LPADDRESSPROPS,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, pAddress);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetAddressTypes(
    iface: *mut IMimeMessage,
    dwAdrTypes: DWORD,
    dwProps: DWORD,
    pList: LPADDRESSLIST,
) -> HRESULT {
    FIXME!("(%p)->(%ld, %ld, %p)\n", iface, dwAdrTypes, dwProps, pList);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetAddressFormat(
    iface: *mut IMimeMessage,
    dwAdrTypes: DWORD,
    format: ADDRESSFORMAT,
    ppszFormat: *mut LPSTR,
) -> HRESULT {
    FIXME!("(%p)->(%ld, %d, %p)\n", iface, dwAdrTypes, format, ppszFormat);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_EnumAddressTypes(
    iface: *mut IMimeMessage,
    dwAdrTypes: DWORD,
    dwProps: DWORD,
    ppEnum: *mut *mut IMimeEnumAddressTypes,
) -> HRESULT {
    FIXME!("(%p)->(%ld, %ld, %p)\n", iface, dwAdrTypes, dwProps, ppEnum);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_SplitMessage(
    iface: *mut IMimeMessage,
    cbMaxPart: ULONG,
    ppParts: *mut *mut IMimeMessageParts,
) -> HRESULT {
    FIXME!("(%p)->(%ld, %p)\n", iface, cbMaxPart, ppParts);
    E_NOTIMPL
}
unsafe extern "system" fn MimeMessage_GetRootMoniker(
    iface: *mut IMimeMessage,
    ppMoniker: *mut *mut IMoniker,
) -> HRESULT {
    FIXME!("(%p)->(%p)\n", iface, ppMoniker);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MimeMessage_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p, %p)\n", outer, obj);
    let mut This: *mut MimeMessage;
    let mut mime_body: *mut MimeBody;
    let mut root_body: *mut body_t;

    if !outer.is_null() {
        return E_NOTIMPL;
    }

    *obj = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<MimeMessage>()) as *mut MimeMessage;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMimeMessage_iface.lpVtbl = &raw const MimeMessageVtbl;
    (*This).ref_ = 1;
    (*This).stream = core::ptr::null_mut();
    list_init(&raw mut (*This).body_tree);
    (*This).next_index = 1;

    mime_body = mimebody_create();
    let fresh0 = (*This).next_index;
    (*This).next_index = (*This).next_index.wrapping_add(1);
    root_body = new_body_entry(mime_body, fresh0, core::ptr::null_mut());
    list_add_head(&raw mut (*This).body_tree, &raw mut (*root_body).entry);

    *obj = &raw mut (*This).IMimeMessage_iface as *mut core::ffi::c_void;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleCreateMessage(pUnkOuter: *mut IUnknown, ppMessage: *mut *mut IMimeMessage) -> HRESULT {
    TRACE!("(%p, %p)\n", pUnkOuter, ppMessage);
    return MimeMessage_create(core::ptr::null_mut(), ppMessage as *mut *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleSetCompatMode(dwMode: DWORD) -> HRESULT {
    FIXME!("(0x%lx)\n", dwMode);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleCreateVirtualStream(ppStream: *mut *mut IStream) -> HRESULT {
    FIXME!("(%p)\n", ppStream);
    let mut hr: HRESULT;
    hr = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, ppStream as *mut LPSTREAM);
    return hr;
}

unsafe extern "C" fn impl_from_IMimeSecurity(iface: *mut IMimeSecurity) -> *mut MimeSecurity {
    return CONTAINING_RECORD!(iface, MimeSecurity, IMimeSecurity_iface);
}

unsafe extern "system" fn MimeSecurity_QueryInterface(iface: *mut IMimeSecurity, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    TRACE!("(%p)->(%s, %p)\n", iface, debugstr_guid(riid), ppv);
    if ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0) || ((IsEqualIID!(riid, &raw const IID_IMimeSecurity)) != 0) {
        *ppv = iface as *mut core::ffi::c_void;
        IMimeSecurity_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn MimeSecurity_AddRef(iface: *mut IMimeSecurity) -> ULONG {
    let This: *mut MimeSecurity = impl_from_IMimeSecurity(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    return ref_ as ULONG;
}

unsafe extern "system" fn MimeSecurity_Release(iface: *mut IMimeSecurity) -> ULONG {
    let This: *mut MimeSecurity = impl_from_IMimeSecurity(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn MimeSecurity_InitNew(iface: *mut IMimeSecurity) -> HRESULT {
    FIXME!("(%p)->(): stub\n", iface);
    S_OK
}
unsafe extern "system" fn MimeSecurity_CheckInit(iface: *mut IMimeSecurity) -> HRESULT {
    FIXME!("(%p)->(): stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_EncodeMessage(
    iface: *mut IMimeSecurity,
    pTree: *mut IMimeMessageTree,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, %08lx): stub\n", iface, pTree, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_EncodeBody(
    iface: *mut IMimeSecurity,
    pTree: *mut IMimeMessageTree,
    hEncodeRoot: HBODY,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, %p, %08lx): stub\n", iface, pTree, hEncodeRoot, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_DecodeMessage(
    iface: *mut IMimeSecurity,
    pTree: *mut IMimeMessageTree,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, %08lx): stub\n", iface, pTree, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_DecodeBody(
    iface: *mut IMimeSecurity,
    pTree: *mut IMimeMessageTree,
    hDecodeRoot: HBODY,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, %p, %08lx): stub\n", iface, pTree, hDecodeRoot, dwFlags);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_EnumCertificates(
    iface: *mut IMimeSecurity,
    hc: HCAPICERTSTORE,
    dwUsage: DWORD,
    pPrev: PCX509CERT,
    ppCert: *mut PCX509CERT,
) -> HRESULT {
    FIXME!("(%p)->(%p, %08lx, %p, %p): stub\n", iface, hc, dwUsage, pPrev, ppCert);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_GetCertificateName(
    iface: *mut IMimeSecurity,
    pX509Cert: PCX509CERT,
    cn: CERTNAMETYPE,
    ppszName: *mut LPSTR,
) -> HRESULT {
    FIXME!("(%p)->(%p, %08x, %p): stub\n", iface, pX509Cert, cn, ppszName);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_GetMessageType(
    iface: *mut IMimeSecurity,
    hwndParent: HWND,
    pBody: *mut IMimeBody,
    pdwSecType: *mut DWORD,
) -> HRESULT {
    FIXME!("(%p)->(%p, %p, %p): stub\n", iface, hwndParent, pBody, pdwSecType);
    E_NOTIMPL
}
unsafe extern "system" fn MimeSecurity_GetCertData(
    iface: *mut IMimeSecurity,
    pX509Cert: PCX509CERT,
    dataid: CERTDATAID,
    pValue: LPPROPVARIANT,
) -> HRESULT {
    FIXME!("(%p)->(%p, %x, %p): stub\n", iface, pX509Cert, dataid, pValue);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MimeSecurity_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut MimeSecurity = core::ptr::null_mut();

    *obj = core::ptr::null_mut();

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    This = malloc(core::mem::size_of::<MimeSecurity>()) as *mut MimeSecurity;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMimeSecurity_iface.lpVtbl = core::ptr::addr_of!(MimeSecurityVtbl);
    (*This).ref_ = 1;

    *obj = core::ptr::addr_of_mut!((*This).IMimeSecurity_iface) as *mut core::ffi::c_void;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleCreateSecurity(ppSecurity: *mut *mut IMimeSecurity) -> HRESULT {
    MimeSecurity_create(core::ptr::null_mut::<IUnknown>(), ppSecurity as *mut *mut core::ffi::c_void)
}

unsafe extern "system" fn MimeAlloc_QueryInterface(
    iface: *mut IMimeAllocator,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("(%p)->(%s, %p)\n", iface, debugstr_guid(riid), obj);
    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0
        || IsEqualIID!(riid, &raw const IID_IMalloc) != 0
        || IsEqualIID!(riid, &raw const IID_IMimeAllocator) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IMimeAllocator_AddRef(iface);
        return S_OK;
    }
    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn MimeAlloc_AddRef(iface: *mut IMimeAllocator) -> ULONG {
    2
}
unsafe extern "system" fn MimeAlloc_Release(iface: *mut IMimeAllocator) -> ULONG {
    1
}
unsafe extern "system" fn MimeAlloc_Alloc(iface: *mut IMimeAllocator, cb: SIZE_T) -> LPVOID {
    return CoTaskMemAlloc(cb);
}

unsafe extern "system" fn MimeAlloc_Realloc(
    iface: *mut IMimeAllocator,
    pv: LPVOID,
    cb: SIZE_T,
) -> LPVOID {
    CoTaskMemRealloc(pv, cb)
}

unsafe extern "system" fn MimeAlloc_Free(iface: *mut IMimeAllocator, pv: LPVOID) {
    CoTaskMemFree(pv);
}
unsafe extern "system" fn MimeAlloc_GetSize(iface: *mut IMimeAllocator, pv: LPVOID) -> SIZE_T {
    FIXME!("stub\n");
    0
}
unsafe extern "system" fn MimeAlloc_DidAlloc(iface: *mut IMimeAllocator, pv: LPVOID) -> i32 {
    FIXME!("stub\n");
    0
}
unsafe extern "system" fn MimeAlloc_HeapMinimize(iface: *mut IMimeAllocator) {
    FIXME!("stub\n");
}
unsafe extern "system" fn MimeAlloc_FreeParamInfoArray(
    iface: *mut IMimeAllocator,
    cParams: ULONG,
    prgParam: LPMIMEPARAMINFO,
    fFreeArray: boolean,
) -> HRESULT {
    TRACE!("(%p)->(%ld, %p, %d)\n", iface, cParams, prgParam, fFreeArray as core::ffi::c_uint);
    let mut i: ULONG;
    i = 0;
    while i < cParams {
        IMimeAllocator_Free(iface, (*prgParam.offset(i as isize)).pszName as LPVOID);
        IMimeAllocator_Free(iface, (*prgParam.offset(i as isize)).pszData as LPVOID);
        i = i.wrapping_add(1);
    }
    if fFreeArray != 0 {
        IMimeAllocator_Free(iface, prgParam as LPVOID);
    }
    return S_OK;
}
unsafe extern "system" fn MimeAlloc_FreeAddressList(
    iface: *mut IMimeAllocator,
    pList: LPADDRESSLIST,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeAlloc_FreeAddressProps(
    iface: *mut IMimeAllocator,
    pAddress: LPADDRESSPROPS,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeAlloc_ReleaseObjects(
    iface: *mut IMimeAllocator,
    cObjects: ULONG,
    prgpUnknown: *mut *mut IUnknown,
    fFreeArray: boolean,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeAlloc_FreeEnumHeaderRowArray(
    iface: *mut IMimeAllocator,
    cRows: ULONG,
    prgRow: LPENUMHEADERROW,
    fFreeArray: boolean,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeAlloc_FreeEnumPropertyArray(
    iface: *mut IMimeAllocator,
    cProps: ULONG,
    prgProp: LPENUMPROPERTY,
    fFreeArray: boolean,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeAlloc_FreeThumbprint(
    iface: *mut IMimeAllocator,
    pthumbprint: *mut THUMBBLOB,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
unsafe extern "system" fn MimeAlloc_PropVariantClear(
    iface: *mut IMimeAllocator,
    pProp: LPPROPVARIANT,
) -> HRESULT {
    FIXME!("stub\n");
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn MimeAllocator_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    *obj = core::ptr::addr_of_mut!(mime_allocator) as *mut core::ffi::c_void;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleGetAllocator(alloc: *mut *mut IMimeAllocator) -> HRESULT {
    MimeAllocator_create(core::ptr::null_mut::<IUnknown>(), alloc as *mut *mut core::ffi::c_void)
}
#[no_mangle]
pub unsafe extern "C" fn VirtualStream_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    FIXME!("(%p, %p)\n", outer, obj);
    *obj = core::ptr::null_mut();
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    MimeOleCreateVirtualStream(obj as *mut *mut IStream)
}

unsafe extern "system" fn propschema_QueryInterface(iface: *mut IMimePropertySchema, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);

    *out = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0 ||
        IsEqualIID!(riid, &raw const IID_IMimePropertySchema) != 0
    {
        *out = iface as *mut core::ffi::c_void;
    }
    else
    {
        return E_NOINTERFACE;
    }

    IMimePropertySchema_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn propschema_AddRef(iface: *mut IMimePropertySchema) -> ULONG {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    let ref_: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG);

    return ref_ as ULONG;
}

unsafe extern "system" fn propschema_Release(iface: *mut IMimePropertySchema) -> ULONG {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    let ref_: LONG = InterlockedDecrement(&raw mut (*This).ref_) as LONG;

    if ref_ == 0 {
        free(This as *mut ::core::ffi::c_void);
    }

    return ref_ as ULONG;
}
unsafe extern "system" fn propschema_RegisterProperty(
    iface: *mut IMimePropertySchema,
    name: LPCSTR,
    flags: DWORD,
    rownumber: DWORD,
    vtdefault: VARTYPE,
    propid: *mut DWORD,
) -> HRESULT {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn propschema_ModifyProperty(
    iface: *mut IMimePropertySchema,
    name: *const i8,
    flags: DWORD,
    rownumber: DWORD,
    vtdefault: VARTYPE,
) -> HRESULT {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    S_OK
}
unsafe extern "system" fn propschema_GetPropertyId(
    iface: *mut IMimePropertySchema,
    name: *const i8,
    propid: *mut DWORD,
) -> HRESULT {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    WINE_FIXME!("(%p)->(%s, %p) stub\n", This, debugstr_a(name), propid);
    return E_NOTIMPL;
}

unsafe extern "system" fn propschema_GetPropertyName(iface: *mut IMimePropertySchema, propid: DWORD, name: *mut *mut i8) -> HRESULT {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn propschema_RegisterAddressType(iface: *mut IMimePropertySchema, name: *const i8, adrtype: *mut DWORD) -> HRESULT {
    let This: *mut propschema = impl_from_IMimePropertySchema(iface);
    FIXME!("(%p)->(%s, %p) stub\n", This, debugstr_a(name), adrtype);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleGetPropertySchema(schema: *mut *mut IMimePropertySchema) -> HRESULT {
    TRACE!("(%p) stub\n", schema);
    let mut This: *mut propschema;

    This = malloc(core::mem::size_of::<propschema>()) as *mut propschema;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IMimePropertySchema_iface.lpVtbl = core::ptr::addr_of_mut!(prop_schema_vtbl);
    (*This).ref_ = 1;

    *schema = core::ptr::addr_of_mut!((*This).IMimePropertySchema_iface);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MimeGetAddressFormatW(
    riid: REFIID,
    object: *mut core::ffi::c_void,
    addr_type: DWORD,
    addr_format: ADDRESSFORMAT,
    address: *mut *mut WCHAR,
) -> HRESULT {
    FIXME!("(%s, %p, %ld, %d, %p) stub\n", debugstr_guid(riid), object, addr_type, addr_format, address);
    E_NOTIMPL
}

unsafe extern "system" fn mime_obj_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    WINE_FIXME!("(%s %p)\n", debugstr_guid(riid as *const _GUID), ppv);
    *ppv = core::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn mime_obj_AddRef(iface: *mut IUnknown) -> ULONG {
    TRACE!("\n");
    2
}
unsafe extern "system" fn mime_obj_Release(iface: *mut IUnknown) -> ULONG {
    TRACE!("\n");
    1
}

#[no_mangle]
pub unsafe extern "system" fn MimeOleObjectFromMoniker(bindf: BINDF, moniker: *mut IMoniker, binding: *mut IBindCtx, riid: REFIID, out: *mut *mut c_void, moniker_new: *mut *mut IMoniker) -> HRESULT {
    let mut display_name: *mut WCHAR = core::ptr::null_mut();
    let mut mhtml_url: *mut WCHAR = core::ptr::null_mut();
    let mut len: size_t;
    let mut hres: HRESULT;

    WARN!("(0x%08x, %p, %p, %s, %p, %p) semi-stub\n", bindf, moniker, binding, debugstr_guid(riid), out, moniker_new);

    if IsEqualGUID!(&IID_IUnknown, riid) == false {
        return E_NOINTERFACE;
    }

    hres = IMoniker_GetDisplayName(moniker, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(display_name));
    if hres < 0 {
        return hres;
    }

    len = lstrlenW(display_name as LPCWSTR) as size_t;
    mhtml_url = malloc(
        len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)
            .wrapping_add(core::mem::size_of_val(&[0x006Du16, 0x0068, 0x0074, 0x006D, 0x006C, 0x003A, 0x0000]) as size_t),
    ) as *mut WCHAR;
    if mhtml_url.is_null() {
        return E_OUTOFMEMORY;
    }

    lstrcpyW(mhtml_url as LPWSTR, RUSTCONV_WSTR_5344D3A63698.as_ptr() as LPCWSTR);
    lstrcatW(mhtml_url as LPWSTR, display_name as LPCWSTR);
    CoTaskMemFree(display_name as LPVOID);

    hres = CreateURLMoniker(core::ptr::null_mut(), mhtml_url as LPCWSTR, moniker_new);
    free(mhtml_url as *mut c_void);
    if hres < 0 {
        return hres;
    }

    /* FIXME: We most likely should start binding here and return something more meaningful as mime object. */
    *out = core::ptr::addr_of_mut!(mime_obj) as *mut c_void;
    return S_OK;
}
