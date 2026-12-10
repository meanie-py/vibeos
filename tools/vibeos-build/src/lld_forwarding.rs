//! lld's i386 forwarder underscore (port of sdk/tools/fix_lld_forwarding.py).
//!
//! On i386, lld prefixes a `_` to every forwarder string in a PE export table
//! (`ntdll.RtlDeleteCriticalSection` becomes `_ntdll.RtlDeleteCriticalSection`), and the
//! loader then looks for `_ntdll.dll`. Each broken entry's RVA in AddressOfFunctions is
//! advanced by one so it points past the underscore. Only PE32 images are touched; a file
//! that is not one (or has no export directory) is left byte for byte as it was.
use crate::{Error, Result};
use std::path::Path;

fn u16_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u16::from_le_bytes(d.get(o..o.checked_add(2)?)?.try_into().ok()?) as u32)
}
fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        d.get(o..o.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn rva_to_offset(sections: &[(u32, u32, u32, u32)], rva: u32) -> Option<usize> {
    sections
        .iter()
        .find_map(|&(vaddr, vsize, rawoff, rawsize)| {
            let end = u64::from(vaddr) + u64::from(vsize.max(rawsize));
            (vaddr <= rva && u64::from(rva) < end).then(|| (rva - vaddr) as usize + rawoff as usize)
        })
}

/// Patch `data` in place; the number of forwarders fixed. A truncated or malformed image
/// is an error (the Python raised on it too), never a silent partial patch.
pub fn fix_image(data: &mut [u8]) -> Result<usize> {
    let bad = || Error::new("truncated PE image");
    if data.get(0..2) != Some(b"MZ") {
        return Ok(0);
    }
    let pe = u32_at(data, 0x3C).ok_or_else(bad)? as usize;
    if data.get(pe..pe + 4) != Some(b"PE\0\0") {
        return Ok(0);
    }
    let coff = pe + 4;
    let sections_n = u16_at(data, coff + 2).ok_or_else(bad)? as usize;
    let optional_size = u16_at(data, coff + 16).ok_or_else(bad)? as usize;
    let optional = coff + 20;
    if u16_at(data, optional).ok_or_else(bad)? != 0x10B {
        return Ok(0); // PE32+ has no such bug
    }
    let export_rva = u32_at(data, optional + 96).ok_or_else(bad)?;
    let export_size = u32_at(data, optional + 100).ok_or_else(bad)?;
    if export_rva == 0 {
        return Ok(0);
    }
    let table = optional + optional_size;
    let sections = (0..sections_n)
        .map(|i| {
            let s = table + i * 40;
            Some((
                u32_at(data, s + 12)?,
                u32_at(data, s + 8)?,
                u32_at(data, s + 20)?,
                u32_at(data, s + 16)?,
            ))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(bad)?;
    let Some(export) = rva_to_offset(&sections, export_rva) else {
        return Ok(0);
    };
    let functions = u32_at(data, export + 20).ok_or_else(bad)? as usize;
    let Some(addresses) = rva_to_offset(&sections, u32_at(data, export + 28).ok_or_else(bad)?)
    else {
        return Ok(0);
    };
    let export_end = u64::from(export_rva) + u64::from(export_size);
    let mut fixes = 0;
    for i in 0..functions {
        let entry = addresses + i * 4;
        let rva = u32_at(data, entry).ok_or_else(bad)?;
        // An RVA inside the export directory is a forwarder string.
        if !(export_rva <= rva && u64::from(rva) < export_end) {
            continue;
        }
        let Some(at) = rva_to_offset(&sections, rva) else {
            continue;
        };
        let tail = data.get(at..).ok_or_else(bad)?;
        let len = tail
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| Error::new("unterminated forwarder string"))?;
        let s = &tail[..len];
        if s.first() == Some(&b'_') && s.contains(&b'.') {
            data[entry..entry + 4].copy_from_slice(&(rva.wrapping_add(1)).to_le_bytes());
            fixes += 1;
        }
    }
    Ok(fixes)
}

/// `build-infra fix-lld-forwarding FILE...`: a missing file is skipped with a note (as the
/// Python did); a file is rewritten only when something was fixed.
pub fn cli(args: &[String]) -> Result<u8> {
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!("Usage: fix-lld-forwarding FILE [FILE...]");
        return Ok(u8::from(args.is_empty()));
    }
    for file in args {
        let path = Path::new(file);
        if !path.is_file() {
            eprintln!("Skip (not found): {file}");
            continue;
        }
        let fixes = fix_file(path)?;
        if fixes > 0 {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            println!("Fixed {fixes} forwarding entries in {name}");
        }
    }
    Ok(0)
}

pub fn fix_file(path: &Path) -> Result<usize> {
    let mut data =
        std::fs::read(path).map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
    let fixes = fix_image(&mut data).map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
    if fixes > 0 {
        std::fs::write(path, &data).map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
    }
    Ok(fixes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal PE32 with one section holding the export directory and two exports: a
    /// forwarder with lld's underscore and a plain code RVA.
    fn image(forwarder: &[u8]) -> Vec<u8> {
        let mut d = vec![0u8; 0x400];
        d[0..2].copy_from_slice(b"MZ");
        d[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        let coff = 0x84;
        d[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
        d[coff + 16..coff + 18].copy_from_slice(&224u16.to_le_bytes());
        let opt = coff + 20;
        d[opt..opt + 2].copy_from_slice(&0x10Bu16.to_le_bytes());
        // Export directory at RVA 0x1000, 0x100 bytes.
        d[opt + 96..opt + 100].copy_from_slice(&0x1000u32.to_le_bytes());
        d[opt + 100..opt + 104].copy_from_slice(&0x100u32.to_le_bytes());
        let sec = opt + 224;
        d[sec + 8..sec + 12].copy_from_slice(&0x200u32.to_le_bytes()); // vsize
        d[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes()); // vaddr
        d[sec + 16..sec + 20].copy_from_slice(&0x200u32.to_le_bytes()); // rawsize
        d[sec + 20..sec + 24].copy_from_slice(&0x200u32.to_le_bytes()); // rawoff
        let exp = 0x200;
        d[exp + 20..exp + 24].copy_from_slice(&2u32.to_le_bytes());
        d[exp + 28..exp + 32].copy_from_slice(&0x1040u32.to_le_bytes());
        d[0x240..0x244].copy_from_slice(&0x1080u32.to_le_bytes()); // forwarder
        d[0x244..0x248].copy_from_slice(&0x3000u32.to_le_bytes()); // code
        d[0x280..0x280 + forwarder.len()].copy_from_slice(forwarder);
        d
    }

    #[test]
    fn the_underscore_forwarder_is_skipped_and_nothing_else_moves() {
        let mut d = image(b"_ntdll.RtlDeleteCriticalSection\0");
        let before = d.clone();
        assert_eq!(fix_image(&mut d).unwrap(), 1);
        assert_eq!(u32_at(&d, 0x240), Some(0x1081));
        let changed: Vec<usize> = (0..d.len()).filter(|&i| d[i] != before[i]).collect();
        assert_eq!(changed, [0x240]);
        // Idempotent: the patched string starts with `n` now.
        assert_eq!(fix_image(&mut d).unwrap(), 0);
    }

    #[test]
    fn clean_forwarders_pe32_plus_and_non_pe_are_untouched() {
        for mut d in [
            image(b"ntdll.RtlDeleteCriticalSection\0"),
            image(b"_NoDotHere\0"),
            {
                let mut d = image(b"_ntdll.X\0");
                d[0x98..0x9A].copy_from_slice(&0x20Bu16.to_le_bytes());
                d
            },
            b"not a PE".to_vec(),
        ] {
            let before = d.clone();
            assert_eq!(fix_image(&mut d).unwrap(), 0);
            assert_eq!(d, before);
        }
    }

    #[test]
    fn a_truncated_image_is_an_error() {
        let mut d = image(b"_ntdll.X\0");
        d.truncate(0x90);
        assert!(fix_image(&mut d).is_err());
    }
}
