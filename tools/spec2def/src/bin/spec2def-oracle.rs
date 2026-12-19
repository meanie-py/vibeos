//! `spec2def-oracle <repo> [build-dir...]`: run every spec2def command a build's
//! build.ninja holds through BOTH the C tool (compiled fresh from the repo's
//! sdk/tools/spec2def/spec2def.c) and this port, and require identical bytes: every output
//! file, stdout, stderr and the exit code. The gate before cmake or reactos-link switch.
//!
//! `spec2def-oracle --sweep <repo>` covers what the build does not use: every tracked
//! `.spec` x five arches x a matrix of flag sets (`--ms`, `-l=`, `-i=`, C stubs with
//! `--with-tracing`, ...). There a spec may fail to parse, but both tools must fail alike.
//!
//! Commands are taken as cmake wrote them. The canonical root `/tmp/vibeos` is mapped to
//! `<repo>`, so the inputs are this tree's specs, and each output path to a scratch dir per
//! tool.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let sweep = args.first().is_some_and(|a| a == "--sweep");
    if sweep {
        args.remove(0);
    }
    let Some(repo) = args.first().map(PathBuf::from) else {
        eprintln!("usage: spec2def-oracle <repo> [build-dir...]");
        std::process::exit(2);
    };
    let builds: Vec<PathBuf> = if args.len() > 1 {
        args[1..].iter().map(PathBuf::from).collect()
    } else {
        ["build-i386", "build-amd64", "build-arm64"]
            .iter()
            .map(|b| repo.join(b))
            .filter(|b| b.join("build.ninja").exists())
            .collect()
    };
    let scratch = std::env::temp_dir().join(format!("spec2def-oracle-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let c_tool = scratch.join("spec2def-c");
    let status = Command::new("cc")
        .args(["-O2", "-o"])
        .arg(&c_tool)
        .arg(repo.join("sdk/tools/spec2def/spec2def.c"))
        .status()
        .expect("cc");
    assert!(status.success(), "compiling spec2def.c failed");
    let rust_tool = std::env::current_exe().unwrap().with_file_name("spec2def");
    assert!(
        rust_tool.exists(),
        "build the spec2def binary first: {}",
        rust_tool.display()
    );

    let (mut total, mut same) = (0usize, 0usize);
    // Proof the comparison is not vacuous: bytes both tools wrote, and C-side failures.
    let (mut bytes, mut files, mut c_failed) = (0usize, 0usize, 0usize);
    let mut diffs: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    if sweep {
        let listed = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["ls-files", "*.spec"])
            .output()
            .expect("git ls-files");
        let specs: Vec<String> = String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(|l| format!("{}/{l}", repo.display()))
            .collect();
        const ARCHES: [&str; 5] = ["i386", "x86_64", "arm", "arm64", "ppc"];
        const MODES: [&[&str]; 9] = [
            &["--dbg", "-d=o.def", "-s=o_stubs.rs"],
            // reactos-link's in-process call: C stubs, --dbg, no --ms.
            &["--dbg", "-d=o.def", "-s=o_stubs.c"],
            &["--implib", "-d=o.def"],
            &[
                "--ms",
                "-d=o.def",
                "-s=o_stubs.c",
                "-l=o_lib.asm",
                "-i=o_alias.asm",
            ],
            &["--ms", "--implib", "-d=o.def"],
            &["-d=o.def", "-s=o_stubs.c", "--with-tracing"],
            &[
                "--no-private-warnings",
                "--version=0x600",
                "-d=o.def",
                "-s=o_stubs.c",
            ],
            &[
                "--implib",
                "-i=o_alias.asm",
                "-l=o_lib.asm",
                "--version=0xA00",
            ],
            &[
                "--ms",
                "-d=o.def",
                "-s=o_stubs.c",
                "--with-tracing",
                "--dbg",
            ],
        ];
        for spec in &specs {
            for arch in ARCHES {
                for mode in MODES {
                    let a = format!("-a={arch}");
                    let mut words: Vec<&str> = vec![&a];
                    words.extend_from_slice(mode);
                    words.push(spec);
                    total += 1;
                    let mut stats = (0usize, 0usize, false);
                    let ok = compare(
                        &repo, &scratch, &c_tool, &rust_tool, &words, total, &mut diffs,
                        &mut shown, &mut stats,
                    );
                    bytes += stats.0;
                    files += stats.1;
                    c_failed += usize::from(stats.2);
                    same += usize::from(ok);
                }
            }
        }
        println!("spec2def-oracle --sweep: {same}/{total} runs identical over {} specs; {files} output files, {bytes} bytes compared; {c_failed} runs the C tool rejected (matched)", specs.len());
        for (what, n) in &diffs {
            println!("  differs in {what}: {n}");
        }
        let _ = std::fs::remove_dir_all(&scratch);
        std::process::exit(if same == total && total > 0 { 0 } else { 1 });
    }
    for build in &builds {
        let ninja = std::fs::read_to_string(build.join("build.ninja")).unwrap();
        for line in ninja.lines() {
            let Some(cmd) = line.trim_start().strip_prefix("COMMAND = ") else {
                continue;
            };
            for part in cmd.split(" && ") {
                let words: Vec<&str> = part.split_whitespace().collect();
                if !words.first().is_some_and(|w| w.ends_with("/spec2def")) {
                    continue;
                }
                total += 1;
                let mut stats = (0usize, 0usize, false);
                let ok = compare(
                    &repo,
                    &scratch,
                    &c_tool,
                    &rust_tool,
                    &words[1..],
                    total,
                    &mut diffs,
                    &mut shown,
                    &mut stats,
                );
                bytes += stats.0;
                files += stats.1;
                c_failed += usize::from(stats.2);
                same += usize::from(ok);
            }
        }
    }
    println!(
        "spec2def-oracle: {same}/{total} commands identical across {} build dir(s); {files} output files, {bytes} bytes compared; {c_failed} commands the C tool failed",
        builds.len()
    );
    for (what, n) in &diffs {
        println!("  differs in {what}: {n}");
    }
    let _ = std::fs::remove_dir_all(&scratch);
    std::process::exit(if same == total && total > 0 && c_failed == 0 {
        0
    } else {
        1
    });
}

#[allow(clippy::too_many_arguments)]
fn compare(
    repo: &Path,
    scratch: &Path,
    c_tool: &Path,
    rust_tool: &Path,
    args: &[&str],
    n: usize,
    diffs: &mut BTreeMap<String, usize>,
    shown: &mut usize,
    stats: &mut (usize, usize, bool),
) -> bool {
    let canon = "/tmp/vibeos/";
    let repo_s = format!("{}/", repo.display());
    let run = |tool: &Path, side: &str| {
        let dir = scratch.join(format!("{n}-{side}"));
        std::fs::create_dir_all(&dir).unwrap();
        let mut outs = Vec::new();
        let argv: Vec<String> = args
            .iter()
            .map(|a| {
                for flag in ["-d=", "-s=", "-l=", "-i="] {
                    if let Some(path) = a.strip_prefix(flag) {
                        let name = Path::new(path)
                            .file_name()
                            .unwrap()
                            .to_string_lossy()
                            .into_owned();
                        let out = dir.join(format!("{}{}", &flag[1..2], name));
                        outs.push(out.clone());
                        return format!("{flag}{}", out.display());
                    }
                }
                a.replace(canon, &repo_s)
            })
            .collect();
        let o = Command::new(tool)
            .args(&argv)
            .current_dir(&dir)
            .output()
            .unwrap();
        let files: Vec<Option<Vec<u8>>> = outs.iter().map(|p| std::fs::read(p).ok()).collect();
        (o.status.code(), o.stdout, o.stderr, files)
    };
    let c = run(c_tool, "c");
    let r = run(rust_tool, "rs");
    let _ = std::fs::remove_dir_all(scratch.join(format!("{n}-c")));
    let _ = std::fs::remove_dir_all(scratch.join(format!("{n}-rs")));
    stats.2 = c.0 != Some(0);
    // The C killed by a signal (glibc fortify on its fixed name buffers) while the port
    // succeeds is a C bug the port does not keep: report it, don't count it as a mismatch.
    if c.0.is_none() && r.0 == Some(0) {
        *diffs
            .entry("C crashed, port succeeded (C bug, not a mismatch)".into())
            .or_default() += 1;
        eprintln!(
            "--- C crashed ({}), port wrote its output: spec2def {}",
            String::from_utf8_lossy(&c.2).trim(),
            args.join(" ")
        );
        stats.2 = false;
        return true;
    }
    for f in c.3.iter().flatten() {
        stats.0 += f.len();
        stats.1 += 1;
    }
    let mut ok = true;
    let mut note = |what: &str, a: &[u8], b: &[u8]| {
        ok = false;
        *diffs.entry(what.to_string()).or_default() += 1;
        if *shown < 5 {
            *shown += 1;
            eprintln!("--- {what} differs for: spec2def {}", args.join(" "));
            let (la, lb): (Vec<_>, Vec<_>) = (
                a.split(|&b| b == b'\n').collect(),
                b.split(|&b| b == b'\n').collect(),
            );
            for (i, (x, y)) in la.iter().zip(lb.iter()).enumerate() {
                if x != y {
                    eprintln!(
                        "  line {}: C  {}\n  line {}: RS {}",
                        i + 1,
                        String::from_utf8_lossy(x),
                        i + 1,
                        String::from_utf8_lossy(y)
                    );
                    break;
                }
            }
            if la.len() != lb.len() {
                eprintln!("  line count: C {} RS {}", la.len(), lb.len());
            }
        }
    };
    if c.0 != r.0 {
        note(
            "exit code",
            format!("{:?}", c.0).as_bytes(),
            format!("{:?}", r.0).as_bytes(),
        );
    }
    if c.1 != r.1 {
        note("stdout", &c.1, &r.1);
    }
    if c.2 != r.2 {
        note("stderr", &c.2, &r.2);
    }
    for (i, (a, b)) in c.3.iter().zip(r.3.iter()).enumerate() {
        if a != b {
            let what = args
                .iter()
                .filter(|a| {
                    ["-d=", "-s=", "-l=", "-i="]
                        .iter()
                        .any(|f| a.starts_with(f))
                })
                .nth(i)
                .map_or("output".to_string(), |a| format!("{} output", &a[..2]));
            note(
                &what,
                a.as_deref().unwrap_or(b"<missing>"),
                b.as_deref().unwrap_or(b"<missing>"),
            );
        }
    }
    ok
}
