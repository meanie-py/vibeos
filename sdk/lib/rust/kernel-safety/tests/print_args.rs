//! The print macros keep their arguments alive until the text is written, so a
//! pointer into a temporary is good for the whole call, as it is in C.

use std::cell::Cell;

#[macro_use]
#[path = "../../dbgprint-rust/src/macros.rs"]
mod macros;

/// Stands in for the runtime: each function reports how many arguments are still alive.
mod dbgprint {
    pub trait IntoSlot {
        fn into_slot(self) -> u64;
    }
    impl IntoSlot for u64 {
        fn into_slot(self) -> u64 {
            self
        }
    }

    fn alive(slots: &[u64]) -> (usize, usize) {
        (slots.len(), super::ALIVE.get())
    }

    pub fn rust_dbg_print(_: &[u8], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_dbg_print_ex(_: u32, _: u32, _: &[u8], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_kdb_printf(_: &[u8], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_kdbp_print(_: &[u8], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_kdp_dprintf(_: &[u8], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_rtl_string_cb_printf_a(_: *mut u8, _: usize, _: &[u8], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_rtl_string_cb_printf_w(_: *mut u16, _: usize, _: &[u16], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
    pub fn rust_swprintf(_: *mut u16, _: usize, _: &[u16], slots: &[u64]) -> (usize, usize) {
        alive(slots)
    }
}

thread_local! {
    static ALIVE: Cell<usize> = const { Cell::new(0) };
}

/// A temporary whose lifetime shows in `ALIVE`.
struct Text;

impl Text {
    fn new() -> Self {
        ALIVE.set(ALIVE.get() + 1);
        Self
    }
    fn slot(&self) -> u64 {
        0
    }
}

impl Drop for Text {
    fn drop(&mut self) {
        ALIVE.set(ALIVE.get() - 1);
    }
}

#[test]
fn arguments_live_through_the_call() {
    let (a, w) = (std::ptr::null_mut::<u8>(), std::ptr::null_mut::<u16>());
    let t = Text::new;
    assert_eq!(dbg_print!(b"", t().slot(), t().slot()), (2, 2));
    assert_eq!(dbg_print_ex!(1, 2, b"", t().slot()), (1, 1));
    assert_eq!(kdb_printf!(b"", t().slot()), (1, 1));
    assert_eq!(kdbp_print!(b"", t().slot()), (1, 1));
    assert_eq!(kdp_dprintf!(b"", t().slot()), (1, 1));
    assert_eq!(rtl_string_cb_printf_a!(a, 0, b"", t().slot()), (1, 1));
    assert_eq!(rtl_string_cb_printf_w!(w, 0, &[], t().slot()), (1, 1));
    assert_eq!(swprintf!(w, 0, &[], t().slot()), (1, 1));
    assert_eq!(ALIVE.get(), 0);
}
