//! mshtml's substrate is com-sys (VARENUM and the OLE types). What mshtml uses as a `case`
//! label that com-sys does not carry is transcribed here (values from psdk/winuser.h and
//! xdk/winnt_old.h, typed as ntdll-sys types them), or the match arm would bind as a silent
//! catch-all (profile_derive SWITCH_CONST_IN_BASE_HEADER).
#![allow(dead_code)]

// winnt.h: DllMain's fdwReason (main.c).
pub const DLL_PROCESS_DETACH: u32 = 0;
pub const DLL_PROCESS_ATTACH: u32 = 1;
pub const DLL_THREAD_DETACH: u32 = 3;

// winuser.h: window messages.
pub const WM_CREATE: u32 = 1;
pub const WM_SIZE: u32 = 5;
pub const WM_SETFOCUS: u32 = 7;
pub const WM_PAINT: u32 = 15;
pub const WM_CLOSE: u32 = 16;
pub const WM_MOUSEACTIVATE: u32 = 33;
pub const WM_INITDIALOG: u32 = 272;
pub const WM_COMMAND: u32 = 273;
pub const WM_TIMER: u32 = 275;
pub const WM_LBUTTONDOWN: u32 = 513;
pub const WM_RBUTTONDOWN: u32 = 516;
pub const WM_PARENTNOTIFY: u32 = 528;

// winuser.h: dialog ids, notifications, keys.
pub const IDOK: u32 = 1;
pub const IDCANCEL: u32 = 2;
pub const BN_CLICKED: u32 = 0;
pub const CBN_SELCHANGE: u32 = 1;
pub const VK_F1: u32 = 0x70;
