use serde_json::{json, Value};
use std::{
    io::{BufRead, Write},
    path::{Path, PathBuf},
};
use vibeos_test::{
    callback::{Callback, Host},
    router::Router,
    vm::VmManager,
    Error, Result,
};

fn dispatch(host: &mut Router<'_>, request: &Value) -> Result<Value> {
    let op = request["op"].as_str().ok_or("missing test operation")?;
    match op {
        "test_version" => Ok(json!({"version":1,"native":true})),
        _ => host.call(
            op,
            request.get("kwargs").cloned().unwrap_or_else(|| json!({})),
        ),
    }
}
fn run() -> Result<u8> {
    let mut args = std::env::args().skip(1);
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut lines = false;
    let mut owner = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => {
                root = PathBuf::from(args.next().ok_or("--root requires a directory")?);
                // Not the compile-time CARGO_MANIFEST_DIR: tools/test-infra may hand this
                // worktree a binary another worktree built (its shared bin store).
                vibeos_build::artifact_executor::set_implementation_repo(&root);
            }
            "--client-pid" => {
                owner = Some(
                    args.next()
                        .ok_or("--client-pid requires a PID")?
                        .parse::<u32>()
                        .map_err(|_| Error::new("invalid client PID"))?,
                )
            }
            "--api-jsonl" | "--resource-jsonl" => lines = true,
            "--api-json" => {}
            "cli" => {
                return Ok(vibeos_test::cli_front::run(
                    &root,
                    &args.collect::<Vec<_>>(),
                ));
            }
            // A cargo cell's cargo step (gcc.cmake), through tools/test-infra.
            "cell-cache" => {
                let rc = vibeos_test::cell_cache::execute(&root, &args.collect::<Vec<_>>())?;
                return Ok(rc.clamp(0, 255) as u8);
            }
            // What a gate or a landing leaves behind (store_gc.rs `after_gate`).
            "store-gc" => {
                let store = PathBuf::from(args.next().ok_or("store-gc requires the store")?);
                if let Err(e) = vibeos_test::store_gc::after_build(&store) {
                    println!("[store-gc] failed: {}", e.message);
                    return Ok(1);
                }
                return Ok(0);
            }
            // What a build's end starts (run_images.rs).
            "run-images" => return Ok(vibeos_test::run_images::round(&root, &std::env::vars().collect())?),
            "fmt-parse" => {
                return Ok(vibeos_test::cli_fmt::parse_worker(
                    &root,
                    &args.collect::<Vec<_>>(),
                )?);
            }
            // What a check reads, for its receipt.
            "read-trace" => {
                let rc = vibeos_test::read_trace::execute(&args.collect::<Vec<_>>())?;
                return Ok(rc.clamp(0, 255) as u8);
            }
            "batch" => {
                return Ok(vibeos_test::batch::main(&root, &args.collect::<Vec<_>>())?);
            }
            "cli-command-worker" => {
                return Ok(vibeos_build::cli_artifacts::worker(
                    &args.collect::<Vec<_>>(),
                )?);
            }
            // vibeos-build's cargo orchestrator re-executes `current_exe()` with this verb (the
            // host-jobs bootstrap rustc, cargo_orchestrate::cargo_worker_command). When the
            // orchestrator runs inside THIS binary, current_exe() is vibeos-test, so without
            // the arm every cold-cache worktree's first build died "unknown test option
            // cargo-orchestrate-worker" before configuring anything.
            "cargo-orchestrate-worker" => {
                return Ok(vibeos_build::cargo_orchestrate::worker_cli(
                    &args.collect::<Vec<_>>(),
                )?);
            }
            "owned-command-fd" => {
                return Ok(vibeos_build::process_guard::runner(
                    &args.collect::<Vec<_>>(),
                )?);
            }
            "vm-guardian" => {
                return vibeos_test::vm::guardian_worker(Path::new(
                    &args.next().ok_or("VM guardian requires descriptor")?,
                ))
            }
            "--diagnostic-worker" => {
                return vibeos_test::diagnostics::worker(
                    &args
                        .next()
                        .ok_or("--diagnostic-worker requires operation")?,
                )
            }
            // The source key tools/test-infra built this from, so it can refuse a binary that
            // came from other sources.
            "--source-key" => {
                println!("{}", option_env!("VIBEOS_SOURCE_KEY").unwrap_or("none"));
                return Ok(0);
            }
            "--help" | "-h" => {
                println!("Usage: tools/test-infra [--root DIR] [--client-pid PID] --api-json|--api-jsonl|--resource-jsonl\n       tools/test-infra [--root DIR] cli VIBEOS-CLI-ARGS...  (the native vibeos-cli commands)");
                return Ok(0);
            }
            _ => return Err(Error::new(format!("unknown test option {arg}"))),
        }
    }
    let owner = owner.unwrap_or(unsafe { libc::getppid() } as u32);
    vibeos_build::artifact_lifetime::watch_owner(owner)?;
    let input = std::io::stdin();
    let mut input = input.lock();
    let output = std::io::stdout();
    let mut output = output.lock();
    let mut vms = VmManager::default();
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        let result = match serde_json::from_str::<Value>(&line) {
            Ok(request) => dispatch(
                &mut Router {
                    root: &root,
                    vms: &mut vms,
                    owner,
                    callbacks: &mut Callback {
                        input: &mut input,
                        output: &mut output,
                    },
                },
                &request,
            ),
            Err(error) => Err(error.into()),
        };
        let response = match result {
            Ok(value) => json!({"ok":value}),
            Err(error) => json!({"error":{"message":error.message,"kind":error.kind}}),
        };
        serde_json::to_writer(&mut output, &response)?;
        output.write_all(b"\n")?;
        output.flush()?;
        if !lines {
            break;
        }
    }
    vms.shutdown_all()?;
    Ok(0)
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(code) => std::process::ExitCode::from(code),
        Err(error) => {
            eprintln!("test-infra: {error}");
            std::process::ExitCode::from(2)
        }
    }
}
