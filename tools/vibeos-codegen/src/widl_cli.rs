//! `tools/codegen widl-to-rust <iface>_s.c --symobj <iface>_s.c.obj --arch A --nm NM -o OUT`:
//! the widl RPC server stub as Rust against `midl-rt` (vibeos_codegen::widl_rust). Same
//! arguments and stderr line as the tools/widl_to_rust.py it replaces; the companion
//! `<iface>_s.h` is read from beside the `.c` when present.
use std::{path::PathBuf, process::Command};
use vibeos_codegen::widl_rust::{translate, Input};

pub const NAMES: &[&str] = &["widl-to-rust"];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let (mut c_file, mut symobj, mut arch, mut out) = (None, None, None, None);
    let mut nm = "nm".to_owned();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = |what: &str| it.next().ok_or(format!("{what} requires a value"));
        match a.as_str() {
            "widl-to-rust" => {}
            "--root" => {
                value("--root")?;
            }
            "--symobj" => symobj = Some(value("--symobj")?),
            "--arch" => arch = Some(value("--arch")?),
            "--nm" => nm = value("--nm")?,
            "-o" | "--out" => out = Some(value("-o")?),
            s if s.starts_with('-') => {
                return Err(format!("unexpected widl-to-rust argument: {s}"))
            }
            _ if c_file.is_none() => c_file = Some(PathBuf::from(a)),
            _ => return Err(format!("unexpected widl-to-rust argument: {a}")),
        }
    }
    let usage =
        "usage: widl-to-rust C_FILE --symobj OBJ --arch {i386,amd64,arm64} [--nm NM] -o OUT";
    let (Some(c_file), Some(symobj), Some(arch), Some(out)) = (c_file, symobj, arch, out) else {
        return Err(usage.into());
    };
    if !matches!(arch.as_str(), "i386" | "amd64" | "arm64") {
        return Err(usage.into());
    }
    let read =
        |p: &PathBuf| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let c = read(&c_file)?;
    let header_path = c_file.with_extension("h");
    let header = if header_path.exists() {
        read(&header_path)?
    } else {
        String::new()
    };
    // As the Python did: nm's stdout, whatever its exit status (a missing symbol fails below).
    let nm_out = Command::new(&nm)
        .arg(&symobj)
        .output()
        .map_err(|e| format!("{nm}: {e}"))?;
    let result = translate(&Input {
        c: &c,
        header: &header,
        nm: &String::from_utf8_lossy(&nm_out.stdout),
        arch: &arch,
    })
    .map_err(|e| format!("widl_to_rust: ERROR: {e}"))?;
    std::fs::write(&out, &result.rust).map_err(|e| format!("{out}: {e}"))?;
    eprintln!(
        "widl_to_rust: {} v{}.{} → {out} ({} routines, proc={}B type={}B)",
        result.iface,
        result.version.0,
        result.version.1,
        result.routines,
        result.proc_len,
        result.type_len
    );
    Ok(0)
}
