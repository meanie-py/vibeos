use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: no Rust equivalent (preprocessor only)
// WINE_DEFAULT_DEBUG_CHANNEL(scrrun): debug channel declaration, no Rust item emitted

pub const BUCKET_COUNT: usize = 509;

pub const DICT_HASH_MOD: i32 = 1201;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct keyitem_pair {
    pub entry: list,
    pub bucket: list,
    pub hash: DWORD,
    pub key: VARIANT,
    pub item: VARIANT,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dictionary {
    pub classinfo: provideclassinfo,
    pub IDictionary_iface: IDictionary,
    pub ref_: LONG,

    pub method: CompareMethod,
    pub count: LONG,
    pub pairs: list,
    pub buckets: [list; BUCKET_COUNT],
    pub notifier: list,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dictionary_enum {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub ref_: LONG,

    pub dict: *mut dictionary,
    pub cur: *mut list,
    pub notify: list,
}
unsafe extern "C" fn impl_from_IDictionary(mut iface: *mut IDictionary) -> *mut dictionary {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dictionary, IDictionary_iface)) as *mut dictionary;
}

unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut dictionary_enum {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dictionary_enum, IEnumVARIANT_iface)) as *mut dictionary_enum;
}

unsafe extern "C" fn get_bucket_head(dict: *mut dictionary, hash: DWORD) -> *mut list {
    return (core::ptr::addr_of_mut!((*dict).buckets) as *mut list)
        .offset((hash % (BUCKET_COUNT as DWORD)) as isize) as *mut list;
}

unsafe extern "C" fn is_string_key(key: *const VARIANT) -> BOOL {
    return (V_VT!(key) == (VT_BSTR as u16)) as BOOL;
}

unsafe extern "C" fn is_ptr_key(key: *const VARIANT) -> BOOL {
    if V_VT!(key) == (VT_UNKNOWN as u16) || V_VT!(key) == (VT_DISPATCH as u16) {
        return 1;
    } else {
        return 0;
    }
}

unsafe extern "C" fn is_numeric_key(key: *const VARIANT) -> BOOL {
    let vt = V_VT!(key);
    if vt == (VT_UI1 as u16)
        || vt == (VT_I2 as u16)
        || vt == (VT_I4 as u16)
        || vt == (VT_DATE as u16)
        || vt == (VT_R4 as u16)
        || vt == (VT_R8 as u16)
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_key_strptr(key: *const VARIANT) -> *mut WCHAR {
    if V_VT!(key) == (VT_BSTR as u16) {
        return V_BSTR!(key);
    }
    if !V_BSTRREF!(key).is_null() {
        return *V_BSTRREF!(key);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn strcmp_key(dict: *const dictionary, key1: *const VARIANT, key2: *const VARIANT) -> i32 {
    let mut str1: *const WCHAR = core::ptr::null();
    let mut str2: *const WCHAR = core::ptr::null();
    str1 = get_key_strptr(key1);
    str2 = get_key_strptr(key2);
    return if (*dict).method as i32 == BinaryCompare as i32 {
        wcscmp(str1, str2)
    } else {
        wcsicmp(str1, str2)
    };
}

unsafe extern "C" fn numeric_key_eq(key1: *const VARIANT, key2: *const VARIANT) -> BOOL {
    let mut v1: VARIANT = core::mem::zeroed();
    let mut v2: VARIANT = core::mem::zeroed();

    VariantInit(core::ptr::addr_of_mut!(v1));
    if (VariantChangeType(
        core::ptr::addr_of_mut!(v1),
        key1,
        0 as USHORT,
        VT_R4 as VARTYPE,
    )) < 0 as HRESULT
    {
        return FALSE as BOOL;
    }

    VariantInit(core::ptr::addr_of_mut!(v2));
    if (VariantChangeType(
        core::ptr::addr_of_mut!(v2),
        key2,
        0 as USHORT,
        VT_R4 as VARTYPE,
    )) < 0 as HRESULT
    {
        return FALSE as BOOL;
    }

    return (V_R4!(core::ptr::addr_of_mut!(v1)) == V_R4!(core::ptr::addr_of_mut!(v2))) as BOOL;
}

unsafe extern "C" fn is_matching_key(dict: *const dictionary, pair: *const keyitem_pair, key: *const VARIANT, hash: DWORD) -> BOOL {
    if is_string_key(key) != is_string_key(&raw const (*pair).key) {
        return (FALSE) as BOOL;
    } else if is_string_key(key) != 0 && is_string_key(&raw const (*pair).key) != 0 {
        return (hash == (*pair).hash && strcmp_key(dict, key, &raw const (*pair).key) == 0) as BOOL;
    } else if is_ptr_key(key) != is_ptr_key(&raw const (*pair).key) {
        return (FALSE) as BOOL;
    } else if is_ptr_key(key) != 0 && is_ptr_key(&raw const (*pair).key) != 0 {
        return (hash == (*pair).hash && V_UNKNOWN!(key) == V_UNKNOWN!(&raw const (*pair).key)) as BOOL;
    } else if is_numeric_key(key) != is_numeric_key(&raw const (*pair).key) {
        return (FALSE) as BOOL;
    } else if is_numeric_key(key) != 0 && is_numeric_key(&raw const (*pair).key) != 0 {
        return (hash == (*pair).hash && numeric_key_eq(key, &raw const (*pair).key) != 0) as BOOL;
    } else if V_VT!(&raw const (*pair).key) == (VT_EMPTY as u16) || V_VT!(&raw const (*pair).key) == (VT_NULL as u16) {
        return (V_VT!(&raw const (*pair).key) == V_VT!(key)) as BOOL;
    } else {
        WARN!("Unexpected key type %#x.\n", V_VT!(key) as ::core::ffi::c_uint);
        return (FALSE) as BOOL;
    }
}

unsafe extern "C" fn get_keyitem_pair(mut dict: *mut dictionary, mut key: *mut VARIANT) -> *mut keyitem_pair {
    let mut pair: *mut keyitem_pair = core::ptr::null_mut();
    let mut head: *mut list = core::ptr::null_mut();
    let mut entry: *mut list = core::ptr::null_mut();
    let mut hash: VARIANT = core::mem::zeroed();
    let mut v: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    hr = IDictionary_get_HashVal(&raw mut (*dict).IDictionary_iface, key, &raw mut hash);
    if hr < 0 {
        return core::ptr::null_mut();
    }

    head = get_bucket_head(dict, V_I4!(&raw mut hash) as DWORD);
    if (*head).next.is_null() || list_empty(head) != 0 {
        return core::ptr::null_mut();
    }

    VariantInit(&raw mut v);
    if VariantCopyInd(&raw mut v, key) < 0 {
        return core::ptr::null_mut();
    }

    entry = list_head(head);
    loop {
        // LIST_ENTRY!(entry, struct keyitem_pair, bucket)
        pair = (entry as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(keyitem_pair, bucket) as isize))
            as *mut keyitem_pair;
        if is_matching_key(dict, pair, &raw mut v, V_I4!(&raw mut hash) as DWORD) != 0 {
            VariantClear(&raw mut v);
            return pair;
        }
        entry = list_next(head, entry);
        if entry.is_null() {
            break;
        }
    }

    VariantClear(&raw mut v);

    return core::ptr::null_mut();
}

unsafe extern "C" fn add_keyitem_pair(mut dict: *mut dictionary, mut key: *mut VARIANT, mut item: *mut VARIANT) -> HRESULT {
    let mut pair: *mut keyitem_pair = core::ptr::null_mut();
    let mut head: *mut list = core::ptr::null_mut();
    let mut hash: VARIANT = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    hr = IDictionary_get_HashVal(core::ptr::addr_of_mut!((*dict).IDictionary_iface), key, core::ptr::addr_of_mut!(hash));
    if hr < 0 {
        return hr;
    }

    pair = malloc(core::mem::size_of::<keyitem_pair>() as usize) as *mut keyitem_pair;
    if pair.is_null() {
        return E_OUTOFMEMORY;
    }

    (*pair).hash = V_I4!(core::ptr::addr_of_mut!(hash)) as DWORD;
    VariantInit(core::ptr::addr_of_mut!((*pair).key));
    VariantInit(core::ptr::addr_of_mut!((*pair).item));

    'failed: {
        hr = VariantCopyInd(core::ptr::addr_of_mut!((*pair).key), key);
        if hr < 0 {
            break 'failed;
        }

        hr = VariantCopyInd(core::ptr::addr_of_mut!((*pair).item), item);
        if hr < 0 {
            break 'failed;
        }

        head = get_bucket_head(dict, (*pair).hash);
        if (*head).next.is_null() {
            /* this only happens once per bucket */
            list_init(head);
        }

        /* link to bucket list and to full list */
        list_add_tail(head, core::ptr::addr_of_mut!((*pair).bucket));
        list_add_tail(core::ptr::addr_of_mut!((*dict).pairs), core::ptr::addr_of_mut!((*pair).entry));
        (*dict).count += 1;
        return S_OK;
    }

    // failed:
    VariantClear(core::ptr::addr_of_mut!((*pair).key));
    VariantClear(core::ptr::addr_of_mut!((*pair).item));
    free(pair as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn free_keyitem_pair(pair: *mut keyitem_pair) {
    VariantClear(core::ptr::addr_of_mut!((*pair).key));
    VariantClear(core::ptr::addr_of_mut!((*pair).item));
    free((pair).cast());
}
unsafe extern "system" fn dict_enum_QueryInterface(iface: *mut IEnumVARIANT, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *obj = iface as *mut core::ffi::c_void;
        IEnumVARIANT_AddRef(iface);
        return S_OK;
    } else {
        WARN!("interface not supported %s\n", debugstr_guid(riid));
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }
}

unsafe extern "system" fn dict_enum_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn dict_enum_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));
    TRACE!("%p, refcount %lu.\n", iface, ref_0);
    if ref_0 == 0 {
        list_remove(core::ptr::addr_of_mut!((*This).notify));
        IDictionary_Release(core::ptr::addr_of_mut!((*(*This).dict).IDictionary_iface));
        free(This as *mut core::ffi::c_void);
    }
    ref_0 as ULONG
}

unsafe extern "system" fn dict_enum_Next(
    iface: *mut IEnumVARIANT,
    count: ULONG,
    keys: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    let mut i: ULONG = 0;

    if !fetched.is_null() {
        *fetched = 0;
    }

    if count == 0 {
        return S_OK;
    }

    while !(*This).cur.is_null() && i < count {
        pair = ((*This).cur as *mut core::ffi::c_char)
            .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
            as *mut keyitem_pair;
        VariantCopy(
            keys.offset(i as isize) as *mut VARIANTARG,
            core::ptr::addr_of_mut!((*pair).key),
        );
        (*This).cur = list_next(
            core::ptr::addr_of_mut!((*(*This).dict).pairs),
            (*This).cur,
        );
        i = i.wrapping_add(1);
    }

    if !fetched.is_null() {
        *fetched = i;
    }

    return if i < count { S_FALSE } else { S_OK };
}

unsafe extern "system" fn dict_enum_Skip(iface: *mut IEnumVARIANT, mut count: ULONG) -> HRESULT {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);

    TRACE!("%p, %lu.\n", iface, count);

    if count == 0 {
        return S_OK;
    }

    if (*This).cur.is_null() {
        return S_FALSE;
    }

    loop {
        let fresh15 = count;
        count = count.wrapping_sub(1);
        if !(fresh15 != 0) {
            break;
        }
        (*This).cur = list_next(&raw mut (*(*This).dict).pairs, (*This).cur);
        if (*This).cur.is_null() {
            break;
        }
    }

    return if count == 0 { S_OK } else { S_FALSE };
}

unsafe extern "system" fn dict_enum_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);

    (*This).cur = list_head(core::ptr::addr_of_mut!((*(*This).dict).pairs));
    return S_OK;
}

unsafe extern "system" fn dict_enum_Clone(iface: *mut IEnumVARIANT, cloned: *mut *mut IEnumVARIANT) -> HRESULT {
    let This: *mut dictionary_enum = impl_from_IEnumVARIANT(iface);
    TRACE!("(%p)->(%p)\n", This, cloned);
    return create_dict_enum((*This).dict, cloned as *mut *mut IUnknown);
}

unsafe extern "C" fn create_dict_enum(dict: *mut dictionary, ret: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut dictionary_enum = core::ptr::null_mut();

    *ret = core::ptr::null_mut();

    object = calloc(1 as size_t, core::mem::size_of::<dictionary_enum>() as size_t) as *mut dictionary_enum;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IEnumVARIANT_iface.lpVtbl = core::ptr::addr_of!(dictenumvtbl);
    (*object).ref_ = 1 as LONG;
    (*object).cur = list_head(core::ptr::addr_of_mut!((*dict).pairs));
    list_add_tail(core::ptr::addr_of_mut!((*dict).notifier), core::ptr::addr_of_mut!((*object).notify));
    (*object).dict = dict;
    IDictionary_AddRef(core::ptr::addr_of_mut!((*dict).IDictionary_iface));

    *ret = core::ptr::addr_of_mut!((*object).IEnumVARIANT_iface) as *mut IUnknown;

    return S_OK;
}

unsafe extern "C" fn notify_remove_pair(mut notifier: *mut list, mut pair: *mut list) {
    let mut dict_enum: *mut dictionary_enum = core::ptr::null_mut::<dictionary_enum>();
    let mut cur: *mut list = core::ptr::null_mut::<list>();
    cur = (*notifier).next;
    while cur != notifier {
        dict_enum = (cur as *mut u8).offset(
            -(core::mem::offset_of!(dictionary_enum, notify) as isize),
        ) as *mut dictionary_enum;
        if pair.is_null() {
            (*dict_enum).cur = list_head(core::ptr::addr_of_mut!((*(*dict_enum).dict).pairs));
        } else if (*dict_enum).cur == pair {
            (*dict_enum).cur = list_next(core::ptr::addr_of_mut!((*(*dict_enum).dict).pairs), (*dict_enum).cur);
        }
        cur = (*cur).next;
    }
}

unsafe extern "system" fn dictionary_QueryInterface(iface: *mut IDictionary, riid: REFIID, obj: *mut *mut c_void) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);

    *obj = core::ptr::null_mut();

    if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch))) != 0)
        || ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IDictionary))) != 0)
    {
        *obj = core::ptr::addr_of_mut!((*dictionary).IDictionary_iface) as *mut c_void;
    } else if ((IsEqualIID!(riid, core::ptr::addr_of!(IID_IProvideClassInfo))) != 0) {
        *obj = core::ptr::addr_of_mut!((*dictionary).classinfo.IProvideClassInfo_iface) as *mut c_void;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatchEx)) {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IObjectWithSite)) {
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    } else {
        WARN!("interface %s not implemented\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn dictionary_AddRef(iface: *mut IDictionary) -> ULONG {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut ref_0: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*dictionary).ref_) as *mut core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn dictionary_Release(iface: *mut IDictionary) -> ULONG {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let ref_0: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*dictionary).ref_) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if ref_0 == 0 {
        IDictionary_RemoveAll(iface);
        free(dictionary as *mut ::core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn dictionary_GetTypeInfoCount(iface: *mut IDictionary, pctinfo: *mut UINT) -> HRESULT {
    TRACE!("{:p}, {:p}.\n", iface, pctinfo);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn dictionary_GetTypeInfo(iface: *mut IDictionary, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    return get_typeinfo(IDictionary_tid, ppTInfo);
}
unsafe extern "system" fn dictionary_GetIDsOfNames(
    mut iface: *mut IDictionary,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = ::core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %u, %lx, %p.\n", iface, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    hr = get_typeinfo(IDictionary_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId as *mut MEMBERID);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn dictionary_Invoke(
    iface: *mut IDictionary,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %ld, %s, %lx, %d, %p, %p, %p, %p.\n", iface, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);
    hr = get_typeinfo(IDictionary_tid, &raw mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            iface as PVOID,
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

unsafe extern "system" fn dictionary_putref_Item(
    iface: *mut IDictionary,
    key: *mut VARIANT,
    item: *mut VARIANT,
) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    WINE_TRACE!("%p, %s, %s.\n", iface, debugstr_variant(key), debugstr_variant(item));
    pair = get_keyitem_pair(dictionary, key);
    if !pair.is_null() {
        return VariantCopyInd(core::ptr::addr_of_mut!((*pair).item), item);
    }
    return add_keyitem_pair(dictionary, key, item);
}

unsafe extern "system" fn dictionary_put_Item(iface: *mut IDictionary, key: *mut VARIANT, item: *mut VARIANT) -> HRESULT {
    let mut dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    WINE_TRACE!("%p, %s, %s.\n", iface, debugstr_variant(key), debugstr_variant(item));
    pair = get_keyitem_pair(dictionary, key);
    if !pair.is_null() {
        return VariantCopyInd(core::ptr::addr_of_mut!((*pair).item), item);
    }
    return add_keyitem_pair(dictionary, key, item);
}

unsafe extern "system" fn dictionary_get_Item(
    iface: *mut IDictionary,
    key: *mut VARIANT,
    item: *mut VARIANT,
) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut();

    pair = get_keyitem_pair(dictionary, key);
    if !pair.is_null() {
        VariantCopy(item as *mut VARIANTARG, &raw mut (*pair).item);
    } else {
        VariantInit(item);
        return IDictionary_Add(iface, key, item);
    }

    return S_OK;
}

unsafe extern "system" fn dictionary_Add(
    mut iface: *mut IDictionary,
    mut key: *mut VARIANT,
    mut item: *mut VARIANT,
) -> HRESULT {
    let mut dictionary: *mut dictionary = impl_from_IDictionary(iface);
    WINE_TRACE!("%p, %s, %s.\n", iface, debugstr_variant(key), debugstr_variant(item));
    if !get_keyitem_pair(dictionary, key).is_null() {
        return CTL_E_KEY_ALREADY_EXISTS;
    }
    return add_keyitem_pair(dictionary, key, item);
}

unsafe extern "system" fn dictionary_get_Count(iface: *mut IDictionary, count: *mut LONG) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);

    TRACE!("%p, %p.\n", iface, count);

    *count = (*dictionary).count;
    return S_OK;
}

unsafe extern "system" fn dictionary_Exists(iface: *mut IDictionary, key: *mut VARIANT, exists: *mut VARIANT_BOOL) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);

    if exists.is_null() {
        return CTL_E_ILLEGALFUNCTIONCALL;
    }
    *exists = (if !get_keyitem_pair(dictionary, key).is_null() {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    }) as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn dictionary_Items(iface: *mut IDictionary, items: *mut VARIANT) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    let mut bound: SAFEARRAYBOUND = core::mem::zeroed();
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut v: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
    let mut hr: HRESULT = 0;
    let mut i: LONG = 0;

    TRACE!("%p, %p.\n", iface, items);

    if items.is_null() {
        return S_OK;
    }

    bound.lLbound = 0;
    bound.cElements = (*dictionary).count as ULONG;
    sa = SafeArrayCreate(
        VT_VARIANT,
        1,
        core::ptr::addr_of_mut!(bound),
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = SafeArrayAccessData(
        sa,
        core::ptr::addr_of_mut!(v) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        SafeArrayDestroy(sa);
        return hr;
    }

    i = 0;
    pair = ((*dictionary).pairs.next as *mut u8)
        .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
        as *mut keyitem_pair;
    while core::ptr::addr_of_mut!((*pair).entry) != core::ptr::addr_of_mut!((*dictionary).pairs) {
        VariantCopy(
            v.offset(i as isize),
            core::ptr::addr_of_mut!((*pair).item),
        );
        i += 1;
        pair = ((*pair).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
            as *mut keyitem_pair;
    }
    SafeArrayUnaccessData(sa);

    (*items).n1.n2.vt = (VT_ARRAY | VT_VARIANT) as VARTYPE;
    (*items).n1.n2.n3.parray = sa;
    return S_OK;
}

unsafe extern "system" fn dictionary_put_Key(
    mut iface: *mut IDictionary,
    mut key: *mut VARIANT,
    mut newkey: *mut VARIANT,
) -> HRESULT {
    let mut dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    let mut empty: VARIANT = core::mem::zeroed::<VARIANT>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %s.\n", iface, debugstr_variant(key), debugstr_variant(newkey));
    pair = get_keyitem_pair(dictionary, key);
    if !pair.is_null() {
        /* found existing pair for a key, add new pair with new key
           and old item and remove old pair after that */
        hr = IDictionary_Add(iface, newkey, &raw mut (*pair).item);
        if (hr < 0) {
            return hr;
        }

        return IDictionary_Remove(iface, key);
    }

    VariantInit(&raw mut empty);
    return IDictionary_Add(iface, newkey, &raw mut empty);
}

unsafe extern "system" fn dictionary_Keys(iface: *mut IDictionary, keys: *mut VARIANT) -> HRESULT {
    let mut dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    let mut bound: SAFEARRAYBOUND = tagSAFEARRAYBOUND {
        cElements: 0,
        lLbound: 0,
    };
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut v: *mut VARIANT = core::ptr::null_mut::<VARIANT>();
    let mut hr: HRESULT = 0;
    let mut i: LONG = 0;

    WINE_TRACE!("%p, %p.\n", iface, keys);

    if keys.is_null() {
        return S_OK;
    }

    bound.lLbound = 0 as LONG;
    bound.cElements = (*dictionary).count as ULONG;
    sa = SafeArrayCreate(
        VT_VARIANT as VARTYPE,
        1 as UINT,
        core::ptr::addr_of_mut!(bound),
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = SafeArrayAccessData(
        sa,
        core::ptr::addr_of_mut!(v) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        SafeArrayDestroy(sa);
        return hr;
    }

    i = 0 as LONG;
    pair = ((*dictionary).pairs.next as *mut u8)
        .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
        as *mut keyitem_pair;
    while core::ptr::addr_of_mut!((*pair).entry) != core::ptr::addr_of_mut!((*dictionary).pairs) {
        VariantCopy(
            v.offset(i as isize) as *mut VARIANTARG,
            core::ptr::addr_of_mut!((*pair).key),
        );
        i += 1;
        pair = ((*pair).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
            as *mut keyitem_pair;
    }
    SafeArrayUnaccessData(sa);

    (*keys).n1.n2.vt = (VT_ARRAY | VT_VARIANT) as VARTYPE;
    (*keys).n1.n2.n3.parray = sa;
    return S_OK;
}
unsafe extern "system" fn dictionary_Remove(iface: *mut IDictionary, key: *mut VARIANT) -> HRESULT {
    let mut dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut::<keyitem_pair>();
    WINE_TRACE!("%p, %s.\n", iface, debugstr_variant(key));
    pair = get_keyitem_pair(dictionary, key);
    if pair.is_null() {
        return CTL_E_ELEMENT_NOT_FOUND;
    }
    notify_remove_pair(&raw mut (*dictionary).notifier, &raw mut (*pair).entry);
    list_remove(&raw mut (*pair).entry);
    list_remove(&raw mut (*pair).bucket);
    (*dictionary).count -= 1;

    free_keyitem_pair(pair);
    return S_OK;
}

unsafe extern "system" fn dictionary_RemoveAll(iface: *mut IDictionary) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);
    let mut pair: *mut keyitem_pair = core::ptr::null_mut();
    let mut pair2: *mut keyitem_pair = core::ptr::null_mut();

    if (*dictionary).count == 0 {
        return S_OK;
    }

    notify_remove_pair(
        core::ptr::addr_of_mut!((*dictionary).notifier),
        core::ptr::null_mut(),
    );
    pair = ((*dictionary).pairs.next as *mut u8)
        .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
        as *mut keyitem_pair;
    pair2 = ((*pair).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
        as *mut keyitem_pair;
    while core::ptr::addr_of_mut!((*pair).entry) != core::ptr::addr_of_mut!((*dictionary).pairs) {
        list_remove(core::ptr::addr_of_mut!((*pair).entry));
        list_remove(core::ptr::addr_of_mut!((*pair).bucket));
        free_keyitem_pair(pair);
        pair = pair2;
        pair2 = ((*pair).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(keyitem_pair, entry) as isize))
            as *mut keyitem_pair;
    }
    (*dictionary).count = 0;

    return S_OK;
}

unsafe extern "system" fn dictionary_put_CompareMode(iface: *mut IDictionary, method: CompareMethod) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);

    if (*dictionary).count != 0 {
        return CTL_E_ILLEGALFUNCTIONCALL;
    }

    (*dictionary).method = method;
    return S_OK;
}

unsafe extern "system" fn dictionary_get_CompareMode(iface: *mut IDictionary, method: *mut CompareMethod) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);

    *method = (*dictionary).method;
    return S_OK;
}

unsafe extern "system" fn dictionary__NewEnum(
    mut iface: *mut IDictionary,
    mut ret: *mut *mut IUnknown,
) -> HRESULT {
    let mut dictionary: *mut dictionary = impl_from_IDictionary(iface);
    WINE_TRACE!("%p, %p.\n", iface, ret);
    return create_dict_enum(dictionary, ret);
}

unsafe extern "C" fn get_str_hash(mut str: *const WCHAR, mut method: CompareMethod) -> DWORD {
    let mut hash: DWORD = 0 as DWORD;
    if !str.is_null() {
        while *str != 0 {
            let mut ch: WCHAR = 0;
            ch = (if method as ::core::ffi::c_uint
                == TextCompare as ::core::ffi::c_int as ::core::ffi::c_uint
                || method as ::core::ffi::c_uint
                    == DatabaseCompare as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                towlower(*str) as ::core::ffi::c_int
            } else {
                *str as ::core::ffi::c_int
            }) as WCHAR;
            hash = hash.wrapping_add((hash << 4).wrapping_add(ch as DWORD));
            str = str.offset(1);
        }
    }
    return hash.wrapping_rem(DICT_HASH_MOD as DWORD);
}

unsafe extern "C" fn get_num_hash(mut num: FLOAT) -> DWORD {
    return (*(core::ptr::addr_of_mut!(num) as *mut DWORD)) % (DICT_HASH_MOD as u32);
}

unsafe extern "C" fn get_flt_hash(flt: FLOAT, hash: *mut LONG) -> HRESULT {
    if isinf!(flt) != 0 {
        *hash = 0;
        return S_OK;
    } else if !(isnan!(flt) != 0) {
        *hash = get_num_hash(flt) as LONG;
        return S_OK;
    }

    /* NaN case */
    *hash = !0;
    return CTL_E_ILLEGALFUNCTIONCALL;
}

unsafe extern "C" fn get_ptr_hash(mut ptr: *mut ::core::ffi::c_void) -> DWORD {
    let mut hash: DWORD = PtrToUlong!(ptr) as DWORD;
    // _WIN64 only, as in the C: on i386 a 32-bit ULONG_PTR >> 32 panics in debug and masks
    // to `>> 0` in release, which XORs the hash with itself -- every object hashed to 0.
    #[cfg(target_pointer_width = "64")]
    {
        hash ^= ((ptr as ULONG_PTR) >> 32) as DWORD;
    }
    return hash % 1201;
}

unsafe extern "system" fn dictionary_get_HashVal(iface: *mut IDictionary, key: *mut VARIANT, hash: *mut VARIANT) -> HRESULT {
    let dictionary: *mut dictionary = impl_from_IDictionary(iface);

    V_VT!(hash) = (VT_I4 as u16);
    match (V_VT!(key)) as i32 {
        x if (x) as i32 == (VT_BSTR | VT_BYREF) || (x) as i32 == VT_BSTR => {
            V_I4!(hash) = (get_str_hash(get_key_strptr(key), (*dictionary).method)) as i32;
        }
        x if (x) as i32 == (VT_UI1 | VT_BYREF) || (x) as i32 == VT_UI1 => {
            V_I4!(hash) = (get_num_hash((if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_UI1REF!(key) } else { V_UI1!(key) }) as FLOAT)) as i32;
        }
        x if (x) as i32 == (VT_I2 | VT_BYREF) || (x) as i32 == VT_I2 => {
            V_I4!(hash) = (get_num_hash((if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_I2REF!(key) } else { V_I2!(key) }) as FLOAT)) as i32;
        }
        x if (x) as i32 == (VT_I4 | VT_BYREF) || (x) as i32 == VT_I4 => {
            V_I4!(hash) = (get_num_hash((if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_I4REF!(key) } else { V_I4!(key) }) as FLOAT)) as i32;
        }
        x if (x) as i32 == (VT_UNKNOWN | VT_BYREF)
            || (x) as i32 == (VT_DISPATCH | VT_BYREF)
            || (x) as i32 == VT_UNKNOWN
            || (x) as i32 == VT_DISPATCH =>
        {
            let src: *mut IUnknown = if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_UNKNOWNREF!(key) } else { V_UNKNOWN!(key) };
            let mut unk: *mut IUnknown = core::ptr::null_mut::<IUnknown>();

            if src.is_null() {
                V_I4!(hash) = 0;
                return S_OK;
            }

            IUnknown_QueryInterface(src, core::ptr::addr_of!(IID_IUnknown), core::ptr::addr_of_mut!(unk) as *mut *mut ::core::ffi::c_void);
            if unk.is_null() {
                V_I4!(hash) = !0;
                return CTL_E_ILLEGALFUNCTIONCALL;
            }
            V_I4!(hash) = (get_ptr_hash((unk).cast())) as i32;
            IUnknown_Release(unk);
        }
        x if (x) as i32 == (VT_DATE | VT_BYREF) || (x) as i32 == VT_DATE => {
            return get_flt_hash(
                (if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_DATEREF!(key) } else { V_DATE!(key) }) as FLOAT,
                core::ptr::addr_of_mut!(V_I4!(hash)),
            );
        }
        x if (x) as i32 == (VT_R4 | VT_BYREF) || (x) as i32 == VT_R4 => {
            return get_flt_hash(
                if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_R4REF!(key) } else { V_R4!(key) },
                core::ptr::addr_of_mut!(V_I4!(hash)),
            );
        }
        x if (x) as i32 == (VT_R8 | VT_BYREF) || (x) as i32 == VT_R8 => {
            return get_flt_hash(
                (if (V_VT!(key) as i32 & VT_BYREF) != 0 { *V_R8REF!(key) } else { V_R8!(key) }) as FLOAT,
                core::ptr::addr_of_mut!(V_I4!(hash)),
            );
        }
        x if (x) as i32 == VT_EMPTY || (x) as i32 == VT_NULL => {
            V_I4!(hash) = 0;
            return S_OK;
        }
        x if (x) as i32 == VT_INT
            || (x) as i32 == VT_UINT
            || (x) as i32 == VT_I1
            || (x) as i32 == VT_I8
            || (x) as i32 == VT_UI2
            || (x) as i32 == VT_UI4 =>
        {
            V_I4!(hash) = !0;
            return CTL_E_ILLEGALFUNCTIONCALL;
        }
        _ => {
            FIXME!("not implemented for type %d\n", V_VT!(key) as ::core::ffi::c_int);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "system" fn Dictionary_CreateInstance(factory: *mut IClassFactory, outer: *mut IUnknown, riid: *const IID, ret: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut object: *mut dictionary = core::ptr::null_mut();

    *ret = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<dictionary>()) as *mut dictionary;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDictionary_iface.lpVtbl = core::ptr::addr_of!(dictionary_vtbl) as *const IDictionaryVtbl;
    (*object).ref_ = 1 as LONG;
    (*object).method = BinaryCompare;
    list_init(core::ptr::addr_of_mut!((*object).pairs));
    list_init(core::ptr::addr_of_mut!((*object).notifier));

    init_classinfo(
        core::ptr::addr_of!(CLSID_Dictionary),
        core::ptr::addr_of_mut!((*object).IDictionary_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!((*object).classinfo),
    );

    *ret = core::ptr::addr_of_mut!((*object).IDictionary_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from dictionary.c by vtbl_gen.py
/// dictionary.c:401 `static const IEnumVARIANTVtbl dictenumvtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static dictenumvtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(dict_enum_QueryInterface),
    AddRef: Some(dict_enum_AddRef),
    Release: Some(dict_enum_Release),
    Next: Some(dict_enum_Next),
    Skip: Some(dict_enum_Skip),
    Reset: Some(dict_enum_Reset),
    Clone: Some(dict_enum_Clone),
};

/// dictionary.c:946 `static const IDictionaryVtbl dictionary_vtbl`  (slot order: rust:types_amd64.rs)
pub static dictionary_vtbl: IDictionaryVtbl = IDictionaryVtbl {
    QueryInterface: Some(dictionary_QueryInterface),
    AddRef: Some(dictionary_AddRef),
    Release: Some(dictionary_Release),
    GetTypeInfoCount: Some(dictionary_GetTypeInfoCount),
    GetTypeInfo: Some(dictionary_GetTypeInfo),
    GetIDsOfNames: Some(dictionary_GetIDsOfNames),
    Invoke: Some(dictionary_Invoke),
    putref_Item: Some(dictionary_putref_Item),
    put_Item: Some(dictionary_put_Item),
    get_Item: Some(dictionary_get_Item),
    Add: Some(dictionary_Add),
    get_Count: Some(dictionary_get_Count),
    Exists: Some(dictionary_Exists),
    Items: Some(dictionary_Items),
    put_Key: Some(dictionary_put_Key),
    Keys: Some(dictionary_Keys),
    Remove: Some(dictionary_Remove),
    RemoveAll: Some(dictionary_RemoveAll),
    put_CompareMode: Some(dictionary_put_CompareMode),
    get_CompareMode: Some(dictionary_get_CompareMode),
    _NewEnum: Some(dictionary__NewEnum),
    get_HashVal: Some(dictionary_get_HashVal),
};
