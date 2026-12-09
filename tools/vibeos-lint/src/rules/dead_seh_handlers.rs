//! A Rust function whose C twin catches with `__except`, while the Rust catches nothing.
//!
//! The translations were made from C built with DUMMY_PSEH, where `_SEH2_TRY { body }` runs
//! the body and `_SEH2_EXCEPT { handler }` is dead. A port of that shape keeps the body and
//! drops the handler, and nothing fails until the exception actually arrives. In the
//! kernel that is a bugcheck (a bad user buffer, or a raise-by-design callee such as
//! `MmProbeAndLockPages` with nobody to catch it); in user mode the process dies. The tree
//! has real catches now: `ntkrnl_sys::seh` and `ntdll_sys::seh` (`try_except`, `rpc_try`,
//! `page_fault_try`/`page_fault_catch` for Wine's `__EXCEPT_PAGE_FAULT`),
//! fastfat's `fat_try_except`, `MmTryProbeAndLockPages`, and validate-first probes
//! (`ntkrnl_sys::probe`) for the user-pointer class. A function using none of them, whose
//! twin has an `__except`, is listed.
//!
//! This replaces nothing in `scan_dropped_seh_pairs`, which only knows five direct raisers
//! and clears a whole FILE on any catch-looking token. It works per function and does not
//! try to decide whether the try body can raise: a handler the C wrote is presumed needed
//! until someone reads it. A function that is safe without one says so with
//! `nolint(dead_seh)` and the reason, in or just above it.
//!
//! Tags: `kernel`/`user`/`rtl` (sdk/lib/rtl, linked into both) from the C twin's path; then
//! `raise` when the try body calls a known raise-by-design callee (only a real catch clears
//! these: a probe answers a bad pointer, not a raise), `probe` when it probes user memory,
//! `other` otherwise (a bare user-pointer dereference, or a callee that raises somewhere down
//! its own chain).
use crate::{twins, Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

pub struct DeadSehHandlers;
impl Rule for DeadSehHandlers {
    fn name(&self) -> &'static str {
        "scan_dead_seh_handlers"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let index = c.c_twins();
        let mut parsed = Vec::new();
        for f in c.rust_files() {
            let path = f.path.to_string_lossy();
            if SKIP.is_match(&path) || GENERATED.is_match(head(&f.text, 4096)) {
                continue;
            }
            let blank = twins::blank_rust(&f.text);
            let funs = twins::rust_functions(&blank, &f.path);
            parsed.push((f, crate_key(&path), funs));
        }
        // Helpers that catch, per CRATE: a body calling one is caught too. PsSuspendThread
        // puts its try_except in `suspend_caught`, which both call sites share; cdrom's
        // DeviceSendSrbSynchronously calls `__SEH2_ProbeAndLockPages` from ddk_shims.rs.
        let mut strong: HashMap<String, Vec<String>> = HashMap::new();
        let mut any: HashMap<String, Vec<String>> = HashMap::new();
        for (f, key, funs) in &parsed {
            for h in funs {
                // A ported, exported API catches for its OWN body: user32's GetSystemMetrics
                // guards a themed hook, and calling it covers nothing in the caller
                // (LookupIconIdFromDirectoryEx went quiet that way). Every other catcher is
                // a helper its callers share: KiContinuePreviousModeUser (static in
                // except.c, not exported) holds KiContinue's probe-copy, and cdrom's
                // `__SEH2_ProbeAndLockPages` shim is exported for C but ports nothing.
                if is_entry_point(&f.text, h)
                    && index.get(&h.name).iter().any(|t| twins::same_module(&h.path, t))
                {
                    continue;
                }
                if STRONG.is_match(&h.body) {
                    strong.entry(key.clone()).or_default().push(h.name.clone());
                }
                if CATCH.is_match(&h.body) {
                    any.entry(key.clone()).or_default().push(h.name.clone());
                }
            }
        }
        let mut out = BTreeSet::new();
        for (f, key, funs) in &parsed {
            let s: Vec<&str> = strong.get(key).map_or(vec![], |v| v.iter().map(String::as_str).collect());
            let a: Vec<&str> = any.get(key).map_or(vec![], |v| v.iter().map(String::as_str).collect());
            let helpers = Helpers { strong: &s, any: &a };
            for fun in funs {
                if let Some(line) = check(fun, &f.text, index.get(&fun.name), &helpers) {
                    out.insert(format!("{}: {line}", f.path.display()));
                }
            }
        }
        Ok(out.into_iter().collect())
    }
}

/// Is `fun` an exported entry point (`extern "…" fn` or `#[no_mangle]`), as opposed to a
/// crate-internal helper? Reads the signature and the attribute lines above it.
fn is_entry_point(raw: &str, fun: &twins::Function) -> bool {
    let upto = &raw[..fun.body_start.min(raw.len())];
    let needle = format!("fn {}", fun.name);
    let Some(at) = upto.rfind(&needle) else { return false };
    let sig = &upto[at..];
    let line_start = upto[..at].rfind('\n').map_or(0, |i| i + 1);
    let lead = &upto[line_start..at];
    let above_from = upto[..line_start].char_indices().rev().nth(199).map_or(0, |(i, _)| i);
    let above = &upto[above_from..line_start];
    lead.contains("extern \"")
        || sig.contains("extern \"")
        || above.lines().rev().take_while(|l| {
            let t = l.trim_start();
            t.starts_with("#[") || t.starts_with("//")
        }).any(|l| l.contains("no_mangle"))
}

/// The crate a Rust file belongs to: its path up to `/src/` (the whole path if none).
fn crate_key(path: &str) -> String {
    path.find("/src/").map_or(path, |i| &path[..i]).to_string()
}

/// Generated and test code, and cargo build scripts: a build.rs is a host program, never a
/// translation, and its `fn main` once twinned with a rostest's `main` (rpcrt4-cargo).
static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"(bindgen_[a-z0-9_]+\.rs$|types_[a-z0-9_]+\.rs$|/\.responses/|-sys/src/|difftest|/tests?/|/build\.rs$)",
    )
    .unwrap()
});
static GENERATED: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"automatically generated by rust-bindgen|@generated").unwrap()
});
/// `_SEH2_EXCEPT(`, `__except(`, `RpcExcept(`, and Wine's `__EXCEPT(filter)` /
/// `__EXCEPT_ALL` / `__EXCEPT_PAGE_FAULT` / `__EXCEPT_CTX(`: a C handler that runs code on an
/// exception. Without Wine's spellings every Wine import was invisible here: rpcrt4's port
/// dropped all five of its handlers (the stub Invoke, the server dispatch, NdrpClientCall2's
/// two arms, the async call) and nothing listed one.
static C_EXCEPT: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"\b(?:(?:_SEH2_EXCEPT|__except|RpcExcept|__EXCEPT|__EXCEPT_CTX)\s*\(|__EXCEPT_ALL\b|__EXCEPT_PAGE_FAULT\b)",
    )
    .unwrap()
});
static C_TRY: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\b(?:_SEH2_TRY|__try|RpcTryExcept|__TRY)\b").unwrap());
/// Every way the Rust tree catches, or makes the catch unnecessary.
static CATCH: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(concat!(
        r"\bprobe::|\b(?:try_except(?:_all)?|fat_try_except|rpc_try[a-z_]*|page_fault_(?:try|catch)|",
        // `ntdll_sys::seh::page_fault_try`/`page_fault_catch`: Wine's `__EXCEPT_PAGE_FAULT`, a try_except
        // whose filter takes access violations only. It is also in STRONG: a raise inside the C's
        // `__EXCEPT_PAGE_FAULT` keeps searching too, so the port is exactly as strong as its twin.
        r"MmTryProbeAndLockPages|probe_[a-z_]+|Probe[A-Za-z]*Safe|safe_copy_[a-z_]+|copy_(?:from|to)_user|",
        r"capture_(?:from_)?user[a-z_]*|KmProtectedCopyMemory|write_user(?:_nofail)?|",
        r"read_user[a-z_]*|catch_unwind)\b",
    ))
    .unwrap()
});
/// A real catch: the only answer to a raise-by-design callee.
static STRONG: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(concat!(
        r"\b(?:try_except(?:_all)?|fat_try_except|rpc_try[a-z_]*|page_fault_(?:try|catch)|",
        r"MmTryProbeAndLockPages|catch_unwind)\b",
    ))
    .unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?i)\bnolint\s*\(\s*dead_seh\b").unwrap());
static C_PROBE: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\b(?:ProbeFor(?:Read|Write)\w*|Probe\w*AndCapture\w*|ProbeAndZeroHandle)\s*\(")
        .unwrap()
});
/// Callees whose CONTRACT is to raise on failure (the class validate-first cannot close), as
/// THIS tree implements them. Not ExAllocatePoolWithQuotaTag: Windows' raises, but this
/// tree's C and Rust both set Raise = FALSE and return NULL, so its callers need a NULL
/// check, not a catch.
static C_RAISE: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(concat!(
        r"\b(?:ExRaise\w*|RtlRaise\w*|MmProbeAndLockPages|MmProbeAndLockProcessPages|",
        r"MmMapLockedPages(?:SpecifyCache)?|",
        r"Cc(?:CopyRead|CopyWrite|FastCopyRead|FastCopyWrite|MapData|PinRead|PinMappedData|",
        r"PreparePinWrite|PrepareMdlWrite|MdlRead|ZeroData|SetFileSizes|InitializeCacheMap)|",
        r"FsRtlAllocatePool\w*|FsRtlInitializeBaseMcb|FsRtlAddLargeMcbEntry|\w+RaiseStatus|KeSuspendThread|KeReleaseSemaphore|KeReleaseMutant|",
        r"KeWaitFor\w+|KeInsertQueue\w*|IoCreateStreamFileObject\w*)\s*\(",
    ))
    .unwrap()
});

struct Helpers<'a> {
    strong: &'a [&'a str],
    any: &'a [&'a str],
}

fn calls_one(body: &str, names: &[&str], own: &str) -> bool {
    names.iter().any(|n| {
        *n != own
            && body.match_indices(n).any(|(at, _)| {
                let before = body[..at].chars().next_back();
                let after = body[at + n.len()..].trim_start().chars().next();
                !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') && after == Some('(')
            })
    })
}

fn check(
    fun: &twins::Function,
    raw: &str,
    twins_for_name: &[twins::Function],
    helpers: &Helpers,
) -> Option<String> {
    let twin = twins::prefer(&fun.path, twins_for_name)
        .into_iter()
        .find(|t| twins::same_module(&fun.path, t))?;
    let live = blank_if0(&twin.body);
    let handlers = C_EXCEPT.find_iter(&live).count();
    if handlers == 0 {
        return None;
    }
    let tried = try_bodies(&live);
    // Only a raiser the Rust STILL calls needs a real catch. A port that turned the C's own
    // `RtlRaiseStatus(s)` into `return Err(s)` (NtSetUuidSeed) has converted the contract,
    // which is the Tier-1 fix, and a probe then covers what is left.
    let raises = C_RAISE.find_iter(&tried).any(|m| {
        let name = m.as_str().trim_end_matches(|c: char| c == '(' || c.is_whitespace());
        calls_one(&fun.body, &[name], "")
    });
    // A probe answers a bad POINTER; it cannot catch a callee that raises by contract.
    // NtReleaseSemaphore probed its out-parameter and so looked caught, while the raise
    // from KeReleaseSemaphore it exists to catch bugchecked the kernel.
    let caught = if raises {
        STRONG.is_match(&fun.body) || calls_one(&fun.body, helpers.strong, &fun.name)
    } else {
        CATCH.is_match(&fun.body) || calls_one(&fun.body, helpers.any, &fun.name)
    };
    if caught {
        return None;
    }
    // A suppression in the function, or in the 400 characters of doc/attributes above it.
    let start = raw[..fun.body_start.min(raw.len())]
        .char_indices()
        .rev()
        .nth(399)
        .map_or(0, |(i, _)| i);
    let end = (fun.body_start + fun.body.len()).min(raw.len());
    if raw.get(start..end).is_some_and(|s| NOLINT.is_match(s)) {
        return None;
    }
    let kind = if raises {
        "raise"
    } else if C_PROBE.is_match(&tried) {
        "probe"
    } else {
        "other"
    };
    let mode = mode_of(&twin.path);
    Some(format!(
        "{} [{mode} {kind}] C {} has {handlers} handler(s)",
        fun.name,
        twin.path.display()
    ))
}

/// Where the twin runs: `kernel`, `user`, or `rtl` (sdk/lib/rtl, linked into both).
fn mode_of(path: &std::path::Path) -> &'static str {
    const KERNEL: &[&str] = &[
        "ntoskrnl/", "drivers/", "hal/", "win32ss/gdi/ntgdi", "win32ss/user/ntuser",
        "win32ss/user/rtl", "win32ss/reactx", "win32ss/drivers", "sdk/lib/drivers",
        "sdk/lib/cmlib", "sdk/lib/kdgdb", "sdk/lib/fslib",
    ];
    if path.starts_with("sdk/lib/rtl") {
        "rtl"
    } else if KERNEL.iter().any(|p| path.starts_with(p)) {
        "kernel"
    } else {
        "user"
    }
}

/// At most `n` bytes from the start, cut back to a char boundary.
fn head(s: &str, n: usize) -> &str {
    let mut end = s.len().min(n);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// `body` with every `#if 0` branch blanked (up to its `#else`/`#elif`/`#endif`), so a
/// handler the preprocessor never compiles is not counted. epsapi's
/// PsaEnumerateProcessModules has its `__try`/`__except` parked under `#if 0`.
fn blank_if0(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    // Depth of nested `#if`s inside the dead branch; None while live.
    let mut dead: Option<usize> = None;
    for line in body.split_inclusive('\n') {
        let t = line.trim_start();
        let d = t.strip_prefix('#').map(str::trim_start);
        let kw = |k: &str| d.is_some_and(|d| d.starts_with(k));
        let blank = match dead {
            None => {
                if kw("if") && d.is_some_and(|d| {
                    d.strip_prefix("if").is_some_and(|r| r.trim_start().starts_with('0')
                        && !r.trim_start()[1..].starts_with(|c: char| c.is_ascii_alphanumeric()))
                }) {
                    dead = Some(0);
                    true
                } else {
                    false
                }
            }
            Some(n) => {
                if kw("if") {
                    dead = Some(n + 1);
                } else if kw("endif") || (n == 0 && (kw("else") || kw("elif"))) {
                    if n == 0 {
                        dead = None;
                    } else {
                        dead = Some(n - 1);
                    }
                }
                true
            }
        };
        if blank {
            out.extend(line.chars().map(|c| if c == '\n' { c } else { ' ' }));
        } else {
            out.push_str(line);
        }
    }
    out
}

/// The text of every `try` body in a C function (up to its `except`/`finally`), for tagging.
fn try_bodies(body: &str) -> String {
    let mut out = String::new();
    for m in C_TRY.find_iter(body) {
        let rest = &body[m.end()..];
        let Some(open) = rest.find('{') else { continue };
        let at = m.end() + open;
        if let Some(close) = twins::match_brace(body, at) {
            out.push_str(&body[at..close]);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn wine_spellings_are_handlers() {
        // rpcrt4's port dropped every one of these and the rule, knowing only `_SEH2_*`,
        // `__try` and `RpcTryExcept`, listed none.
        for h in ["__EXCEPT(filter)", "__EXCEPT_ALL", "__EXCEPT_PAGE_FAULT", "__EXCEPT_CTX(f, c)"] {
            assert!(C_EXCEPT.is_match(&format!("__TRY {{ f(); }} {h} {{ g(); }} __ENDTRY")), "{h}");
        }
        assert!(C_TRY.is_match("    __TRY\n    {"));
        assert!(!C_EXCEPT.is_match("__EXCEPTION_RECORD x; __EXCEPT_ALLx"));
    }

    #[test]
    fn a_cargo_build_script_is_not_a_translation() {
        assert!(SKIP.is_match("sdk/lib/rust/rpcrt4-cargo/build.rs"));
        assert!(!SKIP.is_match("sdk/lib/rust/rpcrt4-rust/src/build.rs.bak"));
    }

    fn run(c_text: &str, rs: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                crate::SourceFile::new("ntoskrnl/io/iomgr/irp.c".into(), c_text.into()),
                crate::SourceFile::new("sdk/lib/rust/iomgr-rust/src/irp.rs".into(), rs.into()),
            ],
        );
        DeadSehHandlers.run(&corpus).unwrap()
    }

    const C: &str = "NTSTATUS NTAPI IoLockIt(PMDL Mdl)\n{\n    _SEH2_TRY\n    {\n        \
        MmProbeAndLockPages(Mdl, UserMode, IoReadAccess);\n    }\n    \
        _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)\n    {\n        IoFreeMdl(Mdl);\n        \
        _SEH2_YIELD(return _SEH2_GetExceptionCode());\n    }\n    _SEH2_END;\n    \
        return STATUS_SUCCESS;\n}\n";

    #[test]
    fn a_dropped_handler_is_listed_and_tagged() {
        let bad = "#[no_mangle]\npub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            MmProbeAndLockPages(Mdl, 1, 0);\n    STATUS_SUCCESS\n}\n";
        let out = run(C, bad);
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(out[0].contains("IoLockIt [kernel raise]"), "{out:?}");
    }

    #[test]
    fn a_real_catch_or_a_reasoned_suppression_clears_it() {
        let caught = "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            if ntkrnl_sys::probe::MmTryProbeAndLockPages(Mdl, 1, 0) < 0 { IoFreeMdl(Mdl); }\n    \
            STATUS_SUCCESS\n}\n";
        assert!(run(C, caught).is_empty());
        let waived = "// nolint(dead_seh): kernel-mode MDL over nonpaged pool, cannot fault\n\
            pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            MmProbeAndLockPages(Mdl, 0, 0);\n    STATUS_SUCCESS\n}\n";
        assert!(run(C, waived).is_empty());
    }

    #[test]
    fn a_raise_converted_to_err_needs_only_a_probe() {
        let c = "NTSTATUS NTAPI IoLockIt(PUCHAR Seed)\n{\n    _SEH2_TRY\n    {\n        \
            if (!Ok()) RtlRaiseStatus(STATUS_ACCESS_DENIED);\n        ProbeForRead(Seed, 6, 1);\n    }\n    \
            _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)\n    {\n        Status = _SEH2_GetExceptionCode();\n    }\n    \
            _SEH2_END;\n    return Status;\n}\n";
        let converted = "pub unsafe extern \"system\" fn IoLockIt(Seed: *const u8) -> NTSTATUS {\n    \
            if Ok() == 0 { return STATUS_ACCESS_DENIED; }\n    \
            match safe_copy_from_user(d, Seed.cast(), 6, 1, 1) { Ok(()) => 0, Err(s) => s }\n}\n";
        assert!(run(c, converted).is_empty());
    }

    #[test]
    fn a_generic_helper_with_a_closure_bound_counts() {
        // rtl's validators share `valid_or_fault<F: FnOnce() -> u8>`; the `->` inside
        // its generics used to hide the helper from the function parser.
        let helper = "unsafe fn or_fault<F: FnOnce() -> NTSTATUS>(f: F) -> NTSTATUS {\n    \
            ntkrnl_sys::seh::try_except_all(f).unwrap_or_else(|c| c)\n}\n";
        let body = "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            or_fault(|| { MmProbeAndLockPages(Mdl, 1, 0); 0 })\n}\n";
        assert!(run(C, &format!("{helper}{body}")).is_empty());
        let nested = helper.replace("<F: FnOnce() -> NTSTATUS>", "<F: FnOnce() -> Option<NTSTATUS>>");
        assert!(run(C, &format!("{nested}{body}")).is_empty(), "one level of nesting");
    }

    #[test]
    fn a_catch_in_a_same_file_helper_counts() {
        let helper = "unsafe fn lock_caught(Mdl: PMDL) -> Result<(), NTSTATUS> {\n    \
            ntkrnl_sys::seh::try_except(&mut (), |_| MmProbeAndLockPages(Mdl, 1, 0), |_, _| 1)\n}\n\
            pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            match lock_caught(Mdl) { Ok(()) => 0, Err(s) => s }\n}\n";
        assert!(run(C, helper).is_empty());
        let probe_only = "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            probe_user_buffer_write(Mdl, 4, 4, 1).ok();\n    MmProbeAndLockPages(Mdl, 1, 0);\n    0\n}\n";
        assert_eq!(run(C, probe_only).len(), 1, "a probe does not catch a raise");
    }

    #[test]
    fn try_except_all_is_a_real_catch() {
        let rs = "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
            match ntkrnl_sys::seh::try_except_all(|| MmProbeAndLockPages(Mdl, 1, 0)) {\n        \
            Ok(()) => 0,\n        Err(s) => s,\n    }\n}\n";
        assert!(run(C, rs).is_empty());
    }

    #[test]
    fn a_catch_in_another_file_of_the_same_crate_counts() {
        let corpus = |helper_path: &str| {
            Corpus::new(
                PathBuf::from("."),
                vec![
                    crate::SourceFile::new("ntoskrnl/io/iomgr/irp.c".into(), C.into()),
                    crate::SourceFile::new(
                        "sdk/lib/rust/iomgr-rust/src/irp.rs".into(),
                        "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    \
                         lock_caught(Mdl)\n}\n"
                            .into(),
                    ),
                    crate::SourceFile::new(
                        helper_path.into(),
                        "pub unsafe fn lock_caught(Mdl: PMDL) -> NTSTATUS {\n    \
                         ntkrnl_sys::seh::try_except_all(|| MmProbeAndLockPages(Mdl, 1, 0)).err().unwrap_or(0)\n}\n"
                            .into(),
                    ),
                ],
            )
        };
        let same = corpus("sdk/lib/rust/iomgr-rust/src/shims.rs");
        assert!(DeadSehHandlers.run(&same).unwrap().is_empty());
        let other = corpus("sdk/lib/rust/ob-rust/src/shims.rs");
        assert_eq!(DeadSehHandlers.run(&other).unwrap().len(), 1, "another crate's helper is not ours");
    }

    #[test]
    fn a_ported_api_that_catches_for_itself_is_not_a_helper() {
        let c = "NTSTATUS NTAPI IoLockIt(PMDL Mdl)\n{\n    _SEH2_TRY { f(); } _SEH2_EXCEPT(1) { } _SEH2_END;\n    \
            return 0;\n}\nINT NTAPI IoMetric(INT i)\n{\n    _SEH2_TRY { g(); } _SEH2_EXCEPT(1) { } _SEH2_END;\n    \
            return 0;\n}\n";
        let rs = "pub unsafe extern \"system\" fn IoMetric(i: INT) -> INT {\n    \
            ntdll_sys::seh::try_except_all(|| g()).unwrap_or(0)\n}\n\
            pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS {\n    IoMetric(1);\n    f();\n    0\n}\n";
        let rows = run(c, rs);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].contains("IoLockIt"));
        // An exported shim with no C twin is still a helper (cdrom's __SEH2_ProbeAndLockPages).
        let shim = rs.replace("fn IoMetric(", "fn __shim_probe(").replace("IoMetric(1)", "__shim_probe(1)");
        assert!(run(c, &shim).is_empty(), "{:?}", run(c, &shim));
    }

    #[test]
    fn page_fault_try_is_a_catch() {
        // comctl32's is_valid and wintrust's asn.c entry points: Wine's __EXCEPT_PAGE_FAULT.
        let rust = "pub unsafe extern \"system\" fn WVTAsn1SpcLinkDecode(p: *const u8) -> i32 {\n    \
            asn_page_fault(ntdll_sys::seh::page_fault_try(|| WVTAsn1SpcLinkDecode_body(p)))\n}\n";
        assert!(CATCH.is_match(rust));
    }

    #[test]
    fn wines_except_page_fault_spelling_is_a_real_catch() {
        // `__EXCEPT_PAGE_FAULT` is ported as `seh::page_fault_try` (kernel32's res.rs,
        // rtl-actctx's check_actctx); it was missing here and those stayed listed.
        let c = "static BOOL check(HANDLE h)\n{\n    __TRY { f(h); } __EXCEPT_PAGE_FAULT { } __ENDTRY\n    \
            return 0;\n}\n";
        let rs = "unsafe fn check(h: HANDLE) -> BOOL {\n    \
            ntdll_sys::seh::page_fault_try(|| f(h)).is_some() as BOOL\n}\n";
        assert!(run(c, rs).is_empty(), "{:?}", run(c, rs));
        assert_eq!(run(c, "unsafe fn check(h: HANDLE) -> BOOL {\n    f(h);\n    0\n}\n").len(), 1);
        // ...and as `page_fault_catch` when the handler sets an error instead of returning
        // (crypt32's decoders: `if page_fault_catch(|| {..}) { SetLastError(..); ret = FALSE; }`).
        let catch = "unsafe fn check(h: HANDLE) -> BOOL {\n    \
            if ntdll_sys::seh::page_fault_catch(|| f(h)) { return 0; }\n    1\n}\n";
        assert!(run(c, catch).is_empty(), "{:?}", run(c, catch));
    }

    #[test]
    fn a_page_fault_try_is_a_real_catch() {
        // Wine's `__TRY { .. } __EXCEPT_PAGE_FAULT { .. }` -> ntdll_sys::seh::page_fault_try
        // (dbghelp's pe_load_debug_directory, winmm's MMDRV_Get, wininet's
        // convert_accept_types): flagged as dead before the helper was in CATCH.
        let c = "BOOL pe_load(const BYTE* m)\n{\n    BOOL ret;\n    __TRY { ret = f(m); }\n    \
            __EXCEPT_PAGE_FAULT { ret = FALSE; }\n    __ENDTRY\n    return ret;\n}\n";
        let rs = "pub unsafe extern \"C\" fn pe_load(m: *const BYTE) -> BOOL {\n    \
            ntdll_sys::seh::page_fault_try(|| f(m)).unwrap_or(FALSE)\n}\n";
        assert!(run(c, rs).is_empty(), "{:?}", run(c, rs));
        let dead = "pub unsafe extern \"C\" fn pe_load(m: *const BYTE) -> BOOL {\n    f(m)\n}\n";
        assert_eq!(run(c, dead).len(), 1, "an unguarded port is still dead");
    }

    #[test]
    fn an_if0_handler_is_not_a_handler() {
        let c = "NTSTATUS NTAPI IoLockIt(PMDL Mdl)\n{\n#if 0\n    __try {\n#endif\n    f();\n\
            #if 0\n    } __except(1) { return 1; }\n#endif\n    return 0;\n}\n";
        let rs = "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS { 0 }\n";
        assert!(run(c, rs).is_empty());
        // twins keeps only an #if's first arm, so test the #else handling on the helper.
        assert!(blank_if0("#if 0\ndead\n#else\nlive\n#endif\n").contains("live"));
        assert!(!blank_if0("#if 0\ndead\n#else\nlive\n#endif\n").contains("dead"));
        assert!(blank_if0("#if 0\n#if X\n__except\n#endif\n__except\n#endif\nkeep\n")
            .trim() == "keep");
        assert!(blank_if0("#if 0x\nlive\n#endif\n").contains("live"));
    }

    #[test]
    fn a_commented_out_c_handler_is_not_a_handler() {
        let c = "NTSTATUS NTAPI IoLockIt(PMDL Mdl)\n{\n    /* _SEH2_EXCEPT(1) { } */\n    \
            return 0;\n}\n";
        let rs = "pub unsafe extern \"system\" fn IoLockIt(Mdl: PMDL) -> NTSTATUS { 0 }\n";
        assert!(run(c, rs).is_empty());
    }
}
