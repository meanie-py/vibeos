//! The two panic messages `pointer_fault` matches, taken from the pinned toolchain itself: a bump
//! that rewords them fails here instead of turning handled faults back into bugchecks.
//!
//! These panics cannot unwind, so each check runs in a child process and is read from its stderr.
use panic_common::{pointer_fault, STATUS_ACCESS_VIOLATION, STATUS_DATATYPE_MISALIGNMENT};
use std::process::Command;

const CHILD: &str = "PANIC_COMMON_POINTER_CHILD";

fn message_of(which: &str) -> String {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child", "--nocapture", "--test-threads=1"])
        .env(CHILD, which)
        .output()
        .unwrap();
    assert!(!out.status.success(), "{which}: the check did not stop the child");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    // "thread 'child' (pid) panicked at file:line:col:" and then the message on its own line.
    let mut lines = err.lines().skip_while(|l| !l.contains("panicked at"));
    lines.next().unwrap_or_else(|| panic!("{which}: no panic in {err}"));
    lines.next().unwrap().to_owned()
}

/// Does nothing unless `message_of` started it.
#[test]
fn child() {
    let Ok(which) = std::env::var(CHILD) else { return };
    let word = [0u64; 2];
    let p: *const u32 = match which.as_str() {
        "null" => std::ptr::null(),
        _ => word.as_ptr().cast::<u8>().wrapping_add(1).cast(),
    };
    std::hint::black_box(unsafe { *std::hint::black_box(p) });
}

#[test]
fn the_toolchain_still_says_this() {
    assert!(cfg!(debug_assertions), "the checks exist only with debug assertions");
    let null = message_of("null");
    assert_eq!(pointer_fault(&null), Some(STATUS_ACCESS_VIOLATION), "{null}");
    let odd = message_of("misaligned");
    assert_eq!(pointer_fault(&odd), Some(STATUS_DATATYPE_MISALIGNMENT), "{odd}");
}

#[test]
fn other_panics_are_not_pointer_faults() {
    for text in [
        "index out of bounds: the len is 1 but the index is 1",
        "null pointer dereference occurred, says somebody else",
        "unsafe precondition(s) violated: ptr::copy requires that both pointer arguments are aligned and non-null",
        "",
    ] {
        assert_eq!(pointer_fault(text), None, "{text}");
    }
}
