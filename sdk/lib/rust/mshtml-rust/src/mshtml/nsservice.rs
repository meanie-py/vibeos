use crate::mshtml::nsembed::nsAString_Finish;
use crate::mshtml::nsembed::nsAString_GetData;
use crate::mshtml::nsembed::nsAString_Init;
use crate::mshtml::nsembed::nsalloc;
use crate::mshtml::htmlwindow::nswindow_to_window;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static NS_PROMPTSERVICE_CONTRACTID: [::core::ffi::c_char; 40] = unsafe {
    ::core::mem::transmute::<[u8; 40], [::core::ffi::c_char; 40]>(
        *b"@mozilla.org/embedcomp/prompt-service;1\0",
    )
};

pub static NS_TOOLTIPTEXTPROVIDER_CONTRACTID: [::core::ffi::c_char; 45] = unsafe {
    ::core::mem::transmute::<[u8; 45], [::core::ffi::c_char; 45]>(
        *b"@mozilla.org/embedcomp/tooltiptextprovider;1\0",
    )
};

pub static NS_TOOLTIPTEXTPROVIDER_CLASSNAME: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"nsTooltipTextProvider\0")
};

static mut NS_PROMPTSERVICE_CID: nsIID = _GUID {
    Data1: 0xa2112d6a as ::core::ffi::c_uint,
    Data2: 0xe28 as ::core::ffi::c_ushort,
    Data3: 0x421f as ::core::ffi::c_ushort,
    Data4: [
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut NS_TOOLTIPTEXTPROVIDER_CID: nsIID = _GUID {
    Data1: 0xb666e3e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x569a as ::core::ffi::c_ushort,
    Data3: 0x462c as ::core::ffi::c_ushort,
    Data4: [
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut nsPromptService: nsIPromptService = unsafe {
    nsIPromptService {
        lpVtbl: &raw const PromptServiceVtbl,
    }
};

static mut nsTooltipTextProvider: nsITooltipTextProvider = unsafe {
    nsITooltipTextProvider {
        lpVtbl: &raw const nsTooltipTextProviderVtbl,
    }
};

static mut nsPromptServiceFactory: nsServiceFactory = unsafe {
    nsServiceFactory {
        nsIFactory_iface: nsIFactory {
            lpVtbl: &raw const nsServiceFactoryVtbl,
        },
        service: &raw const nsPromptService as *mut nsIPromptService as *mut nsISupports,
    }
};

static mut nsTooltipTextFactory: nsServiceFactory = unsafe {
    nsServiceFactory {
        nsIFactory_iface: nsIFactory {
            lpVtbl: &raw const nsServiceFactoryVtbl,
        },
        service: &raw const nsTooltipTextProvider as *mut nsITooltipTextProvider
            as *mut nsISupports,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsServiceFactory {
    pub nsIFactory_iface: nsIFactory,
    pub service: *mut nsISupports,
}

unsafe extern "system" fn nsPromptService_QueryInterface(
    iface: *mut nsIPromptService,
    riid: nsIIDRef,
    result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    *result = core::ptr::null_mut();
    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports) as *const GUID, riid) != false {
        WINE_TRACE!("(IID_nsISupports %p)\n", result);
        *result = iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIPromptService) as *const GUID, riid) != false {
        WINE_TRACE!("(IID_nsIPromptService %p)\n", result);
        *result = iface as *mut ::core::ffi::c_void;
    }
    if !(*result).is_null() {
        return NS_OK;
    }
    WINE_TRACE!("(%s %p)\n", debugstr_guid(riid as *const _GUID), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsPromptService_AddRef(iface: *mut nsIPromptService) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsPromptService_Release(iface: *mut nsIPromptService) -> nsrefcnt {
    1
}

unsafe extern "system" fn nsPromptService_Alert(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
) -> nsresult {
    let mut window: *mut HTMLOuterWindow;
    let mut text: BSTR;

    window = nswindow_to_window(aParent);
    if window.is_null() {
        WARN!("Could not find HTMLWindow for nsIDOMWindow %p\n", aParent);
        return NS_ERROR_UNEXPECTED;
    }

    text = SysAllocString(aText as *const OLECHAR);
    IHTMLWindow2_alert(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface), text);
    SysFreeString(text);

    return NS_OK;
}

unsafe extern "system" fn nsPromptService_AlertCheck(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aCheckMsg: *const PRUnichar,
    aCheckState: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %s %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), debugstr_w(aCheckMsg), aCheckState);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsPromptService_Confirm(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    _retval: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), _retval);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsPromptService_ConfirmCheck(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aCheckMsg: *const PRUnichar,
    aCheckState: *mut cpp_bool,
    _retval: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %s %p %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), debugstr_w(aCheckMsg), aCheckState, _retval);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsPromptService_ConfirmEx(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aButtonFlags: UINT32,
    aButton0Title: *const PRUnichar,
    aButton1Title: *const PRUnichar,
    aButton2Title: *const PRUnichar,
    aCheckMsg: *const PRUnichar,
    aCheckState: *mut cpp_bool,
    _retval: *mut LONG,
) -> nsresult {
    static mut wszContinue: [PRUnichar; 9] = [
        'C' as PRUnichar,
        'o' as PRUnichar,
        'n' as PRUnichar,
        't' as PRUnichar,
        'i' as PRUnichar,
        'n' as PRUnichar,
        'u' as PRUnichar,
        'e' as PRUnichar,
        0,
    ];

    if !aButton0Title.is_null()
        && memcmp(
            aButton0Title as *const core::ffi::c_void,
            core::ptr::addr_of!(wszContinue) as *const PRUnichar as *const core::ffi::c_void,
            core::mem::size_of::<[PRUnichar; 9]>() as usize,
        ) == 0
    {
        *_retval = 0;
    } else if !aButton1Title.is_null()
        && memcmp(
            aButton1Title as *const core::ffi::c_void,
            core::ptr::addr_of!(wszContinue) as *const PRUnichar as *const core::ffi::c_void,
            core::mem::size_of::<[PRUnichar; 9]>() as usize,
        ) == 0
    {
        *_retval = 1;
    } else if !aButton2Title.is_null()
        && memcmp(
            aButton2Title as *const core::ffi::c_void,
            core::ptr::addr_of!(wszContinue) as *const PRUnichar as *const core::ffi::c_void,
            core::mem::size_of::<[PRUnichar; 9]>() as usize,
        ) == 0
    {
        *_retval = 2;
    }

    return NS_OK;
}

unsafe extern "system" fn nsPromptService_Prompt(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aValue: *mut *mut PRUnichar,
    aCheckMsg: *const PRUnichar,
    aCheckState: *mut cpp_bool,
    _retval: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %p %s %p %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), aValue, debugstr_w(aCheckMsg), aCheckState, _retval);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsPromptService_PromptUsernameAndPassword(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aUsername: *mut *mut PRUnichar,
    aPassword: *mut *mut PRUnichar,
    aCheckMsg: *const PRUnichar,
    aCheckState: *mut cpp_bool,
    _retval: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %p %p %s %p %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), aUsername, aPassword, debugstr_w(aCheckMsg), aCheckState, _retval);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsPromptService_PromptPassword(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aPassword: *mut *mut PRUnichar,
    aCheckMsg: *const PRUnichar,
    aCheckState: *mut cpp_bool,
    _retval: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %p %s %p %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), aPassword, debugstr_w(aCheckMsg), aCheckState, _retval);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsPromptService_Select(
    iface: *mut nsIPromptService,
    aParent: *mut nsIDOMWindow,
    aDialogTitle: *const PRUnichar,
    aText: *const PRUnichar,
    aCount: UINT32,
    aSelectList: *mut *const PRUnichar,
    aOutSelection: *mut LONG,
    _retval: *mut cpp_bool,
) -> nsresult {
    // FIXME("(%p %s %s %d %p %p %p)\n", aParent, debugstr_w(aDialogTitle), debugstr_w(aText), aCount, aSelectList, aOutSelection, _retval);
    NS_ERROR_NOT_IMPLEMENTED
}

unsafe extern "system" fn nsTooltipTextProvider_QueryInterface(iface: *mut nsITooltipTextProvider, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    *result = core::ptr::null_mut();
    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsITooltipTextProvider), riid) != false {
        *result = iface as *mut core::ffi::c_void;
    }
    if !(*result).is_null() {
        nsITooltipTextProvider_AddRef(iface);
        return NS_OK;
    }
    WARN!("(%s %p)\n", debugstr_guid(riid), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsTooltipTextProvider_AddRef(
    iface: *mut nsITooltipTextProvider,
) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsTooltipTextProvider_Release(
    iface: *mut nsITooltipTextProvider,
) -> nsrefcnt {
    1
}

unsafe extern "system" fn nsTooltipTextProvider_GetNodeText(
    iface: *mut nsITooltipTextProvider,
    aNode: *mut nsIDOMNode,
    aText: *mut *mut PRUnichar,
    _retval: *mut cpp_bool,
) -> nsresult {
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut node: *mut nsIDOMNode = aNode;
    let mut parent: *mut nsIDOMNode = core::ptr::null_mut();
    let mut title_str: nsAString = core::mem::zeroed();
    let mut title: *const PRUnichar = core::ptr::null();
    let mut nsres: nsresult = 0;

    *aText = core::ptr::null_mut();

    nsAString_Init(core::ptr::addr_of_mut!(title_str), core::ptr::null());

    loop {
        nsres = nsIDOMNode_QueryInterface(
            node,
            core::ptr::addr_of!(IID_nsIDOMHTMLElement),
            core::ptr::addr_of_mut!(nselem) as *mut *mut core::ffi::c_void,
        );
        if NS_SUCCEEDED!(nsres) {
            title = core::ptr::null();

            nsIDOMHTMLElement_GetTitle(nselem, core::ptr::addr_of_mut!(title_str));
            nsIDOMHTMLElement_Release(nselem);

            nsAString_GetData(core::ptr::addr_of_mut!(title_str), core::ptr::addr_of_mut!(title));
            if !title.is_null() && *title != 0 {
                if node != aNode {
                    nsIDOMNode_Release(node);
                }
                break;
            }
        }

        nsres = nsIDOMNode_GetParentNode(node, core::ptr::addr_of_mut!(parent));
        if NS_FAILED!(nsres) {
            parent = core::ptr::null_mut();
        }

        if node != aNode {
            nsIDOMNode_Release(node);
        }
        node = parent;
        if node.is_null() {
            break;
        }
    }

    if !title.is_null() && *title != 0 {
        let size: core::ffi::c_int = ((strlenW(title) + 1)
            * (core::mem::size_of::<PRUnichar>() as core::ffi::c_int) as usize) as i32;

        *aText = nsalloc((size) as size_t) as *mut PRUnichar;
        memcpy(*aText as *mut core::ffi::c_void, title as *const core::ffi::c_void, size as usize);

        *_retval = (TRUE as u8);
    } else {
        *_retval = (FALSE as u8);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(title_str));

    return NS_OK;
}

unsafe extern "C" fn impl_from_nsIFactory(
    iface: *mut nsIFactory,
) -> *mut nsServiceFactory {
    (iface as *mut u8).sub(core::mem::offset_of!(nsServiceFactory, nsIFactory_iface)) as *mut nsServiceFactory
}

unsafe extern "system" fn nsServiceFactory_QueryInterface(iface: *mut nsIFactory, riid: nsIIDRef, result: *mut *mut core::ffi::c_void) -> nsresult {
    let mut This: *mut nsServiceFactory = impl_from_nsIFactory(iface);

    *result = core::ptr::null_mut();

    if IsEqualGUID!(core::ptr::addr_of!(IID_nsISupports), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIFactory_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_nsIFactory), riid) != false {
        *result = core::ptr::addr_of_mut!((*This).nsIFactory_iface) as *mut core::ffi::c_void;
    }

    if !(*result).is_null() {
        return NS_OK;
    }

    WARN!("(%p)->(%s %p)\n", This, debugstr_guid(riid), result);
    return NS_NOINTERFACE;
}

unsafe extern "system" fn nsServiceFactory_AddRef(iface: *mut nsIFactory) -> nsrefcnt {
    2
}

unsafe extern "system" fn nsServiceFactory_Release(iface: *mut nsIFactory) -> nsrefcnt {
    1
}

unsafe extern "system" fn nsServiceFactory_CreateInstance(
    mut iface: *mut nsIFactory,
    mut aOuter: *mut nsISupports,
    mut iid: *const nsIID,
    mut result: *mut *mut ::core::ffi::c_void,
) -> nsresult {
    let mut This: *mut nsServiceFactory = impl_from_nsIFactory(iface);
    WINE_TRACE!("(%p)->(%p %s %p)\n", This, aOuter, debugstr_guid(iid as *const _GUID), result);
    return nsISupports_QueryInterface((*This).service, iid as nsIIDRef, result);
}

unsafe extern "system" fn nsServiceFactory_LockFactory(iface: *mut nsIFactory, lock: cpp_bool) -> nsresult {
    let mut This: *mut nsServiceFactory = impl_from_nsIFactory(iface);
    WARN!("(%p)->(%x)\n", This, lock as core::ffi::c_uint);
    return NS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn register_nsservice(registrar: *mut nsIComponentRegistrar, service_manager: *mut nsIServiceManager) {
    let mut nsres: nsresult = 0;

    nsres = nsIComponentRegistrar_RegisterFactory(registrar, core::ptr::addr_of!(NS_PROMPTSERVICE_CID),
            b"Prompt Service\0" as *const u8 as *const i8, NS_PROMPTSERVICE_CONTRACTID.as_ptr(), core::ptr::addr_of_mut!(nsPromptServiceFactory.nsIFactory_iface));
    if NS_FAILED!(nsres) != 0 {
        ERR!("RegisterFactory failed: %08x\n", nsres);
    }

    nsres = nsIComponentRegistrar_RegisterFactory(registrar, core::ptr::addr_of!(NS_TOOLTIPTEXTPROVIDER_CID),
            NS_TOOLTIPTEXTPROVIDER_CLASSNAME.as_ptr(), NS_TOOLTIPTEXTPROVIDER_CONTRACTID.as_ptr(),
            core::ptr::addr_of_mut!(nsTooltipTextFactory.nsIFactory_iface));
    if NS_FAILED!(nsres) != 0 {
        ERR!("RegisterFactory failed: %08x\n", nsres);
    }
}

// COM vtable tables — generated from nsservice.c by vtbl_gen.py
/// nsservice.c:180 `static const nsIPromptServiceVtbl PromptServiceVtbl`  (slot order: rust:types_amd64.rs)
pub static PromptServiceVtbl: nsIPromptServiceVtbl = nsIPromptServiceVtbl {
    QueryInterface: Some(nsPromptService_QueryInterface),
    AddRef: Some(nsPromptService_AddRef),
    Release: Some(nsPromptService_Release),
    Alert: Some(nsPromptService_Alert),
    AlertCheck: Some(nsPromptService_AlertCheck),
    Confirm: Some(nsPromptService_Confirm),
    ConfirmCheck: Some(nsPromptService_ConfirmCheck),
    ConfirmEx: Some(nsPromptService_ConfirmEx),
    Prompt: Some(nsPromptService_Prompt),
    PromptUsernameAndPassword: Some(nsPromptService_PromptUsernameAndPassword),
    PromptPassword: Some(nsPromptService_PromptPassword),
    Select: Some(nsPromptService_Select),
};

/// nsservice.c:286 `static const nsITooltipTextProviderVtbl nsTooltipTextProviderVtbl`  (slot order: rust:types_amd64.rs)
pub static nsTooltipTextProviderVtbl: nsITooltipTextProviderVtbl = nsITooltipTextProviderVtbl {
    QueryInterface: Some(nsTooltipTextProvider_QueryInterface),
    AddRef: Some(nsTooltipTextProvider_AddRef),
    Release: Some(nsTooltipTextProvider_Release),
    GetNodeText: Some(nsTooltipTextProvider_GetNodeText),
};

/// nsservice.c:354 `static const nsIFactoryVtbl nsServiceFactoryVtbl`  (slot order: rust:types_amd64.rs)
pub static nsServiceFactoryVtbl: nsIFactoryVtbl = nsIFactoryVtbl {
    QueryInterface: Some(nsServiceFactory_QueryInterface),
    AddRef: Some(nsServiceFactory_AddRef),
    Release: Some(nsServiceFactory_Release),
    CreateInstance: Some(nsServiceFactory_CreateInstance),
    LockFactory: Some(nsServiceFactory_LockFactory),
};
