//! The build-infra server's operation router (`tools/build-infra --api-json[l]`), in the
//! library so an in-process front door can make exactly the calls the Python facades make
//! through `tools/build_infra_compat.py`.
use crate::{self as b, Error, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub fn api(root: &Path, r: &Value) -> Result<Value> {
    let op = r["op"].as_str().ok_or("API request requires op")?;
    let kw = &r["kwargs"];
    let required = |key: &str| {
        kw.get(key)
            .cloned()
            .ok_or_else(|| Error::new(format!("missing {key}")))
    };
    match op {
        s if s.starts_with("payload_firmware_") => b::payload_firmware::dispatch(root, r),
        s if s.starts_with("payload_build_") => b::payload_build::dispatch(root, r),
        s if s.starts_with("payload_pe_") => b::payload_pe::dispatch(root, r),
        s if s.starts_with("payload_providers_") => b::payload_providers::dispatch(root, r),
        s if s.starts_with("payload_closure_") => {
            let mut request = kw.clone();
            request["op"] = json!(s.trim_start_matches("payload_closure_"));
            b::payload_closure::dispatch(root, &request)
        }
        s if s.starts_with("tooling_receipts_") => b::tooling_receipts::dispatch(root, r),
        s if s.starts_with("cli_canon_") => b::cli_canon::dispatch(root, r),
        s if s.starts_with("cli_build_check_") => b::cli_build_checks::dispatch(root, r),
        s if s.starts_with("cli_arguments_") => b::cli_arguments::dispatch(r),
        s if s.starts_with("cli_artifacts_") => b::cli_artifacts::dispatch(root, r),
        s if s.starts_with("cargo_orchestrate_") => b::cargo_orchestrate::dispatch(root, r),
        "cargo_local_closure" => Ok(serde_json::to_value(b::cargo::local_closure(
            &required("metadata")?,
            &serde_json::from_value::<Vec<String>>(required("roots")?)?,
        )?)?),
        "cargo_inspect" => b::cargo::inspect(
            &serde_json::from_value::<PathBuf>(required("manifest")?)?,
            &serde_json::from_value::<Vec<String>>(required("roots")?)?,
        ),
        "depfile_escaped_output" => Ok(json!(b::depfile::escaped_output(
            &serde_json::from_value::<String>(required("path")?)?
        )?)),
        "depfile_retarget" => Ok(json!(b::depfile::retarget(
            &serde_json::from_value::<String>(required("text")?)?,
            &serde_json::from_value::<String>(required("cargo_output")?)?,
            &serde_json::from_value::<String>(required("copied_output")?)?
        )?)),
        "depfile_check_compile_snapshot" => {
            b::depfile::check_compile_snapshot(&serde_json::from_value::<PathBuf>(required(
                "build",
            )?)?)?;
            Ok(Value::Null)
        }
        s if s.starts_with("cell_") || s.starts_with("media_") => {
            b::manifest_api::dispatch(root, r)
        }
        s if s.starts_with("artifact_") => b::artifact_api::dispatch(root, r),
        s if s.starts_with("build_bench_") => b::build_bench::dispatch(root, r),
        s if s.starts_with("build_policy_") => b::build_policy::dispatch(r),
        s if s.starts_with("trim_") => b::trim::dispatch(r),
        s if s.starts_with("prune_") => b::prune::dispatch(r),
        s if s.starts_with("retention_") => b::retention::dispatch(r),
        s if s.starts_with("disk_") => b::diskspace::dispatch(r),
        s if s.starts_with("warmth_") => b::warmth::dispatch(r),
        s if s.starts_with("repro_") => b::repro::dispatch(r),
        s if s.starts_with("provenance_") => b::provenance::dispatch(root, r),
        s if s.starts_with("stage_") => b::media_stage::api(r),
        s if s.starts_with("sdk_") => b::sdk_api::dispatch(root, r),
        s if s.starts_with("ninja_") || s.starts_with("link_") => b::helper_api::dispatch(root, r),
        _ => Err(Error::new(format!("unknown build operation {op}"))),
    }
}
