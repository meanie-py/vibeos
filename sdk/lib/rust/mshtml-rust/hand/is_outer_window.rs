unsafe fn is_outer_window(window: *mut HTMLWindow) -> BOOL {
    (core::ptr::addr_of_mut!((*(*window).outer_window).base) == window) as BOOL
}
