//! GUID data libraries (`uuid`, `dxguid`, `strmiids`, ...) read from their BUILT archives.
//!
//! Those libraries are pure data: `DEFINE_GUID` lists and WIDL `_i.c` files, each GUID a
//! 16-byte external constant. Translating them is copying bytes, so this reads the bytes the C
//! compiler actually emitted rather than re-parsing C or IDL, and refuses anything it cannot
//! read exactly:
//!
//! - every external data symbol must be exactly 16 bytes (the distance to the next symbol in
//!   its section, or to the section end);
//! - its section must carry no relocations (a GUID has no pointers);
//! - one name with two different values is a conflict, never a choice. (libuuid.a had one:
//!   `IID_ITfLMLattice`, a copy-paste in the hand-written `ctffunc_g.c`.) The same name with the
//!   same value in several objects is ordinary COMDAT duplication and is merged.
//!
//! Most GUIDs sit in their own `.rdata$<NAME>` section, but some share a plain `.rdata` at
//! offsets (libuuid.a's `FOLDERID_*`), so the reader goes by symbol section and value, never by
//! section name. Both GNU and thin archives are read; a thin archive's members are files
//! relative to the archive's directory.
use std::collections::BTreeMap;
use std::path::Path;

const IMAGE_FILE_MACHINE_I386: u16 = 0x014c;
const IMAGE_SYM_CLASS_EXTERNAL: u8 = 2;
const IMAGE_SCN_CNT_CODE: u32 = 0x0000_0020;
const IMAGE_SCN_CNT_INITIALIZED_DATA: u32 = 0x0000_0040;

/// One GUID: its bytes and the archive members that define it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guid {
    pub bytes: [u8; 16],
    pub sources: Vec<String>,
}

/// Every GUID in one archive, by undecorated symbol name.
pub type GuidMap = BTreeMap<String, Guid>;

fn u16_at(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| format!("truncated at {o}"))
}

fn u32_at(b: &[u8], o: usize) -> Result<u32, String> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| format!("truncated at {o}"))
}

/// The members of an `ar` archive as (name, bytes). Thin members are read from disk.
pub fn archive_members(path: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let thin = match data.get(..8) {
        Some(b"!<arch>\n") => false,
        Some(b"!<thin>\n") => true,
        _ => return Err(format!("{}: not an ar archive", path.display())),
    };
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut long_names: &[u8] = &[];
    let mut out = Vec::new();
    let mut off = 8;
    while off + 60 <= data.len() {
        let hdr = &data[off..off + 60];
        if &hdr[58..60] != b"`\n" {
            return Err(format!("{}: bad member header at {off}", path.display()));
        }
        let raw_name = std::str::from_utf8(&hdr[..16]).map_err(|_| "non-ASCII member name")?;
        let size: usize = std::str::from_utf8(&hdr[48..58])
            .map_err(|_| "bad member size")?
            .trim()
            .parse()
            .map_err(|_| format!("{}: bad member size at {off}", path.display()))?;
        let body = off + 60;
        let name = raw_name.trim_end();
        // The symbol index and the long-name table are stored in thin archives too.
        let stored = !thin || name == "/" || name == "//" || name == "/SYM64/";
        if name == "//" {
            long_names = data
                .get(body..body + size)
                .ok_or("truncated long-name table")?;
        } else if name != "/" && name != "/SYM64/" {
            let member = if let Some(idx) = name.strip_prefix('/') {
                let i: usize = idx
                    .parse()
                    .map_err(|_| format!("bad long-name index {name}"))?;
                let rest = long_names.get(i..).ok_or("long-name index out of range")?;
                let end = rest
                    .windows(2)
                    .position(|w| w == b"/\n")
                    .or_else(|| rest.iter().position(|&c| c == b'\n'))
                    .unwrap_or(rest.len());
                String::from_utf8_lossy(&rest[..end]).into_owned()
            } else {
                name.trim_end_matches('/').to_string()
            };
            let bytes = if thin {
                let p = dir.join(&member);
                std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?
            } else {
                data.get(body..body + size)
                    .ok_or("truncated member")?
                    .to_vec()
            };
            out.push((member, bytes));
        }
        off = if stored {
            body + size + (size & 1)
        } else {
            body
        };
    }
    Ok(out)
}

/// The external 16-byte data symbols of one COFF object.
pub fn object_guids(member: &str, obj: &[u8]) -> Result<Vec<(String, [u8; 16])>, String> {
    let machine = u16_at(obj, 0)?;
    let nsect = u16_at(obj, 2)? as usize;
    if machine == 0 && nsect == 0xffff {
        return Err(format!("{member}: bigobj COFF is not supported"));
    }
    let symtab = u32_at(obj, 8)? as usize;
    let nsyms = u32_at(obj, 12)? as usize;
    let opt = u16_at(obj, 16)? as usize;
    let strtab = symtab + nsyms * 18;
    let cstr = |b: &[u8]| {
        String::from_utf8_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
            .into_owned()
    };
    let str_at = |o: usize| -> Result<String, String> {
        obj.get(strtab + o..)
            .map(cstr)
            .ok_or_else(|| format!("{member}: string offset {o} out of range"))
    };
    struct Sect {
        name: String,
        size: usize,
        ptr: usize,
        nreloc: u16,
        chars: u32,
    }
    let mut sects = Vec::with_capacity(nsect);
    for i in 0..nsect {
        let h = 20 + opt + i * 40;
        let raw = obj
            .get(h..h + 40)
            .ok_or_else(|| format!("{member}: truncated section table"))?;
        let name = match raw[..8].strip_prefix(b"/") {
            Some(rest) => str_at(
                cstr(rest)
                    .parse()
                    .map_err(|_| format!("{member}: bad section name"))?,
            )?,
            None => cstr(&raw[..8]),
        };
        sects.push(Sect {
            name,
            size: u32_at(raw, 16)? as usize,
            ptr: u32_at(raw, 20)? as usize,
            nreloc: u16_at(raw, 32)?,
            chars: u32_at(raw, 36)?,
        });
    }
    // Every symbol defined in a section, external or not, bounds its neighbours' extent.
    let mut by_sect: BTreeMap<usize, Vec<(usize, Option<String>)>> = BTreeMap::new();
    let mut i = 0;
    while i < nsyms {
        let s = obj
            .get(symtab + i * 18..symtab + i * 18 + 18)
            .ok_or_else(|| format!("{member}: truncated symbol table"))?;
        let name = if u32_at(s, 0)? == 0 {
            str_at(u32_at(s, 4)? as usize)?
        } else {
            cstr(&s[..8])
        };
        let value = u32_at(s, 8)? as usize;
        let secno = u16_at(s, 12)? as i16;
        let class = s[16];
        let aux = s[17] as usize;
        if secno > 0 {
            let sect = &sects[(secno - 1) as usize];
            let is_data = sect.chars & IMAGE_SCN_CNT_INITIALIZED_DATA != 0
                && sect.chars & IMAGE_SCN_CNT_CODE == 0;
            // A section symbol (value 0, aux record) names its section, not a datum.
            let datum = class == IMAGE_SYM_CLASS_EXTERNAL && is_data && name != sect.name;
            by_sect
                .entry(secno as usize - 1)
                .or_default()
                .push((value, datum.then_some(name)));
        }
        i += 1 + aux;
    }
    let mut out = Vec::new();
    for (si, mut syms) in by_sect {
        if !syms.iter().any(|(_, n)| n.is_some()) {
            continue;
        }
        let sect = &sects[si];
        if sect.nreloc != 0 {
            return Err(format!(
                "{member}: section {} holds GUID symbols but has {} relocations",
                sect.name, sect.nreloc
            ));
        }
        syms.sort_by_key(|(v, _)| *v);
        for (k, (value, name)) in syms.iter().enumerate() {
            let Some(name) = name else { continue };
            let end = syms[k + 1..]
                .iter()
                .map(|(v, _)| *v)
                .find(|v| v > value)
                .unwrap_or(sect.size);
            if end - value != 16 {
                return Err(format!(
                    "{member}: {name} spans {} bytes, not a GUID's 16",
                    end - value
                ));
            }
            let at = sect.ptr + value;
            let bytes: [u8; 16] = obj
                .get(at..at + 16)
                .and_then(|b| b.try_into().ok())
                .ok_or_else(|| format!("{member}: {name} data out of range"))?;
            // i386 decorates C names with a leading underscore; Rust's #[no_mangle] adds it back.
            let plain = if machine == IMAGE_FILE_MACHINE_I386 {
                name.strip_prefix('_')
                    .ok_or_else(|| format!("{member}: undecorated i386 symbol {name}"))?
            } else {
                name.as_str()
            };
            out.push((plain.to_string(), bytes));
        }
    }
    Ok(out)
}

/// Every GUID in an archive; Err on a name defined with two different values. `members`, when
/// given, limits the read to members whose name contains it: a Rust staticlib also carries
/// core's objects, whose data is not GUIDs, so reading one back takes only the crate's own.
pub fn archive_guids(path: &Path, members: Option<&str>) -> Result<GuidMap, String> {
    let mut map = GuidMap::new();
    for (member, bytes) in archive_members(path)? {
        if members.is_some_and(|m| !member.contains(m)) {
            continue;
        }
        let stem = Path::new(&member)
            .file_name()
            .map_or(member.clone(), |f| f.to_string_lossy().into_owned());
        for (name, value) in object_guids(&member, &bytes)? {
            match map.get_mut(&name) {
                Some(g) if g.bytes != value => {
                    return Err(format!(
                        "{name} has two values: {} in {} and {} in {stem}; fix the wrong \
                         definition (a name with two values is never picked from)",
                        format_guid(&g.bytes),
                        g.sources.join(", "),
                        format_guid(&value)
                    ))
                }
                Some(g) => {
                    if !g.sources.contains(&stem) {
                        g.sources.push(stem.clone());
                    }
                }
                None => {
                    map.insert(
                        name,
                        Guid {
                            bytes: value,
                            sources: vec![stem.clone()],
                        },
                    );
                }
            }
        }
    }
    if map.is_empty() {
        return Err(format!("{}: no GUID symbols", path.display()));
    }
    Ok(map)
}

/// `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, from the in-memory (little-endian) layout.
pub fn format_guid(b: &[u8; 16]) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        u16::from_le_bytes([b[4], b[5]]),
        u16::from_le_bytes([b[6], b[7]]),
        b[8],
        b[9],
        b[10],
        b[11],
        b[12],
        b[13],
        b[14],
        b[15]
    )
}

/// How the statics are laid out in the generated file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Flat `#[used]` statics: the kernel's guids-rust, linked whole into ntoskrnl.
    Flat,
    /// One module per GUID and no `#[used]`, for a crate built with `codegen-units` above its
    /// GUID count. rustc places each module in its own codegen unit, so the archive has one
    /// member per GUID as the C one does, and a module that references one GUID pulls in only
    /// that one. With a single member, one reference would pull in the whole library, whose
    /// definitions then collide with the module's own INITGUID copies (a hard error in a strict
    /// link, a silent first-wins under --allow-multiple-definition).
    PerObject,
}

/// The Rust statics for one GUID map (`crate::Guid`, the `#[repr(C)]` GUID).
pub fn render(lib: &str, map: &GuidMap, provenance: &str, layout: Layout) -> String {
    let mut s = format!(
        "//! GUID data of `{lib}`, generated by `tools/codegen guid-lib` from the built archive(s)\n\
         //! ({provenance}). Do not edit: regenerate. {} GUIDs; trailing comment = source object(s).\n",
        map.len()
    );
    if layout == Layout::Flat {
        s += "use crate::Guid;\n";
    }
    for (name, g) in map {
        let b = &g.bytes;
        let value = format!(
            "Guid {{ data1: 0x{:08x}, data2: 0x{:04x}, data3: 0x{:04x}, data4: [{}] }}",
            u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            u16::from_le_bytes([b[4], b[5]]),
            u16::from_le_bytes([b[6], b[7]]),
            b[8..]
                .iter()
                .map(|x| format!("0x{x:02x}"))
                .collect::<Vec<_>>()
                .join(", "),
        );
        let src = g.sources.join(", ");
        s += &match layout {
            Layout::Flat => {
                format!("\n#[no_mangle]\n#[used]\npub static {name}: Guid = {value}; // {src}\n")
            }
            Layout::PerObject => format!(
                "\nmod {name} {{\n    #[no_mangle]\n    pub static {name}: crate::Guid = crate::{value}; // {src}\n}}\n"
            ),
        };
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal COFF object: one data section of `data`, the given (name, value, external)
    /// symbols, and an optional relocation count. Long names go to the string table.
    fn coff(
        machine: u16,
        section: &str,
        data: &[u8],
        syms: &[(&str, u32, bool)],
        nreloc: u16,
    ) -> Vec<u8> {
        fn name8(strtab: &mut Vec<u8>, n: &str) -> [u8; 8] {
            let mut f = [0u8; 8];
            if n.len() <= 8 {
                f[..n.len()].copy_from_slice(n.as_bytes());
            } else {
                let o = strtab.len() as u32;
                strtab.extend_from_slice(n.as_bytes());
                strtab.push(0);
                f[4..].copy_from_slice(&o.to_le_bytes());
            }
            f
        }
        let mut strtab = vec![0u8; 4];
        let mut sect_name = [0u8; 8];
        if section.len() <= 8 {
            sect_name[..section.len()].copy_from_slice(section.as_bytes());
        } else {
            let o = format!("/{}", strtab.len());
            strtab.extend_from_slice(section.as_bytes());
            strtab.push(0);
            sect_name[..o.len()].copy_from_slice(o.as_bytes());
        }
        let raw_ptr = 20 + 40;
        let symtab = raw_ptr + data.len();
        let mut o = Vec::new();
        o.extend_from_slice(&machine.to_le_bytes());
        o.extend_from_slice(&1u16.to_le_bytes());
        o.extend_from_slice(&0u32.to_le_bytes());
        o.extend_from_slice(&(symtab as u32).to_le_bytes());
        o.extend_from_slice(&(syms.len() as u32).to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        o.extend_from_slice(&sect_name);
        o.extend_from_slice(&[0u8; 8]);
        o.extend_from_slice(&(data.len() as u32).to_le_bytes());
        o.extend_from_slice(&(raw_ptr as u32).to_le_bytes());
        o.extend_from_slice(&[0u8; 8]);
        o.extend_from_slice(&nreloc.to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        o.extend_from_slice(&(IMAGE_SCN_CNT_INITIALIZED_DATA | 0x4000_0000).to_le_bytes());
        o.extend_from_slice(data);
        for (n, v, ext) in syms {
            o.extend_from_slice(&name8(&mut strtab, n));
            o.extend_from_slice(&v.to_le_bytes());
            o.extend_from_slice(&1u16.to_le_bytes());
            o.extend_from_slice(&0u16.to_le_bytes());
            o.push(if *ext { IMAGE_SYM_CLASS_EXTERNAL } else { 3 });
            o.push(0);
        }
        let len = strtab.len() as u32;
        strtab[..4].copy_from_slice(&len.to_le_bytes());
        o.extend_from_slice(&strtab);
        o
    }

    fn g(n: u8) -> [u8; 16] {
        [n; 16]
    }

    #[test]
    fn reads_guids_in_their_own_and_in_a_shared_section() {
        let own = coff(
            0x8664,
            ".rdata$IID_IFooLongName",
            &g(1),
            &[("IID_IFooLongName", 0, true)],
            0,
        );
        assert_eq!(
            object_guids("a", &own).unwrap(),
            vec![("IID_IFooLongName".into(), g(1))]
        );
        let shared: Vec<u8> = [g(2), g(3)].concat();
        let o = coff(
            0x8664,
            ".rdata",
            &shared,
            &[("FOLDERID_A", 0, true), ("FOLDERID_B", 16, true)],
            0,
        );
        assert_eq!(
            object_guids("b", &o).unwrap(),
            vec![("FOLDERID_A".into(), g(2)), ("FOLDERID_B".into(), g(3))]
        );
    }

    #[test]
    fn i386_names_lose_their_decoration() {
        let o = coff(
            IMAGE_FILE_MACHINE_I386,
            ".rdata",
            &g(4),
            &[("_IID_X", 0, true)],
            0,
        );
        assert_eq!(object_guids("c", &o).unwrap()[0].0, "IID_X");
    }

    #[test]
    fn refuses_a_symbol_that_is_not_sixteen_bytes() {
        let o = coff(0x8664, ".rdata", &[0u8; 24], &[("NotAGuid", 0, true)], 0);
        assert!(object_guids("d", &o)
            .unwrap_err()
            .contains("spans 24 bytes"));
    }

    #[test]
    fn refuses_a_section_with_relocations() {
        let o = coff(0x8664, ".rdata", &g(5), &[("IID_P", 0, true)], 1);
        assert!(object_guids("e", &o).unwrap_err().contains("relocations"));
    }

    #[test]
    fn a_static_neighbour_bounds_an_external() {
        let data: Vec<u8> = [g(6), g(7)].concat();
        let o = coff(
            0x8664,
            ".rdata",
            &data,
            &[("IID_Pub", 0, true), ("local", 16, false)],
            0,
        );
        assert_eq!(
            object_guids("f", &o).unwrap(),
            vec![("IID_Pub".into(), g(6))]
        );
    }

    fn ar(members: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut a = b"!<arch>\n".to_vec();
        for (n, d) in members {
            a.extend_from_slice(
                format!(
                    "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
                    format!("{n}/"),
                    0,
                    0,
                    0,
                    644,
                    d.len()
                )
                .as_bytes(),
            );
            a.extend_from_slice(d);
            if d.len() % 2 == 1 {
                a.push(b'\n');
            }
        }
        a
    }

    fn tmp(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("guidlib-test-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("lib.a");
        std::fs::write(&p, bytes).unwrap();
        p
    }

    #[test]
    fn merges_comdat_duplicates_and_refuses_two_values() {
        let a = coff(0x8664, ".rdata", &g(8), &[("IID_Same", 0, true)], 0);
        let b = coff(0x8664, ".rdata", &g(8), &[("IID_Same", 0, true)], 0);
        let map = archive_guids(&tmp("dup", &ar(&[("a.o", a.clone()), ("b.o", b)])), None).unwrap();
        assert_eq!(map["IID_Same"].sources, vec!["a.o", "b.o"]);
        let c = coff(0x8664, ".rdata", &g(9), &[("IID_Same", 0, true)], 0);
        let err =
            archive_guids(&tmp("conflict", &ar(&[("a.o", a), ("c.o", c)])), None).unwrap_err();
        assert!(err.contains("IID_Same has two values"), "{err}");
    }

    #[test]
    fn per_object_layout_gives_each_guid_its_own_module() {
        let mut map = GuidMap::new();
        for (n, v) in [("IID_A", 1u8), ("IID_B", 2)] {
            map.insert(
                n.into(),
                Guid {
                    bytes: g(v),
                    sources: vec!["x.o".into()],
                },
            );
        }
        let flat = render("l", &map, "p", Layout::Flat);
        assert_eq!(flat.matches("#[used]").count(), 2);
        let split = render("l", &map, "p", Layout::PerObject);
        assert_eq!(split.matches("\nmod IID_").count(), 2);
        assert!(!split.contains("#[used]"));
        assert!(split.contains("pub static IID_B: crate::Guid = crate::Guid { data1: 0x02020202"));
    }

    #[test]
    fn formats_like_an_idl_uuid() {
        let b = [
            0x75, 0x66, 0x23, 0xd4, 0xbf, 0xa5, 0x70, 0x45, 0x9d, 0x42, 0x5d, 0x6d, 0x7b, 0x02,
            0xd5, 0x9b,
        ];
        assert_eq!(format_guid(&b), "d4236675-a5bf-4570-9d42-5d6d7b02d59b");
    }
}
