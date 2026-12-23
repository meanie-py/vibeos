//! WoW64: reading the 64-bit USER shared/desktop-heap structures from a 32-bit client.
//!
//! A WoW64 process runs a 32-bit user32 against a 64-bit win32k. Most of USER is
//! syscall-mediated and therefore marshalled by wow64win — but three things are
//! read *directly* out of shared memory, with no syscall at all:
//!
//!   1. the shared USER handle table (`gSharedInfo.aheList`) — what `ValidateHwnd`
//!      indexes to turn an HWND into a `PWND`,
//!   2. the desktop heap's `WND` / `CLS` objects, reached via `DesktopPtrToUser`,
//!   3. `DESKTOPINFO` (`pvDesktopBase`/`pvDesktopLimit`/`fsHooks`/`spwnd`).
//!
//! Those mappings are already placed below 4GB for WoW64 processes (win32k's
//! `W32Wow64ZeroBits`), so a 32-bit client can *address* them — it just cannot
//! *parse* them, because a 64-bit kernel laid them out with 8-byte pointers. The
//! symptom is M9: `ValidateHwnd` silently returns NULL for every HWND, so
//! `DispatchMessageA` drops WM_PAINT on the floor (field manual §9.58b).
//!
//! This module gives the client a normalizing view of each. `WND` and `CLS` get
//! *snapshots*: the 64-bit object is copied into a native-layout struct which is
//! handed back instead. That is sound because the client's desktop-heap mapping is
//! `PAGE_READONLY` (win32k `IntMapDesktopView`) — user32 never writes through a
//! `PWND`, so a copy cannot lose an update. Snapshots are cached per kernel object
//! so pointer identity stays stable across calls (user32 compares `PWND`s), and
//! refreshed on every lookup so reads see current state.
//!
//! Pointer-valued fields inside a snapshot (`spwnd*`, `pcls`, `strName.Buffer`, …)
//! keep the *kernel* value truncated to 32 bits, exactly as the native i386 path
//! stores them, so a caller's subsequent `DesktopPtrToUser`/`desktop_wnd_to_user`
//! on them works unchanged. The truncation is lossless (heap is below 4GB) and the
//! delta arithmetic wraps mod 2^32.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use win32k_sys::win32k::*;

use crate::internal::{RtlAllocateHeap, RtlGetProcessHeap};
use crate::misc::dllmain::{gHandleEntries, gHandleTable, gSharedInfo};
use crate::ntwrapper::NtUserxGetDesktopMapping;

extern "C" {
    // ntoskrnl/ntdll cdecl variadic debug print.
    pub fn DbgPrint(Format: *const i8, ...) -> ULONG;
    // misc/misc.c: PTHREADINFO GetW32ThreadInfo(VOID) — plain cdecl, NOT stdcall
    // (matches windows/window.rs; an extern "system" decl here would be stdcall on
    // i386 and silently UB-fold the call).
    fn GetW32ThreadInfo() -> PTHREADINFO;
}

/// ntdef.h: `NT_SUCCESS(Status) := (Status >= 0)`.
#[inline]
fn NT_SUCCESS(status: NTSTATUS) -> bool {
    status >= 0
}

/// Snapshot kind tags (NOT the USER handle TYPE_* values — CLS has no handle type).
const SNAP_WND: UINT = 1;
const SNAP_CLS: UINT = 2;
const SNAP_CPD: UINT = 3;
const SNAP_PROP: UINT = 4;
const SNAP_MENU: UINT = 5;

/// `GetWin32ClientInfo()` = `NtCurrentTeb()->Win32ClientInfo` (ntuser.h macro).
#[inline]
pub unsafe fn get_client_info() -> PCLIENTINFO {
    core::ptr::addr_of_mut!((*crate::internal::NtCurrentTeb()).Win32ClientInfo) as PCLIENTINFO
}

/// `SharedPtrToUser()` (user_x.h) — the shared-heap delta, not the desktop one.
#[inline]
unsafe fn SharedPtrToUser(ptr: PVOID) -> PVOID {
    (ptr as ULONG_PTR).wrapping_sub(gSharedInfo.ulSharedDelta as ULONG_PTR) as PVOID
}

// ── the 64-bit shapes ────────────────────────────────────────────────────────
//
// Layout note: on i686-w64-mingw (MS ABI) a `u64` has 8-byte alignment inside a
// struct, exactly as on x86_64 — so declaring every pointer field as `u64` and
// letting the compiler lay the struct out reproduces the 64-bit layout verbatim.
// This is verified: every field of `Wnd64` lands at an identical offset on both
// targets, and the `const _` guards at the bottom of this file re-prove it against
// the *real* structs on every native 64-bit build.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrDeskHead64 {
    pub h: u64,
    pub cLockObj: u32,
    pub Padding0: u32,
    pub pti: u64,
    pub rpdesk: u64,
    pub pSelf: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeUnicodeString64 {
    pub Length: u32,
    /// `MaximumLength:31` + `bAnsi:1` — kept packed; callers use the accessors.
    pub MaxLenAndAnsi: u32,
    pub Buffer: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListEntry64 {
    pub Flink: u64,
    pub Blink: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPos64 {
    pub NormalRect: RECTL,
    pub IconPos: POINTL,
    pub MaxPos: POINTL,
    pub flags: UINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wnd64 {
    pub head: ThrDeskHead64,
    pub state: u32,
    pub state2: u32,
    pub ExStyle: u32,
    pub style: u32,
    pub hModule: u64,
    pub fnid: u32,
    pub Padding1: u32,
    pub spwndNext: u64,
    pub spwndPrev: u64,
    pub spwndParent: u64,
    pub spwndChild: u64,
    pub spwndOwner: u64,
    pub rcWindow: RECTL,
    pub rcClient: RECTL,
    pub lpfnWndProc: u64,
    pub pcls: u64,
    pub hrgnUpdate: u64,
    pub PropListHead: ListEntry64,
    pub PropListItems: u32,
    pub Padding2: u32,
    pub pSBInfo: u64,
    pub SystemMenu: u64,
    pub IDMenu: u64,
    pub hrgnClip: u64,
    pub hrgnNewFrame: u64,
    pub strName: LargeUnicodeString64,
    pub cbwndExtra: u32,
    pub Padding3: u32,
    pub spwndLastActive: u64,
    pub hImc: u64,
    pub dwUserData: u64,
    pub pActCtx: u64,
    pub spwndClipboardListener: u64,
    pub ExStyle2: u32,
    pub InternalPos: InternalPos64,
    /// `Unicode:1 | InternalPosInitialized:1 | HideFocus:1 | HideAccel:1`
    pub Bits: u32,
    pub pSBInfoex: u64,
    pub ThreadListEntry: ListEntry64,
    pub DialogPointer: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cls64 {
    pub pclsNext: u64,
    pub atomClassName: u16,
    pub atomNVClassName: u16,
    pub fnid: u32,
    pub rpdeskParent: u64,
    pub pdce: u64,
    pub CSF_flags: u32,
    pub Padding1: u32,
    pub lpszClientAnsiMenuName: u64,
    pub lpszClientUnicodeMenuName: u64,
    pub spcpdFirst: u64,
    pub pclsBase: u64,
    pub pclsClone: u64,
    pub cWndReferenceCount: u32,
    pub style: u32,
    pub lpfnWndProc: u64,
    pub cbclsExtra: i32,
    pub cbwndExtra: i32,
    pub hModule: u64,
    pub spicn: u64,
    pub spcur: u64,
    pub hbrBackground: u64,
    pub lpszMenuName: u64,
    pub lpszAnsiClassName: u64,
    pub spicnSm: u64,
    /// `Unicode:1 | Global:1 | MenuNameIsString:1 | NotUsed:29`
    pub Bits: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DesktopInfo64 {
    pub pvDesktopBase: u64,
    pub pvDesktopLimit: u64,
    pub spwnd: u64,
    pub fsHooks: u32,
    pub Padding0: u32,
    pub aphkStart: [ListEntry64; NB_HOOKS as usize],
    pub hTaskManWindow: u64,
    pub hProgmanWindow: u64,
    pub hShellWindow: u64,
    pub spwndShell: u64,
    pub spwndBkGnd: u64,
    pub ppiShellProcess: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UserHandleEntry64 {
    pub ptr: u64,
    pub pi: u64,
    pub type_: u8,
    pub flags: u8,
    pub generation: u16,
    pub Padding0: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UserHandleTable64 {
    pub handles: u64,
    pub freelist: u64,
    pub nb_handles: i32,
    pub allocated_handles: i32,
}

/// `HOOK` up to `Ansi`; `CallNextHookEx` walks the chain client-side.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hook64 {
    pub head: ThrDeskHead64,
    pub phkNext: u64,
    pub HookId: i32,
    pub offPfn: u64,
    pub flags: u32,
    pub ihmod: i64,
    pub ptiHooked: u64,
    pub rpdesk: u64,
    pub Chain: ListEntry64,
    pub Proc: u64,
    pub Ansi: u8,
}

/// `CALLPROCDATA` — what a CPD handle (`0xFFFFxxxx` from `GetWindowLongPtr` on a
/// window of the other charset) resolves to. `CallWindowProcA/W` read
/// `pfnClientPrevious` out of it and CALL it, so misreading the 64-bit layout here
/// is an execute fault on a garbage address, not a wrong value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProcData64 {
    /// PROCDESKHEAD: `HEAD` (h, cLockObj + pad), hTaskWow, rpdesk, pSelf.
    pub h: u64,
    pub cLockObj: u32,
    pub Padding0: u32,
    pub hTaskWow: u64,
    pub rpdesk: u64,
    pub pSelf: u64,
    pub spcpdNext: u64,
    pub pfnClientPrevious: u64,
    pub wType: u32,
}

/// `PROPERTY`, a node of a window's property list (shared heap). `GetProp` walks
/// the list client-side, so read natively its Flink/Data land in the wrong
/// place, and `GetPropW` on a WoW64 window found nothing. comctl32's IP address
/// control then dereferenced the NULL it got back.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property64 {
    pub Flink: u64,
    pub Blink: u64,
    pub Data: u64,
    pub Atom: ATOM,
    pub fs: WORD,
}

/// `MENU` (desktop heap). user32's menu code walks it client-side (MENU_FindItem,
/// GetMenuState, GetMenuItemInfo, the default-item search), so read natively every
/// field past `head` lands in the wrong place, and TrackPopupMenu in a WoW64 process
/// never got a usable menu: user32:edit's context-menu tests saw no capture change
/// and no "Select All". `dwArrowsOn:2` is a one-DWORD bitfield.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Menu64 {
    pub h: u64,
    pub cLockObj: u32,
    pub Padding0: u32,
    pub hTaskWow: u64,
    pub rpdesk: u64,
    pub pSelf: u64,
    pub fFlags: u32,
    pub iItem: i32,
    pub cAlloced: u32,
    pub cItems: u32,
    pub cxMenu: u32,
    pub cyMenu: u32,
    pub cxTextAlign: u32,
    pub spwndNotify: u64,
    pub rgItems: u64,
    pub pParentMenus: u64,
    pub dwContextHelpId: u32,
    pub cyMax: u32,
    pub dwMenuData: u64,
    pub hbrBack: u64,
    pub iTop: i32,
    pub iMaxTop: i32,
    pub Bits: u32,
    pub ListEntry: ListEntry64,
    pub hWnd: u64,
    pub TimeToHide: i32,
}

/// `UNICODE_STRING` with a 64-bit `Buffer`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeString64 {
    pub Length: u16,
    pub MaximumLength: u16,
    pub Buffer: u64,
}

/// `ITEM`, one element of `MENU.rgItems` (desktop heap, 64-bit stride).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Item64 {
    pub fType: u32,
    pub fState: u32,
    pub wID: u32,
    pub spSubMenu: u64,
    pub hbmpChecked: u64,
    pub hbmpUnchecked: u64,
    pub Xlpstr: u64,
    pub cch: u32,
    pub dwItemData: u64,
    pub xItem: u32,
    pub yItem: u32,
    pub cxItem: u32,
    pub cyItem: u32,
    pub dxTab: u32,
    pub ulX: u32,
    pub ulWidth: u32,
    pub hbmp: u64,
    pub cxBmp: i32,
    pub cyBmp: i32,
    pub lpstr: UnicodeString64,
}

/// Pointer-slot counts of the client proc tables. Both are arrays of fn pointers,
/// so the division gives the same count on every target.
const N_PFNCLIENT: usize = core::mem::size_of::<PFNCLIENT>() / core::mem::size_of::<usize>();
const N_PFNCLIENTWORKER: usize = core::mem::size_of::<PFNCLIENTWORKER>() / core::mem::size_of::<usize>();
/// ntuser.h `FNID_NUM` / `FNID_NUMSERVERPROC`, as bindgen sized the arrays.
const N_FNID: usize = 31;
const N_FNID_SERVERPROC: usize = 7;
/// `OBI_CTYPES` is an enum's last member, so bindgen emits no constant for it.
const N_OBI: usize = 93;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DpiServerInfo64 {
    pub gclBorder: INT,
    pub hCaptionFont: u64,
    pub hMsgFont: u64,
    pub cxMsgFontChar: INT,
    pub cyMsgFontChar: INT,
    pub wMaxBtnSize: UINT,
}

/// `PERUSERSERVERINFO`, the anonymous tail of `SERVERINFO`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerUserServerInfo64 {
    pub aiSysMet: [INT; SM_CMETRICS as usize],
    pub argbSystemUnmatched: [ULONG; NUM_SYSCOLORS as usize],
    pub argbSystem: [COLORREF; NUM_SYSCOLORS as usize],
    pub ahbrSystem: [u64; NUM_SYSCOLORS as usize],
    pub hbrGray: u64,
    pub ptCursor: POINTL,
    pub ptCursorReal: POINTL,
    pub dwLastRITEventTickCount: DWORD,
    pub nEvents: INT,
    pub dtScroll: UINT,
    pub dtLBSearch: UINT,
    pub dtCaretBlink: UINT,
    pub ucWheelScrollLines: UINT,
    pub ucWheelScrollChars: UINT,
    pub wMaxLeftOverlapChars: INT,
    pub wMaxRightOverlapChars: INT,
    pub cxSysFontChar: INT,
    pub cySysFontChar: INT,
    pub tmSysFont: TEXTMETRICW,
    pub dpiSystem: DpiServerInfo64,
    pub hIconSmWindows: u64,
    pub hIconWindows: u64,
    pub dwKeyCache: DWORD,
    pub dwAsyncKeyCache: DWORD,
    pub cCaptures: ULONG,
    pub oembmi: [OEMBITMAPINFO; N_OBI],
    pub rcScreenReal: RECTL,
    pub BitCount: USHORT,
    pub dmLogPixels: USHORT,
    pub Planes: BYTE,
    pub BitsPixel: BYTE,
    pub PUSIFlags: ULONG,
    pub uCaretWidth: UINT,
    pub UILangID: USHORT,
    pub dwLastSystemRITEventTickCountUpdate: DWORD,
    pub adwDBGTAGFlags: [ULONG; 35],
    pub dwTagCount: DWORD,
    pub dwRIPFlags: DWORD,
}

/// `SERVERINFO` (`gpsi`). It lives in the shared section, so a 32-bit client can
/// address it but not parse it: `cHandleEntries` and the proc tables are
/// pointer-sized, so every field after `dwSRVIFlags` sits at a different offset.
/// Reading it through the native struct gave a WoW64 guest garbage system
/// metrics, colours, brushes and class procs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServerInfo64 {
    pub dwSRVIFlags: DWORD,
    pub cHandleEntries: u64,
    pub mpFnidPfn: [u64; N_FNID],
    pub aStoCidPfn: [u64; N_FNID_SERVERPROC],
    pub mpFnid_serverCBWndProc: [USHORT; N_FNID],
    pub apfnClientA: [u64; N_PFNCLIENT],
    pub apfnClientW: [u64; N_PFNCLIENT],
    pub apfnClientWorker: [u64; N_PFNCLIENTWORKER],
    pub cbHandleTable: ULONG,
    pub atomSysClass: [ATOM; 26],
    pub dwDefaultHeapBase: DWORD,
    pub dwDefaultHeapSize: DWORD,
    pub uiShellMsg: UINT,
    pub MBStrings: [MBSTRING; 11],
    pub atomIconSmProp: ATOM,
    pub atomIconProp: ATOM,
    pub atomContextHelpIdProp: ATOM,
    pub atomFrostedWindowProp: ATOM,
    pub acOemToAnsi: [CHAR; 256],
    pub acAnsiToOem: [CHAR; 256],
    pub dwInstalledEventHooks: DWORD,
    pub perusr: PerUserServerInfo64,
}

// ── the tripwire ─────────────────────────────────────────────────────────────
//
// On a native 64-bit build these shapes must BE the real structs. Any drift in
// ntuser.h therefore breaks the amd64/arm64 build immediately, instead of
// silently corrupting WoW64 clients on arm64. Keep it that way.
#[cfg(not(target_arch = "x86"))]
mod layout_guard {
    use super::*;
    use core::mem::{offset_of, size_of};

    const _: () = assert!(size_of::<ThrDeskHead64>() == size_of::<THRDESKHEAD>());
    const _: () = assert!(size_of::<ListEntry64>() == size_of::<LIST_ENTRY>());

    const _: () = assert!(size_of::<Wnd64>() == size_of::<WND>());
    const _: () = assert!(offset_of!(Wnd64, state) == offset_of!(WND, state));
    const _: () = assert!(offset_of!(Wnd64, style) == offset_of!(WND, style));
    const _: () = assert!(offset_of!(Wnd64, fnid) == offset_of!(WND, fnid));
    const _: () = assert!(offset_of!(Wnd64, spwndParent) == offset_of!(WND, spwndParent));
    const _: () = assert!(offset_of!(Wnd64, rcWindow) == offset_of!(WND, rcWindow));
    const _: () = assert!(offset_of!(Wnd64, rcClient) == offset_of!(WND, rcClient));
    const _: () = assert!(offset_of!(Wnd64, lpfnWndProc) == offset_of!(WND, lpfnWndProc));
    const _: () = assert!(offset_of!(Wnd64, pcls) == offset_of!(WND, pcls));
    const _: () = assert!(offset_of!(Wnd64, strName) == offset_of!(WND, strName));
    const _: () = assert!(offset_of!(Wnd64, cbwndExtra) == offset_of!(WND, cbwndExtra));
    const _: () = assert!(offset_of!(Wnd64, ExStyle2) == offset_of!(WND, ExStyle2));
    const _: () = assert!(offset_of!(Wnd64, InternalPos) == offset_of!(WND, InternalPos));
    const _: () = assert!(offset_of!(Wnd64, pSBInfoex) == offset_of!(WND, pSBInfoex));
    const _: () = assert!(offset_of!(Wnd64, DialogPointer) == offset_of!(WND, DialogPointer));

    const _: () = assert!(size_of::<Cls64>() == size_of::<CLS>());
    const _: () = assert!(offset_of!(Cls64, fnid) == offset_of!(CLS, fnid));
    const _: () = assert!(offset_of!(Cls64, CSF_flags) == offset_of!(CLS, CSF_flags));
    const _: () = assert!(offset_of!(Cls64, style) == offset_of!(CLS, style));
    const _: () = assert!(offset_of!(Cls64, lpfnWndProc) == offset_of!(CLS, lpfnWndProc));
    const _: () = assert!(offset_of!(Cls64, cbclsExtra) == offset_of!(CLS, cbclsExtra));
    const _: () = assert!(offset_of!(Cls64, hModule) == offset_of!(CLS, hModule));
    const _: () = assert!(offset_of!(Cls64, spicnSm) == offset_of!(CLS, spicnSm));

    const _: () = assert!(offset_of!(DesktopInfo64, pvDesktopLimit) == offset_of!(DESKTOPINFO, pvDesktopLimit));
    const _: () = assert!(offset_of!(DesktopInfo64, spwnd) == offset_of!(DESKTOPINFO, spwnd));
    const _: () = assert!(offset_of!(DesktopInfo64, fsHooks) == offset_of!(DESKTOPINFO, fsHooks));
    const _: () = assert!(offset_of!(DesktopInfo64, hShellWindow) == offset_of!(DESKTOPINFO, hShellWindow));

    const _: () = assert!(offset_of!(Hook64, phkNext) == offset_of!(HOOK, phkNext));
    const _: () = assert!(offset_of!(Hook64, HookId) == offset_of!(HOOK, HookId));
    const _: () = assert!(offset_of!(Hook64, Ansi) == offset_of!(HOOK, Ansi));

    const _: () = assert!(size_of::<CallProcData64>() == size_of::<CALLPROCDATA>());
    const _: () = assert!(offset_of!(CallProcData64, spcpdNext) == offset_of!(CALLPROCDATA, spcpdNext));
    const _: () =
        assert!(offset_of!(CallProcData64, pfnClientPrevious) == offset_of!(CALLPROCDATA, pfnClientPrevious));
    const _: () = assert!(offset_of!(CallProcData64, wType) == offset_of!(CALLPROCDATA, wType));

    const _: () = assert!(size_of::<Menu64>() == size_of::<MENU>());
    const _: () = assert!(offset_of!(Menu64, fFlags) == offset_of!(MENU, fFlags));
    const _: () = assert!(offset_of!(Menu64, cItems) == offset_of!(MENU, cItems));
    const _: () = assert!(offset_of!(Menu64, spwndNotify) == offset_of!(MENU, spwndNotify));
    const _: () = assert!(offset_of!(Menu64, rgItems) == offset_of!(MENU, rgItems));
    const _: () = assert!(offset_of!(Menu64, dwContextHelpId) == offset_of!(MENU, dwContextHelpId));
    const _: () = assert!(offset_of!(Menu64, dwMenuData) == offset_of!(MENU, dwMenuData));
    const _: () = assert!(offset_of!(Menu64, iMaxTop) == offset_of!(MENU, iMaxTop));
    const _: () = assert!(offset_of!(Menu64, ListEntry) == offset_of!(MENU, ListEntry));
    const _: () = assert!(offset_of!(Menu64, hWnd) == offset_of!(MENU, hWnd));
    const _: () = assert!(offset_of!(Menu64, TimeToHide) == offset_of!(MENU, TimeToHide));

    const _: () = assert!(size_of::<UnicodeString64>() == size_of::<UNICODE_STRING>());
    const _: () = assert!(size_of::<Item64>() == size_of::<ITEM>());
    const _: () = assert!(offset_of!(Item64, spSubMenu) == offset_of!(ITEM, spSubMenu));
    const _: () = assert!(offset_of!(Item64, Xlpstr) == offset_of!(ITEM, Xlpstr));
    const _: () = assert!(offset_of!(Item64, dwItemData) == offset_of!(ITEM, dwItemData));
    const _: () = assert!(offset_of!(Item64, xItem) == offset_of!(ITEM, xItem));
    const _: () = assert!(offset_of!(Item64, hbmp) == offset_of!(ITEM, hbmp));
    const _: () = assert!(offset_of!(Item64, cyBmp) == offset_of!(ITEM, cyBmp));
    const _: () = assert!(offset_of!(Item64, lpstr) == offset_of!(ITEM, lpstr));

    const _: () = assert!(size_of::<Property64>() == size_of::<PROPERTY>());
    const _: () = assert!(offset_of!(PROPERTY, PropListEntry) == 0);
    const _: () = assert!(offset_of!(Property64, Data) == offset_of!(PROPERTY, Data));
    const _: () = assert!(offset_of!(Property64, Atom) == offset_of!(PROPERTY, Atom));
    const _: () = assert!(offset_of!(Property64, fs) == offset_of!(PROPERTY, fs));

    const _: () = assert!(size_of::<ServerInfo64>() == size_of::<SERVERINFO>());
    const _: () = assert!(offset_of!(ServerInfo64, aStoCidPfn) == offset_of!(SERVERINFO, aStoCidPfn));
    const _: () = assert!(offset_of!(ServerInfo64, apfnClientA) == offset_of!(SERVERINFO, apfnClientA));
    const _: () = assert!(offset_of!(ServerInfo64, apfnClientW) == offset_of!(SERVERINFO, apfnClientW));
    const _: () = assert!(offset_of!(ServerInfo64, atomIconSmProp) == offset_of!(SERVERINFO, atomIconSmProp));
    const _: () = assert!(offset_of!(ServerInfo64, atomIconProp) == offset_of!(SERVERINFO, atomIconProp));
    const _: () =
        assert!(offset_of!(ServerInfo64, dwInstalledEventHooks) == offset_of!(SERVERINFO, dwInstalledEventHooks));
    // The anonymous PERUSERSERVERINFO is flattened by bindgen into the tail padding.
    const _: () = assert!(offset_of!(ServerInfo64, perusr) == offset_of!(SERVERINFO, __bindgen_padding_0));
    const _: () = assert!(size_of::<PerUserServerInfo64>() == size_of::<_PERUSERSERVERINFO>());
    const _: () = assert!(offset_of!(PerUserServerInfo64, argbSystem) == offset_of!(_PERUSERSERVERINFO, argbSystem));
    const _: () = assert!(offset_of!(PerUserServerInfo64, ahbrSystem) == offset_of!(_PERUSERSERVERINFO, ahbrSystem));
    const _: () = assert!(offset_of!(PerUserServerInfo64, hbrGray) == offset_of!(_PERUSERSERVERINFO, hbrGray));
    const _: () = assert!(
        offset_of!(PerUserServerInfo64, dwLastRITEventTickCount)
            == offset_of!(_PERUSERSERVERINFO, dwLastRITEventTickCount)
    );
    const _: () =
        assert!(offset_of!(PerUserServerInfo64, hIconSmWindows) == offset_of!(_PERUSERSERVERINFO, hIconSmWindows));
    const _: () =
        assert!(offset_of!(PerUserServerInfo64, hIconWindows) == offset_of!(_PERUSERSERVERINFO, hIconWindows));
    const _: () = assert!(offset_of!(PerUserServerInfo64, PUSIFlags) == offset_of!(_PERUSERSERVERINFO, PUSIFlags));

    const _: () = assert!(size_of::<UserHandleEntry64>() == size_of::<USER_HANDLE_ENTRY>());
    const _: () = assert!(size_of::<UserHandleTable64>() == size_of::<USER_HANDLE_TABLE>());
    const _: () = assert!(offset_of!(UserHandleTable64, nb_handles) == offset_of!(USER_HANDLE_TABLE, nb_handles));
}

// ── detection ────────────────────────────────────────────────────────────────

/// `true` iff this 32-bit user32 is running as a WoW64 guest on a 64-bit kernel.
/// Compile-time `false` on the native 64-bit builds, so every branch on it folds
/// away there.
#[cfg(target_arch = "x86")]
pub static mut g_UserWow64: bool = false;

#[cfg(target_arch = "x86")]
#[inline]
pub unsafe fn IsWow64() -> bool {
    g_UserWow64
}

#[cfg(not(target_arch = "x86"))]
#[inline]
pub unsafe fn IsWow64() -> bool {
    false
}

#[cfg(target_arch = "x86")]
extern "system" {
    fn NtQueryInformationProcess(
        ProcessHandle: HANDLE,
        ProcessInformationClass: u32,
        ProcessInformation: PVOID,
        ProcessInformationLength: ULONG,
        ReturnLength: PULONG,
    ) -> NTSTATUS;
}

/// Detect WoW64 once, at user32 connect time (mirrors gdi32's `GdiProcessSetup`).
#[cfg(target_arch = "x86")]
pub unsafe fn UserWow64Init() {
    const ProcessWow64Information: u32 = 26;
    let mut Wow64Info: ULONG_PTR = 0;

    let Status = NtQueryInformationProcess(
        -1isize as HANDLE,
        ProcessWow64Information,
        core::ptr::addr_of_mut!(Wow64Info) as PVOID,
        core::mem::size_of::<ULONG_PTR>() as ULONG,
        core::ptr::null_mut(),
    );

    if NT_SUCCESS(Status) && Wow64Info != 0 {
        g_UserWow64 = true;
    }

    DbgPrint(
        b"[user32] UserWow64Init: st=%lx info=%p -> g_UserWow64=%d gHandleTable=%p\n\0".as_ptr() as *const i8,
        Status,
        Wow64Info,
        g_UserWow64 as u32,
        gHandleTable,
    );
}

#[cfg(not(target_arch = "x86"))]
#[inline]
pub unsafe fn UserWow64Init() {}

// ── snapshot cache ───────────────────────────────────────────────────────────

#[cfg(target_arch = "x86")]
mod snap {
    use super::*;

    pub(super) union SnapObj {
        pub wnd: WND,
        pub cls: CLS,
        pub cpd: CALLPROCDATA,
        pub prop: PROPERTY,
        pub menu: MENU,
    }

    pub(super) struct Snap {
        pub next: *mut Snap,
        pub key: PVOID,
        pub type_: UINT,
        /// SNAP_MENU only: the native copy of the menu's item array, and how many
        /// ITEMs it has room for. `obj.menu.rgItems` points at it.
        pub items: *mut ITEM,
        pub items_cap: UINT,
        pub obj: SnapObj,
    }

    pub(super) static mut SNAP_LIST: *mut Snap = core::ptr::null_mut();

    /// Find (or create) the snapshot for a given kernel object. Returns null only
    /// on allocation failure.
    ///
    /// Single-threaded discipline: every caller runs on a GUI thread inside a
    /// user32 entry point, and the list is only ever *appended* to (entries are
    /// never freed or relinked), so a concurrent reader can never observe a
    /// torn/dangling `next`. A duplicate entry from a simultaneous first-touch of
    /// the same object on two threads is harmless — both are valid snapshots of
    /// the same object; the loser is simply never revisited.
    pub(super) unsafe fn find_or_add(key: PVOID, type_: UINT) -> *mut Snap {
        let mut s = SNAP_LIST;
        while !s.is_null() {
            if (*s).key == key && (*s).type_ == type_ {
                return s;
            }
            s = (*s).next;
        }

        let s = RtlAllocateHeap(RtlGetProcessHeap(), 8 /* HEAP_ZERO_MEMORY */, core::mem::size_of::<Snap>() as SIZE_T)
            as *mut Snap;
        if s.is_null() {
            return core::ptr::null_mut();
        }

        (*s).key = key;
        (*s).type_ = type_;
        (*s).next = SNAP_LIST;
        SNAP_LIST = s;
        s
    }
}

// ── normalizers ──────────────────────────────────────────────────────────────

/// Normalize the 64-bit `WND` at client address `p64` into a cached native `WND`.
#[cfg(target_arch = "x86")]
pub unsafe fn normalize_wnd(p64: PVOID) -> PWND {
    if p64.is_null() {
        return core::ptr::null_mut();
    }

    let s = snap::find_or_add(p64, SNAP_WND);
    if s.is_null() {
        return core::ptr::null_mut();
    }

    let src = &*(p64 as *const Wnd64);
    let d = core::ptr::addr_of_mut!((*s).obj.wnd);

    // `head` is a bindgen-flattened THRDESKHEAD: HEAD/THROBJHEAD collapse into
    // padding, so h/cLockObj/pti are reached by casting (same as windows/window.rs).
    (*(d as *mut _HEAD)).h = src.head.h as usize as HANDLE;
    (*(d as *mut _HEAD)).cLockObj = src.head.cLockObj;
    (*(d as *mut _THROBJHEAD)).pti = src.head.pti as usize as *mut _THREADINFO;
    (*d).head.rpdesk = src.head.rpdesk as usize as *mut _DESKTOP;
    (*d).head.pSelf = src.head.pSelf as usize as PVOID;

    (*d).state = src.state;
    (*d).state2 = src.state2;
    (*d).ExStyle = src.ExStyle;
    (*d).style = src.style;
    (*d).hModule = src.hModule as usize as HINSTANCE;
    (*d).fnid = src.fnid;

    (*d).spwndNext = src.spwndNext as usize as PWND;
    (*d).spwndPrev = src.spwndPrev as usize as PWND;
    (*d).spwndParent = src.spwndParent as usize as PWND;
    (*d).spwndChild = src.spwndChild as usize as PWND;
    (*d).spwndOwner = src.spwndOwner as usize as PWND;

    (*d).rcWindow = src.rcWindow;
    (*d).rcClient = src.rcClient;

    (*d).lpfnWndProc = psi::map_client_proc(src.lpfnWndProc);
    (*d).pcls = src.pcls as usize as PCLS;
    (*d).hrgnUpdate = src.hrgnUpdate as usize as HRGN;

    (*d).PropListHead.Flink = src.PropListHead.Flink as usize as _;
    (*d).PropListHead.Blink = src.PropListHead.Blink as usize as _;
    (*d).PropListItems = src.PropListItems;

    (*d).pSBInfo = src.pSBInfo as usize as _;
    (*d).SystemMenu = src.SystemMenu as usize as HMENU;
    (*d).IDMenu = src.IDMenu as usize as UINT_PTR;
    (*d).hrgnClip = src.hrgnClip as usize as HRGN;
    (*d).hrgnNewFrame = src.hrgnNewFrame as usize as HRGN;

    (*d).strName.Length = src.strName.Length;
    (*d).strName.set_MaximumLength(src.strName.MaxLenAndAnsi & 0x7FFF_FFFF);
    (*d).strName.set_bAnsi(src.strName.MaxLenAndAnsi >> 31);
    (*d).strName.Buffer = src.strName.Buffer as usize as PWSTR;

    (*d).cbwndExtra = src.cbwndExtra;
    (*d).spwndLastActive = src.spwndLastActive as usize as PWND;
    (*d).hImc = src.hImc as usize as HIMC;
    (*d).dwUserData = src.dwUserData as usize as LONG_PTR;
    (*d).pActCtx = src.pActCtx as usize as PVOID;
    (*d).spwndClipboardListener = src.spwndClipboardListener as usize as PWND;
    (*d).ExStyle2 = src.ExStyle2;

    (*d).InternalPos.NormalRect = src.InternalPos.NormalRect;
    (*d).InternalPos.IconPos = src.InternalPos.IconPos;
    (*d).InternalPos.MaxPos = src.InternalPos.MaxPos;
    (*d).InternalPos.flags = src.InternalPos.flags;

    (*d).set_Unicode(src.Bits & 1);
    (*d).set_InternalPosInitialized((src.Bits >> 1) & 1);
    (*d).set_HideFocus((src.Bits >> 2) & 1);
    (*d).set_HideAccel((src.Bits >> 3) & 1);

    (*d).pSBInfoex = src.pSBInfoex as usize as _;
    (*d).DialogPointer = src.DialogPointer as usize as PVOID;

    d
}

/// Normalize the 64-bit `CALLPROCDATA` at client address `p64` into a cached
/// native one. Only the head's handle and the three payload fields are read by
/// user32 (`ValidateCallProc`, `CallWindowProcA/W`, `IntGetWndProc`).
#[cfg(target_arch = "x86")]
pub unsafe fn normalize_cpd(p64: PVOID) -> PCALLPROCDATA {
    if p64.is_null() {
        return core::ptr::null_mut();
    }

    let s = snap::find_or_add(p64, SNAP_CPD);
    if s.is_null() {
        return core::ptr::null_mut();
    }

    let src = &*(p64 as *const CallProcData64);
    let d = core::ptr::addr_of_mut!((*s).obj.cpd);

    (*(d as *mut _HEAD)).h = src.h as usize as HANDLE;
    (*(d as *mut _HEAD)).cLockObj = src.cLockObj;
    (*d).head.hTaskWow = src.hTaskWow as usize as DWORD_PTR;
    (*d).head.rpdesk = src.rpdesk as usize as *mut _DESKTOP;
    (*d).head.pSelf = src.pSelf as usize as PVOID;
    (*d).spcpdNext = src.spcpdNext as usize as PCALLPROCDATA;
    (*d).pfnClientPrevious = psi::map_client_proc(src.pfnClientPrevious);
    (*d).wType = src.wType;

    d
}

/// Normalize the 64-bit `CLS` at client address `p64` into a cached native `CLS`.
#[cfg(target_arch = "x86")]
pub unsafe fn normalize_cls(p64: PVOID) -> PCLS {
    if p64.is_null() {
        return core::ptr::null_mut();
    }

    let s = snap::find_or_add(p64, SNAP_CLS);
    if s.is_null() {
        return core::ptr::null_mut();
    }

    let src = &*(p64 as *const Cls64);
    let d = core::ptr::addr_of_mut!((*s).obj.cls);

    (*d).pclsNext = src.pclsNext as usize as PCLS;
    (*d).atomClassName = src.atomClassName;
    (*d).atomNVClassName = src.atomNVClassName;
    (*d).fnid = src.fnid;
    (*d).rpdeskParent = src.rpdeskParent as usize as _;
    (*d).pdce = src.pdce as usize as PVOID;
    (*d).CSF_flags = src.CSF_flags;
    (*d).lpszClientAnsiMenuName = src.lpszClientAnsiMenuName as usize as PSTR;
    (*d).lpszClientUnicodeMenuName = src.lpszClientUnicodeMenuName as usize as PWSTR;
    (*d).spcpdFirst = src.spcpdFirst as usize as _;
    (*d).pclsBase = src.pclsBase as usize as PCLS;
    (*d).pclsClone = src.pclsClone as usize as PCLS;
    (*d).cWndReferenceCount = src.cWndReferenceCount;
    (*d).style = src.style;
    (*d).lpfnWndProc = psi::map_client_proc(src.lpfnWndProc);
    (*d).cbclsExtra = src.cbclsExtra;
    (*d).cbwndExtra = src.cbwndExtra;
    (*d).hModule = src.hModule as usize as HINSTANCE;
    (*d).spicn = src.spicn as usize as _;
    (*d).spcur = src.spcur as usize as _;
    (*d).hbrBackground = src.hbrBackground as usize as HBRUSH;
    (*d).lpszMenuName = src.lpszMenuName as usize as PWSTR;
    (*d).lpszAnsiClassName = src.lpszAnsiClassName as usize as PSTR;
    (*d).spicnSm = src.spicnSm as usize as _;

    (*d).set_Unicode(src.Bits & 1);
    (*d).set_Global((src.Bits >> 1) & 1);
    (*d).set_MenuNameIsString((src.Bits >> 2) & 1);

    d
}

/// Normalize the 64-bit `MENU` at client address `p64` (and its item array) into a
/// cached native `MENU`. Unlike every other normalized object, the copy's `rgItems`
/// is a CLIENT address (the native item snapshot), not a desktop-heap one, so read it
/// through `menu_items`, never `DesktopPtrToUser`. Each `ITEM.spSubMenu` stays a
/// desktop-heap address; resolve it with `desktop_menu_to_user`. Text pointers
/// (`Xlpstr`, `lpstr.Buffer`) stay desktop-heap too: WCHARs are the same width on both
/// sides, so `DesktopPtrToUser` of them reads the real string.
///
/// Re-read on every lookup, like the other snapshots, so it is as fresh as the call
/// that fetched it. user32 never writes through a PMENU or PITEM (changes go through
/// NtUser calls), so nothing is lost by reading a copy.
#[cfg(target_arch = "x86")]
pub unsafe fn normalize_menu(p64: PVOID) -> PMENU {
    if p64.is_null() {
        return core::ptr::null_mut();
    }

    let s = snap::find_or_add(p64, SNAP_MENU);
    if s.is_null() {
        return core::ptr::null_mut();
    }

    let src = &*(p64 as *const Menu64);
    let d = core::ptr::addr_of_mut!((*s).obj.menu);

    (*(d as *mut _HEAD)).h = src.h as usize as HANDLE;
    (*(d as *mut _HEAD)).cLockObj = src.cLockObj;
    (*d).head.hTaskWow = src.hTaskWow as usize as DWORD_PTR;
    (*d).head.rpdesk = src.rpdesk as usize as *mut _DESKTOP;
    (*d).head.pSelf = src.pSelf as usize as PVOID;

    (*d).fFlags = src.fFlags;
    (*d).iItem = src.iItem;
    (*d).cAlloced = src.cAlloced;
    (*d).cxMenu = src.cxMenu;
    (*d).cyMenu = src.cyMenu;
    (*d).cxTextAlign = src.cxTextAlign;
    (*d).spwndNotify = src.spwndNotify as usize as *mut _WND;
    (*d).pParentMenus = src.pParentMenus as usize as _;
    (*d).dwContextHelpId = src.dwContextHelpId;
    (*d).cyMax = src.cyMax;
    (*d).dwMenuData = src.dwMenuData as usize as DWORD_PTR;
    (*d).hbrBack = src.hbrBack as usize as HBRUSH;
    (*d).iTop = src.iTop;
    (*d).iMaxTop = src.iMaxTop;
    (*d).set_dwArrowsOn(src.Bits & 3);
    (*d).ListEntry.Flink = src.ListEntry.Flink as usize as PLIST_ENTRY;
    (*d).ListEntry.Blink = src.ListEntry.Blink as usize as PLIST_ENTRY;
    (*d).hWnd = src.hWnd as usize as HWND;
    (*d).TimeToHide = src.TimeToHide;

    // The item array. A menu with items but no array (or one we cannot map) reads as
    // empty rather than as whatever the native layout would have found.
    let items64 = if src.rgItems != 0 {
        desktop_ptr_to_user(src.rgItems as usize as PVOID) as *const Item64
    } else {
        core::ptr::null()
    };
    let n = if items64.is_null() { 0 } else { src.cItems };
    if n > (*s).items_cap {
        let bytes = n as usize * core::mem::size_of::<ITEM>();
        // Grow by replacement; the old contents are rewritten below anyway.
        let p = RtlAllocateHeap(RtlGetProcessHeap(), 8 /* HEAP_ZERO_MEMORY */, bytes as SIZE_T) as *mut ITEM;
        if p.is_null() {
            (*d).cItems = 0;
            (*d).rgItems = core::ptr::null_mut();
            return d;
        }
        if !(*s).items.is_null() {
            crate::internal::RtlFreeHeap(RtlGetProcessHeap() as HANDLE, 0, (*s).items as PVOID);
        }
        (*s).items = p;
        (*s).items_cap = n;
    }
    let mut i = 0;
    while i < n {
        let si = &*items64.add(i as usize);
        let di = (*s).items.add(i as usize);
        (*di).fType = si.fType;
        (*di).fState = si.fState;
        (*di).wID = si.wID;
        (*di).spSubMenu = si.spSubMenu as usize as PMENU;
        (*di).hbmpChecked = si.hbmpChecked as usize as HANDLE;
        (*di).hbmpUnchecked = si.hbmpUnchecked as usize as HANDLE;
        (*di).Xlpstr = si.Xlpstr as usize as *mut USHORT;
        (*di).cch = si.cch;
        (*di).dwItemData = si.dwItemData as usize as DWORD_PTR;
        (*di).xItem = si.xItem;
        (*di).yItem = si.yItem;
        (*di).cxItem = si.cxItem;
        (*di).cyItem = si.cyItem;
        (*di).dxTab = si.dxTab;
        (*di).ulX = si.ulX;
        (*di).ulWidth = si.ulWidth;
        (*di).hbmp = si.hbmp as usize as HBITMAP;
        (*di).cxBmp = si.cxBmp;
        (*di).cyBmp = si.cyBmp;
        (*di).lpstr.Length = si.lpstr.Length;
        (*di).lpstr.MaximumLength = si.lpstr.MaximumLength;
        (*di).lpstr.Buffer = si.lpstr.Buffer as usize as PWSTR;
        i += 1;
    }
    (*d).cItems = n;
    (*d).rgItems = if n != 0 { (*s).items } else { core::ptr::null_mut() };
    d
}

// ── the public API used by the translated user32 files ───────────────────────

/// Typed `DesktopPtrToUser` for a `MENU` (a handle-table entry or `ITEM.spSubMenu`).
#[inline]
pub unsafe fn desktop_menu_to_user(kernel_menu: PVOID) -> PMENU {
    if kernel_menu.is_null() {
        return core::ptr::null_mut();
    }
    let p = desktop_ptr_to_user(kernel_menu);
    #[cfg(target_arch = "x86")]
    if IsWow64() {
        return normalize_menu(p);
    }
    p as PMENU
}

/// A menu's item array, client-side. `menu` must come from `desktop_menu_to_user`
/// (or ValidateHandle with TYPE_MENU): natively `rgItems` is a desktop-heap address
/// to map, under WoW64 it is already the native snapshot.
#[inline]
pub unsafe fn menu_items(menu: PMENU) -> PITEM {
    if (*menu).rgItems.is_null() {
        return core::ptr::null_mut();
    }
    #[cfg(target_arch = "x86")]
    if IsWow64() {
        return (*menu).rgItems;
    }
    desktop_ptr_to_user((*menu).rgItems as PVOID) as PITEM
}

/// Base of a window's extra bytes — the `cbwndExtra` region, where
/// `Get/SetWindowLongPtr(hwnd, >= 0)` reads and writes.
///
/// Native: the extra bytes sit immediately after the `WND` in the desktop heap,
/// so `pWnd + sizeof(WND)` is the base.
///
/// WoW64: `pWnd` is NOT the window. It is a *normalized 32-bit copy* of the real
/// 64-bit `WND` (see `normalize_wnd`), living inside a heap-allocated `Snap` —
/// and nothing follows it. The window's real extra bytes follow the *64-bit* WND
/// out in the desktop heap. Indexing off the copy reads whatever the heap put
/// after the Snap: that is how user32's EDIT control read a garbage `EDITSTATE*`
/// and faulted at address 0x2A (M11). Recover the object we snapped and index
/// off that instead. `size_of::<Wnd64>()` is the true 64-bit WND size — the
/// `layout_guard` above proves it against the real `WND` on 64-bit builds.
#[cfg(target_arch = "x86")]
pub unsafe fn wnd_extra_base(pWnd: PWND) -> *mut u8 {
    if IsWow64() {
        let s = (pWnd as *mut u8).sub(core::mem::offset_of!(snap::Snap, obj)) as *mut snap::Snap;
        // Prove it really is a Snap before trusting the container_of.
        if core::ptr::addr_of_mut!((*s).obj.wnd) as PWND == pWnd {
            return ((*s).key as *mut u8).add(core::mem::size_of::<Wnd64>());
        }
        // Not a snapshot — we would be reading a wild address. Say so, loudly.
        wow64_unsupported("window extra bytes on a non-snapshot WND");
        return core::ptr::null_mut();
    }
    (pWnd as *mut u8).add(core::mem::size_of::<WND>())
}

#[cfg(not(target_arch = "x86"))]
#[inline]
pub unsafe fn wnd_extra_base(pWnd: PWND) -> *mut u8 {
    (pWnd as *mut u8).add(core::mem::size_of::<WND>())
}

/// The class extra bytes (`cbClsExtra`), addressed the same way and broken the
/// same way as the window ones above.
///
/// Native: they sit immediately after the `CLS` in the desktop heap.
///
/// WoW64: `pCls` is a normalized 32-bit COPY of the 64-bit `CLS` inside a
/// heap-allocated `Snap`, and nothing follows it -- so `pCls + 1` indexes into
/// whatever the process heap put after the Snap. Wine's user32:class subtest
/// caught this: `SetClassLongW(i*4, i+1)` then `GetClassLongW(i*4)` disagreed
/// on all eight class words, because the SET went through a syscall to the
/// real object and the GET read a copy that does not contain them. The window
/// half of this was found by the EDIT control faulting at 0x2A (M11); the
/// class half sat behind it until an oracle looked.
#[cfg(target_arch = "x86")]
pub unsafe fn cls_extra_base(pCls: PCLS) -> *mut u8 {
    if IsWow64() {
        let s = (pCls as *mut u8).sub(core::mem::offset_of!(snap::Snap, obj)) as *mut snap::Snap;
        // Prove it really is a Snap before trusting the container_of.
        if core::ptr::addr_of_mut!((*s).obj.cls) as PCLS == pCls {
            return ((*s).key as *mut u8).add(core::mem::size_of::<Cls64>());
        }
        wow64_unsupported("class extra bytes on a non-snapshot CLS");
        return core::ptr::null_mut();
    }
    (pCls as *mut u8).add(core::mem::size_of::<CLS>())
}

#[cfg(not(target_arch = "x86"))]
#[inline]
pub unsafe fn cls_extra_base(pCls: PCLS) -> *mut u8 {
    (pCls as *mut u8).add(core::mem::size_of::<CLS>())
}

/// `DesktopPtrToUser` — the one true copy. Every per-file duplicate in the
/// translated user32 sources delegates here, so the WoW64 handling lives in one
/// place. `Ptr` is a kernel desktop-heap address as stored in the shared
/// structures; the result is the client-side address of the same object.
pub unsafe fn desktop_ptr_to_user(ptr: PVOID) -> PVOID {
    GetW32ThreadInfo();
    let pci: PCLIENTINFO = crate::wow64::get_client_info();
    let pdi = (*pci).pDeskInfo;

    if pdi.is_null() {
        return NtUserxGetDesktopMapping(ptr);
    }

    let (base, limit) = if IsWow64() {
        let d = &*(pdi as *const DesktopInfo64);
        (d.pvDesktopBase as usize, d.pvDesktopLimit as usize)
    } else {
        ((*pdi).pvDesktopBase as usize, (*pdi).pvDesktopLimit as usize)
    };

    if (ptr as usize) >= base && (ptr as usize) < limit {
        ((ptr as usize).wrapping_sub((*pci).ulClientDelta as usize)) as PVOID
    } else {
        // Slow path: object lives on another desktop — ask win32k.
        NtUserxGetDesktopMapping(ptr)
    }
}

/// Typed `DesktopPtrToUser` for a `WND`. Use this — NOT a raw
/// `desktop_ptr_to_user` + cast — anywhere the result is dereferenced.
#[inline]
pub unsafe fn desktop_wnd_to_user(kernel_wnd: PVOID) -> PWND {
    if kernel_wnd.is_null() {
        return core::ptr::null_mut();
    }
    let p = desktop_ptr_to_user(kernel_wnd);
    #[cfg(target_arch = "x86")]
    if IsWow64() {
        return normalize_wnd(p);
    }
    p as PWND
}

/// Typed `DesktopPtrToUser` for a `CLS`.
#[inline]
pub unsafe fn desktop_cls_to_user(kernel_cls: PVOID) -> PCLS {
    if kernel_cls.is_null() {
        return core::ptr::null_mut();
    }
    let p = desktop_ptr_to_user(kernel_cls);
    #[cfg(target_arch = "x86")]
    if IsWow64() {
        return normalize_cls(p);
    }
    p as PCLS
}

/// `IntGetProp`'s list walk, over the 64-bit nodes. `pWnd` is the normalized
/// WND, whose `PropListHead.Flink` and `PropListItems` are already native.
/// Returns a snapshot `PROPERTY` (stable per node) or null.
#[cfg(target_arch = "x86")]
pub unsafe fn find_prop(pWnd: PWND, Atom: ATOM, SystemFlag: u16) -> PPROPERTY {
    let mut node = SharedPtrToUser((*pWnd).PropListHead.Flink as PVOID) as *const Property64;
    let mut i = 0;
    while i < (*pWnd).PropListItems && !node.is_null() {
        if (*node).Atom == Atom && ((*node).fs & PROPERTY_FLAG_SYSTEM as u16) == SystemFlag {
            let s = snap::find_or_add(node as PVOID, SNAP_PROP);
            if s.is_null() {
                return core::ptr::null_mut();
            }
            let d = core::ptr::addr_of_mut!((*s).obj.prop);
            (*d).PropListEntry.Flink = (*node).Flink as usize as PLIST_ENTRY;
            (*d).PropListEntry.Blink = (*node).Blink as usize as PLIST_ENTRY;
            (*d).Data = (*node).Data as usize as HANDLE;
            (*d).Atom = (*node).Atom;
            (*d).fs = (*node).fs;
            return d;
        }
        node = SharedPtrToUser((*node).Flink as usize as PVOID) as *const Property64;
        i += 1;
    }
    core::ptr::null_mut()
}

/// Typed `DesktopPtrToUser` for a `CALLPROCDATA`.
#[inline]
pub unsafe fn desktop_cpd_to_user(kernel_cpd: PVOID) -> PCALLPROCDATA {
    if kernel_cpd.is_null() {
        return core::ptr::null_mut();
    }
    let p = desktop_ptr_to_user(kernel_cpd);
    #[cfg(target_arch = "x86")]
    if IsWow64() {
        return normalize_cpd(p);
    }
    p as PCALLPROCDATA
}

/// Read entry `index` of the shared USER handle table, normalized into `out`
/// (a caller-owned buffer — see GetUser32Handle). Returns `false` if the index is
/// out of range.
pub unsafe fn read_handle_entry(index: i32, out: *mut USER_HANDLE_ENTRY) -> bool {
    if IsWow64() {
        let table = gHandleTable as *const UserHandleTable64;
        if table.is_null() || index < 0 || index >= (*table).nb_handles {
            return false;
        }
        let entries = SharedPtrToUser((*table).handles as usize as PVOID) as *const UserHandleEntry64;
        if entries.is_null() {
            return false;
        }
        let e = &*entries.offset(index as isize);
        (*out).ptr = e.ptr as usize as PVOID;
        (*out).__bindgen_anon_1.pi = e.pi as usize as PVOID;
        (*out).type_ = e.type_;
        (*out).flags = e.flags;
        (*out).generation = e.generation;
        return true;
    }

    if gHandleTable.is_null() || index < 0 || index >= (*gHandleTable).nb_handles {
        return false;
    }
    *out = *crate::misc::dllmain::gHandleEntries.offset(index as isize);
    true
}

/// `DESKTOPINFO::spwnd`, WoW64-aware.
#[inline]
pub unsafe fn desktop_info_spwnd(pdi: PDESKTOPINFO) -> PWND {
    if pdi.is_null() {
        return core::ptr::null_mut();
    }
    if IsWow64() {
        return (*(pdi as *const DesktopInfo64)).spwnd as usize as PWND;
    }
    (*pdi).spwnd
}

/// The fields of a `HOOK` that `CallNextHookEx` reads.
pub struct HookView {
    /// Kernel address of the next hook in the chain.
    pub phkNext: PVOID,
    pub HookId: i32,
    pub Ansi: BOOL,
}

/// Reads the hook at kernel address `kernel_hook`, WoW64-aware. `None` when it is null or
/// not mapped here.
pub unsafe fn read_hook(kernel_hook: PVOID) -> Option<HookView> {
    if kernel_hook.is_null() {
        return None;
    }
    let p = desktop_ptr_to_user(kernel_hook);
    if p.is_null() {
        return None;
    }
    if IsWow64() {
        let h = &*(p as *const Hook64);
        return Some(HookView { phkNext: h.phkNext as usize as PVOID, HookId: h.HookId, Ansi: h.Ansi as BOOL });
    }
    let h = p as *const HOOK;
    Some(HookView { phkNext: (*h).phkNext as PVOID, HookId: (*h).HookId, Ansi: (*h).Ansi as BOOL })
}

/// `DESKTOPINFO::fsHooks`, WoW64-aware.
#[inline]
pub unsafe fn desktop_info_fshooks(pdi: PDESKTOPINFO) -> DWORD {
    if pdi.is_null() {
        return 0;
    }
    if IsWow64() {
        return (*(pdi as *const DesktopInfo64)).fsHooks;
    }
    (*pdi).fsHooks
}

/// `DESKTOPINFO::hShellWindow`, WoW64-aware.
#[inline]
pub unsafe fn desktop_info_shell_window(pdi: PDESKTOPINFO) -> HWND {
    if pdi.is_null() {
        return core::ptr::null_mut();
    }
    if IsWow64() {
        return (*(pdi as *const DesktopInfo64)).hShellWindow as usize as HWND;
    }
    (*pdi).hShellWindow
}

/// `HOOK` and `SBINFO` are desktop-heap objects too. `HOOK` carries pointers, so a
/// WoW64 client misreads it exactly like it used to misread `WND` (`MENU`/`ITEM` were
/// the same until `normalize_menu`). (`SBINFO` does NOT -- it is all `INT`s, identical on both sides -- and is
/// listed only because nothing has proven its call sites; a scrollbar CONTROL's
/// data is in the window's extra bytes instead, see scrollbar.rs `SBCalcOf`.) They have no normalizing view yet (nothing on the M9 path reaches them).
/// Rather than let a 32-bit client silently walk a 64-bit `MENU`, say so — once per
/// type. If you hit this, the fix is another `*64` shape above plus a normalizer,
/// not a workaround at the call site.
#[cfg(target_arch = "x86")]
pub unsafe fn wow64_unsupported(type_: &'static str) {
    use core::sync::atomic::{AtomicU32, Ordering};
    // The i386 user32 is ALSO the native one. Unguarded, this told every native
    // i386 process its scroll bars were garbage -- a false alarm sitting right
    // beside a real WoW64 bug in the same file, which is the worst place for one.
    if !IsWow64() {
        return;
    }
    static WARNED: AtomicU32 = AtomicU32::new(0);

    let bit = match type_.as_bytes()[0] {
        b'M' => 1u32,
        b'H' => 2,
        b'S' => 4,
        _ => 8,
    };
    if WARNED.fetch_or(bit, Ordering::Relaxed) & bit != 0 {
        return;
    }

    DbgPrint(
        b"[user32] WOW64: %.*s is read from the desktop heap with a 64-bit layout and has no 32-bit view yet - results will be garbage. Add a *64 shape + normalizer in user32-rust/src/wow64.rs\n\0"
            .as_ptr() as *const i8,
        type_.len() as ULONG,
        type_.as_ptr(),
    );
}

#[cfg(not(target_arch = "x86"))]
#[inline]
pub unsafe fn wow64_unsupported(_type_: &'static str) {}

// ── gpsi (SERVERINFO) ───────────────────────────────────────────────────────
//
// Read through here, never as `(*gpsi).field`. Under WoW64 each accessor reads
// the live 64-bit struct, so values that change at runtime (event hooks, the
// RIT tick, metrics, colours) are always current. A snapshot would need a
// refresh point, and there is none. Natively each folds to the plain field read.
// `dwSRVIFlags` alone may still be read directly: it is at offset 0 in both
// layouts.
pub mod psi {
    use super::*;
    use crate::misc::dllmain::gpsi;

    #[cfg(target_arch = "x86")]
    #[inline]
    unsafe fn s64() -> &'static ServerInfo64 {
        &*(gpsi as *const ServerInfo64)
    }

    #[inline]
    unsafe fn perusr() -> *const _PERUSERSERVERINFO {
        core::ptr::addr_of!((*gpsi).__bindgen_padding_0) as *const _PERUSERSERVERINFO
    }

    macro_rules! field {
        ($name:ident, $ty:ty, |$s:ident| $wow:expr, $native:expr) => {
            #[inline]
            pub unsafe fn $name() -> $ty {
                #[cfg(target_arch = "x86")]
                if IsWow64() {
                    let $s = s64();
                    return $wow;
                }
                $native
            }
        };
    }

    field!(installed_event_hooks, DWORD, |s| s.dwInstalledEventHooks, (*gpsi).dwInstalledEventHooks);
    field!(atom_icon_prop, ATOM, |s| s.atomIconProp, (*gpsi).atomIconProp);
    field!(atom_icon_sm_prop, ATOM, |s| s.atomIconSmProp, (*gpsi).atomIconSmProp);
    field!(hbr_gray, HBRUSH, |s| s.perusr.hbrGray as usize as HBRUSH, (*perusr()).hbrGray);
    field!(
        last_rit_event_tick,
        DWORD,
        |s| s.perusr.dwLastRITEventTickCount,
        (*perusr()).dwLastRITEventTickCount
    );
    field!(pusi_flags, ULONG, |s| s.perusr.PUSIFlags, (*perusr()).PUSIFlags);
    field!(hicon_sm_windows, HICON, |s| s.perusr.hIconSmWindows as usize as HICON, (*perusr()).hIconSmWindows);
    field!(hicon_windows, HICON, |s| s.perusr.hIconWindows as usize as HICON, (*perusr()).hIconWindows);

    /// `aiSysMet[i]`; the caller has range-checked `i` against `SM_CMETRICS`.
    #[inline]
    pub unsafe fn sys_met(i: usize) -> INT {
        #[cfg(target_arch = "x86")]
        if IsWow64() {
            return s64().perusr.aiSysMet[i];
        }
        (*perusr()).aiSysMet[i]
    }

    /// `argbSystem[i]`; the caller has range-checked `i` against `NUM_SYSCOLORS`.
    #[inline]
    pub unsafe fn sys_color(i: usize) -> COLORREF {
        #[cfg(target_arch = "x86")]
        if IsWow64() {
            return s64().perusr.argbSystem[i];
        }
        (*perusr()).argbSystem[i]
    }

    /// `ahbrSystem[i]`. A GDI handle keeps its meaning in the low 32 bits.
    #[inline]
    pub unsafe fn sys_color_brush(i: usize) -> HBRUSH {
        #[cfg(target_arch = "x86")]
        if IsWow64() {
            return s64().perusr.ahbrSystem[i] as usize as HBRUSH;
        }
        (*perusr()).ahbrSystem[i]
    }

    /// `GETPFNSERVER(fnid)`, only ever COMPARED with a `lpfnWndProc`. It is
    /// not a kernel address: win32k fills `aStoCidPfn` with the 64-bit
    /// user32's `apfnClientW` (NtUserInitializeClientPfnArrays), so a
    /// server-side window's proc is a host client proc. The WND normalizer
    /// maps that to the guest's W proc, so this must map the same way.
    /// Truncating instead matched nothing, and `GetWindowLongPtr(GWLP_WNDPROC)`
    /// returned 0 for every server-side window (DefWindowProc classes,
    /// ScrollBar).
    #[inline]
    pub unsafe fn pfn_server(fnid: usize) -> WNDPROC {
        let i = fnid - FNID_FIRST as usize;
        #[cfg(target_arch = "x86")]
        if IsWow64() {
            return map_client_proc(s64().aStoCidPfn[i]);
        }
        (*gpsi).aStoCidPfn[i]
    }

    /// `GETPFNCLIENTA(fnid)`. Under WoW64 this is the guest's OWN table:
    /// gpsi's holds the 64-bit user32's procs, which the guest cannot call.
    #[inline]
    pub unsafe fn pfn_client_a(fnid: usize) -> WNDPROC {
        client_slot(false, fnid - FNID_FIRST as usize)
    }

    /// `GETPFNCLIENTW(fnid)`; see `pfn_client_a`.
    #[inline]
    pub unsafe fn pfn_client_w(fnid: usize) -> WNDPROC {
        client_slot(true, fnid - FNID_FIRST as usize)
    }

    #[inline]
    unsafe fn client_slot(unicode: bool, i: usize) -> WNDPROC {
        #[cfg(target_arch = "x86")]
        if IsWow64() {
            let (a, w) = crate::controls::regcontrol::guest_pfn_client();
            let t = if unicode { w } else { a };
            return *(t as *const WNDPROC).add(i);
        }
        let base = if unicode {
            core::ptr::addr_of!((*gpsi).apfnClientW)
        } else {
            core::ptr::addr_of!((*gpsi).apfnClientA)
        } as *const WNDPROC;
        *base.add(i)
    }

    /// Map a proc read out of a 64-bit WND/CLS/CPD to one this guest can call.
    /// A built-in class's proc is the 64-bit user32's `apfnClientA/W` entry.
    /// Its slot index names the guest's equivalent, so return that. Anything
    /// else is the guest's own proc (or a kernel one) and is passed through,
    /// truncated.
    #[cfg(target_arch = "x86")]
    pub unsafe fn map_client_proc(p64: u64) -> WNDPROC {
        if p64 != 0 && !gpsi.is_null() {
            let s = s64();
            let (a, w) = crate::controls::regcontrol::guest_pfn_client();
            if let Some(i) = s.apfnClientW.iter().position(|&x| x == p64) {
                return *(w as *const WNDPROC).add(i);
            }
            if let Some(i) = s.apfnClientA.iter().position(|&x| x == p64) {
                return *(a as *const WNDPROC).add(i);
            }
        }
        core::mem::transmute::<usize, WNDPROC>(p64 as usize)
    }
}
