//! `tools/codegen rust-notices [--check] [--only PREFIX]... [--root DIR]`: write the notice of
//! its C at the top of every `.rs` file listed in tools/rust-notices.tsv
//! (vibeos_codegen::rust_notices). A second run changes nothing. Every file's tokens are
//! compared before and after, and nothing is written if any file's differ. `--only` limits the
//! run to paths under PREFIX; `--check` writes nothing and exits 1 on any finding.
//!
//! `tools/codegen rust-notices --add RS C...`: list a new translation (or correct a row) and
//! write its notice. A C file that is only in history is given as `<commit>^:<path>`.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use vibeos_codegen::rust_notices::*;

pub const NAMES: &[&str] = &["rust-notices"];

struct Change {
    row: usize,
    seal: String,
    /// The file's new text, if it changes.
    text: Option<String>,
    no_notice: bool,
}

fn plan(
    root: &Path,
    row: &Row,
    index: usize,
    c: &BTreeMap<String, Option<String>>,
) -> Result<Option<Change>, String> {
    let bytes = std::fs::read(root.join(&row.rs)).map_err(|e| format!("{}: {e}", row.rs))?;
    let old = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", row.rs))?;
    let (block, notices) = match wanted(row, c) {
        Wanted::Block(block, notices) => (block, notices),
        Wanted::Sealed => {
            return match check_row(row, Some(&old), &Wanted::Sealed) {
                None => Ok(None),
                Some(why) => Err(format!(
                    "{why}. Its C has left the tree: name it as `<commit>^:<path>` with --add"
                )),
            }
        }
        Wanted::Missing(source) => {
            return Err(format!(
                "{}: its C {source} is not in the tree; name it as `<commit>^:<path>`",
                row.rs
            ))
        }
    };
    let new = put(&old, &block, &notices);
    if own_block(&new).map(|(b, _)| b).as_deref() != Some(&block)
        || put(&new, &block, &notices) != new
    {
        return Err(format!(
            "{}: the notice does not read back as written",
            row.rs
        ));
    }
    if new != old && tokens(&old)? != tokens(&new)? {
        return Err(format!(
            "{}: writing the notice would change the code",
            row.rs
        ));
    }
    Ok(Some(Change {
        row: index,
        seal: seal(&block),
        no_notice: block.starts_with(MARKER),
        text: (new != old).then_some(new),
    }))
}

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut root = vibeos_codegen::checkout();
    let (mut check, mut only, mut add) = (false, Vec::new(), Vec::new());
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "rust-notices" => {}
            "--check" => check = true,
            "--root" => root = PathBuf::from(it.next().ok_or("--root requires DIR")?),
            "--only" => only.push(it.next().ok_or("--only requires a path prefix")?),
            "--add" => add.extend(it.by_ref()),
            _ => return Err(format!("unexpected argument: {a}")),
        }
    }
    let mut map = load(&root)?;
    if !add.is_empty() {
        let [rs, sources @ ..] = &add[..] else {
            unreachable!()
        };
        if check || !only.is_empty() || sources.is_empty() || !rs.ends_with(".rs") {
            return Err("usage: rust-notices --add RS C...".into());
        }
        only.push(rs.clone());
        let note = map
            .rows
            .iter()
            .find(|r| r.rs == *rs)
            .map(|r| r.note.clone());
        map.rows.retain(|r| r.rs != *rs);
        map.rows.push(Row {
            rs: rs.clone(),
            sources: sources.to_vec(),
            seal: PENDING.into(),
            note: note.unwrap_or_default(),
        });
    }
    let chosen: Vec<usize> = (0..map.rows.len())
        .filter(|&i| {
            only.is_empty()
                || only
                    .iter()
                    .any(|p| Path::new(&map.rows[i].rs).starts_with(p))
        })
        .collect();
    if chosen.is_empty() {
        return Err(format!("no row of {MAP} is under {}", only.join(", ")));
    }
    let names: BTreeSet<&str> = chosen
        .iter()
        .flat_map(|&i| map.rows[i].sources.iter().map(String::as_str))
        .collect();
    let c = read_sources(&root, &names)?;
    if check {
        let (mut bad, mut pending) = (0, 0);
        for &i in &chosen {
            let row = &map.rows[i];
            pending += usize::from(row.seal == PENDING);
            let text = std::fs::read_to_string(root.join(&row.rs)).ok();
            if let Some(why) = check_row(row, text.as_deref(), &wanted(row, &c)) {
                eprintln!("{why}");
                bad += 1;
            }
        }
        println!(
            "{} files checked, {pending} still to be written, {bad} wrong",
            chosen.len()
        );
        return Ok(u8::from(bad > 0));
    }
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let results: Vec<Result<Option<Change>, String>> = std::thread::scope(|s| {
        let handles: Vec<_> = chosen
            .chunks(chosen.len().div_ceil(workers))
            .map(|part| {
                let (map, c, root) = (&map, &c, &root);
                s.spawn(move || {
                    part.iter()
                        .map(|&i| plan(root, &map.rows[i], i, c))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("worker"))
            .collect()
    });
    let errors: Vec<_> = results.iter().filter_map(|r| r.as_ref().err()).collect();
    if !errors.is_empty() {
        errors.iter().for_each(|e| eprintln!("{e}"));
        return Err(format!(
            "{} files cannot be done; nothing was written",
            errors.len()
        ));
    }
    let (mut changed, mut bare) = (0, 0);
    for change in results.into_iter().flatten().flatten() {
        let row = &mut map.rows[change.row];
        if let Some(text) = change.text {
            std::fs::write(root.join(&row.rs), text).map_err(|e| format!("{}: {e}", row.rs))?;
            changed += 1;
        }
        if change.no_notice {
            println!("no notice in the original: {}", row.rs);
            bare += 1;
        }
        row.seal = change.seal;
    }
    std::fs::write(root.join(MAP), print_map(&map)).map_err(|e| format!("{MAP}: {e}"))?;
    if let Some(rs) = add.first() {
        // Settled, so nobody needs to review it any more.
        let review =
            std::fs::read_to_string(root.join(REVIEW)).map_err(|e| format!("{REVIEW}: {e}"))?;
        let kept: String = review
            .split_inclusive('\n')
            .filter(|l| l.split('\t').next() != Some(rs))
            .collect();
        if kept != review {
            std::fs::write(root.join(REVIEW), kept).map_err(|e| format!("{REVIEW}: {e}"))?;
        }
    }
    println!(
        "{} files: {changed} changed, tokens the same in each; {bare} whose C has no notice",
        chosen.len()
    );
    Ok(0)
}
