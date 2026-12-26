//! Finished builds' request records, one packed file instead of hundreds of small ones.
//!
//! A build writes one JSON file per store request into
//! `<run>/artifact-supervisor/artifact-supervisor-*/activity/`. Its own summary counts them when
//! it ends; after that only a person looking into an old build reads them. A day later
//! `prune --runs` puts them into `activity.jsonl.gz` beside the folder, one line per record
//! (`zcat … | jq`): 266,000 files became 1,300 when this was written, at a 23rd of the size.

use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// The record as one line; the bytes of a JSON record stand in it unchanged.
fn line(name: &str, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let name = serde_json::to_string(name)?;
    let whole = !bytes.contains(&b'\n') && serde_json::from_slice::<serde::de::IgnoredAny>(bytes).is_ok();
    let mut out = format!("{{\"file\":{name},\"{}\":", if whole { "record" } else { "text" }).into_bytes();
    if whole {
        out.extend_from_slice(bytes);
    } else {
        // Half a record of a build that was killed, or one with line breaks.
        let text = std::str::from_utf8(bytes).map_err(io::Error::other)?;
        out.extend_from_slice(serde_json::to_string(text)?.as_bytes());
    }
    out.push(b'}');
    Ok(out)
}

fn records(activity: &Path) -> io::Result<Vec<(PathBuf, u64, Vec<u8>)>> {
    use std::os::unix::fs::MetadataExt;
    let mut found = Vec::new();
    for e in fs::read_dir(activity)? {
        let e = e?;
        let meta = e.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::other(format!("{} is no record", e.path().display())));
        }
        let name = e.file_name().into_string().map_err(|_| io::Error::other("a name that is not text"))?;
        found.push((e.path(), meta.blocks() * 512, line(&name, &fs::read(e.path())?)?));
    }
    found.sort();
    Ok(found)
}

/// Packs one `activity` folder and returns the bytes that came free. A record goes only once
/// its line has been read back from the packed file; stopped anywhere, the next call goes on.
pub fn condense(activity: &Path) -> io::Result<u64> {
    let parent = activity.parent().ok_or_else(|| io::Error::other("no folder above"))?;
    let date = fs::metadata(parent)?.modified()?;
    let packed = parent.join("activity.jsonl.gz");
    let found = records(activity)?;
    if !packed.exists() {
        let half = parent.join("activity.jsonl.gz.tmp");
        let mut out = GzEncoder::new(File::create(&half)?, Compression::default());
        for (_, _, l) in &found {
            out.write_all(l)?;
            out.write_all(b"\n")?;
        }
        out.finish()?.sync_all()?;
        fs::rename(&half, &packed)?;
        File::open(parent)?.sync_all()?;
    }
    let mut text = Vec::new();
    GzDecoder::new(File::open(&packed)?).read_to_end(&mut text)?;
    let there: HashSet<&[u8]> = text.split(|b| *b == b'\n').collect();
    let mut freed = 0;
    for (path, size, l) in &found {
        if !there.contains(l.as_slice()) {
            return Err(io::Error::other(format!("{} is not in {}", path.display(), packed.display())));
        }
        fs::remove_file(path)?;
        freed += size;
    }
    fs::remove_dir(activity)?;
    // The run's age decides when it goes: packing must not make it younger.
    File::open(parent)?.set_modified(date)?;
    Ok(freed.saturating_sub(fs::metadata(&packed)?.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [(&str, &str); 3] =
        [("1-a.json", "{\"b\":1,  \"a\":\"x\"}"), ("2-b.json", "{\"half\":"), ("3-c.json", "{\n\"c\": 2}\n")];

    fn folder(t: &Path) -> PathBuf {
        let activity = t.join("artifact-supervisor-x/activity");
        fs::create_dir_all(&activity).unwrap();
        for (name, text) in FILES {
            fs::write(activity.join(name), text).unwrap();
        }
        activity
    }
    fn unpacked(activity: &Path) -> Vec<(String, String)> {
        let mut text = String::new();
        GzDecoder::new(File::open(activity.with_file_name("activity.jsonl.gz")).unwrap()).read_to_string(&mut text).unwrap();
        text.lines()
            .map(|l| {
                let v: serde_json::Value = serde_json::from_str(l).unwrap();
                let raw = match v["text"].as_str() {
                    Some(t) => t.to_owned(),
                    None => l.split_once("\"record\":").unwrap().1.strip_suffix('}').unwrap().to_owned(),
                };
                (v["file"].as_str().unwrap().to_owned(), raw)
            })
            .collect()
    }
    fn all() -> Vec<(String, String)> {
        FILES.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect()
    }

    #[test]
    fn every_record_can_be_read_back_as_it_was() {
        let t = tempfile::tempdir().unwrap();
        let activity = folder(t.path());
        let above = activity.parent().unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        File::open(above).unwrap().set_modified(old).unwrap();
        condense(&activity).unwrap();
        assert!(!activity.exists());
        assert_eq!(unpacked(&activity), all());
        assert_eq!(fs::metadata(above).unwrap().modified().unwrap(), old);
    }

    #[test]
    fn a_stopped_run_is_finished_by_the_next() {
        let t = tempfile::tempdir().unwrap();
        let activity = folder(t.path());
        // Stopped while writing: half a packed file under its other name.
        fs::write(activity.with_file_name("activity.jsonl.gz.tmp"), "half").unwrap();
        condense(&activity).unwrap();
        // Stopped while removing: some records are gone already.
        fs::create_dir(&activity).unwrap();
        fs::write(activity.join(FILES[2].0), FILES[2].1).unwrap();
        condense(&activity).unwrap();
        assert!(!activity.exists());
        assert_eq!(unpacked(&activity), all());
    }

    #[test]
    fn a_record_that_the_packed_file_does_not_hold_stays() {
        let t = tempfile::tempdir().unwrap();
        let activity = folder(t.path());
        condense(&activity).unwrap();
        fs::create_dir(&activity).unwrap();
        fs::write(activity.join("1-a.json"), "{\"another\":1}").unwrap();
        assert!(condense(&activity).is_err());
        assert!(activity.join("1-a.json").exists());
        assert_eq!(unpacked(&activity), all());
    }
}
