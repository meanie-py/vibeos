//! A Windows-called entry point defined with a convention other than WINAPI.
//!
//! The loader, COM and the control panel call these by a convention Windows fixes, not the
//! module: DllMain is `BOOL WINAPI`, the COM server exports are `STDAPI`, CPlApplet is
//! `CALLBACK`, DriverEntry/DllInitialize/DllUnload are `NTAPI` -- all stdcall on i386. An
//! `extern "C" fn DllMain` compiles and links on every arch, but on i386 it defines
//! `_DllMain` where crt-startup calls `_DllMain@12`, so the link silently binds crt-startup's
//! `-alternatename` default and the module's own DllMain never runs. wshtcpip shipped that
//! way; sendmail and mydocs came back from translation with it (the model read
//! `STDAPI_(BOOL)` as no convention). scan_cc_mismatch cannot see it: nothing in the crate
//! declares DllMain. The authority is Windows, so the table is fixed. Per-arch
//! `*_amd64.rs`/`*_arm64.rs` files are skipped (only i386 has a second convention).
//!
//! Same failure, other spelling: an entry point defined WITHOUT `#[no_mangle]` (or
//! `export_name`) has a Rust-mangled symbol, so the CRT/loader lookup BY NAME binds the
//! default and the module's own never runs. msxml3's DllMain shipped that way (no
//! xmlInitParser, no schemasInit; Wine's schema suite hit its asserts). A definition the
//! file itself references (hal's `IoCreateDriver(&mut name, DriverEntry)` passes it by
//! pointer) is not looked up by name and passes.
//! Suppress a verified false positive with `// nolint: entry-point-cc (reason)`.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::OnceLock;

pub struct EntryPointCc;
impl Rule for EntryPointCc {
    fn name(&self) -> &'static str {
        "scan_entry_point_cc"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut findings = Vec::new();
        for file in corpus.rust_files() {
            let stem = file
                .path
                .file_stem()
                .map(|s| s.to_string_lossy())
                .unwrap_or_default();
            if stem.ends_with("_amd64") || stem.ends_with("_arm64") {
                continue;
            }
            for (line, name, abi) in scan_text(&file.text) {
                findings.push(format!(
                    "{}:{line}: {name} defined extern \"{abi}\"; Windows calls it WINAPI \
                     (stdcall on i386): extern \"system\"",
                    file.path.display()
                ));
            }
            for (line, name) in scan_unmangled(&file.text) {
                findings.push(format!(
                    "{}:{line}: {name} defined without #[no_mangle]; the loader and CRT find \
                     it by name, so the module's own never runs",
                    file.path.display()
                ));
            }
        }
        findings.sort();
        Ok(findings)
    }
}

const ENTRY_POINTS: &[&str] = &[
    "DllMain",
    "DllEntryPoint",
    "DllGetClassObject",
    "DllCanUnloadNow",
    "DllRegisterServer",
    "DllUnregisterServer",
    "DllInstall",
    "DllGetVersion",
    "CPlApplet",
    "DriverEntry",
    "DllInitialize",
    "DllUnload",
];

fn definition() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // `#[no_mangle]` (or `#[unsafe(no_mangle)]`), further attributes, then the definition.
    // No `extern` is the Rust ABI; `extern` with no string is "C".
    RE.get_or_init(|| {
        Regex::new(
            r#"#\[(?:unsafe\()?no_mangle\)?\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?P<ext>extern\s+(?:"(?P<abi>[^"]+)"\s+)?)?fn\s+(?P<name>\w+)\b"#,
        )
        .unwrap()
    })
}

fn scan_text(text: &str) -> Vec<(usize, String, String)> {
    let mut out = Vec::new();
    for caps in definition().captures_iter(text) {
        let name = &caps["name"];
        if !ENTRY_POINTS.contains(&name) {
            continue;
        }
        let abi = match (caps.name("ext"), caps.name("abi")) {
            (_, Some(abi)) => abi.as_str(),
            (Some(_), None) => "C",
            (None, None) => "Rust",
        };
        if abi == "system" || abi == "stdcall" {
            continue;
        }
        let whole = caps.get(0).unwrap();
        let eol = text[whole.end()..]
            .find('\n')
            .map_or(text.len(), |n| whole.end() + n);
        if text[whole.start()..eol].contains("nolint: entry-point-cc") {
            continue;
        }
        let line = text[..whole.start()].matches('\n').count() + 1;
        out.push((line, name.to_owned(), abi.to_owned()));
    }
    out
}

fn unmangled_definition() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    // A top-level (column 0) function definition, with the attribute lines above it.
    RE.get_or_init(|| {
        Regex::new(
            r#"(?m)(?P<attrs>(?:^#\[[^\n]*\n)*)^(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+(?:"[^"]+"\s+)?)?fn\s+(?P<name>\w+)\b"#,
        )
        .unwrap()
    })
}

fn scan_unmangled(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    // A comment naming the function is not a use of it: msxml3 lost its attribute again,
    // under a comment that explained why DllMain needs one.
    static COMMENT: OnceLock<Regex> = OnceLock::new();
    let code = COMMENT
        .get_or_init(|| Regex::new(r"(?s)//[^\n]*|/\*.*?\*/").unwrap())
        .replace_all(text, "");
    for caps in unmangled_definition().captures_iter(text) {
        let name = &caps["name"];
        if !ENTRY_POINTS.contains(&name) {
            continue;
        }
        let attrs = &caps["attrs"];
        if attrs.contains("no_mangle") || attrs.contains("export_name") {
            continue;
        }
        let uses = Regex::new(&format!(r"\b{}\b", regex::escape(name)))
            .unwrap()
            .find_iter(&code)
            .count();
        if uses > 1 {
            continue; // referenced in the file: called or passed by pointer, not by name
        }
        let whole = caps.get(0).unwrap();
        let eol = text[whole.end()..]
            .find('\n')
            .map_or(text.len(), |n| whole.end() + n);
        if text[whole.start()..eol].contains("nolint: entry-point-cc") {
            continue;
        }
        let at = caps.name("name").unwrap().start();
        out.push((text[..at].matches('\n').count() + 1, name.to_owned()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{scan_text, scan_unmangled};

    #[test]
    fn an_unmangled_dllmain_is_found() {
        // msxml3: `pub unsafe extern "system" fn DllMain` with no #[no_mangle].
        let text = "}\n#[allow(dead_code)]\npub unsafe extern \"system\" fn DllMain(h: HINSTANCE) -> BOOL {\n";
        assert_eq!(scan_unmangled(text), vec![(3, "DllMain".into())]);
    }

    #[test]
    fn a_comment_naming_the_function_does_not_hide_it() {
        let text = "// The CRT finds DllMain by name.\n/* DllMain\n */\npub fn DllMain() {}\n";
        assert_eq!(scan_unmangled(text), vec![(4, "DllMain".into())]);
    }

    #[test]
    fn a_no_mangle_or_a_pointer_use_passes() {
        assert!(scan_unmangled("#[no_mangle]\npub extern \"system\" fn DllMain() {}").is_empty());
        assert!(scan_unmangled("#[export_name = \"DllMain\"]\nfn DllMain() {}").is_empty());
        // hal's pnpdd: passed to IoCreateDriver, never looked up by name.
        let hal = "unsafe extern \"system\" fn DriverEntry(d: P) -> NTSTATUS { 0 }\n\
                   fn f() { IoCreateDriver(&mut name, DriverEntry); }\n";
        assert!(scan_unmangled(hal).is_empty());
        // Indented (an impl or a nested module): not a top-level definition.
        assert!(scan_unmangled("    pub extern \"system\" fn DllMain() {}").is_empty());
    }

    fn hits(text: &str) -> Vec<(usize, String, String)> {
        scan_text(text)
    }

    #[test]
    fn a_cdecl_dllmain_is_found() {
        let text = "#[no_mangle]\npub unsafe extern \"C\" fn DllMain(h: HINSTANCE) -> BOOL {";
        assert_eq!(hits(text), vec![(1, "DllMain".into(), "C".into())]);
    }

    #[test]
    fn system_and_stdcall_pass() {
        assert!(
            hits("#[no_mangle]\npub unsafe extern \"system\" fn DllGetClassObject() {}").is_empty()
        );
        assert!(hits("#[no_mangle]\nextern \"stdcall\" fn CPlApplet() {}").is_empty());
    }

    #[test]
    fn attributes_and_a_bare_extern_do_not_hide_it() {
        let text =
            "#[no_mangle]\n#[allow(non_snake_case)]\npub extern fn DllCanUnloadNow() -> i32 { 0 }";
        assert_eq!(hits(text), vec![(1, "DllCanUnloadNow".into(), "C".into())]);
    }

    #[test]
    fn a_rust_abi_definition_is_found() {
        let text = "#[no_mangle]\npub unsafe fn DllRegisterServer() -> i32 { 0 }";
        assert_eq!(
            hits(text),
            vec![(1, "DllRegisterServer".into(), "Rust".into())]
        );
    }

    #[test]
    fn other_names_are_ignored_and_nolint_suppresses() {
        assert!(hits("#[no_mangle]\npub extern \"C\" fn CreateShellLink() {}").is_empty());
        assert!(hits(
            "#[no_mangle]\npub extern \"C\" fn DllMain() {} // nolint: entry-point-cc (t)"
        )
        .is_empty());
    }
}
