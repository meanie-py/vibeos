// Keep the allocator in the executable: embedding the library must not select
// an allocator for its host. Linux also enables mimalloc's C malloc override so
// transient tree-sitter allocations do not accumulate in separate libc arenas.
#[cfg(feature = "mimalloc")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

use std::io::{self, Write};
use std::path::PathBuf;
use vibeos_lint::{rules, Corpus, Rule, SourceNeeds};

fn run() -> Result<(), String> {
    let mut root = PathBuf::from(".");
    let mut inputs = Vec::<PathBuf>::new();
    let mut names = None;
    let mut all = false;
    let mut list = false;
    let mut binary_names: Option<String> = None;
    let mut binary_explain = None;
    let mut build_dir = None;
    let mut arch = None;
    let mut target = None;
    let mut packages = Vec::new();
    let mut include_declarations = false;
    let mut update_baseline = false;
    let mut crates = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--crates" => {
                crates = args
                    .next()
                    .ok_or("--crates requires names")?
                    .split(',')
                    .map(String::from)
                    .collect()
            }
            "--target" => target = Some(args.next().ok_or("--target requires a triple")?),
            "--package" => packages.push(args.next().ok_or("--package requires a name")?),
            "--include-declarations" => include_declarations = true,
            "--update-baseline" => update_baseline = true,
            "--explain" => {
                binary_explain = Some(args.next().ok_or("--explain requires substring")?)
            }
            "--binary-rules" => {
                binary_names = Some(args.next().ok_or("--binary-rules requires names")?)
            }
            "--build-dir" => {
                build_dir = Some(PathBuf::from(
                    args.next().ok_or("--build-dir requires path")?,
                ))
            }
            "--arch" => arch = Some(args.next().ok_or("--arch requires architecture")?),
            // The source key the bootstrap built this from (VIBEOS_SOURCE_KEY then), so it can
            // refuse a binary that came from other sources.
            "--source-key" => {
                println!("{}", option_env!("VIBEOS_SOURCE_KEY").unwrap_or("none"));
                return Ok(());
            }
            "--list-binary-rules" => {
                for name in vibeos_lint::binary::RULES {
                    println!("{name}");
                }
                return Ok(());
            }
            "--python" => std::env::set_var(
                "VIBEOS_LINT_PYTHON",
                args.next().ok_or("--python requires an executable")?,
            ),
            "--ruff" => std::env::set_var(
                "VIBEOS_LINT_RUFF",
                args.next().ok_or("--ruff requires an executable")?,
            ),
            "--shellcheck" => std::env::set_var(
                "VIBEOS_LINT_SHELLCHECK",
                args.next().ok_or("--shellcheck requires an executable")?,
            ),
            "--root" => root = args.next().ok_or("--root requires a path")?.into(),
            "--path" => inputs.push(args.next().ok_or("--path requires a path")?.into()),
            "--rules" => names = Some(args.next().ok_or("--rules requires names")?),
            "--all-ported" => all = true,
            "--list-rules" => list = true,
            "--list-one-file-rules" => {
                println!("{}", vibeos_lint::rules::one_file_rules().join("\n"));
                return Ok(());
            }
            // Stage verdicts vs baselines: JSON request on stdin, JSON result on stdout.
            // The root is used verbatim, as the caller spelled it, to relativize output.
            "--verdicts" => {
                let mut request = String::new();
                std::io::Read::read_to_string(&mut io::stdin(), &mut request)
                    .map_err(|e| e.to_string())?;
                let request: serde_json::Value =
                    serde_json::from_str(&request).map_err(|e| e.to_string())?;
                let result = vibeos_lint::verdict::dispatch(&root, &request)?;
                println!("{result}");
                return Ok(());
            }
            // Whose every store reference is, against the lint's own files; JSON on stdout.
            "--store-owners" => {
                let root = std::fs::canonicalize(&root).map_err(|e| e.to_string())?;
                set_width()?;
                println!("{}", vibeos_lint::binary::prove_store_owners(&root)?);
                return Ok(());
            }
            // The integrator's content check over a git range; JSON on stdout.
            "--diff-check" => {
                let range = args.next().ok_or("--diff-check requires a git range")?;
                let tree = match args.next().as_deref() {
                    Some("--patch-tree") => Some(args.next().ok_or("--patch-tree requires a tree")?),
                    Some(other) => return Err(format!("--diff-check: unexpected {other}")),
                    None => None,
                };
                println!("{}", vibeos_lint::diff_check::check(&root, &range, tree.as_deref())?);
                return Ok(());
            }
            "--fix-cc-mismatch" => {
                // tools/fix_cc_mismatch.py --fix, ported. Rewrites sdk/lib/rust in place.
                let (moved, refused) =
                    vibeos_lint::rules::cc_mismatch::fix_tree(&std::fs::canonicalize(&root).map_err(|e| e.to_string())?)?;
                for line in &moved {
                    println!("{line}");
                }
                for line in &refused {
                    println!("REFUSED {line}");
                }
                eprintln!(
                    "\nmoved {} declaration(s); refused {} in generated islands (their DEFINITION \
                     is the suspect side — judge against the C header)",
                    moved.len(),
                    refused.len()
                );
                return Ok(());
            }
            "--fix-silent-unimplemented" => {
                // The integrator's fix_silent_unimpl.py, as a mechanism: rewrite stale silent
                // UNIMPLEMENTED/_ONCE preludes to profile_derive's form. FILEs, or all of sdk/lib/rust.
                let files: Vec<std::path::PathBuf> = args.by_ref().map(Into::into).collect();
                let root = std::fs::canonicalize(&root).map_err(|e| e.to_string())?;
                let (fixed, refused) =
                    vibeos_lint::rules::silent_unimplemented::fix_files(&root, &files)?;
                for line in &fixed {
                    println!("{line}");
                }
                for line in &refused {
                    println!("REFUSED {line}");
                }
                eprintln!("fixed {} file(s); refused {}", fixed.len(), refused.len());
                return if refused.is_empty() { Ok(()) } else { Err("some files were refused".into()) };
            }
            "--update-unsafe-counts" => {
                // Rewrite scan_unsafe_surface's per-crate counts from the tree (tightens
                // the ratchet after a burn-down; records a new crate's first entry).
                let root = std::fs::canonicalize(&root).map_err(|e| e.to_string())?;
                let now = vibeos_lint::rules::unsafe_surface::current_counts(&root)?;
                let path = root.join(vibeos_lint::rules::unsafe_surface::COUNTS);
                let old = std::fs::read_to_string(&path).unwrap_or_default();
                let was = vibeos_lint::rules::unsafe_surface::parse_counts(&old);
                for (k, v) in &now {
                    let w = was.get(k).copied().unwrap_or(0);
                    if *v != w {
                        println!("{k}: {w} -> {v}");
                    }
                }
                std::fs::write(&path, vibeos_lint::rules::unsafe_surface::render_counts(&now))
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                eprintln!("wrote {}", path.display());
                return Ok(());
            }
            "--fix-const-assert" => {
                // Lift inline `const { assert!(..) };` guards that name no generic to
                // `const _: () = ..;` items, which `cargo check` evaluates. FILEs, or all of
                // sdk/lib/rust.
                let files: Vec<std::path::PathBuf> = args.by_ref().map(Into::into).collect();
                let root = std::fs::canonicalize(&root).map_err(|e| e.to_string())?;
                let (fixed, left) =
                    vibeos_lint::rules::unchecked_const_assert::fix_files(&root, &files)?;
                for line in &fixed {
                    println!("{line}");
                }
                eprintln!(
                    "fixed {} file(s); {left} site(s) left that need a hand (generic, macro, value)",
                    fixed.len()
                );
                return Ok(());
            }
            "--help" | "-h" => {
                println!("vibeos-lint [--root REPO] [--path SOURCE] (--rules a,b | --all-ported | --list-rules)");
                println!("vibeos-lint --root REPO --diff-check RANGE [--patch-tree TREE]   (the integrator's content check, JSON)");
                println!("vibeos-lint --root REPO --binary-rules a,b --arch ARCH [--build-dir PATH] [--path INPUT]");
                println!("vibeos-lint --list-binary-rules");
                println!("vibeos-lint --root REPO --store-owners   (reads every store reference and checks the lint's list of owners, JSON)");
                println!("vibeos-lint --root REPO --fix-cc-mismatch   (move mismatching decls to their definition's convention)");
                println!("vibeos-lint --root REPO --fix-silent-unimplemented [FILE]...   (silent UNIMPLEMENTED preludes -> generator form)");
                println!("vibeos-lint --root REPO --fix-const-assert [FILE]...   (inline const asserts -> checked `const _` items)");
                println!("vibeos-lint --root REPO --update-unsafe-counts   (rewrite scan_unsafe_surface's per-crate counts)");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    let source_selected = names.is_some();
    if let Some(names) = binary_names {
        if all || list || source_selected || names.is_empty() {
            return Err("binary rules require a separate invocation".into());
        }
        let root = std::fs::canonicalize(root).map_err(|e| e.to_string())?;
        let arch = arch.ok_or("--binary-rules requires --arch")?;
        if !["i386", "amd64", "arm64"].contains(&arch.as_str())
            && !(arch == "all" && names == "committed_drift")
        {
            return Err(format!("unsupported architecture: {arch}"));
        }
        let build_dir = build_dir.unwrap_or_else(|| root.join(format!("build-{arch}")));
        let mut ctx = vibeos_lint::binary::BinaryContext::new(root, build_dir, arch);
        ctx.inputs = inputs
            .into_iter()
            .map(|p| if p.is_absolute() { p } else { ctx.root.join(p) })
            .collect();
        if let Some(target) = target {
            ctx.target = target;
        }
        ctx.packages = packages;
        ctx.include_declarations = include_declarations;
        ctx.update_baseline = update_baseline;
        ctx.crates = crates;
        let names = names.split(',').map(String::from).collect::<Vec<_>>();
        // Binary rules fan out on rayon's GLOBAL pool (ud2, sign_compare) and each worker
        // runs llvm-objdump: size it to the grant, or it is the whole host's width
        // (2026-12-08: gate lint runs at 200-290% CPU each, load 110 with 4/18 slots used).
        set_width()?;
        vibeos_lint::width::pool(usize::MAX)
            .build_global()
            .map_err(|e| format!("binary rules: worker pool: {e}"))?;
        if let Some(substring) = binary_explain {
            if names != ["scan_flex_array_panic"] {
                return Err("--explain requires only scan_flex_array_panic".into());
            }
            let output = vibeos_lint::binary::explain(&ctx, &substring)?;
            print!("{}", output.stdout);
            eprint!("{}", output.stderr);
            if output.returncode != 0 {
                return Err(format!("explain scanner exited {}", output.returncode));
            }
        } else {
            println!("{}", vibeos_lint::binary::run(&ctx, &names)?);
        }
        return Ok(());
    }
    if arch.is_some()
        || build_dir.is_some()
        || target.is_some()
        || !packages.is_empty()
        || include_declarations
        || update_baseline
        || binary_explain.is_some()
        || !crates.is_empty()
    {
        return Err("artifact options require --binary-rules".into());
    }
    let registry = rules::registry();
    if list {
        for rule in &registry {
            println!("{}", rule.name());
        }
        return Ok(());
    }
    if all == names.is_some() {
        return Err("select --rules or --all-ported".into());
    }
    let requested: Vec<_> = names
        .as_deref()
        .map(|s| s.split(',').collect())
        .unwrap_or_default();
    for name in &requested {
        if !registry.iter().any(|rule| rule.name() == *name) {
            return Err(format!("unknown rule: {name}"));
        }
    }
    let selected: Vec<&dyn Rule> = registry
        .iter()
        .filter(|r| all || requested.contains(&r.name()))
        .map(|r| r.as_ref())
        .collect();
    if selected.is_empty() {
        return Err("no rules selected".into());
    }
    let ast_cache_nodes = match std::env::var("VIBEOS_LINT_AST_CACHE_NODES") {
        Ok(value) => Some(
            value
                .parse::<usize>()
                .map_err(|_| "VIBEOS_LINT_AST_CACHE_NODES must be a nonnegative integer")?,
        ),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => return Err(format!("VIBEOS_LINT_AST_CACHE_NODES: {error}")),
    };
    set_width()?;
    let pool = vibeos_lint::width::pool(usize::MAX).build().map_err(|e| e.to_string())?;
    let results = pool.install(|| {
        let needs = SourceNeeds {
            workspace_rust: selected.iter().any(|r| {
                r.needs_workspace_rust() && !r.needs_sdk_rust() && !r.needs_cdecl_sources()
            }),
            module_c: selected.iter().any(|r| r.needs_c_sources()),
            tracked_c: selected.iter().any(|r| r.needs_c_twins()),
            cargo_manifests: selected.iter().any(|r| r.needs_module_tree()),
            sdk_rust: selected.iter().any(|r| r.needs_sdk_rust()),
            cdecl_sources: selected.iter().any(|r| r.needs_cdecl_sources()),
        };
        let extras: Vec<PathBuf> = selected
            .iter()
            .flat_map(|r| r.extra_files().iter().map(PathBuf::from))
            .collect();
        let mut source_sets: Vec<_> = selected
            .iter()
            .flat_map(|rule| rule.source_sets().iter().copied())
            .collect();
        if selected.iter().any(|r| r.needs_module_inputs()) {
            source_sets.extend_from_slice(vibeos_lint::module_inputs::SOURCE_SETS);
        }
        let started = std::time::Instant::now();
        let mut corpus =
            Corpus::load_scopes_with_sets(&root, &inputs, needs, &extras, &source_sets)?;
        if let Some(nodes) = ast_cache_nodes {
            corpus = corpus.with_ast_cache_nodes(nodes);
        }
        if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
            eprintln!(
                "TIMING\tsource_snapshot\t{:.3}\t{} files\t{} bytes{}",
                started.elapsed().as_secs_f64(),
                corpus.files.len(),
                corpus.files.iter().map(|f| f.bytes().len()).sum::<usize>(),
                vibeos_lint::memory_note()
            );
        }
        let started = std::time::Instant::now();
        let results = vibeos_lint::execute(&corpus, &selected);
        if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
            eprintln!(
                "TIMING\tsource_rules\t{:.3}",
                started.elapsed().as_secs_f64()
            );
        }
        if std::env::var_os("VIBEOS_LINT_CACHE_STATS").is_some() {
            let started = std::time::Instant::now();
            eprintln!("CACHE_STATS\t{}", corpus.cache_stats());
            if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
                eprintln!(
                    "TIMING\tsource_cache_stats\t{:.3}",
                    started.elapsed().as_secs_f64()
                );
            }
        }
        // This is a one-shot CLI snapshot with no destructor side effects.
        // Cached trees/views can occupy gigabytes: walking their allocations
        // merely to free them faults swapped pages back in before process exit.
        // Let the OS reclaim them, including on a failed check. Library callers
        // still own and drop their Corpus normally.
        std::mem::forget(corpus);
        results
    })?;
    // Buffer all results until every plugin succeeds; never publish partial coverage.
    let stdout = io::stdout();
    let mut stdout = stdout.lock();
    for (name, lines) in results {
        for line in lines {
            writeln!(stdout, "{name}\t{line}").map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("FATAL: {error}");
        std::process::exit(2);
    }
}

/// How many workers this run may use: VIBEOS_LINT_JOBS, else the width the host broker
/// granted (`host-jobs --cpus N` sets VIBEOS_HOST_JOB_CPUS), else min(CPUs, 8). Each worker
/// may hold a large generated-source AST, and a binary rule's worker runs llvm-objdump, so
/// spawning past the grant is load the broker admitted nobody for. A narrowed run that may
/// grow is given its ticket (VIBEOS_HOST_JOB_TICKET) and widens as that says.
fn set_width() -> Result<(), String> {
    let jobs = std::env::var("VIBEOS_LINT_JOBS")
        .ok()
        .map(|raw| {
            raw.parse::<usize>()
                .ok()
                .filter(|&n| n > 0)
                .ok_or("VIBEOS_LINT_JOBS must be positive")
        })
        .transpose()?;
    let count = |name| {
        std::env::var(name).ok().and_then(|n| n.parse::<usize>().ok()).filter(|&n| n > 0)
    };
    let granted = count("VIBEOS_HOST_JOB_CPUS");
    if let (None, Some(granted), Some(ticket)) =
        (jobs, granted, std::env::var_os("VIBEOS_HOST_JOB_TICKET"))
    {
        let most = count("VIBEOS_HOST_JOB_CPUS_REQUESTED").unwrap_or(granted);
        vibeos_lint::width::start(granted, most, Some(ticket.into()));
        return Ok(());
    }
    let jobs = match jobs.or(granted) {
        Some(jobs) => jobs,
        None => std::thread::available_parallelism()
            .map_err(|e| format!("available CPU parallelism: {e}"))?
            .get()
            .min(8),
    };
    vibeos_lint::width::start(jobs, jobs, None);
    Ok(())
}
