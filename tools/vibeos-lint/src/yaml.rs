//! The YAML -> serde_json::Value reader lives in vibeos_codegen::yaml (shared with
//! port-audit's vendor.yaml model); re-exported so `crate::yaml::parse` keeps working.
pub use vibeos_codegen::yaml::*;
