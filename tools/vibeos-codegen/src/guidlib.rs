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
use std::path::{Path, PathBuf};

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
    Ok(object_data(member, obj, &[16])?
        .into_iter()
        .map(|(n, b)| (n, b.try_into().expect("16 bytes")))
        .collect())
}

/// The external data symbols of one COFF object whose size is one of `sizes` (anything else is
/// an error): 16 for a GUID; `guid-port` also admits 20, a `DEFINE_DEVPROPKEY` (GUID + pid).
pub fn object_data(
    member: &str,
    obj: &[u8],
    sizes: &[usize],
) -> Result<Vec<(String, Vec<u8>)>, String> {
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
            // `__imp_<NAME>` is the dllimport pointer rustc adds beside each static of a windows-gnu
            // rlib: a pointer to the GUID, not a GUID (read-back of the Rust archives meets it).
            let datum = class == IMAGE_SYM_CLASS_EXTERNAL
                && is_data
                && name != sect.name
                && !name.starts_with("__imp_");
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
            let size = end - value;
            if !sizes.contains(&size) {
                return Err(if sizes == [16] {
                    format!("{member}: {name} spans {size} bytes, not a GUID's 16")
                } else {
                    format!("{member}: {name} spans {size} bytes, not one of {sizes:?}")
                });
            }
            let at = sect.ptr + value;
            let bytes: Vec<u8> = obj
                .get(at..at + size)
                .map(<[u8]>::to_vec)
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
pub fn render(lib: &str, map: &GuidMap, layout: Layout) -> String {
    let mut s = format!(
        "//! GUID data of `{lib}`, generated by `tools/codegen guid-lib` from the built archive(s)\n\
         //! (identical on every arch). Do not edit: `tools/codegen guid-lib --all --write`. {} GUIDs; trailing comment = source object(s).\n",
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

/// A generated GUID crate: sdk/lib/rust/<krate>, the C reference archives it is generated from
/// (build-relative `DIR/TARGET` specs, see [`archive_path`]), and its layout. The single list
/// both `tools/codegen guid-lib --all` and the `guid_libs_fresh` lint read.
pub struct GuidCrate {
    pub krate: &'static str,
    pub libs: &'static [&'static str],
    pub layout: Layout,
}

const fn per_object(krate: &'static str, libs: &'static [&'static str]) -> GuidCrate {
    GuidCrate {
        krate,
        libs,
        layout: Layout::PerObject,
    }
}

pub const CRATES: &[GuidCrate] = &[
    // The kernel's: linked whole into ntoskrnl/ntkrnlmp under --allow-multiple-definition.
    GuidCrate {
        krate: "guids-rust",
        libs: &[
            "sdk/lib/wdmguid/wdmguid_c",
            "sdk/lib/poguid/poguid_c",
            "sdk/lib/ioevent/ioevent_c",
        ],
        layout: Layout::Flat,
    },
    per_object("uuid-rust", &["sdk/lib/uuid/uuid_c"]),
    per_object("dxguid-rust", &["sdk/lib/dxguid/dxguid_c"]),
    per_object("dx10guid-rust", &["sdk/lib/dxguid/dx10guid_c"]),
    per_object("strmiids-rust", &["sdk/lib/strmiids/strmiids_c"]),
    per_object("mfuuid-rust", &["sdk/lib/mfuuid/mfuuid_c"]),
    per_object("dmoguids-rust", &["sdk/lib/dmoguids/dmoguids_c"]),
    per_object("wdmguid-rust", &["sdk/lib/wdmguid/wdmguid_c"]),
    per_object("ioevent-rust", &["sdk/lib/ioevent/ioevent_c"]),
    per_object("wuguid-rust", &["sdk/include/psdk/wuguid_c"]),
    per_object("adsiid-rust", &["sdk/include/psdk/adsiid_c"]),
    per_object("mmc_uuids-rust", &["sdk/include/psdk/mmc_uuids_c"]),
];

/// A spec's archive in build-<arch>: `DIR/TARGET` is build-relative (`libTARGET.a` in DIR); a
/// bare LIB is `sdk/lib/LIB/libLIB.a`.
pub fn archive_path(root: &Path, arch: &str, spec: &str) -> PathBuf {
    let build = root.join(format!("build-{arch}"));
    match spec.rsplit_once('/') {
        Some((dir, target)) => build.join(dir).join(format!("lib{target}.a")),
        None => build.join(format!("sdk/lib/{spec}/lib{spec}.a")),
    }
}

fn target_of(spec: &str) -> &str {
    spec.rsplit_once('/').map_or(spec, |(_, t)| t)
}

/// Merge `from` (the GUIDs of `spec`) into `into`; a name with two values is an error.
fn union(into: &mut GuidMap, spec: &str, from: GuidMap) -> Result<(), String> {
    let target = target_of(spec);
    for (name, mut g) in from {
        g.sources = g.sources.iter().map(|s| format!("{target}/{s}")).collect();
        match into.get_mut(&name) {
            Some(have) if have.bytes != g.bytes => {
                return Err(format!(
                    "{name} has two values across the libraries: {} ({}) and {} ({})",
                    format_guid(&have.bytes),
                    have.sources.join(", "),
                    format_guid(&g.bytes),
                    g.sources.join(", ")
                ))
            }
            Some(have) => {
                for s in g.sources {
                    if !have.sources.contains(&s) {
                        have.sources.push(s);
                    }
                }
            }
            None => {
                into.insert(name, g);
            }
        }
    }
    Ok(())
}

/// The merged GUIDs of `specs`, which every arch in `arches` must have and agree on.
pub fn read(
    root: &Path,
    arches: &[&str],
    specs: &[&str],
    members: Option<&str>,
) -> Result<GuidMap, String> {
    let mut first: Option<(&str, GuidMap)> = None;
    for &arch in arches {
        let mut merged = GuidMap::new();
        for spec in specs {
            let a = archive_path(root, arch, spec);
            if !a.is_file() {
                // One aggregate target builds every `_c` reference archive: they are
                // EXCLUDE_FROM_ALL and only livecd depends on it, so a pre-batch build dir or a
                // fresh worktree lacks all of them at once, not just this one.
                return Err(format!(
                    "cannot judge: {} is missing (fix: (cd build-{arch} && bash ../tools/canon-run.sh \
                     ninja guid_c_references), which builds {} and every other GUID reference)",
                    a.display(),
                    target_of(spec)
                ));
            }
            // A STALE archive is refused like a missing one. `check` only reconfigures, so in
            // 347 (upstream-sync-d3dx9) build-*'s libdx10guid_c.a was still the previous
            // master's while the branch's headers added IIDs, and the "fix" this reported --
            // regenerate defs.rs -- would have deleted 7 of them (447 -> 440). A reference
            // older than its inputs must never produce a fix line.
            if let Some(why) = stale_reason(root, arch, &a)? {
                return Err(format!(
                    "cannot judge: {} is stale ({why}) (fix: (cd build-{arch} && bash \
                     ../tools/canon-run.sh ninja guid_c_references), then re-run)",
                    a.display()
                ));
            }
            union(
                &mut merged,
                spec,
                archive_guids(&a, members).map_err(|e| format!("{arch}: {e}"))?,
            )?;
        }
        match &first {
            None => first = Some((arch, merged)),
            Some((a0, m0)) => {
                for name in m0.keys().chain(merged.keys()) {
                    let (x, y) = (
                        m0.get(name).map(|g| g.bytes),
                        merged.get(name).map(|g| g.bytes),
                    );
                    if x != y {
                        let show =
                            |v: Option<[u8; 16]>| v.map_or("absent".into(), |b| format_guid(&b));
                        return Err(format!("{name}: {a0} {} but {arch} {}", show(x), show(y)));
                    }
                }
            }
        }
    }
    first
        .map(|(_, m)| m)
        .ok_or_else(|| "no arch to read".into())
}

/// Why ninja would rebuild `archive` in build-<arch>, or None when it is current. Judged from
/// ninja's own graph without building and without its regenerate edge (a dry run never gets
/// past CMake's always-dirty glob check): the archive against its objects (`-t query`, order-only
/// `||` inputs excluded), each object against its recorded header deps (`-t deps`, which must be
/// VALID), and a GENERATED header against its own inputs (one level: a WIDL header against its
/// .idl). Not covered: a changed compile COMMAND (flags) with unchanged files. Every GUID archive
/// of an arch is judged in one batch of ninja calls, memoized for the process.
pub fn stale_reason(root: &Path, arch: &str, archive: &Path) -> Result<Option<String>, String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Verdicts = HashMap<PathBuf, Option<String>>;
    static MEMO: OnceLock<Mutex<HashMap<(PathBuf, String), Verdicts>>> = OnceLock::new();
    let key = (root.to_path_buf(), arch.to_string());
    let mut memo = MEMO.get_or_init(Default::default).lock().unwrap();
    if !memo.contains_key(&key) {
        let archives: Vec<PathBuf> = CRATES
            .iter()
            .flat_map(|c| c.libs.iter())
            .map(|spec| archive_path(root, arch, spec))
            .filter(|a| a.is_file())
            .collect();
        memo.insert(key.clone(), judge(root, arch, &archives)?);
    }
    Ok(memo[&key].get(archive).cloned().flatten())
}

fn ninja(build: &Path, args: &[String]) -> Result<String, String> {
    let out = std::process::Command::new("bash")
        .arg(build.parent().unwrap_or(build).join("tools/canon-run.sh"))
        .arg("ninja")
        .args(args)
        .current_dir(build)
        .output()
        .map_err(|e| format!("ninja {}: {e}", args.first().map_or("", String::as_str)))?;
    if !out.status.success() {
        return Err(format!(
            "ninja {} failed: {}",
            args.join(" ").chars().take(80).collect::<String>(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `ninja -t query`: each target's explicit and implicit inputs (order-only excluded).
fn query_inputs(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let (mut target, mut inputs) = (None::<String>, false);
    for line in text.lines() {
        if !line.starts_with(' ') && line.ends_with(':') {
            target = Some(line.trim_end_matches(':').to_string());
            out.entry(target.clone().unwrap()).or_default();
        } else if line.starts_with("  input:") {
            inputs = true;
        } else if line.starts_with("  ") && !line.starts_with("    ") {
            inputs = false;
        } else if inputs && line.starts_with("    ") {
            let item = line.trim();
            if item.starts_with("||") {
                continue;
            }
            if let Some(t) = &target {
                out.get_mut(t).unwrap().push(item.trim_start_matches("| ").to_string());
            }
        }
    }
    out
}

/// `ninja -t deps`: each object's recorded deps, or None when ninja says they are not VALID.
fn deps_of(text: &str) -> BTreeMap<String, Option<Vec<String>>> {
    let mut out = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("    ") {
            if let Some(Some(v)) = current.as_ref().and_then(|c| out.get_mut(c)) {
                let v: &mut Vec<String> = v;
                v.push(rest.trim().to_string());
            }
        } else if let Some((obj, info)) = line.split_once(": ") {
            current = Some(obj.to_string());
            out.insert(obj.to_string(), info.contains("(VALID)").then(Vec::new));
        }
    }
    out
}

/// `.ninja_log` (v5/v6: start, end, mtime in ns, output, command hash), as output -> the
/// mtime ninja last recorded for it. Outputs logged under the canonical mount (`prefix`) are
/// keyed build-relative like the rest; the latest entry wins, as in ninja.
fn ninja_log(text: &str, prefix: &str) -> BTreeMap<String, u128> {
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        let Ok(mtime) = f[2].parse::<u128>() else { continue };
        let path = f[3].strip_prefix(prefix).unwrap_or(f[3]);
        out.insert(path.to_string(), mtime);
    }
    out
}

fn judge(
    root: &Path,
    arch: &str,
    archives: &[PathBuf],
) -> Result<std::collections::HashMap<PathBuf, Option<String>>, String> {
    use std::collections::HashMap;
    // Absolute: ninja runs with build-<arch> as its cwd, so a relative `--root .` would point
    // the canon-run script and every mapped path at the wrong place. Verdicts stay keyed by
    // the archive path as the caller spelled it.
    let given = root;
    let root = &std::fs::canonicalize(given).map_err(|e| format!("{}: {e}", given.display()))?;
    let build = root.join(format!("build-{arch}"));
    // No ninja graph, nothing to judge freshness by: archives handed over outside a build
    // (the unit tests' synthetic dirs). A real build-<arch> always has build.ninja.
    if archives.is_empty() || !build.join("build.ninja").is_file() {
        return Ok(HashMap::new());
    }
    // Paths ninja prints are build-relative or under the canonical mount.
    let canon = |p: &str| -> PathBuf {
        match p.strip_prefix("/tmp/vibeos/") {
            Some(rest) => root.join(rest),
            None if p.starts_with('/') => PathBuf::from(p),
            None => build.join(p),
        }
    };
    let ns = |p: &Path| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
            .map(|t| t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()))
    };
    let rel = |p: &Path| p.strip_prefix(&build).unwrap_or(p).display().to_string();
    // An OUTPUT is judged by the later of its file mtime and the mtime .ninja_log recorded for
    // it, as ninja itself does: a `restat = 1` edge (cmake -E copy_if_different) that found the
    // content unchanged leaves the file's mtime old and records the restat'd time in the log.
    // Gate 349 on a cold build: psdk/winnt.h (a copy of xdk/winnt.h) looked "older than its
    // input" on disk while ninja had nothing to do. Inputs are stat'd, as ninja stats them.
    let logged = std::fs::read_to_string(build.join(".ninja_log"))
        .map(|t| ninja_log(&t, &format!("/tmp/vibeos/build-{arch}/")))
        .unwrap_or_default();
    let output_ns = |p: &Path| {
        let fs = ns(p)?;
        Some(fs.max(logged.get(&rel(p)).copied().unwrap_or(0)))
    };
    let absolute: Vec<PathBuf> = archives
        .iter()
        .map(|a| std::fs::canonicalize(a).map_err(|e| format!("{}: {e}", a.display())))
        .collect::<Result<_, _>>()?;
    let targets: Vec<String> = absolute.iter().map(|a| rel(a)).collect();
    let mut args = vec!["-t".to_string(), "query".to_string()];
    args.extend(targets.iter().cloned());
    let archive_inputs = query_inputs(&ninja(&build, &args)?);
    let objects: Vec<String> = archive_inputs.values().flatten().cloned().collect();
    let mut args = vec!["-t".to_string(), "deps".to_string()];
    args.extend(objects.iter().cloned());
    let deps = deps_of(&ninja(&build, &args)?);
    // Generated headers (inside build-<arch>) are judged against their own inputs.
    let generated: Vec<String> = deps
        .values()
        .flatten()
        .flatten()
        .filter(|d| canon(d).starts_with(&build))
        .map(|d| rel(&canon(d)))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let generated_inputs = if generated.is_empty() {
        BTreeMap::new()
    } else {
        let mut args = vec!["-t".to_string(), "query".to_string()];
        args.extend(generated.iter().cloned());
        query_inputs(&ninja(&build, &args)?)
    };
    let newer = |input: &Path, than: &Path| -> Option<String> {
        match (ns(input), output_ns(than)) {
            (None, _) => Some(format!("{} is missing", rel(input))),
            (_, None) => Some(format!("{} is missing", rel(than))),
            (Some(i), Some(t)) if i > t => Some(format!("{} is newer than {}", rel(input), rel(than))),
            _ => None,
        }
    };
    let mut verdicts = HashMap::new();
    for ((archive, target), given) in absolute.iter().zip(&targets).zip(archives) {
        let mut why = None;
        'objects: for obj in archive_inputs.get(target).into_iter().flatten() {
            let obj_path = canon(obj);
            if let Some(w) = newer(&obj_path, archive) {
                why = Some(w);
                break;
            }
            let Some(Some(headers)) = deps.get(obj) else {
                why = Some(format!("ninja has no valid header deps for {obj}"));
                break;
            };
            for h in headers {
                let h_path = canon(h);
                if let Some(w) = newer(&h_path, &obj_path) {
                    why = Some(w);
                    break 'objects;
                }
                if h_path.starts_with(&build) {
                    for i in generated_inputs.get(&rel(&h_path)).into_iter().flatten() {
                        if let Some(w) = newer(&canon(i), &h_path) {
                            why = Some(w);
                            break 'objects;
                        }
                    }
                }
            }
        }
        verdicts.insert(given.clone(), why);
    }
    Ok(verdicts)
}

/// The defs.rs a crate's C reference archives generate.
pub fn generate(root: &Path, arches: &[&str], c: &GuidCrate) -> Result<String, String> {
    let map = read(root, arches, c.libs, None).map_err(|e| format!("{}: {e}", c.krate))?;
    Ok(render(&c.libs.join(", "), &map, c.layout))
}

pub fn defs_path(root: &Path, c: &GuidCrate) -> PathBuf {
    root.join(format!("sdk/lib/rust/{}/src/defs.rs", c.krate))
}

/// One finding per crate whose committed defs.rs is not what `arches` generate, or that cannot
/// be generated (a missing archive, a name with two values, an arch disagreement).
pub fn drift(root: &Path, arches: &[&str]) -> Vec<String> {
    let mut findings = Vec::new();
    for c in CRATES {
        let path = defs_path(root, c);
        match generate(root, arches, c) {
            Ok(text) => {
                if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
                    findings.push(format!(
                        "{}: stale, not what the C reference archives generate (fix: tools/codegen \
                         guid-lib --all --write)",
                        path.strip_prefix(root).unwrap_or(&path).display()
                    ));
                }
            }
            Err(e) => findings.push(e),
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ninja_log_keys_outputs_build_relative_and_keeps_the_latest_entry() {
        let log = "# ninja log v5\n\
                   1\t2\t100\tsdk/include/psdk/winnt.h\tab\n\
                   3\t4\t1796876349404011857\t/tmp/vibeos/build-i386/sdk/include/psdk/winnt.h\tab\n\
                   bad line\n";
        let m = ninja_log(log, "/tmp/vibeos/build-i386/");
        assert_eq!(m.len(), 1);
        assert_eq!(m["sdk/include/psdk/winnt.h"], 1796876349404011857);
    }

    #[test]
    fn ninja_query_and_deps_are_read_as_ninja_prints_them() {
        // Captured from build-i386 on 2026-12-11.
        let q = "sdk/lib/dxguid/libdx10guid_c.a:\n  input: C_STATIC_LIBRARY_LINKER__dx10guid_c_Debug\n    \
                 sdk/lib/dxguid/CMakeFiles/dx10guid_c.dir/dx10guid.c.obj\n    | implicit.dep\n    \
                 || sdk/include/psdk/d3d_idl_headers\n    || sdk/include/psdk/psdk\n  outputs:\n    reactos.cab\n";
        let inputs = query_inputs(q);
        assert_eq!(
            inputs["sdk/lib/dxguid/libdx10guid_c.a"],
            ["sdk/lib/dxguid/CMakeFiles/dx10guid_c.dir/dx10guid.c.obj", "implicit.dep"],
            "order-only inputs and outputs are not inputs"
        );
        let d = "a.obj: #deps 2, deps mtime 1796891388824236981 (VALID)\n    /tmp/vibeos/x.c\n    \
                 /tmp/vibeos/y.h\n\nb.obj: #deps 1, deps mtime 1 (STALE)\n    /tmp/vibeos/z.h\n\n";
        let deps = deps_of(d);
        assert_eq!(deps["a.obj"].as_deref(), Some(&["/tmp/vibeos/x.c".to_string(), "/tmp/vibeos/y.h".to_string()][..]));
        assert_eq!(deps["b.obj"], None, "deps ninja calls STALE cannot vouch for anything");
    }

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
        let flat = render("l", &map, Layout::Flat);
        assert_eq!(flat.matches("#[used]").count(), 2);
        let split = render("l", &map, Layout::PerObject);
        assert_eq!(split.matches("\nmod IID_").count(), 2);
        assert!(!split.contains("#[used]"));
        assert!(split.contains("pub static IID_B: crate::Guid = crate::Guid { data1: 0x02020202"));
    }

    #[test]
    fn specs_name_build_relative_archives() {
        let r = Path::new("/r");
        assert_eq!(
            archive_path(r, "i386", "uuid"),
            Path::new("/r/build-i386/sdk/lib/uuid/libuuid.a")
        );
        assert_eq!(
            archive_path(r, "arm64", "sdk/include/psdk/wuguid_c"),
            Path::new("/r/build-arm64/sdk/include/psdk/libwuguid_c.a")
        );
        // Every crate in the table reads at least one archive, and no crate is listed twice.
        let mut seen = std::collections::BTreeSet::new();
        assert!(CRATES
            .iter()
            .all(|c| !c.libs.is_empty() && seen.insert(c.krate)));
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
