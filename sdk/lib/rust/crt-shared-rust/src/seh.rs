//! __TRY/__EXCEPT for cpp.c and except*.c.
//!
//! On the guest these are ntdll-sys's real SEH frames. On a host build, which
//! msvcrt-difftest makes with `cpp` on, there is no SEH and ntdll-sys does not
//! compile, so the stand-ins run the body directly. That is how these bodies
//! ran on the host before their handlers were restored. A fault inside one is
//! a real crash of the harness, which is the right outcome for a harness: it
//! should see the fault, not have it caught.

#[cfg(windows)]
pub use ntdll_sys::seh::{page_fault_try, try_except};

#[cfg(not(windows))]
pub unsafe fn page_fault_try<T, F: FnOnce() -> T>(body: F) -> Option<T> {
    Some(body())
}

#[cfg(not(windows))]
pub unsafe fn try_except<S, F, G>(state: &mut S, body: F, _filter: G) -> Result<(), i32>
where
    F: FnOnce(&mut S),
    G: FnMut(&mut S, *mut core::ffi::c_void) -> i32,
{
    body(state);
    Ok(())
}
