use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #if (DLL_EXPORT_VERSION >= 0x600) && defined(__REACTOS__) -- preamble emitted unconditionally

pub const IDC_NAV_TOOLBAR: i32 = 200;
pub const IDC_NAVBACK: i32 = 201;
pub const IDC_NAVFORWARD: i32 = 202;
pub const IDC_NAVUP: i32 = 203;

pub static IID_IFileDialogCustomizeAlt: GUID = GUID {
    Data1: 0x8016B7B3,
    Data2: 0x3D49,
    Data3: 0x4504,
    Data4: [0xA0, 0xAA, 0x2A, 0x37, 0x49, 0x4E, 0x60, 0x6F],
};

// WINE_DEFAULT_DEBUG_CHANNEL(commdlg): debug channel is provided by the crate's TRACE!/FIXME!/WARN!/ERR! macros.

pub const ITEMDLG_TYPE_OPEN: u32 = 0;
pub const ITEMDLG_TYPE_SAVE: u32 = 1;
pub type ITEMDLG_TYPE = u32;

pub const IDLG_CCTRL_MENU: u32 = 0;
pub const IDLG_CCTRL_PUSHBUTTON: u32 = 1;
pub const IDLG_CCTRL_COMBOBOX: u32 = 2;
pub const IDLG_CCTRL_RADIOBUTTONLIST: u32 = 3;
pub const IDLG_CCTRL_CHECKBUTTON: u32 = 4;
pub const IDLG_CCTRL_EDITBOX: u32 = 5;
pub const IDLG_CCTRL_SEPARATOR: u32 = 6;
pub const IDLG_CCTRL_TEXT: u32 = 7;
pub const IDLG_CCTRL_OPENDROPDOWN: u32 = 8;
pub const IDLG_CCTRL_VISUALGROUP: u32 = 9;
pub type ITEMDLG_CCTRL_TYPE = u32;

#[repr(C)]
pub struct cctrl_item {
    pub id: DWORD,
    pub parent_id: DWORD,
    pub label: LPWSTR,
    pub cdcstate: CDCONTROLSTATEF,
    pub hwnd: HWND,
    pub entry: list,
}
pub type Pcctrl_item = *mut cctrl_item;

#[repr(C)]
pub struct customctrl {
    pub hwnd: HWND,
    pub wrapper_hwnd: HWND,
    pub id: UINT,
    pub dlgid: UINT,
    pub r#type: ITEMDLG_CCTRL_TYPE,
    pub cdcstate: CDCONTROLSTATEF,
    pub entry: list,

    pub sub_cctrls: list,
    pub sub_cctrls_entry: list,
    pub sub_items: list,
}
pub type Pcustomctrl = *mut customctrl;

#[repr(C)]
pub struct events_client {
    pub entry: list,
    pub pfde: *mut IFileDialogEvents,
    pub cookie: DWORD,
}
pub type Pevents_client = *mut events_client;

#[repr(C)]
pub union FileDialogImpl_u {
    pub IFileOpenDialog_iface: IFileOpenDialog,
    pub IFileSaveDialog_iface: IFileSaveDialog,
}

#[repr(C)]
pub struct FileDialogImpl {
    pub IFileDialog2_iface: IFileDialog2,
    pub u: FileDialogImpl_u,
    pub dlg_type: ITEMDLG_TYPE,
    pub IExplorerBrowserEvents_iface: IExplorerBrowserEvents,
    pub IServiceProvider_iface: IServiceProvider,
    pub ICommDlgBrowser3_iface: ICommDlgBrowser3,
    pub IOleWindow_iface: IOleWindow,
    pub IFileDialogCustomize_iface: IFileDialogCustomize,
    pub ref_: LONG,

    pub options: FILEOPENDIALOGOPTIONS,
    pub filterspecs: *mut COMDLG_FILTERSPEC,
    pub filterspec_count: UINT,
    pub filetypeindex: UINT,

    pub events_clients: list,
    pub events_next_cookie: DWORD,

    pub psia_selection: *mut IShellItemArray,
    pub psia_results: *mut IShellItemArray,
    pub psi_defaultfolder: *mut IShellItem,
    pub psi_setfolder: *mut IShellItem,
    pub psi_folder: *mut IShellItem,

    pub dlg_hwnd: HWND,
    pub peb: *mut IExplorerBrowser,
    pub ebevents_cookie: DWORD,

    pub set_filename: LPWSTR,
    pub default_ext: LPWSTR,
    pub custom_title: LPWSTR,
    pub custom_okbutton: LPWSTR,
    pub custom_cancelbutton: LPWSTR,
    pub custom_filenamelabel: LPWSTR,
    pub current_filter: LPWSTR,

    pub cctrl_width: UINT,
    pub cctrl_def_height: UINT,
    pub cctrls_cols: UINT,
    pub cctrl_indent: UINT,
    pub dpi_x: UINT,
    pub dpi_y: UINT,
    pub cctrls_hwnd: HWND,
    pub cctrls: list,
    pub cctrl_next_dlgid: UINT_PTR,
    pub cctrl_active_vg: *mut customctrl,

    pub hmenu_opendropdown: HMENU,
    pub cctrl_opendropdown: customctrl,
    pub hfont_opendropdown: HFONT,
    pub opendropdown_has_selection: BOOL,
    pub opendropdown_selection: DWORD,

    pub client_guid: GUID,

    pub user_actctx: HANDLE,
}
pub type PFileDialogImpl = *mut FileDialogImpl;
