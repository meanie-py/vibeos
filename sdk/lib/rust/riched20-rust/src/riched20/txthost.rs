use crate::riched20::reader::LookupCleanup;
use crate::riched20::reader::LookupInit;
use crate::riched20::string::ME_EndToUnicode;
use crate::riched20::string::ME_ToUnicode;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_24E6FCDEFA82: [u16; 13] = [
    0x0052u16, 0x0045, 0x004C, 0x0069, 0x0073, 0x0074, 0x0042, 0x006F, 0x0078, 0x0032,
    0x0030, 0x0057, 0x0000,
];
pub static RUSTCONV_WSTR_977F5A50F9A4: [u16; 14] = [
    0x0052u16, 0x0045, 0x0043, 0x006F, 0x006D, 0x0062, 0x006F, 0x0042, 0x006F, 0x0078,
    0x0032, 0x0030, 0x0057, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const MSFTEDIT_CLASS: [WCHAR; 12] = [
    'R' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub const RICHEDIT_CLASS20A: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"RichEdit20A\0") };

pub const RICHEDIT_CLASS20W: [WCHAR; 12] = [
    'R' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'E' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '2' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut listbox_registered: BOOL = 0;

static mut combobox_registered: BOOL = 0;

static mut edit_messages: [*const ::core::ffi::c_char; 42] = [
    b"EM_GETSEL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETSEL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETRECT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETRECT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETRECTNP\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SCROLL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_LINESCROLL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SCROLLCARET\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETMODIFY\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETMODIFY\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETLINECOUNT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_LINEINDEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETHANDLE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETHANDLE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETTHUMB\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_BF\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_C0\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_LINELENGTH\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_REPLACESEL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_C3\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETLINE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_LIMITTEXT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_CANUNDO\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNDO\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FMTLINES\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_LINEFROMCHAR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_CA\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETTABSTOPS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETPASSWORDCHAR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_EMPTYUNDOBUFFER\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETFIRSTVISIBLELINE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETREADONLY\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETWORDBREAKPROC\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETWORDBREAKPROC\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETPASSWORDCHAR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETMARGINS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETMARGINS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETLIMITTEXT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_POSFROMCHAR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_CHARFROMPOS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETIMESTATUS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETIMESTATUS\0" as *const u8 as *const ::core::ffi::c_char,
];

static mut richedit_messages: [*const ::core::ffi::c_char; 78] = [
    b"EM_CANPASTE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_DISPLAYBAND\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_EXGETSEL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_EXLIMITTEXT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_EXLINEFROMCHAR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_EXSETSEL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FINDTEXT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FORMATRANGE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETCHARFORMAT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETEVENTMASK\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETOLEINTERFACE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETPARAFORMAT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETSELTEXT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_HIDESELECTION\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_PASTESPECIAL\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_REQUESTRESIZE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SELECTIONTYPE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETBKGNDCOLOR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETCHARFORMAT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETEVENTMASK\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETOLECALLBACK\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETPARAFORMAT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETTARGETDEVICE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_STREAMIN\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_STREAMOUT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETTEXTRANGE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FINDWORDBREAK\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETOPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETOPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FINDTEXTEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETWORDBREAKPROCEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETWORDBREAKPROCEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETUNDOLIMIT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_83\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_REDO\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_CANREDO\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETUNDONAME\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETREDONAME\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_STOPGROUPTYPING\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETTEXTMODE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETTEXTMODE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_AUTOURLDETECT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETAUTOURLDETECT\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETPALETTE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETTEXTEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETTEXTLENGTHEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SHOWSCROLLBAR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETTEXTEX\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_98\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_99\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETPUNCTUATION\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETPUNCTUATION\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETWORDWRAPMODE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETWORDWRAPMODE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETIMECOLOR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETIMECOLOR\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETIMEOPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETIMEOPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_CONVPOSITION\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_109\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_110\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_111\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_112\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_113\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_114\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_115\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_116\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_117\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_118\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_UNKNOWN_USER_119\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETLANGOPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETLANGOPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETIMECOMPMODE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FINDTEXTW\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_FINDTEXTEXW\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_RECONVERSION\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_SETIMEMODEBIAS\0" as *const u8 as *const ::core::ffi::c_char,
    b"EM_GETIMEMODEBIAS\0" as *const u8 as *const ::core::ffi::c_char,
];

// C `L"RichEdit20W"` / `L"RichEdit50W"`: wide class names as static UTF-16 (w! is not in scope here).
static RICHEDIT20W_CLASS: [u16; 12] = [0x0052, 0x0069, 0x0063, 0x0068, 0x0045, 0x0064, 0x0069, 0x0074, 0x0032, 0x0030, 0x0057, 0x0000];
static RICHEDIT50W_CLASS: [u16; 12] = [0x0052, 0x0069, 0x0063, 0x0068, 0x0045, 0x0064, 0x0069, 0x0074, 0x0035, 0x0030, 0x0057, 0x0000];
// WINE_DEFAULT_DEBUG_CHANNEL(richedit): debug channel is provided by the crate's DPRINT macros.
// #define COBJMACROS: no Rust declaration needed.

#[repr(C)]
pub struct host {
    pub ITextHost_iface: ITextHost2,
    pub ref_: LONG,
    pub text_srv: *mut ITextServices,
    pub window: HWND,
    pub parent: HWND,
    // Bitfields packed into one unsigned int storage unit, in declaration order:
    // bit 0 emulate_10, bit 1 dialog_mode, bit 2 want_return, bit 3 sel_bar,
    // bit 4 client_edge, bit 5 use_set_rect, bit 6 use_back_colour, bit 7 defer_release
    pub _bitfield_1: u32,
    pub para_fmt: PARAFORMAT2,
    pub props: DWORD,
    pub scrollbars: DWORD,
    pub event_mask: DWORD,
    pub client_rect: RECT,
    pub set_rect: RECT,
    pub back_colour: COLORREF,
    pub password_char: WCHAR,
    pub notify_level: u32,
}

// txthost.c:36 `unsigned int emulate_10 : 1; ...` -- one-bit fields packed into `_bitfield_1`
// (bit order as declared). Hand-written accessors: the bitfield attribute macro is not available here.
impl host {
    #[inline(always)]
    fn bit_get(&self, bit: u32) -> ::core::ffi::c_uint {
        (self._bitfield_1 >> bit) & 1
    }
    #[inline(always)]
    fn bit_set(&mut self, bit: u32, v: ::core::ffi::c_uint) {
        self._bitfield_1 = (self._bitfield_1 & !(1u32 << bit)) | ((v & 1) << bit);
    }
    pub fn emulate_10(&self) -> ::core::ffi::c_uint { self.bit_get(0) }
    pub fn set_emulate_10(&mut self, v: ::core::ffi::c_uint) { self.bit_set(0, v) }
    pub fn dialog_mode(&self) -> ::core::ffi::c_uint { self.bit_get(1) }
    pub fn set_dialog_mode(&mut self, v: ::core::ffi::c_uint) { self.bit_set(1, v) }
    pub fn want_return(&self) -> ::core::ffi::c_uint { self.bit_get(2) }
    pub fn set_want_return(&mut self, v: ::core::ffi::c_uint) { self.bit_set(2, v) }
    pub fn sel_bar(&self) -> ::core::ffi::c_uint { self.bit_get(3) }
    pub fn set_sel_bar(&mut self, v: ::core::ffi::c_uint) { self.bit_set(3, v) }
    pub fn client_edge(&self) -> ::core::ffi::c_uint { self.bit_get(4) }
    pub fn set_client_edge(&mut self, v: ::core::ffi::c_uint) { self.bit_set(4, v) }
    pub fn use_set_rect(&self) -> ::core::ffi::c_uint { self.bit_get(5) }
    pub fn set_use_set_rect(&mut self, v: ::core::ffi::c_uint) { self.bit_set(5, v) }
    pub fn use_back_colour(&self) -> ::core::ffi::c_uint { self.bit_get(6) }
    pub fn set_use_back_colour(&mut self, v: ::core::ffi::c_uint) { self.bit_set(6, v) }
    pub fn defer_release(&self) -> ::core::ffi::c_uint { self.bit_get(7) }
    pub fn set_defer_release(&mut self, v: ::core::ffi::c_uint) { self.bit_set(7, v) }
}

// SKIPPED: static const ITextHost2Vtbl textHostVtbl (COM vtable, generated by vtbl_gen.py)
// SKIPPED: const ITextHost2Vtbl text_host2_stdcall_vtbl (COM vtable, generated by vtbl_gen.py)
// SKIPPED: DEFINE_THISCALL_WRAPPER / DEFINE_STDCALL_WRAPPER (function-like macros)
// edit_messages: defined exactly by c2rust's file-scope data -- do not emit it
// richedit_messages: defined exactly by c2rust's file-scope data -- do not emit it

unsafe extern "C" fn host_init_props(mut host: *mut host) {
    let mut style: DWORD = 0;
    style = GetWindowLongW((*host).window, GWL_STYLE) as DWORD;
    if (style & (ES_DISABLENOSCROLL as DWORD)) == 0 {
        ShowScrollBar((*host).window, (SB_BOTH as i32), (FALSE) as BOOL);
    }
    (*host).scrollbars = style
        & ((WS_VSCROLL as DWORD)
            | (WS_HSCROLL as DWORD)
            | (ES_AUTOVSCROLL as DWORD)
            | (ES_AUTOHSCROLL as DWORD)
            | (ES_DISABLENOSCROLL as DWORD));
    if (style & (WS_VSCROLL as DWORD)) != 0 {
        (*host).scrollbars |= ES_AUTOVSCROLL as DWORD;
    }
    if (style & (WS_HSCROLL as DWORD)) != 0 && (*host).emulate_10() == 0 {
        (*host).scrollbars |= ES_AUTOHSCROLL as DWORD;
    }
    (*host).props = (TXTBIT_RICHTEXT as DWORD) | (TXTBIT_ALLOWBEEP as DWORD);
    if (style & (ES_MULTILINE as DWORD)) != 0 {
        (*host).props |= TXTBIT_MULTILINE as DWORD;
    }
    if (style & (ES_READONLY as DWORD)) != 0 {
        (*host).props |= TXTBIT_READONLY as DWORD;
    }
    if (style & (ES_PASSWORD as DWORD)) != 0 {
        (*host).props |= TXTBIT_USEPASSWORD as DWORD;
    }
    if (style & (ES_NOHIDESEL as DWORD)) == 0 {
        (*host).props |= TXTBIT_HIDESELECTION as DWORD;
    }
    if (style & (ES_SAVESEL as DWORD)) != 0 {
        (*host).props |= TXTBIT_SAVESELECTION as DWORD;
    }
    if (style & (ES_VERTICAL as DWORD)) != 0 {
        (*host).props |= TXTBIT_VERTICAL as DWORD;
    }
    if (style & (ES_NOOLEDRAGDROP as DWORD)) != 0 {
        (*host).props |= TXTBIT_DISABLEDRAG as DWORD;
    }
    if ((*host).scrollbars & (ES_AUTOHSCROLL as DWORD)) == 0 {
        (*host).props |= TXTBIT_WORDWRAP as DWORD;
    }
    (*host).set_sel_bar(
        ((style & (ES_SELECTIONBAR as DWORD)) != 0) as ::core::ffi::c_int as ::core::ffi::c_uint
            as ::core::ffi::c_uint,
    );
    (*host).set_want_return(
        ((style & (ES_WANTRETURN as DWORD)) != 0) as ::core::ffi::c_int as ::core::ffi::c_uint
            as ::core::ffi::c_uint,
    );
    style = GetWindowLongW((*host).window, GWL_EXSTYLE) as DWORD;
    (*host).set_client_edge(
        ((style & (WS_EX_CLIENTEDGE as DWORD)) != 0) as ::core::ffi::c_int as ::core::ffi::c_uint
            as ::core::ffi::c_uint,
    );
}
#[no_mangle]
pub unsafe extern "C" fn host_create(mut hwnd: HWND, mut cs: *mut CREATESTRUCTW, mut emulate_10: BOOL) -> *mut host {
    let mut texthost: *mut host = core::ptr::null_mut::<host>();
    texthost = malloc(core::mem::size_of::<host>() as size_t) as *mut host;
    if texthost.is_null() {
        return core::ptr::null_mut::<host>();
    }
    (*texthost).ITextHost_iface.lpVtbl = &raw const textHostVtbl as *const ITextHost2Vtbl;
    (*texthost).ref_ = 1 as LONG;
    (*texthost).text_srv = core::ptr::null_mut::<ITextServices>();
    (*texthost).window = hwnd;
    (*texthost).parent = (*cs).hwndParent;
    (*texthost).set_emulate_10(emulate_10 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*texthost).set_dialog_mode(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    memset(
        &raw mut (*texthost).para_fmt as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<PARAFORMAT2>() as size_t,
    );
    (*texthost).para_fmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
    (*texthost).para_fmt.dwMask = PFM_ALIGNMENT as DWORD;
    (*texthost).para_fmt.wAlignment = PFA_LEFT as WORD;
    if ((*cs).style & (ES_RIGHT as LONG)) != 0 {
        (*texthost).para_fmt.wAlignment = PFA_RIGHT as WORD;
    }
    if ((*cs).style & (ES_CENTER as LONG)) != 0 {
        (*texthost).para_fmt.wAlignment = PFA_CENTER as WORD;
    }
    host_init_props(texthost);
    (*texthost).event_mask = 0 as DWORD;
    (*texthost).set_use_set_rect(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    SetRectEmpty(&raw mut (*texthost).set_rect);
    GetClientRect(hwnd, &raw mut (*texthost).client_rect);
    (*texthost).set_use_back_colour(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*texthost).password_char = (if ((*texthost).props & (TXTBIT_USEPASSWORD as DWORD)) != 0 {
        '*' as i32
    } else {
        0 as ::core::ffi::c_int
    }) as WCHAR;
    (*texthost).set_defer_release(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*texthost).notify_level = 0 as ::core::ffi::c_uint;
    return texthost;
}

unsafe extern "C" fn impl_from_ITextHost(iface: *mut ITextHost2) -> *mut host {
    return CONTAINING_RECORD!(iface, host, ITextHost_iface);
}

unsafe extern "system" fn ITextHostImpl_QueryInterface(iface: *mut ITextHost2, iid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);

    if IsEqualIID!(iid, core::ptr::addr_of!(IID_IUnknown)) != 0
        || IsEqualIID!(iid, core::ptr::addr_of!(IID_ITextHost)) != 0
        || IsEqualIID!(iid, core::ptr::addr_of!(IID_ITextHost2)) != 0
    {
        *obj = core::ptr::addr_of_mut!((*host).ITextHost_iface) as *mut core::ffi::c_void;
        ITextHost_AddRef(*obj as *mut ITextHost);
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn ITextHostImpl_AddRef(iface: *mut ITextHost2) -> ULONG {
    let host: *mut host = impl_from_ITextHost(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*host).ref_) as *mut core::ffi::c_long) as ULONG;
    return ref_;
}

unsafe extern "system" fn ITextHostImpl_Release(iface: *mut ITextHost2) -> ULONG {
    let host: *mut host = impl_from_ITextHost(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*host).ref_) as *mut i32) as ULONG;

    if ref_ == 0 {
        SetWindowLongPtrW((*host).window, 0, 0);
        ITextServices_Release((*host).text_srv);
        free(host as *mut core::ffi::c_void);
    }
    return ref_;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetDC(iface: *mut ITextHost2) -> HDC {
    let host: *mut host = impl_from_ITextHost(iface);
    return GetDC((*host).window);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetDC(iface: *mut ITextHost2) -> HDC {
    let host: *mut host = impl_from_ITextHost(iface);
    return GetDC((*host).window);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxReleaseDC(iface: *mut ITextHost2, hdc: HDC) -> INT {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return ReleaseDC((*host).window, hdc);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxReleaseDC(iface: *mut ITextHost2, hdc: HDC) -> INT {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return ReleaseDC((*host).window, hdc);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxShowScrollBar(
    mut iface: *mut ITextHost2,
    mut bar: INT,
    mut show: BOOL,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return ShowScrollBar((*host).window, bar, show);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxShowScrollBar(
    mut iface: *mut ITextHost2,
    mut bar: INT,
    mut show: BOOL,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return ShowScrollBar((*host).window, bar, show);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxEnableScrollBar(
    mut iface: *mut ITextHost2,
    mut bar: INT,
    mut arrows: INT,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return EnableScrollBar((*host).window, bar as UINT, arrows as UINT);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxEnableScrollBar(
    mut iface: *mut ITextHost2,
    mut bar: INT,
    mut arrows: INT,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return EnableScrollBar((*host).window, bar as UINT, arrows as UINT);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetScrollRange(iface: *mut ITextHost2, bar: INT, min_pos: LONG, max_pos: INT, redraw: BOOL) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    let mut info: SCROLLINFO = SCROLLINFO {
        cbSize: core::mem::size_of::<SCROLLINFO>() as UINT,
        fMask: (SIF_PAGE | SIF_RANGE) as UINT,
        nMin: 0,
        nMax: 0,
        nPage: 0,
        nPos: 0,
        nTrackPos: 0,
    };

    if bar != (SB_HORZ as INT) && bar != (SB_VERT as INT) {
        return (FALSE) as BOOL;
    }

    if ((*host).scrollbars & (ES_DISABLENOSCROLL as DWORD)) != 0 {
        info.fMask |= SIF_DISABLENOSCROLL as UINT;
    }

    if !(*host).text_srv.is_null() {
        if bar == (SB_HORZ as INT) {
            ITextServices_TxGetHScroll!(
                (*host).text_srv,
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                core::ptr::addr_of_mut!(info.nPage) as *mut LONG,
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            ITextServices_TxGetVScroll!(
                (*host).text_srv,
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                core::ptr::addr_of_mut!(info.nPage) as *mut LONG,
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
    }

    info.nMin = min_pos as INT;
    info.nMax = max_pos as INT;
    return SetScrollInfo(
        (*host).window,
        bar,
        core::ptr::addr_of_mut!(info) as LPCSCROLLINFO,
        redraw,
    );
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetScrollRange(iface: *mut ITextHost2, bar: INT, min_pos: LONG, max_pos: INT, redraw: BOOL) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    let mut info: SCROLLINFO = SCROLLINFO {
        cbSize: core::mem::size_of::<SCROLLINFO>() as UINT,
        fMask: (SIF_PAGE | SIF_RANGE) as UINT,
        nMin: 0,
        nMax: 0,
        nPage: 0,
        nPos: 0,
        nTrackPos: 0,
    };

    if bar != (SB_HORZ as INT) && bar != (SB_VERT as INT) {
        return (FALSE) as BOOL;
    }

    if ((*host).scrollbars & (ES_DISABLENOSCROLL as DWORD)) != 0 {
        info.fMask |= SIF_DISABLENOSCROLL as UINT;
    }

    if !(*host).text_srv.is_null() {
        if bar == (SB_HORZ as INT) {
            ITextServices_TxGetHScroll!(
                (*host).text_srv,
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                core::ptr::addr_of_mut!(info.nPage) as *mut LONG,
                ::core::ptr::null_mut::<BOOL>(),
            );
        } else {
            ITextServices_TxGetVScroll!(
                (*host).text_srv,
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                ::core::ptr::null_mut::<LONG>(),
                core::ptr::addr_of_mut!(info.nPage) as *mut LONG,
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
    }

    info.nMin = min_pos as INT;
    info.nMax = max_pos as INT;
    return SetScrollInfo(
        (*host).window,
        bar,
        core::ptr::addr_of_mut!(info) as LPCSCROLLINFO,
        redraw,
    );
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetScrollPos(iface: *mut ITextHost2, bar: INT, pos: INT, redraw: BOOL) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    let style: DWORD = GetWindowLongW((*host).window, GWL_STYLE) as DWORD;
    let mask: DWORD = if bar == (SB_HORZ as INT) { WS_HSCROLL } else { WS_VSCROLL } as DWORD;
    let mut show: BOOL = (TRUE as i32);
    let shown: BOOL = (style & mask) as BOOL;

    if bar != (SB_HORZ as INT) && bar != (SB_VERT as INT)
    {
        return (FALSE) as BOOL;
    }

    /* If the application has adjusted the scrollbar's visibility it is reset */
    if ((*host).scrollbars & ES_DISABLENOSCROLL) == 0
    {
        if bar == (SB_HORZ as INT) {
            ITextServices_TxGetHScroll!((*host).text_srv, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(show));
        } else {
            ITextServices_TxGetVScroll!((*host).text_srv, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(show));
        }
    }

    if ((show == 0) as i32) ^ ((shown == 0) as i32) != 0 {
        ShowScrollBar((*host).window, bar, show);
    }
    return (SetScrollPos((*host).window, bar, pos, redraw) != 0) as BOOL;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetScrollPos(iface: *mut ITextHost2, bar: INT, pos: INT, redraw: BOOL) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    let style: DWORD = GetWindowLongW((*host).window, GWL_STYLE) as DWORD;
    let mask: DWORD = if bar == (SB_HORZ as INT) { WS_HSCROLL } else { WS_VSCROLL } as DWORD;
    let mut show: BOOL = (TRUE as i32);
    let shown: BOOL = (style & mask) as BOOL;

    if bar != (SB_HORZ as INT) && bar != (SB_VERT as INT)
    {
        return (FALSE) as BOOL;
    }

    /* If the application has adjusted the scrollbar's visibility it is reset */
    if ((*host).scrollbars & ES_DISABLENOSCROLL) == 0
    {
        if bar == (SB_HORZ as INT) {
            ITextServices_TxGetHScroll!((*host).text_srv, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(show));
        } else {
            ITextServices_TxGetVScroll!((*host).text_srv, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(show));
        }
    }

    if ((show == 0) as i32) ^ ((shown == 0) as i32) != 0 {
        ShowScrollBar((*host).window, bar, show);
    }
    return (SetScrollPos((*host).window, bar, pos, redraw) != 0) as BOOL;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxInvalidateRect(iface: *mut ITextHost2, rect: *const RECT, mode: BOOL) {
    let host: *mut host = impl_from_ITextHost(iface);
    InvalidateRect((*host).window, rect, mode);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxInvalidateRect(iface: *mut ITextHost2, rect: *const RECT, mode: BOOL) {
    let host: *mut host = impl_from_ITextHost(iface);
    InvalidateRect((*host).window, rect, mode);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxViewChange(iface: *mut ITextHost2, update: BOOL) {
    let host: *mut host = impl_from_ITextHost(iface);
    if update != 0 {
        UpdateWindow((*host).window);
    }
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxViewChange(iface: *mut ITextHost2, update: BOOL) {
    let host: *mut host = impl_from_ITextHost(iface);
    if update != 0 {
        UpdateWindow((*host).window);
    }
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxCreateCaret(iface: *mut ITextHost2, bitmap: HBITMAP, width: INT, height: INT) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    return CreateCaret((*host).window, bitmap, width, height);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxCreateCaret(iface: *mut ITextHost2, bitmap: HBITMAP, width: INT, height: INT) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    return CreateCaret((*host).window, bitmap, width, height);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxShowCaret(iface: *mut ITextHost2, show: BOOL) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    if show != 0 {
        return ShowCaret((*host).window);
    } else {
        return HideCaret((*host).window);
    }
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxShowCaret(iface: *mut ITextHost2, show: BOOL) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    if show != 0 {
        return ShowCaret((*host).window);
    } else {
        return HideCaret((*host).window);
    }
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetCaretPos(iface: *mut ITextHost2, x: INT, y: INT) -> BOOL {
    return SetCaretPos(x, y);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetCaretPos(iface: *mut ITextHost2, x: INT, y: INT) -> BOOL {
    return SetCaretPos(x, y);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetTimer(
    mut iface: *mut ITextHost2,
    mut id: UINT,
    mut timeout: UINT,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return (SetTimer((*host).window, id as UINT_PTR, timeout as UINT_PTR, None)
        != 0) as BOOL;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetTimer(
    mut iface: *mut ITextHost2,
    mut id: UINT,
    mut timeout: UINT,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return (SetTimer((*host).window, id as UINT_PTR, (timeout as UINT_PTR) as UINT, None)
        != 0) as BOOL;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxKillTimer(mut iface: *mut ITextHost2, mut id: UINT) {
    let mut host: *mut host = impl_from_ITextHost(iface);
    KillTimer((*host).window, id as UINT_PTR);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxKillTimer(mut iface: *mut ITextHost2, mut id: UINT) {
    let mut host: *mut host = impl_from_ITextHost(iface);
    KillTimer((*host).window, id as UINT_PTR);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxScrollWindowEx(
    iface: *mut ITextHost2,
    dx: INT,
    dy: INT,
    scroll: *const RECT,
    clip: *const RECT,
    update_rgn: HRGN,
    update_rect: *mut RECT,
    flags: UINT,
) {
    let host: *mut host = impl_from_ITextHost(iface);
    ScrollWindowEx(
        (*host).window,
        dx as ::core::ffi::c_int,
        dy as ::core::ffi::c_int,
        scroll as LPCRECT,
        clip as LPCRECT,
        update_rgn,
        update_rect as LPRECT,
        flags,
    );
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxScrollWindowEx(
    iface: *mut ITextHost2,
    dx: INT,
    dy: INT,
    scroll: *const RECT,
    clip: *const RECT,
    update_rgn: HRGN,
    update_rect: *mut RECT,
    flags: UINT,
) {
    let host: *mut host = impl_from_ITextHost(iface);
    ScrollWindowEx(
        (*host).window,
        dx as ::core::ffi::c_int,
        dy as ::core::ffi::c_int,
        scroll as LPCRECT,
        clip as LPCRECT,
        update_rgn,
        update_rect as LPRECT,
        flags,
    );
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetCapture(iface: *mut ITextHost2, capture: BOOL) {
    let host: *mut host = impl_from_ITextHost(iface);
    if capture != 0 {
        SetCapture((*host).window);
    } else {
        ReleaseCapture();
    }
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetCapture(iface: *mut ITextHost2, capture: BOOL) {
    let host: *mut host = impl_from_ITextHost(iface);
    if capture != 0 {
        SetCapture((*host).window);
    } else {
        ReleaseCapture();
    }
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetFocus(iface: *mut ITextHost2) {
    let host: *mut host = impl_from_ITextHost(iface);
    SetFocus((*host).window);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetFocus(iface: *mut ITextHost2) {
    let host: *mut host = impl_from_ITextHost(iface);
    SetFocus((*host).window);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetCursor(iface: *mut ITextHost2, cursor: HCURSOR, text: BOOL) {
    SetCursor(cursor);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetCursor(iface: *mut ITextHost2, cursor: HCURSOR, text: BOOL) {
    SetCursor(cursor);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxScreenToClient(iface: *mut ITextHost2, pt: *mut POINT) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    return ScreenToClient((*host).window, pt);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxScreenToClient(iface: *mut ITextHost2, pt: *mut POINT) -> BOOL {
    let host: *mut host = impl_from_ITextHost(iface);
    return ScreenToClient((*host).window, pt);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxClientToScreen(
    mut iface: *mut ITextHost2,
    mut pt: *mut POINT,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return ClientToScreen((*host).window, pt);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxClientToScreen(
    mut iface: *mut ITextHost2,
    mut pt: *mut POINT,
) -> BOOL {
    let mut host: *mut host = impl_from_ITextHost(iface);
    return ClientToScreen((*host).window, pt);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxActivate(iface: *mut ITextHost2, old_state: *mut LONG) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *old_state = (SetActiveWindow((*host).window) as usize) as LONG;
    return if *old_state != 0 { S_OK } else { E_FAIL };
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxActivate(iface: *mut ITextHost2, old_state: *mut LONG) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *old_state = (SetActiveWindow((*host).window) as usize) as LONG;
    return if *old_state != 0 { S_OK } else { E_FAIL };
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxDeactivate(iface: *mut ITextHost2, new_state: LONG) -> HRESULT {
    let ret: HWND = SetActiveWindow(LongToHandle!(new_state) as HWND);
    return if !ret.is_null() { S_OK } else { E_FAIL };
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxDeactivate(iface: *mut ITextHost2, new_state: LONG) -> HRESULT {
    let ret: HWND = SetActiveWindow(LongToHandle!(new_state) as HWND);
    return if !ret.is_null() { S_OK } else { E_FAIL };
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetClientRect(iface: *mut ITextHost2, rect: *mut RECT) -> HRESULT {
    let mut host: *mut host = impl_from_ITextHost(iface);

    if (*host).use_set_rect() == 0 {
        *rect = (*host).client_rect;
        if (*host).client_edge() != 0 {
            (*rect).top += 1;
        }
        InflateRect(rect, -1, 0);
    } else {
        *rect = (*host).set_rect;
    }

    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetClientRect(iface: *mut ITextHost2, rect: *mut RECT) -> HRESULT {
    let mut host: *mut host = impl_from_ITextHost(iface);

    if (*host).use_set_rect() == 0 {
        *rect = (*host).client_rect;
        if (*host).client_edge() != 0 {
            (*rect).top += 1;
        }
        InflateRect(rect, -1, 0);
    } else {
        *rect = (*host).set_rect;
    }

    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetViewInset(iface: *mut ITextHost2, rect: *mut RECT) -> HRESULT {
    SetRectEmpty(rect as LPRECT);
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetViewInset(iface: *mut ITextHost2, rect: *mut RECT) -> HRESULT {
    SetRectEmpty(rect as LPRECT);
    return S_OK;
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetCharFormat(
    iface: *mut ITextHost2,
    ppCF: *mut *const CHARFORMATW,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetCharFormat(
    iface: *mut ITextHost2,
    ppCF: *mut *const CHARFORMATW,
) -> HRESULT {
    E_NOTIMPL
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetParaFormat(iface: *mut ITextHost2, fmt: *mut *const PARAFORMAT) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *fmt = core::ptr::addr_of_mut!((*host).para_fmt) as *const PARAFORMAT;
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetParaFormat(iface: *mut ITextHost2, fmt: *mut *const PARAFORMAT) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *fmt = core::ptr::addr_of_mut!((*host).para_fmt) as *const PARAFORMAT;
    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetSysColor(iface: *mut ITextHost2, index: core::ffi::c_int) -> COLORREF {
    let host: *mut host = impl_from_ITextHost(iface);

    if index == (COLOR_WINDOW as ::core::ffi::c_int) && (*host).use_back_colour() as ::core::ffi::c_int != 0 {
        return (*host).back_colour;
    }
    return GetSysColor(index) as COLORREF;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetSysColor(iface: *mut ITextHost2, index: core::ffi::c_int) -> COLORREF {
    let host: *mut host = impl_from_ITextHost(iface);

    if index == (COLOR_WINDOW as ::core::ffi::c_int) && (*host).use_back_colour() as ::core::ffi::c_int != 0 {
        return (*host).back_colour;
    }
    return GetSysColor(index) as COLORREF;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetBackStyle(iface: *mut ITextHost2, style: *mut TXTBACKSTYLE) -> HRESULT {
    *style = TXTBACK_OPAQUE;
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetBackStyle(iface: *mut ITextHost2, style: *mut TXTBACKSTYLE) -> HRESULT {
    *style = TXTBACK_OPAQUE;
    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetMaxLength(iface: *mut ITextHost2, length: *mut DWORD) -> HRESULT {
    *length = INFINITE as DWORD;
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetMaxLength(iface: *mut ITextHost2, length: *mut DWORD) -> HRESULT {
    *length = INFINITE as DWORD;
    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetScrollBars(iface: *mut ITextHost2, scrollbars: *mut DWORD) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);

    *scrollbars = (*host).scrollbars;
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetScrollBars(iface: *mut ITextHost2, scrollbars: *mut DWORD) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);

    *scrollbars = (*host).scrollbars;
    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetPasswordChar(iface: *mut ITextHost2, c: *mut WCHAR) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);

    *c = (*host).password_char;
    return if *c != 0 { S_OK } else { S_FALSE };
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetPasswordChar(iface: *mut ITextHost2, c: *mut WCHAR) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);

    *c = (*host).password_char;
    return if *c != 0 { S_OK } else { S_FALSE };
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetAcceleratorPos(iface: *mut ITextHost2, pos: *mut LONG) -> HRESULT {
    *pos = -(1 as LONG);
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetAcceleratorPos(iface: *mut ITextHost2, pos: *mut LONG) -> HRESULT {
    *pos = -(1 as LONG);
    return S_OK;
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetExtent(
    iface: *mut ITextHost2,
    extent: *mut SIZEL,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetExtent(
    iface: *mut ITextHost2,
    extent: *mut SIZEL,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_OnTxCharFormatChange(
    iface: *mut ITextHost2,
    pcf: *const CHARFORMATW,
) -> HRESULT {
    S_OK
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_OnTxCharFormatChange(
    iface: *mut ITextHost2,
    pcf: *const CHARFORMATW,
) -> HRESULT {
    S_OK
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_OnTxParaFormatChange(
    iface: *mut ITextHost2,
    ppf: *const PARAFORMAT,
) -> HRESULT {
    S_OK
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_OnTxParaFormatChange(
    iface: *mut ITextHost2,
    ppf: *const PARAFORMAT,
) -> HRESULT {
    S_OK
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetPropertyBits(iface: *mut ITextHost2, mask: DWORD, bits: *mut DWORD) -> HRESULT {
    let mut host: *mut host = impl_from_ITextHost(iface);

    *bits = (*host).props & mask;
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetPropertyBits(iface: *mut ITextHost2, mask: DWORD, bits: *mut DWORD) -> HRESULT {
    let mut host: *mut host = impl_from_ITextHost(iface);

    *bits = (*host).props & mask;
    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxNotify(iface: *mut ITextHost2, iNotify: DWORD, pv: *mut core::ffi::c_void) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    let mut id: UINT = 0;

    if (*host).parent.is_null() {
        return S_OK;
    }

    id = GetWindowLongW((*host).window, GWLP_ID) as UINT;

    // action: 0 = break (return S_OK), 1 = send WM_COMMAND-style message, 2 = return E_FAIL
    let mut action: u8 = 0;
    match iNotify {
        EN_DROPFILES | EN_LINK | EN_OLEOPFAILED | EN_PROTECTED | EN_REQUESTRESIZE | EN_SAVECLIPBOARD | EN_SELCHANGE | EN_STOPNOUNDO => {
            /* FIXME: Verify this assumption that pv starts with NMHDR. */
            let info: *mut NMHDR = pv as *mut NMHDR;
            if info.is_null() {
                return E_FAIL;
            }

            (*info).hwndFrom = (*host).window;
            (*info).idFrom = id as UINT_PTR;
            (*info).code = iNotify as UINT;
            SendMessageW((*host).parent, WM_NOTIFY, id as WPARAM, info as LPARAM);
            action = 0;
        }

        EN_UPDATE => {
            /* Only sent when the window is visible. */
            if IsWindowVisible((*host).window) == 0 {
                action = 0;
            } else {
                /* Fall through */
                action = 1;
            }
        }
        EN_CHANGE | EN_ERRSPACE | EN_HSCROLL | EN_KILLFOCUS | EN_MAXTEXT | EN_SETFOCUS | EN_VSCROLL => {
            action = 1;
        }

        EN_MSGFILTER => {
            FIXME!("EN_MSGFILTER is documented as not being sent to TxNotify\n");
            /* fall through */
            action = 2;
        }
        _ => {
            action = 2;
        }
    }

    if action == 1 {
        SendMessageW(
            (*host).parent,
            WM_COMMAND,
            MAKEWPARAM!(id as WORD, iNotify as WORD) as WPARAM,
            (*host).window as LPARAM,
        );
    } else if action == 2 {
        return E_FAIL;
    }

    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxNotify(iface: *mut ITextHost2, iNotify: DWORD, pv: *mut core::ffi::c_void) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    let mut id: UINT = 0;

    if (*host).parent.is_null() {
        return S_OK;
    }

    id = GetWindowLongW((*host).window, GWLP_ID) as UINT;

    // action: 0 = break (return S_OK), 1 = send WM_COMMAND-style message, 2 = return E_FAIL
    let mut action: u8 = 0;
    match iNotify {
        EN_DROPFILES | EN_LINK | EN_OLEOPFAILED | EN_PROTECTED | EN_REQUESTRESIZE | EN_SAVECLIPBOARD | EN_SELCHANGE | EN_STOPNOUNDO => {
            /* FIXME: Verify this assumption that pv starts with NMHDR. */
            let info: *mut NMHDR = pv as *mut NMHDR;
            if info.is_null() {
                return E_FAIL;
            }

            (*info).hwndFrom = (*host).window;
            (*info).idFrom = id as UINT_PTR;
            (*info).code = iNotify as UINT;
            SendMessageW((*host).parent, WM_NOTIFY, id as WPARAM, info as LPARAM);
            action = 0;
        }

        EN_UPDATE => {
            /* Only sent when the window is visible. */
            if IsWindowVisible((*host).window) == 0 {
                action = 0;
            } else {
                /* Fall through */
                action = 1;
            }
        }
        EN_CHANGE | EN_ERRSPACE | EN_HSCROLL | EN_KILLFOCUS | EN_MAXTEXT | EN_SETFOCUS | EN_VSCROLL => {
            action = 1;
        }

        EN_MSGFILTER => {
            FIXME!("EN_MSGFILTER is documented as not being sent to TxNotify\n");
            /* fall through */
            action = 2;
        }
        _ => {
            action = 2;
        }
    }

    if action == 1 {
        SendMessageW(
            (*host).parent,
            WM_COMMAND,
            MAKEWPARAM!(id as WORD, iNotify as WORD) as WPARAM,
            (*host).window as LPARAM,
        );
    } else if action == 2 {
        return E_FAIL;
    }

    return S_OK;
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxImmGetContext(iface: *mut ITextHost2) -> HIMC {
    let host: *mut host = impl_from_ITextHost(iface);
    return ImmGetContext((*host).window);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxImmGetContext(iface: *mut ITextHost2) -> HIMC {
    let host: *mut host = impl_from_ITextHost(iface);
    return ImmGetContext((*host).window);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxImmReleaseContext(mut iface: *mut ITextHost2, mut context: HIMC) {
    let mut host: *mut host = impl_from_ITextHost(iface);
    ImmReleaseContext((*host).window, context);
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxImmReleaseContext(mut iface: *mut ITextHost2, mut context: HIMC) {
    let mut host: *mut host = impl_from_ITextHost(iface);
    ImmReleaseContext((*host).window, context);
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetSelectionBarWidth(iface: *mut ITextHost2, width: *mut LONG) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *width = if (*host).sel_bar() != 0 { 225 } else { 0 };
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetSelectionBarWidth(iface: *mut ITextHost2, width: *mut LONG) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *width = if (*host).sel_bar() != 0 { 225 } else { 0 };
    return S_OK;
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxIsDoubleClickPending(
    iface: *mut ITextHost2,
) -> BOOL {
    (FALSE as i32)
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxIsDoubleClickPending(
    iface: *mut ITextHost2,
) -> BOOL {
    (FALSE as i32)
}
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetWindow(iface: *mut ITextHost2, hwnd: *mut HWND) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *hwnd = (*host).window;
    return S_OK;
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetWindow(iface: *mut ITextHost2, hwnd: *mut HWND) -> HRESULT {
    let host: *mut host = impl_from_ITextHost(iface);
    *hwnd = (*host).window;
    return S_OK;
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetForegroundWindow(
    iface: *mut ITextHost2,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetForegroundWindow(
    iface: *mut ITextHost2,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetPalette(iface: *mut ITextHost2) -> HPALETTE {
    (NULL).cast()
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetPalette(iface: *mut ITextHost2) -> HPALETTE {
    (NULL).cast()
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetEastAsianFlags(
    iface: *mut ITextHost2,
    flags: *mut LONG,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetEastAsianFlags(
    iface: *mut ITextHost2,
    flags: *mut LONG,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxSetCursor2(
    iface: *mut ITextHost2,
    cursor: HCURSOR,
    text: BOOL,
) -> HCURSOR {
    (NULL).cast()
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxSetCursor2(
    iface: *mut ITextHost2,
    cursor: HCURSOR,
    text: BOOL,
) -> HCURSOR {
    (NULL).cast()
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxFreeTextServicesNotification(
    iface: *mut ITextHost2,
) {}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxFreeTextServicesNotification(
    iface: *mut ITextHost2,
) {}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetEditStyle(
    iface: *mut ITextHost2,
    item: DWORD,
    data: *mut DWORD,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetEditStyle(
    iface: *mut ITextHost2,
    item: DWORD,
    data: *mut DWORD,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetWindowStyles(
    iface: *mut ITextHost2,
    style: *mut DWORD,
    ex_style: *mut DWORD,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetWindowStyles(
    iface: *mut ITextHost2,
    style: *mut DWORD,
    ex_style: *mut DWORD,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxShowDropCaret(
    iface: *mut ITextHost2,
    show: BOOL,
    hdc: HDC,
    rect: *const RECT,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxShowDropCaret(
    iface: *mut ITextHost2,
    show: BOOL,
    hdc: HDC,
    rect: *const RECT,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxDestroyCaret(
    iface: *mut ITextHost2,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxDestroyCaret(
    iface: *mut ITextHost2,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "thiscall" fn ITextHostImpl_TxGetHorzExtent(
    iface: *mut ITextHost2,
    horz_extent: *mut LONG,
) -> HRESULT {
    E_NOTIMPL
}

#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn ITextHostImpl_TxGetHorzExtent(
    iface: *mut ITextHost2,
    horz_extent: *mut LONG,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "C" fn get_msg_name(msg: UINT) -> *const ::core::ffi::c_char {
    if msg >= EM_GETSEL as UINT && msg <= EM_CHARFROMPOS as UINT {
        return edit_messages[msg.wrapping_sub(EM_GETSEL as UINT) as usize];
    }
    if msg >= EM_CANPASTE as UINT && msg <= EM_GETIMEMODEBIAS as UINT {
        return richedit_messages[msg.wrapping_sub(EM_CANPASTE as UINT) as usize];
    }
    return b"\0".as_ptr() as *const ::core::ffi::c_char;
}

unsafe extern "C" fn create_windowed_editor(hwnd: HWND, create: *mut CREATESTRUCTW, emulate_10: BOOL) -> BOOL {
    let host: *mut host = host_create(hwnd, create, emulate_10);
    let mut unk: *mut IUnknown = core::ptr::null_mut();
    let mut hr: HRESULT;

    if host.is_null() {
        return (FALSE) as BOOL;
    }

    hr = create_text_services(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*host).ITextHost_iface) as *mut ITextHost,
        core::ptr::addr_of_mut!(unk),
        emulate_10,
    );
    if hr < 0 {
        ITextHost2_Release(core::ptr::addr_of_mut!((*host).ITextHost_iface));
        return (FALSE) as BOOL;
    }
    IUnknown_QueryInterface(
        unk,
        core::ptr::addr_of!(IID_ITextServices),
        core::ptr::addr_of_mut!((*host).text_srv) as *mut *mut core::ffi::c_void,
    );
    IUnknown_Release(unk);

    SetWindowLongPtrW(hwnd, 0, host as LONG_PTR);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_lineA(
    text_srv: *mut ITextServices,
    wparam: WPARAM,
    lparam: LPARAM,
    res: *mut LRESULT,
) -> HRESULT {
    let mut len: LRESULT = USHRT_MAX as LRESULT;
    let mut sizeA: WORD;
    let mut hr: HRESULT;
    let mut buf: *mut WCHAR;

    *res = 0 as LRESULT;
    sizeA = *(lparam as *mut WORD);
    *(lparam as *mut WORD) = 0 as WORD;
    if sizeA == 0 {
        return S_OK as HRESULT;
    }
    buf = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if buf.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    *(buf as *mut WORD) = len as WORD;
    hr = ITextServices_TxSendMessage!(
        text_srv,
        EM_GETLINE as UINT,
        wparam,
        buf as LPARAM,
        core::ptr::addr_of_mut!(len),
    );
    if hr == S_OK as HRESULT && len != 0 {
        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            buf as LPCWSTR,
            len as ::core::ffi::c_int,
            lparam as LPSTR,
            sizeA as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as LRESULT;
        if len == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER as DWORD {
            len = sizeA as LRESULT;
        }
        if len < sizeA as LRESULT {
            *(lparam as *mut ::core::ffi::c_char).offset(len as isize) = 0 as ::core::ffi::c_char;
        }
        *res = len;
    }
    free(buf as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn get_text_rangeA(
    mut host: *mut host,
    mut rangeA: *mut TEXTRANGEA,
    mut res: *mut LRESULT,
) -> HRESULT {
    let mut range: TEXTRANGEW = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut len: LRESULT = 0;

    *res = 0 as LRESULT;
    if (*rangeA).chrg.cpMin < 0 as LONG {
        return S_OK;
    }
    ITextServices_TxSendMessage!(
        (*host).text_srv,
        WM_GETTEXTLENGTH as UINT,
        0 as WPARAM,
        0 as LPARAM,
        core::ptr::addr_of_mut!(len),
    );
    range.chrg = (*rangeA).chrg;
    if (range.chrg.cpMin == 0 as LONG
        && range.chrg.cpMax == -(1 as LONG))
        || range.chrg.cpMax as LRESULT > len
    {
        range.chrg.cpMax = len as LONG;
    }
    if range.chrg.cpMin >= range.chrg.cpMax {
        return S_OK;
    }
    count = (range.chrg.cpMax - range.chrg.cpMin + 1 as LONG) as ::core::ffi::c_uint;
    range.lpstrText = malloc(
        (count as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if range.lpstrText.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = ITextServices_TxSendMessage!(
        (*host).text_srv,
        EM_GETTEXTRANGE as UINT,
        0 as WPARAM,
        core::ptr::addr_of_mut!(range) as LPARAM,
        core::ptr::addr_of_mut!(len),
    );
    if hr == S_OK && len != 0 {
        if (*host).emulate_10() == 0 {
            count = INT_MAX as ::core::ffi::c_uint;
        }
        len = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            range.lpstrText as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            (*rangeA).lpstrText,
            count as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) as LRESULT;
        if (*host).emulate_10() == 0 {
            *res = len - 1 as LRESULT;
        } else {
            *res = count.wrapping_sub(1 as ::core::ffi::c_uint) as LRESULT;
            *(*rangeA).lpstrText.offset(*res as isize) = 0 as CHAR;
        }
    }
    free(range.lpstrText as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn set_options(
    mut host: *mut host,
    mut op: DWORD,
    mut value: DWORD,
    mut res: *mut LRESULT,
) -> HRESULT {
    let mut style: DWORD = 0;
    let mut old_options: DWORD = 0;
    let mut new_options: DWORD = 0;
    let mut change: DWORD = 0;
    let mut props_mask: DWORD = 0;
    let mut mask: DWORD = ECO_AUTOWORDSELECTION
        | ECO_AUTOVSCROLL
        | ECO_AUTOHSCROLL
        | ECO_NOHIDESEL
        | ECO_READONLY
        | ECO_WANTRETURN
        | ECO_SAVESEL
        | ECO_SELECTIONBAR
        | ECO_VERTICAL;

    new_options = SendMessageW(
        (*host).window,
        EM_GETOPTIONS,
        0,
        0,
    ) as DWORD;
    old_options = new_options;

    match op {
        ECOOP_SET => {
            new_options = value;
        }
        ECOOP_OR => {
            new_options |= value;
        }
        ECOOP_AND => {
            new_options &= value;
        }
        ECOOP_XOR => {
            new_options ^= value;
        }
        _ => {}
    }
    new_options &= mask;

    change = new_options ^ old_options;

    if change & ECO_AUTOWORDSELECTION != 0 {
        (*host).props ^= TXTBIT_AUTOWORDSEL;
        props_mask |= TXTBIT_AUTOWORDSEL;
    }
    if change & ECO_AUTOVSCROLL != 0 {
        (*host).scrollbars ^= WS_VSCROLL;
        props_mask |= TXTBIT_SCROLLBARCHANGE;
    }
    if change & ECO_AUTOHSCROLL != 0 {
        (*host).scrollbars ^= WS_HSCROLL;
        props_mask |= TXTBIT_SCROLLBARCHANGE;
    }
    if change & ECO_NOHIDESEL != 0 {
        (*host).props ^= TXTBIT_HIDESELECTION;
        props_mask |= TXTBIT_HIDESELECTION;
    }
    if change & ECO_READONLY != 0 {
        (*host).props ^= TXTBIT_READONLY;
        props_mask |= TXTBIT_READONLY;
    }
    if change & ECO_SAVESEL != 0 {
        (*host).props ^= TXTBIT_SAVESELECTION;
        props_mask |= TXTBIT_SAVESELECTION;
    }
    if change & ECO_SELECTIONBAR != 0 {
        (*host).set_sel_bar((*host).sel_bar() ^ 1 as ::core::ffi::c_uint);
        props_mask |= TXTBIT_SELBARCHANGE;
        if (*host).use_set_rect() != 0 {
            let mut width: ::core::ffi::c_int = (SELECTIONBAR_WIDTH as i32);
            (*host).set_rect.left += (if (*host).sel_bar() as ::core::ffi::c_int != 0 {
                width
            } else {
                -width
            }) as LONG;
            props_mask |= TXTBIT_CLIENTRECTCHANGE;
        }
    }
    if change & ECO_VERTICAL != 0 {
        (*host).props ^= TXTBIT_VERTICAL;
        props_mask |= TXTBIT_VERTICAL;
    }
    if change & ECO_WANTRETURN != 0 {
        (*host).set_want_return(
            (*host).want_return() ^ 1 as ::core::ffi::c_uint,
        );
    }

    if props_mask != 0 {
        ITextServices_OnTxPropertyBitsChange!(
            (*host).text_srv,
            props_mask,
            (*host).props & props_mask,
        );
    }

    *res = new_options as LRESULT;

    mask &= !ECO_AUTOWORDSELECTION; /* doesn't correspond to a window style */
    style = GetWindowLongW((*host).window, GWL_STYLE) as DWORD;
    style = ((style & !mask) as LRESULT | *res & mask as LRESULT) as DWORD;
    SetWindowLongW((*host).window, GWL_STYLE, style as LONG);
    return S_OK;
}

unsafe extern "C" fn handle_dialog_enter(host: *mut host) -> BOOL {
    let ctrl_is_down: BOOL = GetKeyState(VK_CONTROL as ::core::ffi::c_int) as BOOL & 0x8000 as BOOL;

    if ctrl_is_down != 0 {
        return TRUE as BOOL;
    }

    if (*host).want_return() != 0 {
        return FALSE as BOOL;
    }

    if !(*host).parent.is_null() {
        let id: DWORD = SendMessageW(
            (*host).parent,
            DM_GETDEFID as UINT,
            0 as WPARAM,
            0 as LPARAM,
        ) as DWORD;
        if HIWORD!(id) as ::core::ffi::c_int == DC_HASDEFID as ::core::ffi::c_int {
            let ctrl: HWND = GetDlgItem(
                (*host).parent,
                LOWORD!(id) as ::core::ffi::c_int,
            );
            if !ctrl.is_null() {
                SendMessageW(
                    (*host).parent,
                    WM_NEXTDLGCTL as UINT,
                    ctrl as WPARAM,
                    TRUE as LPARAM,
                );
                PostMessageW(
                    ctrl,
                    WM_KEYDOWN as UINT,
                    VK_RETURN as WPARAM,
                    0 as LPARAM,
                );
            }
        }
    }
    return TRUE as BOOL;
}

unsafe extern "C" fn send_msg_filter(
    host: *mut host,
    msg: UINT,
    wparam: *mut WPARAM,
    lparam: *mut LPARAM,
) -> LRESULT {
    let mut msgf: MSGFILTER = core::mem::zeroed();
    let mut res: LRESULT = 0;
    if (*host).parent.is_null() {
        return 0;
    }
    msgf.nmhdr.hwndFrom = (*host).window;
    msgf.nmhdr.idFrom = GetWindowLongW((*host).window, GWLP_ID) as UINT_PTR;
    msgf.nmhdr.code = EN_MSGFILTER as UINT;
    msgf.msg = msg;
    msgf.wParam = *wparam;
    msgf.lParam = *lparam;
    res = SendMessageW(
        (*host).parent,
        WM_NOTIFY as UINT,
        msgf.nmhdr.idFrom as WPARAM,
        core::ptr::addr_of_mut!(msgf) as LPARAM,
    );
    if res != 0 {
        return res;
    }
    *wparam = msgf.wParam;
    *lparam = msgf.lParam;

    return 0;
}

unsafe extern "C" fn RichEditWndProc_common(
    mut hwnd: HWND,
    mut msg: UINT,
    mut wparam: WPARAM,
    mut lparam: LPARAM,
    mut unicode: BOOL,
) -> LRESULT {
    let mut host: *mut host = core::ptr::null_mut::<host>();
    let mut hr: HRESULT = S_OK as HRESULT;
    let mut res: LRESULT = 0 as LRESULT;

    host = GetWindowLongPtrW(hwnd, 0) as *mut host;
    if host.is_null() {
        if msg == WM_NCCREATE {
            let mut pcs: *mut CREATESTRUCTW = lparam as *mut CREATESTRUCTW;
            return create_windowed_editor(hwnd, pcs, (FALSE) as BOOL) as LRESULT;
        } else {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
    }

    if (((*host).event_mask & ENM_KEYEVENTS) != 0
        && msg >= WM_KEYFIRST
        && msg <= WM_KEYLAST)
        || (((*host).event_mask & ENM_MOUSEEVENTS) != 0
            && msg >= WM_MOUSEFIRST
            && msg <= WM_MOUSELAST)
        || (((*host).event_mask & ENM_SCROLLEVENTS) != 0
            && msg >= WM_HSCROLL
            && msg <= WM_VSCROLL)
    {
        (*host).notify_level = (*host).notify_level.wrapping_add(1);
        res = send_msg_filter(
            host,
            msg,
            core::ptr::addr_of_mut!(wparam),
            core::ptr::addr_of_mut!(lparam),
        );
        (*host).notify_level = (*host).notify_level.wrapping_sub(1);
        if (*host).notify_level == 0 && (*host).defer_release() != 0 {
            ITextHost2_Release(core::ptr::addr_of_mut!((*host).ITextHost_iface));
            return 0 as LRESULT;
        }

        if res != 0 {
            return 0 as LRESULT;
        }
    }

    'sw: {
        match msg {
            WM_CHAR => {
                let mut wc: WCHAR = wparam as WCHAR;

                if unicode == 0 {
                    MultiByteToWideChar(
                        CP_ACP,
                        0,
                        core::ptr::addr_of_mut!(wparam) as *mut ::core::ffi::c_char as LPCSTR,
                        1,
                        core::ptr::addr_of_mut!(wc),
                        1,
                    );
                }
                if wparam == ('\r' as WPARAM)
                    && (*host).dialog_mode() != 0
                    && (*host).emulate_10() != 0
                    && handle_dialog_enter(host) != 0
                {
                    break 'sw;
                }
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    msg,
                    wc as WPARAM,
                    lparam,
                    core::ptr::addr_of_mut!(res),
                );
                break 'sw;
            }

            WM_CREATE => {
                let mut createW: *mut CREATESTRUCTW = lparam as *mut CREATESTRUCTW;
                let mut createA: *mut CREATESTRUCTA = lparam as *mut CREATESTRUCTA;
                let mut text: *mut ::core::ffi::c_void = core::ptr::null_mut();
                let mut textW: *mut WCHAR = core::ptr::null_mut();
                let mut codepage: LONG = (if unicode != 0 {
                    CP_UNICODE
                } else {
                    CP_ACP
                }) as LONG;
                let mut len: ::core::ffi::c_int = 0;
                let mut evmask: LRESULT = 0;

                ITextServices_OnTxInPlaceActivate!((*host).text_srv, core::ptr::null_mut());

                if lparam != 0 {
                    text = if unicode != 0 {
                        (*createW).lpszName as *mut ::core::ffi::c_void
                    } else {
                        (*createA).lpszName as *mut ::core::ffi::c_void
                    };
                    textW = ME_ToUnicode(
                        codepage,
                        text as LPVOID,
                        core::ptr::addr_of_mut!(len),
                    ) as *mut WCHAR;
                }
                ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_GETEVENTMASK,
                    0 as WPARAM,
                    0 as LPARAM,
                    core::ptr::addr_of_mut!(evmask),
                );
                ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_SETEVENTMASK,
                    0 as WPARAM,
                    (evmask as LPARAM) & (!(ENM_CHANGE) as LPARAM),
                    core::ptr::addr_of_mut!(evmask),
                );
                ITextServices_TxSetText!((*host).text_srv, textW);
                ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_SETEVENTMASK,
                    0 as WPARAM,
                    evmask as LPARAM,
                    core::ptr::null_mut(),
                );
                if lparam != 0 {
                    ME_EndToUnicode(codepage, textW as LPVOID);
                }
                break 'sw;
            }
            WM_DESTROY => {
                if (*host).notify_level == 0 {
                    ITextHost2_Release(core::ptr::addr_of_mut!((*host).ITextHost_iface));
                } else {
                    (*host).set_defer_release(1 as ::core::ffi::c_uint);
                }
                return 0 as LRESULT;
            }

            WM_ERASEBKGND => {
                let mut hdc: HDC = wparam as HDC;
                let mut rc: RECT = core::mem::zeroed();
                let mut brush: HBRUSH = core::ptr::null_mut();

                if GetUpdateRect(
                    hwnd,
                    core::ptr::addr_of_mut!(rc),
                    (TRUE) as BOOL,
                ) != 0
                {
                    brush = CreateSolidBrush(ITextHost_TxGetSysColor!(
                        core::ptr::addr_of_mut!((*host).ITextHost_iface),
                        COLOR_WINDOW as ::core::ffi::c_int,
                    ));
                    FillRect(hdc, core::ptr::addr_of_mut!(rc), brush);
                    DeleteObject((brush).cast());
                }
                return 1 as LRESULT;
            }
            EM_FINDTEXT => {
                let mut params: *mut FINDTEXTW = lparam as *mut FINDTEXTW;
                let mut new_params: FINDTEXTW = core::mem::zeroed();
                let mut len: ::core::ffi::c_int = 0;

                if unicode == 0 {
                    new_params.chrg = (*params).chrg;
                    new_params.lpstrText = ME_ToUnicode(
                        (CP_ACP) as LONG,
                        (*params).lpstrText as *mut ::core::ffi::c_char as LPVOID,
                        core::ptr::addr_of_mut!(len),
                    ) as LPCWSTR;
                    params = core::ptr::addr_of_mut!(new_params);
                }
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_FINDTEXTW,
                    wparam,
                    params as LPARAM,
                    core::ptr::addr_of_mut!(res),
                );
                if unicode == 0 {
                    ME_EndToUnicode(
                        (CP_ACP) as LONG,
                        new_params.lpstrText as *mut WCHAR as LPVOID,
                    );
                }
                break 'sw;
            }
            EM_FINDTEXTEX => {
                let mut paramsA: *mut FINDTEXTEXA = lparam as *mut FINDTEXTEXA;
                let mut params: *mut FINDTEXTEXW = lparam as *mut FINDTEXTEXW;
                let mut new_params: FINDTEXTEXW = core::mem::zeroed();
                let mut len: ::core::ffi::c_int = 0;

                if unicode == 0 {
                    new_params.chrg = (*params).chrg;
                    new_params.lpstrText = ME_ToUnicode(
                        (CP_ACP) as LONG,
                        (*params).lpstrText as *mut ::core::ffi::c_char as LPVOID,
                        core::ptr::addr_of_mut!(len),
                    ) as LPCWSTR;
                    params = core::ptr::addr_of_mut!(new_params);
                }
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_FINDTEXTEXW,
                    wparam,
                    params as LPARAM,
                    core::ptr::addr_of_mut!(res),
                );
                if unicode == 0 {
                    ME_EndToUnicode(
                        (CP_ACP) as LONG,
                        new_params.lpstrText as *mut WCHAR as LPVOID,
                    );
                    (*paramsA).chrgText = (*params).chrgText;
                }
                break 'sw;
            }
            WM_GETDLGCODE => {
                if lparam != 0 {
                    (*host).set_dialog_mode(TRUE as ::core::ffi::c_uint);
                }

                res = (DLGC_WANTCHARS | DLGC_WANTTAB | DLGC_WANTARROWS)
                    as LRESULT;
                if ((*host).props & (TXTBIT_MULTILINE as DWORD)) != 0 {
                    res |= DLGC_WANTMESSAGE as LRESULT;
                }
                if ((*host).props & (TXTBIT_SAVESELECTION as DWORD)) == 0 {
                    res |= DLGC_HASSETSEL as LRESULT;
                }
                break 'sw;
            }

            EM_GETLINE => {
                if unicode != 0 {
                    hr = ITextServices_TxSendMessage!(
                        (*host).text_srv,
                        msg,
                        wparam,
                        lparam,
                        core::ptr::addr_of_mut!(res),
                    );
                } else {
                    hr = get_lineA(
                        (*host).text_srv,
                        wparam,
                        lparam,
                        core::ptr::addr_of_mut!(res),
                    );
                }
                break 'sw;
            }

            EM_GETPASSWORDCHAR => {
                ITextHost_TxGetPasswordChar!(
                    core::ptr::addr_of_mut!((*host).ITextHost_iface),
                    core::ptr::addr_of_mut!(res) as *mut WCHAR,
                );
                break 'sw;
            }

            EM_GETRECT => {
                hr = ITextHost_TxGetClientRect!(
                    core::ptr::addr_of_mut!((*host).ITextHost_iface),
                    lparam as LPRECT,
                );
                break 'sw;
            }

            EM_GETSELTEXT => {
                let mut range: TEXTRANGEA = core::mem::zeroed();

                if unicode != 0 {
                    hr = ITextServices_TxSendMessage!(
                        (*host).text_srv,
                        msg,
                        wparam,
                        lparam,
                        core::ptr::addr_of_mut!(res),
                    );
                } else {
                    ITextServices_TxSendMessage!(
                        (*host).text_srv,
                        EM_EXGETSEL,
                        0 as WPARAM,
                        core::ptr::addr_of_mut!(range.chrg) as LPARAM,
                        core::ptr::addr_of_mut!(res),
                    );
                    range.lpstrText = lparam as *mut ::core::ffi::c_char as LPSTR;
                    *range.lpstrText.offset(0 as isize) = '\0' as CHAR;
                    hr = get_text_rangeA(
                        host,
                        core::ptr::addr_of_mut!(range),
                        core::ptr::addr_of_mut!(res),
                    );
                }
                break 'sw;
            }
            EM_GETOPTIONS => {
                if ((*host).props & (TXTBIT_READONLY as DWORD)) != 0 {
                    res |= ECO_READONLY as LRESULT;
                }
                if ((*host).props & (TXTBIT_HIDESELECTION as DWORD)) == 0 {
                    res |= ECO_NOHIDESEL as LRESULT;
                }
                if ((*host).props & (TXTBIT_SAVESELECTION as DWORD)) != 0 {
                    res |= ECO_SAVESEL as LRESULT;
                }
                if ((*host).props & (TXTBIT_AUTOWORDSEL as DWORD)) != 0 {
                    res |= ECO_AUTOWORDSELECTION as LRESULT;
                }
                if ((*host).props & (TXTBIT_VERTICAL as DWORD)) != 0 {
                    res |= ECO_VERTICAL as LRESULT;
                }
                if ((*host).scrollbars & (ES_AUTOHSCROLL as DWORD)) != 0 {
                    res |= ECO_AUTOHSCROLL as LRESULT;
                }
                if ((*host).scrollbars & (ES_AUTOVSCROLL as DWORD)) != 0 {
                    res |= ECO_AUTOVSCROLL as LRESULT;
                }
                if (*host).want_return() != 0 {
                    res |= ECO_WANTRETURN as LRESULT;
                }
                if (*host).sel_bar() != 0 {
                    res |= ECO_SELECTIONBAR as LRESULT;
                }
                break 'sw;
            }

            WM_GETTEXT => {
                let mut params: GETTEXTEX = core::mem::zeroed();

                params.cb = (wparam
                    * ((if unicode != 0 {
                        core::mem::size_of::<WCHAR>()
                    } else {
                        core::mem::size_of::<CHAR>()
                    })) as WPARAM) as DWORD;
                params.flags = GT_USECRLF as DWORD;
                params.codepage = (if unicode != 0 {
                    CP_UNICODE
                } else {
                    CP_ACP
                }) as UINT;
                params.lpDefaultChar = core::ptr::null::<CHAR>();
                params.lpUsedDefChar = core::ptr::null_mut::<BOOL>();
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_GETTEXTEX,
                    core::ptr::addr_of_mut!(params) as WPARAM,
                    lparam,
                    core::ptr::addr_of_mut!(res),
                );
                break 'sw;
            }
            WM_GETTEXTLENGTH => {
                let mut params: GETTEXTLENGTHEX = core::mem::zeroed();

                params.flags = (GTL_CLOSE
                    | (if (*host).emulate_10() != 0 {
                        0
                    } else {
                        GTL_USECRLF
                    })
                    | GTL_NUMCHARS) as DWORD;
                params.codepage = (if unicode != 0 {
                    CP_UNICODE
                } else {
                    CP_ACP
                }) as UINT;
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    EM_GETTEXTLENGTHEX,
                    core::ptr::addr_of_mut!(params) as WPARAM,
                    0 as LPARAM,
                    core::ptr::addr_of_mut!(res),
                );
                break 'sw;
            }
            EM_GETTEXTRANGE => {
                if unicode != 0 {
                    hr = ITextServices_TxSendMessage!(
                        (*host).text_srv,
                        msg,
                        wparam,
                        lparam,
                        core::ptr::addr_of_mut!(res),
                    );
                } else {
                    hr = get_text_rangeA(
                        host,
                        lparam as *mut TEXTRANGEA,
                        core::ptr::addr_of_mut!(res),
                    );
                }
                break 'sw;
            }

            WM_KEYDOWN => {
                match (LOWORD!(wparam)) as u32 {
                    VK_ESCAPE => {
                        if (*host).dialog_mode() != 0 && !(*host).parent.is_null() {
                            PostMessageW(
                                (*host).parent,
                                WM_CLOSE as UINT,
                                0 as WPARAM,
                                0 as LPARAM,
                            );
                        }
                        break 'sw;
                    }
                    VK_TAB => {
                        if (*host).dialog_mode() != 0 && !(*host).parent.is_null() {
                            SendMessageW(
                                (*host).parent,
                                WM_NEXTDLGCTL as UINT,
                                ((GetKeyState((VK_SHIFT as i32)) as ::core::ffi::c_int)
                                    & (0x8000 as ::core::ffi::c_int))
                                    as WPARAM,
                                0 as LPARAM,
                            );
                        }
                        break 'sw;
                    }
                    VK_RETURN => {
                        if (*host).dialog_mode() != 0
                            && (*host).emulate_10() == 0
                            && handle_dialog_enter(host) != 0
                        {
                            break 'sw;
                        }
                        hr = ITextServices_TxSendMessage!(
                            (*host).text_srv,
                            msg,
                            wparam,
                            lparam,
                            core::ptr::addr_of_mut!(res),
                        );
                        break 'sw;
                    }
                    _ => {
                        hr = ITextServices_TxSendMessage!(
                            (*host).text_srv,
                            msg,
                            wparam,
                            lparam,
                            core::ptr::addr_of_mut!(res),
                        );
                    }
                }
                break 'sw;
            }

            WM_PAINT | WM_PRINTCLIENT => {
                let mut hdc: HDC = core::ptr::null_mut();
                let mut rc: RECT = core::mem::zeroed();
                let mut client: RECT = core::mem::zeroed();
                let mut update: RECT = core::mem::zeroed();
                let mut ps: PAINTSTRUCT = core::mem::zeroed();
                let mut brush: HBRUSH = core::ptr::null_mut();
                let mut old_brush: HBRUSH = core::ptr::null_mut();
                let mut view_id: LONG = 0;

                ITextHost_TxGetClientRect!(
                    core::ptr::addr_of_mut!((*host).ITextHost_iface),
                    core::ptr::addr_of_mut!(client),
                );

                if msg == WM_PAINT {
                    /* TODO retrieve if the text document is frozen */
                    hdc = BeginPaint(hwnd, core::ptr::addr_of_mut!(ps));
                    update = ps.rcPaint;
                    view_id = TXTVIEW_ACTIVE as LONG;
                } else {
                    hdc = wparam as HDC;
                    update = client;
                    view_id = TXTVIEW_INACTIVE as LONG;
                }

                brush = CreateSolidBrush(ITextHost_TxGetSysColor!(
                    core::ptr::addr_of_mut!((*host).ITextHost_iface),
                    COLOR_WINDOW as ::core::ffi::c_int,
                ));
                old_brush = SelectObject(hdc, (brush).cast()) as HBRUSH;

                /* Erase area outside of the formatting rectangle */
                if update.top < client.top {
                    rc = update;
                    rc.bottom = client.top;
                    PatBlt(
                        hdc,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        PATCOPY as DWORD,
                    );
                    update.top = client.top;
                }
                if update.bottom > client.bottom {
                    rc = update;
                    rc.top = client.bottom;
                    PatBlt(
                        hdc,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        PATCOPY as DWORD,
                    );
                    update.bottom = client.bottom;
                }
                if update.left < client.left {
                    rc = update;
                    rc.right = client.left;
                    PatBlt(
                        hdc,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        PATCOPY as DWORD,
                    );
                    update.left = client.left;
                }
                if update.right > client.right {
                    rc = update;
                    rc.left = client.right;
                    PatBlt(
                        hdc,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        PATCOPY as DWORD,
                    );
                    update.right = client.right;
                }

                ITextServices_TxDraw!(
                    (*host).text_srv,
                    DVASPECT_CONTENT as DWORD,
                    0 as LONG,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    hdc,
                    core::ptr::null_mut(),
                    core::ptr::null(),
                    core::ptr::null(),
                    core::ptr::addr_of_mut!(update),
                    None,
                    0 as DWORD,
                    view_id,
                );
                SelectObject(hdc, (old_brush).cast());
                DeleteObject((brush).cast());
                if msg == WM_PAINT {
                    EndPaint(hwnd, core::ptr::addr_of_mut!(ps));
                }
                return 0 as LRESULT;
            }
            EM_REPLACESEL => {
                let mut len: ::core::ffi::c_int = 0;
                let mut codepage: LONG = (if unicode != 0 {
                    CP_UNICODE
                } else {
                    CP_ACP
                }) as LONG;
                let mut text: *mut WCHAR = ME_ToUnicode(
                    codepage,
                    lparam as LPVOID,
                    core::ptr::addr_of_mut!(len),
                ) as *mut WCHAR;

                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    msg,
                    wparam,
                    text as LPARAM,
                    core::ptr::addr_of_mut!(res),
                );
                ME_EndToUnicode(codepage, text as LPVOID);
                res = len as LRESULT;
                break 'sw;
            }
            EM_SETBKGNDCOLOR => {
                res = ITextHost_TxGetSysColor!(
                    core::ptr::addr_of_mut!((*host).ITextHost_iface),
                    COLOR_WINDOW as ::core::ffi::c_int,
                ) as LRESULT;
                (*host).set_use_back_colour((wparam == 0) as ::core::ffi::c_uint);
                if (*host).use_back_colour() != 0 {
                    (*host).back_colour = lparam as COLORREF;
                }
                InvalidateRect(
                    hwnd,
                    core::ptr::null::<RECT>(),
                    TRUE as BOOL,
                );
                break 'sw;
            }

            WM_SETCURSOR => {
                let mut pos: POINT = core::mem::zeroed();
                let mut rect: RECT = core::mem::zeroed();

                if hwnd != wparam as HWND {
                    break 'sw;
                }
                GetCursorPos(core::ptr::addr_of_mut!(pos));
                ScreenToClient(hwnd, core::ptr::addr_of_mut!(pos));
                ITextHost_TxGetClientRect!(
                    core::ptr::addr_of_mut!((*host).ITextHost_iface),
                    core::ptr::addr_of_mut!(rect),
                );
                if PtInRect(core::ptr::addr_of_mut!(rect) as LPCRECT, pos) != 0 {
                    ITextServices_OnTxSetCursor!(
                        (*host).text_srv,
                        DVASPECT_CONTENT as DWORD,
                        0 as LONG,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null(),
                        pos.x,
                        pos.y,
                    );
                } else {
                    ITextHost_TxSetCursor!(
                        core::ptr::addr_of_mut!((*host).ITextHost_iface),
                        LoadCursorW(
                            core::ptr::null_mut(),
                            MAKEINTRESOURCEW!(IDC_ARROW),
                        ),
                        FALSE as BOOL,
                    );
                }
                break 'sw;
            }
            EM_SETEVENTMASK => {
                (*host).event_mask = lparam as DWORD;
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    msg,
                    wparam,
                    lparam,
                    core::ptr::addr_of_mut!(res),
                );
                break 'sw;
            }

            EM_SETOPTIONS => {
                hr = set_options(
                    host,
                    (wparam) as DWORD,
                    (lparam) as DWORD,
                    core::ptr::addr_of_mut!(res),
                );
                break 'sw;
            }

            EM_SETPASSWORDCHAR => {
                if wparam == (*host).password_char as WPARAM {
                    break 'sw;
                }
                (*host).password_char = wparam as WCHAR;
                if wparam != 0 {
                    (*host).props |= TXTBIT_USEPASSWORD as DWORD;
                } else {
                    (*host).props &= !(TXTBIT_USEPASSWORD as DWORD);
                }
                ITextServices_OnTxPropertyBitsChange!(
                    (*host).text_srv,
                    TXTBIT_USEPASSWORD as DWORD,
                    (*host).props & (TXTBIT_USEPASSWORD as DWORD),
                );
                break 'sw;
            }

            EM_SETREADONLY => {
                let mut op: DWORD = (if wparam != 0 {
                    ECOOP_OR
                } else {
                    ECOOP_AND
                }) as DWORD;
                let mut mask: DWORD = (if wparam != 0 {
                    ECO_READONLY as DWORD
                } else {
                    !(ECO_READONLY as DWORD)
                }) as DWORD;

                SendMessageW(
                    hwnd,
                    EM_SETOPTIONS as UINT,
                    op as WPARAM,
                    mask as LPARAM,
                );
                return 1 as LRESULT;
            }
            EM_SETRECT | EM_SETRECTNP => {
                let mut rc: *mut RECT = lparam as *mut RECT;

                if rc.is_null() {
                    (*host).set_use_set_rect(0 as ::core::ffi::c_uint);
                } else {
                    if wparam >= 2 as WPARAM {
                        break 'sw;
                    }
                    (*host).set_rect = *rc;
                    if (*host).client_edge() != 0 {
                        InflateRect(
                            core::ptr::addr_of_mut!((*host).set_rect),
                            1,
                            0,
                        );
                        (*host).set_rect.top -= 1 as LONG;
                    }
                    if wparam == 0 {
                        IntersectRect(
                            core::ptr::addr_of_mut!((*host).set_rect),
                            core::ptr::addr_of_mut!((*host).set_rect) as LPCRECT,
                            core::ptr::addr_of_mut!((*host).client_rect) as LPCRECT,
                        );
                    }
                    (*host).set_use_set_rect(1 as ::core::ffi::c_uint);
                }
                ITextServices_OnTxPropertyBitsChange!(
                    (*host).text_srv,
                    TXTBIT_CLIENTRECTCHANGE as DWORD,
                    0 as DWORD,
                );
                break 'sw;
            }
            WM_SETTEXT => {
                let mut textA: *mut ::core::ffi::c_char = lparam as *mut ::core::ffi::c_char;
                let mut text: *mut WCHAR = lparam as *mut WCHAR;
                let mut len: ::core::ffi::c_int = 0;

                if unicode == 0
                    && !textA.is_null()
                    && strncmp(
                        textA,
                        b"{\\rtf\0" as *const u8 as *const ::core::ffi::c_char,
                        5 as size_t,
                    ) != 0
                    && strncmp(
                        textA,
                        b"{\\urtf\0" as *const u8 as *const ::core::ffi::c_char,
                        6 as size_t,
                    ) != 0
                {
                    text = ME_ToUnicode(
                        (CP_ACP) as LONG,
                        textA as LPVOID,
                        core::ptr::addr_of_mut!(len),
                    ) as *mut WCHAR;
                }
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    msg,
                    wparam,
                    text as LPARAM,
                    core::ptr::addr_of_mut!(res),
                );
                if text != lparam as *mut WCHAR {
                    ME_EndToUnicode((CP_ACP) as LONG, text as LPVOID);
                }
                break 'sw;
            }
            EM_SHOWSCROLLBAR => {
                let mut mask: DWORD = 0 as DWORD;
                let mut new: DWORD = 0;

                if wparam == SB_HORZ as WPARAM {
                    mask = WS_HSCROLL as DWORD;
                } else if wparam == SB_VERT as WPARAM {
                    mask = WS_VSCROLL as DWORD;
                } else if wparam == SB_BOTH as WPARAM {
                    mask = (WS_HSCROLL | WS_VSCROLL) as DWORD;
                }

                if mask != 0 {
                    new = if lparam != 0 {
                        mask
                    } else {
                        0 as DWORD
                    };
                    if ((*host).scrollbars & mask) != new {
                        (*host).scrollbars &= !mask;
                        (*host).scrollbars |= new;
                        ITextServices_OnTxPropertyBitsChange!(
                            (*host).text_srv,
                            TXTBIT_SCROLLBARCHANGE as DWORD,
                            0 as DWORD,
                        );
                    }
                }

                res = 0 as LRESULT;
                break 'sw;
            }
            WM_WINDOWPOSCHANGED => {
                let mut client: RECT = core::mem::zeroed();
                let mut winpos: *mut WINDOWPOS = lparam as *mut WINDOWPOS;

                hr = S_FALSE as HRESULT; /* call defwndproc */
                if ((*winpos).flags & (SWP_NOCLIENTSIZE as UINT)) != 0 {
                    break 'sw;
                }
                GetClientRect(hwnd, core::ptr::addr_of_mut!(client));
                if (*host).use_set_rect() != 0 {
                    (*host).set_rect.right += client.right - (*host).client_rect.right;
                    (*host).set_rect.bottom += client.bottom - (*host).client_rect.bottom;
                }
                (*host).client_rect = client;
                ITextServices_OnTxPropertyBitsChange!(
                    (*host).text_srv,
                    TXTBIT_CLIENTRECTCHANGE as DWORD,
                    0 as DWORD,
                );
                break 'sw;
            }
            _ => {
                hr = ITextServices_TxSendMessage!(
                    (*host).text_srv,
                    msg,
                    wparam,
                    lparam,
                    core::ptr::addr_of_mut!(res),
                );
            }
        }
    }

    if hr == S_FALSE as HRESULT {
        res = DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    return res;
}

unsafe extern "system" fn RichEditWndProcW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let mut unicode: BOOL = (TRUE as i32);

    /* Under Win9x RichEdit20W returns ANSI strings, see the tests. */
    if msg == WM_GETTEXT && (GetVersion() & 0x80000000) != 0 {
        unicode = (FALSE as i32);
    }

    return RichEditWndProc_common(hwnd, msg, wparam, lparam, unicode);
}

unsafe extern "system" fn RichEditWndProcA(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    return RichEditWndProc_common(hwnd, msg, wparam, lparam, (FALSE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn RichEditANSIWndProc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    RichEditWndProcA(hwnd, msg, wparam, lparam)
}

#[no_mangle]
pub unsafe extern "system" fn RichEdit10ANSIWndProc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE && GetWindowLongPtrW(hwnd, 0) == 0 {
        let pcs: *mut CREATESTRUCTW = lparam as *mut CREATESTRUCTW;
        return create_windowed_editor(hwnd, pcs, (TRUE) as BOOL) as LRESULT;
    }
    return RichEditANSIWndProc(hwnd, msg, wparam, lparam);
}

unsafe extern "system" fn REComboWndProc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    return DefWindowProcW(hwnd, msg, wparam, lparam);
}

unsafe extern "system" fn REListWndProc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    return DefWindowProcW(hwnd, msg, wparam, lparam);
}

#[no_mangle]
pub unsafe extern "system" fn REExtendedRegisterClass() -> LRESULT {
    let mut wc: WNDCLASSW = core::mem::zeroed();
    let mut result: UINT;

    wc.cbClsExtra = 0 as i32;
    wc.cbWndExtra = 4 as i32;
    wc.hInstance = core::ptr::null_mut();
    wc.hIcon = core::ptr::null_mut();
    wc.hCursor = core::ptr::null_mut();
    wc.hbrBackground = (COLOR_WINDOW as ::core::ffi::c_int + 1) as HBRUSH;
    wc.lpszMenuName = core::ptr::null();

    if listbox_registered == 0 {
        wc.style = (CS_PARENTDC | CS_DBLCLKS | CS_GLOBALCLASS) as UINT;
        wc.lpfnWndProc = Some(REListWndProc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT);
        wc.lpszClassName = RUSTCONV_WSTR_24E6FCDEFA82.as_ptr();
        if RegisterClassW(core::ptr::addr_of_mut!(wc)) != 0 {
            listbox_registered = TRUE as BOOL;
        }
    }

    if combobox_registered == 0 {
        wc.style = (CS_PARENTDC | CS_DBLCLKS | CS_GLOBALCLASS | CS_VREDRAW | CS_HREDRAW) as UINT;
        wc.lpfnWndProc = Some(REComboWndProc as unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT);
        wc.lpszClassName = RUSTCONV_WSTR_977F5A50F9A4.as_ptr();
        if RegisterClassW(core::ptr::addr_of_mut!(wc)) != 0 {
            combobox_registered = TRUE as BOOL;
        }
    }

    result = 0 as UINT;
    if listbox_registered != 0 {
        result += 1 as UINT;
    }
    if combobox_registered != 0 {
        result += 2 as UINT;
    }

    return result as LRESULT;
}

unsafe extern "C" fn register_classes(mut instance: HINSTANCE) -> BOOL {
    let mut wcW: WNDCLASSW = core::mem::zeroed();
    let mut wcA: WNDCLASSA = core::mem::zeroed();

    wcW.style = CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW | CS_GLOBALCLASS;
    wcW.lpfnWndProc = Some(RichEditWndProcW);
    wcW.cbClsExtra = 0;
    wcW.cbWndExtra = core::mem::size_of::<*mut host>() as ::core::ffi::c_int;
    wcW.hInstance = core::ptr::null_mut(); // hInstance would register DLL-local class
    wcW.hIcon = core::ptr::null_mut();
    wcW.hCursor = LoadCursorW(core::ptr::null_mut(), IDC_IBEAM as LPWSTR) as HCURSOR;
    wcW.hbrBackground = GetStockObject((NULL_BRUSH as i32)) as HBRUSH;
    wcW.lpszMenuName = core::ptr::null();

    if (GetVersion() & 0x80000000) == 0
    {
        wcW.lpszClassName = (RICHEDIT_CLASS20W).as_ptr();
        if RegisterClassW(core::ptr::addr_of_mut!(wcW)) == 0 { return (FALSE) as BOOL; }
        wcW.lpszClassName = (MSFTEDIT_CLASS).as_ptr();
        if RegisterClassW(core::ptr::addr_of_mut!(wcW)) == 0 { return (FALSE) as BOOL; }
    }
    else
    {
        // WNDCLASSA/W have the same layout
        wcW.lpszClassName = RICHEDIT20W_CLASS.as_ptr() as LPCWSTR;
        if RegisterClassA(core::ptr::addr_of_mut!(wcW) as *mut WNDCLASSA) == 0 { return (FALSE) as BOOL; }
        wcW.lpszClassName = RICHEDIT50W_CLASS.as_ptr() as LPCWSTR;
        if RegisterClassA(core::ptr::addr_of_mut!(wcW) as *mut WNDCLASSA) == 0 { return (FALSE) as BOOL; }
    }

    wcA.style = CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW | CS_GLOBALCLASS;
    wcA.lpfnWndProc = Some(RichEditWndProcA);
    wcA.cbClsExtra = 0;
    wcA.cbWndExtra = core::mem::size_of::<*mut host>() as ::core::ffi::c_int;
    wcA.hInstance = core::ptr::null_mut(); // hInstance would register DLL-local class
    wcA.hIcon = core::ptr::null_mut();
    wcA.hCursor = LoadCursorW(core::ptr::null_mut(), IDC_IBEAM as LPWSTR) as HCURSOR;
    wcA.hbrBackground = GetStockObject((NULL_BRUSH as i32)) as HBRUSH;
    wcA.lpszMenuName = core::ptr::null();
    wcA.lpszClassName = (RICHEDIT_CLASS20A).as_ptr();
    if RegisterClassA(core::ptr::addr_of_mut!(wcA)) == 0 { return (FALSE) as BOOL; }
    wcA.lpszClassName = b"RichEdit50A\0".as_ptr() as LPCSTR;
    if RegisterClassA(core::ptr::addr_of_mut!(wcA)) == 0 { return (FALSE) as BOOL; }

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(instance: HINSTANCE, reason: DWORD, reserved: *mut core::ffi::c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        dll_instance = instance;
        DisableThreadLibraryCalls(instance as HMODULE);
        if register_classes(instance) == 0 {
            return (FALSE) as BOOL;
        }
        LookupInit();
    } else if reason == DLL_PROCESS_DETACH {
        if !reserved.is_null() {
            // break
        } else {
            UnregisterClassW((RICHEDIT_CLASS20W).as_ptr(), core::ptr::null_mut());
            UnregisterClassW((MSFTEDIT_CLASS).as_ptr(), core::ptr::null_mut());
            UnregisterClassA((RICHEDIT_CLASS20A).as_ptr(), core::ptr::null_mut());
            UnregisterClassA(b"RichEdit50A\0".as_ptr() as *const i8, core::ptr::null_mut());
            if listbox_registered != 0 {
                UnregisterClassW(RUSTCONV_WSTR_24E6FCDEFA82.as_ptr(), core::ptr::null_mut());
            }
            if combobox_registered != 0 {
                UnregisterClassW(RUSTCONV_WSTR_977F5A50F9A4.as_ptr(), core::ptr::null_mut());
            }
            LookupCleanup();
            release_typelib();
        }
    }
    (TRUE as i32)
}

// COM vtable tables — generated from txthost.c by vtbl_gen.py
/// txthost.c:763 `static const ITextHost2Vtbl textHostVtbl`  (slot order: rust:types_amd64.rs)
pub static textHostVtbl: ITextHost2Vtbl = ITextHost2Vtbl {
    QueryInterface: Some(ITextHostImpl_QueryInterface),
    AddRef: Some(ITextHostImpl_AddRef),
    Release: Some(ITextHostImpl_Release),
    TxGetDC: Some(THISCALL!(ITextHostImpl_TxGetDC)),
    TxReleaseDC: Some(THISCALL!(ITextHostImpl_TxReleaseDC)),
    TxShowScrollBar: Some(THISCALL!(ITextHostImpl_TxShowScrollBar)),
    TxEnableScrollBar: Some(THISCALL!(ITextHostImpl_TxEnableScrollBar)),
    TxSetScrollRange: Some(THISCALL!(ITextHostImpl_TxSetScrollRange)),
    TxSetScrollPos: Some(THISCALL!(ITextHostImpl_TxSetScrollPos)),
    TxInvalidateRect: Some(THISCALL!(ITextHostImpl_TxInvalidateRect)),
    TxViewChange: Some(THISCALL!(ITextHostImpl_TxViewChange)),
    TxCreateCaret: Some(THISCALL!(ITextHostImpl_TxCreateCaret)),
    TxShowCaret: Some(THISCALL!(ITextHostImpl_TxShowCaret)),
    TxSetCaretPos: Some(THISCALL!(ITextHostImpl_TxSetCaretPos)),
    TxSetTimer: Some(THISCALL!(ITextHostImpl_TxSetTimer)),
    TxKillTimer: Some(THISCALL!(ITextHostImpl_TxKillTimer)),
    TxScrollWindowEx: Some(THISCALL!(ITextHostImpl_TxScrollWindowEx)),
    TxSetCapture: Some(THISCALL!(ITextHostImpl_TxSetCapture)),
    TxSetFocus: Some(THISCALL!(ITextHostImpl_TxSetFocus)),
    TxSetCursor: Some(THISCALL!(ITextHostImpl_TxSetCursor)),
    TxScreenToClient: Some(THISCALL!(ITextHostImpl_TxScreenToClient)),
    TxClientToScreen: Some(THISCALL!(ITextHostImpl_TxClientToScreen)),
    TxActivate: Some(THISCALL!(ITextHostImpl_TxActivate)),
    TxDeactivate: Some(THISCALL!(ITextHostImpl_TxDeactivate)),
    TxGetClientRect: Some(THISCALL!(ITextHostImpl_TxGetClientRect)),
    TxGetViewInset: Some(THISCALL!(ITextHostImpl_TxGetViewInset)),
    TxGetCharFormat: Some(THISCALL!(ITextHostImpl_TxGetCharFormat)),
    TxGetParaFormat: Some(THISCALL!(ITextHostImpl_TxGetParaFormat)),
    TxGetSysColor: Some(THISCALL!(ITextHostImpl_TxGetSysColor)),
    TxGetBackStyle: Some(THISCALL!(ITextHostImpl_TxGetBackStyle)),
    TxGetMaxLength: Some(THISCALL!(ITextHostImpl_TxGetMaxLength)),
    TxGetScrollBars: Some(THISCALL!(ITextHostImpl_TxGetScrollBars)),
    TxGetPasswordChar: Some(THISCALL!(ITextHostImpl_TxGetPasswordChar)),
    TxGetAcceleratorPos: Some(THISCALL!(ITextHostImpl_TxGetAcceleratorPos)),
    TxGetExtent: Some(THISCALL!(ITextHostImpl_TxGetExtent)),
    OnTxCharFormatChange: Some(THISCALL!(ITextHostImpl_OnTxCharFormatChange)),
    OnTxParaFormatChange: Some(THISCALL!(ITextHostImpl_OnTxParaFormatChange)),
    TxGetPropertyBits: Some(THISCALL!(ITextHostImpl_TxGetPropertyBits)),
    TxNotify: Some(THISCALL!(ITextHostImpl_TxNotify)),
    TxImmGetContext: Some(THISCALL!(ITextHostImpl_TxImmGetContext)),
    TxImmReleaseContext: Some(THISCALL!(ITextHostImpl_TxImmReleaseContext)),
    TxGetSelectionBarWidth: Some(THISCALL!(ITextHostImpl_TxGetSelectionBarWidth)),
    TxIsDoubleClickPending: Some(THISCALL!(ITextHostImpl_TxIsDoubleClickPending)),
    TxGetWindow: Some(THISCALL!(ITextHostImpl_TxGetWindow)),
    TxSetForegroundWindow: Some(THISCALL!(ITextHostImpl_TxSetForegroundWindow)),
    TxGetPalette: Some(THISCALL!(ITextHostImpl_TxGetPalette)),
    TxGetEastAsianFlags: Some(THISCALL!(ITextHostImpl_TxGetEastAsianFlags)),
    TxSetCursor2: Some(THISCALL!(ITextHostImpl_TxSetCursor2)),
    TxFreeTextServicesNotification: Some(THISCALL!(ITextHostImpl_TxFreeTextServicesNotification)),
    TxGetEditStyle: Some(THISCALL!(ITextHostImpl_TxGetEditStyle)),
    TxGetWindowStyles: Some(THISCALL!(ITextHostImpl_TxGetWindowStyles)),
    TxShowDropCaret: Some(THISCALL!(ITextHostImpl_TxShowDropCaret)),
    TxDestroyCaret: Some(THISCALL!(ITextHostImpl_TxDestroyCaret)),
    TxGetHorzExtent: Some(THISCALL!(ITextHostImpl_TxGetHorzExtent)),
};
