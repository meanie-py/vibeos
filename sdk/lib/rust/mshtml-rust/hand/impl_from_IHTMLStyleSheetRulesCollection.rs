unsafe fn impl_from_IHTMLStyleSheetRulesCollection(iface: *mut IHTMLStyleSheetRulesCollection) -> *mut HTMLStyleSheetRulesCollection {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleSheetRulesCollection, IHTMLStyleSheetRulesCollection_iface)) as *mut HTMLStyleSheetRulesCollection
}
