//! The `spec2def` command, with spec2def.c's command line and exit codes.
use spec2def::{generate, Options, Wanted};
use std::process::ExitCode;

const USAGE: &str = "syntax: spec2def [<options> ...] <spec file>\n\
Possible options:\n\
\x20 -h --help               print this help screen\n\
\x20 -l=<file>               generate an asm lib stub\n\
\x20 -d=<file>               generate a def file\n\
\x20 -s=<file>               generate a stub file (Rust when <file> ends in .rs)\n\
\x20 -i=<file>               generate an import alias file\n\
\x20 --ms                    MSVC compatibility\n\
\x20 --dbg                   Enable debug exports\n\
\x20 -n=<name>               name of the dll\n\
\x20 --version=<version>     Sets the version to create exports for\n\
\x20 --implib                generate a def file for an import library\n\
\x20 --no-private-warnings   suppress warnings about symbols that should be -private\n\
\x20 -a=<arch>               set architecture to <arch> (i386, x86_64, arm, arm64)\n\
\x20 --with-tracing          generate wine-like \"+relay\" trace trampolines (needs -s)\n";

/// The C returns -1 (and exit(-1)) for errors: 255 to the shell.
const FAIL: u8 = 255;

/// strtoul(s, NULL, 16) as `--version=0x` reads it.
fn hex_prefix(s: &str) -> u32 {
    let s = s.trim_start();
    let s = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    let end = s.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(s.len());
    u64::from_str_radix(&s[..end], 16).map_or(if end == 0 { 0 } else { u32::MAX }, |v| v as u32)
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() < 2 {
        print!("{USAGE}");
        return ExitCode::from(FAIL);
    }
    let mut opts = Options::default();
    let (mut def, mut stubs, mut lib_stub, mut implib_alias) = (None, None, None, None);
    let mut i = 1;
    while i < argv.len() && argv[i].starts_with('-') {
        let a = &argv[i];
        let lower = a.to_ascii_lowercase();
        let value = |c: char| {
            (a.len() >= 3 && a.as_bytes()[1] == c as u8 && a.as_bytes()[2] == b'=')
                .then(|| a[3..].to_string())
        };
        if lower == "--help" || lower == "-h" {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        } else if let Some(v) = value('d') {
            def = Some(v);
        } else if let Some(v) = value('l') {
            lib_stub = Some(v);
        } else if let Some(v) = value('s') {
            stubs = Some(v);
        } else if let Some(v) = value('i') {
            implib_alias = Some(v);
        } else if let Some(v) = value('n') {
            opts.dll_name = Some(v);
        } else if lower.starts_with("--version=0x") {
            opts.version = hex_prefix(&a["--version=0x".len()..]);
        } else if lower == "--implib" {
            opts.implib = true;
        } else if lower == "--ms" {
            opts.ms = true;
        } else if lower == "--dbg" {
            opts.dbg = true;
        } else if lower == "--no-private-warnings" {
            opts.no_private_warnings = true;
        } else if lower == "--with-tracing" {
            if stubs.is_none() {
                eprintln!("Error: cannot use --with-tracing without -s option.");
                return ExitCode::from(FAIL);
            }
            opts.tracing = true;
        } else if let Some(v) = value('a') {
            opts.arch = v;
        } else {
            eprintln!("Unrecognized option: {a}");
            return ExitCode::from(FAIL);
        }
        i += 1;
    }
    let Some(spec) = argv.get(i) else {
        print!("{USAGE}");
        return ExitCode::from(FAIL);
    };
    let source = match std::fs::read(spec) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("error: could not open file {spec}");
            return ExitCode::from(253);
        }
    };
    let stubs_rust = stubs
        .as_ref()
        .is_some_and(|s| s.len() > 3 && s.ends_with(".rs"));
    let want = Wanted {
        def: def.is_some(),
        stubs: stubs.is_some(),
        stubs_rust,
        lib_stub: lib_stub.is_some(),
        implib_alias: implib_alias.is_some(),
    };
    let out = match generate(&source, spec, &opts, want) {
        Ok(out) => out,
        Err(e) => {
            eprint!("{}", e.0);
            return ExitCode::from(FAIL);
        }
    };
    print!("{}", out.diagnostics.stdout);
    eprint!("{}", out.diagnostics.stderr);
    for (path, bytes) in [
        (def, out.def),
        (stubs, out.stubs),
        (lib_stub, out.lib_stub),
        (implib_alias, out.implib_alias),
    ] {
        if let (Some(path), Some(bytes)) = (path, bytes) {
            if std::fs::write(&path, bytes).is_err() {
                eprintln!("error: could not open output file {path}");
                return ExitCode::from(251);
            }
        }
    }
    ExitCode::SUCCESS
}
