//! `tools/codegen csr-layout [--check] [--root DIR]`: regenerate the WoW64 CSR message
//! table (see vibeos_codegen::csr_layout). Needs this tree's build-i386 and build-amd64.
//! `--check` exits 1 when the committed table differs from a fresh generation.
use std::path::PathBuf;
use vibeos_codegen::csr_layout::{render, OUTPUT};

pub const NAMES: &[&str] = &["csr-layout"];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(".");
    let mut check = false;
    let mut it = args
        .into_iter()
        .skip_while(|a| !NAMES.contains(&a.as_str()))
        .skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--check" => check = true,
            "--root" => root = PathBuf::from(it.next().ok_or("--root needs a value")?),
            other => return Err(format!("csr-layout: unknown argument {other}")),
        }
    }
    let fresh = render(&root)?;
    let out = root.join(OUTPUT);
    let committed = std::fs::read_to_string(&out).ok();
    if committed.as_deref() == Some(fresh.as_str()) {
        eprintln!("OK: {OUTPUT} is current");
        return Ok(0);
    }
    if check {
        eprintln!("STALE: {OUTPUT} differs from a fresh generation; run tools/codegen csr-layout");
        return Ok(1);
    }
    std::fs::write(&out, &fresh).map_err(|e| format!("{}: {e}", out.display()))?;
    eprintln!("WROTE: {OUTPUT} ({} lines)", fresh.lines().count());
    Ok(0)
}
