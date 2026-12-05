use crate::wbemprox::class::create_signature;
use crate::wbemprox::query::set_variant;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_3F97C608C8F2: [u16; 6] = [0x0047u16, 0x0065, 0x0074, 0x0053, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_4A09E0F2FFA1: [u16; 17] = [
    0x005Fu16, 0x005F, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0053, 0x0065,
    0x0063, 0x0075, 0x0072, 0x0069, 0x0074, 0x0079, 0x0000,
];
pub static RUSTCONV_WSTR_81E1EEE0564E: [u16; 3] = [0x0053u16, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_AC20A36FAE3A: [u16; 12] = [
    0x0052u16, 0x0065, 0x0074, 0x0075, 0x0072, 0x006E, 0x0056, 0x0061, 0x006C, 0x0075,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_DD77CFA1B632: [u16; 6] = [0x0053u16, 0x0065, 0x0074, 0x0053, 0x0044, 0x0000];

use core::ffi::c_void;

unsafe extern "C" fn to_byte_array(
    mut data: *mut ::core::ffi::c_void,
    mut size: DWORD,
    mut var: *mut VARIANT,
) -> HRESULT {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
    let mut sadata: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    sa = SafeArrayCreateVector(
        VT_UI1 as VARTYPE,
        0 as LONG,
        size as ULONG,
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = SafeArrayAccessData(sa, core::ptr::addr_of_mut!(sadata));

    if hr >= 0 {
        memcpy(sadata, data, size as usize);

        SafeArrayUnaccessData(sa);
    } else {
        SafeArrayDestroy(sa);
        return hr;
    }

    set_variant(
        (VT_UI1 | (VT_ARRAY as i32)) as VARTYPE,
        0 as LONGLONG,
        sa as *mut ::core::ffi::c_void,
        var,
    );
    return S_OK;
}

unsafe extern "C" fn get_sd(sd: *mut *mut _SECURITY_DESCRIPTOR, size: *mut DWORD) -> HRESULT {
    let mut sid_admin_buffer: [BYTE; (SECURITY_MAX_SID_SIZE as _)] = [0; (SECURITY_MAX_SID_SIZE as _)];
    let mut sid_admin: *mut SID = core::ptr::addr_of_mut!(sid_admin_buffer) as *mut BYTE as *mut SID;
    let mut sid_network_buffer: [BYTE; (SECURITY_MAX_SID_SIZE as _)] = [0; (SECURITY_MAX_SID_SIZE as _)];
    let mut sid_network: *mut SID = core::ptr::addr_of_mut!(sid_network_buffer) as *mut BYTE as *mut SID;
    let mut sid_local_buffer: [BYTE; (SECURITY_MAX_SID_SIZE as _)] = [0; (SECURITY_MAX_SID_SIZE as _)];
    let mut sid_local: *mut SID = core::ptr::addr_of_mut!(sid_local_buffer) as *mut BYTE as *mut SID;
    let mut sid_users_buffer: [BYTE; (SECURITY_MAX_SID_SIZE as _)] = [0; (SECURITY_MAX_SID_SIZE as _)];
    let mut sid_users: *mut SID = core::ptr::addr_of_mut!(sid_users_buffer) as *mut BYTE as *mut SID;
    let mut acl_buffer: [BYTE; core::mem::size_of::<ACL>() + 4 * (core::mem::size_of::<ACCESS_ALLOWED_ACE>() - core::mem::size_of::<DWORD>() + (SECURITY_MAX_SID_SIZE as usize))] = [0; core::mem::size_of::<ACL>() + 4 * (core::mem::size_of::<ACCESS_ALLOWED_ACE>() - core::mem::size_of::<DWORD>() + (SECURITY_MAX_SID_SIZE as usize))];
    let mut acl: *mut ACL = core::ptr::addr_of_mut!(acl_buffer) as *mut BYTE as *mut ACL;
    let mut sid_size: DWORD;
    let mut absolute_sd: _SECURITY_DESCRIPTOR = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    sid_size = core::mem::size_of::<[BYTE; (SECURITY_MAX_SID_SIZE as _)]>() as DWORD;
    CreateWellKnownSid(WinBuiltinAdministratorsSid, core::ptr::null_mut(), (sid_admin).cast(), core::ptr::addr_of_mut!(sid_size));

    sid_size = core::mem::size_of::<[BYTE; (SECURITY_MAX_SID_SIZE as _)]>() as DWORD;
    CreateWellKnownSid(WinNetworkServiceSid, core::ptr::null_mut(), (sid_network).cast(), core::ptr::addr_of_mut!(sid_size));

    sid_size = core::mem::size_of::<[BYTE; (SECURITY_MAX_SID_SIZE as _)]>() as DWORD;
    CreateWellKnownSid(WinLocalServiceSid, core::ptr::null_mut(), (sid_local).cast(), core::ptr::addr_of_mut!(sid_size));

    sid_size = core::mem::size_of::<[BYTE; (SECURITY_MAX_SID_SIZE as _)]>() as DWORD;
    CreateWellKnownSid(WinAuthenticatedUserSid, core::ptr::null_mut(), (sid_users).cast(), core::ptr::addr_of_mut!(sid_size));

    InitializeAcl(acl, core::mem::size_of_val(&acl_buffer) as DWORD, ACL_REVISION);

    AddAccessAllowedAceEx(
        acl,
        ACL_REVISION,
        (CONTAINER_INHERIT_ACE | INHERITED_ACE) as DWORD,
        (ADS_RIGHT_DS_CREATE_CHILD | ADS_RIGHT_DS_DELETE_CHILD | ADS_RIGHT_ACTRL_DS_LIST | ADS_RIGHT_DS_SELF |
            ADS_RIGHT_DS_READ_PROP | ADS_RIGHT_DS_WRITE_PROP | READ_CONTROL | WRITE_DAC) as DWORD,
        sid_admin as PSID,
    );

    AddAccessAllowedAceEx(
        acl,
        ACL_REVISION,
        (CONTAINER_INHERIT_ACE | INHERITED_ACE) as DWORD,
        (ADS_RIGHT_DS_CREATE_CHILD | ADS_RIGHT_DS_DELETE_CHILD | ADS_RIGHT_DS_READ_PROP) as DWORD,
        sid_network as PSID,
    );

    AddAccessAllowedAceEx(
        acl,
        ACL_REVISION,
        (CONTAINER_INHERIT_ACE | INHERITED_ACE) as DWORD,
        (ADS_RIGHT_DS_CREATE_CHILD | ADS_RIGHT_DS_DELETE_CHILD | ADS_RIGHT_DS_READ_PROP) as DWORD,
        sid_local as PSID,
    );

    AddAccessAllowedAceEx(
        acl,
        ACL_REVISION,
        (CONTAINER_INHERIT_ACE | INHERITED_ACE) as DWORD,
        (ADS_RIGHT_DS_CREATE_CHILD | ADS_RIGHT_DS_DELETE_CHILD | ADS_RIGHT_DS_READ_PROP) as DWORD,
        sid_users as PSID,
    );

    InitializeSecurityDescriptor(core::ptr::addr_of_mut!(absolute_sd) as PSECURITY_DESCRIPTOR, SECURITY_DESCRIPTOR_REVISION as DWORD);

    SetSecurityDescriptorOwner(core::ptr::addr_of_mut!(absolute_sd) as PSECURITY_DESCRIPTOR, sid_admin as PSID, (TRUE) as BOOL);
    SetSecurityDescriptorGroup(core::ptr::addr_of_mut!(absolute_sd) as PSECURITY_DESCRIPTOR, sid_admin as PSID, (TRUE) as BOOL);
    SetSecurityDescriptorDacl(core::ptr::addr_of_mut!(absolute_sd) as PSECURITY_DESCRIPTOR, (TRUE) as BOOL, acl as PACL, (TRUE) as BOOL);

    *size = GetSecurityDescriptorLength(core::ptr::addr_of_mut!(absolute_sd) as PSECURITY_DESCRIPTOR);

    *sd = malloc(*size as usize) as *mut _SECURITY_DESCRIPTOR;
    if (*sd).is_null() {
        hr = E_OUTOFMEMORY;
    }

    if hr >= 0 {
        if MakeSelfRelativeSD(
            core::ptr::addr_of_mut!(absolute_sd) as PSECURITY_DESCRIPTOR,
            *sd as PSECURITY_DESCRIPTOR,
            size as PDWORD,
        ) == 0
        {
            free(*sd as *mut core::ffi::c_void);
            *sd = core::ptr::null_mut::<_SECURITY_DESCRIPTOR>();
            hr = E_FAIL;
        }
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn security_get_sd(mut obj: *mut IWbemClassObject, mut context: *mut IWbemContext, mut in_0: *mut IWbemClassObject, mut out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut var_sd: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut retval: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut hr: HRESULT = 0;
    let mut ret: HRESULT = 0;
    let mut sd: *mut _SECURITY_DESCRIPTOR = core::ptr::null_mut::<_SECURITY_DESCRIPTOR>();
    let mut sd_size: DWORD = 0;
    WINE_TRACE!("%p, %p, %p, %p\n", obj, context, in_0, out);

    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_4A09E0F2FFA1.as_ptr(),
        RUSTCONV_WSTR_3F97C608C8F2.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );

    if hr >= 0 {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );

        IWbemClassObject_Release(sig);
    }

    if hr >= 0 {
        ret = get_sd(
            core::ptr::addr_of_mut!(sd),
            core::ptr::addr_of_mut!(sd_size),
        );

        if ret >= 0 {
            VariantInit(core::ptr::addr_of_mut!(var_sd));

            hr = to_byte_array(
                sd as *mut core::ffi::c_void,
                sd_size,
                core::ptr::addr_of_mut!(var_sd),
            );

            if hr >= 0 {
                hr = IWbemClassObject_Put(
                    out_params,
                    RUSTCONV_WSTR_81E1EEE0564E.as_ptr(),
                    0,
                    core::ptr::addr_of_mut!(var_sd),
                    (CIM_UINT8 | CIM_FLAG_ARRAY) as CIMTYPE,
                );
            }

            free(sd as *mut core::ffi::c_void);
            VariantClear(core::ptr::addr_of_mut!(var_sd));
        }

        if hr >= 0 {
            set_variant(
                (VT_UI4) as VARTYPE,
                ret as LONGLONG,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(retval),
            );
            hr = IWbemClassObject_Put(
                out_params,
                RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
                0,
                core::ptr::addr_of_mut!(retval),
                (CIM_UINT32) as CIMTYPE,
            );
        }

        if hr >= 0 && !out.is_null() {
            *out = out_params;
            IWbemClassObject_AddRef(out_params);
        }

        IWbemClassObject_Release(out_params);
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn security_set_sd(mut obj: *mut IWbemClassObject, mut context: *mut IWbemContext, mut in_0: *mut IWbemClassObject, mut out: *mut *mut IWbemClassObject) -> HRESULT {
    let mut retval: VARIANT = core::mem::zeroed();
    let mut sig: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut out_params: *mut IWbemClassObject = core::ptr::null_mut::<IWbemClassObject>();
    let mut hr: HRESULT = 0;
    WINE_FIXME!("stub\n");
    hr = create_signature(
        WBEMPROX_NAMESPACE_CIMV2,
        RUSTCONV_WSTR_4A09E0F2FFA1.as_ptr(),
        RUSTCONV_WSTR_DD77CFA1B632.as_ptr(),
        PARAM_OUT,
        core::ptr::addr_of_mut!(sig),
    );

    if hr >= 0 {
        hr = IWbemClassObject_SpawnInstance(
            sig,
            0,
            core::ptr::addr_of_mut!(out_params),
        );

        IWbemClassObject_Release(sig);
    }

    if hr >= 0 {
        set_variant(
            (VT_UI4) as VARTYPE,
            (S_OK) as LONGLONG,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(retval),
        );
        hr = IWbemClassObject_Put(
            out_params,
            RUSTCONV_WSTR_AC20A36FAE3A.as_ptr(),
            0,
            core::ptr::addr_of_mut!(retval),
            (CIM_UINT32) as CIMTYPE,
        );

        if hr >= 0 && !out.is_null() {
            *out = out_params;
            IWbemClassObject_AddRef(out_params);
        }

        IWbemClassObject_Release(out_params);
    }

    return hr;
}
