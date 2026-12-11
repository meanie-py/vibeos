//! A pointer step past a STRUCT that the translation turned into a step past one BYTE.
//!
//! C reaches the data after a header with `(const UCHAR *)(blob + 1)`: `blob` is a struct
//! pointer, so `+ 1` steps `sizeof(*blob)` bytes, and only then is the result cast. Moving the
//! cast inside the parentheses -- Rust `(blob as *const UCHAR).add(1)` -- steps ONE byte. It
//! compiles, and every field read through it is shifted. bcrypt's `import_rsa_key` shipped
//! this: the public exponent and modulus were read from inside the BCRYPT_RSAKEY_BLOB header,
//! every RSA private-key import failed STATUS_INTERNAL_ERROR (39 winetest failures the C build
//! does not have).
//!
//! Flagged per Rust site `(X as *const|mut <byte type>).add|offset(N)` against the same-module C
//! twin: the twin casts `(X + N)` (the step happens on X's own type), never steps X as bytes,
//! and does not declare X as a byte pointer. `// nolint: struct-step-vs-c (why)` suppresses.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::sync::LazyLock;

pub struct StructStepVsC;
impl Rule for StructStepVsC {
    fn name(&self) -> &'static str {
        "scan_struct_step_vs_c"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let index = c.c_twins();
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| RUST_STEP.is_match(&f.text))
            .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path, index)
                    .into_iter()
                    .map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

const BYTE: &str = r"(?:UCHAR|BYTE|CHAR|u8|i8|c_char|c_uchar|::core::ffi::c_char|core::ffi::c_char|::core::ffi::c_uchar|core::ffi::c_uchar)";
static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
static RUST_STEP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"\(\s*([A-Za-z_]\w*)\s+as\s+\*(?:const|mut)\s+{BYTE}\s*\)\s*\.(?:add|offset)\(\s*(\d+)(?:\s*as\s+\w+)?\s*\)"
    ))
    .unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bstruct-step-vs-c\b").unwrap());

fn scan(text: &str, path: &std::path::Path, index: &twins::CIndex) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let line_of = |at: usize| newlines.partition_point(|&nl| nl < at) + 1;
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        if !RUST_STEP.is_match(&fun.body) {
            continue;
        }
        let twins: Vec<_> = index
            .get(&fun.name)
            .iter()
            .filter(|t| twins::same_module(path, t))
            .collect();
        if twins.is_empty() {
            continue;
        }
        for m in RUST_STEP.captures_iter(&fun.body) {
            let (var, n) = (&m[1], &m[2]);
            let v = regex::escape(var);
            // C steps on the var's own type, then casts: `(T *)(var + N)`.
            let struct_step =
                Regex::new(&format!(r"\)\s*\(\s*{v}\s*\+\s*{n}\s*\)")).expect("regex");
            // C already steps bytes: `(BYTE *)var + N`, `((char *)var) + N`.
            let byte_step = Regex::new(&format!(
                r"\(\s*(?:const\s+)?(?:unsigned\s+char|char|UCHAR|BYTE|CHAR)\s*\*\s*\)\s*(?:{v}\s*\)?|\(\s*{v}\s*\))\s*\+"
            ))
            .expect("regex");
            // ...or the var IS a byte pointer.
            let byte_decl = Regex::new(&format!(
                r"\b(?:unsigned\s+char|char|UCHAR|BYTE|CHAR|PBYTE|LPBYTE|PUCHAR|LPSTR|LPCSTR|PSTR|PCSTR)\s*(?:const\s*)?\**\s*{v}\b"
            ))
            .expect("regex");
            let flagged = twins.iter().any(|t| {
                let decl = format!("{}{}", t.params, t.body);
                struct_step.is_match(&t.body)
                    && !byte_step.is_match(&t.body)
                    && !byte_decl.is_match(&decl)
            });
            if !flagged {
                continue;
            }
            let line = line_of(fun.body_start + m.get(0).unwrap().start());
            if lines.get(line - 1).is_some_and(|l| NOLINT.is_match(l)) {
                continue;
            }
            out.push(format!(
                "{line}: struct-step-vs-c {}: `({var} as *<byte>).add({n})` steps {n} BYTE(s); the C \
                 twin casts `({var} + {n})`, a step of {n} x sizeof(*{var})",
                fun.name
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;

    const C: &str = "static NTSTATUS import_rsa_key( enum alg_id alg, const UCHAR *input, ULONG input_len )\n{\n    const BCRYPT_RSAKEY_BLOB *blob = (const BCRYPT_RSAKEY_BLOB *)input;\n    const UCHAR *exp = (const UCHAR *)(blob + 1);\n    return exp[0];\n}\n";

    fn run(c: &str, rust: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new("dll/win32/bcrypt/bcrypt_main.c".into(), c.into()),
                SourceFile::new(
                    "sdk/lib/rust/bcrypt-rust/src/bcrypt/bcrypt_main.rs".into(),
                    rust.into(),
                ),
            ],
        );
        StructStepVsC.run(&corpus).unwrap()
    }

    fn body(step: &str) -> String {
        format!("unsafe extern \"C\" fn import_rsa_key(alg: alg_id, input: *const UCHAR, input_len: ULONG) -> NTSTATUS {{\n    let blob: *const BCRYPT_RSAKEY_BLOB = input as *const BCRYPT_RSAKEY_BLOB;\n    let exp: *const UCHAR = {step};\n    *exp as NTSTATUS\n}}\n")
    }

    #[test]
    fn the_shipped_byte_step_is_flagged() {
        let got = run(C, &body("(blob as *const UCHAR).add(1)"));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("bcrypt_main.rs:3: struct-step-vs-c import_rsa_key"),
            "{got:?}"
        );
    }

    #[test]
    fn the_faithful_step_and_a_c_byte_step_pass() {
        assert!(run(C, &body("blob.add(1) as *const UCHAR")).is_empty());
        let bytes = C.replace("(const UCHAR *)(blob + 1)", "(const UCHAR *)blob + 1");
        assert!(run(&bytes, &body("(blob as *const UCHAR).add(1)")).is_empty());
    }

    #[test]
    fn a_byte_pointer_var_passes_and_nolint_suppresses() {
        let c = C.replace(
            "const BCRYPT_RSAKEY_BLOB *blob = (const BCRYPT_RSAKEY_BLOB *)input;",
            "const UCHAR *blob = input;",
        );
        assert!(run(&c, &body("(blob as *const UCHAR).add(1)")).is_empty());
        let quiet = body("(blob as *const UCHAR).add(1)")
            .replace("add(1);", "add(1); // nolint: struct-step-vs-c (test)");
        assert!(run(C, &quiet).is_empty());
    }
}
