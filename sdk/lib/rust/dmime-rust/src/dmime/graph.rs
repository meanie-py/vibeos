use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dmime);

#[repr(C)]
pub struct tool_entry {
    pub entry: list,
    pub tool: *mut IDirectMusicTool,
    pub delivery: DWORD,
}
pub type Ptool_entry = *mut tool_entry;

#[repr(C)]
pub struct graph {
    pub IDirectMusicGraph_iface: IDirectMusicGraph,
    pub dmobj: dmobject,
    pub ref_: LONG,
    pub tools: list,
}
pub type Pgraph = *mut graph;

const __WINE_DBCL_TRACE: u32 = 3;

unsafe extern "C" fn impl_from_IDirectMusicGraph(iface: *mut IDirectMusicGraph) -> *mut graph {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(graph, IDirectMusicGraph_iface)) as *mut graph;
}

unsafe extern "C" fn impl_from_IPersistStream(iface: *mut IPersistStream) -> *mut graph {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(graph, dmobj.IPersistStream_iface),
    ) as *mut graph;
}

unsafe extern "system" fn graph_QueryInterface(
    iface: *mut IDirectMusicGraph,
    riid: *const IID,
    ret_iface: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut graph = impl_from_IDirectMusicGraph(iface);

    // Diverges from the C, which stores through a NULL `ret_iface`.
    if ret_iface.is_null() {
        return E_POINTER;
    }

    *ret_iface = core::ptr::null_mut();

    if IsEqualIID!(riid, &raw const IID_IUnknown) != 0
        || IsEqualIID!(riid, &raw const IID_IDirectMusicGraph) != 0
    {
        *ret_iface = &raw mut (*This).IDirectMusicGraph_iface as *mut ::core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IDirectMusicObject) != 0 {
        *ret_iface = &raw mut (*This).dmobj.IDirectMusicObject_iface as *mut ::core::ffi::c_void;
    } else if IsEqualIID!(riid, &raw const IID_IPersistStream) != 0 {
        *ret_iface = &raw mut (*This).dmobj.IPersistStream_iface as *mut ::core::ffi::c_void;
    }

    if !(*ret_iface).is_null() {
        IDirectMusicGraph_AddRef(iface);
        return S_OK;
    }

    WARN!(
        "(%p, %s, %p): not found\n",
        This,
        debugstr_guid(riid),
        ret_iface
    );
    return E_NOINTERFACE;
}
unsafe extern "system" fn graph_AddRef(iface: *mut IDirectMusicGraph) -> ULONG {
    let This: *mut graph = impl_from_IDirectMusicGraph(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    if (*__wine_dbch___default).flags as i32
        & ((1 as i32) << __WINE_DBCL_TRACE as i32)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: u32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            (__dbcl) as __wine_debug_class,
            __dbch,
            b"dll/directx/wine/dmime/graph.c\0"
                as *const u8 as *const i8,
            b"graph_AddRef\0" as *const u8 as *const i8,
            83i32,
            b"(%p): %ld\n\0" as *const u8 as *const i8,
            This,
            ref_0,
        );
    }
    return ref_0;
}

unsafe extern "system" fn graph_Release(iface: *mut IDirectMusicGraph) -> ULONG {
    let This: *mut graph = impl_from_IDirectMusicGraph(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    TRACE!("(%p): %ld\n", This, ref_0);

    if ref_0 == 0 {
        let mut entry: *mut tool_entry = core::ptr::null_mut::<tool_entry>();
        let mut next: *mut tool_entry = core::ptr::null_mut::<tool_entry>();

        entry = ((*This).tools.next as *mut u8).offset(
            -(core::mem::offset_of!(tool_entry, entry) as isize),
        ) as *mut tool_entry;
        next = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(tool_entry, entry) as isize),
        ) as *mut tool_entry;
        while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).tools) {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            IDirectMusicTool_Release((*entry).tool);
            free(entry as *mut core::ffi::c_void);
            entry = next;
            next = ((*entry).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(tool_entry, entry) as isize),
            ) as *mut tool_entry;
        }

        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn graph_StampPMsg(
    iface: *mut IDirectMusicGraph,
    msg: *mut DMUS_PMSG,
) -> HRESULT {
    let delivery_flags: DWORD = DMUS_PMSGF_TOOL_IMMEDIATE | DMUS_PMSGF_TOOL_QUEUE | DMUS_PMSGF_TOOL_ATTIME;
    let This: *mut graph = impl_from_IDirectMusicGraph(iface);
    let mut entry: *mut tool_entry = core::ptr::null_mut();
    let mut next: *mut tool_entry = core::ptr::null_mut();
    let mut first: *mut tool_entry = core::ptr::null_mut();

    if msg.is_null() {
        return E_POINTER;
    }

    let off: usize = core::mem::offset_of!(tool_entry, entry);
    first = ((*This).tools.next as *mut u8).offset(-(off as isize)) as *mut tool_entry;
    entry = ((*This).tools.next as *mut u8).offset(-(off as isize)) as *mut tool_entry;
    next = ((*entry).entry.next as *mut u8).offset(-(off as isize)) as *mut tool_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).tools) {
        if (*entry).tool == (*msg).pTool {
            break;
        }
        entry = next;
        next = ((*entry).entry.next as *mut u8).offset(-(off as isize)) as *mut tool_entry;
    }
    if core::ptr::addr_of_mut!((*entry).entry) == core::ptr::addr_of_mut!((*This).tools) {
        next = first;
    }

    if !(*msg).pTool.is_null() {
        IDirectMusicTool_Release((*msg).pTool);
        (*msg).pTool = core::ptr::null_mut();
    }

    if core::ptr::addr_of_mut!((*next).entry) == core::ptr::addr_of_mut!((*This).tools) {
        return DMUS_S_LAST_TOOL;
    }

    if (*msg).pGraph.is_null() {
        (*msg).pGraph = iface;
        IDirectMusicGraph_AddRef((*msg).pGraph);
    }

    (*msg).pTool = (*next).tool;
    IDirectMusicTool_AddRef((*msg).pTool);

    (*msg).dwFlags &= !delivery_flags;
    (*msg).dwFlags |= (*next).delivery;

    return S_OK;
}

unsafe extern "system" fn graph_InsertTool(iface: *mut IDirectMusicGraph, tool: *mut IDirectMusicTool, channels: *mut DWORD, channel_count: DWORD, mut index: LONG) -> HRESULT {
    let This: *mut graph = impl_from_IDirectMusicGraph(iface);
    let mut entry: *mut tool_entry = core::ptr::null_mut::<tool_entry>();
    let mut next: *mut tool_entry = core::ptr::null_mut::<tool_entry>();
    let mut hr: HRESULT = 0;

    if tool.is_null() {
        return E_POINTER;
    }

    next = ((*This).tools.next as *mut u8).sub(core::mem::offset_of!(tool_entry, entry)) as *mut tool_entry;
    while &raw mut (*next).entry != &raw mut (*This).tools {
        if (*next).tool == tool {
            return DMUS_E_ALREADY_EXISTS;
        }
        let fresh16 = index;
        index = index - 1;
        if fresh16 <= 0 {
            break;
        }
        next = ((*next).entry.next as *mut u8).sub(core::mem::offset_of!(tool_entry, entry)) as *mut tool_entry;
    }

    entry = calloc(1 as usize, core::mem::size_of::<tool_entry>()) as *mut tool_entry;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }
    (*entry).tool = tool;
    IDirectMusicTool_AddRef(tool);
    IDirectMusicTool_Init(tool, iface);
    hr = IDirectMusicTool_GetMsgDeliveryType(tool, &raw mut (*entry).delivery);
    if hr < 0 {
        WARN!("Failed to get delivery type from tool %p, hr %#lx\n", tool, hr);
        (*entry).delivery = DMUS_PMSGF_TOOL_IMMEDIATE;
    }
    list_add_before(&raw mut (*next).entry, &raw mut (*entry).entry);

    return S_OK;
}

unsafe extern "system" fn graph_GetTool(
    iface: *mut IDirectMusicGraph,
    mut index: DWORD,
    ret_tool: *mut *mut IDirectMusicTool,
) -> HRESULT {
    let This: *mut graph = impl_from_IDirectMusicGraph(iface);
    let mut entry: *mut tool_entry;

    if ret_tool.is_null() {
        return E_POINTER;
    }

    entry = ((*This).tools.next as *mut u8).sub(core::mem::offset_of!(tool_entry, entry)) as *mut tool_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).tools) {
        let fresh15 = index;
        index = index.wrapping_sub(1);
        if fresh15 == 0 {
            *ret_tool = (*entry).tool;
            IDirectMusicTool_AddRef((*entry).tool);
            return S_OK;
        }
        entry = ((*entry).entry.next as *mut u8).sub(core::mem::offset_of!(tool_entry, entry)) as *mut tool_entry;
    }

    return DMUS_E_NOT_FOUND;
}

unsafe extern "system" fn graph_RemoveTool(iface: *mut IDirectMusicGraph, tool: *mut IDirectMusicTool) -> HRESULT {
    let mut This: *mut graph = impl_from_IDirectMusicGraph(iface);
    let mut entry: *mut tool_entry = core::ptr::null_mut();
    TRACE!("(%p, %p)\n", This, tool);
    if tool.is_null() {
        return E_POINTER;
    }
    entry = ((*This).tools.next as *mut u8).offset(
        -(core::mem::offset_of!(tool_entry, entry) as isize),
    ) as *mut tool_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*This).tools) {
        if (*entry).tool == tool {
            list_remove(core::ptr::addr_of_mut!((*entry).entry));
            IDirectMusicTool_Release((*entry).tool);
            free(entry as *mut core::ffi::c_void);
            return S_OK;
        }
        entry = ((*entry).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(tool_entry, entry) as isize),
        ) as *mut tool_entry;
    }
    return DMUS_E_NOT_FOUND;
}

unsafe extern "system" fn graph_IDirectMusicObject_ParseDescriptor(
    iface: *mut IDirectMusicObject,
    stream: *mut IStream,
    desc: *mut DMUS_OBJECTDESC,
) -> HRESULT {
    let mut riff: chunk_entry = core::mem::zeroed();
    let mut hr: HRESULT;

    if stream.is_null() {
        return E_POINTER;
    }
    if desc.is_null() || (*desc).dwSize as usize != core::mem::size_of::<DMUS_OBJECTDESC>() as usize {
        return E_INVALIDARG;
    }

    hr = stream_get_chunk(stream, core::ptr::addr_of_mut!(riff));
    if hr != S_OK {
        return hr;
    }
    if riff.id != FOURCC_RIFF || riff.type_ != DMUS_FOURCC_TOOLGRAPH_FORM {
        stream_skip_chunk(stream, core::ptr::addr_of_mut!(riff));
        return DMUS_E_CHUNKNOTFOUND;
    }

    hr = dmobj_parsedescriptor(
        stream,
        core::ptr::addr_of_mut!(riff),
        desc,
        (DMUS_OBJ_OBJECT | DMUS_OBJ_NAME | DMUS_OBJ_CATEGORY | DMUS_OBJ_VERSION) as DWORD,
    );
    if hr < 0 {
        return hr;
    }

    (*desc).guidClass = CLSID_DirectMusicGraph;
    (*desc).dwValidData |= DMUS_OBJ_CLASS as DWORD;

    dump_DMUS_OBJECTDESC(desc);
    return S_OK;
}
unsafe extern "system" fn graph_IPersistStream_Load(iface: *mut IPersistStream, stream: *mut IStream) -> HRESULT {
    let mut This: *mut graph = impl_from_IPersistStream(iface);

    FIXME!("(%p, %p): Loading not implemented yet\n", This, stream);

    return IDirectMusicObject_ParseDescriptor(
        core::ptr::addr_of_mut!((*This).dmobj.IDirectMusicObject_iface),
        stream,
        core::ptr::addr_of_mut!((*This).dmobj.desc),
    );
}
#[no_mangle]
pub unsafe extern "C" fn create_dmgraph(riid: *const IID, ret_iface: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut obj: *mut graph = core::ptr::null_mut();
    let mut hr: HRESULT;

    *ret_iface = core::ptr::null_mut();
    obj = calloc(1, core::mem::size_of::<graph>() as usize) as *mut graph;
    if obj.is_null() {
        return E_OUTOFMEMORY;
    }
    (*obj).IDirectMusicGraph_iface.lpVtbl = &raw const graph_vtbl as *const IDirectMusicGraphVtbl;
    (*obj).ref_ = 1;
    dmobject_init(
        &raw mut (*obj).dmobj,
        &raw const CLSID_DirectMusicGraph,
        &raw mut (*obj).IDirectMusicGraph_iface as *mut IUnknown,
    );
    (*obj).dmobj.IDirectMusicObject_iface.lpVtbl = &raw const dmobject_vtbl as *const IDirectMusicObjectVtbl;
    (*obj).dmobj.IPersistStream_iface.lpVtbl = &raw const persiststream_vtbl as *const IPersistStreamVtbl;
    list_init(&raw mut (*obj).tools);

    hr = IDirectMusicGraph_QueryInterface(&raw mut (*obj).IDirectMusicGraph_iface, riid, ret_iface);
    IDirectMusicGraph_Release(&raw mut (*obj).IDirectMusicGraph_iface);

    return hr;
}

// COM vtable tables — generated from graph.c by vtbl_gen.py
/// graph.c:226 `static const IDirectMusicGraphVtbl graph_vtbl`  (slot order: rust:types_amd64.rs)
pub static graph_vtbl: IDirectMusicGraphVtbl = IDirectMusicGraphVtbl {
    QueryInterface: Some(graph_QueryInterface),
    AddRef: Some(graph_AddRef),
    Release: Some(graph_Release),
    StampPMsg: Some(graph_StampPMsg),
    InsertTool: Some(graph_InsertTool),
    GetTool: Some(graph_GetTool),
    RemoveTool: Some(graph_RemoveTool),
};

/// graph.c:270 `static const IDirectMusicObjectVtbl dmobject_vtbl`  (slot order: rust:types_amd64.rs)
pub static dmobject_vtbl: IDirectMusicObjectVtbl = IDirectMusicObjectVtbl {
    QueryInterface: Some(dmobj_IDirectMusicObject_QueryInterface),
    AddRef: Some(dmobj_IDirectMusicObject_AddRef),
    Release: Some(dmobj_IDirectMusicObject_Release),
    GetDescriptor: Some(dmobj_IDirectMusicObject_GetDescriptor),
    SetDescriptor: Some(dmobj_IDirectMusicObject_SetDescriptor),
    ParseDescriptor: Some(graph_IDirectMusicObject_ParseDescriptor),
};

/// graph.c:289 `static const IPersistStreamVtbl persiststream_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static persiststream_vtbl: IPersistStreamVtbl = IPersistStreamVtbl {
    QueryInterface: Some(dmobj_IPersistStream_QueryInterface),
    AddRef: Some(dmobj_IPersistStream_AddRef),
    Release: Some(dmobj_IPersistStream_Release),
    GetClassID: Some(dmobj_IPersistStream_GetClassID),
    IsDirty: Some(unimpl_IPersistStream_IsDirty),
    Load: Some(graph_IPersistStream_Load),
    Save: Some(unimpl_IPersistStream_Save),
    GetSizeMax: Some(unimpl_IPersistStream_GetSizeMax),
};
