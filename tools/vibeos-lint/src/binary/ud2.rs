use crate::binary::{BinaryContext, CheckOutput};
use rayon::prelude::*;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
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
/// that definition isn't itself `-> !`, the call it ends in; a test reads both there. An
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
];
/// Traps that someone has looked at, each with the reason it is right: the binary and the function.
const KNOWN_SITES: &[(&str, &str)] = &[
    ("rosload.exe", "LoadAndBootWindowsCommon"),
    ("freeldr.exe", "LoadAndBootWindowsCommon"),
    // `match fvf & D3DFVF_POSITION_MASK` (0xe): the jump table is indexed by an EVEN value,
    // so LLVM points its impossible odd slots at a `ud2` placed after the `ret` -- an
    // unreachable switch target, not a CC/signature fold (disassembled 2026-11-04, i386
    // and amd64). The C compiles the same switch to a table whose holes are its default.
    ("ddraw.dll", "get_flexible_vertex_size"),
    // `get_view_table` returns null for a view type that no constructor makes, after an ERR.
    (
        "wbemprox.dll",
        "wbemprox_rust::wbemprox::class::enum_class_object_Next",
    ),
    (
        "wbemprox.dll",
        "wbemprox_rust::wbemprox::class::class_object_GetObjectText",
    ),
    // Table data in the code section: a word that reads as a branch to itself (arm64).
    ("kbda2.dll", "kbdlayouts_rust::kbda2::key_names"),
    ("kbda3.dll", "kbdlayouts_rust::kbda3::key_names"),
    ("kbdfa.dll", "kbdlayouts_rust::kbdfa::ligatures"),
    ("kbdus.dll", "kbdlayouts_rust::kbdus::key_names"),
];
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
fn facts(lines: impl Iterator<Item = String>, arch: &str, binary: Option<&str>) -> Vec<Value> {
    let r = regexes();
    let driver = binary.is_some();
    let mut out = Vec::new();
    let mut current = String::new();
    let mut prev_call: Option<String> = None;
    let mut prev_fast = false;
    for line in lines {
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
        let expected = if driver {
            prev_fast
                || prev_call.as_deref().is_some_and(|s| never_returns(s, arch))
                || may_trap(&current, arch)
                || (arch == "arm64"
                    && (has_any(&current, EXPECTED_UD2)
                        || has_any(&current, EXPECTED_SPIN)
                        || EXPECTED_SPIN_EXACT.contains(&current.as_str())))
        } else if arch == "arm64" {
            has_any(&current, EXPECTED_SPIN) || EXPECTED_SPIN_EXACT.contains(&current.as_str())
        } else {
            // Kernel x86 is intentionally narrow: only named unreachable stubs and an
            // immediately preceding int $0x29 are trusted here.
            has_any(&current, EXPECTED_UD2) || prev_fast
        };
        let known = binary.is_some_and(|b| {
            let name = callee_name(&current, arch);
            KNOWN_SITES.iter().any(|(k, f)| *k == b && *f == name)
        });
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
    static R: OnceLock<[Regex; 4]> = OnceLock::new();
    let [insn, end, target, reads_table] = R.get_or_init(|| {
        [
            Regex::new(r"^\s*([0-9a-f]+):\s").unwrap(),
            Regex::new(r"\t(?:rex\.W )?(?:ret[lq]?|jmp[lq]?)(?:\s|$)").unwrap(),
            Regex::new(r"\t(?:j\w+|call\w*|loop\w*)\s+(?:0x)?([0-9a-f]+)\b").unwrap(),
            Regex::new(r"\t(?:rex\.W )?jmp[lq]?\s+\*").unwrap(),
        ]
    });
    let hex = |s: &str| u64::from_str_radix(s, 16).ok();
    // Every candidate, with where its function's own jump tables may count from: on i386
    // that is the address a `call` to the next instruction leaves (position-independent code).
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
    if arch == "i386" {
        found.retain(|_, f| !functions[*f].1 || !functions[*f].0.is_empty());
        // An address may stand anywhere, also inside an instruction; a jump table's distance
        // is a small number, so it counts only aligned and in what the program loads.
        let (mut addresses, mut distances) = (HashMap::new(), HashMap::<u32, Vec<u64>>::new());
        for (&trap, f) in &found {
            addresses.insert(trap as u32, trap);
            addresses.insert(trap.wrapping_sub(base) as u32, trap);
            for from in &functions[*f].0 {
                distances
                    .entry(trap.wrapping_sub(*from) as u32)
                    .or_default()
                    .push(trap);
            }
        }
        for bytes in image.windows(4) {
            if let Some(trap) = addresses.get(&u32::from_le_bytes(bytes.try_into().unwrap())) {
                found.remove(trap);
            }
        }
        for section in (0..sections).map(|i| first + 40 * i) {
            let (Some(size), Some(raw)) = (word(section + 16), word(section + 20)) else {
                return HashSet::new();
            };
            // A name that starts with `/` is a long one: debug information.
            if image.get(section) == Some(&b'/') {
                continue;
            }
            for offset in (0..size as usize).step_by(4) {
                let Some(entry) = word(raw as usize + offset) else {
                    break;
                };
                for trap in distances.get(&entry).into_iter().flatten() {
                    found.remove(trap);
                }
            }
        }
        return found.into_keys().collect();
    }
    // amd64: a pointer is 8 bytes, an address in the image's tables 4, and a jump table's
    // entry the distance from the table's start, which stands before it in the same section.
    let rvas: HashSet<u32> = found.keys().map(|t| t.wrapping_sub(base) as u32).collect();
    let mut hit = HashSet::new();
    for bytes in image.windows(8) {
        let value = u64::from_le_bytes(bytes.try_into().unwrap());
        if found.contains_key(&value) {
            hit.insert(value);
        }
        if rvas.contains(&(value as u32)) {
            hit.insert(base + u64::from(value as u32));
        }
    }
    const LONGEST_TABLE: u64 = 1 << 16;
    for section in (0..sections).map(|i| first + 40 * i) {
        let (Some(at), Some(size), Some(raw)) =
            (word(section + 12), word(section + 16), word(section + 20))
        else {
            return HashSet::new();
        };
        for offset in (0..size as usize).step_by(4) {
            let Some(entry) = word(raw as usize + offset) else {
                break;
            };
            let here = base + u64::from(at) + offset as u64;
            for &trap in found.keys() {
                let table = trap.wrapping_sub(entry as i32 as u64);
                if table <= here && here - table < LONGEST_TABLE && table % 4 == 0 {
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
    let listing = objdump(ctx, tool, path, "objdump failed")?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut found = facts(listing.lines().map(str::to_string), arch, Some(&name));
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
        let text = objdump(ctx, obj, kernel, "objdump failed")?;
        Ok(json!(facts(text.lines().map(str::to_string), arch, None)))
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
    let (findings, driver_bad, driver_known, corpus_count, bins_count) =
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
            let all: Vec<Result<Vec<Value>, String>> = bins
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
                })
                .collect();
            let mut bad = Vec::new();
            let mut known = Vec::new();
            for x in all {
                for f in x?.into_iter().filter(|f| f["expected"] != true) {
                    if f["known_cgu"] == true {
                        known.push(f)
                    } else {
                        bad.push(f)
                    }
                }
            }
            Ok((k, bad, known, corpus.len(), bins.len()))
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
            "\n  Known CGU ud2 ({} — rustc CGU partitioning bug, non-blocking):\n",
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
    let failed = !unexpected.is_empty() || !driver_bad.is_empty();
    if failed {
        stdout.push_str(&format!(
            "\nFAILED: Unexpected {} found — {}!\n",
            if arch == "arm64" {
                "branch-to-self spin"
            } else {
                "ud2"
            },
            hint
        ));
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
        let input="0046b350 <_panic_cold>:\n  46b350: 0f 0b ud2\n0046b360 <MmBad>:\n  46b360: 0f 0b ud2\n";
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
        let amd64 = dead(
            "amd64",
            &code(table, "ret"),
            &[[0; 4], entry.to_le_bytes()].concat(),
        );
        assert_eq!(amd64, (false, true));
        // A jump through a register that no known form explains leaves the trap unexpected.
        let unknown = code(table, "ret").replace("call   401005", "call   402000");
        assert_eq!(dead("i386", &unknown, &[]), (false, false));
    }
    /// Each entry's definition is `-> !`, or its last statement is the call the entry names.
    #[test]
    fn what_never_returns_is_defined_so() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk/lib/rust");
        for (name, file, ends_in) in NEVER_RETURNS.iter().filter(|e| !e.1.is_empty()) {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let short = name.rsplit("::").next().unwrap();
            let shown = text.match_indices(&format!("fn {short}")).any(|(at, m)| {
                let after = &text[at + m.len()..];
                if !after.starts_with(['(', '<']) {
                    return false;
                }
                let signature = &after[..after.find(['{', ';']).unwrap()];
                if ends_in.is_empty() {
                    return signature.trim_end().ends_with("-> !");
                }
                let body = &after[..after.find("\n}").unwrap_or(after.len())];
                let last = body.trim_end().trim_end_matches(';');
                let last = last.rsplit([';', '}']).next().unwrap();
                last.lines().any(|l| l.trim_start().starts_with(ends_in))
            });
            assert!(shown, "{name}: {file} doesn't show it");
        }
    }
    #[test]
    fn driver_noreturn_and_known_exception() {
        let input="0001 <Bad>:\n  1: e8 00 call 2 <KeBugCheck>\n  6: 0f 0b ud2\n0002 <LoadAndBootWindowsCommon>:\n  2: 0f 0b ud2\n";
        let f = facts(
            input.lines().map(str::to_owned),
            "i386",
            Some("rosload.exe"),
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
    fn kernel_x86_does_not_inherit_driver_allowances() {
        let input = "0001 <___udivti3>:\n  1: 0f 0b ud2\n0002 <Bad>:\n  2: e8 00 call 3 <KeBugCheck>\n  7: 0f 0b ud2\n";
        let kernel = facts(input.lines().map(str::to_owned), "i386", None);
        let driver = facts(input.lines().map(str::to_owned), "i386", Some("x.sys"));
        assert_eq!(
            kernel
                .iter()
                .map(|f| f["expected"].as_bool().unwrap())
                .collect::<Vec<_>>(),
            vec![false, false]
        );
        assert_eq!(
            driver
                .iter()
                .map(|f| f["expected"].as_bool().unwrap())
                .collect::<Vec<_>>(),
            vec![false, true] // a name alone allows nothing
        );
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
