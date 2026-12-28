//! Every string in an RPC reply has a block of its own.
//!
//! The server stub gives each pointer of a reply to `midl_user_free` by itself, so each comes from
//! a `midl_user_allocate` of its own.
//!
//! Flagged: in a crate that registers an RPC server, a field set to an address inside a block
//! that the same function got from `midl_user_allocate` and hands out. A block that stays in the
//! function, and a client's block, are fine. An exception that is right says so with
//! `// nolint: rpc-own-blocks (why)` in the function.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub struct RpcOwnBlocks;
impl Rule for RpcOwnBlocks {
    fn name(&self) -> &'static str {
        "scan_rpc_own_blocks"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let krate = |path: &str| {
            path.strip_prefix("sdk/lib/rust/")
                .and_then(|p| p.split('/').next())
                .map(str::to_owned)
        };
        let mut crates = BTreeMap::<String, (bool, Vec<_>)>::new();
        for f in c.rust_files() {
            let path = f.path.to_string_lossy();
            if SKIP.is_match(&path) {
                continue;
            }
            let (registers, allocates) = (REGISTERS.is_match(&f.text), ALLOCATES.is_match(&f.text));
            if !registers && !allocates {
                continue;
            }
            let Some(name) = krate(&path) else { continue };
            let entry = crates.entry(name).or_default();
            entry.0 |= registers;
            if allocates {
                entry.1.push(f);
            }
        }
        let files: Vec<_> = crates
            .into_values()
            .filter(|(server, _)| *server)
            .flat_map(|(_, f)| f)
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path)
                    .into_iter()
                    .map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

static SKIP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$)").unwrap());
static REGISTERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bRpcServerRegisterIf(?:2|3|Ex)?\s*\(").unwrap());
static ALLOCATES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bmidl_user_allocate\s*\(").unwrap());
static BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(\w+)\s*(?::[^=;]*)?=\s*(?:unsafe\s*\{\s*)?(?:\w+::)*midl_user_allocate\s*\(",
    )
    .unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\brpc-own-blocks\b").unwrap());

fn scan(text: &str, path: &std::path::Path) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let blocks: BTreeSet<&str> = BLOCK
            .captures_iter(&fun.body)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        if blocks.is_empty()
            || NOLINT.is_match(&text[fun.body_start..fun.body_start + fun.body.len()])
        {
            continue;
        }
        for block in blocks {
            for (at, field) in inner_fields(&fun.body, block) {
                let line = newlines.partition_point(|&nl| nl < fun.body_start + at) + 1;
                out.push(format!(
                    "{line}: rpc-own-blocks {}: {field} points into {block}'s block; every string in an RPC reply has a block of its own",
                    fun.name
                ));
            }
        }
    }
    out
}

/// Fields that `body` sets to an address inside `block`, where the function hands `block` out.
fn inner_fields(body: &str, block: &str) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    let re = |s: String| Regex::new(&s).unwrap();
    // `*Reply = block`, `(*Reply).Buffer = block as T`, `write_volatile(reply, block as T)`.
    let handed_out = re(format!(
        r"(?:\*\s*\w+|\)\s*\.\s*[\w.]+)\s*=\s*{block}\s*(?:;|as\b)|\bwrite(?:_volatile|_unaligned)?\s*\([^;]*,\s*{block}\s*(?:\)|as\b)|\breturn\s+{block}\b"
    ));
    if !handed_out.is_match(body) {
        return found;
    }
    let inside = format!(
        r"\(*\s*{block}(?:\s+as\s+(?:usize|\*\w+\s+\w+|P\w+))?\s*\)?\s*\.\s*(?:wrapping_)?(?:byte_)?(?:add|offset)\s*\("
    );
    const FIELD: &str = r"\)\s*\.\s*([\w.\[\] ]+?)\s*=\s*";
    for m in re(format!("{FIELD}{inside}")).captures_iter(body) {
        found.insert((m.get(1).unwrap().start(), m[1].to_owned()));
    }
    for m in re(format!(r"(\w+)\s*(?::[^=;]*)?=\s*{inside}")).captures_iter(body) {
        let cursor = m.get(1).unwrap();
        if body[..cursor.start()].trim_end().ends_with('.') {
            continue;
        }
        for f in re(format!(r"{FIELD}{}\s*(?:;|as\b)", cursor.as_str())).captures_iter(body) {
            found.insert((
                f.get(1).unwrap().start(),
                format!("{} (through {})", &f[1], cursor.as_str()),
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;

    const SERVER: &str =
        "unsafe fn start() { RpcServerRegisterIf(iface, null_mut(), null_mut()); }\n";

    fn run(main: &str, rust: &str) -> Vec<String> {
        let file = |name: &str, text: &str| SourceFile::new(name.into(), text.into());
        let c = Corpus::new(
            PathBuf::from("."),
            vec![
                file("sdk/lib/rust/x-rust/src/lib.rs", main),
                file("sdk/lib/rust/x-rust/src/a.rs", rust),
            ],
        );
        RpcOwnBlocks.run(&c).unwrap()
    }

    /// The four shapes: set directly, through a cursor, as the next element, through a local.
    const DIRECT_FIELD: &str = "unsafe fn DirectField(Reply: *mut LPREPLY) {
    pReply = midl_user_allocate(dwSize as SIZE_T) as PREPLY;
    (*pReply).Level100.name = (pReply as usize)
        .wrapping_add(core::mem::size_of::<LEVEL_100>() as usize) as LPWSTR;
    *Reply = pReply as LPREPLY;
}\n";
    const THROUGH_A_CURSOR: &str = "unsafe fn ThroughACursor(pContainer: LPCONTAINER) {
    pRows = midl_user_allocate(dwRequiredSize as SIZE_T) as PROW;
    pString = ((pRows as usize).wrapping_add((n as usize).wrapping_mul(size_of::<ROW>()))) as PWSTR;
    (*pRows.offset(dwIndex as isize)).Command = pString;
    pString = ((pString as usize).wrapping_add(2)) as PWSTR;
    (*pContainer).Buffer = pRows as LPROW;
}\n";
    const NEXT_ELEMENT: &str = "unsafe fn NextElement(Reply: *mut PVALUE) {
    pValue = midl_user_allocate(size_of::<VALUE>() + n) as PVALUE;
    (*pValue).Buffer = pValue.add(1) as PBYTE;
    *Reply = pValue;
}\n";
    const THROUGH_A_LOCAL: &str = "unsafe fn ThroughALocal(reply: *mut PINFO) -> u32 {
    let buffer = MIDL_user_allocate(size) as *mut INFO;
    let flat =
        (buffer as *mut u8).add(size_of::<INFO>()) as *mut u16;
    (*buffer).Name = flat;
    write_volatile(reply, buffer as PINFO);
    0
}\n";

    #[test]
    fn a_reply_with_its_text_in_the_structures_block_is_flagged() {
        for (body, line, field) in [
            (DIRECT_FIELD, 3, "Level100.name"),
            (THROUGH_A_CURSOR, 4, "Command (through pString)"),
            (NEXT_ELEMENT, 3, "Buffer"),
            (THROUGH_A_LOCAL, 5, "Name (through flat)"),
        ] {
            let hits = run(SERVER, body);
            assert_eq!(hits.len(), 1, "{hits:?}");
            assert!(
                hits[0].starts_with(&format!(
                    "sdk/lib/rust/x-rust/src/a.rs:{line}: rpc-own-blocks "
                )),
                "{hits:?}"
            );
            assert!(
                hits[0].contains(&format!(": {field} points into")),
                "{hits:?}"
            );
        }
    }

    #[test]
    fn a_client_a_block_that_stays_and_own_blocks_are_not() {
        // A client's own block.
        assert!(run("unsafe fn start() {}\n", NEXT_ELEMENT).is_empty());
        // A stored value read into a block that the function frees.
        let stays = "unsafe fn BlockThatStays(Info: *mut PINFO) {
    stored = MIDL_user_allocate(n as usize) as PUNICODE_STRING;
    (*stored).Buffer = ((stored as usize).wrapping_add((*stored).Buffer as usize)) as LPWSTR;
    let name_buffer = MIDL_user_allocate(n) as LPWSTR;
    (*p).Name.Buffer = name_buffer;
    MIDL_user_free(stored as *mut c_void);
    *Info = p as PINFO;
}\n";
        assert!(run(SERVER, stays).is_empty());
        let own = "unsafe fn OwnBlocks(Info: *mut PINFO) {
    let info = midl_user_allocate(size_of::<INFO>()) as PINFO;
    let name = midl_user_allocate(n) as LPWSTR;
    // not (*info).name = info.add(1) as LPWSTR;
    (*info).name = name;
    *Info = info;
}\n";
        assert!(run(SERVER, own).is_empty());
        let nolint =
            NEXT_ELEMENT.replacen('{', "{ // nolint: rpc-own-blocks (freed whole by hand)", 1);
        assert!(run(SERVER, &nolint).is_empty());
    }
}
