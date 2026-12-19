use crate::binary::{BinaryContext, CheckOutput, BASIS};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const PE_SUFFIXES: &[&str] = &[".sys", ".dll", ".exe", ".drv", ".cpl", ".ocx"];
const SELF_SUFFIXES: &[&str] = &[".sys", ".dll", ".exe", ".drv"];

/// What decides this module's per-binary findings (`BinaryContext::memo`).
fn memo_identity() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        crate::binary::rule_identity(&[("binary/simple.rs", include_bytes!("simple.rs"))])
    })
}

/// One binary's raw (module, symbol) findings for `rule`, memoized by content.
fn memo_pairs(
    ctx: &BinaryContext,
    rule: &str,
    pe: &Path,
    f: impl FnOnce() -> Result<Vec<(String, String)>, String>,
) -> Result<Vec<(String, String)>, String> {
    let v = ctx.memo(
        rule,
        memo_identity(),
        &serde_json::json!({ "path": pe }),
        || Ok(serde_json::json!(f()?)),
    )?;
    serde_json::from_value(v).map_err(|e| format!("findings cache for {rule}: {e}"))
}

fn re(slot: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    slot.get_or_init(|| Regex::new(pattern).expect("valid scanner regex"))
}

fn lines(path: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .map(|line| line.trim().to_owned())
        .collect())
}

fn run_objdump(
    ctx: &BinaryContext,
    args: &[&str],
    pe: &Path,
    failure: &str,
) -> Result<String, String> {
    let mut argv: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    argv.push(pe.to_string_lossy().into_owned());
    ctx.command(&ctx.objdump(), &argv)
        .map_err(|e| format!("{failure} {}: {e}", pe.display()))
}

fn corpus(ctx: &BinaryContext, suffixes: &[&str]) -> Result<Vec<PathBuf>, String> {
    ctx.binaries(
        suffixes,
        &[
            "CMakeFiles",
            "host-tools",
            "/boot/stripped/",
            "/boot/staging/",
            "/boot/ramdisk/",
            "/boot/ramdisk-overlay/",
        ],
    )
}

fn self_recursive_pe(ctx: &BinaryContext, pe: &Path) -> Result<Vec<(String, String)>, String> {
    let out = run_objdump(ctx, &["-d", "--no-show-raw-insn"], pe, "cannot disassemble")?;
    Ok(self_jumps(
        &out,
        pe.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .as_ref(),
    ))
}

fn self_jumps(disassembly: &str, module: &str) -> Vec<(String, String)> {
    static SYM: OnceLock<Regex> = OnceLock::new();
    static JMP: OnceLock<Regex> = OnceLock::new();
    let rows: Vec<&str> = disassembly.lines().collect();
    let mut found = Vec::new();
    for i in 0..rows.len().saturating_sub(1) {
        let Some(m) = re(&SYM, r"^([0-9a-f]+) <([^>]+)>:").captures(rows[i]) else {
            continue;
        };
        let Ok(addr) = u64::from_str_radix(&m[1], 16) else {
            continue;
        };
        let sym = m[2].to_owned();
        if let Some(j) = re(
            &JMP,
            r"^\s*[0-9a-f]+:\s+(?:jmp|jmpq|b)\s+(?:0x)?([0-9a-f]+)\b",
        )
        .captures(rows[i + 1])
        {
            if u64::from_str_radix(&j[1], 16).ok() == Some(addr) {
                found.push((module.to_owned(), sym));
            }
        }
    }
    found
}

fn baseline(ctx: &BinaryContext, name: &str) -> Result<BTreeSet<String>, String> {
    let path = ctx.root.join("tools/lint-baseline").join(name);
    if !path.is_file() {
        return Ok(BTreeSet::new());
    }
    Ok(lines(&path)?.into_iter().collect())
}

/// scan_self_recursive's baseline: `<arch>\t<module>: <symbol>` lines below a `#` header.
/// The arch column is what lets `lint --update-baseline` rewrite ONE arch without dropping
/// the self-jumps only another arch's build has (its entries had none before 2026-11-29).
const SELF_BASELINE: &str = "tools/lint-baseline/scan_self_recursive.txt";

fn self_baseline(path: &Path) -> Result<(String, BTreeMap<String, BTreeSet<String>>), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let (mut header, mut by_arch) = (String::new(), BTreeMap::<String, BTreeSet<String>>::new());
    for line in text.lines() {
        if line.trim_start().starts_with('#') || line.trim().is_empty() {
            if by_arch.is_empty() {
                header.push_str(line);
                header.push('\n');
            }
            continue;
        }
        let Some((arch, entry)) = line.split_once('\t') else {
            return Err(format!(
                "{}: {line:?} has no `<arch>\\t` column; regenerate with \
                 ./vibeos-cli lint --arch <arch> --rules scan_self_recursive --update-baseline",
                path.display()
            ));
        };
        by_arch
            .entry(arch.to_owned())
            .or_default()
            .insert(entry.trim().to_owned());
    }
    Ok((header, by_arch))
}

fn write_self_baseline(
    path: &Path,
    header: &str,
    by_arch: &BTreeMap<String, BTreeSet<String>>,
) -> Result<(), String> {
    let mut out = header.to_owned();
    for (arch, entries) in by_arch {
        for e in entries {
            out.push_str(&format!("{arch}\t{e}\n"));
        }
    }
    std::fs::write(path, out).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

pub fn self_recursive(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    if !ctx.build_dir.is_dir() {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_self_recursive: no such build dir: {}\n",
                ctx.build_dir.display()
            ),
            returncode: 2,
        });
    }
    let paths = corpus(ctx, SELF_SUFFIXES)?;
    let mut hits = Vec::new();
    let mut scanned = 0usize;
    for pe in paths.iter().filter(|p| p.is_file()) {
        hits.extend(memo_pairs(ctx, "scan_self_recursive", pe, || {
            self_recursive_pe(ctx, pe)
        })?);
        scanned += 1;
    }
    if scanned == 0 {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_self_recursive: no PE inputs in {} (corpus basis: {BASIS})\n",
                ctx.build_dir.display(),
            ),
            returncode: 2,
        });
    }
    let path = ctx.root.join(SELF_BASELINE);
    let (header, mut by_arch) = self_baseline(&path)?;
    let found: BTreeSet<String> = hits.into_iter().map(|(m, s)| format!("{m}: {s}")).collect();
    if ctx.update_baseline {
        let before = by_arch.get(&ctx.arch).map_or(0, BTreeSet::len);
        if found.is_empty() {
            by_arch.remove(&ctx.arch);
        } else {
            by_arch.insert(ctx.arch.clone(), found.clone());
        }
        write_self_baseline(&path, &header, &by_arch)?;
        return Ok(CheckOutput::new(
            format!(
                "scan_self_recursive: {SELF_BASELINE}: {} now {} entr(ies) (was {before}); \
                 other arches untouched\n",
                ctx.arch,
                found.len()
            ),
            0,
        ));
    }
    let base = by_arch.remove(&ctx.arch).unwrap_or_default();
    let new: Vec<String> = found.difference(&base).cloned().collect();
    if found.is_empty() {
        return Ok(CheckOutput::new(
            format!(
                "scan_self_recursive: {} — clean (no self-jump functions)\n",
                ctx.build_dir.display()
            ),
            0,
        ));
    }
    let mut out = format!(
        "scan_self_recursive: {} self-jump function(s) ({} NEW, {} baselined):\n\n",
        found.len(),
        new.len(),
        found.len() - new.len()
    );
    for entry in &found {
        out.push_str(&format!(
            "  [{}] {entry}\n",
            if new.contains(entry) {
                "NEW  "
            } else {
                "known"
            }
        ));
    }
    if !new.is_empty() {
        out.push_str(&format!("\n{} NEW INFINITE SELF-JUMP(S) — these hang the CPU silently (no bugcheck, no output).\nA Rust `#[no_mangle] fn memcpy/memset/...` whose body uses `copy_nonoverlapping`/`write_bytes`\nis the usual cause: LLVM lowers the body back into a call to the function ITSELF.\nDon't define mem* in Rust — import ntoskrnl's exports. See this file's docstring.\n", new.len()));
    }
    Ok(CheckOutput::new(out, if !new.is_empty() { 1 } else { 0 }))
}

/// Exported name -> the RVA it resolves to.
fn exports_of(headers: &str) -> BTreeMap<String, u64> {
    static EXPORT: OnceLock<Regex> = OnceLock::new();
    let mut names = BTreeMap::new();
    let mut inside = false;
    for line in headers.lines() {
        if line.starts_with("Export Table:") {
            inside = true;
            continue;
        }
        if inside {
            if let Some(m) = re(&EXPORT, r"^\s+\d+\s+0x([0-9a-f]+)\s+(\S+)$").captures(line) {
                names.insert(m[2].to_owned(), u64::from_str_radix(&m[1], 16).unwrap_or(0));
            } else if line.trim().is_empty() && !names.is_empty() {
                break;
            }
        }
    }
    names
}

fn normalized(sym: &str) -> String {
    sym.trim_start_matches('_')
        .split('@')
        .next()
        .unwrap_or(sym)
        .to_owned()
}

/// IAT slot RVA -> imported name, from `objdump -p`'s import tables (amd64: 8-byte slots).
///
/// The symbol table cannot be trusted for this: dmusic.dll's thunk for ole32's
/// `DllGetClassObject` jumped through a slot objdump could only call `<__imp_strncmp+0x10>`,
/// because no `__imp_DllGetClassObject` symbol was emitted -- so a module whose own
/// `DllGetClassObject` export was ole32's (the Rust body never linked in) passed this scan.
/// The import table names every slot whether or not a symbol does.
fn iat_names(headers: &str) -> BTreeMap<u64, String> {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    static ENTRY: OnceLock<Regex> = OnceLock::new();
    let mut out = BTreeMap::new();
    let mut slot: Option<u64> = None;
    for line in headers.lines() {
        if let Some(m) = re(&BLOCK, r"^\s+lookup [0-9a-f]+ time [0-9a-f]+ fwd [0-9a-f]+ name [0-9a-f]+ addr ([0-9a-f]+)").captures(line) {
            slot = u64::from_str_radix(&m[1], 16).ok();
            continue;
        }
        if line.trim_start().starts_with("DLL Name:") || line.trim_start().starts_with("Hint/Ord") {
            continue;
        }
        let Some(rva) = slot else { continue };
        if let Some(m) = re(&ENTRY, r"^\s+\d+\s+(\S+)$").captures(line) {
            out.insert(rva, m[1].to_owned());
            slot = Some(rva + 8);
        } else if line.trim().is_empty() {
            continue;
        } else {
            slot = None;
        }
    }
    out
}

fn image_base(headers: &str) -> Option<u64> {
    static BASE: OnceLock<Regex> = OnceLock::new();
    headers.lines().find_map(|l| {
        re(&BASE, r"^ImageBase\s+([0-9a-f]+)")
            .captures(l)
            .and_then(|m| u64::from_str_radix(&m[1], 16).ok())
    })
}

fn self_thunks(
    disasm: &str,
    exports: &BTreeMap<String, u64>,
    iat: &BTreeMap<u64, String>,
    base: Option<u64>,
) -> Vec<String> {
    static SYM: OnceLock<Regex> = OnceLock::new();
    static IMP: OnceLock<Regex> = OnceLock::new();
    static JMP: OnceLock<Regex> = OnceLock::new();
    let rows: Vec<&str> = disasm.lines().collect();
    let mut hits = BTreeSet::new();
    for (i, line) in rows.iter().enumerate() {
        let Some(m) = re(&SYM, r"^([0-9a-f]+) <([^>]+)>:").captures(line) else {
            continue;
        };
        let sym = m[2].to_owned();
        let bare = normalized(&sym);
        let Some(&export) = exports.get(&sym).or_else(|| exports.get(&bare)) else {
            continue;
        };
        // An import library's thunk can share an export's name without being it: shlwapi
        // exports ShellMessageBoxW as an alias of its own body, and a dead shell32 thunk of
        // that name sits elsewhere in the image.
        let at = u64::from_str_radix(&m[1], 16).ok();
        if base.zip(at).is_some_and(|(b, at)| at.wrapping_sub(b) != export) {
            continue;
        }
        for next in rows.iter().skip(i + 1).take(3) {
            if re(&SYM, r"^([0-9a-f]+) <([^>]+)>:").is_match(next) {
                break;
            }
            // The slot's name from the import table first; the symbol annotation only when
            // the table has no entry there.
            let by_table = re(&JMP, r"jmpq\s+\*0x[0-9a-f]+\(%rip\)\s+# 0x([0-9a-f]+)")
                .captures(next)
                .and_then(|j| u64::from_str_radix(&j[1], 16).ok())
                .and_then(|va| base.map(|b| va.wrapping_sub(b)))
                .and_then(|rva| iat.get(&rva).cloned());
            let by_symbol = re(&IMP, r"<__imp_([^>+]+)>").captures(next).map(|im| im[1].to_owned());
            if let Some(name) = by_table.or(by_symbol) {
                if normalized(&name) == bare {
                    hits.insert(bare.clone());
                }
                break;
            }
        }
    }
    hits.into_iter().collect()
}

fn scan_export_pe(ctx: &BinaryContext, pe: &Path) -> Result<Vec<(String, String)>, String> {
    let headers = run_objdump(ctx, &["-p"], pe, "cannot read")?;
    let exports = exports_of(&headers);
    if exports.is_empty() {
        return Ok(Vec::new());
    }
    let disasm = run_objdump(ctx, &["-d", "--no-show-raw-insn"], pe, "cannot read")?;
    Ok(self_thunks(&disasm, &exports, &iat_names(&headers), image_base(&headers))
        .into_iter()
        .map(|sym| {
            (
                pe.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                sym,
            )
        })
        .collect())
}

pub fn export_thunks(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    if !ctx.build_dir.is_dir() {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_export_thunks: no such build dir: {}\n",
                ctx.build_dir.display()
            ),
            returncode: 2,
        });
    }
    if ctx.arch != "amd64" {
        return Ok(CheckOutput { stdout: String::new(), stderr: format!("scan_export_thunks: {} is not an amd64 build; the IAT-name annotation this scan reads exists only there (see the docstring)\n", ctx.build_dir.display()), returncode: 2 });
    }
    let paths = corpus(ctx, PE_SUFFIXES)?;
    let mut hits = Vec::new();
    let mut scanned = 0;
    for pe in paths.iter().filter(|p| p.is_file()) {
        hits.extend(memo_pairs(ctx, "scan_export_thunks", pe, || {
            scan_export_pe(ctx, pe)
        })?);
        scanned += 1;
    }
    if scanned == 0 {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_export_thunks: no PE inputs in {} (corpus basis: {BASIS})\n",
                ctx.build_dir.display(),
            ),
            returncode: 2,
        });
    }
    let found: BTreeSet<String> = hits.into_iter().map(|(m, s)| format!("{m}: {s}")).collect();
    let base = baseline(ctx, "scan_export_thunks.txt")?;
    let new: Vec<_> = found.difference(&base).cloned().collect();
    if found.is_empty() {
        return Ok(CheckOutput::new(
            format!("scan_export_thunks: {} — clean\n", ctx.build_dir.display()),
            0,
        ));
    }
    let mut out = format!(
        "scan_export_thunks: {} export(s) that are an import thunk of themselves ({} NEW):\n\n",
        found.len(),
        new.len()
    );
    for entry in &found {
        out.push_str(&format!(
            "  [{}] {entry}\n",
            if new.contains(entry) {
                "NEW  "
            } else {
                "known"
            }
        ));
    }
    if !new.is_empty() {
        out.push_str("\nA NEW export resolves to another module's same-named import. If the module was\nmeant to define it (a Rust #[no_mangle] body, say), an import library won the\nlink: force the local one with LINKER:--require-defined=<sym> (not -u, which lld\nmaps to -includeoptional). If the re-export is deliberate, add it to the baseline.\n");
    }
    Ok(CheckOutput::new(out, if !new.is_empty() { 1 } else { 0 }))
}

fn xchg_findings(disasm: &str) -> Vec<(String, String)> {
    static SYM: OnceLock<Regex> = OnceLock::new();
    static INSN: OnceLock<Regex> = OnceLock::new();
    static XCHG: OnceLock<Regex> = OnceLock::new();
    static EBX: OnceLock<Regex> = OnceLock::new();
    let mut hits = Vec::new();
    let mut func = "?".to_owned();
    let mut window = 0usize;
    for line in disasm.lines() {
        if let Some(m) = re(&SYM, r"^[0-9a-f]+ <([^>]+)>:").captures(line) {
            func = m[1].to_owned();
            window = 0;
            continue;
        }
        let Some(m) = re(&INSN, r"^\s*([0-9a-f]+):\s+(.*)$").captures(line) else {
            continue;
        };
        let addr = m[1].to_owned();
        let insn = m[2].split('#').next().unwrap_or("").trim();
        let swap = re(&XCHG, r"^xchgl\s+(%ebx,\s*%e\w+|%e\w+,\s*%ebx)\s*$")
            .captures(insn)
            .and_then(|m| m.get(1))
            .map(|m| m.as_str());
        let is_ebx_swap = swap.is_some_and(|operands| {
            let other = operands
                .split(',')
                .map(str::trim)
                .find(|operand| *operand != "%ebx");
            other.is_some_and(|operand| operand != "%eax")
        });
        if is_ebx_swap {
            window = if window == 0 { 4 } else { 0 };
            continue;
        }
        if window > 0 {
            if re(&EBX, r"\(%ebx[,)]").is_match(insn) {
                hits.push((func.clone(), addr));
            }
            window -= 1;
        }
    }
    hits
}

pub fn xchg_ebx_deref(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    if !ctx.build_dir.is_dir() {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_xchg_ebx_deref: no such build dir: {}\n",
                ctx.build_dir.display()
            ),
            returncode: 2,
        });
    }
    if ctx.arch != "i386" {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_xchg_ebx_deref: {} is not an i386 build; the defect needs an allocatable ebx (see the docstring)\n",
                ctx.build_dir.display()
            ),
            returncode: 2,
        });
    }
    let paths = corpus(ctx, PE_SUFFIXES)?;
    let mut hits = Vec::new();
    let mut scanned = 0;
    for pe in paths.iter().filter(|p| p.is_file()) {
        let out = run_objdump(ctx, &["-d", "--no-show-raw-insn"], pe, "cannot read")?;
        for (f, a) in xchg_findings(&out) {
            hits.push((
                pe.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                f,
                a,
            ));
        }
        scanned += 1;
    }
    if scanned == 0 {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "scan_xchg_ebx_deref: no PE inputs in {} (corpus basis: {BASIS})\n",
                ctx.build_dir.display(),
            ),
            returncode: 2,
        });
    }
    if hits.is_empty() {
        return Ok(CheckOutput::new(
            format!(
                "scan_xchg_ebx_deref: {} — clean ({} binaries)\n",
                ctx.build_dir.display(),
                scanned
            ),
            0,
        ));
    }
    let count = hits.len();
    let found: BTreeSet<String> = hits
        .into_iter()
        .map(|(m, f, a)| format!("{m}: {f} @ {a}"))
        .collect();
    let mut out = format!(
        "scan_xchg_ebx_deref: {} ebx dereference(s) inside an ebx swap:\n\n",
        count
    );
    for h in &found {
        out.push_str(&format!("  {h}\n"));
    }
    out.push_str("\nThe instruction dereferences ebx after ebx was swapped out, so it uses the\nswapped-in VALUE as the address. In Rust inline asm this means LLVM allocated\nthe pointer operand to ebx: pin it to a fixed register (in(\"edi\") addr) and\nname that register in the template.\n");
    Ok(CheckOutput::new(out, 1))
}

#[cfg(test)]
mod fixtures {
    use super::*;
    #[test]
    fn the_self_recursive_baseline_is_per_arch_and_keeps_its_header() {
        let dir = std::env::temp_dir().join(format!("vibeos-self-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("scan_self_recursive.txt");
        std::fs::write(
            &path,
            "# history\n#\namd64\tcdrom.sys: abort\narm64\tcdrom.sys: abort\n",
        )
        .unwrap();
        let (header, mut by_arch) = self_baseline(&path).unwrap();
        assert_eq!(header, "# history\n#\n");
        assert_eq!(
            by_arch["amd64"],
            BTreeSet::from(["cdrom.sys: abort".to_string()])
        );
        // an amd64 update rewrites amd64 only: arm64's entry survives
        by_arch.insert("amd64".into(), BTreeSet::from(["x.dll: f".to_string()]));
        write_self_baseline(&path, &header, &by_arch).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            "# history\n#\namd64\tx.dll: f\narm64\tcdrom.sys: abort\n"
        );
        // a pre-2026-11-29 line has no arch: refused with the fix, never guessed
        std::fs::write(&path, "# h\ncdrom.sys: abort\n").unwrap();
        let err = self_baseline(&path).unwrap_err();
        assert!(err.contains("--update-baseline"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn detects_first_instruction_self_jump() {
        let input = "00001000 <loop>:\n    1000: jmp 0x1000 <loop>\n";
        assert_eq!(
            self_jumps(input, "kernel.exe"),
            vec![("kernel.exe".into(), "loop".into())]
        );
    }
    #[test]
    fn exported_self_import_thunk_is_found() {
        let exports = exports_of("Export Table:\n     105  0x3d33a  CreateErrorInfo\n\nData");
        let dis="000007ffa803d33a <CreateErrorInfo>:\n7ffa803d33a: jmpq *0x79768(%rip) # <__imp_CreateErrorInfo>\n";
        assert_eq!(self_thunks(dis, &exports, &BTreeMap::new(), None), vec!["CreateErrorInfo"]);
    }
    #[test]
    fn stripped_image_names_the_slot_from_the_import_table() {
        // dmusic.dll: no `__imp_` symbol on the jump, only the slot's address.
        let headers = "ImageBase\t\t000007ff97000000\n\
                       \tlookup 00049000 time 00000000 fwd 00000000 name 00049500 addr 00049a00\n\n\
                       \tDLL Name: ole32.dll\n\tHint/Ord  Name\n\
                       \t0  CoCreateInstance\n\t0  DllGetClassObject\n\n";
        let iat = iat_names(headers);
        assert_eq!(iat.get(&0x49a08).map(String::as_str), Some("DllGetClassObject"));
        let exports = exports_of("Export Table:\n     1  0x232c0  DllGetClassObject\n\nData");
        let dis = "000007ff970232c0 <DllGetClassObject>:\n7ff970232c0: jmpq *0x26742(%rip) # 0x7ff97049a08\n";
        assert_eq!(
            self_thunks(dis, &exports, &iat, image_base(headers)),
            vec!["DllGetClassObject"]
        );
    }
    #[test]
    fn a_thunk_the_export_does_not_point_at_is_clean() {
        // shlwapi.dll: ShellMessageBoxW=ShellMessageBoxWrapW, plus shell32's unused thunk.
        let dis = "0000000180054993 <ShellMessageBoxW>:\n180054993: jmpq *0x77857(%rip) # 0x1800cc1f0\n";
        let iat = BTreeMap::from([(0xcc1f0, "ShellMessageBoxW".to_owned())]);
        let at = |rva: &str| exports_of(&format!("Export Table:\n     860  {rva}  ShellMessageBoxW\n\nData"));
        assert!(self_thunks(dis, &at("0x491f0"), &iat, Some(0x180000000)).is_empty());
        assert_eq!(self_thunks(dis, &at("0x54993"), &iat, Some(0x180000000)), vec!["ShellMessageBoxW"]);
    }
    #[test]
    fn ebx_swap_dereference_detected_but_fixed_operand_is_clean() {
        let broken="7e0803d0 <push>:\n7e080401: xchgl %ebx, %edi\n7e080403: lock\n7e080404: cmpxchg8b (%ebx)\n7e080407: xchgl %ebx, %edi\n";
        assert_eq!(
            xchg_findings(broken),
            vec![("push".into(), "7e080404".into())]
        );
        assert!(xchg_findings(&broken.replace("(%ebx)", "(%edi)")).is_empty());
        let cpuid = "func:\n0000: xchgl %ebx, %esi\n0001: cpuid\n0002: xchgl %esi, %ebx\n0003: movl %ebx, (%edi)\n";
        assert!(xchg_findings(cpuid).is_empty());
        let jump_table =
            "func:\n0000: xchgl %ebx, %eax\n0001: addl %eax, (%eax)\n0002: addb %dl, -4(%ebx)\n";
        assert!(xchg_findings(jump_table).is_empty());
    }
}
