//! `boot_drivers_installed`: every boot-start service the installed system registers must
//! have its image copied by text setup.
//!
//! Setup copies reactos.cab plus txtsetup.sif's `[SourceDisksFiles]`. A driver that is
//! neither (a NO_CAB driver with no row) is on the CD and nowhere on the installed disk. If
//! its service is boot-start, FreeLdr stops the installed disk's first boot at "Cannot load
//! boot driver" (a message box that waits for a key under BIOS; UEFI's FreeLdr drops the
//! driver silently, which hides the gap there). `ucx01000` (registered by its own
//! `add_registry_inf` fragment) did this to every amd64-bios install from the USB3 merge on,
//! and install-smoke, which carried the only check, is not a gate.
//!
//! Inputs, all of the build: `boot/bootdata/registry.inf` (hivesys.inf plus every
//! `add_registry_inf` fragment, written as UTF-16 with a BOM), the cab manifest
//! `boot/bootdata/packages/reactos.dff.*.dyn`, and from the source tree txtsetup.sif and the
//! StartType=0 services of `media/inf/*.inf` (GUI setup's PnP pass installs those).
use super::{BinaryContext, CheckOutput};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// An INF's text: UTF-16 when it starts with a BOM (the build's registry.inf), else latin-1.
pub fn inf_text(raw: &[u8]) -> String {
    let utf16 = |le: bool| {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| {
                if le {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match raw.get(..2) {
        Some([0xff, 0xfe]) => utf16(true),
        Some([0xfe, 0xff]) => utf16(false),
        _ => raw.iter().map(|&b| b as char).collect(),
    }
}

/// Boot-start services in registry text: name -> image file name (lowercase).
pub fn boot_services(registry: &str) -> BTreeMap<String, String> {
    let re = Regex::new(
        r#"(?i)HKLM,"SYSTEM\\CurrentControlSet\\Services\\([^"\\]+)","(ImagePath|Start)",0x[0-9a-f]+,([^\r\n]*)"#,
    )
    .unwrap();
    let mut values: BTreeMap<String, (Option<String>, Option<u64>)> = BTreeMap::new();
    for m in re.captures_iter(registry) {
        let entry = values.entry(m[1].to_ascii_lowercase()).or_default();
        let value = m[3].trim().trim_matches('"');
        if m[2].eq_ignore_ascii_case("ImagePath") {
            entry.0 = Some(value.to_owned());
        } else {
            let hex = value.trim_start_matches("0x").trim_start_matches("0X");
            entry.1 = u64::from_str_radix(hex, 16).ok();
        }
    }
    values
        .into_iter()
        .filter_map(|(name, (image, start))| {
            let file = image?.split_whitespace().next()?.replace('\\', "/");
            let file = file.rsplit('/').next()?.to_ascii_lowercase();
            (start == Some(0)).then_some((name, file))
        })
        .collect()
}

/// StartType=0 services an INF installs: "<inf>:<section>" -> image file name.
pub fn inf_boot_services(inf_name: &str, text: &str) -> BTreeMap<String, String> {
    let section = Regex::new(r"(?ms)^\[(\w+_Service_Inst)\](.*?)(?:^\[|\z)").unwrap();
    let start = Regex::new(r"(?i)StartType\s*=\s*(\d+)").unwrap();
    let binary = Regex::new(r"(?i)ServiceBinary\s*=\s*%1[02]%\\(?:\S*\\)?([\w.]+)").unwrap();
    let mut out = BTreeMap::new();
    for m in section.captures_iter(text) {
        let body = &m[2];
        if start.captures(body).is_some_and(|s| &s[1] == "0") {
            if let Some(b) = binary.captures(body) {
                out.insert(format!("{inf_name}:{}", &m[1]), b[1].to_ascii_lowercase());
            }
        }
    }
    out
}

/// File names txtsetup.sif's `[SourceDisksFiles]` and `[SourceDisksFiles.<arch>]` copy.
pub fn sif_copied(sif: &str, arch: &str) -> BTreeSet<String> {
    let arch_section = format!("sourcedisksfiles.{arch}");
    let mut section = String::new();
    let mut out = BTreeSet::new();
    for raw in sif.lines() {
        let line = raw.split(';').next().unwrap_or("").trim();
        if line.starts_with('[') {
            section = line
                .trim_matches(|c| c == '[' || c == ']')
                .to_ascii_lowercase();
        } else if (section == "sourcedisksfiles" || section == arch_section) && line.contains('=') {
            out.insert(line.split('=').next().unwrap().trim().to_ascii_lowercase());
        }
    }
    out
}

/// File names the cab manifest packs (the last path component of each entry).
pub fn cab_files(dyn_text: &str) -> BTreeSet<String> {
    let re = Regex::new(r#"(?m)[/\\]([^/\\"\s]+)"?\s+\d+\s*$"#).unwrap();
    re.captures_iter(dyn_text)
        .map(|m| m[1].to_ascii_lowercase())
        .collect()
}

fn newest_dyn(dir: &Path) -> Option<std::path::PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("reactos.dff.") && n.ends_with(".dyn"))
        })
        .max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let bootdata = ctx.build_dir.join("boot/bootdata");
    let registry = bootdata.join("registry.inf");
    let Some(dyn_path) = newest_dyn(&bootdata.join("packages")) else {
        return Ok(CheckOutput::new(
            "SKIP: no cab manifest built (reactos.dff.*.dyn)\n".into(),
            0,
        )
        .reading(0, vec!["reactos.dff.*.dyn".into()]));
    };
    if !registry.is_file() {
        return Ok(CheckOutput::new(
            format!("SKIP: {} not built\n", registry.display()),
            0,
        )
        .reading(0, vec!["registry.inf".into()]));
    }
    let sif_arch = match ctx.arch.as_str() {
        "i386" => "x86",
        other => other,
    };
    let read = |p: &Path| fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let mut services = boot_services(&inf_text(&read(&registry)?));
    if services.is_empty() {
        // registry.inf always registers boot drivers (disk, the file systems): none parsed
        // means the reader is wrong, not that there is nothing to check.
        return Err(format!(
            "no boot-start service parsed from {}",
            registry.display()
        ));
    }
    let media = ctx.root.join("media/inf");
    let mut infs: Vec<_> = fs::read_dir(&media)
        .map_err(|e| format!("{}: {e}", media.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("inf")))
        .collect();
    infs.sort();
    for inf in infs {
        let name = inf.file_name().unwrap().to_string_lossy().into_owned();
        services.extend(inf_boot_services(&name, &inf_text(&read(&inf)?)));
    }
    let sif = inf_text(&read(&ctx.root.join("boot/bootdata/txtsetup.sif"))?);
    let copied = sif_copied(&sif, sif_arch);
    let in_cab = cab_files(&String::from_utf8_lossy(&read(&dyn_path)?));
    let missing: Vec<_> = services
        .iter()
        .filter(|(_, file)| !copied.contains(*file) && !in_cab.contains(*file))
        .collect();
    if missing.is_empty() {
        return Ok(CheckOutput::new(
            format!(
                "OK: {} boot-start service images, all copied by setup\n",
                services.len()
            ),
            0,
        )
        .reading(services.len(), vec![]));
    }
    let mut out = String::new();
    for (service, file) in &missing {
        out.push_str(&format!(
            "FAIL: boot-start service {service} ({file}) is registered for the installed system, \
             but setup never copies it (not in reactos.cab, no txtsetup.sif [SourceDisksFiles] \
             row): the installed disk's first boot stops at FreeLdr's \"Cannot load boot \
             driver\". Add a row to boot/bootdata/txtsetup.sif.\n"
        ));
    }
    Ok(CheckOutput::new(out, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_registry_and_boot_start_filter() {
        let text = "HKLM,\"SYSTEM\\CurrentControlSet\\Services\\ucx01000\",\"ImagePath\",0x00020000,\"system32\\drivers\\ucx01000.sys\"\r\n\
HKLM,\"SYSTEM\\CurrentControlSet\\Services\\ucx01000\",\"Start\",0x00010001,0x00000000\r\n\
HKLM,\"SYSTEM\\CurrentControlSet\\Services\\later\",\"ImagePath\",0x00020000,\"system32\\drivers\\later.sys\"\r\n\
HKLM,\"SYSTEM\\CurrentControlSet\\Services\\later\",\"Start\",0x00010001,0x00000003\r\n";
        let mut raw = vec![0xff, 0xfe];
        for u in text.encode_utf16() {
            raw.extend(u.to_le_bytes());
        }
        let services = boot_services(&inf_text(&raw));
        assert_eq!(
            services.into_iter().collect::<Vec<_>>(),
            vec![("ucx01000".into(), "ucx01000.sys".into())]
        );
    }

    #[test]
    fn sif_sections_and_cab_entries() {
        let sif = "[SourceDisksFiles]\r\nusbxhci.sys  = 1,,,,,,,4,,,,1,4\r\n; ucx01000.sys = 1\r\n[SourceDisksFiles.amd64]\r\nhal.dll = 1\r\n[Other]\r\nfoo.sys = 1\r\n";
        let copied = sif_copied(sif, "amd64");
        assert!(copied.contains("usbxhci.sys") && copied.contains("hal.dll"));
        assert!(!copied.contains("ucx01000.sys") && !copied.contains("foo.sys"));
        let cab = cab_files(
            "\"/tmp/vibeos/build-amd64/drivers/storage/disk.sys\" 1\n\"C:\\x\\kbdhid.sys\" 2\n",
        );
        assert!(cab.contains("disk.sys") && cab.contains("kbdhid.sys"));
    }

    #[test]
    fn inf_service_sections() {
        let inf = "[atapi_Service_Inst]\r\nServiceType = 1\r\nStartType = 0\r\nServiceBinary = %12%\\atapi.sys\r\n\r\n[cdrom_Service_Inst]\r\nStartType = 1\r\nServiceBinary = %12%\\cdrom.sys\r\n";
        let s = inf_boot_services("hdc.inf", inf);
        assert_eq!(
            s.into_iter().collect::<Vec<_>>(),
            vec![("hdc.inf:atapi_Service_Inst".into(), "atapi.sys".into())]
        );
    }
}
