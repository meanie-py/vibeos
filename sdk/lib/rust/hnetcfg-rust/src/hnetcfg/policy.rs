use crate::hnetcfg::profile::NetFwProfile_create;
use crate::hnetcfg::apps::get_typeinfo;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_policy {
    pub INetFwPolicy_iface: INetFwPolicy,
    pub refs: LONG,
}
pub type Pfw_policy = *mut fw_policy;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_policy2 {
    pub INetFwPolicy2_iface: INetFwPolicy2,
    pub fw_policy2_rules: *mut INetFwRules,
    pub refs: LONG,
}
pub type Pfw_policy2 = *mut fw_policy2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_rule {
    pub INetFwRule_iface: INetFwRule,
    pub refs: LONG,
}
pub type Pfw_rule = *mut fw_rule;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_rules {
    pub INetFwRules_iface: INetFwRules,
    pub refs: LONG,
}
pub type Pfw_rules = *mut fw_rules;
unsafe extern "C" fn impl_from_INetFwPolicy(iface: *mut INetFwPolicy) -> *mut fw_policy {
    CONTAINING_RECORD!(iface, fw_policy, INetFwPolicy_iface)
}
unsafe extern "C" fn impl_from_INetFwPolicy2(iface: *mut INetFwPolicy2) -> *mut fw_policy2 {
    CONTAINING_RECORD!(iface, fw_policy2, INetFwPolicy2_iface)
}

unsafe extern "C" fn impl_from_INetFwRule(iface: *mut INetFwRule) -> *mut fw_rule {
    return CONTAINING_RECORD!(iface, fw_rule, INetFwRule_iface);
}

unsafe extern "system" fn netfw_rule_QueryInterface(
    iface: *mut INetFwRule,
    riid: REFIID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = This;

    if IsEqualGUID!(riid, &raw const IID_INetFwRule)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *object = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwRule_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn netfw_rule_AddRef(iface: *mut INetFwRule) -> ULONG {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs) as *mut i32) as ULONG;
}

unsafe extern "system" fn netfw_rule_Release(iface: *mut INetFwRule) -> ULONG {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs));
    if refs == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn netfw_rule_GetTypeInfoCount(
    iface: *mut INetFwRule,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn netfw_rule_GetTypeInfo(
    iface: *mut INetFwRule,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);
    return get_typeinfo(INetFwRule_tid, ppTInfo);
}
unsafe extern "system" fn netfw_rule_GetIDsOfNames(
    iface: *mut INetFwRule,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwRule_tid, &raw mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn netfw_rule_Invoke(
    iface: *mut INetFwRule,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwRule_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*This).INetFwRule_iface) as *mut _,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    hr
}
unsafe extern "system" fn netfw_rule_get_Name(
    iface: *mut INetFwRule,
    name: *mut BSTR,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_Name(iface: *mut INetFwRule, name: BSTR) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    FIXME!("%p, %s\n", This, debugstr_w(name as *const WCHAR));
    S_OK
}

unsafe extern "system" fn netfw_rule_get_Description(
    iface: *mut INetFwRule,
    desc: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    DPRINT1!("netfw_rule_get_Description: %p, %p\n", This, desc);
    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_Description(iface: *mut INetFwRule, desc: BSTR) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = desc;
    S_OK
}

unsafe extern "system" fn netfw_rule_get_ApplicationName(
    iface: *mut INetFwRule,
    app: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}

unsafe extern "system" fn netfw_rule_put_ApplicationName(iface: *mut INetFwRule, app: BSTR) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = (This, app);
    S_OK
}

unsafe extern "system" fn netfw_rule_get_ServiceName(
    iface: *mut INetFwRule,
    service: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_ServiceName(
    iface: *mut INetFwRule,
    service: BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    WINE_FIXME!("%p, %s\n", This, debugstr_w(service as *const WCHAR));
    S_OK
}

unsafe extern "system" fn netfw_rule_get_Protocol(
    iface: *mut INetFwRule,
    protocol: *mut LONG,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    FIXME!("%p, %p\n", This, protocol);
    E_NOTIMPL
}

unsafe extern "system" fn netfw_rule_put_Protocol(
    iface: *mut INetFwRule,
    protocol: LONG,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    S_OK
}
unsafe extern "system" fn netfw_rule_get_LocalPorts(
    iface: *mut INetFwRule,
    ports: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_LocalPorts(
    iface: *mut INetFwRule,
    ports: BSTR,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);

    S_OK
}

unsafe extern "system" fn netfw_rule_get_RemotePorts(
    iface: *mut INetFwRule,
    ports: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}

unsafe extern "system" fn netfw_rule_put_RemotePorts(
    iface: *mut INetFwRule,
    ports: BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = (This, ports);
    S_OK
}

unsafe extern "system" fn netfw_rule_get_LocalAddresses(
    iface: *mut INetFwRule,
    addresses: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn netfw_rule_put_LocalAddresses(
    iface: *mut INetFwRule,
    addresses: BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = (This, addresses);
    S_OK
}
unsafe extern "system" fn netfw_rule_get_RemoteAddresses(
    iface: *mut INetFwRule,
    addresses: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn netfw_rule_put_RemoteAddresses(
    iface: *mut INetFwRule,
    addresses: BSTR,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);
    S_OK;
    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_IcmpTypesAndCodes(
    iface: *mut INetFwRule,
    codes: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_IcmpTypesAndCodes(
    mut iface: *mut INetFwRule,
    mut codes: BSTR,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);
    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_Direction(
    iface: *mut INetFwRule,
    dir: *mut NET_FW_RULE_DIRECTION,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn netfw_rule_put_Direction(
    iface: *mut INetFwRule,
    dir: NET_FW_RULE_DIRECTION,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);

    FIXME!("%p, %u\n", This, dir as u32);
    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_Interfaces(
    iface: *mut INetFwRule,
    interfaces: *mut VARIANT,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}

unsafe extern "system" fn netfw_rule_put_Interfaces(
    iface: *mut INetFwRule,
    interfaces: VARIANT,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);
    FIXME!(
        "%p, %s\n",
        This,
        debugstr_variant(core::ptr::addr_of!(interfaces))
    );
    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_InterfaceTypes(
    iface: *mut INetFwRule,
    types: *mut BSTR,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_InterfaceTypes(iface: *mut INetFwRule, types: BSTR) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_Enabled(
    iface: *mut INetFwRule,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn netfw_rule_put_Enabled(
    iface: *mut INetFwRule,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_Grouping(
    iface: *mut INetFwRule,
    grouping: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = This;
    let _ = grouping;
    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_Grouping(iface: *mut INetFwRule, grouping: BSTR) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);
    S_OK
}

unsafe extern "system" fn netfw_rule_get_Profiles(
    iface: *mut INetFwRule,
    profiles: *mut LONG,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}
unsafe extern "system" fn netfw_rule_put_Profiles(iface: *mut INetFwRule, profiles: LONG) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);
    let _ = profiles;
    S_OK
}
unsafe extern "system" fn netfw_rule_get_EdgeTraversal(
    iface: *mut INetFwRule,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn netfw_rule_put_EdgeTraversal(
    iface: *mut INetFwRule,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut fw_rule = impl_from_INetFwRule(iface);

    return S_OK;
}

unsafe extern "system" fn netfw_rule_get_Action(
    iface: *mut INetFwRule,
    action: *mut NET_FW_ACTION,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    E_NOTIMPL
}

unsafe extern "system" fn netfw_rule_put_Action(
    iface: *mut INetFwRule,
    action: NET_FW_ACTION,
) -> HRESULT {
    let This: *mut fw_rule = impl_from_INetFwRule(iface);

    S_OK
}

#[no_mangle]
pub unsafe extern "C" fn NetFwRule_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p)\n", obj);
    let mut rule: *mut fw_rule = core::ptr::null_mut::<fw_rule>();

    rule = malloc(core::mem::size_of::<fw_rule>() as usize) as *mut fw_rule;
    if rule.is_null() {
        return E_OUTOFMEMORY;
    }

    (*rule).INetFwRule_iface.lpVtbl = &raw const fw_rule_vtbl as *const INetFwRuleVtbl;
    (*rule).refs = 1;

    *obj = &raw mut (*rule).INetFwRule_iface as *mut core::ffi::c_void;

    return S_OK;
}

unsafe extern "C" fn impl_from_INetFwRules(iface: *mut INetFwRules) -> *mut fw_rules {
    return CONTAINING_RECORD!(iface, fw_rules, INetFwRules_iface);
}

unsafe extern "system" fn netfw_rules_QueryInterface(
    iface: *mut INetFwRules,
    riid: REFIID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    if IsEqualGUID!(riid, &IID_INetFwRules)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *object = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwRules_AddRef(iface);
    S_OK
}
unsafe extern "system" fn netfw_rules_AddRef(iface: *mut INetFwRules) -> ULONG {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).refs)) as ULONG;
}

unsafe extern "system" fn netfw_rules_Release(iface: *mut INetFwRules) -> ULONG {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refs));
    if refs == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn netfw_rules_GetTypeInfoCount(
    iface: *mut INetFwRules,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn netfw_rules_GetTypeInfo(
    iface: *mut INetFwRules,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    return get_typeinfo(INetFwRules_tid, ppTInfo);
}
unsafe extern "system" fn netfw_rules_GetIDsOfNames(
    iface: *mut INetFwRules,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwRules_tid, &raw mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn netfw_rules_Invoke(
    iface: *mut INetFwRules,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p %ld %s %ld %d %p %p %p %p\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(INetFwRules_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*This).INetFwRules_iface) as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn netfw_rules_get_Count(
    iface: *mut INetFwRules,
    count: *mut LONG,
) -> HRESULT {
    let mut This: *mut fw_rules = impl_from_INetFwRules(iface);

    if !count.is_null() {
        *count = 0;
    }

    return S_OK;
}
unsafe extern "system" fn netfw_rules_Add(
    iface: *mut INetFwRules,
    rule: *mut INetFwRule,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    return S_OK;
}

unsafe extern "system" fn netfw_rules_Remove(iface: *mut INetFwRules, name: BSTR) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    S_OK
}
unsafe extern "system" fn netfw_rules_Item(
    iface: *mut INetFwRules,
    name: BSTR,
    rule: *mut *mut INetFwRule,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    DPRINT1!("{:p}, {}, {:p}\n", This, debugstr_w(name as *const u16), rule);
    return E_NOTIMPL;
}

unsafe extern "system" fn netfw_rules_get__NewEnum(
    iface: *mut INetFwRules,
    newEnum: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut fw_rules = impl_from_INetFwRules(iface);

    if newEnum.is_null() {
        return E_POINTER;
    }
    *newEnum = core::ptr::null_mut();

    return E_NOTIMPL;
}

unsafe extern "C" fn create_INetFwRules(object: *mut *mut INetFwRules) -> HRESULT {
    TRACE!("(%p)\n", object);
    let mut rules: *mut fw_rules;

    rules = malloc(core::mem::size_of::<fw_rules>()) as *mut fw_rules;
    if rules.is_null() {
        return E_OUTOFMEMORY;
    }

    (*rules).INetFwRules_iface.lpVtbl = &raw const fw_rules_vtbl as *const INetFwRulesVtbl;
    (*rules).refs = 1;

    *object = &raw mut (*rules).INetFwRules_iface;

    return S_OK;
}

unsafe extern "system" fn fw_policy_AddRef(iface: *mut INetFwPolicy) -> ULONG {
    let fw_policy: *mut fw_policy = impl_from_INetFwPolicy(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*fw_policy).refs) as *mut LONG) as ULONG;
}

unsafe extern "system" fn fw_policy_Release(iface: *mut INetFwPolicy) -> ULONG {
    let fw_policy: *mut fw_policy = impl_from_INetFwPolicy(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*fw_policy).refs));
    if refs == 0 {
        free(fw_policy as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn fw_policy_QueryInterface(
    iface: *mut INetFwPolicy,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwPolicy)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwPolicy_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fw_policy_GetTypeInfoCount(iface: *mut INetFwPolicy, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn fw_policy_GetTypeInfo(
    iface: *mut INetFwPolicy,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);

    return get_typeinfo(INetFwPolicy_tid, ppTInfo);
}
unsafe extern "system" fn fw_policy_GetIDsOfNames(
    iface: *mut INetFwPolicy,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwPolicy_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn fw_policy_Invoke(
    iface: *mut INetFwPolicy,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwPolicy_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*This).INetFwPolicy_iface) as PVOID,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn fw_policy_get_CurrentProfile(
    iface: *mut INetFwPolicy,
    profile: *mut *mut INetFwProfile,
) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);

    return NetFwProfile_create(core::ptr::null_mut(), profile as *mut LPVOID);
}

unsafe extern "system" fn fw_policy_GetProfileByType(
    iface: *mut INetFwPolicy,
    profileType: NET_FW_PROFILE_TYPE,
    profile: *mut *mut INetFwProfile,
) -> HRESULT {
    let This: *mut fw_policy = impl_from_INetFwPolicy(iface);

    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn NetFwPolicy_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fp: *mut fw_policy;

    fp = malloc(core::mem::size_of::<fw_policy>() as usize) as *mut fw_policy;
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwPolicy_iface.lpVtbl = &raw const fw_policy_vtbl as *const INetFwPolicyVtbl;
    (*fp).refs = 1;

    *ppObj = &raw mut (*fp).INetFwPolicy_iface as LPVOID;

    return S_OK;
}

unsafe extern "system" fn fwpolicy2_QueryInterface(iface: *mut INetFwPolicy2, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    if IsEqualGUID!(riid, &IID_INetFwPolicy2 as *const _ as *const GUID) != false
        || IsEqualGUID!(riid, &IID_IDispatch as *const _ as *const GUID) != false
        || IsEqualGUID!(riid, &IID_IUnknown as *const _ as *const GUID) != false
    {
        *out = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &IID_INetFwRules as *const _ as *const GUID) != false {
        return E_NOINTERFACE;
    } else {
        return E_NOINTERFACE;
    }
    INetFwPolicy2_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fwpolicy2_AddRef(iface: *mut INetFwPolicy2) -> ULONG {
    let fw_policy: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*fw_policy).refs)) as ULONG;
}

unsafe extern "system" fn fwpolicy2_Release(iface: *mut INetFwPolicy2) -> ULONG {
    let fw_policy: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_policy).refs as *mut LONG) as LONG;
    if refs == 0 {
        INetFwRules_Release((*fw_policy).fw_policy2_rules);
        free(fw_policy as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn fwpolicy2_GetTypeInfoCount(iface: *mut INetFwPolicy2, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn fwpolicy2_GetTypeInfo(iface: *mut INetFwPolicy2, iTInfo: UINT, lcid: LCID, info: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return get_typeinfo(INetFwPolicy2_tid, info);
}

unsafe extern "system" fn fwpolicy2_GetIDsOfNames(iface: *mut INetFwPolicy2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwPolicy2_tid, &mut typeinfo);
    if 0 <= hr {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    hr
}

unsafe extern "system" fn fwpolicy2_Invoke(
    iface: *mut INetFwPolicy2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwPolicy2_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            &raw mut (*This).INetFwPolicy2_iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn fwpolicy2_get_CurrentProfileTypes(
    iface: *mut INetFwPolicy2,
    profile: *mut LONG,
) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fwpolicy2_get_FirewallEnabled(
    iface: *mut INetFwPolicy2,
    profileType: NET_FW_PROFILE_TYPE2,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_put_FirewallEnabled(
    iface: *mut INetFwPolicy2,
    profileType: NET_FW_PROFILE_TYPE2,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_get_ExcludedInterfaces(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, interfaces: *mut VARIANT) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    E_NOTIMPL
}
unsafe extern "system" fn fwpolicy2_put_ExcludedInterfaces(
    iface: *mut INetFwPolicy2,
    profileType: NET_FW_PROFILE_TYPE2,
    interfaces: VARIANT,
) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_get_BlockAllInboundTraffic(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, block: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn fwpolicy2_put_BlockAllInboundTraffic(
    mut iface: *mut INetFwPolicy2,
    mut profileType: NET_FW_PROFILE_TYPE2,
    mut block: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_get_NotificationsDisabled(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, disabled: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    FIXME!("%p %d %p\n", This, profileType as u32, disabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_put_NotificationsDisabled(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, disabled: VARIANT_BOOL) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_get_UnicastResponsesToMulticastBroadcastDisabled(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, disabled: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let _ = (This, profileType, disabled);
    E_NOTIMPL
}
unsafe extern "system" fn fwpolicy2_put_UnicastResponsesToMulticastBroadcastDisabled(
    iface: *mut INetFwPolicy2,
    profileType: NET_FW_PROFILE_TYPE2,
    disabled: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let _ = (profileType, disabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_get_Rules(iface: *mut INetFwPolicy2, rules: *mut *mut INetFwRules) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    if rules.is_null() {
        return E_POINTER;
    }

    *rules = (*This).fw_policy2_rules;
    INetFwRules_AddRef((*This).fw_policy2_rules);

    return S_OK;
}
unsafe extern "system" fn fwpolicy2_get_ServiceRestriction(
    iface: *mut INetFwPolicy2,
    ServiceRestriction: *mut *mut INetFwServiceRestriction,
) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fwpolicy2_EnableRuleGroup(iface: *mut INetFwPolicy2, bitmask: LONG, group: BSTR, enable: VARIANT_BOOL) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    FIXME!("%p %ld %s %d\n", This, bitmask, debugstr_w(group as *const WCHAR), enable as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_IsRuleGroupEnabled(
    iface: *mut INetFwPolicy2,
    bitmask: LONG,
    group: BSTR,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let _ = (This, bitmask, group, enabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_RestoreLocalFirewallDefaults(iface: *mut INetFwPolicy2) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    DPRINT1!("hnetcfg: fwpolicy2_RestoreLocalFirewallDefaults %p\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn fwpolicy2_get_DefaultInboundAction(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, action: *mut NET_FW_ACTION) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);

    DPRINT1!("{:p} {} {:p}\n", This, profileType as u32, action);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_put_DefaultInboundAction(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, action: NET_FW_ACTION) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    E_NOTIMPL
}

unsafe extern "system" fn fwpolicy2_get_DefaultOutboundAction(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, action: *mut NET_FW_ACTION) -> HRESULT {
    let This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_put_DefaultOutboundAction(iface: *mut INetFwPolicy2, profileType: NET_FW_PROFILE_TYPE2, action: NET_FW_ACTION) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    FIXME!("%p %d %d\n", This, profileType as u32, action as u32);
    return E_NOTIMPL;
}

unsafe extern "system" fn fwpolicy2_get_IsRuleGroupCurrentlyEnabled(iface: *mut INetFwPolicy2, group: BSTR, enabled: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    DPRINT1!("{:p} {} {:p}\n", This, debugstr_w(group as *const WCHAR), enabled);
    return E_NOTIMPL;
}
unsafe extern "system" fn fwpolicy2_get_LocalPolicyModifyState(iface: *mut INetFwPolicy2, modifyState: *mut NET_FW_MODIFY_STATE) -> HRESULT {
    let mut This: *mut fw_policy2 = impl_from_INetFwPolicy2(iface);
    let _ = modifyState;
    let _ = This;
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "C" fn NetFwPolicy2_create(outer: *mut IUnknown, obj: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p,%p)\n", outer, obj);
    let mut fp: *mut fw_policy2 = core::ptr::null_mut();

    fp = (malloc(core::mem::size_of::<fw_policy2>())).cast();
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwPolicy2_iface.lpVtbl = &fw_policy2_vtbl as *const _ as *mut _;
    (*fp).refs = 1;

    *obj = (&mut (*fp).INetFwPolicy2_iface as *mut _ as *mut LPVOID).cast();

    if create_INetFwRules(&mut (*fp).fw_policy2_rules) < 0 {
        free(fp as *mut _);
        return E_OUTOFMEMORY;
    }

    return S_OK;
}

// COM vtable tables — generated from policy.c by vtbl_gen.py
/// policy.c:547 `static const INetFwRuleVtbl fw_rule_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_rule_vtbl: INetFwRuleVtbl = INetFwRuleVtbl {
    QueryInterface: Some(netfw_rule_QueryInterface),
    AddRef: Some(netfw_rule_AddRef),
    Release: Some(netfw_rule_Release),
    GetTypeInfoCount: Some(netfw_rule_GetTypeInfoCount),
    GetTypeInfo: Some(netfw_rule_GetTypeInfo),
    GetIDsOfNames: Some(netfw_rule_GetIDsOfNames),
    Invoke: Some(netfw_rule_Invoke),
    get_Name: Some(netfw_rule_get_Name),
    put_Name: Some(netfw_rule_put_Name),
    get_Description: Some(netfw_rule_get_Description),
    put_Description: Some(netfw_rule_put_Description),
    get_ApplicationName: Some(netfw_rule_get_ApplicationName),
    put_ApplicationName: Some(netfw_rule_put_ApplicationName),
    get_ServiceName: Some(netfw_rule_get_ServiceName),
    put_ServiceName: Some(netfw_rule_put_ServiceName),
    get_Protocol: Some(netfw_rule_get_Protocol),
    put_Protocol: Some(netfw_rule_put_Protocol),
    get_LocalPorts: Some(netfw_rule_get_LocalPorts),
    put_LocalPorts: Some(netfw_rule_put_LocalPorts),
    get_RemotePorts: Some(netfw_rule_get_RemotePorts),
    put_RemotePorts: Some(netfw_rule_put_RemotePorts),
    get_LocalAddresses: Some(netfw_rule_get_LocalAddresses),
    put_LocalAddresses: Some(netfw_rule_put_LocalAddresses),
    get_RemoteAddresses: Some(netfw_rule_get_RemoteAddresses),
    put_RemoteAddresses: Some(netfw_rule_put_RemoteAddresses),
    get_IcmpTypesAndCodes: Some(netfw_rule_get_IcmpTypesAndCodes),
    put_IcmpTypesAndCodes: Some(netfw_rule_put_IcmpTypesAndCodes),
    get_Direction: Some(netfw_rule_get_Direction),
    put_Direction: Some(netfw_rule_put_Direction),
    get_Interfaces: Some(netfw_rule_get_Interfaces),
    put_Interfaces: Some(netfw_rule_put_Interfaces),
    get_InterfaceTypes: Some(netfw_rule_get_InterfaceTypes),
    put_InterfaceTypes: Some(netfw_rule_put_InterfaceTypes),
    get_Enabled: Some(netfw_rule_get_Enabled),
    put_Enabled: Some(netfw_rule_put_Enabled),
    get_Grouping: Some(netfw_rule_get_Grouping),
    put_Grouping: Some(netfw_rule_put_Grouping),
    get_Profiles: Some(netfw_rule_get_Profiles),
    put_Profiles: Some(netfw_rule_put_Profiles),
    get_EdgeTraversal: Some(netfw_rule_get_EdgeTraversal),
    put_EdgeTraversal: Some(netfw_rule_put_EdgeTraversal),
    get_Action: Some(netfw_rule_get_Action),
    put_Action: Some(netfw_rule_put_Action),
};

/// policy.c:800 `static const INetFwRulesVtbl fw_rules_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_rules_vtbl: INetFwRulesVtbl = INetFwRulesVtbl {
    QueryInterface: Some(netfw_rules_QueryInterface),
    AddRef: Some(netfw_rules_AddRef),
    Release: Some(netfw_rules_Release),
    GetTypeInfoCount: Some(netfw_rules_GetTypeInfoCount),
    GetTypeInfo: Some(netfw_rules_GetTypeInfo),
    GetIDsOfNames: Some(netfw_rules_GetIDsOfNames),
    Invoke: Some(netfw_rules_Invoke),
    get_Count: Some(netfw_rules_get_Count),
    Add: Some(netfw_rules_Add),
    Remove: Some(netfw_rules_Remove),
    Item: Some(netfw_rules_Item),
    get__NewEnum: Some(netfw_rules_get__NewEnum),
};

/// policy.c:973 `static const INetFwPolicyVtbl fw_policy_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_policy_vtbl: INetFwPolicyVtbl = INetFwPolicyVtbl {
    QueryInterface: Some(fw_policy_QueryInterface),
    AddRef: Some(fw_policy_AddRef),
    Release: Some(fw_policy_Release),
    GetTypeInfoCount: Some(fw_policy_GetTypeInfoCount),
    GetTypeInfo: Some(fw_policy_GetTypeInfo),
    GetIDsOfNames: Some(fw_policy_GetIDsOfNames),
    Invoke: Some(fw_policy_Invoke),
    get_CurrentProfile: Some(fw_policy_get_CurrentProfile),
    GetProfileByType: Some(fw_policy_GetProfileByType),
};

/// policy.c:1286 `static const INetFwPolicy2Vtbl fw_policy2_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_policy2_vtbl: INetFwPolicy2Vtbl = INetFwPolicy2Vtbl {
    QueryInterface: Some(fwpolicy2_QueryInterface),
    AddRef: Some(fwpolicy2_AddRef),
    Release: Some(fwpolicy2_Release),
    GetTypeInfoCount: Some(fwpolicy2_GetTypeInfoCount),
    GetTypeInfo: Some(fwpolicy2_GetTypeInfo),
    GetIDsOfNames: Some(fwpolicy2_GetIDsOfNames),
    Invoke: Some(fwpolicy2_Invoke),
    get_CurrentProfileTypes: Some(fwpolicy2_get_CurrentProfileTypes),
    get_FirewallEnabled: Some(fwpolicy2_get_FirewallEnabled),
    put_FirewallEnabled: Some(fwpolicy2_put_FirewallEnabled),
    get_ExcludedInterfaces: Some(fwpolicy2_get_ExcludedInterfaces),
    put_ExcludedInterfaces: Some(fwpolicy2_put_ExcludedInterfaces),
    get_BlockAllInboundTraffic: Some(fwpolicy2_get_BlockAllInboundTraffic),
    put_BlockAllInboundTraffic: Some(fwpolicy2_put_BlockAllInboundTraffic),
    get_NotificationsDisabled: Some(fwpolicy2_get_NotificationsDisabled),
    put_NotificationsDisabled: Some(fwpolicy2_put_NotificationsDisabled),
    get_UnicastResponsesToMulticastBroadcastDisabled: Some(fwpolicy2_get_UnicastResponsesToMulticastBroadcastDisabled),
    put_UnicastResponsesToMulticastBroadcastDisabled: Some(fwpolicy2_put_UnicastResponsesToMulticastBroadcastDisabled),
    get_Rules: Some(fwpolicy2_get_Rules),
    get_ServiceRestriction: Some(fwpolicy2_get_ServiceRestriction),
    EnableRuleGroup: Some(fwpolicy2_EnableRuleGroup),
    IsRuleGroupEnabled: Some(fwpolicy2_IsRuleGroupEnabled),
    RestoreLocalFirewallDefaults: Some(fwpolicy2_RestoreLocalFirewallDefaults),
    get_DefaultInboundAction: Some(fwpolicy2_get_DefaultInboundAction),
    put_DefaultInboundAction: Some(fwpolicy2_put_DefaultInboundAction),
    get_DefaultOutboundAction: Some(fwpolicy2_get_DefaultOutboundAction),
    put_DefaultOutboundAction: Some(fwpolicy2_put_DefaultOutboundAction),
    get_IsRuleGroupCurrentlyEnabled: Some(fwpolicy2_get_IsRuleGroupCurrentlyEnabled),
    get_LocalPolicyModifyState: Some(fwpolicy2_get_LocalPolicyModifyState),
};
