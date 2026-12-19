//! A ported module's Wine-suite payload PAIR: `<m>winetest` runs Wine's suite against the
//! shipping (Rust) DLL, `<m>winetestc` runs the same list against the pre-flip C built by
//! `python -m rustconv.c_oracle` as `<m>_c.dll`. Diff the `[APITEST:...]` lines of the runs.
//!
//! Every pair is an entry in `tools/payloads/winetest-pairs.toml` and nothing else: twenty
//! were hand-copied from one another before this existed, and regenerating them surfaced a
//! dead one (winhttp's C half passed `--keep-bare`, a flag rename_module_refs.py had dropped,
//! so its build.sh stopped at usage and the oracle never built). The real decision per
//! module is how the suite REACHES the DLL:
//!   * `import`: the test exe imports or `LoadLibrary`s it by name. The C copy ships as a
//!     same-length alias (`xmllite` -> `xmllitc`) and `rename_module_refs.py` repoints the
//!     exe's strings, so the oracle loads beside the shipping DLL instead of being taken
//!     for it.
//!   * `com`: the suite only calls `CoCreateInstance`, which loads whatever InprocServer32
//!     names. The C copy is registered first (`regsvr32 /s <alias>.dll` from the list),
//!     which repoints the module's CLSIDs at it. The exe's own strings are renamed too when
//!     it has any, for a typelib/`GetModuleHandle` lookup by name.
//!   * `replace`: the C ships AS `system32\<m>.dll`, the only copy on that boot, for a module
//!     a second instance cannot coexist with (winmm's single-instance audio mappers) or that
//!     other paths load by its real name (urlmon/wininet/jscript). The entry says which.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// The manifest, relative to the repo root.
pub const MANIFEST: &str = "tools/payloads/winetest-pairs.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    #[default]
    Import,
    Com,
    Replace,
}

/// One manifest entry.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    #[serde(skip)]
    pub module: String,
    /// The module's source dir (default `dll/win32/<m>`); its `c_oracle.cmake` builds `<m>_c`.
    pub dll_dir: Option<String>,
    #[serde(default)]
    pub reach: Reach,
    /// Why this reach: required for `replace`, rendered into both C-half files.
    pub why: Option<String>,
    /// More directories under the image's `reactos/` that get the C as `<alias>.dll`, for a
    /// suite whose loader looks somewhere fixed (fusion: mscoree's LoadLibraryShim loads
    /// `<InstallRoot>\<CLR version>\<name>`, never the exe's directory).
    #[serde(default)]
    pub also_stage: Vec<String>,
    /// Forwarder DLLs (`msxml4` -> its alias) whose `<m>.Export` forwarders must reach the
    /// C: each is copied with its forwarders renamed and staged beside it. A `com` pair
    /// registers the copies; an `import` pair renames the exe's references to each forwarder
    /// too (xinput1_3's suite LoadLibrary's xinput1_1/xinput1_2, which forward to it), so an
    /// import forwarder's alias must be as long as the forwarder's own name.
    #[serde(default)]
    pub forwarders: BTreeMap<String, String>,
    /// The built module's file extension when it is not `dll`: `ocx` for a win32ocx module
    /// (wshom.ocx builds `wshom_c.ocx`). The copy is staged as `<alias>.dll` regardless.
    pub suffix: Option<String>,
    /// The C half tolerates suite timeouts; the text says why. The Rust half never does.
    pub c_timeouts: Option<String>,
    /// `<m>winetest/skips.txt` exists (read from the tree, not the manifest).
    #[serde(skip)]
    pub skips: bool,
}

impl Pair {
    pub fn new(module: &str) -> Self {
        Pair { module: module.to_owned(), ..Default::default() }
    }
    pub fn dll_dir(&self) -> String {
        self.dll_dir.clone().unwrap_or_else(|| format!("dll/win32/{}", self.module))
    }
}

/// Every manifest entry, in module order, with `skips` read from the tree under `root`.
pub fn load(root: &Path) -> Result<Vec<Pair>, String> {
    let path = root.join(MANIFEST);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let table: BTreeMap<String, Pair> =
        toml::from_str(&text).map_err(|e| format!("{MANIFEST}: {e}"))?;
    Ok(table
        .into_iter()
        .map(|(module, mut p)| {
            p.skips = root.join(format!("tools/payloads/{module}winetest/skips.txt")).is_file();
            p.module = module;
            p
        })
        .collect())
}

/// `(path under tools/payloads, why)` for every rendered file that differs from the tree.
pub fn stale(root: &Path, pairs: &[Pair]) -> Result<Vec<(String, &'static str)>, String> {
    let mut out = Vec::new();
    for p in pairs {
        for (rel, text) in render(p)? {
            let path = root.join("tools/payloads").join(&rel);
            match std::fs::read(&path) {
                Ok(b) if b == text.as_bytes() => {}
                Ok(_) => out.push((rel, "differs from its manifest entry")),
                Err(_) => out.push((rel, "missing")),
            }
        }
    }
    Ok(out)
}

fn comment(text: &str, indent: &str) -> String {
    text.trim().lines().map(|l| format!("{indent}# {}\n", l.trim()).replace("# \n", "#\n")).collect()
}

/// The C oracle's same-length module alias: the last character becomes `c` (`crypt32` ->
/// `crypt3c`, `wintrust` -> `wintrusc`), or `b` when it already is one. Same length because
/// `rename_module_refs.py` rewrites strings in place.
pub fn alias(module: &str) -> Result<String, String> {
    let mut chars: Vec<char> = module.chars().collect();
    if chars.len() < 2
        || !module
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(format!("not a module name: {module:?}"));
    }
    let last = chars.last_mut().unwrap();
    *last = if *last == 'c' { 'b' } else { 'c' };
    Ok(chars.into_iter().collect())
}

/// `(path relative to tools/payloads, text)` for both payload directories.
pub fn render(p: &Pair) -> Result<Vec<(String, String)>, String> {
    let m = p.module.as_str();
    let a = alias(m)?;
    let dll_dir = p.dll_dir();
    if let Some(bad) = p
        .also_stage
        .iter()
        .find(|d| d.is_empty() || d.starts_with('/') || d.contains(".."))
    {
        return Err(format!("{m}: also_stage wants a directory under the image's reactos/: {bad:?}"));
    }
    for (fwd, fa) in &p.forwarders {
        if alias(fwd).is_err() || fa.len() != m.len() || fa == &a || fa == m {
            return Err(format!(
                "{m}: forwarder {fwd} -> {fa}: the alias must be a module name as long as {m}, \
                 distinct from {m} and its alias {a}"
            ));
        }
    }
    if p.reach == Reach::Import {
        if let Some((fwd, fa)) = p.forwarders.iter().find(|(f, fa)| f.len() != fa.len()) {
            return Err(format!(
                "{m}: forwarder {fwd} -> {fa}: an import pair renames the exe's {fwd} in place, \
                 so the alias must be as long as {fwd}"
            ));
        }
    }
    let suffix = p.suffix.as_deref().unwrap_or("dll");
    if suffix.is_empty() || !suffix.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("{m}: suffix wants a bare extension like \"ocx\": {suffix:?}"));
    }
    if p.reach == Reach::Replace {
        if p.why.is_none() {
            return Err(format!("{m}: reach = \"replace\" needs a `why`"));
        }
        if !p.also_stage.is_empty() || !p.forwarders.is_empty() {
            return Err(format!("{m}: reach = \"replace\" takes no also_stage or forwarders"));
        }
    }
    let rust = format!("{m}winetest");
    let c = format!("{m}winetestc");
    let exe = format!("build-{{arch}}/modules/rostests/winetests/{m}/{m}_winetest.exe");
    let sweep = "  - src: tools/payloads/apitest/apitest-sweep-{arch}.exe\n    root: image\n    \
                 dest: ProgramData/Microsoft/Windows/Start Menu/Programs/Startup/apitest-sweep.exe\n";
    let test = "\ntest:\n  launch_marker: \"[APITEST-SWEEP] done\"\n  launch_drain_secs: 3600\n  \
                launch_idle_secs: 600\n";
    let lists = |dir: &str| {
        format!(
            "  - src: tools/payloads/{dir}/winetest-suites-{{arch}}.txt\n    dest: bin/apitest-suites.txt\n  \
             - src: tools/payloads/{dir}/winetest-skip-{{arch}}.txt\n    dest: bin/apitest-skip.txt\n  \
             - src: tools/payloads/{dir}/cwd.txt\n    dest: bin/apitest-cwd.txt\n"
        )
    };
    let header = format!(
        "# GENERATED by `tools/codegen winetest-pair` from {MANIFEST} [{m}]:\n\
         # edit the entry (or the generator), never this file.\n"
    );
    let rust_yaml = format!(
        "{header}# Wine's {m} conformance suite against the shipping {m}.dll ({m}-rust), under the\n\
         # apitest sweep runner. Payload `{c}` runs the same list against the pre-flip C;\n\
         # diff the [APITEST:...] lines of the two runs.\n\
         name: {rust}\n\
         description: Wine {m} conformance suite under the apitest sweep runner\n\n\
         build_hint: \"bash tools/payloads/apitest/build.sh {{arch}} && ./vibeos-cli build --arch {{arch}} \
         --winetests {m} && bash tools/payloads/{rust}/build.sh {{arch}}\"\n\n\
         binaries:\n{sweep}{lists}  - src: {exe}\n    dest: bin/{m}_winetest.exe\n{test}",
        lists = lists(&rust),
    );
    let ninja = |targets: &str, who: &str| {
        format!(
            "(cd \"$ROOT/build-$A\" && bash ../tools/canon-run.sh ninja {targets}) >&2 \\\n  \
             || {{ echo \"[{who}] ninja failed; fix: ./vibeos-cli build --arch $A --winetests {m}\" >&2; exit 1; }}\n\
             EXE=\"$ROOT/build-$A/modules/rostests/winetests/{m}/{m}_winetest.exe\"\n\
             [ -f \"$EXE\" ] || {{ echo \"[{who}] $EXE still missing after ninja\" >&2; exit 1; }}\n"
        )
    };
    let sh_head = |who: &str, what: &str| {
        format!(
            "#!/usr/bin/env bash\n{}\
             # tools/payloads/{who}/build.sh <arm64|amd64|i386> -- {what}\n\
             # The payload compiler runs this before the main ninja pass, so it builds what it stages.\n\
             set -euo pipefail\n\n\
             HERE=\"$(cd \"$(dirname \"${{BASH_SOURCE[0]}}\")\" && pwd)\"\n\
             ROOT=\"$(cd \"$HERE/../../..\" && pwd)\"\n\
             A=\"${{1:?usage: build.sh <arch>}}\"\n",
            header
        )
    };
    // skips.txt: one SUITE:SUBTEST per line, then '#' and why; each becomes a --skip.
    let (skip_read, skip_args) = if p.skips {
        (
            format!(
                "SKIPS=()\nwhile read -r spec _; do\n  SKIPS+=(--skip \"$spec\")\n\
                 done < <(grep -v '^[[:space:]]*\\(#\\|$\\)' \"$ROOT/tools/payloads/{rust}/skips.txt\")\n"
            ),
            " \"${SKIPS[@]}\"",
        )
    } else {
        (String::new(), "")
    };
    let rust_sh = format!(
        "{}{}{skip_read}cd \"$ROOT\"\npython3 tools/payloads/olewinetest/gen_suites.py --arch \"$A\" --suites {m} \
         --register ''{skip_args} --out-dir \"$HERE\"\n",
        sh_head(&rust, &format!("the suite and skip lists for Wine's {m} tests")),
        ninja(&format!("{m}_winetest"), &rust),
    );
    let fwd_targets: String = p.forwarders.keys().map(|f| format!(" {f}")).collect();
    let register: Vec<String> =
        std::iter::once(a.clone()).chain(p.forwarders.values().cloned()).collect();
    let how = match p.reach {
        Reach::Import => format!(
            "The test exe's \"{m}\" strings read \"{a}\" (same length), so the C loads as {a}.dll\n\
             beside the shipping {m}.dll and only the exe's own calls reach it."
        ),
        Reach::Com => format!(
            "{m} is a COM server: the suite reaches it through CoCreateInstance, so the list first\n\
             registers the C copy (`regsvr32 /s {}`), repointing {m}'s CLSIDs at it.",
            register.iter().map(|r| format!("{r}.dll")).collect::<Vec<_>>().join(" ")
        ),
        Reach::Replace => format!(
            "The C ships AS system32\\{m}.dll: for this boot it is the only {m}. Why not the\n\
             same-length alias the import pairs use:\n{}",
            p.why.as_deref().unwrap_or_default().trim()
        ),
    };
    let fwd_note = if p.forwarders.is_empty() {
        String::new()
    } else {
        format!(
            "\nForwarders {} export `{m}.<fn>` entries; their copies here forward to {a} instead{}.",
            p.forwarders.iter().map(|(f, fa)| format!("{f}->{fa}")).collect::<Vec<_>>().join(", "),
            if p.reach == Reach::Import { ",\nand the exe loads each by its alias" } else { "" }
        )
    };
    let how = comment(&format!("{how}{fwd_note}"), "");
    let (lists_dir, exe_bin, dll_dest) = match p.reach {
        Reach::Import => (rust.clone(), format!("tools/payloads/{c}/{m}_winetest_c-{{arch}}.exe"), format!("bin/{a}.dll")),
        Reach::Com => (c.clone(), format!("tools/payloads/{c}/{m}_winetest_c-{{arch}}.exe"), format!("bin/{a}.dll")),
        Reach::Replace => (rust.clone(), exe.clone(), format!("system32/{m}.dll")),
    };
    let mut extra_bins = p
        .also_stage
        .iter()
        .map(|d| format!("  - src: tools/payloads/{c}/{m}_c-{{arch}}.dll\n    dest: {}/{a}.dll\n", d.trim_end_matches('/')))
        .collect::<String>();
    if p.reach == Reach::Com {
        extra_bins.push_str(&format!("  - src: tools/payloads/{c}/regsvr32-{{arch}}.exe\n    dest: bin/regsvr32.exe\n"));
    }
    for fa in p.forwarders.values() {
        extra_bins.push_str(&format!("  - src: tools/payloads/{c}/{fa}-{{arch}}.dll\n    dest: bin/{fa}.dll\n"));
    }
    let c_test = match &p.c_timeouts {
        None => test.to_owned(),
        Some(why) => format!(
            "{test}{}  # The Rust payload keeps the default, so a Rust hang still fails loud.\n  allow_timeouts: true\n",
            comment(&format!("The C's timeouts are reference data, not a wedge: {}", why.trim()), "  ")
        ),
    };
    let c_yaml = format!(
        "{header}# {m}'s runtime oracle: Wine's {m} suite against the pre-flip C ({m}_c.dll, built by\n\
         # `python -m rustconv.c_oracle --pre-flip {dll_dir}`).\n{how}\
         name: {c}\n\
         description: Wine {m} conformance suite against {m}'s pre-flip C (the Rust port's oracle)\n\n\
         build_hint: \"./vibeos-cli build --arch {{arch}} --winetests {m} && bash tools/payloads/{c}/build.sh {{arch}}\"\n\n\
         binaries:\n{sweep}{lists}  - src: {exe_bin}\n    dest: bin/{m}_winetest.exe\n  \
         - src: tools/payloads/{c}/{m}_c-{{arch}}.dll\n    dest: {dll_dest}\n{extra_bins}{c_test}",
        lists = lists(&lists_dir),
    );
    let mut c_body = String::new();
    if p.reach == Reach::Com {
        // The lists first: the payload compiler wants every staged binary newer than the
        // rest of this directory, and with a registration the lists live here.
        c_body.push_str(&skip_read);
        c_body.push_str(&format!(
            "(cd \"$ROOT\" && python3 tools/payloads/olewinetest/gen_suites.py --arch \"$A\" --suites {m} \
             --register {}{skip_args} --out-dir \"$HERE\")\n",
            register.join(",")
        ));
    }
    c_body.push_str(&format!("cp \"$ROOT/build-$A/{dll_dir}/{m}_c.{suffix}\" \"$HERE/{m}_c-$A.dll\"\n"));
    match p.reach {
        Reach::Import => {
            c_body.push_str(&format!(
                "python3 \"$ROOT/tools/payloads/rename_module_refs.py\" \"$EXE\" \"$HERE/{m}_winetest_c-$A.exe\" {m} {a}\n"
            ));
            for (fwd, fa) in &p.forwarders {
                c_body.push_str(&format!(
                    "python3 \"$ROOT/tools/payloads/rename_module_refs.py\" \"$HERE/{m}_winetest_c-$A.exe\" \"$HERE/{m}_winetest_c-$A.exe\" {fwd} {fa}\n"
                ));
            }
        }
        Reach::Com => {
            c_body.push_str("cp \"$ROOT/build-$A/base/system/regsvr32/regsvr32.exe\" \"$HERE/regsvr32-$A.exe\"\n");
            // A COM suite may never name its module (itss, msxml3): nothing to rename is fine.
            c_body.push_str(&format!(
                "python3 \"$ROOT/tools/payloads/rename_module_refs.py\" --allow-none \"$EXE\" \"$HERE/{m}_winetest_c-$A.exe\" {m} {a}\n"
            ));
        }
        Reach::Replace => {}
    }
    for (fwd, fa) in &p.forwarders {
        c_body.push_str(&format!(
            "python3 \"$ROOT/tools/payloads/rename_module_refs.py\" \"$ROOT/build-$A/dll/win32/{fwd}/{fwd}.dll\" \"$HERE/{fa}-$A.dll\" {m} {a}\n"
        ));
    }
    let c_ninja = format!(
        "{m}_winetest {m}_c{}{fwd_targets}",
        if p.reach == Reach::Com { " regsvr32" } else { "" }
    );
    let c_sh = format!(
        "{}{how}{}{c_body}",
        sh_head(&c, &format!("the C half of {m}'s before/after")),
        ninja(&c_ninja, &c),
    );
    let mut out = vec![
        (format!("{rust}/payload.yaml"), rust_yaml),
        (format!("{rust}/build.sh"), rust_sh),
        (format!("{rust}/cwd.txt"), "@scratch\n".to_owned()),
        (format!("{c}/payload.yaml"), c_yaml),
        (format!("{c}/build.sh"), c_sh),
    ];
    // Everything build.sh writes is ignored: an untracked, unignored file appearing mid-build
    // is a moved build input, and the build refuses its own output (BUILD_INPUTS_MOVED).
    let lists_ignore = "winetest-suites-*.txt\nwinetest-skip-*.txt\n";
    out.push((format!("{rust}/.gitignore"), lists_ignore.to_owned()));
    let mut c_ignore = format!("{m}_c-*.dll\n");
    if p.reach != Reach::Replace {
        c_ignore.push_str(&format!("{m}_winetest_c-*.exe\n"));
    }
    for fa in p.forwarders.values() {
        c_ignore.push_str(&format!("{fa}-*.dll\n"));
    }
    if p.reach == Reach::Com {
        out.push((format!("{c}/cwd.txt"), "@scratch\n".to_owned()));
        c_ignore.push_str("regsvr32-*.exe\n");
        c_ignore.push_str(lists_ignore);
    }
    out.push((format!("{c}/.gitignore"), c_ignore));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file<'a>(files: &'a [(String, String)], name: &str) -> &'a str {
        &files.iter().find(|(p, _)| p == name).unwrap().1
    }
    fn pair(m: &str, reach: Reach) -> Pair {
        Pair { reach, ..Pair::new(m) }
    }

    #[test]
    fn the_alias_keeps_the_length_and_never_equals_the_module() {
        assert_eq!(alias("crypt32").unwrap(), "crypt3c");
        assert_eq!(alias("wintrust").unwrap(), "wintrusc");
        assert_eq!(alias("msvfw32").unwrap(), "msvfw3c");
        assert_eq!(alias("comctlc").unwrap(), "comctlb");
        assert!(alias("a").is_err());
        assert!(alias("../x").is_err());
    }

    #[test]
    fn an_import_pair_ships_the_c_under_its_alias_and_shares_the_rust_lists() {
        let f = render(&pair("msacm32", Reach::Import)).unwrap();
        let c = file(&f, "msacm32winetestc/payload.yaml");
        assert!(c.contains("dest: bin/msacm3c.dll"));
        assert!(c.contains("tools/payloads/msacm32winetest/winetest-suites-{arch}.txt"));
        assert!(!c.contains("regsvr32"));
        assert!(!c.contains("allow_timeouts"));
        let sh = file(&f, "msacm32winetestc/build.sh");
        assert!(sh.contains("ninja msacm32_winetest msacm32_c)"));
        assert!(sh.contains("\"$HERE/msacm32_winetest_c-$A.exe\" msacm32 msacm3c"));
        assert!(!sh.contains("--allow-none"));
        assert!(file(&f, "msacm32winetest/build.sh").contains("--register '' --out-dir"));
    }

    #[test]
    fn a_com_pair_registers_the_c_copy_from_its_own_lists() {
        let f = render(&pair("scrrun", Reach::Com)).unwrap();
        let c = file(&f, "scrrunwinetestc/payload.yaml");
        assert!(c.contains("tools/payloads/scrrunwinetestc/winetest-suites-{arch}.txt"));
        assert!(c.contains("dest: bin/regsvr32.exe"));
        let sh = file(&f, "scrrunwinetestc/build.sh");
        assert!(sh.contains("--register scrruc --out-dir"));
        assert!(sh.find("gen_suites.py").unwrap() < sh.find("cp \"$ROOT").unwrap());
        // itss's and msxml3's suites never name their module.
        assert!(sh.contains("rename_module_refs.py\" --allow-none \"$EXE\""));
        assert_eq!(file(&f, "scrrunwinetestc/cwd.txt"), "@scratch\n");
    }

    #[test]
    fn a_replace_pair_ships_the_c_as_the_module_and_runs_the_stock_exe() {
        assert!(render(&pair("winmm", Reach::Replace)).is_err(), "replace without a why");
        let p = Pair { why: Some("single-instance mappers".into()), ..pair("winmm", Reach::Replace) };
        let f = render(&p).unwrap();
        let c = file(&f, "winmmwinetestc/payload.yaml");
        assert!(c.contains("dest: system32/winmm.dll"));
        assert!(c.contains("  - src: build-{arch}/modules/rostests/winetests/winmm/winmm_winetest.exe\n"));
        assert!(c.contains("# single-instance mappers\n"));
        assert!(c.contains("tools/payloads/winmmwinetest/winetest-suites-{arch}.txt"));
        let sh = file(&f, "winmmwinetestc/build.sh");
        assert!(!sh.contains("rename_module_refs"));
        assert!(sh.contains("# single-instance mappers\n"));
        assert_eq!(file(&f, "winmmwinetestc/.gitignore"), "winmm_c-*.dll\n");
    }

    #[test]
    fn forwarders_are_renamed_staged_and_registered() {
        let mut p = pair("msxml3", Reach::Com);
        p.forwarders = [("msxml4".to_owned(), "msxmld".to_owned()), ("msxml6".to_owned(), "msxmlf".to_owned())].into();
        let f = render(&p).unwrap();
        let c = file(&f, "msxml3winetestc/payload.yaml");
        assert!(c.contains("dest: bin/msxmlc.dll") && c.contains("dest: bin/msxmld.dll"));
        let sh = file(&f, "msxml3winetestc/build.sh");
        assert!(sh.contains("--register msxmlc,msxmld,msxmlf"));
        assert!(sh.contains("ninja msxml3_winetest msxml3_c regsvr32 msxml4 msxml6)"));
        assert!(sh.contains("dll/win32/msxml6/msxml6.dll\" \"$HERE/msxmlf-$A.dll\" msxml3 msxmlc"));
        assert!(file(&f, "msxml3winetestc/.gitignore").contains("msxmlf-*.dll\n"));
        p.forwarders.insert("msxml2".into(), "msxmlc".into());
        assert!(render(&p).is_err(), "a forwarder alias equal to the module's own alias");
    }

    #[test]
    fn import_forwarders_are_renamed_in_the_exe_too() {
        let mut p = pair("xinput1_3", Reach::Import);
        p.forwarders = [("xinput1_1".to_owned(), "xinput1_a".to_owned())].into();
        let f = render(&p).unwrap();
        assert!(file(&f, "xinput1_3winetestc/payload.yaml").contains("dest: bin/xinput1_a.dll"));
        let sh = file(&f, "xinput1_3winetestc/build.sh");
        assert!(sh.contains("dll/win32/xinput1_1/xinput1_1.dll\" \"$HERE/xinput1_a-$A.dll\" xinput1_3 xinput1_c"));
        let exe = "\"$HERE/xinput1_3_winetest_c-$A.exe\"";
        assert!(sh.contains(&format!("rename_module_refs.py\" {exe} {exe} xinput1_1 xinput1_a\n")));
        // The exe is renamed from the stock build first, then in place for each forwarder.
        assert!(sh.find("\"$EXE\" ").unwrap() < sh.find(&format!("{exe} {exe}")).unwrap());
        p.forwarders = [("xinput9_1_0".to_owned(), "xinput1_a".to_owned())].into();
        assert!(render(&p).is_err(), "an import forwarder alias of another length");
    }

    #[test]
    fn a_suffix_names_the_built_file_but_stages_a_dll() {
        let p = Pair { suffix: Some("ocx".into()), dll_dir: Some("dll/win32/wshom.ocx".into()), ..pair("wshom", Reach::Com) };
        let f = render(&p).unwrap();
        assert!(file(&f, "wshomwinetestc/build.sh")
            .contains("cp \"$ROOT/build-$A/dll/win32/wshom.ocx/wshom_c.ocx\" \"$HERE/wshom_c-$A.dll\""));
        assert!(file(&f, "wshomwinetestc/payload.yaml").contains("dest: bin/wshoc.dll"));
        assert!(render(&Pair { suffix: Some(".ocx".into()), ..p }).is_err());
    }

    #[test]
    fn skips_feed_both_list_generators_and_timeouts_only_the_c() {
        let p = Pair { skips: true, c_timeouts: Some("no DNS".into()), ..pair("itss", Reach::Com) };
        let f = render(&p).unwrap();
        for half in ["itsswinetest/build.sh", "itsswinetestc/build.sh"] {
            let sh = file(&f, half);
            assert!(sh.contains("tools/payloads/itsswinetest/skips.txt"), "{half}");
            assert!(sh.contains("\"${SKIPS[@]}\" --out-dir"), "{half}");
        }
        assert!(file(&f, "itsswinetestc/payload.yaml").contains("not a wedge: no DNS\n  # The Rust payload keeps the default, so a Rust hang still fails loud.\n  allow_timeouts: true\n"));
        assert!(!file(&f, "itsswinetest/payload.yaml").contains("allow_timeouts"));
    }

    #[test]
    fn also_stage_copies_the_c_under_its_alias_and_refuses_escapes() {
        let mut p = pair("fusion", Reach::Import);
        p.also_stage = vec!["Microsoft.NET/Framework/v2.0.50727".to_owned()];
        let f = render(&p).unwrap();
        let c = file(&f, "fusionwinetestc/payload.yaml");
        assert!(c.contains("dest: bin/fusioc.dll"));
        assert!(c.contains("dest: Microsoft.NET/Framework/v2.0.50727/fusioc.dll"));
        for bad in ["../x", "/abs"] {
            p.also_stage = vec![bad.into()];
            assert!(render(&p).is_err());
        }
    }

    #[test]
    fn every_file_build_sh_writes_is_ignored() {
        for reach in [Reach::Import, Reach::Com] {
            let f = render(&pair("scrrun", reach)).unwrap();
            let rust = file(&f, "scrrunwinetest/.gitignore");
            assert!(rust.contains("winetest-suites-*.txt") && rust.contains("winetest-skip-*.txt"));
            let c = file(&f, "scrrunwinetestc/.gitignore");
            assert!(c.contains("scrrun_c-*.dll") && c.contains("scrrun_winetest_c-*.exe"));
            assert_eq!(c.contains("regsvr32-*.exe"), reach == Reach::Com);
            assert_eq!(c.contains("winetest-suites-*.txt"), reach == Reach::Com);
        }
    }

    #[test]
    fn the_committed_manifest_loads_and_renders() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let pairs = load(&root).unwrap();
        assert!(pairs.len() >= 20, "{}", pairs.len());
        for p in &pairs {
            render(p).unwrap_or_else(|e| panic!("{}: {e}", p.module));
        }
    }
}
