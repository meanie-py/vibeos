unsafe fn impl_from_IHTMLTable(iface: *mut IHTMLTable) -> *mut HTMLTable {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTable, IHTMLTable_iface)) as *mut HTMLTable
}
