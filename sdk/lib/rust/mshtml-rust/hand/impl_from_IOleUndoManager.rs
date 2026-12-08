unsafe fn impl_from_IOleUndoManager(iface: *mut IOleUndoManager) -> *mut UndoManager {
    (iface as *mut u8).sub(core::mem::offset_of!(UndoManager, IOleUndoManager_iface)) as *mut UndoManager
}
