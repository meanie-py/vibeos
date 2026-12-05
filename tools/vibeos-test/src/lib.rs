//! Shared native test mechanisms behind the existing vibeos-cli front door.
pub use vibeos_build::{Error, Result};
pub mod admission;
#[cfg(test)]
mod admission_controls;
pub mod backend;
pub mod batch;
pub mod callback;
pub mod characterize;
pub mod checkpoint;
pub mod config;
pub mod conformance;
pub mod conformance_run;
pub mod debugcmd;
pub mod debugcon;
pub mod farm;
pub mod fex_cache;
pub mod ladder;
pub mod ladder_watch;
pub mod launch_policy;
pub mod lifecycle;
pub mod media;
pub mod payload;
pub mod portlease;
pub mod protocol;
pub mod publication;
pub mod screenshot;
pub mod smoke;
pub mod smoke_checks;
pub mod smoke_evidence;
pub mod smoke_fixtures;
pub mod smoke_like;
pub mod smoke_run;
pub mod stress;
pub mod verdict;
pub mod vm;
pub mod wine_failures;
pub mod winref;

pub mod bench;
pub mod bench_boot;
pub mod bench_helpers;
pub mod bench_lease_commands;
pub mod bench_readonly;
pub mod bench_stage;

pub mod bench_services_control;

pub mod diagnostics;
pub mod difftest;
pub mod pc_sample;
pub mod record_replay;
pub mod replay_sample;
pub mod router;
pub mod rr_cli;
pub mod rr_commands;

pub mod cli_build_door;
pub mod cli_check;
pub mod cli_difftest;
pub mod cli_checkpoint;
pub mod cli_misc;
pub mod cli_prune;
pub mod cli_winref;
pub mod cli_stress;
pub mod cli_controller;
pub mod cli_front;
pub mod cli_gdb;
pub mod cli_gate;
pub mod cli_report;
pub mod cli_run;
pub mod cli_tooling;
pub mod flake_report;
pub mod tooling;

pub mod gate_child;
pub mod gate_run;
pub mod gate_stamp;
pub mod hostlock;
