//! ATL's window machinery -- `CWindowImpl` / `CDialogImpl` -- without the machine-code thunk.
//!
//! ATL routes a window's messages to its C++ object through a per-instance THUNK: generated
//! instruction bytes that swap the `HWND` argument for `this`. Reproducing that means a code
//! generator per architecture (i386, amd64 AND arm64), on a tree whose point is that arm64 is
//! first-class. shell32-rust's `atlwin.rs` established the alternative this module shares:
//! find `this` from the `HWND` instead. Here it is a window PROPERTY rather than
//! `GWLP_USERDATA`, so the same mechanism serves a window we create, a dialog, and a control we
//! subclass (whose `GWLP_USERDATA` belongs to the control).
//!
//! The ONE behavioural difference, stated because it is not free: ATL picks `this` up on the
//! first message the window receives, whatever it is; we pick it up from `lpCreateParams` at
//! `WM_NCCREATE` (`WM_INITDIALOG`'s `lParam` for a dialog). A message delivered before that
//! (`WM_GETMINMAXINFO` to an overlapped window) has no object yet and goes to the default
//! procedure. A window class that must handle such a message cannot use this path silently.
//!
//! Types are the primitive basis (see the crate docs). The per-class glue `cpp_app` generates
//! casts its island's `HWND`/`WPARAM`/`LPARAM` to these, which is ABI-identical: `WPARAM` is
//! `c_uint` on i386 and `c_ulonglong` on 64-bit, exactly `usize`'s width on each.

use core::ffi::c_void;

pub type HWND = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
/// A window procedure, as `WNDPROC` holds it (without the `Option`).
pub type WndProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
type DlgProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> isize;

const WM_NCCREATE: u32 = 0x0081;
const WM_NCDESTROY: u32 = 0x0082;
const WM_INITDIALOG: u32 = 0x0110;
const GWLP_WNDPROC: i32 = -4;
const DWLP_MSGRESULT: i32 = 0;

#[repr(C)]
struct CreateStructW {
    lp_create_params: *mut c_void,
    // the rest is never read here
}

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: Option<WndProc>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: *mut c_void,
    h_icon: *mut c_void,
    h_cursor: *mut c_void,
    hbr_background: *mut c_void,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: *mut c_void,
}

extern "system" {
    fn RegisterClassExW(wc: *const WndClassExW) -> u16;
    fn GetClassInfoExW(h: *mut c_void, name: *const u16, wc: *mut WndClassExW) -> i32;
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: *mut c_void,
        inst: *mut c_void,
        param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn CallWindowProcW(p: WndProc, h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn SetPropW(h: HWND, name: *const u16, data: *mut c_void) -> i32;
    fn GetPropW(h: HWND, name: *const u16) -> *mut c_void;
    fn RemovePropW(h: HWND, name: *const u16) -> *mut c_void;
    fn DialogBoxParamW(
        inst: *mut c_void,
        template: *const u16,
        parent: HWND,
        proc_: DlgProc,
        param: LPARAM,
    ) -> isize;
    fn CreateDialogParamW(
        inst: *mut c_void,
        template: *const u16,
        parent: HWND,
        proc_: DlgProc,
        param: LPARAM,
    ) -> HWND;
    fn LoadCursorW(inst: *mut c_void, name: *const u16) -> *mut c_void;
    fn GetLastError() -> u32;
    fn OutputDebugStringA(s: *const u8);
}

/// Fail LOUD when the glue cannot register or create a window: `atl_rust: <what> class=<name
/// or #atom> inst=<hex> err=<GetLastError>` on the debug channel (the serial log). A window
/// that silently fails to appear otherwise surfaces minutes later as an unrelated crash in
/// teardown -- rapps' did, with win32k's only clue a class name printed as empty.
unsafe fn report_failure(what: &[u8], class: *const u16, inst: *mut c_void) {
    let err = GetLastError();
    let mut buf = [0u8; 160];
    let mut n = 0;
    let mut put = |b: &[u8]| {
        for &c in b {
            if n < buf.len() - 2 {
                buf[n] = c;
                n += 1;
            }
        }
    };
    let hex = |mut v: usize, out: &mut [u8; 18]| -> usize {
        let mut tmp = [0u8; 16];
        let mut k = 0;
        loop {
            tmp[k] = b"0123456789abcdef"[v & 15];
            k += 1;
            v >>= 4;
            if v == 0 {
                break;
            }
        }
        for i in 0..k {
            out[i] = tmp[k - 1 - i];
        }
        k
    };
    let mut h = [0u8; 18];
    put(b"atl_rust: ");
    put(what);
    put(b" class=");
    if (class as usize) >> 16 == 0 {
        put(b"#");
        let k = hex(class as usize, &mut h);
        put(&h[..k]);
    } else {
        let mut i = 0;
        while i < 64 && *class.add(i) != 0 {
            let c = *class.add(i);
            put(&[if c < 0x80 { c as u8 } else { b'?' }]);
            i += 1;
        }
    }
    put(b" inst=");
    let k = hex(inst as usize, &mut h);
    put(&h[..k]);
    put(b" err=");
    let k = hex(err as usize, &mut h);
    put(&h[..k]);
    put(b"\n");
    OutputDebugStringA(buf.as_ptr());
}

// SetWindowLongPtrW is a MACRO over SetWindowLongW on i386: there is no such export.
#[cfg(target_arch = "x86")]
extern "system" {
    #[link_name = "SetWindowLongW"]
    fn SetWindowLongPtrW(h: HWND, index: i32, value: isize) -> isize;
    #[link_name = "GetWindowLongW"]
    fn GetWindowLongPtrW(h: HWND, index: i32) -> isize;
}
#[cfg(not(target_arch = "x86"))]
extern "system" {
    fn SetWindowLongPtrW(h: HWND, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(h: HWND, index: i32) -> isize;
}

/// L"AtlRustThis" / L"AtlRustSuper": the object, and a subclassed window's previous proc.
static PROP_THIS: [u16; 12] = utf16("AtlRustThis\0");
static PROP_SUPER: [u16; 13] = utf16("AtlRustSuper\0");

const fn utf16<const N: usize>(s: &str) -> [u16; N] {
    let b = s.as_bytes();
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        out[i] = b[i] as u16;
        i += 1;
    }
    out
}

/// What `BEGIN_MSG_MAP` generates: ATL's `ProcessWindowMessage`. `cpp_app` implements it per
/// class from the map, in the map's order (ATL dispatches the FIRST matching entry).
pub trait MessageMap {
    /// TRUE when an entry handled the message; `*result` is then the window's answer.
    unsafe fn process_window_message(
        &mut self,
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        result: &mut LRESULT,
        map_id: u32,
    ) -> bool;
    /// The object's `m_hWnd` (its `CWindow` base), which this module sets and clears.
    unsafe fn hwnd_slot(&mut self) -> *mut HWND;
    /// ATL's `OnFinalMessage`, after `WM_NCDESTROY`. A no-op unless the class defines it.
    fn on_final_message(&mut self, _hwnd: HWND) {}
    /// ATL's virtual `GetWindowProc()`, for a class that overrides it with a procedure of
    /// its own (CShellBrowser's `WindowProc`, which lets the menu band translate each message
    /// first). ATL thunks to it with `this` in the HWND slot, and so does [`window_proc`];
    /// that procedure then owns the dispatch, `DefWindowProc`, `m_hWnd` and
    /// `OnFinalMessage`, exactly as ATL's default one would have. `None`: the default.
    fn get_window_proc(&mut self) -> Option<WndProc> {
        None
    }
}

/// `DECLARE_WND_CLASS_EX(name, style, bkgnd)` -- the class a `CWindowImpl` registers.
pub struct WndClassInfo {
    pub class_name: *const u16,
    pub style: u32,
    /// `bkgnd` is a COLOR_* index; ATL registers `(HBRUSH)(bkgnd + 1)`.
    pub background_color: i32,
}

unsafe impl Sync for WndClassInfo {}

fn object<T>(hwnd: HWND) -> *mut T {
    User32.get_prop(hwnd, &PROP_THIS) as *mut T
}

unsafe fn route<T: MessageMap>(
    this: *mut T,
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    let mut result: LRESULT = 0;
    if (*this).process_window_message(hwnd, msg, w, l, &mut result, 0) {
        return result;
    }
    def_window_proc(hwnd, msg, w, l)
}

unsafe extern "system" fn window_proc<T: MessageMap>(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    let mut this = object::<T>(hwnd);
    if this.is_null() && msg == WM_NCCREATE {
        this = (*(l as *const CreateStructW)).lp_create_params as *mut T;
        if !this.is_null() {
            SetPropW(hwnd, PROP_THIS.as_ptr(), this as *mut c_void);
            *(*this).hwnd_slot() = hwnd;
        }
    }
    if this.is_null() {
        return def_window_proc(hwnd, msg, w, l);
    }
    if let Some(own) = (*this).get_window_proc() {
        return own_procedure(&User32, this, own, hwnd, msg, w, l);
    }
    let r = route(this, hwnd, msg, w, l);
    if msg == WM_NCDESTROY {
        RemovePropW(hwnd, PROP_THIS.as_ptr());
        RemovePropW(hwnd, PROP_SUPER.as_ptr());
        *(*this).hwnd_slot() = core::ptr::null_mut();
        (*this).on_final_message(hwnd);
    }
    r
}

/// A class's own procedure (`MessageMap::get_window_proc`), called as ATL's thunk calls it:
/// `this` where the HWND goes. After `WM_NCDESTROY` the window keeps nothing of ours.
unsafe fn own_procedure<A: WinApi, T>(
    api: &A,
    this: *mut T,
    own: WndProc,
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    let r = own(this as HWND, msg, w, l);
    if msg == WM_NCDESTROY {
        api.remove_prop(hwnd, &PROP_THIS);
        api.remove_prop(hwnd, &PROP_SUPER);
    }
    r
}

/// ATL's `m_pfnSuperWindowProc` for a window this module routes: the subclassed window's
/// previous procedure, else `DefWindowProc` (what CWindowImplBaseT's constructor sets).
pub unsafe fn super_window_proc(hwnd: HWND) -> Option<WndProc> {
    let sup = GetPropW(hwnd, PROP_SUPER.as_ptr());
    if sup.is_null() {
        Some(DefWindowProcW)
    } else {
        Some(core::mem::transmute::<*mut c_void, WndProc>(sup))
    }
}

/// The user32 calls the routing below makes, behind a trait so that the routing itself is
/// tested on the host (`tests`) against a fake window manager.
///
/// The property and GWLP_WNDPROC reads are safe for any handle value (user32 validates it, and
/// a property is only a stored word); installing a procedure or calling one is not.
trait WinApi {
    /// `name` is NUL-terminated (one of the `PROP_*` names).
    fn get_prop(&self, h: HWND, name: &[u16]) -> *mut c_void;
    fn set_prop(&self, h: HWND, name: &[u16], v: *mut c_void) -> bool;
    fn remove_prop(&self, h: HWND, name: &[u16]) -> *mut c_void;
    fn get_wndproc(&self, h: HWND) -> isize;
    unsafe fn set_wndproc(&self, h: HWND, p: isize) -> isize;
    /// `CallWindowProc(p, ..)`; `None` is `DefWindowProc`.
    unsafe fn call_proc(&self, p: Option<WndProc>, h: HWND, m: u32, w: WPARAM, l: LPARAM)
        -> LRESULT;
    /// `::DefWindowProc` as a GWLP_WNDPROC value.
    fn def_proc_addr(&self) -> isize;
    /// The procedure a CContainedWindow installs, as a GWLP_WNDPROC value.
    fn contained_proc_addr(&self) -> isize;
}

struct User32;
/// A property name as user32 takes it: refused (None) unless NUL-terminated.
fn prop_name(name: &[u16]) -> Option<*const u16> {
    (name.last() == Some(&0)).then_some(name.as_ptr())
}
impl WinApi for User32 {
    fn get_prop(&self, h: HWND, name: &[u16]) -> *mut c_void {
        // SAFETY: a NUL-terminated name; user32 validates the handle.
        prop_name(name).map_or(core::ptr::null_mut(), |n| unsafe { GetPropW(h, n) })
    }
    fn set_prop(&self, h: HWND, name: &[u16], v: *mut c_void) -> bool {
        // SAFETY: as get_prop; the value is only stored.
        prop_name(name).is_some_and(|n| unsafe { SetPropW(h, n, v) } != 0)
    }
    fn remove_prop(&self, h: HWND, name: &[u16]) -> *mut c_void {
        // SAFETY: as get_prop.
        prop_name(name).map_or(core::ptr::null_mut(), |n| unsafe { RemovePropW(h, n) })
    }
    fn get_wndproc(&self, h: HWND) -> isize {
        // SAFETY: a read of the window's procedure word; user32 validates the handle.
        unsafe { GetWindowLongPtrW(h, GWLP_WNDPROC) }
    }
    unsafe fn set_wndproc(&self, h: HWND, p: isize) -> isize {
        SetWindowLongPtrW(h, GWLP_WNDPROC, p)
    }
    unsafe fn call_proc(
        &self,
        p: Option<WndProc>,
        h: HWND,
        m: u32,
        w: WPARAM,
        l: LPARAM,
    ) -> LRESULT {
        match p {
            Some(p) => CallWindowProcW(p, h, m, w, l),
            None => DefWindowProcW(h, m, w, l),
        }
    }
    fn def_proc_addr(&self) -> isize {
        DefWindowProcW as usize as isize
    }
    fn contained_proc_addr(&self) -> isize {
        contained_window_proc as usize as isize
    }
}

/// L"AtlRustContained": the CContainedWindow that subclassed a window.
static PROP_CONTAINED: [u16; 17] = utf16("AtlRustContained\0");

type RouteFn = unsafe fn(*mut c_void, HWND, u32, WPARAM, LPARAM, &mut LRESULT, u32) -> bool;

unsafe fn route_to<T: MessageMap>(
    object: *mut c_void,
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    result: &mut LRESULT,
    map_id: u32,
) -> bool {
    (*(object as *mut T)).process_window_message(hwnd, msg, w, l, result, map_id)
}

/// ATL's `CContainedWindow` (`CContainedWindowT<CWindow>`, atlwin.h): a window -- usually a
/// control the object did not create -- subclassed so that its messages go to the OWNER's
/// message map, under `m_dwMsgMapID` (an `ALT_MSG_MAP` section; 0 is the main map).
/// CAddressEditBox routes its combo box and its edit control through one each.
///
/// ATL's thunk is again a window property (`L"AtlRustContained"`): the window finds its
/// `CContainedWindow` from it, so the struct must not move while it is subclassed -- the
/// same constraint the thunk's embedded `this` puts on the C++ object. A window already
/// routed by another `CContainedWindow` is refused (SubclassWindow returns false) rather
/// than chained, since one property cannot hold two. Starts with `m_hWnd` at offset 0, laid
/// out as ATL's `CWindow` base, so a module may view it as its own CWindow.
#[repr(C)]
pub struct CContainedWindow {
    pub m_hWnd: HWND,
    pub m_lpszClassName: *const u16,
    /// The subclassed window's previous procedure. `None` is ATL's `::DefWindowProc`, which
    /// is also what the comparison in ATL's WM_NCDESTROY path tests for.
    pub m_pfnSuperWindowProc: Option<WndProc>,
    pub m_pObject: *mut c_void,
    route: Option<RouteFn>,
    pub m_dwMsgMapID: u32,
}

impl CContainedWindow {
    /// `CContainedWindowT(LPCTSTR lpszClassName, CMessageMap *pObject, DWORD dwMsgMapID = 0)`.
    pub fn new<T: MessageMap>(class_name: *const u16, object: *mut T, map_id: u32) -> Self {
        CContainedWindow {
            m_hWnd: core::ptr::null_mut(),
            m_lpszClassName: class_name,
            m_pfnSuperWindowProc: None,
            m_pObject: object as *mut c_void,
            route: Some(route_to::<T>),
            m_dwMsgMapID: map_id,
        }
    }

    /// `BOOL SubclassWindow(HWND hWnd)`.
    pub unsafe fn SubclassWindow(&mut self, hwnd: HWND) -> bool {
        contained_subclass(&User32, self, hwnd)
    }

    /// `HWND UnsubclassWindow(BOOL bForce = FALSE)`.
    pub unsafe fn UnsubclassWindow(&mut self, force: bool) -> HWND {
        contained_unsubclass(&User32, self, force)
    }

    /// `LRESULT DefWindowProc(UINT, WPARAM, LPARAM)`: the superclass procedure.
    pub unsafe fn DefWindowProc(&mut self, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        User32.call_proc(self.m_pfnSuperWindowProc, self.m_hWnd, msg, w, l)
    }
}

unsafe fn contained_subclass<A: WinApi>(api: &A, this: *mut CContainedWindow, hwnd: HWND) -> bool {
    // ATLASSERT(m_hWnd == NULL): subclassing twice would lose the first window's procedure.
    if hwnd.is_null() || !(*this).m_hWnd.is_null() {
        return false;
    }
    if !api.get_prop(hwnd, &PROP_CONTAINED).is_null() {
        return false;
    }
    if !api.set_prop(hwnd, &PROP_CONTAINED, this as *mut c_void) {
        return false;
    }
    let old = api.set_wndproc(hwnd, api.contained_proc_addr());
    if old == 0 {
        // Not a window (ATL returns FALSE here too); leave nothing of ours on it.
        api.remove_prop(hwnd, &PROP_CONTAINED);
        return false;
    }
    (*this).m_pfnSuperWindowProc = if old == api.def_proc_addr() {
        None
    } else {
        Some(core::mem::transmute::<isize, WndProc>(old))
    };
    (*this).m_hWnd = hwnd;
    true
}

unsafe fn contained_unsubclass<A: WinApi>(
    api: &A,
    this: *mut CContainedWindow,
    force: bool,
) -> HWND {
    let old = (*this).m_hWnd;
    if old.is_null() {
        return core::ptr::null_mut(); // ATLASSERT(m_hWnd != NULL)
    }
    if !force && api.get_wndproc(old) != api.contained_proc_addr() {
        return core::ptr::null_mut(); // another procedure subclassed it since
    }
    let restore = match (*this).m_pfnSuperWindowProc {
        Some(p) => p as usize as isize,
        None => api.def_proc_addr(),
    };
    api.set_wndproc(old, restore);
    api.remove_prop(old, &PROP_CONTAINED);
    (*this).m_pfnSuperWindowProc = None;
    (*this).m_hWnd = core::ptr::null_mut();
    old
}

/// CContainedWindowT::WindowProc, the thunk's target.
unsafe extern "system" fn contained_window_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    contained_route(&User32, hwnd, msg, w, l)
}

unsafe fn contained_route<A: WinApi>(
    api: &A,
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    let this = api.get_prop(hwnd, &PROP_CONTAINED) as *mut CContainedWindow;
    // ATL: `if (pThis == NULL || pThis->m_hWnd == NULL || pThis->m_pObject == NULL) return 0;`
    if this.is_null() || (*this).m_hWnd.is_null() || (*this).m_pObject.is_null() {
        return 0;
    }
    let hwnd = (*this).m_hWnd;
    let mut result: LRESULT = 0;
    let handled = match (*this).route {
        Some(route) => route((*this).m_pObject, hwnd, msg, w, l, &mut result, (*this).m_dwMsgMapID),
        None => false,
    };
    if !handled {
        if msg == WM_NCDESTROY {
            let save = api.get_wndproc(hwnd);
            result = api.call_proc((*this).m_pfnSuperWindowProc, hwnd, msg, w, l);
            if let Some(sup) = (*this).m_pfnSuperWindowProc {
                if save == api.get_wndproc(hwnd) {
                    api.set_wndproc(hwnd, sup as usize as isize);
                }
            }
            (*this).m_hWnd = core::ptr::null_mut();
        } else {
            result = api.call_proc((*this).m_pfnSuperWindowProc, hwnd, msg, w, l);
        }
    }
    if msg == WM_NCDESTROY {
        // The window is going; a property must not outlive it.
        api.remove_prop(hwnd, &PROP_CONTAINED);
    }
    result
}

/// `CWindowImpl::DefWindowProc`: the subclassed window's previous procedure, else the default.
pub unsafe fn def_window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let sup = GetPropW(hwnd, PROP_SUPER.as_ptr());
    if sup.is_null() {
        DefWindowProcW(hwnd, msg, w, l)
    } else {
        CallWindowProcW(
            core::mem::transmute::<*mut c_void, WndProc>(sup),
            hwnd,
            msg,
            w,
            l,
        )
    }
}

/// ATL's `_U_MENUorID`: `CWindowImpl::Create`'s last argument is EITHER a menu handle or a
/// child-window id, and the C++ class converts from both. A plain `UINT` parameter truncated
/// an `HMENU` on 64-bit; this keeps each caller's own spelling (`IDC_X`, `0`, `hMenu`).
pub trait MenuOrId {
    fn menu_or_id(self) -> *mut c_void;
}
impl MenuOrId for u32 {
    fn menu_or_id(self) -> *mut c_void {
        self as usize as *mut c_void
    }
}
impl MenuOrId for i32 {
    fn menu_or_id(self) -> *mut c_void {
        self as u32 as usize as *mut c_void // `_U_MENUorID(UINT nID)`: zero-extended
    }
}
impl MenuOrId for usize {
    fn menu_or_id(self) -> *mut c_void {
        self as *mut c_void
    }
}
impl MenuOrId for u64 {
    fn menu_or_id(self) -> *mut c_void {
        self as usize as *mut c_void
    }
}
impl<P> MenuOrId for *mut P {
    fn menu_or_id(self) -> *mut c_void {
        self.cast()
    }
}

/// `CWindowImpl::Create` (atlwin.h `CWindowImplBaseT::Create`): register the class on first
/// use, then create with `this` as the create parameter. `rect` is `*const RECT` (null:
/// `rcDefault`, i.e. CW_USEDEFAULT), as ATL's `_U_RECT`. Like [`create_window_info`], it
/// follows ATL on the two points this once missed: a WS_CHILD window given no menu/ID gets
/// `this` as its control ID, and the class and window belong to `_AtlBaseModule`'s module
/// instance (this image), not the resource instance.
#[allow(clippy::too_many_arguments)]
pub unsafe fn create_window<T: MessageMap>(
    this: *mut T,
    info: &WndClassInfo,
    parent: HWND,
    rect: *const i32,
    name: *const u16,
    style: u32,
    ex_style: u32,
    menu_or_id: *mut c_void,
) -> HWND {
    const WS_CHILD: u32 = 0x4000_0000;
    let inst = crate::module_instance();
    let mut wc: WndClassExW = core::mem::zeroed();
    wc.cb_size = core::mem::size_of::<WndClassExW>() as u32;
    if GetClassInfoExW(inst, info.class_name, &mut wc) == 0 {
        wc = core::mem::zeroed();
        wc.cb_size = core::mem::size_of::<WndClassExW>() as u32;
        wc.style = info.style;
        wc.lpfn_wnd_proc = Some(window_proc::<T>);
        wc.h_instance = inst;
        wc.h_cursor = LoadCursorW(core::ptr::null_mut(), 32512 as *const u16); // IDC_ARROW
        wc.hbr_background = (info.background_color as isize + 1) as *mut c_void;
        wc.lpsz_class_name = info.class_name;
        if RegisterClassExW(&wc) == 0 {
            report_failure(b"RegisterClassExW", info.class_name, inst);
            return core::ptr::null_mut();
        }
    }
    let menu = if menu_or_id.is_null() && style & WS_CHILD != 0 {
        this as *mut c_void
    } else {
        menu_or_id
    };
    let (x, y, w, h) = window_rect(rect);
    let hwnd = CreateWindowExW(
        ex_style,
        info.class_name,
        name,
        style,
        x,
        y,
        w,
        h,
        parent,
        menu,
        inst,
        this as *mut c_void,
    );
    if hwnd.is_null() {
        report_failure(b"CreateWindowExW", info.class_name, inst);
    }
    hwnd
}

/// `_U_RECT` to CreateWindowEx's position and size. Null is `rcDefault` =
/// `{ CW_USEDEFAULT, CW_USEDEFAULT, 0, 0 }`, whose right-left WRAPS to CW_USEDEFAULT.
unsafe fn window_rect(rect: *const i32) -> (i32, i32, i32, i32) {
    const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;
    if rect.is_null() {
        (CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT)
    } else {
        let r = core::slice::from_raw_parts(rect, 4);
        (r[0], r[1], r[2].wrapping_sub(r[0]), r[3].wrapping_sub(r[1]))
    }
}

/// atlwin.h `_ATL_WNDCLASSINFOW` (`CWndClassInfo`): the class a module's OWN
/// `GetWndClassInfo()` hands `CWindowImpl::Create` (rapps writes one per window to set an
/// icon, a menu and a cursor). Laid out as the C++ struct; the generated glue asserts its size
/// against the island's before casting to it.
#[repr(C)]
pub struct CWndClassInfo {
    m_wc: WndClassExW,
    m_lpsz_orig_name: *const u16,
    p_wnd_proc: Option<WndProc>,
    m_lpsz_cursor_id: *const u16,
    m_b_system_cursor: i32,
    m_atom: u16,
    m_sz_auto_name: [u16; 5 + 2 * core::mem::size_of::<usize>()],
}

/// The island's `CWndClassInfo` (whatever bindgen named it) as atl_rust's, refused at
/// COMPILE time unless the two are the same size: a drifted layout must not register a class
/// from the wrong bytes.
pub fn class_info_ptr<C>(p: *mut C) -> *mut c_void {
    const { assert!(core::mem::size_of::<C>() == core::mem::size_of::<CWndClassInfo>()) };
    p as *mut c_void
}

/// `_ATL_WNDCLASSINFOW::Register`. Its `m_wc.lpfnWndProc` is ATL's `StartWindowProc`, the
/// thunk's entry; here the class's procedure is [`window_proc`] for `T`, which finds the
/// object by window property instead -- the module's procedure never sees a difference.
/// The cursor is (re)loaded from `m_lpszCursorID` exactly as ATL does, even when that is
/// NULL and the initializer had already set `hCursor`.
unsafe fn register_class_info<T: MessageMap>(info: *mut CWndClassInfo) -> u16 {
    let info = &mut *info;
    if info.m_wc.h_instance.is_null() {
        info.m_wc.h_instance = crate::module_instance();
    }
    if info.m_atom == 0 {
        let from = if info.m_b_system_cursor != 0 {
            core::ptr::null_mut()
        } else {
            crate::resource_instance()
        };
        info.m_wc.h_cursor = LoadCursorW(from, info.m_lpsz_cursor_id);
        info.m_wc.lpfn_wnd_proc = Some(window_proc::<T>);
        info.m_atom = RegisterClassExW(&info.m_wc);
    }
    info.m_atom
}

/// `CWindowImpl::Create` for a class with its own `GetWndClassInfo()` (`info`, the island's
/// `CWndClassInfo` as a pointer), then `CWindowImplBaseT::Create`: no atom, no window; a
/// child window with no menu/ID gets `this` as its ID (ATL's `(HMENU)(UINT_PTR)this`); a null
/// `rect` is `rcDefault`. The caller has already applied the window traits to the styles.
#[allow(clippy::too_many_arguments)]
pub unsafe fn create_window_info<T: MessageMap>(
    this: *mut T,
    info: *mut c_void,
    parent: HWND,
    rect: *const i32,
    name: *const u16,
    style: u32,
    ex_style: u32,
    menu_or_id: *mut c_void,
) -> HWND {
    const WS_CHILD: u32 = 0x4000_0000;
    let atom = register_class_info::<T>(info as *mut CWndClassInfo);
    if atom == 0 {
        let wc = &(*(info as *mut CWndClassInfo)).m_wc;
        report_failure(b"RegisterClassExW", wc.lpsz_class_name, wc.h_instance);
        return core::ptr::null_mut();
    }
    let menu = if menu_or_id.is_null() && style & WS_CHILD != 0 {
        this as *mut c_void
    } else {
        menu_or_id
    };
    let (x, y, w, h) = window_rect(rect);
    let hwnd = CreateWindowExW(
        ex_style,
        atom as usize as *const u16,
        name,
        style,
        x,
        y,
        w,
        h,
        parent,
        menu,
        crate::module_instance(),
        this as *mut c_void,
    );
    if hwnd.is_null() {
        let wc = &(*(info as *mut CWndClassInfo)).m_wc;
        report_failure(
            b"CreateWindowExW",
            wc.lpsz_class_name,
            crate::module_instance(),
        );
    }
    hwnd
}

/// `CWindowImpl::SubclassWindow`: route an existing window (a control) through `this`.
pub unsafe fn subclass_window<T: MessageMap>(this: *mut T, hwnd: HWND) -> bool {
    if hwnd.is_null() || !object::<T>(hwnd).is_null() {
        return false;
    }
    SetPropW(hwnd, PROP_THIS.as_ptr(), this as *mut c_void);
    let old = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, window_proc::<T> as usize as isize);
    SetPropW(hwnd, PROP_SUPER.as_ptr(), old as *mut c_void);
    *(*this).hwnd_slot() = hwnd;
    true
}

/// `CWindowImpl::UnsubclassWindow(bForce)`: give the window back the procedure
/// [`subclass_window`] replaced, and return it (null if there was none). Unless `force`, it
/// refuses when another procedure has subclassed the window since: restoring the saved one
/// would silently cut that one out of the chain.
pub unsafe fn unsubclass_window<T: MessageMap>(this: *mut T, force: bool) -> HWND {
    let hwnd = *(*this).hwnd_slot();
    if hwnd.is_null() {
        return core::ptr::null_mut(); // ATLASSERT(m_hWnd != NULL)
    }
    let current = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
    if !force && current != window_proc::<T> as usize as isize {
        return core::ptr::null_mut();
    }
    // ATL restores m_pfnSuperWindowProc, which is DefWindowProc for a window it created.
    let sup = GetPropW(hwnd, PROP_SUPER.as_ptr());
    let restore = if sup.is_null() { DefWindowProcW as usize as isize } else { sup as isize };
    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, restore);
    RemovePropW(hwnd, PROP_SUPER.as_ptr());
    RemovePropW(hwnd, PROP_THIS.as_ptr());
    *(*this).hwnd_slot() = core::ptr::null_mut();
    hwnd
}

unsafe extern "system" fn dialog_proc<T: MessageMap>(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> isize {
    // A dialog's object rides WM_INITDIALOG's lParam (DialogBoxParam's dwInitParam).
    dialog_message::<T>(hwnd, msg, w, l, l as *mut T)
}

unsafe extern "system" fn page_dialog_proc<T: PropertyPage>(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> isize {
    // A property page's WM_INITDIALOG lParam is comctl32's COPY of the PROPSHEETPAGE; the
    // object is that copy's lParam, which `create_property_page` set.
    let init = if msg == WM_INITDIALOG && l != 0 {
        (*(l as *const PropSheetPageV1)).lParam as *mut T
    } else {
        core::ptr::null_mut()
    };
    dialog_message::<T>(hwnd, msg, w, l, init)
}

unsafe fn dialog_message<T: MessageMap>(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    init: *mut T,
) -> isize {
    let mut this = object::<T>(hwnd);
    if this.is_null() && msg == WM_INITDIALOG && !init.is_null() {
        this = init;
        SetPropW(hwnd, PROP_THIS.as_ptr(), this as *mut c_void);
        *(*this).hwnd_slot() = hwnd;
    }
    if this.is_null() {
        return 0;
    }
    let mut result: LRESULT = 0;
    let handled = (*this).process_window_message(hwnd, msg, w, l, &mut result, 0);
    // ReactOS ATL's CDialogImplBaseT::DialogProc: a handled message's result goes to
    // DWLP_MSGRESULT AND is returned. user32's DefDlgProc returns the procedure's own value only
    // for WM_COMPAREITEM/VKEYTOITEM/CHARTOITEM/QUERYDRAGICON/INITDIALOG and reads
    // DWLP_MSGRESULT for everything else -- WM_NOTIFY included, so a PSN_APPLY handler's
    // PSNRET_INVALID is lost unless it is stored there.
    if handled && msg != WM_NCDESTROY {
        SetWindowLongPtrW(hwnd, DWLP_MSGRESULT, result);
    }
    if msg == WM_NCDESTROY {
        RemovePropW(hwnd, PROP_THIS.as_ptr());
        *(*this).hwnd_slot() = core::ptr::null_mut();
        (*this).on_final_message(hwnd);
    }
    result
}

/// `CDialogImpl::DoModal`.
pub unsafe fn do_modal<T: MessageMap>(
    this: *mut T,
    idd: u16,
    parent: HWND,
    _init: LPARAM,
) -> isize {
    DialogBoxParamW(
        crate::resource_instance(),
        idd as usize as *const u16,
        parent,
        dialog_proc::<T>,
        this as LPARAM,
    )
}

/// `CDialogImpl::Create` (modeless).
pub unsafe fn create_dialog<T: MessageMap>(this: *mut T, idd: u16, parent: HWND) -> HWND {
    CreateDialogParamW(
        crate::resource_instance(),
        idd as usize as *const u16,
        parent,
        dialog_proc::<T>,
        this as LPARAM,
    )
}

/// `PROPSHEETPAGEW` through `pszHeaderSubTitle` -- `PROPSHEETPAGEW_V2_SIZE`, which every
/// comctl32 since 4.71 accepts. The C++ passes `sizeof(PROPSHEETPAGE)` of whatever `_WIN32_IE`
/// it compiled against. `CPropertyPageImpl` itself sets none of the fields past V1, but a
/// derived wizard page does: zipfldr's CExtractSettingsPage writes `m_psp.pszHeaderTitle`
/// and `pszHeaderSubTitle` with PSP_USEHEADERTITLE. Null and unflagged, they are inert.
///
/// `CPropertyPageImpl::m_psp`, with the Win32 field names: the C++ derived class writes it
/// directly (acppage's constructor sets `m_psp.pszTitle` and `m_psp.dwFlags |= PSP_USETITLE`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropSheetPage {
    pub dwSize: u32,
    pub dwFlags: u32,
    pub hInstance: *mut c_void,
    pub pszTemplate: *const u16,
    pub hIcon: *mut c_void,
    pub pszTitle: *const u16,
    pub pfnDlgProc: Option<DlgProc>,
    pub lParam: LPARAM,
    pub pfnCallback: Option<PageCallback>,
    pub pcRefParent: *mut u32,
    pub pszHeaderTitle: *const u16,
    pub pszHeaderSubTitle: *const u16,
}
type PropSheetPageV1 = PropSheetPage;

pub type PageCallback = unsafe extern "system" fn(HWND, u32, *mut PropSheetPageV1) -> u32;

const PSP_USETITLE: u32 = 0x0008;
const PSP_USECALLBACK: u32 = 0x0080;
const PSPCB_ADDREF: u32 = 0;
const PSPCB_RELEASE: u32 = 1;
const PSPCB_CREATE: u32 = 2;

#[repr(C)]
struct NmHdr {
    hwnd_from: HWND,
    id_from: usize,
    code: u32,
}

extern "system" {
    fn CreatePropertySheetPageW(page: *const PropSheetPageV1) -> *mut c_void;
    fn GetParent(h: HWND) -> HWND;
}

/// ReactOS `CPropertyPageImpl<T>` (rosdlgs.h): the overridables its callback and its
/// `WM_NOTIFY` handler dispatch to. Each default is the C++ base's; `cpp_app` overrides the
/// ones the module's class declares. Safe methods: the defaults do nothing unsafe, and an
/// override that calls translated code says so in its own `unsafe` block.
#[allow(unused_variables)]
pub trait PropertyPage: MessageMap {
    fn on_page_create(&mut self) -> i32 {
        1
    }
    fn on_page_add_ref(&mut self) {}
    fn on_page_release(&mut self) {}
    fn on_set_active(&mut self) -> i32 {
        0
    }
    fn on_kill_active(&mut self) -> i32 {
        0
    }
    fn on_apply(&mut self) -> i32 {
        0 // PSNRET_NOERROR
    }
    fn on_reset(&mut self) {}
    fn on_help(&mut self) {}
    fn on_wizard_back(&mut self) -> i32 {
        0
    }
    fn on_wizard_next(&mut self) -> i32 {
        0
    }
    fn on_wizard_finish(&mut self) -> i32 {
        0
    }
    fn on_query_cancel(&mut self) -> i32 {
        0
    }
    fn on_get_object(&mut self, notify: LPARAM) -> i32 {
        0
    }
    fn on_translate_accelerator(&mut self, msg: LPARAM) -> i32 {
        0 // PSNRET_NOERROR
    }
    fn on_query_initial_focus(&mut self, focus: HWND) -> HWND {
        core::ptr::null_mut()
    }
}

/// `CPropertyPageImpl::Create`: the page's `HPROPSHEETPAGE`. comctl32 copies the struct, so
/// it need not outlive the call; the object must outlive the sheet, as in the C++.
pub unsafe fn create_property_page<T: PropertyPage>(
    this: *mut T,
    idd: u16,
    title: *const u16,
) -> *mut c_void {
    create_property_page_from(&property_page_init(this, idd, title))
}

/// What `CPropertyPageImpl(LPCTSTR lpszTitle)` puts in `m_psp`, for a class that keeps it as
/// a member (cpp_app gives every CPropertyPageImpl class one) and edits it before `Create`.
pub fn property_page_init<T: PropertyPage>(
    this: *mut T,
    idd: u16,
    title: *const u16,
) -> PropSheetPage {
    PropSheetPage {
        dwSize: core::mem::size_of::<PropSheetPage>() as u32,
        dwFlags: PSP_USECALLBACK | if title.is_null() { 0 } else { PSP_USETITLE },
        hInstance: crate::resource_instance(),
        pszTemplate: idd as usize as *const u16,
        hIcon: core::ptr::null_mut(),
        pszTitle: title,
        pfnDlgProc: Some(page_dialog_proc::<T>),
        lParam: this as LPARAM,
        pfnCallback: Some(page_callback::<T>),
        pcRefParent: core::ptr::null_mut(),
        pszHeaderTitle: core::ptr::null(),
        pszHeaderSubTitle: core::ptr::null(),
    }
}

/// `CPropertyPageImpl::Create` over a kept `m_psp`: `::CreatePropertySheetPage(&m_psp)`.
/// `#[inline]` is load-bearing: a non-generic fn is codegen'd into atl_rust's own object for
/// every crate with feature `win`, and one sharing a codegen unit with something live drags
/// a comctl32 import into modules that never link comctl32 (certmgr: LINK_FAIL). Inline, it
/// is instantiated only where a caller uses it, as the generic form always was.
#[inline]
pub unsafe fn create_property_page_from(page: *const PropSheetPage) -> *mut c_void {
    CreatePropertySheetPageW(page)
}

unsafe extern "system" fn page_callback<T: PropertyPage>(
    _hwnd: HWND,
    msg: u32,
    page: *mut PropSheetPageV1,
) -> u32 {
    let this = (*page).lParam as *mut T;
    match msg {
        PSPCB_CREATE => return (*this).on_page_create() as u32,
        PSPCB_ADDREF => (*this).on_page_add_ref(),
        PSPCB_RELEASE => (*this).on_page_release(),
        _ => {}
    }
    0
}

/// `CPropertyPageImpl`'s own message map -- `MESSAGE_HANDLER(WM_NOTIFY, OnNotify)` -- which a
/// page reaches by `CHAIN_MSG_MAP(CPropertyPageImpl<T>)`. TRUE when handled.
pub unsafe fn property_page_map<T: PropertyPage>(
    this: *mut T,
    hwnd: HWND,
    msg: u32,
    l: LPARAM,
    result: &mut LRESULT,
) -> bool {
    const WM_NOTIFY: u32 = 0x004E;
    if msg != WM_NOTIFY {
        return false;
    }
    let nm = &*(l as *const NmHdr);
    if nm.hwnd_from != GetParent(hwnd) && nm.hwnd_from != hwnd {
        *result = 1; // the C++ returns TRUE with bHandled = FALSE
        return false;
    }
    let t = &mut *this;
    *result = match nm.code as i32 {
        -200 => t.on_set_active() as LRESULT,  // PSN_SETACTIVE
        -201 => t.on_kill_active() as LRESULT, // PSN_KILLACTIVE
        -202 => t.on_apply() as LRESULT,       // PSN_APPLY
        -203 => {
            t.on_reset(); // PSN_RESET
            0
        }
        -205 => {
            t.on_help(); // PSN_HELP
            0
        }
        -206 => t.on_wizard_back() as LRESULT,   // PSN_WIZBACK
        -207 => t.on_wizard_next() as LRESULT,   // PSN_WIZNEXT
        -208 => t.on_wizard_finish() as LRESULT, // PSN_WIZFINISH
        -209 => t.on_query_cancel() as LRESULT,  // PSN_QUERYCANCEL
        -210 => t.on_get_object(l) as LRESULT,   // PSN_GETOBJECT
        -212 => t.on_translate_accelerator(l) as LRESULT, // PSN_TRANSLATEACCELERATOR
        -213 => t.on_query_initial_focus(l as HWND) as LRESULT, // PSN_QUERYINITIALFOCUS
        _ => {
            *result = 0;
            return false;
        }
    };
    true
}

/// `CPropertyPageImpl::SetModified`.
pub unsafe fn property_page_set_modified(hwnd: HWND, changed: bool) {
    extern "system" {
        fn SendMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    }
    // PSM_CHANGED / PSM_UNCHANGED
    SendMessageW(
        GetParent(hwnd),
        if changed { 0x0468 } else { 0x046D },
        hwnd as WPARAM,
        0,
    );
}

/// `atl_rust: <msg> <hex value>` on the debug channel: a one-line probe for bring-up of a
/// translated window module, where a window that never appears leaves no other trace.
pub unsafe fn trace(msg: &[u8], value: usize) {
    let mut buf = [0u8; 120];
    let mut n = 0;
    for &c in b"atl_rust: ".iter().chain(msg).chain(b" ") {
        if n < 80 {
            buf[n] = c;
            n += 1;
        }
    }
    let mut tmp = [0u8; 16];
    let (mut k, mut v) = (0, value);
    loop {
        tmp[k] = b"0123456789abcdef"[v & 15];
        k += 1;
        v >>= 4;
        if v == 0 {
            break;
        }
    }
    for i in 0..k {
        buf[n] = tmp[k - 1 - i];
        n += 1;
    }
    buf[n] = b'\n';
    OutputDebugStringA(buf.as_ptr());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// A window manager with one procedure and a property list per window, and a log of
    /// every procedure call that reaches the "superclass".
    #[derive(Default)]
    struct Fake {
        props: RefCell<HashMap<(usize, usize), usize>>,
        procs: RefCell<HashMap<usize, isize>>,
        calls: RefCell<Vec<(Option<usize>, usize, u32)>>,
    }
    const DEF: isize = 0xdef;
    const CONTAINED: isize = 0xc0de;
    impl WinApi for Fake {
        fn get_prop(&self, h: HWND, n: &[u16]) -> *mut c_void {
            *self.props.borrow().get(&(h as usize, n.as_ptr() as usize)).unwrap_or(&0) as *mut c_void
        }
        fn set_prop(&self, h: HWND, n: &[u16], v: *mut c_void) -> bool {
            self.props.borrow_mut().insert((h as usize, n.as_ptr() as usize), v as usize);
            true
        }
        fn remove_prop(&self, h: HWND, n: &[u16]) -> *mut c_void {
            self.props.borrow_mut().remove(&(h as usize, n.as_ptr() as usize)).unwrap_or(0) as *mut c_void
        }
        fn get_wndproc(&self, h: HWND) -> isize {
            *self.procs.borrow().get(&(h as usize)).unwrap_or(&0)
        }
        unsafe fn set_wndproc(&self, h: HWND, p: isize) -> isize {
            self.procs.borrow_mut().insert(h as usize, p).unwrap_or(0)
        }
        unsafe fn call_proc(&self, p: Option<WndProc>, h: HWND, m: u32, _: WPARAM, _: LPARAM) -> LRESULT {
            self.calls.borrow_mut().push((p.map(|p| p as usize), h as usize, m));
            -7
        }
        fn def_proc_addr(&self) -> isize {
            DEF
        }
        fn contained_proc_addr(&self) -> isize {
            CONTAINED
        }
    }

    /// An owner whose map handles message 0x100 under map 0 and 0x200 under map 1, and
    /// records the window and map id it was routed with.
    struct Owner {
        hwnd: HWND,
        seen: Vec<(usize, u32, u32)>,
    }
    impl MessageMap for Owner {
        unsafe fn process_window_message(
            &mut self,
            hwnd: HWND,
            msg: u32,
            _w: WPARAM,
            _l: LPARAM,
            result: &mut LRESULT,
            map_id: u32,
        ) -> bool {
            self.seen.push((hwnd as usize, msg, map_id));
            if (map_id, msg) == (0, 0x100) || (map_id, msg) == (1, 0x200) {
                *result = 42;
                return true;
            }
            false
        }
        unsafe fn hwnd_slot(&mut self) -> *mut HWND {
            &mut self.hwnd
        }
    }

    extern "system" fn old_proc(_: HWND, _: u32, _: WPARAM, _: LPARAM) -> LRESULT {
        0
    }

    fn setup(map_id: u32) -> (Fake, Box<Owner>, Box<CContainedWindow>, HWND) {
        let api = Fake::default();
        let hwnd = 0x1234usize as HWND;
        api.procs.borrow_mut().insert(hwnd as usize, old_proc as usize as isize);
        let mut owner = Box::new(Owner { hwnd: core::ptr::null_mut(), seen: Vec::new() });
        let cw = Box::new(CContainedWindow::new(core::ptr::null(), &mut *owner, map_id));
        (api, owner, cw, hwnd)
    }

    #[test]
    fn subclass_routes_to_the_owner_map_and_falls_back_to_the_old_procedure() {
        unsafe {
            let (api, owner, mut cw, hwnd) = setup(0);
            assert!(contained_subclass(&api, &mut *cw, hwnd));
            assert_eq!(cw.m_hWnd, hwnd);
            assert_eq!(api.get_wndproc(hwnd), CONTAINED);
            // handled by the owner's map: its answer, the superclass never sees it
            assert_eq!(contained_route(&api, hwnd, 0x100, 0, 0), 42);
            assert!(api.calls.borrow().is_empty());
            // not handled: the procedure the window had before
            assert_eq!(contained_route(&api, hwnd, 0x101, 0, 0), -7);
            assert_eq!(*api.calls.borrow(), vec![(Some(old_proc as usize), hwnd as usize, 0x101)]);
            assert_eq!(owner.seen, vec![(hwnd as usize, 0x100, 0), (hwnd as usize, 0x101, 0)]);
        }
    }

    #[test]
    fn the_map_id_selects_the_alt_section() {
        unsafe {
            let (api, owner, mut cw, hwnd) = setup(1);
            assert!(contained_subclass(&api, &mut *cw, hwnd));
            assert_eq!(contained_route(&api, hwnd, 0x100, 0, 0), -7, "map 0's entry, not 1's");
            assert_eq!(contained_route(&api, hwnd, 0x200, 0, 0), 42);
            assert!(owner.seen.iter().all(|&(_, _, id)| id == 1));
        }
    }

    #[test]
    fn a_second_subclass_of_one_window_is_refused_and_twice_on_one_object_too() {
        unsafe {
            let (api, mut owner, mut cw, hwnd) = setup(0);
            assert!(contained_subclass(&api, &mut *cw, hwnd));
            let mut other = CContainedWindow::new(core::ptr::null(), &mut *owner, 0);
            assert!(!contained_subclass(&api, &mut other, hwnd));
            assert!(!contained_subclass(&api, &mut *cw, 0x999usize as HWND));
        }
    }

    #[test]
    fn unsubclass_restores_and_refuses_when_someone_else_subclassed_since() {
        unsafe {
            let (api, _owner, mut cw, hwnd) = setup(0);
            assert!(contained_subclass(&api, &mut *cw, hwnd));
            api.set_wndproc(hwnd, 0x5555);
            assert!(contained_unsubclass(&api, &mut *cw, false).is_null());
            assert_eq!(contained_unsubclass(&api, &mut *cw, true), hwnd);
            assert_eq!(api.get_wndproc(hwnd), old_proc as usize as isize);
            assert!(api.get_prop(hwnd, &PROP_CONTAINED).is_null());
            assert!(cw.m_hWnd.is_null() && cw.m_pfnSuperWindowProc.is_none());
        }
    }

    #[test]
    fn ncdestroy_unhandled_restores_the_old_procedure_and_forgets_the_window() {
        unsafe {
            let (api, _owner, mut cw, hwnd) = setup(0);
            assert!(contained_subclass(&api, &mut *cw, hwnd));
            assert_eq!(contained_route(&api, hwnd, WM_NCDESTROY, 0, 0), -7);
            assert_eq!(api.get_wndproc(hwnd), old_proc as usize as isize);
            assert!(cw.m_hWnd.is_null());
            assert!(api.get_prop(hwnd, &PROP_CONTAINED).is_null());
        }
    }

    #[test]
    fn a_window_that_had_def_window_proc_keeps_none_as_its_superclass() {
        unsafe {
            let (api, _owner, mut cw, hwnd) = setup(0);
            api.procs.borrow_mut().insert(hwnd as usize, DEF);
            assert!(contained_subclass(&api, &mut *cw, hwnd));
            assert!(cw.m_pfnSuperWindowProc.is_none());
            contained_route(&api, hwnd, 0x101, 0, 0);
            assert_eq!(api.calls.borrow()[0].0, None, "DefWindowProc");
            // ATL leaves GWLP_WNDPROC alone at WM_NCDESTROY when the super is DefWindowProc
            contained_route(&api, hwnd, WM_NCDESTROY, 0, 0);
            assert_eq!(api.get_wndproc(hwnd), CONTAINED);
        }
    }

    thread_local! {
        static OWN_SEEN: RefCell<Vec<(usize, u32)>> = const { RefCell::new(Vec::new()) };
    }
    extern "system" fn own(h: HWND, m: u32, _: WPARAM, _: LPARAM) -> LRESULT {
        OWN_SEEN.with(|s| s.borrow_mut().push((h as usize, m)));
        9
    }

    #[test]
    fn a_class_procedure_gets_this_in_the_hwnd_slot_and_props_go_at_ncdestroy() {
        unsafe {
            let api = Fake::default();
            let hwnd = 0x77usize as HWND;
            let mut obj = 5u32;
            let this: *mut u32 = &mut obj;
            api.set_prop(hwnd, &PROP_THIS, this as *mut c_void);
            api.set_prop(hwnd, &PROP_SUPER, 1usize as *mut c_void);
            assert_eq!(own_procedure(&api, this, own, hwnd, 0x100, 0, 0), 9);
            assert!(!api.get_prop(hwnd, &PROP_THIS).is_null());
            assert_eq!(own_procedure(&api, this, own, hwnd, WM_NCDESTROY, 0, 0), 9);
            OWN_SEEN.with(|s| {
                assert_eq!(*s.borrow(), vec![(this as usize, 0x100), (this as usize, WM_NCDESTROY)])
            });
            assert!(api.get_prop(hwnd, &PROP_THIS).is_null());
            assert!(api.get_prop(hwnd, &PROP_SUPER).is_null());
        }
    }
}
