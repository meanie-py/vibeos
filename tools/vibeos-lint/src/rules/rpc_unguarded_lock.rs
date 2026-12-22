//! Detect a lock an RPC server takes with nothing to release it if the call faults.
//!
//! rpcrt4 catches whatever a server routine raises and answers with a fault packet, so the
//! process lives on, but the routine's frames are abandoned without running Drop. A lock
//! released by a plain call, or by a guard type, stays held and every later caller hangs:
//! services had 28 such regions and samsrv 43, and samsrv's SamrOpenDomain also returned early
//! with the lock held. `ntdll_sys::seh::{locked, with_critsec, with_resource_*}` release through
//! a termination handler, which does run.
//!
//! An early `return` between a bare acquire and its release is the same finding: inside the guard
//! a `return` leaves only the closure.
//!
//! Flags a direct acquire call (or dhcpcsvc's `ApiLock` wrapper) in a crate that registers an RPC interface, unless its function
//! also calls `try_finally(` or `locked(`. A lock that is right as it is says why in a
//! `// [unguarded-lock] <reason>` comment just above the call or its function.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Crates that register an interface but whose locks are not held by its server routines.
const NOT_SERVERS: &[&str] = &[
    "combase-rust", // COM runtime: apartment and proxy tables, taken by the calling process
    "ole32-rust",   // the same tables' older home
    "msi-rust",     // the installer's handle table; its server side is a short-lived msiexec
    "rpcrt4-rust",  // the RPC runtime itself, which defines RpcServerRegisterIf
    "svchost-rust", // service start and stop bookkeeping on svchost's own threads
];

pub struct RpcUnguardedLock;
impl Rule for RpcUnguardedLock {
    fn name(&self) -> &'static str {
        "scan_rpc_unguarded_lock"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let p = patterns();
        let files: Vec<(String, String, &str)> = corpus
            .rust_files()
            .filter_map(|f| {
                let path = f.path.to_string_lossy().replace('\\', "/");
                let krate = p.krate.captures(&path)?[1].to_string();
                (!p.skip.is_match(&path)).then(|| (path, krate, f.text.as_ref()))
            })
            .collect();
        let servers: BTreeSet<&str> = files
            .iter()
            .filter(|(_, k, text)| {
                !NOT_SERVERS.contains(&k.as_str()) && text.lines().any(|l| p.register.is_match(code_of(l)))
            })
            .map(|(_, k, _)| k.as_str())
            .collect();
        let mut out = Vec::new();
        for (path, krate, text) in &files {
            if servers.contains(krate.as_str()) {
                for (line, name, call) in scan_text(text) {
                    out.push(format!("{path}:{line}: {name}: {call} in an RPC server, not released if the call faults"));
                }
            }
        }
        Ok(out)
    }
}
struct Patterns {
    krate: Regex,
    skip: Regex,
    register: Regex,
    acquire: Regex,
    func: Regex,
    guard: Regex,
}
fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        krate: crate::regexes::cached(r"sdk/lib/rust/([\w-]+)/").unwrap(),
        skip: crate::regexes::cached(r"(/target/|/\.responses/|bindgen_|types_|-sys/|difftest|/tests/)").unwrap(),
        register: crate::regexes::cached(r"\bRpcServerRegisterIf(?:Ex|2|3)?\(").unwrap(),
        acquire: crate::regexes::cached(
            r"(\bfn\s+)?\b((?:Rtl)?(?:Enter|TryEnter)CriticalSection|(?:Rtl)?AcquireSRWLock(?:Shared|Exclusive)|RtlAcquireResource(?:Shared|Exclusive)|ApiLock)\(",
        )
        .unwrap(),
        func: crate::regexes::cached(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+\x22[^\x22]*\x22\s+)?fn\s+(\w+)")
            .unwrap(),
        guard: crate::regexes::cached(r"\b(?:try_finally|locked)\(").unwrap(),
    })
}
/// The line without its `//` comment.
fn code_of(line: &str) -> &str {
    line.find("//").map_or(line, |at| &line[..at])
}
/// Whether the comment and attribute lines just above line `at` give an `[unguarded-lock]` reason.
fn excused(lines: &[&str], at: usize) -> bool {
    let above = lines[..at].iter().rev().map(|l| l.trim_start());
    above.take_while(|l| l.starts_with("//") || l.starts_with("#[")).any(|l| l.contains("[unguarded-lock]"))
}
/// (line, function, lock call) of each acquire with no termination handler in its function.
fn scan_text(text: &str) -> Vec<(usize, String, String)> {
    let p = patterns();
    let lines: Vec<&str> = text.lines().collect();
    let starts: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let c = code_of(l);
            // A declaration in an extern block ends in `;` and has no body.
            let name = p.func.captures(c)?[1].to_string();
            (!c.trim_end().ends_with(';')).then_some((i, name))
        })
        .collect();
    let mut out = Vec::new();
    for (k, (start, name)) in starts.iter().enumerate() {
        let end = starts.get(k + 1).map_or(lines.len(), |(e, _)| *e);
        let body = &lines[*start..end];
        if body.iter().any(|l| p.guard.is_match(code_of(l))) {
            continue;
        }
        for (i, l) in body.iter().enumerate() {
            let Some(call) = p.acquire.captures(code_of(l)) else { continue };
            if call.get(1).is_some() {
                continue; // an extern declaration
            }
            if !excused(&lines, *start) && !excused(&lines, start + i) {
                out.push((start + i + 1, name.clone(), call[2].to_string()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    // samsrv's SamrCloseHandle before the fix.
    const BARE: &str = "pub unsafe extern \"system\" fn SamrCloseHandle(h: H) -> NTSTATUS {\n    RtlAcquireResourceShared(&raw mut SampResource, 1);\n    work();\n    RtlReleaseResource(&raw mut SampResource);\n}\n";
    const GUARDED: &str = "unsafe fn a() {\n    RtlEnterCriticalSection(cs);\n    ntdll_sys::seh::try_finally(&mut s, |_| work(), |_, _| leave());\n}\nunsafe fn b() {\n    ntdll_sys::seh::locked(|| { EnterCriticalSection(cs); }, || leave(), body)\n}\nfn c() { ntdll_sys::seh::with_critsec(cs, || work()); }\n";
    const EXCUSED: &str = "unsafe fn close() {\n    // [unguarded-lock] the resource is deleted below,\n    // never released.\n    RtlAcquireResourceExclusive(r, 1);\n}\n";
    const EXCUSED_FN: &str = "/// [unguarded-lock] callers use with_api_lock.\n#[track_caller]\npub unsafe fn ApiLock() {\n    if TryEnterCriticalSection(cs) == 0 {}\n}\n";
    const NOT_CODE: &str = "fn a() {}\nextern \"system\" {\n    fn EnterCriticalSection(cs: P);\n}\nfn f() {\n    //     EnterCriticalSection(&cs);\n}\n";
    #[test]
    fn flags_a_bare_lock() {
        assert_eq!(scan_text(BARE), vec![(2, "SamrCloseHandle".into(), "RtlAcquireResourceShared".into())]);
    }
    #[test]
    fn a_guard_elsewhere_does_not_excuse_the_next_function() {
        let both = format!("{GUARDED}{BARE}");
        assert_eq!(scan_text(&both).len(), 1);
    }
    #[test]
    fn guards_reasons_declarations_and_comments_are_fine() {
        for ok in [GUARDED, EXCUSED, EXCUSED_FN, NOT_CODE] {
            assert!(scan_text(ok).is_empty(), "{ok}");
        }
    }
}
