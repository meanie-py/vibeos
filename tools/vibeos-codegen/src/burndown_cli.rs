//! `tools/codegen ucrt-burndown [--arch A] [--top N] [--file SRC]`: how much of
//! ucrtbase.dll is still Microsoft's (vibeos_codegen::ucrt_burndown). A report: never writes.
use std::path::PathBuf;
use vibeos_codegen::ucrt_burndown::{classify, report, SPEC};

pub const NAMES: &[&str] = &["ucrt-burndown"];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut arch, mut top, mut file) = ("i386".to_string(), 20usize, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = |flag: &str| it.next().ok_or(format!("{flag} requires a value"));
        match a.as_str() {
            "ucrt-burndown" => {}
            "--root" => root = val("--root")?.into(),
            "--arch" => arch = val("--arch")?,
            "--top" => top = val("--top")?.parse().map_err(|e| format!("--top: {e}"))?,
            // An empty --file is no --file, as argparse's truthiness test made it.
            "--file" => file = Some(val("--file")?).filter(|f| !f.is_empty()),
            _ => return Err(format!("unexpected ucrt-burndown argument: {a}")),
        }
    }
    if !["i386", "amd64", "arm64"].contains(&arch.as_str()) {
        return Err(format!("--arch must be i386, amd64 or arm64, not {arch}"));
    }
    let spec = std::fs::read_to_string(root.join(SPEC)).map_err(|e| format!("{SPEC}: {e}"))?;
    let b = classify(&root, &arch, &spec)?;
    print!("{}", report(&b, &arch, top, file.as_deref()));
    Ok(0)
}
