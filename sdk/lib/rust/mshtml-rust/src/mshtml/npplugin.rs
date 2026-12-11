use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const NP_VERSION_MAJOR: i32 = 0;

pub const NP_VERSION_MINOR: i32 = 25;

pub type NPBool = u8;
pub type NPError = INT16;
pub type NPReason = INT16;
pub type NPMIMEType = *mut i8;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPP {
    pub pdata: *mut core::ffi::c_void,
    pub ndata: *mut core::ffi::c_void,
}
pub type NPP_t = _NPP;
pub type NPP = *mut _NPP;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPStream {
    pub pdata: *mut core::ffi::c_void,
    pub ndata: *mut core::ffi::c_void,
    pub url: *const i8,
    pub end: UINT32,
    pub lastmodified: UINT32,
    pub notifyData: *mut core::ffi::c_void,
    pub headers: *const i8,
}
pub type NPStream = _NPStream;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPSavedData {
    pub len: INT32,
    pub buf: *mut core::ffi::c_void,
}
pub type NPSavedData = _NPSavedData;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPRect {
    pub top: UINT16,
    pub left: UINT16,
    pub bottom: UINT16,
    pub right: UINT16,
}
pub type NPRect = _NPRect;

pub const NPFocusNext: i32 = 0;
pub const NPFocusPrevious: i32 = 1;
pub type NPFocusDirection = i32;

pub const NP_ABI_MASK: i32 = 0;

pub const NPPVpluginNameString: i32 = 1;
pub const NPPVpluginDescriptionString: i32 = 2;
pub const NPPVpluginWindowBool: i32 = 3;
pub const NPPVpluginTransparentBool: i32 = 4;
pub const NPPVjavaClass: i32 = 5;
pub const NPPVpluginWindowSize: i32 = 6;
pub const NPPVpluginTimerInterval: i32 = 7;
pub const NPPVpluginScriptableInstance: i32 = 10 | NP_ABI_MASK;
pub const NPPVpluginScriptableIID: i32 = 11;
pub const NPPVjavascriptPushCallerBool: i32 = 12;
pub const NPPVpluginKeepLibraryInMemory: i32 = 13;
pub const NPPVpluginNeedsXEmbed: i32 = 14;
pub const NPPVpluginScriptableNPObject: i32 = 15;
pub const NPPVformValue: i32 = 16;
pub const NPPVpluginUrlRequestsDisplayedBool: i32 = 17;
pub const NPPVpluginWantsAllNetworkStreams: i32 = 18;
pub const NPPVpluginNativeAccessibleAtkPlugId: i32 = 19;
pub const NPPVpluginCancelSrcStream: i32 = 20;
pub const NPPVSupportsAdvancedKeyHandling: i32 = 21;
pub type NPPVariable = i32;

pub const NPNVxDisplay: i32 = 1;
pub const NPNVxtAppContext: i32 = 2;
pub const NPNVnetscapeWindow: i32 = 3;
pub const NPNVjavascriptEnabledBool: i32 = 4;
pub const NPNVasdEnabledBool: i32 = 5;
pub const NPNVisOfflineBool: i32 = 6;
pub const NPNVserviceManager: i32 = 10 | NP_ABI_MASK;
pub const NPNVDOMElement: i32 = 11 | NP_ABI_MASK;
pub const NPNVDOMWindow: i32 = 12 | NP_ABI_MASK;
pub const NPNVToolkit: i32 = 13 | NP_ABI_MASK;
pub const NPNVSupportsXEmbedBool: i32 = 14;
pub const NPNVWindowNPObject: i32 = 15;
pub const NPNVPluginElementNPObject: i32 = 16;
pub const NPNVSupportsWindowless: i32 = 17;
pub const NPNVprivateModeBool: i32 = 18;
pub const NPNVsupportsAdvancedKeyHandling: i32 = 21;
pub type NPNVariable = i32;

pub const NPWindowTypeWindow: i32 = 1;
pub const NPWindowTypeDrawable: i32 = 2;
pub type NPWindowType = i32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPWindow {
    pub window: *mut core::ffi::c_void,
    pub x: INT32,
    pub y: INT32,
    pub width: UINT32,
    pub height: UINT32,
    pub clipRect: NPRect,
    pub type_: NPWindowType,
}
pub type NPWindow = _NPWindow;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPFullPrint {
    pub pluginPrinted: NPBool,
    pub printOne: NPBool,
    pub platformPrint: *mut core::ffi::c_void,
}
pub type NPFullPrint = _NPFullPrint;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPEmbedPrint {
    pub window: NPWindow,
    pub platformPrint: *mut core::ffi::c_void,
}
pub type NPEmbedPrint = _NPEmbedPrint;

#[repr(C)]
#[derive(Copy, Clone)]
pub union _NPPrint_print {
    pub fullPrint: NPFullPrint,
    pub embedPrint: NPEmbedPrint,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct _NPPrint {
    pub mode: UINT16,
    pub print: _NPPrint_print,
}
pub type NPPrint = _NPPrint;

pub type NPRegion = HRGN;

pub const NPERR_BASE: i32 = 0;
pub const NPERR_NO_ERROR: i32 = NPERR_BASE + 0;
pub const NPERR_GENERIC_ERROR: i32 = NPERR_BASE + 1;
pub const NPERR_INVALID_INSTANCE_ERROR: i32 = NPERR_BASE + 2;
pub const NPERR_INVALID_FUNCTABLE_ERROR: i32 = NPERR_BASE + 3;
pub const NPERR_MODULE_LOAD_FAILED_ERROR: i32 = NPERR_BASE + 4;
pub const NPERR_OUT_OF_MEMORY_ERROR: i32 = NPERR_BASE + 5;
pub const NPERR_INVALID_PLUGIN_ERROR: i32 = NPERR_BASE + 6;
pub const NPERR_INVALID_PLUGIN_DIR_ERROR: i32 = NPERR_BASE + 7;
pub const NPERR_INCOMPATIBLE_VERSION_ERROR: i32 = NPERR_BASE + 8;
pub const NPERR_INVALID_PARAM: i32 = NPERR_BASE + 9;
pub const NPERR_INVALID_URL: i32 = NPERR_BASE + 10;
pub const NPERR_FILE_NOT_FOUND: i32 = NPERR_BASE + 11;
pub const NPERR_NO_DATA: i32 = NPERR_BASE + 12;
pub const NPERR_STREAM_NOT_SEEKABLE: i32 = NPERR_BASE + 13;

pub type NPP_NewProcPtr = Option<
    unsafe extern "C" fn(
        NPMIMEType,
        NPP,
        UINT16,
        INT16,
        *mut *mut i8,
        *mut *mut i8,
        *mut NPSavedData,
    ) -> NPError,
>;
pub type NPP_DestroyProcPtr =
    Option<unsafe extern "C" fn(NPP, *mut *mut NPSavedData) -> NPError>;
pub type NPP_SetWindowProcPtr = Option<unsafe extern "C" fn(NPP, *mut NPWindow) -> NPError>;
pub type NPP_NewStreamProcPtr = Option<
    unsafe extern "C" fn(NPP, NPMIMEType, *mut NPStream, NPBool, *mut UINT16) -> NPError,
>;
pub type NPP_DestroyStreamProcPtr =
    Option<unsafe extern "C" fn(NPP, *mut NPStream, NPReason) -> NPError>;
pub type NPP_WriteReadyProcPtr = Option<unsafe extern "C" fn(NPP, *mut NPStream) -> INT32>;
pub type NPP_WriteProcPtr =
    Option<unsafe extern "C" fn(NPP, *mut NPStream, INT32, INT32, *mut core::ffi::c_void) -> INT32>;
pub type NPP_StreamAsFileProcPtr =
    Option<unsafe extern "C" fn(NPP, *mut NPStream, *const i8)>;
pub type NPP_PrintProcPtr = Option<unsafe extern "C" fn(NPP, *mut NPPrint)>;
pub type NPP_HandleEventProcPtr =
    Option<unsafe extern "C" fn(NPP, *mut core::ffi::c_void) -> INT16>;
pub type NPP_URLNotifyProcPtr =
    Option<unsafe extern "C" fn(NPP, *const i8, NPReason, *mut core::ffi::c_void)>;
pub type NPP_GetValueProcPtr =
    Option<unsafe extern "C" fn(NPP, NPPVariable, *mut core::ffi::c_void) -> NPError>;
pub type NPP_SetValueProcPtr =
    Option<unsafe extern "C" fn(NPP, NPNVariable, *mut core::ffi::c_void) -> NPError>;
pub type NPP_GotFocusPtr =
    Option<unsafe extern "C" fn(NPP, NPFocusDirection) -> NPBool>;
pub type NPP_LostFocusPtr = Option<unsafe extern "C" fn(NPP)>;

#[repr(C)]
pub struct _NPPluginFuncs {
    pub size: UINT16,
    pub version: UINT16,
    pub newp: NPP_NewProcPtr,
    pub destroy: NPP_DestroyProcPtr,
    pub setwindow: NPP_SetWindowProcPtr,
    pub newstream: NPP_NewStreamProcPtr,
    pub destroystream: NPP_DestroyStreamProcPtr,
    pub asfile: NPP_StreamAsFileProcPtr,
    pub writeready: NPP_WriteReadyProcPtr,
    pub write: NPP_WriteProcPtr,
    pub print: NPP_PrintProcPtr,
    pub event: NPP_HandleEventProcPtr,
    pub urlnotify: NPP_URLNotifyProcPtr,
    pub javaClass: *mut core::ffi::c_void,
    pub getvalue: NPP_GetValueProcPtr,
    pub setvalue: NPP_SetValueProcPtr,
    pub gotfocus: NPP_GotFocusPtr,
    pub lostfocus: NPP_LostFocusPtr,
}
pub type NPPluginFuncs = _NPPluginFuncs;
unsafe extern "C" fn get_dom_element(instance: NPP) -> *mut nsIDOMHTMLElement {
    let instance_unk: *mut nsISupports = (*instance).ndata as *mut nsISupports;
    let mut plugin_instance: *mut nsIPluginInstance = core::ptr::null_mut();
    let mut html_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut elem: *mut nsIDOMElement = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsISupports_QueryInterface(
        instance_unk,
        &raw const IID_nsIPluginInstance,
        &raw mut plugin_instance as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!(b"Could not get nsIPluginInstance interface: %08x\n\0".as_ptr() as PCHAR, nsres);
        return core::ptr::null_mut();
    }

    nsres = nsIPluginInstance_GetDOMElement(plugin_instance, &raw mut elem);
    nsIPluginInstance_Release(plugin_instance);
    if NS_FAILED!(nsres) {
        ERR!(b"GetDOMElement failed: %08x\n\0".as_ptr() as PCHAR, nsres);
        return core::ptr::null_mut();
    }

    nsres = nsIDOMElement_QueryInterface(
        elem,
        &raw const IID_nsIDOMHTMLElement,
        &raw mut html_elem as *mut *mut core::ffi::c_void,
    );
    nsIDOMElement_Release(elem);
    if NS_FAILED!(nsres) {
        ERR!(b"Could not get nsIDOMHTMLElement iface: %08x\n\0".as_ptr() as PCHAR, nsres);
        return core::ptr::null_mut();
    }

    html_elem
}
unsafe extern "C" fn get_elem_window(elem: *mut nsIDOMHTMLElement) -> *mut HTMLInnerWindow {
    let mut nswindow: *mut nsIDOMWindow = core::ptr::null_mut();
    let mut nsdoc: *mut nsIDOMDocument = core::ptr::null_mut();
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLElement_GetOwnerDocument(elem, core::ptr::addr_of_mut!(nsdoc));
    if NS_FAILED!(nsres) {
        return core::ptr::null_mut();
    }

    nsres = nsIDOMDocument_GetDefaultView(nsdoc, core::ptr::addr_of_mut!(nswindow));
    nsIDOMDocument_Release(nsdoc);
    if NS_FAILED!(nsres) || nswindow.is_null() {
        return core::ptr::null_mut();
    }

    window = nswindow_to_window(nswindow);
    nsIDOMWindow_Release(nswindow);

    (*window).base.inner_window
}

unsafe extern "C" fn NPP_New(pluginType: NPMIMEType, instance: NPP, mode: UINT16, argc: INT16, argn: *mut *mut core::ffi::c_char, argv: *mut *mut core::ffi::c_char, saved: *mut NPSavedData) -> NPError {
    let mut container: *mut HTMLPluginContainer = core::ptr::null_mut();
    let mut nselem: *mut nsIDOMHTMLElement;
    let mut window: *mut HTMLInnerWindow;
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut err: NPError = (NPERR_NO_ERROR) as NPError;
    let mut hres: HRESULT;

    TRACE!(b"(%s %p %x %d %p %p %p)\n\0".as_ptr() as PCHAR, debugstr_a(pluginType as *const core::ffi::c_char), instance, mode as core::ffi::c_int, argc as core::ffi::c_int, argn, argv, saved);

    nselem = get_dom_element(instance);
    if nselem.is_null() {
        ERR!(b"Could not get DOM element\n\0".as_ptr() as PCHAR);
        return (NPERR_GENERIC_ERROR) as NPError;
    }

    window = get_elem_window(nselem);
    if window.is_null() {
        ERR!(b"Could not get element's window object\n\0".as_ptr() as PCHAR);
        nsIDOMHTMLElement_Release(nselem);
        return (NPERR_GENERIC_ERROR) as NPError;
    }

    hres = get_node((*window).doc, nselem as *mut nsIDOMNode, (TRUE) as BOOL, &raw mut node);
    nsIDOMHTMLElement_Release(nselem);
    if hres < 0 {
        return (NPERR_GENERIC_ERROR) as NPError;
    }

    hres = IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface), &raw const IID_HTMLPluginContainer, &raw mut container as *mut *mut core::ffi::c_void);
    node_release(node);
    if hres < 0 {
        ERR!(b"Not an object element\n\0".as_ptr() as PCHAR);
        return (NPERR_GENERIC_ERROR) as NPError;
    }

    if (*container).plugin_host.is_null() {
        hres = create_plugin_host((*window).doc, container);
        if hres < 0 {
            err = (NPERR_GENERIC_ERROR) as NPError;
        }
    } else {
        TRACE!(b"plugin host already associated.\n\0".as_ptr() as PCHAR);
    }

    (*instance).pdata = (*container).plugin_host as *mut core::ffi::c_void;

    node_release(core::ptr::addr_of_mut!((*container).element.node));
    return err;
}

unsafe extern "C" fn NPP_Destroy(instance: NPP, save: *mut *mut NPSavedData) -> NPError {
    let mut host: *mut PluginHost = (*instance).pdata as *mut PluginHost;

    if host.is_null() {
        return (NPERR_GENERIC_ERROR) as NPError;
    }

    detach_plugin_host(host);
    IOleClientSite_Release(core::ptr::addr_of_mut!((*host).IOleClientSite_iface));
    (*instance).pdata = core::ptr::null_mut();
    return (NPERR_NO_ERROR) as NPError;
}

unsafe extern "C" fn NPP_SetWindow(instance: NPP, window: *mut NPWindow) -> NPError {
    let host: *mut PluginHost = (*instance).pdata as *mut PluginHost;
    let mut pos_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: (*window).width as LONG,
        bottom: (*window).height as LONG,
    };
    if host.is_null() {
        return (NPERR_GENERIC_ERROR) as NPError;
    }
    update_plugin_window(host, (*window).window as HWND, &mut pos_rect);
    return (NPERR_NO_ERROR) as NPError;
}

unsafe extern "C" fn NPP_NewStream(
    instance: NPP,
    r#type: NPMIMEType,
    stream: *mut NPStream,
    seekable: NPBool,
    stype: *mut UINT16,
) -> NPError {
    // TRACE("\n");
    (NPERR_GENERIC_ERROR) as i16
}

unsafe extern "C" fn NPP_DestroyStream(
    instance: NPP,
    stream: *mut NPStream,
    reason: NPReason,
) -> NPError {
    // TRACE("\n");
    (NPERR_GENERIC_ERROR) as i16
}

unsafe extern "C" fn NPP_WriteReady(instance: NPP, stream: *mut NPStream) -> INT32 {
    // TRACE("\n");
    NPERR_GENERIC_ERROR
}

unsafe extern "C" fn NPP_Write(
    instance: NPP,
    stream: *mut NPStream,
    offset: INT32,
    len: INT32,
    buffer: *mut core::ffi::c_void,
) -> INT32 {
    // TRACE("\n");
    NPERR_GENERIC_ERROR
}

unsafe extern "C" fn NPP_StreamAsFile(instance: NPP, stream: *mut NPStream, fname: *const i8) {
    // TRACE("\n");
}

unsafe extern "C" fn NPP_Print(instance: NPP, platformPrint: *mut NPPrint) {
    // FIXME("\n");
}

unsafe extern "C" fn NPP_HandleEvent(instance: NPP, event: *mut core::ffi::c_void) -> INT16 {
    // TRACE("\n");
    (NPERR_GENERIC_ERROR) as i16
}

unsafe extern "C" fn NPP_URLNotify(
    instance: NPP,
    url: *const i8,
    reason: NPReason,
    notifyData: *mut core::ffi::c_void,
) {
    // TRACE("\n");
}

unsafe extern "C" fn NPP_GetValue(
    instance: NPP,
    variable: NPPVariable,
    ret_value: *mut core::ffi::c_void,
) -> NPError {
    // TRACE("\n");
    (NPERR_GENERIC_ERROR) as i16
}

unsafe extern "C" fn NPP_SetValue(
    instance: NPP,
    variable: NPNVariable,
    value: *mut core::ffi::c_void,
) -> NPError {
    // TRACE("\n");
    (NPERR_GENERIC_ERROR) as i16
}

unsafe extern "C" fn NPP_GotFocus(instance: NPP, direction: NPFocusDirection) -> NPBool {
    // FIXME("\n");
    (NPERR_GENERIC_ERROR) as u8
}

unsafe extern "C" fn NPP_LostFocus(instance: NPP) {
    // FIXME("\n");
}

#[no_mangle]
pub unsafe extern "system" fn NP_GetEntryPoints(funcs: *mut NPPluginFuncs) -> NPError {
    (*funcs).version = ((NP_VERSION_MAJOR << 8) | NP_VERSION_MINOR) as UINT16;
    (*funcs).newp = Some(
        NPP_New
            as unsafe extern "C" fn(
                NPMIMEType,
                NPP,
                UINT16,
                INT16,
                *mut *mut ::core::ffi::c_char,
                *mut *mut ::core::ffi::c_char,
                *mut NPSavedData,
            ) -> NPError,
    ) as NPP_NewProcPtr;
    (*funcs).destroy =
        Some(NPP_Destroy as unsafe extern "C" fn(NPP, *mut *mut NPSavedData) -> NPError)
            as NPP_DestroyProcPtr;
    (*funcs).setwindow = Some(NPP_SetWindow as unsafe extern "C" fn(NPP, *mut NPWindow) -> NPError)
        as NPP_SetWindowProcPtr;
    (*funcs).newstream = Some(
        NPP_NewStream
            as unsafe extern "C" fn(NPP, NPMIMEType, *mut NPStream, NPBool, *mut UINT16) -> NPError,
    ) as NPP_NewStreamProcPtr;
    (*funcs).destroystream =
        Some(NPP_DestroyStream as unsafe extern "C" fn(NPP, *mut NPStream, NPReason) -> NPError)
            as NPP_DestroyStreamProcPtr;
    (*funcs).asfile = Some(
        NPP_StreamAsFile
            as unsafe extern "C" fn(NPP, *mut NPStream, *const ::core::ffi::c_char),
    ) as NPP_StreamAsFileProcPtr;
    (*funcs).writeready = Some(NPP_WriteReady as unsafe extern "C" fn(NPP, *mut NPStream) -> INT32)
        as NPP_WriteReadyProcPtr;
    (*funcs).write = Some(
        NPP_Write
            as unsafe extern "C" fn(
                NPP,
                *mut NPStream,
                INT32,
                INT32,
                *mut ::core::ffi::c_void,
            ) -> INT32,
    ) as NPP_WriteProcPtr;
    (*funcs).print =
        Some(NPP_Print as unsafe extern "C" fn(NPP, *mut NPPrint)) as NPP_PrintProcPtr;
    (*funcs).event =
        Some(NPP_HandleEvent as unsafe extern "C" fn(NPP, *mut ::core::ffi::c_void) -> INT16)
            as NPP_HandleEventProcPtr;
    (*funcs).urlnotify = Some(
        NPP_URLNotify
            as unsafe extern "C" fn(
                NPP,
                *const ::core::ffi::c_char,
                NPReason,
                *mut ::core::ffi::c_void,
            ),
    ) as NPP_URLNotifyProcPtr;
    (*funcs).javaClass = core::ptr::null_mut();
    (*funcs).getvalue = Some(
        NPP_GetValue as unsafe extern "C" fn(NPP, NPPVariable, *mut ::core::ffi::c_void) -> NPError,
    ) as NPP_GetValueProcPtr;
    (*funcs).setvalue = Some(
        NPP_SetValue as unsafe extern "C" fn(NPP, NPNVariable, *mut ::core::ffi::c_void) -> NPError,
    ) as NPP_SetValueProcPtr;
    (*funcs).gotfocus = Some(NPP_GotFocus as unsafe extern "C" fn(NPP, NPFocusDirection) -> NPBool)
        as NPP_GotFocusPtr;
    (*funcs).lostfocus = Some(NPP_LostFocus as unsafe extern "C" fn(NPP)) as NPP_LostFocusPtr;

    return NPERR_NO_ERROR as NPError;
}
