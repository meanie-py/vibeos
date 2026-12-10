//! The native test-operation router, shared by the `vibeos-test` server and the CLI door.
use crate::{callback::Host, vm::VmManager, Error, Result};
use serde_json::{json, Value};
use std::path::Path;

/// Every native test operation, by name: the table the `vibeos-test` server answers
/// Python with, and the one the native CLI door hosts in-process. Operations that only
/// Python can answer go to `callbacks`: the server's stdio [`crate::callback::Callback`],
/// or the door's own host, which serves them natively or refuses by name.
pub struct Router<'a> {
    pub root: &'a Path,
    pub vms: &'a mut VmManager,
    /// The PID a VM's reaper watches when `vm_create` names none.
    pub owner: u32,
    pub callbacks: &'a mut dyn Host,
}
impl Host for Router<'_> {
    fn call(&mut self, operation: &str, mut arguments: Value) -> Result<Value> {
        if operation == "vm_create" {
            let map = arguments
                .as_object_mut()
                .ok_or("VM arguments must be an object")?;
            let config = if map.get("config").is_some_and(Value::is_object) {
                map.get_mut("config").unwrap().as_object_mut().unwrap()
            } else {
                map
            };
            config.entry("owner_pid").or_insert(json!(self.owner));
        }
        let request = json!({"op":operation,"kwargs":arguments});
        match operation {
            "bench_medium_state" | "bench_drop_state" => self.callbacks
            .call(operation, request["kwargs"].clone()),
            op if op.starts_with("bench_service_") => {
                crate::bench_services_control::dispatch(self.root, &request, self)
            }
            op if op.starts_with("bench_stage_") => {
                crate::bench_stage::dispatch(self.root, &request)
            }
            op if op.starts_with("bench_") => {
                crate::bench::dispatch(self.root, &request, self)
            }
            "tooling_runtime"
            | "tooling_provision_lint"
            | "rr_execute"
            | "diagnostic_hmp"
            | "diagnostic_begin_sample"
            | "diagnostic_end_sample"
            | "rr_cli_alive" => self.callbacks
            .call(operation, request["kwargs"].clone()),
            "build_arguments"
            | "build_entry_fact"
            | "build_resources_open"
            | "build_source_acquire"
            | "build_reservation_open"
            | "build_reservation_close"
            | "build_resources_close"
            | "build_locked"
            | "build_supervised"
            | "build_supervisor_open"
            | "build_supervisor_close"
            | "build_supervisor_record" => self.callbacks
            .call(operation, request["kwargs"].clone()),
            op if op.starts_with("cli_build_entry_") => {
                struct Adapter<'a>(&'a mut dyn Host);
                impl vibeos_build::cli_build::Host for Adapter<'_> {
                    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
                        self.0.call(op, a)
                    }
                }
                vibeos_build::cli_build_entry::dispatch(self.root, &request, &mut Adapter(self))
            }
            "build_fact"
            | "build_external"
            | "build_helper"
            | "gate_task_submit"
            | "gate_task_poll"
            | "gate_preflight"
            | "gate_tree_state"
            | "gate_kmtest"
            | "gate_ladder"
            | "gate_tooling_waits"
            | "gate_stamp"
            | "gate_command"
            | "gate_triage"
            | "gate_starved"
            | "gate_scanner_error"
            | "gate_source_inventory"
            | "gate_binary_cohab" => self.callbacks
            .call(operation, request["kwargs"].clone()),
            op if op.starts_with("gate_child_") => {
                crate::gate_child::dispatch(self.root, &request, self)
            }
            op if op.starts_with("gate_stamp_") => {
                crate::gate_stamp::dispatch(self.root, &request)
            }
            op if op.starts_with("gate_") => {
                crate::gate_run::dispatch(self.root, &request, self)
            }
            op if op.starts_with("cli_canon_") => {
                Ok(vibeos_build::cli_canon::dispatch(self.root, &request)?)
            }
            op if op.starts_with("cli_build_helper_") => {
                struct Adapter<'a>(&'a mut dyn Host);
                impl vibeos_build::cli_build::Host for Adapter<'_> {
                    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
                        self.0.call(op, a)
                    }
                }
                vibeos_build::cli_build_helpers::dispatch(self.root, &request, &mut Adapter(self))
            }
            op if op.starts_with("cli_build_check_") => Ok(
                vibeos_build::cli_build_checks::dispatch(self.root, &request)?,
            ),
            op if op.starts_with("cli_build_") => {
                struct Adapter<'a>(&'a mut dyn Host);
                impl vibeos_build::cli_build::Host for Adapter<'_> {
                    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
                        self.0.call(op, a)
                    }
                }
                vibeos_build::cli_build::dispatch(self.root, &request, &mut Adapter(self))
            }
            op if op.starts_with("tooling_receipts_") => Ok(
                vibeos_build::tooling_receipts::dispatch(self.root, &request)?,
            ),
            op if op.starts_with("cli_report_") => crate::cli_report::dispatch(&request),
            op if op.starts_with("tooling_") => {
                crate::tooling::dispatch(self.root, &request, self)
            }
            op if op.starts_with("cli_arguments_") => {
                Ok(vibeos_build::cli_arguments::dispatch(&request)?)
            }
            op if op.starts_with("cli_artifacts_") => {
                Ok(vibeos_build::cli_artifacts::dispatch(self.root, &request)?)
            }
            op if op.starts_with("record_replay_") => {
                crate::record_replay::dispatch(&request)
            }
            op if op.starts_with("pcsample_") => {
                crate::pc_sample::dispatch(self.root, &request, self)
            }
            op if op.starts_with("rrsample_") => crate::replay_sample::dispatch(&request),
            op if op.starts_with("diagnostics_") => crate::diagnostics::dispatch(&request),
            op if op.starts_with("difftest_") => crate::difftest::dispatch(&request),
            op if op.starts_with("stress_") => crate::stress::dispatch(&request),
            op if op.starts_with("hostlock_") => crate::hostlock::dispatch(&request),
            op if op.starts_with("debugcmd_") => crate::debugcmd::dispatch(&request),
            "inventory_measure" => crate::cli_inventory::dispatch(&request),
            op if op.starts_with("winref_") => crate::winref::dispatch(&request),
            op if op.starts_with("rr_cli_") => crate::rr_cli::dispatch(&request, self),
            "payload_download"
            | "payload_print"
            | "payload_sleep"
            | "payload_qmp"
            | "payload_screendump"
            | "payload_cpu_state"
            | "payload_save_hang"
            | "payload_read"
            | "payload_clock"
            | "payload_on_output"
            | "payload_on_silence"
            | "command"
            | "log"
            | "stage"
            | "set_run"
            | "get_run"
            | "finalize"
            | "print"
            | "env"
            | "payload_stamp"
            | "host_quiet"
            | "debug_owner"
            | "ledger_append"
            | "create_run_dir"
            | "conformance_signatures"
            | "ladder_clock"
            | "ladder_read_serial"
            | "launch_make"
            | "launch_start"
            | "launch_stop"
            | "launch_log" => self.callbacks
            .call(operation, request["kwargs"].clone()),
            "vm_reap_orphan_qemus" | "vm_process_cpu_pct" | "vm_per_arch_cap" => {
                crate::lifecycle::dispatch(self.root, &request)
            }
            // Add BEFORE the existing broad vm_/serial_/qmp_ arm in Router::call.
            // Callback borrows only the runtime's IO, while serial_with_probe borrows Manager.
            op if op.starts_with("serial_") && request["kwargs"]["alive_probe"] == true => {
                let callback = &mut *self.callbacks;
                let mut probe = || -> Result<bool> {
                    callback
                        .call("serial_alive", json!({}))?
                        .as_bool()
                        .ok_or_else(|| Error::new("serial_alive callback must return a boolean"))
                };
                self.vms.serial_with_probe(&request, &mut probe)
            }
            op if op.starts_with("portlease_")
                || op.starts_with("vm_")
                || op.starts_with("serial_")
                || op.starts_with("qmp_") =>
            {
                self.vms.handle(self.root, &request)
            }
            op if op.starts_with("verdict_debugcon_") => {
                crate::debugcon::dispatch(self.root, &request)
            }
            op if op.starts_with("verdict_") => crate::verdict::dispatch(self.root, &request),
            op if op.starts_with("payload_") => {
                crate::payload::dispatch(self.root, &request, self)
            }
            op if op.starts_with("backend_") => crate::backend::dispatch(self.root, &request),
            op if op.starts_with("conformance_parse_") => {
                crate::conformance::dispatch(self.root, &request)
            }
            op if op.starts_with("characterize_") => {
                crate::characterize::dispatch(self.root, &request, self)
            }
            op if op.starts_with("wine_failures_") => {
                crate::wine_failures::dispatch(self.root, &request)
            }
            op if op.starts_with("provenance_") => {
                vibeos_build::provenance::dispatch(self.root, &request)
            }
            "test_launch_retry" => crate::lifecycle::launch_retry(self, &request["kwargs"]),
            "smoke_fixture" | "smoke_settle_script" | "smoke_launch_script" => {
                crate::smoke_fixtures::dispatch(self.root, &request)
            }
            "smoke_one_boot" | "smoke_watch_script" => {
                crate::smoke::dispatch(self.root, &request, self)
            }
            op if op.starts_with("smoke_check_") => {
                crate::smoke_checks::dispatch(self.root, &request)
            }
            op if op.starts_with("smoke_") => {
                crate::smoke_run::dispatch(self.root, &request, self)
            }
            op if op.starts_with("checkpoint_") => {
                crate::checkpoint::dispatch(self.root, &request)
            }
            "ladder_watch" => crate::ladder_watch::dispatch(self.root, &request, self),
            op if op.starts_with("ladder_") => crate::ladder::dispatch(self.root, &request),
            op if op.starts_with("farm_") => crate::farm::dispatch(self.root, &request, self),
            op if op.starts_with("conformance_") => {
                crate::conformance_run::dispatch(self.root, &request, self)
            }

            _ => Err(Error::new(format!("unknown test operation {operation}"))),
        }
    }
}
