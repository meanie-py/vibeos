//! vfchk IMAGE check|fix [ifdirty] [nolock] [failwrite=N]: runs the shipping `VfatChkdsk` with the vendored
//! checker on an image file. `shim/nt.c` stands in for ntdll and the FAT driver, and prints
//! every write, lock and dismount in order.
#![allow(non_snake_case, non_upper_case_globals, static_mut_refs)]
#[path = "../../vfatlib-rust/src/vfatlib/chkdsk.rs"]
mod chkdsk;
mod prelude;
use std::ffi::{c_char, c_int, c_void, CString};

extern "C" {
    static mut shim_refuse_lock: c_int;
    static mut shim_fail_write: c_int;
    fn shim_print(text: *const c_char);
}

unsafe extern "system" fn callback(command: u32, _: u32, _: *mut c_void) -> u8 {
    if command == prelude::VOLUMEINUSE {
        shim_print(c"NT: callback VOLUMEINUSE\n".as_ptr());
    }
    1
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |name: &str| args.iter().skip(2).any(|a| a == name);
    let (check, fix) = (has("check"), has("fix"));
    assert!(
        check != fix,
        "usage: vfchk IMAGE check|fix [ifdirty] [nolock] [failwrite=N]"
    );
    std::env::set_var("VFCHK_IMAGE", &args[1]);

    let mut name: Vec<u16> = r"\??\C:".encode_utf16().collect();
    let length = (name.len() * 2) as u16;
    let mut root = prelude::_UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: name.as_mut_ptr(),
    };
    let none = std::ptr::null_mut();
    let mut status = 0xDEAD_BEEF_u32;
    let answer = unsafe {
        shim_fail_write = args
            .iter()
            .find_map(|a| a.strip_prefix("failwrite="))
            .map_or(0, |n| n.parse().unwrap());
        shim_refuse_lock = has("nolock") as c_int;
        chkdsk::VfatChkdsk(
            &mut root,
            Some(callback),
            fix as u8,
            1,
            has("ifdirty") as u8,
            0,
            none,
            none,
            none,
            none,
            &mut status,
        )
    };
    let line = CString::new(format!("ANSWER {answer} {status:08x}\n")).unwrap();
    unsafe { shim_print(line.as_ptr()) };
}
