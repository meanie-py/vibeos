//! A bare mask on a flags, options, access or attributes field that is none of the bits the C twin uses there.
//!
//! `PspDeleteProcess` tested `Flags & 0x1`, CreateReported, where the C reads the bit field
//! `HasAddressSpace`, 0x40000; `FsRtlCheckOplock` tested IRP_NOCACHE for IRP_PAGING_IO
//! (2026-12-23). scan_mask_drift checks cleared bits and named masks, not a bare tested one.
//!
//! Per function, against the same-module C function of the same name: the bits the C combines with
//! that field (`x->Flags & NAME`, `|= NAME`, `&= ~NAME`, `FlagOn(x->Flags, NAME)`,
//! `InterlockedOr(&x->Flags, NAME)`, `PspSetProcessFlag(x, NAME)`), with their values from the
//! bindgen islands. Where it masks nothing on that field, the position the compiler gave each bit
//! field the C function names; a name that is also an ordinary field somewhere says nothing. A bare
//! Rust mask with a bit outside all of them is a finding. A C mask of unknown value settles
//! nothing. `// nolint: mask-vs-c (why)` on the line suppresses.
//!
//! Not seen: a field whose name has none of flag, options, access or attributes in it (`style`), and
//! a C mask whose value the bindings and headers don't give.
use super::assign_literal_vs_c::{headers, island, number, plain, waived, Values};
use crate::{twins, Corpus, Rule, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

pub struct MaskVsC;
const ISLANDS: &[SourceSet] = &[
    crate::catalog::SOURCES[0],
    crate::catalog::SOURCES[1],
    crate::catalog::SOURCES[2],
    SourceSet::tree("mask-vs-c-islands", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".responses"])
        .with_inputs(),
];

impl Rule for MaskVsC {
    fn name(&self) -> &'static str {
        "scan_mask_vs_c"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        ISLANDS
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let (mut known, mut fields) = (headers(c), Values::new());
        for f in c.sources("mask-vs-c-islands") {
            if f.path.to_string_lossy().contains("bindgen_") {
                island(&f.text, &mut known);
                bit_fields(&f.text, &mut fields);
            }
        }
        for f in c.sources("mask-vs-c-islands") {
            if f.path.to_string_lossy().contains("bindgen_") {
                for m in PLAIN_FIELD.captures_iter(&f.text) {
                    fields.remove(&m[1]);
                }
            }
        }
        let index = c.c_twins();
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path, index, &known, &fields)
                    .into_iter()
                    .map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bmask-vs-c\b").unwrap());
static BIT_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"pub fn (\w+)\(&self\) -> \w+ \{\s*unsafe \{[^}]{0,120}?get_const::<(\d+)usize, (\d+)u8>",
    )
    .unwrap()
});
static PLAIN_FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s+pub (\w+): ").unwrap());
const RS_NUM: &str = r"(?P<num>0x[0-9a-fA-F_]+|\d[\d_]*)(?:_?[iu](?:8|16|32|64|size))?\b";
/// `x.Flags & 1`, `x.Flags |= 1`, `x.Flags &= !1`, `addr_of_mut!(x.Flags) .. .fetch_or(1`, and
/// `PspSetProcessFlag(x, 1)`.
static RS_MASK: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        format!(r"\b(?:(?P<base>\w+)\)*\s*\.\s*)?(?P<name>[A-Za-z_]\w*)\)?(?:\s+as\s+\w+\)?)*\s*(?:&=?|\|=)\s*!?\s*\(?\s*{RS_NUM}"),
        format!(r"\.(?P<name>[A-Za-z_]\w*)\s*\)[^;{{}}]*?\.fetch_(?:or|and)\(\s*!?\(?\s*{RS_NUM}"),
        format!(r"\b(?P<name>\w+(?:Set|Clear)\w*Flags?)\([^;,]*,\s*{RS_NUM}"),
        format!(r"\bInterlocked(?:Or|And)\([^;]*?(?P<name>\w+)\s*\)[^;,]*,\s*!?\(?\s*{RS_NUM}"),
    ]
    .iter()
    .map(|r| Regex::new(r).unwrap())
    .collect()
});
/// What the C combines with the named field: everything up to the end of that operand.
const C_OPERAND: &str = r"(?P<mask>\(?[~\s(]*[\w\s|~()]+)";
static C_MASK: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        format!(r"\b(?:(?P<base>\w+)\s*(?:->|\.)\s*)?(?P<name>[A-Za-z_]\w*)\)*\s*(?:&=?|\|=)\s*{C_OPERAND}"),
        format!(r"\b\w*(?:FlagOn|SetFlag|ClearFlag|(?:SET|CLEAR|TEST)_FLAG|InterlockedOr|InterlockedAnd)\w*\s*\([^;,]*?(?:(?P<base>\w+)\s*(?:->|\.)\s*)?(?P<name>\w+)\s*\)*,\s*{C_OPERAND}"),
        format!(r"\b(?P<name>\w+(?:Set|Clear)\w*Flags?)\s*\([^;,]*,\s*{C_OPERAND}"),
    ]
    .iter()
    .map(|r| Regex::new(r).unwrap())
    .collect()
});
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\w+\b").unwrap());
static MEMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:->|\.)\s*([A-Za-z_]\w*)").unwrap());

fn bit_fields(text: &str, fields: &mut Values) {
    for m in BIT_FIELD.captures_iter(text) {
        if let (Ok(at), Ok(width)) = (m[2].parse::<u32>(), m[3].parse::<u32>()) {
            if at + width <= 64 {
                let mask = ((1i128 << width) - 1) << at;
                fields.entry(m[1].to_owned()).or_default().insert(mask);
            }
        }
    }
}

/// Every match, each looked for from the end of the operand before it: `if (flags & A) flags &= B;`
/// has two, and the text a match runs over reaches into the next.
fn each<'a>(re: &Regex, body: &'a str) -> Vec<regex::Captures<'a>> {
    let (mut out, mut at) = (vec![], 0);
    while let Some(m) = re.captures_at(body, at) {
        let mask = m.name("mask").unwrap();
        at = (mask.start() + operand(mask.as_str()).len()).max(at + 1);
        out.push(m);
    }
    out
}

/// The operand alone: up to the bracket that closes what stands around it.
fn operand(text: &str) -> &str {
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return &text[..at],
            ')' => depth -= 1,
            _ => {}
        }
    }
    text
}

/// The bits a mask is about: `flags &= 0xffff00ff` clears bits 8 to 15 and says nothing about the
/// rest. Read as it stands, it let any mask in win32k's DrawTextW pass (2026-12-24).
fn touched(mask: i128) -> i128 {
    if (0x8000_0000..=0xFFFF_FFFF).contains(&mask) && mask.count_ones() > 16 {
        !mask & 0xFFFF_FFFF
    } else {
        mask
    }
}

struct Bits {
    all: i128,
    names: BTreeSet<String>,
}

fn object(m: &regex::Captures) -> Option<String> {
    m.name("base").map(|b| plain(b.as_str()))
}

/// The bits the C combines with `field`, or None when it does not say or a value is not known.
/// Where the C masks the field on an object of the name `base`, only those count: an IRP's Flags
/// are not an oplock's.
fn c_bits(
    field: &str,
    base: Option<String>,
    body: &str,
    known: &Values,
    fields: &Values,
) -> Option<Bits> {
    let masks: Vec<_> = C_MASK
        .iter()
        .flat_map(|re| each(re, body))
        .filter(|m| plain(&m["name"]) == plain(field))
        .collect();
    let same_object = base.is_some() && masks.iter().any(|m| object(m) == base);
    let mut bits = Bits {
        all: 0,
        names: BTreeSet::new(),
    };
    for m in &masks {
        if same_object && object(m) != base {
            continue;
        }
        for w in WORD.find_iter(operand(&m["mask"])) {
            let w = w.as_str();
            if w.starts_with(|c: char| c.is_ascii_digit()) {
                bits.all |= touched(number(w, true)?);
            } else {
                bits.all |= known.get(w)?.iter().fold(0, |a, v| a | v);
                bits.names.insert(w.to_owned());
            }
        }
    }
    if !bits.names.is_empty() {
        return Some(bits);
    }
    // A bit field shares its word with a member, never with a local variable.
    base?;
    for m in MEMBER.captures_iter(body) {
        if let Some(masks) = fields.get(&m[1]) {
            bits.all |= masks.iter().fold(0, |a, v| a | v);
            bits.names.insert(m[1].to_owned());
        }
    }
    (!bits.names.is_empty()).then_some(bits)
}

fn scan(
    text: &str,
    path: &Path,
    index: &twins::CIndex,
    known: &Values,
    fields: &Values,
) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let Some(twin) = twins::closest(path, index.get(&fun.name)) else {
            continue;
        };
        let mut c_body = None;
        for m in RS_MASK.iter().flat_map(|re| re.captures_iter(&fun.body)) {
            let name = &m["name"];
            let kind = name.to_ascii_lowercase();
            if !["flag", "options", "access", "attributes"]
                .iter()
                .any(|k| kind.contains(k))
            {
                continue;
            }
            let Some(mask) = number(&m["num"], false).map(touched) else {
                continue;
            };
            let c_body = c_body.get_or_insert_with(|| twins::blank_c(&twin.body));
            let Some(bits) = c_bits(name, object(&m), c_body, known, fields) else {
                continue;
            };
            if mask & !bits.all & 0xFFFF_FFFF == 0 {
                continue;
            }
            let at = fun.body_start + m.name("num").map_or(0, |x| x.start());
            let line = newlines.partition_point(|&nl| nl < at) + 1;
            if waived(&lines, line, &NOLINT) {
                continue;
            }
            let names: Vec<_> = bits
                .names
                .iter()
                .map(|n| {
                    let v = known.get(n).or(fields.get(n)).unwrap();
                    let v: Vec<_> = v.iter().map(|v| format!("{v:#x}")).collect();
                    format!("{n} ({})", v.join(" or "))
                })
                .collect();
            out.push(format!(
                "{line}: mask-vs-c {}: Rust uses {name} with {mask:#x} where the C ({}:{}) uses {}",
                fun.name,
                twin.path.display(),
                twin.line,
                names.join(", ")
            ));
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const ISLE: &str = "pub const IRP_NOCACHE: u32 = 1;\npub const IRP_PAGING_IO: u32 = 2;\npub const DELETE_BIT: u32 = 8;\nimpl U {\n    pub fn HasAddressSpace(&self) -> ULONG {\n        unsafe { (self._bitfield_1.get_const::<18usize, 1u8>() as u32) }\n    }\n}\n";
    const C: &str = "VOID NTAPI PspDeleteProcess(IN PVOID ObjectBody)\n{\n    if (Process->HasAddressSpace) x();\n    if (Irp->IrpFlags & IRP_PAGING_IO) y();\n    if (BooleanFlagOn(File->FoFlags, IRP_PAGING_IO)) y();\n    InterlockedOr((PLONG)&Process->PsFlags, DELETE_BIT);\n    PspSetProcessFlag(Process, DELETE_BIT);\n    a = b->OtherFlags & Mystery;\n    if (TEST_FLAG(Srb->SrbFlags, DELETE_BIT)) z();\n    if (IntOplock->LockFlags & IRP_NOCACHE) z();\n    if (Irp->LockFlags & IRP_PAGING_IO) z();\n    if (Stack->Parameters.Create.Options & IRP_PAGING_IO) z();\n    if (text_flags & DELETE_BIT) text_flags &= 0xffff00ff;\n}\n";

    fn run(rust_body: &str) -> Vec<String> {
        let (mut known, mut fields) = (Values::new(), Values::new());
        island(ISLE, &mut known);
        bit_fields(ISLE, &mut fields);
        let c = C.to_owned();
        let file = crate::SourceFile::new(PathBuf::from("ntoskrnl/ps/kill.c"), c);
        let index = twins::CIndex::from_files([&file]);
        let rust = format!("unsafe fn PspDeleteProcess(o: PVOID) {{\n    {rust_body}\n}}\n");
        let path = Path::new("sdk/lib/rust/ps-rust/src/kill.rs");
        scan(&rust, path, &index, &known, &fields)
    }

    #[test]
    fn a_bit_the_c_does_not_use_is_flagged() {
        for bad in [
            "if (*p).u.Flags & 0x1 != 0 { x(); }",
            "if ((*irp).IrpFlags & 0x00000001) != 0 { y(); }",
            "if ((*f).FoFlags as u32 & 0x1) != 0 { y(); }",
            "AtomicU32::from_ptr(addr_of_mut!((*p).PsFlags) as *mut u32)\n.fetch_or(0x4u32, SeqCst);",
            "PspSetProcessFlag(p, 0x4u32);",
            "if (*srb).SrbFlags & 0x4 != 0 { z(); }",
            "if ((*Irp).LockFlags & 0x00000001) != 0 { z(); }",
            "if ((*stack).Parameters.Create.Options & 0x00000400) == 0 { z(); }",
            "if text_flags & 0x40000000 != 0 { z(); }",
            "text_flags &= 0xfff0ffff;",
        ] {
            assert_eq!(run(bad).len(), 1, "{bad}");
        }
        assert!(run("if (*p).u.Flags & 0x1 != 0 { x(); }")[0].contains("HasAddressSpace (0x40000)"));
    }

    #[test]
    fn the_same_bit_or_an_unsettled_one_passes() {
        for ok in [
            "if (*p).u.Flags & 0x40000 != 0 { x(); }",
            "if ((*irp).IrpFlags & 0x2) != 0 { y(); }",
            "PspSetProcessFlag(p, 0x8u32);",
            "if my_flags & 0x1 != 0 { x(); }",
            "if (*srb).SrbFlags & 0x8 != 0 { z(); }",
            "if ((*int_oplock).LockFlags & 0x1) != 0 { z(); }",
            "if ((*other).LockFlags & 0x1) != 0 { z(); }",
            "if ((*b).OtherFlags & 0x40) != 0 { y(); }",
            "if (*p).Count & 0x1 != 0 { x(); }",
            "if text_flags & 0x8 != 0 { text_flags &= 0xffff00ff; }",
            "(*irp).IrpFlags &= !0x1; // nolint: mask-vs-c (why)",
        ] {
            assert!(run(ok).is_empty(), "{ok}: {:?}", run(ok));
        }
    }
}
