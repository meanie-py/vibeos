// The program behind the two listings here (rustc 1.100.1, i686-pc-windows-gnu, -O, disassembled
// by GNU objdump and llvm-objdump): one function that calls another through the wrong calling
// convention, which the compiler may treat as unreachable, and one whose call never returns.
#![no_std]
#![no_main]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
#[inline(never)]
#[no_mangle]
unsafe extern "system" fn Callee(a: *mut u32) {
    core::ptr::write_volatile(a, 1)
}
#[no_mangle]
pub unsafe extern "C" fn WrongSignature(a: *mut u32) {
    let f: unsafe extern "C" fn(*mut u32) =
        core::mem::transmute(Callee as unsafe extern "system" fn(*mut u32));
    f(a)
}
#[inline(never)]
#[no_mangle]
unsafe extern "C" fn _exit(a: *mut u32, b: u32, c: u32) -> ! {
    loop {
        core::ptr::write_volatile(a, b ^ c)
    }
}
#[no_mangle]
pub unsafe extern "C" fn NeverReturns(a: *mut u32) -> u32 {
    if core::ptr::read_volatile(a) == 7 {
        _exit(a, 1, 2)
    }
    3
}
#[no_mangle]
pub unsafe extern "C" fn mainCRTStartup(a: *mut u32) {
    NeverReturns(a);
}
