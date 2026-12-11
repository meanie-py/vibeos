use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: no value, no translatable constant; skipped.
// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug channel declaration; handled by the DPRINT macros.

#[repr(C)]
pub struct TimelineImpl {
    pub IUnknown_inner: IUnknown,
    pub IAMTimeline_iface: IAMTimeline,
    pub outer_unk: *mut IUnknown,
    pub ref_: LONG,
}

#[repr(C)]
pub struct TimelineObjImpl {
    pub IAMTimelineObj_iface: IAMTimelineObj,
    pub IAMTimelineGroup_iface: IAMTimelineGroup,
    pub ref_: LONG,
    pub timeline_type: TIMELINE_MAJOR_TYPE,
}

const __WINE_DBCL_FIXME: u32 = 0;

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut TimelineImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(TimelineImpl, IUnknown_inner)) as *mut TimelineImpl;
}

unsafe extern "C" fn impl_from_IAMTimeline(iface: *mut IAMTimeline) -> *mut TimelineImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(TimelineImpl, IAMTimeline_iface)) as *mut TimelineImpl;
}

unsafe extern "C" fn impl_from_IAMTimelineObj(iface: *mut IAMTimelineObj) -> *mut TimelineObjImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(TimelineObjImpl, IAMTimelineObj_iface)) as *mut TimelineObjImpl;
}

unsafe extern "C" fn impl_from_IAMTimelineGroup(
    mut iface: *mut IAMTimelineGroup,
) -> *mut TimelineObjImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(TimelineObjImpl, IAMTimelineGroup_iface),
    ) as *mut TimelineObjImpl;
}

unsafe extern "system" fn Timeline_QueryInterface(iface: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut TimelineImpl = impl_from_IUnknown(iface);

    if ppv.is_null() {
        return E_POINTER;
    }

    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IUnknown_inner) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IAMTimeline)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IAMTimeline_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s,%p): not found\n", This, debugstr_guid(riid), ppv);
    }

    if (*ppv).is_null() {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn Timeline_AddRef(iface: *mut IUnknown) -> ULONG {
    let timeline: *mut TimelineImpl = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*timeline).ref_)) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", timeline, refcount);

    return refcount;
}

unsafe extern "system" fn Timeline_Release(iface: *mut IUnknown) -> ULONG {
    let mut timeline: *mut TimelineImpl = impl_from_IUnknown(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*timeline).ref_)) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", timeline, refcount);
    if refcount == 0 {
        CoTaskMemFree(timeline as LPVOID);
    }
    return refcount;
}

unsafe extern "system" fn Timeline_IAMTimeline_QueryInterface(iface: *mut IAMTimeline, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return IUnknown_QueryInterface((*This).outer_unk, riid, ppv);
}

unsafe extern "system" fn Timeline_IAMTimeline_AddRef(iface: *mut IAMTimeline) -> ULONG {
    let This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return IUnknown_AddRef((*This).outer_unk);
}

unsafe extern "system" fn Timeline_IAMTimeline_Release(iface: *mut IAMTimeline) -> ULONG {
    let This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return IUnknown_Release((*This).outer_unk);
}

unsafe extern "system" fn Timeline_IAMTimeline_CreateEmptyNode(iface: *mut IAMTimeline, obj: *mut *mut IAMTimelineObj, type_: TIMELINE_MAJOR_TYPE) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    let mut obj_impl: *mut TimelineObjImpl;

    TRACE!("(%p)->(%p,%d)\n", This, obj, type_ as u32);

    if obj.is_null() {
        return E_POINTER;
    }

    match type_ as u32 {
        TIMELINE_MAJOR_TYPE_COMPOSITE | TIMELINE_MAJOR_TYPE_TRACK | TIMELINE_MAJOR_TYPE_SOURCE | TIMELINE_MAJOR_TYPE_TRANSITION | TIMELINE_MAJOR_TYPE_EFFECT | TIMELINE_MAJOR_TYPE_GROUP => {}
        _ => return E_INVALIDARG,
    }

    obj_impl = CoTaskMemAlloc((core::mem::size_of::<TimelineObjImpl>()) as SIZE_T) as *mut TimelineObjImpl;
    if obj_impl.is_null() {
        *obj = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }

    (*obj_impl).ref_ = 1 as LONG;
    (*obj_impl).IAMTimelineObj_iface.lpVtbl = core::ptr::addr_of!(IAMTimelineObj_VTable);
    (*obj_impl).IAMTimelineGroup_iface.lpVtbl = core::ptr::addr_of!(IAMTimelineGroup_VTable);
    (*obj_impl).timeline_type = type_;

    *obj = core::ptr::addr_of_mut!((*obj_impl).IAMTimelineObj_iface);
    return S_OK;
}

unsafe extern "system" fn Timeline_IAMTimeline_AddGroup(iface: *mut IAMTimeline, group: *mut IAMTimelineObj) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, group);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_RemGroupFromList(iface: *mut IAMTimeline, group: *mut IAMTimelineObj) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, group);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetGroup(iface: *mut IAMTimeline, group: *mut *mut IAMTimelineObj, index: LONG) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetGroupCount(iface: *mut IAMTimeline, count: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, count);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_ClearAllGroups(iface: *mut IAMTimeline) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p): not implemented!\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetInsertMode(iface: *mut IAMTimeline, mode: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetInsertMode(iface: *mut IAMTimeline, mode: LONG) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%ld): not implemented!\n", This, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_EnableTransitions(iface: *mut IAMTimeline, enabled: BOOL) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%d): not implemented!\n", This, enabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_TransitionsEnabled(iface: *mut IAMTimeline, enabled: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, enabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_EnableEffects(iface: *mut IAMTimeline, enabled: BOOL) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%d): not implemented!\n", This, enabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_EffectsEnabled(
    mut iface: *mut IAMTimeline,
    mut enabled: *mut BOOL,
) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, enabled);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetInterestRange(iface: *mut IAMTimeline, start: REFERENCE_TIME, stop: REFERENCE_TIME) -> HRESULT {
    let This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetDuration(iface: *mut IAMTimeline, duration: *mut REFERENCE_TIME) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, duration);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetDuration2(iface: *mut IAMTimeline, duration: *mut f64) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, duration);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetDefaultFPS(iface: *mut IAMTimeline, fps: f64) -> HRESULT {
    let This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    let _ = fps;
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetDefaultFPS(iface: *mut IAMTimeline, fps: *mut f64) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, fps);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_IsDirty(iface: *mut IAMTimeline, dirty: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, dirty);
    return E_NOTIMPL;
}
unsafe extern "system" fn Timeline_IAMTimeline_GetDirtyRange(
    mut iface: *mut IAMTimeline,
    mut start: *mut REFERENCE_TIME,
    mut stop: *mut REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%p,%p): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetCountOfType(iface: *mut IAMTimeline, group: LONG, value: *mut LONG, value_with_comps: *mut LONG, type_0: TIMELINE_MAJOR_TYPE) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%ld,%p,%p,%#x): not implemented!\n", This, group, value, value_with_comps, type_0 as u32);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_ValidateSourceNames(
    iface: *mut IAMTimeline,
    flags: LONG,
    override_0: *mut IMediaLocator,
    notify_event: LONG_PTR,
) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%ld,%p,%#Ix): not implemented!\n", This, flags, override_0, notify_event);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetDefaultTransition(
    mut iface: *mut IAMTimeline,
    mut guid: *mut GUID,
) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%s): not implemented!\n", This, wine_dbgstr_guid(guid));
    return E_NOTIMPL;
}
unsafe extern "system" fn Timeline_IAMTimeline_GetDefaultTransition(
    mut iface: *mut IAMTimeline,
    mut guid: *mut GUID,
) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%s): not implemented!\n", This, wine_dbgstr_guid(guid));
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetDefaultEffect(iface: *mut IAMTimeline, guid: *mut GUID) -> HRESULT {
    let This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetDefaultEffect(iface: *mut IAMTimeline, guid: *mut GUID) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    WINE_FIXME!("(%p)->(%s): not implemented!\n", This, wine_dbgstr_guid(guid));
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetDefaultTransitionB(iface: *mut IAMTimeline, guidb: BSTR) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, guidb);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_GetDefaultTransitionB(iface: *mut IAMTimeline, guidb: *mut BSTR) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, guidb);
    return E_NOTIMPL;
}

unsafe extern "system" fn Timeline_IAMTimeline_SetDefaultEffectB(iface: *mut IAMTimeline, guidb: BSTR) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    let _ = This;
    let _ = guidb;
    return E_NOTIMPL;
}
unsafe extern "system" fn Timeline_IAMTimeline_GetDefaultEffectB(iface: *mut IAMTimeline, guidb: *mut BSTR) -> HRESULT {
    let mut This: *mut TimelineImpl = impl_from_IAMTimeline(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn timeline_create(mut pUnkOuter: *mut IUnknown, mut ppv: *mut *mut IUnknown) -> HRESULT {
    let mut obj: *mut TimelineImpl = core::ptr::null_mut::<TimelineImpl>();
    obj = CoTaskMemAlloc(core::mem::size_of::<TimelineImpl>() as SIZE_T) as *mut TimelineImpl;
    if obj.is_null() {
        *ppv = core::ptr::null_mut::<IUnknown>();
        return E_OUTOFMEMORY;
    }
    ZeroMemory!(obj as *mut core::ffi::c_void, core::mem::size_of::<TimelineImpl>() as SIZE_T);

    (*obj).ref_ = 1 as LONG;
    (*obj).IUnknown_inner.lpVtbl = &raw const timeline_vtbl;
    (*obj).IAMTimeline_iface.lpVtbl = &raw const IAMTimeline_VTable;

    if !pUnkOuter.is_null() {
        (*obj).outer_unk = pUnkOuter;
    } else {
        (*obj).outer_unk = &raw mut (*obj).IUnknown_inner;
    }

    *ppv = &raw mut (*obj).IUnknown_inner;
    return S_OK;
}

unsafe extern "system" fn TimelineObj_QueryInterface(iface: *mut IAMTimelineObj, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);

    if ppv.is_null() {
        return E_POINTER;
    }

    *ppv = core::ptr::null_mut();
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IAMTimelineObj)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IAMTimelineObj_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IAMTimelineGroup)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IAMTimelineGroup_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("(%p, %s,%p): not found\n", This, debugstr_guid(riid), ppv);
    }

    if (*ppv).is_null() {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn TimelineObj_AddRef(iface: *mut IAMTimelineObj) -> ULONG {
    let obj: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*obj).ref_) as *mut i32) as ULONG;

    return refcount;
}

unsafe extern "system" fn TimelineObj_Release(iface: *mut IAMTimelineObj) -> ULONG {
    let obj: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*obj).ref_)) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", obj, refcount);

    if refcount == 0 {
        CoTaskMemFree(obj as LPVOID);
    }

    return refcount;
}

unsafe extern "system" fn TimelineObj_GetStartStop(iface: *mut IAMTimelineObj, start: *mut REFERENCE_TIME, stop: *mut REFERENCE_TIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p,%p): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetStartStop2(iface: *mut IAMTimelineObj, start: *mut REFTIME, stop: *mut REFTIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p,%p): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_FixTimes(iface: *mut IAMTimelineObj, start: *mut REFERENCE_TIME, stop: *mut REFERENCE_TIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%p,%p): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_FixTimes2(
    iface: *mut IAMTimelineObj,
    start: *mut REFTIME,
    stop: *mut REFTIME,
) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    if ((*__wine_dbch___default).flags as u32 & ((1u32) << __WINE_DBCL_FIXME)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: u32 = __WINE_DBCL_FIXME;
        ros_dbg_log(
            (__dbcl) as __wine_debug_class,
            __dbch,
            b"dll/directx/wine/qedit/timeline.c\0"
                .as_ptr() as *const i8,
            b"TimelineObj_FixTimes2\0".as_ptr() as *const i8,
            523,
            b"(%p)->(%p,%p): not implemented!\n\0".as_ptr() as *const i8,
            This,
            start,
            stop,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetStartStop(
    mut iface: *mut IAMTimelineObj,
    mut start: REFERENCE_TIME,
    mut stop: REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%s,%s): not implemented!\n", This, wine_dbgstr_longlong(start as u64), wine_dbgstr_longlong(stop as u64));
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetStartStop2(iface: *mut IAMTimelineObj, start: REFTIME, stop: REFTIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%f,%f): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetPropertySetter(iface: *mut IAMTimelineObj, setter: *mut *mut IPropertySetter) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, setter);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetPropertySetter(iface: *mut IAMTimelineObj, setter: *mut IPropertySetter) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, setter);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetSubObject(iface: *mut IAMTimelineObj, obj: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetSubObject(iface: *mut IAMTimelineObj, obj: *mut IUnknown) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, obj);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_SetSubObjectGUID(iface: *mut IAMTimelineObj, guid: GUID) -> HRESULT {
    let mut guid = guid;
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%s): not implemented!\n", This, wine_dbgstr_guid(core::ptr::addr_of_mut!(guid)));
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_SetSubObjectGUIDB(
    mut iface: *mut IAMTimelineObj,
    mut guidb: BSTR,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%s): not implemented!\n", This, wine_dbgstr_w(guidb as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetSubObjectGUID(iface: *mut IAMTimelineObj, guid: *mut GUID) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, guid);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetSubObjectGUIDB(
    mut iface: *mut IAMTimelineObj,
    mut guidb: *mut BSTR,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, guidb);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetSubObjectLoaded(iface: *mut IAMTimelineObj, loaded: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, loaded);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetTimelineType(iface: *mut IAMTimelineObj, type_: *mut TIMELINE_MAJOR_TYPE) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    if type_.is_null() { return E_POINTER; }
    *type_ = (*This).timeline_type;
    return S_OK;
}

unsafe extern "system" fn TimelineObj_SetTimelineType(iface: *mut IAMTimelineObj, type_0: TIMELINE_MAJOR_TYPE) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    if type_0 != (*This).timeline_type {
        return E_INVALIDARG;
    }
    return S_OK;
}

unsafe extern "system" fn TimelineObj_GetUserID(iface: *mut IAMTimelineObj, id: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, id);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetUserID(iface: *mut IAMTimelineObj, id: LONG) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%ld): not implemented!\n", This, id);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetGenID(
    mut iface: *mut IAMTimelineObj,
    mut id: *mut LONG,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, id);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetUserName(iface: *mut IAMTimelineObj, name: *mut BSTR) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_SetUserName(iface: *mut IAMTimelineObj, name: BSTR) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%s): not implemented!\n", This, wine_dbgstr_w(name as *const WCHAR));
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_GetUserData(iface: *mut IAMTimelineObj, data: *mut BYTE, size: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p,%p): not implemented!\n", This, data, size);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_SetUserData(iface: *mut IAMTimelineObj, data: *mut BYTE, size: LONG) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p,%ld): not implemented!\n", This, data, size);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetMuted(iface: *mut IAMTimelineObj, muted: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, muted);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetMuted(
    iface: *mut IAMTimelineObj,
    muted: BOOL,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%d): not implemented!\n", This, muted);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetLocked(iface: *mut IAMTimelineObj, locked: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%p): not implemented!\n", This, locked);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_SetLocked(iface: *mut IAMTimelineObj, locked: BOOL) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%d): not implemented!\n", This, locked);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_GetDirtyRange(
    iface: *mut IAMTimelineObj,
    start: *mut REFERENCE_TIME,
    stop: *mut REFERENCE_TIME,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p)->(%p,%p): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetDirtyRange2(iface: *mut IAMTimelineObj, start: *mut REFTIME, stop: *mut REFTIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    let _ = (This, start, stop);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_SetDirtyRange(iface: *mut IAMTimelineObj, start: REFERENCE_TIME, stop: REFERENCE_TIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_SetDirtyRange2(iface: *mut IAMTimelineObj, start: REFTIME, stop: REFTIME) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%f,%f): not implemented!\n", This, start, stop);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_ClearDirty(iface: *mut IAMTimelineObj) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_Remove(iface: *mut IAMTimelineObj) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    WINE_FIXME!("(%p): not implemented!\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_RemoveAll(iface: *mut IAMTimelineObj) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p): not implemented!\n", This);
    return E_NOTIMPL;
}
unsafe extern "system" fn TimelineObj_GetTimelineNoRef(iface: *mut IAMTimelineObj, timeline: *mut *mut IAMTimeline) -> HRESULT {
    /* MSDN says that this function is "not supported" */
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);

    if timeline.is_null() {
        return E_POINTER;
    }
    *timeline = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn TimelineObj_GetGroupIBelongTo(
    mut iface: *mut IAMTimelineObj,
    mut group: *mut *mut IAMTimelineGroup,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, group);
    return E_NOTIMPL;
}

unsafe extern "system" fn TimelineObj_GetEmbedDepth(iface: *mut IAMTimelineObj, depth: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineObj(iface);
    FIXME!("(%p)->(%p): not implemented!\n", This, depth);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_QueryInterface(iface: *mut IAMTimelineGroup, riid: *const IID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return IAMTimelineObj_QueryInterface(core::ptr::addr_of_mut!((*This).IAMTimelineObj_iface), riid, object);
}

unsafe extern "system" fn timelinegrp_AddRef(iface: *mut IAMTimelineGroup) -> ULONG {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return IAMTimelineObj_AddRef(core::ptr::addr_of_mut!((*This).IAMTimelineObj_iface));
}

unsafe extern "system" fn timelinegrp_Release(iface: *mut IAMTimelineGroup) -> ULONG {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return IAMTimelineObj_Release(core::ptr::addr_of_mut!((*This).IAMTimelineObj_iface));
}

unsafe extern "system" fn timelinegrp_SetTimeline(
    mut iface: *mut IAMTimelineGroup,
    mut timeline: *mut IAMTimeline,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, timeline);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetTimeline(iface: *mut IAMTimelineGroup, timeline: *mut *mut IAMTimeline) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    FIXME!("(%p)->(%p)\n", This, timeline);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetPriority(iface: *mut IAMTimelineGroup, priority: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn timelinegrp_GetMediaType(iface: *mut IAMTimelineGroup, mediatype: *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    let _ = mediatype;
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetMediaType(iface: *mut IAMTimelineGroup, mediatype: *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetOutputFPS(iface: *mut IAMTimelineGroup, fps: f64) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    let _ = This;
    let _ = fps;
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetOutputFPS(iface: *mut IAMTimelineGroup, fps: *mut f64) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn timelinegrp_SetGroupName(
    mut iface: *mut IAMTimelineGroup,
    mut name: BSTR,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(name as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetGroupName(iface: *mut IAMTimelineGroup, name: *mut BSTR) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    DPRINT1!("FIXME:(%p)->(%p)\n", This, name);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetPreviewMode(
    iface: *mut IAMTimelineGroup,
    preview: BOOL,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    WINE_FIXME!("(%p)->(%d)\n", This, preview);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetPreviewMode(iface: *mut IAMTimelineGroup, preview: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetMediaTypeForVB(
    mut iface: *mut IAMTimelineGroup,
    mut type_0: LONG,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, type_0);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetOutputBuffering(iface: *mut IAMTimelineGroup, buffer: *mut i32) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetOutputBuffering(
    mut iface: *mut IAMTimelineGroup,
    mut buffer: i32,
) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    FIXME!("(%p)->(%d)\n", This, buffer);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetSmartRecompressFormat(iface: *mut IAMTimelineGroup, format: *mut LONG) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    FIXME!("(%p)->(%p)\n", This, format);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_GetSmartRecompressFormat(iface: *mut IAMTimelineGroup, format: *mut *mut LONG) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn timelinegrp_IsSmartRecompressFormatSet(iface: *mut IAMTimelineGroup, set: *mut BOOL) -> HRESULT {
    let This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_IsRecompressFormatDirty(iface: *mut IAMTimelineGroup, dirty: *mut BOOL) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    FIXME!("(%p)->(%p)\n", This, dirty);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_ClearRecompressFormatDirty(iface: *mut IAMTimelineGroup) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn timelinegrp_SetRecompFormatFromSource(iface: *mut IAMTimelineGroup, source: *mut IAMTimelineSrc) -> HRESULT {
    let mut This: *mut TimelineObjImpl = impl_from_IAMTimelineGroup(iface);
    FIXME!("(%p)->(%p)\n", This, source);
    return E_NOTIMPL;
}

// COM vtable tables — generated from timeline.c by vtbl_gen.py
/// timeline.c:121 `static const IUnknownVtbl timeline_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static timeline_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(Timeline_QueryInterface),
    AddRef: Some(Timeline_AddRef),
    Release: Some(Timeline_Release),
};

/// timeline.c:388 `static const IAMTimelineVtbl IAMTimeline_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMTimeline_VTable: IAMTimelineVtbl = IAMTimelineVtbl {
    QueryInterface: Some(Timeline_IAMTimeline_QueryInterface),
    AddRef: Some(Timeline_IAMTimeline_AddRef),
    Release: Some(Timeline_IAMTimeline_Release),
    CreateEmptyNode: Some(Timeline_IAMTimeline_CreateEmptyNode),
    AddGroup: Some(Timeline_IAMTimeline_AddGroup),
    RemGroupFromList: Some(Timeline_IAMTimeline_RemGroupFromList),
    GetGroup: Some(Timeline_IAMTimeline_GetGroup),
    GetGroupCount: Some(Timeline_IAMTimeline_GetGroupCount),
    ClearAllGroups: Some(Timeline_IAMTimeline_ClearAllGroups),
    GetInsertMode: Some(Timeline_IAMTimeline_GetInsertMode),
    SetInsertMode: Some(Timeline_IAMTimeline_SetInsertMode),
    EnableTransitions: Some(Timeline_IAMTimeline_EnableTransitions),
    TransitionsEnabled: Some(Timeline_IAMTimeline_TransitionsEnabled),
    EnableEffects: Some(Timeline_IAMTimeline_EnableEffects),
    EffectsEnabled: Some(Timeline_IAMTimeline_EffectsEnabled),
    SetInterestRange: Some(Timeline_IAMTimeline_SetInterestRange),
    GetDuration: Some(Timeline_IAMTimeline_GetDuration),
    GetDuration2: Some(Timeline_IAMTimeline_GetDuration2),
    SetDefaultFPS: Some(Timeline_IAMTimeline_SetDefaultFPS),
    GetDefaultFPS: Some(Timeline_IAMTimeline_GetDefaultFPS),
    IsDirty: Some(Timeline_IAMTimeline_IsDirty),
    GetDirtyRange: Some(Timeline_IAMTimeline_GetDirtyRange),
    GetCountOfType: Some(Timeline_IAMTimeline_GetCountOfType),
    ValidateSourceNames: Some(Timeline_IAMTimeline_ValidateSourceNames),
    SetDefaultTransition: Some(Timeline_IAMTimeline_SetDefaultTransition),
    GetDefaultTransition: Some(Timeline_IAMTimeline_GetDefaultTransition),
    SetDefaultEffect: Some(Timeline_IAMTimeline_SetDefaultEffect),
    GetDefaultEffect: Some(Timeline_IAMTimeline_GetDefaultEffect),
    SetDefaultTransitionB: Some(Timeline_IAMTimeline_SetDefaultTransitionB),
    GetDefaultTransitionB: Some(Timeline_IAMTimeline_GetDefaultTransitionB),
    SetDefaultEffectB: Some(Timeline_IAMTimeline_SetDefaultEffectB),
    GetDefaultEffectB: Some(Timeline_IAMTimeline_GetDefaultEffectB),
};

/// timeline.c:772 `static const IAMTimelineObjVtbl IAMTimelineObj_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMTimelineObj_VTable: IAMTimelineObjVtbl = IAMTimelineObjVtbl {
    QueryInterface: Some(TimelineObj_QueryInterface),
    AddRef: Some(TimelineObj_AddRef),
    Release: Some(TimelineObj_Release),
    GetStartStop: Some(TimelineObj_GetStartStop),
    GetStartStop2: Some(TimelineObj_GetStartStop2),
    FixTimes: Some(TimelineObj_FixTimes),
    FixTimes2: Some(TimelineObj_FixTimes2),
    SetStartStop: Some(TimelineObj_SetStartStop),
    SetStartStop2: Some(TimelineObj_SetStartStop2),
    GetPropertySetter: Some(TimelineObj_GetPropertySetter),
    SetPropertySetter: Some(TimelineObj_SetPropertySetter),
    GetSubObject: Some(TimelineObj_GetSubObject),
    SetSubObject: Some(TimelineObj_SetSubObject),
    SetSubObjectGUID: Some(TimelineObj_SetSubObjectGUID),
    SetSubObjectGUIDB: Some(TimelineObj_SetSubObjectGUIDB),
    GetSubObjectGUID: Some(TimelineObj_GetSubObjectGUID),
    GetSubObjectGUIDB: Some(TimelineObj_GetSubObjectGUIDB),
    GetSubObjectLoaded: Some(TimelineObj_GetSubObjectLoaded),
    GetTimelineType: Some(TimelineObj_GetTimelineType),
    SetTimelineType: Some(TimelineObj_SetTimelineType),
    GetUserID: Some(TimelineObj_GetUserID),
    SetUserID: Some(TimelineObj_SetUserID),
    GetGenID: Some(TimelineObj_GetGenID),
    GetUserName: Some(TimelineObj_GetUserName),
    SetUserName: Some(TimelineObj_SetUserName),
    GetUserData: Some(TimelineObj_GetUserData),
    SetUserData: Some(TimelineObj_SetUserData),
    GetMuted: Some(TimelineObj_GetMuted),
    SetMuted: Some(TimelineObj_SetMuted),
    GetLocked: Some(TimelineObj_GetLocked),
    SetLocked: Some(TimelineObj_SetLocked),
    GetDirtyRange: Some(TimelineObj_GetDirtyRange),
    GetDirtyRange2: Some(TimelineObj_GetDirtyRange2),
    SetDirtyRange: Some(TimelineObj_SetDirtyRange),
    SetDirtyRange2: Some(TimelineObj_SetDirtyRange2),
    ClearDirty: Some(TimelineObj_ClearDirty),
    Remove: Some(TimelineObj_Remove),
    RemoveAll: Some(TimelineObj_RemoveAll),
    GetTimelineNoRef: Some(TimelineObj_GetTimelineNoRef),
    GetGroupIBelongTo: Some(TimelineObj_GetGroupIBelongTo),
    GetEmbedDepth: Some(TimelineObj_GetEmbedDepth),
};

/// timeline.c:975 `static const IAMTimelineGroupVtbl IAMTimelineGroup_VTable`  (slot order: rust:types_amd64.rs)
pub static IAMTimelineGroup_VTable: IAMTimelineGroupVtbl = IAMTimelineGroupVtbl {
    QueryInterface: Some(timelinegrp_QueryInterface),
    AddRef: Some(timelinegrp_AddRef),
    Release: Some(timelinegrp_Release),
    SetTimeline: Some(timelinegrp_SetTimeline),
    GetTimeline: Some(timelinegrp_GetTimeline),
    GetPriority: Some(timelinegrp_GetPriority),
    GetMediaType: Some(timelinegrp_GetMediaType),
    SetMediaType: Some(timelinegrp_SetMediaType),
    SetOutputFPS: Some(timelinegrp_SetOutputFPS),
    GetOutputFPS: Some(timelinegrp_GetOutputFPS),
    SetGroupName: Some(timelinegrp_SetGroupName),
    GetGroupName: Some(timelinegrp_GetGroupName),
    SetPreviewMode: Some(timelinegrp_SetPreviewMode),
    GetPreviewMode: Some(timelinegrp_GetPreviewMode),
    SetMediaTypeForVB: Some(timelinegrp_SetMediaTypeForVB),
    GetOutputBuffering: Some(timelinegrp_GetOutputBuffering),
    SetOutputBuffering: Some(timelinegrp_SetOutputBuffering),
    SetSmartRecompressFormat: Some(timelinegrp_SetSmartRecompressFormat),
    GetSmartRecompressFormat: Some(timelinegrp_GetSmartRecompressFormat),
    IsSmartRecompressFormatSet: Some(timelinegrp_IsSmartRecompressFormatSet),
    IsRecompressFormatDirty: Some(timelinegrp_IsRecompressFormatDirty),
    ClearRecompressFormatDirty: Some(timelinegrp_ClearRecompressFormatDirty),
    SetRecompFormatFromSource: Some(timelinegrp_SetRecompFormatFromSource),
};
