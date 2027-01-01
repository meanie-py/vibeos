//! Deterministic host-side generators. Rendering is shared with drift checks.
/// The checkout this process serves when a command is given no `--root`. tools/codegen names it.
/// The compile-time path is only for a binary run straight from cargo: worktrees share built
/// copies, and there it names whichever one compiled this, so a command that fell back to it
/// would read and write another lane's files.
pub fn checkout() -> std::path::PathBuf {
    match std::env::var_os("VIBEOS_CODEGEN_CHECKOUT") {
        Some(root) => root.into(),
        None => std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    }
}
pub mod asm;
pub mod baseaddress;
pub mod cargo_units;
pub mod cells;
pub mod cflags;
pub mod cmake_msvc;
pub mod cnt;
pub mod cohab_census;
pub mod cohab_registry;
pub mod com;
pub mod compiled_lines;
pub mod constants;
pub mod crt_probes;
pub mod csr_layout;
pub mod ctype;
pub mod data;
pub mod gendib;
pub mod dead_assignments;
pub mod delay;
pub mod export_census;
pub mod extern_to_use;
pub mod global_barrier;
pub mod guid_port;
pub mod version_port;
pub mod guidlib;
pub mod layout_checks;
pub mod module_offsets;
pub mod marshal;
pub mod messages;
pub mod module_facts;
pub mod obref_codemod;
mod ownership_codemod;
pub mod owner_flow;
pub mod pool_codemod;
pub mod payload;
pub mod port_audit;
pub mod probe;
pub mod rank_unused;
pub mod ref_protos;
pub mod resources;
pub mod rpc;
pub mod rust_notices;
pub mod rustc_suggestions;
pub mod sibling_drift;
pub mod sortdefault;
pub mod source_walk;
pub mod tables;
pub mod timezones;
pub mod trampoline;
pub mod ucrt_burndown;
pub mod ucrt_cases;
pub mod ucrt_refset;
pub mod unorm;
mod unsafe_adoption;
mod unsafe_boundaries;
pub mod rust_syntax;
pub mod unsafe_census;
pub mod unsafe_lower;
pub mod upstream;
pub mod upstream_ledger;
pub mod upstream_locate;
pub mod upstream_own;
pub mod va_entries;
pub mod vendor_audit;
pub mod vendored_cli;
pub mod vendor_registry;
pub mod warning_census;
pub mod widl_rust;
pub mod win10_surface;
pub mod windows_layouts;
pub mod wow64;
pub mod yaml;

use std::path::{Path, PathBuf};

pub fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub const GENERATORS: &[&str] = &[
    "apisets-table",
    "bugcodes",
    "bugcodes-h",
    "error-tables",
    "winerror-consts",
    "lcid",
    "ssdt",
    "w32k-napi",
    "gendib",
    "nls",
    "msvcrt-errlist",
    "unorm",
    "wine-wctype",
    "timezones",
];

pub struct Output {
    pub path: PathBuf,
    pub text: String,
}

/// Render the dependent RTL constants from the newly rendered tables, so --all
/// never reads yesterday's table when a C header/table introduces a new constant.
pub fn generate_all(root: &Path) -> Result<Vec<Output>, String> {
    let mut outputs: Vec<Output> = Vec::new();
    for name in GENERATORS {
        if *name == "winerror-consts" {
            let table = outputs
                .iter()
                .find(|o| o.path.ends_with("rtl-error/src/tables.rs"))
                .ok_or("error tables must be rendered before constants")?;
            let text = tables::winerror_consts(
                &table.text,
                &[
                    read(&root.join("sdk/include/psdk/winerror.h"))?,
                    read(&root.join("sdk/include/psdk/ntstatus.h"))?,
                ],
            )?;
            outputs.push(Output {
                path: root.join("sdk/lib/rust/rtl-error/src/winerr.rs"),
                text,
            });
        } else {
            outputs.extend(generate(root, name, None, None, &[])?);
        }
    }
    Ok(outputs)
}

pub fn replace_block(text: &str, begin: &str, end: &str, block: &str) -> Result<String, String> {
    if text.matches(begin).count() != 1 || text.matches(end).count() != 1 {
        return Err(format!("expected exactly one {begin} .. {end} block"));
    }
    let (head, rest) = text.split_once(begin).unwrap();
    let (_, tail) = rest
        .split_once(end)
        .ok_or("generated-block markers are out of order")?;
    Ok(format!("{head}{block}{tail}"))
}

/// Resolve only declared inputs under this checkout. Explicit overrides are for fixtures
/// and one-off extraction; relative override paths are relative to the caller's cwd.
pub fn generate(
    root: &Path,
    name: &str,
    input: Option<&Path>,
    output: Option<&Path>,
    headers: &[PathBuf],
) -> Result<Vec<Output>, String> {
    if !GENERATORS.contains(&name) {
        return Err(format!("unknown generator: {name}"));
    }
    if input.is_some() && matches!(name, "bugcodes" | "bugcodes-h" | "nls" | "unorm") {
        return Err(format!(
            "{name} uses its declared checkout inputs; --input is unsupported"
        ));
    }
    if !headers.is_empty() && name != "winerror-consts" {
        return Err("--header is only valid for winerror-consts".into());
    }
    if name == "nls" {
        if output.is_some() {
            return Err("nls emits three files; --output is unsupported".into());
        }
        return ["casemap", "collation", "digitmap"]
            .into_iter()
            .map(|stem| {
                let filename = format!("{stem}.c");
                Ok(Output {
                    text: data::nls(
                        &read(
                            &root
                                .join("dll/win32/kernel32/winnls/string")
                                .join(&filename),
                        )?,
                        &filename,
                    )?,
                    path: root.join(format!("sdk/lib/rust/kernel32-rust/src/string/{stem}.rs")),
                })
            })
            .collect();
    }
    if name == "timezones" {
        if output.is_some() {
            return Err("timezones emits two files; --output is unsupported".into());
        }
        let rgs = input.map_or_else(|| root.join("dll/win32/kernelbase/wine/kernelbase.rgs"), Path::to_path_buf);
        let out = timezones::generate(&read(&rgs)?, &read(&root.join("boot/bootdata/hivesft.inf"))?)?;
        return Ok(vec![
            Output { path: root.join("boot/bootdata/hivetz.inf"), text: out.hive },
            Output { path: root.join("dll/win32/tzres/tzres.rc"), text: out.names },
        ]);
    }
    if name == "gendib" {
        return Ok([8u32, 16, 32]
            .into_iter()
            .map(|bpp| Output {
                path: root.join(format!("sdk/lib/rust/win32k-rust/src/dib{bpp}gen.rs")),
                text: gendib::generate(bpp),
            })
            .collect());
    }
    if name == "w32k-napi" {
        let dir = root.join("win32ss");
        let path = output
            .map(Path::to_owned)
            .unwrap_or_else(|| root.join("sdk/lib/rust/win32k-rust/src/napi.rs"));
        return Ok(vec![Output {
            path,
            text: data::w32k_napi(
                &read(&dir.join("w32ksvc32.h"))?,
                &read(&dir.join("w32ksvc64.h"))?,
                &read(&dir.join("w32ksvcfail.h"))?,
            )?,
        }]);
    }
    if name == "unorm" {
        let ucd = root.join("vendor/unicode-ucd").join(unorm::UCD_VERSION);
        let path = output
            .map(Path::to_owned)
            .unwrap_or_else(|| root.join("sdk/lib/rust/unorm-rust/src/tables.rs"));
        return Ok(vec![Output {
            path,
            text: unorm::unorm_tables(
                &read(&ucd.join("UnicodeData.txt"))?,
                &read(&ucd.join("CompositionExclusions.txt"))?,
            )?,
        }]);
    }
    let (source, destination) = match name {
        "apisets-table" => (
            "sdk/lib/apisets/apisets.table.c",
            "sdk/lib/rust/ntdll-rust/src/apisets_table.rs",
        ),
        "bugcodes" => ("", "sdk/lib/rust/ntkrnl-sys/src/bugcodes.rs"),
        "bugcodes-h" => ("", "sdk/lib/rust/reactos-link/committed-headers/bugcodes.h"),
        "error-tables" => (
            "sdk/lib/rtl/error.c",
            "sdk/lib/rust/rtl-error/src/tables.rs",
        ),
        "winerror-consts" => (
            "sdk/lib/rust/rtl-error/src/tables.rs",
            "sdk/lib/rust/rtl-error/src/winerr.rs",
        ),
        "lcid" => (
            "dll/win32/kernel32/kernel32_vista/LocaleNameToLCID.c",
            "sdk/lib/rust/kernel32-vista-rust/src/localenametolcid_table.rs",
        ),
        "ssdt" => (
            "ntoskrnl/include/sysfuncs.h",
            "sdk/lib/rust/ntoskrnl-rust/src/ke/ssdt.rs",
        ),
        "msvcrt-errlist" => (
            "dll/win32/msvcrt/errno.c",
            "sdk/lib/rust/msvcrt-crt-rust/src/msvcrt/errno.rs",
        ),
        "wine-wctype" => (
            "sdk/lib/crt/string/wctype.c",
            "sdk/lib/rust/kernel32-rust/src/string/wine_wctype_table.rs",
        ),
        _ => unreachable!(),
    };
    let path = output
        .map(Path::to_owned)
        .unwrap_or_else(|| root.join(destination));
    let source_path = input
        .map(Path::to_owned)
        .unwrap_or_else(|| root.join(source));
    let text = match name {
        "bugcodes" => messages::bugcodes(root)?,
        "bugcodes-h" => messages::bugcodes_h(root)?,
        "apisets-table" => data::apisets(&read(&source_path)?)?,
        "error-tables" if input.is_none() => tables::rtl_error_tables(
            &read(&source_path)?,
            &read(&root.join("sdk/include/psdk/winerror.h"))?,
            &read(&root.join("sdk/include/psdk/ntstatus.h"))?,
        )?,
        "error-tables" => tables::error_tables(&read(&source_path)?)?,
        "winerror-consts" => {
            let headers = if headers.is_empty() {
                vec![
                    root.join("sdk/include/psdk/winerror.h"),
                    root.join("sdk/include/psdk/ntstatus.h"),
                ]
            } else {
                headers.to_vec()
            };
            let headers: Vec<_> = headers.iter().map(|p| read(p)).collect::<Result<_, _>>()?;
            tables::winerror_consts(&read(&source_path)?, &headers)?
        }
        "lcid" => tables::lcid(&read(&source_path)?)?,
        "wine-wctype" => tables::wine_wctype(&read(&source_path)?)?,
        "ssdt" => data::ssdt(&read(&source_path)?)?,
        "msvcrt-errlist" => replace_block(
            &read(&path)?,
            data::ERRLIST_BEGIN,
            data::ERRLIST_END,
            &data::errlist(&read(&source_path)?)?,
        )?,
        _ => unreachable!(),
    };
    Ok(vec![Output { path, text }])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_replacement_preserves_surrounding_code_and_rejects_ambiguity() {
        assert_eq!(
            replace_block("headBEGINoldENDtail", "BEGIN", "END", "BEGINnewEND").unwrap(),
            "headBEGINnewENDtail"
        );
        for text in ["BEGIN old", "END BEGIN", "BEGIN BEGIN END"] {
            assert!(replace_block(text, "BEGIN", "END", "BEGINnewEND").is_err());
        }
    }
}
