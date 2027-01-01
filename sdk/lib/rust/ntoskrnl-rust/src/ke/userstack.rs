//! Room on the user stack for a callback's arguments.
//!
//! The stack grows a page at a time, when its guard page is touched. Arguments longer than a page
//! (the text of a WM_SETTEXT) reach past the guard page, so the pages are touched from the top
//! down before anything is written. The C copies at once, and such a callback fails.

use ntkrnl_sys::base::*;
use ntkrnl_sys::ddk::PTEB;
use ntkrnl_sys::probe::{probe_user_buffer_write, safe_copy_raw};

const PAGE: usize = 0x1000;
/// Left alone at the end of the stack: its last page, the guaranteed one and the guard page.
const KEEP: usize = 3 * PAGE;
const USER_MODE: i8 = 1;
const STATUS_STACK_OVERFLOW: NTSTATUS = 0xC000_00FDu32 as NTSTATUS;

/// Makes the stack from `sp` down to `low` writable. Without enough stack for that, none of it is
/// touched and the callback fails.
pub(crate) unsafe fn grow(teb: PTEB, sp: usize, low: usize) -> Result<(), NTSTATUS> {
    let bottom = low & !(PAGE - 1);
    let mut page = sp & !(PAGE - 1);
    if page.saturating_sub(bottom) <= PAGE {
        return Ok(()); // at most one new page, which is the guard page
    }

    let mut reserve = 0usize;
    if !teb.is_null() {
        safe_copy_raw(
            (&raw mut reserve).cast(),
            (&raw const (*teb).DeallocationStack).cast(),
            size_of::<usize>(),
        )?;
    }
    // A stack pointer that isn't on this stack is left to the probe below.
    if (reserve..reserve.saturating_add(KEEP)).contains(&low) || (low < reserve && reserve <= sp) {
        return Err(STATUS_STACK_OVERFLOW);
    }

    while page > bottom {
        page -= PAGE;
        probe_user_buffer_write(page as *const _, 1, 1, USER_MODE)?;
    }
    Ok(())
}
