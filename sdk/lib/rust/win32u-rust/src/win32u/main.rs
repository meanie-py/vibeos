use crate::prelude::*;

// win32ss/win32u/main.c's DLL_EXPORT define has no Rust counterpart (nothing here is
// exported by it): win32u.spec's exports are the syscall stubs in sys-stubs.S, which stay
// asm. Only DllMain is code.

#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            // attach to process
            // return FALSE to fail DLL load
        }
        DLL_PROCESS_DETACH => {
            // detach from process
        }
        DLL_THREAD_ATTACH => {
            // attach to thread
        }
        DLL_THREAD_DETACH => {
            // detach from thread
        }
        _ => {}
    }
    return (TRUE) as BOOL; // succesful
}
