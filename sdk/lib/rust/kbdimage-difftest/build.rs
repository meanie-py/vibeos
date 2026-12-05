//! 1. The genuine loader: kbdlayout.c at the pinned upstream revision, from git, cut to the
//!    image builder and rebaser (KbdLoadImage needs a file handle), plus three `c_*` entry points.
//! 2. Layout DLL fixtures, linked from dll/keyboard/*.c with the pinned llvm-mingw toolchain:
//!    i386 for a 32-bit target, amd64 + arm64 for a 64-bit one.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const C_REV: &str = "539b424a612";
const C_PATH: &str = "win32ss/user/ntuser/kbdlayout.c";
/// US, an AltGr layout, a dead-key layout, the JPN multi-table shell, and kbdal (whose dead-key
/// table was missing until 2026-12-04, when the loader rejected it).
const LAYOUTS: &[&str] = &["kbdus", "kbdfr", "kbdgr", "kbdal", "kbdjpn"];

fn run(cmd: &mut Command) {
    let out = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    assert!(out.status.success(), "{cmd:?} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
}

fn loader_c(repo: &Path, out: &Path) -> PathBuf {
    let src = Command::new("git").arg("-C").arg(repo).arg("show").arg(format!("{C_REV}:{C_PATH}"))
        .output().expect("git");
    assert!(src.status.success(), "git show {C_REV}:{C_PATH}: {}", String::from_utf8_lossy(&src.stderr));
    let text = String::from_utf8(src.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let at = |s: &str| {
        let hits: Vec<usize> = lines.iter().enumerate().filter(|(_, l)| l.starts_with(s)).map(|(i, _)| i).collect();
        assert!(hits.len() == 1, "{C_REV}:{C_PATH}: `{s}` found {} times; the pinned cut points moved", hits.len());
        hits[0]
    };
    let (a, b) = (at("#define KBDIMG_TAG"), at("/* Loads the image of keyboard layout file."));
    let (c, d) = (at("KbdUnloadImage(") - 2, at("/* Loads keyboard layout DLL and gets address to KbdTables */"));
    let mut s = String::from("#include \"host_kbd.h\"\n#ifndef NULL\n#define NULL ((void*)0)\n#endif\n");
    s += &lines[a..b].join("\n");
    s.push('\n');
    s += &lines[c..d].join("\n");
    s += r#"
/* Harness entry points (not in kbdlayout.c). */
BOOL c_range(const KBDIMAGE_INFO *info, ULONG_PTR off, SIZE_T cb) { return KbdIsRangeInData(info, off, cb); }
PVOID c_build(PVOID raw, SIZE_T cb, PULONG pcb, KBDIMAGE_INFO *info) { return KbdBuildImage(raw, cb, pcb, info); }
BOOL c_rebase(PBYTE img, const KBDIMAGE_INFO *info, ULONG offTbl, ULONG offNls)
{
    return KbdRebaseTables(img, info, (PKBDTABLES)(img + offTbl), offNls ? (PKBDNLSTABLES)(img + offNls) : NULL);
}
"#;
    let p = out.join("kbdref.c");
    fs::write(&p, s).unwrap();
    p
}

fn fixtures(repo: &Path, out: &Path, ptr64: bool) {
    let tc = repo.join(".build-tools/llvm-mingw/bin");
    assert!(tc.join("clang").exists() && tc.join("lld-link").exists(),
        "kbdimage-difftest: {} has no clang/lld-link. The layout DLL fixtures are linked with the pinned \
         llvm-mingw toolchain; provision it (see docs/engineering/agent-reference.md) rather than skipping.",
        tc.display());
    let dir = out.join("fixtures");
    fs::create_dir_all(&dir).unwrap();
    let arches: &[(&str, &str)] = if ptr64 { &[("x86_64", "x64"), ("aarch64", "arm64")] } else { &[("i686", "x86")] };
    for l in LAYOUTS {
        let c = repo.join(format!("dll/keyboard/{l}/{l}.c"));
        println!("cargo:rerun-if-changed={}", c.display());
        for (triple, machine) in arches {
            let obj = out.join(format!("{l}-{triple}.o"));
            run(Command::new(tc.join("clang")).arg(format!("--target={triple}-w64-mingw32")).arg("-O1").arg("-c")
                .arg("-I").arg(repo.join("sdk/include")).arg("-o").arg(&obj).arg(&c));
            // One .data section, as the shipped layout DLLs have: the loader reads only .data,
            // so key-name strings in a separate .rdata would be (rightly) rejected everywhere.
            run(Command::new(tc.join("lld-link")).args(["/dll", "/noentry", "/nodefaultlib", "/brepro"])
                .arg(format!("/machine:{machine}")).args(["/merge:.rdata=.data", "/merge:.text=.data"])
                .arg(format!("/out:{}", dir.join(format!("{l}-{triple}.dll")).display()))
                .arg(&obj).arg("/export:KbdLayerDescriptor"));
        }
    }
    println!("cargo:rustc-env=KBDIMAGE_FIXTURES={}", dir.display());
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // sdk/lib/rust/kbdimage-difftest -> repo root is 4 up (kbdimage32-difftest shares this file
    // and sits beside it).
    let repo = manifest.ancestors().nth(4).unwrap().to_path_buf();
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ptr64 = env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap() == "64";
    let csrc = repo.join("sdk/lib/rust/kbdimage-difftest/csrc");
    println!("cargo:rerun-if-changed={}", csrc.join("host_kbd.h").display());
    println!("cargo:rerun-if-changed={}", repo.join("sdk/include/ndk/kbd.h").display());
    let kbdref = loader_c(&repo, &out);
    fs::copy(repo.join("sdk/include/ndk/kbd.h"), out.join("kbd.h")).unwrap();
    cc::Build::new()
        .file(&kbdref)
        .include(&csrc)
        .include(&out)
        .define(if ptr64 { "_M_AMD64" } else { "_M_IX86" }, None)
        .flag("-fno-builtin")
        .flag("-Wno-multichar")
        .flag("-Wno-unused-function")
        .warnings(false)
        // The cases live in tests/diff.rs, which does not link this package's lib, so the
        // reference archive goes to the test link itself.
        .cargo_metadata(false)
        .compile("kbdref");
    println!("cargo:rustc-link-arg-tests={}", out.join("libkbdref.a").display());
    fixtures(&repo, &out, ptr64);
}
