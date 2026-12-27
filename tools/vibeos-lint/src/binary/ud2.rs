use crate::binary::{BinaryContext, CheckOutput};
use rayon::prelude::*;
use regex::Regex;
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What decides this module's per-binary findings (`BinaryContext::memo`).
fn memo_identity() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| crate::binary::rule_identity(&[("binary/ud2.rs", include_bytes!("ud2.rs"))]))
}

const EXPECTED_UD2: &[&str] = &[
    "unwrap_unchecked",
    "unreachable_unchecked",
    "panic_cold",
    "panic_cold_display",
    "panic_nounwind_cold",
    "panic_nounwind",
    "abort",
    "rust_begin_unwind",
    "copy_from_slice_impl",
    "NeverShortCircuit",
    "17compiler_builtins3int3big",
];
const EXPECTED_SPIN: &[&str] = &[
    "rust_begin_unwind",
    "KeBugCheckWithTf",
    "KeBugCheck",
    "xHalHaltSystem",
    "HvValidateHive",
    "ExitProcess",
    "FatalAppExit",
    "FatalExit",
];
// SymCryptFatalHang is vendored SymCrypt's deliberate last-resort fatal spin
// (`fatalInfiniteLoop: goto fatalInfiniteLoop;`, vendor/symcrypt/lib/libmain.c). The scan
// first saw it when bcrypt.dll became a C-only cargo cell and joined the Rust corpus.
const EXPECTED_SPIN_EXACT: &[&str] = &["exit", "SymCryptFatalHang"];
/// The start of a compiler support routine's name: they are built so that a panic is a trap,
/// and a check in one jumps to it.
const INTRINSICS: &[&str] = &[
    "compiler_builtins::",
    "__compilerrt_abort_impl",
    "fmodf",
    "lgamma",
];
/// Library functions that may hold a trap of their own: undefined behaviour is their contract.
const TRAP_IN_BODY: &[&str] = &[
    "core::hint::unreachable_unchecked",
    "core::option::Option::unwrap_unchecked",
    // Core's sort aborts where a caller breaks the bounds it was promised.
    "core::slice::sort::shared::smallsort::insertion_sort_shift_left",
    "core::slice::sort::stable::quicksort::stable_partition",
    "core::slice::sort::unstable::quicksort::quicksort",
    "__rustc::rust_begin_unwind",
];
/// Functions that never return, by the exact name `callee_name` gives them: a trap behind a
/// call to one only closes that path. A caller's `-> !` is no proof (one said so of
/// `RtlAssert`, which returns), so each of ours names the file that defines it, and, where
/// that definition isn't itself `-> !`, what it ends in: a call, `loop` for one that nothing
/// leaves, a closure's text, or the switch to another stack in assembly. A test reads both there. An
/// empty file is Rust's own library. A name that starts with `::` is one that the generated
/// C++ classes of every crate define alike.
const NEVER_RETURNS: &[(&str, &str, &str)] = &[
    ("__rustc::rust_begin_unwind", "", ""),
    ("alloc::alloc::handle_alloc_error", "", ""),
    ("alloc::raw_vec::capacity_overflow", "", ""),
    ("alloc::raw_vec::handle_error", "", ""),
    ("core::hint::unreachable_unchecked", "", ""),
    (
        "core::hint::unreachable_unchecked::precondition_check",
        "",
        "",
    ),
    (
        "core::num::imp::int_log10::panic_for_nonpositive_argument",
        "",
        "",
    ),
    ("core::option::expect_failed", "", ""),
    ("core::option::unwrap_failed", "", ""),
    ("core::panicking::assert_failed", "", ""),
    ("core::panicking::assert_failed_inner", "", ""),
    ("core::panicking::panic", "", ""),
    ("core::panicking::panic_bounds_check", "", ""),
    ("core::panicking::panic_cannot_unwind", "", ""),
    (
        "core::panicking::panic_const::panic_const_div_by_zero",
        "",
        "",
    ),
    (
        "core::panicking::panic_const::panic_const_div_overflow",
        "",
        "",
    ),
    (
        "core::panicking::panic_const::panic_const_rem_by_zero",
        "",
        "",
    ),
    (
        "core::panicking::panic_const::panic_const_rem_overflow",
        "",
        "",
    ),
    ("core::panicking::panic_fmt", "", ""),
    ("core::panicking::panic_in_cleanup", "", ""),
    (
        "core::panicking::panic_misaligned_pointer_dereference",
        "",
        "",
    ),
    ("core::panicking::panic_nounwind", "", ""),
    ("core::panicking::panic_nounwind_fmt", "", ""),
    ("core::panicking::panic_nounwind_nobacktrace", "", ""),
    ("core::panicking::panic_null_pointer_dereference", "", ""),
    ("core::panicking::panic_null_reference_constructed", "", ""),
    ("core::result::unwrap_failed", "", ""),
    (
        "core::slice::copy_from_slice_impl::len_mismatch_fail",
        "",
        "",
    ),
    ("core::slice::index::RangeError::report", "", ""),
    ("core::slice::index::slice_index_fail", "", ""),
    (
        "core::slice::sort::shared::smallsort::panic_on_ord_violation",
        "",
        "",
    ),
    ("core::str::slice_error_fail", "", ""),
    ("core::str::slice_error_fail_rt", "", ""),
    (
        "::cpp_classes::cpp_pure_virtual_call",
        "browseui-rust/src/browseui/cpp_classes.rs",
        "",
    ),
    ("panic_common::halt", "panic-common/src/lib.rs", ""),
    ("panic_common::panic_common", "panic-common/src/lib.rs", ""),
    (
        "vibeos_unwind_resume_fallback",
        "panic-common/src/lib.rs",
        "",
    ),
    ("KeBugCheck", "ntoskrnl-rust/src/ke/bug.rs", ""),
    ("KeBugCheckEx", "ntoskrnl-rust/src/ke/bug.rs", ""),
    ("abort", "msvcrt-crt-rust/src/msvcrt/exit.rs", "_exit"),
    (
        "_amsg_exit",
        "msvcrt-crt-rust/src/msvcrt/exit.rs",
        "_aexit_rtn",
    ),
    ("_assert", "msvcrt-crt-rust/src/msvcrt/exit.rs", "_wassert"),
    ("_exit", "msvcrt-crt-rust/src/msvcrt/exit.rs", ""),
    ("_wassert", "msvcrt-crt-rust/src/msvcrt/exit.rs", "_exit"),
    ("exit", "msvcrt-crt-rust/src/msvcrt/exit.rs", "ExitProcess"),
    ("_invoke_watson", "ucrt-rust/src/invalid_parameter.rs", ""),
    ("terminate", "ucrt-rust/src/misc/terminate.rs", ""),
    (
        "ucrt_rust::startup::assert::assert_to_stderr",
        "ucrt-rust/src/startup/assert.rs",
        "",
    ),
    (
        "ucrt_rust::startup::exit::common_exit_terminate",
        "ucrt-rust/src/startup/exit.rs",
        "",
    ),
    (
        "ucrt_rust::startup::exit::exit_or_terminate_process",
        "ucrt-rust/src/startup/exit.rs",
        "",
    ),
    (
        "ucrt_rust::startup::thread::common_end_thread",
        "ucrt-rust/src/startup/thread.rs",
        "",
    ),
    ("longjmp", "setjmp-rt/src/lib.rs", ""),
    ("__longjmp_nounwind", "setjmp-rt/src/lib.rs", ""),
    (
        "windowscodecs_rust::windowscodecs::setjmp_guard::wincodecs_longjmp",
        "windowscodecs-rust/src/windowscodecs/setjmp_guard.rs",
        "",
    ),
    ("ExitProcess", "kernel32-rust/src/proc_getters.rs", ""),
    ("ExitThread", "kernel32-rust/src/client/thread.rs", ""),
    (
        "FreeLibraryAndExitThread",
        "kernel32-rust/src/client/loader.rs",
        "ExitThread",
    ),
    (
        "kernel32_rust::client::except::run_under_top_level_handler",
        "kernel32-rust/src/client/except.rs",
        "",
    ),
    (
        "RpcRaiseException",
        "rpcrt4-rust/src/rpcrt4/rpcrt4_main.rs",
        "",
    ),
    (
        "RtlRaiseStatus",
        "rtl-diag/src/exception.rs",
        "RtlRaiseStatus",
    ),
    ("__rustc::__rust_alloc_error_handler", "", ""),
    ("<alloc::vec::Vec<_, _>>::remove::assert_failed", "", ""),
    (
        "<alloc::vec::Vec<_, _>>::swap_remove::assert_failed",
        "",
        "",
    ),
    ("KeBugCheckWithTf", "ntoskrnl-rust/src/ke/bug.rs", ""),
    ("KiIdleLoop", "ntoskrnl-rust/src/ke/amd64/stubs.rs", ""),
    (
        "ntoskrnl_rust::ke::waitdep::violation",
        "ntoskrnl-rust/src/ke/waitdep.rs",
        "",
    ),
    (
        "ntoskrnl_rust::mm::freelist::invalid_user_pfn",
        "ntoskrnl-rust/src/mm/freelist.rs",
        "",
    ),
    (
        "ntoskrnl_rust::mm::freelist::MmGetLRUFirstUserPage::{closure#0}::{closure#0}",
        "ntoskrnl-rust/src/mm/freelist.rs",
        "|| invalid_user_pfn(",
    ),
    (
        "ntoskrnl_rust::mm::freelist::MmGetLRUNextUserPage::{closure#0}::{closure#0}",
        "ntoskrnl-rust/src/mm/freelist.rs",
        "|| invalid_user_pfn(",
    ),
    ("ExRaiseStatus", "ntoskrnl-rust/src/shim_exports.rs", ""),
    (
        "ntkrnl_sys::inline::ke::ExRaiseStatus",
        "ntkrnl-sys/src/inline/ke.rs",
        "",
    ),
    (
        "ExRaiseAccessViolation",
        "ex-rust/src/harderr.rs",
        "RtlRaiseStatus",
    ),
    (
        "ExRaiseDatatypeMisalignment",
        "ex-rust/src/harderr.rs",
        "RtlRaiseStatus",
    ),
    (
        "cc_rust::pin::CcMapData::{closure#3}",
        "cc-rust/src/pin.rs",
        "|code| ExRaiseStatus(code)",
    ),
    (
        "cc_rust::pin::CcpPinData::{closure#3}",
        "cc-rust/src/pin.rs",
        "|code| ExRaiseStatus(code)",
    ),
    (
        "KiExceptionExit",
        "../../../ntoskrnl/ke/amd64/trap.S",
        "mov rsp, rcx",
    ),
    (
        "KiUserCallbackExit",
        "../../../ntoskrnl/ke/amd64/usercall_asm.S",
        "mov rsp, rcx",
    ),
    (
        "KiCallbackReturn",
        "../../../ntoskrnl/ke/amd64/usercall_asm.S",
        "mov rsp, rcx",
    ),
    (
        "KiSwitchToBootStack",
        "../../../ntoskrnl/ke/amd64/boot.S",
        "mov rsp, rcx",
    ),
    (
        "__longjmp_noframe",
        "../vcruntime/amd64/__longjmp_noframe.s",
        "mov rsp, [rcx + JbRsp]",
    ),
    (
        "PopGracefulShutdown",
        "po-rust/src/poshtdwn.rs",
        "PopShutdownSystem",
    ),
    (
        "PopShutdownSystem",
        "po-rust/src/poshtdwn.rs",
        "KeBugCheckEx",
    ),
    ("PopShutdownHandler", "po-rust/src/poshtdwn.rs", "loop"),
    ("HalpReboot", "hal-rust/src/x86/reboot.rs", ""),
    ("Reboot", "freeldr-rust/src/uefildr.rs", ""),
    ("OptionMenuReboot", "freeldr-rust/src/custom.rs", "Reboot"),
    ("CdRaiseStatus", "cdfs-rust/src/ddk_shims.rs", ""),
    (
        "CdRaiseStatusEx",
        "cdfs-rust/src/cddata.rs",
        "ntkrnl_sys::ddk::ExRaiseStatus",
    ),
    ("CdBugCheck", "cdfs-rust/src/ddk_shims.rs", "KeBugCheckEx"),
    ("FatRaiseStatus", "fastfat-rust/src/seh.rs", ""),
    ("FatNormalizeAndRaiseStatus", "fastfat-rust/src/seh.rs", ""),
    (
        "fastfat_rust::fsctrl::raise_expected_or_invalid_user_buffer",
        "fastfat-rust/src/fsctrl.rs",
        "",
    ),
    (
        "FatBugCheck",
        "../../../drivers/filesystems/fastfat/rust_cohab_stub.c",
        "for(;;);",
    ),
    (
        "FatBugCheckExceptionFilter",
        "fastfat-rust/src/fatdata.rs",
        "FatBugCheck",
    ),
    ("DesktopThreadMain", "win32k-rust/src/desktop.rs", "loop"),
    (
        "Wow64pLongJmp",
        "wow64-rust/src/wow64/wow64_callback.rs",
        "",
    ),
    ("runProg", "tftpd-rust/src/tftpd/tftpd_cpp_h.rs", "loop"),
    (
        "msiexec_rust::msiexec::msiexec::ShowUsage",
        "msiexec-rust/src/msiexec/msiexec.rs",
        "ExitProcess",
    ),
    (
        "CLRMetaHost_ExitProcess",
        "mscoree-rust/src/mscoree/metahost.rs",
        "ExitProcess",
    ),
    (
        "winlogon_rust::winlogon::WinMain::{closure#1}",
        "winlogon-rust/src/winlogon.rs",
        "let WaitForever = || -> ! {",
    ),
];
/// Traps that someone has looked at, each with the reason it is right: the image, the function and
/// how many of them it has on amd64, i386 and arm64. One more or one fewer is a finding, so that
/// a trap that is new in the same function is looked at too, and an entry goes with its trap.
const KNOWN_SITES: &[(&str, &str, [usize; 3])] = &[
    // `match fvf & D3DFVF_POSITION_MASK` (0xe): the jump table is indexed by an EVEN value,
    // so LLVM points its impossible odd slots at a `ud2` placed after the `ret` -- an
    // unreachable switch target, not a CC/signature fold (disassembled 2026-11-04, i386
    // and amd64). The C compiles the same switch to a table whose holes are its default.
    ("ddraw.dll", "get_flexible_vertex_size", [1, 1, 0]),
    // `get_view_table` returns null for a view type that no constructor makes, after an ERR.
    (
        "wbemprox.dll",
        "wbemprox_rust::wbemprox::class::enum_class_object_Next",
        [1, 1, 0],
    ),
    (
        "wbemprox.dll",
        "wbemprox_rust::wbemprox::class::class_object_GetObjectText",
        [1, 1, 0],
    ),
    // From here on they came with Rust 1.100, each looked at in the machine code (2026-12-25).
    // One trap in each of the two instances, for bytes and for UTF-16. The conversion
    // character has two jump tables: no slot of the first leads to the trap. The second has
    // four that do ('C', 'S', 'c', 's'), but it stands behind a jump that is always taken
    // (`movb $1, %al; testb %al, %al; jne`), for a character above 0xff.
    (
        "ntoskrnl.exe",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 0, 0],
    ),
    (
        "ntkrnlmp.exe",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 0, 0],
    ),
    (
        "rosload.exe",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 0, 0],
    ),
    (
        "ntdll.dll",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 2, 0],
    ),
    (
        "acpi.sys",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 0, 0],
    ),
    (
        "classpnp.sys",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 0, 0],
    ),
    (
        "winsrv.dll",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 2, 0],
    ),
    (
        "win32k.sys",
        "cnt_rust::cabi::streamout::streamout_impl",
        [2, 0, 0],
    ),
    // `dtStyle & (DT_VCENTER | DT_BOTTOM)` (0xc): only slots 0, 4, 8 and 12 can occur, and
    // none of them leads to the trap; with both bits set the code goes on.
    (
        "comctl32.dll",
        "comctl32_rust::comctl32::button::BUTTON_CalcLabelRect",
        [1, 1, 0],
    ),
    (
        "user32.dll",
        "user32_rust::controls::button::BUTTON_CalcLabelRect",
        [1, 1, 0],
    ),
    // `bar & PCI_ADDRESS_MEMORY_TYPE_MASK` (6): only the odd slots lead to the trap, and they
    // cannot occur. 6 is reserved, but a device can answer it: it goes where no branch is taken.
    ("pci.sys", "pci_rust::pdo::PdoGetRangeLength", [1, 0, 0]),
    // `current_block` is 0, 1, 3 or 4; the table has a slot for 2, which nothing sets.
    ("setuplib.dll", "FindSupportedSystemPartition", [1, 1, 0]),
    // Behind "Format ... not found", for a format id that wined3d's own table always holds.
    (
        "d3dwine.dll",
        "wined3d_adapter_gl_init_format_info",
        [1, 1, 0],
    ),
];
fn column(arch: &str) -> Option<usize> {
    ["amd64", "i386", "arm64"].iter().position(|a| *a == arch)
}
/// Images that `KNOWN_SITES` lists for this arch and the scan did not see: nothing counted them.
fn not_scanned(scanned: &BTreeSet<String>, arch: &str) -> BTreeSet<&'static str> {
    KNOWN_SITES
        .iter()
        .filter(|(image, _, counts)| {
            column(arch).is_some_and(|c| counts[c] > 0) && !scanned.contains(*image)
        })
        .map(|(image, ..)| *image)
        .collect()
}
/// The entries of `KNOWN_SITES` for one image whose number is not the one found in it.
fn miscounted(image: &str, found: &[Value], arch: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (of, function, counts) in KNOWN_SITES.iter().filter(|(of, ..)| *of == image) {
        let listed = column(arch).map_or(0, |c| counts[c]);
        let here = found
            .iter()
            .filter(|f| f["expected"] != true && f["known_cgu"] == true)
            .filter(|f| {
                f["function"]
                    .as_str()
                    .is_some_and(|f| callee_name(f, arch) == *function)
            })
            .count();
        if here != listed {
            out.push(format!(
                "{of}: {function}: {here} found, KNOWN_SITES says {listed}"
            ));
        }
    }
    out
}
fn regexes() -> &'static [Regex; 7] {
    static R: OnceLock<[Regex; 7]> = OnceLock::new();
    R.get_or_init(|| {
        [
            Regex::new(r"^([0-9a-f]+)\s+<(.+)>:").unwrap(),
            Regex::new(r"^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+b\s+0x([0-9a-f]+)\b").unwrap(),
            Regex::new(r"^\s*([0-9a-f]+):\s+0f 0b\s+ud2").unwrap(),
            Regex::new(r"\b(?:call\w*|bl)\s+.*<(.+?)>").unwrap(),
            Regex::new(r"\bint\s+\$0x29\b").unwrap(),
            Regex::new(r"^\s*[0-9a-f]+:").unwrap(),
            // The caller's stack cleanup, by size also as `pop`s of scratch registers.
            // GNU objdump writes `add $0xc,%esp`, llvm-objdump `addl $0xc, %esp`.
            Regex::new(r"\baddl?\s+\$0x[0-9a-f]+,\s*%esp|\bpopl?\s+%e[acd]x\s*$").unwrap(),
        ]
    })
}
fn has_any(s: &str, items: &[&str]) -> bool {
    items.iter().any(|x| s.contains(x))
}
/// A symbol as the lists above write it: no decoration, no hash, no generic arguments.
fn callee_name(symbol: &str, arch: &str) -> String {
    let full = crate::binary::normalize_symbol(symbol.to_string(), arch, true);
    let mut out = String::new();
    let mut rest = full.as_str();
    while let Some(at) = rest.find("::<") {
        out.push_str(&rest[..at]);
        let mut depth = 0;
        let end = rest[at + 2..].char_indices().find(|&(_, c)| {
            depth += i32::from(c == '<') - i32::from(c == '>');
            depth == 0
        });
        let Some((end, _)) = end else {
            return full; // unbalanced: not a path of ours
        };
        rest = &rest[at + 2 + end + 1..];
    }
    out + rest
}
fn never_returns(symbol: &str, arch: &str) -> bool {
    let name = callee_name(symbol, arch);
    NEVER_RETURNS
        .iter()
        .any(|(n, _, _)| name == *n || (n.starts_with("::") && name.ends_with(n)))
}
/// Whether a function's own body may hold a trap that no call stands before.
fn may_trap(symbol: &str, arch: &str) -> bool {
    let name = callee_name(symbol, arch);
    TRAP_IN_BODY.contains(&name.as_str())
        || INTRINSICS.iter().any(|p| name.starts_with(p))
        || (name.starts_with('<') && name.contains("compiler_builtins::"))
        // C++'s deleting destructor of a class that nothing may delete.
        || (name.starts_with("_ZN") && ["D0Ev", "D1Ev", "D2Ev"].iter().any(|d| name.ends_with(d)))
}
fn objdump(
    ctx: &BinaryContext,
    tool: &str,
    path: &Path,
    timeout_label: &str,
) -> Result<String, String> {
    let args = vec!["-d".to_string(), path.to_string_lossy().into_owned()];
    ctx.command(tool, &args)
        .map_err(|e| format!("{}: {}", timeout_label, e))
}
/// An i386 jump table stands in the code, and an entry of 0x0b0f reads as `ud2`. Entries are
/// aligned, and the rest of this one is `00 00`; behind a real `ud2` on such an address stands
/// code or its padding, never two zero bytes (a table begins on a boundary of its own).
fn is_jump_table_entry(arch: &str, addr: &str, next: Option<&String>) -> bool {
    static ZEROES: OnceLock<Regex> = OnceLock::new();
    let zeroes = ZEROES.get_or_init(|| Regex::new(r"^\s*[0-9a-f]+:\s+00 00\s").unwrap());
    arch == "i386"
        && u64::from_str_radix(addr, 16).is_ok_and(|a| a % 4 == 0)
        && next.is_some_and(|line| zeroes.is_match(line))
}
fn facts(lines: impl Iterator<Item = String>, arch: &str, binary: Option<&str>) -> Vec<Value> {
    let r = regexes();
    let driver = binary.is_some();
    let mut out = Vec::new();
    let mut current = String::new();
    let mut prev_call: Option<String> = None;
    let mut prev_fast = false;
    let mut lines = lines.peekable();
    while let Some(line) = lines.next() {
        if let Some(c) = r[0].captures(&line) {
            current = c[2].to_string();
            prev_call = None;
            // scan_ud2's kernel path carries its immediately previous instruction across labels;
            // the driver path resets call adjacency but deliberately retains fastfail state.
            continue;
        }
        if current.is_empty() {
            continue;
        }
        let (hit, addr) = if arch == "arm64" {
            if let Some(c) = r[1].captures(&line) {
                (c[1] == c[2], c[1].to_string())
            } else {
                (false, String::new())
            }
        } else if let Some(c) = r[2].captures(&line) {
            (true, c[1].to_string())
        } else {
            (false, String::new())
        };
        if hit && driver && is_jump_table_entry(arch, &addr, lines.peek()) {
            continue;
        }
        if !hit {
            if r[5].is_match(&line) {
                prev_fast = r[4].is_match(&line);
            }
            if let Some(c) = r[3].captures(&line) {
                prev_call = Some(c[1].to_string());
            } else if !line.trim().is_empty() && !r[6].is_match(&line) && !line.contains("nop") {
                prev_call = None;
            }
            continue;
        }
        let expected = if driver || arch != "arm64" {
            prev_fast
                || prev_call.as_deref().is_some_and(|s| never_returns(s, arch))
                || may_trap(&current, arch)
                || (arch == "arm64"
                    && (has_any(&current, EXPECTED_UD2)
                        || has_any(&current, EXPECTED_SPIN)
                        || EXPECTED_SPIN_EXACT.contains(&current.as_str())))
        } else {
            has_any(&current, EXPECTED_SPIN) || EXPECTED_SPIN_EXACT.contains(&current.as_str())
        };
        let image = binary.unwrap_or("ntoskrnl.exe");
        let name = callee_name(&current, arch);
        let known = KNOWN_SITES
            .iter()
            .any(|(k, f, _)| *k == image && *f == name);
        let mut item =
            json!({"address":addr,"function":current,"expected":expected,"known_cgu":known});
        if let Some(b) = binary {
            item["binary"] = json!(b);
        }
        out.push(item);
        // scan_ud2 stores every instruction in prev_insn, including a hit; driver facts keep
        // prev_fastfail unchanged when the current instruction itself is a hit.
        if !driver && r[5].is_match(&line) {
            prev_fast = r[4].is_match(&line);
        }
    }
    out
}
/// The traps nothing can reach: right behind an unconditional `ret` or `jmp` (or behind such
/// a trap), with no direct jump or call to them in the image and no value in it that a
/// pointer or a jump table would hold for them.
fn unreachable_traps(listing: &str, image: &[u8], arch: &str) -> HashSet<u64> {
    static R: OnceLock<[Regex; 5]> = OnceLock::new();
    let [insn, end, target, reads_table, table_start] = R.get_or_init(|| {
        [
            Regex::new(r"^\s*([0-9a-f]+):\s").unwrap(),
            Regex::new(r"\t(?:rex\.W )?(?:ret[lq]?|jmp[lq]?)(?:\s|$)").unwrap(),
            Regex::new(r"\t(?:j\w+|call\w*|loop\w*)\s+(?:0x)?([0-9a-f]+)\b").unwrap(),
            Regex::new(r"\t(?:rex\.W )?jmp[lq]?\s+\*").unwrap(),
            Regex::new(r"\tleaq?\s.*\(%rip\).*#\s+(?:0x)?([0-9a-f]+)\b").unwrap(),
        ]
    });
    let hex = |s: &str| u64::from_str_radix(s, 16).ok();
    // Every candidate, with where its function's own jump tables may count from: on i386
    // that is the address a `call` to the next instruction leaves (position-independent code),
    // on amd64 a table's own start, which a `lea` takes.
    let mut found: HashMap<u64, usize> = HashMap::new();
    let mut functions: Vec<(HashSet<u64>, bool)> = vec![Default::default()];
    let (mut ended, mut called) = (false, None);
    for line in listing.lines() {
        if regexes()[0].is_match(line) {
            functions.push(Default::default());
            (ended, called) = (false, None);
            continue;
        }
        let Some(at) = insn.captures(line).and_then(|c| hex(&c[1])) else {
            continue;
        };
        let this = functions.len() - 1;
        if called == Some(at) {
            functions[this].0.insert(at);
        }
        functions[this].1 |= reads_table.is_match(line);
        if let Some(table) = table_start.captures(line).and_then(|c| hex(&c[1])) {
            functions[this].0.insert(table);
        }
        called = target.captures(line).and_then(|c| hex(&c[1]));
        if regexes()[2].is_match(line) {
            if ended {
                found.insert(at, this);
            }
        } else {
            ended = end.is_match(line);
        }
    }
    if found.is_empty() {
        return HashSet::new();
    }
    for line in listing.lines() {
        if let Some(to) = target.captures(line).and_then(|c| hex(&c[1])) {
            found.remove(&to);
        }
    }
    let word = |at: usize| {
        let bytes = image.get(at..at + 4)?;
        Some(u32::from_le_bytes(bytes.try_into().unwrap()))
    };
    let Some(header) = word(0x3c).map(|h| h as usize) else {
        return HashSet::new();
    };
    let base = if arch == "i386" {
        word(header + 52).map(u64::from)
    } else {
        word(header + 48)
            .zip(word(header + 52))
            .map(|(l, h)| u64::from(l) | u64::from(h) << 32)
    };
    let Some(base) = base else {
        return HashSet::new();
    };
    let sections = usize::from(word(header + 4).map_or(0, |w| (w >> 16) as u16));
    let first = header + 24 + word(header + 20).map_or(0, |w| w as u16 as usize);
    found.retain(|_, f| !functions[*f].1 || !functions[*f].0.is_empty());
    // Where each section stands: its address, its bytes and whether it is code. Debug
    // information (a long name, which starts with `/`) is never loaded: nothing jumps by it.
    let mut loaded = Vec::new();
    for section in (0..sections).map(|i| first + 40 * i) {
        let (Some(at), Some(size), Some(raw), Some(flags)) = (
            word(section + 12),
            word(section + 16),
            word(section + 20),
            word(section + 36),
        ) else {
            return HashSet::new();
        };
        let Some(bytes) = image.get(raw as usize..raw as usize + size as usize) else {
            return HashSet::new();
        };
        if image[section] != b'/' {
            loaded.push((base + u64::from(at), bytes, flags & 0x20 != 0));
        }
    }
    let mut hit = HashSet::new();
    // An address may stand anywhere, also inside an instruction. One relative to the image is
    // a small number, which code holds by chance: it counts only in tables, and aligned.
    let width = if arch == "i386" { 4 } else { 8 };
    let mut distances = HashMap::<u32, Vec<u64>>::new();
    for (&trap, f) in found.iter().filter(|_| arch == "i386") {
        for from in &functions[*f].0 {
            let distance = trap.wrapping_sub(*from) as u32;
            distances.entry(distance).or_default().push(trap);
        }
    }
    let mut tables: HashSet<u64> = functions.iter().flat_map(|f| &f.0).copied().collect();
    for label in listing.lines().filter_map(|l| regexes()[0].captures(l)) {
        if let Some(function) = hex(&label[1]) {
            tables.remove(&function); // a `lea` of a function's address, not of a table's
        }
    }
    const LONGEST_TABLE: u64 = 1 << 16;
    let instructions = OnceCell::new();
    let is_instruction = |at: u64| {
        instructions
            .get_or_init(|| {
                let at = |l| insn.captures(l).and_then(|c| hex(&c[1]));
                listing.lines().filter_map(at).collect::<HashSet<u64>>()
            })
            .contains(&at)
    };
    for (at, bytes, code) in loaded {
        for value in bytes.windows(width) {
            let mut full = [0; 8];
            full[..width].copy_from_slice(value);
            let value = u64::from_le_bytes(full);
            if found.contains_key(&value) {
                hit.insert(value);
            }
        }
        for (i, entry) in bytes.chunks_exact(4).enumerate() {
            let entry = u32::from_le_bytes(entry.try_into().unwrap());
            if !code && found.contains_key(&(base + u64::from(entry))) {
                hit.insert(base + u64::from(entry));
            }
            if arch == "i386" {
                hit.extend(distances.get(&entry).into_iter().flatten());
                continue;
            }
            // An entry is the distance from its table's start, which stands before it, on a
            // boundary of its own: text that a `lea` takes has any address, and then the number
            // is there by chance. So it is where an entry before it leads to no instruction.
            let here = at + 4 * i as u64;
            let is_table = |table: u64| {
                table >= at
                    && bytes[(table - at) as usize..4 * i]
                        .chunks_exact(4)
                        .map(|e| i32::from_le_bytes(e.try_into().unwrap()))
                        .all(|e| is_instruction(table.wrapping_add(e as u64)))
            };
            for &trap in found.keys() {
                let table = trap.wrapping_sub(entry as i32 as u64);
                if table % 4 == 0
                    && table <= here
                    && here - table < LONGEST_TABLE
                    && tables.contains(&table)
                    && is_table(table)
                {
                    hit.insert(trap);
                }
            }
        }
    }
    found.retain(|trap, _| !hit.contains(trap));
    found.into_keys().collect()
}
fn scan_one(
    ctx: &BinaryContext,
    tool: &str,
    path: &Path,
    arch: &str,
) -> Result<Vec<Value>, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    judge(ctx, tool, path, arch, Some(&name))
}
/// The traps of one image; `binary` is None for the kernel.
fn judge(
    ctx: &BinaryContext,
    tool: &str,
    path: &Path,
    arch: &str,
    binary: Option<&str>,
) -> Result<Vec<Value>, String> {
    let listing = objdump(ctx, tool, path, "objdump failed")?;
    let mut found = facts(listing.lines().map(str::to_string), arch, binary);
    if arch != "arm64" && found.iter().any(|f| f["expected"] != true) {
        let image = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let dead = unreachable_traps(&listing, &image, arch);
        for f in &mut found {
            let at = f["address"]
                .as_str()
                .and_then(|a| u64::from_str_radix(a, 16).ok());
            if at.is_some_and(|a| dead.contains(&a)) {
                f["expected"] = json!(true);
            }
        }
    }
    Ok(found)
}
fn tool_names(ctx: &BinaryContext, arch: &str, nm: bool) -> Vec<String> {
    let base = match (arch, nm) {
        ("arm64", false) => vec!["aarch64-w64-mingw32-objdump", "llvm-objdump"],
        ("amd64", false) => vec!["x86_64-w64-mingw32-objdump", "llvm-objdump"],
        ("i386", false) => vec!["i686-w64-mingw32-objdump", "llvm-objdump"],
        ("arm64", true) => vec!["aarch64-w64-mingw32-nm", "llvm-nm"],
        ("amd64", true) => vec!["x86_64-w64-mingw32-nm", "llvm-nm"],
        ("i386", true) => vec!["i686-w64-mingw32-nm", "llvm-nm"],
        (_, false) => vec!["llvm-objdump"],
        (_, true) => vec!["llvm-nm"],
    };
    let mut out: Vec<String> = base.iter().map(|x| x.to_string()).collect();
    let bundled = ctx_tool_dir(ctx);
    for x in base {
        out.push(format!("{}/{}", bundled, x));
    }
    out
}
fn ctx_tool_dir(ctx: &BinaryContext) -> String {
    ctx.root
        .join(".build-tools/llvm-mingw/bin")
        .to_string_lossy()
        .into_owned()
}
fn find_tool(ctx: &BinaryContext, arch: &str, nm: bool) -> Option<String> {
    for p in tool_names(ctx, arch, nm) {
        if ctx.command(&p, &["--version".into()]).is_ok() {
            return Some(p);
        }
    }
    None
}
fn is_rust(ctx: &BinaryContext, identity: &str, nm: &str, p: &Path) -> Result<Value, String> {
    let params = json!({"path": p, "tool": nm});
    ctx.memo("scan_ud2:is_rust", identity, &params, || {
        let o = ctx.command(nm, &[p.to_string_lossy().into_owned()])?;
        Ok(json!(o.contains("rust_begin_unwind")))
    })
}
fn kernel_facts(
    ctx: &BinaryContext,
    identity: &str,
    obj: &str,
    kernel: &Path,
    arch: &str,
) -> Result<Value, String> {
    let params = json!({"path": kernel, "tool": obj, "arch": arch});
    ctx.memo("scan_ud2:kernel", identity, &params, || {
        Ok(json!(judge(ctx, obj, kernel, arch, None)?))
    })
}
fn find_rust_binaries(
    ctx: &BinaryContext,
    nm: &str,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    let corpus = ctx.binaries(
        &[".sys", ".dll", ".exe", ".drv"],
        &[
            "boot/stripped",
            "boot/ramdisk",
            "boot/ramdisk-overlay",
            "livecd",
            "bootcd",
            "CMakeFiles",
            "host-tools",
        ],
    )?;
    let corpus_paths = corpus.clone();
    let paths: Vec<PathBuf> = corpus
        .into_iter()
        .filter(|p| p.file_name().is_none_or(|n| n != "ntoskrnl.exe"))
        .collect();
    let found: Vec<Result<Option<PathBuf>, String>> = paths
        .par_iter()
        .map(|p| {
            // Memoized: only this answer is needed, not every binary's symbol table again.
            let rust = is_rust(ctx, memo_identity(), nm, p)?
                .as_bool()
                .ok_or("findings cache for scan_ud2:is_rust: not a bool")?;
            Ok(rust.then(|| p.clone()))
        })
        .collect();
    let mut bins = Vec::new();
    for v in found {
        if let Some(p) = v? {
            bins.push(p)
        }
    }
    Ok((bins, corpus_paths))
}
fn classify(findings: &[Value]) -> (Vec<&Value>, Vec<&Value>, Vec<&Value>) {
    let mut e = vec![];
    let mut k = vec![];
    let mut u = vec![];
    for f in findings {
        if f["expected"] == true {
            e.push(f)
        } else if f["known_cgu"] == true {
            k.push(f)
        } else {
            u.push(f)
        }
    }
    (e, k, u)
}
fn print_driver(out: &mut String, title: &str, fs: &[Value]) {
    if fs.is_empty() {
        return;
    }
    out.push_str(&format!("  {} ({}):\n", title, fs.len()));
    for f in fs {
        out.push_str(&format!(
            "    {}: 0x{}: {}{}\n",
            f["binary"].as_str().unwrap_or(""),
            f["address"].as_str().unwrap_or(""),
            f["function"].as_str().unwrap_or(""),
            if f["known_cgu"] == true {
                "  (known)"
            } else {
                "  *** BUG ***"
            }
        ));
    }
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let arch = ctx.arch.as_str();
    let kernel = ctx.build_dir.join("ntoskrnl/ntoskrnl.exe");
    // An arch without a kernel has only the sweep over its programs and DLLs.
    let has_kernel = vibeos_build::provenance::has_kernel(arch);
    if has_kernel && !kernel.exists() {
        return Err(format!("ERROR: {} not found", kernel.display()));
    }
    let obj = find_tool(ctx, arch, false).ok_or_else(|| "ERROR: No objdump found".to_string())?;
    let (findings, driver_bad, driver_known, miscounts, unseen, corpus_count, bins_count) =
        rayon::scope(|_| -> Result<_, String> {
            let k: Vec<Value> = if has_kernel {
                let k = kernel_facts(ctx, memo_identity(), &obj, &kernel, arch)?;
                serde_json::from_value(k)
                    .map_err(|e| format!("findings cache for scan_ud2:kernel: {e}"))?
            } else {
                Vec::new()
            };
            let nm = find_tool(ctx, arch, true)
                .ok_or_else(|| "no nm found — driver sweep cannot run".to_string())?;
            let (bins, corpus) = find_rust_binaries(ctx, &nm)?;
            let all: Vec<Result<(Vec<String>, Vec<Value>), String>> = bins
                .par_iter()
                .map(|p| {
                    let params = json!({"path": p, "tool": obj, "arch": arch});
                    ctx.memo("scan_ud2", memo_identity(), &params, || {
                        Ok(json!(scan_one(ctx, &obj, p, arch)?))
                    })
                    .and_then(|v| {
                        serde_json::from_value::<Vec<Value>>(v)
                            .map_err(|e| format!("findings cache for scan_ud2: {e}"))
                    })
                    .map(|v| {
                        let image = p.file_name().unwrap_or_default().to_string_lossy();
                        (miscounted(&image, &v, arch), v)
                    })
                })
                .collect();
            let mut bad = Vec::new();
            let mut known = Vec::new();
            let mut miscounts = if has_kernel {
                miscounted("ntoskrnl.exe", &k, arch)
            } else {
                Vec::new()
            };
            for x in all {
                let (counted, found) = x?;
                miscounts.extend(counted);
                for f in found.into_iter().filter(|f| f["expected"] != true) {
                    if f["known_cgu"] == true {
                        known.push(f)
                    } else {
                        bad.push(f)
                    }
                }
            }
            let mut scanned: BTreeSet<String> = bins
                .iter()
                .filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
                .collect();
            if has_kernel {
                scanned.insert("ntoskrnl.exe".into());
            }
            let unseen = not_scanned(&scanned, arch);
            Ok((k, bad, known, miscounts, unseen, corpus.len(), bins.len()))
        })?;
    let (expected, known, unexpected) = classify(&findings);
    let mut stdout = String::new();
    let kind = if arch == "arm64" {
        "branch-to-self spins"
    } else {
        "ud2 instructions"
    };
    let hint = if arch == "arm64" {
        "unintended infinite loop (arm64 'idle hang' signature)"
    } else {
        "likely LLVM miscompilation"
    };
    stdout.push_str(&format!(
        "Scanning {} ({}) for {}...\n",
        if has_kernel {
            kernel.display().to_string()
        } else {
            "programs and DLLs".into()
        },
        arch,
        kind
    ));
    if !expected.is_empty() {
        stdout.push_str(&format!(
            "\n  Expected ({} — {}):\n",
            expected.len(),
            if arch == "arm64" {
                "panic/halt spins"
            } else {
                "unreachable panic paths"
            }
        ));
        for f in &expected {
            stdout.push_str(&format!(
                "    0x{}: {}\n",
                f["address"].as_str().unwrap_or(""),
                f["function"].as_str().unwrap_or("")
            ));
        }
    }
    if !known.is_empty() {
        stdout.push_str(&format!(
            "\n  Known sites ({} — each with its reason in KNOWN_SITES):\n",
            known.len()
        ));
        for f in &known {
            stdout.push_str(&format!(
                "    0x{}: {}  (known)\n",
                f["address"].as_str().unwrap_or(""),
                f["function"].as_str().unwrap_or("")
            ));
        }
    }
    if !unexpected.is_empty() {
        stdout.push_str(&format!(
            "\n  UNEXPECTED ({} — {}):\n",
            unexpected.len(),
            hint
        ));
        for f in &unexpected {
            stdout.push_str(&format!(
                "    0x{}: {}  *** BUG ***\n",
                f["address"].as_str().unwrap_or(""),
                f["function"].as_str().unwrap_or("")
            ));
        }
    }
    if findings.is_empty() {
        stdout.push_str(&format!("  No {} found.\n", kind));
    }
    if arch == "arm64" {
        stdout.push_str("\n  NOTE: arm64 has no instruction-level UB trap (trap-unreachable off);\n  the captures(none)/UB class is SILENT here and is gated at source by\n  tools/lint_kernel.py — this scan only covers branch-to-self spins.\n");
    }
    stdout.push_str(&format!(
        "\nTotal: {} {} ({} expected, {} known CGU, {} unexpected)\n",
        findings.len(),
        kind.split_whitespace().next().unwrap_or(""),
        expected.len(),
        known.len(),
        unexpected.len()
    ));
    let mut driver_out = String::new();
    print_driver(&mut driver_out, "Known residuals", &driver_known);
    print_driver(
        &mut driver_out,
        &format!(
            "UNEXPECTED driver {} (§9.99 CC/sig-mismatch fold)",
            if arch == "arm64" { "spins" } else { "ud2" }
        ),
        &driver_bad,
    );
    stdout.push_str(&format!("\nDriver sweep: {} Rust-containing binaries scanned of {} in corpus\n  corpus basis: build tree (the livecd DAG re-rolls every shipped binary each build)\n",bins_count,corpus_count));
    stdout.push_str(&driver_out);
    if !unseen.is_empty() {
        let names: Vec<_> = unseen.into_iter().collect();
        stdout.push_str(&format!(
            "  Listed in KNOWN_SITES but not scanned: {}\n",
            names.join(", ")
        ));
    }
    if !miscounts.is_empty() {
        stdout.push_str(&format!(
            "  KNOWN SITES that do not match ({}), look at the function again:\n",
            miscounts.len()
        ));
        for m in &miscounts {
            stdout.push_str(&format!("    {m}\n"));
        }
    }
    if driver_bad.is_empty() && driver_known.is_empty() {
        stdout.push_str(&format!(
            "  No unexpected driver {}.\n",
            if arch == "arm64" { "spins" } else { "ud2" }
        ));
    }
    if corpus_count == 0 {
        return Err(format!(
            "empty binary corpus for {} — nothing was swept.",
            ctx.build_dir.display()
        ));
    }
    let new = !unexpected.is_empty() || !driver_bad.is_empty();
    let failed = new || !miscounts.is_empty();
    if new {
        stdout.push_str(&format!(
            "\nFAILED: Unexpected {} found — {}!\n",
            if arch == "arm64" {
                "branch-to-self spin"
            } else {
                "ud2"
            },
            hint
        ));
    } else if failed {
        stdout.push_str("\nFAILED: KNOWN_SITES does not match the images (see above)\n");
    } else {
        stdout.push_str("\nPASSED: All findings are in expected or known-CGU locations.\n");
    }
    Ok(CheckOutput::new(stdout, if failed { 1 } else { 0 }).reading(corpus_count, vec![]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remembered_answers_keep_their_findings_and_every_input_misses() {
        use crate::binary::tests::assert_memo_misses_on_every_input as check;
        let bad = "0046b360 <MmBad>:\n  46b360: 0f 0b ud2\n";
        assert_eq!(facts(bad.lines().map(str::to_owned), "i386", None)[0]["expected"], false);
        check("0046b360 <MmBad>:\n  46b360: c3 retl\n", bad, &|c, id, tool, p| {
            kernel_facts(c, id, tool, p, "i386").unwrap()
        });
        check("T main\n", "T rust_begin_unwind\n", &|c, id, tool, p| {
            is_rust(c, id, tool, p).unwrap()
        });
    }
    #[test]
    fn x86_expected_and_unexpected_ud2() {
        let input="0046b350 <__ZN4core4hint21unreachable_unchecked17h0123456789abcdefE>:\n  46b350: 0f 0b ud2\n0046b360 <MmBad>:\n  46b360: 0f 0b ud2\n";
        let f = facts(input.lines().map(str::to_owned), "i386", None);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0]["expected"], true);
        assert_eq!(f[1]["expected"], false);
    }
    #[test]
    fn arm64_self_branch_classifies_terminal_only() {
        let input="00001000 <KeBugCheck>:\n    1000: d503201f b 0x1000\n00001004 <Worker>:\n    1004: d503201f b 0x1004\n00001008 <exit>:\n    1008: d503201f b 0x1008\n";
        let f = facts(input.lines().map(str::to_owned), "arm64", None);
        assert_eq!(f.len(), 3);
        assert_eq!(f[0]["expected"], true);
        assert_eq!(f[1]["expected"], false);
        assert_eq!(f[2]["expected"], true);
    }
    #[test]
    fn ddraw_jump_table_hole_is_a_known_residual() {
        let input = "0001 <_get_flexible_vertex_size>:\n  1: c3 retl\n  2: 0f 0b ud2\n";
        let f = facts(input.lines().map(str::to_owned), "i386", Some("ddraw.dll"));
        assert_eq!(f.len(), 1);
        assert_eq!(f[0]["known_cgu"], true);
        let other = facts(input.lines().map(str::to_owned), "i386", Some("d3d9.dll"));
        assert_eq!(other[0]["known_cgu"], false, "the residual is ddraw's alone");
    }
    #[test]
    fn a_known_site_is_known_in_its_own_image_only() {
        let known = |symbol: &str, binary: Option<&str>| {
            let input = format!("0001 <{symbol}>:\n  1: c3 retq\n  2: 0f 0b ud2\n");
            facts(input.lines().map(str::to_owned), "amd64", binary)[0]["known_cgu"] == true
        };
        let generic = "_RINvNtNtCsaxE1Oj5E5zu_8cnt_rust4cabi9streamout14streamout_implhEB6_";
        assert!(known(generic, None), "the kernel is scanned without a name");
        assert!(known(generic, Some("win32k.sys")));
        assert!(!known(generic, Some("mountmgr.sys")));
        assert!(!known("FindSupportedSystemPartition", None));
    }
    #[test]
    fn a_known_site_is_counted_in_its_image() {
        let traps = |n: usize| {
            let mut input = "0001 <FindSupportedSystemPartition>:\n  1: c3 retq\n".to_string();
            input.push_str(&"  2: 0f 0b ud2\n".repeat(n));
            facts(
                input.lines().map(str::to_owned),
                "amd64",
                Some("setuplib.dll"),
            )
        };
        for (n, right) in [(0, false), (1, true), (2, false)] {
            let wrong = miscounted("setuplib.dll", &traps(n), "amd64");
            assert_eq!(wrong.is_empty(), right, "{n}: {wrong:?}");
        }
        assert!(miscounted("setuplib.dll", &[], "arm64").is_empty());
        assert!(miscounted("another.dll", &[], "amd64").is_empty());
        let all = not_scanned(&BTreeSet::new(), "i386");
        assert!(all.contains("setuplib.dll") && !all.contains("pci.sys"));
        let one = BTreeSet::from(["setuplib.dll".to_string()]);
        assert_eq!(not_scanned(&one, "i386").len(), all.len() - 1);
    }
    #[test]
    fn a_caller_that_cleans_the_stack_before_the_trap() {
        for (call, clean) in [
            ("calll\t0x40c910", "addl\t$0xc, %esp"),
            ("call   40c910", "add    $0xc,%esp"),
        ] {
            let judge = |callee: &str| {
                let input = format!(
                    "004014e0 <_f>:\n  4014f2: e8 19 b4 00 00\t{call} <{callee}>\n  \
                     4014f7: 83 c4 0c\t{clean}\n  4014fa: 0f 0b\tud2\n"
                );
                let f = facts(input.lines().map(str::to_owned), "i386", Some("x.dll"));
                f[0]["expected"].as_bool().unwrap()
            };
            assert!(judge("__RNvNtCs1_4core9panicking9panic_fmt"), "{clean}");
            assert!(!judge("_memcpy"), "{clean}");
            assert!(!judge("_RtlAssert@16"), "{clean}");
        }
    }
    #[test]
    fn names_compare_without_decoration_hash_or_generics() {
        for (symbol, want) in [
            ("__exit", "_exit"),
            ("_RpcRaiseException@4", "RpcRaiseException"),
            (
                "__ZN4core9panicking9panic_fmt17hb6081ba0f0486feeE",
                "core::panicking::panic_fmt",
            ),
            (
                "__RINvNtCscfaBvTLkYCt_4core9panicking13assert_failedjjEB4_",
                "core::panicking::assert_failed",
            ),
        ] {
            assert_eq!(callee_name(symbol, "i386"), want);
        }
        assert!(never_returns("__exit", "i386"));
        for other in ["_atexit", "_RtlAssert@16", "_my_abort", "__cexit"] {
            assert!(!never_returns(other, "i386"), "{other}");
        }
    }
    /// A real program's trap in place of a call with the wrong convention is found, and the
    /// one behind a call that never returns isn't, from either disassembler.
    #[test]
    fn a_fold_is_found_beside_a_call_that_never_returns() {
        for listing in [
            include_str!("../../tests/data/ud2/gnu-objdump.txt"),
            include_str!("../../tests/data/ud2/llvm-objdump.txt"),
        ] {
            let judged: Vec<_> =
                facts(listing.lines().map(str::to_owned), "i386", Some("fold.exe"))
                    .iter()
                    .map(|f| {
                        (
                            f["function"].as_str().unwrap().to_owned(),
                            f["expected"] == true,
                        )
                    })
                    .collect();
            let want = [
                ("_NeverReturns".to_owned(), true),
                ("_WrongSignature".to_owned(), false),
                ("_mainCRTStartup".to_owned(), true), // _NeverReturns inlined
            ];
            assert_eq!(judged, want);
        }
    }
    /// A trap behind a `ret` counts as unreachable until something leads to it: a jump, a
    /// pointer, or a jump table's entry in either of the forms the compilers write.
    #[test]
    fn a_trap_behind_a_ret_is_dead_only_if_nothing_leads_there() {
        const BASE: u64 = 0x40_0000;
        // One section, file offset 0x200, at BASE + 0x1000; `held` stands 0x40 into it.
        let image = |arch: &str, held: &[u8]| {
            let mut b = vec![0u8; 0x300];
            b[0x3c] = 0x80;
            b[0x86] = 1; // one section
            b[0x94] = 0x60; // optional header's size
            let base = if arch == "i386" { 0x80 + 52 } else { 0x80 + 48 };
            b[base..base + 4].copy_from_slice(&(BASE as u32).to_le_bytes());
            for (at, v) in [(12, 0x1000u32), (16, 0x100), (20, 0x200)] {
                let at = 0x80 + 24 + 0x60 + at;
                b[at..at + 4].copy_from_slice(&v.to_le_bytes());
            }
            b[0x240..0x240 + held.len()].copy_from_slice(held);
            b
        };
        let code = |before: &str, end: &str| {
            format!(
                "00401000 <_f>:\n  401000:\te8 00\tcall   401005 <_f+0x5>\n  401005:\t5b\tpop    %ebx\n  \
                 {before}401010:\tc3\t{end}\n  401011:\t0f 0b\tud2\n  401013:\t0f 0b\tud2\n"
            )
        };
        let dead = |arch: &str, listing: &str, held: &[u8]| {
            let found = unreachable_traps(listing, &image(arch, held), arch);
            (found.contains(&0x401011), found.contains(&0x401013))
        };
        let table = "401008:\tff\tjmp    *%ebx\n  ";
        for arch in ["i386", "amd64"] {
            for end in ["ret", "retl\t$0x8", "jmp    401000 <_f>"] {
                assert_eq!(
                    dead(arch, &code("", end), &[]),
                    (true, true),
                    "{arch} {end}"
                );
            }
            for end in ["pop    %ebp", "jne    401000 <_f>", "call   402000 <_g>"] {
                assert_eq!(
                    dead(arch, &code("", end), &[]),
                    (false, false),
                    "{arch} {end}"
                );
            }
            for jump in ["je     401011 <_f+0x11>", "jne\t0x401011 <_f+0x11>"] {
                let listing = code(&format!("401008:\t74\t{jump}\n  "), "ret");
                assert_eq!(dead(arch, &listing, &[]), (false, true), "{arch} {jump}");
            }
            let at = |v: u32| v.to_le_bytes();
            let pointer = dead(arch, &code("", "ret"), &0x40_1011u64.to_le_bytes());
            assert_eq!(pointer, (false, true), "{arch}: a pointer");
            assert_eq!(
                dead(arch, &code("", "ret"), &at(0x1011)),
                (false, true),
                "{arch}: an rva"
            );
        }
        // i386 counts from the address behind the `call`, amd64 from the table's start.
        let i386 = dead("i386", &code(table, "ret"), &0xcu32.to_le_bytes());
        assert_eq!(i386, (false, true));
        let entry = 0x40_1011u32.wrapping_sub(0x40_1040);
        let first = 0x40_1010u32.wrapping_sub(0x40_1040);
        let entries = [first.to_le_bytes(), entry.to_le_bytes()].concat();
        for start in [
            "lea    0x3b(%rip),%rcx        # 401040 <.rdata>",
            "leaq\t0x3b(%rip), %rcx  # 0x401040",
        ] {
            let listing = code(&format!("401006:\t48\t{start}\n  {table}"), "ret");
            assert_eq!(dead("amd64", &listing, &entries), (false, true), "{start}");
            assert_eq!(dead("amd64", &listing, &[]), (true, true), "{start}");
        }
        // The same number behind one that leads to no instruction is no entry.
        let text = [*b"text", entry.to_le_bytes()].concat();
        let lea = "401006:\t48\tlea    0x3b(%rip),%rcx        # 401040 <.rdata>\n  ";
        let listing = code(&format!("{lea}{table}"), "ret");
        assert_eq!(dead("amd64", &listing, &text), (true, true));
        // The same number behind a function that some code takes the address of is no entry.
        let listing = code(
            &format!("401006:\t48\tlea    0x3b(%rip),%rcx        # 401040 <_g>\n  {table}"),
            "ret",
        );
        let listing = format!("{listing}00401040 <_g>:\n  401040:\tc3\tret\n");
        assert_eq!(dead("amd64", &listing, &entries), (true, true));
        // Nor is it one of a table that would start between two entries.
        let entry = 0x40_1011u32.wrapping_sub(0x40_103e);
        let listing = code(
            &format!("401006:\t48\tlea    0x39(%rip),%rcx        # 40103e <.rdata>\n  {table}"),
            "ret",
        );
        assert_eq!(dead("amd64", &listing, &entry.to_le_bytes()), (true, true));
        // Nor is it one where no code takes a table's start.
        assert_eq!(dead("amd64", &code("", "ret"), &entries), (true, true));
        // A jump through a register that no known form explains leaves the trap unexpected.
        let unknown = code(table, "ret").replace("call   401005", "call   402000");
        for arch in ["i386", "amd64"] {
            assert_eq!(dead(arch, &unknown, &[]), (false, false), "{arch}");
        }
    }
    /// What follows a Rust function's name: is it `-> !`, or does it end as the entry says?
    fn definition_shows(name: &str, after: &str, ends_in: &str) -> bool {
        let signature = &after[..after.find(['{', ';']).unwrap()];
        let body = &after[..after.find("\n}").unwrap_or(after.len())];
        if name.ends_with('}') {
            return body.contains(ends_in); // a closure
        }
        if ends_in.is_empty() {
            return signature.trim_end().ends_with("-> !");
        }
        if ends_in == "loop" {
            return body.rsplit_once("\n    loop {").is_some_and(|(_, rest)| {
                let inside = &rest[..rest.find("\n    }").unwrap_or(rest.len())];
                !["break", "return", "?;"].iter().any(|w| inside.contains(w))
            });
        }
        let code: String = body
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .flat_map(|l| [l, "\n"])
            .collect();
        let last = code.trim_end().trim_end_matches(';');
        let last = last.rsplit([';', '}']).next().unwrap();
        last.lines().any(|l| l.trim_start().starts_with(ends_in))
    }
    /// Each entry's definition is `-> !`, or ends in what the entry names.
    #[test]
    fn what_never_returns_is_defined_so() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk/lib/rust");
        for (name, file, ends_in) in NEVER_RETURNS.iter().filter(|e| !e.1.is_empty()) {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let short = name.split("::{closure").next().unwrap();
            let short = short.rsplit("::").next().unwrap();
            let shown = if file.ends_with(".rs") {
                text.match_indices(&format!("fn {short}")).any(|(at, m)| {
                    let after = &text[at + m.len()..];
                    after.starts_with(['(', '<']) && definition_shows(name, after, ends_in)
                })
            } else {
                // Assembly or C: the routine that starts there holds it.
                let starts = [
                    format!("\n{short}:"),
                    format!("\n.PROC {short}\n"),
                    format!("VOID {short}("),
                ];
                starts
                    .iter()
                    .filter_map(|s| text.find(s.as_str()))
                    .any(|at| {
                        let body = &text[at + 1..];
                        let end = ["\n.ENDP", "\n}", "\nPUBLIC ", "\n.PROC ", "\nEND"];
                        let end = end.iter().filter_map(|e| body.find(e)).min();
                        body[..end.unwrap_or(body.len())].contains(ends_in)
                    })
            };
            assert!(shown, "{name}: {file} doesn't show it");
        }
    }
    #[test]
    fn a_jump_table_entry_is_not_an_instruction() {
        let at = |addr: &str, next: &str| {
            let input = format!("1000 <_Play@16>:\n  {addr}: 0f 0b  \tud2\n  1022: {next}\n");
            facts(input.lines().map(str::to_owned), "i386", Some("gdi32.dll")).len()
        };
        assert_eq!(at("1020", "00 00     \taddb\t%al, (%eax)"), 0);
        assert_eq!(at("1020", "cc        \tint3"), 1, "a real one, aligned");
        assert_eq!(
            at("101f", "00 00     \taddb\t%al, (%eax)"),
            1,
            "no entry starts here"
        );
    }
    #[test]
    fn driver_noreturn_and_known_exception() {
        let input="0001 <Bad>:\n  1: e8 00 call 2 <KeBugCheck>\n  6: 0f 0b ud2\n0002 <FindSupportedSystemPartition>:\n  2: 0f 0b ud2\n";
        let f = facts(
            input.lines().map(str::to_owned),
            "i386",
            Some("setuplib.dll"),
        );
        assert_eq!(f.len(), 2);
        assert_eq!(f[0]["expected"], true);
        assert_eq!(f[1]["known_cgu"], true);
    }
    #[test]
    fn fastfail_preceding_ud2_is_expected() {
        let input = "0001 <Bad>:\n  1: cd 29 int $0x29\n  3: 0f 0b ud2\n";
        let f = facts(input.lines().map(str::to_owned), "i386", None);
        assert_eq!(f[0]["expected"], true);
    }
    #[test]
    fn the_x86_kernel_is_judged_like_every_other_image() {
        let input = "0001 <___udivti3>:\n  1: 0f 0b ud2\n0002 <Good>:\n  2: e8 00 call 3 <KeBugCheck>\n  7: 0f 0b ud2\n0009 <Bad>:\n  9: e8 00 call 3 <KeBugCheckLater>\n  e: 0f 0b ud2\n";
        for binary in [None, Some("x.sys")] {
            let judged: Vec<_> = facts(input.lines().map(str::to_owned), "i386", binary)
                .iter()
                .map(|f| f["expected"] == true)
                .collect();
            assert_eq!(judged, [false, true, false], "{binary:?}"); // a name alone allows nothing
        }
    }
    #[test]
    fn arm64_kernel_and_driver_have_distinct_allow_sets() {
        let input = "0001 <abort>:\n    1: d503201f b 0x1\n";
        let kernel = facts(input.lines().map(str::to_owned), "arm64", None);
        let driver = facts(input.lines().map(str::to_owned), "arm64", Some("x.sys"));
        assert_eq!(kernel[0]["expected"], false);
        assert_eq!(driver[0]["expected"], true);
    }
}
