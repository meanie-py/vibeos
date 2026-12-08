//! `tools/codegen module-facts <target> [--dir D] [--output-crate C] [--tus a.c,b.c] [--root R]`:
//! `--tu <repo-relative file>` asks for the module that owns the file instead of naming it;
//! with `--live`, only whether some target compiles it (`{"tu", "live"}`, exit 0).
//! a module's flip state and crates as JSON (`vibeos_codegen::module_facts`). Exit 0 when
//! every fact is settled, 2 when any is `{"unknown": ...}`, so a caller can't read a
//! refusal as an answer.
use std::path::PathBuf;
use vibeos_codegen::module_facts;
pub const NAMES: &[&str] = &["module-facts"];

fn unsettled(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Object(m) => m.contains_key("unknown") || m.values().any(unsettled),
        serde_json::Value::Array(a) => a.iter().any(unsettled),
        _ => false,
    }
}

pub fn run(raw: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut target, mut output, mut tus, mut dir) = (None, None, Vec::new(), None);
    let mut tu: Option<String> = None;
    let mut live_only = false;
    let mut args = raw.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "module-facts" => {}
            "--root" => root = args.next().ok_or("--root requires a directory")?.into(),
            "--dir" => {
                dir = Some(
                    args.next()
                        .ok_or("--dir requires a repo-relative directory")?,
                )
            }
            "--output-crate" => {
                output = Some(args.next().ok_or("--output-crate requires a crate")?)
            }
            "--tu" => tu = Some(args.next().ok_or("--tu requires a repo-relative file")?),
            "--live" => live_only = true,
            "--tus" => tus.extend(
                args.next()
                    .ok_or("--tus requires a comma-separated list")?
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
            ),
            s if !s.starts_with('-') && target.is_none() => target = Some(arg),
            _ => return Err(format!("unexpected module-facts argument: {arg}")),
        }
    }
    let root = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    if let (Some(tu), true) = (&tu, live_only) {
        println!(
            "{}",
            serde_json::json!({ "tu": tu, "live": module_facts::tu_live(&root, tu) })
        );
        return Ok(0);
    }
    if let Some(tu) = &tu {
        match module_facts::owner_of(&root, tu) {
            Ok((t, d)) => {
                target.get_or_insert(t);
                dir.get_or_insert(d);
            }
            Err(why) => {
                println!("{}", serde_json::json!({ "tu": tu, "unknown": why }));
                return Ok(2);
            }
        }
    }
    let target = target.ok_or(
        "usage: module-facts <cmake target> | --tu <file> [--dir D] [--output-crate C] [--tus a.c,b.c]",
    )?;
    let facts = module_facts::facts(&root, &target, dir.as_deref(), output.as_deref(), &tus);
    println!(
        "{}",
        serde_json::to_string_pretty(&facts).map_err(|e| e.to_string())?
    );
    Ok(if unsettled(&facts) { 2 } else { 0 })
}
