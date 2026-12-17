unsafe fn impl_from_IHTMLTableRow(iface: *mut IHTMLTableRow) -> *mut HTMLTableRow {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTableRow, IHTMLTableRow_iface)) as *mut HTMLTableRow
}
