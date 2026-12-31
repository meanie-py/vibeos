//! The licence texts on the media: written for Windows readers, and checked in the finished image.
use crate::{Error, Result};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    os::unix::fs::FileExt,
    path::Path,
};

/// Where a system keeps them, below its root.
const IN_SYSTEM: &str = "reactos/system32/licenses";
/// Where an install CD keeps readable copies; its system's files are inside the cabinet.
const ON_INSTALL_CD: &str = "licenses";
const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";
const SECTOR: u64 = 2048;

/// `licence-text IN OUT`: the text with CRLF line ends, and a UTF-8 mark where it isn't plain ASCII.
pub fn text_cli(args: &[String]) -> Result<u8> {
    let [source, out] = args else {
        return Err("Usage: licence-text IN OUT".into());
    };
    let text = String::from_utf8(fs::read(source)?)
        .map_err(|e| Error::new(format!("{source} is not UTF-8: {e}")))?;
    if let Some(dir) = Path::new(out).parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(out, for_windows(&text))?;
    Ok(0)
}

fn for_windows(text: &str) -> String {
    let text = text.trim_start_matches('\u{feff}');
    let mark = if text.is_ascii() { "" } else { "\u{feff}" };
    format!("{mark}{}", text.replace("\r\n", "\n").replace('\n', "\r\n"))
}

/// `media-licences IMAGE DIR`: refuses an ISO, or the directory tree an image is made from, that
/// lacks one of the texts in DIR.
pub fn media_cli(args: &[String]) -> Result<u8> {
    let [image, wanted] = args else {
        return Err("Usage: media-licences ISO|TREE DIR".into());
    };
    let wanted = texts(Path::new(wanted))?;
    let path = Path::new(image);
    let missing = if path.is_dir() {
        absent(&wanted, IN_SYSTEM, &mut |p| find_in_tree(path, p))?
    } else {
        let iso = Iso::open(path)?;
        match iso.read("reactos/reactos.cab")? {
            None => absent(&wanted, IN_SYSTEM, &mut |p| iso.read(p))?,
            Some(cab) => {
                let inf = iso
                    .read("reactos/reactos.inf")?
                    .ok_or_else(|| Error::new(format!("{image} has no reactos/reactos.inf")))?;
                let mut missing = absent(&wanted, ON_INSTALL_CD, &mut |p| iso.read(p))?;
                missing.extend(absent_after_setup(
                    &wanted,
                    &cabinet_sizes(&cab)?,
                    &String::from_utf8_lossy(&inf),
                ));
                missing
            }
        }
    };
    if !missing.is_empty() {
        return Err(Error::new(format!(
            "{image} lacks licence texts: {}. boot/bootdata/CMakeLists.txt puts them there",
            missing.join(", ")
        )));
    }
    println!("media-licences: {image}: all {} texts", wanted.len());
    Ok(0)
}

type Texts = BTreeMap<String, Vec<u8>>;

fn texts(dir: &Path) -> Result<Texts> {
    let mut texts = Texts::new();
    for entry in fs::read_dir(dir).map_err(|e| Error::new(format!("{}: {e}", dir.display())))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        texts.insert(name, fs::read(entry.path())?);
    }
    if texts.get(NOTICES).is_none_or(|text| text.is_empty()) {
        return Err(Error::new(format!("{} has no {NOTICES}", dir.display())));
    }
    Ok(texts)
}

fn absent(
    wanted: &Texts,
    folder: &str,
    read: &mut dyn FnMut(&str) -> Result<Option<Vec<u8>>>,
) -> Result<Vec<String>> {
    let mut missing = Vec::new();
    for (name, text) in wanted {
        let path = format!("{folder}/{name}");
        match read(&path)? {
            None => missing.push(path),
            Some(found) if &found != text => missing.push(format!("{path} (another text)")),
            Some(_) => (),
        }
    }
    Ok(missing)
}

/// The texts that setup would not unpack into the installed system: by name, folder and size.
fn absent_after_setup(wanted: &Texts, cab: &BTreeMap<String, u32>, inf: &str) -> Vec<String> {
    let system = IN_SYSTEM.split_once('/').map_or("", |(_, path)| path);
    let (mut section, mut folder, mut files) = (String::new(), None, Vec::new());
    for line in inf
        .lines()
        .map(|l| l.split(';').next().unwrap_or("").trim())
    {
        if line.starts_with('[') {
            section = line.to_lowercase();
        } else if let Some((key, value)) = line.split_once('=') {
            let (key, value) = (key.trim().trim_matches('"'), value.trim().trim_matches('"'));
            if section == "[directories]" && value.replace('\\', "/").eq_ignore_ascii_case(system) {
                folder = Some(key.to_owned());
            } else if section == "[sourcefiles]" {
                files.push((key.to_lowercase(), value.to_owned()));
            }
        }
    }
    wanted
        .iter()
        .filter(|(name, text)| {
            let name = name.to_lowercase();
            let placed = files
                .iter()
                .any(|(file, number)| *file == name && Some(number) == folder.as_ref());
            !placed || cab.get(&name).map(|&size| size as usize) != Some(text.len())
        })
        .map(|(name, _)| format!("{IN_SYSTEM}/{name} (in reactos.cab)"))
        .collect()
}

fn find_in_tree(root: &Path, path: &str) -> Result<Option<Vec<u8>>> {
    let mut at = root.to_owned();
    for part in path.split('/') {
        let found = fs::read_dir(&at)?
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part));
        match found {
            Some(entry) => at = entry.path(),
            None => return Ok(None),
        }
    }
    Ok(Some(fs::read(at)?))
}

fn number<const N: usize>(data: &[u8], at: usize) -> Result<[u8; N]> {
    data.get(at..at + N)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| "the image ends inside a table".into())
}

/// Unpacked size by lower-case name.
fn cabinet_sizes(cab: &[u8]) -> Result<BTreeMap<String, u32>> {
    if !cab.starts_with(b"MSCF") {
        return Err("reactos.cab is no cabinet".into());
    }
    let mut at = u32::from_le_bytes(number(cab, 16)?) as usize;
    let mut sizes = BTreeMap::new();
    for _ in 0..u16::from_le_bytes(number(cab, 28)?) {
        let size = u32::from_le_bytes(number(cab, at)?);
        let name: Vec<u8> = cab
            .iter()
            .skip(at + 16)
            .copied()
            .take_while(|&c| c != 0)
            .collect();
        at += 16 + name.len() + 1;
        sizes.insert(String::from_utf8_lossy(&name).to_lowercase(), size);
    }
    Ok(sizes)
}

/// An ISO 9660 image, as mkisofs writes it: every file in one extent.
struct Iso {
    file: File,
    root: (u64, u64),
}

impl Iso {
    fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
        let mut volume = vec![0; SECTOR as usize];
        file.read_exact_at(&mut volume, 16 * SECTOR)?;
        if &volume[..6] != b"\x01CD001" {
            return Err(Error::new(format!(
                "{} is no ISO 9660 image",
                path.display()
            )));
        }
        let root = extent(&volume[156..])?;
        Ok(Self { file, root })
    }

    fn bytes(&self, (sector, size): (u64, u64)) -> Result<Vec<u8>> {
        if sector * SECTOR + size > self.file.metadata()?.len() {
            return Err("the image ends before one of its files".into());
        }
        let mut data = vec![0; size as usize];
        self.file.read_exact_at(&mut data, sector * SECTOR)?;
        Ok(data)
    }

    fn read(&self, path: &str) -> Result<Option<Vec<u8>>> {
        let mut at = self.root;
        for part in path.split('/') {
            match entry(&self.bytes(at)?, part)? {
                Some(found) => at = found,
                None => return Ok(None),
            }
        }
        self.bytes(at).map(Some)
    }
}

fn extent(record: &[u8]) -> Result<(u64, u64)> {
    let sector = u32::from_le_bytes(number(record, 2)?);
    let size = u32::from_le_bytes(number(record, 10)?);
    Ok((sector.into(), size.into()))
}

/// Where `name` lies, from its directory's records. A record never crosses a sector.
fn entry(directory: &[u8], name: &str) -> Result<Option<(u64, u64)>> {
    for sector in directory.chunks(SECTOR as usize) {
        let mut at = 0;
        while let Some(&length) = sector.get(at).filter(|&&length| length != 0) {
            let record = sector.get(at..at + length as usize);
            let record = record.ok_or("a directory record crosses its sector")?;
            let [letters] = number::<1>(record, 32)?;
            let found = record.get(33..33 + letters as usize);
            let found = String::from_utf8_lossy(found.ok_or("a directory record is too short")?);
            let found = found.split(';').next().unwrap_or("").trim_end_matches('.');
            if found.eq_ignore_ascii_case(name) {
                return extent(record).map(Some);
            }
            at += length as usize;
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted() -> Texts {
        let texts = [(NOTICES, "all of them"), ("GPL-2.0.txt", "two")];
        texts
            .map(|(name, text)| (name.to_owned(), text.as_bytes().to_vec()))
            .into()
    }

    #[test]
    fn a_text_gets_windows_line_ends_once_and_a_mark_only_where_needed() {
        assert_eq!(for_windows("a\nb\r\n"), "a\r\nb\r\n");
        assert_eq!(for_windows("\u{feff}Søren\n"), "\u{feff}Søren\r\n");
    }

    #[test]
    fn setup_must_place_each_text_in_its_folder_with_its_size() {
        let cab = BTreeMap::from([(NOTICES.to_lowercase(), 11), ("gpl-2.0.txt".to_owned(), 3)]);
        let inf = "[Directories]\n2 = system32\n86 = system32\\licenses ; texts\n[SourceFiles]\n\
                   THIRD-PARTY-NOTICES.txt=86\n\"GPL-2.0.txt\"=86\n";
        assert!(absent_after_setup(&wanted(), &cab, inf).is_empty());
        assert_eq!(
            absent_after_setup(&wanted(), &cab, &inf.replace("\"=86", "\"=2")).len(),
            1
        );
        assert_eq!(absent_after_setup(&wanted(), &cab, "").len(), 2);
        let short = BTreeMap::from([(NOTICES.to_lowercase(), 11), ("gpl-2.0.txt".to_owned(), 2)]);
        assert_eq!(absent_after_setup(&wanted(), &short, inf).len(), 1);
    }

    #[test]
    fn a_tree_without_a_text_or_with_another_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let (tree, texts) = (dir.path().join("tree"), dir.path().join("texts"));
        let there = tree.join("ReactOS/System32/licenses");
        fs::create_dir_all(&there).unwrap();
        fs::create_dir_all(&texts).unwrap();
        let args = [&tree, &texts].map(|p| p.display().to_string());
        assert!(media_cli(&args).is_err(), "no texts to compare with");
        for (name, text) in wanted() {
            fs::write(texts.join(&name), &text).unwrap();
            fs::write(there.join(&name), &text).unwrap();
        }
        assert_eq!(media_cli(&args).unwrap(), 0);
        fs::write(there.join("GPL-2.0.txt"), "three").unwrap();
        assert!(media_cli(&args).is_err());
        fs::remove_file(there.join("GPL-2.0.txt")).unwrap();
        assert!(media_cli(&args).is_err());
    }

    #[test]
    fn a_directory_entry_is_found_in_a_later_sector_without_its_version() {
        let record = |name: &str, sector: u32| {
            let mut record = vec![0; 33 + name.len()];
            record[0] = record.len() as u8;
            record[2..6].copy_from_slice(&sector.to_le_bytes());
            record[10..14].copy_from_slice(&7u32.to_le_bytes());
            record[32] = name.len() as u8;
            record[33..].copy_from_slice(name.as_bytes());
            record
        };
        let mut directory = record("other.txt", 5);
        directory.resize(SECTOR as usize, 0);
        directory.extend(record("GPL-2.0.TXT;1", 9));
        directory.resize(2 * SECTOR as usize, 0);
        assert_eq!(entry(&directory, "gpl-2.0.txt").unwrap(), Some((9, 7)));
        assert_eq!(entry(&directory, "none").unwrap(), None);
    }
}
