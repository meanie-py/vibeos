unsafe fn impl_from_IHTMLTableCell(iface: *mut IHTMLTableCell) -> *mut HTMLTableCell {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTableCell, IHTMLTableCell_iface)) as *mut HTMLTableCell
}
