//! The vendor registry audit, notices renderer and reports live in
//! vibeos_codegen::vendor_audit (shared with `tools/codegen vendored`'s writers);
//! re-exported so `crate::vendor_registry::*` keeps working.
pub use vibeos_codegen::vendor_audit::*;
